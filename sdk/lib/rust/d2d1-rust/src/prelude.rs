//! d2d1-rust prelude — the single import surface the translated modules use.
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
#[macro_export] macro_rules! UNIMPLEMENTED { () => { ::win32macros_rust::UNIMPLEMENTED!() }; }
#[macro_export] macro_rules! UNIMPLEMENTED_ONCE { () => {{ static __WARNED: ::core::sync::atomic::AtomicBool = ::core::sync::atomic::AtomicBool::new(false); if !__WARNED.swap(true, ::core::sync::atomic::Ordering::Relaxed) { $crate::UNIMPLEMENTED!() } }}; }
pub use crate::{DPRINT, UNIMPLEMENTED, UNIMPLEMENTED_ONCE};

// ================= CRT ========================================================================
// <math.h>/<float.h>, hand-ported, per target as the C compiles:
// - amd64/arm64: ucrtbase exports the float forms, and the C calls them. Import them.
// - i386: ucrtbase exports NONE of them (`-arch=!i386` in ucrtbase.spec). The headers make
//   `sqrtf(x)` a static inline `(float)sqrt(x)`, and CMakeLists' `-fno-builtin-sqrtf
//   -fno-builtin-ceil` stops clang shrinking that back into a `sqrtf` call. Rust has no such
//   flag: LLVM's libcall simplifier folded `sqrt(x as f64) as f32` into `_sqrtf`/`_ceilf` and
//   the i386 link failed on both. `black_box` hides the float->double extend it pattern-matches,
//   which is the Rust spelling of -fno-builtin here.
pub type double = f64;
pub const FLT_MAX: f32 = f32::MAX;
// math.h's INFINITY `((float)(1e+300 * 1e+300))`, which `port macros` could not lower.
pub const INFINITY: f32 = f32::INFINITY;
extern "C" {
    pub fn sqrt(x: f64) -> f64;
    pub fn sin(x: f64) -> f64;
    pub fn cos(x: f64) -> f64;
    pub fn tan(x: f64) -> f64;
    pub fn atan2(y: f64, x: f64) -> f64;
    pub fn ceil(x: f64) -> f64;
    pub fn pow(x: f64, y: f64) -> f64;
    // <float.h>: device.c masks FP exceptions around the D3D calls, as native d2d1 does.
    pub fn _controlfp(new: c_uint, mask: c_uint) -> c_uint;
}
#[cfg(not(target_arch = "x86"))]
extern "C" {
    pub fn sqrtf(x: f32) -> f32;
    pub fn sinf(x: f32) -> f32;
    pub fn cosf(x: f32) -> f32;
    pub fn tanf(x: f32) -> f32;
    pub fn atan2f(y: f32, x: f32) -> f32;
    pub fn ceilf(x: f32) -> f32;
    pub fn powf(x: f32, y: f32) -> f32;
}
#[cfg(target_arch = "x86")]
#[inline(always)]
fn i386_widen(x: f32) -> f64 { core::hint::black_box(x as f64) }
#[cfg(target_arch = "x86")]
#[inline(always)]
pub unsafe fn sqrtf(x: f32) -> f32 { sqrt(i386_widen(x)) as f32 }
#[cfg(target_arch = "x86")]
#[inline(always)]
pub unsafe fn sinf(x: f32) -> f32 { sin(i386_widen(x)) as f32 }
#[cfg(target_arch = "x86")]
#[inline(always)]
pub unsafe fn cosf(x: f32) -> f32 { cos(i386_widen(x)) as f32 }
#[cfg(target_arch = "x86")]
#[inline(always)]
pub unsafe fn tanf(x: f32) -> f32 { tan(i386_widen(x)) as f32 }
#[cfg(target_arch = "x86")]
#[inline(always)]
pub unsafe fn atan2f(y: f32, x: f32) -> f32 { atan2(i386_widen(y), i386_widen(x)) as f32 }
#[cfg(target_arch = "x86")]
#[inline(always)]
pub unsafe fn ceilf(x: f32) -> f32 { ceil(i386_widen(x)) as f32 }
#[cfg(target_arch = "x86")]
#[inline(always)]
pub unsafe fn powf(x: f32, y: f32) -> f32 { pow(i386_widen(x), i386_widen(y)) as f32 }
/// C's `sizeof(*p)` for a pointer whose pointee c2rust named `C2RustUnnamed_N` and the crate
/// never declares: the size comes from the pointer's TYPE, so a null `p` is never read.
#[inline(always)]
pub const fn pointee_size<T>(_: *const T) -> usize { core::mem::size_of::<T>() }

// Imports the cargo cell links (import:dwrite / import:xmllite / import:ole32), WINAPI.
extern "system" {
    pub fn DWriteCreateFactory(
        factory_type: DWRITE_FACTORY_TYPE,
        iid: REFIID,
        factory: *mut *mut IUnknown,
    ) -> HRESULT;
    pub fn CreateXmlReader(riid: REFIID, ppv: *mut *mut c_void, malloc: *mut IMalloc) -> HRESULT;
    pub fn CreateStreamOnHGlobal(hglobal: HGLOBAL, delete_on_release: BOOL, stream: *mut LPSTREAM) -> HRESULT;
    pub fn CLSIDFromString(s: LPCOLESTR, clsid: LPCLSID) -> HRESULT;
    pub fn StringFromGUID2(guid: REFGUID, s: LPOLESTR, cch: c_int) -> c_int;
}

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

// ==== port resolve: tree consensus (generated -- re-run `rustconv port resolve`) ====
pub const D2D1_ALPHA_MODE_IGNORE: D2D1_ALPHA_MODE = D2D1_ALPHA_MODE_D2D1_ALPHA_MODE_IGNORE; // island enum // gen:0376b9238387
pub const D2D1_ALPHA_MODE_PREMULTIPLIED: D2D1_ALPHA_MODE = D2D1_ALPHA_MODE_D2D1_ALPHA_MODE_PREMULTIPLIED; // island enum // gen:86dbe637cc6e
pub const D2D1_ALPHA_MODE_STRAIGHT: D2D1_ALPHA_MODE = D2D1_ALPHA_MODE_D2D1_ALPHA_MODE_STRAIGHT; // island enum // gen:6d0d674e1628
pub const D2D1_ALPHA_MODE_UNKNOWN: D2D1_ALPHA_MODE = D2D1_ALPHA_MODE_D2D1_ALPHA_MODE_UNKNOWN; // island enum // gen:30aa6e5b313a
pub const D2D1_ANTIALIAS_MODE_ALIASED: D2D1_ANTIALIAS_MODE = D2D1_ANTIALIAS_MODE_D2D1_ANTIALIAS_MODE_ALIASED; // island enum // gen:6d2a530cd943
pub const D2D1_ANTIALIAS_MODE_PER_PRIMITIVE: D2D1_ANTIALIAS_MODE = D2D1_ANTIALIAS_MODE_D2D1_ANTIALIAS_MODE_PER_PRIMITIVE; // island enum // gen:97e847c37c67
pub const D2D1_BITMAP_INTERPOLATION_MODE_LINEAR: D2D1_BITMAP_INTERPOLATION_MODE = D2D1_BITMAP_INTERPOLATION_MODE_D2D1_BITMAP_INTERPOLATION_MODE_LINEAR; // island enum // gen:f43a9f28b973
pub const D2D1_BITMAP_INTERPOLATION_MODE_NEAREST_NEIGHBOR: D2D1_BITMAP_INTERPOLATION_MODE = D2D1_BITMAP_INTERPOLATION_MODE_D2D1_BITMAP_INTERPOLATION_MODE_NEAREST_NEIGHBOR; // island enum // gen:026415b37918
pub const D2D1_BITMAP_OPTIONS_CANNOT_DRAW: D2D1_BITMAP_OPTIONS = D2D1_BITMAP_OPTIONS_D2D1_BITMAP_OPTIONS_CANNOT_DRAW; // island enum // gen:53d0b3ecfe62
pub const D2D1_BITMAP_OPTIONS_CPU_READ: D2D1_BITMAP_OPTIONS = D2D1_BITMAP_OPTIONS_D2D1_BITMAP_OPTIONS_CPU_READ; // island enum // gen:44515f2a7edf
pub const D2D1_BITMAP_OPTIONS_GDI_COMPATIBLE: D2D1_BITMAP_OPTIONS = D2D1_BITMAP_OPTIONS_D2D1_BITMAP_OPTIONS_GDI_COMPATIBLE; // island enum // gen:78730e8c432b
pub const D2D1_BITMAP_OPTIONS_NONE: D2D1_BITMAP_OPTIONS = D2D1_BITMAP_OPTIONS_D2D1_BITMAP_OPTIONS_NONE; // island enum // gen:a37a74e671e2
pub const D2D1_BITMAP_OPTIONS_TARGET: D2D1_BITMAP_OPTIONS = D2D1_BITMAP_OPTIONS_D2D1_BITMAP_OPTIONS_TARGET; // island enum // gen:ba5b3f468751
pub const D2D1_BUFFER_PRECISION_16BPC_FLOAT: D2D1_BUFFER_PRECISION = D2D1_BUFFER_PRECISION_D2D1_BUFFER_PRECISION_16BPC_FLOAT; // island enum // gen:734485f1ce74
pub const D2D1_BUFFER_PRECISION_16BPC_UNORM: D2D1_BUFFER_PRECISION = D2D1_BUFFER_PRECISION_D2D1_BUFFER_PRECISION_16BPC_UNORM; // island enum // gen:4ec8fbfa9b3d
pub const D2D1_BUFFER_PRECISION_32BPC_FLOAT: D2D1_BUFFER_PRECISION = D2D1_BUFFER_PRECISION_D2D1_BUFFER_PRECISION_32BPC_FLOAT; // island enum // gen:6a26c1e8578d
pub const D2D1_BUFFER_PRECISION_8BPC_UNORM: D2D1_BUFFER_PRECISION = D2D1_BUFFER_PRECISION_D2D1_BUFFER_PRECISION_8BPC_UNORM; // island enum // gen:abfba2761ce4
pub const D2D1_BUFFER_PRECISION_8BPC_UNORM_SRGB: D2D1_BUFFER_PRECISION = D2D1_BUFFER_PRECISION_D2D1_BUFFER_PRECISION_8BPC_UNORM_SRGB; // island enum // gen:008c6b5301fa
pub const D2D1_COLOR_SPACE_CUSTOM: D2D1_COLOR_SPACE = D2D1_COLOR_SPACE_D2D1_COLOR_SPACE_CUSTOM; // island enum // gen:c3fb85f2b937
pub const D2D1_COLOR_SPACE_SCRGB: D2D1_COLOR_SPACE = D2D1_COLOR_SPACE_D2D1_COLOR_SPACE_SCRGB; // island enum // gen:70ab35dc8135
pub const D2D1_COLOR_SPACE_SRGB: D2D1_COLOR_SPACE = D2D1_COLOR_SPACE_D2D1_COLOR_SPACE_SRGB; // island enum // gen:928617727b29
pub const D2D1_COMPOSITE_MODE_SOURCE_OVER: D2D1_COMPOSITE_MODE = D2D1_COMPOSITE_MODE_D2D1_COMPOSITE_MODE_SOURCE_OVER; // island enum // gen:69ae7aa8f9e1
pub const D2D1_DASH_STYLE_CUSTOM: D2D1_DASH_STYLE = D2D1_DASH_STYLE_D2D1_DASH_STYLE_CUSTOM; // island enum // gen:5d9bad5f7034
pub const D2D1_DC_INITIALIZE_MODE_COPY: D2D1_DC_INITIALIZE_MODE = D2D1_DC_INITIALIZE_MODE_D2D1_DC_INITIALIZE_MODE_COPY; // island enum // gen:10e3b37cfcfe
pub const D2D1_DEBUG_LEVEL_NONE: D2D1_DEBUG_LEVEL = D2D1_DEBUG_LEVEL_D2D1_DEBUG_LEVEL_NONE; // island enum // gen:e1d9ff478938
pub const D2D1_DEVICE_CONTEXT_OPTIONS_NONE: D2D1_DEVICE_CONTEXT_OPTIONS = D2D1_DEVICE_CONTEXT_OPTIONS_D2D1_DEVICE_CONTEXT_OPTIONS_NONE; // island enum // gen:3382d8bd4dbc
pub const D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT: D2D1_DRAW_TEXT_OPTIONS = D2D1_DRAW_TEXT_OPTIONS_D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT; // island enum // gen:fbf446568edc
pub const D2D1_DRAW_TEXT_OPTIONS_NO_SNAP: D2D1_DRAW_TEXT_OPTIONS = D2D1_DRAW_TEXT_OPTIONS_D2D1_DRAW_TEXT_OPTIONS_NO_SNAP; // island enum // gen:5b56442702e2
pub const D2D1_EXTEND_MODE_CLAMP: D2D1_EXTEND_MODE = D2D1_EXTEND_MODE_D2D1_EXTEND_MODE_CLAMP; // island enum // gen:d37504aa8a5f
pub const D2D1_EXTEND_MODE_MIRROR: D2D1_EXTEND_MODE = D2D1_EXTEND_MODE_D2D1_EXTEND_MODE_MIRROR; // island enum // gen:ea170c68f9fe
pub const D2D1_EXTEND_MODE_WRAP: D2D1_EXTEND_MODE = D2D1_EXTEND_MODE_D2D1_EXTEND_MODE_WRAP; // island enum // gen:590241eb0a0c
pub const D2D1_FACTORY_TYPE_MULTI_THREADED: D2D1_FACTORY_TYPE = D2D1_FACTORY_TYPE_D2D1_FACTORY_TYPE_MULTI_THREADED; // island enum // gen:05fc37b03c51
pub const D2D1_FACTORY_TYPE_SINGLE_THREADED: D2D1_FACTORY_TYPE = D2D1_FACTORY_TYPE_D2D1_FACTORY_TYPE_SINGLE_THREADED; // island enum // gen:6ba1f1911e1a
pub const D2D1_FEATURE_D3D10_X_HARDWARE_OPTIONS: D2D1_FEATURE = D2D1_FEATURE_D2D1_FEATURE_D3D10_X_HARDWARE_OPTIONS; // island enum // gen:6378acbf8df1
pub const D2D1_FEATURE_DOUBLES: D2D1_FEATURE = D2D1_FEATURE_D2D1_FEATURE_DOUBLES; // island enum // gen:047a129d0ea0
pub const D2D1_FEATURE_LEVEL_DEFAULT: D2D1_FEATURE_LEVEL = D2D1_FEATURE_LEVEL_D2D1_FEATURE_LEVEL_DEFAULT; // island enum // gen:c5dfb02b32dd
pub const D2D1_FIGURE_BEGIN_FILLED: D2D1_FIGURE_BEGIN = D2D1_FIGURE_BEGIN_D2D1_FIGURE_BEGIN_FILLED; // island enum // gen:3213bd64643b
pub const D2D1_FIGURE_BEGIN_HOLLOW: D2D1_FIGURE_BEGIN = D2D1_FIGURE_BEGIN_D2D1_FIGURE_BEGIN_HOLLOW; // island enum // gen:923d217616fc
pub const D2D1_FIGURE_END_CLOSED: D2D1_FIGURE_END = D2D1_FIGURE_END_D2D1_FIGURE_END_CLOSED; // island enum // gen:3bc24c6df116
pub const D2D1_FIGURE_END_OPEN: D2D1_FIGURE_END = D2D1_FIGURE_END_D2D1_FIGURE_END_OPEN; // island enum // gen:a985fe617a05
pub const D2D1_FILL_MODE_ALTERNATE: D2D1_FILL_MODE = D2D1_FILL_MODE_D2D1_FILL_MODE_ALTERNATE; // island enum // gen:1cd1829ffae1
pub const D2D1_GAMMA_1_0: D2D1_GAMMA = D2D1_GAMMA_D2D1_GAMMA_1_0; // island enum // gen:36d3bd95a188
pub const D2D1_GAMMA_2_2: D2D1_GAMMA = D2D1_GAMMA_D2D1_GAMMA_2_2; // island enum // gen:046bb80c2629
pub const D2D1_GEOMETRY_SIMPLIFICATION_OPTION_LINES: D2D1_GEOMETRY_SIMPLIFICATION_OPTION = D2D1_GEOMETRY_SIMPLIFICATION_OPTION_D2D1_GEOMETRY_SIMPLIFICATION_OPTION_LINES; // island enum // gen:abb3d4a956bb
pub const D2D1_INTERPOLATION_MODE_ANISOTROPIC: D2D1_INTERPOLATION_MODE = D2D1_INTERPOLATION_MODE_D2D1_INTERPOLATION_MODE_ANISOTROPIC; // island enum // gen:fbfbb3e8c470
pub const D2D1_INTERPOLATION_MODE_CUBIC: D2D1_INTERPOLATION_MODE = D2D1_INTERPOLATION_MODE_D2D1_INTERPOLATION_MODE_CUBIC; // island enum // gen:9e6739f9b991
pub const D2D1_INTERPOLATION_MODE_HIGH_QUALITY_CUBIC: D2D1_INTERPOLATION_MODE = D2D1_INTERPOLATION_MODE_D2D1_INTERPOLATION_MODE_HIGH_QUALITY_CUBIC; // island enum // gen:b2dcf79795ad
pub const D2D1_INTERPOLATION_MODE_LINEAR: D2D1_INTERPOLATION_MODE = D2D1_INTERPOLATION_MODE_D2D1_INTERPOLATION_MODE_LINEAR; // island enum // gen:6e5c5b8f2082
pub const D2D1_INTERPOLATION_MODE_MULTI_SAMPLE_LINEAR: D2D1_INTERPOLATION_MODE = D2D1_INTERPOLATION_MODE_D2D1_INTERPOLATION_MODE_MULTI_SAMPLE_LINEAR; // island enum // gen:0a8af09538fd
pub const D2D1_INTERPOLATION_MODE_NEAREST_NEIGHBOR: D2D1_INTERPOLATION_MODE = D2D1_INTERPOLATION_MODE_D2D1_INTERPOLATION_MODE_NEAREST_NEIGHBOR; // island enum // gen:fae884ffd2bf
pub const D2D1_LAYER_OPTIONS1_NONE: D2D1_LAYER_OPTIONS1 = D2D1_LAYER_OPTIONS1_D2D1_LAYER_OPTIONS1_NONE; // island enum // gen:39038d155c56
pub const D2D1_MAP_OPTIONS_DISCARD: D2D1_MAP_OPTIONS = D2D1_MAP_OPTIONS_D2D1_MAP_OPTIONS_DISCARD; // island enum // gen:196eed80e57f
pub const D2D1_MAP_OPTIONS_READ: D2D1_MAP_OPTIONS = D2D1_MAP_OPTIONS_D2D1_MAP_OPTIONS_READ; // island enum // gen:a49cf20adb57
pub const D2D1_MAP_OPTIONS_WRITE: D2D1_MAP_OPTIONS = D2D1_MAP_OPTIONS_D2D1_MAP_OPTIONS_WRITE; // island enum // gen:146ec034443f
pub const D2D1_OPACITY_MASK_CONTENT_TEXT_GDI_COMPATIBLE: D2D1_OPACITY_MASK_CONTENT = D2D1_OPACITY_MASK_CONTENT_D2D1_OPACITY_MASK_CONTENT_TEXT_GDI_COMPATIBLE; // island enum // gen:af2ba37fb657
pub const D2D1_PATH_SEGMENT_FORCE_ROUND_LINE_JOIN: D2D1_PATH_SEGMENT = D2D1_PATH_SEGMENT_D2D1_PATH_SEGMENT_FORCE_ROUND_LINE_JOIN; // island enum // gen:e7c367a8b4f8
pub const D2D1_PATH_SEGMENT_NONE: D2D1_PATH_SEGMENT = D2D1_PATH_SEGMENT_D2D1_PATH_SEGMENT_NONE; // island enum // gen:fbacb7ff6b72
pub const D2D1_PRESENT_OPTIONS_IMMEDIATELY: D2D1_PRESENT_OPTIONS = D2D1_PRESENT_OPTIONS_D2D1_PRESENT_OPTIONS_IMMEDIATELY; // island enum // gen:b595929a4f42
pub const D2D1_PRESENT_OPTIONS_RETAIN_CONTENTS: D2D1_PRESENT_OPTIONS = D2D1_PRESENT_OPTIONS_D2D1_PRESENT_OPTIONS_RETAIN_CONTENTS; // island enum // gen:e943375628e7
pub const D2D1_PRIMITIVE_BLEND_ADD: D2D1_PRIMITIVE_BLEND = D2D1_PRIMITIVE_BLEND_D2D1_PRIMITIVE_BLEND_ADD; // island enum // gen:3a143644da14
pub const D2D1_PRIMITIVE_BLEND_COPY: D2D1_PRIMITIVE_BLEND = D2D1_PRIMITIVE_BLEND_D2D1_PRIMITIVE_BLEND_COPY; // island enum // gen:1c837c116fde
pub const D2D1_PRIMITIVE_BLEND_MAX: D2D1_PRIMITIVE_BLEND = D2D1_PRIMITIVE_BLEND_D2D1_PRIMITIVE_BLEND_MAX; // island enum // gen:33832ba9ee47
pub const D2D1_PRIMITIVE_BLEND_MIN: D2D1_PRIMITIVE_BLEND = D2D1_PRIMITIVE_BLEND_D2D1_PRIMITIVE_BLEND_MIN; // island enum // gen:a11bb22b92dc
pub const D2D1_PRIMITIVE_BLEND_SOURCE_OVER: D2D1_PRIMITIVE_BLEND = D2D1_PRIMITIVE_BLEND_D2D1_PRIMITIVE_BLEND_SOURCE_OVER; // island enum // gen:c17043a66589
pub const D2D1_PROPERTY_AUTHOR: D2D1_PROPERTY = D2D1_PROPERTY_D2D1_PROPERTY_AUTHOR; // island enum // gen:223230149bde
pub const D2D1_PROPERTY_CACHED: D2D1_PROPERTY = D2D1_PROPERTY_D2D1_PROPERTY_CACHED; // island enum // gen:da2408c226b5
pub const D2D1_PROPERTY_CATEGORY: D2D1_PROPERTY = D2D1_PROPERTY_D2D1_PROPERTY_CATEGORY; // island enum // gen:117aa2fb2a48
pub const D2D1_PROPERTY_CLSID: D2D1_PROPERTY = D2D1_PROPERTY_D2D1_PROPERTY_CLSID; // island enum // gen:7c6453194f73
pub const D2D1_PROPERTY_DESCRIPTION: D2D1_PROPERTY = D2D1_PROPERTY_D2D1_PROPERTY_DESCRIPTION; // island enum // gen:101eae1fca4d
pub const D2D1_PROPERTY_DISPLAYNAME: D2D1_PROPERTY = D2D1_PROPERTY_D2D1_PROPERTY_DISPLAYNAME; // island enum // gen:51048c44b318
pub const D2D1_PROPERTY_INPUTS: D2D1_PROPERTY = D2D1_PROPERTY_D2D1_PROPERTY_INPUTS; // island enum // gen:0405835e6ce8
pub const D2D1_PROPERTY_MAX_INPUTS: D2D1_PROPERTY = D2D1_PROPERTY_D2D1_PROPERTY_MAX_INPUTS; // island enum // gen:aa052f776ada
pub const D2D1_PROPERTY_MIN_INPUTS: D2D1_PROPERTY = D2D1_PROPERTY_D2D1_PROPERTY_MIN_INPUTS; // island enum // gen:74c68017e2ff
pub const D2D1_PROPERTY_PRECISION: D2D1_PROPERTY = D2D1_PROPERTY_D2D1_PROPERTY_PRECISION; // island enum // gen:a6753949d633
pub const D2D1_PROPERTY_TYPE_ARRAY: D2D1_PROPERTY_TYPE = D2D1_PROPERTY_TYPE_D2D1_PROPERTY_TYPE_ARRAY; // island enum // gen:a1ce375484ae
pub const D2D1_PROPERTY_TYPE_BLOB: D2D1_PROPERTY_TYPE = D2D1_PROPERTY_TYPE_D2D1_PROPERTY_TYPE_BLOB; // island enum // gen:32523f1ee942
pub const D2D1_PROPERTY_TYPE_BOOL: D2D1_PROPERTY_TYPE = D2D1_PROPERTY_TYPE_D2D1_PROPERTY_TYPE_BOOL; // island enum // gen:2bc540461fb9
pub const D2D1_PROPERTY_TYPE_CLSID: D2D1_PROPERTY_TYPE = D2D1_PROPERTY_TYPE_D2D1_PROPERTY_TYPE_CLSID; // island enum // gen:5108cd7525b6
pub const D2D1_PROPERTY_TYPE_COLOR_CONTEXT: D2D1_PROPERTY_TYPE = D2D1_PROPERTY_TYPE_D2D1_PROPERTY_TYPE_COLOR_CONTEXT; // island enum // gen:7ed932311df1
pub const D2D1_PROPERTY_TYPE_ENUM: D2D1_PROPERTY_TYPE = D2D1_PROPERTY_TYPE_D2D1_PROPERTY_TYPE_ENUM; // island enum // gen:9d3f8b20be4a
pub const D2D1_PROPERTY_TYPE_FLOAT: D2D1_PROPERTY_TYPE = D2D1_PROPERTY_TYPE_D2D1_PROPERTY_TYPE_FLOAT; // island enum // gen:a5f54794ceaf
pub const D2D1_PROPERTY_TYPE_INT32: D2D1_PROPERTY_TYPE = D2D1_PROPERTY_TYPE_D2D1_PROPERTY_TYPE_INT32; // island enum // gen:43fff3d54dcb
pub const D2D1_PROPERTY_TYPE_IUNKNOWN: D2D1_PROPERTY_TYPE = D2D1_PROPERTY_TYPE_D2D1_PROPERTY_TYPE_IUNKNOWN; // island enum // gen:84d1bfb2abee
pub const D2D1_PROPERTY_TYPE_MATRIX_3X2: D2D1_PROPERTY_TYPE = D2D1_PROPERTY_TYPE_D2D1_PROPERTY_TYPE_MATRIX_3X2; // island enum // gen:2632cab24bb6
pub const D2D1_PROPERTY_TYPE_MATRIX_4X3: D2D1_PROPERTY_TYPE = D2D1_PROPERTY_TYPE_D2D1_PROPERTY_TYPE_MATRIX_4X3; // island enum // gen:2170d0d94178
pub const D2D1_PROPERTY_TYPE_MATRIX_4X4: D2D1_PROPERTY_TYPE = D2D1_PROPERTY_TYPE_D2D1_PROPERTY_TYPE_MATRIX_4X4; // island enum // gen:ba9aaa475ad9
pub const D2D1_PROPERTY_TYPE_MATRIX_5X4: D2D1_PROPERTY_TYPE = D2D1_PROPERTY_TYPE_D2D1_PROPERTY_TYPE_MATRIX_5X4; // island enum // gen:94770152c336
pub const D2D1_PROPERTY_TYPE_STRING: D2D1_PROPERTY_TYPE = D2D1_PROPERTY_TYPE_D2D1_PROPERTY_TYPE_STRING; // island enum // gen:5576f7bc42af
pub const D2D1_PROPERTY_TYPE_UINT32: D2D1_PROPERTY_TYPE = D2D1_PROPERTY_TYPE_D2D1_PROPERTY_TYPE_UINT32; // island enum // gen:4ea0c0e2cbfb
pub const D2D1_PROPERTY_TYPE_UNKNOWN: D2D1_PROPERTY_TYPE = D2D1_PROPERTY_TYPE_D2D1_PROPERTY_TYPE_UNKNOWN; // island enum // gen:b429297fc553
pub const D2D1_PROPERTY_TYPE_VECTOR2: D2D1_PROPERTY_TYPE = D2D1_PROPERTY_TYPE_D2D1_PROPERTY_TYPE_VECTOR2; // island enum // gen:0c350827a985
pub const D2D1_PROPERTY_TYPE_VECTOR3: D2D1_PROPERTY_TYPE = D2D1_PROPERTY_TYPE_D2D1_PROPERTY_TYPE_VECTOR3; // island enum // gen:ad44f55b0544
pub const D2D1_PROPERTY_TYPE_VECTOR4: D2D1_PROPERTY_TYPE = D2D1_PROPERTY_TYPE_D2D1_PROPERTY_TYPE_VECTOR4; // island enum // gen:6388c6376a82
pub const D2D1_RENDERING_PRIORITY_NORMAL: D2D1_RENDERING_PRIORITY = D2D1_RENDERING_PRIORITY_D2D1_RENDERING_PRIORITY_NORMAL; // island enum // gen:d5aff9a612df
pub const D2D1_RENDER_TARGET_TYPE_DEFAULT: D2D1_RENDER_TARGET_TYPE = D2D1_RENDER_TARGET_TYPE_D2D1_RENDER_TARGET_TYPE_DEFAULT; // island enum // gen:e9a99261da82
pub const D2D1_RENDER_TARGET_TYPE_HARDWARE: D2D1_RENDER_TARGET_TYPE = D2D1_RENDER_TARGET_TYPE_D2D1_RENDER_TARGET_TYPE_HARDWARE; // island enum // gen:d588daa72382
pub const D2D1_RENDER_TARGET_USAGE_GDI_COMPATIBLE: D2D1_RENDER_TARGET_USAGE = D2D1_RENDER_TARGET_USAGE_D2D1_RENDER_TARGET_USAGE_GDI_COMPATIBLE; // island enum // gen:f189557ea7c9
pub const D2D1_RENDER_TARGET_USAGE_NONE: D2D1_RENDER_TARGET_USAGE = D2D1_RENDER_TARGET_USAGE_D2D1_RENDER_TARGET_USAGE_NONE; // island enum // gen:0a27b0e8dc67
pub const D2D1_STROKE_TRANSFORM_TYPE_FIXED: D2D1_STROKE_TRANSFORM_TYPE = D2D1_STROKE_TRANSFORM_TYPE_D2D1_STROKE_TRANSFORM_TYPE_FIXED; // island enum // gen:bf6429487da5
pub const D2D1_STROKE_TRANSFORM_TYPE_NORMAL: D2D1_STROKE_TRANSFORM_TYPE = D2D1_STROKE_TRANSFORM_TYPE_D2D1_STROKE_TRANSFORM_TYPE_NORMAL; // island enum // gen:49f34de326b0
pub const D2D1_SUBPROPERTY_DISPLAYNAME: D2D1_SUBPROPERTY = D2D1_SUBPROPERTY_D2D1_SUBPROPERTY_DISPLAYNAME; // island enum // gen:4d833a1822cf
pub const D2D1_SUBPROPERTY_ISREADONLY: D2D1_SUBPROPERTY = D2D1_SUBPROPERTY_D2D1_SUBPROPERTY_ISREADONLY; // island enum // gen:722f098bb5b3
pub const D2D1_TEXT_ANTIALIAS_MODE_ALIASED: D2D1_TEXT_ANTIALIAS_MODE = D2D1_TEXT_ANTIALIAS_MODE_D2D1_TEXT_ANTIALIAS_MODE_ALIASED; // island enum // gen:2f9a57e2b1df
pub const D2D1_TEXT_ANTIALIAS_MODE_CLEARTYPE: D2D1_TEXT_ANTIALIAS_MODE = D2D1_TEXT_ANTIALIAS_MODE_D2D1_TEXT_ANTIALIAS_MODE_CLEARTYPE; // island enum // gen:d8630e699510
pub const D2D1_TEXT_ANTIALIAS_MODE_DEFAULT: D2D1_TEXT_ANTIALIAS_MODE = D2D1_TEXT_ANTIALIAS_MODE_D2D1_TEXT_ANTIALIAS_MODE_DEFAULT; // island enum // gen:b60e4467703c
pub const D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE: D2D1_TEXT_ANTIALIAS_MODE = D2D1_TEXT_ANTIALIAS_MODE_D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE; // island enum // gen:b2552f16822a
pub const D2D1_THREADING_MODE_MULTI_THREADED: D2D1_THREADING_MODE = D2D1_THREADING_MODE_D2D1_THREADING_MODE_MULTI_THREADED; // island enum // gen:e21947f6f4f6
pub const D2D1_THREADING_MODE_SINGLE_THREADED: D2D1_THREADING_MODE = D2D1_THREADING_MODE_D2D1_THREADING_MODE_SINGLE_THREADED; // island enum // gen:0e0016d0d743
pub const D2D1_UNIT_MODE_DIPS: D2D1_UNIT_MODE = D2D1_UNIT_MODE_D2D1_UNIT_MODE_DIPS; // island enum // gen:8754ce809ca0
pub const D2D1_UNIT_MODE_PIXELS: D2D1_UNIT_MODE = D2D1_UNIT_MODE_D2D1_UNIT_MODE_PIXELS; // island enum // gen:f72cfef0a0ce
pub const D2D1_WINDOW_STATE_NONE: D2D1_WINDOW_STATE = D2D1_WINDOW_STATE_D2D1_WINDOW_STATE_NONE; // island enum // gen:5850c68af5f4
pub const D2D1_WINDOW_STATE_OCCLUDED: D2D1_WINDOW_STATE = D2D1_WINDOW_STATE_D2D1_WINDOW_STATE_OCCLUDED; // island enum // gen:c0d46a700afc
pub const D2D_BRUSH_TYPE_BITMAP: d2d_brush_type = d2d_brush_type_D2D_BRUSH_TYPE_BITMAP; // island enum // gen:9836439c81fc
pub const D2D_BRUSH_TYPE_COUNT: d2d_brush_type = d2d_brush_type_D2D_BRUSH_TYPE_COUNT; // island enum // gen:2f79251b0d5b
pub const D2D_BRUSH_TYPE_IMAGE: d2d_brush_type = d2d_brush_type_D2D_BRUSH_TYPE_IMAGE; // island enum // gen:ec9f0423186f
pub const D2D_BRUSH_TYPE_LINEAR: d2d_brush_type = d2d_brush_type_D2D_BRUSH_TYPE_LINEAR; // island enum // gen:5657c5c80e40
pub const D2D_BRUSH_TYPE_RADIAL: d2d_brush_type = d2d_brush_type_D2D_BRUSH_TYPE_RADIAL; // island enum // gen:a535813a5ad0
pub const D2D_BRUSH_TYPE_SOLID: d2d_brush_type = d2d_brush_type_D2D_BRUSH_TYPE_SOLID; // island enum // gen:12d943b87803
pub const D2D_COMMAND_LIST_STATE_CLOSED: d2d_command_list_state = d2d_command_list_state_D2D_COMMAND_LIST_STATE_CLOSED; // island enum // gen:6195a2b48552
pub const D2D_COMMAND_LIST_STATE_ERROR: d2d_command_list_state = d2d_command_list_state_D2D_COMMAND_LIST_STATE_ERROR; // island enum // gen:09f25e8f8a80
pub const D2D_COMMAND_LIST_STATE_INITIAL: d2d_command_list_state = d2d_command_list_state_D2D_COMMAND_LIST_STATE_INITIAL; // island enum // gen:f4680bb22663
pub const D2D_COMMAND_LIST_STATE_OPEN: d2d_command_list_state = d2d_command_list_state_D2D_COMMAND_LIST_STATE_OPEN; // island enum // gen:c20b69bddcef
pub const D2D_GEOMETRY_STATE_CLOSED: d2d_geometry_state = d2d_geometry_state_D2D_GEOMETRY_STATE_CLOSED; // island enum // gen:9003c3d01e72
pub const D2D_GEOMETRY_STATE_ERROR: d2d_geometry_state = d2d_geometry_state_D2D_GEOMETRY_STATE_ERROR; // island enum // gen:d092a22ea00e
pub const D2D_GEOMETRY_STATE_FIGURE: d2d_geometry_state = d2d_geometry_state_D2D_GEOMETRY_STATE_FIGURE; // island enum // gen:c5d7cb93c624
pub const D2D_GEOMETRY_STATE_INITIAL: d2d_geometry_state = d2d_geometry_state_D2D_GEOMETRY_STATE_INITIAL; // island enum // gen:8223b4c57595
pub const D2D_GEOMETRY_STATE_OPEN: d2d_geometry_state = d2d_geometry_state_D2D_GEOMETRY_STATE_OPEN; // island enum // gen:0410d27520b5
pub const D2D_RENDER_INFO_PIXEL_SHADER: d2d_render_info_mask = d2d_render_info_mask_D2D_RENDER_INFO_PIXEL_SHADER; // island enum // gen:df713060fa12
pub const D2D_SAMPLER_EXTEND_MODE_COUNT: d2d_device_context_sampler_limits = d2d_device_context_sampler_limits_D2D_SAMPLER_EXTEND_MODE_COUNT; // island enum // gen:2b3fcebc42e8
pub const D2D_SAMPLER_INTERPOLATION_MODE_COUNT: d2d_device_context_sampler_limits = d2d_device_context_sampler_limits_D2D_SAMPLER_INTERPOLATION_MODE_COUNT; // island enum // gen:d4983242b478
pub const D2D_SHAPE_TYPE_ARC_OUTLINE: d2d_shape_type = d2d_shape_type_D2D_SHAPE_TYPE_ARC_OUTLINE; // island enum // gen:424ce8972c6e
pub const D2D_SHAPE_TYPE_BEZIER_OUTLINE: d2d_shape_type = d2d_shape_type_D2D_SHAPE_TYPE_BEZIER_OUTLINE; // island enum // gen:6333a31ffdf4
pub const D2D_SHAPE_TYPE_COUNT: d2d_shape_type = d2d_shape_type_D2D_SHAPE_TYPE_COUNT; // island enum // gen:cf2e2aa33325
pub const D2D_SHAPE_TYPE_CURVE: d2d_shape_type = d2d_shape_type_D2D_SHAPE_TYPE_CURVE; // island enum // gen:a6db32d43c52
pub const D2D_SHAPE_TYPE_OUTLINE: d2d_shape_type = d2d_shape_type_D2D_SHAPE_TYPE_OUTLINE; // island enum // gen:9ca4fc1168de
pub const D2D_SHAPE_TYPE_TRIANGLE: d2d_shape_type = d2d_shape_type_D2D_SHAPE_TYPE_TRIANGLE; // island enum // gen:211b24f19abc
pub const D2D_TARGET_BITMAP: d2d_device_context_target_type = d2d_device_context_target_type_D2D_TARGET_BITMAP; // island enum // gen:7bfff8b69fa1
pub const D2D_TARGET_COMMAND_LIST: d2d_device_context_target_type = d2d_device_context_target_type_D2D_TARGET_COMMAND_LIST; // island enum // gen:fbcc065bd6c1
pub const D3D10_BIND_RENDER_TARGET: D3D10_BIND_FLAG = D3D10_BIND_FLAG_D3D10_BIND_RENDER_TARGET; // island enum // gen:7b955c60bf06
pub const D3D10_BIND_SHADER_RESOURCE: D3D10_BIND_FLAG = D3D10_BIND_FLAG_D3D10_BIND_SHADER_RESOURCE; // island enum // gen:eb8d91e28fce
pub const D3D10_CPU_ACCESS_READ: D3D10_CPU_ACCESS_FLAG = D3D10_CPU_ACCESS_FLAG_D3D10_CPU_ACCESS_READ; // island enum // gen:f5110fd2053b
pub const D3D10_CREATE_DEVICE_BGRA_SUPPORT: D3D10_CREATE_DEVICE_FLAG = D3D10_CREATE_DEVICE_FLAG_D3D10_CREATE_DEVICE_BGRA_SUPPORT; // island enum // gen:87190ead34b4
pub const D3D10_DRIVER_TYPE_HARDWARE: D3D10_DRIVER_TYPE = D3D10_DRIVER_TYPE_D3D10_DRIVER_TYPE_HARDWARE; // island enum // gen:08f4c6601878
pub const D3D10_FEATURE_LEVEL_10_0: D3D10_FEATURE_LEVEL1 = D3D10_FEATURE_LEVEL1_D3D10_FEATURE_LEVEL_10_0; // island enum // gen:47abbfc60221
pub const D3D10_MAP_READ: D3D10_MAP = D3D10_MAP_D3D10_MAP_READ; // island enum // gen:01ac4fddf7c7
pub const D3D10_RESOURCE_MISC_GDI_COMPATIBLE: D3D10_RESOURCE_MISC_FLAG = D3D10_RESOURCE_MISC_FLAG_D3D10_RESOURCE_MISC_GDI_COMPATIBLE; // island enum // gen:6df82fcc83c0
pub const D3D10_USAGE_DEFAULT: D3D10_USAGE = D3D10_USAGE_D3D10_USAGE_DEFAULT; // island enum // gen:e8ba38717b14
pub const D3D10_USAGE_STAGING: D3D10_USAGE = D3D10_USAGE_D3D10_USAGE_STAGING; // island enum // gen:57069378a62f
pub const D3D11_BIND_CONSTANT_BUFFER: D3D11_BIND_FLAG = D3D11_BIND_FLAG_D3D11_BIND_CONSTANT_BUFFER; // island enum // gen:85a4e5d3d807
pub const D3D11_BIND_INDEX_BUFFER: D3D11_BIND_FLAG = D3D11_BIND_FLAG_D3D11_BIND_INDEX_BUFFER; // island enum // gen:faf067517a21
pub const D3D11_BIND_RENDER_TARGET: D3D11_BIND_FLAG = D3D11_BIND_FLAG_D3D11_BIND_RENDER_TARGET; // island enum // gen:8bf408274418
pub const D3D11_BIND_SHADER_RESOURCE: D3D11_BIND_FLAG = D3D11_BIND_FLAG_D3D11_BIND_SHADER_RESOURCE; // island enum // gen:548157864601
pub const D3D11_BIND_VERTEX_BUFFER: D3D11_BIND_FLAG = D3D11_BIND_FLAG_D3D11_BIND_VERTEX_BUFFER; // island enum // gen:36aec68491bc
pub const D3D11_BLEND_INV_SRC_ALPHA: D3D11_BLEND = D3D11_BLEND_D3D11_BLEND_INV_SRC_ALPHA; // island enum // gen:4eb44bd4f9aa
pub const D3D11_BLEND_ONE: D3D11_BLEND = D3D11_BLEND_D3D11_BLEND_ONE; // island enum // gen:de46d96eefa5
pub const D3D11_BLEND_OP_ADD: D3D11_BLEND_OP = D3D11_BLEND_OP_D3D11_BLEND_OP_ADD; // island enum // gen:3906b86f2925
pub const D3D11_COLOR_WRITE_ENABLE_ALL: D3D11_COLOR_WRITE_ENABLE = D3D11_COLOR_WRITE_ENABLE_D3D11_COLOR_WRITE_ENABLE_ALL; // island enum // gen:2ff9640215cc
pub const D3D11_COMPARISON_NEVER: D3D11_COMPARISON_FUNC = D3D11_COMPARISON_FUNC_D3D11_COMPARISON_NEVER; // island enum // gen:3e160605df19
pub const D3D11_CPU_ACCESS_READ: D3D11_CPU_ACCESS_FLAG = D3D11_CPU_ACCESS_FLAG_D3D11_CPU_ACCESS_READ; // island enum // gen:13de03e5b776
pub const D3D11_CPU_ACCESS_WRITE: D3D11_CPU_ACCESS_FLAG = D3D11_CPU_ACCESS_FLAG_D3D11_CPU_ACCESS_WRITE; // island enum // gen:0422a86bdf5b
pub const D3D11_CREATE_DEVICE_SINGLETHREADED: D3D11_CREATE_DEVICE_FLAG = D3D11_CREATE_DEVICE_FLAG_D3D11_CREATE_DEVICE_SINGLETHREADED; // island enum // gen:b1ecc8360485
pub const D3D11_CULL_NONE: D3D11_CULL_MODE = D3D11_CULL_MODE_D3D11_CULL_NONE; // island enum // gen:d84bc58b676e
pub const D3D11_FEATURE_D3D10_X_HARDWARE_OPTIONS: D3D11_FEATURE = D3D11_FEATURE_D3D11_FEATURE_D3D10_X_HARDWARE_OPTIONS; // island enum // gen:deca9da55bee
pub const D3D11_FEATURE_DOUBLES: D3D11_FEATURE = D3D11_FEATURE_D3D11_FEATURE_DOUBLES; // island enum // gen:8435488bdbd8
pub const D3D11_FILL_SOLID: D3D11_FILL_MODE = D3D11_FILL_MODE_D3D11_FILL_SOLID; // island enum // gen:4a66e7ef82e9
pub const D3D11_FILTER_MIN_MAG_MIP_LINEAR: D3D11_FILTER = D3D11_FILTER_D3D11_FILTER_MIN_MAG_MIP_LINEAR; // island enum // gen:7fe2f20096d4
pub const D3D11_FILTER_MIN_MAG_MIP_POINT: D3D11_FILTER = D3D11_FILTER_D3D11_FILTER_MIN_MAG_MIP_POINT; // island enum // gen:7f4cc0b832e2
pub const D3D11_FORMAT_SUPPORT_BUFFER: D3D11_FORMAT_SUPPORT = D3D11_FORMAT_SUPPORT_D3D11_FORMAT_SUPPORT_BUFFER; // island enum // gen:ba5afbff9855
pub const D3D11_INPUT_PER_VERTEX_DATA: D3D11_INPUT_CLASSIFICATION = D3D11_INPUT_CLASSIFICATION_D3D11_INPUT_PER_VERTEX_DATA; // island enum // gen:7b8f79786d1d
pub const D3D11_MAP_READ: D3D11_MAP = D3D11_MAP_D3D11_MAP_READ; // island enum // gen:cd8e96d7e150
pub const D3D11_MAP_READ_WRITE: D3D11_MAP = D3D11_MAP_D3D11_MAP_READ_WRITE; // island enum // gen:8466b96c3227
pub const D3D11_MAP_WRITE: D3D11_MAP = D3D11_MAP_D3D11_MAP_WRITE; // island enum // gen:7e798d0c53ea
pub const D3D11_MAP_WRITE_DISCARD: D3D11_MAP = D3D11_MAP_D3D11_MAP_WRITE_DISCARD; // island enum // gen:60b88d9f6786
pub const D3D11_PRIMITIVE_TOPOLOGY_TRIANGLELIST: D3D_PRIMITIVE_TOPOLOGY = D3D_PRIMITIVE_TOPOLOGY_D3D11_PRIMITIVE_TOPOLOGY_TRIANGLELIST; // island enum // gen:3301b532136f
pub const D3D11_RESOURCE_MISC_GDI_COMPATIBLE: D3D11_RESOURCE_MISC_FLAG = D3D11_RESOURCE_MISC_FLAG_D3D11_RESOURCE_MISC_GDI_COMPATIBLE; // island enum // gen:ed8cb333441f
pub const D3D11_SRV_DIMENSION_BUFFER: D3D_SRV_DIMENSION = D3D_SRV_DIMENSION_D3D11_SRV_DIMENSION_BUFFER; // island enum // gen:6f26c3586fd8
pub const D3D11_TEXTURE_ADDRESS_CLAMP: D3D11_TEXTURE_ADDRESS_MODE = D3D11_TEXTURE_ADDRESS_MODE_D3D11_TEXTURE_ADDRESS_CLAMP; // island enum // gen:1c3c6a02144f
pub const D3D11_TEXTURE_ADDRESS_MIRROR: D3D11_TEXTURE_ADDRESS_MODE = D3D11_TEXTURE_ADDRESS_MODE_D3D11_TEXTURE_ADDRESS_MIRROR; // island enum // gen:409d367691f1
pub const D3D11_TEXTURE_ADDRESS_WRAP: D3D11_TEXTURE_ADDRESS_MODE = D3D11_TEXTURE_ADDRESS_MODE_D3D11_TEXTURE_ADDRESS_WRAP; // island enum // gen:8792b5852071
pub const D3D11_USAGE_DEFAULT: D3D11_USAGE = D3D11_USAGE_D3D11_USAGE_DEFAULT; // island enum // gen:a63633334b4d
pub const D3D11_USAGE_DYNAMIC: D3D11_USAGE = D3D11_USAGE_D3D11_USAGE_DYNAMIC; // island enum // gen:7c38256fdbbf
pub const D3D11_USAGE_STAGING: D3D11_USAGE = D3D11_USAGE_D3D11_USAGE_STAGING; // island enum // gen:f1845f11a361
pub const D3D_FEATURE_LEVEL_10_0: D3D_FEATURE_LEVEL = D3D_FEATURE_LEVEL_D3D_FEATURE_LEVEL_10_0; // island enum // gen:99af4bfdc93b
pub const DWRITE_FACTORY_TYPE_SHARED: DWRITE_FACTORY_TYPE = DWRITE_FACTORY_TYPE_DWRITE_FACTORY_TYPE_SHARED; // island enum // gen:eb351ea40529
pub const DWRITE_GRID_FIT_MODE_DEFAULT: DWRITE_GRID_FIT_MODE = DWRITE_GRID_FIT_MODE_DWRITE_GRID_FIT_MODE_DEFAULT; // island enum // gen:d42656313d10
pub const DWRITE_MEASURING_MODE_GDI_NATURAL: DWRITE_MEASURING_MODE = DWRITE_MEASURING_MODE_DWRITE_MEASURING_MODE_GDI_NATURAL; // island enum // gen:5815693ce9f3
pub const DWRITE_MEASURING_MODE_NATURAL: DWRITE_MEASURING_MODE = DWRITE_MEASURING_MODE_DWRITE_MEASURING_MODE_NATURAL; // island enum // gen:8f7d866947f8
pub const DWRITE_RENDERING_MODE_ALIASED: DWRITE_RENDERING_MODE = DWRITE_RENDERING_MODE_DWRITE_RENDERING_MODE_ALIASED; // island enum // gen:8b3d47c7619b
pub const DWRITE_RENDERING_MODE_CLEARTYPE_GDI_CLASSIC: DWRITE_RENDERING_MODE = DWRITE_RENDERING_MODE_DWRITE_RENDERING_MODE_CLEARTYPE_GDI_CLASSIC; // island enum // gen:d51dfdf44f03
pub const DWRITE_RENDERING_MODE_CLEARTYPE_GDI_NATURAL: DWRITE_RENDERING_MODE = DWRITE_RENDERING_MODE_DWRITE_RENDERING_MODE_CLEARTYPE_GDI_NATURAL; // island enum // gen:5c4698ca956a
pub const DWRITE_RENDERING_MODE_CLEARTYPE_NATURAL: DWRITE_RENDERING_MODE = DWRITE_RENDERING_MODE_DWRITE_RENDERING_MODE_CLEARTYPE_NATURAL; // island enum // gen:a02520e3021d
pub const DWRITE_RENDERING_MODE_CLEARTYPE_NATURAL_SYMMETRIC: DWRITE_RENDERING_MODE = DWRITE_RENDERING_MODE_DWRITE_RENDERING_MODE_CLEARTYPE_NATURAL_SYMMETRIC; // island enum // gen:10c07f7dd3ff
pub const DWRITE_RENDERING_MODE_DEFAULT: DWRITE_RENDERING_MODE = DWRITE_RENDERING_MODE_DWRITE_RENDERING_MODE_DEFAULT; // island enum // gen:59176e969661
pub const DWRITE_RENDERING_MODE_OUTLINE: DWRITE_RENDERING_MODE = DWRITE_RENDERING_MODE_DWRITE_RENDERING_MODE_OUTLINE; // island enum // gen:676c7f4cdff9
pub const DWRITE_TEXTURE_ALIASED_1x1: DWRITE_TEXTURE_TYPE = DWRITE_TEXTURE_TYPE_DWRITE_TEXTURE_ALIASED_1x1; // island enum // gen:f4118b9dfa93
pub const DWRITE_TEXTURE_CLEARTYPE_3x1: DWRITE_TEXTURE_TYPE = DWRITE_TEXTURE_TYPE_DWRITE_TEXTURE_CLEARTYPE_3x1; // island enum // gen:bc7e12b0610b
pub const DWRITE_TEXT_ANTIALIAS_MODE_CLEARTYPE: DWRITE_TEXT_ANTIALIAS_MODE = DWRITE_TEXT_ANTIALIAS_MODE_DWRITE_TEXT_ANTIALIAS_MODE_CLEARTYPE; // island enum // gen:5828f5606c4c
pub const DWRITE_TEXT_ANTIALIAS_MODE_GRAYSCALE: DWRITE_TEXT_ANTIALIAS_MODE = DWRITE_TEXT_ANTIALIAS_MODE_DWRITE_TEXT_ANTIALIAS_MODE_GRAYSCALE; // island enum // gen:ac78593f7a28
pub const DXGI_FORMAT_A8_UNORM: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_A8_UNORM; // island enum // gen:76ab0d3ab708
pub const DXGI_FORMAT_B8G8R8A8_UNORM: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_B8G8R8A8_UNORM; // island enum // gen:2beabb44bdbc
pub const DXGI_FORMAT_B8G8R8A8_UNORM_SRGB: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_B8G8R8A8_UNORM_SRGB; // island enum // gen:a9cd11006b37
pub const DXGI_FORMAT_B8G8R8X8_UNORM: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_B8G8R8X8_UNORM; // island enum // gen:4c7cf097c855
pub const DXGI_FORMAT_R16G16B16A16_FLOAT: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R16G16B16A16_FLOAT; // island enum // gen:955be2699b8b
pub const DXGI_FORMAT_R16G16B16A16_UNORM: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R16G16B16A16_UNORM; // island enum // gen:0601e3565d3c
pub const DXGI_FORMAT_R16_UINT: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R16_UINT; // island enum // gen:e8ffe48fc0ab
pub const DXGI_FORMAT_R32G32B32A32_FLOAT: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R32G32B32A32_FLOAT; // island enum // gen:80f621e9b8b9
pub const DXGI_FORMAT_R32G32B32_FLOAT: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R32G32B32_FLOAT; // island enum // gen:5df5b7bc98ab
pub const DXGI_FORMAT_R32G32_FLOAT: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R32G32_FLOAT; // island enum // gen:f3391434b148
pub const DXGI_FORMAT_R8G8B8A8_UNORM: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R8G8B8A8_UNORM; // island enum // gen:d60f3014d020
pub const DXGI_FORMAT_R8G8B8A8_UNORM_SRGB: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R8G8B8A8_UNORM_SRGB; // island enum // gen:d1861ef3e346
pub const DXGI_FORMAT_UNKNOWN: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_UNKNOWN; // island enum // gen:be122f5d98fb
pub const DXGI_MODE_SCALING_UNSPECIFIED: DXGI_MODE_SCALING = DXGI_MODE_SCALING_DXGI_MODE_SCALING_UNSPECIFIED; // island enum // gen:2a2757c8455c
pub const DXGI_MODE_SCANLINE_ORDER_UNSPECIFIED: DXGI_MODE_SCANLINE_ORDER = DXGI_MODE_SCANLINE_ORDER_DXGI_MODE_SCANLINE_ORDER_UNSPECIFIED; // island enum // gen:b422afff7ca2
pub const DXGI_SWAP_CHAIN_FLAG_GDI_COMPATIBLE: DXGI_SWAP_CHAIN_FLAG = DXGI_SWAP_CHAIN_FLAG_DXGI_SWAP_CHAIN_FLAG_GDI_COMPATIBLE; // island enum // gen:3b28b75e2e4c
pub const DXGI_SWAP_EFFECT_DISCARD: DXGI_SWAP_EFFECT = DXGI_SWAP_EFFECT_DXGI_SWAP_EFFECT_DISCARD; // island enum // gen:8f5e26cb4aa2
pub const DXGI_SWAP_EFFECT_SEQUENTIAL: DXGI_SWAP_EFFECT = DXGI_SWAP_EFFECT_DXGI_SWAP_EFFECT_SEQUENTIAL; // island enum // gen:a4b0188fd09f
pub const STREAM_SEEK_SET: DWORD = 0; // comctl32-rust/src/prelude.rs // gen:7efdff3b6280
pub const XmlNodeType_Element: XmlNodeType = XmlNodeType_XmlNodeType_Element; // island enum // gen:9a1953184bdb
pub const XmlNodeType_EndElement: XmlNodeType = XmlNodeType_XmlNodeType_EndElement; // island enum // gen:fed647ba25a6
pub const XmlNodeType_None: XmlNodeType = XmlNodeType_XmlNodeType_None; // island enum // gen:229687422a99
pub const XmlNodeType_Whitespace: XmlNodeType = XmlNodeType_XmlNodeType_Whitespace; // island enum // gen:4bf38d008f8d
pub const XmlNodeType_XmlDeclaration: XmlNodeType = XmlNodeType_XmlNodeType_XmlDeclaration; // island enum // gen:afdde7caa9fa
pub const _MCW_PC: u32 = 196608; // msvcrt-sys/src/bindgen_amd64.rs // gen:fdbc8ffbbe12
pub const _PC_24: u32 = 131072; // msvcrt-sys/src/bindgen_amd64.rs // gen:ed80f737ac43
pub const __WINE_DBCL_FIXME: __wine_debug_class = 0; // comctl32-rust/src/prelude.rs // gen:2780c6213b17
pub const __WINE_DBCL_TRACE: __wine_debug_class = 3; // activeds-rust/src/prelude.rs // gen:845fcd2ce5ae
extern "C" {
    pub fn _finite(x: f64) -> i32; // calc-rust/src/prelude.rs // gen:fbba3be37245
    pub fn _isnan(x: f64) -> i32; // calc-rust/src/prelude.rs // gen:0c9c3fe9a2cb
    pub fn bsearch( _Key: *const ::core::ffi::c_void, _Base: *const ::core::ffi::c_void, _NumOfElements: usize, _SizeOfElements: usize, _PtFuncCompare: ::core::option::Option< unsafe extern "C" fn( arg1: *const ::core::ffi::c_void, arg2: *const ::core::ffi::c_void, ) -> ::core::ffi::c_int, >, ) -> *mut ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:b704bd64482a
    pub fn calloc(_NumOfElements: usize, _SizeOfElements: usize) -> *mut ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:ac9fcfaa03b4
    pub fn fabs(x: f64) -> f64; // calc-rust/src/prelude.rs // gen:e1ed7df7f860
    pub fn fabsf(x: f32) -> f32; // cnt-rust/src/cabi/math.rs // gen:8d2f26542941
    pub fn free(_Memory: *mut ::core::ffi::c_void); // tftpd-rust/src/types_i386.rs // gen:129efe726342
    pub fn malloc(_Size: usize) -> *mut ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:0a85876e0f04
    pub fn qsort( _Base: *mut ::core::ffi::c_void, _NumOfElements: usize, _SizeOfElements: usize, _PtFuncCompare: ::core::option::Option< unsafe extern "C" fn( arg1: *const ::core::ffi::c_void, arg2: *const ::core::ffi::c_void, ) -> ::core::ffi::c_int, >, ); // tftpd-rust/src/types_i386.rs // gen:d097b5aa8efd
    pub fn realloc(_Memory: *mut ::core::ffi::c_void, _NewSize: usize) -> *mut ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:005a307f30f1
    pub fn ros_dbg_log( cls: ::core::ffi::c_uint, ch: *mut __wine_debug_channel, file: *const ::core::ffi::c_char, func: *const ::core::ffi::c_char, line: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ... ) -> ::core::ffi::c_int; // winegdi-rust/src/types_i386.rs // gen:3291f684b033
    pub fn strcat( _Dest: *mut ::core::ffi::c_char, _Source: *const ::core::ffi::c_char, ) -> *mut ::core::ffi::c_char; // tftpd-rust/src/types_i386.rs // gen:134112844821
    pub fn strrchr( _Str: *const ::core::ffi::c_char, _Ch: ::core::ffi::c_int, ) -> *const ::core::ffi::c_char; // tftpd-rust/src/types_i386.rs // gen:974115e27719
    #[link_name = "_snwprintf"]
    pub fn swprintf(s: *mut u16, n: usize, fmt: *const u16, ...) -> c_int; // comdlg32-rust/src/prelude.rs // gen:190a2356c9e8
    pub fn wcscmp(_Str1: *const u16, _Str2: *const u16) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs // gen:2fd78daa01b3
    pub fn wcslen(_Str: *const u16) -> usize; // tftpd-rust/src/types_i386.rs // gen:9965a43d4532
    pub fn wcstof(nptr: *const u16, endptr: *mut *mut u16) -> f32; // tftpd-rust/src/types_i386.rs // gen:f5b51d50c3a4
    pub fn wcstoul( _Str: *const u16, _EndPtr: *mut *mut u16, _Radix: ::core::ffi::c_int, ) -> ::core::ffi::c_ulong; // tftpd-rust/src/types_i386.rs // gen:5788f4464094
    pub fn wine_dbg_sprintf(format: *const ::core::ffi::c_char, ...) -> *const ::core::ffi::c_char; // winegdi-rust/src/types_i386.rs // gen:64f2d13938b7
}
extern "system" {
    pub fn BitBlt( hdcDest: HDC, xDest: INT, yDest: INT, cxDest: INT, cyDest: INT, hdcSrc: HDC, xSrc: INT, ySrc: INT, dwRop: DWORD, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:6e151f759486
    pub fn DeleteCriticalSection(arg1: PCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:7893eb6ab4e4
    pub fn EnterCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:b4d73724c7aa
    pub fn GetDC(arg1: HWND) -> HDC; // aclui-rust/src/types_i386.rs // gen:39c5b894d19a
    pub fn GetDeviceCaps(arg1: HDC, arg2: ::core::ffi::c_int) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:6d490a0cfd9b
    pub fn GetModuleFileNameA(hModule: HINSTANCE, lpFilename: LPSTR, nSize: DWORD) -> DWORD; // aclui-rust/src/types_i386.rs // gen:51bffb082f29
    pub fn GetObjectType(arg1: HGDIOBJ) -> DWORD; // aclui-rust/src/types_i386.rs // gen:431fb9ea4664
    pub fn InitOnceExecuteOnce( InitOnce: PINIT_ONCE, InitFn: PINIT_ONCE_FN, Parameter: PVOID, Context: *mut LPVOID, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:83c0e9b23bf1
    pub fn InitOnceInitialize(InitOnce: PINIT_ONCE); // shell32-rust/src/island_i386.rs // gen:0eaa17b79f5c
    pub fn InitializeCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:4cc9a88dd118
    pub fn IsWindow(arg1: HWND) -> BOOL; // aclui-rust/src/types_i386.rs // gen:40af86961eab
    pub fn LeaveCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:d32c25758174
    pub fn RegCloseKey(hKey: HKEY) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:d83c13224bef
    pub fn RegOpenKeyA(arg1: HKEY, arg2: LPCSTR, arg3: PHKEY) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:86e841a4c587
    pub fn RegQueryValueExA( hKey: HKEY, lpValueName: LPCSTR, lpReserved: LPDWORD, lpType: LPDWORD, lpData: LPBYTE, lpcbData: LPDWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:6bcb7f4421b5
    pub fn ReleaseDC(arg1: HWND, arg2: HDC) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:0952239cd2d2
    pub fn SetRectEmpty(arg1: LPRECT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:24dd6a6e6d13
}
// ==== end port resolve ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, RtlUnicodeStringPrintf, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbLengthW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfExW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};
pub use conutils_h::{AnsiText, Binary, CON_STREAM, CON_STREAM_MODE, CON_WRITE_FUNC, ConInitStdStreams, ConInitStdStreamsAndMode, ConMsgPrintf, ConMsgPuts, ConPrintf, ConPrintfV, ConPuts, ConResMsgPrintf, ConResMsgPrintfEx, ConResPrintf, ConResPrintfEx, ConResPrintfV, ConResPuts, ConResPutsEx, ConSetThreadUILanguage, ConStdStreamsSetCacheCodePage, ConStreamGetOSHandle, ConStreamInit, ConStreamInitEx, ConStreamSetCacheCodePage, ConStreamSetMode, ConStreamSetOSHandle, ConStreamWrite, ConWrite, INVALID_CP, K32LoadStringW, PCON_STREAM, StdErr, StdIn, StdOut, UTF16Text, UTF8Text, WideText, csStdErr, csStdIn, csStdOut};
pub use winelist_rust::{list_add_after, list_add_before, list_add_head, list_add_tail, list_count, list_empty, list_head, list_init, list_move_head, list_move_tail, list_next, list_prev, list_remove, list_tail};

// ==== port facts: constants evaluated by clang from the C headers (generated -- `rustconv port resolve`) ====
pub const D2DERR_INSUFFICIENT_BUFFER: HRESULT = 0x8007007A_u32 as HRESULT; // clang, effect.c
pub const DXGI_PRESENT_TEST: u32 = 1; // clang, hwnd_render_target.c
pub const FLT_MANT_DIG: i32 = 0x18; // clang, geometry.c
pub const M_PI: f64 = 3.14159265358979323846; // clang, factory.c
// ==== end port facts ====

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// builtin_description: c2rust, effect.c
#[derive(Copy, Clone)]
#[repr(C)]
pub struct builtin_description {
    pub clsid: *const CLSID,
    pub description: *const WCHAR,
}
// d2d_cdt_edge_next: c2rust, geometry.c
pub type d2d_cdt_edge_next = ::core::ffi::c_uint;
// d2d_figure: c2rust, geometry.c
#[derive(Copy, Clone)]
#[repr(C)]
pub struct d2d_figure {
    pub vertices: *mut D2D1_POINT_2F,
    pub vertices_size: size_t,
    pub vertex_types: *mut d2d_vertex_type,
    pub vertex_types_size: size_t,
    pub vertex_count: size_t,
    pub bezier_controls: *mut D2D1_POINT_2F,
    pub bezier_controls_size: size_t,
    pub bezier_control_count: size_t,
    pub original_bezier_controls: *mut D2D1_POINT_2F,
    pub original_bezier_controls_size: size_t,
    pub original_bezier_control_count: size_t,
    pub bounds: D2D1_RECT_F,
    pub flags: ::core::ffi::c_uint,
}
// d2d_vertex_type: c2rust, geometry.c
pub type d2d_vertex_type = ::core::ffi::c_uint;
// shape_info: c2rust, device.c
#[derive(Copy, Clone)]
#[repr(C)]
pub struct shape_info {
    pub shape_type: d2d_shape_type,
    pub il_desc: *const D3D11_INPUT_ELEMENT_DESC,
    pub il_element_count: ::core::ffi::c_uint,
    pub name: *const ::core::ffi::c_char,
    pub vs_code: *const ::core::ffi::c_char,
    pub vs_code_size: size_t,
}
// ==== end port local types ====

// ==== port externs: C functions declared outside the island -- c2rust signature, clang calling convention (generated -- `rustconv port resolve`) ====
extern "C" {
    pub fn _wcsdup(_Str: *const u16) -> *mut u16; // tftpd-rust/src/types_i386.rs
}
extern "system" {
    pub fn D3D10CreateDevice1(
        _: *mut IDXGIAdapter,
        _: D3D10_DRIVER_TYPE,
        _: HMODULE,
        _: UINT,
        _: D3D10_FEATURE_LEVEL1,
        _: UINT,
        _: *mut *mut ID3D10Device1,
    ) -> HRESULT; // factory.c
    pub fn D3DCompile(
        data: *const ::core::ffi::c_void,
        data_size: SIZE_T,
        filename: *const ::core::ffi::c_char,
        defines: *const D3D_SHADER_MACRO,
        include: *mut ID3DInclude,
        entrypoint: *const ::core::ffi::c_char,
        target: *const ::core::ffi::c_char,
        sflags: UINT,
        eflags: UINT,
        shader: *mut *mut ID3DBlob,
        error_messages: *mut *mut ID3DBlob,
    ) -> HRESULT; // device.c
}
pub use win32macros_rust::WINE_ERR as ERR; // sdk alias
pub use win32macros_rust::WINE_FIXME as FIXME; // sdk alias
pub use win32macros_rust::WINE_TRACE as TRACE; // sdk alias
pub use win32macros_rust::WINE_WARN as WARN; // sdk alias
pub use crate::prelude::_wcsdup as wcsdup; // sdk alias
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

// ==== port resolve: wine debug channels (generated) ====
pub type __wine_debug_class = ::core::ffi::c_int; // enum, wine/debug.h
#[repr(C)]
pub struct __wine_debug_channel { // wine/debug.h
    pub flags: ::core::ffi::c_uchar,
    pub name: [::core::ffi::c_char; 15],
}
pub static mut __wine_dbch_d2d: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x64\x32\x64\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch_winediag: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x77\x69\x6e\x65\x64\x69\x61\x67\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch___default: *mut __wine_debug_channel =
    unsafe { &raw mut __wine_dbch_d2d };
// ==== end wine debug channels ====

// ==== port resolve: INITGUID storage (generated) ====
#[no_mangle]
pub static IID_IDWriteFactory: GUID = GUID { Data1: 0xb859ee5a, Data2: 0xd838, Data3: 0x4b5b, Data4: [0xa2, 0xe8, 0x1a, 0xdc, 0x7d, 0x93, 0xdb, 0x48] };
#[no_mangle]
pub static IID_IDWriteFactory2: GUID = GUID { Data1: 0x0439fc60, Data2: 0xca44, Data3: 0x4994, Data4: [0x8d, 0xee, 0x3a, 0x9a, 0xf7, 0xb7, 0x32, 0xec] };
#[no_mangle]
pub static IID_IDWriteFontFace2: GUID = GUID { Data1: 0xd8b768ff, Data2: 0x64bc, Data3: 0x4e66, Data4: [0x98, 0x2b, 0xec, 0x8e, 0x87, 0xf6, 0x93, 0xf7] };
#[no_mangle]
pub static IID_IDWritePixelSnapping: GUID = GUID { Data1: 0xeaf3a2da, Data2: 0xecf4, Data3: 0x4d24, Data4: [0xb6, 0x44, 0xb3, 0x4f, 0x68, 0x42, 0x02, 0x4b] };
#[no_mangle]
pub static IID_IDWriteTextRenderer: GUID = GUID { Data1: 0xef8a8135, Data2: 0x5cc6, Data3: 0x45fe, Data4: [0x88, 0x25, 0xc5, 0xa0, 0x72, 0x4e, 0xb8, 0x19] };
// ==== end INITGUID storage ====

// ==== port resolve: cross-TU definitions (generated) ====
pub use crate::d2d1::device::d2d_d3d_create_render_target;
pub use crate::d2d1::device::d2d_device_add_indexed_object;
pub use crate::d2d1::device::d2d_device_get_indexed_object;
pub use crate::d2d1::device::d2d_device_init;
pub use crate::d2d1::geometry::d2d_ellipse_geometry_init;
pub use crate::d2d1::factory::d2d_factory_create_device;
pub use crate::d2d1::factory::d2d_factory_get_registered_effect;
pub use crate::d2d1::factory::d2d_factory_register_builtin_effect;
pub use crate::d2d1::geometry::d2d_geometry_group_init;
pub use crate::d2d1::hwnd_render_target::d2d_hwnd_render_target_init;
pub use crate::d2d1::geometry::d2d_path_geometry_init;
pub use crate::d2d1::geometry::d2d_rectangle_geometry_init;
pub use crate::d2d1::geometry::d2d_rounded_rectangle_geometry_init;
pub use crate::d2d1::state_block::d2d_state_block_init;
pub use crate::d2d1::stroke::d2d_stroke_style_init;
pub use crate::d2d1::geometry::d2d_transformed_geometry_init;
pub use crate::d2d1::wic_render_target::d2d_wic_render_target_init;
pub use crate::d2d1::device::unsafe_impl_from_ID2D1Device;
// ==== end cross-TU definitions ====

// ==== port macros: SDK header macros, lowered from the preprocessor's own expansion (generated -- re-run `rustconv port macros`) ====
#[macro_export] macro_rules! IsEqualIID { ($p0:expr, $p1:expr $(,)?) => { (((memcmp((($p0) as _), (($p1) as _), ((core::mem::size_of::<GUID>()) as _))) as isize == 0) as c_int) }; } // gen:aa85287a8771
#[macro_export] macro_rules! isinf { ($p0:expr $(,)?) => { ((((((((_finite((($p0) as double))) as isize == 0) as c_int)) as isize) != 0) && ((((((_isnan((($p0) as double))) as isize == 0) as c_int)) as isize) != 0)) as c_int) }; } // gen:1a9fd1ff1fc3
#[macro_export] macro_rules! max { ($p0:expr, $p1:expr $(,)?) => { (if ((($p0 > $p1) as c_int)) as isize != 0 { $p0 } else { $p1 }) }; } // gen:29bb71d79dfd
#[macro_export] macro_rules! min { ($p0:expr, $p1:expr $(,)?) => { (if ((($p0 < $p1) as c_int)) as isize != 0 { $p0 } else { $p1 }) }; } // gen:fb1d8a90940a
pub const D2DERR_EFFECT_IS_NOT_REGISTERED: HRESULT = ((0x88990028u32) as HRESULT); // gen:1ec0a9a1df3d
pub const D2DERR_INCOMPATIBLE_BRUSH_TYPES: HRESULT = ((0x88990018u32) as HRESULT); // gen:0441b16397c1
pub const D2DERR_INVALID_CALL: HRESULT = ((0x8899000Au32) as HRESULT); // gen:925874daea81
pub const D2DERR_INVALID_PROPERTY: HRESULT = ((0x88990029u32) as HRESULT); // gen:34a0183dbfb4
pub const D2DERR_INVALID_TARGET: HRESULT = ((0x88990024u32) as HRESULT); // gen:5bfe0b767208
pub const D2DERR_NO_SUBPROPERTIES: HRESULT = ((0x8899002Au32) as HRESULT); // gen:ff3e70ca73db
pub const D2DERR_TARGET_NOT_GDI_COMPATIBLE: HRESULT = ((0x8899001Au32) as HRESULT); // gen:4e0cbd6087db
pub const D2DERR_UNSUPPORTED_OPERATION: HRESULT = ((0x88990003u32) as HRESULT); // gen:093387915d0b
pub const D2DERR_UNSUPPORTED_PIXEL_FORMAT: HRESULT = ((0x88982F80u32) as HRESULT); // gen:d6f9de47d4e1
pub const D2DERR_WRONG_FACTORY: HRESULT = ((0x88990012u32) as HRESULT); // gen:e096dcf8d9d8
pub const D2DERR_WRONG_STATE: HRESULT = ((0x88990001u32) as HRESULT); // gen:f988b599e73f
pub const DXGI_STATUS_OCCLUDED: HRESULT = ((0x087A0001) as HRESULT); // gen:3d067dc048df
pub const E_FAIL: HRESULT = ((0x80004005u32) as HRESULT); // gen:1275c1cb9e8d
pub const E_INVALIDARG: HRESULT = ((0x80070057u32) as HRESULT); // gen:cd8a52171603
pub const E_NOINTERFACE: HRESULT = ((0x80004002u32) as HRESULT); // gen:80daa5b2ffa6
pub const E_NOTIMPL: HRESULT = ((0x80004001u32) as HRESULT); // gen:cbf314acc21c
pub const E_OUTOFMEMORY: HRESULT = ((0x8007000Eu32) as HRESULT); // gen:98bee37aa995
pub const E_UNEXPECTED: HRESULT = ((0x8000FFFFu32) as HRESULT); // gen:c1fe647c5e73
pub const HKEY_CURRENT_USER: HKEY = ((((((0x80000001u32) as LONG)) as LONG_PTR)) as HKEY); // gen:f003d9cba1a1
#[inline] // gen:68999904a3cd
pub unsafe fn ID2D1Bitmap1_AddRef(This: *mut ID2D1Bitmap1) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:540b156073d1
pub unsafe fn ID2D1Bitmap1_Release(This: *mut ID2D1Bitmap1) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:c72169df4046
pub unsafe fn ID2D1BitmapBrush1_AddRef(This: *mut ID2D1BitmapBrush1) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:ebb2c8683996
pub unsafe fn ID2D1BitmapBrush_Release(This: *mut ID2D1BitmapBrush) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:74efb80db26a
pub unsafe fn ID2D1BitmapRenderTarget_AddRef(This: *mut ID2D1BitmapRenderTarget) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:a604f6a7c647
pub unsafe fn ID2D1Bitmap_AddRef(This: *mut ID2D1Bitmap) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:3f6c0bfdd643
pub unsafe fn ID2D1Bitmap_GetPixelSize(This: *mut ID2D1Bitmap) -> D2D1_SIZE_U { let mut __ret: D2D1_SIZE_U = core::mem::zeroed(); *((*(*This).lpVtbl).GetPixelSize.unwrap_unchecked())(This, &mut __ret) } // widl C wrapper (struct return)
#[inline] // gen:698dda61dbda
pub unsafe fn ID2D1Bitmap_GetSize(This: *mut ID2D1Bitmap) -> D2D1_SIZE_F { let mut __ret: D2D1_SIZE_F = core::mem::zeroed(); *((*(*This).lpVtbl).GetSize.unwrap_unchecked())(This, &mut __ret) } // widl C wrapper (struct return)
#[inline] // gen:6243c5ad6a33
pub unsafe fn ID2D1Bitmap_Release(This: *mut ID2D1Bitmap) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:a352328ffeff
pub unsafe fn ID2D1BlendTransform_AddRef(This: *mut ID2D1BlendTransform) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:37228971e2b7
pub unsafe fn ID2D1BorderTransform_AddRef(This: *mut ID2D1BorderTransform) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:999e7e336e2f
pub unsafe fn ID2D1BoundsAdjustmentTransform_AddRef(This: *mut ID2D1BoundsAdjustmentTransform) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:a6472f386882
pub unsafe fn ID2D1Brush_AddRef(This: *mut ID2D1Brush) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:5b9b889d0645
pub unsafe fn ID2D1Brush_Release(This: *mut ID2D1Brush) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:2652070e3882
pub unsafe fn ID2D1CommandList_AddRef(This: *mut ID2D1CommandList) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:2f7a02241af5
pub unsafe fn ID2D1CommandSink1_Release(This: *mut ID2D1CommandSink1) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:ffc2521498c6
pub unsafe fn ID2D1CommandSink1_SetPrimitiveBlend1(This: *mut ID2D1CommandSink1, primitive_blend: D2D1_PRIMITIVE_BLEND) -> HRESULT { ((*(*This).lpVtbl).SetPrimitiveBlend1.unwrap_unchecked())(This, primitive_blend) } // widl C wrapper
#[inline] // gen:7ecee9ff50fc
pub unsafe fn ID2D1CommandSink4_Release(This: *mut ID2D1CommandSink4) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:1708d7c595e2
pub unsafe fn ID2D1CommandSink4_SetPrimitiveBlend2(This: *mut ID2D1CommandSink4, primitive_blend: D2D1_PRIMITIVE_BLEND) -> HRESULT { ((*(*This).lpVtbl).SetPrimitiveBlend2.unwrap_unchecked())(This, primitive_blend) } // widl C wrapper
#[inline] // gen:5503e86aea5b
pub unsafe fn ID2D1CommandSink_BeginDraw(This: *mut ID2D1CommandSink) -> HRESULT { ((*(*This).lpVtbl).BeginDraw.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:015b3bbf8b89
pub unsafe fn ID2D1CommandSink_Clear(This: *mut ID2D1CommandSink, color: *const D2D1_COLOR_F) -> HRESULT { ((*(*This).lpVtbl).Clear.unwrap_unchecked())(This, color) } // widl C wrapper
#[inline] // gen:3efa02eaee26
pub unsafe fn ID2D1CommandSink_DrawBitmap(This: *mut ID2D1CommandSink, bitmap: *mut ID2D1Bitmap, dst_rect: *const D2D1_RECT_F, opacity: f32, interpolation_mode: D2D1_INTERPOLATION_MODE, src_rect: *const D2D1_RECT_F, perspective_transform: *const D2D1_MATRIX_4X4_F) -> HRESULT { ((*(*This).lpVtbl).DrawBitmap.unwrap_unchecked())(This, bitmap, dst_rect, opacity, interpolation_mode, src_rect, perspective_transform) } // widl C wrapper
#[inline] // gen:694d8c2cd0a6
pub unsafe fn ID2D1CommandSink_DrawGeometry(This: *mut ID2D1CommandSink, geometry: *mut ID2D1Geometry, brush: *mut ID2D1Brush, stroke_width: f32, stroke_style: *mut ID2D1StrokeStyle) -> HRESULT { ((*(*This).lpVtbl).DrawGeometry.unwrap_unchecked())(This, geometry, brush, stroke_width, stroke_style) } // widl C wrapper
#[inline] // gen:cf219c0bebb3
pub unsafe fn ID2D1CommandSink_DrawGlyphRun(This: *mut ID2D1CommandSink, baseline_origin: D2D1_POINT_2F, glyph_run: *const DWRITE_GLYPH_RUN, glyph_run_desc: *const DWRITE_GLYPH_RUN_DESCRIPTION, brush: *mut ID2D1Brush, measuring_mode: DWRITE_MEASURING_MODE) -> HRESULT { ((*(*This).lpVtbl).DrawGlyphRun.unwrap_unchecked())(This, baseline_origin, glyph_run, glyph_run_desc, brush, measuring_mode) } // widl C wrapper
#[inline] // gen:4c5acb9fed94
pub unsafe fn ID2D1CommandSink_DrawImage(This: *mut ID2D1CommandSink, image: *mut ID2D1Image, target_offset: *const D2D1_POINT_2F, image_rect: *const D2D1_RECT_F, interpolation_mode: D2D1_INTERPOLATION_MODE, composite_mode: D2D1_COMPOSITE_MODE) -> HRESULT { ((*(*This).lpVtbl).DrawImage.unwrap_unchecked())(This, image, target_offset, image_rect, interpolation_mode, composite_mode) } // widl C wrapper
#[inline] // gen:d37e6f42c2b1
pub unsafe fn ID2D1CommandSink_DrawLine(This: *mut ID2D1CommandSink, p0: D2D1_POINT_2F, p1: D2D1_POINT_2F, brush: *mut ID2D1Brush, stroke_width: f32, stroke_style: *mut ID2D1StrokeStyle) -> HRESULT { ((*(*This).lpVtbl).DrawLine.unwrap_unchecked())(This, p0, p1, brush, stroke_width, stroke_style) } // widl C wrapper
#[inline] // gen:61e0dae9df45
pub unsafe fn ID2D1CommandSink_DrawRectangle(This: *mut ID2D1CommandSink, rect: *const D2D1_RECT_F, brush: *mut ID2D1Brush, stroke_width: f32, stroke_style: *mut ID2D1StrokeStyle) -> HRESULT { ((*(*This).lpVtbl).DrawRectangle.unwrap_unchecked())(This, rect, brush, stroke_width, stroke_style) } // widl C wrapper
#[inline] // gen:0307bc12984c
pub unsafe fn ID2D1CommandSink_EndDraw(This: *mut ID2D1CommandSink) -> HRESULT { ((*(*This).lpVtbl).EndDraw.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:f918b14a8a0f
pub unsafe fn ID2D1CommandSink_FillGeometry(This: *mut ID2D1CommandSink, geometry: *mut ID2D1Geometry, brush: *mut ID2D1Brush, opacity_brush: *mut ID2D1Brush) -> HRESULT { ((*(*This).lpVtbl).FillGeometry.unwrap_unchecked())(This, geometry, brush, opacity_brush) } // widl C wrapper
#[inline] // gen:0a5f7b95d8fc
pub unsafe fn ID2D1CommandSink_FillMesh(This: *mut ID2D1CommandSink, mesh: *mut ID2D1Mesh, brush: *mut ID2D1Brush) -> HRESULT { ((*(*This).lpVtbl).FillMesh.unwrap_unchecked())(This, mesh, brush) } // widl C wrapper
#[inline] // gen:edfa0374653b
pub unsafe fn ID2D1CommandSink_FillOpacityMask(This: *mut ID2D1CommandSink, bitmap: *mut ID2D1Bitmap, brush: *mut ID2D1Brush, dst_rect: *const D2D1_RECT_F, src_rect: *const D2D1_RECT_F) -> HRESULT { ((*(*This).lpVtbl).FillOpacityMask.unwrap_unchecked())(This, bitmap, brush, dst_rect, src_rect) } // widl C wrapper
#[inline] // gen:af1c71adea1a
pub unsafe fn ID2D1CommandSink_FillRectangle(This: *mut ID2D1CommandSink, rect: *const D2D1_RECT_F, brush: *mut ID2D1Brush) -> HRESULT { ((*(*This).lpVtbl).FillRectangle.unwrap_unchecked())(This, rect, brush) } // widl C wrapper
#[inline] // gen:063f861384e3
pub unsafe fn ID2D1CommandSink_PopAxisAlignedClip(This: *mut ID2D1CommandSink) -> HRESULT { ((*(*This).lpVtbl).PopAxisAlignedClip.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:65d925f9aa94
pub unsafe fn ID2D1CommandSink_PopLayer(This: *mut ID2D1CommandSink) -> HRESULT { ((*(*This).lpVtbl).PopLayer.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:e6a03de7202b
pub unsafe fn ID2D1CommandSink_PushAxisAlignedClip(This: *mut ID2D1CommandSink, clip_rect: *const D2D1_RECT_F, antialias_mode: D2D1_ANTIALIAS_MODE) -> HRESULT { ((*(*This).lpVtbl).PushAxisAlignedClip.unwrap_unchecked())(This, clip_rect, antialias_mode) } // widl C wrapper
#[inline] // gen:b1185289ff3b
pub unsafe fn ID2D1CommandSink_PushLayer(This: *mut ID2D1CommandSink, layer_parameters: *const D2D1_LAYER_PARAMETERS1, layer: *mut ID2D1Layer) -> HRESULT { ((*(*This).lpVtbl).PushLayer.unwrap_unchecked())(This, layer_parameters, layer) } // widl C wrapper
#[inline] // gen:68d9cac552ee
pub unsafe fn ID2D1CommandSink_QueryInterface(This: *mut ID2D1CommandSink, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:60dcb8d6dd0c
pub unsafe fn ID2D1CommandSink_SetAntialiasMode(This: *mut ID2D1CommandSink, antialias_mode: D2D1_ANTIALIAS_MODE) -> HRESULT { ((*(*This).lpVtbl).SetAntialiasMode.unwrap_unchecked())(This, antialias_mode) } // widl C wrapper
#[inline] // gen:c6b5b665cdf2
pub unsafe fn ID2D1CommandSink_SetPrimitiveBlend(This: *mut ID2D1CommandSink, primitive_blend: D2D1_PRIMITIVE_BLEND) -> HRESULT { ((*(*This).lpVtbl).SetPrimitiveBlend.unwrap_unchecked())(This, primitive_blend) } // widl C wrapper
#[inline] // gen:c7db92a4dfb0
pub unsafe fn ID2D1CommandSink_SetTags(This: *mut ID2D1CommandSink, tag1: D2D1_TAG, tag2: D2D1_TAG) -> HRESULT { ((*(*This).lpVtbl).SetTags.unwrap_unchecked())(This, tag1, tag2) } // widl C wrapper
#[inline] // gen:0a7ce981da38
pub unsafe fn ID2D1CommandSink_SetTextAntialiasMode(This: *mut ID2D1CommandSink, antialias_mode: D2D1_TEXT_ANTIALIAS_MODE) -> HRESULT { ((*(*This).lpVtbl).SetTextAntialiasMode.unwrap_unchecked())(This, antialias_mode) } // widl C wrapper
#[inline] // gen:773d8b21c1a4
pub unsafe fn ID2D1CommandSink_SetTextRenderingParams(This: *mut ID2D1CommandSink, text_rendering_params: *mut IDWriteRenderingParams) -> HRESULT { ((*(*This).lpVtbl).SetTextRenderingParams.unwrap_unchecked())(This, text_rendering_params) } // widl C wrapper
#[inline] // gen:d75dd0c21a46
pub unsafe fn ID2D1CommandSink_SetTransform(This: *mut ID2D1CommandSink, transform: *const D2D1_MATRIX_3X2_F) -> HRESULT { ((*(*This).lpVtbl).SetTransform.unwrap_unchecked())(This, transform) } // widl C wrapper
#[inline] // gen:6e19ae486caf
pub unsafe fn ID2D1CommandSink_SetUnitMode(This: *mut ID2D1CommandSink, unit_mode: D2D1_UNIT_MODE) -> HRESULT { ((*(*This).lpVtbl).SetUnitMode.unwrap_unchecked())(This, unit_mode) } // widl C wrapper
#[inline] // gen:b919a05aa602
pub unsafe fn ID2D1DCRenderTarget_AddRef(This: *mut ID2D1DCRenderTarget) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:7762878de799
pub unsafe fn ID2D1Device1_GetFactory(This: *mut ID2D1Device1, factory: *mut *mut ID2D1Factory) { ((*(*This).lpVtbl).GetFactory.unwrap_unchecked())(This, factory) } // widl C wrapper
#[inline] // gen:01a2229c5976
pub unsafe fn ID2D1Device6_AddRef(This: *mut ID2D1Device6) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:085905ca6b5c
pub unsafe fn ID2D1Device6_QueryInterface(This: *mut ID2D1Device6, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:5b6405357189
pub unsafe fn ID2D1Device6_Release(This: *mut ID2D1Device6) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:712a983b18fe
pub unsafe fn ID2D1DeviceContext1_DrawTextLayout(This: *mut ID2D1DeviceContext1, origin: D2D1_POINT_2F, layout: *mut IDWriteTextLayout, brush: *mut ID2D1Brush, options: D2D1_DRAW_TEXT_OPTIONS) { ((*(*This).lpVtbl).DrawTextLayout.unwrap_unchecked())(This, origin, layout, brush, options) } // widl C wrapper
#[inline] // gen:ace80da9b438
pub unsafe fn ID2D1DeviceContext6_AddRef(This: *mut ID2D1DeviceContext6) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:237008802a9d
pub unsafe fn ID2D1DeviceContext6_CreateBitmapFromDxgiSurface(This: *mut ID2D1DeviceContext6, surface: *mut IDXGISurface, desc: *const D2D1_BITMAP_PROPERTIES1, bitmap: *mut *mut ID2D1Bitmap1) -> HRESULT { ((*(*This).lpVtbl).CreateBitmapFromDxgiSurface.unwrap_unchecked())(This, surface, desc, bitmap) } // widl C wrapper
#[inline] // gen:bd911fc08980
pub unsafe fn ID2D1DeviceContext6_CreateColorContext(This: *mut ID2D1DeviceContext6, space: D2D1_COLOR_SPACE, profile: *const BYTE, profile_size: UINT32, color_context: *mut *mut ID2D1ColorContext) -> HRESULT { ((*(*This).lpVtbl).CreateColorContext.unwrap_unchecked())(This, space, profile, profile_size, color_context) } // widl C wrapper
#[inline] // gen:e7d281f4573c
pub unsafe fn ID2D1DeviceContext6_CreateColorContextFromFilename(This: *mut ID2D1DeviceContext6, filename: *const WCHAR, color_context: *mut *mut ID2D1ColorContext) -> HRESULT { ((*(*This).lpVtbl).CreateColorContextFromFilename.unwrap_unchecked())(This, filename, color_context) } // widl C wrapper
#[inline] // gen:99967aa8a8f2
pub unsafe fn ID2D1DeviceContext6_CreateColorContextFromWicColorContext(This: *mut ID2D1DeviceContext6, wic_color_context: *mut IWICColorContext, color_context: *mut *mut ID2D1ColorContext) -> HRESULT { ((*(*This).lpVtbl).CreateColorContextFromWicColorContext.unwrap_unchecked())(This, wic_color_context, color_context) } // widl C wrapper
#[inline] // gen:af8de59b6688
pub unsafe fn ID2D1DeviceContext6_CreateEffect(This: *mut ID2D1DeviceContext6, effect_id: *const CLSID, effect: *mut *mut ID2D1Effect) -> HRESULT { ((*(*This).lpVtbl).CreateEffect.unwrap_unchecked())(This, effect_id, effect) } // widl C wrapper
#[inline] // gen:40d9b3e70ad0
pub unsafe fn ID2D1DeviceContext6_DrawGeometry(This: *mut ID2D1DeviceContext6, geometry: *mut ID2D1Geometry, brush: *mut ID2D1Brush, stroke_width: f32, stroke_style: *mut ID2D1StrokeStyle) { ((*(*This).lpVtbl).DrawGeometry.unwrap_unchecked())(This, geometry, brush, stroke_width, stroke_style) } // widl C wrapper
#[inline] // gen:6aac0c7b5686
pub unsafe fn ID2D1DeviceContext6_FillGeometry(This: *mut ID2D1DeviceContext6, geometry: *mut ID2D1Geometry, brush: *mut ID2D1Brush, opacity_brush: *mut ID2D1Brush) { ((*(*This).lpVtbl).FillGeometry.unwrap_unchecked())(This, geometry, brush, opacity_brush) } // widl C wrapper
#[inline] // gen:3df3f9982c07
pub unsafe fn ID2D1DeviceContext6_GetDpi(This: *mut ID2D1DeviceContext6, dpi_x: *mut f32, dpi_y: *mut f32) { ((*(*This).lpVtbl).GetDpi.unwrap_unchecked())(This, dpi_x, dpi_y) } // widl C wrapper
#[inline] // gen:cc0fb1bdf1cf
pub unsafe fn ID2D1DeviceContext6_IsBufferPrecisionSupported(This: *mut ID2D1DeviceContext6, buffer_precision: D2D1_BUFFER_PRECISION) -> BOOL { ((*(*This).lpVtbl).IsBufferPrecisionSupported.unwrap_unchecked())(This, buffer_precision) } // widl C wrapper
#[inline] // gen:5241ffd1b856
pub unsafe fn ID2D1DeviceContext6_QueryInterface(This: *mut ID2D1DeviceContext6, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:9681e94033a3
pub unsafe fn ID2D1DeviceContext6_Release(This: *mut ID2D1DeviceContext6) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:c3a210438949
pub unsafe fn ID2D1DeviceContext6_SetDpi(This: *mut ID2D1DeviceContext6, dpi_x: f32, dpi_y: f32) { ((*(*This).lpVtbl).SetDpi.unwrap_unchecked())(This, dpi_x, dpi_y) } // widl C wrapper
#[inline] // gen:9ec6cfc8c155
pub unsafe fn ID2D1DeviceContext6_SetTarget(This: *mut ID2D1DeviceContext6, target: *mut ID2D1Image) { ((*(*This).lpVtbl).SetTarget.unwrap_unchecked())(This, target) } // widl C wrapper
#[inline] // gen:d7033c1c113d
pub unsafe fn ID2D1DeviceContext_CreateBitmap(This: *mut ID2D1DeviceContext, size: D2D1_SIZE_U, src_data: *const ::core::ffi::c_void, pitch: UINT32, desc: *const D2D1_BITMAP_PROPERTIES1, bitmap: *mut *mut ID2D1Bitmap1) -> HRESULT { ((*(*This).lpVtbl).ID2D1DeviceContext_CreateBitmap.unwrap_unchecked())(This, size, src_data, pitch, desc, bitmap) } // widl C wrapper
#[inline] // gen:4bdcf996ab7c
pub unsafe fn ID2D1DeviceContext_CreateBitmapBrush(This: *mut ID2D1DeviceContext, bitmap: *mut ID2D1Bitmap, bitmap_brush_desc: *const D2D1_BITMAP_BRUSH_PROPERTIES1, brush_desc: *const D2D1_BRUSH_PROPERTIES, bitmap_brush: *mut *mut ID2D1BitmapBrush1) -> HRESULT { ((*(*This).lpVtbl).ID2D1DeviceContext_CreateBitmapBrush.unwrap_unchecked())(This, bitmap, bitmap_brush_desc, brush_desc, bitmap_brush) } // widl C wrapper
#[inline] // gen:366ff8a9acc1
pub unsafe fn ID2D1DeviceContext_CreateBitmapFromDxgiSurface(This: *mut ID2D1DeviceContext, surface: *mut IDXGISurface, desc: *const D2D1_BITMAP_PROPERTIES1, bitmap: *mut *mut ID2D1Bitmap1) -> HRESULT { ((*(*This).lpVtbl).CreateBitmapFromDxgiSurface.unwrap_unchecked())(This, surface, desc, bitmap) } // widl C wrapper
#[inline] // gen:58df7c39ee5c
pub unsafe fn ID2D1DeviceContext_CreateImageBrush(This: *mut ID2D1DeviceContext, image: *mut ID2D1Image, image_brush_desc: *const D2D1_IMAGE_BRUSH_PROPERTIES, brush_desc: *const D2D1_BRUSH_PROPERTIES, brush: *mut *mut ID2D1ImageBrush) -> HRESULT { ((*(*This).lpVtbl).CreateImageBrush.unwrap_unchecked())(This, image, image_brush_desc, brush_desc, brush) } // widl C wrapper
#[inline] // gen:db7674c1c8d8
pub unsafe fn ID2D1DeviceContext_CreateLinearGradientBrush(This: *mut ID2D1DeviceContext, gradient_brush_desc: *const D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES, brush_desc: *const D2D1_BRUSH_PROPERTIES, gradient: *mut ID2D1GradientStopCollection, brush: *mut *mut ID2D1LinearGradientBrush) -> HRESULT { ((*(*This).lpVtbl).CreateLinearGradientBrush.unwrap_unchecked())(This, gradient_brush_desc, brush_desc, gradient, brush) } // widl C wrapper
#[inline] // gen:e3296192ee49
pub unsafe fn ID2D1DeviceContext_CreateRadialGradientBrush(This: *mut ID2D1DeviceContext, gradient_brush_desc: *const D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES, brush_desc: *const D2D1_BRUSH_PROPERTIES, gradient: *mut ID2D1GradientStopCollection, brush: *mut *mut ID2D1RadialGradientBrush) -> HRESULT { ((*(*This).lpVtbl).CreateRadialGradientBrush.unwrap_unchecked())(This, gradient_brush_desc, brush_desc, gradient, brush) } // widl C wrapper
#[inline] // gen:90a03f0f4593
pub unsafe fn ID2D1DeviceContext_CreateSolidColorBrush(This: *mut ID2D1DeviceContext, color: *const D2D1_COLOR_F, desc: *const D2D1_BRUSH_PROPERTIES, brush: *mut *mut ID2D1SolidColorBrush) -> HRESULT { ((*(*This).lpVtbl).CreateSolidColorBrush.unwrap_unchecked())(This, color, desc, brush) } // widl C wrapper
#[inline] // gen:e4954ddfd698
pub unsafe fn ID2D1DeviceContext_Release(This: *mut ID2D1DeviceContext) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:24e9fcfbfe45
pub unsafe fn ID2D1DeviceContext_SetTarget(This: *mut ID2D1DeviceContext, target: *mut ID2D1Image) { ((*(*This).lpVtbl).SetTarget.unwrap_unchecked())(This, target) } // widl C wrapper
#[inline] // gen:4b9de04e0f52
pub unsafe fn ID2D1Device_AddRef(This: *mut ID2D1Device) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:da127100f000
pub unsafe fn ID2D1Device_Release(This: *mut ID2D1Device) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:54497a1076a8
pub unsafe fn ID2D1DrawInfo_AddRef(This: *mut ID2D1DrawInfo) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:61330b0cdc3a
pub unsafe fn ID2D1DrawInfo_Release(This: *mut ID2D1DrawInfo) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:1189422fcb37
pub unsafe fn ID2D1DrawTransform_Release(This: *mut ID2D1DrawTransform) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:8588c501bb94
pub unsafe fn ID2D1DrawTransform_SetDrawInfo(This: *mut ID2D1DrawTransform, info: *mut ID2D1DrawInfo) -> HRESULT { ((*(*This).lpVtbl).SetDrawInfo.unwrap_unchecked())(This, info) } // widl C wrapper
#[inline] // gen:aaad17019f6f
pub unsafe fn ID2D1DrawingStateBlock1_AddRef(This: *mut ID2D1DrawingStateBlock1) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:0ee623160b79
pub unsafe fn ID2D1EffectContext_AddRef(This: *mut ID2D1EffectContext) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:988f8c8ebcec
pub unsafe fn ID2D1EffectContext_Release(This: *mut ID2D1EffectContext) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:360e09099f02
pub unsafe fn ID2D1EffectImpl_AddRef(This: *mut ID2D1EffectImpl) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:0cd00774e77e
pub unsafe fn ID2D1EffectImpl_Initialize(This: *mut ID2D1EffectImpl, context: *mut ID2D1EffectContext, graph: *mut ID2D1TransformGraph) -> HRESULT { ((*(*This).lpVtbl).Initialize.unwrap_unchecked())(This, context, graph) } // widl C wrapper
#[inline] // gen:5fbeb8f2f271
pub unsafe fn ID2D1EffectImpl_Release(This: *mut ID2D1EffectImpl) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:12b8af5524ac
pub unsafe fn ID2D1EffectImpl_SetGraph(This: *mut ID2D1EffectImpl, graph: *mut ID2D1TransformGraph) -> HRESULT { ((*(*This).lpVtbl).SetGraph.unwrap_unchecked())(This, graph) } // widl C wrapper
#[inline] // gen:f9bb3c040f40
pub unsafe fn ID2D1Effect_AddRef(This: *mut ID2D1Effect) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:c58ecec4f457
pub unsafe fn ID2D1Effect_Release(This: *mut ID2D1Effect) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:7a0dc0b64f1c
pub unsafe fn ID2D1EllipseGeometry_AddRef(This: *mut ID2D1EllipseGeometry) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:a308a676642b
pub unsafe fn ID2D1EllipseGeometry_Release(This: *mut ID2D1EllipseGeometry) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:f1a1635920ef
pub unsafe fn ID2D1Factory1_AddRef(This: *mut ID2D1Factory1) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:7f20f504da85
pub unsafe fn ID2D1Factory1_CreateDevice(This: *mut ID2D1Factory1, dxgi_device: *mut IDXGIDevice, device: *mut *mut ID2D1Device) -> HRESULT { ((*(*This).lpVtbl).CreateDevice.unwrap_unchecked())(This, dxgi_device, device) } // widl C wrapper
#[inline] // gen:39d149074b61
pub unsafe fn ID2D1Factory1_GetDesktopDpi(This: *mut ID2D1Factory1, dpi_x: *mut f32, dpi_y: *mut f32) { ((*(*This).lpVtbl).GetDesktopDpi.unwrap_unchecked())(This, dpi_x, dpi_y) } // widl C wrapper
#[inline] // gen:9156eb261bb5
pub unsafe fn ID2D1Factory1_Release(This: *mut ID2D1Factory1) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:a02953fa529d
pub unsafe fn ID2D1Factory7_AddRef(This: *mut ID2D1Factory7) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:d2bdbef84c3e
pub unsafe fn ID2D1Factory7_QueryInterface(This: *mut ID2D1Factory7, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:aa03f5c62920
pub unsafe fn ID2D1Factory7_Release(This: *mut ID2D1Factory7) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:8ca82673c8bf
pub unsafe fn ID2D1Factory_AddRef(This: *mut ID2D1Factory) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:d0a1dc60562c
pub unsafe fn ID2D1Factory_CreateEllipseGeometry(This: *mut ID2D1Factory, ellipse: *const D2D1_ELLIPSE, geometry: *mut *mut ID2D1EllipseGeometry) -> HRESULT { ((*(*This).lpVtbl).CreateEllipseGeometry.unwrap_unchecked())(This, ellipse, geometry) } // widl C wrapper
#[inline] // gen:11ec5a2b7098
pub unsafe fn ID2D1Factory_CreatePathGeometry(This: *mut ID2D1Factory, geometry: *mut *mut ID2D1PathGeometry) -> HRESULT { ((*(*This).lpVtbl).CreatePathGeometry.unwrap_unchecked())(This, geometry) } // widl C wrapper
#[inline] // gen:a295432329fe
pub unsafe fn ID2D1Factory_CreateRectangleGeometry(This: *mut ID2D1Factory, rect: *const D2D1_RECT_F, geometry: *mut *mut ID2D1RectangleGeometry) -> HRESULT { ((*(*This).lpVtbl).CreateRectangleGeometry.unwrap_unchecked())(This, rect, geometry) } // widl C wrapper
#[inline] // gen:ef6853ed47c4
pub unsafe fn ID2D1Factory_CreateRoundedRectangleGeometry(This: *mut ID2D1Factory, rect: *const D2D1_ROUNDED_RECT, geometry: *mut *mut ID2D1RoundedRectangleGeometry) -> HRESULT { ((*(*This).lpVtbl).CreateRoundedRectangleGeometry.unwrap_unchecked())(This, rect, geometry) } // widl C wrapper
#[inline] // gen:036ea23c1c1f
pub unsafe fn ID2D1Factory_Release(This: *mut ID2D1Factory) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:54cf93b44791
pub unsafe fn ID2D1GdiInteropRenderTarget_AddRef(This: *mut ID2D1GdiInteropRenderTarget) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:e5108b5a4727
pub unsafe fn ID2D1GeometryGroup_AddRef(This: *mut ID2D1GeometryGroup) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:3495a2f70411
pub unsafe fn ID2D1GeometrySink_AddLine(This: *mut ID2D1GeometrySink, point: D2D1_POINT_2F) { ((*(*This).lpVtbl).AddLine.unwrap_unchecked())(This, point) } // widl C wrapper
#[inline] // gen:b78664ab2bfb
pub unsafe fn ID2D1GeometrySink_AddQuadraticBeziers(This: *mut ID2D1GeometrySink, beziers: *const D2D1_QUADRATIC_BEZIER_SEGMENT, bezier_count: UINT32) { ((*(*This).lpVtbl).AddQuadraticBeziers.unwrap_unchecked())(This, beziers, bezier_count) } // widl C wrapper
#[inline] // gen:d0936d31bcf0
pub unsafe fn ID2D1GeometrySink_AddRef(This: *mut ID2D1GeometrySink) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:71b1f7ee297d
pub unsafe fn ID2D1GeometrySink_BeginFigure(This: *mut ID2D1GeometrySink, startPoint: D2D1_POINT_2F, figureBegin: D2D1_FIGURE_BEGIN) { ((*(*This).lpVtbl).BeginFigure.unwrap_unchecked())(This, startPoint, figureBegin) } // widl C wrapper
#[inline] // gen:bde8a2964d7d
pub unsafe fn ID2D1GeometrySink_Close(This: *mut ID2D1GeometrySink) -> HRESULT { ((*(*This).lpVtbl).Close.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:33121bab204f
pub unsafe fn ID2D1GeometrySink_EndFigure(This: *mut ID2D1GeometrySink, figureEnd: D2D1_FIGURE_END) { ((*(*This).lpVtbl).EndFigure.unwrap_unchecked())(This, figureEnd) } // widl C wrapper
#[inline] // gen:931ce94c4c6b
pub unsafe fn ID2D1GeometrySink_Release(This: *mut ID2D1GeometrySink) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:d285d2eb108e
pub unsafe fn ID2D1Geometry_AddRef(This: *mut ID2D1Geometry) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:fe69427a2bd3
pub unsafe fn ID2D1Geometry_FillContainsPoint(This: *mut ID2D1Geometry, point: D2D1_POINT_2F, transform: *const D2D1_MATRIX_3X2_F, tolerance: f32, contains: *mut BOOL) -> HRESULT { ((*(*This).lpVtbl).FillContainsPoint.unwrap_unchecked())(This, point, transform, tolerance, contains) } // widl C wrapper
#[inline] // gen:962adf4e7fe0
pub unsafe fn ID2D1Geometry_GetBounds(This: *mut ID2D1Geometry, transform: *const D2D1_MATRIX_3X2_F, bounds: *mut D2D1_RECT_F) -> HRESULT { ((*(*This).lpVtbl).GetBounds.unwrap_unchecked())(This, transform, bounds) } // widl C wrapper
#[inline] // gen:92ef91a905b6
pub unsafe fn ID2D1Geometry_Release(This: *mut ID2D1Geometry) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:7f27387fb202
pub unsafe fn ID2D1Geometry_Simplify(This: *mut ID2D1Geometry, option: D2D1_GEOMETRY_SIMPLIFICATION_OPTION, transform: *const D2D1_MATRIX_3X2_F, tolerance: f32, sink: *mut ID2D1SimplifiedGeometrySink) -> HRESULT { ((*(*This).lpVtbl).Simplify.unwrap_unchecked())(This, option, transform, tolerance, sink) } // widl C wrapper
#[inline] // gen:4e90470c3244
pub unsafe fn ID2D1Geometry_StrokeContainsPoint(This: *mut ID2D1Geometry, point: D2D1_POINT_2F, stroke_width: f32, stroke_style: *mut ID2D1StrokeStyle, transform: *const D2D1_MATRIX_3X2_F, tolerance: f32, contains: *mut BOOL) -> HRESULT { ((*(*This).lpVtbl).StrokeContainsPoint.unwrap_unchecked())(This, point, stroke_width, stroke_style, transform, tolerance, contains) } // widl C wrapper
#[inline] // gen:50c25eea913f
pub unsafe fn ID2D1GradientStopCollection_AddRef(This: *mut ID2D1GradientStopCollection) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:19dc45d5f786
pub unsafe fn ID2D1GradientStopCollection_Release(This: *mut ID2D1GradientStopCollection) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:2f87adea3622
pub unsafe fn ID2D1HwndRenderTarget_AddRef(This: *mut ID2D1HwndRenderTarget) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:6a608f702e71
pub unsafe fn ID2D1ImageBrush_AddRef(This: *mut ID2D1ImageBrush) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:0575121cad63
pub unsafe fn ID2D1Image_AddRef(This: *mut ID2D1Image) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:e1fdaa0af35b
pub unsafe fn ID2D1Image_QueryInterface(This: *mut ID2D1Image, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:8d66ebecb1b8
pub unsafe fn ID2D1Image_Release(This: *mut ID2D1Image) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:a082725cb98e
pub unsafe fn ID2D1Layer_AddRef(This: *mut ID2D1Layer) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:5ec527cef9c7
pub unsafe fn ID2D1LinearGradientBrush_AddRef(This: *mut ID2D1LinearGradientBrush) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:b4044c9dfc45
pub unsafe fn ID2D1Mesh_AddRef(This: *mut ID2D1Mesh) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:566f64656437
pub unsafe fn ID2D1OffsetTransform_AddRef(This: *mut ID2D1OffsetTransform) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:49c43022261f
pub unsafe fn ID2D1PathGeometry1_AddRef(This: *mut ID2D1PathGeometry1) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:540fc437d470
pub unsafe fn ID2D1PathGeometry_Open(This: *mut ID2D1PathGeometry, sink: *mut *mut ID2D1GeometrySink) -> HRESULT { ((*(*This).lpVtbl).Open.unwrap_unchecked())(This, sink) } // widl C wrapper
#[inline] // gen:5728215e5017
pub unsafe fn ID2D1PathGeometry_Release(This: *mut ID2D1PathGeometry) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:6b29685fd993
pub unsafe fn ID2D1Properties_AddRef(This: *mut ID2D1Properties) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:1dd10da6a28c
pub unsafe fn ID2D1Properties_GetPropertyCount(This: *mut ID2D1Properties) -> UINT32 { ((*(*This).lpVtbl).GetPropertyCount.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:90600c1cefb0
pub unsafe fn ID2D1Properties_GetPropertyIndex(This: *mut ID2D1Properties, name: *const WCHAR) -> UINT32 { ((*(*This).lpVtbl).GetPropertyIndex.unwrap_unchecked())(This, name) } // widl C wrapper
#[inline] // gen:c2bfe1922cba
pub unsafe fn ID2D1Properties_GetPropertyName(This: *mut ID2D1Properties, index: UINT32, name: *mut WCHAR, name_count: UINT32) -> HRESULT { ((*(*This).lpVtbl).GetPropertyName.unwrap_unchecked())(This, index, name, name_count) } // widl C wrapper
#[inline] // gen:a2b55757c907
pub unsafe fn ID2D1Properties_GetPropertyNameLength(This: *mut ID2D1Properties, index: UINT32) -> UINT32 { ((*(*This).lpVtbl).GetPropertyNameLength.unwrap_unchecked())(This, index) } // widl C wrapper
#[inline] // gen:10c80c75b24c
pub unsafe fn ID2D1Properties_GetSubProperties(This: *mut ID2D1Properties, index: UINT32, props: *mut *mut ID2D1Properties) -> HRESULT { ((*(*This).lpVtbl).GetSubProperties.unwrap_unchecked())(This, index, props) } // widl C wrapper
#[inline] // gen:c878b212ae88
pub unsafe fn ID2D1Properties_GetType(This: *mut ID2D1Properties, index: UINT32) -> D2D1_PROPERTY_TYPE { ((*(*This).lpVtbl).GetType.unwrap_unchecked())(This, index) } // widl C wrapper
#[inline] // gen:ebd2760585ee
pub unsafe fn ID2D1Properties_GetValue(This: *mut ID2D1Properties, index: UINT32, type_: D2D1_PROPERTY_TYPE, value: *mut BYTE, value_size: UINT32) -> HRESULT { ((*(*This).lpVtbl).GetValue.unwrap_unchecked())(This, index, type_, value, value_size) } // widl C wrapper
#[inline] // gen:7dff7732b2c7
pub unsafe fn ID2D1Properties_GetValueByName(This: *mut ID2D1Properties, name: *const WCHAR, type_: D2D1_PROPERTY_TYPE, value: *mut BYTE, value_size: UINT32) -> HRESULT { ((*(*This).lpVtbl).GetValueByName.unwrap_unchecked())(This, name, type_, value, value_size) } // widl C wrapper
#[inline] // gen:a8f2c893e789
pub unsafe fn ID2D1Properties_GetValueSize(This: *mut ID2D1Properties, index: UINT32) -> UINT32 { ((*(*This).lpVtbl).GetValueSize.unwrap_unchecked())(This, index) } // widl C wrapper
#[inline] // gen:e98f88474cbf
pub unsafe fn ID2D1Properties_Release(This: *mut ID2D1Properties) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:1a25aba66f23
pub unsafe fn ID2D1Properties_SetValue(This: *mut ID2D1Properties, index: UINT32, type_: D2D1_PROPERTY_TYPE, value: *const BYTE, value_size: UINT32) -> HRESULT { ((*(*This).lpVtbl).SetValue.unwrap_unchecked())(This, index, type_, value, value_size) } // widl C wrapper
#[inline] // gen:2dfc99e4595e
pub unsafe fn ID2D1Properties_SetValueByName(This: *mut ID2D1Properties, name: *const WCHAR, type_: D2D1_PROPERTY_TYPE, value: *const BYTE, value_size: UINT32) -> HRESULT { ((*(*This).lpVtbl).SetValueByName.unwrap_unchecked())(This, name, type_, value, value_size) } // widl C wrapper
#[inline] // gen:1e7833cc8f24
pub unsafe fn ID2D1RadialGradientBrush_AddRef(This: *mut ID2D1RadialGradientBrush) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:e7f0026c0818
pub unsafe fn ID2D1RectangleGeometry_AddRef(This: *mut ID2D1RectangleGeometry) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:c3dd2cd21b38
pub unsafe fn ID2D1RectangleGeometry_Release(This: *mut ID2D1RectangleGeometry) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:a3221e0385c7
pub unsafe fn ID2D1RenderTarget_BeginDraw(This: *mut ID2D1RenderTarget) { ((*(*This).lpVtbl).BeginDraw.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:4680493ff3fc
pub unsafe fn ID2D1RenderTarget_Clear(This: *mut ID2D1RenderTarget, color: *const D2D1_COLOR_F) { ((*(*This).lpVtbl).Clear.unwrap_unchecked())(This, color) } // widl C wrapper
#[inline] // gen:1ea37a18b7d2
pub unsafe fn ID2D1RenderTarget_CreateBitmap(This: *mut ID2D1RenderTarget, size: D2D1_SIZE_U, src_data: *const ::core::ffi::c_void, pitch: UINT32, desc: *const D2D1_BITMAP_PROPERTIES, bitmap: *mut *mut ID2D1Bitmap) -> HRESULT { ((*(*This).lpVtbl).CreateBitmap.unwrap_unchecked())(This, size, src_data, pitch, desc, bitmap) } // widl C wrapper
#[inline] // gen:82ad5e14bbb7
pub unsafe fn ID2D1RenderTarget_CreateBitmapBrush(This: *mut ID2D1RenderTarget, bitmap: *mut ID2D1Bitmap, bitmap_brush_desc: *const D2D1_BITMAP_BRUSH_PROPERTIES, brush_desc: *const D2D1_BRUSH_PROPERTIES, brush: *mut *mut ID2D1BitmapBrush) -> HRESULT { ((*(*This).lpVtbl).CreateBitmapBrush.unwrap_unchecked())(This, bitmap, bitmap_brush_desc, brush_desc, brush) } // widl C wrapper
#[inline] // gen:4e3bb1bc5a3d
pub unsafe fn ID2D1RenderTarget_CreateBitmapFromWicBitmap(This: *mut ID2D1RenderTarget, bitmap_source: *mut IWICBitmapSource, desc: *const D2D1_BITMAP_PROPERTIES, bitmap: *mut *mut ID2D1Bitmap) -> HRESULT { ((*(*This).lpVtbl).CreateBitmapFromWicBitmap.unwrap_unchecked())(This, bitmap_source, desc, bitmap) } // widl C wrapper
#[inline] // gen:ce1b74c81bc5
pub unsafe fn ID2D1RenderTarget_CreateCompatibleRenderTarget(This: *mut ID2D1RenderTarget, size: *const D2D1_SIZE_F, pixel_size: *const D2D1_SIZE_U, format: *const D2D1_PIXEL_FORMAT, options: D2D1_COMPATIBLE_RENDER_TARGET_OPTIONS, render_target: *mut *mut ID2D1BitmapRenderTarget) -> HRESULT { ((*(*This).lpVtbl).CreateCompatibleRenderTarget.unwrap_unchecked())(This, size, pixel_size, format, options, render_target) } // widl C wrapper
#[inline] // gen:c824b377cbf6
pub unsafe fn ID2D1RenderTarget_CreateGradientStopCollection(This: *mut ID2D1RenderTarget, stops: *const D2D1_GRADIENT_STOP, stop_count: UINT32, gamma: D2D1_GAMMA, extend_mode: D2D1_EXTEND_MODE, gradient: *mut *mut ID2D1GradientStopCollection) -> HRESULT { ((*(*This).lpVtbl).CreateGradientStopCollection.unwrap_unchecked())(This, stops, stop_count, gamma, extend_mode, gradient) } // widl C wrapper
#[inline] // gen:50ea8db0cdb4
pub unsafe fn ID2D1RenderTarget_CreateLayer(This: *mut ID2D1RenderTarget, size: *const D2D1_SIZE_F, layer: *mut *mut ID2D1Layer) -> HRESULT { ((*(*This).lpVtbl).CreateLayer.unwrap_unchecked())(This, size, layer) } // widl C wrapper
#[inline] // gen:6921fe9a696a
pub unsafe fn ID2D1RenderTarget_CreateLinearGradientBrush(This: *mut ID2D1RenderTarget, gradient_brush_desc: *const D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES, brush_desc: *const D2D1_BRUSH_PROPERTIES, gradient: *mut ID2D1GradientStopCollection, brush: *mut *mut ID2D1LinearGradientBrush) -> HRESULT { ((*(*This).lpVtbl).CreateLinearGradientBrush.unwrap_unchecked())(This, gradient_brush_desc, brush_desc, gradient, brush) } // widl C wrapper
#[inline] // gen:4569eb206f77
pub unsafe fn ID2D1RenderTarget_CreateMesh(This: *mut ID2D1RenderTarget, mesh: *mut *mut ID2D1Mesh) -> HRESULT { ((*(*This).lpVtbl).CreateMesh.unwrap_unchecked())(This, mesh) } // widl C wrapper
#[inline] // gen:edaff1123aed
pub unsafe fn ID2D1RenderTarget_CreateRadialGradientBrush(This: *mut ID2D1RenderTarget, gradient_brush_desc: *const D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES, brush_desc: *const D2D1_BRUSH_PROPERTIES, gradient: *mut ID2D1GradientStopCollection, brush: *mut *mut ID2D1RadialGradientBrush) -> HRESULT { ((*(*This).lpVtbl).CreateRadialGradientBrush.unwrap_unchecked())(This, gradient_brush_desc, brush_desc, gradient, brush) } // widl C wrapper
#[inline] // gen:ff71e5e43a40
pub unsafe fn ID2D1RenderTarget_CreateSharedBitmap(This: *mut ID2D1RenderTarget, iid: *const IID, data: *mut ::core::ffi::c_void, desc: *const D2D1_BITMAP_PROPERTIES, bitmap: *mut *mut ID2D1Bitmap) -> HRESULT { ((*(*This).lpVtbl).CreateSharedBitmap.unwrap_unchecked())(This, iid, data, desc, bitmap) } // widl C wrapper
#[inline] // gen:0400dad3058d
pub unsafe fn ID2D1RenderTarget_CreateSolidColorBrush(This: *mut ID2D1RenderTarget, color: *const D2D1_COLOR_F, desc: *const D2D1_BRUSH_PROPERTIES, brush: *mut *mut ID2D1SolidColorBrush) -> HRESULT { ((*(*This).lpVtbl).CreateSolidColorBrush.unwrap_unchecked())(This, color, desc, brush) } // widl C wrapper
#[inline] // gen:d4f205f74126
pub unsafe fn ID2D1RenderTarget_DrawBitmap(This: *mut ID2D1RenderTarget, bitmap: *mut ID2D1Bitmap, dst_rect: *const D2D1_RECT_F, opacity: f32, interpolation_mode: D2D1_BITMAP_INTERPOLATION_MODE, src_rect: *const D2D1_RECT_F) { ((*(*This).lpVtbl).DrawBitmap.unwrap_unchecked())(This, bitmap, dst_rect, opacity, interpolation_mode, src_rect) } // widl C wrapper
#[inline] // gen:d06ca96895d9
pub unsafe fn ID2D1RenderTarget_DrawEllipse(This: *mut ID2D1RenderTarget, ellipse: *const D2D1_ELLIPSE, brush: *mut ID2D1Brush, stroke_width: f32, stroke_style: *mut ID2D1StrokeStyle) { ((*(*This).lpVtbl).DrawEllipse.unwrap_unchecked())(This, ellipse, brush, stroke_width, stroke_style) } // widl C wrapper
#[inline] // gen:4f20c8013a00
pub unsafe fn ID2D1RenderTarget_DrawGeometry(This: *mut ID2D1RenderTarget, geometry: *mut ID2D1Geometry, brush: *mut ID2D1Brush, stroke_width: f32, stroke_style: *mut ID2D1StrokeStyle) { ((*(*This).lpVtbl).DrawGeometry.unwrap_unchecked())(This, geometry, brush, stroke_width, stroke_style) } // widl C wrapper
#[inline] // gen:0382ed3d0995
pub unsafe fn ID2D1RenderTarget_DrawGlyphRun(This: *mut ID2D1RenderTarget, baseline_origin: D2D1_POINT_2F, glyph_run: *const DWRITE_GLYPH_RUN, brush: *mut ID2D1Brush, measuring_mode: DWRITE_MEASURING_MODE) { ((*(*This).lpVtbl).DrawGlyphRun.unwrap_unchecked())(This, baseline_origin, glyph_run, brush, measuring_mode) } // widl C wrapper
#[inline] // gen:c943bdbc9f11
pub unsafe fn ID2D1RenderTarget_DrawLine(This: *mut ID2D1RenderTarget, p0: D2D1_POINT_2F, p1: D2D1_POINT_2F, brush: *mut ID2D1Brush, stroke_width: f32, stroke_style: *mut ID2D1StrokeStyle) { ((*(*This).lpVtbl).DrawLine.unwrap_unchecked())(This, p0, p1, brush, stroke_width, stroke_style) } // widl C wrapper
#[inline] // gen:f4981661a775
pub unsafe fn ID2D1RenderTarget_DrawRectangle(This: *mut ID2D1RenderTarget, rect: *const D2D1_RECT_F, brush: *mut ID2D1Brush, stroke_width: f32, stroke_style: *mut ID2D1StrokeStyle) { ((*(*This).lpVtbl).DrawRectangle.unwrap_unchecked())(This, rect, brush, stroke_width, stroke_style) } // widl C wrapper
#[inline] // gen:5ad30bb39907
pub unsafe fn ID2D1RenderTarget_DrawRoundedRectangle(This: *mut ID2D1RenderTarget, rect: *const D2D1_ROUNDED_RECT, brush: *mut ID2D1Brush, stroke_width: f32, stroke_style: *mut ID2D1StrokeStyle) { ((*(*This).lpVtbl).DrawRoundedRectangle.unwrap_unchecked())(This, rect, brush, stroke_width, stroke_style) } // widl C wrapper
#[inline] // gen:d4a30474a683
pub unsafe fn ID2D1RenderTarget_DrawText(This: *mut ID2D1RenderTarget, string: *const WCHAR, string_len: UINT32, text_format: *mut IDWriteTextFormat, layout_rect: *const D2D1_RECT_F, brush: *mut ID2D1Brush, options: D2D1_DRAW_TEXT_OPTIONS, measuring_mode: DWRITE_MEASURING_MODE) { ((*(*This).lpVtbl).DrawText.unwrap_unchecked())(This, string, string_len, text_format, layout_rect, brush, options, measuring_mode) } // widl C wrapper
#[inline] // gen:07d8068ae419
pub unsafe fn ID2D1RenderTarget_DrawTextLayout(This: *mut ID2D1RenderTarget, origin: D2D1_POINT_2F, layout: *mut IDWriteTextLayout, brush: *mut ID2D1Brush, options: D2D1_DRAW_TEXT_OPTIONS) { ((*(*This).lpVtbl).DrawTextLayout.unwrap_unchecked())(This, origin, layout, brush, options) } // widl C wrapper
#[inline] // gen:acdc98040b27
pub unsafe fn ID2D1RenderTarget_EndDraw(This: *mut ID2D1RenderTarget, tag1: *mut D2D1_TAG, tag2: *mut D2D1_TAG) -> HRESULT { ((*(*This).lpVtbl).EndDraw.unwrap_unchecked())(This, tag1, tag2) } // widl C wrapper
#[inline] // gen:946fcc1a8a63
pub unsafe fn ID2D1RenderTarget_FillEllipse(This: *mut ID2D1RenderTarget, ellipse: *const D2D1_ELLIPSE, brush: *mut ID2D1Brush) { ((*(*This).lpVtbl).FillEllipse.unwrap_unchecked())(This, ellipse, brush) } // widl C wrapper
#[inline] // gen:085c41b19dfb
pub unsafe fn ID2D1RenderTarget_FillGeometry(This: *mut ID2D1RenderTarget, geometry: *mut ID2D1Geometry, brush: *mut ID2D1Brush, opacity_brush: *mut ID2D1Brush) { ((*(*This).lpVtbl).FillGeometry.unwrap_unchecked())(This, geometry, brush, opacity_brush) } // widl C wrapper
#[inline] // gen:398f0df7711b
pub unsafe fn ID2D1RenderTarget_FillMesh(This: *mut ID2D1RenderTarget, mesh: *mut ID2D1Mesh, brush: *mut ID2D1Brush) { ((*(*This).lpVtbl).FillMesh.unwrap_unchecked())(This, mesh, brush) } // widl C wrapper
#[inline] // gen:396741b3ec25
pub unsafe fn ID2D1RenderTarget_FillOpacityMask(This: *mut ID2D1RenderTarget, mask: *mut ID2D1Bitmap, brush: *mut ID2D1Brush, content: D2D1_OPACITY_MASK_CONTENT, dst_rect: *const D2D1_RECT_F, src_rect: *const D2D1_RECT_F) { ((*(*This).lpVtbl).FillOpacityMask.unwrap_unchecked())(This, mask, brush, content, dst_rect, src_rect) } // widl C wrapper
#[inline] // gen:69e112c31f36
pub unsafe fn ID2D1RenderTarget_FillRectangle(This: *mut ID2D1RenderTarget, rect: *const D2D1_RECT_F, brush: *mut ID2D1Brush) { ((*(*This).lpVtbl).FillRectangle.unwrap_unchecked())(This, rect, brush) } // widl C wrapper
#[inline] // gen:0165e0d2d6b8
pub unsafe fn ID2D1RenderTarget_FillRoundedRectangle(This: *mut ID2D1RenderTarget, rect: *const D2D1_ROUNDED_RECT, brush: *mut ID2D1Brush) { ((*(*This).lpVtbl).FillRoundedRectangle.unwrap_unchecked())(This, rect, brush) } // widl C wrapper
#[inline] // gen:183674db0936
pub unsafe fn ID2D1RenderTarget_Flush(This: *mut ID2D1RenderTarget, tag1: *mut D2D1_TAG, tag2: *mut D2D1_TAG) -> HRESULT { ((*(*This).lpVtbl).Flush.unwrap_unchecked())(This, tag1, tag2) } // widl C wrapper
#[inline] // gen:85aa3811da63
pub unsafe fn ID2D1RenderTarget_GetAntialiasMode(This: *mut ID2D1RenderTarget) -> D2D1_ANTIALIAS_MODE { ((*(*This).lpVtbl).GetAntialiasMode.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:de050e184cd4
pub unsafe fn ID2D1RenderTarget_GetDpi(This: *mut ID2D1RenderTarget, dpi_x: *mut f32, dpi_y: *mut f32) { ((*(*This).lpVtbl).GetDpi.unwrap_unchecked())(This, dpi_x, dpi_y) } // widl C wrapper
#[inline] // gen:29ad3bad43d4
pub unsafe fn ID2D1RenderTarget_GetFactory(This: *mut ID2D1RenderTarget, factory: *mut *mut ID2D1Factory) { ((*(*This).lpVtbl).GetFactory.unwrap_unchecked())(This, factory) } // widl C wrapper
#[inline] // gen:9257bcb8d876
pub unsafe fn ID2D1RenderTarget_GetMaximumBitmapSize(This: *mut ID2D1RenderTarget) -> UINT32 { ((*(*This).lpVtbl).GetMaximumBitmapSize.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:8bb6ec651650
pub unsafe fn ID2D1RenderTarget_GetPixelFormat(This: *mut ID2D1RenderTarget) -> D2D1_PIXEL_FORMAT { let mut __ret: D2D1_PIXEL_FORMAT = core::mem::zeroed(); *((*(*This).lpVtbl).GetPixelFormat.unwrap_unchecked())(This, &mut __ret) } // widl C wrapper (struct return)
#[inline] // gen:f4baba14e124
pub unsafe fn ID2D1RenderTarget_GetPixelSize(This: *mut ID2D1RenderTarget) -> D2D1_SIZE_U { let mut __ret: D2D1_SIZE_U = core::mem::zeroed(); *((*(*This).lpVtbl).GetPixelSize.unwrap_unchecked())(This, &mut __ret) } // widl C wrapper (struct return)
#[inline] // gen:d4f8f0566694
pub unsafe fn ID2D1RenderTarget_GetSize(This: *mut ID2D1RenderTarget) -> D2D1_SIZE_F { let mut __ret: D2D1_SIZE_F = core::mem::zeroed(); *((*(*This).lpVtbl).GetSize.unwrap_unchecked())(This, &mut __ret) } // widl C wrapper (struct return)
#[inline] // gen:bae966fc88bf
pub unsafe fn ID2D1RenderTarget_GetTags(This: *mut ID2D1RenderTarget, tag1: *mut D2D1_TAG, tag2: *mut D2D1_TAG) { ((*(*This).lpVtbl).GetTags.unwrap_unchecked())(This, tag1, tag2) } // widl C wrapper
#[inline] // gen:1a85799cdfb6
pub unsafe fn ID2D1RenderTarget_GetTextAntialiasMode(This: *mut ID2D1RenderTarget) -> D2D1_TEXT_ANTIALIAS_MODE { ((*(*This).lpVtbl).GetTextAntialiasMode.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:4c1a378e5755
pub unsafe fn ID2D1RenderTarget_GetTextRenderingParams(This: *mut ID2D1RenderTarget, text_rendering_params: *mut *mut IDWriteRenderingParams) { ((*(*This).lpVtbl).GetTextRenderingParams.unwrap_unchecked())(This, text_rendering_params) } // widl C wrapper
#[inline] // gen:595a544cad57
pub unsafe fn ID2D1RenderTarget_GetTransform(This: *mut ID2D1RenderTarget, transform: *mut D2D1_MATRIX_3X2_F) { ((*(*This).lpVtbl).GetTransform.unwrap_unchecked())(This, transform) } // widl C wrapper
#[inline] // gen:63735f6021b5
pub unsafe fn ID2D1RenderTarget_IsSupported(This: *mut ID2D1RenderTarget, desc: *const D2D1_RENDER_TARGET_PROPERTIES) -> BOOL { ((*(*This).lpVtbl).IsSupported.unwrap_unchecked())(This, desc) } // widl C wrapper
#[inline] // gen:4b4f52cfcca9
pub unsafe fn ID2D1RenderTarget_PopAxisAlignedClip(This: *mut ID2D1RenderTarget) { ((*(*This).lpVtbl).PopAxisAlignedClip.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:3d52f1364d02
pub unsafe fn ID2D1RenderTarget_PopLayer(This: *mut ID2D1RenderTarget) { ((*(*This).lpVtbl).PopLayer.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:3ea896b3853b
pub unsafe fn ID2D1RenderTarget_PushAxisAlignedClip(This: *mut ID2D1RenderTarget, clip_rect: *const D2D1_RECT_F, antialias_mode: D2D1_ANTIALIAS_MODE) { ((*(*This).lpVtbl).PushAxisAlignedClip.unwrap_unchecked())(This, clip_rect, antialias_mode) } // widl C wrapper
#[inline] // gen:1037a19db502
pub unsafe fn ID2D1RenderTarget_PushLayer(This: *mut ID2D1RenderTarget, layer_parameters: *const D2D1_LAYER_PARAMETERS, layer: *mut ID2D1Layer) { ((*(*This).lpVtbl).PushLayer.unwrap_unchecked())(This, layer_parameters, layer) } // widl C wrapper
#[inline] // gen:a9e6f8348fc7
pub unsafe fn ID2D1RenderTarget_QueryInterface(This: *mut ID2D1RenderTarget, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:207837d557f7
pub unsafe fn ID2D1RenderTarget_RestoreDrawingState(This: *mut ID2D1RenderTarget, state_block: *mut ID2D1DrawingStateBlock) { ((*(*This).lpVtbl).RestoreDrawingState.unwrap_unchecked())(This, state_block) } // widl C wrapper
#[inline] // gen:57d8839586b7
pub unsafe fn ID2D1RenderTarget_SaveDrawingState(This: *mut ID2D1RenderTarget, state_block: *mut ID2D1DrawingStateBlock) { ((*(*This).lpVtbl).SaveDrawingState.unwrap_unchecked())(This, state_block) } // widl C wrapper
#[inline] // gen:a9d9fd54eccd
pub unsafe fn ID2D1RenderTarget_SetAntialiasMode(This: *mut ID2D1RenderTarget, antialias_mode: D2D1_ANTIALIAS_MODE) { ((*(*This).lpVtbl).SetAntialiasMode.unwrap_unchecked())(This, antialias_mode) } // widl C wrapper
#[inline] // gen:463ac7e4e6f5
pub unsafe fn ID2D1RenderTarget_SetDpi(This: *mut ID2D1RenderTarget, dpi_x: f32, dpi_y: f32) { ((*(*This).lpVtbl).SetDpi.unwrap_unchecked())(This, dpi_x, dpi_y) } // widl C wrapper
#[inline] // gen:d6b1090d7504
pub unsafe fn ID2D1RenderTarget_SetTags(This: *mut ID2D1RenderTarget, tag1: D2D1_TAG, tag2: D2D1_TAG) { ((*(*This).lpVtbl).SetTags.unwrap_unchecked())(This, tag1, tag2) } // widl C wrapper
#[inline] // gen:b29f4eb96d20
pub unsafe fn ID2D1RenderTarget_SetTextAntialiasMode(This: *mut ID2D1RenderTarget, antialias_mode: D2D1_TEXT_ANTIALIAS_MODE) { ((*(*This).lpVtbl).SetTextAntialiasMode.unwrap_unchecked())(This, antialias_mode) } // widl C wrapper
#[inline] // gen:88bc374df506
pub unsafe fn ID2D1RenderTarget_SetTextRenderingParams(This: *mut ID2D1RenderTarget, text_rendering_params: *mut IDWriteRenderingParams) { ((*(*This).lpVtbl).SetTextRenderingParams.unwrap_unchecked())(This, text_rendering_params) } // widl C wrapper
#[inline] // gen:4a7fb243b8ab
pub unsafe fn ID2D1RenderTarget_SetTransform(This: *mut ID2D1RenderTarget, transform: *const D2D1_MATRIX_3X2_F) { ((*(*This).lpVtbl).SetTransform.unwrap_unchecked())(This, transform) } // widl C wrapper
#[inline] // gen:a14018dbbfe8
pub unsafe fn ID2D1RoundedRectangleGeometry_AddRef(This: *mut ID2D1RoundedRectangleGeometry) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:5e86162363df
pub unsafe fn ID2D1RoundedRectangleGeometry_Release(This: *mut ID2D1RoundedRectangleGeometry) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:479b8b2dd1f0
pub unsafe fn ID2D1SimplifiedGeometrySink_AddBeziers(This: *mut ID2D1SimplifiedGeometrySink, beziers: *const D2D1_BEZIER_SEGMENT, count: UINT32) { ((*(*This).lpVtbl).AddBeziers.unwrap_unchecked())(This, beziers, count) } // widl C wrapper
#[inline] // gen:b05651b839e9
pub unsafe fn ID2D1SimplifiedGeometrySink_AddLines(This: *mut ID2D1SimplifiedGeometrySink, points: *const D2D1_POINT_2F, count: UINT32) { ((*(*This).lpVtbl).AddLines.unwrap_unchecked())(This, points, count) } // widl C wrapper
#[inline] // gen:9c85c8e4dfb6
pub unsafe fn ID2D1SimplifiedGeometrySink_BeginFigure(This: *mut ID2D1SimplifiedGeometrySink, startPoint: D2D1_POINT_2F, figureBegin: D2D1_FIGURE_BEGIN) { ((*(*This).lpVtbl).BeginFigure.unwrap_unchecked())(This, startPoint, figureBegin) } // widl C wrapper
#[inline] // gen:7925ba742bbc
pub unsafe fn ID2D1SimplifiedGeometrySink_EndFigure(This: *mut ID2D1SimplifiedGeometrySink, figureEnd: D2D1_FIGURE_END) { ((*(*This).lpVtbl).EndFigure.unwrap_unchecked())(This, figureEnd) } // widl C wrapper
#[inline] // gen:e50f70e90a39
pub unsafe fn ID2D1SimplifiedGeometrySink_SetFillMode(This: *mut ID2D1SimplifiedGeometrySink, mode: D2D1_FILL_MODE) { ((*(*This).lpVtbl).SetFillMode.unwrap_unchecked())(This, mode) } // widl C wrapper
#[inline] // gen:a6fc676f69bf
pub unsafe fn ID2D1SimplifiedGeometrySink_SetSegmentFlags(This: *mut ID2D1SimplifiedGeometrySink, vertexFlags: D2D1_PATH_SEGMENT) { ((*(*This).lpVtbl).SetSegmentFlags.unwrap_unchecked())(This, vertexFlags) } // widl C wrapper
#[inline] // gen:26915bfb2029
pub unsafe fn ID2D1SolidColorBrush_AddRef(This: *mut ID2D1SolidColorBrush) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:bed2cf355909
pub unsafe fn ID2D1StrokeStyle1_AddRef(This: *mut ID2D1StrokeStyle1) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:7551bca4712e
pub unsafe fn ID2D1TransformGraph_AddRef(This: *mut ID2D1TransformGraph) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:02b9a30fea26
pub unsafe fn ID2D1TransformGraph_Release(This: *mut ID2D1TransformGraph) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:d0e25e9946bd
pub unsafe fn ID2D1TransformNode_AddRef(This: *mut ID2D1TransformNode) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:6da16244526f
pub unsafe fn ID2D1TransformNode_GetInputCount(This: *mut ID2D1TransformNode) -> UINT32 { ((*(*This).lpVtbl).GetInputCount.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:5f9ab198603a
pub unsafe fn ID2D1TransformNode_QueryInterface(This: *mut ID2D1TransformNode, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:c378010b64fe
pub unsafe fn ID2D1TransformNode_Release(This: *mut ID2D1TransformNode) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:4a034a7c63b9
pub unsafe fn ID2D1TransformedGeometry_AddRef(This: *mut ID2D1TransformedGeometry) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:7dd131bf0d0a
pub unsafe fn ID2D1VertexBuffer_AddRef(This: *mut ID2D1VertexBuffer) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:8b1a92755e9b
pub unsafe fn ID3D10Blob_GetBufferPointer(This: *mut ID3D10Blob) -> *mut ::core::ffi::c_void { ((*(*This).lpVtbl).GetBufferPointer.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:0a226cf4aca8
pub unsafe fn ID3D10Blob_GetBufferSize(This: *mut ID3D10Blob) -> SIZE_T { ((*(*This).lpVtbl).GetBufferSize.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:d64d77f90ff9
pub unsafe fn ID3D10Blob_Release(This: *mut ID3D10Blob) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:4da00e8abd57
pub unsafe fn ID3D10Device1_AddRef(This: *mut ID3D10Device1) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:d0c48cf06ed5
pub unsafe fn ID3D10Device1_CreateTexture2D(This: *mut ID3D10Device1, pDesc: *const D3D10_TEXTURE2D_DESC, pInitialData: *const D3D10_SUBRESOURCE_DATA, ppTexture2D: *mut *mut ID3D10Texture2D) -> HRESULT { ((*(*This).lpVtbl).CreateTexture2D.unwrap_unchecked())(This, pDesc, pInitialData, ppTexture2D) } // widl C wrapper
#[inline] // gen:feee24e663e4
pub unsafe fn ID3D10Device1_QueryInterface(This: *mut ID3D10Device1, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:67e7f8e1fcf5
pub unsafe fn ID3D10Device1_Release(This: *mut ID3D10Device1) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:71c38182c9f0
pub unsafe fn ID3D10Device_CopyResource(This: *mut ID3D10Device, pDstResource: *mut ID3D10Resource, pSrcResource: *mut ID3D10Resource) { ((*(*This).lpVtbl).CopyResource.unwrap_unchecked())(This, pDstResource, pSrcResource) } // widl C wrapper
#[inline] // gen:15a430610300
pub unsafe fn ID3D10Device_Release(This: *mut ID3D10Device) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:f32f243dbb2c
pub unsafe fn ID3D10Resource_Release(This: *mut ID3D10Resource) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:b750a6c32010
pub unsafe fn ID3D10Texture2D_GetDevice(This: *mut ID3D10Texture2D, ppDevice: *mut *mut ID3D10Device) { ((*(*This).lpVtbl).GetDevice.unwrap_unchecked())(This, ppDevice) } // widl C wrapper
#[inline] // gen:05ec8a73de83
pub unsafe fn ID3D10Texture2D_Map(This: *mut ID3D10Texture2D, Subresource: UINT, MapType: D3D10_MAP, MapFlags: UINT, pMappedTex2D: *mut D3D10_MAPPED_TEXTURE2D) -> HRESULT { ((*(*This).lpVtbl).Map.unwrap_unchecked())(This, Subresource, MapType, MapFlags, pMappedTex2D) } // widl C wrapper
#[inline] // gen:b42f203f91a9
pub unsafe fn ID3D10Texture2D_QueryInterface(This: *mut ID3D10Texture2D, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:cc54eb149e0a
pub unsafe fn ID3D10Texture2D_Release(This: *mut ID3D10Texture2D) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:41eaa34a3fc8
pub unsafe fn ID3D10Texture2D_Unmap(This: *mut ID3D10Texture2D, Subresource: UINT) { ((*(*This).lpVtbl).Unmap.unwrap_unchecked())(This, Subresource) } // widl C wrapper
#[inline] // gen:f0e38b00d3fc
pub unsafe fn ID3D11BlendState_Release(This: *mut ID3D11BlendState) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:4f0491d30590
pub unsafe fn ID3D11Buffer_Release(This: *mut ID3D11Buffer) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:8bf2ecf8b05f
pub unsafe fn ID3D11ComputeShader_Release(This: *mut ID3D11ComputeShader) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:56bd011fea82
pub unsafe fn ID3D11Device1_CheckFeatureSupport(This: *mut ID3D11Device1, Feature: D3D11_FEATURE, pFeatureSupportData: *mut ::core::ffi::c_void, FeatureSupportDataSize: UINT) -> HRESULT { ((*(*This).lpVtbl).CheckFeatureSupport.unwrap_unchecked())(This, Feature, pFeatureSupportData, FeatureSupportDataSize) } // widl C wrapper
#[inline] // gen:c961ac4e366c
pub unsafe fn ID3D11Device1_CheckFormatSupport(This: *mut ID3D11Device1, Format: DXGI_FORMAT, pFormatSupport: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).CheckFormatSupport.unwrap_unchecked())(This, Format, pFormatSupport) } // widl C wrapper
#[inline] // gen:173a6a6e30f4
pub unsafe fn ID3D11Device1_CreateBlendState(This: *mut ID3D11Device1, pBlendStateDesc: *const D3D11_BLEND_DESC, ppBlendState: *mut *mut ID3D11BlendState) -> HRESULT { ((*(*This).lpVtbl).CreateBlendState.unwrap_unchecked())(This, pBlendStateDesc, ppBlendState) } // widl C wrapper
#[inline] // gen:0c137016b103
pub unsafe fn ID3D11Device1_CreateBuffer(This: *mut ID3D11Device1, pDesc: *const D3D11_BUFFER_DESC, pInitialData: *const D3D11_SUBRESOURCE_DATA, ppBuffer: *mut *mut ID3D11Buffer) -> HRESULT { ((*(*This).lpVtbl).CreateBuffer.unwrap_unchecked())(This, pDesc, pInitialData, ppBuffer) } // widl C wrapper
#[inline] // gen:38484240efc6
pub unsafe fn ID3D11Device1_CreateComputeShader(This: *mut ID3D11Device1, pShaderBytecode: *const ::core::ffi::c_void, BytecodeLength: SIZE_T, pClassLinkage: *mut ID3D11ClassLinkage, ppComputeShader: *mut *mut ID3D11ComputeShader) -> HRESULT { ((*(*This).lpVtbl).CreateComputeShader.unwrap_unchecked())(This, pShaderBytecode, BytecodeLength, pClassLinkage, ppComputeShader) } // widl C wrapper
#[inline] // gen:bd546e93508b
pub unsafe fn ID3D11Device1_CreateDeviceContextState(This: *mut ID3D11Device1, Flags: UINT, pFeatureLevels: *const D3D_FEATURE_LEVEL, FeatureLevels: UINT, SDKVersion: UINT, EmulatedInterface: *const IID, pChosenFeatureLevel: *mut D3D_FEATURE_LEVEL, ppContextState: *mut *mut ID3DDeviceContextState) -> HRESULT { ((*(*This).lpVtbl).CreateDeviceContextState.unwrap_unchecked())(This, Flags, pFeatureLevels, FeatureLevels, SDKVersion, EmulatedInterface, pChosenFeatureLevel, ppContextState) } // widl C wrapper
#[inline] // gen:ec6120893fd8
pub unsafe fn ID3D11Device1_CreateInputLayout(This: *mut ID3D11Device1, pInputElementDescs: *const D3D11_INPUT_ELEMENT_DESC, NumElements: UINT, pShaderBytecodeWithInputSignature: *const ::core::ffi::c_void, BytecodeLength: SIZE_T, ppInputLayout: *mut *mut ID3D11InputLayout) -> HRESULT { ((*(*This).lpVtbl).CreateInputLayout.unwrap_unchecked())(This, pInputElementDescs, NumElements, pShaderBytecodeWithInputSignature, BytecodeLength, ppInputLayout) } // widl C wrapper
#[inline] // gen:bdaa9cdb52aa
pub unsafe fn ID3D11Device1_CreatePixelShader(This: *mut ID3D11Device1, pShaderBytecode: *const ::core::ffi::c_void, BytecodeLength: SIZE_T, pClassLinkage: *mut ID3D11ClassLinkage, ppPixelShader: *mut *mut ID3D11PixelShader) -> HRESULT { ((*(*This).lpVtbl).CreatePixelShader.unwrap_unchecked())(This, pShaderBytecode, BytecodeLength, pClassLinkage, ppPixelShader) } // widl C wrapper
#[inline] // gen:f721f478da7b
pub unsafe fn ID3D11Device1_CreateRasterizerState(This: *mut ID3D11Device1, pRasterizerDesc: *const D3D11_RASTERIZER_DESC, ppRasterizerState: *mut *mut ID3D11RasterizerState) -> HRESULT { ((*(*This).lpVtbl).CreateRasterizerState.unwrap_unchecked())(This, pRasterizerDesc, ppRasterizerState) } // widl C wrapper
#[inline] // gen:adaea8862235
pub unsafe fn ID3D11Device1_CreateSamplerState(This: *mut ID3D11Device1, pSamplerDesc: *const D3D11_SAMPLER_DESC, ppSamplerState: *mut *mut ID3D11SamplerState) -> HRESULT { ((*(*This).lpVtbl).CreateSamplerState.unwrap_unchecked())(This, pSamplerDesc, ppSamplerState) } // widl C wrapper
#[inline] // gen:634b066708a8
pub unsafe fn ID3D11Device1_CreateShaderResourceView(This: *mut ID3D11Device1, pResource: *mut ID3D11Resource, pDesc: *const D3D11_SHADER_RESOURCE_VIEW_DESC, ppSRView: *mut *mut ID3D11ShaderResourceView) -> HRESULT { ((*(*This).lpVtbl).CreateShaderResourceView.unwrap_unchecked())(This, pResource, pDesc, ppSRView) } // widl C wrapper
#[inline] // gen:573b89b6350e
pub unsafe fn ID3D11Device1_CreateTexture2D(This: *mut ID3D11Device1, pDesc: *const D3D11_TEXTURE2D_DESC, pInitialData: *const D3D11_SUBRESOURCE_DATA, ppTexture2D: *mut *mut ID3D11Texture2D) -> HRESULT { ((*(*This).lpVtbl).CreateTexture2D.unwrap_unchecked())(This, pDesc, pInitialData, ppTexture2D) } // widl C wrapper
#[inline] // gen:f936b147b846
pub unsafe fn ID3D11Device1_CreateVertexShader(This: *mut ID3D11Device1, pShaderBytecode: *const ::core::ffi::c_void, BytecodeLength: SIZE_T, pClassLinkage: *mut ID3D11ClassLinkage, ppVertexShader: *mut *mut ID3D11VertexShader) -> HRESULT { ((*(*This).lpVtbl).CreateVertexShader.unwrap_unchecked())(This, pShaderBytecode, BytecodeLength, pClassLinkage, ppVertexShader) } // widl C wrapper
#[inline] // gen:ef073ef77f90
pub unsafe fn ID3D11Device1_GetImmediateContext(This: *mut ID3D11Device1, ppImmediateContext: *mut *mut ID3D11DeviceContext) { ((*(*This).lpVtbl).GetImmediateContext.unwrap_unchecked())(This, ppImmediateContext) } // widl C wrapper
#[inline] // gen:df43eec46f64
pub unsafe fn ID3D11Device1_GetImmediateContext1(This: *mut ID3D11Device1, ppImmediateContext: *mut *mut ID3D11DeviceContext1) { ((*(*This).lpVtbl).GetImmediateContext1.unwrap_unchecked())(This, ppImmediateContext) } // widl C wrapper
#[inline] // gen:6712f2d45fc3
pub unsafe fn ID3D11Device1_Release(This: *mut ID3D11Device1) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:038b33624ce0
pub unsafe fn ID3D11DeviceContext1_Draw(This: *mut ID3D11DeviceContext1, VertexCount: UINT, StartVertexLocation: UINT) { ((*(*This).lpVtbl).Draw.unwrap_unchecked())(This, VertexCount, StartVertexLocation) } // widl C wrapper
#[inline] // gen:5d313c31277c
pub unsafe fn ID3D11DeviceContext1_DrawIndexed(This: *mut ID3D11DeviceContext1, IndexCount: UINT, StartIndexLocation: UINT, BaseVertexLocation: INT) { ((*(*This).lpVtbl).DrawIndexed.unwrap_unchecked())(This, IndexCount, StartIndexLocation, BaseVertexLocation) } // widl C wrapper
#[inline] // gen:aefc7edacffe
pub unsafe fn ID3D11DeviceContext1_IASetIndexBuffer(This: *mut ID3D11DeviceContext1, pIndexBuffer: *mut ID3D11Buffer, Format: DXGI_FORMAT, Offset: UINT) { ((*(*This).lpVtbl).IASetIndexBuffer.unwrap_unchecked())(This, pIndexBuffer, Format, Offset) } // widl C wrapper
#[inline] // gen:08dee1832390
pub unsafe fn ID3D11DeviceContext1_IASetInputLayout(This: *mut ID3D11DeviceContext1, pInputLayout: *mut ID3D11InputLayout) { ((*(*This).lpVtbl).IASetInputLayout.unwrap_unchecked())(This, pInputLayout) } // widl C wrapper
#[inline] // gen:82360bfd59c2
pub unsafe fn ID3D11DeviceContext1_IASetPrimitiveTopology(This: *mut ID3D11DeviceContext1, Topology: D3D11_PRIMITIVE_TOPOLOGY) { ((*(*This).lpVtbl).IASetPrimitiveTopology.unwrap_unchecked())(This, Topology) } // widl C wrapper
#[inline] // gen:b1c27092f7e2
pub unsafe fn ID3D11DeviceContext1_IASetVertexBuffers(This: *mut ID3D11DeviceContext1, StartSlot: UINT, NumBuffers: UINT, ppVertexBuffers: *const *mut ID3D11Buffer, pStrides: *const UINT, pOffsets: *const UINT) { ((*(*This).lpVtbl).IASetVertexBuffers.unwrap_unchecked())(This, StartSlot, NumBuffers, ppVertexBuffers, pStrides, pOffsets) } // widl C wrapper
#[inline] // gen:3a90a47eb93d
pub unsafe fn ID3D11DeviceContext1_OMSetBlendState(This: *mut ID3D11DeviceContext1, pBlendState: *mut ID3D11BlendState, BlendFactor: *const FLOAT, SampleMask: UINT) { ((*(*This).lpVtbl).OMSetBlendState.unwrap_unchecked())(This, pBlendState, BlendFactor, SampleMask) } // widl C wrapper
#[inline] // gen:e0121f13aba9
pub unsafe fn ID3D11DeviceContext1_OMSetRenderTargets(This: *mut ID3D11DeviceContext1, NumViews: UINT, ppRenderTargetViews: *const *mut ID3D11RenderTargetView, pDepthStencilView: *mut ID3D11DepthStencilView) { ((*(*This).lpVtbl).OMSetRenderTargets.unwrap_unchecked())(This, NumViews, ppRenderTargetViews, pDepthStencilView) } // widl C wrapper
#[inline] // gen:794df3abe278
pub unsafe fn ID3D11DeviceContext1_PSSetConstantBuffers(This: *mut ID3D11DeviceContext1, StartSlot: UINT, NumBuffers: UINT, ppConstantBuffers: *const *mut ID3D11Buffer) { ((*(*This).lpVtbl).PSSetConstantBuffers.unwrap_unchecked())(This, StartSlot, NumBuffers, ppConstantBuffers) } // widl C wrapper
#[inline] // gen:7f07f368ea7b
pub unsafe fn ID3D11DeviceContext1_PSSetShader(This: *mut ID3D11DeviceContext1, pPixelShader: *mut ID3D11PixelShader, ppClassInstances: *const *mut ID3D11ClassInstance, NumClassInstances: UINT) { ((*(*This).lpVtbl).PSSetShader.unwrap_unchecked())(This, pPixelShader, ppClassInstances, NumClassInstances) } // widl C wrapper
#[inline] // gen:c288e1d72227
pub unsafe fn ID3D11DeviceContext1_RSSetScissorRects(This: *mut ID3D11DeviceContext1, NumRects: UINT, pRects: *const D3D11_RECT) { ((*(*This).lpVtbl).RSSetScissorRects.unwrap_unchecked())(This, NumRects, pRects) } // widl C wrapper
#[inline] // gen:c9a9985d116c
pub unsafe fn ID3D11DeviceContext1_RSSetState(This: *mut ID3D11DeviceContext1, pRasterizerState: *mut ID3D11RasterizerState) { ((*(*This).lpVtbl).RSSetState.unwrap_unchecked())(This, pRasterizerState) } // widl C wrapper
#[inline] // gen:8732a7c18930
pub unsafe fn ID3D11DeviceContext1_RSSetViewports(This: *mut ID3D11DeviceContext1, NumViewports: UINT, pViewports: *const D3D11_VIEWPORT) { ((*(*This).lpVtbl).RSSetViewports.unwrap_unchecked())(This, NumViewports, pViewports) } // widl C wrapper
#[inline] // gen:d38a1e4cf6d1
pub unsafe fn ID3D11DeviceContext1_Release(This: *mut ID3D11DeviceContext1) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:552de595d6e7
pub unsafe fn ID3D11DeviceContext1_SwapDeviceContextState(This: *mut ID3D11DeviceContext1, pState: *mut ID3DDeviceContextState, ppPreviousState: *mut *mut ID3DDeviceContextState) { ((*(*This).lpVtbl).SwapDeviceContextState.unwrap_unchecked())(This, pState, ppPreviousState) } // widl C wrapper
#[inline] // gen:9dd3cafb7aac
pub unsafe fn ID3D11DeviceContext1_VSSetConstantBuffers(This: *mut ID3D11DeviceContext1, StartSlot: UINT, NumBuffers: UINT, ppConstantBuffers: *const *mut ID3D11Buffer) { ((*(*This).lpVtbl).VSSetConstantBuffers.unwrap_unchecked())(This, StartSlot, NumBuffers, ppConstantBuffers) } // widl C wrapper
#[inline] // gen:39e41b4d3b29
pub unsafe fn ID3D11DeviceContext1_VSSetShader(This: *mut ID3D11DeviceContext1, pVertexShader: *mut ID3D11VertexShader, ppClassInstances: *const *mut ID3D11ClassInstance, NumClassInstances: UINT) { ((*(*This).lpVtbl).VSSetShader.unwrap_unchecked())(This, pVertexShader, ppClassInstances, NumClassInstances) } // widl C wrapper
#[inline] // gen:8f734b153b10
pub unsafe fn ID3D11DeviceContext_CopySubresourceRegion(This: *mut ID3D11DeviceContext, pDstResource: *mut ID3D11Resource, DstSubresource: UINT, DstX: UINT, DstY: UINT, DstZ: UINT, pSrcResource: *mut ID3D11Resource, SrcSubresource: UINT, pSrcBox: *const D3D11_BOX) { ((*(*This).lpVtbl).CopySubresourceRegion.unwrap_unchecked())(This, pDstResource, DstSubresource, DstX, DstY, DstZ, pSrcResource, SrcSubresource, pSrcBox) } // widl C wrapper
#[inline] // gen:53f57394eaba
pub unsafe fn ID3D11DeviceContext_Map(This: *mut ID3D11DeviceContext, pResource: *mut ID3D11Resource, Subresource: UINT, MapType: D3D11_MAP, MapFlags: UINT, pMappedResource: *mut D3D11_MAPPED_SUBRESOURCE) -> HRESULT { ((*(*This).lpVtbl).Map.unwrap_unchecked())(This, pResource, Subresource, MapType, MapFlags, pMappedResource) } // widl C wrapper
#[inline] // gen:0818e470731a
pub unsafe fn ID3D11DeviceContext_PSSetSamplers(This: *mut ID3D11DeviceContext, StartSlot: UINT, NumSamplers: UINT, ppSamplers: *const *mut ID3D11SamplerState) { ((*(*This).lpVtbl).PSSetSamplers.unwrap_unchecked())(This, StartSlot, NumSamplers, ppSamplers) } // widl C wrapper
#[inline] // gen:d5156e6d6d0d
pub unsafe fn ID3D11DeviceContext_PSSetShaderResources(This: *mut ID3D11DeviceContext, StartSlot: UINT, NumViews: UINT, ppShaderResourceViews: *const *mut ID3D11ShaderResourceView) { ((*(*This).lpVtbl).PSSetShaderResources.unwrap_unchecked())(This, StartSlot, NumViews, ppShaderResourceViews) } // widl C wrapper
#[inline] // gen:780156956a99
pub unsafe fn ID3D11DeviceContext_Release(This: *mut ID3D11DeviceContext) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:05dd47ed2794
pub unsafe fn ID3D11DeviceContext_Unmap(This: *mut ID3D11DeviceContext, pResource: *mut ID3D11Resource, Subresource: UINT) { ((*(*This).lpVtbl).Unmap.unwrap_unchecked())(This, pResource, Subresource) } // widl C wrapper
#[inline] // gen:3155fac7a2e7
pub unsafe fn ID3D11DeviceContext_UpdateSubresource(This: *mut ID3D11DeviceContext, pDstResource: *mut ID3D11Resource, DstSubresource: UINT, pDstBox: *const D3D11_BOX, pSrcData: *const ::core::ffi::c_void, SrcRowPitch: UINT, SrcDepthPitch: UINT) { ((*(*This).lpVtbl).UpdateSubresource.unwrap_unchecked())(This, pDstResource, DstSubresource, pDstBox, pSrcData, SrcRowPitch, SrcDepthPitch) } // widl C wrapper
#[inline] // gen:c766ded237bf
pub unsafe fn ID3D11Device_CreateRenderTargetView(This: *mut ID3D11Device, pResource: *mut ID3D11Resource, pDesc: *const D3D11_RENDER_TARGET_VIEW_DESC, ppRTView: *mut *mut ID3D11RenderTargetView) -> HRESULT { ((*(*This).lpVtbl).CreateRenderTargetView.unwrap_unchecked())(This, pResource, pDesc, ppRTView) } // widl C wrapper
#[inline] // gen:e49ff75a5568
pub unsafe fn ID3D11Device_CreateShaderResourceView(This: *mut ID3D11Device, pResource: *mut ID3D11Resource, pDesc: *const D3D11_SHADER_RESOURCE_VIEW_DESC, ppSRView: *mut *mut ID3D11ShaderResourceView) -> HRESULT { ((*(*This).lpVtbl).CreateShaderResourceView.unwrap_unchecked())(This, pResource, pDesc, ppSRView) } // widl C wrapper
#[inline] // gen:7144784f3791
pub unsafe fn ID3D11Device_GetCreationFlags(This: *mut ID3D11Device) -> UINT { ((*(*This).lpVtbl).GetCreationFlags.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:af52063ebccf
pub unsafe fn ID3D11Device_GetImmediateContext(This: *mut ID3D11Device, ppImmediateContext: *mut *mut ID3D11DeviceContext) { ((*(*This).lpVtbl).GetImmediateContext.unwrap_unchecked())(This, ppImmediateContext) } // widl C wrapper
#[inline] // gen:01d2f2d9e360
pub unsafe fn ID3D11Device_Release(This: *mut ID3D11Device) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:e3b42610de75
pub unsafe fn ID3D11InputLayout_Release(This: *mut ID3D11InputLayout) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:590f36b8329f
pub unsafe fn ID3D11PixelShader_Release(This: *mut ID3D11PixelShader) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:933498eee752
pub unsafe fn ID3D11RasterizerState_Release(This: *mut ID3D11RasterizerState) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:e5910c60a095
pub unsafe fn ID3D11RenderTargetView_GetResource(This: *mut ID3D11RenderTargetView, ppResource: *mut *mut ID3D11Resource) { ((*(*This).lpVtbl).GetResource.unwrap_unchecked())(This, ppResource) } // widl C wrapper
#[inline] // gen:5009a405f007
pub unsafe fn ID3D11RenderTargetView_Release(This: *mut ID3D11RenderTargetView) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:1bc98eebb667
pub unsafe fn ID3D11Resource_AddRef(This: *mut ID3D11Resource) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:592a2986c604
pub unsafe fn ID3D11Resource_GetDevice(This: *mut ID3D11Resource, ppDevice: *mut *mut ID3D11Device) { ((*(*This).lpVtbl).GetDevice.unwrap_unchecked())(This, ppDevice) } // widl C wrapper
#[inline] // gen:4f705c4e48c5
pub unsafe fn ID3D11Resource_QueryInterface(This: *mut ID3D11Resource, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:b71f68ff1a40
pub unsafe fn ID3D11Resource_Release(This: *mut ID3D11Resource) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:d1946587a804
pub unsafe fn ID3D11SamplerState_Release(This: *mut ID3D11SamplerState) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:c6fb2917295b
pub unsafe fn ID3D11ShaderResourceView_Release(This: *mut ID3D11ShaderResourceView) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:c898d8a2d12f
pub unsafe fn ID3D11Texture2D_GetDesc(This: *mut ID3D11Texture2D, pDesc: *mut D3D11_TEXTURE2D_DESC) { ((*(*This).lpVtbl).GetDesc.unwrap_unchecked())(This, pDesc) } // widl C wrapper
#[inline] // gen:07e9953bb17f
pub unsafe fn ID3D11Texture2D_Release(This: *mut ID3D11Texture2D) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:d6d4e9f3c992
pub unsafe fn ID3D11VertexShader_Release(This: *mut ID3D11VertexShader) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:952057ccc631
pub unsafe fn ID3DDeviceContextState_Release(This: *mut ID3DDeviceContextState) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:aa6e07bb167d
pub unsafe fn IDWriteColorGlyphRunEnumerator_GetCurrentRun(This: *mut IDWriteColorGlyphRunEnumerator, run: *mut *const DWRITE_COLOR_GLYPH_RUN) -> HRESULT { ((*(*This).lpVtbl).GetCurrentRun.unwrap_unchecked())(This, run) } // widl C wrapper
#[inline] // gen:f9fbc0170174
pub unsafe fn IDWriteColorGlyphRunEnumerator_MoveNext(This: *mut IDWriteColorGlyphRunEnumerator, hasRun: *mut BOOL) -> HRESULT { ((*(*This).lpVtbl).MoveNext.unwrap_unchecked())(This, hasRun) } // widl C wrapper
#[inline] // gen:8604adffaa2d
pub unsafe fn IDWriteColorGlyphRunEnumerator_Release(This: *mut IDWriteColorGlyphRunEnumerator) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:e086c46ab8dc
pub unsafe fn IDWriteFactory2_CreateGlyphRunAnalysis(This: *mut IDWriteFactory2, run: *const DWRITE_GLYPH_RUN, transform: *const DWRITE_MATRIX, renderingMode: DWRITE_RENDERING_MODE, measuringMode: DWRITE_MEASURING_MODE, gridFitMode: DWRITE_GRID_FIT_MODE, antialiasMode: DWRITE_TEXT_ANTIALIAS_MODE, originX: FLOAT, originY: FLOAT, analysis: *mut *mut IDWriteGlyphRunAnalysis) -> HRESULT { ((*(*This).lpVtbl).IDWriteFactory2_CreateGlyphRunAnalysis.unwrap_unchecked())(This, run, transform, renderingMode, measuringMode, gridFitMode, antialiasMode, originX, originY, analysis) } // widl C wrapper
#[inline] // gen:0980a942079f
pub unsafe fn IDWriteFactory2_Release(This: *mut IDWriteFactory2) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:b7105c18e718
pub unsafe fn IDWriteFactory2_TranslateColorGlyphRun(This: *mut IDWriteFactory2, originX: FLOAT, originY: FLOAT, run: *const DWRITE_GLYPH_RUN, rundescr: *const DWRITE_GLYPH_RUN_DESCRIPTION, mode: DWRITE_MEASURING_MODE, transform: *const DWRITE_MATRIX, palette_index: UINT32, colorlayers: *mut *mut IDWriteColorGlyphRunEnumerator) -> HRESULT { ((*(*This).lpVtbl).TranslateColorGlyphRun.unwrap_unchecked())(This, originX, originY, run, rundescr, mode, transform, palette_index, colorlayers) } // widl C wrapper
#[inline] // gen:1e6d9db4f945
pub unsafe fn IDWriteFactory_CreateGdiCompatibleTextLayout(This: *mut IDWriteFactory, string: *const WCHAR, len: UINT32, format: *mut IDWriteTextFormat, layout_width: FLOAT, layout_height: FLOAT, pixels_per_dip: FLOAT, transform: *const DWRITE_MATRIX, use_gdi_natural: BOOL, layout: *mut *mut IDWriteTextLayout) -> HRESULT { ((*(*This).lpVtbl).CreateGdiCompatibleTextLayout.unwrap_unchecked())(This, string, len, format, layout_width, layout_height, pixels_per_dip, transform, use_gdi_natural, layout) } // widl C wrapper
#[inline] // gen:be5c02ab783c
pub unsafe fn IDWriteFactory_CreateRenderingParams(This: *mut IDWriteFactory, params: *mut *mut IDWriteRenderingParams) -> HRESULT { ((*(*This).lpVtbl).CreateRenderingParams.unwrap_unchecked())(This, params) } // widl C wrapper
#[inline] // gen:61a48638ff7b
pub unsafe fn IDWriteFactory_CreateTextLayout(This: *mut IDWriteFactory, string: *const WCHAR, len: UINT32, format: *mut IDWriteTextFormat, max_width: FLOAT, max_height: FLOAT, layout: *mut *mut IDWriteTextLayout) -> HRESULT { ((*(*This).lpVtbl).CreateTextLayout.unwrap_unchecked())(This, string, len, format, max_width, max_height, layout) } // widl C wrapper
#[inline] // gen:158cf908526b
pub unsafe fn IDWriteFactory_Release(This: *mut IDWriteFactory) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:26151f069656
pub unsafe fn IDWriteFontFace2_IsColorFont(This: *mut IDWriteFontFace2) -> BOOL { ((*(*This).lpVtbl).IsColorFont.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:93e2d8389b59
pub unsafe fn IDWriteFontFace2_Release(This: *mut IDWriteFontFace2) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:7896e8581d2c
pub unsafe fn IDWriteFontFace_GetGlyphRunOutline(This: *mut IDWriteFontFace, emSize: FLOAT, glyph_indices: *const UINT16, glyph_advances: *const FLOAT, glyph_offsets: *const DWRITE_GLYPH_OFFSET, glyph_count: UINT32, is_sideways: BOOL, is_rtl: BOOL, geometrysink: *mut IDWriteGeometrySink) -> HRESULT { ((*(*This).lpVtbl).GetGlyphRunOutline.unwrap_unchecked())(This, emSize, glyph_indices, glyph_advances, glyph_offsets, glyph_count, is_sideways, is_rtl, geometrysink) } // widl C wrapper
#[inline] // gen:74da9469a4c0
pub unsafe fn IDWriteFontFace_GetRecommendedRenderingMode(This: *mut IDWriteFontFace, emSize: FLOAT, pixels_per_dip: FLOAT, mode: DWRITE_MEASURING_MODE, params: *mut IDWriteRenderingParams, rendering_mode: *mut DWRITE_RENDERING_MODE) -> HRESULT { ((*(*This).lpVtbl).GetRecommendedRenderingMode.unwrap_unchecked())(This, emSize, pixels_per_dip, mode, params, rendering_mode) } // widl C wrapper
#[inline] // gen:7adf94431729
pub unsafe fn IDWriteFontFace_QueryInterface(This: *mut IDWriteFontFace, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:97ce2e54e2b4
pub unsafe fn IDWriteGlyphRunAnalysis_CreateAlphaTexture(This: *mut IDWriteGlyphRunAnalysis, type_: DWRITE_TEXTURE_TYPE, bounds: *const RECT, alphaValues: *mut BYTE, bufferSize: UINT32) -> HRESULT { ((*(*This).lpVtbl).CreateAlphaTexture.unwrap_unchecked())(This, type_, bounds, alphaValues, bufferSize) } // widl C wrapper
#[inline] // gen:6726398d080e
pub unsafe fn IDWriteGlyphRunAnalysis_GetAlphaTextureBounds(This: *mut IDWriteGlyphRunAnalysis, type_: DWRITE_TEXTURE_TYPE, bounds: *mut RECT) -> HRESULT { ((*(*This).lpVtbl).GetAlphaTextureBounds.unwrap_unchecked())(This, type_, bounds) } // widl C wrapper
#[inline] // gen:791cfe1b75af
pub unsafe fn IDWriteGlyphRunAnalysis_Release(This: *mut IDWriteGlyphRunAnalysis) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:783956ad47db
pub unsafe fn IDWriteInlineObject_Draw(This: *mut IDWriteInlineObject, client_drawingontext: *mut ::core::ffi::c_void, renderer: *mut IDWriteTextRenderer, originX: FLOAT, originY: FLOAT, is_sideways: BOOL, is_rtl: BOOL, drawing_effect: *mut IUnknown) -> HRESULT { ((*(*This).lpVtbl).Draw.unwrap_unchecked())(This, client_drawingontext, renderer, originX, originY, is_sideways, is_rtl, drawing_effect) } // widl C wrapper
#[inline] // gen:ccc7caf184cf
pub unsafe fn IDWriteRenderingParams_AddRef(This: *mut IDWriteRenderingParams) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:e5ff84820ba4
pub unsafe fn IDWriteRenderingParams_GetClearTypeLevel(This: *mut IDWriteRenderingParams) -> FLOAT { ((*(*This).lpVtbl).GetClearTypeLevel.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:00401f7ba63e
pub unsafe fn IDWriteRenderingParams_GetRenderingMode(This: *mut IDWriteRenderingParams) -> DWRITE_RENDERING_MODE { ((*(*This).lpVtbl).GetRenderingMode.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:cce518e8018f
pub unsafe fn IDWriteRenderingParams_Release(This: *mut IDWriteRenderingParams) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:730fe34eac97
pub unsafe fn IDWriteTextLayout_Draw(This: *mut IDWriteTextLayout, context: *mut ::core::ffi::c_void, renderer: *mut IDWriteTextRenderer, originX: FLOAT, originY: FLOAT) -> HRESULT { ((*(*This).lpVtbl).Draw.unwrap_unchecked())(This, context, renderer, originX, originY) } // widl C wrapper
#[inline] // gen:7746aeaa527b
pub unsafe fn IDWriteTextLayout_Release(This: *mut IDWriteTextLayout) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:a98bd31cf6f9
pub unsafe fn IDWriteTextRenderer_AddRef(This: *mut IDWriteTextRenderer) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:2145caed9fc2
pub unsafe fn IDXGIAdapter_GetParent(This: *mut IDXGIAdapter, riid: *const IID, parent: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).GetParent.unwrap_unchecked())(This, riid, parent) } // widl C wrapper
#[inline] // gen:e784689342ca
pub unsafe fn IDXGIAdapter_Release(This: *mut IDXGIAdapter) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:31da9695fb80
pub unsafe fn IDXGIDevice_AddRef(This: *mut IDXGIDevice) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:3d741db7552c
pub unsafe fn IDXGIDevice_GetAdapter(This: *mut IDXGIDevice, adapter: *mut *mut IDXGIAdapter) -> HRESULT { ((*(*This).lpVtbl).GetAdapter.unwrap_unchecked())(This, adapter) } // widl C wrapper
#[inline] // gen:e620d27ef25c
pub unsafe fn IDXGIDevice_QueryInterface(This: *mut IDXGIDevice, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:8950a80ebe44
pub unsafe fn IDXGIDevice_Release(This: *mut IDXGIDevice) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:b61c63336b85
pub unsafe fn IDXGIFactory_CreateSwapChain(This: *mut IDXGIFactory, device: *mut IUnknown, desc: *mut DXGI_SWAP_CHAIN_DESC, swapchain: *mut *mut IDXGISwapChain) -> HRESULT { ((*(*This).lpVtbl).CreateSwapChain.unwrap_unchecked())(This, device, desc, swapchain) } // widl C wrapper
#[inline] // gen:c9bb01646f3f
pub unsafe fn IDXGIFactory_Release(This: *mut IDXGIFactory) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:779f09c4b10a
pub unsafe fn IDXGISurface1_GetDC(This: *mut IDXGISurface1, discard: BOOL, hdc: *mut HDC) -> HRESULT { ((*(*This).lpVtbl).GetDC.unwrap_unchecked())(This, discard, hdc) } // widl C wrapper
#[inline] // gen:4de7957f76cb
pub unsafe fn IDXGISurface1_Release(This: *mut IDXGISurface1) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:c8835ec9af52
pub unsafe fn IDXGISurface1_ReleaseDC(This: *mut IDXGISurface1, dirty_rect: *mut RECT) -> HRESULT { ((*(*This).lpVtbl).ReleaseDC.unwrap_unchecked())(This, dirty_rect) } // widl C wrapper
#[inline] // gen:d4d4768161ff
pub unsafe fn IDXGISurface_AddRef(This: *mut IDXGISurface) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:d6936c5c808e
pub unsafe fn IDXGISurface_GetDesc(This: *mut IDXGISurface, desc: *mut DXGI_SURFACE_DESC) -> HRESULT { ((*(*This).lpVtbl).GetDesc.unwrap_unchecked())(This, desc) } // widl C wrapper
#[inline] // gen:95e578e74516
pub unsafe fn IDXGISurface_GetDevice(This: *mut IDXGISurface, riid: *const IID, device: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).GetDevice.unwrap_unchecked())(This, riid, device) } // widl C wrapper
#[inline] // gen:a2ca7479cb29
pub unsafe fn IDXGISurface_QueryInterface(This: *mut IDXGISurface, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:7600eee962ba
pub unsafe fn IDXGISurface_Release(This: *mut IDXGISurface) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:38af897e5ce8
pub unsafe fn IDXGISwapChain_GetBuffer(This: *mut IDXGISwapChain, buffer_idx: UINT, riid: *const IID, surface: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).GetBuffer.unwrap_unchecked())(This, buffer_idx, riid, surface) } // widl C wrapper
#[inline] // gen:ad3edabdf8d8
pub unsafe fn IDXGISwapChain_Present(This: *mut IDXGISwapChain, sync_interval: UINT, flags: UINT) -> HRESULT { ((*(*This).lpVtbl).Present.unwrap_unchecked())(This, sync_interval, flags) } // widl C wrapper
#[inline] // gen:11f0cf97256d
pub unsafe fn IDXGISwapChain_Release(This: *mut IDXGISwapChain) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:21a6a0f9fac5
pub unsafe fn IDXGISwapChain_ResizeBuffers(This: *mut IDXGISwapChain, buffer_count: UINT, width: UINT, height: UINT, format: DXGI_FORMAT, flags: UINT) -> HRESULT { ((*(*This).lpVtbl).ResizeBuffers.unwrap_unchecked())(This, buffer_count, width, height, format, flags) } // widl C wrapper
#[inline] // gen:41d6f1edc6ec
pub unsafe fn IStream_Release(This: *mut IStream) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:74bd0263bdaf
pub unsafe fn IStream_Seek(This: *mut IStream, dlibMove: LARGE_INTEGER, dwOrigin: DWORD, plibNewPosition: *mut ULARGE_INTEGER) -> HRESULT { ((*(*This).lpVtbl).Seek.unwrap_unchecked())(This, dlibMove, dwOrigin, plibNewPosition) } // widl C wrapper
#[inline] // gen:79f3871c5a05
pub unsafe fn IStream_Write(This: *mut IStream, pv: *const ::core::ffi::c_void, cb: ULONG, pcbWritten: *mut ULONG) -> HRESULT { ((*(*This).lpVtbl).Write.unwrap_unchecked())(This, pv, cb, pcbWritten) } // widl C wrapper
#[inline] // gen:6ad0b58c268c
pub unsafe fn IUnknown_AddRef(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:38acc17a31e7
pub unsafe fn IUnknown_QueryInterface(This: *mut IUnknown, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:aa234a85a98a
pub unsafe fn IUnknown_Release(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:fa67e6892de8
pub unsafe fn IWICBitmapLock_GetDataPointer(This: *mut IWICBitmapLock, pcbBufferSize: *mut UINT, ppbData: *mut *mut BYTE) -> HRESULT { ((*(*This).lpVtbl).GetDataPointer.unwrap_unchecked())(This, pcbBufferSize, ppbData) } // widl C wrapper
#[inline] // gen:20906602c566
pub unsafe fn IWICBitmapLock_GetStride(This: *mut IWICBitmapLock, pcbStride: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).GetStride.unwrap_unchecked())(This, pcbStride) } // widl C wrapper
#[inline] // gen:8450853da5ea
pub unsafe fn IWICBitmapLock_Release(This: *mut IWICBitmapLock) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:890a5ee36edd
pub unsafe fn IWICBitmapSource_CopyPixels(This: *mut IWICBitmapSource, prc: *const WICRect, cbStride: UINT, cbBufferSize: UINT, pbBuffer: *mut BYTE) -> HRESULT { ((*(*This).lpVtbl).CopyPixels.unwrap_unchecked())(This, prc, cbStride, cbBufferSize, pbBuffer) } // widl C wrapper
#[inline] // gen:83769c607e09
pub unsafe fn IWICBitmapSource_GetPixelFormat(This: *mut IWICBitmapSource, pPixelFormat: *mut WICPixelFormatGUID) -> HRESULT { ((*(*This).lpVtbl).GetPixelFormat.unwrap_unchecked())(This, pPixelFormat) } // widl C wrapper
#[inline] // gen:6b25df5784c8
pub unsafe fn IWICBitmapSource_GetSize(This: *mut IWICBitmapSource, puiWidth: *mut UINT, puiHeight: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).GetSize.unwrap_unchecked())(This, puiWidth, puiHeight) } // widl C wrapper
#[inline] // gen:742631fccdeb
pub unsafe fn IWICBitmap_AddRef(This: *mut IWICBitmap) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:2e555f99a6ef
pub unsafe fn IWICBitmap_GetPixelFormat(This: *mut IWICBitmap, pPixelFormat: *mut WICPixelFormatGUID) -> HRESULT { ((*(*This).lpVtbl).GetPixelFormat.unwrap_unchecked())(This, pPixelFormat) } // widl C wrapper
#[inline] // gen:68c2bf1c7555
pub unsafe fn IWICBitmap_GetSize(This: *mut IWICBitmap, puiWidth: *mut UINT, puiHeight: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).GetSize.unwrap_unchecked())(This, puiWidth, puiHeight) } // widl C wrapper
#[inline] // gen:2c7cee1951eb
pub unsafe fn IWICBitmap_Lock(This: *mut IWICBitmap, prcLock: *const WICRect, flags: DWORD, ppILock: *mut *mut IWICBitmapLock) -> HRESULT { ((*(*This).lpVtbl).Lock.unwrap_unchecked())(This, prcLock, flags, ppILock) } // widl C wrapper
#[inline] // gen:a217444dca88
pub unsafe fn IWICBitmap_Release(This: *mut IWICBitmap) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:a3ccff54b368
pub unsafe fn IXmlReader_GetDepth(This: *mut IXmlReader, depth: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).GetDepth.unwrap_unchecked())(This, depth) } // widl C wrapper
#[inline] // gen:fc1875650999
pub unsafe fn IXmlReader_GetLocalName(This: *mut IXmlReader, local_name: *mut LPCWSTR, locale_name_length: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).GetLocalName.unwrap_unchecked())(This, local_name, locale_name_length) } // widl C wrapper
#[inline] // gen:88d9be795fcb
pub unsafe fn IXmlReader_GetNodeType(This: *mut IXmlReader, node_type: *mut XmlNodeType) -> HRESULT { ((*(*This).lpVtbl).GetNodeType.unwrap_unchecked())(This, node_type) } // widl C wrapper
#[inline] // gen:9c33d724b9dd
pub unsafe fn IXmlReader_GetValue(This: *mut IXmlReader, value: *mut LPCWSTR, value_length: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).GetValue.unwrap_unchecked())(This, value, value_length) } // widl C wrapper
#[inline] // gen:8552fdbad34f
pub unsafe fn IXmlReader_IsEmptyElement(This: *mut IXmlReader) -> BOOL { ((*(*This).lpVtbl).IsEmptyElement.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:f64069960a3b
pub unsafe fn IXmlReader_MoveToAttributeByName(This: *mut IXmlReader, local_name: LPCWSTR, namespaceUri: LPCWSTR) -> HRESULT { ((*(*This).lpVtbl).MoveToAttributeByName.unwrap_unchecked())(This, local_name, namespaceUri) } // widl C wrapper
#[inline] // gen:ef8452e50651
pub unsafe fn IXmlReader_MoveToElement(This: *mut IXmlReader) -> HRESULT { ((*(*This).lpVtbl).MoveToElement.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:57fc2ef0cf64
pub unsafe fn IXmlReader_Read(This: *mut IXmlReader, node_type: *mut XmlNodeType) -> HRESULT { ((*(*This).lpVtbl).Read.unwrap_unchecked())(This, node_type) } // widl C wrapper
#[inline] // gen:4a28a4e433b3
pub unsafe fn IXmlReader_Release(This: *mut IXmlReader) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:2b2861d89c8c
pub unsafe fn IXmlReader_SetInput(This: *mut IXmlReader, input: *mut IUnknown) -> HRESULT { ((*(*This).lpVtbl).SetInput.unwrap_unchecked())(This, input) } // widl C wrapper
pub type REFCLSID = *const CLSID; // gen:4a91e3a9efb2
pub type REFGUID = *const GUID; // gen:4c78e76f64d6
pub type REFIID = *const IID; // gen:c79168ffaea6
pub const S_OK: HRESULT = ((0) as HRESULT); // gen:9969a2c48b97
pub use crate::{IsEqualIID, isinf, max, min};
// ==== end SDK header macros ====

// hand-edited, so kept out of the generated block below (generated_items.py); delete to regenerate
// dll/directx/wine/d2d1/d2d1_private.h:897: header-inline `d2d_array_reserve`
#[allow(dead_code)]
#[inline]
pub unsafe fn d2d_array_reserve(
    elements: *mut *mut core::ffi::c_void,
    capacity: *mut size_t,
    count: size_t,
    size: size_t,
) -> BOOL {
    if count <= *capacity {
        return (TRUE) as BOOL;
    }

    let max_capacity: size_t = (!(0 as SIZE_T) as size_t) / size; // C: ~(SIZE_T)0 / size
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
// dll/directx/wine/d2d1/d2d1_private.h:936: header-inline `d2d_matrix_invert`
#[allow(dead_code)]
#[inline]
pub unsafe fn d2d_matrix_invert(dst: *mut D2D_MATRIX_3X2_F, src: *const D2D_MATRIX_3X2_F) -> BOOL {
    let d = (*src).__bindgen_anon_1.__bindgen_anon_2._11 * (*src).__bindgen_anon_1.__bindgen_anon_2._22 - (*src).__bindgen_anon_1.__bindgen_anon_2._21 * (*src).__bindgen_anon_1.__bindgen_anon_2._12;

    if d == 0.0f32 {
        return (FALSE) as BOOL;
    }
    (*dst).__bindgen_anon_1.__bindgen_anon_2._11 = (*src).__bindgen_anon_1.__bindgen_anon_2._22 / d;
    (*dst).__bindgen_anon_1.__bindgen_anon_2._21 = -(*src).__bindgen_anon_1.__bindgen_anon_2._21 / d;
    (*dst).__bindgen_anon_1.__bindgen_anon_2._31 = ((*src).__bindgen_anon_1.__bindgen_anon_2._21 * (*src).__bindgen_anon_1.__bindgen_anon_2._32 - (*src).__bindgen_anon_1.__bindgen_anon_2._31 * (*src).__bindgen_anon_1.__bindgen_anon_2._22) / d;
    (*dst).__bindgen_anon_1.__bindgen_anon_2._12 = -(*src).__bindgen_anon_1.__bindgen_anon_2._12 / d;
    (*dst).__bindgen_anon_1.__bindgen_anon_2._22 = (*src).__bindgen_anon_1.__bindgen_anon_2._11 / d;
    (*dst).__bindgen_anon_1.__bindgen_anon_2._32 = -((*src).__bindgen_anon_1.__bindgen_anon_2._11 * (*src).__bindgen_anon_1.__bindgen_anon_2._32 - (*src).__bindgen_anon_1.__bindgen_anon_2._31 * (*src).__bindgen_anon_1.__bindgen_anon_2._12) / d;

    (TRUE as i32)
}
// hand-edited, so kept out of the generated block below (generated_items.py); delete to regenerate
// dll/directx/wine/d2d1/d2d1_private.h:923: header-inline `d2d_matrix_multiply`
#[allow(dead_code)]
#[inline]
pub unsafe fn d2d_matrix_multiply(a: *mut D2D_MATRIX_3X2_F, b: *const D2D_MATRIX_3X2_F) {
    let tmp = *a;

    (*a).__bindgen_anon_1.__bindgen_anon_2._11 = tmp.__bindgen_anon_1.__bindgen_anon_2._11 * (*b).__bindgen_anon_1.__bindgen_anon_2._11 + tmp.__bindgen_anon_1.__bindgen_anon_2._12 * (*b).__bindgen_anon_1.__bindgen_anon_2._21;
    (*a).__bindgen_anon_1.__bindgen_anon_2._12 = tmp.__bindgen_anon_1.__bindgen_anon_2._11 * (*b).__bindgen_anon_1.__bindgen_anon_2._12 + tmp.__bindgen_anon_1.__bindgen_anon_2._12 * (*b).__bindgen_anon_1.__bindgen_anon_2._22;
    (*a).__bindgen_anon_1.__bindgen_anon_2._21 = tmp.__bindgen_anon_1.__bindgen_anon_2._21 * (*b).__bindgen_anon_1.__bindgen_anon_2._11 + tmp.__bindgen_anon_1.__bindgen_anon_2._22 * (*b).__bindgen_anon_1.__bindgen_anon_2._21;
    (*a).__bindgen_anon_1.__bindgen_anon_2._22 = tmp.__bindgen_anon_1.__bindgen_anon_2._21 * (*b).__bindgen_anon_1.__bindgen_anon_2._12 + tmp.__bindgen_anon_1.__bindgen_anon_2._22 * (*b).__bindgen_anon_1.__bindgen_anon_2._22;
    (*a).__bindgen_anon_1.__bindgen_anon_2._31 = tmp.__bindgen_anon_1.__bindgen_anon_2._31 * (*b).__bindgen_anon_1.__bindgen_anon_2._11 + tmp.__bindgen_anon_1.__bindgen_anon_2._32 * (*b).__bindgen_anon_1.__bindgen_anon_2._21 + (*b).__bindgen_anon_1.__bindgen_anon_2._31;
    (*a).__bindgen_anon_1.__bindgen_anon_2._32 = tmp.__bindgen_anon_1.__bindgen_anon_2._31 * (*b).__bindgen_anon_1.__bindgen_anon_2._12 + tmp.__bindgen_anon_1.__bindgen_anon_2._32 * (*b).__bindgen_anon_1.__bindgen_anon_2._22 + (*b).__bindgen_anon_1.__bindgen_anon_2._32;
}
// hand-edited, so kept out of the generated block below (generated_items.py); delete to regenerate
// dll/directx/wine/d2d1/d2d1_private.h:963: header-inline `d2d_point_transform`
#[allow(dead_code)]
#[inline]
pub unsafe fn d2d_point_transform(dst: *mut D2D1_POINT_2F, matrix: *const D2D1_MATRIX_3X2_F, x: f32, y: f32) {
    (*dst).x = x * (*matrix).__bindgen_anon_1.__bindgen_anon_2._11 + y * (*matrix).__bindgen_anon_1.__bindgen_anon_2._21 + (*matrix).__bindgen_anon_1.__bindgen_anon_2._31;
    (*dst).y = x * (*matrix).__bindgen_anon_1.__bindgen_anon_2._12 + y * (*matrix).__bindgen_anon_1.__bindgen_anon_2._22 + (*matrix).__bindgen_anon_1.__bindgen_anon_2._32;
}

// ==== port macros: the module's own C macros (generated -- `rustconv port macros`) ====
// dll/directx/wine/d2d1/geometry.c:28: #define D2D_CDT_EDGE_FLAG_VISITED(r) (1u << (r)) // gen:57fd5fd44c86
#[allow(unused_macros)]
macro_rules! D2D_CDT_EDGE_FLAG_VISITED {
    ($r:expr $(,)?) => {
        (1u32 << ($r))
    };
}
#[allow(unused_imports)]
pub(crate) use D2D_CDT_EDGE_FLAG_VISITED;
// dll/directx/wine/d2d1/d2d1_private.h:981: header-inline `d2d1_1_interp_mode_from_d2d1` // gen:673b87f2d4c2
#[allow(dead_code)]
#[inline]
pub unsafe fn d2d1_1_interp_mode_from_d2d1(mode: D2D1_BITMAP_INTERPOLATION_MODE) -> D2D1_INTERPOLATION_MODE {
    mode as D2D1_INTERPOLATION_MODE
}
// dll/directx/wine/d2d1/d2d1_private.h:230: header-inline `d2d_device_context_is_dxgi_target` // gen:8b34ab27b3f7
#[allow(dead_code)]
#[inline]
pub unsafe fn d2d_device_context_is_dxgi_target(context: *const d2d_device_context) -> BOOL {
    ((*context).ops.is_null()) as BOOL
}
// dll/directx/wine/d2d1/d2d1_private.h:958: header-inline `d2d_point_dot` // gen:d63d3836d2cb
#[allow(dead_code)]
#[inline]
pub unsafe fn d2d_point_dot(p0: *const D2D1_POINT_2F, p1: *const D2D1_POINT_2F) -> f32 {
    (*p0).x * (*p1).x + (*p0).y * (*p1).y
}
// dll/directx/wine/d2d1/d2d1_private.h:952: header-inline `d2d_point_set` // gen:17ac0b958bfe
#[allow(dead_code)]
#[inline]
pub unsafe fn d2d_point_set(dst: *mut D2D1_POINT_2F, x: f32, y: f32) {
    (*dst).x = x;
    (*dst).y = y;
}
// dll/directx/wine/d2d1/d2d1_private.h:969: header-inline `d2d_rect_expand` // gen:8877d1576e79
#[allow(dead_code)]
#[inline]
pub unsafe fn d2d_rect_expand(dst: *mut D2D1_RECT_F, point: *const D2D1_POINT_2F) {
    if (*point).x < (*dst).left {
        (*dst).left = (*point).x;
    }
    if (*point).x > (*dst).right {
        (*dst).right = (*point).x;
    }
    if (*point).y < (*dst).top {
        (*dst).top = (*point).y;
    }
    if (*point).y > (*dst).bottom {
        (*dst).bottom = (*point).y;
    }
}
// dll/directx/wine/d2d1/d2d1_private.h:986: header-inline `debug_d2d_color_f` // gen:c051c01d2ae3
#[allow(dead_code)]
#[inline]
pub unsafe fn debug_d2d_color_f(colour: *const D2D1_COLOR_F) -> *const core::ffi::c_char {
    if colour.is_null() {
        return "(null)\0".as_ptr() as *const core::ffi::c_char;
    }
    wine_dbg_sprintf(
        "{%.8e, %.8e, %.8e, %.8e}\0".as_ptr() as *const core::ffi::c_char,
        (*colour).r as f64,
        (*colour).g as f64,
        (*colour).b as f64,
        (*colour).a as f64,
    )
}
// dll/directx/wine/d2d1/d2d1_private.h:1029: header-inline `debug_d2d_ellipse` // gen:f2f74be8b5a1
#[allow(dead_code)]
#[inline]
pub unsafe fn debug_d2d_ellipse(ellipse: *const D2D1_ELLIPSE) -> *const core::ffi::c_char {
    if ellipse.is_null() {
        return "(null)\0".as_ptr() as *const core::ffi::c_char;
    }
    wine_dbg_sprintf(
        "(%.8e, %.8e)[%.8e, %.8e]\0".as_ptr() as *const core::ffi::c_char,
        (*ellipse).point.x as f64,
        (*ellipse).point.y as f64,
        (*ellipse).radiusX as f64,
        (*ellipse).radiusY as f64,
    )
}
// dll/directx/wine/d2d1/d2d1_private.h:993: header-inline `debug_d2d_point_2f` // gen:67be8c2ba1d4
#[allow(dead_code)]
#[inline]
pub unsafe fn debug_d2d_point_2f(point: *const D2D1_POINT_2F) -> *const core::ffi::c_char {
    if point.is_null() {
        return "(null)\0".as_ptr() as *const core::ffi::c_char;
    }
    wine_dbg_sprintf(
        "{%.8e, %.8e}\0".as_ptr() as *const core::ffi::c_char,
        (*point).x as f64,
        (*point).y as f64,
    )
}
// dll/directx/wine/d2d1/d2d1_private.h:1000: header-inline `debug_d2d_point_2l` // gen:fa6d9ead3a80
#[allow(dead_code)]
#[inline]
pub unsafe fn debug_d2d_point_2l(point: *const D2D1_POINT_2L) -> *const core::ffi::c_char {
    if point.is_null() {
        return "(null)\0".as_ptr() as *const core::ffi::c_char;
    }
    wine_dbg_sprintf(
        "{%ld, %ld}\0".as_ptr() as *const core::ffi::c_char,
        (*point).x,
        (*point).y,
    )
}
// dll/directx/wine/d2d1/d2d1_private.h:1007: header-inline `debug_d2d_rect_f` // gen:d791039d82fd
#[allow(dead_code)]
#[inline]
pub unsafe fn debug_d2d_rect_f(rect: *const D2D1_RECT_F) -> *const core::ffi::c_char {
    if rect.is_null() {
        return "(null)\0".as_ptr() as *const core::ffi::c_char;
    }
    wine_dbg_sprintf(
        "(%.8e, %.8e)-(%.8e, %.8e)\0".as_ptr() as *const core::ffi::c_char,
        (*rect).left as f64,
        (*rect).top as f64,
        (*rect).right as f64,
        (*rect).bottom as f64,
    )
}
// dll/directx/wine/d2d1/d2d1_private.h:1021: header-inline `debug_d2d_rounded_rect` // gen:ee16951e6ce2
#[allow(dead_code)]
#[inline]
pub unsafe fn debug_d2d_rounded_rect(rounded_rect: *const D2D1_ROUNDED_RECT) -> *const core::ffi::c_char {
    if rounded_rect.is_null() {
        return "(null)\0".as_ptr() as *const core::ffi::c_char;
    }
    wine_dbg_sprintf(
        "(%.8e, %.8e)-(%.8e, %.8e)[%.8e, %.8e]\0".as_ptr() as *const core::ffi::c_char,
        (*rounded_rect).rect.left as f64,
        (*rounded_rect).rect.top as f64,
        (*rounded_rect).rect.right as f64,
        (*rounded_rect).rect.bottom as f64,
        (*rounded_rect).radiusX as f64,
        (*rounded_rect).radiusY as f64,
    )
}
// dll/directx/wine/d2d1/d2d1_private.h:704: header-inline `unsafe_impl_from_ID2D1Factory` // gen:7fa19cd18f4d
#[allow(dead_code)]
#[inline]
pub unsafe fn unsafe_impl_from_ID2D1Factory(iface: *mut ID2D1Factory) -> *mut d2d_factory {
    CONTAINING_RECORD!(iface, d2d_factory, ID2D1Factory7_iface)
}
// ==== end port macros ====
