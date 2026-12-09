use crate::dwrite::font::get_fontfile_from_font;
use crate::dwrite::font::get_fontsig_from_font;
use crate::dwrite::font::get_fontsig_from_fontface;
use crate::dwrite::font::get_local_fontfile_loader;
use crate::dwrite::font::get_logfont_from_font;
use crate::dwrite::font::get_logfont_from_fontface;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_96A296D224F2: [u16; 1] = [0x0000u16];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// #define COBJMACROS  (empty-valued flag, no Rust equivalent needed)

pub const WINE_DEFAULT_DEBUG_CHANNEL_NAME: &str = "dwrite";

#[repr(C)]
#[derive(Copy, Clone)]
pub struct dib_data {
    pub ptr: *mut DWORD,
    pub stride: i32,
    pub width: i32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct rendertarget {
    pub IDWriteBitmapRenderTarget1_iface: IDWriteBitmapRenderTarget1,
    pub ID2D1SimplifiedGeometrySink_iface: ID2D1SimplifiedGeometrySink,
    pub refcount: LONG,

    pub factory: *mut IDWriteFactory7,
    pub antialiasmode: DWRITE_TEXT_ANTIALIAS_MODE,
    pub ppdip: f32,
    pub m: DWRITE_MATRIX,
    pub size: SIZE,
    pub hdc: HDC,
    pub dib: dib_data,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct gdiinterop {
    pub IDWriteGdiInterop1_iface: IDWriteGdiInterop1,
    pub IDWriteFontFileLoader_iface: IDWriteFontFileLoader,
    pub refcount: LONG,
    pub factory: *mut IDWriteFactory7,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct memresource_stream {
    pub IDWriteFontFileStream_iface: IDWriteFontFileStream,
    pub refcount: LONG,
    pub key: DWORD,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct font_realization_info {
    pub size: DWORD,
    pub flags: DWORD,
    pub cache_num: DWORD,
    pub instance_id: DWORD,
    pub file_count: DWORD,
    pub face_index: WORD,
    pub simulations: WORD,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct font_fileinfo {
    pub writetime: FILETIME,
    pub size: LARGE_INTEGER,
    pub path: [WCHAR; 1],
}

const __WINE_DBCL_TRACE: u32 = 3;

unsafe extern "C" fn get_dib_stride(mut width: ::core::ffi::c_int, mut bpp: ::core::ffi::c_int) -> ::core::ffi::c_int {
    return ((width * bpp + 31) >> 3) & !3;
}

unsafe extern "C" fn create_target_dibsection(
    mut target: *mut rendertarget,
    mut width: UINT32,
    mut height: UINT32,
) -> HRESULT {
    const BMIBUF_LEN: usize = if cfg!(target_env = "msvc") {
        core::mem::offset_of!(BITMAPINFO, bmiColors)
            + 256 * core::mem::size_of::<RGBQUAD>()
    } else {
        core::mem::offset_of!(BITMAPINFO, bmiColors)
            + 256 * core::mem::size_of::<RGBQUAD>()
    };
    let mut bmibuf: [::core::ffi::c_char; BMIBUF_LEN] = [0; BMIBUF_LEN];
    let mut bmi: *mut BITMAPINFO =
        core::ptr::addr_of_mut!(bmibuf) as *mut ::core::ffi::c_char as *mut BITMAPINFO;
    let mut hbm: HBITMAP = core::ptr::null_mut::<HBITMAP__>();

    (*target).size.cx = width as LONG;
    (*target).size.cy = height as LONG;

    memset(
        bmi as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        core::mem::size_of::<[::core::ffi::c_char; BMIBUF_LEN]>() as size_t,
    );
    (*bmi).bmiHeader.biSize = core::mem::size_of::<BITMAPINFOHEADER>() as DWORD;
    (*bmi).bmiHeader.biHeight = height.wrapping_neg() as LONG;
    (*bmi).bmiHeader.biWidth = width as LONG;
    (*bmi).bmiHeader.biBitCount = 32 as WORD;
    (*bmi).bmiHeader.biPlanes = 1 as WORD;
    (*bmi).bmiHeader.biCompression = BI_RGB as DWORD;

    hbm = CreateDIBSection(
        (*target).hdc,
        bmi,
        DIB_RGB_COLORS as UINT,
        core::ptr::addr_of_mut!((*target).dib.ptr) as *mut *mut ::core::ffi::c_void,
        core::ptr::null_mut(),
        0 as DWORD,
    );
    if hbm.is_null() {
        hbm = CreateBitmap(
            1 as INT,
            1 as INT,
            1 as UINT,
            1 as UINT,
            core::ptr::null::<::core::ffi::c_void>(),
        );
        (*target).dib.ptr = core::ptr::null_mut::<DWORD>();
        (*target).dib.stride = 0 as ::core::ffi::c_int;
        (*target).dib.width = 0 as ::core::ffi::c_int;
    } else {
        (*target).dib.stride = get_dib_stride(
            width as ::core::ffi::c_int,
            32 as ::core::ffi::c_int,
        );
        (*target).dib.width = width as ::core::ffi::c_int;
    }

    DeleteObject(SelectObject((*target).hdc, hbm as HGDIOBJ));
    return S_OK as HRESULT;
}

unsafe extern "C" fn impl_from_IDWriteBitmapRenderTarget1(
    mut iface: *mut IDWriteBitmapRenderTarget1,
) -> *mut rendertarget {
    return (iface as usize)
        .wrapping_sub(core::mem::offset_of!(rendertarget, IDWriteBitmapRenderTarget1_iface))
        as *mut rendertarget;
}

unsafe extern "C" fn impl_from_ID2D1SimplifiedGeometrySink(iface: *mut ID2D1SimplifiedGeometrySink) -> *mut rendertarget {
    return CONTAINING_RECORD!(iface, rendertarget, ID2D1SimplifiedGeometrySink_iface);
}

unsafe extern "C" fn impl_from_IDWriteGdiInterop1(iface: *mut IDWriteGdiInterop1) -> *mut gdiinterop {
    return (iface as ULONG_PTR).wrapping_sub(
        core::mem::offset_of!(gdiinterop, IDWriteGdiInterop1_iface) as ULONG_PTR,
    ) as *mut gdiinterop;
}

unsafe extern "C" fn impl_from_IDWriteFontFileStream(iface: *mut IDWriteFontFileStream) -> *mut memresource_stream {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(memresource_stream, IDWriteFontFileStream_iface)) as *mut memresource_stream;
}
unsafe extern "system" fn rendertarget_sink_QueryInterface(iface: *mut ID2D1SimplifiedGeometrySink, riid: REFIID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualIID!(riid, core::ptr::addr_of!(IID_ID2D1SimplifiedGeometrySink)) != 0 ||
        IsEqualIID!(riid, core::ptr::addr_of!(IID_IUnknown)) != 0
    {
        *obj = iface as *mut core::ffi::c_void;
        ID2D1SimplifiedGeometrySink_AddRef(iface);
        return S_OK;
    }

    WARN!("%s not implemented.\n", debugstr_guid(riid));

    *obj = core::ptr::null_mut();

    return E_NOINTERFACE;
}
unsafe extern "system" fn rendertarget_sink_AddRef(iface: *mut ID2D1SimplifiedGeometrySink) -> ULONG {
    let mut target: *mut rendertarget = impl_from_ID2D1SimplifiedGeometrySink(iface);
    return IDWriteBitmapRenderTarget1_AddRef(core::ptr::addr_of_mut!((*target).IDWriteBitmapRenderTarget1_iface));
}
unsafe extern "system" fn rendertarget_sink_Release(
    iface: *mut ID2D1SimplifiedGeometrySink,
) -> ULONG {
    let target: *mut rendertarget = impl_from_ID2D1SimplifiedGeometrySink(iface);
    return IDWriteBitmapRenderTarget1_Release(core::ptr::addr_of_mut!((*target).IDWriteBitmapRenderTarget1_iface));
}

unsafe extern "system" fn rendertarget_sink_SetFillMode(iface: *mut ID2D1SimplifiedGeometrySink, mode: D2D1_FILL_MODE) {
    let target: *mut rendertarget = impl_from_ID2D1SimplifiedGeometrySink(iface);
    SetPolyFillMode(
        (*target).hdc,
        if mode as ::core::ffi::c_uint == D2D1_FILL_MODE_ALTERNATE as ::core::ffi::c_uint {
            (ALTERNATE as i32)
        } else {
            (WINDING as i32)
        },
    );
}
unsafe extern "system" fn rendertarget_sink_SetSegmentFlags(
    iface: *mut ID2D1SimplifiedGeometrySink,
    vertexFlags: D2D1_PATH_SEGMENT,
) {}

unsafe extern "system" fn rendertarget_sink_BeginFigure(iface: *mut ID2D1SimplifiedGeometrySink, startPoint: D2D1_POINT_2F, figureBegin: D2D1_FIGURE_BEGIN) {
    let target: *mut rendertarget = impl_from_ID2D1SimplifiedGeometrySink(iface);
    MoveToEx((*target).hdc, startPoint.x as i32, startPoint.y as i32, core::ptr::null_mut());
}

unsafe extern "system" fn rendertarget_sink_AddLines(iface: *mut ID2D1SimplifiedGeometrySink, mut points: *const D2D1_POINT_2F, mut count: UINT32) {
    let mut target: *mut rendertarget = impl_from_ID2D1SimplifiedGeometrySink(iface);

    loop {
        let fresh16 = count;
        count = count.wrapping_sub(1);
        if fresh16 == 0 {
            break;
        }
        LineTo((*target).hdc, (*points).x as i32, (*points).y as i32);
        points = points.add(1);
    }
}

unsafe extern "system" fn rendertarget_sink_AddBeziers(iface: *mut ID2D1SimplifiedGeometrySink, mut beziers: *const D2D1_BEZIER_SEGMENT, mut count: UINT32) {
    let target: *mut rendertarget = impl_from_ID2D1SimplifiedGeometrySink(iface);
    let mut points: [POINT; 3] = [POINT { x: 0, y: 0 }; 3];

    loop {
        let fresh = count;
        count = count.wrapping_sub(1);
        if !(fresh != 0) {
            break;
        }

        points[0 as usize].x = (*beziers).point1.x as LONG;
        points[0 as usize].y = (*beziers).point1.y as LONG;
        points[1 as usize].x = (*beziers).point2.x as LONG;
        points[1 as usize].y = (*beziers).point2.y as LONG;
        points[2 as usize].x = (*beziers).point3.x as LONG;
        points[2 as usize].y = (*beziers).point3.y as LONG;

        PolyBezierTo((*target).hdc, core::ptr::addr_of_mut!(points) as *mut POINT, 3 as DWORD);
        beziers = beziers.offset(1);
    }
}

unsafe extern "system" fn rendertarget_sink_EndFigure(iface: *mut ID2D1SimplifiedGeometrySink, figureEnd: D2D1_FIGURE_END) {
    let mut target: *mut rendertarget = impl_from_ID2D1SimplifiedGeometrySink(iface);
    CloseFigure((*target).hdc);
}
unsafe extern "system" fn rendertarget_sink_Close(
    iface: *mut ID2D1SimplifiedGeometrySink,
) -> HRESULT {
    S_OK
}

unsafe extern "system" fn rendertarget_QueryInterface(iface: *mut IDWriteBitmapRenderTarget1, riid: *const IID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualIID!(riid, core::ptr::addr_of!(IID_IDWriteBitmapRenderTarget1)) != 0
        || IsEqualIID!(riid, core::ptr::addr_of!(IID_IDWriteBitmapRenderTarget)) != 0
        || IsEqualIID!(riid, core::ptr::addr_of!(IID_IUnknown)) != 0
    {
        *obj = iface as *mut core::ffi::c_void;
        IDWriteBitmapRenderTarget1_AddRef(iface);
        return S_OK;
    }

    WARN!("%s not implemented.\n", debugstr_guid(riid));

    *obj = core::ptr::null_mut();

    return E_NOINTERFACE;
}

unsafe extern "system" fn rendertarget_AddRef(mut iface: *mut IDWriteBitmapRenderTarget1) -> ULONG {
    let mut target: *mut rendertarget = impl_from_IDWriteBitmapRenderTarget1(iface);
    let mut refcount: ULONG = InterlockedIncrement(
        core::ptr::addr_of_mut!((*target).refcount) as *mut ::core::ffi::c_long,
    ) as ULONG;
    if ((*__wine_dbch___default).flags as ::core::ffi::c_int
        & ((1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int))
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: u32 = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/directx/wine/dwrite/gdiinterop.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"rendertarget_AddRef\0" as *const u8 as *const ::core::ffi::c_char,
            258 as ::core::ffi::c_int,
            b"%p, refcount %lu.\n\0" as *const u8 as *const ::core::ffi::c_char,
            iface,
            refcount,
        );
    }
    return refcount;
}

unsafe extern "system" fn rendertarget_Release(iface: *mut IDWriteBitmapRenderTarget1) -> ULONG {
    let target: *mut rendertarget = impl_from_IDWriteBitmapRenderTarget1(iface);
    let refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*target).refcount) as *mut LONG) as ULONG;

    WINE_TRACE!("%p, refcount %lu.\n", iface, refcount);

    if !(refcount == 0) {
    } else {
        IDWriteFactory7_Release((*target).factory);
        DeleteDC((*target).hdc);
        free(target as *mut core::ffi::c_void);
    }

    return refcount;
}

unsafe extern "C" fn get_pixel_ptr_32(
    mut dib: *mut dib_data,
    mut x: ::core::ffi::c_int,
    mut y: ::core::ffi::c_int,
) -> *mut DWORD {
    return ((*dib).ptr as *mut BYTE)
        .offset((y * (*dib).stride) as isize)
        .offset((x * 4) as isize) as *mut DWORD;
}

unsafe extern "C" fn blend_color(mut dst: BYTE, mut src: BYTE, mut alpha: BYTE) -> BYTE {
    return ((src as i32 * alpha as i32 + dst as i32 * (255 - alpha as i32) + 127) / 255) as BYTE;
}

unsafe extern "C" fn blend_subpixel(r: BYTE, g: BYTE, b: BYTE, text: DWORD, alpha: *const BYTE) -> DWORD {
    return ((blend_color(r, (text >> 16) as BYTE, *alpha.offset(0 as isize)) as DWORD) << 16)
        | ((blend_color(g, (text >> 8) as BYTE, *alpha.offset(1 as isize)) as DWORD) << 8)
        | (blend_color(b, text as BYTE, *alpha.offset(2 as isize)) as DWORD);
}

unsafe extern "C" fn blend_pixel(r: BYTE, g: BYTE, b: BYTE, text: DWORD, alpha: BYTE) -> DWORD {
    return ((blend_color(r, (text >> 16) as BYTE, alpha) as DWORD)
        << 16)
        | ((blend_color(g, (text >> 8) as BYTE, alpha) as DWORD)
            << 8)
        | (blend_color(b, text as BYTE, alpha) as DWORD);
}

unsafe extern "C" fn blit_8(
    mut dib: *mut dib_data,
    mut src: *const BYTE,
    mut rect: *const RECT,
    mut text_pixel: DWORD,
) {
    let mut dst_ptr: *mut DWORD = get_pixel_ptr_32(
        dib,
        (*rect).left as ::core::ffi::c_int,
        (*rect).top as ::core::ffi::c_int,
    );
    let mut x: ::core::ffi::c_int = 0;
    let mut y: ::core::ffi::c_int = 0;
    let mut src_width: ::core::ffi::c_int = ((*rect).right - (*rect).left) as ::core::ffi::c_int;
    y = (*rect).top as ::core::ffi::c_int;
    while (y as LONG) < (*rect).bottom {
        x = 0 as ::core::ffi::c_int;
        while x < src_width {
            if !(*src.offset(x as isize) == 0) {
                if *src.offset(x as isize) as ::core::ffi::c_int == (DWRITE_ALPHA_MAX as i32) {
                    *dst_ptr.offset(x as isize) = text_pixel;
                } else {
                    *dst_ptr.offset(x as isize) = blend_pixel(
                        (*dst_ptr.offset(x as isize) >> 16) as BYTE,
                        (*dst_ptr.offset(x as isize) >> 8) as BYTE,
                        *dst_ptr.offset(x as isize) as BYTE,
                        text_pixel,
                        *src.offset(x as isize),
                    );
                }
            }
            x += 1;
        }
        src = src.offset(src_width as isize);
        dst_ptr = dst_ptr.offset(((*dib).stride / 4) as isize);
        y += 1;
    }
}

unsafe extern "C" fn blit_subpixel_888(
    dib: *mut dib_data,
    dib_width: ::core::ffi::c_int,
    mut src: *const BYTE,
    rect: *const RECT,
    text_pixel: DWORD,
) {
    let mut dst_ptr: *mut DWORD = get_pixel_ptr_32(
        dib,
        (*rect).left as ::core::ffi::c_int,
        (*rect).top as ::core::ffi::c_int,
    );
    let mut x: ::core::ffi::c_int;
    let mut y: ::core::ffi::c_int;
    let src_width: ::core::ffi::c_int = ((*rect).right - (*rect).left) as ::core::ffi::c_int;

    y = (*rect).top as ::core::ffi::c_int;
    while (y as LONG) < (*rect).bottom {
        x = 0;
        while x < src_width {
            if !(*src.offset((3 * x) as isize) as ::core::ffi::c_int
                == 0
                && *src.offset((3 * x + 1) as isize)
                    as ::core::ffi::c_int
                    == 0
                && *src.offset((3 * x + 2) as isize)
                    as ::core::ffi::c_int
                    == 0)
            {
                *dst_ptr.offset(x as isize) = blend_subpixel(
                    (*dst_ptr.offset(x as isize) >> 16) as BYTE,
                    (*dst_ptr.offset(x as isize) >> 8) as BYTE,
                    *dst_ptr.offset(x as isize) as BYTE,
                    text_pixel,
                    src.offset((3 * x) as isize) as *const BYTE,
                );
            }
            x += 1;
        }
        dst_ptr = dst_ptr.offset(((*dib).stride / 4) as isize);
        src = src.offset((src_width * 3) as isize);
        y += 1;
    }
}

unsafe extern "C" fn colorref_to_pixel_888(color: COLORREF) -> DWORD {
    return (((color >> 16) & 0xff) | (color & 0xff00) | ((color << 16) & 0xff0000));
}

unsafe extern "system" fn rendertarget_DrawGlyphRun(
    iface: *mut IDWriteBitmapRenderTarget1,
    originX: FLOAT,
    originY: FLOAT,
    measuring_mode: DWRITE_MEASURING_MODE,
    run: *const DWRITE_GLYPH_RUN,
    params: *mut IDWriteRenderingParams,
    mut color: COLORREF,
    bbox_ret: *mut RECT,
) -> HRESULT {
    let target: *mut rendertarget = impl_from_IDWriteBitmapRenderTarget1(iface);
    let mut analysis: *mut IDWriteGlyphRunAnalysis = core::ptr::null_mut();
    let mut rendermode: DWRITE_RENDERING_MODE1 = DWRITE_RENDERING_MODE1_DEFAULT;
    let mut gridfitmode: DWRITE_GRID_FIT_MODE = DWRITE_GRID_FIT_MODE_DEFAULT;
    let mut texturetype: DWRITE_TEXTURE_TYPE = DWRITE_TEXTURE_ALIASED_1x1;
    let mut m: DWRITE_MATRIX = DWRITE_MATRIX {
        m11: 0.0,
        m12: 0.0,
        m21: 0.0,
        m22: 0.0,
        dx: 0.0,
        dy: 0.0,
    };
    let mut scale: DWRITE_MATRIX = DWRITE_MATRIX {
        m11: 0.0,
        m12: 0.0,
        m21: 0.0,
        m22: 0.0,
        dx: 0.0,
        dy: 0.0,
    };
    let mut fontface: *mut IDWriteFontFace3 = core::ptr::null_mut();
    let mut target_rect: RECT = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    let mut bounds: RECT = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    let mut hr: HRESULT = 0;

    TRACE!(
        "%p, %.8e, %.8e, %d, %p, %p, 0x%08lx, %p.\n",
        iface,
        originX as core::ffi::c_double,
        originY as core::ffi::c_double,
        measuring_mode,
        run,
        params,
        color,
        bbox_ret
    );

    SetRectEmpty(bbox_ret);

    if (*target).dib.ptr.is_null() {
        return S_OK;
    }

    if params.is_null() {
        return E_INVALIDARG;
    }

    hr = IDWriteFontFace_QueryInterface(
        (*run).fontFace,
        core::ptr::addr_of!(IID_IDWriteFontFace3),
        core::ptr::addr_of_mut!(fontface) as *mut *mut core::ffi::c_void,
    );
    if hr < 0 {
        WARN!("Failed to get IDWriteFontFace3 interface, hr %#lx.\n", hr);
        return hr;
    }

    hr = IDWriteFontFace3_GetRecommendedRenderingMode(
        fontface,
        (*run).fontEmSize,
        (*target).ppdip * 96.0f32,
        (*target).ppdip * 96.0f32,
        core::ptr::addr_of_mut!((*target).m),
        (*run).isSideways,
        DWRITE_OUTLINE_THRESHOLD_ALIASED,
        measuring_mode,
        params,
        core::ptr::addr_of_mut!(rendermode),
        core::ptr::addr_of_mut!(gridfitmode),
    );
    IDWriteFontFace3_Release(fontface);
    if hr < 0 {
        return hr;
    }

    SetRect(
        core::ptr::addr_of_mut!(target_rect),
        0,
        0,
        (*target).size.cx as core::ffi::c_int,
        (*target).size.cy as core::ffi::c_int,
    );

    if rendermode == DWRITE_RENDERING_MODE1_OUTLINE {
        static identity: XFORM = XFORM {
            eM11: 1.0,
            eM12: 0.0,
            eM21: 0.0,
            eM22: 1.0,
            eDx: 0.0,
            eDy: 0.0,
        };
        let m: *const DWRITE_MATRIX = core::ptr::addr_of!((*target).m);
        let mut xform: XFORM = XFORM {
            eM11: 0.0,
            eM12: 0.0,
            eM21: 0.0,
            eM22: 0.0,
            eDx: 0.0,
            eDy: 0.0,
        };

        /* target allows any transform to be set, filter it here */
        if (*m).m11 * (*m).m22 == (*m).m12 * (*m).m21 {
            xform.eM11 = 1.0;
            xform.eM12 = 0.0;
            xform.eM21 = 0.0;
            xform.eM22 = 1.0;
            xform.eDx = originX;
            xform.eDy = originY;
        } else {
            xform.eM11 = (*m).m11;
            xform.eM12 = (*m).m12;
            xform.eM21 = (*m).m21;
            xform.eM22 = (*m).m22;
            xform.eDx = (*m).m11 * originX + (*m).m21 * originY + (*m).dx;
            xform.eDy = (*m).m12 * originX + (*m).m22 * originY + (*m).dy;
        }
        SetWorldTransform((*target).hdc, core::ptr::addr_of_mut!(xform));

        BeginPath((*target).hdc);

        hr = IDWriteFontFace_GetGlyphRunOutline(
            (*run).fontFace,
            (*run).fontEmSize * (*target).ppdip,
            (*run).glyphIndices,
            (*run).glyphAdvances,
            (*run).glyphOffsets,
            (*run).glyphCount,
            (*run).isSideways,
            ((*run).bidiLevel & 1 as UINT32) as BOOL,
            core::ptr::addr_of_mut!((*target).ID2D1SimplifiedGeometrySink_iface),
        );

        EndPath((*target).hdc);

        if hr == S_OK {
            let brush: HBRUSH = CreateSolidBrush(color);

            SelectObject((*target).hdc, (brush).cast());

            FillPath((*target).hdc);

            /* FIXME: one way to get affected rectangle bounds is to use region fill */
            if !bbox_ret.is_null() {
                *bbox_ret = target_rect;
            }

            DeleteObject((brush).cast());
        }

        SetWorldTransform((*target).hdc, core::ptr::addr_of!(identity));

        return hr;
    }

    m = (*target).m;
    scale.m22 = (*target).ppdip;
    scale.m11 = scale.m22;
    dwrite_matrix_multiply(core::ptr::addr_of_mut!(m), core::ptr::addr_of_mut!(scale));
    hr = IDWriteFactory7_CreateGlyphRunAnalysis(
        (*target).factory,
        run,
        core::ptr::addr_of_mut!(m),
        rendermode,
        measuring_mode,
        gridfitmode,
        (*target).antialiasmode,
        originX,
        originY,
        core::ptr::addr_of_mut!(analysis),
    );
    if hr < 0 {
        WARN!("failed to create analysis instance, 0x%08lx\n", hr);
        return hr;
    }

    SetRectEmpty(core::ptr::addr_of_mut!(bounds));
    texturetype = DWRITE_TEXTURE_ALIASED_1x1;
    hr = IDWriteGlyphRunAnalysis_GetAlphaTextureBounds(
        analysis,
        DWRITE_TEXTURE_ALIASED_1x1,
        core::ptr::addr_of_mut!(bounds),
    );
    if hr < 0
        || IsRectEmpty(core::ptr::addr_of_mut!(bounds) as LPCRECT) != 0
    {
        hr = IDWriteGlyphRunAnalysis_GetAlphaTextureBounds(
            analysis,
            DWRITE_TEXTURE_CLEARTYPE_3x1,
            core::ptr::addr_of_mut!(bounds),
        );
        if hr < 0 {
            WARN!("GetAlphaTextureBounds() failed, 0x%08lx\n", hr);
            IDWriteGlyphRunAnalysis_Release(analysis);
            return hr;
        }
        texturetype = DWRITE_TEXTURE_CLEARTYPE_3x1;
    }

    if IntersectRect(
        core::ptr::addr_of_mut!(target_rect),
        core::ptr::addr_of_mut!(target_rect) as LPCRECT,
        core::ptr::addr_of_mut!(bounds) as LPCRECT,
    ) != 0
    {
        let mut size: UINT32 = ((target_rect.right - target_rect.left)
            * (target_rect.bottom - target_rect.top)) as UINT32;
        let mut bitmap: *mut BYTE = core::ptr::null_mut();

        color = colorref_to_pixel_888(color) as COLORREF;
        if texturetype == DWRITE_TEXTURE_CLEARTYPE_3x1 {
            size = size.wrapping_mul(3 as UINT32);
        }
        bitmap = calloc(
            1 as size_t,
            size as size_t,
        ) as *mut BYTE;
        if bitmap.is_null() {
            IDWriteGlyphRunAnalysis_Release(analysis);
            return E_OUTOFMEMORY;
        }

        hr = IDWriteGlyphRunAnalysis_CreateAlphaTexture(
            analysis,
            texturetype,
            core::ptr::addr_of_mut!(target_rect),
            bitmap,
            size,
        );
        if hr == S_OK {
            /* blit to target dib */
            if texturetype == DWRITE_TEXTURE_ALIASED_1x1 {
                blit_8(
                    core::ptr::addr_of_mut!((*target).dib),
                    bitmap,
                    core::ptr::addr_of_mut!(target_rect),
                    color as DWORD,
                );
            } else {
                blit_subpixel_888(
                    core::ptr::addr_of_mut!((*target).dib),
                    (*target).size.cx as core::ffi::c_int,
                    bitmap,
                    core::ptr::addr_of_mut!(target_rect),
                    color as DWORD,
                );
            }

            if !bbox_ret.is_null() {
                *bbox_ret = target_rect;
            }
        }

        free(bitmap as *mut core::ffi::c_void);
    } else if !bbox_ret.is_null() {
        *bbox_ret = bounds;
    }

    IDWriteGlyphRunAnalysis_Release(analysis);

    return S_OK;
}

unsafe extern "system" fn rendertarget_GetMemoryDC(iface: *mut IDWriteBitmapRenderTarget1) -> HDC {
    let mut target: *mut rendertarget = impl_from_IDWriteBitmapRenderTarget1(iface);

    return (*target).hdc;
}
unsafe extern "system" fn rendertarget_GetPixelsPerDip(iface: *mut IDWriteBitmapRenderTarget1) -> f32 {
    let mut target: *mut rendertarget = impl_from_IDWriteBitmapRenderTarget1(iface);

    WINE_TRACE!("%p.\n", iface);

    return (*target).ppdip;
}

unsafe extern "system" fn rendertarget_SetPixelsPerDip(iface: *mut IDWriteBitmapRenderTarget1, ppdip: f32) -> HRESULT {
    let target: *mut rendertarget = impl_from_IDWriteBitmapRenderTarget1(iface);

    if ppdip <= 0.0f32 {
        return E_INVALIDARG;
    }

    (*target).ppdip = ppdip;
    return S_OK;
}
unsafe extern "system" fn rendertarget_GetCurrentTransform(iface: *mut IDWriteBitmapRenderTarget1, transform: *mut DWRITE_MATRIX) -> HRESULT {
    let mut target: *mut rendertarget = impl_from_IDWriteBitmapRenderTarget1(iface);

    *transform = (*target).m;
    return S_OK;
}

unsafe extern "system" fn rendertarget_SetCurrentTransform(
    iface: *mut IDWriteBitmapRenderTarget1,
    transform: *const DWRITE_MATRIX,
) -> HRESULT {
    let target: *mut rendertarget = impl_from_IDWriteBitmapRenderTarget1(iface);
    WINE_TRACE!("%p, %p.\n", iface, transform);
    (*target).m = if !transform.is_null() {
        *transform
    } else {
        identity
    };
    return S_OK;
}

unsafe extern "system" fn rendertarget_GetSize(iface: *mut IDWriteBitmapRenderTarget1, size: *mut SIZE) -> HRESULT {
    let mut target: *mut rendertarget = impl_from_IDWriteBitmapRenderTarget1(iface);

    *size = (*target).size;
    return S_OK;
}

unsafe extern "system" fn rendertarget_Resize(
    iface: *mut IDWriteBitmapRenderTarget1,
    width: UINT32,
    height: UINT32,
) -> HRESULT {
    let mut target: *mut rendertarget = impl_from_IDWriteBitmapRenderTarget1(iface);

    if (*target).size.cx as UINT32 == width && (*target).size.cy as UINT32 == height {
        return S_OK;
    }

    return create_target_dibsection(target, width, height);
}

unsafe extern "system" fn rendertarget_GetTextAntialiasMode(iface: *mut IDWriteBitmapRenderTarget1) -> DWRITE_TEXT_ANTIALIAS_MODE {
    let mut target: *mut rendertarget = impl_from_IDWriteBitmapRenderTarget1(iface);

    TRACE!("%p.\n", iface);

    return (*target).antialiasmode;
}

unsafe extern "system" fn rendertarget_SetTextAntialiasMode(iface: *mut IDWriteBitmapRenderTarget1, mode: DWRITE_TEXT_ANTIALIAS_MODE) -> HRESULT {
    let mut target: *mut rendertarget = impl_from_IDWriteBitmapRenderTarget1(iface);

    if mode as DWORD > DWRITE_TEXT_ANTIALIAS_MODE_GRAYSCALE {
        return E_INVALIDARG;
    }

    (*target).antialiasmode = mode;
    return S_OK;
}

unsafe extern "C" fn create_rendertarget(
    mut factory: *mut IDWriteFactory7,
    mut hdc: HDC,
    mut width: UINT32,
    mut height: UINT32,
    mut ret: *mut *mut IDWriteBitmapRenderTarget,
) -> HRESULT {
    let mut target: *mut rendertarget = core::ptr::null_mut::<rendertarget>();
    let mut hr: HRESULT = 0;

    *ret = core::ptr::null_mut::<IDWriteBitmapRenderTarget>();

    target = malloc(core::mem::size_of::<rendertarget>() as size_t) as *mut rendertarget;
    if target.is_null() {
        return E_OUTOFMEMORY;
    }

    (*target).IDWriteBitmapRenderTarget1_iface.lpVtbl = core::ptr::addr_of!(rendertargetvtbl);
    (*target).ID2D1SimplifiedGeometrySink_iface.lpVtbl = core::ptr::addr_of!(rendertargetsinkvtbl);
    (*target).refcount = 1;

    (*target).hdc = CreateCompatibleDC(hdc);
    SetGraphicsMode((*target).hdc, (GM_ADVANCED as i32));
    hr = create_target_dibsection(target, width, height);
    if hr < 0 {
        IDWriteBitmapRenderTarget1_Release(core::ptr::addr_of_mut!((*target).IDWriteBitmapRenderTarget1_iface));
        return hr;
    }

    (*target).m = identity;
    (*target).ppdip = GetDeviceCaps((*target).hdc, (LOGPIXELSX as i32)) as core::ffi::c_float / 96.0f32;
    (*target).antialiasmode = DWRITE_TEXT_ANTIALIAS_MODE_CLEARTYPE;
    (*target).factory = factory;
    IDWriteFactory7_AddRef(factory);

    *ret = core::ptr::addr_of_mut!((*target).IDWriteBitmapRenderTarget1_iface) as *mut IDWriteBitmapRenderTarget;

    return S_OK;
}
unsafe extern "system" fn gdiinterop_QueryInterface(iface: *mut IDWriteGdiInterop1, riid: REFIID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualIID!(riid, core::ptr::addr_of!(IID_IDWriteGdiInterop1)) != 0 ||
        IsEqualIID!(riid, core::ptr::addr_of!(IID_IDWriteGdiInterop)) != 0 ||
        IsEqualIID!(riid, core::ptr::addr_of!(IID_IUnknown)) != 0
    {
        *obj = iface as *mut core::ffi::c_void;
        IDWriteGdiInterop1_AddRef(iface);
        return S_OK;
    }

    WARN!("%s not implemented.\n", debugstr_guid(riid));

    *obj = core::ptr::null_mut();
    return E_NOINTERFACE;
}
unsafe extern "system" fn gdiinterop_AddRef(iface: *mut IDWriteGdiInterop1) -> ULONG {
    let interop: *mut gdiinterop = impl_from_IDWriteGdiInterop1(iface);
    let refcount: LONG = InterlockedIncrement(
        core::ptr::addr_of_mut!((*interop).refcount) as *mut ::core::ffi::c_long,
    ) as LONG;
    WINE_TRACE!("%p, refcount %lu.\n", iface, refcount);
    return refcount as ULONG;
}
unsafe extern "system" fn gdiinterop_Release(iface: *mut IDWriteGdiInterop1) -> ULONG {
    let interop: *mut gdiinterop = impl_from_IDWriteGdiInterop1(iface);
    let refcount: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*interop).refcount));

    if refcount == 0 {
        IDWriteFactory7_UnregisterFontFileLoader((*interop).factory, core::ptr::addr_of_mut!((*interop).IDWriteFontFileLoader_iface));
        factory_detach_gdiinterop((*interop).factory, iface);
        free(interop as *mut core::ffi::c_void);
    }

    return refcount as ULONG;
}
unsafe extern "system" fn gdiinterop_CreateFontFromLOGFONT(
    iface: *mut IDWriteGdiInterop1,
    logfont: *const LOGFONTW,
    font: *mut *mut IDWriteFont,
) -> HRESULT {
    return IDWriteGdiInterop1_CreateFontFromLOGFONT(iface, logfont, core::ptr::null_mut(), font);
}

unsafe extern "system" fn gdiinterop_ConvertFontToLOGFONT(
    iface: *mut IDWriteGdiInterop1,
    font: *mut IDWriteFont,
    logfont: *mut LOGFONTW,
    is_systemfont: *mut BOOL,
) -> HRESULT {
    let mut loader: *mut IDWriteFontFileLoader = core::ptr::null_mut();
    let mut file: *mut IDWriteFontFile = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    *is_systemfont = (FALSE as i32);

    memset(
        logfont as *mut core::ffi::c_void,
        0,
        core::mem::size_of::<LOGFONTW>() as usize,
    );

    file = get_fontfile_from_font(font);

    if font.is_null() || file.is_null() {
        return E_INVALIDARG;
    }

    hr = IDWriteFontFile_GetLoader(file, core::ptr::addr_of_mut!(loader));
    if hr < 0 {
        return hr;
    }

    *is_systemfont = (loader == get_local_fontfile_loader()) as i32 as BOOL;
    IDWriteFontFileLoader_Release(loader);

    get_logfont_from_font(font, logfont);
    (*logfont).lfCharSet = DEFAULT_CHARSET as BYTE;
    (*logfont).lfOutPrecision = OUT_OUTLINE_PRECIS as BYTE;

    return hr;
}

unsafe extern "system" fn gdiinterop_ConvertFontFaceToLOGFONT(iface: *mut IDWriteGdiInterop1, fontface: *mut IDWriteFontFace, logfont: *mut LOGFONTW) -> HRESULT {
    WINE_TRACE!("%p, %p, %p.\n", iface, fontface, logfont);

    memset(
        logfont as *mut core::ffi::c_void,
        0,
        core::mem::size_of::<LOGFONTW>() as usize,
    );

    if fontface.is_null() {
        return E_INVALIDARG;
    }

    get_logfont_from_fontface(fontface, logfont);
    (*logfont).lfCharSet = DEFAULT_CHARSET as BYTE;
    (*logfont).lfOutPrecision = OUT_OUTLINE_PRECIS as BYTE;

    return S_OK;
}

unsafe extern "system" fn gdiinterop_CreateFontFaceFromHdc(
    iface: *mut IDWriteGdiInterop1,
    hdc: HDC,
    fontface: *mut *mut IDWriteFontFace,
) -> HRESULT {
    let interop: *mut gdiinterop = impl_from_IDWriteGdiInterop1(iface);
    let mut info: font_realization_info = font_realization_info {
        size: 0,
        flags: 0,
        cache_num: 0,
        instance_id: 0,
        file_count: 0,
        face_index: 0,
        simulations: 0,
    };
    let mut fileinfo: *mut font_fileinfo = core::ptr::null_mut();
    let mut filetype: DWRITE_FONT_FILE_TYPE = core::mem::zeroed();
    let mut facetype: DWRITE_FONT_FACE_TYPE = core::mem::zeroed();
    let mut file: *mut IDWriteFontFile = core::ptr::null_mut();
    let mut is_supported: BOOL = 0;
    let mut facenum: UINT32 = 0;
    let mut needed: SIZE_T = 0;
    let mut hr: HRESULT = 0;

    TRACE!("%p, %p, %p.\n", iface, hdc, fontface);

    *fontface = core::ptr::null_mut();

    if hdc.is_null() {
        return E_INVALIDARG;
    }

    /* get selected font id  */
    info.size = core::mem::size_of::<font_realization_info>() as DWORD;
    if GetFontRealizationInfo(hdc, core::ptr::addr_of_mut!(info)) == 0 {
        WARN!("failed to get selected font id\n");
        return E_FAIL;
    }

    needed = 0 as SIZE_T;
    GetFontFileInfo(
        info.instance_id,
        0 as DWORD,
        core::ptr::null_mut(),
        0 as SIZE_T,
        core::ptr::addr_of_mut!(needed),
    );
    if needed == 0 as SIZE_T {
        WARN!("failed to get font file info size\n");
        return E_FAIL;
    }

    fileinfo = malloc(needed as size_t) as *mut font_fileinfo;
    if fileinfo.is_null() {
        return E_OUTOFMEMORY;
    }

    if GetFontFileInfo(
        info.instance_id,
        0 as DWORD,
        fileinfo,
        needed,
        core::ptr::addr_of_mut!(needed),
    ) == 0
    {
        free(fileinfo as *mut core::ffi::c_void);
        return E_FAIL;
    }

    if *(core::ptr::addr_of_mut!((*fileinfo).path) as *mut WCHAR) != 0 {
        hr = IDWriteFactory7_CreateFontFileReference(
            (*interop).factory,
            core::ptr::addr_of_mut!((*fileinfo).path) as *mut WCHAR,
            core::ptr::addr_of_mut!((*fileinfo).writetime),
            core::ptr::addr_of_mut!(file),
        );
    } else {
        hr = IDWriteFactory7_CreateCustomFontFileReference(
            (*interop).factory,
            core::ptr::addr_of_mut!(info.instance_id) as *const core::ffi::c_void,
            core::mem::size_of::<DWORD>() as UINT32,
            core::ptr::addr_of_mut!((*interop).IDWriteFontFileLoader_iface),
            core::ptr::addr_of_mut!(file),
        );
    }

    free(fileinfo as *mut core::ffi::c_void);
    if hr < 0 {
        return hr;
    }

    is_supported = FALSE as BOOL;
    hr = IDWriteFontFile_Analyze(
        file,
        core::ptr::addr_of_mut!(is_supported),
        core::ptr::addr_of_mut!(filetype),
        core::ptr::addr_of_mut!(facetype),
        core::ptr::addr_of_mut!(facenum),
    );
    if hr >= 0 {
        if is_supported != 0 {
            /* Simulations flags values match DWRITE_FONT_SIMULATIONS */
            hr = IDWriteFactory7_CreateFontFace(
                (*interop).factory,
                facetype,
                1 as UINT32,
                core::ptr::addr_of_mut!(file),
                info.face_index as UINT32,
                info.simulations as DWRITE_FONT_SIMULATIONS,
                fontface,
            );
        } else {
            hr = DWRITE_E_FILEFORMAT;
        }
    }

    IDWriteFontFile_Release(file);
    return hr;
}

unsafe extern "system" fn gdiinterop_CreateBitmapRenderTarget(iface: *mut IDWriteGdiInterop1, hdc: HDC, width: UINT32, height: UINT32, target: *mut *mut IDWriteBitmapRenderTarget) -> HRESULT {
    let interop: *mut gdiinterop = impl_from_IDWriteGdiInterop1(iface);

    return create_rendertarget((*interop).factory, hdc, width, height, target);
}

unsafe extern "system" fn gdiinterop1_CreateFontFromLOGFONT(iface: *mut IDWriteGdiInterop1, logfont: *const LOGFONTW, mut collection: *mut IDWriteFontCollection, font: *mut *mut IDWriteFont) -> HRESULT {
    let interop: *mut gdiinterop = impl_from_IDWriteGdiInterop1(iface);
    let mut family: *mut IDWriteFontFamily = core::ptr::null_mut();
    let mut style: DWRITE_FONT_STYLE;
    let mut exists: BOOL = (FALSE) as BOOL;
    let mut index: UINT32 = 0; // out-param of FindFamilyName below
    let mut hr: HRESULT;

    *font = core::ptr::null_mut();

    if logfont.is_null() {
        return E_INVALIDARG;
    }

    if !collection.is_null() {
        IDWriteFontCollection_AddRef(collection);
    } else {
        hr = IDWriteFactory5_GetSystemFontCollection((*interop).factory as *mut IDWriteFactory5, FALSE as BOOL, &raw mut collection as *mut *mut IDWriteFontCollection1, FALSE as BOOL);
        if hr < 0 {
            ERR!("failed to get system font collection: 0x%08lx.\n", hr);
            return hr;
        }
    }

    'done: {
        hr = IDWriteFontCollection_FindFamilyName(collection, &raw const (*logfont).lfFaceName as *const WCHAR, &raw mut index, &raw mut exists);
        if hr < 0 {
            break 'done;
        }

        if exists == 0 {
            hr = DWRITE_E_NOFONT;
            break 'done;
        }

        hr = IDWriteFontCollection_GetFontFamily(collection, index, &raw mut family);
        if hr < 0 {
            break 'done;
        }

        style = if (*logfont).lfItalic != 0 { DWRITE_FONT_STYLE_ITALIC } else { DWRITE_FONT_STYLE_NORMAL };
        hr = IDWriteFontFamily_GetFirstMatchingFont(family, (*logfont).lfWeight as DWRITE_FONT_WEIGHT, DWRITE_FONT_STRETCH_NORMAL, style, font);
        IDWriteFontFamily_Release(family);
    }

    IDWriteFontCollection_Release(collection);
    return hr;
}
unsafe extern "system" fn gdiinterop1_GetFontSignature_(iface: *mut IDWriteGdiInterop1, fontface: *mut IDWriteFontFace, fontsig: *mut FONTSIGNATURE) -> HRESULT {
    let _ = iface;
    return get_fontsig_from_fontface(fontface, fontsig);
}
unsafe extern "system" fn gdiinterop1_GetFontSignature(iface: *mut IDWriteGdiInterop1, font: *mut IDWriteFont, fontsig: *mut FONTSIGNATURE) -> HRESULT {
    if font.is_null() {
        return E_INVALIDARG;
    }

    return get_fontsig_from_font(font, fontsig);
}

unsafe extern "system" fn gdiinterop1_GetMatchingFontsByLOGFONT(
    iface: *mut IDWriteGdiInterop1,
    logfont: *const LOGFONTW,
    fontset: *mut IDWriteFontSet,
    subset: *mut *mut IDWriteFontSet,
) -> HRESULT {
    let mut property: DWRITE_FONT_PROPERTY = DWRITE_FONT_PROPERTY {
        propertyId: DWRITE_FONT_PROPERTY_ID_NONE,
        propertyValue: ::core::ptr::null::<WCHAR>(),
        localeName: ::core::ptr::null::<WCHAR>(),
    };

    if logfont.is_null() || fontset.is_null() {
        return E_INVALIDARG;
    }

    property.propertyId = DWRITE_FONT_PROPERTY_ID_WIN32_FAMILY_NAME;
    property.propertyValue = &raw const (*logfont).lfFaceName as *const WCHAR;
    property.localeName = RUSTCONV_WSTR_96A296D224F2.as_ptr();

    return IDWriteFontSet_GetMatchingFonts(fontset, &raw mut property, 1, subset);
}

unsafe extern "system" fn memresourcestream_QueryInterface(iface: *mut IDWriteFontFileStream, riid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {

    if IsEqualIID!(&raw const IID_IDWriteFontFileStream, riid) != 0 || IsEqualIID!(&raw const IID_IUnknown, riid) != 0 {
        *out = iface as *mut core::ffi::c_void;
        IDWriteFontFileStream_AddRef(iface);
        return S_OK;
    }

    *out = core::ptr::null_mut();
    WARN!("Unsupported interface %s.\n", debugstr_guid(riid));
    return E_NOINTERFACE;
}
unsafe extern "system" fn memresourcestream_AddRef(mut iface: *mut IDWriteFontFileStream) -> ULONG {
    let mut stream: *mut memresource_stream = impl_from_IDWriteFontFileStream(iface);
    let mut refcount: ULONG = InterlockedIncrement(
        core::ptr::addr_of_mut!((*stream).refcount) as *mut core::ffi::c_long,
    ) as ULONG;
    WINE_TRACE!("%p, refcount %ld.\n", iface, refcount);
    return refcount;
}

unsafe extern "system" fn memresourcestream_Release(iface: *mut IDWriteFontFileStream) -> ULONG {
    let stream: *mut memresource_stream = impl_from_IDWriteFontFileStream(iface);
    let refcount: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*stream).refcount) as *mut core::ffi::c_long,
    ) as ULONG;
    WINE_TRACE!("%p, refcount %ld.\n", iface, refcount);
    if refcount == 0 {
        free(stream as *mut core::ffi::c_void);
    }
    return refcount;
}
unsafe extern "system" fn memresourcestream_ReadFileFragment(
    mut iface: *mut IDWriteFontFileStream,
    mut fragment_start: *mut *const ::core::ffi::c_void,
    mut offset: UINT64,
    mut fragment_size: UINT64,
    mut fragment_context: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let mut stream: *mut memresource_stream = impl_from_IDWriteFontFileStream(iface);
    let mut fileinfo: font_fileinfo = font_fileinfo {
        writetime: _FILETIME {
            dwLowDateTime: 0,
            dwHighDateTime: 0,
        },
        size: _LARGE_INTEGER {
            __bindgen_anon_1: _LARGE_INTEGER__bindgen_ty_1 { LowPart: 0,
                HighPart: 0,
            },
        },
        path: [0; 1],
    };
    let mut fragment: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    WINE_TRACE!("%p, %p, %s, %s, %p.\n", iface, fragment_start, wine_dbgstr_longlong(offset as ULONGLONG), wine_dbgstr_longlong(fragment_size as ULONGLONG), fragment_context);
    *fragment_context = core::ptr::null_mut();
    *fragment_start = ::core::ptr::null::<::core::ffi::c_void>();
    if GetFontFileInfo(
        (*stream).key,
        0 as DWORD,
        &raw mut fileinfo,
        ::core::mem::size_of::<font_fileinfo>() as SIZE_T,
        ::core::ptr::null_mut::<SIZE_T>(),
    ) == 0
    {
        return E_INVALIDARG;
    }
    if offset >= (fileinfo.size.QuadPart - 1 as LONGLONG) as UINT64
        || fragment_size > (fileinfo.size.QuadPart as UINT64).wrapping_sub(offset)
    {
        return E_INVALIDARG;
    }
    fragment = malloc(fragment_size as size_t);
    if fragment.is_null() {
        return E_OUTOFMEMORY;
    }
    if GetFontFileData(
        (*stream).key,
        0 as DWORD,
        offset,
        fragment,
        fragment_size as SIZE_T,
    ) == 0
    {
        free(fragment);
        return E_FAIL;
    }
    *fragment_context = fragment;
    *fragment_start = *fragment_context;
    return S_OK;
}

unsafe extern "system" fn memresourcestream_ReleaseFileFragment(iface: *mut IDWriteFontFileStream, fragment_context: *mut core::ffi::c_void) {
    free(fragment_context);
}

unsafe extern "system" fn memresourcestream_GetFileSize(iface: *mut IDWriteFontFileStream, size: *mut UINT64) -> HRESULT {
    let stream: *mut memresource_stream = impl_from_IDWriteFontFileStream(iface);
    let mut fileinfo: font_fileinfo = core::mem::zeroed();

    if GetFontFileInfo(
        (*stream).key,
        0,
        core::ptr::addr_of_mut!(fileinfo),
        core::mem::size_of::<font_fileinfo>() as SIZE_T,
        core::ptr::null_mut(),
    ) == 0
    {
        return E_INVALIDARG;
    }

    *size = fileinfo.size.QuadPart as UINT64;

    return S_OK;
}
unsafe extern "system" fn memresourcestream_GetLastWriteTime(
    iface: *mut IDWriteFontFileStream,
    last_writetime: *mut UINT64,
) -> HRESULT {
    // TRACE("%p, %p.\n", iface, last_writetime);
    E_NOTIMPL
}

unsafe extern "system" fn memresourceloader_QueryInterface(iface: *mut IDWriteFontFileLoader, riid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualIID!(core::ptr::addr_of!(IID_IDWriteFontFileLoader) as *const IID, riid) != 0 || IsEqualIID!(core::ptr::addr_of!(IID_IUnknown) as *const IID, riid) != 0 {
        *out = iface as *mut core::ffi::c_void;
        IDWriteFontFileLoader_AddRef(iface);
        return S_OK;
    }

    *out = core::ptr::null_mut();
    WARN!("Unsupported interface %s.\n", debugstr_guid(riid));
    return E_NOINTERFACE;
}
unsafe extern "system" fn memresourceloader_AddRef(
    iface: *mut IDWriteFontFileLoader,
) -> ULONG {
    2
}
unsafe extern "system" fn memresourceloader_Release(
    iface: *mut IDWriteFontFileLoader,
) -> ULONG {
    1
}

unsafe extern "system" fn memresourceloader_CreateStreamFromKey(iface: *mut IDWriteFontFileLoader, key: *const core::ffi::c_void, key_size: UINT32, ret: *mut *mut IDWriteFontFileStream) -> HRESULT {
    let mut stream: *mut memresource_stream;

    *ret = core::ptr::null_mut();

    if key.is_null() || key_size != core::mem::size_of::<DWORD>() as UINT32 {
        return E_INVALIDARG;
    }

    stream = malloc(core::mem::size_of::<memresource_stream>() as size_t) as *mut memresource_stream;
    if stream.is_null() {
        return E_OUTOFMEMORY;
    }

    (*stream).IDWriteFontFileStream_iface.lpVtbl = &memresourcestreamvtbl;
    (*stream).refcount = 1;
    memcpy(core::ptr::addr_of_mut!((*stream).key) as *mut core::ffi::c_void, key, core::mem::size_of::<DWORD>() as size_t);

    *ret = core::ptr::addr_of_mut!((*stream).IDWriteFontFileStream_iface);

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn create_gdiinterop(mut factory: *mut IDWriteFactory7, mut ret: *mut *mut IDWriteGdiInterop1) -> HRESULT {
    let mut interop: *mut gdiinterop = ::core::ptr::null_mut::<gdiinterop>();
    *ret = ::core::ptr::null_mut::<IDWriteGdiInterop1>();
    interop = malloc(::core::mem::size_of::<gdiinterop>() as size_t) as *mut gdiinterop;
    if interop.is_null() {
        return E_OUTOFMEMORY;
    }
    (*interop).IDWriteGdiInterop1_iface.lpVtbl = &raw const gdiinteropvtbl;
    (*interop).IDWriteFontFileLoader_iface.lpVtbl = &raw const memresourceloadervtbl;
    (*interop).refcount = 1 as LONG;
    (*interop).factory = factory;
    IDWriteFactory7_AddRef((*interop).factory);
    IDWriteFactory7_RegisterFontFileLoader(factory, &raw mut (*interop).IDWriteFontFileLoader_iface);
    *ret = &raw mut (*interop).IDWriteGdiInterop1_iface;
    return S_OK;
}

// COM vtable tables — generated from gdiinterop.c by vtbl_gen.py
/// gdiinterop.c:219 `static const ID2D1SimplifiedGeometrySinkVtbl rendertargetsinkvtbl`  (slot order: rust:types_amd64.rs)
pub static rendertargetsinkvtbl: ID2D1SimplifiedGeometrySinkVtbl = ID2D1SimplifiedGeometrySinkVtbl {
    QueryInterface: Some(rendertarget_sink_QueryInterface),
    AddRef: Some(rendertarget_sink_AddRef),
    Release: Some(rendertarget_sink_Release),
    SetFillMode: Some(rendertarget_sink_SetFillMode),
    SetSegmentFlags: Some(rendertarget_sink_SetSegmentFlags),
    BeginFigure: Some(rendertarget_sink_BeginFigure),
    AddLines: Some(rendertarget_sink_AddLines),
    AddBeziers: Some(rendertarget_sink_AddBeziers),
    EndFigure: Some(rendertarget_sink_EndFigure),
    Close: Some(rendertarget_sink_Close),
};

/// gdiinterop.c:592 `static const IDWriteBitmapRenderTarget1Vtbl rendertargetvtbl`  (slot order: rust:types_amd64.rs)
pub static rendertargetvtbl: IDWriteBitmapRenderTarget1Vtbl = IDWriteBitmapRenderTarget1Vtbl {
    QueryInterface: Some(rendertarget_QueryInterface),
    AddRef: Some(rendertarget_AddRef),
    Release: Some(rendertarget_Release),
    DrawGlyphRun: Some(rendertarget_DrawGlyphRun),
    GetMemoryDC: Some(rendertarget_GetMemoryDC),
    GetPixelsPerDip: Some(rendertarget_GetPixelsPerDip),
    SetPixelsPerDip: Some(rendertarget_SetPixelsPerDip),
    GetCurrentTransform: Some(rendertarget_GetCurrentTransform),
    SetCurrentTransform: Some(rendertarget_SetCurrentTransform),
    GetSize: Some(rendertarget_GetSize),
    Resize: Some(rendertarget_Resize),
    GetTextAntialiasMode: Some(rendertarget_GetTextAntialiasMode),
    SetTextAntialiasMode: Some(rendertarget_SetTextAntialiasMode),
};

/// gdiinterop.c:930 `static const IDWriteGdiInterop1Vtbl gdiinteropvtbl`  (slot order: rust:types_amd64.rs)
pub static gdiinteropvtbl: IDWriteGdiInterop1Vtbl = IDWriteGdiInterop1Vtbl {
    QueryInterface: Some(gdiinterop_QueryInterface),
    AddRef: Some(gdiinterop_AddRef),
    Release: Some(gdiinterop_Release),
    CreateFontFromLOGFONT: Some(gdiinterop_CreateFontFromLOGFONT),
    ConvertFontToLOGFONT: Some(gdiinterop_ConvertFontToLOGFONT),
    ConvertFontFaceToLOGFONT: Some(gdiinterop_ConvertFontFaceToLOGFONT),
    CreateFontFaceFromHdc: Some(gdiinterop_CreateFontFaceFromHdc),
    CreateBitmapRenderTarget: Some(gdiinterop_CreateBitmapRenderTarget),
    IDWriteGdiInterop1_CreateFontFromLOGFONT: Some(gdiinterop1_CreateFontFromLOGFONT),
    GetFontSignature_: Some(gdiinterop1_GetFontSignature_),
    GetFontSignature: Some(gdiinterop1_GetFontSignature),
    GetMatchingFontsByLOGFONT: Some(gdiinterop1_GetMatchingFontsByLOGFONT),
};

/// gdiinterop.c:1045 `static const IDWriteFontFileStreamVtbl memresourcestreamvtbl`  (slot order: rust:types_amd64.rs)
pub static memresourcestreamvtbl: IDWriteFontFileStreamVtbl = IDWriteFontFileStreamVtbl {
    QueryInterface: Some(memresourcestream_QueryInterface),
    AddRef: Some(memresourcestream_AddRef),
    Release: Some(memresourcestream_Release),
    ReadFileFragment: Some(memresourcestream_ReadFileFragment),
    ReleaseFileFragment: Some(memresourcestream_ReleaseFileFragment),
    GetFileSize: Some(memresourcestream_GetFileSize),
    GetLastWriteTime: Some(memresourcestream_GetLastWriteTime),
};

/// gdiinterop.c:1105 `static const IDWriteFontFileLoaderVtbl memresourceloadervtbl`  (slot order: rust:types_amd64.rs)
pub static memresourceloadervtbl: IDWriteFontFileLoaderVtbl = IDWriteFontFileLoaderVtbl {
    QueryInterface: Some(memresourceloader_QueryInterface),
    AddRef: Some(memresourceloader_AddRef),
    Release: Some(memresourceloader_Release),
    CreateStreamFromKey: Some(memresourceloader_CreateStreamFromKey),
};
