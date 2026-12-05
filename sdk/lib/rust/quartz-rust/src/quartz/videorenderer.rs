use crate::quartz::filtergraph::filter;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_1B2EE0077E5A: [u16; 3] = [0x0049u16, 0x006E, 0x0000];
pub static RUSTCONV_WSTR_672398BDC9EA: [u16; 6] = [0x0049u16, 0x006E, 0x0070, 0x0075, 0x0074, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut renderer_ops: strmbase_renderer_ops = unsafe {
    strmbase_renderer_ops {
        renderer_query_accept: Some(
            video_renderer_query_accept
                as unsafe extern "C" fn(*mut strmbase_renderer, *const AM_MEDIA_TYPE) -> HRESULT,
        ),
        renderer_render: Some(
            video_renderer_render
                as unsafe extern "C" fn(*mut strmbase_renderer, *mut IMediaSample) -> HRESULT,
        ),
        renderer_init_stream: Some(
            video_renderer_init_stream as unsafe extern "C" fn(*mut strmbase_renderer) -> (),
        ),
        renderer_start_stream: None,
        renderer_stop_stream: Some(
            video_renderer_stop_stream as unsafe extern "C" fn(*mut strmbase_renderer) -> (),
        ),
        renderer_connect: Some(
            video_renderer_connect
                as unsafe extern "C" fn(*mut strmbase_renderer, *const AM_MEDIA_TYPE) -> HRESULT,
        ),
        renderer_disconnect: None,
        renderer_destroy: Some(
            video_renderer_destroy as unsafe extern "C" fn(*mut strmbase_renderer) -> (),
        ),
        renderer_query_interface: Some(
            video_renderer_query_interface
                as unsafe extern "C" fn(
                    *mut strmbase_renderer,
                    *const IID,
                    *mut *mut ::core::ffi::c_void,
                ) -> HRESULT,
        ),
        renderer_pin_query_interface: Some(
            video_renderer_pin_query_interface
                as unsafe extern "C" fn(
                    *mut strmbase_renderer,
                    *const IID,
                    *mut *mut ::core::ffi::c_void,
                ) -> HRESULT,
        ),
    }
};

static mut window_ops: video_window_ops = unsafe {
    video_window_ops {
        get_default_rect: Some(
            video_renderer_get_default_rect
                as unsafe extern "C" fn(*mut video_window, *mut RECT) -> (),
        ),
        get_current_image: Some(
            video_renderer_get_current_image
                as unsafe extern "C" fn(*mut video_window, *mut LONG, *mut LONG) -> HRESULT,
        ),
    }
};

// WINE_DEFAULT_DEBUG_CHANNEL(quartz): debug-channel macro, handled by the crate's logging setup.

#[repr(C)]
pub struct video_renderer {
    pub renderer: strmbase_renderer,
    pub window: video_window,
    pub IOverlay_iface: IOverlay,
    pub VideoWidth: LONG,
    pub VideoHeight: LONG,
    pub FullScreenMode: LONG,
    pub saved_style: DWORD,
}


unsafe extern "C" fn impl_from_video_window(iface: *mut video_window) -> *mut video_renderer {
    return CONTAINING_RECORD!(iface, video_renderer, window);
}

unsafe extern "C" fn impl_from_strmbase_renderer(iface: *mut strmbase_renderer) -> *mut video_renderer {
    return CONTAINING_RECORD!(iface, video_renderer, renderer);
}

unsafe extern "C" fn impl_from_IVideoWindow(mut iface: *mut IVideoWindow) -> *mut video_renderer {
    return (iface as *mut u8).sub(
        core::mem::offset_of!(video_renderer, window.IVideoWindow_iface),
    ) as *mut video_renderer;
}

unsafe extern "C" fn get_bitmap_header(mt: *const AM_MEDIA_TYPE) -> *const BITMAPINFOHEADER {
    if IsEqualGUID!(&raw const (*mt).formattype, &raw const FORMAT_VideoInfo) != false {
        return &raw const (*((*mt).pbFormat as *const VIDEOINFOHEADER)).bmiHeader;
    } else {
        return &raw const (*((*mt).pbFormat as *const VIDEOINFOHEADER2)).bmiHeader;
    }
}

unsafe extern "C" fn VideoRenderer_AutoShowWindow(This: *mut video_renderer) {
    if (*This).window.AutoShow != 0 {
        ShowWindow((*This).window.hwnd, (SW_SHOW as i32));
    }
}

unsafe extern "C" fn video_renderer_render(
    iface: *mut strmbase_renderer,
    pSample: *mut IMediaSample,
) -> HRESULT {
    let filter: *mut video_renderer = impl_from_strmbase_renderer(iface);
    let mut src: RECT = (*filter).window.src;
    let mut dst: RECT = (*filter).window.dst;
    let mut pbSrcStream: LPBYTE = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    let mut dc: HDC = core::ptr::null_mut();

    hr = IMediaSample_GetPointer(pSample, core::ptr::addr_of_mut!(pbSrcStream));
    if hr < 0 {
        ERR!("Failed to get buffer pointer, hr %#lx.\n", hr);
        return hr;
    }

    dc = GetDC((*filter).window.hwnd);
    StretchDIBits(
        dc,
        dst.left,
        dst.top,
        dst.right - dst.left,
        dst.bottom - dst.top,
        src.left,
        src.top,
        src.right - src.left,
        src.bottom - src.top,
        pbSrcStream as *const core::ffi::c_void,
        get_bitmap_header(core::ptr::addr_of_mut!((*filter).renderer.sink.pin.mt)) as *mut BITMAPINFO,
        DIB_RGB_COLORS as UINT,
        SRCCOPY as DWORD,
    );
    ReleaseDC((*filter).window.hwnd, dc);

    return S_OK;
}

unsafe extern "C" fn video_renderer_query_accept(
    iface: *mut strmbase_renderer,
    mt: *const AM_MEDIA_TYPE,
) -> HRESULT {
    if !IsEqualGUID!(core::ptr::addr_of!((*mt).majortype), core::ptr::addr_of!(MEDIATYPE_Video)) {
        return S_FALSE;
    }

    if !IsEqualGUID!(core::ptr::addr_of!((*mt).subtype), core::ptr::addr_of!(MEDIASUBTYPE_RGB32))
        && !IsEqualGUID!(core::ptr::addr_of!((*mt).subtype), core::ptr::addr_of!(MEDIASUBTYPE_RGB24))
        && !IsEqualGUID!(core::ptr::addr_of!((*mt).subtype), core::ptr::addr_of!(MEDIASUBTYPE_RGB565))
        && !IsEqualGUID!(core::ptr::addr_of!((*mt).subtype), core::ptr::addr_of!(MEDIASUBTYPE_RGB8))
    {
        return S_FALSE;
    }

    if !IsEqualGUID!(core::ptr::addr_of!((*mt).formattype), core::ptr::addr_of!(FORMAT_VideoInfo))
        && !IsEqualGUID!(core::ptr::addr_of!((*mt).formattype), core::ptr::addr_of!(FORMAT_VideoInfo2))
    {
        return S_FALSE;
    }

    return S_OK;
}

unsafe extern "C" fn video_renderer_destroy(iface: *mut strmbase_renderer) {
    let filter: *mut video_renderer = impl_from_strmbase_renderer(iface);

    video_window_cleanup(core::ptr::addr_of_mut!((*filter).window));
    strmbase_renderer_cleanup(core::ptr::addr_of_mut!((*filter).renderer));
    free(filter as *mut core::ffi::c_void);
}

unsafe extern "C" fn video_renderer_query_interface(
    iface: *mut strmbase_renderer,
    iid: *const IID,
    out: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let filter: *mut video_renderer = impl_from_strmbase_renderer(iface);

    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IBasicVideo)) != false {
        *out = core::ptr::addr_of_mut!((*filter).window.IBasicVideo_iface) as *mut ::core::ffi::c_void;
    } else if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IVideoWindow)) != false {
        *out = core::ptr::addr_of_mut!((*filter).window.IVideoWindow_iface) as *mut ::core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*out as *mut IUnknown);
    return S_OK;
}

unsafe extern "C" fn video_renderer_pin_query_interface(iface: *mut strmbase_renderer, iid: REFIID, out: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let filter: *mut video_renderer = impl_from_strmbase_renderer(iface);

    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IOverlay)) != false {
        *out = core::ptr::addr_of_mut!((*filter).IOverlay_iface) as *mut ::core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*out as *mut IUnknown);
    return S_OK;
}

unsafe extern "C" fn video_renderer_stop_stream(iface: *mut strmbase_renderer) {
    let This: *mut video_renderer = impl_from_strmbase_renderer(iface);

    if (*This).window.AutoShow != 0 {
        /* Black it out */
        RedrawWindow(
            (*This).window.hwnd,
            core::ptr::null::<RECT>(),
            core::ptr::null_mut(),
            (RDW_INVALIDATE | RDW_ERASE) as UINT,
        );
    }
}

unsafe extern "C" fn video_renderer_init_stream(iface: *mut strmbase_renderer) {
    let filter: *mut video_renderer = impl_from_strmbase_renderer(iface);

    VideoRenderer_AutoShowWindow(filter);
}

unsafe extern "C" fn video_renderer_connect(iface: *mut strmbase_renderer, mt: *const AM_MEDIA_TYPE) -> HRESULT {
    let filter: *mut video_renderer = impl_from_strmbase_renderer(iface);
    let bitmap_header: *const BITMAPINFOHEADER = get_bitmap_header(mt);
    let window: HWND = (*filter).window.hwnd;
    let mut rect: RECT = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };

    (*filter).VideoWidth = (*bitmap_header).biWidth;
    (*filter).VideoHeight = abs((*bitmap_header).biHeight as ::core::ffi::c_int) as LONG;
    SetRect(
        core::ptr::addr_of_mut!(rect),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        (*filter).VideoWidth as ::core::ffi::c_int,
        (*filter).VideoHeight as ::core::ffi::c_int,
    );
    (*filter).window.src = rect;

    AdjustWindowRectEx(
        core::ptr::addr_of_mut!(rect),
        GetWindowLongW(window, GWL_STYLE) as DWORD,
        (FALSE) as BOOL,
        GetWindowLongW(window, GWL_EXSTYLE) as DWORD,
    );
    SetWindowPos(
        window,
        core::ptr::null_mut(),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        rect.right as ::core::ffi::c_int - rect.left as ::core::ffi::c_int,
        rect.bottom as ::core::ffi::c_int - rect.top as ::core::ffi::c_int,
        (SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE) as UINT,
    );
    GetClientRect(window, core::ptr::addr_of_mut!((*filter).window.dst));

    return S_OK;
}

unsafe extern "C" fn video_renderer_get_default_rect(iface: *mut video_window, rect: *mut RECT) {
    let filter: *mut video_renderer = impl_from_video_window(iface);

    SetRect(rect, 0, 0, (*filter).VideoWidth, (*filter).VideoHeight);
}

unsafe extern "C" fn video_renderer_get_current_image(iface: *mut video_window, size: *mut LONG, image: *mut LONG) -> HRESULT {
    let filter: *mut video_renderer = impl_from_video_window(iface);
    let mut bih: *const BITMAPINFOHEADER = core::ptr::null();
    let mut image_size: usize = 0;
    let mut sample_data: *mut BYTE = core::ptr::null_mut();

    EnterCriticalSection(core::ptr::addr_of_mut!((*filter).renderer.filter.stream_cs));

    bih = get_bitmap_header(core::ptr::addr_of_mut!((*filter).renderer.sink.pin.mt));
    image_size = ((*bih).biWidth * (*bih).biHeight * ((*bih).biBitCount as LONG) / 8) as usize;

    if image.is_null() {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).renderer.filter.stream_cs));
        *size = (core::mem::size_of::<BITMAPINFOHEADER>() + image_size) as LONG;
        return S_OK;
    }

    if (*filter).renderer.filter.state != State_Paused {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).renderer.filter.stream_cs));
        return VFW_E_NOT_PAUSED;
    }

    if (*filter).renderer.current_sample.is_null() {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).renderer.filter.stream_cs));
        return E_UNEXPECTED;
    }

    if ((*size) as usize) < core::mem::size_of::<BITMAPINFOHEADER>() + image_size {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).renderer.filter.stream_cs));
        return E_OUTOFMEMORY;
    }

    memcpy(
        image as *mut core::ffi::c_void,
        bih as *const core::ffi::c_void,
        core::mem::size_of::<BITMAPINFOHEADER>(),
    );
    IMediaSample_GetPointer((*filter).renderer.current_sample, core::ptr::addr_of_mut!(sample_data));
    memcpy(
        (image as *mut core::ffi::c_char).add(core::mem::size_of::<BITMAPINFOHEADER>()) as *mut core::ffi::c_void,
        sample_data as *const core::ffi::c_void,
        image_size,
    );

    LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).renderer.filter.stream_cs));
    return S_OK;
}

unsafe extern "system" fn VideoWindow_get_FullScreenMode(iface: *mut IVideoWindow, FullScreenMode: *mut LONG) -> HRESULT {
    let This: *mut video_renderer = impl_from_IVideoWindow(iface);

    if FullScreenMode.is_null() {
        return E_POINTER;
    }

    *FullScreenMode = (*This).FullScreenMode;

    return S_OK;
}

unsafe extern "system" fn VideoWindow_put_FullScreenMode(iface: *mut IVideoWindow, fullscreen: LONG) -> HRESULT {
    let filter: *mut video_renderer = impl_from_IVideoWindow(iface);
    let window: HWND = (*filter).window.hwnd;
    WINE_FIXME!("filter %p, fullscreen %ld.\n", filter, fullscreen);

    if fullscreen == (*filter).FullScreenMode {
        return S_FALSE;
    }

    if fullscreen != 0 {
        (*filter).saved_style = GetWindowLongW(window, GWL_STYLE) as DWORD;
        ShowWindow(window, (SW_HIDE as i32));
        SetParent(window, core::ptr::null_mut());
        SetWindowLongW(window, GWL_STYLE, WS_POPUP as LONG);
        SetWindowPos(
            window,
            HWND_TOP,
            0 as i32,
            0 as i32,
            GetSystemMetrics((SM_CXSCREEN as i32)),
            GetSystemMetrics((SM_CYSCREEN as i32)),
            SWP_SHOWWINDOW as UINT,
        );
        GetWindowRect(window, core::ptr::addr_of_mut!((*filter).window.dst));
    } else {
        ShowWindow(window, (SW_HIDE as i32));
        SetParent(window, (*filter).window.hwndOwner);
        SetWindowLongW(window, GWL_STYLE, (*filter).saved_style as LONG);
        GetClientRect(window, core::ptr::addr_of_mut!((*filter).window.dst));
        SetWindowPos(
            window,
            core::ptr::null_mut(),
            (*filter).window.dst.left as i32,
            (*filter).window.dst.top as i32,
            (*filter).window.dst.right as i32,
            (*filter).window.dst.bottom as i32,
            (SWP_NOZORDER | SWP_SHOWWINDOW) as UINT,
        );
    }
    (*filter).FullScreenMode = fullscreen;

    return S_OK;
}

unsafe extern "C" fn impl_from_IOverlay(iface: *mut IOverlay) -> *mut video_renderer {
    return CONTAINING_RECORD!(iface, video_renderer, IOverlay_iface);
}

unsafe extern "system" fn overlay_QueryInterface(iface: *mut IOverlay, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let filter: *mut video_renderer = impl_from_IOverlay(iface);
    return IPin_QueryInterface(core::ptr::addr_of_mut!((*filter).renderer.sink.pin.IPin_iface), iid, out);
}

unsafe extern "system" fn overlay_AddRef(iface: *mut IOverlay) -> ULONG {
    let filter: *mut video_renderer = impl_from_IOverlay(iface);
    return IPin_AddRef(core::ptr::addr_of_mut!((*filter).renderer.sink.pin.IPin_iface));
}

unsafe extern "system" fn overlay_Release(iface: *mut IOverlay) -> ULONG {
    let mut filter: *mut video_renderer = impl_from_IOverlay(iface);
    return IPin_Release(core::ptr::addr_of_mut!((*filter).renderer.sink.pin.IPin_iface));
}
unsafe extern "system" fn overlay_GetPalette(
    iface: *mut IOverlay,
    count: *mut DWORD,
    palette: *mut *mut PALETTEENTRY,
) -> HRESULT {
    // FIXME("iface %p, count %p, palette %p, stub!\n", iface, count, palette);
    E_NOTIMPL
}
unsafe extern "system" fn overlay_SetPalette(
    iface: *mut IOverlay,
    count: DWORD,
    palette: *mut PALETTEENTRY,
) -> HRESULT {
    // FIXME("iface %p, count %lu, palette %p, stub!\n", iface, count, palette);
    E_NOTIMPL
}
unsafe extern "system" fn overlay_GetDefaultColorKey(
    iface: *mut IOverlay,
    key: *mut COLORKEY,
) -> HRESULT {
    // FIXME("iface %p, key %p, stub!\n", iface, key);
    E_NOTIMPL
}
unsafe extern "system" fn overlay_GetColorKey(
    iface: *mut IOverlay,
    key: *mut COLORKEY,
) -> HRESULT {
    // FIXME("iface %p, key %p, stub!\n", iface, key);
    E_NOTIMPL
}
unsafe extern "system" fn overlay_SetColorKey(
    iface: *mut IOverlay,
    key: *mut COLORKEY,
) -> HRESULT {
    // FIXME("iface %p, key %p, stub!\n", iface, key);
    E_NOTIMPL
}

unsafe extern "system" fn overlay_GetWindowHandle(iface: *mut IOverlay, window: *mut HWND) -> HRESULT {
    let filter: *mut video_renderer = impl_from_IOverlay(iface);

    *window = (*filter).window.hwnd;
    return S_OK;
}
unsafe extern "system" fn overlay_GetClipList(
    iface: *mut IOverlay,
    source: *mut RECT,
    dest: *mut RECT,
    region: *mut *mut RGNDATA,
) -> HRESULT {
    // FIXME("iface %p, source %p, dest %p, region %p, stub!\n", iface, source, dest, region);
    E_NOTIMPL
}
unsafe extern "system" fn overlay_GetVideoPosition(
    iface: *mut IOverlay,
    source: *mut RECT,
    dest: *mut RECT,
) -> HRESULT {
    // FIXME("iface %p, source %p, dest %p, stub!\n", iface, source, dest);
    E_NOTIMPL
}
unsafe extern "system" fn overlay_Advise(
    iface: *mut IOverlay,
    sink: *mut IOverlayNotify,
    flags: DWORD,
) -> HRESULT {
    // FIXME("iface %p, sink %p, flags %#lx, stub!\n", iface, sink, flags);
    E_NOTIMPL
}
unsafe extern "system" fn overlay_Unadvise(iface: *mut IOverlay) -> HRESULT {
    // FIXME("iface %p, stub!\n", iface);
    E_NOTIMPL
}
#[no_mangle]
pub unsafe extern "C" fn video_renderer_create(outer: *mut IUnknown, out: *mut *mut IUnknown) -> HRESULT {
    let mut object: *mut video_renderer = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    object = calloc(1, (core::mem::size_of::<video_renderer>()) as _) as *mut video_renderer;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    strmbase_renderer_init(
        core::ptr::addr_of_mut!((*object).renderer),
        outer,
        core::ptr::addr_of!(CLSID_VideoRenderer),
        RUSTCONV_WSTR_1B2EE0077E5A.as_ptr(),
        core::ptr::addr_of!(renderer_ops),
    );
    wcscpy(
        core::ptr::addr_of_mut!((*object).renderer.sink.pin.name) as *mut u16,
        RUSTCONV_WSTR_672398BDC9EA.as_ptr(),
    );

    (*object).IOverlay_iface.lpVtbl = core::ptr::addr_of!(overlay_vtbl);

    video_window_init(
        core::ptr::addr_of_mut!((*object).window),
        core::ptr::addr_of!(IVideoWindow_VTable),
        core::ptr::addr_of_mut!((*object).renderer.filter),
        core::ptr::addr_of_mut!((*object).renderer.sink.pin),
        core::ptr::addr_of!(window_ops),
    );

    hr = video_window_create_window(core::ptr::addr_of_mut!((*object).window));
    if hr < 0 {
        video_window_cleanup(core::ptr::addr_of_mut!((*object).window));
        strmbase_renderer_cleanup(core::ptr::addr_of_mut!((*object).renderer));
        free(object as *mut core::ffi::c_void);
        return hr;
    }

    WINE_TRACE!("Created video renderer %p.\n", object);

    *out = core::ptr::addr_of_mut!((*object).renderer.filter.IUnknown_inner) as *mut IUnknown;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn video_renderer_default_create(outer: *mut IUnknown, out: *mut *mut IUnknown) -> HRESULT {
    let mut hr: HRESULT;
    if {
        hr = vmr7_create(outer, out);
        hr
    } >= 0
    {
        return hr;
    }

    return video_renderer_create(outer, out);
}

// COM vtable tables — generated from videorenderer.c by vtbl_gen.py
/// videorenderer.c:321 `static const IVideoWindowVtbl IVideoWindow_VTable`  (slot order: rust:types_amd64.rs)
pub static IVideoWindow_VTable: IVideoWindowVtbl = IVideoWindowVtbl {
    QueryInterface: Some(BaseControlWindowImpl_QueryInterface),
    AddRef: Some(BaseControlWindowImpl_AddRef),
    Release: Some(BaseControlWindowImpl_Release),
    GetTypeInfoCount: Some(BaseControlWindowImpl_GetTypeInfoCount),
    GetTypeInfo: Some(BaseControlWindowImpl_GetTypeInfo),
    GetIDsOfNames: Some(BaseControlWindowImpl_GetIDsOfNames),
    Invoke: Some(BaseControlWindowImpl_Invoke),
    put_Caption: Some(BaseControlWindowImpl_put_Caption),
    get_Caption: Some(BaseControlWindowImpl_get_Caption),
    put_WindowStyle: Some(BaseControlWindowImpl_put_WindowStyle),
    get_WindowStyle: Some(BaseControlWindowImpl_get_WindowStyle),
    put_WindowStyleEx: Some(BaseControlWindowImpl_put_WindowStyleEx),
    get_WindowStyleEx: Some(BaseControlWindowImpl_get_WindowStyleEx),
    put_AutoShow: Some(BaseControlWindowImpl_put_AutoShow),
    get_AutoShow: Some(BaseControlWindowImpl_get_AutoShow),
    put_WindowState: Some(BaseControlWindowImpl_put_WindowState),
    get_WindowState: Some(BaseControlWindowImpl_get_WindowState),
    put_BackgroundPalette: Some(BaseControlWindowImpl_put_BackgroundPalette),
    get_BackgroundPalette: Some(BaseControlWindowImpl_get_BackgroundPalette),
    put_Visible: Some(BaseControlWindowImpl_put_Visible),
    get_Visible: Some(BaseControlWindowImpl_get_Visible),
    put_Left: Some(BaseControlWindowImpl_put_Left),
    get_Left: Some(BaseControlWindowImpl_get_Left),
    put_Width: Some(BaseControlWindowImpl_put_Width),
    get_Width: Some(BaseControlWindowImpl_get_Width),
    put_Top: Some(BaseControlWindowImpl_put_Top),
    get_Top: Some(BaseControlWindowImpl_get_Top),
    put_Height: Some(BaseControlWindowImpl_put_Height),
    get_Height: Some(BaseControlWindowImpl_get_Height),
    put_Owner: Some(BaseControlWindowImpl_put_Owner),
    get_Owner: Some(BaseControlWindowImpl_get_Owner),
    put_MessageDrain: Some(BaseControlWindowImpl_put_MessageDrain),
    get_MessageDrain: Some(BaseControlWindowImpl_get_MessageDrain),
    get_BorderColor: Some(BaseControlWindowImpl_get_BorderColor),
    put_BorderColor: Some(BaseControlWindowImpl_put_BorderColor),
    get_FullScreenMode: Some(VideoWindow_get_FullScreenMode),
    put_FullScreenMode: Some(VideoWindow_put_FullScreenMode),
    SetWindowForeground: Some(BaseControlWindowImpl_SetWindowForeground),
    NotifyOwnerMessage: Some(BaseControlWindowImpl_NotifyOwnerMessage),
    SetWindowPosition: Some(BaseControlWindowImpl_SetWindowPosition),
    GetWindowPosition: Some(BaseControlWindowImpl_GetWindowPosition),
    GetMinIdealImageSize: Some(BaseControlWindowImpl_GetMinIdealImageSize),
    GetMaxIdealImageSize: Some(BaseControlWindowImpl_GetMaxIdealImageSize),
    GetRestorePosition: Some(BaseControlWindowImpl_GetRestorePosition),
    HideCursor: Some(BaseControlWindowImpl_HideCursor),
    IsCursorHidden: Some(BaseControlWindowImpl_IsCursorHidden),
};

/// videorenderer.c:458 `static const IOverlayVtbl overlay_vtbl`  (slot order: rust:types_amd64.rs)
pub static overlay_vtbl: IOverlayVtbl = IOverlayVtbl {
    QueryInterface: Some(overlay_QueryInterface),
    AddRef: Some(overlay_AddRef),
    Release: Some(overlay_Release),
    GetPalette: Some(overlay_GetPalette),
    SetPalette: Some(overlay_SetPalette),
    GetDefaultColorKey: Some(overlay_GetDefaultColorKey),
    GetColorKey: Some(overlay_GetColorKey),
    SetColorKey: Some(overlay_SetColorKey),
    GetWindowHandle: Some(overlay_GetWindowHandle),
    GetClipList: Some(overlay_GetClipList),
    GetVideoPosition: Some(overlay_GetVideoPosition),
    Advise: Some(overlay_Advise),
    Unadvise: Some(overlay_Unadvise),
};
