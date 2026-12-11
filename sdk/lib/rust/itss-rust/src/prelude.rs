//! itss-rust prelude — the single import surface the translated modules use.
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
pub use win32macros_rust::{ALIGN_UP, ARRAYSIZE, ARRAY_SIZE, ASSERT, C_ASSERT, CopyMemory, DBG_TYPECHECK, DBG_UNREFERENCED_LOCAL_VARIABLE, DECLARE_CONST_UNICODE_STRING, DPRINT1, DWLP_DLGPROC, DWLP_MSGRESULT, DWLP_USER, ERR_ON, FAILED_UNEXPECTEDLY, FD_SET, FD_ZERO, FIELD_OFFSET, FIXME_ON, GET_WHEEL_DELTA_WPARAM, GET_X_LPARAM, GET_Y_LPARAM, GetAValue, GetBValue, GetGValue, GetRValue, HIBYTE, HIWORD, HRESULT_FROM_WIN32, HandleToUlong, IDE_SET_ADVANCE_PIO_MODE, IDE_SET_DEFAULT_PIO_MODE, IDE_SET_MWDMA_MODE, IDE_SET_SWDMA_MODE, IDE_SET_UDMA_MODE, INVALID_HANDLE_VALUE, IS_INTRESOURCE, InitializeObjectAttributes, IntToPtr, InterlockedCompareExchange, InterlockedCompareExchangePointer, InterlockedDecrement, InterlockedDecrement64, InterlockedExchange, InterlockedExchangePointer, InterlockedIncrement, InterlockedIncrement64, IsContainerPartition, IsEqualGUID, IsFTPartition, IsRecognizedPartition, LANGIDFROMLCID, LOBYTE, LOWORD, LongToHandle, LongToPtr, MAKEINTATOM, MAKEINTRESOURCEA, MAKEINTRESOURCEW, MAKELANGID, MAKELCID, MAKELONG, MAKEWORD, MoveMemory, PAGE_ROUND_UP, PRIMARYLANGID, PtrToInt, PtrToLong, PtrToUint, PtrToUlong, RGB, RGBA, RTL_CONSTANT_STRING, RTL_CONTAINS_FIELD, RTL_FIELD_SIZE, RTL_NUMBER_OF, RTL_NUMBER_OF_FIELD, RTL_SIZEOF_THROUGH_FIELD, RtlCopyMemory, RtlFillMemory, RtlGetProcessHeap, RtlMoveMemory, RtlSecureZeroMemory, RtlZeroMemory, SORTIDFROMLCID, SRB_STATUS, SUBLANGID, SecureZeroMemory, TRACE_ON, UIntToPtr, ULongToHandle, ULongToPtr, UNICODE_NULL, UNIMPLEMENTED_DBGBREAK, UNREACHABLE, UNREFERENCED_PARAMETER, UintToPtr, UlongToHandle, UlongToPtr, WARN_ON, WINE_ERR, WINE_ERR_, WINE_FIXME, WINE_FIXME_, WINE_TRACE, WINE_TRACE_, WINE_WARN, WINE_WARN_, ZeroMemory, __HRESULT_FROM_WIN32, __debugbreak, __p___argc, __p___argv, __p___wargv, __p__environ, __p__pgmptr, __p__wenviron, __p__wpgmptr, __wine_dprintf, __wine_is_debug_on, _byteswap_uint64, _byteswap_ulong, _byteswap_ushort, _countof, debugstr_a, debugstr_an, debugstr_fourcc, debugstr_guid, debugstr_time, debugstr_variant, debugstr_vt, debugstr_w, debugstr_wn, heap_alloc, heap_alloc_zero, heap_calloc, heap_free, heap_realloc, iswalnum, iswalpha, iswcntrl, iswdigit, iswgraph, iswlower, iswprint, iswpunct, iswspace, iswupper, iswxdigit, lrintf, strlenW, tolowerW, wide_bytes, wine_dbgstr_a, wine_dbgstr_fourcc, wine_dbgstr_guid, wine_dbgstr_longlong, wine_dbgstr_point, wine_dbgstr_rect, wine_dbgstr_variant, wine_dbgstr_vt, wine_dbgstr_w};

// The island re-exports the base NT identity: pub use ntdll_sys::nt::*;

// ==== port resolve: tree consensus (generated -- re-run `rustconv port resolve`) ====
pub const BINDSTATUS_BEGINDOWNLOADDATA: BINDSTATUS = BINDSTATUS_BINDSTATUS_BEGINDOWNLOADDATA; // island enum // gen:95158e908733
pub const BINDSTATUS_MIMETYPEAVAILABLE: BINDSTATUS = BINDSTATUS_BINDSTATUS_MIMETYPEAVAILABLE; // island enum // gen:7e128dce3f96
pub const BINDSTATUS_SENDINGREQUEST: BINDSTATUS = BINDSTATUS_BINDSTATUS_SENDINGREQUEST; // island enum // gen:db4eb119719c
pub const BSCF_DATAFULLYAVAILABLE: __WIDL_urlmon_generated_name_00000012 = __WIDL_urlmon_generated_name_00000012_BSCF_DATAFULLYAVAILABLE; // island enum // gen:f71ef5cc8891
pub const BSCF_FIRSTDATANOTIFICATION: __WIDL_urlmon_generated_name_00000012 = __WIDL_urlmon_generated_name_00000012_BSCF_FIRSTDATANOTIFICATION; // island enum // gen:b093660276ea
pub const PARSE_CANONICALIZE: _tagPARSEACTION = _tagPARSEACTION_PARSE_CANONICALIZE; // island enum // gen:8c2a8278ca0b
pub const PARSE_SECURITY_URL: _tagPARSEACTION = _tagPARSEACTION_PARSE_SECURITY_URL; // island enum // gen:bb5af0ead942
pub const STATFLAG_NONAME: tagSTATFLAG = tagSTATFLAG_STATFLAG_NONAME; // island enum // gen:59d11b33bab1
pub const STGTY_STORAGE: tagSTGTY = tagSTGTY_STGTY_STORAGE; // island enum // gen:51e90c84010e
pub const STGTY_STREAM: tagSTGTY = tagSTGTY_STGTY_STREAM; // island enum // gen:1482e1c27697
pub const STREAM_SEEK_CUR: tagSTREAM_SEEK = tagSTREAM_SEEK_STREAM_SEEK_CUR; // island enum // gen:ec521b1a7826
pub const STREAM_SEEK_END: tagSTREAM_SEEK = tagSTREAM_SEEK_STREAM_SEEK_END; // island enum // gen:3e0fe9a07122
pub const STREAM_SEEK_SET: tagSTREAM_SEEK = tagSTREAM_SEEK_STREAM_SEEK_SET; // island enum // gen:81c4d98412a0
pub const __WINE_DBCL_FIXME: __wine_debug_class = __wine_debug_class___WINE_DBCL_FIXME; // island enum // gen:f2b6a937ca05
pub const __WINE_DBCL_TRACE: __wine_debug_class = __wine_debug_class___WINE_DBCL_TRACE; // island enum // gen:344450ff492f
extern "C" {
    pub fn fprintf( _File: *mut FILE, _Format: *const ::core::ffi::c_char, ... ) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs // gen:8fca8ba1ebac
    pub fn ros_dbg_log( cls: ::core::ffi::c_uint, ch: *mut __wine_debug_channel, file: *const ::core::ffi::c_char, func: *const ::core::ffi::c_char, line: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ... ) -> ::core::ffi::c_int; // winegdi-rust/src/types_i386.rs // gen:3291f684b033
    #[link_name = "_snwprintf"]
    pub fn swprintf(s: *mut u16, n: usize, fmt: *const u16, ...) -> c_int; // comdlg32-rust/src/prelude.rs // gen:190a2356c9e8
    pub fn wcschr(_Str: *const u16, _Ch: u16) -> *const u16; // tftpd-rust/src/types_i386.rs // gen:353263a15129
    pub fn wcsrchr(_Str: *const u16, _Ch: u16) -> *const u16; // tftpd-rust/src/types_i386.rs // gen:189ab473992d
    pub fn wcsstr(_Str: *const u16, _SubStr: *const u16) -> *const u16; // tftpd-rust/src/types_i386.rs // gen:7cf3c8c98827
}
extern "system" {
    pub fn CloseHandle(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:4a43278b42fd
    pub fn CoTaskMemAlloc(size: SIZE_T) -> LPVOID; // aclui-rust/src/types_i386.rs // gen:08edf66ac946
    pub fn CoTaskMemFree(ptr: LPVOID); // aclui-rust/src/types_i386.rs // gen:846a5162273d
    pub fn CreateFileW( arg1: LPCWSTR, arg2: DWORD, arg3: DWORD, arg4: LPSECURITY_ATTRIBUTES, arg5: DWORD, arg6: DWORD, arg7: HANDLE, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:90b2fdf62411
    pub fn DeleteCriticalSection(arg1: PCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:7893eb6ab4e4
    pub fn DuplicateHandle( arg1: HANDLE, arg2: HANDLE, arg3: HANDLE, arg4: PHANDLE, arg5: DWORD, arg6: BOOL, arg7: DWORD, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:adcab531758b
    pub fn EnterCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:b4d73724c7aa
    pub fn GetCurrentProcess() -> HANDLE; // aclui-rust/src/types_i386.rs // gen:0dfc645e02a4
    pub fn GetProcessHeap() -> HANDLE; // aclui-rust/src/types_i386.rs // gen:8b50fa1e44f3
    pub fn HeapAlloc(arg1: HANDLE, arg2: DWORD, arg3: SIZE_T) -> PVOID; // aclui-rust/src/types_i386.rs // gen:3aaa7317691b
    pub fn HeapFree(arg1: HANDLE, arg2: DWORD, arg3: PVOID) -> BOOL; // aclui-rust/src/types_i386.rs // gen:cd40b76d9b6b
    pub fn InitializeCriticalSectionEx( lpCriticalSection: LPCRITICAL_SECTION, dwSpinCount: u32, Flags: u32, ) -> BOOL; // msvcrt-sys/src/bindgen_i386.rs // gen:90fdae6c8e87
    pub fn LeaveCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:d32c25758174
    pub fn MultiByteToWideChar( arg1: UINT, arg2: DWORD, arg3: LPCSTR, arg4: ::core::ffi::c_int, arg5: LPWSTR, arg6: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:364345b52ec2
    pub fn ReadFile( arg1: HANDLE, arg2: PVOID, arg3: DWORD, arg4: PDWORD, arg5: LPOVERLAPPED, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:49bda6930c6d
    pub fn SetFilePointerEx( arg1: HANDLE, arg2: LARGE_INTEGER, arg3: PLARGE_INTEGER, arg4: DWORD, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:714a68e003fa
    pub fn UrlUnescapeW(arg1: LPWSTR, arg2: LPWSTR, pcchUnescaped: LPDWORD, arg3: DWORD) -> HRESULT; // acppage-rust/src/types_i386.rs // gen:c60a469dfff6
    pub fn lstrcatW(lpString1: LPWSTR, lpString2: LPCWSTR) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:09f7e4d3dd9f
    pub fn lstrcpyW(lpString1: LPWSTR, lpString2: LPCWSTR) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:eea6eb419b40
    pub fn lstrcpynW(arg1: LPWSTR, arg2: LPCWSTR, arg3: ::core::ffi::c_int) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:0abd4a9770ae
    pub fn lstrlenW(arg1: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:244f3df56f54
}
// ==== end port resolve ====

// ==== port resolve: cross-TU definitions (generated) ====
pub use crate::itss::protocol::ITSProtocol_create;
pub use crate::itss::storage::ITSS_StgOpenStorage;
pub use crate::itss::moniker::ITS_IParseDisplayName_create;
pub use crate::itss::chm_lib::Int32;
pub use crate::itss::chm_lib::Int64;
pub use crate::itss::lzx::LZXdecompress;
pub use crate::itss::lzx::LZXinit;
pub use crate::itss::lzx::LZXreset;
pub use crate::itss::lzx::LZXteardown;
pub use crate::itss::lzx::UBYTE;
pub use crate::itss::chm_lib::UChar;
pub use crate::itss::chm_lib::UInt32;
pub use crate::itss::chm_lib::UInt64;
pub use crate::itss::lzx::UWORD;
pub use crate::itss::chm_lib::chmLzxcResetTable;
// ==== end cross-TU definitions ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, RtlUnicodeStringPrintf, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbLengthW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfExW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};
pub use conutils_h::{AnsiText, Binary, CON_STREAM, CON_STREAM_MODE, CON_WRITE_FUNC, ConInitStdStreams, ConInitStdStreamsAndMode, ConMsgPrintf, ConMsgPuts, ConPrintf, ConPrintfV, ConPuts, ConResMsgPrintf, ConResMsgPrintfEx, ConResPrintf, ConResPrintfEx, ConResPrintfV, ConResPuts, ConResPutsEx, ConSetThreadUILanguage, ConStdStreamsSetCacheCodePage, ConStreamGetOSHandle, ConStreamInit, ConStreamInitEx, ConStreamSetCacheCodePage, ConStreamSetMode, ConStreamSetOSHandle, ConStreamWrite, ConWrite, INVALID_CP, K32LoadStringW, PCON_STREAM, StdErr, StdIn, StdOut, UTF16Text, UTF8Text, WideText, csStdErr, csStdIn, csStdOut};

// ==== port facts: constants evaluated by clang from the C headers (generated -- `rustconv port resolve`) ====
pub const INET_E_DEFAULT_ACTION: HRESULT = 0x800C0011_u32 as HRESULT; // clang, protocol.c
pub const INET_E_USE_DEFAULT_PROTOCOLHANDLER: HRESULT = 0x800C0011_u32 as HRESULT; // clang, protocol.c
// ==== end port facts ====

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// LZXstate: c2rust, lzx.c
#[derive(Copy, Clone)]
#[repr(C)]
pub struct LZXstate {
    pub window: *mut UBYTE,
    pub window_size: ULONG,
    pub actual_size: ULONG,
    pub window_posn: ULONG,
    pub R0: ULONG,
    pub R1: ULONG,
    pub R2: ULONG,
    pub main_elements: UWORD,
    pub header_read: ::core::ffi::c_int,
    pub block_type: UWORD,
    pub block_length: ULONG,
    pub block_remaining: ULONG,
    pub frames_read: ULONG,
    pub intel_filesize: LONG,
    pub intel_curpos: LONG,
    pub intel_started: ::core::ffi::c_int,
    pub PRETREE_table: [UWORD; 104],
    pub PRETREE_len: [UBYTE; 84],
    pub MAINTREE_table: [UWORD; 5408],
    pub MAINTREE_len: [UBYTE; 720],
    pub LENGTH_table: [UWORD; 4596],
    pub LENGTH_len: [UBYTE; 314],
    pub ALIGNED_table: [UWORD; 144],
    pub ALIGNED_len: [UBYTE; 72],
}
// chmFile: c2rust, chm_lib.c
#[derive(Copy, Clone)]
#[repr(C)]
pub struct chmFile {
    pub fd: HANDLE,
    pub mutex: CRITICAL_SECTION,
    pub lzx_mutex: CRITICAL_SECTION,
    pub cache_mutex: CRITICAL_SECTION,
    pub dir_offset: UInt64,
    pub dir_len: UInt64,
    pub data_offset: UInt64,
    pub index_root: Int32,
    pub index_head: Int32,
    pub block_len: UInt32,
    pub span: UInt64,
    pub rt_unit: chmUnitInfo,
    pub cn_unit: chmUnitInfo,
    pub reset_table: chmLzxcResetTable,
    pub compression_enabled: ::core::ffi::c_int,
    pub window_size: UInt32,
    pub reset_interval: UInt32,
    pub reset_blkcount: UInt32,
    pub lzx_state: *mut LZXstate,
    pub lzx_last_block: ::core::ffi::c_int,
    pub cache_blocks: *mut *mut UChar,
    pub cache_block_indices: *mut Int64,
    pub cache_num_blocks: Int32,
}
// ==== end port local types ====

// ==== port externs: C functions declared outside the island -- c2rust signature, clang calling convention (generated -- `rustconv port resolve`) ====
extern "C" {
    pub fn _wcsicmp(_Str1: *const u16, _Str2: *const u16) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs
    pub fn _wcsnicmp(_Str1: *const u16, _Str2: *const u16, _MaxCount: usize) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs
}
extern "system" {
    pub fn FindMimeFromData(
        _: LPBC,
        _: LPCWSTR,
        _: LPVOID,
        _: DWORD,
        _: LPCWSTR,
        _: DWORD,
        _: *mut LPWSTR,
        _: DWORD,
    ) -> HRESULT; // protocol.c
    pub fn ReleaseBindInfo(_: *mut BINDINFO); // protocol.c
}
pub use crate::prelude::_wcsicmp as wcsicmp; // sdk alias
pub use crate::prelude::_wcsnicmp as wcsnicmp; // sdk alias
// ==== end port externs ====

// ==== port resolve: wine debug channels (generated) ====
pub static mut __wine_dbch_itss: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x69\x74\x73\x73\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch___default: *mut __wine_debug_channel =
    unsafe { &raw mut __wine_dbch_itss };
// ==== end wine debug channels ====


// ==== port macros: SDK header macros, lowered from the preprocessor's own expansion (generated -- re-run `rustconv port macros`) ====
pub const CLASS_E_CLASSNOTAVAILABLE: HRESULT = ((0x80040111u32) as HRESULT); // gen:1197fd83f980
pub const CLASS_E_NOAGGREGATION: HRESULT = ((0x80040110u32) as HRESULT); // gen:01676cfea511
pub const E_FAIL: HRESULT = ((0x80004005u32) as HRESULT); // gen:1275c1cb9e8d
pub const E_NOINTERFACE: HRESULT = ((0x80004002u32) as HRESULT); // gen:80daa5b2ffa6
pub const E_NOTIMPL: HRESULT = ((0x80004001u32) as HRESULT); // gen:cbf314acc21c
pub const E_OUTOFMEMORY: HRESULT = ((0x8007000Eu32) as HRESULT); // gen:98bee37aa995
#[inline] // gen:dc9a16403a7a
pub unsafe fn IClassFactory_AddRef(This: *mut IClassFactory) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:15f7ae279c64
pub unsafe fn IEnumSTATSTG_AddRef(This: *mut IEnumSTATSTG) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:9fc3aa0d3908
pub unsafe fn IITStorage_AddRef(This: *mut IITStorage) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:d1edaf6f1420
pub unsafe fn IInternetBindInfo_GetBindInfo(This: *mut IInternetBindInfo, grfBINDF: *mut DWORD, pbindinfo: *mut BINDINFO) -> HRESULT { ((*(*This).lpVtbl).GetBindInfo.unwrap_unchecked())(This, grfBINDF, pbindinfo) } // widl C wrapper
#[inline] // gen:8c33a64ed0fd
pub unsafe fn IInternetProtocolSink_ReportData(This: *mut IInternetProtocolSink, grfBSCF: DWORD, ulProgress: ULONG, ulProgressMax: ULONG) -> HRESULT { ((*(*This).lpVtbl).ReportData.unwrap_unchecked())(This, grfBSCF, ulProgress, ulProgressMax) } // widl C wrapper
#[inline] // gen:3d506e02ba64
pub unsafe fn IInternetProtocolSink_ReportProgress(This: *mut IInternetProtocolSink, ulStatusCode: ULONG, szStatusText: LPCWSTR) -> HRESULT { ((*(*This).lpVtbl).ReportProgress.unwrap_unchecked())(This, ulStatusCode, szStatusText) } // widl C wrapper
#[inline] // gen:928fa1611c07
pub unsafe fn IInternetProtocolSink_ReportResult(This: *mut IInternetProtocolSink, hrResult: HRESULT, dwError: DWORD, szResult: LPCWSTR) -> HRESULT { ((*(*This).lpVtbl).ReportResult.unwrap_unchecked())(This, hrResult, dwError, szResult) } // widl C wrapper
#[inline] // gen:ec6118064b61
pub unsafe fn IInternetProtocol_AddRef(This: *mut IInternetProtocol) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:88db4a5d074b
pub unsafe fn IInternetProtocol_QueryInterface(This: *mut IInternetProtocol, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:63a0a3f1e29c
pub unsafe fn IInternetProtocol_Release(This: *mut IInternetProtocol) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:da886eba39c7
pub unsafe fn IMoniker_AddRef(This: *mut IMoniker) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
pub const INET_E_DATA_NOT_AVAILABLE: HRESULT = ((0x800C0007u32) as HRESULT); // gen:3434e53bc143
#[inline] // gen:2439ed27f616
pub unsafe fn IParseDisplayName_AddRef(This: *mut IParseDisplayName) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:c9b331d30869
pub unsafe fn IStorage_AddRef(This: *mut IStorage) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:3a0975db5f72
pub unsafe fn IStorage_OpenStorage(This: *mut IStorage, pwcsName: LPCOLESTR, pstgPriority: *mut IStorage, grfMode: DWORD, snbExclude: SNB, reserved: DWORD, ppstg: *mut *mut IStorage) -> HRESULT { ((*(*This).lpVtbl).OpenStorage.unwrap_unchecked())(This, pwcsName, pstgPriority, grfMode, snbExclude, reserved, ppstg) } // widl C wrapper
#[inline] // gen:f71eab8c5ed0
pub unsafe fn IStorage_OpenStream(This: *mut IStorage, pwcsName: LPCOLESTR, reserved1: *mut ::core::ffi::c_void, grfMode: DWORD, reserved2: DWORD, ppstm: *mut *mut IStream) -> HRESULT { ((*(*This).lpVtbl).OpenStream.unwrap_unchecked())(This, pwcsName, reserved1, grfMode, reserved2, ppstm) } // widl C wrapper
#[inline] // gen:03ba0b2f93c4
pub unsafe fn IStorage_Release(This: *mut IStorage) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:0a1347f446dd
pub unsafe fn IStream_AddRef(This: *mut IStream) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:6ad0b58c268c
pub unsafe fn IUnknown_AddRef(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:38acc17a31e7
pub unsafe fn IUnknown_QueryInterface(This: *mut IUnknown, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:aa234a85a98a
pub unsafe fn IUnknown_Release(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
pub const MK_E_SYNTAX: HRESULT = ((0x800401E4u32) as HRESULT); // gen:6cdf4aa23f4b
pub type REFCLSID = *const CLSID; // gen:4a91e3a9efb2
pub type REFIID = *const IID; // gen:c79168ffaea6
pub const STG_E_ACCESSDENIED: HRESULT = ((0x80030005u32) as HRESULT); // gen:273b6a1444cc
pub const STG_E_FILENOTFOUND: HRESULT = ((0x80030002u32) as HRESULT); // gen:7dd51827812c
pub const STG_E_INVALIDNAME: HRESULT = ((0x800300FCu32) as HRESULT); // gen:2f8c4514c9cf
pub const STG_E_INVALIDPOINTER: HRESULT = ((0x80030009u32) as HRESULT); // gen:f6fa9efa2e9d
pub const S_FALSE: HRESULT = ((1) as HRESULT); // gen:b1b8213e7dac
pub const S_OK: HRESULT = ((0) as HRESULT); // gen:9969a2c48b97
// ==== end SDK header macros ====

// ==== port macros: the module's own C macros (generated -- `rustconv port macros`) ====
// dll/win32/itss/chm_lib.c:70: #define CHM_ACQUIRE_LOCK(a) do { EnterCriticalSection(&(a)); } while(0) // gen:df4d6d16e55e
#[allow(unused_macros)]
macro_rules! CHM_ACQUIRE_LOCK {
    ($a:expr $(,)?) => {{
        EnterCriticalSection(&mut ($a));
    }};
}
#[allow(unused_imports)]
pub(crate) use CHM_ACQUIRE_LOCK;
// dll/win32/itss/chm_lib.c:78: #define CHM_CLOSE_FILE(fd) CloseHandle((fd)) // gen:716241a5f71a
#[allow(unused_macros)]
macro_rules! CHM_CLOSE_FILE {
    ($fd:expr $(,)?) => {
        (CloseHandle(($fd)))
    };
}
#[allow(unused_imports)]
pub(crate) use CHM_CLOSE_FILE;
// dll/win32/itss/chm_lib.c:73: #define CHM_RELEASE_LOCK(a) do { LeaveCriticalSection(&(a)); } while(0) // gen:21c491a9c236
#[allow(unused_macros)]
macro_rules! CHM_RELEASE_LOCK {
    ($a:expr $(,)?) => {{
        LeaveCriticalSection(&mut ($a));
    }};
}
#[allow(unused_imports)]
pub(crate) use CHM_RELEASE_LOCK;
// dll/win32/itss/itsstor.h:39: header-inline `ITSS_LockModule` // gen:35b3f59027ad
#[allow(dead_code)]
#[inline]
pub unsafe fn ITSS_LockModule() {
    InterlockedIncrement(&mut dll_count);
}
// dll/win32/itss/itsstor.h:40: header-inline `ITSS_UnlockModule` // gen:2e24f9eee0e6
#[allow(dead_code)]
#[inline]
pub unsafe fn ITSS_UnlockModule() {
    InterlockedDecrement(&mut dll_count);
}
// lzx.c's ENSURE_BITS/PEEK_BITS/REMOVE_BITS/READ_BITS (and the Huffman macros) are
// HAND-PORTED in itss/lzx_bits.rs, included per function: they name the caller's locals.
// ==== end port macros ====
