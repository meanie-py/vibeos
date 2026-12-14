//! gdiplus-rust prelude — the single import surface the translated modules use.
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
// windows.h `#define TRUE 1` / `FALSE 0` are C ints (BOOL is c_int); the ntdll-sys glob spells them u32.
pub const TRUE: BOOL = 1;
pub const FALSE: BOOL = 0;
// gdipluspixelformats.h:58 `static inline BOOL IsIndexedPixelFormat(PixelFormat)`: a header
// inline, so no symbol to link against.
#[inline]
pub fn IsIndexedPixelFormat(format: PixelFormat) -> BOOL {
    ((format & PixelFormatIndexed) != 0) as BOOL
}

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
// sdk/include/crt/math.h makes these float functions `__CRT_INLINE` wrappers over the double
// ones on every arch, so the C imports none of them (and i386 msvcrt exports none).
#[inline(always)]
pub unsafe extern "C" fn ceilf(x: f32) -> f32 {
    unsafe extern "C" { fn ceil(x: f64) -> f64; }
    unsafe { ceil(x as f64) as f32 }
}
#[inline(always)]
pub unsafe extern "C" fn cosf(x: f32) -> f32 {
    unsafe extern "C" { fn cos(x: f64) -> f64; }
    unsafe { cos(x as f64) as f32 }
}
#[inline(always)]
pub unsafe extern "C" fn floorf(x: f32) -> f32 {
    unsafe extern "C" { fn floor(x: f64) -> f64; }
    unsafe { floor(x as f64) as f32 }
}
#[inline(always)]
pub unsafe extern "C" fn fmodf(x: f32, y: f32) -> f32 {
    unsafe extern "C" { fn fmod(x: f64, y: f64) -> f64; }
    unsafe { fmod(x as f64, y as f64) as f32 }
}
#[inline(always)]
pub unsafe extern "C" fn hypotf(x: f32, y: f32) -> f32 {
    unsafe extern "C" { fn _hypot(x: f64, y: f64) -> f64; }
    unsafe { _hypot(x as f64, y as f64) as f32 }
}
#[inline(always)]
pub unsafe extern "C" fn powf(x: f32, y: f32) -> f32 {
    unsafe extern "C" { fn pow(x: f64, y: f64) -> f64; }
    unsafe { pow(x as f64, y as f64) as f32 }
}
#[inline(always)]
pub unsafe extern "C" fn sinf(x: f32) -> f32 {
    unsafe extern "C" { fn sin(x: f64) -> f64; }
    unsafe { sin(x as f64) as f32 }
}
#[inline(always)]
pub unsafe extern "C" fn sqrtf(x: f32) -> f32 {
    unsafe extern "C" { fn sqrt(x: f64) -> f64; }
    unsafe { sqrt(x as f64) as f32 }
}

extern "C" {
    pub fn memcpy(dest: *mut c_void, src: *const c_void, n: usize) -> *mut c_void;
    pub fn memset(dest: *mut c_void, c: c_int, n: usize) -> *mut c_void;
    pub fn memmove(dest: *mut c_void, src: *const c_void, n: usize) -> *mut c_void;
    pub fn memcmp(a: *const c_void, b: *const c_void, n: usize) -> c_int;
    // <float.h>/<math.h> functions the C calls that msvcrt really exports.
    pub fn fminf(x: f32, y: f32) -> f32;
    pub fn fmaxf(x: f32, y: f32) -> f32;
    pub fn fmin(x: f64, y: f64) -> f64;
    pub fn fmax(x: f64, y: f64) -> f64;
    pub fn _isnan(x: f64) -> c_int;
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
pub use win32macros_rust::{ALIGN_UP, ARRAYSIZE, ARRAY_SIZE, ASSERT, C_ASSERT, CopyMemory, DBG_TYPECHECK, DBG_UNREFERENCED_LOCAL_VARIABLE, DPRINT1, DWLP_DLGPROC, DWLP_MSGRESULT, DWLP_USER, ERR_ON, FAILED_UNEXPECTEDLY, FD_SET, FD_ZERO, FIELD_OFFSET, FIXME_ON, GET_WHEEL_DELTA_WPARAM, GET_X_LPARAM, GET_Y_LPARAM, GetAValue, GetBValue, GetGValue, GetRValue, HIBYTE, HIWORD, HRESULT_FROM_WIN32, HandleToUlong, IDE_SET_ADVANCE_PIO_MODE, IDE_SET_DEFAULT_PIO_MODE, IDE_SET_MWDMA_MODE, IDE_SET_SWDMA_MODE, IDE_SET_UDMA_MODE, INVALID_HANDLE_VALUE, IS_INTRESOURCE, InitializeObjectAttributes, IntToPtr, InterlockedCompareExchange, InterlockedCompareExchangePointer, InterlockedDecrement, InterlockedDecrement64, InterlockedExchange, InterlockedExchangePointer, InterlockedIncrement, InterlockedIncrement64, IsContainerPartition, IsEqualGUID, IsFTPartition, IsRecognizedPartition, LANGIDFROMLCID, LOBYTE, LOWORD, LongToHandle, LongToPtr, MAKEINTATOM, MAKEINTRESOURCEA, MAKEINTRESOURCEW, MAKELANGID, MAKELCID, MAKELONG, MAKEWORD, MoveMemory, PAGE_ROUND_UP, PRIMARYLANGID, PtrToInt, PtrToLong, PtrToUint, PtrToUlong, RGB, RGBA, RTL_CONSTANT_STRING, RTL_CONTAINS_FIELD, RTL_FIELD_SIZE, RTL_NUMBER_OF, RTL_NUMBER_OF_FIELD, RTL_SIZEOF_THROUGH_FIELD, RtlCopyMemory, RtlFillMemory, RtlGetProcessHeap, RtlMoveMemory, RtlSecureZeroMemory, RtlZeroMemory, SORTIDFROMLCID, SRB_STATUS, SUBLANGID, SecureZeroMemory, TRACE_ON, UIntToPtr, ULongToHandle, ULongToPtr, UNICODE_NULL, UNIMPLEMENTED_DBGBREAK, UNREACHABLE, UNREFERENCED_PARAMETER, UintToPtr, UlongToHandle, UlongToPtr, WARN_ON, WINE_ERR, WINE_ERR_, WINE_FIXME, WINE_FIXME_, WINE_TRACE, WINE_TRACE_, WINE_WARN, WINE_WARN_, ZeroMemory, __HRESULT_FROM_WIN32, __debugbreak, __p___argc, __p___argv, __p___wargv, __p__environ, __p__pgmptr, __p__wenviron, __p__wpgmptr, __wine_dprintf, __wine_is_debug_on, _byteswap_uint64, _byteswap_ulong, _byteswap_ushort, _countof, debugstr_a, debugstr_an, debugstr_fourcc, debugstr_guid, debugstr_variant, debugstr_vt, debugstr_w, debugstr_wn, heap_alloc, heap_alloc_zero, heap_calloc, heap_free, heap_realloc, iswalnum, iswalpha, iswcntrl, iswdigit, iswgraph, iswlower, iswprint, iswpunct, iswspace, iswupper, iswxdigit, lrintf, strlenW, tolowerW, wide_bytes, wine_dbgstr_a, wine_dbgstr_fourcc, wine_dbgstr_guid, wine_dbgstr_longlong, wine_dbgstr_point, wine_dbgstr_rect, wine_dbgstr_variant, wine_dbgstr_vt, wine_dbgstr_w};

// The island re-exports the base NT identity: pub use ntdll_sys::nt::*;

// ==== GDI+ status: gdiplusgpstubs.h `typedef Status GpStatus;` and the gdiplustypes.h enum Status
// values under their C names. The island spells them `Status_<name>`. `Ok` is renamed `Ok_0`: a bare
// `Ok` would shadow Rust's Result::Ok in every module that glob-imports this prelude.
pub type GpStatus = Status;
pub const Ok_0: GpStatus = Status_Ok;
pub const InvalidParameter: GpStatus = Status_InvalidParameter;
pub const NotImplemented: GpStatus = Status_NotImplemented;
pub const Aborted: GpStatus = Status_Aborted;
pub const FileNotFound: GpStatus = Status_FileNotFound;
pub const ValueOverflow: GpStatus = Status_ValueOverflow;
pub const AccessDenied: GpStatus = Status_AccessDenied;
pub const FontStyleNotFound: GpStatus = Status_FontStyleNotFound;
pub const GdiplusNotInitialized: GpStatus = Status_GdiplusNotInitialized;
pub const PropertyNotSupported: GpStatus = Status_PropertyNotSupported;
pub const ProfileNotFound: GpStatus = Status_ProfileNotFound;


// ==== port facts: constants evaluated by clang from the C headers (generated -- `rustconv port resolve`) ====
pub const E_INVALIDARG: HRESULT = 0x80070057_u32 as HRESULT; // clang, gdiplus.c
pub const E_OUTOFMEMORY: HRESULT = 0x8007000E_u32 as HRESULT; // clang, gdiplus.c
pub const M_PI: f64 = 3.14159265358979323846; // clang, brush.c
pub const M_PI_2: f64 = 1.57079632679489661923; // clang, gdiplus.c
pub const M_PI_4: f64 = 0.785398163397448309616; // clang, graphics.c
pub const S_OK: HRESULT = 0; // clang, gdiplus.c
pub const VT_BLOB: i32 = 0x41; // clang, image.c
pub const VT_EMPTY: i32 = 0; // clang, image.c
pub const VT_I1: i32 = 0x10; // clang, image.c
pub const VT_I2: i32 = 2; // clang, image.c
pub const VT_I4: i32 = 3; // clang, image.c
pub const VT_I8: i32 = 0x14; // clang, image.c
pub const VT_LPSTR: i32 = 0x1E; // clang, image.c
pub const VT_R4: i32 = 4; // clang, image.c
pub const VT_R8: i32 = 5; // clang, image.c
pub const VT_UI1: i32 = 0x11; // clang, image.c
pub const VT_UI2: i32 = 0x12; // clang, image.c
pub const VT_UI4: i32 = 0x13; // clang, image.c
pub const VT_UI8: i32 = 0x15; // clang, image.c
pub const WineCoordinateSpaceGdiDevice: u32 = 4; // clang, graphics.c
// ==== end port facts ====

// hand-edited, so kept out of the generated block below (generated_items.py); delete to regenerate
extern "C" {
    pub fn calloc(arg1: size_t, arg2: size_t) -> *mut ::core::ffi::c_void; // C size_t (usize; was c_uint, wrong on amd64) // msvcrt-sys/src/bindgen_i386.rs
}

// ==== port resolve: tree consensus (generated -- re-run `rustconv port resolve`) ====
pub const BlurEffect: EffectType = EffectType_BlurEffect; // island enum // gen:55275110e3a2
pub const BrightnessContrastEffect: EffectType = EffectType_BrightnessContrastEffect; // island enum // gen:7c6e7c950e53
pub const BrushTypeHatchFill: BrushType = BrushType_BrushTypeHatchFill; // island enum // gen:49661a002336
pub const BrushTypeLinearGradient: BrushType = BrushType_BrushTypeLinearGradient; // island enum // gen:afd7b40e039a
pub const BrushTypePathGradient: BrushType = BrushType_BrushTypePathGradient; // island enum // gen:d64d0e881c0a
pub const BrushTypeTextureFill: BrushType = BrushType_BrushTypeTextureFill; // island enum // gen:6bc4c583bebb
pub const ColorAdjustTypeBitmap: ColorAdjustType = ColorAdjustType_ColorAdjustTypeBitmap; // island enum // gen:340efd19eaff
pub const ColorAdjustTypeCount: ColorAdjustType = ColorAdjustType_ColorAdjustTypeCount; // island enum // gen:0958ce6d4afc
pub const ColorAdjustTypeDefault: ColorAdjustType = ColorAdjustType_ColorAdjustTypeDefault; // island enum // gen:d5e208cb051a
pub const ColorBalanceEffect: EffectType = EffectType_ColorBalanceEffect; // island enum // gen:15f9d16c9f2a
pub const ColorCurveEffect: EffectType = EffectType_ColorCurveEffect; // island enum // gen:d1af156242ea
pub const ColorLUTEffect: EffectType = EffectType_ColorLUTEffect; // island enum // gen:1ee16c752fe1
pub const ColorMatrixEffect: EffectType = EffectType_ColorMatrixEffect; // island enum // gen:b9ac6e8d77f6
pub const ColorMatrixFlagsAltGray: ColorMatrixFlags = ColorMatrixFlags_ColorMatrixFlagsAltGray; // island enum // gen:530acef34849
pub const ColorMatrixFlagsDefault: ColorMatrixFlags = ColorMatrixFlags_ColorMatrixFlagsDefault; // island enum // gen:55c00eee3f4d
pub const CombineModeComplement: CombineMode = CombineMode_CombineModeComplement; // island enum // gen:420076eb3a2a
pub const CombineModeExclude: CombineMode = CombineMode_CombineModeExclude; // island enum // gen:f3af2775d454
pub const CombineModeIntersect: CombineMode = CombineMode_CombineModeIntersect; // island enum // gen:c2c8d5f2bb61
pub const CombineModeReplace: CombineMode = CombineMode_CombineModeReplace; // island enum // gen:f83be318b927
pub const CombineModeUnion: CombineMode = CombineMode_CombineModeUnion; // island enum // gen:1ed992198c58
pub const CombineModeXor: CombineMode = CombineMode_CombineModeXor; // island enum // gen:98205c023fa8
pub const CompositingModeSourceCopy: CompositingMode = CompositingMode_CompositingModeSourceCopy; // island enum // gen:c0560898843f
pub const CompositingModeSourceOver: CompositingMode = CompositingMode_CompositingModeSourceOver; // island enum // gen:65d7136183b5
pub const CompositingQualityDefault: CompositingQuality = CompositingQuality_CompositingQualityDefault; // island enum // gen:25254a0980f3
pub const CoordinateSpaceDevice: CoordinateSpace = CoordinateSpace_CoordinateSpaceDevice; // island enum // gen:049d8b90179b
pub const CoordinateSpacePage: CoordinateSpace = CoordinateSpace_CoordinateSpacePage; // island enum // gen:5f9fcc785de5
pub const CoordinateSpaceWorld: CoordinateSpace = CoordinateSpace_CoordinateSpaceWorld; // island enum // gen:2495da6c1f08
pub const CustomLineCapTypeAdjustableArrow: CustomLineCapType = CustomLineCapType_CustomLineCapTypeAdjustableArrow; // island enum // gen:294563573e96
pub const CustomLineCapTypeDefault: CustomLineCapType = CustomLineCapType_CustomLineCapTypeDefault; // island enum // gen:803c671137e9
pub const DashCapFlat: DashCap = DashCap_DashCapFlat; // island enum // gen:f9f057e369dd
pub const DashStyleCustom: DashStyle = DashStyle_DashStyleCustom; // island enum // gen:7d5dc305899c
pub const DashStyleDash: DashStyle = DashStyle_DashStyleDash; // island enum // gen:01627ff35941
pub const DashStyleDashDot: DashStyle = DashStyle_DashStyleDashDot; // island enum // gen:daedbf349186
pub const DashStyleDashDotDot: DashStyle = DashStyle_DashStyleDashDotDot; // island enum // gen:26a0583a7257
pub const DashStyleDot: DashStyle = DashStyle_DashStyleDot; // island enum // gen:922f3771dc2e
pub const DashStyleSolid: DashStyle = DashStyle_DashStyleSolid; // island enum // gen:c5b00d64f8f2
pub const DriverStringOptionsCmapLookup: DriverStringOptions = DriverStringOptions_DriverStringOptionsCmapLookup; // island enum // gen:364e6099ef0f
pub const DriverStringOptionsRealizedAdvance: DriverStringOptions = DriverStringOptions_DriverStringOptionsRealizedAdvance; // island enum // gen:5b9bd1e27ed8
pub const EmfPlusRecordTypeBeginContainer: EmfPlusRecordType = EmfPlusRecordType_EmfPlusRecordTypeBeginContainer; // island enum // gen:d310ba91f874
pub const EmfPlusRecordTypeBeginContainerNoParams: EmfPlusRecordType = EmfPlusRecordType_EmfPlusRecordTypeBeginContainerNoParams; // island enum // gen:3f9e41f1e5ab
pub const EmfPlusRecordTypeClear: EmfPlusRecordType = EmfPlusRecordType_EmfPlusRecordTypeClear; // island enum // gen:f94298efb8fc
pub const EmfPlusRecordTypeDrawArc: EmfPlusRecordType = EmfPlusRecordType_EmfPlusRecordTypeDrawArc; // island enum // gen:d84ad52cee05
pub const EmfPlusRecordTypeDrawDriverString: EmfPlusRecordType = EmfPlusRecordType_EmfPlusRecordTypeDrawDriverString; // island enum // gen:b0e787ac21da
pub const EmfPlusRecordTypeDrawEllipse: EmfPlusRecordType = EmfPlusRecordType_EmfPlusRecordTypeDrawEllipse; // island enum // gen:d84de7de2b14
pub const EmfPlusRecordTypeDrawImage: EmfPlusRecordType = EmfPlusRecordType_EmfPlusRecordTypeDrawImage; // island enum // gen:c124053a19e8
pub const EmfPlusRecordTypeDrawImagePoints: EmfPlusRecordType = EmfPlusRecordType_EmfPlusRecordTypeDrawImagePoints; // island enum // gen:5bdeecf765ac
pub const EmfPlusRecordTypeDrawPath: EmfPlusRecordType = EmfPlusRecordType_EmfPlusRecordTypeDrawPath; // island enum // gen:8d600537f4ef
pub const EmfPlusRecordTypeDrawPie: EmfPlusRecordType = EmfPlusRecordType_EmfPlusRecordTypeDrawPie; // island enum // gen:6d0b3076db70
pub const EmfPlusRecordTypeDrawRects: EmfPlusRecordType = EmfPlusRecordType_EmfPlusRecordTypeDrawRects; // island enum // gen:76a0123bc9dc
pub const EmfPlusRecordTypeEndContainer: EmfPlusRecordType = EmfPlusRecordType_EmfPlusRecordTypeEndContainer; // island enum // gen:f6491b8be1b6
pub const EmfPlusRecordTypeEndOfFile: EmfPlusRecordType = EmfPlusRecordType_EmfPlusRecordTypeEndOfFile; // island enum // gen:d9efc0afeb82
pub const EmfPlusRecordTypeFillClosedCurve: EmfPlusRecordType = EmfPlusRecordType_EmfPlusRecordTypeFillClosedCurve; // island enum // gen:e875b0c1a702
pub const EmfPlusRecordTypeFillEllipse: EmfPlusRecordType = EmfPlusRecordType_EmfPlusRecordTypeFillEllipse; // island enum // gen:1b77a4a244d8
pub const EmfPlusRecordTypeFillPath: EmfPlusRecordType = EmfPlusRecordType_EmfPlusRecordTypeFillPath; // island enum // gen:95241ffc4500
pub const EmfPlusRecordTypeFillPie: EmfPlusRecordType = EmfPlusRecordType_EmfPlusRecordTypeFillPie; // island enum // gen:8f2d39a01aad
pub const EmfPlusRecordTypeFillRects: EmfPlusRecordType = EmfPlusRecordType_EmfPlusRecordTypeFillRects; // island enum // gen:bb3641a9ae23
pub const EmfPlusRecordTypeFillRegion: EmfPlusRecordType = EmfPlusRecordType_EmfPlusRecordTypeFillRegion; // island enum // gen:e71010c1212c
pub const EmfPlusRecordTypeGetDC: EmfPlusRecordType = EmfPlusRecordType_EmfPlusRecordTypeGetDC; // island enum // gen:ae06ac018442
pub const EmfPlusRecordTypeHeader: EmfPlusRecordType = EmfPlusRecordType_EmfPlusRecordTypeHeader; // island enum // gen:57165f4d4241
pub const EmfPlusRecordTypeMultiplyWorldTransform: EmfPlusRecordType = EmfPlusRecordType_EmfPlusRecordTypeMultiplyWorldTransform; // island enum // gen:73da8cf2d90c
pub const EmfPlusRecordTypeObject: EmfPlusRecordType = EmfPlusRecordType_EmfPlusRecordTypeObject; // island enum // gen:5eebfda9f731
pub const EmfPlusRecordTypeOffsetClip: EmfPlusRecordType = EmfPlusRecordType_EmfPlusRecordTypeOffsetClip; // island enum // gen:e888e0bb8750
pub const EmfPlusRecordTypeResetClip: EmfPlusRecordType = EmfPlusRecordType_EmfPlusRecordTypeResetClip; // island enum // gen:850e5ccfcdc8
pub const EmfPlusRecordTypeResetWorldTransform: EmfPlusRecordType = EmfPlusRecordType_EmfPlusRecordTypeResetWorldTransform; // island enum // gen:9e707b719336
pub const EmfPlusRecordTypeRestore: EmfPlusRecordType = EmfPlusRecordType_EmfPlusRecordTypeRestore; // island enum // gen:16e83816a26f
pub const EmfPlusRecordTypeRotateWorldTransform: EmfPlusRecordType = EmfPlusRecordType_EmfPlusRecordTypeRotateWorldTransform; // island enum // gen:bbc99828e21a
pub const EmfPlusRecordTypeSave: EmfPlusRecordType = EmfPlusRecordType_EmfPlusRecordTypeSave; // island enum // gen:2a60765b946d
pub const EmfPlusRecordTypeScaleWorldTransform: EmfPlusRecordType = EmfPlusRecordType_EmfPlusRecordTypeScaleWorldTransform; // island enum // gen:3ec3e7dfcfe1
pub const EmfPlusRecordTypeSetAntiAliasMode: EmfPlusRecordType = EmfPlusRecordType_EmfPlusRecordTypeSetAntiAliasMode; // island enum // gen:665b2583379b
pub const EmfPlusRecordTypeSetClipPath: EmfPlusRecordType = EmfPlusRecordType_EmfPlusRecordTypeSetClipPath; // island enum // gen:fab102772803
pub const EmfPlusRecordTypeSetClipRect: EmfPlusRecordType = EmfPlusRecordType_EmfPlusRecordTypeSetClipRect; // island enum // gen:3ea5c06f9c39
pub const EmfPlusRecordTypeSetClipRegion: EmfPlusRecordType = EmfPlusRecordType_EmfPlusRecordTypeSetClipRegion; // island enum // gen:5b4c420c31ef
pub const EmfPlusRecordTypeSetCompositingMode: EmfPlusRecordType = EmfPlusRecordType_EmfPlusRecordTypeSetCompositingMode; // island enum // gen:d64f2ea25144
pub const EmfPlusRecordTypeSetCompositingQuality: EmfPlusRecordType = EmfPlusRecordType_EmfPlusRecordTypeSetCompositingQuality; // island enum // gen:e17dbae5b3b6
pub const EmfPlusRecordTypeSetInterpolationMode: EmfPlusRecordType = EmfPlusRecordType_EmfPlusRecordTypeSetInterpolationMode; // island enum // gen:cfe44337436d
pub const EmfPlusRecordTypeSetPageTransform: EmfPlusRecordType = EmfPlusRecordType_EmfPlusRecordTypeSetPageTransform; // island enum // gen:195e1bc15f3a
pub const EmfPlusRecordTypeSetPixelOffsetMode: EmfPlusRecordType = EmfPlusRecordType_EmfPlusRecordTypeSetPixelOffsetMode; // island enum // gen:b2895d158fb6
pub const EmfPlusRecordTypeSetRenderingOrigin: EmfPlusRecordType = EmfPlusRecordType_EmfPlusRecordTypeSetRenderingOrigin; // island enum // gen:3eaba81a5ee3
pub const EmfPlusRecordTypeSetTextRenderingHint: EmfPlusRecordType = EmfPlusRecordType_EmfPlusRecordTypeSetTextRenderingHint; // island enum // gen:17aa0fdac65e
pub const EmfPlusRecordTypeSetWorldTransform: EmfPlusRecordType = EmfPlusRecordType_EmfPlusRecordTypeSetWorldTransform; // island enum // gen:e3d01a93cd3e
pub const EmfPlusRecordTypeTranslateWorldTransform: EmfPlusRecordType = EmfPlusRecordType_EmfPlusRecordTypeTranslateWorldTransform; // island enum // gen:828684d024b3
pub const EmfTypeEmfOnly: EmfType = EmfType_EmfTypeEmfOnly; // island enum // gen:b76cd53a40ef
pub const EmfTypeEmfPlusDual: EmfType = EmfType_EmfTypeEmfPlusDual; // island enum // gen:0b7223cfa4fd
pub const EncoderParameterValueTypeLong: EncoderParameterValueType = EncoderParameterValueType_EncoderParameterValueTypeLong; // island enum // gen:0b60bf53a883
pub const EncoderValueFlush: EncoderValue = EncoderValue_EncoderValueFlush; // island enum // gen:fa0f313f4cc8
pub const EncoderValueFrameDimensionPage: EncoderValue = EncoderValue_EncoderValueFrameDimensionPage; // island enum // gen:14a7e313cf8d
pub const EncoderValueMultiFrame: EncoderValue = EncoderValue_EncoderValueMultiFrame; // island enum // gen:b3580afcd488
pub const FillModeAlternate: FillMode = FillMode_FillModeAlternate; // island enum // gen:ffd6a0636bee
pub const FillModeWinding: FillMode = FillMode_FillModeWinding; // island enum // gen:c3c5dca94e09
pub const FontFamilyNotFound: Status = Status_FontFamilyNotFound; // island enum // gen:9997c27c4b39
pub const FontStyleBold: FontStyle = FontStyle_FontStyleBold; // island enum // gen:4a4510e63bc0
pub const FontStyleItalic: FontStyle = FontStyle_FontStyleItalic; // island enum // gen:358cf94f028a
pub const FontStyleRegular: FontStyle = FontStyle_FontStyleRegular; // island enum // gen:edddda806119
pub const FontStyleStrikeout: FontStyle = FontStyle_FontStyleStrikeout; // island enum // gen:e0c50fe9e0e8
pub const FontStyleUnderline: FontStyle = FontStyle_FontStyleUnderline; // island enum // gen:717e9fb696f1
pub const GenericError: Status = Status_GenericError; // island enum // gen:095dad40471d
pub const HatchStyleMax: HatchStyle = HatchStyle_HatchStyleMax; // island enum // gen:8537efac9c36
pub const HatchStyleMin: HatchStyle = HatchStyle_HatchStyleMin; // island enum // gen:bd7eebdd7a98
pub const HistogramFormatA: HistogramFormat = HistogramFormat_HistogramFormatA; // island enum // gen:29968ec0dc3b
pub const HistogramFormatARGB: HistogramFormat = HistogramFormat_HistogramFormatARGB; // island enum // gen:e2ffeae6c796
pub const HistogramFormatB: HistogramFormat = HistogramFormat_HistogramFormatB; // island enum // gen:9c6f40fcc2f4
pub const HistogramFormatG: HistogramFormat = HistogramFormat_HistogramFormatG; // island enum // gen:844a89873964
pub const HistogramFormatGray: HistogramFormat = HistogramFormat_HistogramFormatGray; // island enum // gen:7c97b65497d9
pub const HistogramFormatPARGB: HistogramFormat = HistogramFormat_HistogramFormatPARGB; // island enum // gen:303d60908d27
pub const HistogramFormatR: HistogramFormat = HistogramFormat_HistogramFormatR; // island enum // gen:cd25b42f94b3
pub const HistogramFormatRGB: HistogramFormat = HistogramFormat_HistogramFormatRGB; // island enum // gen:42a07595b9eb
pub const HotkeyPrefixNone: HotkeyPrefix = HotkeyPrefix_HotkeyPrefixNone; // island enum // gen:4588e1885910
pub const HotkeyPrefixShow: HotkeyPrefix = HotkeyPrefix_HotkeyPrefixShow; // island enum // gen:6e4eea3b48dd
pub const HueSaturationLightnessEffect: EffectType = EffectType_HueSaturationLightnessEffect; // island enum // gen:9f1d9279fb8d
pub const IMAGEATTR_NOOP_CLEAR: imageattr_noop = imageattr_noop_IMAGEATTR_NOOP_CLEAR; // island enum // gen:e7c51acef92c
pub const IMAGEATTR_NOOP_SET: imageattr_noop = imageattr_noop_IMAGEATTR_NOOP_SET; // island enum // gen:c6b22108d65e
pub const IMAGEATTR_NOOP_UNDEFINED: imageattr_noop = imageattr_noop_IMAGEATTR_NOOP_UNDEFINED; // island enum // gen:252af056569a
pub const INT_MAX: u32 = 2147483647; // comctl32-rust/src/prelude.rs // gen:e4589e538318
pub const INT_MIN: i32 = 0x80000000_u32 as i32; // comctl32-rust/src/prelude.rs // gen:9b57f18ff50f
pub const ImageCodecFlagsBuiltin: ImageCodecFlags = ImageCodecFlags_ImageCodecFlagsBuiltin; // island enum // gen:dfcc7e018b62
pub const ImageCodecFlagsDecoder: ImageCodecFlags = ImageCodecFlags_ImageCodecFlagsDecoder; // island enum // gen:840e92261c34
pub const ImageCodecFlagsEncoder: ImageCodecFlags = ImageCodecFlags_ImageCodecFlagsEncoder; // island enum // gen:d134a5863bf1
pub const ImageCodecFlagsSupportBitmap: ImageCodecFlags = ImageCodecFlags_ImageCodecFlagsSupportBitmap; // island enum // gen:2ea0d105c936
pub const ImageCodecFlagsSupportVector: ImageCodecFlags = ImageCodecFlags_ImageCodecFlagsSupportVector; // island enum // gen:bb44bdd09f34
pub const ImageFlagsColorSpaceGRAY: ImageFlags = ImageFlags_ImageFlagsColorSpaceGRAY; // island enum // gen:79bbaba8c1ad
pub const ImageFlagsColorSpaceRGB: ImageFlags = ImageFlags_ImageFlagsColorSpaceRGB; // island enum // gen:9df2bf279444
pub const ImageFlagsHasAlpha: ImageFlags = ImageFlags_ImageFlagsHasAlpha; // island enum // gen:224c0544ff6e
pub const ImageFlagsHasRealDPI: ImageFlags = ImageFlags_ImageFlagsHasRealDPI; // island enum // gen:ddb92ed61284
pub const ImageFlagsHasRealPixelSize: ImageFlags = ImageFlags_ImageFlagsHasRealPixelSize; // island enum // gen:e19ce4c2d454
pub const ImageFlagsNone: ImageFlags = ImageFlags_ImageFlagsNone; // island enum // gen:efd3fdf5eee1
pub const ImageFlagsReadOnly: ImageFlags = ImageFlags_ImageFlagsReadOnly; // island enum // gen:3d876fa6c882
pub const ImageLockModeRead: ImageLockMode = ImageLockMode_ImageLockModeRead; // island enum // gen:28f6e4e6ee73
pub const ImageLockModeUserInputBuf: ImageLockMode = ImageLockMode_ImageLockModeUserInputBuf; // island enum // gen:62a07aed90e1
pub const ImageLockModeWrite: ImageLockMode = ImageLockMode_ImageLockModeWrite; // island enum // gen:378958f31bdd
pub const ImageTypeBitmap: ImageType = ImageType_ImageTypeBitmap; // island enum // gen:a9dc89ac3150
pub const ImageTypeMetafile: ImageType = ImageType_ImageTypeMetafile; // island enum // gen:16b48afe44aa
pub const InsufficientBuffer: Status = Status_InsufficientBuffer; // island enum // gen:073e88903492
pub const InterpolationModeBicubic: InterpolationMode = InterpolationMode_InterpolationModeBicubic; // island enum // gen:e8907968ea29
pub const InterpolationModeBilinear: InterpolationMode = InterpolationMode_InterpolationModeBilinear; // island enum // gen:e8f8cbedf0aa
pub const InterpolationModeDefault: InterpolationMode = InterpolationMode_InterpolationModeDefault; // island enum // gen:9cbeeb57a8dc
pub const InterpolationModeHighQuality: InterpolationMode = InterpolationMode_InterpolationModeHighQuality; // island enum // gen:ca7c9181b436
pub const InterpolationModeHighQualityBicubic: InterpolationMode = InterpolationMode_InterpolationModeHighQualityBicubic; // island enum // gen:fe4b1b20ca54
pub const InterpolationModeHighQualityBilinear: InterpolationMode = InterpolationMode_InterpolationModeHighQualityBilinear; // island enum // gen:6973c0ca02b6
pub const InterpolationModeInvalid: InterpolationMode = InterpolationMode_InterpolationModeInvalid; // island enum // gen:729e8de590cb
pub const InterpolationModeLowQuality: InterpolationMode = InterpolationMode_InterpolationModeLowQuality; // island enum // gen:3e9d534c9810
pub const InterpolationModeNearestNeighbor: InterpolationMode = InterpolationMode_InterpolationModeNearestNeighbor; // island enum // gen:17a488c70cc3
pub const LevelsEffect: EffectType = EffectType_LevelsEffect; // island enum // gen:4b04af4ccb01
pub const LineCapAnchorMask: LineCap = LineCap_LineCapAnchorMask; // island enum // gen:a94c1271e6c4
pub const LineCapArrowAnchor: LineCap = LineCap_LineCapArrowAnchor; // island enum // gen:67b5bde07dc2
pub const LineCapCustom: LineCap = LineCap_LineCapCustom; // island enum // gen:5286c85b6142
pub const LineCapDiamondAnchor: LineCap = LineCap_LineCapDiamondAnchor; // island enum // gen:3a2ce1edad5d
pub const LineCapFlat: LineCap = LineCap_LineCapFlat; // island enum // gen:a5d4c65d8429
pub const LineCapNoAnchor: LineCap = LineCap_LineCapNoAnchor; // island enum // gen:dcc0fbb5c77c
pub const LineCapRound: LineCap = LineCap_LineCapRound; // island enum // gen:ec0b508cfa11
pub const LineCapRoundAnchor: LineCap = LineCap_LineCapRoundAnchor; // island enum // gen:e0a545508845
pub const LineCapSquare: LineCap = LineCap_LineCapSquare; // island enum // gen:53713b51156e
pub const LineCapSquareAnchor: LineCap = LineCap_LineCapSquareAnchor; // island enum // gen:4b4a74c78b13
pub const LineCapTriangle: LineCap = LineCap_LineCapTriangle; // island enum // gen:a521da000092
pub const LineJoinBevel: LineJoin = LineJoin_LineJoinBevel; // island enum // gen:39a05b7beaf4
pub const LineJoinMiter: LineJoin = LineJoin_LineJoinMiter; // island enum // gen:977543de5cb3
pub const LineJoinMiterClipped: LineJoin = LineJoin_LineJoinMiterClipped; // island enum // gen:ac49c4d7cfaf
pub const LineJoinRound: LineJoin = LineJoin_LineJoinRound; // island enum // gen:ca00840937cb
pub const LinearGradientModeBackwardDiagonal: LinearGradientMode = LinearGradientMode_LinearGradientModeBackwardDiagonal; // island enum // gen:dfe8cae2fec0
pub const LinearGradientModeForwardDiagonal: LinearGradientMode = LinearGradientMode_LinearGradientModeForwardDiagonal; // island enum // gen:001869ce3408
pub const LinearGradientModeHorizontal: LinearGradientMode = LinearGradientMode_LinearGradientModeHorizontal; // island enum // gen:44804bb23c01
pub const LinearGradientModeVertical: LinearGradientMode = LinearGradientMode_LinearGradientModeVertical; // island enum // gen:ea734623ca1d
pub const MatrixOrderAppend: MatrixOrder = MatrixOrder_MatrixOrderAppend; // island enum // gen:63022edc5bd8
pub const MatrixOrderPrepend: MatrixOrder = MatrixOrder_MatrixOrderPrepend; // island enum // gen:f47bcc4cbc73
pub const MetafileFrameUnitDocument: MetafileFrameUnit = MetafileFrameUnit_MetafileFrameUnitDocument; // island enum // gen:dc443ca810f2
pub const MetafileFrameUnitGdi: MetafileFrameUnit = MetafileFrameUnit_MetafileFrameUnitGdi; // island enum // gen:15fb86604ad1
pub const MetafileFrameUnitInch: MetafileFrameUnit = MetafileFrameUnit_MetafileFrameUnitInch; // island enum // gen:da6066d0f61a
pub const MetafileFrameUnitMillimeter: MetafileFrameUnit = MetafileFrameUnit_MetafileFrameUnitMillimeter; // island enum // gen:35320763b235
pub const MetafileFrameUnitPixel: MetafileFrameUnit = MetafileFrameUnit_MetafileFrameUnitPixel; // island enum // gen:324e429fd01f
pub const MetafileFrameUnitPoint: MetafileFrameUnit = MetafileFrameUnit_MetafileFrameUnitPoint; // island enum // gen:e33a53c26f46
pub const MetafileTypeEmf: MetafileType = MetafileType_MetafileTypeEmf; // island enum // gen:f5340ce17676
pub const MetafileTypeEmfPlusDual: MetafileType = MetafileType_MetafileTypeEmfPlusDual; // island enum // gen:6dc1c2107d23
pub const MetafileTypeEmfPlusOnly: MetafileType = MetafileType_MetafileTypeEmfPlusOnly; // island enum // gen:4f570983eb5c
pub const MetafileTypeInvalid: MetafileType = MetafileType_MetafileTypeInvalid; // island enum // gen:db750c6a4e2d
pub const MetafileTypeWmf: MetafileType = MetafileType_MetafileTypeWmf; // island enum // gen:6e9e42dc4c6f
pub const MetafileTypeWmfPlaceable: MetafileType = MetafileType_MetafileTypeWmfPlaceable; // island enum // gen:31dada79bd0c
pub const NoneEffect: EffectType = EffectType_NoneEffect; // island enum // gen:46f593476c94
pub const NotTrueTypeFont: Status = Status_NotTrueTypeFont; // island enum // gen:f03c38be885c
pub const ObjectBusy: Status = Status_ObjectBusy; // island enum // gen:6599a3a22073
pub const ObjectTypeBrush: EmfPlusObjectType = EmfPlusObjectType_ObjectTypeBrush; // island enum // gen:72b19fa6d921
pub const ObjectTypeFont: EmfPlusObjectType = EmfPlusObjectType_ObjectTypeFont; // island enum // gen:149354b0ff29
pub const ObjectTypeImage: EmfPlusObjectType = EmfPlusObjectType_ObjectTypeImage; // island enum // gen:3aeb9863ad41
pub const ObjectTypeImageAttributes: EmfPlusObjectType = EmfPlusObjectType_ObjectTypeImageAttributes; // island enum // gen:b544611cb959
pub const ObjectTypeInvalid: EmfPlusObjectType = EmfPlusObjectType_ObjectTypeInvalid; // island enum // gen:2dccc28b5571
pub const ObjectTypeMax: EmfPlusObjectType = EmfPlusObjectType_ObjectTypeMax; // island enum // gen:ad1527146b92
pub const ObjectTypePath: EmfPlusObjectType = EmfPlusObjectType_ObjectTypePath; // island enum // gen:49fe0f48133d
pub const ObjectTypePen: EmfPlusObjectType = EmfPlusObjectType_ObjectTypePen; // island enum // gen:b94e5fc52873
pub const ObjectTypeRegion: EmfPlusObjectType = EmfPlusObjectType_ObjectTypeRegion; // island enum // gen:3fbd336bda52
pub const OutOfMemory: Status = Status_OutOfMemory; // island enum // gen:abaa8dc3e56c
pub const PaletteFlagsGrayScale: PaletteFlags = PaletteFlags_PaletteFlagsGrayScale; // island enum // gen:35a90ecda628
pub const PaletteFlagsHalftone: PaletteFlags = PaletteFlags_PaletteFlagsHalftone; // island enum // gen:d81f5ce87798
pub const PaletteFlagsHasAlpha: PaletteFlags = PaletteFlags_PaletteFlagsHasAlpha; // island enum // gen:fbf357c9d611
pub const PaletteTypeCustom: PaletteType = PaletteType_PaletteTypeCustom; // island enum // gen:4be6c8f1d8e9
pub const PaletteTypeFixedBW: PaletteType = PaletteType_PaletteTypeFixedBW; // island enum // gen:511a75584a6b
pub const PaletteTypeFixedHalftone125: PaletteType = PaletteType_PaletteTypeFixedHalftone125; // island enum // gen:d29f4534d0f7
pub const PaletteTypeFixedHalftone216: PaletteType = PaletteType_PaletteTypeFixedHalftone216; // island enum // gen:4eb45d94f1c3
pub const PaletteTypeFixedHalftone252: PaletteType = PaletteType_PaletteTypeFixedHalftone252; // island enum // gen:b4ceaa0bb763
pub const PaletteTypeFixedHalftone256: PaletteType = PaletteType_PaletteTypeFixedHalftone256; // island enum // gen:160f54080429
pub const PaletteTypeFixedHalftone27: PaletteType = PaletteType_PaletteTypeFixedHalftone27; // island enum // gen:4156fa66e0df
pub const PaletteTypeFixedHalftone64: PaletteType = PaletteType_PaletteTypeFixedHalftone64; // island enum // gen:3b17d27c30fe
pub const PaletteTypeFixedHalftone8: PaletteType = PaletteType_PaletteTypeFixedHalftone8; // island enum // gen:a91737756ca5
pub const PaletteTypeOptimal: PaletteType = PaletteType_PaletteTypeOptimal; // island enum // gen:d8b28d23c786
pub const PathPointTypeBezier: PathPointType = PathPointType_PathPointTypeBezier; // island enum // gen:a7fba792876d
pub const PathPointTypeLine: PathPointType = PathPointType_PathPointTypeLine; // island enum // gen:242a746ab371
pub const PathPointTypePathTypeMask: PathPointType = PathPointType_PathPointTypePathTypeMask; // island enum // gen:c1df2a2cc994
pub const PenAlignmentCenter: PenAlignment = PenAlignment_PenAlignmentCenter; // island enum // gen:e8b356bbae90
pub const PixelOffsetModeDefault: PixelOffsetMode = PixelOffsetMode_PixelOffsetModeDefault; // island enum // gen:206d7743f391
pub const PixelOffsetModeHalf: PixelOffsetMode = PixelOffsetMode_PixelOffsetModeHalf; // island enum // gen:c86622b2ba8a
pub const PixelOffsetModeHighQuality: PixelOffsetMode = PixelOffsetMode_PixelOffsetModeHighQuality; // island enum // gen:a71aef21458e
pub const PixelOffsetModeHighSpeed: PixelOffsetMode = PixelOffsetMode_PixelOffsetModeHighSpeed; // island enum // gen:b310563f3c7b
pub const PixelOffsetModeNone: PixelOffsetMode = PixelOffsetMode_PixelOffsetModeNone; // island enum // gen:0456b8dcdb92
pub const PropertyNotFound: Status = Status_PropertyNotFound; // island enum // gen:be8d07b395f8
pub const RedEyeCorrectionEffect: EffectType = EffectType_RedEyeCorrectionEffect; // island enum // gen:f21b564995b8
pub const RegionDataEmptyRect: RegionType = RegionType_RegionDataEmptyRect; // island enum // gen:5f62acd1d3e8
pub const RegionDataInfiniteRect: RegionType = RegionType_RegionDataInfiniteRect; // island enum // gen:26bd1fb57dd8
pub const RegionDataPath: RegionType = RegionType_RegionDataPath; // island enum // gen:c7511c2ac63c
pub const RegionDataRect: RegionType = RegionType_RegionDataRect; // island enum // gen:e8f2ed2de2e8
pub const STREAM_SEEK_SET: tagSTREAM_SEEK = tagSTREAM_SEEK_STREAM_SEEK_SET; // island enum // gen:81c4d98412a0
pub const SharpenEffect: EffectType = EffectType_SharpenEffect; // island enum // gen:4bdf4a4239b1
pub const SmoothingModeDefault: SmoothingMode = SmoothingMode_SmoothingModeDefault; // island enum // gen:b2eae7ccac7f
pub const StringAlignmentCenter: StringAlignment = StringAlignment_StringAlignmentCenter; // island enum // gen:60a7ac9eb988
pub const StringAlignmentFar: StringAlignment = StringAlignment_StringAlignmentFar; // island enum // gen:b2f9aebf4956
pub const StringAlignmentNear: StringAlignment = StringAlignment_StringAlignmentNear; // island enum // gen:362b955376de
pub const StringDigitSubstituteUser: StringDigitSubstitute = StringDigitSubstitute_StringDigitSubstituteUser; // island enum // gen:775f2075e6d2
pub const StringFormatFlagsLineLimit: StringFormatFlags = StringFormatFlags_StringFormatFlagsLineLimit; // island enum // gen:ac71d3e64396
pub const StringFormatFlagsNoClip: StringFormatFlags = StringFormatFlags_StringFormatFlagsNoClip; // island enum // gen:c56e3b0ee45e
pub const StringFormatFlagsNoFitBlackBox: StringFormatFlags = StringFormatFlags_StringFormatFlagsNoFitBlackBox; // island enum // gen:c307fc8c5ded
pub const StringFormatFlagsNoWrap: StringFormatFlags = StringFormatFlags_StringFormatFlagsNoWrap; // island enum // gen:6e76fbc82dd4
pub const StringTrimmingCharacter: StringTrimming = StringTrimming_StringTrimmingCharacter; // island enum // gen:1c4b24297325
pub const StringTrimmingNone: StringTrimming = StringTrimming_StringTrimmingNone; // island enum // gen:146eb1cd56e8
pub const TestControlForceBilinear: GpTestControlEnum = GpTestControlEnum_TestControlForceBilinear; // island enum // gen:c8de7b05db83
pub const TestControlGetBuildNumber: GpTestControlEnum = GpTestControlEnum_TestControlGetBuildNumber; // island enum // gen:15fa00adbb0a
pub const TestControlNoICM: GpTestControlEnum = GpTestControlEnum_TestControlNoICM; // island enum // gen:23ef5ff9dedb
pub const TextRenderingHintClearTypeGridFit: TextRenderingHint = TextRenderingHint_TextRenderingHintClearTypeGridFit; // island enum // gen:1ae20ac8a604
pub const TintEffect: EffectType = EffectType_TintEffect; // island enum // gen:f1ae087d2996
pub const UnitDisplay: Unit = Unit_UnitDisplay; // island enum // gen:3349fa559508
pub const UnitDocument: Unit = Unit_UnitDocument; // island enum // gen:2e2ee0f21714
pub const UnitInch: Unit = Unit_UnitInch; // island enum // gen:b4f2d9cfd879
pub const UnitMillimeter: Unit = Unit_UnitMillimeter; // island enum // gen:14841787f06a
pub const UnitPixel: Unit = Unit_UnitPixel; // island enum // gen:a635c1890162
pub const UnitPoint: Unit = Unit_UnitPoint; // island enum // gen:fc4d5b6b4abd
pub const UnitWorld: Unit = Unit_UnitWorld; // island enum // gen:2a3ffb541aa9
pub const UnknownImageFormat: Status = Status_UnknownImageFormat; // island enum // gen:ebdee4e3b64e
pub const UnsupportedGdiplusVersion: Status = Status_UnsupportedGdiplusVersion; // island enum // gen:96d6aee06252
pub const VT_BOOL: u16 = 11; // mi-rust/src/sys.rs // gen:4b8e78df36cd
pub const VT_LPWSTR: u16 = 31; // mf-rust/src/prelude.rs // gen:c7067e218449
pub const VT_VECTOR: u16 = 4096; // mf-rust/src/prelude.rs // gen:bf74069c4628
pub const WICBitmapEncoderNoCache: WICBitmapEncoderCacheOption = WICBitmapEncoderCacheOption_WICBitmapEncoderNoCache; // island enum // gen:d35dba229e89
pub const WICBitmapPaletteTypeCustom: WICBitmapPaletteType = WICBitmapPaletteType_WICBitmapPaletteTypeCustom; // island enum // gen:2d5899de6c7f
pub const WICBitmapPaletteTypeFixedBW: WICBitmapPaletteType = WICBitmapPaletteType_WICBitmapPaletteTypeFixedBW; // island enum // gen:1118d3c8bd10
pub const WICBitmapPaletteTypeFixedGray16: WICBitmapPaletteType = WICBitmapPaletteType_WICBitmapPaletteTypeFixedGray16; // island enum // gen:766cb62db206
pub const WICBitmapPaletteTypeFixedGray256: WICBitmapPaletteType = WICBitmapPaletteType_WICBitmapPaletteTypeFixedGray256; // island enum // gen:91bc0ee23f23
pub const WICBitmapPaletteTypeFixedGray4: WICBitmapPaletteType = WICBitmapPaletteType_WICBitmapPaletteTypeFixedGray4; // island enum // gen:6ceaec96d078
pub const WICBitmapPaletteTypeFixedHalftone125: WICBitmapPaletteType = WICBitmapPaletteType_WICBitmapPaletteTypeFixedHalftone125; // island enum // gen:9d0b1e53ed4a
pub const WICBitmapPaletteTypeFixedHalftone216: WICBitmapPaletteType = WICBitmapPaletteType_WICBitmapPaletteTypeFixedHalftone216; // island enum // gen:51051df156b3
pub const WICBitmapPaletteTypeFixedHalftone252: WICBitmapPaletteType = WICBitmapPaletteType_WICBitmapPaletteTypeFixedHalftone252; // island enum // gen:601ee5e2b432
pub const WICBitmapPaletteTypeFixedHalftone256: WICBitmapPaletteType = WICBitmapPaletteType_WICBitmapPaletteTypeFixedHalftone256; // island enum // gen:a36a4e60f8ad
pub const WICBitmapPaletteTypeFixedHalftone27: WICBitmapPaletteType = WICBitmapPaletteType_WICBitmapPaletteTypeFixedHalftone27; // island enum // gen:7025743c7490
pub const WICBitmapPaletteTypeFixedHalftone64: WICBitmapPaletteType = WICBitmapPaletteType_WICBitmapPaletteTypeFixedHalftone64; // island enum // gen:6973be818256
pub const WICBitmapPaletteTypeFixedHalftone8: WICBitmapPaletteType = WICBitmapPaletteType_WICBitmapPaletteTypeFixedHalftone8; // island enum // gen:75de536560ff
pub const WICPngFilterNone: WICPngFilterOption = WICPngFilterOption_WICPngFilterNone; // island enum // gen:c1bf6ace4958
pub const Win32Error: Status = Status_Win32Error; // island enum // gen:412309498c86
pub const WrapModeClamp: WrapMode = WrapMode_WrapModeClamp; // island enum // gen:4cb072d56175
pub const WrapModeTile: WrapMode = WrapMode_WrapModeTile; // island enum // gen:690e2c2f4eaa
pub const WrapModeTileFlipX: WrapMode = WrapMode_WrapModeTileFlipX; // island enum // gen:5a84349f98e9
pub const WrapModeTileFlipY: WrapMode = WrapMode_WrapModeTileFlipY; // island enum // gen:31860c5af929
pub const WrongState: Status = Status_WrongState; // island enum // gen:b66be268e716
pub const __WINE_DBCL_TRACE: __wine_debug_class = 3; // activeds-rust/src/prelude.rs // gen:845fcd2ce5ae
extern "C" {
    pub fn abs(x: i32) -> i32; // charmap-rust/src/prelude.rs // gen:0d23679e353a
    pub fn atan(x: f64) -> f64; // calc-rust/src/prelude.rs // gen:0fd416a7f094
    pub fn atan2(y: f64, x: f64) -> f64; // atan2-rust/src/lib.rs // gen:fb3152175afe
    pub fn ceil(x: f64) -> f64; // calc-rust/src/prelude.rs // gen:312c7ed869fa
    pub fn cos(x: f64) -> f64; // calc-rust/src/prelude.rs // gen:dc973bb6d849
    pub fn exp(x: f64) -> f64; // calc-rust/src/prelude.rs // gen:70e3d16f1ed2
    pub fn fabs(x: f64) -> f64; // calc-rust/src/prelude.rs // gen:e1ed7df7f860
    pub fn free(p: *mut c_void); // activeds-rust/src/prelude.rs // gen:0ad441c3c230
    pub fn malloc(size: usize) -> *mut c_void; // activeds-rust/src/prelude.rs // gen:86a212c6fd14
    pub fn realloc(p: *mut c_void, size: usize) -> *mut c_void; // activeds-rust/src/prelude.rs // gen:ce18447a16eb
    pub fn sin(x: f64) -> f64; // calc-rust/src/prelude.rs // gen:bb7374f0a882
    pub fn sqrt(x: f64) -> f64; // calc-rust/src/prelude.rs // gen:c7f92507f753
    pub fn tan(x: f64) -> f64; // calc-rust/src/prelude.rs // gen:48662f9e6476
}
extern "system" {
    pub fn AddFontMemResourceEx( pvFileView: PVOID, cjSize: DWORD, pvResrved: PVOID, pNumFonts: *mut DWORD, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:ae0560429de1
    pub fn BeginPath(hdc: HDC) -> BOOL; // aclui-rust/src/types_i386.rs // gen:61219a7950e9
    pub fn CloseEnhMetaFile(hdc: HDC) -> HENHMETAFILE; // aclui-rust/src/types_i386.rs // gen:b24a82748dfc
    pub fn CloseHandle(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:4a43278b42fd
    pub fn CoTaskMemAlloc(size: SIZE_T) -> LPVOID; // aclui-rust/src/types_i386.rs // gen:08edf66ac946
    pub fn CombineRgn( hrgnDest: HRGN, hrgnSrc1: HRGN, hrgnSrc2: HRGN, fnCombineMode: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:feb3c6425366
    pub fn CopyEnhMetaFileW(hemfSrc: HENHMETAFILE, pszFile: LPCWSTR) -> HENHMETAFILE; // aclui-rust/src/types_i386.rs // gen:45ab51d4d5d0
    pub fn CreateBrushIndirect(plb: *const LOGBRUSH) -> HBRUSH; // aclui-rust/src/types_i386.rs // gen:dae1f9aa1934
    pub fn CreateCompatibleDC(hdc: HDC) -> HDC; // aclui-rust/src/types_i386.rs // gen:791328af02e4
    pub fn CreateDIBSection( hdc: HDC, pbmi: *const BITMAPINFO, usage: UINT, ppvBits: *mut *mut ::core::ffi::c_void, hSection: HANDLE, offset: DWORD, ) -> HBITMAP; // aclui-rust/src/types_i386.rs // gen:f98efd08b26f
    pub fn CreateEnhMetaFileW(arg1: HDC, arg2: LPCWSTR, arg3: LPCRECT, arg4: LPCWSTR) -> HDC; // aclui-rust/src/types_i386.rs // gen:b250d3774341
    pub fn CreateFileMappingW( arg1: HANDLE, arg2: LPSECURITY_ATTRIBUTES, arg3: DWORD, arg4: DWORD, arg5: DWORD, arg6: LPCWSTR, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:8dbb86e9775c
    pub fn CreateFileW( arg1: LPCWSTR, arg2: DWORD, arg3: DWORD, arg4: LPSECURITY_ATTRIBUTES, arg5: DWORD, arg6: DWORD, arg7: HANDLE, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:90b2fdf62411
    pub fn CreateFontIndirectW(arg1: *const LOGFONTW) -> HFONT; // aclui-rust/src/types_i386.rs // gen:6613fc3d512a
    pub fn CreateIcon( arg1: HINSTANCE, arg2: ::core::ffi::c_int, arg3: ::core::ffi::c_int, arg4: BYTE, arg5: BYTE, arg6: *const BYTE, arg7: *const BYTE, ) -> HICON; // aclui-rust/src/types_i386.rs // gen:8f07d6078e81
    pub fn CreatePolygonRgn( pptl: *const POINT, cPoint: ::core::ffi::c_int, iMode: ::core::ffi::c_int, ) -> HRGN; // aclui-rust/src/types_i386.rs // gen:6ac2a3de8984
    pub fn CreateRectRgn( arg1: ::core::ffi::c_int, arg2: ::core::ffi::c_int, arg3: ::core::ffi::c_int, arg4: ::core::ffi::c_int, ) -> HRGN; // aclui-rust/src/types_i386.rs // gen:c0a65bdcc8c6
    pub fn CreateSolidBrush(arg1: COLORREF) -> HBRUSH; // aclui-rust/src/types_i386.rs // gen:d5d302ae374f
    pub fn CreateStreamOnHGlobal( hGlobal: HGLOBAL, fDeleteOnRelease: BOOL, ppstm: *mut LPSTREAM, ) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:d826b33f324f
    pub fn DeleteDC(arg1: HDC) -> BOOL; // aclui-rust/src/types_i386.rs // gen:879520c6bc24
    pub fn DeleteEnhMetaFile(arg1: HENHMETAFILE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:673b5e937dcb
    pub fn DeleteMetaFile(arg1: HMETAFILE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:d3139b2168c2
    pub fn DeleteObject(arg1: HGDIOBJ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:000f9d795415
    pub fn DisableThreadLibraryCalls(arg1: HMODULE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:111127023c7f
    pub fn Ellipse( arg1: HDC, arg2: ::core::ffi::c_int, arg3: ::core::ffi::c_int, arg4: ::core::ffi::c_int, arg5: ::core::ffi::c_int, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:5c6c273b46cd
    pub fn EndPath(arg1: HDC) -> BOOL; // aclui-rust/src/types_i386.rs // gen:0239ee32e9ba
    pub fn EnterCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:b4d73724c7aa
    pub fn EnumEnhMetaFile( arg1: HDC, arg2: HENHMETAFILE, arg3: ENHMFENUMPROC, arg4: PVOID, arg5: LPCRECT, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:158079822796
    pub fn EnumFontFamiliesExW( arg1: HDC, arg2: PLOGFONTW, arg3: FONTENUMPROCW, arg4: LPARAM, arg5: DWORD, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:1807f33d4f28
    pub fn EnumFontFamiliesW( arg1: HDC, arg2: LPCWSTR, arg3: FONTENUMPROCW, arg4: LPARAM, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:6c118f496156
    pub fn EqualRgn(arg1: HRGN, arg2: HRGN) -> BOOL; // aclui-rust/src/types_i386.rs // gen:b061e17b105a
    pub fn ExtCreatePen( iPenStyle: DWORD, cWidth: DWORD, plbrush: *const LOGBRUSH, cStyle: DWORD, pstyle: *const DWORD, ) -> HPEN; // aclui-rust/src/types_i386.rs // gen:14bd6dea203e
    pub fn ExtSelectClipRgn(arg1: HDC, arg2: HRGN, arg3: ::core::ffi::c_int) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:f71ced1c6e8a
    pub fn ExtTextOutW( hdc: HDC, x: ::core::ffi::c_int, y: ::core::ffi::c_int, options: UINT, lprect: *const RECT, lpString: LPCWSTR, c: UINT, lpDx: *const INT, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:4b6ac83351df
    pub fn FillPath(arg1: HDC) -> BOOL; // aclui-rust/src/types_i386.rs // gen:4b84f3e9f7c6
    pub fn GdiAlphaBlend( arg1: HDC, arg2: ::core::ffi::c_int, arg3: ::core::ffi::c_int, arg4: ::core::ffi::c_int, arg5: ::core::ffi::c_int, arg6: HDC, arg7: ::core::ffi::c_int, arg8: ::core::ffi::c_int, arg9: ::core::ffi::c_int, arg10: ::core::ffi::c_int, arg11: BLENDFUNCTION, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:7f9e77fa464a
    pub fn GdiComment(hdc: HDC, nSize: UINT, lpData: *const BYTE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:d210a571f03c
    pub fn GdiFlush() -> BOOL; // aclui-rust/src/types_i386.rs // gen:50c594e23a08
    pub fn GetCharABCWidthsW(hdc: HDC, wFirst: UINT, wLast: UINT, lpABC: LPABC) -> BOOL; // aclui-rust/src/types_i386.rs // gen:c79887eb314e
    pub fn GetClientRect(arg1: HWND, arg2: LPRECT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:ef10fc0cc6f5
    pub fn GetClipBox(arg1: HDC, arg2: LPRECT) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:0e1e3c7866be
    pub fn GetClipRgn(arg1: HDC, arg2: HRGN) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:f1bea2ca490a
    pub fn GetCurrentObject(arg1: HDC, arg2: UINT) -> HGDIOBJ; // aclui-rust/src/types_i386.rs // gen:44fc77ede19d
    pub fn GetDC(arg1: HWND) -> HDC; // aclui-rust/src/types_i386.rs // gen:39c5b894d19a
    pub fn GetDIBits( hdc: HDC, hbm: HBITMAP, start: UINT, cLines: UINT, lpvBits: LPVOID, lpbmi: LPBITMAPINFO, usage: UINT, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:501e605948b1
    pub fn GetDeviceCaps(arg1: HDC, arg2: ::core::ffi::c_int) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:6d490a0cfd9b
    pub fn GetEnhMetaFileBits(hEMF: HENHMETAFILE, nSize: UINT, lpData: LPBYTE) -> UINT; // aclui-rust/src/types_i386.rs // gen:8710e738f2b7
    pub fn GetEnhMetaFileHeader( hemf: HENHMETAFILE, nSize: UINT, lpEnhMetaHeader: LPENHMETAHEADER, ) -> UINT; // aclui-rust/src/types_i386.rs // gen:3d914269480d
    pub fn GetEnhMetaFileW(arg1: LPCWSTR) -> HENHMETAFILE; // aclui-rust/src/types_i386.rs // gen:51227888b933
    pub fn GetFileSizeEx(arg1: HANDLE, arg2: PLARGE_INTEGER) -> BOOL; // aclui-rust/src/types_i386.rs // gen:42db974baa0e
    pub fn GetFontData( hdc: HDC, dwTable: DWORD, dwOffset: DWORD, pvBuffer: PVOID, cjBuffer: DWORD, ) -> DWORD; // aclui-rust/src/types_i386.rs // gen:900a9cc6545f
    pub fn GetGlobalFontLinkObject(unknown: *mut *mut core::ffi::c_void,) -> HRESULT; // mlang-rust/src/mlang/mlang.rs // gen:a872a56177a8
    pub fn GetGlyphIndicesW( hdc: HDC, lpstr: LPCWSTR, c: ::core::ffi::c_int, pgi: LPWORD, fl: DWORD, ) -> DWORD; // aclui-rust/src/types_i386.rs // gen:5de6eeb423c8
    pub fn GetGlyphOutlineW( hdc: HDC, uChar: UINT, fuFormat: UINT, lpgm: LPGLYPHMETRICS, cjBuffer: DWORD, pvBuffer: LPVOID, lpmat2: *const MAT2, ) -> DWORD; // aclui-rust/src/types_i386.rs // gen:22346f561fe5
    pub fn GetIconInfo(arg1: HICON, arg2: PICONINFO) -> BOOL; // aclui-rust/src/types_i386.rs // gen:1a504cdda83b
    pub fn GetLastError() -> DWORD; // aclui-rust/src/types_i386.rs // gen:50e246193424
    pub fn GetMetaFileBitsEx(hMF: HMETAFILE, cbBuffer: UINT, lpData: LPVOID) -> UINT; // aclui-rust/src/types_i386.rs // gen:fe96bd19330b
    pub fn GetMetaFileW(arg1: LPCWSTR) -> HMETAFILE; // aclui-rust/src/types_i386.rs // gen:586d1ed073b8
    pub fn GetObjectA(h: HANDLE, c: ::core::ffi::c_int, pv: LPVOID) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:9d28f862cb24
    pub fn GetObjectType(arg1: HGDIOBJ) -> DWORD; // aclui-rust/src/types_i386.rs // gen:431fb9ea4664
    pub fn GetObjectW(h: HANDLE, c: ::core::ffi::c_int, pv: LPVOID) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:aec63b366473
    pub fn GetOutlineTextMetricsW(hdc: HDC, cjCopy: UINT, potm: LPOUTLINETEXTMETRICW) -> UINT; // aclui-rust/src/types_i386.rs // gen:887721068de4
    pub fn GetRegionData(hrgn: HRGN, nCount: DWORD, lpRgnData: LPRGNDATA) -> DWORD; // aclui-rust/src/types_i386.rs // gen:ea04a207cb37
    pub fn GetRgnBox(arg1: HRGN, arg2: LPRECT) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:9a8c9427c2fc
    pub fn GetStockObject(arg1: ::core::ffi::c_int) -> HGDIOBJ; // aclui-rust/src/types_i386.rs // gen:8772d4db357e
    pub fn GetSystemDefaultLangID() -> LANGID; // desk-rust/src/types_i386.rs // gen:8f5f3baecf12
    pub fn GetTextExtentExPointW( hdc: HDC, lpszString: LPCWSTR, cchString: ::core::ffi::c_int, nMaxExtent: ::core::ffi::c_int, lpnFit: LPINT, lpnDx: LPINT, lpSize: LPSIZE, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:d2c0e8e607cf
    pub fn GetTextFaceW(hdc: HDC, c: ::core::ffi::c_int, lpName: LPWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:fbe1e13a85fa
    pub fn GetTextMetricsW(arg1: HDC, arg2: LPTEXTMETRICW) -> BOOL; // aclui-rust/src/types_i386.rs // gen:8da3730fd8d4
    pub fn GetTransform(arg1: HDC, arg2: DWORD, arg3: *mut XFORM) -> BOOL; // aclui-rust/src/types_i386.rs // gen:4a9f0e0406cc
    pub fn IsRectEmpty(arg1: LPCRECT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:56044909b2d0
    pub fn IsValidCodePage(arg1: UINT) -> BOOL; // desk-rust/src/types_i386.rs // gen:e8a32f7ae3a7
    pub fn LeaveCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:d32c25758174
    pub fn LoadImageW( hInst: HINSTANCE, name: LPCWSTR, type_: UINT, cx: ::core::ffi::c_int, cy: ::core::ffi::c_int, fuLoad: UINT, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:b8f760afa374
    pub fn MapViewOfFile( arg1: HANDLE, arg2: DWORD, arg3: DWORD, arg4: DWORD, arg5: SIZE_T, ) -> PVOID; // aclui-rust/src/types_i386.rs // gen:dbd1b9e35493
    pub fn ModifyWorldTransform(arg1: HDC, arg2: *const XFORM, arg3: DWORD) -> BOOL; // aclui-rust/src/types_i386.rs // gen:6f89b399c30b
    pub fn MultiByteToWideChar( arg1: UINT, arg2: DWORD, arg3: LPCSTR, arg4: ::core::ffi::c_int, arg5: LPWSTR, arg6: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:364345b52ec2
    pub fn OffsetRect(arg1: LPRECT, arg2: ::core::ffi::c_int, arg3: ::core::ffi::c_int) -> BOOL; // aclui-rust/src/types_i386.rs // gen:268f21e4edae
    pub fn PathToRegion(arg1: HDC) -> HRGN; // aclui-rust/src/types_i386.rs // gen:6266eb44c853
    pub fn Pie( arg1: HDC, arg2: ::core::ffi::c_int, arg3: ::core::ffi::c_int, arg4: ::core::ffi::c_int, arg5: ::core::ffi::c_int, arg6: ::core::ffi::c_int, arg7: ::core::ffi::c_int, arg8: ::core::ffi::c_int, arg9: ::core::ffi::c_int, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:a037cee1cc14
    pub fn PlayEnhMetaFileRecord( hdc: HDC, pht: LPHANDLETABLE, pmr: *const ENHMETARECORD, cht: UINT, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:cbea901bd4a2
    pub fn PolyDraw(hdc: HDC, apt: *const POINT, aj: *const BYTE, cpt: ::core::ffi::c_int) -> BOOL; // aclui-rust/src/types_i386.rs // gen:947ce33f264c
    pub fn Polygon(hdc: HDC, apt: *const POINT, cpt: ::core::ffi::c_int) -> BOOL; // aclui-rust/src/types_i386.rs // gen:eec0b180d1a0
    pub fn PropVariantClear(pvar: *mut PROPVARIANT) -> HRESULT; // mf-rust/src/prelude.rs // gen:29dd8f18153d
    pub fn PtInRegion(arg1: HRGN, arg2: ::core::ffi::c_int, arg3: ::core::ffi::c_int) -> BOOL; // aclui-rust/src/types_i386.rs // gen:249a8bcfb5cc
    pub fn RectInRegion(arg1: HRGN, arg2: LPCRECT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:02bdb9c67d8a
    pub fn Rectangle( arg1: HDC, arg2: ::core::ffi::c_int, arg3: ::core::ffi::c_int, arg4: ::core::ffi::c_int, arg5: ::core::ffi::c_int, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:9abb05a9a8ca
    pub fn ReleaseDC(arg1: HWND, arg2: HDC) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:0952239cd2d2
    pub fn RestoreDC(arg1: HDC, arg2: ::core::ffi::c_int) -> BOOL; // aclui-rust/src/types_i386.rs // gen:126bcc801d3d
    pub fn SHCreateStreamOnFileW(arg1: LPCWSTR, arg2: DWORD, arg3: *mut *mut IStream) -> HRESULT; // acppage-rust/src/types_i386.rs // gen:e06e5ddb5de3
    pub fn SaveDC(arg1: HDC) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:2ed1c66b6140
    pub fn SelectClipPath(arg1: HDC, arg2: ::core::ffi::c_int) -> BOOL; // aclui-rust/src/types_i386.rs // gen:0df789cea5ad
    pub fn SelectClipRgn(arg1: HDC, arg2: HRGN) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:a49728d1b0b7
    pub fn SelectObject(arg1: HDC, arg2: HGDIOBJ) -> HGDIOBJ; // aclui-rust/src/types_i386.rs // gen:6f8d653c63e8
    pub fn SetBkMode(arg1: HDC, arg2: ::core::ffi::c_int) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:9b06fd5ac7e7
    pub fn SetEnhMetaFileBits(nSize: UINT, pb: *const BYTE) -> HENHMETAFILE; // aclui-rust/src/types_i386.rs // gen:6b91686c09b3
    pub fn SetGraphicsMode(arg1: HDC, arg2: ::core::ffi::c_int) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:7cb67767f1e0
    pub fn SetMapMode(arg1: HDC, arg2: ::core::ffi::c_int) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:185e2b697069
    pub fn SetMetaFileBitsEx(cbBuffer: UINT, lpData: *const BYTE) -> HMETAFILE; // aclui-rust/src/types_i386.rs // gen:5a165854f787
    pub fn SetPolyFillMode(arg1: HDC, arg2: ::core::ffi::c_int) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:287abb5f32e9
    pub fn SetRect( arg1: LPRECT, arg2: ::core::ffi::c_int, arg3: ::core::ffi::c_int, arg4: ::core::ffi::c_int, arg5: ::core::ffi::c_int, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:9d720f054480
    pub fn SetStretchBltMode(arg1: HDC, arg2: ::core::ffi::c_int) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:d70ff0ac3f31
    pub fn SetTextAlign(arg1: HDC, arg2: UINT) -> UINT; // aclui-rust/src/types_i386.rs // gen:f07ee72b3f0c
    pub fn SetTextColor(arg1: HDC, arg2: COLORREF) -> COLORREF; // aclui-rust/src/types_i386.rs // gen:fdf2d6a2a524
    pub fn SetViewportOrgEx( arg1: HDC, arg2: ::core::ffi::c_int, arg3: ::core::ffi::c_int, arg4: LPPOINT, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:5a3129aff9be
    pub fn SetWinMetaFileBits( nSize: UINT, lpMeta16Data: *const BYTE, hdcRef: HDC, lpMFP: *const METAFILEPICT, ) -> HENHMETAFILE; // aclui-rust/src/types_i386.rs // gen:e8768610108a
    pub fn SetWindowOrgEx( arg1: HDC, arg2: ::core::ffi::c_int, arg3: ::core::ffi::c_int, arg4: LPPOINT, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:2e9c57d49fcb
    pub fn StretchBlt( arg1: HDC, arg2: ::core::ffi::c_int, arg3: ::core::ffi::c_int, arg4: ::core::ffi::c_int, arg5: ::core::ffi::c_int, arg6: HDC, arg7: ::core::ffi::c_int, arg8: ::core::ffi::c_int, arg9: ::core::ffi::c_int, arg10: ::core::ffi::c_int, arg11: DWORD, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:5c0e097bf9d2
    pub fn StrokeAndFillPath(arg1: HDC) -> BOOL; // aclui-rust/src/types_i386.rs // gen:4a9a56d4f9bc
    pub fn UnmapViewOfFile(arg1: LPCVOID) -> BOOL; // aclui-rust/src/types_i386.rs // gen:80b0457f5c41
    pub fn VariantInit(arg1: *mut VARIANT); // msctf-rust/src/types_i386.rs // gen:fca98c79a4f1
    pub fn WideCharToMultiByte( arg1: UINT, arg2: DWORD, arg3: LPCWSTR, arg4: ::core::ffi::c_int, arg5: LPSTR, arg6: ::core::ffi::c_int, arg7: LPCSTR, arg8: LPBOOL, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:0e129f7cfff2
    pub fn WindowFromDC(hDC: HDC) -> HWND; // aclui-rust/src/types_i386.rs // gen:9452d0b1c745
    pub fn lstrcpyW(lpString1: LPWSTR, lpString2: LPCWSTR) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:eea6eb419b40
    pub fn lstrcpynW(arg1: LPWSTR, arg2: LPCWSTR, arg3: ::core::ffi::c_int) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:0abd4a9770ae
    pub fn lstrlenW(arg1: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:244f3df56f54
}
// ==== end port resolve ====

// ==== port resolve: cross-TU definitions (generated) ====
pub use crate::gdiplus::pen::BrushTypeSolidColor;
pub use crate::gdiplus::graphicspath::GdipAddPathArc;
pub use crate::gdiplus::graphicspath::GdipAddPathBeziers;
pub use crate::gdiplus::graphicspath::GdipAddPathClosedCurve2;
pub use crate::gdiplus::graphicspath::GdipAddPathCurve2;
pub use crate::gdiplus::graphicspath::GdipAddPathEllipse;
pub use crate::gdiplus::graphicspath::GdipAddPathLine2;
pub use crate::gdiplus::graphicspath::GdipAddPathLine2I;
pub use crate::gdiplus::graphicspath::GdipAddPathPie;
pub use crate::gdiplus::graphicspath::GdipAddPathPolygon;
pub use crate::gdiplus::graphicspath::GdipAddPathPolygonI;
pub use crate::gdiplus::graphicspath::GdipAddPathRectangles;
pub use crate::gdiplus::image::GdipBitmapGetPixel;
pub use crate::gdiplus::image::GdipBitmapLockBits;
pub use crate::gdiplus::image::GdipBitmapSetPixel;
pub use crate::gdiplus::image::GdipBitmapUnlockBits;
pub use crate::gdiplus::image::GdipCloneBitmapArea;
pub use crate::gdiplus::image::GdipCloneImage;
pub use crate::gdiplus::imageattributes::GdipCloneImageAttributes;
pub use crate::gdiplus::graphicspath::GdipClonePath;
pub use crate::gdiplus::region::GdipCloneRegion;
pub use crate::gdiplus::region::GdipCombineRegionPath;
pub use crate::gdiplus::region::GdipCombineRegionRect;
pub use crate::gdiplus::region::GdipCombineRegionRectI;
pub use crate::gdiplus::region::GdipCombineRegionRegion;
pub use crate::gdiplus::imageattributes::GdipCreateImageAttributes;
pub use crate::gdiplus::matrix::GdipCreateMatrix;
pub use crate::gdiplus::metafile::GdipCreateMetafileFromEmf;
pub use crate::gdiplus::metafile::GdipCreateMetafileFromWmf;
pub use crate::gdiplus::graphicspath::GdipCreatePath;
pub use crate::gdiplus::pen::GdipCreatePen2;
pub use crate::gdiplus::region::GdipCreateRegion;
pub use crate::gdiplus::region::GdipCreateRegionHrgn;
pub use crate::gdiplus::region::GdipCreateRegionPath;
pub use crate::gdiplus::region::GdipCreateRegionRect;
pub use crate::gdiplus::matrix::GdipDeleteMatrix;
pub use crate::gdiplus::graphicspath::GdipDeletePath;
pub use crate::gdiplus::pen::GdipDeletePen;
pub use crate::gdiplus::region::GdipDeleteRegion;
pub use crate::gdiplus::image::GdipDisposeImage;
pub use crate::gdiplus::imageattributes::GdipDisposeImageAttributes;
pub use crate::gdiplus::metafile::GdipEnumerateMetafileSrcRectDestPoints;
pub use crate::gdiplus::graphicspath::GdipFlattenPath;
pub use crate::gdiplus::graphics::GdipGetDpiY;
pub use crate::gdiplus::image::GdipGetImageBounds;
pub use crate::gdiplus::image::GdipGetImageHeight;
pub use crate::gdiplus::image::GdipGetImageWidth;
pub use crate::gdiplus::graphicspath::GdipGetPathWorldBounds;
pub use crate::gdiplus::region::GdipGetRegionBounds;
pub use crate::gdiplus::region::GdipGetRegionHRgn;
pub use crate::gdiplus::matrix::GdipInvertMatrix;
pub use crate::gdiplus::region::GdipIsEmptyRegion;
pub use crate::gdiplus::matrix::GdipIsMatrixIdentity;
pub use crate::gdiplus::region::GdipIsVisibleRegionPoint;
pub use crate::gdiplus::region::GdipIsVisibleRegionRect;
pub use crate::gdiplus::matrix::GdipMultiplyMatrix;
pub use crate::gdiplus::metafile::GdipPlayMetafileRecord;
pub use crate::gdiplus::matrix::GdipRotateMatrix;
pub use crate::gdiplus::matrix::GdipScaleMatrix;
pub use crate::gdiplus::region::GdipSetEmpty;
pub use crate::gdiplus::region::GdipSetInfinite;
pub use crate::gdiplus::matrix::GdipSetMatrixElements;
pub use crate::gdiplus::pen::GdipSetPenCustomEndCap;
pub use crate::gdiplus::pen::GdipSetPenCustomStartCap;
pub use crate::gdiplus::pen::GdipSetPenDashOffset;
pub use crate::gdiplus::pen::GdipSetPenDashStyle;
pub use crate::gdiplus::pen::GdipSetPenEndCap;
pub use crate::gdiplus::pen::GdipSetPenLineJoin;
pub use crate::gdiplus::pen::GdipSetPenMiterLimit;
pub use crate::gdiplus::pen::GdipSetPenStartCap;
pub use crate::gdiplus::matrix::GdipTransformMatrixPoints;
pub use crate::gdiplus::graphicspath::GdipTransformPath;
pub use crate::gdiplus::region::GdipTransformRegion;
pub use crate::gdiplus::matrix::GdipTranslateMatrix;
pub use crate::gdiplus::region::GdipTranslateRegion;
pub use crate::gdiplus::graphicspath::GdipWidenPath;
pub use crate::gdiplus::metafile::METAFILE_AddSimpleProperty;
pub use crate::gdiplus::metafile::METAFILE_BeginContainer;
pub use crate::gdiplus::metafile::METAFILE_BeginContainerNoParams;
pub use crate::gdiplus::metafile::METAFILE_DrawArc;
pub use crate::gdiplus::metafile::METAFILE_DrawDriverString;
pub use crate::gdiplus::metafile::METAFILE_DrawEllipse;
pub use crate::gdiplus::metafile::METAFILE_DrawImagePointsRect;
pub use crate::gdiplus::metafile::METAFILE_DrawPath;
pub use crate::gdiplus::metafile::METAFILE_DrawRectangles;
pub use crate::gdiplus::metafile::METAFILE_EndContainer;
pub use crate::gdiplus::metafile::METAFILE_FillEllipse;
pub use crate::gdiplus::metafile::METAFILE_FillPath;
pub use crate::gdiplus::metafile::METAFILE_FillPie;
pub use crate::gdiplus::metafile::METAFILE_FillRectangles;
pub use crate::gdiplus::metafile::METAFILE_FillRegion;
pub use crate::gdiplus::metafile::METAFILE_Free;
pub use crate::gdiplus::metafile::METAFILE_GetDC;
pub use crate::gdiplus::metafile::METAFILE_GetGraphicsContext;
pub use crate::gdiplus::metafile::METAFILE_GraphicsClear;
pub use crate::gdiplus::metafile::METAFILE_GraphicsDeleted;
pub use crate::gdiplus::metafile::METAFILE_MultiplyWorldTransform;
pub use crate::gdiplus::metafile::METAFILE_OffsetClip;
pub use crate::gdiplus::metafile::METAFILE_ReleaseDC;
pub use crate::gdiplus::metafile::METAFILE_ResetClip;
pub use crate::gdiplus::metafile::METAFILE_ResetWorldTransform;
pub use crate::gdiplus::metafile::METAFILE_RestoreGraphics;
pub use crate::gdiplus::metafile::METAFILE_RotateWorldTransform;
pub use crate::gdiplus::metafile::METAFILE_SaveGraphics;
pub use crate::gdiplus::metafile::METAFILE_ScaleWorldTransform;
pub use crate::gdiplus::metafile::METAFILE_SetClipPath;
pub use crate::gdiplus::metafile::METAFILE_SetClipRect;
pub use crate::gdiplus::metafile::METAFILE_SetClipRegion;
pub use crate::gdiplus::metafile::METAFILE_SetPageTransform;
pub use crate::gdiplus::metafile::METAFILE_SetRenderingOrigin;
pub use crate::gdiplus::metafile::METAFILE_SetWorldTransform;
pub use crate::gdiplus::metafile::METAFILE_TranslateWorldTransform;
pub use crate::gdiplus::graphicspath::PathPointTypeCloseSubpath;
pub use crate::gdiplus::graphicspath::PathPointTypePathMarker;
pub use crate::gdiplus::graphicspath::PathPointTypeStart;
pub use crate::gdiplus::graphicspath::__WINE_DBCL_FIXME;
pub use crate::gdiplus::image::convert_pixels;
pub use crate::gdiplus::gdiplus::debugstr_pointf;
pub use crate::gdiplus::gdiplus::debugstr_rectf;
pub use crate::gdiplus::stringformat::free_generic_string_formats;
pub use crate::gdiplus::graphics::get_log_fontW;
pub use crate::gdiplus::stringformat::init_generic_string_formats;
pub use crate::gdiplus::gdiplus::pixels_to_units;
pub use crate::gdiplus::graphics::transform_properties;
pub use crate::gdiplus::gdiplus::units_to_pixels;
pub use crate::gdiplus::graphicspath::widen_flat_path_anchors;
pub use crate::gdiplus::region::write_region_data;
// ==== end cross-TU definitions ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, RtlUnicodeStringPrintf, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbLengthW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfExW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};
pub use conutils_h::{AnsiText, Binary, CON_STREAM, CON_STREAM_MODE, CON_WRITE_FUNC, ConInitStdStreams, ConInitStdStreamsAndMode, ConMsgPrintf, ConMsgPuts, ConPrintf, ConPrintfV, ConPuts, ConResMsgPrintf, ConResMsgPrintfEx, ConResPrintf, ConResPrintfEx, ConResPrintfV, ConResPuts, ConResPutsEx, ConSetThreadUILanguage, ConStdStreamsSetCacheCodePage, ConStreamGetOSHandle, ConStreamInit, ConStreamInitEx, ConStreamSetCacheCodePage, ConStreamSetMode, ConStreamSetOSHandle, ConStreamWrite, ConWrite, INVALID_CP, K32LoadStringW, PCON_STREAM, StdErr, StdIn, StdOut, UTF16Text, UTF8Text, WideText, csStdErr, csStdIn, csStdOut};
pub use winelist_rust::{list_add_after, list_add_before, list_add_head, list_add_tail, list_count, list_empty, list_head, list_init, list_move_head, list_move_tail, list_next, list_prev, list_remove, list_tail};

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// ColorChannelFlags: c2rust, imageattributes.c
pub type ColorChannelFlags = ::core::ffi::c_uint;
// GpFlushIntention: c2rust, graphics.c
pub type GpFlushIntention = FlushIntention;
// GpMatrixOrder: c2rust, brush.c
pub type GpMatrixOrder = MatrixOrder;
// GpPenType: c2rust, pen.c
pub type GpPenType = PenType;
// GpPoint: c2rust, brush.c
pub type GpPoint = Point;
// GpRect: c2rust, brush.c
pub type GpRect = Rect;
// keyword_info: c2rust, image.c
#[derive(Copy, Clone)]
#[repr(C)]
pub struct keyword_info {
    pub name: *const ::core::ffi::c_char,
    pub propid: PROPID,
}
// ==== end port local types ====

// ==== port externs: C functions declared outside the island -- c2rust signature, clang calling convention (generated -- `rustconv port resolve`) ====
extern "C" {
    pub fn _snprintf(
        _Dest: *mut ::core::ffi::c_char,
        _Count: size_t,
        _Format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int; // image.c
    pub fn _wcsicmp(_Str1: *const wchar_t, _Str2: *const wchar_t) -> ::core::ffi::c_int; // font.c
    pub fn ros_dbg_log(
        cls: __wine_debug_class,
        ch: *mut __wine_debug_channel,
        file: *const ::core::ffi::c_char,
        func: *const ::core::ffi::c_char,
        line: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int; // brush.c
    pub fn strcmp(
        _Str1: *const ::core::ffi::c_char,
        _Str2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int; // image.c
    pub fn strlen(_Str: *const ::core::ffi::c_char) -> size_t; // image.c
}
extern "system" {
    pub fn WICConvertBitmapSource(
        dstFormat: REFWICPixelFormatGUID,
        pISrc: *mut IWICBitmapSource,
        ppIDst: *mut *mut IWICBitmapSource,
    ) -> HRESULT; // image.c
    pub fn WICCreateImagingFactory_Proxy(_: UINT, _: *mut *mut IWICImagingFactory) -> HRESULT; // image.c
}
pub use crate::prelude::_snprintf as snprintf; // sdk alias
pub use crate::prelude::_wcsicmp as wcsicmp; // sdk alias
// ==== end port externs ====

// ==== port resolve: wine debug channels (generated) ====
pub type __wine_debug_class = ::core::ffi::c_int; // enum, wine/debug.h
#[repr(C)]
pub struct __wine_debug_channel { // wine/debug.h
    pub flags: ::core::ffi::c_uchar,
    pub name: [::core::ffi::c_char; 15],
}
pub static mut __wine_dbch_gdiplus: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x67\x64\x69\x70\x6c\x75\x73\x00\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch___default: *mut __wine_debug_channel =
    unsafe { &raw mut __wine_dbch_gdiplus };
// ==== end wine debug channels ====

// ==== port macros: SDK header macros, lowered from the preprocessor's own expansion (generated -- re-run `rustconv port macros`) ====
#[macro_export] macro_rules! GET_BE_DWORD { ($p0:expr $(,)?) => { (((((((((((((((((((((((((((((((($p0) as DWORD_PTR) >> 16) & 0xffff)) as WORD)) as DWORD_PTR) >> 8) & 0xff)) as BYTE)) as DWORD_PTR) & 0xff)) as BYTE)) as c_int) | ((((((((((((((((((((($p0) as DWORD_PTR) >> 16) & 0xffff)) as WORD)) as DWORD_PTR) & 0xff)) as BYTE)) as DWORD_PTR) & 0xff)) as BYTE)) as WORD)) as c_int) << 8))) as WORD)) as DWORD_PTR) & 0xffff)) as WORD)) as DWORD) | ((((((((((((((((((((((((((((($p0) as DWORD_PTR) & 0xffff)) as WORD)) as DWORD_PTR) >> 8) & 0xff)) as BYTE)) as DWORD_PTR) & 0xff)) as BYTE)) as c_int) | (((((((((((((((((((($p0) as DWORD_PTR) & 0xffff)) as WORD)) as DWORD_PTR) & 0xff)) as BYTE)) as DWORD_PTR) & 0xff)) as BYTE)) as WORD)) as c_int) << 8))) as WORD)) as DWORD_PTR) & 0xffff)) as WORD)) as DWORD) << 16))) as LONG) }; } // gen:2379796a7474
#[macro_export] macro_rules! GET_BE_WORD { ($p0:expr $(,)?) => { (((((((((((((((($p0) as DWORD_PTR) >> 8) & 0xff)) as BYTE)) as DWORD_PTR) & 0xff)) as BYTE)) as c_int) | ((((((((((((((($p0) as DWORD_PTR) & 0xff)) as BYTE)) as DWORD_PTR) & 0xff)) as BYTE)) as WORD)) as c_int) << 8))) as WORD) }; } // gen:8721e2a12364
#[macro_export] macro_rules! IsEqualCLSID { ($p0:expr, $p1:expr $(,)?) => { (((memcmp((($p0) as _), (($p1) as _), ((core::mem::size_of::<GUID>()) as _))) as isize == 0) as c_int) }; } // gen:f2d273a54bca
#[macro_export] macro_rules! IsEqualIID { ($p0:expr, $p1:expr $(,)?) => { (((memcmp((($p0) as _), (($p1) as _), ((core::mem::size_of::<GUID>()) as _))) as isize == 0) as c_int) }; } // gen:aa85287a8771
#[macro_export] macro_rules! PropVariantInit { ($p0:expr $(,)?) => { memset((($p0) as _), ((0) as _), ((core::mem::size_of::<PROPVARIANT>()) as _)) }; } // gen:f24837ee355e
#[macro_export] macro_rules! isnan { ($p0:expr $(,)?) => { ((_isnan((($p0) as f64)) != 0) as c_int) }; } // gen:89f53498fcc9
#[macro_export] macro_rules! max { ($p0:expr, $p1:expr $(,)?) => { (if ((($p0 > $p1) as c_int)) as isize != 0 { $p0 } else { $p1 }) }; } // gen:29bb71d79dfd
#[macro_export] macro_rules! min { ($p0:expr, $p1:expr $(,)?) => { (if ((($p0 < $p1) as c_int)) as isize != 0 { $p0 } else { $p1 }) }; } // gen:fb1d8a90940a
pub const E_FAIL: HRESULT = ((0x80004005u32) as HRESULT); // gen:1275c1cb9e8d
#[inline] // gen:6d9bf9a2a53d
pub unsafe fn IMLangFontLink_GetStrCodePages(This: *mut IMLangFontLink, pszSrc: *const WCHAR, cchSrc: LONG, dwPriorityCodePages: DWORD, pdwCodePages: *mut DWORD, pcchCodePages: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).GetStrCodePages.unwrap_unchecked())(This, pszSrc, cchSrc, dwPriorityCodePages, pdwCodePages, pcchCodePages) } // widl C wrapper
#[inline] // gen:694140dc6db5
pub unsafe fn IMLangFontLink_MapFont(This: *mut IMLangFontLink, hDC: HDC, dwCodePages: DWORD, hSrcFont: HFONT, phDestFont: *mut HFONT) -> HRESULT { ((*(*This).lpVtbl).MapFont.unwrap_unchecked())(This, hDC, dwCodePages, hSrcFont, phDestFont) } // widl C wrapper
#[inline] // gen:240d7e786901
pub unsafe fn IMLangFontLink_Release(This: *mut IMLangFontLink) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:e17664a8b2f7
pub unsafe fn IMLangFontLink_ReleaseFont(This: *mut IMLangFontLink, hFont: HFONT) -> HRESULT { ((*(*This).lpVtbl).ReleaseFont.unwrap_unchecked())(This, hFont) } // widl C wrapper
#[inline] // gen:392e7712db29
pub unsafe fn IPropertyBag2_Release(This: *mut IPropertyBag2) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:43829d658c65
pub unsafe fn IPropertyBag2_Write(This: *mut IPropertyBag2, cProperties: ULONG, pPropBag: *mut PROPBAG2, pvarValue: *mut VARIANT) -> HRESULT { ((*(*This).lpVtbl).Write.unwrap_unchecked())(This, cProperties, pPropBag, pvarValue) } // widl C wrapper
#[inline] // gen:0a1347f446dd
pub unsafe fn IStream_AddRef(This: *mut IStream) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:57df1036880d
pub unsafe fn IStream_Read(This: *mut IStream, pv: *mut ::core::ffi::c_void, cb: ULONG, pcbRead: *mut ULONG) -> HRESULT { ((*(*This).lpVtbl).Read.unwrap_unchecked())(This, pv, cb, pcbRead) } // widl C wrapper
#[inline] // gen:41d6f1edc6ec
pub unsafe fn IStream_Release(This: *mut IStream) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:74bd0263bdaf
pub unsafe fn IStream_Seek(This: *mut IStream, dlibMove: LARGE_INTEGER, dwOrigin: DWORD, plibNewPosition: *mut ULARGE_INTEGER) -> HRESULT { ((*(*This).lpVtbl).Seek.unwrap_unchecked())(This, dlibMove, dwOrigin, plibNewPosition) } // widl C wrapper
#[inline] // gen:3226c366765c
pub unsafe fn IStream_Stat(This: *mut IStream, pstatstg: *mut STATSTG, grfStatFlag: DWORD) -> HRESULT { ((*(*This).lpVtbl).Stat.unwrap_unchecked())(This, pstatstg, grfStatFlag) } // widl C wrapper
#[inline] // gen:79f3871c5a05
pub unsafe fn IStream_Write(This: *mut IStream, pv: *const ::core::ffi::c_void, cb: ULONG, pcbWritten: *mut ULONG) -> HRESULT { ((*(*This).lpVtbl).Write.unwrap_unchecked())(This, pv, cb, pcbWritten) } // widl C wrapper
#[inline] // gen:0e213c41f253
pub unsafe fn IWICBitmapDecoder_AddRef(This: *mut IWICBitmapDecoder) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:f60e913b0cc0
pub unsafe fn IWICBitmapDecoder_CopyPalette(This: *mut IWICBitmapDecoder, pIPalette: *mut IWICPalette) -> HRESULT { ((*(*This).lpVtbl).CopyPalette.unwrap_unchecked())(This, pIPalette) } // widl C wrapper
#[inline] // gen:dd4a74bf8418
pub unsafe fn IWICBitmapDecoder_GetFrame(This: *mut IWICBitmapDecoder, index: UINT, ppIBitmapFrame: *mut *mut IWICBitmapFrameDecode) -> HRESULT { ((*(*This).lpVtbl).GetFrame.unwrap_unchecked())(This, index, ppIBitmapFrame) } // widl C wrapper
#[inline] // gen:9cf2a78ab8de
pub unsafe fn IWICBitmapDecoder_GetFrameCount(This: *mut IWICBitmapDecoder, pCount: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).GetFrameCount.unwrap_unchecked())(This, pCount) } // widl C wrapper
#[inline] // gen:d00de298f88d
pub unsafe fn IWICBitmapDecoder_Initialize(This: *mut IWICBitmapDecoder, pIStream: *mut IStream, cacheOptions: WICDecodeOptions) -> HRESULT { ((*(*This).lpVtbl).Initialize.unwrap_unchecked())(This, pIStream, cacheOptions) } // widl C wrapper
#[inline] // gen:f8944cba27e8
pub unsafe fn IWICBitmapDecoder_QueryInterface(This: *mut IWICBitmapDecoder, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:cda13a53e851
pub unsafe fn IWICBitmapDecoder_Release(This: *mut IWICBitmapDecoder) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:d75092889d20
pub unsafe fn IWICBitmapEncoder_Commit(This: *mut IWICBitmapEncoder) -> HRESULT { ((*(*This).lpVtbl).Commit.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:b5802631b8ba
pub unsafe fn IWICBitmapEncoder_CreateNewFrame(This: *mut IWICBitmapEncoder, ppIFrameEncode: *mut *mut IWICBitmapFrameEncode, ppIEncoderOptions: *mut *mut IPropertyBag2) -> HRESULT { ((*(*This).lpVtbl).CreateNewFrame.unwrap_unchecked())(This, ppIFrameEncode, ppIEncoderOptions) } // widl C wrapper
#[inline] // gen:b1d7550d2278
pub unsafe fn IWICBitmapEncoder_GetContainerFormat(This: *mut IWICBitmapEncoder, pguidContainerFormat: *mut GUID) -> HRESULT { ((*(*This).lpVtbl).GetContainerFormat.unwrap_unchecked())(This, pguidContainerFormat) } // widl C wrapper
#[inline] // gen:83c79e2daadf
pub unsafe fn IWICBitmapEncoder_Initialize(This: *mut IWICBitmapEncoder, pIStream: *mut IStream, cacheOption: WICBitmapEncoderCacheOption) -> HRESULT { ((*(*This).lpVtbl).Initialize.unwrap_unchecked())(This, pIStream, cacheOption) } // widl C wrapper
#[inline] // gen:bb382b036ab1
pub unsafe fn IWICBitmapEncoder_Release(This: *mut IWICBitmapEncoder) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:db7404c61ea9
pub unsafe fn IWICBitmapFrameDecode_CopyPalette(This: *mut IWICBitmapFrameDecode, pIPalette: *mut IWICPalette) -> HRESULT { ((*(*This).lpVtbl).CopyPalette.unwrap_unchecked())(This, pIPalette) } // widl C wrapper
#[inline] // gen:1ac135bc99fc
pub unsafe fn IWICBitmapFrameDecode_GetPixelFormat(This: *mut IWICBitmapFrameDecode, pPixelFormat: *mut WICPixelFormatGUID) -> HRESULT { ((*(*This).lpVtbl).GetPixelFormat.unwrap_unchecked())(This, pPixelFormat) } // widl C wrapper
#[inline] // gen:72bb0644ac8e
pub unsafe fn IWICBitmapFrameDecode_GetResolution(This: *mut IWICBitmapFrameDecode, pDpiX: *mut f64, pDpiY: *mut f64) -> HRESULT { ((*(*This).lpVtbl).GetResolution.unwrap_unchecked())(This, pDpiX, pDpiY) } // widl C wrapper
#[inline] // gen:bd6f2d026dc7
pub unsafe fn IWICBitmapFrameDecode_GetSize(This: *mut IWICBitmapFrameDecode, puiWidth: *mut UINT, puiHeight: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).GetSize.unwrap_unchecked())(This, puiWidth, puiHeight) } // widl C wrapper
#[inline] // gen:e774d4885cf7
pub unsafe fn IWICBitmapFrameDecode_QueryInterface(This: *mut IWICBitmapFrameDecode, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:b98e508f5830
pub unsafe fn IWICBitmapFrameDecode_Release(This: *mut IWICBitmapFrameDecode) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:9047fc567d99
pub unsafe fn IWICBitmapFrameEncode_Commit(This: *mut IWICBitmapFrameEncode) -> HRESULT { ((*(*This).lpVtbl).Commit.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:3e2a74049197
pub unsafe fn IWICBitmapFrameEncode_Initialize(This: *mut IWICBitmapFrameEncode, pIEncoderOptions: *mut IPropertyBag2) -> HRESULT { ((*(*This).lpVtbl).Initialize.unwrap_unchecked())(This, pIEncoderOptions) } // widl C wrapper
#[inline] // gen:c04f19040a06
pub unsafe fn IWICBitmapFrameEncode_Release(This: *mut IWICBitmapFrameEncode) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:cd18b9883b0b
pub unsafe fn IWICBitmapFrameEncode_SetPalette(This: *mut IWICBitmapFrameEncode, pIPalette: *mut IWICPalette) -> HRESULT { ((*(*This).lpVtbl).SetPalette.unwrap_unchecked())(This, pIPalette) } // widl C wrapper
#[inline] // gen:2201327824a3
pub unsafe fn IWICBitmapFrameEncode_SetPixelFormat(This: *mut IWICBitmapFrameEncode, pPixelFormat: *mut WICPixelFormatGUID) -> HRESULT { ((*(*This).lpVtbl).SetPixelFormat.unwrap_unchecked())(This, pPixelFormat) } // widl C wrapper
#[inline] // gen:7925505f85e0
pub unsafe fn IWICBitmapFrameEncode_SetResolution(This: *mut IWICBitmapFrameEncode, dpiX: f64, dpiY: f64) -> HRESULT { ((*(*This).lpVtbl).SetResolution.unwrap_unchecked())(This, dpiX, dpiY) } // widl C wrapper
#[inline] // gen:bc4c8043877f
pub unsafe fn IWICBitmapFrameEncode_SetSize(This: *mut IWICBitmapFrameEncode, uiWidth: UINT, uiHeight: UINT) -> HRESULT { ((*(*This).lpVtbl).SetSize.unwrap_unchecked())(This, uiWidth, uiHeight) } // widl C wrapper
#[inline] // gen:f6877d5e7742
pub unsafe fn IWICBitmapFrameEncode_WritePixels(This: *mut IWICBitmapFrameEncode, lineCount: UINT, cbStride: UINT, cbBufferSize: UINT, pbPixels: *mut BYTE) -> HRESULT { ((*(*This).lpVtbl).WritePixels.unwrap_unchecked())(This, lineCount, cbStride, cbBufferSize, pbPixels) } // widl C wrapper
#[inline] // gen:8bd302e49c50
pub unsafe fn IWICBitmapSource_AddRef(This: *mut IWICBitmapSource) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:890a5ee36edd
pub unsafe fn IWICBitmapSource_CopyPixels(This: *mut IWICBitmapSource, prc: *const WICRect, cbStride: UINT, cbBufferSize: UINT, pbBuffer: *mut BYTE) -> HRESULT { ((*(*This).lpVtbl).CopyPixels.unwrap_unchecked())(This, prc, cbStride, cbBufferSize, pbBuffer) } // widl C wrapper
#[inline] // gen:59d29b30a60b
pub unsafe fn IWICBitmapSource_GetResolution(This: *mut IWICBitmapSource, pDpiX: *mut f64, pDpiY: *mut f64) -> HRESULT { ((*(*This).lpVtbl).GetResolution.unwrap_unchecked())(This, pDpiX, pDpiY) } // widl C wrapper
#[inline] // gen:6b25df5784c8
pub unsafe fn IWICBitmapSource_GetSize(This: *mut IWICBitmapSource, puiWidth: *mut UINT, puiHeight: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).GetSize.unwrap_unchecked())(This, puiWidth, puiHeight) } // widl C wrapper
#[inline] // gen:17d66ea27e3b
pub unsafe fn IWICBitmapSource_Release(This: *mut IWICBitmapSource) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:a217444dca88
pub unsafe fn IWICBitmap_Release(This: *mut IWICBitmap) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:36dac3629e59
pub unsafe fn IWICEnumMetadataItem_Next(This: *mut IWICEnumMetadataItem, celt: ULONG, rgeltSchema: *mut PROPVARIANT, rgeltId: *mut PROPVARIANT, rgeltValue: *mut PROPVARIANT, pceltFetched: *mut ULONG) -> HRESULT { ((*(*This).lpVtbl).Next.unwrap_unchecked())(This, celt, rgeltSchema, rgeltId, rgeltValue, pceltFetched) } // widl C wrapper
#[inline] // gen:47826d442304
pub unsafe fn IWICEnumMetadataItem_Release(This: *mut IWICEnumMetadataItem) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:86eb935e1e84
pub unsafe fn IWICEnumMetadataItem_Reset(This: *mut IWICEnumMetadataItem) -> HRESULT { ((*(*This).lpVtbl).Reset.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:7ae924c35aba
pub unsafe fn IWICImagingFactory_CreateBitmapFromMemory(This: *mut IWICImagingFactory, uiWidth: UINT, uiHeight: UINT, pixelFormat: REFWICPixelFormatGUID, cbStride: UINT, cbBufferSize: UINT, pbBuffer: *mut BYTE, ppIBitmap: *mut *mut IWICBitmap) -> HRESULT { ((*(*This).lpVtbl).CreateBitmapFromMemory.unwrap_unchecked())(This, uiWidth, uiHeight, pixelFormat, cbStride, cbBufferSize, pbBuffer, ppIBitmap) } // widl C wrapper
#[inline] // gen:296cf5cc48ab
pub unsafe fn IWICImagingFactory_CreateDecoder(This: *mut IWICImagingFactory, guidContainerFormat: *const GUID, pguidVendor: *const GUID, ppIDecoder: *mut *mut IWICBitmapDecoder) -> HRESULT { ((*(*This).lpVtbl).CreateDecoder.unwrap_unchecked())(This, guidContainerFormat, pguidVendor, ppIDecoder) } // widl C wrapper
#[inline] // gen:45df21c848b9
pub unsafe fn IWICImagingFactory_CreateEncoder(This: *mut IWICImagingFactory, guidContainerFormat: *const GUID, pguidVendor: *const GUID, ppIEncoder: *mut *mut IWICBitmapEncoder) -> HRESULT { ((*(*This).lpVtbl).CreateEncoder.unwrap_unchecked())(This, guidContainerFormat, pguidVendor, ppIEncoder) } // widl C wrapper
#[inline] // gen:27bb13acf9cf
pub unsafe fn IWICImagingFactory_CreatePalette(This: *mut IWICImagingFactory, ppIPalette: *mut *mut IWICPalette) -> HRESULT { ((*(*This).lpVtbl).CreatePalette.unwrap_unchecked())(This, ppIPalette) } // widl C wrapper
#[inline] // gen:6827ba4de54b
pub unsafe fn IWICImagingFactory_CreateStream(This: *mut IWICImagingFactory, ppIWICStream: *mut *mut IWICStream) -> HRESULT { ((*(*This).lpVtbl).CreateStream.unwrap_unchecked())(This, ppIWICStream) } // widl C wrapper
#[inline] // gen:614c46b7ebe1
pub unsafe fn IWICImagingFactory_Release(This: *mut IWICImagingFactory) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:ff53d8dd4ea8
pub unsafe fn IWICMetadataBlockReader_GetCount(This: *mut IWICMetadataBlockReader, pcCount: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).GetCount.unwrap_unchecked())(This, pcCount) } // widl C wrapper
#[inline] // gen:f0af0f0670db
pub unsafe fn IWICMetadataBlockReader_GetReaderByIndex(This: *mut IWICMetadataBlockReader, nIndex: UINT, ppIMetadataReader: *mut *mut IWICMetadataReader) -> HRESULT { ((*(*This).lpVtbl).GetReaderByIndex.unwrap_unchecked())(This, nIndex, ppIMetadataReader) } // widl C wrapper
#[inline] // gen:16e2795ec5f0
pub unsafe fn IWICMetadataBlockReader_Release(This: *mut IWICMetadataBlockReader) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:78877dad79bf
pub unsafe fn IWICMetadataReader_GetCount(This: *mut IWICMetadataReader, pcCount: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).GetCount.unwrap_unchecked())(This, pcCount) } // widl C wrapper
#[inline] // gen:34a17bda75ce
pub unsafe fn IWICMetadataReader_GetEnumerator(This: *mut IWICMetadataReader, ppIEnumMetadata: *mut *mut IWICEnumMetadataItem) -> HRESULT { ((*(*This).lpVtbl).GetEnumerator.unwrap_unchecked())(This, ppIEnumMetadata) } // widl C wrapper
#[inline] // gen:3dbc9534bb13
pub unsafe fn IWICMetadataReader_GetMetadataFormat(This: *mut IWICMetadataReader, pguidMetadataFormat: *mut GUID) -> HRESULT { ((*(*This).lpVtbl).GetMetadataFormat.unwrap_unchecked())(This, pguidMetadataFormat) } // widl C wrapper
#[inline] // gen:44859858a7ae
pub unsafe fn IWICMetadataReader_GetValue(This: *mut IWICMetadataReader, pvarSchema: *const PROPVARIANT, pvarId: *const PROPVARIANT, pvarValue: *mut PROPVARIANT) -> HRESULT { ((*(*This).lpVtbl).GetValue.unwrap_unchecked())(This, pvarSchema, pvarId, pvarValue) } // widl C wrapper
#[inline] // gen:d48ace00eec0
pub unsafe fn IWICMetadataReader_GetValueByIndex(This: *mut IWICMetadataReader, nIndex: UINT, pvarSchema: *mut PROPVARIANT, pvarId: *mut PROPVARIANT, pvarValue: *mut PROPVARIANT) -> HRESULT { ((*(*This).lpVtbl).GetValueByIndex.unwrap_unchecked())(This, nIndex, pvarSchema, pvarId, pvarValue) } // widl C wrapper
#[inline] // gen:4246aae521b9
pub unsafe fn IWICMetadataReader_Release(This: *mut IWICMetadataReader) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:da7957344660
pub unsafe fn IWICPalette_GetColorCount(This: *mut IWICPalette, pcCount: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).GetColorCount.unwrap_unchecked())(This, pcCount) } // widl C wrapper
#[inline] // gen:4cde9db65da4
pub unsafe fn IWICPalette_GetColors(This: *mut IWICPalette, colorCount: UINT, pColors: *mut WICColor, pcActualColors: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).GetColors.unwrap_unchecked())(This, colorCount, pColors, pcActualColors) } // widl C wrapper
#[inline] // gen:2e887e17a48c
pub unsafe fn IWICPalette_GetType(This: *mut IWICPalette, pePaletteType: *mut WICBitmapPaletteType) -> HRESULT { ((*(*This).lpVtbl).GetType.unwrap_unchecked())(This, pePaletteType) } // widl C wrapper
#[inline] // gen:3a2c2d259326
pub unsafe fn IWICPalette_HasAlpha(This: *mut IWICPalette, pfHasAlpha: *mut BOOL) -> HRESULT { ((*(*This).lpVtbl).HasAlpha.unwrap_unchecked())(This, pfHasAlpha) } // widl C wrapper
#[inline] // gen:97c6bb57ca1f
pub unsafe fn IWICPalette_InitializeCustom(This: *mut IWICPalette, pColors: *mut WICColor, colorCount: UINT) -> HRESULT { ((*(*This).lpVtbl).InitializeCustom.unwrap_unchecked())(This, pColors, colorCount) } // widl C wrapper
#[inline] // gen:1e5f1d7dc805
pub unsafe fn IWICPalette_InitializeFromBitmap(This: *mut IWICPalette, pISurface: *mut IWICBitmapSource, colorCount: UINT, fAddTransparentColor: BOOL) -> HRESULT { ((*(*This).lpVtbl).InitializeFromBitmap.unwrap_unchecked())(This, pISurface, colorCount, fAddTransparentColor) } // widl C wrapper
#[inline] // gen:201831f61348
pub unsafe fn IWICPalette_InitializePredefined(This: *mut IWICPalette, ePaletteType: WICBitmapPaletteType, fAddTransparentColor: BOOL) -> HRESULT { ((*(*This).lpVtbl).InitializePredefined.unwrap_unchecked())(This, ePaletteType, fAddTransparentColor) } // widl C wrapper
#[inline] // gen:d24b7a256470
pub unsafe fn IWICPalette_Release(This: *mut IWICPalette) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:144565a16a42
pub unsafe fn IWICStream_InitializeFromMemory(This: *mut IWICStream, pbBuffer: *mut BYTE, cbBufferSize: DWORD) -> HRESULT { ((*(*This).lpVtbl).InitializeFromMemory.unwrap_unchecked())(This, pbBuffer, cbBufferSize) } // widl C wrapper
#[inline] // gen:c66ad82984e1
pub unsafe fn IWICStream_Release(This: *mut IWICStream) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
pub type REFGUID = *const GUID; // gen:4c78e76f64d6
pub const S_FALSE: HRESULT = ((1) as HRESULT); // gen:b1b8213e7dac
pub const WINCODEC_ERR_PALETTEUNAVAILABLE: HRESULT = ((0x88982F45u32) as HRESULT); // gen:4157124da758
pub use crate::{GET_BE_DWORD, GET_BE_WORD, IsEqualCLSID, IsEqualIID, PropVariantInit, isnan, max, min};
// ==== end SDK header macros ====

// hand-edited, so kept out of the generated block below (generated_items.py); delete to regenerate
// dll/win32/gdiplus/gdiplus_private.h:164: header-inline `deg2rad`
#[allow(dead_code)]
#[inline]
// extern "C": i686 builds without SSE, and rustc refuses an f32 through the Rust ABI there.
pub unsafe extern "C" fn deg2rad(degrees: REAL) -> REAL {
    // C: `M_PI * degrees / 180.0` is evaluated in double (M_PI is a double) and converted to REAL on return.
    ((M_PI * (degrees as f64)) / 180.0) as REAL
}

// ==== port macros: the module's own C macros (generated -- `rustconv port macros`) ====
// dll/win32/gdiplus/gdiplus_private.h:52: #define PIXELFORMATBPP(x) ((x) ? ((x) >> 8) & 255 : 24) // gen:3d44cb5ba2d2
#[allow(unused_macros)]
macro_rules! PIXELFORMATBPP {
    ($x:expr $(,)?) => {
        (if ($x) != 0 { ::win32macros_rust::c_arith::c_and((::win32macros_rust::c_arith::c_shr(($x), 8i32)), 255i32) } else { 24i32 })
    };
}
#[allow(unused_imports)]
pub(crate) use PIXELFORMATBPP;
// dll/win32/gdiplus/gdiplus_private.h:44: #define VALID_MAGIC(x) (((x) & 0xfffff000) == 0xdbc01000) // gen:36acad2a9c0e
#[allow(unused_macros)]
macro_rules! VALID_MAGIC {
    ($x:expr $(,)?) => {
        (::win32macros_rust::c_arith::c_eq((::win32macros_rust::c_arith::c_and(($x), 0xfffff000u32)), 0xdbc01000u32))
    };
}
#[allow(unused_imports)]
pub(crate) use VALID_MAGIC;
// dll/win32/gdiplus/gdiplus_private.h:626: header-inline `buffer_read` // gen:cb6970d60e0e
#[allow(dead_code)]
#[inline]
pub unsafe fn buffer_read(mbuf: *mut memory_buffer, size: INT) -> *const core::ffi::c_void {
    if (*mbuf).size - (*mbuf).pos >= size {
        let data = (*mbuf).buffer.add((*mbuf).pos as usize);
        (*mbuf).pos += size;
        return data.cast();
    }
    core::ptr::null()
}
// dll/win32/gdiplus/gdiplus_private.h:159: header-inline `ceilr` // gen:777f33755ae9
#[allow(dead_code)]
#[inline]
pub unsafe fn ceilr(x: REAL) -> INT {
    ceilf(x) as INT
}
// dll/win32/gdiplus/gdiplus_private.h:169: header-inline `color_over` // gen:fcea90981fb2
#[allow(dead_code)]
#[inline]
pub unsafe fn color_over(bg: ARGB, fg: ARGB) -> ARGB {
    let fg_alpha: BYTE = ((fg >> 24) & 0xff) as BYTE;

    if fg_alpha == 0xff {
        return fg;
    }

    if fg_alpha == 0 {
        return bg;
    }

    let bg_alpha: BYTE = ((((bg >> 24) & 0xff) * (0xff - fg_alpha as u32)) / 0xff) as BYTE;

    if bg_alpha == 0 {
        return fg;
    }

    let a: BYTE = (bg_alpha as u32 + fg_alpha as u32) as BYTE;
    let b: BYTE = (((bg & 0xff) * bg_alpha as u32 + (fg & 0xff) * fg_alpha as u32) / a as u32) as BYTE;
    let g: BYTE = ((((bg >> 8) & 0xff) * bg_alpha as u32 + ((fg >> 8) & 0xff) * fg_alpha as u32) / a as u32) as BYTE;
    let r: BYTE = ((((bg >> 16) & 0xff) * bg_alpha as u32 + ((fg >> 16) & 0xff) * fg_alpha as u32) / a as u32) as BYTE;

    ((a as ARGB) << 24) | ((r as ARGB) << 16) | ((g as ARGB) << 8) | (b as ARGB)
}
// dll/win32/gdiplus/gdiplus_private.h:193: header-inline `color_over_fgpremult` // gen:6b2a20b6e57a
#[allow(dead_code)]
#[inline]
pub unsafe fn color_over_fgpremult(bg: ARGB, fg: ARGB) -> ARGB {
    let fg_alpha: BYTE = ((fg >> 24) & 0xff) as BYTE;

    if fg_alpha == 0 {
        return bg;
    }

    let bg_alpha: BYTE = ((((bg >> 24) & 0xff) * (0xff - fg_alpha as u32)) / 0xff) as BYTE;

    let a: BYTE = (bg_alpha as u32 + fg_alpha as u32) as BYTE;
    let b: BYTE = (((bg & 0xff) * bg_alpha as u32 + (fg & 0xff) * 0xff) / a as u32) as BYTE;
    let g: BYTE = ((((bg >> 8) & 0xff) * bg_alpha as u32 + ((fg >> 8) & 0xff) * 0xff) / a as u32) as BYTE;
    let r: BYTE = ((((bg >> 16) & 0xff) * bg_alpha as u32 + ((fg >> 16) & 0xff) * 0xff) / a as u32) as BYTE;

    ((a as ARGB) << 24) | ((r as ARGB) << 16) | ((g as ARGB) << 8) | (b as ARGB)
}
// dll/win32/gdiplus/gdiplus_private.h:154: header-inline `gdip_round` // gen:0627cee7ad9e
#[allow(dead_code)]
#[inline]
pub unsafe fn gdip_round(x: REAL) -> INT {
    floorf(x + 0.5) as INT
}
// dll/win32/gdiplus/gdiplus_private.h:685: header-inline `has_gdi_dc` // gen:26488ab670ff
#[allow(dead_code)]
#[inline]
pub unsafe fn has_gdi_dc(graphics: *mut GpGraphics) -> BOOL {
    (((*graphics).hdc != core::ptr::null_mut()) || ((*graphics).owndc != 0)) as BOOL
}
// dll/win32/gdiplus/gdiplus_private.h:675: header-inline `image_lock` // gen:5a39e39a97e7
#[allow(dead_code)]
#[inline]
pub unsafe fn image_lock(image: *mut GpImage) -> BOOL {
    TryAcquireSRWLockExclusive(&mut (*image).lock) as BOOL
}
// dll/win32/gdiplus/gdiplus_private.h:680: header-inline `image_unlock` // gen:94f0ed91f0e8
#[allow(dead_code)]
#[inline]
pub unsafe fn image_unlock(image: *mut GpImage) {
    ReleaseSRWLockExclusive(&mut (*image).lock);
}
// dll/win32/gdiplus/gdiplus_private.h:619: header-inline `init_memory_buffer` // gen:60503ec17b89
#[allow(dead_code)]
#[inline]
pub unsafe fn init_memory_buffer(mbuf: *mut memory_buffer, buffer: *const BYTE, size: INT) {
    (*mbuf).buffer = buffer;
    (*mbuf).size = size;
    (*mbuf).pos = 0;
}
// dll/win32/gdiplus/gdiplus_private.h:690: header-inline `set_rect` // gen:ff516b76a883
#[allow(dead_code)]
#[inline]
pub unsafe fn set_rect(rect: *mut GpRectF, x: REAL, y: REAL, width: REAL, height: REAL) {
    (*rect).X = x;
    (*rect).Y = y;
    (*rect).Width = width;
    (*rect).Height = height;
}
// ==== end port macros ====

// winbase.h:1269 `BOOLEAN WINAPI TryAcquireSRWLockExclusive(PSRWLOCK);` and winbase.h:2760
// `VOID WINAPI ReleaseSRWLockExclusive(PSRWLOCK);` -- the GDI+ image lock helpers below call them.
extern "system" {
    pub fn TryAcquireSRWLockExclusive(lock: *mut SRWLOCK) -> BOOLEAN;
    pub fn ReleaseSRWLockExclusive(lock: *mut SRWLOCK);
}

// ==== port resolve: INITGUID storage (generated) ====
#[no_mangle]
pub static ImageFormatEMF: GUID = GUID { Data1: 0xb96b3cac, Data2: 0x728, Data3: 0x11d3, Data4: [0x9d, 0x7b, 0, 0, 0xf8, 0x1e, 0xf3, 0x2e] };
#[no_mangle]
pub static ImageFormatWMF: GUID = GUID { Data1: 0xb96b3cad, Data2: 0x728, Data3: 0x11d3, Data4: [0x9d, 0x7b, 0, 0, 0xf8, 0x1e, 0xf3, 0x2e] };
// ==== end INITGUID storage ====
