//! d3dx9_36-rust prelude — the single import surface the translated modules use.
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
#[macro_export] macro_rules! UNIMPLEMENTED { ($($arg:tt)*) => {{}}; }
#[macro_export] macro_rules! UNIMPLEMENTED_ONCE { ($($arg:tt)*) => {{}}; }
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
pub use win32macros_rust::{ALIGN_UP, ARRAYSIZE, ARRAY_SIZE, ASSERT, C_ASSERT, CopyMemory, DBG_TYPECHECK, DBG_UNREFERENCED_LOCAL_VARIABLE, DECLARE_CONST_UNICODE_STRING, DPRINT1, DWLP_DLGPROC, DWLP_MSGRESULT, DWLP_USER, ERR_ON, FAILED_UNEXPECTEDLY, FD_SET, FD_ZERO, FIELD_OFFSET, FIXME_ON, GET_WHEEL_DELTA_WPARAM, GET_X_LPARAM, GET_Y_LPARAM, GetAValue, GetBValue, GetGValue, GetRValue, HIBYTE, HIWORD, HRESULT_FROM_WIN32, HandleToUlong, IDE_SET_ADVANCE_PIO_MODE, IDE_SET_DEFAULT_PIO_MODE, IDE_SET_MWDMA_MODE, IDE_SET_SWDMA_MODE, IDE_SET_UDMA_MODE, INVALID_HANDLE_VALUE, IS_INTRESOURCE, InitializeObjectAttributes, IntToPtr, InterlockedCompareExchange, InterlockedCompareExchangePointer, InterlockedDecrement, InterlockedDecrement64, InterlockedExchange, InterlockedExchangePointer, InterlockedIncrement, InterlockedIncrement64, IsContainerPartition, IsEqualGUID, IsFTPartition, IsRecognizedPartition, LANGIDFROMLCID, LOBYTE, LOWORD, LongToHandle, LongToPtr, MAKEINTATOM, MAKEINTRESOURCEA, MAKEINTRESOURCEW, MAKELANGID, MAKELCID, MAKELONG, MAKEWORD, MoveMemory, PAGE_ROUND_UP, PRIMARYLANGID, PtrToInt, PtrToLong, PtrToUint, PtrToUlong, RGB, RGBA, RTL_CONSTANT_STRING, RTL_CONTAINS_FIELD, RTL_FIELD_SIZE, RTL_NUMBER_OF, RTL_NUMBER_OF_FIELD, RTL_SIZEOF_THROUGH_FIELD, RtlCopyMemory, RtlFillMemory, RtlGetProcessHeap, RtlMoveMemory, RtlSecureZeroMemory, RtlZeroMemory, SORTIDFROMLCID, SRB_STATUS, SUBLANGID, SecureZeroMemory, TRACE_ON, UIntToPtr, ULongToHandle, ULongToPtr, UNICODE_NULL, UNIMPLEMENTED_DBGBREAK, UNREACHABLE, UNREFERENCED_PARAMETER, UintToPtr, UlongToHandle, UlongToPtr, WARN_ON, WINE_ERR, WINE_ERR_, WINE_FIXME, WINE_FIXME_, WINE_TRACE, WINE_TRACE_, WINE_WARN, WINE_WARN_, ZeroMemory, __HRESULT_FROM_WIN32, __debugbreak, __p___argc, __p___argv, __p___wargv, __p__environ, __p__pgmptr, __p__wenviron, __p__wpgmptr, __wine_dprintf, __wine_is_debug_on, _byteswap_uint64, _byteswap_ulong, _byteswap_ushort, _copysignf, _countof, acosf, asinf, atan2f, atanf, ceilf, copysignf, cosf, coshf, debugstr_a, debugstr_an, debugstr_fourcc, debugstr_guid, debugstr_time, debugstr_variant, debugstr_vt, debugstr_w, debugstr_wn, expf, fabsf, floorf, fmax, fmaxf, fmin, fminf, fmodf, heap_alloc, heap_alloc_zero, heap_calloc, heap_free, heap_realloc, iswalnum, iswalpha, iswcntrl, iswdigit, iswgraph, iswlower, iswprint, iswpunct, iswspace, iswupper, iswxdigit, log10f, log2, log2f, logf, lrint, lrintf, powf, rint, rintf, round, roundf, sinf, sinhf, sqrtf, strlenW, tanf, tanhf, tolowerW, wide_bytes, wine_dbgstr_a, wine_dbgstr_fourcc, wine_dbgstr_guid, wine_dbgstr_longlong, wine_dbgstr_point, wine_dbgstr_rect, wine_dbgstr_variant, wine_dbgstr_vt, wine_dbgstr_w, wmemchr};
// <assert.h>-style `assert!`: win32macros_rust's, forwarded so it beats core's prelude `assert!`.
macro_rules! assert {
    ($($t:tt)*) => { ::win32macros_rust::assert!($($t)*) };
}

// The island re-exports the base NT identity: pub use ntdll_sys::nt::*;

// ================= hand-ported (resolve/macros: "hand-port it") ===============================
// wine/rbtree.h (sdk/lib/rust/winerbtree-rust): every function is `static inline`, so it is a
// macro expanded HERE, against this island's own rb_entry/rb_tree/rb_compare_func_t. The
// header's `#define wine_rb_get rb_get` renames are `port resolve`'s (SDK aliases block).
winerbtree_rust::wine_rb_inlines!();
pub use winerbtree_rust::{RB_ENTRY_VALUE, WINE_RB_ENTRY_VALUE};
// math.h: `#define INFINITY ((float)(1e+300 * 1e+300))`, `#define NAN (__builtin_nanf(""))` --
// the quiet NaN 0x7fc00000, which is f32::NAN's bit pattern.
pub const INFINITY: f32 = f32::INFINITY;
pub const NAN: f32 = f32::NAN;
// winbase.h: `#define INIT_ONCE_STATIC_INIT RTL_RUN_ONCE_INIT`, which is `{0}`.
pub const INIT_ONCE_STATIC_INIT: INIT_ONCE = unsafe { core::mem::zeroed() };
// winnt.h: `#define BitScanReverse _BitScanReverse` -- the index of the highest set bit; returns
// 0 and leaves *Index unwritten when Mask is 0.
#[inline(always)]
pub unsafe fn BitScanReverse(index: *mut DWORD, mask: DWORD) -> BOOLEAN {
    if mask == 0 {
        return 0;
    }
    *index = 31 - mask.leading_zeros();
    1
}
// d3d9types.h: `#define D3DDECL_END() {0xFF,0,D3DDECLTYPE_UNUSED,0,0,0}`.
#[inline(always)]
pub const fn D3DDECL_END() -> D3DVERTEXELEMENT9 {
    D3DVERTEXELEMENT9 { Stream: 0xFF, Offset: 0, Type: D3DDECLTYPE_UNUSED as BYTE, Method: 0, Usage: 0, UsageIndex: 0 }
}
// d3dx9math.h: `#define D3DXToRadian(degree) ((degree) * (D3DX_PI / 180.0f))`, with
// `D3DX_PI ((FLOAT)3.141592654)`: a float expression.
#[inline(always)]
pub fn D3DXToRadian(degree: f32) -> f32 {
    degree * (3.141592654f64 as f32 / 180.0f32)
}
// d3dx9math.inl: the `static inline` vector helpers this module calls, transcribed. Each keeps
// the header's NULL checks (returning NULL or 0.0f).
#[inline]
pub unsafe fn D3DXMatrixIdentity(pout: *mut D3DXMATRIX) -> *mut D3DXMATRIX {
    if pout.is_null() {
        return core::ptr::null_mut();
    }
    let m = &mut (*pout).__bindgen_anon_1.m;
    for (i, row) in m.iter_mut().enumerate() {
        for (j, v) in row.iter_mut().enumerate() {
            *v = if i == j { 1.0 } else { 0.0 };
        }
    }
    pout
}
#[inline]
pub unsafe fn D3DXVec2Add(pout: *mut D3DXVECTOR2, pv1: *const D3DXVECTOR2, pv2: *const D3DXVECTOR2) -> *mut D3DXVECTOR2 {
    if pout.is_null() || pv1.is_null() || pv2.is_null() {
        return core::ptr::null_mut();
    }
    (*pout).x = (*pv1).x + (*pv2).x;
    (*pout).y = (*pv1).y + (*pv2).y;
    pout
}
#[inline]
pub unsafe fn D3DXVec2CCW(pv1: *const D3DXVECTOR2, pv2: *const D3DXVECTOR2) -> FLOAT {
    if pv1.is_null() || pv2.is_null() {
        return 0.0;
    }
    (*pv1).x * (*pv2).y - (*pv1).y * (*pv2).x
}
#[inline]
pub unsafe fn D3DXVec2Dot(pv1: *const D3DXVECTOR2, pv2: *const D3DXVECTOR2) -> FLOAT {
    if pv1.is_null() || pv2.is_null() {
        return 0.0;
    }
    (*pv1).x * (*pv2).x + (*pv1).y * (*pv2).y
}
#[inline]
pub unsafe fn D3DXVec2Length(pv: *const D3DXVECTOR2) -> FLOAT {
    if pv.is_null() {
        return 0.0;
    }
    sqrtf((*pv).x * (*pv).x + (*pv).y * (*pv).y)
}
#[inline]
pub unsafe fn D3DXVec2LengthSq(pv: *const D3DXVECTOR2) -> FLOAT {
    if pv.is_null() {
        return 0.0;
    }
    (*pv).x * (*pv).x + (*pv).y * (*pv).y
}
#[inline]
pub unsafe fn D3DXVec2Scale(pout: *mut D3DXVECTOR2, pv: *const D3DXVECTOR2, s: FLOAT) -> *mut D3DXVECTOR2 {
    if pout.is_null() || pv.is_null() {
        return core::ptr::null_mut();
    }
    (*pout).x = s * (*pv).x;
    (*pout).y = s * (*pv).y;
    pout
}
#[inline]
pub unsafe fn D3DXVec2Subtract(pout: *mut D3DXVECTOR2, pv1: *const D3DXVECTOR2, pv2: *const D3DXVECTOR2) -> *mut D3DXVECTOR2 {
    if pout.is_null() || pv1.is_null() || pv2.is_null() {
        return core::ptr::null_mut();
    }
    (*pout).x = (*pv1).x - (*pv2).x;
    (*pout).y = (*pv1).y - (*pv2).y;
    pout
}
#[inline]
pub unsafe fn D3DXVec3Add(pout: *mut D3DXVECTOR3, pv1: *const D3DXVECTOR3, pv2: *const D3DXVECTOR3) -> *mut D3DXVECTOR3 {
    if pout.is_null() || pv1.is_null() || pv2.is_null() {
        return core::ptr::null_mut();
    }
    (*pout).x = (*pv1).x + (*pv2).x;
    (*pout).y = (*pv1).y + (*pv2).y;
    (*pout).z = (*pv1).z + (*pv2).z;
    pout
}
#[inline]
pub unsafe fn D3DXVec3Cross(pout: *mut D3DXVECTOR3, pv1: *const D3DXVECTOR3, pv2: *const D3DXVECTOR3) -> *mut D3DXVECTOR3 {
    if pout.is_null() || pv1.is_null() || pv2.is_null() {
        return core::ptr::null_mut();
    }
    // Through a temporary, as the header does: pout may alias pv1 or pv2.
    let x = (*pv1).y * (*pv2).z - (*pv1).z * (*pv2).y;
    let y = (*pv1).z * (*pv2).x - (*pv1).x * (*pv2).z;
    let z = (*pv1).x * (*pv2).y - (*pv1).y * (*pv2).x;
    (*pout).x = x;
    (*pout).y = y;
    (*pout).z = z;
    pout
}
#[inline]
pub unsafe fn D3DXVec3Dot(pv1: *const D3DXVECTOR3, pv2: *const D3DXVECTOR3) -> FLOAT {
    if pv1.is_null() || pv2.is_null() {
        return 0.0;
    }
    (*pv1).x * (*pv2).x + (*pv1).y * (*pv2).y + (*pv1).z * (*pv2).z
}
#[inline]
pub unsafe fn D3DXVec3Length(pv: *const D3DXVECTOR3) -> FLOAT {
    if pv.is_null() {
        return 0.0;
    }
    sqrtf((*pv).x * (*pv).x + (*pv).y * (*pv).y + (*pv).z * (*pv).z)
}
#[inline]
pub unsafe fn D3DXVec3LengthSq(pv: *const D3DXVECTOR3) -> FLOAT {
    if pv.is_null() {
        return 0.0;
    }
    (*pv).x * (*pv).x + (*pv).y * (*pv).y + (*pv).z * (*pv).z
}
#[inline]
pub unsafe fn D3DXVec3Scale(pout: *mut D3DXVECTOR3, pv: *const D3DXVECTOR3, s: FLOAT) -> *mut D3DXVECTOR3 {
    if pout.is_null() || pv.is_null() {
        return core::ptr::null_mut();
    }
    (*pout).x = s * (*pv).x;
    (*pout).y = s * (*pv).y;
    (*pout).z = s * (*pv).z;
    pout
}
#[inline]
pub unsafe fn D3DXVec3Subtract(pout: *mut D3DXVECTOR3, pv1: *const D3DXVECTOR3, pv2: *const D3DXVECTOR3) -> *mut D3DXVECTOR3 {
    if pout.is_null() || pv1.is_null() || pv2.is_null() {
        return core::ptr::null_mut();
    }
    (*pout).x = (*pv1).x - (*pv2).x;
    (*pout).y = (*pv1).y - (*pv2).y;
    (*pout).z = (*pv1).z - (*pv2).z;
    pout
}
#[inline]
pub unsafe fn D3DXVec4Length(pv: *const D3DXVECTOR4) -> FLOAT {
    if pv.is_null() {
        return 0.0;
    }
    sqrtf((*pv).x * (*pv).x + (*pv).y * (*pv).y + (*pv).z * (*pv).z + (*pv).w * (*pv).w)
}
#[inline]
pub unsafe fn D3DXQuaternionDot(pq1: *const D3DXQUATERNION, pq2: *const D3DXQUATERNION) -> FLOAT {
    if pq1.is_null() || pq2.is_null() {
        return 0.0;
    }
    (*pq1).x * (*pq2).x + (*pq1).y * (*pq2).y + (*pq1).z * (*pq2).z + (*pq1).w * (*pq2).w
}
#[inline]
pub unsafe fn D3DXQuaternionLength(pq: *const D3DXQUATERNION) -> FLOAT {
    if pq.is_null() {
        return 0.0;
    }
    sqrtf((*pq).x * (*pq).x + (*pq).y * (*pq).y + (*pq).z * (*pq).z + (*pq).w * (*pq).w)
}
#[inline]
pub unsafe fn D3DXQuaternionLengthSq(pq: *const D3DXQUATERNION) -> FLOAT {
    if pq.is_null() {
        return 0.0;
    }
    (*pq).x * (*pq).x + (*pq).y * (*pq).y + (*pq).z * (*pq).z + (*pq).w * (*pq).w
}
#[inline]
pub unsafe fn D3DXPlaneDot(pp: *const D3DXPLANE, pv: *const D3DXVECTOR4) -> FLOAT {
    if pp.is_null() || pv.is_null() {
        return 0.0;
    }
    (*pp).a * (*pv).x + (*pp).b * (*pv).y + (*pp).c * (*pv).z + (*pp).d * (*pv).w
}

// ==== port macros: SDK header macros, lowered from the preprocessor's own expansion (generated -- re-run `rustconv port macros`) ====
#[macro_export] macro_rules! D3DCOLOR_ARGB { ($p0:expr, $p1:expr, $p2:expr, $p3:expr $(,)?) => { ((((((($p0 & 0xff) << 24) | (($p1 & 0xff) << 16)) | (($p2 & 0xff) << 8)) | ($p3 & 0xff))) as D3DCOLOR) }; } // gen:f7ef217dd018
#[macro_export] macro_rules! D3DFVF_TEXCOORDSIZE1 { ($p0:expr $(,)?) => { (3 << (($p0 * 2) + 16)) }; } // gen:ce999672b588
#[macro_export] macro_rules! D3DFVF_TEXCOORDSIZE2 { ($p0:expr $(,)?) => { 0 }; } // gen:59136ece8cc0
#[macro_export] macro_rules! D3DFVF_TEXCOORDSIZE3 { ($p0:expr $(,)?) => { (1 << (($p0 * 2) + 16)) }; } // gen:9aa997510932
#[macro_export] macro_rules! D3DFVF_TEXCOORDSIZE4 { ($p0:expr $(,)?) => { (2 << (($p0 * 2) + 16)) }; } // gen:7bbd40fea2fd
#[macro_export] macro_rules! D3DPS_VERSION { ($p0:expr, $p1:expr $(,)?) => { ((0xFFFF0000u32 | ($p0 << 8)) | $p1) }; } // gen:4b6922084b76
#[macro_export] macro_rules! D3DVS_VERSION { ($p0:expr, $p1:expr $(,)?) => { ((0xFFFE0000u32 | ($p0 << 8)) | $p1) }; } // gen:143c24ebf58c
#[macro_export] macro_rules! MAKEFOURCC { ($p0:expr, $p1:expr, $p2:expr, $p3:expr $(,)?) => { ((((((($p0) as BYTE)) as DWORD) | ((((($p1) as BYTE)) as DWORD) << 8)) | ((((($p2) as BYTE)) as DWORD) << 16)) | ((((($p3) as BYTE)) as DWORD) << 24)) }; } // gen:67ca4a0bacc7
#[macro_export] macro_rules! isinf { ($p0:expr $(,)?) => { ((((((((_finite((($p0) as f64))) as isize == 0) as c_int)) as isize) != 0) && ((((((_isnan((($p0) as f64))) as isize == 0) as c_int)) as isize) != 0)) as c_int) }; } // gen:1a9fd1ff1fc3
#[macro_export] macro_rules! isnan { ($p0:expr $(,)?) => { ((_isnan((($p0) as f64)) != 0) as c_int) }; } // gen:193e7c5b14af
#[macro_export] macro_rules! max { ($p0:expr, $p1:expr $(,)?) => { (if ((($p0 > $p1) as c_int)) as isize != 0 { $p0 } else { $p1 }) }; } // gen:29bb71d79dfd
#[macro_export] macro_rules! min { ($p0:expr, $p1:expr $(,)?) => { (if ((($p0 < $p1) as c_int)) as isize != 0 { $p0 } else { $p1 }) }; } // gen:fb1d8a90940a
pub const D3DERR_INVALIDCALL: HRESULT = (((((((1) as c_uint) << 31) | (((0x876) as c_uint) << 16)) | ((2156) as c_uint))) as HRESULT); // gen:fa040802d037
pub const D3DERR_NOTAVAILABLE: HRESULT = (((((((1) as c_uint) << 31) | (((0x876) as c_uint) << 16)) | ((2154) as c_uint))) as HRESULT); // gen:2085985dde39
pub const D3DTS_WORLD: D3DTRANSFORMSTATETYPE = 0x100usize as D3DTRANSFORMSTATETYPE; // gen:4149340ec23b
pub const D3DXFERR_BADFILEFLOATSIZE: HRESULT = (((((((1) as c_uint) << 31) | (((0x876) as c_uint) << 16)) | ((910) as c_uint))) as HRESULT); // gen:048889ddc49d
pub const D3DXFERR_BADFILETYPE: HRESULT = (((((((1) as c_uint) << 31) | (((0x876) as c_uint) << 16)) | ((908) as c_uint))) as HRESULT); // gen:3f142ec91bc9
pub const D3DXFERR_BADFILEVERSION: HRESULT = (((((((1) as c_uint) << 31) | (((0x876) as c_uint) << 16)) | ((909) as c_uint))) as HRESULT); // gen:0652f6efe927
pub const D3DXFERR_BADVALUE: HRESULT = (((((((1) as c_uint) << 31) | (((0x876) as c_uint) << 16)) | ((901) as c_uint))) as HRESULT); // gen:d7f0cd05d84d
pub const D3DXFERR_PARSEERROR: HRESULT = (((((((1) as c_uint) << 31) | (((0x876) as c_uint) << 16)) | ((912) as c_uint))) as HRESULT); // gen:60e897c0f2ba
pub const D3DX_DEFAULT: UINT = (((-(1 as c_int))) as UINT); // gen:9ab387780e67
pub const D3DX_DEFAULT_NONPOW2: UINT = (((-(2 as c_int))) as UINT); // gen:91f159fa5075
pub const D3DX_FROM_FILE: UINT = (((-(3 as c_int))) as UINT); // gen:4d191ffa56a8
pub const D3DX_PI: FLOAT = ((3.141592654) as FLOAT); // gen:0365e572e7a7
pub const D3D_OK: HRESULT = ((0) as HRESULT); // gen:f736e8837e47
pub const DDS_PALETTE_SIZE: usize = (core::mem::size_of::<PALETTEENTRY>() * 256usize); // gen:1380285b3fe3
pub const DXFILEERR_NOMOREOBJECTS: HRESULT = (((((((1) as c_uint) << 31) | (((0x876) as c_uint) << 16)) | ((871) as c_uint))) as HRESULT); // gen:811b354a82b9
pub const E_FAIL: HRESULT = ((0x80004005u32) as HRESULT); // gen:1275c1cb9e8d
pub const E_NOINTERFACE: HRESULT = ((0x80004002u32) as HRESULT); // gen:80daa5b2ffa6
pub const E_NOTIMPL: HRESULT = ((0x80004001u32) as HRESULT); // gen:cbf314acc21c
pub const E_OUTOFMEMORY: HRESULT = ((0x8007000Eu32) as HRESULT); // gen:98bee37aa995
pub const E_POINTER: HRESULT = ((0x80004003u32) as HRESULT); // gen:f72eeacc5d42
#[inline] // gen:8b1a92755e9b
pub unsafe fn ID3D10Blob_GetBufferPointer(This: *mut ID3D10Blob) -> *mut ::core::ffi::c_void { ((*(*This).lpVtbl).GetBufferPointer.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:0a226cf4aca8
pub unsafe fn ID3D10Blob_GetBufferSize(This: *mut ID3D10Blob) -> SIZE_T { ((*(*This).lpVtbl).GetBufferSize.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:d64d77f90ff9
pub unsafe fn ID3D10Blob_Release(This: *mut ID3D10Blob) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:fb470ede0521
pub unsafe fn ID3DXBuffer_AddRef(This: *mut ID3DXBuffer) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:95edaa46e153
pub unsafe fn ID3DXBuffer_GetBufferPointer(This: *mut ID3DXBuffer) -> *mut ::core::ffi::c_void { ((*(*This).lpVtbl).GetBufferPointer.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:4d1f653fff82
pub unsafe fn ID3DXBuffer_GetBufferSize(This: *mut ID3DXBuffer) -> DWORD { ((*(*This).lpVtbl).GetBufferSize.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:7d59b7357d51
pub unsafe fn ID3DXBuffer_Release(This: *mut ID3DXBuffer) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:ea534122d73a
pub unsafe fn ID3DXConstantTable_AddRef(This: *mut ID3DXConstantTable) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:a0223606e0dc
pub unsafe fn ID3DXConstantTable_GetConstant(This: *mut ID3DXConstantTable, hConstant: D3DXHANDLE, Index: UINT) -> D3DXHANDLE { ((*(*This).lpVtbl).GetConstant.unwrap_unchecked())(This, hConstant, Index) } // widl C wrapper
#[inline] // gen:ed4ce234997c
pub unsafe fn ID3DXConstantTable_GetConstantElement(This: *mut ID3DXConstantTable, hConstant: D3DXHANDLE, Index: UINT) -> D3DXHANDLE { ((*(*This).lpVtbl).GetConstantElement.unwrap_unchecked())(This, hConstant, Index) } // widl C wrapper
#[inline] // gen:a106ff8a7780
pub unsafe fn ID3DXConstantTable_GetDesc(This: *mut ID3DXConstantTable, pDesc: *mut D3DXCONSTANTTABLE_DESC) -> HRESULT { ((*(*This).lpVtbl).GetDesc.unwrap_unchecked())(This, pDesc) } // widl C wrapper
#[inline] // gen:03b286ca2373
pub unsafe fn ID3DXConstantTable_Release(This: *mut ID3DXConstantTable) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:298699ebd2cb
pub unsafe fn ID3DXFont_DrawTextW(This: *mut ID3DXFont, sprite: *mut ID3DXSprite, string: *const WCHAR, count: INT, rect: *mut RECT, format: DWORD, color: D3DCOLOR) -> INT { ((*(*This).lpVtbl).DrawTextW.unwrap_unchecked())(This, sprite, string, count, rect, format, color) } // widl C wrapper
#[inline] // gen:1f90ea877aee
pub unsafe fn ID3DXFont_GetGlyphData(This: *mut ID3DXFont, glyph: UINT, texture: *mut *mut IDirect3DTexture9, blackbox: *mut RECT, cellinc: *mut POINT) -> HRESULT { ((*(*This).lpVtbl).GetGlyphData.unwrap_unchecked())(This, glyph, texture, blackbox, cellinc) } // widl C wrapper
#[inline] // gen:691bdd4be2d8
pub unsafe fn ID3DXFont_PreloadGlyphs(This: *mut ID3DXFont, first: UINT, last: UINT) -> HRESULT { ((*(*This).lpVtbl).PreloadGlyphs.unwrap_unchecked())(This, first, last) } // widl C wrapper
#[inline] // gen:c7f839de75b1
pub unsafe fn ID3DXFont_PreloadTextW(This: *mut ID3DXFont, string: *const WCHAR, count: INT) -> HRESULT { ((*(*This).lpVtbl).PreloadTextW.unwrap_unchecked())(This, string, count) } // widl C wrapper
#[inline] // gen:ee0fe9edb28d
pub unsafe fn ID3DXInclude_Close(This: *mut ID3DXInclude, data: *const ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).Close.unwrap_unchecked())(This, data) } // widl C wrapper
#[inline] // gen:452779faf62f
pub unsafe fn ID3DXInclude_Open(This: *mut ID3DXInclude, include_type: D3DXINCLUDE_TYPE, filename: *const ::core::ffi::c_char, parent_data: *const ::core::ffi::c_void, data: *mut *const ::core::ffi::c_void, bytes: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).Open.unwrap_unchecked())(This, include_type, filename, parent_data, data, bytes) } // widl C wrapper
#[inline] // gen:9b02689f0e0e
pub unsafe fn ID3DXLine_AddRef(This: *mut ID3DXLine) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:e906fd3bf746
pub unsafe fn ID3DXMatrixStack_AddRef(This: *mut ID3DXMatrixStack) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:8c9c8fec68be
pub unsafe fn ID3DXSprite_Begin(This: *mut ID3DXSprite, flags: DWORD) -> HRESULT { ((*(*This).lpVtbl).Begin.unwrap_unchecked())(This, flags) } // widl C wrapper
#[inline] // gen:2d6c24849f12
pub unsafe fn ID3DXSprite_Draw(This: *mut ID3DXSprite, texture: *mut IDirect3DTexture9, rect: *const RECT, center: *const D3DXVECTOR3, position: *const D3DXVECTOR3, color: D3DCOLOR) -> HRESULT { ((*(*This).lpVtbl).Draw.unwrap_unchecked())(This, texture, rect, center, position, color) } // widl C wrapper
#[inline] // gen:3fd6e43b90a2
pub unsafe fn ID3DXSprite_End(This: *mut ID3DXSprite) -> HRESULT { ((*(*This).lpVtbl).End.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:688c1fe66460
pub unsafe fn ID3DXSprite_Flush(This: *mut ID3DXSprite) -> HRESULT { ((*(*This).lpVtbl).Flush.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:019bf0fdc0fb
pub unsafe fn ID3DXSprite_OnResetDevice(This: *mut ID3DXSprite) -> HRESULT { ((*(*This).lpVtbl).OnResetDevice.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:00ab0d3b1b95
pub unsafe fn ID3DXSprite_Release(This: *mut ID3DXSprite) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:5165ebf3adb4
pub unsafe fn IDirect3D9_CheckDeviceFormat(This: *mut IDirect3D9, Adapter: UINT, DeviceType: D3DDEVTYPE, AdapterFormat: D3DFORMAT, Usage: DWORD, RType: D3DRESOURCETYPE, CheckFormat: D3DFORMAT) -> HRESULT { ((*(*This).lpVtbl).CheckDeviceFormat.unwrap_unchecked())(This, Adapter, DeviceType, AdapterFormat, Usage, RType, CheckFormat) } // widl C wrapper
#[inline] // gen:5671c13d30f9
pub unsafe fn IDirect3D9_Release(This: *mut IDirect3D9) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:a31a6d041304
pub unsafe fn IDirect3DBaseTexture9_AddRef(This: *mut IDirect3DBaseTexture9) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:3240851996ea
pub unsafe fn IDirect3DBaseTexture9_GetLevelCount(This: *mut IDirect3DBaseTexture9) -> DWORD { ((*(*This).lpVtbl).GetLevelCount.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:3bdb70c8a3f1
pub unsafe fn IDirect3DBaseTexture9_GetType(This: *mut IDirect3DBaseTexture9) -> D3DRESOURCETYPE { ((*(*This).lpVtbl).GetType.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:35a6019cfd38
pub unsafe fn IDirect3DBaseTexture9_Release(This: *mut IDirect3DBaseTexture9) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:d0df5c8b6349
pub unsafe fn IDirect3DCubeTexture9_AddRef(This: *mut IDirect3DCubeTexture9) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:c228c85dc22e
pub unsafe fn IDirect3DCubeTexture9_GetCubeMapSurface(This: *mut IDirect3DCubeTexture9, FaceType: D3DCUBEMAP_FACES, Level: UINT, ppCubeMapSurface: *mut *mut IDirect3DSurface9) -> HRESULT { ((*(*This).lpVtbl).GetCubeMapSurface.unwrap_unchecked())(This, FaceType, Level, ppCubeMapSurface) } // widl C wrapper
#[inline] // gen:f23f689307a2
pub unsafe fn IDirect3DCubeTexture9_GetLevelCount(This: *mut IDirect3DCubeTexture9) -> DWORD { ((*(*This).lpVtbl).GetLevelCount.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:8a37d1834db9
pub unsafe fn IDirect3DCubeTexture9_GetLevelDesc(This: *mut IDirect3DCubeTexture9, Level: UINT, pDesc: *mut D3DSURFACE_DESC) -> HRESULT { ((*(*This).lpVtbl).GetLevelDesc.unwrap_unchecked())(This, Level, pDesc) } // widl C wrapper
#[inline] // gen:93812ee444bf
pub unsafe fn IDirect3DCubeTexture9_LockRect(This: *mut IDirect3DCubeTexture9, face: D3DCUBEMAP_FACES, level: UINT, locked_rect: *mut D3DLOCKED_RECT, rect: *const RECT, flags: DWORD) -> HRESULT { ((*(*This).lpVtbl).LockRect.unwrap_unchecked())(This, face, level, locked_rect, rect, flags) } // widl C wrapper
#[inline] // gen:160e8c8da989
pub unsafe fn IDirect3DCubeTexture9_Release(This: *mut IDirect3DCubeTexture9) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:c517443edad0
pub unsafe fn IDirect3DCubeTexture9_UnlockRect(This: *mut IDirect3DCubeTexture9, FaceType: D3DCUBEMAP_FACES, Level: UINT) -> HRESULT { ((*(*This).lpVtbl).UnlockRect.unwrap_unchecked())(This, FaceType, Level) } // widl C wrapper
#[inline] // gen:75e23bb6e898
pub unsafe fn IDirect3DDevice9_AddRef(This: *mut IDirect3DDevice9) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:f63390536344
pub unsafe fn IDirect3DDevice9_BeginScene(This: *mut IDirect3DDevice9) -> HRESULT { ((*(*This).lpVtbl).BeginScene.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:b0cd4c183496
pub unsafe fn IDirect3DDevice9_BeginStateBlock(This: *mut IDirect3DDevice9) -> HRESULT { ((*(*This).lpVtbl).BeginStateBlock.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:dfe0f8dbb0fa
pub unsafe fn IDirect3DDevice9_CreateCubeTexture(This: *mut IDirect3DDevice9, EdgeLength: UINT, Levels: UINT, Usage: DWORD, Format: D3DFORMAT, Pool: D3DPOOL, ppCubeTexture: *mut *mut IDirect3DCubeTexture9, pSharedHandle: *mut HANDLE) -> HRESULT { ((*(*This).lpVtbl).CreateCubeTexture.unwrap_unchecked())(This, EdgeLength, Levels, Usage, Format, Pool, ppCubeTexture, pSharedHandle) } // widl C wrapper
#[inline] // gen:453ca703325b
pub unsafe fn IDirect3DDevice9_CreateDepthStencilSurface(This: *mut IDirect3DDevice9, Width: UINT, Height: UINT, Format: D3DFORMAT, MultiSample: D3DMULTISAMPLE_TYPE, MultisampleQuality: DWORD, Discard: BOOL, ppSurface: *mut *mut IDirect3DSurface9, pSharedHandle: *mut HANDLE) -> HRESULT { ((*(*This).lpVtbl).CreateDepthStencilSurface.unwrap_unchecked())(This, Width, Height, Format, MultiSample, MultisampleQuality, Discard, ppSurface, pSharedHandle) } // widl C wrapper
#[inline] // gen:472d8f9fbba6
pub unsafe fn IDirect3DDevice9_CreateIndexBuffer(This: *mut IDirect3DDevice9, Length: UINT, Usage: DWORD, Format: D3DFORMAT, Pool: D3DPOOL, ppIndexBuffer: *mut *mut IDirect3DIndexBuffer9, pSharedHandle: *mut HANDLE) -> HRESULT { ((*(*This).lpVtbl).CreateIndexBuffer.unwrap_unchecked())(This, Length, Usage, Format, Pool, ppIndexBuffer, pSharedHandle) } // widl C wrapper
#[inline] // gen:b2c5b47549a8
pub unsafe fn IDirect3DDevice9_CreateOffscreenPlainSurface(This: *mut IDirect3DDevice9, Width: UINT, Height: UINT, Format: D3DFORMAT, Pool: D3DPOOL, ppSurface: *mut *mut IDirect3DSurface9, pSharedHandle: *mut HANDLE) -> HRESULT { ((*(*This).lpVtbl).CreateOffscreenPlainSurface.unwrap_unchecked())(This, Width, Height, Format, Pool, ppSurface, pSharedHandle) } // widl C wrapper
#[inline] // gen:ca91c624f206
pub unsafe fn IDirect3DDevice9_CreatePixelShader(This: *mut IDirect3DDevice9, byte_code: *const DWORD, shader: *mut *mut IDirect3DPixelShader9) -> HRESULT { ((*(*This).lpVtbl).CreatePixelShader.unwrap_unchecked())(This, byte_code, shader) } // widl C wrapper
#[inline] // gen:329be346fb22
pub unsafe fn IDirect3DDevice9_CreateRenderTarget(This: *mut IDirect3DDevice9, Width: UINT, Height: UINT, Format: D3DFORMAT, MultiSample: D3DMULTISAMPLE_TYPE, MultisampleQuality: DWORD, Lockable: BOOL, ppSurface: *mut *mut IDirect3DSurface9, pSharedHandle: *mut HANDLE) -> HRESULT { ((*(*This).lpVtbl).CreateRenderTarget.unwrap_unchecked())(This, Width, Height, Format, MultiSample, MultisampleQuality, Lockable, ppSurface, pSharedHandle) } // widl C wrapper
#[inline] // gen:807d66546769
pub unsafe fn IDirect3DDevice9_CreateStateBlock(This: *mut IDirect3DDevice9, Type: D3DSTATEBLOCKTYPE, ppSB: *mut *mut IDirect3DStateBlock9) -> HRESULT { ((*(*This).lpVtbl).CreateStateBlock.unwrap_unchecked())(This, Type, ppSB) } // widl C wrapper
#[inline] // gen:00837b760373
pub unsafe fn IDirect3DDevice9_CreateTexture(This: *mut IDirect3DDevice9, Width: UINT, Height: UINT, Levels: UINT, Usage: DWORD, Format: D3DFORMAT, Pool: D3DPOOL, ppTexture: *mut *mut IDirect3DTexture9, pSharedHandle: *mut HANDLE) -> HRESULT { ((*(*This).lpVtbl).CreateTexture.unwrap_unchecked())(This, Width, Height, Levels, Usage, Format, Pool, ppTexture, pSharedHandle) } // widl C wrapper
#[inline] // gen:36cb13ee332e
pub unsafe fn IDirect3DDevice9_CreateVertexBuffer(This: *mut IDirect3DDevice9, Length: UINT, Usage: DWORD, FVF: DWORD, Pool: D3DPOOL, ppVertexBuffer: *mut *mut IDirect3DVertexBuffer9, pSharedHandle: *mut HANDLE) -> HRESULT { ((*(*This).lpVtbl).CreateVertexBuffer.unwrap_unchecked())(This, Length, Usage, FVF, Pool, ppVertexBuffer, pSharedHandle) } // widl C wrapper
#[inline] // gen:ed8aff77aeb9
pub unsafe fn IDirect3DDevice9_CreateVertexDeclaration(This: *mut IDirect3DDevice9, elements: *const D3DVERTEXELEMENT9, declaration: *mut *mut IDirect3DVertexDeclaration9) -> HRESULT { ((*(*This).lpVtbl).CreateVertexDeclaration.unwrap_unchecked())(This, elements, declaration) } // widl C wrapper
#[inline] // gen:0f175c1fc747
pub unsafe fn IDirect3DDevice9_CreateVertexShader(This: *mut IDirect3DDevice9, byte_code: *const DWORD, shader: *mut *mut IDirect3DVertexShader9) -> HRESULT { ((*(*This).lpVtbl).CreateVertexShader.unwrap_unchecked())(This, byte_code, shader) } // widl C wrapper
#[inline] // gen:b74c58d47f95
pub unsafe fn IDirect3DDevice9_CreateVolumeTexture(This: *mut IDirect3DDevice9, Width: UINT, Height: UINT, Depth: UINT, Levels: UINT, Usage: DWORD, Format: D3DFORMAT, Pool: D3DPOOL, ppVolumeTexture: *mut *mut IDirect3DVolumeTexture9, pSharedHandle: *mut HANDLE) -> HRESULT { ((*(*This).lpVtbl).CreateVolumeTexture.unwrap_unchecked())(This, Width, Height, Depth, Levels, Usage, Format, Pool, ppVolumeTexture, pSharedHandle) } // widl C wrapper
#[inline] // gen:2554a13ef94f
pub unsafe fn IDirect3DDevice9_DrawIndexedPrimitive(This: *mut IDirect3DDevice9, arg1: D3DPRIMITIVETYPE, BaseVertexIndex: INT, MinVertexIndex: UINT, NumVertices: UINT, startIndex: UINT, primCount: UINT) -> HRESULT { ((*(*This).lpVtbl).DrawIndexedPrimitive.unwrap_unchecked())(This, arg1, BaseVertexIndex, MinVertexIndex, NumVertices, startIndex, primCount) } // widl C wrapper
#[inline] // gen:e4f55536907d
pub unsafe fn IDirect3DDevice9_DrawPrimitiveUP(This: *mut IDirect3DDevice9, primitive_type: D3DPRIMITIVETYPE, primitive_count: UINT, data: *const ::core::ffi::c_void, stride: UINT) -> HRESULT { ((*(*This).lpVtbl).DrawPrimitiveUP.unwrap_unchecked())(This, primitive_type, primitive_count, data, stride) } // widl C wrapper
#[inline] // gen:6d5510afd49d
pub unsafe fn IDirect3DDevice9_EndScene(This: *mut IDirect3DDevice9) -> HRESULT { ((*(*This).lpVtbl).EndScene.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:b445304a731a
pub unsafe fn IDirect3DDevice9_EndStateBlock(This: *mut IDirect3DDevice9, ppSB: *mut *mut IDirect3DStateBlock9) -> HRESULT { ((*(*This).lpVtbl).EndStateBlock.unwrap_unchecked())(This, ppSB) } // widl C wrapper
#[inline] // gen:3331f8338031
pub unsafe fn IDirect3DDevice9_GetCreationParameters(This: *mut IDirect3DDevice9, pParameters: *mut D3DDEVICE_CREATION_PARAMETERS) -> HRESULT { ((*(*This).lpVtbl).GetCreationParameters.unwrap_unchecked())(This, pParameters) } // widl C wrapper
#[inline] // gen:cb8335c54872
pub unsafe fn IDirect3DDevice9_GetDepthStencilSurface(This: *mut IDirect3DDevice9, ppZStencilSurface: *mut *mut IDirect3DSurface9) -> HRESULT { ((*(*This).lpVtbl).GetDepthStencilSurface.unwrap_unchecked())(This, ppZStencilSurface) } // widl C wrapper
#[inline] // gen:3794983a8839
pub unsafe fn IDirect3DDevice9_GetDeviceCaps(This: *mut IDirect3DDevice9, pCaps: *mut D3DCAPS9) -> HRESULT { ((*(*This).lpVtbl).GetDeviceCaps.unwrap_unchecked())(This, pCaps) } // widl C wrapper
#[inline] // gen:d8b6a3c68117
pub unsafe fn IDirect3DDevice9_GetDirect3D(This: *mut IDirect3DDevice9, ppD3D9: *mut *mut IDirect3D9) -> HRESULT { ((*(*This).lpVtbl).GetDirect3D.unwrap_unchecked())(This, ppD3D9) } // widl C wrapper
#[inline] // gen:e0aee0a40c32
pub unsafe fn IDirect3DDevice9_GetDisplayMode(This: *mut IDirect3DDevice9, iSwapChain: UINT, pMode: *mut D3DDISPLAYMODE) -> HRESULT { ((*(*This).lpVtbl).GetDisplayMode.unwrap_unchecked())(This, iSwapChain, pMode) } // widl C wrapper
#[inline] // gen:51e359522e84
pub unsafe fn IDirect3DDevice9_GetRenderTarget(This: *mut IDirect3DDevice9, RenderTargetIndex: DWORD, ppRenderTarget: *mut *mut IDirect3DSurface9) -> HRESULT { ((*(*This).lpVtbl).GetRenderTarget.unwrap_unchecked())(This, RenderTargetIndex, ppRenderTarget) } // widl C wrapper
#[inline] // gen:489b395b07db
pub unsafe fn IDirect3DDevice9_GetViewport(This: *mut IDirect3DDevice9, pViewport: *mut D3DVIEWPORT9) -> HRESULT { ((*(*This).lpVtbl).GetViewport.unwrap_unchecked())(This, pViewport) } // widl C wrapper
#[inline] // gen:ef2c9647d1e0
pub unsafe fn IDirect3DDevice9_Release(This: *mut IDirect3DDevice9) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:7a098809dcc1
pub unsafe fn IDirect3DDevice9_SetDepthStencilSurface(This: *mut IDirect3DDevice9, pNewZStencil: *mut IDirect3DSurface9) -> HRESULT { ((*(*This).lpVtbl).SetDepthStencilSurface.unwrap_unchecked())(This, pNewZStencil) } // widl C wrapper
#[inline] // gen:667e8a1ee2de
pub unsafe fn IDirect3DDevice9_SetIndices(This: *mut IDirect3DDevice9, pIndexData: *mut IDirect3DIndexBuffer9) -> HRESULT { ((*(*This).lpVtbl).SetIndices.unwrap_unchecked())(This, pIndexData) } // widl C wrapper
#[inline] // gen:40cc9747f993
pub unsafe fn IDirect3DDevice9_SetNPatchMode(This: *mut IDirect3DDevice9, nSegments: f32) -> HRESULT { ((*(*This).lpVtbl).SetNPatchMode.unwrap_unchecked())(This, nSegments) } // widl C wrapper
#[inline] // gen:2e5b1d4bc6f0
pub unsafe fn IDirect3DDevice9_SetPixelShader(This: *mut IDirect3DDevice9, pShader: *mut IDirect3DPixelShader9) -> HRESULT { ((*(*This).lpVtbl).SetPixelShader.unwrap_unchecked())(This, pShader) } // widl C wrapper
#[inline] // gen:aa82f3badd42
pub unsafe fn IDirect3DDevice9_SetPixelShaderConstantB(This: *mut IDirect3DDevice9, reg_idx: UINT, data: *const BOOL, count: UINT) -> HRESULT { ((*(*This).lpVtbl).SetPixelShaderConstantB.unwrap_unchecked())(This, reg_idx, data, count) } // widl C wrapper
#[inline] // gen:cc0d452e52e7
pub unsafe fn IDirect3DDevice9_SetPixelShaderConstantF(This: *mut IDirect3DDevice9, reg_idx: UINT, data: *const f32, count: UINT) -> HRESULT { ((*(*This).lpVtbl).SetPixelShaderConstantF.unwrap_unchecked())(This, reg_idx, data, count) } // widl C wrapper
#[inline] // gen:d4fc767f64ae
pub unsafe fn IDirect3DDevice9_SetPixelShaderConstantI(This: *mut IDirect3DDevice9, reg_idx: UINT, data: *const ::core::ffi::c_int, count: UINT) -> HRESULT { ((*(*This).lpVtbl).SetPixelShaderConstantI.unwrap_unchecked())(This, reg_idx, data, count) } // widl C wrapper
#[inline] // gen:165c941da19e
pub unsafe fn IDirect3DDevice9_SetRenderState(This: *mut IDirect3DDevice9, State: D3DRENDERSTATETYPE, Value: DWORD) -> HRESULT { ((*(*This).lpVtbl).SetRenderState.unwrap_unchecked())(This, State, Value) } // widl C wrapper
#[inline] // gen:e595555f61bf
pub unsafe fn IDirect3DDevice9_SetRenderTarget(This: *mut IDirect3DDevice9, RenderTargetIndex: DWORD, pRenderTarget: *mut IDirect3DSurface9) -> HRESULT { ((*(*This).lpVtbl).SetRenderTarget.unwrap_unchecked())(This, RenderTargetIndex, pRenderTarget) } // widl C wrapper
#[inline] // gen:3ba51e78cd3e
pub unsafe fn IDirect3DDevice9_SetSamplerState(This: *mut IDirect3DDevice9, Sampler: DWORD, Type: D3DSAMPLERSTATETYPE, Value: DWORD) -> HRESULT { ((*(*This).lpVtbl).SetSamplerState.unwrap_unchecked())(This, Sampler, Type, Value) } // widl C wrapper
#[inline] // gen:9930b117cdab
pub unsafe fn IDirect3DDevice9_SetStreamSource(This: *mut IDirect3DDevice9, StreamNumber: UINT, pStreamData: *mut IDirect3DVertexBuffer9, OffsetInBytes: UINT, Stride: UINT) -> HRESULT { ((*(*This).lpVtbl).SetStreamSource.unwrap_unchecked())(This, StreamNumber, pStreamData, OffsetInBytes, Stride) } // widl C wrapper
#[inline] // gen:de8fc4b1023b
pub unsafe fn IDirect3DDevice9_SetTexture(This: *mut IDirect3DDevice9, Stage: DWORD, pTexture: *mut IDirect3DBaseTexture9) -> HRESULT { ((*(*This).lpVtbl).SetTexture.unwrap_unchecked())(This, Stage, pTexture) } // widl C wrapper
#[inline] // gen:6e2151574aa5
pub unsafe fn IDirect3DDevice9_SetTextureStageState(This: *mut IDirect3DDevice9, Stage: DWORD, Type: D3DTEXTURESTAGESTATETYPE, Value: DWORD) -> HRESULT { ((*(*This).lpVtbl).SetTextureStageState.unwrap_unchecked())(This, Stage, Type, Value) } // widl C wrapper
#[inline] // gen:321594bcebf1
pub unsafe fn IDirect3DDevice9_SetTransform(This: *mut IDirect3DDevice9, state: D3DTRANSFORMSTATETYPE, matrix: *const D3DMATRIX) -> HRESULT { ((*(*This).lpVtbl).SetTransform.unwrap_unchecked())(This, state, matrix) } // widl C wrapper
#[inline] // gen:fc7ef49d003b
pub unsafe fn IDirect3DDevice9_SetVertexDeclaration(This: *mut IDirect3DDevice9, pDecl: *mut IDirect3DVertexDeclaration9) -> HRESULT { ((*(*This).lpVtbl).SetVertexDeclaration.unwrap_unchecked())(This, pDecl) } // widl C wrapper
#[inline] // gen:a32bb7729721
pub unsafe fn IDirect3DDevice9_SetVertexShader(This: *mut IDirect3DDevice9, pShader: *mut IDirect3DVertexShader9) -> HRESULT { ((*(*This).lpVtbl).SetVertexShader.unwrap_unchecked())(This, pShader) } // widl C wrapper
#[inline] // gen:6c62efe898fb
pub unsafe fn IDirect3DDevice9_SetVertexShaderConstantB(This: *mut IDirect3DDevice9, reg_idx: UINT, data: *const BOOL, count: UINT) -> HRESULT { ((*(*This).lpVtbl).SetVertexShaderConstantB.unwrap_unchecked())(This, reg_idx, data, count) } // widl C wrapper
#[inline] // gen:48f465e7722f
pub unsafe fn IDirect3DDevice9_SetVertexShaderConstantF(This: *mut IDirect3DDevice9, reg_idx: UINT, data: *const f32, count: UINT) -> HRESULT { ((*(*This).lpVtbl).SetVertexShaderConstantF.unwrap_unchecked())(This, reg_idx, data, count) } // widl C wrapper
#[inline] // gen:18a2614fb373
pub unsafe fn IDirect3DDevice9_SetVertexShaderConstantI(This: *mut IDirect3DDevice9, reg_idx: UINT, data: *const ::core::ffi::c_int, count: UINT) -> HRESULT { ((*(*This).lpVtbl).SetVertexShaderConstantI.unwrap_unchecked())(This, reg_idx, data, count) } // widl C wrapper
#[inline] // gen:550ee1b1fb6d
pub unsafe fn IDirect3DDevice9_SetViewport(This: *mut IDirect3DDevice9, viewport: *const D3DVIEWPORT9) -> HRESULT { ((*(*This).lpVtbl).SetViewport.unwrap_unchecked())(This, viewport) } // widl C wrapper
#[inline] // gen:e430e505b5ae
pub unsafe fn IDirect3DDevice9_StretchRect(This: *mut IDirect3DDevice9, src_surface: *mut IDirect3DSurface9, src_rect: *const RECT, dst_surface: *mut IDirect3DSurface9, dst_rect: *const RECT, filter: D3DTEXTUREFILTERTYPE) -> HRESULT { ((*(*This).lpVtbl).StretchRect.unwrap_unchecked())(This, src_surface, src_rect, dst_surface, dst_rect, filter) } // widl C wrapper
#[inline] // gen:5a7331d4b7d4
pub unsafe fn IDirect3DDevice9_UpdateSurface(This: *mut IDirect3DDevice9, src_surface: *mut IDirect3DSurface9, src_rect: *const RECT, dst_surface: *mut IDirect3DSurface9, dst_point: *const POINT) -> HRESULT { ((*(*This).lpVtbl).UpdateSurface.unwrap_unchecked())(This, src_surface, src_rect, dst_surface, dst_point) } // widl C wrapper
#[inline] // gen:2ff0732ac59e
pub unsafe fn IDirect3DDevice9_UpdateTexture(This: *mut IDirect3DDevice9, pSourceTexture: *mut IDirect3DBaseTexture9, pDestinationTexture: *mut IDirect3DBaseTexture9) -> HRESULT { ((*(*This).lpVtbl).UpdateTexture.unwrap_unchecked())(This, pSourceTexture, pDestinationTexture) } // widl C wrapper
#[inline] // gen:ea52d30d2568
pub unsafe fn IDirect3DIndexBuffer9_AddRef(This: *mut IDirect3DIndexBuffer9) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:c4606f4ff004
pub unsafe fn IDirect3DIndexBuffer9_Lock(This: *mut IDirect3DIndexBuffer9, OffsetToLock: UINT, SizeToLock: UINT, ppbData: *mut *mut ::core::ffi::c_void, Flags: DWORD) -> HRESULT { ((*(*This).lpVtbl).Lock.unwrap_unchecked())(This, OffsetToLock, SizeToLock, ppbData, Flags) } // widl C wrapper
#[inline] // gen:dd046f22d257
pub unsafe fn IDirect3DIndexBuffer9_Release(This: *mut IDirect3DIndexBuffer9) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:7d4df1de2436
pub unsafe fn IDirect3DIndexBuffer9_Unlock(This: *mut IDirect3DIndexBuffer9) -> HRESULT { ((*(*This).lpVtbl).Unlock.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:97cb5fc727ec
pub unsafe fn IDirect3DPixelShader9_AddRef(This: *mut IDirect3DPixelShader9) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:f2e229d12307
pub unsafe fn IDirect3DStateBlock9_Apply(This: *mut IDirect3DStateBlock9) -> HRESULT { ((*(*This).lpVtbl).Apply.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:6ee4a9539237
pub unsafe fn IDirect3DStateBlock9_Capture(This: *mut IDirect3DStateBlock9) -> HRESULT { ((*(*This).lpVtbl).Capture.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:0fc80c698034
pub unsafe fn IDirect3DStateBlock9_Release(This: *mut IDirect3DStateBlock9) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:93de82911b02
pub unsafe fn IDirect3DSurface9_AddRef(This: *mut IDirect3DSurface9) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:f3a016d815f5
pub unsafe fn IDirect3DSurface9_GetDesc(This: *mut IDirect3DSurface9, pDesc: *mut D3DSURFACE_DESC) -> HRESULT { ((*(*This).lpVtbl).GetDesc.unwrap_unchecked())(This, pDesc) } // widl C wrapper
#[inline] // gen:e9a7337122b1
pub unsafe fn IDirect3DSurface9_GetDevice(This: *mut IDirect3DSurface9, ppDevice: *mut *mut IDirect3DDevice9) -> HRESULT { ((*(*This).lpVtbl).GetDevice.unwrap_unchecked())(This, ppDevice) } // widl C wrapper
#[inline] // gen:dd4c7bb38dcb
pub unsafe fn IDirect3DSurface9_LockRect(This: *mut IDirect3DSurface9, locked_rect: *mut D3DLOCKED_RECT, rect: *const RECT, flags: DWORD) -> HRESULT { ((*(*This).lpVtbl).LockRect.unwrap_unchecked())(This, locked_rect, rect, flags) } // widl C wrapper
#[inline] // gen:2e10b40e1110
pub unsafe fn IDirect3DSurface9_Release(This: *mut IDirect3DSurface9) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:ad7a8dbaebcc
pub unsafe fn IDirect3DSurface9_UnlockRect(This: *mut IDirect3DSurface9) -> HRESULT { ((*(*This).lpVtbl).UnlockRect.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:d2cea6072a84
pub unsafe fn IDirect3DTexture9_AddRef(This: *mut IDirect3DTexture9) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:930ea9c04eb1
pub unsafe fn IDirect3DTexture9_GetLevelCount(This: *mut IDirect3DTexture9) -> DWORD { ((*(*This).lpVtbl).GetLevelCount.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:3a36742714af
pub unsafe fn IDirect3DTexture9_GetLevelDesc(This: *mut IDirect3DTexture9, Level: UINT, pDesc: *mut D3DSURFACE_DESC) -> HRESULT { ((*(*This).lpVtbl).GetLevelDesc.unwrap_unchecked())(This, Level, pDesc) } // widl C wrapper
#[inline] // gen:103ffd850181
pub unsafe fn IDirect3DTexture9_GetSurfaceLevel(This: *mut IDirect3DTexture9, Level: UINT, ppSurfaceLevel: *mut *mut IDirect3DSurface9) -> HRESULT { ((*(*This).lpVtbl).GetSurfaceLevel.unwrap_unchecked())(This, Level, ppSurfaceLevel) } // widl C wrapper
#[inline] // gen:8ab00e3c8574
pub unsafe fn IDirect3DTexture9_LockRect(This: *mut IDirect3DTexture9, level: UINT, locked_rect: *mut D3DLOCKED_RECT, rect: *const RECT, flags: DWORD) -> HRESULT { ((*(*This).lpVtbl).LockRect.unwrap_unchecked())(This, level, locked_rect, rect, flags) } // widl C wrapper
#[inline] // gen:824867331161
pub unsafe fn IDirect3DTexture9_Release(This: *mut IDirect3DTexture9) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:e6f60c352800
pub unsafe fn IDirect3DTexture9_UnlockRect(This: *mut IDirect3DTexture9, Level: UINT) -> HRESULT { ((*(*This).lpVtbl).UnlockRect.unwrap_unchecked())(This, Level) } // widl C wrapper
#[inline] // gen:97cfe530ced7
pub unsafe fn IDirect3DVertexBuffer9_AddRef(This: *mut IDirect3DVertexBuffer9) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:a1f3da4707f9
pub unsafe fn IDirect3DVertexBuffer9_GetDesc(This: *mut IDirect3DVertexBuffer9, pDesc: *mut D3DVERTEXBUFFER_DESC) -> HRESULT { ((*(*This).lpVtbl).GetDesc.unwrap_unchecked())(This, pDesc) } // widl C wrapper
#[inline] // gen:ccec0957f641
pub unsafe fn IDirect3DVertexBuffer9_Lock(This: *mut IDirect3DVertexBuffer9, OffsetToLock: UINT, SizeToLock: UINT, ppbData: *mut *mut ::core::ffi::c_void, Flags: DWORD) -> HRESULT { ((*(*This).lpVtbl).Lock.unwrap_unchecked())(This, OffsetToLock, SizeToLock, ppbData, Flags) } // widl C wrapper
#[inline] // gen:f163fd2e8a0d
pub unsafe fn IDirect3DVertexBuffer9_Release(This: *mut IDirect3DVertexBuffer9) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:0c385be73261
pub unsafe fn IDirect3DVertexBuffer9_Unlock(This: *mut IDirect3DVertexBuffer9) -> HRESULT { ((*(*This).lpVtbl).Unlock.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:64bedb84f1f7
pub unsafe fn IDirect3DVertexDeclaration9_Release(This: *mut IDirect3DVertexDeclaration9) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:54bc37b7ea4d
pub unsafe fn IDirect3DVertexShader9_AddRef(This: *mut IDirect3DVertexShader9) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:b04fd15140c6
pub unsafe fn IDirect3DVolume9_GetDesc(This: *mut IDirect3DVolume9, pDesc: *mut D3DVOLUME_DESC) -> HRESULT { ((*(*This).lpVtbl).GetDesc.unwrap_unchecked())(This, pDesc) } // widl C wrapper
#[inline] // gen:9d9090372c6c
pub unsafe fn IDirect3DVolume9_LockBox(This: *mut IDirect3DVolume9, locked_box: *mut D3DLOCKED_BOX, box_: *const D3DBOX, flags: DWORD) -> HRESULT { ((*(*This).lpVtbl).LockBox.unwrap_unchecked())(This, locked_box, box_, flags) } // widl C wrapper
#[inline] // gen:ce8f55ebabd9
pub unsafe fn IDirect3DVolume9_Release(This: *mut IDirect3DVolume9) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:458b3b304cc6
pub unsafe fn IDirect3DVolume9_UnlockBox(This: *mut IDirect3DVolume9) -> HRESULT { ((*(*This).lpVtbl).UnlockBox.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:517bb17de134
pub unsafe fn IDirect3DVolumeTexture9_GetLevelCount(This: *mut IDirect3DVolumeTexture9) -> DWORD { ((*(*This).lpVtbl).GetLevelCount.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:3c61db333eab
pub unsafe fn IDirect3DVolumeTexture9_GetLevelDesc(This: *mut IDirect3DVolumeTexture9, Level: UINT, pDesc: *mut D3DVOLUME_DESC) -> HRESULT { ((*(*This).lpVtbl).GetLevelDesc.unwrap_unchecked())(This, Level, pDesc) } // widl C wrapper
#[inline] // gen:2c7edd0cc59d
pub unsafe fn IDirect3DVolumeTexture9_GetVolumeLevel(This: *mut IDirect3DVolumeTexture9, Level: UINT, ppVolumeLevel: *mut *mut IDirect3DVolume9) -> HRESULT { ((*(*This).lpVtbl).GetVolumeLevel.unwrap_unchecked())(This, Level, ppVolumeLevel) } // widl C wrapper
#[inline] // gen:c07055306020
pub unsafe fn IDirect3DVolumeTexture9_LockBox(This: *mut IDirect3DVolumeTexture9, level: UINT, locked_box: *mut D3DLOCKED_BOX, box_: *const D3DBOX, flags: DWORD) -> HRESULT { ((*(*This).lpVtbl).LockBox.unwrap_unchecked())(This, level, locked_box, box_, flags) } // widl C wrapper
#[inline] // gen:a0cfaa7900c9
pub unsafe fn IDirect3DVolumeTexture9_Release(This: *mut IDirect3DVolumeTexture9) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:8f3a7b09e2ea
pub unsafe fn IDirect3DVolumeTexture9_UnlockBox(This: *mut IDirect3DVolumeTexture9, Level: UINT) -> HRESULT { ((*(*This).lpVtbl).UnlockBox.unwrap_unchecked())(This, Level) } // widl C wrapper
#[inline] // gen:db2c7ab8de9b
pub unsafe fn IDirectXFileDataReference_Resolve(This: *mut IDirectXFileDataReference, arg1: *mut LPDIRECTXFILEDATA) -> HRESULT { ((*(*This).lpVtbl).Resolve.unwrap_unchecked())(This, arg1) } // widl C wrapper
#[inline] // gen:1564a8ab5db2
pub unsafe fn IDirectXFileData_GetData(This: *mut IDirectXFileData, arg1: LPCSTR, arg2: *mut DWORD, arg3: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).GetData.unwrap_unchecked())(This, arg1, arg2, arg3) } // widl C wrapper
#[inline] // gen:4f5bdbeaa66b
pub unsafe fn IDirectXFileData_GetId(This: *mut IDirectXFileData, arg1: LPGUID) -> HRESULT { ((*(*This).lpVtbl).GetId.unwrap_unchecked())(This, arg1) } // widl C wrapper
#[inline] // gen:2c6a3c96a536
pub unsafe fn IDirectXFileData_GetName(This: *mut IDirectXFileData, arg1: LPSTR, arg2: LPDWORD) -> HRESULT { ((*(*This).lpVtbl).GetName.unwrap_unchecked())(This, arg1, arg2) } // widl C wrapper
#[inline] // gen:750b285fbdda
pub unsafe fn IDirectXFileData_GetNextObject(This: *mut IDirectXFileData, arg1: *mut LPDIRECTXFILEOBJECT) -> HRESULT { ((*(*This).lpVtbl).GetNextObject.unwrap_unchecked())(This, arg1) } // widl C wrapper
#[inline] // gen:58c88670fb58
pub unsafe fn IDirectXFileData_GetType(This: *mut IDirectXFileData, arg1: *mut *const GUID) -> HRESULT { ((*(*This).lpVtbl).GetType.unwrap_unchecked())(This, arg1) } // widl C wrapper
#[inline] // gen:e90c5e66bed4
pub unsafe fn IDirectXFileData_Release(This: *mut IDirectXFileData) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:3898b7148d2e
pub unsafe fn IDirectXFileEnumObject_GetNextDataObject(This: *mut IDirectXFileEnumObject, arg1: *mut LPDIRECTXFILEDATA) -> HRESULT { ((*(*This).lpVtbl).GetNextDataObject.unwrap_unchecked())(This, arg1) } // widl C wrapper
#[inline] // gen:02e802492542
pub unsafe fn IDirectXFileEnumObject_Release(This: *mut IDirectXFileEnumObject) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:580f5d453351
pub unsafe fn IDirectXFileObject_QueryInterface(This: *mut IDirectXFileObject, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:9c592e62f701
pub unsafe fn IDirectXFile_CreateEnumObject(This: *mut IDirectXFile, arg1: LPVOID, arg2: DXFILELOADOPTIONS, arg3: *mut LPDIRECTXFILEENUMOBJECT) -> HRESULT { ((*(*This).lpVtbl).CreateEnumObject.unwrap_unchecked())(This, arg1, arg2, arg3) } // widl C wrapper
#[inline] // gen:089b40e90bb3
pub unsafe fn IDirectXFile_RegisterTemplates(This: *mut IDirectXFile, arg1: LPVOID, arg2: DWORD) -> HRESULT { ((*(*This).lpVtbl).RegisterTemplates.unwrap_unchecked())(This, arg1, arg2) } // widl C wrapper
#[inline] // gen:b5f0166acbb3
pub unsafe fn IDirectXFile_Release(This: *mut IDirectXFile) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:392e7712db29
pub unsafe fn IPropertyBag2_Release(This: *mut IPropertyBag2) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:57df1036880d
pub unsafe fn IStream_Read(This: *mut IStream, pv: *mut ::core::ffi::c_void, cb: ULONG, pcbRead: *mut ULONG) -> HRESULT { ((*(*This).lpVtbl).Read.unwrap_unchecked())(This, pv, cb, pcbRead) } // widl C wrapper
#[inline] // gen:41d6f1edc6ec
pub unsafe fn IStream_Release(This: *mut IStream) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:74bd0263bdaf
pub unsafe fn IStream_Seek(This: *mut IStream, dlibMove: LARGE_INTEGER, dwOrigin: DWORD, plibNewPosition: *mut ULARGE_INTEGER) -> HRESULT { ((*(*This).lpVtbl).Seek.unwrap_unchecked())(This, dlibMove, dwOrigin, plibNewPosition) } // widl C wrapper
#[inline] // gen:3226c366765c
pub unsafe fn IStream_Stat(This: *mut IStream, pstatstg: *mut STATSTG, grfStatFlag: DWORD) -> HRESULT { ((*(*This).lpVtbl).Stat.unwrap_unchecked())(This, pstatstg, grfStatFlag) } // widl C wrapper
#[inline] // gen:6ad0b58c268c
pub unsafe fn IUnknown_AddRef(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:aa234a85a98a
pub unsafe fn IUnknown_Release(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:dd4a74bf8418
pub unsafe fn IWICBitmapDecoder_GetFrame(This: *mut IWICBitmapDecoder, index: UINT, ppIBitmapFrame: *mut *mut IWICBitmapFrameDecode) -> HRESULT { ((*(*This).lpVtbl).GetFrame.unwrap_unchecked())(This, index, ppIBitmapFrame) } // widl C wrapper
#[inline] // gen:9cf2a78ab8de
pub unsafe fn IWICBitmapDecoder_GetFrameCount(This: *mut IWICBitmapDecoder, pCount: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).GetFrameCount.unwrap_unchecked())(This, pCount) } // widl C wrapper
#[inline] // gen:d00de298f88d
pub unsafe fn IWICBitmapDecoder_Initialize(This: *mut IWICBitmapDecoder, pIStream: *mut IStream, cacheOptions: WICDecodeOptions) -> HRESULT { ((*(*This).lpVtbl).Initialize.unwrap_unchecked())(This, pIStream, cacheOptions) } // widl C wrapper
#[inline] // gen:cda13a53e851
pub unsafe fn IWICBitmapDecoder_Release(This: *mut IWICBitmapDecoder) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:d75092889d20
pub unsafe fn IWICBitmapEncoder_Commit(This: *mut IWICBitmapEncoder) -> HRESULT { ((*(*This).lpVtbl).Commit.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:b5802631b8ba
pub unsafe fn IWICBitmapEncoder_CreateNewFrame(This: *mut IWICBitmapEncoder, ppIFrameEncode: *mut *mut IWICBitmapFrameEncode, ppIEncoderOptions: *mut *mut IPropertyBag2) -> HRESULT { ((*(*This).lpVtbl).CreateNewFrame.unwrap_unchecked())(This, ppIFrameEncode, ppIEncoderOptions) } // widl C wrapper
#[inline] // gen:83c79e2daadf
pub unsafe fn IWICBitmapEncoder_Initialize(This: *mut IWICBitmapEncoder, pIStream: *mut IStream, cacheOption: WICBitmapEncoderCacheOption) -> HRESULT { ((*(*This).lpVtbl).Initialize.unwrap_unchecked())(This, pIStream, cacheOption) } // widl C wrapper
#[inline] // gen:bb382b036ab1
pub unsafe fn IWICBitmapEncoder_Release(This: *mut IWICBitmapEncoder) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:db7404c61ea9
pub unsafe fn IWICBitmapFrameDecode_CopyPalette(This: *mut IWICBitmapFrameDecode, pIPalette: *mut IWICPalette) -> HRESULT { ((*(*This).lpVtbl).CopyPalette.unwrap_unchecked())(This, pIPalette) } // widl C wrapper
#[inline] // gen:e73ad01cc770
pub unsafe fn IWICBitmapFrameDecode_CopyPixels(This: *mut IWICBitmapFrameDecode, prc: *const WICRect, cbStride: UINT, cbBufferSize: UINT, pbBuffer: *mut BYTE) -> HRESULT { ((*(*This).lpVtbl).CopyPixels.unwrap_unchecked())(This, prc, cbStride, cbBufferSize, pbBuffer) } // widl C wrapper
#[inline] // gen:1ac135bc99fc
pub unsafe fn IWICBitmapFrameDecode_GetPixelFormat(This: *mut IWICBitmapFrameDecode, pPixelFormat: *mut WICPixelFormatGUID) -> HRESULT { ((*(*This).lpVtbl).GetPixelFormat.unwrap_unchecked())(This, pPixelFormat) } // widl C wrapper
#[inline] // gen:bd6f2d026dc7
pub unsafe fn IWICBitmapFrameDecode_GetSize(This: *mut IWICBitmapFrameDecode, puiWidth: *mut UINT, puiHeight: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).GetSize.unwrap_unchecked())(This, puiWidth, puiHeight) } // widl C wrapper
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
#[inline] // gen:bc4c8043877f
pub unsafe fn IWICBitmapFrameEncode_SetSize(This: *mut IWICBitmapFrameEncode, uiWidth: UINT, uiHeight: UINT) -> HRESULT { ((*(*This).lpVtbl).SetSize.unwrap_unchecked())(This, uiWidth, uiHeight) } // widl C wrapper
#[inline] // gen:f6877d5e7742
pub unsafe fn IWICBitmapFrameEncode_WritePixels(This: *mut IWICBitmapFrameEncode, lineCount: UINT, cbStride: UINT, cbBufferSize: UINT, pbPixels: *mut BYTE) -> HRESULT { ((*(*This).lpVtbl).WritePixels.unwrap_unchecked())(This, lineCount, cbStride, cbBufferSize, pbPixels) } // widl C wrapper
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
#[inline] // gen:da7957344660
pub unsafe fn IWICPalette_GetColorCount(This: *mut IWICPalette, pcCount: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).GetColorCount.unwrap_unchecked())(This, pcCount) } // widl C wrapper
#[inline] // gen:4cde9db65da4
pub unsafe fn IWICPalette_GetColors(This: *mut IWICPalette, colorCount: UINT, pColors: *mut WICColor, pcActualColors: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).GetColors.unwrap_unchecked())(This, colorCount, pColors, pcActualColors) } // widl C wrapper
#[inline] // gen:97c6bb57ca1f
pub unsafe fn IWICPalette_InitializeCustom(This: *mut IWICPalette, pColors: *mut WICColor, colorCount: UINT) -> HRESULT { ((*(*This).lpVtbl).InitializeCustom.unwrap_unchecked())(This, pColors, colorCount) } // widl C wrapper
#[inline] // gen:d24b7a256470
pub unsafe fn IWICPalette_Release(This: *mut IWICPalette) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:144565a16a42
pub unsafe fn IWICStream_InitializeFromMemory(This: *mut IWICStream, pbBuffer: *mut BYTE, cbBufferSize: DWORD) -> HRESULT { ((*(*This).lpVtbl).InitializeFromMemory.unwrap_unchecked())(This, pbBuffer, cbBufferSize) } // widl C wrapper
#[inline] // gen:c66ad82984e1
pub unsafe fn IWICStream_Release(This: *mut IWICStream) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
pub type REFGUID = *const GUID; // gen:4c78e76f64d6
pub type REFIID = *const IID; // gen:c79168ffaea6
pub const RT_BITMAP: ULONG_PTR = ((((2) as WORD)) as ULONG_PTR); // gen:105a2388bcd0
pub const RT_RCDATA: ULONG_PTR = ((((10) as WORD)) as ULONG_PTR); // gen:dcc6ad98f6ac
pub const S_FALSE: HRESULT = ((1) as HRESULT); // gen:b1b8213e7dac
pub const S_OK: HRESULT = ((0) as HRESULT); // gen:9969a2c48b97
pub type wine_rb_entry = rb_entry; // gen:50fa556f323c
pub type wine_rb_tree = rb_tree; // gen:edcab44af885
pub use crate::{D3DCOLOR_ARGB, D3DFVF_TEXCOORDSIZE1, D3DFVF_TEXCOORDSIZE2, D3DFVF_TEXCOORDSIZE3, D3DFVF_TEXCOORDSIZE4, D3DPS_VERSION, D3DVS_VERSION, MAKEFOURCC, isinf, isnan, max, min};
// ==== end SDK header macros ====

// ==== port macros: the module's own C macros (generated -- `rustconv port macros`) ====
// dll/directx/wine/d3dx9_36/d3dx_helpers.c:39: #define D3D_OK S_OK // gen:39877a77bfb0
#[allow(unused_macros)]
macro_rules! D3D_OK {
    ($($arg:expr),* $(,)?) => {
        (S_OK)($($arg),*)
    };
}
#[allow(unused_imports)]
pub(crate) use D3D_OK;
// dll/directx/wine/d3dx9_36/d3dx9_private.h:353: #define EXPAND_VA_(x) x // gen:46f162e183f7
#[allow(unused_macros)]
macro_rules! EXPAND_VA_ {
    ($x:expr $(,)?) => {
        ($x)
    };
}
#[allow(unused_imports)]
pub(crate) use EXPAND_VA_;
// dll/directx/wine/d3dx9_36/d3dx9_private.h:354: #define SET_D3D_STATE(base_effect, ...) EXPAND_VA_(SET_D3D_STATE_(base_effect->manager, base_effect->device, __VA_ARGS__)) // gen:e719887740e5
#[allow(unused_macros)]
macro_rules! SET_D3D_STATE {
    ($base_effect:expr, $method:ident $(, $arg:expr)* $(,)?) => {
        EXPAND_VA_!(SET_D3D_STATE_!((*$base_effect).manager, (*$base_effect).device, $method $(, $arg)*))
    };
}
#[allow(unused_imports)]
pub(crate) use SET_D3D_STATE;
// dll/directx/wine/d3dx9_36/d3dx9_private.h:349: #define SET_D3D_STATE_(manager, device, method, ...) (manager ? manager->lpVtbl->method(manager, __VA_ARGS__) : device->lpVtbl->method(device, __VA_ARGS__)) // gen:1392cf7c46c1
#[allow(unused_macros)]
macro_rules! SET_D3D_STATE_ {
    ($manager:expr, $device:expr, $method:ident $(, $arg:expr)* $(,)?) => {
        (if !($manager).is_null() {
            ((*(*$manager).lpVtbl).$method)($manager $(, $arg)*)
        } else {
            ((*(*$device).lpVtbl).$method)($device $(, $arg)*)
        })
    };
}
#[allow(unused_imports)]
pub(crate) use SET_D3D_STATE_;
// dll/directx/wine/d3dx9_36/bcdec.h:264: header-inline `bcdec_bc1` // gen:f5d7191304e4
#[allow(dead_code)]
#[inline]
pub unsafe fn bcdec_bc1(
    compressedBlock: *const core::ffi::c_void,
    decompressedBlock: *mut core::ffi::c_void,
    destinationPitch: i32,
) {
    bcdec__color_block(compressedBlock, decompressedBlock, destinationPitch, 0);
}
// dll/directx/wine/d3dx9_36/bcdec.h:268: header-inline `bcdec_bc2` // gen:29c3a5819a71
#[allow(dead_code)]
#[inline]
pub unsafe fn bcdec_bc2(
    compressedBlock: *const core::ffi::c_void,
    decompressedBlock: *mut core::ffi::c_void,
    destinationPitch: i32,
) {
    bcdec__color_block(compressedBlock.cast::<u8>().add(8).cast(), decompressedBlock, destinationPitch, 1);
    bcdec__sharp_alpha_block(compressedBlock, decompressedBlock.cast::<u8>().add(3).cast(), destinationPitch);
}
// dll/directx/wine/d3dx9_36/bcdec.h:273: header-inline `bcdec_bc3` // gen:7b28687cbb45
#[allow(dead_code)]
#[inline]
pub unsafe fn bcdec_bc3(
    compressedBlock: *const core::ffi::c_void,
    decompressedBlock: *mut core::ffi::c_void,
    destinationPitch: i32,
) {
    bcdec__color_block(compressedBlock.cast::<u8>().add(8).cast(), decompressedBlock, destinationPitch, 1);
    bcdec__smooth_alpha_block(compressedBlock, decompressedBlock.cast::<u8>().add(3).cast(), destinationPitch, 4);
}
// dll/directx/wine/d3dx9_36/bcdec.h:278: header-inline `bcdec_bc4` // gen:86f8a3f970cd
#[allow(dead_code)]
#[inline]
pub unsafe fn bcdec_bc4(
    compressedBlock: *const core::ffi::c_void,
    decompressedBlock: *mut core::ffi::c_void,
    destinationPitch: i32,
) {
    bcdec__smooth_alpha_block(compressedBlock, decompressedBlock, destinationPitch, 1);
}
// dll/directx/wine/d3dx9_36/bcdec.h:282: header-inline `bcdec_bc5` // gen:ee2536e50cdb
#[allow(dead_code)]
#[inline]
pub unsafe fn bcdec_bc5(
    compressedBlock: *const core::ffi::c_void,
    decompressedBlock: *mut core::ffi::c_void,
    destinationPitch: i32,
) {
    bcdec__smooth_alpha_block(compressedBlock, decompressedBlock, destinationPitch, 2);
    bcdec__smooth_alpha_block(
        compressedBlock.cast::<u8>().add(8).cast(),
        decompressedBlock.cast::<u8>().add(1).cast(),
        destinationPitch,
        2,
    );
}
// dll/directx/wine/d3dx9_36/d3dx9_private.h:38: header-inline `d3dx9_handle_load_filter` // gen:43e995078231
#[allow(dead_code)]
#[inline]
pub unsafe fn d3dx9_handle_load_filter(filter: *mut DWORD) -> HRESULT {
    if *filter == D3DX_DEFAULT {
        *filter = D3DX_FILTER_TRIANGLE | D3DX_FILTER_DITHER;
    }

    d3dx_validate_filter(*filter)
}
// dll/directx/wine/d3dx9_36/d3dx_helpers.h:372: header-inline `format_types_match` // gen:53ea08981a5a
#[allow(dead_code)]
#[inline]
pub unsafe fn format_types_match(src: *const pixel_format_desc, dst: *const pixel_format_desc) -> BOOL {
    if ((*src).a_type != 0 && (*dst).a_type != 0) && ((*src).a_type != (*dst).a_type) {
        return (FALSE) as BOOL;
    }

    if ((*src).rgb_type != 0 && (*dst).rgb_type != 0) && ((*src).rgb_type != (*dst).rgb_type) {
        return (FALSE) as BOOL;
    }

    if (*src).flags != (*dst).flags {
        return (FALSE) as BOOL;
    }

    return (((*src).rgb_type == (*dst).rgb_type) || ((*src).a_type == (*dst).a_type)) as BOOL;
}
// dll/directx/wine/d3dx9_36/d3dx_helpers.h:357: header-inline `is_compressed_format` // gen:b11a0aa73da1
#[allow(dead_code)]
#[inline]
pub unsafe fn is_compressed_format(format: *const pixel_format_desc) -> BOOL {
    return (((*format).flags & FMT_FLAG_DXT) != 0) as BOOL;
}
// dll/directx/wine/d3dx9_36/d3dx_helpers.h:396: header-inline `is_conversion_from_supported` // gen:b57fceac1f65
#[allow(dead_code)]
#[inline]
pub unsafe fn is_conversion_from_supported(format: *const pixel_format_desc) -> BOOL {
    return (is_packed_format(format) == 0 && is_unknown_format(format) == 0) as BOOL;
}
// dll/directx/wine/d3dx9_36/d3dx_helpers.h:401: header-inline `is_conversion_to_supported` // gen:ecaa1090a640
#[allow(dead_code)]
#[inline]
pub unsafe fn is_conversion_to_supported(format: *const pixel_format_desc) -> BOOL {
    return (is_index_format(format) == 0
        && is_packed_format(format) == 0
        && is_signed_hilo_format(format) == 0
        && is_unknown_format(format) == 0) as BOOL;
}
// dll/directx/wine/d3dx9_36/d3dx_helpers.h:391: header-inline `is_dxgi_format` // gen:dea52b410dbf
#[allow(dead_code)]
#[inline]
pub unsafe fn is_dxgi_format(format: *const pixel_format_desc) -> BOOL {
    return (((*format).flags & FMT_FLAG_DXGI) != 0) as BOOL;
}
// dll/directx/wine/d3dx9_36/d3dx_helpers.h:352: header-inline `is_index_format` // gen:0616fb6991ba
#[allow(dead_code)]
#[inline]
pub unsafe fn is_index_format(format: *const pixel_format_desc) -> BOOL {
    return (((*format).a_type == CTYPE_INDEX) || ((*format).rgb_type == CTYPE_INDEX)) as BOOL;
}
// dll/directx/wine/d3dx9_36/d3dx_helpers.h:386: header-inline `is_internal_format` // gen:2997ed42f724
#[allow(dead_code)]
#[inline]
pub unsafe fn is_internal_format(format: *const pixel_format_desc) -> BOOL {
    return (((*format).flags & FMT_FLAG_INTERNAL) != 0) as BOOL;
}
// dll/directx/wine/d3dx9_36/d3dx9_private.h:327: header-inline `is_param_dirty` // gen:852b33e921c2
#[allow(dead_code)]
#[inline]
pub unsafe fn is_param_dirty(param: *mut d3dx_parameter, update_version: ULONG64) -> BOOL {
    is_top_level_param_dirty((*param).top_level_param, update_version)
}
// dll/directx/wine/d3dx9_36/d3dx9_private.h:166: header-inline `is_param_type_sampler` // gen:588830035e33
#[allow(dead_code)]
#[inline]
pub unsafe fn is_param_type_sampler(r#type: D3DXPARAMETER_TYPE) -> BOOL {
    return ((r#type == D3DXPT_SAMPLER)
        || (r#type == D3DXPT_SAMPLER1D)
        || (r#type == D3DXPT_SAMPLER2D)
        || (r#type == D3DXPT_SAMPLER3D)
        || (r#type == D3DXPT_SAMPLERCUBE)) as BOOL;
}
// dll/directx/wine/d3dx9_36/d3dx_helpers.h:408: header-inline `is_pow2` // gen:dbc9fd8bef6a
#[allow(dead_code)]
#[inline]
pub unsafe fn is_pow2(num: UINT) -> BOOL {
    return ((num & num.wrapping_sub(1)) == 0) as BOOL;
}
// dll/directx/wine/d3dx9_36/d3dx9_private.h:317: header-inline `is_top_level_param_dirty` // gen:3fb446873763
#[allow(dead_code)]
#[inline]
pub unsafe fn is_top_level_param_dirty(param: *mut d3dx_top_level_parameter, update_version: ULONG64) -> BOOL {
    let shared_data = (*param).shared_data;
    if !shared_data.is_null() {
        return (update_version < (*shared_data).update_version) as BOOL;
    }
    (update_version < (*param).update_version) as BOOL
}
// dll/directx/wine/d3dx9_36/d3dx9_private.h:301: header-inline `is_top_level_parameter` // gen:facdb8f0e252
#[allow(dead_code)]
#[inline]
pub unsafe fn is_top_level_parameter(param: *mut d3dx_parameter) -> BOOL {
    ((&raw mut (*(*param).top_level_param).param) == param) as BOOL
}
// dll/directx/wine/d3dx9_36/d3dx_helpers.h:347: header-inline `is_unknown_format` // gen:9e2975e3e2bb
#[allow(dead_code)]
#[inline]
pub unsafe fn is_unknown_format(format: *const pixel_format_desc) -> BOOL {
    return ((*format).format == D3DX_PIXEL_FORMAT_COUNT) as BOOL;
}
// dll/directx/wine/d3dx9_36/d3dx9_private.h:174: header-inline `make_pow2` // gen:29eb8dd9ae21
#[allow(dead_code)]
#[inline]
pub unsafe fn make_pow2(num: uint32_t) -> uint32_t {
    let mut index: DWORD = 0;

    if num != 0 && BitScanReverse(&mut index, num.wrapping_sub(1)) != 0 {
        1u32 << (index + 1)
    } else {
        1
    }
}
// dll/directx/wine/d3dx9_36/d3dx9_private.h:312: header-inline `next_update_version` // gen:545f3dbe1cf0
#[allow(dead_code)]
#[inline]
pub unsafe fn next_update_version(version_counter: *mut ULONG64) -> ULONG64 {
    *version_counter += 1;
    *version_counter
}
// dll/directx/wine/d3dx9_36/d3dx_helpers.h:119: header-inline `set_d3dx_color` // gen:d198e054f74e
#[allow(dead_code)]
#[inline]
pub unsafe fn set_d3dx_color(
    color: *mut d3dx_color,
    value: *const vec4,
    rgb_range: range,
    a_range: range,
) {
    (*color).value = *value;
    (*color).rgb_range = rgb_range;
    (*color).a_range = a_range;
}
// dll/directx/wine/d3dx9_36/d3dx_helpers.h:303: header-inline `set_d3dx_pixels` // gen:8afd5fc833a3
#[allow(dead_code)]
#[inline]
pub unsafe fn set_d3dx_pixels(
    pixels: *mut d3dx_pixels,
    data: *const core::ffi::c_void,
    row_pitch: uint32_t,
    slice_pitch: uint32_t,
    palette: *const PALETTEENTRY,
    width: uint32_t,
    height: uint32_t,
    depth: uint32_t,
    unaligned_rect: *const RECT,
) {
    (*pixels).data = data;
    (*pixels).row_pitch = row_pitch;
    (*pixels).slice_pitch = slice_pitch;
    (*pixels).palette = palette;
    set_volume_struct(&raw mut (*pixels).size, width, height, depth);
    (*pixels).unaligned_rect = *unaligned_rect;
}
// dll/directx/wine/d3dx9_36/d3dx9_private.h:138: header-inline `set_number` // gen:753202a30c52
#[allow(dead_code)]
#[inline]
pub unsafe fn set_number(
    outdata: *mut core::ffi::c_void,
    outtype: D3DXPARAMETER_TYPE,
    indata: *const core::ffi::c_void,
    intype: D3DXPARAMETER_TYPE,
) {
    if outtype == intype {
        *(outdata as *mut DWORD) = *(indata as *const DWORD);
        return;
    }

    match outtype {
        D3DXPT_FLOAT => {
            *(outdata as *mut f32) = get_float(intype, indata);
        }
        D3DXPT_BOOL => {
            *(outdata as *mut BOOL) = get_bool(intype, indata);
        }
        D3DXPT_INT => {
            *(outdata as *mut i32) = get_int(intype, indata);
        }
        _ => {
            *(outdata as *mut DWORD) = 0;
        }
    }
}
// dll/directx/wine/d3dx9_36/d3dx_helpers.h:134: header-inline `set_volume_struct` // gen:70f4f006b716
#[allow(dead_code)]
#[inline]
pub unsafe fn set_volume_struct(volume: *mut volume, width: uint32_t, height: uint32_t, depth: uint32_t) {
    (*volume).width = width;
    (*volume).height = height;
    (*volume).depth = depth;
}
// dll/directx/wine/d3dx9_36/stb_dxt.h:627: header-inline `stb_compress_bc4_block` // gen:26fca0d2873b
#[allow(dead_code)]
#[inline]
pub unsafe fn stb_compress_bc4_block(dest: *mut u8, src: *const u8) {
    stb__CompressAlphaBlock(dest, src as *mut u8, 1);
}
// dll/directx/wine/d3dx9_36/stb_dxt.h:632: header-inline `stb_compress_bc5_block` // gen:28046f847702
#[allow(dead_code)]
#[inline]
pub unsafe fn stb_compress_bc5_block(dest: *mut u8, src: *const u8) {
    stb__CompressAlphaBlock(dest, src as *mut u8, 2);
    stb__CompressAlphaBlock(dest.add(8), (src as *mut u8).add(1), 2);
}
// dll/directx/wine/d3dx9_36/stb_dxt.h:609: header-inline `stb_compress_dxt_block` // gen:78fb29f685d4
#[allow(dead_code)]
#[inline]
pub unsafe fn stb_compress_dxt_block(mut dest: *mut u8, mut src: *const u8, alpha: i32, mode: i32) {
    let mut data = [[0u8; 4]; 16];
    if alpha != 0 {
        stb__CompressAlphaBlock(dest, (src as *mut u8).add(3), 4);
        dest = dest.add(8);
        core::ptr::copy_nonoverlapping(src, data.as_mut_ptr().cast::<u8>(), 4 * 16);
        for i in 0..16 {
            data[i][3] = 255;
        }
        src = data.as_ptr().cast::<u8>();
    }

    stb__CompressColorBlock(dest, src as *mut u8, mode);
}
// dll/directx/wine/d3dx9_36/d3dx9_private.h:306: header-inline `top_level_parameter_from_parameter` // gen:1f2cb94aa23b
#[allow(dead_code)]
#[inline]
pub unsafe fn top_level_parameter_from_parameter(param: *mut d3dx_parameter) -> *mut d3dx_top_level_parameter {
    CONTAINING_RECORD!(param, d3dx_top_level_parameter, param)
}
// ==== end port macros ====

// ==== port resolve: tree consensus (generated -- re-run `rustconv port resolve`) ====
pub const CHAR_BIT: u32 = 8; // d3dwine-rust/src/prelude.rs // gen:81d417306aff
pub const CONV_FLAG_PM_ALPHA_IN: conversion_flag = conversion_flag_CONV_FLAG_PM_ALPHA_IN; // island enum // gen:09ad4fd18a1a
pub const CONV_FLAG_PM_ALPHA_OUT: conversion_flag = conversion_flag_CONV_FLAG_PM_ALPHA_OUT; // island enum // gen:a88296975daa
pub const CONV_FLAG_SRGB_IN: conversion_flag = conversion_flag_CONV_FLAG_SRGB_IN; // island enum // gen:9690503ab0e3
pub const CONV_FLAG_SRGB_OUT: conversion_flag = conversion_flag_CONV_FLAG_SRGB_OUT; // island enum // gen:3f5541080014
pub const CP_ACP: u32 = 0; // advapi32-sys/src/bindgen_amd64.rs // gen:b2344a3cbdb6
pub const CTYPE_EMPTY: component_type = component_type_CTYPE_EMPTY; // island enum // gen:367385ce280a
pub const CTYPE_FLOAT: component_type = component_type_CTYPE_FLOAT; // island enum // gen:283c3784d4bc
pub const CTYPE_INDEX: component_type = component_type_CTYPE_INDEX; // island enum // gen:e36f06a4eaf5
pub const CTYPE_LUMA: component_type = component_type_CTYPE_LUMA; // island enum // gen:d5ec7bab21c3
pub const CTYPE_SHILO: component_type = component_type_CTYPE_SHILO; // island enum // gen:0d6fb46c4a9e
pub const CTYPE_SNORM: component_type = component_type_CTYPE_SNORM; // island enum // gen:a997f811ddbc
pub const CTYPE_UNORM: component_type = component_type_CTYPE_UNORM; // island enum // gen:9064e280340c
pub const D3DBLENDOP_ADD: _D3DBLENDOP = _D3DBLENDOP_D3DBLENDOP_ADD; // island enum // gen:db8c0bac8446
pub const D3DBLEND_INVSRCALPHA: _D3DBLEND = _D3DBLEND_D3DBLEND_INVSRCALPHA; // island enum // gen:7f3dc054adb2
pub const D3DBLEND_SRCALPHA: _D3DBLEND = _D3DBLEND_D3DBLEND_SRCALPHA; // island enum // gen:48a9f67e3af2
pub const D3DCAPS2_DYNAMICTEXTURES: u32 = 536870912; // d3d8-rust/src/types_amd64.rs // gen:ec11d74f6d8a
pub const D3DCMP_GREATER: _D3DCMPFUNC = _D3DCMPFUNC_D3DCMP_GREATER; // island enum // gen:eee35d5e848a
pub const D3DCUBEMAP_FACE_NEGATIVE_X: _D3DCUBEMAP_FACES = _D3DCUBEMAP_FACES_D3DCUBEMAP_FACE_NEGATIVE_X; // island enum // gen:91cb04c95b85
pub const D3DCUBEMAP_FACE_NEGATIVE_Y: _D3DCUBEMAP_FACES = _D3DCUBEMAP_FACES_D3DCUBEMAP_FACE_NEGATIVE_Y; // island enum // gen:a076fa5b9f01
pub const D3DCUBEMAP_FACE_NEGATIVE_Z: _D3DCUBEMAP_FACES = _D3DCUBEMAP_FACES_D3DCUBEMAP_FACE_NEGATIVE_Z; // island enum // gen:a003c723566e
pub const D3DCUBEMAP_FACE_POSITIVE_X: _D3DCUBEMAP_FACES = _D3DCUBEMAP_FACES_D3DCUBEMAP_FACE_POSITIVE_X; // island enum // gen:78a1accacbb1
pub const D3DCUBEMAP_FACE_POSITIVE_Y: _D3DCUBEMAP_FACES = _D3DCUBEMAP_FACES_D3DCUBEMAP_FACE_POSITIVE_Y; // island enum // gen:1c076be78a14
pub const D3DCUBEMAP_FACE_POSITIVE_Z: _D3DCUBEMAP_FACES = _D3DCUBEMAP_FACES_D3DCUBEMAP_FACE_POSITIVE_Z; // island enum // gen:51520f1b492f
pub const D3DCULL_NONE: _D3DCULL = _D3DCULL_D3DCULL_NONE; // island enum // gen:710b29471369
pub const D3DDECLMETHOD_DEFAULT: _D3DDECLMETHOD = _D3DDECLMETHOD_D3DDECLMETHOD_DEFAULT; // island enum // gen:af3aec2bf4fe
pub const D3DDECLTYPE_D3DCOLOR: _D3DDECLTYPE = _D3DDECLTYPE_D3DDECLTYPE_D3DCOLOR; // island enum // gen:39f120da9c49
pub const D3DDECLTYPE_DEC3N: _D3DDECLTYPE = _D3DDECLTYPE_D3DDECLTYPE_DEC3N; // island enum // gen:36958b299045
pub const D3DDECLTYPE_FLOAT16_2: _D3DDECLTYPE = _D3DDECLTYPE_D3DDECLTYPE_FLOAT16_2; // island enum // gen:8c0392d43a2d
pub const D3DDECLTYPE_FLOAT16_4: _D3DDECLTYPE = _D3DDECLTYPE_D3DDECLTYPE_FLOAT16_4; // island enum // gen:b0052b0a77bf
pub const D3DDECLTYPE_FLOAT1: _D3DDECLTYPE = _D3DDECLTYPE_D3DDECLTYPE_FLOAT1; // island enum // gen:918b05b0005d
pub const D3DDECLTYPE_FLOAT2: _D3DDECLTYPE = _D3DDECLTYPE_D3DDECLTYPE_FLOAT2; // island enum // gen:49f9174e00f1
pub const D3DDECLTYPE_FLOAT3: _D3DDECLTYPE = _D3DDECLTYPE_D3DDECLTYPE_FLOAT3; // island enum // gen:637c30fe389b
pub const D3DDECLTYPE_FLOAT4: _D3DDECLTYPE = _D3DDECLTYPE_D3DDECLTYPE_FLOAT4; // island enum // gen:c52b3477b4d3
pub const D3DDECLTYPE_SHORT2: _D3DDECLTYPE = _D3DDECLTYPE_D3DDECLTYPE_SHORT2; // island enum // gen:61301388c85d
pub const D3DDECLTYPE_SHORT2N: _D3DDECLTYPE = _D3DDECLTYPE_D3DDECLTYPE_SHORT2N; // island enum // gen:0095ac730b9a
pub const D3DDECLTYPE_SHORT4: _D3DDECLTYPE = _D3DDECLTYPE_D3DDECLTYPE_SHORT4; // island enum // gen:5f9691434254
pub const D3DDECLTYPE_SHORT4N: _D3DDECLTYPE = _D3DDECLTYPE_D3DDECLTYPE_SHORT4N; // island enum // gen:c87f59bd1264
pub const D3DDECLTYPE_UBYTE4: _D3DDECLTYPE = _D3DDECLTYPE_D3DDECLTYPE_UBYTE4; // island enum // gen:a2132e92396a
pub const D3DDECLTYPE_UBYTE4N: _D3DDECLTYPE = _D3DDECLTYPE_D3DDECLTYPE_UBYTE4N; // island enum // gen:6f2a9f414cb8
pub const D3DDECLTYPE_UDEC3: _D3DDECLTYPE = _D3DDECLTYPE_D3DDECLTYPE_UDEC3; // island enum // gen:892af9e89082
pub const D3DDECLTYPE_UNUSED: _D3DDECLTYPE = _D3DDECLTYPE_D3DDECLTYPE_UNUSED; // island enum // gen:a08c44a7e864
pub const D3DDECLTYPE_USHORT2N: _D3DDECLTYPE = _D3DDECLTYPE_D3DDECLTYPE_USHORT2N; // island enum // gen:659a46ef3513
pub const D3DDECLTYPE_USHORT4N: _D3DDECLTYPE = _D3DDECLTYPE_D3DDECLTYPE_USHORT4N; // island enum // gen:2b0b273e64e8
pub const D3DDECLUSAGE_BINORMAL: _D3DDECLUSAGE = _D3DDECLUSAGE_D3DDECLUSAGE_BINORMAL; // island enum // gen:d66ad960d417
pub const D3DDECLUSAGE_BLENDINDICES: _D3DDECLUSAGE = _D3DDECLUSAGE_D3DDECLUSAGE_BLENDINDICES; // island enum // gen:d0464d8a9338
pub const D3DDECLUSAGE_BLENDWEIGHT: _D3DDECLUSAGE = _D3DDECLUSAGE_D3DDECLUSAGE_BLENDWEIGHT; // island enum // gen:d0097720afe5
pub const D3DDECLUSAGE_COLOR: _D3DDECLUSAGE = _D3DDECLUSAGE_D3DDECLUSAGE_COLOR; // island enum // gen:39a1cc68e9a6
pub const D3DDECLUSAGE_DEPTH: _D3DDECLUSAGE = _D3DDECLUSAGE_D3DDECLUSAGE_DEPTH; // island enum // gen:8049c8f8d320
pub const D3DDECLUSAGE_FOG: _D3DDECLUSAGE = _D3DDECLUSAGE_D3DDECLUSAGE_FOG; // island enum // gen:94b043245f35
pub const D3DDECLUSAGE_NORMAL: _D3DDECLUSAGE = _D3DDECLUSAGE_D3DDECLUSAGE_NORMAL; // island enum // gen:f7aeae1199ca
pub const D3DDECLUSAGE_POSITION: _D3DDECLUSAGE = _D3DDECLUSAGE_D3DDECLUSAGE_POSITION; // island enum // gen:4430b1c0b223
pub const D3DDECLUSAGE_POSITIONT: _D3DDECLUSAGE = _D3DDECLUSAGE_D3DDECLUSAGE_POSITIONT; // island enum // gen:f307ce10079d
pub const D3DDECLUSAGE_PSIZE: _D3DDECLUSAGE = _D3DDECLUSAGE_D3DDECLUSAGE_PSIZE; // island enum // gen:081d48b55db8
pub const D3DDECLUSAGE_SAMPLE: _D3DDECLUSAGE = _D3DDECLUSAGE_D3DDECLUSAGE_SAMPLE; // island enum // gen:80b46f19953a
pub const D3DDECLUSAGE_TANGENT: _D3DDECLUSAGE = _D3DDECLUSAGE_D3DDECLUSAGE_TANGENT; // island enum // gen:f56a5b0bd3e9
pub const D3DDECLUSAGE_TESSFACTOR: _D3DDECLUSAGE = _D3DDECLUSAGE_D3DDECLUSAGE_TESSFACTOR; // island enum // gen:45f2e65abc42
pub const D3DDECLUSAGE_TEXCOORD: _D3DDECLUSAGE = _D3DDECLUSAGE_D3DDECLUSAGE_TEXCOORD; // island enum // gen:3c9949ea1758
pub const D3DFILL_SOLID: _D3DFILLMODE = _D3DFILLMODE_D3DFILL_SOLID; // island enum // gen:fd711e9f8fe4
pub const D3DFMT_A16B16G16R16: _D3DFORMAT = _D3DFORMAT_D3DFMT_A16B16G16R16; // island enum // gen:dc7a84ae76c8
pub const D3DFMT_A16B16G16R16F: _D3DFORMAT = _D3DFORMAT_D3DFMT_A16B16G16R16F; // island enum // gen:fe9ee5d5fa99
pub const D3DFMT_A1R5G5B5: _D3DFORMAT = _D3DFORMAT_D3DFMT_A1R5G5B5; // island enum // gen:6f9a88590099
pub const D3DFMT_A2B10G10R10: _D3DFORMAT = _D3DFORMAT_D3DFMT_A2B10G10R10; // island enum // gen:bb0e3657ab41
pub const D3DFMT_A2R10G10B10: _D3DFORMAT = _D3DFORMAT_D3DFMT_A2R10G10B10; // island enum // gen:e5b898ed7004
pub const D3DFMT_A2W10V10U10: _D3DFORMAT = _D3DFORMAT_D3DFMT_A2W10V10U10; // island enum // gen:79e10536f3e8
pub const D3DFMT_A32B32G32R32F: _D3DFORMAT = _D3DFORMAT_D3DFMT_A32B32G32R32F; // island enum // gen:211f99ada322
pub const D3DFMT_A4L4: _D3DFORMAT = _D3DFORMAT_D3DFMT_A4L4; // island enum // gen:e185a882a5ac
pub const D3DFMT_A4R4G4B4: _D3DFORMAT = _D3DFORMAT_D3DFMT_A4R4G4B4; // island enum // gen:02f39479f797
pub const D3DFMT_A8: _D3DFORMAT = _D3DFORMAT_D3DFMT_A8; // island enum // gen:f52159c6641c
pub const D3DFMT_A8B8G8R8: _D3DFORMAT = _D3DFORMAT_D3DFMT_A8B8G8R8; // island enum // gen:02846a4a1f74
pub const D3DFMT_A8L8: _D3DFORMAT = _D3DFORMAT_D3DFMT_A8L8; // island enum // gen:9d234b7c31cc
pub const D3DFMT_A8P8: _D3DFORMAT = _D3DFORMAT_D3DFMT_A8P8; // island enum // gen:7dd2abeccce8
pub const D3DFMT_A8R3G3B2: _D3DFORMAT = _D3DFORMAT_D3DFMT_A8R3G3B2; // island enum // gen:af1f63301ce2
pub const D3DFMT_A8R8G8B8: _D3DFORMAT = _D3DFORMAT_D3DFMT_A8R8G8B8; // island enum // gen:9f6f0fc4c1b9
pub const D3DFMT_CxV8U8: _D3DFORMAT = _D3DFORMAT_D3DFMT_CxV8U8; // island enum // gen:9223adfb0e68
pub const D3DFMT_DXT1: _D3DFORMAT = _D3DFORMAT_D3DFMT_DXT1; // island enum // gen:5db3bcb9a7ad
pub const D3DFMT_DXT2: _D3DFORMAT = _D3DFORMAT_D3DFMT_DXT2; // island enum // gen:30f32d3640e4
pub const D3DFMT_DXT3: _D3DFORMAT = _D3DFORMAT_D3DFMT_DXT3; // island enum // gen:aae36da78395
pub const D3DFMT_DXT4: _D3DFORMAT = _D3DFORMAT_D3DFMT_DXT4; // island enum // gen:615a19aecf3a
pub const D3DFMT_DXT5: _D3DFORMAT = _D3DFORMAT_D3DFMT_DXT5; // island enum // gen:a2f21022df83
pub const D3DFMT_G16R16: _D3DFORMAT = _D3DFORMAT_D3DFMT_G16R16; // island enum // gen:2f46745cc45d
pub const D3DFMT_G16R16F: _D3DFORMAT = _D3DFORMAT_D3DFMT_G16R16F; // island enum // gen:06c5270548f8
pub const D3DFMT_G32R32F: _D3DFORMAT = _D3DFORMAT_D3DFMT_G32R32F; // island enum // gen:e0976d93fca1
pub const D3DFMT_G8R8_G8B8: _D3DFORMAT = _D3DFORMAT_D3DFMT_G8R8_G8B8; // island enum // gen:a17d1a486780
pub const D3DFMT_INDEX16: _D3DFORMAT = _D3DFORMAT_D3DFMT_INDEX16; // island enum // gen:20a989fae87c
pub const D3DFMT_INDEX32: _D3DFORMAT = _D3DFORMAT_D3DFMT_INDEX32; // island enum // gen:2a6926658c3d
pub const D3DFMT_L16: _D3DFORMAT = _D3DFORMAT_D3DFMT_L16; // island enum // gen:e139512b468a
pub const D3DFMT_L8: _D3DFORMAT = _D3DFORMAT_D3DFMT_L8; // island enum // gen:d43c484f6894
pub const D3DFMT_P8: _D3DFORMAT = _D3DFORMAT_D3DFMT_P8; // island enum // gen:4885307876d4
pub const D3DFMT_Q16W16V16U16: _D3DFORMAT = _D3DFORMAT_D3DFMT_Q16W16V16U16; // island enum // gen:81dab6d1a598
pub const D3DFMT_Q8W8V8U8: _D3DFORMAT = _D3DFORMAT_D3DFMT_Q8W8V8U8; // island enum // gen:6b18c3cbbf7a
pub const D3DFMT_R16F: _D3DFORMAT = _D3DFORMAT_D3DFMT_R16F; // island enum // gen:6b6254241b8d
pub const D3DFMT_R32F: _D3DFORMAT = _D3DFORMAT_D3DFMT_R32F; // island enum // gen:6e13bb8107c8
pub const D3DFMT_R3G3B2: _D3DFORMAT = _D3DFORMAT_D3DFMT_R3G3B2; // island enum // gen:59b5c58dbdd1
pub const D3DFMT_R5G6B5: _D3DFORMAT = _D3DFORMAT_D3DFMT_R5G6B5; // island enum // gen:435d5f64d38c
pub const D3DFMT_R8G8B8: _D3DFORMAT = _D3DFORMAT_D3DFMT_R8G8B8; // island enum // gen:f88f76c0d7f8
pub const D3DFMT_R8G8_B8G8: _D3DFORMAT = _D3DFORMAT_D3DFMT_R8G8_B8G8; // island enum // gen:55038febca00
pub const D3DFMT_UNKNOWN: _D3DFORMAT = _D3DFORMAT_D3DFMT_UNKNOWN; // island enum // gen:febb94381c1a
pub const D3DFMT_UYVY: _D3DFORMAT = _D3DFORMAT_D3DFMT_UYVY; // island enum // gen:c9a9f8fbc41f
pub const D3DFMT_V16U16: _D3DFORMAT = _D3DFORMAT_D3DFMT_V16U16; // island enum // gen:eb7099a85cfc
pub const D3DFMT_V8U8: _D3DFORMAT = _D3DFORMAT_D3DFMT_V8U8; // island enum // gen:51a24d4af040
pub const D3DFMT_X1R5G5B5: _D3DFORMAT = _D3DFORMAT_D3DFMT_X1R5G5B5; // island enum // gen:b1217078b2eb
pub const D3DFMT_X4R4G4B4: _D3DFORMAT = _D3DFORMAT_D3DFMT_X4R4G4B4; // island enum // gen:095b89672f24
pub const D3DFMT_X8B8G8R8: _D3DFORMAT = _D3DFORMAT_D3DFMT_X8B8G8R8; // island enum // gen:f0bf51bc9d92
pub const D3DFMT_X8L8V8U8: _D3DFORMAT = _D3DFORMAT_D3DFMT_X8L8V8U8; // island enum // gen:62d884fcd754
pub const D3DFMT_X8R8G8B8: _D3DFORMAT = _D3DFORMAT_D3DFMT_X8R8G8B8; // island enum // gen:c6e7a7970fd6
pub const D3DFMT_YUY2: _D3DFORMAT = _D3DFORMAT_D3DFMT_YUY2; // island enum // gen:4e38141c3af4
pub const D3DMCS_COLOR1: _D3DMATERIALCOLORSOURCE = _D3DMATERIALCOLORSOURCE_D3DMCS_COLOR1; // island enum // gen:5433fe84a4a9
pub const D3DMULTISAMPLE_NONE: _D3DMULTISAMPLE_TYPE = _D3DMULTISAMPLE_TYPE_D3DMULTISAMPLE_NONE; // island enum // gen:53293a12110b
pub const D3DPOOL_DEFAULT: _D3DPOOL = _D3DPOOL_D3DPOOL_DEFAULT; // island enum // gen:da3b87a3608d
pub const D3DPOOL_MANAGED: _D3DPOOL = _D3DPOOL_D3DPOOL_MANAGED; // island enum // gen:9c0f686269de
pub const D3DPOOL_SCRATCH: _D3DPOOL = _D3DPOOL_D3DPOOL_SCRATCH; // island enum // gen:67c884565452
pub const D3DPOOL_SYSTEMMEM: _D3DPOOL = _D3DPOOL_D3DPOOL_SYSTEMMEM; // island enum // gen:1fd728eeb6dc
pub const D3DPS20CAPS_ARBITRARYSWIZZLE: u32 = 1; // d3d9-rust/src/types_amd64.rs // gen:dbc0be687a50
pub const D3DPS20CAPS_GRADIENTINSTRUCTIONS: u32 = 2; // d3d9-rust/src/types_amd64.rs // gen:1c8a2652308f
pub const D3DPS20CAPS_NODEPENDENTREADLIMIT: u32 = 8; // d3d9-rust/src/types_amd64.rs // gen:72f1abf5d151
pub const D3DPS20CAPS_NOTEXINSTRUCTIONLIMIT: u32 = 16; // d3d9-rust/src/types_amd64.rs // gen:5c31828fcd8f
pub const D3DPS20CAPS_PREDICATION: u32 = 4; // d3d9-rust/src/types_amd64.rs // gen:296010ecfaba
pub const D3DPTEXTURECAPS_CUBEMAP: u32 = 2048; // d3d8-rust/src/types_amd64.rs // gen:fbe47e653c7b
pub const D3DPTEXTURECAPS_CUBEMAP_POW2: u32 = 131072; // d3d8-rust/src/types_amd64.rs // gen:7d820875f438
pub const D3DPTEXTURECAPS_MIPCUBEMAP: u32 = 65536; // d3d8-rust/src/types_amd64.rs // gen:72656d779292
pub const D3DPTEXTURECAPS_MIPVOLUMEMAP: u32 = 32768; // d3d8-rust/src/types_amd64.rs // gen:d365c34cb07b
pub const D3DPTEXTURECAPS_POW2: u32 = 2; // d3d8-rust/src/types_amd64.rs // gen:79d2e4cf7fc7
pub const D3DPTEXTURECAPS_SQUAREONLY: u32 = 32; // d3d8-rust/src/types_amd64.rs // gen:14bdf4788cfd
pub const D3DPTEXTURECAPS_VOLUMEMAP: u32 = 8192; // d3d8-rust/src/types_amd64.rs // gen:c3b59e065d35
pub const D3DPTEXTURECAPS_VOLUMEMAP_POW2: u32 = 262144; // d3d8-rust/src/types_amd64.rs // gen:59ad0de02724
pub const D3DPTFILTERCAPS_MAGFANISOTROPIC: u32 = 67108864; // d3d8-rust/src/types_amd64.rs // gen:c76e52556a01
pub const D3DPTFILTERCAPS_MINFANISOTROPIC: u32 = 1024; // d3d8-rust/src/types_amd64.rs // gen:6404aac36284
pub const D3DPTFILTERCAPS_MIPFLINEAR: u32 = 131072; // d3d8-rust/src/types_amd64.rs // gen:f4a39c0ec1d4
pub const D3DPT_TRIANGLELIST: _D3DPRIMITIVETYPE = _D3DPRIMITIVETYPE_D3DPT_TRIANGLELIST; // island enum // gen:902c2df46fb7
pub const D3DRS_ADAPTIVETESS_W: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_ADAPTIVETESS_W; // island enum // gen:f0a3ac35d87e
pub const D3DRS_ADAPTIVETESS_X: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_ADAPTIVETESS_X; // island enum // gen:5b0075685994
pub const D3DRS_ADAPTIVETESS_Y: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_ADAPTIVETESS_Y; // island enum // gen:76624e74d7f6
pub const D3DRS_ADAPTIVETESS_Z: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_ADAPTIVETESS_Z; // island enum // gen:ed47bb430350
pub const D3DRS_ALPHABLENDENABLE: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_ALPHABLENDENABLE; // island enum // gen:61c8b2831096
pub const D3DRS_ALPHAFUNC: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_ALPHAFUNC; // island enum // gen:93eb21f3f97e
pub const D3DRS_ALPHAREF: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_ALPHAREF; // island enum // gen:2ef72e40f102
pub const D3DRS_ALPHATESTENABLE: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_ALPHATESTENABLE; // island enum // gen:5373591f201f
pub const D3DRS_AMBIENT: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_AMBIENT; // island enum // gen:6fa8a3b8d215
pub const D3DRS_AMBIENTMATERIALSOURCE: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_AMBIENTMATERIALSOURCE; // island enum // gen:a4753a53e711
pub const D3DRS_ANTIALIASEDLINEENABLE: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_ANTIALIASEDLINEENABLE; // island enum // gen:de4a96a11ab1
pub const D3DRS_BLENDFACTOR: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_BLENDFACTOR; // island enum // gen:f7f2047dfcb5
pub const D3DRS_BLENDOP: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_BLENDOP; // island enum // gen:a142a938ff3c
pub const D3DRS_BLENDOPALPHA: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_BLENDOPALPHA; // island enum // gen:765f199f08f6
pub const D3DRS_CCW_STENCILFAIL: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_CCW_STENCILFAIL; // island enum // gen:c57a15153b38
pub const D3DRS_CCW_STENCILFUNC: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_CCW_STENCILFUNC; // island enum // gen:0139538a8cca
pub const D3DRS_CCW_STENCILPASS: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_CCW_STENCILPASS; // island enum // gen:0e9430d74a1d
pub const D3DRS_CCW_STENCILZFAIL: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_CCW_STENCILZFAIL; // island enum // gen:1b59a2bd5ee7
pub const D3DRS_CLIPPING: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_CLIPPING; // island enum // gen:1f04292be8ef
pub const D3DRS_CLIPPLANEENABLE: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_CLIPPLANEENABLE; // island enum // gen:4ed8fffe8ea5
pub const D3DRS_COLORVERTEX: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_COLORVERTEX; // island enum // gen:f34e3582d29c
pub const D3DRS_COLORWRITEENABLE1: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_COLORWRITEENABLE1; // island enum // gen:a1c864e1bfff
pub const D3DRS_COLORWRITEENABLE2: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_COLORWRITEENABLE2; // island enum // gen:a3a3dcb53fb1
pub const D3DRS_COLORWRITEENABLE3: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_COLORWRITEENABLE3; // island enum // gen:c58e5ad3d474
pub const D3DRS_COLORWRITEENABLE: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_COLORWRITEENABLE; // island enum // gen:9881685b8e41
pub const D3DRS_CULLMODE: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_CULLMODE; // island enum // gen:f05647ac8320
pub const D3DRS_DEBUGMONITORTOKEN: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_DEBUGMONITORTOKEN; // island enum // gen:5f91f11a7ad8
pub const D3DRS_DEPTHBIAS: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_DEPTHBIAS; // island enum // gen:b2b43089d063
pub const D3DRS_DESTBLEND: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_DESTBLEND; // island enum // gen:05f91e934567
pub const D3DRS_DESTBLENDALPHA: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_DESTBLENDALPHA; // island enum // gen:6653bc991ad7
pub const D3DRS_DIFFUSEMATERIALSOURCE: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_DIFFUSEMATERIALSOURCE; // island enum // gen:e4fe1185ab46
pub const D3DRS_DITHERENABLE: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_DITHERENABLE; // island enum // gen:29d4305d1394
pub const D3DRS_EMISSIVEMATERIALSOURCE: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_EMISSIVEMATERIALSOURCE; // island enum // gen:a36cefa6da00
pub const D3DRS_ENABLEADAPTIVETESSELLATION: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_ENABLEADAPTIVETESSELLATION; // island enum // gen:c99cde459405
pub const D3DRS_FILLMODE: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_FILLMODE; // island enum // gen:0337508fb468
pub const D3DRS_FOGCOLOR: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_FOGCOLOR; // island enum // gen:72ab0773d0c5
pub const D3DRS_FOGDENSITY: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_FOGDENSITY; // island enum // gen:961b7fe01fa7
pub const D3DRS_FOGENABLE: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_FOGENABLE; // island enum // gen:4fdf2d446989
pub const D3DRS_FOGEND: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_FOGEND; // island enum // gen:e45f6a84d402
pub const D3DRS_FOGSTART: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_FOGSTART; // island enum // gen:d16d14d07338
pub const D3DRS_FOGTABLEMODE: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_FOGTABLEMODE; // island enum // gen:019c63ffb8e9
pub const D3DRS_FOGVERTEXMODE: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_FOGVERTEXMODE; // island enum // gen:3cc29884971b
pub const D3DRS_INDEXEDVERTEXBLENDENABLE: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_INDEXEDVERTEXBLENDENABLE; // island enum // gen:9caf20c52e7c
pub const D3DRS_LASTPIXEL: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_LASTPIXEL; // island enum // gen:68f3359209ba
pub const D3DRS_LIGHTING: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_LIGHTING; // island enum // gen:ee8b0396c616
pub const D3DRS_LOCALVIEWER: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_LOCALVIEWER; // island enum // gen:64b6ed6932de
pub const D3DRS_MAXTESSELLATIONLEVEL: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_MAXTESSELLATIONLEVEL; // island enum // gen:fdd565a95f47
pub const D3DRS_MINTESSELLATIONLEVEL: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_MINTESSELLATIONLEVEL; // island enum // gen:591dac7a5793
pub const D3DRS_MULTISAMPLEANTIALIAS: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_MULTISAMPLEANTIALIAS; // island enum // gen:96ddf390e3e0
pub const D3DRS_MULTISAMPLEMASK: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_MULTISAMPLEMASK; // island enum // gen:3f00787a383c
pub const D3DRS_NORMALDEGREE: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_NORMALDEGREE; // island enum // gen:2f7496998caf
pub const D3DRS_NORMALIZENORMALS: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_NORMALIZENORMALS; // island enum // gen:177502bbec8f
pub const D3DRS_PATCHEDGESTYLE: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_PATCHEDGESTYLE; // island enum // gen:1c84de92e65c
pub const D3DRS_POINTSCALEENABLE: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_POINTSCALEENABLE; // island enum // gen:c8e1103c4b2c
pub const D3DRS_POINTSCALE_A: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_POINTSCALE_A; // island enum // gen:4d15fac2cef8
pub const D3DRS_POINTSCALE_B: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_POINTSCALE_B; // island enum // gen:5ac995c36459
pub const D3DRS_POINTSCALE_C: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_POINTSCALE_C; // island enum // gen:e40e5c769e5d
pub const D3DRS_POINTSIZE: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_POINTSIZE; // island enum // gen:9f2b832b8495
pub const D3DRS_POINTSIZE_MAX: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_POINTSIZE_MAX; // island enum // gen:7474a0f8598d
pub const D3DRS_POINTSIZE_MIN: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_POINTSIZE_MIN; // island enum // gen:25e99ee9562e
pub const D3DRS_POINTSPRITEENABLE: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_POINTSPRITEENABLE; // island enum // gen:61134972cd65
pub const D3DRS_POSITIONDEGREE: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_POSITIONDEGREE; // island enum // gen:a4886eb58cd6
pub const D3DRS_RANGEFOGENABLE: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_RANGEFOGENABLE; // island enum // gen:795e3ab40ff4
pub const D3DRS_SCISSORTESTENABLE: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_SCISSORTESTENABLE; // island enum // gen:2e215c119e2e
pub const D3DRS_SEPARATEALPHABLENDENABLE: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_SEPARATEALPHABLENDENABLE; // island enum // gen:31b79f5e57f6
pub const D3DRS_SHADEMODE: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_SHADEMODE; // island enum // gen:35a3d8b7a774
pub const D3DRS_SLOPESCALEDEPTHBIAS: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_SLOPESCALEDEPTHBIAS; // island enum // gen:fc549706a9e2
pub const D3DRS_SPECULARENABLE: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_SPECULARENABLE; // island enum // gen:c31b2981e01f
pub const D3DRS_SPECULARMATERIALSOURCE: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_SPECULARMATERIALSOURCE; // island enum // gen:e28b41225c15
pub const D3DRS_SRCBLEND: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_SRCBLEND; // island enum // gen:7bff5c1d7c27
pub const D3DRS_SRCBLENDALPHA: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_SRCBLENDALPHA; // island enum // gen:6c2460005089
pub const D3DRS_SRGBWRITEENABLE: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_SRGBWRITEENABLE; // island enum // gen:a94d154687cf
pub const D3DRS_STENCILENABLE: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_STENCILENABLE; // island enum // gen:97401c5cce49
pub const D3DRS_STENCILFAIL: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_STENCILFAIL; // island enum // gen:b04afc9474d4
pub const D3DRS_STENCILFUNC: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_STENCILFUNC; // island enum // gen:2aff978eab3b
pub const D3DRS_STENCILMASK: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_STENCILMASK; // island enum // gen:90930eadfdfe
pub const D3DRS_STENCILPASS: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_STENCILPASS; // island enum // gen:ff480510c511
pub const D3DRS_STENCILREF: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_STENCILREF; // island enum // gen:180d3feb224e
pub const D3DRS_STENCILWRITEMASK: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_STENCILWRITEMASK; // island enum // gen:3ae5a29fcdac
pub const D3DRS_STENCILZFAIL: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_STENCILZFAIL; // island enum // gen:ca443c107bc9
pub const D3DRS_TEXTUREFACTOR: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_TEXTUREFACTOR; // island enum // gen:a478965520d7
pub const D3DRS_TWEENFACTOR: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_TWEENFACTOR; // island enum // gen:a20aa5b7da0a
pub const D3DRS_TWOSIDEDSTENCILMODE: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_TWOSIDEDSTENCILMODE; // island enum // gen:54079742d6a6
pub const D3DRS_VERTEXBLEND: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_VERTEXBLEND; // island enum // gen:d563896f35c1
pub const D3DRS_WRAP0: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_WRAP0; // island enum // gen:cedaeba02537
pub const D3DRS_WRAP10: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_WRAP10; // island enum // gen:c2eee3f6fadb
pub const D3DRS_WRAP11: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_WRAP11; // island enum // gen:20fc29b88293
pub const D3DRS_WRAP12: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_WRAP12; // island enum // gen:bb6cf08273c7
pub const D3DRS_WRAP13: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_WRAP13; // island enum // gen:12b8e34a40dd
pub const D3DRS_WRAP14: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_WRAP14; // island enum // gen:10c494b46d86
pub const D3DRS_WRAP15: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_WRAP15; // island enum // gen:db70f45bed1e
pub const D3DRS_WRAP1: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_WRAP1; // island enum // gen:b7a7b31c3601
pub const D3DRS_WRAP2: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_WRAP2; // island enum // gen:1b04bf3249ef
pub const D3DRS_WRAP3: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_WRAP3; // island enum // gen:4baef3a68383
pub const D3DRS_WRAP4: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_WRAP4; // island enum // gen:df19da78665f
pub const D3DRS_WRAP5: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_WRAP5; // island enum // gen:dd4bc947c08a
pub const D3DRS_WRAP6: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_WRAP6; // island enum // gen:e9aecb60ae03
pub const D3DRS_WRAP7: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_WRAP7; // island enum // gen:1fc2b1132b75
pub const D3DRS_WRAP8: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_WRAP8; // island enum // gen:ebaaa5f12ab3
pub const D3DRS_WRAP9: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_WRAP9; // island enum // gen:237f11c475dd
pub const D3DRS_ZENABLE: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_ZENABLE; // island enum // gen:4b98546f906e
pub const D3DRS_ZFUNC: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_ZFUNC; // island enum // gen:952a22f0d607
pub const D3DRS_ZWRITEENABLE: _D3DRENDERSTATETYPE = _D3DRENDERSTATETYPE_D3DRS_ZWRITEENABLE; // island enum // gen:2bce1d6b8f45
pub const D3DRTYPE_CUBETEXTURE: _D3DRESOURCETYPE = _D3DRESOURCETYPE_D3DRTYPE_CUBETEXTURE; // island enum // gen:41d45e50749e
pub const D3DRTYPE_FORCE_DWORD: _D3DRESOURCETYPE = _D3DRESOURCETYPE_D3DRTYPE_FORCE_DWORD; // island enum // gen:9830469be96c
pub const D3DRTYPE_TEXTURE: _D3DRESOURCETYPE = _D3DRESOURCETYPE_D3DRTYPE_TEXTURE; // island enum // gen:5bea2bb31114
pub const D3DRTYPE_VOLUMETEXTURE: _D3DRESOURCETYPE = _D3DRESOURCETYPE_D3DRTYPE_VOLUMETEXTURE; // island enum // gen:c581cfc04d87
pub const D3DSAMP_ADDRESSU: _D3DSAMPLERSTATETYPE = _D3DSAMPLERSTATETYPE_D3DSAMP_ADDRESSU; // island enum // gen:70fa371b7816
pub const D3DSAMP_ADDRESSV: _D3DSAMPLERSTATETYPE = _D3DSAMPLERSTATETYPE_D3DSAMP_ADDRESSV; // island enum // gen:2d7136fa39a7
pub const D3DSAMP_ADDRESSW: _D3DSAMPLERSTATETYPE = _D3DSAMPLERSTATETYPE_D3DSAMP_ADDRESSW; // island enum // gen:c0089c663fa6
pub const D3DSAMP_BORDERCOLOR: _D3DSAMPLERSTATETYPE = _D3DSAMPLERSTATETYPE_D3DSAMP_BORDERCOLOR; // island enum // gen:704ae09abf7b
pub const D3DSAMP_DMAPOFFSET: _D3DSAMPLERSTATETYPE = _D3DSAMPLERSTATETYPE_D3DSAMP_DMAPOFFSET; // island enum // gen:6f5189e72dce
pub const D3DSAMP_ELEMENTINDEX: _D3DSAMPLERSTATETYPE = _D3DSAMPLERSTATETYPE_D3DSAMP_ELEMENTINDEX; // island enum // gen:dd1cfb0a10f2
pub const D3DSAMP_MAGFILTER: _D3DSAMPLERSTATETYPE = _D3DSAMPLERSTATETYPE_D3DSAMP_MAGFILTER; // island enum // gen:d1cec5d08fee
pub const D3DSAMP_MAXANISOTROPY: _D3DSAMPLERSTATETYPE = _D3DSAMPLERSTATETYPE_D3DSAMP_MAXANISOTROPY; // island enum // gen:b3a6fbde78e6
pub const D3DSAMP_MAXMIPLEVEL: _D3DSAMPLERSTATETYPE = _D3DSAMPLERSTATETYPE_D3DSAMP_MAXMIPLEVEL; // island enum // gen:86b4cd617bb2
pub const D3DSAMP_MINFILTER: _D3DSAMPLERSTATETYPE = _D3DSAMPLERSTATETYPE_D3DSAMP_MINFILTER; // island enum // gen:f35cc89f9119
pub const D3DSAMP_MIPFILTER: _D3DSAMPLERSTATETYPE = _D3DSAMPLERSTATETYPE_D3DSAMP_MIPFILTER; // island enum // gen:0b61a8854f74
pub const D3DSAMP_MIPMAPLODBIAS: _D3DSAMPLERSTATETYPE = _D3DSAMPLERSTATETYPE_D3DSAMP_MIPMAPLODBIAS; // island enum // gen:d830ac5aa3d2
pub const D3DSAMP_SRGBTEXTURE: _D3DSAMPLERSTATETYPE = _D3DSAMPLERSTATETYPE_D3DSAMP_SRGBTEXTURE; // island enum // gen:34f8357861c2
pub const D3DSBT_ALL: _D3DSTATEBLOCKTYPE = _D3DSTATEBLOCKTYPE_D3DSBT_ALL; // island enum // gen:277d830bb7b7
pub const D3DSHADE_FLAT: _D3DSHADEMODE = _D3DSHADEMODE_D3DSHADE_FLAT; // island enum // gen:b6d5fd9328c2
pub const D3DSHADE_GOURAUD: _D3DSHADEMODE = _D3DSHADEMODE_D3DSHADE_GOURAUD; // island enum // gen:445e2d994043
pub const D3DSIO_COMMENT: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_COMMENT; // island enum // gen:1009a2d4c4ea
pub const D3DSIO_DCL: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_DCL; // island enum // gen:8f3b20bf4006
pub const D3DSIO_DEF: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_DEF; // island enum // gen:3c97a948aca1
pub const D3DSIO_DEFB: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_DEFB; // island enum // gen:3ced602287c7
pub const D3DSIO_DEFI: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_DEFI; // island enum // gen:3fb7fbad42c1
pub const D3DSIO_END: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_END; // island enum // gen:93e4e9fdd747
pub const D3DSPR_ATTROUT: _D3DSHADER_PARAM_REGISTER_TYPE = _D3DSHADER_PARAM_REGISTER_TYPE_D3DSPR_ATTROUT; // island enum // gen:73d9e3642515
pub const D3DSPR_DEPTHOUT: _D3DSHADER_PARAM_REGISTER_TYPE = _D3DSHADER_PARAM_REGISTER_TYPE_D3DSPR_DEPTHOUT; // island enum // gen:20a88f40cd85
pub const D3DSPR_INPUT: _D3DSHADER_PARAM_REGISTER_TYPE = _D3DSHADER_PARAM_REGISTER_TYPE_D3DSPR_INPUT; // island enum // gen:db1abdd9c8a2
pub const D3DSPR_OUTPUT: _D3DSHADER_PARAM_REGISTER_TYPE = _D3DSHADER_PARAM_REGISTER_TYPE_D3DSPR_OUTPUT; // island enum // gen:cfdbb82d695c
pub const D3DSPR_RASTOUT: _D3DSHADER_PARAM_REGISTER_TYPE = _D3DSHADER_PARAM_REGISTER_TYPE_D3DSPR_RASTOUT; // island enum // gen:2a77499f8836
pub const D3DSPR_TEMP: _D3DSHADER_PARAM_REGISTER_TYPE = _D3DSHADER_PARAM_REGISTER_TYPE_D3DSPR_TEMP; // island enum // gen:deb1a8b1c6b1
pub const D3DSPR_TEXTURE: _D3DSHADER_PARAM_REGISTER_TYPE = _D3DSHADER_PARAM_REGISTER_TYPE_D3DSPR_TEXTURE; // island enum // gen:e1fe7f08fb60
pub const D3DTADDRESS_CLAMP: _D3DTEXTUREADDRESS = _D3DTEXTUREADDRESS_D3DTADDRESS_CLAMP; // island enum // gen:08579cef9c27
pub const D3DTEXF_ANISOTROPIC: _D3DTEXTUREFILTERTYPE = _D3DTEXTUREFILTERTYPE_D3DTEXF_ANISOTROPIC; // island enum // gen:54435b0083c6
pub const D3DTEXF_FORCE_DWORD: _D3DTEXTUREFILTERTYPE = _D3DTEXTUREFILTERTYPE_D3DTEXF_FORCE_DWORD; // island enum // gen:d0a15ce47305
pub const D3DTEXF_LINEAR: _D3DTEXTUREFILTERTYPE = _D3DTEXTUREFILTERTYPE_D3DTEXF_LINEAR; // island enum // gen:168c310ef972
pub const D3DTEXF_NONE: _D3DTEXTUREFILTERTYPE = _D3DTEXTUREFILTERTYPE_D3DTEXF_NONE; // island enum // gen:1c8194662eeb
pub const D3DTEXF_POINT: _D3DTEXTUREFILTERTYPE = _D3DTEXTUREFILTERTYPE_D3DTEXF_POINT; // island enum // gen:0dd8a7cdb73e
pub const D3DTOP_DISABLE: _D3DTEXTUREOP = _D3DTEXTUREOP_D3DTOP_DISABLE; // island enum // gen:e0944c218e25
pub const D3DTOP_MODULATE: _D3DTEXTUREOP = _D3DTEXTUREOP_D3DTOP_MODULATE; // island enum // gen:0dfc3ed2181f
pub const D3DTSS_ALPHAARG0: _D3DTEXTURESTAGESTATETYPE = _D3DTEXTURESTAGESTATETYPE_D3DTSS_ALPHAARG0; // island enum // gen:00d135aac63f
pub const D3DTSS_ALPHAARG1: _D3DTEXTURESTAGESTATETYPE = _D3DTEXTURESTAGESTATETYPE_D3DTSS_ALPHAARG1; // island enum // gen:ab3d2d1083f3
pub const D3DTSS_ALPHAARG2: _D3DTEXTURESTAGESTATETYPE = _D3DTEXTURESTAGESTATETYPE_D3DTSS_ALPHAARG2; // island enum // gen:e9cb8ca87e71
pub const D3DTSS_ALPHAOP: _D3DTEXTURESTAGESTATETYPE = _D3DTEXTURESTAGESTATETYPE_D3DTSS_ALPHAOP; // island enum // gen:47130d39ad28
pub const D3DTSS_BUMPENVLOFFSET: _D3DTEXTURESTAGESTATETYPE = _D3DTEXTURESTAGESTATETYPE_D3DTSS_BUMPENVLOFFSET; // island enum // gen:3fe47abc4336
pub const D3DTSS_BUMPENVLSCALE: _D3DTEXTURESTAGESTATETYPE = _D3DTEXTURESTAGESTATETYPE_D3DTSS_BUMPENVLSCALE; // island enum // gen:4f45ff8e657b
pub const D3DTSS_BUMPENVMAT00: _D3DTEXTURESTAGESTATETYPE = _D3DTEXTURESTAGESTATETYPE_D3DTSS_BUMPENVMAT00; // island enum // gen:382c393c466d
pub const D3DTSS_BUMPENVMAT01: _D3DTEXTURESTAGESTATETYPE = _D3DTEXTURESTAGESTATETYPE_D3DTSS_BUMPENVMAT01; // island enum // gen:d1d2890809f8
pub const D3DTSS_BUMPENVMAT10: _D3DTEXTURESTAGESTATETYPE = _D3DTEXTURESTAGESTATETYPE_D3DTSS_BUMPENVMAT10; // island enum // gen:5f09f282e86a
pub const D3DTSS_BUMPENVMAT11: _D3DTEXTURESTAGESTATETYPE = _D3DTEXTURESTAGESTATETYPE_D3DTSS_BUMPENVMAT11; // island enum // gen:1ad223f6daa9
pub const D3DTSS_COLORARG0: _D3DTEXTURESTAGESTATETYPE = _D3DTEXTURESTAGESTATETYPE_D3DTSS_COLORARG0; // island enum // gen:1feacf4713f2
pub const D3DTSS_COLORARG1: _D3DTEXTURESTAGESTATETYPE = _D3DTEXTURESTAGESTATETYPE_D3DTSS_COLORARG1; // island enum // gen:ebed36cc2b52
pub const D3DTSS_COLORARG2: _D3DTEXTURESTAGESTATETYPE = _D3DTEXTURESTAGESTATETYPE_D3DTSS_COLORARG2; // island enum // gen:0cc3a01fafd0
pub const D3DTSS_COLOROP: _D3DTEXTURESTAGESTATETYPE = _D3DTEXTURESTAGESTATETYPE_D3DTSS_COLOROP; // island enum // gen:987af20d6ed8
pub const D3DTSS_CONSTANT: _D3DTEXTURESTAGESTATETYPE = _D3DTEXTURESTAGESTATETYPE_D3DTSS_CONSTANT; // island enum // gen:b1fab82c19f4
pub const D3DTSS_RESULTARG: _D3DTEXTURESTAGESTATETYPE = _D3DTEXTURESTAGESTATETYPE_D3DTSS_RESULTARG; // island enum // gen:4a6a92c98f24
pub const D3DTSS_TEXCOORDINDEX: _D3DTEXTURESTAGESTATETYPE = _D3DTEXTURESTAGESTATETYPE_D3DTSS_TEXCOORDINDEX; // island enum // gen:be5c78190b4b
pub const D3DTSS_TEXTURETRANSFORMFLAGS: _D3DTEXTURESTAGESTATETYPE = _D3DTEXTURESTAGESTATETYPE_D3DTSS_TEXTURETRANSFORMFLAGS; // island enum // gen:d634de7a65b5
pub const D3DTS_PROJECTION: _D3DTRANSFORMSTATETYPE = _D3DTRANSFORMSTATETYPE_D3DTS_PROJECTION; // island enum // gen:11d17b3c745f
pub const D3DTS_TEXTURE0: _D3DTRANSFORMSTATETYPE = _D3DTRANSFORMSTATETYPE_D3DTS_TEXTURE0; // island enum // gen:8cc7209c4ad8
pub const D3DTS_VIEW: _D3DTRANSFORMSTATETYPE = _D3DTRANSFORMSTATETYPE_D3DTS_VIEW; // island enum // gen:8f3863aa3a68
pub const D3DTTFF_DISABLE: _D3DTEXTURETRANSFORMFLAGS = _D3DTEXTURETRANSFORMFLAGS_D3DTTFF_DISABLE; // island enum // gen:d78aa67413e9
pub const D3DUSAGE_AUTOGENMIPMAP: i32 = 0x400; // d3d9-rust/src/prelude.rs // gen:7bde2c770e1f
pub const D3DUSAGE_DONOTCLIP: u32 = 32; // d3d8-rust/src/types_amd64.rs // gen:5b0e6787fa6f
pub const D3DUSAGE_DYNAMIC: u32 = 512; // d3d8-rust/src/types_amd64.rs // gen:224f7392a9c5
pub const D3DUSAGE_NPATCHES: u32 = 256; // d3d8-rust/src/types_amd64.rs // gen:1b17925a024d
pub const D3DUSAGE_POINTS: u32 = 64; // d3d8-rust/src/types_amd64.rs // gen:ed549362e4f6
pub const D3DUSAGE_RENDERTARGET: u32 = 1; // d3d8-rust/src/types_amd64.rs // gen:bf50040e426a
pub const D3DUSAGE_RTPATCHES: u32 = 128; // d3d8-rust/src/types_amd64.rs // gen:18251d6791ff
pub const D3DUSAGE_SOFTWAREPROCESSING: u32 = 16; // d3d8-rust/src/types_amd64.rs // gen:46d69ae73d8f
pub const D3DUSAGE_WRITEONLY: u32 = 8; // d3d8-rust/src/types_amd64.rs // gen:e8786dee8792
pub const D3DXEDT_FLOATS: _D3DXEFFECTDEFAULTTYPE = _D3DXEFFECTDEFAULTTYPE_D3DXEDT_FLOATS; // island enum // gen:f040bfb4cb35
pub const D3DXEDT_STRING: _D3DXEFFECTDEFAULTTYPE = _D3DXEFFECTDEFAULTTYPE_D3DXEDT_STRING; // island enum // gen:18058da49d90
pub const D3DXERR_INVALIDDATA: _D3DXERR = _D3DXERR_D3DXERR_INVALIDDATA; // island enum // gen:e727f366ef30
pub const D3DXIFF_BMP: _D3DXIMAGE_FILEFORMAT = _D3DXIMAGE_FILEFORMAT_D3DXIFF_BMP; // island enum // gen:4b029b341ffb
pub const D3DXIFF_DDS: _D3DXIMAGE_FILEFORMAT = _D3DXIMAGE_FILEFORMAT_D3DXIFF_DDS; // island enum // gen:f9386265bdfe
pub const D3DXIFF_DIB: _D3DXIMAGE_FILEFORMAT = _D3DXIMAGE_FILEFORMAT_D3DXIFF_DIB; // island enum // gen:fb5d7a1876ef
pub const D3DXIFF_FORCE_DWORD: _D3DXIMAGE_FILEFORMAT = _D3DXIMAGE_FILEFORMAT_D3DXIFF_FORCE_DWORD; // island enum // gen:68ef032990e4
pub const D3DXIFF_HDR: _D3DXIMAGE_FILEFORMAT = _D3DXIMAGE_FILEFORMAT_D3DXIFF_HDR; // island enum // gen:ee2b0c5b8012
pub const D3DXIFF_JPG: _D3DXIMAGE_FILEFORMAT = _D3DXIMAGE_FILEFORMAT_D3DXIFF_JPG; // island enum // gen:dabccf17fa1a
pub const D3DXIFF_PFM: _D3DXIMAGE_FILEFORMAT = _D3DXIMAGE_FILEFORMAT_D3DXIFF_PFM; // island enum // gen:2f5a2d48e7a4
pub const D3DXIFF_PNG: _D3DXIMAGE_FILEFORMAT = _D3DXIMAGE_FILEFORMAT_D3DXIFF_PNG; // island enum // gen:2e5417e2c840
pub const D3DXIFF_PPM: _D3DXIMAGE_FILEFORMAT = _D3DXIMAGE_FILEFORMAT_D3DXIFF_PPM; // island enum // gen:81608e952028
pub const D3DXIFF_TGA: _D3DXIMAGE_FILEFORMAT = _D3DXIMAGE_FILEFORMAT_D3DXIFF_TGA; // island enum // gen:bdc0316a6ff1
pub const D3DXINC_LOCAL: _D3DXINCLUDE_TYPE = _D3DXINCLUDE_TYPE_D3DXINC_LOCAL; // island enum // gen:cadc2ea65d3f
pub const D3DXMESHOPT_ATTRSORT: _D3DXMESHOPT = _D3DXMESHOPT_D3DXMESHOPT_ATTRSORT; // island enum // gen:d796465c5ec9
pub const D3DXMESHOPT_COMPACT: _D3DXMESHOPT = _D3DXMESHOPT_D3DXMESHOPT_COMPACT; // island enum // gen:b05fc04638b6
pub const D3DXMESHOPT_DONOTSPLIT: _D3DXMESHOPT = _D3DXMESHOPT_D3DXMESHOPT_DONOTSPLIT; // island enum // gen:dfbfaf2a81ab
pub const D3DXMESHOPT_IGNOREVERTS: _D3DXMESHOPT = _D3DXMESHOPT_D3DXMESHOPT_IGNOREVERTS; // island enum // gen:0f23a8d7dc51
pub const D3DXMESHOPT_STRIPREORDER: _D3DXMESHOPT = _D3DXMESHOPT_D3DXMESHOPT_STRIPREORDER; // island enum // gen:418559bd6eb6
pub const D3DXMESHOPT_VERTEXCACHE: _D3DXMESHOPT = _D3DXMESHOPT_D3DXMESHOPT_VERTEXCACHE; // island enum // gen:5eb1ab3c39ef
pub const D3DXMESHTYPE_MESH: _D3DXMESHDATATYPE = _D3DXMESHDATATYPE_D3DXMESHTYPE_MESH; // island enum // gen:56392ed19c99
pub const D3DXMESH_32BIT: _D3DXMESH = _D3DXMESH_D3DXMESH_32BIT; // island enum // gen:7a2e70c88c72
pub const D3DXMESH_DONOTCLIP: _D3DXMESH = _D3DXMESH_D3DXMESH_DONOTCLIP; // island enum // gen:db9aee4d5d02
pub const D3DXMESH_IB_DYNAMIC: _D3DXMESH = _D3DXMESH_D3DXMESH_IB_DYNAMIC; // island enum // gen:99785f4851de
pub const D3DXMESH_IB_MANAGED: _D3DXMESH = _D3DXMESH_D3DXMESH_IB_MANAGED; // island enum // gen:caa10fe6fbdf
pub const D3DXMESH_IB_SOFTWAREPROCESSING: _D3DXMESH = _D3DXMESH_D3DXMESH_IB_SOFTWAREPROCESSING; // island enum // gen:064a507a2273
pub const D3DXMESH_IB_SYSTEMMEM: _D3DXMESH = _D3DXMESH_D3DXMESH_IB_SYSTEMMEM; // island enum // gen:67d26cc09332
pub const D3DXMESH_IB_WRITEONLY: _D3DXMESH = _D3DXMESH_D3DXMESH_IB_WRITEONLY; // island enum // gen:d2310c6f5a31
pub const D3DXMESH_MANAGED: _D3DXMESH = _D3DXMESH_D3DXMESH_MANAGED; // island enum // gen:973790f069a5
pub const D3DXMESH_NPATCHES: _D3DXMESH = _D3DXMESH_D3DXMESH_NPATCHES; // island enum // gen:ad7ba1e72c69
pub const D3DXMESH_POINTS: _D3DXMESH = _D3DXMESH_D3DXMESH_POINTS; // island enum // gen:17bbcf708b9a
pub const D3DXMESH_RTPATCHES: _D3DXMESH = _D3DXMESH_D3DXMESH_RTPATCHES; // island enum // gen:04333dad4aa0
pub const D3DXMESH_USEHWONLY: _D3DXMESH = _D3DXMESH_D3DXMESH_USEHWONLY; // island enum // gen:61a5532415d2
pub const D3DXMESH_VB_DYNAMIC: _D3DXMESH = _D3DXMESH_D3DXMESH_VB_DYNAMIC; // island enum // gen:e8bf3782f456
pub const D3DXMESH_VB_MANAGED: _D3DXMESH = _D3DXMESH_D3DXMESH_VB_MANAGED; // island enum // gen:175351867285
pub const D3DXMESH_VB_SHARE: _D3DXMESH = _D3DXMESH_D3DXMESH_VB_SHARE; // island enum // gen:6eb9c7eead46
pub const D3DXMESH_VB_SOFTWAREPROCESSING: _D3DXMESH = _D3DXMESH_D3DXMESH_VB_SOFTWAREPROCESSING; // island enum // gen:7f673e8af233
pub const D3DXMESH_VB_SYSTEMMEM: _D3DXMESH = _D3DXMESH_D3DXMESH_VB_SYSTEMMEM; // island enum // gen:565ecb05ed44
pub const D3DXMESH_VB_WRITEONLY: _D3DXMESH = _D3DXMESH_D3DXMESH_VB_WRITEONLY; // island enum // gen:95948436191c
pub const D3DXPC_FORCE_DWORD: D3DXPARAMETER_CLASS = D3DXPARAMETER_CLASS_D3DXPC_FORCE_DWORD; // island enum // gen:1a4291396fe9
pub const D3DXPC_MATRIX_COLUMNS: D3DXPARAMETER_CLASS = D3DXPARAMETER_CLASS_D3DXPC_MATRIX_COLUMNS; // island enum // gen:8b806804b070
pub const D3DXPC_MATRIX_ROWS: D3DXPARAMETER_CLASS = D3DXPARAMETER_CLASS_D3DXPC_MATRIX_ROWS; // island enum // gen:67efaf06072a
pub const D3DXPC_OBJECT: D3DXPARAMETER_CLASS = D3DXPARAMETER_CLASS_D3DXPC_OBJECT; // island enum // gen:d1304eacdd2f
pub const D3DXPC_SCALAR: D3DXPARAMETER_CLASS = D3DXPARAMETER_CLASS_D3DXPC_SCALAR; // island enum // gen:86d82e47fd61
pub const D3DXPC_STRUCT: D3DXPARAMETER_CLASS = D3DXPARAMETER_CLASS_D3DXPC_STRUCT; // island enum // gen:d4467801a234
pub const D3DXPC_VECTOR: D3DXPARAMETER_CLASS = D3DXPARAMETER_CLASS_D3DXPC_VECTOR; // island enum // gen:aaa03476a706
pub const D3DXPT_BOOL: D3DXPARAMETER_TYPE = D3DXPARAMETER_TYPE_D3DXPT_BOOL; // island enum // gen:e15cade44343
pub const D3DXPT_FLOAT: D3DXPARAMETER_TYPE = D3DXPARAMETER_TYPE_D3DXPT_FLOAT; // island enum // gen:ba3c11447cf6
pub const D3DXPT_INT: D3DXPARAMETER_TYPE = D3DXPARAMETER_TYPE_D3DXPT_INT; // island enum // gen:39dfddd626fd
pub const D3DXPT_PIXELFRAGMENT: D3DXPARAMETER_TYPE = D3DXPARAMETER_TYPE_D3DXPT_PIXELFRAGMENT; // island enum // gen:26dcd2888b9d
pub const D3DXPT_PIXELSHADER: D3DXPARAMETER_TYPE = D3DXPARAMETER_TYPE_D3DXPT_PIXELSHADER; // island enum // gen:ec4869e1fc71
pub const D3DXPT_SAMPLER1D: D3DXPARAMETER_TYPE = D3DXPARAMETER_TYPE_D3DXPT_SAMPLER1D; // island enum // gen:308c43969e5c
pub const D3DXPT_SAMPLER2D: D3DXPARAMETER_TYPE = D3DXPARAMETER_TYPE_D3DXPT_SAMPLER2D; // island enum // gen:f7e170ebc7fc
pub const D3DXPT_SAMPLER3D: D3DXPARAMETER_TYPE = D3DXPARAMETER_TYPE_D3DXPT_SAMPLER3D; // island enum // gen:8887ddbc1502
pub const D3DXPT_SAMPLER: D3DXPARAMETER_TYPE = D3DXPARAMETER_TYPE_D3DXPT_SAMPLER; // island enum // gen:9f2d6e24b7ce
pub const D3DXPT_SAMPLERCUBE: D3DXPARAMETER_TYPE = D3DXPARAMETER_TYPE_D3DXPT_SAMPLERCUBE; // island enum // gen:34dd099369c8
pub const D3DXPT_STRING: D3DXPARAMETER_TYPE = D3DXPARAMETER_TYPE_D3DXPT_STRING; // island enum // gen:c98c2d51ad42
pub const D3DXPT_TEXTURE1D: D3DXPARAMETER_TYPE = D3DXPARAMETER_TYPE_D3DXPT_TEXTURE1D; // island enum // gen:9b30ee51c645
pub const D3DXPT_TEXTURE2D: D3DXPARAMETER_TYPE = D3DXPARAMETER_TYPE_D3DXPT_TEXTURE2D; // island enum // gen:8ffc6472c2c1
pub const D3DXPT_TEXTURE3D: D3DXPARAMETER_TYPE = D3DXPARAMETER_TYPE_D3DXPT_TEXTURE3D; // island enum // gen:b60346d00e8c
pub const D3DXPT_TEXTURE: D3DXPARAMETER_TYPE = D3DXPARAMETER_TYPE_D3DXPT_TEXTURE; // island enum // gen:a766ea89ec8a
pub const D3DXPT_TEXTURECUBE: D3DXPARAMETER_TYPE = D3DXPARAMETER_TYPE_D3DXPT_TEXTURECUBE; // island enum // gen:0c3eb3152f24
pub const D3DXPT_UNSUPPORTED: D3DXPARAMETER_TYPE = D3DXPARAMETER_TYPE_D3DXPT_UNSUPPORTED; // island enum // gen:3f721b2cc650
pub const D3DXPT_VERTEXFRAGMENT: D3DXPARAMETER_TYPE = D3DXPARAMETER_TYPE_D3DXPT_VERTEXFRAGMENT; // island enum // gen:61033e629ff5
pub const D3DXPT_VERTEXSHADER: D3DXPARAMETER_TYPE = D3DXPARAMETER_TYPE_D3DXPT_VERTEXSHADER; // island enum // gen:83d4af415924
pub const D3DXPT_VOID: D3DXPARAMETER_TYPE = D3DXPARAMETER_TYPE_D3DXPT_VOID; // island enum // gen:14d396bdb7c3
pub const D3DXRS_BOOL: _D3DXREGISTER_SET = _D3DXREGISTER_SET_D3DXRS_BOOL; // island enum // gen:6879e9670646
pub const D3DXRS_FLOAT4: _D3DXREGISTER_SET = _D3DXREGISTER_SET_D3DXRS_FLOAT4; // island enum // gen:0d93c7dccd47
pub const D3DXRS_INT4: _D3DXREGISTER_SET = _D3DXREGISTER_SET_D3DXRS_INT4; // island enum // gen:dd9591728f16
pub const D3DXRS_SAMPLER: _D3DXREGISTER_SET = _D3DXREGISTER_SET_D3DXRS_SAMPLER; // island enum // gen:958b9a239627
pub const D3DXTANGENT_CALCULATE_NORMALS: _D3DXTANGENT = _D3DXTANGENT_D3DXTANGENT_CALCULATE_NORMALS; // island enum // gen:84bd68a16939
pub const D3DXTANGENT_GENERATE_IN_PLACE: _D3DXTANGENT = _D3DXTANGENT_D3DXTANGENT_GENERATE_IN_PLACE; // island enum // gen:db6b28bb1e26
pub const D3DXTANGENT_WEIGHT_BY_AREA: _D3DXTANGENT = _D3DXTANGENT_D3DXTANGENT_WEIGHT_BY_AREA; // island enum // gen:00a542396a72
pub const D3DXTANGENT_WEIGHT_EQUAL: _D3DXTANGENT = _D3DXTANGENT_D3DXTANGENT_WEIGHT_EQUAL; // island enum // gen:ec27485376ac
pub const D3DXWELDEPSILONS_DONOTREMOVEVERTICES: _D3DXWELDEPSILONSFLAGS = _D3DXWELDEPSILONSFLAGS_D3DXWELDEPSILONS_DONOTREMOVEVERTICES; // island enum // gen:2ee7065dfd8b
pub const D3DXWELDEPSILONS_DONOTSPLIT: _D3DXWELDEPSILONSFLAGS = _D3DXWELDEPSILONSFLAGS_D3DXWELDEPSILONS_DONOTSPLIT; // island enum // gen:9efb5fb2b0cf
pub const D3DXWELDEPSILONS_WELDALL: _D3DXWELDEPSILONSFLAGS = _D3DXWELDEPSILONSFLAGS_D3DXWELDEPSILONS_WELDALL; // island enum // gen:e1d12dbdc6b7
pub const D3DXWELDEPSILONS_WELDPARTIALMATCHES: _D3DXWELDEPSILONSFLAGS = _D3DXWELDEPSILONSFLAGS_D3DXWELDEPSILONS_WELDPARTIALMATCHES; // island enum // gen:a94840c02d94
pub const D3DX_IMAGE_FILE_FORMAT_BMP: d3dx_image_file_format = d3dx_image_file_format_D3DX_IMAGE_FILE_FORMAT_BMP; // island enum // gen:a1ef7dfdd796
pub const D3DX_IMAGE_FILE_FORMAT_DDS: d3dx_image_file_format = d3dx_image_file_format_D3DX_IMAGE_FILE_FORMAT_DDS; // island enum // gen:7c1d3e21ccea
pub const D3DX_IMAGE_FILE_FORMAT_DDS_DXT10: d3dx_image_file_format = d3dx_image_file_format_D3DX_IMAGE_FILE_FORMAT_DDS_DXT10; // island enum // gen:3702a6bfe594
pub const D3DX_IMAGE_FILE_FORMAT_DIB: d3dx_image_file_format = d3dx_image_file_format_D3DX_IMAGE_FILE_FORMAT_DIB; // island enum // gen:a3a1d1fcb3b1
pub const D3DX_IMAGE_FILE_FORMAT_FORCE_DWORD: d3dx_image_file_format = d3dx_image_file_format_D3DX_IMAGE_FILE_FORMAT_FORCE_DWORD; // island enum // gen:b0c249b45f81
pub const D3DX_IMAGE_FILE_FORMAT_GIF: d3dx_image_file_format = d3dx_image_file_format_D3DX_IMAGE_FILE_FORMAT_GIF; // island enum // gen:f4cfc48243dc
pub const D3DX_IMAGE_FILE_FORMAT_HDR: d3dx_image_file_format = d3dx_image_file_format_D3DX_IMAGE_FILE_FORMAT_HDR; // island enum // gen:e825466a3744
pub const D3DX_IMAGE_FILE_FORMAT_JPG: d3dx_image_file_format = d3dx_image_file_format_D3DX_IMAGE_FILE_FORMAT_JPG; // island enum // gen:80c3d3f0b830
pub const D3DX_IMAGE_FILE_FORMAT_PFM: d3dx_image_file_format = d3dx_image_file_format_D3DX_IMAGE_FILE_FORMAT_PFM; // island enum // gen:8944227044c6
pub const D3DX_IMAGE_FILE_FORMAT_PNG: d3dx_image_file_format = d3dx_image_file_format_D3DX_IMAGE_FILE_FORMAT_PNG; // island enum // gen:64a54010db92
pub const D3DX_IMAGE_FILE_FORMAT_PPM: d3dx_image_file_format = d3dx_image_file_format_D3DX_IMAGE_FILE_FORMAT_PPM; // island enum // gen:076a5c58910a
pub const D3DX_IMAGE_FILE_FORMAT_TGA: d3dx_image_file_format = d3dx_image_file_format_D3DX_IMAGE_FILE_FORMAT_TGA; // island enum // gen:6b3685f29343
pub const D3DX_IMAGE_FILE_FORMAT_TIFF: d3dx_image_file_format = d3dx_image_file_format_D3DX_IMAGE_FILE_FORMAT_TIFF; // island enum // gen:29355a261e7f
pub const D3DX_IMAGE_FILE_FORMAT_WMP: d3dx_image_file_format = d3dx_image_file_format_D3DX_IMAGE_FILE_FORMAT_WMP; // island enum // gen:9e573b2a14f9
pub const D3DX_PIXEL_FORMAT_A8_UNORM: d3dx_pixel_format_id = d3dx_pixel_format_id_D3DX_PIXEL_FORMAT_A8_UNORM; // island enum // gen:3caa8b0806ad
pub const D3DX_PIXEL_FORMAT_B10G10R10A2_UNORM: d3dx_pixel_format_id = d3dx_pixel_format_id_D3DX_PIXEL_FORMAT_B10G10R10A2_UNORM; // island enum // gen:f083967ed939
pub const D3DX_PIXEL_FORMAT_B2G3R3A8_UNORM: d3dx_pixel_format_id = d3dx_pixel_format_id_D3DX_PIXEL_FORMAT_B2G3R3A8_UNORM; // island enum // gen:4038cc7fe6a0
pub const D3DX_PIXEL_FORMAT_B2G3R3_UNORM: d3dx_pixel_format_id = d3dx_pixel_format_id_D3DX_PIXEL_FORMAT_B2G3R3_UNORM; // island enum // gen:38d601ab31bf
pub const D3DX_PIXEL_FORMAT_B4G4R4A4_UNORM: d3dx_pixel_format_id = d3dx_pixel_format_id_D3DX_PIXEL_FORMAT_B4G4R4A4_UNORM; // island enum // gen:0910842ef437
pub const D3DX_PIXEL_FORMAT_B4G4R4X4_UNORM: d3dx_pixel_format_id = d3dx_pixel_format_id_D3DX_PIXEL_FORMAT_B4G4R4X4_UNORM; // island enum // gen:784846784a3a
pub const D3DX_PIXEL_FORMAT_B5G5R5A1_UNORM: d3dx_pixel_format_id = d3dx_pixel_format_id_D3DX_PIXEL_FORMAT_B5G5R5A1_UNORM; // island enum // gen:3cfaf3ba6898
pub const D3DX_PIXEL_FORMAT_B5G5R5X1_UNORM: d3dx_pixel_format_id = d3dx_pixel_format_id_D3DX_PIXEL_FORMAT_B5G5R5X1_UNORM; // island enum // gen:4fb82eb01f4b
pub const D3DX_PIXEL_FORMAT_B5G6R5_UNORM: d3dx_pixel_format_id = d3dx_pixel_format_id_D3DX_PIXEL_FORMAT_B5G6R5_UNORM; // island enum // gen:ff0a53c6601f
pub const D3DX_PIXEL_FORMAT_B8G8R8A8_UNORM: d3dx_pixel_format_id = d3dx_pixel_format_id_D3DX_PIXEL_FORMAT_B8G8R8A8_UNORM; // island enum // gen:3384cb27501f
pub const D3DX_PIXEL_FORMAT_B8G8R8X8_UNORM: d3dx_pixel_format_id = d3dx_pixel_format_id_D3DX_PIXEL_FORMAT_B8G8R8X8_UNORM; // island enum // gen:0caa7f9861b3
pub const D3DX_PIXEL_FORMAT_B8G8R8_UNORM: d3dx_pixel_format_id = d3dx_pixel_format_id_D3DX_PIXEL_FORMAT_B8G8R8_UNORM; // island enum // gen:de5bed614559
pub const D3DX_PIXEL_FORMAT_BC4_SNORM: d3dx_pixel_format_id = d3dx_pixel_format_id_D3DX_PIXEL_FORMAT_BC4_SNORM; // island enum // gen:8c8f1f78e769
pub const D3DX_PIXEL_FORMAT_BC4_UNORM: d3dx_pixel_format_id = d3dx_pixel_format_id_D3DX_PIXEL_FORMAT_BC4_UNORM; // island enum // gen:4729ea2fadd5
pub const D3DX_PIXEL_FORMAT_BC5_SNORM: d3dx_pixel_format_id = d3dx_pixel_format_id_D3DX_PIXEL_FORMAT_BC5_SNORM; // island enum // gen:e4a977443a2c
pub const D3DX_PIXEL_FORMAT_BC5_UNORM: d3dx_pixel_format_id = d3dx_pixel_format_id_D3DX_PIXEL_FORMAT_BC5_UNORM; // island enum // gen:7803bcdc1546
pub const D3DX_PIXEL_FORMAT_COUNT: d3dx_pixel_format_id = d3dx_pixel_format_id_D3DX_PIXEL_FORMAT_COUNT; // island enum // gen:73e66da94b6d
pub const D3DX_PIXEL_FORMAT_DXT1_UNORM: d3dx_pixel_format_id = d3dx_pixel_format_id_D3DX_PIXEL_FORMAT_DXT1_UNORM; // island enum // gen:d69f1e8b84bf
pub const D3DX_PIXEL_FORMAT_DXT2_UNORM: d3dx_pixel_format_id = d3dx_pixel_format_id_D3DX_PIXEL_FORMAT_DXT2_UNORM; // island enum // gen:40a892880b5e
pub const D3DX_PIXEL_FORMAT_DXT3_UNORM: d3dx_pixel_format_id = d3dx_pixel_format_id_D3DX_PIXEL_FORMAT_DXT3_UNORM; // island enum // gen:a7b6500276e9
pub const D3DX_PIXEL_FORMAT_DXT4_UNORM: d3dx_pixel_format_id = d3dx_pixel_format_id_D3DX_PIXEL_FORMAT_DXT4_UNORM; // island enum // gen:6f58858feac3
pub const D3DX_PIXEL_FORMAT_DXT5_UNORM: d3dx_pixel_format_id = d3dx_pixel_format_id_D3DX_PIXEL_FORMAT_DXT5_UNORM; // island enum // gen:64a449f3b54e
pub const D3DX_PIXEL_FORMAT_G8R8_G8B8_UNORM: d3dx_pixel_format_id = d3dx_pixel_format_id_D3DX_PIXEL_FORMAT_G8R8_G8B8_UNORM; // island enum // gen:2a79a68cc5e9
pub const D3DX_PIXEL_FORMAT_L16_UNORM: d3dx_pixel_format_id = d3dx_pixel_format_id_D3DX_PIXEL_FORMAT_L16_UNORM; // island enum // gen:039525ba886b
pub const D3DX_PIXEL_FORMAT_L4A4_UNORM: d3dx_pixel_format_id = d3dx_pixel_format_id_D3DX_PIXEL_FORMAT_L4A4_UNORM; // island enum // gen:f469ed5eda0b
pub const D3DX_PIXEL_FORMAT_L8A8_UNORM: d3dx_pixel_format_id = d3dx_pixel_format_id_D3DX_PIXEL_FORMAT_L8A8_UNORM; // island enum // gen:d4becf77267a
pub const D3DX_PIXEL_FORMAT_L8_UNORM: d3dx_pixel_format_id = d3dx_pixel_format_id_D3DX_PIXEL_FORMAT_L8_UNORM; // island enum // gen:679f7768b40d
pub const D3DX_PIXEL_FORMAT_P1_UINT: d3dx_pixel_format_id = d3dx_pixel_format_id_D3DX_PIXEL_FORMAT_P1_UINT; // island enum // gen:0b4297cb554d
pub const D3DX_PIXEL_FORMAT_P2_UINT: d3dx_pixel_format_id = d3dx_pixel_format_id_D3DX_PIXEL_FORMAT_P2_UINT; // island enum // gen:eba9e51dc213
pub const D3DX_PIXEL_FORMAT_P4_UINT: d3dx_pixel_format_id = d3dx_pixel_format_id_D3DX_PIXEL_FORMAT_P4_UINT; // island enum // gen:0c75c9b54059
pub const D3DX_PIXEL_FORMAT_P8_UINT: d3dx_pixel_format_id = d3dx_pixel_format_id_D3DX_PIXEL_FORMAT_P8_UINT; // island enum // gen:c9e54ad281df
pub const D3DX_PIXEL_FORMAT_P8_UINT_A8_UNORM: d3dx_pixel_format_id = d3dx_pixel_format_id_D3DX_PIXEL_FORMAT_P8_UINT_A8_UNORM; // island enum // gen:8879792401b4
pub const D3DX_PIXEL_FORMAT_R10G10B10A2_UNORM: d3dx_pixel_format_id = d3dx_pixel_format_id_D3DX_PIXEL_FORMAT_R10G10B10A2_UNORM; // island enum // gen:edcbc936263c
pub const D3DX_PIXEL_FORMAT_R16G16B16A16_FLOAT: d3dx_pixel_format_id = d3dx_pixel_format_id_D3DX_PIXEL_FORMAT_R16G16B16A16_FLOAT; // island enum // gen:5febd4a9050d
pub const D3DX_PIXEL_FORMAT_R16G16B16A16_UNORM: d3dx_pixel_format_id = d3dx_pixel_format_id_D3DX_PIXEL_FORMAT_R16G16B16A16_UNORM; // island enum // gen:cbb8b00a6be1
pub const D3DX_PIXEL_FORMAT_R16G16B16_UNORM: d3dx_pixel_format_id = d3dx_pixel_format_id_D3DX_PIXEL_FORMAT_R16G16B16_UNORM; // island enum // gen:07558dd34205
pub const D3DX_PIXEL_FORMAT_R16G16_FLOAT: d3dx_pixel_format_id = d3dx_pixel_format_id_D3DX_PIXEL_FORMAT_R16G16_FLOAT; // island enum // gen:b52ff9ed0601
pub const D3DX_PIXEL_FORMAT_R16G16_UNORM: d3dx_pixel_format_id = d3dx_pixel_format_id_D3DX_PIXEL_FORMAT_R16G16_UNORM; // island enum // gen:3a2e9f0b82dd
pub const D3DX_PIXEL_FORMAT_R16_FLOAT: d3dx_pixel_format_id = d3dx_pixel_format_id_D3DX_PIXEL_FORMAT_R16_FLOAT; // island enum // gen:14621c0d63a5
pub const D3DX_PIXEL_FORMAT_R16_UNORM: d3dx_pixel_format_id = d3dx_pixel_format_id_D3DX_PIXEL_FORMAT_R16_UNORM; // island enum // gen:3d9736037e28
pub const D3DX_PIXEL_FORMAT_R32G32B32A32_FLOAT: d3dx_pixel_format_id = d3dx_pixel_format_id_D3DX_PIXEL_FORMAT_R32G32B32A32_FLOAT; // island enum // gen:78de94f09b59
pub const D3DX_PIXEL_FORMAT_R32G32B32_FLOAT: d3dx_pixel_format_id = d3dx_pixel_format_id_D3DX_PIXEL_FORMAT_R32G32B32_FLOAT; // island enum // gen:a10c7ebf1d6c
pub const D3DX_PIXEL_FORMAT_R32G32_FLOAT: d3dx_pixel_format_id = d3dx_pixel_format_id_D3DX_PIXEL_FORMAT_R32G32_FLOAT; // island enum // gen:75ce78858249
pub const D3DX_PIXEL_FORMAT_R32_FLOAT: d3dx_pixel_format_id = d3dx_pixel_format_id_D3DX_PIXEL_FORMAT_R32_FLOAT; // island enum // gen:fdf38a4170b0
pub const D3DX_PIXEL_FORMAT_R8G8B8A8_UNORM: d3dx_pixel_format_id = d3dx_pixel_format_id_D3DX_PIXEL_FORMAT_R8G8B8A8_UNORM; // island enum // gen:a69a7f6a4b0c
pub const D3DX_PIXEL_FORMAT_R8G8B8X8_UNORM: d3dx_pixel_format_id = d3dx_pixel_format_id_D3DX_PIXEL_FORMAT_R8G8B8X8_UNORM; // island enum // gen:64613245bf45
pub const D3DX_PIXEL_FORMAT_R8G8_B8G8_UNORM: d3dx_pixel_format_id = d3dx_pixel_format_id_D3DX_PIXEL_FORMAT_R8G8_B8G8_UNORM; // island enum // gen:600c0d72fb59
pub const D3DX_PIXEL_FORMAT_R8G8_UNORM: d3dx_pixel_format_id = d3dx_pixel_format_id_D3DX_PIXEL_FORMAT_R8G8_UNORM; // island enum // gen:698bf008ca8a
pub const D3DX_PIXEL_FORMAT_R8_SNORM: d3dx_pixel_format_id = d3dx_pixel_format_id_D3DX_PIXEL_FORMAT_R8_SNORM; // island enum // gen:854cca9e75f2
pub const D3DX_PIXEL_FORMAT_R8_UNORM: d3dx_pixel_format_id = d3dx_pixel_format_id_D3DX_PIXEL_FORMAT_R8_UNORM; // island enum // gen:cdbc643e1b77
pub const D3DX_PIXEL_FORMAT_U10V10W10_SNORM_A2_UNORM: d3dx_pixel_format_id = d3dx_pixel_format_id_D3DX_PIXEL_FORMAT_U10V10W10_SNORM_A2_UNORM; // island enum // gen:ba07c7026d83
pub const D3DX_PIXEL_FORMAT_U16V16W16Q16_SNORM: d3dx_pixel_format_id = d3dx_pixel_format_id_D3DX_PIXEL_FORMAT_U16V16W16Q16_SNORM; // island enum // gen:5738cd5bf95c
pub const D3DX_PIXEL_FORMAT_U16V16_SNORM: d3dx_pixel_format_id = d3dx_pixel_format_id_D3DX_PIXEL_FORMAT_U16V16_SNORM; // island enum // gen:2bda74594d21
pub const D3DX_PIXEL_FORMAT_U8V8W8Q8_SNORM: d3dx_pixel_format_id = d3dx_pixel_format_id_D3DX_PIXEL_FORMAT_U8V8W8Q8_SNORM; // island enum // gen:d606eca5aab2
pub const D3DX_PIXEL_FORMAT_U8V8_SNORM: d3dx_pixel_format_id = d3dx_pixel_format_id_D3DX_PIXEL_FORMAT_U8V8_SNORM; // island enum // gen:4a069dacf63d
pub const D3DX_PIXEL_FORMAT_U8V8_SNORM_Cx: d3dx_pixel_format_id = d3dx_pixel_format_id_D3DX_PIXEL_FORMAT_U8V8_SNORM_Cx; // island enum // gen:1b39e3595cad
pub const D3DX_PIXEL_FORMAT_U8V8_SNORM_L8X8_UNORM: d3dx_pixel_format_id = d3dx_pixel_format_id_D3DX_PIXEL_FORMAT_U8V8_SNORM_L8X8_UNORM; // island enum // gen:739e1fd7befb
pub const D3DX_PIXEL_FORMAT_UYVY: d3dx_pixel_format_id = d3dx_pixel_format_id_D3DX_PIXEL_FORMAT_UYVY; // island enum // gen:f7572b6715cf
pub const D3DX_PIXEL_FORMAT_YUY2: d3dx_pixel_format_id = d3dx_pixel_format_id_D3DX_PIXEL_FORMAT_YUY2; // island enum // gen:753a521c8251
pub const D3DX_RESOURCE_TYPE_COUNT: d3dx_resource_type = d3dx_resource_type_D3DX_RESOURCE_TYPE_COUNT; // island enum // gen:f65c4d23926e
pub const D3DX_RESOURCE_TYPE_CUBE_TEXTURE: d3dx_resource_type = d3dx_resource_type_D3DX_RESOURCE_TYPE_CUBE_TEXTURE; // island enum // gen:c2f89c746c80
pub const D3DX_RESOURCE_TYPE_TEXTURE_1D: d3dx_resource_type = d3dx_resource_type_D3DX_RESOURCE_TYPE_TEXTURE_1D; // island enum // gen:7c039015cafd
pub const D3DX_RESOURCE_TYPE_TEXTURE_2D: d3dx_resource_type = d3dx_resource_type_D3DX_RESOURCE_TYPE_TEXTURE_2D; // island enum // gen:dde2b818072b
pub const D3DX_RESOURCE_TYPE_TEXTURE_3D: d3dx_resource_type = d3dx_resource_type_D3DX_RESOURCE_TYPE_TEXTURE_3D; // island enum // gen:f9bf0af25c87
pub const D3DX_RESOURCE_TYPE_UNKNOWN: d3dx_resource_type = d3dx_resource_type_D3DX_RESOURCE_TYPE_UNKNOWN; // island enum // gen:898c4cce44d5
pub const DXFILELOAD_FROMFILE: i32 = 0; // d3drm-rust/src/prelude.rs // gen:33b599192699
pub const DXFILELOAD_FROMMEMORY: i32 = 2; // d3drm-rust/src/prelude.rs // gen:51ec2a1187af
pub const DXGI_FORMAT_A8_UNORM: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_A8_UNORM; // island enum // gen:76ab0d3ab708
pub const DXGI_FORMAT_B4G4R4A4_UNORM: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_B4G4R4A4_UNORM; // island enum // gen:e0c6361c021a
pub const DXGI_FORMAT_B5G5R5A1_UNORM: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_B5G5R5A1_UNORM; // island enum // gen:28d67349ce86
pub const DXGI_FORMAT_B5G6R5_UNORM: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_B5G6R5_UNORM; // island enum // gen:5383ac36dce6
pub const DXGI_FORMAT_B8G8R8A8_UNORM: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_B8G8R8A8_UNORM; // island enum // gen:2beabb44bdbc
pub const DXGI_FORMAT_B8G8R8X8_UNORM: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_B8G8R8X8_UNORM; // island enum // gen:4c7cf097c855
pub const DXGI_FORMAT_BC1_UNORM: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_BC1_UNORM; // island enum // gen:88ae5ad361a1
pub const DXGI_FORMAT_BC2_UNORM: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_BC2_UNORM; // island enum // gen:31dd545fa9bb
pub const DXGI_FORMAT_BC3_UNORM: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_BC3_UNORM; // island enum // gen:d0e86c08be39
pub const DXGI_FORMAT_BC4_SNORM: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_BC4_SNORM; // island enum // gen:b680d9bc9b8b
pub const DXGI_FORMAT_BC4_UNORM: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_BC4_UNORM; // island enum // gen:5a6a6c80f3c6
pub const DXGI_FORMAT_BC5_SNORM: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_BC5_SNORM; // island enum // gen:cbd4c962474b
pub const DXGI_FORMAT_BC5_UNORM: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_BC5_UNORM; // island enum // gen:39225347885e
pub const DXGI_FORMAT_G8R8_G8B8_UNORM: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_G8R8_G8B8_UNORM; // island enum // gen:93be4ccc2df4
pub const DXGI_FORMAT_R10G10B10A2_UNORM: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R10G10B10A2_UNORM; // island enum // gen:f3972066f476
pub const DXGI_FORMAT_R16G16B16A16_FLOAT: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R16G16B16A16_FLOAT; // island enum // gen:955be2699b8b
pub const DXGI_FORMAT_R16G16B16A16_SNORM: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R16G16B16A16_SNORM; // island enum // gen:601f2bd87e2f
pub const DXGI_FORMAT_R16G16B16A16_UNORM: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R16G16B16A16_UNORM; // island enum // gen:0601e3565d3c
pub const DXGI_FORMAT_R16G16_FLOAT: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R16G16_FLOAT; // island enum // gen:2673ab3e8202
pub const DXGI_FORMAT_R16G16_SNORM: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R16G16_SNORM; // island enum // gen:5af539266a05
pub const DXGI_FORMAT_R16G16_UNORM: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R16G16_UNORM; // island enum // gen:d0bc91ca9752
pub const DXGI_FORMAT_R16_FLOAT: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R16_FLOAT; // island enum // gen:ffe41408d52f
pub const DXGI_FORMAT_R16_UNORM: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R16_UNORM; // island enum // gen:053291bfdd28
pub const DXGI_FORMAT_R32G32B32A32_FLOAT: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R32G32B32A32_FLOAT; // island enum // gen:80f621e9b8b9
pub const DXGI_FORMAT_R32G32B32_FLOAT: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R32G32B32_FLOAT; // island enum // gen:5df5b7bc98ab
pub const DXGI_FORMAT_R32G32_FLOAT: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R32G32_FLOAT; // island enum // gen:f3391434b148
pub const DXGI_FORMAT_R32_FLOAT: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R32_FLOAT; // island enum // gen:6648fabaf9bb
pub const DXGI_FORMAT_R8G8B8A8_SNORM: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R8G8B8A8_SNORM; // island enum // gen:eda81161ba6e
pub const DXGI_FORMAT_R8G8B8A8_UNORM: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R8G8B8A8_UNORM; // island enum // gen:d60f3014d020
pub const DXGI_FORMAT_R8G8_B8G8_UNORM: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R8G8_B8G8_UNORM; // island enum // gen:127bda5d7352
pub const DXGI_FORMAT_R8G8_SNORM: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R8G8_SNORM; // island enum // gen:b59c29a4907f
pub const DXGI_FORMAT_R8G8_UNORM: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R8G8_UNORM; // island enum // gen:1b191ed9f2b6
pub const DXGI_FORMAT_R8_SNORM: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R8_SNORM; // island enum // gen:398c1c3f910a
pub const DXGI_FORMAT_R8_UNORM: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R8_UNORM; // island enum // gen:4be4df6ca817
pub const FMT_FLAG_DXGI: format_flag = format_flag_FMT_FLAG_DXGI; // island enum // gen:6c46fa5d3940
pub const FMT_FLAG_DXT: format_flag = format_flag_FMT_FLAG_DXT; // island enum // gen:0dd43b7d2432
pub const FMT_FLAG_INTERNAL: format_flag = format_flag_FMT_FLAG_INTERNAL; // island enum // gen:b0285790696a
pub const FMT_FLAG_PACKED: format_flag = format_flag_FMT_FLAG_PACKED; // island enum // gen:5f4115a7a32f
pub const FMT_FLAG_PM_ALPHA: format_flag = format_flag_FMT_FLAG_PM_ALPHA; // island enum // gen:6c80d5d3279b
pub const MAX_FVF_DECL_SIZE: _MAX_FVF_DECL_SIZE = _MAX_FVF_DECL_SIZE_MAX_FVF_DECL_SIZE; // island enum // gen:5a3eb2f5cec4
pub const PRES_REGTAB_CONST: pres_reg_tables = pres_reg_tables_PRES_REGTAB_CONST; // island enum // gen:c3317704d50a
pub const PRES_REGTAB_COUNT: pres_reg_tables = pres_reg_tables_PRES_REGTAB_COUNT; // island enum // gen:46c93d3f0637
pub const PRES_REGTAB_FIRST_SHADER: pres_reg_tables = pres_reg_tables_PRES_REGTAB_FIRST_SHADER; // island enum // gen:4dafdfb19154
pub const PRES_REGTAB_IMMED: pres_reg_tables = pres_reg_tables_PRES_REGTAB_IMMED; // island enum // gen:23919f484836
pub const PRES_REGTAB_INPUT: pres_reg_tables = pres_reg_tables_PRES_REGTAB_INPUT; // island enum // gen:6994a06b145d
pub const PRES_REGTAB_OBCONST: pres_reg_tables = pres_reg_tables_PRES_REGTAB_OBCONST; // island enum // gen:babc19d5deb1
pub const PRES_REGTAB_OCONST: pres_reg_tables = pres_reg_tables_PRES_REGTAB_OCONST; // island enum // gen:b543f34c00a1
pub const PRES_REGTAB_OICONST: pres_reg_tables = pres_reg_tables_PRES_REGTAB_OICONST; // island enum // gen:cfb086891c71
pub const PRES_REGTAB_TEMP: pres_reg_tables = pres_reg_tables_PRES_REGTAB_TEMP; // island enum // gen:b246e0ec2576
pub const RANGE_FULL: range = range_RANGE_FULL; // island enum // gen:d277dbfd1b13
pub const RANGE_SNORM: range = range_RANGE_SNORM; // island enum // gen:a24a245d7492
pub const RANGE_UNORM: range = range_RANGE_UNORM; // island enum // gen:2a3f095200a8
pub const SHRT_MAX: u32 = 32767; // itss-rust/src/types_amd64.rs // gen:cb6b99fcd5e5
pub const STATFLAG_NONAME: DWORD = 1; // dmusic-rust/src/prelude.rs // gen:d87e9b46cf4f
pub const STREAM_SEEK_SET: DWORD = 0; // comctl32-rust/src/prelude.rs // gen:7efdff3b6280
pub const UCHAR_MAX: u32 = 255; // calc-rust/src/prelude.rs // gen:5affa3c400e9
pub const UINT_MAX: u32 = 4294967295; // comctl32-rust/src/prelude.rs // gen:1b06153cd4a1
pub const USHRT_MAX: u32 = 65535; // calc-rust/src/prelude.rs // gen:bd2e945a04d2
pub const WICBitmapEncoderNoCache: WICBitmapEncoderCacheOption = WICBitmapEncoderCacheOption_WICBitmapEncoderNoCache; // island enum // gen:d35dba229e89
pub const __WINE_DBCL_TRACE: __wine_debug_class = 3; // activeds-rust/src/prelude.rs // gen:845fcd2ce5ae
pub const __WINE_DBCL_WARN: __wine_debug_class = 2; // appwiz-rust/src/prelude.rs // gen:c0e447c40572
extern "C" {
    pub fn _assert(message: *const i8, file: *const i8, line: u32); // comctl32-rust/src/prelude.rs // gen:babfe4f9f3dc
    pub fn _finite(x: f64) -> i32; // calc-rust/src/prelude.rs // gen:fbba3be37245
    pub fn _isnan(x: f64) -> i32; // calc-rust/src/prelude.rs // gen:0c9c3fe9a2cb
    pub fn _recalloc( _Memory: *mut ::core::ffi::c_void, _Count: usize, _Size: usize, ) -> *mut ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:3c23b2bbb227
    pub fn abs(_X: ::core::ffi::c_int) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs // gen:a913ac49f5b9
    pub fn acos(x: f64) -> f64; // calc-rust/src/prelude.rs // gen:3ef33e3182dd
    pub fn asin(x: f64) -> f64; // calc-rust/src/prelude.rs // gen:3cfaf5f9a6d3
    pub fn atan(x: f64) -> f64; // calc-rust/src/prelude.rs // gen:0fd416a7f094
    pub fn atan2(y: f64, x: f64) -> f64; // atan2-rust/src/lib.rs // gen:fb3152175afe
    pub fn atoi(_Str: *const ::core::ffi::c_char) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs // gen:8bb93231ce47
    pub fn calloc(_NumOfElements: usize, _SizeOfElements: usize) -> *mut ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:ac9fcfaa03b4
    pub fn cos(x: f64) -> f64; // calc-rust/src/prelude.rs // gen:dc973bb6d849
    pub fn fabs(x: f64) -> f64; // calc-rust/src/prelude.rs // gen:e1ed7df7f860
    pub fn floor(x: f64) -> f64; // cnt-rust/src/cabi/math.rs // gen:76be2167a6a3
    pub fn free(_Memory: *mut ::core::ffi::c_void); // tftpd-rust/src/types_i386.rs // gen:129efe726342
    pub fn isalpha(c: i32) -> i32; // cmd-rust/src/prelude.rs // gen:81307123678d
    pub fn isdigit(c: i32) -> i32; // arp-rust/src/prelude.rs // gen:98c05ad9bc93
    pub fn malloc(_Size: usize) -> *mut ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:0a85876e0f04
    pub fn pow(x: f64, y: f64) -> f64; // beepmidi-rust/src/prelude.rs // gen:8218403ae7c2
    pub fn qsort( _Base: *mut ::core::ffi::c_void, _NumOfElements: usize, _SizeOfElements: usize, _PtFuncCompare: ::core::option::Option< unsafe extern "C" fn( arg1: *const ::core::ffi::c_void, arg2: *const ::core::ffi::c_void, ) -> ::core::ffi::c_int, >, ); // tftpd-rust/src/types_i386.rs // gen:d097b5aa8efd
    pub fn realloc(_Memory: *mut ::core::ffi::c_void, _NewSize: usize) -> *mut ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:005a307f30f1
    pub fn sin(x: f64) -> f64; // calc-rust/src/prelude.rs // gen:bb7374f0a882
    pub fn sprintf( _Dest: *mut ::core::ffi::c_char, _Format: *const ::core::ffi::c_char, ... ) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs // gen:511e7f039c95
    pub fn sqrt(x: f64) -> f64; // calc-rust/src/prelude.rs // gen:c7f92507f753
    pub fn strchr( _Str: *const ::core::ffi::c_char, _Val: ::core::ffi::c_int, ) -> *const ::core::ffi::c_char; // tftpd-rust/src/types_i386.rs // gen:7dc86cb66122
    pub fn strcmp( _Str1: *const ::core::ffi::c_char, _Str2: *const ::core::ffi::c_char, ) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs // gen:a2142618ede5
    pub fn strcpy( _Dest: *mut ::core::ffi::c_char, _Source: *const ::core::ffi::c_char, ) -> *mut ::core::ffi::c_char; // tftpd-rust/src/types_i386.rs // gen:754d59edd197
    pub fn strcspn(_Str: *const ::core::ffi::c_char, _Control: *const ::core::ffi::c_char) -> usize; // tftpd-rust/src/types_i386.rs // gen:73874a13a9d5
    pub fn strdup(_Src: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char; // tftpd-rust/src/types_i386.rs // gen:44376de1eaff
    pub fn stricmp( _Str1: *const ::core::ffi::c_char, _Str2: *const ::core::ffi::c_char, ) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs // gen:cc6c79ccb411
    pub fn strlen(_Str: *const ::core::ffi::c_char) -> usize; // tftpd-rust/src/types_i386.rs // gen:94aae5f3c72f
    pub fn strncmp( _Str1: *const ::core::ffi::c_char, _Str2: *const ::core::ffi::c_char, _MaxCount: usize, ) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs // gen:a59498802d20
    pub fn strrchr( _Str: *const ::core::ffi::c_char, _Ch: ::core::ffi::c_int, ) -> *const ::core::ffi::c_char; // tftpd-rust/src/types_i386.rs // gen:974115e27719
    pub fn wine_dbg_sprintf(format: *const ::core::ffi::c_char, ...) -> *const ::core::ffi::c_char; // winegdi-rust/src/types_i386.rs // gen:64f2d13938b7
}
extern "system" {
    pub fn CloseHandle(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:4a43278b42fd
    pub fn CreateCompatibleDC(hdc: HDC) -> HDC; // aclui-rust/src/types_i386.rs // gen:791328af02e4
    pub fn CreateFileA( arg1: LPCSTR, arg2: DWORD, arg3: DWORD, arg4: LPSECURITY_ATTRIBUTES, arg5: DWORD, arg6: DWORD, arg7: HANDLE, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:1313a31ff51f
    pub fn CreateFileMappingW( arg1: HANDLE, arg2: LPSECURITY_ATTRIBUTES, arg3: DWORD, arg4: DWORD, arg5: DWORD, arg6: LPCWSTR, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:8dbb86e9775c
    pub fn CreateFileW( arg1: LPCWSTR, arg2: DWORD, arg3: DWORD, arg4: LPSECURITY_ATTRIBUTES, arg5: DWORD, arg6: DWORD, arg7: HANDLE, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:90b2fdf62411
    pub fn CreateFontIndirectW(arg1: *const LOGFONTW) -> HFONT; // aclui-rust/src/types_i386.rs // gen:6613fc3d512a
    pub fn CreateFontW( arg1: ::core::ffi::c_int, arg2: ::core::ffi::c_int, arg3: ::core::ffi::c_int, arg4: ::core::ffi::c_int, arg5: ::core::ffi::c_int, arg6: DWORD, arg7: DWORD, arg8: DWORD, arg9: DWORD, arg10: DWORD, arg11: DWORD, arg12: DWORD, arg13: DWORD, arg14: LPCWSTR, ) -> HFONT; // aclui-rust/src/types_i386.rs // gen:ec3a0ffd152a
    pub fn CreateStreamOnHGlobal( hGlobal: HGLOBAL, fDeleteOnRelease: BOOL, ppstm: *mut LPSTREAM, ) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:d826b33f324f
    pub fn D3DCompile( data: *const ::core::ffi::c_void, data_size: SIZE_T, filename: *const ::core::ffi::c_char, defines: *const D3D_SHADER_MACRO, include: *mut ID3DInclude, entrypoint: *const ::core::ffi::c_char, target: *const ::core::ffi::c_char, sflags: UINT, eflags: UINT, shader: *mut *mut ID3DBlob, error_messages: *mut *mut ID3DBlob, ) -> HRESULT; // d2d1-rust/src/prelude.rs // gen:63d5eeb08c57
    pub fn DeleteDC(arg1: HDC) -> BOOL; // aclui-rust/src/types_i386.rs // gen:879520c6bc24
    pub fn DeleteObject(arg1: HGDIOBJ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:000f9d795415
    pub fn DirectXFileCreate(lplpDirectXFile: *mut LPDIRECTXFILE) -> HRESULT; // d3drm-rust/src/prelude.rs // gen:14cb6690d550
    pub fn DisableThreadLibraryCalls(arg1: HMODULE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:111127023c7f
    pub fn EnterCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:b4d73724c7aa
    pub fn EqualRect(arg1: LPCRECT, arg2: LPCRECT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:6bbe709f7fac
    pub fn FindResourceA(arg1: HMODULE, arg2: LPCSTR, arg3: LPCSTR) -> HRSRC; // aclui-rust/src/types_i386.rs // gen:651a45575f6c
    pub fn FindResourceW(arg1: HMODULE, arg2: LPCWSTR, arg3: LPCWSTR) -> HRSRC; // aclui-rust/src/types_i386.rs // gen:dfe1c91ccd15
    pub fn GetCharacterPlacementW( hdc: HDC, lpString: LPCWSTR, nCount: ::core::ffi::c_int, nMexExtent: ::core::ffi::c_int, lpResults: LPGCP_RESULTSW, dwFlags: DWORD, ) -> DWORD; // aclui-rust/src/types_i386.rs // gen:0da6c7a0b43c
    pub fn GetCurrentObject(arg1: HDC, arg2: UINT) -> HGDIOBJ; // aclui-rust/src/types_i386.rs // gen:44fc77ede19d
    pub fn GetFileSize(arg1: HANDLE, arg2: PDWORD) -> DWORD; // aclui-rust/src/types_i386.rs // gen:8fafee364f22
    pub fn GetGlyphIndicesW( hdc: HDC, lpstr: LPCWSTR, c: ::core::ffi::c_int, pgi: LPWORD, fl: DWORD, ) -> DWORD; // aclui-rust/src/types_i386.rs // gen:5de6eeb423c8
    pub fn GetGlyphOutlineW( hdc: HDC, uChar: UINT, fuFormat: UINT, lpgm: LPGLYPHMETRICS, cjBuffer: DWORD, pvBuffer: LPVOID, lpmat2: *const MAT2, ) -> DWORD; // aclui-rust/src/types_i386.rs // gen:22346f561fe5
    pub fn GetLastError() -> DWORD; // aclui-rust/src/types_i386.rs // gen:50e246193424
    pub fn GetModuleHandleW(arg1: LPCWSTR) -> HMODULE; // aclui-rust/src/types_i386.rs // gen:be8cca7cb13f
    pub fn GetObjectW(h: HANDLE, c: ::core::ffi::c_int, pv: LPVOID) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:aec63b366473
    pub fn GetOutlineTextMetricsW(hdc: HDC, cjCopy: UINT, potm: LPOUTLINETEXTMETRICW) -> UINT; // aclui-rust/src/types_i386.rs // gen:887721068de4
    pub fn GetProcAddress(arg1: HINSTANCE, arg2: LPCSTR) -> FARPROC; // aclui-rust/src/types_i386.rs // gen:2f213353c565
    pub fn GetTextExtentExPointW( hdc: HDC, lpszString: LPCWSTR, cchString: ::core::ffi::c_int, nMaxExtent: ::core::ffi::c_int, lpnFit: LPINT, lpnDx: LPINT, lpSize: LPSIZE, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:d2c0e8e607cf
    pub fn GetTextMetricsA(arg1: HDC, arg2: LPTEXTMETRICA) -> BOOL; // aclui-rust/src/types_i386.rs // gen:e7bca5d5de01
    pub fn GetTextMetricsW(arg1: HDC, arg2: LPTEXTMETRICW) -> BOOL; // aclui-rust/src/types_i386.rs // gen:8da3730fd8d4
    pub fn InitOnceExecuteOnce( InitOnce: PINIT_ONCE, InitFn: PINIT_ONCE_FN, Parameter: PVOID, Context: *mut LPVOID, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:83c0e9b23bf1
    pub fn IntersectRect(arg1: LPRECT, arg2: LPCRECT, arg3: LPCRECT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:63e50b34f63a
    pub fn LeaveCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:d32c25758174
    pub fn LoadResource(arg1: HINSTANCE, arg2: HRSRC) -> HGLOBAL; // aclui-rust/src/types_i386.rs // gen:d8e6509045a9
    pub fn LockResource(arg1: HGLOBAL) -> PVOID; // aclui-rust/src/types_i386.rs // gen:052ec03930d2
    pub fn MapViewOfFile( arg1: HANDLE, arg2: DWORD, arg3: DWORD, arg4: DWORD, arg5: SIZE_T, ) -> PVOID; // aclui-rust/src/types_i386.rs // gen:dbd1b9e35493
    pub fn MultiByteToWideChar( arg1: UINT, arg2: DWORD, arg3: LPCSTR, arg4: ::core::ffi::c_int, arg5: LPWSTR, arg6: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:364345b52ec2
    pub fn OffsetRect(arg1: LPRECT, arg2: ::core::ffi::c_int, arg3: ::core::ffi::c_int) -> BOOL; // aclui-rust/src/types_i386.rs // gen:268f21e4edae
    pub fn ReadFile( arg1: HANDLE, arg2: PVOID, arg3: DWORD, arg4: PDWORD, arg5: LPOVERLAPPED, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:49bda6930c6d
    pub fn ScriptBreak(chars: *const WCHAR, count: i32, sa: *const SCRIPT_ANALYSIS, la: *mut SCRIPT_LOGATTR,) -> HRESULT; // usp10-rust/src/usp10/usp10.rs // gen:a4d76b0cfc28
    pub fn SelectObject(arg1: HDC, arg2: HGDIOBJ) -> HGDIOBJ; // aclui-rust/src/types_i386.rs // gen:6f8d653c63e8
    pub fn SetRect( arg1: LPRECT, arg2: ::core::ffi::c_int, arg3: ::core::ffi::c_int, arg4: ::core::ffi::c_int, arg5: ::core::ffi::c_int, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:9d720f054480
    pub fn SizeofResource(arg1: HINSTANCE, arg2: HRSRC) -> DWORD; // aclui-rust/src/types_i386.rs // gen:c7c25cdaea0f
    pub fn UnmapViewOfFile(arg1: LPCVOID) -> BOOL; // aclui-rust/src/types_i386.rs // gen:80b0457f5c41
    pub fn WICCreateImagingFactory_Proxy(SDKVersion: u32, ppIImagingFactory: *mut *mut IWICImagingFactory) -> HRESULT; // oleaut32-rust/src/prelude.rs // gen:e69ef3406adf
    pub fn WideCharToMultiByte( arg1: UINT, arg2: DWORD, arg3: LPCWSTR, arg4: ::core::ffi::c_int, arg5: LPSTR, arg6: ::core::ffi::c_int, arg7: LPCSTR, arg8: LPBOOL, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:0e129f7cfff2
    pub fn WriteFile( arg1: HANDLE, arg2: LPCVOID, arg3: DWORD, arg4: LPDWORD, arg5: LPOVERLAPPED, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:5af3a6d97065
    pub fn lstrcpyA(lpString1: LPSTR, lpString2: LPCSTR) -> LPSTR; // aclui-rust/src/types_i386.rs // gen:035558f8c98c
    pub fn lstrcpyW(lpString1: LPWSTR, lpString2: LPCWSTR) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:eea6eb419b40
    pub fn lstrlenW(arg1: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:244f3df56f54
}
// ==== end port resolve ====

// ==== port resolve: cross-TU definitions (generated) ====
pub use crate::d3dx9_36::texture::D3DXCheckTextureRequirements;
pub use crate::d3dx9_36::skin::D3DXCreateSkinInfoFVF;
pub use crate::d3dx9_36::sprite::D3DXCreateSprite;
pub use crate::d3dx9_36::xfile::D3DXFileCreate;
pub use crate::d3dx9_36::texture::D3DXFillCubeTexture;
pub use crate::d3dx9_36::texture::D3DXFillTexture;
pub use crate::d3dx9_36::texture::D3DXFilterTexture;
pub use crate::d3dx9_36::shader::D3DXGetShaderConstantTable;
pub use crate::d3dx9_36::surface::D3DXLoadSurfaceFromSurface;
pub use crate::d3dx9_36::volume::D3DXLoadVolumeFromVolume;
pub use crate::d3dx9_36::math::D3DXMatrixOrthoOffCenterLH;
pub use crate::d3dx9_36::math::D3DXMatrixTranspose;
pub use crate::d3dx9_36::volume::D3DXSaveVolumeToFileInMemory;
pub use crate::d3dx9_36::d3dx9_private_h::ULONG64_MAX;
pub use crate::d3dx9_36::bcdec_h::bcdec__color_block;
pub use crate::d3dx9_36::bcdec_h::bcdec__sharp_alpha_block;
pub use crate::d3dx9_36::bcdec_h::bcdec__smooth_alpha_block;
pub use crate::d3dx9_36::util::d3dformat_from_d3dx_pixel_format_id;
pub use crate::d3dx9_36::util::d3dx9_save_pixels_to_memory;
pub use crate::d3dx9_36::preshader::d3dx_create_param_eval;
pub use crate::d3dx9_36::mesh::d3dx_decltype_size;
pub use crate::d3dx9_36::preshader::d3dx_evaluate_parameter;
pub use crate::d3dx9_36::preshader::d3dx_free_param_eval;
pub use crate::d3dx9_36::preshader::d3dx_param_eval_set_shader_constants;
pub use crate::d3dx9_36::util::d3dx_pixel_format_id_from_d3dformat;
pub use crate::d3dx9_36::util::d3dx_resource_type_from_d3dresourcetype;
pub use crate::d3dx9_36::shader::d3dx_shader_get_ctab_constant;
pub use crate::d3dx9_36::d3dx_helpers::d3dx_validate_filter;
pub use crate::d3dx9_36::util::d3dximage_info_from_d3dx_image;
pub use crate::d3dx9_36::util::debug_d3dxparameter_class;
pub use crate::d3dx9_36::util::debug_d3dxparameter_registerset;
pub use crate::d3dx9_36::util::debug_d3dxparameter_type;
pub use crate::d3dx9_36::d3dx9_private_h::get_bool;
pub use crate::d3dx9_36::d3dx9_private_h::get_float;
pub use crate::d3dx9_36::util::get_format_info;
pub use crate::d3dx9_36::util::get_format_info_idx;
pub use crate::d3dx9_36::d3dx9_private_h::get_int;
pub use crate::d3dx9_36::d3dx_helpers_h::is_packed_format;
pub use crate::d3dx9_36::preshader::is_param_eval_input_dirty;
pub use crate::d3dx9_36::d3dx_helpers_h::is_signed_hilo_format;
pub use crate::d3dx9_36::util::load_resource_into_memory;
pub use crate::d3dx9_36::util::map_view_of_file;
pub use crate::d3dx9_36::util::write_buffer_to_file;
// ==== end cross-TU definitions ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfExW, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, RtlUnicodeStringPrintf, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbLengthW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfExW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCbLengthW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};
pub use conutils_h::{AnsiText, Binary, CON_STREAM, CON_STREAM_MODE, CON_WRITE_FUNC, ConInitStdStreams, ConInitStdStreamsAndMode, ConMsgPrintf, ConMsgPuts, ConPrintf, ConPrintfV, ConPuts, ConResMsgPrintf, ConResMsgPrintfEx, ConResPrintf, ConResPrintfEx, ConResPrintfV, ConResPuts, ConResPutsEx, ConSetThreadUILanguage, ConStdStreamsSetCacheCodePage, ConStreamGetOSHandle, ConStreamInit, ConStreamInitEx, ConStreamSetCacheCodePage, ConStreamSetMode, ConStreamSetOSHandle, ConStreamWrite, ConWrite, INVALID_CP, K32LoadStringW, PCON_STREAM, StdErr, StdIn, StdOut, UTF16Text, UTF8Text, WideText, csStdErr, csStdIn, csStdOut};
pub use winelist_rust::{list_add_after, list_add_before, list_add_head, list_add_tail, list_count, list_empty, list_head, list_init, list_move_head, list_move_tail, list_next, list_prev, list_remove, list_tail};

// ==== port facts: constants evaluated by clang from the C headers (generated -- `rustconv port resolve`) ====
pub const D3DCOLORWRITEENABLE_ALPHA: i32 = 8; // clang, sprite.c
pub const D3DCOLORWRITEENABLE_BLUE: i32 = 4; // clang, sprite.c
pub const D3DCOLORWRITEENABLE_GREEN: i32 = 2; // clang, sprite.c
pub const D3DCOLORWRITEENABLE_RED: i32 = 1; // clang, sprite.c
pub const D3DFMT_FROM_FILE: u32 = 0xFFFFFFFD; // clang, texture.c
pub const D3DX_PIXEL_FORMAT_BC1_UNORM: i32 = 0x1A; // clang, d3dx_helpers.c
pub const D3DX_PIXEL_FORMAT_BC2_UNORM: i32 = 0x1C; // clang, d3dx_helpers.c
pub const D3DX_PIXEL_FORMAT_BC3_UNORM: i32 = 0x1E; // clang, d3dx_helpers.c
pub const D3DX_PIXEL_FORMAT_R16G16B16A16_SNORM: i32 = 0x30; // clang, d3dx_helpers.c
pub const D3DX_PIXEL_FORMAT_R16G16_SNORM: i32 = 0x33; // clang, d3dx_helpers.c
pub const D3DX_PIXEL_FORMAT_R8G8B8A8_SNORM: i32 = 0x2F; // clang, d3dx_helpers.c
pub const D3DX_PIXEL_FORMAT_R8G8_SNORM: i32 = 0x31; // clang, d3dx_helpers.c
pub const D3DX_SDK_VERSION: i32 = 0x24; // clang, effect.c
pub const D3D_SDK_VERSION: i32 = 0x20; // clang, main.c
pub const DXFILEERR_BADFILEFLOATSIZE: HRESULT = 0x8876035F_u32 as HRESULT; // clang, xfile.c
pub const DXFILEERR_BADFILETYPE: HRESULT = 0x8876035D_u32 as HRESULT; // clang, xfile.c
pub const DXFILEERR_BADFILEVERSION: HRESULT = 0x8876035E_u32 as HRESULT; // clang, xfile.c
pub const DXFILEERR_BADVALUE: HRESULT = 0x88760353_u32 as HRESULT; // clang, xfile.c
pub const DXFILEERR_PARSEERROR: HRESULT = 0x88760362_u32 as HRESULT; // clang, xfile.c
pub const DXFILELOAD_FROMRESOURCE: i32 = 1; // clang, xfile.c
pub const INT_MIN: i32 = 0x80000000_u32 as i32; // clang, d3dx_helpers.c
pub const M_PI: f64 = 3.14159265358979323846; // clang, texture.c
pub const SHRT_MIN: i32 = 0xFFFF8000_u32 as i32; // clang, mesh.c
// ==== end port facts ====

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// LIGHT_TYPE: c2rust, effect.c
pub type LIGHT_TYPE = ::core::ffi::c_uint;
// MATERIAL_TYPE: c2rust, effect.c
pub type MATERIAL_TYPE = ::core::ffi::c_uint;
// SHADER_CONSTANT_TYPE: c2rust, effect.c
pub type SHADER_CONSTANT_TYPE = ::core::ffi::c_uint;
// STATE_CLASS: c2rust, effect.c
pub type STATE_CLASS = ::core::ffi::c_uint;
// cube_coord: c2rust, texture.c
pub type cube_coord = ::core::ffi::c_uint;
// d3dx_glyph: c2rust, font.c
#[derive(Copy, Clone)]
#[repr(C)]
pub struct d3dx_glyph {
    pub id: ::core::ffi::c_uint,
    pub black_box: RECT,
    pub cell_inc: POINT,
    pub texture: *mut IDirect3DTexture9,
    pub entry: rb_entry,
}
// vertex_duplication: c2rust, mesh.c
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vertex_duplication {
    pub normal_index: DWORD,
    pub entry: list,
}
// ==== end port local types ====

// ==== port externs: C functions declared outside the island -- c2rust signature, clang calling convention (generated -- `rustconv port resolve`) ====
extern "C" {
    pub fn __wine_dbg_get_channel_flags(channel: *mut __wine_debug_channel) -> ::core::ffi::c_uchar; // preshader.c
    pub fn ros_dbg_log(
        cls: __wine_debug_class,
        ch: *mut __wine_debug_channel,
        file: *const ::core::ffi::c_char,
        func: *const ::core::ffi::c_char,
        line: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int; // animation.c
}
extern "system" {
    pub fn D3DDisassemble(
        data: *const ::core::ffi::c_void,
        data_size: SIZE_T,
        flags: UINT,
        comments: *const ::core::ffi::c_char,
        disassembly: *mut *mut ID3DBlob,
    ) -> HRESULT; // shader.c
    pub fn D3DPreprocess(
        data: *const ::core::ffi::c_void,
        size: SIZE_T,
        filename: *const ::core::ffi::c_char,
        defines: *const D3D_SHADER_MACRO,
        include: *mut ID3DInclude,
        shader: *mut *mut ID3DBlob,
        error_messages: *mut *mut ID3DBlob,
    ) -> HRESULT; // shader.c
    pub fn vkd3d_D3DCompile2VKD3D(
        data: *const ::core::ffi::c_void,
        data_size: SIZE_T,
        filename: *const ::core::ffi::c_char,
        defines: *const D3D_SHADER_MACRO,
        include: *mut ID3DInclude,
        entrypoint: *const ::core::ffi::c_char,
        target: *const ::core::ffi::c_char,
        flags: UINT,
        effect_flags: UINT,
        secondary_flags: UINT,
        secondary_data: *const ::core::ffi::c_void,
        secondary_data_size: SIZE_T,
        shader: *mut *mut ID3DBlob,
        error_messages: *mut *mut ID3DBlob,
        compiler_version: ::core::ffi::c_uint,
    ) -> HRESULT; // shader.c
}
// ==== end port externs ====

// ==== port resolve: wine debug channels (generated) ====
pub type __wine_debug_class = ::core::ffi::c_int; // enum, wine/debug.h
#[repr(C)]
pub struct __wine_debug_channel { // wine/debug.h
    pub flags: ::core::ffi::c_uchar,
    pub name: [::core::ffi::c_char; 15],
}
pub static mut __wine_dbch_d3dx: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x64\x33\x64\x78\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch___default: *mut __wine_debug_channel =
    unsafe { &raw mut __wine_dbch_d3dx };
// ==== end wine debug channels ====

// ==== port resolve: INITGUID storage (generated) ====
#[no_mangle]
pub static DXFILEOBJ_SkinWeights: GUID = GUID { Data1: 0x6f0d123b, Data2: 0xbad2, Data3: 0x4167, Data4: [0xa0, 0xd0, 0x80, 0x22, 0x4f, 0x25, 0xfa, 0xbb] };
#[no_mangle]
pub static DXFILEOBJ_XSkinMeshHeader: GUID = GUID { Data1: 0x3cf169ce, Data2: 0xff7c, Data3: 0x44ab, Data4: [0x93, 0xc0, 0xf7, 0x8f, 0x62, 0xd1, 0x72, 0xe2] };
#[no_mangle]
pub static GUID_ContainerFormatBmp: GUID = GUID { Data1: 0x0af1d87e, Data2: 0xfcfe, Data3: 0x4188, Data4: [0xbd, 0xeb, 0xa7, 0x90, 0x64, 0x71, 0xcb, 0xe3] };
#[no_mangle]
pub static GUID_ContainerFormatGif: GUID = GUID { Data1: 0x1f8a5601, Data2: 0x7d4d, Data3: 0x4cbd, Data4: [0x9c, 0x82, 0x1b, 0xc8, 0xd4, 0xee, 0xb9, 0xa5] };
#[no_mangle]
pub static GUID_ContainerFormatJpeg: GUID = GUID { Data1: 0x19e4a5aa, Data2: 0x5662, Data3: 0x4fc5, Data4: [0xa0, 0xc0, 0x17, 0x58, 0x02, 0x8e, 0x10, 0x57] };
#[no_mangle]
pub static GUID_ContainerFormatPng: GUID = GUID { Data1: 0x1b7cfaf4, Data2: 0x713f, Data3: 0x473c, Data4: [0xbb, 0xcd, 0x61, 0x37, 0x42, 0x5f, 0xae, 0xaf] };
#[no_mangle]
pub static GUID_ContainerFormatTiff: GUID = GUID { Data1: 0x163bcc30, Data2: 0xe2e9, Data3: 0x4f0b, Data4: [0x96, 0x1d, 0xa3, 0xe9, 0xfd, 0xb7, 0x88, 0xa3] };
#[no_mangle]
pub static GUID_ContainerFormatWmp: GUID = GUID { Data1: 0x57a37caa, Data2: 0x367a, Data3: 0x4540, Data4: [0x91, 0x6b, 0xf1, 0x83, 0xc5, 0x09, 0x3a, 0x4b] };
#[no_mangle]
pub static GUID_WICPixelFormat16bppBGR555: GUID = GUID { Data1: 0x6fddc324, Data2: 0x4e03, Data3: 0x4bfe, Data4: [0xb1, 0x85, 0x3d, 0x77, 0x76, 0x8d, 0xc9, 0x09] };
#[no_mangle]
pub static GUID_WICPixelFormat16bppBGR565: GUID = GUID { Data1: 0x6fddc324, Data2: 0x4e03, Data3: 0x4bfe, Data4: [0xb1, 0x85, 0x3d, 0x77, 0x76, 0x8d, 0xc9, 0x0a] };
#[no_mangle]
pub static GUID_WICPixelFormat1bppIndexed: GUID = GUID { Data1: 0x6fddc324, Data2: 0x4e03, Data3: 0x4bfe, Data4: [0xb1, 0x85, 0x3d, 0x77, 0x76, 0x8d, 0xc9, 0x01] };
#[no_mangle]
pub static GUID_WICPixelFormat24bppBGR: GUID = GUID { Data1: 0x6fddc324, Data2: 0x4e03, Data3: 0x4bfe, Data4: [0xb1, 0x85, 0x3d, 0x77, 0x76, 0x8d, 0xc9, 0x0c] };
#[no_mangle]
pub static GUID_WICPixelFormat2bppIndexed: GUID = GUID { Data1: 0x6fddc324, Data2: 0x4e03, Data3: 0x4bfe, Data4: [0xb1, 0x85, 0x3d, 0x77, 0x76, 0x8d, 0xc9, 0x02] };
#[no_mangle]
pub static GUID_WICPixelFormat32bppBGR: GUID = GUID { Data1: 0x6fddc324, Data2: 0x4e03, Data3: 0x4bfe, Data4: [0xb1, 0x85, 0x3d, 0x77, 0x76, 0x8d, 0xc9, 0x0e] };
#[no_mangle]
pub static GUID_WICPixelFormat32bppBGRA: GUID = GUID { Data1: 0x6fddc324, Data2: 0x4e03, Data3: 0x4bfe, Data4: [0xb1, 0x85, 0x3d, 0x77, 0x76, 0x8d, 0xc9, 0x0f] };
#[no_mangle]
pub static GUID_WICPixelFormat48bppRGB: GUID = GUID { Data1: 0x6fddc324, Data2: 0x4e03, Data3: 0x4bfe, Data4: [0xb1, 0x85, 0x3d, 0x77, 0x76, 0x8d, 0xc9, 0x15] };
#[no_mangle]
pub static GUID_WICPixelFormat4bppIndexed: GUID = GUID { Data1: 0x6fddc324, Data2: 0x4e03, Data3: 0x4bfe, Data4: [0xb1, 0x85, 0x3d, 0x77, 0x76, 0x8d, 0xc9, 0x03] };
#[no_mangle]
pub static GUID_WICPixelFormat64bppRGBA: GUID = GUID { Data1: 0x6fddc324, Data2: 0x4e03, Data3: 0x4bfe, Data4: [0xb1, 0x85, 0x3d, 0x77, 0x76, 0x8d, 0xc9, 0x16] };
#[no_mangle]
pub static GUID_WICPixelFormat8bppGray: GUID = GUID { Data1: 0x6fddc324, Data2: 0x4e03, Data3: 0x4bfe, Data4: [0xb1, 0x85, 0x3d, 0x77, 0x76, 0x8d, 0xc9, 0x08] };
#[no_mangle]
pub static GUID_WICPixelFormat8bppIndexed: GUID = GUID { Data1: 0x6fddc324, Data2: 0x4e03, Data3: 0x4bfe, Data4: [0xb1, 0x85, 0x3d, 0x77, 0x76, 0x8d, 0xc9, 0x04] };
#[no_mangle]
pub static IID_ID3DXAnimationController: GUID = GUID { Data1: 0xac8948ec, Data2: 0xf86d, Data3: 0x43e2, Data4: [0x96, 0xde, 0x31, 0xfc, 0x35, 0xf9, 0x6d, 0x9e] };
#[no_mangle]
pub static IID_ID3DXAnimationSet: GUID = GUID { Data1: 0x698cfb3f, Data2: 0x9289, Data3: 0x4d95, Data4: [0x9a, 0x57, 0x33, 0xa9, 0x4b, 0x5a, 0x65, 0xf9] };
#[no_mangle]
pub static IID_ID3DXBaseMesh: GUID = GUID { Data1: 0x7ed943dd, Data2: 0x52e8, Data3: 0x40b5, Data4: [0xa8, 0xd8, 0x76, 0x68, 0x5c, 0x40, 0x63, 0x30] };
#[no_mangle]
pub static IID_ID3DXEffectCompiler: GUID = GUID { Data1: 0x51b8a949, Data2: 0x1a31, Data3: 0x47e6, Data4: [0xbe, 0xa0, 0x4b, 0x30, 0xdb, 0x53, 0xf1, 0xe0] };
#[no_mangle]
pub static IID_ID3DXEffectPool: GUID = GUID { Data1: 0x9537ab04, Data2: 0x3250, Data3: 0x412e, Data4: [0x82, 0x13, 0xfc, 0xd2, 0xf8, 0x67, 0x79, 0x33] };
#[no_mangle]
pub static IID_ID3DXFile: GUID = GUID { Data1: 0xcef08cf9, Data2: 0x7b4f, Data3: 0x4429, Data4: [0x96, 0x24, 0x2a, 0x69, 0x0a, 0x93, 0x32, 0x01] };
#[no_mangle]
pub static IID_ID3DXFileData: GUID = GUID { Data1: 0xcef08cfd, Data2: 0x7b4f, Data3: 0x4429, Data4: [0x96, 0x24, 0x2a, 0x69, 0x0a, 0x93, 0x32, 0x01] };
#[no_mangle]
pub static IID_ID3DXFileEnumObject: GUID = GUID { Data1: 0xcef08cfc, Data2: 0x7b4f, Data3: 0x4429, Data4: [0x96, 0x24, 0x2a, 0x69, 0x0a, 0x93, 0x32, 0x01] };
#[no_mangle]
pub static IID_ID3DXFragmentLinker: GUID = GUID { Data1: 0x1a2c0cc2, Data2: 0xe5b6, Data3: 0x4ebc, Data4: [0x9e, 0x8d, 0x39, 0xe, 0x5, 0x78, 0x11, 0xb6] };
#[no_mangle]
pub static IID_ID3DXKeyframedAnimationSet: GUID = GUID { Data1: 0xfa4e8e3a, Data2: 0x9786, Data3: 0x407d, Data4: [0x8b, 0x4c, 0x59, 0x95, 0x89, 0x37, 0x64, 0xaf] };
#[no_mangle]
pub static IID_ID3DXLine: GUID = GUID { Data1: 0xd379ba7f, Data2: 0x9042, Data3: 0x4ac4, Data4: [0x9f, 0x5e, 0x58, 0x19, 0x2a, 0x4c, 0x6b, 0xd8] };
#[no_mangle]
pub static IID_ID3DXMatrixStack: GUID = GUID { Data1: 0xc7885ba7, Data2: 0xf990, Data3: 0x4fe7, Data4: [0x92, 0x2d, 0x85, 0x15, 0xe4, 0x77, 0xdd, 0x85] };
#[no_mangle]
pub static IID_ID3DXMesh: GUID = GUID { Data1: 0x4020e5c2, Data2: 0x1403, Data3: 0x4929, Data4: [0x88, 0x3f, 0xe2, 0xe8, 0x49, 0xfa, 0xc1, 0x95] };
#[no_mangle]
pub static IID_ID3DXRenderToEnvMap: GUID = GUID { Data1: 0x313f1b4b, Data2: 0xc7b0, Data3: 0x4fa2, Data4: [0x9d, 0x9d, 0x8d, 0x38, 0xb, 0x64, 0x38, 0x5e] };
#[no_mangle]
pub static IID_ID3DXRenderToSurface: GUID = GUID { Data1: 0x6985f346, Data2: 0x2c3d, Data3: 0x43b3, Data4: [0xbe, 0x8b, 0xda, 0xae, 0x8a, 0x3, 0xd8, 0x94] };
#[no_mangle]
pub static IID_ID3DXSkinInfo: GUID = GUID { Data1: 0x11eaa540, Data2: 0xf9a6, Data3: 0x4d49, Data4: [0xae, 0x6a, 0xe1, 0x92, 0x21, 0xf7, 0x0c, 0xc4] };
#[no_mangle]
pub static IID_ID3DXSprite: GUID = GUID { Data1: 0xba0b762d, Data2: 0x7d28, Data3: 0x43ec, Data4: [0xb9, 0xdc, 0x2f, 0x84, 0x44, 0x3b, 0x6, 0x14] };
#[no_mangle]
pub static IID_ID3DXTextureShader: GUID = GUID { Data1: 0x3e3d67f8, Data2: 0xaa7a, Data3: 0x405d, Data4: [0xa8, 0x57, 0xba, 0x1, 0xd4, 0x75, 0x84, 0x26] };
#[no_mangle]
pub static IID_IDirectXFileData: GUID = GUID { Data1: 0x3d82ab44, Data2: 0x62da, Data3: 0x11cf, Data4: [0xab, 0x39, 0x00, 0x20, 0xaf, 0x71, 0xe4, 0x33] };
#[no_mangle]
pub static IID_IDirectXFileDataReference: GUID = GUID { Data1: 0x3d82ab45, Data2: 0x62da, Data3: 0x11cf, Data4: [0xab, 0x39, 0x00, 0x20, 0xaf, 0x71, 0xe4, 0x33] };
#[no_mangle]
pub static TID_D3DRMFrame: GUID = GUID { Data1: 0x3D82AB46, Data2: 0x62DA, Data3: 0x11CF, Data4: [0xAB, 0x39, 0x00, 0x20, 0xAF, 0x71, 0xE4, 0x33] };
#[no_mangle]
pub static TID_D3DRMFrameTransformMatrix: GUID = GUID { Data1: 0xF6F23F41, Data2: 0x7686, Data3: 0x11CF, Data4: [0x8F, 0x52, 0x00, 0x40, 0x33, 0x35, 0x94, 0xA3] };
#[no_mangle]
pub static TID_D3DRMMaterial: GUID = GUID { Data1: 0x3D82AB4D, Data2: 0x62DA, Data3: 0x11CF, Data4: [0xAB, 0x39, 0x00, 0x20, 0xAF, 0x71, 0xE4, 0x33] };
#[no_mangle]
pub static TID_D3DRMMesh: GUID = GUID { Data1: 0x3D82AB44, Data2: 0x62DA, Data3: 0x11CF, Data4: [0xAB, 0x39, 0x00, 0x20, 0xAF, 0x71, 0xE4, 0x33] };
#[no_mangle]
pub static TID_D3DRMMeshMaterialList: GUID = GUID { Data1: 0xF6F23F42, Data2: 0x7686, Data3: 0x11CF, Data4: [0x8F, 0x52, 0x00, 0x40, 0x33, 0x35, 0x94, 0xA3] };
#[no_mangle]
pub static TID_D3DRMMeshNormals: GUID = GUID { Data1: 0xF6F23F43, Data2: 0x7686, Data3: 0x11CF, Data4: [0x8F, 0x52, 0x00, 0x40, 0x33, 0x35, 0x94, 0xA3] };
#[no_mangle]
pub static TID_D3DRMMeshTextureCoords: GUID = GUID { Data1: 0xF6F23F40, Data2: 0x7686, Data3: 0x11CF, Data4: [0x8F, 0x52, 0x00, 0x40, 0x33, 0x35, 0x94, 0xA3] };
#[no_mangle]
pub static TID_D3DRMMeshVertexColors: GUID = GUID { Data1: 0x1630B821, Data2: 0x7842, Data3: 0x11CF, Data4: [0x8F, 0x52, 0x00, 0x40, 0x33, 0x35, 0x94, 0xA3] };
#[no_mangle]
pub static TID_D3DRMTextureFilename: GUID = GUID { Data1: 0xA42790E1, Data2: 0x7810, Data3: 0x11CF, Data4: [0x8F, 0x52, 0x00, 0x40, 0x33, 0x35, 0x94, 0xA3] };
// ==== end INITGUID storage ====
