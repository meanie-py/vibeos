//! d3d10-rust prelude — the single import surface the translated modules use.
//! Bridges the bindgen `types` island and the translated C. Anything bindgen leaves out
//! (CRT, inlines, sibling-C externs, hand-transcribed consts) is declared here ONCE.
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

pub use crate::types::*;
pub use core::ffi::{
    c_char, c_float, c_int, c_long, c_longlong, c_short, c_uchar, c_uint, c_ulonglong, c_ushort,
    c_void,
};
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
// <assert.h>-style `assert!`: win32macros_rust's, forwarded so it beats core's prelude `assert!`.
macro_rules! assert {
    ($($t:tt)*) => { ::win32macros_rust::assert!($($t)*) };
}

// The island re-exports the base NT identity: pub use ntdll_sys::nt::*;

// ==== port resolve: tree consensus (generated -- re-run `rustconv port resolve`) ====
pub const D3D10_BIND_CONSTANT_BUFFER: D3D10_BIND_FLAG = D3D10_BIND_FLAG_D3D10_BIND_CONSTANT_BUFFER; // island enum // gen:c7a9241b9299
pub const D3D10_BIND_SHADER_RESOURCE: D3D10_BIND_FLAG = D3D10_BIND_FLAG_D3D10_BIND_SHADER_RESOURCE; // island enum // gen:eb8d91e28fce
pub const D3D10_BLEND_INV_SRC_ALPHA: D3D10_BLEND = D3D10_BLEND_D3D10_BLEND_INV_SRC_ALPHA; // island enum // gen:43183d3084c7
pub const D3D10_BLEND_OP_ADD: D3D10_BLEND_OP = D3D10_BLEND_OP_D3D10_BLEND_OP_ADD; // island enum // gen:cb2fdacedfb6
pub const D3D10_BLEND_SRC_ALPHA: D3D10_BLEND = D3D10_BLEND_D3D10_BLEND_SRC_ALPHA; // island enum // gen:3da2ed1462b2
pub const D3D10_COMPARISON_ALWAYS: D3D10_COMPARISON_FUNC = D3D10_COMPARISON_FUNC_D3D10_COMPARISON_ALWAYS; // island enum // gen:0ca87077f51b
pub const D3D10_COMPARISON_LESS: D3D10_COMPARISON_FUNC = D3D10_COMPARISON_FUNC_D3D10_COMPARISON_LESS; // island enum // gen:806530265b88
pub const D3D10_COMPARISON_NEVER: D3D10_COMPARISON_FUNC = D3D10_COMPARISON_FUNC_D3D10_COMPARISON_NEVER; // island enum // gen:17b5abfad8b0
pub const D3D10_CULL_BACK: D3D10_CULL_MODE = D3D10_CULL_MODE_D3D10_CULL_BACK; // island enum // gen:194a38916ff8
pub const D3D10_DEPTH_WRITE_MASK_ALL: D3D10_DEPTH_WRITE_MASK = D3D10_DEPTH_WRITE_MASK_D3D10_DEPTH_WRITE_MASK_ALL; // island enum // gen:94cdcebb925f
pub const D3D10_DRIVER_TYPE_HARDWARE: D3D10_DRIVER_TYPE = D3D10_DRIVER_TYPE_D3D10_DRIVER_TYPE_HARDWARE; // island enum // gen:08f4c6601878
pub const D3D10_DRIVER_TYPE_NULL: D3D10_DRIVER_TYPE = D3D10_DRIVER_TYPE_D3D10_DRIVER_TYPE_NULL; // island enum // gen:fb9d79cb221f
pub const D3D10_DRIVER_TYPE_REFERENCE: D3D10_DRIVER_TYPE = D3D10_DRIVER_TYPE_D3D10_DRIVER_TYPE_REFERENCE; // island enum // gen:16445e183a3d
pub const D3D10_DRIVER_TYPE_SOFTWARE: D3D10_DRIVER_TYPE = D3D10_DRIVER_TYPE_D3D10_DRIVER_TYPE_SOFTWARE; // island enum // gen:2ef3fd07353d
pub const D3D10_DRIVER_TYPE_WARP: D3D10_DRIVER_TYPE = D3D10_DRIVER_TYPE_D3D10_DRIVER_TYPE_WARP; // island enum // gen:97de65c1f3a8
pub const D3D10_DST_GS: _D3D10_DEVICE_STATE_TYPES = _D3D10_DEVICE_STATE_TYPES_D3D10_DST_GS; // island enum // gen:fe5c58ece48c
pub const D3D10_DST_GS_CONSTANT_BUFFERS: _D3D10_DEVICE_STATE_TYPES = _D3D10_DEVICE_STATE_TYPES_D3D10_DST_GS_CONSTANT_BUFFERS; // island enum // gen:6ada6db2fa86
pub const D3D10_DST_GS_SAMPLERS: _D3D10_DEVICE_STATE_TYPES = _D3D10_DEVICE_STATE_TYPES_D3D10_DST_GS_SAMPLERS; // island enum // gen:51b454f2949a
pub const D3D10_DST_GS_SHADER_RESOURCES: _D3D10_DEVICE_STATE_TYPES = _D3D10_DEVICE_STATE_TYPES_D3D10_DST_GS_SHADER_RESOURCES; // island enum // gen:a8e4f43ba914
pub const D3D10_DST_IA_INDEX_BUFFER: _D3D10_DEVICE_STATE_TYPES = _D3D10_DEVICE_STATE_TYPES_D3D10_DST_IA_INDEX_BUFFER; // island enum // gen:ccd273ba5381
pub const D3D10_DST_IA_INPUT_LAYOUT: _D3D10_DEVICE_STATE_TYPES = _D3D10_DEVICE_STATE_TYPES_D3D10_DST_IA_INPUT_LAYOUT; // island enum // gen:15baafa6edad
pub const D3D10_DST_IA_PRIMITIVE_TOPOLOGY: _D3D10_DEVICE_STATE_TYPES = _D3D10_DEVICE_STATE_TYPES_D3D10_DST_IA_PRIMITIVE_TOPOLOGY; // island enum // gen:85fcdcd8d01b
pub const D3D10_DST_IA_VERTEX_BUFFERS: _D3D10_DEVICE_STATE_TYPES = _D3D10_DEVICE_STATE_TYPES_D3D10_DST_IA_VERTEX_BUFFERS; // island enum // gen:0177c3d975b1
pub const D3D10_DST_OM_BLEND_STATE: _D3D10_DEVICE_STATE_TYPES = _D3D10_DEVICE_STATE_TYPES_D3D10_DST_OM_BLEND_STATE; // island enum // gen:30da01d67409
pub const D3D10_DST_OM_DEPTH_STENCIL_STATE: _D3D10_DEVICE_STATE_TYPES = _D3D10_DEVICE_STATE_TYPES_D3D10_DST_OM_DEPTH_STENCIL_STATE; // island enum // gen:612ed33750ab
pub const D3D10_DST_OM_RENDER_TARGETS: _D3D10_DEVICE_STATE_TYPES = _D3D10_DEVICE_STATE_TYPES_D3D10_DST_OM_RENDER_TARGETS; // island enum // gen:3e6342f2a068
pub const D3D10_DST_PREDICATION: _D3D10_DEVICE_STATE_TYPES = _D3D10_DEVICE_STATE_TYPES_D3D10_DST_PREDICATION; // island enum // gen:5be98a4c9a7d
pub const D3D10_DST_PS: _D3D10_DEVICE_STATE_TYPES = _D3D10_DEVICE_STATE_TYPES_D3D10_DST_PS; // island enum // gen:9b02a15fe3b0
pub const D3D10_DST_PS_CONSTANT_BUFFERS: _D3D10_DEVICE_STATE_TYPES = _D3D10_DEVICE_STATE_TYPES_D3D10_DST_PS_CONSTANT_BUFFERS; // island enum // gen:e68bd2bfb74e
pub const D3D10_DST_PS_SAMPLERS: _D3D10_DEVICE_STATE_TYPES = _D3D10_DEVICE_STATE_TYPES_D3D10_DST_PS_SAMPLERS; // island enum // gen:d10bd6142890
pub const D3D10_DST_PS_SHADER_RESOURCES: _D3D10_DEVICE_STATE_TYPES = _D3D10_DEVICE_STATE_TYPES_D3D10_DST_PS_SHADER_RESOURCES; // island enum // gen:6db4d48f804b
pub const D3D10_DST_RS_RASTERIZER_STATE: _D3D10_DEVICE_STATE_TYPES = _D3D10_DEVICE_STATE_TYPES_D3D10_DST_RS_RASTERIZER_STATE; // island enum // gen:b2e9e9a2cb20
pub const D3D10_DST_RS_SCISSOR_RECTS: _D3D10_DEVICE_STATE_TYPES = _D3D10_DEVICE_STATE_TYPES_D3D10_DST_RS_SCISSOR_RECTS; // island enum // gen:0b3f89c3e616
pub const D3D10_DST_RS_VIEWPORTS: _D3D10_DEVICE_STATE_TYPES = _D3D10_DEVICE_STATE_TYPES_D3D10_DST_RS_VIEWPORTS; // island enum // gen:f72cdb2e0fb5
pub const D3D10_DST_SO_BUFFERS: _D3D10_DEVICE_STATE_TYPES = _D3D10_DEVICE_STATE_TYPES_D3D10_DST_SO_BUFFERS; // island enum // gen:d06e17c24e7a
pub const D3D10_DST_VS: _D3D10_DEVICE_STATE_TYPES = _D3D10_DEVICE_STATE_TYPES_D3D10_DST_VS; // island enum // gen:e71a274ba89b
pub const D3D10_DST_VS_CONSTANT_BUFFERS: _D3D10_DEVICE_STATE_TYPES = _D3D10_DEVICE_STATE_TYPES_D3D10_DST_VS_CONSTANT_BUFFERS; // island enum // gen:1ad543267b5a
pub const D3D10_DST_VS_SAMPLERS: _D3D10_DEVICE_STATE_TYPES = _D3D10_DEVICE_STATE_TYPES_D3D10_DST_VS_SAMPLERS; // island enum // gen:a08f611f121a
pub const D3D10_DST_VS_SHADER_RESOURCES: _D3D10_DEVICE_STATE_TYPES = _D3D10_DEVICE_STATE_TYPES_D3D10_DST_VS_SHADER_RESOURCES; // island enum // gen:1b067706f860
pub const D3D10_EFFECT_IS_POOL: d3d10_effect_flags = d3d10_effect_flags_D3D10_EFFECT_IS_POOL; // island enum // gen:4ed869d026dd
pub const D3D10_EFFECT_OPTIMIZED: d3d10_effect_flags = d3d10_effect_flags_D3D10_EFFECT_OPTIMIZED; // island enum // gen:f262c7b621d8
pub const D3D10_EOO_ANONYMOUS_SHADER: d3d10_effect_object_operation = d3d10_effect_object_operation_D3D10_EOO_ANONYMOUS_SHADER; // island enum // gen:c48756650d25
pub const D3D10_EOO_CONST: d3d10_effect_object_operation = d3d10_effect_object_operation_D3D10_EOO_CONST; // island enum // gen:2dc4ce29e951
pub const D3D10_EOO_CONST_INDEX: d3d10_effect_object_operation = d3d10_effect_object_operation_D3D10_EOO_CONST_INDEX; // island enum // gen:d713e7207165
pub const D3D10_EOO_INDEX_EXPRESSION: d3d10_effect_object_operation = d3d10_effect_object_operation_D3D10_EOO_INDEX_EXPRESSION; // island enum // gen:d8724db41cb9
pub const D3D10_EOO_VALUE_EXPRESSION: d3d10_effect_object_operation = d3d10_effect_object_operation_D3D10_EOO_VALUE_EXPRESSION; // island enum // gen:8a2aadbac7df
pub const D3D10_EOO_VAR: d3d10_effect_object_operation = d3d10_effect_object_operation_D3D10_EOO_VAR; // island enum // gen:717c00d7711c
pub const D3D10_EOT_FLAG_GS_SO: d3d10_effect_object_type_flags = d3d10_effect_object_type_flags_D3D10_EOT_FLAG_GS_SO; // island enum // gen:4a5373fac80f
pub const D3D10_FILL_SOLID: D3D10_FILL_MODE = D3D10_FILL_MODE_D3D10_FILL_SOLID; // island enum // gen:3e5ee94140a8
pub const D3D10_FILTER_MIN_MAG_MIP_POINT: D3D10_FILTER = D3D10_FILTER_D3D10_FILTER_MIN_MAG_MIP_POINT; // island enum // gen:adee8da9c224
pub const D3D10_SIT_CBUFFER: _D3D_SHADER_INPUT_TYPE = _D3D_SHADER_INPUT_TYPE_D3D10_SIT_CBUFFER; // island enum // gen:64e11a353034
pub const D3D10_SIT_SAMPLER: _D3D_SHADER_INPUT_TYPE = _D3D_SHADER_INPUT_TYPE_D3D10_SIT_SAMPLER; // island enum // gen:6977390af60f
pub const D3D10_SIT_TBUFFER: _D3D_SHADER_INPUT_TYPE = _D3D_SHADER_INPUT_TYPE_D3D10_SIT_TBUFFER; // island enum // gen:3c85892441b3
pub const D3D10_SIT_TEXTURE: _D3D_SHADER_INPUT_TYPE = _D3D_SHADER_INPUT_TYPE_D3D10_SIT_TEXTURE; // island enum // gen:b5996a70019c
pub const D3D10_STENCIL_OP_KEEP: D3D10_STENCIL_OP = D3D10_STENCIL_OP_D3D10_STENCIL_OP_KEEP; // island enum // gen:b85a2e5619c9
pub const D3D10_SVC_MATRIX_COLUMNS: _D3D_SHADER_VARIABLE_CLASS = _D3D_SHADER_VARIABLE_CLASS_D3D10_SVC_MATRIX_COLUMNS; // island enum // gen:f8fe8c1a3cac
pub const D3D10_SVC_MATRIX_ROWS: _D3D_SHADER_VARIABLE_CLASS = _D3D_SHADER_VARIABLE_CLASS_D3D10_SVC_MATRIX_ROWS; // island enum // gen:5a79f6678e05
pub const D3D10_SVC_OBJECT: _D3D_SHADER_VARIABLE_CLASS = _D3D_SHADER_VARIABLE_CLASS_D3D10_SVC_OBJECT; // island enum // gen:783bb675cb49
pub const D3D10_SVC_SCALAR: _D3D_SHADER_VARIABLE_CLASS = _D3D_SHADER_VARIABLE_CLASS_D3D10_SVC_SCALAR; // island enum // gen:968009e33f3c
pub const D3D10_SVC_STRUCT: _D3D_SHADER_VARIABLE_CLASS = _D3D_SHADER_VARIABLE_CLASS_D3D10_SVC_STRUCT; // island enum // gen:ab63cd519ffc
pub const D3D10_SVC_VECTOR: _D3D_SHADER_VARIABLE_CLASS = _D3D_SHADER_VARIABLE_CLASS_D3D10_SVC_VECTOR; // island enum // gen:28b396b83ee9
pub const D3D10_SVT_BLEND: _D3D_SHADER_VARIABLE_TYPE = _D3D_SHADER_VARIABLE_TYPE_D3D10_SVT_BLEND; // island enum // gen:8e74f5f53907
pub const D3D10_SVT_BOOL: _D3D_SHADER_VARIABLE_TYPE = _D3D_SHADER_VARIABLE_TYPE_D3D10_SVT_BOOL; // island enum // gen:8c14b11fa6d6
pub const D3D10_SVT_BUFFER: _D3D_SHADER_VARIABLE_TYPE = _D3D_SHADER_VARIABLE_TYPE_D3D10_SVT_BUFFER; // island enum // gen:29b46a1e0a31
pub const D3D10_SVT_CBUFFER: _D3D_SHADER_VARIABLE_TYPE = _D3D_SHADER_VARIABLE_TYPE_D3D10_SVT_CBUFFER; // island enum // gen:263f66d7d975
pub const D3D10_SVT_DEPTHSTENCIL: _D3D_SHADER_VARIABLE_TYPE = _D3D_SHADER_VARIABLE_TYPE_D3D10_SVT_DEPTHSTENCIL; // island enum // gen:16481bd5a09d
pub const D3D10_SVT_DEPTHSTENCILVIEW: _D3D_SHADER_VARIABLE_TYPE = _D3D_SHADER_VARIABLE_TYPE_D3D10_SVT_DEPTHSTENCILVIEW; // island enum // gen:2ec25a7e4f8d
pub const D3D10_SVT_FLOAT: _D3D_SHADER_VARIABLE_TYPE = _D3D_SHADER_VARIABLE_TYPE_D3D10_SVT_FLOAT; // island enum // gen:d7dd240d2f0e
pub const D3D10_SVT_GEOMETRYSHADER: _D3D_SHADER_VARIABLE_TYPE = _D3D_SHADER_VARIABLE_TYPE_D3D10_SVT_GEOMETRYSHADER; // island enum // gen:ffa77dc70eef
pub const D3D10_SVT_INT: _D3D_SHADER_VARIABLE_TYPE = _D3D_SHADER_VARIABLE_TYPE_D3D10_SVT_INT; // island enum // gen:99dd487ad6ae
pub const D3D10_SVT_PIXELSHADER: _D3D_SHADER_VARIABLE_TYPE = _D3D_SHADER_VARIABLE_TYPE_D3D10_SVT_PIXELSHADER; // island enum // gen:52c8bf508787
pub const D3D10_SVT_RASTERIZER: _D3D_SHADER_VARIABLE_TYPE = _D3D_SHADER_VARIABLE_TYPE_D3D10_SVT_RASTERIZER; // island enum // gen:06d6516ac2ec
pub const D3D10_SVT_RENDERTARGETVIEW: _D3D_SHADER_VARIABLE_TYPE = _D3D_SHADER_VARIABLE_TYPE_D3D10_SVT_RENDERTARGETVIEW; // island enum // gen:f9a00d7c6fd5
pub const D3D10_SVT_SAMPLER: _D3D_SHADER_VARIABLE_TYPE = _D3D_SHADER_VARIABLE_TYPE_D3D10_SVT_SAMPLER; // island enum // gen:6ed059569962
pub const D3D10_SVT_STRING: _D3D_SHADER_VARIABLE_TYPE = _D3D_SHADER_VARIABLE_TYPE_D3D10_SVT_STRING; // island enum // gen:739841491221
pub const D3D10_SVT_TBUFFER: _D3D_SHADER_VARIABLE_TYPE = _D3D_SHADER_VARIABLE_TYPE_D3D10_SVT_TBUFFER; // island enum // gen:419b4cb74625
pub const D3D10_SVT_TEXTURE1D: _D3D_SHADER_VARIABLE_TYPE = _D3D_SHADER_VARIABLE_TYPE_D3D10_SVT_TEXTURE1D; // island enum // gen:2f5a3bb0a699
pub const D3D10_SVT_TEXTURE1DARRAY: _D3D_SHADER_VARIABLE_TYPE = _D3D_SHADER_VARIABLE_TYPE_D3D10_SVT_TEXTURE1DARRAY; // island enum // gen:47ee63a27bf5
pub const D3D10_SVT_TEXTURE2D: _D3D_SHADER_VARIABLE_TYPE = _D3D_SHADER_VARIABLE_TYPE_D3D10_SVT_TEXTURE2D; // island enum // gen:f2298f87c0ed
pub const D3D10_SVT_TEXTURE2DARRAY: _D3D_SHADER_VARIABLE_TYPE = _D3D_SHADER_VARIABLE_TYPE_D3D10_SVT_TEXTURE2DARRAY; // island enum // gen:a6d30152bb4c
pub const D3D10_SVT_TEXTURE2DMS: _D3D_SHADER_VARIABLE_TYPE = _D3D_SHADER_VARIABLE_TYPE_D3D10_SVT_TEXTURE2DMS; // island enum // gen:22511ef43cb7
pub const D3D10_SVT_TEXTURE2DMSARRAY: _D3D_SHADER_VARIABLE_TYPE = _D3D_SHADER_VARIABLE_TYPE_D3D10_SVT_TEXTURE2DMSARRAY; // island enum // gen:176b1350423a
pub const D3D10_SVT_TEXTURE3D: _D3D_SHADER_VARIABLE_TYPE = _D3D_SHADER_VARIABLE_TYPE_D3D10_SVT_TEXTURE3D; // island enum // gen:a8512e11b447
pub const D3D10_SVT_TEXTURE: _D3D_SHADER_VARIABLE_TYPE = _D3D_SHADER_VARIABLE_TYPE_D3D10_SVT_TEXTURE; // island enum // gen:8dca75dfd91f
pub const D3D10_SVT_TEXTURECUBE: _D3D_SHADER_VARIABLE_TYPE = _D3D_SHADER_VARIABLE_TYPE_D3D10_SVT_TEXTURECUBE; // island enum // gen:58df4fbab121
pub const D3D10_SVT_TEXTURECUBEARRAY: _D3D_SHADER_VARIABLE_TYPE = _D3D_SHADER_VARIABLE_TYPE_D3D10_SVT_TEXTURECUBEARRAY; // island enum // gen:d70f76353a80
pub const D3D10_SVT_UINT8: _D3D_SHADER_VARIABLE_TYPE = _D3D_SHADER_VARIABLE_TYPE_D3D10_SVT_UINT8; // island enum // gen:71092c66b550
pub const D3D10_SVT_UINT: _D3D_SHADER_VARIABLE_TYPE = _D3D_SHADER_VARIABLE_TYPE_D3D10_SVT_UINT; // island enum // gen:25331c82d4ae
pub const D3D10_SVT_VERTEXSHADER: _D3D_SHADER_VARIABLE_TYPE = _D3D_SHADER_VARIABLE_TYPE_D3D10_SVT_VERTEXSHADER; // island enum // gen:f5c1d7c3cc84
pub const D3D10_SVT_VOID: _D3D_SHADER_VARIABLE_TYPE = _D3D_SHADER_VARIABLE_TYPE_D3D10_SVT_VOID; // island enum // gen:9c4459ff739c
pub const D3D10_TEXTURE_ADDRESS_WRAP: D3D10_TEXTURE_ADDRESS_MODE = D3D10_TEXTURE_ADDRESS_MODE_D3D10_TEXTURE_ADDRESS_WRAP; // island enum // gen:ad4879a9cf06
pub const D3D10_USAGE_DEFAULT: D3D10_USAGE = D3D10_USAGE_D3D10_USAGE_DEFAULT; // island enum // gen:e8ba38717b14
pub const D3D_FEATURE_LEVEL_10_0: D3D_FEATURE_LEVEL = D3D_FEATURE_LEVEL_D3D_FEATURE_LEVEL_10_0; // island enum // gen:99af4bfdc93b
pub const D3D_SRV_DIMENSION_BUFFER: D3D_SRV_DIMENSION = D3D_SRV_DIMENSION_D3D_SRV_DIMENSION_BUFFER; // island enum // gen:f9639edce838
pub const D3D_SVC_SCALAR: _D3D_SHADER_VARIABLE_CLASS = _D3D_SHADER_VARIABLE_CLASS_D3D_SVC_SCALAR; // island enum // gen:f0f4247ef0dd
pub const D3D_SVT_VOID: _D3D_SHADER_VARIABLE_TYPE = _D3D_SHADER_VARIABLE_TYPE_D3D_SVT_VOID; // island enum // gen:718442efc5f9
pub const DXGI_FORMAT_R32G32B32A32_UINT: DXGI_FORMAT = DXGI_FORMAT_DXGI_FORMAT_R32G32B32A32_UINT; // island enum // gen:4de0011b2893
pub const UINT_MAX: u32 = 4294967295; // comctl32-rust/src/prelude.rs // gen:1b06153cd4a1
extern "C" {
    pub fn bsearch( _Key: *const ::core::ffi::c_void, _Base: *const ::core::ffi::c_void, _NumOfElements: usize, _SizeOfElements: usize, _PtFuncCompare: ::core::option::Option< unsafe extern "C" fn( arg1: *const ::core::ffi::c_void, arg2: *const ::core::ffi::c_void, ) -> ::core::ffi::c_int, >, ) -> *mut ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:b704bd64482a
    pub fn calloc(_NumOfElements: usize, _SizeOfElements: usize) -> *mut ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:ac9fcfaa03b4
    pub fn cos(x: f64) -> f64; // calc-rust/src/prelude.rs // gen:dc973bb6d849
    pub fn fabsf(x: f32) -> f32; // cnt-rust/src/cabi/math.rs // gen:8d2f26542941
    pub fn floor(x: f64) -> f64; // cnt-rust/src/cabi/math.rs // gen:76be2167a6a3
    pub fn free(_Memory: *mut ::core::ffi::c_void); // tftpd-rust/src/types_i386.rs // gen:129efe726342
    pub fn isdigit(c: i32) -> i32; // arp-rust/src/prelude.rs // gen:98c05ad9bc93
    pub fn isspace(c: i32) -> i32; // cnt-ctype/src/lib.rs // gen:bd320cdfba63
    pub fn malloc(_Size: usize) -> *mut ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:0a85876e0f04
    pub fn realloc(_Memory: *mut ::core::ffi::c_void, _NewSize: usize) -> *mut ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:005a307f30f1
    pub fn sin(x: f64) -> f64; // calc-rust/src/prelude.rs // gen:bb7374f0a882
    pub fn vkd3d_shader_free_dxbc(dxbc: *mut vkd3d_shader_dxbc_desc); // d3dwine-rust/src/prelude.rs // gen:28659d2aad08
    pub fn vkd3d_shader_parse_dxbc( dxbc: *const vkd3d_shader_code, flags: u32, desc: *mut vkd3d_shader_dxbc_desc, messages: *mut *mut ::core::ffi::c_char, ) -> ::core::ffi::c_int; // d3dwine-rust/src/prelude.rs // gen:5f815dc929af
}
extern "system" {
    pub fn FreeLibrary(arg1: HMODULE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:fcc80d36382e
    pub fn LoadLibraryA(arg1: LPCSTR) -> HINSTANCE; // aclui-rust/src/types_i386.rs // gen:fd1cf5811182
}
// ==== end port resolve ====

// ==== port resolve: cross-TU definitions (generated) ====
pub use crate::d3d10::stateblock::D3D10StateBlockMaskEnableCapture;
pub use crate::d3d10::utils_h::read_u32;
// ==== end cross-TU definitions ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, RtlUnicodeStringPrintf, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbLengthW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfExW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};
pub use conutils_h::{AnsiText, Binary, CON_STREAM, CON_STREAM_MODE, CON_WRITE_FUNC, ConInitStdStreams, ConInitStdStreamsAndMode, ConMsgPrintf, ConMsgPuts, ConPrintf, ConPrintfV, ConPuts, ConResMsgPrintf, ConResMsgPrintfEx, ConResPrintf, ConResPrintfEx, ConResPrintfV, ConResPuts, ConResPutsEx, ConSetThreadUILanguage, ConStdStreamsSetCacheCodePage, ConStreamGetOSHandle, ConStreamInit, ConStreamInitEx, ConStreamSetCacheCodePage, ConStreamSetMode, ConStreamSetOSHandle, ConStreamWrite, ConWrite, INVALID_CP, K32LoadStringW, PCON_STREAM, StdErr, StdIn, StdOut, UTF16Text, UTF8Text, WideText, csStdErr, csStdIn, csStdOut};
pub use winelist_rust::{list_add_after, list_add_before, list_add_head, list_add_tail, list_count, list_empty, list_head, list_init, list_move_head, list_move_tail, list_next, list_prev, list_remove, list_tail};

// ==== port facts: constants evaluated by clang from the C headers (generated -- `rustconv port resolve`) ====
// ==== end port facts ====

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// d3d10_effect_state_storage_info: c2rust, effect.c
#[derive(Copy, Clone)]
#[repr(C)]
pub struct d3d10_effect_state_storage_info {
    pub id: D3D_SHADER_VARIABLE_TYPE,
    pub size: SIZE_T,
    pub default_state: *const ::core::ffi::c_void,
}
// d3d10_reg_table_type: c2rust, effect.c
pub type d3d10_reg_table_type = ::core::ffi::c_uint;
// ==== end port local types ====

// ==== port externs: C functions declared outside the island -- c2rust signature, clang calling convention (generated -- `rustconv port resolve`) ====
extern "C" {
    pub fn _strdup(_Src: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char; // tftpd-rust/src/types_i386.rs
    pub fn _stricmp( _Str1: *const ::core::ffi::c_char, _Str2: *const ::core::ffi::c_char, ) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs
    pub fn atoi(_Str: *const ::core::ffi::c_char) -> ::core::ffi::c_int; // effect.c
    pub fn ros_dbg_log(
        cls: __wine_debug_class,
        ch: *mut __wine_debug_channel,
        file: *const ::core::ffi::c_char,
        func: *const ::core::ffi::c_char,
        line: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int; // d3d10_main.c
    pub fn strchr(
        _Str: *const ::core::ffi::c_char,
        _Val: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char; // effect.c
    pub fn strcmp(
        _Str1: *const ::core::ffi::c_char,
        _Str2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int; // effect.c
    pub fn strlen(_Str: *const ::core::ffi::c_char) -> size_t; // effect.c
    pub fn strnlen(_Str: *const ::core::ffi::c_char, _MaxCount: size_t) -> size_t; // effect.c
    pub fn strstr(
        _Str: *const ::core::ffi::c_char,
        _SubStr: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char; // effect.c
}
extern "system" {
    pub fn CreateDXGIFactory(riid: *const IID, factory: *mut *mut ::core::ffi::c_void) -> HRESULT; // d3d10_main.c
    pub fn D3D10CoreCreateDevice(
        factory: *mut IDXGIFactory,
        adapter: *mut IDXGIAdapter,
        flags: ::core::ffi::c_uint,
        feature_level: D3D_FEATURE_LEVEL,
        device: *mut *mut ID3D10Device,
    ) -> HRESULT; // d3d10_main.c
    pub fn D3D10ReflectShader(
        data: *const ::core::ffi::c_void,
        data_size: SIZE_T,
        reflector: *mut *mut ID3D10ShaderReflection,
    ) -> HRESULT; // effect.c
    pub fn D3DCompileFromMemory(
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
    ) -> HRESULT; // d3d10_main.c
    pub fn D3DCreateBlob(data_size: SIZE_T, blob: *mut *mut ID3DBlob) -> HRESULT; // effect.c
    pub fn D3DDisassembleCode(
        data: *const ::core::ffi::c_void,
        data_size: SIZE_T,
        flags: UINT,
        comments: *const ::core::ffi::c_char,
        disassembly: *mut *mut ID3DBlob,
    ) -> HRESULT; // shader.c
    pub fn D3DGetInputSignatureBlob(
        data: *const ::core::ffi::c_void,
        data_size: SIZE_T,
        blob: *mut *mut ID3DBlob,
    ) -> HRESULT; // effect.c
}
pub use win32macros_rust::WINE_ERR as ERR; // sdk alias
pub use win32macros_rust::WINE_FIXME as FIXME; // sdk alias
pub use win32macros_rust::WINE_TRACE as TRACE; // sdk alias
pub use win32macros_rust::WINE_WARN as WARN; // sdk alias
pub use crate::prelude::_strdup as strdup; // sdk alias
pub use crate::prelude::_stricmp as stricmp; // sdk alias
// ==== end port externs ====

// ==== port resolve: wine debug channels (generated) ====
pub type __wine_debug_class = ::core::ffi::c_int; // enum, wine/debug.h
#[repr(C)]
pub struct __wine_debug_channel { // wine/debug.h
    pub flags: ::core::ffi::c_uchar,
    pub name: [::core::ffi::c_char; 15],
}
pub static mut __wine_dbch_d3d10: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x64\x33\x64\x31\x30\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch___default: *mut __wine_debug_channel =
    unsafe { &raw mut __wine_dbch_d3d10 };
// ==== end wine debug channels ====

// ==== port macros: SDK header macros, lowered from the preprocessor's own expansion (generated -- re-run `rustconv port macros`) ====
#[macro_export] macro_rules! max { ($p0:expr, $p1:expr $(,)?) => { (if ((($p0 > $p1) as c_int)) as isize != 0 { $p0 } else { $p1 }) }; } // gen:29bb71d79dfd
#[macro_export] macro_rules! min { ($p0:expr, $p1:expr $(,)?) => { (if ((($p0 < $p1) as c_int)) as isize != 0 { $p0 } else { $p1 }) }; } // gen:fb1d8a90940a
pub const E_FAIL: HRESULT = ((0x80004005u32) as HRESULT); // gen:1275c1cb9e8d
pub const E_INVALIDARG: HRESULT = ((0x80070057u32) as HRESULT); // gen:cd8a52171603
pub const E_NOINTERFACE: HRESULT = ((0x80004002u32) as HRESULT); // gen:80daa5b2ffa6
pub const E_NOTIMPL: HRESULT = ((0x80004001u32) as HRESULT); // gen:cbf314acc21c
pub const E_OUTOFMEMORY: HRESULT = ((0x8007000Eu32) as HRESULT); // gen:98bee37aa995
pub const E_UNEXPECTED: HRESULT = ((0x8000FFFFu32) as HRESULT); // gen:c1fe647c5e73
#[inline] // gen:8014fcd28e44
pub unsafe fn ID3D10BlendState_AddRef(This: *mut ID3D10BlendState) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:9917f03074c3
pub unsafe fn ID3D10BlendState_Release(This: *mut ID3D10BlendState) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:8b1a92755e9b
pub unsafe fn ID3D10Blob_GetBufferPointer(This: *mut ID3D10Blob) -> *mut ::core::ffi::c_void { ((*(*This).lpVtbl).GetBufferPointer.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:0a226cf4aca8
pub unsafe fn ID3D10Blob_GetBufferSize(This: *mut ID3D10Blob) -> SIZE_T { ((*(*This).lpVtbl).GetBufferSize.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:d64d77f90ff9
pub unsafe fn ID3D10Blob_Release(This: *mut ID3D10Blob) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:aed64aaf95f4
pub unsafe fn ID3D10Buffer_AddRef(This: *mut ID3D10Buffer) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:3e857036d80c
pub unsafe fn ID3D10Buffer_Release(This: *mut ID3D10Buffer) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:42bdb4a261a3
pub unsafe fn ID3D10DepthStencilState_AddRef(This: *mut ID3D10DepthStencilState) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:9ee38b0b1614
pub unsafe fn ID3D10DepthStencilState_Release(This: *mut ID3D10DepthStencilState) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:c87d538b67ab
pub unsafe fn ID3D10DepthStencilView_Release(This: *mut ID3D10DepthStencilView) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:4ab2008b2f24
pub unsafe fn ID3D10Device_AddRef(This: *mut ID3D10Device) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:b27c353be202
pub unsafe fn ID3D10Device_CreateBlendState(This: *mut ID3D10Device, pBlendStateDesc: *const D3D10_BLEND_DESC, ppBlendState: *mut *mut ID3D10BlendState) -> HRESULT { ((*(*This).lpVtbl).CreateBlendState.unwrap_unchecked())(This, pBlendStateDesc, ppBlendState) } // widl C wrapper
#[inline] // gen:cadce4a7d28b
pub unsafe fn ID3D10Device_CreateBuffer(This: *mut ID3D10Device, pDesc: *const D3D10_BUFFER_DESC, pInitialData: *const D3D10_SUBRESOURCE_DATA, ppBuffer: *mut *mut ID3D10Buffer) -> HRESULT { ((*(*This).lpVtbl).CreateBuffer.unwrap_unchecked())(This, pDesc, pInitialData, ppBuffer) } // widl C wrapper
#[inline] // gen:75122e42a0d5
pub unsafe fn ID3D10Device_CreateDepthStencilState(This: *mut ID3D10Device, pDepthStencilDesc: *const D3D10_DEPTH_STENCIL_DESC, ppDepthStencilState: *mut *mut ID3D10DepthStencilState) -> HRESULT { ((*(*This).lpVtbl).CreateDepthStencilState.unwrap_unchecked())(This, pDepthStencilDesc, ppDepthStencilState) } // widl C wrapper
#[inline] // gen:1a8676c57823
pub unsafe fn ID3D10Device_CreateGeometryShader(This: *mut ID3D10Device, pShaderBytecode: *const ::core::ffi::c_void, BytecodeLength: SIZE_T, ppGeometryShader: *mut *mut ID3D10GeometryShader) -> HRESULT { ((*(*This).lpVtbl).CreateGeometryShader.unwrap_unchecked())(This, pShaderBytecode, BytecodeLength, ppGeometryShader) } // widl C wrapper
#[inline] // gen:26992e7e1969
pub unsafe fn ID3D10Device_CreateGeometryShaderWithStreamOutput(This: *mut ID3D10Device, pShaderBytecode: *const ::core::ffi::c_void, BytecodeLength: SIZE_T, pSODeclaration: *const D3D10_SO_DECLARATION_ENTRY, NumEntries: UINT, OutputStreamStride: UINT, ppGeometryShader: *mut *mut ID3D10GeometryShader) -> HRESULT { ((*(*This).lpVtbl).CreateGeometryShaderWithStreamOutput.unwrap_unchecked())(This, pShaderBytecode, BytecodeLength, pSODeclaration, NumEntries, OutputStreamStride, ppGeometryShader) } // widl C wrapper
#[inline] // gen:e17b77cbdd63
pub unsafe fn ID3D10Device_CreatePixelShader(This: *mut ID3D10Device, pShaderBytecode: *const ::core::ffi::c_void, BytecodeLength: SIZE_T, ppPixelShader: *mut *mut ID3D10PixelShader) -> HRESULT { ((*(*This).lpVtbl).CreatePixelShader.unwrap_unchecked())(This, pShaderBytecode, BytecodeLength, ppPixelShader) } // widl C wrapper
#[inline] // gen:7a75400311cc
pub unsafe fn ID3D10Device_CreateRasterizerState(This: *mut ID3D10Device, pRasterizerDesc: *const D3D10_RASTERIZER_DESC, ppRasterizerState: *mut *mut ID3D10RasterizerState) -> HRESULT { ((*(*This).lpVtbl).CreateRasterizerState.unwrap_unchecked())(This, pRasterizerDesc, ppRasterizerState) } // widl C wrapper
#[inline] // gen:a6d1c80a3ab5
pub unsafe fn ID3D10Device_CreateSamplerState(This: *mut ID3D10Device, pSamplerDesc: *const D3D10_SAMPLER_DESC, ppSamplerState: *mut *mut ID3D10SamplerState) -> HRESULT { ((*(*This).lpVtbl).CreateSamplerState.unwrap_unchecked())(This, pSamplerDesc, ppSamplerState) } // widl C wrapper
#[inline] // gen:d3030a36fd06
pub unsafe fn ID3D10Device_CreateShaderResourceView(This: *mut ID3D10Device, pResource: *mut ID3D10Resource, pDesc: *const D3D10_SHADER_RESOURCE_VIEW_DESC, ppSRView: *mut *mut ID3D10ShaderResourceView) -> HRESULT { ((*(*This).lpVtbl).CreateShaderResourceView.unwrap_unchecked())(This, pResource, pDesc, ppSRView) } // widl C wrapper
#[inline] // gen:4ed7028559e6
pub unsafe fn ID3D10Device_CreateVertexShader(This: *mut ID3D10Device, pShaderBytecode: *const ::core::ffi::c_void, BytecodeLength: SIZE_T, ppVertexShader: *mut *mut ID3D10VertexShader) -> HRESULT { ((*(*This).lpVtbl).CreateVertexShader.unwrap_unchecked())(This, pShaderBytecode, BytecodeLength, ppVertexShader) } // widl C wrapper
#[inline] // gen:efa87d95ee4b
pub unsafe fn ID3D10Device_GSGetConstantBuffers(This: *mut ID3D10Device, StartSlot: UINT, NumBuffers: UINT, ppConstantBuffers: *mut *mut ID3D10Buffer) { ((*(*This).lpVtbl).GSGetConstantBuffers.unwrap_unchecked())(This, StartSlot, NumBuffers, ppConstantBuffers) } // widl C wrapper
#[inline] // gen:d59f54e40767
pub unsafe fn ID3D10Device_GSGetSamplers(This: *mut ID3D10Device, StartSlot: UINT, NumSamplers: UINT, ppSamplers: *mut *mut ID3D10SamplerState) { ((*(*This).lpVtbl).GSGetSamplers.unwrap_unchecked())(This, StartSlot, NumSamplers, ppSamplers) } // widl C wrapper
#[inline] // gen:63b2e6e04cf1
pub unsafe fn ID3D10Device_GSGetShader(This: *mut ID3D10Device, ppGeometryShader: *mut *mut ID3D10GeometryShader) { ((*(*This).lpVtbl).GSGetShader.unwrap_unchecked())(This, ppGeometryShader) } // widl C wrapper
#[inline] // gen:8e30db83b0af
pub unsafe fn ID3D10Device_GSGetShaderResources(This: *mut ID3D10Device, StartSlot: UINT, NumViews: UINT, ppShaderResourceViews: *mut *mut ID3D10ShaderResourceView) { ((*(*This).lpVtbl).GSGetShaderResources.unwrap_unchecked())(This, StartSlot, NumViews, ppShaderResourceViews) } // widl C wrapper
#[inline] // gen:8bd32c4a7ebb
pub unsafe fn ID3D10Device_GSSetConstantBuffers(This: *mut ID3D10Device, StartSlot: UINT, NumBuffers: UINT, ppConstantBuffers: *const *mut ID3D10Buffer) { ((*(*This).lpVtbl).GSSetConstantBuffers.unwrap_unchecked())(This, StartSlot, NumBuffers, ppConstantBuffers) } // widl C wrapper
#[inline] // gen:d93045739f09
pub unsafe fn ID3D10Device_GSSetSamplers(This: *mut ID3D10Device, StartSlot: UINT, NumSamplers: UINT, ppSamplers: *const *mut ID3D10SamplerState) { ((*(*This).lpVtbl).GSSetSamplers.unwrap_unchecked())(This, StartSlot, NumSamplers, ppSamplers) } // widl C wrapper
#[inline] // gen:ec015d8ba799
pub unsafe fn ID3D10Device_GSSetShader(This: *mut ID3D10Device, pShader: *mut ID3D10GeometryShader) { ((*(*This).lpVtbl).GSSetShader.unwrap_unchecked())(This, pShader) } // widl C wrapper
#[inline] // gen:5086dd36ee6a
pub unsafe fn ID3D10Device_GSSetShaderResources(This: *mut ID3D10Device, StartSlot: UINT, NumViews: UINT, ppShaderResourceViews: *const *mut ID3D10ShaderResourceView) { ((*(*This).lpVtbl).GSSetShaderResources.unwrap_unchecked())(This, StartSlot, NumViews, ppShaderResourceViews) } // widl C wrapper
#[inline] // gen:4c1ea5dffba4
pub unsafe fn ID3D10Device_GetPredication(This: *mut ID3D10Device, ppPredicate: *mut *mut ID3D10Predicate, pPredicateValue: *mut BOOL) { ((*(*This).lpVtbl).GetPredication.unwrap_unchecked())(This, ppPredicate, pPredicateValue) } // widl C wrapper
#[inline] // gen:5b8f125b4897
pub unsafe fn ID3D10Device_IAGetIndexBuffer(This: *mut ID3D10Device, pIndexBuffer: *mut *mut ID3D10Buffer, Format: *mut DXGI_FORMAT, Offset: *mut UINT) { ((*(*This).lpVtbl).IAGetIndexBuffer.unwrap_unchecked())(This, pIndexBuffer, Format, Offset) } // widl C wrapper
#[inline] // gen:39ba701b231d
pub unsafe fn ID3D10Device_IAGetInputLayout(This: *mut ID3D10Device, ppInputLayout: *mut *mut ID3D10InputLayout) { ((*(*This).lpVtbl).IAGetInputLayout.unwrap_unchecked())(This, ppInputLayout) } // widl C wrapper
#[inline] // gen:bcdafb21c331
pub unsafe fn ID3D10Device_IAGetPrimitiveTopology(This: *mut ID3D10Device, pTopology: *mut D3D10_PRIMITIVE_TOPOLOGY) { ((*(*This).lpVtbl).IAGetPrimitiveTopology.unwrap_unchecked())(This, pTopology) } // widl C wrapper
#[inline] // gen:9e562408f6bf
pub unsafe fn ID3D10Device_IAGetVertexBuffers(This: *mut ID3D10Device, StartSlot: UINT, NumBuffers: UINT, ppVertexBuffers: *mut *mut ID3D10Buffer, pStrides: *mut UINT, pOffsets: *mut UINT) { ((*(*This).lpVtbl).IAGetVertexBuffers.unwrap_unchecked())(This, StartSlot, NumBuffers, ppVertexBuffers, pStrides, pOffsets) } // widl C wrapper
#[inline] // gen:9b96d1427592
pub unsafe fn ID3D10Device_IASetIndexBuffer(This: *mut ID3D10Device, pIndexBuffer: *mut ID3D10Buffer, Format: DXGI_FORMAT, Offset: UINT) { ((*(*This).lpVtbl).IASetIndexBuffer.unwrap_unchecked())(This, pIndexBuffer, Format, Offset) } // widl C wrapper
#[inline] // gen:91c87b9ff9d5
pub unsafe fn ID3D10Device_IASetInputLayout(This: *mut ID3D10Device, pInputLayout: *mut ID3D10InputLayout) { ((*(*This).lpVtbl).IASetInputLayout.unwrap_unchecked())(This, pInputLayout) } // widl C wrapper
#[inline] // gen:f8d9a63c8c8f
pub unsafe fn ID3D10Device_IASetPrimitiveTopology(This: *mut ID3D10Device, Topology: D3D10_PRIMITIVE_TOPOLOGY) { ((*(*This).lpVtbl).IASetPrimitiveTopology.unwrap_unchecked())(This, Topology) } // widl C wrapper
#[inline] // gen:852600cc6315
pub unsafe fn ID3D10Device_IASetVertexBuffers(This: *mut ID3D10Device, StartSlot: UINT, NumBuffers: UINT, ppVertexBuffers: *const *mut ID3D10Buffer, pStrides: *const UINT, pOffsets: *const UINT) { ((*(*This).lpVtbl).IASetVertexBuffers.unwrap_unchecked())(This, StartSlot, NumBuffers, ppVertexBuffers, pStrides, pOffsets) } // widl C wrapper
#[inline] // gen:ccf538335bad
pub unsafe fn ID3D10Device_OMGetBlendState(This: *mut ID3D10Device, ppBlendState: *mut *mut ID3D10BlendState, BlendFactor: *mut FLOAT, pSampleMask: *mut UINT) { ((*(*This).lpVtbl).OMGetBlendState.unwrap_unchecked())(This, ppBlendState, BlendFactor, pSampleMask) } // widl C wrapper
#[inline] // gen:15c37d7afa09
pub unsafe fn ID3D10Device_OMGetDepthStencilState(This: *mut ID3D10Device, ppDepthStencilState: *mut *mut ID3D10DepthStencilState, pStencilRef: *mut UINT) { ((*(*This).lpVtbl).OMGetDepthStencilState.unwrap_unchecked())(This, ppDepthStencilState, pStencilRef) } // widl C wrapper
#[inline] // gen:ac2af742f622
pub unsafe fn ID3D10Device_OMGetRenderTargets(This: *mut ID3D10Device, NumViews: UINT, ppRenderTargetViews: *mut *mut ID3D10RenderTargetView, ppDepthStencilView: *mut *mut ID3D10DepthStencilView) { ((*(*This).lpVtbl).OMGetRenderTargets.unwrap_unchecked())(This, NumViews, ppRenderTargetViews, ppDepthStencilView) } // widl C wrapper
#[inline] // gen:775843ebe5e5
pub unsafe fn ID3D10Device_OMSetBlendState(This: *mut ID3D10Device, pBlendState: *mut ID3D10BlendState, BlendFactor: *const FLOAT, SampleMask: UINT) { ((*(*This).lpVtbl).OMSetBlendState.unwrap_unchecked())(This, pBlendState, BlendFactor, SampleMask) } // widl C wrapper
#[inline] // gen:5b9b1f9cb2a5
pub unsafe fn ID3D10Device_OMSetDepthStencilState(This: *mut ID3D10Device, pDepthStencilState: *mut ID3D10DepthStencilState, StencilRef: UINT) { ((*(*This).lpVtbl).OMSetDepthStencilState.unwrap_unchecked())(This, pDepthStencilState, StencilRef) } // widl C wrapper
#[inline] // gen:2b1a671669cf
pub unsafe fn ID3D10Device_OMSetRenderTargets(This: *mut ID3D10Device, NumViews: UINT, ppRenderTargetViews: *const *mut ID3D10RenderTargetView, pDepthStencilView: *mut ID3D10DepthStencilView) { ((*(*This).lpVtbl).OMSetRenderTargets.unwrap_unchecked())(This, NumViews, ppRenderTargetViews, pDepthStencilView) } // widl C wrapper
#[inline] // gen:683ad01d8557
pub unsafe fn ID3D10Device_PSGetConstantBuffers(This: *mut ID3D10Device, StartSlot: UINT, NumBuffers: UINT, ppConstantBuffers: *mut *mut ID3D10Buffer) { ((*(*This).lpVtbl).PSGetConstantBuffers.unwrap_unchecked())(This, StartSlot, NumBuffers, ppConstantBuffers) } // widl C wrapper
#[inline] // gen:f094e78717db
pub unsafe fn ID3D10Device_PSGetSamplers(This: *mut ID3D10Device, StartSlot: UINT, NumSamplers: UINT, ppSamplers: *mut *mut ID3D10SamplerState) { ((*(*This).lpVtbl).PSGetSamplers.unwrap_unchecked())(This, StartSlot, NumSamplers, ppSamplers) } // widl C wrapper
#[inline] // gen:904647f753db
pub unsafe fn ID3D10Device_PSGetShader(This: *mut ID3D10Device, ppPixelShader: *mut *mut ID3D10PixelShader) { ((*(*This).lpVtbl).PSGetShader.unwrap_unchecked())(This, ppPixelShader) } // widl C wrapper
#[inline] // gen:f45956b30dae
pub unsafe fn ID3D10Device_PSGetShaderResources(This: *mut ID3D10Device, StartSlot: UINT, NumViews: UINT, ppShaderResourceViews: *mut *mut ID3D10ShaderResourceView) { ((*(*This).lpVtbl).PSGetShaderResources.unwrap_unchecked())(This, StartSlot, NumViews, ppShaderResourceViews) } // widl C wrapper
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
#[inline] // gen:2aeb47f41dc4
pub unsafe fn ID3D10Device_RSGetScissorRects(This: *mut ID3D10Device, NumRects: *mut UINT, pRects: *mut D3D10_RECT) { ((*(*This).lpVtbl).RSGetScissorRects.unwrap_unchecked())(This, NumRects, pRects) } // widl C wrapper
#[inline] // gen:1ebf3aed0000
pub unsafe fn ID3D10Device_RSGetState(This: *mut ID3D10Device, ppRasterizerState: *mut *mut ID3D10RasterizerState) { ((*(*This).lpVtbl).RSGetState.unwrap_unchecked())(This, ppRasterizerState) } // widl C wrapper
#[inline] // gen:9583ab3f5c2a
pub unsafe fn ID3D10Device_RSGetViewports(This: *mut ID3D10Device, NumViewports: *mut UINT, pViewports: *mut D3D10_VIEWPORT) { ((*(*This).lpVtbl).RSGetViewports.unwrap_unchecked())(This, NumViewports, pViewports) } // widl C wrapper
#[inline] // gen:b24fead1cc48
pub unsafe fn ID3D10Device_RSSetScissorRects(This: *mut ID3D10Device, NumRects: UINT, pRects: *const D3D10_RECT) { ((*(*This).lpVtbl).RSSetScissorRects.unwrap_unchecked())(This, NumRects, pRects) } // widl C wrapper
#[inline] // gen:09dba889a912
pub unsafe fn ID3D10Device_RSSetState(This: *mut ID3D10Device, pRasterizerState: *mut ID3D10RasterizerState) { ((*(*This).lpVtbl).RSSetState.unwrap_unchecked())(This, pRasterizerState) } // widl C wrapper
#[inline] // gen:66bf28a0ecb1
pub unsafe fn ID3D10Device_RSSetViewports(This: *mut ID3D10Device, NumViewports: UINT, pViewports: *const D3D10_VIEWPORT) { ((*(*This).lpVtbl).RSSetViewports.unwrap_unchecked())(This, NumViewports, pViewports) } // widl C wrapper
#[inline] // gen:15a430610300
pub unsafe fn ID3D10Device_Release(This: *mut ID3D10Device) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:1e4661ccdcda
pub unsafe fn ID3D10Device_SOGetTargets(This: *mut ID3D10Device, NumBuffers: UINT, ppSOTargets: *mut *mut ID3D10Buffer, pOffsets: *mut UINT) { ((*(*This).lpVtbl).SOGetTargets.unwrap_unchecked())(This, NumBuffers, ppSOTargets, pOffsets) } // widl C wrapper
#[inline] // gen:21ff4bef8a42
pub unsafe fn ID3D10Device_SOSetTargets(This: *mut ID3D10Device, NumBuffers: UINT, ppSOTargets: *const *mut ID3D10Buffer, pOffsets: *const UINT) { ((*(*This).lpVtbl).SOSetTargets.unwrap_unchecked())(This, NumBuffers, ppSOTargets, pOffsets) } // widl C wrapper
#[inline] // gen:2c72d7dff30f
pub unsafe fn ID3D10Device_SetPredication(This: *mut ID3D10Device, pPredicate: *mut ID3D10Predicate, PredicateValue: BOOL) { ((*(*This).lpVtbl).SetPredication.unwrap_unchecked())(This, pPredicate, PredicateValue) } // widl C wrapper
#[inline] // gen:1511c746288f
pub unsafe fn ID3D10Device_UpdateSubresource(This: *mut ID3D10Device, pDstResource: *mut ID3D10Resource, DstSubresource: UINT, pDstBox: *const D3D10_BOX, pSrcData: *const ::core::ffi::c_void, SrcRowPitch: UINT, SrcDepthPitch: UINT) { ((*(*This).lpVtbl).UpdateSubresource.unwrap_unchecked())(This, pDstResource, DstSubresource, pDstBox, pSrcData, SrcRowPitch, SrcDepthPitch) } // widl C wrapper
#[inline] // gen:198f3752e036
pub unsafe fn ID3D10Device_VSGetConstantBuffers(This: *mut ID3D10Device, StartSlot: UINT, NumBuffers: UINT, ppConstantBuffers: *mut *mut ID3D10Buffer) { ((*(*This).lpVtbl).VSGetConstantBuffers.unwrap_unchecked())(This, StartSlot, NumBuffers, ppConstantBuffers) } // widl C wrapper
#[inline] // gen:441f835d8b9a
pub unsafe fn ID3D10Device_VSGetSamplers(This: *mut ID3D10Device, StartSlot: UINT, NumSamplers: UINT, ppSamplers: *mut *mut ID3D10SamplerState) { ((*(*This).lpVtbl).VSGetSamplers.unwrap_unchecked())(This, StartSlot, NumSamplers, ppSamplers) } // widl C wrapper
#[inline] // gen:2644aa23b7f4
pub unsafe fn ID3D10Device_VSGetShader(This: *mut ID3D10Device, ppVertexShader: *mut *mut ID3D10VertexShader) { ((*(*This).lpVtbl).VSGetShader.unwrap_unchecked())(This, ppVertexShader) } // widl C wrapper
#[inline] // gen:fa0700d189d5
pub unsafe fn ID3D10Device_VSGetShaderResources(This: *mut ID3D10Device, StartSlot: UINT, NumViews: UINT, ppShaderResourceViews: *mut *mut ID3D10ShaderResourceView) { ((*(*This).lpVtbl).VSGetShaderResources.unwrap_unchecked())(This, StartSlot, NumViews, ppShaderResourceViews) } // widl C wrapper
#[inline] // gen:ae56412e153f
pub unsafe fn ID3D10Device_VSSetConstantBuffers(This: *mut ID3D10Device, StartSlot: UINT, NumBuffers: UINT, ppConstantBuffers: *const *mut ID3D10Buffer) { ((*(*This).lpVtbl).VSSetConstantBuffers.unwrap_unchecked())(This, StartSlot, NumBuffers, ppConstantBuffers) } // widl C wrapper
#[inline] // gen:2eb9b8fa39d0
pub unsafe fn ID3D10Device_VSSetSamplers(This: *mut ID3D10Device, StartSlot: UINT, NumSamplers: UINT, ppSamplers: *const *mut ID3D10SamplerState) { ((*(*This).lpVtbl).VSSetSamplers.unwrap_unchecked())(This, StartSlot, NumSamplers, ppSamplers) } // widl C wrapper
#[inline] // gen:c69bf15fe82c
pub unsafe fn ID3D10Device_VSSetShader(This: *mut ID3D10Device, pVertexShader: *mut ID3D10VertexShader) { ((*(*This).lpVtbl).VSSetShader.unwrap_unchecked())(This, pVertexShader) } // widl C wrapper
#[inline] // gen:09722fd0a76d
pub unsafe fn ID3D10Device_VSSetShaderResources(This: *mut ID3D10Device, StartSlot: UINT, NumViews: UINT, ppShaderResourceViews: *const *mut ID3D10ShaderResourceView) { ((*(*This).lpVtbl).VSSetShaderResources.unwrap_unchecked())(This, StartSlot, NumViews, ppShaderResourceViews) } // widl C wrapper
#[inline] // gen:82540caf494b
pub unsafe fn ID3D10GeometryShader_AddRef(This: *mut ID3D10GeometryShader) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:4b7189da58f5
pub unsafe fn ID3D10GeometryShader_Release(This: *mut ID3D10GeometryShader) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:ae6b0f4e050e
pub unsafe fn ID3D10InputLayout_Release(This: *mut ID3D10InputLayout) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:2c9257eed1b4
pub unsafe fn ID3D10PixelShader_AddRef(This: *mut ID3D10PixelShader) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:d39c1e1d1f80
pub unsafe fn ID3D10PixelShader_Release(This: *mut ID3D10PixelShader) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:7cb1f09dea4c
pub unsafe fn ID3D10Predicate_Release(This: *mut ID3D10Predicate) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:98b6d6f331d3
pub unsafe fn ID3D10RasterizerState_AddRef(This: *mut ID3D10RasterizerState) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:d0ad9adbf15f
pub unsafe fn ID3D10RasterizerState_Release(This: *mut ID3D10RasterizerState) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:7503a64a85af
pub unsafe fn ID3D10RenderTargetView_Release(This: *mut ID3D10RenderTargetView) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:0f61c20d3e21
pub unsafe fn ID3D10SamplerState_AddRef(This: *mut ID3D10SamplerState) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:16c5dba5a593
pub unsafe fn ID3D10SamplerState_Release(This: *mut ID3D10SamplerState) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:8f182b86642a
pub unsafe fn ID3D10ShaderResourceView_AddRef(This: *mut ID3D10ShaderResourceView) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:0ac4f50563f3
pub unsafe fn ID3D10ShaderResourceView_Release(This: *mut ID3D10ShaderResourceView) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:268cb459bd94
pub unsafe fn ID3D10VertexShader_AddRef(This: *mut ID3D10VertexShader) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:f729276e5ada
pub unsafe fn ID3D10VertexShader_Release(This: *mut ID3D10VertexShader) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:24220e76662d
pub unsafe fn IDXGIAdapter_AddRef(This: *mut IDXGIAdapter) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:2145caed9fc2
pub unsafe fn IDXGIAdapter_GetParent(This: *mut IDXGIAdapter, riid: *const IID, parent: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).GetParent.unwrap_unchecked())(This, riid, parent) } // widl C wrapper
#[inline] // gen:e784689342ca
pub unsafe fn IDXGIAdapter_Release(This: *mut IDXGIAdapter) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:3d741db7552c
pub unsafe fn IDXGIDevice_GetAdapter(This: *mut IDXGIDevice, adapter: *mut *mut IDXGIAdapter) -> HRESULT { ((*(*This).lpVtbl).GetAdapter.unwrap_unchecked())(This, adapter) } // widl C wrapper
#[inline] // gen:8950a80ebe44
pub unsafe fn IDXGIDevice_Release(This: *mut IDXGIDevice) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:5ef6e71ac03d
pub unsafe fn IDXGIFactory_CreateSoftwareAdapter(This: *mut IDXGIFactory, swrast: HMODULE, adapter: *mut *mut IDXGIAdapter) -> HRESULT { ((*(*This).lpVtbl).CreateSoftwareAdapter.unwrap_unchecked())(This, swrast, adapter) } // widl C wrapper
#[inline] // gen:b61c63336b85
pub unsafe fn IDXGIFactory_CreateSwapChain(This: *mut IDXGIFactory, device: *mut IUnknown, desc: *mut DXGI_SWAP_CHAIN_DESC, swapchain: *mut *mut IDXGISwapChain) -> HRESULT { ((*(*This).lpVtbl).CreateSwapChain.unwrap_unchecked())(This, device, desc, swapchain) } // widl C wrapper
#[inline] // gen:31df9c6e44b8
pub unsafe fn IDXGIFactory_EnumAdapters(This: *mut IDXGIFactory, adapter_idx: UINT, adapter: *mut *mut IDXGIAdapter) -> HRESULT { ((*(*This).lpVtbl).EnumAdapters.unwrap_unchecked())(This, adapter_idx, adapter) } // widl C wrapper
#[inline] // gen:c9bb01646f3f
pub unsafe fn IDXGIFactory_Release(This: *mut IDXGIFactory) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:6ad0b58c268c
pub unsafe fn IUnknown_AddRef(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:38acc17a31e7
pub unsafe fn IUnknown_QueryInterface(This: *mut IUnknown, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:aa234a85a98a
pub unsafe fn IUnknown_Release(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
pub type REFIID = *const IID; // gen:c79168ffaea6
pub const S_OK: HRESULT = ((0) as HRESULT); // gen:9969a2c48b97
pub type wine_rb_entry = rb_entry; // gen:50fa556f323c
pub use crate::{max, min};
// ==== end SDK header macros ====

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

// ================= hand-ported (resolve: "hand-declare it") ===================================
// wine/rbtree.h (sdk/lib/rust/winerbtree-rust): every function is `static inline`, so it is a
// macro expanded HERE, against this island's own rb_entry/rb_tree/rb_compare_func_t.
winerbtree_rust::wine_rb_inlines!();
pub use winerbtree_rust::{RB_ENTRY_VALUE, WINE_RB_ENTRY_VALUE};
// <float.h>: `#define FLT_MAX 3.40282347e+38F`, which is exactly f32::MAX.
pub const FLT_MAX: f32 = f32::MAX;
// <math.h> defines these float forms as inlines over the double functions on our targets
// (acosf.c / asinf.c: `(float)acos((double)x)`; math.h: `log2f(x) = log(x) / log(2)`).
extern "C" {
    pub fn acos(x: f64) -> f64;
    pub fn asin(x: f64) -> f64;
    pub fn log(x: f64) -> f64;
}
#[inline(always)]
pub unsafe fn acosf(x: f32) -> f32 {
    acos(x as f64) as f32
}
#[inline(always)]
pub unsafe fn asinf(x: f32) -> f32 {
    asin(x as f64) as f32
}
#[inline(always)]
pub unsafe fn log2f(x: f32) -> f32 {
    (log(x as f64) / log(2.0)) as f32
}

// atan2f/atanf: i386 msvcrt exports neither, and the C never calls them there -- ReactOS
// math.h (sdk/include/crt/math.h:239) defines them on i386 as inlines over the double
// functions, `(float)atan2((double)y, (double)x)`. Elsewhere they are real msvcrt exports.
#[cfg(not(target_arch = "x86"))]
extern "C" {
    pub fn atan2f(y: f32, x: f32) -> f32;
    pub fn atanf(x: f32) -> f32;
}
#[cfg(target_arch = "x86")]
extern "C" {
    fn atan2(y: f64, x: f64) -> f64;
    fn atan(x: f64) -> f64;
}
#[cfg(target_arch = "x86")]
#[inline(always)]
pub unsafe fn atan2f(y: f32, x: f32) -> f32 {
    atan2(y as f64, x as f64) as f32
}
#[cfg(target_arch = "x86")]
#[inline(always)]
pub unsafe fn atanf(x: f32) -> f32 {
    atan(x as f64) as f32
}

// <math.h>'s float forms (wine-11.23 effect.c's expression evaluator). On i386 ReactOS math.h
// makes them __CRT_INLINE double wrappers -- msvcrt has no float export there -- while the
// 64-bit targets call msvcrt's own. exp2f is an inline `(float)pow(2.0, x)` on every arch.
// Same shape as d2d1-rust's prelude (including the x87 widen barrier).
extern "C" {
    pub fn sqrt(x: f64) -> f64;
    pub fn ceil(x: f64) -> f64;
    pub fn pow(x: f64, y: f64) -> f64;
}
#[cfg(not(target_arch = "x86"))]
extern "C" {
    pub fn sqrtf(x: f32) -> f32;
    pub fn ceilf(x: f32) -> f32;
    pub fn floorf(x: f32) -> f32;
}
#[cfg(target_arch = "x86")]
#[inline(always)]
fn i386_widen(x: f32) -> f64 { core::hint::black_box(x as f64) }
#[cfg(target_arch = "x86")]
#[inline(always)]
pub unsafe fn sqrtf(x: f32) -> f32 { sqrt(i386_widen(x)) as f32 }
#[cfg(target_arch = "x86")]
#[inline(always)]
pub unsafe fn ceilf(x: f32) -> f32 { ceil(i386_widen(x)) as f32 }
#[cfg(target_arch = "x86")]
#[inline(always)]
pub unsafe fn floorf(x: f32) -> f32 { floor(i386_widen(x)) as f32 }
#[inline(always)]
pub unsafe fn exp2f(x: f32) -> f32 { pow(2.0, x as f64) as f32 }
