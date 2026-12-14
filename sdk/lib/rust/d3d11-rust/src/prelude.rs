//! d3d11-rust prelude — the single import surface the translated modules use.
//! Bridges the bindgen `types` island and the translated C. Anything bindgen leaves out
//! (CRT, inlines, sibling-C externs, hand-transcribed consts) is declared here ONCE.
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

pub use crate::types::*;
pub use core::ffi::{c_char, c_int, c_long, c_short, c_uchar, c_uint, c_ushort, c_void};
// C's `size_t`: bindgen spells it `usize` inline, so no island carries the name the C uses.
pub type size_t = usize;
// <assert.h> assert(e), live (no NDEBUG): win32macros-rust's, which reaches the CRT's _assert.
// A `macro_rules!` here, not a `pub use`: lib.rs's `#[macro_use] mod prelude` gives it TEXTUAL
// scope in every module, which beats core's prelude `assert!`; a glob-imported macro cannot
// shadow that one, and rustc calls it ambiguous (E0659) at every call site.
macro_rules! assert {
    ($($t:tt)*) => { ::win32macros_rust::assert!($($t)*) };
}
// wine/wined3d.h's static inline helpers (sdk/lib/rust/wined3d-h), shared with d3dwine/ddraw:
// the integer ones by name, the struct-bound ones expanded here against this crate's island.
pub use wined3d_h::{wined3d_bit_scan, wined3d_bound_range, wined3d_log2i};
wined3d_h::wined3d_inlines!();
// wine/rbtree.h (sdk/lib/rust/winerbtree-rust), expanded against this island's rb_entry/rb_tree.
winerbtree_rust::wine_rb_inlines!();
pub use winerbtree_rust::{RB_ENTRY_VALUE, WINE_RB_ENTRY_VALUE};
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

// The island re-exports the base NT identity: pub use ntdll_sys::nt::*;

// ==== port macros: SDK header macros, lowered from the preprocessor's own expansion (generated -- re-run `rustconv port macros`) ====
#[macro_export] macro_rules! D3D11_DECODE_FILTER_REDUCTION { ($p0:expr $(,)?) => { (((::win32macros_rust::c_arith::c_and((::win32macros_rust::c_arith::c_shr($p0, 7i32)), 0x3i32))) as D3D11_FILTER_REDUCTION_TYPE) }; } // gen:d81ea3cca519
#[macro_export] macro_rules! D3D11_DECODE_IS_ANISOTROPIC_FILTER { ($p0:expr $(,)?) => { ((((((((((((((((::win32macros_rust::c_arith::c_and($p0, 0x40i32))) as isize) != 0) && (((((D3D11_FILTER_TYPE_LINEAR == (((::win32macros_rust::c_arith::c_and((::win32macros_rust::c_arith::c_shr($p0, 4i32)), 0x3i32))) as D3D11_FILTER_TYPE)) as c_int)) as isize) != 0)) as c_int)) as isize) != 0) && (((((D3D11_FILTER_TYPE_LINEAR == (((::win32macros_rust::c_arith::c_and((::win32macros_rust::c_arith::c_shr($p0, 2i32)), 0x3i32))) as D3D11_FILTER_TYPE)) as c_int)) as isize) != 0)) as c_int)) as isize) != 0) && (((((D3D11_FILTER_TYPE_LINEAR == (((::win32macros_rust::c_arith::c_and((::win32macros_rust::c_arith::c_shr($p0, 0i32)), 0x3i32))) as D3D11_FILTER_TYPE)) as c_int)) as isize) != 0)) as c_int) }; } // gen:18c395593b60
#[macro_export] macro_rules! D3D11_DECODE_IS_COMPARISON_FILTER { ($p0:expr $(,)?) => { (((((::win32macros_rust::c_arith::c_and((::win32macros_rust::c_arith::c_shr($p0, 7i32)), 0x3i32))) as D3D11_FILTER_REDUCTION_TYPE) == D3D11_FILTER_REDUCTION_TYPE_COMPARISON) as c_int) }; } // gen:297f2403cf81
#[macro_export] macro_rules! D3D11_DECODE_MAG_FILTER { ($p0:expr $(,)?) => { (((::win32macros_rust::c_arith::c_and((::win32macros_rust::c_arith::c_shr($p0, 2i32)), 0x3i32))) as D3D11_FILTER_TYPE) }; } // gen:b2c4e378fe31
#[macro_export] macro_rules! D3D11_DECODE_MIN_FILTER { ($p0:expr $(,)?) => { (((::win32macros_rust::c_arith::c_and((::win32macros_rust::c_arith::c_shr($p0, 4i32)), 0x3i32))) as D3D11_FILTER_TYPE) }; } // gen:5f9ee1ecf949
#[macro_export] macro_rules! D3D11_DECODE_MIP_FILTER { ($p0:expr $(,)?) => { (((::win32macros_rust::c_arith::c_and((::win32macros_rust::c_arith::c_shr($p0, 0i32)), 0x3i32))) as D3D11_FILTER_TYPE) }; } // gen:e7d02709ebd9
#[macro_export] macro_rules! max { ($p0:expr, $p1:expr $(,)?) => { (if ((($p0 > $p1) as c_int)) as isize != 0 { $p0 } else { $p1 }) }; } // gen:29bb71d79dfd
#[macro_export] macro_rules! min { ($p0:expr, $p1:expr $(,)?) => { (if ((($p0 < $p1) as c_int)) as isize != 0 { $p0 } else { $p1 }) }; } // gen:fb1d8a90940a
pub const DXGI_ERROR_INVALID_CALL: HRESULT = ((0x887A0001u32) as HRESULT); // gen:3976d970a209
pub const DXGI_ERROR_MORE_DATA: HRESULT = ((0x887A0003u32) as HRESULT); // gen:ef9c6aa7e26d
pub const DXGI_ERROR_NOT_FOUND: HRESULT = ((0x887A0002u32) as HRESULT); // gen:381029005440
pub const E_FAIL: HRESULT = ((0x80004005u32) as HRESULT); // gen:1275c1cb9e8d
pub const E_INVALIDARG: HRESULT = ((0x80070057u32) as HRESULT); // gen:cd8a52171603
pub const E_NOINTERFACE: HRESULT = ((0x80004002u32) as HRESULT); // gen:80daa5b2ffa6
pub const E_NOTIMPL: HRESULT = ((0x80004001u32) as HRESULT); // gen:cbf314acc21c
pub const E_OUTOFMEMORY: HRESULT = ((0x8007000Eu32) as HRESULT); // gen:98bee37aa995
pub const E_UNEXPECTED: HRESULT = ((0x8000FFFFu32) as HRESULT); // gen:c1fe647c5e73
#[inline] // gen:f2b07c20b01d
pub unsafe fn ID3D10BlendState1_AddRef(This: *mut ID3D10BlendState1) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:8014fcd28e44
pub unsafe fn ID3D10BlendState_AddRef(This: *mut ID3D10BlendState) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:aed64aaf95f4
pub unsafe fn ID3D10Buffer_AddRef(This: *mut ID3D10Buffer) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:42bdb4a261a3
pub unsafe fn ID3D10DepthStencilState_AddRef(This: *mut ID3D10DepthStencilState) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:eccf27645b07
pub unsafe fn ID3D10DepthStencilView_AddRef(This: *mut ID3D10DepthStencilView) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:82540caf494b
pub unsafe fn ID3D10GeometryShader_AddRef(This: *mut ID3D10GeometryShader) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:fbbddf99c499
pub unsafe fn ID3D10InputLayout_AddRef(This: *mut ID3D10InputLayout) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:2c9257eed1b4
pub unsafe fn ID3D10PixelShader_AddRef(This: *mut ID3D10PixelShader) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:745a7a44b6bc
pub unsafe fn ID3D10Predicate_AddRef(This: *mut ID3D10Predicate) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:a2f8e80234ee
pub unsafe fn ID3D10Query_AddRef(This: *mut ID3D10Query) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:d22409e59a0c
pub unsafe fn ID3D10Query_Release(This: *mut ID3D10Query) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:98b6d6f331d3
pub unsafe fn ID3D10RasterizerState_AddRef(This: *mut ID3D10RasterizerState) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:fe3510aa8a22
pub unsafe fn ID3D10RenderTargetView_AddRef(This: *mut ID3D10RenderTargetView) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:7291d8a8cd0c
pub unsafe fn ID3D10Resource_GetType(This: *mut ID3D10Resource, rType: *mut D3D10_RESOURCE_DIMENSION) { ((*(*This).lpVtbl).GetType.unwrap_unchecked())(This, rType) } // widl C wrapper
#[inline] // gen:bc5ac7623686
pub unsafe fn ID3D10Resource_QueryInterface(This: *mut ID3D10Resource, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:0f61c20d3e21
pub unsafe fn ID3D10SamplerState_AddRef(This: *mut ID3D10SamplerState) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:dda9a0e0bbf2
pub unsafe fn ID3D10ShaderResourceView1_AddRef(This: *mut ID3D10ShaderResourceView1) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:8f182b86642a
pub unsafe fn ID3D10ShaderResourceView_AddRef(This: *mut ID3D10ShaderResourceView) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:268cb459bd94
pub unsafe fn ID3D10VertexShader_AddRef(This: *mut ID3D10VertexShader) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:9dc2bb5379be
pub unsafe fn ID3D11BlendState1_AddRef(This: *mut ID3D11BlendState1) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:cbea4323da28
pub unsafe fn ID3D11BlendState_AddRef(This: *mut ID3D11BlendState) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:f0e38b00d3fc
pub unsafe fn ID3D11BlendState_Release(This: *mut ID3D11BlendState) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:89c0e557db89
pub unsafe fn ID3D11Buffer_AddRef(This: *mut ID3D11Buffer) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:15028e30e80a
pub unsafe fn ID3D11Buffer_GetDesc(This: *mut ID3D11Buffer, pDesc: *mut D3D11_BUFFER_DESC) { ((*(*This).lpVtbl).GetDesc.unwrap_unchecked())(This, pDesc) } // widl C wrapper
#[inline] // gen:4f0491d30590
pub unsafe fn ID3D11Buffer_Release(This: *mut ID3D11Buffer) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:2c7188dffec9
pub unsafe fn ID3D11ClassLinkage_AddRef(This: *mut ID3D11ClassLinkage) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:8a06af6048d6
pub unsafe fn ID3D11CommandList_AddRef(This: *mut ID3D11CommandList) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:37703b53a2de
pub unsafe fn ID3D11CommandList_Release(This: *mut ID3D11CommandList) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:3ea25d8ad560
pub unsafe fn ID3D11ComputeShader_AddRef(This: *mut ID3D11ComputeShader) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:a8f6dc833d9b
pub unsafe fn ID3D11DepthStencilState_AddRef(This: *mut ID3D11DepthStencilState) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:bdf52f69deff
pub unsafe fn ID3D11DepthStencilState_Release(This: *mut ID3D11DepthStencilState) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:4a222a82aed9
pub unsafe fn ID3D11DepthStencilView_AddRef(This: *mut ID3D11DepthStencilView) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:d29c6150b8ce
pub unsafe fn ID3D11Device2_AddRef(This: *mut ID3D11Device2) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:8bfc38934bfb
pub unsafe fn ID3D11Device2_QueryInterface(This: *mut ID3D11Device2, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:e674b5c195d1
pub unsafe fn ID3D11Device2_Release(This: *mut ID3D11Device2) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:b72cbc49a1ea
pub unsafe fn ID3D11Device5_AddRef(This: *mut ID3D11Device5) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:3819110ac953
pub unsafe fn ID3D11Device5_QueryInterface(This: *mut ID3D11Device5, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:0418ed5bd849
pub unsafe fn ID3D11Device5_Release(This: *mut ID3D11Device5) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:9df4d2540fad
pub unsafe fn ID3D11DeviceContext1_AddRef(This: *mut ID3D11DeviceContext1) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:d38a1e4cf6d1
pub unsafe fn ID3D11DeviceContext1_Release(This: *mut ID3D11DeviceContext1) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:d40c412f8b03
pub unsafe fn ID3D11DeviceContext4_AddRef(This: *mut ID3D11DeviceContext4) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:31e341131b95
pub unsafe fn ID3D11DeviceContext4_Release(This: *mut ID3D11DeviceContext4) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:8af44fbe8765
pub unsafe fn ID3D11DeviceContext_AddRef(This: *mut ID3D11DeviceContext) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:780156956a99
pub unsafe fn ID3D11DeviceContext_Release(This: *mut ID3D11DeviceContext) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:b9a46bfbe30a
pub unsafe fn ID3D11Device_AddRef(This: *mut ID3D11Device) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:2ecf9858ba8b
pub unsafe fn ID3D11Device_GetFeatureLevel(This: *mut ID3D11Device) -> D3D_FEATURE_LEVEL { ((*(*This).lpVtbl).GetFeatureLevel.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:af52063ebccf
pub unsafe fn ID3D11Device_GetImmediateContext(This: *mut ID3D11Device, ppImmediateContext: *mut *mut ID3D11DeviceContext) { ((*(*This).lpVtbl).GetImmediateContext.unwrap_unchecked())(This, ppImmediateContext) } // widl C wrapper
#[inline] // gen:ae2922630bdd
pub unsafe fn ID3D11Device_QueryInterface(This: *mut ID3D11Device, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:01d2f2d9e360
pub unsafe fn ID3D11Device_Release(This: *mut ID3D11Device) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:6e8bad5e0cc1
pub unsafe fn ID3D11DomainShader_AddRef(This: *mut ID3D11DomainShader) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:e35561d5cdb9
pub unsafe fn ID3D11GeometryShader_AddRef(This: *mut ID3D11GeometryShader) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:84a2f49c2196
pub unsafe fn ID3D11HullShader_AddRef(This: *mut ID3D11HullShader) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:6b3c0aac79da
pub unsafe fn ID3D11InputLayout_AddRef(This: *mut ID3D11InputLayout) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:ac2219a29995
pub unsafe fn ID3D11PixelShader_AddRef(This: *mut ID3D11PixelShader) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:c5d470d59a11
pub unsafe fn ID3D11Predicate_AddRef(This: *mut ID3D11Predicate) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:4983e2bdb1e2
pub unsafe fn ID3D11Query_AddRef(This: *mut ID3D11Query) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:8a044b078e20
pub unsafe fn ID3D11Query_Release(This: *mut ID3D11Query) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:0e91ae9393f7
pub unsafe fn ID3D11RasterizerState1_AddRef(This: *mut ID3D11RasterizerState1) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:f930a4eb1e1f
pub unsafe fn ID3D11RasterizerState2_AddRef(This: *mut ID3D11RasterizerState2) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:f127a1c3de5f
pub unsafe fn ID3D11RasterizerState_AddRef(This: *mut ID3D11RasterizerState) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:ce79c657858b
pub unsafe fn ID3D11RenderTargetView_AddRef(This: *mut ID3D11RenderTargetView) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:1bc98eebb667
pub unsafe fn ID3D11Resource_AddRef(This: *mut ID3D11Resource) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:4609ef963d4e
pub unsafe fn ID3D11Resource_GetType(This: *mut ID3D11Resource, pResourceDimension: *mut D3D11_RESOURCE_DIMENSION) { ((*(*This).lpVtbl).GetType.unwrap_unchecked())(This, pResourceDimension) } // widl C wrapper
#[inline] // gen:4f705c4e48c5
pub unsafe fn ID3D11Resource_QueryInterface(This: *mut ID3D11Resource, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:b71f68ff1a40
pub unsafe fn ID3D11Resource_Release(This: *mut ID3D11Resource) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:2f86a0bf716c
pub unsafe fn ID3D11SamplerState_AddRef(This: *mut ID3D11SamplerState) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:c8da3602ff69
pub unsafe fn ID3D11ShaderResourceView_AddRef(This: *mut ID3D11ShaderResourceView) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:ec8e1695b2c5
pub unsafe fn ID3D11Texture1D_GetDesc(This: *mut ID3D11Texture1D, pDesc: *mut D3D11_TEXTURE1D_DESC) { ((*(*This).lpVtbl).GetDesc.unwrap_unchecked())(This, pDesc) } // widl C wrapper
#[inline] // gen:b5b169290dc1
pub unsafe fn ID3D11Texture1D_Release(This: *mut ID3D11Texture1D) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:c898d8a2d12f
pub unsafe fn ID3D11Texture2D_GetDesc(This: *mut ID3D11Texture2D, pDesc: *mut D3D11_TEXTURE2D_DESC) { ((*(*This).lpVtbl).GetDesc.unwrap_unchecked())(This, pDesc) } // widl C wrapper
#[inline] // gen:07e9953bb17f
pub unsafe fn ID3D11Texture2D_Release(This: *mut ID3D11Texture2D) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:0893e59b197d
pub unsafe fn ID3D11Texture3D_GetDesc(This: *mut ID3D11Texture3D, pDesc: *mut D3D11_TEXTURE3D_DESC) { ((*(*This).lpVtbl).GetDesc.unwrap_unchecked())(This, pDesc) } // widl C wrapper
#[inline] // gen:8de6f73cebff
pub unsafe fn ID3D11Texture3D_Release(This: *mut ID3D11Texture3D) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:467afd2e15ba
pub unsafe fn ID3D11UnorderedAccessView_AddRef(This: *mut ID3D11UnorderedAccessView) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:3a505c33ce2c
pub unsafe fn ID3D11VertexShader_AddRef(This: *mut ID3D11VertexShader) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:6a6a2a3fd5f2
pub unsafe fn ID3D11VideoDecoderOutputView_AddRef(This: *mut ID3D11VideoDecoderOutputView) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:4a32d1edf0ff
pub unsafe fn ID3D11VideoDecoder_AddRef(This: *mut ID3D11VideoDecoder) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:b1bcfc2dc5d7
pub unsafe fn ID3D11View_GetResource(This: *mut ID3D11View, ppResource: *mut *mut ID3D11Resource) { ((*(*This).lpVtbl).GetResource.unwrap_unchecked())(This, ppResource) } // widl C wrapper
#[inline] // gen:b9ca538f3218
pub unsafe fn ID3DDeviceContextState_AddRef(This: *mut ID3DDeviceContextState) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:952057ccc631
pub unsafe fn ID3DDeviceContextState_Release(This: *mut ID3DDeviceContextState) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:24220e76662d
pub unsafe fn IDXGIAdapter_AddRef(This: *mut IDXGIAdapter) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:2145caed9fc2
pub unsafe fn IDXGIAdapter_GetParent(This: *mut IDXGIAdapter, riid: *const IID, parent: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).GetParent.unwrap_unchecked())(This, riid, parent) } // widl C wrapper
#[inline] // gen:e784689342ca
pub unsafe fn IDXGIAdapter_Release(This: *mut IDXGIAdapter) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:3d741db7552c
pub unsafe fn IDXGIDevice_GetAdapter(This: *mut IDXGIDevice, adapter: *mut *mut IDXGIAdapter) -> HRESULT { ((*(*This).lpVtbl).GetAdapter.unwrap_unchecked())(This, adapter) } // widl C wrapper
#[inline] // gen:382470a9d2c5
pub unsafe fn IDXGIDevice_GetPrivateData(This: *mut IDXGIDevice, guid: *const GUID, data_size: *mut UINT, data: *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).GetPrivateData.unwrap_unchecked())(This, guid, data_size, data) } // widl C wrapper
#[inline] // gen:8950a80ebe44
pub unsafe fn IDXGIDevice_Release(This: *mut IDXGIDevice) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:ac7a2aa07c2c
pub unsafe fn IDXGIDevice_SetPrivateData(This: *mut IDXGIDevice, guid: *const GUID, data_size: UINT, data: *const ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).SetPrivateData.unwrap_unchecked())(This, guid, data_size, data) } // widl C wrapper
#[inline] // gen:7cfc01815f8d
pub unsafe fn IDXGIDevice_SetPrivateDataInterface(This: *mut IDXGIDevice, guid: *const GUID, object: *const IUnknown) -> HRESULT { ((*(*This).lpVtbl).SetPrivateDataInterface.unwrap_unchecked())(This, guid, object) } // widl C wrapper
#[inline] // gen:5ef6e71ac03d
pub unsafe fn IDXGIFactory_CreateSoftwareAdapter(This: *mut IDXGIFactory, swrast: HMODULE, adapter: *mut *mut IDXGIAdapter) -> HRESULT { ((*(*This).lpVtbl).CreateSoftwareAdapter.unwrap_unchecked())(This, swrast, adapter) } // widl C wrapper
#[inline] // gen:b61c63336b85
pub unsafe fn IDXGIFactory_CreateSwapChain(This: *mut IDXGIFactory, device: *mut IUnknown, desc: *mut DXGI_SWAP_CHAIN_DESC, swapchain: *mut *mut IDXGISwapChain) -> HRESULT { ((*(*This).lpVtbl).CreateSwapChain.unwrap_unchecked())(This, device, desc, swapchain) } // widl C wrapper
#[inline] // gen:31df9c6e44b8
pub unsafe fn IDXGIFactory_EnumAdapters(This: *mut IDXGIFactory, adapter_idx: UINT, adapter: *mut *mut IDXGIAdapter) -> HRESULT { ((*(*This).lpVtbl).EnumAdapters.unwrap_unchecked())(This, adapter_idx, adapter) } // widl C wrapper
#[inline] // gen:c9bb01646f3f
pub unsafe fn IDXGIFactory_Release(This: *mut IDXGIFactory) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:f7a5c3311a0f
pub unsafe fn IDXGIResource_GetPrivateData(This: *mut IDXGIResource, guid: *const GUID, data_size: *mut UINT, data: *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).GetPrivateData.unwrap_unchecked())(This, guid, data_size, data) } // widl C wrapper
#[inline] // gen:20434965ca3c
pub unsafe fn IDXGIResource_Release(This: *mut IDXGIResource) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:a0adad667390
pub unsafe fn IDXGIResource_SetPrivateData(This: *mut IDXGIResource, guid: *const GUID, data_size: UINT, data: *const ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).SetPrivateData.unwrap_unchecked())(This, guid, data_size, data) } // widl C wrapper
#[inline] // gen:3e928ee04b31
pub unsafe fn IDXGIResource_SetPrivateDataInterface(This: *mut IDXGIResource, guid: *const GUID, object: *const IUnknown) -> HRESULT { ((*(*This).lpVtbl).SetPrivateDataInterface.unwrap_unchecked())(This, guid, object) } // widl C wrapper
#[inline] // gen:6ad0b58c268c
pub unsafe fn IUnknown_AddRef(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:38acc17a31e7
pub unsafe fn IUnknown_QueryInterface(This: *mut IUnknown, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:aa234a85a98a
pub unsafe fn IUnknown_Release(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:7e37ede18acd
pub unsafe fn IWineDXGIDevice_Release(This: *mut IWineDXGIDevice) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:18e77ebe3144
pub unsafe fn IWineDXGIDevice_create_resource(This: *mut IWineDXGIDevice, wined3d_resource: *mut wined3d_resource, usage: DXGI_USAGE, shared_resource: *const DXGI_SHARED_RESOURCE, outer: *mut IUnknown, needs_surface: BOOL, resource: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).create_resource.unwrap_unchecked())(This, wined3d_resource, usage, shared_resource, outer, needs_surface, resource) } // widl C wrapper
pub type REFGUID = *const GUID; // gen:4c78e76f64d6
pub type REFIID = *const IID; // gen:c79168ffaea6
pub const S_FALSE: HRESULT = ((1) as HRESULT); // gen:b1b8213e7dac
pub const S_OK: HRESULT = ((0) as HRESULT); // gen:9969a2c48b97
pub const WINED3DERR_INVALIDCALL: HRESULT = (((((((1) as c_uint) << 31) | (((0x876) as c_uint) << 16)) | ((2156) as c_uint))) as HRESULT); // gen:71d0f13a48b5
pub const WINED3DERR_NOTAVAILABLE: HRESULT = (((((((1) as c_uint) << 31) | (((0x876) as c_uint) << 16)) | ((2154) as c_uint))) as HRESULT); // gen:1ecf2da0a957
pub const WINED3DOK_NOMIPGEN: HRESULT = (((((((0) as c_uint) << 31) | (((0x876) as c_uint) << 16)) | ((2159) as c_uint))) as HRESULT); // gen:6960a27191f9
pub const WINED3D_OK: HRESULT = ((0) as HRESULT); // gen:7d6ca58d383b
pub type wine_rb_entry = rb_entry; // gen:50fa556f323c
pub use crate::{D3D11_DECODE_FILTER_REDUCTION, D3D11_DECODE_IS_ANISOTROPIC_FILTER, D3D11_DECODE_IS_COMPARISON_FILTER, D3D11_DECODE_MAG_FILTER, D3D11_DECODE_MIN_FILTER, D3D11_DECODE_MIP_FILTER, max, min};
// ==== end SDK header macros ====

// hand-edited, so kept out of the generated block below (generated_items.py); delete to regenerate
// dll/directx/wine/d3d11/d3d11_private.h:609: header-inline `impl_from_ID3D11Device`
// (wine-11.23: the device's primary interface is ID3D11Device5; hand-ported, the buy is $0.)
#[allow(dead_code)]
#[inline]
pub unsafe fn impl_from_ID3D11Device(iface: *mut ID3D11Device) -> *mut d3d_device {
    CONTAINING_RECORD!(iface as *mut ID3D11Device5, d3d_device, ID3D11Device5_iface)
}
// hand-edited, so kept out of the generated block below (generated_items.py); delete to regenerate
// dll/directx/wine/d3d11/d3d11_private.h:86: header-inline `wined3d_bind_flags_from_d3d11`
// (wine-11.23 adds D3D11_BIND_DECODER to the pass-through mask; hand-ported.)
#[allow(dead_code)]
#[inline]
pub unsafe fn wined3d_bind_flags_from_d3d11(bind_flags: UINT, misc_flags: UINT) -> c_uint {
    let mut wined3d_flags: c_uint = bind_flags
        & (D3D11_BIND_VERTEX_BUFFER
            | D3D11_BIND_INDEX_BUFFER
            | D3D11_BIND_CONSTANT_BUFFER
            | D3D11_BIND_SHADER_RESOURCE
            | D3D11_BIND_STREAM_OUTPUT
            | D3D11_BIND_RENDER_TARGET
            | D3D11_BIND_DEPTH_STENCIL
            | D3D11_BIND_DECODER
            | D3D11_BIND_UNORDERED_ACCESS);

    if misc_flags & D3D11_RESOURCE_MISC_DRAWINDIRECT_ARGS != 0 {
        wined3d_flags |= WINED3D_BIND_INDIRECT_BUFFER;
    }

    wined3d_flags
}

// ==== port macros: the module's own C macros (generated -- `rustconv port macros`) ====
// dll/directx/wine/d3d11/d3d11_private.h:104: header-inline `d3d11_bind_flags_from_wined3d` // gen:e6891392a3e8
#[allow(dead_code)]
#[inline]
pub unsafe fn d3d11_bind_flags_from_wined3d(bind_flags: c_uint) -> UINT {
    bind_flags & (WINED3D_BIND_VERTEX_BUFFER
        | WINED3D_BIND_INDEX_BUFFER
        | WINED3D_BIND_CONSTANT_BUFFER
        | WINED3D_BIND_SHADER_RESOURCE
        | WINED3D_BIND_STREAM_OUTPUT
        | WINED3D_BIND_RENDER_TARGET
        | WINED3D_BIND_DEPTH_STENCIL
        | WINED3D_BIND_UNORDERED_ACCESS)
}
// dll/directx/wine/d3d11/d3d11_private.h:619: header-inline `impl_from_ID3D10Device` // gen:2601eaa6e362
#[allow(dead_code)]
#[inline]
pub unsafe fn impl_from_ID3D10Device(iface: *mut ID3D10Device1) -> *mut d3d_device {
    CONTAINING_RECORD!(iface, d3d_device, ID3D10Device1_iface)
}
// dll/directx/wine/d3d11/d3d11_private.h:435: header-inline `impl_from_ID3D11BlendState1` // gen:11fa9255492e
#[allow(dead_code)]
#[inline]
pub unsafe fn impl_from_ID3D11BlendState1(iface: *mut ID3D11BlendState1) -> *mut d3d_blend_state {
    CONTAINING_RECORD!(iface, d3d_blend_state, ID3D11BlendState1_iface)
}
// dll/directx/wine/d3d11/d3d11_private.h:459: header-inline `impl_from_ID3D11DepthStencilState` // gen:4e4a13776dce
#[allow(dead_code)]
#[inline]
pub unsafe fn impl_from_ID3D11DepthStencilState(
    iface: *mut ID3D11DepthStencilState,
) -> *mut d3d_depthstencil_state {
    CONTAINING_RECORD!(iface, d3d_depthstencil_state, ID3D11DepthStencilState_iface)
}
// dll/directx/wine/d3d11/d3d11_private.h:614: header-inline `impl_from_ID3D11Device5` // gen:31b649f591ad
#[allow(dead_code)]
#[inline]
pub unsafe fn impl_from_ID3D11Device5(iface: *mut ID3D11Device5) -> *mut d3d_device {
    CONTAINING_RECORD!(iface, d3d_device, ID3D11Device5_iface)
}
// dll/directx/wine/d3d11/d3d11_private.h:148: header-inline `impl_from_ID3D11Texture2D` // gen:99ef0ca13bd2
#[allow(dead_code)]
#[inline]
pub unsafe fn impl_from_ID3D11Texture2D(iface: *mut ID3D11Texture2D) -> *mut d3d_texture2d {
    CONTAINING_RECORD!(iface, d3d_texture2d, ID3D11Texture2D_iface)
}
// ==== end port macros ====

// ==== port resolve: tree consensus (generated -- re-run `rustconv port resolve`) ====
pub const D3D10_BIND_CONSTANT_BUFFER: D3D10_BIND_FLAG = D3D10_BIND_FLAG_D3D10_BIND_CONSTANT_BUFFER; // island enum // gen:c7a9241b9299
pub const D3D10_BIND_DEPTH_STENCIL: D3D10_BIND_FLAG = D3D10_BIND_FLAG_D3D10_BIND_DEPTH_STENCIL; // island enum // gen:418d95a16c90
pub const D3D10_BIND_INDEX_BUFFER: D3D10_BIND_FLAG = D3D10_BIND_FLAG_D3D10_BIND_INDEX_BUFFER; // island enum // gen:a5060edb7085
pub const D3D10_BIND_RENDER_TARGET: D3D10_BIND_FLAG = D3D10_BIND_FLAG_D3D10_BIND_RENDER_TARGET; // island enum // gen:7b955c60bf06
pub const D3D10_BIND_SHADER_RESOURCE: D3D10_BIND_FLAG = D3D10_BIND_FLAG_D3D10_BIND_SHADER_RESOURCE; // island enum // gen:eb8d91e28fce
pub const D3D10_BIND_STREAM_OUTPUT: D3D10_BIND_FLAG = D3D10_BIND_FLAG_D3D10_BIND_STREAM_OUTPUT; // island enum // gen:bdb2b6a38f0e
pub const D3D10_BIND_VERTEX_BUFFER: D3D10_BIND_FLAG = D3D10_BIND_FLAG_D3D10_BIND_VERTEX_BUFFER; // island enum // gen:a7186e4bdf55
pub const D3D10_CPU_ACCESS_READ: D3D10_CPU_ACCESS_FLAG = D3D10_CPU_ACCESS_FLAG_D3D10_CPU_ACCESS_READ; // island enum // gen:f5110fd2053b
pub const D3D10_CPU_ACCESS_WRITE: D3D10_CPU_ACCESS_FLAG = D3D10_CPU_ACCESS_FLAG_D3D10_CPU_ACCESS_WRITE; // island enum // gen:b4f51a4f3af7
pub const D3D10_PRIMITIVE_TOPOLOGY_LINELIST: D3D_PRIMITIVE_TOPOLOGY = D3D_PRIMITIVE_TOPOLOGY_D3D10_PRIMITIVE_TOPOLOGY_LINELIST; // island enum // gen:619dae5dfab3
pub const D3D10_PRIMITIVE_TOPOLOGY_LINELIST_ADJ: D3D_PRIMITIVE_TOPOLOGY = D3D_PRIMITIVE_TOPOLOGY_D3D10_PRIMITIVE_TOPOLOGY_LINELIST_ADJ; // island enum // gen:30926acfe6c8
pub const D3D10_PRIMITIVE_TOPOLOGY_LINESTRIP: D3D_PRIMITIVE_TOPOLOGY = D3D_PRIMITIVE_TOPOLOGY_D3D10_PRIMITIVE_TOPOLOGY_LINESTRIP; // island enum // gen:a090021f51c0
pub const D3D10_PRIMITIVE_TOPOLOGY_LINESTRIP_ADJ: D3D_PRIMITIVE_TOPOLOGY = D3D_PRIMITIVE_TOPOLOGY_D3D10_PRIMITIVE_TOPOLOGY_LINESTRIP_ADJ; // island enum // gen:5b02102899b7
pub const D3D10_PRIMITIVE_TOPOLOGY_POINTLIST: D3D_PRIMITIVE_TOPOLOGY = D3D_PRIMITIVE_TOPOLOGY_D3D10_PRIMITIVE_TOPOLOGY_POINTLIST; // island enum // gen:8781b657c2b1
pub const D3D10_PRIMITIVE_TOPOLOGY_TRIANGLELIST: D3D_PRIMITIVE_TOPOLOGY = D3D_PRIMITIVE_TOPOLOGY_D3D10_PRIMITIVE_TOPOLOGY_TRIANGLELIST; // island enum // gen:8e3472cd740e
pub const D3D10_PRIMITIVE_TOPOLOGY_TRIANGLELIST_ADJ: D3D_PRIMITIVE_TOPOLOGY = D3D_PRIMITIVE_TOPOLOGY_D3D10_PRIMITIVE_TOPOLOGY_TRIANGLELIST_ADJ; // island enum // gen:818a21eecc50
pub const D3D10_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP: D3D_PRIMITIVE_TOPOLOGY = D3D_PRIMITIVE_TOPOLOGY_D3D10_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP; // island enum // gen:a14598d1ad93
pub const D3D10_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP_ADJ: D3D_PRIMITIVE_TOPOLOGY = D3D_PRIMITIVE_TOPOLOGY_D3D10_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP_ADJ; // island enum // gen:f580f4dbdc79
pub const D3D10_PRIMITIVE_TOPOLOGY_UNDEFINED: D3D_PRIMITIVE_TOPOLOGY = D3D_PRIMITIVE_TOPOLOGY_D3D10_PRIMITIVE_TOPOLOGY_UNDEFINED; // island enum // gen:7dc3b90e68f9
pub const D3D10_RESOURCE_DIMENSION_BUFFER: D3D10_RESOURCE_DIMENSION = D3D10_RESOURCE_DIMENSION_D3D10_RESOURCE_DIMENSION_BUFFER; // island enum // gen:1ad555c2303a
pub const D3D10_RESOURCE_DIMENSION_TEXTURE1D: D3D10_RESOURCE_DIMENSION = D3D10_RESOURCE_DIMENSION_D3D10_RESOURCE_DIMENSION_TEXTURE1D; // island enum // gen:80c56286d695
pub const D3D10_RESOURCE_DIMENSION_TEXTURE2D: D3D10_RESOURCE_DIMENSION = D3D10_RESOURCE_DIMENSION_D3D10_RESOURCE_DIMENSION_TEXTURE2D; // island enum // gen:1aa282802f35
pub const D3D10_RESOURCE_DIMENSION_TEXTURE3D: D3D10_RESOURCE_DIMENSION = D3D10_RESOURCE_DIMENSION_D3D10_RESOURCE_DIMENSION_TEXTURE3D; // island enum // gen:d97dd5265e12
pub const D3D10_RESOURCE_DIMENSION_UNKNOWN: D3D10_RESOURCE_DIMENSION = D3D10_RESOURCE_DIMENSION_D3D10_RESOURCE_DIMENSION_UNKNOWN; // island enum // gen:d1108c38c0a6
pub const D3D10_RESOURCE_MISC_GDI_COMPATIBLE: D3D10_RESOURCE_MISC_FLAG = D3D10_RESOURCE_MISC_FLAG_D3D10_RESOURCE_MISC_GDI_COMPATIBLE; // island enum // gen:6df82fcc83c0
pub const D3D10_RESOURCE_MISC_GENERATE_MIPS: D3D10_RESOURCE_MISC_FLAG = D3D10_RESOURCE_MISC_FLAG_D3D10_RESOURCE_MISC_GENERATE_MIPS; // island enum // gen:d642baf57538
pub const D3D10_RESOURCE_MISC_SHARED: D3D10_RESOURCE_MISC_FLAG = D3D10_RESOURCE_MISC_FLAG_D3D10_RESOURCE_MISC_SHARED; // island enum // gen:6295b027e2e0
pub const D3D10_RESOURCE_MISC_SHARED_KEYEDMUTEX: D3D10_RESOURCE_MISC_FLAG = D3D10_RESOURCE_MISC_FLAG_D3D10_RESOURCE_MISC_SHARED_KEYEDMUTEX; // island enum // gen:98bc8e9b6f5b
pub const D3D10_RESOURCE_MISC_TEXTURECUBE: D3D10_RESOURCE_MISC_FLAG = D3D10_RESOURCE_MISC_FLAG_D3D10_RESOURCE_MISC_TEXTURECUBE; // island enum // gen:0f02b89564d3
pub const D3D10_USAGE_DEFAULT: D3D10_USAGE = D3D10_USAGE_D3D10_USAGE_DEFAULT; // island enum // gen:e8ba38717b14
pub const D3D10_USAGE_DYNAMIC: D3D10_USAGE = D3D10_USAGE_D3D10_USAGE_DYNAMIC; // island enum // gen:b508c5d99e48
pub const D3D10_USAGE_IMMUTABLE: D3D10_USAGE = D3D10_USAGE_D3D10_USAGE_IMMUTABLE; // island enum // gen:94cfa21d084a
pub const D3D10_USAGE_STAGING: D3D10_USAGE = D3D10_USAGE_D3D10_USAGE_STAGING; // island enum // gen:57069378a62f
pub const D3D11_ASYNC_GETDATA_DONOTFLUSH: D3D11_ASYNC_GETDATA_FLAG = D3D11_ASYNC_GETDATA_FLAG_D3D11_ASYNC_GETDATA_DONOTFLUSH; // island enum // gen:7609eb6aab56
pub const D3D11_BIND_CONSTANT_BUFFER: D3D11_BIND_FLAG = D3D11_BIND_FLAG_D3D11_BIND_CONSTANT_BUFFER; // island enum // gen:85a4e5d3d807
pub const D3D11_BIND_DECODER: D3D11_BIND_FLAG = D3D11_BIND_FLAG_D3D11_BIND_DECODER; // island enum // gen:d722c6d71eda
pub const D3D11_BIND_DEPTH_STENCIL: D3D11_BIND_FLAG = D3D11_BIND_FLAG_D3D11_BIND_DEPTH_STENCIL; // island enum // gen:2bda3c06bcb1
pub const D3D11_BIND_INDEX_BUFFER: D3D11_BIND_FLAG = D3D11_BIND_FLAG_D3D11_BIND_INDEX_BUFFER; // island enum // gen:faf067517a21
pub const D3D11_BIND_RENDER_TARGET: D3D11_BIND_FLAG = D3D11_BIND_FLAG_D3D11_BIND_RENDER_TARGET; // island enum // gen:8bf408274418
pub const D3D11_BIND_SHADER_RESOURCE: D3D11_BIND_FLAG = D3D11_BIND_FLAG_D3D11_BIND_SHADER_RESOURCE; // island enum // gen:548157864601
pub const D3D11_BIND_STREAM_OUTPUT: D3D11_BIND_FLAG = D3D11_BIND_FLAG_D3D11_BIND_STREAM_OUTPUT; // island enum // gen:30037c13d27b
pub const D3D11_BIND_UNORDERED_ACCESS: D3D11_BIND_FLAG = D3D11_BIND_FLAG_D3D11_BIND_UNORDERED_ACCESS; // island enum // gen:cf6e10a1a3a5
pub const D3D11_BIND_VERTEX_BUFFER: D3D11_BIND_FLAG = D3D11_BIND_FLAG_D3D11_BIND_VERTEX_BUFFER; // island enum // gen:36aec68491bc
pub const D3D11_BIND_VIDEO_ENCODER: D3D11_BIND_FLAG = D3D11_BIND_FLAG_D3D11_BIND_VIDEO_ENCODER; // island enum // gen:49b192f89141
pub const D3D11_BLEND_ONE: D3D11_BLEND = D3D11_BLEND_D3D11_BLEND_ONE; // island enum // gen:de46d96eefa5
pub const D3D11_BLEND_OP_ADD: D3D11_BLEND_OP = D3D11_BLEND_OP_D3D11_BLEND_OP_ADD; // island enum // gen:3906b86f2925
pub const D3D11_BLEND_ZERO: D3D11_BLEND = D3D11_BLEND_D3D11_BLEND_ZERO; // island enum // gen:3fc93506a26d
pub const D3D11_CLEAR_DEPTH: D3D11_CLEAR_FLAG = D3D11_CLEAR_FLAG_D3D11_CLEAR_DEPTH; // island enum // gen:d9ea8b6efa8f
pub const D3D11_CLEAR_STENCIL: D3D11_CLEAR_FLAG = D3D11_CLEAR_FLAG_D3D11_CLEAR_STENCIL; // island enum // gen:7c684ff538e9
pub const D3D11_COMPARISON_ALWAYS: D3D11_COMPARISON_FUNC = D3D11_COMPARISON_FUNC_D3D11_COMPARISON_ALWAYS; // island enum // gen:d5c5097ec5be
pub const D3D11_COMPARISON_LESS: D3D11_COMPARISON_FUNC = D3D11_COMPARISON_FUNC_D3D11_COMPARISON_LESS; // island enum // gen:07dc9853b67a
pub const D3D11_COMPARISON_NEVER: D3D11_COMPARISON_FUNC = D3D11_COMPARISON_FUNC_D3D11_COMPARISON_NEVER; // island enum // gen:3e160605df19
pub const D3D11_CONSERVATIVE_RASTERIZATION_MODE_OFF: D3D11_CONSERVATIVE_RASTERIZATION_MODE = D3D11_CONSERVATIVE_RASTERIZATION_MODE_D3D11_CONSERVATIVE_RASTERIZATION_MODE_OFF; // island enum // gen:61306bb8ee33
pub const D3D11_CONSERVATIVE_RASTERIZATION_NOT_SUPPORTED: D3D11_CONSERVATIVE_RASTERIZATION_TIER = D3D11_CONSERVATIVE_RASTERIZATION_TIER_D3D11_CONSERVATIVE_RASTERIZATION_NOT_SUPPORTED; // island enum // gen:7a3d224fea0d
pub const D3D11_CPU_ACCESS_READ: D3D11_CPU_ACCESS_FLAG = D3D11_CPU_ACCESS_FLAG_D3D11_CPU_ACCESS_READ; // island enum // gen:13de03e5b776
pub const D3D11_CPU_ACCESS_WRITE: D3D11_CPU_ACCESS_FLAG = D3D11_CPU_ACCESS_FLAG_D3D11_CPU_ACCESS_WRITE; // island enum // gen:0422a86bdf5b
pub const D3D11_CREATE_DEVICE_VIDEO_SUPPORT: D3D11_CREATE_DEVICE_FLAG = D3D11_CREATE_DEVICE_FLAG_D3D11_CREATE_DEVICE_VIDEO_SUPPORT; // island enum // gen:8ed0de102ae8
pub const D3D11_DEPTH_WRITE_MASK_ALL: D3D11_DEPTH_WRITE_MASK = D3D11_DEPTH_WRITE_MASK_D3D11_DEPTH_WRITE_MASK_ALL; // island enum // gen:a193d2162e92
pub const D3D11_DEVICE_CONTEXT_DEFERRED: D3D11_DEVICE_CONTEXT_TYPE = D3D11_DEVICE_CONTEXT_TYPE_D3D11_DEVICE_CONTEXT_DEFERRED; // island enum // gen:0edab05f57df
pub const D3D11_DEVICE_CONTEXT_IMMEDIATE: D3D11_DEVICE_CONTEXT_TYPE = D3D11_DEVICE_CONTEXT_TYPE_D3D11_DEVICE_CONTEXT_IMMEDIATE; // island enum // gen:58307d7a6ed0
pub const D3D11_DSV_DIMENSION_TEXTURE1D: D3D11_DSV_DIMENSION = D3D11_DSV_DIMENSION_D3D11_DSV_DIMENSION_TEXTURE1D; // island enum // gen:da41dabb20a4
pub const D3D11_DSV_DIMENSION_TEXTURE1DARRAY: D3D11_DSV_DIMENSION = D3D11_DSV_DIMENSION_D3D11_DSV_DIMENSION_TEXTURE1DARRAY; // island enum // gen:f20313e52e15
pub const D3D11_DSV_DIMENSION_TEXTURE2D: D3D11_DSV_DIMENSION = D3D11_DSV_DIMENSION_D3D11_DSV_DIMENSION_TEXTURE2D; // island enum // gen:487c98513fed
pub const D3D11_DSV_DIMENSION_TEXTURE2DARRAY: D3D11_DSV_DIMENSION = D3D11_DSV_DIMENSION_D3D11_DSV_DIMENSION_TEXTURE2DARRAY; // island enum // gen:7318c6154eb7
pub const D3D11_DSV_DIMENSION_TEXTURE2DMS: D3D11_DSV_DIMENSION = D3D11_DSV_DIMENSION_D3D11_DSV_DIMENSION_TEXTURE2DMS; // island enum // gen:9ca8854b69c0
pub const D3D11_DSV_DIMENSION_TEXTURE2DMSARRAY: D3D11_DSV_DIMENSION = D3D11_DSV_DIMENSION_D3D11_DSV_DIMENSION_TEXTURE2DMSARRAY; // island enum // gen:27a4ebb788d4
pub const D3D11_DSV_READ_ONLY_DEPTH: D3D11_DSV_FLAG = D3D11_DSV_FLAG_D3D11_DSV_READ_ONLY_DEPTH; // island enum // gen:e44417d33682
pub const D3D11_DSV_READ_ONLY_STENCIL: D3D11_DSV_FLAG = D3D11_DSV_FLAG_D3D11_DSV_READ_ONLY_STENCIL; // island enum // gen:e30d3ec9e830
pub const D3D11_FEATURE_ARCHITECTURE_INFO: D3D11_FEATURE = D3D11_FEATURE_D3D11_FEATURE_ARCHITECTURE_INFO; // island enum // gen:6f143968274d
pub const D3D11_FEATURE_D3D10_X_HARDWARE_OPTIONS: D3D11_FEATURE = D3D11_FEATURE_D3D11_FEATURE_D3D10_X_HARDWARE_OPTIONS; // island enum // gen:deca9da55bee
pub const D3D11_FEATURE_D3D11_OPTIONS1: D3D11_FEATURE = D3D11_FEATURE_D3D11_FEATURE_D3D11_OPTIONS1; // island enum // gen:f7999c94b90b
pub const D3D11_FEATURE_D3D11_OPTIONS2: D3D11_FEATURE = D3D11_FEATURE_D3D11_FEATURE_D3D11_OPTIONS2; // island enum // gen:e46e75e99c76
pub const D3D11_FEATURE_D3D11_OPTIONS3: D3D11_FEATURE = D3D11_FEATURE_D3D11_FEATURE_D3D11_OPTIONS3; // island enum // gen:4b4b4df0ac25
pub const D3D11_FEATURE_D3D11_OPTIONS: D3D11_FEATURE = D3D11_FEATURE_D3D11_FEATURE_D3D11_OPTIONS; // island enum // gen:6d4eb14679a4
pub const D3D11_FEATURE_D3D9_OPTIONS: D3D11_FEATURE = D3D11_FEATURE_D3D11_FEATURE_D3D9_OPTIONS; // island enum // gen:c447f380310e
pub const D3D11_FEATURE_D3D9_SIMPLE_INSTANCING_SUPPORT: D3D11_FEATURE = D3D11_FEATURE_D3D11_FEATURE_D3D9_SIMPLE_INSTANCING_SUPPORT; // island enum // gen:bae287517842
pub const D3D11_FEATURE_DOUBLES: D3D11_FEATURE = D3D11_FEATURE_D3D11_FEATURE_DOUBLES; // island enum // gen:8435488bdbd8
pub const D3D11_FEATURE_FORMAT_SUPPORT: D3D11_FEATURE = D3D11_FEATURE_D3D11_FEATURE_FORMAT_SUPPORT; // island enum // gen:ea4b84886f51
pub const D3D11_FEATURE_THREADING: D3D11_FEATURE = D3D11_FEATURE_D3D11_FEATURE_THREADING; // island enum // gen:bb003ef7ad2b
pub const D3D11_FILTER_REDUCTION_TYPE_COMPARISON: D3D11_FILTER_REDUCTION_TYPE = D3D11_FILTER_REDUCTION_TYPE_D3D11_FILTER_REDUCTION_TYPE_COMPARISON; // island enum // gen:ad7fce129fe7
pub const D3D11_FILTER_TYPE_LINEAR: D3D11_FILTER_TYPE = D3D11_FILTER_TYPE_D3D11_FILTER_TYPE_LINEAR; // island enum // gen:56d21c4215ee
pub const D3D11_FORMAT_SUPPORT_BLENDABLE: D3D11_FORMAT_SUPPORT = D3D11_FORMAT_SUPPORT_D3D11_FORMAT_SUPPORT_BLENDABLE; // island enum // gen:a8a5c7d272a6
pub const D3D11_FORMAT_SUPPORT_BUFFER: D3D11_FORMAT_SUPPORT = D3D11_FORMAT_SUPPORT_D3D11_FORMAT_SUPPORT_BUFFER; // island enum // gen:ba5afbff9855
pub const D3D11_FORMAT_SUPPORT_DEPTH_STENCIL: D3D11_FORMAT_SUPPORT = D3D11_FORMAT_SUPPORT_D3D11_FORMAT_SUPPORT_DEPTH_STENCIL; // island enum // gen:86fc2f3a8572
pub const D3D11_FORMAT_SUPPORT_IA_INDEX_BUFFER: D3D11_FORMAT_SUPPORT = D3D11_FORMAT_SUPPORT_D3D11_FORMAT_SUPPORT_IA_INDEX_BUFFER; // island enum // gen:5af36115ebd6
pub const D3D11_FORMAT_SUPPORT_IA_VERTEX_BUFFER: D3D11_FORMAT_SUPPORT = D3D11_FORMAT_SUPPORT_D3D11_FORMAT_SUPPORT_IA_VERTEX_BUFFER; // island enum // gen:be7819595871
pub const D3D11_FORMAT_SUPPORT_MIP: D3D11_FORMAT_SUPPORT = D3D11_FORMAT_SUPPORT_D3D11_FORMAT_SUPPORT_MIP; // island enum // gen:a0f2735c0544
pub const D3D11_FORMAT_SUPPORT_MIP_AUTOGEN: D3D11_FORMAT_SUPPORT = D3D11_FORMAT_SUPPORT_D3D11_FORMAT_SUPPORT_MIP_AUTOGEN; // island enum // gen:e39bf5a96c58
pub const D3D11_FORMAT_SUPPORT_MULTISAMPLE_LOAD: D3D11_FORMAT_SUPPORT = D3D11_FORMAT_SUPPORT_D3D11_FORMAT_SUPPORT_MULTISAMPLE_LOAD; // island enum // gen:118a22d68e4e
pub const D3D11_FORMAT_SUPPORT_MULTISAMPLE_RENDERTARGET: D3D11_FORMAT_SUPPORT = D3D11_FORMAT_SUPPORT_D3D11_FORMAT_SUPPORT_MULTISAMPLE_RENDERTARGET; // island enum // gen:8d71d0756732
pub const D3D11_FORMAT_SUPPORT_MULTISAMPLE_RESOLVE: D3D11_FORMAT_SUPPORT = D3D11_FORMAT_SUPPORT_D3D11_FORMAT_SUPPORT_MULTISAMPLE_RESOLVE; // island enum // gen:6efa82c2a11d
pub const D3D11_FORMAT_SUPPORT_RENDER_TARGET: D3D11_FORMAT_SUPPORT = D3D11_FORMAT_SUPPORT_D3D11_FORMAT_SUPPORT_RENDER_TARGET; // island enum // gen:cfcd9b1f00f2
pub const D3D11_FORMAT_SUPPORT_SHADER_GATHER: D3D11_FORMAT_SUPPORT = D3D11_FORMAT_SUPPORT_D3D11_FORMAT_SUPPORT_SHADER_GATHER; // island enum // gen:14bb71c804ba
pub const D3D11_FORMAT_SUPPORT_SHADER_GATHER_COMPARISON: D3D11_FORMAT_SUPPORT = D3D11_FORMAT_SUPPORT_D3D11_FORMAT_SUPPORT_SHADER_GATHER_COMPARISON; // island enum // gen:adcb5e1dd346
pub const D3D11_FORMAT_SUPPORT_SHADER_LOAD: D3D11_FORMAT_SUPPORT = D3D11_FORMAT_SUPPORT_D3D11_FORMAT_SUPPORT_SHADER_LOAD; // island enum // gen:c7596f517fe0
pub const D3D11_FORMAT_SUPPORT_SHADER_SAMPLE: D3D11_FORMAT_SUPPORT = D3D11_FORMAT_SUPPORT_D3D11_FORMAT_SUPPORT_SHADER_SAMPLE; // island enum // gen:8c7dbf53f38c
pub const D3D11_FORMAT_SUPPORT_SHADER_SAMPLE_COMPARISON: D3D11_FORMAT_SUPPORT = D3D11_FORMAT_SUPPORT_D3D11_FORMAT_SUPPORT_SHADER_SAMPLE_COMPARISON; // island enum // gen:edc0807397be
pub const D3D11_FORMAT_SUPPORT_TEXTURE1D: D3D11_FORMAT_SUPPORT = D3D11_FORMAT_SUPPORT_D3D11_FORMAT_SUPPORT_TEXTURE1D; // island enum // gen:6967aa6b25ac
pub const D3D11_FORMAT_SUPPORT_TEXTURE2D: D3D11_FORMAT_SUPPORT = D3D11_FORMAT_SUPPORT_D3D11_FORMAT_SUPPORT_TEXTURE2D; // island enum // gen:77dab5b61b3e
pub const D3D11_FORMAT_SUPPORT_TEXTURE3D: D3D11_FORMAT_SUPPORT = D3D11_FORMAT_SUPPORT_D3D11_FORMAT_SUPPORT_TEXTURE3D; // island enum // gen:0c46dda809ce
pub const D3D11_FORMAT_SUPPORT_TEXTURECUBE: D3D11_FORMAT_SUPPORT = D3D11_FORMAT_SUPPORT_D3D11_FORMAT_SUPPORT_TEXTURECUBE; // island enum // gen:8b9c3d6a048d
pub const D3D11_FORMAT_SUPPORT_TYPED_UNORDERED_ACCESS_VIEW: D3D11_FORMAT_SUPPORT = D3D11_FORMAT_SUPPORT_D3D11_FORMAT_SUPPORT_TYPED_UNORDERED_ACCESS_VIEW; // island enum // gen:1071b359056e
pub const D3D11_LOGIC_OP_COPY: D3D11_LOGIC_OP = D3D11_LOGIC_OP_D3D11_LOGIC_OP_COPY; // island enum // gen:560e09fa0bcc
pub const D3D11_LOGIC_OP_NOOP: D3D11_LOGIC_OP = D3D11_LOGIC_OP_D3D11_LOGIC_OP_NOOP; // island enum // gen:44f3f12f92a0
pub const D3D11_MAP_READ: D3D11_MAP = D3D11_MAP_D3D11_MAP_READ; // island enum // gen:cd8e96d7e150
pub const D3D11_MAP_READ_WRITE: D3D11_MAP = D3D11_MAP_D3D11_MAP_READ_WRITE; // island enum // gen:8466b96c3227
pub const D3D11_MAP_WRITE: D3D11_MAP = D3D11_MAP_D3D11_MAP_WRITE; // island enum // gen:7e798d0c53ea
pub const D3D11_MAP_WRITE_DISCARD: D3D11_MAP = D3D11_MAP_D3D11_MAP_WRITE_DISCARD; // island enum // gen:60b88d9f6786
pub const D3D11_MAP_WRITE_NO_OVERWRITE: D3D11_MAP = D3D11_MAP_D3D11_MAP_WRITE_NO_OVERWRITE; // island enum // gen:21c9270b2a9b
pub const D3D11_PRIMITIVE_TOPOLOGY_1_CONTROL_POINT_PATCHLIST: D3D_PRIMITIVE_TOPOLOGY = D3D_PRIMITIVE_TOPOLOGY_D3D11_PRIMITIVE_TOPOLOGY_1_CONTROL_POINT_PATCHLIST; // island enum // gen:9c2a9dc8a1e4
pub const D3D11_PRIMITIVE_TOPOLOGY_32_CONTROL_POINT_PATCHLIST: D3D_PRIMITIVE_TOPOLOGY = D3D_PRIMITIVE_TOPOLOGY_D3D11_PRIMITIVE_TOPOLOGY_32_CONTROL_POINT_PATCHLIST; // island enum // gen:83215bbc594b
pub const D3D11_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP_ADJ: D3D_PRIMITIVE_TOPOLOGY = D3D_PRIMITIVE_TOPOLOGY_D3D11_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP_ADJ; // island enum // gen:c46fe342af96
pub const D3D11_PRIMITIVE_TOPOLOGY_UNDEFINED: D3D_PRIMITIVE_TOPOLOGY = D3D_PRIMITIVE_TOPOLOGY_D3D11_PRIMITIVE_TOPOLOGY_UNDEFINED; // island enum // gen:71db3f88d950
pub const D3D11_QUERY_OCCLUSION_PREDICATE: D3D11_QUERY = D3D11_QUERY_D3D11_QUERY_OCCLUSION_PREDICATE; // island enum // gen:1cfc88ca5366
pub const D3D11_QUERY_PIPELINE_STATISTICS: D3D11_QUERY = D3D11_QUERY_D3D11_QUERY_PIPELINE_STATISTICS; // island enum // gen:39799f0ed7c1
pub const D3D11_QUERY_SO_OVERFLOW_PREDICATE: D3D11_QUERY = D3D11_QUERY_D3D11_QUERY_SO_OVERFLOW_PREDICATE; // island enum // gen:7878e26996eb
pub const D3D11_QUERY_SO_OVERFLOW_PREDICATE_STREAM0: D3D11_QUERY = D3D11_QUERY_D3D11_QUERY_SO_OVERFLOW_PREDICATE_STREAM0; // island enum // gen:1f7261b54fc4
pub const D3D11_QUERY_SO_OVERFLOW_PREDICATE_STREAM1: D3D11_QUERY = D3D11_QUERY_D3D11_QUERY_SO_OVERFLOW_PREDICATE_STREAM1; // island enum // gen:49ed5f4d37dc
pub const D3D11_QUERY_SO_OVERFLOW_PREDICATE_STREAM2: D3D11_QUERY = D3D11_QUERY_D3D11_QUERY_SO_OVERFLOW_PREDICATE_STREAM2; // island enum // gen:034e10436cf1
pub const D3D11_QUERY_SO_OVERFLOW_PREDICATE_STREAM3: D3D11_QUERY = D3D11_QUERY_D3D11_QUERY_SO_OVERFLOW_PREDICATE_STREAM3; // island enum // gen:700f00d60f96
pub const D3D11_RESOURCE_DIMENSION_BUFFER: D3D11_RESOURCE_DIMENSION = D3D11_RESOURCE_DIMENSION_D3D11_RESOURCE_DIMENSION_BUFFER; // island enum // gen:340c526873f7
pub const D3D11_RESOURCE_DIMENSION_TEXTURE1D: D3D11_RESOURCE_DIMENSION = D3D11_RESOURCE_DIMENSION_D3D11_RESOURCE_DIMENSION_TEXTURE1D; // island enum // gen:3a60443c7a7b
pub const D3D11_RESOURCE_DIMENSION_TEXTURE2D: D3D11_RESOURCE_DIMENSION = D3D11_RESOURCE_DIMENSION_D3D11_RESOURCE_DIMENSION_TEXTURE2D; // island enum // gen:04e11b31eafc
pub const D3D11_RESOURCE_DIMENSION_TEXTURE3D: D3D11_RESOURCE_DIMENSION = D3D11_RESOURCE_DIMENSION_D3D11_RESOURCE_DIMENSION_TEXTURE3D; // island enum // gen:524d926a5cc6
pub const D3D11_RESOURCE_DIMENSION_UNKNOWN: D3D11_RESOURCE_DIMENSION = D3D11_RESOURCE_DIMENSION_D3D11_RESOURCE_DIMENSION_UNKNOWN; // island enum // gen:177afdd83719
pub const D3D11_RESOURCE_MISC_BUFFER_ALLOW_RAW_VIEWS: D3D11_RESOURCE_MISC_FLAG = D3D11_RESOURCE_MISC_FLAG_D3D11_RESOURCE_MISC_BUFFER_ALLOW_RAW_VIEWS; // island enum // gen:395e96e1d030
pub const D3D11_RESOURCE_MISC_BUFFER_STRUCTURED: D3D11_RESOURCE_MISC_FLAG = D3D11_RESOURCE_MISC_FLAG_D3D11_RESOURCE_MISC_BUFFER_STRUCTURED; // island enum // gen:6fb510917c0f
pub const D3D11_RESOURCE_MISC_DRAWINDIRECT_ARGS: D3D11_RESOURCE_MISC_FLAG = D3D11_RESOURCE_MISC_FLAG_D3D11_RESOURCE_MISC_DRAWINDIRECT_ARGS; // island enum // gen:69f3e8de454d
pub const D3D11_RESOURCE_MISC_GDI_COMPATIBLE: D3D11_RESOURCE_MISC_FLAG = D3D11_RESOURCE_MISC_FLAG_D3D11_RESOURCE_MISC_GDI_COMPATIBLE; // island enum // gen:ed8cb333441f
pub const D3D11_RESOURCE_MISC_GENERATE_MIPS: D3D11_RESOURCE_MISC_FLAG = D3D11_RESOURCE_MISC_FLAG_D3D11_RESOURCE_MISC_GENERATE_MIPS; // island enum // gen:be00607429af
pub const D3D11_RESOURCE_MISC_SHARED: D3D11_RESOURCE_MISC_FLAG = D3D11_RESOURCE_MISC_FLAG_D3D11_RESOURCE_MISC_SHARED; // island enum // gen:045ef90e619b
pub const D3D11_RESOURCE_MISC_SHARED_KEYEDMUTEX: D3D11_RESOURCE_MISC_FLAG = D3D11_RESOURCE_MISC_FLAG_D3D11_RESOURCE_MISC_SHARED_KEYEDMUTEX; // island enum // gen:ae9f239a6b76
pub const D3D11_RESOURCE_MISC_SHARED_NTHANDLE: D3D11_RESOURCE_MISC_FLAG = D3D11_RESOURCE_MISC_FLAG_D3D11_RESOURCE_MISC_SHARED_NTHANDLE; // island enum // gen:8dad1d9b95ec
pub const D3D11_RESOURCE_MISC_TEXTURECUBE: D3D11_RESOURCE_MISC_FLAG = D3D11_RESOURCE_MISC_FLAG_D3D11_RESOURCE_MISC_TEXTURECUBE; // island enum // gen:d387191620d0
pub const D3D11_RTV_DIMENSION_BUFFER: D3D11_RTV_DIMENSION = D3D11_RTV_DIMENSION_D3D11_RTV_DIMENSION_BUFFER; // island enum // gen:5ae03464e1c1
pub const D3D11_RTV_DIMENSION_TEXTURE1D: D3D11_RTV_DIMENSION = D3D11_RTV_DIMENSION_D3D11_RTV_DIMENSION_TEXTURE1D; // island enum // gen:ea1bda58b1f4
pub const D3D11_RTV_DIMENSION_TEXTURE1DARRAY: D3D11_RTV_DIMENSION = D3D11_RTV_DIMENSION_D3D11_RTV_DIMENSION_TEXTURE1DARRAY; // island enum // gen:821bb5db7f68
pub const D3D11_RTV_DIMENSION_TEXTURE2D: D3D11_RTV_DIMENSION = D3D11_RTV_DIMENSION_D3D11_RTV_DIMENSION_TEXTURE2D; // island enum // gen:662cb44fd2f2
pub const D3D11_RTV_DIMENSION_TEXTURE2DARRAY: D3D11_RTV_DIMENSION = D3D11_RTV_DIMENSION_D3D11_RTV_DIMENSION_TEXTURE2DARRAY; // island enum // gen:d65102fec604
pub const D3D11_RTV_DIMENSION_TEXTURE2DMS: D3D11_RTV_DIMENSION = D3D11_RTV_DIMENSION_D3D11_RTV_DIMENSION_TEXTURE2DMS; // island enum // gen:0850b00c9730
pub const D3D11_RTV_DIMENSION_TEXTURE2DMSARRAY: D3D11_RTV_DIMENSION = D3D11_RTV_DIMENSION_D3D11_RTV_DIMENSION_TEXTURE2DMSARRAY; // island enum // gen:1c07ec45fefe
pub const D3D11_RTV_DIMENSION_TEXTURE3D: D3D11_RTV_DIMENSION = D3D11_RTV_DIMENSION_D3D11_RTV_DIMENSION_TEXTURE3D; // island enum // gen:b00b7601f8be
pub const D3D11_SRV_DIMENSION_BUFFER: D3D_SRV_DIMENSION = D3D_SRV_DIMENSION_D3D11_SRV_DIMENSION_BUFFER; // island enum // gen:6f26c3586fd8
pub const D3D11_SRV_DIMENSION_BUFFEREX: D3D_SRV_DIMENSION = D3D_SRV_DIMENSION_D3D11_SRV_DIMENSION_BUFFEREX; // island enum // gen:df8fd2888039
pub const D3D11_SRV_DIMENSION_TEXTURE1D: D3D_SRV_DIMENSION = D3D_SRV_DIMENSION_D3D11_SRV_DIMENSION_TEXTURE1D; // island enum // gen:86a45dc324e7
pub const D3D11_SRV_DIMENSION_TEXTURE1DARRAY: D3D_SRV_DIMENSION = D3D_SRV_DIMENSION_D3D11_SRV_DIMENSION_TEXTURE1DARRAY; // island enum // gen:f51a6cbce58a
pub const D3D11_SRV_DIMENSION_TEXTURE2D: D3D_SRV_DIMENSION = D3D_SRV_DIMENSION_D3D11_SRV_DIMENSION_TEXTURE2D; // island enum // gen:c8853b432bf6
pub const D3D11_SRV_DIMENSION_TEXTURE2DARRAY: D3D_SRV_DIMENSION = D3D_SRV_DIMENSION_D3D11_SRV_DIMENSION_TEXTURE2DARRAY; // island enum // gen:1338394283df
pub const D3D11_SRV_DIMENSION_TEXTURE2DMS: D3D_SRV_DIMENSION = D3D_SRV_DIMENSION_D3D11_SRV_DIMENSION_TEXTURE2DMS; // island enum // gen:59bb8a83873a
pub const D3D11_SRV_DIMENSION_TEXTURE2DMSARRAY: D3D_SRV_DIMENSION = D3D_SRV_DIMENSION_D3D11_SRV_DIMENSION_TEXTURE2DMSARRAY; // island enum // gen:35ddf7f2219c
pub const D3D11_SRV_DIMENSION_TEXTURE3D: D3D_SRV_DIMENSION = D3D_SRV_DIMENSION_D3D11_SRV_DIMENSION_TEXTURE3D; // island enum // gen:8119ce20ef9e
pub const D3D11_SRV_DIMENSION_TEXTURECUBE: D3D_SRV_DIMENSION = D3D_SRV_DIMENSION_D3D11_SRV_DIMENSION_TEXTURECUBE; // island enum // gen:0251ff616e8e
pub const D3D11_SRV_DIMENSION_TEXTURECUBEARRAY: D3D_SRV_DIMENSION = D3D_SRV_DIMENSION_D3D11_SRV_DIMENSION_TEXTURECUBEARRAY; // island enum // gen:02fac32afc17
pub const D3D11_STENCIL_OP_KEEP: D3D11_STENCIL_OP = D3D11_STENCIL_OP_D3D11_STENCIL_OP_KEEP; // island enum // gen:d9e93c73c934
pub const D3D11_TEXTURE_ADDRESS_BORDER: D3D11_TEXTURE_ADDRESS_MODE = D3D11_TEXTURE_ADDRESS_MODE_D3D11_TEXTURE_ADDRESS_BORDER; // island enum // gen:fe01fd119178
pub const D3D11_TILED_RESOURCES_NOT_SUPPORTED: D3D11_TILED_RESOURCES_TIER = D3D11_TILED_RESOURCES_TIER_D3D11_TILED_RESOURCES_NOT_SUPPORTED; // island enum // gen:704efd872953
pub const D3D11_UAV_DIMENSION_BUFFER: D3D11_UAV_DIMENSION = D3D11_UAV_DIMENSION_D3D11_UAV_DIMENSION_BUFFER; // island enum // gen:304eba02ee2a
pub const D3D11_UAV_DIMENSION_TEXTURE1D: D3D11_UAV_DIMENSION = D3D11_UAV_DIMENSION_D3D11_UAV_DIMENSION_TEXTURE1D; // island enum // gen:00b34668095b
pub const D3D11_UAV_DIMENSION_TEXTURE1DARRAY: D3D11_UAV_DIMENSION = D3D11_UAV_DIMENSION_D3D11_UAV_DIMENSION_TEXTURE1DARRAY; // island enum // gen:618c2dedd03a
pub const D3D11_UAV_DIMENSION_TEXTURE2D: D3D11_UAV_DIMENSION = D3D11_UAV_DIMENSION_D3D11_UAV_DIMENSION_TEXTURE2D; // island enum // gen:ca06fa6c7d53
pub const D3D11_UAV_DIMENSION_TEXTURE2DARRAY: D3D11_UAV_DIMENSION = D3D11_UAV_DIMENSION_D3D11_UAV_DIMENSION_TEXTURE2DARRAY; // island enum // gen:049d85ae7f31
pub const D3D11_UAV_DIMENSION_TEXTURE3D: D3D11_UAV_DIMENSION = D3D11_UAV_DIMENSION_D3D11_UAV_DIMENSION_TEXTURE3D; // island enum // gen:72b3c7cf9abf
pub const D3D11_USAGE_DEFAULT: D3D11_USAGE = D3D11_USAGE_D3D11_USAGE_DEFAULT; // island enum // gen:a63633334b4d
pub const D3D11_USAGE_DYNAMIC: D3D11_USAGE = D3D11_USAGE_D3D11_USAGE_DYNAMIC; // island enum // gen:7c38256fdbbf
pub const D3D11_USAGE_IMMUTABLE: D3D11_USAGE = D3D11_USAGE_D3D11_USAGE_IMMUTABLE; // island enum // gen:2963926cfb8e
pub const D3D11_USAGE_STAGING: D3D11_USAGE = D3D11_USAGE_D3D11_USAGE_STAGING; // island enum // gen:f1845f11a361
pub const D3D11_VDOV_DIMENSION_TEXTURE2D: D3D11_VDOV_DIMENSION = D3D11_VDOV_DIMENSION_D3D11_VDOV_DIMENSION_TEXTURE2D; // island enum // gen:4ced4f690e40
pub const D3D11_VIDEO_DECODER_BUFFER_BITSTREAM: D3D11_VIDEO_DECODER_BUFFER_TYPE = D3D11_VIDEO_DECODER_BUFFER_TYPE_D3D11_VIDEO_DECODER_BUFFER_BITSTREAM; // island enum // gen:ba7a57df07c0
pub const D3D11_VIDEO_DECODER_BUFFER_SLICE_CONTROL: D3D11_VIDEO_DECODER_BUFFER_TYPE = D3D11_VIDEO_DECODER_BUFFER_TYPE_D3D11_VIDEO_DECODER_BUFFER_SLICE_CONTROL; // island enum // gen:19110d44f74f
pub const D3D_DRIVER_TYPE_HARDWARE: D3D_DRIVER_TYPE = D3D_DRIVER_TYPE_D3D_DRIVER_TYPE_HARDWARE; // island enum // gen:5d407ba31ad9
pub const D3D_DRIVER_TYPE_NULL: D3D_DRIVER_TYPE = D3D_DRIVER_TYPE_D3D_DRIVER_TYPE_NULL; // island enum // gen:27d4b3aa6207
pub const D3D_DRIVER_TYPE_REFERENCE: D3D_DRIVER_TYPE = D3D_DRIVER_TYPE_D3D_DRIVER_TYPE_REFERENCE; // island enum // gen:56521dc6da35
pub const D3D_DRIVER_TYPE_SOFTWARE: D3D_DRIVER_TYPE = D3D_DRIVER_TYPE_D3D_DRIVER_TYPE_SOFTWARE; // island enum // gen:70c05e7c3b99
pub const D3D_DRIVER_TYPE_UNKNOWN: D3D_DRIVER_TYPE = D3D_DRIVER_TYPE_D3D_DRIVER_TYPE_UNKNOWN; // island enum // gen:cf8211b42f8b
pub const D3D_DRIVER_TYPE_WARP: D3D_DRIVER_TYPE = D3D_DRIVER_TYPE_D3D_DRIVER_TYPE_WARP; // island enum // gen:243e711f8278
pub const D3D_FEATURE_LEVEL_10_0: D3D_FEATURE_LEVEL = D3D_FEATURE_LEVEL_D3D_FEATURE_LEVEL_10_0; // island enum // gen:99af4bfdc93b
pub const D3D_FEATURE_LEVEL_10_1: D3D_FEATURE_LEVEL = D3D_FEATURE_LEVEL_D3D_FEATURE_LEVEL_10_1; // island enum // gen:d527701cd766
pub const D3D_FEATURE_LEVEL_11_0: D3D_FEATURE_LEVEL = D3D_FEATURE_LEVEL_D3D_FEATURE_LEVEL_11_0; // island enum // gen:238e5d040a19
pub const D3D_FEATURE_LEVEL_9_1: D3D_FEATURE_LEVEL = D3D_FEATURE_LEVEL_D3D_FEATURE_LEVEL_9_1; // island enum // gen:5f584b9f8352
pub const D3D_FEATURE_LEVEL_9_2: D3D_FEATURE_LEVEL = D3D_FEATURE_LEVEL_D3D_FEATURE_LEVEL_9_2; // island enum // gen:57a6b5fdddd0
pub const D3D_FEATURE_LEVEL_9_3: D3D_FEATURE_LEVEL = D3D_FEATURE_LEVEL_D3D_FEATURE_LEVEL_9_3; // island enum // gen:4ca3b0990418
pub const DXGI_DEVICE_LAYER_D3D10_DEVICE: dxgi_device_layer_id = dxgi_device_layer_id_DXGI_DEVICE_LAYER_D3D10_DEVICE; // island enum // gen:21659051c33c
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
pub const WINED3D_DECL_METHOD_DEFAULT: wined3d_decl_method = wined3d_decl_method_WINED3D_DECL_METHOD_DEFAULT; // island enum // gen:317b339f67b0
pub const WINED3D_FEATURE_LEVEL_11: wined3d_feature_level = wined3d_feature_level_WINED3D_FEATURE_LEVEL_11; // island enum // gen:ca926f110819
pub const WINED3D_FILTER_REDUCTION_WEIGHTED_AVERAGE: wined3d_filter_reduction_mode = wined3d_filter_reduction_mode_WINED3D_FILTER_REDUCTION_WEIGHTED_AVERAGE; // island enum // gen:af6e2a5031f5
pub const WINED3D_MULTISAMPLE_4_SAMPLES: wined3d_multisample_type = wined3d_multisample_type_WINED3D_MULTISAMPLE_4_SAMPLES; // island enum // gen:4573682ae561
pub const WINED3D_MULTISAMPLE_8_SAMPLES: wined3d_multisample_type = wined3d_multisample_type_WINED3D_MULTISAMPLE_8_SAMPLES; // island enum // gen:9eb8554e775a
pub const WINED3D_MULTISAMPLE_NONE: wined3d_multisample_type = wined3d_multisample_type_WINED3D_MULTISAMPLE_NONE; // island enum // gen:bfa66121fcaa
pub const WINED3D_PIPELINE_COMPUTE: wined3d_pipeline = wined3d_pipeline_WINED3D_PIPELINE_COMPUTE; // island enum // gen:571544baaccf
pub const WINED3D_PIPELINE_GRAPHICS: wined3d_pipeline = wined3d_pipeline_WINED3D_PIPELINE_GRAPHICS; // island enum // gen:72e2eefe6f7c
pub const WINED3D_PT_PATCH: wined3d_primitive_type = wined3d_primitive_type_WINED3D_PT_PATCH; // island enum // gen:8b7ce5fba4cc
pub const WINED3D_PT_TRIANGLESTRIP_ADJ: wined3d_primitive_type = wined3d_primitive_type_WINED3D_PT_TRIANGLESTRIP_ADJ; // island enum // gen:74ef75efd20b
pub const WINED3D_PT_UNDEFINED: wined3d_primitive_type = wined3d_primitive_type_WINED3D_PT_UNDEFINED; // island enum // gen:dbbcaabc5dd5
pub const WINED3D_QUERY_TYPE_EVENT: wined3d_query_type = wined3d_query_type_WINED3D_QUERY_TYPE_EVENT; // island enum // gen:3b792b535823
pub const WINED3D_QUERY_TYPE_OCCLUSION: wined3d_query_type = wined3d_query_type_WINED3D_QUERY_TYPE_OCCLUSION; // island enum // gen:1bbf3b56073a
pub const WINED3D_QUERY_TYPE_PIPELINE_STATISTICS: wined3d_query_type = wined3d_query_type_WINED3D_QUERY_TYPE_PIPELINE_STATISTICS; // island enum // gen:7b1d867fb2db
pub const WINED3D_QUERY_TYPE_SO_OVERFLOW: wined3d_query_type = wined3d_query_type_WINED3D_QUERY_TYPE_SO_OVERFLOW; // island enum // gen:d3df66f85d67
pub const WINED3D_QUERY_TYPE_SO_OVERFLOW_STREAM0: wined3d_query_type = wined3d_query_type_WINED3D_QUERY_TYPE_SO_OVERFLOW_STREAM0; // island enum // gen:0a5fe3165033
pub const WINED3D_QUERY_TYPE_SO_OVERFLOW_STREAM1: wined3d_query_type = wined3d_query_type_WINED3D_QUERY_TYPE_SO_OVERFLOW_STREAM1; // island enum // gen:98922f3d4362
pub const WINED3D_QUERY_TYPE_SO_OVERFLOW_STREAM2: wined3d_query_type = wined3d_query_type_WINED3D_QUERY_TYPE_SO_OVERFLOW_STREAM2; // island enum // gen:c8562447c162
pub const WINED3D_QUERY_TYPE_SO_OVERFLOW_STREAM3: wined3d_query_type = wined3d_query_type_WINED3D_QUERY_TYPE_SO_OVERFLOW_STREAM3; // island enum // gen:77f672594c2f
pub const WINED3D_QUERY_TYPE_SO_STATISTICS: wined3d_query_type = wined3d_query_type_WINED3D_QUERY_TYPE_SO_STATISTICS; // island enum // gen:2096f44fd3c0
pub const WINED3D_QUERY_TYPE_SO_STATISTICS_STREAM0: wined3d_query_type = wined3d_query_type_WINED3D_QUERY_TYPE_SO_STATISTICS_STREAM0; // island enum // gen:b55dc6b3f5b1
pub const WINED3D_QUERY_TYPE_SO_STATISTICS_STREAM1: wined3d_query_type = wined3d_query_type_WINED3D_QUERY_TYPE_SO_STATISTICS_STREAM1; // island enum // gen:ae18517b197f
pub const WINED3D_QUERY_TYPE_SO_STATISTICS_STREAM2: wined3d_query_type = wined3d_query_type_WINED3D_QUERY_TYPE_SO_STATISTICS_STREAM2; // island enum // gen:ab3e87ab6a02
pub const WINED3D_QUERY_TYPE_SO_STATISTICS_STREAM3: wined3d_query_type = wined3d_query_type_WINED3D_QUERY_TYPE_SO_STATISTICS_STREAM3; // island enum // gen:ad8e318ced78
pub const WINED3D_QUERY_TYPE_TIMESTAMP: wined3d_query_type = wined3d_query_type_WINED3D_QUERY_TYPE_TIMESTAMP; // island enum // gen:d7facb982406
pub const WINED3D_QUERY_TYPE_TIMESTAMP_DISJOINT: wined3d_query_type = wined3d_query_type_WINED3D_QUERY_TYPE_TIMESTAMP_DISJOINT; // island enum // gen:4591a4c62356
pub const WINED3D_RTYPE_BUFFER: wined3d_resource_type = wined3d_resource_type_WINED3D_RTYPE_BUFFER; // island enum // gen:8443940bf9c4
pub const WINED3D_RTYPE_NONE: wined3d_resource_type = wined3d_resource_type_WINED3D_RTYPE_NONE; // island enum // gen:20c459743c49
pub const WINED3D_RTYPE_TEXTURE_1D: wined3d_resource_type = wined3d_resource_type_WINED3D_RTYPE_TEXTURE_1D; // island enum // gen:cfcea9995bc2
pub const WINED3D_RTYPE_TEXTURE_2D: wined3d_resource_type = wined3d_resource_type_WINED3D_RTYPE_TEXTURE_2D; // island enum // gen:de40c3024d68
pub const WINED3D_RTYPE_TEXTURE_3D: wined3d_resource_type = wined3d_resource_type_WINED3D_RTYPE_TEXTURE_3D; // island enum // gen:7752a0d240c9
pub const WINED3D_SHADER_TYPE_COMPUTE: wined3d_shader_type = wined3d_shader_type_WINED3D_SHADER_TYPE_COMPUTE; // island enum // gen:e692d880f583
pub const WINED3D_SHADER_TYPE_DOMAIN: wined3d_shader_type = wined3d_shader_type_WINED3D_SHADER_TYPE_DOMAIN; // island enum // gen:997d2259df90
pub const WINED3D_SHADER_TYPE_GEOMETRY: wined3d_shader_type = wined3d_shader_type_WINED3D_SHADER_TYPE_GEOMETRY; // island enum // gen:abba3d8540f6
pub const WINED3D_SHADER_TYPE_HULL: wined3d_shader_type = wined3d_shader_type_WINED3D_SHADER_TYPE_HULL; // island enum // gen:0cfdb4c27235
pub const WINED3D_SHADER_TYPE_PIXEL: wined3d_shader_type = wined3d_shader_type_WINED3D_SHADER_TYPE_PIXEL; // island enum // gen:262c46a9d6e6
pub const WINED3D_SHADER_TYPE_VERTEX: wined3d_shader_type = wined3d_shader_type_WINED3D_SHADER_TYPE_VERTEX; // island enum // gen:00e043d762ba
pub const WINED3D_TEXF_LINEAR: wined3d_texture_filter_type = wined3d_texture_filter_type_WINED3D_TEXF_LINEAR; // island enum // gen:a0db557e9dc5
pub const WINED3D_TEXF_NONE: wined3d_texture_filter_type = wined3d_texture_filter_type_WINED3D_TEXF_NONE; // island enum // gen:68af396e0aaf
pub const WINED3D_TEXF_POINT: wined3d_texture_filter_type = wined3d_texture_filter_type_WINED3D_TEXF_POINT; // island enum // gen:db8018ba15af
pub const __WINE_DBCL_FIXME: __wine_debug_class = 0; // comctl32-rust/src/prelude.rs // gen:2780c6213b17
pub const __WINE_DBCL_TRACE: __wine_debug_class = 3; // activeds-rust/src/prelude.rs // gen:845fcd2ce5ae
pub const __WINE_DBCL_WARN: __wine_debug_class = 2; // appwiz-rust/src/prelude.rs // gen:c0e447c40572
extern "C" {
    pub fn calloc(_NumOfElements: usize, _SizeOfElements: usize) -> *mut ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:ac9fcfaa03b4
    pub fn free(_Memory: *mut ::core::ffi::c_void); // tftpd-rust/src/types_i386.rs // gen:129efe726342
    pub fn realloc(_Memory: *mut ::core::ffi::c_void, _NewSize: usize) -> *mut ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:005a307f30f1
    pub fn wine_dbg_sprintf(format: *const ::core::ffi::c_char, ...) -> *const ::core::ffi::c_char; // winegdi-rust/src/types_i386.rs // gen:64f2d13938b7
}
extern "system" {
    pub fn FreeLibrary(arg1: HMODULE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:fcc80d36382e
    pub fn GetModuleHandleA(arg1: LPCSTR) -> HMODULE; // aclui-rust/src/types_i386.rs // gen:f6b080237bcc
    pub fn GetModuleHandleExW(arg1: DWORD, arg2: LPCWSTR, arg3: *mut HMODULE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:e24f313d56d9
    pub fn LoadLibraryA(arg1: LPCSTR) -> HINSTANCE; // aclui-rust/src/types_i386.rs // gen:fd1cf5811182
}
// ==== end port resolve ====

// ==== port resolve: cross-TU definitions (generated) ====
pub use crate::d3d11::utils::d3d10_bind_flags_from_d3d11_bind_flags;
pub use crate::d3d11::utils::d3d10_cpu_access_flags_from_d3d11_cpu_access_flags;
pub use crate::d3d11::utils::d3d10_resource_misc_flags_from_d3d11_resource_misc_flags;
pub use crate::d3d11::utils::d3d10_usage_from_d3d11_usage;
pub use crate::d3d11::utils::d3d11_bind_flags_from_d3d10_bind_flags;
pub use crate::d3d11::shader::d3d11_class_linkage_create;
pub use crate::d3d11::shader::d3d11_compute_shader_create;
pub use crate::d3d11::utils::d3d11_cpu_access_flags_from_d3d10_cpu_access_flags;
pub use crate::d3d11::shader::d3d11_domain_shader_create;
pub use crate::d3d11::shader::d3d11_hull_shader_create;
pub use crate::d3d11::utils::d3d11_primitive_topology_from_wined3d_primitive_type;
pub use crate::d3d11::utils::d3d11_resource_misc_flags_from_d3d10_resource_misc_flags;
pub use crate::d3d11::view::d3d11_unordered_access_view_create;
pub use crate::d3d11::utils::d3d11_usage_from_d3d10_usage;
pub use crate::d3d11::state::d3d_blend_state_create;
pub use crate::d3d11::state::d3d_depthstencil_state_create;
pub use crate::d3d11::view::d3d_depthstencil_view_create;
pub use crate::d3d11::texture::d3d_device_create_dxgi_resource;
pub use crate::d3d11::device::d3d_device_init;
pub use crate::d3d11::shader::d3d_geometry_shader_create;
pub use crate::d3d11::utils::d3d_get_private_data;
pub use crate::d3d11::inputlayout::d3d_input_layout_create;
pub use crate::d3d11::shader::d3d_pixel_shader_create;
pub use crate::d3d11::state::d3d_rasterizer_state_create;
pub use crate::d3d11::view::d3d_rendertarget_view_create;
pub use crate::d3d11::state::d3d_sampler_state_create;
pub use crate::d3d11::utils::d3d_set_private_data;
pub use crate::d3d11::utils::d3d_set_private_data_interface;
pub use crate::d3d11::view::d3d_shader_resource_view_create;
pub use crate::d3d11::texture::d3d_texture1d_create;
pub use crate::d3d11::texture::d3d_texture2d_create;
pub use crate::d3d11::texture::d3d_texture3d_create;
pub use crate::d3d11::shader::d3d_vertex_shader_create;
pub use crate::d3d11::view::d3d_video_decoder_output_view_create;
pub use crate::d3d11::utils::debug_dxgi_format;
pub use crate::d3d11::utils::debug_float4;
pub use crate::d3d11::utils::dxgi_format_from_wined3dformat;
pub use crate::d3d11::state::unsafe_impl_from_ID3D10BlendState;
pub use crate::d3d11::state::unsafe_impl_from_ID3D10DepthStencilState;
pub use crate::d3d11::view::unsafe_impl_from_ID3D10DepthStencilView;
pub use crate::d3d11::shader::unsafe_impl_from_ID3D10GeometryShader;
pub use crate::d3d11::inputlayout::unsafe_impl_from_ID3D10InputLayout;
pub use crate::d3d11::shader::unsafe_impl_from_ID3D10PixelShader;
pub use crate::d3d11::state::unsafe_impl_from_ID3D10RasterizerState;
pub use crate::d3d11::view::unsafe_impl_from_ID3D10RenderTargetView;
pub use crate::d3d11::state::unsafe_impl_from_ID3D10SamplerState;
pub use crate::d3d11::view::unsafe_impl_from_ID3D10ShaderResourceView;
pub use crate::d3d11::shader::unsafe_impl_from_ID3D10VertexShader;
pub use crate::d3d11::state::unsafe_impl_from_ID3D11BlendState;
pub use crate::d3d11::shader::unsafe_impl_from_ID3D11ComputeShader;
pub use crate::d3d11::state::unsafe_impl_from_ID3D11DepthStencilState;
pub use crate::d3d11::view::unsafe_impl_from_ID3D11DepthStencilView;
pub use crate::d3d11::shader::unsafe_impl_from_ID3D11DomainShader;
pub use crate::d3d11::shader::unsafe_impl_from_ID3D11GeometryShader;
pub use crate::d3d11::shader::unsafe_impl_from_ID3D11HullShader;
pub use crate::d3d11::inputlayout::unsafe_impl_from_ID3D11InputLayout;
pub use crate::d3d11::shader::unsafe_impl_from_ID3D11PixelShader;
pub use crate::d3d11::state::unsafe_impl_from_ID3D11RasterizerState;
pub use crate::d3d11::view::unsafe_impl_from_ID3D11RenderTargetView;
pub use crate::d3d11::state::unsafe_impl_from_ID3D11SamplerState;
pub use crate::d3d11::view::unsafe_impl_from_ID3D11ShaderResourceView;
pub use crate::d3d11::view::unsafe_impl_from_ID3D11UnorderedAccessView;
pub use crate::d3d11::shader::unsafe_impl_from_ID3D11VertexShader;
pub use crate::d3d11::decoder::unsafe_impl_from_ID3D11VideoDecoder;
pub use crate::d3d11::view::unsafe_impl_from_ID3D11VideoDecoderOutputView;
pub use crate::d3d11::utils::validate_d3d11_resource_flags;
pub use crate::d3d11::utils::wined3d_access_from_d3d11;
pub use crate::d3d11::utils::wined3d_clear_flags_from_d3d11_clear_flags;
pub use crate::d3d11::utils::wined3d_getdata_flags_from_d3d11_async_getdata_flags;
pub use crate::d3d11::utils::wined3d_map_flags_from_d3d10_map_type;
pub use crate::d3d11::utils::wined3d_map_flags_from_d3d11_map_type;
pub use crate::d3d11::utils::wined3d_primitive_type_from_d3d11_primitive_topology;
pub use crate::d3d11::utils::wined3d_resource_from_d3d10_resource;
pub use crate::d3d11::utils::wined3d_resource_from_d3d11_resource;
pub use crate::d3d11::utils::wined3d_usage_from_d3d11;
pub use crate::d3d11::view::wined3d_view_desc_from_d3d11_view;
pub use crate::d3d11::utils::wined3dformat_from_dxgi_format;
// ==== end cross-TU definitions ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfExW, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, RtlUnicodeStringPrintf, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbLengthW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfExW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCbLengthW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};
pub use conutils_h::{AnsiText, Binary, CON_STREAM, CON_STREAM_MODE, CON_WRITE_FUNC, ConInitStdStreams, ConInitStdStreamsAndMode, ConMsgPrintf, ConMsgPuts, ConPrintf, ConPrintfV, ConPuts, ConResMsgPrintf, ConResMsgPrintfEx, ConResPrintf, ConResPrintfEx, ConResPrintfV, ConResPuts, ConResPutsEx, ConSetThreadUILanguage, ConStdStreamsSetCacheCodePage, ConStreamGetOSHandle, ConStreamInit, ConStreamInitEx, ConStreamSetCacheCodePage, ConStreamSetMode, ConStreamSetOSHandle, ConStreamWrite, ConWrite, INVALID_CP, K32LoadStringW, PCON_STREAM, StdErr, StdIn, StdOut, UTF16Text, UTF8Text, WideText, csStdErr, csStdIn, csStdOut};
pub use winelist_rust::{list_add_after, list_add_before, list_add_head, list_add_tail, list_count, list_empty, list_head, list_init, list_move_head, list_move_tail, list_next, list_prev, list_remove, list_tail};

// ==== port facts: constants evaluated by clang from the C headers (generated -- `rustconv port resolve`) ====
// ==== end port facts ====

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// ==== end port local types ====

// ==== port externs: C functions declared outside the island -- c2rust signature, clang calling convention (generated -- `rustconv port resolve`) ====
extern "C" {
    pub fn _stricmp( _Str1: *const ::core::ffi::c_char, _Str2: *const ::core::ffi::c_char, ) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs
    pub fn ros_dbg_log(
        cls: __wine_debug_class,
        ch: *mut __wine_debug_channel,
        file: *const ::core::ffi::c_char,
        func: *const ::core::ffi::c_char,
        line: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int; // async.c
    pub fn vkd3d_shader_free_shader_signature(signature: *mut vkd3d_shader_signature); // inputlayout.c
    pub fn vkd3d_shader_parse_input_signature(
        dxbc: *const vkd3d_shader_code,
        signature: *mut vkd3d_shader_signature,
        messages: *mut *mut ::core::ffi::c_char,
    ) -> ::core::ffi::c_int; // inputlayout.c
    pub fn wined3d_adapter_get_decode_profile(
        adapter: *mut wined3d_adapter,
        idx: ::core::ffi::c_uint,
        profile: *mut GUID,
    ) -> HRESULT; // device.c
    pub fn wined3d_adapter_get_decode_profile_count(
        adapter: *mut wined3d_adapter,
    ) -> ::core::ffi::c_uint; // device.c
    pub fn wined3d_blend_state_create(
        device: *mut wined3d_device,
        desc: *const wined3d_blend_state_desc,
        parent: *mut ::core::ffi::c_void,
        parent_ops: *const wined3d_parent_ops,
        state: *mut *mut wined3d_blend_state,
    ) -> HRESULT; // state.c
    pub fn wined3d_blend_state_decref(state: *mut wined3d_blend_state) -> ULONG; // state.c
    pub fn wined3d_blend_state_get_parent(
        state: *const wined3d_blend_state,
    ) -> *mut ::core::ffi::c_void; // device.c
    pub fn wined3d_blend_state_incref(state: *mut wined3d_blend_state) -> ULONG; // state.c
    pub fn wined3d_buffer_create(
        device: *mut wined3d_device,
        desc: *const wined3d_buffer_desc,
        data: *const wined3d_sub_resource_data,
        parent: *mut ::core::ffi::c_void,
        parent_ops: *const wined3d_parent_ops,
        buffer: *mut *mut wined3d_buffer,
    ) -> HRESULT; // buffer.c
    pub fn wined3d_buffer_decref(buffer: *mut wined3d_buffer) -> ULONG; // async.c
    pub fn wined3d_buffer_get_parent(buffer: *const wined3d_buffer) -> *mut ::core::ffi::c_void; // device.c
    pub fn wined3d_buffer_get_resource(buffer: *mut wined3d_buffer) -> *mut wined3d_resource; // buffer.c
    pub fn wined3d_buffer_incref(buffer: *mut wined3d_buffer) -> ULONG; // buffer.c
    pub fn wined3d_check_device_format(
        wined3d: *const wined3d,
        adapter: *const wined3d_adapter,
        device_type: wined3d_device_type,
        adapter_format_id: wined3d_format_id,
        usage: uint32_t,
        bind_flags: ::core::ffi::c_uint,
        resource_type: wined3d_resource_type,
        check_format_id: wined3d_format_id,
    ) -> HRESULT; // device.c
    pub fn wined3d_check_device_multisample_type(
        adapter: *const wined3d_adapter,
        device_type: wined3d_device_type,
        surface_format_id: wined3d_format_id,
        windowed: BOOL,
        multisample_type: wined3d_multisample_type,
        quality_levels: *mut ::core::ffi::c_uint,
    ) -> HRESULT; // device.c
    pub fn wined3d_command_list_decref(list: *mut wined3d_command_list) -> ULONG; // device.c
    pub fn wined3d_decoder_begin_frame(
        decoder: *mut wined3d_decoder,
        view: *mut wined3d_decoder_output_view,
    ) -> HRESULT; // device.c
    pub fn wined3d_decoder_create(
        device: *mut wined3d_device,
        desc: *const wined3d_decoder_desc,
        decoder: *mut *mut wined3d_decoder,
    ) -> HRESULT; // decoder.c
    pub fn wined3d_decoder_decode(
        decoder: *mut wined3d_decoder,
        bitstream_size: ::core::ffi::c_uint,
        slice_control_size: ::core::ffi::c_uint,
    ) -> HRESULT; // device.c
    pub fn wined3d_decoder_decref(decoder: *mut wined3d_decoder) -> ULONG; // decoder.c
    pub fn wined3d_decoder_end_frame(decoder: *mut wined3d_decoder) -> HRESULT; // device.c
    pub fn wined3d_decoder_extension(
        decoder: *mut wined3d_decoder,
        function: ::core::ffi::c_uint,
        input: *const ::core::ffi::c_void,
        input_size: ::core::ffi::c_uint,
        output: *mut ::core::ffi::c_void,
        output_size: ::core::ffi::c_uint,
    ) -> HRESULT; // device.c
    pub fn wined3d_decoder_get_buffer(
        decoder: *mut wined3d_decoder,
        type_0: wined3d_decoder_buffer_type,
    ) -> *mut wined3d_resource; // device.c
    pub fn wined3d_decoder_output_view_create(
        desc: *const wined3d_view_desc,
        texture: *mut wined3d_texture,
        parent: *mut ::core::ffi::c_void,
        parent_ops: *const wined3d_parent_ops,
        view: *mut *mut wined3d_decoder_output_view,
    ) -> HRESULT; // view.c
    pub fn wined3d_decoder_output_view_decref(view: *mut wined3d_decoder_output_view) -> ULONG; // view.c
    pub fn wined3d_deferred_context_create(
        device: *mut wined3d_device,
        context: *mut *mut wined3d_device_context,
    ) -> HRESULT; // device.c
    pub fn wined3d_deferred_context_destroy(context: *mut wined3d_device_context); // device.c
    pub fn wined3d_deferred_context_record_command_list(
        context: *mut wined3d_device_context,
        restore: bool,
        list: *mut *mut wined3d_command_list,
    ) -> HRESULT; // device.c
    pub fn wined3d_depth_stencil_state_create(
        device: *mut wined3d_device,
        desc: *const wined3d_depth_stencil_state_desc,
        parent: *mut ::core::ffi::c_void,
        parent_ops: *const wined3d_parent_ops,
        state: *mut *mut wined3d_depth_stencil_state,
    ) -> HRESULT; // state.c
    pub fn wined3d_depth_stencil_state_decref(state: *mut wined3d_depth_stencil_state) -> ULONG; // state.c
    pub fn wined3d_depth_stencil_state_get_parent(
        state: *const wined3d_depth_stencil_state,
    ) -> *mut ::core::ffi::c_void; // device.c
    pub fn wined3d_depth_stencil_state_incref(state: *mut wined3d_depth_stencil_state) -> ULONG; // state.c
    pub fn wined3d_device_context_clear_rendertarget_view(
        context: *mut wined3d_device_context,
        view: *mut wined3d_rendertarget_view,
        rect: *const RECT,
        flags: ::core::ffi::c_uint,
        color: *const wined3d_color,
        depth: ::core::ffi::c_float,
        stencil: ::core::ffi::c_uint,
    ) -> HRESULT; // device.c
    pub fn wined3d_device_context_clear_uav_float(
        context: *mut wined3d_device_context,
        view: *mut wined3d_unordered_access_view,
        clear_value: *const wined3d_vec4,
    ); // device.c
    pub fn wined3d_device_context_clear_uav_uint(
        context: *mut wined3d_device_context,
        view: *mut wined3d_unordered_access_view,
        clear_value: *const wined3d_uvec4,
    ); // device.c
    pub fn wined3d_device_context_copy_resource(
        context: *mut wined3d_device_context,
        dst_resource: *mut wined3d_resource,
        src_resource: *mut wined3d_resource,
    ); // device.c
    pub fn wined3d_device_context_copy_sub_resource_region(
        context: *mut wined3d_device_context,
        dst_resource: *mut wined3d_resource,
        dst_sub_resource_idx: ::core::ffi::c_uint,
        dst_x: ::core::ffi::c_uint,
        dst_y: ::core::ffi::c_uint,
        dst_z: ::core::ffi::c_uint,
        src_resource: *mut wined3d_resource,
        src_sub_resource_idx: ::core::ffi::c_uint,
        src_box: *const wined3d_box,
        flags: ::core::ffi::c_uint,
    ) -> HRESULT; // device.c
    pub fn wined3d_device_context_copy_uav_counter(
        context: *mut wined3d_device_context,
        dst_buffer: *mut wined3d_buffer,
        offset: ::core::ffi::c_uint,
        uav: *mut wined3d_unordered_access_view,
    ); // device.c
    pub fn wined3d_device_context_discard_resource(
        context: *mut wined3d_device_context,
        resource: *mut wined3d_resource,
        desc: *const wined3d_view_desc,
    ); // device.c
    pub fn wined3d_device_context_dispatch(
        context: *mut wined3d_device_context,
        group_count_x: ::core::ffi::c_uint,
        group_count_y: ::core::ffi::c_uint,
        group_count_z: ::core::ffi::c_uint,
    ); // device.c
    pub fn wined3d_device_context_dispatch_indirect(
        context: *mut wined3d_device_context,
        buffer: *mut wined3d_buffer,
        offset: ::core::ffi::c_uint,
    ); // device.c
    pub fn wined3d_device_context_draw(
        context: *mut wined3d_device_context,
        start_vertex: ::core::ffi::c_uint,
        vertex_count: ::core::ffi::c_uint,
        start_instance: ::core::ffi::c_uint,
        instance_count: ::core::ffi::c_uint,
    ); // device.c
    pub fn wined3d_device_context_draw_indexed(
        context: *mut wined3d_device_context,
        base_vertex_index: ::core::ffi::c_int,
        start_index: ::core::ffi::c_uint,
        index_count: ::core::ffi::c_uint,
        start_instance: ::core::ffi::c_uint,
        instance_count: ::core::ffi::c_uint,
    ); // device.c
    pub fn wined3d_device_context_draw_indirect(
        context: *mut wined3d_device_context,
        buffer: *mut wined3d_buffer,
        offset: ::core::ffi::c_uint,
        indexed: bool,
    ); // device.c
    pub fn wined3d_device_context_execute_command_list(
        context: *mut wined3d_device_context,
        list: *mut wined3d_command_list,
        restore_state: bool,
    ); // device.c
    pub fn wined3d_device_context_flush(context: *mut wined3d_device_context); // device.c
    pub fn wined3d_device_context_generate_mipmaps(
        context: *mut wined3d_device_context,
        view: *mut wined3d_shader_resource_view,
    ); // device.c
    pub fn wined3d_device_context_get_blend_state(
        context: *const wined3d_device_context,
        blend_factor: *mut wined3d_color,
        sample_mask: *mut ::core::ffi::c_uint,
    ) -> *mut wined3d_blend_state; // device.c
    pub fn wined3d_device_context_get_constant_buffer(
        context: *const wined3d_device_context,
        shader_type: wined3d_shader_type,
        idx: ::core::ffi::c_uint,
        state: *mut wined3d_constant_buffer_state,
    ); // device.c
    pub fn wined3d_device_context_get_depth_stencil_state(
        context: *const wined3d_device_context,
        stencil_ref: *mut ::core::ffi::c_uint,
    ) -> *mut wined3d_depth_stencil_state; // device.c
    pub fn wined3d_device_context_get_depth_stencil_view(
        context: *const wined3d_device_context,
    ) -> *mut wined3d_rendertarget_view; // device.c
    pub fn wined3d_device_context_get_index_buffer(
        context: *const wined3d_device_context,
        format: *mut wined3d_format_id,
        offset: *mut ::core::ffi::c_uint,
    ) -> *mut wined3d_buffer; // device.c
    pub fn wined3d_device_context_get_predication(
        context: *mut wined3d_device_context,
        value: *mut BOOL,
    ) -> *mut wined3d_query; // device.c
    pub fn wined3d_device_context_get_primitive_type(
        context: *const wined3d_device_context,
        primitive_topology: *mut wined3d_primitive_type,
        patch_vertex_count: *mut ::core::ffi::c_uint,
    ); // device.c
    pub fn wined3d_device_context_get_rasterizer_state(
        context: *mut wined3d_device_context,
    ) -> *mut wined3d_rasterizer_state; // device.c
    pub fn wined3d_device_context_get_rendertarget_view(
        context: *const wined3d_device_context,
        view_idx: ::core::ffi::c_uint,
    ) -> *mut wined3d_rendertarget_view; // device.c
    pub fn wined3d_device_context_get_sampler(
        context: *const wined3d_device_context,
        shader_type: wined3d_shader_type,
        idx: ::core::ffi::c_uint,
    ) -> *mut wined3d_sampler; // device.c
    pub fn wined3d_device_context_get_scissor_rects(
        context: *const wined3d_device_context,
        rect_count: *mut ::core::ffi::c_uint,
        rects: *mut RECT,
    ); // device.c
    pub fn wined3d_device_context_get_shader(
        context: *const wined3d_device_context,
        type_0: wined3d_shader_type,
    ) -> *mut wined3d_shader; // device.c
    pub fn wined3d_device_context_get_shader_resource_view(
        context: *const wined3d_device_context,
        shader_type: wined3d_shader_type,
        idx: ::core::ffi::c_uint,
    ) -> *mut wined3d_shader_resource_view; // device.c
    pub fn wined3d_device_context_get_stream_output(
        context: *mut wined3d_device_context,
        idx: ::core::ffi::c_uint,
        offset: *mut ::core::ffi::c_uint,
    ) -> *mut wined3d_buffer; // device.c
    pub fn wined3d_device_context_get_stream_source(
        context: *const wined3d_device_context,
        stream_idx: ::core::ffi::c_uint,
        buffer: *mut *mut wined3d_buffer,
        offset: *mut ::core::ffi::c_uint,
        stride: *mut ::core::ffi::c_uint,
    ) -> HRESULT; // device.c
    pub fn wined3d_device_context_get_unordered_access_view(
        context: *const wined3d_device_context,
        pipeline: wined3d_pipeline,
        idx: ::core::ffi::c_uint,
    ) -> *mut wined3d_unordered_access_view; // device.c
    pub fn wined3d_device_context_get_vertex_declaration(
        device: *const wined3d_device_context,
    ) -> *mut wined3d_vertex_declaration; // device.c
    pub fn wined3d_device_context_get_viewports(
        context: *const wined3d_device_context,
        viewport_count: *mut ::core::ffi::c_uint,
        viewports: *mut wined3d_viewport,
    ); // device.c
    pub fn wined3d_device_context_issue_query(
        context: *mut wined3d_device_context,
        query: *mut wined3d_query,
        flags: ::core::ffi::c_uint,
    ); // device.c
    pub fn wined3d_device_context_map(
        context: *mut wined3d_device_context,
        resource: *mut wined3d_resource,
        sub_resource_idx: ::core::ffi::c_uint,
        map_desc: *mut wined3d_map_desc,
        box_0: *const wined3d_box,
        flags: ::core::ffi::c_uint,
    ) -> HRESULT; // device.c
    pub fn wined3d_device_context_reset_state(context: *mut wined3d_device_context); // device.c
    pub fn wined3d_device_context_resolve_sub_resource(
        context: *mut wined3d_device_context,
        dst_resource: *mut wined3d_resource,
        dst_sub_resource_idx: ::core::ffi::c_uint,
        src_resource: *mut wined3d_resource,
        src_sub_resource_idx: ::core::ffi::c_uint,
        flags: uint32_t,
        format_id: wined3d_format_id,
    ); // device.c
    pub fn wined3d_device_context_set_blend_state(
        context: *mut wined3d_device_context,
        state: *mut wined3d_blend_state,
        blend_factor: *const wined3d_color,
        sample_mask: ::core::ffi::c_uint,
    ); // device.c
    pub fn wined3d_device_context_set_constant_buffers(
        context: *mut wined3d_device_context,
        type_0: wined3d_shader_type,
        start_idx: ::core::ffi::c_uint,
        count: ::core::ffi::c_uint,
        buffers: *const wined3d_constant_buffer_state,
    ); // device.c
    pub fn wined3d_device_context_set_depth_stencil_state(
        context: *mut wined3d_device_context,
        depth_stencil_state: *mut wined3d_depth_stencil_state,
        stencil_ref: ::core::ffi::c_uint,
    ); // device.c
    pub fn wined3d_device_context_set_index_buffer(
        context: *mut wined3d_device_context,
        buffer: *mut wined3d_buffer,
        format_id: wined3d_format_id,
        offset: ::core::ffi::c_uint,
    ); // device.c
    pub fn wined3d_device_context_set_predication(
        context: *mut wined3d_device_context,
        predicate: *mut wined3d_query,
        value: BOOL,
    ); // device.c
    pub fn wined3d_device_context_set_primitive_type(
        context: *mut wined3d_device_context,
        primitive_topology: wined3d_primitive_type,
        patch_vertex_count: ::core::ffi::c_uint,
    ); // device.c
    pub fn wined3d_device_context_set_rasterizer_state(
        context: *mut wined3d_device_context,
        rasterizer_state: *mut wined3d_rasterizer_state,
    ); // device.c
    pub fn wined3d_device_context_set_render_targets_and_unordered_access_views(
        context: *mut wined3d_device_context,
        rtv_count: ::core::ffi::c_uint,
        render_target_views: *const *mut wined3d_rendertarget_view,
        depth_stencil_view: *mut wined3d_rendertarget_view,
        uav_count: UINT,
        unordered_access_views: *const *mut wined3d_unordered_access_view,
        initial_counts: *const ::core::ffi::c_uint,
    ); // device.c
    pub fn wined3d_device_context_set_samplers(
        context: *mut wined3d_device_context,
        type_0: wined3d_shader_type,
        start_idx: ::core::ffi::c_uint,
        count: ::core::ffi::c_uint,
        samplers: *const *mut wined3d_sampler,
    ); // device.c
    pub fn wined3d_device_context_set_scissor_rects(
        context: *mut wined3d_device_context,
        rect_count: ::core::ffi::c_uint,
        rects: *const RECT,
    ); // device.c
    pub fn wined3d_device_context_set_shader(
        context: *mut wined3d_device_context,
        type_0: wined3d_shader_type,
        shader: *mut wined3d_shader,
    ); // device.c
    pub fn wined3d_device_context_set_shader_resource_views(
        context: *mut wined3d_device_context,
        type_0: wined3d_shader_type,
        start_idx: ::core::ffi::c_uint,
        count: ::core::ffi::c_uint,
        views: *const *mut wined3d_shader_resource_view,
    ); // device.c
    pub fn wined3d_device_context_set_state(
        context: *mut wined3d_device_context,
        state: *mut wined3d_state,
    ); // device.c
    pub fn wined3d_device_context_set_stream_outputs(
        context: *mut wined3d_device_context,
        outputs: *const wined3d_stream_output,
    ); // device.c
    pub fn wined3d_device_context_set_stream_sources(
        context: *mut wined3d_device_context,
        start_idx: ::core::ffi::c_uint,
        count: ::core::ffi::c_uint,
        streams: *const wined3d_stream_state,
    ) -> HRESULT; // device.c
    pub fn wined3d_device_context_set_unordered_access_views(
        context: *mut wined3d_device_context,
        pipeline: wined3d_pipeline,
        start_idx: ::core::ffi::c_uint,
        count: ::core::ffi::c_uint,
        uavs: *const *mut wined3d_unordered_access_view,
        initial_counts: *const ::core::ffi::c_uint,
    ); // device.c
    pub fn wined3d_device_context_set_vertex_declaration(
        context: *mut wined3d_device_context,
        declaration: *mut wined3d_vertex_declaration,
    ); // device.c
    pub fn wined3d_device_context_set_viewports(
        context: *mut wined3d_device_context,
        viewport_count: ::core::ffi::c_uint,
        viewports: *const wined3d_viewport,
    ); // device.c
    pub fn wined3d_device_context_unmap(
        context: *mut wined3d_device_context,
        resource: *mut wined3d_resource,
        sub_resource_idx: ::core::ffi::c_uint,
    ) -> HRESULT; // device.c
    pub fn wined3d_device_context_update_sub_resource(
        context: *mut wined3d_device_context,
        resource: *mut wined3d_resource,
        sub_resource_idx: ::core::ffi::c_uint,
        box_0: *const wined3d_box,
        data: *const ::core::ffi::c_void,
        row_pitch: ::core::ffi::c_uint,
        depth_pitch: ::core::ffi::c_uint,
        flags: ::core::ffi::c_uint,
    ); // device.c
    pub fn wined3d_device_decref(device: *mut wined3d_device) -> ULONG; // device.c
    pub fn wined3d_device_get_creation_parameters(
        device: *const wined3d_device,
        creation_parameters: *mut wined3d_device_creation_parameters,
    ); // device.c
    pub fn wined3d_device_get_device_caps(
        device: *const wined3d_device,
        caps: *mut wined3d_caps,
    ) -> HRESULT; // device.c
    pub fn wined3d_device_get_immediate_context(
        device: *mut wined3d_device,
    ) -> *mut wined3d_device_context; // device.c
    pub fn wined3d_device_get_state(device: *mut wined3d_device) -> *mut wined3d_state; // device.c
    pub fn wined3d_device_get_wined3d(device: *const wined3d_device) -> *mut wined3d; // device.c
    pub fn wined3d_device_incref(device: *mut wined3d_device) -> ULONG; // device.c
    pub fn wined3d_get_adapter(
        wined3d: *const wined3d,
        idx: ::core::ffi::c_uint,
    ) -> *mut wined3d_adapter; // device.c
    pub fn wined3d_query_create(
        device: *mut wined3d_device,
        type_0: wined3d_query_type,
        parent: *mut ::core::ffi::c_void,
        parent_ops: *const wined3d_parent_ops,
        query: *mut *mut wined3d_query,
    ) -> HRESULT; // async.c
    pub fn wined3d_query_decref(query: *mut wined3d_query) -> ULONG; // async.c
    pub fn wined3d_query_get_data(
        query: *mut wined3d_query,
        data: *mut ::core::ffi::c_void,
        data_size: UINT,
        flags: uint32_t,
    ) -> HRESULT; // async.c
    pub fn wined3d_query_get_data_size(query: *const wined3d_query) -> UINT; // async.c
    pub fn wined3d_query_get_parent(query: *const wined3d_query) -> *mut ::core::ffi::c_void; // device.c
    pub fn wined3d_query_incref(query: *mut wined3d_query) -> ULONG; // async.c
    pub fn wined3d_query_issue(query: *mut wined3d_query, flags: uint32_t) -> HRESULT; // async.c
    pub fn wined3d_rasterizer_state_create(
        device: *mut wined3d_device,
        desc: *const wined3d_rasterizer_state_desc,
        parent: *mut ::core::ffi::c_void,
        parent_ops: *const wined3d_parent_ops,
        state: *mut *mut wined3d_rasterizer_state,
    ) -> HRESULT; // state.c
    pub fn wined3d_rasterizer_state_decref(state: *mut wined3d_rasterizer_state) -> ULONG; // state.c
    pub fn wined3d_rasterizer_state_get_parent(
        state: *const wined3d_rasterizer_state,
    ) -> *mut ::core::ffi::c_void; // device.c
    pub fn wined3d_rasterizer_state_incref(state: *mut wined3d_rasterizer_state) -> ULONG; // state.c
    pub fn wined3d_rendertarget_view_create(
        desc: *const wined3d_view_desc,
        resource: *mut wined3d_resource,
        parent: *mut ::core::ffi::c_void,
        parent_ops: *const wined3d_parent_ops,
        view: *mut *mut wined3d_rendertarget_view,
    ) -> HRESULT; // view.c
    pub fn wined3d_rendertarget_view_decref(view: *mut wined3d_rendertarget_view) -> ULONG; // view.c
    pub fn wined3d_rendertarget_view_get_parent(
        view: *const wined3d_rendertarget_view,
    ) -> *mut ::core::ffi::c_void; // device.c
    pub fn wined3d_rendertarget_view_incref(view: *mut wined3d_rendertarget_view) -> ULONG; // view.c
    pub fn wined3d_resource_get_desc(
        resource: *const wined3d_resource,
        desc: *mut wined3d_resource_desc,
    ); // device.c
    pub fn wined3d_resource_map(
        resource: *mut wined3d_resource,
        sub_resource_idx: ::core::ffi::c_uint,
        map_desc: *mut wined3d_map_desc,
        box_0: *const wined3d_box,
        flags: uint32_t,
    ) -> HRESULT; // buffer.c
    pub fn wined3d_resource_set_parent(
        resource: *mut wined3d_resource,
        parent: *mut ::core::ffi::c_void,
        parent_ops: *const wined3d_parent_ops,
    ); // texture.c
    pub fn wined3d_resource_unmap(
        resource: *mut wined3d_resource,
        sub_resource_idx: ::core::ffi::c_uint,
    ) -> HRESULT; // buffer.c
    pub fn wined3d_sampler_create(
        device: *mut wined3d_device,
        desc: *const wined3d_sampler_desc,
        parent: *mut ::core::ffi::c_void,
        parent_ops: *const wined3d_parent_ops,
        sampler: *mut *mut wined3d_sampler,
    ) -> HRESULT; // state.c
    pub fn wined3d_sampler_decref(sampler: *mut wined3d_sampler) -> ULONG; // state.c
    pub fn wined3d_sampler_get_parent(sampler: *const wined3d_sampler) -> *mut ::core::ffi::c_void; // device.c
    pub fn wined3d_sampler_incref(sampler: *mut wined3d_sampler) -> ULONG; // state.c
    pub fn wined3d_shader_create_cs(
        device: *mut wined3d_device,
        desc: *const wined3d_shader_desc,
        parent: *mut ::core::ffi::c_void,
        parent_ops: *const wined3d_parent_ops,
        shader: *mut *mut wined3d_shader,
    ) -> HRESULT; // shader.c
    pub fn wined3d_shader_create_ds(
        device: *mut wined3d_device,
        desc: *const wined3d_shader_desc,
        parent: *mut ::core::ffi::c_void,
        parent_ops: *const wined3d_parent_ops,
        shader: *mut *mut wined3d_shader,
    ) -> HRESULT; // shader.c
    pub fn wined3d_shader_create_gs(
        device: *mut wined3d_device,
        desc: *const wined3d_shader_desc,
        so_desc: *const wined3d_stream_output_desc,
        parent: *mut ::core::ffi::c_void,
        parent_ops: *const wined3d_parent_ops,
        shader: *mut *mut wined3d_shader,
    ) -> HRESULT; // shader.c
    pub fn wined3d_shader_create_hs(
        device: *mut wined3d_device,
        desc: *const wined3d_shader_desc,
        parent: *mut ::core::ffi::c_void,
        parent_ops: *const wined3d_parent_ops,
        shader: *mut *mut wined3d_shader,
    ) -> HRESULT; // shader.c
    pub fn wined3d_shader_create_ps(
        device: *mut wined3d_device,
        desc: *const wined3d_shader_desc,
        parent: *mut ::core::ffi::c_void,
        parent_ops: *const wined3d_parent_ops,
        shader: *mut *mut wined3d_shader,
    ) -> HRESULT; // shader.c
    pub fn wined3d_shader_create_vs(
        device: *mut wined3d_device,
        desc: *const wined3d_shader_desc,
        parent: *mut ::core::ffi::c_void,
        parent_ops: *const wined3d_parent_ops,
        shader: *mut *mut wined3d_shader,
    ) -> HRESULT; // shader.c
    pub fn wined3d_shader_decref(shader: *mut wined3d_shader) -> ULONG; // shader.c
    pub fn wined3d_shader_get_parent(shader: *const wined3d_shader) -> *mut ::core::ffi::c_void; // device.c
    pub fn wined3d_shader_incref(shader: *mut wined3d_shader) -> ULONG; // shader.c
    pub fn wined3d_shader_resource_view_create(
        desc: *const wined3d_view_desc,
        resource: *mut wined3d_resource,
        parent: *mut ::core::ffi::c_void,
        parent_ops: *const wined3d_parent_ops,
        view: *mut *mut wined3d_shader_resource_view,
    ) -> HRESULT; // view.c
    pub fn wined3d_shader_resource_view_decref(view: *mut wined3d_shader_resource_view) -> ULONG; // view.c
    pub fn wined3d_shader_resource_view_get_parent(
        view: *const wined3d_shader_resource_view,
    ) -> *mut ::core::ffi::c_void; // device.c
    pub fn wined3d_shader_resource_view_incref(view: *mut wined3d_shader_resource_view) -> ULONG; // view.c
    pub fn wined3d_state_create(
        device: *mut wined3d_device,
        levels: *const wined3d_feature_level,
        level_count: ::core::ffi::c_uint,
        state: *mut *mut wined3d_state,
    ) -> HRESULT; // device.c
    pub fn wined3d_state_destroy(state: *mut wined3d_state); // device.c
    pub fn wined3d_state_get_feature_level(state: *const wined3d_state) -> wined3d_feature_level; // device.c
    pub fn wined3d_swapchain_decref(swapchain: *mut wined3d_swapchain) -> ULONG; // texture.c
    pub fn wined3d_swapchain_incref(swapchain: *mut wined3d_swapchain) -> ULONG; // texture.c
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
    ) -> HRESULT; // texture.c
    pub fn wined3d_texture_decref(texture: *mut wined3d_texture) -> ULONG; // texture.c
    pub fn wined3d_texture_get_resource(texture: *mut wined3d_texture) -> *mut wined3d_resource; // device.c
    pub fn wined3d_texture_get_swapchain(texture: *mut wined3d_texture) -> *mut wined3d_swapchain; // texture.c
    pub fn wined3d_texture_incref(texture: *mut wined3d_texture) -> ULONG; // texture.c
    pub fn wined3d_unordered_access_view_create(
        desc: *const wined3d_view_desc,
        resource: *mut wined3d_resource,
        parent: *mut ::core::ffi::c_void,
        parent_ops: *const wined3d_parent_ops,
        view: *mut *mut wined3d_unordered_access_view,
    ) -> HRESULT; // view.c
    pub fn wined3d_unordered_access_view_decref(view: *mut wined3d_unordered_access_view) -> ULONG; // view.c
    pub fn wined3d_unordered_access_view_get_parent(
        view: *const wined3d_unordered_access_view,
    ) -> *mut ::core::ffi::c_void; // device.c
    pub fn wined3d_unordered_access_view_incref(view: *mut wined3d_unordered_access_view) -> ULONG; // view.c
    pub fn wined3d_vertex_declaration_create(
        device: *mut wined3d_device,
        elements: *const wined3d_vertex_element,
        element_count: UINT,
        shader: *const wined3d_shader,
        parent: *mut ::core::ffi::c_void,
        parent_ops: *const wined3d_parent_ops,
        declaration: *mut *mut wined3d_vertex_declaration,
    ) -> HRESULT; // inputlayout.c
    pub fn wined3d_vertex_declaration_decref(declaration: *mut wined3d_vertex_declaration) -> ULONG; // inputlayout.c
    pub fn wined3d_vertex_declaration_get_parent(
        declaration: *const wined3d_vertex_declaration,
    ) -> *mut ::core::ffi::c_void; // device.c
    pub fn wined3d_vertex_declaration_incref(declaration: *mut wined3d_vertex_declaration) -> ULONG; // inputlayout.c
}
extern "system" {
    pub fn CreateDXGIFactory1(riid: *const IID, factory: *mut *mut ::core::ffi::c_void) -> HRESULT; // d3d11_main.c
    pub fn DXGID3D10CreateDevice(
        d3d10core: HMODULE,
        factory: *mut IDXGIFactory,
        adapter: *mut IDXGIAdapter,
        flags: ::core::ffi::c_uint,
        feature_levels: *const D3D_FEATURE_LEVEL,
        level_count: ::core::ffi::c_uint,
        device: *mut *mut ::core::ffi::c_void,
    ) -> HRESULT; // d3d11_main.c
    pub fn DXGID3D10RegisterLayers(layers: *const dxgi_device_layer, layer_count: UINT) -> HRESULT; // d3d11_main.c
    pub fn wined3d_mutex_lock(); // async.c
    pub fn wined3d_mutex_unlock(); // async.c
}
pub use crate::types::DXVA_ModeH264_E as DXVA_ModeH264_VLD_NoFGT; // sdk alias
pub use win32macros_rust::WINE_ERR as ERR; // sdk alias
pub use win32macros_rust::WINE_FIXME as FIXME; // sdk alias
pub use win32macros_rust::WINE_TRACE as TRACE; // sdk alias
pub use win32macros_rust::WINE_WARN as WARN; // sdk alias
pub use crate::prelude::_stricmp as stricmp; // sdk alias
// ==== end port externs ====

// ==== port resolve: wine debug channels (generated) ====
pub type __wine_debug_class = ::core::ffi::c_int; // enum, wine/debug.h
#[repr(C)]
pub struct __wine_debug_channel { // wine/debug.h
    pub flags: ::core::ffi::c_uchar,
    pub name: [::core::ffi::c_char; 15],
}
pub static mut __wine_dbch_d3d11: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x64\x33\x64\x31\x31\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch___default: *mut __wine_debug_channel =
    unsafe { &raw mut __wine_dbch_d3d11 };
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
pub static DXVA_ModeH264_E: GUID = GUID { Data1: 0x1b81be68, Data2: 0xa0c7, Data3: 0x11d3, Data4: [0xb9, 0x84, 0x00, 0xc0, 0x4f, 0x2e, 0x73, 0xc5] };
#[no_mangle]
pub static IID_IWineDXGIDevice: GUID = GUID { Data1: 0x3e1ff30b, Data2: 0xc951, Data3: 0x48c3, Data4: [0xb0, 0x10, 0x0f, 0xb4, 0x9f, 0x3d, 0xca, 0x71] };
#[no_mangle]
pub static IID_IWineDXGIDeviceParent: GUID = GUID { Data1: 0xf2b918f3, Data2: 0x603f, Data3: 0x430a, Data4: [0x9c, 0xcd, 0x55, 0x87, 0x2b, 0x6e, 0x85, 0xdf] };
// ==== end INITGUID storage ====
