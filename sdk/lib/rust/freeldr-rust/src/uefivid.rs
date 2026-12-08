#[allow(unused_imports)] use crate::{ERR, TRACE, WARN};
#[allow(dead_code, non_upper_case_globals)] const DbgDefaultChannel: u32 = crate::frldr::DPRINT_UI; // uefivid.c: DBG_DEFAULT_CHANNEL(UI)
use ntkrnl_sys::base::*;
use crate::frldr::*;
use ntkrnl_sys::ddk::PCSTR;
// freeldr_ddk_imports dropped (not in ddk): Depth, Init, Red
use core::ffi::c_void;

// machine.h — enum tagVIDEODISPLAYMODE (file-local: ui_keystone.rs owns the
// crate-shared copy, but uefivid only globs crate::frldr — keep them here).
pub type VIDEODISPLAYMODE = u32;
pub const VideoTextMode: VIDEODISPLAYMODE = 0;
pub const VideoGraphicsMode: VIDEODISPLAYMODE = 1;
pub type PVIDEODISPLAYMODE = *mut VIDEODISPLAYMODE;

extern "C" {
}

extern "C" {
    fn FbConsClearScreen(Attr: u8);
    fn FbConsPutChar(Ch: i32, Attr: u8, X: u32, Y: u32);
    fn FbConsGetDisplaySize(Width: PULONG, Height: PULONG, Depth: PULONG);
    fn FbConsCopyOffScreenBufferToVRAM(Buffer: PVOID);
    // vidfb.c exports `_FbConsGetBufferSize` cdecl (no `@0`); declaring
    // it `extern "system"` made the i386 link fail with undefined
    // `_FbConsGetBufferSize@0`. The vidfb.c FbCons* family is cdecl.
    fn FbConsGetBufferSize() -> u32;
}

// vidfb.h:41 `FORCEINLINE ULONG PixelBitmasksToBpp(R,G,B,Reserved)` —
// pure (popcount of OR'd masks), no C symbol (inlined into vidfb.c).
// not(uefi): vidfb_pc_fallback.rs owns the `#[no_mangle]` symbol →
// extern-consume here. uefi: vidfb_pc_fallback is gated out and the
// FORCEINLINE has no exported symbol, so uefivid.rs (the uefi-side
// consumer) is the per-binary owner — define it. UNIQUE under uefi.
#[cfg(not(feature = "uefi"))]
extern "C" {
    fn PixelBitmasksToBpp(RedMask: ULONG, GreenMask: ULONG, BlueMask: ULONG, ReservedMask: ULONG) -> ULONG;
}
#[cfg(feature = "uefi")]
#[no_mangle]
#[inline(never)]
pub unsafe extern "C" fn PixelBitmasksToBpp(
    RedMask: ULONG,
    GreenMask: ULONG,
    BlueMask: ULONG,
    ReservedMask: ULONG,
) -> ULONG {
    (RedMask | GreenMask | BlueMask | ReservedMask).count_ones() as ULONG
}

extern "C" {
    // cross-module freeldr fns (vidfb.c; FLDRAPI empty → cdecl).
    fn VidFbInitializeVideo(
        pFbData: *mut PCM_FRAMEBUF_DEVICE_DATA,
        BaseAddress: ULONG_PTR,
        BufferSize: ULONG,
        ScreenWidth: UINT32,
        ScreenHeight: UINT32,
        PixelsPerScanLine: UINT32,
        BitsPerPixel: UINT32,
        PixelMasks: PPIXEL_BITMASK,
    ) -> BOOLEAN;
    // cross-module data from uefildr.c.
    static mut GlobalSystemTable: *mut EFI_SYSTEM_TABLE;
}

/// The GOP mode the OS runs in. The loader cannot change it after ExitBootServices and
/// sysfb.sys has no way to, so this IS the desktop resolution.
///
/// The C asked for mode 1 ("we don't need high resolutions for freeldr"), which is a
/// firmware-defined index, not a size: 640x480 on QEMU, anything or nothing elsewhere, and
/// on a real panel never its native mode. Firmware already put the panel in a mode it can
/// show (it drew the logo in it), so that one is kept. Only a mode the OS cannot draw into
/// (PixelBltOnly: no linear framebuffer) sends us looking, for the largest one it can.
unsafe fn UefiSelectGopMode(gop: *mut EFI_GRAPHICS_OUTPUT_PROTOCOL) {
    let mode = (*gop).Mode;
    if (*(*mode).Info).PixelFormat != PixelBltOnly {
        return;
    }
    // A firmware that leaves a GOP slot null keeps its current mode.
    let (Some(query), Some(set)) = ((*gop).QueryMode, (*gop).SetMode) else {
        return;
    };
    let mut best: Option<(UINT32, u64)> = None;
    for n in 0..(*mode).MaxMode {
        let mut size: UINTN = 0;
        let mut info: *mut EFI_GRAPHICS_OUTPUT_MODE_INFORMATION = core::ptr::null_mut();
        if query(gop, n, &mut size, &mut info) != EFI_SUCCESS
            || info.is_null()
            || (*info).PixelFormat == PixelBltOnly
        {
            continue;
        }
        let area = (*info).HorizontalResolution as u64 * (*info).VerticalResolution as u64;
        if best.map_or(true, |(_, a)| area > a) {
            best = Some((n, area));
        }
    }
    if let Some((n, _)) = best {
        set(gop, n);
    }
}

// ntbasedef.h RTL_BITS_OF(x) == sizeof(x) * 8.
macro_rules! RTL_BITS_OF {
    ($t:ty) => { (core::mem::size_of::<$t>() * 8) as ULONG };
}

// uefivid.c file-scope globals (external linkage — this TU is the definer).
#[no_mangle]
pub static mut EfiGraphicsOutputProtocol: EFI_GUID = EFI_GRAPHICS_OUTPUT_PROTOCOL_GUID;
#[no_mangle]
pub static mut VramAddress: ULONG_PTR = 0;
#[no_mangle]
pub static mut VramSize: ULONG = 0;
#[no_mangle]
pub static mut FrameBufferData: PCM_FRAMEBUF_DEVICE_DATA = core::ptr::null_mut();

// uefivid.c EfiPixelMasks[] — indexed by EFI_GRAPHICS_PIXEL_FORMAT.
static mut EfiPixelMasks: [EFI_PIXEL_BITMASK; 5] = [
    EFI_PIXEL_BITMASK { RedMask: 0x000000FF, GreenMask: 0x0000FF00, BlueMask: 0x00FF0000, ReservedMask: 0xFF000000 },
    EFI_PIXEL_BITMASK { RedMask: 0x00FF0000, GreenMask: 0x0000FF00, BlueMask: 0x000000FF, ReservedMask: 0xFF000000 },
    EFI_PIXEL_BITMASK { RedMask: 0, GreenMask: 0, BlueMask: 0, ReservedMask: 0 },
    EFI_PIXEL_BITMASK { RedMask: 0, GreenMask: 0, BlueMask: 0, ReservedMask: 0 },
    EFI_PIXEL_BITMASK { RedMask: 0, GreenMask: 0, BlueMask: 0, ReservedMask: 0 },
];

unsafe fn UefiInitializeGop() -> EFI_STATUS {
    let mut Status: EFI_STATUS;
    let mut gop: *mut EFI_GRAPHICS_OUTPUT_PROTOCOL = core::ptr::null_mut();

    let PixelFormat: EFI_GRAPHICS_PIXEL_FORMAT;
    let pPixelBitmask: *mut EFI_PIXEL_BITMASK;
    let BitsPerPixel: ULONG;

    Status = ((*(*GlobalSystemTable).BootServices).LocateProtocol).unwrap()(
        &raw const EfiGraphicsOutputProtocol as *const _ as *mut _,
        core::ptr::null_mut(),
        &mut gop as *mut _ as *mut *mut core::ffi::c_void,
    );
    if Status != EFI_SUCCESS {
        TRACE!("Failed to find GOP with status %d\n", (Status) as usize);
        return Status;
    }

    UefiSelectGopMode(gop);

    PixelFormat = (*(*(*gop).Mode).Info).PixelFormat;
    match PixelFormat {
        PixelRedGreenBlueReserved8BitPerColor | PixelBlueGreenRedReserved8BitPerColor => {
            pPixelBitmask = core::ptr::addr_of_mut!(EfiPixelMasks[PixelFormat as usize]);
            BitsPerPixel = RTL_BITS_OF!(EFI_GRAPHICS_OUTPUT_BLT_PIXEL);
        }

        PixelBitMask => {
            pPixelBitmask = &mut (*(*(*gop).Mode).Info).PixelInformation;
            BitsPerPixel = PixelBitmasksToBpp(
                (*pPixelBitmask).RedMask,
                (*pPixelBitmask).GreenMask,
                (*pPixelBitmask).BlueMask,
                (*pPixelBitmask).ReservedMask,
            );
        }

        PixelBltOnly | _ => {
            ERR!("Unsupported UEFI GOP format %lu\n", (PixelFormat) as usize);
            pPixelBitmask = core::ptr::null_mut();
            BitsPerPixel = 0;
        }
    }

    VramAddress = (*(*gop).Mode).FrameBufferBase as ULONG_PTR;
    VramSize = (*(*gop).Mode).FrameBufferSize as ULONG;
    if VidFbInitializeVideo(
        &raw mut FrameBufferData,
        VramAddress,
        VramSize,
        (*(*(*gop).Mode).Info).HorizontalResolution,
        (*(*(*gop).Mode).Info).VerticalResolution,
        (*(*(*gop).Mode).Info).PixelsPerScanLine,
        BitsPerPixel,
        pPixelBitmask as PPIXEL_BITMASK,
    ) == 0
    {
        ERR!("Couldn't initialize video framebuffer\n");
        Status = EFI_UNSUPPORTED;
    } else {
        UefiInitializeBgrtLogo();
    }
    Status
}

// AppleGraphInfo.h: Macs whose firmware has no GOP publish the framebuffer through this.
#[no_mangle]
pub static mut AppleGraphInfoProtocol: EFI_GUID = EFI_GUID {
    Data1: 0xe316e100,
    Data2: 0x0751,
    Data3: 0x4c49,
    Data4: [0x90, 0x56, 0x48, 0x6c, 0x7e, 0x47, 0x29, 0x03],
};

#[repr(C)]
struct APPLE_GRAPH_INFO_PROTOCOL {
    GetInfo: Option<
        unsafe extern "C" fn(
            This: *mut APPLE_GRAPH_INFO_PROTOCOL,
            BaseAddress: *mut UINT64,
            FrameBufferSize: *mut UINT64,
            BytesPerRow: *mut UINT32,
            Width: *mut UINT32,
            Height: *mut UINT32,
            Depth: *mut UINT32,
        ) -> EFI_STATUS,
    >,
}

unsafe fn UefiInitializeAppleGraphics() -> EFI_STATUS {
    let mut apple: *mut APPLE_GRAPH_INFO_PROTOCOL = core::ptr::null_mut();
    let mut Status = ((*(*GlobalSystemTable).BootServices).LocateProtocol).unwrap()(
        &raw mut AppleGraphInfoProtocol as *mut _,
        core::ptr::null_mut(),
        &mut apple as *mut _ as *mut *mut c_void,
    );
    if Status != EFI_SUCCESS || apple.is_null() {
        ERR!("Failed to find Apple Graphics Info with status %d\n", Status as usize);
        return Status;
    }
    // A protocol whose one slot is null has nothing to tell us.
    let Some(get_info) = (*apple).GetInfo else {
        return EFI_UNSUPPORTED;
    };
    let (mut base, mut size): (UINT64, UINT64) = (0, 0);
    let (mut bytes_per_row, mut width, mut height, mut depth): (UINT32, UINT32, UINT32, UINT32) = (0, 0, 0, 0);
    Status = get_info(apple, &mut base, &mut size, &mut bytes_per_row, &mut width, &mut height, &mut depth);
    if Status != EFI_SUCCESS {
        ERR!("Failed to get graphics info from Apple Screen Info: %d\n", Status as usize);
        return Status;
    }

    // Every device that needs Apple Graphics Info is PixelBlueGreenRedReserved8BitPerColor.
    VramAddress = base as ULONG_PTR;
    VramSize = size as ULONG;
    if VidFbInitializeVideo(
        &raw mut FrameBufferData,
        VramAddress,
        VramSize,
        width,
        height,
        bytes_per_row / 4,
        depth,
        core::ptr::addr_of_mut!(EfiPixelMasks[PixelBlueGreenRedReserved8BitPerColor as usize]) as PPIXEL_BITMASK,
    ) == 0
    {
        ERR!("Couldn't initialize video framebuffer\n");
        return EFI_UNSUPPORTED;
    }
    UefiInitializeBgrtLogo();
    Status
}

#[no_mangle]
pub unsafe extern "C" fn UefiInitializeVideo() -> EFI_STATUS {
    let mut Status = UefiInitializeGop();
    if Status == EFI_SUCCESS {
        return Status;
    }
    TRACE!("Failed to detect GOP, trying Apple Graphics Info\n");
    Status = UefiInitializeAppleGraphics();
    if Status == EFI_SUCCESS {
        return Status;
    }
    // Neither GOP nor Apple Graphics Info: probably a UGA-only system.
    ERR!("Cannot find framebuffer!\n");
    Status
}

/// The firmware boot logo, ready to redraw: uefivid.c UEFI_BGRT_LOGO. `file` is the whole
/// BMP in firmware memory, which stays mapped and untouched while the loader runs.
struct BgrtLogo {
    file: &'static [u8],
    bitmap: crate::bgrt::Bitmap,
    orientation: u8,
    x: crate::bgrt::Axis,
    y: crate::bgrt::Axis,
}

static mut UefiBgrtLogo: Option<BgrtLogo> = None;

unsafe fn UefiInitializeBgrtLogo() {
    use crate::bgrt;
    UefiBgrtLogo = None;
    let fb = FrameBufferData;
    if fb.is_null() || (*fb).BitsPerPixel != 32 || (*fb).ScreenWidth == 0 || (*fb).ScreenHeight == 0 {
        return;
    }
    let Some(table) = crate::uefihw::UefiFindAcpiTable(b"BGRT") else {
        TRACE!("No BGRT table found\n");
        return;
    };
    let Some(g) = bgrt::bgrt(table, usize::MAX as u64) else {
        WARN!("BGRT table is unusable (invalid, not a bitmap, or out of reach)\n");
        return;
    };
    let header = core::slice::from_raw_parts(g.logo_address as usize as *const u8, 6);
    let Some(size) = bgrt::bmp_file_size(header) else {
        WARN!("BGRT logo does not contain a BMP signature\n");
        return;
    };
    let file = core::slice::from_raw_parts(g.logo_address as usize as *const u8, size as usize);
    let Some(bitmap) = bgrt::bitmap(file) else {
        WARN!("BGRT BMP is not an uncompressed 24/32-bit image inside its file\n");
        return;
    };
    let rotated = bgrt::rotated_size(&bitmap, g.orientation);
    let (x, y) = bgrt::placement(rotated, ((*fb).ScreenWidth, (*fb).ScreenHeight), &g);
    TRACE!(
        "BGRT logo ready: %lux%lu rot=%u @ (%lu,%lu) -> %lux%lu\n",
        bitmap.width as usize, bitmap.height as usize, g.orientation as usize * 90,
        x.1 as usize, y.1 as usize, x.2 as usize, y.2 as usize
    );
    UefiBgrtLogo = Some(BgrtLogo { file, bitmap, orientation: g.orientation, x, y });
}

/// Redraw the logo over the console while the progress bar shows (the C's condition): the
/// loading screen then looks like the firmware's.
unsafe fn UefiDrawBgrtLogo() {
    let Some(logo) = (*(&raw const UefiBgrtLogo)).as_ref() else { return };
    let fb = FrameBufferData;
    if crate::ui::UiProgressBar.Show == 0 || logo.x.2 == 0 || logo.y.2 == 0 || fb.is_null() || (*fb).BitsPerPixel != 32 {
        return;
    }
    let pitch = (*fb).PixelsPerScanLine as usize * 4;
    for row in 0..logo.y.2 {
        let dst = (VramAddress as usize + (logo.y.1 + row) as usize * pitch + logo.x.1 as usize * 4) as *mut u32;
        for col in 0..logo.x.2 {
            let (sx, sy) = crate::bgrt::source(&logo.bitmap, logo.orientation, logo.x.0 + col, logo.y.0 + row);
            let at = crate::bgrt::pixel_at(&logo.bitmap, sx, sy);
            core::ptr::write_volatile(dst.add(col as usize), crate::bgrt::xrgb(&logo.file[at..at + 3]));
        }
    }
}

#[cfg_attr(feature = "uefi", no_mangle)]
pub unsafe extern "C" fn UefiVideoClearScreen(Attr: u8) {
    FbConsClearScreen(Attr);
}

#[cfg_attr(feature = "uefi", no_mangle)]
pub unsafe extern "C" fn UefiVideoPutChar(Ch: i32, Attr: u8, X: u32, Y: u32) {
    FbConsPutChar(Ch, Attr, X, Y);
}

#[cfg_attr(feature = "uefi", no_mangle)]
pub unsafe extern "C" fn UefiVideoGetDisplaySize(Width: PULONG, Height: PULONG, Depth: PULONG) {
    FbConsGetDisplaySize(Width, Height, Depth);
}

#[cfg_attr(feature = "uefi", no_mangle)]
pub unsafe extern "C" fn UefiVideoSetDisplayMode(
    _DisplayMode: PCSTR,
    _Init: BOOLEAN,
) -> VIDEODISPLAYMODE {
    VideoTextMode
}

#[cfg_attr(feature = "uefi", no_mangle)]
pub unsafe extern "C" fn UefiVideoGetBufferSize() -> u32 {
    FbConsGetBufferSize()
}

#[cfg_attr(feature = "uefi", no_mangle)]
pub unsafe extern "C" fn UefiVideoCopyOffScreenBufferToVRAM(Buffer: PVOID) {
    FbConsCopyOffScreenBufferToVRAM(Buffer);
    UefiDrawBgrtLogo();
}

#[cfg_attr(feature = "uefi", no_mangle)]
pub unsafe extern "C" fn UefiVideoSetTextCursorPosition(_X: UCHAR, _Y: UCHAR) {
    /* We don't have a cursor yet */
}

#[cfg_attr(feature = "uefi", no_mangle)]
pub unsafe extern "C" fn UefiVideoHideShowTextCursor(_Show: BOOLEAN) {
}

#[cfg_attr(feature = "uefi", no_mangle)]
pub unsafe extern "C" fn UefiVideoIsPaletteFixed() -> u8 {
    0u8
}

#[cfg_attr(feature = "uefi", no_mangle)]
pub unsafe extern "C" fn UefiVideoSetPaletteColor(_Color: UCHAR, _Red: UCHAR, _Green: UCHAR, _Blue: UCHAR) {
}

#[cfg_attr(feature = "uefi", no_mangle)]
pub unsafe extern "C" fn UefiVideoGetPaletteColor(_Color: u8, _Red: *mut u8, _Green: *mut u8, _Blue: *mut u8) {
}


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * PROJECT:     FreeLoader UEFI Support
//  * LICENSE:     GPL-2.0-or-later (https://spdx.org/licenses/GPL-2.0-or-later)
//  * PURPOSE:     Video output
//  * COPYRIGHT:   Copyright 2022 Justin Miller <justinmiller100@gmail.com>
//  */
//
// #include <uefildr.h>
// #include "../vidfb.h"
//
// #include <debug.h>
// DBG_DEFAULT_CHANNEL(UI);
//
// /* GLOBALS ********************************************************************/
//
// extern EFI_SYSTEM_TABLE* GlobalSystemTable;
// extern EFI_HANDLE GlobalImageHandle;
// EFI_GUID EfiGraphicsOutputProtocol = EFI_GRAPHICS_OUTPUT_PROTOCOL_GUID;
//
// ULONG_PTR VramAddress;
// ULONG VramSize;
// PCM_FRAMEBUF_DEVICE_DATA FrameBufferData = NULL;
//
// #define LOWEST_SUPPORTED_RES 1
//
// /* FUNCTIONS ******************************************************************/
//
// /* EFI 1.x */
// #ifdef EFI_UGA_DRAW_PROTOCOL_GUID
//
// /* NOTE: EFI UGA does not support any other format than 32-bit xRGB, and
//  * no direct access to the underlying hardware framebuffer is offered */
// C_ASSERT(sizeof(EFI_UGA_PIXEL) == sizeof(ULONG));
//
// #endif /* EFI */
//
// /* UEFI support, see efi/GraphicsOutput.h */
// #ifdef EFI_GRAPHICS_OUTPUT_PROTOCOL_GUID // __GRAPHICS_OUTPUT_H__
//
// C_ASSERT(sizeof(EFI_GRAPHICS_OUTPUT_BLT_PIXEL) == sizeof(ULONG));
//
// /**
//  * @brief   Maps UEFI GOP pixel format to pixel masks.
//  * @see     EFI_PIXEL_BITMASK
//  **/
// static EFI_PIXEL_BITMASK EfiPixelMasks[] =
// { /* Red,        Green,      Blue,       Reserved */
//     {0x000000FF, 0x0000FF00, 0x00FF0000, 0xFF000000},   // PixelRedGreenBlueReserved8BitPerColor
//     {0x00FF0000, 0x0000FF00, 0x000000FF, 0xFF000000},   // PixelBlueGreenRedReserved8BitPerColor
//     {0,          0,          0,          0}             // PixelBitMask, PixelBltOnly, ...
// };
//
// #endif /* UEFI */
//
// EFI_STATUS
// UefiInitializeVideo(VOID)
// {
//     EFI_STATUS Status;
//     EFI_GRAPHICS_OUTPUT_PROTOCOL* gop = NULL;
//
//     EFI_GRAPHICS_PIXEL_FORMAT PixelFormat;
//     EFI_PIXEL_BITMASK* pPixelBitmask;
//     ULONG BitsPerPixel;
//
//     Status = GlobalSystemTable->BootServices->LocateProtocol(&EfiGraphicsOutputProtocol, 0, (void**)&gop);
//     if (Status != EFI_SUCCESS)
//     {
//         TRACE("Failed to find GOP with status %d\n", (Status) as usize);
//         return Status;
//     }
//
//     /* We don't need high resolutions for freeldr */
//     gop->SetMode(gop, LOWEST_SUPPORTED_RES);
//
//     /* Physical format of the pixel */
//     PixelFormat = gop->Mode->Info->PixelFormat;
//     switch (PixelFormat)
//     {
//         case PixelRedGreenBlueReserved8BitPerColor:
//         case PixelBlueGreenRedReserved8BitPerColor:
//         {
//             pPixelBitmask = &EfiPixelMasks[PixelFormat];
//             BitsPerPixel = RTL_BITS_OF(EFI_GRAPHICS_OUTPUT_BLT_PIXEL);
//             break;
//         }
//
//         case PixelBitMask:
//         {
//             /*
//              * When the GOP pixel format is given by PixelBitMask, the pixel
//              * element size _may be_ different from 4 bytes.
//              * See UEFI Spec Rev.2.10 Section 12.9 "Graphics Output Protocol":
//              * example code "GetPixelElementSize()" function.
//              */
//             pPixelBitmask = &gop->Mode->Info->PixelInformation;
//             BitsPerPixel =
//                 PixelBitmasksToBpp(pPixelBitmask->RedMask,
//                                    pPixelBitmask->GreenMask,
//                                    pPixelBitmask->BlueMask,
//                                    pPixelBitmask->ReservedMask);
//             break;
//         }
//
//         case PixelBltOnly:
//         default:
//         {
//             ERR("Unsupported UEFI GOP format %lu\n", (PixelFormat) as usize);
//             pPixelBitmask = NULL;
//             BitsPerPixel = 0;
//             break;
//         }
//     }
//
//     VramAddress = (ULONG_PTR)gop->Mode->FrameBufferBase;
//     VramSize = gop->Mode->FrameBufferSize;
//     if (!VidFbInitializeVideo(&FrameBufferData,
//                               VramAddress,
//                               VramSize,
//                               gop->Mode->Info->HorizontalResolution,
//                               gop->Mode->Info->VerticalResolution,
//                               gop->Mode->Info->PixelsPerScanLine,
//                               BitsPerPixel,
//                               (PPIXEL_BITMASK)pPixelBitmask))
//     {
//         ERR("Couldn't initialize video framebuffer\n");
//         Status = EFI_UNSUPPORTED;
//     }
//     return Status;
// }
//
// VOID
// UefiVideoClearScreen(UCHAR Attr)
// {
//     FbConsClearScreen(Attr);
// }
//
// VOID
// UefiVideoPutChar(int Ch, UCHAR Attr, unsigned X, unsigned Y)
// {
//     FbConsPutChar(Ch, Attr, X, Y);
// }
//
// VOID
// UefiVideoGetDisplaySize(PULONG Width, PULONG Height, PULONG Depth)
// {
//     FbConsGetDisplaySize(Width, Height, Depth);
// }
//
// VIDEODISPLAYMODE
// UefiVideoSetDisplayMode(PCSTR DisplayMode, BOOLEAN Init)
// {
//     /* We only have one mode, semi-text */
//     return VideoTextMode;
// }
//
// ULONG
// UefiVideoGetBufferSize(VOID)
// {
//     return FbConsGetBufferSize();
// }
//
// VOID
// UefiVideoCopyOffScreenBufferToVRAM(PVOID Buffer)
// {
//     FbConsCopyOffScreenBufferToVRAM(Buffer);
// }
//
// VOID
// UefiVideoSetTextCursorPosition(UCHAR X, UCHAR Y)
// {
//     /* We don't have a cursor yet */
// }
//
// VOID
// UefiVideoHideShowTextCursor(BOOLEAN Show)
// {
//     /* We don't have a cursor yet */
// }
//
// BOOLEAN
// UefiVideoIsPaletteFixed(VOID)
// {
//     return 0;
// }
//
// VOID
// UefiVideoSetPaletteColor(UCHAR Color, UCHAR Red,
//                          UCHAR Green, UCHAR Blue)
// {
//     /* Not supported */
// }
//
// VOID
// UefiVideoGetPaletteColor(UCHAR Color, UCHAR* Red,
//                          UCHAR* Green, UCHAR* Blue)
// {
//     /* Not supported */
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================

// One declaration lives in crate::frldr; this pins it to the definition here.
crate::pin_decl!(UefiVideoPutChar: unsafe extern "C" fn(i32, UCHAR, u32, u32));
