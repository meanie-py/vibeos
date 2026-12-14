//! d3drm-rust prelude — the single import surface the translated modules use.
//! Bridges the bindgen `types` island and the translated C. Anything bindgen leaves out
//! (CRT, inlines, sibling-C externs, hand-transcribed consts) is declared here ONCE.
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

pub use crate::types::*;
pub use core::ffi::{c_char, c_double, c_float, c_int, c_long, c_short, c_uchar, c_uint, c_ushort, c_void};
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
pub const D3DCLEAR_TARGET: u32 = 1; // d3d8-rust/src/types_amd64.rs // gen:3bf549e783c2
pub const D3DCLEAR_ZBUFFER: u32 = 2; // d3d8-rust/src/types_amd64.rs // gen:0f58d8a461b0
pub const D3DRMCOMBINE_AFTER: _D3DRMCOMBINETYPE = _D3DRMCOMBINETYPE_D3DRMCOMBINE_AFTER; // island enum // gen:66c62fc63bf8
pub const D3DRMCOMBINE_BEFORE: _D3DRMCOMBINETYPE = _D3DRMCOMBINETYPE_D3DRMCOMBINE_BEFORE; // island enum // gen:81d7d45f66b4
pub const D3DRMCOMBINE_REPLACE: _D3DRMCOMBINETYPE = _D3DRMCOMBINETYPE_D3DRMCOMBINE_REPLACE; // island enum // gen:67a90c3c159f
pub const D3DRMFOG_LINEAR: _D3DRMFOGMODE = _D3DRMFOGMODE_D3DRMFOG_LINEAR; // island enum // gen:ac991dee8173
pub const D3DRMMATERIAL_FROMPARENT: _D3DRMMATERIALMODE = _D3DRMMATERIALMODE_D3DRMMATERIAL_FROMPARENT; // island enum // gen:3e823a0f541e
pub const D3DRMPALETTE_READONLY: _D3DRMPALETTEFLAGS = _D3DRMPALETTEFLAGS_D3DRMPALETTE_READONLY; // island enum // gen:ec6fca8354b2
pub const D3DRMSORT_FROMPARENT: _D3DRMSORTMODE = _D3DRMSORTMODE_D3DRMSORT_FROMPARENT; // island enum // gen:21e89f703a10
pub const D3DRMZBUFFER_FROMPARENT: _D3DRMZBUFFERMODE = _D3DRMZBUFFERMODE_D3DRMZBUFFER_FROMPARENT; // island enum // gen:fb061d42ff32
pub const __WINE_DBCL_TRACE: __wine_debug_class = 3; // activeds-rust/src/prelude.rs // gen:845fcd2ce5ae
extern "C" {
    pub fn abs(_X: ::core::ffi::c_int) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs // gen:a913ac49f5b9
    pub fn acos(x: f64) -> f64; // calc-rust/src/prelude.rs // gen:3ef33e3182dd
    pub fn calloc(_NumOfElements: usize, _SizeOfElements: usize) -> *mut ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:ac9fcfaa03b4
    pub fn cos(x: f64) -> f64; // calc-rust/src/prelude.rs // gen:dc973bb6d849
    pub fn free(_Memory: *mut ::core::ffi::c_void); // tftpd-rust/src/types_i386.rs // gen:129efe726342
    pub fn malloc(_Size: usize) -> *mut ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:0a85876e0f04
    pub fn rand() -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs // gen:bf97529cc236
    pub fn realloc(_Memory: *mut ::core::ffi::c_void, _NewSize: usize) -> *mut ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:005a307f30f1
    pub fn sin(x: f64) -> f64; // calc-rust/src/prelude.rs // gen:bb7374f0a882
    pub fn sqrt(x: f64) -> f64; // calc-rust/src/prelude.rs // gen:c7f92507f753
}
extern "system" {
    pub fn CloseHandle(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:4a43278b42fd
    pub fn CreateFileA( arg1: LPCSTR, arg2: DWORD, arg3: DWORD, arg4: LPSECURITY_ATTRIBUTES, arg5: DWORD, arg6: DWORD, arg7: HANDLE, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:1313a31ff51f
    pub fn CreateFileMappingW( arg1: HANDLE, arg2: LPSECURITY_ATTRIBUTES, arg3: DWORD, arg4: DWORD, arg5: DWORD, arg6: LPCWSTR, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:8dbb86e9775c
    pub fn DirectDrawCreate( lpGUID: *mut GUID, lplpDD: *mut LPDIRECTDRAW, pUnkOuter: *mut IUnknown, ) -> HRESULT; // dxdiag-rust/src/prelude.rs // gen:f002fb00b442
    pub fn DisableThreadLibraryCalls(arg1: HMODULE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:111127023c7f
    pub fn GetFileSizeEx(arg1: HANDLE, arg2: PLARGE_INTEGER) -> BOOL; // aclui-rust/src/types_i386.rs // gen:42db974baa0e
    pub fn MapViewOfFile( arg1: HANDLE, arg2: DWORD, arg3: DWORD, arg4: DWORD, arg5: SIZE_T, ) -> PVOID; // aclui-rust/src/types_i386.rs // gen:dbd1b9e35493
    pub fn UnmapViewOfFile(arg1: LPCVOID) -> BOOL; // aclui-rust/src/types_i386.rs // gen:80b0457f5c41
}
// ==== end port resolve ====

// ==== port resolve: cross-TU definitions (generated) ====
pub use crate::d3drm::frame::d3drm_animation_create;
pub use crate::d3drm::device::d3drm_device_create;
pub use crate::d3drm::device::d3drm_device_create_surfaces_from_clipper;
pub use crate::d3drm::device::d3drm_device_destroy;
pub use crate::d3drm::device::d3drm_device_init;
pub use crate::d3drm::face::d3drm_face_create;
pub use crate::d3drm::frame::d3drm_frame_create;
pub use crate::d3drm::light::d3drm_light_create;
pub use crate::d3drm::material::d3drm_material_create;
pub use crate::d3drm::meshbuilder::d3drm_mesh_builder_create;
pub use crate::d3drm::meshbuilder::d3drm_mesh_create;
pub use crate::d3drm::texture::d3drm_texture_create;
pub use crate::d3drm::viewport::d3drm_viewport_create;
pub use crate::d3drm::meshbuilder::d3drm_wrap_create;
pub use crate::d3drm::meshbuilder::load_mesh_data;
pub use crate::d3drm::meshbuilder::templates;
pub use crate::d3drm::frame::unsafe_impl_from_IDirect3DRMFrame;
pub use crate::d3drm::frame::unsafe_impl_from_IDirect3DRMFrame3;
// ==== end cross-TU definitions ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, RtlUnicodeStringPrintf, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbLengthW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfExW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};
pub use conutils_h::{AnsiText, Binary, CON_STREAM, CON_STREAM_MODE, CON_WRITE_FUNC, ConInitStdStreams, ConInitStdStreamsAndMode, ConMsgPrintf, ConMsgPuts, ConPrintf, ConPrintfV, ConPuts, ConResMsgPrintf, ConResMsgPrintfEx, ConResPrintf, ConResPrintfEx, ConResPrintfV, ConResPuts, ConResPutsEx, ConSetThreadUILanguage, ConStdStreamsSetCacheCodePage, ConStreamGetOSHandle, ConStreamInit, ConStreamInitEx, ConStreamSetCacheCodePage, ConStreamSetMode, ConStreamSetOSHandle, ConStreamWrite, ConWrite, INVALID_CP, K32LoadStringW, PCON_STREAM, StdErr, StdIn, StdOut, UTF16Text, UTF8Text, WideText, csStdErr, csStdIn, csStdOut};
pub use winelist_rust::{list_add_after, list_add_before, list_add_head, list_add_tail, list_count, list_empty, list_head, list_init, list_move_head, list_move_tail, list_next, list_prev, list_remove, list_tail};

// ==== port facts: constants evaluated by clang from the C headers (generated -- `rustconv port resolve`) ====
pub const D3DRMLOAD_FROMFILE: i32 = 0; // clang, d3drm.c
pub const D3DRMLOAD_FROMMEMORY: i32 = 2; // clang, d3drm.c
pub const D3DRMLOAD_FROMRESOURCE: i32 = 1; // clang, meshbuilder.c
pub const D3DRMLOAD_FROMSTREAM: i32 = 4; // clang, meshbuilder.c
pub const D3DRMLOAD_FROMURL: i32 = 8; // clang, meshbuilder.c
pub const D3DRMRENDER_GOURAUD: i32 = 0x89; // clang, meshbuilder.c
pub const DXFILELOAD_FROMFILE: i32 = 0; // clang, d3drm.c
pub const DXFILELOAD_FROMMEMORY: i32 = 2; // clang, d3drm.c
// ==== end port facts ====

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// D3DMATERIAL: c2rust, viewport.c
pub type D3DMATERIAL = _D3DMATERIAL;
// D3DVIEWPORT: c2rust, viewport.c
pub type D3DVIEWPORT = _D3DVIEWPORT;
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
    ) -> ::core::ffi::c_int; // d3drm.c
    pub fn strlen(_Str: *const ::core::ffi::c_char) -> size_t; // d3drm.c
}
extern "system" {
    pub fn DirectXFileCreate(lplpDirectXFile: *mut LPDIRECTXFILE) -> HRESULT; // d3drm.c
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
pub static mut __wine_dbch_d3drm: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x64\x33\x64\x72\x6d\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch___default: *mut __wine_debug_channel =
    unsafe { &raw mut __wine_dbch_d3drm };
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

// ==== port macros: SDK header macros, lowered from the preprocessor's own expansion (generated -- re-run `rustconv port macros`) ====
#[macro_export] macro_rules! RGBA_GETALPHA { ($p0:expr $(,)?) => { (::win32macros_rust::c_arith::c_shr($p0, 24i32)) }; } // gen:32221f20f10b
#[macro_export] macro_rules! RGBA_GETBLUE { ($p0:expr $(,)?) => { (::win32macros_rust::c_arith::c_and($p0, 0xffi32)) }; } // gen:c2651dc40659
#[macro_export] macro_rules! RGBA_GETGREEN { ($p0:expr $(,)?) => { (::win32macros_rust::c_arith::c_and((::win32macros_rust::c_arith::c_shr($p0, 8i32)), 0xffi32)) }; } // gen:6fa033c9c1c5
#[macro_export] macro_rules! RGBA_GETRED { ($p0:expr $(,)?) => { (::win32macros_rust::c_arith::c_and((::win32macros_rust::c_arith::c_shr($p0, 16i32)), 0xffi32)) }; } // gen:28e0631d5178
#[macro_export] macro_rules! max { ($p0:expr, $p1:expr $(,)?) => { (if ((($p0 > $p1) as c_int)) as isize != 0 { $p0 } else { $p1 }) }; } // gen:29bb71d79dfd
pub const CLASS_E_CLASSNOTAVAILABLE: HRESULT = ((0x80040111u32) as HRESULT); // gen:1197fd83f980
pub const D3DRMERR_BADALLOC: HRESULT = (((((((1) as c_uint) << 31) | (((0x876) as c_uint) << 16)) | ((783) as c_uint))) as HRESULT); // gen:5970f92e6ccb
pub const D3DRMERR_BADDEVICE: HRESULT = (((((((1) as c_uint) << 31) | (((0x876) as c_uint) << 16)) | ((789) as c_uint))) as HRESULT); // gen:404b2cedb8c6
pub const D3DRMERR_BADFILE: HRESULT = (((((((1) as c_uint) << 31) | (((0x876) as c_uint) << 16)) | ((788) as c_uint))) as HRESULT); // gen:710be4f03d2f
pub const D3DRMERR_BADOBJECT: HRESULT = (((((((1) as c_uint) << 31) | (((0x876) as c_uint) << 16)) | ((781) as c_uint))) as HRESULT); // gen:cb99492dbffb
pub const D3DRMERR_BADVALUE: HRESULT = (((((((1) as c_uint) << 31) | (((0x876) as c_uint) << 16)) | ((790) as c_uint))) as HRESULT); // gen:5d58cfe5cffa
pub const D3DRMERR_FILENOTFOUND: HRESULT = (((((((1) as c_uint) << 31) | (((0x876) as c_uint) << 16)) | ((787) as c_uint))) as HRESULT); // gen:3b57a12b8985
pub const D3DRMERR_NOSUCHKEY: HRESULT = (((((((1) as c_uint) << 31) | (((0x876) as c_uint) << 16)) | ((808) as c_uint))) as HRESULT); // gen:b324fd948f97
pub const D3DRMERR_NOTCREATEDFROMDDS: HRESULT = (((((((1) as c_uint) << 31) | (((0x876) as c_uint) << 16)) | ((807) as c_uint))) as HRESULT); // gen:5f42d4612651
pub const D3DRMERR_NOTFOUND: HRESULT = (((((((1) as c_uint) << 31) | (((0x876) as c_uint) << 16)) | ((785) as c_uint))) as HRESULT); // gen:25a3224cc4ab
pub const D3DRM_OK: HRESULT = ((0) as HRESULT); // gen:1e92aa27f6f5
pub const DDERR_INVALIDCAPS: HRESULT = (((((((1) as c_uint) << 31) | (((0x876) as c_uint) << 16)) | ((100) as c_uint))) as HRESULT); // gen:870b18d16d41
pub const DXFILEERR_NOMOREOBJECTS: HRESULT = (((((((1) as c_uint) << 31) | (((0x876) as c_uint) << 16)) | ((871) as c_uint))) as HRESULT); // gen:811b354a82b9
pub const E_INVALIDARG: HRESULT = ((0x80070057u32) as HRESULT); // gen:cd8a52171603
pub const E_NOINTERFACE: HRESULT = ((0x80004002u32) as HRESULT); // gen:80daa5b2ffa6
pub const E_NOTIMPL: HRESULT = ((0x80004001u32) as HRESULT); // gen:cbf314acc21c
pub const E_OUTOFMEMORY: HRESULT = ((0x8007000Eu32) as HRESULT); // gen:98bee37aa995
pub const E_POINTER: HRESULT = ((0x80004003u32) as HRESULT); // gen:f72eeacc5d42
#[inline] // gen:41f8d923218b
pub unsafe fn IDirect3D2_CreateDevice(This: *mut IDirect3D2, rclsid: *const CLSID, lpDDS: LPDIRECTDRAWSURFACE, lplpD3DDevice2: *mut LPDIRECT3DDEVICE2) -> HRESULT { ((*(*This).lpVtbl).CreateDevice.unwrap_unchecked())(This, rclsid, lpDDS, lplpD3DDevice2) } // widl C wrapper
#[inline] // gen:1ed8d8f62b48
pub unsafe fn IDirect3D2_QueryInterface(This: *mut IDirect3D2, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:355f563aab9f
pub unsafe fn IDirect3D2_Release(This: *mut IDirect3D2) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:a6205fcb0fcd
pub unsafe fn IDirect3D3_CreateDevice(This: *mut IDirect3D3, rclsid: *const CLSID, lpDDS: LPDIRECTDRAWSURFACE4, lplpD3DDevice3: *mut LPDIRECT3DDEVICE3, lpUnk: LPUNKNOWN) -> HRESULT { ((*(*This).lpVtbl).CreateDevice.unwrap_unchecked())(This, rclsid, lpDDS, lplpD3DDevice3, lpUnk) } // widl C wrapper
#[inline] // gen:c1a6b15ef9ac
pub unsafe fn IDirect3D3_Release(This: *mut IDirect3D3) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:326842dec7ba
pub unsafe fn IDirect3DDevice2_GetRenderTarget(This: *mut IDirect3DDevice2, lplpRenderTarget: *mut LPDIRECTDRAWSURFACE) -> HRESULT { ((*(*This).lpVtbl).GetRenderTarget.unwrap_unchecked())(This, lplpRenderTarget) } // widl C wrapper
#[inline] // gen:80086a81a75e
pub unsafe fn IDirect3DDevice2_QueryInterface(This: *mut IDirect3DDevice2, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:58c4de74f798
pub unsafe fn IDirect3DDevice2_Release(This: *mut IDirect3DDevice2) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:d9610b358c14
pub unsafe fn IDirect3DDevice3_QueryInterface(This: *mut IDirect3DDevice3, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:5fcf8e0c9b36
pub unsafe fn IDirect3DDevice3_Release(This: *mut IDirect3DDevice3) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:00aef593cb78
pub unsafe fn IDirect3DDevice_AddRef(This: *mut IDirect3DDevice) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:b605568d58bb
pub unsafe fn IDirect3DDevice_AddViewport(This: *mut IDirect3DDevice, lpDirect3DViewport: LPDIRECT3DVIEWPORT) -> HRESULT { ((*(*This).lpVtbl).AddViewport.unwrap_unchecked())(This, lpDirect3DViewport) } // widl C wrapper
#[inline] // gen:632f83c7dc31
pub unsafe fn IDirect3DDevice_GetDirect3D(This: *mut IDirect3DDevice, lplpDirect3D: *mut LPDIRECT3D) -> HRESULT { ((*(*This).lpVtbl).GetDirect3D.unwrap_unchecked())(This, lplpDirect3D) } // widl C wrapper
#[inline] // gen:5292da4305f6
pub unsafe fn IDirect3DDevice_QueryInterface(This: *mut IDirect3DDevice, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:2d1712484a36
pub unsafe fn IDirect3DDevice_Release(This: *mut IDirect3DDevice) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:a7d27dc58441
pub unsafe fn IDirect3DMaterial_GetHandle(This: *mut IDirect3DMaterial, lpDirect3DDevice: LPDIRECT3DDEVICE, lpHandle: LPD3DMATERIALHANDLE) -> HRESULT { ((*(*This).lpVtbl).GetHandle.unwrap_unchecked())(This, lpDirect3DDevice, lpHandle) } // widl C wrapper
#[inline] // gen:05c61a932db2
pub unsafe fn IDirect3DMaterial_Release(This: *mut IDirect3DMaterial) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:6da25c407403
pub unsafe fn IDirect3DMaterial_SetMaterial(This: *mut IDirect3DMaterial, lpMat: LPD3DMATERIAL) -> HRESULT { ((*(*This).lpVtbl).SetMaterial.unwrap_unchecked())(This, lpMat) } // widl C wrapper
#[inline] // gen:7d9a7fe6fcc9
pub unsafe fn IDirect3DRM2_CreateMeshBuilder(This: *mut IDirect3DRM2, mesh_builder: *mut *mut IDirect3DRMMeshBuilder2) -> HRESULT { ((*(*This).lpVtbl).CreateMeshBuilder.unwrap_unchecked())(This, mesh_builder) } // widl C wrapper
#[inline] // gen:36d09fb1fe77
pub unsafe fn IDirect3DRM3_CreateDeviceFromClipper(This: *mut IDirect3DRM3, clipper: *mut IDirectDrawClipper, guid: *mut GUID, width: ::core::ffi::c_int, height: ::core::ffi::c_int, device: *mut *mut IDirect3DRMDevice3) -> HRESULT { ((*(*This).lpVtbl).CreateDeviceFromClipper.unwrap_unchecked())(This, clipper, guid, width, height, device) } // widl C wrapper
#[inline] // gen:47ec5c407e92
pub unsafe fn IDirect3DRM3_CreateDeviceFromD3D(This: *mut IDirect3DRM3, d3d: *mut IDirect3D2, d3d_device: *mut IDirect3DDevice2, device: *mut *mut IDirect3DRMDevice3) -> HRESULT { ((*(*This).lpVtbl).CreateDeviceFromD3D.unwrap_unchecked())(This, d3d, d3d_device, device) } // widl C wrapper
#[inline] // gen:ceb5695f1aab
pub unsafe fn IDirect3DRM3_CreateDeviceFromSurface(This: *mut IDirect3DRM3, guid: *mut GUID, ddraw: *mut IDirectDraw, surface: *mut IDirectDrawSurface, flags: DWORD, device: *mut *mut IDirect3DRMDevice3) -> HRESULT { ((*(*This).lpVtbl).CreateDeviceFromSurface.unwrap_unchecked())(This, guid, ddraw, surface, flags, device) } // widl C wrapper
#[inline] // gen:27e82c1aa41f
pub unsafe fn IDirect3DRM3_CreateFrame(This: *mut IDirect3DRM3, parent: *mut IDirect3DRMFrame3, frame: *mut *mut IDirect3DRMFrame3) -> HRESULT { ((*(*This).lpVtbl).CreateFrame.unwrap_unchecked())(This, parent, frame) } // widl C wrapper
#[inline] // gen:6403009f5601
pub unsafe fn IDirect3DRM3_CreateLight(This: *mut IDirect3DRM3, type_: D3DRMLIGHTTYPE, color: D3DCOLOR, light: *mut *mut IDirect3DRMLight) -> HRESULT { ((*(*This).lpVtbl).CreateLight.unwrap_unchecked())(This, type_, color, light) } // widl C wrapper
#[inline] // gen:b99655f8803b
pub unsafe fn IDirect3DRM3_CreateLightRGB(This: *mut IDirect3DRM3, type_: D3DRMLIGHTTYPE, r: D3DVALUE, g: D3DVALUE, b: D3DVALUE, light: *mut *mut IDirect3DRMLight) -> HRESULT { ((*(*This).lpVtbl).CreateLightRGB.unwrap_unchecked())(This, type_, r, g, b, light) } // widl C wrapper
#[inline] // gen:a635fd02d040
pub unsafe fn IDirect3DRM3_CreateMaterial(This: *mut IDirect3DRM3, arg1: D3DVALUE, material: *mut *mut IDirect3DRMMaterial2) -> HRESULT { ((*(*This).lpVtbl).CreateMaterial.unwrap_unchecked())(This, arg1, material) } // widl C wrapper
#[inline] // gen:f091f48f35d4
pub unsafe fn IDirect3DRM3_CreateMesh(This: *mut IDirect3DRM3, mesh: *mut *mut IDirect3DRMMesh) -> HRESULT { ((*(*This).lpVtbl).CreateMesh.unwrap_unchecked())(This, mesh) } // widl C wrapper
#[inline] // gen:f42b15570e8f
pub unsafe fn IDirect3DRM3_CreateMeshBuilder(This: *mut IDirect3DRM3, mesh_builder: *mut *mut IDirect3DRMMeshBuilder3) -> HRESULT { ((*(*This).lpVtbl).CreateMeshBuilder.unwrap_unchecked())(This, mesh_builder) } // widl C wrapper
#[inline] // gen:e13b3fc7f41f
pub unsafe fn IDirect3DRM3_CreateObject(This: *mut IDirect3DRM3, clsid: *const CLSID, outer: *mut IUnknown, iid: *const IID, out: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).CreateObject.unwrap_unchecked())(This, clsid, outer, iid, out) } // widl C wrapper
#[inline] // gen:70ec61c1d9a6
pub unsafe fn IDirect3DRM3_CreateTexture(This: *mut IDirect3DRM3, image: *mut D3DRMIMAGE, texture: *mut *mut IDirect3DRMTexture3) -> HRESULT { ((*(*This).lpVtbl).CreateTexture.unwrap_unchecked())(This, image, texture) } // widl C wrapper
#[inline] // gen:f3521d24b37c
pub unsafe fn IDirect3DRM3_CreateTextureFromSurface(This: *mut IDirect3DRM3, surface: *mut IDirectDrawSurface, texture: *mut *mut IDirect3DRMTexture3) -> HRESULT { ((*(*This).lpVtbl).CreateTextureFromSurface.unwrap_unchecked())(This, surface, texture) } // widl C wrapper
#[inline] // gen:74285a7b723a
pub unsafe fn IDirect3DRM3_CreateViewport(This: *mut IDirect3DRM3, device: *mut IDirect3DRMDevice3, camera: *mut IDirect3DRMFrame3, x: DWORD, y: DWORD, width: DWORD, height: DWORD, viewport: *mut *mut IDirect3DRMViewport2) -> HRESULT { ((*(*This).lpVtbl).CreateViewport.unwrap_unchecked())(This, device, camera, x, y, width, height, viewport) } // widl C wrapper
#[inline] // gen:153dbd4cd3cc
pub unsafe fn IDirect3DRM3_Load(This: *mut IDirect3DRM3, source: *mut ::core::ffi::c_void, object_id: *mut ::core::ffi::c_void, iids: *mut *mut IID, iid_count: DWORD, flags: D3DRMLOADOPTIONS, load_cb: D3DRMLOADCALLBACK, load_ctx: *mut ::core::ffi::c_void, load_tex_cb: D3DRMLOADTEXTURECALLBACK, load_tex_ctx: *mut ::core::ffi::c_void, parent_frame: *mut IDirect3DRMFrame3) -> HRESULT { ((*(*This).lpVtbl).Load.unwrap_unchecked())(This, source, object_id, iids, iid_count, flags, load_cb, load_ctx, load_tex_cb, load_tex_ctx, parent_frame) } // widl C wrapper
#[inline] // gen:b0c90a84d0ec
pub unsafe fn IDirect3DRM3_LoadTexture(This: *mut IDirect3DRM3, filename: *const ::core::ffi::c_char, texture: *mut *mut IDirect3DRMTexture3) -> HRESULT { ((*(*This).lpVtbl).LoadTexture.unwrap_unchecked())(This, filename, texture) } // widl C wrapper
#[inline] // gen:e525af76f0be
pub unsafe fn IDirect3DRMAnimation2_AddDestroyCallback(This: *mut IDirect3DRMAnimation2, cb: D3DRMOBJECTCALLBACK, ctx: *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).AddDestroyCallback.unwrap_unchecked())(This, cb, ctx) } // widl C wrapper
#[inline] // gen:8031dd024e66
pub unsafe fn IDirect3DRMAnimation2_AddRef(This: *mut IDirect3DRMAnimation2) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:d9594b704114
pub unsafe fn IDirect3DRMAnimation2_DeleteDestroyCallback(This: *mut IDirect3DRMAnimation2, cb: D3DRMOBJECTCALLBACK, ctx: *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).DeleteDestroyCallback.unwrap_unchecked())(This, cb, ctx) } // widl C wrapper
#[inline] // gen:11082e25e585
pub unsafe fn IDirect3DRMAnimation2_QueryInterface(This: *mut IDirect3DRMAnimation2, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:1ffe352a5d9c
pub unsafe fn IDirect3DRMAnimation2_Release(This: *mut IDirect3DRMAnimation2) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:77a520edd08d
pub unsafe fn IDirect3DRMDevice3_AddRef(This: *mut IDirect3DRMDevice3) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:2dd99bb55b80
pub unsafe fn IDirect3DRMDevice3_GetDirect3DDevice(This: *mut IDirect3DRMDevice3, d3d_device: *mut *mut IDirect3DDevice) -> HRESULT { ((*(*This).lpVtbl).GetDirect3DDevice.unwrap_unchecked())(This, d3d_device) } // widl C wrapper
#[inline] // gen:e57ebf38636f
pub unsafe fn IDirect3DRMDevice3_InitFromD3D2(This: *mut IDirect3DRMDevice3, d3d: *mut IDirect3D2, device: *mut IDirect3DDevice2) -> HRESULT { ((*(*This).lpVtbl).InitFromD3D2.unwrap_unchecked())(This, d3d, device) } // widl C wrapper
#[inline] // gen:54e5dfb2e970
pub unsafe fn IDirect3DRMDevice3_QueryInterface(This: *mut IDirect3DRMDevice3, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:c5a530693709
pub unsafe fn IDirect3DRMDevice3_Release(This: *mut IDirect3DRMDevice3) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:0e1c214af3b3
pub unsafe fn IDirect3DRMDevice_AddRef(This: *mut IDirect3DRMDevice) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:6828fa0eb7d1
pub unsafe fn IDirect3DRMDevice_InitFromD3D(This: *mut IDirect3DRMDevice, d3d: *mut IDirect3D, d3d_device: *mut IDirect3DDevice) -> HRESULT { ((*(*This).lpVtbl).InitFromD3D.unwrap_unchecked())(This, d3d, d3d_device) } // widl C wrapper
#[inline] // gen:7dd735b965a7
pub unsafe fn IDirect3DRMDevice_QueryInterface(This: *mut IDirect3DRMDevice, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:dc05f19ecdfd
pub unsafe fn IDirect3DRMFace2_AddDestroyCallback(This: *mut IDirect3DRMFace2, cb: D3DRMOBJECTCALLBACK, ctx: *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).AddDestroyCallback.unwrap_unchecked())(This, cb, ctx) } // widl C wrapper
#[inline] // gen:e6f8214ab18e
pub unsafe fn IDirect3DRMFace2_DeleteDestroyCallback(This: *mut IDirect3DRMFace2, cb: D3DRMOBJECTCALLBACK, ctx: *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).DeleteDestroyCallback.unwrap_unchecked())(This, cb, ctx) } // widl C wrapper
#[inline] // gen:963e51afeec1
pub unsafe fn IDirect3DRMFace2_GetClassName(This: *mut IDirect3DRMFace2, size: *mut DWORD, name: *mut ::core::ffi::c_char) -> HRESULT { ((*(*This).lpVtbl).GetClassName.unwrap_unchecked())(This, size, name) } // widl C wrapper
#[inline] // gen:7e4f351f524f
pub unsafe fn IDirect3DRMFace_QueryInterface(This: *mut IDirect3DRMFace, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:01172a04b251
pub unsafe fn IDirect3DRMFace_Release(This: *mut IDirect3DRMFace) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:e97cc2949b9b
pub unsafe fn IDirect3DRMFrame3_AddChild(This: *mut IDirect3DRMFrame3, child: *mut IDirect3DRMFrame3) -> HRESULT { ((*(*This).lpVtbl).AddChild.unwrap_unchecked())(This, child) } // widl C wrapper
#[inline] // gen:ce7dfcc701d7
pub unsafe fn IDirect3DRMFrame3_AddDestroyCallback(This: *mut IDirect3DRMFrame3, cb: D3DRMOBJECTCALLBACK, ctx: *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).AddDestroyCallback.unwrap_unchecked())(This, cb, ctx) } // widl C wrapper
#[inline] // gen:dc3097d5e623
pub unsafe fn IDirect3DRMFrame3_AddRef(This: *mut IDirect3DRMFrame3) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:0684f77a5d62
pub unsafe fn IDirect3DRMFrame3_AddTransform(This: *mut IDirect3DRMFrame3, arg1: D3DRMCOMBINETYPE, arg2: *mut [D3DVALUE; 4usize]) -> HRESULT { ((*(*This).lpVtbl).AddTransform.unwrap_unchecked())(This, arg1, arg2) } // widl C wrapper
#[inline] // gen:579034536b4a
pub unsafe fn IDirect3DRMFrame3_AddVisual(This: *mut IDirect3DRMFrame3, visual: *mut IUnknown) -> HRESULT { ((*(*This).lpVtbl).AddVisual.unwrap_unchecked())(This, visual) } // widl C wrapper
#[inline] // gen:db9182ab5153
pub unsafe fn IDirect3DRMFrame3_DeleteChild(This: *mut IDirect3DRMFrame3, child: *mut IDirect3DRMFrame3) -> HRESULT { ((*(*This).lpVtbl).DeleteChild.unwrap_unchecked())(This, child) } // widl C wrapper
#[inline] // gen:daae659a7892
pub unsafe fn IDirect3DRMFrame3_DeleteDestroyCallback(This: *mut IDirect3DRMFrame3, cb: D3DRMOBJECTCALLBACK, ctx: *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).DeleteDestroyCallback.unwrap_unchecked())(This, cb, ctx) } // widl C wrapper
#[inline] // gen:2f897cbed1ef
pub unsafe fn IDirect3DRMFrame3_GetScene(This: *mut IDirect3DRMFrame3, scene: *mut *mut IDirect3DRMFrame3) -> HRESULT { ((*(*This).lpVtbl).GetScene.unwrap_unchecked())(This, scene) } // widl C wrapper
#[inline] // gen:3f24d212495a
pub unsafe fn IDirect3DRMFrame3_QueryInterface(This: *mut IDirect3DRMFrame3, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:136a85168e3c
pub unsafe fn IDirect3DRMFrame3_Release(This: *mut IDirect3DRMFrame3) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:1cb0cd25b50f
pub unsafe fn IDirect3DRMFrameArray_AddRef(This: *mut IDirect3DRMFrameArray) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:f35ef5cb07a7
pub unsafe fn IDirect3DRMFrame_AddRef(This: *mut IDirect3DRMFrame) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:a0307d47a11d
pub unsafe fn IDirect3DRMFrame_GetScene(This: *mut IDirect3DRMFrame, scene: *mut *mut IDirect3DRMFrame) -> HRESULT { ((*(*This).lpVtbl).GetScene.unwrap_unchecked())(This, scene) } // widl C wrapper
#[inline] // gen:2962c3f16507
pub unsafe fn IDirect3DRMFrame_GetSceneBackground(This: *mut IDirect3DRMFrame) -> D3DCOLOR { ((*(*This).lpVtbl).GetSceneBackground.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:aa2dc99e6eee
pub unsafe fn IDirect3DRMFrame_QueryInterface(This: *mut IDirect3DRMFrame, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:56d39c7e5cd7
pub unsafe fn IDirect3DRMFrame_Release(This: *mut IDirect3DRMFrame) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:a526bc24febb
pub unsafe fn IDirect3DRMLightArray_AddRef(This: *mut IDirect3DRMLightArray) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:067e8751133a
pub unsafe fn IDirect3DRMLight_AddRef(This: *mut IDirect3DRMLight) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:0ee5b1b56cfa
pub unsafe fn IDirect3DRMLight_Release(This: *mut IDirect3DRMLight) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:a3c75fe5b79c
pub unsafe fn IDirect3DRMLight_SetColor(This: *mut IDirect3DRMLight, arg1: D3DCOLOR) -> HRESULT { ((*(*This).lpVtbl).SetColor.unwrap_unchecked())(This, arg1) } // widl C wrapper
#[inline] // gen:4655a80f7519
pub unsafe fn IDirect3DRMLight_SetColorRGB(This: *mut IDirect3DRMLight, red: D3DVALUE, green: D3DVALUE, blue: D3DVALUE) -> HRESULT { ((*(*This).lpVtbl).SetColorRGB.unwrap_unchecked())(This, red, green, blue) } // widl C wrapper
#[inline] // gen:67ee9e6a6e1d
pub unsafe fn IDirect3DRMLight_SetType(This: *mut IDirect3DRMLight, arg1: D3DRMLIGHTTYPE) -> HRESULT { ((*(*This).lpVtbl).SetType.unwrap_unchecked())(This, arg1) } // widl C wrapper
#[inline] // gen:7e9b205b34ad
pub unsafe fn IDirect3DRMMaterial2_AddRef(This: *mut IDirect3DRMMaterial2) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:36f23c304c43
pub unsafe fn IDirect3DRMMaterial2_Release(This: *mut IDirect3DRMMaterial2) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:ee4f95de6616
pub unsafe fn IDirect3DRMMaterial2_SetAmbient(This: *mut IDirect3DRMMaterial2, r: D3DVALUE, g: D3DVALUE, b: D3DVALUE) -> HRESULT { ((*(*This).lpVtbl).SetAmbient.unwrap_unchecked())(This, r, g, b) } // widl C wrapper
#[inline] // gen:369302a3ad47
pub unsafe fn IDirect3DRMMaterial2_SetEmissive(This: *mut IDirect3DRMMaterial2, r: D3DVALUE, g: D3DVALUE, b: D3DVALUE) -> HRESULT { ((*(*This).lpVtbl).SetEmissive.unwrap_unchecked())(This, r, g, b) } // widl C wrapper
#[inline] // gen:6565a3ad4bfa
pub unsafe fn IDirect3DRMMaterial2_SetPower(This: *mut IDirect3DRMMaterial2, power: D3DVALUE) -> HRESULT { ((*(*This).lpVtbl).SetPower.unwrap_unchecked())(This, power) } // widl C wrapper
#[inline] // gen:e2cb475b7d62
pub unsafe fn IDirect3DRMMaterial2_SetSpecular(This: *mut IDirect3DRMMaterial2, r: D3DVALUE, g: D3DVALUE, b: D3DVALUE) -> HRESULT { ((*(*This).lpVtbl).SetSpecular.unwrap_unchecked())(This, r, g, b) } // widl C wrapper
#[inline] // gen:71dbfd213e7a
pub unsafe fn IDirect3DRMMeshBuilder3_AddDestroyCallback(This: *mut IDirect3DRMMeshBuilder3, cb: D3DRMOBJECTCALLBACK, ctx: *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).AddDestroyCallback.unwrap_unchecked())(This, cb, ctx) } // widl C wrapper
#[inline] // gen:9da1088ff2e5
pub unsafe fn IDirect3DRMMeshBuilder3_AddNormal(This: *mut IDirect3DRMMeshBuilder3, x: D3DVALUE, y: D3DVALUE, z: D3DVALUE) -> ::core::ffi::c_int { ((*(*This).lpVtbl).AddNormal.unwrap_unchecked())(This, x, y, z) } // widl C wrapper
#[inline] // gen:5d812dabe360
pub unsafe fn IDirect3DRMMeshBuilder3_AddVertex(This: *mut IDirect3DRMMeshBuilder3, x: D3DVALUE, y: D3DVALUE, z: D3DVALUE) -> ::core::ffi::c_int { ((*(*This).lpVtbl).AddVertex.unwrap_unchecked())(This, x, y, z) } // widl C wrapper
#[inline] // gen:9f418bd889ca
pub unsafe fn IDirect3DRMMeshBuilder3_CreateMesh(This: *mut IDirect3DRMMeshBuilder3, mesh: *mut *mut IDirect3DRMMesh) -> HRESULT { ((*(*This).lpVtbl).CreateMesh.unwrap_unchecked())(This, mesh) } // widl C wrapper
#[inline] // gen:29ca95101e4b
pub unsafe fn IDirect3DRMMeshBuilder3_DeleteDestroyCallback(This: *mut IDirect3DRMMeshBuilder3, cb: D3DRMOBJECTCALLBACK, ctx: *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).DeleteDestroyCallback.unwrap_unchecked())(This, cb, ctx) } // widl C wrapper
#[inline] // gen:6ee81f5052dd
pub unsafe fn IDirect3DRMMeshBuilder3_GetClassName(This: *mut IDirect3DRMMeshBuilder3, size: *mut DWORD, name: *mut ::core::ffi::c_char) -> HRESULT { ((*(*This).lpVtbl).GetClassName.unwrap_unchecked())(This, size, name) } // widl C wrapper
#[inline] // gen:f4cb4aa01661
pub unsafe fn IDirect3DRMMeshBuilder3_GetName(This: *mut IDirect3DRMMeshBuilder3, size: *mut DWORD, name: *mut ::core::ffi::c_char) -> HRESULT { ((*(*This).lpVtbl).GetName.unwrap_unchecked())(This, size, name) } // widl C wrapper
#[inline] // gen:52fcd59d6aac
pub unsafe fn IDirect3DRMMeshBuilder3_GetTextureCoordinates(This: *mut IDirect3DRMMeshBuilder3, index: DWORD, u: *mut D3DVALUE, v: *mut D3DVALUE) -> HRESULT { ((*(*This).lpVtbl).GetTextureCoordinates.unwrap_unchecked())(This, index, u, v) } // widl C wrapper
#[inline] // gen:57161d2fa480
pub unsafe fn IDirect3DRMMeshBuilder3_Load(This: *mut IDirect3DRMMeshBuilder3, filename: *mut ::core::ffi::c_void, name: *mut ::core::ffi::c_void, flags: D3DRMLOADOPTIONS, cb: D3DRMLOADTEXTURE3CALLBACK, ctx: *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).Load.unwrap_unchecked())(This, filename, name, flags, cb, ctx) } // widl C wrapper
#[inline] // gen:daadd9d40d2c
pub unsafe fn IDirect3DRMMeshBuilder3_QueryInterface(This: *mut IDirect3DRMMeshBuilder3, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:32c7c00db15d
pub unsafe fn IDirect3DRMMeshBuilder3_Release(This: *mut IDirect3DRMMeshBuilder3) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:f2c80ff39be4
pub unsafe fn IDirect3DRMMeshBuilder3_Scale(This: *mut IDirect3DRMMeshBuilder3, sx: D3DVALUE, sy: D3DVALUE, sz: D3DVALUE) -> HRESULT { ((*(*This).lpVtbl).Scale.unwrap_unchecked())(This, sx, sy, sz) } // widl C wrapper
#[inline] // gen:c495d155b8f2
pub unsafe fn IDirect3DRMMeshBuilder3_SetColor(This: *mut IDirect3DRMMeshBuilder3, arg1: D3DCOLOR) -> HRESULT { ((*(*This).lpVtbl).SetColor.unwrap_unchecked())(This, arg1) } // widl C wrapper
#[inline] // gen:23403640d139
pub unsafe fn IDirect3DRMMeshBuilder3_SetColorRGB(This: *mut IDirect3DRMMeshBuilder3, red: D3DVALUE, green: D3DVALUE, blue: D3DVALUE) -> HRESULT { ((*(*This).lpVtbl).SetColorRGB.unwrap_unchecked())(This, red, green, blue) } // widl C wrapper
#[inline] // gen:a792e71e63b7
pub unsafe fn IDirect3DRMMeshBuilder3_SetMaterial(This: *mut IDirect3DRMMeshBuilder3, material: *mut IDirect3DRMMaterial2) -> HRESULT { ((*(*This).lpVtbl).SetMaterial.unwrap_unchecked())(This, material) } // widl C wrapper
#[inline] // gen:406f6d301115
pub unsafe fn IDirect3DRMMeshBuilder3_SetName(This: *mut IDirect3DRMMeshBuilder3, name: *const ::core::ffi::c_char) -> HRESULT { ((*(*This).lpVtbl).SetName.unwrap_unchecked())(This, name) } // widl C wrapper
#[inline] // gen:33b075d95cf0
pub unsafe fn IDirect3DRMMeshBuilder3_SetQuality(This: *mut IDirect3DRMMeshBuilder3, arg1: D3DRMRENDERQUALITY) -> HRESULT { ((*(*This).lpVtbl).SetQuality.unwrap_unchecked())(This, arg1) } // widl C wrapper
#[inline] // gen:dd76ddd252cf
pub unsafe fn IDirect3DRMMeshBuilder3_SetTexture(This: *mut IDirect3DRMMeshBuilder3, texture: *mut IDirect3DRMTexture3) -> HRESULT { ((*(*This).lpVtbl).SetTexture.unwrap_unchecked())(This, texture) } // widl C wrapper
#[inline] // gen:0f90d2e552e4
pub unsafe fn IDirect3DRMMeshBuilder3_SetTextureCoordinates(This: *mut IDirect3DRMMeshBuilder3, index: DWORD, u: D3DVALUE, v: D3DVALUE) -> HRESULT { ((*(*This).lpVtbl).SetTextureCoordinates.unwrap_unchecked())(This, index, u, v) } // widl C wrapper
#[inline] // gen:5d32d79837b2
pub unsafe fn IDirect3DRMMesh_AddGroup(This: *mut IDirect3DRMMesh, vCount: ::core::ffi::c_uint, fCount: ::core::ffi::c_uint, vPerFace: ::core::ffi::c_uint, fData: *mut ::core::ffi::c_uint, returnId: *mut D3DRMGROUPINDEX) -> HRESULT { ((*(*This).lpVtbl).AddGroup.unwrap_unchecked())(This, vCount, fCount, vPerFace, fData, returnId) } // widl C wrapper
#[inline] // gen:684d7e172e9f
pub unsafe fn IDirect3DRMMesh_AddRef(This: *mut IDirect3DRMMesh) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:a296ddae24d7
pub unsafe fn IDirect3DRMMesh_Release(This: *mut IDirect3DRMMesh) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:9049aa1d1a12
pub unsafe fn IDirect3DRMMesh_SetGroupColor(This: *mut IDirect3DRMMesh, id: D3DRMGROUPINDEX, value: D3DCOLOR) -> HRESULT { ((*(*This).lpVtbl).SetGroupColor.unwrap_unchecked())(This, id, value) } // widl C wrapper
#[inline] // gen:b1337e002e98
pub unsafe fn IDirect3DRMMesh_SetGroupMaterial(This: *mut IDirect3DRMMesh, id: D3DRMGROUPINDEX, material: *mut IDirect3DRMMaterial) -> HRESULT { ((*(*This).lpVtbl).SetGroupMaterial.unwrap_unchecked())(This, id, material) } // widl C wrapper
#[inline] // gen:ecf30ccf6835
pub unsafe fn IDirect3DRMMesh_SetGroupTexture(This: *mut IDirect3DRMMesh, id: D3DRMGROUPINDEX, texture: *mut IDirect3DRMTexture) -> HRESULT { ((*(*This).lpVtbl).SetGroupTexture.unwrap_unchecked())(This, id, texture) } // widl C wrapper
#[inline] // gen:1eead7a218f7
pub unsafe fn IDirect3DRMMesh_SetVertices(This: *mut IDirect3DRMMesh, id: D3DRMGROUPINDEX, index: ::core::ffi::c_uint, count: ::core::ffi::c_uint, values: *mut D3DRMVERTEX) -> HRESULT { ((*(*This).lpVtbl).SetVertices.unwrap_unchecked())(This, id, index, count, values) } // widl C wrapper
#[inline] // gen:de4aa97233d8
pub unsafe fn IDirect3DRMObject_AddDestroyCallback(This: *mut IDirect3DRMObject, cb: D3DRMOBJECTCALLBACK, ctx: *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).AddDestroyCallback.unwrap_unchecked())(This, cb, ctx) } // widl C wrapper
#[inline] // gen:9b3ba9f370c1
pub unsafe fn IDirect3DRMObject_Release(This: *mut IDirect3DRMObject) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:e8eb36030e01
pub unsafe fn IDirect3DRMTexture2_AddRef(This: *mut IDirect3DRMTexture2) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:636e5e3c48de
pub unsafe fn IDirect3DRMTexture2_Release(This: *mut IDirect3DRMTexture2) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:d0085885db1c
pub unsafe fn IDirect3DRMTexture3_AddDestroyCallback(This: *mut IDirect3DRMTexture3, cb: D3DRMOBJECTCALLBACK, ctx: *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).AddDestroyCallback.unwrap_unchecked())(This, cb, ctx) } // widl C wrapper
#[inline] // gen:560a617afd6b
pub unsafe fn IDirect3DRMTexture3_AddRef(This: *mut IDirect3DRMTexture3) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:352914288f43
pub unsafe fn IDirect3DRMTexture3_Clone(This: *mut IDirect3DRMTexture3, outer: *mut IUnknown, iid: *const IID, out: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).Clone.unwrap_unchecked())(This, outer, iid, out) } // widl C wrapper
#[inline] // gen:9473ea2b3ec8
pub unsafe fn IDirect3DRMTexture3_DeleteDestroyCallback(This: *mut IDirect3DRMTexture3, cb: D3DRMOBJECTCALLBACK, ctx: *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).DeleteDestroyCallback.unwrap_unchecked())(This, cb, ctx) } // widl C wrapper
#[inline] // gen:41335617df05
pub unsafe fn IDirect3DRMTexture3_GenerateMIPMap(This: *mut IDirect3DRMTexture3, arg1: DWORD) -> HRESULT { ((*(*This).lpVtbl).GenerateMIPMap.unwrap_unchecked())(This, arg1) } // widl C wrapper
#[inline] // gen:97dee23f6162
pub unsafe fn IDirect3DRMTexture3_GetAppData(This: *mut IDirect3DRMTexture3) -> DWORD { ((*(*This).lpVtbl).GetAppData.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:5ec2aa51bed3
pub unsafe fn IDirect3DRMTexture3_GetClassName(This: *mut IDirect3DRMTexture3, size: *mut DWORD, name: *mut ::core::ffi::c_char) -> HRESULT { ((*(*This).lpVtbl).GetClassName.unwrap_unchecked())(This, size, name) } // widl C wrapper
#[inline] // gen:e8bbcdfdf08d
pub unsafe fn IDirect3DRMTexture3_GetColors(This: *mut IDirect3DRMTexture3) -> DWORD { ((*(*This).lpVtbl).GetColors.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:ddb30ee46b58
pub unsafe fn IDirect3DRMTexture3_GetDecalOrigin(This: *mut IDirect3DRMTexture3, x_return: *mut LONG, y_return: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).GetDecalOrigin.unwrap_unchecked())(This, x_return, y_return) } // widl C wrapper
#[inline] // gen:bc81e4c8d27e
pub unsafe fn IDirect3DRMTexture3_GetDecalScale(This: *mut IDirect3DRMTexture3) -> DWORD { ((*(*This).lpVtbl).GetDecalScale.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:d61d29707222
pub unsafe fn IDirect3DRMTexture3_GetDecalSize(This: *mut IDirect3DRMTexture3, width_return: *mut D3DVALUE, height_return: *mut D3DVALUE) -> HRESULT { ((*(*This).lpVtbl).GetDecalSize.unwrap_unchecked())(This, width_return, height_return) } // widl C wrapper
#[inline] // gen:0fb794213b16
pub unsafe fn IDirect3DRMTexture3_GetDecalTransparency(This: *mut IDirect3DRMTexture3) -> BOOL { ((*(*This).lpVtbl).GetDecalTransparency.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:0a1e045c4ea2
pub unsafe fn IDirect3DRMTexture3_GetDecalTransparentColor(This: *mut IDirect3DRMTexture3) -> D3DCOLOR { ((*(*This).lpVtbl).GetDecalTransparentColor.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:b8802abfdbe4
pub unsafe fn IDirect3DRMTexture3_GetImage(This: *mut IDirect3DRMTexture3) -> *mut D3DRMIMAGE { ((*(*This).lpVtbl).GetImage.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:51972eb41f9b
pub unsafe fn IDirect3DRMTexture3_GetName(This: *mut IDirect3DRMTexture3, size: *mut DWORD, name: *mut ::core::ffi::c_char) -> HRESULT { ((*(*This).lpVtbl).GetName.unwrap_unchecked())(This, size, name) } // widl C wrapper
#[inline] // gen:eefc15d17a6c
pub unsafe fn IDirect3DRMTexture3_GetShades(This: *mut IDirect3DRMTexture3) -> DWORD { ((*(*This).lpVtbl).GetShades.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:e81ce16f92c7
pub unsafe fn IDirect3DRMTexture3_InitFromFile(This: *mut IDirect3DRMTexture3, filename: *const ::core::ffi::c_char) -> HRESULT { ((*(*This).lpVtbl).InitFromFile.unwrap_unchecked())(This, filename) } // widl C wrapper
#[inline] // gen:3d468bfda0aa
pub unsafe fn IDirect3DRMTexture3_InitFromImage(This: *mut IDirect3DRMTexture3, image: *mut D3DRMIMAGE) -> HRESULT { ((*(*This).lpVtbl).InitFromImage.unwrap_unchecked())(This, image) } // widl C wrapper
#[inline] // gen:66f55c3941b5
pub unsafe fn IDirect3DRMTexture3_InitFromSurface(This: *mut IDirect3DRMTexture3, surface: *mut IDirectDrawSurface) -> HRESULT { ((*(*This).lpVtbl).InitFromSurface.unwrap_unchecked())(This, surface) } // widl C wrapper
#[inline] // gen:31a3b9eafa6c
pub unsafe fn IDirect3DRMTexture3_QueryInterface(This: *mut IDirect3DRMTexture3, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:497ebf4cc489
pub unsafe fn IDirect3DRMTexture3_Release(This: *mut IDirect3DRMTexture3) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:25de928a31e0
pub unsafe fn IDirect3DRMTexture3_SetAppData(This: *mut IDirect3DRMTexture3, data: DWORD) -> HRESULT { ((*(*This).lpVtbl).SetAppData.unwrap_unchecked())(This, data) } // widl C wrapper
#[inline] // gen:4570778447fc
pub unsafe fn IDirect3DRMTexture3_SetColors(This: *mut IDirect3DRMTexture3, arg1: DWORD) -> HRESULT { ((*(*This).lpVtbl).SetColors.unwrap_unchecked())(This, arg1) } // widl C wrapper
#[inline] // gen:0ea5e3c5c8a5
pub unsafe fn IDirect3DRMTexture3_SetDecalOrigin(This: *mut IDirect3DRMTexture3, x: LONG, y: LONG) -> HRESULT { ((*(*This).lpVtbl).SetDecalOrigin.unwrap_unchecked())(This, x, y) } // widl C wrapper
#[inline] // gen:90ad958e3254
pub unsafe fn IDirect3DRMTexture3_SetDecalScale(This: *mut IDirect3DRMTexture3, arg1: DWORD) -> HRESULT { ((*(*This).lpVtbl).SetDecalScale.unwrap_unchecked())(This, arg1) } // widl C wrapper
#[inline] // gen:e4fe2d782bd1
pub unsafe fn IDirect3DRMTexture3_SetDecalSize(This: *mut IDirect3DRMTexture3, width: D3DVALUE, height: D3DVALUE) -> HRESULT { ((*(*This).lpVtbl).SetDecalSize.unwrap_unchecked())(This, width, height) } // widl C wrapper
#[inline] // gen:4f68cca6ced6
pub unsafe fn IDirect3DRMTexture3_SetDecalTransparency(This: *mut IDirect3DRMTexture3, arg1: BOOL) -> HRESULT { ((*(*This).lpVtbl).SetDecalTransparency.unwrap_unchecked())(This, arg1) } // widl C wrapper
#[inline] // gen:b41d2f7b2453
pub unsafe fn IDirect3DRMTexture3_SetDecalTransparentColor(This: *mut IDirect3DRMTexture3, arg1: D3DCOLOR) -> HRESULT { ((*(*This).lpVtbl).SetDecalTransparentColor.unwrap_unchecked())(This, arg1) } // widl C wrapper
#[inline] // gen:163a971ce1d3
pub unsafe fn IDirect3DRMTexture3_SetName(This: *mut IDirect3DRMTexture3, name: *const ::core::ffi::c_char) -> HRESULT { ((*(*This).lpVtbl).SetName.unwrap_unchecked())(This, name) } // widl C wrapper
#[inline] // gen:f175983e29de
pub unsafe fn IDirect3DRMTexture3_SetShades(This: *mut IDirect3DRMTexture3, arg1: DWORD) -> HRESULT { ((*(*This).lpVtbl).SetShades.unwrap_unchecked())(This, arg1) } // widl C wrapper
#[inline] // gen:a10a7aca36bf
pub unsafe fn IDirect3DRMTexture_InitFromFile(This: *mut IDirect3DRMTexture, filename: *const ::core::ffi::c_char) -> HRESULT { ((*(*This).lpVtbl).InitFromFile.unwrap_unchecked())(This, filename) } // widl C wrapper
#[inline] // gen:57f600e5dee5
pub unsafe fn IDirect3DRMTexture_QueryInterface(This: *mut IDirect3DRMTexture, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:33878367fe25
pub unsafe fn IDirect3DRMTexture_Release(This: *mut IDirect3DRMTexture) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:abc264cd6e8d
pub unsafe fn IDirect3DRMViewport2_Init(This: *mut IDirect3DRMViewport2, device: *mut IDirect3DRMDevice3, camera: *mut IDirect3DRMFrame3, x: DWORD, y: DWORD, width: DWORD, height: DWORD) -> HRESULT { ((*(*This).lpVtbl).Init.unwrap_unchecked())(This, device, camera, x, y, width, height) } // widl C wrapper
#[inline] // gen:fcf88f92a945
pub unsafe fn IDirect3DRMViewport2_QueryInterface(This: *mut IDirect3DRMViewport2, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:0ffc6fd38a78
pub unsafe fn IDirect3DRMViewport2_Release(This: *mut IDirect3DRMViewport2) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:f8e40119bf3b
pub unsafe fn IDirect3DRMVisualArray_AddRef(This: *mut IDirect3DRMVisualArray) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:dc67f6016a5b
pub unsafe fn IDirect3DRMVisual_AddRef(This: *mut IDirect3DRMVisual) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:84a4f64099e2
pub unsafe fn IDirect3DRMVisual_Release(This: *mut IDirect3DRMVisual) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:a8dbc723b4e9
pub unsafe fn IDirect3DRMWrap_AddRef(This: *mut IDirect3DRMWrap) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:e1b4f7b140b4
pub unsafe fn IDirect3DRM_AddRef(This: *mut IDirect3DRM) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:2f7f31ca15af
pub unsafe fn IDirect3DRM_CreateAnimation(This: *mut IDirect3DRM, animation: *mut *mut IDirect3DRMAnimation) -> HRESULT { ((*(*This).lpVtbl).CreateAnimation.unwrap_unchecked())(This, animation) } // widl C wrapper
#[inline] // gen:3e32d88d5e72
pub unsafe fn IDirect3DRM_CreateFace(This: *mut IDirect3DRM, face: *mut *mut IDirect3DRMFace) -> HRESULT { ((*(*This).lpVtbl).CreateFace.unwrap_unchecked())(This, face) } // widl C wrapper
#[inline] // gen:e21f60b2bfba
pub unsafe fn IDirect3DRM_CreateMesh(This: *mut IDirect3DRM, mesh: *mut *mut IDirect3DRMMesh) -> HRESULT { ((*(*This).lpVtbl).CreateMesh.unwrap_unchecked())(This, mesh) } // widl C wrapper
#[inline] // gen:f0417e6ca00b
pub unsafe fn IDirect3DRM_CreateWrap(This: *mut IDirect3DRM, type_: D3DRMWRAPTYPE, reference: *mut IDirect3DRMFrame, ox: D3DVALUE, oy: D3DVALUE, oz: D3DVALUE, dx: D3DVALUE, dy: D3DVALUE, dz: D3DVALUE, ux: D3DVALUE, uy: D3DVALUE, uz: D3DVALUE, ou: D3DVALUE, ov: D3DVALUE, su: D3DVALUE, sv: D3DVALUE, wrap: *mut *mut IDirect3DRMWrap) -> HRESULT { ((*(*This).lpVtbl).CreateWrap.unwrap_unchecked())(This, type_, reference, ox, oy, oz, dx, dy, dz, ux, uy, uz, ou, ov, su, sv, wrap) } // widl C wrapper
#[inline] // gen:b13de7efb8fc
pub unsafe fn IDirect3DRM_Release(This: *mut IDirect3DRM) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:e0bd0549ffc4
pub unsafe fn IDirect3DTexture_QueryInterface(This: *mut IDirect3DTexture, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:f742819405d0
pub unsafe fn IDirect3DTexture_Release(This: *mut IDirect3DTexture) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:e00936b1c5bc
pub unsafe fn IDirect3DViewport_AddRef(This: *mut IDirect3DViewport) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:029a70e4738f
pub unsafe fn IDirect3DViewport_Clear(This: *mut IDirect3DViewport, dwCount: DWORD, lpRects: LPD3DRECT, dwFlags: DWORD) -> HRESULT { ((*(*This).lpVtbl).Clear.unwrap_unchecked())(This, dwCount, lpRects, dwFlags) } // widl C wrapper
#[inline] // gen:03f45a20bdd5
pub unsafe fn IDirect3DViewport_Release(This: *mut IDirect3DViewport) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:74b25876c90c
pub unsafe fn IDirect3DViewport_SetBackground(This: *mut IDirect3DViewport, hMat: D3DMATERIALHANDLE) -> HRESULT { ((*(*This).lpVtbl).SetBackground.unwrap_unchecked())(This, hMat) } // widl C wrapper
#[inline] // gen:cd1e9c1ec202
pub unsafe fn IDirect3DViewport_SetViewport(This: *mut IDirect3DViewport, lpData: LPD3DVIEWPORT) -> HRESULT { ((*(*This).lpVtbl).SetViewport.unwrap_unchecked())(This, lpData) } // widl C wrapper
#[inline] // gen:81bcf593926e
pub unsafe fn IDirect3D_CreateMaterial(This: *mut IDirect3D, lplpDirect3DMaterial: *mut LPDIRECT3DMATERIAL, pUnkOuter: *mut IUnknown) -> HRESULT { ((*(*This).lpVtbl).CreateMaterial.unwrap_unchecked())(This, lplpDirect3DMaterial, pUnkOuter) } // widl C wrapper
#[inline] // gen:e22a29eb8810
pub unsafe fn IDirect3D_CreateViewport(This: *mut IDirect3D, lplpD3DViewport: *mut LPDIRECT3DVIEWPORT, pUnkOuter: *mut IUnknown) -> HRESULT { ((*(*This).lpVtbl).CreateViewport.unwrap_unchecked())(This, lplpD3DViewport, pUnkOuter) } // widl C wrapper
#[inline] // gen:7266f418429e
pub unsafe fn IDirect3D_QueryInterface(This: *mut IDirect3D, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:85abf27d04f9
pub unsafe fn IDirect3D_Release(This: *mut IDirect3D) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:113b7919af32
pub unsafe fn IDirectDrawClipper_AddRef(This: *mut IDirectDrawClipper) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:b2af219ac9b8
pub unsafe fn IDirectDrawClipper_GetHWnd(This: *mut IDirectDrawClipper, arg1: *mut HWND) -> HRESULT { ((*(*This).lpVtbl).GetHWnd.unwrap_unchecked())(This, arg1) } // widl C wrapper
#[inline] // gen:964652e7259b
pub unsafe fn IDirectDrawClipper_Release(This: *mut IDirectDrawClipper) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:ebde23976a29
pub unsafe fn IDirectDrawSurface4_Release(This: *mut IDirectDrawSurface4) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:03140a6ca89c
pub unsafe fn IDirectDrawSurface_AddAttachedSurface(This: *mut IDirectDrawSurface, arg1: LPDIRECTDRAWSURFACE) -> HRESULT { ((*(*This).lpVtbl).AddAttachedSurface.unwrap_unchecked())(This, arg1) } // widl C wrapper
#[inline] // gen:b0b37b514295
pub unsafe fn IDirectDrawSurface_AddRef(This: *mut IDirectDrawSurface) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:dd5c7fd83031
pub unsafe fn IDirectDrawSurface_DeleteAttachedSurface(This: *mut IDirectDrawSurface, arg1: DWORD, arg2: LPDIRECTDRAWSURFACE) -> HRESULT { ((*(*This).lpVtbl).DeleteAttachedSurface.unwrap_unchecked())(This, arg1, arg2) } // widl C wrapper
#[inline] // gen:2749f254dfc6
pub unsafe fn IDirectDrawSurface_GetAttachedSurface(This: *mut IDirectDrawSurface, arg1: LPDDSCAPS, arg2: *mut LPDIRECTDRAWSURFACE) -> HRESULT { ((*(*This).lpVtbl).GetAttachedSurface.unwrap_unchecked())(This, arg1, arg2) } // widl C wrapper
#[inline] // gen:76b4924e8ef8
pub unsafe fn IDirectDrawSurface_GetSurfaceDesc(This: *mut IDirectDrawSurface, arg1: LPDDSURFACEDESC) -> HRESULT { ((*(*This).lpVtbl).GetSurfaceDesc.unwrap_unchecked())(This, arg1) } // widl C wrapper
#[inline] // gen:d356fcd98ae4
pub unsafe fn IDirectDrawSurface_QueryInterface(This: *mut IDirectDrawSurface, riid: *const IID, ppvObj: *mut LPVOID) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObj) } // widl C wrapper
#[inline] // gen:27675f20eea2
pub unsafe fn IDirectDrawSurface_Release(This: *mut IDirectDrawSurface) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:d5831ea1e413
pub unsafe fn IDirectDrawSurface_SetClipper(This: *mut IDirectDrawSurface, arg1: LPDIRECTDRAWCLIPPER) -> HRESULT { ((*(*This).lpVtbl).SetClipper.unwrap_unchecked())(This, arg1) } // widl C wrapper
#[inline] // gen:568f677ee1f2
pub unsafe fn IDirectDraw_AddRef(This: *mut IDirectDraw) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:c9d67c414dc1
pub unsafe fn IDirectDraw_CreateSurface(This: *mut IDirectDraw, arg1: LPDDSURFACEDESC, arg2: *mut LPDIRECTDRAWSURFACE, arg3: *mut IUnknown) -> HRESULT { ((*(*This).lpVtbl).CreateSurface.unwrap_unchecked())(This, arg1, arg2, arg3) } // widl C wrapper
#[inline] // gen:b7584acf0ad0
pub unsafe fn IDirectDraw_QueryInterface(This: *mut IDirectDraw, riid: *const IID, ppvObj: *mut LPVOID) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObj) } // widl C wrapper
#[inline] // gen:e38f8805f4c0
pub unsafe fn IDirectDraw_Release(This: *mut IDirectDraw) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:ef76cfa38f13
pub unsafe fn IDirectDraw_SetCooperativeLevel(This: *mut IDirectDraw, arg1: HWND, arg2: DWORD) -> HRESULT { ((*(*This).lpVtbl).SetCooperativeLevel.unwrap_unchecked())(This, arg1, arg2) } // widl C wrapper
#[inline] // gen:b7211a0e79d2
pub unsafe fn IDirectXFileBinary_Release(This: *mut IDirectXFileBinary) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:3d57372489c0
pub unsafe fn IDirectXFileDataReference_Release(This: *mut IDirectXFileDataReference) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:db2c7ab8de9b
pub unsafe fn IDirectXFileDataReference_Resolve(This: *mut IDirectXFileDataReference, arg1: *mut LPDIRECTXFILEDATA) -> HRESULT { ((*(*This).lpVtbl).Resolve.unwrap_unchecked())(This, arg1) } // widl C wrapper
#[inline] // gen:1564a8ab5db2
pub unsafe fn IDirectXFileData_GetData(This: *mut IDirectXFileData, arg1: LPCSTR, arg2: *mut DWORD, arg3: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).GetData.unwrap_unchecked())(This, arg1, arg2, arg3) } // widl C wrapper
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
#[inline] // gen:563b166fa38c
pub unsafe fn IDirectXFileObject_Release(This: *mut IDirectXFileObject) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:9c592e62f701
pub unsafe fn IDirectXFile_CreateEnumObject(This: *mut IDirectXFile, arg1: LPVOID, arg2: DXFILELOADOPTIONS, arg3: *mut LPDIRECTXFILEENUMOBJECT) -> HRESULT { ((*(*This).lpVtbl).CreateEnumObject.unwrap_unchecked())(This, arg1, arg2, arg3) } // widl C wrapper
#[inline] // gen:089b40e90bb3
pub unsafe fn IDirectXFile_RegisterTemplates(This: *mut IDirectXFile, arg1: LPVOID, arg2: DWORD) -> HRESULT { ((*(*This).lpVtbl).RegisterTemplates.unwrap_unchecked())(This, arg1, arg2) } // widl C wrapper
#[inline] // gen:b5f0166acbb3
pub unsafe fn IDirectXFile_Release(This: *mut IDirectXFile) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:6ad0b58c268c
pub unsafe fn IUnknown_AddRef(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:aa234a85a98a
pub unsafe fn IUnknown_Release(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
pub type REFCLSID = *const CLSID; // gen:4a91e3a9efb2
pub type REFGUID = *const GUID; // gen:4c78e76f64d6
pub type REFIID = *const IID; // gen:c79168ffaea6
pub const S_OK: HRESULT = ((0) as HRESULT); // gen:9969a2c48b97
pub use crate::{RGBA_GETALPHA, RGBA_GETBLUE, RGBA_GETGREEN, RGBA_GETRED, max};
// ==== end SDK header macros ====

// ==== port macros: the module's own C macros (generated -- `rustconv port macros`) ====
// dll/directx/wine/d3drm/d3drm_private.h:316: header-inline `d3drm_color_component` // gen:e4c8f70d36be
#[allow(dead_code)]
// msvcrt's, on every arch (sin/cos are declared above).
extern "C" {
    pub fn floor(x: f64) -> f64;
}

/// d3dtypes.h `RGBA_MAKE(r, g, b, a)`: `((a) << 24) | ((r) << 16) | ((g) << 8) | (b)`.
#[inline]
pub fn RGBA_MAKE(r: BYTE, g: BYTE, b: BYTE, a: BYTE) -> D3DCOLOR {
    ((a as D3DCOLOR) << 24) | ((r as D3DCOLOR) << 16) | ((g as D3DCOLOR) << 8) | (b as D3DCOLOR)
}

#[inline]
pub unsafe fn d3drm_color_component(c: f32) -> BYTE {
    if c <= 0.0 {
        return 0;
    }
    if c >= 1.0 {
        return 0xff;
    }
    floor((c * 255.0) as f64) as BYTE
}
// dll/directx/wine/d3drm/d3drm_private.h:41: header-inline `d3drm_matrix` // gen:f3aa26e529d9
#[allow(dead_code)]
#[inline]
pub unsafe fn d3drm_matrix(m: *mut [D3DVALUE; 4]) -> *mut d3drm_matrix {
    // C: `D3DRMMATRIX4D m` is an array PARAMETER, i.e. a pointer to its first row.
    m as *mut d3drm_matrix
}
// dll/directx/wine/d3drm/d3drm_private.h:325: header-inline `d3drm_set_color` // gen:46d45101752a
#[allow(dead_code)]
#[inline]
pub unsafe fn d3drm_set_color(color: *mut D3DCOLOR, r: f32, g: f32, b: f32, a: f32) {
    *color = RGBA_MAKE(
        d3drm_color_component(r),
        d3drm_color_component(g),
        d3drm_color_component(b),
        d3drm_color_component(a),
    );
}
// ==== end port macros ====
