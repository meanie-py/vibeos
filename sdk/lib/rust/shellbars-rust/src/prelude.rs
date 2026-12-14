//! shellbars-rust prelude — the single import surface the translated modules use.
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

// ================= ATL ========================================================================
// ATL's CStringW/CComPtr/containers, ported once in atlclasses-rust.
pub use atl_rust::{atl_format, atl_format_id, CA2WEX, CW2AEX, CAtlArray, CAtlList, CComPtr, CHeapPtr, CSimpleArray, CLocalAllocator, CSimpleMap, CStringA, CStringW, POSITION, _AtlBaseModule};
pub use atl_rust::CStringW as CSimpleString;
pub use atl_rust::CStringW as CString;
pub use atl_rust::CStringW as CAtlStringW;
pub use atl_rust::CStringW as CAtlString;
pub use atl_rust::CComHeapPtr;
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
pub use win32macros_rust::{ALIGN_UP, ARRAYSIZE, ARRAY_SIZE, ASSERT, C_ASSERT, CopyMemory, DBG_TYPECHECK, DBG_UNREFERENCED_LOCAL_VARIABLE, DECLARE_CONST_UNICODE_STRING, DPRINT1, DWLP_DLGPROC, DWLP_MSGRESULT, DWLP_USER, ERR_ON, FAILED_UNEXPECTEDLY, FD_SET, FD_ZERO, FIELD_OFFSET, FIXME_ON, GET_WHEEL_DELTA_WPARAM, GET_X_LPARAM, GET_Y_LPARAM, GetAValue, GetBValue, GetGValue, GetRValue, HIBYTE, HIWORD, HRESULT_FROM_WIN32, HandleToUlong, IDE_SET_ADVANCE_PIO_MODE, IDE_SET_DEFAULT_PIO_MODE, IDE_SET_MWDMA_MODE, IDE_SET_SWDMA_MODE, IDE_SET_UDMA_MODE, INVALID_HANDLE_VALUE, IS_INTRESOURCE, InitializeObjectAttributes, IntToPtr, InterlockedCompareExchange, InterlockedCompareExchangePointer, InterlockedDecrement, InterlockedDecrement64, InterlockedExchange, InterlockedExchangePointer, InterlockedIncrement, InterlockedIncrement64, IsContainerPartition, IsEqualGUID, IsFTPartition, IsRecognizedPartition, LANGIDFROMLCID, LOBYTE, LOWORD, LongToHandle, LongToPtr, MAKEINTATOM, MAKEINTRESOURCEA, MAKEINTRESOURCEW, MAKELANGID, MAKELCID, MAKELONG, MAKEWORD, MoveMemory, PAGE_ROUND_UP, PRIMARYLANGID, PtrToInt, PtrToLong, PtrToUint, PtrToUlong, RGB, RGBA, RTL_CONSTANT_STRING, RTL_CONTAINS_FIELD, RTL_FIELD_SIZE, RTL_NUMBER_OF, RTL_NUMBER_OF_FIELD, RTL_SIZEOF_THROUGH_FIELD, RtlCopyMemory, RtlFillMemory, RtlGetProcessHeap, RtlMoveMemory, RtlSecureZeroMemory, RtlZeroMemory, SORTIDFROMLCID, SRB_STATUS, SUBLANGID, SecureZeroMemory, TRACE_ON, UIntToPtr, ULongToHandle, ULongToPtr, UNICODE_NULL, UNIMPLEMENTED_DBGBREAK, UNREACHABLE, UNREFERENCED_PARAMETER, UintToPtr, UlongToHandle, UlongToPtr, WARN_ON, WINE_ERR, WINE_ERR_, WINE_FIXME, WINE_FIXME_, WINE_TRACE, WINE_TRACE_, WINE_WARN, WINE_WARN_, ZeroMemory, __HRESULT_FROM_WIN32, __debugbreak, __p___argc, __p___argv, __p___wargv, __p__environ, __p__pgmptr, __p__wenviron, __p__wpgmptr, __wine_dprintf, __wine_is_debug_on, _byteswap_uint64, _byteswap_ulong, _byteswap_ushort, _countof, assert, debugstr_a, debugstr_an, debugstr_fourcc, debugstr_guid, debugstr_time, debugstr_variant, debugstr_vt, debugstr_w, debugstr_wn, heap_alloc, heap_alloc_zero, heap_calloc, heap_free, heap_realloc, iswalnum, iswalpha, iswcntrl, iswdigit, iswgraph, iswlower, iswprint, iswpunct, iswspace, iswupper, iswxdigit, lrintf, strlenW, tolowerW, wide_bytes, wine_dbgstr_a, wine_dbgstr_fourcc, wine_dbgstr_guid, wine_dbgstr_longlong, wine_dbgstr_point, wine_dbgstr_rect, wine_dbgstr_variant, wine_dbgstr_vt, wine_dbgstr_w};

// The island re-exports the base NT identity: pub use ntdll_sys::nt::*;

// ==== port cppapp: the module's C++ classes (generated -- `rustconv port cppapp`) ====
pub use crate::shellbars::cpp_classes::*;
pub use crate::shellbars::cpp_classes::{BandObject, BandObject__delete, BandObject__make_0, BandObject__new_0, BandObject__new_in_0, BandObject__zeroed, CATCACHEHDR, CBandSite, CBandSiteBase, CBandSiteBase__IBandSiteHelper_VTBL, CBandSiteBase__IBandSite_VTBL, CBandSiteBase__IDeskBarClient_VTBL, CBandSiteBase__IDropTarget_VTBL, CBandSiteBase__IInputObjectSite_VTBL, CBandSiteBase__IInputObject_VTBL, CBandSiteBase__IOleCommandTarget_VTBL, CBandSiteBase__IPersistStream_VTBL, CBandSiteBase__IServiceProvider_VTBL, CBandSiteBase__IWinEventHandler_VTBL, CBandSiteBase__delete, CBandSiteBase__make_0, CBandSiteBase__new_0, CBandSiteBase__new_in_0, CBandSiteBase__zeroed, CBandSiteMenu, CBandSiteMenu__IContextMenu3_VTBL, CBandSiteMenu__IShellService_VTBL, CBandSiteMenu__delete, CBandSiteMenu__make_0, CBandSiteMenu__new_0, CBandSiteMenu__new_in_0, CBandSiteMenu__zeroed, CBandSite__VTBL_own, CBandSite__delete, CBandSite__make_0, CBandSite__new_0, CBandSite__new_in_0, CBandSite__vtbl, CBandSite__zeroed, CBaseBar, CBaseBar__CLASS_NAME, CBaseBar__IDeskBar_VTBL, CBaseBar__IDockingWindow_VTBL, CBaseBar__IInputObjectSite_VTBL, CBaseBar__IInputObject_VTBL, CBaseBar__IObjectWithSite_VTBL, CBaseBar__IOleCommandTarget_VTBL, CBaseBar__IPersistPropertyBag_VTBL, CBaseBar__IPersistStreamInit_VTBL, CBaseBar__IPersistStream_VTBL, CBaseBar__IServiceProvider_VTBL, CBaseBar__WND_CLASS, CBaseBar__delete, CBaseBar__make_0, CBaseBar__new_0, CBaseBar__new_in_0, CBaseBar__zeroed, CComCatCachedCategory, CComCatCachedCategory__VTBL_own, CComCatCachedCategory__delete, CComCatCachedCategory__make_0, CComCatCachedCategory__new_0, CComCatCachedCategory__new_in_0, CComCatCachedCategory__vtbl, CComCatCachedCategory__zeroed, CISFBand, CISFBand__CLASS_NAME, CISFBand__IContextMenu_VTBL, CISFBand__IDeskBand_VTBL, CISFBand__IObjectWithSite_VTBL, CISFBand__IOleCommandTarget_VTBL, CISFBand__IPersistStream_VTBL, CISFBand__IShellFolderBand_VTBL, CISFBand__IWinEventHandler_VTBL, CISFBand__VTBL_own, CISFBand__WND_CLASS, CISFBand__delete, CISFBand__make_0, CISFBand__new_0, CISFBand__new_in_0, CISFBand__vtbl, CISFBand__zeroed, CSHEnumClassesOfCategories, CSHEnumClassesOfCategories__IEnumGUID_VTBL, CSHEnumClassesOfCategories__VTBL_own, CSHEnumClassesOfCategories__delete, CSHEnumClassesOfCategories__make_0, CSHEnumClassesOfCategories__new_0, CSHEnumClassesOfCategories__new_in_0, CSHEnumClassesOfCategories__vtbl, CSHEnumClassesOfCategories__zeroed, CWindow, CWindow__delete, CWindow__make_0, CWindow__new_0, CWindow__new_in_0, CWindow__rcDefault, CWindow__zeroed, IBandSiteHelper, IBandSiteHelperVtbl, IDeskBarClient, IDeskBarClientVtbl, IDockingWindowSite, IDockingWindowSiteVtbl, IInputObject, IInputObjectSite, IInputObjectSiteVtbl, IInputObjectVtbl, IShellFolderBand, IShellFolderBandVtbl, IWinEventHandler, IWinEventHandlerVtbl, PCATCACHEHDR, _IDHWNDPAIR, _IDHWNDPAIR__delete, _IDHWNDPAIR__make_0, _IDHWNDPAIR__new_0, _IDHWNDPAIR__new_in_0, _IDHWNDPAIR__zeroed, categoryCacheHeader, categoryCacheHeader__delete, categoryCacheHeader__make_0, categoryCacheHeader__new_0, categoryCacheHeader__new_in_0, categoryCacheHeader__zeroed, cpp_alloc, cpp_delete, cpp_delete_array, cpp_free, cpp_new, cpp_new_array, cpp_new_in, cpp_pure_virtual_call};
// ==== end port cppapp ====

// hand-edited, so kept out of the generated block below (generated_items.py); delete to regenerate
extern "system" {
    #[cfg_attr(target_arch = "x86", link_name = "GetWindowLongW")]
    #[cfg_attr(target_arch = "x86_64", link_name = "GetWindowLongPtrW")]
    #[cfg_attr(target_arch = "aarch64", link_name = "GetWindowLongPtrW")]
    pub fn GetWindowLongPtr(hwnd: HWND, index: i32) -> LONG_PTR; // certmgr-rust/src/prelude.rs
}
// hand-edited, so kept out of the generated block below (generated_items.py); delete to regenerate
extern "system" {
    #[cfg_attr(target_arch = "x86", link_name = "SetWindowLongW")]
    #[cfg_attr(target_arch = "x86_64", link_name = "SetWindowLongPtrW")]
    #[cfg_attr(target_arch = "aarch64", link_name = "SetWindowLongPtrW")]
    pub fn SetWindowLongPtr(hwnd: HWND, index: INT, value: LONG_PTR) -> LONG_PTR; // mspaint-rust/src/prelude.rs
}

// ==== port resolve: tree consensus (generated -- re-run `rustconv port resolve`) ====
pub const CLSCTX_INPROC_SERVER: DWORD = 0x1; // acppage-rust/src/prelude.rs // gen:b43ac871f918
pub const DBID_BANDINFOCHANGED: tagDESKBANDCID = tagDESKBANDCID_DBID_BANDINFOCHANGED; // island enum // gen:9e9f99b86a04
pub const DBID_MAXIMIZEBAND: tagDESKBANDCID = tagDESKBANDCID_DBID_MAXIMIZEBAND; // island enum // gen:f1ff3e387431
pub const DBID_PUSHCHEVRON: tagDESKBANDCID = tagDESKBANDCID_DBID_PUSHCHEVRON; // island enum // gen:3e9ccb9e1e46
pub const DBID_SETWINDOWTHEME: tagDESKBANDCID = tagDESKBANDCID_DBID_SETWINDOWTHEME; // island enum // gen:0eae81779442
pub const DBID_SHOWONLY: tagDESKBANDCID = tagDESKBANDCID_DBID_SHOWONLY; // island enum // gen:15028cd3c250
pub const SHCONTF_FOLDERS: tagSHCONTF = tagSHCONTF_SHCONTF_FOLDERS; // island enum // gen:cad2c4590e93
pub const SHCONTF_NONFOLDERS: tagSHCONTF = tagSHCONTF_SHCONTF_NONFOLDERS; // island enum // gen:170bd62639f1
pub const SHGDN_NORMAL: tagSHGDN = tagSHGDN_SHGDN_NORMAL; // island enum // gen:a5dd771df8cc
pub const UINT_MAX: u32 = 4294967295; // comctl32-rust/src/prelude.rs // gen:1b06153cd4a1
pub const VT_BSTR: DWORD = 8; // activeds-rust/src/prelude.rs // gen:5b9db3dfe459
pub const VT_I4: DWORD = 3; // ctfmon-rust/src/prelude.rs // gen:319314283630
pub const VT_UNKNOWN: u16 = 13; // mf-rust/src/prelude.rs // gen:e39bfb010e19
extern "C" {
    pub fn ros_dbg_log( cls: ::core::ffi::c_uint, ch: *mut __wine_debug_channel, file: *const ::core::ffi::c_char, func: *const ::core::ffi::c_char, line: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ... ) -> ::core::ffi::c_int; // winegdi-rust/src/types_i386.rs // gen:3291f684b033
    pub fn wcslen(_Str: *const u16) -> usize; // tftpd-rust/src/types_i386.rs // gen:9965a43d4532
    pub static IID_IUnknown: GUID; // activeds-rust/src/types_amd64.rs // gen:7807f87374e0
}
extern "system" {
    pub fn CheckMenuItem(arg1: HMENU, arg2: UINT, arg3: UINT) -> DWORD; // aclui-rust/src/types_i386.rs // gen:57a58cacce1f
    pub fn CreatePopupMenu() -> HMENU; // aclui-rust/src/types_i386.rs // gen:c2b6cb88071b
    pub fn CreateWindowExW( dwExStyle: DWORD, lpClassName: LPCWSTR, lpWindowName: LPCWSTR, dwStyle: DWORD, X: ::core::ffi::c_int, Y: ::core::ffi::c_int, nWidth: ::core::ffi::c_int, nHeight: ::core::ffi::c_int, hWndParent: HWND, hMenu: HMENU, hInstance: HINSTANCE, lpParam: LPVOID, ) -> HWND; // aclui-rust/src/types_i386.rs // gen:13b93f968a36
    pub fn DeleteMenu(arg1: HMENU, arg2: UINT, arg3: UINT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:c6e121292dfd
    pub fn DestroyMenu(arg1: HMENU) -> BOOL; // aclui-rust/src/types_i386.rs // gen:5f33e0f590fb
    pub fn DestroyWindow(arg1: HWND) -> BOOL; // aclui-rust/src/types_i386.rs // gen:b6137cacf702
    pub fn GetKeyState(arg1: ::core::ffi::c_int) -> SHORT; // aclui-rust/src/types_i386.rs // gen:39ec0894e330
    pub fn GetLastError() -> DWORD; // aclui-rust/src/types_i386.rs // gen:50e246193424
    pub fn GetModuleHandleW(arg1: LPCWSTR) -> HMODULE; // aclui-rust/src/types_i386.rs // gen:be8cca7cb13f
    pub fn GetSubMenu(arg1: HMENU, arg2: ::core::ffi::c_int) -> HMENU; // aclui-rust/src/types_i386.rs // gen:96a3f8dc3fb9
    pub fn GetSystemMetrics(arg1: ::core::ffi::c_int) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:33a0dab07dca
    pub fn GetSystemTime(lpSystemTime: LPSYSTEMTIME); // aclui-rust/src/types_i386.rs // gen:7b797389209a
    pub fn GetWindow(arg1: HWND, arg2: UINT) -> HWND; // aclui-rust/src/types_i386.rs // gen:76e43ccd4ee7
    pub fn GetWindowRect(arg1: HWND, arg2: LPRECT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:c643e52829aa
    pub fn IsChild(arg1: HWND, arg2: HWND) -> BOOL; // aclui-rust/src/types_i386.rs // gen:9e5d054d1c63
    pub fn KillTimer(arg1: HWND, arg2: UINT_PTR) -> BOOL; // aclui-rust/src/types_i386.rs // gen:ba76aa7174f9
    pub fn LoadMenuW(arg1: HINSTANCE, arg2: LPCWSTR) -> HMENU; // aclui-rust/src/types_i386.rs // gen:48f45fc09854
    pub fn LoadStringW( hInstance: HINSTANCE, uID: UINT, lpBuffer: LPWSTR, cchBufferMax: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:cb1bdfb02278
    pub fn MessageBoxW( hWnd: HWND, lpText: LPCWSTR, lpCaption: LPCWSTR, uType: UINT, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:b02599d26998
    pub fn RegCloseKey(hKey: HKEY) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:d83c13224bef
    pub fn RegOpenKeyExW( arg1: HKEY, arg2: LPCWSTR, arg3: DWORD, arg4: REGSAM, arg5: PHKEY, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:a5045db5aff0
    pub fn ReleaseCapture() -> BOOL; // aclui-rust/src/types_i386.rs // gen:f65ac03e873d
    pub fn ScreenToClient(arg1: HWND, arg2: LPPOINT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:e0b384d622d2
    pub fn SendMessageW(arg1: HWND, arg2: UINT, arg3: WPARAM, arg4: LPARAM) -> LRESULT; // aclui-rust/src/types_i386.rs // gen:9028b9ea3245
    pub fn SetCapture(hWnd: HWND) -> HWND; // aclui-rust/src/types_i386.rs // gen:6f0f3e8f4f32
    pub fn SetCursor(arg1: HCURSOR) -> HCURSOR; // aclui-rust/src/types_i386.rs // gen:2ccc224e8201
    pub fn SetTimer(arg1: HWND, arg2: UINT_PTR, arg3: UINT, arg4: TIMERPROC) -> UINT_PTR; // aclui-rust/src/types_i386.rs // gen:4ec7a1ac58ac
    pub fn SetWindowPos( arg1: HWND, arg2: HWND, arg3: ::core::ffi::c_int, arg4: ::core::ffi::c_int, arg5: ::core::ffi::c_int, arg6: ::core::ffi::c_int, arg7: UINT, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:bbf7b4058eae
    pub fn ShowWindow(arg1: HWND, arg2: ::core::ffi::c_int) -> BOOL; // aclui-rust/src/types_i386.rs // gen:a99a94e9f6ba
    pub fn TrackPopupMenuEx( arg1: HMENU, arg2: UINT, arg3: ::core::ffi::c_int, arg4: ::core::ffi::c_int, arg5: HWND, arg6: LPTPMPARAMS, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:05ea5e871263
}
// ==== end port resolve ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, RtlUnicodeStringPrintf, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbLengthW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfExW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};
pub use conutils_h::{AnsiText, Binary, CON_STREAM, CON_STREAM_MODE, CON_WRITE_FUNC, ConInitStdStreams, ConInitStdStreamsAndMode, ConMsgPrintf, ConMsgPuts, ConPrintf, ConPrintfV, ConPuts, ConResMsgPrintf, ConResMsgPrintfEx, ConResPrintf, ConResPrintfEx, ConResPrintfV, ConResPuts, ConResPutsEx, ConSetThreadUILanguage, ConStdStreamsSetCacheCodePage, ConStreamGetOSHandle, ConStreamInit, ConStreamInitEx, ConStreamSetCacheCodePage, ConStreamSetMode, ConStreamSetOSHandle, ConStreamWrite, ConWrite, INVALID_CP, K32LoadStringW, PCON_STREAM, StdErr, StdIn, StdOut, UTF16Text, UTF8Text, WideText, csStdErr, csStdIn, csStdOut};

// ==== port facts: constants evaluated by clang from the C headers (generated -- `rustconv port resolve`) ====
pub const FIRST_COMCAT_MENU_ID: i32 = 5; // clang, CBandSiteMenu.cpp
pub const NM_RCLICK: u32 = 0xFFFFFFFB; // clang, CISFBand.cpp
pub const SHCNE_WATCH: i32 = 0x802B01F; // clang, CISFBand.cpp
pub const TIMERID_DELAYED_REFRESH: u32 = 0xBEEFCAFE; // clang, CISFBand.cpp
pub const TIMER_REFRESH_DELAY: i32 = 0x1F4; // clang, CISFBand.cpp
// ==== end port facts ====

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// ==== end port local types ====

// ==== port externs: C functions declared outside the island -- c2rust signature, clang calling convention (generated -- `rustconv port resolve`) ====
extern "C" {
    pub fn wsprintfW(arg1: LPWSTR, arg2: LPCWSTR, ...) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs
}
extern "system" {
    pub fn InsertMenuW(arg1: HMENU, arg2: UINT, arg3: UINT, arg4: UINT_PTR, arg5: LPCWSTR) -> BOOL; // aclui-rust/src/types_i386.rs
    pub fn LoadCursorW(arg1: HINSTANCE, arg2: LPCWSTR) -> HCURSOR; // aclui-rust/src/types_i386.rs
    pub fn RSHELL_CISFBand_CreateInstance(riid: *const IID, ppv: *mut *mut c_void) -> HRESULT; // rshell-rust/src/rshell/misc_cpp_h.rs
    pub fn SHGetValueW( arg1: HKEY, arg2: LPCWSTR, arg3: LPCWSTR, arg4: LPDWORD, arg5: LPVOID, pcbData: LPDWORD, ) -> DWORD; // acppage-rust/src/types_i386.rs
    pub fn SHSetValueW( arg1: HKEY, arg2: LPCWSTR, arg3: LPCWSTR, arg4: DWORD, arg5: LPCVOID, cbData: DWORD, ) -> DWORD; // acppage-rust/src/types_i386.rs
}
pub use crate::prelude::RSHELL_CISFBand_CreateInstance as CISFBand_CreateInstance; // sdk alias
pub use win32macros_rust::WINE_ERR as ERR; // sdk alias
pub use win32macros_rust::WINE_FIXME as FIXME; // sdk alias
pub use crate::prelude::InsertMenuW as InsertMenu; // sdk alias
pub use crate::prelude::LoadCursorW as LoadCursor; // sdk alias
pub use crate::prelude::LoadMenuW as LoadMenu; // sdk alias
pub use crate::prelude::SHGetValueW as SHGetValue; // sdk alias
pub use crate::prelude::SHSetValueW as SHSetValue; // sdk alias
pub use crate::prelude::SendMessageW as SendMessage; // sdk alias
pub use win32macros_rust::WINE_WARN as WARN; // sdk alias
pub use crate::prelude::wsprintfW as wsprintf; // sdk alias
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
// ==== end UNICODE TCHAR family ====

// ==== port macros: SDK header macros, lowered from the preprocessor's own expansion (generated -- re-run `rustconv port macros`) ====
#[macro_export] macro_rules! DSA_GetItemCount { ($p0:expr $(,)?) => { (*(($p0) as *mut c_int)) }; } // gen:b9aa64d1c68d
#[macro_export] macro_rules! HRESULT_CODE { ($p0:expr $(,)?) => { (::win32macros_rust::c_arith::c_and($p0, 0xFFFFi32)) }; } // gen:1686272814c2
#[macro_export] macro_rules! IsEqualIID { ($p0:expr, $p1:expr $(,)?) => { IsEqualGUID!(($p0), ($p1)) }; } // gen:57475db97dfd
#[macro_export] macro_rules! MAKEINTRESOURCE { ($p0:expr $(,)?) => { ((((((((($p0) as DWORD_PTR) & 0xffff)) as WORD)) as ULONG_PTR)) as LPWSTR) }; } // gen:971027e46ae0
#[macro_export] macro_rules! MAKE_HRESULT { ($p0:expr, $p1:expr, $p2:expr $(,)?) => { ((((((($p0) as c_uint) << 31) | ((($p1) as c_uint) << 16)) | (($p2) as c_uint))) as HRESULT) }; } // gen:829efe363f45
#[macro_export] macro_rules! V_BSTR { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.bstrVal }; } // gen:4066e24ecd24
#[macro_export] macro_rules! V_UNKNOWN { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.punkVal }; } // gen:79ae51ee2046
#[macro_export] macro_rules! V_VT { ($p0:expr $(,)?) => { (*$p0).n1.n2.vt }; } // gen:bb0eb6ad6416
pub const CW_USEDEFAULT: c_int = ((0x80000000u32) as c_int); // gen:5affe1df4577
pub const E_FAIL: HRESULT = ((0x80004005u32) as HRESULT); // gen:1275c1cb9e8d
pub const E_INVALIDARG: HRESULT = ((0x80070057u32) as HRESULT); // gen:cd8a52171603
pub const E_NOTIMPL: HRESULT = ((0x80004001u32) as HRESULT); // gen:cbf314acc21c
pub const E_OUTOFMEMORY: HRESULT = ((0x8007000Eu32) as HRESULT); // gen:98bee37aa995
pub const E_POINTER: HRESULT = ((0x80004003u32) as HRESULT); // gen:f72eeacc5d42
pub const HKEY_CLASSES_ROOT: HKEY = ((((((0x80000000u32) as LONG)) as LONG_PTR)) as HKEY); // gen:76d941b315d7
pub const HKEY_CURRENT_USER: HKEY = ((((((0x80000001u32) as LONG)) as LONG_PTR)) as HKEY); // gen:f003d9cba1a1
pub const IDC_SIZENS: LPWSTR = 0x7f85usize as LPWSTR; // gen:d43496f0c5e6
pub const IDC_SIZEWE: LPWSTR = 0x7f84usize as LPWSTR; // gen:630e6cb78308
pub const IMPLEMENTING: *const u16 = (&[0x0049, 0x006d, 0x0070, 0x006c, 0x0065, 0x006d, 0x0065, 0x006e, 0x0074, 0x0069, 0x006e, 0x0067, 0x0000u16]).as_ptr(); // L"Implementing" // gen:3f122e39570d
pub type REFIID = *const IID; // gen:c79168ffaea6
pub const REGPATH: *const u16 = (&[0x0053, 0x006f, 0x0066, 0x0074, 0x0077, 0x0061, 0x0072, 0x0065, 0x005c, 0x004d, 0x0069, 0x0063, 0x0072, 0x006f, 0x0073, 0x006f, 0x0066, 0x0074, 0x005c, 0x0057, 0x0069, 0x006e, 0x0064, 0x006f, 0x0077, 0x0073, 0x005c, 0x0043, 0x0075, 0x0072, 0x0072, 0x0065, 0x006e, 0x0074, 0x0056, 0x0065, 0x0072, 0x0073, 0x0069, 0x006f, 0x006e, 0x005c, 0x0045, 0x0078, 0x0070, 0x006c, 0x006f, 0x0072, 0x0065, 0x0072, 0x005c, 0x0044, 0x0069, 0x0073, 0x0063, 0x0061, 0x0072, 0x0064, 0x0061, 0x0062, 0x006c, 0x0065, 0x005c, 0x0050, 0x006f, 0x0073, 0x0074, 0x0053, 0x0065, 0x0074, 0x0075, 0x0070, 0x005c, 0x0043, 0x006f, 0x006d, 0x0070, 0x006f, 0x006e, 0x0065, 0x006e, 0x0074, 0x0020, 0x0043, 0x0061, 0x0074, 0x0065, 0x0067, 0x006f, 0x0072, 0x0069, 0x0065, 0x0073, 0x0000u16]).as_ptr(); // L"Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Discardable\\PostSetup\\Component Categori // gen:16360d6179c4
pub const S_FALSE: HRESULT = ((1) as HRESULT); // gen:b1b8213e7dac
pub const S_OK: HRESULT = ((0) as HRESULT); // gen:9969a2c48b97
pub use crate::{DSA_GetItemCount, HRESULT_CODE, IsEqualIID, MAKEINTRESOURCE, MAKE_HRESULT, V_BSTR, V_UNKNOWN, V_VT};
// ==== end SDK header macros ====

// ==== port resolve: cross-TU definitions (generated) ====
pub use crate::shellbars::CSHEnumClassesOfCategories_cpp_h::SHEnumClassesOfCategories;
// ==== end cross-TU definitions ====
