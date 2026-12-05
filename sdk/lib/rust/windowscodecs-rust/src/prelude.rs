//! windowscodecs-rust prelude — the single import surface the translated modules use.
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
// The CRT wide char: 16-bit unsigned on every Windows target (MSVC and mingw alike).
pub type wchar_t = u16;
extern "C" {
    // sdk/include/crt/wchar.h:2505 -- `wchar_t* __cdecl wmemchr(const wchar_t*, wchar_t, size_t)`.
    pub fn wmemchr(s: *const wchar_t, c: wchar_t, n: usize) -> *mut wchar_t;
    // setjmp trampolines, dll/win32/windowscodecs/rust_setjmp_shim.c. The C frame owns the jmp_buf;
    // the Rust body runs as the callback. Return 0: body ran, its HRESULT is in *hr. Return 1: the
    // library longjmp'd out, so the caller runs the C's error path.
    pub fn wincodecs_png_guard(png: png_structp, body: unsafe extern "C" fn(ctx: *mut c_void) -> HRESULT, ctx: *mut c_void, hr: *mut HRESULT) -> c_int;
    pub fn wincodecs_jmp_guard(body: unsafe extern "C" fn(ctx: *mut c_void, jmpbuf: *mut c_void) -> HRESULT, ctx: *mut c_void, hr: *mut HRESULT) -> c_int;
    pub fn wincodecs_longjmp(jmpbuf: *mut c_void) -> !;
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
pub use win32macros_rust::{ALIGN_UP, ARRAYSIZE, ARRAY_SIZE, ASSERT, C_ASSERT, CopyMemory, DBG_TYPECHECK, DBG_UNREFERENCED_LOCAL_VARIABLE, DPRINT1, DWLP_DLGPROC, DWLP_MSGRESULT, DWLP_USER, ERR_ON, FAILED_UNEXPECTEDLY, FD_SET, FD_ZERO, FIELD_OFFSET, FIXME_ON, GET_WHEEL_DELTA_WPARAM, GET_X_LPARAM, GET_Y_LPARAM, GetAValue, GetBValue, GetGValue, GetRValue, HIBYTE, HIWORD, HRESULT_FROM_WIN32, HandleToUlong, IDE_SET_ADVANCE_PIO_MODE, IDE_SET_DEFAULT_PIO_MODE, IDE_SET_MWDMA_MODE, IDE_SET_SWDMA_MODE, IDE_SET_UDMA_MODE, INVALID_HANDLE_VALUE, IS_INTRESOURCE, InitializeObjectAttributes, IntToPtr, InterlockedCompareExchange, InterlockedCompareExchangePointer, InterlockedDecrement, InterlockedDecrement64, InterlockedExchange, InterlockedExchangePointer, InterlockedIncrement, InterlockedIncrement64, IsContainerPartition, IsEqualGUID, IsFTPartition, IsRecognizedPartition, LANGIDFROMLCID, LOBYTE, LOWORD, LongToHandle, LongToPtr, MAKEINTATOM, MAKEINTRESOURCEA, MAKEINTRESOURCEW, MAKELANGID, MAKELCID, MAKELONG, MAKEWORD, MoveMemory, PAGE_ROUND_UP, PRIMARYLANGID, PtrToInt, PtrToLong, PtrToUint, PtrToUlong, RGB, RGBA, RTL_CONSTANT_STRING, RTL_CONTAINS_FIELD, RTL_FIELD_SIZE, RTL_NUMBER_OF, RTL_NUMBER_OF_FIELD, RTL_SIZEOF_THROUGH_FIELD, RtlCopyMemory, RtlFillMemory, RtlGetProcessHeap, RtlMoveMemory, RtlSecureZeroMemory, RtlZeroMemory, SORTIDFROMLCID, SRB_STATUS, SUBLANGID, SecureZeroMemory, TRACE_ON, UIntToPtr, ULongToHandle, ULongToPtr, UNICODE_NULL, UNIMPLEMENTED_DBGBREAK, UNREACHABLE, UNREFERENCED_PARAMETER, UintToPtr, UlongToHandle, UlongToPtr, WARN_ON, WINE_ERR, WINE_ERR_, WINE_FIXME, WINE_FIXME_, WINE_TRACE, WINE_TRACE_, WINE_WARN, WINE_WARN_, ZeroMemory, __HRESULT_FROM_WIN32, __debugbreak, __p___argc, __p___argv, __p___wargv, __p__environ, __p__pgmptr, __p__wenviron, __p__wpgmptr, __wine_dprintf, __wine_is_debug_on, _byteswap_uint64, _byteswap_ulong, _byteswap_ushort, _countof, debugstr_a, debugstr_an, debugstr_fourcc, debugstr_guid, debugstr_variant, debugstr_vt, debugstr_w, debugstr_wn, heap_alloc, heap_alloc_zero, heap_calloc, heap_free, heap_realloc, iswalnum, iswalpha, iswcntrl, iswdigit, iswgraph, iswlower, iswprint, iswpunct, iswspace, iswupper, iswxdigit, lrintf, strlenW, tolowerW, wide_bytes, wine_dbgstr_a, wine_dbgstr_fourcc, wine_dbgstr_guid, wine_dbgstr_longlong, wine_dbgstr_point, wine_dbgstr_rect, wine_dbgstr_variant, wine_dbgstr_vt, wine_dbgstr_w};

// The island re-exports the base NT identity: pub use ntdll_sys::nt::*;

// ==== port resolve: tree consensus (generated -- re-run `rustconv port resolve`) ====
pub const CLSCTX_INPROC_SERVER: tagCLSCTX = tagCLSCTX_CLSCTX_INPROC_SERVER; // island enum // gen:a0abdc106437
pub const CSTR_EQUAL: u32 = 2; // appwiz-rust/src/types_amd64.rs // gen:8f2b19b7f1f2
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
pub const ENCODER_OPTION_BITMAP_TRANSFORM: encoder_option = encoder_option_ENCODER_OPTION_BITMAP_TRANSFORM; // island enum // gen:690591603379
pub const ENCODER_OPTION_CHROMINANCE: encoder_option = encoder_option_ENCODER_OPTION_CHROMINANCE; // island enum // gen:5a18ffceb826
pub const ENCODER_OPTION_COMPRESSION_METHOD: encoder_option = encoder_option_ENCODER_OPTION_COMPRESSION_METHOD; // island enum // gen:8d6668390291
pub const ENCODER_OPTION_COMPRESSION_QUALITY: encoder_option = encoder_option_ENCODER_OPTION_COMPRESSION_QUALITY; // island enum // gen:7fa98ff8a292
pub const ENCODER_OPTION_END: encoder_option = encoder_option_ENCODER_OPTION_END; // island enum // gen:efb5a89125ff
pub const ENCODER_OPTION_FILTER: encoder_option = encoder_option_ENCODER_OPTION_FILTER; // island enum // gen:027cddc025e2
pub const ENCODER_OPTION_IMAGE_QUALITY: encoder_option = encoder_option_ENCODER_OPTION_IMAGE_QUALITY; // island enum // gen:119a3b0ae780
pub const ENCODER_OPTION_INTERLACE: encoder_option = encoder_option_ENCODER_OPTION_INTERLACE; // island enum // gen:50a2860ce31a
pub const ENCODER_OPTION_LUMINANCE: encoder_option = encoder_option_ENCODER_OPTION_LUMINANCE; // island enum // gen:997099ebc952
pub const ENCODER_OPTION_SUPPRESS_APP0: encoder_option = encoder_option_ENCODER_OPTION_SUPPRESS_APP0; // island enum // gen:ecd7bb5225ee
pub const ENCODER_OPTION_YCRCB_SUBSAMPLING: encoder_option = encoder_option_ENCODER_OPTION_YCRCB_SUBSAMPLING; // island enum // gen:093cb22e23ea
pub const EXTENSION_RECORD_TYPE: GifRecordType = GifRecordType_EXTENSION_RECORD_TYPE; // island enum // gen:dca35978fc11
pub const IMAGE_DESC_RECORD_TYPE: GifRecordType = GifRecordType_IMAGE_DESC_RECORD_TYPE; // island enum // gen:76609b788fd6
pub const JCS_CMYK: J_COLOR_SPACE = J_COLOR_SPACE_JCS_CMYK; // island enum // gen:95f224e0acd2
pub const JCS_GRAYSCALE: J_COLOR_SPACE = J_COLOR_SPACE_JCS_GRAYSCALE; // island enum // gen:3c0a45eb84b3
pub const JCS_RGB: J_COLOR_SPACE = J_COLOR_SPACE_JCS_RGB; // island enum // gen:35cbeff4bb3d
pub const JCS_UNKNOWN: J_COLOR_SPACE = J_COLOR_SPACE_JCS_UNKNOWN; // island enum // gen:103edc1548d9
pub const JCS_YCCK: J_COLOR_SPACE = J_COLOR_SPACE_JCS_YCCK; // island enum // gen:20542c4cabea
pub const JCS_YCbCr: J_COLOR_SPACE = J_COLOR_SPACE_JCS_YCbCr; // island enum // gen:87bd996b7795
pub const NORM_IGNORECASE: u32 = 1; // appwiz-rust/src/types_amd64.rs // gen:83c355240b52
pub const PROPBAG2_TYPE_DATA: tagPROPBAG2_TYPE = tagPROPBAG2_TYPE_PROPBAG2_TYPE_DATA; // island enum // gen:36292c90701e
pub const PVCF_USESTRCMPI: tagPROPVAR_COMPARE_FLAGS = tagPROPVAR_COMPARE_FLAGS_PVCF_USESTRCMPI; // island enum // gen:8194882cfdc8
pub const STATFLAG_NONAME: tagSTATFLAG = tagSTATFLAG_STATFLAG_NONAME; // island enum // gen:59d11b33bab1
pub const STGTY_STREAM: DWORD = 2; // ole32-rust/src/consts.rs // gen:cd07357387d8
pub const STREAM_SEEK_CUR: DWORD = 1; // comctl32-rust/src/prelude.rs // gen:fb3424458022
pub const STREAM_SEEK_END: DWORD = 2; // ole32-rust/src/consts.rs // gen:a8d972053bc6
pub const STREAM_SEEK_SET: DWORD = 0; // comctl32-rust/src/prelude.rs // gen:7efdff3b6280
pub const TERMINATE_RECORD_TYPE: GifRecordType = GifRecordType_TERMINATE_RECORD_TYPE; // island enum // gen:1ee7d97c8d40
pub const UNDEFINED_RECORD_TYPE: GifRecordType = GifRecordType_UNDEFINED_RECORD_TYPE; // island enum // gen:a3cb0faf298c
pub const VT_ARRAY: VARENUM = VARENUM_VT_ARRAY; // island enum // gen:b7cf6ea32767
pub const VT_BLOB: VARENUM = VARENUM_VT_BLOB; // island enum // gen:1806651ad755
pub const VT_BOOL: VARENUM = VARENUM_VT_BOOL; // island enum // gen:c4d7afe1136c
pub const VT_BSTR: VARENUM = VARENUM_VT_BSTR; // island enum // gen:a461f7adde45
pub const VT_CLSID: VARENUM = VARENUM_VT_CLSID; // island enum // gen:c8d63e4e26df
pub const VT_EMPTY: VARENUM = VARENUM_VT_EMPTY; // island enum // gen:0c7d1552c581
pub const VT_I1: VARENUM = VARENUM_VT_I1; // island enum // gen:e08015b695e2
pub const VT_I2: VARENUM = VARENUM_VT_I2; // island enum // gen:010912d91b32
pub const VT_I4: VARENUM = VARENUM_VT_I4; // island enum // gen:325d4c78ebc7
pub const VT_I8: VARENUM = VARENUM_VT_I8; // island enum // gen:d31a054fa518
pub const VT_LPSTR: VARENUM = VARENUM_VT_LPSTR; // island enum // gen:647f31ed059f
pub const VT_LPWSTR: VARENUM = VARENUM_VT_LPWSTR; // island enum // gen:4be80bfc4f76
pub const VT_R4: VARENUM = VARENUM_VT_R4; // island enum // gen:98fb144f74a6
pub const VT_R8: VARENUM = VARENUM_VT_R8; // island enum // gen:9236ca0d94f6
pub const VT_UI1: VARENUM = VARENUM_VT_UI1; // island enum // gen:0a4d59b8f3a6
pub const VT_UI2: VARENUM = VARENUM_VT_UI2; // island enum // gen:8ae9edefb88c
pub const VT_UI4: VARENUM = VARENUM_VT_UI4; // island enum // gen:339d5b7c5b19
pub const VT_UI8: VARENUM = VARENUM_VT_UI8; // island enum // gen:795e6f0b03ec
pub const VT_UNKNOWN: VARENUM = VARENUM_VT_UNKNOWN; // island enum // gen:b467b4210365
pub const VT_VECTOR: VARENUM = VARENUM_VT_VECTOR; // island enum // gen:f5e4ac0e7e39
pub const WICBitmapCacheOnLoad: WICBitmapCreateCacheOption = WICBitmapCreateCacheOption_WICBitmapCacheOnLoad; // island enum // gen:c64d0266b251
pub const WICBitmapDecoderCapabilityCanEnumerateMetadata: WICBitmapDecoderCapabilities = WICBitmapDecoderCapabilities_WICBitmapDecoderCapabilityCanEnumerateMetadata; // island enum // gen:977946764e95
pub const WICBitmapDitherTypeNone: WICBitmapDitherType = WICBitmapDitherType_WICBitmapDitherTypeNone; // island enum // gen:a62335f04a23
pub const WICBitmapEncoderNoCache: WICBitmapEncoderCacheOption = WICBitmapEncoderCacheOption_WICBitmapEncoderNoCache; // island enum // gen:d35dba229e89
pub const WICBitmapLockRead: WICBitmapLockFlags = WICBitmapLockFlags_WICBitmapLockRead; // island enum // gen:0094c858b7fa
pub const WICBitmapLockWrite: WICBitmapLockFlags = WICBitmapLockFlags_WICBitmapLockWrite; // island enum // gen:2ce0d884f188
pub const WICBitmapNoCache: WICBitmapCreateCacheOption = WICBitmapCreateCacheOption_WICBitmapNoCache; // island enum // gen:21813d540dcc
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
pub const WICBitmapPaletteTypeMedianCut: WICBitmapPaletteType = WICBitmapPaletteType_WICBitmapPaletteTypeMedianCut; // island enum // gen:be90ef111479
pub const WICBitmapTransformFlipHorizontal: WICBitmapTransformOptions = WICBitmapTransformOptions_WICBitmapTransformFlipHorizontal; // island enum // gen:4f5c3e1b280d
pub const WICBitmapTransformFlipVertical: WICBitmapTransformOptions = WICBitmapTransformOptions_WICBitmapTransformFlipVertical; // island enum // gen:5794a7e552d6
pub const WICBitmapTransformRotate180: WICBitmapTransformOptions = WICBitmapTransformOptions_WICBitmapTransformRotate180; // island enum // gen:4320222b5a48
pub const WICBitmapTransformRotate90: WICBitmapTransformOptions = WICBitmapTransformOptions_WICBitmapTransformRotate90; // island enum // gen:3fa7da71ea43
pub const WICColorContextProfile: WICColorContextType = WICColorContextType_WICColorContextProfile; // island enum // gen:95203d56e4d7
pub const WICComponentEnumerateDefault: WICComponentEnumerateOptions = WICComponentEnumerateOptions_WICComponentEnumerateDefault; // island enum // gen:1b05759cc339
pub const WICDdsAlphaModePremultiplied: WICDdsAlphaMode = WICDdsAlphaMode_WICDdsAlphaModePremultiplied; // island enum // gen:d33761b2446c
pub const WICDdsAlphaModeUnknown: WICDdsAlphaMode = WICDdsAlphaMode_WICDdsAlphaModeUnknown; // island enum // gen:fe0fcf8a0ddb
pub const WICDdsTexture1D: WICDdsDimension = WICDdsDimension_WICDdsTexture1D; // island enum // gen:1b3df68fe87e
pub const WICDdsTexture2D: WICDdsDimension = WICDdsDimension_WICDdsTexture2D; // island enum // gen:93cc6071083a
pub const WICDdsTexture3D: WICDdsDimension = WICDdsDimension_WICDdsTexture3D; // island enum // gen:2f595d93eb2b
pub const WICDdsTextureCube: WICDdsDimension = WICDdsDimension_WICDdsTextureCube; // island enum // gen:6a9ba62a0067
pub const WICDecodeMetadataCacheOnLoad: WICDecodeOptions = WICDecodeOptions_WICDecodeMetadataCacheOnLoad; // island enum // gen:c0e9433c19ce
pub const WICEncoder: WICComponentType = WICComponentType_WICEncoder; // island enum // gen:0c423411d637
pub const WICMetadataCreationAllowUnknown: WICMetadataCreationOptions = WICMetadataCreationOptions_WICMetadataCreationAllowUnknown; // island enum // gen:4555809bed6d
pub const WICMetadataCreationFailUnknown: WICMetadataCreationOptions = WICMetadataCreationOptions_WICMetadataCreationFailUnknown; // island enum // gen:f62ecc56b999
pub const WICMetadataReader: WICComponentType = WICComponentType_WICMetadataReader; // island enum // gen:a165ff1ba171
pub const WICPersistOptionMask: WICPersistOptions = WICPersistOptions_WICPersistOptionMask; // island enum // gen:b615452e7922
pub const WICPixelFormat: WICComponentType = WICComponentType_WICPixelFormat; // island enum // gen:7e5035a4a69a
pub const WICPixelFormatConverter: WICComponentType = WICComponentType_WICPixelFormatConverter; // island enum // gen:804c7c028659
pub const WICPixelFormatNumericRepresentationFloat: WICPixelFormatNumericRepresentation = WICPixelFormatNumericRepresentation_WICPixelFormatNumericRepresentationFloat; // island enum // gen:3df9c31c0f2e
pub const WICPixelFormatNumericRepresentationIndexed: WICPixelFormatNumericRepresentation = WICPixelFormatNumericRepresentation_WICPixelFormatNumericRepresentationIndexed; // island enum // gen:f83a1d6b0114
pub const WICPixelFormatNumericRepresentationUnsignedInteger: WICPixelFormatNumericRepresentation = WICPixelFormatNumericRepresentation_WICPixelFormatNumericRepresentationUnsignedInteger; // island enum // gen:ca96906d9452
pub const WICPixelFormatNumericRepresentationUnspecified: WICPixelFormatNumericRepresentation = WICPixelFormatNumericRepresentation_WICPixelFormatNumericRepresentationUnspecified; // island enum // gen:6ae49af96070
pub const WICPngFilterAdaptive: WICPngFilterOption = WICPngFilterOption_WICPngFilterAdaptive; // island enum // gen:568a7b4c1e15
pub const WICPngFilterUnspecified: WICPngFilterOption = WICPngFilterOption_WICPngFilterUnspecified; // island enum // gen:bfdcb7925151
pub const WICSectionAccessLevelRead: WICSectionAccessLevel = WICSectionAccessLevel_WICSectionAccessLevelRead; // island enum // gen:e664cd872cf0
pub const WICSectionAccessLevelReadWrite: WICSectionAccessLevel = WICSectionAccessLevel_WICSectionAccessLevelReadWrite; // island enum // gen:d8b1d4bd2768
pub const __WINE_DBCL_ERR: __wine_debug_class = 1; // appwiz-rust/src/prelude.rs // gen:dac17581090a
pub const __WINE_DBCL_WARN: __wine_debug_class = 2; // appwiz-rust/src/prelude.rs // gen:c0e447c40572
pub type __tagVARIANT = tagVARIANT__bindgen_ty_1___tagVARIANT; // island nested // gen:55ad3a256248
extern "C" {
    pub fn _finite(x: f64) -> i32; // calc-rust/src/prelude.rs // gen:fbba3be37245
    pub fn abs(x: i32) -> i32; // charmap-rust/src/prelude.rs // gen:0d23679e353a
    pub fn calloc(arg1: ::core::ffi::c_uint, arg2: ::core::ffi::c_uint) -> *mut ::core::ffi::c_void; // msvcrt-sys/src/bindgen_i386.rs // gen:d3193c100ce5
    pub fn floorf(x: f32) -> f32; // cnt-rust/src/cabi/math.rs // gen:4861ed19fff3
    pub fn free(p: *mut c_void); // activeds-rust/src/prelude.rs // gen:0ad441c3c230
    pub fn malloc(size: usize) -> *mut c_void; // activeds-rust/src/prelude.rs // gen:86a212c6fd14
    pub fn memchr(s: *const c_void, c: i32, n: usize) -> *mut c_void; // cmd-rust/src/prelude.rs // gen:40376f9ab53d
    pub fn png_create_info_struct(png_ptr: *mut c_void) -> png_infop; // user32-rust/src/windows/cursoricon.rs // gen:dbab56118869
    pub fn png_create_read_struct(user_png_ver: *const core::ffi::c_char, error_ptr: *mut c_void, error_fn: *mut c_void, warn_fn: *mut c_void) -> png_structp; // user32-rust/src/windows/cursoricon.rs // gen:8f49de4d2009
    pub fn png_destroy_read_struct(png_ptr_ptr: *mut png_structp, info_ptr_ptr: *mut png_infop, end_info_ptr_ptr: *mut png_infop); // user32-rust/src/windows/cursoricon.rs // gen:39fc1c6c3306
    pub fn png_error(png_ptr: *mut c_void, error_message: *const core::ffi::c_char); // user32-rust/src/windows/cursoricon.rs // gen:579020292f51
    pub fn png_get_color_type(png_ptr: *mut c_void, info_ptr: *mut c_void) -> u8; // user32-rust/src/windows/cursoricon.rs // gen:9d20f3141c3d
    pub fn png_get_io_ptr(png_ptr: *mut c_void) -> *mut c_void; // user32-rust/src/windows/cursoricon.rs // gen:b47fd00704a0
    pub fn png_read_image(png_ptr: *mut c_void, image: *mut *mut u8); // user32-rust/src/windows/cursoricon.rs // gen:a8059c50cb15
    pub fn png_read_info(png_ptr: *mut c_void, info_ptr: *mut c_void); // user32-rust/src/windows/cursoricon.rs // gen:3b1f678f5e48
    pub fn png_set_gray_to_rgb(png_ptr: *mut c_void); // user32-rust/src/windows/cursoricon.rs // gen:2032f5c07bec
    pub fn png_set_read_fn(png_ptr: *mut c_void, io_ptr: *mut c_void, read_data_fn: png_rw_ptr); // user32-rust/src/windows/cursoricon.rs // gen:b36189296df7
    pub fn powf(x: f32, y: f32) -> f32; // cnt-rust/src/cabi/math.rs // gen:31d5752c31bc
    pub fn realloc(p: *mut c_void, size: usize) -> *mut c_void; // activeds-rust/src/prelude.rs // gen:ce18447a16eb
    #[link_name = "_snwprintf"]
    pub fn swprintf(s: *mut u16, n: usize, fmt: *const u16, ...) -> c_int; // comdlg32-rust/src/prelude.rs // gen:190a2356c9e8
    pub fn wcscmp(a: *const u16, b: *const u16) -> c_int; // apphelp-rust/src/prelude.rs // gen:6f1e26b8a292
    pub fn wcsdup(s: *const u16) -> *mut u16; // comdlg32-rust/src/prelude.rs // gen:46bfd46e05ae
    pub fn wcstol(s: *const u16, endptr: *mut *mut u16, base: i32) -> i32; // cleanmgr-rust/src/prelude.rs // gen:023a9919fcb7
    pub fn wine_dbg_sprintf(format: *const ::core::ffi::c_char, ...) -> *const ::core::ffi::c_char; // winegdi-rust/src/types_i386.rs // gen:64f2d13938b7
    pub fn wine_dbgstr_wn(s: *const WCHAR, n: ::core::ffi::c_int) -> *const ::core::ffi::c_char; // winegdi-rust/src/types_i386.rs // gen:3dea959617ee
    pub static IID_IEnumString: GUID; // aclui-rust/src/types_amd64.rs // gen:5ecd66dfd34c
    pub static IID_IEnumUnknown: GUID; // aclui-rust/src/types_amd64.rs // gen:0b52c2fe2496
    pub static IID_ISequentialStream: GUID; // aclui-rust/src/types_amd64.rs // gen:c9c0decb2394
    pub static IID_IStream: GUID; // aclui-rust/src/types_amd64.rs // gen:fa5c22881679
}
extern "system" {
    pub fn CLSIDFromString(arg1: LPCOLESTR, arg2: LPCLSID) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:027bd053c436
    pub fn CloseHandle(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:4a43278b42fd
    pub fn CoCreateInstance( rclsid: *const CLSID, pUnkOuter: LPUNKNOWN, dwClsContext: DWORD, iid: *const IID, ppv: *mut LPVOID, ) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:37c979b076a1
    pub fn CoTaskMemAlloc(size: SIZE_T) -> LPVOID; // aclui-rust/src/types_i386.rs // gen:08edf66ac946
    pub fn CoTaskMemFree(ptr: LPVOID); // aclui-rust/src/types_i386.rs // gen:846a5162273d
    pub fn CoTaskMemRealloc(ptr: LPVOID, size: SIZE_T) -> LPVOID; // aclui-rust/src/types_i386.rs // gen:4860dc8f7b8c
    pub fn CompareStringW( Locale: LCID, dwCmpFlags: DWORD, lpString1: LPCWSTR, cchCount1: ::core::ffi::c_int, lpString2: LPCWSTR, cchCount2: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:56e947675cd0
    pub fn CreateCompatibleDC(hdc: HDC) -> HDC; // aclui-rust/src/types_i386.rs // gen:791328af02e4
    pub fn CreateFileMappingW( arg1: HANDLE, arg2: LPSECURITY_ATTRIBUTES, arg3: DWORD, arg4: DWORD, arg5: DWORD, arg6: LPCWSTR, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:8dbb86e9775c
    pub fn CreateFileW( arg1: LPCWSTR, arg2: DWORD, arg3: DWORD, arg4: LPSECURITY_ATTRIBUTES, arg5: DWORD, arg6: DWORD, arg7: HANDLE, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:90b2fdf62411
    pub fn CreateStreamOnHGlobal( hGlobal: HGLOBAL, fDeleteOnRelease: BOOL, ppstm: *mut LPSTREAM, ) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:d826b33f324f
    pub fn DeleteCriticalSection(arg1: PCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:7893eb6ab4e4
    pub fn DeleteDC(arg1: HDC) -> BOOL; // aclui-rust/src/types_i386.rs // gen:879520c6bc24
    pub fn DeleteObject(arg1: HGDIOBJ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:000f9d795415
    pub fn DisableThreadLibraryCalls(arg1: HMODULE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:111127023c7f
    pub fn EnterCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:b4d73724c7aa
    pub fn GetDIBits( hdc: HDC, hbm: HBITMAP, start: UINT, cLines: UINT, lpvBits: LPVOID, lpbmi: LPBITMAPINFO, usage: UINT, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:501e605948b1
    pub fn GetFileSizeEx(arg1: HANDLE, arg2: PLARGE_INTEGER) -> BOOL; // aclui-rust/src/types_i386.rs // gen:42db974baa0e
    pub fn GetIconInfo(arg1: HICON, arg2: PICONINFO) -> BOOL; // aclui-rust/src/types_i386.rs // gen:1a504cdda83b
    pub fn GetLastError() -> DWORD; // aclui-rust/src/types_i386.rs // gen:50e246193424
    pub fn GetObjectW(h: HANDLE, c: ::core::ffi::c_int, pv: LPVOID) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:aec63b366473
    pub fn GetPaletteEntries( hpal: HPALETTE, iStart: UINT, cEntries: UINT, pPalEntries: LPPALETTEENTRY, ) -> UINT; // aclui-rust/src/types_i386.rs // gen:61dd82692c40
    pub fn GetSystemInfo(arg1: LPSYSTEM_INFO); // aclui-rust/src/types_i386.rs // gen:f081721b8f5f
    pub fn GlobalAlloc(arg1: UINT, arg2: SIZE_T) -> HGLOBAL; // aclui-rust/src/types_i386.rs // gen:11e043ac3ce1
    pub fn GlobalLock(arg1: HGLOBAL) -> LPVOID; // aclui-rust/src/types_i386.rs // gen:d2174921f32f
    pub fn GlobalUnlock(arg1: HGLOBAL) -> BOOL; // aclui-rust/src/types_i386.rs // gen:004d9f695d6d
    pub fn InitializeCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:4cc9a88dd118
    pub fn InitializeCriticalSectionEx( lpCriticalSection: LPCRITICAL_SECTION, dwSpinCount: u32, Flags: u32, ) -> BOOL; // msvcrt-sys/src/bindgen_i386.rs // gen:90fdae6c8e87
    pub fn LeaveCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:d32c25758174
    pub fn MapViewOfFile( arg1: HANDLE, arg2: DWORD, arg3: DWORD, arg4: DWORD, arg5: SIZE_T, ) -> PVOID; // aclui-rust/src/types_i386.rs // gen:dbd1b9e35493
    pub fn PropVariantClear(pvar: *mut PROPVARIANT) -> HRESULT; // gdiplus-rust/src/prelude.rs // gen:4157cdb79939
    pub fn PropVariantCompareEx( propvar1: *const PROPVARIANT, propvar2: *const PROPVARIANT, uint: ::core::ffi::c_int, flags: ::core::ffi::c_int, ) -> INT; // mfplat-rust/src/prelude.rs // gen:40ed9ea0a562
    pub fn PropVariantCopy(pvarDest: *mut PROPVARIANT, pvarSrc: *const PROPVARIANT,) -> HRESULT; // mf-rust/src/prelude.rs // gen:8bbe5d4f164f
    pub fn ReadFile( arg1: HANDLE, arg2: PVOID, arg3: DWORD, arg4: PDWORD, arg5: LPOVERLAPPED, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:49bda6930c6d
    pub fn RegCloseKey(hKey: HKEY) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:d83c13224bef
    pub fn RegCreateKeyExW( hKey: HKEY, lpSubKey: LPCWSTR, Reserved: DWORD, lpClass: LPWSTR, dwOptions: DWORD, samDesired: REGSAM, lpSecurityAttributes: LPSECURITY_ATTRIBUTES, phkResult: PHKEY, lpdwDisposition: PDWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:987a8cb30309
    pub fn RegDeleteTreeW(arg1: HKEY, arg2: LPCWSTR) -> LSTATUS; // fontext-rust/src/types_i386.rs // gen:7e9cdd05f4e1
    pub fn RegEnumKeyExW( hKey: HKEY, dwIndex: DWORD, lpName: LPWSTR, lpcchName: LPDWORD, lpReserved: LPDWORD, lpClass: LPWSTR, lpcchClass: LPDWORD, lpftLastWriteTime: PFILETIME, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:8762af9c2c00
    pub fn RegGetValueW( hkey: HKEY, lpSubKey: LPCWSTR, lpValue: LPCWSTR, dwFlags: DWORD, pdwType: LPDWORD, pvData: PVOID, pcbData: LPDWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:6b953dafc98b
    pub fn RegOpenKeyExW( arg1: HKEY, arg2: LPCWSTR, arg3: DWORD, arg4: REGSAM, arg5: PHKEY, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:a5045db5aff0
    pub fn RegQueryInfoKeyW( hKey: HKEY, lpClass: LPWSTR, lpcchClass: LPDWORD, lpReserved: LPDWORD, lpcSubKeys: LPDWORD, lpcbMaxSubKeyLen: LPDWORD, lpcbMaxClassLen: LPDWORD, lpcValues: LPDWORD, lpcbMaxValueNameLen: LPDWORD, lpcbMaxValueLen: LPDWORD, lpcbSecurityDescriptor: LPDWORD, lpftLastWriteTime: PFILETIME, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:39a7cbd12206
    pub fn RegQueryValueExW( hKey: HKEY, lpValueName: LPCWSTR, lpReserved: LPDWORD, lpType: LPDWORD, lpData: LPBYTE, lpcbData: LPDWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:cef016468a4f
    pub fn RegSetValueExA( hKey: HKEY, lpValueName: LPCSTR, Reserved: DWORD, dwType: DWORD, lpData: *const BYTE, cbData: DWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:dc4e7a64bf23
    pub fn RegSetValueExW( hKey: HKEY, lpValueName: LPCWSTR, Reserved: DWORD, dwType: DWORD, lpData: *const BYTE, cbData: DWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:0e225f333c0f
    pub fn SHCreateStreamOnFileW(arg1: LPCWSTR, arg2: DWORD, arg3: *mut *mut IStream) -> HRESULT; // acppage-rust/src/types_i386.rs // gen:e06e5ddb5de3
    pub fn SHStrDupW(psz: LPCWSTR, ppwsz: *mut *mut WCHAR) -> HRESULT; // acppage-rust/src/types_i386.rs // gen:60fee15a9af5
    pub fn StringFromGUID2(id: *const GUID, str_: LPOLESTR, cmax: INT) -> INT; // aclui-rust/src/types_i386.rs // gen:e4bd2163ab64
    pub fn SysAllocStringLen(arg1: *const OLECHAR, ui: UINT) -> BSTR; // msctf-rust/src/types_i386.rs // gen:7656d3e73f6d
    pub fn SysFreeString(arg1: BSTR); // msctf-rust/src/types_i386.rs // gen:08ee99caa9e6
    pub fn UnmapViewOfFile(arg1: LPCVOID) -> BOOL; // aclui-rust/src/types_i386.rs // gen:80b0457f5c41
    pub fn VariantClear(arg1: *mut VARIANT) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:8c6dc22b6e59
    pub fn VariantCopy(arg1: *mut VARIANTARG, arg2: *const VARIANTARG) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:2c505245827f
    pub fn VariantInit(arg1: *mut VARIANT); // msctf-rust/src/types_i386.rs // gen:fca98c79a4f1
    pub fn lstrcatW(lpString1: LPWSTR, lpString2: LPCWSTR) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:09f7e4d3dd9f
    pub fn lstrcmpiW(arg1: LPCWSTR, arg2: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:f3454dea79d1
    pub fn lstrcpyW(lpString1: LPWSTR, lpString2: LPCWSTR) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:eea6eb419b40
    pub fn lstrcpynW(arg1: LPWSTR, arg2: LPCWSTR, arg3: ::core::ffi::c_int) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:0abd4a9770ae
    pub fn lstrlenW(arg1: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:244f3df56f54
}
// ==== end port resolve ====

// ==== port resolve: cross-TU definitions (generated) ====
pub use crate::windowscodecs::gifformat::APEReader_CreateInstance;
pub use crate::windowscodecs::bitmap::BitmapImpl_Create;
pub use crate::windowscodecs::scaler::BitmapScaler_Create;
pub use crate::windowscodecs::info::CreateComponentEnumerator;
pub use crate::windowscodecs::info::CreateComponentInfo;
pub use crate::windowscodecs::propertybag::CreatePropertyBag2;
pub use crate::windowscodecs::ddsformat::DdsDecoder_CreateInstance;
pub use crate::windowscodecs::ddsformat::DdsEncoder_CreateInstance;
pub use crate::windowscodecs::converter::FormatConverter_CreateInstance;
pub use crate::windowscodecs::gifformat::GCEReader_CreateInstance;
pub use crate::windowscodecs::gifformat::GifCommentReader_CreateInstance;
pub use crate::windowscodecs::gifformat::GifDecoder_CreateInstance;
pub use crate::windowscodecs::gifformat::GifEncoder_CreateInstance;
pub use crate::windowscodecs::gifformat::IMDReader_CreateInstance;
pub use crate::windowscodecs::icoformat::IcoDecoder_CreateInstance;
pub use crate::windowscodecs::metadatahandler::IfdMetadataReader_CreateInstance;
pub use crate::windowscodecs::imgfactory::ImagingFactory_CreateInstance;
pub use crate::windowscodecs::main::JpegDecoder_CreateInstance;
pub use crate::windowscodecs::main::JpegEncoder_CreateInstance;
pub use crate::windowscodecs::gifformat::LSDReader_CreateInstance;
pub use crate::windowscodecs::metadataquery::MetadataQueryReader_CreateInstance;
pub use crate::windowscodecs::metadataquery::MetadataQueryWriter_CreateInstance;
pub use crate::windowscodecs::metadatahandler::MetadataReader_Create;
pub use crate::windowscodecs::palette::PaletteImpl_Create;
pub use crate::windowscodecs::pngformat::PngChrmReader_CreateInstance;
pub use crate::windowscodecs::pngformat::PngDecoder_CreateInstance;
pub use crate::windowscodecs::pngformat::PngEncoder_CreateInstance;
pub use crate::windowscodecs::pngformat::PngGamaReader_CreateInstance;
pub use crate::windowscodecs::pngformat::PngHistReader_CreateInstance;
pub use crate::windowscodecs::pngformat::PngTextReader_CreateInstance;
pub use crate::windowscodecs::pngformat::PngTimeReader_CreateInstance;
pub use crate::windowscodecs::bmpdecode::ReadDataFunc;
pub use crate::windowscodecs::stream::StreamImpl_Create;
pub use crate::windowscodecs::tgaformat::TgaDecoder_CreateInstance;
pub use crate::windowscodecs::main::TiffDecoder_CreateInstance;
pub use crate::windowscodecs::main::TiffEncoder_CreateInstance;
pub use crate::windowscodecs::metadatahandler::UnknownMetadataReader_CreateInstance;
pub use crate::windowscodecs::tgaformat::WICBitmapDecoderCapabilityCanDecodeAllImages;
pub use crate::windowscodecs::tgaformat::WICBitmapDecoderCapabilityCanDecodeSomeImages;
pub use crate::windowscodecs::info::WICConvertBitmapSource;
pub use crate::windowscodecs::tgaformat::WICDecodeMetadataCacheOnDemand;
pub use crate::windowscodecs::info::WICDecoder;
pub use crate::windowscodecs::libtiff::WICPersistOptionBigEndian;
pub use crate::windowscodecs::metadatahandler::WICPersistOptionDefault;
pub use crate::windowscodecs::imgfactory::__WINE_DBCL_TRACE;
pub use crate::windowscodecs::wincodecs_common::configure_write_source;
pub use crate::windowscodecs::info::get_decoder_info;
pub use crate::windowscodecs::main::get_pixelformat_bpp;
pub use crate::windowscodecs::wincodecs_common::stream_getsize;
pub use crate::windowscodecs::stream::stream_initialize_from_filehandle;
pub use crate::windowscodecs::wincodecs_common::stream_read;
pub use crate::windowscodecs::wincodecs_common::stream_seek;
pub use crate::windowscodecs::wincodecs_common::stream_write;
pub use crate::windowscodecs::wincodecs_common::write_source;
// ==== end cross-TU definitions ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, RtlUnicodeStringPrintf, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbLengthW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfExW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};
pub use conutils_h::{AnsiText, Binary, CON_STREAM, CON_STREAM_MODE, CON_WRITE_FUNC, ConInitStdStreams, ConInitStdStreamsAndMode, ConMsgPrintf, ConMsgPuts, ConPrintf, ConPrintfV, ConPuts, ConResMsgPrintf, ConResMsgPrintfEx, ConResPrintf, ConResPrintfEx, ConResPrintfV, ConResPuts, ConResPutsEx, ConSetThreadUILanguage, ConStdStreamsSetCacheCodePage, ConStreamGetOSHandle, ConStreamInit, ConStreamInitEx, ConStreamSetCacheCodePage, ConStreamSetMode, ConStreamSetOSHandle, ConStreamWrite, ConWrite, INVALID_CP, K32LoadStringW, PCON_STREAM, StdErr, StdIn, StdOut, UTF16Text, UTF8Text, WideText, csStdErr, csStdIn, csStdOut};
pub use winelist_rust::{list_add_after, list_add_before, list_add_head, list_add_tail, list_count, list_empty, list_head, list_init, list_move_head, list_move_tail, list_next, list_prev, list_remove, list_tail};

// ==== port facts: constants evaluated by clang from the C headers (generated -- `rustconv port resolve`) ====
pub const GIF_STAMP_LEN: u32 = 6; // clang, ungif.c
pub const TIFFTAG_BITSPERSAMPLE: i32 = 0x102; // clang, libtiff.c
pub const TIFFTAG_COLORMAP: i32 = 0x140; // clang, libtiff.c
pub const TIFFTAG_EXTRASAMPLES: i32 = 0x152; // clang, libtiff.c
pub const TIFFTAG_ICCPROFILE: i32 = 0x8773; // clang, libtiff.c
pub const TIFFTAG_IMAGELENGTH: i32 = 0x101; // clang, libtiff.c
pub const TIFFTAG_IMAGEWIDTH: i32 = 0x100; // clang, libtiff.c
pub const TIFFTAG_PHOTOMETRIC: i32 = 0x106; // clang, libtiff.c
pub const TIFFTAG_PLANARCONFIG: i32 = 0x11C; // clang, libtiff.c
pub const TIFFTAG_RESOLUTIONUNIT: i32 = 0x128; // clang, libtiff.c
pub const TIFFTAG_ROWSPERSTRIP: i32 = 0x116; // clang, libtiff.c
pub const TIFFTAG_SAMPLESPERPIXEL: i32 = 0x115; // clang, libtiff.c
pub const TIFFTAG_TILELENGTH: i32 = 0x143; // clang, libtiff.c
pub const TIFFTAG_TILEWIDTH: i32 = 0x142; // clang, libtiff.c
pub const TIFFTAG_XRESOLUTION: i32 = 0x11A; // clang, libtiff.c
pub const TIFFTAG_YRESOLUTION: i32 = 0x11B; // clang, libtiff.c
pub const VT_ILLEGAL: i32 = 0xFFFF; // clang, metadataquery.c
// ==== end port facts ====

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// BmpDecoder: c2rust, bmpdecode.c
#[derive(Copy, Clone)]
#[repr(C)]
pub struct BmpDecoder {
    pub IWICBitmapDecoder_iface: IWICBitmapDecoder,
    pub IWICBitmapFrameDecode_iface: IWICBitmapFrameDecode,
    pub ref_: LONG,
    pub initialized: BOOL,
    pub stream: *mut IStream,
    pub palette_offset: ULONG,
    pub image_offset: ULONG,
    pub bih: BITMAPV5HEADER,
    pub pixelformat: *const WICPixelFormatGUID,
    pub bitsperpixel: ::core::ffi::c_int,
    pub read_data_func: ReadDataFunc,
    pub stride: INT,
    pub imagedata: *mut BYTE,
    pub imagedatastart: *mut BYTE,
    pub lock: CRITICAL_SECTION,
    pub packed: ::core::ffi::c_int,
    pub icoframe: ::core::ffi::c_int,
}
// ComponentInfo: c2rust, info.c
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ComponentInfo {
    pub IWICComponentInfo_iface: IWICComponentInfo,
    pub ref_: LONG,
    pub clsid: CLSID,
    pub entry: rb_entry,
}
// application_extension: c2rust, gifformat.c
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct application_extension {
    pub extension_introducer: BYTE,
    pub extension_label: BYTE,
    pub block_size: BYTE,
    pub application: [BYTE; 11],
}
// png_size_t: c2rust, libpng.c
pub type png_size_t = size_t;
// ==== end port local types ====

// ==== port externs: C functions declared outside the island -- c2rust signature, clang calling convention (generated -- `rustconv port resolve`) ====
extern "C" {
    pub fn TIFFClientOpen(
        _: *const ::core::ffi::c_char,
        _: *const ::core::ffi::c_char,
        _: thandle_t,
        _: TIFFReadWriteProc,
        _: TIFFReadWriteProc,
        _: TIFFSeekProc,
        _: TIFFCloseProc,
        _: TIFFSizeProc,
        _: TIFFMapFileProc,
        _: TIFFUnmapFileProc,
    ) -> *mut TIFF; // libtiff.c
    pub fn TIFFClose(tif: *mut TIFF); // libtiff.c
    pub fn TIFFCurrentDirOffset(_: *mut TIFF) -> uint64_t; // libtiff.c
    pub fn TIFFGetField(tif: *mut TIFF, tag: uint32_t, ...) -> ::core::ffi::c_int; // libtiff.c
    pub fn TIFFIsByteSwapped(_: *mut TIFF) -> ::core::ffi::c_int; // libtiff.c
    pub fn TIFFNumberOfDirectories(_: *mut TIFF) -> tdir_t; // libtiff.c
    pub fn TIFFReadEncodedStrip(
        tif: *mut TIFF,
        strip: uint32_t,
        buf: *mut ::core::ffi::c_void,
        size: tmsize_t,
    ) -> tmsize_t; // libtiff.c
    pub fn TIFFReadEncodedTile(
        tif: *mut TIFF,
        tile: uint32_t,
        buf: *mut ::core::ffi::c_void,
        size: tmsize_t,
    ) -> tmsize_t; // libtiff.c
    pub fn TIFFSetDirectory(_: *mut TIFF, _: tdir_t) -> ::core::ffi::c_int; // libtiff.c
    pub fn TIFFSetErrorHandler(_: TIFFErrorHandler) -> TIFFErrorHandler; // libtiff.c
    pub fn TIFFSetField(_: *mut TIFF, _: uint32_t, ...) -> ::core::ffi::c_int; // libtiff.c
    pub fn TIFFSetWarningHandler(_: TIFFErrorHandler) -> TIFFErrorHandler; // libtiff.c
    pub fn TIFFWriteDirectory(_: *mut TIFF) -> ::core::ffi::c_int; // libtiff.c
    pub fn TIFFWriteScanline(
        tif: *mut TIFF,
        buf: *mut ::core::ffi::c_void,
        row: uint32_t,
        sample: uint16_t,
    ) -> ::core::ffi::c_int; // libtiff.c
    pub fn __wine_dbg_get_channel_flags(channel: *mut __wine_debug_channel) -> ::core::ffi::c_uchar; // imgfactory.c
    pub fn copy_pixels(
        bpp: UINT,
        srcbuffer: *const BYTE,
        srcwidth: UINT,
        srcheight: UINT,
        srcstride: INT,
        rc: *const WICRect,
        dststride: UINT,
        dstbuffersize: UINT,
        dstbuffer: *mut BYTE,
    ) -> HRESULT; // bmpdecode.c
    pub fn decoder_copy_pixels(
        This: *mut decoder,
        frame: UINT,
        prc: *const WICRect,
        stride: UINT,
        buffersize: UINT,
        buffer: *mut BYTE,
    ) -> HRESULT; // decoder.c
    pub fn decoder_destroy(This: *mut decoder); // decoder.c
    pub fn decoder_get_color_context(
        This: *mut decoder,
        frame: UINT,
        num: UINT,
        data: *mut *mut BYTE,
        datasize: *mut DWORD,
    ) -> HRESULT; // decoder.c
    pub fn decoder_get_frame_info(This: *mut decoder, frame: UINT, info: *mut decoder_frame)
        -> HRESULT; // decoder.c
    pub fn decoder_get_metadata_blocks(
        This: *mut decoder,
        frame: UINT,
        count: *mut UINT,
        blocks: *mut *mut decoder_block,
    ) -> HRESULT; // decoder.c
    pub fn decoder_initialize(
        This: *mut decoder,
        stream: *mut IStream,
        st: *mut decoder_stat,
    ) -> HRESULT; // decoder.c
    pub fn encoder_commit_file(This: *mut encoder) -> HRESULT; // encoder.c
    pub fn encoder_commit_frame(This: *mut encoder) -> HRESULT; // encoder.c
    pub fn encoder_create_frame(This: *mut encoder, frame: *const encoder_frame) -> HRESULT; // encoder.c
    pub fn encoder_destroy(This: *mut encoder); // encoder.c
    pub fn encoder_get_supported_format(
        This: *mut encoder,
        pixel_format: *mut GUID,
        bpp: *mut DWORD,
        indexed: *mut BOOL,
    ) -> HRESULT; // encoder.c
    pub fn encoder_initialize(This: *mut encoder, stream: *mut IStream) -> HRESULT; // encoder.c
    pub fn encoder_write_lines(
        This: *mut encoder,
        data: *mut BYTE,
        line_count: DWORD,
        stride: DWORD,
    ) -> HRESULT; // encoder.c
    pub fn jpeg_CreateCompress(cinfo: j_compress_ptr, version: ::core::ffi::c_int, structsize: size_t); // libjpeg.c
    pub fn jpeg_CreateDecompress(
        cinfo: j_decompress_ptr,
        version: ::core::ffi::c_int,
        structsize: size_t,
    ); // libjpeg.c
    pub fn jpeg_destroy_compress(cinfo: j_compress_ptr); // libjpeg.c
    pub fn jpeg_destroy_decompress(cinfo: j_decompress_ptr); // libjpeg.c
    pub fn jpeg_finish_compress(cinfo: j_compress_ptr); // libjpeg.c
    pub fn jpeg_read_header(cinfo: j_decompress_ptr, require_image: boolean) -> ::core::ffi::c_int; // libjpeg.c
    pub fn jpeg_read_scanlines(
        cinfo: j_decompress_ptr,
        scanlines: JSAMPARRAY,
        max_lines: JDIMENSION,
    ) -> JDIMENSION; // libjpeg.c
    pub fn jpeg_resync_to_restart(cinfo: j_decompress_ptr, desired: ::core::ffi::c_int) -> boolean; // libjpeg.c
    pub fn jpeg_set_defaults(cinfo: j_compress_ptr); // libjpeg.c
    pub fn jpeg_start_compress(cinfo: j_compress_ptr, write_all_tables: boolean); // libjpeg.c
    pub fn jpeg_start_decompress(cinfo: j_decompress_ptr) -> boolean; // libjpeg.c
    pub fn jpeg_std_error(err: *mut jpeg_error_mgr) -> *mut jpeg_error_mgr; // libjpeg.c
    pub fn jpeg_write_scanlines(
        cinfo: j_compress_ptr,
        scanlines: JSAMPARRAY,
        num_lines: JDIMENSION,
    ) -> JDIMENSION; // libjpeg.c
    pub fn png_create_write_struct(
        user_png_ver: png_const_charp,
        error_ptr: png_voidp,
        error_fn: png_error_ptr,
        warn_fn: png_error_ptr,
    ) -> png_structp; // libpng.c
    pub fn png_destroy_write_struct(png_ptr_ptr: png_structpp, info_ptr_ptr: png_infopp); // libpng.c
    pub fn png_get_PLTE(
        png_ptr: png_const_structrp,
        info_ptr: png_inforp,
        palette: *mut png_colorp,
        num_palette: *mut ::core::ffi::c_int,
    ) -> png_uint_32; // libpng.c
    pub fn png_get_bit_depth(png_ptr: png_const_structrp, info_ptr: png_const_inforp) -> png_byte; // libpng.c
    pub fn png_get_iCCP(
        png_ptr: png_const_structrp,
        info_ptr: png_inforp,
        name: png_charpp,
        compression_type: *mut ::core::ffi::c_int,
        profile: png_bytepp,
        proflen: *mut png_uint_32,
    ) -> png_uint_32; // libpng.c
    pub fn png_get_image_height(png_ptr: png_const_structrp, info_ptr: png_const_inforp)
        -> png_uint_32; // libpng.c
    pub fn png_get_image_width(png_ptr: png_const_structrp, info_ptr: png_const_inforp) -> png_uint_32; // libpng.c
    pub fn png_get_pHYs(
        png_ptr: png_const_structrp,
        info_ptr: png_const_inforp,
        res_x: *mut png_uint_32,
        res_y: *mut png_uint_32,
        unit_type: *mut ::core::ffi::c_int,
    ) -> png_uint_32; // libpng.c
    pub fn png_get_tRNS(
        png_ptr: png_const_structrp,
        info_ptr: png_inforp,
        trans_alpha: *mut png_bytep,
        num_trans: *mut ::core::ffi::c_int,
        trans_color: *mut png_color_16p,
    ) -> png_uint_32; // libpng.c
    pub fn png_set_IHDR(
        png_ptr: png_const_structrp,
        info_ptr: png_inforp,
        width: png_uint_32,
        height: png_uint_32,
        bit_depth: ::core::ffi::c_int,
        color_type: ::core::ffi::c_int,
        interlace_method: ::core::ffi::c_int,
        compression_method: ::core::ffi::c_int,
        filter_method: ::core::ffi::c_int,
    ); // libpng.c
    pub fn png_set_PLTE(
        png_ptr: png_structrp,
        info_ptr: png_inforp,
        palette: png_const_colorp,
        num_palette: ::core::ffi::c_int,
    ); // libpng.c
    pub fn png_set_bgr(png_ptr: png_structrp); // libpng.c
    pub fn png_set_chunk_malloc_max(png_ptr: png_structrp, user_chunk_cache_max: png_alloc_size_t); // libpng.c
    pub fn png_set_crc_action(
        png_ptr: png_structrp,
        crit_action: ::core::ffi::c_int,
        ancil_action: ::core::ffi::c_int,
    ); // libpng.c
    pub fn png_set_filler(png_ptr: png_structrp, filler: png_uint_32, flags: ::core::ffi::c_int); // libpng.c
    pub fn png_set_filter(
        png_ptr: png_structrp,
        method: ::core::ffi::c_int,
        filters: ::core::ffi::c_int,
    ); // libpng.c
    pub fn png_set_interlace_handling(png_ptr: png_structrp) -> ::core::ffi::c_int; // libpng.c
    pub fn png_set_longjmp_fn(
        png_ptr: png_structrp,
        longjmp_fn: png_longjmp_ptr,
        jmp_buf_size: size_t,
    ) -> *mut jmp_buf; // libpng.c
    pub fn png_set_pHYs(
        png_ptr: png_const_structrp,
        info_ptr: png_inforp,
        res_x: png_uint_32,
        res_y: png_uint_32,
        unit_type: ::core::ffi::c_int,
    ); // libpng.c
    pub fn png_set_swap(png_ptr: png_structrp); // libpng.c
    pub fn png_set_tRNS(
        png_ptr: png_structrp,
        info_ptr: png_inforp,
        trans_alpha: png_const_bytep,
        num_trans: ::core::ffi::c_int,
        trans_color: png_const_color_16p,
    ); // libpng.c
    pub fn png_set_tRNS_to_alpha(png_ptr: png_structrp); // libpng.c
    pub fn png_set_write_fn(
        png_ptr: png_structrp,
        io_ptr: png_voidp,
        write_data_fn: png_rw_ptr,
        output_flush_fn: png_flush_ptr,
    ); // libpng.c
    pub fn png_write_end(png_ptr: png_structrp, info_ptr: png_inforp); // libpng.c
    pub fn png_write_info(png_ptr: png_structrp, info_ptr: png_const_inforp); // libpng.c
    pub fn png_write_rows(png_ptr: png_structrp, row: png_bytepp, num_rows: png_uint_32); // libpng.c
    pub fn read_png_chunk(
        stream: *mut IStream,
        type_0: *mut BYTE,
        data: *mut *mut BYTE,
        data_size: *mut ULONG,
    ) -> HRESULT; // libpng.c
    pub fn reverse_bgr8(bytesperpixel: UINT, bits: LPBYTE, width: UINT, height: UINT, stride: INT); // bmpdecode.c
    pub fn ros_dbg_log(
        cls: __wine_debug_class,
        ch: *mut __wine_debug_channel,
        file: *const ::core::ffi::c_char,
        func: *const ::core::ffi::c_char,
        line: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int; // bmpdecode.c
    pub fn strlen(_Str: *const ::core::ffi::c_char) -> size_t; // regsvr.c
}
extern "system" {
    pub fn PropVariantChangeType(
        ppropvarDest: *mut PROPVARIANT,
        propvarSrc: *const PROPVARIANT,
        flags: PROPVAR_CHANGE_FLAGS,
        vt: VARTYPE,
    ) -> HRESULT; // metadataquery.c
    pub fn UuidFromStringW(StringUuid: RPC_WSTR, Uuid: *mut UUID) -> RPC_STATUS; // metadataquery.c
    pub fn WIC_DllGetClassObject(_: *const CLSID, _: *const IID, _: *mut LPVOID) -> HRESULT; // clsfactory.c
    pub fn WIC_DllMain(_: HINSTANCE, _: DWORD, _: LPVOID) -> BOOL; // main.c
    pub fn WIC_DllRegisterServer() -> HRESULT; // regsvr.c
    pub fn WIC_DllUnregisterServer() -> HRESULT; // regsvr.c
}
pub use crate::types::GUID_WICPixelFormatDontCare as GUID_WICPixelFormatUndefined; // sdk alias
// ==== end port externs ====

// ==== port resolve: wine debug channels (generated) ====
pub type __wine_debug_class = ::core::ffi::c_int; // enum, wine/debug.h
#[repr(C)]
pub struct __wine_debug_channel { // wine/debug.h
    pub flags: ::core::ffi::c_uchar,
    pub name: [::core::ffi::c_char; 15],
}
pub static mut __wine_dbch_wincodecs: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x77\x69\x6e\x63\x6f\x64\x65\x63\x73\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch_jpeg: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x6a\x70\x65\x67\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch___default: *mut __wine_debug_channel =
    unsafe { &raw mut __wine_dbch_wincodecs };
// ==== end wine debug channels ====

// ==== port resolve: INITGUID storage (generated) ====
#[no_mangle]
pub static CATID_WICBitmapDecoders: GUID = GUID { Data1: 0x7ed96837, Data2: 0x96f0, Data3: 0x4812, Data4: [0xb2, 0x11, 0xf1, 0x3c, 0x24, 0x11, 0x7e, 0xd3] };
#[no_mangle]
pub static CATID_WICBitmapEncoders: GUID = GUID { Data1: 0xac757296, Data2: 0x3522, Data3: 0x4e11, Data4: [0x98, 0x62, 0xc1, 0x7b, 0xe5, 0xa1, 0x76, 0x7e] };
#[no_mangle]
pub static CATID_WICFormatConverters: GUID = GUID { Data1: 0x7835eae8, Data2: 0xbf14, Data3: 0x49d1, Data4: [0x93, 0xce, 0x53, 0x3a, 0x40, 0x7b, 0x22, 0x48] };
#[no_mangle]
pub static CATID_WICMetadataReader: GUID = GUID { Data1: 0x05af94d8, Data2: 0x7174, Data3: 0x4cd2, Data4: [0xbe, 0x4a, 0x41, 0x24, 0xb8, 0x0e, 0xe4, 0xb8] };
#[no_mangle]
pub static CATID_WICPixelFormats: GUID = GUID { Data1: 0x2b46e70f, Data2: 0xcda7, Data3: 0x473e, Data4: [0x89, 0xf6, 0xdc, 0x96, 0x30, 0xa2, 0x39, 0x0b] };
#[no_mangle]
pub static CLSID_WICAPEMetadataReader: GUID = GUID { Data1: 0x1767b93a, Data2: 0xb021, Data3: 0x44ea, Data4: [0x92, 0x0f, 0x86, 0x3c, 0x11, 0xf4, 0xf7, 0x68] };
#[no_mangle]
pub static CLSID_WICBmpDecoder: GUID = GUID { Data1: 0x6b462062, Data2: 0x7cbf, Data3: 0x400d, Data4: [0x9f, 0xdb, 0x81, 0x3d, 0xd1, 0x0f, 0x27, 0x78] };
#[no_mangle]
pub static CLSID_WICBmpEncoder: GUID = GUID { Data1: 0x69be8bb4, Data2: 0xd66d, Data3: 0x47c8, Data4: [0x86, 0x5a, 0xed, 0x15, 0x89, 0x43, 0x37, 0x82] };
#[no_mangle]
pub static CLSID_WICDdsDecoder: GUID = GUID { Data1: 0x9053699f, Data2: 0xa341, Data3: 0x429d, Data4: [0x9e, 0x90, 0xee, 0x43, 0x7c, 0xf8, 0x0c, 0x73] };
#[no_mangle]
pub static CLSID_WICDdsEncoder: GUID = GUID { Data1: 0xa61dde94, Data2: 0x66ce, Data3: 0x4ac1, Data4: [0x88, 0x1b, 0x71, 0x68, 0x05, 0x88, 0x89, 0x5e] };
#[no_mangle]
pub static CLSID_WICDefaultFormatConverter: GUID = GUID { Data1: 0x1a3f11dc, Data2: 0xb514, Data3: 0x4b17, Data4: [0x8c, 0x5f, 0x21, 0x54, 0x51, 0x38, 0x52, 0xf1] };
#[no_mangle]
pub static CLSID_WICGCEMetadataReader: GUID = GUID { Data1: 0xb92e345d, Data2: 0xf52d, Data3: 0x41f3, Data4: [0xb5, 0x62, 0x08, 0x1b, 0xc7, 0x72, 0xe3, 0xb9] };
#[no_mangle]
pub static CLSID_WICGifCommentMetadataReader: GUID = GUID { Data1: 0x32557d3b, Data2: 0x69dc, Data3: 0x4f95, Data4: [0x83, 0x6e, 0xf5, 0x97, 0x2b, 0x2f, 0x61, 0x59] };
#[no_mangle]
pub static CLSID_WICGifDecoder: GUID = GUID { Data1: 0x381dda3c, Data2: 0x9ce9, Data3: 0x4834, Data4: [0xa2, 0x3e, 0x1f, 0x98, 0xf8, 0xfc, 0x52, 0xbe] };
#[no_mangle]
pub static CLSID_WICGifEncoder: GUID = GUID { Data1: 0x114f5598, Data2: 0x0b22, Data3: 0x40a0, Data4: [0x86, 0xa1, 0xc8, 0x3e, 0xa4, 0x95, 0xad, 0xbd] };
#[no_mangle]
pub static CLSID_WICIMDMetadataReader: GUID = GUID { Data1: 0x7447a267, Data2: 0x0015, Data3: 0x42c8, Data4: [0xa8, 0xf1, 0xfb, 0x3b, 0x94, 0xc6, 0x83, 0x61] };
#[no_mangle]
pub static CLSID_WICIcoDecoder: GUID = GUID { Data1: 0xc61bfcdf, Data2: 0x2e0f, Data3: 0x4aad, Data4: [0xa8, 0xd7, 0xe0, 0x6b, 0xaf, 0xeb, 0xcd, 0xfe] };
#[no_mangle]
pub static CLSID_WICIfdMetadataReader: GUID = GUID { Data1: 0x8f914656, Data2: 0x9d0a, Data3: 0x4eb2, Data4: [0x90, 0x19, 0x0b, 0xf9, 0x6d, 0x8a, 0x9e, 0xe6] };
#[no_mangle]
pub static CLSID_WICImagingCategories: GUID = GUID { Data1: 0xfae3d380, Data2: 0xfea4, Data3: 0x4623, Data4: [0x8c, 0x75, 0xc6, 0xb6, 0x11, 0x10, 0xb6, 0x81] };
#[no_mangle]
pub static CLSID_WICImagingFactory: GUID = GUID { Data1: 0xcacaf262, Data2: 0x9370, Data3: 0x4615, Data4: [0xa1, 0x3b, 0x9f, 0x55, 0x39, 0xda, 0x4c, 0x0a] };
#[no_mangle]
pub static CLSID_WICImagingFactory2: GUID = GUID { Data1: 0x317d06e8, Data2: 0x5f24, Data3: 0x433d, Data4: [0xbd, 0xf7, 0x79, 0xce, 0x68, 0xd8, 0xab, 0xc2] };
#[no_mangle]
pub static CLSID_WICJpegDecoder: GUID = GUID { Data1: 0x9456a480, Data2: 0xe88b, Data3: 0x43ea, Data4: [0x9e, 0x73, 0x0b, 0x2d, 0x9b, 0x71, 0xb1, 0xca] };
#[no_mangle]
pub static CLSID_WICJpegEncoder: GUID = GUID { Data1: 0x1a34f5c1, Data2: 0x4a5a, Data3: 0x46dc, Data4: [0xb6, 0x44, 0x1f, 0x45, 0x67, 0xe7, 0xa6, 0x76] };
#[no_mangle]
pub static CLSID_WICLSDMetadataReader: GUID = GUID { Data1: 0x41070793, Data2: 0x59e4, Data3: 0x479a, Data4: [0xa1, 0xf7, 0x95, 0x4a, 0xdc, 0x2e, 0xf5, 0xfc] };
#[no_mangle]
pub static CLSID_WICPngChrmMetadataReader: GUID = GUID { Data1: 0xf90b5f36, Data2: 0x367b, Data3: 0x402a, Data4: [0x9d, 0xd1, 0xbc, 0x0f, 0xd5, 0x9d, 0x8f, 0x62] };
#[no_mangle]
pub static CLSID_WICPngDecoder: GUID = GUID { Data1: 0x389ea17b, Data2: 0x5078, Data3: 0x4cde, Data4: [0xb6, 0xef, 0x25, 0xc1, 0x51, 0x75, 0xc7, 0x51] };
#[no_mangle]
pub static CLSID_WICPngDecoder2: GUID = GUID { Data1: 0xe018945b, Data2: 0xaa86, Data3: 0x4008, Data4: [0x9b, 0xd4, 0x67, 0x77, 0xa1, 0xe4, 0x0c, 0x11] };
#[no_mangle]
pub static CLSID_WICPngEncoder: GUID = GUID { Data1: 0x27949969, Data2: 0x876a, Data3: 0x41d7, Data4: [0x94, 0x47, 0x56, 0x8f, 0x6a, 0x35, 0xa4, 0xdc] };
#[no_mangle]
pub static CLSID_WICPngGamaMetadataReader: GUID = GUID { Data1: 0x3692ca39, Data2: 0xe082, Data3: 0x4350, Data4: [0x9e, 0x1f, 0x37, 0x04, 0xcb, 0x08, 0x3c, 0xd5] };
#[no_mangle]
pub static CLSID_WICPngHistMetadataReader: GUID = GUID { Data1: 0x877a0bb7, Data2: 0xa313, Data3: 0x4491, Data4: [0x87, 0xb5, 0x2e, 0x6d, 0x05, 0x94, 0xf5, 0x20] };
#[no_mangle]
pub static CLSID_WICPngTextMetadataReader: GUID = GUID { Data1: 0x4b59afcc, Data2: 0xb8c3, Data3: 0x408a, Data4: [0xb6, 0x70, 0x89, 0xe5, 0xfa, 0xb6, 0xfd, 0xa7] };
#[no_mangle]
pub static CLSID_WICPngTimeMetadataReader: GUID = GUID { Data1: 0xd94edf02, Data2: 0xefe5, Data3: 0x4f0d, Data4: [0x85, 0xc8, 0xf5, 0xa6, 0x8b, 0x30, 0x00, 0xb1] };
#[no_mangle]
pub static CLSID_WICTiffDecoder: GUID = GUID { Data1: 0xb54e85d9, Data2: 0xfe23, Data3: 0x499f, Data4: [0x8b, 0x88, 0x6a, 0xce, 0xa7, 0x13, 0x75, 0x2b] };
#[no_mangle]
pub static CLSID_WICTiffEncoder: GUID = GUID { Data1: 0x0131be10, Data2: 0x2001, Data3: 0x4c5f, Data4: [0xa9, 0xb0, 0xcc, 0x88, 0xfa, 0xb6, 0x4c, 0xe8] };
#[no_mangle]
pub static CLSID_WICUnknownMetadataReader: GUID = GUID { Data1: 0x699745c2, Data2: 0x5066, Data3: 0x4b82, Data4: [0xa8, 0xe3, 0xd4, 0x04, 0x78, 0xdb, 0xec, 0x8c] };
#[no_mangle]
pub static CLSID_WICWmpDecoder: GUID = GUID { Data1: 0xa26cec36, Data2: 0x234c, Data3: 0x4950, Data4: [0xae, 0x16, 0xe3, 0x4a, 0xac, 0xe7, 0x1d, 0x0d] };
#[no_mangle]
pub static GUID_ContainerFormatBmp: GUID = GUID { Data1: 0x0af1d87e, Data2: 0xfcfe, Data3: 0x4188, Data4: [0xbd, 0xeb, 0xa7, 0x90, 0x64, 0x71, 0xcb, 0xe3] };
#[no_mangle]
pub static GUID_ContainerFormatDds: GUID = GUID { Data1: 0x9967cb95, Data2: 0x2e85, Data3: 0x4ac8, Data4: [0x8c, 0xa2, 0x83, 0xd7, 0xcc, 0xd4, 0x25, 0xc9] };
#[no_mangle]
pub static GUID_ContainerFormatGif: GUID = GUID { Data1: 0x1f8a5601, Data2: 0x7d4d, Data3: 0x4cbd, Data4: [0x9c, 0x82, 0x1b, 0xc8, 0xd4, 0xee, 0xb9, 0xa5] };
#[no_mangle]
pub static GUID_ContainerFormatIco: GUID = GUID { Data1: 0xa3a860c4, Data2: 0x338f, Data3: 0x4c17, Data4: [0x91, 0x9a, 0xfb, 0xa4, 0xb5, 0x62, 0x8f, 0x21] };
#[no_mangle]
pub static GUID_ContainerFormatJpeg: GUID = GUID { Data1: 0x19e4a5aa, Data2: 0x5662, Data3: 0x4fc5, Data4: [0xa0, 0xc0, 0x17, 0x58, 0x02, 0x8e, 0x10, 0x57] };
#[no_mangle]
pub static GUID_ContainerFormatPng: GUID = GUID { Data1: 0x1b7cfaf4, Data2: 0x713f, Data3: 0x473c, Data4: [0xbb, 0xcd, 0x61, 0x37, 0x42, 0x5f, 0xae, 0xaf] };
#[no_mangle]
pub static GUID_ContainerFormatTiff: GUID = GUID { Data1: 0x163bcc30, Data2: 0xe2e9, Data3: 0x4f0b, Data4: [0x96, 0x1d, 0xa3, 0xe9, 0xfd, 0xb7, 0x88, 0xa3] };
#[no_mangle]
pub static GUID_ContainerFormatWmp: GUID = GUID { Data1: 0x57a37caa, Data2: 0x367a, Data3: 0x4540, Data4: [0x91, 0x6b, 0xf1, 0x83, 0xc5, 0x09, 0x3a, 0x4b] };
#[no_mangle]
pub static GUID_MetadataFormat8BIMIPTC: GUID = GUID { Data1: 0x0010568c, Data2: 0x0852, Data3: 0x4e6a, Data4: [0xb1, 0x91, 0x5c, 0x33, 0xac, 0x5b, 0x04, 0x30] };
#[no_mangle]
pub static GUID_MetadataFormat8BIMIPTCDigest: GUID = GUID { Data1: 0x1ca32285, Data2: 0x9ccd, Data3: 0x4786, Data4: [0x8b, 0xd8, 0x79, 0x53, 0x9d, 0xb6, 0xa0, 0x06] };
#[no_mangle]
pub static GUID_MetadataFormat8BIMResolutionInfo: GUID = GUID { Data1: 0x739f305d, Data2: 0x81db, Data3: 0x43cb, Data4: [0xac, 0x5e, 0x55, 0x01, 0x3e, 0xf9, 0xf0, 0x03] };
#[no_mangle]
pub static GUID_MetadataFormatAPE: GUID = GUID { Data1: 0x2e043dc2, Data2: 0xc967, Data3: 0x4e05, Data4: [0x87, 0x5e, 0x61, 0x8b, 0xf6, 0x7e, 0x85, 0xc3] };
#[no_mangle]
pub static GUID_MetadataFormatApp0: GUID = GUID { Data1: 0x79007028, Data2: 0x268d, Data3: 0x45d6, Data4: [0xa3, 0xc2, 0x35, 0x4e, 0x6a, 0x50, 0x4b, 0xc9] };
#[no_mangle]
pub static GUID_MetadataFormatApp1: GUID = GUID { Data1: 0x8fd3dfc3, Data2: 0xf951, Data3: 0x492b, Data4: [0x81, 0x7f, 0x69, 0xc2, 0xe6, 0xd9, 0xa5, 0xb0] };
#[no_mangle]
pub static GUID_MetadataFormatApp13: GUID = GUID { Data1: 0x326556a2, Data2: 0xf502, Data3: 0x4354, Data4: [0x9c, 0xc0, 0x8e, 0x3f, 0x48, 0xea, 0xf6, 0xb5] };
#[no_mangle]
pub static GUID_MetadataFormatChunkbKGD: GUID = GUID { Data1: 0xe14d3571, Data2: 0x6b47, Data3: 0x4dea, Data4: [0xb6, 0xa, 0x87, 0xce, 0xa, 0x78, 0xdf, 0xb7] };
#[no_mangle]
pub static GUID_MetadataFormatChunkcHRM: GUID = GUID { Data1: 0x9db3655b, Data2: 0x2842, Data3: 0x44b3, Data4: [0x80, 0x67, 0x12, 0xe9, 0xb3, 0x75, 0x55, 0x6a] };
#[no_mangle]
pub static GUID_MetadataFormatChunkgAMA: GUID = GUID { Data1: 0xf00935a5, Data2: 0x1d5d, Data3: 0x4cd1, Data4: [0x81, 0xb2, 0x93, 0x24, 0xd7, 0xec, 0xa7, 0x81] };
#[no_mangle]
pub static GUID_MetadataFormatChunkhIST: GUID = GUID { Data1: 0xc59a82da, Data2: 0xdb74, Data3: 0x48a4, Data4: [0xbd, 0x6a, 0xb6, 0x9c, 0x49, 0x31, 0xef, 0x95] };
#[no_mangle]
pub static GUID_MetadataFormatChunkiCCP: GUID = GUID { Data1: 0xeb4349ab, Data2: 0xb685, Data3: 0x450f, Data4: [0x91, 0xb5, 0xe8, 0x2, 0xe8, 0x92, 0x53, 0x6c] };
#[no_mangle]
pub static GUID_MetadataFormatChunkiTXt: GUID = GUID { Data1: 0xc2bec729, Data2: 0xb68, Data3: 0x4b77, Data4: [0xaa, 0xe, 0x62, 0x95, 0xa6, 0xac, 0x18, 0x14] };
#[no_mangle]
pub static GUID_MetadataFormatChunksRGB: GUID = GUID { Data1: 0xc115fd36, Data2: 0xcc6f, Data3: 0x4e3f, Data4: [0x83, 0x63, 0x52, 0x4b, 0x87, 0xc6, 0xb0, 0xd9] };
#[no_mangle]
pub static GUID_MetadataFormatChunktEXt: GUID = GUID { Data1: 0x568d8936, Data2: 0xc0a9, Data3: 0x4923, Data4: [0x90, 0x5d, 0xdf, 0x2b, 0x38, 0x23, 0x8f, 0xbc] };
#[no_mangle]
pub static GUID_MetadataFormatChunktIME: GUID = GUID { Data1: 0x6b00ae2d, Data2: 0xe24b, Data3: 0x460a, Data4: [0x98, 0xb6, 0x87, 0x8b, 0xd0, 0x30, 0x72, 0xfd] };
#[no_mangle]
pub static GUID_MetadataFormatExif: GUID = GUID { Data1: 0x1c3c4f9d, Data2: 0xb84a, Data3: 0x467d, Data4: [0x94, 0x93, 0x36, 0xcf, 0xbd, 0x59, 0xea, 0x57] };
#[no_mangle]
pub static GUID_MetadataFormatGCE: GUID = GUID { Data1: 0x2a25cad8, Data2: 0xdeeb, Data3: 0x4c69, Data4: [0xa7, 0x88, 0x0e, 0xc2, 0x26, 0x6d, 0xca, 0xfd] };
#[no_mangle]
pub static GUID_MetadataFormatGifComment: GUID = GUID { Data1: 0xc4b6e0e0, Data2: 0xcfb4, Data3: 0x4ad3, Data4: [0xab, 0x33, 0x9a, 0xad, 0x23, 0x55, 0xa3, 0x4a] };
#[no_mangle]
pub static GUID_MetadataFormatGps: GUID = GUID { Data1: 0x7134ab8a, Data2: 0x9351, Data3: 0x44ad, Data4: [0xaf, 0x62, 0x44, 0x8d, 0xb6, 0xb5, 0x02, 0xec] };
#[no_mangle]
pub static GUID_MetadataFormatIMD: GUID = GUID { Data1: 0xbd2bb086, Data2: 0x4d52, Data3: 0x48dd, Data4: [0x96, 0x77, 0xdb, 0x48, 0x3e, 0x85, 0xae, 0x8f] };
#[no_mangle]
pub static GUID_MetadataFormatIPTC: GUID = GUID { Data1: 0x4fab0914, Data2: 0xe129, Data3: 0x4087, Data4: [0xa1, 0xd1, 0xbc, 0x81, 0x2d, 0x45, 0xa7, 0xb5] };
#[no_mangle]
pub static GUID_MetadataFormatIRB: GUID = GUID { Data1: 0x16100d66, Data2: 0x8570, Data3: 0x4bb9, Data4: [0xb9, 0x2d, 0xfd, 0xa4, 0xb2, 0x3e, 0xce, 0x67] };
#[no_mangle]
pub static GUID_MetadataFormatIfd: GUID = GUID { Data1: 0x537396c6, Data2: 0x2d8a, Data3: 0x4bb6, Data4: [0x9b, 0xf8, 0x2f, 0x0a, 0x8e, 0x2a, 0x3a, 0xdf] };
#[no_mangle]
pub static GUID_MetadataFormatInterop: GUID = GUID { Data1: 0xed686f8e, Data2: 0x681f, Data3: 0x4c8b, Data4: [0xbd, 0x41, 0xa8, 0xad, 0xdb, 0xf6, 0xb3, 0xfc] };
#[no_mangle]
pub static GUID_MetadataFormatJpegChrominance: GUID = GUID { Data1: 0xf73d0dcf, Data2: 0xcec6, Data3: 0x4f85, Data4: [0x9b, 0x0e, 0x1c, 0x39, 0x56, 0xb1, 0xbe, 0xf7] };
#[no_mangle]
pub static GUID_MetadataFormatJpegComment: GUID = GUID { Data1: 0x220e5f33, Data2: 0xafd3, Data3: 0x474e, Data4: [0x9d, 0x31, 0x7d, 0x4f, 0xe7, 0x30, 0xf5, 0x57] };
#[no_mangle]
pub static GUID_MetadataFormatJpegLuminance: GUID = GUID { Data1: 0x86908007, Data2: 0xedfc, Data3: 0x4860, Data4: [0x8d, 0x4b, 0x4e, 0xe6, 0xe8, 0x3e, 0x60, 0x58] };
#[no_mangle]
pub static GUID_MetadataFormatLSD: GUID = GUID { Data1: 0xe256031e, Data2: 0x6299, Data3: 0x4929, Data4: [0xb9, 0x8d, 0x5a, 0xc8, 0x84, 0xaf, 0xba, 0x92] };
#[no_mangle]
pub static GUID_MetadataFormatSubIfd: GUID = GUID { Data1: 0x58a2e128, Data2: 0x2db9, Data3: 0x4e57, Data4: [0xbb, 0x14, 0x51, 0x77, 0x89, 0x1e, 0xd3, 0x31] };
#[no_mangle]
pub static GUID_MetadataFormatThumbnail: GUID = GUID { Data1: 0x243dcee9, Data2: 0x8703, Data3: 0x40ee, Data4: [0x8e, 0xf0, 0x22, 0xa6, 0x0, 0xb8, 0x5, 0x8c] };
#[no_mangle]
pub static GUID_MetadataFormatUnknown: GUID = GUID { Data1: 0xa45e592f, Data2: 0x9078, Data3: 0x4a7c, Data4: [0xad, 0xb5, 0x4e, 0xdc, 0x4f, 0xd6, 0x1b, 0x1f] };
#[no_mangle]
pub static GUID_MetadataFormatXMP: GUID = GUID { Data1: 0xbb5acc38, Data2: 0xf216, Data3: 0x4cec, Data4: [0xa6, 0xc5, 0x5f, 0x6e, 0x73, 0x97, 0x63, 0xa9] };
#[no_mangle]
pub static GUID_MetadataFormatXMPAlt: GUID = GUID { Data1: 0x7b08a675, Data2: 0x91aa, Data3: 0x481b, Data4: [0xa7, 0x98, 0x4d, 0xa9, 0x49, 0x08, 0x61, 0x3b] };
#[no_mangle]
pub static GUID_MetadataFormatXMPBag: GUID = GUID { Data1: 0x833cca5f, Data2: 0xdcb7, Data3: 0x4516, Data4: [0x80, 0x6f, 0x65, 0x96, 0xab, 0x26, 0xdc, 0xe4] };
#[no_mangle]
pub static GUID_MetadataFormatXMPSeq: GUID = GUID { Data1: 0x63e8df02, Data2: 0xeb6c, Data3: 0x456c, Data4: [0xa2, 0x24, 0xb2, 0x5e, 0x79, 0x4f, 0xd6, 0x48] };
#[no_mangle]
pub static GUID_MetadataFormatXMPStruct: GUID = GUID { Data1: 0x22383cf1, Data2: 0xed17, Data3: 0x4e2e, Data4: [0xaf, 0x17, 0xd8, 0x5b, 0x8f, 0x6b, 0x30, 0xd0] };
#[no_mangle]
pub static GUID_VendorMicrosoft: GUID = GUID { Data1: 0xf0e749ca, Data2: 0xedef, Data3: 0x4589, Data4: [0xa7, 0x3a, 0xee, 0x0e, 0x62, 0x6a, 0x2a, 0x2b] };
#[no_mangle]
pub static GUID_WICPixelFormat128bppPRGBAFloat: GUID = GUID { Data1: 0x6fddc324, Data2: 0x4e03, Data3: 0x4bfe, Data4: [0xb1, 0x85, 0x3d, 0x77, 0x76, 0x8d, 0xc9, 0x1a] };
#[no_mangle]
pub static GUID_WICPixelFormat128bppRGBAFixedPoint: GUID = GUID { Data1: 0x6fddc324, Data2: 0x4e03, Data3: 0x4bfe, Data4: [0xb1, 0x85, 0x3d, 0x77, 0x76, 0x8d, 0xc9, 0x1e] };
#[no_mangle]
pub static GUID_WICPixelFormat128bppRGBAFloat: GUID = GUID { Data1: 0x6fddc324, Data2: 0x4e03, Data3: 0x4bfe, Data4: [0xb1, 0x85, 0x3d, 0x77, 0x76, 0x8d, 0xc9, 0x19] };
#[no_mangle]
pub static GUID_WICPixelFormat128bppRGBFloat: GUID = GUID { Data1: 0x6fddc324, Data2: 0x4e03, Data3: 0x4bfe, Data4: [0xb1, 0x85, 0x3d, 0x77, 0x76, 0x8d, 0xc9, 0x1b] };
#[no_mangle]
pub static GUID_WICPixelFormat16bppBGR555: GUID = GUID { Data1: 0x6fddc324, Data2: 0x4e03, Data3: 0x4bfe, Data4: [0xb1, 0x85, 0x3d, 0x77, 0x76, 0x8d, 0xc9, 0x09] };
#[no_mangle]
pub static GUID_WICPixelFormat16bppBGR565: GUID = GUID { Data1: 0x6fddc324, Data2: 0x4e03, Data3: 0x4bfe, Data4: [0xb1, 0x85, 0x3d, 0x77, 0x76, 0x8d, 0xc9, 0x0a] };
#[no_mangle]
pub static GUID_WICPixelFormat16bppBGRA5551: GUID = GUID { Data1: 0x05ec7c2b, Data2: 0xf1e6, Data3: 0x4961, Data4: [0xad, 0x46, 0xe1, 0xcc, 0x81, 0x0a, 0x87, 0xd2] };
#[no_mangle]
pub static GUID_WICPixelFormat16bppGray: GUID = GUID { Data1: 0x6fddc324, Data2: 0x4e03, Data3: 0x4bfe, Data4: [0xb1, 0x85, 0x3d, 0x77, 0x76, 0x8d, 0xc9, 0x0b] };
#[no_mangle]
pub static GUID_WICPixelFormat16bppGrayFixedPoint: GUID = GUID { Data1: 0x6fddc324, Data2: 0x4e03, Data3: 0x4bfe, Data4: [0xb1, 0x85, 0x3d, 0x77, 0x76, 0x8d, 0xc9, 0x13] };
#[no_mangle]
pub static GUID_WICPixelFormat16bppGrayHalf: GUID = GUID { Data1: 0x6fddc324, Data2: 0x4e03, Data3: 0x4bfe, Data4: [0xb1, 0x85, 0x3d, 0x77, 0x76, 0x8d, 0xc9, 0x3e] };
#[no_mangle]
pub static GUID_WICPixelFormat1bppIndexed: GUID = GUID { Data1: 0x6fddc324, Data2: 0x4e03, Data3: 0x4bfe, Data4: [0xb1, 0x85, 0x3d, 0x77, 0x76, 0x8d, 0xc9, 0x01] };
#[no_mangle]
pub static GUID_WICPixelFormat24bppBGR: GUID = GUID { Data1: 0x6fddc324, Data2: 0x4e03, Data3: 0x4bfe, Data4: [0xb1, 0x85, 0x3d, 0x77, 0x76, 0x8d, 0xc9, 0x0c] };
#[no_mangle]
pub static GUID_WICPixelFormat24bppRGB: GUID = GUID { Data1: 0x6fddc324, Data2: 0x4e03, Data3: 0x4bfe, Data4: [0xb1, 0x85, 0x3d, 0x77, 0x76, 0x8d, 0xc9, 0x0d] };
#[no_mangle]
pub static GUID_WICPixelFormat2bppGray: GUID = GUID { Data1: 0x6fddc324, Data2: 0x4e03, Data3: 0x4bfe, Data4: [0xb1, 0x85, 0x3d, 0x77, 0x76, 0x8d, 0xc9, 0x06] };
#[no_mangle]
pub static GUID_WICPixelFormat2bppIndexed: GUID = GUID { Data1: 0x6fddc324, Data2: 0x4e03, Data3: 0x4bfe, Data4: [0xb1, 0x85, 0x3d, 0x77, 0x76, 0x8d, 0xc9, 0x02] };
#[no_mangle]
pub static GUID_WICPixelFormat32bpp4Channels: GUID = GUID { Data1: 0x6fddc324, Data2: 0x4e03, Data3: 0x4bfe, Data4: [0xb1, 0x85, 0x3d, 0x77, 0x76, 0x8d, 0xc9, 0x21] };
#[no_mangle]
pub static GUID_WICPixelFormat32bppBGR: GUID = GUID { Data1: 0x6fddc324, Data2: 0x4e03, Data3: 0x4bfe, Data4: [0xb1, 0x85, 0x3d, 0x77, 0x76, 0x8d, 0xc9, 0x0e] };
#[no_mangle]
pub static GUID_WICPixelFormat32bppBGR101010: GUID = GUID { Data1: 0x6fddc324, Data2: 0x4e03, Data3: 0x4bfe, Data4: [0xb1, 0x85, 0x3d, 0x77, 0x76, 0x8d, 0xc9, 0x14] };
#[no_mangle]
pub static GUID_WICPixelFormat32bppBGRA: GUID = GUID { Data1: 0x6fddc324, Data2: 0x4e03, Data3: 0x4bfe, Data4: [0xb1, 0x85, 0x3d, 0x77, 0x76, 0x8d, 0xc9, 0x0f] };
#[no_mangle]
pub static GUID_WICPixelFormat32bppCMYK: GUID = GUID { Data1: 0x6fddc324, Data2: 0x4e03, Data3: 0x4bfe, Data4: [0xb1, 0x85, 0x3d, 0x77, 0x76, 0x8d, 0xc9, 0x1c] };
#[no_mangle]
pub static GUID_WICPixelFormat32bppGrayFixedPoint: GUID = GUID { Data1: 0x6fddc324, Data2: 0x4e03, Data3: 0x4bfe, Data4: [0xb1, 0x85, 0x3d, 0x77, 0x76, 0x8d, 0xc9, 0x3f] };
#[no_mangle]
pub static GUID_WICPixelFormat32bppGrayFloat: GUID = GUID { Data1: 0x6fddc324, Data2: 0x4e03, Data3: 0x4bfe, Data4: [0xb1, 0x85, 0x3d, 0x77, 0x76, 0x8d, 0xc9, 0x11] };
#[no_mangle]
pub static GUID_WICPixelFormat32bppPBGRA: GUID = GUID { Data1: 0x6fddc324, Data2: 0x4e03, Data3: 0x4bfe, Data4: [0xb1, 0x85, 0x3d, 0x77, 0x76, 0x8d, 0xc9, 0x10] };
#[no_mangle]
pub static GUID_WICPixelFormat32bppPRGBA: GUID = GUID { Data1: 0x3cc4a650, Data2: 0xa527, Data3: 0x4d37, Data4: [0xa9, 0x16, 0x31, 0x42, 0xc7, 0xeb, 0xed, 0xba] };
#[no_mangle]
pub static GUID_WICPixelFormat32bppR10G10B10A2: GUID = GUID { Data1: 0x604e1bb5, Data2: 0x8a3c, Data3: 0x4b65, Data4: [0xb1, 0x1c, 0xbc, 0x0b, 0x8d, 0xd7, 0x5b, 0x7f] };
#[no_mangle]
pub static GUID_WICPixelFormat32bppRGB: GUID = GUID { Data1: 0xd98c6b95, Data2: 0x3efe, Data3: 0x47d6, Data4: [0xbb, 0x25, 0xeb, 0x17, 0x48, 0xab, 0x0c, 0xf1] };
#[no_mangle]
pub static GUID_WICPixelFormat32bppRGBA: GUID = GUID { Data1: 0xf5c7ad2d, Data2: 0x6a8d, Data3: 0x43dd, Data4: [0xa7, 0xa8, 0xa2, 0x99, 0x35, 0x26, 0x1a, 0xe9] };
#[no_mangle]
pub static GUID_WICPixelFormat32bppRGBA1010102: GUID = GUID { Data1: 0x25238d72, Data2: 0xfcf9, Data3: 0x4522, Data4: [0xb5, 0x14, 0x55, 0x78, 0xe5, 0xad, 0x55, 0xe0] };
#[no_mangle]
pub static GUID_WICPixelFormat32bppRGBA1010102XR: GUID = GUID { Data1: 0x00de6b9a, Data2: 0xc101, Data3: 0x434b, Data4: [0xb5, 0x02, 0xd0, 0x16, 0x5e, 0xe1, 0x12, 0x2c] };
#[no_mangle]
pub static GUID_WICPixelFormat32bppRGBE: GUID = GUID { Data1: 0x6fddc324, Data2: 0x4e03, Data3: 0x4bfe, Data4: [0xb1, 0x85, 0x3d, 0x77, 0x76, 0x8d, 0xc9, 0x3d] };
#[no_mangle]
pub static GUID_WICPixelFormat40bppCMYKAlpha: GUID = GUID { Data1: 0x6fddc324, Data2: 0x4e03, Data3: 0x4bfe, Data4: [0xb1, 0x85, 0x3d, 0x77, 0x76, 0x8d, 0xc9, 0x2c] };
#[no_mangle]
pub static GUID_WICPixelFormat48bppRGB: GUID = GUID { Data1: 0x6fddc324, Data2: 0x4e03, Data3: 0x4bfe, Data4: [0xb1, 0x85, 0x3d, 0x77, 0x76, 0x8d, 0xc9, 0x15] };
#[no_mangle]
pub static GUID_WICPixelFormat48bppRGBFixedPoint: GUID = GUID { Data1: 0x6fddc324, Data2: 0x4e03, Data3: 0x4bfe, Data4: [0xb1, 0x85, 0x3d, 0x77, 0x76, 0x8d, 0xc9, 0x12] };
#[no_mangle]
pub static GUID_WICPixelFormat48bppRGBHalf: GUID = GUID { Data1: 0x6fddc324, Data2: 0x4e03, Data3: 0x4bfe, Data4: [0xb1, 0x85, 0x3d, 0x77, 0x76, 0x8d, 0xc9, 0x3b] };
#[no_mangle]
pub static GUID_WICPixelFormat4bppGray: GUID = GUID { Data1: 0x6fddc324, Data2: 0x4e03, Data3: 0x4bfe, Data4: [0xb1, 0x85, 0x3d, 0x77, 0x76, 0x8d, 0xc9, 0x07] };
#[no_mangle]
pub static GUID_WICPixelFormat4bppIndexed: GUID = GUID { Data1: 0x6fddc324, Data2: 0x4e03, Data3: 0x4bfe, Data4: [0xb1, 0x85, 0x3d, 0x77, 0x76, 0x8d, 0xc9, 0x03] };
#[no_mangle]
pub static GUID_WICPixelFormat64bppCMYK: GUID = GUID { Data1: 0x6fddc324, Data2: 0x4e03, Data3: 0x4bfe, Data4: [0xb1, 0x85, 0x3d, 0x77, 0x76, 0x8d, 0xc9, 0x1f] };
#[no_mangle]
pub static GUID_WICPixelFormat64bppPRGBA: GUID = GUID { Data1: 0x6fddc324, Data2: 0x4e03, Data3: 0x4bfe, Data4: [0xb1, 0x85, 0x3d, 0x77, 0x76, 0x8d, 0xc9, 0x17] };
#[no_mangle]
pub static GUID_WICPixelFormat64bppRGBA: GUID = GUID { Data1: 0x6fddc324, Data2: 0x4e03, Data3: 0x4bfe, Data4: [0xb1, 0x85, 0x3d, 0x77, 0x76, 0x8d, 0xc9, 0x16] };
#[no_mangle]
pub static GUID_WICPixelFormat64bppRGBAFixedPoint: GUID = GUID { Data1: 0x6fddc324, Data2: 0x4e03, Data3: 0x4bfe, Data4: [0xb1, 0x85, 0x3d, 0x77, 0x76, 0x8d, 0xc9, 0x1d] };
#[no_mangle]
pub static GUID_WICPixelFormat64bppRGBAHalf: GUID = GUID { Data1: 0x6fddc324, Data2: 0x4e03, Data3: 0x4bfe, Data4: [0xb1, 0x85, 0x3d, 0x77, 0x76, 0x8d, 0xc9, 0x3a] };
#[no_mangle]
pub static GUID_WICPixelFormat80bppCMYKAlpha: GUID = GUID { Data1: 0x6fddc324, Data2: 0x4e03, Data3: 0x4bfe, Data4: [0xb1, 0x85, 0x3d, 0x77, 0x76, 0x8d, 0xc9, 0x2d] };
#[no_mangle]
pub static GUID_WICPixelFormat8bppAlpha: GUID = GUID { Data1: 0xe6cd0116, Data2: 0xeeba, Data3: 0x4161, Data4: [0xaa, 0x85, 0x27, 0xdd, 0x9f, 0xb3, 0xa8, 0x95] };
#[no_mangle]
pub static GUID_WICPixelFormat8bppGray: GUID = GUID { Data1: 0x6fddc324, Data2: 0x4e03, Data3: 0x4bfe, Data4: [0xb1, 0x85, 0x3d, 0x77, 0x76, 0x8d, 0xc9, 0x08] };
#[no_mangle]
pub static GUID_WICPixelFormat8bppIndexed: GUID = GUID { Data1: 0x6fddc324, Data2: 0x4e03, Data3: 0x4bfe, Data4: [0xb1, 0x85, 0x3d, 0x77, 0x76, 0x8d, 0xc9, 0x04] };
#[no_mangle]
pub static GUID_WICPixelFormat96bppRGBFixedPoint: GUID = GUID { Data1: 0x6fddc324, Data2: 0x4e03, Data3: 0x4bfe, Data4: [0xb1, 0x85, 0x3d, 0x77, 0x76, 0x8d, 0xc9, 0x18] };
#[no_mangle]
pub static GUID_WICPixelFormat96bppRGBFloat: GUID = GUID { Data1: 0xe3fed78f, Data2: 0xe8db, Data3: 0x4acf, Data4: [0x84, 0xc1, 0xe9, 0x7f, 0x61, 0x36, 0xb3, 0x27] };
#[no_mangle]
pub static GUID_WICPixelFormatBlackWhite: GUID = GUID { Data1: 0x6fddc324, Data2: 0x4e03, Data3: 0x4bfe, Data4: [0xb1, 0x85, 0x3d, 0x77, 0x76, 0x8d, 0xc9, 0x05] };
#[no_mangle]
pub static GUID_WICPixelFormatDontCare: GUID = GUID { Data1: 0x6fddc324, Data2: 0x4e03, Data3: 0x4bfe, Data4: [0xb1, 0x85, 0x3d, 0x77, 0x76, 0x8d, 0xc9, 0x00] };
#[no_mangle]
pub static IID_IWICComponentFactory: GUID = GUID { Data1: 0x412d0c3a, Data2: 0x9650, Data3: 0x44fa, Data4: [0xaf, 0x5b, 0xdd, 0x2a, 0x06, 0xc8, 0xe8, 0xfb] };
#[no_mangle]
pub static IID_IWICMetadataBlockReader: GUID = GUID { Data1: 0xfeaa2a8d, Data2: 0xb3f3, Data3: 0x43e4, Data4: [0xb2, 0x5c, 0xd1, 0xde, 0x99, 0x0a, 0x1a, 0xe1] };
#[no_mangle]
pub static IID_IWICMetadataBlockWriter: GUID = GUID { Data1: 0x08fb9676, Data2: 0xb444, Data3: 0x41e8, Data4: [0x8d, 0xbe, 0x6a, 0x53, 0xa5, 0x42, 0xbf, 0xf1] };
#[no_mangle]
pub static IID_IWICMetadataHandlerInfo: GUID = GUID { Data1: 0xaba958bf, Data2: 0xc672, Data3: 0x44d1, Data4: [0x8d, 0x61, 0xce, 0x6d, 0xf2, 0xe6, 0x82, 0xc2] };
#[no_mangle]
pub static IID_IWICMetadataReader: GUID = GUID { Data1: 0x9204fe99, Data2: 0xd8fc, Data3: 0x4fd5, Data4: [0xa0, 0x01, 0x95, 0x36, 0xb0, 0x67, 0xa8, 0x99] };
#[no_mangle]
pub static IID_IWICMetadataReaderInfo: GUID = GUID { Data1: 0xeebf1f5b, Data2: 0x07c1, Data3: 0x4447, Data4: [0xa3, 0xab, 0x22, 0xac, 0xaf, 0x78, 0xa8, 0x04] };
#[no_mangle]
pub static IID_IWICMetadataWriter: GUID = GUID { Data1: 0xf7836e16, Data2: 0x3be0, Data3: 0x470b, Data4: [0x86, 0xbb, 0x16, 0x0d, 0x0a, 0xec, 0xd7, 0xde] };
#[no_mangle]
pub static IID_IWICPersistStream: GUID = GUID { Data1: 0x00675040, Data2: 0x6908, Data3: 0x45f8, Data4: [0x86, 0xa3, 0x49, 0xc7, 0xdf, 0xd6, 0xd9, 0xad] };
#[no_mangle]
pub static IID_IWICStreamProvider: GUID = GUID { Data1: 0x449494bc, Data2: 0xb468, Data3: 0x4927, Data4: [0x96, 0xd7, 0xba, 0x90, 0xd3, 0x1a, 0xb5, 0x05] };
// ==== end INITGUID storage ====

// ==== port macros: SDK header macros, lowered from the preprocessor's own expansion (generated -- re-run `rustconv port macros`) ====
#[macro_export] macro_rules! IsEqualCLSID { ($p0:expr, $p1:expr $(,)?) => { (((memcmp((($p0) as _), (($p1) as _), ((core::mem::size_of::<GUID>()) as _))) as isize == 0) as c_int) }; } // gen:f2d273a54bca
#[macro_export] macro_rules! IsEqualIID { ($p0:expr, $p1:expr $(,)?) => { (((memcmp((($p0) as _), (($p1) as _), ((core::mem::size_of::<GUID>()) as _))) as isize == 0) as c_int) }; } // gen:aa85287a8771
#[macro_export] macro_rules! MAKEFOURCC { ($p0:expr, $p1:expr, $p2:expr, $p3:expr $(,)?) => { ((((((($p0) as BYTE)) as DWORD) | ((((($p1) as BYTE)) as DWORD) << 8)) | ((((($p2) as BYTE)) as DWORD) << 16)) | ((((($p3) as BYTE)) as DWORD) << 24)) }; } // gen:67ca4a0bacc7
#[macro_export] macro_rules! PropVariantInit { ($p0:expr $(,)?) => { memset((($p0) as _), ((0) as _), ((core::mem::size_of::<PROPVARIANT>()) as _)) }; } // gen:f24837ee355e
#[macro_export] macro_rules! THISCALL { ($p0:expr $(,)?) => { $p0 }; } // gen:c8def6698220
#[macro_export] macro_rules! V_VT { ($p0:expr $(,)?) => { (*$p0).n1.n2.vt }; } // gen:bb0eb6ad6416
#[macro_export] macro_rules! isfinite { ($p0:expr $(,)?) => { ((_finite((($p0) as f64)) != 0) as c_int) }; } // gen:ebc1ef2f9a77
#[macro_export] macro_rules! max { ($p0:expr, $p1:expr $(,)?) => { (if ((($p0 > $p1) as c_int)) as isize != 0 { $p0 } else { $p1 }) }; } // gen:29bb71d79dfd
#[macro_export] macro_rules! min { ($p0:expr, $p1:expr $(,)?) => { (if ((($p0 < $p1) as c_int)) as isize != 0 { $p0 } else { $p1 }) }; } // gen:fb1d8a90940a
#[macro_export] macro_rules! png_jmpbuf { ($p0:expr $(,)?) => { (*png_set_longjmp_fn((($p0) as _), longjmp, ((core::mem::size_of::<jmp_buf>()) as _))) }; } // gen:90bec3989c4c
pub const CLASS_E_NOAGGREGATION: HRESULT = ((0x80040110u32) as HRESULT); // gen:01676cfea511
pub const DISP_E_TYPEMISMATCH: HRESULT = ((0x80020005u32) as HRESULT); // gen:beebef7fa6c9
pub const E_FAIL: HRESULT = ((0x80004005u32) as HRESULT); // gen:1275c1cb9e8d
pub const E_INVALIDARG: HRESULT = ((0x80070057u32) as HRESULT); // gen:cd8a52171603
pub const E_NOINTERFACE: HRESULT = ((0x80004002u32) as HRESULT); // gen:80daa5b2ffa6
pub const E_NOTIMPL: HRESULT = ((0x80004001u32) as HRESULT); // gen:cbf314acc21c
pub const E_OUTOFMEMORY: HRESULT = ((0x8007000Eu32) as HRESULT); // gen:98bee37aa995
pub const E_POINTER: HRESULT = ((0x80004003u32) as HRESULT); // gen:f72eeacc5d42
pub const E_UNEXPECTED: HRESULT = ((0x8000FFFFu32) as HRESULT); // gen:c1fe647c5e73
pub const HKEY_CLASSES_ROOT: HKEY = ((((((0x80000000u32) as LONG)) as LONG_PTR)) as HKEY); // gen:76d941b315d7
#[inline] // gen:cadbabb17eeb
pub unsafe fn IClassFactory_QueryInterface(This: *mut IClassFactory, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:766761f8085d
pub unsafe fn IClassFactory_Release(This: *mut IClassFactory) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:fcf65cf49bba
pub unsafe fn IEnumUnknown_Next(This: *mut IEnumUnknown, celt: ULONG, rgelt: *mut *mut IUnknown, pceltFetched: *mut ULONG) -> HRESULT { ((*(*This).lpVtbl).Next.unwrap_unchecked())(This, celt, rgelt, pceltFetched) } // widl C wrapper
#[inline] // gen:552f369885a5
pub unsafe fn IEnumUnknown_Release(This: *mut IEnumUnknown) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:b005b42f8815
pub unsafe fn IEnumUnknown_Reset(This: *mut IEnumUnknown) -> HRESULT { ((*(*This).lpVtbl).Reset.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:63bc861096da
pub unsafe fn IPropertyBag2_Read(This: *mut IPropertyBag2, cProperties: ULONG, pPropBag: *mut PROPBAG2, pErrLog: *mut IErrorLog, pvarValue: *mut VARIANT, phrError: *mut HRESULT) -> HRESULT { ((*(*This).lpVtbl).Read.unwrap_unchecked())(This, cProperties, pPropBag, pErrLog, pvarValue, phrError) } // widl C wrapper
#[inline] // gen:392e7712db29
pub unsafe fn IPropertyBag2_Release(This: *mut IPropertyBag2) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:43829d658c65
pub unsafe fn IPropertyBag2_Write(This: *mut IPropertyBag2, cProperties: ULONG, pPropBag: *mut PROPBAG2, pvarValue: *mut VARIANT) -> HRESULT { ((*(*This).lpVtbl).Write.unwrap_unchecked())(This, cProperties, pPropBag, pvarValue) } // widl C wrapper
#[inline] // gen:0a1347f446dd
pub unsafe fn IStream_AddRef(This: *mut IStream) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:f65aad61261f
pub unsafe fn IStream_Clone(This: *mut IStream, ppstm: *mut *mut IStream) -> HRESULT { ((*(*This).lpVtbl).Clone.unwrap_unchecked())(This, ppstm) } // widl C wrapper
#[inline] // gen:342e5154971c
pub unsafe fn IStream_Commit(This: *mut IStream, grfCommitFlags: DWORD) -> HRESULT { ((*(*This).lpVtbl).Commit.unwrap_unchecked())(This, grfCommitFlags) } // widl C wrapper
#[inline] // gen:fdb0ba981cd0
pub unsafe fn IStream_CopyTo(This: *mut IStream, pstm: *mut IStream, cb: ULARGE_INTEGER, pcbRead: *mut ULARGE_INTEGER, pcbWritten: *mut ULARGE_INTEGER) -> HRESULT { ((*(*This).lpVtbl).CopyTo.unwrap_unchecked())(This, pstm, cb, pcbRead, pcbWritten) } // widl C wrapper
#[inline] // gen:54a6208b7e78
pub unsafe fn IStream_LockRegion(This: *mut IStream, libOffset: ULARGE_INTEGER, cb: ULARGE_INTEGER, dwLockType: DWORD) -> HRESULT { ((*(*This).lpVtbl).LockRegion.unwrap_unchecked())(This, libOffset, cb, dwLockType) } // widl C wrapper
#[inline] // gen:57df1036880d
pub unsafe fn IStream_Read(This: *mut IStream, pv: *mut ::core::ffi::c_void, cb: ULONG, pcbRead: *mut ULONG) -> HRESULT { ((*(*This).lpVtbl).Read.unwrap_unchecked())(This, pv, cb, pcbRead) } // widl C wrapper
#[inline] // gen:41d6f1edc6ec
pub unsafe fn IStream_Release(This: *mut IStream) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:58a35ad4b661
pub unsafe fn IStream_Revert(This: *mut IStream) -> HRESULT { ((*(*This).lpVtbl).Revert.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:74bd0263bdaf
pub unsafe fn IStream_Seek(This: *mut IStream, dlibMove: LARGE_INTEGER, dwOrigin: DWORD, plibNewPosition: *mut ULARGE_INTEGER) -> HRESULT { ((*(*This).lpVtbl).Seek.unwrap_unchecked())(This, dlibMove, dwOrigin, plibNewPosition) } // widl C wrapper
#[inline] // gen:8aca45de820e
pub unsafe fn IStream_SetSize(This: *mut IStream, libNewSize: ULARGE_INTEGER) -> HRESULT { ((*(*This).lpVtbl).SetSize.unwrap_unchecked())(This, libNewSize) } // widl C wrapper
#[inline] // gen:3226c366765c
pub unsafe fn IStream_Stat(This: *mut IStream, pstatstg: *mut STATSTG, grfStatFlag: DWORD) -> HRESULT { ((*(*This).lpVtbl).Stat.unwrap_unchecked())(This, pstatstg, grfStatFlag) } // widl C wrapper
#[inline] // gen:b788ae8b045f
pub unsafe fn IStream_UnlockRegion(This: *mut IStream, libOffset: ULARGE_INTEGER, cb: ULARGE_INTEGER, dwLockType: DWORD) -> HRESULT { ((*(*This).lpVtbl).UnlockRegion.unwrap_unchecked())(This, libOffset, cb, dwLockType) } // widl C wrapper
#[inline] // gen:79f3871c5a05
pub unsafe fn IStream_Write(This: *mut IStream, pv: *const ::core::ffi::c_void, cb: ULONG, pcbWritten: *mut ULONG) -> HRESULT { ((*(*This).lpVtbl).Write.unwrap_unchecked())(This, pv, cb, pcbWritten) } // widl C wrapper
#[inline] // gen:6ad0b58c268c
pub unsafe fn IUnknown_AddRef(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:38acc17a31e7
pub unsafe fn IUnknown_QueryInterface(This: *mut IUnknown, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:aa234a85a98a
pub unsafe fn IUnknown_Release(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:88444901b28e
pub unsafe fn IWICBitmapClipper_Initialize(This: *mut IWICBitmapClipper, pISource: *mut IWICBitmapSource, prc: *const WICRect) -> HRESULT { ((*(*This).lpVtbl).Initialize.unwrap_unchecked())(This, pISource, prc) } // widl C wrapper
#[inline] // gen:db13e7334888
pub unsafe fn IWICBitmapCodecInfo_DoesSupportAnimation(This: *mut IWICBitmapCodecInfo, pfSupportAnimation: *mut BOOL) -> HRESULT { ((*(*This).lpVtbl).DoesSupportAnimation.unwrap_unchecked())(This, pfSupportAnimation) } // widl C wrapper
#[inline] // gen:a636fd5369d6
pub unsafe fn IWICBitmapCodecInfo_DoesSupportLossless(This: *mut IWICBitmapCodecInfo, pfSupportLossless: *mut BOOL) -> HRESULT { ((*(*This).lpVtbl).DoesSupportLossless.unwrap_unchecked())(This, pfSupportLossless) } // widl C wrapper
#[inline] // gen:42c78f3be4f8
pub unsafe fn IWICBitmapCodecInfo_DoesSupportMultiframe(This: *mut IWICBitmapCodecInfo, pfSupportMultiframe: *mut BOOL) -> HRESULT { ((*(*This).lpVtbl).DoesSupportMultiframe.unwrap_unchecked())(This, pfSupportMultiframe) } // widl C wrapper
#[inline] // gen:3f053dec29a8
pub unsafe fn IWICBitmapCodecInfo_GetContainerFormat(This: *mut IWICBitmapCodecInfo, pguidContainerFormat: *mut GUID) -> HRESULT { ((*(*This).lpVtbl).GetContainerFormat.unwrap_unchecked())(This, pguidContainerFormat) } // widl C wrapper
#[inline] // gen:dfe5e0fb0fd7
pub unsafe fn IWICBitmapCodecInfo_GetDeviceManufacturer(This: *mut IWICBitmapCodecInfo, cchDeviceManufacturer: UINT, wzDeviceManufacturer: *mut WCHAR, pcchActual: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).GetDeviceManufacturer.unwrap_unchecked())(This, cchDeviceManufacturer, wzDeviceManufacturer, pcchActual) } // widl C wrapper
#[inline] // gen:c25fc754ac56
pub unsafe fn IWICBitmapCodecInfo_GetDeviceModels(This: *mut IWICBitmapCodecInfo, cchDeviceModels: UINT, wzDeviceModels: *mut WCHAR, pcchActual: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).GetDeviceModels.unwrap_unchecked())(This, cchDeviceModels, wzDeviceModels, pcchActual) } // widl C wrapper
#[inline] // gen:bb2b8afb0f1b
pub unsafe fn IWICBitmapCodecInfo_GetFileExtensions(This: *mut IWICBitmapCodecInfo, cchFileExtensions: UINT, wzFileExtensions: *mut WCHAR, pcchActual: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).GetFileExtensions.unwrap_unchecked())(This, cchFileExtensions, wzFileExtensions, pcchActual) } // widl C wrapper
#[inline] // gen:baa0303d9261
pub unsafe fn IWICBitmapCodecInfo_GetMimeTypes(This: *mut IWICBitmapCodecInfo, cchMimeTypes: UINT, wzMimeTypes: *mut WCHAR, pcchActual: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).GetMimeTypes.unwrap_unchecked())(This, cchMimeTypes, wzMimeTypes, pcchActual) } // widl C wrapper
#[inline] // gen:ad87487ea1db
pub unsafe fn IWICBitmapDecoderInfo_CreateInstance(This: *mut IWICBitmapDecoderInfo, ppIBitmapDecoder: *mut *mut IWICBitmapDecoder) -> HRESULT { ((*(*This).lpVtbl).CreateInstance.unwrap_unchecked())(This, ppIBitmapDecoder) } // widl C wrapper
#[inline] // gen:d636a08f9e3f
pub unsafe fn IWICBitmapDecoderInfo_GetContainerFormat(This: *mut IWICBitmapDecoderInfo, pguidContainerFormat: *mut GUID) -> HRESULT { ((*(*This).lpVtbl).GetContainerFormat.unwrap_unchecked())(This, pguidContainerFormat) } // widl C wrapper
#[inline] // gen:d50ceafe2b9b
pub unsafe fn IWICBitmapDecoderInfo_GetVendorGUID(This: *mut IWICBitmapDecoderInfo, pguidVendor: *mut GUID) -> HRESULT { ((*(*This).lpVtbl).GetVendorGUID.unwrap_unchecked())(This, pguidVendor) } // widl C wrapper
#[inline] // gen:1a8936d7c209
pub unsafe fn IWICBitmapDecoderInfo_MatchesPattern(This: *mut IWICBitmapDecoderInfo, pIStream: *mut IStream, pfMatches: *mut BOOL) -> HRESULT { ((*(*This).lpVtbl).MatchesPattern.unwrap_unchecked())(This, pIStream, pfMatches) } // widl C wrapper
#[inline] // gen:095f2df07c44
pub unsafe fn IWICBitmapDecoderInfo_Release(This: *mut IWICBitmapDecoderInfo) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:0e213c41f253
pub unsafe fn IWICBitmapDecoder_AddRef(This: *mut IWICBitmapDecoder) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:f60e913b0cc0
pub unsafe fn IWICBitmapDecoder_CopyPalette(This: *mut IWICBitmapDecoder, pIPalette: *mut IWICPalette) -> HRESULT { ((*(*This).lpVtbl).CopyPalette.unwrap_unchecked())(This, pIPalette) } // widl C wrapper
#[inline] // gen:6e4985b32410
pub unsafe fn IWICBitmapDecoder_GetColorContexts(This: *mut IWICBitmapDecoder, cCount: UINT, ppIColorContexts: *mut *mut IWICColorContext, pcActualCount: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).GetColorContexts.unwrap_unchecked())(This, cCount, ppIColorContexts, pcActualCount) } // widl C wrapper
#[inline] // gen:384bbdf3ec26
pub unsafe fn IWICBitmapDecoder_GetDecoderInfo(This: *mut IWICBitmapDecoder, ppIDecoderInfo: *mut *mut IWICBitmapDecoderInfo) -> HRESULT { ((*(*This).lpVtbl).GetDecoderInfo.unwrap_unchecked())(This, ppIDecoderInfo) } // widl C wrapper
#[inline] // gen:dd4a74bf8418
pub unsafe fn IWICBitmapDecoder_GetFrame(This: *mut IWICBitmapDecoder, index: UINT, ppIBitmapFrame: *mut *mut IWICBitmapFrameDecode) -> HRESULT { ((*(*This).lpVtbl).GetFrame.unwrap_unchecked())(This, index, ppIBitmapFrame) } // widl C wrapper
#[inline] // gen:9cf2a78ab8de
pub unsafe fn IWICBitmapDecoder_GetFrameCount(This: *mut IWICBitmapDecoder, pCount: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).GetFrameCount.unwrap_unchecked())(This, pCount) } // widl C wrapper
#[inline] // gen:5a6afb8c5b5a
pub unsafe fn IWICBitmapDecoder_GetMetadataQueryReader(This: *mut IWICBitmapDecoder, ppIMetadataQueryReader: *mut *mut IWICMetadataQueryReader) -> HRESULT { ((*(*This).lpVtbl).GetMetadataQueryReader.unwrap_unchecked())(This, ppIMetadataQueryReader) } // widl C wrapper
#[inline] // gen:9db4d3a25fe5
pub unsafe fn IWICBitmapDecoder_GetPreview(This: *mut IWICBitmapDecoder, ppIBitmapSource: *mut *mut IWICBitmapSource) -> HRESULT { ((*(*This).lpVtbl).GetPreview.unwrap_unchecked())(This, ppIBitmapSource) } // widl C wrapper
#[inline] // gen:b4457681373c
pub unsafe fn IWICBitmapDecoder_GetThumbnail(This: *mut IWICBitmapDecoder, ppIThumbnail: *mut *mut IWICBitmapSource) -> HRESULT { ((*(*This).lpVtbl).GetThumbnail.unwrap_unchecked())(This, ppIThumbnail) } // widl C wrapper
#[inline] // gen:d00de298f88d
pub unsafe fn IWICBitmapDecoder_Initialize(This: *mut IWICBitmapDecoder, pIStream: *mut IStream, cacheOptions: WICDecodeOptions) -> HRESULT { ((*(*This).lpVtbl).Initialize.unwrap_unchecked())(This, pIStream, cacheOptions) } // widl C wrapper
#[inline] // gen:f8944cba27e8
pub unsafe fn IWICBitmapDecoder_QueryInterface(This: *mut IWICBitmapDecoder, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:cda13a53e851
pub unsafe fn IWICBitmapDecoder_Release(This: *mut IWICBitmapDecoder) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:e8a9206dbc6d
pub unsafe fn IWICBitmapEncoderInfo_CreateInstance(This: *mut IWICBitmapEncoderInfo, ppIBitmapEncoder: *mut *mut IWICBitmapEncoder) -> HRESULT { ((*(*This).lpVtbl).CreateInstance.unwrap_unchecked())(This, ppIBitmapEncoder) } // widl C wrapper
#[inline] // gen:2a51c2a477b6
pub unsafe fn IWICBitmapEncoderInfo_GetContainerFormat(This: *mut IWICBitmapEncoderInfo, pguidContainerFormat: *mut GUID) -> HRESULT { ((*(*This).lpVtbl).GetContainerFormat.unwrap_unchecked())(This, pguidContainerFormat) } // widl C wrapper
#[inline] // gen:34ec1510fa76
pub unsafe fn IWICBitmapEncoderInfo_Release(This: *mut IWICBitmapEncoderInfo) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:6d7113e448cb
pub unsafe fn IWICBitmapEncoder_AddRef(This: *mut IWICBitmapEncoder) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:d75092889d20
pub unsafe fn IWICBitmapEncoder_Commit(This: *mut IWICBitmapEncoder) -> HRESULT { ((*(*This).lpVtbl).Commit.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:b5802631b8ba
pub unsafe fn IWICBitmapEncoder_CreateNewFrame(This: *mut IWICBitmapEncoder, ppIFrameEncode: *mut *mut IWICBitmapFrameEncode, ppIEncoderOptions: *mut *mut IPropertyBag2) -> HRESULT { ((*(*This).lpVtbl).CreateNewFrame.unwrap_unchecked())(This, ppIFrameEncode, ppIEncoderOptions) } // widl C wrapper
#[inline] // gen:27cbe9254db2
pub unsafe fn IWICBitmapEncoder_GetEncoderInfo(This: *mut IWICBitmapEncoder, ppIEncoderInfo: *mut *mut IWICBitmapEncoderInfo) -> HRESULT { ((*(*This).lpVtbl).GetEncoderInfo.unwrap_unchecked())(This, ppIEncoderInfo) } // widl C wrapper
#[inline] // gen:9fd7f47657d5
pub unsafe fn IWICBitmapEncoder_GetMetadataQueryWriter(This: *mut IWICBitmapEncoder, ppIMetadataQueryWriter: *mut *mut IWICMetadataQueryWriter) -> HRESULT { ((*(*This).lpVtbl).GetMetadataQueryWriter.unwrap_unchecked())(This, ppIMetadataQueryWriter) } // widl C wrapper
#[inline] // gen:83c79e2daadf
pub unsafe fn IWICBitmapEncoder_Initialize(This: *mut IWICBitmapEncoder, pIStream: *mut IStream, cacheOption: WICBitmapEncoderCacheOption) -> HRESULT { ((*(*This).lpVtbl).Initialize.unwrap_unchecked())(This, pIStream, cacheOption) } // widl C wrapper
#[inline] // gen:543ff18ea90c
pub unsafe fn IWICBitmapEncoder_QueryInterface(This: *mut IWICBitmapEncoder, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:bb382b036ab1
pub unsafe fn IWICBitmapEncoder_Release(This: *mut IWICBitmapEncoder) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:bfd4ebf88570
pub unsafe fn IWICBitmapEncoder_SetPalette(This: *mut IWICBitmapEncoder, pIPalette: *mut IWICPalette) -> HRESULT { ((*(*This).lpVtbl).SetPalette.unwrap_unchecked())(This, pIPalette) } // widl C wrapper
#[inline] // gen:8eacf2193ef9
pub unsafe fn IWICBitmapEncoder_SetThumbnail(This: *mut IWICBitmapEncoder, pIThumbnail: *mut IWICBitmapSource) -> HRESULT { ((*(*This).lpVtbl).SetThumbnail.unwrap_unchecked())(This, pIThumbnail) } // widl C wrapper
#[inline] // gen:19c576987c7d
pub unsafe fn IWICBitmapFlipRotator_GetSize(This: *mut IWICBitmapFlipRotator, puiWidth: *mut UINT, puiHeight: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).GetSize.unwrap_unchecked())(This, puiWidth, puiHeight) } // widl C wrapper
#[inline] // gen:d083d42811df
pub unsafe fn IWICBitmapFlipRotator_Initialize(This: *mut IWICBitmapFlipRotator, pISource: *mut IWICBitmapSource, options: WICBitmapTransformOptions) -> HRESULT { ((*(*This).lpVtbl).Initialize.unwrap_unchecked())(This, pISource, options) } // widl C wrapper
#[inline] // gen:e75f9ec23cca
pub unsafe fn IWICBitmapFrameDecode_AddRef(This: *mut IWICBitmapFrameDecode) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:47ab7d49e9d1
pub unsafe fn IWICBitmapFrameDecode_GetColorContexts(This: *mut IWICBitmapFrameDecode, cCount: UINT, ppIColorContexts: *mut *mut IWICColorContext, pcActualCount: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).GetColorContexts.unwrap_unchecked())(This, cCount, ppIColorContexts, pcActualCount) } // widl C wrapper
#[inline] // gen:4d617fd6ddc8
pub unsafe fn IWICBitmapFrameDecode_GetMetadataQueryReader(This: *mut IWICBitmapFrameDecode, ppIMetadataQueryReader: *mut *mut IWICMetadataQueryReader) -> HRESULT { ((*(*This).lpVtbl).GetMetadataQueryReader.unwrap_unchecked())(This, ppIMetadataQueryReader) } // widl C wrapper
#[inline] // gen:1ac135bc99fc
pub unsafe fn IWICBitmapFrameDecode_GetPixelFormat(This: *mut IWICBitmapFrameDecode, pPixelFormat: *mut WICPixelFormatGUID) -> HRESULT { ((*(*This).lpVtbl).GetPixelFormat.unwrap_unchecked())(This, pPixelFormat) } // widl C wrapper
#[inline] // gen:72bb0644ac8e
pub unsafe fn IWICBitmapFrameDecode_GetResolution(This: *mut IWICBitmapFrameDecode, pDpiX: *mut f64, pDpiY: *mut f64) -> HRESULT { ((*(*This).lpVtbl).GetResolution.unwrap_unchecked())(This, pDpiX, pDpiY) } // widl C wrapper
#[inline] // gen:bd6f2d026dc7
pub unsafe fn IWICBitmapFrameDecode_GetSize(This: *mut IWICBitmapFrameDecode, puiWidth: *mut UINT, puiHeight: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).GetSize.unwrap_unchecked())(This, puiWidth, puiHeight) } // widl C wrapper
#[inline] // gen:a6c0e49b0e05
pub unsafe fn IWICBitmapFrameDecode_GetThumbnail(This: *mut IWICBitmapFrameDecode, ppIThumbnail: *mut *mut IWICBitmapSource) -> HRESULT { ((*(*This).lpVtbl).GetThumbnail.unwrap_unchecked())(This, ppIThumbnail) } // widl C wrapper
#[inline] // gen:e774d4885cf7
pub unsafe fn IWICBitmapFrameDecode_QueryInterface(This: *mut IWICBitmapFrameDecode, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:b98e508f5830
pub unsafe fn IWICBitmapFrameDecode_Release(This: *mut IWICBitmapFrameDecode) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:ae08b2332584
pub unsafe fn IWICBitmapFrameEncode_AddRef(This: *mut IWICBitmapFrameEncode) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:9047fc567d99
pub unsafe fn IWICBitmapFrameEncode_Commit(This: *mut IWICBitmapFrameEncode) -> HRESULT { ((*(*This).lpVtbl).Commit.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:4539a02f2545
pub unsafe fn IWICBitmapFrameEncode_GetMetadataQueryWriter(This: *mut IWICBitmapFrameEncode, ppIMetadataQueryWriter: *mut *mut IWICMetadataQueryWriter) -> HRESULT { ((*(*This).lpVtbl).GetMetadataQueryWriter.unwrap_unchecked())(This, ppIMetadataQueryWriter) } // widl C wrapper
#[inline] // gen:3e2a74049197
pub unsafe fn IWICBitmapFrameEncode_Initialize(This: *mut IWICBitmapFrameEncode, pIEncoderOptions: *mut IPropertyBag2) -> HRESULT { ((*(*This).lpVtbl).Initialize.unwrap_unchecked())(This, pIEncoderOptions) } // widl C wrapper
#[inline] // gen:e2ad0dd40857
pub unsafe fn IWICBitmapFrameEncode_QueryInterface(This: *mut IWICBitmapFrameEncode, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:c04f19040a06
pub unsafe fn IWICBitmapFrameEncode_Release(This: *mut IWICBitmapFrameEncode) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:e180e1d486bf
pub unsafe fn IWICBitmapFrameEncode_SetColorContexts(This: *mut IWICBitmapFrameEncode, cCount: UINT, ppIColorContext: *mut *mut IWICColorContext) -> HRESULT { ((*(*This).lpVtbl).SetColorContexts.unwrap_unchecked())(This, cCount, ppIColorContext) } // widl C wrapper
#[inline] // gen:cd18b9883b0b
pub unsafe fn IWICBitmapFrameEncode_SetPalette(This: *mut IWICBitmapFrameEncode, pIPalette: *mut IWICPalette) -> HRESULT { ((*(*This).lpVtbl).SetPalette.unwrap_unchecked())(This, pIPalette) } // widl C wrapper
#[inline] // gen:2201327824a3
pub unsafe fn IWICBitmapFrameEncode_SetPixelFormat(This: *mut IWICBitmapFrameEncode, pPixelFormat: *mut WICPixelFormatGUID) -> HRESULT { ((*(*This).lpVtbl).SetPixelFormat.unwrap_unchecked())(This, pPixelFormat) } // widl C wrapper
#[inline] // gen:7925505f85e0
pub unsafe fn IWICBitmapFrameEncode_SetResolution(This: *mut IWICBitmapFrameEncode, dpiX: f64, dpiY: f64) -> HRESULT { ((*(*This).lpVtbl).SetResolution.unwrap_unchecked())(This, dpiX, dpiY) } // widl C wrapper
#[inline] // gen:bc4c8043877f
pub unsafe fn IWICBitmapFrameEncode_SetSize(This: *mut IWICBitmapFrameEncode, uiWidth: UINT, uiHeight: UINT) -> HRESULT { ((*(*This).lpVtbl).SetSize.unwrap_unchecked())(This, uiWidth, uiHeight) } // widl C wrapper
#[inline] // gen:cf618b9fd8f4
pub unsafe fn IWICBitmapFrameEncode_SetThumbnail(This: *mut IWICBitmapFrameEncode, pIThumbnail: *mut IWICBitmapSource) -> HRESULT { ((*(*This).lpVtbl).SetThumbnail.unwrap_unchecked())(This, pIThumbnail) } // widl C wrapper
#[inline] // gen:f6877d5e7742
pub unsafe fn IWICBitmapFrameEncode_WritePixels(This: *mut IWICBitmapFrameEncode, lineCount: UINT, cbStride: UINT, cbBufferSize: UINT, pbPixels: *mut BYTE) -> HRESULT { ((*(*This).lpVtbl).WritePixels.unwrap_unchecked())(This, lineCount, cbStride, cbBufferSize, pbPixels) } // widl C wrapper
#[inline] // gen:a94f9ce47a7e
pub unsafe fn IWICBitmapFrameEncode_WriteSource(This: *mut IWICBitmapFrameEncode, pIBitmapSource: *mut IWICBitmapSource, prc: *mut WICRect) -> HRESULT { ((*(*This).lpVtbl).WriteSource.unwrap_unchecked())(This, pIBitmapSource, prc) } // widl C wrapper
#[inline] // gen:fa67e6892de8
pub unsafe fn IWICBitmapLock_GetDataPointer(This: *mut IWICBitmapLock, pcbBufferSize: *mut UINT, ppbData: *mut *mut BYTE) -> HRESULT { ((*(*This).lpVtbl).GetDataPointer.unwrap_unchecked())(This, pcbBufferSize, ppbData) } // widl C wrapper
#[inline] // gen:a10d7d2d4ab5
pub unsafe fn IWICBitmapLock_GetSize(This: *mut IWICBitmapLock, pWidth: *mut UINT, pHeight: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).GetSize.unwrap_unchecked())(This, pWidth, pHeight) } // widl C wrapper
#[inline] // gen:20906602c566
pub unsafe fn IWICBitmapLock_GetStride(This: *mut IWICBitmapLock, pcbStride: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).GetStride.unwrap_unchecked())(This, pcbStride) } // widl C wrapper
#[inline] // gen:8450853da5ea
pub unsafe fn IWICBitmapLock_Release(This: *mut IWICBitmapLock) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:e38213930446
pub unsafe fn IWICBitmapScaler_AddRef(This: *mut IWICBitmapScaler) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:75f6a6e5b718
pub unsafe fn IWICBitmapScaler_CopyPalette(This: *mut IWICBitmapScaler, pIPalette: *mut IWICPalette) -> HRESULT { ((*(*This).lpVtbl).CopyPalette.unwrap_unchecked())(This, pIPalette) } // widl C wrapper
#[inline] // gen:6593ab97428e
pub unsafe fn IWICBitmapScaler_CopyPixels(This: *mut IWICBitmapScaler, prc: *const WICRect, cbStride: UINT, cbBufferSize: UINT, pbBuffer: *mut BYTE) -> HRESULT { ((*(*This).lpVtbl).CopyPixels.unwrap_unchecked())(This, prc, cbStride, cbBufferSize, pbBuffer) } // widl C wrapper
#[inline] // gen:32b022c85129
pub unsafe fn IWICBitmapScaler_GetResolution(This: *mut IWICBitmapScaler, pDpiX: *mut f64, pDpiY: *mut f64) -> HRESULT { ((*(*This).lpVtbl).GetResolution.unwrap_unchecked())(This, pDpiX, pDpiY) } // widl C wrapper
#[inline] // gen:850b0cda707e
pub unsafe fn IWICBitmapScaler_GetSize(This: *mut IWICBitmapScaler, puiWidth: *mut UINT, puiHeight: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).GetSize.unwrap_unchecked())(This, puiWidth, puiHeight) } // widl C wrapper
#[inline] // gen:4d991c5df98b
pub unsafe fn IWICBitmapScaler_Initialize(This: *mut IWICBitmapScaler, pISource: *mut IWICBitmapSource, uiWidth: UINT, uiHeight: UINT, mode: WICBitmapInterpolationMode) -> HRESULT { ((*(*This).lpVtbl).Initialize.unwrap_unchecked())(This, pISource, uiWidth, uiHeight, mode) } // widl C wrapper
#[inline] // gen:38ef2b644ae1
pub unsafe fn IWICBitmapScaler_QueryInterface(This: *mut IWICBitmapScaler, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:9eae639990f3
pub unsafe fn IWICBitmapScaler_Release(This: *mut IWICBitmapScaler) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:8bd302e49c50
pub unsafe fn IWICBitmapSource_AddRef(This: *mut IWICBitmapSource) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:4d21e0f46fa2
pub unsafe fn IWICBitmapSource_CopyPalette(This: *mut IWICBitmapSource, pIPalette: *mut IWICPalette) -> HRESULT { ((*(*This).lpVtbl).CopyPalette.unwrap_unchecked())(This, pIPalette) } // widl C wrapper
#[inline] // gen:890a5ee36edd
pub unsafe fn IWICBitmapSource_CopyPixels(This: *mut IWICBitmapSource, prc: *const WICRect, cbStride: UINT, cbBufferSize: UINT, pbBuffer: *mut BYTE) -> HRESULT { ((*(*This).lpVtbl).CopyPixels.unwrap_unchecked())(This, prc, cbStride, cbBufferSize, pbBuffer) } // widl C wrapper
#[inline] // gen:83769c607e09
pub unsafe fn IWICBitmapSource_GetPixelFormat(This: *mut IWICBitmapSource, pPixelFormat: *mut WICPixelFormatGUID) -> HRESULT { ((*(*This).lpVtbl).GetPixelFormat.unwrap_unchecked())(This, pPixelFormat) } // widl C wrapper
#[inline] // gen:59d29b30a60b
pub unsafe fn IWICBitmapSource_GetResolution(This: *mut IWICBitmapSource, pDpiX: *mut f64, pDpiY: *mut f64) -> HRESULT { ((*(*This).lpVtbl).GetResolution.unwrap_unchecked())(This, pDpiX, pDpiY) } // widl C wrapper
#[inline] // gen:6b25df5784c8
pub unsafe fn IWICBitmapSource_GetSize(This: *mut IWICBitmapSource, puiWidth: *mut UINT, puiHeight: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).GetSize.unwrap_unchecked())(This, puiWidth, puiHeight) } // widl C wrapper
#[inline] // gen:668fe1071ded
pub unsafe fn IWICBitmapSource_QueryInterface(This: *mut IWICBitmapSource, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:17d66ea27e3b
pub unsafe fn IWICBitmapSource_Release(This: *mut IWICBitmapSource) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:742631fccdeb
pub unsafe fn IWICBitmap_AddRef(This: *mut IWICBitmap) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:35cad9015a60
pub unsafe fn IWICBitmap_CopyPalette(This: *mut IWICBitmap, pIPalette: *mut IWICPalette) -> HRESULT { ((*(*This).lpVtbl).CopyPalette.unwrap_unchecked())(This, pIPalette) } // widl C wrapper
#[inline] // gen:7df065b6a1d0
pub unsafe fn IWICBitmap_CopyPixels(This: *mut IWICBitmap, prc: *const WICRect, cbStride: UINT, cbBufferSize: UINT, pbBuffer: *mut BYTE) -> HRESULT { ((*(*This).lpVtbl).CopyPixels.unwrap_unchecked())(This, prc, cbStride, cbBufferSize, pbBuffer) } // widl C wrapper
#[inline] // gen:2e555f99a6ef
pub unsafe fn IWICBitmap_GetPixelFormat(This: *mut IWICBitmap, pPixelFormat: *mut WICPixelFormatGUID) -> HRESULT { ((*(*This).lpVtbl).GetPixelFormat.unwrap_unchecked())(This, pPixelFormat) } // widl C wrapper
#[inline] // gen:13ea36b2c5a9
pub unsafe fn IWICBitmap_GetResolution(This: *mut IWICBitmap, pDpiX: *mut f64, pDpiY: *mut f64) -> HRESULT { ((*(*This).lpVtbl).GetResolution.unwrap_unchecked())(This, pDpiX, pDpiY) } // widl C wrapper
#[inline] // gen:68c2bf1c7555
pub unsafe fn IWICBitmap_GetSize(This: *mut IWICBitmap, puiWidth: *mut UINT, puiHeight: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).GetSize.unwrap_unchecked())(This, puiWidth, puiHeight) } // widl C wrapper
#[inline] // gen:2c7cee1951eb
pub unsafe fn IWICBitmap_Lock(This: *mut IWICBitmap, prcLock: *const WICRect, flags: DWORD, ppILock: *mut *mut IWICBitmapLock) -> HRESULT { ((*(*This).lpVtbl).Lock.unwrap_unchecked())(This, prcLock, flags, ppILock) } // widl C wrapper
#[inline] // gen:83b059a8d0c2
pub unsafe fn IWICBitmap_QueryInterface(This: *mut IWICBitmap, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:a217444dca88
pub unsafe fn IWICBitmap_Release(This: *mut IWICBitmap) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:8f62314b1454
pub unsafe fn IWICBitmap_SetPalette(This: *mut IWICBitmap, pIPalette: *mut IWICPalette) -> HRESULT { ((*(*This).lpVtbl).SetPalette.unwrap_unchecked())(This, pIPalette) } // widl C wrapper
#[inline] // gen:9479f7d29be7
pub unsafe fn IWICBitmap_SetResolution(This: *mut IWICBitmap, dpiX: f64, dpiY: f64) -> HRESULT { ((*(*This).lpVtbl).SetResolution.unwrap_unchecked())(This, dpiX, dpiY) } // widl C wrapper
#[inline] // gen:b12b2e3a3fb4
pub unsafe fn IWICColorContext_InitializeFromMemory(This: *mut IWICColorContext, pbBuffer: *const BYTE, cbBufferSize: UINT) -> HRESULT { ((*(*This).lpVtbl).InitializeFromMemory.unwrap_unchecked())(This, pbBuffer, cbBufferSize) } // widl C wrapper
#[inline] // gen:e0eb30c6d7d6
pub unsafe fn IWICComponentFactory_CreateMetadataReaderFromContainer(This: *mut IWICComponentFactory, guidMetadataFormat: *const GUID, pguidVendor: *const GUID, dwOptions: DWORD, pIStream: *mut IStream, ppIReader: *mut *mut IWICMetadataReader) -> HRESULT { ((*(*This).lpVtbl).CreateMetadataReaderFromContainer.unwrap_unchecked())(This, guidMetadataFormat, pguidVendor, dwOptions, pIStream, ppIReader) } // widl C wrapper
#[inline] // gen:4158fa932c00
pub unsafe fn IWICComponentFactory_CreateMetadataWriterFromReader(This: *mut IWICComponentFactory, pIReader: *mut IWICMetadataReader, pguidVendor: *const GUID, ppIWriter: *mut *mut IWICMetadataWriter) -> HRESULT { ((*(*This).lpVtbl).CreateMetadataWriterFromReader.unwrap_unchecked())(This, pIReader, pguidVendor, ppIWriter) } // widl C wrapper
#[inline] // gen:00285990df83
pub unsafe fn IWICComponentFactory_CreateQueryReaderFromBlockReader(This: *mut IWICComponentFactory, pIBlockReader: *mut IWICMetadataBlockReader, ppIQueryReader: *mut *mut IWICMetadataQueryReader) -> HRESULT { ((*(*This).lpVtbl).CreateQueryReaderFromBlockReader.unwrap_unchecked())(This, pIBlockReader, ppIQueryReader) } // widl C wrapper
#[inline] // gen:38fc811cddd0
pub unsafe fn IWICComponentFactory_CreateQueryWriterFromBlockWriter(This: *mut IWICComponentFactory, pIBlockWriter: *mut IWICMetadataBlockWriter, ppIQueryWriter: *mut *mut IWICMetadataQueryWriter) -> HRESULT { ((*(*This).lpVtbl).CreateQueryWriterFromBlockWriter.unwrap_unchecked())(This, pIBlockWriter, ppIQueryWriter) } // widl C wrapper
#[inline] // gen:44e566db1403
pub unsafe fn IWICComponentFactory_CreateStream(This: *mut IWICComponentFactory, ppIWICStream: *mut *mut IWICStream) -> HRESULT { ((*(*This).lpVtbl).CreateStream.unwrap_unchecked())(This, ppIWICStream) } // widl C wrapper
#[inline] // gen:88b42cf6e196
pub unsafe fn IWICComponentFactory_Release(This: *mut IWICComponentFactory) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:94a960b69d19
pub unsafe fn IWICComponentInfo_AddRef(This: *mut IWICComponentInfo) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:59929adbf5bc
pub unsafe fn IWICComponentInfo_GetAuthor(This: *mut IWICComponentInfo, cchAuthor: UINT, wzAuthor: *mut WCHAR, pcchActual: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).GetAuthor.unwrap_unchecked())(This, cchAuthor, wzAuthor, pcchActual) } // widl C wrapper
#[inline] // gen:d286071d06b9
pub unsafe fn IWICComponentInfo_GetCLSID(This: *mut IWICComponentInfo, pclsid: *mut CLSID) -> HRESULT { ((*(*This).lpVtbl).GetCLSID.unwrap_unchecked())(This, pclsid) } // widl C wrapper
#[inline] // gen:c0abbeb4de20
pub unsafe fn IWICComponentInfo_GetFriendlyName(This: *mut IWICComponentInfo, cchFriendlyName: UINT, wzFriendlyName: *mut WCHAR, pcchActual: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).GetFriendlyName.unwrap_unchecked())(This, cchFriendlyName, wzFriendlyName, pcchActual) } // widl C wrapper
#[inline] // gen:9667a1814f87
pub unsafe fn IWICComponentInfo_GetSpecVersion(This: *mut IWICComponentInfo, cchSpecVersion: UINT, wzSpecVersion: *mut WCHAR, pcchActual: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).GetSpecVersion.unwrap_unchecked())(This, cchSpecVersion, wzSpecVersion, pcchActual) } // widl C wrapper
#[inline] // gen:728b0b37369e
pub unsafe fn IWICComponentInfo_GetVersion(This: *mut IWICComponentInfo, cchVersion: UINT, wzVersion: *mut WCHAR, pcchActual: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).GetVersion.unwrap_unchecked())(This, cchVersion, wzVersion, pcchActual) } // widl C wrapper
#[inline] // gen:4112509f65b1
pub unsafe fn IWICComponentInfo_QueryInterface(This: *mut IWICComponentInfo, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:d4225971b16f
pub unsafe fn IWICComponentInfo_Release(This: *mut IWICComponentInfo) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:41641fdf451e
pub unsafe fn IWICDdsEncoder_AddRef(This: *mut IWICDdsEncoder) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:c950b7550e76
pub unsafe fn IWICDdsEncoder_CreateNewFrame(This: *mut IWICDdsEncoder, frameEncode: *mut *mut IWICBitmapFrameEncode, arrayIndex: *mut UINT, mipLevel: *mut UINT, sliceIndex: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).CreateNewFrame.unwrap_unchecked())(This, frameEncode, arrayIndex, mipLevel, sliceIndex) } // widl C wrapper
#[inline] // gen:ba0385c6d73d
pub unsafe fn IWICFastMetadataEncoder_Commit(This: *mut IWICFastMetadataEncoder) -> HRESULT { ((*(*This).lpVtbl).Commit.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:cc0c5c49e54f
pub unsafe fn IWICFastMetadataEncoder_GetMetadataQueryWriter(This: *mut IWICFastMetadataEncoder, ppIMetadataQueryWriter: *mut *mut IWICMetadataQueryWriter) -> HRESULT { ((*(*This).lpVtbl).GetMetadataQueryWriter.unwrap_unchecked())(This, ppIMetadataQueryWriter) } // widl C wrapper
#[inline] // gen:988836a5a16c
pub unsafe fn IWICFormatConverterInfo_CreateInstance(This: *mut IWICFormatConverterInfo, ppIConverter: *mut *mut IWICFormatConverter) -> HRESULT { ((*(*This).lpVtbl).CreateInstance.unwrap_unchecked())(This, ppIConverter) } // widl C wrapper
#[inline] // gen:c3cf25e709ed
pub unsafe fn IWICFormatConverterInfo_Release(This: *mut IWICFormatConverterInfo) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:436895d07ffc
pub unsafe fn IWICFormatConverter_CanConvert(This: *mut IWICFormatConverter, srcPixelFormat: REFWICPixelFormatGUID, dstPixelFormat: REFWICPixelFormatGUID, pfCanConvert: *mut BOOL) -> HRESULT { ((*(*This).lpVtbl).CanConvert.unwrap_unchecked())(This, srcPixelFormat, dstPixelFormat, pfCanConvert) } // widl C wrapper
#[inline] // gen:51577f39626f
pub unsafe fn IWICFormatConverter_Initialize(This: *mut IWICFormatConverter, pISource: *mut IWICBitmapSource, dstFormat: REFWICPixelFormatGUID, dither: WICBitmapDitherType, pIPalette: *mut IWICPalette, alphaThresholdPercent: f64, paletteTranslate: WICBitmapPaletteType) -> HRESULT { ((*(*This).lpVtbl).Initialize.unwrap_unchecked())(This, pISource, dstFormat, dither, pIPalette, alphaThresholdPercent, paletteTranslate) } // widl C wrapper
#[inline] // gen:4ca6912050ca
pub unsafe fn IWICFormatConverter_QueryInterface(This: *mut IWICFormatConverter, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:320b750ad65a
pub unsafe fn IWICFormatConverter_Release(This: *mut IWICFormatConverter) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:26a4b71ab25f
pub unsafe fn IWICImagingFactory2_AddRef(This: *mut IWICImagingFactory2) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:e21bbef494f4
pub unsafe fn IWICImagingFactory2_CreateBitmap(This: *mut IWICImagingFactory2, uiWidth: UINT, uiHeight: UINT, pixelFormat: REFWICPixelFormatGUID, option: WICBitmapCreateCacheOption, ppIBitmap: *mut *mut IWICBitmap) -> HRESULT { ((*(*This).lpVtbl).CreateBitmap.unwrap_unchecked())(This, uiWidth, uiHeight, pixelFormat, option, ppIBitmap) } // widl C wrapper
#[inline] // gen:da10441e12da
pub unsafe fn IWICImagingFactory2_CreateBitmapClipper(This: *mut IWICImagingFactory2, ppIBitmapClipper: *mut *mut IWICBitmapClipper) -> HRESULT { ((*(*This).lpVtbl).CreateBitmapClipper.unwrap_unchecked())(This, ppIBitmapClipper) } // widl C wrapper
#[inline] // gen:ea60de6eb2c6
pub unsafe fn IWICImagingFactory2_CreateBitmapFlipRotator(This: *mut IWICImagingFactory2, ppIBitmapFlipRotator: *mut *mut IWICBitmapFlipRotator) -> HRESULT { ((*(*This).lpVtbl).CreateBitmapFlipRotator.unwrap_unchecked())(This, ppIBitmapFlipRotator) } // widl C wrapper
#[inline] // gen:a19ec1615e97
pub unsafe fn IWICImagingFactory2_CreateBitmapFromHBITMAP(This: *mut IWICImagingFactory2, hBitmap: HBITMAP, hPalette: HPALETTE, options: WICBitmapAlphaChannelOption, ppIBitmap: *mut *mut IWICBitmap) -> HRESULT { ((*(*This).lpVtbl).CreateBitmapFromHBITMAP.unwrap_unchecked())(This, hBitmap, hPalette, options, ppIBitmap) } // widl C wrapper
#[inline] // gen:2ba7d757dcc3
pub unsafe fn IWICImagingFactory2_CreateBitmapFromHICON(This: *mut IWICImagingFactory2, hIcon: HICON, ppIBitmap: *mut *mut IWICBitmap) -> HRESULT { ((*(*This).lpVtbl).CreateBitmapFromHICON.unwrap_unchecked())(This, hIcon, ppIBitmap) } // widl C wrapper
#[inline] // gen:7a88020f6605
pub unsafe fn IWICImagingFactory2_CreateBitmapFromMemory(This: *mut IWICImagingFactory2, uiWidth: UINT, uiHeight: UINT, pixelFormat: REFWICPixelFormatGUID, cbStride: UINT, cbBufferSize: UINT, pbBuffer: *mut BYTE, ppIBitmap: *mut *mut IWICBitmap) -> HRESULT { ((*(*This).lpVtbl).CreateBitmapFromMemory.unwrap_unchecked())(This, uiWidth, uiHeight, pixelFormat, cbStride, cbBufferSize, pbBuffer, ppIBitmap) } // widl C wrapper
#[inline] // gen:c9dec262e213
pub unsafe fn IWICImagingFactory2_CreateBitmapFromSource(This: *mut IWICImagingFactory2, piBitmapSource: *mut IWICBitmapSource, option: WICBitmapCreateCacheOption, ppIBitmap: *mut *mut IWICBitmap) -> HRESULT { ((*(*This).lpVtbl).CreateBitmapFromSource.unwrap_unchecked())(This, piBitmapSource, option, ppIBitmap) } // widl C wrapper
#[inline] // gen:914c41f7ff5a
pub unsafe fn IWICImagingFactory2_CreateBitmapFromSourceRect(This: *mut IWICImagingFactory2, piBitmapSource: *mut IWICBitmapSource, x: UINT, y: UINT, width: UINT, height: UINT, ppIBitmap: *mut *mut IWICBitmap) -> HRESULT { ((*(*This).lpVtbl).CreateBitmapFromSourceRect.unwrap_unchecked())(This, piBitmapSource, x, y, width, height, ppIBitmap) } // widl C wrapper
#[inline] // gen:e69d4b847e1a
pub unsafe fn IWICImagingFactory2_CreateBitmapScaler(This: *mut IWICImagingFactory2, ppIBitmapScaler: *mut *mut IWICBitmapScaler) -> HRESULT { ((*(*This).lpVtbl).CreateBitmapScaler.unwrap_unchecked())(This, ppIBitmapScaler) } // widl C wrapper
#[inline] // gen:556b75b2579f
pub unsafe fn IWICImagingFactory2_CreateColorContext(This: *mut IWICImagingFactory2, ppIWICColorContext: *mut *mut IWICColorContext) -> HRESULT { ((*(*This).lpVtbl).CreateColorContext.unwrap_unchecked())(This, ppIWICColorContext) } // widl C wrapper
#[inline] // gen:defdcca0a86c
pub unsafe fn IWICImagingFactory2_CreateColorTransformer(This: *mut IWICImagingFactory2, ppIWICColorTransform: *mut *mut IWICColorTransform) -> HRESULT { ((*(*This).lpVtbl).CreateColorTransformer.unwrap_unchecked())(This, ppIWICColorTransform) } // widl C wrapper
#[inline] // gen:f10314c6e456
pub unsafe fn IWICImagingFactory2_CreateComponentEnumerator(This: *mut IWICImagingFactory2, componentTypes: DWORD, options: DWORD, ppIEnumUnknown: *mut *mut IEnumUnknown) -> HRESULT { ((*(*This).lpVtbl).CreateComponentEnumerator.unwrap_unchecked())(This, componentTypes, options, ppIEnumUnknown) } // widl C wrapper
#[inline] // gen:855e0cedda8c
pub unsafe fn IWICImagingFactory2_CreateComponentInfo(This: *mut IWICImagingFactory2, clsidComponent: *const CLSID, ppIInfo: *mut *mut IWICComponentInfo) -> HRESULT { ((*(*This).lpVtbl).CreateComponentInfo.unwrap_unchecked())(This, clsidComponent, ppIInfo) } // widl C wrapper
#[inline] // gen:411f363c95a2
pub unsafe fn IWICImagingFactory2_CreateDecoder(This: *mut IWICImagingFactory2, guidContainerFormat: *const GUID, pguidVendor: *const GUID, ppIDecoder: *mut *mut IWICBitmapDecoder) -> HRESULT { ((*(*This).lpVtbl).CreateDecoder.unwrap_unchecked())(This, guidContainerFormat, pguidVendor, ppIDecoder) } // widl C wrapper
#[inline] // gen:7f7d89f4ca87
pub unsafe fn IWICImagingFactory2_CreateDecoderFromFileHandle(This: *mut IWICImagingFactory2, hFile: ULONG_PTR, pguidVendor: *const GUID, metadataOptions: WICDecodeOptions, ppIDecoder: *mut *mut IWICBitmapDecoder) -> HRESULT { ((*(*This).lpVtbl).CreateDecoderFromFileHandle.unwrap_unchecked())(This, hFile, pguidVendor, metadataOptions, ppIDecoder) } // widl C wrapper
#[inline] // gen:fa5b173647da
pub unsafe fn IWICImagingFactory2_CreateDecoderFromFilename(This: *mut IWICImagingFactory2, wzFilename: LPCWSTR, pguidVendor: *const GUID, dwDesiredAccess: DWORD, metadataOptions: WICDecodeOptions, ppIDecoder: *mut *mut IWICBitmapDecoder) -> HRESULT { ((*(*This).lpVtbl).CreateDecoderFromFilename.unwrap_unchecked())(This, wzFilename, pguidVendor, dwDesiredAccess, metadataOptions, ppIDecoder) } // widl C wrapper
#[inline] // gen:7d62f65efff5
pub unsafe fn IWICImagingFactory2_CreateDecoderFromStream(This: *mut IWICImagingFactory2, pIStream: *mut IStream, pguidVendor: *const GUID, metadataOptions: WICDecodeOptions, ppIDecoder: *mut *mut IWICBitmapDecoder) -> HRESULT { ((*(*This).lpVtbl).CreateDecoderFromStream.unwrap_unchecked())(This, pIStream, pguidVendor, metadataOptions, ppIDecoder) } // widl C wrapper
#[inline] // gen:ab476b183ce3
pub unsafe fn IWICImagingFactory2_CreateEncoder(This: *mut IWICImagingFactory2, guidContainerFormat: *const GUID, pguidVendor: *const GUID, ppIEncoder: *mut *mut IWICBitmapEncoder) -> HRESULT { ((*(*This).lpVtbl).CreateEncoder.unwrap_unchecked())(This, guidContainerFormat, pguidVendor, ppIEncoder) } // widl C wrapper
#[inline] // gen:069b47d18dce
pub unsafe fn IWICImagingFactory2_CreateFastMetadataEncoderFromDecoder(This: *mut IWICImagingFactory2, pIDecoder: *mut IWICBitmapDecoder, ppIFastEncoder: *mut *mut IWICFastMetadataEncoder) -> HRESULT { ((*(*This).lpVtbl).CreateFastMetadataEncoderFromDecoder.unwrap_unchecked())(This, pIDecoder, ppIFastEncoder) } // widl C wrapper
#[inline] // gen:c9e6e7720467
pub unsafe fn IWICImagingFactory2_CreateFastMetadataEncoderFromFrameDecode(This: *mut IWICImagingFactory2, pIFrameDecoder: *mut IWICBitmapFrameDecode, ppIFastEncoder: *mut *mut IWICFastMetadataEncoder) -> HRESULT { ((*(*This).lpVtbl).CreateFastMetadataEncoderFromFrameDecode.unwrap_unchecked())(This, pIFrameDecoder, ppIFastEncoder) } // widl C wrapper
#[inline] // gen:0caae94656cd
pub unsafe fn IWICImagingFactory2_CreateFormatConverter(This: *mut IWICImagingFactory2, ppIFormatConverter: *mut *mut IWICFormatConverter) -> HRESULT { ((*(*This).lpVtbl).CreateFormatConverter.unwrap_unchecked())(This, ppIFormatConverter) } // widl C wrapper
#[inline] // gen:05f5c6fa0c70
pub unsafe fn IWICImagingFactory2_CreatePalette(This: *mut IWICImagingFactory2, ppIPalette: *mut *mut IWICPalette) -> HRESULT { ((*(*This).lpVtbl).CreatePalette.unwrap_unchecked())(This, ppIPalette) } // widl C wrapper
#[inline] // gen:ed2fb21a0057
pub unsafe fn IWICImagingFactory2_CreateQueryWriter(This: *mut IWICImagingFactory2, guidMetadataFormat: *const GUID, pguidVendor: *const GUID, ppIQueryWriter: *mut *mut IWICMetadataQueryWriter) -> HRESULT { ((*(*This).lpVtbl).CreateQueryWriter.unwrap_unchecked())(This, guidMetadataFormat, pguidVendor, ppIQueryWriter) } // widl C wrapper
#[inline] // gen:ca02844d93f4
pub unsafe fn IWICImagingFactory2_CreateQueryWriterFromReader(This: *mut IWICImagingFactory2, pIQueryReader: *mut IWICMetadataQueryReader, pguidVendor: *const GUID, ppIQueryWriter: *mut *mut IWICMetadataQueryWriter) -> HRESULT { ((*(*This).lpVtbl).CreateQueryWriterFromReader.unwrap_unchecked())(This, pIQueryReader, pguidVendor, ppIQueryWriter) } // widl C wrapper
#[inline] // gen:3c555aff0f5f
pub unsafe fn IWICImagingFactory2_CreateStream(This: *mut IWICImagingFactory2, ppIWICStream: *mut *mut IWICStream) -> HRESULT { ((*(*This).lpVtbl).CreateStream.unwrap_unchecked())(This, ppIWICStream) } // widl C wrapper
#[inline] // gen:3be0c236cd01
pub unsafe fn IWICImagingFactory2_QueryInterface(This: *mut IWICImagingFactory2, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:9a7490940525
pub unsafe fn IWICImagingFactory2_Release(This: *mut IWICImagingFactory2) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:83aba8cab5cd
pub unsafe fn IWICImagingFactory_CreateBitmap(This: *mut IWICImagingFactory, uiWidth: UINT, uiHeight: UINT, pixelFormat: REFWICPixelFormatGUID, option: WICBitmapCreateCacheOption, ppIBitmap: *mut *mut IWICBitmap) -> HRESULT { ((*(*This).lpVtbl).CreateBitmap.unwrap_unchecked())(This, uiWidth, uiHeight, pixelFormat, option, ppIBitmap) } // widl C wrapper
#[inline] // gen:25ba1b2090fe
pub unsafe fn IWICImagingFactory_CreateBitmapClipper(This: *mut IWICImagingFactory, ppIBitmapClipper: *mut *mut IWICBitmapClipper) -> HRESULT { ((*(*This).lpVtbl).CreateBitmapClipper.unwrap_unchecked())(This, ppIBitmapClipper) } // widl C wrapper
#[inline] // gen:fd4d40ae540b
pub unsafe fn IWICImagingFactory_CreateBitmapFlipRotator(This: *mut IWICImagingFactory, ppIBitmapFlipRotator: *mut *mut IWICBitmapFlipRotator) -> HRESULT { ((*(*This).lpVtbl).CreateBitmapFlipRotator.unwrap_unchecked())(This, ppIBitmapFlipRotator) } // widl C wrapper
#[inline] // gen:af612b36dcfd
pub unsafe fn IWICImagingFactory_CreateBitmapFromHBITMAP(This: *mut IWICImagingFactory, hBitmap: HBITMAP, hPalette: HPALETTE, options: WICBitmapAlphaChannelOption, ppIBitmap: *mut *mut IWICBitmap) -> HRESULT { ((*(*This).lpVtbl).CreateBitmapFromHBITMAP.unwrap_unchecked())(This, hBitmap, hPalette, options, ppIBitmap) } // widl C wrapper
#[inline] // gen:6fb3077c0bf7
pub unsafe fn IWICImagingFactory_CreateBitmapFromHICON(This: *mut IWICImagingFactory, hIcon: HICON, ppIBitmap: *mut *mut IWICBitmap) -> HRESULT { ((*(*This).lpVtbl).CreateBitmapFromHICON.unwrap_unchecked())(This, hIcon, ppIBitmap) } // widl C wrapper
#[inline] // gen:7ae924c35aba
pub unsafe fn IWICImagingFactory_CreateBitmapFromMemory(This: *mut IWICImagingFactory, uiWidth: UINT, uiHeight: UINT, pixelFormat: REFWICPixelFormatGUID, cbStride: UINT, cbBufferSize: UINT, pbBuffer: *mut BYTE, ppIBitmap: *mut *mut IWICBitmap) -> HRESULT { ((*(*This).lpVtbl).CreateBitmapFromMemory.unwrap_unchecked())(This, uiWidth, uiHeight, pixelFormat, cbStride, cbBufferSize, pbBuffer, ppIBitmap) } // widl C wrapper
#[inline] // gen:2aa6aea1c0b1
pub unsafe fn IWICImagingFactory_CreateBitmapFromSource(This: *mut IWICImagingFactory, piBitmapSource: *mut IWICBitmapSource, option: WICBitmapCreateCacheOption, ppIBitmap: *mut *mut IWICBitmap) -> HRESULT { ((*(*This).lpVtbl).CreateBitmapFromSource.unwrap_unchecked())(This, piBitmapSource, option, ppIBitmap) } // widl C wrapper
#[inline] // gen:01bc75d59696
pub unsafe fn IWICImagingFactory_CreateBitmapScaler(This: *mut IWICImagingFactory, ppIBitmapScaler: *mut *mut IWICBitmapScaler) -> HRESULT { ((*(*This).lpVtbl).CreateBitmapScaler.unwrap_unchecked())(This, ppIBitmapScaler) } // widl C wrapper
#[inline] // gen:2a5418a43181
pub unsafe fn IWICImagingFactory_CreateColorContext(This: *mut IWICImagingFactory, ppIWICColorContext: *mut *mut IWICColorContext) -> HRESULT { ((*(*This).lpVtbl).CreateColorContext.unwrap_unchecked())(This, ppIWICColorContext) } // widl C wrapper
#[inline] // gen:6503ecc501b4
pub unsafe fn IWICImagingFactory_CreateComponentInfo(This: *mut IWICImagingFactory, clsidComponent: *const CLSID, ppIInfo: *mut *mut IWICComponentInfo) -> HRESULT { ((*(*This).lpVtbl).CreateComponentInfo.unwrap_unchecked())(This, clsidComponent, ppIInfo) } // widl C wrapper
#[inline] // gen:7b0b94005235
pub unsafe fn IWICImagingFactory_CreateDecoderFromFileHandle(This: *mut IWICImagingFactory, hFile: ULONG_PTR, pguidVendor: *const GUID, metadataOptions: WICDecodeOptions, ppIDecoder: *mut *mut IWICBitmapDecoder) -> HRESULT { ((*(*This).lpVtbl).CreateDecoderFromFileHandle.unwrap_unchecked())(This, hFile, pguidVendor, metadataOptions, ppIDecoder) } // widl C wrapper
#[inline] // gen:be5e7502eead
pub unsafe fn IWICImagingFactory_CreateDecoderFromFilename(This: *mut IWICImagingFactory, wzFilename: LPCWSTR, pguidVendor: *const GUID, dwDesiredAccess: DWORD, metadataOptions: WICDecodeOptions, ppIDecoder: *mut *mut IWICBitmapDecoder) -> HRESULT { ((*(*This).lpVtbl).CreateDecoderFromFilename.unwrap_unchecked())(This, wzFilename, pguidVendor, dwDesiredAccess, metadataOptions, ppIDecoder) } // widl C wrapper
#[inline] // gen:537a2d9e50a9
pub unsafe fn IWICImagingFactory_CreateDecoderFromStream(This: *mut IWICImagingFactory, pIStream: *mut IStream, pguidVendor: *const GUID, metadataOptions: WICDecodeOptions, ppIDecoder: *mut *mut IWICBitmapDecoder) -> HRESULT { ((*(*This).lpVtbl).CreateDecoderFromStream.unwrap_unchecked())(This, pIStream, pguidVendor, metadataOptions, ppIDecoder) } // widl C wrapper
#[inline] // gen:45df21c848b9
pub unsafe fn IWICImagingFactory_CreateEncoder(This: *mut IWICImagingFactory, guidContainerFormat: *const GUID, pguidVendor: *const GUID, ppIEncoder: *mut *mut IWICBitmapEncoder) -> HRESULT { ((*(*This).lpVtbl).CreateEncoder.unwrap_unchecked())(This, guidContainerFormat, pguidVendor, ppIEncoder) } // widl C wrapper
#[inline] // gen:d146af696022
pub unsafe fn IWICImagingFactory_CreateFastMetadataEncoderFromDecoder(This: *mut IWICImagingFactory, pIDecoder: *mut IWICBitmapDecoder, ppIFastEncoder: *mut *mut IWICFastMetadataEncoder) -> HRESULT { ((*(*This).lpVtbl).CreateFastMetadataEncoderFromDecoder.unwrap_unchecked())(This, pIDecoder, ppIFastEncoder) } // widl C wrapper
#[inline] // gen:9e3a44e381ce
pub unsafe fn IWICImagingFactory_CreateFastMetadataEncoderFromFrameDecode(This: *mut IWICImagingFactory, pIFrameDecoder: *mut IWICBitmapFrameDecode, ppIFastEncoder: *mut *mut IWICFastMetadataEncoder) -> HRESULT { ((*(*This).lpVtbl).CreateFastMetadataEncoderFromFrameDecode.unwrap_unchecked())(This, pIFrameDecoder, ppIFastEncoder) } // widl C wrapper
#[inline] // gen:c64673768bfe
pub unsafe fn IWICImagingFactory_CreateFormatConverter(This: *mut IWICImagingFactory, ppIFormatConverter: *mut *mut IWICFormatConverter) -> HRESULT { ((*(*This).lpVtbl).CreateFormatConverter.unwrap_unchecked())(This, ppIFormatConverter) } // widl C wrapper
#[inline] // gen:27bb13acf9cf
pub unsafe fn IWICImagingFactory_CreatePalette(This: *mut IWICImagingFactory, ppIPalette: *mut *mut IWICPalette) -> HRESULT { ((*(*This).lpVtbl).CreatePalette.unwrap_unchecked())(This, ppIPalette) } // widl C wrapper
#[inline] // gen:e47c66db91e4
pub unsafe fn IWICImagingFactory_CreateQueryWriter(This: *mut IWICImagingFactory, guidMetadataFormat: *const GUID, pguidVendor: *const GUID, ppIQueryWriter: *mut *mut IWICMetadataQueryWriter) -> HRESULT { ((*(*This).lpVtbl).CreateQueryWriter.unwrap_unchecked())(This, guidMetadataFormat, pguidVendor, ppIQueryWriter) } // widl C wrapper
#[inline] // gen:f53521145c3b
pub unsafe fn IWICImagingFactory_CreateQueryWriterFromReader(This: *mut IWICImagingFactory, pIQueryReader: *mut IWICMetadataQueryReader, pguidVendor: *const GUID, ppIQueryWriter: *mut *mut IWICMetadataQueryWriter) -> HRESULT { ((*(*This).lpVtbl).CreateQueryWriterFromReader.unwrap_unchecked())(This, pIQueryReader, pguidVendor, ppIQueryWriter) } // widl C wrapper
#[inline] // gen:6827ba4de54b
pub unsafe fn IWICImagingFactory_CreateStream(This: *mut IWICImagingFactory, ppIWICStream: *mut *mut IWICStream) -> HRESULT { ((*(*This).lpVtbl).CreateStream.unwrap_unchecked())(This, ppIWICStream) } // widl C wrapper
#[inline] // gen:614c46b7ebe1
pub unsafe fn IWICImagingFactory_Release(This: *mut IWICImagingFactory) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:b8b040b3b3e1
pub unsafe fn IWICMetadataBlockReader_AddRef(This: *mut IWICMetadataBlockReader) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:4cd18a98298b
pub unsafe fn IWICMetadataBlockReader_GetContainerFormat(This: *mut IWICMetadataBlockReader, pguidContainerFormat: *mut GUID) -> HRESULT { ((*(*This).lpVtbl).GetContainerFormat.unwrap_unchecked())(This, pguidContainerFormat) } // widl C wrapper
#[inline] // gen:ff53d8dd4ea8
pub unsafe fn IWICMetadataBlockReader_GetCount(This: *mut IWICMetadataBlockReader, pcCount: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).GetCount.unwrap_unchecked())(This, pcCount) } // widl C wrapper
#[inline] // gen:f0af0f0670db
pub unsafe fn IWICMetadataBlockReader_GetReaderByIndex(This: *mut IWICMetadataBlockReader, nIndex: UINT, ppIMetadataReader: *mut *mut IWICMetadataReader) -> HRESULT { ((*(*This).lpVtbl).GetReaderByIndex.unwrap_unchecked())(This, nIndex, ppIMetadataReader) } // widl C wrapper
#[inline] // gen:16e2795ec5f0
pub unsafe fn IWICMetadataBlockReader_Release(This: *mut IWICMetadataBlockReader) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:d3bf4026c229
pub unsafe fn IWICMetadataBlockWriter_AddRef(This: *mut IWICMetadataBlockWriter) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:d2b1161d152e
pub unsafe fn IWICMetadataBlockWriter_Release(This: *mut IWICMetadataBlockWriter) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:b1cb2a13a69c
pub unsafe fn IWICMetadataHandlerInfo_GetMetadataFormat(This: *mut IWICMetadataHandlerInfo, pguidMetadataFormat: *mut GUID) -> HRESULT { ((*(*This).lpVtbl).GetMetadataFormat.unwrap_unchecked())(This, pguidMetadataFormat) } // widl C wrapper
#[inline] // gen:32e3e8e65b3a
pub unsafe fn IWICMetadataHandlerInfo_Release(This: *mut IWICMetadataHandlerInfo) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:a3b4dfb2813a
pub unsafe fn IWICMetadataQueryReader_GetContainerFormat(This: *mut IWICMetadataQueryReader, pguidContainerFormat: *mut GUID) -> HRESULT { ((*(*This).lpVtbl).GetContainerFormat.unwrap_unchecked())(This, pguidContainerFormat) } // widl C wrapper
#[inline] // gen:2cab4c876be2
pub unsafe fn IWICMetadataQueryReader_GetEnumerator(This: *mut IWICMetadataQueryReader, ppIEnumString: *mut *mut IEnumString) -> HRESULT { ((*(*This).lpVtbl).GetEnumerator.unwrap_unchecked())(This, ppIEnumString) } // widl C wrapper
#[inline] // gen:13edddff3683
pub unsafe fn IWICMetadataQueryReader_GetLocation(This: *mut IWICMetadataQueryReader, cchMaxLength: UINT, wzNamespace: *mut WCHAR, pcchActualLength: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).GetLocation.unwrap_unchecked())(This, cchMaxLength, wzNamespace, pcchActualLength) } // widl C wrapper
#[inline] // gen:4f64445be2d4
pub unsafe fn IWICMetadataQueryReader_GetMetadataByName(This: *mut IWICMetadataQueryReader, wzName: LPCWSTR, pvarValue: *mut PROPVARIANT) -> HRESULT { ((*(*This).lpVtbl).GetMetadataByName.unwrap_unchecked())(This, wzName, pvarValue) } // widl C wrapper
#[inline] // gen:ba277e6fba34
pub unsafe fn IWICMetadataQueryWriter_RemoveMetadataByName(This: *mut IWICMetadataQueryWriter, wzName: LPCWSTR) -> HRESULT { ((*(*This).lpVtbl).RemoveMetadataByName.unwrap_unchecked())(This, wzName) } // widl C wrapper
#[inline] // gen:80e1d27b1ae0
pub unsafe fn IWICMetadataQueryWriter_SetMetadataByName(This: *mut IWICMetadataQueryWriter, wzName: LPCWSTR, pvarValue: *const PROPVARIANT) -> HRESULT { ((*(*This).lpVtbl).SetMetadataByName.unwrap_unchecked())(This, wzName, pvarValue) } // widl C wrapper
#[inline] // gen:a9521c776890
pub unsafe fn IWICMetadataReaderInfo_CreateInstance(This: *mut IWICMetadataReaderInfo, ppIReader: *mut *mut IWICMetadataReader) -> HRESULT { ((*(*This).lpVtbl).CreateInstance.unwrap_unchecked())(This, ppIReader) } // widl C wrapper
#[inline] // gen:db10c977a946
pub unsafe fn IWICMetadataReaderInfo_GetMetadataFormat(This: *mut IWICMetadataReaderInfo, pguidMetadataFormat: *mut GUID) -> HRESULT { ((*(*This).lpVtbl).GetMetadataFormat.unwrap_unchecked())(This, pguidMetadataFormat) } // widl C wrapper
#[inline] // gen:1bedc550c00b
pub unsafe fn IWICMetadataReaderInfo_GetVendorGUID(This: *mut IWICMetadataReaderInfo, pguidVendor: *mut GUID) -> HRESULT { ((*(*This).lpVtbl).GetVendorGUID.unwrap_unchecked())(This, pguidVendor) } // widl C wrapper
#[inline] // gen:de0b230669b0
pub unsafe fn IWICMetadataReaderInfo_MatchesPattern(This: *mut IWICMetadataReaderInfo, guidContainerFormat: *const GUID, pIStream: *mut IStream, pfMatches: *mut BOOL) -> HRESULT { ((*(*This).lpVtbl).MatchesPattern.unwrap_unchecked())(This, guidContainerFormat, pIStream, pfMatches) } // widl C wrapper
#[inline] // gen:ee111ea507b3
pub unsafe fn IWICMetadataReaderInfo_Release(This: *mut IWICMetadataReaderInfo) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:3dbc9534bb13
pub unsafe fn IWICMetadataReader_GetMetadataFormat(This: *mut IWICMetadataReader, pguidMetadataFormat: *mut GUID) -> HRESULT { ((*(*This).lpVtbl).GetMetadataFormat.unwrap_unchecked())(This, pguidMetadataFormat) } // widl C wrapper
#[inline] // gen:44859858a7ae
pub unsafe fn IWICMetadataReader_GetValue(This: *mut IWICMetadataReader, pvarSchema: *const PROPVARIANT, pvarId: *const PROPVARIANT, pvarValue: *mut PROPVARIANT) -> HRESULT { ((*(*This).lpVtbl).GetValue.unwrap_unchecked())(This, pvarSchema, pvarId, pvarValue) } // widl C wrapper
#[inline] // gen:7d5f51f0fbae
pub unsafe fn IWICMetadataReader_QueryInterface(This: *mut IWICMetadataReader, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:4246aae521b9
pub unsafe fn IWICMetadataReader_Release(This: *mut IWICMetadataReader) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:8585529c3b7f
pub unsafe fn IWICMetadataWriter_AddRef(This: *mut IWICMetadataWriter) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:d9d0e8bbad69
pub unsafe fn IWICMetadataWriter_QueryInterface(This: *mut IWICMetadataWriter, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:47ab2bcc56c6
pub unsafe fn IWICMetadataWriter_Release(This: *mut IWICMetadataWriter) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:4218c8e09a1b
pub unsafe fn IWICPalette_AddRef(This: *mut IWICPalette) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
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
#[inline] // gen:602c4f83966d
pub unsafe fn IWICPalette_InitializeFromPalette(This: *mut IWICPalette, pIPalette: *mut IWICPalette) -> HRESULT { ((*(*This).lpVtbl).InitializeFromPalette.unwrap_unchecked())(This, pIPalette) } // widl C wrapper
#[inline] // gen:201831f61348
pub unsafe fn IWICPalette_InitializePredefined(This: *mut IWICPalette, ePaletteType: WICBitmapPaletteType, fAddTransparentColor: BOOL) -> HRESULT { ((*(*This).lpVtbl).InitializePredefined.unwrap_unchecked())(This, ePaletteType, fAddTransparentColor) } // widl C wrapper
#[inline] // gen:d24b7a256470
pub unsafe fn IWICPalette_Release(This: *mut IWICPalette) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:0a795e93a7b8
pub unsafe fn IWICPersistStream_LoadEx(This: *mut IWICPersistStream, pIStream: *mut IStream, pguidPreferredVendor: *const GUID, dwPersistOptions: DWORD) -> HRESULT { ((*(*This).lpVtbl).LoadEx.unwrap_unchecked())(This, pIStream, pguidPreferredVendor, dwPersistOptions) } // widl C wrapper
#[inline] // gen:1b3356290aa8
pub unsafe fn IWICPersistStream_Release(This: *mut IWICPersistStream) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:fc2cda2474f7
pub unsafe fn IWICPixelFormatInfo2_GetNumericRepresentation(This: *mut IWICPixelFormatInfo2, pNumericRepresentation: *mut WICPixelFormatNumericRepresentation) -> HRESULT { ((*(*This).lpVtbl).GetNumericRepresentation.unwrap_unchecked())(This, pNumericRepresentation) } // widl C wrapper
#[inline] // gen:b99828764760
pub unsafe fn IWICPixelFormatInfo2_Release(This: *mut IWICPixelFormatInfo2) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:eca550e34b02
pub unsafe fn IWICPixelFormatInfo_GetBitsPerPixel(This: *mut IWICPixelFormatInfo, puiBitsPerPixel: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).GetBitsPerPixel.unwrap_unchecked())(This, puiBitsPerPixel) } // widl C wrapper
#[inline] // gen:e18b21a09cd3
pub unsafe fn IWICPixelFormatInfo_GetChannelCount(This: *mut IWICPixelFormatInfo, puiChannelCount: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).GetChannelCount.unwrap_unchecked())(This, puiChannelCount) } // widl C wrapper
#[inline] // gen:4c1ede5e7b44
pub unsafe fn IWICPixelFormatInfo_GetChannelMask(This: *mut IWICPixelFormatInfo, uiChannelIndex: UINT, cbMaskBuffer: UINT, pbMaskBuffer: *mut BYTE, pcbActual: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).GetChannelMask.unwrap_unchecked())(This, uiChannelIndex, cbMaskBuffer, pbMaskBuffer, pcbActual) } // widl C wrapper
#[inline] // gen:d091c43827b6
pub unsafe fn IWICPixelFormatInfo_Release(This: *mut IWICPixelFormatInfo) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:aa8e32fe5cf4
pub unsafe fn IWICStream_InitializeFromFilename(This: *mut IWICStream, wzFileName: LPCWSTR, dwAccessMode: DWORD) -> HRESULT { ((*(*This).lpVtbl).InitializeFromFilename.unwrap_unchecked())(This, wzFileName, dwAccessMode) } // widl C wrapper
#[inline] // gen:a98ed5771ff6
pub unsafe fn IWICStream_InitializeFromIStream(This: *mut IWICStream, pIStream: *mut IStream) -> HRESULT { ((*(*This).lpVtbl).InitializeFromIStream.unwrap_unchecked())(This, pIStream) } // widl C wrapper
#[inline] // gen:15bd8ccf6c40
pub unsafe fn IWICStream_InitializeFromIStreamRegion(This: *mut IWICStream, pIStream: *mut IStream, ulOffset: ULARGE_INTEGER, ulMaxSize: ULARGE_INTEGER) -> HRESULT { ((*(*This).lpVtbl).InitializeFromIStreamRegion.unwrap_unchecked())(This, pIStream, ulOffset, ulMaxSize) } // widl C wrapper
#[inline] // gen:144565a16a42
pub unsafe fn IWICStream_InitializeFromMemory(This: *mut IWICStream, pbBuffer: *mut BYTE, cbBufferSize: DWORD) -> HRESULT { ((*(*This).lpVtbl).InitializeFromMemory.unwrap_unchecked())(This, pbBuffer, cbBufferSize) } // widl C wrapper
#[inline] // gen:f786b868e936
pub unsafe fn IWICStream_Read(This: *mut IWICStream, pv: *mut ::core::ffi::c_void, cb: ULONG, pcbRead: *mut ULONG) -> HRESULT { ((*(*This).lpVtbl).Read.unwrap_unchecked())(This, pv, cb, pcbRead) } // widl C wrapper
#[inline] // gen:c66ad82984e1
pub unsafe fn IWICStream_Release(This: *mut IWICStream) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:062063b1d43d
pub unsafe fn IWICStream_Seek(This: *mut IWICStream, dlibMove: LARGE_INTEGER, dwOrigin: DWORD, plibNewPosition: *mut ULARGE_INTEGER) -> HRESULT { ((*(*This).lpVtbl).Seek.unwrap_unchecked())(This, dlibMove, dwOrigin, plibNewPosition) } // widl C wrapper
#[inline] // gen:8a45460762f5
pub unsafe fn IWICStream_Stat(This: *mut IWICStream, pstatstg: *mut STATSTG, grfStatFlag: DWORD) -> HRESULT { ((*(*This).lpVtbl).Stat.unwrap_unchecked())(This, pstatstg, grfStatFlag) } // widl C wrapper
#[inline] // gen:ffdf45384dc7
pub unsafe fn IWICWineDecoder_Initialize(This: *mut IWICWineDecoder, stream: *mut IStream, options: WICDecodeOptions) -> HRESULT { ((*(*This).lpVtbl).Initialize.unwrap_unchecked())(This, stream, options) } // widl C wrapper
#[inline] // gen:b028b4e8c008
pub unsafe fn IWICWineDecoder_Release(This: *mut IWICWineDecoder) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
pub const LOCALE_SYSTEM_DEFAULT: DWORD = ((((((((0x0) as USHORT)) as DWORD) << 16) | ((((((((((0x02) as USHORT)) as c_int) << 10) | ((((0x00) as USHORT)) as c_int))) as USHORT)) as DWORD))) as DWORD); // gen:2e6e0be784d6
pub type REFCLSID = *const CLSID; // gen:4a91e3a9efb2
pub type REFGUID = *const GUID; // gen:4c78e76f64d6
pub type REFIID = *const IID; // gen:c79168ffaea6
pub const STG_E_INVALIDFUNCTION: HRESULT = ((0x80030001u32) as HRESULT); // gen:208886da942c
pub const STG_E_MEDIUMFULL: HRESULT = ((0x80030070u32) as HRESULT); // gen:31f72f527c59
pub const S_FALSE: HRESULT = ((1) as HRESULT); // gen:b1b8213e7dac
pub const S_OK: HRESULT = ((0) as HRESULT); // gen:9969a2c48b97
pub const WINCODEC_ERR_ALREADYLOCKED: HRESULT = ((0x88982F0Du32) as HRESULT); // gen:2001fcc6eaeb
pub const WINCODEC_ERR_BADHEADER: HRESULT = ((0x88982F61u32) as HRESULT); // gen:b743ed421e44
pub const WINCODEC_ERR_BADIMAGE: HRESULT = ((0x88982F60u32) as HRESULT); // gen:c4fb21010b1d
pub const WINCODEC_ERR_BADMETADATAHEADER: HRESULT = ((0x88982F63u32) as HRESULT); // gen:b1f631581722
pub const WINCODEC_ERR_CODECNOTHUMBNAIL: HRESULT = ((0x88982F44u32) as HRESULT); // gen:56934bc92941
pub const WINCODEC_ERR_COMPONENTNOTFOUND: HRESULT = ((0x88982F50u32) as HRESULT); // gen:8a1b92163eb1
pub const WINCODEC_ERR_FRAMEMISSING: HRESULT = ((0x88982F62u32) as HRESULT); // gen:d9adee59c7ef
pub const WINCODEC_ERR_INSUFFICIENTBUFFER: HRESULT = ((0x88982F8Cu32) as HRESULT); // gen:e529bb868296
pub const WINCODEC_ERR_INVALIDQUERYREQUEST: HRESULT = ((0x88982F90u32) as HRESULT); // gen:934053306cff
pub const WINCODEC_ERR_NOTINITIALIZED: HRESULT = ((0x88982F0Cu32) as HRESULT); // gen:dcb58c8afc63
pub const WINCODEC_ERR_PALETTEUNAVAILABLE: HRESULT = ((0x88982F45u32) as HRESULT); // gen:4157124da758
pub const WINCODEC_ERR_PROPERTYNOTFOUND: HRESULT = ((0x88982F40u32) as HRESULT); // gen:6c0df1e307b4
pub const WINCODEC_ERR_PROPERTYNOTSUPPORTED: HRESULT = ((0x88982F41u32) as HRESULT); // gen:1d4a4cba424c
pub const WINCODEC_ERR_PROPERTYUNEXPECTEDTYPE: HRESULT = ((0x88982F8Eu32) as HRESULT); // gen:e175426f4b39
pub const WINCODEC_ERR_STREAMREAD: HRESULT = ((0x88982F72u32) as HRESULT); // gen:500339f67253
pub const WINCODEC_ERR_UNEXPECTEDMETADATATYPE: HRESULT = ((0x88982F91u32) as HRESULT); // gen:4cc611b6d2f9
pub const WINCODEC_ERR_UNKNOWNIMAGEFORMAT: HRESULT = ((0x88982F07u32) as HRESULT); // gen:ae49710d6e27
pub const WINCODEC_ERR_UNSUPPORTEDOPERATION: HRESULT = ((0x88982F81u32) as HRESULT); // gen:1fed1199a569
pub const WINCODEC_ERR_UNSUPPORTEDPIXELFORMAT: HRESULT = ((0x88982F80u32) as HRESULT); // gen:f59ef988b5a5
pub const WINCODEC_ERR_VALUEOUTOFRANGE: HRESULT = ((0x88982F05u32) as HRESULT); // gen:2b42b98ab570
pub const WINCODEC_ERR_WIN32ERROR: HRESULT = ((0x88982F94u32) as HRESULT); // gen:94e08d8e12f0
pub const WINCODEC_ERR_WRONGSTATE: HRESULT = ((0x88982F04u32) as HRESULT); // gen:d363a026b8a0
pub type wine_rb_entry = rb_entry; // gen:50fa556f323c
pub use crate::{IsEqualCLSID, IsEqualIID, MAKEFOURCC, PropVariantInit, THISCALL, V_VT, isfinite, max, min, png_jmpbuf};
// ==== end SDK header macros ====
// wine/rbtree.h (sdk/lib/rust/winerbtree-rust), expanded against this island's rb_entry/rb_tree.
winerbtree_rust::wine_rb_inlines!();
pub use winerbtree_rust::{RB_ENTRY_VALUE, WINE_RB_ENTRY_VALUE};

// ==== port macros: the module's own C macros (generated -- `rustconv port macros`) ====
// dll/win32/windowscodecs/ddsformat.c:52: #define GET_RGB565_B(color) ((BYTE)(((color) >> 0) & 0x1F)) // gen:2dade31b38fc
#[allow(unused_macros)]
macro_rules! GET_RGB565_B {
    ($color:expr $(,)?) => {
        ((((($color) >> 0) & 0x1F)) as u8)
    };
}
#[allow(unused_imports)]
pub(crate) use GET_RGB565_B;
// dll/win32/windowscodecs/ddsformat.c:51: #define GET_RGB565_G(color) ((BYTE)(((color) >> 5) & 0x3F)) // gen:020aa9049396
#[allow(unused_macros)]
macro_rules! GET_RGB565_G {
    ($color:expr $(,)?) => {
        ((((($color) >> 5) & 0x3F)) as u8)
    };
}
#[allow(unused_imports)]
pub(crate) use GET_RGB565_G;
// dll/win32/windowscodecs/ddsformat.c:50: #define GET_RGB565_R(color) ((BYTE)(((color) >> 11) & 0x1F)) // gen:fc24a1624561
#[allow(unused_macros)]
macro_rules! GET_RGB565_R {
    ($color:expr $(,)?) => {
        ((((($color) >> 11) & 0x1F)) as u8)
    };
}
#[allow(unused_imports)]
pub(crate) use GET_RGB565_R;
// dll/win32/windowscodecs/ddsformat.c:54: #define MAKE_ARGB(a, r, g, b) (((DWORD)(a) << 24) | ((DWORD)(r) << 16) | ((DWORD)(g) << 8) | (DWORD)(b)) // gen:483e90d0c879
#[allow(unused_macros)]
macro_rules! MAKE_ARGB {
    ($a:expr, $r:expr, $g:expr, $b:expr $(,)?) => {
        ((($a) as u32) << 24
            | (($r) as u32) << 16
            | (($g) as u32) << 8
            | (($b) as u32))
    };
}
#[allow(unused_imports)]
pub(crate) use MAKE_ARGB;
// dll/win32/windowscodecs/ddsformat.c:53: #define MAKE_RGB565(r, g, b) ((WORD)(((BYTE)(r) << 11) | ((BYTE)(g) << 5) | (BYTE)(b))) // gen:f39606157082
#[allow(unused_macros)]
macro_rules! MAKE_RGB565 {
    ($r:expr, $g:expr, $b:expr $(,)?) => {
        ((((($r) as u8 as u32) << 11)
            | (($g) as u8 as u32) << 5
            | (($b) as u8 as u32)) as u16)
    };
}
#[allow(unused_imports)]
pub(crate) use MAKE_RGB565;
// dll/win32/windowscodecs/ungif.c:87: #define READ(_gif, _buf, _len) ((GifFilePrivateType*)_gif->Private)->Read(_gif,_buf,_len) // gen:19d6b712b029
#[allow(unused_macros)]
macro_rules! READ {
    ($gif:expr, $buf:expr, $len:expr $(,)?) => {
        ((*((*$gif).Private as *mut GifFilePrivateType)).Read.unwrap_unchecked())($gif, $buf, $len)
    };
}
#[allow(unused_imports)]
pub(crate) use READ;
// dll/win32/windowscodecs/wincodecs_private.h:261: header-inline `debug_wic_rect` // gen:8278047b3a44
#[allow(dead_code)]
#[inline]
pub unsafe fn debug_wic_rect(rect: *const WICRect) -> *const core::ffi::c_char {
    if rect.is_null() {
        return b"(null)\0".as_ptr().cast::<core::ffi::c_char>();
    }
    wine_dbg_sprintf(
        b"(%u,%u)-(%u,%u)\0".as_ptr().cast::<core::ffi::c_char>(),
        (*rect).X,
        (*rect).Y,
        (*rect).Width,
        (*rect).Height,
    )
}
// ==== end port macros ====
