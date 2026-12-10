// rustconv-assembly: whole-tu
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----

#[repr(C)]
#[derive(Copy, Clone)]
pub struct d3dx_font {
    pub ID3DXFont_iface: ID3DXFont,
    pub ref_: LONG,
    pub device: *mut IDirect3DDevice9,
    pub desc: D3DXFONT_DESCW,
    pub metrics: TEXTMETRICW,
    pub hdc: HDC,
    pub hfont: HFONT,
    pub glyph_tree: wine_rb_tree,
    pub textures: *mut *mut IDirect3DTexture9,
    pub texture_count: core::ffi::c_uint,
    pub texture_pos: core::ffi::c_uint,
    pub texture_size: core::ffi::c_uint,
    pub glyph_size: core::ffi::c_uint,
    pub glyphs_per_texture: core::ffi::c_uint,
}
unsafe extern "C" fn glyph_rb_compare(key: *const core::ffi::c_void, entry: *const wine_rb_entry) -> core::ffi::c_int {
    let glyph: *mut d3dx_glyph = WINE_RB_ENTRY_VALUE!(entry, d3dx_glyph, entry);
    let id: core::ffi::c_uint = key as UINT_PTR as core::ffi::c_uint;
    id.wrapping_sub((*glyph).id) as core::ffi::c_int
}
unsafe extern "C" fn glyph_rb_free(entry: *mut rb_entry, context: *mut core::ffi::c_void) {
    let glyph: *mut d3dx_glyph = WINE_RB_ENTRY_VALUE!(entry, d3dx_glyph, entry);

    free(glyph as *mut core::ffi::c_void);
}
unsafe extern "C" fn impl_from_ID3DXFont(iface: *mut ID3DXFont) -> *mut d3dx_font {
    (iface as *mut u8).wrapping_sub(core::mem::offset_of!(d3dx_font, ID3DXFont_iface)) as *mut d3dx_font
}

unsafe extern "system" fn ID3DXFontImpl_QueryInterface(iface: *mut ID3DXFont, riid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_ID3DXFont)) != false
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown)) != false
    {
        IUnknown_AddRef(iface as *mut _);
        *out = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!(b"%s not implemented, returning E_NOINTERFACE.\n\0".as_ptr() as *const core::ffi::c_char, debugstr_guid(riid));

    *out = core::ptr::null_mut();
    return E_NOINTERFACE;
}
unsafe extern "system" fn ID3DXFontImpl_AddRef(iface: *mut ID3DXFont) -> ULONG {
    let font: *mut d3dx_font = impl_from_ID3DXFont(iface);
    let ref_0: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*font).ref_) as *mut LONG) as ULONG;
    ref_0
}

unsafe extern "system" fn ID3DXFontImpl_Release(iface: *mut ID3DXFont) -> ULONG {
    let font: *mut d3dx_font = impl_from_ID3DXFont(iface);
    let ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*font).ref_) as *mut ::core::ffi::c_long) as ULONG;
    let mut i: ::core::ffi::c_uint;

    if ref_0 == 0 {
        i = 0 as ::core::ffi::c_uint;
        while i < (*font).texture_count {
            IDirect3DTexture9_Release(*(*font).textures.add(i as usize));
            i = i.wrapping_add(1);
        }

        free((*font).textures as *mut ::core::ffi::c_void);

        wine_rb_destroy(core::ptr::addr_of_mut!((*font).glyph_tree), Some(glyph_rb_free), core::ptr::null_mut());

        DeleteObject((*font).hfont as _);
        DeleteDC((*font).hdc);
        IDirect3DDevice9_Release((*font).device);
        free(font as *mut ::core::ffi::c_void);
    }
    ref_0
}

unsafe extern "system" fn ID3DXFontImpl_GetDevice(iface: *mut ID3DXFont, device: *mut *mut IDirect3DDevice9) -> HRESULT {
    TRACE!("iface %p, device %p\n", iface, device);
    let font: *mut d3dx_font = impl_from_ID3DXFont(iface);
    if device.is_null() {
        return D3DERR_INVALIDCALL;
    }
    *device = (*font).device;
    IDirect3DDevice9_AddRef((*font).device);
    return D3D_OK;
}

unsafe extern "system" fn ID3DXFontImpl_GetDescA(iface: *mut ID3DXFont, desc: *mut D3DXFONT_DESCA) -> HRESULT {
    TRACE!("iface %p, desc %p\n", iface, desc);
    let font: *mut d3dx_font = impl_from_ID3DXFont(iface);

    if desc.is_null() {
        return D3DERR_INVALIDCALL;
    }
    memcpy(
        desc as *mut core::ffi::c_void,
        core::ptr::addr_of_mut!((*font).desc) as *const core::ffi::c_void,
        FIELD_OFFSET!(D3DXFONT_DESCA, FaceName) as usize,
    );
    WideCharToMultiByte(
        CP_ACP,
        0,
        core::ptr::addr_of_mut!((*font).desc.FaceName) as LPCWSTR,
        -1,
        core::ptr::addr_of_mut!((*desc).FaceName) as LPSTR,
        ARRAY_SIZE!((*desc).FaceName) as core::ffi::c_int,
        core::ptr::null(),
        core::ptr::null_mut(),
    );

    return D3D_OK;
}

unsafe extern "system" fn ID3DXFontImpl_GetDescW(iface: *mut ID3DXFont, desc: *mut D3DXFONT_DESCW) -> HRESULT {
    TRACE!("iface %p, desc %p\n", iface, desc);
    let font: *mut d3dx_font = impl_from_ID3DXFont(iface);
    if desc.is_null() {
        return D3DERR_INVALIDCALL;
    }
    *desc = (*font).desc;
    D3D_OK
}

unsafe extern "system" fn ID3DXFontImpl_GetTextMetricsA(iface: *mut ID3DXFont, metrics: *mut TEXTMETRICA) -> BOOL {
    TRACE!("iface %p, metrics %p\n", iface, metrics);
    let font: *mut d3dx_font = impl_from_ID3DXFont(iface);
    return GetTextMetricsA((*font).hdc, metrics);
}

unsafe extern "system" fn ID3DXFontImpl_GetTextMetricsW(iface: *mut ID3DXFont, metrics: *mut TEXTMETRICW) -> BOOL {
    TRACE!("iface %p, metrics %p\n", iface, metrics);
    let font: *mut d3dx_font = impl_from_ID3DXFont(iface);
    return GetTextMetricsW((*font).hdc, metrics);
}

unsafe extern "system" fn ID3DXFontImpl_GetDC(iface: *mut ID3DXFont) -> HDC {
    TRACE!("iface %p\n", iface);
    let font: *mut d3dx_font = impl_from_ID3DXFont(iface);
    return (*font).hdc;
}

unsafe extern "system" fn ID3DXFontImpl_GetGlyphData(iface: *mut ID3DXFont, glyph: UINT, texture: *mut *mut IDirect3DTexture9, black_box: *mut RECT, cell_inc: *mut POINT) -> HRESULT {
    TRACE!("iface %p, glyph %#x, texture %p, black_box %p, cell_inc %p.\n",
          iface, glyph, texture, black_box, cell_inc);
    let font: *mut d3dx_font = impl_from_ID3DXFont(iface);
    let mut entry: *mut wine_rb_entry;
    let mut hr: HRESULT;

    hr = ID3DXFont_PreloadGlyphs(iface, glyph, glyph);
    if hr < 0 {
        return hr;
    }

    entry = wine_rb_get(&raw mut (*font).glyph_tree, ULongToPtr!(glyph as core::ffi::c_ulong));
    if !entry.is_null() {
        let current_glyph: *mut d3dx_glyph = WINE_RB_ENTRY_VALUE!(entry, d3dx_glyph, entry);

        if !cell_inc.is_null() {
            *cell_inc = (*current_glyph).cell_inc;
        }
        if !black_box.is_null() {
            *black_box = (*current_glyph).black_box;
        }
        if !texture.is_null() {
            *texture = (*current_glyph).texture;
            if !(*texture).is_null() {
                IDirect3DTexture9_AddRef((*current_glyph).texture);
            }
        }
        return D3D_OK;
    }

    D3DXERR_INVALIDDATA
}
unsafe extern "system" fn ID3DXFontImpl_PreloadCharacters(iface: *mut ID3DXFont, first: UINT, last: UINT) -> HRESULT {
    TRACE!("iface %p, first %u, last %u.\n", iface, first, last);
    let font: *mut d3dx_font = impl_from_ID3DXFont(iface);
    let mut i: u32;
    let mut count: u32;
    let mut start: u32;
    let mut end: u32;
    let mut indices: *mut WORD;
    let mut chars: *mut WCHAR;

    if last < first {
        return D3D_OK;
    }

    count = last.wrapping_sub(first).wrapping_add(1);
    indices = calloc(count as usize, core::mem::size_of::<WORD>()) as *mut WORD;
    if indices.is_null() {
        return E_OUTOFMEMORY;
    }

    chars = calloc(count as usize, core::mem::size_of::<WCHAR>()) as *mut WCHAR;
    if chars.is_null() {
        free(indices as *mut core::ffi::c_void);
        return E_OUTOFMEMORY;
    }

    i = 0;
    while i < count {
        *chars.offset(i as isize) = first.wrapping_add(i) as WCHAR;
        i = i.wrapping_add(1);
    }

    GetGlyphIndicesW((*font).hdc, chars, count as core::ffi::c_int, indices, 0);

    end = *indices.offset(0 as isize) as u32;
    start = end;
    i = 1;
    while i < count {
        if *indices.offset(i as isize) as u32 == end.wrapping_add(1) {
            end = *indices.offset(i as isize) as u32;
            i = i.wrapping_add(1);
            continue;
        }
        ID3DXFont_PreloadGlyphs(iface, start as UINT, end as UINT);
        end = *indices.offset(i as isize) as u32;
        start = end;
        i = i.wrapping_add(1);
    }
    ID3DXFont_PreloadGlyphs(iface, start as UINT, end as UINT);

    free(chars as *mut core::ffi::c_void);
    free(indices as *mut core::ffi::c_void);

    D3D_OK
}
unsafe extern "C" fn morton_decode(mut x: u32) -> u32 {
    x &= 0x55555555;
    x = (x ^ (x >> 1)) & 0x33333333;
    x = (x ^ (x >> 2)) & 0x0f0f0f0f;
    x = (x ^ (x >> 4)) & 0x00ff00ff;
    x = (x ^ (x >> 8)) & 0x0000ffff;
    return x;
}
unsafe extern "system" fn ID3DXFontImpl_PreloadGlyphs(iface: *mut ID3DXFont, first: UINT, last: UINT) -> HRESULT {
    let mat: _MAT2 = _MAT2 {
        eM11: _FIXED {
            fract: 0 as WORD,
            value: 1 as i16,
        },
        eM12: _FIXED {
            fract: 0 as WORD,
            value: 0 as i16,
        },
        eM21: _FIXED {
            fract: 0 as WORD,
            value: 0 as i16,
        },
        eM22: _FIXED {
            fract: 0 as WORD,
            value: 1 as i16,
        },
    };
    let font: *mut d3dx_font = impl_from_ID3DXFont(iface);
    let mut current_texture: *mut IDirect3DTexture9 = core::ptr::null_mut();
    let mut current_glyph: *mut d3dx_glyph;
    let mut size: u32;
    let mut stride: u32;
    let mut glyph: u32;
    let mut x: u32;
    let mut y: u32;
    let mut lockrect: D3DLOCKED_RECT = core::mem::zeroed();
    let mut metrics: GLYPHMETRICS = core::mem::zeroed();
    let mut mapped: BOOL = FALSE as BOOL;
    let mut pixel_data: *mut DWORD;
    let mut buffer: *mut BYTE;
    let mut hr: HRESULT;

    if last < first {
        return D3D_OK;
    }

    if (*font).texture_count != 0 {
        current_texture = *(*font)
            .textures
            .offset((*font).texture_count.wrapping_sub(1) as isize);
    }

    glyph = first;
    while glyph <= last {
        'body: {
            if !wine_rb_get(&raw mut (*font).glyph_tree, ULongToPtr!(glyph)).is_null() {
                break 'body;
            }

            current_glyph = malloc(core::mem::size_of::<d3dx_glyph>() as usize)
                as *mut d3dx_glyph;
            if current_glyph.is_null() {
                if mapped != 0 {
                    IDirect3DTexture9_UnlockRect(current_texture, 0 as UINT);
                }
                return E_OUTOFMEMORY;
            }

            (*current_glyph).id = glyph;
            (*current_glyph).texture = core::ptr::null_mut();
            wine_rb_put(
                &raw mut (*font).glyph_tree,
                ULongToPtr!((*current_glyph).id),
                &raw mut (*current_glyph).entry,
            );

            size = GetGlyphOutlineW(
                (*font).hdc,
                glyph as UINT,
                (GGO_GLYPH_INDEX | GGO_GRAY8_BITMAP) as UINT,
                &raw mut metrics,
                0 as DWORD,
                core::ptr::null_mut(),
                &raw const mat,
            ) as u32;
            if size == GDI_ERROR as u32 {
                WARN!(b"GetGlyphOutlineW failed.\n\0".as_ptr() as PCHAR);
                break 'body;
            }
            if size == 0 {
                break 'body;
            }

            buffer = malloc(size as usize) as *mut BYTE;
            if buffer.is_null() {
                if mapped != 0 {
                    IDirect3DTexture9_UnlockRect(current_texture, 0 as UINT);
                }
                return E_OUTOFMEMORY;
            }

            GetGlyphOutlineW(
                (*font).hdc,
                glyph as UINT,
                (GGO_GLYPH_INDEX | GGO_GRAY8_BITMAP) as UINT,
                &raw mut metrics,
                size as DWORD,
                buffer as LPVOID,
                &raw const mat,
            );

            if (*font).texture_pos == (*font).glyphs_per_texture {
                let new_texture_count: u32 =
                    (*font).texture_count.wrapping_add(1);
                let new_textures: *mut *mut IDirect3DTexture9;

                if mapped != 0 {
                    IDirect3DTexture9_UnlockRect(current_texture, 0 as UINT);
                }
                mapped = FALSE as BOOL;
                new_textures = realloc(
                    (*font).textures as *mut core::ffi::c_void,
                    (new_texture_count as usize).wrapping_mul(
                        core::mem::size_of::<*mut IDirect3DTexture9>() as usize,
                    ),
                ) as *mut *mut IDirect3DTexture9;
                if new_textures.is_null() {
                    free(buffer as *mut core::ffi::c_void);
                    return E_OUTOFMEMORY;
                }
                (*font).textures = new_textures;

                hr = IDirect3DDevice9_CreateTexture(
                    (*font).device,
                    (*font).texture_size as UINT,
                    (*font).texture_size as UINT,
                    0 as UINT,
                    0 as DWORD,
                    D3DFMT_A8R8G8B8 as D3DFORMAT,
                    D3DPOOL_MANAGED as D3DPOOL,
                    (*font).textures.offset((*font).texture_count as isize)
                        as *mut *mut IDirect3DTexture9,
                    core::ptr::null_mut(),
                );
                if hr < 0 {
                    free(buffer as *mut core::ffi::c_void);
                    return hr;
                }

                let fresh = (*font).texture_count;
                (*font).texture_count = (*font).texture_count.wrapping_add(1);
                current_texture = *(*font).textures.offset(fresh as isize);
                (*font).texture_pos = 0;
            }

            if mapped == 0 {
                hr = IDirect3DTexture9_LockRect(
                    current_texture,
                    0 as UINT,
                    &raw mut lockrect,
                    core::ptr::null(),
                    0 as DWORD,
                );
                if hr < 0 {
                    free(buffer as *mut core::ffi::c_void);
                    return hr;
                }
                mapped = TRUE as BOOL;
            }

            x = morton_decode((*font).texture_pos as u32)
                .wrapping_mul((*font).glyph_size as u32);
            y = morton_decode((*font).texture_pos >> 1)
                .wrapping_mul((*font).glyph_size as u32);

            (*current_glyph).black_box.left = (x as UINT)
                .wrapping_sub(metrics.gmptGlyphOrigin.x as UINT)
                .wrapping_add(((*font).glyph_size as UINT).wrapping_div(2 as UINT))
                .wrapping_sub(metrics.gmBlackBoxX.wrapping_div(2 as UINT))
                as LONG;
            (*current_glyph).black_box.top = y
                .wrapping_sub(metrics.gmptGlyphOrigin.y as u32)
                .wrapping_add((*font).metrics.tmAscent as u32)
                .wrapping_add(1 as u32) as LONG;
            (*current_glyph).black_box.right =
                ((*current_glyph).black_box.left as UINT).wrapping_add(metrics.gmBlackBoxX) as LONG;
            (*current_glyph).black_box.bottom =
                ((*current_glyph).black_box.top as UINT).wrapping_add(metrics.gmBlackBoxY) as LONG;
            (*current_glyph).cell_inc.x =
                (metrics.gmptGlyphOrigin.x as i32 - 1 as i32) as LONG;
            (*current_glyph).cell_inc.y = ((*font).metrics.tmAscent as i32
                - metrics.gmptGlyphOrigin.y as i32
                - 1 as i32) as LONG;
            (*current_glyph).texture = current_texture;

            pixel_data = lockrect.pBits as *mut DWORD;
            stride = (metrics.gmBlackBoxX.wrapping_add(3 as UINT)
                & !(3 as UINT)) as u32;
            y = 0 as u32;
            while y < metrics.gmBlackBoxY {
                x = 0 as u32;
                while x < metrics.gmBlackBoxX {
                    *pixel_data.offset(
                        ((*current_glyph).black_box.top as u32)
                            .wrapping_add(y)
                            .wrapping_mul(lockrect.Pitch as u32)
                            .wrapping_div(4 as u32)
                            .wrapping_add((*current_glyph).black_box.left as u32)
                            .wrapping_add(x) as isize,
                    ) = ((((*buffer.offset(y.wrapping_mul(stride).wrapping_add(x) as isize) as i32
                        * 255 as i32
                        / 64 as i32)
                        << 24 as i32) as u32)
                        | 0x00ffffff as u32) as DWORD;
                    x = x.wrapping_add(1);
                }
                y = y.wrapping_add(1);
            }

            free(buffer as *mut core::ffi::c_void);
            (*font).texture_pos = (*font).texture_pos.wrapping_add(1);
        }
        glyph = glyph.wrapping_add(1);
    }

    if mapped != 0 {
        IDirect3DTexture9_UnlockRect(current_texture, 0 as UINT);
    }

    return D3D_OK;
}

unsafe extern "system" fn ID3DXFontImpl_PreloadTextA(iface: *mut ID3DXFont, string: *const core::ffi::c_char, count: INT) -> HRESULT {
    TRACE!("iface %p, string %s, count %d.\n", iface, debugstr_an(string, count), count);
    let mut wstr: *mut WCHAR = core::ptr::null_mut();
    let mut hr: HRESULT;
    let mut countW: core::ffi::c_int;

    if string.is_null() && count == 0 {
        return D3D_OK;
    }

    if string.is_null() {
        return D3DERR_INVALIDCALL;
    }

    countW = MultiByteToWideChar(CP_ACP, 0, string as LPCSTR, if count < 0 { -1 } else { count }, core::ptr::null_mut(), 0);

    wstr = malloc((countW as usize) * core::mem::size_of::<WCHAR>()) as *mut WCHAR;
    if wstr.is_null() {
        return E_OUTOFMEMORY;
    }

    MultiByteToWideChar(CP_ACP, 0, string as LPCSTR, if count < 0 { -1 } else { count }, wstr as LPWSTR, countW);

    hr = ID3DXFont_PreloadTextW(iface, wstr, if count < 0 { countW as INT - 1 } else { countW as INT });

    free(wstr as *mut core::ffi::c_void);

    hr
}
unsafe extern "system" fn ID3DXFontImpl_PreloadTextW(iface: *mut ID3DXFont, string: *const WCHAR, mut count: INT) -> HRESULT {
    TRACE!("iface %p, string %s, count %d.\n", iface, debugstr_wn(string, count), count);
    let font: *mut d3dx_font = impl_from_ID3DXFont(iface);
    let mut indices: *mut WORD;
    let mut i: INT;

    if string.is_null() && count == 0 {
        return D3D_OK;
    }

    if string.is_null() {
        return D3DERR_INVALIDCALL;
    }

    if count < 0 {
        count = lstrlenW(string as LPCWSTR) as INT;
    }

    indices = malloc((count as usize).wrapping_mul(core::mem::size_of::<WORD>())) as *mut WORD;
    if indices.is_null() {
        return E_OUTOFMEMORY;
    }

    GetGlyphIndicesW(
        (*font).hdc,
        string as LPCWSTR,
        count as INT,
        indices as LPWORD,
        0 as DWORD,
    );

    i = 0 as INT;
    while i < count {
        ID3DXFont_PreloadGlyphs(
            iface,
            *indices.offset(i as isize) as UINT,
            *indices.offset(i as isize) as UINT,
        );
        i += 1;
    }

    free(indices as *mut core::ffi::c_void);

    return D3D_OK;
}

unsafe extern "system" fn ID3DXFontImpl_DrawTextA(
    iface: *mut ID3DXFont,
    sprite: *mut ID3DXSprite,
    string: *const core::ffi::c_char,
    count: INT,
    rect: *mut RECT,
    format: DWORD,
    color: D3DCOLOR,
) -> INT {
    TRACE!("iface %p, sprite %p, string %s, count %d, rect %s, format %#lx, color 0x%08lx.\n",
          iface,  sprite, debugstr_an(string, count), count, wine_dbgstr_rect(rect), format, color);
    let mut ret: core::ffi::c_int;
    let mut countW: core::ffi::c_int;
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

    wstr = calloc(countW as usize, core::mem::size_of::<WCHAR>()) as *mut WCHAR;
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

    ret = ID3DXFont_DrawTextW(
        iface,
        sprite,
        wstr,
        if count < 0 { countW - 1 } else { countW },
        rect,
        format,
        color,
    );

    free(wstr as *mut core::ffi::c_void);

    return ret;
}
unsafe extern "C" fn word_break(hdc: HDC, str: *const WCHAR, str_len: *mut ::core::ffi::c_uint, chars_fit: ::core::ffi::c_uint, chars_used: *mut ::core::ffi::c_uint, size: *mut SIZE) {
    let sla: *mut SCRIPT_LOGATTR;
    let mut sa: SCRIPT_ANALYSIS = core::mem::zeroed();
    let mut i: ::core::ffi::c_uint;

    *chars_used = 0 as ::core::ffi::c_uint;

    sla = malloc((*str_len as usize) * core::mem::size_of::<SCRIPT_LOGATTR>()) as *mut SCRIPT_LOGATTR;
    if sla.is_null() {
        return;
    }

    memset(&raw mut sa as *mut ::core::ffi::c_void, 0 as ::core::ffi::c_int, core::mem::size_of::<SCRIPT_ANALYSIS>());
    sa.set_eScript(SCRIPT_UNDEFINED as WORD);

    ScriptBreak(str, *str_len as ::core::ffi::c_int, &raw mut sa, sla);

    i = chars_fit;
    while i > 0 as ::core::ffi::c_uint && (*sla.add(i as usize)).fSoftBreak() == 0 {
        i = i.wrapping_sub(1);
    }

    if (*sla.add(i as usize)).fSoftBreak() == 0 {
        i = chars_fit;
    }

    *chars_used = i;
    if (*sla.add(i as usize)).fWhiteSpace() != 0 {
        *chars_used = (*chars_used).wrapping_add(1);
    }

    while i > 0 as ::core::ffi::c_uint && (*sla.add(i.wrapping_sub(1 as ::core::ffi::c_uint) as usize)).fWhiteSpace() != 0 {
        i = i.wrapping_sub(1);
    }
    *str_len = i;

    GetTextExtentExPointW(hdc, str, *str_len as ::core::ffi::c_int, 0 as ::core::ffi::c_int, core::ptr::null_mut(), core::ptr::null_mut(), size);
    free(sla as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn read_line(hdc: HDC, str: *const WCHAR, count: *mut ::core::ffi::c_uint, dest: *mut WCHAR, dest_len: *mut ::core::ffi::c_uint, width: ::core::ffi::c_int, format: DWORD, size: *mut SIZE) -> *const WCHAR {
    let orig_count: ::core::ffi::c_uint = *count;
    let mut i: ::core::ffi::c_uint = 0;
    let mut num_fit: ::core::ffi::c_int = 0;
    *dest_len = 0;
    while *count != 0 && (*str.add(i as usize) != '\n' as WCHAR || (format & DT_SINGLELINE) != 0) {
        *count = (*count).wrapping_sub(1);
        if *str.add(i as usize) != '\r' as WCHAR && *str.add(i as usize) != '\n' as WCHAR {
            let fresh15 = *dest_len;
            *dest_len = (*dest_len).wrapping_add(1);
            *dest.add(fresh15 as usize) = *str.add(i as usize);
        }
        i = i.wrapping_add(1);
    }
    GetTextExtentExPointW(hdc, dest as LPCWSTR, *dest_len as ::core::ffi::c_int, width, &mut num_fit, core::ptr::null_mut(), size as LPSIZE);
    if (num_fit as ::core::ffi::c_uint) < *dest_len && (format & DT_WORDBREAK) != 0 {
        let mut chars_used: ::core::ffi::c_uint = 0;
        word_break(hdc, dest, dest_len, num_fit as ::core::ffi::c_uint, &mut chars_used, size);
        *count = orig_count.wrapping_sub(chars_used);
        i = chars_used;
    }
    if *count != 0 && *str.add(i as usize) == '\n' as WCHAR {
        *count = (*count).wrapping_sub(1);
        i = i.wrapping_add(1);
    }
    if *count != 0 {
        return str.add(i as usize);
    }
    core::ptr::null()
}
unsafe extern "C" fn compute_rect(font: *mut d3dx_font, mut string: *const WCHAR, mut count: ::core::ffi::c_uint, line: *mut WCHAR, rect: *mut RECT, format: DWORD) -> ::core::ffi::c_int {
    let mut y: ::core::ffi::c_int = 0;
    let mut lh: ::core::ffi::c_int = 0;
    let mut width: ::core::ffi::c_int = 0;
    let top: ::core::ffi::c_int = (*rect).top as ::core::ffi::c_int;
    let mut max_width: ::core::ffi::c_int = 0;
    let mut size: SIZE = core::mem::zeroed();

    y = (*rect).top as ::core::ffi::c_int;
    lh = (*font).metrics.tmHeight as ::core::ffi::c_int;
    width = ((*rect).right - (*rect).left) as ::core::ffi::c_int;

    while !string.is_null() {
        let mut line_len: ::core::ffi::c_uint = 0;

        string = read_line(
            (*font).hdc,
            string,
            &raw mut count,
            line,
            &raw mut line_len,
            width,
            format,
            &raw mut size,
        );

        if size.cx as ::core::ffi::c_int > max_width {
            max_width = size.cx as ::core::ffi::c_int;
        }

        y += lh;
        if (format & (DT_NOCLIP as DWORD)) == 0 && y > (*rect).bottom as ::core::ffi::c_int {
            break;
        }
    }

    if format & (DT_CENTER as DWORD) != 0 {
        (*rect).left += (((*rect).right as ::core::ffi::c_int - (*rect).left as ::core::ffi::c_int - max_width) / 2) as LONG;
        (*rect).right = ((*rect).left as ::core::ffi::c_int + max_width) as LONG;
    } else if format & (DT_RIGHT as DWORD) != 0 {
        (*rect).left = ((*rect).right as ::core::ffi::c_int - max_width) as LONG;
    } else {
        (*rect).right = ((*rect).left as ::core::ffi::c_int + max_width) as LONG;
    }

    if format & (DT_VCENTER as DWORD) != 0 {
        (*rect).top += (((*rect).bottom as ::core::ffi::c_int - y) / 2) as LONG;
        (*rect).bottom = ((*rect).top as ::core::ffi::c_int + y - top) as LONG;
    } else if format & (DT_BOTTOM as DWORD) != 0 {
        (*rect).top += ((*rect).bottom as ::core::ffi::c_int - y) as LONG;
    } else {
        (*rect).bottom = y as LONG;
    }

    (*rect).bottom as ::core::ffi::c_int - top
}

unsafe extern "system" fn ID3DXFontImpl_DrawTextW(
    iface: *mut ID3DXFont,
    sprite: *mut ID3DXSprite,
    mut string: *const WCHAR,
    in_count: INT,
    mut rect: *mut RECT,
    mut format: DWORD,
    color: D3DCOLOR,
) -> INT {
    let font: *mut d3dx_font = impl_from_ID3DXFont(iface);
    let mut lh: ::core::ffi::c_int = 0;
    let mut x: ::core::ffi::c_int = 0;
    let mut y: ::core::ffi::c_int = 0;
    let mut width: ::core::ffi::c_int = 0;
    let mut top: ::core::ffi::c_int = 0;
    let mut ret: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut target: *mut ID3DXSprite = sprite;
    let mut count: ::core::ffi::c_uint = 0;
    let mut r: RECT = ::core::mem::zeroed::<RECT>();
    let mut line: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut hr: HRESULT = 0;
    let mut size: SIZE = ::core::mem::zeroed::<SIZE>();

    if string.is_null() {
        return 0 as INT;
    }

    count = (if in_count < (0 as INT) {
        lstrlenW(string) as INT
    } else {
        in_count
    }) as ::core::ffi::c_uint;

    if count == 0 {
        return 0 as INT;
    }

    if (format & (DT_CALCRECT as DWORD)) != 0 {
        format |= DT_NOCLIP as DWORD;
    }

    if (format & (DT_SINGLELINE as DWORD)) != 0 {
        format &= !(DT_WORDBREAK as DWORD);
    }

    line = malloc(
        (count as size_t).wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
    ) as *mut WCHAR;
    if line.is_null() {
        return 0 as INT;
    }

    'cleanup: {
        if rect.is_null()
            || (format
                & ((DT_CALCRECT as DWORD)
                    | (DT_VCENTER as DWORD)
                    | (DT_BOTTOM as DWORD)))
                != 0
        {
            if rect.is_null() {
                rect = &raw mut r;
                format |= DT_NOCLIP as DWORD;
            } else if (format & (DT_CALCRECT as DWORD)) == 0 {
                r = *rect;
                rect = &raw mut r;
            }

            top = (*rect).top as ::core::ffi::c_int;

            ret = compute_rect(font, string, count, line, rect, format);

            if (format & (DT_CALCRECT as DWORD)) != 0 {
                break 'cleanup;
            }
        } else {
            top = (*rect).top as ::core::ffi::c_int;
        }

        y = (*rect).top as ::core::ffi::c_int;
        lh = (*font).metrics.tmHeight as ::core::ffi::c_int;
        width = ((*rect).right - (*rect).left) as ::core::ffi::c_int;

        if sprite.is_null() {
            D3DXCreateSprite((*font).device, &raw mut target);
            ID3DXSprite_Begin(target, 0 as DWORD);
        }

        while !string.is_null() {
            let mut line_len: ::core::ffi::c_uint = 0;
            let mut i: ::core::ffi::c_uint;
            let mut results: GCP_RESULTSW = ::core::mem::zeroed::<GCP_RESULTSW>();

            string = read_line(
                (*font).hdc,
                string,
                &raw mut count,
                line,
                &raw mut line_len,
                width,
                format,
                &raw mut size,
            );

            if (format & (DT_CENTER as DWORD)) != 0 {
                x = (((*rect).left + (*rect).right - size.cx)
                    / (2 as LONG)) as ::core::ffi::c_int;
            } else if (format & (DT_RIGHT as DWORD)) != 0 {
                x = ((*rect).right - size.cx) as ::core::ffi::c_int;
            } else {
                x = (*rect).left as ::core::ffi::c_int;
            }

            memset(
                &raw mut results as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                ::core::mem::size_of::<GCP_RESULTSW>() as size_t,
            );
            results.nGlyphs = line_len as UINT;

            results.lpCaretPos = malloc(
                (line_len as size_t).wrapping_mul(::core::mem::size_of::<INT>() as size_t),
            ) as *mut INT;
            if results.lpCaretPos.is_null() {
                break 'cleanup;
            }

            results.lpGlyphs = malloc(
                (line_len as size_t).wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
            ) as LPWSTR;
            if results.lpGlyphs.is_null() {
                free(results.lpCaretPos as *mut ::core::ffi::c_void);
                break 'cleanup;
            }

            GetCharacterPlacementW(
                (*font).hdc,
                line,
                line_len as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
                &raw mut results,
                0 as DWORD,
            );

            i = 0 as ::core::ffi::c_uint;
            while i < results.nGlyphs {
                'iter: {
                    let mut texture: *mut IDirect3DTexture9 =
                        ::core::ptr::null_mut::<IDirect3DTexture9>();
                    let mut pos: D3DXVECTOR3 = ::core::mem::zeroed::<D3DXVECTOR3>();
                    let mut cell_inc: POINT = ::core::mem::zeroed::<POINT>();
                    let mut black_box: RECT = ::core::mem::zeroed::<RECT>();

                    ID3DXFont_GetGlyphData(
                        iface,
                        *results.lpGlyphs.offset(i as isize) as UINT,
                        &raw mut texture,
                        &raw mut black_box,
                        &raw mut cell_inc,
                    );

                    if texture.is_null() {
                        break 'iter;
                    }

                    pos.x = (cell_inc.x + x + *results.lpCaretPos.offset(i as isize))
                        as ::core::ffi::c_float;
                    pos.y = (cell_inc.y + y) as ::core::ffi::c_float;
                    pos.z = 0 as ::core::ffi::c_float;

                    if (format & (DT_NOCLIP as DWORD)) == 0 {
                        if pos.x > (*rect).right as ::core::ffi::c_float {
                            IDirect3DTexture9_Release(texture);
                            break 'iter;
                        }

                        if pos.x + black_box.right as ::core::ffi::c_float
                            - black_box.left as ::core::ffi::c_float
                            > (*rect).right as ::core::ffi::c_float
                        {
                            black_box.right = (((black_box.left + (*rect).right)
                                as ::core::ffi::c_float)
                                - pos.x) as LONG;
                        }

                        if pos.y + black_box.bottom as ::core::ffi::c_float
                            - black_box.top as ::core::ffi::c_float
                            > (*rect).bottom as ::core::ffi::c_float
                        {
                            black_box.bottom = (((black_box.top + (*rect).bottom)
                                as ::core::ffi::c_float)
                                - pos.y) as LONG;
                        }
                    }

                    hr = ID3DXSprite_Draw(
                        target,
                        texture,
                        &raw mut black_box,
                        ::core::ptr::null::<D3DXVECTOR3>(),
                        &raw mut pos,
                        color,
                    );
                    IDirect3DTexture9_Release(texture);
                    if hr < (0 as HRESULT) {
                        free(results.lpCaretPos as *mut ::core::ffi::c_void);
                        free(results.lpGlyphs as *mut ::core::ffi::c_void);
                        break 'cleanup;
                    }
                }
                i = i.wrapping_add(1);
            }

            free(results.lpCaretPos as *mut ::core::ffi::c_void);
            free(results.lpGlyphs as *mut ::core::ffi::c_void);

            y += lh;
            if ((DT_NOCLIP as DWORD) & format) == 0 && y > (*rect).bottom {
                break;
            }
        }

        ret = y - top;
    }

    if target != sprite {
        ID3DXSprite_End(target);
        ID3DXSprite_Release(target);
    }

    free(line as *mut ::core::ffi::c_void);

    return ret as INT;
}
unsafe extern "system" fn ID3DXFontImpl_OnLostDevice(iface: *mut ID3DXFont) -> HRESULT {
    FIXME!("iface %p stub!\n", iface);
    D3D_OK
}
unsafe extern "system" fn ID3DXFontImpl_OnResetDevice(iface: *mut ID3DXFont) -> HRESULT {
    FIXME!("iface %p stub\n", iface);
    D3D_OK
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCreateFontA(
    device: *mut IDirect3DDevice9,
    height: INT,
    width: UINT,
    weight: UINT,
    miplevels: UINT,
    italic: BOOL,
    charset: DWORD,
    precision: DWORD,
    quality: DWORD,
    pitchandfamily: DWORD,
    facename: *const CHAR,
    font: *mut *mut ID3DXFont,
) -> HRESULT {
    let mut desc: D3DXFONT_DESCA = core::mem::zeroed();

    if device.is_null() || font.is_null() {
        return D3DERR_INVALIDCALL;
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
        lstrcpyA(&raw mut desc.FaceName as LPSTR, facename as LPCSTR);
    } else {
        desc.FaceName[0 as usize] = '\0' as i32 as CHAR;
    }

    return D3DXCreateFontIndirectA(
        device as *mut IDirect3DDevice9,
        &raw mut desc,
        font as *mut *mut ID3DXFont,
    );
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCreateFontW(
    device: *mut IDirect3DDevice9,
    height: INT,
    width: UINT,
    weight: UINT,
    miplevels: UINT,
    italic: BOOL,
    charset: DWORD,
    precision: DWORD,
    quality: DWORD,
    pitchandfamily: DWORD,
    facename: *const WCHAR,
    font: *mut *mut ID3DXFont,
) -> HRESULT {
    let mut desc: D3DXFONT_DESCW = core::mem::zeroed();

    if device.is_null() || font.is_null() {
        return D3DERR_INVALIDCALL;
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
        lstrcpyW(core::ptr::addr_of_mut!(desc.FaceName) as LPWSTR, facename as LPCWSTR);
    } else {
        desc.FaceName[0 as usize] = '\0' as WCHAR;
    }

    return D3DXCreateFontIndirectW(device, &raw mut desc, font);
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCreateFontIndirectA(
    device: *mut IDirect3DDevice9,
    desc: *const D3DXFONT_DESCA,
    font: *mut *mut ID3DXFont,
) -> HRESULT {
    let mut widedesc: D3DXFONT_DESCW = core::mem::zeroed();

    if device.is_null() || desc.is_null() || font.is_null() {
        return D3DERR_INVALIDCALL;
    }

    memcpy(
        &mut widedesc as *mut D3DXFONT_DESCW as *mut core::ffi::c_void,
        desc as *const core::ffi::c_void,
        (FIELD_OFFSET!(D3DXFONT_DESCA, FaceName)) as usize,
    );
    MultiByteToWideChar(
        CP_ACP,
        0,
        (*desc).FaceName.as_ptr() as LPCSTR,
        -(1),
        widedesc.FaceName.as_mut_ptr() as LPWSTR,
        ARRAY_SIZE!(widedesc.FaceName) as core::ffi::c_int,
    );
    return D3DXCreateFontIndirectW(device, &mut widedesc, font);
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCreateFontIndirectW(
    device: *mut IDirect3DDevice9,
    desc: *const D3DXFONT_DESCW,
    font: *mut *mut ID3DXFont,
) -> HRESULT {
    TRACE!("(%p, %p, %p)\n", device, desc, font);
    let mut cpars: D3DDEVICE_CREATION_PARAMETERS = core::mem::zeroed();
    let mut object: *mut d3dx_font = core::ptr::null_mut();
    let mut mode: D3DDISPLAYMODE = core::mem::zeroed();
    let mut d3d: *mut IDirect3D9 = core::ptr::null_mut();
    let mut hr: HRESULT;

    if device.is_null() || desc.is_null() || font.is_null() {
        return D3DERR_INVALIDCALL;
    }

    /* the device MUST support D3DFMT_A8R8G8B8 */
    IDirect3DDevice9_GetDirect3D(device, &mut d3d);
    IDirect3DDevice9_GetCreationParameters(device, &mut cpars);
    IDirect3DDevice9_GetDisplayMode(device, 0, &mut mode);
    hr = IDirect3D9_CheckDeviceFormat(
        d3d,
        cpars.AdapterOrdinal,
        cpars.DeviceType,
        mode.Format,
        0,
        D3DRTYPE_TEXTURE,
        D3DFMT_A8R8G8B8,
    );
    if hr < 0 {
        IDirect3D9_Release(d3d);
        return D3DXERR_INVALIDDATA;
    }
    IDirect3D9_Release(d3d);

    object = calloc(1, core::mem::size_of::<d3dx_font>()) as *mut d3dx_font;
    if object.is_null() {
        *font = core::ptr::null_mut();
        return E_OUTOFMEMORY;
    }
    (*object).ID3DXFont_iface.lpVtbl = &D3DXFont_Vtbl as *const _ as *const _;
    (*object).ref_ = 1;
    (*object).device = device;
    (*object).desc = *desc;

    (*object).hdc = CreateCompatibleDC(core::ptr::null_mut());
    if (*object).hdc.is_null() {
        free(object as *mut _);
        return D3DXERR_INVALIDDATA;
    }

    (*object).hfont = CreateFontW(
        (*desc).Height,
        ((*desc).Width) as i32,
        0,
        0,
        ((*desc).Weight) as i32,
        (*desc).Italic as _,
        FALSE,
        FALSE,
        (*desc).CharSet as _,
        (*desc).OutputPrecision as _,
        CLIP_DEFAULT_PRECIS,
        (*desc).Quality as _,
        (*desc).PitchAndFamily as _,
        (*desc).FaceName.as_ptr(),
    );
    if (*object).hfont.is_null() {
        DeleteDC((*object).hdc);
        free(object as *mut _);
        return D3DXERR_INVALIDDATA;
    }
    SelectObject((*object).hdc, (*object).hfont as _);

    wine_rb_init(&mut (*object).glyph_tree, Some(glyph_rb_compare));

    if GetTextMetricsW((*object).hdc, &mut (*object).metrics) == 0 {
        DeleteObject((*object).hfont as _);
        DeleteDC((*object).hdc);
        free(object as *mut _);
        return D3DXERR_INVALIDDATA;
    }

    (*object).glyph_size = make_pow2((*object).metrics.tmHeight as _) as _;

    (*object).texture_size = (*object).glyph_size;
    if (*object).glyph_size < 256 {
        (*object).texture_size = min!(
            256,
            (*object).texture_size * 16,
        );
    }

    (*object).glyphs_per_texture = (*object).texture_size * (*object).texture_size
        / ((*object).glyph_size * (*object).glyph_size);
    (*object).texture_pos = (*object).glyphs_per_texture;

    IDirect3DDevice9_AddRef(device);
    *font = &mut (*object).ID3DXFont_iface as *mut _ as *mut ID3DXFont;

    D3D_OK
}

// COM vtable tables — generated from font.c by vtbl_gen.py
/// font.c:823 `static const ID3DXFontVtbl D3DXFont_Vtbl`  (slot order: rust:types_amd64.rs)
pub static D3DXFont_Vtbl: ID3DXFontVtbl = ID3DXFontVtbl {
    QueryInterface: Some(ID3DXFontImpl_QueryInterface),
    AddRef: Some(ID3DXFontImpl_AddRef),
    Release: Some(ID3DXFontImpl_Release),
    GetDevice: Some(ID3DXFontImpl_GetDevice),
    GetDescA: Some(ID3DXFontImpl_GetDescA),
    GetDescW: Some(ID3DXFontImpl_GetDescW),
    GetTextMetricsA: Some(ID3DXFontImpl_GetTextMetricsA),
    GetTextMetricsW: Some(ID3DXFontImpl_GetTextMetricsW),
    GetDC: Some(ID3DXFontImpl_GetDC),
    GetGlyphData: Some(ID3DXFontImpl_GetGlyphData),
    PreloadCharacters: Some(ID3DXFontImpl_PreloadCharacters),
    PreloadGlyphs: Some(ID3DXFontImpl_PreloadGlyphs),
    PreloadTextA: Some(ID3DXFontImpl_PreloadTextA),
    PreloadTextW: Some(ID3DXFontImpl_PreloadTextW),
    DrawTextA: Some(ID3DXFontImpl_DrawTextA),
    DrawTextW: Some(ID3DXFontImpl_DrawTextW),
    OnLostDevice: Some(ID3DXFontImpl_OnLostDevice),
    OnResetDevice: Some(ID3DXFontImpl_OnResetDevice),
};


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * Copyright (C) 2008 Tony Wasserka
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
//  *
//  */
//
//
// #include "d3dx9_private.h"
//
// #include "usp10.h"
//
// WINE_DEFAULT_DEBUG_CHANNEL(d3dx);
//
// struct d3dx_glyph
// {
//     unsigned int id;
//     RECT black_box;
//     POINT cell_inc;
//     IDirect3DTexture9 *texture;
//
//     struct wine_rb_entry entry;
// };
//
// struct d3dx_font
// {
//     ID3DXFont ID3DXFont_iface;
//     LONG ref;
//
//     IDirect3DDevice9 *device;
//     D3DXFONT_DESCW desc;
//     TEXTMETRICW metrics;
//
//     HDC hdc;
//     HFONT hfont;
//
//     struct wine_rb_tree glyph_tree;
//
//     IDirect3DTexture9 **textures;
//     unsigned int texture_count, texture_pos;
//
//     unsigned int texture_size, glyph_size, glyphs_per_texture;
// };
//
// static int glyph_rb_compare(const void *key, const struct wine_rb_entry *entry)
// {
//     struct d3dx_glyph *glyph = WINE_RB_ENTRY_VALUE(entry, struct d3dx_glyph, entry);
//     unsigned int id = (UINT_PTR)key;
//
//     return id - glyph->id;
// }
//
// static void glyph_rb_free(struct wine_rb_entry *entry, void *context)
// {
//     struct d3dx_glyph *glyph = WINE_RB_ENTRY_VALUE(entry, struct d3dx_glyph, entry);
//
//     free(glyph);
// }
//
// static inline struct d3dx_font *impl_from_ID3DXFont(ID3DXFont *iface)
// {
//     return CONTAINING_RECORD(iface, struct d3dx_font, ID3DXFont_iface);
// }
//
// static HRESULT WINAPI ID3DXFontImpl_QueryInterface(ID3DXFont *iface, REFIID riid, void **out)
// {
//     TRACE("iface %p, riid %s, out %p.\n", iface, debugstr_guid(riid), out);
//
//     if (IsEqualGUID(riid, &IID_ID3DXFont)
//             || IsEqualGUID(riid, &IID_IUnknown))
//     {
//         IUnknown_AddRef(iface);
//         *out = iface;
//         return S_OK;
//     }
//
//     WARN("%s not implemented, returning E_NOINTERFACE.\n", debugstr_guid(riid));
//
//     *out = NULL;
//     return E_NOINTERFACE;
// }
//
// static ULONG WINAPI ID3DXFontImpl_AddRef(ID3DXFont *iface)
// {
//     struct d3dx_font *font = impl_from_ID3DXFont(iface);
//     ULONG ref = InterlockedIncrement(&font->ref);
//
//     TRACE("%p increasing refcount to %lu.\n", iface, ref);
//     return ref;
// }
//
// static ULONG WINAPI ID3DXFontImpl_Release(ID3DXFont *iface)
// {
//     struct d3dx_font *font = impl_from_ID3DXFont(iface);
//     ULONG ref = InterlockedDecrement(&font->ref);
//     unsigned int i;
//
//     TRACE("%p decreasing refcount to %lu.\n", iface, ref);
//
//     if (!ref)
//     {
//         for (i = 0; i < font->texture_count; ++i)
//             IDirect3DTexture9_Release(font->textures[i]);
//
//         free(font->textures);
//
//         wine_rb_destroy(&font->glyph_tree, glyph_rb_free, NULL);
//
//         DeleteObject(font->hfont);
//         DeleteDC(font->hdc);
//         IDirect3DDevice9_Release(font->device);
//         free(font);
//     }
//     return ref;
// }
//
// static HRESULT WINAPI ID3DXFontImpl_GetDevice(ID3DXFont *iface, IDirect3DDevice9 **device)
// {
//     struct d3dx_font *font = impl_from_ID3DXFont(iface);
//
//     TRACE("iface %p, device %p\n", iface, device);
//
//     if( !device ) return D3DERR_INVALIDCALL;
//     *device = font->device;
//     IDirect3DDevice9_AddRef(font->device);
//
//     return D3D_OK;
// }
//
// static HRESULT WINAPI ID3DXFontImpl_GetDescA(ID3DXFont *iface, D3DXFONT_DESCA *desc)
// {
//     struct d3dx_font *font = impl_from_ID3DXFont(iface);
//
//     TRACE("iface %p, desc %p\n", iface, desc);
//
//     if( !desc ) return D3DERR_INVALIDCALL;
//     memcpy(desc, &font->desc, FIELD_OFFSET(D3DXFONT_DESCA, FaceName));
//     WideCharToMultiByte(CP_ACP, 0, font->desc.FaceName, -1, desc->FaceName, ARRAY_SIZE(desc->FaceName), NULL, NULL);
//
//     return D3D_OK;
// }
//
// static HRESULT WINAPI ID3DXFontImpl_GetDescW(ID3DXFont *iface, D3DXFONT_DESCW *desc)
// {
//     struct d3dx_font *font = impl_from_ID3DXFont(iface);
//
//     TRACE("iface %p, desc %p\n", iface, desc);
//
//     if( !desc ) return D3DERR_INVALIDCALL;
//     *desc = font->desc;
//
//     return D3D_OK;
// }
//
// static BOOL WINAPI ID3DXFontImpl_GetTextMetricsA(ID3DXFont *iface, TEXTMETRICA *metrics)
// {
//     struct d3dx_font *font = impl_from_ID3DXFont(iface);
//     TRACE("iface %p, metrics %p\n", iface, metrics);
//     return GetTextMetricsA(font->hdc, metrics);
// }
//
// static BOOL WINAPI ID3DXFontImpl_GetTextMetricsW(ID3DXFont *iface, TEXTMETRICW *metrics)
// {
//     struct d3dx_font *font = impl_from_ID3DXFont(iface);
//     TRACE("iface %p, metrics %p\n", iface, metrics);
//     return GetTextMetricsW(font->hdc, metrics);
// }
//
// static HDC WINAPI ID3DXFontImpl_GetDC(ID3DXFont *iface)
// {
//     struct d3dx_font *font = impl_from_ID3DXFont(iface);
//     TRACE("iface %p\n", iface);
//     return font->hdc;
// }
//
// static HRESULT WINAPI ID3DXFontImpl_GetGlyphData(ID3DXFont *iface, UINT glyph,
//         IDirect3DTexture9 **texture, RECT *black_box, POINT *cell_inc)
// {
//     struct d3dx_font *font = impl_from_ID3DXFont(iface);
//     struct wine_rb_entry *entry;
//     HRESULT hr;
//
//     TRACE("iface %p, glyph %#x, texture %p, black_box %p, cell_inc %p.\n",
//           iface, glyph, texture, black_box, cell_inc);
//
//     hr = ID3DXFont_PreloadGlyphs(iface, glyph, glyph);
//     if (FAILED(hr))
//         return hr;
//
//     entry = wine_rb_get(&font->glyph_tree, ULongToPtr(glyph));
//     if (entry)
//     {
//         struct d3dx_glyph *current_glyph = WINE_RB_ENTRY_VALUE(entry, struct d3dx_glyph, entry);
//
//         if (cell_inc)
//             *cell_inc = current_glyph->cell_inc;
//         if (black_box)
//             *black_box = current_glyph->black_box;
//         if (texture)
//         {
//             *texture = current_glyph->texture;
//             if (*texture)
//                 IDirect3DTexture9_AddRef(current_glyph->texture);
//         }
//         return D3D_OK;
//     }
//
//     return D3DXERR_INVALIDDATA;
// }
//
// static HRESULT WINAPI ID3DXFontImpl_PreloadCharacters(ID3DXFont *iface, UINT first, UINT last)
// {
//     struct d3dx_font *font = impl_from_ID3DXFont(iface);
//     unsigned int i, count, start, end;
//     WORD *indices;
//     WCHAR *chars;
//
//     TRACE("iface %p, first %u, last %u.\n", iface, first, last);
//
//     if (last < first)
//         return D3D_OK;
//
//     count = last - first + 1;
//     indices = calloc(count, sizeof(*indices));
//     if (!indices)
//         return E_OUTOFMEMORY;
//
//     chars = calloc(count, sizeof(*chars));
//     if (!chars)
//     {
//         free(indices);
//         return E_OUTOFMEMORY;
//     }
//
//     for (i = 0; i < count; ++i)
//         chars[i] = first + i;
//
//     GetGlyphIndicesW(font->hdc, chars, count, indices, 0);
//
//     start = end = indices[0];
//     for (i = 1; i < count; ++i)
//     {
//         if (indices[i] == end + 1)
//         {
//             end = indices[i];
//             continue;
//         }
//         ID3DXFont_PreloadGlyphs(iface, start, end);
//         start = end = indices[i];
//     }
//     ID3DXFont_PreloadGlyphs(iface, start, end);
//
//     free(chars);
//     free(indices);
//
//     return D3D_OK;
// }
//
// static uint32_t morton_decode(uint32_t x)
// {
//     x &= 0x55555555;
//     x = (x ^ (x >> 1)) & 0x33333333;
//     x = (x ^ (x >> 2)) & 0x0f0f0f0f;
//     x = (x ^ (x >> 4)) & 0x00ff00ff;
//     x = (x ^ (x >> 8)) & 0x0000ffff;
//     return x;
// }
//
// /* The glyphs are stored in a grid. Cell sizes vary between different font
//  * sizes.
//  *
//  * The grid is filled in Morton order:
//  *  1   2   5   6  17  18  21  22
//  *  3   4   7   8  19  20  23  24
//  *  9  10  13  14  25  26  29  30
//  * 11  12  15  16  27  28  31  32
//  * 33  34 ...
//  * ...
//  *
//  * i.e. we try to fill one small square, then three equal-sized squares so
//  * that we get one big square, etc.
//  *
//  * The glyphs are positioned around their baseline, which is located at y
//  * position glyph_size * i + tmAscent. Concerning the x position, the glyphs
//  * are centered around glyph_size * (i + 0.5). */
// static HRESULT WINAPI ID3DXFontImpl_PreloadGlyphs(ID3DXFont *iface, UINT first, UINT last)
// {
//     static const MAT2 mat = { {0,1}, {0,0}, {0,0}, {0,1} };
//     struct d3dx_font *font = impl_from_ID3DXFont(iface);
//     IDirect3DTexture9 *current_texture = NULL;
//     unsigned int size, stride, glyph, x, y;
//     struct d3dx_glyph *current_glyph;
//     D3DLOCKED_RECT lockrect;
//     GLYPHMETRICS metrics;
//     BOOL mapped = FALSE;
//     DWORD *pixel_data;
//     BYTE *buffer;
//     HRESULT hr;
//
//     TRACE("iface %p, first %u, last %u.\n", iface, first, last);
//
//     if (last < first)
//         return D3D_OK;
//
//     if (font->texture_count)
//         current_texture = font->textures[font->texture_count - 1];
//
//     for (glyph = first; glyph <= last; ++glyph)
//     {
//         if (wine_rb_get(&font->glyph_tree, ULongToPtr(glyph)))
//             continue;
//
//         current_glyph = malloc(sizeof(*current_glyph));
//         if (!current_glyph)
//         {
//             if (mapped)
//                 IDirect3DTexture9_UnlockRect(current_texture, 0);
//             return E_OUTOFMEMORY;
//         }
//
//         current_glyph->id = glyph;
//         current_glyph->texture = NULL;
//         wine_rb_put(&font->glyph_tree, ULongToPtr(current_glyph->id), &current_glyph->entry);
//
//         size = GetGlyphOutlineW(font->hdc, glyph, GGO_GLYPH_INDEX | GGO_GRAY8_BITMAP, &metrics, 0, NULL, &mat);
//         if (size == GDI_ERROR)
//         {
//             WARN("GetGlyphOutlineW failed.\n");
//             continue;
//         }
//         if (!size)
//             continue;
//
//         buffer = malloc(size);
//         if (!buffer)
//         {
//             if (mapped)
//                 IDirect3DTexture9_UnlockRect(current_texture, 0);
//             return E_OUTOFMEMORY;
//         }
//
//         GetGlyphOutlineW(font->hdc, glyph, GGO_GLYPH_INDEX | GGO_GRAY8_BITMAP, &metrics, size, buffer, &mat);
//
//         if (font->texture_pos == font->glyphs_per_texture)
//         {
//             unsigned int new_texture_count = font->texture_count + 1;
//             IDirect3DTexture9 **new_textures;
//
//             if (mapped)
//                 IDirect3DTexture9_UnlockRect(current_texture, 0);
//             mapped = FALSE;
//             new_textures = realloc(font->textures, new_texture_count * sizeof(*new_textures));
//             if (!new_textures)
//             {
//                 free(buffer);
//                 return E_OUTOFMEMORY;
//             }
//             font->textures = new_textures;
//
//             if (FAILED(hr = IDirect3DDevice9_CreateTexture(font->device, font->texture_size,
//                     font->texture_size, 0, 0, D3DFMT_A8R8G8B8, D3DPOOL_MANAGED,
//                     &font->textures[font->texture_count], NULL)))
//             {
//                 free(buffer);
//                 return hr;
//             }
//
//             current_texture = font->textures[font->texture_count++];
//             font->texture_pos = 0;
//         }
//
//         if (!mapped)
//         {
//             if (FAILED(hr = IDirect3DTexture9_LockRect(current_texture, 0, &lockrect, NULL, 0)))
//             {
//                 free(buffer);
//                 return hr;
//             }
//             mapped = TRUE;
//         }
//
//         x = morton_decode(font->texture_pos) * font->glyph_size;
//         y = morton_decode(font->texture_pos >> 1) * font->glyph_size;
//
//         current_glyph->black_box.left = x - metrics.gmptGlyphOrigin.x + font->glyph_size / 2
//                 - metrics.gmBlackBoxX / 2;
//         current_glyph->black_box.top = y - metrics.gmptGlyphOrigin.y + font->metrics.tmAscent + 1;
//         current_glyph->black_box.right = current_glyph->black_box.left + metrics.gmBlackBoxX;
//         current_glyph->black_box.bottom = current_glyph->black_box.top + metrics.gmBlackBoxY;
//         current_glyph->cell_inc.x = metrics.gmptGlyphOrigin.x - 1;
//         current_glyph->cell_inc.y = font->metrics.tmAscent - metrics.gmptGlyphOrigin.y - 1;
//         current_glyph->texture = current_texture;
//
//         pixel_data = lockrect.pBits;
//         stride = (metrics.gmBlackBoxX + 3) & ~3;
//         for (y = 0; y < metrics.gmBlackBoxY; ++y)
//             for (x = 0; x < metrics.gmBlackBoxX; ++x)
//                 pixel_data[(current_glyph->black_box.top + y) * lockrect.Pitch / 4
//                         + current_glyph->black_box.left + x] =
//                         (buffer[y * stride + x] * 255 / 64 << 24) | 0x00ffffffu;
//
//         free(buffer);
//         ++font->texture_pos;
//     }
//     if (mapped)
//         IDirect3DTexture9_UnlockRect(current_texture, 0);
//
//     return D3D_OK;
// }
//
// static HRESULT WINAPI ID3DXFontImpl_PreloadTextA(ID3DXFont *iface, const char *string, INT count)
// {
//     WCHAR *wstr;
//     HRESULT hr;
//     int countW;
//
//     TRACE("iface %p, string %s, count %d.\n", iface, debugstr_an(string, count), count);
//
//     if (!string && !count)
//         return D3D_OK;
//
//     if (!string)
//         return D3DERR_INVALIDCALL;
//
//     countW = MultiByteToWideChar(CP_ACP, 0, string, count < 0 ? -1 : count, NULL, 0);
//
//     wstr = malloc(countW * sizeof(*wstr));
//     if (!wstr)
//         return E_OUTOFMEMORY;
//
//     MultiByteToWideChar(CP_ACP, 0, string, count < 0 ? -1 : count, wstr, countW);
//
//     hr = ID3DXFont_PreloadTextW(iface, wstr, count < 0 ? countW - 1 : countW);
//
//     free(wstr);
//
//     return hr;
// }
//
// static HRESULT WINAPI ID3DXFontImpl_PreloadTextW(ID3DXFont *iface, const WCHAR *string, INT count)
// {
//     struct d3dx_font *font = impl_from_ID3DXFont(iface);
//     WORD *indices;
//     int i;
//
//     TRACE("iface %p, string %s, count %d.\n", iface, debugstr_wn(string, count), count);
//
//     if (!string && !count)
//         return D3D_OK;
//
//     if (!string)
//         return D3DERR_INVALIDCALL;
//
//     if (count < 0)
//         count = lstrlenW(string);
//
//     indices = malloc(count * sizeof(*indices));
//     if (!indices)
//         return E_OUTOFMEMORY;
//
//     GetGlyphIndicesW(font->hdc, string, count, indices, 0);
//
//     for (i = 0; i < count; ++i)
//         ID3DXFont_PreloadGlyphs(iface, indices[i], indices[i]);
//
//     free(indices);
//
//     return D3D_OK;
// }
//
// static INT WINAPI ID3DXFontImpl_DrawTextA(ID3DXFont *iface, ID3DXSprite *sprite,
//         const char *string, INT count, RECT *rect, DWORD format, D3DCOLOR color)
// {
//     int ret, countW;
//     WCHAR *wstr;
//
//     TRACE("iface %p, sprite %p, string %s, count %d, rect %s, format %#lx, color 0x%08lx.\n",
//           iface,  sprite, debugstr_an(string, count), count, wine_dbgstr_rect(rect), format, color);
//
//     if (!string || !count)
//         return 0;
//
//     countW = MultiByteToWideChar(CP_ACP, 0, string, count < 0 ? -1 : count, NULL, 0);
//
//     if (!countW)
//         return 0;
//
//     wstr = calloc(countW, sizeof(*wstr));
//     if (!wstr)
//         return 0;
//
//     MultiByteToWideChar(CP_ACP, 0, string, count < 0 ? -1 : count, wstr, countW);
//
//     ret = ID3DXFont_DrawTextW(iface, sprite, wstr, count < 0 ? countW - 1 : countW,
//                               rect, format, color);
//
//     free(wstr);
//
//     return ret;
// }
//
// static void word_break(HDC hdc, const WCHAR *str, unsigned int *str_len,
//         unsigned int chars_fit, unsigned int *chars_used, SIZE *size)
// {
//     SCRIPT_LOGATTR *sla;
//     SCRIPT_ANALYSIS sa;
//     unsigned int i;
//
//     *chars_used = 0;
//
//     sla = malloc(*str_len * sizeof(*sla));
//     if (!sla)
//         return;
//
//     memset(&sa, 0, sizeof(sa));
//     sa.eScript = SCRIPT_UNDEFINED;
//
//     ScriptBreak(str, *str_len, &sa, sla);
//
//     /* Work back from the last character that did fit to a place where we can break */
//     i = chars_fit;
//     while (i > 0 && !sla[i].fSoftBreak) /* chars_fit < *str_len so this is valid */
//         --i;
//
//     /* If the there is no word that fits put in all characters that do fit */
//     if (!sla[i].fSoftBreak)
//         i = chars_fit;
//
//     *chars_used = i;
//     if (sla[i].fWhiteSpace)
//         ++(*chars_used);
//
//     /* Remove extra spaces */
//     while (i > 0 && sla[i-1].fWhiteSpace)
//         --i;
//     *str_len = i;
//
//     /* Remeasure the string */
//     GetTextExtentExPointW(hdc, str, *str_len, 0, NULL, NULL, size);
//     free(sla);
// }
//
// static const WCHAR *read_line(HDC hdc, const WCHAR *str, unsigned int *count,
//         WCHAR *dest, unsigned int *dest_len, int width, DWORD format, SIZE *size)
// {
//     unsigned int orig_count = *count;
//     unsigned int i = 0;
//     int num_fit;
//
//     *dest_len = 0;
//     while (*count && (str[i] != '\n' || (format & DT_SINGLELINE)))
//     {
//         --(*count);
//         if (str[i] != '\r' && str[i] != '\n')
//             dest[(*dest_len)++] = str[i];
//         ++i;
//     }
//
//     num_fit = 0;
//     GetTextExtentExPointW(hdc, dest, *dest_len, width, &num_fit, NULL, size);
//
//     if (num_fit < *dest_len && (format & DT_WORDBREAK))
//     {
//         unsigned int chars_used;
//
//         word_break(hdc, dest, dest_len, num_fit, &chars_used, size);
//         *count = orig_count - chars_used;
//         i = chars_used;
//     }
//
//     if (*count && str[i] == '\n')
//     {
//         --(*count);
//         ++i;
//     }
//
//     if (*count)
//         return str + i;
//     return NULL;
// }
//
// static int compute_rect(struct d3dx_font *font, const WCHAR *string, unsigned int count,
//         WCHAR *line, RECT *rect, DWORD format)
// {
//     int y, lh, width, top = rect->top;
//     int max_width = 0;
//     SIZE size;
//
//     y = rect->top;
//     lh = font->metrics.tmHeight;
//     width = rect->right - rect->left;
//
//     while (string)
//     {
//         unsigned int line_len;
//
//         string = read_line(font->hdc, string, &count, line, &line_len, width, format, &size);
//
//         if (size.cx > max_width)
//             max_width = size.cx;
//
//         y += lh;
//         if (!(format & DT_NOCLIP) && (y > rect->bottom))
//             break;
//     }
//
//     if (format & DT_CENTER)
//     {
//         rect->left += (rect->right - rect->left - max_width) / 2;
//         rect->right = rect->left + max_width;
//     }
//     else if (format & DT_RIGHT)
//     {
//         rect->left = rect->right - max_width;
//     }
//     else
//     {
//         rect->right = rect->left + max_width;
//     }
//
//     if (format & DT_VCENTER)
//     {
//         rect->top += (rect->bottom - y) / 2;
//         rect->bottom = rect->top + y - top;
//     }
//     else if (format & DT_BOTTOM)
//     {
//         rect->top += rect->bottom - y;
//     }
//     else
//     {
//         rect->bottom = y;
//     }
//
//     return rect->bottom - top;
// }
//
// static INT WINAPI ID3DXFontImpl_DrawTextW(ID3DXFont *iface, ID3DXSprite *sprite,
//         const WCHAR *string, INT in_count, RECT *rect, DWORD format, D3DCOLOR color)
// {
//     struct d3dx_font *font = impl_from_ID3DXFont(iface);
//     int lh, x, y, width, top, ret = 0;
//     ID3DXSprite *target = sprite;
//     unsigned int count;
//     RECT r = {0};
//     WCHAR *line;
//     HRESULT hr;
//     SIZE size;
//
//     TRACE("iface %p, sprite %p, string %s, in_count %d, rect %s, format %#lx, color 0x%08lx.\n",
//           iface,  sprite, debugstr_wn(string, in_count), in_count, wine_dbgstr_rect(rect), format, color);
//
//     if (!string)
//         return 0;
//
//     count = in_count < 0 ? lstrlenW(string) : in_count;
//
//     if (!count)
//         return 0;
//
//     if (format & DT_CALCRECT)
//         format |= DT_NOCLIP;
//
//     if (format & DT_SINGLELINE)
//         format &= ~DT_WORDBREAK;
//
//     line = malloc(count * sizeof(*line));
//     if (!line)
//         return 0;
//
//     if (!rect || format & (DT_CALCRECT | DT_VCENTER | DT_BOTTOM))
//     {
//         if (!rect)
//         {
//             rect = &r;
//             format |= DT_NOCLIP;
//         }
//         else if (!(format & DT_CALCRECT))
//         {
//             r = *rect;
//             rect = &r;
//         }
//
//         top = rect->top;
//
//         ret = compute_rect(font, string, count, line, rect, format);
//
//         if (format & DT_CALCRECT)
//             goto cleanup;
//     }
//     else
//     {
//         top = rect->top;
//     }
//
//     y = rect->top;
//     lh = font->metrics.tmHeight;
//     width = rect->right - rect->left;
//
//     if (!sprite)
//     {
//         D3DXCreateSprite(font->device, &target);
//         ID3DXSprite_Begin(target, 0);
//     }
//
//     while (string)
//     {
//         unsigned int line_len, i;
//         GCP_RESULTSW results;
//
//         string = read_line(font->hdc, string, &count, line, &line_len, width, format, &size);
//
//         if (format & DT_CENTER)
//             x = (rect->left + rect->right - size.cx) / 2;
//         else if (format & DT_RIGHT)
//             x = rect->right - size.cx;
//         else
//             x = rect->left;
//
//         memset(&results, 0, sizeof(results));
//         results.nGlyphs = line_len;
//
//         results.lpCaretPos = malloc(line_len * sizeof(*results.lpCaretPos));
//         if (!results.lpCaretPos)
//             goto cleanup;
//
//         results.lpGlyphs = malloc(line_len * sizeof(*results.lpGlyphs));
//         if (!results.lpGlyphs)
//         {
//             free(results.lpCaretPos);
//             goto cleanup;
//         }
//
//         GetCharacterPlacementW(font->hdc, line, line_len, 0, &results, 0);
//
//         for (i = 0; i < results.nGlyphs; ++i)
//         {
//             IDirect3DTexture9 *texture;
//             D3DXVECTOR3 pos;
//             POINT cell_inc;
//             RECT black_box;
//
//             ID3DXFont_GetGlyphData(iface, results.lpGlyphs[i], &texture, &black_box, &cell_inc);
//
//             if (!texture)
//                 continue;
//
//             pos.x = cell_inc.x + x + results.lpCaretPos[i];
//             pos.y = cell_inc.y + y;
//             pos.z = 0;
//
//             if (!(format & DT_NOCLIP))
//             {
//                 if (pos.x > rect->right)
//                 {
//                     IDirect3DTexture9_Release(texture);
//                     continue;
//                 }
//
//                 if (pos.x + black_box.right - black_box.left > rect->right)
//                     black_box.right = black_box.left + rect->right - pos.x;
//
//                 if (pos.y + black_box.bottom - black_box.top > rect->bottom)
//                     black_box.bottom = black_box.top + rect->bottom - pos.y;
//             }
//
//             hr = ID3DXSprite_Draw(target, texture, &black_box, NULL, &pos, color);
//             IDirect3DTexture9_Release(texture);
//             if (FAILED(hr))
//             {
//                 free(results.lpCaretPos);
//                 free(results.lpGlyphs);
//                 goto cleanup;
//             }
//         }
//
//         free(results.lpCaretPos);
//         free(results.lpGlyphs);
//
//         y += lh;
//         if (!(DT_NOCLIP & format) && (y > rect->bottom))
//             break;
//     }
//
//     ret = y - top;
//
// cleanup:
//     if (target != sprite)
//     {
//         ID3DXSprite_End(target);
//         ID3DXSprite_Release(target);
//     }
//
//     free(line);
//
//     return ret;
// }
//
// static HRESULT WINAPI ID3DXFontImpl_OnLostDevice(ID3DXFont *iface)
// {
//     FIXME("iface %p stub!\n", iface);
//     return D3D_OK;
// }
//
// static HRESULT WINAPI ID3DXFontImpl_OnResetDevice(ID3DXFont *iface)
// {
//     FIXME("iface %p stub\n", iface);
//     return D3D_OK;
// }
//
// static const ID3DXFontVtbl D3DXFont_Vtbl =
// {
//     /*** IUnknown methods ***/
//     ID3DXFontImpl_QueryInterface,
//     ID3DXFontImpl_AddRef,
//     ID3DXFontImpl_Release,
//     /*** ID3DXFont methods ***/
//     ID3DXFontImpl_GetDevice,
//     ID3DXFontImpl_GetDescA,
//     ID3DXFontImpl_GetDescW,
//     ID3DXFontImpl_GetTextMetricsA,
//     ID3DXFontImpl_GetTextMetricsW,
//     ID3DXFontImpl_GetDC,
//     ID3DXFontImpl_GetGlyphData,
//     ID3DXFontImpl_PreloadCharacters,
//     ID3DXFontImpl_PreloadGlyphs,
//     ID3DXFontImpl_PreloadTextA,
//     ID3DXFontImpl_PreloadTextW,
//     ID3DXFontImpl_DrawTextA,
//     ID3DXFontImpl_DrawTextW,
//     ID3DXFontImpl_OnLostDevice,
//     ID3DXFontImpl_OnResetDevice
// };
//
// HRESULT WINAPI D3DXCreateFontA(struct IDirect3DDevice9 *device, INT height, UINT width,
//         UINT weight, UINT miplevels, BOOL italic, DWORD charset, DWORD precision, DWORD quality,
//         DWORD pitchandfamily, const char *facename, struct ID3DXFont **font)
// {
//     D3DXFONT_DESCA desc;
//
//     if( !device || !font ) return D3DERR_INVALIDCALL;
//
//     desc.Height=height;
//     desc.Width=width;
//     desc.Weight=weight;
//     desc.MipLevels=miplevels;
//     desc.Italic=italic;
//     desc.CharSet=charset;
//     desc.OutputPrecision=precision;
//     desc.Quality=quality;
//     desc.PitchAndFamily=pitchandfamily;
//     if(facename != NULL) lstrcpyA(desc.FaceName, facename);
//     else desc.FaceName[0] = '\0';
//
//     return D3DXCreateFontIndirectA(device, &desc, font);
// }
//
// HRESULT WINAPI D3DXCreateFontW(IDirect3DDevice9 *device, INT height, UINT width, UINT weight, UINT miplevels, BOOL italic, DWORD charset,
//                                DWORD precision, DWORD quality, DWORD pitchandfamily, const WCHAR *facename, ID3DXFont **font)
// {
//     D3DXFONT_DESCW desc;
//
//     if( !device || !font ) return D3DERR_INVALIDCALL;
//
//     desc.Height=height;
//     desc.Width=width;
//     desc.Weight=weight;
//     desc.MipLevels=miplevels;
//     desc.Italic=italic;
//     desc.CharSet=charset;
//     desc.OutputPrecision=precision;
//     desc.Quality=quality;
//     desc.PitchAndFamily=pitchandfamily;
//     if(facename != NULL) lstrcpyW(desc.FaceName, facename);
//     else desc.FaceName[0] = '\0';
//
//     return D3DXCreateFontIndirectW(device, &desc, font);
// }
//
// /***********************************************************************
//  *           D3DXCreateFontIndirectA    (D3DX9_36.@)
//  */
// HRESULT WINAPI D3DXCreateFontIndirectA(IDirect3DDevice9 *device, const D3DXFONT_DESCA *desc, ID3DXFont **font)
// {
//     D3DXFONT_DESCW widedesc;
//
//     if( !device || !desc || !font ) return D3DERR_INVALIDCALL;
//
//     /* Copy everything but the last structure member. This requires the
//        two D3DXFONT_DESC structures to be equal until the FaceName member */
//     memcpy(&widedesc, desc, FIELD_OFFSET(D3DXFONT_DESCA, FaceName));
//     MultiByteToWideChar(CP_ACP, 0, desc->FaceName, -1, widedesc.FaceName, ARRAY_SIZE(widedesc.FaceName));
//     return D3DXCreateFontIndirectW(device, &widedesc, font);
// }
//
// /***********************************************************************
//  *           D3DXCreateFontIndirectW    (D3DX9_36.@)
//  */
// HRESULT WINAPI D3DXCreateFontIndirectW(IDirect3DDevice9 *device, const D3DXFONT_DESCW *desc, ID3DXFont **font)
// {
//     D3DDEVICE_CREATION_PARAMETERS cpars;
//     struct d3dx_font *object;
//     D3DDISPLAYMODE mode;
//     IDirect3D9 *d3d;
//     HRESULT hr;
//
//     TRACE("(%p, %p, %p)\n", device, desc, font);
//
//     if( !device || !desc || !font ) return D3DERR_INVALIDCALL;
//
//     /* the device MUST support D3DFMT_A8R8G8B8 */
//     IDirect3DDevice9_GetDirect3D(device, &d3d);
//     IDirect3DDevice9_GetCreationParameters(device, &cpars);
//     IDirect3DDevice9_GetDisplayMode(device, 0, &mode);
//     hr = IDirect3D9_CheckDeviceFormat(d3d, cpars.AdapterOrdinal, cpars.DeviceType, mode.Format, 0, D3DRTYPE_TEXTURE, D3DFMT_A8R8G8B8);
//     if (FAILED(hr))
//     {
//         IDirect3D9_Release(d3d);
//         return D3DXERR_INVALIDDATA;
//     }
//     IDirect3D9_Release(d3d);
//
//     object = calloc(1, sizeof(*object));
//     if (!object)
//     {
//         *font = NULL;
//         return E_OUTOFMEMORY;
//     }
//     object->ID3DXFont_iface.lpVtbl = &D3DXFont_Vtbl;
//     object->ref = 1;
//     object->device = device;
//     object->desc = *desc;
//
//     object->hdc = CreateCompatibleDC(NULL);
//     if (!object->hdc)
//     {
//         free(object);
//         return D3DXERR_INVALIDDATA;
//     }
//
//     object->hfont = CreateFontW(desc->Height, desc->Width, 0, 0, desc->Weight, desc->Italic, FALSE, FALSE, desc->CharSet,
//                                 desc->OutputPrecision, CLIP_DEFAULT_PRECIS, desc->Quality, desc->PitchAndFamily, desc->FaceName);
//     if (!object->hfont)
//     {
//         DeleteDC(object->hdc);
//         free(object);
//         return D3DXERR_INVALIDDATA;
//     }
//     SelectObject(object->hdc, object->hfont);
//
//     wine_rb_init(&object->glyph_tree, glyph_rb_compare);
//
//     if (!GetTextMetricsW(object->hdc, &object->metrics))
//     {
//         DeleteObject(object->hfont);
//         DeleteDC(object->hdc);
//         free(object);
//         return D3DXERR_INVALIDDATA;
//     }
//
//     object->glyph_size = make_pow2(object->metrics.tmHeight);
//
//     object->texture_size = object->glyph_size;
//     if (object->glyph_size < 256)
//         object->texture_size = min(256, object->texture_size * 16);
//
//     object->glyphs_per_texture = object->texture_size * object->texture_size
//             / (object->glyph_size * object->glyph_size);
//     object->texture_pos = object->glyphs_per_texture;
//
//     IDirect3DDevice9_AddRef(device);
//     *font = &object->ID3DXFont_iface;
//
//     return D3D_OK;
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
