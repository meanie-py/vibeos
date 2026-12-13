//! shdocvw_sublib-rust prelude — the single import surface the translated modules use.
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

// ================= ATL ========================================================================
// ATL's CStringW/CComPtr/containers, ported once in atlclasses-rust.
pub use atl_rust::{atl_format, atl_format_id, CA2WEX, CW2AEX, CAtlArray, CAtlList, CComPtr, CHeapPtr, CSimpleArray, CLocalAllocator, CSimpleMap, CStringA, CStringW, POSITION, _AtlBaseModule};
pub use atl_rust::CStringW as CSimpleString;
pub use atl_rust::CStringW as CString;
pub use atl_rust::CStringW as CAtlStringW;
pub use atl_rust::CStringW as CAtlString;
pub use atl_rust::CComHeapPtr;
pub use atl_rust::shellutils::{CCoInit, SHELL_ErrorBox, SHILClone};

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
pub use win32macros_rust::{ALIGN_UP, ARRAYSIZE, ARRAY_SIZE, ARRAY_SIZE_PACKED, ASSERT, C_ASSERT, CopyMemory, DBG_TYPECHECK, DBG_UNREFERENCED_LOCAL_VARIABLE, DECLARE_CONST_UNICODE_STRING, DPRINT1, ERR_ON, FAILED_UNEXPECTEDLY, FD_SET, FD_ZERO, FIELD_OFFSET, FIXME_ON, GET_WHEEL_DELTA_WPARAM, GET_X_LPARAM, GET_Y_LPARAM, GetAValue, GetBValue, GetGValue, GetRValue, HIBYTE, HIWORD, HRESULT_FROM_WIN32, HandleToUlong, IDE_SET_ADVANCE_PIO_MODE, IDE_SET_DEFAULT_PIO_MODE, IDE_SET_MWDMA_MODE, IDE_SET_SWDMA_MODE, IDE_SET_UDMA_MODE, IS_INTRESOURCE, InitializeObjectAttributes, IntToPtr, IsContainerPartition, IsEqualGUID, IsFTPartition, IsRecognizedPartition, LANGIDFROMLCID, LOBYTE, LOWORD, LongToHandle, LongToPtr, MAKEINTATOM, MAKEINTRESOURCEA, MAKEINTRESOURCEW, MAKELANGID, MAKELCID, MAKELONG, MAKEWORD, MoveMemory, PAGE_ROUND_UP, PRIMARYLANGID, PtrToInt, PtrToLong, PtrToUint, PtrToUlong, RGB, RGBA, RTL_CONSTANT_STRING, RTL_CONTAINS_FIELD, RTL_FIELD_SIZE, RTL_NUMBER_OF, RTL_NUMBER_OF_FIELD, RTL_SIZEOF_THROUGH_FIELD, RtlCopyMemory, RtlFillMemory, RtlGetProcessHeap, RtlMoveMemory, RtlZeroMemory, SORTIDFROMLCID, SRB_STATUS, SUBLANGID, TRACE_ON, UIntToPtr, ULongToHandle, ULongToPtr, UNIMPLEMENTED, UNIMPLEMENTED_DBGBREAK, UNIMPLEMENTED_ONCE, UNREACHABLE, UNREFERENCED_PARAMETER, UintToPtr, UlongToHandle, UlongToPtr, WARN_ON, WINE_ERR, WINE_ERR_, WINE_FIXME, WINE_FIXME_, WINE_TRACE, WINE_TRACE_, WINE_UNIMPLEMENTED, WINE_WARN, WINE_WARN_, ZeroMemory, __FUNCTION__, __HRESULT_FROM_WIN32, __va_call, __wine_dprintf, __wine_is_debug_on, _countof, wide_bytes};
// <assert.h>-style `assert!`: win32macros_rust's, forwarded so it beats core's prelude `assert!`.
macro_rules! assert {
    ($($t:tt)*) => { ::win32macros_rust::assert!($($t)*) };
}

// The island re-exports the base NT identity: pub use ntdll_sys::nt::*;

// ==== port facts: constants evaluated by clang from the C headers (generated -- `rustconv port resolve`) ====
pub const VT_BOOL: u32 = 0xB; // clang, winlist.cpp
pub const VT_DISPATCH: u32 = 9; // clang, winlist.cpp
pub const VT_EMPTY: u32 = 0; // clang, winlist.cpp
pub const VT_I4: u32 = 3; // clang, winlist.cpp
pub const VT_SAFEARRAY: u32 = 0x1B; // clang, winlist.cpp
pub const VT_UI4: u32 = 0x13; // clang, winlist.cpp
pub const VT_UNKNOWN: u32 = 0xD; // clang, winlist.cpp
// ==== end port facts ====

// ==== port cppapp: the module's C++ classes (generated -- `rustconv port cppapp`) ====
pub use crate::shdocvw_sublib::cpp_classes::*;
pub use crate::shdocvw_sublib::cpp_classes::{ADDFAVORITEDIALOGDATA, ADDFAVORITEDIALOGDATA__delete, ADDFAVORITEDIALOGDATA__make_0, ADDFAVORITEDIALOGDATA__new_0, ADDFAVORITEDIALOGDATA__new_in_0, ADDFAVORITEDIALOGDATA__zeroed, CExplorerBand, CExplorerBand__IDispatch_VTBL, CExplorerBand__VTBL_b0, CExplorerBand____base0___base10_INamespaceProxy_VTBL, CExplorerBand____base0___base11_IDropTarget_VTBL, CExplorerBand____base0___base12_IDropSource_VTBL, CExplorerBand____base0___base1_IDeskBand_VTBL, CExplorerBand____base0___base2_IObjectWithSite_VTBL, CExplorerBand____base0___base3_IInputObject_VTBL, CExplorerBand____base0___base4_IPersistStream_VTBL, CExplorerBand____base0___base5_IOleCommandTarget_VTBL, CExplorerBand____base0___base6_IServiceProvider_VTBL, CExplorerBand____base0___base7_IContextMenu_VTBL, CExplorerBand____base0___base8_IBandNavigate_VTBL, CExplorerBand____base0___base9_IWinEventHandler_VTBL, CExplorerBand__delete, CExplorerBand__make_0, CExplorerBand__new_0, CExplorerBand__new_in_0, CExplorerBand__zeroed, CFavBand, CFavBand__VTBL_b0, CFavBand____base0___base10_INamespaceProxy_VTBL, CFavBand____base0___base11_IDropTarget_VTBL, CFavBand____base0___base12_IDropSource_VTBL, CFavBand____base0___base1_IDeskBand_VTBL, CFavBand____base0___base2_IObjectWithSite_VTBL, CFavBand____base0___base3_IInputObject_VTBL, CFavBand____base0___base4_IPersistStream_VTBL, CFavBand____base0___base5_IOleCommandTarget_VTBL, CFavBand____base0___base6_IServiceProvider_VTBL, CFavBand____base0___base7_IContextMenu_VTBL, CFavBand____base0___base8_IBandNavigate_VTBL, CFavBand____base0___base9_IWinEventHandler_VTBL, CFavBand__delete, CFavBand__make_0, CFavBand__new_0, CFavBand__new_in_0, CFavBand__zeroed, CItemData, CItemData__delete, CItemData__make_0, CItemData__new_0, CItemData__new_in_0, CItemData__zeroed, CMenuTemp, CMenuTemp__delete, CMenuTemp__make_0, CMenuTemp__new_0, CMenuTemp__new_in_0, CMenuTemp__zeroed, CMruBase, CMruBase__IMruDataList_VTBL, CMruBase__VTBL_own, CMruBase__delete, CMruBase__make_0, CMruBase__new_0, CMruBase__new_in_0, CMruBase__vtbl, CMruBase__zeroed, CMruClassFactory, CMruClassFactory__IClassFactory_VTBL, CMruClassFactory__delete, CMruClassFactory__make_0, CMruClassFactory__new_0, CMruClassFactory__new_in_0, CMruClassFactory__zeroed, CMruLongList, CMruLongList__VTBL_b0, CMruLongList__delete, CMruLongList__make_0, CMruLongList__new_0, CMruLongList__new_in_0, CMruLongList__zeroed, CMruNode, CMruNode__VTBL_b0b0, CMruNode__delete, CMruNode__make_0, CMruNode__make_1, CMruNode__new_0, CMruNode__new_1, CMruNode__new_in_0, CMruNode__new_in_1, CMruNode__zeroed, CMruPidlList, CMruPidlList__IMruPidlList_VTBL, CMruPidlList__VTBL_b0b0b0, CMruPidlList____base0___base0___base0___base0_IMruDataList_VTBL, CMruPidlList__delete, CMruPidlList__make_0, CMruPidlList__new_0, CMruPidlList__new_in_0, CMruPidlList__zeroed, CMruShortList, CMruShortList__VTBL_b0, CMruShortList__delete, CMruShortList__make_0, CMruShortList__new_0, CMruShortList__new_in_0, CMruShortList__zeroed, CNSCBand, CNSCBand__CLASS_NAME, CNSCBand__IBandNavigate_VTBL, CNSCBand__IContextMenu_VTBL, CNSCBand__IDeskBand_VTBL, CNSCBand__IDropSource_VTBL, CNSCBand__IDropTarget_VTBL, CNSCBand__IInputObject_VTBL, CNSCBand__INamespaceProxy_VTBL, CNSCBand__IObjectWithSite_VTBL, CNSCBand__IOleCommandTarget_VTBL, CNSCBand__IPersistStream_VTBL, CNSCBand__IServiceProvider_VTBL, CNSCBand__IWinEventHandler_VTBL, CNSCBand__VTBL_own, CNSCBand__WND_CLASS, CNSCBand__delete, CNSCBand__make_0, CNSCBand__new_0, CNSCBand__new_in_0, CNSCBand__vtbl, CNSCBand__zeroed, CSafeMutex, CSafeMutex__delete, CSafeMutex__make_0, CSafeMutex__new_0, CSafeMutex__new_in_0, CSafeMutex__zeroed, CToolbar, CToolbar__delete, CToolbar__make_0, CToolbar__new_0, CToolbar__new_in_0, CToolbar__zeroed, CTreeView, CTreeView__delete, CTreeView__make_0, CTreeView__new_0, CTreeView__new_in_0, CTreeView__zeroed, CWindow, CWindow__delete, CWindow__make_0, CWindow__new_0, CWindow__new_in_0, CWindow__rcDefault, CWindow__zeroed, IBandNavigate, IBandNavigateVtbl, IInputObject, IInputObjectVtbl, IMruDataList, IMruDataListVtbl, IMruPidlList, IMruPidlListVtbl, INamespaceProxy, INamespaceProxyVtbl, IWinEventHandler, IWinEventHandlerVtbl, ObjectMap, UPDATEITEMFLAGS, UPDATEITEMFLAGS_UIF_ALL, UPDATEITEMFLAGS_UIF_GETREAL, UPDATEITEMFLAGS_UIF_IMAGE, UPDATEITEMFLAGS_UIF_TEXT, _IDHWNDPAIR, _IDHWNDPAIR__delete, _IDHWNDPAIR__make_0, _IDHWNDPAIR__new_0, _IDHWNDPAIR__new_in_0, _IDHWNDPAIR__zeroed, _U_MENUorID, _U_RECT, cpp_alloc, cpp_delete, cpp_delete_array, cpp_free, cpp_new, cpp_new_array, cpp_new_in, cpp_pure_virtual_call, gModule, s_vaEmpty};
// ==== end port cppapp ====
