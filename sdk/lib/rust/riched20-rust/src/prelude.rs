//! riched20-rust prelude — the single import surface the translated modules use.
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
// C's `int` (the bare C type name; the island spells it c_int).
pub type int = ::core::ffi::c_int;
// C's wint_t (wchar.h): unsigned short on the MSVC/MinGW targets this crate builds for.
pub type wint_t = ::core::ffi::c_ushort;
// windows.h `#define TRUE 1` / `FALSE 0` are C ints (BOOL is c_int); the ntdll-sys glob spells them u32.
pub const TRUE: BOOL = 1;
pub const FALSE: BOOL = 0;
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
pub use win32macros_rust::{ALIGN_UP, ARRAYSIZE, ARRAY_SIZE, ASSERT, C_ASSERT, CopyMemory, DBG_TYPECHECK, DBG_UNREFERENCED_LOCAL_VARIABLE, DPRINT1, DWLP_DLGPROC, DWLP_MSGRESULT, DWLP_USER, ERR_ON, FAILED_UNEXPECTEDLY, FD_SET, FD_ZERO, FIELD_OFFSET, FIXME_ON, GET_WHEEL_DELTA_WPARAM, GET_X_LPARAM, GET_Y_LPARAM, GetAValue, GetBValue, GetGValue, GetRValue, HIBYTE, HIWORD, HRESULT_FROM_WIN32, HandleToUlong, IDE_SET_ADVANCE_PIO_MODE, IDE_SET_DEFAULT_PIO_MODE, IDE_SET_MWDMA_MODE, IDE_SET_SWDMA_MODE, IDE_SET_UDMA_MODE, INVALID_HANDLE_VALUE, IS_INTRESOURCE, InitializeObjectAttributes, IntToPtr, InterlockedCompareExchange, InterlockedCompareExchangePointer, InterlockedDecrement, InterlockedDecrement64, InterlockedExchange, InterlockedExchangePointer, InterlockedIncrement, InterlockedIncrement64, IsContainerPartition, IsEqualGUID, IsFTPartition, IsRecognizedPartition, LANGIDFROMLCID, LOBYTE, LOWORD, LongToHandle, LongToPtr, MAKEINTATOM, MAKEINTRESOURCEA, MAKEINTRESOURCEW, MAKELANGID, MAKELCID, MAKELONG, MAKEWORD, MoveMemory, PAGE_ROUND_UP, PRIMARYLANGID, PtrToInt, PtrToLong, PtrToUint, PtrToUlong, RGB, RGBA, RTL_CONSTANT_STRING, RTL_CONTAINS_FIELD, RTL_FIELD_SIZE, RTL_NUMBER_OF, RTL_NUMBER_OF_FIELD, RTL_SIZEOF_THROUGH_FIELD, RtlCopyMemory, RtlFillMemory, RtlGetProcessHeap, RtlMoveMemory, RtlSecureZeroMemory, RtlZeroMemory, SORTIDFROMLCID, SRB_STATUS, SUBLANGID, SecureZeroMemory, TRACE_ON, UIntToPtr, ULongToHandle, ULongToPtr, UNICODE_NULL, UNIMPLEMENTED_DBGBREAK, UNREACHABLE, UNREFERENCED_PARAMETER, UintToPtr, UlongToHandle, UlongToPtr, WARN_ON, WINE_ERR, WINE_ERR_, WINE_FIXME, WINE_FIXME_, WINE_TRACE, WINE_TRACE_, WINE_WARN, WINE_WARN_, ZeroMemory, __HRESULT_FROM_WIN32, __debugbreak, __p___argc, __p___argv, __p___wargv, __p__environ, __p__pgmptr, __p__wenviron, __p__wpgmptr, __wine_dprintf, __wine_is_debug_on, _byteswap_uint64, _byteswap_ulong, _byteswap_ushort, _countof, debugstr_a, debugstr_an, debugstr_fourcc, debugstr_guid, debugstr_variant, debugstr_vt, debugstr_w, debugstr_wn, heap_alloc, heap_alloc_zero, heap_calloc, heap_free, heap_realloc, iswalnum, iswalpha, iswcntrl, iswdigit, iswgraph, iswlower, iswprint, iswpunct, iswspace, iswupper, iswxdigit, lrintf, strlenW, tolowerW, wide_bytes, wine_dbgstr_a, wine_dbgstr_fourcc, wine_dbgstr_guid, wine_dbgstr_longlong, wine_dbgstr_point, wine_dbgstr_rect, wine_dbgstr_variant, wine_dbgstr_vt, wine_dbgstr_w};

// The island re-exports the base NT identity: pub use ntdll_sys::nt::*;

// ==== port variadic: C-variadic entry points, va_entry! thunks in the crate's src/va_entries.rs (generated -- `rustconv port integrate`) ====
extern "C" {
    pub fn ME_StreamOutPrint(pStream: *mut ME_OutStream, format: *const i8, ...) -> BOOL;
}
// ==== end port variadic ====

// ==== port resolve: tree consensus (generated -- re-run `rustconv port resolve`) ====
pub const DATADIR_GET: tagDATADIR = tagDATADIR_DATADIR_GET; // island enum // gen:cde7ea7dbef4
pub const INT_MAX: u32 = 2147483647; // comctl32-rust/src/prelude.rs // gen:e4589e538318
pub const LANG_USER_DEFAULT: u32 = 1024; // arp-rust/src/prelude.rs // gen:a9e42c89e747
pub const LONG_MAX: u32 = 2147483647; // d3dwine-rust/src/prelude.rs // gen:46bdf5305e2d
pub const TXTBACK_OPAQUE: _TXTBACKSTYLE = _TXTBACKSTYLE_TXTBACK_OPAQUE; // island enum // gen:df3199711dc2
pub const TXTBACK_TRANSPARENT: _TXTBACKSTYLE = _TXTBACKSTYLE_TXTBACK_TRANSPARENT; // island enum // gen:c99ff347c24a
pub const TXTNS_FITTOCONTENT: TXTNATURALSIZE = TXTNATURALSIZE_TXTNS_FITTOCONTENT; // island enum // gen:86579f853a73
pub const TXTVIEW_ACTIVE: TXTVIEW = TXTVIEW_TXTVIEW_ACTIVE; // island enum // gen:00170030b3e5
pub const TXTVIEW_INACTIVE: TXTVIEW = TXTVIEW_TXTVIEW_INACTIVE; // island enum // gen:fadab01043e2
pub const TYMED_ENHMF: tagTYMED = tagTYMED_TYMED_ENHMF; // island enum // gen:7281da02c3aa
pub const TYMED_GDI: tagTYMED = tagTYMED_TYMED_GDI; // island enum // gen:c95301a4859f
pub const TYMED_HGLOBAL: tagTYMED = tagTYMED_TYMED_HGLOBAL; // island enum // gen:5566862d27f7
pub const TYMED_NULL: tagTYMED = tagTYMED_TYMED_NULL; // island enum // gen:a414cbefb326
pub const USHRT_MAX: u32 = 65535; // calc-rust/src/prelude.rs // gen:bd2e945a04d2
pub const VT_BYREF: u16 = 16384; // oleaut32-rust/src/consts.rs // gen:fef12dda33a6
pub const VT_UNKNOWN: u16 = 13; // mf-rust/src/prelude.rs // gen:e39bfb010e19
pub const __WINE_DBCL_TRACE: __wine_debug_class = 3; // activeds-rust/src/prelude.rs // gen:845fcd2ce5ae
pub const diCell: ME_DIType = ME_DIType_diCell; // island enum // gen:0dc3803fa341
pub const diParagraph: ME_DIType = ME_DIType_diParagraph; // island enum // gen:6d31deb2b596
pub const diRun: ME_DIType = ME_DIType_diRun; // island enum // gen:605c67854c15
pub const diRunOrParagraphOrEnd: ME_DIType = ME_DIType_diRunOrParagraphOrEnd; // island enum // gen:35e2ae4f641e
pub const diRunOrStartRow: ME_DIType = ME_DIType_diRunOrStartRow; // island enum // gen:0d2a52b45e23
pub const diStartRow: ME_DIType = ME_DIType_diStartRow; // island enum // gen:1cbbabbcb53d
pub const diStartRowOrParagraph: ME_DIType = ME_DIType_diStartRowOrParagraph; // island enum // gen:11dd0d68761a
pub const diStartRowOrParagraphOrEnd: ME_DIType = ME_DIType_diStartRowOrParagraphOrEnd; // island enum // gen:a9df00de5dab
pub const diTextEnd: ME_DIType = ME_DIType_diTextEnd; // island enum // gen:c4e8588c7ee4
pub const diTextStart: ME_DIType = ME_DIType_diTextStart; // island enum // gen:e2523d602144
pub const stDocument: ME_SelectionType = ME_SelectionType_stDocument; // island enum // gen:fb5ba20b7670
pub const stLine: ME_SelectionType = ME_SelectionType_stLine; // island enum // gen:5f1322ea3aad
pub const stParagraph: ME_SelectionType = ME_SelectionType_stParagraph; // island enum // gen:ee9be991085d
pub const stPosition: ME_SelectionType = ME_SelectionType_stPosition; // island enum // gen:ab7952f5d660
pub const stWord: ME_SelectionType = ME_SelectionType_stWord; // island enum // gen:863fe130cf85
pub const tomApplyLater: tagTomConstants = tagTomConstants_tomApplyLater; // island enum // gen:ae146b9b1dd8
pub const tomApplyNow: tagTomConstants = tagTomConstants_tomApplyNow; // island enum // gen:406431cbd105
pub const tomAutoColor: tagTomConstants = tagTomConstants_tomAutoColor; // island enum // gen:7cdcee13c2fe
pub const tomCacheParms: tagTomConstants = tagTomConstants_tomCacheParms; // island enum // gen:408dab825dff
pub const tomCharacter: tagTomConstants = tagTomConstants_tomCharacter; // island enum // gen:060f4bbe6e64
pub const tomDefault: tagTomConstants = tagTomConstants_tomDefault; // island enum // gen:20c9a658060f
pub const tomEnd: tagTomConstants = tagTomConstants_tomEnd; // island enum // gen:813db82007b0
pub const tomFalse: tagTomConstants = tagTomConstants_tomFalse; // island enum // gen:9d141eb4fc89
pub const tomMove: tagTomConstants = tagTomConstants_tomMove; // island enum // gen:cd1128460672
pub const tomResume: tagTomConstants = tagTomConstants_tomResume; // island enum // gen:a7c6749e856c
pub const tomStart: tagTomConstants = tagTomConstants_tomStart; // island enum // gen:0c9768abdd97
pub const tomStory: tagTomConstants = tagTomConstants_tomStory; // island enum // gen:c3b2028e9073
pub const tomSuspend: tagTomConstants = tagTomConstants_tomSuspend; // island enum // gen:bc62c5140f95
pub const tomToggle: tagTomConstants = tagTomConstants_tomToggle; // island enum // gen:d42d7b1be869
pub const tomTrackParms: tagTomConstants = tagTomConstants_tomTrackParms; // island enum // gen:052aa9a9b0b1
pub const tomTrue: tagTomConstants = tagTomConstants_tomTrue; // island enum // gen:41acb73d17fe
pub const tomUndefined: tagTomConstants = tagTomConstants_tomUndefined; // island enum // gen:4072f4444b3d
pub const tomUnknownStory: tagTomConstants = tagTomConstants_tomUnknownStory; // island enum // gen:8d01d5bae13b
pub const tomUsePoints: tagTomConstants = tagTomConstants_tomUsePoints; // island enum // gen:57c4fc199e29
pub const tomUseTwips: tagTomConstants = tagTomConstants_tomUseTwips; // island enum // gen:32c49e2d3dcb
pub const umAddBackToUndo: ME_UndoMode = ME_UndoMode_umAddBackToUndo; // island enum // gen:403a72ba9122
pub const umAddToRedo: ME_UndoMode = ME_UndoMode_umAddToRedo; // island enum // gen:8d2190774bbd
pub const umAddToUndo: ME_UndoMode = ME_UndoMode_umAddToUndo; // island enum // gen:909da27cf790
pub const umIgnore: ME_UndoMode = ME_UndoMode_umIgnore; // island enum // gen:191c8e90eaed
pub const undoActive: ME_UndoControlState = ME_UndoControlState_undoActive; // island enum // gen:69ce92f50b80
pub const undoDisabled: ME_UndoControlState = ME_UndoControlState_undoDisabled; // island enum // gen:427c9c7e378e
pub const undoSuspended: ME_UndoControlState = ME_UndoControlState_undoSuspended; // island enum // gen:3f51dc5d7605
pub const undo_delete_run: undo_type = undo_type_undo_delete_run; // island enum // gen:5942a05747c7
pub const undo_end_transaction: undo_type = undo_type_undo_end_transaction; // island enum // gen:ca2c4c353318
pub const undo_insert_run: undo_type = undo_type_undo_insert_run; // island enum // gen:d2de33ccc27a
pub const undo_join_paras: undo_type = undo_type_undo_join_paras; // island enum // gen:fa0d6e0c291f
pub const undo_potential_end_transaction: undo_type = undo_type_undo_potential_end_transaction; // island enum // gen:cc42cffabb9d
pub const undo_set_char_fmt: undo_type = undo_type_undo_set_char_fmt; // island enum // gen:7f789a14bf68
pub const undo_set_para_fmt: undo_type = undo_type_undo_set_para_fmt; // island enum // gen:0d3cc9328d61
pub const undo_split_para: undo_type = undo_type_undo_split_para; // island enum // gen:d4e1713493bf
extern "C" {
    pub fn __wine_dbg_get_channel_flags(channel: *mut __wine_debug_channel) -> ::core::ffi::c_uchar; // winegdi-rust/src/types_i386.rs // gen:87d449b869a7
    pub fn _assert(message: *const i8, file: *const i8, line: u32); // comctl32-rust/src/prelude.rs // gen:babfe4f9f3dc
    pub fn abs(x: i32) -> i32; // charmap-rust/src/prelude.rs // gen:0d23679e353a
    pub fn bsearch( key: *const c_void, base: *const c_void, nmemb: usize, size: usize, compar: Option<unsafe extern "C" fn(*const c_void, *const c_void) -> i32>, ) -> *mut c_void; // evr-rust/src/prelude.rs // gen:e735ea7b3337
    pub fn calloc(arg1: ::core::ffi::c_uint, arg2: ::core::ffi::c_uint) -> *mut ::core::ffi::c_void; // msvcrt-sys/src/bindgen_i386.rs // gen:d3193c100ce5
    pub fn free(p: *mut c_void); // activeds-rust/src/prelude.rs // gen:0ad441c3c230
    pub fn isalnum(c: i32) -> i32; // cmd-rust/src/prelude.rs // gen:e6acc01ed9c4
    pub fn isalpha(c: i32) -> i32; // cmd-rust/src/prelude.rs // gen:81307123678d
    pub fn isdigit(c: i32) -> i32; // arp-rust/src/prelude.rs // gen:98c05ad9bc93
    pub fn isupper(c: i32) -> i32; // cnt-ctype/src/lib.rs // gen:a911be029e38
    pub fn isxdigit(c: i32) -> i32; // arp-rust/src/prelude.rs // gen:e0fbb3c5fdfc
    pub fn malloc(size: usize) -> *mut c_void; // activeds-rust/src/prelude.rs // gen:86a212c6fd14
    pub fn realloc(p: *mut c_void, size: usize) -> *mut c_void; // activeds-rust/src/prelude.rs // gen:ce18447a16eb
    pub fn ros_dbg_log( cls: ::core::ffi::c_uint, ch: *mut __wine_debug_channel, file: *const ::core::ffi::c_char, func: *const ::core::ffi::c_char, line: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ... ) -> ::core::ffi::c_int; // winegdi-rust/src/types_i386.rs // gen:3291f684b033
    pub fn strdup(s: *const c_char) -> *mut c_char; // crt-shared-rust/src/prelude.rs // gen:edf6026ca4a7
    #[link_name = "_snwprintf"]
    pub fn swprintf(s: *mut u16, n: usize, fmt: *const u16, ...) -> c_int; // credui-rust/src/prelude.rs // gen:1be472052f3d
    pub fn tolower(c: c_int) -> c_int; // cmd-rust/src/prelude.rs // gen:a39b275333a1
    pub fn wcscmp(a: *const u16, b: *const u16) -> c_int; // apphelp-rust/src/prelude.rs // gen:6f1e26b8a292
    pub fn wsprintfW(arg1: LPWSTR, arg2: LPCWSTR, ...) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:4bffac11aa02
    pub static GUID_NULL: IID;
    pub fn towupper(c: wint_t) -> wint_t;
    pub fn vsnprintf(buf: *mut c_char, n: usize, fmt: *const c_char, ap: va_list) -> c_int; // evr-rust/src/types_amd64.rs // gen:baf72c332eee
}
extern "system" {
    pub fn BeginPaint(arg1: HWND, arg2: LPPAINTSTRUCT) -> HDC; // aclui-rust/src/types_i386.rs // gen:378b50814f67
    pub fn ClientToScreen(arg1: HWND, arg2: LPPOINT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:c97a37b41925
    pub fn CreateCaret( arg1: HWND, arg2: HBITMAP, arg3: ::core::ffi::c_int, arg4: ::core::ffi::c_int, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:aaa9cbaf1f72
    pub fn CreateCompatibleDC(hdc: HDC) -> HDC; // aclui-rust/src/types_i386.rs // gen:791328af02e4
    pub fn CreateDIBitmap( hdc: HDC, pbmih: *const BITMAPINFOHEADER, fdwInit: DWORD, pvInit: *const ::core::ffi::c_void, pbmi: *const BITMAPINFO, uUsage: UINT, ) -> HBITMAP; // aclui-rust/src/types_i386.rs // gen:1e2acd036855
    pub fn CreateFontIndirectW(arg1: *const LOGFONTW) -> HFONT; // aclui-rust/src/types_i386.rs // gen:6613fc3d512a
    pub fn CreatePen(arg1: ::core::ffi::c_int, arg2: ::core::ffi::c_int, arg3: COLORREF) -> HPEN; // aclui-rust/src/types_i386.rs // gen:11217e7ea3e1
    pub fn CreateRectRgn( arg1: ::core::ffi::c_int, arg2: ::core::ffi::c_int, arg3: ::core::ffi::c_int, arg4: ::core::ffi::c_int, ) -> HRGN; // aclui-rust/src/types_i386.rs // gen:c0a65bdcc8c6
    pub fn CreateRectRgnIndirect(arg1: LPCRECT) -> HRGN; // aclui-rust/src/types_i386.rs // gen:7bbf35bcadff
    pub fn CreateSolidBrush(arg1: COLORREF) -> HBRUSH; // aclui-rust/src/types_i386.rs // gen:d5d302ae374f
    pub fn DefWindowProcW(arg1: HWND, arg2: UINT, arg3: WPARAM, arg4: LPARAM) -> LRESULT; // aclui-rust/src/types_i386.rs // gen:aca94375b75d
    pub fn DeleteDC(arg1: HDC) -> BOOL; // aclui-rust/src/types_i386.rs // gen:879520c6bc24
    pub fn DeleteObject(arg1: HGDIOBJ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:000f9d795415
    pub fn DestroyCaret() -> BOOL; // aclui-rust/src/types_i386.rs // gen:55eb649fcefe
    pub fn DestroyMenu(arg1: HMENU) -> BOOL; // aclui-rust/src/types_i386.rs // gen:5f33e0f590fb
    pub fn DisableThreadLibraryCalls(arg1: HMODULE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:111127023c7f
    pub fn EnableScrollBar(arg1: HWND, arg2: UINT, arg3: UINT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:1a28b5e40c6a
    pub fn EndPaint(arg1: HWND, arg2: *const PAINTSTRUCT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:18adc222a446
    pub fn EqualRect(arg1: LPCRECT, arg2: LPCRECT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:6bbe709f7fac
    pub fn ExtCreatePen( iPenStyle: DWORD, cWidth: DWORD, plbrush: *const LOGBRUSH, cStyle: DWORD, pstyle: *const DWORD, ) -> HPEN; // aclui-rust/src/types_i386.rs // gen:14bd6dea203e
    pub fn ExtSelectClipRgn(arg1: HDC, arg2: HRGN, arg3: ::core::ffi::c_int) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:f71ced1c6e8a
    pub fn ExtTextOutW( hdc: HDC, x: ::core::ffi::c_int, y: ::core::ffi::c_int, options: UINT, lprect: *const RECT, lpString: LPCWSTR, c: UINT, lpDx: *const INT, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:4b6ac83351df
    pub fn FillRect(arg1: HDC, arg2: LPCRECT, arg3: HBRUSH) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:b5824b2fd432
    pub fn FrameRect(arg1: HDC, arg2: LPCRECT, arg3: HBRUSH) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:e9216733938e
    pub fn GetACP() -> UINT; // desk-rust/src/types_i386.rs // gen:5a3b24df4650
    pub fn GetCPInfo(arg1: UINT, arg2: LPCPINFO) -> BOOL; // desk-rust/src/types_i386.rs // gen:897ad4d7b806
    pub fn GetCPInfoExW(arg1: UINT, arg2: DWORD, arg3: LPCPINFOEXW) -> BOOL; // desk-rust/src/types_i386.rs // gen:99ec3af180b6
    pub fn GetClientRect(arg1: HWND, arg2: LPRECT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:ef10fc0cc6f5
    pub fn GetClipRgn(arg1: HDC, arg2: HRGN) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:f1bea2ca490a
    pub fn GetCursorPos(arg1: LPPOINT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:4ebf9f96bef7
    pub fn GetDC(arg1: HWND) -> HDC; // aclui-rust/src/types_i386.rs // gen:39c5b894d19a
    pub fn GetDeviceCaps(arg1: HDC, arg2: ::core::ffi::c_int) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:6d490a0cfd9b
    pub fn GetDlgItem(arg1: HWND, arg2: ::core::ffi::c_int) -> HWND; // aclui-rust/src/types_i386.rs // gen:102d2f98c4f8
    pub fn GetDoubleClickTime() -> UINT; // aclui-rust/src/types_i386.rs // gen:d936b31bb701
    pub fn GetEnhMetaFileBits(hEMF: HENHMETAFILE, nSize: UINT, lpData: LPBYTE) -> UINT; // aclui-rust/src/types_i386.rs // gen:8710e738f2b7
    pub fn GetEnhMetaFileHeader( hemf: HENHMETAFILE, nSize: UINT, lpEnhMetaHeader: LPENHMETAHEADER, ) -> UINT; // aclui-rust/src/types_i386.rs // gen:3d914269480d
    pub fn GetKeyState(arg1: ::core::ffi::c_int) -> SHORT; // aclui-rust/src/types_i386.rs // gen:39ec0894e330
    pub fn GetKeyboardLayout(arg1: DWORD) -> HKL; // aclui-rust/src/types_i386.rs // gen:3659a87a3b6a
    pub fn GetLastError() -> DWORD; // aclui-rust/src/types_i386.rs // gen:50e246193424
    pub fn GetMessageTime() -> LONG; // aclui-rust/src/types_i386.rs // gen:d68457b422c7
    pub fn GetOEMCP() -> UINT; // desk-rust/src/types_i386.rs // gen:96216904a1ad
    pub fn GetObjectW(h: HANDLE, c: ::core::ffi::c_int, pv: LPVOID) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:aec63b366473
    pub fn GetParent(arg1: HWND) -> HWND; // aclui-rust/src/types_i386.rs // gen:b32eec491703
    pub fn GetStockObject(arg1: ::core::ffi::c_int) -> HGDIOBJ; // aclui-rust/src/types_i386.rs // gen:8772d4db357e
    pub fn GetSysColor(arg1: ::core::ffi::c_int) -> DWORD; // aclui-rust/src/types_i386.rs // gen:c9941b9f7982
    pub fn GetSysColorBrush(arg1: ::core::ffi::c_int) -> HBRUSH; // aclui-rust/src/types_i386.rs // gen:eadd433c79a8
    pub fn GetSystemDefaultLCID() -> LCID; // desk-rust/src/types_i386.rs // gen:fa2baee89b17
    pub fn GetSystemMetrics(arg1: ::core::ffi::c_int) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:33a0dab07dca
    pub fn GetTextExtentExPointW( hdc: HDC, lpszString: LPCWSTR, cchString: ::core::ffi::c_int, nMaxExtent: ::core::ffi::c_int, lpnFit: LPINT, lpnDx: LPINT, lpSize: LPSIZE, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:d2c0e8e607cf
    pub fn GetTextExtentPoint32W( hdc: HDC, lpString: LPCWSTR, c: ::core::ffi::c_int, psizl: LPSIZE, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:567e7d0e7c2d
    pub fn GetTextExtentPointW( hdc: HDC, lpString: LPCWSTR, c: ::core::ffi::c_int, lpsz: LPSIZE, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:6f10bf4d47f4
    pub fn GetTextMetricsW(arg1: HDC, arg2: LPTEXTMETRICW) -> BOOL; // aclui-rust/src/types_i386.rs // gen:8da3730fd8d4
    pub fn GetUpdateRect(arg1: HWND, arg2: LPRECT, arg3: BOOL) -> BOOL; // aclui-rust/src/types_i386.rs // gen:be3b13f522a5
    pub fn GetUserDefaultLangID() -> LANGID; // desk-rust/src/types_i386.rs // gen:1971fa04c5c7
    pub fn GetVersion() -> DWORD; // aclui-rust/src/types_i386.rs // gen:4652a0b3e9c8
    #[cfg_attr(target_arch = "x86", link_name = "GetWindowLongW")]
    pub fn GetWindowLongPtrW(hWnd: HWND, nIndex: INT) -> LONG_PTR; // charmap-rust/src/prelude.rs // gen:79545aae4953
    pub fn GetWindowLongW(arg1: HWND, arg2: ::core::ffi::c_int) -> LONG; // aclui-rust/src/types_i386.rs // gen:f8e45f883779
    pub fn GlobalAlloc(arg1: UINT, arg2: SIZE_T) -> HGLOBAL; // aclui-rust/src/types_i386.rs // gen:11e043ac3ce1
    pub fn GlobalFree(arg1: HGLOBAL) -> HGLOBAL; // aclui-rust/src/types_i386.rs // gen:02a360224daf
    pub fn GlobalLock(arg1: HGLOBAL) -> LPVOID; // aclui-rust/src/types_i386.rs // gen:d2174921f32f
    pub fn GlobalReAlloc(arg1: HGLOBAL, arg2: SIZE_T, arg3: UINT) -> HGLOBAL; // aclui-rust/src/types_i386.rs // gen:4dcfc98c8342
    pub fn GlobalSize(arg1: HGLOBAL) -> SIZE_T; // aclui-rust/src/types_i386.rs // gen:fd5f06ab96e4
    pub fn GlobalUnlock(arg1: HGLOBAL) -> BOOL; // aclui-rust/src/types_i386.rs // gen:004d9f695d6d
    pub fn HideCaret(arg1: HWND) -> BOOL; // aclui-rust/src/types_i386.rs // gen:38680f3832e6
    pub fn ImmGetCompositionStringW( hIMC: HIMC, dwIndex: DWORD, lpBuf: LPVOID, dwBufLen: DWORD, ) -> LONG; // cicero-rust/src/types_i386.rs // gen:113b9f6b8cfb
    pub fn ImmGetContext(hWnd: HWND) -> HIMC; // cicero-rust/src/types_i386.rs // gen:676b2d9400bb
    pub fn ImmIsIME(hKL: HKL) -> BOOL; // cicero-rust/src/types_i386.rs // gen:ad7bf63892a7
    pub fn ImmLockIMC(hIMC: HIMC) -> LPINPUTCONTEXT; // cicero-rust/src/types_i386.rs // gen:a2ab1abacbb0
    pub fn ImmNotifyIME(hIMC: HIMC, dwAction: DWORD, dwIndex: DWORD, dwValue: DWORD_PTR) -> BOOL; // cicero-rust/src/types_i386.rs // gen:c38159f0ff48
    pub fn ImmReleaseContext(hWnd: HWND, hIMC: HIMC) -> BOOL; // cicero-rust/src/types_i386.rs // gen:65b6476dcd16
    pub fn ImmSetCompositionFontW(hIMC: HIMC, lplf: LPLOGFONTW) -> BOOL; // cicero-rust/src/types_i386.rs // gen:646f77a69dda
    pub fn ImmSetCompositionWindow(hIMC: HIMC, lpCompForm: LPCOMPOSITIONFORM) -> BOOL; // cicero-rust/src/types_i386.rs // gen:de879e9b8505
    pub fn ImmUnlockIMC(hIMC: HIMC) -> BOOL; // cicero-rust/src/types_i386.rs // gen:94630589ee29
    pub fn InflateRect(arg1: LPRECT, arg2: ::core::ffi::c_int, arg3: ::core::ffi::c_int) -> BOOL; // aclui-rust/src/types_i386.rs // gen:9abd4088e245
    pub fn IntersectClipRect( arg1: HDC, arg2: ::core::ffi::c_int, arg3: ::core::ffi::c_int, arg4: ::core::ffi::c_int, arg5: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:263f1f33c87c
    pub fn IntersectRect(arg1: LPRECT, arg2: LPCRECT, arg3: LPCRECT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:63e50b34f63a
    pub fn InvalidateRect(arg1: HWND, arg2: LPCRECT, arg3: BOOL) -> BOOL; // aclui-rust/src/types_i386.rs // gen:614a217ea4ab
    pub fn IsWindowVisible(arg1: HWND) -> BOOL; // aclui-rust/src/types_i386.rs // gen:284c2890a15a
    pub fn KillTimer(arg1: HWND, arg2: UINT_PTR) -> BOOL; // aclui-rust/src/types_i386.rs // gen:ba76aa7174f9
    pub fn LineTo(arg1: HDC, arg2: ::core::ffi::c_int, arg3: ::core::ffi::c_int) -> BOOL; // aclui-rust/src/types_i386.rs // gen:2ca41db96a19
    pub fn LoadCursorW(arg1: HINSTANCE, arg2: LPCWSTR) -> HCURSOR; // aclui-rust/src/types_i386.rs // gen:88639451dc1c
    pub fn LoadRegTypeLib( arg1: *const GUID, arg2: WORD, arg3: WORD, arg4: LCID, arg5: *mut *mut ITypeLib, ) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:ebb4b88a684c
    pub fn MessageBeep(uType: UINT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:89bf78d97355
    pub fn MessageBoxA( hWnd: HWND, lpText: LPCSTR, lpCaption: LPCSTR, uType: UINT, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:779e8d865e63
    pub fn MoveToEx( arg1: HDC, arg2: ::core::ffi::c_int, arg3: ::core::ffi::c_int, arg4: LPPOINT, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:efb447b179a8
    pub fn MulDiv( arg1: ::core::ffi::c_int, arg2: ::core::ffi::c_int, arg3: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:eaeee7dbe282
    pub fn MultiByteToWideChar( arg1: UINT, arg2: DWORD, arg3: LPCSTR, arg4: ::core::ffi::c_int, arg5: LPWSTR, arg6: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:364345b52ec2
    pub fn OffsetRect(arg1: LPRECT, arg2: ::core::ffi::c_int, arg3: ::core::ffi::c_int) -> BOOL; // aclui-rust/src/types_i386.rs // gen:268f21e4edae
    pub fn OleCreateDefaultHandler( clsid: *const CLSID, pUnkOuter: LPUNKNOWN, riid: *const IID, ppvObj: *mut LPVOID, ) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:63a30c9bb27c
    pub fn OleFlushClipboard() -> HRESULT; // aclui-rust/src/types_i386.rs // gen:5fa014d55e7f
    pub fn OleGetClipboard(ppDataObj: *mut *mut IDataObject) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:6c8b8ac78aba
    pub fn OleInitialize(pvReserved: LPVOID) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:9dacd1b074bc
    pub fn OleSetClipboard(arg1: LPDATAOBJECT) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:3f4c373f5e67
    pub fn OleUninitialize(); // aclui-rust/src/types_i386.rs // gen:417889f6b1eb
    pub fn PatBlt( arg1: HDC, arg2: ::core::ffi::c_int, arg3: ::core::ffi::c_int, arg4: ::core::ffi::c_int, arg5: ::core::ffi::c_int, arg6: DWORD, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:77de93b1ebf2
    pub fn PlayEnhMetaFile(arg1: HDC, arg2: HENHMETAFILE, arg3: LPCRECT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:0cce35e3d5cb
    pub fn PostMessageW(arg1: HWND, arg2: UINT, arg3: WPARAM, arg4: LPARAM) -> BOOL; // aclui-rust/src/types_i386.rs // gen:0a9a5cfcc4a2
    pub fn PtInRect(arg1: LPCRECT, arg2: POINT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:a30b09acfd34
    pub fn RectVisible(arg1: HDC, arg2: LPCRECT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:f691d93b0f57
    pub fn RegisterClassA(arg1: *const WNDCLASSA) -> ATOM; // aclui-rust/src/types_i386.rs // gen:c110e5303288
    pub fn RegisterClassW(arg1: *const WNDCLASSW) -> ATOM; // aclui-rust/src/types_i386.rs // gen:a0f3499ecb71
    pub fn RegisterClipboardFormatA(arg1: LPCSTR) -> UINT; // aclui-rust/src/types_i386.rs // gen:49d09c1d2697
    pub fn RegisterClipboardFormatW(arg1: LPCWSTR) -> UINT; // aclui-rust/src/types_i386.rs // gen:d22f8eb6b2db
    pub fn ReleaseCapture() -> BOOL; // aclui-rust/src/types_i386.rs // gen:f65ac03e873d
    pub fn ReleaseDC(arg1: HWND, arg2: HDC) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:0952239cd2d2
    pub fn ReleaseStgMedium(arg1: LPSTGMEDIUM); // aclui-rust/src/types_i386.rs // gen:827070544624
    pub fn ScreenToClient(arg1: HWND, arg2: LPPOINT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:e0b384d622d2
    pub fn ScrollWindowEx( arg1: HWND, arg2: ::core::ffi::c_int, arg3: ::core::ffi::c_int, arg4: LPCRECT, arg5: LPCRECT, arg6: HRGN, arg7: LPRECT, arg8: UINT, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:aaf324f87be8
    pub fn SelectClipRgn(arg1: HDC, arg2: HRGN) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:a49728d1b0b7
    pub fn SelectObject(arg1: HDC, arg2: HGDIOBJ) -> HGDIOBJ; // aclui-rust/src/types_i386.rs // gen:6f8d653c63e8
    pub fn SendMessageW(arg1: HWND, arg2: UINT, arg3: WPARAM, arg4: LPARAM) -> LRESULT; // aclui-rust/src/types_i386.rs // gen:9028b9ea3245
    pub fn SetActiveWindow(arg1: HWND) -> HWND; // aclui-rust/src/types_i386.rs // gen:ab7849d514c0
    pub fn SetBkColor(arg1: HDC, arg2: COLORREF) -> COLORREF; // aclui-rust/src/types_i386.rs // gen:22a8c2b814b1
    pub fn SetBkMode(arg1: HDC, arg2: ::core::ffi::c_int) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:9b06fd5ac7e7
    pub fn SetCapture(hWnd: HWND) -> HWND; // aclui-rust/src/types_i386.rs // gen:6f0f3e8f4f32
    pub fn SetCaretPos(arg1: ::core::ffi::c_int, arg2: ::core::ffi::c_int) -> BOOL; // aclui-rust/src/types_i386.rs // gen:85e13e444896
    pub fn SetCursor(arg1: HCURSOR) -> HCURSOR; // aclui-rust/src/types_i386.rs // gen:2ccc224e8201
    pub fn SetEnhMetaFileBits(nSize: UINT, pb: *const BYTE) -> HENHMETAFILE; // aclui-rust/src/types_i386.rs // gen:6b91686c09b3
    pub fn SetFocus(arg1: HWND) -> HWND; // aclui-rust/src/types_i386.rs // gen:d2a54359119f
    pub fn SetRect( arg1: LPRECT, arg2: ::core::ffi::c_int, arg3: ::core::ffi::c_int, arg4: ::core::ffi::c_int, arg5: ::core::ffi::c_int, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:9d720f054480
    pub fn SetRectEmpty(arg1: LPRECT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:24dd6a6e6d13
    pub fn SetScrollInfo( arg1: HWND, arg2: ::core::ffi::c_int, arg3: LPCSCROLLINFO, arg4: BOOL, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:700e4d4e8342
    pub fn SetScrollPos( arg1: HWND, arg2: ::core::ffi::c_int, arg3: ::core::ffi::c_int, arg4: BOOL, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:afe53cac68b1
    pub fn SetTextAlign(arg1: HDC, arg2: UINT) -> UINT; // aclui-rust/src/types_i386.rs // gen:f07ee72b3f0c
    pub fn SetTextColor(arg1: HDC, arg2: COLORREF) -> COLORREF; // aclui-rust/src/types_i386.rs // gen:fdf2d6a2a524
    pub fn SetTimer(arg1: HWND, arg2: UINT_PTR, arg3: UINT, arg4: TIMERPROC) -> UINT_PTR; // aclui-rust/src/types_i386.rs // gen:4ec7a1ac58ac
    pub fn SetWinMetaFileBits( nSize: UINT, lpMeta16Data: *const BYTE, hdcRef: HDC, lpMFP: *const METAFILEPICT, ) -> HENHMETAFILE; // aclui-rust/src/types_i386.rs // gen:e8768610108a
    #[cfg_attr(target_arch = "x86", link_name = "SetWindowLongW")]
    pub fn SetWindowLongPtrW(hWnd: HWND, nIndex: INT, dwNewLong: LONG_PTR) -> LONG_PTR; // charmap-rust/src/prelude.rs // gen:07cfdf4cb040
    pub fn SetWindowLongW(arg1: HWND, arg2: ::core::ffi::c_int, arg3: LONG) -> LONG; // aclui-rust/src/types_i386.rs // gen:d2848a99266a
    pub fn ShowCaret(arg1: HWND) -> BOOL; // aclui-rust/src/types_i386.rs // gen:87bb3248c105
    pub fn ShowScrollBar(arg1: HWND, arg2: ::core::ffi::c_int, arg3: BOOL) -> BOOL; // aclui-rust/src/types_i386.rs // gen:00f3597efb74
    pub fn StretchBlt( arg1: HDC, arg2: ::core::ffi::c_int, arg3: ::core::ffi::c_int, arg4: ::core::ffi::c_int, arg5: ::core::ffi::c_int, arg6: HDC, arg7: ::core::ffi::c_int, arg8: ::core::ffi::c_int, arg9: ::core::ffi::c_int, arg10: ::core::ffi::c_int, arg11: DWORD, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:5c0e097bf9d2
    pub fn SysAllocString(arg1: *const OLECHAR) -> BSTR; // msctf-rust/src/types_i386.rs // gen:03b4c5b87ae3
    pub fn SysAllocStringByteLen(arg1: LPCSTR, arg2: UINT) -> BSTR; // msctf-rust/src/types_i386.rs // gen:7136119ce302
    pub fn SysAllocStringLen(arg1: *const OLECHAR, ui: UINT) -> BSTR; // msctf-rust/src/types_i386.rs // gen:7656d3e73f6d
    pub fn SysFreeString(arg1: BSTR); // msctf-rust/src/types_i386.rs // gen:08ee99caa9e6
    pub fn SystemParametersInfoW( uiAction: UINT, uiParam: UINT, pvParam: PVOID, fWinIni: UINT, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:4749b0b0b1c0
    pub fn TextOutW( hdc: HDC, x: ::core::ffi::c_int, y: ::core::ffi::c_int, lpString: LPCWSTR, c: ::core::ffi::c_int, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:5fedf58e9991
    pub fn TrackPopupMenu( arg1: HMENU, arg2: UINT, arg3: ::core::ffi::c_int, arg4: ::core::ffi::c_int, arg5: ::core::ffi::c_int, arg6: HWND, arg7: LPCRECT, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:61823a6c41db
    pub fn TranslateCharsetInfo(arg1: PDWORD, arg2: LPCHARSETINFO, arg3: DWORD) -> BOOL; // aclui-rust/src/types_i386.rs // gen:539fd7fd221d
    pub fn UnregisterClassA(arg1: LPCSTR, arg2: HINSTANCE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:d14f916dd30c
    pub fn UnregisterClassW(arg1: LPCWSTR, arg2: HINSTANCE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:840c9d3f3b80
    pub fn UpdateWindow(arg1: HWND) -> BOOL; // aclui-rust/src/types_i386.rs // gen:83f7aad48cfb
    pub fn WideCharToMultiByte( arg1: UINT, arg2: DWORD, arg3: LPCWSTR, arg4: ::core::ffi::c_int, arg5: LPSTR, arg6: ::core::ffi::c_int, arg7: LPCSTR, arg8: LPBOOL, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:0e129f7cfff2
    pub fn lstrcpyA(lpString1: LPSTR, lpString2: LPCSTR) -> LPSTR; // aclui-rust/src/types_i386.rs // gen:035558f8c98c
    pub fn lstrcpyW(lpString1: LPWSTR, lpString2: LPCWSTR) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:eea6eb419b40
    pub fn lstrcpynW(arg1: LPWSTR, arg2: LPCWSTR, arg3: ::core::ffi::c_int) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:0abd4a9770ae
    pub fn lstrlenA(arg1: LPCSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:144411e62218
    pub fn lstrlenW(arg1: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:244f3df56f54
}
// ==== end port resolve ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, RtlUnicodeStringPrintf, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbLengthW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfExW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};
pub use conutils_h::{AnsiText, Binary, CON_STREAM, CON_STREAM_MODE, CON_WRITE_FUNC, ConInitStdStreams, ConInitStdStreamsAndMode, ConMsgPrintf, ConMsgPuts, ConPrintf, ConPrintfV, ConPuts, ConResMsgPrintf, ConResMsgPrintfEx, ConResPrintf, ConResPrintfEx, ConResPrintfV, ConResPuts, ConResPutsEx, ConSetThreadUILanguage, ConStdStreamsSetCacheCodePage, ConStreamGetOSHandle, ConStreamInit, ConStreamInitEx, ConStreamSetCacheCodePage, ConStreamSetMode, ConStreamSetOSHandle, ConStreamWrite, ConWrite, INVALID_CP, K32LoadStringW, PCON_STREAM, StdErr, StdIn, StdOut, UTF16Text, UTF8Text, WideText, csStdErr, csStdIn, csStdOut};
pub use winelist_rust::{list_add_after, list_add_before, list_add_head, list_add_tail, list_count, list_empty, list_head, list_init, list_move_head, list_move_tail, list_next, list_prev, list_remove, list_tail};

// ==== port facts: constants evaluated by clang from the C headers (generated -- `rustconv port resolve`) ====
pub const CFM_ALL: u32 = 0xF800003F; // clang, style.c
pub const CFM_ALL2: u32 = 0xFEFFFFFF; // clang, editor.c
pub const CFM_EFFECTS: i32 = 0x4000003F; // clang, style.c
// ==== end port facts ====

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// range_update_op: c2rust, richole.c
pub type range_update_op = ::core::ffi::c_uint;
// tagME_GlobalDestStruct: c2rust, clipboard.c
#[derive(Copy, Clone)]
#[repr(C)]
pub struct tagME_GlobalDestStruct {
    pub hData: HGLOBAL,
    pub nLength: ::core::ffi::c_int,
}
// tagRTFHashTableEntry: c2rust, reader.c
#[derive(Copy, Clone)]
#[repr(C)]
pub struct tagRTFHashTableEntry {
    pub count: ::core::ffi::c_int,
    pub value: *mut *mut RTFKey,
}
// textfont_prop_id: c2rust, richole.c
pub type textfont_prop_id = ::core::ffi::c_uint;
// tid_t: c2rust, richole.c
pub type tid_t = ::core::ffi::c_uint;
// ==== end port local types ====

// ==== port externs: C functions declared outside the island -- c2rust signature, clang calling convention (generated -- `rustconv port resolve`) ====
extern "C" {
    pub fn sprintf(
        _Dest: *mut ::core::ffi::c_char,
        _Format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int; // para.c
    pub fn strcat(
        _Dest: *mut ::core::ffi::c_char,
        _Source: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char; // writer.c
    pub fn strcmp(
        _Str1: *const ::core::ffi::c_char,
        _Str2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int; // reader.c
    pub fn strlen(_Str: *const ::core::ffi::c_char) -> size_t; // editor.c
    pub fn strncmp(
        _Str1: *const ::core::ffi::c_char,
        _Str2: *const ::core::ffi::c_char,
        _MaxCount: size_t,
    ) -> ::core::ffi::c_int; // editor.c
}
extern "system" {
    pub fn ScriptCPtoX(
        iCP: ::core::ffi::c_int,
        fTrailing: BOOL,
        cChars: ::core::ffi::c_int,
        cGlyphs: ::core::ffi::c_int,
        pwLogClust: *const WORD,
        psva: *const SCRIPT_VISATTR,
        piAdvance: *const ::core::ffi::c_int,
        psa: *const SCRIPT_ANALYSIS,
        piX: *mut ::core::ffi::c_int,
    ) -> HRESULT; // run.c
    pub fn ScriptFreeCache(psc: *mut SCRIPT_CACHE) -> HRESULT; // style.c
    pub fn ScriptItemize(
        pwcInChars: *const WCHAR,
        cInChars: ::core::ffi::c_int,
        cMaxItems: ::core::ffi::c_int,
        psControl: *const SCRIPT_CONTROL,
        psState: *const SCRIPT_STATE,
        pItems: *mut SCRIPT_ITEM,
        pcItems: *mut ::core::ffi::c_int,
    ) -> HRESULT; // wrap.c
    pub fn ScriptLayout(
        cRuns: ::core::ffi::c_int,
        pbLevel: *const BYTE,
        piVisualToLogical: *mut ::core::ffi::c_int,
        piLogicalToVisual: *mut ::core::ffi::c_int,
    ) -> HRESULT; // wrap.c
    pub fn ScriptPlace(
        hdc: HDC,
        psc: *mut SCRIPT_CACHE,
        pwGlyphs: *const WORD,
        cGlyphs: ::core::ffi::c_int,
        psva: *const SCRIPT_VISATTR,
        psa: *mut SCRIPT_ANALYSIS,
        piAdvance: *mut ::core::ffi::c_int,
        pGoffset: *mut GOFFSET,
        pABC: *mut ABC,
    ) -> HRESULT; // wrap.c
    pub fn ScriptShape(
        hdc: HDC,
        psc: *mut SCRIPT_CACHE,
        pwcChars: *const WCHAR,
        cChars: ::core::ffi::c_int,
        cMaxGlyphs: ::core::ffi::c_int,
        psa: *mut SCRIPT_ANALYSIS,
        pwOutGlyphs: *mut WORD,
        pwLogClust: *mut WORD,
        psva: *mut SCRIPT_VISATTR,
        pcGlyphs: *mut ::core::ffi::c_int,
    ) -> HRESULT; // wrap.c
    pub fn ScriptTextOut(
        hdc: HDC,
        psc: *mut SCRIPT_CACHE,
        x: ::core::ffi::c_int,
        y: ::core::ffi::c_int,
        fuOptions: UINT,
        lprc: *const RECT,
        psa: *const SCRIPT_ANALYSIS,
        pwcReserved: *const WCHAR,
        iReserved: ::core::ffi::c_int,
        pwGlyphs: *const WORD,
        cGlyphs: ::core::ffi::c_int,
        piAdvance: *const ::core::ffi::c_int,
        piJustify: *const ::core::ffi::c_int,
        pGoffset: *const GOFFSET,
    ) -> HRESULT; // paint.c
    pub fn ScriptXtoCP(
        iX: ::core::ffi::c_int,
        cChars: ::core::ffi::c_int,
        cGlyphs: ::core::ffi::c_int,
        pwLogClust: *const WORD,
        psva: *const SCRIPT_VISATTR,
        piAdvance: *const ::core::ffi::c_int,
        psa: *const SCRIPT_ANALYSIS,
        piCP: *mut ::core::ffi::c_int,
        piTrailing: *mut ::core::ffi::c_int,
    ) -> HRESULT; // run.c
}
// ==== end port externs ====

// ==== port resolve: wine debug channels (generated) ====
pub type __wine_debug_class = ::core::ffi::c_int; // enum, wine/debug.h
#[repr(C)]
pub struct __wine_debug_channel { // wine/debug.h
    pub flags: ::core::ffi::c_uchar,
    pub name: [::core::ffi::c_char; 15],
}
pub static mut __wine_dbch_richedit: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x72\x69\x63\x68\x65\x64\x69\x74\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch_richedit_lists: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x72\x69\x63\x68\x65\x64\x69\x74\x5f\x6c\x69\x73\x74\x73\x00") },
};
pub static mut __wine_dbch_richedit_check: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x72\x69\x63\x68\x65\x64\x69\x74\x5f\x63\x68\x65\x63\x6b\x00") },
};
pub static mut __wine_dbch_richedit_style: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x72\x69\x63\x68\x65\x64\x69\x74\x5f\x73\x74\x79\x6c\x65\x00") },
};
pub static mut __wine_dbch___default: *mut __wine_debug_channel =
    unsafe { &raw mut __wine_dbch_richedit };
// ==== end wine debug channels ====

// ==== port resolve: cross-TU definitions (generated) ====
pub use crate::riched20::editor::DVASPECT_CONTENT;
pub use crate::riched20::style::ME_AddRefStyle;
pub use crate::riched20::string::ME_AppendString;
pub use crate::riched20::style::ME_ApplyStyle;
pub use crate::riched20::run::ME_CheckCharOffsets;
pub use crate::riched20::style::ME_CopyCharFormat;
pub use crate::riched20::richole::ME_CopyReObject;
pub use crate::riched20::richole::ME_DeleteReObject;
pub use crate::riched20::editor::ME_DestroyEditor;
pub use crate::riched20::string::ME_DestroyString;
pub use crate::riched20::undo::ME_EmptyUndoStack;
pub use crate::riched20::caret::ME_GetCursorOfs;
pub use crate::riched20::richole::ME_GetOLEObjectSize;
pub use crate::riched20::paint::ME_GetParaBorderWidth;
pub use crate::riched20::caret::ME_GetSelection;
pub use crate::riched20::caret::ME_GetSelectionOfs;
pub use crate::riched20::caret::ME_GetTextLength;
pub use crate::riched20::editor::ME_GetTextW;
pub use crate::riched20::style::ME_InitCharFormat2W;
pub use crate::riched20::caret::ME_InsertEndRowFromCursor;
pub use crate::riched20::string::ME_InsertString;
pub use crate::riched20::caret::ME_InsertTextFromCursor;
pub use crate::riched20::caret::ME_InternalDeleteText;
pub use crate::riched20::paint::ME_InvalidateSelection;
pub use crate::riched20::caret::ME_IsSelection;
pub use crate::riched20::editor::ME_MakeEditor;
pub use crate::riched20::string::ME_MakeStringConst;
pub use crate::riched20::string::ME_MakeStringEmpty;
pub use crate::riched20::string::ME_MakeStringN;
pub use crate::riched20::string::ME_MakeStringR;
pub use crate::riched20::style::ME_MakeStyle;
pub use crate::riched20::caret::ME_MoveCursorChars;
pub use crate::riched20::writer::ME_OutStream;
pub use crate::riched20::editor::ME_RTFCharAttrHook;
pub use crate::riched20::editor::ME_RTFParAttrHook;
pub use crate::riched20::editor::ME_RTFSpecialCharHook;
pub use crate::riched20::editor::ME_RTFTblAttrHook;
pub use crate::riched20::style::ME_ReleaseStyle;
pub use crate::riched20::paint::ME_Repaint;
pub use crate::riched20::editor::ME_ReplaceSel;
pub use crate::riched20::paint::ME_RewrapRepaint;
pub use crate::riched20::paint::ME_ScrollDown;
pub use crate::riched20::paint::ME_ScrollUp;
pub use crate::riched20::run::ME_SetCharFormat;
pub use crate::riched20::caret::ME_SetCursorToStart;
pub use crate::riched20::style::ME_SetDefaultCharFormat;
pub use crate::riched20::editor::ME_StreamInFill;
pub use crate::riched20::writer::ME_StreamOutRange;
pub use crate::riched20::paint::ME_UpdateRepaint;
pub use crate::riched20::string::ME_VSplitString;
pub use crate::riched20::paint::ME_twips2pointsX;
pub use crate::riched20::paint::ME_twips2pointsY;
pub use crate::riched20::reader::RTFKey;
pub use crate::riched20::undo::add_undo_delete_run;
pub use crate::riched20::undo::add_undo_join_paras;
pub use crate::riched20::undo::add_undo_set_char_fmt;
pub use crate::riched20::undo::add_undo_set_para_fmt;
pub use crate::riched20::undo::add_undo_split_para;
pub use crate::riched20::table::cell_create;
pub use crate::riched20::table::cell_end_para;
pub use crate::riched20::table::cell_first_para;
pub use crate::riched20::table::cell_next;
pub use crate::riched20::table::cell_prev;
pub use crate::riched20::style::cfany_to_cf2w;
pub use crate::riched20::txtsrv::create_text_services;
pub use crate::riched20::richole::draw_ole;
pub use crate::riched20::editor::editor_copy_or_cut;
pub use crate::riched20::paint::editor_draw;
pub use crate::riched20::editor::editor_end_para;
pub use crate::riched20::paint::editor_ensure_visible;
pub use crate::riched20::editor::editor_first_para;
pub use crate::riched20::editor::editor_handle_message;
pub use crate::riched20::run::editor_propagate_char_ofs;
pub use crate::riched20::editor::editor_set_cursor;
pub use crate::riched20::editor::link_notify;
pub use crate::riched20::para::para_next;
pub use crate::riched20::richole::release_typelib;
pub use crate::riched20::richole::richole_release_children;
pub use crate::riched20::run::run_create;
pub use crate::riched20::run::run_next;
pub use crate::riched20::style::select_style;
pub use crate::riched20::editor::set_selection;
pub use crate::riched20::caret::set_selection_cursors;
pub use crate::riched20::style::style_get_insert_style;
pub use crate::riched20::table::table_move_from_row_start;
pub use crate::riched20::table::table_outer_para;
pub use crate::riched20::table::table_protect_partial_deletion;
pub use crate::riched20::table::table_row_end;
pub use crate::riched20::table::table_row_end_cell;
pub use crate::riched20::table::table_row_first_cell;
pub use crate::riched20::table::table_row_start;
pub use crate::riched20::wrap::wrap_marked_paras_dc;
// ==== end cross-TU definitions ====

// ==== port macros: SDK header macros, lowered from the preprocessor's own expansion (generated -- re-run `rustconv port macros`) ====
#[macro_export] macro_rules! IsEqualIID { ($p0:expr, $p1:expr $(,)?) => { (((memcmp((($p0) as _), (($p1) as _), ((core::mem::size_of::<GUID>()) as _))) as isize == 0) as c_int) }; } // gen:aa85287a8771
#[macro_export] macro_rules! MAKELPARAM { ($p0:expr, $p1:expr $(,)?) => { (((((((((((((($p0) as DWORD_PTR) & 0xffff)) as WORD)) as DWORD) | (((((((($p1) as DWORD_PTR) & 0xffff)) as WORD)) as DWORD) << 16))) as LONG)) as DWORD)) as LPARAM) }; } // gen:b08956c0c0dd
#[macro_export] macro_rules! MAKEWPARAM { ($p0:expr, $p1:expr $(,)?) => { (((((((((((((($p0) as DWORD_PTR) & 0xffff)) as WORD)) as DWORD) | (((((((($p1) as DWORD_PTR) & 0xffff)) as WORD)) as DWORD) << 16))) as LONG)) as DWORD)) as WPARAM) }; } // gen:979dbeb9a840
#[macro_export] macro_rules! THISCALL { ($p0:expr $(,)?) => { $p0 }; } // gen:c8def6698220
#[macro_export] macro_rules! V_UNKNOWNREF { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.ppunkVal }; } // gen:30b00d63900e
#[macro_export] macro_rules! V_VT { ($p0:expr $(,)?) => { (*$p0).n1.n2.vt }; } // gen:bb0eb6ad6416
#[macro_export] macro_rules! max { ($p0:expr, $p1:expr $(,)?) => { (if ((($p0 > $p1) as c_int)) as isize != 0 { $p0 } else { $p1 }) }; } // gen:29bb71d79dfd
#[macro_export] macro_rules! min { ($p0:expr, $p1:expr $(,)?) => { (if ((($p0 < $p1) as c_int)) as isize != 0 { $p0 } else { $p1 }) }; } // gen:fb1d8a90940a
pub const CO_E_RELEASED: HRESULT = ((0x800401FFu32) as HRESULT); // gen:d9b7f6736ffe
pub const DATA_S_SAMEFORMATETC: HRESULT = ((0x00040130) as HRESULT); // gen:aab44581f049
pub const DV_E_FORMATETC: HRESULT = ((0x80040064u32) as HRESULT); // gen:2ad44e5e6283
pub const DV_E_LINDEX: HRESULT = ((0x80040068u32) as HRESULT); // gen:6edddc08abca
pub const DV_E_TYMED: HRESULT = ((0x80040069u32) as HRESULT); // gen:207aaf0ee56b
pub const E_ACCESSDENIED: HRESULT = ((0x80070005u32) as HRESULT); // gen:97ace9e06777
pub const E_FAIL: HRESULT = ((0x80004005u32) as HRESULT); // gen:1275c1cb9e8d
pub const E_INVALIDARG: HRESULT = ((0x80070057u32) as HRESULT); // gen:cd8a52171603
pub const E_NOINTERFACE: HRESULT = ((0x80004002u32) as HRESULT); // gen:80daa5b2ffa6
pub const E_NOTIMPL: HRESULT = ((0x80004001u32) as HRESULT); // gen:cbf314acc21c
pub const E_OUTOFMEMORY: HRESULT = ((0x8007000Eu32) as HRESULT); // gen:98bee37aa995
pub const E_POINTER: HRESULT = ((0x80004003u32) as HRESULT); // gen:f72eeacc5d42
pub const E_UNEXPECTED: HRESULT = ((0x8000FFFFu32) as HRESULT); // gen:c1fe647c5e73
pub const IDC_ARROW: ULONG_PTR = ((((32512) as WORD)) as ULONG_PTR); // gen:1fd690149ef3
pub const IDC_HAND: ULONG_PTR = ((((32649) as WORD)) as ULONG_PTR); // gen:b56cbbee2da3
pub const IDC_IBEAM: ULONG_PTR = ((((32513) as WORD)) as ULONG_PTR); // gen:e1e7f9984c1d
#[inline] // gen:6a9b388e0296
pub unsafe fn IDataObject_AddRef(This: *mut IDataObject) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:eda0436fb187
pub unsafe fn IDataObject_GetData(This: *mut IDataObject, pformatetcIn: *mut FORMATETC, pmedium: *mut STGMEDIUM) -> HRESULT { ((*(*This).lpVtbl).GetData.unwrap_unchecked())(This, pformatetcIn, pmedium) } // widl C wrapper
#[inline] // gen:65be191625ab
pub unsafe fn IDataObject_QueryGetData(This: *mut IDataObject, pformatetc: *mut FORMATETC) -> HRESULT { ((*(*This).lpVtbl).QueryGetData.unwrap_unchecked())(This, pformatetc) } // widl C wrapper
#[inline] // gen:f3d6fdaf1fe2
pub unsafe fn IDataObject_Release(This: *mut IDataObject) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:7197c3479cfd
pub unsafe fn IDataObject_SetData(This: *mut IDataObject, pformatetc: *mut FORMATETC, pmedium: *mut STGMEDIUM, fRelease: BOOL) -> HRESULT { ((*(*This).lpVtbl).SetData.unwrap_unchecked())(This, pformatetc, pmedium, fRelease) } // widl C wrapper
#[inline] // gen:bc6cde64cf01
pub unsafe fn IEnumFORMATETC_AddRef(This: *mut IEnumFORMATETC) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:483968db19b5
pub unsafe fn IEnumFORMATETC_Skip(This: *mut IEnumFORMATETC, celt: ULONG) -> HRESULT { ((*(*This).lpVtbl).Skip.unwrap_unchecked())(This, celt) } // widl C wrapper
#[inline] // gen:8e03e56851c3
pub unsafe fn IOleCache_Cache(This: *mut IOleCache, pformatetc: *mut FORMATETC, advf: DWORD, pdwConnection: *mut DWORD) -> HRESULT { ((*(*This).lpVtbl).Cache.unwrap_unchecked())(This, pformatetc, advf, pdwConnection) } // widl C wrapper
#[inline] // gen:9d181c4fccbc
pub unsafe fn IOleCache_Release(This: *mut IOleCache) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:1c62146fe9c9
pub unsafe fn IOleClientSite_AddRef(This: *mut IOleClientSite) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:8b97da3aa306
pub unsafe fn IOleClientSite_QueryInterface(This: *mut IOleClientSite, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:67097c59366f
pub unsafe fn IOleClientSite_Release(This: *mut IOleClientSite) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:12fa119d8073
pub unsafe fn IOleObject_AddRef(This: *mut IOleObject) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:d6b969a2db69
pub unsafe fn IOleObject_GetExtent(This: *mut IOleObject, dwDrawAspect: DWORD, psizel: *mut SIZEL) -> HRESULT { ((*(*This).lpVtbl).GetExtent.unwrap_unchecked())(This, dwDrawAspect, psizel) } // widl C wrapper
#[inline] // gen:3e89c07af941
pub unsafe fn IOleObject_GetUserClassID(This: *mut IOleObject, pClsid: *mut CLSID) -> HRESULT { ((*(*This).lpVtbl).GetUserClassID.unwrap_unchecked())(This, pClsid) } // widl C wrapper
#[inline] // gen:bf3b58142347
pub unsafe fn IOleObject_QueryInterface(This: *mut IOleObject, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:ad39217e203d
pub unsafe fn IOleObject_Release(This: *mut IOleObject) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:3b94ba76b0f2
pub unsafe fn IOleObject_SetClientSite(This: *mut IOleObject, pClientSite: *mut IOleClientSite) -> HRESULT { ((*(*This).lpVtbl).SetClientSite.unwrap_unchecked())(This, pClientSite) } // widl C wrapper
#[inline] // gen:6704a23f2d3e
pub unsafe fn IRichEditOleCallback_AddRef(This: *mut IRichEditOleCallback) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:a131cb8064b5
pub unsafe fn IRichEditOleCallback_GetClipboardData(This: *mut IRichEditOleCallback, lpchrg: *mut CHARRANGE, reco: DWORD, lplpdataobj: *mut LPDATAOBJECT) -> HRESULT { ((*(*This).lpVtbl).GetClipboardData.unwrap_unchecked())(This, lpchrg, reco, lplpdataobj) } // widl C wrapper
#[inline] // gen:278ded846863
pub unsafe fn IRichEditOleCallback_GetContextMenu(This: *mut IRichEditOleCallback, seltype: WORD, lpoleobj: LPOLEOBJECT, lpchrg: *mut CHARRANGE, lphmenu: *mut HMENU) -> HRESULT { ((*(*This).lpVtbl).GetContextMenu.unwrap_unchecked())(This, seltype, lpoleobj, lpchrg, lphmenu) } // widl C wrapper
#[inline] // gen:13f85f697044
pub unsafe fn IRichEditOleCallback_QueryInsertObject(This: *mut IRichEditOleCallback, lpclsid: LPCLSID, lpstg: LPSTORAGE, cp: LONG) -> HRESULT { ((*(*This).lpVtbl).QueryInsertObject.unwrap_unchecked())(This, lpclsid, lpstg, cp) } // widl C wrapper
#[inline] // gen:c3705bebba98
pub unsafe fn IRichEditOleCallback_Release(This: *mut IRichEditOleCallback) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:b8cb7b527924
pub unsafe fn IRichEditOle_AddRef(This: *mut IRichEditOle) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:08be137bfcbf
pub unsafe fn IRichEditOle_GetClientSite(This: *mut IRichEditOle, lplpolesite: *mut LPOLECLIENTSITE) -> HRESULT { ((*(*This).lpVtbl).GetClientSite.unwrap_unchecked())(This, lplpolesite) } // widl C wrapper
#[inline] // gen:438254ca9710
pub unsafe fn IRichEditOle_GetObjectCount(This: *mut IRichEditOle) -> HRESULT { ((*(*This).lpVtbl).GetObjectCount.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:c9b331d30869
pub unsafe fn IStorage_AddRef(This: *mut IStorage) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:03ba0b2f93c4
pub unsafe fn IStorage_Release(This: *mut IStorage) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:4a6a5a782574
pub unsafe fn ITextFont_AddRef(This: *mut ITextFont) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:c370360891ea
pub unsafe fn ITextFont_GetAllCaps(This: *mut ITextFont, pValue: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).GetAllCaps.unwrap_unchecked())(This, pValue) } // widl C wrapper
#[inline] // gen:e422fd2abb62
pub unsafe fn ITextFont_GetAnimation(This: *mut ITextFont, pValue: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).GetAnimation.unwrap_unchecked())(This, pValue) } // widl C wrapper
#[inline] // gen:fefcd5404c72
pub unsafe fn ITextFont_GetBackColor(This: *mut ITextFont, pValue: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).GetBackColor.unwrap_unchecked())(This, pValue) } // widl C wrapper
#[inline] // gen:b0e49d82ea00
pub unsafe fn ITextFont_GetBold(This: *mut ITextFont, pValue: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).GetBold.unwrap_unchecked())(This, pValue) } // widl C wrapper
#[inline] // gen:2fe0054266fd
pub unsafe fn ITextFont_GetEmboss(This: *mut ITextFont, pValue: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).GetEmboss.unwrap_unchecked())(This, pValue) } // widl C wrapper
#[inline] // gen:b3cad811dcb3
pub unsafe fn ITextFont_GetEngrave(This: *mut ITextFont, pValue: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).GetEngrave.unwrap_unchecked())(This, pValue) } // widl C wrapper
#[inline] // gen:9c00c6ff284d
pub unsafe fn ITextFont_GetForeColor(This: *mut ITextFont, pValue: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).GetForeColor.unwrap_unchecked())(This, pValue) } // widl C wrapper
#[inline] // gen:69820de13efb
pub unsafe fn ITextFont_GetHidden(This: *mut ITextFont, pValue: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).GetHidden.unwrap_unchecked())(This, pValue) } // widl C wrapper
#[inline] // gen:5f570b6c5eec
pub unsafe fn ITextFont_GetItalic(This: *mut ITextFont, pValue: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).GetItalic.unwrap_unchecked())(This, pValue) } // widl C wrapper
#[inline] // gen:ff8d7876add2
pub unsafe fn ITextFont_GetKerning(This: *mut ITextFont, pValue: *mut f32) -> HRESULT { ((*(*This).lpVtbl).GetKerning.unwrap_unchecked())(This, pValue) } // widl C wrapper
#[inline] // gen:e608159b3e5c
pub unsafe fn ITextFont_GetLanguageID(This: *mut ITextFont, pValue: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).GetLanguageID.unwrap_unchecked())(This, pValue) } // widl C wrapper
#[inline] // gen:883ad74d2a10
pub unsafe fn ITextFont_GetName(This: *mut ITextFont, pValue: *mut BSTR) -> HRESULT { ((*(*This).lpVtbl).GetName.unwrap_unchecked())(This, pValue) } // widl C wrapper
#[inline] // gen:415ac82e073c
pub unsafe fn ITextFont_GetOutline(This: *mut ITextFont, pValue: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).GetOutline.unwrap_unchecked())(This, pValue) } // widl C wrapper
#[inline] // gen:7d8eb6b58e51
pub unsafe fn ITextFont_GetPosition(This: *mut ITextFont, pValue: *mut f32) -> HRESULT { ((*(*This).lpVtbl).GetPosition.unwrap_unchecked())(This, pValue) } // widl C wrapper
#[inline] // gen:17aa4b67a5c4
pub unsafe fn ITextFont_GetProtected(This: *mut ITextFont, pValue: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).GetProtected.unwrap_unchecked())(This, pValue) } // widl C wrapper
#[inline] // gen:e5aef09edab6
pub unsafe fn ITextFont_GetShadow(This: *mut ITextFont, pValue: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).GetShadow.unwrap_unchecked())(This, pValue) } // widl C wrapper
#[inline] // gen:76e0112d159f
pub unsafe fn ITextFont_GetSize(This: *mut ITextFont, pValue: *mut f32) -> HRESULT { ((*(*This).lpVtbl).GetSize.unwrap_unchecked())(This, pValue) } // widl C wrapper
#[inline] // gen:cac8d4e51a01
pub unsafe fn ITextFont_GetSmallCaps(This: *mut ITextFont, pValue: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).GetSmallCaps.unwrap_unchecked())(This, pValue) } // widl C wrapper
#[inline] // gen:286bbc9aa6fa
pub unsafe fn ITextFont_GetSpacing(This: *mut ITextFont, pValue: *mut f32) -> HRESULT { ((*(*This).lpVtbl).GetSpacing.unwrap_unchecked())(This, pValue) } // widl C wrapper
#[inline] // gen:a539c3f027d4
pub unsafe fn ITextFont_GetStrikeThrough(This: *mut ITextFont, pValue: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).GetStrikeThrough.unwrap_unchecked())(This, pValue) } // widl C wrapper
#[inline] // gen:3812873afd7b
pub unsafe fn ITextFont_GetSubscript(This: *mut ITextFont, pValue: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).GetSubscript.unwrap_unchecked())(This, pValue) } // widl C wrapper
#[inline] // gen:04a2271baafc
pub unsafe fn ITextFont_GetSuperscript(This: *mut ITextFont, pValue: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).GetSuperscript.unwrap_unchecked())(This, pValue) } // widl C wrapper
#[inline] // gen:a17d21e2a81c
pub unsafe fn ITextFont_GetUnderline(This: *mut ITextFont, pValue: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).GetUnderline.unwrap_unchecked())(This, pValue) } // widl C wrapper
#[inline] // gen:55f7ec63ef30
pub unsafe fn ITextFont_GetWeight(This: *mut ITextFont, pValue: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).GetWeight.unwrap_unchecked())(This, pValue) } // widl C wrapper
#[inline] // gen:b1ab47efff9d
pub unsafe fn ITextHost2_Release(This: *mut ITextHost2) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:76d1a0ac1aa7
pub unsafe fn ITextHost_AddRef(This: *mut ITextHost) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:0c1583c08403
pub unsafe fn ITextHost_QueryInterface(This: *mut ITextHost, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:0b543dc82c06
pub unsafe fn ITextHost_Release(This: *mut ITextHost) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:096705b0cded
pub unsafe fn ITextPara_AddRef(This: *mut ITextPara) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:ea5b0da4d17f
pub unsafe fn ITextRange_AddRef(This: *mut ITextRange) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:068ce6b6686b
pub unsafe fn ITextRange_GetEnd(This: *mut ITextRange, pcpLim: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).GetEnd.unwrap_unchecked())(This, pcpLim) } // widl C wrapper
#[inline] // gen:6f9a60c8cc35
pub unsafe fn ITextRange_GetStart(This: *mut ITextRange, pcpFirst: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).GetStart.unwrap_unchecked())(This, pcpFirst) } // widl C wrapper
#[inline] // gen:b3eecc5a915c
pub unsafe fn ITextRange_GetStoryLength(This: *mut ITextRange, pcch: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).GetStoryLength.unwrap_unchecked())(This, pcch) } // widl C wrapper
#[inline] // gen:bf86bb3316b5
pub unsafe fn ITextRange_QueryInterface(This: *mut ITextRange, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:39762a596209
pub unsafe fn ITextRange_Release(This: *mut ITextRange) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:2df9f6c82967
pub unsafe fn ITextRange_SetEnd(This: *mut ITextRange, cpLim: LONG) -> HRESULT { ((*(*This).lpVtbl).SetEnd.unwrap_unchecked())(This, cpLim) } // widl C wrapper
#[inline] // gen:dc6d88e72b4d
pub unsafe fn ITextRange_SetStart(This: *mut ITextRange, cpFirst: LONG) -> HRESULT { ((*(*This).lpVtbl).SetStart.unwrap_unchecked())(This, cpFirst) } // widl C wrapper
#[inline] // gen:8b875c0d7f76
pub unsafe fn ITextSelection_AddRef(This: *mut ITextSelection) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:14b7c4a21fdc
pub unsafe fn ITextSelection_GetEnd(This: *mut ITextSelection, pcpLim: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).GetEnd.unwrap_unchecked())(This, pcpLim) } // widl C wrapper
#[inline] // gen:c3fa45f1ab8c
pub unsafe fn ITextSelection_GetStart(This: *mut ITextSelection, pcpFirst: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).GetStart.unwrap_unchecked())(This, pcpFirst) } // widl C wrapper
#[inline] // gen:1f282452dee0
pub unsafe fn ITextSelection_QueryInterface(This: *mut ITextSelection, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:4081cccc424f
pub unsafe fn ITextSelection_Release(This: *mut ITextSelection) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:67d6fc6e73f0
pub unsafe fn ITextServices_Release(This: *mut ITextServices) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:3bd05b3f957e
pub unsafe fn ITypeInfo_AddRef(This: *mut ITypeInfo) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:93881e12eb8c
pub unsafe fn ITypeInfo_GetIDsOfNames(This: *mut ITypeInfo, rgszNames: *mut LPOLESTR, cNames: UINT, pMemId: *mut MEMBERID) -> HRESULT { ((*(*This).lpVtbl).GetIDsOfNames.unwrap_unchecked())(This, rgszNames, cNames, pMemId) } // widl C wrapper
#[inline] // gen:5f2092d45c2f
pub unsafe fn ITypeInfo_Invoke(This: *mut ITypeInfo, pvInstance: PVOID, memid: MEMBERID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).Invoke.unwrap_unchecked())(This, pvInstance, memid, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr) } // widl C wrapper
#[inline] // gen:6efeb03b8a4a
pub unsafe fn ITypeInfo_Release(This: *mut ITypeInfo) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:990088eb9f80
pub unsafe fn ITypeLib_GetTypeInfoOfGuid(This: *mut ITypeLib, guid: *const GUID, ppTinfo: *mut *mut ITypeInfo) -> HRESULT { ((*(*This).lpVtbl).GetTypeInfoOfGuid.unwrap_unchecked())(This, guid, ppTinfo) } // widl C wrapper
#[inline] // gen:dd27972783fa
pub unsafe fn ITypeLib_Release(This: *mut ITypeLib) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:6ad0b58c268c
pub unsafe fn IUnknown_AddRef(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:38acc17a31e7
pub unsafe fn IUnknown_QueryInterface(This: *mut IUnknown, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:aa234a85a98a
pub unsafe fn IUnknown_Release(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[cfg(target_arch = "x86_64")] // gen:c50514b0d9d3
#[inline]
pub unsafe fn IViewObject_Draw(This: *mut IViewObject, dwDrawAspect: DWORD, lindex: LONG, pvAspect: *mut ::core::ffi::c_void, ptd: *mut DVTARGETDEVICE, hdcTargetDev: HDC, hdcDraw: HDC, lprcBounds: LPCRECTL, lprcWBounds: LPCRECTL, pfnContinue: ::core::option::Option<unsafe extern "system" fn(dwContinue: ULONG_PTR) -> BOOL>, dwContinue: ULONG_PTR) -> HRESULT { ((*(*This).lpVtbl).Draw.unwrap_unchecked())(This, dwDrawAspect, lindex, pvAspect, ptd, hdcTargetDev, hdcDraw, lprcBounds, lprcWBounds, pfnContinue, dwContinue) } // widl C wrapper
#[cfg(target_arch = "aarch64")]
#[inline]
pub unsafe fn IViewObject_Draw(This: *mut IViewObject, dwDrawAspect: DWORD, lindex: LONG, pvAspect: *mut ::core::ffi::c_void, ptd: *mut DVTARGETDEVICE, hdcTargetDev: HDC, hdcDraw: HDC, lprcBounds: LPCRECTL, lprcWBounds: LPCRECTL, pfnContinue: ::core::option::Option<unsafe extern "system" fn(dwContinue: ULONG_PTR) -> BOOL>, dwContinue: ULONG_PTR) -> HRESULT { ((*(*This).lpVtbl).Draw.unwrap_unchecked())(This, dwDrawAspect, lindex, pvAspect, ptd, hdcTargetDev, hdcDraw, lprcBounds, lprcWBounds, pfnContinue, dwContinue) } // widl C wrapper
#[cfg(target_arch = "x86")]
#[inline]
pub unsafe fn IViewObject_Draw(This: *mut IViewObject, dwDrawAspect: DWORD, lindex: LONG, pvAspect: *mut ::core::ffi::c_void, ptd: *mut DVTARGETDEVICE, hdcTargetDev: HDC, hdcDraw: HDC, lprcBounds: LPCRECTL, lprcWBounds: LPCRECTL, pfnContinue: ::core::option::Option< unsafe extern "system" fn(dwContinue: ULONG_PTR) -> BOOL, >, dwContinue: ULONG_PTR) -> HRESULT { ((*(*This).lpVtbl).Draw.unwrap_unchecked())(This, dwDrawAspect, lindex, pvAspect, ptd, hdcTargetDev, hdcDraw, lprcBounds, lprcWBounds, pfnContinue, dwContinue) } // widl C wrapper
#[inline] // gen:043ca49ccdbb
pub unsafe fn IViewObject_Release(This: *mut IViewObject) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
pub const LOCALE_SYSTEM_DEFAULT: DWORD = ((((((((0x0) as USHORT)) as DWORD) << 16) | ((((((((((0x02) as USHORT)) as c_int) << 10) | ((((0x00) as USHORT)) as c_int))) as USHORT)) as DWORD))) as DWORD); // gen:2e6e0be784d6
pub type REFIID = *const IID; // gen:c79168ffaea6
pub const STG_E_INVALIDPARAMETER: HRESULT = ((0x80030057u32) as HRESULT); // gen:792298eeff11
pub const S_FALSE: HRESULT = ((1) as HRESULT); // gen:b1b8213e7dac
pub const S_OK: HRESULT = ((0) as HRESULT); // gen:9969a2c48b97
pub type wine_rb_entry = rb_entry; // gen:50fa556f323c
pub use crate::{IsEqualIID, MAKELPARAM, MAKEWPARAM, THISCALL, V_UNKNOWNREF, V_VT, max, min};
// wine/rbtree.h (sdk/lib/rust/winerbtree-rust), expanded against this island's rb_entry/rb_tree.
winerbtree_rust::wine_rb_inlines!();
pub use winerbtree_rust::{RB_ENTRY_VALUE, WINE_RB_ENTRY_VALUE};
// ==== end SDK header macros ====

// ==== port macros: the module's own C macros (generated -- `rustconv port macros`) ====
// editor.h:327-331 / :410-412. The C's THISCALL branch (a static stdcall vtable) is replaced by the
// lpVtbl branch on every target: the Rust vtables are the ones txthost.rs / txtsrv.rs install in
// lpVtbl, so reading lpVtbl selects the same table.
#[macro_export] macro_rules! TXTHOST_VTABLE { ($This:expr) => { ((*$This).lpVtbl) }; }
#[macro_export] macro_rules! TXTSERV_VTABLE { ($This:expr) => { ((*$This).lpVtbl) }; }
pub(crate) use crate::TXTHOST_VTABLE;
pub(crate) use crate::TXTSERV_VTABLE;
// dll/win32/riched20/editor.h:373: #define ITextHost2_TxGetWindow(This, a) TXTHOST_VTABLE(This)->TxGetWindow(This,a) // gen:3b5cf50c2af7
#[allow(unused_macros)]
macro_rules! ITextHost2_TxGetWindow {
    ($This:expr, $a:expr $(,)?) => {
        ((*TXTHOST_VTABLE!($This)).TxGetWindow.unwrap_unchecked())($This, $a)
    };
}
#[allow(unused_imports)]
pub(crate) use ITextHost2_TxGetWindow;
// dll/win32/riched20/editor.h:365: #define ITextHost_OnTxParaFormatChange(This, a) TXTHOST_VTABLE(This)->OnTxParaFormatChange(This,a) // gen:6b9fb5be883a
#[allow(unused_macros)]
macro_rules! ITextHost_OnTxParaFormatChange {
    ($This:expr, $a:expr $(,)?) => {
        ((*TXTHOST_VTABLE!($This)).OnTxParaFormatChange.unwrap_unchecked())($This, $a)
    };
}
#[allow(unused_imports)]
pub(crate) use ITextHost_OnTxParaFormatChange;
// dll/win32/riched20/editor.h:340: #define ITextHost_TxCreateCaret(This, a, b, c) TXTHOST_VTABLE(This)->TxCreateCaret(This,a,b,c) // gen:e227527faf53
#[allow(unused_macros)]
macro_rules! ITextHost_TxCreateCaret {
    ($This:expr, $a:expr, $b:expr, $c:expr $(,)?) => {
        ((*TXTHOST_VTABLE!($This)).TxCreateCaret.unwrap_unchecked())($This, $a, $b, $c)
    };
}
#[allow(unused_imports)]
pub(crate) use ITextHost_TxCreateCaret;
// dll/win32/riched20/editor.h:335: #define ITextHost_TxEnableScrollBar(This, a, b) TXTHOST_VTABLE(This)->TxEnableScrollBar(This,a,b) // gen:b149c1e3e3ed
#[allow(unused_macros)]
macro_rules! ITextHost_TxEnableScrollBar {
    ($This:expr, $a:expr, $b:expr $(,)?) => {
        ((*TXTHOST_VTABLE!($This)).TxEnableScrollBar.unwrap_unchecked())($This, $a, $b)
    };
}
#[allow(unused_imports)]
pub(crate) use ITextHost_TxEnableScrollBar;
// dll/win32/riched20/editor.h:358: #define ITextHost_TxGetBackStyle(This, a) TXTHOST_VTABLE(This)->TxGetBackStyle(This,a) // gen:39c7789f1815
#[allow(unused_macros)]
macro_rules! ITextHost_TxGetBackStyle {
    ($This:expr, $a:expr $(,)?) => {
        ((*TXTHOST_VTABLE!($This)).TxGetBackStyle.unwrap_unchecked())($This, $a)
    };
}
#[allow(unused_imports)]
pub(crate) use ITextHost_TxGetBackStyle;
// dll/win32/riched20/editor.h:355: #define ITextHost_TxGetCharFormat(This, a) TXTHOST_VTABLE(This)->TxGetCharFormat(This,a) // gen:8f71af3b44e9
#[allow(unused_macros)]
macro_rules! ITextHost_TxGetCharFormat {
    ($This:expr, $a:expr $(,)?) => {
        ((*TXTHOST_VTABLE!($This)).TxGetCharFormat.unwrap_unchecked())($This, $a)
    };
}
#[allow(unused_imports)]
pub(crate) use ITextHost_TxGetCharFormat;
// dll/win32/riched20/editor.h:353: #define ITextHost_TxGetClientRect(This, a) TXTHOST_VTABLE(This)->TxGetClientRect(This,a) // gen:1f1ca88b32ea
#[allow(unused_macros)]
macro_rules! ITextHost_TxGetClientRect {
    ($This:expr, $a:expr $(,)?) => {
        ((*TXTHOST_VTABLE!($This)).TxGetClientRect.unwrap_unchecked())($This, $a)
    };
}
#[allow(unused_imports)]
pub(crate) use ITextHost_TxGetClientRect;
// dll/win32/riched20/editor.h:332: #define ITextHost_TxGetDC(This) TXTHOST_VTABLE(This)->TxGetDC(This) // gen:5cf49226cf9e
#[allow(unused_macros)]
macro_rules! ITextHost_TxGetDC {
    ($This:expr $(,)?) => {
        ((*TXTHOST_VTABLE!($This)).TxGetDC.unwrap_unchecked())($This)
    };
}
#[allow(unused_imports)]
pub(crate) use ITextHost_TxGetDC;
// dll/win32/riched20/editor.h:356: #define ITextHost_TxGetParaFormat(This, a) TXTHOST_VTABLE(This)->TxGetParaFormat(This,a) // gen:22fe42281fd7
#[allow(unused_macros)]
macro_rules! ITextHost_TxGetParaFormat {
    ($This:expr, $a:expr $(,)?) => {
        ((*TXTHOST_VTABLE!($This)).TxGetParaFormat.unwrap_unchecked())($This, $a)
    };
}
#[allow(unused_imports)]
pub(crate) use ITextHost_TxGetParaFormat;
// dll/win32/riched20/editor.h:361: #define ITextHost_TxGetPasswordChar(This, a) TXTHOST_VTABLE(This)->TxGetPasswordChar(This,a) // gen:782927fdc8bf
#[allow(unused_macros)]
macro_rules! ITextHost_TxGetPasswordChar {
    ($This:expr, $a:expr $(,)?) => {
        ((*TXTHOST_VTABLE!($This)).TxGetPasswordChar.unwrap_unchecked())($This, $a)
    };
}
#[allow(unused_imports)]
pub(crate) use ITextHost_TxGetPasswordChar;
// dll/win32/riched20/editor.h:366: #define ITextHost_TxGetPropertyBits(This, a, b) TXTHOST_VTABLE(This)->TxGetPropertyBits(This,a,b) // gen:4265a845b5db
#[allow(unused_macros)]
macro_rules! ITextHost_TxGetPropertyBits {
    ($This:expr, $a:expr, $b:expr $(,)?) => {
        ((*TXTHOST_VTABLE!($This)).TxGetPropertyBits.unwrap_unchecked())($This, $a, $b)
    };
}
#[allow(unused_imports)]
pub(crate) use ITextHost_TxGetPropertyBits;
// dll/win32/riched20/editor.h:360: #define ITextHost_TxGetScrollBars(This, a) TXTHOST_VTABLE(This)->TxGetScrollBars(This,a) // gen:f978199347cb
#[allow(unused_macros)]
macro_rules! ITextHost_TxGetScrollBars {
    ($This:expr, $a:expr $(,)?) => {
        ((*TXTHOST_VTABLE!($This)).TxGetScrollBars.unwrap_unchecked())($This, $a)
    };
}
#[allow(unused_imports)]
pub(crate) use ITextHost_TxGetScrollBars;
// dll/win32/riched20/editor.h:370: #define ITextHost_TxGetSelectionBarWidth(This, a) TXTHOST_VTABLE(This)->TxGetSelectionBarWidth(This,a) // gen:f9aea11b4a95
#[allow(unused_macros)]
macro_rules! ITextHost_TxGetSelectionBarWidth {
    ($This:expr, $a:expr $(,)?) => {
        ((*TXTHOST_VTABLE!($This)).TxGetSelectionBarWidth.unwrap_unchecked())($This, $a)
    };
}
#[allow(unused_imports)]
pub(crate) use ITextHost_TxGetSelectionBarWidth;
// dll/win32/riched20/editor.h:357: #define ITextHost_TxGetSysColor(This, a) TXTHOST_VTABLE(This)->TxGetSysColor(This,a) // gen:acaaff774d17
#[allow(unused_macros)]
macro_rules! ITextHost_TxGetSysColor {
    ($This:expr, $a:expr $(,)?) => {
        ((*TXTHOST_VTABLE!($This)).TxGetSysColor.unwrap_unchecked())($This, $a)
    };
}
#[allow(unused_imports)]
pub(crate) use ITextHost_TxGetSysColor;
// dll/win32/riched20/editor.h:368: #define ITextHost_TxImmGetContext(This) TXTHOST_VTABLE(This)->TxImmGetContext(This) // gen:6dd8f2b89874
#[allow(unused_macros)]
macro_rules! ITextHost_TxImmGetContext {
    ($This:expr $(,)?) => {
        ((*TXTHOST_VTABLE!($This)).TxImmGetContext.unwrap_unchecked())($This)
    };
}
#[allow(unused_imports)]
pub(crate) use ITextHost_TxImmGetContext;
// dll/win32/riched20/editor.h:369: #define ITextHost_TxImmReleaseContext(This, a) TXTHOST_VTABLE(This)->TxImmReleaseContext(This,a) // gen:b42ba6c5d498
#[allow(unused_macros)]
macro_rules! ITextHost_TxImmReleaseContext {
    ($This:expr, $a:expr $(,)?) => {
        ((*TXTHOST_VTABLE!($This)).TxImmReleaseContext.unwrap_unchecked())($This, $a)
    };
}
#[allow(unused_imports)]
pub(crate) use ITextHost_TxImmReleaseContext;
// dll/win32/riched20/editor.h:338: #define ITextHost_TxInvalidateRect(This, a, b) TXTHOST_VTABLE(This)->TxInvalidateRect(This,a,b) // gen:9539ce2442de
#[allow(unused_macros)]
macro_rules! ITextHost_TxInvalidateRect {
    ($This:expr, $a:expr, $b:expr $(,)?) => {
        ((*TXTHOST_VTABLE!($This)).TxInvalidateRect.unwrap_unchecked())($This, $a, $b)
    };
}
#[allow(unused_imports)]
pub(crate) use ITextHost_TxInvalidateRect;
// dll/win32/riched20/editor.h:367: #define ITextHost_TxNotify(This, a, b) TXTHOST_VTABLE(This)->TxNotify(This,a,b) // gen:ca879e9cfe6d
#[allow(unused_macros)]
macro_rules! ITextHost_TxNotify {
    ($This:expr, $a:expr, $b:expr $(,)?) => {
        ((*TXTHOST_VTABLE!($This)).TxNotify.unwrap_unchecked())($This, $a, $b)
    };
}
#[allow(unused_imports)]
pub(crate) use ITextHost_TxNotify;
// dll/win32/riched20/editor.h:333: #define ITextHost_TxReleaseDC(This, a) TXTHOST_VTABLE(This)->TxReleaseDC(This,a) // gen:ecdd767cdd5a
#[allow(unused_macros)]
macro_rules! ITextHost_TxReleaseDC {
    ($This:expr, $a:expr $(,)?) => {
        ((*TXTHOST_VTABLE!($This)).TxReleaseDC.unwrap_unchecked())($This, $a)
    };
}
#[allow(unused_imports)]
pub(crate) use ITextHost_TxReleaseDC;
// dll/win32/riched20/editor.h:345: #define ITextHost_TxScrollWindowEx(This, a, b, c, d, e, f, g) TXTHOST_VTABLE(This)->TxScrollWindowEx(This,a,b,c,d,e,f,g) // gen:c6d5793ef58c
#[allow(unused_macros)]
macro_rules! ITextHost_TxScrollWindowEx {
    ($This:expr, $a:expr, $b:expr, $c:expr, $d:expr, $e:expr, $f:expr, $g:expr $(,)?) => {
        ((*TXTHOST_VTABLE!($This)).TxScrollWindowEx.unwrap_unchecked())($This, $a, $b, $c, $d, $e, $f, $g)
    };
}
#[allow(unused_imports)]
pub(crate) use ITextHost_TxScrollWindowEx;
// dll/win32/riched20/editor.h:346: #define ITextHost_TxSetCapture(This, a) TXTHOST_VTABLE(This)->TxSetCapture(This,a) // gen:90b068447caf
#[allow(unused_macros)]
macro_rules! ITextHost_TxSetCapture {
    ($This:expr, $a:expr $(,)?) => {
        ((*TXTHOST_VTABLE!($This)).TxSetCapture.unwrap_unchecked())($This, $a)
    };
}
#[allow(unused_imports)]
pub(crate) use ITextHost_TxSetCapture;
// dll/win32/riched20/editor.h:342: #define ITextHost_TxSetCaretPos(This, a, b) TXTHOST_VTABLE(This)->TxSetCaretPos(This,a,b) // gen:e2bd8d92bf7e
#[allow(unused_macros)]
macro_rules! ITextHost_TxSetCaretPos {
    ($This:expr, $a:expr, $b:expr $(,)?) => {
        ((*TXTHOST_VTABLE!($This)).TxSetCaretPos.unwrap_unchecked())($This, $a, $b)
    };
}
#[allow(unused_imports)]
pub(crate) use ITextHost_TxSetCaretPos;
// dll/win32/riched20/editor.h:348: #define ITextHost_TxSetCursor(This, a, b) TXTHOST_VTABLE(This)->TxSetCursor(This,a,b) // gen:38fda93b1f18
#[allow(unused_macros)]
macro_rules! ITextHost_TxSetCursor {
    ($This:expr, $a:expr, $b:expr $(,)?) => {
        ((*TXTHOST_VTABLE!($This)).TxSetCursor.unwrap_unchecked())($This, $a, $b)
    };
}
#[allow(unused_imports)]
pub(crate) use ITextHost_TxSetCursor;
// dll/win32/riched20/editor.h:347: #define ITextHost_TxSetFocus(This) TXTHOST_VTABLE(This)->TxSetFocus(This) // gen:e3b955cc8255
#[allow(unused_macros)]
macro_rules! ITextHost_TxSetFocus {
    ($This:expr $(,)?) => {
        ((*TXTHOST_VTABLE!($This)).TxSetFocus.unwrap_unchecked())($This)
    };
}
#[allow(unused_imports)]
pub(crate) use ITextHost_TxSetFocus;
// dll/win32/riched20/editor.h:337: #define ITextHost_TxSetScrollPos(This, a, b, c) TXTHOST_VTABLE(This)->TxSetScrollPos(This,a,b,c) // gen:3659707de5b1
#[allow(unused_macros)]
macro_rules! ITextHost_TxSetScrollPos {
    ($This:expr, $a:expr, $b:expr, $c:expr $(,)?) => {
        ((*TXTHOST_VTABLE!($This)).TxSetScrollPos.unwrap_unchecked())($This, $a, $b, $c)
    };
}
#[allow(unused_imports)]
pub(crate) use ITextHost_TxSetScrollPos;
// dll/win32/riched20/editor.h:336: #define ITextHost_TxSetScrollRange(This, a, b, c, d) TXTHOST_VTABLE(This)->TxSetScrollRange(This,a,b,c,d) // gen:6fe61c866950
#[allow(unused_macros)]
macro_rules! ITextHost_TxSetScrollRange {
    ($This:expr, $a:expr, $b:expr, $c:expr, $d:expr $(,)?) => {
        ((*TXTHOST_VTABLE!($This)).TxSetScrollRange.unwrap_unchecked())($This, $a, $b, $c, $d)
    };
}
#[allow(unused_imports)]
pub(crate) use ITextHost_TxSetScrollRange;
// dll/win32/riched20/editor.h:341: #define ITextHost_TxShowCaret(This, a) TXTHOST_VTABLE(This)->TxShowCaret(This,a) // gen:1dabae619c01
#[allow(unused_macros)]
macro_rules! ITextHost_TxShowCaret {
    ($This:expr, $a:expr $(,)?) => {
        ((*TXTHOST_VTABLE!($This)).TxShowCaret.unwrap_unchecked())($This, $a)
    };
}
#[allow(unused_imports)]
pub(crate) use ITextHost_TxShowCaret;
// dll/win32/riched20/editor.h:334: #define ITextHost_TxShowScrollBar(This, a, b) TXTHOST_VTABLE(This)->TxShowScrollBar(This,a,b) // gen:e138e992f8af
#[allow(unused_macros)]
macro_rules! ITextHost_TxShowScrollBar {
    ($This:expr, $a:expr, $b:expr $(,)?) => {
        ((*TXTHOST_VTABLE!($This)).TxShowScrollBar.unwrap_unchecked())($This, $a, $b)
    };
}
#[allow(unused_imports)]
pub(crate) use ITextHost_TxShowScrollBar;
// dll/win32/riched20/editor.h:339: #define ITextHost_TxViewChange(This, a) TXTHOST_VTABLE(This)->TxViewChange(This,a) // gen:d12ede22c99d
#[allow(unused_macros)]
macro_rules! ITextHost_TxViewChange {
    ($This:expr, $a:expr $(,)?) => {
        ((*TXTHOST_VTABLE!($This)).TxViewChange.unwrap_unchecked())($This, $a)
    };
}
#[allow(unused_imports)]
pub(crate) use ITextHost_TxViewChange;
// dll/win32/riched20/editor.h:420: #define ITextServices_OnTxInPlaceActivate(This, a) TXTSERV_VTABLE(This)->OnTxInPlaceActivate(This,a) // gen:91835c19a02e
#[allow(unused_macros)]
macro_rules! ITextServices_OnTxInPlaceActivate {
    ($This:expr, $a:expr $(,)?) => {
        ((*TXTSERV_VTABLE!($This)).OnTxInPlaceActivate.unwrap_unchecked())($This, $a)
    };
}
#[allow(unused_imports)]
pub(crate) use ITextServices_OnTxInPlaceActivate;
// dll/win32/riched20/editor.h:430: #define ITextServices_OnTxPropertyBitsChange(This, a, b) TXTSERV_VTABLE(This)->OnTxPropertyBitsChange(This,a,b) // gen:d2a31e340cd5
#[allow(unused_macros)]
macro_rules! ITextServices_OnTxPropertyBitsChange {
    ($This:expr, $a:expr, $b:expr $(,)?) => {
        ((*TXTSERV_VTABLE!($This)).OnTxPropertyBitsChange.unwrap_unchecked())($This, $a, $b)
    };
}
#[allow(unused_imports)]
pub(crate) use ITextServices_OnTxPropertyBitsChange;
// dll/win32/riched20/editor.h:418: #define ITextServices_OnTxSetCursor(This, a, b, c, d, e, f, g, h, i) TXTSERV_VTABLE(This)->OnTxSetCursor(This,a,b,c,d,e,f,g,h,i) // gen:afb1252dd7c4
#[allow(unused_macros)]
macro_rules! ITextServices_OnTxSetCursor {
    ($This:expr, $a:expr, $b:expr, $c:expr, $d:expr, $e:expr, $f:expr, $g:expr, $h:expr, $i:expr $(,)?) => {
        ((*TXTSERV_VTABLE!($This)).OnTxSetCursor.unwrap_unchecked())($This, $a, $b, $c, $d, $e, $f, $g, $h, $i)
    };
}
#[allow(unused_imports)]
pub(crate) use ITextServices_OnTxSetCursor;
// dll/win32/riched20/editor.h:415: #define ITextServices_TxDraw(This, a, b, c, d, e, f, g, h, i, j, k, l) TXTSERV_VTABLE(This)->TxDraw(This,a,b,c,d,e,f,g,h,i,j,k,l) // gen:f7be8b0ffb3e
#[allow(unused_macros)]
macro_rules! ITextServices_TxDraw {
    ($This:expr, $a:expr, $b:expr, $c:expr, $d:expr, $e:expr, $f:expr, $g:expr, $h:expr, $i:expr, $j:expr, $k:expr, $l:expr $(,)?) => {
        ((*TXTSERV_VTABLE!($This)).TxDraw.unwrap_unchecked())($This, $a, $b, $c, $d, $e, $f, $g, $h, $i, $j, $k, $l)
    };
}
#[allow(unused_imports)]
pub(crate) use ITextServices_TxDraw;
// dll/win32/riched20/editor.h:416: #define ITextServices_TxGetHScroll(This, a, b, c, d, e) TXTSERV_VTABLE(This)->TxGetHScroll(This,a,b,c,d,e) // gen:02efa7598354
#[allow(unused_macros)]
macro_rules! ITextServices_TxGetHScroll {
    ($This:expr, $a:expr, $b:expr, $c:expr, $d:expr, $e:expr $(,)?) => {
        ((*TXTSERV_VTABLE!($This)).TxGetHScroll.unwrap_unchecked())($This, $a, $b, $c, $d, $e)
    };
}
#[allow(unused_imports)]
pub(crate) use ITextServices_TxGetHScroll;
// dll/win32/riched20/editor.h:417: #define ITextServices_TxGetVScroll(This, a, b, c, d, e) TXTSERV_VTABLE(This)->TxGetVScroll(This,a,b,c,d,e) // gen:e2961a71aec0
#[allow(unused_macros)]
macro_rules! ITextServices_TxGetVScroll {
    ($This:expr, $a:expr, $b:expr, $c:expr, $d:expr, $e:expr $(,)?) => {
        ((*TXTSERV_VTABLE!($This)).TxGetVScroll.unwrap_unchecked())($This, $a, $b, $c, $d, $e)
    };
}
#[allow(unused_imports)]
pub(crate) use ITextServices_TxGetVScroll;
// dll/win32/riched20/editor.h:414: #define ITextServices_TxSendMessage(This, a, b, c, d) TXTSERV_VTABLE(This)->TxSendMessage(This,a,b,c,d) // gen:424b2c42922f
#[allow(unused_macros)]
macro_rules! ITextServices_TxSendMessage {
    ($This:expr, $a:expr, $b:expr, $c:expr, $d:expr $(,)?) => {
        ((*TXTSERV_VTABLE!($This)).TxSendMessage.unwrap_unchecked())($This, $a, $b, $c, $d)
    };
}
#[allow(unused_imports)]
pub(crate) use ITextServices_TxSendMessage;
// dll/win32/riched20/editor.h:425: #define ITextServices_TxSetText(This, a) TXTSERV_VTABLE(This)->TxSetText(This,a) // gen:f19997737f45
#[allow(unused_macros)]
macro_rules! ITextServices_TxSetText {
    ($This:expr, $a:expr $(,)?) => {
        ((*TXTSERV_VTABLE!($This)).TxSetText.unwrap_unchecked())($This, $a)
    };
}
#[allow(unused_imports)]
pub(crate) use ITextServices_TxSetText;
// dll/win32/riched20/editor.h:32: #define InitFormatEtc(fe, cf, med) { (fe).cfFormat=cf; (fe).dwAspect=DVASPECT_CONTENT; (fe).ptd=NULL; (fe).tymed=med; (fe).lindex=-1; }; // gen:f35299839b90
#[allow(unused_macros)]
macro_rules! InitFormatEtc {
    ($fe:expr, $cf:expr, $med:expr $(,)?) => {{
        (*$fe).cfFormat = ($cf) as CLIPFORMAT;
        (*$fe).dwAspect = DVASPECT_CONTENT;
        (*$fe).ptd = core::ptr::null_mut();
        (*$fe).tymed = $med;
        (*$fe).lindex = -1;
    }};
}
#[allow(unused_imports)]
pub(crate) use InitFormatEtc;
// dll/win32/riched20/editor.h:103: header-inline `ME_CharCompare` // gen:87c6efbae5b9
#[allow(dead_code)]
#[inline]
pub unsafe fn ME_CharCompare(a: WCHAR, b: WCHAR, caseSensitive: int) -> int {
    if caseSensitive != 0 {
        (a == b) as int
    } else {
        (towupper(a) == towupper(b)) as int
    }
}
// dll/win32/riched20/editor.h:98: header-inline `ME_IsWSpace` // gen:8649916e445d
#[allow(dead_code)]
#[inline]
pub unsafe fn ME_IsWSpace(ch: WCHAR) -> int {
    (ch > (b'\0' as WCHAR) && ch <= (b' ' as WCHAR)) as int
}
// dll/win32/riched20/editor.h:29: #define RUN_IS_HIDDEN(run) ((run)->style->fmt.dwMask & CFM_HIDDEN && (run)->style->fmt.dwEffects & CFE_HIDDEN) // gen:785c4b01893d
#[allow(unused_macros)]
macro_rules! RUN_IS_HIDDEN {
    ($run:expr $(,)?) => {
        (::win32macros_rust::c_arith::c_ne((::win32macros_rust::c_arith::c_and((*(*$run).style).fmt.dwMask, CFM_HIDDEN)), 0i32) && ::win32macros_rust::c_arith::c_ne((::win32macros_rust::c_arith::c_and((*(*$run).style).fmt.dwEffects, CFE_HIDDEN)), 0i32))
    };
}
#[allow(unused_imports)]
pub(crate) use RUN_IS_HIDDEN;
// dll/win32/riched20/editor.h:318: header-inline `cell_get_di` // gen:860f8409bf79
#[allow(dead_code)]
#[inline]
pub unsafe fn cell_get_di(cell: *mut ME_Cell) -> *mut ME_DisplayItem {
    ((cell as ptrdiff_t) - (core::mem::offset_of!(ME_DisplayItem, member) as ptrdiff_t)) as *mut ME_DisplayItem
}
// dll/win32/riched20/editor.h:46: header-inline `debugstr_run` // gen:de2d2bcafdc7
#[allow(dead_code)]
#[inline]
pub unsafe fn debugstr_run(run: *const ME_Run) -> *const c_char {
    debugstr_wn(get_text(run, 0), (*run).len)
}
// dll/win32/riched20/editor.h:401: header-inline `editor_undo_ignored` // gen:2440499904ef
#[allow(dead_code)]
#[inline]
pub unsafe fn editor_undo_ignored(editor: *mut ME_TextEditor) -> BOOL {
    ((*editor).undo_ctl_state != undoActive || (*editor).nUndoMode == umIgnore) as BOOL
}
// dll/win32/riched20/editor.h:41: header-inline `get_text` // gen:4699d6a48669
#[allow(dead_code)]
#[inline]
pub unsafe fn get_text(run: *const ME_Run, offset: int) -> *mut WCHAR {
    ((*(*(*run).para).text).szData as *mut WCHAR).add(((*run).nCharOfs + offset) as usize)
}
// dll/win32/riched20/editor.h:236: header-inline `para_get_di` // gen:978c2eed57e7
#[allow(dead_code)]
#[inline]
pub unsafe fn para_get_di(para: *mut ME_Paragraph) -> *mut ME_DisplayItem {
    ((para as ptrdiff_t) - (core::mem::offset_of!(ME_DisplayItem, member) as ptrdiff_t)) as *mut ME_DisplayItem
}
// dll/win32/riched20/editor.h:125: header-inline `row_get_di` // gen:67ea12aa99c9
#[allow(dead_code)]
#[inline]
pub unsafe fn row_get_di(row: *mut ME_Row) -> *mut ME_DisplayItem {
    ((row as ptrdiff_t) - (core::mem::offset_of!(ME_DisplayItem, member) as ptrdiff_t)) as *mut ME_DisplayItem
}
// dll/win32/riched20/editor.h:162: header-inline `run_get_di` // gen:184db9038956
#[allow(dead_code)]
#[inline]
pub unsafe fn run_get_di(run: *mut ME_Run) -> *mut ME_DisplayItem {
    ((run as ptrdiff_t) - (core::mem::offset_of!(ME_DisplayItem, member) as ptrdiff_t)) as *mut ME_DisplayItem
}
// ==== end port macros ====
