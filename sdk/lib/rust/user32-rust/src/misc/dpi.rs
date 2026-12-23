//! misc/dpi.rs — per-DPI user32 entry points (Windows 10 surface).
//!
//! This machine has one monitor at the system DPI, so every "for DPI" query is the ordinary
//! system answer, scaled by `dpi/96` only where Wine scales (the size metrics). The process sets
//! its awareness once; a thread may have a context of its own. `dpi_context` has the values.
//!
//! A window keeps the context of the thread that created it, or its parent's
//! (`win32k_sys::window_dpi`), and its procedure runs in that context.
//!
//! GetDpiForSystem and GetDpiForWindow live in user32_vista-rust, which user32_vista.dll links
//! too, and ask the functions here.
use super::dpi_context as context;
use win32k_sys::win32k::*;
use win32k_sys::window_dpi;
use core::sync::atomic::{AtomicU32, Ordering};

extern "system" {
    fn TlsAlloc() -> DWORD;
    fn TlsFree(dwTlsIndex: DWORD) -> BOOL;
    fn TlsGetValue(dwTlsIndex: DWORD) -> PVOID;
    fn TlsSetValue(dwTlsIndex: DWORD, lpTlsValue: PVOID) -> BOOL;
    fn GetProcessId(Process: HANDLE) -> DWORD;
    fn GetCurrentProcessId() -> DWORD;
    fn GetLastError() -> DWORD;
    fn SetLastError(dwErrCode: DWORD);
    fn MulDiv(nNumber: INT, nNumerator: INT, nDenominator: INT) -> INT;
}
extern "C" {
    // user32_vista-rust/src/user32_vista/dpi.rs (linked into user32.dll).
    fn User32Vista_GetSystemDpi() -> UINT;
}

const USER_DEFAULT_SCREEN_DPI: INT = 96;
// winuser.h (_WIN32_WINNT >= 0x600); absent from the bindgen island.
const SM_CXPADDEDBORDER: u32 = 92;

/// The process's encoded context, 0 until it is set.
static PROCESS_CONTEXT: AtomicU32 = AtomicU32::new(0);

fn process_context() -> u32 {
    match PROCESS_CONTEXT.load(Ordering::Acquire) {
        0 => context::UNAWARE,
        set => set,
    }
}

fn system_dpi() -> u32 {
    unsafe { User32Vista_GetSystemDpi() }
}

fn decode(handle: DPI_AWARENESS_CONTEXT) -> Option<u32> {
    context::decode(handle as isize, system_dpi(), false)
}

fn encode(value: u32) -> DPI_AWARENESS_CONTEXT {
    value as usize as DPI_AWARENESS_CONTEXT
}

#[inline]
fn scale(v: INT, dpi: INT) -> INT {
    if dpi == USER_DEFAULT_SCREEN_DPI {
        return v;
    }
    unsafe { MulDiv(v, dpi, USER_DEFAULT_SCREEN_DPI) }
}

#[no_mangle]
pub extern "system" fn IsValidDpiAwarenessContext(context: DPI_AWARENESS_CONTEXT) -> BOOL {
    decode(context).is_some() as BOOL
}

#[no_mangle]
pub extern "system" fn AreDpiAwarenessContextsEqual(
    a: DPI_AWARENESS_CONTEXT,
    b: DPI_AWARENESS_CONTEXT,
) -> BOOL {
    match (decode(a), decode(b)) {
        (Some(x), Some(y)) => context::same(x, y) as BOOL,
        _ => 0,
    }
}

#[no_mangle]
pub extern "system" fn GetThreadDpiAwarenessContext() -> DPI_AWARENESS_CONTEXT {
    encode(thread_context())
}

#[no_mangle]
pub unsafe extern "system" fn GetWindowDpiAwarenessContext(hwnd: HWND) -> DPI_AWARENESS_CONTEXT {
    let window = crate::internal::ValidateHwnd(hwnd);
    if window.is_null() {
        return core::ptr::null_mut(); // LastError is ERROR_INVALID_WINDOW_HANDLE
    }
    let kind = window_dpi::from_ex_style2((*window).ExStyle2);
    encode(context::from_kind(kind, system_dpi()).unwrap_or_else(process_context))
}

/// What this thread passes to NtUserCreateWindowEx as the version it expects.
pub fn create_window_version(version: DWORD) -> DWORD {
    window_dpi::with_version(version, context::kind(thread_context()))
}

/// The thread is in a window's context until this is dropped, which puts back the thread's own
/// even if the window procedure changed it.
pub struct InWindowContext(Option<u32>);

impl InWindowContext {
    /// `window` may be null: a 32-bit process gets none with a message from the kernel.
    pub unsafe fn enter(window: PWND, hwnd: HWND) -> Self {
        let own = thread_dpi_override();
        let window = if window.is_null() { crate::internal::ValidateHwndNoErr(hwnd) } else { window };
        if !window.is_null() {
            let kind = window_dpi::from_ex_style2((*window).ExStyle2);
            // Asking for the system DPI takes a DC: only for a window that differs.
            if kind != 0 && kind != context::kind(thread_context()) {
                let error = GetLastError();
                if let Some(new) = context::from_kind(kind, system_dpi()) {
                    set_thread_dpi_override(Some(new));
                }
                SetLastError(error);
            }
        }
        Self(own)
    }
}

impl Drop for InWindowContext {
    fn drop(&mut self) {
        if thread_dpi_override() != self.0 {
            set_thread_dpi_override(self.0);
        }
    }
}

#[no_mangle]
pub unsafe extern "system" fn EnableNonClientDpiScaling(hwnd: HWND) -> BOOL {
    if crate::windows::window::IsWindow(hwnd) == 0 {
        SetLastError(ERROR_INVALID_WINDOW_HANDLE);
        return 0;
    }
    1
}

#[no_mangle]
pub unsafe extern "system" fn PhysicalToLogicalPoint(hwnd: HWND, lpPoint: *mut POINT) -> BOOL {
    // Single monitor, no virtualisation: physical and logical coordinates coincide.
    if crate::windows::window::IsWindow(hwnd) == 0 {
        SetLastError(ERROR_INVALID_WINDOW_HANDLE);
        return 0;
    }
    if lpPoint.is_null() {
        SetLastError(ERROR_INVALID_PARAMETER);
        return 0;
    }
    1
}

#[no_mangle]
pub unsafe extern "system" fn GetSystemMetricsForDpi(nIndex: INT, dpi: UINT) -> INT {
    let v = crate::misc::desktop::GetSystemMetrics(nIndex);
    if dpi == 0 {
        SetLastError(ERROR_INVALID_PARAMETER);
        return 0;
    }
    // The metrics Wine's get_system_metrics_for_dpi derives from DPI-dependent values.
    let scaled = match nIndex as u32 {
        SM_CXVSCROLL | SM_CYHSCROLL | SM_CYCAPTION | SM_CYVTHUMB | SM_CXHTHUMB | SM_CXICON
        | SM_CYICON | SM_CXCURSOR | SM_CYCURSOR | SM_CYMENU | SM_CXMIN | SM_CYMIN | SM_CXSIZE
        | SM_CYSIZE | SM_CXFRAME | SM_CYFRAME | SM_CXMINTRACK | SM_CYMINTRACK
        | SM_CXICONSPACING | SM_CYICONSPACING | SM_CXSMICON | SM_CYSMICON | SM_CYSMCAPTION
        | SM_CXSMSIZE | SM_CYSMSIZE | SM_CXMENUSIZE | SM_CYMENUSIZE | SM_CXMENUCHECK
        | SM_CYMENUCHECK | SM_CXPADDEDBORDER => true,
        _ => false,
    };
    if scaled { scale(v, dpi as INT) } else { v }
}

#[no_mangle]
pub unsafe extern "system" fn AdjustWindowRectExForDpi(
    lpRect: LPRECT,
    dwStyle: DWORD,
    bMenu: BOOL,
    dwExStyle: DWORD,
    dpi: UINT,
) -> BOOL {
    // Wine: the same frame arithmetic as AdjustWindowRectEx over the non-client
    // metrics FOR THIS DPI. It ignored `dpi` before, so a 192-DPI caller got
    // 96-DPI captions and borders (1440 user32:win `test_AWR_flags` checks).
    let mut ncm: NONCLIENTMETRICSW = core::mem::zeroed();
    ncm.cbSize = core::mem::size_of::<NONCLIENTMETRICSW>() as UINT;
    if SystemParametersInfoForDpi(
        SPI_GETNONCLIENTMETRICS,
        ncm.cbSize,
        &mut ncm as *mut NONCLIENTMETRICSW as PVOID,
        0,
        dpi,
    ) == 0
    {
        return 0;
    }
    crate::windows::nonclient::adjust_window_rect(lpRect, dwStyle, bMenu, dwExStyle, &ncm);
    1
}

#[no_mangle]
pub unsafe extern "system" fn SystemParametersInfoForDpi(
    uiAction: UINT,
    uiParam: UINT,
    pvParam: PVOID,
    fWinIni: UINT,
    dpi: UINT,
) -> BOOL {
    // Wine allows only these actions.
    match uiAction {
        SPI_GETICONMETRICS | SPI_GETNONCLIENTMETRICS | SPI_GETICONTITLELOGFONT => {}
        _ => {
            SetLastError(ERROR_INVALID_PARAMETER);
            return 0;
        }
    }
    if crate::misc::desktop::SystemParametersInfoW(uiAction, uiParam, pvParam, fWinIni) == 0 {
        return 0;
    }
    let dpi = if dpi == 0 { USER_DEFAULT_SCREEN_DPI } else { dpi as INT };
    if dpi != USER_DEFAULT_SCREEN_DPI && !pvParam.is_null() {
        match uiAction {
            SPI_GETNONCLIENTMETRICS => {
                let m = pvParam as *mut NONCLIENTMETRICSW;
                (*m).iBorderWidth = scale((*m).iBorderWidth, dpi);
                (*m).iScrollWidth = scale((*m).iScrollWidth, dpi);
                (*m).iScrollHeight = scale((*m).iScrollHeight, dpi);
                (*m).iCaptionWidth = scale((*m).iCaptionWidth, dpi);
                (*m).iCaptionHeight = scale((*m).iCaptionHeight, dpi);
                (*m).iSmCaptionWidth = scale((*m).iSmCaptionWidth, dpi);
                (*m).iSmCaptionHeight = scale((*m).iSmCaptionHeight, dpi);
                (*m).iMenuWidth = scale((*m).iMenuWidth, dpi);
                (*m).iMenuHeight = scale((*m).iMenuHeight, dpi);
                (*m).lfCaptionFont.lfHeight = scale((*m).lfCaptionFont.lfHeight, dpi);
                (*m).lfSmCaptionFont.lfHeight = scale((*m).lfSmCaptionFont.lfHeight, dpi);
                (*m).lfMenuFont.lfHeight = scale((*m).lfMenuFont.lfHeight, dpi);
                (*m).lfStatusFont.lfHeight = scale((*m).lfStatusFont.lfHeight, dpi);
                (*m).lfMessageFont.lfHeight = scale((*m).lfMessageFont.lfHeight, dpi);
            }
            SPI_GETICONMETRICS => {
                let m = pvParam as *mut ICONMETRICSW;
                (*m).iHorzSpacing = scale((*m).iHorzSpacing, dpi);
                (*m).iVertSpacing = scale((*m).iVertSpacing, dpi);
                (*m).lfFont.lfHeight = scale((*m).lfFont.lfHeight, dpi);
            }
            SPI_GETICONTITLELOGFONT => {
                let m = pvParam as *mut LOGFONTW;
                (*m).lfHeight = scale((*m).lfHeight, dpi);
            }
            _ => {}
        }
    }
    1
}

const TLS_OUT_OF_INDEXES_: DWORD = 0xFFFF_FFFF;

/// TLS slot holding this thread's own encoded context; NULL = none (the thread follows the
/// process).  Allocated lazily; an encoded context is never 0, so NULL is free.
static DPI_TLS: AtomicU32 = AtomicU32::new(TLS_OUT_OF_INDEXES_);

fn dpi_tls_index() -> Option<DWORD> {
    let cur = DPI_TLS.load(Ordering::Acquire);
    if cur != TLS_OUT_OF_INDEXES_ {
        return Some(cur);
    }
    let idx = unsafe { TlsAlloc() };
    if idx == TLS_OUT_OF_INDEXES_ {
        return None;
    }
    match DPI_TLS.compare_exchange(TLS_OUT_OF_INDEXES_, idx, Ordering::AcqRel, Ordering::Acquire) {
        Ok(_) => Some(idx),
        Err(winner) => {
            unsafe { TlsFree(idx) };
            Some(winner)
        }
    }
}

/// This thread's own context, if it has one.
fn thread_dpi_override() -> Option<u32> {
    let idx = DPI_TLS.load(Ordering::Acquire);
    if idx == TLS_OUT_OF_INDEXES_ {
        return None; // nobody has ever set one
    }
    // TlsGetValue clears the last error, which a window procedure's caller may still want.
    let own = unsafe {
        let error = GetLastError();
        let own = TlsGetValue(idx) as usize as u32;
        SetLastError(error);
        own
    };
    (own != 0).then_some(own)
}

fn set_thread_dpi_override(own: Option<u32>) -> bool {
    dpi_tls_index()
        .is_some_and(|idx| unsafe { TlsSetValue(idx, own.unwrap_or(0) as usize as PVOID) } != 0)
}

/// The context this thread is in.
fn thread_context() -> u32 {
    thread_dpi_override().unwrap_or_else(process_context)
}

/// Returns the PREVIOUS context, flagged if the thread was following the process. Setting a
/// flagged one goes back to that, whatever its other bits. NULL + ERROR_INVALID_PARAMETER for an
/// invalid context.
#[no_mangle]
pub unsafe extern "system" fn SetThreadDpiAwarenessContext(
    context: DPI_AWARENESS_CONTEXT,
) -> DPI_AWARENESS_CONTEXT {
    let Some(new) = context::decode(context as isize, system_dpi(), true) else {
        SetLastError(ERROR_INVALID_PARAMETER);
        return core::ptr::null_mut();
    };
    let own = thread_dpi_override();
    let prev = encode(own.unwrap_or_else(|| process_context() | context::FOLLOWS_PROCESS));
    let stored = (new & context::FOLLOWS_PROCESS == 0).then_some(new);
    if stored == own || set_thread_dpi_override(stored) {
        prev
    } else {
        core::ptr::null_mut() // LastError set by TlsAlloc or TlsSetValue
    }
}

/// DPI_AWARENESS_INVALID (-1) for an invalid context; V2 reports PER_MONITOR_AWARE and
/// GDISCALED reports UNAWARE, as Windows/Wine do.
#[no_mangle]
pub extern "system" fn GetAwarenessFromDpiAwarenessContext(
    context: DPI_AWARENESS_CONTEXT,
) -> DPI_AWARENESS {
    decode(context).map_or(context::AWARENESS_INVALID, context::awareness) as DPI_AWARENESS
}

/// 96 for unaware, the DPI it carries for system-aware, 0 for per-monitor.  DEVIATION: Wine
/// returns the garbage DPI bits of an arbitrary invalid value; we return 0.
#[no_mangle]
pub extern "system" fn GetDpiFromDpiAwarenessContext(context: DPI_AWARENESS_CONTEXT) -> UINT {
    decode(context).map_or(0, context::dpi)
}

/// Whether `process` is this one, or None if it is no process handle.
unsafe fn is_this_process(process: HANDLE) -> Option<bool> {
    if process.is_null() || process as isize == -1 {
        return Some(true);
    }
    match GetProcessId(process) {
        0 => None,
        pid => Some(pid == GetCurrentProcessId()),
    }
}

/// Current process (NULL, pseudo-handle or a real handle to ourselves): its awareness.  Any
/// other process: UNAWARE (Wine: "not supported on other process").  DEVIATION: an invalid
/// handle returns NULL with the GetProcessId error instead of UNAWARE.
#[no_mangle]
pub unsafe extern "system" fn GetDpiAwarenessContextForProcess(
    hProcess: HANDLE,
) -> DPI_AWARENESS_CONTEXT {
    match is_this_process(hProcess) {
        Some(true) => encode(process_context()),
        Some(false) => encode(context::UNAWARE),
        None => core::ptr::null_mut(),
    }
}

/// Whether the calling thread is DPI aware, for all the name says.
#[no_mangle]
pub extern "system" fn IsProcessDPIAware() -> BOOL {
    (context::awareness(thread_context()) != context::AWARENESS_UNAWARE) as BOOL
}

/// Works once per process: after that it is ERROR_ACCESS_DENIED, even for the same context.
#[no_mangle]
pub unsafe extern "system" fn SetProcessDpiAwarenessContext(
    context: DPI_AWARENESS_CONTEXT,
) -> BOOL {
    let error = match context::decode(context as isize, system_dpi(), true) {
        None => ERROR_INVALID_PARAMETER,
        Some(new) => {
            let new = new & !context::FOLLOWS_PROCESS;
            match PROCESS_CONTEXT.compare_exchange(0, new, Ordering::AcqRel, Ordering::Acquire) {
                Ok(_) => return 1,
                Err(_) => ERROR_ACCESS_DENIED,
            }
        }
    };
    SetLastError(error);
    0
}

#[no_mangle]
pub extern "system" fn SetProcessDPIAware() -> BOOL {
    let new = context::system_aware(system_dpi());
    let _ = PROCESS_CONTEXT.compare_exchange(0, new, Ordering::AcqRel, Ordering::Acquire);
    1
}

/// `awareness` is DPI_AWARENESS_UNAWARE, _SYSTEM_AWARE or _PER_MONITOR_AWARE: 0, 1, 2.
#[no_mangle]
pub unsafe extern "system" fn SetProcessDpiAwarenessInternal(awareness: DPI_AWARENESS) -> BOOL {
    let handle: isize = match awareness as i32 {
        value @ 0..=2 => -1 - value as isize,
        _ => 0, // refused as an invalid context
    };
    SetProcessDpiAwarenessContext(handle as DPI_AWARENESS_CONTEXT)
}

#[no_mangle]
pub unsafe extern "system" fn GetProcessDpiAwarenessInternal(
    process: HANDLE,
    awareness: *mut DPI_AWARENESS,
) -> BOOL {
    let value = match is_this_process(process) {
        Some(true) => context::awareness(process_context()),
        Some(false) => context::AWARENESS_UNAWARE,
        None => context::AWARENESS_INVALID,
    };
    *awareness = value as DPI_AWARENESS;
    if value == context::AWARENESS_INVALID {
        SetLastError(ERROR_INVALID_PARAMETER);
        return 0;
    }
    1
}

/// `kind` is a MONITOR_DPI_TYPE: effective, angular or raw. There is no scaling, so the first two
/// are the system DPI. The raw one needs the panel's size, which no driver tells us.
#[no_mangle]
pub unsafe extern "system" fn GetDpiForMonitorInternal(
    monitor: HMONITOR,
    kind: UINT,
    x: *mut UINT,
    y: *mut UINT,
) -> BOOL {
    const MDT_RAW_DPI: UINT = 2;
    if kind > MDT_RAW_DPI {
        SetLastError(ERROR_BAD_ARGUMENTS);
        return 0;
    }
    if x.is_null() || y.is_null() {
        SetLastError(ERROR_INVALID_ADDRESS);
        return 0;
    }
    let mut info: MONITORINFO = core::mem::zeroed();
    info.cbSize = size_of::<MONITORINFO>() as DWORD;
    if crate::misc::display::GetMonitorInfoW(monitor, &mut info) == 0 {
        return 0; // LastError is ERROR_INVALID_MONITOR_HANDLE
    }
    let dpi = if kind == MDT_RAW_DPI { 0 } else { system_dpi() };
    *x = dpi;
    *y = dpi;
    if dpi == 0 {
        SetLastError(ERROR_NOT_SUPPORTED);
        return 0;
    }
    1
}
