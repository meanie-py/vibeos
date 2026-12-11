//! hnetcfg-rust prelude — the single import surface the translated modules use.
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
pub const CP_UTF8: u32 = 65001; // advapi32-sys/src/bindgen_amd64.rs // gen:4c4141e8eb84
pub const INetFwAuthorizedApplication_tid: type_id = type_id_INetFwAuthorizedApplication_tid; // island enum // gen:32b5646e5937
pub const INetFwAuthorizedApplications_tid: type_id = type_id_INetFwAuthorizedApplications_tid; // island enum // gen:ad1b1aa73321
pub const INetFwMgr_tid: type_id = type_id_INetFwMgr_tid; // island enum // gen:00cc880a0355
pub const INetFwOpenPort_tid: type_id = type_id_INetFwOpenPort_tid; // island enum // gen:b24bf995e687
pub const INetFwOpenPorts_tid: type_id = type_id_INetFwOpenPorts_tid; // island enum // gen:316a0ef8403e
pub const INetFwPolicy2_tid: type_id = type_id_INetFwPolicy2_tid; // island enum // gen:fe679290c0c5
pub const INetFwPolicy_tid: type_id = type_id_INetFwPolicy_tid; // island enum // gen:24fc96f466ed
pub const INetFwProfile_tid: type_id = type_id_INetFwProfile_tid; // island enum // gen:7a05a2575435
pub const INetFwRule_tid: type_id = type_id_INetFwRule_tid; // island enum // gen:5dbda6691253
pub const INetFwRules_tid: type_id = type_id_INetFwRules_tid; // island enum // gen:e771f0241c4e
pub const IPPROTO_UDP: IPPROTO = IPPROTO_IPPROTO_UDP; // island enum // gen:71ebc1b4f68b
pub const IStaticPortMappingCollection_tid: type_id = type_id_IStaticPortMappingCollection_tid; // island enum // gen:05c1dbf5c7d1
pub const IStaticPortMapping_tid: type_id = type_id_IStaticPortMapping_tid; // island enum // gen:63704599bccc
pub const IUPnPNAT_tid: type_id = type_id_IUPnPNAT_tid; // island enum // gen:95296286a9b0
pub const NET_FW_IP_PROTOCOL_TCP: NET_FW_IP_PROTOCOL_ = NET_FW_IP_PROTOCOL__NET_FW_IP_PROTOCOL_TCP; // island enum // gen:ae483ab9cd67
pub const NET_FW_IP_PROTOCOL_UDP: NET_FW_IP_PROTOCOL_ = NET_FW_IP_PROTOCOL__NET_FW_IP_PROTOCOL_UDP; // island enum // gen:aaa4b09b3cbd
pub const NET_FW_IP_VERSION_ANY: NET_FW_IP_VERSION_ = NET_FW_IP_VERSION__NET_FW_IP_VERSION_ANY; // island enum // gen:e6da132ad5ea
pub const VT_DISPATCH: u16 = 9; // mi-rust/src/sys.rs // gen:f8fbe78a9002
pub const XmlNodeType_Element: XmlNodeType = XmlNodeType_XmlNodeType_Element; // island enum // gen:9a1953184bdb
pub const XmlNodeType_EndElement: XmlNodeType = XmlNodeType_XmlNodeType_EndElement; // island enum // gen:fed647ba25a6
pub const XmlNodeType_None: XmlNodeType = XmlNodeType_XmlNodeType_None; // island enum // gen:229687422a99
pub const XmlNodeType_Text: XmlNodeType = XmlNodeType_XmlNodeType_Text; // island enum // gen:669674ebb7a8
pub const __WINE_DBCL_FIXME: __wine_debug_class = 0; // comctl32-rust/src/prelude.rs // gen:2780c6213b17
pub const __WINE_DBCL_TRACE: __wine_debug_class = 3; // activeds-rust/src/prelude.rs // gen:845fcd2ce5ae
extern "C" {
    pub fn _wtoi(_Str: *const u16) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs // gen:638fc5e09858
    pub fn atoi(_Str: *const ::core::ffi::c_char) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs // gen:8bb93231ce47
    pub fn calloc(_NumOfElements: usize, _SizeOfElements: usize) -> *mut ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:ac9fcfaa03b4
    pub fn free(_Memory: *mut ::core::ffi::c_void); // tftpd-rust/src/types_i386.rs // gen:129efe726342
    pub fn malloc(_Size: usize) -> *mut ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:0a85876e0f04
    pub fn realloc(_Memory: *mut ::core::ffi::c_void, _NewSize: usize) -> *mut ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:005a307f30f1
    pub fn strlen(_Str: *const ::core::ffi::c_char) -> usize; // tftpd-rust/src/types_i386.rs // gen:94aae5f3c72f
    pub fn strtok( _Str: *mut ::core::ffi::c_char, _Delim: *const ::core::ffi::c_char, ) -> *mut ::core::ffi::c_char; // tftpd-rust/src/types_i386.rs // gen:ea9a38dae0c0
    #[link_name = "_snwprintf"]
    pub fn swprintf(s: *mut u16, n: usize, fmt: *const u16, ...) -> c_int; // comdlg32-rust/src/prelude.rs // gen:190a2356c9e8
    pub fn wcscmp(_Str1: *const u16, _Str2: *const u16) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs // gen:2fd78daa01b3
    pub fn wcscpy(_Dest: *mut u16, _Source: *const u16) -> *mut u16; // tftpd-rust/src/types_i386.rs // gen:7dd539a8e42e
    pub fn wcslen(_Str: *const u16) -> usize; // tftpd-rust/src/types_i386.rs // gen:9965a43d4532
}
extern "system" {
    pub fn AcquireSRWLockExclusive(Lock: PRTL_SRWLOCK); // kernel32-vista-rust/src/sync.rs // gen:9f79e08ae8fb
    pub fn DisableThreadLibraryCalls(arg1: HMODULE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:111127023c7f
    pub fn GetFullPathNameW(arg1: LPCWSTR, arg2: DWORD, arg3: LPWSTR, arg4: *mut LPWSTR) -> DWORD; // aclui-rust/src/types_i386.rs // gen:496f60eb8c23
    pub fn GetLastError() -> DWORD; // aclui-rust/src/types_i386.rs // gen:50e246193424
    pub fn GetLongPathNameW(arg1: LPCWSTR, arg2: LPWSTR, arg3: DWORD) -> DWORD; // aclui-rust/src/types_i386.rs // gen:5ed44b06e6ba
    pub fn LoadRegTypeLib( arg1: *const GUID, arg2: WORD, arg3: WORD, arg4: LCID, arg5: *mut *mut ITypeLib, ) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:ebb4b88a684c
    pub fn MultiByteToWideChar( arg1: UINT, arg2: DWORD, arg3: LPCSTR, arg4: ::core::ffi::c_int, arg5: LPWSTR, arg6: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:364345b52ec2
    pub fn ReleaseSRWLockExclusive(Lock: PRTL_SRWLOCK); // kernel32-vista-rust/src/sync.rs // gen:44a45e97e099
    pub fn SHCreateMemStream(pInit: *const BYTE, cbInit: UINT) -> *mut IStream; // acppage-rust/src/types_i386.rs // gen:b4314685be8e
    pub fn SysAllocString(arg1: *const OLECHAR) -> BSTR; // msctf-rust/src/types_i386.rs // gen:03b4c5b87ae3
    pub fn SysFreeString(arg1: BSTR); // msctf-rust/src/types_i386.rs // gen:08ee99caa9e6
    pub fn VariantInit(arg1: *mut VARIANT); // msctf-rust/src/types_i386.rs // gen:fca98c79a4f1
    pub fn WNetGetUniversalNameW( lpLocalPath: LPCWSTR, dwInfoLevel: u32, lpBuffer: *mut c_void, lpBufferSize: LPDWORD, ) -> DWORD; // shell32-rust/src/island_i386.rs // gen:868bb585713e
    pub fn WSACleanup() -> ::core::ffi::c_int; // netshell-rust/src/types_i386.rs // gen:c37ff922d75d
    pub fn WSAGetLastError() -> ::core::ffi::c_int; // netshell-rust/src/types_i386.rs // gen:4736618eefd8
    pub fn WSAStartup(wVersionRequired: WORD, lpWSAData: LPWSADATA) -> ::core::ffi::c_int; // netshell-rust/src/types_i386.rs // gen:2bc062edf0e3
    pub fn WinHttpCloseHandle(handle: HINTERNET) -> BOOL; // winhttp-rust/src/winhttp/session.rs // gen:87e6e903764f
    pub fn WinHttpConnect(hsession: HINTERNET, server: LPCWSTR, port: INTERNET_PORT, reserved: DWORD,) -> HINTERNET; // winhttp-rust/src/winhttp/session.rs // gen:57fcd75f3e29
    pub fn WinHttpCrackUrl(url: LPCWSTR, len: DWORD, flags: DWORD, uc: LPURL_COMPONENTSW,) -> BOOL; // winhttp-rust/src/winhttp/url.rs // gen:a192fbd99d3c
    pub fn WinHttpOpen(agent: LPCWSTR, access: DWORD, proxy: LPCWSTR, bypass: LPCWSTR, flags: DWORD,) -> HINTERNET; // winhttp-rust/src/winhttp/session.rs // gen:3f5794c7104f
    pub fn WinHttpOpenRequest(hconnect: HINTERNET, verb: LPCWSTR, object: LPCWSTR, version: LPCWSTR, referrer: LPCWSTR, types: *mut LPCWSTR, flags: DWORD) -> HINTERNET; // winhttp-rust/src/winhttp/session.rs // gen:afa3c609b3b9
    pub fn WinHttpQueryHeaders(hrequest: HINTERNET, level: DWORD, name: LPCWSTR, buffer: LPVOID, buflen: LPDWORD, index: LPDWORD,) -> BOOL; // winhttp-rust/src/winhttp/request.rs // gen:5304c68b7da5
    pub fn WinHttpReadData(hrequest: HINTERNET, buffer: LPVOID, to_read: DWORD, read: LPDWORD,) -> BOOL; // winhttp-rust/src/winhttp/request.rs // gen:dadfded774c4
    pub fn WinHttpReceiveResponse(hrequest: HINTERNET, reserved: LPVOID) -> BOOL; // winhttp-rust/src/winhttp/request.rs // gen:0a0b3a1924d7
    pub fn WinHttpSendRequest(hrequest: HINTERNET, headers: LPCWSTR, headers_len: DWORD, optional: LPVOID, optional_len: DWORD, total_len: DWORD, context: DWORD_PTR,) -> BOOL; // winhttp-rust/src/winhttp/request.rs // gen:82420638fa68
    pub fn WinHttpSetTimeouts(handle: HINTERNET, resolve: ::core::ffi::c_int, connect: ::core::ffi::c_int, send: ::core::ffi::c_int, receive: ::core::ffi::c_int) -> BOOL; // winhttp-rust/src/winhttp/session.rs // gen:5e5c481db1c2
    pub fn closesocket(s: SOCKET) -> ::core::ffi::c_int; // netshell-rust/src/types_i386.rs // gen:8be542d496f1
    pub fn htons(hostshort: ::core::ffi::c_ushort) -> u_short; // tftpd-rust/src/types_i386.rs // gen:ab1de2998ab9
    pub fn inet_addr(cp: *const ::core::ffi::c_char) -> ::core::ffi::c_ulong; // netshell-rust/src/types_i386.rs // gen:380de6368b56
    pub fn recvfrom( s: SOCKET, buf: *mut ::core::ffi::c_char, len: ::core::ffi::c_int, flags: ::core::ffi::c_int, from: *mut sockaddr, fromlen: *mut ::core::ffi::c_int, ) -> ::core::ffi::c_int; // netshell-rust/src/types_i386.rs // gen:6fd3ceb18bbe
    pub fn sendto( s: SOCKET, buf: *const ::core::ffi::c_char, len: ::core::ffi::c_int, flags: ::core::ffi::c_int, to: *const sockaddr, tolen: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // netshell-rust/src/types_i386.rs // gen:4428c07c8e9b
    pub fn setsockopt( s: SOCKET, level: ::core::ffi::c_int, optname: ::core::ffi::c_int, optval: *const ::core::ffi::c_char, optlen: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // netshell-rust/src/types_i386.rs // gen:8afd014bab96
    pub fn socket( af: ::core::ffi::c_int, type_: ::core::ffi::c_int, protocol: ::core::ffi::c_int, ) -> SOCKET; // netshell-rust/src/types_i386.rs // gen:c85dde08eeaa
}
// ==== end port resolve ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfExW, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, RtlUnicodeStringPrintf, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbLengthW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfExW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCbLengthW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};
pub use conutils_h::{AnsiText, Binary, CON_STREAM, CON_STREAM_MODE, CON_WRITE_FUNC, ConInitStdStreams, ConInitStdStreamsAndMode, ConMsgPrintf, ConMsgPuts, ConPrintf, ConPrintfV, ConPuts, ConResMsgPrintf, ConResMsgPrintfEx, ConResPrintf, ConResPrintfEx, ConResPrintfV, ConResPuts, ConResPutsEx, ConSetThreadUILanguage, ConStdStreamsSetCacheCodePage, ConStreamGetOSHandle, ConStreamInit, ConStreamInitEx, ConStreamSetCacheCodePage, ConStreamSetMode, ConStreamSetOSHandle, ConStreamWrite, ConWrite, INVALID_CP, K32LoadStringW, PCON_STREAM, StdErr, StdIn, StdOut, UTF16Text, UTF8Text, WideText, csStdErr, csStdIn, csStdOut};

// ==== port facts: constants evaluated by clang from the C headers (generated -- `rustconv port resolve`) ====
pub const WINHTTP_DEFAULT_ACCEPT_TYPES: u32 = 0; // clang, port.c
pub const WINHTTP_NO_ADDITIONAL_HEADERS: u32 = 0; // clang, port.c
pub const WINHTTP_NO_PROXY_BYPASS: u32 = 0; // clang, port.c
pub const WINHTTP_NO_PROXY_NAME: u32 = 0; // clang, port.c
pub const WINHTTP_NO_REFERER: u32 = 0; // clang, port.c
// ==== end port facts ====

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// SRWLOCK: c2rust, port.c
pub type SRWLOCK = RTL_SRWLOCK;
// ==== end port local types ====

// ==== port externs: C functions declared outside the island -- c2rust signature, clang calling convention (generated -- `rustconv port resolve`) ====
extern "C" {
    pub fn _snprintf(
        _Dest: *mut ::core::ffi::c_char,
        _Count: size_t,
        _Format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int; // port.c
    pub fn _stricmp( _Str1: *const ::core::ffi::c_char, _Str2: *const ::core::ffi::c_char, ) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs
    pub fn _wcsicmp(_Str1: *const u16, _Str2: *const u16) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs
    pub fn _wcsnicmp(_Str1: *const u16, _Str2: *const u16, _MaxCount: usize) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs
    pub fn ros_dbg_log(
        cls: __wine_debug_class,
        ch: *mut __wine_debug_channel,
        file: *const ::core::ffi::c_char,
        func: *const ::core::ffi::c_char,
        line: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int; // apps.c
    pub fn strtok_s(
        _Str: *mut ::core::ffi::c_char,
        _Delim: *const ::core::ffi::c_char,
        _Context: *mut *mut ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char; // port.c
}
extern "system" {
    pub fn CreateXmlReader(
        riid: *const IID,
        ppvObject: *mut *mut ::core::ffi::c_void,
        pMalloc: *mut IMalloc,
    ) -> HRESULT; // port.c
}
pub use crate::prelude::_snprintf as snprintf; // sdk alias
pub use crate::prelude::_stricmp as stricmp; // sdk alias
pub use crate::prelude::_wcsicmp as wcsicmp; // sdk alias
pub use crate::prelude::_wcsnicmp as wcsnicmp; // sdk alias
// ==== end port externs ====

// ==== port resolve: wine debug channels (generated) ====
pub type __wine_debug_class = ::core::ffi::c_int; // enum, wine/debug.h
#[repr(C)]
pub struct __wine_debug_channel { // wine/debug.h
    pub flags: ::core::ffi::c_uchar,
    pub name: [::core::ffi::c_char; 15],
}
pub static mut __wine_dbch_hnetcfg: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x68\x6e\x65\x74\x63\x66\x67\x00\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch___default: *mut __wine_debug_channel =
    unsafe { &raw mut __wine_dbch_hnetcfg };
// ==== end wine debug channels ====

// ==== port macros: SDK header macros, lowered from the preprocessor's own expansion (generated -- re-run `rustconv port macros`) ====
pub const CLASS_E_CLASSNOTAVAILABLE: HRESULT = ((0x80040111u32) as HRESULT); // gen:1197fd83f980
pub const CLASS_E_NOAGGREGATION: HRESULT = ((0x80040110u32) as HRESULT); // gen:01676cfea511
pub const E_FAIL: HRESULT = ((0x80004005u32) as HRESULT); // gen:1275c1cb9e8d
pub const E_INVALIDARG: HRESULT = ((0x80070057u32) as HRESULT); // gen:cd8a52171603
pub const E_NOINTERFACE: HRESULT = ((0x80004002u32) as HRESULT); // gen:80daa5b2ffa6
pub const E_NOTIMPL: HRESULT = ((0x80004001u32) as HRESULT); // gen:cbf314acc21c
pub const E_OUTOFMEMORY: HRESULT = ((0x8007000Eu32) as HRESULT); // gen:98bee37aa995
pub const E_POINTER: HRESULT = ((0x80004003u32) as HRESULT); // gen:f72eeacc5d42
#[inline] // gen:dc9a16403a7a
pub unsafe fn IClassFactory_AddRef(This: *mut IClassFactory) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:cadbabb17eeb
pub unsafe fn IClassFactory_QueryInterface(This: *mut IClassFactory, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:240c52cef6bf
pub unsafe fn IEnumVARIANT_AddRef(This: *mut IEnumVARIANT) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:26682204932a
pub unsafe fn INetFwAuthorizedApplication_AddRef(This: *mut INetFwAuthorizedApplication) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:71e863259a71
pub unsafe fn INetFwAuthorizedApplications_AddRef(This: *mut INetFwAuthorizedApplications) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:30e5a28c409f
pub unsafe fn INetFwMgr_AddRef(This: *mut INetFwMgr) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:5dfc5423c116
pub unsafe fn INetFwOpenPort_AddRef(This: *mut INetFwOpenPort) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:92db58b3f885
pub unsafe fn INetFwOpenPort_put_Port(This: *mut INetFwOpenPort, portNumber: LONG) -> HRESULT { ((*(*This).lpVtbl).put_Port.unwrap_unchecked())(This, portNumber) } // widl C wrapper
#[inline] // gen:27cd6c895657
pub unsafe fn INetFwOpenPort_put_Protocol(This: *mut INetFwOpenPort, ipProtocol: NET_FW_IP_PROTOCOL) -> HRESULT { ((*(*This).lpVtbl).put_Protocol.unwrap_unchecked())(This, ipProtocol) } // widl C wrapper
#[inline] // gen:e354657e6d09
pub unsafe fn INetFwOpenPorts_AddRef(This: *mut INetFwOpenPorts) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:cecac67684e1
pub unsafe fn INetFwPolicy2_AddRef(This: *mut INetFwPolicy2) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:41b871be0449
pub unsafe fn INetFwPolicy_AddRef(This: *mut INetFwPolicy) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:40d1d2d191de
pub unsafe fn INetFwProfile_AddRef(This: *mut INetFwProfile) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:6c1b65139801
pub unsafe fn INetFwRule_AddRef(This: *mut INetFwRule) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:bfb363f49547
pub unsafe fn INetFwRules_AddRef(This: *mut INetFwRules) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:cc94458f8f4a
pub unsafe fn INetFwRules_Release(This: *mut INetFwRules) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:28cc34d9c473
pub unsafe fn INetFwService_AddRef(This: *mut INetFwService) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:1a7de1024344
pub unsafe fn INetFwServices_AddRef(This: *mut INetFwServices) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:f48aa718d126
pub unsafe fn IStaticPortMappingCollection_AddRef(This: *mut IStaticPortMappingCollection) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:67947d9b85d4
pub unsafe fn IStaticPortMapping_AddRef(This: *mut IStaticPortMapping) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:41d6f1edc6ec
pub unsafe fn IStream_Release(This: *mut IStream) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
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
#[inline] // gen:e85018034e42
pub unsafe fn IUPnPNAT_AddRef(This: *mut IUPnPNAT) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:38acc17a31e7
pub unsafe fn IUnknown_QueryInterface(This: *mut IUnknown, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:aa234a85a98a
pub unsafe fn IUnknown_Release(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:fc1875650999
pub unsafe fn IXmlReader_GetLocalName(This: *mut IXmlReader, local_name: *mut LPCWSTR, locale_name_length: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).GetLocalName.unwrap_unchecked())(This, local_name, locale_name_length) } // widl C wrapper
#[inline] // gen:ccf4bf542b1c
pub unsafe fn IXmlReader_GetQualifiedName(This: *mut IXmlReader, qualifiedName: *mut LPCWSTR, qualifiedName_length: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).GetQualifiedName.unwrap_unchecked())(This, qualifiedName, qualifiedName_length) } // widl C wrapper
#[inline] // gen:9c33d724b9dd
pub unsafe fn IXmlReader_GetValue(This: *mut IXmlReader, value: *mut LPCWSTR, value_length: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).GetValue.unwrap_unchecked())(This, value, value_length) } // widl C wrapper
#[inline] // gen:57fc2ef0cf64
pub unsafe fn IXmlReader_Read(This: *mut IXmlReader, node_type: *mut XmlNodeType) -> HRESULT { ((*(*This).lpVtbl).Read.unwrap_unchecked())(This, node_type) } // widl C wrapper
#[inline] // gen:4a28a4e433b3
pub unsafe fn IXmlReader_Release(This: *mut IXmlReader) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:2b2861d89c8c
pub unsafe fn IXmlReader_SetInput(This: *mut IXmlReader, input: *mut IUnknown) -> HRESULT { ((*(*This).lpVtbl).SetInput.unwrap_unchecked())(This, input) } // widl C wrapper
pub const LOCALE_SYSTEM_DEFAULT: DWORD = ((((((((0x0) as USHORT)) as DWORD) << 16) | ((((((((((0x02) as USHORT)) as c_int) << 10) | ((((0x00) as USHORT)) as c_int))) as USHORT)) as DWORD))) as DWORD); // gen:2e6e0be784d6
pub type REFIID = *const IID; // gen:c79168ffaea6
pub const S_FALSE: HRESULT = ((1) as HRESULT); // gen:b1b8213e7dac
pub const S_OK: HRESULT = ((0) as HRESULT); // gen:9969a2c48b97
pub const VARIANT_FALSE: VARIANT_BOOL = 0x0usize as VARIANT_BOOL; // gen:80e3b4c527b0
pub const VARIANT_TRUE: VARIANT_BOOL = 0xffffusize as VARIANT_BOOL; // gen:80f078b25726
// ==== end SDK header macros ====
