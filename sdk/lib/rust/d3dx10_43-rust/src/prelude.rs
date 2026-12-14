//! d3dx10_43-rust prelude — the single import surface the translated modules use.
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
pub const CP_ACP: u32 = 0; // advapi32-sys/src/bindgen_amd64.rs // gen:b2344a3cbdb6
pub const D3D10_BIND_SHADER_RESOURCE: D3D10_BIND_FLAG = D3D10_BIND_FLAG_D3D10_BIND_SHADER_RESOURCE; // island enum // gen:eb8d91e28fce
pub const D3D10_FEATURE_LEVEL_10_0: D3D10_FEATURE_LEVEL1 = D3D10_FEATURE_LEVEL1_D3D10_FEATURE_LEVEL_10_0; // island enum // gen:47abbfc60221
pub const D3D10_FEATURE_LEVEL_10_1: D3D10_FEATURE_LEVEL1 = D3D10_FEATURE_LEVEL1_D3D10_FEATURE_LEVEL_10_1; // island enum // gen:caa9e2b2f7f9
pub const D3D10_RESOURCE_DIMENSION_TEXTURE1D: D3D10_RESOURCE_DIMENSION = D3D10_RESOURCE_DIMENSION_D3D10_RESOURCE_DIMENSION_TEXTURE1D; // island enum // gen:80c56286d695
pub const D3D10_RESOURCE_DIMENSION_TEXTURE2D: D3D10_RESOURCE_DIMENSION = D3D10_RESOURCE_DIMENSION_D3D10_RESOURCE_DIMENSION_TEXTURE2D; // island enum // gen:1aa282802f35
pub const D3D10_RESOURCE_DIMENSION_TEXTURE3D: D3D10_RESOURCE_DIMENSION = D3D10_RESOURCE_DIMENSION_D3D10_RESOURCE_DIMENSION_TEXTURE3D; // island enum // gen:d97dd5265e12
pub const D3D10_RESOURCE_DIMENSION_UNKNOWN: D3D10_RESOURCE_DIMENSION = D3D10_RESOURCE_DIMENSION_D3D10_RESOURCE_DIMENSION_UNKNOWN; // island enum // gen:d1108c38c0a6
pub const D3D10_RESOURCE_MISC_TEXTURECUBE: D3D10_RESOURCE_MISC_FLAG = D3D10_RESOURCE_MISC_FLAG_D3D10_RESOURCE_MISC_TEXTURECUBE; // island enum // gen:0f02b89564d3
pub const D3D10_USAGE_DEFAULT: D3D10_USAGE = D3D10_USAGE_D3D10_USAGE_DEFAULT; // island enum // gen:e8ba38717b14
pub const D3DX10_ERR_INVALID_DATA: _D3DX10_ERR = _D3DX10_ERR_D3DX10_ERR_INVALID_DATA; // island enum // gen:bf503d9ef400
pub const D3DX10_IFF_BMP: D3DX10_IMAGE_FILE_FORMAT = D3DX10_IMAGE_FILE_FORMAT_D3DX10_IFF_BMP; // island enum // gen:0b4ae7f1bfe9
pub const D3DX10_IFF_DDS: D3DX10_IMAGE_FILE_FORMAT = D3DX10_IMAGE_FILE_FORMAT_D3DX10_IFF_DDS; // island enum // gen:5fc97fe1a653
pub const D3DX10_IFF_FORCE_DWORD: D3DX10_IMAGE_FILE_FORMAT = D3DX10_IMAGE_FILE_FORMAT_D3DX10_IFF_FORCE_DWORD; // island enum // gen:56cd413a2cae
pub const D3DX10_IFF_GIF: D3DX10_IMAGE_FILE_FORMAT = D3DX10_IMAGE_FILE_FORMAT_D3DX10_IFF_GIF; // island enum // gen:7ec89eab932a
pub const D3DX10_IFF_JPG: D3DX10_IMAGE_FILE_FORMAT = D3DX10_IMAGE_FILE_FORMAT_D3DX10_IFF_JPG; // island enum // gen:3ae5cf766e73
pub const D3DX10_IFF_PNG: D3DX10_IMAGE_FILE_FORMAT = D3DX10_IMAGE_FILE_FORMAT_D3DX10_IFF_PNG; // island enum // gen:442eafd4e45e
pub const D3DX10_IFF_TIFF: D3DX10_IMAGE_FILE_FORMAT = D3DX10_IMAGE_FILE_FORMAT_D3DX10_IFF_TIFF; // island enum // gen:df72d240d215
pub const D3DX10_IFF_WMP: D3DX10_IMAGE_FILE_FORMAT = D3DX10_IMAGE_FILE_FORMAT_D3DX10_IFF_WMP; // island enum // gen:5a50224d36ae
pub const D3DX_NOT_OPTIMIZED: _D3DX_CPU_OPTIMIZATION = _D3DX_CPU_OPTIMIZATION_D3DX_NOT_OPTIMIZED; // island enum // gen:3e0a9d12e86a
pub const DXGI_FORMAT_420_OPAQUE: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_420_OPAQUE; // island enum // gen:640ea2c827c0
pub const DXGI_FORMAT_A8P8: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_A8P8; // island enum // gen:546e71c28096
pub const DXGI_FORMAT_A8_UNORM: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_A8_UNORM; // island enum // gen:76ab0d3ab708
pub const DXGI_FORMAT_AI44: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_AI44; // island enum // gen:fc5f16e136c5
pub const DXGI_FORMAT_AYUV: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_AYUV; // island enum // gen:fd653ddbca02
pub const DXGI_FORMAT_B4G4R4A4_UNORM: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_B4G4R4A4_UNORM; // island enum // gen:e0c6361c021a
pub const DXGI_FORMAT_B5G5R5A1_UNORM: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_B5G5R5A1_UNORM; // island enum // gen:28d67349ce86
pub const DXGI_FORMAT_B5G6R5_UNORM: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_B5G6R5_UNORM; // island enum // gen:5383ac36dce6
pub const DXGI_FORMAT_B8G8R8A8_TYPELESS: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_B8G8R8A8_TYPELESS; // island enum // gen:51df193f7c56
pub const DXGI_FORMAT_B8G8R8A8_UNORM: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_B8G8R8A8_UNORM; // island enum // gen:2beabb44bdbc
pub const DXGI_FORMAT_B8G8R8A8_UNORM_SRGB: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_B8G8R8A8_UNORM_SRGB; // island enum // gen:a9cd11006b37
pub const DXGI_FORMAT_B8G8R8X8_TYPELESS: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_B8G8R8X8_TYPELESS; // island enum // gen:d1c2cb8263ee
pub const DXGI_FORMAT_B8G8R8X8_UNORM: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_B8G8R8X8_UNORM; // island enum // gen:4c7cf097c855
pub const DXGI_FORMAT_B8G8R8X8_UNORM_SRGB: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_B8G8R8X8_UNORM_SRGB; // island enum // gen:37ae32de81c8
pub const DXGI_FORMAT_BC1_TYPELESS: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_BC1_TYPELESS; // island enum // gen:de0baf23fee7
pub const DXGI_FORMAT_BC1_UNORM: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_BC1_UNORM; // island enum // gen:88ae5ad361a1
pub const DXGI_FORMAT_BC1_UNORM_SRGB: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_BC1_UNORM_SRGB; // island enum // gen:b73610d4794a
pub const DXGI_FORMAT_BC2_TYPELESS: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_BC2_TYPELESS; // island enum // gen:6d89aae962c0
pub const DXGI_FORMAT_BC2_UNORM: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_BC2_UNORM; // island enum // gen:31dd545fa9bb
pub const DXGI_FORMAT_BC2_UNORM_SRGB: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_BC2_UNORM_SRGB; // island enum // gen:63f1f5f33211
pub const DXGI_FORMAT_BC3_TYPELESS: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_BC3_TYPELESS; // island enum // gen:c865f8d888e7
pub const DXGI_FORMAT_BC3_UNORM: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_BC3_UNORM; // island enum // gen:d0e86c08be39
pub const DXGI_FORMAT_BC3_UNORM_SRGB: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_BC3_UNORM_SRGB; // island enum // gen:acca2abb2519
pub const DXGI_FORMAT_BC4_SNORM: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_BC4_SNORM; // island enum // gen:b680d9bc9b8b
pub const DXGI_FORMAT_BC4_TYPELESS: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_BC4_TYPELESS; // island enum // gen:76359305a8af
pub const DXGI_FORMAT_BC4_UNORM: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_BC4_UNORM; // island enum // gen:5a6a6c80f3c6
pub const DXGI_FORMAT_BC5_SNORM: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_BC5_SNORM; // island enum // gen:cbd4c962474b
pub const DXGI_FORMAT_BC5_TYPELESS: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_BC5_TYPELESS; // island enum // gen:a978e834a228
pub const DXGI_FORMAT_BC5_UNORM: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_BC5_UNORM; // island enum // gen:39225347885e
pub const DXGI_FORMAT_BC6H_SF16: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_BC6H_SF16; // island enum // gen:7ea927540580
pub const DXGI_FORMAT_BC6H_TYPELESS: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_BC6H_TYPELESS; // island enum // gen:5c7b3a96924e
pub const DXGI_FORMAT_BC6H_UF16: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_BC6H_UF16; // island enum // gen:c2d1d20a3c52
pub const DXGI_FORMAT_BC7_TYPELESS: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_BC7_TYPELESS; // island enum // gen:4c834cff6174
pub const DXGI_FORMAT_BC7_UNORM: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_BC7_UNORM; // island enum // gen:7a7e86d03f46
pub const DXGI_FORMAT_BC7_UNORM_SRGB: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_BC7_UNORM_SRGB; // island enum // gen:5e26379e0416
pub const DXGI_FORMAT_D16_UNORM: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_D16_UNORM; // island enum // gen:7ee1b72f03c7
pub const DXGI_FORMAT_D24_UNORM_S8_UINT: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_D24_UNORM_S8_UINT; // island enum // gen:b62a9430ea12
pub const DXGI_FORMAT_D32_FLOAT: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_D32_FLOAT; // island enum // gen:25b3d351b9f7
pub const DXGI_FORMAT_D32_FLOAT_S8X24_UINT: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_D32_FLOAT_S8X24_UINT; // island enum // gen:ba54e22c5b34
pub const DXGI_FORMAT_G8R8_G8B8_UNORM: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_G8R8_G8B8_UNORM; // island enum // gen:93be4ccc2df4
pub const DXGI_FORMAT_IA44: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_IA44; // island enum // gen:7d22125f7b0f
pub const DXGI_FORMAT_NV11: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_NV11; // island enum // gen:880f94631f66
pub const DXGI_FORMAT_NV12: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_NV12; // island enum // gen:0c52cc396a06
pub const DXGI_FORMAT_P010: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_P010; // island enum // gen:ce44cd3e13f9
pub const DXGI_FORMAT_P016: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_P016; // island enum // gen:d309b5b37162
pub const DXGI_FORMAT_P8: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_P8; // island enum // gen:34d25ffe1078
pub const DXGI_FORMAT_R10G10B10A2_TYPELESS: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R10G10B10A2_TYPELESS; // island enum // gen:2a9cf1a5756e
pub const DXGI_FORMAT_R10G10B10A2_UINT: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R10G10B10A2_UINT; // island enum // gen:8218d23f665f
pub const DXGI_FORMAT_R10G10B10A2_UNORM: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R10G10B10A2_UNORM; // island enum // gen:f3972066f476
pub const DXGI_FORMAT_R10G10B10_XR_BIAS_A2_UNORM: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R10G10B10_XR_BIAS_A2_UNORM; // island enum // gen:463dfda37cf9
pub const DXGI_FORMAT_R11G11B10_FLOAT: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R11G11B10_FLOAT; // island enum // gen:04f266a285c8
pub const DXGI_FORMAT_R16G16B16A16_FLOAT: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R16G16B16A16_FLOAT; // island enum // gen:955be2699b8b
pub const DXGI_FORMAT_R16G16B16A16_SINT: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R16G16B16A16_SINT; // island enum // gen:bb33c1f5b540
pub const DXGI_FORMAT_R16G16B16A16_SNORM: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R16G16B16A16_SNORM; // island enum // gen:601f2bd87e2f
pub const DXGI_FORMAT_R16G16B16A16_TYPELESS: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R16G16B16A16_TYPELESS; // island enum // gen:b362f7368fe9
pub const DXGI_FORMAT_R16G16B16A16_UINT: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R16G16B16A16_UINT; // island enum // gen:bfc272636497
pub const DXGI_FORMAT_R16G16B16A16_UNORM: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R16G16B16A16_UNORM; // island enum // gen:0601e3565d3c
pub const DXGI_FORMAT_R16G16_FLOAT: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R16G16_FLOAT; // island enum // gen:2673ab3e8202
pub const DXGI_FORMAT_R16G16_SINT: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R16G16_SINT; // island enum // gen:f602569d05d7
pub const DXGI_FORMAT_R16G16_SNORM: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R16G16_SNORM; // island enum // gen:5af539266a05
pub const DXGI_FORMAT_R16G16_TYPELESS: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R16G16_TYPELESS; // island enum // gen:969ffab53b57
pub const DXGI_FORMAT_R16G16_UINT: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R16G16_UINT; // island enum // gen:e71ef73be8c2
pub const DXGI_FORMAT_R16G16_UNORM: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R16G16_UNORM; // island enum // gen:d0bc91ca9752
pub const DXGI_FORMAT_R16_FLOAT: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R16_FLOAT; // island enum // gen:ffe41408d52f
pub const DXGI_FORMAT_R16_SINT: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R16_SINT; // island enum // gen:450496056fdd
pub const DXGI_FORMAT_R16_SNORM: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R16_SNORM; // island enum // gen:be3ce8373e61
pub const DXGI_FORMAT_R16_TYPELESS: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R16_TYPELESS; // island enum // gen:20d96f45fa3e
pub const DXGI_FORMAT_R16_UINT: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R16_UINT; // island enum // gen:e8ffe48fc0ab
pub const DXGI_FORMAT_R16_UNORM: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R16_UNORM; // island enum // gen:053291bfdd28
pub const DXGI_FORMAT_R1_UNORM: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R1_UNORM; // island enum // gen:f72a9ae4636f
pub const DXGI_FORMAT_R24G8_TYPELESS: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R24G8_TYPELESS; // island enum // gen:b7f38247cc0e
pub const DXGI_FORMAT_R24_UNORM_X8_TYPELESS: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R24_UNORM_X8_TYPELESS; // island enum // gen:271c00c786a9
pub const DXGI_FORMAT_R32G32B32A32_FLOAT: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R32G32B32A32_FLOAT; // island enum // gen:80f621e9b8b9
pub const DXGI_FORMAT_R32G32B32A32_SINT: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R32G32B32A32_SINT; // island enum // gen:d63eab9027d1
pub const DXGI_FORMAT_R32G32B32A32_TYPELESS: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R32G32B32A32_TYPELESS; // island enum // gen:cfe6b21fe106
pub const DXGI_FORMAT_R32G32B32A32_UINT: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R32G32B32A32_UINT; // island enum // gen:4de0011b2893
pub const DXGI_FORMAT_R32G32B32_FLOAT: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R32G32B32_FLOAT; // island enum // gen:5df5b7bc98ab
pub const DXGI_FORMAT_R32G32B32_SINT: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R32G32B32_SINT; // island enum // gen:f0f4bd19f183
pub const DXGI_FORMAT_R32G32B32_TYPELESS: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R32G32B32_TYPELESS; // island enum // gen:37b0e203abbc
pub const DXGI_FORMAT_R32G32B32_UINT: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R32G32B32_UINT; // island enum // gen:9b1626729c2d
pub const DXGI_FORMAT_R32G32_FLOAT: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R32G32_FLOAT; // island enum // gen:f3391434b148
pub const DXGI_FORMAT_R32G32_SINT: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R32G32_SINT; // island enum // gen:4a1e34ec0ccf
pub const DXGI_FORMAT_R32G32_TYPELESS: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R32G32_TYPELESS; // island enum // gen:98eea0e4e9a1
pub const DXGI_FORMAT_R32G32_UINT: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R32G32_UINT; // island enum // gen:18af269ca577
pub const DXGI_FORMAT_R32G8X24_TYPELESS: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R32G8X24_TYPELESS; // island enum // gen:245ad8f003d4
pub const DXGI_FORMAT_R32_FLOAT: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R32_FLOAT; // island enum // gen:6648fabaf9bb
pub const DXGI_FORMAT_R32_FLOAT_X8X24_TYPELESS: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R32_FLOAT_X8X24_TYPELESS; // island enum // gen:f2614181be77
pub const DXGI_FORMAT_R32_SINT: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R32_SINT; // island enum // gen:6f1f7cd563f1
pub const DXGI_FORMAT_R32_TYPELESS: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R32_TYPELESS; // island enum // gen:3be500486f7d
pub const DXGI_FORMAT_R32_UINT: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R32_UINT; // island enum // gen:1ca240a458ee
pub const DXGI_FORMAT_R8G8B8A8_SINT: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R8G8B8A8_SINT; // island enum // gen:d32f3e5b6079
pub const DXGI_FORMAT_R8G8B8A8_SNORM: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R8G8B8A8_SNORM; // island enum // gen:eda81161ba6e
pub const DXGI_FORMAT_R8G8B8A8_TYPELESS: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R8G8B8A8_TYPELESS; // island enum // gen:9fa4f5f40260
pub const DXGI_FORMAT_R8G8B8A8_UINT: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R8G8B8A8_UINT; // island enum // gen:7929d4637cbd
pub const DXGI_FORMAT_R8G8B8A8_UNORM: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R8G8B8A8_UNORM; // island enum // gen:d60f3014d020
pub const DXGI_FORMAT_R8G8B8A8_UNORM_SRGB: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R8G8B8A8_UNORM_SRGB; // island enum // gen:d1861ef3e346
pub const DXGI_FORMAT_R8G8_B8G8_UNORM: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R8G8_B8G8_UNORM; // island enum // gen:127bda5d7352
pub const DXGI_FORMAT_R8G8_SINT: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R8G8_SINT; // island enum // gen:1e0dcb064eb1
pub const DXGI_FORMAT_R8G8_SNORM: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R8G8_SNORM; // island enum // gen:b59c29a4907f
pub const DXGI_FORMAT_R8G8_TYPELESS: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R8G8_TYPELESS; // island enum // gen:ca4b55e3eb8c
pub const DXGI_FORMAT_R8G8_UINT: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R8G8_UINT; // island enum // gen:7c4b0b2f75a4
pub const DXGI_FORMAT_R8G8_UNORM: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R8G8_UNORM; // island enum // gen:1b191ed9f2b6
pub const DXGI_FORMAT_R8_SINT: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R8_SINT; // island enum // gen:3361caa1710a
pub const DXGI_FORMAT_R8_SNORM: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R8_SNORM; // island enum // gen:398c1c3f910a
pub const DXGI_FORMAT_R8_TYPELESS: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R8_TYPELESS; // island enum // gen:e081f379c868
pub const DXGI_FORMAT_R8_UINT: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R8_UINT; // island enum // gen:c00b97735578
pub const DXGI_FORMAT_R8_UNORM: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R8_UNORM; // island enum // gen:4be4df6ca817
pub const DXGI_FORMAT_R9G9B9E5_SHAREDEXP: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R9G9B9E5_SHAREDEXP; // island enum // gen:c3f5749edaa1
pub const DXGI_FORMAT_UNKNOWN: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_UNKNOWN; // island enum // gen:be122f5d98fb
pub const DXGI_FORMAT_X24_TYPELESS_G8_UINT: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_X24_TYPELESS_G8_UINT; // island enum // gen:969566d58790
pub const DXGI_FORMAT_X32_TYPELESS_G8X24_UINT: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_X32_TYPELESS_G8X24_UINT; // island enum // gen:309857f7ecee
pub const DXGI_FORMAT_Y210: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_Y210; // island enum // gen:6e17fd7a0985
pub const DXGI_FORMAT_Y216: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_Y216; // island enum // gen:d1de0f1e0e69
pub const DXGI_FORMAT_Y410: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_Y410; // island enum // gen:f48ef3880164
pub const DXGI_FORMAT_Y416: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_Y416; // island enum // gen:6f738fc38905
pub const DXGI_FORMAT_YUY2: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_YUY2; // island enum // gen:546ebe0b0df7
pub const UINT_MAX: u32 = 4294967295; // comctl32-rust/src/prelude.rs // gen:1b06153cd4a1
pub const WICBitmapDitherTypeErrorDiffusion: WICBitmapDitherType = WICBitmapDitherType_WICBitmapDitherTypeErrorDiffusion; // island enum // gen:25f41f6c6c49
pub const WICBitmapPaletteTypeCustom: WICBitmapPaletteType = WICBitmapPaletteType_WICBitmapPaletteTypeCustom; // island enum // gen:2d5899de6c7f
pub const WICDdsTextureCube: WICDdsDimension = WICDdsDimension_WICDdsTextureCube; // island enum // gen:6a9ba62a0067
pub const __WINE_DBCL_TRACE: __wine_debug_class = 3; // activeds-rust/src/prelude.rs // gen:845fcd2ce5ae
extern "C" {
    pub fn calloc(arg1: ::core::ffi::c_uint, arg2: ::core::ffi::c_uint) -> *mut ::core::ffi::c_void; // msvcrt-sys/src/bindgen_i386.rs // gen:d3193c100ce5
    pub fn free(p: *mut c_void); // activeds-rust/src/prelude.rs // gen:0ad441c3c230
    pub fn malloc(size: usize) -> *mut c_void; // activeds-rust/src/prelude.rs // gen:86a212c6fd14
}
extern "system" {
    pub fn AcquireSRWLockExclusive(Lock: PRTL_SRWLOCK); // hnetcfg-rust/src/prelude.rs // gen:5acde4ded401
    pub fn CloseHandle(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:4a43278b42fd
    pub fn CreateCompatibleDC(hdc: HDC) -> HDC; // aclui-rust/src/types_i386.rs // gen:791328af02e4
    pub fn CreateFileW( arg1: LPCWSTR, arg2: DWORD, arg3: DWORD, arg4: LPSECURITY_ATTRIBUTES, arg5: DWORD, arg6: DWORD, arg7: HANDLE, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:90b2fdf62411
    pub fn CreateFontW( arg1: ::core::ffi::c_int, arg2: ::core::ffi::c_int, arg3: ::core::ffi::c_int, arg4: ::core::ffi::c_int, arg5: ::core::ffi::c_int, arg6: DWORD, arg7: DWORD, arg8: DWORD, arg9: DWORD, arg10: DWORD, arg11: DWORD, arg12: DWORD, arg13: DWORD, arg14: LPCWSTR, ) -> HFONT; // aclui-rust/src/types_i386.rs // gen:ec3a0ffd152a
    pub fn CreateThread( arg1: LPSECURITY_ATTRIBUTES, arg2: DWORD, arg3: LPTHREAD_START_ROUTINE, arg4: PVOID, arg5: DWORD, arg6: PDWORD, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:29214eec4ab3
    pub fn D3D10CreateDevice1( _: *mut IDXGIAdapter, _: ::core::ffi::c_uint, _: HMODULE, _: UINT, _: ::core::ffi::c_uint, _: UINT, _: *mut *mut ID3D10Device1, ) -> HRESULT; // d2d1-rust/src/prelude.rs // gen:52752a789292
    pub fn D3DCompile( data: *const ::core::ffi::c_void, data_size: SIZE_T, filename: *const ::core::ffi::c_char, defines: *const D3D_SHADER_MACRO, include: *mut ID3DInclude, entrypoint: *const ::core::ffi::c_char, target: *const ::core::ffi::c_char, sflags: UINT, eflags: UINT, shader: *mut *mut ID3DBlob, error_messages: *mut *mut ID3DBlob, ) -> HRESULT; // d2d1-rust/src/prelude.rs // gen:63d5eeb08c57
    pub fn D3DPreprocess( data: *const ::core::ffi::c_void, size: SIZE_T, filename: *const ::core::ffi::c_char, defines: *const D3D_SHADER_MACRO, include: *mut ID3DInclude, shader: *mut *mut ID3DBlob, error_messages: *mut *mut ID3DBlob, ) -> HRESULT; // d3dx9_36-rust/src/prelude.rs // gen:2858d93f88c6
    pub fn DeleteDC(arg1: HDC) -> BOOL; // aclui-rust/src/types_i386.rs // gen:879520c6bc24
    pub fn DeleteObject(arg1: HGDIOBJ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:000f9d795415
    pub fn FindResourceA(arg1: HMODULE, arg2: LPCSTR, arg3: LPCSTR) -> HRSRC; // aclui-rust/src/types_i386.rs // gen:651a45575f6c
    pub fn FindResourceW(arg1: HMODULE, arg2: LPCWSTR, arg3: LPCWSTR) -> HRSRC; // aclui-rust/src/types_i386.rs // gen:dfe1c91ccd15
    pub fn GetFileSize(arg1: HANDLE, arg2: PDWORD) -> DWORD; // aclui-rust/src/types_i386.rs // gen:8fafee364f22
    pub fn GetGlyphIndicesW( hdc: HDC, lpstr: LPCWSTR, c: ::core::ffi::c_int, pgi: LPWORD, fl: DWORD, ) -> DWORD; // aclui-rust/src/types_i386.rs // gen:5de6eeb423c8
    pub fn GetLastError() -> DWORD; // aclui-rust/src/types_i386.rs // gen:50e246193424
    pub fn GetSystemInfo(arg1: LPSYSTEM_INFO); // aclui-rust/src/types_i386.rs // gen:f081721b8f5f
    pub fn GetTextMetricsA(arg1: HDC, arg2: LPTEXTMETRICA) -> BOOL; // aclui-rust/src/types_i386.rs // gen:e7bca5d5de01
    pub fn GetTextMetricsW(arg1: HDC, arg2: LPTEXTMETRICW) -> BOOL; // aclui-rust/src/types_i386.rs // gen:8da3730fd8d4
    pub fn InitializeConditionVariable(ConditionVariable: PRTL_CONDITION_VARIABLE); // amstream-rust/src/prelude.rs // gen:4c84e5f85b18
    pub fn InitializeSRWLock(Lock: PRTL_SRWLOCK); // kernel32-vista-rust/src/sync.rs // gen:6cea4df118cd
    pub fn LoadResource(arg1: HINSTANCE, arg2: HRSRC) -> HGLOBAL; // aclui-rust/src/types_i386.rs // gen:d8e6509045a9
    pub fn LockResource(arg1: HGLOBAL) -> PVOID; // aclui-rust/src/types_i386.rs // gen:052ec03930d2
    pub fn MultiByteToWideChar( arg1: UINT, arg2: DWORD, arg3: LPCSTR, arg4: ::core::ffi::c_int, arg5: LPWSTR, arg6: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:364345b52ec2
    pub fn ReadFile( arg1: HANDLE, arg2: PVOID, arg3: DWORD, arg4: PDWORD, arg5: LPOVERLAPPED, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:49bda6930c6d
    pub fn ReleaseSRWLockExclusive(Lock: PRTL_SRWLOCK); // hnetcfg-rust/src/prelude.rs // gen:4a37ce31c74f
    pub fn RtlWaitOnAddress( arg1: *const ::core::ffi::c_void, arg2: *const ::core::ffi::c_void, arg3: SIZE_T, arg4: *const LARGE_INTEGER, ) -> NTSTATUS; // dsound-rust/src/types_i386.rs // gen:d95e183f64c3
    pub fn RtlWakeAddressAll(arg1: *const ::core::ffi::c_void); // dsound-rust/src/types_i386.rs // gen:9e416e5cef8e
    pub fn SelectObject(arg1: HDC, arg2: HGDIOBJ) -> HGDIOBJ; // aclui-rust/src/types_i386.rs // gen:6f8d653c63e8
    pub fn SizeofResource(arg1: HINSTANCE, arg2: HRSRC) -> DWORD; // aclui-rust/src/types_i386.rs // gen:c7c25cdaea0f
    pub fn SleepConditionVariableSRW(ConditionVariable: PRTL_CONDITION_VARIABLE, Lock: PRTL_SRWLOCK, Timeout: DWORD, Flags: ULONG,) -> BOOL; // kernel32-vista-rust/src/sync.rs // gen:26be8f0fb299
    pub fn WICCreateImagingFactory_Proxy(SDKVersion: u32, ppIImagingFactory: *mut *mut IWICImagingFactory) -> HRESULT; // d3dx9_36-rust/src/prelude.rs // gen:42eed63f16cb
    pub fn WaitForSingleObject(hHandle: HANDLE, dwMilliseconds: DWORD) -> DWORD; // aclui-rust/src/types_i386.rs // gen:0d4f240a125e
    pub fn WakeAllConditionVariable(ConditionVariable: PRTL_CONDITION_VARIABLE); // amstream-rust/src/prelude.rs // gen:a8616d18f046
    pub fn WakeConditionVariable(ConditionVariable: PRTL_CONDITION_VARIABLE); // amstream-rust/src/prelude.rs // gen:6b264015ba50
    pub fn WideCharToMultiByte( arg1: UINT, arg2: DWORD, arg3: LPCWSTR, arg4: ::core::ffi::c_int, arg5: LPSTR, arg6: ::core::ffi::c_int, arg7: LPCSTR, arg8: LPBOOL, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:0e129f7cfff2
    pub fn lstrcpyA(lpString1: LPSTR, lpString2: LPCSTR) -> LPSTR; // aclui-rust/src/types_i386.rs // gen:035558f8c98c
    pub fn lstrcpyW(lpString1: LPWSTR, lpString2: LPCWSTR) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:eea6eb419b40
    pub fn lstrlenW(arg1: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:244f3df56f54
}
// ==== end port resolve ====

// ==== port resolve: cross-TU definitions (generated) ====
pub use crate::d3dx10_43::texture::create_d3d_texture;
pub use crate::d3dx10_43::texture::get_image_info;
pub use crate::d3dx10_43::texture::init_load_info;
pub use crate::d3dx10_43::texture::load_texture_data;
// ==== end cross-TU definitions ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfExW, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, RtlUnicodeStringPrintf, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbLengthW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfExW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCbLengthW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};
pub use conutils_h::{AnsiText, Binary, CON_STREAM, CON_STREAM_MODE, CON_WRITE_FUNC, ConInitStdStreams, ConInitStdStreamsAndMode, ConMsgPrintf, ConMsgPuts, ConPrintf, ConPrintfV, ConPuts, ConResMsgPrintf, ConResMsgPrintfEx, ConResPrintf, ConResPrintfEx, ConResPrintfV, ConResPuts, ConResPutsEx, ConSetThreadUILanguage, ConStdStreamsSetCacheCodePage, ConStreamGetOSHandle, ConStreamInit, ConStreamInitEx, ConStreamSetCacheCodePage, ConStreamSetMode, ConStreamSetOSHandle, ConStreamWrite, ConWrite, INVALID_CP, K32LoadStringW, PCON_STREAM, StdErr, StdIn, StdOut, UTF16Text, UTF8Text, WideText, csStdErr, csStdIn, csStdOut};
pub use winelist_rust::{list_add_after, list_add_before, list_add_head, list_add_tail, list_count, list_empty, list_head, list_init, list_move_head, list_move_tail, list_next, list_prev, list_remove, list_tail};

// ==== port facts: constants evaluated by clang from the C headers (generated -- `rustconv port resolve`) ====
// ==== end port facts ====

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// CONDITION_VARIABLE: c2rust, async.c
pub type CONDITION_VARIABLE = RTL_CONDITION_VARIABLE;
// SRWLOCK: c2rust, async.c
pub type SRWLOCK = RTL_SRWLOCK;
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
    ) -> ::core::ffi::c_int; // async.c
}
extern "system" {
    pub fn D3D10CreateDeviceAndSwapChain1(
        adapter: *mut IDXGIAdapter,
        driver_type: D3D10_DRIVER_TYPE,
        swrast: HMODULE,
        flags: UINT,
        feature_level: D3D10_FEATURE_LEVEL1,
        sdk_version: UINT,
        swapchain_desc: *mut DXGI_SWAP_CHAIN_DESC,
        swapchain: *mut *mut IDXGISwapChain,
        device: *mut *mut ID3D10Device1,
    ) -> HRESULT; // d3dx10_43_main.c
    pub fn D3D10CreateEffectFromMemory(
        data: *mut ::core::ffi::c_void,
        data_size: SIZE_T,
        flags: UINT,
        device: *mut ID3D10Device,
        effect_pool: *mut ID3D10EffectPool,
        effect: *mut *mut ID3D10Effect,
    ) -> HRESULT; // compiler.c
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
pub static GUID_ContainerFormatBmp: GUID = GUID { Data1: 0x0af1d87e, Data2: 0xfcfe, Data3: 0x4188, Data4: [0xbd, 0xeb, 0xa7, 0x90, 0x64, 0x71, 0xcb, 0xe3] };
#[no_mangle]
pub static GUID_ContainerFormatDds: GUID = GUID { Data1: 0x9967cb95, Data2: 0x2e85, Data3: 0x4ac8, Data4: [0x8c, 0xa2, 0x83, 0xd7, 0xcc, 0xd4, 0x25, 0xc9] };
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
pub static GUID_WICPixelFormat128bppRGBAFloat: GUID = GUID { Data1: 0x6fddc324, Data2: 0x4e03, Data3: 0x4bfe, Data4: [0xb1, 0x85, 0x3d, 0x77, 0x76, 0x8d, 0xc9, 0x19] };
#[no_mangle]
pub static GUID_WICPixelFormat16bppBGR565: GUID = GUID { Data1: 0x6fddc324, Data2: 0x4e03, Data3: 0x4bfe, Data4: [0xb1, 0x85, 0x3d, 0x77, 0x76, 0x8d, 0xc9, 0x0a] };
#[no_mangle]
pub static GUID_WICPixelFormat16bppBGRA5551: GUID = GUID { Data1: 0x05ec7c2b, Data2: 0xf1e6, Data3: 0x4961, Data4: [0xad, 0x46, 0xe1, 0xcc, 0x81, 0x0a, 0x87, 0xd2] };
#[no_mangle]
pub static GUID_WICPixelFormat16bppGray: GUID = GUID { Data1: 0x6fddc324, Data2: 0x4e03, Data3: 0x4bfe, Data4: [0xb1, 0x85, 0x3d, 0x77, 0x76, 0x8d, 0xc9, 0x0b] };
#[no_mangle]
pub static GUID_WICPixelFormat16bppGrayHalf: GUID = GUID { Data1: 0x6fddc324, Data2: 0x4e03, Data3: 0x4bfe, Data4: [0xb1, 0x85, 0x3d, 0x77, 0x76, 0x8d, 0xc9, 0x3e] };
#[no_mangle]
pub static GUID_WICPixelFormat32bppBGR: GUID = GUID { Data1: 0x6fddc324, Data2: 0x4e03, Data3: 0x4bfe, Data4: [0xb1, 0x85, 0x3d, 0x77, 0x76, 0x8d, 0xc9, 0x0e] };
#[no_mangle]
pub static GUID_WICPixelFormat32bppBGRA: GUID = GUID { Data1: 0x6fddc324, Data2: 0x4e03, Data3: 0x4bfe, Data4: [0xb1, 0x85, 0x3d, 0x77, 0x76, 0x8d, 0xc9, 0x0f] };
#[no_mangle]
pub static GUID_WICPixelFormat32bppGrayFloat: GUID = GUID { Data1: 0x6fddc324, Data2: 0x4e03, Data3: 0x4bfe, Data4: [0xb1, 0x85, 0x3d, 0x77, 0x76, 0x8d, 0xc9, 0x11] };
#[no_mangle]
pub static GUID_WICPixelFormat32bppRGBA: GUID = GUID { Data1: 0xf5c7ad2d, Data2: 0x6a8d, Data3: 0x43dd, Data4: [0xa7, 0xa8, 0xa2, 0x99, 0x35, 0x26, 0x1a, 0xe9] };
#[no_mangle]
pub static GUID_WICPixelFormat32bppRGBA1010102: GUID = GUID { Data1: 0x25238d72, Data2: 0xfcf9, Data3: 0x4522, Data4: [0xb5, 0x14, 0x55, 0x78, 0xe5, 0xad, 0x55, 0xe0] };
#[no_mangle]
pub static GUID_WICPixelFormat32bppRGBA1010102XR: GUID = GUID { Data1: 0x00de6b9a, Data2: 0xc101, Data3: 0x434b, Data4: [0xb5, 0x02, 0xd0, 0x16, 0x5e, 0xe1, 0x12, 0x2c] };
#[no_mangle]
pub static GUID_WICPixelFormat64bppRGBA: GUID = GUID { Data1: 0x6fddc324, Data2: 0x4e03, Data3: 0x4bfe, Data4: [0xb1, 0x85, 0x3d, 0x77, 0x76, 0x8d, 0xc9, 0x16] };
#[no_mangle]
pub static GUID_WICPixelFormat64bppRGBAHalf: GUID = GUID { Data1: 0x6fddc324, Data2: 0x4e03, Data3: 0x4bfe, Data4: [0xb1, 0x85, 0x3d, 0x77, 0x76, 0x8d, 0xc9, 0x3a] };
#[no_mangle]
pub static GUID_WICPixelFormat8bppAlpha: GUID = GUID { Data1: 0xe6cd0116, Data2: 0xeeba, Data3: 0x4161, Data4: [0xaa, 0x85, 0x27, 0xdd, 0x9f, 0xb3, 0xa8, 0x95] };
#[no_mangle]
pub static GUID_WICPixelFormat8bppGray: GUID = GUID { Data1: 0x6fddc324, Data2: 0x4e03, Data3: 0x4bfe, Data4: [0xb1, 0x85, 0x3d, 0x77, 0x76, 0x8d, 0xc9, 0x08] };
#[no_mangle]
pub static GUID_WICPixelFormat96bppRGBFloat: GUID = GUID { Data1: 0xe3fed78f, Data2: 0xe8db, Data3: 0x4acf, Data4: [0x84, 0xc1, 0xe9, 0x7f, 0x61, 0x36, 0xb3, 0x27] };
#[no_mangle]
pub static GUID_WICPixelFormatBlackWhite: GUID = GUID { Data1: 0x6fddc324, Data2: 0x4e03, Data3: 0x4bfe, Data4: [0xb1, 0x85, 0x3d, 0x77, 0x76, 0x8d, 0xc9, 0x05] };
// ==== end INITGUID storage ====

// ==== port macros: SDK header macros, lowered from the preprocessor's own expansion (generated -- re-run `rustconv port macros`) ====
pub const D3D10_ERROR_FILE_NOT_FOUND: HRESULT = ((0x88790002u32) as HRESULT); // gen:37065db73409
pub const D3D_COMPILE_STANDARD_FILE_INCLUDE: *mut ID3DInclude = 0x1usize as *mut ID3DInclude; // gen:1b8d79ed14e2
pub const E_FAIL: HRESULT = ((0x80004005u32) as HRESULT); // gen:1275c1cb9e8d
pub const E_INVALIDARG: HRESULT = ((0x80070057u32) as HRESULT); // gen:cd8a52171603
pub const E_NOINTERFACE: HRESULT = ((0x80004002u32) as HRESULT); // gen:80daa5b2ffa6
pub const E_NOTIMPL: HRESULT = ((0x80004001u32) as HRESULT); // gen:cbf314acc21c
pub const E_OUTOFMEMORY: HRESULT = ((0x8007000Eu32) as HRESULT); // gen:98bee37aa995
#[inline] // gen:8b1a92755e9b
pub unsafe fn ID3D10Blob_GetBufferPointer(This: *mut ID3D10Blob) -> *mut ::core::ffi::c_void { ((*(*This).lpVtbl).GetBufferPointer.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:0a226cf4aca8
pub unsafe fn ID3D10Blob_GetBufferSize(This: *mut ID3D10Blob) -> SIZE_T { ((*(*This).lpVtbl).GetBufferSize.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:d64d77f90ff9
pub unsafe fn ID3D10Blob_Release(This: *mut ID3D10Blob) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:4ab2008b2f24
pub unsafe fn ID3D10Device_AddRef(This: *mut ID3D10Device) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:ad6b6c13067c
pub unsafe fn ID3D10Device_CreateTexture2D(This: *mut ID3D10Device, pDesc: *const D3D10_TEXTURE2D_DESC, pInitialData: *const D3D10_SUBRESOURCE_DATA, ppTexture2D: *mut *mut ID3D10Texture2D) -> HRESULT { ((*(*This).lpVtbl).CreateTexture2D.unwrap_unchecked())(This, pDesc, pInitialData, ppTexture2D) } // widl C wrapper
#[inline] // gen:8bd32c4a7ebb
pub unsafe fn ID3D10Device_GSSetConstantBuffers(This: *mut ID3D10Device, StartSlot: UINT, NumBuffers: UINT, ppConstantBuffers: *const *mut ID3D10Buffer) { ((*(*This).lpVtbl).GSSetConstantBuffers.unwrap_unchecked())(This, StartSlot, NumBuffers, ppConstantBuffers) } // widl C wrapper
#[inline] // gen:d93045739f09
pub unsafe fn ID3D10Device_GSSetSamplers(This: *mut ID3D10Device, StartSlot: UINT, NumSamplers: UINT, ppSamplers: *const *mut ID3D10SamplerState) { ((*(*This).lpVtbl).GSSetSamplers.unwrap_unchecked())(This, StartSlot, NumSamplers, ppSamplers) } // widl C wrapper
#[inline] // gen:ec015d8ba799
pub unsafe fn ID3D10Device_GSSetShader(This: *mut ID3D10Device, pShader: *mut ID3D10GeometryShader) { ((*(*This).lpVtbl).GSSetShader.unwrap_unchecked())(This, pShader) } // widl C wrapper
#[inline] // gen:5086dd36ee6a
pub unsafe fn ID3D10Device_GSSetShaderResources(This: *mut ID3D10Device, StartSlot: UINT, NumViews: UINT, ppShaderResourceViews: *const *mut ID3D10ShaderResourceView) { ((*(*This).lpVtbl).GSSetShaderResources.unwrap_unchecked())(This, StartSlot, NumViews, ppShaderResourceViews) } // widl C wrapper
#[inline] // gen:9b96d1427592
pub unsafe fn ID3D10Device_IASetIndexBuffer(This: *mut ID3D10Device, pIndexBuffer: *mut ID3D10Buffer, Format: DXGI_FORMAT, Offset: UINT) { ((*(*This).lpVtbl).IASetIndexBuffer.unwrap_unchecked())(This, pIndexBuffer, Format, Offset) } // widl C wrapper
#[inline] // gen:91c87b9ff9d5
pub unsafe fn ID3D10Device_IASetInputLayout(This: *mut ID3D10Device, pInputLayout: *mut ID3D10InputLayout) { ((*(*This).lpVtbl).IASetInputLayout.unwrap_unchecked())(This, pInputLayout) } // widl C wrapper
#[inline] // gen:852600cc6315
pub unsafe fn ID3D10Device_IASetVertexBuffers(This: *mut ID3D10Device, StartSlot: UINT, NumBuffers: UINT, ppVertexBuffers: *const *mut ID3D10Buffer, pStrides: *const UINT, pOffsets: *const UINT) { ((*(*This).lpVtbl).IASetVertexBuffers.unwrap_unchecked())(This, StartSlot, NumBuffers, ppVertexBuffers, pStrides, pOffsets) } // widl C wrapper
#[inline] // gen:775843ebe5e5
pub unsafe fn ID3D10Device_OMSetBlendState(This: *mut ID3D10Device, pBlendState: *mut ID3D10BlendState, BlendFactor: *const FLOAT, SampleMask: UINT) { ((*(*This).lpVtbl).OMSetBlendState.unwrap_unchecked())(This, pBlendState, BlendFactor, SampleMask) } // widl C wrapper
#[inline] // gen:5b9b1f9cb2a5
pub unsafe fn ID3D10Device_OMSetDepthStencilState(This: *mut ID3D10Device, pDepthStencilState: *mut ID3D10DepthStencilState, StencilRef: UINT) { ((*(*This).lpVtbl).OMSetDepthStencilState.unwrap_unchecked())(This, pDepthStencilState, StencilRef) } // widl C wrapper
#[inline] // gen:2b1a671669cf
pub unsafe fn ID3D10Device_OMSetRenderTargets(This: *mut ID3D10Device, NumViews: UINT, ppRenderTargetViews: *const *mut ID3D10RenderTargetView, pDepthStencilView: *mut ID3D10DepthStencilView) { ((*(*This).lpVtbl).OMSetRenderTargets.unwrap_unchecked())(This, NumViews, ppRenderTargetViews, pDepthStencilView) } // widl C wrapper
#[inline] // gen:744216b167c9
pub unsafe fn ID3D10Device_PSSetConstantBuffers(This: *mut ID3D10Device, StartSlot: UINT, NumBuffers: UINT, ppConstantBuffers: *const *mut ID3D10Buffer) { ((*(*This).lpVtbl).PSSetConstantBuffers.unwrap_unchecked())(This, StartSlot, NumBuffers, ppConstantBuffers) } // widl C wrapper
#[inline] // gen:7885d8dd429b
pub unsafe fn ID3D10Device_PSSetSamplers(This: *mut ID3D10Device, StartSlot: UINT, NumSamplers: UINT, ppSamplers: *const *mut ID3D10SamplerState) { ((*(*This).lpVtbl).PSSetSamplers.unwrap_unchecked())(This, StartSlot, NumSamplers, ppSamplers) } // widl C wrapper
#[inline] // gen:4752e2bbe0f3
pub unsafe fn ID3D10Device_PSSetShader(This: *mut ID3D10Device, pPixelShader: *mut ID3D10PixelShader) { ((*(*This).lpVtbl).PSSetShader.unwrap_unchecked())(This, pPixelShader) } // widl C wrapper
#[inline] // gen:af162a8ccf7a
pub unsafe fn ID3D10Device_PSSetShaderResources(This: *mut ID3D10Device, StartSlot: UINT, NumViews: UINT, ppShaderResourceViews: *const *mut ID3D10ShaderResourceView) { ((*(*This).lpVtbl).PSSetShaderResources.unwrap_unchecked())(This, StartSlot, NumViews, ppShaderResourceViews) } // widl C wrapper
#[inline] // gen:51ec7be1f0f7
pub unsafe fn ID3D10Device_QueryInterface(This: *mut ID3D10Device, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:09dba889a912
pub unsafe fn ID3D10Device_RSSetState(This: *mut ID3D10Device, pRasterizerState: *mut ID3D10RasterizerState) { ((*(*This).lpVtbl).RSSetState.unwrap_unchecked())(This, pRasterizerState) } // widl C wrapper
#[inline] // gen:15a430610300
pub unsafe fn ID3D10Device_Release(This: *mut ID3D10Device) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:21ff4bef8a42
pub unsafe fn ID3D10Device_SOSetTargets(This: *mut ID3D10Device, NumBuffers: UINT, ppSOTargets: *const *mut ID3D10Buffer, pOffsets: *const UINT) { ((*(*This).lpVtbl).SOSetTargets.unwrap_unchecked())(This, NumBuffers, ppSOTargets, pOffsets) } // widl C wrapper
#[inline] // gen:2c72d7dff30f
pub unsafe fn ID3D10Device_SetPredication(This: *mut ID3D10Device, pPredicate: *mut ID3D10Predicate, PredicateValue: BOOL) { ((*(*This).lpVtbl).SetPredication.unwrap_unchecked())(This, pPredicate, PredicateValue) } // widl C wrapper
#[inline] // gen:ae56412e153f
pub unsafe fn ID3D10Device_VSSetConstantBuffers(This: *mut ID3D10Device, StartSlot: UINT, NumBuffers: UINT, ppConstantBuffers: *const *mut ID3D10Buffer) { ((*(*This).lpVtbl).VSSetConstantBuffers.unwrap_unchecked())(This, StartSlot, NumBuffers, ppConstantBuffers) } // widl C wrapper
#[inline] // gen:2eb9b8fa39d0
pub unsafe fn ID3D10Device_VSSetSamplers(This: *mut ID3D10Device, StartSlot: UINT, NumSamplers: UINT, ppSamplers: *const *mut ID3D10SamplerState) { ((*(*This).lpVtbl).VSSetSamplers.unwrap_unchecked())(This, StartSlot, NumSamplers, ppSamplers) } // widl C wrapper
#[inline] // gen:c69bf15fe82c
pub unsafe fn ID3D10Device_VSSetShader(This: *mut ID3D10Device, pVertexShader: *mut ID3D10VertexShader) { ((*(*This).lpVtbl).VSSetShader.unwrap_unchecked())(This, pVertexShader) } // widl C wrapper
#[inline] // gen:09722fd0a76d
pub unsafe fn ID3D10Device_VSSetShaderResources(This: *mut ID3D10Device, StartSlot: UINT, NumViews: UINT, ppShaderResourceViews: *const *mut ID3D10ShaderResourceView) { ((*(*This).lpVtbl).VSSetShaderResources.unwrap_unchecked())(This, StartSlot, NumViews, ppShaderResourceViews) } // widl C wrapper
#[inline] // gen:47603338851b
pub unsafe fn ID3DX10DataLoader_Decompress(This: *mut ID3DX10DataLoader, data: *mut *mut ::core::ffi::c_void, bytes: *mut SIZE_T) -> HRESULT { ((*(*This).lpVtbl).Decompress.unwrap_unchecked())(This, data, bytes) } // widl C wrapper
#[inline] // gen:09cbcfbab37d
pub unsafe fn ID3DX10DataLoader_Destroy(This: *mut ID3DX10DataLoader) -> HRESULT { ((*(*This).lpVtbl).Destroy.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:0f23392fb11a
pub unsafe fn ID3DX10DataLoader_Load(This: *mut ID3DX10DataLoader) -> HRESULT { ((*(*This).lpVtbl).Load.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:cfc5374fa2f1
pub unsafe fn ID3DX10DataProcessor_CreateDeviceObject(This: *mut ID3DX10DataProcessor, dataobject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).CreateDeviceObject.unwrap_unchecked())(This, dataobject) } // widl C wrapper
#[inline] // gen:39e54268750a
pub unsafe fn ID3DX10DataProcessor_Destroy(This: *mut ID3DX10DataProcessor) -> HRESULT { ((*(*This).lpVtbl).Destroy.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:61687f4a4e37
pub unsafe fn ID3DX10DataProcessor_Process(This: *mut ID3DX10DataProcessor, data: *mut ::core::ffi::c_void, bytes: SIZE_T) -> HRESULT { ((*(*This).lpVtbl).Process.unwrap_unchecked())(This, data, bytes) } // widl C wrapper
#[inline] // gen:f535570add5e
pub unsafe fn ID3DX10Font_DrawTextW(This: *mut ID3DX10Font, sprite: *mut ID3DX10Sprite, text: *const WCHAR, count: INT, rect: *mut RECT, format: UINT, color: D3DXCOLOR) -> INT { ((*(*This).lpVtbl).DrawTextW.unwrap_unchecked())(This, sprite, text, count, rect, format, color) } // widl C wrapper
#[inline] // gen:8044b61423ae
pub unsafe fn ID3DX10Font_PreloadGlyphs(This: *mut ID3DX10Font, first: UINT, last: UINT) -> HRESULT { ((*(*This).lpVtbl).PreloadGlyphs.unwrap_unchecked())(This, first, last) } // widl C wrapper
#[inline] // gen:e3164ffab116
pub unsafe fn ID3DX10Font_PreloadTextW(This: *mut ID3DX10Font, text: *const WCHAR, count: INT) -> HRESULT { ((*(*This).lpVtbl).PreloadTextW.unwrap_unchecked())(This, text, count) } // widl C wrapper
#[inline] // gen:29c1157fa4ec
pub unsafe fn ID3DX10ThreadPump_AddRef(This: *mut ID3DX10ThreadPump) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:46930bdaafb1
pub unsafe fn ID3DX10ThreadPump_AddWorkItem(This: *mut ID3DX10ThreadPump, loader: *mut ID3DX10DataLoader, processor: *mut ID3DX10DataProcessor, result: *mut HRESULT, object: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).AddWorkItem.unwrap_unchecked())(This, loader, processor, result, object) } // widl C wrapper
#[inline] // gen:9f46bc3e374e
pub unsafe fn ID3DX10ThreadPump_ProcessDeviceWorkItems(This: *mut ID3DX10ThreadPump, count: UINT) -> HRESULT { ((*(*This).lpVtbl).ProcessDeviceWorkItems.unwrap_unchecked())(This, count) } // widl C wrapper
#[inline] // gen:842c1e0ca416
pub unsafe fn ID3DX10ThreadPump_Release(This: *mut ID3DX10ThreadPump) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:6ad0b58c268c
pub unsafe fn IUnknown_AddRef(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:84b097ec9267
pub unsafe fn IWICBitmapDecoder_GetContainerFormat(This: *mut IWICBitmapDecoder, pguidContainerFormat: *mut GUID) -> HRESULT { ((*(*This).lpVtbl).GetContainerFormat.unwrap_unchecked())(This, pguidContainerFormat) } // widl C wrapper
#[inline] // gen:dd4a74bf8418
pub unsafe fn IWICBitmapDecoder_GetFrame(This: *mut IWICBitmapDecoder, index: UINT, ppIBitmapFrame: *mut *mut IWICBitmapFrameDecode) -> HRESULT { ((*(*This).lpVtbl).GetFrame.unwrap_unchecked())(This, index, ppIBitmapFrame) } // widl C wrapper
#[inline] // gen:9cf2a78ab8de
pub unsafe fn IWICBitmapDecoder_GetFrameCount(This: *mut IWICBitmapDecoder, pCount: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).GetFrameCount.unwrap_unchecked())(This, pCount) } // widl C wrapper
#[inline] // gen:f8944cba27e8
pub unsafe fn IWICBitmapDecoder_QueryInterface(This: *mut IWICBitmapDecoder, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:cda13a53e851
pub unsafe fn IWICBitmapDecoder_Release(This: *mut IWICBitmapDecoder) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:e73ad01cc770
pub unsafe fn IWICBitmapFrameDecode_CopyPixels(This: *mut IWICBitmapFrameDecode, prc: *const WICRect, cbStride: UINT, cbBufferSize: UINT, pbBuffer: *mut BYTE) -> HRESULT { ((*(*This).lpVtbl).CopyPixels.unwrap_unchecked())(This, prc, cbStride, cbBufferSize, pbBuffer) } // widl C wrapper
#[inline] // gen:1ac135bc99fc
pub unsafe fn IWICBitmapFrameDecode_GetPixelFormat(This: *mut IWICBitmapFrameDecode, pPixelFormat: *mut WICPixelFormatGUID) -> HRESULT { ((*(*This).lpVtbl).GetPixelFormat.unwrap_unchecked())(This, pPixelFormat) } // widl C wrapper
#[inline] // gen:bd6f2d026dc7
pub unsafe fn IWICBitmapFrameDecode_GetSize(This: *mut IWICBitmapFrameDecode, puiWidth: *mut UINT, puiHeight: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).GetSize.unwrap_unchecked())(This, puiWidth, puiHeight) } // widl C wrapper
#[inline] // gen:e774d4885cf7
pub unsafe fn IWICBitmapFrameDecode_QueryInterface(This: *mut IWICBitmapFrameDecode, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:b98e508f5830
pub unsafe fn IWICBitmapFrameDecode_Release(This: *mut IWICBitmapFrameDecode) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:a2e146532330
pub unsafe fn IWICDdsDecoder_GetFrame(This: *mut IWICDdsDecoder, arrayIndex: UINT, mipLevel: UINT, sliceIndex: UINT, bitmapFrame: *mut *mut IWICBitmapFrameDecode) -> HRESULT { ((*(*This).lpVtbl).GetFrame.unwrap_unchecked())(This, arrayIndex, mipLevel, sliceIndex, bitmapFrame) } // widl C wrapper
#[inline] // gen:afaa8bf8079d
pub unsafe fn IWICDdsDecoder_GetParameters(This: *mut IWICDdsDecoder, parameters: *mut WICDdsParameters) -> HRESULT { ((*(*This).lpVtbl).GetParameters.unwrap_unchecked())(This, parameters) } // widl C wrapper
#[inline] // gen:745f544e9c1e
pub unsafe fn IWICDdsDecoder_Release(This: *mut IWICDdsDecoder) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:fb0d8f70c93e
pub unsafe fn IWICDdsFrameDecode_CopyBlocks(This: *mut IWICDdsFrameDecode, boundsInBlocks: *const WICRect, stride: UINT, bufferSize: UINT, buffer: *mut BYTE) -> HRESULT { ((*(*This).lpVtbl).CopyBlocks.unwrap_unchecked())(This, boundsInBlocks, stride, bufferSize, buffer) } // widl C wrapper
#[inline] // gen:e514b0c7401f
pub unsafe fn IWICDdsFrameDecode_GetFormatInfo(This: *mut IWICDdsFrameDecode, formatInfo: *mut WICDdsFormatInfo) -> HRESULT { ((*(*This).lpVtbl).GetFormatInfo.unwrap_unchecked())(This, formatInfo) } // widl C wrapper
#[inline] // gen:5b6c40c38199
pub unsafe fn IWICDdsFrameDecode_GetSizeInBlocks(This: *mut IWICDdsFrameDecode, widthInBlocks: *mut UINT, heightInBlocks: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).GetSizeInBlocks.unwrap_unchecked())(This, widthInBlocks, heightInBlocks) } // widl C wrapper
#[inline] // gen:3b59b56943df
pub unsafe fn IWICDdsFrameDecode_Release(This: *mut IWICDdsFrameDecode) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:436895d07ffc
pub unsafe fn IWICFormatConverter_CanConvert(This: *mut IWICFormatConverter, srcPixelFormat: REFWICPixelFormatGUID, dstPixelFormat: REFWICPixelFormatGUID, pfCanConvert: *mut BOOL) -> HRESULT { ((*(*This).lpVtbl).CanConvert.unwrap_unchecked())(This, srcPixelFormat, dstPixelFormat, pfCanConvert) } // widl C wrapper
#[inline] // gen:180f38227827
pub unsafe fn IWICFormatConverter_CopyPixels(This: *mut IWICFormatConverter, prc: *const WICRect, cbStride: UINT, cbBufferSize: UINT, pbBuffer: *mut BYTE) -> HRESULT { ((*(*This).lpVtbl).CopyPixels.unwrap_unchecked())(This, prc, cbStride, cbBufferSize, pbBuffer) } // widl C wrapper
#[inline] // gen:51577f39626f
pub unsafe fn IWICFormatConverter_Initialize(This: *mut IWICFormatConverter, pISource: *mut IWICBitmapSource, dstFormat: REFWICPixelFormatGUID, dither: WICBitmapDitherType, pIPalette: *mut IWICPalette, alphaThresholdPercent: f64, paletteTranslate: WICBitmapPaletteType) -> HRESULT { ((*(*This).lpVtbl).Initialize.unwrap_unchecked())(This, pISource, dstFormat, dither, pIPalette, alphaThresholdPercent, paletteTranslate) } // widl C wrapper
#[inline] // gen:320b750ad65a
pub unsafe fn IWICFormatConverter_Release(This: *mut IWICFormatConverter) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:537a2d9e50a9
pub unsafe fn IWICImagingFactory_CreateDecoderFromStream(This: *mut IWICImagingFactory, pIStream: *mut IStream, pguidVendor: *const GUID, metadataOptions: WICDecodeOptions, ppIDecoder: *mut *mut IWICBitmapDecoder) -> HRESULT { ((*(*This).lpVtbl).CreateDecoderFromStream.unwrap_unchecked())(This, pIStream, pguidVendor, metadataOptions, ppIDecoder) } // widl C wrapper
#[inline] // gen:c64673768bfe
pub unsafe fn IWICImagingFactory_CreateFormatConverter(This: *mut IWICImagingFactory, ppIFormatConverter: *mut *mut IWICFormatConverter) -> HRESULT { ((*(*This).lpVtbl).CreateFormatConverter.unwrap_unchecked())(This, ppIFormatConverter) } // widl C wrapper
#[inline] // gen:6827ba4de54b
pub unsafe fn IWICImagingFactory_CreateStream(This: *mut IWICImagingFactory, ppIWICStream: *mut *mut IWICStream) -> HRESULT { ((*(*This).lpVtbl).CreateStream.unwrap_unchecked())(This, ppIWICStream) } // widl C wrapper
#[inline] // gen:614c46b7ebe1
pub unsafe fn IWICImagingFactory_Release(This: *mut IWICImagingFactory) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:144565a16a42
pub unsafe fn IWICStream_InitializeFromMemory(This: *mut IWICStream, pbBuffer: *mut BYTE, cbBufferSize: DWORD) -> HRESULT { ((*(*This).lpVtbl).InitializeFromMemory.unwrap_unchecked())(This, pbBuffer, cbBufferSize) } // widl C wrapper
#[inline] // gen:c66ad82984e1
pub unsafe fn IWICStream_Release(This: *mut IWICStream) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
pub type REFIID = *const IID; // gen:c79168ffaea6
pub const RT_BITMAP: ULONG_PTR = ((((2) as WORD)) as ULONG_PTR); // gen:105a2388bcd0
pub const RT_RCDATA: ULONG_PTR = ((((10) as WORD)) as ULONG_PTR); // gen:dcc6ad98f6ac
pub const S_FALSE: HRESULT = ((1) as HRESULT); // gen:b1b8213e7dac
pub const S_OK: HRESULT = ((0) as HRESULT); // gen:9969a2c48b97
// ==== end SDK header macros ====
