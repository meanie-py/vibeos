//! shimgvw-rust prelude — the single import surface the translated modules use.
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
#[macro_export] macro_rules! UNIMPLEMENTED { () => { ::win32macros_rust::UNIMPLEMENTED!() }; }
#[macro_export] macro_rules! UNIMPLEMENTED_ONCE { () => {{ static __WARNED: ::core::sync::atomic::AtomicBool = ::core::sync::atomic::AtomicBool::new(false); if !__WARNED.swap(true, ::core::sync::atomic::Ordering::Relaxed) { $crate::UNIMPLEMENTED!() } }}; }
pub use crate::{DPRINT, UNIMPLEMENTED, UNIMPLEMENTED_ONCE};

// ================= ATL ========================================================================
// ATL's CStringW/CComPtr/containers, ported once in atlclasses-rust.
pub use atl_rust::{atl_format, atl_format_id, CA2WEX, CW2AEX, CAtlArray, CAtlList, CComPtr, CHeapPtr, CSimpleArray, CLocalAllocator, CSimpleMap, CStringA, CStringW, POSITION, _AtlBaseModule};
pub use atl_rust::CStringW as CSimpleString;
pub use atl_rust::CStringW as CString;
pub use atl_rust::CStringW as CAtlStringW;
pub use atl_rust::CStringW as CAtlString;
pub use atl_rust::shellutils::{HResultFromWin32, SHELL_ErrorBox};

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
pub use win32macros_rust::{ALIGN_UP, ARRAYSIZE, ARRAY_SIZE, ARRAY_SIZE_PACKED, ASSERT, C_ASSERT, CopyMemory, DBG_TYPECHECK, DBG_UNREFERENCED_LOCAL_VARIABLE, DECLARE_CONST_UNICODE_STRING, DPRINT1, DWLP_DLGPROC, DWLP_MSGRESULT, DWLP_USER, ERR_ON, FAILED_UNEXPECTEDLY, FD_SET, FD_ZERO, FIELD_OFFSET, FIXME_ON, GET_WHEEL_DELTA_WPARAM, GET_X_LPARAM, GET_Y_LPARAM, GetAValue, GetBValue, GetGValue, GetRValue, HIBYTE, HIWORD, HRESULT_FROM_WIN32, HandleToUlong, IDE_SET_ADVANCE_PIO_MODE, IDE_SET_DEFAULT_PIO_MODE, IDE_SET_MWDMA_MODE, IDE_SET_SWDMA_MODE, IDE_SET_UDMA_MODE, INVALID_HANDLE_VALUE, IS_INTRESOURCE, InitializeObjectAttributes, IntToPtr, InterlockedCompareExchange, InterlockedCompareExchangePointer, InterlockedDecrement, InterlockedDecrement64, InterlockedExchange, InterlockedExchangePointer, InterlockedIncrement, InterlockedIncrement64, IsContainerPartition, IsEqualGUID, IsFTPartition, IsRecognizedPartition, LANGIDFROMLCID, LOBYTE, LOWORD, LongToHandle, LongToPtr, MAKEINTATOM, MAKEINTRESOURCEA, MAKEINTRESOURCEW, MAKELANGID, MAKELCID, MAKELONG, MAKEWORD, MoveMemory, PAGE_ROUND_UP, PRIMARYLANGID, PtrToInt, PtrToLong, PtrToUint, PtrToUlong, RGB, RGBA, RTL_CONSTANT_STRING, RTL_CONTAINS_FIELD, RTL_FIELD_SIZE, RTL_NUMBER_OF, RTL_NUMBER_OF_FIELD, RTL_SIZEOF_THROUGH_FIELD, RtlCopyMemory, RtlFillMemory, RtlGetProcessHeap, RtlMoveMemory, RtlSecureZeroMemory, RtlZeroMemory, SORTIDFROMLCID, SRB_STATUS, SUBLANGID, SecureZeroMemory, TRACE_ON, UIntToPtr, ULongToHandle, ULongToPtr, UNICODE_NULL, UNIMPLEMENTED_DBGBREAK, UNREACHABLE, UNREFERENCED_PARAMETER, UintToPtr, UlongToHandle, UlongToPtr, WARN_ON, WINE_ERR, WINE_ERR_, WINE_FIXME, WINE_FIXME_, WINE_TRACE, WINE_TRACE_, WINE_UNIMPLEMENTED, WINE_WARN, WINE_WARN_, ZeroMemory, __FUNCTION__, __HRESULT_FROM_WIN32, __debugbreak, __fmt_is_rust_style, __p___argc, __p___argv, __p___wargv, __p__environ, __p__pgmptr, __p__wenviron, __p__wpgmptr, __va_call, __wine_dprintf, __wine_is_debug_on, _byteswap_uint64, _byteswap_ulong, _byteswap_ushort, _copysignf, _countof, acosf, array_len_raw, asinf, atan2f, atanf, ceilf, copysignf, cosf, coshf, debugstr_a, debugstr_an, debugstr_fourcc, debugstr_guid, debugstr_time, debugstr_variant, debugstr_vt, debugstr_w, debugstr_wn, expf, fabsf, floorf, fmax, fmaxf, fmin, fminf, fmodf, heap_alloc, heap_alloc_zero, heap_calloc, heap_free, heap_realloc, iswalnum, iswalpha, iswcntrl, iswdigit, iswgraph, iswlower, iswprint, iswpunct, iswspace, iswupper, iswxdigit, log10f, log2, log2f, logf, lrint, lrintf, powf, rint, rintf, round, roundf, sinf, sinhf, sqrtf, strlenW, tanf, tanhf, tolowerW, wide_bytes, wine_dbgstr_a, wine_dbgstr_fourcc, wine_dbgstr_guid, wine_dbgstr_longlong, wine_dbgstr_point, wine_dbgstr_rect, wine_dbgstr_variant, wine_dbgstr_vt, wine_dbgstr_w, wmemchr};
// <assert.h>-style `assert!`: win32macros_rust's, forwarded so it beats core's prelude `assert!`.
macro_rules! assert {
    ($($t:tt)*) => { ::win32macros_rust::assert!($($t)*) };
}

// The island re-exports the base NT identity: pub use ntdll_sys::nt::*;

// ==== port macros: SDK header macros, lowered from the preprocessor's own expansion (generated -- re-run `rustconv port macros`) ====
#[macro_export] macro_rules! GetStockBrush { ($p0:expr $(,)?) => { ((GetStockObject((($p0) as _))) as HBRUSH) }; } // gen:0513843705f9
#[macro_export] macro_rules! GetStockFont { ($p0:expr $(,)?) => { ((GetStockObject((($p0) as _))) as HFONT) }; } // gen:852205f69262
#[macro_export] macro_rules! MAKEWPARAM { ($p0:expr, $p1:expr $(,)?) => { (((((((((((((($p0) as DWORD_PTR) & 0xffff)) as WORD)) as DWORD) | (((((((($p1) as DWORD_PTR) & 0xffff)) as WORD)) as DWORD) << 16))) as LONG)) as DWORD)) as WPARAM) }; } // gen:979dbeb9a840
#[macro_export] macro_rules! max { ($p0:expr, $p1:expr $(,)?) => { (if ((($p0 > $p1) as c_int)) as isize != 0 { $p0 } else { $p1 }) }; } // gen:29bb71d79dfd
#[macro_export] macro_rules! min { ($p0:expr, $p1:expr $(,)?) => { (if ((($p0 < $p1) as c_int)) as isize != 0 { $p0 } else { $p1 }) }; } // gen:fb1d8a90940a
pub const CLASS_E_CLASSNOTAVAILABLE: HRESULT = ((0x80040111u32) as HRESULT); // gen:1197fd83f980
pub const CW_USEDEFAULT: c_int = ((0x80000000u32) as c_int); // gen:5affe1df4577
pub const E_FAIL: HRESULT = ((0x80004005u32) as HRESULT); // gen:1275c1cb9e8d
pub const E_INVALIDARG: HRESULT = ((0x80070057u32) as HRESULT); // gen:cd8a52171603
pub const E_OUTOFMEMORY: HRESULT = ((0x8007000Eu32) as HRESULT); // gen:98bee37aa995
pub const HKEY_CURRENT_USER: HKEY = ((((((0x80000001u32) as LONG)) as LONG_PTR)) as HKEY); // gen:f003d9cba1a1
#[inline] // gen:7a87b326a927
pub unsafe fn IContextMenu_GetCommandString(This: *mut IContextMenu, idCmd: UINT_PTR, uType: UINT, pwReserved: *mut UINT, pszName: LPSTR, cchMax: UINT) -> HRESULT { ((*(*This).lpVtbl).GetCommandString.unwrap_unchecked())(This, idCmd, uType, pwReserved, pszName, cchMax) } // widl C wrapper
#[inline] // gen:6946439d2511
pub unsafe fn IContextMenu_InvokeCommand(This: *mut IContextMenu, lpici: LPCMINVOKECOMMANDINFO) -> HRESULT { ((*(*This).lpVtbl).InvokeCommand.unwrap_unchecked())(This, lpici) } // widl C wrapper
#[inline] // gen:959840498b50
pub unsafe fn IContextMenu_QueryContextMenu(This: *mut IContextMenu, hmenu: HMENU, indexMenu: UINT, idCmdFirst: UINT, idCmdLast: UINT, uFlags: UINT) -> HRESULT { ((*(*This).lpVtbl).QueryContextMenu.unwrap_unchecked())(This, hmenu, indexMenu, idCmdFirst, idCmdLast, uFlags) } // widl C wrapper
#[inline] // gen:73e8726dcd86
pub unsafe fn IContextMenu_Release(This: *mut IContextMenu) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
pub const IDC_ARROW: LPWSTR = 0x7f00usize as LPWSTR; // gen:95dcdd88460c
#[inline] // gen:61b6311d1652
pub unsafe fn IShellFolder_GetUIObjectOf(This: *mut IShellFolder, hwndOwner: HWND, cidl: UINT, apidl: PCUITEMID_CHILD_ARRAY, riid: *const IID, prgfInOut: *mut UINT, ppvOut: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).GetUIObjectOf.unwrap_unchecked())(This, hwndOwner, cidl, apidl, riid, prgfInOut, ppvOut) } // widl C wrapper
#[inline] // gen:e849309b65d6
pub unsafe fn IShellFolder_Release(This: *mut IShellFolder) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
pub type LPTOOLTIPTEXTW = LPNMTTDISPINFOW; // gen:f1b14290c83c
pub const S_FALSE: HRESULT = ((1) as HRESULT); // gen:b1b8213e7dac
pub const S_OK: HRESULT = ((0) as HRESULT); // gen:9969a2c48b97
pub use crate::{GetStockBrush, GetStockFont, MAKEWPARAM, max, min};
// ==== end SDK header macros ====

// ==== port macros: the module's own C macros (generated -- `rustconv port macros`) ====
// dll/win32/shimgvw/shimgvw.h:103: #define BigToHost32 Swap32 // gen:1a5d5ad65b9c
#[allow(unused_macros)]
macro_rules! BigToHost32 {
    ($($arg:expr),* $(,)?) => {
        (Swap32)($($arg),*)
    };
}
#[allow(unused_imports)]
pub(crate) use BigToHost32;
// dll/win32/shimgvw/shimgvw.h:119: header-inline `HResultFromGdiplus` // gen:c706ba6f15b4
#[allow(dead_code)]
#[inline]
pub unsafe fn HResultFromGdiplus(status: Status) -> HRESULT {
    let s = status as UINT;
    if s == (Status_Ok as UINT) {
        return S_OK;
    }
    if s == (InvalidParameter as UINT) {
        return E_INVALIDARG;
    }
    if s == (OutOfMemory as UINT) {
        return E_OUTOFMEMORY;
    }
    if s == (NotImplemented as UINT) {
        return HRESULT_FROM_WIN32!(ERROR_CALL_NOT_IMPLEMENTED);
    }
    if s == (Win32Error as UINT) {
        return SHIMGVW_HResultFromWin32(GetLastError());
    }
    if s == (FileNotFound as UINT) {
        return HRESULT_FROM_WIN32!(ERROR_FILE_NOT_FOUND);
    }
    if s == (AccessDenied as UINT) {
        return HRESULT_FROM_WIN32!(ERROR_ACCESS_DENIED);
    }
    if s == (UnknownImageFormat as UINT) {
        return HRESULT_FROM_WIN32!(ERROR_BAD_FORMAT);
    }
    E_FAIL
}
// dll/win32/shimgvw/shimgvw.h:106: header-inline `MakeULargeInteger` // gen:84ac4d91373a
#[allow(dead_code)]
#[inline]
pub unsafe fn MakeULargeInteger(value: UINT64) -> ULARGE_INTEGER {
    let mut ret: ULARGE_INTEGER = core::mem::zeroed();
    ret.QuadPart = value;
    ret
}
// dll/win32/shimgvw/shimgvw.h:82: header-inline `QuickAlloc` // gen:22b0fddc088c
#[allow(dead_code)]
#[inline]
pub unsafe fn QuickAlloc(cbSize: SIZE_T, bZero: BOOL) -> LPVOID {
    HeapAlloc(
        GetProcessHeap(),
        (if bZero != 0 { HEAP_ZERO_MEMORY } else { 0 }),
        cbSize,
    )
}
// dll/win32/shimgvw/shimgvw.h:87: header-inline `QuickFree` // gen:7178fcff1eae
#[allow(dead_code)]
#[inline]
pub unsafe fn QuickFree(ptr: LPVOID) {
    HeapFree(GetProcessHeap(), 0, ptr);
}
// dll/win32/shimgvw/shimgvw.h:113: header-inline `SHIMGVW_HResultFromWin32` // gen:bfc7e880e8bb
#[allow(dead_code)]
#[inline]
pub unsafe fn SHIMGVW_HResultFromWin32(hr: DWORD) -> HRESULT {
    HRESULT_FROM_WIN32!(hr)
}
// dll/win32/shimgvw/shimgvw.h:92: header-inline `Swap16` // gen:8b8b5af69243
#[allow(dead_code)]
#[inline]
pub unsafe fn Swap16(v: WORD) -> WORD {
    MAKEWORD!(HIBYTE!(v), LOBYTE!(v))
}
// dll/win32/shimgvw/shimgvw.h:97: header-inline `Swap32` // gen:f7b1c9a7ab48
#[allow(dead_code)]
#[inline]
pub unsafe fn Swap32(v: UINT) -> UINT {
    MAKELONG!(Swap16(HIWORD!(v)), Swap16(LOWORD!(v))) as UINT
}
// ==== end port macros ====

// ==== port resolve: tree consensus (generated -- re-run `rustconv port resolve`) ====
pub const ASSOCSTR_COMMAND: ASSOCSTR = ASSOCSTR_ASSOCSTR_COMMAND; // island enum // gen:c2068359acf4
pub const AccessDenied: Status = Status_AccessDenied; // island enum // gen:1b31ab3823ed
pub const FileNotFound: Status = Status_FileNotFound; // island enum // gen:31bf0fd492c6
pub const ImageFlagsHasAlpha: ImageFlags = ImageFlags_ImageFlagsHasAlpha; // island enum // gen:224c0544ff6e
pub const ImageFlagsHasTranslucent: ImageFlags = ImageFlags_ImageFlagsHasTranslucent; // island enum // gen:a9a44caa8a46
pub const InterpolationModeHighQualityBilinear: InterpolationMode = InterpolationMode_InterpolationModeHighQualityBilinear; // island enum // gen:6973c0ca02b6
pub const InterpolationModeNearestNeighbor: InterpolationMode = InterpolationMode_InterpolationModeNearestNeighbor; // island enum // gen:17a488c70cc3
pub const InvalidParameter: Status = Status_InvalidParameter; // island enum // gen:b78b1da80a1c
pub const NotImplemented: Status = Status_NotImplemented; // island enum // gen:8a7064c0bef8
pub const OutOfMemory: Status = Status_OutOfMemory; // island enum // gen:abaa8dc3e56c
pub const Rotate270FlipNone: RotateFlipType = RotateFlipType_Rotate270FlipNone; // island enum // gen:fe9c54eaff46
pub const Rotate90FlipNone: RotateFlipType = RotateFlipType_Rotate90FlipNone; // island enum // gen:5e446c170ac9
pub const SmoothingModeHighQuality: SmoothingMode = SmoothingMode_SmoothingModeHighQuality; // island enum // gen:099934b307b4
pub const SmoothingModeNone: SmoothingMode = SmoothingMode_SmoothingModeNone; // island enum // gen:5115e8d96005
pub const TB_ADDBUTTONS: i32 = 0x444; // mplay32-rust/src/prelude.rs // gen:11f9d4650d07
pub const UnitPixel: Unit = Unit_UnitPixel; // island enum // gen:a635c1890162
pub const UnknownImageFormat: Status = Status_UnknownImageFormat; // island enum // gen:ebdee4e3b64e
pub const Win32Error: Status = Status_Win32Error; // island enum // gen:412309498c86
pub const WrapModeTile: WrapMode = WrapMode_WrapModeTile; // island enum // gen:690e2c2f4eaa
extern "C" {
    pub fn _wcsicmp(s1: *const u16, s2: *const u16) -> i32; // acppage-rust/src/prelude.rs // gen:f10f403758d0
    pub fn abs(x: i32) -> i32; // charmap-rust/src/prelude.rs // gen:0d23679e353a
    pub fn wcscpy(dst: *mut u16, src: *const u16) -> *mut u16; // activeds-rust/src/prelude.rs // gen:13391f57321c
    pub fn wcslen(s: *const u16) -> usize; // access-rust/src/prelude.rs // gen:1246e81e5c62
    pub fn wcstok(s: *mut u16, delim: *const u16) -> *mut u16; // acppage-rust/src/prelude.rs // gen:24cc7526ec07
}
extern "system" {
    pub fn AssocQueryStringW( arg1: ASSOCF, arg2: ::core::ffi::c_uint, arg3: LPCWSTR, arg4: LPCWSTR, arg5: LPWSTR, pcchOut: LPDWORD, ) -> HRESULT; // desk-rust/src/types_i386.rs // gen:f09e0364d93b
    pub fn BeginPaint(arg1: HWND, arg2: LPPAINTSTRUCT) -> HDC; // aclui-rust/src/types_i386.rs // gen:378b50814f67
    pub fn BitBlt( hdcDest: HDC, xDest: INT, yDest: INT, cxDest: INT, cyDest: INT, hdcSrc: HDC, xSrc: INT, ySrc: INT, dwRop: DWORD, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:6e151f759486
    pub fn CloseHandle(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:4a43278b42fd
    pub fn CreateCompatibleBitmap(hdc: HDC, cx: INT, cy: INT) -> HBITMAP; // aclui-rust/src/types_i386.rs // gen:5b439b6d8159
    pub fn CreateCompatibleDC(hdc: HDC) -> HDC; // aclui-rust/src/types_i386.rs // gen:791328af02e4
    pub fn CreateDIBPatternBrushPt(pvPackedDIB: *const ::core::ffi::c_void, uUsage: UINT) -> HBRUSH; // aclui-rust/src/types_i386.rs // gen:cd1e66623520
    pub fn CreateFileW( arg1: LPCWSTR, arg2: DWORD, arg3: DWORD, arg4: LPSECURITY_ATTRIBUTES, arg5: DWORD, arg6: DWORD, arg7: HANDLE, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:90b2fdf62411
    pub fn CreatePen(arg1: ::core::ffi::c_int, arg2: ::core::ffi::c_int, arg3: COLORREF) -> HPEN; // aclui-rust/src/types_i386.rs // gen:11217e7ea3e1
    pub fn CreatePopupMenu() -> HMENU; // aclui-rust/src/types_i386.rs // gen:c2b6cb88071b
    pub fn CreateSolidBrush(arg1: COLORREF) -> HBRUSH; // aclui-rust/src/types_i386.rs // gen:d5d302ae374f
    pub fn CreateStreamOnHGlobal( hGlobal: HGLOBAL, fDeleteOnRelease: BOOL, ppstm: *mut LPSTREAM, ) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:d826b33f324f
    pub fn CreateWindowExW( dwExStyle: DWORD, lpClassName: LPCWSTR, lpWindowName: LPCWSTR, dwStyle: DWORD, X: ::core::ffi::c_int, Y: ::core::ffi::c_int, nWidth: ::core::ffi::c_int, nHeight: ::core::ffi::c_int, hWndParent: HWND, hMenu: HMENU, hInstance: HINSTANCE, lpParam: LPVOID, ) -> HWND; // aclui-rust/src/types_i386.rs // gen:13b93f968a36
    pub fn DefWindowProcW(arg1: HWND, arg2: UINT, arg3: WPARAM, arg4: LPARAM) -> LRESULT; // aclui-rust/src/types_i386.rs // gen:aca94375b75d
    pub fn DeleteDC(arg1: HDC) -> BOOL; // aclui-rust/src/types_i386.rs // gen:879520c6bc24
    pub fn DeleteMenu(arg1: HMENU, arg2: UINT, arg3: UINT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:c6e121292dfd
    pub fn DeleteObject(arg1: HGDIOBJ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:000f9d795415
    pub fn DestroyAcceleratorTable(arg1: HACCEL) -> BOOL; // aclui-rust/src/types_i386.rs // gen:7ccc994361b1
    pub fn DestroyMenu(arg1: HMENU) -> BOOL; // aclui-rust/src/types_i386.rs // gen:5f33e0f590fb
    pub fn DestroyWindow(arg1: HWND) -> BOOL; // aclui-rust/src/types_i386.rs // gen:b6137cacf702
    pub fn DispatchMessageW(arg1: *const MSG) -> LRESULT; // aclui-rust/src/types_i386.rs // gen:a39094df6b0b
    pub fn DragAcceptFiles(arg1: HWND, arg2: BOOL); // desk-rust/src/types_i386.rs // gen:e340069934ba
    pub fn DragFinish(arg1: HDROP); // desk-rust/src/types_i386.rs // gen:49fb8f8fbcd2
    pub fn DragQueryFileW(hDrop: HDROP, iFile: UINT, lpszFile: LPWSTR, cch: UINT) -> UINT; // desk-rust/src/types_i386.rs // gen:51f39e1022f3
    pub fn DrawTextW( hdc: HDC, lpchText: LPCWSTR, cchText: ::core::ffi::c_int, lprc: LPRECT, format: UINT, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:7aafb2c6f792
    pub fn EndPaint(arg1: HWND, arg2: *const PAINTSTRUCT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:18adc222a446
    pub fn FillRect(arg1: HDC, arg2: LPCRECT, arg3: HBRUSH) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:b5824b2fd432
    pub fn FindClose(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:0f80793a5268
    pub fn FindFirstFileW(arg1: LPCWSTR, arg2: LPWIN32_FIND_DATAW) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:08dcd32fadea
    pub fn FindNextFileW(arg1: HANDLE, arg2: LPWIN32_FIND_DATAW) -> BOOL; // aclui-rust/src/types_i386.rs // gen:1a65a8f74265
    pub fn GdipCreateFromHDC(arg1: HDC, arg2: *mut *mut GpGraphics) -> GpStatus; // desk-rust/src/types_i386.rs // gen:e4eb70c1eb6e
    pub fn GdipCreateImageAttributes(arg1: *mut *mut GpImageAttributes) -> GpStatus; // desk-rust/src/types_i386.rs // gen:8d4d0ec8c274
    pub fn GdipDeleteGraphics(arg1: *mut GpGraphics) -> GpStatus; // desk-rust/src/types_i386.rs // gen:7716d34dc187
    pub fn GdipDisposeImage(arg1: *mut GpImage) -> GpStatus; // desk-rust/src/types_i386.rs // gen:c1170087b744
    pub fn GdipDisposeImageAttributes(arg1: *mut GpImageAttributes) -> GpStatus; // desk-rust/src/types_i386.rs // gen:80f0d6c6a5d6
    pub fn GdipDrawImageRectRect( arg1: *mut GpGraphics, arg2: *mut GpImage, arg3: REAL, arg4: REAL, arg5: REAL, arg6: REAL, arg7: REAL, arg8: REAL, arg9: REAL, arg10: REAL, arg11: GpUnit, arg12: *const GpImageAttributes, arg13: DrawImageAbort, arg14: *mut ::core::ffi::c_void, ) -> GpStatus; // desk-rust/src/types_i386.rs // gen:4282b4026a7a
    pub fn GdipGetImageDecoders(arg1: UINT, arg2: UINT, arg3: *mut ImageCodecInfo) -> GpStatus; // desk-rust/src/types_i386.rs // gen:3847b2d9d396
    pub fn GdipGetImageDecodersSize(arg1: *mut UINT, arg2: *mut UINT) -> GpStatus; // desk-rust/src/types_i386.rs // gen:6ceb9373589b
    pub fn GdipGetImageEncoders( numEncoders: UINT, size: UINT, encoders: *mut ImageCodecInfo, ) -> GpStatus; // desk-rust/src/types_i386.rs // gen:fa180fcfcdcc
    pub fn GdipGetImageEncodersSize(numEncoders: *mut UINT, size: *mut UINT) -> GpStatus; // desk-rust/src/types_i386.rs // gen:500816c9dd4a
    pub fn GdipGetImageFlags(arg1: *mut GpImage, arg2: *mut UINT) -> GpStatus; // desk-rust/src/types_i386.rs // gen:6bb18fe8aad1
    pub fn GdipGetImageHeight(arg1: *mut GpImage, arg2: *mut UINT) -> GpStatus; // desk-rust/src/types_i386.rs // gen:ca5fe001c3c9
    pub fn GdipGetImageRawFormat(arg1: *mut GpImage, arg2: *mut GUID) -> GpStatus; // desk-rust/src/types_i386.rs // gen:0812194e8000
    pub fn GdipGetImageWidth(arg1: *mut GpImage, arg2: *mut UINT) -> GpStatus; // desk-rust/src/types_i386.rs // gen:efd6cac6b252
    pub fn GdipGetPropertyItem( arg1: *mut GpImage, arg2: PROPID, arg3: UINT, arg4: *mut PropertyItem, ) -> GpStatus; // desk-rust/src/types_i386.rs // gen:e1b895f2ba42
    pub fn GdipGetPropertyItemSize(arg1: *mut GpImage, arg2: PROPID, arg3: *mut UINT) -> GpStatus; // desk-rust/src/types_i386.rs // gen:b835f084b74d
    pub fn GdipImageGetFrameCount( arg1: *mut GpImage, arg2: *const GUID, arg3: *mut UINT, ) -> GpStatus; // desk-rust/src/types_i386.rs // gen:9973ed7d7a86
    pub fn GdipImageGetFrameDimensionsCount(arg1: *mut GpImage, arg2: *mut UINT) -> GpStatus; // desk-rust/src/types_i386.rs // gen:44cacd74800a
    pub fn GdipImageGetFrameDimensionsList( arg1: *mut GpImage, arg2: *mut GUID, arg3: UINT, ) -> GpStatus; // desk-rust/src/types_i386.rs // gen:ba7eca2c20fd
    pub fn GdipImageRotateFlip(arg1: *mut GpImage, arg2: ::core::ffi::c_uint) -> GpStatus; // desk-rust/src/types_i386.rs // gen:98641418043b
    pub fn GdipImageSelectActiveFrame( arg1: *mut GpImage, arg2: *const GUID, arg3: UINT, ) -> GpStatus; // desk-rust/src/types_i386.rs // gen:aacf653ffb3c
    pub fn GdipLoadImageFromStream(arg1: *mut IStream, arg2: *mut *mut GpImage) -> GpStatus; // desk-rust/src/types_i386.rs // gen:4283e3fb0572
    pub fn GdipSaveImageToFile( arg1: *mut GpImage, arg2: *const WCHAR, arg3: *const CLSID, arg4: *const EncoderParameters, ) -> GpStatus; // desk-rust/src/types_i386.rs // gen:c81261daa12e
    pub fn GdipSetImageAttributesWrapMode( arg1: *mut GpImageAttributes, arg2: ::core::ffi::c_uint, arg3: ARGB, arg4: BOOL, ) -> GpStatus; // desk-rust/src/types_i386.rs // gen:d653bbbe58b5
    pub fn GdipSetInterpolationMode(arg1: *mut GpGraphics, arg2: ::core::ffi::c_int) -> GpStatus; // desk-rust/src/types_i386.rs // gen:5febab661445
    pub fn GdipSetSmoothingMode(arg1: *mut GpGraphics, arg2: ::core::ffi::c_int) -> GpStatus; // desk-rust/src/types_i386.rs // gen:f53b33d4e9d6
    pub fn GdiplusShutdown(arg1: ULONG_PTR); // desk-rust/src/types_i386.rs // gen:07e4724d613f
    pub fn GdiplusStartup( arg1: *mut ULONG_PTR, arg2: *const GdiplusStartupInput, arg3: *mut GdiplusStartupOutput, ) -> Status; // desk-rust/src/types_i386.rs // gen:6c3af30268bd
    pub fn GetBkColor(arg1: HDC) -> COLORREF; // aclui-rust/src/types_i386.rs // gen:b4936793c2ea
    pub fn GetClientRect(arg1: HWND, arg2: LPRECT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:ef10fc0cc6f5
    pub fn GetCurrentThread() -> HANDLE; // aclui-rust/src/types_i386.rs // gen:dde70d52bf8b
    pub fn GetDlgItem(arg1: HWND, arg2: ::core::ffi::c_int) -> HWND; // aclui-rust/src/types_i386.rs // gen:102d2f98c4f8
    pub fn GetFileSize(arg1: HANDLE, arg2: PDWORD) -> DWORD; // aclui-rust/src/types_i386.rs // gen:8fafee364f22
    pub fn GetFullPathNameW(arg1: LPCWSTR, arg2: DWORD, arg3: LPWSTR, arg4: *mut LPWSTR) -> DWORD; // aclui-rust/src/types_i386.rs // gen:496f60eb8c23
    pub fn GetKeyState(arg1: ::core::ffi::c_int) -> SHORT; // aclui-rust/src/types_i386.rs // gen:39ec0894e330
    pub fn GetLastError() -> DWORD; // aclui-rust/src/types_i386.rs // gen:50e246193424
    pub fn GetMenuItemCount(arg1: HMENU) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:ef15aafc1058
    pub fn GetMenuItemInfoW(arg1: HMENU, arg2: UINT, arg3: BOOL, arg4: LPMENUITEMINFOW) -> BOOL; // aclui-rust/src/types_i386.rs // gen:9e4d6ffce0dd
    pub fn GetMessageW(arg1: LPMSG, arg2: HWND, arg3: UINT, arg4: UINT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:2b769d30b290
    pub fn GetParent(arg1: HWND) -> HWND; // aclui-rust/src/types_i386.rs // gen:b32eec491703
    pub fn GetProcessHeap() -> HANDLE; // aclui-rust/src/types_i386.rs // gen:8b50fa1e44f3
    pub fn GetSaveFileNameW(arg1: LPOPENFILENAMEW) -> BOOL; // desk-rust/src/types_i386.rs // gen:818d5208a0f6
    pub fn GetScrollInfo(arg1: HWND, arg2: ::core::ffi::c_int, arg3: LPSCROLLINFO) -> BOOL; // aclui-rust/src/types_i386.rs // gen:40875ca60636
    pub fn GetScrollPos(arg1: HWND, arg2: ::core::ffi::c_int) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:be27362e26ab
    pub fn GetStockObject(arg1: ::core::ffi::c_int) -> HGDIOBJ; // aclui-rust/src/types_i386.rs // gen:8772d4db357e
    pub fn GetSysColor(arg1: ::core::ffi::c_int) -> DWORD; // aclui-rust/src/types_i386.rs // gen:c9941b9f7982
    #[cfg_attr(target_arch = "x86", link_name = "GetWindowLongW")]
    pub fn GetWindowLongPtrW(hWnd: HWND, nIndex: INT) -> LONG_PTR; // charmap-rust/src/prelude.rs // gen:79545aae4953
    pub fn GetWindowPlacement(arg1: HWND, arg2: *mut WINDOWPLACEMENT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:fb158f1f4e51
    pub fn GetWindowRect(arg1: HWND, arg2: LPRECT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:c643e52829aa
    pub fn GlobalAlloc(arg1: UINT, arg2: SIZE_T) -> HGLOBAL; // aclui-rust/src/types_i386.rs // gen:11e043ac3ce1
    pub fn GlobalFree(arg1: HGLOBAL) -> HGLOBAL; // aclui-rust/src/types_i386.rs // gen:02a360224daf
    pub fn GlobalLock(arg1: HGLOBAL) -> LPVOID; // aclui-rust/src/types_i386.rs // gen:d2174921f32f
    pub fn GlobalUnlock(arg1: HGLOBAL) -> BOOL; // aclui-rust/src/types_i386.rs // gen:004d9f695d6d
    pub fn HeapAlloc(arg1: HANDLE, arg2: DWORD, arg3: SIZE_T) -> PVOID; // aclui-rust/src/types_i386.rs // gen:3aaa7317691b
    pub fn HeapFree(arg1: HANDLE, arg2: DWORD, arg3: PVOID) -> BOOL; // aclui-rust/src/types_i386.rs // gen:cd40b76d9b6b
    pub fn ImageList_AddMasked( himl: HIMAGELIST, hbmImage: HBITMAP, crMask: COLORREF, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:53c572488fc3
    pub fn ImageList_Create( cx: ::core::ffi::c_int, cy: ::core::ffi::c_int, flags: UINT, cInitial: ::core::ffi::c_int, cGrow: ::core::ffi::c_int, ) -> HIMAGELIST; // aclui-rust/src/types_i386.rs // gen:df417a9da654
    pub fn ImageList_Destroy(himl: HIMAGELIST) -> BOOL; // aclui-rust/src/types_i386.rs // gen:70aa3175c1d5
    pub fn InflateRect(arg1: LPRECT, arg2: ::core::ffi::c_int, arg3: ::core::ffi::c_int) -> BOOL; // aclui-rust/src/types_i386.rs // gen:9abd4088e245
    pub fn InitCommonControlsEx(arg1: *const INITCOMMONCONTROLSEX) -> BOOL; // aclui-rust/src/types_i386.rs // gen:26d5c70966b1
    pub fn InvalidateRect(arg1: HWND, arg2: LPCRECT, arg3: BOOL) -> BOOL; // aclui-rust/src/types_i386.rs // gen:614a217ea4ab
    pub fn IsIconic(arg1: HWND) -> BOOL; // aclui-rust/src/types_i386.rs // gen:5d7ff7f90413
    pub fn IsWindow(arg1: HWND) -> BOOL; // aclui-rust/src/types_i386.rs // gen:40af86961eab
    pub fn IsWindowVisible(arg1: HWND) -> BOOL; // aclui-rust/src/types_i386.rs // gen:284c2890a15a
    pub fn IsZoomed(arg1: HWND) -> BOOL; // aclui-rust/src/types_i386.rs // gen:6b453e6eeefa
    pub fn KillTimer(arg1: HWND, arg2: UINT_PTR) -> BOOL; // aclui-rust/src/types_i386.rs // gen:ba76aa7174f9
    pub fn LoadAcceleratorsW(arg1: HINSTANCE, arg2: LPCWSTR) -> HACCEL; // aclui-rust/src/types_i386.rs // gen:111c48fab24b
    pub fn LoadBitmapW(arg1: HINSTANCE, arg2: LPCWSTR) -> HBITMAP; // aclui-rust/src/types_i386.rs // gen:acaecfe97ea7
    pub fn LoadCursorW(arg1: HINSTANCE, arg2: LPCWSTR) -> HCURSOR; // aclui-rust/src/types_i386.rs // gen:88639451dc1c
    pub fn LoadIconW(hInstance: HINSTANCE, lpIconName: LPCWSTR) -> HICON; // aclui-rust/src/types_i386.rs // gen:188f1eee97bb
    pub fn LoadStringW( hInstance: HINSTANCE, uID: UINT, lpBuffer: LPWSTR, cchBufferMax: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:cb1bdfb02278
    pub fn MessageBeep(uType: UINT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:89bf78d97355
    pub fn MoveWindow( arg1: HWND, arg2: ::core::ffi::c_int, arg3: ::core::ffi::c_int, arg4: ::core::ffi::c_int, arg5: ::core::ffi::c_int, arg6: BOOL, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:dd7ecd6b3241
    pub fn MultiByteToWideChar( arg1: UINT, arg2: DWORD, arg3: LPCSTR, arg4: ::core::ffi::c_int, arg5: LPWSTR, arg6: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:364345b52ec2
    pub fn OffsetRect(arg1: LPRECT, arg2: ::core::ffi::c_int, arg3: ::core::ffi::c_int) -> BOOL; // aclui-rust/src/types_i386.rs // gen:268f21e4edae
    pub fn OleInitialize(pvReserved: LPVOID) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:9dacd1b074bc
    pub fn OleUninitialize(); // aclui-rust/src/types_i386.rs // gen:417889f6b1eb
    pub fn PathCombineW(arg1: LPWSTR, arg2: LPCWSTR, arg3: LPCWSTR) -> LPWSTR; // desk-rust/src/types_i386.rs // gen:3f6026e6180f
    pub fn PathFindExtensionW(pszPath: LPCWSTR) -> LPWSTR; // desk-rust/src/types_i386.rs // gen:bc29d68334c3
    pub fn PathFindFileNameW(pszPath: LPCWSTR) -> LPWSTR; // desk-rust/src/types_i386.rs // gen:4ccf1aedf654
    pub fn PathRemoveFileSpecW(arg1: LPWSTR) -> BOOL; // desk-rust/src/types_i386.rs // gen:f7da14c60773
    pub fn PathUnquoteSpacesW(arg1: LPWSTR) -> BOOL; // desk-rust/src/types_i386.rs // gen:a8d0c4ec230a
    pub fn PostMessageW(arg1: HWND, arg2: UINT, arg3: WPARAM, arg4: LPARAM) -> BOOL; // aclui-rust/src/types_i386.rs // gen:0a9a5cfcc4a2
    pub fn PostQuitMessage(arg1: ::core::ffi::c_int); // aclui-rust/src/types_i386.rs // gen:e66160582a3c
    pub fn ReadFile( arg1: HANDLE, arg2: PVOID, arg3: DWORD, arg4: PDWORD, arg5: LPOVERLAPPED, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:49bda6930c6d
    pub fn Rectangle( arg1: HDC, arg2: ::core::ffi::c_int, arg3: ::core::ffi::c_int, arg4: ::core::ffi::c_int, arg5: ::core::ffi::c_int, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:9abb05a9a8ca
    pub fn RegCloseKey(hKey: HKEY) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:d83c13224bef
    pub fn RegCreateKeyExW( hKey: HKEY, lpSubKey: LPCWSTR, Reserved: DWORD, lpClass: LPWSTR, dwOptions: DWORD, samDesired: REGSAM, lpSecurityAttributes: LPSECURITY_ATTRIBUTES, phkResult: PHKEY, lpdwDisposition: PDWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:987a8cb30309
    pub fn RegOpenKeyExW( arg1: HKEY, arg2: LPCWSTR, arg3: DWORD, arg4: REGSAM, arg5: PHKEY, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:a5045db5aff0
    pub fn RegQueryValueExW( hKey: HKEY, lpValueName: LPCWSTR, lpReserved: LPDWORD, lpType: LPDWORD, lpData: LPBYTE, lpcbData: LPDWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:cef016468a4f
    pub fn RegSetValueExW( hKey: HKEY, lpValueName: LPCWSTR, Reserved: DWORD, dwType: DWORD, lpData: *const BYTE, cbData: DWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:0e225f333c0f
    pub fn RegisterClassW(arg1: *const WNDCLASSW) -> ATOM; // aclui-rust/src/types_i386.rs // gen:a0f3499ecb71
    pub fn ReleaseCapture() -> BOOL; // aclui-rust/src/types_i386.rs // gen:f65ac03e873d
    pub fn SHAddToRecentDocs(arg1: UINT, arg2: LPCVOID); // desk-rust/src/types_i386.rs // gen:b31692198b11
    pub fn SHAlloc(arg1: SIZE_T) -> LPVOID; // desk-rust/src/types_i386.rs // gen:ca09ee22c2ea
    pub fn SHBindToParent( pidl: PCIDLIST_ABSOLUTE, riid: *const IID, ppv: *mut LPVOID, ppidlLast: *mut PCUITEMID_CHILD, ) -> HRESULT; // desk-rust/src/types_i386.rs // gen:e49e25754639
    pub fn SHCreateThread( pfnThreadProc: LPTHREAD_START_ROUTINE, pData: *mut ::core::ffi::c_void, flags: DWORD, pfnCallback: LPTHREAD_START_ROUTINE, ) -> BOOL; // desk-rust/src/types_i386.rs // gen:f4463e062047
    pub fn SHCreateWorkerWindowW(wndProc: WNDPROC, hWndParent: HWND, dwExStyle: DWORD, dwStyle: DWORD, hMenu: HMENU, wnd_extra: LONG_PTR,) -> HWND; // shlwapi-rust/src/shlwapi/ordinal.rs // gen:07da8c247557
    pub fn SHFileOperationW(arg1: LPSHFILEOPSTRUCTW) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:c1d1cc49429c
    pub fn SHForwardContextMenuMsg(pUnk: *mut IUnknown, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, pResult: *mut LRESULT, useIContextMenu2: BOOL,) -> HRESULT; // shlwapi-rust/src/shlwapi/rosordinal.rs // gen:0885a8f17ae3
    pub fn SHFree(arg1: LPVOID); // desk-rust/src/types_i386.rs // gen:cc4d9f30aef2
    pub fn SelectObject(arg1: HDC, arg2: HGDIOBJ) -> HGDIOBJ; // aclui-rust/src/types_i386.rs // gen:6f8d653c63e8
    pub fn SendDlgItemMessageW( arg1: HWND, arg2: ::core::ffi::c_int, arg3: UINT, arg4: WPARAM, arg5: LPARAM, ) -> LRESULT; // aclui-rust/src/types_i386.rs // gen:450c63aa5336
    pub fn SendMessageW(arg1: HWND, arg2: UINT, arg3: WPARAM, arg4: LPARAM) -> LRESULT; // aclui-rust/src/types_i386.rs // gen:9028b9ea3245
    pub fn SetBkColor(arg1: HDC, arg2: COLORREF) -> COLORREF; // aclui-rust/src/types_i386.rs // gen:22a8c2b814b1
    pub fn SetCapture(hWnd: HWND) -> HWND; // aclui-rust/src/types_i386.rs // gen:6f0f3e8f4f32
    pub fn SetCursor(arg1: HCURSOR) -> HCURSOR; // aclui-rust/src/types_i386.rs // gen:2ccc224e8201
    pub fn SetRect( arg1: LPRECT, arg2: ::core::ffi::c_int, arg3: ::core::ffi::c_int, arg4: ::core::ffi::c_int, arg5: ::core::ffi::c_int, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:9d720f054480
    pub fn SetScrollInfo( arg1: HWND, arg2: ::core::ffi::c_int, arg3: LPCSCROLLINFO, arg4: BOOL, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:700e4d4e8342
    pub fn SetTextColor(arg1: HDC, arg2: COLORREF) -> COLORREF; // aclui-rust/src/types_i386.rs // gen:fdf2d6a2a524
    pub fn SetThreadPriority(arg1: HANDLE, arg2: ::core::ffi::c_int) -> BOOL; // aclui-rust/src/types_i386.rs // gen:ebf7fb351df2
    pub fn SetTimer(arg1: HWND, arg2: UINT_PTR, arg3: UINT, arg4: TIMERPROC) -> UINT_PTR; // aclui-rust/src/types_i386.rs // gen:4ec7a1ac58ac
    #[cfg_attr(target_arch = "x86", link_name = "SetWindowLongW")]
    pub fn SetWindowLongPtrW(hWnd: HWND, nIndex: INT, dwNewLong: LONG_PTR) -> LONG_PTR; // charmap-rust/src/prelude.rs // gen:07cfdf4cb040
    pub fn SetWindowTextW(arg1: HWND, arg2: LPCWSTR) -> BOOL; // aclui-rust/src/types_i386.rs // gen:ae46b8770144
    pub fn ShellExecuteExW(arg1: LPSHELLEXECUTEINFOW) -> BOOL; // desk-rust/src/types_i386.rs // gen:3aa3fbb98696
    pub fn ShowScrollBar(arg1: HWND, arg2: ::core::ffi::c_int, arg3: BOOL) -> BOOL; // aclui-rust/src/types_i386.rs // gen:00f3597efb74
    pub fn ShowWindow(arg1: HWND, arg2: ::core::ffi::c_int) -> BOOL; // aclui-rust/src/types_i386.rs // gen:a99a94e9f6ba
    pub fn StrStrW(pszFirst: LPCWSTR, pszSrch: LPCWSTR) -> LPWSTR; // desk-rust/src/types_i386.rs // gen:381fe88d6639
    pub fn TrackPopupMenuEx( arg1: HMENU, arg2: UINT, arg3: ::core::ffi::c_int, arg4: ::core::ffi::c_int, arg5: HWND, arg6: LPTPMPARAMS, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:05ea5e871263
    pub fn TranslateAcceleratorW(arg1: HWND, arg2: HACCEL, arg3: LPMSG) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:fdec22a6f021
    pub fn TranslateMessage(arg1: *const MSG) -> BOOL; // aclui-rust/src/types_i386.rs // gen:66dd7ed322c3
    pub fn UpdateWindow(arg1: HWND) -> BOOL; // aclui-rust/src/types_i386.rs // gen:83f7aad48cfb
    pub fn lstrcmpiW(arg1: LPCWSTR, arg2: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:f3454dea79d1
    pub fn lstrlenW(arg1: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:244f3df56f54
}
// ==== end port resolve ====

// ==== port resolve: cross-TU definitions (generated) ====
pub use crate::shimgvw::loader::BitmapInfoHeader;
pub use crate::shimgvw::util::DisplayHelp;
pub use crate::shimgvw::util::DoShellContextMenuOnFile;
pub use crate::shimgvw::util::EnableCommandIfVerbExists;
pub use crate::shimgvw::util::ShellExecuteVerb;
// ==== end cross-TU definitions ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfExW, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, RtlUnicodeStringPrintf, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbLengthW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfExW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCbLengthW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};
pub use conutils_h::{AnsiText, Binary, CON_STREAM, CON_STREAM_MODE, CON_WRITE_FUNC, ConInitStdStreams, ConInitStdStreamsAndMode, ConMsgPrintf, ConMsgPuts, ConPrintf, ConPrintfV, ConPuts, ConResMsgPrintf, ConResMsgPrintfEx, ConResPrintf, ConResPrintfEx, ConResPrintfV, ConResPuts, ConResPutsEx, ConSetThreadUILanguage, ConStdStreamsSetCacheCodePage, ConStreamGetOSHandle, ConStreamInit, ConStreamInitEx, ConStreamSetCacheCodePage, ConStreamSetMode, ConStreamSetOSHandle, ConStreamWrite, ConWrite, INVALID_CP, K32LoadStringW, PCON_STREAM, StdErr, StdIn, StdOut, UTF16Text, UTF8Text, WideText, csStdErr, csStdIn, csStdOut};

// ==== port facts: constants evaluated by clang from the C headers (generated -- `rustconv port resolve`) ====
pub const MAX_ZOOM: u32 = 0xFA0; // clang, shimgvw.c
pub const MIN_ZOOM: u32 = 5; // clang, shimgvw.c
// ==== end port facts ====

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// HIMAGELIST: c2rust, shimgvw.c
pub type HIMAGELIST = *mut _IMAGELIST;
// ==== end port local types ====

// ==== port externs: C functions declared outside the island -- c2rust signature, clang calling convention (generated -- `rustconv port resolve`) ====
extern "system" {
    pub fn ILCreateFromPathW(_: PCWSTR) -> PIDLIST_ABSOLUTE; // util.c
}
pub use crate::prelude::DefWindowProcW as DefWindowProc; // sdk alias
pub use crate::prelude::ILCreateFromPathW as ILCreateFromPath; // sdk alias
pub use crate::prelude::PostMessageW as PostMessage; // sdk alias
pub use crate::prelude::SendMessageW as SendMessage; // sdk alias
// ==== end port externs ====

// ==== port resolve: UNICODE TCHAR family (generated) ====
pub type TCHAR = WCHAR;
pub type PTCHAR = *mut WCHAR;
pub type TBYTE = WCHAR;
pub type PTBYTE = *mut WCHAR;
pub type LPTSTR = LPWSTR;
pub type LPCTSTR = LPCWSTR;
pub type PTSTR = LPWSTR;
pub type PCTSTR = LPCWSTR;
pub type LPTCH = LPWSTR;
pub type PTCH = LPWSTR;
// ==== end UNICODE TCHAR family ====

// ==== port resolve: INITGUID storage (generated) ====
#[no_mangle]
pub static IID_IContextMenu: GUID = GUID { Data1: 0x000214e4, Data2: 0x0000, Data3: 0x0000, Data4: [0xc0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46] };
#[no_mangle]
pub static IID_IShellFolder: GUID = GUID { Data1: 0x000214e6, Data2: 0x0000, Data3: 0x0000, Data4: [0xc0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46] };
// ==== end INITGUID storage ====
