//! hhctrl-rust prelude — the single import surface the translated modules use.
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
// UNIMPLEMENTED prints under DBG=1 like debug.h, so it forwards rather than vanishing.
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
pub use win32macros_rust::{ALIGN_UP, ARRAYSIZE, ARRAY_SIZE, ASSERT, C_ASSERT, CopyMemory, DBG_TYPECHECK, DBG_UNREFERENCED_LOCAL_VARIABLE, DECLARE_CONST_UNICODE_STRING, DPRINT1, DWLP_DLGPROC, DWLP_MSGRESULT, DWLP_USER, ERR_ON, FAILED_UNEXPECTEDLY, FD_SET, FD_ZERO, FIELD_OFFSET, FIXME_ON, GET_WHEEL_DELTA_WPARAM, GET_X_LPARAM, GET_Y_LPARAM, GetAValue, GetBValue, GetGValue, GetRValue, HIBYTE, HIWORD, HRESULT_FROM_WIN32, HandleToUlong, IDE_SET_ADVANCE_PIO_MODE, IDE_SET_DEFAULT_PIO_MODE, IDE_SET_MWDMA_MODE, IDE_SET_SWDMA_MODE, IDE_SET_UDMA_MODE, INVALID_HANDLE_VALUE, IS_INTRESOURCE, InitializeObjectAttributes, IntToPtr, InterlockedCompareExchange, InterlockedCompareExchangePointer, InterlockedDecrement, InterlockedDecrement64, InterlockedExchange, InterlockedExchangePointer, InterlockedIncrement, InterlockedIncrement64, IsContainerPartition, IsEqualGUID, IsFTPartition, IsRecognizedPartition, LANGIDFROMLCID, LOBYTE, LOWORD, LongToHandle, LongToPtr, MAKEINTATOM, MAKEINTRESOURCEA, MAKEINTRESOURCEW, MAKELANGID, MAKELCID, MAKELONG, MAKEWORD, MoveMemory, PAGE_ROUND_UP, PRIMARYLANGID, PtrToInt, PtrToLong, PtrToUint, PtrToUlong, RGB, RGBA, RTL_CONSTANT_STRING, RTL_CONTAINS_FIELD, RTL_FIELD_SIZE, RTL_NUMBER_OF, RTL_NUMBER_OF_FIELD, RTL_SIZEOF_THROUGH_FIELD, RtlCopyMemory, RtlFillMemory, RtlGetProcessHeap, RtlMoveMemory, RtlSecureZeroMemory, RtlZeroMemory, SORTIDFROMLCID, SRB_STATUS, SUBLANGID, SecureZeroMemory, TRACE_ON, UIntToPtr, ULongToHandle, ULongToPtr, UNICODE_NULL, UNIMPLEMENTED_DBGBREAK, UNREACHABLE, UNREFERENCED_PARAMETER, UintToPtr, UlongToHandle, UlongToPtr, WARN_ON, WINE_ERR, WINE_ERR_, WINE_FIXME, WINE_FIXME_, WINE_TRACE, WINE_TRACE_, WINE_WARN, WINE_WARN_, ZeroMemory, __HRESULT_FROM_WIN32, __debugbreak, __p___argc, __p___argv, __p___wargv, __p__environ, __p__pgmptr, __p__wenviron, __p__wpgmptr, __wine_dprintf, __wine_is_debug_on, _byteswap_uint64, _byteswap_ulong, _byteswap_ushort, _countof, debugstr_a, debugstr_an, debugstr_fourcc, debugstr_guid, debugstr_time, debugstr_variant, debugstr_vt, debugstr_w, debugstr_wn, heap_alloc, heap_alloc_zero, heap_calloc, heap_free, heap_realloc, iswalnum, iswalpha, iswcntrl, iswdigit, iswgraph, iswlower, iswprint, iswpunct, iswspace, iswupper, iswxdigit, lrintf, strlenW, tolowerW, wide_bytes, wine_dbgstr_a, wine_dbgstr_fourcc, wine_dbgstr_guid, wine_dbgstr_longlong, wine_dbgstr_point, wine_dbgstr_rect, wine_dbgstr_variant, wine_dbgstr_vt, wine_dbgstr_w, wmemchr};
// <assert.h>-style `assert!`: win32macros_rust's, forwarded so it beats core's prelude `assert!`.
macro_rules! assert {
    ($($t:tt)*) => { ::win32macros_rust::assert!($($t)*) };
}

// The island re-exports the base NT identity: pub use ntdll_sys::nt::*;

// ==== port resolve: tree consensus (generated -- re-run `rustconv port resolve`) ====
pub const CLSCTX_INPROC_SERVER: DWORD = 0x1; // acppage-rust/src/prelude.rs // gen:b43ac871f918
pub const DOCHOSTUIDBLCLK_DEFAULT: tagDOCHOSTUIDBLCLK = tagDOCHOSTUIDBLCLK_DOCHOSTUIDBLCLK_DEFAULT; // island enum // gen:c8f34f88e09b
pub const DOCHOSTUIFLAG_NO3DBORDER: tagDOCHOSTUIFLAG = tagDOCHOSTUIFLAG_DOCHOSTUIFLAG_NO3DBORDER; // island enum // gen:47b9516d10bb
pub const INTERNET_MAX_URL_LENGTH: u32 = 0x824; // dwnl-rust/src/prelude.rs // gen:ffc595ff5afa
pub const NM_RETURN: u32 = 0xFFFFFFFC; // acppage-rust/src/prelude.rs // gen:35f43780c464
pub const OLECMDEXECOPT_DONTPROMPTUSER: OLECMDEXECOPT = OLECMDEXECOPT_OLECMDEXECOPT_DONTPROMPTUSER; // island enum // gen:58e4cf115d24
pub const OLECMDID_COPY: OLECMDID = OLECMDID_OLECMDID_COPY; // island enum // gen:9e5d5eaeb267
pub const OLECMDID_CUT: OLECMDID = OLECMDID_OLECMDID_CUT; // island enum // gen:228e7b60fe99
pub const OLECMDID_PASTE: OLECMDID = OLECMDID_OLECMDID_PASTE; // island enum // gen:ff97f1a5bad1
pub const OLECMDID_PRINT: OLECMDID = OLECMDID_OLECMDID_PRINT; // island enum // gen:4bedfc102e8c
pub const OLECMDID_SELECTALL: OLECMDID = OLECMDID_OLECMDID_SELECTALL; // island enum // gen:433977dd2087
pub const OLERENDER_DRAW: tagOLERENDER = tagOLERENDER_OLERENDER_DRAW; // island enum // gen:142d1f4c46e4
pub const STREAM_SEEK_SET: DWORD = 0; // comctl32-rust/src/prelude.rs // gen:7efdff3b6280
pub const VT_BSTR: DWORD = 8; // activeds-rust/src/prelude.rs // gen:5b9db3dfe459
extern "C" {
    pub fn _strnicmp( _Str1: *const ::core::ffi::c_char, _Str2: *const ::core::ffi::c_char, _MaxCount: usize, ) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs // gen:1a30cc04baef
    pub fn atoi(_Str: *const ::core::ffi::c_char) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs // gen:8bb93231ce47
    pub fn calloc(_NumOfElements: usize, _SizeOfElements: usize) -> *mut ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:ac9fcfaa03b4
    pub fn free(_Memory: *mut ::core::ffi::c_void); // tftpd-rust/src/types_i386.rs // gen:129efe726342
    pub fn isspace(c: i32) -> i32; // cnt-ctype/src/lib.rs // gen:bd320cdfba63
    pub fn malloc(_Size: usize) -> *mut ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:0a85876e0f04
    pub fn memchr( _Buf: *const ::core::ffi::c_void, _Val: ::core::ffi::c_int, _MaxCount: usize, ) -> *const ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:c31862bc5f19
    pub fn realloc(_Memory: *mut ::core::ffi::c_void, _NewSize: usize) -> *mut ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:005a307f30f1
    pub fn strchr( _Str: *const ::core::ffi::c_char, _Val: ::core::ffi::c_int, ) -> *const ::core::ffi::c_char; // tftpd-rust/src/types_i386.rs // gen:7dc86cb66122
    pub fn strlen(_Str: *const ::core::ffi::c_char) -> usize; // tftpd-rust/src/types_i386.rs // gen:94aae5f3c72f
    pub fn strncmp( _Str1: *const ::core::ffi::c_char, _Str2: *const ::core::ffi::c_char, _MaxCount: usize, ) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs // gen:a59498802d20
    pub fn strstr( _Str: *const ::core::ffi::c_char, _SubStr: *const ::core::ffi::c_char, ) -> *const ::core::ffi::c_char; // tftpd-rust/src/types_i386.rs // gen:9b3d19736aae
    pub fn strtol( _Str: *const ::core::ffi::c_char, _EndPtr: *mut *mut ::core::ffi::c_char, _Radix: ::core::ffi::c_int, ) -> ::core::ffi::c_long; // tftpd-rust/src/types_i386.rs // gen:219b97b86a10
    pub fn tolower(c: c_int) -> c_int; // cmd-rust/src/prelude.rs // gen:a39b275333a1
    pub fn wcschr(_Str: *const u16, _Ch: u16) -> *const u16; // tftpd-rust/src/types_i386.rs // gen:353263a15129
    pub fn wcslen(_Str: *const u16) -> usize; // tftpd-rust/src/types_i386.rs // gen:9965a43d4532
    pub fn wcsrchr(_Str: *const u16, _Ch: u16) -> *const u16; // tftpd-rust/src/types_i386.rs // gen:189ab473992d
    pub fn wcsstr(_Str: *const u16, _SubStr: *const u16) -> *const u16; // tftpd-rust/src/types_i386.rs // gen:7cf3c8c98827
    pub fn wsprintfW(arg1: LPWSTR, arg2: LPCWSTR, ...) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:4bffac11aa02
}
extern "system" {
    pub fn BeginPaint(arg1: HWND, arg2: LPPAINTSTRUCT) -> HDC; // aclui-rust/src/types_i386.rs // gen:378b50814f67
    pub fn ClientToScreen(arg1: HWND, arg2: LPPOINT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:c97a37b41925
    pub fn CoCreateInstance( rclsid: *const CLSID, pUnkOuter: LPUNKNOWN, dwClsContext: DWORD, iid: *const IID, ppv: *mut LPVOID, ) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:37c979b076a1
    pub fn CreateFontIndirectW(arg1: *const LOGFONTW) -> HFONT; // aclui-rust/src/types_i386.rs // gen:6613fc3d512a
    pub fn CreateWindowExW( dwExStyle: DWORD, lpClassName: LPCWSTR, lpWindowName: LPCWSTR, dwStyle: DWORD, X: ::core::ffi::c_int, Y: ::core::ffi::c_int, nWidth: ::core::ffi::c_int, nHeight: ::core::ffi::c_int, hWndParent: HWND, hMenu: HMENU, hInstance: HINSTANCE, lpParam: LPVOID, ) -> HWND; // aclui-rust/src/types_i386.rs // gen:13b93f968a36
    pub fn DefWindowProcW(arg1: HWND, arg2: UINT, arg3: WPARAM, arg4: LPARAM) -> LRESULT; // aclui-rust/src/types_i386.rs // gen:aca94375b75d
    pub fn DestroyMenu(arg1: HMENU) -> BOOL; // aclui-rust/src/types_i386.rs // gen:5f33e0f590fb
    pub fn DestroyWindow(arg1: HWND) -> BOOL; // aclui-rust/src/types_i386.rs // gen:b6137cacf702
    pub fn DisableThreadLibraryCalls(arg1: HMODULE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:111127023c7f
    pub fn DispatchMessageW(arg1: *const MSG) -> LRESULT; // aclui-rust/src/types_i386.rs // gen:a39094df6b0b
    pub fn EndPaint(arg1: HWND, arg2: *const PAINTSTRUCT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:18adc222a446
    pub fn ExpandEnvironmentStringsW(arg1: LPCWSTR, arg2: LPWSTR, arg3: DWORD) -> DWORD; // aclui-rust/src/types_i386.rs // gen:5d86047a10cc
    pub fn FrameRect(arg1: HDC, arg2: LPCRECT, arg3: HBRUSH) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:e9216733938e
    pub fn GetClientRect(arg1: HWND, arg2: LPRECT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:ef10fc0cc6f5
    pub fn GetDesktopWindow() -> HWND; // aclui-rust/src/types_i386.rs // gen:dec8495c75ca
    pub fn GetFileAttributesW(lpFileName: LPCWSTR) -> DWORD; // aclui-rust/src/types_i386.rs // gen:9a4eff018916
    pub fn GetFullPathNameW(arg1: LPCWSTR, arg2: DWORD, arg3: LPWSTR, arg4: *mut LPWSTR) -> DWORD; // aclui-rust/src/types_i386.rs // gen:496f60eb8c23
    pub fn GetLastError() -> DWORD; // aclui-rust/src/types_i386.rs // gen:50e246193424
    pub fn GetLocaleInfoW( Locale: LCID, LCType: LCTYPE, lpLCData: LPWSTR, cchData: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:89449470c118
    pub fn GetMessageW(arg1: LPMSG, arg2: HWND, arg3: UINT, arg4: UINT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:2b769d30b290
    pub fn GetObjectW(h: HANDLE, c: ::core::ffi::c_int, pv: LPVOID) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:aec63b366473
    pub fn GetParent(arg1: HWND) -> HWND; // aclui-rust/src/types_i386.rs // gen:b32eec491703
    pub fn GetStockObject(arg1: ::core::ffi::c_int) -> HGDIOBJ; // aclui-rust/src/types_i386.rs // gen:8772d4db357e
    pub fn GetSubMenu(arg1: HMENU, arg2: ::core::ffi::c_int) -> HMENU; // aclui-rust/src/types_i386.rs // gen:96a3f8dc3fb9
    pub fn GetSysColor(arg1: ::core::ffi::c_int) -> DWORD; // aclui-rust/src/types_i386.rs // gen:c9941b9f7982
    pub fn GetSystemMetrics(arg1: ::core::ffi::c_int) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:33a0dab07dca
    pub fn GetWindow(arg1: HWND, arg2: UINT) -> HWND; // aclui-rust/src/types_i386.rs // gen:76e43ccd4ee7
    #[cfg_attr(target_arch = "x86", link_name = "GetWindowLongW")]
    pub fn GetWindowLongPtrW(hWnd: HWND, nIndex: INT) -> LONG_PTR; // charmap-rust/src/prelude.rs // gen:79545aae4953
    pub fn GetWindowRect(arg1: HWND, arg2: LPRECT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:c643e52829aa
    pub fn GetWindowTextA( hWnd: HWND, lpString: LPSTR, nMaxCount: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:b3509ae27318
    pub fn GetWindowsDirectoryW(arg1: LPWSTR, arg2: UINT) -> UINT; // aclui-rust/src/types_i386.rs // gen:6b988ffe950e
    pub fn ImageList_Add( himl: HIMAGELIST, hbmImage: HBITMAP, hbmMask: HBITMAP, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:ad2ca87c0183
    pub fn ImageList_Create( cx: ::core::ffi::c_int, cy: ::core::ffi::c_int, flags: UINT, cInitial: ::core::ffi::c_int, cGrow: ::core::ffi::c_int, ) -> HIMAGELIST; // aclui-rust/src/types_i386.rs // gen:df417a9da654
    pub fn ImageList_Destroy(himl: HIMAGELIST) -> BOOL; // aclui-rust/src/types_i386.rs // gen:70aa3175c1d5
    pub fn InitCommonControlsEx(arg1: *const INITCOMMONCONTROLSEX) -> BOOL; // aclui-rust/src/types_i386.rs // gen:26d5c70966b1
    pub fn LineTo(arg1: HDC, arg2: ::core::ffi::c_int, arg3: ::core::ffi::c_int) -> BOOL; // aclui-rust/src/types_i386.rs // gen:2ca41db96a19
    pub fn LoadBitmapW(arg1: HINSTANCE, arg2: LPCWSTR) -> HBITMAP; // aclui-rust/src/types_i386.rs // gen:acaecfe97ea7
    pub fn LoadCursorW(arg1: HINSTANCE, arg2: LPCWSTR) -> HCURSOR; // aclui-rust/src/types_i386.rs // gen:88639451dc1c
    pub fn LoadIconW(hInstance: HINSTANCE, lpIconName: LPCWSTR) -> HICON; // aclui-rust/src/types_i386.rs // gen:188f1eee97bb
    pub fn LoadMenuW(arg1: HINSTANCE, arg2: LPCWSTR) -> HMENU; // aclui-rust/src/types_i386.rs // gen:48f45fc09854
    pub fn LoadStringW( hInstance: HINSTANCE, uID: UINT, lpBuffer: LPWSTR, cchBufferMax: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:cb1bdfb02278
    pub fn MoveToEx( arg1: HDC, arg2: ::core::ffi::c_int, arg3: ::core::ffi::c_int, arg4: LPPOINT, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:efb447b179a8
    pub fn MoveWindow( arg1: HWND, arg2: ::core::ffi::c_int, arg3: ::core::ffi::c_int, arg4: ::core::ffi::c_int, arg5: ::core::ffi::c_int, arg6: BOOL, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:dd7ecd6b3241
    pub fn MultiByteToWideChar( arg1: UINT, arg2: DWORD, arg3: LPCSTR, arg4: ::core::ffi::c_int, arg5: LPWSTR, arg6: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:364345b52ec2
    pub fn OleCreate( rclsid: *const CLSID, riid: *const IID, renderopt: DWORD, pFormatEtc: LPFORMATETC, pClientSite: LPOLECLIENTSITE, pStg: LPSTORAGE, ppvObj: *mut LPVOID, ) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:04d51d984b8b
    pub fn OleInitialize(pvReserved: LPVOID) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:9dacd1b074bc
    pub fn OleSetContainedObject(pUnknown: LPUNKNOWN, fContained: BOOL) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:18821d72ee13
    pub fn OleUninitialize(); // aclui-rust/src/types_i386.rs // gen:417889f6b1eb
    pub fn PathCombineW(arg1: LPWSTR, arg2: LPCWSTR, arg3: LPCWSTR) -> LPWSTR; // acppage-rust/src/types_i386.rs // gen:2da7903d5b12
    pub fn PostQuitMessage(arg1: ::core::ffi::c_int); // aclui-rust/src/types_i386.rs // gen:e66160582a3c
    pub fn RegisterClassExW(arg1: *const WNDCLASSEXW) -> ATOM; // aclui-rust/src/types_i386.rs // gen:e47f01fe05d8
    pub fn ReleaseCapture() -> BOOL; // aclui-rust/src/types_i386.rs // gen:f65ac03e873d
    pub fn SelectObject(arg1: HDC, arg2: HGDIOBJ) -> HGDIOBJ; // aclui-rust/src/types_i386.rs // gen:6f8d653c63e8
    pub fn SendMessageW(arg1: HWND, arg2: UINT, arg3: WPARAM, arg4: LPARAM) -> LRESULT; // aclui-rust/src/types_i386.rs // gen:9028b9ea3245
    pub fn SetCapture(hWnd: HWND) -> HWND; // aclui-rust/src/types_i386.rs // gen:6f0f3e8f4f32
    pub fn SetDCPenColor(arg1: HDC, arg2: COLORREF) -> COLORREF; // aclui-rust/src/types_i386.rs // gen:648cc735a151
    pub fn SetMenuItemInfoW(arg1: HMENU, arg2: UINT, arg3: BOOL, arg4: LPCMENUITEMINFOW) -> BOOL; // aclui-rust/src/types_i386.rs // gen:4b1e93553813
    pub fn SetRect( arg1: LPRECT, arg2: ::core::ffi::c_int, arg3: ::core::ffi::c_int, arg4: ::core::ffi::c_int, arg5: ::core::ffi::c_int, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:9d720f054480
    #[cfg_attr(target_arch = "x86", link_name = "SetWindowLongW")]
    pub fn SetWindowLongPtrW(hWnd: HWND, nIndex: INT, dwNewLong: LONG_PTR) -> LONG_PTR; // charmap-rust/src/prelude.rs // gen:07cfdf4cb040
    pub fn SetWindowPos( arg1: HWND, arg2: HWND, arg3: ::core::ffi::c_int, arg4: ::core::ffi::c_int, arg5: ::core::ffi::c_int, arg6: ::core::ffi::c_int, arg7: UINT, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:bbf7b4058eae
    pub fn ShowWindow(arg1: HWND, arg2: ::core::ffi::c_int) -> BOOL; // aclui-rust/src/types_i386.rs // gen:a99a94e9f6ba
    pub fn SysAllocString(arg1: *const OLECHAR) -> BSTR; // msctf-rust/src/types_i386.rs // gen:03b4c5b87ae3
    pub fn SysFreeString(arg1: BSTR); // msctf-rust/src/types_i386.rs // gen:08ee99caa9e6
    pub fn TrackPopupMenu( arg1: HMENU, arg2: UINT, arg3: ::core::ffi::c_int, arg4: ::core::ffi::c_int, arg5: ::core::ffi::c_int, arg6: HWND, arg7: LPCRECT, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:61823a6c41db
    pub fn TranslateMessage(arg1: *const MSG) -> BOOL; // aclui-rust/src/types_i386.rs // gen:66dd7ed322c3
    pub fn UpdateWindow(arg1: HWND) -> BOOL; // aclui-rust/src/types_i386.rs // gen:83f7aad48cfb
    pub fn VariantClear(arg1: *mut VARIANT) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:8c6dc22b6e59
    pub fn WideCharToMultiByte( arg1: UINT, arg2: DWORD, arg3: LPCWSTR, arg4: ::core::ffi::c_int, arg5: LPSTR, arg6: ::core::ffi::c_int, arg7: LPCSTR, arg8: LPBOOL, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:0e129f7cfff2
    pub fn lstrcatW(lpString1: LPWSTR, lpString2: LPCWSTR) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:09f7e4d3dd9f
    pub fn lstrcmpW(arg1: LPCWSTR, arg2: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:4862658b57c4
    pub fn lstrcmpiW(arg1: LPCWSTR, arg2: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:f3454dea79d1
    pub fn lstrcpyW(lpString1: LPWSTR, lpString2: LPCWSTR) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:eea6eb419b40
    pub fn lstrlenW(arg1: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:244f3df56f54
}
// ==== end port resolve ====

// ==== port resolve: cross-TU definitions (generated) ====
pub use crate::hhctrl::webbrowser::DoPageAction;
pub use crate::hhctrl::help::HH_LoadString;
pub use crate::hhctrl::index::InitIndex;
pub use crate::hhctrl::search::InitSearch;
pub use crate::hhctrl::webbrowser::InitWebBrowser;
pub use crate::hhctrl::index::ReleaseIndex;
pub use crate::hhctrl::search::ReleaseSearch;
pub use crate::hhctrl::webbrowser::ReleaseWebBrowser;
pub use crate::hhctrl::webbrowser::ResizeWebBrowser;
pub use crate::hhctrl::help::decode_html;
pub use crate::hhctrl::stream::get_attr;
pub use crate::hhctrl::stream::get_node_name;
pub use crate::hhctrl::stream::next_content;
pub use crate::hhctrl::stream::next_node;
pub use crate::hhctrl::stream::strbuf_free;
pub use crate::hhctrl::stream::strbuf_init;
pub use crate::hhctrl::stream::strbuf_zero;
pub use crate::hhctrl::stream::stream_init;
// ==== end cross-TU definitions ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfExW, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, RtlUnicodeStringPrintf, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbLengthW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfExW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCbLengthW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};
pub use conutils_h::{AnsiText, Binary, CON_STREAM, CON_STREAM_MODE, CON_WRITE_FUNC, ConInitStdStreams, ConInitStdStreamsAndMode, ConMsgPrintf, ConMsgPuts, ConPrintf, ConPrintfV, ConPuts, ConResMsgPrintf, ConResMsgPrintfEx, ConResPrintf, ConResPrintfEx, ConResPrintfV, ConResPuts, ConResPutsEx, ConSetThreadUILanguage, ConStdStreamsSetCacheCodePage, ConStreamGetOSHandle, ConStreamInit, ConStreamInitEx, ConStreamSetCacheCodePage, ConStreamSetMode, ConStreamSetOSHandle, ConStreamWrite, ConWrite, INVALID_CP, K32LoadStringW, PCON_STREAM, StdErr, StdIn, StdOut, UTF16Text, UTF8Text, WideText, csStdErr, csStdIn, csStdOut};
pub use winelist_rust::{list_add_after, list_add_before, list_add_head, list_add_tail, list_count, list_empty, list_head, list_init, list_move_head, list_move_tail, list_next, list_prev, list_remove, list_tail};

// ==== port facts: constants evaluated by clang from the C headers (generated -- `rustconv port resolve`) ====
pub const NM_DBLCLK: u32 = 0xFFFFFFFD; // clang, help.c
pub const STGTY_STORAGE: i32 = 1; // clang, search.c
pub const STGTY_STREAM: i32 = 2; // clang, search.c
// ==== end port facts ====

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// HIMAGELIST: c2rust, help.c
pub type HIMAGELIST = *mut _IMAGELIST;
// HTREEITEM: c2rust, content.c
pub type HTREEITEM = *mut _TREEITEM;
// ==== end port local types ====

// ==== port externs: C functions declared outside the island -- c2rust signature, clang calling convention (generated -- `rustconv port resolve`) ====
extern "C" {
    pub fn _stricmp( _Str1: *const ::core::ffi::c_char, _Str2: *const ::core::ffi::c_char, ) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs
    pub fn _wcsdup(_Str: *const u16) -> *mut u16; // tftpd-rust/src/types_i386.rs
    pub fn _wcsnicmp(_Str1: *const u16, _Str2: *const u16, _MaxCount: usize) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs
    pub fn ros_dbg_log(
        cls: __wine_debug_class,
        ch: *mut __wine_debug_channel,
        file: *const ::core::ffi::c_char,
        func: *const ::core::ffi::c_char,
        line: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int; // chm.c
}
pub use crate::prelude::_stricmp as stricmp; // sdk alias
pub use crate::prelude::_wcsdup as wcsdup; // sdk alias
pub use crate::prelude::_wcsnicmp as wcsnicmp; // sdk alias
// ==== end port externs ====

// ==== port resolve: wine debug channels (generated) ====
pub type __wine_debug_class = ::core::ffi::c_int; // enum, wine/debug.h
#[repr(C)]
pub struct __wine_debug_channel { // wine/debug.h
    pub flags: ::core::ffi::c_uchar,
    pub name: [::core::ffi::c_char; 15],
}
pub static mut __wine_dbch_htmlhelp: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x68\x74\x6d\x6c\x68\x65\x6c\x70\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch___default: *mut __wine_debug_channel =
    unsafe { &raw mut __wine_dbch_htmlhelp };
// ==== end wine debug channels ====

// ==== port resolve: INITGUID storage (generated) ====
#[no_mangle]
pub static CLSID_ITStorage: GUID = GUID { Data1: 0x5d02926a, Data2: 0x212e, Data3: 0x11d0, Data4: [0x9d, 0xf9, 0x00, 0xa0, 0xc9, 0x22, 0xe6, 0xec] };
#[no_mangle]
pub static IID_IITStorage: GUID = GUID { Data1: 0x88cc31de, Data2: 0x27ab, Data3: 0x11d0, Data4: [0x9d, 0xf9, 0x00, 0xa0, 0xc9, 0x22, 0xe6, 0xec] };
// ==== end INITGUID storage ====

// ==== port macros: SDK header macros, lowered from the preprocessor's own expansion (generated -- re-run `rustconv port macros`) ====
#[macro_export] macro_rules! IsEqualIID { ($p0:expr, $p1:expr $(,)?) => { (((memcmp((($p0) as _), (($p1) as _), ((core::mem::size_of::<GUID>()) as _))) as isize == 0) as c_int) }; } // gen:aa85287a8771
#[macro_export] macro_rules! MAKELPARAM { ($p0:expr, $p1:expr $(,)?) => { (((((((((((((($p0) as DWORD_PTR) & 0xffff)) as WORD)) as DWORD) | (((((((($p1) as DWORD_PTR) & 0xffff)) as WORD)) as DWORD) << 16))) as LONG)) as DWORD)) as LPARAM) }; } // gen:b08956c0c0dd
pub const CLASS_E_CLASSNOTAVAILABLE: HRESULT = ((0x80040111u32) as HRESULT); // gen:1197fd83f980
pub const CW_USEDEFAULT: c_int = ((0x80000000u32) as c_int); // gen:5affe1df4577
pub const E_NOINTERFACE: HRESULT = ((0x80004002u32) as HRESULT); // gen:80daa5b2ffa6
pub const E_NOTIMPL: HRESULT = ((0x80004001u32) as HRESULT); // gen:cbf314acc21c
pub const E_OUTOFMEMORY: HRESULT = ((0x8007000Eu32) as HRESULT); // gen:98bee37aa995
pub const HINST_COMMCTRL: HINSTANCE = (((-(1 as c_int))) as HINSTANCE); // gen:a6c45d7d41a3
pub const HWND_TOP: HWND = 0x0usize as HWND; // gen:1312707d72c6
pub const IDC_ARROW: ULONG_PTR = ((((32512) as WORD)) as ULONG_PTR); // gen:1fd690149ef3
pub const IDC_SIZEWE: ULONG_PTR = ((((32644) as WORD)) as ULONG_PTR); // gen:7a63172973d4
pub const IDI_APPLICATION: ULONG_PTR = ((((32512) as WORD)) as ULONG_PTR); // gen:77dc2730459e
#[inline] // gen:ceb1a69e47c2
pub unsafe fn IEnumSTATSTG_Next(This: *mut IEnumSTATSTG, celt: ULONG, rgelt: *mut STATSTG, pceltFetched: *mut ULONG) -> HRESULT { ((*(*This).lpVtbl).Next.unwrap_unchecked())(This, celt, rgelt, pceltFetched) } // widl C wrapper
#[inline] // gen:442212abd767
pub unsafe fn IEnumSTATSTG_Release(This: *mut IEnumSTATSTG) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:d13790a3915c
pub unsafe fn IITStorage_Release(This: *mut IITStorage) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:ebb3dbc896c4
pub unsafe fn IITStorage_StgOpenStorage(This: *mut IITStorage, pwcsName: *const WCHAR, pstgPriority: *mut IStorage, grfMode: DWORD, snbExclude: SNB, reserved: DWORD, ppstgOpen: *mut *mut IStorage) -> HRESULT { ((*(*This).lpVtbl).StgOpenStorage.unwrap_unchecked())(This, pwcsName, pstgPriority, grfMode, snbExclude, reserved, ppstgOpen) } // widl C wrapper
pub const INVALID_FILE_ATTRIBUTES: DWORD = (((-(1 as c_int))) as DWORD); // gen:da773c86944d
#[inline] // gen:1c62146fe9c9
pub unsafe fn IOleClientSite_AddRef(This: *mut IOleClientSite) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:8b97da3aa306
pub unsafe fn IOleClientSite_QueryInterface(This: *mut IOleClientSite, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:67097c59366f
pub unsafe fn IOleClientSite_Release(This: *mut IOleClientSite) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:a1ced08e3f99
pub unsafe fn IOleInPlaceFrame_AddRef(This: *mut IOleInPlaceFrame) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:dc210048bda9
pub unsafe fn IOleInPlaceObject_Release(This: *mut IOleInPlaceObject) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:9d788885ba79
pub unsafe fn IOleInPlaceObject_SetObjectRects(This: *mut IOleInPlaceObject, lprcPosRect: LPCRECT, lprcClipRect: LPCRECT) -> HRESULT { ((*(*This).lpVtbl).SetObjectRects.unwrap_unchecked())(This, lprcPosRect, lprcClipRect) } // widl C wrapper
#[inline] // gen:42f957ad6d3a
pub unsafe fn IOleInPlaceSite_OnInPlaceDeactivate(This: *mut IOleInPlaceSite) -> HRESULT { ((*(*This).lpVtbl).OnInPlaceDeactivate.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:1dd2d64668b4
pub unsafe fn IOleInPlaceSite_Release(This: *mut IOleInPlaceSite) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:5d4f9f3e0d59
pub unsafe fn IOleObject_DoVerb(This: *mut IOleObject, iVerb: LONG, lpmsg: LPMSG, pActiveSite: *mut IOleClientSite, lindex: LONG, hwndParent: HWND, lprcPosRect: LPCRECT) -> HRESULT { ((*(*This).lpVtbl).DoVerb.unwrap_unchecked())(This, iVerb, lpmsg, pActiveSite, lindex, hwndParent, lprcPosRect) } // widl C wrapper
#[inline] // gen:bf3b58142347
pub unsafe fn IOleObject_QueryInterface(This: *mut IOleObject, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:ad39217e203d
pub unsafe fn IOleObject_Release(This: *mut IOleObject) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:3b94ba76b0f2
pub unsafe fn IOleObject_SetClientSite(This: *mut IOleObject, pClientSite: *mut IOleClientSite) -> HRESULT { ((*(*This).lpVtbl).SetClientSite.unwrap_unchecked())(This, pClientSite) } // widl C wrapper
#[inline] // gen:c9b331d30869
pub unsafe fn IStorage_AddRef(This: *mut IStorage) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:26245d5cf379
pub unsafe fn IStorage_EnumElements(This: *mut IStorage, reserved1: DWORD, reserved2: *mut ::core::ffi::c_void, reserved3: DWORD, ppenum: *mut *mut IEnumSTATSTG) -> HRESULT { ((*(*This).lpVtbl).EnumElements.unwrap_unchecked())(This, reserved1, reserved2, reserved3, ppenum) } // widl C wrapper
#[inline] // gen:3a0975db5f72
pub unsafe fn IStorage_OpenStorage(This: *mut IStorage, pwcsName: LPCOLESTR, pstgPriority: *mut IStorage, grfMode: DWORD, snbExclude: SNB, reserved: DWORD, ppstg: *mut *mut IStorage) -> HRESULT { ((*(*This).lpVtbl).OpenStorage.unwrap_unchecked())(This, pwcsName, pstgPriority, grfMode, snbExclude, reserved, ppstg) } // widl C wrapper
#[inline] // gen:f71eab8c5ed0
pub unsafe fn IStorage_OpenStream(This: *mut IStorage, pwcsName: LPCOLESTR, reserved1: *mut ::core::ffi::c_void, grfMode: DWORD, reserved2: DWORD, ppstm: *mut *mut IStream) -> HRESULT { ((*(*This).lpVtbl).OpenStream.unwrap_unchecked())(This, pwcsName, reserved1, grfMode, reserved2, ppstm) } // widl C wrapper
#[inline] // gen:03ba0b2f93c4
pub unsafe fn IStorage_Release(This: *mut IStorage) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:57df1036880d
pub unsafe fn IStream_Read(This: *mut IStream, pv: *mut ::core::ffi::c_void, cb: ULONG, pcbRead: *mut ULONG) -> HRESULT { ((*(*This).lpVtbl).Read.unwrap_unchecked())(This, pv, cb, pcbRead) } // widl C wrapper
#[inline] // gen:41d6f1edc6ec
pub unsafe fn IStream_Release(This: *mut IStream) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:74bd0263bdaf
pub unsafe fn IStream_Seek(This: *mut IStream, dlibMove: LARGE_INTEGER, dwOrigin: DWORD, plibNewPosition: *mut ULARGE_INTEGER) -> HRESULT { ((*(*This).lpVtbl).Seek.unwrap_unchecked())(This, dlibMove, dwOrigin, plibNewPosition) } // widl C wrapper
#[inline] // gen:6ad0b58c268c
pub unsafe fn IUnknown_AddRef(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:14a7455cf652
pub unsafe fn IWebBrowser2_ExecWB(This: *mut IWebBrowser2, cmdID: OLECMDID, cmdexecopt: OLECMDEXECOPT, pvaIn: *mut VARIANT, pvaOut: *mut VARIANT) -> HRESULT { ((*(*This).lpVtbl).ExecWB.unwrap_unchecked())(This, cmdID, cmdexecopt, pvaIn, pvaOut) } // widl C wrapper
#[inline] // gen:e19db43fa33b
pub unsafe fn IWebBrowser2_GoBack(This: *mut IWebBrowser2) -> HRESULT { ((*(*This).lpVtbl).GoBack.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:93679f4e4965
pub unsafe fn IWebBrowser2_GoForward(This: *mut IWebBrowser2) -> HRESULT { ((*(*This).lpVtbl).GoForward.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:b453e4976bcd
pub unsafe fn IWebBrowser2_GoHome(This: *mut IWebBrowser2) -> HRESULT { ((*(*This).lpVtbl).GoHome.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:b4e5fac2f7d6
pub unsafe fn IWebBrowser2_GoSearch(This: *mut IWebBrowser2) -> HRESULT { ((*(*This).lpVtbl).GoSearch.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:86803118f818
pub unsafe fn IWebBrowser2_Navigate2(This: *mut IWebBrowser2, URL: *mut VARIANT, Flags: *mut VARIANT, TargetFrameName: *mut VARIANT, PostData: *mut VARIANT, Headers: *mut VARIANT) -> HRESULT { ((*(*This).lpVtbl).Navigate2.unwrap_unchecked())(This, URL, Flags, TargetFrameName, PostData, Headers) } // widl C wrapper
#[inline] // gen:6ed5a06ef417
pub unsafe fn IWebBrowser2_Refresh(This: *mut IWebBrowser2) -> HRESULT { ((*(*This).lpVtbl).Refresh.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:3a80db585fc4
pub unsafe fn IWebBrowser2_Release(This: *mut IWebBrowser2) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:e932b8ff1bff
pub unsafe fn IWebBrowser2_Stop(This: *mut IWebBrowser2) -> HRESULT { ((*(*This).lpVtbl).Stop.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:471585ccff0d
pub unsafe fn IWebBrowser2_get_LocationURL(This: *mut IWebBrowser2, LocationURL: *mut BSTR) -> HRESULT { ((*(*This).lpVtbl).get_LocationURL.unwrap_unchecked())(This, LocationURL) } // widl C wrapper
#[inline] // gen:6f94e6b66185
pub unsafe fn IWebBrowser2_put_Height(This: *mut IWebBrowser2, Height: LONG) -> HRESULT { ((*(*This).lpVtbl).put_Height.unwrap_unchecked())(This, Height) } // widl C wrapper
#[inline] // gen:4c9031b5628f
pub unsafe fn IWebBrowser2_put_Width(This: *mut IWebBrowser2, Width: LONG) -> HRESULT { ((*(*This).lpVtbl).put_Width.unwrap_unchecked())(This, Width) } // widl C wrapper
pub const NOERROR: HRESULT = ((0) as HRESULT); // gen:e8f751a60ae6
pub type REFCLSID = *const CLSID; // gen:4a91e3a9efb2
pub type REFIID = *const IID; // gen:c79168ffaea6
pub const S_FALSE: HRESULT = ((1) as HRESULT); // gen:b1b8213e7dac
pub const S_OK: HRESULT = ((0) as HRESULT); // gen:9969a2c48b97
pub const TVI_LAST: HTREEITEM = (((((-(0xfffe as c_int))) as ULONG_PTR)) as HTREEITEM); // gen:67ea6250a108
pub use crate::{IsEqualIID, MAKELPARAM};
// ==== end SDK header macros ====

// hand-edited, so kept out of the generated block below (generated_items.py); delete to regenerate
// dll/win32/hhctrl.ocx/hhctrl.h:250: header-inline `strdupnAtoW`
#[allow(dead_code)]
#[inline]
pub unsafe fn strdupnAtoW(str: LPCSTR, mut lenA: LONG) -> LPWSTR {
    if str.is_null() {
        return core::ptr::null_mut();
    }

    if lenA > 0 {
        let eos: LPCSTR = memchr((str).cast(), 0, lenA as usize) as LPCSTR;
        if !eos.is_null() {
            lenA = eos.offset_from(str) as LONG;
        }
    }

    let len: DWORD = (MultiByteToWideChar(CP_ACP, 0, str, lenA, core::ptr::null_mut(), 0) + 1) as DWORD;
    let ret: LPWSTR = malloc((len as usize) * core::mem::size_of::<WCHAR>()) as LPWSTR;
    MultiByteToWideChar(CP_ACP, 0, str, lenA, ret, len as i32);
    *ret.add((len - 1) as usize) = 0;

    ret
}

// ==== port macros: the module's own C macros (generated -- `rustconv port macros`) ====
// dll/win32/hhctrl.ocx/hhctrl.h:273: header-inline `strdupAtoW` // gen:1b93d1c9c4e4
#[allow(dead_code)]
#[inline]
pub unsafe fn strdupAtoW(str: LPCSTR) -> LPWSTR {
    strdupnAtoW(str, -1)
}
// dll/win32/hhctrl.ocx/hhctrl.h:278: header-inline `strdupWtoA` // gen:d07c99ae958a
#[allow(dead_code)]
#[inline]
pub unsafe fn strdupWtoA(str: LPCWSTR) -> LPSTR {
    if str.is_null() {
        return core::ptr::null_mut();
    }

    let len: DWORD = WideCharToMultiByte(CP_ACP, 0, str, -1, core::ptr::null_mut(), 0, core::ptr::null_mut(), core::ptr::null_mut()) as DWORD;
    let ret: LPSTR = malloc(len as usize) as LPSTR;
    WideCharToMultiByte(CP_ACP, 0, str, -1, ret, len as i32, core::ptr::null_mut(), core::ptr::null_mut());
    ret
}
// ==== end port macros ====
