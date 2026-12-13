//! browseui-rust prelude — the single import surface the translated modules use.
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
#[macro_export] macro_rules! UNIMPLEMENTED { () => { ::win32macros_rust::UNIMPLEMENTED!() }; }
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
pub use atl_rust::connpt::{AtlAdvise, AtlUnadvise, CComDynamicUnkArray};
pub use atl_rust::bstr::CComBSTR;
pub use atl_rust::CComVariant;
pub use atl_rust::shellutils::{HResultFromWin32, ILIsEmpty, ReleaseCComPtrExpectZero, ReleaseCComPtrExpectZeroForce, SHELL_GetAbsolutePidl, SHELL_GetAttributesOf, SHELL_GetAttributesOfAbsolute, SHELL_GetDisplayNameOf, SHILClone, SHILCombine, _ILIsDesktop};
pub use atl_rust::{ShellObjectCreatorInit, ShellObjectCreatorIid};
pub use atl_rust::com::ShellObjectCreator;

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
pub use win32macros_rust::{ALIGN_UP, ARRAYSIZE, ARRAY_SIZE, ARRAY_SIZE_PACKED, ASSERT, C_ASSERT, CopyMemory, DBG_TYPECHECK, DBG_UNREFERENCED_LOCAL_VARIABLE, DECLARE_CONST_UNICODE_STRING, DPRINT1, DWLP_DLGPROC, DWLP_MSGRESULT, DWLP_USER, ERR_ON, FAILED_UNEXPECTEDLY, FD_SET, FD_ZERO, FIELD_OFFSET, FIXME_ON, GET_WHEEL_DELTA_WPARAM, GET_X_LPARAM, GET_Y_LPARAM, GetAValue, GetBValue, GetGValue, GetRValue, HIBYTE, HIWORD, HRESULT_FROM_WIN32, HandleToLong, HandleToUlong, IDE_SET_ADVANCE_PIO_MODE, IDE_SET_DEFAULT_PIO_MODE, IDE_SET_MWDMA_MODE, IDE_SET_SWDMA_MODE, IDE_SET_UDMA_MODE, INVALID_HANDLE_VALUE, IS_INTRESOURCE, InitializeObjectAttributes, IntToPtr, InterlockedCompareExchange, InterlockedCompareExchangePointer, InterlockedDecrement, InterlockedDecrement64, InterlockedExchange, InterlockedExchangePointer, InterlockedIncrement, InterlockedIncrement64, IsContainerPartition, IsEqualGUID, IsFTPartition, IsRecognizedPartition, LANGIDFROMLCID, LOBYTE, LOWORD, LongToHandle, LongToPtr, MAKEINTATOM, MAKEINTRESOURCEA, MAKEINTRESOURCEW, MAKELANGID, MAKELCID, MAKELONG, MAKEWORD, MoveMemory, PAGE_ROUND_UP, PRIMARYLANGID, PtrToInt, PtrToLong, PtrToUint, PtrToUlong, RGB, RGBA, RTL_CONSTANT_STRING, RTL_CONTAINS_FIELD, RTL_FIELD_SIZE, RTL_NUMBER_OF, RTL_NUMBER_OF_FIELD, RTL_SIZEOF_THROUGH_FIELD, RtlCopyMemory, RtlFillMemory, RtlGetProcessHeap, RtlMoveMemory, RtlSecureZeroMemory, RtlZeroMemory, SORTIDFROMLCID, SRB_STATUS, SUBLANGID, SecureZeroMemory, TRACE_ON, UIntToPtr, ULongToHandle, ULongToPtr, UNICODE_NULL, UNIMPLEMENTED_DBGBREAK, UNREACHABLE, UNREFERENCED_PARAMETER, UintToPtr, UlongToHandle, UlongToPtr, WARN_ON, WINE_ERR, WINE_ERR_, WINE_FIXME, WINE_FIXME_, WINE_TRACE, WINE_TRACE_, WINE_UNIMPLEMENTED, WINE_WARN, WINE_WARN_, ZeroMemory, __FUNCTION__, __HRESULT_FROM_WIN32, __debugbreak, __p___argc, __p___argv, __p___wargv, __p__environ, __p__pgmptr, __p__wenviron, __p__wpgmptr, __va_call, __wine_dprintf, __wine_is_debug_on, _byteswap_uint64, _byteswap_ulong, _byteswap_ushort, _copysignf, _countof, acosf, array_len_raw, asinf, atan2f, atanf, ceilf, copysignf, cosf, coshf, debugstr_a, debugstr_an, debugstr_fourcc, debugstr_guid, debugstr_time, debugstr_variant, debugstr_vt, debugstr_w, debugstr_wn, expf, fabsf, floorf, fmax, fmaxf, fmin, fminf, fmodf, heap_alloc, heap_alloc_zero, heap_calloc, heap_free, heap_realloc, iswalnum, iswalpha, iswcntrl, iswdigit, iswgraph, iswlower, iswprint, iswpunct, iswspace, iswupper, iswxdigit, log10f, log2, log2f, logf, lrint, lrintf, powf, rint, rintf, round, roundf, sinf, sinhf, sqrtf, strlenW, tanf, tanhf, tolowerW, wide_bytes, wine_dbgstr_a, wine_dbgstr_fourcc, wine_dbgstr_guid, wine_dbgstr_longlong, wine_dbgstr_point, wine_dbgstr_rect, wine_dbgstr_variant, wine_dbgstr_vt, wine_dbgstr_w, wmemchr};
// <assert.h>-style `assert!`: win32macros_rust's, forwarded so it beats core's prelude `assert!`.
macro_rules! assert {
    ($($t:tt)*) => { ::win32macros_rust::assert!($($t)*) };
}

// The island re-exports the base NT identity: pub use ntdll_sys::nt::*;

// ==== port cppapp: the module's C++ classes (generated -- `rustconv port cppapp`) ====
pub use crate::browseui::cpp_classes::*;
pub use crate::browseui::cpp_classes::{ACLMultiSublist, ACLMultiSublist__delete, ACLMultiSublist__make_0, ACLMultiSublist__new_0, ACLMultiSublist__new_in_0, ACLMultiSublist__zeroed, AC_THREAD, AC_THREAD__delete, AC_THREAD__make_0, AC_THREAD__new_0, AC_THREAD__new_in_0, AC_THREAD__zeroed, BtnIdx_Back, BtnIdx_Copy, BtnIdx_CopyTo, BtnIdx_Cut, BtnIdx_Delete, BtnIdx_Disconnect, BtnIdx_Favorites, BtnIdx_FolderOptions, BtnIdx_Folders, BtnIdx_Forward, BtnIdx_FullScreen, BtnIdx_History, BtnIdx_Home, BtnIdx_MapDrive, BtnIdx_MoveTo, BtnIdx_Paste, BtnIdx_Properties, BtnIdx_Refresh, BtnIdx_Search, BtnIdx_Stop, BtnIdx_Undo, BtnIdx_Up, BtnIdx_Views, CACLCustomMRU, CACLCustomMRU__IACLCustomMRU_VTBL, CACLCustomMRU__IACList_VTBL, CACLCustomMRU__IEnumString_VTBL, CACLCustomMRU__delete, CACLCustomMRU__make_0, CACLCustomMRU__new_0, CACLCustomMRU__new_in_0, CACLCustomMRU__zeroed, CACLHistory, CACLHistory__IEnumString_VTBL, CACLHistory__delete, CACLHistory__make_0, CACLHistory__new_0, CACLHistory__new_in_0, CACLHistory__zeroed, CACLMulti, CACLMulti__IACList_VTBL, CACLMulti__IEnumString_VTBL, CACLMulti__IObjMgr_VTBL, CACLMulti__delete, CACLMulti__make_0, CACLMulti__new_0, CACLMulti__new_in_0, CACLMulti__zeroed, CACListISF, CACListISF__IACList2_VTBL, CACListISF__ICurrentWorkingDirectory_VTBL, CACListISF__IEnumString_VTBL, CACListISF__IPersistFolder_VTBL, CACListISF__IShellService_VTBL, CACListISF__delete, CACListISF__make_0, CACListISF__new_0, CACListISF__new_in_0, CACListISF__zeroed, CACListView, CACListView__CLASS_NAME, CACListView__VTBL_own, CACListView__WND_CLASS, CACListView__delete, CACListView__make_0, CACListView__new_0, CACListView__new_in_0, CACListView__vtbl, CACListView__zeroed, CACScrollBar, CACScrollBar__CLASS_NAME, CACScrollBar__VTBL_own, CACScrollBar__WND_CLASS, CACScrollBar__delete, CACScrollBar__make_0, CACScrollBar__new_0, CACScrollBar__new_in_0, CACScrollBar__vtbl, CACScrollBar__zeroed, CACSizeBox, CACSizeBox__CLASS_NAME, CACSizeBox__VTBL_own, CACSizeBox__WND_CLASS, CACSizeBox__delete, CACSizeBox__make_0, CACSizeBox__new_0, CACSizeBox__new_in_0, CACSizeBox__vtbl, CACSizeBox__zeroed, CAddressBand, CAddressBand__CLASS_NAME, CAddressBand__IAddressBand_VTBL, CAddressBand__IDeskBand_VTBL, CAddressBand__IInputObjectSite_VTBL, CAddressBand__IInputObject_VTBL, CAddressBand__IObjectWithSite_VTBL, CAddressBand__IOleCommandTarget_VTBL, CAddressBand__IPersistStream_VTBL, CAddressBand__IServiceProvider_VTBL, CAddressBand__IWinEventHandler_VTBL, CAddressBand__WND_CLASS, CAddressBand__delete, CAddressBand__make_0, CAddressBand__new_0, CAddressBand__new_in_0, CAddressBand__zeroed, CAddressEditBox, CAddressEditBox__CLASS_NAME, CAddressEditBox__IAddressBand_VTBL, CAddressEditBox__IAddressEditBox_VTBL, CAddressEditBox__IDispatch_VTBL, CAddressEditBox__IOleCommandTarget_VTBL, CAddressEditBox__IPersistStream_VTBL, CAddressEditBox__IShellService_VTBL, CAddressEditBox__IWinEventHandler_VTBL, CAddressEditBox__WND_CLASS, CAddressEditBox__delete, CAddressEditBox__make_0, CAddressEditBox__new_0, CAddressEditBox__new_in_0, CAddressEditBox__zeroed, CAutoComplete, CAutoComplete__CLASS_NAME, CAutoComplete__IAutoComplete2_VTBL, CAutoComplete__IAutoCompleteDropDown_VTBL, CAutoComplete__IEnumString_VTBL, CAutoComplete__VTBL_own, CAutoComplete__WND_CLASS, CAutoComplete__delete, CAutoComplete__make_0, CAutoComplete__new_0, CAutoComplete__new_in_0, CAutoComplete__vtbl, CAutoComplete__zeroed, CBandProxy, CBandProxy__IBandProxy_VTBL, CBandProxy__delete, CBandProxy__make_0, CBandProxy__new_0, CBandProxy__new_in_0, CBandProxy__zeroed, CBarInfo, CBarInfo__delete, CBarInfo__make_0, CBarInfo__new_0, CBarInfo__new_in_0, CBarInfo__zeroed, CBaseBarSite, CBaseBarSite__CLASS_NAME, CBaseBarSite__IBandSite_VTBL, CBaseBarSite__IDeskBarClient_VTBL, CBaseBarSite__IInputObjectSite_VTBL, CBaseBarSite__IInputObject_VTBL, CBaseBarSite__IOleCommandTarget_VTBL, CBaseBarSite__IPersistStream_VTBL, CBaseBarSite__IServiceProvider_VTBL, CBaseBarSite__IWinEventHandler_VTBL, CBaseBarSite__WND_CLASS, CBaseBarSite__delete, CBaseBarSite__make_0, CBaseBarSite__new_0, CBaseBarSite__new_in_0, CBaseBarSite__zeroed, CBrandBand, CBrandBand__CLASS_NAME, CBrandBand__IDeskBand_VTBL, CBrandBand__IDispatch_VTBL, CBrandBand__IInputObject_VTBL, CBrandBand__IObjectWithSite_VTBL, CBrandBand__IOleCommandTarget_VTBL, CBrandBand__IPersistStream_VTBL, CBrandBand__IServiceProvider_VTBL, CBrandBand__IWinEventHandler_VTBL, CBrandBand__WND_CLASS, CBrandBand__delete, CBrandBand__make_0, CBrandBand__new_0, CBrandBand__new_in_0, CBrandBand__zeroed, CCommonBrowser, CCommonBrowser__IBrowserService3_VTBL, CCommonBrowser__IDockingWindowFrame_VTBL, CCommonBrowser__IDockingWindowSite_VTBL, CCommonBrowser__IDropTarget_VTBL, CCommonBrowser__IInputObjectSite_VTBL, CCommonBrowser__IOleCommandTarget_VTBL, CCommonBrowser__IServiceProvider_VTBL, CCommonBrowser__IShellBrowserService_VTBL, CCommonBrowser__IShellBrowser_VTBL, CCommonBrowser__delete, CCommonBrowser__make_0, CCommonBrowser__new_0, CCommonBrowser__new_in_0, CCommonBrowser__zeroed, CContainedWindow, CDockSite, CDockSite__IDockingWindowSite_VTBL, CDockSite__IInputObjectSite_VTBL, CDockSite__IOleCommandTarget_VTBL, CDockSite__IServiceProvider_VTBL, CDockSite__delete, CDockSite__make_0, CDockSite__new_0, CDockSite__new_in_0, CDockSite__zeroed, CGlobalFolderSettings, CGlobalFolderSettings__IGlobalFolderSettings_VTBL, CGlobalFolderSettings__delete, CGlobalFolderSettings__make_0, CGlobalFolderSettings__new_0, CGlobalFolderSettings__new_in_0, CGlobalFolderSettings__zeroed, CInternetToolbar, CInternetToolbar__CLASS_NAME, CInternetToolbar__IBandSite_VTBL, CInternetToolbar__IDispatch_VTBL, CInternetToolbar__IDockingWindow_VTBL, CInternetToolbar__IExplorerToolbar_VTBL, CInternetToolbar__IInputObject_VTBL, CInternetToolbar__IObjectWithSite_VTBL, CInternetToolbar__IOleCommandTarget_VTBL, CInternetToolbar__IPersistStreamInit_VTBL, CInternetToolbar__IServiceProvider_VTBL, CInternetToolbar__IShellChangeNotify_VTBL, CInternetToolbar__IWinEventHandler_VTBL, CInternetToolbar__WND_CLASS, CInternetToolbar__delete, CInternetToolbar__make_0, CInternetToolbar__new_0, CInternetToolbar__new_in_0, CInternetToolbar__zeroed, CListView, CListView__delete, CListView__make_0, CListView__new_0, CListView__new_in_0, CListView__zeroed, CMenuCallback, CMenuCallback__IShellMenuCallback_VTBL, CMenuCallback__delete, CMenuCallback__make_0, CMenuCallback__new_0, CMenuCallback__new_in_0, CMenuCallback__zeroed, CObjectWithSiteBase, CObjectWithSiteBase__IObjectWithSite_VTBL, CObjectWithSiteBase__VTBL_own, CObjectWithSiteBase__delete, CObjectWithSiteBase__make_0, CObjectWithSiteBase__new_0, CObjectWithSiteBase__new_in_0, CObjectWithSiteBase__vtbl, CObjectWithSiteBase__zeroed, CPoint, CPoint__delete, CPoint__make_0, CPoint__make_1, CPoint__make_2, CPoint__make_3, CPoint__make_4, CPoint__new_0, CPoint__new_1, CPoint__new_2, CPoint__new_3, CPoint__new_4, CPoint__new_in_0, CPoint__new_in_1, CPoint__new_in_2, CPoint__new_in_3, CPoint__new_in_4, CPoint__zeroed, CProgressDialog, CProgressDialog__IOleWindow_VTBL, CProgressDialog__IProgressDialog_VTBL, CProgressDialog__delete, CProgressDialog__make_0, CProgressDialog__new_0, CProgressDialog__new_in_0, CProgressDialog__zeroed, CProxyDesktop, CProxyDesktop__CLASS_NAME, CProxyDesktop__VTBL_own, CProxyDesktop__WND_CLASS, CProxyDesktop__delete, CProxyDesktop__make_0, CProxyDesktop__new_0, CProxyDesktop__new_in_0, CProxyDesktop__vtbl, CProxyDesktop__zeroed, CRect, CRect__delete, CRect__make_0, CRect__make_1, CRect__make_2, CRect__make_3, CRect__make_4, CRect__make_5, CRect__new_0, CRect__new_1, CRect__new_2, CRect__new_3, CRect__new_4, CRect__new_5, CRect__new_in_0, CRect__new_in_1, CRect__new_in_2, CRect__new_in_3, CRect__new_in_4, CRect__new_in_5, CRect__zeroed, CRegKey, CRegKey__delete, CRegKey__make_0, CRegKey__make_1, CRegKey__make_2, CRegKey__new_0, CRegKey__new_1, CRegKey__new_2, CRegKey__new_in_0, CRegKey__new_in_1, CRegKey__new_in_2, CRegKey__zeroed, CRegTreeOptions, CRegTreeOptions__IRegTreeOptions_VTBL, CRegTreeOptions__VTBL_b3, CRegTreeOptions____base3___base0_IObjectWithSite_VTBL, CRegTreeOptions__delete, CRegTreeOptions__make_0, CRegTreeOptions__new_0, CRegTreeOptions__new_in_0, CRegTreeOptions__zeroed, CShellBrowser, CShellBrowser__BIHorizontalBaseBar, CShellBrowser__BIInternetToolbar, CShellBrowser__BIVerticalBaseBar, CShellBrowser__CONNMAP, CShellBrowser__IBrowserService2_VTBL, CShellBrowser__IDockingWindowSite_VTBL, CShellBrowser__IDropTarget_VTBL, CShellBrowser__IOleCommandTarget_VTBL, CShellBrowser__IPersistHistory_VTBL, CShellBrowser__IServiceProvider_VTBL, CShellBrowser__IShellBrowserService_VTBL, CShellBrowser__IShellBrowser_VTBL, CShellBrowser__ITravelLogClient_VTBL, CShellBrowser__IWebBrowser2_VTBL, CShellBrowser__VTBL_own, CShellBrowser____base5___base0_IProfferService_VTBL, CShellBrowser__cp14_VTBL, CShellBrowser__cp15_VTBL, CShellBrowser__cpc_VTBL, CShellBrowser__delete, CShellBrowser__make_0, CShellBrowser__new_0, CShellBrowser__new_in_0, CShellBrowser__vtbl, CShellBrowser__zeroed, CShellTaskScheduler, CShellTaskScheduler__IShellTaskScheduler_VTBL, CShellTaskScheduler__delete, CShellTaskScheduler__make_0, CShellTaskScheduler__new_0, CShellTaskScheduler__new_in_0, CShellTaskScheduler__zeroed, CSize, CSize__delete, CSize__make_0, CSize__make_1, CSize__make_2, CSize__make_3, CSize__make_4, CSize__new_0, CSize__new_1, CSize__new_2, CSize__new_3, CSize__new_4, CSize__new_in_0, CSize__new_in_1, CSize__new_in_2, CSize__new_in_3, CSize__new_in_4, CSize__zeroed, CTaskbarList, CTaskbarList__ITaskbarList4_VTBL, CTaskbarList__delete, CTaskbarList__make_0, CTaskbarList__new_0, CTaskbarList__new_in_0, CTaskbarList__zeroed, CToolbarProxy, CToolbarProxy__CLASS_NAME, CToolbarProxy__VTBL_own, CToolbarProxy__WND_CLASS, CToolbarProxy__delete, CToolbarProxy__make_0, CToolbarProxy__new_0, CToolbarProxy__new_in_0, CToolbarProxy__vtbl, CToolbarProxy__zeroed, CToolsBand, CToolsBand__CLASS_NAME, CToolsBand__IDeskBand_VTBL, CToolsBand__IInputObject_VTBL, CToolsBand__IObjectWithSite_VTBL, CToolsBand__IPersistStream_VTBL, CToolsBand__WND_CLASS, CToolsBand__delete, CToolsBand__make_0, CToolsBand__new_0, CToolsBand__new_in_0, CToolsBand__zeroed, CTravelEntry, CTravelEntry__ITravelEntry_VTBL, CTravelEntry__delete, CTravelEntry__make_0, CTravelEntry__new_0, CTravelEntry__new_in_0, CTravelEntry__zeroed, CTravelLog, CTravelLog__ITravelLog_VTBL, CTravelLog__delete, CTravelLog__make_0, CTravelLog__new_0, CTravelLog__new_in_0, CTravelLog__zeroed, CUserAssist, CUserAssist__IUserAssist_VTBL, CUserAssist__delete, CUserAssist__make_0, CUserAssist__new_0, CUserAssist__new_in_0, CUserAssist__zeroed, CWindow, CWindowImplState, CWindow__delete, CWindow__make_0, CWindow__new_0, CWindow__new_in_0, CWindow__rcDefault, CWindow__zeroed, CWndClassInfo, CabinetStateSettings, CabinetStateSettings__delete, CabinetStateSettings__make_0, CabinetStateSettings__new_0, CabinetStateSettings__new_in_0, CabinetStateSettings__zeroed, DEF_FVM, DEF_FWF, HNFBlock, HNFBlock__delete, HNFBlock__make_0, HNFBlock__new_0, HNFBlock__new_in_0, HNFBlock__zeroed, IACLCustomMRU, IACLCustomMRUVtbl, IACList, IACList2, IACList2Vtbl, IACListVtbl, IAddressBand, IAddressBandVtbl, IAddressEditBox, IAddressEditBoxVtbl, IAugmentedShellFolder, IAugmentedShellFolderVtbl, IBandProxy, IBandProxyVtbl, IBandSiteHelper, IBandSiteHelperVtbl, ICurrentWorkingDirectory, ICurrentWorkingDirectoryVtbl, IDeskBarClient, IDeskBarClientVtbl, IDockingWindowSite, IDockingWindowSiteVtbl, IExplorerToolbar, IExplorerToolbarVtbl, IGlobalFolderSettings, IGlobalFolderSettingsVtbl, IInputObject, IInputObjectSite, IInputObjectSiteVtbl, IInputObjectVtbl, IObjMgr, IObjMgrVtbl, IProfferServiceImpl_CShellBrowser, IProfferServiceImpl_CShellBrowser__IProfferService_VTBL, IProfferServiceImpl_CShellBrowser__delete, IProfferServiceImpl_CShellBrowser__make_0, IProfferServiceImpl_CShellBrowser__new_0, IProfferServiceImpl_CShellBrowser__new_in_0, IProfferServiceImpl_CShellBrowser__zeroed, IProgressDialog, IProgressDialogVtbl, IRegTreeOptions, IRegTreeOptionsVtbl, IShellBrowserService, IShellBrowserServiceVtbl, IShellFolderBand, IShellFolderBandVtbl, IShellFolderViewCB, IShellFolderViewCBVtbl, ITBARSTATE, ITBARSTATE__SIG, ITBARSTATE__delete, ITBARSTATE__make_0, ITBARSTATE__new_0, ITBARSTATE__new_in_0, ITBARSTATE__zeroed, IWinEventHandler, IWinEventHandlerVtbl, LOCATION_TYPE, LOCATION_TYPE_LT_DESKTOP, LOCATION_TYPE_LT_DIRECTORY, LOCATION_TYPE_LT_FAVORITES, LOCATION_TYPE_LT_MAX, LOCATION_TYPE_LT_MYCOMPUTER, MenuBandInfo, MenuBandInfo__delete, MenuBandInfo__make_0, MenuBandInfo__new_0, MenuBandInfo__new_in_0, MenuBandInfo__zeroed, ObjectMap, PREFIX_INFO, PREFIX_INFO__delete, PREFIX_INFO__make_0, PREFIX_INFO__new_0, PREFIX_INFO__new_in_0, PREFIX_INFO__zeroed, RANGE, RANGE__delete, RANGE__make_0, RANGE__new_0, RANGE__new_in_0, RANGE__zeroed, REG_GET_DIRECT, SBFOLDERSETTINGS, SBFOLDERSETTINGS__delete, SBFOLDERSETTINGS__make_0, SBFOLDERSETTINGS__new_0, SBFOLDERSETTINGS__new_in_0, SBFOLDERSETTINGS__zeroed, STATEIMAGESPERTYPE, STATE_CHECKOFF, STATE_CHECKON, STATE_GROUP, STATE_RADIOOFF, STATE_RADIOON, ShellSettings, ShellSettings__delete, ShellSettings__make_0, ShellSettings__new_0, ShellSettings__new_in_0, ShellSettings__zeroed, StandardToolbarButtons, StandardToolbarButtons_BtnIdx_Back, StandardToolbarButtons_BtnIdx_Copy, StandardToolbarButtons_BtnIdx_CopyTo, StandardToolbarButtons_BtnIdx_Cut, StandardToolbarButtons_BtnIdx_Delete, StandardToolbarButtons_BtnIdx_Disconnect, StandardToolbarButtons_BtnIdx_Favorites, StandardToolbarButtons_BtnIdx_FolderOptions, StandardToolbarButtons_BtnIdx_Folders, StandardToolbarButtons_BtnIdx_Forward, StandardToolbarButtons_BtnIdx_FullScreen, StandardToolbarButtons_BtnIdx_History, StandardToolbarButtons_BtnIdx_Home, StandardToolbarButtons_BtnIdx_MapDrive, StandardToolbarButtons_BtnIdx_MoveTo, StandardToolbarButtons_BtnIdx_Paste, StandardToolbarButtons_BtnIdx_Properties, StandardToolbarButtons_BtnIdx_Refresh, StandardToolbarButtons_BtnIdx_Search, StandardToolbarButtons_BtnIdx_Stop, StandardToolbarButtons_BtnIdx_Undo, StandardToolbarButtons_BtnIdx_Up, StandardToolbarButtons_BtnIdx_Views, THISMODULE_GUID, TYPE_CHECK, TYPE_GROUP, TYPE_INVALID, TYPE_RADIO, WINSTATE_DESTROYED, _ATL_MSG, _ATL_MSG__make_0, _IDHWNDPAIR, _IDHWNDPAIR__delete, _IDHWNDPAIR__make_0, _IDHWNDPAIR__new_0, _IDHWNDPAIR__new_in_0, _IDHWNDPAIR__zeroed, _U_MENUorID, _U_RECT, _bindgen_ty_1, _bindgen_ty_2, barInfo, barInfo__delete, barInfo__make_0, barInfo__new_0, barInfo__new_in_0, barInfo__zeroed, cpp_alloc, cpp_delete, cpp_delete_array, cpp_free, cpp_new, cpp_new_array, cpp_new_in, cpp_pure_virtual_call, create_params, create_params__delete, create_params__make_0, create_params__new_0, create_params__new_in_0, create_params__zeroed, gCabinetState, gModule, progressMark, progressMark__delete, progressMark__make_0, progressMark__new_0, progressMark__new_in_0, progressMark__zeroed, s_prefixes};
// ==== end port cppapp ====

// ==== port resolve: tree consensus (generated -- re-run `rustconv port resolve`) ====
pub const ACO_AUTOAPPEND: _tagAUTOCOMPLETEOPTIONS = _tagAUTOCOMPLETEOPTIONS_ACO_AUTOAPPEND; // island enum // gen:42faaa6d3e95
pub const ACO_AUTOSUGGEST: _tagAUTOCOMPLETEOPTIONS = _tagAUTOCOMPLETEOPTIONS_ACO_AUTOSUGGEST; // island enum // gen:19a033edfa47
pub const ACO_FILTERPREFIXES: _tagAUTOCOMPLETEOPTIONS = _tagAUTOCOMPLETEOPTIONS_ACO_FILTERPREFIXES; // island enum // gen:69101545190a
pub const ACO_RTLREADING: _tagAUTOCOMPLETEOPTIONS = _tagAUTOCOMPLETEOPTIONS_ACO_RTLREADING; // island enum // gen:6a6a4102ef85
pub const ACO_SEARCH: _tagAUTOCOMPLETEOPTIONS = _tagAUTOCOMPLETEOPTIONS_ACO_SEARCH; // island enum // gen:a74aba6a8d77
pub const ACO_UPDOWNKEYDROPSLIST: _tagAUTOCOMPLETEOPTIONS = _tagAUTOCOMPLETEOPTIONS_ACO_UPDOWNKEYDROPSLIST; // island enum // gen:156a9c737b38
pub const ACO_USETAB: _tagAUTOCOMPLETEOPTIONS = _tagAUTOCOMPLETEOPTIONS_ACO_USETAB; // island enum // gen:a2957875209b
pub const CLSCTX_INPROC_SERVER: DWORD = 0x1; // acppage-rust/src/prelude.rs // gen:b43ac871f918
pub const CLSCTX_LOCAL_SERVER: DWORD = 0x4; // jscript-rust/src/prelude.rs // gen:2046e55f353f
pub const DBID_BANDINFOCHANGED: tagDESKBANDCID = tagDESKBANDCID_DBID_BANDINFOCHANGED; // island enum // gen:9e9f99b86a04
pub const FVM_AUTO: __WIDL_shobjidl_generated_name_00000026 = __WIDL_shobjidl_generated_name_00000026_FVM_AUTO; // island enum // gen:90386838388b
pub const FVM_LAST: __WIDL_shobjidl_generated_name_00000026 = __WIDL_shobjidl_generated_name_00000026_FVM_LAST; // island enum // gen:d13625083b72
pub const FWF_DESKTOP: __WIDL_shobjidl_generated_name_00000025 = __WIDL_shobjidl_generated_name_00000025_FWF_DESKTOP; // island enum // gen:aaa48a6e5af2
pub const FWF_NOCLIENTEDGE: __WIDL_shobjidl_generated_name_00000025 = __WIDL_shobjidl_generated_name_00000025_FWF_NOCLIENTEDGE; // island enum // gen:7c52938c5052
pub const FWF_NOENUMREFRESH: __WIDL_shobjidl_generated_name_00000025 = __WIDL_shobjidl_generated_name_00000025_FWF_NOENUMREFRESH; // island enum // gen:0e6e0cf117e4
pub const FWF_NOSCROLL: __WIDL_shobjidl_generated_name_00000025 = __WIDL_shobjidl_generated_name_00000025_FWF_NOSCROLL; // island enum // gen:3f2456157272
pub const FWF_NOSUBFOLDERS: __WIDL_shobjidl_generated_name_00000025 = __WIDL_shobjidl_generated_name_00000025_FWF_NOSUBFOLDERS; // island enum // gen:6b3114353b01
pub const FWF_NOVISIBLE: __WIDL_shobjidl_generated_name_00000025 = __WIDL_shobjidl_generated_name_00000025_FWF_NOVISIBLE; // island enum // gen:0e84d322290e
pub const FWF_OWNERDATA: __WIDL_shobjidl_generated_name_00000025 = __WIDL_shobjidl_generated_name_00000025_FWF_OWNERDATA; // island enum // gen:ad5d24080d7d
pub const FWF_TRANSPARENT: __WIDL_shobjidl_generated_name_00000025 = __WIDL_shobjidl_generated_name_00000025_FWF_TRANSPARENT; // island enum // gen:c8ce4c093180
pub const HLNF_NAVIGATINGBACK: __WIDL_hlink_generated_name_0000001D = __WIDL_hlink_generated_name_0000001D_HLNF_NAVIGATINGBACK; // island enum // gen:57130e0cbdc4
pub const HLNF_NAVIGATINGFORWARD: __WIDL_hlink_generated_name_0000001D = __WIDL_hlink_generated_name_0000001D_HLNF_NAVIGATINGFORWARD; // island enum // gen:ef973776f702
pub const LVM_INSERTCOLUMN: i32 = 0x1061; // mmc_new-rust/src/prelude.rs // gen:9da41d667499
pub const L_MAX_URL_LENGTH: u32 = 0x824; // comctl32-rust/src/prelude.rs // gen:fc915eba979e
pub const NM_CLICK: u32 = 0xFFFFFFFE; // acppage-rust/src/prelude.rs // gen:79a739747a03
pub const OLECMDEXECOPT_DODEFAULT: OLECMDEXECOPT = OLECMDEXECOPT_OLECMDEXECOPT_DODEFAULT; // island enum // gen:34da31c4ee95
pub const OLECMDEXECOPT_DONTPROMPTUSER: OLECMDEXECOPT = OLECMDEXECOPT_OLECMDEXECOPT_DONTPROMPTUSER; // island enum // gen:58e4cf115d24
pub const OLECMDF_ENABLED: OLECMDF = OLECMDF_OLECMDF_ENABLED; // island enum // gen:3142cd443edc
pub const OLECMDF_LATCHED: OLECMDF = OLECMDF_OLECMDF_LATCHED; // island enum // gen:dbdfaf0f81cc
pub const OLECMDF_SUPPORTED: OLECMDF = OLECMDF_OLECMDF_SUPPORTED; // island enum // gen:c87df49d9a4a
pub const REST_NOSAVESET: RESTRICTIONS = RESTRICTIONS_REST_NOSAVESET; // island enum // gen:daf9caa4db3d
pub const SHCONTF_FOLDERS: tagSHCONTF = tagSHCONTF_SHCONTF_FOLDERS; // island enum // gen:cad2c4590e93
pub const SHCONTF_INCLUDEHIDDEN: tagSHCONTF = tagSHCONTF_SHCONTF_INCLUDEHIDDEN; // island enum // gen:f84c6ad741d0
pub const SHCONTF_INIT_ON_FIRST_NEXT: tagSHCONTF = tagSHCONTF_SHCONTF_INIT_ON_FIRST_NEXT; // island enum // gen:f826749f5651
pub const SHCONTF_NONFOLDERS: tagSHCONTF = tagSHCONTF_SHCONTF_NONFOLDERS; // island enum // gen:170bd62639f1
pub const SHGDN_FORADDRESSBAR: tagSHGDN = tagSHGDN_SHGDN_FORADDRESSBAR; // island enum // gen:bcc04c8a99c3
pub const SHGDN_FORPARSING: tagSHGDN = tagSHGDN_SHGDN_FORPARSING; // island enum // gen:adc87fec1855
pub const SHGDN_INFOLDER: tagSHGDN = tagSHGDN_SHGDN_INFOLDER; // island enum // gen:91165c2140db
pub const SHGDN_NORMAL: tagSHGDN = tagSHGDN_SHGDN_NORMAL; // island enum // gen:a5dd771df8cc
pub const SHKEY_Key_Explorer: _shellkey_flags = _shellkey_flags_SHKEY_Key_Explorer; // island enum // gen:8111965655d4
pub const SVGIO_BACKGROUND: __WIDL_shobjidl_generated_name_00000028 = __WIDL_shobjidl_generated_name_00000028_SVGIO_BACKGROUND; // island enum // gen:36d29c85c9ef
pub const SVUIA_ACTIVATE_FOCUS: __WIDL_shobjidl_generated_name_00000029 = __WIDL_shobjidl_generated_name_00000029_SVUIA_ACTIVATE_FOCUS; // island enum // gen:2353e796ff3f
pub const SVUIA_ACTIVATE_NOFOCUS: __WIDL_shobjidl_generated_name_00000029 = __WIDL_shobjidl_generated_name_00000029_SVUIA_ACTIVATE_NOFOCUS; // island enum // gen:d7356ced7b4e
pub const SVUIA_DEACTIVATE: __WIDL_shobjidl_generated_name_00000029 = __WIDL_shobjidl_generated_name_00000029_SVUIA_DEACTIVATE; // island enum // gen:1ff04a6ad9cc
pub const SWC_3RDPARTY: ShellWindowTypeConstants = ShellWindowTypeConstants_SWC_3RDPARTY; // island enum // gen:94e0e55874c7
pub const TBN_GETINFOTIP: u32 = 0xFFFFFD31; // mmc_new-rust/src/prelude.rs // gen:bd9e71d796f7
pub const UINT_MAX: u32 = 4294967295; // comctl32-rust/src/prelude.rs // gen:1b06153cd4a1
pub const ULONG_MAX: u32 = 4294967295; // calc-rust/src/prelude.rs // gen:a0a19a93bced
pub const VT_ARRAY: VARTYPE = 0x2000; // activeds-rust/src/prelude.rs // gen:a9097ddff745
pub const VT_BOOL: u16 = 11; // dxdiagn-rust/src/prelude.rs // gen:b5d0ef18b72a
pub const VT_BSTR: DWORD = 8; // activeds-rust/src/prelude.rs // gen:5b9db3dfe459
pub const VT_BYREF: u16 = 16384; // dbghelp-rust/src/prelude.rs // gen:edb619f1dd3f
pub const VT_DISPATCH: u16 = 9; // hnetcfg-rust/src/prelude.rs // gen:f32249adbf90
pub const VT_I4: DWORD = 3; // ctfmon-rust/src/prelude.rs // gen:319314283630
pub const VT_INT_PTR: u16 = 37; // oleaut32-rust/src/consts.rs // gen:cc8fdbd7d3f3
pub const VT_UI1: i32 = 0x11; // dbghelp-rust/src/prelude.rs // gen:9cfc40fd7330
pub const VT_UNKNOWN: u16 = 13; // mf-rust/src/prelude.rs // gen:e39bfb010e19
pub const VT_VARIANT: u16 = 12; // activeds-rust/src/prelude.rs // gen:3d19dd1e00fe
pub const WALK_TREE_DEFAULT: tagWALK_TREE_CMD = tagWALK_TREE_CMD_WALK_TREE_DEFAULT; // island enum // gen:316081fd9b5f
pub const WALK_TREE_DESTROY: tagWALK_TREE_CMD = tagWALK_TREE_CMD_WALK_TREE_DESTROY; // island enum // gen:0a3284ef4d8e
pub const WALK_TREE_REFRESH: tagWALK_TREE_CMD = tagWALK_TREE_CMD_WALK_TREE_REFRESH; // island enum // gen:06ed798c074e
pub const WALK_TREE_SAVE: tagWALK_TREE_CMD = tagWALK_TREE_CMD_WALK_TREE_SAVE; // island enum // gen:eafd91df7d5f
extern "C" {
    pub fn __wine_dbg_get_channel_flags(channel: *mut __wine_debug_channel) -> ::core::ffi::c_uchar; // winegdi-rust/src/types_i386.rs // gen:87d449b869a7
    pub fn _beginthreadex( security: *mut c_void, stack_size: u32, start_address: Option<unsafe extern "system" fn(*mut c_void) -> u32>, arglist: *mut c_void, initflag: u32, thrdaddr: *mut u32, ) -> usize; // devmgr-rust/src/prelude.rs // gen:c894ed2ed676
    pub fn _snwprintf(buf: *mut u16, count: usize, format: *const u16, ...) -> c_int; // browser-rust/src/prelude.rs // gen:209f4d1c4b82
    pub fn bsearch( key: *const c_void, base: *const c_void, nmemb: usize, size: usize, compar: Option<unsafe extern "C" fn(*const c_void, *const c_void) -> i32>, ) -> *mut c_void; // evr-rust/src/prelude.rs // gen:e735ea7b3337
    pub fn ros_dbg_log( cls: ::core::ffi::c_uint, ch: *mut __wine_debug_channel, file: *const ::core::ffi::c_char, func: *const ::core::ffi::c_char, line: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ... ) -> ::core::ffi::c_int; // winegdi-rust/src/types_i386.rs // gen:3291f684b033
    pub fn wcscpy(dst: *mut u16, src: *const u16) -> *mut u16; // activeds-rust/src/prelude.rs // gen:13391f57321c
    pub fn wcsncpy(d: *mut u16, s: *const u16, n: usize) -> *mut u16; // charmap-rust/src/prelude.rs // gen:6d9b5405546b
    pub static GUID_NULL: IID; // evr-rust/src/types_amd64.rs // gen:baf72c332eee
    pub static IID_IEnumString: GUID; // aclui-rust/src/types_amd64.rs // gen:5ecd66dfd34c
    pub static IID_IUnknown: GUID; // activeds-rust/src/types_amd64.rs // gen:7807f87374e0
}
extern "system" {
    pub fn CloseHandle(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:4a43278b42fd
    pub fn CreateEventW( arg1: LPSECURITY_ATTRIBUTES, bManualReset: BOOL, bInitialState: BOOL, lpName: LPCWSTR, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:f162982b6326
    pub fn CreateStreamOnHGlobal( hGlobal: HGLOBAL, fDeleteOnRelease: BOOL, ppstm: *mut LPSTREAM, ) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:d826b33f324f
    pub fn CreateThread( arg1: LPSECURITY_ATTRIBUTES, arg2: DWORD, arg3: LPTHREAD_START_ROUTINE, arg4: PVOID, arg5: DWORD, arg6: PDWORD, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:29214eec4ab3
    pub fn DeleteCriticalSection(arg1: PCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:7893eb6ab4e4
    pub fn DisableThreadLibraryCalls(arg1: HMODULE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:111127023c7f
    pub fn EnterCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:b4d73724c7aa
    pub fn ExpandEnvironmentStringsW(arg1: LPCWSTR, arg2: LPWSTR, arg3: DWORD) -> DWORD; // aclui-rust/src/types_i386.rs // gen:5d86047a10cc
    pub fn GetCommandLineW() -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:127f73cc1f5f
    pub fn GetCurrentProcessId() -> DWORD; // aclui-rust/src/types_i386.rs // gen:5381fab34a2f
    pub fn GetCurrentThreadId() -> DWORD; // aclui-rust/src/types_i386.rs // gen:b82f9257e472
    pub fn GetFullPathNameW(arg1: LPCWSTR, arg2: DWORD, arg3: LPWSTR, arg4: *mut LPWSTR) -> DWORD; // aclui-rust/src/types_i386.rs // gen:496f60eb8c23
    pub fn GetHGlobalFromStream(pstm: LPSTREAM, phglobal: *mut HGLOBAL) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:d85eafa29221
    pub fn GetLastError() -> DWORD; // aclui-rust/src/types_i386.rs // gen:50e246193424
    pub fn GetModuleHandleW(arg1: LPCWSTR) -> HMODULE; // aclui-rust/src/types_i386.rs // gen:be8cca7cb13f
    pub fn GetProcAddress(arg1: HINSTANCE, arg2: LPCSTR) -> FARPROC; // aclui-rust/src/types_i386.rs // gen:2f213353c565
    pub fn GetProcessHeap() -> HANDLE; // aclui-rust/src/types_i386.rs // gen:8b50fa1e44f3
    pub fn GetThreadLocale() -> LCID; // desk-rust/src/types_i386.rs // gen:e54bf57bfcbf
    pub fn GetTickCount() -> DWORD; // aclui-rust/src/types_i386.rs // gen:f624a448a1f6
    pub fn GetVersion() -> DWORD; // aclui-rust/src/types_i386.rs // gen:4652a0b3e9c8
    pub fn GetWindowThreadProcessId(hWnd: HWND, lpdwProcessId: PDWORD) -> DWORD; // aclui-rust/src/types_i386.rs // gen:6e6ec69d00ea
    pub fn GetWindowsDirectoryW(arg1: LPWSTR, arg2: UINT) -> UINT; // aclui-rust/src/types_i386.rs // gen:6b988ffe950e
    pub fn GlobalFree(arg1: HGLOBAL) -> HGLOBAL; // aclui-rust/src/types_i386.rs // gen:02a360224daf
    pub fn HeapAlloc(arg1: HANDLE, arg2: DWORD, arg3: SIZE_T) -> PVOID; // aclui-rust/src/types_i386.rs // gen:3aaa7317691b
    pub fn HeapFree(arg1: HANDLE, arg2: DWORD, arg3: PVOID) -> BOOL; // aclui-rust/src/types_i386.rs // gen:cd40b76d9b6b
    pub fn InitializeCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:4cc9a88dd118
    pub fn LeaveCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:d32c25758174
    pub fn LoadLibraryW(arg1: LPCWSTR) -> HINSTANCE; // aclui-rust/src/types_i386.rs // gen:5bdbdeebfcb7
    pub fn LocalAlloc(arg1: UINT, arg2: SIZE_T) -> HLOCAL; // aclui-rust/src/types_i386.rs // gen:68642d9620a9
    pub fn LocalFree(arg1: HLOCAL) -> HLOCAL; // aclui-rust/src/types_i386.rs // gen:7fcc067b765c
    pub fn OleFlushClipboard() -> HRESULT; // aclui-rust/src/types_i386.rs // gen:5fa014d55e7f
    pub fn OleInitialize(pvReserved: LPVOID) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:9dacd1b074bc
    pub fn OleUninitialize(); // aclui-rust/src/types_i386.rs // gen:417889f6b1eb
    pub fn SetEvent(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:198f85e2baee
    pub fn WaitForSingleObject(hHandle: HANDLE, dwMilliseconds: DWORD) -> DWORD; // aclui-rust/src/types_i386.rs // gen:0d4f240a125e
    pub fn lstrcmpiW(arg1: LPCWSTR, arg2: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:f3454dea79d1
    pub fn lstrlenW(arg1: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:244f3df56f54
}
// ==== end port resolve ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfExW, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, RtlUnicodeStringPrintf, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbLengthW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfExW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCbLengthW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};
pub use conutils_h::{AnsiText, Binary, CON_STREAM, CON_STREAM_MODE, CON_WRITE_FUNC, ConInitStdStreams, ConInitStdStreamsAndMode, ConMsgPrintf, ConMsgPuts, ConPrintf, ConPrintfV, ConPuts, ConResMsgPrintf, ConResMsgPrintfEx, ConResPrintf, ConResPrintfEx, ConResPrintfV, ConResPuts, ConResPutsEx, ConSetThreadUILanguage, ConStdStreamsSetCacheCodePage, ConStreamGetOSHandle, ConStreamInit, ConStreamInitEx, ConStreamSetCacheCodePage, ConStreamSetMode, ConStreamSetOSHandle, ConStreamWrite, ConWrite, INVALID_CP, K32LoadStringW, PCON_STREAM, StdErr, StdIn, StdOut, UTF16Text, UTF8Text, WideText, csStdErr, csStdIn, csStdOut};

// ==== port facts: constants evaluated by clang from the C headers (generated -- `rustconv port resolve`) ====
pub const BUFFER_SIZE: i32 = 0x100; // clang, CProgressDialog.cpp
pub const BWM_ONDISPLAYCHANGEDELAYED: i32 = 0x8000; // clang, shellbrowser.cpp
pub const CANCEL_MSG_LINE: i32 = 2; // clang, CProgressDialog.cpp
pub const CBEM_SETITEM: i32 = 0x40C; // clang, addresseditbox.cpp
pub const CBEN_ENDEDIT: u32 = 0xFFFFFCDA; // clang, addresseditbox.cpp
pub const CURRENT_VERSION: u32 = 4; // clang, globalfoldersettings.cpp
pub const CX_LIST: i32 = 0x75D0; // clang, CAutoComplete.cpp
pub const CY_ITEM: i32 = 0x12; // clang, CAutoComplete.cpp
pub const CY_LIST: i32 = 0x120; // clang, CAutoComplete.cpp
pub const ID_3SECONDS: i32 = 0x65; // clang, CProgressDialog.cpp
pub const ITF_FIXEDSIZE: u32 = 0x10; // clang, internettoolbar.cpp
pub const ITF_GRIPPERALWAYS: u32 = 8; // clang, internettoolbar.cpp
pub const ITF_NOGRIPPER: u32 = 1; // clang, internettoolbar.cpp
pub const ITF_NOTITLE: u32 = 2; // clang, internettoolbar.cpp
pub const MAXVALUEDATA: i32 = 0x64; // clang, regtreeoptions.cpp
pub const MAX_ITEM_COUNT: i32 = 0x3E8; // clang, CAutoComplete.cpp
pub const NM_CUSTOMDRAW: u32 = 0xFFFFFFF4; // clang, basebarsite.cpp
pub const NM_DBLCLK: u32 = 0xFFFFFFFD; // clang, CAutoComplete.cpp
pub const NM_HOVER: u32 = 0xFFFFFFF3; // clang, CAutoComplete.cpp
pub const RB_GETBANDINFO: i32 = 0x41C; // clang, basebarsite.cpp
pub const TB_INSERTBUTTON: i32 = 0x443; // clang, basebarsite.cpp
pub const TWM_GETTASKSWITCH: i32 = 0x4EC; // clang, CTaskbarList.cpp
pub const UPDATE_LINE1: i32 = 4; // clang, CProgressDialog.cpp
pub const UPDATE_LINE2: i32 = 8; // clang, CProgressDialog.cpp
pub const UPDATE_LINE3: i32 = 0x10; // clang, CProgressDialog.cpp
pub const UPDATE_PROGRESS: i32 = 1; // clang, CProgressDialog.cpp
pub const UPDATE_TITLE: i32 = 2; // clang, CProgressDialog.cpp
pub const WATCH_INTERVAL: i32 = 0x12C; // clang, CAutoComplete.cpp
pub const WATCH_TIMER_ID: u32 = 0xFEEDBEEF; // clang, CAutoComplete.cpp
pub const WM_DLG_DESTROY: i32 = 0x8002; // clang, CProgressDialog.cpp
pub const WM_DLG_UPDATE: i32 = 0x8001; // clang, CProgressDialog.cpp
// ==== end port facts ====

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// ==== end port local types ====

// ==== port externs: C functions declared outside the island -- c2rust signature, clang calling convention (generated -- `rustconv port resolve`) ====
extern "C" {
    pub fn wcslen(s: *const u16) -> usize; // access-rust/src/prelude.rs
    pub fn wnsprintfW(arg1: LPWSTR, cchDest: INT, arg2: LPCWSTR, ...) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs
}
extern "system" {
    pub fn CreateFontIndirectW(arg1: *const LOGFONTW) -> HFONT; // aclui-rust/src/types_i386.rs
    pub fn CreateWindowExW( dwExStyle: DWORD, lpClassName: LPCWSTR, lpWindowName: LPCWSTR, dwStyle: DWORD, X: ::core::ffi::c_int, Y: ::core::ffi::c_int, nWidth: ::core::ffi::c_int, nHeight: ::core::ffi::c_int, hWndParent: HWND, hMenu: HMENU, hInstance: HINSTANCE, lpParam: LPVOID, ) -> HWND; // aclui-rust/src/types_i386.rs
    pub fn DispatchMessageW(arg1: *const MSG) -> LRESULT; // aclui-rust/src/types_i386.rs
    pub fn DrawTextW( hdc: HDC, lpchText: LPCWSTR, cchText: ::core::ffi::c_int, lprc: LPRECT, format: UINT, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs
    pub fn ExtTextOutW( hdc: HDC, x: ::core::ffi::c_int, y: ::core::ffi::c_int, options: UINT, lprect: *const RECT, lpString: LPCWSTR, c: UINT, lpDx: *const INT, ) -> BOOL; // aclui-rust/src/types_i386.rs
    pub fn FindWindowW(arg1: LPCWSTR, arg2: LPCWSTR) -> HWND; // aclui-rust/src/types_i386.rs
    pub fn GetMenuItemInfoW(arg1: HMENU, arg2: UINT, arg3: BOOL, arg4: LPMENUITEMINFOW) -> BOOL; // aclui-rust/src/types_i386.rs
    pub fn GetMessageW(arg1: LPMSG, arg2: HWND, arg3: UINT, arg4: UINT) -> BOOL; // aclui-rust/src/types_i386.rs
    pub fn GetMonitorInfoW(arg1: HMONITOR, arg2: LPMONITORINFO) -> BOOL; // aclui-rust/src/types_i386.rs
    pub fn GetWindowLongW(arg1: HWND, arg2: ::core::ffi::c_int) -> LONG; // aclui-rust/src/types_i386.rs
    pub fn GetWindowTextLengthW(arg1: HWND) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs
    pub fn GetWindowTextW( hWnd: HWND, lpString: LPWSTR, nMaxCount: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs
    pub fn ILCreateFromPathW(arg1: PCWSTR) -> PIDLIST_ABSOLUTE; // desk-rust/src/types_i386.rs
    pub fn InsertMenuItemW(arg1: HMENU, arg2: UINT, arg3: BOOL, arg4: LPCMENUITEMINFOW) -> BOOL; // aclui-rust/src/types_i386.rs
    pub fn InsertMenuW(arg1: HMENU, arg2: UINT, arg3: UINT, arg4: UINT_PTR, arg5: LPCWSTR) -> BOOL; // aclui-rust/src/types_i386.rs
    pub fn LoadBitmapW(arg1: HINSTANCE, arg2: LPCWSTR) -> HBITMAP; // aclui-rust/src/types_i386.rs
    pub fn LoadCursorW(arg1: HINSTANCE, arg2: LPCWSTR) -> HCURSOR; // aclui-rust/src/types_i386.rs
    pub fn LoadIconW(hInstance: HINSTANCE, lpIconName: LPCWSTR) -> HICON; // aclui-rust/src/types_i386.rs
    pub fn LoadImageW( hInst: HINSTANCE, name: LPCWSTR, type_: UINT, cx: ::core::ffi::c_int, cy: ::core::ffi::c_int, fuLoad: UINT, ) -> HANDLE; // aclui-rust/src/types_i386.rs
    pub fn LoadMenuW(arg1: HINSTANCE, arg2: LPCWSTR) -> HMENU; // aclui-rust/src/types_i386.rs
    pub fn OutputDebugStringW(arg1: LPCWSTR); // aclui-rust/src/types_i386.rs
    pub fn PathAddBackslashW(arg1: LPWSTR) -> LPWSTR; // desk-rust/src/types_i386.rs
    pub fn PostMessageW(arg1: HWND, arg2: UINT, arg3: WPARAM, arg4: LPARAM) -> BOOL; // aclui-rust/src/types_i386.rs
    pub fn PropertySheetW(arg1: LPCPROPSHEETHEADERW) -> INT_PTR; // aclui-rust/src/types_i386.rs
    pub fn RegCreateKeyExW( hKey: HKEY, lpSubKey: LPCWSTR, Reserved: DWORD, lpClass: LPWSTR, dwOptions: DWORD, samDesired: REGSAM, lpSecurityAttributes: LPSECURITY_ATTRIBUTES, phkResult: PHKEY, lpdwDisposition: PDWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs
    pub fn RegQueryValueExW( hKey: HKEY, lpValueName: LPCWSTR, lpReserved: LPDWORD, lpType: LPDWORD, lpData: LPBYTE, lpcbData: LPDWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs
    pub fn RegSetValueExW( hKey: HKEY, lpValueName: LPCWSTR, Reserved: DWORD, dwType: DWORD, lpData: *const BYTE, cbData: DWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs
    pub fn SHGetValueW( arg1: HKEY, arg2: LPCWSTR, arg3: LPCWSTR, arg4: LPDWORD, arg5: LPVOID, pcbData: LPDWORD, ) -> DWORD; // desk-rust/src/types_i386.rs
    pub fn SendMessageW(arg1: HWND, arg2: UINT, arg3: WPARAM, arg4: LPARAM) -> LRESULT; // aclui-rust/src/types_i386.rs
    pub fn SetMenuItemInfoW(arg1: HMENU, arg2: UINT, arg3: BOOL, arg4: LPCMENUITEMINFOW) -> BOOL; // aclui-rust/src/types_i386.rs
    pub fn SetWindowLongW(arg1: HWND, arg2: ::core::ffi::c_int, arg3: LONG) -> LONG; // aclui-rust/src/types_i386.rs
    pub fn SetWindowTextW(arg1: HWND, arg2: LPCWSTR) -> BOOL; // aclui-rust/src/types_i386.rs
    pub fn SetWindowsHookExW( arg1: ::core::ffi::c_int, arg2: HOOKPROC, arg3: HINSTANCE, arg4: DWORD, ) -> HHOOK; // aclui-rust/src/types_i386.rs
    pub fn ShellAboutW( hWnd: HWND, szApp: LPCWSTR, szOtherStuff: LPCWSTR, hIcon: HICON, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs
    pub fn SystemParametersInfoW( uiAction: UINT, uiParam: UINT, pvParam: PVOID, fWinIni: UINT, ) -> BOOL; // aclui-rust/src/types_i386.rs
}
pub use crate::types::IID_IDeskBand as CGID_DeskBand; // sdk alias
pub use crate::types::IID_IExplorerToolbar as CGID_IExplorerToolbar; // sdk alias
pub use crate::types::CLSID_InternetButtons as CGID_InternetButtons; // sdk alias
pub use crate::types::CLSID_MenuBand as CGID_MenuBand; // sdk alias
pub use crate::prelude::CreateFontIndirectW as CreateFontIndirect; // sdk alias
pub use crate::prelude::CreateWindowExW as CreateWindowEx; // sdk alias
pub use crate::prelude::DispatchMessageW as DispatchMessage; // sdk alias
pub use crate::prelude::DrawTextW as DrawText; // sdk alias
pub use crate::prelude::ExtTextOutW as ExtTextOut; // sdk alias
pub use win32macros_rust::WINE_FIXME as FIXME; // sdk alias
pub use crate::prelude::FindWindowW as FindWindow; // sdk alias
pub use crate::prelude::GetMenuItemInfoW as GetMenuItemInfo; // sdk alias
pub use crate::prelude::GetMessageW as GetMessage; // sdk alias
pub use crate::prelude::GetModuleHandleW as GetModuleHandle; // sdk alias
pub use crate::prelude::GetMonitorInfoW as GetMonitorInfo; // sdk alias
pub use crate::prelude::GetWindowLongW as GetWindowLong; // sdk alias
pub use crate::prelude::GetWindowTextW as GetWindowText; // sdk alias
pub use crate::prelude::GetWindowTextLengthW as GetWindowTextLength; // sdk alias
pub use crate::types::IID_IShellLinkW as IID_IShellLink; // sdk alias
pub use crate::prelude::ILCreateFromPathW as ILCreateFromPath; // sdk alias
pub use crate::prelude::InsertMenuW as InsertMenu; // sdk alias
pub use crate::prelude::InsertMenuItemW as InsertMenuItem; // sdk alias
pub use crate::prelude::LoadBitmapW as LoadBitmap; // sdk alias
pub use crate::prelude::LoadCursorW as LoadCursor; // sdk alias
pub use crate::prelude::LoadIconW as LoadIcon; // sdk alias
pub use crate::prelude::LoadImageW as LoadImage; // sdk alias
pub use crate::prelude::LoadLibraryW as LoadLibrary; // sdk alias
pub use crate::prelude::LoadMenuW as LoadMenu; // sdk alias
pub use crate::prelude::OutputDebugStringW as OutputDebugString; // sdk alias
pub use crate::prelude::PathAddBackslashW as PathAddBackslash; // sdk alias
pub use crate::prelude::PostMessageW as PostMessage; // sdk alias
pub use crate::prelude::PropertySheetW as PropertySheet; // sdk alias
pub use crate::prelude::RegCreateKeyExW as RegCreateKeyEx; // sdk alias
pub use crate::prelude::RegQueryValueExW as RegQueryValueEx; // sdk alias
pub use crate::prelude::RegSetValueExW as RegSetValueEx; // sdk alias
pub use crate::prelude::SHGetValueW as SHGetValue; // sdk alias
pub use crate::types::IID_IExplorerToolbar as SID_IExplorerToolbar; // sdk alias
pub use crate::types::IID_ITargetFrame2 as SID_ITargetFrame2; // sdk alias
pub use crate::types::IID_IWebBrowserApp as SID_IWebBrowserApp; // sdk alias
pub use crate::types::IID_IShellBrowser as SID_SShellBrowser; // sdk alias
pub use crate::prelude::SendMessageW as SendMessage; // sdk alias
pub use crate::prelude::SetMenuItemInfoW as SetMenuItemInfo; // sdk alias
pub use crate::prelude::SetWindowLongW as SetWindowLong; // sdk alias
pub use crate::prelude::SetWindowTextW as SetWindowText; // sdk alias
pub use crate::prelude::SetWindowsHookExW as SetWindowsHookEx; // sdk alias
pub use crate::prelude::ShellAboutW as ShellAbout; // sdk alias
pub use crate::prelude::SystemParametersInfoW as SystemParametersInfo; // sdk alias
pub use win32macros_rust::WINE_TRACE as TRACE; // sdk alias
pub use win32macros_rust::WINE_WARN as WARN; // sdk alias
pub use crate::prelude::wcslen as _tcslen; // sdk alias
pub use crate::prelude::lstrcmpiW as lstrcmpi; // sdk alias
pub use crate::prelude::wnsprintfW as wnsprintf; // sdk alias
// ==== end port externs ====

// ==== port resolve: wine debug channels (generated) ====
pub static mut __wine_dbch_browseui: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x62\x72\x6f\x77\x73\x65\x75\x69\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch___default: *mut __wine_debug_channel =
    unsafe { &raw mut __wine_dbch_browseui };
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
pub type MENUITEMINFO = MENUITEMINFOW;
pub type WNDCLASSEX = WNDCLASSEXW;
// ==== end UNICODE TCHAR family ====

// ==== port macros: SDK header macros, lowered from the preprocessor's own expansion (generated -- re-run `rustconv port macros`) ====
#[macro_export] macro_rules! Animate_OpenEx { ($p0:expr, $p1:expr, $p2:expr $(,)?) => { ((SendMessageW((($p0) as _), (((1024 + 103)) as _), (($p1) as WPARAM), (($p2) as LPARAM))) as BOOL) }; } // gen:67987d9a4280
#[macro_export] macro_rules! CreateWindowW { ($p0:expr, $p1:expr, $p2:expr, $p3:expr, $p4:expr, $p5:expr, $p6:expr, $p7:expr, $p8:expr, $p9:expr, $p10:expr $(,)?) => { CreateWindowExW(((0) as _), (($p0) as _), (($p1) as _), (($p2) as _), (($p3) as _), (($p4) as _), (($p5) as _), (($p6) as _), (($p7) as _), (($p8) as _), (($p9) as _), (($p10) as _)) }; } // gen:b7f7e1f8fe7d
#[macro_export] macro_rules! DSA_AppendItem { ($p0:expr, $p1:expr $(,)?) => { DSA_InsertItem((($p0) as _), ((0x7fffffff) as _), ((($p1) as *const _) as _)) }; } // gen:8792a437505f
#[macro_export] macro_rules! DSA_GetItemCount { ($p0:expr $(,)?) => { (*(($p0) as *mut c_int)) }; } // gen:b9aa64d1c68d
#[macro_export] macro_rules! GET_APPCOMMAND_LPARAM { ($p0:expr $(,)?) => { ((((((((((($p0) as DWORD_PTR) >> 16) & 0xffff)) as WORD)) as c_int) & (!0xf000))) as SHORT) }; } // gen:c3e15f52c719
#[macro_export] macro_rules! ImageList_AddIcon { ($p0:expr, $p1:expr $(,)?) => { ImageList_ReplaceIcon((($p0) as _), (((-(1 as c_int))) as _), (($p1) as _)) }; } // gen:7a52bda87b04
#[macro_export] macro_rules! IsEqualCLSID { ($p0:expr, $p1:expr $(,)?) => { IsEqualGUID!(($p0), ($p1)) }; } // gen:f10ccd847589
#[macro_export] macro_rules! IsEqualIID { ($p0:expr, $p1:expr $(,)?) => { IsEqualGUID!(($p0), ($p1)) }; } // gen:57475db97dfd
#[macro_export] macro_rules! MAKEINTRESOURCE { ($p0:expr $(,)?) => { ((((((((($p0) as DWORD_PTR) & 0xffff)) as WORD)) as ULONG_PTR)) as LPWSTR) }; } // gen:971027e46ae0
#[macro_export] macro_rules! MAKELPARAM { ($p0:expr, $p1:expr $(,)?) => { (((((((((((((($p0) as DWORD_PTR) & 0xffff)) as WORD)) as DWORD) | (((((((($p1) as DWORD_PTR) & 0xffff)) as WORD)) as DWORD) << 16))) as LONG)) as DWORD)) as LPARAM) }; } // gen:b08956c0c0dd
#[macro_export] macro_rules! TreeView_EnsureVisible { ($p0:expr, $p1:expr $(,)?) => { ((SendMessageW((($p0) as _), (((0x1100 + 20)) as _), ((0) as _), (($p1) as LPARAM))) as BOOL) }; } // gen:829cb2af887d
#[macro_export] macro_rules! TreeView_Expand { ($p0:expr, $p1:expr, $p2:expr $(,)?) => { ((SendMessageW((($p0) as _), (((0x1100 + 2)) as _), (($p2) as WPARAM), (($p1) as LPARAM))) as BOOL) }; } // gen:7702999bdfa0
#[macro_export] macro_rules! TreeView_GetChild { ($p0:expr, $p1:expr $(,)?) => { ((SendMessageW((($p0) as _), (((0x1100 + 10)) as _), ((0x4) as WPARAM), (($p1) as LPARAM))) as HTREEITEM) }; } // gen:60662373b2d2
#[macro_export] macro_rules! TreeView_GetItem { ($p0:expr, $p1:expr $(,)?) => { ((SendMessageW((($p0) as _), (((0x1100 + 62)) as _), ((0) as _), (($p1) as LPARAM))) as BOOL) }; } // gen:843a13b60b36
#[macro_export] macro_rules! TreeView_GetNextSibling { ($p0:expr, $p1:expr $(,)?) => { ((SendMessageW((($p0) as _), (((0x1100 + 10)) as _), ((0x1) as WPARAM), (($p1) as LPARAM))) as HTREEITEM) }; } // gen:14e505b63bc3
#[macro_export] macro_rules! TreeView_GetParent { ($p0:expr, $p1:expr $(,)?) => { ((SendMessageW((($p0) as _), (((0x1100 + 10)) as _), ((0x3) as WPARAM), (($p1) as LPARAM))) as HTREEITEM) }; } // gen:99ea5af77c6f
#[macro_export] macro_rules! TreeView_GetRoot { ($p0:expr $(,)?) => { ((SendMessageW((($p0) as _), (((0x1100 + 10)) as _), ((0x0) as WPARAM), ((0) as LPARAM))) as HTREEITEM) }; } // gen:f06167ea18e6
#[macro_export] macro_rules! TreeView_InsertItem { ($p0:expr, $p1:expr $(,)?) => { ((SendMessageW((($p0) as _), (((0x1100 + 50)) as _), ((0) as _), (($p1) as LPARAM))) as HTREEITEM) }; } // gen:f09989b8da59
#[macro_export] macro_rules! TreeView_SetImageList { ($p0:expr, $p1:expr, $p2:expr $(,)?) => { ((SendMessageW((($p0) as _), (((0x1100 + 9)) as _), (($p2) as _), (($p1) as LPARAM))) as HIMAGELIST) }; } // gen:61839c5d536d
#[macro_export] macro_rules! TreeView_SetItem { ($p0:expr, $p1:expr $(,)?) => { ((SendMessageW((($p0) as _), (((0x1100 + 63)) as _), ((0) as _), (($p1) as LPARAM))) as BOOL) }; } // gen:8e64685a701d
#[macro_export] macro_rules! V_ARRAY { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.parray }; } // gen:3d65c5e7153c
#[macro_export] macro_rules! V_BOOL { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.boolVal }; } // gen:10deecc53a7c
#[macro_export] macro_rules! V_BSTR { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.bstrVal }; } // gen:4066e24ecd24
#[macro_export] macro_rules! V_DISPATCH { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.pdispVal }; } // gen:6140ee7924c5
#[macro_export] macro_rules! V_I4 { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.lVal }; } // gen:2acba8bc60fa
#[macro_export] macro_rules! V_INTREF { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.pintVal }; } // gen:d1aaebdbec00
#[macro_export] macro_rules! V_UNKNOWN { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.punkVal }; } // gen:79ae51ee2046
#[macro_export] macro_rules! V_VARIANTREF { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.pvarVal }; } // gen:b322dad263ec
#[macro_export] macro_rules! V_VT { ($p0:expr $(,)?) => { (*$p0).n1.n2.vt }; } // gen:bb0eb6ad6416
#[macro_export] macro_rules! max { ($p0:expr, $p1:expr $(,)?) => { (if ((($p0 > $p1) as c_int)) as isize != 0 { $p0 } else { $p1 }) }; } // gen:29bb71d79dfd
#[macro_export] macro_rules! min { ($p0:expr, $p1:expr $(,)?) => { (if ((($p0 < $p1) as c_int)) as isize != 0 { $p0 } else { $p1 }) }; } // gen:fb1d8a90940a
pub const ANCESTORDEFAULT: UINT = (((-(1 as c_int))) as UINT); // gen:87bcc6fac6f5
pub const CW_USEDEFAULT: c_int = ((0x80000000u32) as c_int); // gen:5affe1df4577
pub const DEFBROWSERSTREAM: *const u16 = (&[0x0053, 0x0065, 0x0074, 0x0074, 0x0069, 0x006e, 0x0067, 0x0073, 0x0000u16]).as_ptr(); // L"Settings" // gen:e2f631e5f258
pub const E_FAIL: HRESULT = ((0x80004005u32) as HRESULT); // gen:1275c1cb9e8d
pub const E_HANDLE: HRESULT = ((0x80070006u32) as HRESULT); // gen:66b5f70fc222
pub const E_INVALIDARG: HRESULT = ((0x80070057u32) as HRESULT); // gen:cd8a52171603
pub const E_NOINTERFACE: HRESULT = ((0x80004002u32) as HRESULT); // gen:80daa5b2ffa6
pub const E_NOTIMPL: HRESULT = ((0x80004001u32) as HRESULT); // gen:cbf314acc21c
pub const E_OUTOFMEMORY: HRESULT = ((0x8007000Eu32) as HRESULT); // gen:98bee37aa995
pub const E_POINTER: HRESULT = ((0x80004003u32) as HRESULT); // gen:f72eeacc5d42
pub const E_UNEXPECTED: HRESULT = ((0x8000FFFFu32) as HRESULT); // gen:c1fe647c5e73
pub const HKEY_CLASSES_ROOT: HKEY = ((((((0x80000000u32) as LONG)) as LONG_PTR)) as HKEY); // gen:76d941b315d7
pub const HKEY_CURRENT_USER: HKEY = ((((((0x80000001u32) as LONG)) as LONG_PTR)) as HKEY); // gen:f003d9cba1a1
pub const HKEY_GRAYED: HKEY = (((((-(1 as c_int))) as HANDLE)) as HKEY); // gen:d0e2f915f75d
pub const HWND_DESKTOP: HWND = 0x0usize as HWND; // gen:62a62b71c4cf
pub const HWND_TOP: HWND = 0x0usize as HWND; // gen:1312707d72c6
pub const HWND_TOPMOST: HWND = (((-(1 as c_int))) as HWND); // gen:cd45f4c88f71
pub const IDC_ARROW: LPWSTR = 0x7f00usize as LPWSTR; // gen:95dcdd88460c
pub const IDC_SIZENS: LPWSTR = 0x7f85usize as LPWSTR; // gen:d43496f0c5e6
pub const IDC_WAIT: LPWSTR = 0x7f02usize as LPWSTR; // gen:35ed1c1106f6
pub type IShellLink = IShellLinkW; // gen:4262c288a600
pub type LPNMTBGETINFOTIP = LPNMTBGETINFOTIPW; // gen:0e00938ab887
pub type LV_COLUMNW = LVCOLUMNW; // gen:c083d9d08d52
pub type LV_DISPINFOA = NMLVDISPINFOA; // gen:57f398ea7ef6
pub type LV_DISPINFOW = NMLVDISPINFOW; // gen:9a4293ca416a
pub type LV_HITTESTINFO = LVHITTESTINFO; // gen:1a66d090099b
pub type LV_ITEM = LVITEMW; // gen:25fdca8b4e7b
pub type LV_ITEMA = LVITEMA; // gen:33825eb28919
pub type LV_ITEMW = LVITEMW; // gen:65de41c10946
pub const NOERROR: HRESULT = ((0) as HRESULT); // gen:e8f751a60ae6
pub type PNMCOMBOBOXEX = PNMCOMBOBOXEXW; // gen:6eeba580ff90
pub type PROPSHEETHEADER = PROPSHEETHEADERW; // gen:3a01f5eac127
pub const PROXY_DESKTOP_CLASS: *const u16 = (&[0x0050, 0x0072, 0x006f, 0x0078, 0x0079, 0x0020, 0x0044, 0x0065, 0x0073, 0x006b, 0x0074, 0x006f, 0x0070, 0x0000u16]).as_ptr(); // L"Proxy Desktop" // gen:b09fa5292173
pub type REBARBANDINFO = REBARBANDINFOW; // gen:88899bedbc92
pub type REFCLSID = *const CLSID; // gen:4a91e3a9efb2
pub type REFIID = *const IID; // gen:c79168ffaea6
pub const SV2GV_DEFAULTVIEW: UINT = (((-(2 as c_int))) as UINT); // gen:965edbf8c473
pub const S_FALSE: HRESULT = ((1) as HRESULT); // gen:b1b8213e7dac
pub const S_OK: HRESULT = ((0) as HRESULT); // gen:9969a2c48b97
pub type TBNOTIFYW = NMTOOLBARW; // gen:536dee14c8b2
pub type TOOLTIPTEXTW = NMTTDISPINFOW; // gen:9b5363acabb2
pub type TVINSERTSTRUCT = TVINSERTSTRUCTW; // gen:40e3daab3176
pub type TVITEM = TVITEMW; // gen:60d3f776db3f
pub const TVI_FIRST: HTREEITEM = (((((-(0xffff as c_int))) as ULONG_PTR)) as HTREEITEM); // gen:8ad9d6f2179e
pub const TVI_ROOT: HTREEITEM = (((((-(0x10000 as c_int))) as ULONG_PTR)) as HTREEITEM); // gen:0427464169f3
pub const TYPED_URLS_KEY: *const u16 = (&[0x0053, 0x006f, 0x0066, 0x0074, 0x0077, 0x0061, 0x0072, 0x0065, 0x005c, 0x004d, 0x0069, 0x0063, 0x0072, 0x006f, 0x0073, 0x006f, 0x0066, 0x0074, 0x005c, 0x0049, 0x006e, 0x0074, 0x0065, 0x0072, 0x006e, 0x0065, 0x0074, 0x0020, 0x0045, 0x0078, 0x0070, 0x006c, 0x006f, 0x0072, 0x0065, 0x0072, 0x005c, 0x0054, 0x0079, 0x0070, 0x0065, 0x0064, 0x0055, 0x0052, 0x004c, 0x0073, 0x0000u16]).as_ptr(); // L"Software\\Microsoft\\Internet Explorer\\TypedURLs" // gen:7dcc7ae7d7f1
pub const VARIANT_FALSE: VARIANT_BOOL = 0x0usize as VARIANT_BOOL; // gen:80e3b4c527b0
pub const VARIANT_TRUE: VARIANT_BOOL = 0xffffusize as VARIANT_BOOL; // gen:80f078b25726
pub const WC_LISTVIEW: *const u16 = (&[0x0053, 0x0079, 0x0073, 0x004c, 0x0069, 0x0073, 0x0074, 0x0056, 0x0069, 0x0065, 0x0077, 0x0033, 0x0032, 0x0000u16]).as_ptr(); // L"SysListView32" // gen:f84f3b5a436a
pub use crate::{Animate_OpenEx, CreateWindowW, DSA_AppendItem, DSA_GetItemCount, GET_APPCOMMAND_LPARAM, ImageList_AddIcon, IsEqualCLSID, IsEqualIID, MAKEINTRESOURCE, MAKELPARAM, TreeView_EnsureVisible, TreeView_Expand, TreeView_GetChild, TreeView_GetItem, TreeView_GetNextSibling, TreeView_GetParent, TreeView_GetRoot, TreeView_InsertItem, TreeView_SetImageList, TreeView_SetItem, V_ARRAY, V_BOOL, V_BSTR, V_DISPATCH, V_I4, V_INTREF, V_UNKNOWN, V_VARIANTREF, V_VT, max, min};
// ==== end SDK header macros ====

// ==== port resolve: cross-TU definitions (generated) ====
pub use crate::browseui::browseui_cpp_h::CAddressBand_CreateInstance;
pub use crate::browseui::browseui_cpp_h::CAddressEditBox_CreateInstance;
pub use crate::browseui::browseui_cpp_h::CBandProxy_CreateInstance;
pub use crate::browseui::browseui_cpp_h::CExplorerBand_CreateInstance;
pub use crate::browseui::browseui_cpp_h::CInternetToolbar_CreateInstance;
pub use crate::browseui::browseui_cpp_h::CMenuBand_CreateInstance;
pub use crate::browseui::browseui_cpp_h::CMergedFolder_CreateInstance;
pub use crate::browseui::browseui_cpp_h::CSearchBar_CreateInstance;
pub use crate::browseui::shellbrowser_cpp_h::CShellBrowser_CreateInstance;
pub use crate::browseui::toolsband_cpp_h::CToolsBand_CreateInstance;
pub use crate::browseui::travellog_cpp_h::CTravelLog_CreateInstance;
pub use crate::browseui::shellbrowser_cpp_h::IEGetNameAndFlags;
pub use crate::browseui::desktopipc_cpp_h::SHOpenNewFrame;
// ==== end cross-TU definitions ====

// winuser.h: on i386 `GetWindowLongPtrW`/`SetWindowLongPtrW` are MACROS for the 32-bit calls,
// and user32 exports no symbol by the Ptr name there (types_i386 has none; amd64/arm64 do).
#[cfg(target_arch = "x86")]
extern "system" {
    #[link_name = "GetWindowLongW"]
    pub fn GetWindowLongPtrW(hWnd: HWND, nIndex: c_int) -> LONG_PTR;
    #[link_name = "SetWindowLongW"]
    pub fn SetWindowLongPtrW(hWnd: HWND, nIndex: c_int, dwNewLong: LONG_PTR) -> LONG_PTR;
}
extern "C" {
    // msvcrt; wchar_t is 16 bits here. Returns a pointer into `s` (C++ overload: const in, const out).
    pub fn wcschr(s: *const u16, c: u16) -> *mut u16;
}
extern "C" {
    // browseui.h; defined by the shellbars library (shellbars-rust's CBaseBar_cpp_h.rs, #[no_mangle]).
    pub fn CBaseBar_CreateInstance(riid: REFIID, ppv: *mut *mut c_void, vertical: BOOL) -> HRESULT;
}
