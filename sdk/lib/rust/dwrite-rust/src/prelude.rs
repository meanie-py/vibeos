//! dwrite-rust prelude — the single import surface the translated modules use.
//! Bridges the bindgen `types` island and the translated C. Anything bindgen leaves out
//! (CRT, inlines, sibling-C externs, hand-transcribed consts) is declared here ONCE.
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

pub use crate::types::*;

// <assert.h> as these modules are built (no NDEBUG): a false expression calls the CRT's
// `_assert`. A `macro_rules!` in this `#[macro_use]` prelude beats core's `assert!` by textual
// scope (a `pub use` would be ambiguous with it, E0659); d3d11-rust's prelude does the same.
macro_rules! assert {
    ($($t:tt)*) => { ::win32macros_rust::assert!($($t)*) };
}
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
// reactos/debug.h DPRINT/UNIMPLEMENTED — MACROS, never out-of-line fns
// (field manual §9.65: an out-of-line no-op is an optimization barrier). debug_macros.py
// rewrites C's bare `UNIMPLEMENTED;` to `UNIMPLEMENTED!()`, so the prelude must have it.
// DPRINT1 and UNIMPLEMENTED PRINT in this DBG=1 tree, kernel and user mode alike: it comes from
// win32macros-rust with the other macros. DPRINT is off, but its arguments still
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
pub use win32macros_rust::{ALIGN_UP, ARRAYSIZE, ARRAY_SIZE, ASSERT, C_ASSERT, CopyMemory, DBG_TYPECHECK, DBG_UNREFERENCED_LOCAL_VARIABLE, DECLARE_CONST_UNICODE_STRING, DPRINT1, DWLP_DLGPROC, DWLP_MSGRESULT, DWLP_USER, ERR_ON, FAILED_UNEXPECTEDLY, FD_SET, FD_ZERO, FIELD_OFFSET, FIXME_ON, GET_WHEEL_DELTA_WPARAM, GET_X_LPARAM, GET_Y_LPARAM, GetAValue, GetBValue, GetGValue, GetRValue, HIBYTE, HIWORD, HRESULT_FROM_WIN32, HandleToUlong, IDE_SET_ADVANCE_PIO_MODE, IDE_SET_DEFAULT_PIO_MODE, IDE_SET_MWDMA_MODE, IDE_SET_SWDMA_MODE, IDE_SET_UDMA_MODE, INVALID_HANDLE_VALUE, IS_INTRESOURCE, InitializeObjectAttributes, IntToPtr, InterlockedCompareExchange, InterlockedCompareExchangePointer, InterlockedDecrement, InterlockedDecrement64, InterlockedExchange, InterlockedExchangePointer, InterlockedIncrement, InterlockedIncrement64, IsContainerPartition, IsEqualGUID, IsFTPartition, IsRecognizedPartition, LANGIDFROMLCID, LOBYTE, LOWORD, LongToHandle, LongToPtr, MAKEINTATOM, MAKEINTRESOURCEA, MAKEINTRESOURCEW, MAKELANGID, MAKELCID, MAKELONG, MAKEWORD, MoveMemory, PAGE_ROUND_UP, PRIMARYLANGID, PtrToInt, PtrToLong, PtrToUint, PtrToUlong, RGB, RGBA, RTL_CONSTANT_STRING, RTL_CONTAINS_FIELD, RTL_FIELD_SIZE, RTL_NUMBER_OF, RTL_NUMBER_OF_FIELD, RTL_SIZEOF_THROUGH_FIELD, RtlCopyMemory, RtlFillMemory, RtlGetProcessHeap, RtlMoveMemory, RtlSecureZeroMemory, RtlZeroMemory, SORTIDFROMLCID, SRB_STATUS, SUBLANGID, SecureZeroMemory, TRACE_ON, UIntToPtr, ULongToHandle, ULongToPtr, UNICODE_NULL, UNIMPLEMENTED_DBGBREAK, UNREACHABLE, UNREFERENCED_PARAMETER, UintToPtr, UlongToHandle, UlongToPtr, WARN_ON, WINE_ERR, WINE_ERR_, WINE_FIXME, WINE_FIXME_, WINE_TRACE, WINE_TRACE_, WINE_WARN, WINE_WARN_, ZeroMemory, __HRESULT_FROM_WIN32, __debugbreak, __p___argc, __p___argv, __p___wargv, __p__environ, __p__pgmptr, __p__wenviron, __p__wpgmptr, __wine_dprintf, __wine_is_debug_on, _byteswap_uint64, _byteswap_ulong, _byteswap_ushort, _countof, debugstr_a, debugstr_an, debugstr_fourcc, debugstr_guid, debugstr_time, debugstr_variant, debugstr_vt, debugstr_w, debugstr_wn, heap_alloc, heap_alloc_zero, heap_calloc, heap_free, heap_realloc, iswalnum, iswalpha, iswcntrl, iswdigit, iswgraph, iswlower, iswprint, iswpunct, iswspace, iswupper, iswxdigit, lrintf, strlenW, tolowerW, wide_bytes, wine_dbgstr_a, wine_dbgstr_fourcc, wine_dbgstr_guid, wine_dbgstr_longlong, wine_dbgstr_point, wine_dbgstr_rect, wine_dbgstr_variant, wine_dbgstr_vt, wine_dbgstr_w};

// The island re-exports the base NT identity: pub use ntdll_sys::nt::*;

// ==== port variadic: C-variadic entry points, va_entry! thunks in the crate's src/va_entries.rs (generated -- `rustconv port integrate`) ====
extern "C" {
    pub fn FT_Message(format: *const core::ffi::c_char, ...);
    pub fn FT_Panic(format: *const i8, ...);
}
// ==== end port variadic ====

// ==== port macros: SDK header macros, lowered from the preprocessor's own expansion (generated -- re-run `rustconv port macros`) ====
#[macro_export] macro_rules! DWRITE_MAKE_OPENTYPE_TAG { ($p0:expr, $p1:expr, $p2:expr, $p3:expr $(,)?) => { (((((((($p3) as UINT8)) as UINT32) << 24) | ((((($p2) as UINT8)) as UINT32) << 16)) | ((((($p1) as UINT8)) as UINT32) << 8)) | (((($p0) as UINT8)) as UINT32)) }; } // gen:938eb8c444fd
#[macro_export] macro_rules! FT_IS_SCALABLE { ($p0:expr $(,)?) => { (((((((::win32macros_rust::c_arith::c_and((*$p0).face_flags, (1i32 << 0i32)))) as isize == 0) as c_int)) as isize == 0) as c_int) }; } // gen:22550d84e1ac
#[macro_export] macro_rules! GET_BE_DWORD { ($p0:expr $(,)?) => { RtlUlongByteSwap((($p0) as _)) }; } // gen:6d54c573d931
#[macro_export] macro_rules! GET_BE_WORD { ($p0:expr $(,)?) => { RtlUshortByteSwap((($p0) as _)) }; } // gen:5a5ad0c607de
#[macro_export] macro_rules! IS_HIGH_SURROGATE { ($p0:expr $(,)?) => { ((((((($p0 >= 0xd800) as c_int)) as isize) != 0) && ((((($p0 <= 0xdbff) as c_int)) as isize) != 0)) as c_int) }; } // gen:d716917c6255
#[macro_export] macro_rules! IS_LOW_SURROGATE { ($p0:expr $(,)?) => { ((((((($p0 >= 0xdc00) as c_int)) as isize) != 0) && ((((($p0 <= 0xdfff) as c_int)) as isize) != 0)) as c_int) }; } // gen:dd812ae7fbfd
#[macro_export] macro_rules! IsEqualIID { ($p0:expr, $p1:expr $(,)?) => { (((memcmp((($p0) as _), (($p1) as _), ((core::mem::size_of::<GUID>()) as _))) as isize == 0) as c_int) }; } // gen:aa85287a8771
#[macro_export] macro_rules! max { ($p0:expr, $p1:expr $(,)?) => { (if ((($p0 > $p1) as c_int)) as isize != 0 { $p0 } else { $p1 }) }; } // gen:29bb71d79dfd
#[macro_export] macro_rules! min { ($p0:expr, $p1:expr $(,)?) => { (if ((($p0 < $p1) as c_int)) as isize != 0 { $p0 } else { $p1 }) }; } // gen:fb1d8a90940a
pub const DWRITE_E_ALREADYREGISTERED: HRESULT = ((0x88985006u32) as HRESULT); // gen:b94b067345c9
pub const DWRITE_E_FILEFORMAT: HRESULT = ((0x88985000u32) as HRESULT); // gen:f33d300dda76
pub const DWRITE_E_FILENOTFOUND: HRESULT = ((0x88985003u32) as HRESULT); // gen:40a9a8611d95
pub const DWRITE_E_FLOWDIRECTIONCONFLICTS: HRESULT = ((0x8898500Bu32) as HRESULT); // gen:f9c6334b9f78
pub const DWRITE_E_NOCOLOR: HRESULT = ((0x8898500Cu32) as HRESULT); // gen:71832c486b67
pub const DWRITE_E_NOFONT: HRESULT = ((0x88985002u32) as HRESULT); // gen:25f0b5c00365
pub const DWRITE_E_UNSUPPORTEDOPERATION: HRESULT = ((0x88985009u32) as HRESULT); // gen:6889d31deb82
pub const E_FAIL: HRESULT = ((0x80004005u32) as HRESULT); // gen:1275c1cb9e8d
pub const E_INVALIDARG: HRESULT = ((0x80070057u32) as HRESULT); // gen:cd8a52171603
pub const E_NOINTERFACE: HRESULT = ((0x80004002u32) as HRESULT); // gen:80daa5b2ffa6
pub const E_NOTIMPL: HRESULT = ((0x80004001u32) as HRESULT); // gen:cbf314acc21c
pub const E_OUTOFMEMORY: HRESULT = ((0x8007000Eu32) as HRESULT); // gen:98bee37aa995
pub const E_UNEXPECTED: HRESULT = ((0x8000FFFFu32) as HRESULT); // gen:c1fe647c5e73
pub const HKEY_CURRENT_USER: HKEY = ((((((0x80000001u32) as LONG)) as LONG_PTR)) as HKEY); // gen:f003d9cba1a1
pub const HKEY_LOCAL_MACHINE: HKEY = ((((((0x80000002u32) as LONG)) as LONG_PTR)) as HKEY); // gen:6463b26ca00d
#[inline] // gen:479b8b2dd1f0
pub unsafe fn ID2D1SimplifiedGeometrySink_AddBeziers(This: *mut ID2D1SimplifiedGeometrySink, beziers: *const D2D1_BEZIER_SEGMENT, count: UINT32) { ((*(*This).lpVtbl).AddBeziers.unwrap_unchecked())(This, beziers, count) } // widl C wrapper
#[inline] // gen:b05651b839e9
pub unsafe fn ID2D1SimplifiedGeometrySink_AddLines(This: *mut ID2D1SimplifiedGeometrySink, points: *const D2D1_POINT_2F, count: UINT32) { ((*(*This).lpVtbl).AddLines.unwrap_unchecked())(This, points, count) } // widl C wrapper
#[inline] // gen:beb45847e61f
pub unsafe fn ID2D1SimplifiedGeometrySink_AddRef(This: *mut ID2D1SimplifiedGeometrySink) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:9c85c8e4dfb6
pub unsafe fn ID2D1SimplifiedGeometrySink_BeginFigure(This: *mut ID2D1SimplifiedGeometrySink, startPoint: D2D1_POINT_2F, figureBegin: D2D1_FIGURE_BEGIN) { ((*(*This).lpVtbl).BeginFigure.unwrap_unchecked())(This, startPoint, figureBegin) } // widl C wrapper
#[inline] // gen:7925ba742bbc
pub unsafe fn ID2D1SimplifiedGeometrySink_EndFigure(This: *mut ID2D1SimplifiedGeometrySink, figureEnd: D2D1_FIGURE_END) { ((*(*This).lpVtbl).EndFigure.unwrap_unchecked())(This, figureEnd) } // widl C wrapper
#[inline] // gen:e50f70e90a39
pub unsafe fn ID2D1SimplifiedGeometrySink_SetFillMode(This: *mut ID2D1SimplifiedGeometrySink, mode: D2D1_FILL_MODE) { ((*(*This).lpVtbl).SetFillMode.unwrap_unchecked())(This, mode) } // widl C wrapper
#[inline] // gen:b3846ad2abe9
pub unsafe fn IDWriteBitmapRenderTarget1_AddRef(This: *mut IDWriteBitmapRenderTarget1) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:b1070a4b2573
pub unsafe fn IDWriteBitmapRenderTarget1_Release(This: *mut IDWriteBitmapRenderTarget1) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:68436d5573db
pub unsafe fn IDWriteColorGlyphRunEnumerator1_AddRef(This: *mut IDWriteColorGlyphRunEnumerator1) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:64e26a0cb0ec
pub unsafe fn IDWriteColorGlyphRunEnumerator1_Release(This: *mut IDWriteColorGlyphRunEnumerator1) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:7d5e7eb7131b
pub unsafe fn IDWriteFactory5_CreateFontFaceReference_(This: *mut IDWriteFactory5, file: *mut IDWriteFontFile, index: UINT32, simulations: DWRITE_FONT_SIMULATIONS, reference: *mut *mut IDWriteFontFaceReference) -> HRESULT { ((*(*This).lpVtbl).CreateFontFaceReference_.unwrap_unchecked())(This, file, index, simulations, reference) } // widl C wrapper
#[inline] // gen:1fcd89316cca
pub unsafe fn IDWriteFactory5_GetSystemFontCollection(This: *mut IDWriteFactory5, include_downloadable: BOOL, collection: *mut *mut IDWriteFontCollection1, check_for_updates: BOOL) -> HRESULT { ((*(*This).lpVtbl).IDWriteFactory3_GetSystemFontCollection.unwrap_unchecked())(This, include_downloadable, collection, check_for_updates) } // widl C wrapper
#[inline] // gen:72aed49aa6b8
pub unsafe fn IDWriteFactory7_AddRef(This: *mut IDWriteFactory7) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:cec228cb8437
pub unsafe fn IDWriteFactory7_CreateCustomFontFileReference(This: *mut IDWriteFactory7, reference_key: *const ::core::ffi::c_void, key_size: UINT32, loader: *mut IDWriteFontFileLoader, font_file: *mut *mut IDWriteFontFile) -> HRESULT { ((*(*This).lpVtbl).CreateCustomFontFileReference.unwrap_unchecked())(This, reference_key, key_size, loader, font_file) } // widl C wrapper
#[inline] // gen:cd4b7887b632
pub unsafe fn IDWriteFactory7_CreateCustomRenderingParams(This: *mut IDWriteFactory7, gamma: FLOAT, enhanced_contrast: FLOAT, grayscale_enhanced_contrast: FLOAT, cleartype_level: FLOAT, pixel_geometry: DWRITE_PIXEL_GEOMETRY, rendering_mode: DWRITE_RENDERING_MODE1, gridfit_mode: DWRITE_GRID_FIT_MODE, params: *mut *mut IDWriteRenderingParams3) -> HRESULT { ((*(*This).lpVtbl).IDWriteFactory3_CreateCustomRenderingParams.unwrap_unchecked())(This, gamma, enhanced_contrast, grayscale_enhanced_contrast, cleartype_level, pixel_geometry, rendering_mode, gridfit_mode, params) } // widl C wrapper
#[inline] // gen:83c1ad18ffa9
pub unsafe fn IDWriteFactory7_CreateFontFace(This: *mut IDWriteFactory7, facetype: DWRITE_FONT_FACE_TYPE, files_number: UINT32, font_files: *const *mut IDWriteFontFile, index: UINT32, sim_flags: DWRITE_FONT_SIMULATIONS, font_face: *mut *mut IDWriteFontFace) -> HRESULT { ((*(*This).lpVtbl).CreateFontFace.unwrap_unchecked())(This, facetype, files_number, font_files, index, sim_flags, font_face) } // widl C wrapper
#[inline] // gen:5e55e911ef89
pub unsafe fn IDWriteFactory7_CreateFontFaceReference(This: *mut IDWriteFactory7, file: *mut IDWriteFontFile, face_index: UINT32, simulations: DWRITE_FONT_SIMULATIONS, axis_values: *const DWRITE_FONT_AXIS_VALUE, num_axis: UINT32, face_ref: *mut *mut IDWriteFontFaceReference1) -> HRESULT { ((*(*This).lpVtbl).IDWriteFactory6_CreateFontFaceReference.unwrap_unchecked())(This, file, face_index, simulations, axis_values, num_axis, face_ref) } // widl C wrapper
#[inline] // gen:9c627fd7c8ba
pub unsafe fn IDWriteFactory7_CreateFontFaceReference_(This: *mut IDWriteFactory7, file: *mut IDWriteFontFile, index: UINT32, simulations: DWRITE_FONT_SIMULATIONS, reference: *mut *mut IDWriteFontFaceReference) -> HRESULT { ((*(*This).lpVtbl).CreateFontFaceReference_.unwrap_unchecked())(This, file, index, simulations, reference) } // widl C wrapper
#[inline] // gen:407130b62795
pub unsafe fn IDWriteFactory7_CreateFontFileReference(This: *mut IDWriteFactory7, path: *const WCHAR, writetime: *const FILETIME, font_file: *mut *mut IDWriteFontFile) -> HRESULT { ((*(*This).lpVtbl).CreateFontFileReference.unwrap_unchecked())(This, path, writetime, font_file) } // widl C wrapper
#[inline] // gen:efede866e68a
pub unsafe fn IDWriteFactory7_CreateFontResource(This: *mut IDWriteFactory7, file: *mut IDWriteFontFile, face_index: UINT32, resource: *mut *mut IDWriteFontResource) -> HRESULT { ((*(*This).lpVtbl).CreateFontResource.unwrap_unchecked())(This, file, face_index, resource) } // widl C wrapper
#[inline] // gen:bb0c1882ea95
pub unsafe fn IDWriteFactory7_CreateGlyphRunAnalysis(This: *mut IDWriteFactory7, run: *const DWRITE_GLYPH_RUN, transform: *const DWRITE_MATRIX, rendering_mode: DWRITE_RENDERING_MODE1, measuring_mode: DWRITE_MEASURING_MODE, gridfit_mode: DWRITE_GRID_FIT_MODE, antialias_mode: DWRITE_TEXT_ANTIALIAS_MODE, origin_x: FLOAT, origin_y: FLOAT, analysis: *mut *mut IDWriteGlyphRunAnalysis) -> HRESULT { ((*(*This).lpVtbl).IDWriteFactory3_CreateGlyphRunAnalysis.unwrap_unchecked())(This, run, transform, rendering_mode, measuring_mode, gridfit_mode, antialias_mode, origin_x, origin_y, analysis) } // widl C wrapper
#[inline] // gen:b7f08876f71f
pub unsafe fn IDWriteFactory7_CreateMonitorRenderingParams(This: *mut IDWriteFactory7, monitor: HMONITOR, params: *mut *mut IDWriteRenderingParams) -> HRESULT { ((*(*This).lpVtbl).CreateMonitorRenderingParams.unwrap_unchecked())(This, monitor, params) } // widl C wrapper
#[inline] // gen:a31a371bfe7c
pub unsafe fn IDWriteFactory7_CreateTextLayout(This: *mut IDWriteFactory7, string: *const WCHAR, len: UINT32, format: *mut IDWriteTextFormat, max_width: FLOAT, max_height: FLOAT, layout: *mut *mut IDWriteTextLayout) -> HRESULT { ((*(*This).lpVtbl).CreateTextLayout.unwrap_unchecked())(This, string, len, format, max_width, max_height, layout) } // widl C wrapper
#[inline] // gen:97e69b31d96c
pub unsafe fn IDWriteFactory7_GetSystemFontFallback(This: *mut IDWriteFactory7, fallback: *mut *mut IDWriteFontFallback) -> HRESULT { ((*(*This).lpVtbl).GetSystemFontFallback.unwrap_unchecked())(This, fallback) } // widl C wrapper
#[inline] // gen:240ae0394892
pub unsafe fn IDWriteFactory7_QueryInterface(This: *mut IDWriteFactory7, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:fc32dbc99dec
pub unsafe fn IDWriteFactory7_RegisterFontFileLoader(This: *mut IDWriteFactory7, loader: *mut IDWriteFontFileLoader) -> HRESULT { ((*(*This).lpVtbl).RegisterFontFileLoader.unwrap_unchecked())(This, loader) } // widl C wrapper
#[inline] // gen:ff39c0ef26a7
pub unsafe fn IDWriteFactory7_Release(This: *mut IDWriteFactory7) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:5e5577ab17d3
pub unsafe fn IDWriteFactory7_UnregisterFontFileLoader(This: *mut IDWriteFactory7, loader: *mut IDWriteFontFileLoader) -> HRESULT { ((*(*This).lpVtbl).UnregisterFontFileLoader.unwrap_unchecked())(This, loader) } // widl C wrapper
#[inline] // gen:56adc377d03e
pub unsafe fn IDWriteFactory_CreateCustomFontFileReference(This: *mut IDWriteFactory, reference_key: *const ::core::ffi::c_void, key_size: UINT32, loader: *mut IDWriteFontFileLoader, font_file: *mut *mut IDWriteFontFile) -> HRESULT { ((*(*This).lpVtbl).CreateCustomFontFileReference.unwrap_unchecked())(This, reference_key, key_size, loader, font_file) } // widl C wrapper
#[inline] // gen:cb94a0adab91
pub unsafe fn IDWriteFactory_GetSystemFontCollection(This: *mut IDWriteFactory, collection: *mut *mut IDWriteFontCollection, check_for_updates: BOOL) -> HRESULT { ((*(*This).lpVtbl).GetSystemFontCollection.unwrap_unchecked())(This, collection, check_for_updates) } // widl C wrapper
#[inline] // gen:07f11aa1b2a6
pub unsafe fn IDWriteFont3_AddRef(This: *mut IDWriteFont3) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:b04d77ac1591
pub unsafe fn IDWriteFont3_GetFontFaceReference(This: *mut IDWriteFont3, reference: *mut *mut IDWriteFontFaceReference) -> HRESULT { ((*(*This).lpVtbl).GetFontFaceReference.unwrap_unchecked())(This, reference) } // widl C wrapper
#[inline] // gen:6282eff410c9
pub unsafe fn IDWriteFont3_HasCharacter(This: *mut IDWriteFont3, character: UINT32) -> BOOL { ((*(*This).lpVtbl).IDWriteFont3_HasCharacter.unwrap_unchecked())(This, character) } // widl C wrapper
#[inline] // gen:bf0531ba7f91
pub unsafe fn IDWriteFont3_Release(This: *mut IDWriteFont3) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:6d7b861c26f6
pub unsafe fn IDWriteFontCollection1_AddRef(This: *mut IDWriteFontCollection1) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:163274774d63
pub unsafe fn IDWriteFontCollection1_Release(This: *mut IDWriteFontCollection1) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:ea6f61a64559
pub unsafe fn IDWriteFontCollection3_AddRef(This: *mut IDWriteFontCollection3) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:5f08b7822328
pub unsafe fn IDWriteFontCollection3_FindFamilyName(This: *mut IDWriteFontCollection3, name: *const WCHAR, index: *mut UINT32, exists: *mut BOOL) -> HRESULT { ((*(*This).lpVtbl).FindFamilyName.unwrap_unchecked())(This, name, index, exists) } // widl C wrapper
#[inline] // gen:e6d899bbfe93
pub unsafe fn IDWriteFontCollection3_QueryInterface(This: *mut IDWriteFontCollection3, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:00dfa0b86e86
pub unsafe fn IDWriteFontCollection3_Release(This: *mut IDWriteFontCollection3) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:fe0dec59f81e
pub unsafe fn IDWriteFontCollectionLoader_AddRef(This: *mut IDWriteFontCollectionLoader) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:9e14041b27f2
pub unsafe fn IDWriteFontCollectionLoader_CreateEnumeratorFromKey(This: *mut IDWriteFontCollectionLoader, factory: *mut IDWriteFactory, key: *const ::core::ffi::c_void, key_size: UINT32, enumerator: *mut *mut IDWriteFontFileEnumerator) -> HRESULT { ((*(*This).lpVtbl).CreateEnumeratorFromKey.unwrap_unchecked())(This, factory, key, key_size, enumerator) } // widl C wrapper
#[inline] // gen:c5fd704238bf
pub unsafe fn IDWriteFontCollectionLoader_Release(This: *mut IDWriteFontCollectionLoader) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:864ee0185908
pub unsafe fn IDWriteFontCollection_AddRef(This: *mut IDWriteFontCollection) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:613a9bcded36
pub unsafe fn IDWriteFontCollection_FindFamilyName(This: *mut IDWriteFontCollection, name: *const WCHAR, index: *mut UINT32, exists: *mut BOOL) -> HRESULT { ((*(*This).lpVtbl).FindFamilyName.unwrap_unchecked())(This, name, index, exists) } // widl C wrapper
#[inline] // gen:764a6372b4dd
pub unsafe fn IDWriteFontCollection_GetFontFamily(This: *mut IDWriteFontCollection, index: UINT32, family: *mut *mut IDWriteFontFamily) -> HRESULT { ((*(*This).lpVtbl).GetFontFamily.unwrap_unchecked())(This, index, family) } // widl C wrapper
#[inline] // gen:6419d9456122
pub unsafe fn IDWriteFontCollection_QueryInterface(This: *mut IDWriteFontCollection, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:8010d20c8dc5
pub unsafe fn IDWriteFontCollection_Release(This: *mut IDWriteFontCollection) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:f7f6d26d541e
pub unsafe fn IDWriteFontDownloadQueue_AddRef(This: *mut IDWriteFontDownloadQueue) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:f79d697d11f7
pub unsafe fn IDWriteFontFace2_GetRecommendedRenderingMode(This: *mut IDWriteFontFace2, fontEmSize: FLOAT, dpiX: FLOAT, dpiY: FLOAT, transform: *const DWRITE_MATRIX, is_sideways: BOOL, threshold: DWRITE_OUTLINE_THRESHOLD, measuringmode: DWRITE_MEASURING_MODE, params: *mut IDWriteRenderingParams, renderingmode: *mut DWRITE_RENDERING_MODE, gridfitmode: *mut DWRITE_GRID_FIT_MODE) -> HRESULT { ((*(*This).lpVtbl).IDWriteFontFace2_GetRecommendedRenderingMode.unwrap_unchecked())(This, fontEmSize, dpiX, dpiY, transform, is_sideways, threshold, measuringmode, params, renderingmode, gridfitmode) } // widl C wrapper
#[inline] // gen:da337bd9b250
pub unsafe fn IDWriteFontFace3_AddRef(This: *mut IDWriteFontFace3) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:d1ce32e0ac2d
pub unsafe fn IDWriteFontFace3_GetRecommendedRenderingMode(This: *mut IDWriteFontFace3, emsize: FLOAT, dpi_x: FLOAT, dpi_y: FLOAT, transform: *const DWRITE_MATRIX, is_sideways: BOOL, threshold: DWRITE_OUTLINE_THRESHOLD, measuring_mode: DWRITE_MEASURING_MODE, params: *mut IDWriteRenderingParams, rendering_mode: *mut DWRITE_RENDERING_MODE1, gridfit_mode: *mut DWRITE_GRID_FIT_MODE) -> HRESULT { ((*(*This).lpVtbl).IDWriteFontFace3_GetRecommendedRenderingMode.unwrap_unchecked())(This, emsize, dpi_x, dpi_y, transform, is_sideways, threshold, measuring_mode, params, rendering_mode, gridfit_mode) } // widl C wrapper
#[inline] // gen:9708faa54272
pub unsafe fn IDWriteFontFace3_QueryInterface(This: *mut IDWriteFontFace3, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:a7ef1c503b3f
pub unsafe fn IDWriteFontFace3_Release(This: *mut IDWriteFontFace3) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:5f2adcf4db26
pub unsafe fn IDWriteFontFace5_AddRef(This: *mut IDWriteFontFace5) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:a7fc4d628f01
pub unsafe fn IDWriteFontFace5_GetColorPaletteCount(This: *mut IDWriteFontFace5) -> UINT32 { ((*(*This).lpVtbl).GetColorPaletteCount.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:cd7af05ca1dd
pub unsafe fn IDWriteFontFace5_GetDesignGlyphMetrics(This: *mut IDWriteFontFace5, glyph_indices: *const UINT16, glyph_count: UINT32, metrics: *mut DWRITE_GLYPH_METRICS, is_sideways: BOOL) -> HRESULT { ((*(*This).lpVtbl).GetDesignGlyphMetrics.unwrap_unchecked())(This, glyph_indices, glyph_count, metrics, is_sideways) } // widl C wrapper
#[inline] // gen:fcd9333bf631
pub unsafe fn IDWriteFontFace5_GetFiles(This: *mut IDWriteFontFace5, number_of_files: *mut UINT32, fontfiles: *mut *mut IDWriteFontFile) -> HRESULT { ((*(*This).lpVtbl).GetFiles.unwrap_unchecked())(This, number_of_files, fontfiles) } // widl C wrapper
#[inline] // gen:6233b3797625
pub unsafe fn IDWriteFontFace5_GetGdiCompatibleMetrics(This: *mut IDWriteFontFace5, em_size: FLOAT, pixels_per_dip: FLOAT, transform: *const DWRITE_MATRIX, metrics: *mut DWRITE_FONT_METRICS1) -> HRESULT { ((*(*This).lpVtbl).IDWriteFontFace1_GetGdiCompatibleMetrics.unwrap_unchecked())(This, em_size, pixels_per_dip, transform, metrics) } // widl C wrapper
#[inline] // gen:5611e9a2f5b0
pub unsafe fn IDWriteFontFace5_GetIndex(This: *mut IDWriteFontFace5) -> UINT32 { ((*(*This).lpVtbl).GetIndex.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:73c3941afeac
pub unsafe fn IDWriteFontFace5_GetPaletteEntries(This: *mut IDWriteFontFace5, palette_index: UINT32, first_entry_index: UINT32, entry_count: UINT32, entries: *mut DWRITE_COLOR_F) -> HRESULT { ((*(*This).lpVtbl).GetPaletteEntries.unwrap_unchecked())(This, palette_index, first_entry_index, entry_count, entries) } // widl C wrapper
#[inline] // gen:5f41d465b3ab
pub unsafe fn IDWriteFontFace5_GetSimulations(This: *mut IDWriteFontFace5) -> DWRITE_FONT_SIMULATIONS { ((*(*This).lpVtbl).GetSimulations.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:ed8d039fc691
pub unsafe fn IDWriteFontFace5_IsColorFont(This: *mut IDWriteFontFace5) -> BOOL { ((*(*This).lpVtbl).IsColorFont.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:d6fea18145a8
pub unsafe fn IDWriteFontFace5_QueryInterface(This: *mut IDWriteFontFace5, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:ed2f7d1b0fc3
pub unsafe fn IDWriteFontFace5_Release(This: *mut IDWriteFontFace5) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:404ea3578fa6
pub unsafe fn IDWriteFontFace5_ReleaseFontTable(This: *mut IDWriteFontFace5, table_context: *mut ::core::ffi::c_void) { ((*(*This).lpVtbl).ReleaseFontTable.unwrap_unchecked())(This, table_context) } // widl C wrapper
#[inline] // gen:4623b4d52ede
pub unsafe fn IDWriteFontFace5_TryGetFontTable(This: *mut IDWriteFontFace5, table_tag: UINT32, table_data: *mut *const ::core::ffi::c_void, table_size: *mut UINT32, context: *mut *mut ::core::ffi::c_void, exists: *mut BOOL) -> HRESULT { ((*(*This).lpVtbl).TryGetFontTable.unwrap_unchecked())(This, table_tag, table_data, table_size, context, exists) } // widl C wrapper
#[inline] // gen:d326607137f4
pub unsafe fn IDWriteFontFaceReference1_AddRef(This: *mut IDWriteFontFaceReference1) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:513d017a2330
pub unsafe fn IDWriteFontFaceReference1_CreateFontFace(This: *mut IDWriteFontFaceReference1, fontface: *mut *mut IDWriteFontFace5) -> HRESULT { ((*(*This).lpVtbl).IDWriteFontFaceReference1_CreateFontFace.unwrap_unchecked())(This, fontface) } // widl C wrapper
#[inline] // gen:cbacdaa84567
pub unsafe fn IDWriteFontFaceReference1_CreateFontFaceWithSimulations(This: *mut IDWriteFontFaceReference1, simulations: DWRITE_FONT_SIMULATIONS, fontface: *mut *mut IDWriteFontFace3) -> HRESULT { ((*(*This).lpVtbl).CreateFontFaceWithSimulations.unwrap_unchecked())(This, simulations, fontface) } // widl C wrapper
#[inline] // gen:4c1c4c8c7d77
pub unsafe fn IDWriteFontFaceReference1_Release(This: *mut IDWriteFontFaceReference1) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:f7c5fb56d91f
pub unsafe fn IDWriteFontFaceReference_AddRef(This: *mut IDWriteFontFaceReference) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:522b4f5d0164
pub unsafe fn IDWriteFontFaceReference_GetFontFaceIndex(This: *mut IDWriteFontFaceReference) -> UINT32 { ((*(*This).lpVtbl).GetFontFaceIndex.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:2b00557f9fa2
pub unsafe fn IDWriteFontFaceReference_GetFontFile(This: *mut IDWriteFontFaceReference, fontfile: *mut *mut IDWriteFontFile) -> HRESULT { ((*(*This).lpVtbl).GetFontFile.unwrap_unchecked())(This, fontfile) } // widl C wrapper
#[inline] // gen:ee36f190cd15
pub unsafe fn IDWriteFontFaceReference_GetSimulations(This: *mut IDWriteFontFaceReference) -> DWRITE_FONT_SIMULATIONS { ((*(*This).lpVtbl).GetSimulations.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:92f634225e78
pub unsafe fn IDWriteFontFace_AddRef(This: *mut IDWriteFontFace) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:9d6d50cb4fa2
pub unsafe fn IDWriteFontFace_GetFiles(This: *mut IDWriteFontFace, number_of_files: *mut UINT32, fontfiles: *mut *mut IDWriteFontFile) -> HRESULT { ((*(*This).lpVtbl).GetFiles.unwrap_unchecked())(This, number_of_files, fontfiles) } // widl C wrapper
#[inline] // gen:422392ec44ce
pub unsafe fn IDWriteFontFace_GetGdiCompatibleMetrics(This: *mut IDWriteFontFace, emSize: FLOAT, pixels_per_dip: FLOAT, transform: *const DWRITE_MATRIX, metrics: *mut DWRITE_FONT_METRICS) -> HRESULT { ((*(*This).lpVtbl).GetGdiCompatibleMetrics.unwrap_unchecked())(This, emSize, pixels_per_dip, transform, metrics) } // widl C wrapper
#[inline] // gen:e2371472412b
pub unsafe fn IDWriteFontFace_GetGlyphIndices(This: *mut IDWriteFontFace, codepoints: *const UINT32, count: UINT32, glyph_indices: *mut UINT16) -> HRESULT { ((*(*This).lpVtbl).GetGlyphIndices.unwrap_unchecked())(This, codepoints, count, glyph_indices) } // widl C wrapper
#[inline] // gen:7896e8581d2c
pub unsafe fn IDWriteFontFace_GetGlyphRunOutline(This: *mut IDWriteFontFace, emSize: FLOAT, glyph_indices: *const UINT16, glyph_advances: *const FLOAT, glyph_offsets: *const DWRITE_GLYPH_OFFSET, glyph_count: UINT32, is_sideways: BOOL, is_rtl: BOOL, geometrysink: *mut IDWriteGeometrySink) -> HRESULT { ((*(*This).lpVtbl).GetGlyphRunOutline.unwrap_unchecked())(This, emSize, glyph_indices, glyph_advances, glyph_offsets, glyph_count, is_sideways, is_rtl, geometrysink) } // widl C wrapper
#[inline] // gen:1c7c0d947154
pub unsafe fn IDWriteFontFace_GetIndex(This: *mut IDWriteFontFace) -> UINT32 { ((*(*This).lpVtbl).GetIndex.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:9368ce72a1dd
pub unsafe fn IDWriteFontFace_GetMetrics(This: *mut IDWriteFontFace, metrics: *mut DWRITE_FONT_METRICS) { ((*(*This).lpVtbl).GetMetrics.unwrap_unchecked())(This, metrics) } // widl C wrapper
#[inline] // gen:d6806302bbd8
pub unsafe fn IDWriteFontFace_GetSimulations(This: *mut IDWriteFontFace) -> DWRITE_FONT_SIMULATIONS { ((*(*This).lpVtbl).GetSimulations.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:7adf94431729
pub unsafe fn IDWriteFontFace_QueryInterface(This: *mut IDWriteFontFace, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:62219e77607b
pub unsafe fn IDWriteFontFace_Release(This: *mut IDWriteFontFace) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:0de89b5691a7
pub unsafe fn IDWriteFontFallback1_AddRef(This: *mut IDWriteFontFallback1) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:26ea9ea8466b
pub unsafe fn IDWriteFontFallback1_Release(This: *mut IDWriteFontFallback1) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:20540e7e1227
pub unsafe fn IDWriteFontFallbackBuilder_AddMapping(This: *mut IDWriteFontFallbackBuilder, ranges: *const DWRITE_UNICODE_RANGE, rangesCount: UINT32, targetFamilyNames: *mut *const WCHAR, targetFamilyNamesCount: UINT32, collection: *mut IDWriteFontCollection, localeName: *const WCHAR, baseFamilyName: *const WCHAR, scale: FLOAT) -> HRESULT { ((*(*This).lpVtbl).AddMapping.unwrap_unchecked())(This, ranges, rangesCount, targetFamilyNames, targetFamilyNamesCount, collection, localeName, baseFamilyName, scale) } // widl C wrapper
#[inline] // gen:57303cdd2a30
pub unsafe fn IDWriteFontFallbackBuilder_AddRef(This: *mut IDWriteFontFallbackBuilder) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:57c3529cd5da
pub unsafe fn IDWriteFontFallbackBuilder_Release(This: *mut IDWriteFontFallbackBuilder) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:0d412c353d59
pub unsafe fn IDWriteFontFallback_AddRef(This: *mut IDWriteFontFallback) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:807e4a755a22
pub unsafe fn IDWriteFontFallback_MapCharacters(This: *mut IDWriteFontFallback, source: *mut IDWriteTextAnalysisSource, position: UINT32, length: UINT32, basecollection: *mut IDWriteFontCollection, baseFamilyName: *const WCHAR, baseWeight: DWRITE_FONT_WEIGHT, baseStyle: DWRITE_FONT_STYLE, baseStretch: DWRITE_FONT_STRETCH, mappedLength: *mut UINT32, mappedFont: *mut *mut IDWriteFont, scale: *mut FLOAT) -> HRESULT { ((*(*This).lpVtbl).MapCharacters.unwrap_unchecked())(This, source, position, length, basecollection, baseFamilyName, baseWeight, baseStyle, baseStretch, mappedLength, mappedFont, scale) } // widl C wrapper
#[inline] // gen:1555cc12f0d9
pub unsafe fn IDWriteFontFallback_Release(This: *mut IDWriteFontFallback) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:862b22eaf494
pub unsafe fn IDWriteFontFamily2_AddRef(This: *mut IDWriteFontFamily2) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:f25a86689c42
pub unsafe fn IDWriteFontFamily2_GetFontCollection(This: *mut IDWriteFontFamily2, collection: *mut *mut IDWriteFontCollection) -> HRESULT { ((*(*This).lpVtbl).GetFontCollection.unwrap_unchecked())(This, collection) } // widl C wrapper
#[inline] // gen:2884e4e8c8c1
pub unsafe fn IDWriteFontFamily2_Release(This: *mut IDWriteFontFamily2) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:0eb77ee186f0
pub unsafe fn IDWriteFontFamily_AddRef(This: *mut IDWriteFontFamily) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:e3a2ceda1fa6
pub unsafe fn IDWriteFontFamily_GetFirstMatchingFont(This: *mut IDWriteFontFamily, weight: DWRITE_FONT_WEIGHT, stretch: DWRITE_FONT_STRETCH, style: DWRITE_FONT_STYLE, font: *mut *mut IDWriteFont) -> HRESULT { ((*(*This).lpVtbl).GetFirstMatchingFont.unwrap_unchecked())(This, weight, stretch, style, font) } // widl C wrapper
#[inline] // gen:fbc096e155d3
pub unsafe fn IDWriteFontFamily_Release(This: *mut IDWriteFontFamily) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:14b76c7ce282
pub unsafe fn IDWriteFontFileEnumerator_GetCurrentFontFile(This: *mut IDWriteFontFileEnumerator, font_file: *mut *mut IDWriteFontFile) -> HRESULT { ((*(*This).lpVtbl).GetCurrentFontFile.unwrap_unchecked())(This, font_file) } // widl C wrapper
#[inline] // gen:e627c10562f3
pub unsafe fn IDWriteFontFileEnumerator_MoveNext(This: *mut IDWriteFontFileEnumerator, has_current_file: *mut BOOL) -> HRESULT { ((*(*This).lpVtbl).MoveNext.unwrap_unchecked())(This, has_current_file) } // widl C wrapper
#[inline] // gen:7acdac0d1607
pub unsafe fn IDWriteFontFileEnumerator_Release(This: *mut IDWriteFontFileEnumerator) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:103388c545fc
pub unsafe fn IDWriteFontFileLoader_AddRef(This: *mut IDWriteFontFileLoader) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:73bee0a0d881
pub unsafe fn IDWriteFontFileLoader_CreateStreamFromKey(This: *mut IDWriteFontFileLoader, key: *const ::core::ffi::c_void, key_size: UINT32, stream: *mut *mut IDWriteFontFileStream) -> HRESULT { ((*(*This).lpVtbl).CreateStreamFromKey.unwrap_unchecked())(This, key, key_size, stream) } // widl C wrapper
#[inline] // gen:eb50c1f78eb2
pub unsafe fn IDWriteFontFileLoader_Release(This: *mut IDWriteFontFileLoader) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:9b6cf1ff9e9c
pub unsafe fn IDWriteFontFileStream_AddRef(This: *mut IDWriteFontFileStream) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:87d6586bd31f
pub unsafe fn IDWriteFontFileStream_GetFileSize(This: *mut IDWriteFontFileStream, size: *mut UINT64) -> HRESULT { ((*(*This).lpVtbl).GetFileSize.unwrap_unchecked())(This, size) } // widl C wrapper
#[inline] // gen:a18cb0a852c1
pub unsafe fn IDWriteFontFileStream_QueryInterface(This: *mut IDWriteFontFileStream, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:8fd353766804
pub unsafe fn IDWriteFontFileStream_ReadFileFragment(This: *mut IDWriteFontFileStream, fragment_start: *mut *const ::core::ffi::c_void, offset: UINT64, fragment_size: UINT64, fragment_context: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).ReadFileFragment.unwrap_unchecked())(This, fragment_start, offset, fragment_size, fragment_context) } // widl C wrapper
#[inline] // gen:c5c6459da989
pub unsafe fn IDWriteFontFileStream_Release(This: *mut IDWriteFontFileStream) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:bad06eb1448e
pub unsafe fn IDWriteFontFileStream_ReleaseFileFragment(This: *mut IDWriteFontFileStream, fragment_context: *mut ::core::ffi::c_void) { ((*(*This).lpVtbl).ReleaseFileFragment.unwrap_unchecked())(This, fragment_context) } // widl C wrapper
#[inline] // gen:e9bbb4a7c8ae
pub unsafe fn IDWriteFontFile_AddRef(This: *mut IDWriteFontFile) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:32f8ef10d2a0
pub unsafe fn IDWriteFontFile_Analyze(This: *mut IDWriteFontFile, is_supported_fonttype: *mut BOOL, file_type: *mut DWRITE_FONT_FILE_TYPE, face_type: *mut DWRITE_FONT_FACE_TYPE, faces_num: *mut UINT32) -> HRESULT { ((*(*This).lpVtbl).Analyze.unwrap_unchecked())(This, is_supported_fonttype, file_type, face_type, faces_num) } // widl C wrapper
#[inline] // gen:d02abd95e9e1
pub unsafe fn IDWriteFontFile_GetLoader(This: *mut IDWriteFontFile, loader: *mut *mut IDWriteFontFileLoader) -> HRESULT { ((*(*This).lpVtbl).GetLoader.unwrap_unchecked())(This, loader) } // widl C wrapper
#[inline] // gen:244dee72ec6c
pub unsafe fn IDWriteFontFile_GetReferenceKey(This: *mut IDWriteFontFile, key: *mut *const ::core::ffi::c_void, key_size: *mut UINT32) -> HRESULT { ((*(*This).lpVtbl).GetReferenceKey.unwrap_unchecked())(This, key, key_size) } // widl C wrapper
#[inline] // gen:973abde9ca35
pub unsafe fn IDWriteFontFile_Release(This: *mut IDWriteFontFile) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:08d693c08b95
pub unsafe fn IDWriteFontList2_AddRef(This: *mut IDWriteFontList2) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:8ba3cc352cc4
pub unsafe fn IDWriteFontResource_AddRef(This: *mut IDWriteFontResource) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:37f4a146622f
pub unsafe fn IDWriteFontSet3_AddRef(This: *mut IDWriteFontSet3) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:3c3ddc1ec387
pub unsafe fn IDWriteFontSetBuilder1_AddFontFile(This: *mut IDWriteFontSetBuilder1, file: *mut IDWriteFontFile) -> HRESULT { ((*(*This).lpVtbl).AddFontFile.unwrap_unchecked())(This, file) } // widl C wrapper
#[inline] // gen:a90d27a02138
pub unsafe fn IDWriteFontSetBuilder1_CreateFontSet(This: *mut IDWriteFontSetBuilder1, fontset: *mut *mut IDWriteFontSet) -> HRESULT { ((*(*This).lpVtbl).CreateFontSet.unwrap_unchecked())(This, fontset) } // widl C wrapper
#[inline] // gen:bfa9487943bd
pub unsafe fn IDWriteFontSetBuilder1_Release(This: *mut IDWriteFontSetBuilder1) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:3322fb5409d2
pub unsafe fn IDWriteFontSetBuilder2_AddFontFile(This: *mut IDWriteFontSetBuilder2, filepath: *const WCHAR) -> HRESULT { ((*(*This).lpVtbl).IDWriteFontSetBuilder2_AddFontFile.unwrap_unchecked())(This, filepath) } // widl C wrapper
#[inline] // gen:ad6727cfdf38
pub unsafe fn IDWriteFontSetBuilder2_AddRef(This: *mut IDWriteFontSetBuilder2) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:d31bbf2b74c7
pub unsafe fn IDWriteFontSetBuilder2_Release(This: *mut IDWriteFontSetBuilder2) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:fae7713f4958
pub unsafe fn IDWriteFontSet_GetMatchingFonts(This: *mut IDWriteFontSet, props: *const DWRITE_FONT_PROPERTY, count: UINT32, fontset: *mut *mut IDWriteFontSet) -> HRESULT { ((*(*This).lpVtbl).GetMatchingFonts.unwrap_unchecked())(This, props, count, fontset) } // widl C wrapper
#[inline] // gen:655ffd5724a6
pub unsafe fn IDWriteFontSet_QueryInterface(This: *mut IDWriteFontSet, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:37aa38781306
pub unsafe fn IDWriteFontSet_Release(This: *mut IDWriteFontSet) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:c4307a779d8c
pub unsafe fn IDWriteFont_CreateFontFace(This: *mut IDWriteFont, face: *mut *mut IDWriteFontFace) -> HRESULT { ((*(*This).lpVtbl).CreateFontFace.unwrap_unchecked())(This, face) } // widl C wrapper
#[inline] // gen:c967ed2b5942
pub unsafe fn IDWriteFont_QueryInterface(This: *mut IDWriteFont, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:8ae105acc89f
pub unsafe fn IDWriteFont_Release(This: *mut IDWriteFont) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:0c1c71701622
pub unsafe fn IDWriteGdiInterop1_AddRef(This: *mut IDWriteGdiInterop1) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:072483b00980
pub unsafe fn IDWriteGdiInterop1_CreateFontFromLOGFONT(This: *mut IDWriteGdiInterop1, logfont: *const LOGFONTW, collection: *mut IDWriteFontCollection, font: *mut *mut IDWriteFont) -> HRESULT { ((*(*This).lpVtbl).IDWriteGdiInterop1_CreateFontFromLOGFONT.unwrap_unchecked())(This, logfont, collection, font) } // widl C wrapper
#[inline] // gen:b307fa837399
pub unsafe fn IDWriteGlyphRunAnalysis_AddRef(This: *mut IDWriteGlyphRunAnalysis) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:97ce2e54e2b4
pub unsafe fn IDWriteGlyphRunAnalysis_CreateAlphaTexture(This: *mut IDWriteGlyphRunAnalysis, type_: DWRITE_TEXTURE_TYPE, bounds: *const RECT, alphaValues: *mut BYTE, bufferSize: UINT32) -> HRESULT { ((*(*This).lpVtbl).CreateAlphaTexture.unwrap_unchecked())(This, type_, bounds, alphaValues, bufferSize) } // widl C wrapper
#[inline] // gen:6726398d080e
pub unsafe fn IDWriteGlyphRunAnalysis_GetAlphaTextureBounds(This: *mut IDWriteGlyphRunAnalysis, type_: DWRITE_TEXTURE_TYPE, bounds: *mut RECT) -> HRESULT { ((*(*This).lpVtbl).GetAlphaTextureBounds.unwrap_unchecked())(This, type_, bounds) } // widl C wrapper
#[inline] // gen:791cfe1b75af
pub unsafe fn IDWriteGlyphRunAnalysis_Release(This: *mut IDWriteGlyphRunAnalysis) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:22df41775757
pub unsafe fn IDWriteInMemoryFontFileLoader_AddRef(This: *mut IDWriteInMemoryFontFileLoader) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:9ec0c1980740
pub unsafe fn IDWriteInlineObject_AddRef(This: *mut IDWriteInlineObject) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:aba6b2c3272d
pub unsafe fn IDWriteInlineObject_GetBreakConditions(This: *mut IDWriteInlineObject, condition_before: *mut DWRITE_BREAK_CONDITION, condition_after: *mut DWRITE_BREAK_CONDITION) -> HRESULT { ((*(*This).lpVtbl).GetBreakConditions.unwrap_unchecked())(This, condition_before, condition_after) } // widl C wrapper
#[inline] // gen:8629dee54bde
pub unsafe fn IDWriteInlineObject_GetMetrics(This: *mut IDWriteInlineObject, metrics: *mut DWRITE_INLINE_OBJECT_METRICS) -> HRESULT { ((*(*This).lpVtbl).GetMetrics.unwrap_unchecked())(This, metrics) } // widl C wrapper
#[inline] // gen:5e1b90d75069
pub unsafe fn IDWriteInlineObject_GetOverhangMetrics(This: *mut IDWriteInlineObject, overhangs: *mut DWRITE_OVERHANG_METRICS) -> HRESULT { ((*(*This).lpVtbl).GetOverhangMetrics.unwrap_unchecked())(This, overhangs) } // widl C wrapper
#[inline] // gen:2f09d1d47d28
pub unsafe fn IDWriteInlineObject_Release(This: *mut IDWriteInlineObject) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:7f05a74cb882
pub unsafe fn IDWriteLocalFontFileLoader_AddRef(This: *mut IDWriteLocalFontFileLoader) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:c9808eb02c37
pub unsafe fn IDWriteLocalizedStrings_AddRef(This: *mut IDWriteLocalizedStrings) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:f18906928a1a
pub unsafe fn IDWriteLocalizedStrings_FindLocaleName(This: *mut IDWriteLocalizedStrings, locale_name: *const WCHAR, index: *mut UINT32, exists: *mut BOOL) -> HRESULT { ((*(*This).lpVtbl).FindLocaleName.unwrap_unchecked())(This, locale_name, index, exists) } // widl C wrapper
#[inline] // gen:70f24939de7a
pub unsafe fn IDWriteLocalizedStrings_GetCount(This: *mut IDWriteLocalizedStrings) -> UINT32 { ((*(*This).lpVtbl).GetCount.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:322500326bb8
pub unsafe fn IDWriteLocalizedStrings_GetString(This: *mut IDWriteLocalizedStrings, index: UINT32, buffer: *mut WCHAR, size: UINT32) -> HRESULT { ((*(*This).lpVtbl).GetString.unwrap_unchecked())(This, index, buffer, size) } // widl C wrapper
#[inline] // gen:1545a1d8aee2
pub unsafe fn IDWriteLocalizedStrings_GetStringLength(This: *mut IDWriteLocalizedStrings, index: UINT32, length: *mut UINT32) -> HRESULT { ((*(*This).lpVtbl).GetStringLength.unwrap_unchecked())(This, index, length) } // widl C wrapper
#[inline] // gen:90fd048066d9
pub unsafe fn IDWriteLocalizedStrings_Release(This: *mut IDWriteLocalizedStrings) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:a4380a56119f
pub unsafe fn IDWriteNumberSubstitution_AddRef(This: *mut IDWriteNumberSubstitution) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:bf45dfb9a13b
pub unsafe fn IDWriteRenderingParams2_GetGridFitMode(This: *mut IDWriteRenderingParams2) -> DWRITE_GRID_FIT_MODE { ((*(*This).lpVtbl).GetGridFitMode.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:b1726009cbdb
pub unsafe fn IDWriteRenderingParams2_GetRenderingMode(This: *mut IDWriteRenderingParams2) -> DWRITE_RENDERING_MODE { ((*(*This).lpVtbl).GetRenderingMode.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:a5e4af333678
pub unsafe fn IDWriteRenderingParams2_Release(This: *mut IDWriteRenderingParams2) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:650844b228a5
pub unsafe fn IDWriteRenderingParams3_AddRef(This: *mut IDWriteRenderingParams3) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:e6d35666056d
pub unsafe fn IDWriteRenderingParams3_GetGridFitMode(This: *mut IDWriteRenderingParams3) -> DWRITE_GRID_FIT_MODE { ((*(*This).lpVtbl).GetGridFitMode.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:4efe491a903a
pub unsafe fn IDWriteRenderingParams3_GetRenderingMode1(This: *mut IDWriteRenderingParams3) -> DWRITE_RENDERING_MODE1 { ((*(*This).lpVtbl).GetRenderingMode1.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:32a4a3970e01
pub unsafe fn IDWriteRenderingParams3_Release(This: *mut IDWriteRenderingParams3) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:e5ff84820ba4
pub unsafe fn IDWriteRenderingParams_GetClearTypeLevel(This: *mut IDWriteRenderingParams) -> FLOAT { ((*(*This).lpVtbl).GetClearTypeLevel.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:c9eca2fbfda0
pub unsafe fn IDWriteRenderingParams_GetEnhancedContrast(This: *mut IDWriteRenderingParams) -> FLOAT { ((*(*This).lpVtbl).GetEnhancedContrast.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:97d2c2150e2d
pub unsafe fn IDWriteRenderingParams_GetGamma(This: *mut IDWriteRenderingParams) -> FLOAT { ((*(*This).lpVtbl).GetGamma.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:00401f7ba63e
pub unsafe fn IDWriteRenderingParams_GetRenderingMode(This: *mut IDWriteRenderingParams) -> DWRITE_RENDERING_MODE { ((*(*This).lpVtbl).GetRenderingMode.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:7b9ceb483169
pub unsafe fn IDWriteRenderingParams_QueryInterface(This: *mut IDWriteRenderingParams, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:123844930857
pub unsafe fn IDWriteTextAnalysisSink1_AddRef(This: *mut IDWriteTextAnalysisSink1) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:648289726991
pub unsafe fn IDWriteTextAnalysisSink_SetBidiLevel(This: *mut IDWriteTextAnalysisSink, position: UINT32, length: UINT32, explicitLevel: UINT8, resolvedLevel: UINT8) -> HRESULT { ((*(*This).lpVtbl).SetBidiLevel.unwrap_unchecked())(This, position, length, explicitLevel, resolvedLevel) } // widl C wrapper
#[inline] // gen:c27ae76a2987
pub unsafe fn IDWriteTextAnalysisSink_SetLineBreakpoints(This: *mut IDWriteTextAnalysisSink, position: UINT32, length: UINT32, breakpoints: *const DWRITE_LINE_BREAKPOINT) -> HRESULT { ((*(*This).lpVtbl).SetLineBreakpoints.unwrap_unchecked())(This, position, length, breakpoints) } // widl C wrapper
#[inline] // gen:aa3fa9ceb0ba
pub unsafe fn IDWriteTextAnalysisSink_SetScriptAnalysis(This: *mut IDWriteTextAnalysisSink, position: UINT32, length: UINT32, scriptanalysis: *const DWRITE_SCRIPT_ANALYSIS) -> HRESULT { ((*(*This).lpVtbl).SetScriptAnalysis.unwrap_unchecked())(This, position, length, scriptanalysis) } // widl C wrapper
#[inline] // gen:b57101c1fbea
pub unsafe fn IDWriteTextAnalysisSource1_AddRef(This: *mut IDWriteTextAnalysisSource1) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:d5f2f7d51605
pub unsafe fn IDWriteTextAnalysisSource_GetLocaleName(This: *mut IDWriteTextAnalysisSource, position: UINT32, text_len: *mut UINT32, locale: *mut *const WCHAR) -> HRESULT { ((*(*This).lpVtbl).GetLocaleName.unwrap_unchecked())(This, position, text_len, locale) } // widl C wrapper
#[inline] // gen:6645942db4cc
pub unsafe fn IDWriteTextAnalysisSource_GetParagraphReadingDirection(This: *mut IDWriteTextAnalysisSource) -> DWRITE_READING_DIRECTION { ((*(*This).lpVtbl).GetParagraphReadingDirection.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:3d744d134975
pub unsafe fn IDWriteTextAnalysisSource_GetTextAtPosition(This: *mut IDWriteTextAnalysisSource, position: UINT32, text: *mut *const WCHAR, text_len: *mut UINT32) -> HRESULT { ((*(*This).lpVtbl).GetTextAtPosition.unwrap_unchecked())(This, position, text, text_len) } // widl C wrapper
#[inline] // gen:896f953c44ff
pub unsafe fn IDWriteTextAnalyzer2_AnalyzeBidi(This: *mut IDWriteTextAnalyzer2, source: *mut IDWriteTextAnalysisSource, position: UINT32, length: UINT32, sink: *mut IDWriteTextAnalysisSink) -> HRESULT { ((*(*This).lpVtbl).AnalyzeBidi.unwrap_unchecked())(This, source, position, length, sink) } // widl C wrapper
#[inline] // gen:c5924ab2936b
pub unsafe fn IDWriteTextAnalyzer2_AnalyzeLineBreakpoints(This: *mut IDWriteTextAnalyzer2, source: *mut IDWriteTextAnalysisSource, position: UINT32, length: UINT32, sink: *mut IDWriteTextAnalysisSink) -> HRESULT { ((*(*This).lpVtbl).AnalyzeLineBreakpoints.unwrap_unchecked())(This, source, position, length, sink) } // widl C wrapper
#[inline] // gen:c068a50eee9d
pub unsafe fn IDWriteTextAnalyzer2_AnalyzeScript(This: *mut IDWriteTextAnalyzer2, source: *mut IDWriteTextAnalysisSource, position: UINT32, length: UINT32, sink: *mut IDWriteTextAnalysisSink) -> HRESULT { ((*(*This).lpVtbl).AnalyzeScript.unwrap_unchecked())(This, source, position, length, sink) } // widl C wrapper
#[inline] // gen:2701e5288380
pub unsafe fn IDWriteTextAnalyzer2_ApplyCharacterSpacing(This: *mut IDWriteTextAnalyzer2, leading_spacing: FLOAT, trailing_spacing: FLOAT, min_advance_width: FLOAT, len: UINT32, glyph_count: UINT32, clustermap: *const UINT16, advances: *const FLOAT, offsets: *const DWRITE_GLYPH_OFFSET, props: *const DWRITE_SHAPING_GLYPH_PROPERTIES, modified_advances: *mut FLOAT, modified_offsets: *mut DWRITE_GLYPH_OFFSET) -> HRESULT { ((*(*This).lpVtbl).ApplyCharacterSpacing.unwrap_unchecked())(This, leading_spacing, trailing_spacing, min_advance_width, len, glyph_count, clustermap, advances, offsets, props, modified_advances, modified_offsets) } // widl C wrapper
#[inline] // gen:8b0c3c67df42
pub unsafe fn IDWriteTextAnalyzer2_GetGdiCompatibleGlyphPlacements(This: *mut IDWriteTextAnalyzer2, text: *const WCHAR, clustermap: *const UINT16, props: *mut DWRITE_SHAPING_TEXT_PROPERTIES, text_len: UINT32, glyph_indices: *const UINT16, glyph_props: *const DWRITE_SHAPING_GLYPH_PROPERTIES, glyph_count: UINT32, font_face: *mut IDWriteFontFace, fontEmSize: FLOAT, pixels_per_dip: FLOAT, transform: *const DWRITE_MATRIX, use_gdi_natural: BOOL, is_sideways: BOOL, is_rtl: BOOL, analysis: *const DWRITE_SCRIPT_ANALYSIS, locale: *const WCHAR, features: *mut *const DWRITE_TYPOGRAPHIC_FEATURES, feature_range_lengths: *const UINT32, feature_ranges: UINT32, glyph_advances: *mut FLOAT, glyph_offsets: *mut DWRITE_GLYPH_OFFSET) -> HRESULT { ((*(*This).lpVtbl).GetGdiCompatibleGlyphPlacements.unwrap_unchecked())(This, text, clustermap, props, text_len, glyph_indices, glyph_props, glyph_count, font_face, fontEmSize, pixels_per_dip, transform, use_gdi_natural, is_sideways, is_rtl, analysis, locale, features, feature_range_lengths, feature_ranges, glyph_advances, glyph_offsets) } // widl C wrapper
#[inline] // gen:303235b7fddf
pub unsafe fn IDWriteTextAnalyzer2_GetGlyphOrientationTransform(This: *mut IDWriteTextAnalyzer2, angle: DWRITE_GLYPH_ORIENTATION_ANGLE, is_sideways: BOOL, originX: FLOAT, originY: FLOAT, transform: *mut DWRITE_MATRIX) -> HRESULT { ((*(*This).lpVtbl).IDWriteTextAnalyzer2_GetGlyphOrientationTransform.unwrap_unchecked())(This, angle, is_sideways, originX, originY, transform) } // widl C wrapper
#[inline] // gen:bef63fd6e3c4
pub unsafe fn IDWriteTextAnalyzer2_GetGlyphPlacements(This: *mut IDWriteTextAnalyzer2, text: *const WCHAR, clustermap: *const UINT16, props: *mut DWRITE_SHAPING_TEXT_PROPERTIES, text_len: UINT32, glyph_indices: *const UINT16, glyph_props: *const DWRITE_SHAPING_GLYPH_PROPERTIES, glyph_count: UINT32, font_face: *mut IDWriteFontFace, fontEmSize: FLOAT, is_sideways: BOOL, is_rtl: BOOL, analysis: *const DWRITE_SCRIPT_ANALYSIS, locale: *const WCHAR, features: *mut *const DWRITE_TYPOGRAPHIC_FEATURES, feature_range_len: *const UINT32, feature_ranges: UINT32, glyph_advances: *mut FLOAT, glyph_offsets: *mut DWRITE_GLYPH_OFFSET) -> HRESULT { ((*(*This).lpVtbl).GetGlyphPlacements.unwrap_unchecked())(This, text, clustermap, props, text_len, glyph_indices, glyph_props, glyph_count, font_face, fontEmSize, is_sideways, is_rtl, analysis, locale, features, feature_range_len, feature_ranges, glyph_advances, glyph_offsets) } // widl C wrapper
#[inline] // gen:5c29367b7282
pub unsafe fn IDWriteTextAnalyzer2_GetGlyphs(This: *mut IDWriteTextAnalyzer2, text: *const WCHAR, length: UINT32, font_face: *mut IDWriteFontFace, is_sideways: BOOL, is_rtl: BOOL, analysis: *const DWRITE_SCRIPT_ANALYSIS, locale: *const WCHAR, substitution: *mut IDWriteNumberSubstitution, features: *mut *const DWRITE_TYPOGRAPHIC_FEATURES, feature_range_len: *const UINT32, feature_ranges: UINT32, max_glyph_count: UINT32, clustermap: *mut UINT16, text_props: *mut DWRITE_SHAPING_TEXT_PROPERTIES, glyph_indices: *mut UINT16, glyph_props: *mut DWRITE_SHAPING_GLYPH_PROPERTIES, actual_glyph_count: *mut UINT32) -> HRESULT { ((*(*This).lpVtbl).GetGlyphs.unwrap_unchecked())(This, text, length, font_face, is_sideways, is_rtl, analysis, locale, substitution, features, feature_range_len, feature_ranges, max_glyph_count, clustermap, text_props, glyph_indices, glyph_props, actual_glyph_count) } // widl C wrapper
#[inline] // gen:793ed4294ddf
pub unsafe fn IDWriteTextFormat1_GetFontFallback(This: *mut IDWriteTextFormat1, fallback: *mut *mut IDWriteFontFallback) -> HRESULT { ((*(*This).lpVtbl).GetFontFallback.unwrap_unchecked())(This, fallback) } // widl C wrapper
#[inline] // gen:801db25083a7
pub unsafe fn IDWriteTextFormat1_GetOpticalAlignment(This: *mut IDWriteTextFormat1) -> DWRITE_OPTICAL_ALIGNMENT { ((*(*This).lpVtbl).GetOpticalAlignment.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:02ef0f19761b
pub unsafe fn IDWriteTextFormat1_GetVerticalGlyphOrientation(This: *mut IDWriteTextFormat1) -> DWRITE_VERTICAL_GLYPH_ORIENTATION { ((*(*This).lpVtbl).GetVerticalGlyphOrientation.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:4585cef1428f
pub unsafe fn IDWriteTextFormat1_QueryInterface(This: *mut IDWriteTextFormat1, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:7b6511bf615c
pub unsafe fn IDWriteTextFormat1_Release(This: *mut IDWriteTextFormat1) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:93b4e48e1cf2
pub unsafe fn IDWriteTextFormat1_SetLineSpacing(This: *mut IDWriteTextFormat1, spacing: DWRITE_LINE_SPACING_METHOD, line_spacing: FLOAT, baseline: FLOAT) -> HRESULT { ((*(*This).lpVtbl).SetLineSpacing.unwrap_unchecked())(This, spacing, line_spacing, baseline) } // widl C wrapper
#[inline] // gen:3a796374d2f3
pub unsafe fn IDWriteTextFormat2_GetLineSpacing(This: *mut IDWriteTextFormat2, spacing: *mut DWRITE_LINE_SPACING) -> HRESULT { ((*(*This).lpVtbl).IDWriteTextFormat2_GetLineSpacing.unwrap_unchecked())(This, spacing) } // widl C wrapper
#[inline] // gen:2124059a9afd
pub unsafe fn IDWriteTextFormat2_Release(This: *mut IDWriteTextFormat2) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:384729f99d5a
pub unsafe fn IDWriteTextFormat3_AddRef(This: *mut IDWriteTextFormat3) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:f9c89c0f72b6
pub unsafe fn IDWriteTextFormat3_GetAutomaticFontAxes(This: *mut IDWriteTextFormat3) -> DWRITE_AUTOMATIC_FONT_AXES { ((*(*This).lpVtbl).GetAutomaticFontAxes.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:ea1486ac814c
pub unsafe fn IDWriteTextFormat3_GetFlowDirection(This: *mut IDWriteTextFormat3) -> DWRITE_FLOW_DIRECTION { ((*(*This).lpVtbl).GetFlowDirection.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:6019aa97e467
pub unsafe fn IDWriteTextFormat3_GetFontCollection(This: *mut IDWriteTextFormat3, collection: *mut *mut IDWriteFontCollection) -> HRESULT { ((*(*This).lpVtbl).GetFontCollection.unwrap_unchecked())(This, collection) } // widl C wrapper
#[inline] // gen:7282b0885712
pub unsafe fn IDWriteTextFormat3_GetFontFamilyName(This: *mut IDWriteTextFormat3, name: *mut WCHAR, size: UINT32) -> HRESULT { ((*(*This).lpVtbl).GetFontFamilyName.unwrap_unchecked())(This, name, size) } // widl C wrapper
#[inline] // gen:ad73ecb5885d
pub unsafe fn IDWriteTextFormat3_GetFontFamilyNameLength(This: *mut IDWriteTextFormat3) -> UINT32 { ((*(*This).lpVtbl).GetFontFamilyNameLength.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:dfaa30f89539
pub unsafe fn IDWriteTextFormat3_GetFontSize(This: *mut IDWriteTextFormat3) -> FLOAT { ((*(*This).lpVtbl).GetFontSize.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:e8eb6d44b96e
pub unsafe fn IDWriteTextFormat3_GetFontStretch(This: *mut IDWriteTextFormat3) -> DWRITE_FONT_STRETCH { ((*(*This).lpVtbl).GetFontStretch.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:84f127201a75
pub unsafe fn IDWriteTextFormat3_GetFontStyle(This: *mut IDWriteTextFormat3) -> DWRITE_FONT_STYLE { ((*(*This).lpVtbl).GetFontStyle.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:7f6b5d22240e
pub unsafe fn IDWriteTextFormat3_GetFontWeight(This: *mut IDWriteTextFormat3) -> DWRITE_FONT_WEIGHT { ((*(*This).lpVtbl).GetFontWeight.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:f5cef6964860
pub unsafe fn IDWriteTextFormat3_GetIncrementalTabStop(This: *mut IDWriteTextFormat3) -> FLOAT { ((*(*This).lpVtbl).GetIncrementalTabStop.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:033821e934d6
pub unsafe fn IDWriteTextFormat3_GetLastLineWrapping(This: *mut IDWriteTextFormat3) -> BOOL { ((*(*This).lpVtbl).GetLastLineWrapping.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:3f437b866788
pub unsafe fn IDWriteTextFormat3_GetLocaleName(This: *mut IDWriteTextFormat3, name: *mut WCHAR, size: UINT32) -> HRESULT { ((*(*This).lpVtbl).GetLocaleName.unwrap_unchecked())(This, name, size) } // widl C wrapper
#[inline] // gen:247886b108ea
pub unsafe fn IDWriteTextFormat3_GetLocaleNameLength(This: *mut IDWriteTextFormat3) -> UINT32 { ((*(*This).lpVtbl).GetLocaleNameLength.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:ca1083676e45
pub unsafe fn IDWriteTextFormat3_GetOpticalAlignment(This: *mut IDWriteTextFormat3) -> DWRITE_OPTICAL_ALIGNMENT { ((*(*This).lpVtbl).GetOpticalAlignment.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:61a083e18926
pub unsafe fn IDWriteTextFormat3_GetParagraphAlignment(This: *mut IDWriteTextFormat3) -> DWRITE_PARAGRAPH_ALIGNMENT { ((*(*This).lpVtbl).GetParagraphAlignment.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:4b0f260a3737
pub unsafe fn IDWriteTextFormat3_GetReadingDirection(This: *mut IDWriteTextFormat3) -> DWRITE_READING_DIRECTION { ((*(*This).lpVtbl).GetReadingDirection.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:0ef67e576ace
pub unsafe fn IDWriteTextFormat3_GetTextAlignment(This: *mut IDWriteTextFormat3) -> DWRITE_TEXT_ALIGNMENT { ((*(*This).lpVtbl).GetTextAlignment.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:b0f3b88fcdd5
pub unsafe fn IDWriteTextFormat3_GetTrimming(This: *mut IDWriteTextFormat3, options: *mut DWRITE_TRIMMING, trimming_sign: *mut *mut IDWriteInlineObject) -> HRESULT { ((*(*This).lpVtbl).GetTrimming.unwrap_unchecked())(This, options, trimming_sign) } // widl C wrapper
#[inline] // gen:997443a8b2a1
pub unsafe fn IDWriteTextFormat3_GetWordWrapping(This: *mut IDWriteTextFormat3) -> DWRITE_WORD_WRAPPING { ((*(*This).lpVtbl).GetWordWrapping.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:62e4bb254406
pub unsafe fn IDWriteTextFormat3_QueryInterface(This: *mut IDWriteTextFormat3, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:286ffa6adec5
pub unsafe fn IDWriteTextFormat3_Release(This: *mut IDWriteTextFormat3) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:a3df7eb405e6
pub unsafe fn IDWriteTextFormat3_SetFlowDirection(This: *mut IDWriteTextFormat3, direction: DWRITE_FLOW_DIRECTION) -> HRESULT { ((*(*This).lpVtbl).SetFlowDirection.unwrap_unchecked())(This, direction) } // widl C wrapper
#[inline] // gen:9e16b3eafa3d
pub unsafe fn IDWriteTextFormat3_SetIncrementalTabStop(This: *mut IDWriteTextFormat3, tabstop: FLOAT) -> HRESULT { ((*(*This).lpVtbl).SetIncrementalTabStop.unwrap_unchecked())(This, tabstop) } // widl C wrapper
#[inline] // gen:23947a2544c8
pub unsafe fn IDWriteTextFormat3_SetLastLineWrapping(This: *mut IDWriteTextFormat3, lastline_wrapping_enabled: BOOL) -> HRESULT { ((*(*This).lpVtbl).SetLastLineWrapping.unwrap_unchecked())(This, lastline_wrapping_enabled) } // widl C wrapper
#[inline] // gen:3d9574960409
pub unsafe fn IDWriteTextFormat3_SetOpticalAlignment(This: *mut IDWriteTextFormat3, alignment: DWRITE_OPTICAL_ALIGNMENT) -> HRESULT { ((*(*This).lpVtbl).SetOpticalAlignment.unwrap_unchecked())(This, alignment) } // widl C wrapper
#[inline] // gen:b148becc5682
pub unsafe fn IDWriteTextFormat3_SetParagraphAlignment(This: *mut IDWriteTextFormat3, alignment: DWRITE_PARAGRAPH_ALIGNMENT) -> HRESULT { ((*(*This).lpVtbl).SetParagraphAlignment.unwrap_unchecked())(This, alignment) } // widl C wrapper
#[inline] // gen:da4da2082367
pub unsafe fn IDWriteTextFormat3_SetReadingDirection(This: *mut IDWriteTextFormat3, direction: DWRITE_READING_DIRECTION) -> HRESULT { ((*(*This).lpVtbl).SetReadingDirection.unwrap_unchecked())(This, direction) } // widl C wrapper
#[inline] // gen:5cfeb02cd980
pub unsafe fn IDWriteTextFormat3_SetTextAlignment(This: *mut IDWriteTextFormat3, alignment: DWRITE_TEXT_ALIGNMENT) -> HRESULT { ((*(*This).lpVtbl).SetTextAlignment.unwrap_unchecked())(This, alignment) } // widl C wrapper
#[inline] // gen:adcc33fbbbe7
pub unsafe fn IDWriteTextFormat3_SetTrimming(This: *mut IDWriteTextFormat3, trimming: *const DWRITE_TRIMMING, trimming_sign: *mut IDWriteInlineObject) -> HRESULT { ((*(*This).lpVtbl).SetTrimming.unwrap_unchecked())(This, trimming, trimming_sign) } // widl C wrapper
#[inline] // gen:01147419ed2d
pub unsafe fn IDWriteTextFormat3_SetWordWrapping(This: *mut IDWriteTextFormat3, wrapping: DWRITE_WORD_WRAPPING) -> HRESULT { ((*(*This).lpVtbl).SetWordWrapping.unwrap_unchecked())(This, wrapping) } // widl C wrapper
#[inline] // gen:920db7c5dea5
pub unsafe fn IDWriteTextFormat_GetFlowDirection(This: *mut IDWriteTextFormat) -> DWRITE_FLOW_DIRECTION { ((*(*This).lpVtbl).GetFlowDirection.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:c5480490e081
pub unsafe fn IDWriteTextFormat_GetFontCollection(This: *mut IDWriteTextFormat, collection: *mut *mut IDWriteFontCollection) -> HRESULT { ((*(*This).lpVtbl).GetFontCollection.unwrap_unchecked())(This, collection) } // widl C wrapper
#[inline] // gen:b2df8607346e
pub unsafe fn IDWriteTextFormat_GetFontFamilyName(This: *mut IDWriteTextFormat, name: *mut WCHAR, size: UINT32) -> HRESULT { ((*(*This).lpVtbl).GetFontFamilyName.unwrap_unchecked())(This, name, size) } // widl C wrapper
#[inline] // gen:8b5650e9d24b
pub unsafe fn IDWriteTextFormat_GetFontFamilyNameLength(This: *mut IDWriteTextFormat) -> UINT32 { ((*(*This).lpVtbl).GetFontFamilyNameLength.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:9d19586f4374
pub unsafe fn IDWriteTextFormat_GetFontSize(This: *mut IDWriteTextFormat) -> FLOAT { ((*(*This).lpVtbl).GetFontSize.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:74c30d25f918
pub unsafe fn IDWriteTextFormat_GetFontStretch(This: *mut IDWriteTextFormat) -> DWRITE_FONT_STRETCH { ((*(*This).lpVtbl).GetFontStretch.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:84890c65958f
pub unsafe fn IDWriteTextFormat_GetFontStyle(This: *mut IDWriteTextFormat) -> DWRITE_FONT_STYLE { ((*(*This).lpVtbl).GetFontStyle.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:bacb79a1431a
pub unsafe fn IDWriteTextFormat_GetFontWeight(This: *mut IDWriteTextFormat) -> DWRITE_FONT_WEIGHT { ((*(*This).lpVtbl).GetFontWeight.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:1c80db2e9ecb
pub unsafe fn IDWriteTextFormat_GetIncrementalTabStop(This: *mut IDWriteTextFormat) -> FLOAT { ((*(*This).lpVtbl).GetIncrementalTabStop.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:a1877ef6a71a
pub unsafe fn IDWriteTextFormat_GetLineSpacing(This: *mut IDWriteTextFormat, method: *mut DWRITE_LINE_SPACING_METHOD, spacing: *mut FLOAT, baseline: *mut FLOAT) -> HRESULT { ((*(*This).lpVtbl).GetLineSpacing.unwrap_unchecked())(This, method, spacing, baseline) } // widl C wrapper
#[inline] // gen:382a62f82905
pub unsafe fn IDWriteTextFormat_GetLocaleName(This: *mut IDWriteTextFormat, name: *mut WCHAR, size: UINT32) -> HRESULT { ((*(*This).lpVtbl).GetLocaleName.unwrap_unchecked())(This, name, size) } // widl C wrapper
#[inline] // gen:a82e20506f6d
pub unsafe fn IDWriteTextFormat_GetLocaleNameLength(This: *mut IDWriteTextFormat) -> UINT32 { ((*(*This).lpVtbl).GetLocaleNameLength.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:6e0b54bc32e9
pub unsafe fn IDWriteTextFormat_GetParagraphAlignment(This: *mut IDWriteTextFormat) -> DWRITE_PARAGRAPH_ALIGNMENT { ((*(*This).lpVtbl).GetParagraphAlignment.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:1c95e6386140
pub unsafe fn IDWriteTextFormat_GetReadingDirection(This: *mut IDWriteTextFormat) -> DWRITE_READING_DIRECTION { ((*(*This).lpVtbl).GetReadingDirection.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:98f968e86f76
pub unsafe fn IDWriteTextFormat_GetTextAlignment(This: *mut IDWriteTextFormat) -> DWRITE_TEXT_ALIGNMENT { ((*(*This).lpVtbl).GetTextAlignment.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:8e02e1af3d3c
pub unsafe fn IDWriteTextFormat_GetTrimming(This: *mut IDWriteTextFormat, options: *mut DWRITE_TRIMMING, trimming_sign: *mut *mut IDWriteInlineObject) -> HRESULT { ((*(*This).lpVtbl).GetTrimming.unwrap_unchecked())(This, options, trimming_sign) } // widl C wrapper
#[inline] // gen:657d9799b320
pub unsafe fn IDWriteTextFormat_GetWordWrapping(This: *mut IDWriteTextFormat) -> DWRITE_WORD_WRAPPING { ((*(*This).lpVtbl).GetWordWrapping.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:320092301afd
pub unsafe fn IDWriteTextFormat_QueryInterface(This: *mut IDWriteTextFormat, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:04de4030a70a
pub unsafe fn IDWriteTextLayout4_AddRef(This: *mut IDWriteTextLayout4) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:ac97ae8e47c4
pub unsafe fn IDWriteTextLayout4_GetAutomaticFontAxes(This: *mut IDWriteTextLayout4) -> DWRITE_AUTOMATIC_FONT_AXES { ((*(*This).lpVtbl).GetAutomaticFontAxes.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:a21b3f557c1d
pub unsafe fn IDWriteTextLayout4_GetFontFallback(This: *mut IDWriteTextLayout4, fallback: *mut *mut IDWriteFontFallback) -> HRESULT { ((*(*This).lpVtbl).GetFontFallback.unwrap_unchecked())(This, fallback) } // widl C wrapper
#[inline] // gen:a2c1a8159957
pub unsafe fn IDWriteTextLayout4_GetLineSpacing(This: *mut IDWriteTextLayout4, spacing: *mut DWRITE_LINE_SPACING) -> HRESULT { ((*(*This).lpVtbl).IDWriteTextLayout3_GetLineSpacing.unwrap_unchecked())(This, spacing) } // widl C wrapper
#[inline] // gen:b70fcc0b8594
pub unsafe fn IDWriteTextLayout4_GetReadingDirection(This: *mut IDWriteTextLayout4) -> DWRITE_READING_DIRECTION { ((*(*This).lpVtbl).GetReadingDirection.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:f646773a2fe9
pub unsafe fn IDWriteTextLayout4_QueryInterface(This: *mut IDWriteTextLayout4, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:60c03625ea9d
pub unsafe fn IDWriteTextLayout4_Release(This: *mut IDWriteTextLayout4) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:67a1985e7880
pub unsafe fn IDWriteTextLayout4_SetAutomaticFontAxes(This: *mut IDWriteTextLayout4, axes: DWRITE_AUTOMATIC_FONT_AXES) -> HRESULT { ((*(*This).lpVtbl).SetAutomaticFontAxes.unwrap_unchecked())(This, axes) } // widl C wrapper
#[inline] // gen:1b5efcc62113
pub unsafe fn IDWriteTextLayout4_SetFontFallback(This: *mut IDWriteTextLayout4, fallback: *mut IDWriteFontFallback) -> HRESULT { ((*(*This).lpVtbl).SetFontFallback.unwrap_unchecked())(This, fallback) } // widl C wrapper
#[inline] // gen:26460627f574
pub unsafe fn IDWriteTextLayout4_SetLineSpacing(This: *mut IDWriteTextLayout4, spacing: *const DWRITE_LINE_SPACING) -> HRESULT { ((*(*This).lpVtbl).IDWriteTextLayout3_SetLineSpacing.unwrap_unchecked())(This, spacing) } // widl C wrapper
#[inline] // gen:730fe34eac97
pub unsafe fn IDWriteTextLayout_Draw(This: *mut IDWriteTextLayout, context: *mut ::core::ffi::c_void, renderer: *mut IDWriteTextRenderer, originX: FLOAT, originY: FLOAT) -> HRESULT { ((*(*This).lpVtbl).Draw.unwrap_unchecked())(This, context, renderer, originX, originY) } // widl C wrapper
#[inline] // gen:4022926d33f8
pub unsafe fn IDWriteTextLayout_GetLineMetrics(This: *mut IDWriteTextLayout, metrics: *mut DWRITE_LINE_METRICS, max_count: UINT32, actual_count: *mut UINT32) -> HRESULT { ((*(*This).lpVtbl).GetLineMetrics.unwrap_unchecked())(This, metrics, max_count, actual_count) } // widl C wrapper
#[inline] // gen:1c31e3b8fe4f
pub unsafe fn IDWriteTextLayout_GetMetrics(This: *mut IDWriteTextLayout, metrics: *mut DWRITE_TEXT_METRICS) -> HRESULT { ((*(*This).lpVtbl).GetMetrics.unwrap_unchecked())(This, metrics) } // widl C wrapper
#[inline] // gen:df0fd84ddb54
pub unsafe fn IDWriteTextLayout_GetOverhangMetrics(This: *mut IDWriteTextLayout, overhangs: *mut DWRITE_OVERHANG_METRICS) -> HRESULT { ((*(*This).lpVtbl).GetOverhangMetrics.unwrap_unchecked())(This, overhangs) } // widl C wrapper
#[inline] // gen:7746aeaa527b
pub unsafe fn IDWriteTextLayout_Release(This: *mut IDWriteTextLayout) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:d26d6b230770
pub unsafe fn IDWriteTextLayout_SetParagraphAlignment(This: *mut IDWriteTextLayout, alignment: DWRITE_PARAGRAPH_ALIGNMENT) -> HRESULT { ((*(*This).lpVtbl).SetParagraphAlignment.unwrap_unchecked())(This, alignment) } // widl C wrapper
#[inline] // gen:e3c308052c23
pub unsafe fn IDWriteTextLayout_SetTextAlignment(This: *mut IDWriteTextLayout, alignment: DWRITE_TEXT_ALIGNMENT) -> HRESULT { ((*(*This).lpVtbl).SetTextAlignment.unwrap_unchecked())(This, alignment) } // widl C wrapper
#[inline] // gen:106c285aa994
pub unsafe fn IDWriteTextLayout_SetWordWrapping(This: *mut IDWriteTextLayout, wrapping: DWRITE_WORD_WRAPPING) -> HRESULT { ((*(*This).lpVtbl).SetWordWrapping.unwrap_unchecked())(This, wrapping) } // widl C wrapper
#[inline] // gen:ee8725055485
pub unsafe fn IDWriteTextRenderer_DrawGlyphRun(This: *mut IDWriteTextRenderer, client_drawingcontext: *mut ::core::ffi::c_void, baselineOriginX: FLOAT, baselineOriginY: FLOAT, mode: DWRITE_MEASURING_MODE, glyph_run: *const DWRITE_GLYPH_RUN, run_descr: *const DWRITE_GLYPH_RUN_DESCRIPTION, drawing_effect: *mut IUnknown) -> HRESULT { ((*(*This).lpVtbl).DrawGlyphRun.unwrap_unchecked())(This, client_drawingcontext, baselineOriginX, baselineOriginY, mode, glyph_run, run_descr, drawing_effect) } // widl C wrapper
#[inline] // gen:f7a016cf9611
pub unsafe fn IDWriteTextRenderer_DrawInlineObject(This: *mut IDWriteTextRenderer, client_drawingcontext: *mut ::core::ffi::c_void, originX: FLOAT, originY: FLOAT, object: *mut IDWriteInlineObject, is_sideways: BOOL, is_rtl: BOOL, drawing_effect: *mut IUnknown) -> HRESULT { ((*(*This).lpVtbl).DrawInlineObject.unwrap_unchecked())(This, client_drawingcontext, originX, originY, object, is_sideways, is_rtl, drawing_effect) } // widl C wrapper
#[inline] // gen:f298028397b5
pub unsafe fn IDWriteTextRenderer_DrawStrikethrough(This: *mut IDWriteTextRenderer, client_drawingcontext: *mut ::core::ffi::c_void, baselineOriginX: FLOAT, baselineOriginY: FLOAT, strikethrough: *const DWRITE_STRIKETHROUGH, drawing_effect: *mut IUnknown) -> HRESULT { ((*(*This).lpVtbl).DrawStrikethrough.unwrap_unchecked())(This, client_drawingcontext, baselineOriginX, baselineOriginY, strikethrough, drawing_effect) } // widl C wrapper
#[inline] // gen:5bc970747e14
pub unsafe fn IDWriteTextRenderer_DrawUnderline(This: *mut IDWriteTextRenderer, client_drawingcontext: *mut ::core::ffi::c_void, baselineOriginX: FLOAT, baselineOriginY: FLOAT, underline: *const DWRITE_UNDERLINE, drawing_effect: *mut IUnknown) -> HRESULT { ((*(*This).lpVtbl).DrawUnderline.unwrap_unchecked())(This, client_drawingcontext, baselineOriginX, baselineOriginY, underline, drawing_effect) } // widl C wrapper
#[inline] // gen:57050d9162fd
pub unsafe fn IDWriteTextRenderer_GetCurrentTransform(This: *mut IDWriteTextRenderer, client_drawingcontext: *mut ::core::ffi::c_void, transform: *mut DWRITE_MATRIX) -> HRESULT { ((*(*This).lpVtbl).GetCurrentTransform.unwrap_unchecked())(This, client_drawingcontext, transform) } // widl C wrapper
#[inline] // gen:756d64957f8c
pub unsafe fn IDWriteTextRenderer_GetPixelsPerDip(This: *mut IDWriteTextRenderer, client_drawingcontext: *mut ::core::ffi::c_void, pixels_per_dip: *mut FLOAT) -> HRESULT { ((*(*This).lpVtbl).GetPixelsPerDip.unwrap_unchecked())(This, client_drawingcontext, pixels_per_dip) } // widl C wrapper
#[inline] // gen:71139fac67bf
pub unsafe fn IDWriteTextRenderer_IsPixelSnappingDisabled(This: *mut IDWriteTextRenderer, client_drawingcontext: *mut ::core::ffi::c_void, disabled: *mut BOOL) -> HRESULT { ((*(*This).lpVtbl).IsPixelSnappingDisabled.unwrap_unchecked())(This, client_drawingcontext, disabled) } // widl C wrapper
#[inline] // gen:fad190e18e4e
pub unsafe fn IDWriteTypography_AddRef(This: *mut IDWriteTypography) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:21050ef4a3a0
pub unsafe fn IDWriteTypography_GetFontFeature(This: *mut IDWriteTypography, index: UINT32, feature: *mut DWRITE_FONT_FEATURE) -> HRESULT { ((*(*This).lpVtbl).GetFontFeature.unwrap_unchecked())(This, index, feature) } // widl C wrapper
#[inline] // gen:8dd0774477c2
pub unsafe fn IDWriteTypography_GetFontFeatureCount(This: *mut IDWriteTypography) -> UINT32 { ((*(*This).lpVtbl).GetFontFeatureCount.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:6ad0b58c268c
pub unsafe fn IUnknown_AddRef(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:aa234a85a98a
pub unsafe fn IUnknown_Release(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
pub type REFIID = *const IID; // gen:c79168ffaea6
pub const S_FALSE: HRESULT = ((1) as HRESULT); // gen:b1b8213e7dac
pub const S_OK: HRESULT = ((0) as HRESULT); // gen:9969a2c48b97
pub type wine_rb_entry = rb_entry; // gen:50fa556f323c
pub use crate::{DWRITE_MAKE_OPENTYPE_TAG, FT_IS_SCALABLE, GET_BE_DWORD, GET_BE_WORD, IS_HIGH_SURROGATE, IS_LOW_SURROGATE, IsEqualIID, max, min};
// ==== end SDK header macros ====

// hand-edited, so kept out of the generated block below (generated_items.py); delete to regenerate
// dll/directx/wine/dwrite/wine/unixlib.h:98: header-inline `__reactos_call_unix_get_design_glyph_metrics`
#[allow(dead_code)]
#[inline]
pub unsafe fn __reactos_call_unix_get_design_glyph_metrics(args: PVOID) -> int {
    ((__wine_unix_call_funcs[9]).unwrap_unchecked())(args)
}
// hand-edited, so kept out of the generated block below (generated_items.py); delete to regenerate
// dll/directx/wine/dwrite/wine/unixlib.h:83: header-inline `__reactos_call_unix_get_glyph_advance`
#[allow(dead_code)]
#[inline]
pub unsafe fn __reactos_call_unix_get_glyph_advance(args: PVOID) -> int {
    ((__wine_unix_call_funcs[6]).unwrap_unchecked())(args)
}
// hand-edited, so kept out of the generated block below (generated_items.py); delete to regenerate
// dll/directx/wine/dwrite/wine/unixlib.h:88: header-inline `__reactos_call_unix_get_glyph_bbox`
#[allow(dead_code)]
#[inline]
pub unsafe fn __reactos_call_unix_get_glyph_bbox(args: PVOID) -> int {
    ((__wine_unix_call_funcs[7]).unwrap_unchecked())(args)
}
// hand-edited, so kept out of the generated block below (generated_items.py); delete to regenerate
// dll/directx/wine/dwrite/wine/unixlib.h:53: header-inline `__reactos_call_unix_process_attach`
#[allow(dead_code)]
#[inline]
pub unsafe fn __reactos_call_unix_process_attach(args: PVOID) -> int {
    ((__wine_unix_call_funcs[0]).unwrap_unchecked())(args)
}
// hand-edited, so kept out of the generated block below (generated_items.py); delete to regenerate
// dll/directx/wine/dwrite/wine/unixlib.h:58: header-inline `__reactos_call_unix_process_detach`
#[allow(dead_code)]
#[inline]
pub unsafe fn __reactos_call_unix_process_detach(args: PVOID) -> int {
    ((__wine_unix_call_funcs[1]).unwrap_unchecked())(args)
}
// hand-edited, so kept out of the generated block below (generated_items.py); delete to regenerate
// dll/directx/wine/dwrite/dwrite_private.h:78: header-inline `debugstr_matrix`
#[allow(dead_code)]
#[inline]
pub unsafe fn debugstr_matrix(m: *const DWRITE_MATRIX) -> *const c_char {
    if m.is_null() {
        return b"(null)\0".as_ptr() as *const c_char;
    }
    wine_dbg_sprintf(
        b"{%.2f,%.2f,%.2f,%.2f,%.2f,%.2f}\0".as_ptr() as *const c_char,
        (*m).m11 as f64,
        (*m).m12 as f64,
        (*m).m21 as f64,
        (*m).m22 as f64,
        (*m).dx as f64,
        (*m).dy as f64,
    )
}
// hand-edited, so kept out of the generated block below (generated_items.py); delete to regenerate
// dll/directx/wine/dwrite/dwrite_private.h:73: header-inline `debugstr_range`
#[allow(dead_code)]
#[inline]
pub unsafe fn debugstr_range(range: *const DWRITE_TEXT_RANGE) -> *const c_char {
    wine_dbg_sprintf(
        b"%u:%u\0".as_ptr() as *const c_char,
        (*range).startPosition,
        (*range).length,
    )
}
// hand-edited, so kept out of the generated block below (generated_items.py); delete to regenerate
// dll/directx/wine/dwrite/dwrite_private.h:85: header-inline `dwrite_array_reserve`
#[allow(dead_code)]
#[inline]
pub unsafe fn dwrite_array_reserve(
    elements: *mut *mut void,
    capacity: *mut size_t,
    count: size_t,
    size: size_t,
) -> BOOL {
    if count <= *capacity {
        return (TRUE) as BOOL;
    }

    let max_capacity: size_t = usize::MAX / size; // ~(SIZE_T)0 / size
    if count > max_capacity {
        return (FALSE) as BOOL;
    }

    let mut new_capacity: size_t = max!(4, *capacity);
    while new_capacity < count && new_capacity <= max_capacity / 2 {
        new_capacity *= 2;
    }
    if new_capacity < count {
        new_capacity = max_capacity;
    }

    let new_elements = realloc(*elements, new_capacity * size);
    if new_elements.is_null() {
        return (FALSE) as BOOL;
    }

    *elements = new_elements;
    *capacity = new_capacity;

    (TRUE as i32)
}
// hand-edited, so kept out of the generated block below (generated_items.py); delete to regenerate
// dll/directx/wine/dwrite/dwrite_private.h:131: header-inline `dwrite_matrix_multiply`
#[allow(dead_code)]
#[inline]
pub unsafe fn dwrite_matrix_multiply(a: *mut DWRITE_MATRIX, b: *const DWRITE_MATRIX) {
    let tmp = *a;

    (*a).m11 = tmp.m11 * (*b).m11 + tmp.m12 * (*b).m21;
    (*a).m12 = tmp.m11 * (*b).m12 + tmp.m12 * (*b).m22;
    (*a).m21 = tmp.m21 * (*b).m11 + tmp.m22 * (*b).m21;
    (*a).m22 = tmp.m21 * (*b).m12 + tmp.m22 * (*b).m22;
    (*a).dx = tmp.dx * (*b).m11 + tmp.dy * (*b).m21 + (*b).dx;
    // DIVERGES FROM THE C, deliberately. dwrite_private.h:140 has
    // `a->dy = tmp.dy * b->m12 + tmp.dy * b->m22 + b->dx`, which is not the affine product: the
    // dx line above it (`tmp.dx*m11 + tmp.dy*m21 + b->dx`) fixes the pattern, so dy is
    // `tmp.dx*m12 + tmp.dy*m22 + b->dy`. The C dropped tmp.dx and took b's dx translation, so
    // any skew/rotation composed with a translation landed in the wrong place.
    (*a).dy = tmp.dx * (*b).m12 + tmp.dy * (*b).m22 + (*b).dy;
}
// hand-edited, so kept out of the generated block below (generated_items.py); delete to regenerate
// dll/directx/wine/dwrite/dwrite_private.h:115: header-inline `get_table_entry_16`
#[allow(dead_code)]
#[inline]
pub unsafe fn get_table_entry_16(table: *const u16, ch: WCHAR) -> u16 {
    let t0 = *table.add((ch >> 8) as usize) as usize;
    let t1 = *table.add(t0 + (((ch >> 4) & 0x0f) as usize)) as usize;
    *table.add(t1 + ((ch & 0xf) as usize))
}
// hand-edited, so kept out of the generated block below (generated_items.py); delete to regenerate
// dll/directx/wine/dwrite/dwrite_private.h:120: header-inline `get_table_entry_32`
#[allow(dead_code)]
#[inline]
pub unsafe fn get_table_entry_32(table: *const u16, ch: UINT) -> u16 {
    let t0 = *table.add((ch >> 12) as usize) as usize;
    let t1 = *table.add(t0 + (((ch >> 8) & 0x0f) as usize)) as usize;
    let t2 = *table.add(t1 + (((ch >> 4) & 0x0f) as usize)) as usize;
    *table.add(t2 + ((ch & 0xf) as usize))
}

// ==== port macros: the module's own C macros (generated -- `rustconv port macros`) ====
// dll/directx/wine/dwrite/freetype.c:94: #define FaceFromObject(o) ((FT_Face)(ULONG_PTR)(o)) // gen:427a0ea8d0b4
#[allow(unused_macros)]
macro_rules! FaceFromObject {
    ($o:expr $(,)?) => {
        ((($o) as ULONG_PTR) as FT_Face)
    };
}
#[allow(unused_imports)]
pub(crate) use FaceFromObject;
// dll/directx/wine/dwrite/wine/unixlib.h:12: #define __wine_init_unix_call() 0 // gen:08e80f722ea4
#[allow(unused_macros)]
macro_rules! __wine_init_unix_call {
    () => {
        0
    };
}
#[allow(unused_imports)]
pub(crate) use __wine_init_unix_call;
// dll/directx/wine/dwrite/dwrite_private.h:56: header-inline `heap_strdupnW` // gen:660d46f1cd19
#[allow(dead_code)]
#[inline]
pub unsafe fn heap_strdupnW(str: *const WCHAR, len: UINT32) -> LPWSTR {
    let mut ret: LPWSTR = core::ptr::null_mut();

    if len != 0 {
        ret = malloc(((len + 1) as usize) * core::mem::size_of::<WCHAR>()) as LPWSTR;
        if !ret.is_null() {
            memcpy(
                ret as *mut void,
                str as *const void,
                (len as usize) * core::mem::size_of::<WCHAR>(),
            );
            *ret.add(len as usize) = 0;
        }
    }

    ret
}
// dll/directx/wine/dwrite/dwrite_private.h:125: header-inline `is_simulation_valid` // gen:d4fcf7b7cbd9
#[allow(dead_code)]
#[inline]
pub unsafe fn is_simulation_valid(simulations: DWRITE_FONT_SIMULATIONS) -> BOOL {
    ((simulations
        & !(DWRITE_FONT_SIMULATIONS_NONE
            | DWRITE_FONT_SIMULATIONS_BOLD
            | DWRITE_FONT_SIMULATIONS_OBLIQUE))
        == 0) as BOOL
}
// dll/directx/wine/dwrite/bidi.c:60: #define odd(x) ((x) & 1) // gen:70ea02b8efe7
#[allow(unused_macros)]
macro_rules! odd {
    ($x:expr $(,)?) => {
        (::win32macros_rust::c_arith::c_and(($x), 1i32))
    };
}
#[allow(unused_imports)]
pub(crate) use odd;
// dll/directx/wine/dwrite/wine/unixlib.h:17: #define pFT_Activate_Size FT_Activate_Size // gen:7c0e8c451f5c
#[allow(unused_macros)]
macro_rules! pFT_Activate_Size {
    ($($arg:expr),* $(,)?) => {
        FT_Activate_Size($($arg),*)
    };
}
#[allow(unused_imports)]
pub(crate) use pFT_Activate_Size;
// dll/directx/wine/dwrite/wine/unixlib.h:18: #define pFT_Done_Face FT_Done_Face // gen:68c7074d0660
#[allow(unused_macros)]
macro_rules! pFT_Done_Face {
    ($($arg:expr),* $(,)?) => {
        FT_Done_Face($($arg),*)
    };
}
#[allow(unused_imports)]
pub(crate) use pFT_Done_Face;
// dll/directx/wine/dwrite/wine/unixlib.h:19: #define pFT_Done_FreeType FT_Done_FreeType // gen:104a883bca01
#[allow(unused_macros)]
macro_rules! pFT_Done_FreeType {
    ($($arg:expr),* $(,)?) => {
        FT_Done_FreeType($($arg),*)
    };
}
#[allow(unused_imports)]
pub(crate) use pFT_Done_FreeType;
// dll/directx/wine/dwrite/wine/unixlib.h:20: #define pFT_Done_Glyph FT_Done_Glyph // gen:3c56963d3ae3
#[allow(unused_macros)]
macro_rules! pFT_Done_Glyph {
    ($($arg:expr),* $(,)?) => {
        FT_Done_Glyph($($arg),*)
    };
}
#[allow(unused_imports)]
pub(crate) use pFT_Done_Glyph;
// dll/directx/wine/dwrite/wine/unixlib.h:21: #define pFT_Done_Size FT_Done_Size // gen:98f292ca8370
#[allow(unused_macros)]
macro_rules! pFT_Done_Size {
    ($($arg:expr),* $(,)?) => {
        FT_Done_Size($($arg),*)
    };
}
#[allow(unused_imports)]
pub(crate) use pFT_Done_Size;
// dll/directx/wine/dwrite/wine/unixlib.h:23: #define pFT_Get_Glyph FT_Get_Glyph // gen:0e5346dce3ab
#[allow(unused_macros)]
macro_rules! pFT_Get_Glyph {
    ($($arg:expr),* $(,)?) => {
        FT_Get_Glyph($($arg),*)
    };
}
#[allow(unused_imports)]
pub(crate) use pFT_Get_Glyph;
// dll/directx/wine/dwrite/wine/unixlib.h:27: #define pFT_Glyph_Get_CBox FT_Glyph_Get_CBox // gen:660efb0ee383
#[allow(unused_macros)]
macro_rules! pFT_Glyph_Get_CBox {
    ($($arg:expr),* $(,)?) => {
        FT_Glyph_Get_CBox($($arg),*)
    };
}
#[allow(unused_imports)]
pub(crate) use pFT_Glyph_Get_CBox;
// dll/directx/wine/dwrite/wine/unixlib.h:28: #define pFT_Glyph_Transform FT_Glyph_Transform // gen:fd710ad51bdf
#[allow(unused_macros)]
macro_rules! pFT_Glyph_Transform {
    ($($arg:expr),* $(,)?) => {
        FT_Glyph_Transform($($arg),*)
    };
}
#[allow(unused_imports)]
pub(crate) use pFT_Glyph_Transform;
// dll/directx/wine/dwrite/wine/unixlib.h:29: #define pFT_Init_FreeType FT_Init_FreeType // gen:e0ed48baf480
#[allow(unused_macros)]
macro_rules! pFT_Init_FreeType {
    ($($arg:expr),* $(,)?) => {
        FT_Init_FreeType($($arg),*)
    };
}
#[allow(unused_imports)]
pub(crate) use pFT_Init_FreeType;
// dll/directx/wine/dwrite/wine/unixlib.h:30: #define pFT_Library_Version FT_Library_Version // gen:ec44667d585d
#[allow(unused_macros)]
macro_rules! pFT_Library_Version {
    ($($arg:expr),* $(,)?) => {
        FT_Library_Version($($arg),*)
    };
}
#[allow(unused_imports)]
pub(crate) use pFT_Library_Version;
// dll/directx/wine/dwrite/wine/unixlib.h:31: #define pFT_Load_Glyph FT_Load_Glyph // gen:dfe53c9941a5
#[allow(unused_macros)]
macro_rules! pFT_Load_Glyph {
    ($($arg:expr),* $(,)?) => {
        FT_Load_Glyph($($arg),*)
    };
}
#[allow(unused_imports)]
pub(crate) use pFT_Load_Glyph;
// dll/directx/wine/dwrite/wine/unixlib.h:32: #define pFT_Matrix_Multiply FT_Matrix_Multiply // gen:8aa15ff406c1
#[allow(unused_macros)]
macro_rules! pFT_Matrix_Multiply {
    ($($arg:expr),* $(,)?) => {
        FT_Matrix_Multiply($($arg),*)
    };
}
#[allow(unused_imports)]
pub(crate) use pFT_Matrix_Multiply;
// dll/directx/wine/dwrite/wine/unixlib.h:33: #define pFT_MulDiv FT_MulDiv // gen:58398c266cae
#[allow(unused_macros)]
macro_rules! pFT_MulDiv {
    ($($arg:expr),* $(,)?) => {
        FT_MulDiv($($arg),*)
    };
}
#[allow(unused_imports)]
pub(crate) use pFT_MulDiv;
// dll/directx/wine/dwrite/wine/unixlib.h:34: #define pFT_New_Memory_Face FT_New_Memory_Face // gen:9f5dc4db5ea1
#[allow(unused_macros)]
macro_rules! pFT_New_Memory_Face {
    ($($arg:expr),* $(,)?) => {
        FT_New_Memory_Face($($arg),*)
    };
}
#[allow(unused_imports)]
pub(crate) use pFT_New_Memory_Face;
// dll/directx/wine/dwrite/wine/unixlib.h:35: #define pFT_New_Size FT_New_Size // gen:fed7b30b2eb3
#[allow(unused_macros)]
macro_rules! pFT_New_Size {
    ($($arg:expr),* $(,)?) => {
        FT_New_Size($($arg),*)
    };
}
#[allow(unused_imports)]
pub(crate) use pFT_New_Size;
// dll/directx/wine/dwrite/wine/unixlib.h:36: #define pFT_Outline_Copy FT_Outline_Copy // gen:7e55dea57b85
#[allow(unused_macros)]
macro_rules! pFT_Outline_Copy {
    ($($arg:expr),* $(,)?) => {
        FT_Outline_Copy($($arg),*)
    };
}
#[allow(unused_imports)]
pub(crate) use pFT_Outline_Copy;
// dll/directx/wine/dwrite/wine/unixlib.h:37: #define pFT_Outline_Decompose FT_Outline_Decompose // gen:621df0def1c1
#[allow(unused_macros)]
macro_rules! pFT_Outline_Decompose {
    ($($arg:expr),* $(,)?) => {
        FT_Outline_Decompose($($arg),*)
    };
}
#[allow(unused_imports)]
pub(crate) use pFT_Outline_Decompose;
// dll/directx/wine/dwrite/wine/unixlib.h:38: #define pFT_Outline_Done FT_Outline_Done // gen:277a1284582e
#[allow(unused_macros)]
macro_rules! pFT_Outline_Done {
    ($($arg:expr),* $(,)?) => {
        FT_Outline_Done($($arg),*)
    };
}
#[allow(unused_imports)]
pub(crate) use pFT_Outline_Done;
// dll/directx/wine/dwrite/wine/unixlib.h:39: #define pFT_Outline_EmboldenXY FT_Outline_EmboldenXY // gen:eede3440abd5
#[allow(unused_macros)]
macro_rules! pFT_Outline_EmboldenXY {
    ($($arg:expr),* $(,)?) => {
        FT_Outline_EmboldenXY($($arg),*)
    };
}
#[allow(unused_imports)]
pub(crate) use pFT_Outline_EmboldenXY;
// dll/directx/wine/dwrite/wine/unixlib.h:41: #define pFT_Outline_Get_Bitmap FT_Outline_Get_Bitmap // gen:277bf6173ae8
#[allow(unused_macros)]
macro_rules! pFT_Outline_Get_Bitmap {
    ($($arg:expr),* $(,)?) => {
        FT_Outline_Get_Bitmap($($arg),*)
    };
}
#[allow(unused_imports)]
pub(crate) use pFT_Outline_Get_Bitmap;
// dll/directx/wine/dwrite/wine/unixlib.h:42: #define pFT_Outline_New FT_Outline_New // gen:be3825622ef0
#[allow(unused_macros)]
macro_rules! pFT_Outline_New {
    ($($arg:expr),* $(,)?) => {
        FT_Outline_New($($arg),*)
    };
}
#[allow(unused_imports)]
pub(crate) use pFT_Outline_New;
// dll/directx/wine/dwrite/wine/unixlib.h:43: #define pFT_Outline_Transform FT_Outline_Transform // gen:c0da0413e91e
#[allow(unused_macros)]
macro_rules! pFT_Outline_Transform {
    ($($arg:expr),* $(,)?) => {
        FT_Outline_Transform($($arg),*)
    };
}
#[allow(unused_imports)]
pub(crate) use pFT_Outline_Transform;
// dll/directx/wine/dwrite/wine/unixlib.h:44: #define pFT_Outline_Translate FT_Outline_Translate // gen:6fc9ae11ef0b
#[allow(unused_macros)]
macro_rules! pFT_Outline_Translate {
    ($($arg:expr),* $(,)?) => {
        FT_Outline_Translate($($arg),*)
    };
}
#[allow(unused_imports)]
pub(crate) use pFT_Outline_Translate;
// dll/directx/wine/dwrite/wine/unixlib.h:45: #define pFT_Set_Pixel_Sizes FT_Set_Pixel_Sizes // gen:d939e2ed63fc
#[allow(unused_macros)]
macro_rules! pFT_Set_Pixel_Sizes {
    ($($arg:expr),* $(,)?) => {
        FT_Set_Pixel_Sizes($($arg),*)
    };
}
#[allow(unused_imports)]
pub(crate) use pFT_Set_Pixel_Sizes;
// ==== end port macros ====

// ==== port resolve: tree consensus (generated -- re-run `rustconv port resolve`) ====
pub const B: i32 = 0xD; // usp10-rust/src/prelude.rs // gen:36df61ffaaa9
pub const D2D1_FIGURE_BEGIN_FILLED: D2D1_FIGURE_BEGIN = D2D1_FIGURE_BEGIN_D2D1_FIGURE_BEGIN_FILLED; // island enum // gen:3213bd64643b
pub const D2D1_FIGURE_END_CLOSED: D2D1_FIGURE_END = D2D1_FIGURE_END_D2D1_FIGURE_END_CLOSED; // island enum // gen:3bc24c6df116
pub const D2D1_FILL_MODE_ALTERNATE: D2D1_FILL_MODE = D2D1_FILL_MODE_D2D1_FILL_MODE_ALTERNATE; // island enum // gen:1cd1829ffae1
pub const D2D1_FILL_MODE_WINDING: D2D1_FILL_MODE = D2D1_FILL_MODE_D2D1_FILL_MODE_WINDING; // island enum // gen:84ae9b752053
pub const DWRITE_AUTOMATIC_FONT_AXES_OPTICAL_SIZE: DWRITE_AUTOMATIC_FONT_AXES = DWRITE_AUTOMATIC_FONT_AXES_DWRITE_AUTOMATIC_FONT_AXES_OPTICAL_SIZE; // island enum // gen:afa020882915
pub const DWRITE_BASELINE_CENTRAL: DWRITE_BASELINE = DWRITE_BASELINE_DWRITE_BASELINE_CENTRAL; // island enum // gen:a023eb9b37e0
pub const DWRITE_BASELINE_DEFAULT: DWRITE_BASELINE = DWRITE_BASELINE_DWRITE_BASELINE_DEFAULT; // island enum // gen:cc5aa34a9ee7
pub const DWRITE_BASELINE_HANGING: DWRITE_BASELINE = DWRITE_BASELINE_DWRITE_BASELINE_HANGING; // island enum // gen:75f1d3b5c118
pub const DWRITE_BASELINE_IDEOGRAPHIC_BOTTOM: DWRITE_BASELINE = DWRITE_BASELINE_DWRITE_BASELINE_IDEOGRAPHIC_BOTTOM; // island enum // gen:87d0844a2533
pub const DWRITE_BASELINE_IDEOGRAPHIC_TOP: DWRITE_BASELINE = DWRITE_BASELINE_DWRITE_BASELINE_IDEOGRAPHIC_TOP; // island enum // gen:f0876a205519
pub const DWRITE_BASELINE_MATH: DWRITE_BASELINE = DWRITE_BASELINE_DWRITE_BASELINE_MATH; // island enum // gen:12d68277e96a
pub const DWRITE_BASELINE_MAXIMUM: DWRITE_BASELINE = DWRITE_BASELINE_DWRITE_BASELINE_MAXIMUM; // island enum // gen:051ac8b927d7
pub const DWRITE_BASELINE_MINIMUM: DWRITE_BASELINE = DWRITE_BASELINE_DWRITE_BASELINE_MINIMUM; // island enum // gen:1d4a3afb6742
pub const DWRITE_BASELINE_ROMAN: DWRITE_BASELINE = DWRITE_BASELINE_DWRITE_BASELINE_ROMAN; // island enum // gen:25f25100cbd3
pub const DWRITE_BREAK_CONDITION_CAN_BREAK: DWRITE_BREAK_CONDITION = DWRITE_BREAK_CONDITION_DWRITE_BREAK_CONDITION_CAN_BREAK; // island enum // gen:c9757538f015
pub const DWRITE_BREAK_CONDITION_MAY_NOT_BREAK: DWRITE_BREAK_CONDITION = DWRITE_BREAK_CONDITION_DWRITE_BREAK_CONDITION_MAY_NOT_BREAK; // island enum // gen:cebdaec570b4
pub const DWRITE_BREAK_CONDITION_MUST_BREAK: DWRITE_BREAK_CONDITION = DWRITE_BREAK_CONDITION_DWRITE_BREAK_CONDITION_MUST_BREAK; // island enum // gen:1074729e5cea
pub const DWRITE_BREAK_CONDITION_NEUTRAL: DWRITE_BREAK_CONDITION = DWRITE_BREAK_CONDITION_DWRITE_BREAK_CONDITION_NEUTRAL; // island enum // gen:a1c272e60fea
pub const DWRITE_CONTAINER_TYPE_UNKNOWN: DWRITE_CONTAINER_TYPE = DWRITE_CONTAINER_TYPE_DWRITE_CONTAINER_TYPE_UNKNOWN; // island enum // gen:2d59210d7366
pub const DWRITE_CONTAINER_TYPE_WOFF2: DWRITE_CONTAINER_TYPE = DWRITE_CONTAINER_TYPE_DWRITE_CONTAINER_TYPE_WOFF2; // island enum // gen:a6a53d6fe843
pub const DWRITE_CONTAINER_TYPE_WOFF: DWRITE_CONTAINER_TYPE = DWRITE_CONTAINER_TYPE_DWRITE_CONTAINER_TYPE_WOFF; // island enum // gen:3b4a8919147c
pub const DWRITE_FACTORY_TYPE_SHARED: DWRITE_FACTORY_TYPE = DWRITE_FACTORY_TYPE_DWRITE_FACTORY_TYPE_SHARED; // island enum // gen:eb351ea40529
pub const DWRITE_FLOW_DIRECTION_BOTTOM_TO_TOP: DWRITE_FLOW_DIRECTION = DWRITE_FLOW_DIRECTION_DWRITE_FLOW_DIRECTION_BOTTOM_TO_TOP; // island enum // gen:88388eb96eff
pub const DWRITE_FLOW_DIRECTION_LEFT_TO_RIGHT: DWRITE_FLOW_DIRECTION = DWRITE_FLOW_DIRECTION_DWRITE_FLOW_DIRECTION_LEFT_TO_RIGHT; // island enum // gen:4f96ca29899a
pub const DWRITE_FLOW_DIRECTION_RIGHT_TO_LEFT: DWRITE_FLOW_DIRECTION = DWRITE_FLOW_DIRECTION_DWRITE_FLOW_DIRECTION_RIGHT_TO_LEFT; // island enum // gen:1eaa81c446ab
pub const DWRITE_FLOW_DIRECTION_TOP_TO_BOTTOM: DWRITE_FLOW_DIRECTION = DWRITE_FLOW_DIRECTION_DWRITE_FLOW_DIRECTION_TOP_TO_BOTTOM; // island enum // gen:29bf9f273ffa
pub const DWRITE_FONT_AXIS_ATTRIBUTES_HIDDEN: DWRITE_FONT_AXIS_ATTRIBUTES = DWRITE_FONT_AXIS_ATTRIBUTES_DWRITE_FONT_AXIS_ATTRIBUTES_HIDDEN; // island enum // gen:c9730dbcc654
pub const DWRITE_FONT_AXIS_TAG_ITALIC: DWRITE_FONT_AXIS_TAG = DWRITE_FONT_AXIS_TAG_DWRITE_FONT_AXIS_TAG_ITALIC; // island enum // gen:1463f7d175f1
pub const DWRITE_FONT_AXIS_TAG_SLANT: DWRITE_FONT_AXIS_TAG = DWRITE_FONT_AXIS_TAG_DWRITE_FONT_AXIS_TAG_SLANT; // island enum // gen:6f0f4b6bb9fc
pub const DWRITE_FONT_AXIS_TAG_WEIGHT: DWRITE_FONT_AXIS_TAG = DWRITE_FONT_AXIS_TAG_DWRITE_FONT_AXIS_TAG_WEIGHT; // island enum // gen:893f70b6ff28
pub const DWRITE_FONT_AXIS_TAG_WIDTH: DWRITE_FONT_AXIS_TAG = DWRITE_FONT_AXIS_TAG_DWRITE_FONT_AXIS_TAG_WIDTH; // island enum // gen:3c85fd4fc3ca
pub const DWRITE_FONT_FACE_TYPE_CFF: DWRITE_FONT_FACE_TYPE = DWRITE_FONT_FACE_TYPE_DWRITE_FONT_FACE_TYPE_CFF; // island enum // gen:de263cfd645f
pub const DWRITE_FONT_FACE_TYPE_OPENTYPE_COLLECTION: DWRITE_FONT_FACE_TYPE = DWRITE_FONT_FACE_TYPE_DWRITE_FONT_FACE_TYPE_OPENTYPE_COLLECTION; // island enum // gen:171401b02a3e
pub const DWRITE_FONT_FACE_TYPE_RAW_CFF: DWRITE_FONT_FACE_TYPE = DWRITE_FONT_FACE_TYPE_DWRITE_FONT_FACE_TYPE_RAW_CFF; // island enum // gen:2efeb434f0fb
pub const DWRITE_FONT_FACE_TYPE_TRUETYPE: DWRITE_FONT_FACE_TYPE = DWRITE_FONT_FACE_TYPE_DWRITE_FONT_FACE_TYPE_TRUETYPE; // island enum // gen:e7f6d48c4d1c
pub const DWRITE_FONT_FACE_TYPE_TYPE1: DWRITE_FONT_FACE_TYPE = DWRITE_FONT_FACE_TYPE_DWRITE_FONT_FACE_TYPE_TYPE1; // island enum // gen:375e8ca9691a
pub const DWRITE_FONT_FACE_TYPE_UNKNOWN: DWRITE_FONT_FACE_TYPE = DWRITE_FONT_FACE_TYPE_DWRITE_FONT_FACE_TYPE_UNKNOWN; // island enum // gen:ef9ce26f68c5
pub const DWRITE_FONT_FAMILY_MODEL_TYPOGRAPHIC: DWRITE_FONT_FAMILY_MODEL = DWRITE_FONT_FAMILY_MODEL_DWRITE_FONT_FAMILY_MODEL_TYPOGRAPHIC; // island enum // gen:b62466af1e27
pub const DWRITE_FONT_FAMILY_MODEL_WEIGHT_STRETCH_STYLE: DWRITE_FONT_FAMILY_MODEL = DWRITE_FONT_FAMILY_MODEL_DWRITE_FONT_FAMILY_MODEL_WEIGHT_STRETCH_STYLE; // island enum // gen:1202fa58e565
pub const DWRITE_FONT_FILE_TYPE_CFF: DWRITE_FONT_FILE_TYPE = DWRITE_FONT_FILE_TYPE_DWRITE_FONT_FILE_TYPE_CFF; // island enum // gen:d39a10dbfd06
pub const DWRITE_FONT_FILE_TYPE_OPENTYPE_COLLECTION: DWRITE_FONT_FILE_TYPE = DWRITE_FONT_FILE_TYPE_DWRITE_FONT_FILE_TYPE_OPENTYPE_COLLECTION; // island enum // gen:139b31b81b49
pub const DWRITE_FONT_FILE_TYPE_TRUETYPE: DWRITE_FONT_FILE_TYPE = DWRITE_FONT_FILE_TYPE_DWRITE_FONT_FILE_TYPE_TRUETYPE; // island enum // gen:2dc46974c1de
pub const DWRITE_FONT_FILE_TYPE_TYPE1_PFB: DWRITE_FONT_FILE_TYPE = DWRITE_FONT_FILE_TYPE_DWRITE_FONT_FILE_TYPE_TYPE1_PFB; // island enum // gen:321846591f0a
pub const DWRITE_FONT_FILE_TYPE_TYPE1_PFM: DWRITE_FONT_FILE_TYPE = DWRITE_FONT_FILE_TYPE_DWRITE_FONT_FILE_TYPE_TYPE1_PFM; // island enum // gen:9ec8d6421e62
pub const DWRITE_FONT_FILE_TYPE_UNKNOWN: DWRITE_FONT_FILE_TYPE = DWRITE_FONT_FILE_TYPE_DWRITE_FONT_FILE_TYPE_UNKNOWN; // island enum // gen:9c47782774e9
pub const DWRITE_FONT_LINE_GAP_USAGE_DEFAULT: DWRITE_FONT_LINE_GAP_USAGE = DWRITE_FONT_LINE_GAP_USAGE_DWRITE_FONT_LINE_GAP_USAGE_DEFAULT; // island enum // gen:769300354553
pub const DWRITE_FONT_PROPERTY_ID_DESIGN_SCRIPT_LANGUAGE_TAG: DWRITE_FONT_PROPERTY_ID = DWRITE_FONT_PROPERTY_ID_DWRITE_FONT_PROPERTY_ID_DESIGN_SCRIPT_LANGUAGE_TAG; // island enum // gen:348c86e5d446
pub const DWRITE_FONT_PROPERTY_ID_FULL_NAME: DWRITE_FONT_PROPERTY_ID = DWRITE_FONT_PROPERTY_ID_DWRITE_FONT_PROPERTY_ID_FULL_NAME; // island enum // gen:b7650c96b3b9
pub const DWRITE_FONT_PROPERTY_ID_NONE: DWRITE_FONT_PROPERTY_ID = DWRITE_FONT_PROPERTY_ID_DWRITE_FONT_PROPERTY_ID_NONE; // island enum // gen:945854b7dbea
pub const DWRITE_FONT_PROPERTY_ID_POSTSCRIPT_NAME: DWRITE_FONT_PROPERTY_ID = DWRITE_FONT_PROPERTY_ID_DWRITE_FONT_PROPERTY_ID_POSTSCRIPT_NAME; // island enum // gen:fa8f1e318ba1
pub const DWRITE_FONT_PROPERTY_ID_SEMANTIC_TAG: DWRITE_FONT_PROPERTY_ID = DWRITE_FONT_PROPERTY_ID_DWRITE_FONT_PROPERTY_ID_SEMANTIC_TAG; // island enum // gen:d655f93ac609
pub const DWRITE_FONT_PROPERTY_ID_STRETCH: DWRITE_FONT_PROPERTY_ID = DWRITE_FONT_PROPERTY_ID_DWRITE_FONT_PROPERTY_ID_STRETCH; // island enum // gen:cb1b1ee36f72
pub const DWRITE_FONT_PROPERTY_ID_STYLE: DWRITE_FONT_PROPERTY_ID = DWRITE_FONT_PROPERTY_ID_DWRITE_FONT_PROPERTY_ID_STYLE; // island enum // gen:80d746dc2fd4
pub const DWRITE_FONT_PROPERTY_ID_SUPPORTED_SCRIPT_LANGUAGE_TAG: DWRITE_FONT_PROPERTY_ID = DWRITE_FONT_PROPERTY_ID_DWRITE_FONT_PROPERTY_ID_SUPPORTED_SCRIPT_LANGUAGE_TAG; // island enum // gen:fc181c2f73dc
pub const DWRITE_FONT_PROPERTY_ID_TYPOGRAPHIC_FACE_NAME: DWRITE_FONT_PROPERTY_ID = DWRITE_FONT_PROPERTY_ID_DWRITE_FONT_PROPERTY_ID_TYPOGRAPHIC_FACE_NAME; // island enum // gen:6f6035b7bdde
pub const DWRITE_FONT_PROPERTY_ID_TYPOGRAPHIC_FAMILY_NAME: DWRITE_FONT_PROPERTY_ID = DWRITE_FONT_PROPERTY_ID_DWRITE_FONT_PROPERTY_ID_TYPOGRAPHIC_FAMILY_NAME; // island enum // gen:772607219d15
pub const DWRITE_FONT_PROPERTY_ID_WEIGHT: DWRITE_FONT_PROPERTY_ID = DWRITE_FONT_PROPERTY_ID_DWRITE_FONT_PROPERTY_ID_WEIGHT; // island enum // gen:05ca446b0e45
pub const DWRITE_FONT_PROPERTY_ID_WEIGHT_STRETCH_STYLE_FACE_NAME: DWRITE_FONT_PROPERTY_ID = DWRITE_FONT_PROPERTY_ID_DWRITE_FONT_PROPERTY_ID_WEIGHT_STRETCH_STYLE_FACE_NAME; // island enum // gen:381bb8429e05
pub const DWRITE_FONT_PROPERTY_ID_WEIGHT_STRETCH_STYLE_FAMILY_NAME: DWRITE_FONT_PROPERTY_ID = DWRITE_FONT_PROPERTY_ID_DWRITE_FONT_PROPERTY_ID_WEIGHT_STRETCH_STYLE_FAMILY_NAME; // island enum // gen:093d2cd90f3d
pub const DWRITE_FONT_PROPERTY_ID_WIN32_FAMILY_NAME: DWRITE_FONT_PROPERTY_ID = DWRITE_FONT_PROPERTY_ID_DWRITE_FONT_PROPERTY_ID_WIN32_FAMILY_NAME; // island enum // gen:22e43523f8b1
pub const DWRITE_FONT_SIMULATIONS_BOLD: DWRITE_FONT_SIMULATIONS = DWRITE_FONT_SIMULATIONS_DWRITE_FONT_SIMULATIONS_BOLD; // island enum // gen:c11ec1b55d09
pub const DWRITE_FONT_SIMULATIONS_NONE: DWRITE_FONT_SIMULATIONS = DWRITE_FONT_SIMULATIONS_DWRITE_FONT_SIMULATIONS_NONE; // island enum // gen:567d85eb72b0
pub const DWRITE_FONT_SIMULATIONS_OBLIQUE: DWRITE_FONT_SIMULATIONS = DWRITE_FONT_SIMULATIONS_DWRITE_FONT_SIMULATIONS_OBLIQUE; // island enum // gen:6aeac7ea861e
pub const DWRITE_FONT_SOURCE_TYPE_UNKNOWN: DWRITE_FONT_SOURCE_TYPE = DWRITE_FONT_SOURCE_TYPE_DWRITE_FONT_SOURCE_TYPE_UNKNOWN; // island enum // gen:0dc6a4fe7b06
pub const DWRITE_FONT_STRETCH_CONDENSED: DWRITE_FONT_STRETCH = DWRITE_FONT_STRETCH_DWRITE_FONT_STRETCH_CONDENSED; // island enum // gen:f8b92a52e20c
pub const DWRITE_FONT_STRETCH_EXPANDED: DWRITE_FONT_STRETCH = DWRITE_FONT_STRETCH_DWRITE_FONT_STRETCH_EXPANDED; // island enum // gen:e7fa4bc49c9b
pub const DWRITE_FONT_STRETCH_EXTRA_CONDENSED: DWRITE_FONT_STRETCH = DWRITE_FONT_STRETCH_DWRITE_FONT_STRETCH_EXTRA_CONDENSED; // island enum // gen:3ed5b9599571
pub const DWRITE_FONT_STRETCH_EXTRA_EXPANDED: DWRITE_FONT_STRETCH = DWRITE_FONT_STRETCH_DWRITE_FONT_STRETCH_EXTRA_EXPANDED; // island enum // gen:2ff30711d2d9
pub const DWRITE_FONT_STRETCH_NORMAL: DWRITE_FONT_STRETCH = DWRITE_FONT_STRETCH_DWRITE_FONT_STRETCH_NORMAL; // island enum // gen:2655f7fb718e
pub const DWRITE_FONT_STRETCH_SEMI_CONDENSED: DWRITE_FONT_STRETCH = DWRITE_FONT_STRETCH_DWRITE_FONT_STRETCH_SEMI_CONDENSED; // island enum // gen:28a3e79861ab
pub const DWRITE_FONT_STRETCH_SEMI_EXPANDED: DWRITE_FONT_STRETCH = DWRITE_FONT_STRETCH_DWRITE_FONT_STRETCH_SEMI_EXPANDED; // island enum // gen:dfcb9d04b7bf
pub const DWRITE_FONT_STRETCH_ULTRA_CONDENSED: DWRITE_FONT_STRETCH = DWRITE_FONT_STRETCH_DWRITE_FONT_STRETCH_ULTRA_CONDENSED; // island enum // gen:f180fc8b0f83
pub const DWRITE_FONT_STRETCH_ULTRA_EXPANDED: DWRITE_FONT_STRETCH = DWRITE_FONT_STRETCH_DWRITE_FONT_STRETCH_ULTRA_EXPANDED; // island enum // gen:b1a2ddfa0a25
pub const DWRITE_FONT_STRETCH_UNDEFINED: DWRITE_FONT_STRETCH = DWRITE_FONT_STRETCH_DWRITE_FONT_STRETCH_UNDEFINED; // island enum // gen:ab17535cc5cf
pub const DWRITE_FONT_STYLE_ITALIC: DWRITE_FONT_STYLE = DWRITE_FONT_STYLE_DWRITE_FONT_STYLE_ITALIC; // island enum // gen:bc6417529b3f
pub const DWRITE_FONT_STYLE_NORMAL: DWRITE_FONT_STYLE = DWRITE_FONT_STYLE_DWRITE_FONT_STYLE_NORMAL; // island enum // gen:248eee48c2b3
pub const DWRITE_FONT_STYLE_OBLIQUE: DWRITE_FONT_STYLE = DWRITE_FONT_STYLE_DWRITE_FONT_STYLE_OBLIQUE; // island enum // gen:c8450a3186b1
pub const DWRITE_FONT_WEIGHT_BLACK: DWRITE_FONT_WEIGHT = DWRITE_FONT_WEIGHT_DWRITE_FONT_WEIGHT_BLACK; // island enum // gen:acd492c0fdd6
pub const DWRITE_FONT_WEIGHT_BOLD: DWRITE_FONT_WEIGHT = DWRITE_FONT_WEIGHT_DWRITE_FONT_WEIGHT_BOLD; // island enum // gen:84053a1e4168
pub const DWRITE_FONT_WEIGHT_DEMI_BOLD: DWRITE_FONT_WEIGHT = DWRITE_FONT_WEIGHT_DWRITE_FONT_WEIGHT_DEMI_BOLD; // island enum // gen:185ea677a66c
pub const DWRITE_FONT_WEIGHT_EXTRA_BLACK: DWRITE_FONT_WEIGHT = DWRITE_FONT_WEIGHT_DWRITE_FONT_WEIGHT_EXTRA_BLACK; // island enum // gen:f40656eb63b8
pub const DWRITE_FONT_WEIGHT_EXTRA_BOLD: DWRITE_FONT_WEIGHT = DWRITE_FONT_WEIGHT_DWRITE_FONT_WEIGHT_EXTRA_BOLD; // island enum // gen:a1ed67838fd7
pub const DWRITE_FONT_WEIGHT_EXTRA_LIGHT: DWRITE_FONT_WEIGHT = DWRITE_FONT_WEIGHT_DWRITE_FONT_WEIGHT_EXTRA_LIGHT; // island enum // gen:bd4dd1c5c6ac
pub const DWRITE_FONT_WEIGHT_LIGHT: DWRITE_FONT_WEIGHT = DWRITE_FONT_WEIGHT_DWRITE_FONT_WEIGHT_LIGHT; // island enum // gen:716f3dfdfe95
pub const DWRITE_FONT_WEIGHT_MEDIUM: DWRITE_FONT_WEIGHT = DWRITE_FONT_WEIGHT_DWRITE_FONT_WEIGHT_MEDIUM; // island enum // gen:3ccf713aa277
pub const DWRITE_FONT_WEIGHT_NORMAL: DWRITE_FONT_WEIGHT = DWRITE_FONT_WEIGHT_DWRITE_FONT_WEIGHT_NORMAL; // island enum // gen:3370149115e4
pub const DWRITE_FONT_WEIGHT_SEMI_LIGHT: DWRITE_FONT_WEIGHT = DWRITE_FONT_WEIGHT_DWRITE_FONT_WEIGHT_SEMI_LIGHT; // island enum // gen:aac5539673bc
pub const DWRITE_FONT_WEIGHT_THIN: DWRITE_FONT_WEIGHT = DWRITE_FONT_WEIGHT_DWRITE_FONT_WEIGHT_THIN; // island enum // gen:5a0958b1c1f1
pub const DWRITE_FONT_WEIGHT_ULTRA_BLACK: DWRITE_FONT_WEIGHT = DWRITE_FONT_WEIGHT_DWRITE_FONT_WEIGHT_ULTRA_BLACK; // island enum // gen:d622c7d74e60
pub const DWRITE_GLYPH_IMAGE_FORMATS_CFF: DWRITE_GLYPH_IMAGE_FORMATS = DWRITE_GLYPH_IMAGE_FORMATS_DWRITE_GLYPH_IMAGE_FORMATS_CFF; // island enum // gen:b32f2fffae1b
pub const DWRITE_GLYPH_IMAGE_FORMATS_COLR: DWRITE_GLYPH_IMAGE_FORMATS = DWRITE_GLYPH_IMAGE_FORMATS_DWRITE_GLYPH_IMAGE_FORMATS_COLR; // island enum // gen:b93037d02440
pub const DWRITE_GLYPH_IMAGE_FORMATS_JPEG: DWRITE_GLYPH_IMAGE_FORMATS = DWRITE_GLYPH_IMAGE_FORMATS_DWRITE_GLYPH_IMAGE_FORMATS_JPEG; // island enum // gen:4a527a03cec8
pub const DWRITE_GLYPH_IMAGE_FORMATS_NONE: DWRITE_GLYPH_IMAGE_FORMATS = DWRITE_GLYPH_IMAGE_FORMATS_DWRITE_GLYPH_IMAGE_FORMATS_NONE; // island enum // gen:79c7c66dbde6
pub const DWRITE_GLYPH_IMAGE_FORMATS_PNG: DWRITE_GLYPH_IMAGE_FORMATS = DWRITE_GLYPH_IMAGE_FORMATS_DWRITE_GLYPH_IMAGE_FORMATS_PNG; // island enum // gen:1a0b0edbe055
pub const DWRITE_GLYPH_IMAGE_FORMATS_PREMULTIPLIED_B8G8R8A8: DWRITE_GLYPH_IMAGE_FORMATS = DWRITE_GLYPH_IMAGE_FORMATS_DWRITE_GLYPH_IMAGE_FORMATS_PREMULTIPLIED_B8G8R8A8; // island enum // gen:60ce77f1a59f
pub const DWRITE_GLYPH_IMAGE_FORMATS_SVG: DWRITE_GLYPH_IMAGE_FORMATS = DWRITE_GLYPH_IMAGE_FORMATS_DWRITE_GLYPH_IMAGE_FORMATS_SVG; // island enum // gen:2ba40ffc9292
pub const DWRITE_GLYPH_IMAGE_FORMATS_TIFF: DWRITE_GLYPH_IMAGE_FORMATS = DWRITE_GLYPH_IMAGE_FORMATS_DWRITE_GLYPH_IMAGE_FORMATS_TIFF; // island enum // gen:f544da3ad1ea
pub const DWRITE_GLYPH_IMAGE_FORMATS_TRUETYPE: DWRITE_GLYPH_IMAGE_FORMATS = DWRITE_GLYPH_IMAGE_FORMATS_DWRITE_GLYPH_IMAGE_FORMATS_TRUETYPE; // island enum // gen:2af536b8a931
pub const DWRITE_GLYPH_ORIENTATION_ANGLE_0_DEGREES: DWRITE_GLYPH_ORIENTATION_ANGLE = DWRITE_GLYPH_ORIENTATION_ANGLE_DWRITE_GLYPH_ORIENTATION_ANGLE_0_DEGREES; // island enum // gen:4e470787cb14
pub const DWRITE_GLYPH_ORIENTATION_ANGLE_180_DEGREES: DWRITE_GLYPH_ORIENTATION_ANGLE = DWRITE_GLYPH_ORIENTATION_ANGLE_DWRITE_GLYPH_ORIENTATION_ANGLE_180_DEGREES; // island enum // gen:db59fdd37e05
pub const DWRITE_GLYPH_ORIENTATION_ANGLE_270_DEGREES: DWRITE_GLYPH_ORIENTATION_ANGLE = DWRITE_GLYPH_ORIENTATION_ANGLE_DWRITE_GLYPH_ORIENTATION_ANGLE_270_DEGREES; // island enum // gen:1c8d1d610020
pub const DWRITE_GLYPH_ORIENTATION_ANGLE_90_DEGREES: DWRITE_GLYPH_ORIENTATION_ANGLE = DWRITE_GLYPH_ORIENTATION_ANGLE_DWRITE_GLYPH_ORIENTATION_ANGLE_90_DEGREES; // island enum // gen:273984ad6698
pub const DWRITE_GRID_FIT_MODE_DEFAULT: DWRITE_GRID_FIT_MODE = DWRITE_GRID_FIT_MODE_DWRITE_GRID_FIT_MODE_DEFAULT; // island enum // gen:d42656313d10
pub const DWRITE_GRID_FIT_MODE_DISABLED: DWRITE_GRID_FIT_MODE = DWRITE_GRID_FIT_MODE_DWRITE_GRID_FIT_MODE_DISABLED; // island enum // gen:04b8cd0ef34a
pub const DWRITE_GRID_FIT_MODE_ENABLED: DWRITE_GRID_FIT_MODE = DWRITE_GRID_FIT_MODE_DWRITE_GRID_FIT_MODE_ENABLED; // island enum // gen:da392db56a22
pub const DWRITE_INFORMATIONAL_STRING_DESIGN_SCRIPT_LANGUAGE_TAG: DWRITE_INFORMATIONAL_STRING_ID = DWRITE_INFORMATIONAL_STRING_ID_DWRITE_INFORMATIONAL_STRING_DESIGN_SCRIPT_LANGUAGE_TAG; // island enum // gen:b36c38102644
pub const DWRITE_INFORMATIONAL_STRING_FULL_NAME: DWRITE_INFORMATIONAL_STRING_ID = DWRITE_INFORMATIONAL_STRING_ID_DWRITE_INFORMATIONAL_STRING_FULL_NAME; // island enum // gen:d1938d2cd24d
pub const DWRITE_INFORMATIONAL_STRING_NONE: DWRITE_INFORMATIONAL_STRING_ID = DWRITE_INFORMATIONAL_STRING_ID_DWRITE_INFORMATIONAL_STRING_NONE; // island enum // gen:ef2fca9248b8
pub const DWRITE_INFORMATIONAL_STRING_POSTSCRIPT_NAME: DWRITE_INFORMATIONAL_STRING_ID = DWRITE_INFORMATIONAL_STRING_ID_DWRITE_INFORMATIONAL_STRING_POSTSCRIPT_NAME; // island enum // gen:648924e3f598
pub const DWRITE_INFORMATIONAL_STRING_SUPPORTED_SCRIPT_LANGUAGE_TAG: DWRITE_INFORMATIONAL_STRING_ID = DWRITE_INFORMATIONAL_STRING_ID_DWRITE_INFORMATIONAL_STRING_SUPPORTED_SCRIPT_LANGUAGE_TAG; // island enum // gen:eb5ab435249b
pub const DWRITE_INFORMATIONAL_STRING_WIN32_FAMILY_NAMES: DWRITE_INFORMATIONAL_STRING_ID = DWRITE_INFORMATIONAL_STRING_ID_DWRITE_INFORMATIONAL_STRING_WIN32_FAMILY_NAMES; // island enum // gen:5de9f2295fe1
pub const DWRITE_LINE_SPACING_METHOD_DEFAULT: DWRITE_LINE_SPACING_METHOD = DWRITE_LINE_SPACING_METHOD_DWRITE_LINE_SPACING_METHOD_DEFAULT; // island enum // gen:f82e4729d289
pub const DWRITE_LINE_SPACING_METHOD_PROPORTIONAL: DWRITE_LINE_SPACING_METHOD = DWRITE_LINE_SPACING_METHOD_DWRITE_LINE_SPACING_METHOD_PROPORTIONAL; // island enum // gen:592095b5ab79
pub const DWRITE_LINE_SPACING_METHOD_UNIFORM: DWRITE_LINE_SPACING_METHOD = DWRITE_LINE_SPACING_METHOD_DWRITE_LINE_SPACING_METHOD_UNIFORM; // island enum // gen:8e21d727e66e
pub const DWRITE_LOCALITY_LOCAL: DWRITE_LOCALITY = DWRITE_LOCALITY_DWRITE_LOCALITY_LOCAL; // island enum // gen:957c7a1efa88
pub const DWRITE_MEASURING_MODE_GDI_CLASSIC: DWRITE_MEASURING_MODE = DWRITE_MEASURING_MODE_DWRITE_MEASURING_MODE_GDI_CLASSIC; // island enum // gen:10d653b41bff
pub const DWRITE_MEASURING_MODE_GDI_NATURAL: DWRITE_MEASURING_MODE = DWRITE_MEASURING_MODE_DWRITE_MEASURING_MODE_GDI_NATURAL; // island enum // gen:5815693ce9f3
pub const DWRITE_MEASURING_MODE_NATURAL: DWRITE_MEASURING_MODE = DWRITE_MEASURING_MODE_DWRITE_MEASURING_MODE_NATURAL; // island enum // gen:8f7d866947f8
pub const DWRITE_NUMBER_SUBSTITUTION_METHOD_CONTEXTUAL: DWRITE_NUMBER_SUBSTITUTION_METHOD = DWRITE_NUMBER_SUBSTITUTION_METHOD_DWRITE_NUMBER_SUBSTITUTION_METHOD_CONTEXTUAL; // island enum // gen:f8501c63485e
pub const DWRITE_NUMBER_SUBSTITUTION_METHOD_FROM_CULTURE: DWRITE_NUMBER_SUBSTITUTION_METHOD = DWRITE_NUMBER_SUBSTITUTION_METHOD_DWRITE_NUMBER_SUBSTITUTION_METHOD_FROM_CULTURE; // island enum // gen:98b230af128f
pub const DWRITE_NUMBER_SUBSTITUTION_METHOD_NATIONAL: DWRITE_NUMBER_SUBSTITUTION_METHOD = DWRITE_NUMBER_SUBSTITUTION_METHOD_DWRITE_NUMBER_SUBSTITUTION_METHOD_NATIONAL; // island enum // gen:7734886d692b
pub const DWRITE_NUMBER_SUBSTITUTION_METHOD_NONE: DWRITE_NUMBER_SUBSTITUTION_METHOD = DWRITE_NUMBER_SUBSTITUTION_METHOD_DWRITE_NUMBER_SUBSTITUTION_METHOD_NONE; // island enum // gen:77d396de9646
pub const DWRITE_NUMBER_SUBSTITUTION_METHOD_TRADITIONAL: DWRITE_NUMBER_SUBSTITUTION_METHOD = DWRITE_NUMBER_SUBSTITUTION_METHOD_DWRITE_NUMBER_SUBSTITUTION_METHOD_TRADITIONAL; // island enum // gen:ea3732d76ce2
pub const DWRITE_OPTICAL_ALIGNMENT_NO_SIDE_BEARINGS: DWRITE_OPTICAL_ALIGNMENT = DWRITE_OPTICAL_ALIGNMENT_DWRITE_OPTICAL_ALIGNMENT_NO_SIDE_BEARINGS; // island enum // gen:706baf45d4ae
pub const DWRITE_OUTLINE_THRESHOLD_ALIASED: DWRITE_OUTLINE_THRESHOLD = DWRITE_OUTLINE_THRESHOLD_DWRITE_OUTLINE_THRESHOLD_ALIASED; // island enum // gen:bf838de2bb6d
pub const DWRITE_OUTLINE_THRESHOLD_ANTIALIASED: DWRITE_OUTLINE_THRESHOLD = DWRITE_OUTLINE_THRESHOLD_DWRITE_OUTLINE_THRESHOLD_ANTIALIASED; // island enum // gen:8a1ac54bb9db
pub const DWRITE_PANOSE_FAMILY_SYMBOL: DWRITE_PANOSE_FAMILY = DWRITE_PANOSE_FAMILY_DWRITE_PANOSE_FAMILY_SYMBOL; // island enum // gen:e85d62e6b4eb
pub const DWRITE_PANOSE_PROPORTION_MONOSPACED: DWRITE_PANOSE_PROPORTION = DWRITE_PANOSE_PROPORTION_DWRITE_PANOSE_PROPORTION_MONOSPACED; // island enum // gen:5705270830d0
pub const DWRITE_PARAGRAPH_ALIGNMENT_CENTER: DWRITE_PARAGRAPH_ALIGNMENT = DWRITE_PARAGRAPH_ALIGNMENT_DWRITE_PARAGRAPH_ALIGNMENT_CENTER; // island enum // gen:b503e9d0448c
pub const DWRITE_PARAGRAPH_ALIGNMENT_FAR: DWRITE_PARAGRAPH_ALIGNMENT = DWRITE_PARAGRAPH_ALIGNMENT_DWRITE_PARAGRAPH_ALIGNMENT_FAR; // island enum // gen:980d8d6bd6e9
pub const DWRITE_PARAGRAPH_ALIGNMENT_NEAR: DWRITE_PARAGRAPH_ALIGNMENT = DWRITE_PARAGRAPH_ALIGNMENT_DWRITE_PARAGRAPH_ALIGNMENT_NEAR; // island enum // gen:874b9f33c614
pub const DWRITE_PIXEL_GEOMETRY_BGR: DWRITE_PIXEL_GEOMETRY = DWRITE_PIXEL_GEOMETRY_DWRITE_PIXEL_GEOMETRY_BGR; // island enum // gen:465ba01d7b69
pub const DWRITE_PIXEL_GEOMETRY_FLAT: DWRITE_PIXEL_GEOMETRY = DWRITE_PIXEL_GEOMETRY_DWRITE_PIXEL_GEOMETRY_FLAT; // island enum // gen:dd90e9133917
pub const DWRITE_READING_DIRECTION_BOTTOM_TO_TOP: DWRITE_READING_DIRECTION = DWRITE_READING_DIRECTION_DWRITE_READING_DIRECTION_BOTTOM_TO_TOP; // island enum // gen:dace5ed3d6a2
pub const DWRITE_READING_DIRECTION_LEFT_TO_RIGHT: DWRITE_READING_DIRECTION = DWRITE_READING_DIRECTION_DWRITE_READING_DIRECTION_LEFT_TO_RIGHT; // island enum // gen:89b671c558e6
pub const DWRITE_READING_DIRECTION_RIGHT_TO_LEFT: DWRITE_READING_DIRECTION = DWRITE_READING_DIRECTION_DWRITE_READING_DIRECTION_RIGHT_TO_LEFT; // island enum // gen:bb3a53793040
pub const DWRITE_READING_DIRECTION_TOP_TO_BOTTOM: DWRITE_READING_DIRECTION = DWRITE_READING_DIRECTION_DWRITE_READING_DIRECTION_TOP_TO_BOTTOM; // island enum // gen:17b2b007aac3
pub const DWRITE_RENDERING_MODE1_ALIASED: DWRITE_RENDERING_MODE1 = DWRITE_RENDERING_MODE1_DWRITE_RENDERING_MODE1_ALIASED; // island enum // gen:e63889e59fab
pub const DWRITE_RENDERING_MODE1_DEFAULT: DWRITE_RENDERING_MODE1 = DWRITE_RENDERING_MODE1_DWRITE_RENDERING_MODE1_DEFAULT; // island enum // gen:de1898c6803a
pub const DWRITE_RENDERING_MODE1_GDI_CLASSIC: DWRITE_RENDERING_MODE1 = DWRITE_RENDERING_MODE1_DWRITE_RENDERING_MODE1_GDI_CLASSIC; // island enum // gen:211724328315
pub const DWRITE_RENDERING_MODE1_GDI_NATURAL: DWRITE_RENDERING_MODE1 = DWRITE_RENDERING_MODE1_DWRITE_RENDERING_MODE1_GDI_NATURAL; // island enum // gen:dc24009ac22e
pub const DWRITE_RENDERING_MODE1_NATURAL: DWRITE_RENDERING_MODE1 = DWRITE_RENDERING_MODE1_DWRITE_RENDERING_MODE1_NATURAL; // island enum // gen:68a459adf0c8
pub const DWRITE_RENDERING_MODE1_NATURAL_SYMMETRIC: DWRITE_RENDERING_MODE1 = DWRITE_RENDERING_MODE1_DWRITE_RENDERING_MODE1_NATURAL_SYMMETRIC; // island enum // gen:8e1c79be22fb
pub const DWRITE_RENDERING_MODE1_NATURAL_SYMMETRIC_DOWNSAMPLED: DWRITE_RENDERING_MODE1 = DWRITE_RENDERING_MODE1_DWRITE_RENDERING_MODE1_NATURAL_SYMMETRIC_DOWNSAMPLED; // island enum // gen:a09ec6686aca
pub const DWRITE_RENDERING_MODE1_OUTLINE: DWRITE_RENDERING_MODE1 = DWRITE_RENDERING_MODE1_DWRITE_RENDERING_MODE1_OUTLINE; // island enum // gen:2f133e7876f9
pub const DWRITE_RENDERING_MODE_ALIASED: DWRITE_RENDERING_MODE = DWRITE_RENDERING_MODE_DWRITE_RENDERING_MODE_ALIASED; // island enum // gen:8b3d47c7619b
pub const DWRITE_RENDERING_MODE_DEFAULT: DWRITE_RENDERING_MODE = DWRITE_RENDERING_MODE_DWRITE_RENDERING_MODE_DEFAULT; // island enum // gen:59176e969661
pub const DWRITE_RENDERING_MODE_GDI_CLASSIC: DWRITE_RENDERING_MODE = DWRITE_RENDERING_MODE_DWRITE_RENDERING_MODE_GDI_CLASSIC; // island enum // gen:d2bc6ab84233
pub const DWRITE_RENDERING_MODE_GDI_NATURAL: DWRITE_RENDERING_MODE = DWRITE_RENDERING_MODE_DWRITE_RENDERING_MODE_GDI_NATURAL; // island enum // gen:dde5f2bc6f46
pub const DWRITE_RENDERING_MODE_NATURAL: DWRITE_RENDERING_MODE = DWRITE_RENDERING_MODE_DWRITE_RENDERING_MODE_NATURAL; // island enum // gen:ef2d076314e7
pub const DWRITE_RENDERING_MODE_NATURAL_SYMMETRIC: DWRITE_RENDERING_MODE = DWRITE_RENDERING_MODE_DWRITE_RENDERING_MODE_NATURAL_SYMMETRIC; // island enum // gen:0f0f505694d5
pub const DWRITE_RENDERING_MODE_OUTLINE: DWRITE_RENDERING_MODE = DWRITE_RENDERING_MODE_DWRITE_RENDERING_MODE_OUTLINE; // island enum // gen:676c7f4cdff9
pub const DWRITE_SCRIPT_SHAPES_DEFAULT: DWRITE_SCRIPT_SHAPES = DWRITE_SCRIPT_SHAPES_DWRITE_SCRIPT_SHAPES_DEFAULT; // island enum // gen:cc537de7823e
pub const DWRITE_SCRIPT_SHAPES_NO_VISUAL: DWRITE_SCRIPT_SHAPES = DWRITE_SCRIPT_SHAPES_DWRITE_SCRIPT_SHAPES_NO_VISUAL; // island enum // gen:e31e95001a10
pub const DWRITE_TEXTURE_ALIASED_1x1: DWRITE_TEXTURE_TYPE = DWRITE_TEXTURE_TYPE_DWRITE_TEXTURE_ALIASED_1x1; // island enum // gen:f4118b9dfa93
pub const DWRITE_TEXTURE_CLEARTYPE_3x1: DWRITE_TEXTURE_TYPE = DWRITE_TEXTURE_TYPE_DWRITE_TEXTURE_CLEARTYPE_3x1; // island enum // gen:bc7e12b0610b
pub const DWRITE_TEXT_ALIGNMENT_CENTER: DWRITE_TEXT_ALIGNMENT = DWRITE_TEXT_ALIGNMENT_DWRITE_TEXT_ALIGNMENT_CENTER; // island enum // gen:0f704b37b8d6
pub const DWRITE_TEXT_ALIGNMENT_JUSTIFIED: DWRITE_TEXT_ALIGNMENT = DWRITE_TEXT_ALIGNMENT_DWRITE_TEXT_ALIGNMENT_JUSTIFIED; // island enum // gen:95bdb0ae163e
pub const DWRITE_TEXT_ALIGNMENT_LEADING: DWRITE_TEXT_ALIGNMENT = DWRITE_TEXT_ALIGNMENT_DWRITE_TEXT_ALIGNMENT_LEADING; // island enum // gen:81e1e98fbf08
pub const DWRITE_TEXT_ALIGNMENT_TRAILING: DWRITE_TEXT_ALIGNMENT = DWRITE_TEXT_ALIGNMENT_DWRITE_TEXT_ALIGNMENT_TRAILING; // island enum // gen:39b0638bd066
pub const DWRITE_TEXT_ANTIALIAS_MODE_CLEARTYPE: DWRITE_TEXT_ANTIALIAS_MODE = DWRITE_TEXT_ANTIALIAS_MODE_DWRITE_TEXT_ANTIALIAS_MODE_CLEARTYPE; // island enum // gen:5828f5606c4c
pub const DWRITE_TEXT_ANTIALIAS_MODE_GRAYSCALE: DWRITE_TEXT_ANTIALIAS_MODE = DWRITE_TEXT_ANTIALIAS_MODE_DWRITE_TEXT_ANTIALIAS_MODE_GRAYSCALE; // island enum // gen:ac78593f7a28
pub const DWRITE_TRIMMING_GRANULARITY_CHARACTER: DWRITE_TRIMMING_GRANULARITY = DWRITE_TRIMMING_GRANULARITY_DWRITE_TRIMMING_GRANULARITY_CHARACTER; // island enum // gen:60cc50ac213b
pub const DWRITE_TRIMMING_GRANULARITY_NONE: DWRITE_TRIMMING_GRANULARITY = DWRITE_TRIMMING_GRANULARITY_DWRITE_TRIMMING_GRANULARITY_NONE; // island enum // gen:944e44c6a6a7
pub const DWRITE_TRIMMING_GRANULARITY_WORD: DWRITE_TRIMMING_GRANULARITY = DWRITE_TRIMMING_GRANULARITY_DWRITE_TRIMMING_GRANULARITY_WORD; // island enum // gen:051998f58f6b
pub const DWRITE_VERTICAL_GLYPH_ORIENTATION_STACKED: DWRITE_VERTICAL_GLYPH_ORIENTATION = DWRITE_VERTICAL_GLYPH_ORIENTATION_DWRITE_VERTICAL_GLYPH_ORIENTATION_STACKED; // island enum // gen:5542b364a374
pub const DWRITE_WORD_WRAPPING_CHARACTER: DWRITE_WORD_WRAPPING = DWRITE_WORD_WRAPPING_DWRITE_WORD_WRAPPING_CHARACTER; // island enum // gen:3c4e5d22a0d9
pub const DWRITE_WORD_WRAPPING_EMERGENCY_BREAK: DWRITE_WORD_WRAPPING = DWRITE_WORD_WRAPPING_DWRITE_WORD_WRAPPING_EMERGENCY_BREAK; // island enum // gen:840cb9c0140f
pub const DWRITE_WORD_WRAPPING_NO_WRAP: DWRITE_WORD_WRAPPING = DWRITE_WORD_WRAPPING_DWRITE_WORD_WRAPPING_NO_WRAP; // island enum // gen:e77f31124653
pub const DWRITE_WORD_WRAPPING_WHOLE_WORD: DWRITE_WORD_WRAPPING = DWRITE_WORD_WRAPPING_DWRITE_WORD_WRAPPING_WHOLE_WORD; // island enum // gen:0ffd2f003951
pub const DWRITE_WORD_WRAPPING_WRAP: DWRITE_WORD_WRAPPING = DWRITE_WORD_WRAPPING_DWRITE_WORD_WRAPPING_WRAP; // island enum // gen:920015235ceb
pub const ERROR_MORE_DATA: u32 = 234; // comctl32-rust/src/types_amd64.rs // gen:5ff56bbf1c1b
pub const ERROR_NO_MORE_ITEMS: u32 = 259; // comctl32-rust/src/types_amd64.rs // gen:71513f92eb7d
pub const ERROR_SUCCESS: u32 = 0; // comctl32-rust/src/types_amd64.rs // gen:009ee5ddd700
pub const E_NOT_SUFFICIENT_BUFFER: HRESULT = 0x8007_007Au32 as HRESULT; // dmusic-rust/src/prelude.rs // gen:7e4a2ae2e4ea
pub const FEATURE_GLOBAL: shaping_feature_flags = shaping_feature_flags_FEATURE_GLOBAL; // island enum // gen:5bd7c1e80a55
pub const FEATURE_GLOBAL_SEARCH: shaping_feature_flags = shaping_feature_flags_FEATURE_GLOBAL_SEARCH; // island enum // gen:a0256d0b4235
pub const FEATURE_HAS_FALLBACK: shaping_feature_flags = shaping_feature_flags_FEATURE_HAS_FALLBACK; // island enum // gen:59685a3296da
pub const FEATURE_MANUAL_JOINERS: shaping_feature_flags = shaping_feature_flags_FEATURE_MANUAL_JOINERS; // island enum // gen:2c9710ae7c14
pub const FEATURE_MANUAL_ZWJ: shaping_feature_flags = shaping_feature_flags_FEATURE_MANUAL_ZWJ; // island enum // gen:ab13f9ad6839
pub const FEATURE_MANUAL_ZWNJ: shaping_feature_flags = shaping_feature_flags_FEATURE_MANUAL_ZWNJ; // island enum // gen:a505ca7dac88
pub const FEATURE_NEEDS_FALLBACK: shaping_feature_flags = shaping_feature_flags_FEATURE_NEEDS_FALLBACK; // island enum // gen:4bc59e4dcf76
pub const FONTFACE_KERNING_PAIRS: font_flags = font_flags_FONTFACE_KERNING_PAIRS; // island enum // gen:2708b4d838c0
pub const FONTFACE_NO_KERNING_PAIRS: font_flags = font_flags_FONTFACE_NO_KERNING_PAIRS; // island enum // gen:0b318a4b7553
pub const FONTFACE_NO_VERTICAL_VARIANTS: font_flags = font_flags_FONTFACE_NO_VERTICAL_VARIANTS; // island enum // gen:5ceef5b5f8a8
pub const FONTFACE_VERTICAL_VARIANTS: font_flags = font_flags_FONTFACE_VERTICAL_VARIANTS; // island enum // gen:59ab8afb4e86
pub const FONT_IS_COLORED: font_flags = font_flags_FONT_IS_COLORED; // island enum // gen:b3ad5dae4fb3
pub const FONT_IS_MONOSPACED: font_flags = font_flags_FONT_IS_MONOSPACED; // island enum // gen:273a57702667
pub const FONT_IS_SYMBOL: font_flags = font_flags_FONT_IS_SYMBOL; // island enum // gen:d53d210e6842
pub const FT_Err_Ok: _bindgen_ty_4 = 0; // win32k-sys/src/bindgen_amd64.rs // gen:51d4287d2891
pub const FT_LOAD_NO_BITMAP: u32 = 8; // win32k-sys/src/bindgen_amd64.rs // gen:cf6b0aa95eb1
pub const FT_LOAD_NO_HINTING: u32 = 2; // win32k-sys/src/bindgen_amd64.rs // gen:3588ecb5a864
pub const FT_LOAD_NO_SCALE: u32 = 1; // win32k-sys/src/bindgen_amd64.rs // gen:84fcc94beaad
pub const GASP_GRIDFIT: gasp_flags = gasp_flags_GASP_GRIDFIT; // island enum // gen:87ad228bf426
pub const GASP_SYMMETRIC_GRIDFIT: gasp_flags = gasp_flags_GASP_SYMMETRIC_GRIDFIT; // island enum // gen:e382b5b00906
pub const GASP_SYMMETRIC_SMOOTHING: gasp_flags = gasp_flags_GASP_SYMMETRIC_SMOOTHING; // island enum // gen:d612720db55c
pub const GetFileExInfoStandard: _GET_FILEEX_INFO_LEVELS = _GET_FILEEX_INFO_LEVELS_GetFileExInfoStandard; // island enum // gen:4470a4df5297
pub const INT_MAX: u32 = 2147483647; // comctl32-rust/src/prelude.rs // gen:e4589e538318
pub const MONITOR_DEFAULTTOPRIMARY: u32 = 1; // cicero-rust/src/types_amd64.rs // gen:a48ff055ab8e
pub const ON: i32 = 0; // usp10-rust/src/prelude.rs // gen:689f9bb738c1
pub const OUTLINE_BEGIN_FIGURE: dwrite_outline_tags = dwrite_outline_tags_OUTLINE_BEGIN_FIGURE; // island enum // gen:ec61ff34599d
pub const OUTLINE_BEZIER: dwrite_outline_tags = dwrite_outline_tags_OUTLINE_BEZIER; // island enum // gen:67ea02e35d1e
pub const OUTLINE_END_FIGURE: dwrite_outline_tags = dwrite_outline_tags_OUTLINE_END_FIGURE; // island enum // gen:d70d4c2c39ae
pub const OUTLINE_LINE: dwrite_outline_tags = dwrite_outline_tags_OUTLINE_LINE; // island enum // gen:278e048ae482
pub const SCRIPT_JUSTIFY_BLANK: SCRIPT_JUSTIFY = SCRIPT_JUSTIFY_SCRIPT_JUSTIFY_BLANK; // island enum // gen:82c7c3637456
pub const SCRIPT_JUSTIFY_CHARACTER: SCRIPT_JUSTIFY = SCRIPT_JUSTIFY_SCRIPT_JUSTIFY_CHARACTER; // island enum // gen:87a342e4c7c8
pub const SPI_GETFONTSMOOTHINGCONTRAST: u32 = 8204; // cicero-rust/src/types_amd64.rs // gen:700004dc6060
pub const STATUS_NOT_IMPLEMENTED: NTSTATUS = 0xC0000002u32 as NTSTATUS; // kernel32-rust/src/console/history.rs // gen:865948b1e7b9
pub const STATUS_SUCCESS: i32 = 0; // diskpart-rust/src/prelude.rs // gen:21224df64823
pub const STATUS_UNSUCCESSFUL: i32 = 0xC0000001_u32 as i32; // ntdll-sys/src/constants.rs // gen:a73b40ac3926
pub const Script_Arabic: unicode_script_id = unicode_script_id_Script_Arabic; // island enum // gen:56c137ae649d
pub const Script_LastId: unicode_script_id = unicode_script_id_Script_LastId; // island enum // gen:b3d2e2d7aa45
pub const __WINE_DBCL_TRACE: __wine_debug_class = 3; // activeds-rust/src/prelude.rs // gen:845fcd2ce5ae
extern "C" {
    pub fn abs(_X: ::core::ffi::c_int) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs // gen:a913ac49f5b9
    pub fn bsearch( _Key: *const ::core::ffi::c_void, _Base: *const ::core::ffi::c_void, _NumOfElements: usize, _SizeOfElements: usize, _PtFuncCompare: ::core::option::Option< unsafe extern "C" fn( arg1: *const ::core::ffi::c_void, arg2: *const ::core::ffi::c_void, ) -> ::core::ffi::c_int, >, ) -> *mut ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:b704bd64482a
    pub fn calloc(_NumOfElements: usize, _SizeOfElements: usize) -> *mut ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:ac9fcfaa03b4
    pub fn fabs(x: f64) -> f64; // calc-rust/src/prelude.rs // gen:e1ed7df7f860
    pub fn fabsf(x: f32) -> f32; // cnt-rust/src/cabi/math.rs // gen:8d2f26542941
    pub fn free(_Memory: *mut ::core::ffi::c_void); // tftpd-rust/src/types_i386.rs // gen:129efe726342
    pub fn malloc(_Size: usize) -> *mut ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:0a85876e0f04
    pub fn qsort( _Base: *mut ::core::ffi::c_void, _NumOfElements: usize, _SizeOfElements: usize, _PtFuncCompare: ::core::option::Option< unsafe extern "C" fn( arg1: *const ::core::ffi::c_void, arg2: *const ::core::ffi::c_void, ) -> ::core::ffi::c_int, >, ); // tftpd-rust/src/types_i386.rs // gen:d097b5aa8efd
    pub fn realloc(_Memory: *mut ::core::ffi::c_void, _NewSize: usize) -> *mut ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:005a307f30f1
    pub fn ros_dbg_log( cls: ::core::ffi::c_uint, ch: *mut __wine_debug_channel, file: *const ::core::ffi::c_char, func: *const ::core::ffi::c_char, line: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ... ) -> ::core::ffi::c_int; // winegdi-rust/src/types_i386.rs // gen:3291f684b033
    pub fn strlen(_Str: *const ::core::ffi::c_char) -> usize; // tftpd-rust/src/types_i386.rs // gen:94aae5f3c72f
    pub fn strtoul( _Str: *const ::core::ffi::c_char, _EndPtr: *mut *mut ::core::ffi::c_char, _Radix: ::core::ffi::c_int, ) -> ::core::ffi::c_ulong; // tftpd-rust/src/types_i386.rs // gen:0ce1a2183eef
    pub fn wcscat(_Dest: *mut u16, _Source: *const u16) -> *mut u16; // tftpd-rust/src/types_i386.rs // gen:767b1e10ba3e
    pub fn wcschr(_Str: *const u16, _Ch: u16) -> *const u16; // tftpd-rust/src/types_i386.rs // gen:353263a15129
    pub fn wcscmp(_Str1: *const u16, _Str2: *const u16) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs // gen:2fd78daa01b3
    pub fn wcscpy(_Dest: *mut u16, _Source: *const u16) -> *mut u16; // tftpd-rust/src/types_i386.rs // gen:7dd539a8e42e
    pub fn wcslen(_Str: *const u16) -> usize; // tftpd-rust/src/types_i386.rs // gen:9965a43d4532
    pub fn wcstok_s(str: *mut u16, delim: *const u16, next_token: *mut *mut u16) -> *mut u16; // cnt-rust/src/cabi/generated.rs // gen:47906da075de
    pub fn wine_dbg_sprintf(format: *const ::core::ffi::c_char, ...) -> *const ::core::ffi::c_char; // winegdi-rust/src/types_i386.rs // gen:64f2d13938b7
}
extern "system" {
    pub fn BeginPath(hdc: HDC) -> BOOL; // aclui-rust/src/types_i386.rs // gen:61219a7950e9
    pub fn CloseFigure(hdc: HDC) -> BOOL; // aclui-rust/src/types_i386.rs // gen:12cdd96c1d97
    pub fn CloseHandle(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:4a43278b42fd
    pub fn CompareFileTime(arg1: *const FILETIME, arg2: *const FILETIME) -> LONG; // aclui-rust/src/types_i386.rs // gen:01018ee28ba8
    pub fn CreateBitmap( cx: INT, cy: INT, cPlanes: UINT, cBitsPerPel: UINT, pvBits: *const ::core::ffi::c_void, ) -> HBITMAP; // aclui-rust/src/types_i386.rs // gen:814d2f0e94bc
    pub fn CreateCompatibleDC(hdc: HDC) -> HDC; // aclui-rust/src/types_i386.rs // gen:791328af02e4
    pub fn CreateDIBSection( hdc: HDC, pbmi: *const BITMAPINFO, usage: UINT, ppvBits: *mut *mut ::core::ffi::c_void, hSection: HANDLE, offset: DWORD, ) -> HBITMAP; // aclui-rust/src/types_i386.rs // gen:f98efd08b26f
    pub fn CreateFileMappingW( arg1: HANDLE, arg2: LPSECURITY_ATTRIBUTES, arg3: DWORD, arg4: DWORD, arg5: DWORD, arg6: LPCWSTR, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:8dbb86e9775c
    pub fn CreateFileW( arg1: LPCWSTR, arg2: DWORD, arg3: DWORD, arg4: LPSECURITY_ATTRIBUTES, arg5: DWORD, arg6: DWORD, arg7: HANDLE, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:90b2fdf62411
    pub fn CreateSolidBrush(arg1: COLORREF) -> HBRUSH; // aclui-rust/src/types_i386.rs // gen:d5d302ae374f
    pub fn DeleteCriticalSection(arg1: PCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:7893eb6ab4e4
    pub fn DeleteDC(arg1: HDC) -> BOOL; // aclui-rust/src/types_i386.rs // gen:879520c6bc24
    pub fn DeleteObject(arg1: HGDIOBJ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:000f9d795415
    pub fn DisableThreadLibraryCalls(arg1: HMODULE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:111127023c7f
    pub fn EndPath(arg1: HDC) -> BOOL; // aclui-rust/src/types_i386.rs // gen:0239ee32e9ba
    pub fn EnterCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:b4d73724c7aa
    pub fn FillPath(arg1: HDC) -> BOOL; // aclui-rust/src/types_i386.rs // gen:4b84f3e9f7c6
    pub fn GetACP() -> UINT; // desk-rust/src/types_i386.rs // gen:5a3b24df4650
    pub fn GetDeviceCaps(arg1: HDC, arg2: ::core::ffi::c_int) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:6d490a0cfd9b
    pub fn GetFileAttributesExW( lpFileName: LPCWSTR, fInfoLevelId: GET_FILEEX_INFO_LEVELS, lpFileInformation: PVOID, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:f06b429de098
    pub fn GetFileSizeEx(arg1: HANDLE, arg2: PLARGE_INTEGER) -> BOOL; // aclui-rust/src/types_i386.rs // gen:42db974baa0e
    pub fn GetFontFileData(uFileCollectionID: u32, uFileIndex: u32, pullFileOffset: UINT64, pvBuf: PVOID, cjBuf: SIZE_T,) -> BOOL; // gdi32-rust/src/misc/misc.rs // gen:b68f07ac8dbc
    pub fn GetFontFileInfo(uFileCollectionID: u32, uFileIndex: u32, pffi: *mut crate::dwrite::gdiinterop::font_fileinfo, cjSize: SIZE_T, pcjActualSize: PSIZE_T,) -> BOOL; // gdi32-rust/src/misc/misc.rs // gen:f95393e6550f
    pub fn GetFontRealizationInfo(hdc: HDC, info: *mut crate::dwrite::gdiinterop::font_realization_info) -> BOOL; // gdi32-rust/src/misc/misc.rs // gen:5975988f4f14
    pub fn GetLocaleInfoEx( lpLocaleName: LPCWSTR, LCType: LCTYPE, lpLCData: LPWSTR, cchData: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:de575706e5ab
    pub fn GetStringTypeW( dwInfoType: DWORD, lpSrcStr: LPCWSTR, cchSrc: ::core::ffi::c_int, lpCharType: LPWORD, ) -> BOOL; // desk-rust/src/types_i386.rs // gen:28898547624c
    pub fn GetSystemDefaultLocaleName( lpLocaleName: LPWSTR, cchLocaleName: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // devmgr-rust/src/types_i386.rs // gen:cf8de0d0e1f1
    pub fn GetWindowsDirectoryW(arg1: LPWSTR, arg2: UINT) -> UINT; // aclui-rust/src/types_i386.rs // gen:6b988ffe950e
    pub fn InitOnceExecuteOnce( InitOnce: PINIT_ONCE, InitFn: PINIT_ONCE_FN, Parameter: PVOID, Context: *mut LPVOID, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:83c0e9b23bf1
    pub fn InitializeCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:4cc9a88dd118
    pub fn InitializeCriticalSectionEx( lpCriticalSection: LPCRITICAL_SECTION, dwSpinCount: u32, Flags: u32, ) -> BOOL; // msvcrt-sys/src/bindgen_i386.rs // gen:90fdae6c8e87
    pub fn IntersectRect(arg1: LPRECT, arg2: LPCRECT, arg3: LPCRECT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:63e50b34f63a
    pub fn IsRectEmpty(arg1: LPCRECT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:56044909b2d0
    pub fn IsValidLocaleName(lpLocaleName: LPCWSTR) -> BOOL; // desk-rust/src/types_i386.rs // gen:0a789ec31f9a
    pub fn LCIDToLocaleName( Locale: LCID, lpName: LPWSTR, cchName: ::core::ffi::c_int, dwFlags: DWORD, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:379638a2d066
    pub fn LeaveCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:d32c25758174
    pub fn LineTo(arg1: HDC, arg2: ::core::ffi::c_int, arg3: ::core::ffi::c_int) -> BOOL; // aclui-rust/src/types_i386.rs // gen:2ca41db96a19
    pub fn MapViewOfFile( arg1: HANDLE, arg2: DWORD, arg3: DWORD, arg4: DWORD, arg5: SIZE_T, ) -> PVOID; // aclui-rust/src/types_i386.rs // gen:dbd1b9e35493
    pub fn MonitorFromPoint(arg1: POINT, arg2: DWORD) -> HMONITOR; // aclui-rust/src/types_i386.rs // gen:b8e09c1b6f66
    pub fn MoveToEx( arg1: HDC, arg2: ::core::ffi::c_int, arg3: ::core::ffi::c_int, arg4: LPPOINT, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:efb447b179a8
    pub fn MultiByteToWideChar( arg1: UINT, arg2: DWORD, arg3: LPCSTR, arg4: ::core::ffi::c_int, arg5: LPWSTR, arg6: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:364345b52ec2
    pub fn OffsetRect(arg1: LPRECT, arg2: ::core::ffi::c_int, arg3: ::core::ffi::c_int) -> BOOL; // aclui-rust/src/types_i386.rs // gen:268f21e4edae
    pub fn PolyBezierTo(hdc: HDC, apt: *const POINT, cpt: DWORD) -> BOOL; // aclui-rust/src/types_i386.rs // gen:1c32b6c2c05d
    pub fn RegCloseKey(hKey: HKEY) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:d83c13224bef
    pub fn RegEnumValueW( hKey: HKEY, dwIndex: DWORD, lpValueName: LPWSTR, lpcchValueName: LPDWORD, lpReserved: LPDWORD, lpType: LPDWORD, lpData: LPBYTE, lpcbData: LPDWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:9e72c4863aed
    pub fn RegOpenKeyA(arg1: HKEY, arg2: LPCSTR, arg3: PHKEY) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:86e841a4c587
    pub fn RegOpenKeyExW( arg1: HKEY, arg2: LPCWSTR, arg3: DWORD, arg4: REGSAM, arg5: PHKEY, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:a5045db5aff0
    pub fn RegQueryInfoKeyW( hKey: HKEY, lpClass: LPWSTR, lpcchClass: LPDWORD, lpReserved: LPDWORD, lpcSubKeys: LPDWORD, lpcbMaxSubKeyLen: LPDWORD, lpcbMaxClassLen: LPDWORD, lpcValues: LPDWORD, lpcbMaxValueNameLen: LPDWORD, lpcbMaxValueLen: LPDWORD, lpcbSecurityDescriptor: LPDWORD, lpftLastWriteTime: PFILETIME, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:39a7cbd12206
    pub fn SelectObject(arg1: HDC, arg2: HGDIOBJ) -> HGDIOBJ; // aclui-rust/src/types_i386.rs // gen:6f8d653c63e8
    pub fn SetGraphicsMode(arg1: HDC, arg2: ::core::ffi::c_int) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:7cb67767f1e0
    pub fn SetPolyFillMode(arg1: HDC, arg2: ::core::ffi::c_int) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:287abb5f32e9
    pub fn SetRect( arg1: LPRECT, arg2: ::core::ffi::c_int, arg3: ::core::ffi::c_int, arg4: ::core::ffi::c_int, arg5: ::core::ffi::c_int, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:9d720f054480
    pub fn SetRectEmpty(arg1: LPRECT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:24dd6a6e6d13
    pub fn SetWorldTransform(arg1: HDC, arg2: *const XFORM) -> BOOL; // aclui-rust/src/types_i386.rs // gen:56b977cd6c0e
    pub fn SystemParametersInfoW( uiAction: UINT, uiParam: UINT, pvParam: PVOID, fWinIni: UINT, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:4749b0b0b1c0
    pub fn UnionRect(arg1: LPRECT, arg2: LPCRECT, arg3: LPCRECT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:d9b27af9f601
    pub fn UnmapViewOfFile(arg1: LPCVOID) -> BOOL; // aclui-rust/src/types_i386.rs // gen:80b0457f5c41
    pub fn lstrcpynW(arg1: LPWSTR, arg2: LPCWSTR, arg3: ::core::ffi::c_int) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:0abd4a9770ae
}
// ==== end port resolve ====

// ==== port resolve: cross-TU definitions (generated) ====
pub use crate::dwrite::main::IID_IDWriteFontCollection;
pub use crate::dwrite::main::IID_IDWriteFontCollection1;
pub use crate::dwrite::main::IID_IDWriteFontCollection2;
pub use crate::dwrite::main::IID_IDWriteFontCollection3;
pub use crate::dwrite::main::IID_IDWriteFontFace;
pub use crate::dwrite::main::IID_IDWriteFontSet;
pub use crate::dwrite::main::IID_IDWriteFontSet1;
pub use crate::dwrite::main::IID_IDWriteFontSet2;
pub use crate::dwrite::main::IID_IDWriteRenderingParams2;
pub use crate::dwrite::main::IID_IDWriteRenderingParams3;
pub use crate::dwrite::main::IID_IDWriteTextFormat;
pub use crate::dwrite::main::IID_IDWriteTextFormat3;
pub use crate::dwrite::freetype::__wine_unix_call_funcs;
pub use crate::dwrite::freetype::__wine_unix_call_wow64_funcs;
pub use crate::dwrite::main::add_localizedstring;
pub use crate::dwrite::arabic::arabic_shaper;
pub use crate::dwrite::bidi::bidi_computelevels;
pub use crate::dwrite::main::clone_localizedstrings;
pub use crate::dwrite::main::compute_glyph_origins;
pub use crate::dwrite::freetype::create_font_object;
pub use crate::dwrite::main::create_localizedstrings;
pub use crate::dwrite::shape::create_scriptshaping_cache;
pub use crate::dwrite::main::create_system_fontset;
pub use crate::dwrite::opentype::dwrite_cmap_init;
pub use crate::dwrite::opentype::dwrite_cmap_release;
pub use crate::dwrite::font::dwrite_fontset_entry;
pub use crate::dwrite::main::factory_cache_fontface;
pub use crate::dwrite::main::factory_detach_fontcollection;
pub use crate::dwrite::main::factory_detach_gdiinterop;
pub use crate::dwrite::main::factory_get_cached_fontface;
pub use crate::dwrite::main::factory_lock;
pub use crate::dwrite::main::factory_unlock;
pub use crate::dwrite::font::fontface_get_scaled_design_advance;
pub use crate::dwrite::font::fontface_get_shaping_cache;
pub use crate::dwrite::freetype::get_glyph_bitmap;
pub use crate::dwrite::freetype::get_glyph_count;
pub use crate::dwrite::freetype::get_glyph_outline;
pub use crate::dwrite::opentype::is_face_type_supported;
pub use crate::dwrite::main::localizedstrings_contains;
pub use crate::dwrite::opentype::opentype_analyze_container_type;
pub use crate::dwrite::opentype::opentype_analyze_font;
pub use crate::dwrite::opentype::opentype_cmap_get_glyph;
pub use crate::dwrite::opentype::opentype_cmap_get_unicode_ranges;
pub use crate::dwrite::opentype::opentype_colr_next_glyph;
pub use crate::dwrite::opentype::opentype_get_colr_glyph;
pub use crate::dwrite::opentype::opentype_get_cpal_entries;
pub use crate::dwrite::opentype::opentype_get_cpal_palettecount;
pub use crate::dwrite::opentype::opentype_get_cpal_paletteentrycount;
pub use crate::dwrite::opentype::opentype_get_font_facename;
pub use crate::dwrite::opentype::opentype_get_font_familyname;
pub use crate::dwrite::opentype::opentype_get_font_info_strings;
pub use crate::dwrite::opentype::opentype_get_font_metrics;
pub use crate::dwrite::opentype::opentype_get_font_properties;
pub use crate::dwrite::opentype::opentype_get_font_typo_metrics;
pub use crate::dwrite::opentype::opentype_get_font_var_axis;
pub use crate::dwrite::opentype::opentype_get_gasp_flags;
pub use crate::dwrite::opentype::opentype_get_glyph_image_formats;
pub use crate::dwrite::opentype::opentype_get_kerning_pairs;
pub use crate::dwrite::opentype::opentype_get_vdmx_size;
pub use crate::dwrite::opentype::opentype_get_vertical_glyph_variants;
pub use crate::dwrite::opentype::opentype_has_kerning_pairs;
pub use crate::dwrite::opentype::opentype_has_vertical_variants;
pub use crate::dwrite::opentype::opentype_is_whitespace;
pub use crate::dwrite::opentype::opentype_layout_unsafe_to_break;
pub use crate::dwrite::opentype::opentype_try_get_font_table;
pub use crate::dwrite::freetype::release_font_object;
pub use crate::dwrite::shape::release_scriptshaping_cache;
pub use crate::dwrite::main::set_en_localizedstring;
pub use crate::dwrite::shape::shape_add_feature_full;
pub use crate::dwrite::shape::shape_check_typographic_feature;
pub use crate::dwrite::shape::shape_enable_feature;
pub use crate::dwrite::opentype::shape_get_feature_1_mask;
pub use crate::dwrite::shape::shape_get_glyphs;
pub use crate::dwrite::shape::shape_get_positions;
pub use crate::dwrite::shape::shape_get_typographic_features;
pub use crate::dwrite::shape::shape_start_next_stage;
pub use crate::dwrite::font::unsafe_impl_from_IDWriteFontFace;
// ==== end cross-TU definitions ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, RtlUnicodeStringPrintf, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbLengthW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfExW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};
pub use conutils_h::{AnsiText, Binary, CON_STREAM, CON_STREAM_MODE, CON_WRITE_FUNC, ConInitStdStreams, ConInitStdStreamsAndMode, ConMsgPrintf, ConMsgPuts, ConPrintf, ConPrintfV, ConPuts, ConResMsgPrintf, ConResMsgPrintfEx, ConResPrintf, ConResPrintfEx, ConResPrintfV, ConResPuts, ConResPutsEx, ConSetThreadUILanguage, ConStdStreamsSetCacheCodePage, ConStreamGetOSHandle, ConStreamInit, ConStreamInitEx, ConStreamSetCacheCodePage, ConStreamSetMode, ConStreamSetOSHandle, ConStreamWrite, ConWrite, INVALID_CP, K32LoadStringW, PCON_STREAM, StdErr, StdIn, StdOut, UTF16Text, UTF8Text, WideText, csStdErr, csStdIn, csStdOut};
pub use winelist_rust::{list_add_after, list_add_before, list_add_head, list_add_tail, list_count, list_empty, list_head, list_init, list_move_head, list_move_tail, list_next, list_prev, list_remove, list_tail};

// ==== port facts: constants evaluated by clang from the C headers (generated -- `rustconv port resolve`) ====
pub const E_NOT_VALID_STATE: HRESULT = 0x8007139F_u32 as HRESULT; // clang, font.c
pub const FT_GLYPH_BBOX_PIXELS: i32 = 3; // clang, freetype.c
pub const FT_GLYPH_FORMAT_BITMAP: i32 = 0x62697473; // clang, freetype.c
pub const FT_GLYPH_FORMAT_OUTLINE: i32 = 0x6F75746C; // clang, freetype.c
pub const FT_PIXEL_MODE_GRAY: i32 = 2; // clang, freetype.c
pub const FT_PIXEL_MODE_MONO: i32 = 1; // clang, freetype.c
pub const INIT: i32 = 6; // clang, arabic.c
pub const MS_GPOS_TAG: UINT32 = 0x534F5047; // clang, opentype.c
pub const MS_GSUB_TAG: UINT32 = 0x42555347; // clang, opentype.c
pub const NONE: i32 = 7; // clang, arabic.c
// ==== end port facts ====

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// BreakConditionLocation: c2rust, analyzer.c
pub type BreakConditionLocation = ::core::ffi::c_uint;
// FT_BBox: c2rust, freetype.c
pub type FT_BBox = FT_BBox_;
// FT_Bitmap: c2rust, freetype.c
pub type FT_Bitmap = FT_Bitmap_;
// FT_BitmapGlyph: c2rust, freetype.c
pub type FT_BitmapGlyph = *mut FT_BitmapGlyphRec_;
// FT_Error: c2rust, freetype.c
pub type FT_Error = ::core::ffi::c_int;
// FT_Face: c2rust, freetype.c
pub type FT_Face = *mut FT_FaceRec_;
// FT_Glyph: c2rust, freetype.c
pub type FT_Glyph = *mut FT_GlyphRec_;
// FT_Glyph_Metrics: c2rust, freetype.c
pub type FT_Glyph_Metrics = FT_Glyph_Metrics_;
// FT_Int: c2rust, freetype.c
pub type FT_Int = ::core::ffi::c_int;
// FT_Library: c2rust, freetype.c
pub type FT_Library = *mut FT_LibraryRec_;
// FT_Matrix: c2rust, freetype.c
pub type FT_Matrix = FT_Matrix_;
// FT_Outline: c2rust, freetype.c
pub type FT_Outline = FT_Outline_;
// FT_OutlineGlyph: c2rust, freetype.c
pub type FT_OutlineGlyph = *mut FT_OutlineGlyphRec_;
// FT_Outline_Funcs: c2rust, freetype.c
pub type FT_Outline_Funcs = FT_Outline_Funcs_;
// FT_Pos: c2rust, freetype.c
pub type FT_Pos = ::core::ffi::c_long;
// FT_Size: c2rust, freetype.c
pub type FT_Size = *mut FT_SizeRec_;
// FT_UInt: c2rust, freetype.c
pub type FT_UInt = ::core::ffi::c_uint;
// FT_Vector: c2rust, freetype.c
pub type FT_Vector = FT_Vector_;
// OPENTYPE_PLATFORM_ID: c2rust, opentype.c
pub type OPENTYPE_PLATFORM_ID = ::core::ffi::c_uint;
// OPENTYPE_STRING_ID: c2rust, opentype.c
pub type OPENTYPE_STRING_ID = ::core::ffi::c_uint;
// arabic_shaping_action: c2rust, arabic.c
pub type arabic_shaping_action = ::core::ffi::c_uint;
// attach_type: c2rust, opentype.c
pub type attach_type = ::core::ffi::c_uint;
// fontfile_enum: c2rust, font.c
#[derive(Copy, Clone)]
#[repr(C)]
pub struct fontfile_enum {
    pub entry: list,
    pub file: *mut IDWriteFontFile,
}
// iterator_match: c2rust, opentype.c
pub type iterator_match = ::core::ffi::c_uint;
// layout_range_attr_kind: c2rust, layout.c
pub type layout_range_attr_kind = ::core::ffi::c_uint;
// layout_range_kind: c2rust, layout.c
pub type layout_range_kind = ::core::ffi::c_uint;
// layout_run_kind: c2rust, layout.c
pub type layout_run_kind = ::core::ffi::c_uint;
// ==== end port local types ====

// ==== port externs: C functions declared outside the island -- c2rust signature, clang calling convention (generated -- `rustconv port resolve`) ====
extern "C" {
    pub fn FT_Activate_Size(size: FT_Size) -> FT_Error; // freetype.c
    pub fn FT_Done_Face(face: FT_Face) -> FT_Error; // freetype.c
    pub fn FT_Done_FreeType(library_0: FT_Library) -> FT_Error; // freetype.c
    pub fn FT_Done_Glyph(glyph: FT_Glyph); // freetype.c
    pub fn FT_Done_Size(size: FT_Size) -> FT_Error; // freetype.c
    pub fn FT_Get_Glyph(slot: FT_GlyphSlot, aglyph: *mut FT_Glyph) -> FT_Error; // freetype.c
    pub fn FT_Glyph_Get_CBox(glyph: FT_Glyph, bbox_mode: FT_UInt, acbox: *mut FT_BBox); // freetype.c
    pub fn FT_Glyph_Transform(
        glyph: FT_Glyph,
        matrix: *const FT_Matrix,
        delta: *const FT_Vector,
    ) -> FT_Error; // freetype.c
    pub fn FT_Init_FreeType(alibrary: *mut FT_Library) -> FT_Error; // freetype.c
    pub fn FT_Library_Version(
        library_0: FT_Library,
        amajor: *mut FT_Int,
        aminor: *mut FT_Int,
        apatch: *mut FT_Int,
    ); // freetype.c
    pub fn FT_Load_Glyph(face: FT_Face, glyph_index: FT_UInt, load_flags: FT_Int32) -> FT_Error; // freetype.c
    pub fn FT_Matrix_Multiply(a: *const FT_Matrix, b: *mut FT_Matrix); // freetype.c
    pub fn FT_MulDiv(a: FT_Long, b: FT_Long, c: FT_Long) -> FT_Long; // freetype.c
    pub fn FT_New_Memory_Face(
        library_0: FT_Library,
        file_base: *const FT_Byte,
        file_size: FT_Long,
        face_index: FT_Long,
        aface: *mut FT_Face,
    ) -> FT_Error; // freetype.c
    pub fn FT_New_Size(face: FT_Face, size: *mut FT_Size) -> FT_Error; // freetype.c
    pub fn FT_Outline_Copy(source: *const FT_Outline, target: *mut FT_Outline) -> FT_Error; // freetype.c
    pub fn FT_Outline_Decompose(
        outline: *mut FT_Outline,
        func_interface: *const FT_Outline_Funcs,
        user: *mut ::core::ffi::c_void,
    ) -> FT_Error; // freetype.c
    pub fn FT_Outline_Done(library_0: FT_Library, outline: *mut FT_Outline) -> FT_Error; // freetype.c
    pub fn FT_Outline_EmboldenXY(
        outline: *mut FT_Outline,
        xstrength: FT_Pos,
        ystrength: FT_Pos,
    ) -> FT_Error; // freetype.c
    pub fn FT_Outline_Get_Bitmap(
        library_0: FT_Library,
        outline: *mut FT_Outline,
        abitmap: *const FT_Bitmap,
    ) -> FT_Error; // freetype.c
    pub fn FT_Outline_New(
        library_0: FT_Library,
        numPoints: FT_UInt,
        numContours: FT_Int,
        anoutline: *mut FT_Outline,
    ) -> FT_Error; // freetype.c
    pub fn FT_Outline_Transform(outline: *const FT_Outline, matrix: *const FT_Matrix); // freetype.c
    pub fn FT_Outline_Translate(outline: *const FT_Outline, xOffset: FT_Pos, yOffset: FT_Pos); // freetype.c
    pub fn FT_Set_Pixel_Sizes(face: FT_Face, pixel_width: FT_UInt, pixel_height: FT_UInt) -> FT_Error; // freetype.c
    pub fn _wcsdup(_Str: *const u16) -> *mut u16; // tftpd-rust/src/types_i386.rs
    pub fn _wcsicmp(_Str1: *const u16, _Str2: *const u16) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs
    pub fn _wcslwr(_String: *mut u16) -> *mut u16; // tftpd-rust/src/types_i386.rs
    pub fn _wcsnicmp(_Str1: *const u16, _Str2: *const u16, _MaxCount: usize) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs
}
pub use crate::prelude::_wcsdup as wcsdup; // sdk alias
pub use crate::prelude::_wcsicmp as wcsicmp; // sdk alias
pub use crate::prelude::_wcslwr as wcslwr; // sdk alias
pub use crate::prelude::_wcsnicmp as wcsnicmp; // sdk alias
// ==== end port externs ====

// ==== port resolve: wine debug channels (generated) ====
pub type __wine_debug_class = ::core::ffi::c_int; // enum, wine/debug.h
#[repr(C)]
pub struct __wine_debug_channel { // wine/debug.h
    pub flags: ::core::ffi::c_uchar,
    pub name: [::core::ffi::c_char; 15],
}
pub static mut __wine_dbch_dwrite: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x64\x77\x72\x69\x74\x65\x00\x00\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch_bidi: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x62\x69\x64\x69\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch_dwrite_file: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x64\x77\x72\x69\x74\x65\x5f\x66\x69\x6c\x65\x00\x00\x00\x00") },
};
pub static mut __wine_dbch___default: *mut __wine_debug_channel =
    unsafe { &raw mut __wine_dbch_dwrite };
// ==== end wine debug channels ====

// ==== port resolve: INITGUID storage (generated) ====
#[no_mangle]
pub static IID_ID2D1SimplifiedGeometrySink: GUID = GUID { Data1: 0x2cd9069e, Data2: 0x12e2, Data3: 0x11dc, Data4: [0x9f, 0xed, 0x00, 0x11, 0x43, 0xa0, 0x55, 0xf9] };
#[no_mangle]
pub static IID_IDWriteBitmapRenderTarget: GUID = GUID { Data1: 0x5e5a32a3, Data2: 0x8dff, Data3: 0x4773, Data4: [0x9f, 0xf6, 0x06, 0x96, 0xea, 0xb7, 0x72, 0x67] };
#[no_mangle]
pub static IID_IDWriteBitmapRenderTarget1: GUID = GUID { Data1: 0x791e8298, Data2: 0x3ef3, Data3: 0x4230, Data4: [0x98, 0x80, 0xc9, 0xbd, 0xec, 0xc4, 0x20, 0x64] };
#[no_mangle]
pub static IID_IDWriteColorGlyphRunEnumerator: GUID = GUID { Data1: 0xd31fbe17, Data2: 0xf157, Data3: 0x41a2, Data4: [0x8d, 0x24, 0xcb, 0x77, 0x9e, 0x05, 0x60, 0xe8] };
#[no_mangle]
pub static IID_IDWriteColorGlyphRunEnumerator1: GUID = GUID { Data1: 0x7c5f86da, Data2: 0xc7a1, Data3: 0x4f05, Data4: [0xb8, 0xe1, 0x55, 0xa1, 0x79, 0xfe, 0x5a, 0x35] };
#[no_mangle]
pub static IID_IDWriteFont: GUID = GUID { Data1: 0xacd16696, Data2: 0x8c14, Data3: 0x4f5d, Data4: [0x87, 0x7e, 0xfe, 0x3f, 0xc1, 0xd3, 0x27, 0x37] };
#[no_mangle]
pub static IID_IDWriteFont1: GUID = GUID { Data1: 0xacd16696, Data2: 0x8c14, Data3: 0x4f5d, Data4: [0x87, 0x7e, 0xfe, 0x3f, 0xc1, 0xd3, 0x27, 0x38] };
#[no_mangle]
pub static IID_IDWriteFont2: GUID = GUID { Data1: 0x29748ed6, Data2: 0x8c9c, Data3: 0x4a6a, Data4: [0xbe, 0x0b, 0xd9, 0x12, 0xe8, 0x53, 0x89, 0x44] };
#[no_mangle]
pub static IID_IDWriteFont3: GUID = GUID { Data1: 0x29748ed6, Data2: 0x8c9c, Data3: 0x4a6a, Data4: [0xbe, 0x0b, 0xd9, 0x12, 0xe8, 0x53, 0x89, 0x44] };
#[no_mangle]
pub static IID_IDWriteFontFace1: GUID = GUID { Data1: 0xa71efdb4, Data2: 0x9fdb, Data3: 0x4838, Data4: [0xad, 0x90, 0xcf, 0xc3, 0xbe, 0x8c, 0x3d, 0xaf] };
#[no_mangle]
pub static IID_IDWriteFontFace2: GUID = GUID { Data1: 0xd8b768ff, Data2: 0x64bc, Data3: 0x4e66, Data4: [0x98, 0x2b, 0xec, 0x8e, 0x87, 0xf6, 0x93, 0xf7] };
#[no_mangle]
pub static IID_IDWriteFontFace3: GUID = GUID { Data1: 0xd37d7598, Data2: 0x09be, Data3: 0x4222, Data4: [0xa2, 0x36, 0x20, 0x81, 0x34, 0x1c, 0xc1, 0xf2] };
#[no_mangle]
pub static IID_IDWriteFontFace4: GUID = GUID { Data1: 0x27f2a904, Data2: 0x4eb8, Data3: 0x441d, Data4: [0x96, 0x78, 0x05, 0x63, 0xf5, 0x3e, 0x3e, 0x2f] };
#[no_mangle]
pub static IID_IDWriteFontFace5: GUID = GUID { Data1: 0x98eff3a5, Data2: 0xb667, Data3: 0x479a, Data4: [0xb1, 0x45, 0xe2, 0xfa, 0x5b, 0x9f, 0xdc, 0x29] };
#[no_mangle]
pub static IID_IDWriteFontFaceReference: GUID = GUID { Data1: 0x5e7fa7ca, Data2: 0xdde3, Data3: 0x424c, Data4: [0x89, 0xf0, 0x9f, 0xcd, 0x6f, 0xed, 0x58, 0xcd] };
#[no_mangle]
pub static IID_IDWriteFontFaceReference1: GUID = GUID { Data1: 0xc081fe77, Data2: 0x2fd1, Data3: 0x41ac, Data4: [0xa5, 0xa3, 0x34, 0x98, 0x3c, 0x4b, 0xa6, 0x1a] };
#[no_mangle]
pub static IID_IDWriteFontFallback: GUID = GUID { Data1: 0xefa008f9, Data2: 0xf7a1, Data3: 0x48bf, Data4: [0xb0, 0x5c, 0xf2, 0x24, 0x71, 0x3c, 0xc0, 0xff] };
#[no_mangle]
pub static IID_IDWriteFontFallback1: GUID = GUID { Data1: 0x2397599d, Data2: 0xdd0d, Data3: 0x4681, Data4: [0xbd, 0x6a, 0xf4, 0xf3, 0x1e, 0xaa, 0xde, 0x77] };
#[no_mangle]
pub static IID_IDWriteFontFallbackBuilder: GUID = GUID { Data1: 0xfd882d06, Data2: 0x8aba, Data3: 0x4fb8, Data4: [0xb8, 0x49, 0x8b, 0xe8, 0xb7, 0x3e, 0x14, 0xde] };
#[no_mangle]
pub static IID_IDWriteFontFamily: GUID = GUID { Data1: 0xda20d8ef, Data2: 0x812a, Data3: 0x4c43, Data4: [0x98, 0x02, 0x62, 0xec, 0x4a, 0xbd, 0x7a, 0xdd] };
#[no_mangle]
pub static IID_IDWriteFontFamily1: GUID = GUID { Data1: 0xda20d8ef, Data2: 0x812a, Data3: 0x4c43, Data4: [0x98, 0x02, 0x62, 0xec, 0x4a, 0xbd, 0x7a, 0xdf] };
#[no_mangle]
pub static IID_IDWriteFontFamily2: GUID = GUID { Data1: 0x3ed49e77, Data2: 0xa398, Data3: 0x4261, Data4: [0xb9, 0xcf, 0xc1, 0x26, 0xc2, 0x13, 0x1e, 0xf3] };
#[no_mangle]
pub static IID_IDWriteFontFile: GUID = GUID { Data1: 0x739d886a, Data2: 0xcef5, Data3: 0x47dc, Data4: [0x87, 0x69, 0x1a, 0x8b, 0x41, 0xbe, 0xbb, 0xb0] };
#[no_mangle]
pub static IID_IDWriteFontFileLoader: GUID = GUID { Data1: 0x727cad4e, Data2: 0xd6af, Data3: 0x4c9e, Data4: [0x8a, 0x08, 0xd6, 0x95, 0xb1, 0x1c, 0xaa, 0x49] };
#[no_mangle]
pub static IID_IDWriteFontFileStream: GUID = GUID { Data1: 0x6d4865fe, Data2: 0x0ab8, Data3: 0x4d91, Data4: [0x8f, 0x62, 0x5d, 0xd6, 0xbe, 0x34, 0xa3, 0xe0] };
#[no_mangle]
pub static IID_IDWriteFontList: GUID = GUID { Data1: 0x1a0d8438, Data2: 0x1d97, Data3: 0x4ec1, Data4: [0xae, 0xf9, 0xa2, 0xfb, 0x86, 0xed, 0x6a, 0xcb] };
#[no_mangle]
pub static IID_IDWriteFontList1: GUID = GUID { Data1: 0xda20d8ef, Data2: 0x812a, Data3: 0x4c43, Data4: [0x98, 0x02, 0x62, 0xec, 0x4a, 0xbd, 0x7a, 0xde] };
#[no_mangle]
pub static IID_IDWriteFontList2: GUID = GUID { Data1: 0xc0763a34, Data2: 0x77af, Data3: 0x445a, Data4: [0xb7, 0x35, 0x08, 0xc3, 0x7b, 0x0a, 0x5b, 0xf5] };
#[no_mangle]
pub static IID_IDWriteFontResource: GUID = GUID { Data1: 0x1f803a76, Data2: 0x6871, Data3: 0x48e8, Data4: [0x98, 0x7f, 0xb9, 0x75, 0x55, 0x1c, 0x50, 0xf2] };
#[no_mangle]
pub static IID_IDWriteFontSet3: GUID = GUID { Data1: 0x7c073ef2, Data2: 0xa7f4, Data3: 0x4045, Data4: [0x8c, 0x32, 0x8a, 0xb8, 0xae, 0x64, 0x0f, 0x90] };
#[no_mangle]
pub static IID_IDWriteFontSetBuilder: GUID = GUID { Data1: 0x2f642afe, Data2: 0x9c68, Data3: 0x4f40, Data4: [0xb8, 0xbe, 0x45, 0x74, 0x01, 0xaf, 0xcb, 0x3d] };
#[no_mangle]
pub static IID_IDWriteFontSetBuilder1: GUID = GUID { Data1: 0x3ff7715f, Data2: 0x3cdc, Data3: 0x4dc6, Data4: [0x9b, 0x72, 0xec, 0x56, 0x21, 0xdc, 0xca, 0xfd] };
#[no_mangle]
pub static IID_IDWriteFontSetBuilder2: GUID = GUID { Data1: 0xee5ba612, Data2: 0xb131, Data3: 0x463c, Data4: [0x8f, 0x4f, 0x31, 0x89, 0xb9, 0x40, 0x1e, 0x45] };
#[no_mangle]
pub static IID_IDWriteGdiInterop: GUID = GUID { Data1: 0x1edd9491, Data2: 0x9853, Data3: 0x4299, Data4: [0x89, 0x8f, 0x64, 0x32, 0x98, 0x3b, 0x6f, 0x3a] };
#[no_mangle]
pub static IID_IDWriteGdiInterop1: GUID = GUID { Data1: 0x4556be70, Data2: 0x3abd, Data3: 0x4f70, Data4: [0x90, 0xbe, 0x42, 0x17, 0x80, 0xa6, 0xf5, 0x15] };
#[no_mangle]
pub static IID_IDWriteGlyphRunAnalysis: GUID = GUID { Data1: 0x7d97dbf7, Data2: 0xe085, Data3: 0x42d4, Data4: [0x81, 0xe3, 0x6a, 0x88, 0x3b, 0xde, 0xd1, 0x18] };
#[no_mangle]
pub static IID_IDWriteInMemoryFontFileLoader: GUID = GUID { Data1: 0xdc102f47, Data2: 0xa12d, Data3: 0x4b1c, Data4: [0x82, 0x2d, 0x9e, 0x11, 0x7e, 0x33, 0x04, 0x3f] };
#[no_mangle]
pub static IID_IDWriteInlineObject: GUID = GUID { Data1: 0x8339fde3, Data2: 0x106f, Data3: 0x47ab, Data4: [0x83, 0x73, 0x1c, 0x62, 0x95, 0xeb, 0x10, 0xb3] };
#[no_mangle]
pub static IID_IDWriteLocalFontFileLoader: GUID = GUID { Data1: 0xb2d9f3ec, Data2: 0xc9fe, Data3: 0x4a11, Data4: [0xa2, 0xec, 0xd8, 0x62, 0x08, 0xf7, 0xc0, 0xa2] };
#[no_mangle]
pub static IID_IDWriteNumberSubstitution: GUID = GUID { Data1: 0x14885cc9, Data2: 0xbab0, Data3: 0x4f90, Data4: [0xb6, 0xed, 0x5c, 0x36, 0x6a, 0x2c, 0xd0, 0x3d] };
#[no_mangle]
pub static IID_IDWriteTextAnalysisSink: GUID = GUID { Data1: 0x5810cd44, Data2: 0x0ca0, Data3: 0x4701, Data4: [0xb3, 0xfa, 0xbe, 0xc5, 0x18, 0x2a, 0xe4, 0xf6] };
#[no_mangle]
pub static IID_IDWriteTextAnalysisSink1: GUID = GUID { Data1: 0xb0d941a0, Data2: 0x85e7, Data3: 0x4d8b, Data4: [0x9f, 0xd3, 0x5c, 0xed, 0x99, 0x34, 0x48, 0x2a] };
#[no_mangle]
pub static IID_IDWriteTextAnalysisSource: GUID = GUID { Data1: 0x688e1a58, Data2: 0x5094, Data3: 0x47c8, Data4: [0xad, 0xc8, 0xfb, 0xce, 0xa6, 0x0a, 0xe9, 0x2b] };
#[no_mangle]
pub static IID_IDWriteTextAnalysisSource1: GUID = GUID { Data1: 0x639cfad8, Data2: 0x0fb4, Data3: 0x4b21, Data4: [0xa5, 0x8a, 0x06, 0x79, 0x20, 0x12, 0x00, 0x09] };
#[no_mangle]
pub static IID_IDWriteTextAnalyzer: GUID = GUID { Data1: 0xb7e6163e, Data2: 0x7f46, Data3: 0x43b4, Data4: [0x84, 0xb3, 0xe4, 0xe6, 0x24, 0x9c, 0x36, 0x5d] };
#[no_mangle]
pub static IID_IDWriteTextAnalyzer1: GUID = GUID { Data1: 0x80dad800, Data2: 0xe21f, Data3: 0x4e83, Data4: [0x96, 0xce, 0xbf, 0xcc, 0xe5, 0x00, 0xdb, 0x7c] };
#[no_mangle]
pub static IID_IDWriteTextAnalyzer2: GUID = GUID { Data1: 0x553a9ff3, Data2: 0x5693, Data3: 0x4df7, Data4: [0xb5, 0x2b, 0x74, 0x80, 0x6f, 0x7f, 0x2e, 0xb9] };
#[no_mangle]
pub static IID_IDWriteTextFormat1: GUID = GUID { Data1: 0x5f174b49, Data2: 0x0d8b, Data3: 0x4cfb, Data4: [0x8b, 0xca, 0xf1, 0xcc, 0xe9, 0xd0, 0x6c, 0x67] };
#[no_mangle]
pub static IID_IDWriteTextFormat2: GUID = GUID { Data1: 0xf67e0edd, Data2: 0x9e3d, Data3: 0x4ecc, Data4: [0x8c, 0x32, 0x41, 0x83, 0x25, 0x3d, 0xfe, 0x70] };
#[no_mangle]
pub static IID_IDWriteTextLayout: GUID = GUID { Data1: 0x53737037, Data2: 0x6d14, Data3: 0x410b, Data4: [0x9b, 0xfe, 0x0b, 0x18, 0x2b, 0xb7, 0x09, 0x61] };
#[no_mangle]
pub static IID_IDWriteTextLayout1: GUID = GUID { Data1: 0x9064d822, Data2: 0x80a7, Data3: 0x465c, Data4: [0xa9, 0x86, 0xdf, 0x65, 0xf7, 0x8b, 0x8f, 0xeb] };
#[no_mangle]
pub static IID_IDWriteTextLayout2: GUID = GUID { Data1: 0x1093c18f, Data2: 0x8d5e, Data3: 0x43f0, Data4: [0xb0, 0x64, 0x09, 0x17, 0x31, 0x1b, 0x52, 0x5e] };
#[no_mangle]
pub static IID_IDWriteTextLayout3: GUID = GUID { Data1: 0x07ddcd52, Data2: 0x020e, Data3: 0x4de8, Data4: [0xac, 0x33, 0x6c, 0x95, 0x3d, 0x83, 0xf9, 0x2d] };
#[no_mangle]
pub static IID_IDWriteTextLayout4: GUID = GUID { Data1: 0x05a9bf42, Data2: 0x223f, Data3: 0x4441, Data4: [0xb5, 0xfb, 0x82, 0x63, 0x68, 0x5f, 0x55, 0xe9] };
#[no_mangle]
pub static IID_IDWriteTypography: GUID = GUID { Data1: 0x55f1112b, Data2: 0x1dc2, Data3: 0x4b3c, Data4: [0x95, 0x41, 0xf4, 0x68, 0x94, 0xed, 0x85, 0xb6] };
// ==== end INITGUID storage ====

// ---- hand-ported: macros the generator refused ----
// unixlib.h:113 `#define UNIX_CALL(func, params) WINE_UNIX_CALL(unix_ ## func, params)`, and
// unixlib.h:105 makes WINE_UNIX_CALL `__reactos_call_ ## code(args)`. Token pasting has no
// stable-Rust form, so each of the 10 calls the header declares gets its own arm; an
// unknown name is a compile error rather than a silent miss.
#[allow(unused_macros)]
macro_rules! UNIX_CALL {
    (create_font_object, $args:expr $(,)?) => { $crate::prelude::__reactos_call_unix_create_font_object(($args) as _) };
    (get_design_glyph_metrics, $args:expr $(,)?) => { $crate::prelude::__reactos_call_unix_get_design_glyph_metrics(($args) as _) };
    (get_glyph_advance, $args:expr $(,)?) => { $crate::prelude::__reactos_call_unix_get_glyph_advance(($args) as _) };
    (get_glyph_bbox, $args:expr $(,)?) => { $crate::prelude::__reactos_call_unix_get_glyph_bbox(($args) as _) };
    (get_glyph_bitmap, $args:expr $(,)?) => { $crate::prelude::__reactos_call_unix_get_glyph_bitmap(($args) as _) };
    (get_glyph_count, $args:expr $(,)?) => { $crate::prelude::__reactos_call_unix_get_glyph_count(($args) as _) };
    (get_glyph_outline, $args:expr $(,)?) => { $crate::prelude::__reactos_call_unix_get_glyph_outline(($args) as _) };
    (process_attach, $args:expr $(,)?) => { $crate::prelude::__reactos_call_unix_process_attach(($args) as _) };
    (process_detach, $args:expr $(,)?) => { $crate::prelude::__reactos_call_unix_process_detach(($args) as _) };
    (release_font_object, $args:expr $(,)?) => { $crate::prelude::__reactos_call_unix_release_font_object(($args) as _) };
}
#[allow(unused_imports)]
pub(crate) use UNIX_CALL;
// opentype.c:70 `#define GET_BE_FIXED(x) ((int32_t)GET_BE_DWORD(x) / 65536.0f)` -- the
// little-endian branch, 16.16 fixed point, divided in float as the C does.
#[allow(unused_macros)]
macro_rules! GET_BE_FIXED { ($x:expr) => { (RtlUlongByteSwap(($x) as _) as i32) as f32 / 65536.0f32 }; }
#[allow(unused_imports)]
pub(crate) use GET_BE_FIXED;

// ---- hand-ported: what resolve could not supply ----
// The C spellings the header-inline lowerings kept.
pub type void = core::ffi::c_void;
pub type int = core::ffi::c_int;
// unixlib.h:63-93: the five unix-call shims the header-inline pass did not emit (indices are
// unix_funcs order, as the C's `__wine_unix_call_funcs[N]`).
#[inline]
pub unsafe fn __reactos_call_unix_create_font_object(args: PVOID) -> int {
    ((__wine_unix_call_funcs[2]).unwrap_unchecked())(args)
}
#[inline]
pub unsafe fn __reactos_call_unix_get_glyph_outline(args: PVOID) -> int {
    ((__wine_unix_call_funcs[4]).unwrap_unchecked())(args)
}
#[inline]
pub unsafe fn __reactos_call_unix_get_glyph_count(args: PVOID) -> int {
    ((__wine_unix_call_funcs[5]).unwrap_unchecked())(args)
}
#[inline]
pub unsafe fn __reactos_call_unix_release_font_object(args: PVOID) -> int {
    ((__wine_unix_call_funcs[3]).unwrap_unchecked())(args)
}
#[inline]
pub unsafe fn __reactos_call_unix_get_glyph_bitmap(args: PVOID) -> int {
    ((__wine_unix_call_funcs[8]).unwrap_unchecked())(args)
}
// wine/rbtree.h (sdk/lib/rust/winerbtree-rust): every function is `static inline`, so it is a
// macro expanded HERE, against this island's own rb_entry/rb_tree/rb_compare_func_t.
winerbtree_rust::wine_rb_inlines!();
pub use winerbtree_rust::{RB_ENTRY_VALUE, WINE_RB_ENTRY_VALUE};
extern "C" {
    pub fn floor(x: f64) -> f64;
    pub fn pow(x: f64, y: f64) -> f64;
    // <stdio.h>'s conforming swprintf(buf, count, fmt, ...) is a static inline over
    // _vsnwprintf; msvcrt's `swprintf` EXPORT is the non-conforming (buf, fmt, ...), which
    // would take the count as the format pointer. Same import as the rest of the tree.
    #[link_name = "_snwprintf"]
    pub fn swprintf(s: *mut u16, n: usize, fmt: *const u16, ...) -> c_int;
}
extern "system" {
    pub fn GetLastError() -> DWORD;
}
extern "C" {
    pub fn __wine_dbg_get_channel_flags(channel: *mut __wine_debug_channel) -> core::ffi::c_uchar;
}
// <math.h> float forms. i386 ucrtbase/msvcrt export none of them, and LLVM folds
// `(f32 as f64) op` back into the f32 libcall, so the widen goes through black_box there.
#[cfg(not(target_arch = "x86"))]
extern "C" {
    pub fn floorf(x: f32) -> f32;
    pub fn powf(x: f32, y: f32) -> f32;
}
#[cfg(target_arch = "x86")]
#[inline(always)]
fn i386_widen(x: f32) -> f64 { core::hint::black_box(x as f64) }
#[cfg(target_arch = "x86")]
#[inline(always)]
pub unsafe fn floorf(x: f32) -> f32 { floor(i386_widen(x)) as f32 }
#[cfg(target_arch = "x86")]
#[inline(always)]
pub unsafe fn powf(x: f32, y: f32) -> f32 { pow(i386_widen(x), i386_widen(y)) as f32 }
// MSVC intrinsics (intrin.h), in their exact semantics.
/// `__popcnt`: the number of set bits.
#[inline(always)]
pub fn __popcnt(x: c_uint) -> c_uint { x.count_ones() }
/// `_BitScanForward`: index of the lowest set bit into `*index`; 0 and `*index` untouched when
/// `mask` is 0.
#[inline(always)]
pub unsafe fn BitScanForward(index: *mut DWORD, mask: DWORD) -> BOOLEAN {
    if mask == 0 { return 0; }
    *index = mask.trailing_zeros();
    1
}
/// `_BitScanReverse`: index of the highest set bit, likewise.
#[inline(always)]
pub unsafe fn BitScanReverse(index: *mut DWORD, mask: DWORD) -> BOOLEAN {
    if mask == 0 { return 0; }
    *index = 31 - mask.leading_zeros();
    1
}
/// `InterlockedCompareExchange64`: stores `exchange` only if `*dest == comperand`, and returns
/// what it found either way.
#[inline(always)]
pub unsafe fn InterlockedCompareExchange64(dest: *mut i64, exchange: i64, comperand: i64) -> i64 {
    use core::sync::atomic::{AtomicI64, Ordering::SeqCst};
    match (*(dest as *const AtomicI64)).compare_exchange(comperand, exchange, SeqCst, SeqCst) {
        Ok(v) | Err(v) => v,
    }
}
// ntdll's RtlUshortByteSwap/RtlUlongByteSwap are compiler byte swaps (no import on amd64/arm64).
#[inline(always)]
pub fn RtlUshortByteSwap(source: u16) -> u16 { source.swap_bytes() }
#[inline(always)]
pub fn RtlUlongByteSwap(source: u32) -> u32 { source.swap_bytes() }
/// C's `sizeof(*p)` for a pointer whose pointee c2rust named `C2RustUnnamed_N` and the crate
/// never declares: the size comes from the pointer's TYPE, so a null `p` is never read.
#[inline(always)]
pub const fn pointee_size<T>(_: *const T) -> usize { core::mem::size_of::<T>() }
// dwrite_private.h:43-54: `static const` in the header, so every TU has its own copy; one
// immutable static here is the same thing (gdiinterop.c reads `identity` and had no copy,
// so it fell through to the island's extern: undefined symbol `identity`).
pub static identity: DWRITE_MATRIX =
    DWRITE_MATRIX { m11: 1.0, m12: 0.0, m21: 0.0, m22: 1.0, dx: 0.0, dy: 0.0 };
pub static identity_2x2: MATRIX_2X2 = MATRIX_2X2 { m11: 1.0, m12: 0.0, m21: 0.0, m22: 1.0 };
