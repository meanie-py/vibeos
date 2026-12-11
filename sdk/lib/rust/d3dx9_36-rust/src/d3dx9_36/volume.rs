// rustconv-assembly: whole-tu
use crate::prelude::*;
use crate::d3dx9_36::d3dx_helpers::d3dx_image_cleanup;
use crate::d3dx9_36::util::d3dx_image_file_format_from_d3dximage_fileformat;
use crate::d3dx9_36::d3dx_helpers::d3dx_image_get_pixels;
use crate::d3dx9_36::d3dx_helpers::d3dx_image_init;
use crate::d3dx9_36::d3dx_helpers::d3dx_load_pixels_from_pixels;
use crate::d3dx9_36::d3dx_helpers::d3dx_pixels_init;
use crate::d3dx9_36::d3dx_helpers::debug_d3dx_image_file_format;
use crate::d3dx9_36::d3dx_helpers::get_aligned_rect;
use crate::d3dx9_36::d3dx_helpers::get_d3dx_pixel_format_info;
use core::ffi::c_void;

#[no_mangle]
pub unsafe extern "system" fn D3DXLoadVolumeFromFileA(
    dst_volume: *mut IDirect3DVolume9,
    dst_palette: *const PALETTEENTRY,
    dst_box: *const D3DBOX,
    filename: *const core::ffi::c_char,
    src_box: *const D3DBOX,
    filter: DWORD,
    color_key: D3DCOLOR,
    info: *mut D3DXIMAGE_INFO,
) -> HRESULT {
    TRACE!("dst_volume %p, dst_palette %p, dst_box %p, filename %s, src_box %p, filter %#lx, color_key 0x%08lx, info %p.\n",
            dst_volume, dst_palette, dst_box, debugstr_a(filename), src_box, filter, color_key, info);
    let mut hr: HRESULT;
    let mut length: core::ffi::c_int;
    let mut filenameW: *mut WCHAR;

    if dst_volume.is_null() || filename.is_null() {
        return D3DERR_INVALIDCALL;
    }

    length = MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        filename as LPCSTR,
        -(1 as core::ffi::c_int),
        core::ptr::null_mut::<WCHAR>(),
        0 as core::ffi::c_int,
    );
    filenameW = malloc(
        (length as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
    ) as *mut WCHAR;
    if filenameW.is_null() {
        return E_OUTOFMEMORY;
    }
    MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        filename as LPCSTR,
        -(1 as core::ffi::c_int),
        filenameW as LPWSTR,
        length,
    );

    hr = D3DXLoadVolumeFromFileW(
        dst_volume,
        dst_palette,
        dst_box,
        filenameW,
        src_box,
        filter,
        color_key,
        info,
    );
    free(filenameW as *mut core::ffi::c_void);

    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXLoadVolumeFromFileW(
    dst_volume: *mut IDirect3DVolume9,
    dst_palette: *const PALETTEENTRY,
    dst_box: *const D3DBOX,
    filename: *const WCHAR,
    src_box: *const D3DBOX,
    filter: DWORD,
    color_key: D3DCOLOR,
    info: *mut D3DXIMAGE_INFO,
) -> HRESULT {
    TRACE!("dst_volume %p, dst_palette %p, dst_box %p, filename %s, src_box %p, filter %#lx, color_key 0x%08lx, info %p.\n",
            dst_volume, dst_palette, dst_box, debugstr_w(filename), src_box, filter, color_key, info);
    let mut data_size: DWORD = 0;
    let mut hr: HRESULT = 0;
    let mut data: *mut ::core::ffi::c_void = core::ptr::null_mut();

    if dst_volume.is_null() || filename.is_null() {
        return D3DERR_INVALIDCALL;
    }

    if map_view_of_file(filename, core::ptr::addr_of_mut!(data), core::ptr::addr_of_mut!(data_size)) < 0 {
        return D3DXERR_INVALIDDATA;
    }

    hr = D3DXLoadVolumeFromFileInMemory(
        dst_volume,
        dst_palette,
        dst_box,
        data,
        data_size as UINT,
        src_box,
        filter,
        color_key,
        info,
    );
    UnmapViewOfFile(data as LPCVOID);

    return hr;
}
unsafe extern "C" fn set_d3dbox(box_: *mut D3DBOX, left: u32, top: u32, right: u32, bottom: u32, front: u32, back: u32) {
    (*box_).Left = left as UINT;
    (*box_).Top = top as UINT;
    (*box_).Right = right as UINT;
    (*box_).Bottom = bottom as UINT;
    (*box_).Front = front as UINT;
    (*box_).Back = back as UINT;
}
unsafe extern "C" fn d3dx_load_volume_from_memory(
    dst_volume: *mut IDirect3DVolume9,
    dst_palette: *const PALETTEENTRY,
    mut dst_box: *const D3DBOX,
    src_memory: *const ::core::ffi::c_void,
    src_format: d3dx_pixel_format_id,
    src_row_pitch: uint32_t,
    src_slice_pitch: uint32_t,
    src_palette: *const PALETTEENTRY,
    src_box: *const D3DBOX,
    filter: DWORD,
    color_key: D3DCOLOR,
) -> HRESULT {
    let mut src_format_desc: *const pixel_format_desc = core::ptr::null();
    let mut dst_format_desc: *const pixel_format_desc = core::ptr::null();
    let mut src_pixels: d3dx_pixels = core::mem::zeroed();
    let mut dst_pixels: d3dx_pixels = core::mem::zeroed();
    let mut dst_rect_aligned: RECT = core::mem::zeroed();
    let mut dst_rect_unaligned: RECT = core::mem::zeroed();
    let mut dst_box_aligned: D3DBOX = core::mem::zeroed();
    let mut dst_box_tmp: D3DBOX = core::mem::zeroed();
    let mut locked_box: D3DLOCKED_BOX = core::mem::zeroed();
    let mut desc: D3DVOLUME_DESC = core::mem::zeroed();
    let mut hr: HRESULT;

    IDirect3DVolume9_GetDesc(dst_volume, &raw mut desc);
    dst_format_desc = get_format_info(desc.Format);
    if is_unknown_format(dst_format_desc) != 0 {
        return E_NOTIMPL;
    }

    if dst_box.is_null() {
        set_d3dbox(
            &raw mut dst_box_tmp,
            0 as uint32_t,
            0 as uint32_t,
            desc.Width as uint32_t,
            desc.Height as uint32_t,
            0 as uint32_t,
            desc.Depth as uint32_t,
        );
        dst_box = &raw const dst_box_tmp;
    } else {
        if (*dst_box).Left >= (*dst_box).Right || (*dst_box).Right > desc.Width {
            return D3DERR_INVALIDCALL;
        }
        if (*dst_box).Top >= (*dst_box).Bottom || (*dst_box).Bottom > desc.Height {
            return D3DERR_INVALIDCALL;
        }
        if (*dst_box).Front >= (*dst_box).Back || (*dst_box).Back > desc.Depth {
            return D3DERR_INVALIDCALL;
        }
    }

    src_format_desc = get_d3dx_pixel_format_info(src_format);
    hr = d3dx_pixels_init(
        src_memory,
        src_row_pitch,
        src_slice_pitch,
        src_palette,
        (*src_format_desc).format,
        (*src_box).Left as uint32_t,
        (*src_box).Top as uint32_t,
        (*src_box).Right as uint32_t,
        (*src_box).Bottom as uint32_t,
        (*src_box).Front as uint32_t,
        (*src_box).Back as uint32_t,
        &raw mut src_pixels,
    );
    if hr < 0 {
        return hr;
    }

    get_aligned_rect(
        (*dst_box).Left as uint32_t,
        (*dst_box).Top as uint32_t,
        (*dst_box).Right as uint32_t,
        (*dst_box).Bottom as uint32_t,
        desc.Width as uint32_t,
        desc.Height as uint32_t,
        dst_format_desc,
        &raw mut dst_rect_aligned,
    );
    set_d3dbox(
        &raw mut dst_box_aligned,
        dst_rect_aligned.left as uint32_t,
        dst_rect_aligned.top as uint32_t,
        dst_rect_aligned.right as uint32_t,
        dst_rect_aligned.bottom as uint32_t,
        (*dst_box).Front as uint32_t,
        (*dst_box).Back as uint32_t,
    );

    hr = IDirect3DVolume9_LockBox(
        dst_volume,
        &raw mut locked_box,
        &raw mut dst_box_aligned,
        0 as DWORD,
    );
    if hr < 0 {
        return hr;
    }

    SetRect(
        &raw mut dst_rect_unaligned,
        (*dst_box).Left as ::core::ffi::c_int,
        (*dst_box).Top as ::core::ffi::c_int,
        (*dst_box).Right as ::core::ffi::c_int,
        (*dst_box).Bottom as ::core::ffi::c_int,
    );
    OffsetRect(
        &raw mut dst_rect_unaligned,
        -(dst_rect_aligned.left as ::core::ffi::c_int),
        -(dst_rect_aligned.top as ::core::ffi::c_int),
    );
    set_d3dx_pixels(
        &raw mut dst_pixels,
        locked_box.pBits,
        locked_box.RowPitch as uint32_t,
        locked_box.SlicePitch as uint32_t,
        dst_palette,
        (dst_box_aligned.Right as uint32_t).wrapping_sub(dst_box_aligned.Left as uint32_t),
        (dst_box_aligned.Bottom as uint32_t).wrapping_sub(dst_box_aligned.Top as uint32_t),
        (dst_box_aligned.Back as uint32_t).wrapping_sub(dst_box_aligned.Front as uint32_t),
        &raw mut dst_rect_unaligned,
    );

    hr = d3dx_load_pixels_from_pixels(
        &raw mut dst_pixels,
        dst_format_desc,
        &raw mut src_pixels,
        src_format_desc,
        filter as uint32_t,
        color_key as uint32_t,
    );
    IDirect3DVolume9_UnlockBox(dst_volume);
    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXLoadVolumeFromMemory(
    dst_volume: *mut IDirect3DVolume9,
    dst_palette: *const PALETTEENTRY,
    dst_box: *const D3DBOX,
    src_memory: *const ::core::ffi::c_void,
    src_format: D3DFORMAT,
    src_row_pitch: UINT,
    src_slice_pitch: UINT,
    src_palette: *const PALETTEENTRY,
    src_box: *const D3DBOX,
    mut filter: DWORD,
    color_key: D3DCOLOR,
) -> HRESULT {
    TRACE!("dst_volume %p, dst_palette %p, dst_box %p, src_memory %p, src_format %#x, src_row_pitch %u, src_slice_pitch %u, src_palette %p, src_box %p, filter %#lx, color_key 0x%08lx.\n",
            dst_volume, dst_palette, dst_box, src_memory, src_format, src_row_pitch, src_slice_pitch,
            src_palette, src_box, filter, color_key);
    let mut src_format_desc: *const pixel_format_desc;
    let mut hr: HRESULT;

    if dst_volume.is_null() || src_memory.is_null() || src_box.is_null() {
        return D3DERR_INVALIDCALL;
    }

    if src_format == D3DFMT_UNKNOWN
        || (*src_box).Left >= (*src_box).Right
        || (*src_box).Top >= (*src_box).Bottom
        || (*src_box).Front >= (*src_box).Back
    {
        return E_FAIL;
    }

    hr = d3dx9_handle_load_filter(&raw mut filter);
    if hr < 0 {
        return hr;
    }

    src_format_desc = get_format_info(src_format);
    if is_unknown_format(src_format_desc) != 0 {
        return E_NOTIMPL;
    }

    return d3dx_load_volume_from_memory(
        dst_volume,
        dst_palette,
        dst_box,
        src_memory,
        (*src_format_desc).format,
        src_row_pitch as uint32_t,
        src_slice_pitch as uint32_t,
        src_palette,
        src_box,
        filter,
        color_key,
    );
}

#[no_mangle]
pub unsafe extern "system" fn D3DXLoadVolumeFromFileInMemory(
    dst_volume: *mut IDirect3DVolume9,
    dst_palette: *const PALETTEENTRY,
    dst_box: *const D3DBOX,
    src_data: *const ::core::ffi::c_void,
    src_data_size: UINT,
    src_box: *const D3DBOX,
    mut filter: DWORD,
    color_key: D3DCOLOR,
    src_info: *mut D3DXIMAGE_INFO,
) -> HRESULT {
    TRACE!("dst_volume %p, dst_palette %p, dst_box %p, src_data %p, src_data_size %u, src_box %p, filter %#lx, color_key 0x%08lx, src_info %p.\n",
            dst_volume, dst_palette, dst_box, src_data, src_data_size, src_box,
            filter, color_key, src_info);
    let mut hr: HRESULT = 0;
    let mut box_: D3DBOX = core::mem::zeroed();
    let mut image: d3dx_image = core::mem::zeroed();
    let mut pixels: d3dx_pixels = core::mem::zeroed();
    let mut image_info: D3DXIMAGE_INFO = core::mem::zeroed();

    if dst_volume.is_null() || src_data.is_null() || src_data_size == 0 {
        return D3DERR_INVALIDCALL;
    }

    hr = d3dx9_handle_load_filter(&mut filter);
    if hr < 0 {
        return hr;
    }

    hr = d3dx_image_init(
        src_data,
        src_data_size as uint32_t,
        &mut image,
        0,
        0,
    );
    if hr < 0 {
        return D3DXERR_INVALIDDATA;
    }

    'exit: {
        if d3dximage_info_from_d3dx_image(&mut image_info, &mut image) == 0 {
            hr = D3DXERR_INVALIDDATA;
            break 'exit;
        }

        if !src_box.is_null() {
            if (*src_box).Right > image_info.Width
                || (*src_box).Bottom > image_info.Height
                || (*src_box).Back > image_info.Depth
            {
                hr = D3DERR_INVALIDCALL;
                break 'exit;
            }
            if (*src_box).Left >= (*src_box).Right
                || (*src_box).Top >= (*src_box).Bottom
                || (*src_box).Front >= (*src_box).Back
            {
                hr = E_FAIL;
                break 'exit;
            }

            box_ = *src_box;
        } else {
            set_d3dbox(
                &mut box_,
                0,
                0,
                image_info.Width as uint32_t,
                image_info.Height as uint32_t,
                0,
                image_info.Depth as uint32_t,
            );
        }

        hr = d3dx_image_get_pixels(&mut image, 0, 0, &mut pixels);
        if hr < 0 {
            break 'exit;
        }

        hr = d3dx_load_volume_from_memory(
            dst_volume,
            dst_palette,
            dst_box,
            pixels.data,
            image.format,
            pixels.row_pitch,
            pixels.slice_pitch,
            pixels.palette,
            &mut box_,
            filter,
            color_key,
        );
        if hr >= 0 && !src_info.is_null() {
            *src_info = image_info;
        }
    }

    d3dx_image_cleanup(&mut image);
    return if hr < 0 {
        hr
    } else {
        D3D_OK
    };
}

#[no_mangle]
pub unsafe extern "system" fn D3DXLoadVolumeFromVolume(
    dst_volume: *mut IDirect3DVolume9,
    dst_palette: *const PALETTEENTRY,
    dst_box: *const D3DBOX,
    src_volume: *mut IDirect3DVolume9,
    src_palette: *const PALETTEENTRY,
    src_box: *const D3DBOX,
    mut filter: DWORD,
    color_key: D3DCOLOR,
) -> HRESULT {
    TRACE!("dst_volume %p, dst_palette %p, dst_box %p, src_volume %p, src_palette %p, src_box %p, filter %#lx, color_key 0x%08lx.\n",
            dst_volume, dst_palette, dst_box, src_volume, src_palette, src_box, filter, color_key);
    let mut hr: HRESULT;
    let mut box_: D3DBOX = core::mem::zeroed();
    let mut desc: D3DVOLUME_DESC = core::mem::zeroed();
    let mut locked_box: D3DLOCKED_BOX = core::mem::zeroed();

    if dst_volume.is_null() || src_volume.is_null() {
        return D3DERR_INVALIDCALL;
    }

    hr = d3dx9_handle_load_filter(core::ptr::addr_of_mut!(filter));
    if hr < 0 {
        return hr;
    }

    IDirect3DVolume9_GetDesc(src_volume, core::ptr::addr_of_mut!(desc));

    if src_box.is_null() {
        box_.Top = 0;
        box_.Left = box_.Top;
        box_.Right = desc.Width;
        box_.Bottom = desc.Height;
        box_.Front = 0;
        box_.Back = desc.Depth;
    } else {
        box_ = *src_box;
    }

    hr = IDirect3DVolume9_LockBox(
        src_volume,
        core::ptr::addr_of_mut!(locked_box),
        core::ptr::null(),
        D3DLOCK_READONLY,
    );
    if hr < 0 {
        return hr;
    }

    hr = D3DXLoadVolumeFromMemory(
        dst_volume,
        dst_palette,
        dst_box,
        locked_box.pBits,
        desc.Format,
        locked_box.RowPitch as UINT,
        locked_box.SlicePitch as UINT,
        src_palette,
        core::ptr::addr_of_mut!(box_),
        filter,
        color_key,
    );

    IDirect3DVolume9_UnlockBox(src_volume);
    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXSaveVolumeToFileInMemory(
    dst_buffer: *mut *mut ID3DXBuffer,
    file_format: D3DXIMAGE_FILEFORMAT,
    src_volume: *mut IDirect3DVolume9,
    src_palette: *const PALETTEENTRY,
    src_box: *const D3DBOX,
) -> HRESULT {
    let mut src_box = src_box;
    let mut src_fmt_desc: *const pixel_format_desc = core::ptr::null();
    let mut src_pixels: d3dx_pixels = core::mem::zeroed();
    let mut locked_box: D3DLOCKED_BOX = core::mem::zeroed();
    let mut buffer: *mut ID3DXBuffer = core::ptr::null_mut();
    let mut desc: D3DVOLUME_DESC = core::mem::zeroed();
    let mut src_box_tmp: D3DBOX = core::mem::zeroed();
    let mut hr: HRESULT;

    if dst_buffer.is_null() || src_volume.is_null() || (file_format as u32) > D3DXIFF_PFM {
        return D3DERR_INVALIDCALL;
    }

    *dst_buffer = core::ptr::null_mut();
    match file_format as u32 {
        D3DXIFF_HDR | D3DXIFF_PFM | D3DXIFF_PPM => {
            FIXME!(
                b"File format %s is not supported yet.\n\0".as_ptr() as *const ::core::ffi::c_char,
                debug_d3dx_image_file_format(d3dx_image_file_format_from_d3dximage_fileformat(file_format)),
            );
            return E_NOTIMPL;
        }
        _ => {}
    }

    IDirect3DVolume9_GetDesc(src_volume, &raw mut desc);
    src_fmt_desc = get_format_info(desc.Format);
    if is_unknown_format(src_fmt_desc) != 0 {
        return E_NOTIMPL;
    }

    if src_palette.is_null() && is_index_format(src_fmt_desc) != 0 {
        FIXME!(b"Default palette unimplemented.\n\0".as_ptr() as *const ::core::ffi::c_char);
        return E_NOTIMPL;
    }

    if src_box.is_null() {
        set_d3dbox(
            &raw mut src_box_tmp,
            0,
            0,
            desc.Width,
            desc.Height,
            0,
            desc.Depth,
        );
        src_box = &raw const src_box_tmp;
    } else if (*src_box).Left >= (*src_box).Right
        || (*src_box).Right > desc.Width
        || (*src_box).Top >= (*src_box).Bottom
        || (*src_box).Bottom > desc.Height
        || (*src_box).Front >= (*src_box).Back
        || (*src_box).Back > desc.Depth
    {
        WARN!(b"Invalid src_box specified.\n\0".as_ptr() as *const ::core::ffi::c_char);
        return D3DERR_INVALIDCALL;
    }

    hr = IDirect3DVolume9_LockBox(src_volume, &raw mut locked_box, core::ptr::null(), D3DLOCK_READONLY);
    if hr < 0 {
        return hr;
    }

    hr = d3dx_pixels_init(
        locked_box.pBits,
        locked_box.RowPitch as u32,
        locked_box.SlicePitch as u32,
        src_palette,
        (*src_fmt_desc).format,
        (*src_box).Left as u32,
        (*src_box).Top as u32,
        (*src_box).Right as u32,
        (*src_box).Bottom as u32,
        (*src_box).Front as u32,
        (*src_box).Back as u32,
        &raw mut src_pixels,
    );
    if hr < 0 {
        IDirect3DVolume9_UnlockBox(src_volume);
        return hr;
    }

    hr = d3dx9_save_pixels_to_memory(&raw mut src_pixels, src_fmt_desc, file_format, &raw mut buffer);
    IDirect3DVolume9_UnlockBox(src_volume);
    if hr >= 0 {
        *dst_buffer = buffer;
    }

    hr
}
#[no_mangle]
pub unsafe extern "system" fn D3DXSaveVolumeToFileA(
    dst_filename: *const core::ffi::c_char,
    file_format: D3DXIMAGE_FILEFORMAT,
    src_volume: *mut IDirect3DVolume9,
    src_palette: *const PALETTEENTRY,
    src_box: *const D3DBOX,
) -> HRESULT {
    TRACE!("dst_filename %s, file_format %#x, src_volume %p, src_palette %p, src_box %p.\n",
            wine_dbgstr_a(dst_filename), file_format, src_volume, src_palette, src_box);
    let mut buffer: *mut ID3DXBuffer = core::ptr::null_mut();
    let mut filename: *mut WCHAR = core::ptr::null_mut();
    let mut hr: HRESULT;
    let mut len: core::ffi::c_int;

    if dst_filename.is_null() {
        return D3DERR_INVALIDCALL;
    }

    len = MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        dst_filename as LPCSTR,
        -1,
        core::ptr::null_mut(),
        0,
    );
    filename = malloc((len as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t))
        as *mut WCHAR;
    if filename.is_null() {
        return E_OUTOFMEMORY;
    }
    MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        dst_filename as LPCSTR,
        -1,
        filename as LPWSTR,
        len,
    );

    hr = D3DXSaveVolumeToFileInMemory(
        &raw mut buffer,
        file_format,
        src_volume,
        src_palette,
        src_box,
    );
    if hr >= 0 {
        hr = write_buffer_to_file(filename, buffer);
        ID3DXBuffer_Release(buffer);
    }

    free(filename as *mut core::ffi::c_void);
    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXSaveVolumeToFileW(
    dst_filename: *const WCHAR,
    file_format: D3DXIMAGE_FILEFORMAT,
    src_volume: *mut IDirect3DVolume9,
    src_palette: *const PALETTEENTRY,
    src_box: *const D3DBOX,
) -> HRESULT {
    TRACE!("dst_filename %s, file_format %#x, src_volume %p, src_palette %p, src_box %p.\n",
            wine_dbgstr_w(dst_filename), file_format, src_volume, src_palette, src_box);
    let mut buffer: *mut ID3DXBuffer = core::ptr::null_mut();
    let mut hr: HRESULT;

    if dst_filename.is_null() {
        return D3DERR_INVALIDCALL;
    }

    hr = D3DXSaveVolumeToFileInMemory(
        core::ptr::addr_of_mut!(buffer),
        file_format,
        src_volume,
        src_palette,
        src_box,
    );
    if hr >= 0 {
        hr = write_buffer_to_file(dst_filename, buffer);
        ID3DXBuffer_Release(buffer);
    }

    return hr;
}


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * Copyright 2010 Christian Costa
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
//
// #include "d3dx9_private.h"
//
// WINE_DEFAULT_DEBUG_CHANNEL(d3dx);
//
// HRESULT WINAPI D3DXLoadVolumeFromFileA(IDirect3DVolume9 *dst_volume, const PALETTEENTRY *dst_palette,
//         const D3DBOX *dst_box, const char *filename, const D3DBOX *src_box, DWORD filter,
//         D3DCOLOR color_key, D3DXIMAGE_INFO *info)
// {
//     HRESULT hr;
//     int length;
//     WCHAR *filenameW;
//
//     TRACE("dst_volume %p, dst_palette %p, dst_box %p, filename %s, src_box %p, filter %#lx, "
//             "color_key 0x%08lx, info %p.\n",
//             dst_volume, dst_palette, dst_box, debugstr_a(filename), src_box, filter, color_key, info);
//
//     if (!dst_volume || !filename) return D3DERR_INVALIDCALL;
//
//     length = MultiByteToWideChar(CP_ACP, 0, filename, -1, NULL, 0);
//     filenameW = malloc(length * sizeof(*filenameW));
//     if (!filenameW) return E_OUTOFMEMORY;
//     MultiByteToWideChar(CP_ACP, 0, filename, -1, filenameW, length);
//
//     hr = D3DXLoadVolumeFromFileW(dst_volume, dst_palette, dst_box, filenameW,
//             src_box, filter, color_key, info);
//     free(filenameW);
//
//     return hr;
// }
//
// HRESULT WINAPI D3DXLoadVolumeFromFileW(IDirect3DVolume9 *dst_volume, const PALETTEENTRY *dst_palette,
//         const D3DBOX *dst_box, const WCHAR *filename, const D3DBOX *src_box, DWORD filter,
//         D3DCOLOR color_key, D3DXIMAGE_INFO *info)
// {
//     DWORD data_size;
//     HRESULT hr;
//     void *data;
//
//     TRACE("dst_volume %p, dst_palette %p, dst_box %p, filename %s, src_box %p, filter %#lx, "
//             "color_key 0x%08lx, info %p.\n",
//             dst_volume, dst_palette, dst_box, debugstr_w(filename), src_box, filter, color_key, info);
//
//     if (!dst_volume || !filename) return D3DERR_INVALIDCALL;
//
//     if (FAILED(map_view_of_file(filename, &data, &data_size)))
//         return D3DXERR_INVALIDDATA;
//
//     hr = D3DXLoadVolumeFromFileInMemory(dst_volume, dst_palette, dst_box,
//             data, data_size, src_box, filter, color_key, info);
//     UnmapViewOfFile(data);
//
//     return hr;
// }
//
// static void set_d3dbox(D3DBOX *box, uint32_t left, uint32_t top, uint32_t right, uint32_t bottom, uint32_t front,
//         uint32_t back)
// {
//     box->Left = left;
//     box->Top = top;
//     box->Right = right;
//     box->Bottom = bottom;
//     box->Front = front;
//     box->Back = back;
// }
//
// static HRESULT d3dx_load_volume_from_memory(IDirect3DVolume9 *dst_volume,
//         const PALETTEENTRY *dst_palette, const D3DBOX *dst_box, const void *src_memory,
//         enum d3dx_pixel_format_id src_format, uint32_t src_row_pitch, uint32_t src_slice_pitch,
//         const PALETTEENTRY *src_palette, const D3DBOX *src_box, DWORD filter, D3DCOLOR color_key)
// {
//     const struct pixel_format_desc *src_format_desc, *dst_format_desc;
//     struct d3dx_pixels src_pixels, dst_pixels;
//     RECT dst_rect_aligned, dst_rect_unaligned;
//     D3DBOX dst_box_aligned, dst_box_tmp;
//     D3DLOCKED_BOX locked_box;
//     D3DVOLUME_DESC desc;
//     HRESULT hr;
//
//     IDirect3DVolume9_GetDesc(dst_volume, &desc);
//     dst_format_desc = get_format_info(desc.Format);
//     if (is_unknown_format(dst_format_desc))
//         return E_NOTIMPL;
//
//     if (!dst_box)
//     {
//         set_d3dbox(&dst_box_tmp, 0, 0, desc.Width, desc.Height, 0, desc.Depth);
//         dst_box = &dst_box_tmp;
//     }
//     else
//     {
//         if (dst_box->Left >= dst_box->Right || dst_box->Right > desc.Width)
//             return D3DERR_INVALIDCALL;
//         if (dst_box->Top >= dst_box->Bottom || dst_box->Bottom > desc.Height)
//             return D3DERR_INVALIDCALL;
//         if (dst_box->Front >= dst_box->Back || dst_box->Back > desc.Depth)
//             return D3DERR_INVALIDCALL;
//     }
//
//     src_format_desc = get_d3dx_pixel_format_info(src_format);
//     hr = d3dx_pixels_init(src_memory, src_row_pitch, src_slice_pitch,
//         src_palette, src_format_desc->format, src_box->Left, src_box->Top, src_box->Right, src_box->Bottom,
//         src_box->Front, src_box->Back, &src_pixels);
//     if (FAILED(hr))
//         return hr;
//
//     get_aligned_rect(dst_box->Left, dst_box->Top, dst_box->Right, dst_box->Bottom, desc.Width, desc.Height,
//         dst_format_desc, &dst_rect_aligned);
//     set_d3dbox(&dst_box_aligned, dst_rect_aligned.left, dst_rect_aligned.top, dst_rect_aligned.right,
//             dst_rect_aligned.bottom, dst_box->Front, dst_box->Back);
//
//     hr = IDirect3DVolume9_LockBox(dst_volume, &locked_box, &dst_box_aligned, 0);
//     if (FAILED(hr))
//         return hr;
//
//     SetRect(&dst_rect_unaligned, dst_box->Left, dst_box->Top, dst_box->Right, dst_box->Bottom);
//     OffsetRect(&dst_rect_unaligned, -dst_rect_aligned.left, -dst_rect_aligned.top);
//     set_d3dx_pixels(&dst_pixels, locked_box.pBits, locked_box.RowPitch, locked_box.SlicePitch, dst_palette,
//             (dst_box_aligned.Right - dst_box_aligned.Left), (dst_box_aligned.Bottom - dst_box_aligned.Top),
//             (dst_box_aligned.Back - dst_box_aligned.Front), &dst_rect_unaligned);
//
//     hr = d3dx_load_pixels_from_pixels(&dst_pixels, dst_format_desc, &src_pixels, src_format_desc, filter,
//             color_key);
//     IDirect3DVolume9_UnlockBox(dst_volume);
//     return hr;
// }
//
// HRESULT WINAPI D3DXLoadVolumeFromMemory(IDirect3DVolume9 *dst_volume,
//         const PALETTEENTRY *dst_palette, const D3DBOX *dst_box, const void *src_memory,
//         D3DFORMAT src_format, UINT src_row_pitch, UINT src_slice_pitch,
//         const PALETTEENTRY *src_palette, const D3DBOX *src_box, DWORD filter, D3DCOLOR color_key)
// {
//     const struct pixel_format_desc *src_format_desc;
//     HRESULT hr;
//
//     TRACE("dst_volume %p, dst_palette %p, dst_box %p, src_memory %p, src_format %#x, "
//             "src_row_pitch %u, src_slice_pitch %u, src_palette %p, src_box %p, filter %#lx, color_key 0x%08lx.\n",
//             dst_volume, dst_palette, dst_box, src_memory, src_format, src_row_pitch, src_slice_pitch,
//             src_palette, src_box, filter, color_key);
//
//     if (!dst_volume || !src_memory || !src_box)
//         return D3DERR_INVALIDCALL;
//
//     if (src_format == D3DFMT_UNKNOWN
//             || src_box->Left >= src_box->Right
//             || src_box->Top >= src_box->Bottom
//             || src_box->Front >= src_box->Back)
//         return E_FAIL;
//
//     if (FAILED(hr = d3dx9_handle_load_filter(&filter)))
//         return hr;
//
//     src_format_desc = get_format_info(src_format);
//     if (is_unknown_format(src_format_desc))
//         return E_NOTIMPL;
//
//     return d3dx_load_volume_from_memory(dst_volume, dst_palette, dst_box, src_memory, src_format_desc->format,
//             src_row_pitch, src_slice_pitch, src_palette, src_box, filter, color_key);
// }
//
// HRESULT WINAPI D3DXLoadVolumeFromFileInMemory(IDirect3DVolume9 *dst_volume, const PALETTEENTRY *dst_palette,
//         const D3DBOX *dst_box, const void *src_data, UINT src_data_size, const D3DBOX *src_box,
//         DWORD filter, D3DCOLOR color_key, D3DXIMAGE_INFO *src_info)
// {
//     HRESULT hr;
//     D3DBOX box;
//     struct d3dx_image image;
//     struct d3dx_pixels pixels;
//     D3DXIMAGE_INFO image_info;
//
//     TRACE("dst_volume %p, dst_palette %p, dst_box %p, src_data %p, src_data_size %u, src_box %p, "
//             "filter %#lx, color_key 0x%08lx, src_info %p.\n",
//             dst_volume, dst_palette, dst_box, src_data, src_data_size, src_box,
//             filter, color_key, src_info);
//
//     if (!dst_volume || !src_data || !src_data_size)
//         return D3DERR_INVALIDCALL;
//
//     if (FAILED(hr = d3dx9_handle_load_filter(&filter)))
//         return hr;
//
//     hr = d3dx_image_init(src_data, src_data_size, &image, 0, 0);
//     if (FAILED(hr))
//         return D3DXERR_INVALIDDATA;
//
//     if (!d3dximage_info_from_d3dx_image(&image_info, &image))
//     {
//         hr = D3DXERR_INVALIDDATA;
//         goto exit;
//     }
//
//     if (src_box)
//     {
//         if (src_box->Right > image_info.Width
//                 || src_box->Bottom > image_info.Height
//                 || src_box->Back > image_info.Depth)
//         {
//             hr = D3DERR_INVALIDCALL;
//             goto exit;
//         }
//         if (src_box->Left >= src_box->Right || src_box->Top >= src_box->Bottom
//                 || src_box->Front >= src_box->Back)
//         {
//             hr = E_FAIL;
//             goto exit;
//         }
//
//         box = *src_box;
//     }
//     else
//     {
//         set_d3dbox(&box, 0, 0, image_info.Width, image_info.Height, 0, image_info.Depth);
//     }
//
//     hr = d3dx_image_get_pixels(&image, 0, 0, &pixels);
//     if (FAILED(hr))
//         goto exit;
//
//     hr = d3dx_load_volume_from_memory(dst_volume, dst_palette, dst_box, pixels.data, image.format,
//             pixels.row_pitch, pixels.slice_pitch, pixels.palette, &box, filter, color_key);
//     if (SUCCEEDED(hr) && src_info)
//         *src_info = image_info;
//
// exit:
//     d3dx_image_cleanup(&image);
//     return FAILED(hr) ? hr : D3D_OK;
// }
//
// HRESULT WINAPI D3DXLoadVolumeFromVolume(IDirect3DVolume9 *dst_volume, const PALETTEENTRY *dst_palette,
//         const D3DBOX *dst_box, IDirect3DVolume9 *src_volume, const PALETTEENTRY *src_palette,
//         const D3DBOX *src_box, DWORD filter, D3DCOLOR color_key)
// {
//     HRESULT hr;
//     D3DBOX box;
//     D3DVOLUME_DESC desc;
//     D3DLOCKED_BOX locked_box;
//
//     TRACE("dst_volume %p, dst_palette %p, dst_box %p, src_volume %p, src_palette %p, src_box %p, "
//             "filter %#lx, color_key 0x%08lx.\n",
//             dst_volume, dst_palette, dst_box, src_volume, src_palette, src_box, filter, color_key);
//
//     if (!dst_volume || !src_volume) return D3DERR_INVALIDCALL;
//
//     if (FAILED(hr = d3dx9_handle_load_filter(&filter)))
//         return hr;
//
//     IDirect3DVolume9_GetDesc(src_volume, &desc);
//
//     if (!src_box)
//     {
//         box.Left = box.Top = 0;
//         box.Right = desc.Width;
//         box.Bottom = desc.Height;
//         box.Front = 0;
//         box.Back = desc.Depth;
//     }
//     else box = *src_box;
//
//     hr = IDirect3DVolume9_LockBox(src_volume, &locked_box, NULL, D3DLOCK_READONLY);
//     if (FAILED(hr)) return hr;
//
//     hr = D3DXLoadVolumeFromMemory(dst_volume, dst_palette, dst_box,
//             locked_box.pBits, desc.Format, locked_box.RowPitch, locked_box.SlicePitch,
//             src_palette, &box, filter, color_key);
//
//     IDirect3DVolume9_UnlockBox(src_volume);
//     return hr;
// }
//
// HRESULT WINAPI D3DXSaveVolumeToFileInMemory(ID3DXBuffer **dst_buffer, D3DXIMAGE_FILEFORMAT file_format,
//         IDirect3DVolume9 *src_volume, const PALETTEENTRY *src_palette, const D3DBOX *src_box)
// {
//     const struct pixel_format_desc *src_fmt_desc;
//     struct d3dx_pixels src_pixels;
//     D3DLOCKED_BOX locked_box;
//     ID3DXBuffer *buffer;
//     D3DVOLUME_DESC desc;
//     D3DBOX src_box_tmp;
//     HRESULT hr;
//
//     TRACE("dst_buffer %p, file_format %#x, src_volume %p, src_palette %p, src_box %p.\n",
//         dst_buffer, file_format, src_volume, src_palette, src_box);
//
//     if (!dst_buffer || !src_volume || file_format > D3DXIFF_PFM)
//         return D3DERR_INVALIDCALL;
//
//     *dst_buffer = NULL;
//     switch (file_format)
//     {
//         case D3DXIFF_HDR:
//         case D3DXIFF_PFM:
//         case D3DXIFF_PPM:
//             FIXME("File format %s is not supported yet.\n",
//                     debug_d3dx_image_file_format(d3dx_image_file_format_from_d3dximage_fileformat(file_format)));
//             return E_NOTIMPL;
//
//         default:
//             break;
//     }
//
//     IDirect3DVolume9_GetDesc(src_volume, &desc);
//     src_fmt_desc = get_format_info(desc.Format);
//     if (is_unknown_format(src_fmt_desc))
//         return E_NOTIMPL;
//
//     if (!src_palette && is_index_format(src_fmt_desc))
//     {
//         FIXME("Default palette unimplemented.\n");
//         return E_NOTIMPL;
//     }
//
//     if (!src_box)
//     {
//         set_d3dbox(&src_box_tmp, 0, 0, desc.Width, desc.Height, 0, desc.Depth);
//         src_box = &src_box_tmp;
//     }
//     else
//     {
//         if (src_box->Left >= src_box->Right || src_box->Right > desc.Width
//                 || src_box->Top >= src_box->Bottom || src_box->Bottom > desc.Height
//                 || src_box->Front >= src_box->Back || src_box->Back > desc.Depth)
//         {
//             WARN("Invalid src_box specified.\n");
//             return D3DERR_INVALIDCALL;
//         }
//     }
//
//     hr = IDirect3DVolume9_LockBox(src_volume, &locked_box, NULL, D3DLOCK_READONLY);
//     if (FAILED(hr))
//         return hr;
//
//     hr = d3dx_pixels_init(locked_box.pBits, locked_box.RowPitch, locked_box.SlicePitch, src_palette,
//             src_fmt_desc->format, src_box->Left, src_box->Top, src_box->Right, src_box->Bottom, src_box->Front,
//             src_box->Back, &src_pixels);
//     if (FAILED(hr))
//     {
//         IDirect3DVolume9_UnlockBox(src_volume);
//         return hr;
//     }
//
//     hr = d3dx9_save_pixels_to_memory(&src_pixels, src_fmt_desc, file_format, &buffer);
//     IDirect3DVolume9_UnlockBox(src_volume);
//     if (SUCCEEDED(hr))
//         *dst_buffer = buffer;
//
//     return hr;
// }
//
// HRESULT WINAPI D3DXSaveVolumeToFileA(const char *dst_filename, D3DXIMAGE_FILEFORMAT file_format,
//         IDirect3DVolume9 *src_volume, const PALETTEENTRY *src_palette, const D3DBOX *src_box)
// {
//     ID3DXBuffer *buffer;
//     WCHAR *filename;
//     HRESULT hr;
//     int len;
//
//     TRACE("dst_filename %s, file_format %#x, src_volume %p, src_palette %p, src_box %p.\n",
//             wine_dbgstr_a(dst_filename), file_format, src_volume, src_palette, src_box);
//
//     if (!dst_filename)
//         return D3DERR_INVALIDCALL;
//
//     len = MultiByteToWideChar(CP_ACP, 0, dst_filename, -1, NULL, 0);
//     filename = malloc(len * sizeof(WCHAR));
//     if (!filename)
//         return E_OUTOFMEMORY;
//     MultiByteToWideChar(CP_ACP, 0, dst_filename, -1, filename, len);
//
//     hr = D3DXSaveVolumeToFileInMemory(&buffer, file_format, src_volume, src_palette, src_box);
//     if (SUCCEEDED(hr))
//     {
//         hr = write_buffer_to_file(filename, buffer);
//         ID3DXBuffer_Release(buffer);
//     }
//
//     free(filename);
//     return hr;
// }
//
// HRESULT WINAPI D3DXSaveVolumeToFileW(const WCHAR *dst_filename, D3DXIMAGE_FILEFORMAT file_format,
//         IDirect3DVolume9 *src_volume, const PALETTEENTRY *src_palette, const D3DBOX *src_box)
// {
//     ID3DXBuffer *buffer;
//     HRESULT hr;
//
//     TRACE("dst_filename %s, file_format %#x, src_volume %p, src_palette %p, src_box %p.\n",
//             wine_dbgstr_w(dst_filename), file_format, src_volume, src_palette, src_box);
//
//     if (!dst_filename)
//         return D3DERR_INVALIDCALL;
//
//     hr = D3DXSaveVolumeToFileInMemory(&buffer, file_format, src_volume, src_palette, src_box);
//     if (SUCCEEDED(hr))
//     {
//         hr = write_buffer_to_file(dst_filename, buffer);
//         ID3DXBuffer_Release(buffer);
//     }
//
//     return hr;
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
