use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
pub const COBJMACROS: () = ();

pub const D3DERR_INVALIDCALL: u32 = 0x8876086c;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct d3dx_font {
    pub ID3DX10Font_iface: ID3DX10Font,
    pub refcount: LONG,

    pub hdc: HDC,
    pub hfont: HFONT,
    pub desc: D3DX10_FONT_DESCW,
    pub device: *mut ID3D10Device,
}

pub type Pd3dx_font = *mut d3dx_font;

unsafe extern "C" fn impl_from_ID3DX10Font(iface: *mut ID3DX10Font) -> *mut d3dx_font {
    return CONTAINING_RECORD!(iface, d3dx_font, ID3DX10Font_iface);
}

unsafe extern "system" fn d3dx_font_QueryInterface(iface: *mut ID3DX10Font, riid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_ID3DX10Font))
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown))
    {
        IUnknown_AddRef(iface as *mut _);
        *out = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!("%s not implemented, returning E_NOINTERFACE.\n", debugstr_guid(riid));

    *out = core::ptr::null_mut();
    return E_NOINTERFACE;
}
unsafe extern "system" fn d3dx_font_AddRef(iface: *mut ID3DX10Font) -> ULONG {
    let font: *mut d3dx_font = impl_from_ID3DX10Font(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*font).refcount)) as ULONG;

    return refcount;
}

unsafe extern "system" fn d3dx_font_Release(iface: *mut ID3DX10Font) -> ULONG {
    let font: *mut d3dx_font = impl_from_ID3DX10Font(iface);
    let refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*font).refcount)) as ULONG;

    if refcount == 0 {
        DeleteObject(((*font).hfont).cast());
        DeleteDC((*font).hdc);
        ID3D10Device_Release((*font).device);
        free((font).cast());
    }
    return refcount;
}

unsafe extern "system" fn d3dx_font_GetDevice(iface: *mut ID3DX10Font, device: *mut *mut ID3D10Device) -> HRESULT {
    let font: *mut d3dx_font = impl_from_ID3DX10Font(iface);

    if device.is_null() {
        return (D3DERR_INVALIDCALL) as HRESULT;
    }
    *device = (*font).device;
    ID3D10Device_AddRef((*font).device);

    return S_OK;
}

unsafe extern "system" fn d3dx_font_GetDescA(
    iface: *mut ID3DX10Font,
    desc: *mut D3DX10_FONT_DESCA,
) -> HRESULT {
    let font: *mut d3dx_font = impl_from_ID3DX10Font(iface);

    if desc.is_null() {
        return (D3DERR_INVALIDCALL) as HRESULT;
    }

    memcpy(
        desc as *mut core::ffi::c_void,
        &raw const (*font).desc as *const core::ffi::c_void,
        (FIELD_OFFSET!(D3DX10_FONT_DESCA, FaceName)) as usize,
    );
    WideCharToMultiByte(
        CP_ACP,
        0,
        &raw mut (*font).desc.FaceName as *mut WCHAR as LPCWSTR,
        -1,
        &raw mut (*desc).FaceName as LPSTR,
        ARRAY_SIZE!((*desc).FaceName) as i32,
        core::ptr::null(),
        core::ptr::null_mut(),
    );

    S_OK
}
unsafe extern "system" fn d3dx_font_GetDescW(
    iface: *mut ID3DX10Font,
    desc: *mut D3DX10_FONT_DESCW,
) -> HRESULT {
    let font: *mut d3dx_font = impl_from_ID3DX10Font(iface);

    if desc.is_null() {
        return (D3DERR_INVALIDCALL) as HRESULT;
    }

    *desc = (*font).desc;

    return S_OK;
}
unsafe extern "system" fn d3dx_font_GetTextMetricsA(iface: *mut ID3DX10Font, metrics: *mut TEXTMETRICA) -> BOOL {
    let font: *mut d3dx_font = impl_from_ID3DX10Font(iface);

    return GetTextMetricsA((*font).hdc, metrics);
}

unsafe extern "system" fn d3dx_font_GetTextMetricsW(iface: *mut ID3DX10Font, metrics: *mut TEXTMETRICW) -> BOOL {
    let font: *mut d3dx_font = impl_from_ID3DX10Font(iface);

    return GetTextMetricsW((*font).hdc, metrics);
}
unsafe extern "system" fn d3dx_font_GetDC(iface: *mut ID3DX10Font) -> HDC {
    let font: *mut d3dx_font = impl_from_ID3DX10Font(iface);

    return (*font).hdc;
}
unsafe extern "system" fn d3dx_font_GetGlyphData(
    iface: *mut ID3DX10Font,
    glyph: UINT,
    view: *mut *mut ID3D10ShaderResourceView,
    black_box: *mut RECT,
    cell_inc: *mut POINT,
) -> HRESULT {
    FIXME!("iface %p, glyph %u, view %p, black_box %p, cell_inc %p stub!\n", iface, glyph, view, black_box, cell_inc);
    E_NOTIMPL
}

unsafe extern "system" fn d3dx_font_PreloadCharacters(iface: *mut ID3DX10Font, first: UINT, last: UINT) -> HRESULT {
    let font: *mut d3dx_font = impl_from_ID3DX10Font(iface);
    let mut i: ::core::ffi::c_uint;
    let mut count: ::core::ffi::c_uint;
    let mut start: ::core::ffi::c_uint;
    let mut end: ::core::ffi::c_uint;
    let indices: *mut WORD;
    let chars: *mut WCHAR;

    if last < first {
        return S_OK;
    }

    count = last.wrapping_sub(first).wrapping_add(1);
    indices = malloc((count as usize).wrapping_mul(core::mem::size_of::<WORD>())) as *mut WORD;
    if indices.is_null() {
        return E_OUTOFMEMORY;
    }

    chars = malloc((count as usize).wrapping_mul(core::mem::size_of::<WCHAR>())) as *mut WCHAR;
    if chars.is_null() {
        free(indices as *mut core::ffi::c_void);
        return E_OUTOFMEMORY;
    }

    i = 0;
    while i < count {
        *chars.offset(i as isize) = (first as core::ffi::c_uint).wrapping_add(i) as WCHAR;
        i = i.wrapping_add(1);
    }

    GetGlyphIndicesW((*font).hdc, chars as LPCWSTR, count as core::ffi::c_int, indices as LPWORD, 0);

    end = *indices.offset(0 as isize) as core::ffi::c_uint;
    start = end;
    i = 1;
    while i < count {
        if *indices.offset(i as isize) as core::ffi::c_uint == end.wrapping_add(1) {
            end = *indices.offset(i as isize) as core::ffi::c_uint;
        } else {
            ID3DX10Font_PreloadGlyphs(iface, start as UINT, end as UINT);
            end = *indices.offset(i as isize) as core::ffi::c_uint;
            start = end;
        }
        i = i.wrapping_add(1);
    }
    ID3DX10Font_PreloadGlyphs(iface, start as UINT, end as UINT);

    free(chars as *mut core::ffi::c_void);
    free(indices as *mut core::ffi::c_void);

    return S_OK;
}
unsafe extern "system" fn d3dx_font_PreloadGlyphs(
    iface: *mut ID3DX10Font,
    first: UINT,
    last: UINT,
) -> HRESULT {
    FIXME!("iface %p, first %u, last %u stub!\n", iface, first, last);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx_font_PreloadTextA(iface: *mut ID3DX10Font, string: *const c_char, count: INT) -> HRESULT {
    let mut wstr: *mut WCHAR = core::ptr::null_mut();
    let mut hr: HRESULT;
    let mut countW: c_int;

    if string.is_null() && count == 0 {
        return S_OK;
    }

    if string.is_null() {
        return (D3DERR_INVALIDCALL) as HRESULT;
    }

    countW = MultiByteToWideChar(
        CP_ACP,
        0,
        string as LPCSTR,
        if count < 0 { -1 } else { count },
        core::ptr::null_mut(),
        0,
    );

    wstr = malloc((countW as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t)) as *mut WCHAR;
    if wstr.is_null() {
        return E_OUTOFMEMORY;
    }

    MultiByteToWideChar(
        CP_ACP,
        0,
        string as LPCSTR,
        if count < 0 { -1 } else { count },
        wstr as LPWSTR,
        countW,
    );

    hr = ID3DX10Font_PreloadTextW(
        iface,
        wstr,
        if count < 0 { countW - 1 } else { countW },
    );

    free(wstr as *mut c_void);

    hr
}
unsafe extern "system" fn d3dx_font_PreloadTextW(
    iface: *mut ID3DX10Font,
    string: *const WCHAR,
    count: INT,
) -> HRESULT {
    let mut count = count;
    let font: *mut d3dx_font = impl_from_ID3DX10Font(iface);
    let mut indices: *mut WORD;
    let mut i: i32;

    if string.is_null() && count == 0 {
        return S_OK;
    }

    if string.is_null() {
        return (D3DERR_INVALIDCALL) as HRESULT;
    }

    if count < 0 {
        count = lstrlenW(string) as INT;
    }

    indices = malloc((count as usize).wrapping_mul(core::mem::size_of::<WORD>())) as *mut WORD;
    if indices.is_null() {
        return E_OUTOFMEMORY;
    }

    GetGlyphIndicesW(
        (*font).hdc,
        string,
        count,
        indices,
        0,
    );

    i = 0;
    while i < count {
        ID3DX10Font_PreloadGlyphs(iface, (*indices.offset(i as isize)) as UINT, (*indices.offset(i as isize)) as UINT);
        i += 1;
    }

    free(indices as *mut core::ffi::c_void);

    S_OK
}

unsafe extern "system" fn d3dx_font_DrawTextA(
    iface: *mut ID3DX10Font,
    sprite: *mut ID3DX10Sprite,
    string: *const i8,
    count: INT,
    rect: *mut RECT,
    format: UINT,
    color: D3DXCOLOR,
) -> INT {
    let mut ret: i32;
    let mut countW: i32;
    let mut wstr: *mut WCHAR;

    if string.is_null() || count == 0 {
        return 0;
    }

    countW = MultiByteToWideChar(
        CP_ACP,
        0,
        string,
        if count < 0 { -1 } else { count },
        core::ptr::null_mut(),
        0,
    );
    if countW == 0 {
        return 0;
    }

    wstr = calloc((countW as usize) as _, (core::mem::size_of::<WCHAR>()) as _) as *mut WCHAR;
    if wstr.is_null() {
        return 0;
    }

    MultiByteToWideChar(
        CP_ACP,
        0,
        string,
        if count < 0 { -1 } else { count },
        wstr,
        countW,
    );

    ret = ID3DX10Font_DrawTextW(
        iface,
        sprite,
        wstr,
        if count < 0 { countW - 1 } else { countW },
        rect,
        format,
        color,
    );

    free(wstr as *mut core::ffi::c_void);

    ret
}
unsafe extern "system" fn d3dx_font_DrawTextW(
    iface: *mut ID3DX10Font,
    sprite: *mut ID3DX10Sprite,
    string: *const WCHAR,
    count: INT,
    rect: *mut RECT,
    format: UINT,
    color: D3DXCOLOR,
) -> INT {
    FIXME!("iface %p, sprite %p, string %s, count %d, rect %s, format %#x, color {%.8e,%.8e,%.8e,%.8e} stub!\n", iface, sprite, debugstr_wn(string, count), count, wine_dbgstr_rect(rect), format, color.r, color.g, color.b, color.a);
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn D3DX10CreateFontA(
    device: *mut ID3D10Device,
    height: INT,
    width: UINT,
    weight: UINT,
    miplevels: UINT,
    italic: BOOL,
    charset: UINT,
    precision: UINT,
    quality: UINT,
    pitchandfamily: UINT,
    facename: *const i8,
    font: *mut *mut ID3DX10Font,
) -> HRESULT {
    let mut desc: D3DX10_FONT_DESCA = core::mem::zeroed();

    if device.is_null() || font.is_null() {
        return (D3DERR_INVALIDCALL) as HRESULT;
    }

    desc.Height = height;
    desc.Width = width;
    desc.Weight = weight;
    desc.MipLevels = miplevels;
    desc.Italic = italic;
    desc.CharSet = charset as BYTE;
    desc.OutputPrecision = precision as BYTE;
    desc.Quality = quality as BYTE;
    desc.PitchAndFamily = pitchandfamily as BYTE;
    if !facename.is_null() {
        lstrcpyA(desc.FaceName.as_mut_ptr() as LPSTR, facename as LPCSTR);
    } else {
        desc.FaceName[0] = 0;
    }

    return D3DX10CreateFontIndirectA(device, &mut desc as *mut _, font);
}

#[no_mangle]
pub unsafe extern "system" fn D3DX10CreateFontW(
    device: *mut ID3D10Device,
    height: INT,
    width: UINT,
    weight: UINT,
    miplevels: UINT,
    italic: BOOL,
    charset: UINT,
    precision: UINT,
    quality: UINT,
    pitchandfamily: UINT,
    facename: *const WCHAR,
    font: *mut *mut ID3DX10Font,
) -> HRESULT {
    let mut desc: D3DX10_FONT_DESCW = core::mem::zeroed();

    if device.is_null() || font.is_null() {
        return D3DERR_INVALIDCALL as HRESULT;
    }

    desc.Height = height;
    desc.Width = width;
    desc.Weight = weight;
    desc.MipLevels = miplevels;
    desc.Italic = italic;
    desc.CharSet = charset as BYTE;
    desc.OutputPrecision = precision as BYTE;
    desc.Quality = quality as BYTE;
    desc.PitchAndFamily = pitchandfamily as BYTE;
    if !facename.is_null() {
        lstrcpyW(&raw mut desc.FaceName as LPWSTR, facename as LPCWSTR);
    } else {
        desc.FaceName[0 as usize] = '\0' as i32 as WCHAR;
    }

    return D3DX10CreateFontIndirectW(device, &raw mut desc, font);
}

#[no_mangle]
pub unsafe extern "system" fn D3DX10CreateFontIndirectA(
    device: *mut ID3D10Device,
    desc: *const D3DX10_FONT_DESCA,
    font: *mut *mut ID3DX10Font,
) -> HRESULT {
    let mut descW: D3DX10_FONT_DESCW = core::mem::zeroed();

    if device.is_null() || desc.is_null() || font.is_null() {
        return (D3DERR_INVALIDCALL) as HRESULT;
    }

    memcpy(
        &mut descW as *mut D3DX10_FONT_DESCW as *mut core::ffi::c_void,
        desc as *const core::ffi::c_void,
        core::mem::offset_of!(D3DX10_FONT_DESCA, FaceName) as usize,
    );
    MultiByteToWideChar(
        CP_ACP,
        0,
        (*desc).FaceName.as_ptr() as LPCSTR,
        -1,
        descW.FaceName.as_mut_ptr() as LPWSTR,
        (core::mem::size_of::<[WCHAR; 32]>() / core::mem::size_of::<WCHAR>()) as core::ffi::c_int,
    );
    D3DX10CreateFontIndirectW(device, &mut descW, font)
}

#[no_mangle]
pub unsafe extern "system" fn D3DX10CreateFontIndirectW(
    device: *mut ID3D10Device,
    desc: *const D3DX10_FONT_DESCW,
    font: *mut *mut ID3DX10Font,
) -> HRESULT {
    let mut object: *mut d3dx_font = core::ptr::null_mut();

    if device.is_null() || desc.is_null() || font.is_null() {
        return (D3DERR_INVALIDCALL) as HRESULT;
    }

    *font = core::ptr::null_mut();

    object = calloc(1, (core::mem::size_of::<d3dx_font>()) as _) as *mut d3dx_font;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).hdc = CreateCompatibleDC(core::ptr::null_mut());
    if (*object).hdc.is_null() {
        free(object as *mut core::ffi::c_void);
        return E_FAIL;
    }

    (*object).hfont = CreateFontW(
        (*desc).Height as _,
        (*desc).Width as _,
        0,
        0,
        (*desc).Weight as _,
        (*desc).Italic as _,
        FALSE as _,
        FALSE as _,
        (*desc).CharSet as _,
        (*desc).OutputPrecision as _,
        CLIP_DEFAULT_PRECIS as _,
        (*desc).Quality as _,
        (*desc).PitchAndFamily as _,
        (*desc).FaceName.as_ptr(),
    );
    if (*object).hfont.is_null() {
        DeleteDC((*object).hdc);
        free(object as *mut core::ffi::c_void);
        return E_FAIL;
    }
    SelectObject((*object).hdc, (*object).hfont as HGDIOBJ);

    (*object).ID3DX10Font_iface.lpVtbl = &raw const d3dx_font_vtbl;
    (*object).refcount = 1;
    (*object).device = device;
    (*object).desc = *desc;
    ID3D10Device_AddRef(device);

    *font = &raw mut (*object).ID3DX10Font_iface;

    return S_OK;
}

// COM vtable tables — generated from font.c by vtbl_gen.py
/// font.c:321 `static const ID3DX10FontVtbl d3dx_font_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3dx_font_vtbl: ID3DX10FontVtbl = ID3DX10FontVtbl {
    QueryInterface: Some(d3dx_font_QueryInterface),
    AddRef: Some(d3dx_font_AddRef),
    Release: Some(d3dx_font_Release),
    GetDevice: Some(d3dx_font_GetDevice),
    GetDescA: Some(d3dx_font_GetDescA),
    GetDescW: Some(d3dx_font_GetDescW),
    GetTextMetricsA: Some(d3dx_font_GetTextMetricsA),
    GetTextMetricsW: Some(d3dx_font_GetTextMetricsW),
    GetDC: Some(d3dx_font_GetDC),
    GetGlyphData: Some(d3dx_font_GetGlyphData),
    PreloadCharacters: Some(d3dx_font_PreloadCharacters),
    PreloadGlyphs: Some(d3dx_font_PreloadGlyphs),
    PreloadTextA: Some(d3dx_font_PreloadTextA),
    PreloadTextW: Some(d3dx_font_PreloadTextW),
    DrawTextA: Some(d3dx_font_DrawTextA),
    DrawTextW: Some(d3dx_font_DrawTextW),
};
