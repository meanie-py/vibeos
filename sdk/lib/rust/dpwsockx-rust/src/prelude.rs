//! dpwsockx-rust prelude — the single import surface the translated modules use.
//! Bridges the bindgen `types` island and the translated C. Anything bindgen leaves out
//! (CRT, inlines, sibling-C externs, hand-transcribed consts) is declared here ONCE.
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

pub use crate::types::*;
pub use core::ffi::{c_char, c_int, c_long, c_short, c_uchar, c_uint, c_ushort, c_void};
// C's `size_t`: bindgen spells it `usize` inline, so no island carries the name the C uses.
pub type size_t = usize;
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
// <assert.h>-style `assert!`: win32macros_rust's, forwarded so it beats core's prelude `assert!`.
macro_rules! assert {
    ($($t:tt)*) => { ::win32macros_rust::assert!($($t)*) };
}

// The island re-exports the base NT identity: pub use ntdll_sys::nt::*;

// ==== port resolve: tree consensus (generated -- re-run `rustconv port resolve`) ====
pub const DPLAYI_PLAYER_PLAYERLOCAL: u32 = 8; // dplayx-rust/src/types_amd64.rs // gen:f17255d7f2f9
pub const INADDR_ANY: u_long = 0; // nslookup-rust/src/prelude.rs // gen:f764c27b4975
pub const INADDR_BROADCAST: u32 = 0xffff_ffff; // dhcpcsvc-rust/src/prelude.rs // gen:a154f1cab541
pub const IPPROTO_TCP: IPPROTO = IPPROTO_IPPROTO_TCP; // island enum // gen:8a548d300e8b
pub const IPPROTO_UDP: IPPROTO = IPPROTO_IPPROTO_UDP; // island enum // gen:71ebc1b4f68b
extern "C" {
    pub fn calloc(_NumOfElements: usize, _SizeOfElements: usize) -> *mut ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:ac9fcfaa03b4
    pub fn free(_Memory: *mut ::core::ffi::c_void); // tftpd-rust/src/types_i386.rs // gen:129efe726342
    pub fn malloc(_Size: usize) -> *mut ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:0a85876e0f04
}
extern "system" {
    pub fn CloseHandle(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:4a43278b42fd
    pub fn CreateThread( arg1: LPSECURITY_ATTRIBUTES, arg2: DWORD, arg3: LPTHREAD_START_ROUTINE, arg4: PVOID, arg5: DWORD, arg6: PDWORD, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:29214eec4ab3
    pub fn DeleteCriticalSection(arg1: PCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:7893eb6ab4e4
    pub fn EnterCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:b4d73724c7aa
    pub fn GetCurrentThread() -> HANDLE; // aclui-rust/src/types_i386.rs // gen:dde70d52bf8b
    pub fn InitializeCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:4cc9a88dd118
    pub fn LeaveCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:d32c25758174
    pub fn SetThreadDescription(hThread: *mut ::core::ffi::c_void, lpThreadDescription: PCWSTR) -> HRESULT; // winlogon-sys/src/bindgen_i386.rs // gen:071c8128c0c9
    pub fn WSACleanup() -> ::core::ffi::c_int; // netshell-rust/src/types_i386.rs // gen:c37ff922d75d
    pub fn WSACloseEvent(hEvent: HANDLE) -> BOOL; // tftpd-rust/src/types_i386.rs // gen:b06766ed93f8
    pub fn WSACreateEvent() -> HANDLE; // tftpd-rust/src/types_i386.rs // gen:cc19b831d939
    pub fn WSAEnumNetworkEvents( s: SOCKET, hEventObject: HANDLE, lpNetworkEvents: LPWSANETWORKEVENTS, ) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs // gen:8d8d850fad3c
    pub fn WSAEventSelect( s: SOCKET, hEventObject: HANDLE, lNetworkEvents: ::core::ffi::c_long, ) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs // gen:3e70a2967f5e
    pub fn WSAGetLastError() -> ::core::ffi::c_int; // netshell-rust/src/types_i386.rs // gen:4736618eefd8
    pub fn WSAGetOverlappedResult( s: SOCKET, lpOverlapped: LPWSAOVERLAPPED, lpcbTransfer: LPDWORD, fWait: BOOL, lpdwFlags: LPDWORD, ) -> BOOL; // tftpd-rust/src/types_i386.rs // gen:3b26788e9719
    pub fn WSARecv( s: SOCKET, lpBuffers: LPWSABUF, dwBufferCount: DWORD, lpNumberOfBytesRecvd: LPDWORD, lpFlags: LPDWORD, lpOverlapped: LPWSAOVERLAPPED, lpCompletionRoutine: LPWSAOVERLAPPED_COMPLETION_ROUTINE, ) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs // gen:9429a52be539
    pub fn WSASend( s: SOCKET, lpBuffers: LPWSABUF, dwBufferCount: DWORD, lpNumberOfBytesSent: LPDWORD, dwFlags: DWORD, lpOverlapped: LPWSAOVERLAPPED, lpCompletionRoutine: LPWSAOVERLAPPED_COMPLETION_ROUTINE, ) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs // gen:d759f9bc9225
    pub fn WSASendTo( s: SOCKET, lpBuffers: LPWSABUF, dwBufferCount: DWORD, lpNumberOfBytesSent: LPDWORD, dwFlags: DWORD, lpTo: *const sockaddr, iTolen: ::core::ffi::c_int, lpOverlapped: LPWSAOVERLAPPED, lpCompletionRoutine: LPWSAOVERLAPPED_COMPLETION_ROUTINE, ) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs // gen:2d069321fb3b
    pub fn WSASetEvent(hEvent: HANDLE) -> BOOL; // tftpd-rust/src/types_i386.rs // gen:745834c5f2dd
    pub fn WSAStartup(wVersionRequired: WORD, lpWSAData: LPWSADATA) -> ::core::ffi::c_int; // netshell-rust/src/types_i386.rs // gen:2bc062edf0e3
    pub fn WSAWaitForMultipleEvents( cEvents: DWORD, lphEvents: *const HANDLE, fWaitAll: BOOL, dwTimeout: DWORD, fAlertable: BOOL, ) -> DWORD; // tftpd-rust/src/types_i386.rs // gen:14eefe20efd4
    pub fn WaitForSingleObject(hHandle: HANDLE, dwMilliseconds: DWORD) -> DWORD; // aclui-rust/src/types_i386.rs // gen:0d4f240a125e
    pub fn accept(s: SOCKET, addr: *mut sockaddr, addrlen: *mut ::core::ffi::c_int) -> SOCKET; // netshell-rust/src/types_i386.rs // gen:22cde2ad19d5
    pub fn bind( s: SOCKET, addr: *const sockaddr, namelen: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // netshell-rust/src/types_i386.rs // gen:1734ce5e1b79
    pub fn closesocket(s: SOCKET) -> ::core::ffi::c_int; // netshell-rust/src/types_i386.rs // gen:8be542d496f1
    pub fn connect( s: SOCKET, name: *const sockaddr, namelen: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // netshell-rust/src/types_i386.rs // gen:8b68ec0ce263
    pub fn htonl(hostlong: ::core::ffi::c_ulong) -> u_long; // tftpd-rust/src/types_i386.rs // gen:82eff2a95bd0
    pub fn htons(hostshort: ::core::ffi::c_ushort) -> u_short; // tftpd-rust/src/types_i386.rs // gen:ab1de2998ab9
    pub fn listen(s: SOCKET, backlog: ::core::ffi::c_int) -> ::core::ffi::c_int; // netshell-rust/src/types_i386.rs // gen:ac51ca5b9b7e
    pub fn sendto( s: SOCKET, buf: *const ::core::ffi::c_char, len: ::core::ffi::c_int, flags: ::core::ffi::c_int, to: *const sockaddr, tolen: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // netshell-rust/src/types_i386.rs // gen:4428c07c8e9b
    pub fn setsockopt( s: SOCKET, level: ::core::ffi::c_int, optname: ::core::ffi::c_int, optval: *const ::core::ffi::c_char, optlen: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // netshell-rust/src/types_i386.rs // gen:8afd014bab96
    pub fn socket( af: ::core::ffi::c_int, type_: ::core::ffi::c_int, protocol: ::core::ffi::c_int, ) -> SOCKET; // netshell-rust/src/types_i386.rs // gen:c85dde08eeaa
}
// ==== end port resolve ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, RtlUnicodeStringPrintf, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbLengthW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfExW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};
pub use conutils_h::{AnsiText, Binary, CON_STREAM, CON_STREAM_MODE, CON_WRITE_FUNC, ConInitStdStreams, ConInitStdStreamsAndMode, ConMsgPrintf, ConMsgPuts, ConPrintf, ConPrintfV, ConPuts, ConResMsgPrintf, ConResMsgPrintfEx, ConResPrintf, ConResPrintfEx, ConResPrintfV, ConResPuts, ConResPutsEx, ConSetThreadUILanguage, ConStdStreamsSetCacheCodePage, ConStreamGetOSHandle, ConStreamInit, ConStreamInitEx, ConStreamSetCacheCodePage, ConStreamSetMode, ConStreamSetOSHandle, ConStreamWrite, ConWrite, INVALID_CP, K32LoadStringW, PCON_STREAM, StdErr, StdIn, StdOut, UTF16Text, UTF8Text, WideText, csStdErr, csStdIn, csStdOut};
pub use winelist_rust::{list_add_after, list_add_before, list_add_head, list_add_tail, list_count, list_empty, list_head, list_init, list_move_head, list_move_tail, list_next, list_prev, list_remove, list_tail};

// ==== port facts: constants evaluated by clang from the C headers (generated -- `rustconv port resolve`) ====
// ==== end port facts ====

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// DPSP_ADDPLAYERTOGROUPDATA: c2rust, dpwsockx_main.c
pub type DPSP_ADDPLAYERTOGROUPDATA = tagDPSP_ADDPLAYERTOGROUPDATA;
// DPSP_CREATEGROUPDATA: c2rust, dpwsockx_main.c
pub type DPSP_CREATEGROUPDATA = tagDPSP_CREATEGROUPDATA;
// DPSP_DELETEGROUPDATA: c2rust, dpwsockx_main.c
pub type DPSP_DELETEGROUPDATA = tagDPSP_DELETEGROUPDATA;
// DPSP_REMOVEPLAYERFROMGROUPDATA: c2rust, dpwsockx_main.c
pub type DPSP_REMOVEPLAYERFROMGROUPDATA = tagDPSP_REMOVEPLAYERFROMGROUPDATA;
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
    ) -> ::core::ffi::c_int; // dpwsockx_main.c
}
// ==== end port externs ====

// ==== port resolve: wine debug channels (generated) ====
pub type __wine_debug_class = ::core::ffi::c_int; // enum, wine/debug.h
#[repr(C)]
pub struct __wine_debug_channel { // wine/debug.h
    pub flags: ::core::ffi::c_uchar,
    pub name: [::core::ffi::c_char; 15],
}
pub static mut __wine_dbch_dplay: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x64\x70\x6c\x61\x79\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch___default: *mut __wine_debug_channel =
    unsafe { &raw mut __wine_dbch_dplay };
// ==== end wine debug channels ====

// ==== port macros: SDK header macros, lowered from the preprocessor's own expansion (generated -- re-run `rustconv port macros`) ====
#[macro_export] macro_rules! max { ($p0:expr, $p1:expr $(,)?) => { (if ((($p0 > $p1) as c_int)) as isize != 0 { $p0 } else { $p1 }) }; } // gen:29bb71d79dfd
pub const DPERR_CONNECTIONLOST: HRESULT = (((((((1) as c_uint) << 31) | (((0x877) as c_uint) << 16)) | ((360) as c_uint))) as HRESULT); // gen:c43c1fe3cc29
pub const DPERR_GENERIC: HRESULT = ((0x80004005u32) as HRESULT); // gen:24b63ba830c9
pub const DPERR_OUTOFMEMORY: HRESULT = ((0x8007000Eu32) as HRESULT); // gen:9ddbc367c5f4
pub const DPERR_UNAVAILABLE: HRESULT = (((((((1) as c_uint) << 31) | (((0x877) as c_uint) << 16)) | ((250) as c_uint))) as HRESULT); // gen:c4f05dfb6169
pub const DPERR_UNSUPPORTED: HRESULT = ((0x80004001u32) as HRESULT); // gen:9b11489c432b
pub const DP_OK: HRESULT = ((0) as HRESULT); // gen:0e7fe3fa6b12
#[inline] // gen:da4f50d1cf43
pub unsafe fn IDirectPlaySP_GetSPData(This: *mut IDirectPlaySP, lplpData: *mut LPVOID, dwDataSize: LPDWORD, dwFlags: DWORD) -> HRESULT { ((*(*This).lpVtbl).GetSPData.unwrap_unchecked())(This, lplpData, dwDataSize, dwFlags) } // widl C wrapper
#[inline] // gen:6dd60669d876
pub unsafe fn IDirectPlaySP_GetSPPlayerData(This: *mut IDirectPlaySP, idPlayer: DPID, lplpData: *mut LPVOID, lpdwDataSize: LPDWORD, dwFlags: DWORD) -> HRESULT { ((*(*This).lpVtbl).GetSPPlayerData.unwrap_unchecked())(This, idPlayer, lplpData, lpdwDataSize, dwFlags) } // widl C wrapper
#[inline] // gen:e2b9349706ee
pub unsafe fn IDirectPlaySP_HandleMessage(This: *mut IDirectPlaySP, lpMessageBody: LPVOID, dwMessageBodySize: DWORD, lpMessageHeader: LPVOID) -> HRESULT { ((*(*This).lpVtbl).HandleMessage.unwrap_unchecked())(This, lpMessageBody, dwMessageBodySize, lpMessageHeader) } // widl C wrapper
#[inline] // gen:20ab82714998
pub unsafe fn IDirectPlaySP_SetSPData(This: *mut IDirectPlaySP, lpData: LPVOID, dwDataSize: DWORD, dwFlags: DWORD) -> HRESULT { ((*(*This).lpVtbl).SetSPData.unwrap_unchecked())(This, lpData, dwDataSize, dwFlags) } // widl C wrapper
#[inline] // gen:b352edafc712
pub unsafe fn IDirectPlaySP_SetSPPlayerData(This: *mut IDirectPlaySP, idPlayer: DPID, lpData: LPVOID, dwDataSize: DWORD, dwFlags: DWORD) -> HRESULT { ((*(*This).lpVtbl).SetSPPlayerData.unwrap_unchecked())(This, idPlayer, lpData, dwDataSize, dwFlags) } // widl C wrapper
pub const INVALID_SOCKET: SOCKET = (((!0)) as SOCKET); // gen:ad0dd9680c36
pub const S_OK: HRESULT = ((0) as HRESULT); // gen:9969a2c48b97
pub type WSAEVENT = HANDLE; // gen:527ff0ce96ba
pub type WSAOVERLAPPED = OVERLAPPED; // gen:c7781217ddd3
pub const WSA_WAIT_FAILED: DWORD = (((-(1 as c_int))) as DWORD); // gen:4edf45aa15c6
pub use crate::{max};
// ==== end SDK header macros ====

// ==== port macros: the module's own C macros (generated -- `rustconv port macros`) ====
// dll/directx/wine/dpwsockx/dpwsockx_dll.h:135: #define DPSP_MSG_MAKE_MIXED(s, t) ((s) | (t)) // gen:d32223b75336
#[allow(unused_macros)]
macro_rules! DPSP_MSG_MAKE_MIXED {
    ($s:expr, $t:expr $(,)?) => {
        (::win32macros_rust::c_arith::c_or(($s), ($t)))
    };
}
#[allow(unused_imports)]
pub(crate) use DPSP_MSG_MAKE_MIXED;
// dll/directx/wine/dpwsockx/dpwsockx_dll.h:136: #define DPSP_MSG_SIZE(m) ((m) & 0x000FFFFF) // gen:70cf5e81f2d5
#[allow(unused_macros)]
macro_rules! DPSP_MSG_SIZE {
    ($m:expr $(,)?) => {
        (::win32macros_rust::c_arith::c_and(($m), 0x000FFFFFi32))
    };
}
#[allow(unused_imports)]
pub(crate) use DPSP_MSG_SIZE;
// ==== end port macros ====
