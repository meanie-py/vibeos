//! tftpd-rust prelude — the single import surface the translated modules use.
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
pub use win32macros_rust::{ALIGN_UP, ARRAYSIZE, ARRAY_SIZE, ASSERT, C_ASSERT, CopyMemory, DBG_TYPECHECK, DBG_UNREFERENCED_LOCAL_VARIABLE, DPRINT1, DWLP_DLGPROC, DWLP_MSGRESULT, DWLP_USER, ERR_ON, FAILED_UNEXPECTEDLY, FD_SET, FD_ZERO, FIELD_OFFSET, FIXME_ON, GET_WHEEL_DELTA_WPARAM, GET_X_LPARAM, GET_Y_LPARAM, GetAValue, GetBValue, GetGValue, GetRValue, HIBYTE, HIWORD, HRESULT_FROM_WIN32, HandleToUlong, IDE_SET_ADVANCE_PIO_MODE, IDE_SET_DEFAULT_PIO_MODE, IDE_SET_MWDMA_MODE, IDE_SET_SWDMA_MODE, IDE_SET_UDMA_MODE, INVALID_HANDLE_VALUE, IS_INTRESOURCE, InitializeObjectAttributes, IntToPtr, InterlockedCompareExchange, InterlockedCompareExchangePointer, InterlockedDecrement, InterlockedDecrement64, InterlockedExchange, InterlockedExchangePointer, InterlockedIncrement, InterlockedIncrement64, IsContainerPartition, IsEqualGUID, IsFTPartition, IsRecognizedPartition, LANGIDFROMLCID, LOBYTE, LOWORD, LongToHandle, LongToPtr, MAKEINTATOM, MAKEINTRESOURCEA, MAKEINTRESOURCEW, MAKELANGID, MAKELCID, MAKELONG, MAKEWORD, MoveMemory, PAGE_ROUND_UP, PRIMARYLANGID, PtrToInt, PtrToLong, PtrToUint, PtrToUlong, RGB, RGBA, RTL_CONSTANT_STRING, RTL_CONTAINS_FIELD, RTL_FIELD_SIZE, RTL_NUMBER_OF, RTL_NUMBER_OF_FIELD, RTL_SIZEOF_THROUGH_FIELD, RtlCopyMemory, RtlFillMemory, RtlGetProcessHeap, RtlMoveMemory, RtlSecureZeroMemory, RtlZeroMemory, SORTIDFROMLCID, SRB_STATUS, SUBLANGID, SecureZeroMemory, TRACE_ON, UIntToPtr, ULongToHandle, ULongToPtr, UNICODE_NULL, UNIMPLEMENTED_DBGBREAK, UNREACHABLE, UNREFERENCED_PARAMETER, UintToPtr, UlongToHandle, UlongToPtr, WARN_ON, WINE_ERR, WINE_ERR_, WINE_FIXME, WINE_FIXME_, WINE_TRACE, WINE_TRACE_, WINE_WARN, WINE_WARN_, ZeroMemory, __HRESULT_FROM_WIN32, __debugbreak, __p___argc, __p___argv, __p___wargv, __p__environ, __p__pgmptr, __p__wenviron, __p__wpgmptr, __wine_dprintf, __wine_is_debug_on, _byteswap_uint64, _byteswap_ulong, _byteswap_ushort, _countof, debugstr_a, debugstr_an, debugstr_fourcc, debugstr_guid, debugstr_variant, debugstr_vt, debugstr_w, debugstr_wn, heap_alloc, heap_alloc_zero, heap_calloc, heap_free, heap_realloc, iswalnum, iswalpha, iswcntrl, iswdigit, iswgraph, iswlower, iswprint, iswpunct, iswspace, iswupper, iswxdigit, lrintf, strlenW, tolowerW, wide_bytes, wine_dbgstr_a, wine_dbgstr_fourcc, wine_dbgstr_guid, wine_dbgstr_longlong, wine_dbgstr_rect, wine_dbgstr_variant, wine_dbgstr_vt, wine_dbgstr_w};

// The island re-exports the base NT identity: pub use ntdll_sys::nt::*;

// ==== port cppapp: the module's C++ classes (generated -- `rustconv port cppapp`) ====
pub use crate::tftpd::cpp_classes::*;
pub use crate::tftpd::cpp_classes::{_bindgen_ty_2, acknowledgement__delete, acknowledgement__make_0, acknowledgement__new_0, acknowledgement__new_in_0, acknowledgement__zeroed, cfig, cpp_alloc, cpp_delete, cpp_delete_array, cpp_free, cpp_new, cpp_new_array, cpp_new_in, cpp_pure_virtual_call, data12__delete, data12__make_0, data12__new_0, data12__new_in_0, data12__zeroed, data15__anon0__delete, data15__anon0__make_0, data15__anon0__new_0, data15__anon0__new_in_0, data15__anon0__zeroed, data15__delete, data15__make_0, data15__new_0, data15__new_in_0, data15__zeroed, data1__delete, data1__make_0, data1__new_0, data1__new_in_0, data1__zeroed, data2__delete, data2__make_0, data2__new_0, data2__new_in_0, data2__zeroed, home__delete, home__make_0, home__new_0, home__new_in_0, home__zeroed, message__delete, message__make_0, message__new_0, message__new_in_0, message__zeroed, network, newNetwork, packet__delete, packet__make_0, packet__new_0, packet__new_in_0, packet__zeroed, request__anon0__delete, request__anon0__make_0, request__anon0__new_0, request__anon0__new_in_0, request__anon0__zeroed, request__anon1__delete, request__anon1__make_0, request__anon1__new_0, request__anon1__new_in_0, request__anon1__zeroed, request__delete, request__make_0, request__new_0, request__new_in_0, request__zeroed, tftpConnType__delete, tftpConnType__make_0, tftpConnType__new_0, tftpConnType__new_in_0, tftpConnType__zeroed, tftperror__delete, tftperror__make_0, tftperror__new_0, tftperror__new_in_0, tftperror__zeroed};
// ==== end port cppapp ====

// ==== port resolve: tree consensus (generated -- re-run `rustconv port resolve`) ====
pub const AF_INET: u32 = 2; // dnsapi-rust/src/types_amd64.rs // gen:ebef48e13cd0
pub const INADDR_NONE: u32 = 4294967295; // arp-rust/src/prelude.rs // gen:6b734d3626b5
pub const IPPROTO_UDP: u32 = 17; // ftp-rust/src/types_amd64.rs // gen:b90c704540af
pub const SIO_GET_INTERFACE_LIST: DWORD = 0x4004_747F; // wshtcpip-rust/src/prelude.rs // gen:554fc7fb8b7e
pub const SOCK_DGRAM: u32 = 2; // dnsapi-rust/src/types_amd64.rs // gen:34b614f45664
pub const UCHAR_MAX: u32 = 255; // calc-rust/src/prelude.rs // gen:5affa3c400e9
pub const UINT_MAX: u32 = 4294967295; // comctl32-rust/src/prelude.rs // gen:1b06153cd4a1
pub const USHRT_MAX: u32 = 65535; // calc-rust/src/prelude.rs // gen:bd2e945a04d2
extern "C" {
    pub fn localtime(sourceTime: *const time_t) -> *mut tm; // ipconfig-rust/src/prelude.rs // gen:3e51cfa50e29
    // time() is a header inline over _time32/_time64 (crt/time.h), so the island has no
    // prototype; msvcrt exports `time` as _time32 on win32, _time64 on win64: time_t either way.
    pub fn time(t: *mut time_t) -> time_t;
}
extern "system" {
    pub fn CloseHandle(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:4a43278b42fd
    pub fn GetLastError() -> DWORD; // aclui-rust/src/types_i386.rs // gen:50e246193424
    pub fn SetEvent(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:198f85e2baee
    pub fn Sleep(arg1: DWORD); // aclui-rust/src/types_i386.rs // gen:7db6e72c3950
    pub fn WaitForSingleObject(hHandle: HANDLE, dwMilliseconds: DWORD) -> DWORD; // aclui-rust/src/types_i386.rs // gen:0d4f240a125e
}
// ==== end port resolve ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, RtlUnicodeStringPrintf, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbLengthW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfExW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};
pub use conutils_h::{AnsiText, Binary, CON_STREAM, CON_STREAM_MODE, CON_WRITE_FUNC, ConInitStdStreams, ConInitStdStreamsAndMode, ConMsgPrintf, ConMsgPuts, ConPrintf, ConPrintfV, ConPuts, ConResMsgPrintf, ConResMsgPrintfEx, ConResPrintf, ConResPrintfEx, ConResPrintfV, ConResPuts, ConResPutsEx, ConSetThreadUILanguage, ConStdStreamsSetCacheCodePage, ConStreamGetOSHandle, ConStreamInit, ConStreamInitEx, ConStreamSetCacheCodePage, ConStreamSetMode, ConStreamSetOSHandle, ConStreamWrite, ConWrite, INVALID_CP, K32LoadStringW, PCON_STREAM, StdErr, StdIn, StdOut, UTF16Text, UTF8Text, WideText, csStdErr, csStdIn, csStdOut};

// ==== port facts: constants evaluated by clang from the C headers (generated -- `rustconv port resolve`) ====
// ==== end port facts ====

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// ==== end port local types ====

// ==== port externs: C functions declared outside the island -- c2rust signature, clang calling convention (generated -- `rustconv port resolve`) ====
extern "system" {
    pub fn CreateEventA( lpEventAttributes: LPSECURITY_ATTRIBUTES, bManualReset: BOOL, bInitialState: BOOL, lpName: LPCSTR, ) -> HANDLE; // aclui-rust/src/types_i386.rs
    pub fn CreateServiceA( arg1: SC_HANDLE, arg2: LPCSTR, arg3: LPCSTR, arg4: DWORD, arg5: DWORD, arg6: DWORD, arg7: DWORD, arg8: LPCSTR, arg9: LPCSTR, arg10: PDWORD, arg11: LPCSTR, arg12: LPCSTR, arg13: LPCSTR, ) -> SC_HANDLE; // setupapi-rust/src/types_i386.rs
    pub fn FormatMessageA( dwFlags: DWORD, lpSource: LPCVOID, dwMessageId: DWORD, dwLanguageId: DWORD, lpBuffer: LPSTR, nSize: DWORD, Arguments: *mut va_list, ) -> DWORD; // aclui-rust/src/types_i386.rs
    pub fn GetModuleFileNameA(hModule: HINSTANCE, lpFilename: LPSTR, nSize: DWORD) -> DWORD; // aclui-rust/src/types_i386.rs
    pub fn GetVersionExA(arg1: LPOSVERSIONINFOA) -> BOOL; // aclui-rust/src/types_i386.rs
    pub fn OpenSCManagerA(arg1: LPCSTR, arg2: LPCSTR, arg3: DWORD) -> SC_HANDLE; // setupapi-rust/src/types_i386.rs
    pub fn OpenServiceA(arg1: SC_HANDLE, arg2: LPCSTR, arg3: DWORD) -> SC_HANDLE; // setupapi-rust/src/types_i386.rs
    pub fn RegisterServiceCtrlHandlerA( arg1: LPCSTR, arg2: LPHANDLER_FUNCTION, ) -> SERVICE_STATUS_HANDLE; // setupapi-rust/src/types_i386.rs
    pub fn StartServiceA( hService: SC_HANDLE, dwNumServiceArgs: DWORD, lpServiceArgVectors: *mut LPCSTR, ) -> BOOL; // setupapi-rust/src/types_i386.rs
    pub fn StartServiceCtrlDispatcherA(arg1: *const SERVICE_TABLE_ENTRYA) -> BOOL; // setupapi-rust/src/types_i386.rs
    pub fn WSASocketA( af: ::core::ffi::c_int, type_: ::core::ffi::c_int, protocol: ::core::ffi::c_int, lpProtocolInfo: LPWSAPROTOCOL_INFOA, g: ::core::ffi::c_uint, dwFlags: DWORD, ) -> SOCKET; // tracert-rust/src/types_i386.rs
    pub fn WritePrivateProfileStringA( arg1: LPCSTR, arg2: LPCSTR, arg3: LPCSTR, arg4: LPCSTR, ) -> BOOL; // aclui-rust/src/types_i386.rs
    pub fn inet_addr(cp: *const ::core::ffi::c_char) -> ::core::ffi::c_ulong; // netshell-rust/src/types_i386.rs
    pub fn lstrcmpiA(arg1: LPCSTR, arg2: LPCSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs
}
pub use crate::prelude::CreateEventA as CreateEvent; // sdk alias
pub use crate::prelude::CreateServiceA as CreateService; // sdk alias
pub use crate::prelude::FormatMessageA as FormatMessage; // sdk alias
pub use crate::prelude::GetModuleFileNameA as GetModuleFileName; // sdk alias
pub use crate::prelude::GetVersionExA as GetVersionEx; // sdk alias
pub use crate::prelude::OpenSCManagerA as OpenSCManager; // sdk alias
pub use crate::prelude::OpenServiceA as OpenService; // sdk alias
pub use crate::prelude::RegisterServiceCtrlHandlerA as RegisterServiceCtrlHandler; // sdk alias
pub use crate::prelude::StartServiceA as StartService; // sdk alias
pub use crate::prelude::StartServiceCtrlDispatcherA as StartServiceCtrlDispatcher; // sdk alias
pub use crate::prelude::WSASocketA as WSASocket; // sdk alias
pub use crate::prelude::WritePrivateProfileStringA as WritePrivateProfileString; // sdk alias
pub use crate::prelude::lstrcmpiA as lstrcmpi; // sdk alias
pub use crate::prelude::inet_addr as my_inet_addr; // sdk alias
// ==== end port externs ====

// ==== port macros: SDK header macros, lowered from the preprocessor's own expansion (generated -- re-run `rustconv port macros`) ====
#[macro_export] macro_rules! FD_ISSET { ($p0:expr, $p1:expr $(,)?) => { __WSAFDIsSet((($p0) as SOCKET), (($p1) as *mut fd_set)) }; } // gen:40c8cdc6a7a8
#[macro_export] macro_rules! TEXT { ($p0:expr $(,)?) => { $p0 }; } // gen:78f8145474d2
pub const INVALID_SOCKET: SOCKET = (((!0)) as SOCKET); // gen:ad0dd9680c36
pub type MYBYTE = c_uchar; // gen:b692b3ad31dc
pub type MYDWORD = c_uint; // gen:fa516b5237d5
pub type MYWORD = c_ushort; // gen:946cec084132
pub use crate::{FD_ISSET, TEXT};
// ==== end SDK header macros ====
