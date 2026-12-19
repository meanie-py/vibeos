//! msimtf-rust prelude — the single import surface the translated modules use.
//! Bridges the bindgen `types` island and the translated C. Anything bindgen leaves out
//! (CRT, inlines, sibling-C externs, hand-transcribed consts) is declared here ONCE.
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

pub use crate::types::*;
pub use core::ffi::{c_char, c_int, c_long, c_short, c_uchar, c_uint, c_ushort, c_void};
// C's `size_t`: bindgen spells it `usize` inline, so no island carries the name the C uses.
pub type size_t = usize;
// <stdint.h>/<stddef.h> names: no island allowlists those headers (ddraw used 26 of them).
// Fixed-width, so identical on every target; an island that does carry one shadows nothing
// (a glob import never conflicts with an item the prelude defines).
pub type int8_t = i8;
pub type int16_t = i16;
pub type int32_t = i32;
pub type int64_t = i64;
pub type uint8_t = u8;
pub type uint16_t = u16;
pub type uint32_t = u32;
pub type uint64_t = u64;
pub type intptr_t = isize;
pub type uintptr_t = usize;
pub type ptrdiff_t = isize;
pub use core::ptr::{addr_of, addr_of_mut};

// ================= debug ======================================================================
// The wine/debug.h channel (TRACE/ERR/WARN/FIXME): wine's own flag test on the default
// channel, then ros_dbg_log -- win32macros-rust's WINE_*! macros, which expand HERE (the
// channel storage and the ros_dbg_log extern are this crate's; `port resolve` writes them).
// MACROS, never out-of-line fns: an out-of-line wrapper is an optimization barrier that
// uncloaks latent ABI mismatches into ud2 (field manual §9.65).
#[macro_export] macro_rules! TRACE { ($($arg:tt)*) => { win32macros_rust::WINE_TRACE!($($arg)*) }; }
#[macro_export] macro_rules! ERR   { ($($arg:tt)*) => { win32macros_rust::WINE_ERR!($($arg)*) }; }
#[macro_export] macro_rules! WARN  { ($($arg:tt)*) => { win32macros_rust::WINE_WARN!($($arg)*) }; }
#[macro_export] macro_rules! FIXME { ($($arg:tt)*) => { win32macros_rust::WINE_FIXME!($($arg)*) }; }
pub use crate::{ERR, FIXME, TRACE, WARN};
// A Wine module's ReactOS-only TUs use reactos/debug.h too (crypt32's unixlib.c:
// `UNIMPLEMENTED;`), so the Wine prelude carries the ReactOS debug macros as well.
// reactos/debug.h DPRINT/UNIMPLEMENTED — MACROS, never out-of-line fns
// (field manual §9.65: an out-of-line no-op is an optimization barrier). debug_macros.py
// rewrites C's bare `UNIMPLEMENTED;` to `UNIMPLEMENTED!()`, so the prelude must have it.
// DPRINT1 and UNIMPLEMENTED PRINT in this DBG=1 tree, kernel and user mode alike: they come
// from win32macros-rust with the other macros. DPRINT is off, but its arguments still
// type-check (DBG_TYPECHECK: a never-called closure), so a stale one is a compile error
// rather than silently swallowed tokens.
#[macro_export] macro_rules! DPRINT {
    ($($arg:tt)*) => { ::win32macros_rust::DBG_TYPECHECK!($($arg)*) };
}
#[macro_export] macro_rules! UNIMPLEMENTED { () => { ::win32macros_rust::WINE_UNIMPLEMENTED!() }; }
#[macro_export] macro_rules! UNIMPLEMENTED_ONCE { () => {{ static __WARNED: ::core::sync::atomic::AtomicBool = ::core::sync::atomic::AtomicBool::new(false); if !__WARNED.swap(true, ::core::sync::atomic::Ordering::Relaxed) { $crate::UNIMPLEMENTED!() } }}; }
pub use crate::{DPRINT, UNIMPLEMENTED, UNIMPLEMENTED_ONCE};

// ================= CRT ========================================================================
// NEVER hand-write memcpy/memset/memmove/memcmp in Rust: LLVM folds any byte-copy loop back into
// a call to the function itself → infinite self-recursion → silent hang. Import them (AGENTS.md).
extern "C" {
    pub fn memcpy(dest: *mut c_void, src: *const c_void, n: usize) -> *mut c_void;
    pub fn memset(dest: *mut c_void, c: c_int, n: usize) -> *mut c_void;
    pub fn memmove(dest: *mut c_void, src: *const c_void, n: usize) -> *mut c_void;
    pub fn memcmp(a: *const c_void, b: *const c_void, n: usize) -> c_int;
}

// bindgen does not emit NULL (a macro) nor NT_SUCCESS (an inline).
pub const NULL: *mut c_void = core::ptr::null_mut();
#[inline(always)]
pub fn NT_SUCCESS(s: NTSTATUS) -> bool {
    s >= 0
}
// Translations reach for the C MACRO forms too (`NT_SUCCESS!(st)`, `CONTAINING_RECORD!(p, T, f)`)
// and a fresh crate otherwise starts with `cannot find macro` in every module that walks a list.
// Address arithmetic, so neither needs an `unsafe` context of its own.
#[macro_export] macro_rules! NT_SUCCESS { ($s:expr) => { (($s) as i32) >= 0 }; }
#[macro_export] macro_rules! CONTAINING_RECORD {
    // An indexed member (`Tail.Overlay.DriverContext[0]`): offsetof the array plus the
    // element stride, as clang folds it -- offset_of! refuses an index.
    ($addr:expr, $ty:ty, $($field:ident).+ [ $idx:expr ] $(,)?) => {{
        const fn __elem<T, const N: usize>(_: *const [T; N]) -> usize {
            core::mem::size_of::<T>()
        }
        let slot = core::mem::MaybeUninit::<$ty>::uninit();
        let stride = __elem(unsafe { core::ptr::addr_of!((*slot.as_ptr()).$($field).+) });
        (($addr) as usize - (core::mem::offset_of!($ty, $($field).+) + ($idx) as usize * stride))
            as *mut $ty
    }};
    // C's field argument is a member PATH (`Tail.Overlay.ListEntry`), and the model
    // often leaves a trailing comma after a multi-line call.
    ($addr:expr, $ty:ty, $($field:ident).+ $(,)?) => {
        (($addr) as usize - core::mem::offset_of!($ty, $($field).+)) as *mut $ty
    };
}
pub use crate::{CONTAINING_RECORD, NT_SUCCESS};
// The Win32 header macros, ported once in win32macros-rust, not per module.
pub use win32macros_rust::{ALIGN_UP, ARRAYSIZE, ARRAY_SIZE, ARRAY_SIZE_PACKED, ASSERT, C_ASSERT, CopyMemory, DBG_TYPECHECK, DBG_UNREFERENCED_LOCAL_VARIABLE, DECLARE_CONST_UNICODE_STRING, DPRINT1, DWLP_DLGPROC, DWLP_MSGRESULT, DWLP_USER, ERR_ON, FAILED_UNEXPECTEDLY, FD_SET, FD_ZERO, FIELD_OFFSET, FIXME_ON, GET_WHEEL_DELTA_WPARAM, GET_X_LPARAM, GET_Y_LPARAM, GetAValue, GetBValue, GetGValue, GetRValue, HIBYTE, HIWORD, HRESULT_FROM_WIN32, HandleToUlong, IDE_SET_ADVANCE_PIO_MODE, IDE_SET_DEFAULT_PIO_MODE, IDE_SET_MWDMA_MODE, IDE_SET_SWDMA_MODE, IDE_SET_UDMA_MODE, INVALID_HANDLE_VALUE, IS_INTRESOURCE, InitializeObjectAttributes, IntToPtr, InterlockedCompareExchange, InterlockedCompareExchangePointer, InterlockedDecrement, InterlockedDecrement64, InterlockedExchange, InterlockedExchangePointer, InterlockedIncrement, InterlockedIncrement64, IsContainerPartition, IsEqualGUID, IsFTPartition, IsRecognizedPartition, LANGIDFROMLCID, LOBYTE, LOWORD, LongToHandle, LongToPtr, MAKEINTATOM, MAKEINTRESOURCEA, MAKEINTRESOURCEW, MAKELANGID, MAKELCID, MAKELONG, MAKEWORD, MoveMemory, PAGE_ROUND_UP, PRIMARYLANGID, PtrToInt, PtrToLong, PtrToUint, PtrToUlong, RGB, RGBA, RTL_CONSTANT_STRING, RTL_CONTAINS_FIELD, RTL_FIELD_SIZE, RTL_NUMBER_OF, RTL_NUMBER_OF_FIELD, RTL_SIZEOF_THROUGH_FIELD, RtlCopyMemory, RtlFillMemory, RtlGetProcessHeap, RtlMoveMemory, RtlSecureZeroMemory, RtlZeroMemory, SORTIDFROMLCID, SRB_STATUS, SUBLANGID, SecureZeroMemory, TRACE_ON, UIntToPtr, ULongToHandle, ULongToPtr, UNICODE_NULL, UNIMPLEMENTED_DBGBREAK, UNREACHABLE, UNREFERENCED_PARAMETER, UintToPtr, UlongToHandle, UlongToPtr, WARN_ON, WINE_ERR, WINE_ERR_, WINE_FIXME, WINE_FIXME_, WINE_TRACE, WINE_TRACE_, WINE_UNIMPLEMENTED, WINE_WARN, WINE_WARN_, ZeroMemory, __FUNCTION__, __HRESULT_FROM_WIN32, __debugbreak, __p___argc, __p___argv, __p___wargv, __p__environ, __p__pgmptr, __p__wenviron, __p__wpgmptr, __va_call, __wine_dprintf, __wine_is_debug_on, _byteswap_uint64, _byteswap_ulong, _byteswap_ushort, _copysignf, _countof, acosf, array_len_raw, asinf, atan2f, atanf, ceilf, copysignf, cosf, coshf, debugstr_a, debugstr_an, debugstr_fourcc, debugstr_guid, debugstr_time, debugstr_variant, debugstr_vt, debugstr_w, debugstr_wn, expf, fabsf, floorf, fmax, fmaxf, fmin, fminf, fmodf, heap_alloc, heap_alloc_zero, heap_calloc, heap_free, heap_realloc, iswalnum, iswalpha, iswcntrl, iswdigit, iswgraph, iswlower, iswprint, iswpunct, iswspace, iswupper, iswxdigit, log10f, log2, log2f, logf, lrint, lrintf, powf, rint, rintf, round, roundf, sinf, sinhf, sqrtf, strlenW, tanf, tanhf, tolowerW, wide_bytes, wine_dbgstr_a, wine_dbgstr_fourcc, wine_dbgstr_guid, wine_dbgstr_longlong, wine_dbgstr_point, wine_dbgstr_rect, wine_dbgstr_variant, wine_dbgstr_vt, wine_dbgstr_w, wmemchr};
// <assert.h>-style `assert!`: win32macros_rust's, forwarded so it beats core's prelude `assert!`.
macro_rules! assert {
    ($($t:tt)*) => { ::win32macros_rust::assert!($($t)*) };
}

// The island re-exports the base NT identity: pub use ntdll_sys::nt::*;

// ==== port resolve: tree consensus (generated -- re-run `rustconv port resolve`) ====
extern "system" {
    pub fn GetProcessHeap() -> HANDLE; // aclui-rust/src/types_i386.rs // gen:8b50fa1e44f3
    pub fn HeapAlloc(arg1: HANDLE, arg2: DWORD, arg3: SIZE_T) -> PVOID; // aclui-rust/src/types_i386.rs // gen:3aaa7317691b
    pub fn HeapFree(arg1: HANDLE, arg2: DWORD, arg3: PVOID) -> BOOL; // aclui-rust/src/types_i386.rs // gen:cd40b76d9b6b
    pub fn ImmAssociateContext(hWnd: HWND, hIMC: HIMC) -> HIMC; // conime-rust/src/prelude.rs // gen:3b2370d34bfa
    pub fn ImmAssociateContextEx(hWnd: HWND, hIMC: HIMC, dwFlags: DWORD,) -> BOOL; // imm32-rust/src/imm32/imm.rs // gen:055d7f58b3cd
    pub fn ImmConfigureIMEA(hKL: HKL, hWnd: HWND, dwMode: DWORD, lpData: LPVOID,) -> BOOL; // imm32-rust/src/imm32/ime.rs // gen:e8bbafd1c627
    pub fn ImmConfigureIMEW(hKL: HKL, hWnd: HWND, dwMode: DWORD, lpData: LPVOID,) -> BOOL; // imm32-rust/src/imm32/ime.rs // gen:1cee686a36b4
    pub fn ImmCreateContext() -> HIMC; // conime-rust/src/prelude.rs // gen:50f943c66238
    pub fn ImmDestroyContext(hIMC: HIMC) -> BOOL; // conime-rust/src/prelude.rs // gen:d10f06337bbe
    pub fn ImmDisableIME(dwThreadId: DWORD) -> BOOL; // imm32-rust/src/imm32/ime.rs // gen:379f69fb5723
    pub fn ImmEscapeA(hKL: HKL, hIMC: HIMC, uSubFunc: UINT, lpData: LPVOID,) -> LRESULT; // imm32-rust/src/imm32/ime.rs // gen:6887d5fd2b17
    pub fn ImmEscapeW(hKL: HKL, hIMC: HIMC, uSubFunc: UINT, lpData: LPVOID) -> LRESULT; // conime-rust/src/prelude.rs // gen:2ff43e585783
    pub fn ImmGetCandidateListA(hIMC: HIMC, dwIndex: DWORD, lpCandList: LPCANDIDATELIST, dwBufLen: DWORD,) -> DWORD; // imm32-rust/src/imm32/candidate.rs // gen:2ffd5b1d5312
    pub fn ImmGetCandidateListCountA(hIMC: HIMC, lpdwListCount: LPDWORD,) -> DWORD; // imm32-rust/src/imm32/candidate.rs // gen:3ed458bcbb25
    pub fn ImmGetCandidateListW(hIMC: HIMC, dwIndex: DWORD, lpCandList: LPCANDIDATELIST, dwBufLen: DWORD,) -> DWORD; // imm32-rust/src/imm32/candidate.rs // gen:3e050bbf61eb
    pub fn ImmGetCandidateWindow(hIMC: HIMC, dwIndex: DWORD, lpCandidate: LPCANDIDATEFORM) -> BOOL; // imm32-rust/src/imm32/candidate.rs // gen:68e0f163c384
    pub fn ImmGetCompositionFontA(hIMC: HIMC, lplf: LPLOGFONTA) -> BOOL; // imm32-rust/src/imm32/ime.rs // gen:e7597b3ce34d
    pub fn ImmGetCompositionFontW(hIMC: HIMC, lplf: LPLOGFONTW) -> BOOL; // imm32-rust/src/imm32/ime.rs // gen:fafebb8060bb
    pub fn ImmGetCompositionStringA(hIMC: HIMC, dwIndex: DWORD, lpBuf: LPVOID, dwBufLen: DWORD) -> LONG; // imm32-rust/src/imm32/compstr.rs // gen:0ce48fe53b25
    pub fn ImmGetCompositionStringW(hIMC: HIMC, dwIndex: DWORD, lpBuf: LPVOID, dwBufLen: DWORD) -> LONG; // comctl32-rust/src/prelude.rs // gen:db38d9ae0e62
    pub fn ImmGetCompositionWindow(hIMC: HIMC, lpCompForm: LPCOMPOSITIONFORM,) -> BOOL; // imm32-rust/src/imm32/ime.rs // gen:bd3ba775fb92
    pub fn ImmGetContext(hWnd: HWND) -> HIMC; // comctl32-rust/src/prelude.rs // gen:dd759709eca7
    pub fn ImmGetConversionListA(hKL: HKL, hIMC: HIMC, pSrc: LPCSTR, lpDst: LPCANDIDATELIST, dwBufLen: DWORD, uFlag: UINT,) -> DWORD; // imm32-rust/src/imm32/ime.rs // gen:c0596e90b4b7
    pub fn ImmGetConversionListW(hKL: HKL, hIMC: HIMC, pSrc: LPCWSTR, lpDst: LPCANDIDATELIST, dwBufLen: DWORD, uFlag: UINT,) -> DWORD; // imm32-rust/src/imm32/ime.rs // gen:febe00ef1f53
    pub fn ImmGetConversionStatus(hIMC: HIMC, lpfdwConversion: LPDWORD, lpfdwSentence: LPDWORD,) -> BOOL; // imm32-rust/src/imm32/ime.rs // gen:58887eafee54
    pub fn ImmGetDefaultIMEWnd(hWnd: HWND) -> HWND; // imm32-rust/src/imm32/ime.rs // gen:c0670dfb4f8b
    pub fn ImmGetDescriptionA(hKL: HKL, lpszDescription: LPSTR, uBufLen: UINT,) -> UINT; // imm32-rust/src/imm32/ime.rs // gen:31ecf91e1b3d
    pub fn ImmGetDescriptionW(hKL: HKL, lpszDescription: LPWSTR, uBufLen: UINT) -> UINT; // kbswitch-rust/src/prelude.rs // gen:d4a8191f8a45
    pub fn ImmGetGuideLineA(hIMC: HIMC, dwIndex: DWORD, lpBuf: LPSTR, dwBufLen: DWORD,) -> DWORD; // imm32-rust/src/imm32/guideline.rs // gen:3e533c6cc5a2
    pub fn ImmGetGuideLineW(hIMC: HIMC, dwIndex: DWORD, lpBuf: LPWSTR, dwBufLen: DWORD) -> DWORD; // conime-rust/src/prelude.rs // gen:564ab7311810
    pub fn ImmGetIMEFileNameA(hKL: HKL, lpszFileName: LPSTR, uBufLen: UINT,) -> UINT; // imm32-rust/src/imm32/ime.rs // gen:8674b2a66ccc
    pub fn ImmGetIMEFileNameW(hKL: HKL, lpszFileName: LPWSTR, uBufLen: UINT) -> UINT; // conime-rust/src/prelude.rs // gen:278d4ea68ac3
    pub fn ImmGetImeMenuItemsA(hIMC: HIMC, dwFlags: DWORD, dwType: DWORD, lpImeParentMenu: PIMEMENUITEMINFOA, lpImeMenu: PIMEMENUITEMINFOA, dwSize: DWORD) -> DWORD; // imm32-rust/src/imm32/imemenu.rs // gen:1d32b1b57279
    pub fn ImmGetImeMenuItemsW(hIMC: HIMC, dwFlags: DWORD, dwType: DWORD, lpImeParentMenu: PIMEMENUITEMINFOW, lpImeMenu: PIMEMENUITEMINFOW, dwSize: DWORD) -> DWORD; // imm32-rust/src/imm32/imemenu.rs // gen:b959b9d04b79
    pub fn ImmGetOpenStatus(hIMC: HIMC) -> BOOL; // conime-rust/src/prelude.rs // gen:f16aaf790c6e
    pub fn ImmGetProperty(hKL: HKL, fdwIndex: DWORD) -> DWORD; // conime-rust/src/prelude.rs // gen:9c674afdff2f
    pub fn ImmGetRegisterWordStyleA(hKL: HKL, nItem: UINT, lpStyleBuf: LPSTYLEBUFA,) -> UINT; // imm32-rust/src/imm32/regword.rs // gen:d73f04a69af6
    pub fn ImmGetRegisterWordStyleW(hKL: HKL, nItem: UINT, lpStyleBuf: LPSTYLEBUFW,) -> UINT; // imm32-rust/src/imm32/regword.rs // gen:dc1e43328d7a
    pub fn ImmGetStatusWindowPos(hIMC: HIMC, lpptPos: LPPOINT) -> BOOL; // imm32-rust/src/imm32/ime.rs // gen:6a66d4e93990
    pub fn ImmGetVirtualKey(hWnd: HWND) -> UINT; // imm32-rust/src/imm32/keymsg.rs // gen:2e94b3924905
    pub fn ImmInstallIMEA(lpszIMEFileName: LPCSTR, lpszLayoutText: LPCSTR,) -> HKL; // imm32-rust/src/imm32/install.rs // gen:27ed36e590f8
    pub fn ImmInstallIMEW(lpszIMEFileName: LPCWSTR, lpszLayoutText: LPCWSTR,) -> HKL; // imm32-rust/src/imm32/install.rs // gen:4b418c729a2b
    pub fn ImmIsIME(hKL: HKL) -> BOOL; // comctl32-rust/src/prelude.rs // gen:f539e903b71d
    pub fn ImmIsUIMessageA(hWndIME: HWND, msg: UINT, wParam: WPARAM, lParam: LPARAM,) -> BOOL; // imm32-rust/src/imm32/keymsg.rs // gen:cd41ae6bd096
    pub fn ImmIsUIMessageW(hWndIME: HWND, msg: UINT, wParam: WPARAM, lParam: LPARAM) -> BOOL; // imm32-rust/src/imm32/keymsg.rs // gen:0c3af44c0644
    pub fn ImmNotifyIME(hIMC: HIMC, dwAction: DWORD, dwIndex: DWORD, dwValue: DWORD_PTR) -> BOOL; // comctl32-rust/src/prelude.rs // gen:591a950de0a5
    pub fn ImmRegisterWordA(hKL: HKL, lpszReading: LPCSTR, dwStyle: DWORD, lpszRegister: LPCSTR,) -> BOOL; // imm32-rust/src/imm32/regword.rs // gen:6d71272d1c14
    pub fn ImmRegisterWordW(hKL: HKL, lpszReading: LPCWSTR, dwStyle: DWORD, lpszRegister: LPCWSTR,) -> BOOL; // imm32-rust/src/imm32/regword.rs // gen:277717e877ef
    pub fn ImmReleaseContext(hWnd: HWND, hIMC: HIMC) -> BOOL; // comctl32-rust/src/prelude.rs // gen:2ab905cdcb50
    pub fn ImmSetCandidateWindow(hIMC: HIMC, lpCandidate: LPCANDIDATEFORM,) -> BOOL; // imm32-rust/src/imm32/candidate.rs // gen:80c6365910c6
    pub fn ImmSetCompositionFontA(hIMC: HIMC, lplf: LPLOGFONTA) -> BOOL; // imm32-rust/src/imm32/ime.rs // gen:93bbc5ad1fe1
    pub fn ImmSetCompositionFontW(hIMC: HIMC, lplf: LPLOGFONTW) -> BOOL; // comctl32-rust/src/prelude.rs // gen:96846334450e
    pub fn ImmSetCompositionStringA(hIMC: HIMC, dwIndex: DWORD, lpComp: LPVOID, dwCompLen: DWORD, lpRead: LPVOID, dwReadLen: DWORD,) -> BOOL; // imm32-rust/src/imm32/compstr.rs // gen:66480efa96e4
    pub fn ImmSetCompositionStringW(hIMC: HIMC, dwIndex: DWORD, lpComp: LPVOID, dwCompLen: DWORD, lpRead: LPVOID, dwReadLen: DWORD,) -> BOOL; // imm32-rust/src/imm32/compstr.rs // gen:b8fbd0421818
    pub fn ImmSetCompositionWindow(hIMC: HIMC, lpCompForm: LPCOMPOSITIONFORM) -> BOOL; // comctl32-rust/src/prelude.rs // gen:a1eef53ce63f
    pub fn ImmSetConversionStatus(hIMC: HIMC, fdwConversion: DWORD, fdwSentence: DWORD) -> BOOL; // conime-rust/src/prelude.rs // gen:3d972af27e9a
    pub fn ImmSetOpenStatus(hIMC: HIMC, fOpen: BOOL) -> BOOL; // conime-rust/src/prelude.rs // gen:7df48142559f
    pub fn ImmSetStatusWindowPos(hIMC: HIMC, lpptPos: LPPOINT) -> BOOL; // imm32-rust/src/imm32/ime.rs // gen:939e422667d3
    pub fn ImmSimulateHotKey(hWnd: HWND, dwHotKeyID: DWORD) -> BOOL; // conime-rust/src/prelude.rs // gen:efae402a9866
    pub fn ImmUnregisterWordA(hKL: HKL, lpszReading: LPCSTR, dwStyle: DWORD, lpszUnregister: LPCSTR,) -> BOOL; // imm32-rust/src/imm32/regword.rs // gen:3cb6642ba386
    pub fn ImmUnregisterWordW(hKL: HKL, lpszReading: LPCWSTR, dwStyle: DWORD, lpszUnregister: LPCWSTR,) -> BOOL; // imm32-rust/src/imm32/regword.rs // gen:ed63c118ef2c
}
// ==== end port resolve ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfExW, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, RtlUnicodeStringPrintf, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbLengthW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfExW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCbLengthW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};
pub use conutils_h::{AnsiText, Binary, CON_STREAM, CON_STREAM_MODE, CON_WRITE_FUNC, ConInitStdStreams, ConInitStdStreamsAndMode, ConMsgPrintf, ConMsgPuts, ConPrintf, ConPrintfV, ConPuts, ConResMsgPrintf, ConResMsgPrintfEx, ConResPrintf, ConResPrintfEx, ConResPrintfV, ConResPuts, ConResPutsEx, ConSetThreadUILanguage, ConStdStreamsSetCacheCodePage, ConStreamGetOSHandle, ConStreamInit, ConStreamInitEx, ConStreamSetCacheCodePage, ConStreamSetMode, ConStreamSetOSHandle, ConStreamWrite, ConWrite, INVALID_CP, K32LoadStringW, PCON_STREAM, StdErr, StdIn, StdOut, UTF16Text, UTF8Text, WideText, csStdErr, csStdIn, csStdOut};

// ==== port facts: constants evaluated by clang from the C headers (generated -- `rustconv port resolve`) ====
// ==== end port facts ====

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// ==== end port local types ====

// ==== port externs: C functions declared outside the island -- c2rust signature, clang calling convention (generated -- `rustconv port resolve`) ====
extern "C" {
    pub fn ros_dbg_log(
        cls: __wine_debug_class,
        ch: *mut __wine_debug_channel,
        file: *const ::core::ffi::c_char,
        func: *const ::core::ffi::c_char,
        line: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int; // activeimmapp.c
}
// ==== end port externs ====

// ==== port resolve: wine debug channels (generated) ====
pub type __wine_debug_class = ::core::ffi::c_int; // enum, wine/debug.h
#[repr(C)]
pub struct __wine_debug_channel { // wine/debug.h
    pub flags: ::core::ffi::c_uchar,
    pub name: [::core::ffi::c_char; 15],
}
pub static mut __wine_dbch_msimtf: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x6d\x73\x69\x6d\x74\x66\x00\x00\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch___default: *mut __wine_debug_channel =
    unsafe { &raw mut __wine_dbch_msimtf };
// ==== end wine debug channels ====

// ==== port macros: SDK header macros, lowered from the preprocessor's own expansion (generated -- re-run `rustconv port macros`) ====
#[macro_export] macro_rules! IsEqualIID { ($p0:expr, $p1:expr $(,)?) => { (((memcmp(((($p0) as *const _) as _), ((($p1) as *const _) as _), ((core::mem::size_of::<GUID>()) as _))) as isize == 0) as c_int) }; } // gen:bbd416b25dcd
pub const CLASS_E_CLASSNOTAVAILABLE: HRESULT = ((0x80040111u32) as HRESULT); // gen:1197fd83f980
pub const CLASS_E_NOAGGREGATION: HRESULT = ((0x80040110u32) as HRESULT); // gen:01676cfea511
pub const E_FAIL: HRESULT = ((0x80004005u32) as HRESULT); // gen:1275c1cb9e8d
pub const E_NOINTERFACE: HRESULT = ((0x80004002u32) as HRESULT); // gen:80daa5b2ffa6
pub const E_NOTIMPL: HRESULT = ((0x80004001u32) as HRESULT); // gen:cbf314acc21c
pub const E_OUTOFMEMORY: HRESULT = ((0x8007000Eu32) as HRESULT); // gen:98bee37aa995
#[inline] // gen:34e984941204
pub unsafe fn IActiveIMMApp_AddRef(This: *mut IActiveIMMApp) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:cd6c7c0ed6db
pub unsafe fn IActiveIMMApp_QueryInterface(This: *mut IActiveIMMApp, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:c9edf60a46c4
pub unsafe fn IActiveIMMApp_Release(This: *mut IActiveIMMApp) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:cadbabb17eeb
pub unsafe fn IClassFactory_QueryInterface(This: *mut IClassFactory, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:6ad0b58c268c
pub unsafe fn IUnknown_AddRef(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:38acc17a31e7
pub unsafe fn IUnknown_QueryInterface(This: *mut IUnknown, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:aa234a85a98a
pub unsafe fn IUnknown_Release(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
pub type REFCLSID = *const CLSID; // gen:4a91e3a9efb2
pub type REFIID = *const IID; // gen:c79168ffaea6
pub const S_OK: HRESULT = ((0) as HRESULT); // gen:9969a2c48b97
pub use crate::{IsEqualIID};
// ==== end SDK header macros ====
