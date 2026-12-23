use win32k_sys::win32k::*;
// One declaration per external symbol: the variant matching the C prototype.
use crate::windows::message::GlobalAlloc;
// ntdll Rtl* heap/string helpers + RtlGetProcessHeap inline live in the substrate.
use crate::internal::{
    RtlAllocateHeap, RtlCreateUnicodeStringFromAsciiz, RtlFreeHeap, RtlFreeUnicodeString,
    RtlGetProcessHeap, RtlInitUnicodeString,
};
// NtUserx* syscall forwarder.
use crate::ntwrapper::NtUserxEnumClipboardFormats;
#[allow(unused_imports)]
use core::ffi::c_void;

// ERR/FIXME debug-channel macros — no-ops (WINE_DEFAULT_DEBUG_CHANNEL).

const CP_ACP: UINT = 0;
// Windows hands out the memory it made for clipboard data as fixed (Wine's clipboard test).
const GMEM_FIXED: UINT = 0x0000;
const GMEM_DDESHARE: UINT = 0x2000;

// kernel32 / gdi32 imports (extern "system" = stdcall on i386).
extern "system" {
    fn GdiConvertEnhMetaFile(h: HANDLE) -> HANDLE;
    fn GdiConvertMetaFilePict(h: HANDLE) -> HANDLE;
    fn GdiCreateLocalEnhMetaFile(h: HANDLE) -> HANDLE;
    fn GdiCreateLocalMetaFilePict(h: HANDLE) -> HANDLE;
    fn DeleteEnhMetaFile(h: HANDLE) -> BOOL;
    fn DeleteMetaFile(h: HANDLE) -> BOOL;
    fn GlobalLock(h: HANDLE) -> LPVOID;
    fn GlobalSize(h: HANDLE) -> SIZE_T;
    fn GlobalUnlock(h: HANDLE) -> i32;
    fn GlobalFree(h: HANDLE) -> HANDLE;
    fn GlobalHandle(pMem: LPCVOID) -> HANDLE;
    fn SetLastError(dwErrCode: DWORD);
    fn GetCurrentProcessId() -> DWORD;
    fn GetWindowThreadProcessId(hWnd: HWND, lpdwProcessId: *mut DWORD) -> DWORD;
    fn OemToCharBuffA(lpszSrc: LPCSTR, lpszDst: LPSTR, cchDstLength: DWORD) -> BOOL;
    fn CharToOemBuffA(lpszSrc: LPCSTR, lpszDst: LPSTR, cchDstLength: DWORD) -> BOOL;
    fn WideCharToMultiByte( CodePage: UINT, dwFlags: DWORD, lpWideCharStr: LPCWSTR, cchWideChar: core::ffi::c_int, lpMultiByteStr: LPSTR, cbMultiByte: core::ffi::c_int, lpDefaultChar: LPCSTR, lpUsedDefaultChar: *mut core::ffi::c_int, ) -> core::ffi::c_int;
    fn MultiByteToWideChar( CodePage: UINT, dwFlags: DWORD, lpMultiByteStr: LPCSTR, cbMultiByte: core::ffi::c_int, lpWideCharStr: LPWSTR, cchWideChar: core::ffi::c_int, ) -> core::ffi::c_int;
}

// ---- file-scope preamble (translated) ----
pub type GdiConvertMetaFilePictFn = unsafe extern "system" fn(HANDLE) -> HANDLE;
pub type GdiConvertEnhMetaFileFn = unsafe extern "system" fn(HANDLE) -> HANDLE;
pub type GdiCreateLocalEnhMetaFileFn = unsafe extern "system" fn(HANDLE) -> HANDLE;
pub type GdiCreateLocalMetaFilePictFn = unsafe extern "system" fn(HANDLE) -> HANDLE;

#[no_mangle]
pub unsafe extern "system" fn OpenClipboard(hWndNewOwner: HWND) -> BOOL {
    let bRet = NtUserOpenClipboard(hWndNewOwner, 0);
    if bRet != 0 {
        // The handles this process gave to or got from the clipboard stay valid until it next
        // opens a clipboard that belongs to another process.
        let mut owner_pid: DWORD = 0;
        let owner = NtUserGetClipboardOwner();
        if !owner.is_null() {
            GetWindowThreadProcessId(owner, &mut owner_pid);
        }
        if owner_pid != GetCurrentProcessId() {
            let cache = core::ptr::addr_of_mut!(CACHED_FORMATS) as *mut CachedFormat;
            for i in 0..CACHE_LEN {
                if (*cache.add(i)).format != 0 {
                    (*cache.add(i)).owned = true;
                    cache_drop(cache.add(i));
                }
            }
        }
    }
    bRet
}

#[no_mangle]
pub unsafe extern "system" fn EnumClipboardFormats(format: UINT) -> UINT {
    SetLastError(NO_ERROR);
    NtUserxEnumClipboardFormats(format)
}

#[no_mangle]
pub unsafe extern "system" fn GetClipboardFormatNameA(
    format: UINT,
    lpszFormatName: LPSTR,
    cchMaxCount: core::ffi::c_int,
) -> INT {
    let lpBuffer: LPWSTR = RtlAllocateHeap(
        RtlGetProcessHeap(),
        0,
        (cchMaxCount as SIZE_T) * core::mem::size_of::<WCHAR>() as SIZE_T,
    ) as LPWSTR;
    if lpBuffer.is_null() {
        SetLastError(ERROR_OUTOFMEMORY);
        return 0;
    }

    let mut Length: INT = NtUserGetClipboardFormatName(format, lpBuffer, cchMaxCount);

    if Length != 0 {
        if WideCharToMultiByte(
            CP_ACP,
            0,
            lpBuffer,
            Length,
            lpszFormatName,
            cchMaxCount,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
        ) == 0
        {
            Length = 0;
        }
        *lpszFormatName.offset(Length as isize) = 0;
    }

    RtlFreeHeap(RtlGetProcessHeap(), 0, lpBuffer as PVOID);
    Length
}

#[no_mangle]
pub unsafe extern "system" fn GetClipboardFormatNameW(
    uFormat: UINT,
    lpszFormatName: LPWSTR,
    cchMaxCount: INT,
) -> INT {
    NtUserGetClipboardFormatName(uFormat, lpszFormatName, cchMaxCount)
}

#[no_mangle]
pub unsafe extern "system" fn RegisterClipboardFormatA(lpszFormat: LPCSTR) -> UINT {
    let ret: UINT;
    let mut usFormat: _UNICODE_STRING = core::mem::zeroed();

    if lpszFormat.is_null() {
        SetLastError(ERROR_INVALID_PARAMETER);
        return 0;
    }

    if *lpszFormat == 0 {
        SetLastError(ERROR_INVALID_NAME);
        return 0;
    }

    if RtlCreateUnicodeStringFromAsciiz(&mut usFormat, lpszFormat as *mut i8) == 0 {
        SetLastError(ERROR_NOT_ENOUGH_MEMORY);
        return 0;
    }

    ret = NtUserRegisterWindowMessage(&mut usFormat);

    RtlFreeUnicodeString(&mut usFormat);

    ret
}

#[no_mangle]
pub unsafe extern "system" fn RegisterClipboardFormatW(lpszFormat: LPCWSTR) -> UINT {
    let mut usFormat: _UNICODE_STRING = core::mem::zeroed();

    if lpszFormat.is_null() {
        SetLastError(ERROR_INVALID_PARAMETER);
        return 0;
    }

    if *lpszFormat == 0 {
        SetLastError(ERROR_INVALID_NAME);
        return 0;
    }

    RtlInitUnicodeString(&mut usFormat, lpszFormat);
    NtUserRegisterWindowMessage(&mut usFormat)
}

unsafe fn IntSynthesizeMultiByte(pwStr: PVOID, cbStr: DWORD, bOem: BOOL) -> PVOID {

    const CP_ACP: UINT = 0;
    const CP_OEMCP: UINT = 1;

    let hGlobal: HANDLE;
    let pGlobal: PVOID;
    let cbGlobal: core::ffi::c_int;

    cbGlobal = WideCharToMultiByte(
        if bOem != 0 { CP_OEMCP } else { CP_ACP },
        0,
        pwStr as LPCWSTR,
        (cbStr / core::mem::size_of::<u16>() as DWORD) as core::ffi::c_int,
        core::ptr::null_mut(),
        0,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    );

    hGlobal = GlobalAlloc(GMEM_DDESHARE | GMEM_FIXED, cbGlobal as SIZE_T);
    if hGlobal.is_null() {
        return core::ptr::null_mut();
    }

    pGlobal = GlobalLock(hGlobal);
    WideCharToMultiByte(
        if bOem != 0 { CP_OEMCP } else { CP_ACP },
        0,
        pwStr as LPCWSTR,
        (cbStr / core::mem::size_of::<u16>() as DWORD) as core::ffi::c_int,
        pGlobal as LPSTR,
        cbGlobal,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    );
    // Terminated even where the conversion was not: half a character can end up last.
    if cbGlobal > 0 && !pGlobal.is_null() {
        *(pGlobal as *mut u8).add(cbGlobal as usize - 1) = 0;
    }
    pGlobal
}

unsafe fn IntSynthesizeWideChar(pwStr: PVOID, cbStr: DWORD, bOem: BOOL) -> PVOID {

    const CP_ACP: UINT = 0;
    const CP_OEMCP: UINT = 1;

    let codepage = if bOem != 0 { CP_OEMCP } else { CP_ACP };

    let cbGlobal: INT = MultiByteToWideChar(
        codepage,
        0,
        pwStr as LPCSTR,
        cbStr as core::ffi::c_int,
        core::ptr::null_mut(),
        0,
    ) * core::mem::size_of::<u16>() as core::ffi::c_int;

    let hGlobal: HANDLE = GlobalAlloc(GMEM_DDESHARE | GMEM_FIXED, cbGlobal as SIZE_T);
    if hGlobal.is_null() {
        return core::ptr::null_mut();
    }

    let pGlobal: PVOID = GlobalLock(hGlobal);
    MultiByteToWideChar(
        codepage,
        0,
        pwStr as LPCSTR,
        cbStr as core::ffi::c_int,
        pGlobal as LPWSTR,
        cbGlobal / core::mem::size_of::<u16>() as core::ffi::c_int,
    );
    pGlobal
}

// ---- local handle cache --------------------------------------------------------------
//
// win32k keeps a COPY of HGLOBAL clipboard data, so GetClipboardData has to build a local
// handle from it. The C built a fresh one on every call and never freed it: the owner got
// back a different handle from the one it passed to SetClipboardData, and each call leaked
// a copy. Windows (and wine-10's win32u cached_formats) hand back the same handle until
// the data changes, which ole32's clipboard test checks (h == hblob, before and after
// OleFlushClipboard). Key each format by the win32k handle it currently holds: a new
// SetClipboardData or an EmptyClipboard gives the format a new server handle, and the
// stale local copy is freed if we made it. A handle the APPLICATION passed in belongs to
// the clipboard from then on: it is freed when this process replaces it, or opens a
// clipboard another process owns (OpenClipboard), as on Windows.
//
// No lock: every update follows a successful NtUser{Get,Set}ClipboardData, and win32k
// fails those unless the calling thread has the clipboard open, which serialises them.

#[derive(Clone, Copy)]
struct CachedFormat {
    format: UINT,
    server: HANDLE,
    local: HANDLE,
    owned: bool,
}

const CACHE_LEN: usize = 64;
const EMPTY_SLOT: CachedFormat = CachedFormat {
    format: 0,
    server: core::ptr::null_mut(),
    local: core::ptr::null_mut(),
    owned: false,
};
static mut CACHED_FORMATS: [CachedFormat; CACHE_LEN] = [EMPTY_SLOT; CACHE_LEN];

unsafe fn cache_slot(format: UINT) -> *mut CachedFormat {
    let cache = core::ptr::addr_of_mut!(CACHED_FORMATS) as *mut CachedFormat;
    for i in 0..CACHE_LEN {
        if (*cache.add(i)).format == format {
            return cache.add(i);
        }
    }
    core::ptr::null_mut()
}

#[repr(C)]
struct MetaFilePict {
    mm: i32,
    xExt: i32,
    yExt: i32,
    hMF: HANDLE,
}

/// Frees the data of `format`. The application may have freed it already.
unsafe fn free_local(format: UINT, local: HANDLE) {
    match format {
        CF_DSPENHMETAFILE | CF_ENHMETAFILE => {
            DeleteEnhMetaFile(local);
        }
        CF_DSPMETAFILEPICT | CF_METAFILEPICT => {
            if GlobalSize(local) < core::mem::size_of::<MetaFilePict>() as SIZE_T {
                return;
            }
            let pict = GlobalLock(local) as *const MetaFilePict;
            if !pict.is_null() {
                DeleteMetaFile((*pict).hMF);
                GlobalUnlock(local);
            }
            GlobalFree(local);
        }
        _ => {
            GlobalFree(local);
        }
    }
}

unsafe fn cache_drop(slot: *mut CachedFormat) {
    if (*slot).owned {
        free_local((*slot).format, (*slot).local);
    }
    *slot = EMPTY_SLOT;
}

/// The local handle for `format` if win32k still holds the data it was made from.
unsafe fn cache_lookup(format: UINT, server: HANDLE) -> HANDLE {
    let slot = cache_slot(format);
    if slot.is_null() {
        return core::ptr::null_mut();
    }
    if (*slot).server == server {
        return (*slot).local;
    }
    cache_drop(slot);
    core::ptr::null_mut()
}

unsafe fn cache_store(format: UINT, server: HANDLE, local: HANDLE, owned: bool) {
    let mut slot = cache_slot(format);
    if !slot.is_null() {
        if (*slot).local == local {
            (*slot).server = server;
            return;
        }
        cache_drop(slot);
    } else {
        slot = cache_slot(0);
        if slot.is_null() {
            return; // full: the handle simply is not reused
        }
    }
    *slot = CachedFormat { format, server, local, owned };
}

/// The application handed `local` to the clipboard: GetClipboardData returns that same handle,
/// and the one it replaces is the clipboard's to free.
unsafe fn cache_set(format: UINT, server: HANDLE, local: HANDLE) {
    let old = cache_slot(format);
    if !old.is_null() && (*old).local != local {
        (*old).owned = true;
    }
    cache_store(format, server, local, false);
}

/// Text on the clipboard always ends in a NUL, over its last character if need be. False for
/// Unicode text too short to hold one.
fn terminate_text(format: UINT, text: &mut [u8]) -> bool {
    let nul = match format {
        CF_TEXT | CF_OEMTEXT => 1,
        CF_UNICODETEXT if text.len() < 2 => return false,
        CF_UNICODETEXT => 2,
        _ => return true,
    };
    let end = text.len();
    text[end.saturating_sub(nul)..].fill(0);
    true
}

#[no_mangle]
pub unsafe extern "system" fn GetClipboardData(uFormat: UINT) -> HANDLE {
    let mut hData: HANDLE = core::ptr::null_mut();
    let mut pData: PVOID = core::ptr::null_mut();
    let mut cbData: DWORD = 0;
    let mut gcd: GETCLIPBDATA = core::mem::zeroed();

    hData = NtUserGetClipboardData(uFormat, &mut gcd);
    if hData.is_null() {
        return core::ptr::null_mut();
    }

    let is_metafile =
        matches!(uFormat, CF_DSPMETAFILEPICT | CF_METAFILEPICT | CF_DSPENHMETAFILE | CF_ENHMETAFILE);

    // Keyed by the handle win32k returned, so it also serves a metafile converted from the
    // other kind.
    if is_metafile || (gcd.fGlobalHandle != 0 && gcd.uFmtRet == uFormat) {
        let cached = cache_lookup(uFormat, hData);
        if !cached.is_null() {
            return cached;
        }
    }

    if is_metafile {
        let local = if matches!(uFormat, CF_DSPMETAFILEPICT | CF_METAFILEPICT) {
            GdiCreateLocalMetaFilePict(hData)
        } else {
            GdiCreateLocalEnhMetaFile(hData)
        };
        if !local.is_null() {
            cache_store(uFormat, hData, local, true);
        }
        return local;
    }

    if gcd.fGlobalHandle != 0 {
        let hGlobal: HANDLE;

        NtUserCreateLocalMemHandle(hData, core::ptr::null_mut(), 0, &mut cbData);
        hGlobal = GlobalAlloc(GMEM_DDESHARE | GMEM_FIXED, cbData as SIZE_T);
        pData = GlobalLock(hGlobal);
        NtUserCreateLocalMemHandle(hData, pData, cbData, core::ptr::null_mut());
        if gcd.uFmtRet == uFormat {
            cache_store(uFormat, hData, hGlobal, true);
        }
        hData = hGlobal;
    }

    if gcd.uFmtRet != uFormat {
        let mut scd: SETCLIPBDATA = core::mem::zeroed();
        let mut hNewData: HANDLE = core::ptr::null_mut();
        let mut pNewData: PVOID = core::ptr::null_mut();

        match uFormat {
            CF_TEXT => {
                if gcd.uFmtRet == CF_UNICODETEXT {
                    pNewData = IntSynthesizeMultiByte(pData, cbData, (uFormat == CF_OEMTEXT) as BOOL);
                } else {
                    OemToCharBuffA(pData as LPCSTR, pData as LPSTR, cbData);
                }
            }
            CF_OEMTEXT => {
                if gcd.uFmtRet == CF_UNICODETEXT {
                    pNewData = IntSynthesizeMultiByte(pData, cbData, (uFormat == CF_OEMTEXT) as BOOL);
                } else {
                    CharToOemBuffA(pData as LPCSTR, pData as LPSTR, cbData);
                }
            }
            CF_UNICODETEXT => {
                pNewData = IntSynthesizeWideChar(pData, cbData, (gcd.uFmtRet == CF_OEMTEXT) as BOOL);
            }
            _ => {
                FIXME!("Format: %u != %u\n", uFormat, gcd.uFmtRet);
            }
        }

        if !pNewData.is_null() {
            hNewData = GlobalHandle(pNewData);
        }

        if !hNewData.is_null() {
            if !pData.is_null() {
                GlobalUnlock(hData);
                GlobalFree(hData);
            }
            hData = hNewData;
            pData = pNewData;
        }

        if !pData.is_null() {
            let hMem: HANDLE;

            scd.fGlobalHandle = 1;
            hMem = NtUserConvertMemHandle(pData, GlobalSize(hData) as DWORD);
            if !hMem.is_null() && NtUserSetClipboardData(uFormat, hMem, &mut scd) == hMem {
                cache_store(uFormat, hMem, hData, true);
            }
        } else if !hData.is_null() {
            NtUserSetClipboardData(uFormat, hData, &mut scd);
        }
    }

    if !pData.is_null() {
        GlobalUnlock(hData);
    }

    hData
}

#[no_mangle]
pub unsafe extern "system" fn SetClipboardData(uFormat: UINT, hMem: HANDLE) -> HANDLE {
    let dwSize: DWORD;
    let hGlobal: HANDLE;
    let pMem: LPVOID;
    let mut hRet: HANDLE = core::ptr::null_mut();
    let hTemp: HANDLE;
    // An application's SetClipboardData changes the clipboard: ask win32k to bump the
    // sequence number (the C passed FALSE, so GetClipboardSequenceNumber only ever moved
    // on EmptyClipboard). GetClipboardData's re-store of converted text keeps FALSE.
    let mut scd: SETCLIPBDATA = SETCLIPBDATA {
        fGlobalHandle: 0,
        fIncSerialNumber: 1,
    };

    if hMem.is_null() {
        return NtUserSetClipboardData(uFormat, core::ptr::null_mut(), &mut scd);
    }

    if hMem <= 4 as HANDLE {
        SetLastError(ERROR_INVALID_PARAMETER);
    } else if uFormat == CF_BITMAP || uFormat == CF_DSPBITMAP || uFormat == CF_PALETTE {
        hRet = NtUserSetClipboardData(uFormat, hMem, &mut scd);
    } else if uFormat == CF_DSPMETAFILEPICT || uFormat == CF_METAFILEPICT {
        hTemp = GdiConvertMetaFilePict(hMem);
        // NULL would promise to render the format later. The C did that, and reported success.
        if !hTemp.is_null() {
            hRet = NtUserSetClipboardData(uFormat, hTemp, &mut scd);
        }
        if !hRet.is_null() && hRet == hTemp {
            cache_set(uFormat, hTemp, hMem);
            hRet = hMem;
        }
    } else if uFormat == CF_DSPENHMETAFILE || uFormat == CF_ENHMETAFILE {
        hTemp = GdiConvertEnhMetaFile(hMem);
        // NULL would promise to render the format later. The C did that, and reported success.
        if !hTemp.is_null() {
            hRet = NtUserSetClipboardData(uFormat, hTemp, &mut scd);
        }
        if !hRet.is_null() && hRet == hTemp {
            cache_set(uFormat, hTemp, hMem);
            hRet = hMem;
        }
    } else {
        pMem = GlobalLock(hMem);
        dwSize = GlobalSize(hMem) as DWORD; // the C truncates into its DWORD dwSize too

        // Every other format is global memory: a handle that cannot be locked is refused.
        if !pMem.is_null()
            && !terminate_text(uFormat, core::slice::from_raw_parts_mut(pMem as *mut u8, dwSize as usize))
        {
            GlobalUnlock(hMem);
            SetLastError(ERROR_INVALID_PARAMETER);
        } else if !pMem.is_null() {
            hGlobal = NtUserConvertMemHandle(pMem, dwSize);

            GlobalUnlock(hMem);

            if !hGlobal.is_null() {
                scd.fGlobalHandle = 1;
                hRet = NtUserSetClipboardData(uFormat, hGlobal, &mut scd);
            }

            if !hRet.is_null() && hRet == hGlobal {
                cache_set(uFormat, hGlobal, hMem);
                hRet = hMem;
            }
        } else {
            SetLastError(ERROR_INVALID_HANDLE);
        }
    }

    if hRet.is_null() {
        ERR!(
            "SetClipboardData(%u, %p) failed\n",
            uFormat,
            hMem,
        );
    }

    hRet
}

// win32k's NtUserCallHwnd routines for the listener list (win32k-rust clipboard.rs):
// outside the SimpleCallRoutines enum so no existing routine number moves.
const HWND_ROUTINE_ADDCLIPBOARDFORMATLISTENER: DWORD = 0xfffd_0060;
const HWND_ROUTINE_REMOVECLIPBOARDFORMATLISTENER: DWORD = 0xfffd_0061;

/// Registers `hwnd` to be posted WM_CLIPBOARDUPDATE whenever the clipboard contents
/// change. Fails with ERROR_INVALID_WINDOW_HANDLE for a bad window and
/// ERROR_INVALID_PARAMETER for one already registered.
#[no_mangle]
pub unsafe extern "system" fn AddClipboardFormatListener(hwnd: HWND) -> BOOL {
    NtUserCallHwnd(hwnd, HWND_ROUTINE_ADDCLIPBOARDFORMATLISTENER) as BOOL
}

#[no_mangle]
pub unsafe extern "system" fn RemoveClipboardFormatListener(hwnd: HWND) -> BOOL {
    NtUserCallHwnd(hwnd, HWND_ROUTINE_REMOVECLIPBOARDFORMATLISTENER) as BOOL
}

#[no_mangle]
pub unsafe extern "system" fn GetUpdatedClipboardFormats(
    lpuiFormats: PUINT,
    cFormats: UINT,
    pcFormatsOut: PUINT,
) -> BOOL {
    0
}
