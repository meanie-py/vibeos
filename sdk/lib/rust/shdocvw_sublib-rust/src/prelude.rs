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
pub use win32macros_rust::{ALIGN_UP, ARRAYSIZE, ARRAY_SIZE, ARRAY_SIZE_PACKED, ASSERT, C_ASSERT, CopyMemory, DBG_TYPECHECK, DBG_UNREFERENCED_LOCAL_VARIABLE, DECLARE_CONST_UNICODE_STRING, DPRINT1, DWLP_DLGPROC, DWLP_MSGRESULT, DWLP_USER, ERR_ON, FAILED_UNEXPECTEDLY, FD_SET, FD_ZERO, FIELD_OFFSET, FIXME_ON, GET_WHEEL_DELTA_WPARAM, GET_X_LPARAM, GET_Y_LPARAM, GetAValue, GetBValue, GetGValue, GetRValue, HIBYTE, HIWORD, HRESULT_FROM_WIN32, HandleToUlong, IDE_SET_ADVANCE_PIO_MODE, IDE_SET_DEFAULT_PIO_MODE, IDE_SET_MWDMA_MODE, IDE_SET_SWDMA_MODE, IDE_SET_UDMA_MODE, INVALID_HANDLE_VALUE, IS_INTRESOURCE, InitializeObjectAttributes, IntToPtr, InterlockedCompareExchange, InterlockedCompareExchangePointer, InterlockedDecrement, InterlockedDecrement64, InterlockedExchange, InterlockedExchangePointer, InterlockedIncrement, InterlockedIncrement64, IsContainerPartition, IsEqualGUID, IsFTPartition, IsRecognizedPartition, LANGIDFROMLCID, LOBYTE, LOWORD, LongToHandle, LongToPtr, MAKEINTATOM, MAKEINTRESOURCEA, MAKEINTRESOURCEW, MAKELANGID, MAKELCID, MAKELONG, MAKEWORD, MoveMemory, PAGE_ROUND_UP, PRIMARYLANGID, PtrToInt, PtrToLong, PtrToUint, PtrToUlong, RGB, RGBA, RTL_CONSTANT_STRING, RTL_CONTAINS_FIELD, RTL_FIELD_SIZE, RTL_NUMBER_OF, RTL_NUMBER_OF_FIELD, RTL_SIZEOF_THROUGH_FIELD, RtlCopyMemory, RtlFillMemory, RtlGetProcessHeap, RtlMoveMemory, RtlSecureZeroMemory, RtlZeroMemory, SORTIDFROMLCID, SRB_STATUS, SUBLANGID, SecureZeroMemory, TRACE_ON, UIntToPtr, ULongToHandle, ULongToPtr, UNICODE_NULL, UNIMPLEMENTED_DBGBREAK, UNREACHABLE, UNREFERENCED_PARAMETER, UintToPtr, UlongToHandle, UlongToPtr, WARN_ON, WINE_ERR, WINE_ERR_, WINE_FIXME, WINE_FIXME_, WINE_TRACE, WINE_TRACE_, WINE_UNIMPLEMENTED, WINE_WARN, WINE_WARN_, ZeroMemory, __FUNCTION__, __HRESULT_FROM_WIN32, __debugbreak, __p___argc, __p___argv, __p___wargv, __p__environ, __p__pgmptr, __p__wenviron, __p__wpgmptr, __va_call, __wine_dprintf, __wine_is_debug_on, _byteswap_uint64, _byteswap_ulong, _byteswap_ushort, _copysignf, _countof, acosf, array_len_raw, asinf, atan2f, atanf, ceilf, copysignf, cosf, coshf, debugstr_a, debugstr_an, debugstr_fourcc, debugstr_guid, debugstr_time, debugstr_variant, debugstr_vt, debugstr_w, debugstr_wn, expf, fabsf, floorf, fmax, fmaxf, fmin, fminf, fmodf, heap_alloc, heap_alloc_zero, heap_calloc, heap_free, heap_realloc, iswalnum, iswalpha, iswcntrl, iswdigit, iswgraph, iswlower, iswprint, iswpunct, iswspace, iswupper, iswxdigit, log10f, log2, log2f, logf, lrint, lrintf, powf, rint, rintf, round, roundf, sinf, sinhf, sqrtf, strlenW, tanf, tanhf, tolowerW, wide_bytes, wine_dbgstr_a, wine_dbgstr_fourcc, wine_dbgstr_guid, wine_dbgstr_longlong, wine_dbgstr_point, wine_dbgstr_rect, wine_dbgstr_variant, wine_dbgstr_vt, wine_dbgstr_w, wmemchr};
// <assert.h>-style `assert!`: win32macros_rust's, forwarded so it beats core's prelude `assert!`.
macro_rules! assert {
    ($($t:tt)*) => { ::win32macros_rust::assert!($($t)*) };
}

// The island re-exports the base NT identity: pub use ntdll_sys::nt::*;

// ==== port facts: constants evaluated by clang from the C headers (generated -- `rustconv port resolve`) ====
pub const BFFM_VALIDATEFAILED: i32 = 4; // clang, utility.cpp
pub const COMPARE_BY_IEILISEQUAL: i32 = 3; // clang, mrulist.cpp
pub const COMPARE_BY_MASK: i32 = 0xF; // clang, mrulist.cpp
pub const COMPARE_BY_MEMCMP: i32 = 0; // clang, mrulist.cpp
pub const COMPARE_BY_STRCMPIW: i32 = 1; // clang, mrulist.cpp
pub const COMPARE_BY_STRCMPW: i32 = 2; // clang, mrulist.cpp
pub const IDS_FAVORITES: u32 = 6; // clang, CFavBand.cpp
pub const PATH_VALID_ELEMENT: i32 = 0x1E4; // clang, utility.cpp
pub const SLOT_LOADED: i32 = 1; // clang, mrulist.cpp
pub const SLOT_SET: i32 = 2; // clang, mrulist.cpp
pub const TARGET_EVENTS: i32 = 0x802319F; // clang, CNSCBand.cpp
pub const TB_ADDSTRING: i32 = 0x44D; // clang, CFavBand.cpp
pub const TIMER_ID_REFRESH: i32 = 0x270F; // clang, CNSCBand.cpp
pub const TVN_BEGINDRAG: u32 = 0xFFFFFE38; // clang, CNSCBand.cpp
pub const TVN_BEGINRDRAG: u32 = 0xFFFFFE37; // clang, CNSCBand.cpp
pub const TVN_DELETEITEM: u32 = 0xFFFFFE36; // clang, CNSCBand.cpp
pub const TVN_ITEMEXPANDING: u32 = 0xFFFFFE3A; // clang, CNSCBand.cpp
pub const TVN_SELCHANGED: u32 = 0xFFFFFE3D; // clang, CNSCBand.cpp
// ==== end port facts ====

// ==== port cppapp: the module's C++ classes (generated -- `rustconv port cppapp`) ====
pub use crate::shdocvw_sublib::cpp_classes::*;
pub use crate::shdocvw_sublib::cpp_classes::{ADDFAVORITEDIALOGDATA, ADDFAVORITEDIALOGDATA__delete, ADDFAVORITEDIALOGDATA__make_0, ADDFAVORITEDIALOGDATA__new_0, ADDFAVORITEDIALOGDATA__new_in_0, ADDFAVORITEDIALOGDATA__zeroed, CExplorerBand, CExplorerBand__IDispatch_VTBL, CExplorerBand__VTBL_b0, CExplorerBand____base0___base10_INamespaceProxy_VTBL, CExplorerBand____base0___base11_IDropTarget_VTBL, CExplorerBand____base0___base12_IDropSource_VTBL, CExplorerBand____base0___base1_IDeskBand_VTBL, CExplorerBand____base0___base2_IObjectWithSite_VTBL, CExplorerBand____base0___base3_IInputObject_VTBL, CExplorerBand____base0___base4_IPersistStream_VTBL, CExplorerBand____base0___base5_IOleCommandTarget_VTBL, CExplorerBand____base0___base6_IServiceProvider_VTBL, CExplorerBand____base0___base7_IContextMenu_VTBL, CExplorerBand____base0___base8_IBandNavigate_VTBL, CExplorerBand____base0___base9_IWinEventHandler_VTBL, CExplorerBand__delete, CExplorerBand__make_0, CExplorerBand__new_0, CExplorerBand__new_in_0, CExplorerBand__zeroed, CFavBand, CFavBand__VTBL_b0, CFavBand____base0___base10_INamespaceProxy_VTBL, CFavBand____base0___base11_IDropTarget_VTBL, CFavBand____base0___base12_IDropSource_VTBL, CFavBand____base0___base1_IDeskBand_VTBL, CFavBand____base0___base2_IObjectWithSite_VTBL, CFavBand____base0___base3_IInputObject_VTBL, CFavBand____base0___base4_IPersistStream_VTBL, CFavBand____base0___base5_IOleCommandTarget_VTBL, CFavBand____base0___base6_IServiceProvider_VTBL, CFavBand____base0___base7_IContextMenu_VTBL, CFavBand____base0___base8_IBandNavigate_VTBL, CFavBand____base0___base9_IWinEventHandler_VTBL, CFavBand__delete, CFavBand__make_0, CFavBand__new_0, CFavBand__new_in_0, CFavBand__zeroed, CItemData, CItemData__delete, CItemData__make_0, CItemData__new_0, CItemData__new_in_0, CItemData__zeroed, CMenuTemp, CMenuTemp__delete, CMenuTemp__make_0, CMenuTemp__new_0, CMenuTemp__new_in_0, CMenuTemp__zeroed, CMruBase, CMruBase__IMruDataList_VTBL, CMruBase__VTBL_own, CMruBase__delete, CMruBase__make_0, CMruBase__new_0, CMruBase__new_in_0, CMruBase__vtbl, CMruBase__zeroed, CMruClassFactory, CMruClassFactory__IClassFactory_VTBL, CMruClassFactory__delete, CMruClassFactory__make_0, CMruClassFactory__new_0, CMruClassFactory__new_in_0, CMruClassFactory__zeroed, CMruLongList, CMruLongList__VTBL_b0, CMruLongList__delete, CMruLongList__make_0, CMruLongList__new_0, CMruLongList__new_in_0, CMruLongList__zeroed, CMruNode, CMruNode__VTBL_b0b0, CMruNode__delete, CMruNode__make_0, CMruNode__make_1, CMruNode__new_0, CMruNode__new_1, CMruNode__new_in_0, CMruNode__new_in_1, CMruNode__zeroed, CMruPidlList, CMruPidlList__IMruPidlList_VTBL, CMruPidlList__VTBL_b0b0b0, CMruPidlList____base0___base0___base0___base0_IMruDataList_VTBL, CMruPidlList__delete, CMruPidlList__make_0, CMruPidlList__new_0, CMruPidlList__new_in_0, CMruPidlList__zeroed, CMruShortList, CMruShortList__VTBL_b0, CMruShortList__delete, CMruShortList__make_0, CMruShortList__new_0, CMruShortList__new_in_0, CMruShortList__zeroed, CNSCBand, CNSCBand__CLASS_NAME, CNSCBand__IBandNavigate_VTBL, CNSCBand__IContextMenu_VTBL, CNSCBand__IDeskBand_VTBL, CNSCBand__IDropSource_VTBL, CNSCBand__IDropTarget_VTBL, CNSCBand__IInputObject_VTBL, CNSCBand__INamespaceProxy_VTBL, CNSCBand__IObjectWithSite_VTBL, CNSCBand__IOleCommandTarget_VTBL, CNSCBand__IPersistStream_VTBL, CNSCBand__IServiceProvider_VTBL, CNSCBand__IWinEventHandler_VTBL, CNSCBand__VTBL_own, CNSCBand__WND_CLASS, CNSCBand__delete, CNSCBand__make_0, CNSCBand__new_0, CNSCBand__new_in_0, CNSCBand__vtbl, CNSCBand__zeroed, CSafeMutex, CSafeMutex__delete, CSafeMutex__make_0, CSafeMutex__new_0, CSafeMutex__new_in_0, CSafeMutex__zeroed, CToolbar, CToolbar__delete, CToolbar__make_0, CToolbar__new_0, CToolbar__new_in_0, CToolbar__zeroed, CTreeView, CTreeView__delete, CTreeView__make_0, CTreeView__new_0, CTreeView__new_in_0, CTreeView__zeroed, CWindow, CWindow__delete, CWindow__make_0, CWindow__new_0, CWindow__new_in_0, CWindow__rcDefault, CWindow__zeroed, IBandNavigate, IBandNavigateVtbl, IInputObject, IInputObjectVtbl, IMruDataList, IMruDataListVtbl, IMruPidlList, IMruPidlListVtbl, INamespaceProxy, INamespaceProxyVtbl, IWinEventHandler, IWinEventHandlerVtbl, ObjectMap, UPDATEITEMFLAGS, UPDATEITEMFLAGS_UIF_ALL, UPDATEITEMFLAGS_UIF_GETREAL, UPDATEITEMFLAGS_UIF_IMAGE, UPDATEITEMFLAGS_UIF_TEXT, _IDHWNDPAIR, _IDHWNDPAIR__delete, _IDHWNDPAIR__make_0, _IDHWNDPAIR__new_0, _IDHWNDPAIR__new_in_0, _IDHWNDPAIR__zeroed, _U_MENUorID, _U_RECT, cpp_alloc, cpp_delete, cpp_delete_array, cpp_free, cpp_new, cpp_new_array, cpp_new_in, cpp_pure_virtual_call, gModule, s_vaEmpty};
// ==== end port cppapp ====

// ==== port resolve: tree consensus (generated -- re-run `rustconv port resolve`) ====
pub const CLSCTX_INPROC_SERVER: tagCLSCTX = tagCLSCTX_CLSCTX_INPROC_SERVER; // island enum // gen:a0abdc106437
pub const NM_CLICK: u32 = 0xFFFFFFFE; // acppage-rust/src/prelude.rs // gen:79a739747a03
pub const NM_RCLICK: u32 = 0xFFFFFFFB; // comctl32-rust/src/prelude.rs // gen:2a5680c13cfd
pub const NM_SETFOCUS: u32 = 0xFFFFFFF9; // comctl32-rust/src/prelude.rs // gen:0ef3f62a9a94
pub const SHCONTF_FOLDERS: tagSHCONTF = tagSHCONTF_SHCONTF_FOLDERS; // island enum // gen:cad2c4590e93
pub const SHCONTF_NONFOLDERS: tagSHCONTF = tagSHCONTF_SHCONTF_NONFOLDERS; // island enum // gen:170bd62639f1
pub const SHGDN_FOREDITING: tagSHGDN = tagSHGDN_SHGDN_FOREDITING; // island enum // gen:f67a535ae16f
pub const SHGDN_FORPARSING: tagSHGDN = tagSHGDN_SHGDN_FORPARSING; // island enum // gen:adc87fec1855
pub const SHGDN_INFOLDER: tagSHGDN = tagSHGDN_SHGDN_INFOLDER; // island enum // gen:91165c2140db
pub const SHGDN_NORMAL: tagSHGDN = tagSHGDN_SHGDN_NORMAL; // island enum // gen:a5dd771df8cc
pub const SWC_BROWSER: ShellWindowTypeConstants = ShellWindowTypeConstants_SWC_BROWSER; // island enum // gen:ad9981b714a6
pub const SWFO_INCLUDEPENDING: ShellWindowFindWindowOptions = ShellWindowFindWindowOptions_SWFO_INCLUDEPENDING; // island enum // gen:91187c025da1
pub const SWFO_NEEDDISPATCH: ShellWindowFindWindowOptions = ShellWindowFindWindowOptions_SWFO_NEEDDISPATCH; // island enum // gen:a2fb8500421c
pub const TB_ADDBUTTONS: i32 = 0x444; // mplay32-rust/src/prelude.rs // gen:11f9d4650d07
pub const TVHT_ONITEM: i32 = 0x46; // comctl32-rust/src/prelude.rs // gen:7adc37607a40
pub const TVM_EDITLABEL: i32 = 0x1141; // mmc_new-rust/src/prelude.rs // gen:9157503af603
pub const UIF_ALL: CNSCBand_UPDATEITEMFLAGS = CNSCBand_UPDATEITEMFLAGS_UIF_ALL; // island enum // gen:bbe3df8d141c
pub const VT_ARRAY: VARENUM = VARENUM_VT_ARRAY; // island enum // gen:b7cf6ea32767
pub const VT_BOOL: VARENUM = VARENUM_VT_BOOL; // island enum // gen:c4d7afe1136c
pub const VT_DISPATCH: VARENUM = VARENUM_VT_DISPATCH; // island enum // gen:7be29f2c4786
pub const VT_EMPTY: VARENUM = VARENUM_VT_EMPTY; // island enum // gen:0c7d1552c581
pub const VT_I4: VARENUM = VARENUM_VT_I4; // island enum // gen:325d4c78ebc7
pub const VT_SAFEARRAY: VARENUM = VARENUM_VT_SAFEARRAY; // island enum // gen:d25524abfff6
pub const VT_UI1: VARENUM = VARENUM_VT_UI1; // island enum // gen:0a4d59b8f3a6
pub const VT_UI4: VARENUM = VARENUM_VT_UI4; // island enum // gen:339d5b7c5b19
pub const VT_UNKNOWN: VARENUM = VARENUM_VT_UNKNOWN; // island enum // gen:b467b4210365
extern "C" {
    pub fn ros_dbg_log( cls: ::core::ffi::c_uint, ch: *mut __wine_debug_channel, file: *const ::core::ffi::c_char, func: *const ::core::ffi::c_char, line: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ... ) -> ::core::ffi::c_int; // winegdi-rust/src/types_i386.rs // gen:3291f684b033
}
extern "system" {
    pub fn CallWindowProcW( arg1: WNDPROC, arg2: HWND, arg3: UINT, arg4: WPARAM, arg5: LPARAM, ) -> LRESULT; // aclui-rust/src/types_i386.rs // gen:e20f8c580dce
    pub fn ClientToScreen(arg1: HWND, arg2: LPPOINT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:c97a37b41925
    pub fn CloseHandle(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:4a43278b42fd
    pub fn CreateMutexW(arg1: LPSECURITY_ATTRIBUTES, arg2: BOOL, arg3: LPCWSTR) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:11d3acc96de6
    pub fn CreatePopupMenu() -> HMENU; // aclui-rust/src/types_i386.rs // gen:c2b6cb88071b
    pub fn CreateWindowExW( dwExStyle: DWORD, lpClassName: LPCWSTR, lpWindowName: LPCWSTR, dwStyle: DWORD, X: ::core::ffi::c_int, Y: ::core::ffi::c_int, nWidth: ::core::ffi::c_int, nHeight: ::core::ffi::c_int, hWndParent: HWND, hMenu: HMENU, hInstance: HINSTANCE, lpParam: LPVOID, ) -> HWND; // aclui-rust/src/types_i386.rs // gen:13b93f968a36
    pub fn DefWindowProcW(arg1: HWND, arg2: UINT, arg3: WPARAM, arg4: LPARAM) -> LRESULT; // aclui-rust/src/types_i386.rs // gen:aca94375b75d
    pub fn DeleteMenu(arg1: HMENU, arg2: UINT, arg3: UINT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:c6e121292dfd
    pub fn DestroyMenu(arg1: HMENU) -> BOOL; // aclui-rust/src/types_i386.rs // gen:5f33e0f590fb
    pub fn DestroyWindow(arg1: HWND) -> BOOL; // aclui-rust/src/types_i386.rs // gen:b6137cacf702
    pub fn FindWindowExW(arg1: HWND, arg2: HWND, arg3: LPCWSTR, arg4: LPCWSTR) -> HWND; // aclui-rust/src/types_i386.rs // gen:3f4ed763c87f
    pub fn FreeLibrary(arg1: HMODULE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:fcc80d36382e
    pub fn GetClientRect(arg1: HWND, arg2: LPRECT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:ef10fc0cc6f5
    pub fn GetCursorPos(arg1: LPPOINT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:4ebf9f96bef7
    pub fn GetKeyState(arg1: ::core::ffi::c_int) -> SHORT; // aclui-rust/src/types_i386.rs // gen:39ec0894e330
    pub fn GetLastError() -> DWORD; // aclui-rust/src/types_i386.rs // gen:50e246193424
    pub fn GetMenuItemCount(arg1: HMENU) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:ef15aafc1058
    pub fn GetMenuItemInfoW(arg1: HMENU, arg2: UINT, arg3: BOOL, arg4: LPMENUITEMINFOW) -> BOOL; // aclui-rust/src/types_i386.rs // gen:9e4d6ffce0dd
    pub fn GetWindow(arg1: HWND, arg2: UINT) -> HWND; // aclui-rust/src/types_i386.rs // gen:76e43ccd4ee7
    #[cfg_attr(target_arch = "x86", link_name = "GetWindowLongW")]
    pub fn GetWindowLongPtrW(hWnd: HWND, nIndex: INT) -> LONG_PTR; // charmap-rust/src/prelude.rs // gen:79545aae4953
    pub fn GetWindowRect(arg1: HWND, arg2: LPRECT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:c643e52829aa
    pub fn IsChild(arg1: HWND, arg2: HWND) -> BOOL; // aclui-rust/src/types_i386.rs // gen:9e5d054d1c63
    pub fn KillTimer(arg1: HWND, arg2: UINT_PTR) -> BOOL; // aclui-rust/src/types_i386.rs // gen:ba76aa7174f9
    pub fn LoadBitmapW(arg1: HINSTANCE, arg2: LPCWSTR) -> HBITMAP; // aclui-rust/src/types_i386.rs // gen:acaecfe97ea7
    pub fn LoadLibraryExW(arg1: LPCWSTR, arg2: HANDLE, arg3: DWORD) -> HINSTANCE; // aclui-rust/src/types_i386.rs // gen:04330743bd1e
    pub fn LoadStringW( hInstance: HINSTANCE, uID: UINT, lpBuffer: LPWSTR, cchBufferMax: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:cb1bdfb02278
    pub fn LocalAlloc(arg1: UINT, arg2: SIZE_T) -> HLOCAL; // aclui-rust/src/types_i386.rs // gen:68642d9620a9
    pub fn LocalFree(arg1: HLOCAL) -> HLOCAL; // aclui-rust/src/types_i386.rs // gen:7fcc067b765c
    pub fn MessageBeep(uType: UINT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:89bf78d97355
    pub fn MoveWindow( arg1: HWND, arg2: ::core::ffi::c_int, arg3: ::core::ffi::c_int, arg4: ::core::ffi::c_int, arg5: ::core::ffi::c_int, arg6: BOOL, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:dd7ecd6b3241
    pub fn RegCloseKey(hKey: HKEY) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:d83c13224bef
    pub fn ReleaseMutex(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:6a12a8f4cfce
    pub fn ScreenToClient(arg1: HWND, arg2: LPPOINT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:e0b384d622d2
    pub fn SendMessageW(arg1: HWND, arg2: UINT, arg3: WPARAM, arg4: LPARAM) -> LRESULT; // aclui-rust/src/types_i386.rs // gen:9028b9ea3245
    pub fn SetFocus(arg1: HWND) -> HWND; // aclui-rust/src/types_i386.rs // gen:d2a54359119f
    pub fn SetParent(arg1: HWND, arg2: HWND) -> HWND; // aclui-rust/src/types_i386.rs // gen:64886cd53ce0
    pub fn SetTimer(arg1: HWND, arg2: UINT_PTR, arg3: UINT, arg4: TIMERPROC) -> UINT_PTR; // aclui-rust/src/types_i386.rs // gen:4ec7a1ac58ac
    #[cfg_attr(target_arch = "x86", link_name = "SetWindowLongW")]
    pub fn SetWindowLongPtrW(hWnd: HWND, nIndex: INT, dwNewLong: LONG_PTR) -> LONG_PTR; // charmap-rust/src/prelude.rs // gen:07cfdf4cb040
    pub fn SetWindowTextW(arg1: HWND, arg2: LPCWSTR) -> BOOL; // aclui-rust/src/types_i386.rs // gen:ae46b8770144
    pub fn ShowWindow(arg1: HWND, arg2: ::core::ffi::c_int) -> BOOL; // aclui-rust/src/types_i386.rs // gen:a99a94e9f6ba
    pub fn TrackPopupMenu( arg1: HMENU, arg2: UINT, arg3: ::core::ffi::c_int, arg4: ::core::ffi::c_int, arg5: ::core::ffi::c_int, arg6: HWND, arg7: LPCRECT, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:61823a6c41db
    pub fn TranslateMessage(arg1: *const MSG) -> BOOL; // aclui-rust/src/types_i386.rs // gen:66dd7ed322c3
    pub fn WaitForSingleObject(hHandle: HANDLE, dwMilliseconds: DWORD) -> DWORD; // aclui-rust/src/types_i386.rs // gen:0d4f240a125e
    pub fn WritePrivateProfileStringW( arg1: LPCWSTR, arg2: LPCWSTR, arg3: LPCWSTR, arg4: LPCWSTR, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:a228bf4cf3d5
    pub fn lstrcmpW(arg1: LPCWSTR, arg2: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:4862658b57c4
    pub fn lstrcmpiA(arg1: LPCSTR, arg2: LPCSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:2950b2f3c515
    pub fn lstrcmpiW(arg1: LPCWSTR, arg2: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:f3454dea79d1
    pub fn lstrcpynW(arg1: LPWSTR, arg2: LPCWSTR, arg3: ::core::ffi::c_int) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:0abd4a9770ae
}
// ==== end port resolve ====

// ==== port resolve: cross-TU definitions (generated) ====
pub use crate::shdocvw_sublib::utility_cpp_h::AddUrlToFavorites;
pub use crate::shdocvw_sublib::utility_cpp_h::IEILIsEqual;
pub use crate::shdocvw_sublib::shdocvw_h_h::SHDOCVW_LockModule;
pub use crate::shdocvw_sublib::shdocvw_h_h::SHDOCVW_UnlockModule;
pub use crate::shdocvw_sublib::utility_cpp_h::SHELL_GetIDListFromObject;
pub use crate::shdocvw_sublib::utility_cpp_h::SHELL_IsEqualAbsoluteID;
pub use crate::shdocvw_sublib::utility_cpp_h::SHELL_IsVerb;
pub use crate::shdocvw_sublib::utility_cpp_h::SHELL_RemoveVerb;
pub use crate::shdocvw_sublib::utility_cpp_h::_ILIsDesktop;
// ==== end cross-TU definitions ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfExW, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, RtlUnicodeStringPrintf, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbLengthW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfExW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCbLengthW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};
pub use conutils_h::{AnsiText, Binary, CON_STREAM, CON_STREAM_MODE, CON_WRITE_FUNC, ConInitStdStreams, ConInitStdStreamsAndMode, ConMsgPrintf, ConMsgPuts, ConPrintf, ConPrintfV, ConPuts, ConResMsgPrintf, ConResMsgPrintfEx, ConResPrintf, ConResPrintfEx, ConResPrintfV, ConResPuts, ConResPutsEx, ConSetThreadUILanguage, ConStdStreamsSetCacheCodePage, ConStreamGetOSHandle, ConStreamInit, ConStreamInitEx, ConStreamSetCacheCodePage, ConStreamSetMode, ConStreamSetOSHandle, ConStreamWrite, ConWrite, INVALID_CP, K32LoadStringW, PCON_STREAM, StdErr, StdIn, StdOut, UTF16Text, UTF8Text, WideText, csStdErr, csStdIn, csStdOut};
pub use winelist_rust::{list_add_after, list_add_before, list_add_head, list_add_tail, list_count, list_empty, list_head, list_init, list_move_head, list_move_tail, list_next, list_prev, list_remove, list_tail};

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// ==== end port local types ====

// ==== port externs: C functions declared outside the island -- c2rust signature, clang calling convention (generated -- `rustconv port resolve`) ====
extern "system" {
    pub fn DispatchMessageW(arg1: *const MSG) -> LRESULT; // aclui-rust/src/types_i386.rs
}
pub use crate::prelude::DispatchMessageW as DispatchMessage; // sdk alias
pub use crate::types::IID_IShellLinkW as IID_IShellLink; // sdk alias
pub use crate::prelude::SendMessageW as SendMessage; // sdk alias
// ==== end port externs ====

// ==== port resolve: wine debug channels (generated) ====
#[repr(C)]
pub struct __wine_debug_channel { // wine/debug.h
    pub flags: ::core::ffi::c_uchar,
    pub name: [::core::ffi::c_char; 15],
}
pub static mut __wine_dbch_shdocvw: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x73\x68\x64\x6f\x63\x76\x77\x00\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch___default: *mut __wine_debug_channel =
    unsafe { &raw mut __wine_dbch_shdocvw };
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
pub type WIN32_FIND_DATA = WIN32_FIND_DATAW;
// ==== end UNICODE TCHAR family ====

// ==== port macros: SDK header macros, lowered from the preprocessor's own expansion (generated -- re-run `rustconv port macros`) ====
#[macro_export] macro_rules! HRESULT_CODE { ($p0:expr $(,)?) => { ($p0 & 0xFFFF) }; } // gen:cf237b6d05e9
#[macro_export] macro_rules! TreeView_DeleteAllItems { ($p0:expr $(,)?) => { ((SendMessageW((($p0) as _), (((0x1100 + 1)) as _), ((0) as _), (((((-(0x10000 as c_int))) as ULONG_PTR)) as LPARAM))) as BOOL) }; } // gen:8aa91ab59f50
#[macro_export] macro_rules! TreeView_DeleteItem { ($p0:expr, $p1:expr $(,)?) => { ((SendMessageW((($p0) as _), (((0x1100 + 1)) as _), ((0) as _), (($p1) as LPARAM))) as BOOL) }; } // gen:62c1a076bb7d
#[macro_export] macro_rules! TreeView_EditLabel { ($p0:expr, $p1:expr $(,)?) => { ((SendMessageW((($p0) as _), (((0x1100 + 65)) as _), ((0) as _), (($p1) as LPARAM))) as HWND) }; } // gen:908b9717b5c4
#[macro_export] macro_rules! TreeView_Expand { ($p0:expr, $p1:expr, $p2:expr $(,)?) => { ((SendMessageW((($p0) as _), (((0x1100 + 2)) as _), (($p2) as WPARAM), (($p1) as LPARAM))) as BOOL) }; } // gen:7702999bdfa0
#[macro_export] macro_rules! TreeView_GetChild { ($p0:expr, $p1:expr $(,)?) => { ((SendMessageW((($p0) as _), (((0x1100 + 10)) as _), ((0x4) as WPARAM), (($p1) as LPARAM))) as HTREEITEM) }; } // gen:60662373b2d2
#[macro_export] macro_rules! TreeView_GetEditControl { ($p0:expr $(,)?) => { ((SendMessageW((($p0) as _), (((0x1100 + 15)) as _), ((0) as _), ((0) as _))) as HWND) }; } // gen:5918fec836cb
#[macro_export] macro_rules! TreeView_GetFirstVisible { ($p0:expr $(,)?) => { ((SendMessageW((($p0) as _), (((0x1100 + 10)) as _), ((0x5) as WPARAM), ((0) as LPARAM))) as HTREEITEM) }; } // gen:4d3ff848e96d
#[macro_export] macro_rules! TreeView_GetItemRect { ($p0:expr, $p1:expr, $p2:expr, $p3:expr $(,)?) => { { { (*(($p2) as *mut HTREEITEM)) = (($p1) as _); }; ((SendMessageW((($p0) as _), (((0x1100 + 4)) as _), (($p3) as WPARAM), (($p2) as LPARAM))) as BOOL) } }; } // gen:1ae9b28bdafa
#[macro_export] macro_rules! TreeView_GetItemState { ($p0:expr, $p1:expr, $p2:expr $(,)?) => { ((SendMessageW((($p0) as _), (((0x1100 + 39)) as _), (($p1) as WPARAM), (($p2) as LPARAM))) as UINT) }; } // gen:0409b4947efc
#[macro_export] macro_rules! TreeView_GetNextSibling { ($p0:expr, $p1:expr $(,)?) => { ((SendMessageW((($p0) as _), (((0x1100 + 10)) as _), ((0x1) as WPARAM), (($p1) as LPARAM))) as HTREEITEM) }; } // gen:14e505b63bc3
#[macro_export] macro_rules! TreeView_GetParent { ($p0:expr, $p1:expr $(,)?) => { ((SendMessageW((($p0) as _), (((0x1100 + 10)) as _), ((0x3) as WPARAM), (($p1) as LPARAM))) as HTREEITEM) }; } // gen:99ea5af77c6f
#[macro_export] macro_rules! TreeView_GetRoot { ($p0:expr $(,)?) => { ((SendMessageW((($p0) as _), (((0x1100 + 10)) as _), ((0x0) as WPARAM), ((0) as LPARAM))) as HTREEITEM) }; } // gen:f06167ea18e6
#[macro_export] macro_rules! TreeView_GetSelection { ($p0:expr $(,)?) => { ((SendMessageW((($p0) as _), (((0x1100 + 10)) as _), ((0x9) as WPARAM), ((0) as LPARAM))) as HTREEITEM) }; } // gen:a02822de8d5d
#[macro_export] macro_rules! TreeView_HitTest { ($p0:expr, $p1:expr $(,)?) => { ((SendMessageW((($p0) as _), (((0x1100 + 17)) as _), ((0) as _), (($p1) as LPARAM))) as HTREEITEM) }; } // gen:436b7cd25d50
#[macro_export] macro_rules! TreeView_InsertItem { ($p0:expr, $p1:expr $(,)?) => { ((SendMessageW((($p0) as _), (((0x1100 + 50)) as _), ((0) as _), (($p1) as LPARAM))) as HTREEITEM) }; } // gen:f09989b8da59
#[macro_export] macro_rules! TreeView_SelectItem { ($p0:expr, $p1:expr $(,)?) => { ((SendMessageW((($p0) as _), (((0x1100 + 11)) as _), ((0x9) as WPARAM), (($p1) as LPARAM))) as BOOL) }; } // gen:c3869bda16d4
#[macro_export] macro_rules! TreeView_SetImageList { ($p0:expr, $p1:expr, $p2:expr $(,)?) => { ((SendMessageW((($p0) as _), (((0x1100 + 9)) as _), (($p2) as _), (($p1) as LPARAM))) as HIMAGELIST) }; } // gen:61839c5d536d
#[macro_export] macro_rules! TreeView_SetItem { ($p0:expr, $p1:expr $(,)?) => { ((SendMessageW((($p0) as _), (((0x1100 + 63)) as _), ((0) as _), (($p1) as LPARAM))) as BOOL) }; } // gen:8e64685a701d
#[macro_export] macro_rules! TreeView_SetItemHeight { ($p0:expr, $p1:expr $(,)?) => { ((SendMessageW((($p0) as _), (((0x1100 + 27)) as _), (($p1) as WPARAM), ((0) as _))) as c_int) }; } // gen:167627507443
#[macro_export] macro_rules! V_ARRAY { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.parray }; } // gen:3d65c5e7153c
#[macro_export] macro_rules! V_DISPATCH { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.pdispVal }; } // gen:6140ee7924c5
#[macro_export] macro_rules! V_UNKNOWN { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.punkVal }; } // gen:79ae51ee2046
#[macro_export] macro_rules! V_VT { ($p0:expr $(,)?) => { (*$p0).n1.n2.vt }; } // gen:bb0eb6ad6416
#[macro_export] macro_rules! max { ($p0:expr, $p1:expr $(,)?) => { (if ((($p0 > $p1) as c_int)) as isize != 0 { $p0 } else { $p1 }) }; } // gen:29bb71d79dfd
pub const CLASS_E_CLASSNOTAVAILABLE: HRESULT = ((0x80040111u32) as HRESULT); // gen:1197fd83f980
pub const CLASS_E_NOAGGREGATION: HRESULT = ((0x80040110u32) as HRESULT); // gen:01676cfea511
pub const CW_USEDEFAULT: c_int = ((0x80000000u32) as c_int); // gen:5affe1df4577
pub const DRAGDROP_S_CANCEL: HRESULT = ((0x00040101) as HRESULT); // gen:8f4c9e7ff34d
pub const DRAGDROP_S_DROP: HRESULT = ((0x00040100) as HRESULT); // gen:2e454147f436
pub const DRAGDROP_S_USEDEFAULTCURSORS: HRESULT = ((0x00040102) as HRESULT); // gen:1f903d39e8d9
pub const E_FAIL: HRESULT = ((0x80004005u32) as HRESULT); // gen:1275c1cb9e8d
pub const E_INVALIDARG: HRESULT = ((0x80070057u32) as HRESULT); // gen:cd8a52171603
pub const E_NOINTERFACE: HRESULT = ((0x80004002u32) as HRESULT); // gen:80daa5b2ffa6
pub const E_NOTIMPL: HRESULT = ((0x80004001u32) as HRESULT); // gen:cbf314acc21c
pub const E_OUTOFMEMORY: HRESULT = ((0x8007000Eu32) as HRESULT); // gen:98bee37aa995
pub const E_POINTER: HRESULT = ((0x80004003u32) as HRESULT); // gen:f72eeacc5d42
pub const E_UNEXPECTED: HRESULT = ((0x8000FFFFu32) as HRESULT); // gen:c1fe647c5e73
pub type IShellLink = IShellLinkW; // gen:4262c288a600
pub type LPNMTREEVIEW = LPNMTREEVIEWW; // gen:1095fbc6aea9
pub type LPNMTVDISPINFO = LPNMTVDISPINFOW; // gen:a5c8a934e6d0
pub type REFCLSID = *const CLSID; // gen:4a91e3a9efb2
pub type REFIID = *const IID; // gen:c79168ffaea6
pub const S_FALSE: HRESULT = ((1) as HRESULT); // gen:b1b8213e7dac
pub const S_OK: HRESULT = ((0) as HRESULT); // gen:9969a2c48b97
pub type TVITEM = TVITEMW; // gen:60d3f776db3f
pub const TVI_LAST: HTREEITEM = (((((-(0xfffe as c_int))) as ULONG_PTR)) as HTREEITEM); // gen:67ea6250a108
pub const TVI_ROOT: HTREEITEM = (((((-(0x10000 as c_int))) as ULONG_PTR)) as HTREEITEM); // gen:0427464169f3
pub type TV_INSERTSTRUCT = TVINSERTSTRUCTW; // gen:4f83a5ec6776
pub type TV_ITEMW = TVITEMW; // gen:7d1fa9f91c8f
pub use crate::{HRESULT_CODE, TreeView_DeleteAllItems, TreeView_DeleteItem, TreeView_EditLabel, TreeView_Expand, TreeView_GetChild, TreeView_GetEditControl, TreeView_GetFirstVisible, TreeView_GetItemRect, TreeView_GetItemState, TreeView_GetNextSibling, TreeView_GetParent, TreeView_GetRoot, TreeView_GetSelection, TreeView_HitTest, TreeView_InsertItem, TreeView_SelectItem, TreeView_SetImageList, TreeView_SetItem, TreeView_SetItemHeight, V_ARRAY, V_DISPATCH, V_UNKNOWN, V_VT, max};
// ==== end SDK header macros ====
