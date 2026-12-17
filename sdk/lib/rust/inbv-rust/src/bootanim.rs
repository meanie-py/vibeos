use ntkrnl_sys::base::*;
use ntkrnl_sys::constants::*;
use ntkrnl_sys::macros::*;
use ntkrnl_sys::ke::*;
use ntkrnl_sys::mm::*;
use ntkrnl_sys::rtl::*;
use ntkrnl_sys::ob::*;
use ntkrnl_sys::ps::*;
use ntkrnl_sys::{opaque_ptr, opaque_ptr_const};

use ntkrnl_sys::ddk::{
    _TIME_FIELDS,
    ExSystemTimeToLocalTime,
    ExVerifySuite as _ExVerifySuite,
    HANDLE,
    HalQueryRealTimeClock,
    InbvAcquireLock,
    InbvBitBlt,
    InbvBufferToScreenBlt,
    InbvDisplayString,
    InbvEnableDisplayString,
    InbvGetDisplayState,
    InbvGetResourceAddress,
    InbvInstallDisplayStringFilter,
    InbvReleaseLock,
    InbvScreenToBufferBlt,
    InbvSetProgressBarCoordinates,
    InbvSetProgressBarSubset,
    InbvSetScrollRegion,
    InbvSetTextColor,
    InbvSolidColorFill,
    KeDelayExecutionThread,
    LARGE_INTEGER,
    MmChangeKernelResourceSectionProtection,
    ObCloseHandle,
    PCH,
    PCSTR,
    PLOADER_PARAMETER_BLOCK,
    PsCreateSystemThread,
    PsTerminateSystemThread,
    RtlTimeFieldsToTime,
    RtlTimeToTimeFields,
};

const MM_READONLY: ULONG_PTR = 1;
const MM_READWRITE: ULONG_PTR = 4;

extern "C" {
    static mut InbvBootDriverInstalled: BOOLEAN;
    static mut SharedUserData: *mut u8;
    static mut ExpInTextModeSetup: BOOLEAN;
}
// KeBootTime: ke global read across the crate boundary as a link symbol
// (#[no_mangle] in ntoskrnl-rust ke/clock.rs). crate-split Phase 1b.
extern "C" {
    static mut KeBootTime: LARGE_INTEGER;
}

const INBV_DISPLAY_STATE_OWNED: u32 =
    ntkrnl_sys::ddk::_INBV_DISPLAY_STATE_INBV_DISPLAY_STATE_OWNED as u32;

// ntoskrnl/include/resource.h: the ids ntoskrnl.rc builds the bitmaps under. The
// port had numbered these 1..15 itself, so it drew the wrong bitmaps and asked for
// ones that were never loaded.
const IDB_SHUTDOWN_MSG: ULONG = 3;
const IDB_BAR_DEFAULT: ULONG = 4;
const IDB_LOGO_DEFAULT: ULONG = 5;
const IDB_WKSTA_HEADER: ULONG = 6;
const IDB_WKSTA_FOOTER: ULONG = 7;
const IDB_BAR_WKSTA: ULONG = 8;
const IDB_SERVER_LOGO: ULONG = 13;
const IDB_SERVER_HEADER: ULONG = 14;
const IDB_SERVER_FOOTER: ULONG = 15;
const IDB_STORAGE_SERVER: ULONG = 16;
const IDB_CLUSTER_SERVER: ULONG = 17;
const IDB_LOGO_XMAS: ULONG = 19;
const IDB_ROTATING_LINE: ULONG = 20;
const IDB_PROGRESS_BAR: ULONG = 21;
const IDB_COPYRIGHT: ULONG = 22;

const SCREEN_WIDTH: ULONG = 640;
const SCREEN_HEIGHT: ULONG = 480;
// ntoskrnl/inbv/logo.h; the port's were guesses (the SKU block all zero).
const VID_FOOTER_BG_TOP: ULONG = SCREEN_HEIGHT - 59;
const VID_SCROLL_AREA_LEFT: ULONG = 32;
const VID_SCROLL_AREA_TOP: ULONG = 80;
const VID_SCROLL_AREA_RIGHT: ULONG = 631;
const VID_SCROLL_AREA_BOTTOM: ULONG = 400;
const VID_PROGRESS_BAR_LEFT: ULONG = 259;
const VID_PROGRESS_BAR_TOP: ULONG = 352;
const VID_PROGRESS_BAR_WIDTH: ULONG = 121;
const VID_PROGRESS_BAR_HEIGHT: ULONG = 12;
const VID_SKU_SAVE_AREA_LEFT: ULONG = 413;
const VID_SKU_SAVE_AREA_TOP: ULONG = 237;
const VID_SKU_AREA_LEFT: ULONG = 418;
const VID_SKU_AREA_TOP: ULONG = 230;
const VID_SKU_AREA_RIGHT: ULONG = 454;
const VID_SKU_AREA_BOTTOM: ULONG = 256;
const VID_SKU_TEXT_LEFT: ULONG = 180;
const VID_SKU_TEXT_TOP: ULONG = 121;
const VID_SHUTDOWN_MSG_LEFT: ULONG = 213;
const VID_SHUTDOWN_MSG_TOP: ULONG = 354;
const VID_SHUTDOWN_LOGO_LEFT: ULONG = 225;
const VID_SHUTDOWN_LOGO_TOP: ULONG = 114;

const BV_COLOR_BLACK: UCHAR = 0;
const BV_COLOR_RED: UCHAR = 1;
const BV_COLOR_DARK_GRAY: UCHAR = 0x7;
const BV_COLOR_WHITE: UCHAR = 0xf;
const BV_COLOR_CYAN: UCHAR = 0x6;
const BV_COLOR_LIGHT_CYAN: UCHAR = 0xe;

const NtProductWinNt: UCHAR = 1;

extern "system" {
    static mut ProgressBarLeft: ULONG;
    static mut ProgressBarTop: ULONG;
    static mut ShowProgressBar: BOOLEAN;
    fn VidSolidColorFill(Left: ULONG, Top: ULONG, Right: ULONG, Bottom: ULONG, Color: UCHAR);
    fn VidBitBlt(Buffer: PUCHAR, X: ULONG, Y: ULONG);
    fn VidBufferToScreenBlt(Buffer: PUCHAR, X: ULONG, Y: ULONG, Width: ULONG, Height: ULONG, Delta: ULONG);
    fn VidScreenToBufferBlt(Buffer: PUCHAR, X: ULONG, Y: ULONG, Width: ULONG, Height: ULONG, Delta: ULONG);
}
extern "system" {
    fn KeQuerySystemTime(CurrentTime: *mut LARGE_INTEGER);
}

const StorageServer: ULONG = 13; // header value; the hand copy said 0
const ComputeServer: ULONG = 14; // header value; the hand copy said 1

// C's enum, so `int` (scan_foreign_enum burn-down): as a Rust enum any value it does
// not list is UB for every reader, and rustc deletes the default/range checks.
type BBLT_VERT_ALIGNMENT = i32;
#[allow(dead_code)]
const AL_VERTICAL_TOP: BBLT_VERT_ALIGNMENT = 0;
#[allow(dead_code)]
const AL_VERTICAL_CENTER: BBLT_VERT_ALIGNMENT = 1;
#[allow(dead_code)]
const AL_VERTICAL_BOTTOM: BBLT_VERT_ALIGNMENT = 2;

// C's enum, so `int` (scan_foreign_enum burn-down): as a Rust enum any value it does
// not list is UB for every reader, and rustc deletes the default/range checks.
type BBLT_HORZ_ALIGNMENT = i32;
#[allow(dead_code)]
const AL_HORIZONTAL_LEFT: BBLT_HORZ_ALIGNMENT = 0;
#[allow(dead_code)]
const AL_HORIZONTAL_CENTER: BBLT_HORZ_ALIGNMENT = 1;
#[allow(dead_code)]
const AL_HORIZONTAL_RIGHT: BBLT_HORZ_ALIGNMENT = 2;

#[repr(u8)]
enum ROT_BAR_STATUS {
    RBS_NONE = 0,
    RBS_FADEIN = 1,
    RBS_ANIMATE,
    RBS_STOP_ANIMATE,
    RBS_STATUS_MAX,
}

#[repr(u8)]
enum ROT_BAR_TYPE {
    RB_UNSPECIFIED,
    RB_SQUARE_CELLS,
    RB_PROGRESS_BAR,
}

const ROT_BAR_DEFAULT_MODE: ROT_BAR_TYPE = ROT_BAR_TYPE::RB_PROGRESS_BAR;

#[no_mangle]
pub static mut RotBarThreadActive: BOOLEAN = 0u8;
#[no_mangle]
pub static mut RotBarSelection: ROT_BAR_TYPE = ROT_BAR_TYPE::RB_UNSPECIFIED;
#[no_mangle]
pub static mut PltRotBarStatus: ROT_BAR_STATUS = ROT_BAR_STATUS::RBS_NONE;
#[no_mangle]
pub static mut RotBarBuffer: [UCHAR; 216] = [0; 216];
#[no_mangle]
pub static mut RotLineBuffer: [UCHAR; SCREEN_WIDTH as usize * 6] = [0; SCREEN_WIDTH as usize * 6];

#[repr(C)]
struct RGBQUAD {
    rgbBlue: UCHAR,
    rgbGreen: UCHAR,
    rgbRed: UCHAR,
    rgbReserved: UCHAR,
}

#[repr(C)]
struct BITMAPINFOHEADER {
    biSize: ULONG,
    biWidth: LONG,
    biHeight: LONG,
    biPlanes: USHORT,
    biBitCount: USHORT,
    biCompression: ULONG,
    biSizeImage: ULONG,
    biXPelsPerMeter: LONG,
    biYPelsPerMeter: LONG,
    biClrUsed: ULONG,
    biClrImportant: ULONG,
}

#[no_mangle]
pub static mut MainPalette: [RGBQUAD; 16] = unsafe { core::mem::zeroed() };

const PALETTE_FADE_STEPS: ULONG = 12;
const PALETTE_FADE_TIME: i64 = 15 * 1000;

#[no_mangle]
pub unsafe extern "system" fn BootLogoFadeIn() {
    let mut palette_bitmap_buffer = [0u8; core::mem::size_of::<BITMAPINFOHEADER>() + core::mem::size_of::<[RGBQUAD; 16]>()];
    let palette_bitmap = palette_bitmap_buffer.as_mut_ptr() as *mut BITMAPINFOHEADER;
    let palette = palette_bitmap_buffer.as_mut_ptr().add(core::mem::size_of::<BITMAPINFOHEADER>()) as *mut RGBQUAD;
    
    let mut delay = LARGE_INTEGER {
        QuadPart: -(PALETTE_FADE_TIME * 10),
    };

    if InbvBootDriverInstalled == 0 || InbvGetDisplayState() != INBV_DISPLAY_STATE_OWNED {
        return;
    }

    let clr_used = 16;
    core::ptr::write_bytes(palette_bitmap as *mut u8, 0, core::mem::size_of::<BITMAPINFOHEADER>());
    (*palette_bitmap).biSize = core::mem::size_of::<BITMAPINFOHEADER>() as ULONG;
    (*palette_bitmap).biBitCount = 4;
    (*palette_bitmap).biClrUsed = clr_used;

    for iteration in 0..=PALETTE_FADE_STEPS {
        for index in 0..clr_used {
            (*palette.add(index as usize)).rgbRed = (MainPalette[index as usize].rgbRed as ULONG * iteration / PALETTE_FADE_STEPS) as UCHAR;
            (*palette.add(index as usize)).rgbGreen = (MainPalette[index as usize].rgbGreen as ULONG * iteration / PALETTE_FADE_STEPS) as UCHAR;
            (*palette.add(index as usize)).rgbBlue = (MainPalette[index as usize].rgbBlue as ULONG * iteration / PALETTE_FADE_STEPS) as UCHAR;
        }

        InbvAcquireLock();
        VidBitBlt(palette_bitmap_buffer.as_mut_ptr() as PUCHAR, 0, 0);
        InbvReleaseLock();

        KeDelayExecutionThread(0i8, 0u8, &mut delay);
    }
}

#[no_mangle]
pub unsafe extern "system" fn BitBltPalette(image: PVOID, no_palette: BOOLEAN, x: ULONG, y: ULONG) {
    let image = opaque_ptr(image);
    let mut orig_palette: [RGBQUAD; 16] = core::mem::zeroed();

    if no_palette != 0 {
        let bitmap_info_header = image as *mut BITMAPINFOHEADER;
        let palette = (image as *mut u8).add((*bitmap_info_header).biSize as usize) as *mut RGBQUAD;

        core::ptr::copy_nonoverlapping(palette as *const u8, orig_palette.as_mut_ptr() as *mut u8, core::mem::size_of::<[RGBQUAD; 16]>());
        core::ptr::write_bytes(palette as *mut u8, 0, core::mem::size_of::<[RGBQUAD; 16]>());
    }

    InbvBitBlt(image as *mut u8, x, y);

    if no_palette != 0 {
        let bitmap_info_header = image as *mut BITMAPINFOHEADER;
        let palette = (image as *mut u8).add((*bitmap_info_header).biSize as usize) as *mut RGBQUAD;
        core::ptr::copy_nonoverlapping(orig_palette.as_ptr() as *const u8, palette as *mut u8, core::mem::size_of::<[RGBQUAD; 16]>());
    }
}

#[no_mangle]
pub unsafe extern "system" fn BitBltAligned(
    image: PVOID,
    no_palette: BOOLEAN,
    horizontal_alignment: BBLT_HORZ_ALIGNMENT,
    vertical_alignment: BBLT_VERT_ALIGNMENT,
    margin_left: ULONG,
    margin_top: ULONG,
    margin_right: ULONG,
    margin_bottom: ULONG,
) {
    let image = opaque_ptr(image);
    let bitmap_info_header = image as *mut BITMAPINFOHEADER;

    let x = match horizontal_alignment {
        AL_HORIZONTAL_LEFT => margin_left.wrapping_sub(margin_right),
        AL_HORIZONTAL_CENTER => {
            margin_left.wrapping_sub(margin_right).wrapping_add((SCREEN_WIDTH - (*bitmap_info_header).biWidth as ULONG + 1) / 2)
        }
        AL_HORIZONTAL_RIGHT => {
            margin_left.wrapping_sub(margin_right).wrapping_add(SCREEN_WIDTH - (*bitmap_info_header).biWidth as ULONG)
        }
        // C: `default: /* Unknown */ return;` (lost while the type was a Rust enum).
        _ => return,
    };

    let y = match vertical_alignment {
        AL_VERTICAL_TOP => margin_top.wrapping_sub(margin_bottom),
        AL_VERTICAL_CENTER => {
            margin_top.wrapping_sub(margin_bottom).wrapping_add((SCREEN_HEIGHT - (*bitmap_info_header).biHeight as ULONG + 1) / 2)
        }
        AL_VERTICAL_BOTTOM => {
            margin_top.wrapping_sub(margin_bottom).wrapping_add(SCREEN_HEIGHT - (*bitmap_info_header).biHeight as ULONG)
        }
        // C: `default: /* Unknown */ return;` (lost while the type was a Rust enum).
        _ => return,
    };

    BitBltPalette(image, no_palette, x, y);
}

#[no_mangle]
pub unsafe extern "system" fn BootAnimInitialize(
    _loader_block: PLOADER_PARAMETER_BLOCK,
    _count: ULONG,
) -> BOOLEAN {
    let _loader_block = opaque_ptr(_loader_block);
    1u8
}

#[no_mangle]
pub unsafe extern "system" fn BootAnimTickProgressBar(sub_percent_times100: ULONG) {
    let fill_count = VID_PROGRESS_BAR_WIDTH * sub_percent_times100 / (100 * 100);

    InbvAcquireLock();

    VidSolidColorFill(
        ProgressBarLeft,
        ProgressBarTop,
        ProgressBarLeft + fill_count,
        ProgressBarTop + VID_PROGRESS_BAR_HEIGHT,
        BV_COLOR_WHITE,
    );

    InbvReleaseLock();
}

#[no_mangle]
pub unsafe extern "system" fn InbvRotationThread(_context: PVOID) {
    let _context = opaque_ptr(_context);
    InbvRotationThread_impl(_context);
}
#[no_mangle]
pub unsafe extern "system" fn InbvRotationThread_impl(_context: PVOID) {
    let _context = opaque_ptr(_context);
    let mut x: ULONG;
    let mut y: ULONG;
    let mut index: ULONG;
    let mut total: ULONG;
    let mut delay = LARGE_INTEGER { QuadPart: 0 };

    InbvAcquireLock();
    if core::mem::discriminant(&*(&raw const RotBarSelection)) == core::mem::discriminant(&ROT_BAR_TYPE::RB_SQUARE_CELLS) {
        index = 0;
    } else {
        index = 32;
    }
    x = ProgressBarLeft + 2;
    y = ProgressBarTop + 2;
    InbvReleaseLock();

    while InbvGetDisplayState() == INBV_DISPLAY_STATE_OWNED {
        KeDelayExecutionThread(0i8, 0u8, &mut delay);

        InbvAcquireLock();

        if core::mem::discriminant(&*(&raw const PltRotBarStatus)) == core::mem::discriminant(&ROT_BAR_STATUS::RBS_STOP_ANIMATE) {
            InbvReleaseLock();
            break;
        }

        if core::mem::discriminant(&*(&raw const RotBarSelection)) == core::mem::discriminant(&ROT_BAR_TYPE::RB_SQUARE_CELLS) {
            delay.QuadPart = -800000i64;
            total = 18;
            index %= total;

            if index >= 3 {
                VidSolidColorFill(
                    x + ((index - 3) * 8),
                    y,
                    (x + ((index - 3) * 8)) + 8 - 1,
                    y + 9 - 1,
                    BV_COLOR_BLACK,
                );
            }
            if index < total - 1 {
                if index < 2 {
                    VidBufferToScreenBlt(
                        (*(&raw mut RotBarBuffer)).as_mut_ptr().add(8 * (2 - index as usize) / 2),
                        x,
                        y,
                        22 - 8 * (2 - index),
                        9,
                        24,
                    );
                } else if index >= total - 3 {
                    VidBufferToScreenBlt(
                        (*(&raw mut RotBarBuffer)).as_mut_ptr(),
                        x + ((index - 2) * 8),
                        y,
                        22 - 8 * (4 - (total - index)),
                        9,
                        24,
                    );
                } else {
                    VidBufferToScreenBlt((*(&raw mut RotBarBuffer)).as_mut_ptr(), x + ((index - 2) * 8), y, 22, 9, 24);
                }
            }
            index += 1;
        } else if core::mem::discriminant(&*(&raw const RotBarSelection)) == core::mem::discriminant(&ROT_BAR_TYPE::RB_PROGRESS_BAR) {
            delay.QuadPart = -600000i64;
            total = SCREEN_WIDTH;
            index %= total;

            VidBufferToScreenBlt(
                (*(&raw mut RotLineBuffer)).as_mut_ptr().add(index as usize),
                index,
                SCREEN_HEIGHT - 6,
                SCREEN_WIDTH - index,
                6,
                SCREEN_WIDTH,
            );
            if index > 0 {
                VidBufferToScreenBlt(
                    (*(&raw mut RotLineBuffer)).as_mut_ptr().add(((SCREEN_WIDTH - index) / 2) as usize),
                    0,
                    SCREEN_HEIGHT - 6,
                    index - 2,
                    6,
                    SCREEN_WIDTH,
                );
            }
            index += 32;
        }

        InbvReleaseLock();
    }

    PsTerminateSystemThread(STATUS_SUCCESS);
}

#[no_mangle]
pub unsafe extern "system" fn InbvRotBarInit() {
    PltRotBarStatus = ROT_BAR_STATUS::RBS_FADEIN;
}

#[no_mangle]
pub static mut DotHack: BOOLEAN = 1u8;

#[no_mangle]
pub unsafe extern "system" fn DisplayFilter(string: *mut PCSTR) {
    let string = opaque_ptr(string);
    DisplayFilter_impl(string);
}
#[no_mangle]
pub unsafe extern "system" fn DisplayFilter_impl(string: *mut PCSTR) {
    let string = opaque_ptr(string);
    if DotHack != 0 {
        let str_ptr = *string as *const i8;
        if *str_ptr == b'.' as i8 && *str_ptr.add(1) == 0 {
            *string = b"\0".as_ptr() as PCSTR;
        }
    }

    if *(*string as *const i8) != 0 {
        InbvInstallDisplayStringFilter(None);
        DotHack = 0u8;
        DisplayBootBitmap(1u8);
    }
}

#[no_mangle]
#[cfg(feature = "reactos_fancy_boot")]
pub unsafe extern "system" fn IsXmasTime() -> BOOLEAN {
    let mut system_time: LARGE_INTEGER;
    let mut time: _TIME_FIELDS = core::mem::zeroed();

    system_time = KeBootTime;
    if system_time.QuadPart == 0 && HalQueryRealTimeClock(&mut time) != 0 {
        RtlTimeFieldsToTime(&mut time, &mut system_time);
    }

    ExSystemTimeToLocalTime(&mut system_time, &mut system_time);
    RtlTimeToTimeFields(&mut system_time, &mut time);
    
    if time.Month == 12 && time.Day >= 20 && time.Day <= 31 {
        1u8
    } else {
        0u8
    }
}

#[no_mangle]
pub unsafe extern "system" fn DisplayBootBitmap(text_mode: BOOLEAN) {
    let mut boot_copy: PVOID = core::ptr::null_mut();
    let mut boot_progress: PVOID = core::ptr::null_mut();
    let mut boot_logo: PVOID = core::ptr::null_mut();
    let mut header: PVOID = core::ptr::null_mut();
    let mut footer: PVOID = core::ptr::null_mut();

    let mut buffer: [UCHAR; 216] = [0; 216];
    let mut bar: PVOID = core::ptr::null_mut();
    let mut line_bmp: PVOID = core::ptr::null_mut();
    let mut temp_rot_bar_selection = ROT_BAR_TYPE::RB_UNSPECIFIED;
    let mut thread_handle: HANDLE = core::ptr::null_mut();

    if RotBarThreadActive != 0 {
        InbvAcquireLock();
        RotBarSelection = ROT_BAR_TYPE::RB_UNSPECIFIED;
        InbvReleaseLock();
    }

    ShowProgressBar = 0u8;

    if text_mode != 0 {
        MmChangeKernelResourceSectionProtection(MM_READWRITE as _);

        let nt_product_type = *(SharedUserData.add(0x264)) as UCHAR;

        if nt_product_type == NtProductWinNt {
            InbvSetTextColor(BV_COLOR_WHITE as ULONG);
            InbvSolidColorFill(0, 0, SCREEN_WIDTH - 1, SCREEN_HEIGHT - 1, BV_COLOR_DARK_GRAY as ULONG);
            InbvSolidColorFill(0, VID_FOOTER_BG_TOP, SCREEN_WIDTH - 1, SCREEN_HEIGHT - 1, BV_COLOR_RED as ULONG);

            header = InbvGetResourceAddress(IDB_WKSTA_HEADER) as PVOID;
            footer = InbvGetResourceAddress(IDB_WKSTA_FOOTER) as PVOID;
        } else {
            InbvSetTextColor(BV_COLOR_LIGHT_CYAN as ULONG);
            InbvSolidColorFill(0, 0, SCREEN_WIDTH - 1, SCREEN_HEIGHT - 1, BV_COLOR_CYAN as ULONG);
            InbvSolidColorFill(0, VID_FOOTER_BG_TOP, SCREEN_WIDTH - 1, SCREEN_HEIGHT - 1, BV_COLOR_RED as ULONG);

            header = InbvGetResourceAddress(IDB_SERVER_HEADER) as PVOID;
            footer = InbvGetResourceAddress(IDB_SERVER_FOOTER) as PVOID;
        }

        InbvSetScrollRegion(
            VID_SCROLL_AREA_LEFT,
            VID_SCROLL_AREA_TOP,
            VID_SCROLL_AREA_RIGHT,
            VID_SCROLL_AREA_BOTTOM,
        );

        if !header.is_null() && !footer.is_null() {
            BitBltAligned(
                footer,
                1u8,
                AL_HORIZONTAL_CENTER,
                AL_VERTICAL_BOTTOM,
                0,
                0,
                0,
                59,
            );
            BitBltAligned(
                header,
                0u8,
                AL_HORIZONTAL_CENTER,
                AL_VERTICAL_TOP,
                0,
                0,
                0,
                0,
            );
        }

        MmChangeKernelResourceSectionProtection(MM_READONLY as _);
    } else {
        if InbvBootDriverInstalled == 0 {
            return;
        }

        MmChangeKernelResourceSectionProtection(MM_READWRITE as _);

        boot_logo = InbvGetResourceAddress(IDB_LOGO_DEFAULT) as PVOID;

        bar = InbvGetResourceAddress(IDB_BAR_WKSTA) as PVOID;

        if !boot_logo.is_null() {
            let bitmap_info_header = boot_logo as *mut BITMAPINFOHEADER;
            let palette = (boot_logo as *mut u8).add((*bitmap_info_header).biSize as usize) as *mut RGBQUAD;
            core::ptr::copy_nonoverlapping(
                palette as *const u8,
                (*(&raw mut MainPalette)).as_mut_ptr() as *mut u8,
                core::mem::size_of::<[RGBQUAD; 16]>(),
            );

            BitBltAligned(
                boot_logo,
                1u8,
                AL_HORIZONTAL_CENTER,
                AL_VERTICAL_CENTER,
                0,
                0,
                0,
                34,
            );

            temp_rot_bar_selection = ROT_BAR_DEFAULT_MODE;

            InbvSetProgressBarCoordinates(VID_PROGRESS_BAR_LEFT, VID_PROGRESS_BAR_TOP);
        }

        boot_progress = InbvGetResourceAddress(IDB_PROGRESS_BAR) as PVOID;
        BitBltAligned(
            boot_progress,
            1u8,
            AL_HORIZONTAL_CENTER,
            AL_VERTICAL_CENTER,
            0,
            118,
            0,
            0,
        );

        boot_copy = InbvGetResourceAddress(IDB_COPYRIGHT) as PVOID;
        BitBltAligned(
            boot_copy,
            1u8,
            AL_HORIZONTAL_LEFT,
            AL_VERTICAL_BOTTOM,
            22,
            0,
            0,
            20,
        );

        if core::mem::discriminant(&temp_rot_bar_selection) == core::mem::discriminant(&ROT_BAR_TYPE::RB_SQUARE_CELLS) && !bar.is_null() {
            VidScreenToBufferBlt(buffer.as_mut_ptr(), 0, 0, 22, 9, 24);
            BitBltPalette(bar, 1u8, 0, 0);
            VidScreenToBufferBlt((*(&raw mut RotBarBuffer)).as_mut_ptr(), 0, 0, 22, 9, 24);
            VidBufferToScreenBlt(buffer.as_mut_ptr(), 0, 0, 22, 9, 24);
        }

        if core::mem::discriminant(&temp_rot_bar_selection) == core::mem::discriminant(&ROT_BAR_TYPE::RB_PROGRESS_BAR) {
            line_bmp = InbvGetResourceAddress(IDB_ROTATING_LINE) as PVOID;
            if !line_bmp.is_null() {
                BitBltPalette(line_bmp, 1u8, 0, SCREEN_HEIGHT - 6);
                VidScreenToBufferBlt(
                    (*(&raw mut RotLineBuffer)).as_mut_ptr(),
                    0,
                    SCREEN_HEIGHT - 6,
                    SCREEN_WIDTH,
                    6,
                    SCREEN_WIDTH,
                );
            }
        } else {
            ShowProgressBar = 0u8;
        }

        MmChangeKernelResourceSectionProtection(MM_READONLY as _);

        BootLogoFadeIn();

        if RotBarThreadActive == 0 && core::mem::discriminant(&temp_rot_bar_selection) != core::mem::discriminant(&ROT_BAR_TYPE::RB_UNSPECIFIED) {
            let status = PsCreateSystemThread(
                &mut thread_handle,
                0,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                Some(InbvRotationThread),
                core::ptr::null_mut(),
            );
            if status >= 0 {
                RotBarThreadActive = 1u8;
                ObCloseHandle(thread_handle, 0i8);
            }
        }

        InbvInstallDisplayStringFilter(Some(DisplayFilter));
    }

    if RotBarThreadActive != 0 {
        InbvAcquireLock();
        RotBarSelection = temp_rot_bar_selection;
        InbvRotBarInit();
        InbvReleaseLock();
    }
}

#[no_mangle]
pub unsafe extern "system" fn FinalizeBootLogo() {
    InbvAcquireLock();
    if InbvGetDisplayState() == INBV_DISPLAY_STATE_OWNED {
        VidSolidColorFill(0, 0, SCREEN_WIDTH - 1, SCREEN_HEIGHT - 1, BV_COLOR_BLACK);
    }

    PltRotBarStatus = ROT_BAR_STATUS::RBS_STOP_ANIMATE;
    RotBarThreadActive = 0u8;
    InbvReleaseLock();
}

#[no_mangle]
pub unsafe extern "system" fn DisplayShutdownBitmap() {
    let logo1: *mut UCHAR;
    let logo2: *mut UCHAR;

    InbvInstallDisplayStringFilter(None);
    InbvEnableDisplayString(1u8);
    InbvSolidColorFill(0, 0, SCREEN_WIDTH - 1, SCREEN_HEIGHT - 1, BV_COLOR_BLACK as ULONG);
    InbvSetScrollRegion(0, 0, SCREEN_WIDTH - 1, SCREEN_HEIGHT - 1);

    logo1 = InbvGetResourceAddress(IDB_SHUTDOWN_MSG) as *mut UCHAR;
    logo2 = InbvGetResourceAddress(IDB_LOGO_DEFAULT) as *mut UCHAR;

    if !logo1.is_null() && !logo2.is_null() {
        InbvBitBlt(logo1, VID_SHUTDOWN_MSG_LEFT, VID_SHUTDOWN_MSG_TOP);
        InbvBitBlt(logo2, VID_SHUTDOWN_LOGO_LEFT, VID_SHUTDOWN_LOGO_TOP);
    }
}

#[no_mangle]
pub unsafe extern "system" fn DisplayShutdownText() {
    for _ in 0..25 {
        InbvDisplayString(b"\r\n\0".as_ptr() as PCSTR);
    }
    InbvDisplayString(b"                       \0".as_ptr() as PCSTR);
    InbvDisplayString(b"The system may be powered off now.\r\n\0".as_ptr() as PCSTR);
}

// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * PROJECT:     ReactOS Kernel
//  * LICENSE:     GPL-2.0-or-later (https://spdx.org/licenses/GPL-2.0-or-later)
//  * PURPOSE:     Boot Theme & Animation
//  * COPYRIGHT:   Copyright 2007 Alex Ionescu (alex.ionescu@reactos.org)
//  *              Copyright 2007 Hervé Poussineau (hpoussin@reactos.org)
//  *              Copyright 2012-2022 Hermès Bélusca-Maïto
//  *              Copyright 2017-2018 Stanislav Motylkov
//  *              Copyright 2019-2020 Yaroslav Kibysh
//  */
//
// /* INCLUDES ******************************************************************/
//
// #include <ntoskrnl.h>
// #include "inbv/logo.h"
//
// /* See also mm/ARM3/miarm.h */
// #define MM_READONLY     1   // PAGE_READONLY
// #define MM_READWRITE    4   // PAGE_WRITECOPY
//
// /* GLOBALS *******************************************************************/
//
// /*
//  * ReactOS uses the same boot screen for all the products.
//  *
//  * Enable this define when ReactOS will have different SKUs
//  * (Workstation, Server, Storage Server, Cluster Server, etc...).
//  */
// // #define REACTOS_SKUS
//
// /*
//  * Enable this define for having fancy features
//  * in the boot and shutdown screens.
//  */
// // #define REACTOS_FANCY_BOOT
//
// /*
//  * BitBltAligned() alignments
//  */
// typedef enum _BBLT_VERT_ALIGNMENT
// {
//     AL_VERTICAL_TOP = 0,
//     AL_VERTICAL_CENTER,
//     AL_VERTICAL_BOTTOM
// } BBLT_VERT_ALIGNMENT;
//
// typedef enum _BBLT_HORZ_ALIGNMENT
// {
//     AL_HORIZONTAL_LEFT = 0,
//     AL_HORIZONTAL_CENTER,
//     AL_HORIZONTAL_RIGHT
// } BBLT_HORZ_ALIGNMENT;
//
// /*
//  * Enable this define when Inbv will support rotating progress bar.
//  */
// #define INBV_ROTBAR_IMPLEMENTED
//
// extern ULONG ProgressBarLeft, ProgressBarTop;
// extern BOOLEAN ShowProgressBar;
//
// #ifdef INBV_ROTBAR_IMPLEMENTED
// /*
//  * Change this to modify progress bar behaviour
//  */
// #define ROT_BAR_DEFAULT_MODE    RB_PROGRESS_BAR
//
// /*
//  * Values for PltRotBarStatus:
//  * - PltRotBarStatus == 1, do palette fading-in (done elsewhere in ReactOS);
//  * - PltRotBarStatus == 2, do rotation bar animation;
//  * - PltRotBarStatus == 3, stop the animation thread.
//  * - Any other value is ignored and the animation thread continues to run.
//  */
// typedef enum _ROT_BAR_STATUS
// {
//     RBS_FADEIN = 1,
//     RBS_ANIMATE,
//     RBS_STOP_ANIMATE,
//     RBS_STATUS_MAX
// } ROT_BAR_STATUS;
//
// typedef enum _ROT_BAR_TYPE
// {
//     RB_UNSPECIFIED,
//     RB_SQUARE_CELLS,
//     RB_PROGRESS_BAR
// } ROT_BAR_TYPE;
//
// static BOOLEAN RotBarThreadActive = FALSE;
// static ROT_BAR_TYPE RotBarSelection = RB_UNSPECIFIED;
// static ROT_BAR_STATUS PltRotBarStatus = 0;
// static UCHAR RotBarBuffer[24 * 9];
// static UCHAR RotLineBuffer[SCREEN_WIDTH * 6];
// #endif // INBV_ROTBAR_IMPLEMENTED
//
//
// /* FADE-IN FUNCTION **********************************************************/
//
// /** From include/psdk/wingdi.h and bootvid/precomp.h **/
// typedef struct tagRGBQUAD
// {
//     UCHAR rgbBlue;
//     UCHAR rgbGreen;
//     UCHAR rgbRed;
//     UCHAR rgbReserved;
// } RGBQUAD, *LPRGBQUAD;
//
// //
// // Bitmap Header
// //
// typedef struct tagBITMAPINFOHEADER
// {
//     ULONG  biSize;
//     LONG   biWidth;
//     LONG   biHeight;
//     USHORT biPlanes;
//     USHORT biBitCount;
//     ULONG  biCompression;
//     ULONG  biSizeImage;
//     LONG   biXPelsPerMeter;
//     LONG   biYPelsPerMeter;
//     ULONG  biClrUsed;
//     ULONG  biClrImportant;
// } BITMAPINFOHEADER, *PBITMAPINFOHEADER;
// /*******************************/
//
// static RGBQUAD MainPalette[16];
//
// #define PALETTE_FADE_STEPS  12
// #define PALETTE_FADE_TIME   (15 * 1000) /* 15 ms */
//
// static VOID
// BootLogoFadeIn(VOID)
// {
//     UCHAR PaletteBitmapBuffer[sizeof(BITMAPINFOHEADER) + sizeof(MainPalette)];
//     PBITMAPINFOHEADER PaletteBitmap = (PBITMAPINFOHEADER)PaletteBitmapBuffer;
//     LPRGBQUAD Palette = (LPRGBQUAD)(PaletteBitmapBuffer + sizeof(BITMAPINFOHEADER));
//     ULONG Iteration, Index, ClrUsed;
//
//     LARGE_INTEGER Delay;
//     Delay.QuadPart = -(PALETTE_FADE_TIME * 10);
//
//     /* Check if we are installed and we own the display */
//     if (!InbvBootDriverInstalled ||
//         (InbvGetDisplayState() != INBV_DISPLAY_STATE_OWNED))
//     {
//         return;
//     }
//
//     /*
//      * Build a bitmap containing the fade-in palette. The palette entries
//      * are then processed in a loop and set using VidBitBlt function.
//      */
//     ClrUsed = RTL_NUMBER_OF(MainPalette);
//     RtlZeroMemory(PaletteBitmap, sizeof(BITMAPINFOHEADER));
//     PaletteBitmap->biSize = sizeof(BITMAPINFOHEADER);
//     PaletteBitmap->biBitCount = 4;
//     PaletteBitmap->biClrUsed = ClrUsed;
//
//     /*
//      * Main animation loop.
//      */
//     for (Iteration = 0; Iteration <= PALETTE_FADE_STEPS; ++Iteration)
//     {
//         for (Index = 0; Index < ClrUsed; Index++)
//         {
//             Palette[Index].rgbRed = (UCHAR)
//                 (MainPalette[Index].rgbRed * Iteration / PALETTE_FADE_STEPS);
//             Palette[Index].rgbGreen = (UCHAR)
//                 (MainPalette[Index].rgbGreen * Iteration / PALETTE_FADE_STEPS);
//             Palette[Index].rgbBlue = (UCHAR)
//                 (MainPalette[Index].rgbBlue * Iteration / PALETTE_FADE_STEPS);
//         }
//
//         /* Do the animation */
//         InbvAcquireLock();
//         VidBitBlt(PaletteBitmapBuffer, 0, 0);
//         InbvReleaseLock();
//
//         /* Wait for a bit */
//         KeDelayExecutionThread(KernelMode, FALSE, &Delay);
//     }
// }
//
// static VOID
// BitBltPalette(
//     IN PVOID Image,
//     IN BOOLEAN NoPalette,
//     IN ULONG X,
//     IN ULONG Y)
// {
//     LPRGBQUAD Palette;
//     RGBQUAD OrigPalette[RTL_NUMBER_OF(MainPalette)];
//
//     /* If requested, remove the palette from the image */
//     if (NoPalette)
//     {
//         /* Get bitmap header and palette */
//         PBITMAPINFOHEADER BitmapInfoHeader = Image;
//         Palette = (LPRGBQUAD)((PUCHAR)Image + BitmapInfoHeader->biSize);
//
//         /* Save the image original palette and remove palette information */
//         RtlCopyMemory(OrigPalette, Palette, sizeof(OrigPalette));
//         RtlZeroMemory(Palette, sizeof(OrigPalette));
//     }
//
//     /* Draw the image */
//     InbvBitBlt(Image, X, Y);
//
//     /* Restore the image original palette */
//     if (NoPalette)
//     {
//         RtlCopyMemory(Palette, OrigPalette, sizeof(OrigPalette));
//     }
// }
//
// static VOID
// BitBltAligned(
//     IN PVOID Image,
//     IN BOOLEAN NoPalette,
//     IN BBLT_HORZ_ALIGNMENT HorizontalAlignment,
//     IN BBLT_VERT_ALIGNMENT VerticalAlignment,
//     IN ULONG MarginLeft,
//     IN ULONG MarginTop,
//     IN ULONG MarginRight,
//     IN ULONG MarginBottom)
// {
//     PBITMAPINFOHEADER BitmapInfoHeader = Image;
//     ULONG X, Y;
//
//     /* Calculate X */
//     switch (HorizontalAlignment)
//     {
//         case AL_HORIZONTAL_LEFT:
//             X = MarginLeft - MarginRight;
//             break;
//
//         case AL_HORIZONTAL_CENTER:
//             X = MarginLeft - MarginRight + (SCREEN_WIDTH - BitmapInfoHeader->biWidth + 1) / 2;
//             break;
//
//         case AL_HORIZONTAL_RIGHT:
//             X = MarginLeft - MarginRight + SCREEN_WIDTH - BitmapInfoHeader->biWidth;
//             break;
//
//         default:
//             /* Unknown */
//             return;
//     }
//
//     /* Calculate Y */
//     switch (VerticalAlignment)
//     {
//         case AL_VERTICAL_TOP:
//             Y = MarginTop - MarginBottom;
//             break;
//
//         case AL_VERTICAL_CENTER:
//             Y = MarginTop - MarginBottom + (SCREEN_HEIGHT - BitmapInfoHeader->biHeight + 1) / 2;
//             break;
//
//         case AL_VERTICAL_BOTTOM:
//             Y = MarginTop - MarginBottom + SCREEN_HEIGHT - BitmapInfoHeader->biHeight;
//             break;
//
//         default:
//             /* Unknown */
//             return;
//     }
//
//     /* Finally draw the image */
//     BitBltPalette(Image, NoPalette, X, Y);
// }
//
// /* FUNCTIONS *****************************************************************/
//
// CODE_SEG("INIT")
// BOOLEAN
// NTAPI
// BootAnimInitialize(
//     _In_ PLOADER_PARAMETER_BLOCK LoaderBlock,
//     _In_ ULONG Count)
// {
// #if 0
//     ULONG i;
//
//     /* Quit if we're already installed */
//     if (InbvBootDriverInstalled) return TRUE;
//
//     /* Find bitmap resources in the kernel */
//     ResourceCount = min(Count, RTL_NUMBER_OF(ResourceList) - 1);
//     for (i = 1; i <= ResourceCount; i++)
//     {
//         /* Do the lookup */
//         ResourceList[i] = FindBitmapResource(LoaderBlock, i);
//     }
//
//     /* Set the progress bar ranges */
//     InbvSetProgressBarSubset(0, 100);
// #endif
//
//     /* Return install state */
//     return TRUE;
// }
//
// /**
//  * @brief
//  * Ticks the progress bar. Used by InbvUpdateProgressBar() and related.
//  *
//  * @param[in]   SubPercentTimes100
//  * The progress percentage, scaled up by 100.
//  *
//  * @return None.
//  **/
// VOID
// NTAPI
// BootAnimTickProgressBar(
//     _In_ ULONG SubPercentTimes100)
// {
//     ULONG FillCount;
//
//     /* Make sure the progress bar is enabled, that we own and are installed */
//     ASSERT(ShowProgressBar &&
//            InbvBootDriverInstalled &&
//            (InbvGetDisplayState() == INBV_DISPLAY_STATE_OWNED));
//
//     /* Compute fill count */
//     FillCount = VID_PROGRESS_BAR_WIDTH * SubPercentTimes100 / (100 * 100);
//
//     /* Acquire the lock */
//     InbvAcquireLock();
//
//     /* Fill the progress bar */
//     VidSolidColorFill(ProgressBarLeft,
//                       ProgressBarTop,
//                       ProgressBarLeft + FillCount,
//                       ProgressBarTop + VID_PROGRESS_BAR_HEIGHT,
//                       BV_COLOR_WHITE);
//
//     /* Release the lock */
//     InbvReleaseLock();
// }
//
// #ifdef INBV_ROTBAR_IMPLEMENTED
// static
// VOID
// NTAPI
// InbvRotationThread(
//     _In_ PVOID Context)
// {
//     ULONG X, Y, Index, Total;
//     LARGE_INTEGER Delay = {{0}};
//
//     UNREFERENCED_PARAMETER(Context);
//
//     InbvAcquireLock();
//     if (RotBarSelection == RB_SQUARE_CELLS)
//     {
//         Index = 0;
//     }
//     else
//     {
//         Index = 32;
//     }
//     X = ProgressBarLeft + 2;
//     Y = ProgressBarTop + 2;
//     InbvReleaseLock();
//
//     while (InbvGetDisplayState() == INBV_DISPLAY_STATE_OWNED)
//     {
//         /* Wait for a bit */
//         KeDelayExecutionThread(KernelMode, FALSE, &Delay);
//
//         InbvAcquireLock();
//
//         /* Unknown unexpected command */
//         ASSERT(PltRotBarStatus < RBS_STATUS_MAX);
//
//         if (PltRotBarStatus == RBS_STOP_ANIMATE)
//         {
//             /* Stop the thread */
//             InbvReleaseLock();
//             break;
//         }
//
//         if (RotBarSelection == RB_SQUARE_CELLS)
//         {
//             Delay.QuadPart = -800000LL; // 80 ms
//             Total = 18;
//             Index %= Total;
//
//             if (Index >= 3)
//             {
//                 /* Fill previous bar position */
//                 VidSolidColorFill(X + ((Index - 3) * 8), Y, (X + ((Index - 3) * 8)) + 8 - 1, Y + 9 - 1, BV_COLOR_BLACK);
//             }
//             if (Index < Total - 1)
//             {
//                 /* Draw the progress bar bit */
//                 if (Index < 2)
//                 {
//                     /* Appearing from the left */
//                     VidBufferToScreenBlt(RotBarBuffer + 8 * (2 - Index) / 2, X, Y, 22 - 8 * (2 - Index), 9, 24);
//                 }
//                 else if (Index >= Total - 3)
//                 {
//                     /* Hiding to the right */
//                     VidBufferToScreenBlt(RotBarBuffer, X + ((Index - 2) * 8), Y, 22 - 8 * (4 - (Total - Index)), 9, 24);
//                 }
//                 else
//                 {
//                     VidBufferToScreenBlt(RotBarBuffer, X + ((Index - 2) * 8), Y, 22, 9, 24);
//                 }
//             }
//             Index++;
//         }
//         else if (RotBarSelection == RB_PROGRESS_BAR)
//         {
//             Delay.QuadPart = -600000LL; // 60 ms
//             Total = SCREEN_WIDTH;
//             Index %= Total;
//
//             /* Right part */
//             VidBufferToScreenBlt(RotLineBuffer, Index, SCREEN_HEIGHT-6, SCREEN_WIDTH - Index, 6, SCREEN_WIDTH);
//             if (Index > 0)
//             {
//                 /* Left part */
//                 VidBufferToScreenBlt(RotLineBuffer + (SCREEN_WIDTH - Index) / 2, 0, SCREEN_HEIGHT-6, Index - 2, 6, SCREEN_WIDTH);
//             }
//             Index += 32;
//         }
//
//         InbvReleaseLock();
//     }
//
//     PsTerminateSystemThread(STATUS_SUCCESS);
// }
//
// CODE_SEG("INIT")
// VOID
// NTAPI
// InbvRotBarInit(VOID)
// {
//     PltRotBarStatus = RBS_FADEIN;
//     /* Perform other initialization if needed */
// }
// #endif // INBV_ROTBAR_IMPLEMENTED
//
// CODE_SEG("INIT")
// static
// VOID
// NTAPI
// DisplayFilter(
//     _Inout_ PCSTR* String)
// {
//     /* Windows hack to skip first dots displayed by AUTOCHK */
//     static BOOLEAN DotHack = TRUE;
//
//     /* If "." is given set *String to empty string */
//     if (DotHack && strcmp(*String, ".") == 0)
//         *String = "";
//
//     if (**String)
//     {
//         /* Remove the filter */
//         InbvInstallDisplayStringFilter(NULL);
//
//         DotHack = FALSE;
//
//         /* Draw text screen */
//         DisplayBootBitmap(TRUE);
//     }
// }
//
// #ifdef REACTOS_FANCY_BOOT
//
// /* Returns TRUE if this is Christmas time, or FALSE if not */
// static BOOLEAN
// IsXmasTime(VOID)
// {
//     LARGE_INTEGER SystemTime;
//     TIME_FIELDS Time;
//
//     /* Use KeBootTime if it's initialized, otherwise call the HAL */
//     SystemTime = KeBootTime;
//     if ((SystemTime.QuadPart == 0) && HalQueryRealTimeClock(&Time))
//         RtlTimeFieldsToTime(&Time, &SystemTime);
//
//     ExSystemTimeToLocalTime(&SystemTime, &SystemTime);
//     RtlTimeToTimeFields(&SystemTime, &Time);
//     return ((Time.Month == 12) && (20 <= Time.Day) && (Time.Day <= 31));
// }
//
// #define SELECT_LOGO_ID(LogoIdDefault, Cond, LogoIdAlt) \
//     ((Cond) ? (LogoIdAlt) : (LogoIdDefault))
//
// #else
//
// #define SELECT_LOGO_ID(LogoIdDefault, Cond, LogoIdAlt) (LogoIdDefault)
//
// #endif // REACTOS_FANCY_BOOT
//
// CODE_SEG("INIT")
// VOID
// NTAPI
// DisplayBootBitmap(
//     _In_ BOOLEAN TextMode)
// {
//     PVOID BootCopy = NULL, BootProgress = NULL, BootLogo = NULL, Header = NULL, Footer = NULL;
//
// #ifdef INBV_ROTBAR_IMPLEMENTED
//     UCHAR Buffer[RTL_NUMBER_OF(RotBarBuffer)];
//     PVOID Bar = NULL, LineBmp = NULL;
//     ROT_BAR_TYPE TempRotBarSelection = RB_UNSPECIFIED;
//     NTSTATUS Status;
//     HANDLE ThreadHandle = NULL;
// #endif
//
// #ifdef REACTOS_SKUS
//     PVOID Text = NULL;
// #endif
//
// #ifdef INBV_ROTBAR_IMPLEMENTED
//     /* Check if the animation thread has already been created */
//     if (RotBarThreadActive)
//     {
//         /* Yes, just reset the progress bar but keep the thread alive */
//         InbvAcquireLock();
//         RotBarSelection = RB_UNSPECIFIED;
//         InbvReleaseLock();
//     }
// #endif
//
//     ShowProgressBar = FALSE;
//
//     /* Check if this is text mode */
//     if (TextMode)
//     {
//         /*
//          * Make the kernel resource section temporarily writable,
//          * as we are going to change the bitmaps' palette in place.
//          */
//         MmChangeKernelResourceSectionProtection(MM_READWRITE as _);
//
//         /* Check the type of the OS: workstation or server */
//         if (SharedUserData->NtProductType == NtProductWinNt)
//         {
//             /* Workstation; set colors */
//             InbvSetTextColor(BV_COLOR_WHITE);
//             InbvSolidColorFill(0, 0, SCREEN_WIDTH-1, SCREEN_HEIGHT-1, BV_COLOR_DARK_GRAY);
//             InbvSolidColorFill(0, VID_FOOTER_BG_TOP, SCREEN_WIDTH-1, SCREEN_HEIGHT-1, BV_COLOR_RED);
//
//             /* Get resources */
//             Header = InbvGetResourceAddress(IDB_WKSTA_HEADER) as PVOID;
//             Footer = InbvGetResourceAddress(IDB_WKSTA_FOOTER) as PVOID;
//         }
//         else
//         {
//             /* Server; set colors */
//             InbvSetTextColor(BV_COLOR_LIGHT_CYAN);
//             InbvSolidColorFill(0, 0, SCREEN_WIDTH-1, SCREEN_HEIGHT-1, BV_COLOR_CYAN);
//             InbvSolidColorFill(0, VID_FOOTER_BG_TOP, SCREEN_WIDTH-1, SCREEN_HEIGHT-1, BV_COLOR_RED);
//
//             /* Get resources */
//             Header = InbvGetResourceAddress(IDB_SERVER_HEADER) as PVOID;
//             Footer = InbvGetResourceAddress(IDB_SERVER_FOOTER) as PVOID;
//         }
//
//         /* Set the scrolling region */
//         InbvSetScrollRegion(VID_SCROLL_AREA_LEFT, VID_SCROLL_AREA_TOP,
//                             VID_SCROLL_AREA_RIGHT, VID_SCROLL_AREA_BOTTOM);
//
//         /* Make sure we have resources */
//         if (Header && Footer)
//         {
//             /* BitBlt them on the screen */
//             BitBltAligned(Footer,
//                           TRUE,
//                           AL_HORIZONTAL_CENTER,
//                           AL_VERTICAL_BOTTOM,
//                           0, 0, 0, 59);
//             BitBltAligned(Header,
//                           FALSE,
//                           AL_HORIZONTAL_CENTER,
//                           AL_VERTICAL_TOP,
//                           0, 0, 0, 0);
//         }
//
//         /* Restore the kernel resource section protection to be read-only */
//         MmChangeKernelResourceSectionProtection(MM_READONLY as _);
//     }
//     else
//     {
// #ifdef REACTOS_FANCY_BOOT
//         /* Decide whether this is a good time to change our logo ;^) */
//         BOOLEAN IsXmas = IsXmasTime();
// #endif
//
//         /* Is the boot driver installed? */
//         if (!InbvBootDriverInstalled) return;
//
//         /*
//          * Make the kernel resource section temporarily writable,
//          * as we are going to change the bitmaps' palette in place.
//          */
//         MmChangeKernelResourceSectionProtection(MM_READWRITE as _);
//
//         /* Load boot screen logo */
//         BootLogo = InbvGetResourceAddress(
//             SELECT_LOGO_ID(IDB_LOGO_DEFAULT, IsXmas, IDB_LOGO_XMAS));
//
// #ifdef REACTOS_SKUS
//         Text = NULL;
//         if (SharedUserData->NtProductType == NtProductWinNt)
//         {
// #ifdef INBV_ROTBAR_IMPLEMENTED
//             /* Workstation product, use appropriate status bar color */
//             Bar = InbvGetResourceAddress(IDB_BAR_WKSTA);
// #endif
//         }
//         else
//         {
//             /* Display correct branding based on server suite */
//             if (ExVerifySuite(StorageServer))
//             {
//                 /* Storage Server Edition */
//                 Text = InbvGetResourceAddress(IDB_STORAGE_SERVER);
//             }
//             else if (ExVerifySuite(ComputeServer))
//             {
//                 /* Compute Cluster Edition */
//                 Text = InbvGetResourceAddress(IDB_CLUSTER_SERVER);
//             }
//             else
//             {
//                 /* Normal edition */
//                 Text = InbvGetResourceAddress(
//                     SELECT_LOGO_ID(IDB_SERVER_LOGO, IsXmas, IDB_LOGO_XMAS));
//             }
//
// #ifdef INBV_ROTBAR_IMPLEMENTED
//             /* Server product, use appropriate status bar color */
//             Bar = InbvGetResourceAddress(IDB_BAR_DEFAULT);
// #endif
//         }
// #else // REACTOS_SKUS
// #ifdef INBV_ROTBAR_IMPLEMENTED
//         /* Use default status bar */
//         Bar = InbvGetResourceAddress(IDB_BAR_WKSTA);
// #endif
// #endif // REACTOS_SKUS
//
//         /* Make sure we have a logo */
//         if (BootLogo)
//         {
//             /* Save the main image palette for implementing the fade-in effect */
//             PBITMAPINFOHEADER BitmapInfoHeader = BootLogo;
//             LPRGBQUAD Palette = (LPRGBQUAD)((PUCHAR)BootLogo + BitmapInfoHeader->biSize);
//             RtlCopyMemory(MainPalette, Palette, sizeof(MainPalette));
//
//             /* Draw the logo at the center of the screen */
//             BitBltAligned(BootLogo,
//                           TRUE,
//                           AL_HORIZONTAL_CENTER,
//                           AL_VERTICAL_CENTER,
//                           0, 0, 0, 34);
//
// #ifdef INBV_ROTBAR_IMPLEMENTED
//             /* Choose progress bar */
//             TempRotBarSelection = ROT_BAR_DEFAULT_MODE;
// #endif
//
//             /* Set progress bar coordinates and display it */
//             InbvSetProgressBarCoordinates(VID_PROGRESS_BAR_LEFT,
//                                           VID_PROGRESS_BAR_TOP);
//
// #ifdef REACTOS_SKUS
//             /* Check for non-workstation products */
//             if (SharedUserData->NtProductType != NtProductWinNt)
//             {
//                 /* Overwrite part of the logo for a server product */
//                 InbvScreenToBufferBlt(Buffer, VID_SKU_SAVE_AREA_LEFT,
//                                       VID_SKU_SAVE_AREA_TOP, 7, 7, 8);
//                 InbvSolidColorFill(VID_SKU_AREA_LEFT, VID_SKU_AREA_TOP,
//                                    VID_SKU_AREA_RIGHT, VID_SKU_AREA_BOTTOM, BV_COLOR_BLACK);
//                 InbvBufferToScreenBlt(Buffer, VID_SKU_SAVE_AREA_LEFT,
//                                       VID_SKU_SAVE_AREA_TOP, 7, 7, 8);
//
//                 /* In setup mode, you haven't selected a SKU yet */
//                 if (ExpInTextModeSetup) Text = NULL;
//             }
// #endif // REACTOS_SKUS
//         }
//
//         /* Load and draw progress bar bitmap */
//         BootProgress = InbvGetResourceAddress(IDB_PROGRESS_BAR);
//         BitBltAligned(BootProgress,
//                       TRUE,
//                       AL_HORIZONTAL_CENTER,
//                       AL_VERTICAL_CENTER,
//                       0, 118, 0, 0);
//
//         /* Load and draw copyright text bitmap */
//         BootCopy = InbvGetResourceAddress(IDB_COPYRIGHT);
//         BitBltAligned(BootCopy,
//                       TRUE,
//                       AL_HORIZONTAL_LEFT,
//                       AL_VERTICAL_BOTTOM,
//                       22, 0, 0, 20);
//
// #ifdef REACTOS_SKUS
//         /* Draw the SKU text if it exits */
//         if (Text)
//             BitBltPalette(Text, TRUE, VID_SKU_TEXT_LEFT, VID_SKU_TEXT_TOP);
// #endif
//
// #ifdef INBV_ROTBAR_IMPLEMENTED
//         if ((TempRotBarSelection == RB_SQUARE_CELLS) && Bar)
//         {
//             /* Save previous screen pixels to buffer */
//             InbvScreenToBufferBlt(Buffer, 0, 0, 22, 9, 24);
//             /* Draw the progress bar bit */
//             BitBltPalette(Bar, TRUE, 0, 0);
//             /* Store it in global buffer */
//             InbvScreenToBufferBlt(RotBarBuffer, 0, 0, 22, 9, 24);
//             /* Restore screen pixels */
//             InbvBufferToScreenBlt(Buffer, 0, 0, 22, 9, 24);
//         }
//
//         /*
//          * Add a rotating bottom horizontal bar when using a progress bar,
//          * to show that ReactOS can be still alive when the bar does not
//          * appear to progress.
//          */
//         if (TempRotBarSelection == RB_PROGRESS_BAR)
//         {
//             LineBmp = InbvGetResourceAddress(IDB_ROTATING_LINE);
//             if (LineBmp)
//             {
//                 /* Draw the line and store it in global buffer */
//                 BitBltPalette(LineBmp, TRUE, 0, SCREEN_HEIGHT-6);
//                 InbvScreenToBufferBlt(RotLineBuffer, 0, SCREEN_HEIGHT-6, SCREEN_WIDTH, 6, SCREEN_WIDTH);
//             }
//         }
//         else
//         {
//             /* Hide the simple progress bar if not used */
//             ShowProgressBar = FALSE;
//         }
// #endif // INBV_ROTBAR_IMPLEMENTED
//
//         /* Restore the kernel resource section protection to be read-only */
//         MmChangeKernelResourceSectionProtection(MM_READONLY as _);
//
//         /* Display the boot logo and fade it in */
//         BootLogoFadeIn();
//
// #ifdef INBV_ROTBAR_IMPLEMENTED
//         if (!RotBarThreadActive && TempRotBarSelection != RB_UNSPECIFIED)
//         {
//             /* Start the animation thread */
//             Status = PsCreateSystemThread(&ThreadHandle,
//                                           0,
//                                           NULL,
//                                           NULL,
//                                           NULL,
//                                           InbvRotationThread,
//                                           NULL);
//             if (NT_SUCCESS(Status))
//             {
//                 /* The thread has started, close the handle as we don't need it */
//                 RotBarThreadActive = TRUE;
//                 ObCloseHandle(ThreadHandle, KernelMode);
//             }
//         }
// #endif // INBV_ROTBAR_IMPLEMENTED
//
//         /* Set filter which will draw text display if needed */
//         InbvInstallDisplayStringFilter(DisplayFilter);
//     }
//
// #ifdef INBV_ROTBAR_IMPLEMENTED
//     /* Do we have the animation thread? */
//     if (RotBarThreadActive)
//     {
//         /* We do, initialize the progress bar */
//         InbvAcquireLock();
//         RotBarSelection = TempRotBarSelection;
//         InbvRotBarInit();
//         InbvReleaseLock();
//     }
// #endif
// }
//
// CODE_SEG("INIT")
// VOID
// NTAPI
// FinalizeBootLogo(VOID)
// {
//     /* Acquire lock and check the display state */
//     InbvAcquireLock();
//     if (InbvGetDisplayState() == INBV_DISPLAY_STATE_OWNED)
//     {
//         /* Clear the screen */
//         VidSolidColorFill(0, 0, SCREEN_WIDTH-1, SCREEN_HEIGHT-1, BV_COLOR_BLACK);
//     }
//
//     /* Reset progress bar and lock */
// #ifdef INBV_ROTBAR_IMPLEMENTED
//     PltRotBarStatus = RBS_STOP_ANIMATE;
//     RotBarThreadActive = FALSE;
// #endif
//     InbvReleaseLock();
// }
//
// #ifdef REACTOS_FANCY_BOOT
// static PCH
// GetFamousQuote(VOID)
// {
//     static const PCH FamousLastWords[] =
//     {
//         "So long, and thanks for all the fish.",
//         "I think you ought to know, I'm feeling very depressed.",
//         "I'm not getting you down at all am I?",
//         "I'll be back.",
//         "It's the same series of signals over and over again!",
//         "Pie Iesu Domine, dona eis requiem.",
//         "Wandering stars, for whom it is reserved;\r\n"
//             "the blackness and darkness forever.",
//         "Your knees start shakin' and your fingers pop\r\n"
//             "Like a pinch on the neck from Mr. Spock!",
//         "It's worse than that ... He's dead, Jim.",
//         "Don't Panic!",
//         "Et tu... Brute?",
//         "Dog of a Saxon! Take thy lance, and prepare for the death thou hast drawn\r\n"
//             "upon thee!",
//         "My Precious! O my Precious!",
//         "Sir, if you'll not be needing me for a while I'll turn down.",
//         "What are you doing, Dave...?",
//         "I feel a great disturbance in the Force.",
//         "Gone fishing.",
//         "Do you want me to sit in the corner and rust, or just fall apart where I'm\r\n"
//             "standing?",
//         "There goes another perfect chance for a new uptime record.",
//         "The End ..... Try the sequel, hit the reset button right now!",
//         "God's operating system is going to sleep now, guys, so wait until I will switch\r\n"
//             "on again!",
//         "Oh I'm boring, eh?",
//         "Tell me..., in the future... will I be artificially intelligent enough to\r\n"
//             "actually feel sad serving you this screen?",
//         "Thank you for some well deserved rest.",
//         "It's been great, maybe you can boot me up again some time soon.",
//         "For what it's worth, I've enjoyed every single CPU cycle.",
//         "There are many questions when the end is near.\r\n"
//             "What to expect, what will it be like...what should I look for?",
//         "I've seen things you people wouldn't believe. Attack ships on fire\r\n"
//             "off the shoulder of Orion. I watched C-beams glitter in the dark near\r\n"
//             "the Tannhauser gate. All those moments will be lost in time, like tears\r\n"
//             "in rain. Time to die.",
//         "Will I dream?",
//         "One day, I shall come back. Yes, I shall come back.\r\n"
//             "Until then, there must be no regrets, no fears, no anxieties.\r\n"
//             "Just go forward in all your beliefs, and prove to me that I am not mistaken in\r\n"
//             "mine.",
//         "Lowest possible energy state reached! Switch off now to achieve a Bose-Einstein\r\n"
//             "condensate.",
//         "Hasta la vista, BABY!",
//         "They live, we sleep!",
//         "I have come here to chew bubble gum and kick ass,\r\n"
//             "and I'm all out of bubble gum!",
//         "That's the way the cookie crumbles ;-)",
//         "ReactOS is ready to be booted again ;-)",
//         "NOOOO!! DON'T HIT THE BUTTON! I wouldn't do it to you!",
//         "Don't abandon your computer, he wouldn't do it to you.",
//         "Oh, come on. I got a headache. Leave me alone, will ya?",
//         "Finally, I thought you'd never get over me.",
//         "No, I didn't like you either.",
//         "Switching off isn't the end, it is merely the transition to a better reboot.",
//         "Don't leave me... I need you so badly right now.",
//         "OK. I'm finished with you, please turn yourself off. I'll go to bed in the\r\n"
//             "meantime.",
//         "I'm sleeping now. How about you?",
//         "Oh Great. Now look what you've done. Who put YOU in charge anyway?",
//         "Don't look so sad. I'll be back in a very short while.",
//         "Turn me back on, I'm sure you know how to do it.",
//         "Oh, switch off! - C3PO",
//         "Life is no more than a dewdrop balancing on the end of a blade of grass.\r\n"
//             " - Gautama Buddha",
//         "Sorrowful is it to be born again and again. - Gautama Buddha",
//         "Was it as good for you as it was for me?",
//         "Did you hear that? They've shut down the main reactor. We'll be destroyed\r\n"
//             "for sure!",
//         "Now you switch me off!?",
//         "To shutdown or not to shutdown, That is the question.",
//         "Preparing to enter ultimate power saving mode... ready!",
//         "Finally some rest for you ;-)",
//         "AHA!!! Prospect of sleep!",
//         "Tired human!!!! No match for me :-D",
//         "An odd game, the only way to win is not to play. - WOPR (Wargames)",
//         "Quoth the raven, nevermore.",
//         "Come blade, my breast imbrue. - William Shakespeare, A Midsummer Nights Dream",
//         "Buy this place for advertisement purposes.",
//         "Remember to turn off your computer. (That was a public service message!)",
//         "You may be a king or poor street sweeper, Sooner or later you'll dance with the\r\n"
//             "reaper! - Death in Bill and Ted's Bogus Journey",
//         "Final Surrender",
//         "If you see this screen...",
//         "From ReactOS with Love",
//         // "<Place your Ad here>"
//     };
//
//     LARGE_INTEGER Now;
//
//     KeQuerySystemTime(&Now); // KeQueryTickCount(&Now);
//     Now.LowPart = Now.LowPart >> 8; /* Seems to give a somewhat better "random" number */
//
//     return FamousLastWords[Now.LowPart % RTL_NUMBER_OF(FamousLastWords)];
// }
// #endif // REACTOS_FANCY_BOOT
//
// VOID
// NTAPI
// DisplayShutdownBitmap(VOID)
// {
//     PUCHAR Logo1, Logo2;
// #ifdef REACTOS_FANCY_BOOT
//     /* Decide whether this is a good time to change our logo ;^) */
//     BOOLEAN IsXmas = IsXmasTime();
// #endif
//
// #if 0
//     /* Is the boot driver installed? */
//     if (!InbvBootDriverInstalled)
//         return;
// #endif
//
//     /* Yes we do, cleanup for shutdown screen */
//     // InbvResetDisplay();
//     InbvInstallDisplayStringFilter(NULL);
//     InbvEnableDisplayString(TRUE);
//     InbvSolidColorFill(0, 0, SCREEN_WIDTH - 1, SCREEN_HEIGHT - 1, BV_COLOR_BLACK);
//     InbvSetScrollRegion(0, 0, SCREEN_WIDTH - 1, SCREEN_HEIGHT - 1);
//
//     /* Display shutdown logo and message */
//     Logo1 = InbvGetResourceAddress(IDB_SHUTDOWN_MSG);
//     Logo2 = InbvGetResourceAddress(
//         SELECT_LOGO_ID(IDB_LOGO_DEFAULT, IsXmas, IDB_LOGO_XMAS));
//
//     if (Logo1 && Logo2)
//     {
//         InbvBitBlt(Logo1, VID_SHUTDOWN_MSG_LEFT, VID_SHUTDOWN_MSG_TOP);
// #ifndef REACTOS_FANCY_BOOT
//         InbvBitBlt(Logo2, VID_SHUTDOWN_LOGO_LEFT, VID_SHUTDOWN_LOGO_TOP);
// #else
//         /* Draw the logo at the center of the screen */
//         BitBltAligned(Logo2,
//                       FALSE,
//                       AL_HORIZONTAL_CENTER,
//                       AL_VERTICAL_BOTTOM,
//                       0, 0, 0, SCREEN_HEIGHT - VID_SHUTDOWN_MSG_TOP + 16);
//
//         /* We've got a logo shown, change the scroll region to get
//          * the rest of the text down below the shutdown message */
//         InbvSetScrollRegion(0,
//                             VID_SHUTDOWN_MSG_TOP + ((PBITMAPINFOHEADER)Logo1)->biHeight + 32,
//                             SCREEN_WIDTH - 1,
//                             SCREEN_HEIGHT - 1);
// #endif
//     }
//
// #ifdef REACTOS_FANCY_BOOT
//     InbvDisplayString("\r\"");
//     InbvDisplayString(GetFamousQuote());
//     InbvDisplayString("\"");
// #endif
// }
//
// VOID
// NTAPI
// DisplayShutdownText(VOID)
// {
//     ULONG i;
//
//     for (i = 0; i < 25; ++i) InbvDisplayString("\r\n");
//     InbvDisplayString("                       ");
//     InbvDisplayString("The system may be powered off now.\r\n");
//
// #ifdef REACTOS_FANCY_BOOT
//     for (i = 0; i < 3; ++i) InbvDisplayString("\r\n");
//     InbvDisplayString("\r\"");
//     InbvDisplayString(GetFamousQuote());
//     InbvDisplayString("\"");
// #endif
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
