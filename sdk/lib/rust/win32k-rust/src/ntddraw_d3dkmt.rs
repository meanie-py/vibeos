use win32k_sys::win32k::*;
use ntkrnl_sys::constants::STATUS_INVALID_PARAMETER;
use ntkrnl_sys::base::STATUS_SUCCESS;
use crate::gdiobj::GDI_HANDLE_GET_TYPE;

#[cfg(target_arch = "x86")]
extern "fastcall" { fn BitmapFormat(cBits: u32, iCompression: u32) -> u32; }
#[cfg(not(target_arch = "x86"))]
extern "C" { fn BitmapFormat(cBits: u32, iCompression: u32) -> u32; }


#[inline(always)]
unsafe fn PALETTE_ShareUnlockPalette(p: PPALETTE) { GDIOBJ_vDereferenceObject(core::ptr::addr_of_mut!((*p).BaseObject)); }

#[inline(always)]
unsafe fn SURFACE_UnlockSurface(p: PSURFACE) { GDIOBJ_vUnlockObject(p as POBJ); }
#[no_mangle]
pub unsafe extern "system" fn NtGdiDdDDICreateDCFromMemory(desc: *mut D3DKMT_CREATEDCFROMMEMORY) -> u32 {
    struct d3dddi_format_info {
        format: D3DDDIFORMAT,
        bit_count: u32,
        compression: u32,
        palette_size: u32,
        mask_r: u32,
        mask_g: u32,
        mask_b: u32,
    }

    let format_info: [d3dddi_format_info; 9] = [
        d3dddi_format_info { format: D3DDDIFMT_R8G8B8, bit_count: 24, compression: BI_RGB, palette_size: 0, mask_r: 0x00000000, mask_g: 0x00000000, mask_b: 0x00000000 },
        d3dddi_format_info { format: D3DDDIFMT_A8R8G8B8, bit_count: 32, compression: BI_RGB, palette_size: 0, mask_r: 0x00000000, mask_g: 0x00000000, mask_b: 0x00000000 },
        d3dddi_format_info { format: D3DDDIFMT_X8R8G8B8, bit_count: 32, compression: BI_RGB, palette_size: 0, mask_r: 0x00000000, mask_g: 0x00000000, mask_b: 0x00000000 },
        d3dddi_format_info { format: D3DDDIFMT_R5G6B5, bit_count: 16, compression: BI_BITFIELDS, palette_size: 0, mask_r: 0x0000f800, mask_g: 0x000007e0, mask_b: 0x0000001f },
        d3dddi_format_info { format: D3DDDIFMT_X1R5G5B5, bit_count: 16, compression: BI_BITFIELDS, palette_size: 0, mask_r: 0x00007c00, mask_g: 0x000003e0, mask_b: 0x0000001f },
        d3dddi_format_info { format: D3DDDIFMT_A1R5G5B5, bit_count: 16, compression: BI_BITFIELDS, palette_size: 0, mask_r: 0x00007c00, mask_g: 0x000003e0, mask_b: 0x0000001f },
        d3dddi_format_info { format: D3DDDIFMT_A4R4G4B4, bit_count: 16, compression: BI_BITFIELDS, palette_size: 0, mask_r: 0x00000f00, mask_g: 0x000000f0, mask_b: 0x0000000f },
        d3dddi_format_info { format: D3DDDIFMT_X4R4G4B4, bit_count: 16, compression: BI_BITFIELDS, palette_size: 0, mask_r: 0x00000f00, mask_g: 0x000000f0, mask_b: 0x0000000f },
        d3dddi_format_info { format: D3DDDIFMT_P8, bit_count: 8, compression: BI_RGB, palette_size: 256, mask_r: 0x00000000, mask_g: 0x00000000, mask_b: 0x00000000 },
    ];

    if desc.is_null() {
        return STATUS_INVALID_PARAMETER as u32;
    }

    // The C dereferences `desc` field by field with no probe and no SEH (a C
    // bug: any process can hand it a kernel or unmapped address). Capture the
    // descriptor ONCE -- Width/Height/Pitch are validated and then used to size
    // the surface, so they must not be re-fetched -- and write the two output
    // handles back fault-tolerantly at the end.
    let d: D3DKMT_CREATEDCFROMMEMORY = match crate::safe_user_io::capture_user(desc as *const D3DKMT_CREATEDCFROMMEMORY) {
        Ok(v) => v,
        Err(st) => return st as u32,
    };

    if d.pMemory.is_null() {
        return STATUS_INVALID_PARAMETER as u32;
    }

    let mut format: *const d3dddi_format_info = core::ptr::null();

    let mut i: u32 = 0;
    while (i as usize) < format_info.len() {
        if format_info[i as usize].format == d.Format {
            format = &format_info[i as usize];
            break;
        }
        i += 1;
    }

    if format.is_null() {
        return STATUS_INVALID_PARAMETER as u32;
    }

    // In 64 bits: the C's product wraps, so a huge Width passed with a tiny Pitch and each row ran
    // far beyond the memory checked below. The surface keeps its sizes signed; the Pitch limit
    // bounds Width too, as every format has at least a byte per pixel.
    let min_pitch = ((d.Width as u64 * (*format).bit_count as u64 + 31) >> 3) & !3;
    if d.Pitch == 0
        || d.Pitch > i32::MAX as u32
        || (d.Pitch as u64) < min_pitch
        || d.Height == 0
        || d.Height > UINT_MAX / d.Pitch
    {
        return STATUS_INVALID_PARAMETER as u32;
    }

    // GDI will draw straight into the caller's memory, so all of it has to be the caller's. The C
    // checks nothing.
    if crate::safe_user_io::probe_for_write(d.pMemory as *mut _, d.Pitch as usize * d.Height as usize, 1).is_err() {
        return STATUS_INVALID_PARAMETER as u32;
    }

    // The C ignores the caller's color table; without one the palette is black.
    let mut colors: [PALETTEENTRY; 256] = core::mem::zeroed();
    if (*format).palette_size != 0 && !d.pColorTable.is_null() {
        if let Err(st) = crate::safe_user_io::copy_from_user(
            colors.as_mut_ptr() as *mut _,
            d.pColorTable as *const _,
            core::mem::size_of_val(&colors), // P8, the only format with a palette, has all 256
            1,
        ) {
            return st as u32;
        }
    }

    let hDC: HDC;
    if d.hDeviceDc.is_null() {
        return STATUS_INVALID_PARAMETER as u32;
    }
    hDC = NtGdiCreateCompatibleDC(d.hDeviceDc);
    if hDC.is_null() {
        return STATUS_INVALID_PARAMETER as u32;
    }

    let psurf: PSURFACE = SURFACE_AllocSurface(
        STYPE_BITMAP as u16,
        d.Width,
        d.Height,
        BitmapFormat((*format).bit_count, (*format).compression),
        (BMF_TOPDOWN | BMF_NOZEROINIT | BMF_DONTCACHE) as u32,
        d.Pitch,
        0,
        d.pMemory,
    );
    // Divergence: the C dereferences psurf unchecked. Fail like Wine's original.
    if psurf.is_null() {
        NtGdiDeleteObjectApp(hDC as _);
        return 0xC0000017_u32; // STATUS_NO_MEMORY
    }

    // SURFACE_AllocSurface rounds the row length to the pixel and to 4 bytes; the caller's rows are
    // exactly Pitch apart.
    (*psurf).SurfObj.lDelta = d.Pitch as i32;
    (*psurf).SurfObj.cjBits = d.Pitch * d.Height;

    // A DIB section over the caller's memory: no section, and nothing to free. The C makes it a
    // device-dependent bitmap, which only a DC of the same depth accepts, so for 16 and 24 bits
    // the bitmap was never selected and drawing went nowhere.
    (*psurf).flags |= API_BITMAP as u32;
    (*psurf).hSecure = 1 as HANDLE;
    (*psurf).biClrImportant = (*format).palette_size;

    let hBitmap: HANDLE = (*psurf).SurfObj.hsurf as HANDLE;

    // The default palette is right for 24 and 32 bits. For 16 bits it is always 565, so the other
    // layouts need their own masks, which the C leaves out.
    let palette_kind = if (*format).palette_size != 0 {
        Some(PAL_INDEXED)
    } else if (*format).compression == BI_BITFIELDS {
        Some(PAL_BITFIELDS)
    } else {
        None
    };
    let mut have_palette = true;
    if let Some(kind) = palette_kind {
        let palette: PPALETTE = PALETTE_AllocPalette(
            kind as u32,
            (*format).palette_size,
            colors.as_ptr(),
            (*format).mask_r,
            (*format).mask_g,
            (*format).mask_b,
        );
        have_palette = !palette.is_null();
        if have_palette {
            SURFACE_vSetPalette(psurf, palette);
            PALETTE_ShareUnlockPalette(palette);
        }
    }

    SURFACE_UnlockSurface(psurf);

    // The C ignores both failures, and hands out a DC that draws nowhere or in wrong colors.
    if !have_palette || NtGdiSelectBitmap(hDC, hBitmap as HBITMAP).is_null() {
        NtGdiDeleteObjectApp(hDC as _);
        NtGdiDeleteObjectApp(hBitmap as _);
        return 0xC0000017_u32; // STATUS_NO_MEMORY
    }

    // desc->hDc = hDC; desc->hBitmap = psurf->SurfObj.hsurf;
    let published = ntkrnl_sys::probe::write_back(core::ptr::addr_of_mut!((*desc).hDc), hDC)
        .and_then(|()| ntkrnl_sys::probe::write_back(core::ptr::addr_of_mut!((*desc).hBitmap), hBitmap));
    if let Err(st) = published {
        // The caller can never learn these handles; don't leak them.
        NtGdiDeleteObjectApp(hDC as _);
        NtGdiDeleteObjectApp(hBitmap as _);
        return st as u32;
    }

    STATUS_SUCCESS as u32
}
#[no_mangle]
pub unsafe extern "system" fn NtGdiDdDDIDestroyDCFromMemory(
    desc: *const D3DKMT_DESTROYDCFROMMEMORY,
) -> DWORD {
    if desc.is_null() {
        return STATUS_INVALID_PARAMETER as u32;
    }

    // Captured once (the C reads each handle twice, unprobed and outside SEH):
    // the type check must be about the same handles that get deleted.
    let d: D3DKMT_DESTROYDCFROMMEMORY = match crate::safe_user_io::capture_user(desc) {
        Ok(v) => v,
        Err(st) => return st as u32,
    };

    if GDI_HANDLE_GET_TYPE(d.hDc as HGDIOBJ) != GDI_OBJECT_TYPE_DC as _
        || GDI_HANDLE_GET_TYPE(d.hBitmap) != GDI_OBJECT_TYPE_BITMAP as _
    {
        return STATUS_INVALID_PARAMETER as u32;
    }

    // The type is in the handle's value and outlives the object, so the C reported success for
    // a pair already destroyed. Windows refuses it (gdi32 winetest bitmap).
    if GreGetObjectOwner(d.hDc as _) != GDI_OBJ_HMGR_POWNED || GreGetObjectOwner(d.hBitmap as _) != GDI_OBJ_HMGR_POWNED {
        return STATUS_INVALID_PARAMETER as u32;
    }

    NtGdiDeleteObjectApp(d.hBitmap as _);
    NtGdiDeleteObjectApp(d.hDc as _);

    STATUS_SUCCESS as u32
}
