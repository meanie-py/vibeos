//! dxgi-rust prelude — the single import surface the translated modules use.
//! Bridges the bindgen `types` island and the translated C. Anything bindgen leaves out
//! (CRT, inlines, sibling-C externs, hand-transcribed consts) is declared here ONCE.
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

pub use crate::types::*;
pub use core::ffi::{c_char, c_int, c_long, c_short, c_uchar, c_uint, c_ushort, c_void};
// C's `size_t`: bindgen spells it `usize` inline, so no island carries the name the C uses.
pub type size_t = usize;
// wine/wined3d.h's static inline helpers (sdk/lib/rust/wined3d-h): the integer ones by
// name, the struct-bound ones expanded here against this crate's island types.
pub use wined3d_h::{wined3d_bit_scan, wined3d_bound_range, wined3d_log2i};
wined3d_h::wined3d_inlines!();
// wine/wined3d.h `#define WINED3D_OK S_OK`, which the expansion above reads.
pub const WINED3D_OK: HRESULT = 0;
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
pub use win32macros_rust::{ALIGN_UP, ARRAYSIZE, ARRAY_SIZE, ASSERT, C_ASSERT, CopyMemory, DBG_TYPECHECK, DBG_UNREFERENCED_LOCAL_VARIABLE, DECLARE_CONST_UNICODE_STRING, DPRINT1, DWLP_DLGPROC, DWLP_MSGRESULT, DWLP_USER, ERR_ON, FAILED_UNEXPECTEDLY, FD_SET, FD_ZERO, FIELD_OFFSET, FIXME_ON, GET_WHEEL_DELTA_WPARAM, GET_X_LPARAM, GET_Y_LPARAM, GetAValue, GetBValue, GetGValue, GetRValue, HIBYTE, HIWORD, HRESULT_FROM_WIN32, HandleToUlong, IDE_SET_ADVANCE_PIO_MODE, IDE_SET_DEFAULT_PIO_MODE, IDE_SET_MWDMA_MODE, IDE_SET_SWDMA_MODE, IDE_SET_UDMA_MODE, INVALID_HANDLE_VALUE, IS_INTRESOURCE, InitializeObjectAttributes, IntToPtr, InterlockedCompareExchange, InterlockedCompareExchangePointer, InterlockedDecrement, InterlockedDecrement64, InterlockedExchange, InterlockedExchangePointer, InterlockedIncrement, InterlockedIncrement64, IsContainerPartition, IsEqualGUID, IsFTPartition, IsRecognizedPartition, LANGIDFROMLCID, LOBYTE, LOWORD, LongToHandle, LongToPtr, MAKEINTATOM, MAKEINTRESOURCEA, MAKEINTRESOURCEW, MAKELANGID, MAKELCID, MAKELONG, MAKEWORD, MoveMemory, PAGE_ROUND_UP, PRIMARYLANGID, PtrToInt, PtrToLong, PtrToUint, PtrToUlong, RGB, RGBA, RTL_CONSTANT_STRING, RTL_CONTAINS_FIELD, RTL_FIELD_SIZE, RTL_NUMBER_OF, RTL_NUMBER_OF_FIELD, RTL_SIZEOF_THROUGH_FIELD, RtlCopyMemory, RtlFillMemory, RtlGetProcessHeap, RtlMoveMemory, RtlSecureZeroMemory, RtlZeroMemory, SORTIDFROMLCID, SRB_STATUS, SUBLANGID, SecureZeroMemory, TRACE_ON, UIntToPtr, ULongToHandle, ULongToPtr, UNICODE_NULL, UNIMPLEMENTED_DBGBREAK, UNREACHABLE, UNREFERENCED_PARAMETER, UintToPtr, UlongToHandle, UlongToPtr, WARN_ON, WINE_ERR, WINE_ERR_, WINE_FIXME, WINE_FIXME_, WINE_TRACE, WINE_TRACE_, WINE_WARN, WINE_WARN_, ZeroMemory, __HRESULT_FROM_WIN32, __debugbreak, __p___argc, __p___argv, __p___wargv, __p__environ, __p__pgmptr, __p__wenviron, __p__wpgmptr, __wine_dprintf, __wine_is_debug_on, _byteswap_uint64, _byteswap_ulong, _byteswap_ushort, _countof, debugstr_a, debugstr_an, debugstr_fourcc, debugstr_guid, debugstr_time, debugstr_variant, debugstr_vt, debugstr_w, debugstr_wn, heap_alloc, heap_alloc_zero, heap_calloc, heap_free, heap_realloc, iswalnum, iswalpha, iswcntrl, iswdigit, iswgraph, iswlower, iswprint, iswpunct, iswspace, iswupper, iswxdigit, lrintf, strlenW, tolowerW, wide_bytes, wine_dbgstr_a, wine_dbgstr_fourcc, wine_dbgstr_guid, wine_dbgstr_longlong, wine_dbgstr_point, wine_dbgstr_rect, wine_dbgstr_variant, wine_dbgstr_vt, wine_dbgstr_w, wmemchr};
// <assert.h>-style `assert!`: win32macros_rust's, forwarded so it beats core's prelude `assert!`.
macro_rules! assert {
    ($($t:tt)*) => { ::win32macros_rust::assert!($($t)*) };
}

// The island re-exports the base NT identity: pub use ntdll_sys::nt::*;

// ==== port resolve: tree consensus (generated -- re-run `rustconv port resolve`) ====
pub const D3D12_COMMAND_LIST_TYPE_DIRECT: D3D12_COMMAND_LIST_TYPE = D3D12_COMMAND_LIST_TYPE_D3D12_COMMAND_LIST_TYPE_DIRECT; // island enum // gen:29fbcbfd17c2
pub const D3D12_RESOURCE_DIMENSION_TEXTURE2D: D3D12_RESOURCE_DIMENSION = D3D12_RESOURCE_DIMENSION_D3D12_RESOURCE_DIMENSION_TEXTURE2D; // island enum // gen:604b0286254a
pub const D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET: D3D12_RESOURCE_FLAGS = D3D12_RESOURCE_FLAGS_D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET; // island enum // gen:127f4e77027a
pub const D3D12_RESOURCE_STATE_COPY_SOURCE: D3D12_RESOURCE_STATES = D3D12_RESOURCE_STATES_D3D12_RESOURCE_STATE_COPY_SOURCE; // island enum // gen:bcae127a9411
pub const D3D12_TEXTURE_LAYOUT_UNKNOWN: D3D12_TEXTURE_LAYOUT = D3D12_TEXTURE_LAYOUT_D3D12_TEXTURE_LAYOUT_UNKNOWN; // island enum // gen:e01892dc026e
pub const D3D_FEATURE_LEVEL_10_0: D3D_FEATURE_LEVEL = D3D_FEATURE_LEVEL_D3D_FEATURE_LEVEL_10_0; // island enum // gen:99af4bfdc93b
pub const D3D_FEATURE_LEVEL_10_1: D3D_FEATURE_LEVEL = D3D_FEATURE_LEVEL_D3D_FEATURE_LEVEL_10_1; // island enum // gen:d527701cd766
pub const D3D_FEATURE_LEVEL_11_0: D3D_FEATURE_LEVEL = D3D_FEATURE_LEVEL_D3D_FEATURE_LEVEL_11_0; // island enum // gen:238e5d040a19
pub const D3D_FEATURE_LEVEL_11_1: D3D_FEATURE_LEVEL = D3D_FEATURE_LEVEL_D3D_FEATURE_LEVEL_11_1; // island enum // gen:e079d9312163
pub const D3D_FEATURE_LEVEL_12_0: D3D_FEATURE_LEVEL = D3D_FEATURE_LEVEL_D3D_FEATURE_LEVEL_12_0; // island enum // gen:b459eb0a8c7b
pub const D3D_FEATURE_LEVEL_12_1: D3D_FEATURE_LEVEL = D3D_FEATURE_LEVEL_D3D_FEATURE_LEVEL_12_1; // island enum // gen:ce4ae8afd3b4
pub const D3D_FEATURE_LEVEL_12_2: D3D_FEATURE_LEVEL = D3D_FEATURE_LEVEL_D3D_FEATURE_LEVEL_12_2; // island enum // gen:edae63935bed
pub const D3D_FEATURE_LEVEL_1_0_CORE: D3D_FEATURE_LEVEL = D3D_FEATURE_LEVEL_D3D_FEATURE_LEVEL_1_0_CORE; // island enum // gen:ef41146d5342
pub const D3D_FEATURE_LEVEL_9_1: D3D_FEATURE_LEVEL = D3D_FEATURE_LEVEL_D3D_FEATURE_LEVEL_9_1; // island enum // gen:5f584b9f8352
pub const D3D_FEATURE_LEVEL_9_2: D3D_FEATURE_LEVEL = D3D_FEATURE_LEVEL_D3D_FEATURE_LEVEL_9_2; // island enum // gen:57a6b5fdddd0
pub const D3D_FEATURE_LEVEL_9_3: D3D_FEATURE_LEVEL = D3D_FEATURE_LEVEL_D3D_FEATURE_LEVEL_9_3; // island enum // gen:4ca3b0990418
pub const DXGI_ALPHA_MODE_IGNORE: DXGI_ALPHA_MODE = DXGI_ALPHA_MODE_DXGI_ALPHA_MODE_IGNORE; // island enum // gen:81b7e8ecf795
pub const DXGI_ALPHA_MODE_UNSPECIFIED: DXGI_ALPHA_MODE = DXGI_ALPHA_MODE_DXGI_ALPHA_MODE_UNSPECIFIED; // island enum // gen:efadc8742265
pub const DXGI_COLOR_SPACE_RGB_FULL_G22_NONE_P709: DXGI_COLOR_SPACE_TYPE = DXGI_COLOR_SPACE_TYPE_DXGI_COLOR_SPACE_RGB_FULL_G22_NONE_P709; // island enum // gen:86beed72b7fc
pub const DXGI_DEVICE_LAYER_D3D10_DEVICE: dxgi_device_layer_id = dxgi_device_layer_id_DXGI_DEVICE_LAYER_D3D10_DEVICE; // island enum // gen:21659051c33c
pub const DXGI_FEATURE_PRESENT_ALLOW_TEARING: DXGI_FEATURE = DXGI_FEATURE_DXGI_FEATURE_PRESENT_ALLOW_TEARING; // island enum // gen:0c27774f89a2
pub const DXGI_FORMAT_A8_UNORM: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_A8_UNORM; // island enum // gen:76ab0d3ab708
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
pub const DXGI_FORMAT_NV12: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_NV12; // island enum // gen:0c52cc396a06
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
pub const DXGI_FORMAT_YUY2: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_YUY2; // island enum // gen:546ebe0b0df7
pub const DXGI_FRAME_LATENCY_MAX: dxgi_frame_latency = dxgi_frame_latency_DXGI_FRAME_LATENCY_MAX; // island enum // gen:146267b713bd
pub const DXGI_GPU_PREFERENCE_UNSPECIFIED: DXGI_GPU_PREFERENCE = DXGI_GPU_PREFERENCE_DXGI_GPU_PREFERENCE_UNSPECIFIED; // island enum // gen:03b006c729cb
pub const DXGI_MODE_SCALING_STRETCHED: DXGI_MODE_SCALING = DXGI_MODE_SCALING_DXGI_MODE_SCALING_STRETCHED; // island enum // gen:b6205c2df574
pub const DXGI_MODE_SCALING_UNSPECIFIED: DXGI_MODE_SCALING = DXGI_MODE_SCALING_DXGI_MODE_SCALING_UNSPECIFIED; // island enum // gen:2a2757c8455c
pub const DXGI_MODE_SCANLINE_ORDER_LOWER_FIELD_FIRST: DXGI_MODE_SCANLINE_ORDER = DXGI_MODE_SCANLINE_ORDER_DXGI_MODE_SCANLINE_ORDER_LOWER_FIELD_FIRST; // island enum // gen:b2e84174275c
pub const DXGI_MODE_SCANLINE_ORDER_PROGRESSIVE: DXGI_MODE_SCANLINE_ORDER = DXGI_MODE_SCANLINE_ORDER_DXGI_MODE_SCANLINE_ORDER_PROGRESSIVE; // island enum // gen:092dd8cf0590
pub const DXGI_MODE_SCANLINE_ORDER_UNSPECIFIED: DXGI_MODE_SCANLINE_ORDER = DXGI_MODE_SCANLINE_ORDER_DXGI_MODE_SCANLINE_ORDER_UNSPECIFIED; // island enum // gen:b422afff7ca2
pub const DXGI_SCALING_NONE: DXGI_SCALING = DXGI_SCALING_DXGI_SCALING_NONE; // island enum // gen:9813c54d8f9d
pub const DXGI_SCALING_STRETCH: DXGI_SCALING = DXGI_SCALING_DXGI_SCALING_STRETCH; // island enum // gen:ef8d66f77855
pub const DXGI_SWAP_CHAIN_COLOR_SPACE_SUPPORT_FLAG_PRESENT: DXGI_SWAP_CHAIN_COLOR_SPACE_SUPPORT_FLAG = DXGI_SWAP_CHAIN_COLOR_SPACE_SUPPORT_FLAG_DXGI_SWAP_CHAIN_COLOR_SPACE_SUPPORT_FLAG_PRESENT; // island enum // gen:a9a6a8cf0424
pub const DXGI_SWAP_CHAIN_FLAG_ALLOW_MODE_SWITCH: DXGI_SWAP_CHAIN_FLAG = DXGI_SWAP_CHAIN_FLAG_DXGI_SWAP_CHAIN_FLAG_ALLOW_MODE_SWITCH; // island enum // gen:8fb082e49556
pub const DXGI_SWAP_CHAIN_FLAG_FRAME_LATENCY_WAITABLE_OBJECT: DXGI_SWAP_CHAIN_FLAG = DXGI_SWAP_CHAIN_FLAG_DXGI_SWAP_CHAIN_FLAG_FRAME_LATENCY_WAITABLE_OBJECT; // island enum // gen:71266e226600
pub const DXGI_SWAP_CHAIN_FLAG_GDI_COMPATIBLE: DXGI_SWAP_CHAIN_FLAG = DXGI_SWAP_CHAIN_FLAG_DXGI_SWAP_CHAIN_FLAG_GDI_COMPATIBLE; // island enum // gen:3b28b75e2e4c
pub const DXGI_SWAP_EFFECT_DISCARD: DXGI_SWAP_EFFECT = DXGI_SWAP_EFFECT_DXGI_SWAP_EFFECT_DISCARD; // island enum // gen:8f5e26cb4aa2
pub const DXGI_SWAP_EFFECT_FLIP_DISCARD: DXGI_SWAP_EFFECT = DXGI_SWAP_EFFECT_DXGI_SWAP_EFFECT_FLIP_DISCARD; // island enum // gen:66df43b7dcf3
pub const DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL: DXGI_SWAP_EFFECT = DXGI_SWAP_EFFECT_DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL; // island enum // gen:521407dac0ed
pub const DXGI_SWAP_EFFECT_SEQUENTIAL: DXGI_SWAP_EFFECT = DXGI_SWAP_EFFECT_DXGI_SWAP_EFFECT_SEQUENTIAL; // island enum // gen:a4b0188fd09f
pub const LONG_MAX: u32 = 2147483647; // msi-rust/src/types_amd64.rs // gen:a76c5752b9d5
pub const VKD3D_STRUCTURE_TYPE_IMAGE_RESOURCE_CREATE_INFO: vkd3d_structure_type = vkd3d_structure_type_VKD3D_STRUCTURE_TYPE_IMAGE_RESOURCE_CREATE_INFO; // island enum // gen:ee2f738f6d85
pub const VK_ACCESS_TRANSFER_WRITE_BIT: VkAccessFlagBits = VkAccessFlagBits_VK_ACCESS_TRANSFER_WRITE_BIT; // island enum // gen:5bad8884f2b0
pub const VK_COLOR_SPACE_SRGB_NONLINEAR_KHR: VkColorSpaceKHR = VkColorSpaceKHR_VK_COLOR_SPACE_SRGB_NONLINEAR_KHR; // island enum // gen:310b92705522
pub const VK_COMMAND_BUFFER_LEVEL_PRIMARY: VkCommandBufferLevel = VkCommandBufferLevel_VK_COMMAND_BUFFER_LEVEL_PRIMARY; // island enum // gen:ebc9288eaccf
pub const VK_COMMAND_POOL_CREATE_RESET_COMMAND_BUFFER_BIT: VkCommandPoolCreateFlagBits = VkCommandPoolCreateFlagBits_VK_COMMAND_POOL_CREATE_RESET_COMMAND_BUFFER_BIT; // island enum // gen:924bd73a81dd
pub const VK_COMPOSITE_ALPHA_OPAQUE_BIT_KHR: VkCompositeAlphaFlagBitsKHR = VkCompositeAlphaFlagBitsKHR_VK_COMPOSITE_ALPHA_OPAQUE_BIT_KHR; // island enum // gen:4ffb5e80307f
pub const VK_ERROR_OUT_OF_DATE_KHR: VkResult = VkResult_VK_ERROR_OUT_OF_DATE_KHR; // island enum // gen:707242e105dc
pub const VK_ERROR_OUT_OF_DEVICE_MEMORY: VkResult = VkResult_VK_ERROR_OUT_OF_DEVICE_MEMORY; // island enum // gen:56d60b1ee2ea
pub const VK_ERROR_OUT_OF_HOST_MEMORY: VkResult = VkResult_VK_ERROR_OUT_OF_HOST_MEMORY; // island enum // gen:e2bbf64bd668
pub const VK_ERROR_UNKNOWN: VkResult = VkResult_VK_ERROR_UNKNOWN; // island enum // gen:72e28f22fba4
pub const VK_FILTER_LINEAR: VkFilter = VkFilter_VK_FILTER_LINEAR; // island enum // gen:6a30d6522caf
pub const VK_FILTER_NEAREST: VkFilter = VkFilter_VK_FILTER_NEAREST; // island enum // gen:e10bdf22f7b4
pub const VK_FORMAT_A2B10G10R10_UNORM_PACK32: VkFormat = VkFormat_VK_FORMAT_A2B10G10R10_UNORM_PACK32; // island enum // gen:c3c147e844c7
pub const VK_FORMAT_B8G8R8A8_UNORM: VkFormat = VkFormat_VK_FORMAT_B8G8R8A8_UNORM; // island enum // gen:4d2b179115cb
pub const VK_FORMAT_R16G16B16A16_SFLOAT: VkFormat = VkFormat_VK_FORMAT_R16G16B16A16_SFLOAT; // island enum // gen:41708fb7e0e7
pub const VK_FORMAT_R8G8B8A8_UNORM: VkFormat = VkFormat_VK_FORMAT_R8G8B8A8_UNORM; // island enum // gen:a5422d07014c
pub const VK_FORMAT_UNDEFINED: VkFormat = VkFormat_VK_FORMAT_UNDEFINED; // island enum // gen:edcad2394d18
pub const VK_IMAGE_ASPECT_COLOR_BIT: VkImageAspectFlagBits = VkImageAspectFlagBits_VK_IMAGE_ASPECT_COLOR_BIT; // island enum // gen:61c2fdc4866a
pub const VK_IMAGE_CREATE_MUTABLE_FORMAT_BIT: VkImageCreateFlagBits = VkImageCreateFlagBits_VK_IMAGE_CREATE_MUTABLE_FORMAT_BIT; // island enum // gen:7a92a9c2d1e8
pub const VK_IMAGE_LAYOUT_PRESENT_SRC_KHR: VkImageLayout = VkImageLayout_VK_IMAGE_LAYOUT_PRESENT_SRC_KHR; // island enum // gen:6c1cf2283ebf
pub const VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL: VkImageLayout = VkImageLayout_VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL; // island enum // gen:70031a6036a4
pub const VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL: VkImageLayout = VkImageLayout_VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL; // island enum // gen:c8fbfaea64f0
pub const VK_IMAGE_LAYOUT_UNDEFINED: VkImageLayout = VkImageLayout_VK_IMAGE_LAYOUT_UNDEFINED; // island enum // gen:f689cbb2ee35
pub const VK_IMAGE_TILING_OPTIMAL: VkImageTiling = VkImageTiling_VK_IMAGE_TILING_OPTIMAL; // island enum // gen:78b6646baf66
pub const VK_IMAGE_TYPE_2D: VkImageType = VkImageType_VK_IMAGE_TYPE_2D; // island enum // gen:07a1451ec887
pub const VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT: VkImageUsageFlagBits = VkImageUsageFlagBits_VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT; // island enum // gen:4aa632a19249
pub const VK_IMAGE_USAGE_SAMPLED_BIT: VkImageUsageFlagBits = VkImageUsageFlagBits_VK_IMAGE_USAGE_SAMPLED_BIT; // island enum // gen:93fe79a5df8f
pub const VK_IMAGE_USAGE_TRANSFER_DST_BIT: VkImageUsageFlagBits = VkImageUsageFlagBits_VK_IMAGE_USAGE_TRANSFER_DST_BIT; // island enum // gen:e1cff8d87990
pub const VK_IMAGE_USAGE_TRANSFER_SRC_BIT: VkImageUsageFlagBits = VkImageUsageFlagBits_VK_IMAGE_USAGE_TRANSFER_SRC_BIT; // island enum // gen:617fe38cbe4a
pub const VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT: VkMemoryPropertyFlagBits = VkMemoryPropertyFlagBits_VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT; // island enum // gen:7d62499daa08
pub const VK_PIPELINE_STAGE_BOTTOM_OF_PIPE_BIT: VkPipelineStageFlagBits = VkPipelineStageFlagBits_VK_PIPELINE_STAGE_BOTTOM_OF_PIPE_BIT; // island enum // gen:9edc1ef64950
pub const VK_PIPELINE_STAGE_TOP_OF_PIPE_BIT: VkPipelineStageFlagBits = VkPipelineStageFlagBits_VK_PIPELINE_STAGE_TOP_OF_PIPE_BIT; // island enum // gen:7cab5ffbd7e6
pub const VK_PIPELINE_STAGE_TRANSFER_BIT: VkPipelineStageFlagBits = VkPipelineStageFlagBits_VK_PIPELINE_STAGE_TRANSFER_BIT; // island enum // gen:9c3b6dc3edf8
pub const VK_PRESENT_MODE_FIFO_KHR: VkPresentModeKHR = VkPresentModeKHR_VK_PRESENT_MODE_FIFO_KHR; // island enum // gen:85386392452f
pub const VK_PRESENT_MODE_IMMEDIATE_KHR: VkPresentModeKHR = VkPresentModeKHR_VK_PRESENT_MODE_IMMEDIATE_KHR; // island enum // gen:25c064d31aa0
pub const VK_SAMPLE_COUNT_1_BIT: VkSampleCountFlagBits = VkSampleCountFlagBits_VK_SAMPLE_COUNT_1_BIT; // island enum // gen:286103c44790
pub const VK_SHARING_MODE_EXCLUSIVE: VkSharingMode = VkSharingMode_VK_SHARING_MODE_EXCLUSIVE; // island enum // gen:bb5cff71316f
pub const VK_STRUCTURE_TYPE_COMMAND_BUFFER_ALLOCATE_INFO: VkStructureType = VkStructureType_VK_STRUCTURE_TYPE_COMMAND_BUFFER_ALLOCATE_INFO; // island enum // gen:83f2596b744f
pub const VK_STRUCTURE_TYPE_COMMAND_BUFFER_BEGIN_INFO: VkStructureType = VkStructureType_VK_STRUCTURE_TYPE_COMMAND_BUFFER_BEGIN_INFO; // island enum // gen:97b12fcd1696
pub const VK_STRUCTURE_TYPE_COMMAND_POOL_CREATE_INFO: VkStructureType = VkStructureType_VK_STRUCTURE_TYPE_COMMAND_POOL_CREATE_INFO; // island enum // gen:41c035e48736
pub const VK_STRUCTURE_TYPE_FENCE_CREATE_INFO: VkStructureType = VkStructureType_VK_STRUCTURE_TYPE_FENCE_CREATE_INFO; // island enum // gen:f3c90f5460c3
pub const VK_STRUCTURE_TYPE_IMAGE_CREATE_INFO: VkStructureType = VkStructureType_VK_STRUCTURE_TYPE_IMAGE_CREATE_INFO; // island enum // gen:570704721786
pub const VK_STRUCTURE_TYPE_IMAGE_MEMORY_BARRIER: VkStructureType = VkStructureType_VK_STRUCTURE_TYPE_IMAGE_MEMORY_BARRIER; // island enum // gen:cc2fad146920
pub const VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO: VkStructureType = VkStructureType_VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO; // island enum // gen:df54cb926caf
pub const VK_STRUCTURE_TYPE_PRESENT_INFO_KHR: VkStructureType = VkStructureType_VK_STRUCTURE_TYPE_PRESENT_INFO_KHR; // island enum // gen:8193bdeb7113
pub const VK_STRUCTURE_TYPE_SEMAPHORE_CREATE_INFO: VkStructureType = VkStructureType_VK_STRUCTURE_TYPE_SEMAPHORE_CREATE_INFO; // island enum // gen:7b8466e332a8
pub const VK_STRUCTURE_TYPE_SUBMIT_INFO: VkStructureType = VkStructureType_VK_STRUCTURE_TYPE_SUBMIT_INFO; // island enum // gen:c26305860067
pub const VK_STRUCTURE_TYPE_SWAPCHAIN_CREATE_INFO_KHR: VkStructureType = VkStructureType_VK_STRUCTURE_TYPE_SWAPCHAIN_CREATE_INFO_KHR; // island enum // gen:f25f4046a879
pub const VK_STRUCTURE_TYPE_WIN32_SURFACE_CREATE_INFO_KHR: VkStructureType = VkStructureType_VK_STRUCTURE_TYPE_WIN32_SURFACE_CREATE_INFO_KHR; // island enum // gen:b2a1040ee3cf
pub const VK_SUCCESS: VkResult = VkResult_VK_SUCCESS; // island enum // gen:e4500b3f2aac
pub const WINED3DFMT_A8_UNORM: wined3d_format_id = wined3d_format_id_WINED3DFMT_A8_UNORM; // island enum // gen:b852344850b7
pub const WINED3DFMT_B4G4R4A4_UNORM: wined3d_format_id = wined3d_format_id_WINED3DFMT_B4G4R4A4_UNORM; // island enum // gen:c77c181e2f2d
pub const WINED3DFMT_B5G5R5A1_UNORM: wined3d_format_id = wined3d_format_id_WINED3DFMT_B5G5R5A1_UNORM; // island enum // gen:ce8c178ac58e
pub const WINED3DFMT_B5G6R5_UNORM: wined3d_format_id = wined3d_format_id_WINED3DFMT_B5G6R5_UNORM; // island enum // gen:4b51b8db5a0e
pub const WINED3DFMT_B8G8R8A8_TYPELESS: wined3d_format_id = wined3d_format_id_WINED3DFMT_B8G8R8A8_TYPELESS; // island enum // gen:50fba0ad0e62
pub const WINED3DFMT_B8G8R8A8_UNORM: wined3d_format_id = wined3d_format_id_WINED3DFMT_B8G8R8A8_UNORM; // island enum // gen:2293a1e3fc0b
pub const WINED3DFMT_B8G8R8A8_UNORM_SRGB: wined3d_format_id = wined3d_format_id_WINED3DFMT_B8G8R8A8_UNORM_SRGB; // island enum // gen:82daa091d60a
pub const WINED3DFMT_B8G8R8X8_TYPELESS: wined3d_format_id = wined3d_format_id_WINED3DFMT_B8G8R8X8_TYPELESS; // island enum // gen:e950e1af308b
pub const WINED3DFMT_B8G8R8X8_UNORM: wined3d_format_id = wined3d_format_id_WINED3DFMT_B8G8R8X8_UNORM; // island enum // gen:5c3514c0dc29
pub const WINED3DFMT_B8G8R8X8_UNORM_SRGB: wined3d_format_id = wined3d_format_id_WINED3DFMT_B8G8R8X8_UNORM_SRGB; // island enum // gen:f328a84114d6
pub const WINED3DFMT_BC1_TYPELESS: wined3d_format_id = wined3d_format_id_WINED3DFMT_BC1_TYPELESS; // island enum // gen:fa5ebd32a8f2
pub const WINED3DFMT_BC1_UNORM: wined3d_format_id = wined3d_format_id_WINED3DFMT_BC1_UNORM; // island enum // gen:d2e2c9ce4c3e
pub const WINED3DFMT_BC1_UNORM_SRGB: wined3d_format_id = wined3d_format_id_WINED3DFMT_BC1_UNORM_SRGB; // island enum // gen:421fd73b9afb
pub const WINED3DFMT_BC2_TYPELESS: wined3d_format_id = wined3d_format_id_WINED3DFMT_BC2_TYPELESS; // island enum // gen:f51ec49d2596
pub const WINED3DFMT_BC2_UNORM: wined3d_format_id = wined3d_format_id_WINED3DFMT_BC2_UNORM; // island enum // gen:2e50fef718b2
pub const WINED3DFMT_BC2_UNORM_SRGB: wined3d_format_id = wined3d_format_id_WINED3DFMT_BC2_UNORM_SRGB; // island enum // gen:0306925f5dc8
pub const WINED3DFMT_BC3_TYPELESS: wined3d_format_id = wined3d_format_id_WINED3DFMT_BC3_TYPELESS; // island enum // gen:57786d9ecf4a
pub const WINED3DFMT_BC3_UNORM: wined3d_format_id = wined3d_format_id_WINED3DFMT_BC3_UNORM; // island enum // gen:79168c2d84fb
pub const WINED3DFMT_BC3_UNORM_SRGB: wined3d_format_id = wined3d_format_id_WINED3DFMT_BC3_UNORM_SRGB; // island enum // gen:c29fce48a240
pub const WINED3DFMT_BC4_SNORM: wined3d_format_id = wined3d_format_id_WINED3DFMT_BC4_SNORM; // island enum // gen:c5cd6ab57784
pub const WINED3DFMT_BC4_TYPELESS: wined3d_format_id = wined3d_format_id_WINED3DFMT_BC4_TYPELESS; // island enum // gen:c2e555626d75
pub const WINED3DFMT_BC4_UNORM: wined3d_format_id = wined3d_format_id_WINED3DFMT_BC4_UNORM; // island enum // gen:3331e479e1cb
pub const WINED3DFMT_BC5_SNORM: wined3d_format_id = wined3d_format_id_WINED3DFMT_BC5_SNORM; // island enum // gen:2a6a95ba9810
pub const WINED3DFMT_BC5_TYPELESS: wined3d_format_id = wined3d_format_id_WINED3DFMT_BC5_TYPELESS; // island enum // gen:bc911c38a350
pub const WINED3DFMT_BC5_UNORM: wined3d_format_id = wined3d_format_id_WINED3DFMT_BC5_UNORM; // island enum // gen:b75fc85af908
pub const WINED3DFMT_BC6H_SF16: wined3d_format_id = wined3d_format_id_WINED3DFMT_BC6H_SF16; // island enum // gen:abd15ee7d696
pub const WINED3DFMT_BC6H_TYPELESS: wined3d_format_id = wined3d_format_id_WINED3DFMT_BC6H_TYPELESS; // island enum // gen:7fdf9ca42f18
pub const WINED3DFMT_BC6H_UF16: wined3d_format_id = wined3d_format_id_WINED3DFMT_BC6H_UF16; // island enum // gen:ba400c3ef38d
pub const WINED3DFMT_BC7_TYPELESS: wined3d_format_id = wined3d_format_id_WINED3DFMT_BC7_TYPELESS; // island enum // gen:c893075aedb2
pub const WINED3DFMT_BC7_UNORM: wined3d_format_id = wined3d_format_id_WINED3DFMT_BC7_UNORM; // island enum // gen:5fa432c94ac2
pub const WINED3DFMT_BC7_UNORM_SRGB: wined3d_format_id = wined3d_format_id_WINED3DFMT_BC7_UNORM_SRGB; // island enum // gen:58e64246ddc3
pub const WINED3DFMT_D16_UNORM: wined3d_format_id = wined3d_format_id_WINED3DFMT_D16_UNORM; // island enum // gen:9c5a906a0784
pub const WINED3DFMT_D24_UNORM_S8_UINT: wined3d_format_id = wined3d_format_id_WINED3DFMT_D24_UNORM_S8_UINT; // island enum // gen:9527094adfe6
pub const WINED3DFMT_D32_FLOAT: wined3d_format_id = wined3d_format_id_WINED3DFMT_D32_FLOAT; // island enum // gen:ed547dfdd88b
pub const WINED3DFMT_D32_FLOAT_S8X24_UINT: wined3d_format_id = wined3d_format_id_WINED3DFMT_D32_FLOAT_S8X24_UINT; // island enum // gen:8e1b483ba3ab
pub const WINED3DFMT_G8R8_G8B8_UNORM: wined3d_format_id = wined3d_format_id_WINED3DFMT_G8R8_G8B8_UNORM; // island enum // gen:e7643f36a3b2
pub const WINED3DFMT_NV12: wined3d_format_id = wined3d_format_id_WINED3DFMT_NV12; // island enum // gen:740135c26db6
pub const WINED3DFMT_NV12_PLANAR: wined3d_format_id = wined3d_format_id_WINED3DFMT_NV12_PLANAR; // island enum // gen:cef99188db40
pub const WINED3DFMT_R10G10B10A2_TYPELESS: wined3d_format_id = wined3d_format_id_WINED3DFMT_R10G10B10A2_TYPELESS; // island enum // gen:8c03a133429c
pub const WINED3DFMT_R10G10B10A2_UINT: wined3d_format_id = wined3d_format_id_WINED3DFMT_R10G10B10A2_UINT; // island enum // gen:efd52b485d52
pub const WINED3DFMT_R10G10B10A2_UNORM: wined3d_format_id = wined3d_format_id_WINED3DFMT_R10G10B10A2_UNORM; // island enum // gen:1c4034896072
pub const WINED3DFMT_R10G10B10_XR_BIAS_A2_UNORM: wined3d_format_id = wined3d_format_id_WINED3DFMT_R10G10B10_XR_BIAS_A2_UNORM; // island enum // gen:b2d1b99ccbe5
pub const WINED3DFMT_R11G11B10_FLOAT: wined3d_format_id = wined3d_format_id_WINED3DFMT_R11G11B10_FLOAT; // island enum // gen:c9665e182cb0
pub const WINED3DFMT_R16G16B16A16_FLOAT: wined3d_format_id = wined3d_format_id_WINED3DFMT_R16G16B16A16_FLOAT; // island enum // gen:7df2955d6781
pub const WINED3DFMT_R16G16B16A16_SINT: wined3d_format_id = wined3d_format_id_WINED3DFMT_R16G16B16A16_SINT; // island enum // gen:2178584fcdfb
pub const WINED3DFMT_R16G16B16A16_SNORM: wined3d_format_id = wined3d_format_id_WINED3DFMT_R16G16B16A16_SNORM; // island enum // gen:7ad3ef834bb6
pub const WINED3DFMT_R16G16B16A16_TYPELESS: wined3d_format_id = wined3d_format_id_WINED3DFMT_R16G16B16A16_TYPELESS; // island enum // gen:b3edb1a815e7
pub const WINED3DFMT_R16G16B16A16_UINT: wined3d_format_id = wined3d_format_id_WINED3DFMT_R16G16B16A16_UINT; // island enum // gen:91d9a5cfc198
pub const WINED3DFMT_R16G16B16A16_UNORM: wined3d_format_id = wined3d_format_id_WINED3DFMT_R16G16B16A16_UNORM; // island enum // gen:a32ff2d7dffc
pub const WINED3DFMT_R16G16_FLOAT: wined3d_format_id = wined3d_format_id_WINED3DFMT_R16G16_FLOAT; // island enum // gen:df79272fcb2e
pub const WINED3DFMT_R16G16_SINT: wined3d_format_id = wined3d_format_id_WINED3DFMT_R16G16_SINT; // island enum // gen:5aee36a3ea1d
pub const WINED3DFMT_R16G16_SNORM: wined3d_format_id = wined3d_format_id_WINED3DFMT_R16G16_SNORM; // island enum // gen:c6640d1032ad
pub const WINED3DFMT_R16G16_TYPELESS: wined3d_format_id = wined3d_format_id_WINED3DFMT_R16G16_TYPELESS; // island enum // gen:85483f64827c
pub const WINED3DFMT_R16G16_UINT: wined3d_format_id = wined3d_format_id_WINED3DFMT_R16G16_UINT; // island enum // gen:020c1e6ebb5e
pub const WINED3DFMT_R16G16_UNORM: wined3d_format_id = wined3d_format_id_WINED3DFMT_R16G16_UNORM; // island enum // gen:db785a6d61b2
pub const WINED3DFMT_R16_FLOAT: wined3d_format_id = wined3d_format_id_WINED3DFMT_R16_FLOAT; // island enum // gen:5700c3bf32d4
pub const WINED3DFMT_R16_SINT: wined3d_format_id = wined3d_format_id_WINED3DFMT_R16_SINT; // island enum // gen:3892cb46b41a
pub const WINED3DFMT_R16_SNORM: wined3d_format_id = wined3d_format_id_WINED3DFMT_R16_SNORM; // island enum // gen:dafc0aaaa21c
pub const WINED3DFMT_R16_TYPELESS: wined3d_format_id = wined3d_format_id_WINED3DFMT_R16_TYPELESS; // island enum // gen:5e7b9d5401a8
pub const WINED3DFMT_R16_UINT: wined3d_format_id = wined3d_format_id_WINED3DFMT_R16_UINT; // island enum // gen:4ce044980323
pub const WINED3DFMT_R16_UNORM: wined3d_format_id = wined3d_format_id_WINED3DFMT_R16_UNORM; // island enum // gen:7afcfa714e2d
pub const WINED3DFMT_R1_UNORM: wined3d_format_id = wined3d_format_id_WINED3DFMT_R1_UNORM; // island enum // gen:57bdf1342230
pub const WINED3DFMT_R24G8_TYPELESS: wined3d_format_id = wined3d_format_id_WINED3DFMT_R24G8_TYPELESS; // island enum // gen:d740cfab7681
pub const WINED3DFMT_R24_UNORM_X8_TYPELESS: wined3d_format_id = wined3d_format_id_WINED3DFMT_R24_UNORM_X8_TYPELESS; // island enum // gen:11638f45d69f
pub const WINED3DFMT_R32G32B32A32_FLOAT: wined3d_format_id = wined3d_format_id_WINED3DFMT_R32G32B32A32_FLOAT; // island enum // gen:df2bebda145f
pub const WINED3DFMT_R32G32B32A32_SINT: wined3d_format_id = wined3d_format_id_WINED3DFMT_R32G32B32A32_SINT; // island enum // gen:1a74f74561d0
pub const WINED3DFMT_R32G32B32A32_TYPELESS: wined3d_format_id = wined3d_format_id_WINED3DFMT_R32G32B32A32_TYPELESS; // island enum // gen:56e95b52269a
pub const WINED3DFMT_R32G32B32A32_UINT: wined3d_format_id = wined3d_format_id_WINED3DFMT_R32G32B32A32_UINT; // island enum // gen:d99512f7dca7
pub const WINED3DFMT_R32G32B32_FLOAT: wined3d_format_id = wined3d_format_id_WINED3DFMT_R32G32B32_FLOAT; // island enum // gen:67dc0b8b4a65
pub const WINED3DFMT_R32G32B32_SINT: wined3d_format_id = wined3d_format_id_WINED3DFMT_R32G32B32_SINT; // island enum // gen:6f13aeb9522b
pub const WINED3DFMT_R32G32B32_TYPELESS: wined3d_format_id = wined3d_format_id_WINED3DFMT_R32G32B32_TYPELESS; // island enum // gen:1ec01d12e091
pub const WINED3DFMT_R32G32B32_UINT: wined3d_format_id = wined3d_format_id_WINED3DFMT_R32G32B32_UINT; // island enum // gen:4bb29d77a3b1
pub const WINED3DFMT_R32G32_FLOAT: wined3d_format_id = wined3d_format_id_WINED3DFMT_R32G32_FLOAT; // island enum // gen:1183f2e5a833
pub const WINED3DFMT_R32G32_SINT: wined3d_format_id = wined3d_format_id_WINED3DFMT_R32G32_SINT; // island enum // gen:4c4c2c44c2c8
pub const WINED3DFMT_R32G32_TYPELESS: wined3d_format_id = wined3d_format_id_WINED3DFMT_R32G32_TYPELESS; // island enum // gen:a342b4c0566a
pub const WINED3DFMT_R32G32_UINT: wined3d_format_id = wined3d_format_id_WINED3DFMT_R32G32_UINT; // island enum // gen:7381389e0df7
pub const WINED3DFMT_R32G8X24_TYPELESS: wined3d_format_id = wined3d_format_id_WINED3DFMT_R32G8X24_TYPELESS; // island enum // gen:81c12cb2e495
pub const WINED3DFMT_R32_FLOAT: wined3d_format_id = wined3d_format_id_WINED3DFMT_R32_FLOAT; // island enum // gen:59bc4b0e8aa7
pub const WINED3DFMT_R32_FLOAT_X8X24_TYPELESS: wined3d_format_id = wined3d_format_id_WINED3DFMT_R32_FLOAT_X8X24_TYPELESS; // island enum // gen:745de1cd3d35
pub const WINED3DFMT_R32_SINT: wined3d_format_id = wined3d_format_id_WINED3DFMT_R32_SINT; // island enum // gen:cef92021bf48
pub const WINED3DFMT_R32_TYPELESS: wined3d_format_id = wined3d_format_id_WINED3DFMT_R32_TYPELESS; // island enum // gen:2d57de105052
pub const WINED3DFMT_R32_UINT: wined3d_format_id = wined3d_format_id_WINED3DFMT_R32_UINT; // island enum // gen:3e1ccdac6f8d
pub const WINED3DFMT_R8G8B8A8_SINT: wined3d_format_id = wined3d_format_id_WINED3DFMT_R8G8B8A8_SINT; // island enum // gen:8640dc41181e
pub const WINED3DFMT_R8G8B8A8_SNORM: wined3d_format_id = wined3d_format_id_WINED3DFMT_R8G8B8A8_SNORM; // island enum // gen:69412f5ca2db
pub const WINED3DFMT_R8G8B8A8_TYPELESS: wined3d_format_id = wined3d_format_id_WINED3DFMT_R8G8B8A8_TYPELESS; // island enum // gen:a86296beb8aa
pub const WINED3DFMT_R8G8B8A8_UINT: wined3d_format_id = wined3d_format_id_WINED3DFMT_R8G8B8A8_UINT; // island enum // gen:1d31fd9bb937
pub const WINED3DFMT_R8G8B8A8_UNORM: wined3d_format_id = wined3d_format_id_WINED3DFMT_R8G8B8A8_UNORM; // island enum // gen:721264dd8e5b
pub const WINED3DFMT_R8G8B8A8_UNORM_SRGB: wined3d_format_id = wined3d_format_id_WINED3DFMT_R8G8B8A8_UNORM_SRGB; // island enum // gen:7960a7ebd97c
pub const WINED3DFMT_R8G8_B8G8_UNORM: wined3d_format_id = wined3d_format_id_WINED3DFMT_R8G8_B8G8_UNORM; // island enum // gen:d1abe0350b20
pub const WINED3DFMT_R8G8_SINT: wined3d_format_id = wined3d_format_id_WINED3DFMT_R8G8_SINT; // island enum // gen:40ebb829e95f
pub const WINED3DFMT_R8G8_SNORM: wined3d_format_id = wined3d_format_id_WINED3DFMT_R8G8_SNORM; // island enum // gen:2315347f9119
pub const WINED3DFMT_R8G8_TYPELESS: wined3d_format_id = wined3d_format_id_WINED3DFMT_R8G8_TYPELESS; // island enum // gen:023f9924b236
pub const WINED3DFMT_R8G8_UINT: wined3d_format_id = wined3d_format_id_WINED3DFMT_R8G8_UINT; // island enum // gen:fb88fbba7807
pub const WINED3DFMT_R8G8_UNORM: wined3d_format_id = wined3d_format_id_WINED3DFMT_R8G8_UNORM; // island enum // gen:d410b4752017
pub const WINED3DFMT_R8_SINT: wined3d_format_id = wined3d_format_id_WINED3DFMT_R8_SINT; // island enum // gen:6ba889e75944
pub const WINED3DFMT_R8_SNORM: wined3d_format_id = wined3d_format_id_WINED3DFMT_R8_SNORM; // island enum // gen:db6aa70333d8
pub const WINED3DFMT_R8_TYPELESS: wined3d_format_id = wined3d_format_id_WINED3DFMT_R8_TYPELESS; // island enum // gen:9c8ad559d646
pub const WINED3DFMT_R8_UINT: wined3d_format_id = wined3d_format_id_WINED3DFMT_R8_UINT; // island enum // gen:e169edac93c6
pub const WINED3DFMT_R8_UNORM: wined3d_format_id = wined3d_format_id_WINED3DFMT_R8_UNORM; // island enum // gen:a2c35308bdcb
pub const WINED3DFMT_R9G9B9E5_SHAREDEXP: wined3d_format_id = wined3d_format_id_WINED3DFMT_R9G9B9E5_SHAREDEXP; // island enum // gen:fef765c38eb7
pub const WINED3DFMT_UNKNOWN: wined3d_format_id = wined3d_format_id_WINED3DFMT_UNKNOWN; // island enum // gen:93d9074cc710
pub const WINED3DFMT_X24_TYPELESS_G8_UINT: wined3d_format_id = wined3d_format_id_WINED3DFMT_X24_TYPELESS_G8_UINT; // island enum // gen:9f30458b8508
pub const WINED3DFMT_X32_TYPELESS_G8X24_UINT: wined3d_format_id = wined3d_format_id_WINED3DFMT_X32_TYPELESS_G8X24_UINT; // island enum // gen:33625ef16576
pub const WINED3DFMT_YUY2: wined3d_format_id = wined3d_format_id_WINED3DFMT_YUY2; // island enum // gen:a2c4bf4f1ef3
pub const WINED3D_DEVICE_TYPE_HAL: wined3d_device_type = wined3d_device_type_WINED3D_DEVICE_TYPE_HAL; // island enum // gen:d73e66f36b9d
pub const WINED3D_FEATURE_LEVEL_10: wined3d_feature_level = wined3d_feature_level_WINED3D_FEATURE_LEVEL_10; // island enum // gen:112f22b6763c
pub const WINED3D_MULTISAMPLE_NONE: wined3d_multisample_type = wined3d_multisample_type_WINED3D_MULTISAMPLE_NONE; // island enum // gen:bfa66121fcaa
pub const WINED3D_RTYPE_BUFFER: wined3d_resource_type = wined3d_resource_type_WINED3D_RTYPE_BUFFER; // island enum // gen:8443940bf9c4
pub const WINED3D_RTYPE_TEXTURE_1D: wined3d_resource_type = wined3d_resource_type_WINED3D_RTYPE_TEXTURE_1D; // island enum // gen:cfcea9995bc2
pub const WINED3D_RTYPE_TEXTURE_2D: wined3d_resource_type = wined3d_resource_type_WINED3D_RTYPE_TEXTURE_2D; // island enum // gen:de40c3024d68
pub const WINED3D_RTYPE_TEXTURE_3D: wined3d_resource_type = wined3d_resource_type_WINED3D_RTYPE_TEXTURE_3D; // island enum // gen:7752a0d240c9
pub const WINED3D_SCANLINE_ORDERING_PROGRESSIVE: wined3d_scanline_ordering = wined3d_scanline_ordering_WINED3D_SCANLINE_ORDERING_PROGRESSIVE; // island enum // gen:c1eaa2460a37
pub const WINED3D_SCANLINE_ORDERING_UNKNOWN: wined3d_scanline_ordering = wined3d_scanline_ordering_WINED3D_SCANLINE_ORDERING_UNKNOWN; // island enum // gen:7774b8a98afe
pub const WINED3D_SWAP_EFFECT_DISCARD: wined3d_swap_effect = wined3d_swap_effect_WINED3D_SWAP_EFFECT_DISCARD; // island enum // gen:7f0e42311775
pub const WINED3D_SWAP_EFFECT_FLIP_DISCARD: wined3d_swap_effect = wined3d_swap_effect_WINED3D_SWAP_EFFECT_FLIP_DISCARD; // island enum // gen:2a7d0f43a7c4
pub const WINED3D_SWAP_EFFECT_FLIP_SEQUENTIAL: wined3d_swap_effect = wined3d_swap_effect_WINED3D_SWAP_EFFECT_FLIP_SEQUENTIAL; // island enum // gen:f93ab0e8ad9c
pub const WINED3D_SWAP_EFFECT_SEQUENTIAL: wined3d_swap_effect = wined3d_swap_effect_WINED3D_SWAP_EFFECT_SEQUENTIAL; // island enum // gen:5af9d459627d
extern "C" {
    pub fn calloc(_NumOfElements: usize, _SizeOfElements: usize) -> *mut ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:ac9fcfaa03b4
    pub fn free(_Memory: *mut ::core::ffi::c_void); // tftpd-rust/src/types_i386.rs // gen:129efe726342
    pub fn malloc(_Size: usize) -> *mut ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:0a85876e0f04
    pub fn qsort( _Base: *mut ::core::ffi::c_void, _NumOfElements: usize, _SizeOfElements: usize, _PtFuncCompare: ::core::option::Option< unsafe extern "C" fn( arg1: *const ::core::ffi::c_void, arg2: *const ::core::ffi::c_void, ) -> ::core::ffi::c_int, >, ); // tftpd-rust/src/types_i386.rs // gen:d097b5aa8efd
    pub fn realloc(_Memory: *mut ::core::ffi::c_void, _NewSize: usize) -> *mut ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:005a307f30f1
    pub fn wine_dbg_sprintf(format: *const ::core::ffi::c_char, ...) -> *const ::core::ffi::c_char; // winegdi-rust/src/types_i386.rs // gen:64f2d13938b7
}
extern "system" {
    pub fn CloseHandle(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:4a43278b42fd
    pub fn CreateSemaphoreW( arg1: LPSECURITY_ATTRIBUTES, arg2: LONG, arg3: LONG, arg4: LPCWSTR, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:a8f0a29b02d6
    pub fn CreateThread( arg1: LPSECURITY_ATTRIBUTES, arg2: DWORD, arg3: LPTHREAD_START_ROUTINE, arg4: PVOID, arg5: DWORD, arg6: PDWORD, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:29214eec4ab3
    pub fn CreateWindowExA( dwExStyle: DWORD, lpClassName: LPCSTR, lpWindowName: LPCSTR, dwStyle: DWORD, X: ::core::ffi::c_int, Y: ::core::ffi::c_int, nWidth: ::core::ffi::c_int, nHeight: ::core::ffi::c_int, hWndParent: HWND, hMenu: HMENU, hInstance: HINSTANCE, lpParam: LPVOID, ) -> HWND; // aclui-rust/src/types_i386.rs // gen:2a5bd341d50b
    pub fn DeleteCriticalSection(arg1: PCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:7893eb6ab4e4
    pub fn DestroyWindow(arg1: HWND) -> BOOL; // aclui-rust/src/types_i386.rs // gen:b6137cacf702
    pub fn DisableThreadLibraryCalls(arg1: HMODULE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:111127023c7f
    pub fn DuplicateHandle( arg1: HANDLE, arg2: HANDLE, arg3: HANDLE, arg4: PHANDLE, arg5: DWORD, arg6: BOOL, arg7: DWORD, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:adcab531758b
    pub fn EnterCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:b4d73724c7aa
    pub fn FreeLibrary(arg1: HMODULE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:fcc80d36382e
    pub fn GetClientRect(arg1: HWND, arg2: LPRECT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:ef10fc0cc6f5
    pub fn GetCurrentProcess() -> HANDLE; // aclui-rust/src/types_i386.rs // gen:0dfc645e02a4
    pub fn GetDesktopWindow() -> HWND; // aclui-rust/src/types_i386.rs // gen:dec8495c75ca
    pub fn GetLastError() -> DWORD; // aclui-rust/src/types_i386.rs // gen:50e246193424
    pub fn GetModuleHandleA(arg1: LPCSTR) -> HMODULE; // aclui-rust/src/types_i386.rs // gen:f6b080237bcc
    pub fn GetModuleHandleExA(arg1: DWORD, arg2: LPCSTR, arg3: *mut HMODULE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:43d97743191d
    pub fn GetProcAddress(arg1: HINSTANCE, arg2: LPCSTR) -> FARPROC; // aclui-rust/src/types_i386.rs // gen:2f213353c565
    pub fn InitializeConditionVariable(ConditionVariable: PRTL_CONDITION_VARIABLE); // amstream-rust/src/prelude.rs // gen:4c84e5f85b18
    pub fn InitializeCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:4cc9a88dd118
    pub fn IsIconic(arg1: HWND) -> BOOL; // aclui-rust/src/types_i386.rs // gen:5d7ff7f90413
    pub fn IsRectEmpty(arg1: LPCRECT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:56044909b2d0
    pub fn LeaveCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:d32c25758174
    pub fn LoadLibraryA(arg1: LPCSTR) -> HINSTANCE; // aclui-rust/src/types_i386.rs // gen:fd1cf5811182
    pub fn MonitorFromWindow(arg1: HWND, arg2: DWORD) -> HMONITOR; // aclui-rust/src/types_i386.rs // gen:a7d129f06074
    pub fn MultiByteToWideChar( arg1: UINT, arg2: DWORD, arg3: LPCSTR, arg4: ::core::ffi::c_int, arg5: LPWSTR, arg6: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:364345b52ec2
    pub fn ReleaseSemaphore(arg1: HANDLE, arg2: LONG, arg3: LPLONG) -> BOOL; // aclui-rust/src/types_i386.rs // gen:1ea006080465
    pub fn SetWindowPos( arg1: HWND, arg2: HWND, arg3: ::core::ffi::c_int, arg4: ::core::ffi::c_int, arg5: ::core::ffi::c_int, arg6: ::core::ffi::c_int, arg7: UINT, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:bbf7b4058eae
    pub fn SleepConditionVariableCS(ConditionVariable: PRTL_CONDITION_VARIABLE, CriticalSection: PRTL_CRITICAL_SECTION, Timeout: DWORD,) -> BOOL; // amstream-rust/src/prelude.rs // gen:d0a9313aa91a
    pub fn WaitForSingleObject(hHandle: HANDLE, dwMilliseconds: DWORD) -> DWORD; // aclui-rust/src/types_i386.rs // gen:0d4f240a125e
    pub fn WakeAllConditionVariable(ConditionVariable: PRTL_CONDITION_VARIABLE); // amstream-rust/src/prelude.rs // gen:a8616d18f046
}
// ==== end port resolve ====

// ==== port resolve: cross-TU definitions (generated) ====
pub use crate::dxgi::swapchain::d3d11_swapchain_GetFrameLatencyWaitableObject;
pub use crate::dxgi::swapchain::d3d11_swapchain_GetFullscreenDesc;
pub use crate::dxgi::swapchain::d3d11_swapchain_GetFullscreenState;
pub use crate::dxgi::swapchain::d3d11_swapchain_GetMaximumFrameLatency;
pub use crate::dxgi::swapchain::d3d11_swapchain_ResizeBuffers;
pub use crate::dxgi::swapchain::d3d11_swapchain_SetMaximumFrameLatency;
pub use crate::dxgi::swapchain::d3d11_swapchain_init;
pub use crate::dxgi::swapchain::d3d12_swapchain_GetFrameLatencyWaitableObject;
pub use crate::dxgi::swapchain::d3d12_swapchain_SetMaximumFrameLatency;
pub use crate::dxgi::swapchain::d3d12_swapchain_create;
pub use crate::dxgi::utils::debug_dxgi_format;
pub use crate::dxgi::utils::debug_dxgi_mode;
pub use crate::dxgi::utils::debug_dxgi_mode1;
pub use crate::dxgi::utils::dump_feature_levels;
pub use crate::dxgi::device::dxgi_device_CreateSurface;
pub use crate::dxgi::device::dxgi_device_create_resource;
pub use crate::dxgi::factory::dxgi_factory_CreateSwapChainForHwnd;
pub use crate::dxgi::factory::dxgi_factory_EnumWarpAdapter;
pub use crate::dxgi::factory::dxgi_factory_create;
pub use crate::dxgi::factory::dxgi_factory_get_device_window;
pub use crate::dxgi::utils::dxgi_format_from_wined3dformat;
pub use crate::dxgi::swapchain::dxgi_get_output_from_window;
pub use crate::dxgi::utils::dxgi_get_private_data;
pub use crate::dxgi::output::dxgi_output_create;
pub use crate::dxgi::resource::dxgi_resource_AddRef;
pub use crate::dxgi::resource::dxgi_resource_CreateSharedHandle;
pub use crate::dxgi::resource::dxgi_resource_CreateSubresourceSurface;
pub use crate::dxgi::resource::dxgi_resource_GetDevice;
pub use crate::dxgi::resource::dxgi_resource_GetEvictionPriority;
pub use crate::dxgi::resource::dxgi_resource_GetParent;
pub use crate::dxgi::resource::dxgi_resource_GetPrivateData;
pub use crate::dxgi::resource::dxgi_resource_GetSharedHandle;
pub use crate::dxgi::resource::dxgi_resource_GetUsage;
pub use crate::dxgi::resource::dxgi_resource_QueryInterface;
pub use crate::dxgi::resource::dxgi_resource_Release;
pub use crate::dxgi::resource::dxgi_resource_SetEvictionPriority;
pub use crate::dxgi::resource::dxgi_resource_SetPrivateData;
pub use crate::dxgi::resource::dxgi_resource_SetPrivateDataInterface;
pub use crate::dxgi::resource::dxgi_resource_init;
pub use crate::dxgi::resource::dxgi_resource_inner_QueryInterface;
pub use crate::dxgi::resource::dxgi_resource_inner_Release;
pub use crate::dxgi::utils::dxgi_sample_desc_from_wined3d;
pub use crate::dxgi::utils::dxgi_set_private_data;
pub use crate::dxgi::utils::dxgi_set_private_data_interface;
pub use crate::dxgi::resource::dxgi_surface_AddRef;
pub use crate::dxgi::resource::dxgi_surface_GetDC;
pub use crate::dxgi::resource::dxgi_surface_GetDesc;
pub use crate::dxgi::resource::dxgi_surface_GetDevice;
pub use crate::dxgi::resource::dxgi_surface_GetParent;
pub use crate::dxgi::resource::dxgi_surface_GetPrivateData;
pub use crate::dxgi::resource::dxgi_surface_GetResource;
pub use crate::dxgi::resource::dxgi_surface_Map;
pub use crate::dxgi::resource::dxgi_surface_QueryInterface;
pub use crate::dxgi::resource::dxgi_surface_Release;
pub use crate::dxgi::resource::dxgi_surface_ReleaseDC;
pub use crate::dxgi::resource::dxgi_surface_SetPrivateData;
pub use crate::dxgi::resource::dxgi_surface_SetPrivateDataInterface;
pub use crate::dxgi::resource::dxgi_surface_Unmap;
pub use crate::dxgi::device::dxgi_swapchain_factory_create_swapchain;
pub use crate::dxgi::utils::dxgi_swapchain_flags_from_wined3d;
pub use crate::dxgi::utils::dxgi_usage_from_wined3d_bind_flags;
pub use crate::dxgi::swapchain::dxgi_validate_swapchain_desc;
pub use crate::dxgi::swapchain::dxgi_validate_swapchain_fullscreen_desc;
pub use crate::dxgi::factory::unsafe_impl_from_IDXGIFactory;
pub use crate::dxgi::output::unsafe_impl_from_IDXGIOutput;
pub use crate::dxgi::utils::wined3d_bind_flags_from_dxgi_usage;
pub use crate::dxgi::utils::wined3d_display_mode_from_dxgi;
pub use crate::dxgi::utils::wined3d_display_mode_from_dxgi1;
pub use crate::dxgi::utils::wined3d_sample_desc_from_dxgi;
pub use crate::dxgi::utils::wined3d_swapchain_desc_from_dxgi;
pub use crate::dxgi::utils::wined3d_swapchain_flags_from_dxgi;
pub use crate::dxgi::utils::wined3dformat_from_dxgi_format;
// ==== end cross-TU definitions ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfExW, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, RtlUnicodeStringPrintf, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbLengthW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfExW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCbLengthW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};
pub use conutils_h::{AnsiText, Binary, CON_STREAM, CON_STREAM_MODE, CON_WRITE_FUNC, ConInitStdStreams, ConInitStdStreamsAndMode, ConMsgPrintf, ConMsgPuts, ConPrintf, ConPrintfV, ConPuts, ConResMsgPrintf, ConResMsgPrintfEx, ConResPrintf, ConResPrintfEx, ConResPrintfV, ConResPuts, ConResPutsEx, ConSetThreadUILanguage, ConStdStreamsSetCacheCodePage, ConStreamGetOSHandle, ConStreamInit, ConStreamInitEx, ConStreamSetCacheCodePage, ConStreamSetMode, ConStreamSetOSHandle, ConStreamWrite, ConWrite, INVALID_CP, K32LoadStringW, PCON_STREAM, StdErr, StdIn, StdOut, UTF16Text, UTF8Text, WideText, csStdErr, csStdIn, csStdOut};
pub use winelist_rust::{list_add_after, list_add_before, list_add_head, list_add_tail, list_count, list_empty, list_head, list_init, list_move_head, list_move_tail, list_next, list_prev, list_remove, list_tail};

// ==== port facts: constants evaluated by clang from the C headers (generated -- `rustconv port resolve`) ====
pub const D3D11_CREATE_DEVICE_VIDEO_SUPPORT: i32 = 0x800; // clang, device.c
pub const DXGI_PRESENT_ALLOW_TEARING: u32 = 0x200; // clang, swapchain.c
pub const DXGI_PRESENT_TEST: u32 = 1; // clang, swapchain.c
// ==== end port facts ====

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// CONDITION_VARIABLE: c2rust, swapchain.c
pub type CONDITION_VARIABLE = RTL_CONDITION_VARIABLE;
// VkCommandBuffer: c2rust, swapchain.c
pub type VkCommandBuffer = *mut VkCommandBuffer_T;
// VkDevice: c2rust, swapchain.c
pub type VkDevice = *mut VkDevice_T;
// VkInstance: c2rust, swapchain.c
pub type VkInstance = *mut VkInstance_T;
// VkPhysicalDevice: c2rust, swapchain.c
pub type VkPhysicalDevice = *mut VkPhysicalDevice_T;
// VkQueue: c2rust, swapchain.c
pub type VkQueue = *mut VkQueue_T;
// ==== end port local types ====

// ==== port externs: C functions declared outside the island -- c2rust signature, clang calling convention (generated -- `rustconv port resolve`) ====
extern "C" {
    pub fn __wine_dbg_get_channel_flags(channel: *mut __wine_debug_channel) -> ::core::ffi::c_uchar; // dxgi_main.c
    pub fn ros_dbg_log(
        cls: __wine_debug_class,
        ch: *mut __wine_debug_channel,
        file: *const ::core::ffi::c_char,
        func: *const ::core::ffi::c_char,
        line: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int; // adapter.c
    pub fn vkd3d_acquire_vk_queue(queue: *mut ID3D12CommandQueue) -> VkQueue; // swapchain.c
    pub fn vkd3d_create_image_resource(
        device: *mut ID3D12Device,
        create_info: *const vkd3d_image_resource_create_info,
        resource: *mut *mut ID3D12Resource,
    ) -> HRESULT; // swapchain.c
    pub fn vkd3d_get_device_parent(device: *mut ID3D12Device) -> *mut IUnknown; // swapchain.c
    pub fn vkd3d_get_vk_device(device: *mut ID3D12Device) -> VkDevice; // swapchain.c
    pub fn vkd3d_get_vk_format(format: DXGI_FORMAT) -> VkFormat; // swapchain.c
    pub fn vkd3d_get_vk_physical_device(device: *mut ID3D12Device) -> VkPhysicalDevice; // swapchain.c
    pub fn vkd3d_get_vk_queue_family_index(queue: *mut ID3D12CommandQueue) -> uint32_t; // swapchain.c
    pub fn vkd3d_instance_from_device(device: *mut ID3D12Device) -> *mut vkd3d_instance; // swapchain.c
    pub fn vkd3d_instance_get_vk_instance(instance: *mut vkd3d_instance) -> VkInstance; // swapchain.c
    pub fn vkd3d_queue_signal_on_cpu(
        queue: *mut ID3D12CommandQueue,
        fence: *mut ID3D12Fence,
        value: uint64_t,
    ) -> HRESULT; // swapchain.c
    pub fn vkd3d_release_vk_queue(queue: *mut ID3D12CommandQueue); // swapchain.c
    pub fn vkd3d_resource_decref(resource: *mut ID3D12Resource) -> ULONG; // swapchain.c
    pub fn vkd3d_resource_incref(resource: *mut ID3D12Resource) -> ULONG; // swapchain.c
    pub fn wined3d_adapter_get_decode_profile_count(
        adapter: *mut wined3d_adapter,
    ) -> ::core::ffi::c_uint; // device.c
    pub fn wined3d_adapter_get_identifier(
        adapter: *const wined3d_adapter,
        flags: uint32_t,
        identifier: *mut wined3d_adapter_identifier,
    ) -> HRESULT; // adapter.c
    pub fn wined3d_adapter_get_output(
        adapter: *const wined3d_adapter,
        idx: ::core::ffi::c_uint,
    ) -> *mut wined3d_output; // output.c
    pub fn wined3d_adapter_get_output_count(adapter: *const wined3d_adapter) -> ::core::ffi::c_uint; // adapter.c
    pub fn wined3d_adapter_get_video_memory_info(
        adapter: *const wined3d_adapter,
        node_idx: ::core::ffi::c_uint,
        group: wined3d_memory_segment_group,
        info: *mut wined3d_video_memory_info,
    ) -> HRESULT; // adapter.c
    pub fn wined3d_adapter_register_budget_change_notification(
        adapter: *const wined3d_adapter,
        event: HANDLE,
        cookie: *mut DWORD,
    ) -> HRESULT; // adapter.c
    pub fn wined3d_adapter_unregister_budget_change_notification(cookie: DWORD) -> HRESULT; // adapter.c
    pub fn wined3d_buffer_decref(buffer: *mut wined3d_buffer) -> ULONG; // adapter.c
    pub fn wined3d_create(flags: uint32_t) -> *mut wined3d; // factory.c
    pub fn wined3d_decref(wined3d: *mut wined3d) -> ULONG; // factory.c
    pub fn wined3d_device_create(
        wined3d: *mut wined3d,
        adapter: *mut wined3d_adapter,
        device_type: wined3d_device_type,
        focus_window: HWND,
        behaviour_flags: ::core::ffi::c_uint,
        surface_alignment: BYTE,
        feature_levels: *const wined3d_feature_level,
        feature_level_count: ::core::ffi::c_uint,
        device_parent: *mut wined3d_device_parent,
        device: *mut *mut wined3d_device,
    ) -> HRESULT; // device.c
    pub fn wined3d_device_decref(device: *mut wined3d_device) -> ULONG; // device.c
    pub fn wined3d_device_get_max_frame_latency(device: *const wined3d_device) -> ::core::ffi::c_uint; // device.c
    pub fn wined3d_device_set_max_frame_latency(
        device: *mut wined3d_device,
        max_frame_latency: ::core::ffi::c_uint,
    ); // device.c
    pub fn wined3d_get_adapter(
        wined3d: *const wined3d,
        idx: ::core::ffi::c_uint,
    ) -> *mut wined3d_adapter; // adapter.c
    pub fn wined3d_get_adapter_count(wined3d: *const wined3d) -> UINT; // factory.c
    pub fn wined3d_get_device_caps(
        adapter: *const wined3d_adapter,
        device_type: wined3d_device_type,
        caps: *mut wined3d_caps,
    ) -> HRESULT; // adapter.c
    pub fn wined3d_output_find_closest_matching_mode(
        output: *mut wined3d_output,
        mode: *mut wined3d_display_mode,
    ) -> HRESULT; // output.c
    pub fn wined3d_output_get_desc(
        output: *const wined3d_output,
        desc: *mut wined3d_output_desc,
    ) -> HRESULT; // output.c
    pub fn wined3d_output_get_display_mode(
        output: *const wined3d_output,
        mode: *mut wined3d_display_mode,
        rotation: *mut wined3d_display_rotation,
    ) -> HRESULT; // output.c
    pub fn wined3d_output_get_mode(
        output: *mut wined3d_output,
        format_id: wined3d_format_id,
        scanline_ordering: wined3d_scanline_ordering,
        mode_idx: ::core::ffi::c_uint,
        mode: *mut wined3d_display_mode,
        cached: bool,
    ) -> HRESULT; // output.c
    pub fn wined3d_output_get_mode_count(
        output: *mut wined3d_output,
        format_id: wined3d_format_id,
        scanline_ordering: wined3d_scanline_ordering,
        cached: bool,
    ) -> ::core::ffi::c_uint; // output.c
    pub fn wined3d_output_release_ownership(output: *const wined3d_output); // output.c
    pub fn wined3d_output_set_gamma_ramp(
        output: *mut wined3d_output,
        ramp: *const wined3d_gamma_ramp,
    ) -> HRESULT; // output.c
    pub fn wined3d_output_take_ownership(output: *const wined3d_output, exclusive: BOOL) -> HRESULT; // output.c
    pub fn wined3d_register_window(
        wined3d: *mut wined3d,
        window: HWND,
        device: *mut wined3d_device,
        flags: ::core::ffi::c_uint,
    ) -> BOOL; // factory.c
    pub fn wined3d_resource_get_desc(
        resource: *const wined3d_resource,
        desc: *mut wined3d_resource_desc,
    ); // resource.c
    pub fn wined3d_resource_get_sub_resource_count(
        resource: *mut wined3d_resource,
    ) -> ::core::ffi::c_uint; // resource.c
    pub fn wined3d_resource_get_sub_resource_desc(
        resource: *mut wined3d_resource,
        sub_resource_idx: ::core::ffi::c_uint,
        desc: *mut wined3d_sub_resource_desc,
    ) -> HRESULT; // resource.c
    pub fn wined3d_resource_map(
        resource: *mut wined3d_resource,
        sub_resource_idx: ::core::ffi::c_uint,
        map_desc: *mut wined3d_map_desc,
        box_0: *const wined3d_box,
        flags: uint32_t,
    ) -> HRESULT; // resource.c
    pub fn wined3d_resource_unmap(
        resource: *mut wined3d_resource,
        sub_resource_idx: ::core::ffi::c_uint,
    ) -> HRESULT; // resource.c
    pub fn wined3d_swapchain_create(
        device: *mut wined3d_device,
        desc: *const wined3d_swapchain_desc,
        state_parent: *mut wined3d_swapchain_state_parent,
        parent: *mut ::core::ffi::c_void,
        parent_ops: *const wined3d_parent_ops,
        swapchain: *mut *mut wined3d_swapchain,
    ) -> HRESULT; // device.c
    pub fn wined3d_swapchain_decref(swapchain: *mut wined3d_swapchain) -> ULONG; // device.c
    pub fn wined3d_swapchain_get_back_buffer(
        swapchain: *const wined3d_swapchain,
        backbuffer_idx: UINT,
    ) -> *mut wined3d_texture; // resource.c
    pub fn wined3d_swapchain_get_desc(
        swapchain: *const wined3d_swapchain,
        desc: *mut wined3d_swapchain_desc,
    ); // resource.c
    pub fn wined3d_swapchain_get_frame_latency_waitable_object(
        swapchain: *mut wined3d_swapchain,
    ) -> HANDLE; // swapchain.c
    pub fn wined3d_swapchain_get_max_frame_latency(
        swapchain: *mut wined3d_swapchain,
        latency: *mut ::core::ffi::c_uint,
    ) -> HRESULT; // swapchain.c
    pub fn wined3d_swapchain_get_state(
        swapchain: *mut wined3d_swapchain,
    ) -> *mut wined3d_swapchain_state; // swapchain.c
    pub fn wined3d_swapchain_incref(swapchain: *mut wined3d_swapchain) -> ULONG; // swapchain.c
    pub fn wined3d_swapchain_present(
        swapchain: *mut wined3d_swapchain,
        src_rect: *const RECT,
        dst_rect: *const RECT,
        dst_window_override: HWND,
        swap_interval: ::core::ffi::c_uint,
        flags: uint32_t,
    ) -> HRESULT; // swapchain.c
    pub fn wined3d_swapchain_resize_buffers(
        swapchain: *mut wined3d_swapchain,
        buffer_count: ::core::ffi::c_uint,
        width: ::core::ffi::c_uint,
        height: ::core::ffi::c_uint,
        format_id: wined3d_format_id,
        multisample_type: wined3d_multisample_type,
        multisample_quality: ::core::ffi::c_uint,
        flags: ::core::ffi::c_uint,
    ) -> HRESULT; // swapchain.c
    pub fn wined3d_swapchain_set_max_frame_latency(
        swapchain: *mut wined3d_swapchain,
        latency: ::core::ffi::c_uint,
    ) -> HRESULT; // swapchain.c
    pub fn wined3d_swapchain_state_create(
        desc: *const wined3d_swapchain_desc,
        window: HWND,
        wined3d: *mut wined3d,
        state_parent: *mut wined3d_swapchain_state_parent,
        state: *mut *mut wined3d_swapchain_state,
    ) -> HRESULT; // swapchain.c
    pub fn wined3d_swapchain_state_destroy(state: *mut wined3d_swapchain_state); // swapchain.c
    pub fn wined3d_swapchain_state_get_size(
        state: *const wined3d_swapchain_state,
        width: *mut ::core::ffi::c_uint,
        height: *mut ::core::ffi::c_uint,
    ); // swapchain.c
    pub fn wined3d_swapchain_state_is_windowed(state: *const wined3d_swapchain_state) -> BOOL; // swapchain.c
    pub fn wined3d_swapchain_state_resize_target(
        state: *mut wined3d_swapchain_state,
        mode: *const wined3d_display_mode,
    ) -> HRESULT; // swapchain.c
    pub fn wined3d_swapchain_state_set_fullscreen(
        state: *mut wined3d_swapchain_state,
        desc: *const wined3d_swapchain_desc,
        mode: *const wined3d_display_mode,
    ) -> HRESULT; // swapchain.c
    pub fn wined3d_texture_create(
        device: *mut wined3d_device,
        desc: *const wined3d_resource_desc,
        layer_count: UINT,
        level_count: ::core::ffi::c_uint,
        flags: uint32_t,
        data: *const wined3d_sub_resource_data,
        parent: *mut ::core::ffi::c_void,
        parent_ops: *const wined3d_parent_ops,
        texture: *mut *mut wined3d_texture,
    ) -> HRESULT; // device.c
    pub fn wined3d_texture_decref(texture: *mut wined3d_texture) -> ULONG; // device.c
    pub fn wined3d_texture_from_resource(resource: *mut wined3d_resource) -> *mut wined3d_texture; // resource.c
    pub fn wined3d_texture_get_dc(
        texture: *mut wined3d_texture,
        sub_resource_idx: ::core::ffi::c_uint,
        dc: *mut HDC,
    ) -> HRESULT; // resource.c
    pub fn wined3d_texture_get_parent(texture: *const wined3d_texture) -> *mut ::core::ffi::c_void; // swapchain.c
    pub fn wined3d_texture_get_swapchain(texture: *mut wined3d_texture) -> *mut wined3d_swapchain; // resource.c
    pub fn wined3d_texture_release_dc(
        texture: *mut wined3d_texture,
        sub_resource_idx: ::core::ffi::c_uint,
        dc: HDC,
    ) -> HRESULT; // resource.c
    pub fn wined3d_unregister_windows(wined3d: *mut wined3d); // factory.c
}
extern "system" {
    pub fn wined3d_mutex_lock(); // adapter.c
    pub fn wined3d_mutex_unlock(); // adapter.c
}
pub use win32macros_rust::WINE_ERR as ERR; // sdk alias
pub use win32macros_rust::WINE_FIXME as FIXME; // sdk alias
pub use win32macros_rust::WINE_TRACE as TRACE; // sdk alias
pub use win32macros_rust::WINE_WARN as WARN; // sdk alias
// ==== end port externs ====

// ==== port resolve: wine debug channels (generated) ====
pub type __wine_debug_class = ::core::ffi::c_int; // enum, wine/debug.h
#[repr(C)]
pub struct __wine_debug_channel { // wine/debug.h
    pub flags: ::core::ffi::c_uchar,
    pub name: [::core::ffi::c_char; 15],
}
pub static mut __wine_dbch_dxgi: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x64\x78\x67\x69\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch_winediag: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x77\x69\x6e\x65\x64\x69\x61\x67\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch___default: *mut __wine_debug_channel =
    unsafe { &raw mut __wine_dbch_dxgi };
// ==== end wine debug channels ====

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
pub static IID_IWineDXGIAdapter: GUID = GUID { Data1: 0x17399d75, Data2: 0x964e, Data3: 0x4c03, Data4: [0x99, 0xf8, 0x9d, 0x4f, 0xd1, 0x96, 0xdd, 0x62] };
#[no_mangle]
pub static IID_IWineDXGIDevice: GUID = GUID { Data1: 0x3e1ff30b, Data2: 0xc951, Data3: 0x48c3, Data4: [0xb0, 0x10, 0x0f, 0xb4, 0x9f, 0x3d, 0xca, 0x71] };
#[no_mangle]
pub static IID_IWineDXGIDeviceParent: GUID = GUID { Data1: 0xf2b918f3, Data2: 0x603f, Data3: 0x430a, Data4: [0x9c, 0xcd, 0x55, 0x87, 0x2b, 0x6e, 0x85, 0xdf] };
#[no_mangle]
pub static IID_IWineDXGIFactory: GUID = GUID { Data1: 0xea02a0d1, Data2: 0x4c95, Data3: 0x488a, Data4: [0xa8, 0x2c, 0x60, 0x34, 0x62, 0x1e, 0x8c, 0x4f] };
#[no_mangle]
pub static IID_IWineDXGISwapChainFactory: GUID = GUID { Data1: 0x53cb4ff0, Data2: 0xc25a, Data3: 0x4164, Data4: [0xa8, 0x91, 0x0e, 0x83, 0xdb, 0x0a, 0x7a, 0xac] };
// ==== end INITGUID storage ====

// ==== port macros: SDK header macros, lowered from the preprocessor's own expansion (generated -- re-run `rustconv port macros`) ====
#[macro_export] macro_rules! CreateWindowA { ($p0:expr, $p1:expr, $p2:expr, $p3:expr, $p4:expr, $p5:expr, $p6:expr, $p7:expr, $p8:expr, $p9:expr, $p10:expr $(,)?) => { CreateWindowExA(((0) as _), (($p0) as _), (($p1) as _), (($p2) as _), (($p3) as _), (($p4) as _), (($p5) as _), (($p6) as _), (($p7) as _), (($p8) as _), (($p9) as _), (($p10) as _)) }; } // gen:b82d9b081d79
#[macro_export] macro_rules! max { ($p0:expr, $p1:expr $(,)?) => { (if ((($p0 > $p1) as c_int)) as isize != 0 { $p0 } else { $p1 }) }; } // gen:29bb71d79dfd
#[macro_export] macro_rules! min { ($p0:expr, $p1:expr $(,)?) => { (if ((($p0 < $p1) as c_int)) as isize != 0 { $p0 } else { $p1 }) }; } // gen:fb1d8a90940a
pub const DXGI_ERROR_INVALID_CALL: HRESULT = ((0x887A0001u32) as HRESULT); // gen:3976d970a209
pub const DXGI_ERROR_MORE_DATA: HRESULT = ((0x887A0003u32) as HRESULT); // gen:ef9c6aa7e26d
pub const DXGI_ERROR_NOT_CURRENTLY_AVAILABLE: HRESULT = ((0x887A0022u32) as HRESULT); // gen:f6f332d1beb8
pub const DXGI_ERROR_NOT_FOUND: HRESULT = ((0x887A0002u32) as HRESULT); // gen:381029005440
pub const DXGI_ERROR_SDK_COMPONENT_MISSING: HRESULT = ((0x887A002Du32) as HRESULT); // gen:c5b5e038a5de
pub const DXGI_ERROR_UNSUPPORTED: HRESULT = ((0x887A0004u32) as HRESULT); // gen:db205d2fa5cd
pub const DXGI_STATUS_MODE_CHANGE_IN_PROGRESS: HRESULT = ((0x087A0008) as HRESULT); // gen:822d6e2aaaea
pub const DXGI_STATUS_OCCLUDED: HRESULT = ((0x087A0001) as HRESULT); // gen:3d067dc048df
pub const E_ACCESSDENIED: HRESULT = ((0x80070005u32) as HRESULT); // gen:97ace9e06777
pub const E_FAIL: HRESULT = ((0x80004005u32) as HRESULT); // gen:1275c1cb9e8d
pub const E_INVALIDARG: HRESULT = ((0x80070057u32) as HRESULT); // gen:cd8a52171603
pub const E_NOINTERFACE: HRESULT = ((0x80004002u32) as HRESULT); // gen:80daa5b2ffa6
pub const E_NOTIMPL: HRESULT = ((0x80004001u32) as HRESULT); // gen:cbf314acc21c
pub const E_OUTOFMEMORY: HRESULT = ((0x8007000Eu32) as HRESULT); // gen:98bee37aa995
pub const E_POINTER: HRESULT = ((0x80004003u32) as HRESULT); // gen:f72eeacc5d42
pub const HWND_BOTTOM: HWND = 0x1usize as HWND; // gen:3af1c3ba541f
#[inline] // gen:ef582e5c2f25
pub unsafe fn ID3D12CommandQueue_AddRef(This: *mut ID3D12CommandQueue) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:ea8abd9bddd5
pub unsafe fn ID3D12CommandQueue_GetDesc(This: *mut ID3D12CommandQueue) -> D3D12_COMMAND_QUEUE_DESC { let mut __ret: D3D12_COMMAND_QUEUE_DESC = core::mem::zeroed(); *((*(*This).lpVtbl).GetDesc.unwrap_unchecked())(This, &mut __ret) } // widl C wrapper (struct return)
#[inline] // gen:54d3e2030571
pub unsafe fn ID3D12CommandQueue_GetDevice(This: *mut ID3D12CommandQueue, riid: *const IID, device: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).GetDevice.unwrap_unchecked())(This, riid, device) } // widl C wrapper
#[inline] // gen:60895fe3d7a0
pub unsafe fn ID3D12CommandQueue_Release(This: *mut ID3D12CommandQueue) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:9ab8975ee914
pub unsafe fn ID3D12CommandQueue_Signal(This: *mut ID3D12CommandQueue, fence: *mut ID3D12Fence, value: UINT64) -> HRESULT { ((*(*This).lpVtbl).Signal.unwrap_unchecked())(This, fence, value) } // widl C wrapper
#[inline] // gen:283434a9a05c
pub unsafe fn ID3D12Device_AddRef(This: *mut ID3D12Device) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:ca710ca11f62
pub unsafe fn ID3D12Device_CreateFence(This: *mut ID3D12Device, initial_value: UINT64, flags: D3D12_FENCE_FLAGS, riid: *const IID, fence: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).CreateFence.unwrap_unchecked())(This, initial_value, flags, riid, fence) } // widl C wrapper
#[inline] // gen:cb51d95c0f71
pub unsafe fn ID3D12Device_QueryInterface(This: *mut ID3D12Device, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:6f7ecb3222c9
pub unsafe fn ID3D12Device_Release(This: *mut ID3D12Device) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:674e2aac1720
pub unsafe fn ID3D12Fence_Release(This: *mut ID3D12Fence) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:e5e10a705542
pub unsafe fn ID3D12Fence_SetEventOnCompletion(This: *mut ID3D12Fence, value: UINT64, event: HANDLE) -> HRESULT { ((*(*This).lpVtbl).SetEventOnCompletion.unwrap_unchecked())(This, value, event) } // widl C wrapper
#[inline] // gen:ae7d2fc2e6e7
pub unsafe fn ID3D12Resource_AddRef(This: *mut ID3D12Resource) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:be799ac1d79b
pub unsafe fn ID3D12Resource_QueryInterface(This: *mut ID3D12Resource, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:014278622d3a
pub unsafe fn ID3D12Resource_Release(This: *mut ID3D12Resource) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:64e91d42911f
pub unsafe fn IDXGIAdapter1_GetDesc1(This: *mut IDXGIAdapter1, pDesc: *mut DXGI_ADAPTER_DESC1) -> HRESULT { ((*(*This).lpVtbl).GetDesc1.unwrap_unchecked())(This, pDesc) } // widl C wrapper
#[inline] // gen:ee0d8635f7c3
pub unsafe fn IDXGIAdapter1_QueryInterface(This: *mut IDXGIAdapter1, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:569a94bd755b
pub unsafe fn IDXGIAdapter1_Release(This: *mut IDXGIAdapter1) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:24220e76662d
pub unsafe fn IDXGIAdapter_AddRef(This: *mut IDXGIAdapter) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:9b19f93e5b9e
pub unsafe fn IDXGIAdapter_EnumOutputs(This: *mut IDXGIAdapter, output_idx: UINT, output: *mut *mut IDXGIOutput) -> HRESULT { ((*(*This).lpVtbl).EnumOutputs.unwrap_unchecked())(This, output_idx, output) } // widl C wrapper
#[inline] // gen:2145caed9fc2
pub unsafe fn IDXGIAdapter_GetParent(This: *mut IDXGIAdapter, riid: *const IID, parent: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).GetParent.unwrap_unchecked())(This, riid, parent) } // widl C wrapper
#[inline] // gen:92ab6200cd1f
pub unsafe fn IDXGIAdapter_QueryInterface(This: *mut IDXGIAdapter, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:e784689342ca
pub unsafe fn IDXGIAdapter_Release(This: *mut IDXGIAdapter) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:e620d27ef25c
pub unsafe fn IDXGIDevice_QueryInterface(This: *mut IDXGIDevice, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:fb203f3e6a3c
pub unsafe fn IDXGIFactory_QueryInterface(This: *mut IDXGIFactory, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:f330f62135de
pub unsafe fn IDXGIOutput_AddRef(This: *mut IDXGIOutput) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:b5458d3c8c9c
pub unsafe fn IDXGIOutput_GetDesc(This: *mut IDXGIOutput, desc: *mut DXGI_OUTPUT_DESC) -> HRESULT { ((*(*This).lpVtbl).GetDesc.unwrap_unchecked())(This, desc) } // widl C wrapper
#[inline] // gen:87802d0cffed
pub unsafe fn IDXGIOutput_Release(This: *mut IDXGIOutput) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:7b023999dc24
pub unsafe fn IDXGIResource1_AddRef(This: *mut IDXGIResource1) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:e4237d44140c
pub unsafe fn IDXGIResource1_GetDevice(This: *mut IDXGIResource1, riid: *const IID, device: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).GetDevice.unwrap_unchecked())(This, riid, device) } // widl C wrapper
#[inline] // gen:518eff205acf
pub unsafe fn IDXGIResource1_GetParent(This: *mut IDXGIResource1, riid: *const IID, parent: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).GetParent.unwrap_unchecked())(This, riid, parent) } // widl C wrapper
#[inline] // gen:7d3bba3ce315
pub unsafe fn IDXGIResource1_GetPrivateData(This: *mut IDXGIResource1, guid: *const GUID, data_size: *mut UINT, data: *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).GetPrivateData.unwrap_unchecked())(This, guid, data_size, data) } // widl C wrapper
#[inline] // gen:cd6cfb5116a1
pub unsafe fn IDXGIResource1_QueryInterface(This: *mut IDXGIResource1, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:2f9cc385fe3d
pub unsafe fn IDXGIResource1_Release(This: *mut IDXGIResource1) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:a9e1249f11a4
pub unsafe fn IDXGIResource1_SetPrivateData(This: *mut IDXGIResource1, guid: *const GUID, data_size: UINT, data: *const ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).SetPrivateData.unwrap_unchecked())(This, guid, data_size, data) } // widl C wrapper
#[inline] // gen:bc086d5b6234
pub unsafe fn IDXGIResource1_SetPrivateDataInterface(This: *mut IDXGIResource1, guid: *const GUID, object: *const IUnknown) -> HRESULT { ((*(*This).lpVtbl).SetPrivateDataInterface.unwrap_unchecked())(This, guid, object) } // widl C wrapper
#[inline] // gen:06d9fa75e0f7
pub unsafe fn IDXGIResource_AddRef(This: *mut IDXGIResource) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:534cb798cea2
pub unsafe fn IDXGIResource_GetDevice(This: *mut IDXGIResource, riid: *const IID, device: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).GetDevice.unwrap_unchecked())(This, riid, device) } // widl C wrapper
#[inline] // gen:1ec2fa81c0f9
pub unsafe fn IDXGIResource_GetParent(This: *mut IDXGIResource, riid: *const IID, parent: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).GetParent.unwrap_unchecked())(This, riid, parent) } // widl C wrapper
#[inline] // gen:f7a5c3311a0f
pub unsafe fn IDXGIResource_GetPrivateData(This: *mut IDXGIResource, guid: *const GUID, data_size: *mut UINT, data: *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).GetPrivateData.unwrap_unchecked())(This, guid, data_size, data) } // widl C wrapper
#[inline] // gen:488719a75b68
pub unsafe fn IDXGIResource_QueryInterface(This: *mut IDXGIResource, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:20434965ca3c
pub unsafe fn IDXGIResource_Release(This: *mut IDXGIResource) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:a0adad667390
pub unsafe fn IDXGIResource_SetPrivateData(This: *mut IDXGIResource, guid: *const GUID, data_size: UINT, data: *const ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).SetPrivateData.unwrap_unchecked())(This, guid, data_size, data) } // widl C wrapper
#[inline] // gen:3e928ee04b31
pub unsafe fn IDXGIResource_SetPrivateDataInterface(This: *mut IDXGIResource, guid: *const GUID, object: *const IUnknown) -> HRESULT { ((*(*This).lpVtbl).SetPrivateDataInterface.unwrap_unchecked())(This, guid, object) } // widl C wrapper
#[inline] // gen:3800767200e7
pub unsafe fn IDXGISurface1_AddRef(This: *mut IDXGISurface1) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:8d740f54da67
pub unsafe fn IDXGISurface2_AddRef(This: *mut IDXGISurface2) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:7600eee962ba
pub unsafe fn IDXGISurface_Release(This: *mut IDXGISurface) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:a478b5fa6bd1
pub unsafe fn IDXGISwapChain4_GetContainingOutput(This: *mut IDXGISwapChain4, output: *mut *mut IDXGIOutput) -> HRESULT { ((*(*This).lpVtbl).GetContainingOutput.unwrap_unchecked())(This, output) } // widl C wrapper
#[inline] // gen:5a913519fa7a
pub unsafe fn IDXGISwapChain4_GetFullscreenState(This: *mut IDXGISwapChain4, fullscreen: *mut BOOL, target: *mut *mut IDXGIOutput) -> HRESULT { ((*(*This).lpVtbl).GetFullscreenState.unwrap_unchecked())(This, fullscreen, target) } // widl C wrapper
#[inline] // gen:6ad0b58c268c
pub unsafe fn IUnknown_AddRef(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:38acc17a31e7
pub unsafe fn IUnknown_QueryInterface(This: *mut IUnknown, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:aa234a85a98a
pub unsafe fn IUnknown_Release(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:bb1333535b8b
pub unsafe fn IWineDXGIAdapter_AddRef(This: *mut IWineDXGIAdapter) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:966e06db07df
pub unsafe fn IWineDXGIAdapter_GetParent(This: *mut IWineDXGIAdapter, riid: *const IID, parent: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).GetParent.unwrap_unchecked())(This, riid, parent) } // widl C wrapper
#[inline] // gen:f48473b042aa
pub unsafe fn IWineDXGIAdapter_QueryInterface(This: *mut IWineDXGIAdapter, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:f4842489b413
pub unsafe fn IWineDXGIAdapter_Release(This: *mut IWineDXGIAdapter) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:5f5203ef7b14
pub unsafe fn IWineDXGIDeviceParent_Release(This: *mut IWineDXGIDeviceParent) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:f46fcf0406c8
pub unsafe fn IWineDXGIDeviceParent_get_wined3d_device_parent(This: *mut IWineDXGIDeviceParent) -> *mut wined3d_device_parent { ((*(*This).lpVtbl).get_wined3d_device_parent.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:3825ce83d36f
pub unsafe fn IWineDXGIDeviceParent_register_swapchain_texture(This: *mut IWineDXGIDeviceParent, texture: *mut wined3d_texture, texture_flags: ::core::ffi::c_uint, ret_surface: *mut *mut IDXGISurface) -> HRESULT { ((*(*This).lpVtbl).register_swapchain_texture.unwrap_unchecked())(This, texture, texture_flags, ret_surface) } // widl C wrapper
#[inline] // gen:29a478b90487
pub unsafe fn IWineDXGIDevice_AddRef(This: *mut IWineDXGIDevice) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:1fe321d3407a
pub unsafe fn IWineDXGIDevice_GetAdapter(This: *mut IWineDXGIDevice, adapter: *mut *mut IDXGIAdapter) -> HRESULT { ((*(*This).lpVtbl).GetAdapter.unwrap_unchecked())(This, adapter) } // widl C wrapper
#[inline] // gen:f5bfac47e3de
pub unsafe fn IWineDXGIDevice_QueryInterface(This: *mut IWineDXGIDevice, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:7e37ede18acd
pub unsafe fn IWineDXGIDevice_Release(This: *mut IWineDXGIDevice) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:46cbd6b7182a
pub unsafe fn IWineDXGIFactory_AddRef(This: *mut IWineDXGIFactory) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:4ca8884539b6
pub unsafe fn IWineDXGIFactory_CreateSwapChainForHwnd(This: *mut IWineDXGIFactory, pDevice: *mut IUnknown, hWnd: HWND, pDesc: *const DXGI_SWAP_CHAIN_DESC1, pFullscreenDesc: *const DXGI_SWAP_CHAIN_FULLSCREEN_DESC, pRestrictToOutput: *mut IDXGIOutput, ppSwapChain: *mut *mut IDXGISwapChain1) -> HRESULT { ((*(*This).lpVtbl).CreateSwapChainForHwnd.unwrap_unchecked())(This, pDevice, hWnd, pDesc, pFullscreenDesc, pRestrictToOutput, ppSwapChain) } // widl C wrapper
#[inline] // gen:c1884289f73e
pub unsafe fn IWineDXGIFactory_EnumAdapters(This: *mut IWineDXGIFactory, adapter_idx: UINT, adapter: *mut *mut IDXGIAdapter) -> HRESULT { ((*(*This).lpVtbl).EnumAdapters.unwrap_unchecked())(This, adapter_idx, adapter) } // widl C wrapper
#[inline] // gen:e4c1aba77550
pub unsafe fn IWineDXGIFactory_QueryInterface(This: *mut IWineDXGIFactory, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:319e379101aa
pub unsafe fn IWineDXGIFactory_Release(This: *mut IWineDXGIFactory) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:89424290d4c7
pub unsafe fn IWineDXGISwapChainFactory_Release(This: *mut IWineDXGISwapChainFactory) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:1f86240384db
pub unsafe fn IWineDXGISwapChainFactory_create_swapchain(This: *mut IWineDXGISwapChainFactory, factory: *mut IDXGIFactory, window: HWND, desc: *const DXGI_SWAP_CHAIN_DESC1, fullscreen_desc: *const DXGI_SWAP_CHAIN_FULLSCREEN_DESC, output: *mut IDXGIOutput, swapchain: *mut *mut IDXGISwapChain1) -> HRESULT { ((*(*This).lpVtbl).create_swapchain.unwrap_unchecked())(This, factory, window, desc, fullscreen_desc, output, swapchain) } // widl C wrapper
pub type REFGUID = *const GUID; // gen:4c78e76f64d6
pub type REFIID = *const IID; // gen:c79168ffaea6
pub const S_FALSE: HRESULT = ((1) as HRESULT); // gen:b1b8213e7dac
pub const S_OK: HRESULT = ((0) as HRESULT); // gen:9969a2c48b97
pub const WINED3DERR_INVALIDCALL: HRESULT = (((((((1) as c_uint) << 31) | (((0x876) as c_uint) << 16)) | ((2156) as c_uint))) as HRESULT); // gen:71d0f13a48b5
pub const WINED3DOK_PRESENT_OCCLUDED: HRESULT = (((((((0) as c_uint) << 31) | (((0x876) as c_uint) << 16)) | ((2168) as c_uint))) as HRESULT); // gen:19dc87566b4a
pub use crate::{CreateWindowA, max, min};
// ==== end SDK header macros ====
