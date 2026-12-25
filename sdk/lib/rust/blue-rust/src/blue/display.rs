//! What the text screen is shown on: the framebuffer the loader left the machine in, or VGA
//! text memory where it left it in text mode. Not in the C, which knew only the latter.
//!
//! The cells live in ordinary memory (`DEVICE_EXTENSION.VideoMemory`), where every console call
//! changes them. [`show`] brings the display up to date, touching only the cells that changed.

use crate::prelude::*;
use bootfb_rust::BootFramebuffer;
use core::sync::atomic::{AtomicBool, Ordering};
use ntkrnl_sys::constants::OBJ_CASE_INSENSITIVE;
use ntkrnl_sys::ddk::{
    InbvDisplayString, MmMapIoSpace, MmUnmapIoSpace, ZwClose, ZwOpenDirectoryObject,
    PHYSICAL_ADDRESS,
};
use textscreen_rust::{Cursor, Font, Mode, Painter, Screen, Unusable, FONT_437, NOT_SHOWN};

pub const COLUMNS: usize = 80;
pub const ROWS: usize = 50;
const CELLS: usize = COLUMNS * ROWS;

const TOO_SMALL: &[u8] = b"This display is too small for text: it needs 640 x 400 pixels.";

enum Output {
    /// Nothing can show the text; console calls still work, so an unattended setup goes on.
    None,
    Framebuffer(Painter),
    #[cfg(not(target_arch = "aarch64"))]
    TextMemory(*mut u16),
}

struct Display {
    output: Output,
    /// The mapping behind `output`.
    mapping: PVOID,
    mapped: SIZE_T,
    /// What each cell of the display shows.
    shown: [u32; CELLS],
}

/// Written only with the driver's lock held (blue.rs, `Exclusive`).
static mut DISPLAY: Display = Display {
    output: Output::None,
    mapping: NULL,
    mapped: 0,
    shown: [NOT_SHOWN; CELLS],
};

/// Whether we may draw. Cleared at any IRQL, also by a bugcheck on another processor while
/// `show` runs: it looks before every cell, and nobody waits for it.
static OURS: AtomicBool = AtomicBool::new(false);

unsafe fn map(physical: u64, size: usize, cache: MEMORY_CACHING_TYPE) -> *mut u8 {
    let mut address: PHYSICAL_ADDRESS = core::mem::zeroed();
    address.QuadPart = physical as _;
    MmMapIoSpace(address, size as _, cache).cast()
}

/// Whether win32k has the display: text would go over its desktop. It creates this directory
/// when it starts. (The display driver itself is no sign: it starts during text setup too.)
pub unsafe fn is_win32k_running() -> bool {
    static DIRECTORY: [u16; 24] = {
        let ascii = b"\\Windows\\WindowStations\0";
        let mut wide = [0u16; 24];
        let mut i = 0;
        while i < wide.len() {
            wide[i] = ascii[i] as u16;
            i += 1;
        }
        wide
    };
    let mut name = RTL_CONSTANT_STRING!(DIRECTORY.as_ptr());
    let mut attributes: _OBJECT_ATTRIBUTES =
        RTL_CONSTANT_OBJECT_ATTRIBUTES!(&raw mut name, OBJ_KERNEL_HANDLE | OBJ_CASE_INSENSITIVE);
    let mut directory: HANDLE = NULL;
    if !NT_SUCCESS(ZwOpenDirectoryObject(
        &mut directory,
        DIRECTORY_QUERY,
        &mut attributes,
    )) {
        return false;
    }
    ZwClose(directory);
    true
}

/// Finds the display and maps it. True if that is VGA text memory, whose mode has to be set.
pub unsafe fn open() -> bool {
    close();
    let display = &mut *addr_of_mut!(DISPLAY);
    match bootfb_rust::find() {
        Some(found) => open_framebuffer(display, found),
        #[cfg(not(target_arch = "aarch64"))]
        None => {
            // The loader describes no framebuffer when it leaves the machine in text mode.
            let memory = map(VIDMEM_BASE as u64, CELLS * 2, MmNonCached);
            if !memory.is_null() {
                display.output = Output::TextMemory(memory.cast());
                display.mapping = memory.cast();
                display.mapped = (CELLS * 2) as _;
                return true;
            }
            DPRINT1!("[BLUE] cannot map the text memory\n");
        }
        #[cfg(target_arch = "aarch64")]
        None => refuse(c"the loader left no framebuffer"),
    }
    false
}

unsafe fn open_framebuffer(display: &mut Display, found: BootFramebuffer) {
    let mode = Mode {
        width: found.width as usize,
        height: found.height as usize,
        stride: found.stride as usize,
        bits_per_pixel: found.bits_per_pixel,
        red: found.red,
        green: found.green,
        blue: found.blue,
    };
    // Map the picture only: the rest of the video memory can be hundreds of megabytes.
    let size = mode
        .stride
        .saturating_mul(mode.height)
        .saturating_mul(4)
        .min(found.size as usize);
    let page = found.physical & !(PAGE_SIZE as u64 - 1);
    let inside = (found.physical - page) as usize;
    // Write-combined, as bootvid maps it: x86 allows one memory type per page.
    let mut mapping = map(page, inside + size, _MEMORY_CACHING_TYPE_MmWriteCombined);
    if mapping.is_null() {
        mapping = map(page, inside + size, MmNonCached);
    }
    if mapping.is_null() {
        return refuse(c"cannot map the framebuffer");
    }
    display.mapping = mapping.cast();
    display.mapped = (inside + size) as _;
    let memory = mapping.add(inside);
    match Painter::new(memory, size, mode, (COLUMNS, ROWS)) {
        Ok(painter) => {
            DPRINT1!(
                "[BLUE] text on the %lux%lu framebuffer, %lu times enlarged\n",
                found.width,
                found.height,
                painter.scale() as ULONG,
            );
            display.output = Output::Framebuffer(painter);
        }
        Err(Unusable::Size) => {
            refuse(c"the framebuffer is smaller than 640x400");
            say_too_small(memory, size, mode);
        }
        Err(Unusable::Format) => refuse(c"the framebuffer's pixels are not 32-bit RGB or BGR"),
        Err(Unusable::Memory) => refuse(c"the framebuffer's memory is shorter than its picture"),
    }
}

/// Says why the text can't be seen, on the debug port and, if bootvid can draw, on the display.
unsafe fn refuse(why: &core::ffi::CStr) {
    DPRINT1!("[BLUE] NO TEXT ON THIS DISPLAY: %s\n", why.as_ptr());
    InbvDisplayString(c"\r\nSetup's text cannot be shown on this display: ".as_ptr() as _);
    InbvDisplayString(why.as_ptr() as _);
    InbvDisplayString(c"\r\n".as_ptr() as _);
}

/// One message, wrapped to the display, where a whole page would be cut off.
unsafe fn say_too_small(memory: *mut u8, size: usize, mode: Mode) {
    let columns = (mode.width / 8).clamp(1, TOO_SMALL.len());
    let rows = TOO_SMALL.len().div_ceil(columns);
    let Ok(painter) = Painter::new(memory, size, mode, (columns, rows)) else {
        return;
    };
    let mut cells = [0u8; TOO_SMALL.len() * 2 * 2];
    let mut shown = [NOT_SHOWN; TOO_SMALL.len() * 2];
    for (i, cell) in cells.chunks_exact_mut(2).enumerate() {
        cell[0] = TOO_SMALL.get(i).copied().unwrap_or(b' ');
        cell[1] = 0x0F;
    }
    if let Some(screen) = Screen::new(cells.as_mut_ptr(), cells.len(), columns, rows) {
        painter.clear(&mut shown);
        painter.show(&screen, &mut shown, &FONT_437, None, || true);
    }
}

pub unsafe fn close() {
    OURS.store(false, Ordering::Release);
    let display = &mut *addr_of_mut!(DISPLAY);
    display.output = Output::None;
    if !display.mapping.is_null() {
        MmUnmapIoSpace(display.mapping, display.mapped);
        display.mapping = NULL;
    }
}

/// The display is somebody else's from now on. Callable at any IRQL, without the lock.
pub fn lose() {
    OURS.store(false, Ordering::Release);
}

/// The display is ours again, whatever is on it: the next `show` draws every cell.
pub unsafe fn regain() {
    let display = &mut *addr_of_mut!(DISPLAY);
    display.shown.fill(NOT_SHOWN);
    OURS.store(true, Ordering::Release);
    if let Output::Framebuffer(painter) = &display.output {
        painter.clear(&mut display.shown);
    }
}

/// Another font: every character looks different.
pub unsafe fn font_changed() {
    (*addr_of_mut!(DISPLAY)).shown.fill(NOT_SHOWN);
}

/// Whether the adapter is in VGA text mode, with its own cursor and font.
pub unsafe fn is_text_mode() -> bool {
    #[cfg(not(target_arch = "aarch64"))]
    return matches!((*addr_of!(DISPLAY)).output, Output::TextMemory(_));
    #[cfg(target_arch = "aarch64")]
    false
}

/// Shows the cells that changed since the last call. `font` is null for code page 437.
pub unsafe fn show(screen: &Screen, font: *const u8, cursor: Option<Cursor>) {
    let Display { output, shown, .. } = &mut *addr_of_mut!(DISPLAY);
    match output {
        Output::None => {}
        Output::Framebuffer(painter) => {
            let font = if font.is_null() {
                &FONT_437
            } else {
                &*font.cast::<Font>()
            };
            painter.show(screen, shown, font, cursor, || OURS.load(Ordering::Acquire));
        }
        #[cfg(not(target_arch = "aarch64"))]
        Output::TextMemory(memory) => {
            for (i, shown) in shown.iter_mut().enumerate().take(screen.cells()) {
                let cell = screen.cell_at(i);
                if *shown != cell as u32 && OURS.load(Ordering::Acquire) {
                    *shown = cell as u32;
                    memory.add(i).write_volatile(cell);
                }
            }
        }
    }
}
