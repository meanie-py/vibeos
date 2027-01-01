#![allow(non_snake_case, non_upper_case_globals)]
use win32k_sys::win32k::*;
use ntkrnl_sys::ddk::{PsGetCurrentThreadWin32Thread, ExAllocatePoolWithTag, ExFreePoolWithTag};
// NtCurrentTeb is a FORCEINLINE per-arch TIB read (no kernel symbol) — use the intrinsic.
use ntkrnl_sys::inline::ke::NtCurrentTeb;
use ntkrnl_sys::ob::ObDereferenceObject;
use ntkrnl_sys::rtl::RtlCopyMemory;
use ntkrnl_sys::base::{NT_SUCCESS, STATUS_SUCCESS};
use ntkrnl_sys::constants::STATUS_INVALID_HANDLE;
use crate::bitmaps::is_dib_section;
use crate::msgqueue::MsqNotifyFromExitingThread;

// Not in ntkrnl_sys::base; declared per-file, as the rest of the crate does.
const STATUS_ACCESS_VIOLATION: i32 = 0xC0000005_u32 as i32;

// USERTAG_CLIPBOARD: C `'bcsU'` = ('b'<<24)|('c'<<16)|('s'<<8)|'U' = 0x62637355,
// stored little-endian = bytes "Uscb".
const USERTAG_CLIPBOARD: u32 = u32::from_le_bytes(*b"Uscb");

extern "C" {
    fn memcpy(dest: PVOID, src: PVOID, n: usize) -> PVOID;
}

// UserHMGetHandle(obj) = obj->head.h (object handle at offset 0). FORCEINLINE
// macro, no kernel symbol — reimplement inline (matches desktop.rs/winsta.rs).
#[inline(always)]
unsafe fn UserHMGetHandle<T>(obj: *mut T) -> HWND {
    *(obj as *const HWND)
}

// SafeProbeForRead/Write — NTAPI (stdcall on i386 → extern "system"), per nm `_SafeProbeForRead@12`.
extern "system" {
    fn SafeProbeForRead(Address: PVOID, Length: SIZE_T, Alignment: ULONG) -> NTSTATUS;
    fn SafeProbeForWrite(Address: PVOID, Length: SIZE_T, Alignment: ULONG) -> NTSTATUS;
}

// fastcall (`@Name@N` in nm) — extern "fastcall" on i386, cdecl elsewhere.
#[cfg(target_arch = "x86")]
extern "fastcall" {
    fn SetLastNtError(Status: NTSTATUS);
    fn DIB_FreeConvertedBitmapInfo(converted: *mut BITMAPINFO, orig: *mut BITMAPINFO, Usage: DWORD);
    // nm: `@co_IntSendMessage@16` / `@co_IntSendMessageNoWait@16` (message.c)
    fn co_IntSendMessage(hWnd: HWND, Msg: u32, wParam: WPARAM, lParam: LPARAM) -> isize;
    fn co_IntSendMessageNoWait(hWnd: HWND, Msg: u32, wParam: usize, lParam: isize) -> isize;
    fn UserPostMessage(Wnd: HWND, Msg: UINT, wParam: WPARAM, lParam: LPARAM) -> BOOL;
}
#[cfg(not(target_arch = "x86"))]
extern "C" {
    fn SetLastNtError(Status: NTSTATUS);
    fn DIB_BitmapInfoSize(info: *const BITMAPINFO, coloruse: WORD) -> INT;
    fn DIB_ConvertBitmapInfo(bmi: *const BITMAPINFO, Usage: DWORD) -> *mut BITMAPINFO;
    fn DIB_FreeConvertedBitmapInfo(converted: *mut BITMAPINFO, orig: *mut BITMAPINFO, Usage: DWORD);
    fn co_IntSendMessage(hWnd: HWND, Msg: u32, wParam: WPARAM, lParam: LPARAM) -> isize;
    fn co_IntSendMessageNoWait(hWnd: HWND, Msg: u32, wParam: usize, lParam: isize) -> isize;
    fn UserPostMessage(Wnd: HWND, Msg: UINT, wParam: WPARAM, lParam: LPARAM) -> BOOL;
}

// ---- clipboard format listeners (Vista: AddClipboardFormatListener) ----
//
// Windows keeps a per-window-station list of windows that are posted
// WM_CLIPBOARDUPDATE whenever the clipboard contents change; it is the modern
// replacement for the WM_DRAWCLIPBOARD viewer chain and needs no cooperation
// between the registered windows. Ours is one list for all window stations, keyed
// by station, touched only under the exclusive user lock. Entries hold the HWND
// rather than the PWND, and a window leaves the list when it is freed
// (UserClipboardFreeWindow), so a notification never reaches a dead window.

/// The NtUserCallHwnd routines user32 reaches these through. Outside the
/// SimpleCallRoutines enum, as HWNDLOCK_ROUTINE_SETFOREGROUNDWINDOWMOUSE is, so that no
/// existing routine number moves.
pub const HWND_ROUTINE_ADDCLIPBOARDFORMATLISTENER: DWORD = 0xfffd_0060;
pub const HWND_ROUTINE_REMOVECLIPBOARDFORMATLISTENER: DWORD = 0xfffd_0061;

// USERTAG_CLIPBOARD again: listener nodes are clipboard state.
#[repr(C)]
struct ClipListener {
    next: *mut ClipListener,
    winsta: PWINSTATION_OBJECT,
    hwnd: HWND,
}

static mut CLIP_LISTENERS: *mut ClipListener = core::ptr::null_mut();

/// Caller holds the user lock exclusively. Wine's semantics: registering a window
/// twice, or removing one that is not registered, is ERROR_INVALID_PARAMETER.
pub unsafe fn UserAddClipboardFormatListener(hWnd: HWND) -> BOOL {
    let pWindow = UserGetWindowObject(hWnd);
    if pWindow.is_null() {
        return FALSE as BOOL;
    }
    let pWinStaObj = IntGetWinStaForCbAccess();
    if pWinStaObj.is_null() {
        return FALSE as BOOL;
    }
    let hwnd = UserHMGetHandle(pWindow);
    let mut node = CLIP_LISTENERS;
    while !node.is_null() {
        if (*node).hwnd == hwnd {
            ObDereferenceObject(pWinStaObj as PVOID);
            EngSetLastError(ERROR_INVALID_PARAMETER);
            return FALSE as BOOL;
        }
        node = (*node).next;
    }
    let new = ExAllocatePoolWithTag(
        PagedPool,
        core::mem::size_of::<ClipListener>() as SIZE_T,
        USERTAG_CLIPBOARD,
    ) as *mut ClipListener;
    if new.is_null() {
        ObDereferenceObject(pWinStaObj as PVOID);
        EngSetLastError(ERROR_NOT_ENOUGH_MEMORY);
        return FALSE as BOOL;
    }
    (*new).next = CLIP_LISTENERS;
    (*new).winsta = pWinStaObj;
    (*new).hwnd = hwnd;
    CLIP_LISTENERS = new;
    ObDereferenceObject(pWinStaObj as PVOID);
    TRUE as BOOL
}

/// Unlinks `hwnd`'s entry; FALSE if it had none.
unsafe fn IntRemoveClipboardListener(hwnd: HWND) -> bool {
    let mut link: *mut *mut ClipListener = &raw mut CLIP_LISTENERS;
    while !(*link).is_null() {
        let node = *link;
        if (*node).hwnd == hwnd {
            *link = (*node).next;
            ExFreePoolWithTag(node as PVOID, USERTAG_CLIPBOARD);
            return true;
        }
        link = &raw mut (*node).next;
    }
    false
}

/// Caller holds the user lock exclusively.
pub unsafe fn UserRemoveClipboardFormatListener(hWnd: HWND) -> BOOL {
    let pWindow = UserGetWindowObject(hWnd);
    if pWindow.is_null() {
        return FALSE as BOOL;
    }
    if !IntRemoveClipboardListener(UserHMGetHandle(pWindow)) {
        EngSetLastError(ERROR_INVALID_PARAMETER);
        return FALSE as BOOL;
    }
    TRUE as BOOL
}

/// Tells the first window of the viewer chain that the clipboard changed.
unsafe fn IntNotifyClipboardViewer(pWinStaObj: PWINSTATION_OBJECT) {
    let pViewer = (*pWinStaObj).spwndClipViewer;
    if pViewer.is_null() {
        return;
    }
    TRACE!(
        b"Clipboard: sending WM_DRAWCLIPBOARD to %p\n\0".as_ptr() as PCHAR,
        UserHMGetHandle(pViewer),
    );
    let pti = PsGetCurrentThreadWin32Thread() as PTHREADINFO;
    if !pti.is_null() && (*pti).TIF_flags & TIF_INCLEANUP != 0 {
        // The thread exits with the clipboard open. The C lost this notification.
        MsqNotifyFromExitingThread(pViewer, WM_DRAWCLIPBOARD);
        return;
    }
    // For 32-bit applications this message is sent as a notification
    co_IntSendMessageNoWait(UserHMGetHandle(pViewer), WM_DRAWCLIPBOARD, 0, 0);
}

/// Posts WM_CLIPBOARDUPDATE to every listener on `pWinStaObj`: at the same points the
/// viewer chain is sent WM_DRAWCLIPBOARD.
unsafe fn IntNotifyClipboardListeners(pWinStaObj: PWINSTATION_OBJECT) {
    let mut node = CLIP_LISTENERS;
    while !node.is_null() {
        if (*node).winsta == pWinStaObj {
            UserPostMessage((*node).hwnd, WM_CLIPBOARDUPDATE, 0, 0);
        }
        node = (*node).next;
    }
}

// ---- file-scope preamble (translated) ----
pub const DATA_DELAYED: HANDLE = core::ptr::null_mut();

pub const DATA_SYNTH_USER: HANDLE = 1 as HANDLE;

pub const DATA_SYNTH_KRNL: HANDLE = 2 as HANDLE;

unsafe fn IntGetWinStaForCbAccess() -> PWINSTATION_OBJECT {
    let hWinSta: HWINSTA;
    let mut pWinStaObj: PWINSTATION_OBJECT = core::ptr::null_mut();
    let Status: NTSTATUS;

    hWinSta = UserGetProcessWindowStation();
    Status = IntValidateWindowStationHandle(
        hWinSta,
        1i32 as i8,
        WINSTA_ACCESSCLIPBOARD,
        &mut pWinStaObj,
        core::ptr::null_mut(),
    );
    if !NT_SUCCESS(Status) {
        ERR!("Cannot open winsta\n");
        SetLastNtError(Status);
        return core::ptr::null_mut();
    }

    pWinStaObj
}

unsafe fn IntGetFormatElement(pWinStaObj: PWINSTATION_OBJECT, fmt: UINT) -> PCLIP {
    let mut i: DWORD;

    i = 0;
    while i < (*pWinStaObj).cNumClipFormats {
        if (*(*pWinStaObj).pClipBase.add(i as usize)).fmt == fmt {
            return core::ptr::addr_of_mut!(*(*pWinStaObj).pClipBase.add(i as usize));
        }
        i += 1;
    }

    core::ptr::null_mut()
}

unsafe fn IntIsFormatAvailable(pWinStaObj: PWINSTATION_OBJECT, fmt: UINT) -> BOOL {
    (IntGetFormatElement(pWinStaObj, fmt) != core::ptr::null_mut()) as BOOL
}

/// Real data, as opposed to a promise: not delayed, and not standing for another format.
fn is_rendered(hData: HANDLE) -> bool {
    hData != DATA_DELAYED && hData != DATA_SYNTH_USER && hData != DATA_SYNTH_KRNL
}

unsafe fn IntFreeElementData(pElement: PCLIP) {
    if (*pElement).hData != DATA_DELAYED as HANDLE
        && (*pElement).hData != DATA_SYNTH_USER as HANDLE
        && (*pElement).hData != DATA_SYNTH_KRNL as HANDLE
    {
        if (*pElement).fGlobalHandle != 0 {
            UserDeleteObject((*pElement).hData, TYPE_CLIPDATA);
        } else if (*pElement).fmt == CF_BITMAP
            || (*pElement).fmt == CF_PALETTE
            || (*pElement).fmt == CF_DSPBITMAP
            || (*pElement).fmt == CF_METAFILEPICT
            || (*pElement).fmt == CF_DSPMETAFILEPICT
            || (*pElement).fmt == CF_DSPENHMETAFILE
            || (*pElement).fmt == CF_ENHMETAFILE
        {
            GreSetObjectOwner((*pElement).hData, GDI_OBJ_HMGR_POWNED);
            GreDeleteObject((*pElement).hData);
        }
    }
}

unsafe extern "system" fn IntAddFormatedData(
    pWinStaObj: PWINSTATION_OBJECT,
    fmt: UINT,
    hData: HANDLE,
    fGlobalHandle: BOOLEAN,
    bEnd: BOOL,
) -> PCLIP {
    IntAddFormatedData_impl(pWinStaObj, fmt, hData, fGlobalHandle, bEnd)
}

unsafe fn IntAddFormatedData_impl(
    pWinStaObj: PWINSTATION_OBJECT,
    fmt: UINT,
    hData: HANDLE,
    fGlobalHandle: BOOLEAN,
    bEnd: BOOL,
) -> PCLIP {
    let mut pElement: PCLIP = core::ptr::null_mut();

    if bEnd == 0 {
        pElement = IntGetFormatElement(pWinStaObj, fmt);
    }

    if pElement.is_null() {
        if (*pWinStaObj).cNumClipFormats % 4 == 0 {
            let pNewClip: PCLIP = ExAllocatePoolWithTag(
                PagedPool,
                (((*pWinStaObj).cNumClipFormats + 4) as usize * core::mem::size_of::<CLIP>()) as _,
                USERTAG_CLIPBOARD,
            ) as PCLIP;
            if pNewClip.is_null() {
                EngSetLastError(ERROR_NOT_ENOUGH_MEMORY);
                return core::ptr::null_mut();
            }

            memcpy(
                pNewClip as *mut core::ffi::c_void,
                (*pWinStaObj).pClipBase as *mut core::ffi::c_void,
                (*pWinStaObj).cNumClipFormats as usize * core::mem::size_of::<CLIP>(),
            );

            if !(*pWinStaObj).pClipBase.is_null() {
                ExFreePoolWithTag((*pWinStaObj).pClipBase as *mut core::ffi::c_void, USERTAG_CLIPBOARD);
            }

            (*pWinStaObj).pClipBase = pNewClip;
        }

        pElement = core::ptr::addr_of_mut!(
            *(*pWinStaObj).pClipBase.add((*pWinStaObj).cNumClipFormats as usize)
        );
        (*pElement).fmt = fmt;
        (*pWinStaObj).cNumClipFormats += 1;
    } else {
        IntFreeElementData(pElement);
    }

    (*pElement).hData = hData;
    (*pElement).fGlobalHandle = fGlobalHandle as _;

    pElement
}

unsafe fn IntIsClipboardOpenByMe(pWinSta: PWINSTATION_OBJECT) -> BOOL {
    (!(*pWinSta).ptiClipLock.is_null()
        && (*pWinSta).ptiClipLock as *mut _ == PsGetCurrentThreadWin32Thread() as *mut _) as BOOL
}

#[repr(C)]
struct IntSynthesizeDib_bmiBuffer {
    bmih: BITMAPINFOHEADER,
    rgbColors: [RGBQUAD; 256],
}

/// The packed CF_DIB clipboard object for `hbm`, or NULL.
unsafe fn IntSynthesizeDib(hbm: HBITMAP) -> HANDLE {
    let hdc: HDC;
    let cjInfoSize: ULONG;
    let cjDataSize: ULONG;
    let pClipboardData: PCLIPBOARDDATA;
    let mut hMem: HANDLE = core::ptr::null_mut();
    let mut iResult: INT;
    let mut bmiBuffer: IntSynthesizeDib_bmiBuffer = core::mem::zeroed();
    let pbmi: PBITMAPINFO = core::ptr::addr_of_mut!(bmiBuffer) as PBITMAPINFO;

    /* Get the display DC */
    hdc = UserGetDCEx(core::ptr::null_mut(), core::ptr::null_mut(), DCX_USESTYLE);
    if hdc.is_null() {
        return hMem;
    }

    /* Get information about the bitmap format */
    core::ptr::write_bytes(
        core::ptr::addr_of_mut!(bmiBuffer) as *mut u8,
        0,
        core::mem::size_of::<IntSynthesizeDib_bmiBuffer>(),
    );
    (*pbmi).bmiHeader.biSize = core::mem::size_of::<BITMAPINFOHEADER>() as _;
    iResult = GreGetDIBitsInternal(
        hdc,
        hbm,
        0,
        0,
        core::ptr::null_mut(),
        pbmi,
        DIB_RGB_COLORS,
        0,
        core::mem::size_of::<IntSynthesizeDib_bmiBuffer>() as _,
    );

    'cleanup: {
        if iResult == 0 {
            break 'cleanup;
        }

        /* Get the size for a full BITMAPINFO */
        cjInfoSize = DIB_BitmapInfoSize(pbmi, DIB_RGB_COLORS as _) as _;

        /* Calculate the size of the clipboard data, which is a packed DIB */
        cjDataSize = cjInfoSize + (*pbmi).bmiHeader.biSizeImage;

        /* Create the clipboard data */
        pClipboardData = UserCreateObject(
            gHandleTable,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(hMem),
            TYPE_CLIPDATA as _,
            (core::mem::size_of::<CLIPBOARDDATA>() as ULONG + cjDataSize) as _,
        ) as PCLIPBOARDDATA;
        if pClipboardData.is_null() {
            break 'cleanup;
        }

        /* Set the data size */
        (*pClipboardData).cbData = cjDataSize;

        /* Copy the BITMAPINFOHEADER */
        core::ptr::copy_nonoverlapping(
            pbmi as *const u8,
            core::ptr::addr_of_mut!((*pClipboardData).Data) as *mut u8,
            core::mem::size_of::<BITMAPINFOHEADER>(),
        );

        /* Get the bitmap bits and the color table */
        iResult = GreGetDIBitsInternal(
            hdc,
            hbm,
            0,
            (*pbmi).bmiHeader.biHeight.abs() as _,
            (core::ptr::addr_of_mut!((*pClipboardData).Data) as LPBYTE).add(cjInfoSize as usize),
            core::ptr::addr_of_mut!((*pClipboardData).Data) as LPBITMAPINFO,
            DIB_RGB_COLORS,
            (*pbmi).bmiHeader.biSizeImage,
            cjInfoSize,
        );
        let _ = iResult;

        /* Release the extra reference (UserCreateObject added 2 references) */
        UserDereferenceObject(pClipboardData as _);
    }

    UserReleaseDC(core::ptr::null_mut(), hdc, 0u8 as _);
    hMem
}

/// Where a packed DIB of `cb` bytes has its colour table and its pixels, or None when the
/// header is not valid for that size.
unsafe fn packed_dib_layout(bmi: *const BITMAPINFO, cb: usize) -> Option<(usize, usize)> {
    const CORE: usize = core::mem::size_of::<BITMAPCOREHEADER>();
    const INFO: usize = core::mem::size_of::<BITMAPINFOHEADER>();
    if cb < CORE {
        return None;
    }
    let size = (*bmi).bmiHeader.biSize as usize;
    if size > cb || (size != CORE && size < INFO) {
        return None;
    }
    let table = if size == CORE { CORE } else { size.max(INFO + dib_mask_bytes(bmi)) };
    let bits = DIB_BitmapInfoSize(bmi, DIB_RGB_COLORS as _) as usize;
    (bits <= cb).then_some((table, bits))
}

/// The three colour masks follow the 40 bytes of BITMAPINFOHEADER; the V4 and V5 headers
/// have them at the same offset, inside the header.
unsafe fn dib_mask_bytes(bmi: *const BITMAPINFO) -> usize {
    if (*bmi).bmiHeader.biCompression == BI_BITFIELDS { 3 * core::mem::size_of::<DWORD>() } else { 0 }
}

/// CF_DIB from CF_DIBV5 data or the reverse: the same colour table and pixels under the
/// other header. NULL when the source is malformed or has an OS/2 core header.
unsafe fn IntConvertPackedDib(hSource: HANDLE, bV5: bool) -> HANDLE {
    const INFO: usize = core::mem::size_of::<BITMAPINFOHEADER>();
    const LCS_SRGB: DWORD = 0x7352_4742; // 'sRGB'
    let mut hMem: HANDLE = core::ptr::null_mut();

    let pSource = UserGetObject(gHandleTable, hSource, TYPE_CLIPDATA) as PCLIPBOARDDATA;
    if pSource.is_null() {
        return hMem;
    }
    let cbSource = (*pSource).cbData as usize;
    let from = core::ptr::addr_of!((*pSource).Data) as *const u8;
    let Some((table, _)) = packed_dib_layout(from as *const BITMAPINFO, cbSource) else {
        return hMem;
    };
    if table < INFO {
        return hMem;
    }
    let cbMasks = dib_mask_bytes(from as *const BITMAPINFO);
    let cbHeader = if bV5 { core::mem::size_of::<BITMAPV5HEADER>() } else { INFO + cbMasks };
    let cbData = cbHeader + (cbSource - table);
    let Ok(cbObject) = u32::try_from(core::mem::size_of::<CLIPBOARDDATA>() + cbData) else {
        return hMem;
    };

    let pData = UserCreateObject(
        gHandleTable,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(hMem),
        TYPE_CLIPDATA as _,
        cbObject as _,
    ) as PCLIPBOARDDATA;
    if pData.is_null() {
        return core::ptr::null_mut();
    }
    (*pData).cbData = cbData as _;
    let to = core::ptr::addr_of_mut!((*pData).Data) as *mut u8;
    core::ptr::write_bytes(to, 0, cbHeader);
    core::ptr::copy_nonoverlapping(from, to, INFO + cbMasks);
    if bV5 {
        let mut header: BITMAPV5HEADER = core::ptr::read_unaligned(to as *const BITMAPV5HEADER);
        header.bV5Size = cbHeader as _;
        header.bV5CSType = LCS_SRGB as _;
        header.bV5Intent = LCS_GM_IMAGES as _;
        core::ptr::write_unaligned(to as *mut BITMAPV5HEADER, header);
    } else {
        core::ptr::write_unaligned(to as *mut DWORD, INFO as DWORD);
    }
    core::ptr::copy_nonoverlapping(from.add(table), to.add(cbHeader), cbSource - table);

    /* Release the extra reference (UserCreateObject added 2 references) */
    UserDereferenceObject(pData as _);
    hMem
}

/// The bitmap for the CF_DIB or CF_DIBV5 clipboard object `hDib`, or NULL.
unsafe fn IntSynthesizeBitmap(hDib: HANDLE) -> HBITMAP {
    let mut hdc: HDC = core::ptr::null_mut();
    let pBmi: PBITMAPINFO;
    let mut pConvertedBmi: PBITMAPINFO = core::ptr::null_mut();
    let mut hBm: HBITMAP = core::ptr::null_mut();
    let pMemObj: PCLIPBOARDDATA;

    pMemObj = UserGetObject(gHandleTable, hDib, TYPE_CLIPDATA) as PCLIPBOARDDATA;
    if pMemObj.is_null() {
        return hBm;
    }

    pBmi = core::ptr::addr_of_mut!((*pMemObj).Data) as *mut u8 as PBITMAPINFO;

    'cleanup: {
        let Some((_, Offset)) = packed_dib_layout(pBmi, (*pMemObj).cbData as usize) else {
            break 'cleanup;
        };

        pConvertedBmi = DIB_ConvertBitmapInfo(pBmi, DIB_RGB_COLORS);
        if pConvertedBmi.is_null() {
            break 'cleanup;
        }

        hdc = UserGetDCEx(core::ptr::null_mut(), core::ptr::null_mut(), DCX_USESTYLE);
        if hdc.is_null() {
            break 'cleanup;
        }

        hBm = GreCreateDIBitmapInternal(
            hdc,
            (*pConvertedBmi).bmiHeader.biWidth,
            (*pConvertedBmi).bmiHeader.biHeight,
            CBM_INIT,
            (core::ptr::addr_of_mut!((*pMemObj).Data) as *mut u8).add(Offset),
            pConvertedBmi,
            DIB_RGB_COLORS,
            0,
            (*pMemObj).cbData - Offset as DWORD,
            core::ptr::null_mut(),
        );

        if !hBm.is_null() {
            GreSetObjectOwner(hBm as _, GDI_OBJ_HMGR_PUBLIC);
        }
    }

    if !hdc.is_null() {
        UserReleaseDC(core::ptr::null_mut(), hdc, 0u8 as BOOL);
    }

    if !pConvertedBmi.is_null() {
        DIB_FreeConvertedBitmapInfo(pConvertedBmi, pBmi, (-1i32) as _);
    }
    hBm
}

/// Asks the clipboard owner to put its delayed `fmt` on the clipboard. Leaves the user lock
/// while it waits: every element pointer from before the call is stale after it.
unsafe fn IntRequestFormat(pWinStaObj: PWINSTATION_OBJECT, fmt: UINT) {
    if (*pWinStaObj).spwndClipOwner.is_null() {
        return;
    }
    (*pWinStaObj).set_fInDelayedRendering(1);
    co_IntSendMessage(
        UserHMGetHandle((*pWinStaObj).spwndClipOwner),
        WM_RENDERFORMAT,
        fmt as WPARAM,
        0,
    );
    (*pWinStaObj).set_fInDelayedRendering(0);
}

/// Formats that are made from one another, so one of them on the clipboard offers them all.
const TEXT_FORMATS: [UINT; 3] = [CF_UNICODETEXT as UINT, CF_TEXT as UINT, CF_OEMTEXT as UINT];
const IMAGE_FORMATS: [UINT; 3] = [CF_DIB as UINT, CF_DIBV5 as UINT, CF_BITMAP as UINT];
const METAFILE_FORMATS: [UINT; 2] = [CF_ENHMETAFILE as UINT, CF_METAFILEPICT as UINT];

/// Makes the data of an image format that stands for another one, rendering that one first
/// if its owner delayed it. The element keeps its marker when this fails.
unsafe fn IntSynthesizeImage(pWinStaObj: PWINSTATION_OBJECT, fmt: UINT) {
    let mut source = None;
    for k in IMAGE_FORMATS {
        let pElement = IntGetFormatElement(pWinStaObj, k);
        if source.is_none() && !pElement.is_null() && (*pElement).hData != DATA_SYNTH_KRNL {
            source = Some((k, (*pElement).hData));
        }
    }
    let Some((from, hData)) = source else { return };
    if hData == DATA_DELAYED {
        IntRequestFormat(pWinStaObj, from);
    }

    let pSource = IntGetFormatElement(pWinStaObj, from);
    let pElement = IntGetFormatElement(pWinStaObj, fmt);
    if pSource.is_null() || !is_rendered((*pSource).hData) {
        return;
    }
    // The owner may have supplied `fmt` itself while it rendered.
    if pElement.is_null() || (*pElement).hData != DATA_SYNTH_KRNL {
        return;
    }

    if from == CF_BITMAP as UINT {
        let hDib = IntSynthesizeDib((*pSource).hData as HBITMAP);
        if hDib.is_null() {
            return;
        }
        if fmt == CF_DIB as UINT {
            (*pElement).hData = hDib;
        } else {
            (*pElement).hData = IntConvertPackedDib(hDib, true);
            UserDeleteObject(hDib, TYPE_CLIPDATA);
        }
        (*pElement).fGlobalHandle = 1;
    } else if (*pSource).fGlobalHandle == 0 {
        return;
    } else if fmt == CF_BITMAP as UINT {
        (*pElement).hData = IntSynthesizeBitmap((*pSource).hData) as _;
        (*pElement).fGlobalHandle = 0;
    } else {
        (*pElement).hData = IntConvertPackedDib((*pSource).hData, fmt == CF_DIBV5 as UINT);
        (*pElement).fGlobalHandle = 1;
    }
    if (*pElement).hData.is_null() {
        (*pElement).hData = DATA_SYNTH_KRNL;
        (*pElement).fGlobalHandle = 0;
    }
}

/// The owner is going away: takes out the formats it never rendered, and those that only
/// stood for one of them. True if there were any.
unsafe fn IntDropDelayedFormats(pWinStaObj: PWINSTATION_OBJECT) -> bool {
    let has_data = |k: &UINT| {
        let pElement = IntGetFormatElement(pWinStaObj, *k);
        !pElement.is_null() && is_rendered((*pElement).hData)
    };
    let text = TEXT_FORMATS.iter().any(has_data);
    let image = IMAGE_FORMATS.iter().any(has_data);
    let metafile = METAFILE_FORMATS.iter().any(has_data);

    let count = (*pWinStaObj).cNumClipFormats;
    let mut kept = 0;
    for i in 0..count {
        let element = core::ptr::read((*pWinStaObj).pClipBase.add(i as usize));
        let keep = is_rendered(element.hData)
            || (element.hData != DATA_DELAYED
                && ((text && TEXT_FORMATS.contains(&element.fmt))
                    || (image && IMAGE_FORMATS.contains(&element.fmt))
                    || (metafile && METAFILE_FORMATS.contains(&element.fmt))));
        if keep {
            core::ptr::write((*pWinStaObj).pClipBase.add(kept as usize), element);
            kept += 1;
        }
    }
    (*pWinStaObj).cNumClipFormats = kept;
    kept != count
}

/// Offers the formats that can be made from those present. Each one it adds counts as a
/// change of the clipboard (Wine's clipboard test: CloseClipboard adds 2 for CF_LOCALE and
/// CF_OEMTEXT, 0 when nothing was synthesized).
unsafe fn IntAddSynthesizedFormats(pWinStaObj: PWINSTATION_OBJECT) {
    let cBefore = (*pWinStaObj).cNumClipFormats;
    let bHaveText: BOOL;
    let bHaveUniText: BOOL;
    let bHaveOemText: BOOL;
    let bHaveLocale: BOOL;
    let bHaveBm: BOOL;
    let bHaveDib: BOOL;
    let bHaveDibV5: BOOL;
    let bHaveMFP: BOOL;
    let bHaveEMF: BOOL;

    bHaveText = IntIsFormatAvailable(pWinStaObj, CF_TEXT);
    bHaveOemText = IntIsFormatAvailable(pWinStaObj, CF_OEMTEXT);
    bHaveUniText = IntIsFormatAvailable(pWinStaObj, CF_UNICODETEXT);
    bHaveLocale = IntIsFormatAvailable(pWinStaObj, CF_LOCALE);
    bHaveBm = IntIsFormatAvailable(pWinStaObj, CF_BITMAP);
    bHaveDib = IntIsFormatAvailable(pWinStaObj, CF_DIB);
    bHaveDibV5 = IntIsFormatAvailable(pWinStaObj, CF_DIBV5);
    bHaveMFP = IntIsFormatAvailable(pWinStaObj, CF_METAFILEPICT);
    bHaveEMF = IntIsFormatAvailable(pWinStaObj, CF_ENHMETAFILE);

    /* Add CF_LOCALE format if we have CF_TEXT, CF_OEMTEXT or CF_UNICODETEXT */
    if bHaveLocale == 0 && (bHaveText != 0 || bHaveOemText != 0 || bHaveUniText != 0) {
        let pMemObj: PCLIPBOARDDATA;
        let mut hMem: HANDLE = core::ptr::null_mut();

        pMemObj = UserCreateObject(
            gHandleTable,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(hMem),
            TYPE_CLIPDATA,
            (core::mem::size_of::<CLIPBOARDDATA>() + core::mem::size_of::<LCID>()) as _,
        ) as PCLIPBOARDDATA;
        if !pMemObj.is_null() {
            (*pMemObj).cbData = core::mem::size_of::<LCID>() as _;
            *((*pMemObj).Data.as_mut_ptr() as *mut LCID) =
                (*(NtCurrentTeb() as *mut _TEB)).CurrentLocale;
            IntAddFormatedData(pWinStaObj, CF_LOCALE, hMem, 1u8, 1);

            /* Release the extra reference (UserCreateObject added 2 references) */
            UserDereferenceObject(pMemObj as _);
        }
    }

    /* Add CF_TEXT. Note: it is synthesized in user32.dll */
    if bHaveText == 0 && (bHaveUniText != 0 || bHaveOemText != 0) {
        IntAddFormatedData(pWinStaObj, CF_TEXT, 1 as HANDLE, 0u8, 1);
    }

    /* Add CF_OEMTEXT. Note: it is synthesized in user32.dll */
    if bHaveOemText == 0 && (bHaveUniText != 0 || bHaveText != 0) {
        IntAddFormatedData(pWinStaObj, CF_OEMTEXT, 1 as HANDLE, 0u8, 1);
    }

    /* Add CF_UNICODETEXT. Note: it is synthesized in user32.dll */
    if bHaveUniText == 0 && (bHaveText != 0 || bHaveOemText != 0) {
        IntAddFormatedData(pWinStaObj, CF_UNICODETEXT, 1 as HANDLE, 0u8, 1);
    }

    if bHaveBm != 0 || bHaveDib != 0 || bHaveDibV5 != 0 {
        /* Add CF_BITMAP. Note: it is synthesized on demand */
        if bHaveBm == 0 {
            IntAddFormatedData(pWinStaObj, CF_BITMAP, DATA_SYNTH_KRNL, 0u8, 1);
        }

        /* Add CF_DIB. Note: from a bitmap that is already there we render it as soon as
           possible because palette information may change */
        if bHaveDib == 0 {
            let mut hDib: HANDLE = core::ptr::null_mut();
            if bHaveBm != 0 {
                let hbm = (*IntGetFormatElement(pWinStaObj, CF_BITMAP)).hData;
                if is_rendered(hbm) {
                    hDib = IntSynthesizeDib(hbm as HBITMAP);
                }
            }
            if hDib.is_null() {
                IntAddFormatedData(pWinStaObj, CF_DIB, DATA_SYNTH_KRNL, 0u8, 1);
            } else {
                IntAddFormatedData(pWinStaObj, CF_DIB, hDib, 1u8, 1);
            }
        }

        /* Add CF_DIBV5. Note: it is synthesized on demand */
        if bHaveDibV5 == 0 {
            IntAddFormatedData(pWinStaObj, CF_DIBV5, DATA_SYNTH_KRNL, 0u8, 1);
        }
    }

    /* Add CF_ENHMETAFILE. Note: it is synthesized in gdi32.dll */
    if bHaveMFP != 0 && bHaveEMF == 0 {
        IntAddFormatedData(pWinStaObj, CF_ENHMETAFILE, 1 as HANDLE, 0u8, 1);
    }

    /* Add CF_METAFILEPICT. Note: it is synthesized in gdi32.dll */
    if bHaveEMF != 0 && bHaveMFP == 0 {
        IntAddFormatedData(pWinStaObj, CF_METAFILEPICT, 1 as HANDLE, 0u8, 1);
    }

    (*pWinStaObj).iClipSequenceNumber += ((*pWinStaObj).cNumClipFormats - cBefore) as i32;
}

#[no_mangle]
pub unsafe extern "system" fn UserEmptyClipboardData(pWinSta: PWINSTATION_OBJECT) {
    let mut i: DWORD = 0;
    while i < (*pWinSta).cNumClipFormats {
        let pElement: PCLIP = core::ptr::addr_of_mut!(*(*pWinSta).pClipBase.add(i as usize));
        IntFreeElementData(pElement);
        i += 1;
    }

    if !(*pWinSta).pClipBase.is_null() {
        ExFreePoolWithTag((*pWinSta).pClipBase as *mut core::ffi::c_void, USERTAG_CLIPBOARD);
    }

    (*pWinSta).pClipBase = core::ptr::null_mut();
    (*pWinSta).cNumClipFormats = 0;
}

#[cfg(target_arch = "x86")]
#[no_mangle]
pub unsafe extern "fastcall" fn UserClipboardRelease(pWindow: PWND) {
    UserClipboardReleaseImpl(pWindow)
}

#[cfg(not(target_arch = "x86"))]
#[no_mangle]
pub unsafe extern "C" fn UserClipboardRelease(pWindow: PWND) {
    UserClipboardReleaseImpl(pWindow)
}

unsafe fn UserClipboardReleaseImpl(pWindow: PWND) {

    let pWinStaObj: PWINSTATION_OBJECT;

    if pWindow.is_null() {
        return;
    }

    pWinStaObj = IntGetWinStaForCbAccess();
    if pWinStaObj.is_null() {
        return;
    }

    co_IntSendMessage(
        UserHMGetHandle((*pWinStaObj).spwndClipOwner) as HWND,
        WM_RENDERALLFORMATS,
        0,
        0,
    );

    /* If the window being destroyed is the current clipboard owner... */
    if pWindow == (*pWinStaObj).spwndClipOwner {
        /* ... make it release the clipboard */
        (*pWinStaObj).spwndClipOwner = core::ptr::null_mut();

        /* Nobody is left to render what it did not */
        if IntDropDelayedFormats(pWinStaObj) {
            (*pWinStaObj).iClipSequenceNumber += 1;
            (*pWinStaObj).set_fClipboardChanged(1);
        }
    }

    if (*pWinStaObj).fClipboardChanged() != 0 {
        /* Add synthesized formats - they are rendered later */
        IntAddSynthesizedFormats(pWinStaObj);

        /* Notify viewer windows in chain */
        (*pWinStaObj).set_fClipboardChanged(0);
        IntNotifyClipboardViewer(pWinStaObj);
        IntNotifyClipboardListeners(pWinStaObj);
    }

    ObDereferenceObject(pWinStaObj as PVOID);
}

#[cfg(target_arch = "x86")]
#[no_mangle]
pub unsafe extern "fastcall" fn UserClipboardFreeWindow(pWindow: PWND) {
    UserClipboardFreeWindowImpl(pWindow)
}

#[cfg(not(target_arch = "x86"))]
#[no_mangle]
pub unsafe extern "C" fn UserClipboardFreeWindow(pWindow: PWND) {
    UserClipboardFreeWindowImpl(pWindow)
}

unsafe fn UserClipboardFreeWindowImpl(pWindow: PWND) {
    let pWinStaObj: PWINSTATION_OBJECT;

    if pWindow.is_null() {
        return;
    }
    IntRemoveClipboardListener(UserHMGetHandle(pWindow));

    // DIVERGES from the C, which opens the current process's window station: that fails during
    // process teardown, and is another one when a window is freed on its owner's behalf. The window's
    // desktop holds a reference on the station.
    pWinStaObj = (*(*pWindow).head.rpdesk).rpwinstaParent as PWINSTATION_OBJECT;

    if pWindow == (*pWinStaObj).spwndClipOwner {
        (*pWinStaObj).spwndClipOwner = core::ptr::null_mut();
    }

    if pWindow == (*pWinStaObj).spwndClipOpen {
        (*pWinStaObj).spwndClipOpen = core::ptr::null_mut();
        (*pWinStaObj).ptiClipLock = core::ptr::null_mut();
    }

    if pWindow == (*pWinStaObj).spwndClipViewer {
        (*pWinStaObj).spwndClipViewer = core::ptr::null_mut();
    }
}
#[no_mangle]
pub unsafe extern "system" fn UserEnumClipboardFormats(fmt: UINT) -> UINT {
    let mut Ret: UINT = 0;
    let mut pElement: PCLIP;
    let pWinStaObj: PWINSTATION_OBJECT;

    'cleanup: {
        pWinStaObj = IntGetWinStaForCbAccess();
        if pWinStaObj.is_null() {
            break 'cleanup;
        }

        if IntIsClipboardOpenByMe(pWinStaObj) == 0 {
            EngSetLastError(ERROR_CLIPBOARD_NOT_OPEN);
            break 'cleanup;
        }

        if fmt == 0 {
            // The array outlives its last element (IntDropDelayedFormats).
            if (*pWinStaObj).cNumClipFormats != 0 {
                Ret = (*(*pWinStaObj).pClipBase.add(0)).fmt;
            }
        } else {
            pElement = IntGetFormatElement(pWinStaObj, fmt);
            if !pElement.is_null() {
                pElement = pElement.add(1);
                if pElement < (*pWinStaObj).pClipBase.add((*pWinStaObj).cNumClipFormats as usize) {
                    Ret = (*pElement).fmt;
                }
            }
        }
    }

    if !pWinStaObj.is_null() {
        ObDereferenceObject(pWinStaObj as *mut _);
    }

    Ret
}
#[no_mangle]
pub unsafe extern "system" fn UserOpenClipboard(hWnd: HWND) -> BOOL {
    let mut pWindow: PWND = core::ptr::null_mut();
    let mut bRet: BOOL = 0;
    let mut pWinStaObj: PWINSTATION_OBJECT = core::ptr::null_mut();

    'cleanup: {
        if !hWnd.is_null() {
            pWindow = UserGetWindowObject(hWnd);
            if pWindow.is_null() {
                break 'cleanup;
            }
        }

        pWinStaObj = IntGetWinStaForCbAccess();
        if pWinStaObj.is_null() {
            break 'cleanup;
        }

        /* Check if we already opened the clipboard */
        if pWindow == (*pWinStaObj).spwndClipOpen && IntIsClipboardOpenByMe(pWinStaObj) != 0 {
            bRet = 1;
            break 'cleanup;
        }

        /* If the clipboard was already opened by somebody else, bail out */
        if pWindow != (*pWinStaObj).spwndClipOpen && !(*pWinStaObj).ptiClipLock.is_null() {
            EngSetLastError(ERROR_ACCESS_DENIED);
            break 'cleanup;
        }

        /* Open the clipboard */
        (*pWinStaObj).spwndClipOpen = pWindow;
        (*pWinStaObj).ptiClipLock = PsGetCurrentThreadWin32Thread() as *mut _;
        bRet = 1;
    }

    if !pWinStaObj.is_null() {
        ObDereferenceObject(pWinStaObj as *mut _);
    }

    bRet
}
#[no_mangle]
pub unsafe extern "system" fn NtUserOpenClipboard(hWnd: HWND, Unknown1: DWORD) -> BOOL {
    let bRet: BOOL;

    UserEnterExclusive();
    bRet = UserOpenClipboard(hWnd);
    UserLeave();

    bRet
}
#[no_mangle]
pub unsafe extern "system" fn UserCloseClipboard() -> BOOL {
    let mut bRet: BOOL = FALSE as BOOL;
    let pWinStaObj: PWINSTATION_OBJECT;

    'cleanup: {
        pWinStaObj = IntGetWinStaForCbAccess();
        if pWinStaObj.is_null() {
            break 'cleanup;
        }

        /* Check if the clipboard has been opened */
        if IntIsClipboardOpenByMe(pWinStaObj) == 0 {
            EngSetLastError(ERROR_CLIPBOARD_NOT_OPEN);
            break 'cleanup;
        }

        /* Clipboard is no longer open */
        (*pWinStaObj).spwndClipOpen = core::ptr::null_mut();
        (*pWinStaObj).ptiClipLock = core::ptr::null_mut();
        bRet = TRUE as BOOL;

        if (*pWinStaObj).fClipboardChanged() != 0 {
            /* Add synthesized formats - they are rendered later */
            IntAddSynthesizedFormats(pWinStaObj);

            /* Notify viewer windows in chain */
            (*pWinStaObj).set_fClipboardChanged(FALSE as _);
            IntNotifyClipboardViewer(pWinStaObj);
            IntNotifyClipboardListeners(pWinStaObj);
        }
    }

    if !pWinStaObj.is_null() {
        ObDereferenceObject(pWinStaObj as *mut _);
    }

    bRet
}
#[no_mangle]
pub unsafe extern "system" fn NtUserCloseClipboard() -> BOOL {
    let bRet: BOOL;

    UserEnterExclusive();
    bRet = UserCloseClipboard();
    UserLeave();

    bRet
}
#[no_mangle]
pub unsafe extern "system" fn NtUserGetOpenClipboardWindow() -> HWND {
    let mut hWnd: HWND = core::ptr::null_mut();
    let pWinStaObj: PWINSTATION_OBJECT;

    UserEnterShared();

    'cleanup: {
        pWinStaObj = IntGetWinStaForCbAccess();
        if pWinStaObj.is_null() {
            break 'cleanup;
        }

        if !(*pWinStaObj).spwndClipOpen.is_null() {
            hWnd = UserHMGetHandle((*pWinStaObj).spwndClipOpen as *mut _);
        }

        ObDereferenceObject(pWinStaObj as *mut _);
    }

    UserLeave();

    hWnd
}
#[no_mangle]
pub unsafe extern "system" fn NtUserChangeClipboardChain(hWndRemove: HWND, hWndNewNext: HWND) -> BOOL {
    let mut bRet: BOOL = 0;
    let pWindowRemove: PWND;
    let pWinStaObj: PWINSTATION_OBJECT;

    TRACE!(b"NtUserChangeClipboardChain(%p, %p)\n\0".as_ptr() as *const i8, hWndRemove, hWndNewNext);

    UserEnterExclusive();

    'cleanup: {
        pWinStaObj = IntGetWinStaForCbAccess();
        if pWinStaObj.is_null() {
            break 'cleanup;
        }

        pWindowRemove = UserGetWindowObject(hWndRemove);

        // An invalid next window fails the call. The C stored the failed lookup, so one bad
        // call silently took every viewer off the chain.
        let pWindowNext = if hWndNewNext.is_null() {
            core::ptr::null_mut()
        } else {
            UserGetWindowObject(hWndNewNext)
        };
        if pWindowNext.is_null() && !hWndNewNext.is_null() {
            ObDereferenceObject(pWinStaObj as *mut core::ffi::c_void);
            break 'cleanup;
        }

        if !pWindowRemove.is_null() && !(*pWinStaObj).spwndClipViewer.is_null() {
            if pWindowRemove == (*pWinStaObj).spwndClipViewer {
                (*pWinStaObj).spwndClipViewer = pWindowNext;
            }

            if !(*pWinStaObj).spwndClipViewer.is_null() {
                bRet = co_IntSendMessage(UserHMGetHandle((*pWinStaObj).spwndClipViewer), WM_CHANGECBCHAIN, hWndRemove as WPARAM, hWndNewNext as LPARAM) as BOOL;
            }
        }

        ObDereferenceObject(pWinStaObj as *mut core::ffi::c_void);
    }

    UserLeave();

    bRet
}
#[no_mangle]
pub unsafe extern "system" fn NtUserCountClipboardFormats() -> DWORD {
    let mut cFormats: DWORD = 0;
    let pWinStaObj: PWINSTATION_OBJECT;

    UserEnterShared();

    'cleanup: {
        pWinStaObj = IntGetWinStaForCbAccess();
        if pWinStaObj.is_null() {
            break 'cleanup;
        }

        cFormats = (*pWinStaObj).cNumClipFormats;

        ObDereferenceObject(pWinStaObj as *mut core::ffi::c_void);
    }

    UserLeave();

    cFormats
}
#[no_mangle]
pub unsafe extern "system" fn UserEmptyClipboard() -> BOOL {
    let mut bRet: BOOL = 0;
    let pWinStaObj: PWINSTATION_OBJECT;

    pWinStaObj = IntGetWinStaForCbAccess();
    if pWinStaObj.is_null() {
        return 0;
    }

    'cleanup: {
        if IntIsClipboardOpenByMe(pWinStaObj) == 0 {
            EngSetLastError(ERROR_CLIPBOARD_NOT_OPEN);
            break 'cleanup;
        }

        // The owner is told first, so it can still see what it is losing.
        if !(*pWinStaObj).spwndClipOwner.is_null() {
            TRACE!(
                b"Clipboard: WM_DESTROYCLIPBOARD to %p\n\0".as_ptr() as *const i8,
                UserHMGetHandle((*pWinStaObj).spwndClipOwner),
            );
            co_IntSendMessage(
                UserHMGetHandle((*pWinStaObj).spwndClipOwner),
                WM_DESTROYCLIPBOARD,
                0,
                0,
            );
            // The lock was free meanwhile: the caller may no longer have the clipboard open.
            if IntIsClipboardOpenByMe(pWinStaObj) == 0 {
                EngSetLastError(ERROR_CLIPBOARD_NOT_OPEN);
                break 'cleanup;
            }
        }

        UserEmptyClipboardData(pWinStaObj);

        (*pWinStaObj).spwndClipOwner = (*pWinStaObj).spwndClipOpen;

        (*pWinStaObj).iClipSerialNumber += 1;
        (*pWinStaObj).iClipSequenceNumber += 1;
        (*pWinStaObj).set_fClipboardChanged(1);
        (*pWinStaObj).set_fInDelayedRendering(0);

        bRet = 1;
    }

    if !pWinStaObj.is_null() {
        ObDereferenceObject(pWinStaObj as *mut core::ffi::c_void);
    }

    bRet
}
#[no_mangle]
pub unsafe extern "system" fn NtUserEmptyClipboard() -> BOOL {
    let bRet: BOOL;

    TRACE!(b"NtUserEmptyClipboard()\n\0".as_ptr() as PCHAR);

    UserEnterExclusive();
    bRet = UserEmptyClipboard();
    UserLeave();

    bRet
}
#[no_mangle]
pub unsafe extern "system" fn NtUserGetClipboardFormatName(
    fmt: UINT,
    lpszFormatName: LPWSTR,
    cchMaxCount: INT,
) -> INT {
    let mut iRet: INT = 0;

    UserEnterShared();

    'cleanup: {
        if fmt < 0xc000 || fmt > 0xffff {
            break 'cleanup;
        }

        if cchMaxCount < 1 || lpszFormatName.is_null() {
            EngSetLastError(ERROR_INVALID_PARAMETER);
            break 'cleanup;
        }

        iRet = IntGetAtomName(
            fmt as RTL_ATOM,
            lpszFormatName,
            (cchMaxCount as u32) * core::mem::size_of::<u16>() as u32,
        ) as INT;
        iRet /= core::mem::size_of::<u16>() as INT;
    }

    UserLeave();

    iRet
}
#[no_mangle]
pub unsafe extern "system" fn NtUserGetClipboardOwner() -> HWND {
    let mut hWnd: HWND = core::ptr::null_mut();
    let pWinStaObj: PWINSTATION_OBJECT;

    UserEnterShared();

    'cleanup: {
        pWinStaObj = IntGetWinStaForCbAccess();
        if pWinStaObj.is_null() {
            break 'cleanup;
        }

        if !(*pWinStaObj).spwndClipOwner.is_null() {
            hWnd = UserHMGetHandle((*pWinStaObj).spwndClipOwner);
        }

        ObDereferenceObject(pWinStaObj as *mut core::ffi::c_void);
    }

    UserLeave();

    hWnd
}
#[no_mangle]
pub unsafe extern "system" fn NtUserGetClipboardViewer() -> HWND {
    let mut hWnd: HWND = core::ptr::null_mut();
    let pWinStaObj: PWINSTATION_OBJECT;

    UserEnterShared();

    'cleanup: {
        pWinStaObj = IntGetWinStaForCbAccess();
        if pWinStaObj.is_null() {
            break 'cleanup;
        }

        if !(*pWinStaObj).spwndClipViewer.is_null() {
            hWnd = UserHMGetHandle((*pWinStaObj).spwndClipViewer);
        }

        ObDereferenceObject(pWinStaObj as *mut core::ffi::c_void);
    }

    UserLeave();

    hWnd
}
#[no_mangle]
pub unsafe extern "system" fn NtUserGetPriorityClipboardFormat(
    paFormatPriorityList: *mut UINT,
    cFormats: INT,
) -> INT {
    let mut i: INT;
    let mut iRet: INT = 0;
    let pWinStaObj: PWINSTATION_OBJECT;

    UserEnterShared();

    'cleanup: {
        pWinStaObj = IntGetWinStaForCbAccess();
        if pWinStaObj.is_null() {
            break 'cleanup;
        }

        if (*pWinStaObj).pClipBase.is_null() {
            iRet = 0;
        } else {
            iRet = -1;

            // _SEH2_TRY { ProbeForRead(paFormatPriorityList, cFormats * sizeof(UINT),
            // sizeof(UINT)); for (..) if (IntIsFormatAvailable(.., list[i])) iRet = list[i]; }
            // _SEH2_EXCEPT { SetLastNtError(code); }. Each entry is fetched ONCE
            // (the C fetched it twice) and fault-tolerantly.
            // size_t arithmetic as in the C: a negative cFormats wraps and fails the probe.
            let cb = (cFormats as isize as usize).wrapping_mul(core::mem::size_of::<UINT>());
            match crate::safe_user_io::probe_for_read(
                paFormatPriorityList as *const core::ffi::c_void,
                cb,
                core::mem::size_of::<UINT>() as u32,
            ) {
                Err(st) => SetLastNtError(st),
                Ok(()) => {
                    i = 0;
                    while i < cFormats {
                        let fmt: UINT = match ntkrnl_sys::probe::read_back(paFormatPriorityList.offset(i as isize)) {
                            Ok(v) => v,
                            Err(st) => {
                                SetLastNtError(st);
                                break;
                            }
                        };
                        if IntIsFormatAvailable(pWinStaObj, fmt) != 0 {
                            iRet = fmt as INT;
                            break;
                        }
                        i += 1;
                    }
                }
            }
        }

        ObDereferenceObject(pWinStaObj as *mut _);
    }

    UserLeave();

    iRet
}
#[no_mangle]
pub unsafe extern "system" fn NtUserIsClipboardFormatAvailable(fmt: UINT) -> BOOL {
    let mut bRet: BOOL = 0;
    let pWinStaObj: PWINSTATION_OBJECT;

    UserEnterShared();

    'cleanup: {
        pWinStaObj = IntGetWinStaForCbAccess();
        if pWinStaObj.is_null() {
            break 'cleanup;
        }

        if IntIsFormatAvailable(pWinStaObj, fmt) != 0 {
            bRet = 1;
        }

        ObDereferenceObject(pWinStaObj as *mut _);
    }

    UserLeave();

    bRet
}
#[no_mangle]
pub unsafe extern "system" fn NtUserGetClipboardData(fmt: UINT, pgcd: PGETCLIPBDATA) -> HANDLE {
    let mut hRet: HANDLE = core::ptr::null_mut();
    let mut pElement: PCLIP;
    let mut pWinStaObj: PWINSTATION_OBJECT;
    let mut uSourceFmt: UINT = fmt;

    // Exclusive: synthesizing creates objects and stores them in the element.
    UserEnterExclusive();

    'cleanup: {
        pWinStaObj = IntGetWinStaForCbAccess();
        if pWinStaObj.is_null() {
            break 'cleanup;
        }

        if IntIsClipboardOpenByMe(pWinStaObj) == 0 {
            EngSetLastError(ERROR_CLIPBOARD_NOT_OPEN);
            break 'cleanup;
        }

        pElement = IntGetFormatElement(pWinStaObj, fmt);
        if pElement.is_null() {
            break 'cleanup;
        }

        if (*pElement).hData == 1 as HANDLE || (*pElement).hData == 2 as HANDLE {
            match fmt {
                x if x == CF_UNICODETEXT as UINT
                    || x == CF_TEXT as UINT
                    || x == CF_OEMTEXT as UINT =>
                {
                    uSourceFmt = CF_UNICODETEXT as UINT;
                    pElement = IntGetFormatElement(pWinStaObj, uSourceFmt);
                    if (*pElement).hData == 1 as HANDLE || (*pElement).hData == 2 as HANDLE {
                        uSourceFmt = CF_TEXT as UINT;
                        pElement = IntGetFormatElement(pWinStaObj, uSourceFmt);
                    }
                    if (*pElement).hData == 1 as HANDLE || (*pElement).hData == 2 as HANDLE {
                        uSourceFmt = CF_OEMTEXT as UINT;
                        pElement = IntGetFormatElement(pWinStaObj, uSourceFmt);
                    }
                }
                x if IMAGE_FORMATS.contains(&x) => {
                    IntSynthesizeImage(pWinStaObj, fmt);
                    pElement = IntGetFormatElement(pWinStaObj, fmt);
                    if pElement.is_null() || !is_rendered((*pElement).hData) {
                        break 'cleanup;
                    }
                }
                x if x == CF_METAFILEPICT as UINT => {
                    uSourceFmt = CF_ENHMETAFILE as UINT;
                    pElement = IntGetFormatElement(pWinStaObj, uSourceFmt);
                }
                x if x == CF_ENHMETAFILE as UINT => {
                    uSourceFmt = CF_METAFILEPICT as UINT;
                    pElement = IntGetFormatElement(pWinStaObj, uSourceFmt);
                }
                _ => {}
            }
        }

        if !pElement.is_null()
            && (*pElement).hData == 0 as HANDLE
            && !(*pWinStaObj).spwndClipOwner.is_null()
        {
            IntRequestFormat(pWinStaObj, uSourceFmt);

            pElement = IntGetFormatElement(pWinStaObj, uSourceFmt);
        }

        if pElement.is_null() || (*pElement).hData == 0 as HANDLE {
            break 'cleanup;
        }

        // _SEH2_TRY { ProbeForWrite(pgcd, sizeof(*pgcd), 1); pgcd->... = ..; }
        // _SEH2_EXCEPT { SetLastNtError(code); } -- hRet stays NULL on a fault.
        // Each store is fault-tolerant: the probe proves where pgcd is, not
        // that it stays mapped.
        let gcd_result: Result<(), NTSTATUS> = (|| {
            crate::safe_user_io::probe_for_write(
                pgcd as *mut core::ffi::c_void,
                core::mem::size_of::<GETCLIPBDATA>(),
                1,
            )?;
            ntkrnl_sys::probe::write_back(core::ptr::addr_of_mut!((*pgcd).uFmtRet), (*pElement).fmt)?;
            ntkrnl_sys::probe::write_back(
                core::ptr::addr_of_mut!((*pgcd).fGlobalHandle),
                (*pElement).fGlobalHandle,
            )?;

            if fmt == CF_TEXT as UINT {
                let pLocaleEl: PCLIP = IntGetFormatElement(pWinStaObj, CF_LOCALE as UINT);
                if !pLocaleEl.is_null() && (*pLocaleEl).hData != 0 as HANDLE {
                    ntkrnl_sys::probe::write_back(
                        core::ptr::addr_of_mut!((*pgcd).__bindgen_anon_1.hLocale),
                        (*pLocaleEl).hData,
                    )?;
                }
            } else if fmt == CF_BITMAP as UINT {
                let pPaletteEl: PCLIP = IntGetFormatElement(pWinStaObj, CF_PALETTE as UINT);
                if !pPaletteEl.is_null() && (*pPaletteEl).hData != 0 as HANDLE {
                    ntkrnl_sys::probe::write_back(
                        core::ptr::addr_of_mut!((*pgcd).__bindgen_anon_1.hPalette),
                        (*pPaletteEl).hData,
                    )?;
                }
            }
            Ok(())
        })();
        if let Err(st) = gcd_result {
            SetLastNtError(st);
            break 'cleanup;
        }

        hRet = (*pElement).hData;
    }

    if !pWinStaObj.is_null() {
        ObDereferenceObject(pWinStaObj as *mut _);
    }

    UserLeave();

    hRet
}
#[no_mangle]
pub unsafe extern "system" fn UserSetClipboardData(
    fmt: UINT,
    hData: HANDLE,
    scd: PSETCLIPBDATA,
) -> HANDLE {
    let mut hRet: HANDLE = core::ptr::null_mut();
    let pWinStaObj: PWINSTATION_OBJECT;

    'cleanup: {
        pWinStaObj = IntGetWinStaForCbAccess();
        if pWinStaObj.is_null() {
            break 'cleanup;
        }

        if fmt == 0 || (*pWinStaObj).ptiClipLock.is_null() {
            EngSetLastError(ERROR_CLIPBOARD_NOT_OPEN);
            break 'cleanup;
        }

        if (*scd).fIncSerialNumber != 0 {
            (*pWinStaObj).iClipSerialNumber += 1;
        }

        if !hData.is_null() {
            // The clipboard keeps these after the process that set them has exited. A DIB
            // section stays that process's own, as on Windows: only there are its pixels
            // mapped. Others get the CF_DIB made from it.
            let bDibSection = fmt == CF_BITMAP && is_dib_section(hData as HBITMAP);
            if (fmt == CF_BITMAP && !bDibSection) || fmt == CF_PALETTE {
                GreSetObjectOwner(hData, GDI_OBJ_HMGR_PUBLIC);
            }

            IntAddFormatedData(
                pWinStaObj,
                fmt,
                hData,
                (*scd).fGlobalHandle as BOOLEAN,
                0,
            );

            // Rendered on demand: CF_DIB was already promised, and the process that asks for
            // it cannot read these pixels.
            let pDib = IntGetFormatElement(pWinStaObj, CF_DIB);
            if bDibSection && !pDib.is_null() && (*pDib).hData == DATA_SYNTH_KRNL {
                let hDib = IntSynthesizeDib(hData as HBITMAP);
                if !hDib.is_null() {
                    (*pDib).hData = hDib;
                    (*pDib).fGlobalHandle = 1;
                }
            }
        } else {
            IntAddFormatedData(pWinStaObj, fmt, core::ptr::null_mut(), 0, 0);
        }

        // Every set changes the clipboard, a delayed-render placeholder included, except
        // the owner answering WM_RENDERFORMAT (wine-10 server set_clipboard_data: `if
        // (!clipboard->rendering) clipboard->seqno++`). The C bumped only for real data,
        // and user32 never asked, so OleFlushClipboard rendering every format left the
        // number unchanged and OleGetClipboard kept handing out the stale snapshot.
        if (*scd).fIncSerialNumber != 0 && (*pWinStaObj).fInDelayedRendering() == 0 {
            (*pWinStaObj).iClipSequenceNumber += 1;
            // The viewers hear of the same changes, and only of those.
            (*pWinStaObj).set_fClipboardChanged(1);
        }

        hRet = hData;
    }

    if !pWinStaObj.is_null() {
        ObDereferenceObject(pWinStaObj as *mut _);
    }

    hRet
}
#[no_mangle]
pub unsafe extern "system" fn NtUserSetClipboardData(
    fmt: UINT,
    hData: HANDLE,
    pUnsafeScd: PSETCLIPBDATA,
) -> HANDLE {
    let mut scd: SETCLIPBDATA = core::mem::zeroed();
    let hRet: HANDLE;

    TRACE!(
        b"NtUserSetClipboardData(%x %p %p)\n\0".as_ptr() as *const i8,
        fmt,
        hData,
        pUnsafeScd,
    );

    {
        let __SehStatus = SafeProbeForRead(
            pUnsafeScd as *mut core::ffi::c_void,
            core::mem::size_of::<SETCLIPBDATA>() as _,
            1,
        );
        if !NT_SUCCESS(__SehStatus) {
            SetLastNtError(__SehStatus);
            return core::ptr::null_mut();
        }
    }
    // The probe VALIDATES only; this capture is the access. Upstream wraps the probe
    // and the copy in one _SEH2_TRY whose handler sets the last error and returns NULL.
    if !crate::copy::capture_from_user(
        core::ptr::addr_of_mut!(scd) as *mut core::ffi::c_void,
        pUnsafeScd as *const core::ffi::c_void,
        core::mem::size_of::<SETCLIPBDATA>(),
    ) {
        SetLastNtError(STATUS_ACCESS_VIOLATION);
        return core::ptr::null_mut();
    }

    UserEnterExclusive();

    hRet = UserSetClipboardData(fmt, hData, core::ptr::addr_of_mut!(scd));

    UserLeave();

    hRet
}
#[no_mangle]
pub unsafe extern "system" fn NtUserSetClipboardViewer(hWndNewViewer: HWND) -> HWND {
    let mut hWndNext: HWND = core::ptr::null_mut();
    let mut pWinStaObj: PWINSTATION_OBJECT;
    let pWindow: PWND;

    UserEnterExclusive();

    'cleanup: {
        pWinStaObj = IntGetWinStaForCbAccess();
        if pWinStaObj.is_null() {
            break 'cleanup;
        }

        pWindow = UserGetWindowObject(hWndNewViewer);
        if pWindow.is_null() {
            EngSetLastError(ERROR_INVALID_WINDOW_HANDLE);
            break 'cleanup;
        }

        if !(*pWinStaObj).spwndClipViewer.is_null() {
            hWndNext = UserHMGetHandle((*pWinStaObj).spwndClipViewer);
        }

        (*pWinStaObj).spwndClipViewer = pWindow;

        (*pWinStaObj).set_fClipboardChanged(0);
        IntNotifyClipboardViewer(pWinStaObj);
    }

    if !pWinStaObj.is_null() {
        ObDereferenceObject(pWinStaObj as *mut _);
    }

    UserLeave();

    hWndNext
}
#[no_mangle]
pub unsafe extern "system" fn NtUserGetClipboardSequenceNumber() -> DWORD {
    let mut dwRet: DWORD = 0;
    let pWinStaObj: PWINSTATION_OBJECT;

    UserEnterShared();

    'cleanup: {
        pWinStaObj = IntGetWinStaForCbAccess();
        if pWinStaObj.is_null() {
            break 'cleanup;
        }

        dwRet = (*pWinStaObj).iClipSequenceNumber as DWORD;

        ObDereferenceObject(pWinStaObj as *mut _);
    }

    UserLeave();

    dwRet
}
#[no_mangle]
pub unsafe extern "system" fn NtUserConvertMemHandle(
    pData: PVOID,
    cbData: DWORD,
) -> HANDLE {
    let mut hMem: HANDLE = core::ptr::null_mut();
    let pMemObj: PCLIPBOARDDATA;
    let mut Status: NTSTATUS;

    UserEnterExclusive();

    'cleanup: {
        // The object holds its head and the data; their sum has to fit its 32-bit size.
        let Some(cbObject) = (core::mem::size_of::<CLIPBOARDDATA>() as DWORD).checked_add(cbData)
        else {
            break 'cleanup;
        };

        /* Create Clipboard data object */
        pMemObj = UserCreateObject(
            gHandleTable,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            &mut hMem,
            TYPE_CLIPDATA,
            cbObject,
        ) as PCLIPBOARDDATA;
        if pMemObj.is_null() {
            break 'cleanup;
        }

        (*pMemObj).cbData = cbData;

        /* Copy data */
        // Signal the failure through Status, NOT by nulling pMemObj: the
        // UserDereferenceObject below runs unconditionally and dereferenced the null
        // we had just written -- a BSOD any user-mode caller could trigger with a bad
        // pData. Upstream feb9febaae3 (#7878) made the same split.
        Status = SafeProbeForRead(pData, cbData as _, 1);
        // The probe VALIDATES only; the memcpy is the access, and it reads the
        // caller's buffer. Signal a fault the same way, through Status.
        if NT_SUCCESS(Status)
            && !crate::copy::capture_from_user(
                core::ptr::addr_of_mut!((*pMemObj).Data) as *mut core::ffi::c_void,
                pData as *const core::ffi::c_void,
                cbData as usize,
            )
        {
            Status = STATUS_ACCESS_VIOLATION;
        }

        /* Release the extra reference (UserCreateObject added 2 references) */
        UserDereferenceObject(pMemObj as _);

        /* If we failed to copy data, remove handle */
        if !NT_SUCCESS(Status) {
            UserDeleteObject(hMem, TYPE_CLIPDATA);
            hMem = core::ptr::null_mut();
        }
    }

    UserLeave();

    hMem
}
#[cfg(target_arch = "x86")]
#[no_mangle]
pub unsafe extern "system" fn NtUserCreateLocalMemHandle(
    hMem: HANDLE,
    pData: PVOID,
    mut cbData: DWORD,
    pcbData: *mut DWORD,
) -> NTSTATUS {

    let pMemObj: PCLIPBOARDDATA;
    let mut Status: NTSTATUS = STATUS_SUCCESS;

    UserEnterShared();

    'cleanup: {
        /* Get Clipboard data object */
        pMemObj = UserGetObject(gHandleTable, hMem, TYPE_CLIPDATA) as PCLIPBOARDDATA;
        if pMemObj.is_null() {
            Status = STATUS_INVALID_HANDLE;
            break 'cleanup;
        }

        /* Don't overrun */
        if cbData > (*pMemObj).cbData {
            cbData = (*pMemObj).cbData;
        }

        /* Copy data to usermode */
        Status = SafeProbeForWrite(
            pcbData as PVOID,
            core::mem::size_of::<DWORD>() as ULONG,
            1,
        );
        if NT_SUCCESS(Status) {
            Status = SafeProbeForWrite(pData, cbData, 1);
        }
        // The probes VALIDATE only; the store and the copy below are the access.
        if NT_SUCCESS(Status) {
            if !pcbData.is_null() {
                let cb = (*pMemObj).cbData;
                if !crate::copy::publish_to_user(
                    pcbData as *mut core::ffi::c_void,
                    core::ptr::addr_of!(cb) as *const core::ffi::c_void,
                    core::mem::size_of_val(&cb),
                ) {
                    Status = STATUS_ACCESS_VIOLATION;
                }
            }

            if NT_SUCCESS(Status)
                && !crate::copy::publish_to_user(
                    pData as *mut core::ffi::c_void,
                    core::ptr::addr_of!((*pMemObj).Data) as *const core::ffi::c_void,
                    cbData as usize,
                )
            {
                Status = STATUS_ACCESS_VIOLATION;
            }
        }
    }

    UserLeave();

    Status
}

#[cfg(not(target_arch = "x86"))]
#[no_mangle]
pub unsafe extern "system" fn NtUserCreateLocalMemHandle(
    hMem: HANDLE,
    pData: PVOID,
    mut cbData: DWORD,
    pcbData: *mut DWORD,
) -> NTSTATUS {

    let pMemObj: PCLIPBOARDDATA;
    let mut Status: NTSTATUS = STATUS_SUCCESS;

    UserEnterShared();

    'cleanup: {
        /* Get Clipboard data object */
        pMemObj = UserGetObject(gHandleTable, hMem, TYPE_CLIPDATA) as PCLIPBOARDDATA;
        if pMemObj.is_null() {
            Status = STATUS_INVALID_HANDLE;
            break 'cleanup;
        }

        /* Don't overrun */
        if cbData > (*pMemObj).cbData {
            cbData = (*pMemObj).cbData;
        }

        /* Copy data to usermode */
        Status = SafeProbeForWrite(
            pcbData as PVOID,
            core::mem::size_of::<DWORD>() as _,
            1,
        );
        if NT_SUCCESS(Status) {
            Status = SafeProbeForWrite(pData, cbData as _, 1);
        }
        // The probes VALIDATE only; the store and the copy below are the access.
        if NT_SUCCESS(Status) {
            if !pcbData.is_null() {
                let cb = (*pMemObj).cbData;
                if !crate::copy::publish_to_user(
                    pcbData as *mut core::ffi::c_void,
                    core::ptr::addr_of!(cb) as *const core::ffi::c_void,
                    core::mem::size_of_val(&cb),
                ) {
                    Status = STATUS_ACCESS_VIOLATION;
                }
            }

            if NT_SUCCESS(Status)
                && !crate::copy::publish_to_user(
                    pData as *mut core::ffi::c_void,
                    core::ptr::addr_of!((*pMemObj).Data) as *const core::ffi::c_void,
                    cbData as usize,
                )
            {
                Status = STATUS_ACCESS_VIOLATION;
            }
        }
    }

    UserLeave();

    Status
}


// ABI-corrected extern decls — i386 calling-convention must match the
// definition; a flat extern "C" decl of a stdcall/fastcall fn is UB -> ud2.
#[cfg(target_arch = "x86")]
extern "fastcall" {
    fn DIB_BitmapInfoSize(info: *const BITMAPINFO, coloruse: WORD) -> INT;
    fn DIB_ConvertBitmapInfo(bmi: *const BITMAPINFO, Usage: DWORD) -> *mut BITMAPINFO;
}
