//! avifil32-rust prelude — the single import surface the translated modules use.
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
// `UNIMPLEMENTED;`), so the Wine prelude carries the ReactOS no-ops as well.
// reactos/debug.h DPRINT/UNIMPLEMENTED — no-op MACROS, never out-of-line fns
// (field manual §9.65: an out-of-line no-op is an optimization barrier). debug_macros.py
// rewrites C's bare `UNIMPLEMENTED;` to `UNIMPLEMENTED!()`, so the prelude must have it.
// DPRINT1 PRINTS in this DBG=1 tree, kernel and user mode alike: it comes from
// win32macros-rust with the other macros. DPRINT is off, but its arguments still
// type-check (DBG_TYPECHECK: a never-called closure), so a stale one is a compile error
// rather than silently swallowed tokens.
#[macro_export] macro_rules! DPRINT {
    ($($arg:tt)*) => { ::win32macros_rust::DBG_TYPECHECK!($($arg)*) };
}
// UNIMPLEMENTED prints under DBG=1 like debug.h, so it forwards rather than vanishing.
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
pub const CLSCTX_INPROC: u32 = 3; // cleanmgr-rust/src/prelude.rs // gen:cb5fecedc5ff
pub const cktypeDIBbits: WORD = 0x6264; // msrle32-rust/src/prelude.rs // gen:ada1007eb546
extern "C" {
    pub fn _recalloc(p: *mut c_void, n: usize, size: usize) -> *mut c_void; // d3dwine-rust/src/prelude.rs // gen:01c740a3d4e6
    pub fn calloc(arg1: ::core::ffi::c_uint, arg2: ::core::ffi::c_uint) -> *mut ::core::ffi::c_void; // msvcrt-sys/src/bindgen_i386.rs // gen:d3193c100ce5
    pub fn free(p: *mut c_void); // activeds-rust/src/prelude.rs // gen:0ad441c3c230
    pub fn malloc(size: usize) -> *mut c_void; // activeds-rust/src/prelude.rs // gen:86a212c6fd14
    pub fn realloc(p: *mut c_void, size: usize) -> *mut c_void; // activeds-rust/src/prelude.rs // gen:ce18447a16eb
    pub fn wsprintfA(arg1: LPSTR, arg2: LPCSTR, ...) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:6bfc374dbdc8
    pub fn wsprintfW(arg1: LPWSTR, arg2: LPCWSTR, ...) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:4bffac11aa02
}
extern "system" {
    pub fn CheckDlgButton(arg1: HWND, arg2: ::core::ffi::c_int, arg3: UINT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:1dc7904a7afc
    pub fn CoCreateInstance( rclsid: *const CLSID, pUnkOuter: LPUNKNOWN, dwClsContext: DWORD, iid: *const IID, ppv: *mut LPVOID, ) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:37c979b076a1
    pub fn CoTaskMemAlloc(size: SIZE_T) -> LPVOID; // aclui-rust/src/types_i386.rs // gen:08edf66ac946
    pub fn DisableThreadLibraryCalls(arg1: HMODULE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:111127023c7f
    pub fn EnableWindow(arg1: HWND, arg2: BOOL) -> BOOL; // aclui-rust/src/types_i386.rs // gen:8d3790002bb6
    pub fn EndDialog(arg1: HWND, arg2: INT_PTR) -> BOOL; // aclui-rust/src/types_i386.rs // gen:0772d2cbe8ed
    pub fn GetDlgItem(arg1: HWND, arg2: ::core::ffi::c_int) -> HWND; // aclui-rust/src/types_i386.rs // gen:102d2f98c4f8
    pub fn GetDlgItemInt(arg1: HWND, arg2: ::core::ffi::c_int, arg3: PBOOL, arg4: BOOL) -> UINT; // aclui-rust/src/types_i386.rs // gen:bcfe3c4f89bc
    pub fn IsDlgButtonChecked(arg1: HWND, arg2: ::core::ffi::c_int) -> UINT; // aclui-rust/src/types_i386.rs // gen:0cb563261327
    pub fn IsRectEmpty(arg1: LPCRECT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:56044909b2d0
    pub fn LoadStringW( hInstance: HINSTANCE, uID: UINT, lpBuffer: LPWSTR, cchBufferMax: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:cb1bdfb02278
    pub fn MulDiv( arg1: ::core::ffi::c_int, arg2: ::core::ffi::c_int, arg3: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:eaeee7dbe282
    pub fn MultiByteToWideChar( arg1: UINT, arg2: DWORD, arg3: LPCSTR, arg4: ::core::ffi::c_int, arg5: LPWSTR, arg6: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:364345b52ec2
    pub fn OleInitialize(pvReserved: LPVOID) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:9dacd1b074bc
    pub fn RegCloseKey(hKey: HKEY) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:d83c13224bef
    pub fn RegEnumKeyW(hKey: HKEY, dwIndex: DWORD, lpName: LPWSTR, cchName: DWORD) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:28185a2f7567
    pub fn RegOpenKeyW(arg1: HKEY, arg2: LPCWSTR, arg3: PHKEY) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:e1e8c8c8bfe6
    pub fn RegQueryValueA(hKey: HKEY, lpSubKey: LPCSTR, lpData: LPSTR, lpcbData: PLONG) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:8504497d4343
    pub fn RegQueryValueW( hKey: HKEY, lpSubKey: LPCWSTR, lpData: LPWSTR, lpcbData: PLONG, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:c8c3a21443d5
    pub fn SendDlgItemMessageW( arg1: HWND, arg2: ::core::ffi::c_int, arg3: UINT, arg4: WPARAM, arg5: LPARAM, ) -> LRESULT; // aclui-rust/src/types_i386.rs // gen:450c63aa5336
    pub fn SendMessageW(arg1: HWND, arg2: UINT, arg3: WPARAM, arg4: LPARAM) -> LRESULT; // aclui-rust/src/types_i386.rs // gen:9028b9ea3245
    pub fn SetDlgItemInt(arg1: HWND, arg2: ::core::ffi::c_int, arg3: UINT, arg4: BOOL) -> BOOL; // aclui-rust/src/types_i386.rs // gen:757178bfa85f
    pub fn SetDlgItemTextW(arg1: HWND, arg2: ::core::ffi::c_int, arg3: LPCWSTR) -> BOOL; // aclui-rust/src/types_i386.rs // gen:fad8ba8c12fb
    pub fn SetRect( arg1: LPRECT, arg2: ::core::ffi::c_int, arg3: ::core::ffi::c_int, arg4: ::core::ffi::c_int, arg5: ::core::ffi::c_int, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:9d720f054480
    pub fn SetRectEmpty(arg1: LPRECT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:24dd6a6e6d13
    pub fn WideCharToMultiByte( arg1: UINT, arg2: DWORD, arg3: LPCWSTR, arg4: ::core::ffi::c_int, arg5: LPSTR, arg6: ::core::ffi::c_int, arg7: LPCSTR, arg8: LPBOOL, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:0e129f7cfff2
    pub fn acmFormatChooseW(pafmtc: PACMFORMATCHOOSEW) -> MMRESULT; // msacm32-rust/src/msacm32/format.rs // gen:d32d3fe5dbd0
    pub fn acmFormatDetailsW(had: HACMDRIVER, pafd: PACMFORMATDETAILSW, fdwDetails: DWORD,) -> MMRESULT; // msacm32-rust/src/msacm32/format.rs // gen:fc558a89eb73
    pub fn acmFormatSuggest(had: HACMDRIVER, pwfxSrc: PWAVEFORMATEX, pwfxDst: PWAVEFORMATEX, cbwfxDst: DWORD, fdwSuggest: DWORD,) -> MMRESULT; // msacm32-rust/src/msacm32/format.rs // gen:88b8350096c5
    pub fn acmFormatTagDetailsW(had: HACMDRIVER, paftd: PACMFORMATTAGDETAILSW, fdwDetails: DWORD,) -> MMRESULT; // msacm32-rust/src/msacm32/format.rs // gen:d27f7f90c73a
    pub fn acmMetrics(hao: HACMOBJ, uMetric: UINT, pMetric: LPVOID) -> MMRESULT; // msacm32-rust/src/msacm32/msacm32_main.rs // gen:3aa0643df7db
    pub fn acmStreamClose(has: HACMSTREAM, fdwClose: DWORD) -> MMRESULT; // msacm32-rust/src/msacm32/stream.rs // gen:e12e064c5d63
    pub fn acmStreamConvert(has: HACMSTREAM, pash: PACMSTREAMHEADER, fdwConvert: DWORD) -> MMRESULT; // quartz-rust/src/prelude.rs // gen:bb0bf5adaaa0
    pub fn acmStreamOpen(phas: PHACMSTREAM, had: HACMDRIVER, pwfxSrc: PWAVEFORMATEX, pwfxDst: PWAVEFORMATEX, pwfltr: PWAVEFILTER, dwCallback: DWORD_PTR, dwInstance: DWORD_PTR, fdwOpen: DWORD,) -> MMRESULT; // msacm32-rust/src/msacm32/stream.rs // gen:362d11f12e3c
    pub fn acmStreamPrepareHeader(has: HACMSTREAM, pash: PACMSTREAMHEADER, fdwPrepare: DWORD,) -> MMRESULT; // msacm32-rust/src/msacm32/stream.rs // gen:597c1e139f17
    pub fn acmStreamSize(has: HACMSTREAM, cbInput: DWORD, pdwOutputBytes: LPDWORD, fdwSize: DWORD,) -> MMRESULT; // msacm32-rust/src/msacm32/stream.rs // gen:50224a800945
    pub fn acmStreamUnprepareHeader(has: HACMSTREAM, pash: PACMSTREAMHEADER, fdwUnprepare: DWORD,) -> MMRESULT; // msacm32-rust/src/msacm32/stream.rs // gen:8feee37c43bd
    pub fn lstrcatW(lpString1: LPWSTR, lpString2: LPCWSTR) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:09f7e4d3dd9f
    pub fn lstrcmpW(arg1: LPCWSTR, arg2: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:4862658b57c4
    pub fn lstrcpyW(lpString1: LPWSTR, lpString2: LPCWSTR) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:eea6eb419b40
    pub fn lstrcpynA(arg1: LPSTR, arg2: LPCSTR, arg3: ::core::ffi::c_int) -> LPSTR; // aclui-rust/src/types_i386.rs // gen:dcf787d63821
    pub fn lstrcpynW(arg1: LPWSTR, arg2: LPCWSTR, arg3: ::core::ffi::c_int) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:0abd4a9770ae
    pub fn lstrlenA(arg1: LPCSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:144411e62218
    pub fn lstrlenW(arg1: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:244f3df56f54
    pub fn mmioAscend(arg1: HMMIO, arg2: LPMMCKINFO, arg3: UINT) -> MMRESULT; // dsound-rust/src/types_i386.rs // gen:9f7a48363e7f
    pub fn mmioClose(arg1: HMMIO, arg2: UINT) -> MMRESULT; // dsound-rust/src/types_i386.rs // gen:5342755c2344
    pub fn mmioCreateChunk(arg1: HMMIO, arg2: LPMMCKINFO, arg3: UINT) -> MMRESULT; // dsound-rust/src/types_i386.rs // gen:ca302d3cb3ad
    pub fn mmioDescend( arg1: HMMIO, arg2: LPMMCKINFO, arg3: *const MMCKINFO, arg4: UINT, ) -> MMRESULT; // dsound-rust/src/types_i386.rs // gen:5c31be67be3c
    pub fn mmioFlush(arg1: HMMIO, arg2: UINT) -> MMRESULT; // dsound-rust/src/types_i386.rs // gen:4bb9e4eceb0c
    pub fn mmioOpenA(pszFileName: LPSTR, pmmioinfo: LPMMIOINFO, fdwOpen: DWORD) -> HMMIO; // dsound-rust/src/types_i386.rs // gen:8786e1f0ca58
    pub fn mmioOpenW(pszFileName: LPWSTR, pmmioinfo: LPMMIOINFO, fdwOpen: DWORD) -> HMMIO; // dsound-rust/src/types_i386.rs // gen:ec5474e0828e
    pub fn mmioRead(hmmio: HMMIO, pch: *mut ::core::ffi::c_char, cch: LONG) -> LONG; // dsound-rust/src/types_i386.rs // gen:682eaf2927dc
    pub fn mmioSeek(arg1: HMMIO, arg2: LONG, arg3: ::core::ffi::c_int) -> LONG; // dsound-rust/src/types_i386.rs // gen:80912cb83fc8
    pub fn mmioWrite(hmmio: HMMIO, pch: *const ::core::ffi::c_char, cch: LONG) -> LONG; // dsound-rust/src/types_i386.rs // gen:fbc76e9f2aa5
}
// ==== end port resolve ====

// ==== port resolve: cross-TU definitions (generated) ====
pub use crate::avifil32::api::AVIStreamSampleToSample;
// ==== end cross-TU definitions ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfExW, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, RtlUnicodeStringPrintf, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbLengthW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfExW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCbLengthW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};
pub use conutils_h::{AnsiText, Binary, CON_STREAM, CON_STREAM_MODE, CON_WRITE_FUNC, ConInitStdStreams, ConInitStdStreamsAndMode, ConMsgPrintf, ConMsgPuts, ConPrintf, ConPrintfV, ConPuts, ConResMsgPrintf, ConResMsgPrintfEx, ConResPrintf, ConResPrintfEx, ConResPrintfV, ConResPuts, ConResPutsEx, ConSetThreadUILanguage, ConStdStreamsSetCacheCodePage, ConStreamGetOSHandle, ConStreamInit, ConStreamInitEx, ConStreamSetCacheCodePage, ConStreamSetMode, ConStreamSetOSHandle, ConStreamWrite, ConWrite, INVALID_CP, K32LoadStringW, PCON_STREAM, StdErr, StdIn, StdOut, UTF16Text, UTF8Text, WideText, csStdErr, csStdIn, csStdOut};

// ==== port facts: constants evaluated by clang from the C headers (generated -- `rustconv port resolve`) ====
// ==== end port facts ====

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// ==== end port local types ====

// ==== port externs: C functions declared outside the island -- c2rust signature, clang calling convention (generated -- `rustconv port resolve`) ====
extern "C" {
    pub fn ICCompress(
        hic: HIC,
        dwFlags: DWORD,
        lpbiOutput: LPBITMAPINFOHEADER,
        lpData: LPVOID,
        lpbiInput: LPBITMAPINFOHEADER,
        lpBits: LPVOID,
        lpckid: LPDWORD,
        lpdwFlags: LPDWORD,
        lFrameNum: LONG,
        dwFrameSize: DWORD,
        dwQuality: DWORD,
        lpbiPrev: LPBITMAPINFOHEADER,
        lpPrev: LPVOID,
    ) -> DWORD; // icmstream.c
    pub fn ICDecompress(
        hic: HIC,
        dwFlags: DWORD,
        lpbiFormat: LPBITMAPINFOHEADER,
        lpData: LPVOID,
        lpbi: LPBITMAPINFOHEADER,
        lpBits: LPVOID,
    ) -> DWORD; // getframe.c
    pub fn ros_dbg_log(
        cls: __wine_debug_class,
        ch: *mut __wine_debug_channel,
        file: *const ::core::ffi::c_char,
        func: *const ::core::ffi::c_char,
        line: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int; // acmstream.c
    pub fn wcsrchr(_Str: *const wchar_t, _Ch: wchar_t) -> *mut wchar_t; // api.c
}
extern "system" {
    pub fn ICClose(hic: HIC) -> LRESULT; // api.c
    pub fn ICCompressorChoose(
        hwnd: HWND,
        uiFlags: UINT,
        pvIn: LPVOID,
        lpData: LPVOID,
        pc: PCOMPVARS,
        lpszTitle: LPSTR,
    ) -> BOOL; // api.c
    pub fn ICCompressorFree(pc: PCOMPVARS); // api.c
    pub fn ICGetDisplayFormat(
        hic: HIC,
        lpbiIn: LPBITMAPINFOHEADER,
        lpbiOut: LPBITMAPINFOHEADER,
        BitDepth: ::core::ffi::c_int,
        dx: ::core::ffi::c_int,
        dy: ::core::ffi::c_int,
    ) -> HIC; // getframe.c
    pub fn ICGetInfo(hic: HIC, picinfo: *mut ICINFO, cb: DWORD) -> LRESULT; // api.c
    pub fn ICLocate(
        fccType: DWORD,
        fccHandler: DWORD,
        lpbiIn: LPBITMAPINFOHEADER,
        lpbiOut: LPBITMAPINFOHEADER,
        wFlags: WORD,
    ) -> HIC; // api.c
    pub fn ICOpen(fccType: DWORD, fccHandler: DWORD, wMode: UINT) -> HIC; // icmstream.c
    pub fn ICSendMessage(hic: HIC, msg: UINT, dw1: DWORD_PTR, dw2: DWORD_PTR) -> LRESULT; // acmstream.c
}
// ==== end port externs ====

// ==== port resolve: wine debug channels (generated) ====
pub type __wine_debug_class = ::core::ffi::c_int; // enum, wine/debug.h
#[repr(C)]
pub struct __wine_debug_channel { // wine/debug.h
    pub flags: ::core::ffi::c_uchar,
    pub name: [::core::ffi::c_char; 15],
}
pub static mut __wine_dbch_avifile: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x61\x76\x69\x66\x69\x6c\x65\x00\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch___default: *mut __wine_debug_channel =
    unsafe { &raw mut __wine_dbch_avifile };
// ==== end wine debug channels ====

// ==== port resolve: INITGUID storage (generated) ====
#[no_mangle]
pub static CLSID_AVISimpleUnMarshal: GUID = GUID { Data1: 0x20009, Data2: 0x0, Data3: 0x0, Data4: [0xC0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x46] };
#[no_mangle]
pub static IID_IAVIEditStream: GUID = GUID { Data1: 0x20024, Data2: 0x0, Data3: 0x0, Data4: [0xC0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x46] };
#[no_mangle]
pub static IID_IAVIFile: GUID = GUID { Data1: 0x20020, Data2: 0x0, Data3: 0x0, Data4: [0xC0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x46] };
#[no_mangle]
pub static IID_IAVIStream: GUID = GUID { Data1: 0x20021, Data2: 0x0, Data3: 0x0, Data4: [0xC0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x46] };
#[no_mangle]
pub static IID_IAVIStreaming: GUID = GUID { Data1: 0x20022, Data2: 0x0, Data3: 0x0, Data4: [0xC0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x46] };
#[no_mangle]
pub static IID_IClassFactory: GUID = GUID { Data1: 0x1, Data2: 0x0, Data3: 0x0, Data4: [0xC0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x46] };
#[no_mangle]
pub static IID_IGetFrame: GUID = GUID { Data1: 0x20023, Data2: 0x0, Data3: 0x0, Data4: [0xC0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x46] };
#[no_mangle]
pub static IID_IPersistFile: GUID = GUID { Data1: 0x10B, Data2: 0x0, Data3: 0x0, Data4: [0xC0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x46] };
#[no_mangle]
pub static IID_IUnknown: GUID = GUID { Data1: 0x0, Data2: 0x0, Data3: 0x0, Data4: [0xC0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x46] };
// ==== end INITGUID storage ====

// ==== port variadic: C-variadic entry points, va_entry! thunks in the crate's src/va_entries.rs (generated -- `rustconv port integrate`) ====
extern "C" {
    pub fn AVISaveA(szFile: LPCSTR, pclsidHandler: *mut CLSID, lpfnCallback: AVISAVECALLBACK, nStreams: ::core::ffi::c_int, pavi: PAVISTREAM, lpOptions: LPAVICOMPRESSOPTIONS, ...) -> HRESULT;
    pub fn AVISaveW(szFile: LPCWSTR, pclsidHandler: *mut CLSID, lpfnCallback: AVISAVECALLBACK, nStreams: core::ffi::c_int, pavi: PAVISTREAM, lpOptions: LPAVICOMPRESSOPTIONS, ...) -> HRESULT;
}
// ==== end port variadic ====

// ==== hand-transcribed macro constants (avifil32) ====
// Object-like macros from winerror.h / vfw.h / mmsystem.h / winreg.h / winuser.h that bindgen
// drops. Values were evaluated by clang with the module's i386 flags (see port state), not typed.
pub const AVIERR_BADFORMAT: HRESULT = -2147205018; // clang-evaluated, C HRESULT (vfw.h)
pub const AVIERR_BADHANDLE: HRESULT = -2147205012; // clang-evaluated, C HRESULT (vfw.h)
pub const AVIERR_BADPARAM: HRESULT = -2147205014; // clang-evaluated, C HRESULT (vfw.h)
pub const AVIERR_BADSIZE: HRESULT = -2147205013; // clang-evaluated, C HRESULT (vfw.h)
pub const AVIERR_BUFFERTOOSMALL: HRESULT = -2147205004; // clang-evaluated, C HRESULT (vfw.h)
pub const AVIERR_COMPRESSOR: HRESULT = -2147205008; // clang-evaluated, C HRESULT (vfw.h)
pub const AVIERR_ERROR: HRESULT = -2147204921; // clang-evaluated, C HRESULT (vfw.h)
pub const AVIERR_FILEOPEN: HRESULT = -2147205009; // clang-evaluated, C HRESULT (vfw.h)
pub const AVIERR_FILEREAD: HRESULT = -2147205011; // clang-evaluated, C HRESULT (vfw.h)
pub const AVIERR_FILEWRITE: HRESULT = -2147205010; // clang-evaluated, C HRESULT (vfw.h)
pub const AVIERR_INTERNAL: HRESULT = -2147205016; // clang-evaluated, C HRESULT (vfw.h)
pub const AVIERR_MEMORY: HRESULT = -2147205017; // clang-evaluated, C HRESULT (vfw.h)
pub const AVIERR_NOCOMPRESSOR: HRESULT = -2147205007; // clang-evaluated, C HRESULT (vfw.h)
pub const AVIERR_NODATA: HRESULT = -2147205005; // clang-evaluated, C HRESULT (vfw.h)
pub const AVIERR_READONLY: HRESULT = -2147205006; // clang-evaluated, C HRESULT (vfw.h)
pub const AVIERR_UNSUPPORTED: HRESULT = -2147205019; // clang-evaluated, C HRESULT (vfw.h)
pub const AVIERR_USERABORT: HRESULT = -2147204922; // clang-evaluated, C HRESULT (vfw.h)
pub const CLASS_E_NOAGGREGATION: HRESULT = -2147221232; // clang-evaluated, C HRESULT (winerror.h)
pub const CO_E_CLASSSTRING: HRESULT = -2147221005; // clang-evaluated, C HRESULT (winerror.h)
pub const DV_ERR_BADFORMAT: ::core::ffi::c_int = 2; // clang-evaluated, C int
pub const ERROR_NOINTERFACE: DWORD = 0x00000278; // clang-evaluated, C DWORD (winerror.h)
pub const ES_READONLY: DWORD = 0x00000800; // clang-evaluated, C DWORD (winuser.h)
pub const E_FAIL: HRESULT = -2147467259; // clang-evaluated, C HRESULT (ddrawi.h)
pub const E_INVALIDARG: HRESULT = -2147024809; // clang-evaluated, C HRESULT (ddrawi.h)
pub const E_NOINTERFACE: HRESULT = -2147467262; // clang-evaluated, C HRESULT (winerror.h)
pub const E_OUTOFMEMORY: HRESULT = -2147024882; // clang-evaluated, C HRESULT (ddrawi.h)
pub const FALSE: BOOL = 0; // clang-evaluated, C BOOL (minwindef.h)
pub const FOURCC_LIST: DWORD = 0x5453494c; // clang-evaluated, C DWORD (mmsystem.h)
pub const FOURCC_RIFF: DWORD = 0x46464952; // clang-evaluated, C DWORD (mmsystem.h)
// sdk/include/psdk/winreg.h:10: ((HKEY)(LONG_PTR)(LONG)0x80000000) -- the LONG cast sign-extends,
// so 64-bit targets see 0xFFFFFFFF80000000 (the value advapi32 matches as a predefined key).
pub const HKEY_CLASSES_ROOT: HKEY = 0x8000_0000u32 as i32 as isize as HKEY;
pub const ICERR_BADHANDLE: ::core::ffi::c_int = -8; // clang-evaluated, C int
pub const ICERR_BADPARAM: ::core::ffi::c_int = -6; // clang-evaluated, C int
pub const ICERR_BADSIZE: ::core::ffi::c_int = -7; // clang-evaluated, C int
pub const ICERR_ERROR: ::core::ffi::c_int = -100; // clang-evaluated, C int
pub const ICERR_MEMORY: ::core::ffi::c_int = -3; // clang-evaluated, C int
pub const ICERR_UNSUPPORTED: ::core::ffi::c_int = -1; // clang-evaluated, C int
pub const ICTYPE_VIDEO: DWORD = 0x63646976; // clang-evaluated, C DWORD (mmreg.h)
pub const MCIERR_FILE_READ: DWORD = 348; // clang-evaluated, C DWORD (mmsystem.h)
pub const MCIERR_FILE_WRITE: DWORD = 349; // clang-evaluated, C DWORD (mmsystem.h)
pub const MCIERR_INTERNAL: DWORD = 277; // clang-evaluated, C DWORD (mmsystem.h)
pub const OLE_E_ENUM_NOMORE: HRESULT = -2147221502; // clang-evaluated, C HRESULT (winerror.h)
pub const REG_DWORD: DWORD = 0x00000004; // clang-evaluated, C DWORD (winreg.h)
pub const SP_OUTOFMEMORY: HRESULT = -5; // clang-evaluated, C HRESULT (wingdi.h)
pub const SW_INVALIDATE: ::core::ffi::c_int = 2; // clang-evaluated, C int
pub const S_FALSE: HRESULT = 1; // clang-evaluated, C HRESULT (winerror.h)
pub const S_OK: HRESULT = 0; // clang-evaluated, C HRESULT (intsafe.h)
pub const ckidAVIMAINHDR: DWORD = 0x68697661; // clang-evaluated, C DWORD (vfw.h)
pub const ckidAVINEWINDEX: DWORD = 0x31786469; // clang-evaluated, C DWORD (vfw.h)
pub const ckidAVIPADDING: DWORD = 0x4b4e554a; // clang-evaluated, C DWORD (vfw.h)
pub const ckidSTREAMFORMAT: DWORD = 0x66727473; // clang-evaluated, C DWORD (vfw.h)
pub const ckidSTREAMHANDLERDATA: DWORD = 0x64727473; // clang-evaluated, C DWORD (vfw.h)
pub const ckidSTREAMHEADER: DWORD = 0x68727473; // clang-evaluated, C DWORD (vfw.h)
pub const ckidSTREAMNAME: DWORD = 0x6e727473; // clang-evaluated, C DWORD (vfw.h)
pub const cktypeDIBcompressed: WORD = 0x6364; // clang-evaluated, C WORD (vfw.h)
pub const cktypePALchange: WORD = 0x6370; // clang-evaluated, C WORD (vfw.h)
pub const cktypeWAVEbytes: WORD = 0x6277; // clang-evaluated, C WORD (vfw.h)
pub const comptypeDIB: DWORD = 0x20424944; // clang-evaluated, C DWORD (vfw.h)
pub const formtypeAVI: DWORD = 0x20495641; // clang-evaluated, C DWORD (vfw.h)
pub const listtypeAVIHEADER: DWORD = 0x6c726468; // clang-evaluated, C DWORD (vfw.h)
pub const listtypeAVIMOVIE: DWORD = 0x69766f6d; // clang-evaluated, C DWORD (vfw.h)
pub const listtypeAVIRECORD: DWORD = 0x20636572; // clang-evaluated, C DWORD (vfw.h)
pub const listtypeSTREAMHEADER: DWORD = 0x6c727473; // clang-evaluated, C DWORD (vfw.h)
pub const streamtypeANY: DWORD = 0x00000000; // clang-evaluated, C DWORD (vfw.h)
pub const streamtypeAUDIO: DWORD = 0x73647561; // clang-evaluated, C DWORD (vfw.h)
pub const streamtypeVIDEO: DWORD = 0x73646976; // clang-evaluated, C DWORD (vfw.h)
// ==== end hand-transcribed macro constants ====

// ==== COBJMACRO vtable calls (C macro semantics: a NULL slot faults here too) ====
#[inline]
pub unsafe fn IAVIStream_AddRef(This: *mut IAVIStream) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) }
#[inline]
pub unsafe fn IAVIStream_Info(This: *mut IAVIStream, psi: *mut AVISTREAMINFOW, lSize: LONG) -> HRESULT { ((*(*This).lpVtbl).Info.unwrap_unchecked())(This, psi, lSize) }
#[inline]
pub unsafe fn IAVIStream_QueryInterface(This: *mut IAVIStream, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) }
#[inline]
pub unsafe fn IAVIStream_Release(This: *mut IAVIStream) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) }
#[inline]
pub unsafe fn IAVIEditStream_Release(This: *mut IAVIEditStream) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) }
#[inline]
pub unsafe fn IUnknown_Release(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) }
#[inline]
pub unsafe fn IUnknown_QueryInterface(This: *mut IUnknown, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) }
#[inline]
pub unsafe fn IUnknown_AddRef(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) }
#[inline]
pub unsafe fn IAVIStream_ReadFormat(This: *mut IAVIStream, lPos: LONG, lpFormat: LPVOID, lpcbFormat: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).ReadFormat.unwrap_unchecked())(This, lPos, lpFormat, lpcbFormat) }
#[inline]
pub unsafe fn IAVIFile_Release(This: *mut IAVIFile) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) }
#[inline]
pub unsafe fn IGetFrame_SetFormat(This: *mut IGetFrame, lpbi: LPBITMAPINFOHEADER, lpBits: LPVOID, x: INT, y: INT, dx: INT, dy: INT) -> HRESULT { ((*(*This).lpVtbl).SetFormat.unwrap_unchecked())(This, lpbi, lpBits, x, y, dx, dy) }
#[inline]
pub unsafe fn IAVIStream_Write(This: *mut IAVIStream, lStart: LONG, lSamples: LONG, lpBuffer: LPVOID, cbBuffer: LONG, dwFlags: DWORD, plSampWritten: *mut LONG, plBytesWritten: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).Write.unwrap_unchecked())(This, lStart, lSamples, lpBuffer, cbBuffer, dwFlags, plSampWritten, plBytesWritten) }
#[inline]
pub unsafe fn IAVIStream_Read(This: *mut IAVIStream, lStart: LONG, lSamples: LONG, lpBuffer: LPVOID, cbBuffer: LONG, plBytes: *mut LONG, plSamples: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).Read.unwrap_unchecked())(This, lStart, lSamples, lpBuffer, cbBuffer, plBytes, plSamples) }
#[inline]
pub unsafe fn IAVIStream_SetFormat(This: *mut IAVIStream, lPos: LONG, lpFormat: LPVOID, cbFormat: LONG) -> HRESULT { ((*(*This).lpVtbl).SetFormat.unwrap_unchecked())(This, lPos, lpFormat, cbFormat) }
#[inline]
pub unsafe fn IAVIStream_ReadData(This: *mut IAVIStream, fcc: DWORD, lpBuffer: LPVOID, lpcbBuffer: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).ReadData.unwrap_unchecked())(This, fcc, lpBuffer, lpcbBuffer) }
#[inline]
pub unsafe fn IAVIStream_FindSample(This: *mut IAVIStream, lPos: LONG, lFlags: LONG) -> LONG { ((*(*This).lpVtbl).FindSample.unwrap_unchecked())(This, lPos, lFlags) }
#[inline]
pub unsafe fn IAVIStream_WriteData(This: *mut IAVIStream, fcc: DWORD, lpBuffer: LPVOID, cbBuffer: LONG) -> HRESULT { ((*(*This).lpVtbl).WriteData.unwrap_unchecked())(This, fcc, lpBuffer, cbBuffer) }
#[inline]
pub unsafe fn IAVIStream_Create(This: *mut IAVIStream, lParam1: LPARAM, lParam2: LPARAM) -> HRESULT { ((*(*This).lpVtbl).Create.unwrap_unchecked())(This, lParam1, lParam2) }
#[inline]
pub unsafe fn IAVIFile_GetStream(This: *mut IAVIFile, ppStream: *mut PAVISTREAM, fccType: DWORD, lParam: LONG) -> HRESULT { ((*(*This).lpVtbl).GetStream.unwrap_unchecked())(This, ppStream, fccType, lParam) }
#[inline]
pub unsafe fn IAVIFile_AddRef(This: *mut IAVIFile) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) }
#[inline]
pub unsafe fn IAVIEditStream_AddRef(This: *mut IAVIEditStream) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) }
#[inline]
pub unsafe fn IGetFrame_Release(This: *mut IGetFrame) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) }
#[inline]
pub unsafe fn IGetFrame_GetFrame(This: *mut IGetFrame, lPos: LONG) -> LPVOID { ((*(*This).lpVtbl).GetFrame.unwrap_unchecked())(This, lPos) }
#[inline]
pub unsafe fn IAVIStreaming_Release(This: *mut IAVIStreaming) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) }
#[inline]
pub unsafe fn IAVIStream_Delete(This: *mut IAVIStream, lStart: LONG, lSamples: LONG) -> HRESULT { ((*(*This).lpVtbl).Delete.unwrap_unchecked())(This, lStart, lSamples) }
#[inline]
pub unsafe fn IAVIFile_WriteData(This: *mut IAVIFile, fcc: DWORD, lpBuffer: LPVOID, cbBuffer: LONG) -> HRESULT { ((*(*This).lpVtbl).WriteData.unwrap_unchecked())(This, fcc, lpBuffer, cbBuffer) }
#[inline]
pub unsafe fn IAVIFile_ReadData(This: *mut IAVIFile, fcc: DWORD, lpBuffer: LPVOID, lpcbBuffer: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).ReadData.unwrap_unchecked())(This, fcc, lpBuffer, lpcbBuffer) }
#[inline]
pub unsafe fn IAVIFile_Info(This: *mut IAVIFile, pfi: *mut AVIFILEINFOW, lSize: LONG) -> HRESULT { ((*(*This).lpVtbl).Info.unwrap_unchecked())(This, pfi, lSize) }
#[inline]
pub unsafe fn IAVIFile_CreateStream(This: *mut IAVIFile, ppStream: *mut PAVISTREAM, psi: *mut AVISTREAMINFOW) -> HRESULT { ((*(*This).lpVtbl).CreateStream.unwrap_unchecked())(This, ppStream, psi) }
#[inline]
pub unsafe fn IAVIEditStream_SetInfo(This: *mut IAVIEditStream, asi: LPAVISTREAMINFOW, size: LONG) -> HRESULT { ((*(*This).lpVtbl).SetInfo.unwrap_unchecked())(This, asi, size) }
#[inline]
pub unsafe fn IAVIEditStream_Cut(This: *mut IAVIEditStream, plStart: *mut LONG, plLength: *mut LONG, ppResult: *mut PAVISTREAM) -> HRESULT { ((*(*This).lpVtbl).Cut.unwrap_unchecked())(This, plStart, plLength, ppResult) }
#[inline]
pub unsafe fn IAVIEditStream_Copy(This: *mut IAVIEditStream, plStart: *mut LONG, plLength: *mut LONG, ppResult: *mut PAVISTREAM) -> HRESULT { ((*(*This).lpVtbl).Copy.unwrap_unchecked())(This, plStart, plLength, ppResult) }
#[inline]
pub unsafe fn IAVIEditStream_Clone(This: *mut IAVIEditStream, ppResult: *mut PAVISTREAM) -> HRESULT { ((*(*This).lpVtbl).Clone.unwrap_unchecked())(This, ppResult) }
#[inline]
pub unsafe fn IPersistFile_Release(This: *mut IPersistFile) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) }
#[inline]
pub unsafe fn IPersistFile_Load(This: *mut IPersistFile, pszFileName: LPCOLESTR, dwMode: DWORD) -> HRESULT { ((*(*This).lpVtbl).Load.unwrap_unchecked())(This, pszFileName, dwMode) }
#[inline]
pub unsafe fn IGetFrame_AddRef(This: *mut IGetFrame) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) }
#[inline]
pub unsafe fn IClassFactory_Release(This: *mut IClassFactory) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) }
#[inline]
pub unsafe fn IClassFactory_QueryInterface(This: *mut IClassFactory, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) }
#[inline]
pub unsafe fn IClassFactory_AddRef(This: *mut IClassFactory) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) }
#[inline]
pub unsafe fn IAVIStreaming_End(This: *mut IAVIStreaming) -> HRESULT { ((*(*This).lpVtbl).End.unwrap_unchecked())(This) }
#[inline]
pub unsafe fn IAVIStreaming_Begin(This: *mut IAVIStreaming, lStart: LONG, lEnd: LONG, lRate: LONG) -> HRESULT { ((*(*This).lpVtbl).Begin.unwrap_unchecked())(This, lStart, lEnd, lRate) }
#[inline]
pub unsafe fn IAVIFile_QueryInterface(This: *mut IAVIFile, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) }
#[inline]
pub unsafe fn IAVIFile_EndRecord(This: *mut IAVIFile) -> HRESULT { ((*(*This).lpVtbl).EndRecord.unwrap_unchecked())(This) }
#[inline]
pub unsafe fn IAVIEditStream_QueryInterface(This: *mut IAVIEditStream, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) }
#[inline]
pub unsafe fn IAVIEditStream_Paste(This: *mut IAVIEditStream, plStart: *mut LONG, plLength: *mut LONG, pSource: PAVISTREAM, lStart: LONG, lEnd: LONG) -> HRESULT { ((*(*This).lpVtbl).Paste.unwrap_unchecked())(This, plStart, plLength, pSource, lStart, lEnd) }
// ==== end COBJMACRO vtable calls ====

// ==== module re-exports: C file-scope functions visible across this crate ====
pub use crate::avifil32::api::*;
pub use crate::avifil32::avifile::*;
pub use crate::avifil32::editstream::*;
pub use crate::avifil32::getframe::*;
pub use crate::avifil32::icmstream::*;
pub use crate::avifil32::acmstream::*;
pub use crate::avifil32::tmpfile::*;
pub use crate::avifil32::factory::*;
pub use crate::avifil32::wavfile::*;

// ==== hand-ported C macros (avifil32) ====
// minwindef.h min/max: the macro's own tie-break (returns b on equality for min, a for max is b too).
#[inline]
pub fn min<T: PartialOrd>(a: T, b: T) -> T { if a < b { a } else { b } }
#[inline]
pub fn max<T: PartialOrd>(a: T, b: T) -> T { if a > b { a } else { b } }
// intsafe.h/winerror.h FAILED(hr): ((HRESULT)(hr) < 0)
#[inline]
pub fn FAILED(hr: HRESULT) -> bool { hr < 0 }
// mmsystem.h MAKEFOURCC/mmioFOURCC: each char truncated to a byte, as the C (BYTE) cast does.
#[inline]
pub fn mmioFOURCC(c0: char, c1: char, c2: char, c3: char) -> u32 {
    (c0 as u32) | ((c1 as u32) << 8) | ((c2 as u32) << 16) | ((c3 as u32) << 24)
}
// vfw.h ToHex / MAKEAVICKID: MAKELONG((ToHex(stream&0x0f)<<8) | ToHex((stream&0xf0)>>4), tcc)
#[inline]
pub fn ToHex(n: u32) -> u8 { if n > 9 { (n - 10 + 'A' as u32) as u8 } else { (n + '0' as u32) as u8 } }
#[inline]
pub fn MAKEAVICKID(tcc: u32, stream: u32) -> DWORD {
    let lo: u32 = ((ToHex(stream & 0x0f) as u32) << 8) | (ToHex((stream & 0xf0) >> 4) as u32);
    (lo & 0xffff) | ((tcc & 0xffff) << 16)
}
// vfw.h FromHex / StreamFromFOURCC / TWOCCFromFOURCC
#[inline]
pub fn FromHex(n: u32) -> u32 { if n >= 'A' as u32 { n + 10 - 'A' as u32 } else { n.wrapping_sub('0' as u32) } }
#[inline]
pub fn StreamFromFOURCC(fcc: u32) -> WORD {
    (((FromHex(fcc & 0xff) << 4) + FromHex((fcc >> 8) & 0xff)) & 0xffff) as WORD
}
#[inline]
pub fn TWOCCFromFOURCC(fcc: u32) -> WORD { ((fcc >> 16) & 0xffff) as WORD }
// guiddef.h IsEqualIID: IsEqualGUID is memcmp(.., sizeof(GUID)) == 0
#[inline]
pub unsafe fn IsEqualIID(riid1: *const IID, riid2: *const IID) -> bool {
    let a = core::slice::from_raw_parts(riid1 as *const u8, ::core::mem::size_of::<IID>());
    let b = core::slice::from_raw_parts(riid2 as *const u8, ::core::mem::size_of::<IID>());
    a == b
}
// wingdi.h WIDTHBYTES(i) = (((i+31)&(~31))/8); avifile_private.h DIBWIDTHBYTES(bi)
#[inline]
pub fn WIDTHBYTES(i: LONG) -> LONG { ((i + 31) & !31) / 8 }
#[inline]
pub fn DIBWIDTHBYTES(bi: BITMAPINFOHEADER) -> LONG { WIDTHBYTES(bi.biWidth * bi.biBitCount as LONG) }
// avifile_private.h DIBPTR(lp): (LPBYTE)lp + lp->biSize + lp->biClrUsed * sizeof(RGBQUAD)
#[inline]
pub unsafe fn DIBPTR(lp: *mut BITMAPINFOHEADER) -> LPBYTE {
    (lp as LPBYTE).add((*lp).biSize as usize + (*lp).biClrUsed as usize * ::core::mem::size_of::<RGBQUAD>())
}
// vfw.h AVIStreamFormatSize / AVIStreamNearestKeyFrame (macros over the functions)
#[inline]
pub unsafe fn AVIStreamFormatSize(pavi: PAVISTREAM, lPos: LONG, plSize: *mut LONG) -> HRESULT {
    AVIStreamReadFormat(pavi, lPos, core::ptr::null_mut(), plSize)
}
#[inline]
pub unsafe fn AVIStreamNearestKeyFrame(pavi: PAVISTREAM, pos: LONG) -> LONG {
    AVIStreamFindSample(pavi, pos, (FIND_PREV | FIND_KEY) as LONG)
}
pub type REFIID = *const IID;
// ==== end hand-ported C macros ====

// ==== hand-ported C macros, batch B (avifil32) ====
// wavfile.c endian macros on a little-endian host: LE2H is the identity, BE2H swaps.
#[inline] pub fn ENDIAN_SWAPWORD(x: WORD) -> WORD { x.swap_bytes() }
#[inline] pub fn ENDIAN_SWAPDWORD(x: DWORD) -> DWORD { x.swap_bytes() }
#[inline] pub fn LE2H_WORD(x: WORD) -> WORD { x }
#[inline] pub fn LE2H_DWORD(x: DWORD) -> DWORD { x }
#[inline] pub fn BE2H_WORD(x: WORD) -> WORD { x.swap_bytes() }
#[inline] pub fn BE2H_DWORD(x: DWORD) -> DWORD { x.swap_bytes() }
// vfw.h IC* macros: ICSendMessage(hic, ICM_*, (DWORD_PTR)(LPVOID)in, (DWORD_PTR)(LPVOID)out)
#[inline]
pub unsafe fn ICCompressBegin(hic: HIC, lpbiInput: LPBITMAPINFOHEADER, lpbiOutput: LPBITMAPINFOHEADER) -> LRESULT {
    ICSendMessage(hic, ICM_COMPRESS_BEGIN, lpbiInput as DWORD_PTR, lpbiOutput as DWORD_PTR)
}
#[inline]
pub unsafe fn ICCompressEnd(hic: HIC) -> LRESULT { ICSendMessage(hic, ICM_COMPRESS_END, 0, 0) }
#[inline]
pub unsafe fn ICCompressGetFormat(hic: HIC, lpbiInput: LPBITMAPINFOHEADER, lpbiOutput: LPBITMAPINFOHEADER) -> LRESULT {
    ICSendMessage(hic, ICM_COMPRESS_GET_FORMAT, lpbiInput as DWORD_PTR, lpbiOutput as DWORD_PTR)
}
#[inline]
pub unsafe fn ICCompressGetFormatSize(hic: HIC, lpbi: LPBITMAPINFOHEADER) -> LRESULT {
    ICCompressGetFormat(hic, lpbi, core::ptr::null_mut())
}
#[inline]
pub unsafe fn ICCompressGetSize(hic: HIC, lpbiInput: LPBITMAPINFOHEADER, lpbiOutput: LPBITMAPINFOHEADER) -> LRESULT {
    ICSendMessage(hic, ICM_COMPRESS_GET_SIZE, lpbiInput as DWORD_PTR, lpbiOutput as DWORD_PTR)
}
#[inline]
pub unsafe fn ICDecompressBegin(hic: HIC, lpbiInput: LPBITMAPINFOHEADER, lpbiOutput: LPBITMAPINFOHEADER) -> LRESULT {
    ICSendMessage(hic, ICM_DECOMPRESS_BEGIN, lpbiInput as DWORD_PTR, lpbiOutput as DWORD_PTR)
}
#[inline]
pub unsafe fn ICDecompressEnd(hic: HIC) -> LRESULT { ICSendMessage(hic, ICM_DECOMPRESS_END, 0, 0) }
#[inline]
pub unsafe fn ICDecompressGetFormat(hic: HIC, lpbiInput: LPBITMAPINFOHEADER, lpbiOutput: LPBITMAPINFOHEADER) -> LRESULT {
    ICSendMessage(hic, ICM_DECOMPRESS_GET_FORMAT, lpbiInput as DWORD_PTR, lpbiOutput as DWORD_PTR)
}
#[inline]
pub unsafe fn ICDecompressGetFormatSize(hic: HIC, lpbi: LPBITMAPINFOHEADER) -> LRESULT {
    ICDecompressGetFormat(hic, lpbi, core::ptr::null_mut())
}
#[inline]
pub unsafe fn ICDecompressGetPalette(hic: HIC, lpbiInput: LPBITMAPINFOHEADER, lpbiOutput: LPBITMAPINFOHEADER) -> LRESULT {
    ICSendMessage(hic, ICM_DECOMPRESS_GET_PALETTE, lpbiInput as DWORD_PTR, lpbiOutput as DWORD_PTR)
}
#[inline]
pub unsafe fn ICDecompressExEnd(hic: HIC) -> LRESULT { ICSendMessage(hic, ICM_DECOMPRESSEX_END, 0, 0) }
// vfw.h static inline ICGetDefaultQuality / ICDecompressEx (bodies copied from the header)
#[inline]
pub unsafe fn ICGetDefaultQuality(hic: HIC) -> DWORD {
    let mut dwICValue: DWORD = 0;
    ICSendMessage(hic, ICM_GETDEFAULTQUALITY, &raw mut dwICValue as DWORD_PTR, ::core::mem::size_of::<DWORD>() as DWORD_PTR);
    dwICValue
}
#[inline]
pub unsafe fn ICDecompressEx(
    hic: HIC, dwFlags: DWORD, lpbiSrc: LPBITMAPINFOHEADER, lpSrc: LPVOID, xSrc: c_int, ySrc: c_int,
    dxSrc: c_int, dySrc: c_int, lpbiDst: LPBITMAPINFOHEADER, lpDst: LPVOID, xDst: c_int, yDst: c_int,
    dxDst: c_int, dyDst: c_int,
) -> LRESULT {
    let mut ic: ICDECOMPRESSEX = core::mem::zeroed();
    ic.dwFlags = dwFlags;
    ic.lpbiSrc = lpbiSrc;
    ic.lpSrc = lpSrc;
    ic.xSrc = xSrc;
    ic.ySrc = ySrc;
    ic.dxSrc = dxSrc;
    ic.dySrc = dySrc;
    ic.lpbiDst = lpbiDst;
    ic.lpDst = lpDst;
    ic.xDst = xDst;
    ic.yDst = yDst;
    ic.dxDst = dxDst;
    ic.dyDst = dyDst;
    ICSendMessage(hic, ICM_DECOMPRESSEX, &raw mut ic as DWORD_PTR, ::core::mem::size_of::<ICDECOMPRESSEX>() as DWORD_PTR)
}
pub unsafe fn ICDecompressExBegin(
    hic: HIC, dwFlags: DWORD, lpbiSrc: LPBITMAPINFOHEADER, lpSrc: LPVOID, xSrc: c_int, ySrc: c_int,
    dxSrc: c_int, dySrc: c_int, lpbiDst: LPBITMAPINFOHEADER, lpDst: LPVOID, xDst: c_int, yDst: c_int,
    dxDst: c_int, dyDst: c_int,
) -> LRESULT {
    let mut ic: ICDECOMPRESSEX = core::mem::zeroed();
    ic.dwFlags = dwFlags;
    ic.lpbiSrc = lpbiSrc;
    ic.lpSrc = lpSrc;
    ic.xSrc = xSrc;
    ic.ySrc = ySrc;
    ic.dxSrc = dxSrc;
    ic.dySrc = dySrc;
    ic.lpbiDst = lpbiDst;
    ic.lpDst = lpDst;
    ic.xDst = xDst;
    ic.yDst = yDst;
    ic.dxDst = dxDst;
    ic.dyDst = dyDst;
    ICSendMessage(hic, ICM_DECOMPRESSEX_BEGIN, &raw mut ic as DWORD_PTR, ::core::mem::size_of::<ICDECOMPRESSEX>() as DWORD_PTR)
}
// ==== end hand-ported C macros, batch B ====
// explicit re-exports win over the module globs that define these names more than once.
pub use crate::avifil32::factory::{AVIFILE_hModule, CLSID_AVIFile};

// vfw.h AVIStreamSampleSize / ICSetState macros
#[inline]
pub unsafe fn AVIStreamSampleSize(pavi: PAVISTREAM, pos: LONG, psize: *mut LONG) -> HRESULT {
    AVIStreamRead(pavi, pos, 1, core::ptr::null_mut(), 0, psize, core::ptr::null_mut())
}
#[inline]
pub unsafe fn ICSetState(hic: HIC, pv: LPVOID, cb: DWORD) -> LRESULT {
    ICSendMessage(hic, ICM_SETSTATE, pv as DWORD_PTR, cb as DWORD_PTR)
}
pub use crate::avifil32::guid::CLSID_WAVFile;

// winuser.h: #define DialogBoxW(i,t,p,f) DialogBoxParamW(i,t,p,f,0)
#[inline]
pub unsafe fn DialogBoxW(hInstance: HINSTANCE, lpTemplate: LPCWSTR, hWndParent: HWND, lpDialogFunc: DLGPROC) -> INT_PTR {
    DialogBoxParamW(hInstance, lpTemplate, hWndParent, lpDialogFunc, 0)
}

// winuser.h DialogBoxParamW: not in the bindgen island (no user32 header in the island set)
unsafe extern "system" {
    pub fn DialogBoxParamW(hInstance: HINSTANCE, lpTemplate: LPCWSTR, hWndParent: HWND, lpDialogFunc: DLGPROC, dwInitParam: LPARAM) -> INT_PTR;
}

// ---- hand-ported ----
// avifil32_DllGetClassObject is the widl-generated proxy's class-object entry
// (avifile_private.h:69), linked from the module's own C proxy objects, not from an import
// library, so `port resolve` drops it from the generated externs block on every re-run.
extern "system" {
    pub fn avifil32_DllGetClassObject(
        pclsid: *const CLSID,
        piid: *const IID,
        ppv: *mut LPVOID,
    ) -> HRESULT;
}
