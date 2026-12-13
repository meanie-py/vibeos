//! qmgr-rust prelude — the single import surface the translated modules use.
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
pub const BG_AUTH_SCHEME_PASSPORT: __WIDL_bits1_5_generated_name_00000010 = __WIDL_bits1_5_generated_name_00000010_BG_AUTH_SCHEME_PASSPORT; // island enum // gen:b08043672a94
pub const BG_AUTH_TARGET_PROXY: __WIDL_bits1_5_generated_name_0000000F = __WIDL_bits1_5_generated_name_0000000F_BG_AUTH_TARGET_PROXY; // island enum // gen:5e27ec2177f3
pub const BG_ERROR_CONTEXT_REMOTE_FILE: __WIDL_bits_generated_name_0000000A = __WIDL_bits_generated_name_0000000A_BG_ERROR_CONTEXT_REMOTE_FILE; // island enum // gen:0680656892ad
pub const BG_JOB_STATE_ACKNOWLEDGED: __WIDL_bits_generated_name_0000000C = __WIDL_bits_generated_name_0000000C_BG_JOB_STATE_ACKNOWLEDGED; // island enum // gen:de104d7f1805
pub const BG_JOB_STATE_CANCELLED: __WIDL_bits_generated_name_0000000C = __WIDL_bits_generated_name_0000000C_BG_JOB_STATE_CANCELLED; // island enum // gen:e73e50bb2a16
pub const BG_JOB_STATE_CONNECTING: __WIDL_bits_generated_name_0000000C = __WIDL_bits_generated_name_0000000C_BG_JOB_STATE_CONNECTING; // island enum // gen:f6c45cfa923a
pub const BG_JOB_STATE_ERROR: __WIDL_bits_generated_name_0000000C = __WIDL_bits_generated_name_0000000C_BG_JOB_STATE_ERROR; // island enum // gen:3bc257249a8b
pub const BG_JOB_STATE_QUEUED: __WIDL_bits_generated_name_0000000C = __WIDL_bits_generated_name_0000000C_BG_JOB_STATE_QUEUED; // island enum // gen:c6c2906c8cf1
pub const BG_JOB_STATE_SUSPENDED: __WIDL_bits_generated_name_0000000C = __WIDL_bits_generated_name_0000000C_BG_JOB_STATE_SUSPENDED; // island enum // gen:0ae975a4bc17
pub const BG_JOB_STATE_TRANSFERRED: __WIDL_bits_generated_name_0000000C = __WIDL_bits_generated_name_0000000C_BG_JOB_STATE_TRANSFERRED; // island enum // gen:32805430d7b1
pub const BG_JOB_STATE_TRANSFERRING: __WIDL_bits_generated_name_0000000C = __WIDL_bits_generated_name_0000000C_BG_JOB_STATE_TRANSFERRING; // island enum // gen:75bb8f56d2bf
pub const BG_JOB_STATE_TRANSIENT_ERROR: __WIDL_bits_generated_name_0000000C = __WIDL_bits_generated_name_0000000C_BG_JOB_STATE_TRANSIENT_ERROR; // island enum // gen:3878d53bd196
pub const CLSCTX_LOCAL_SERVER: DWORD = 0x4; // jscript-rust/src/prelude.rs // gen:2046e55f353f
pub const COINIT_MULTITHREADED: tagCOINIT = tagCOINIT_COINIT_MULTITHREADED; // island enum // gen:ebc1ee629743
pub const EOAC_NONE: DWORD = 0; // mi-rust/src/sys.rs // gen:6551948efda3
pub const REGCLS_MULTIPLEUSE: tagREGCLS = tagREGCLS_REGCLS_MULTIPLEUSE; // island enum // gen:c7a1bb1c9a61
pub const RPC_C_AUTHN_LEVEL_NONE: u32 = 1; // credui-rust/src/types_amd64.rs // gen:eeca90e2c27e
pub const RPC_C_IMP_LEVEL_IMPERSONATE: u32 = 3; // credui-rust/src/types_amd64.rs // gen:49de731666df
extern "C" {
    pub fn calloc(_NumOfElements: usize, _SizeOfElements: usize) -> *mut ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:ac9fcfaa03b4
    pub fn free(_Memory: *mut ::core::ffi::c_void); // tftpd-rust/src/types_i386.rs // gen:129efe726342
    pub fn malloc(_Size: usize) -> *mut ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:0a85876e0f04
    pub fn ros_dbg_log( cls: ::core::ffi::c_uint, ch: *mut __wine_debug_channel, file: *const ::core::ffi::c_char, func: *const ::core::ffi::c_char, line: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ... ) -> ::core::ffi::c_int; // winegdi-rust/src/types_i386.rs // gen:3291f684b033
}
extern "system" {
    pub fn CloseHandle(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:4a43278b42fd
    pub fn CoCreateGuid(pguid: *mut GUID) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:a67315aa927e
    pub fn CoInitializeEx(lpReserved: LPVOID, dwCoInit: DWORD) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:2431352e9bcb
    pub fn CoInitializeSecurity( pSecDesc: PSECURITY_DESCRIPTOR, cAuthSvc: LONG, asAuthSvc: *mut SOLE_AUTHENTICATION_SERVICE, pReserved1: *mut ::core::ffi::c_void, dwAuthnLevel: DWORD, dwImpLevel: DWORD, pReserved2: *mut ::core::ffi::c_void, dwCapabilities: DWORD, pReserved3: *mut ::core::ffi::c_void, ) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:3bdcfa9520f6
    pub fn CoRegisterClassObject( rclsid: *const CLSID, pUnk: LPUNKNOWN, dwClsContext: DWORD, flags: DWORD, lpdwRegister: LPDWORD, ) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:5afc5d7f0690
    pub fn CoTaskMemAlloc(size: SIZE_T) -> LPVOID; // aclui-rust/src/types_i386.rs // gen:08edf66ac946
    pub fn CoUninitialize(); // aclui-rust/src/types_i386.rs // gen:663c56975056
    pub fn CopyFileExW( arg1: LPCWSTR, arg2: LPCWSTR, arg3: LPPROGRESS_ROUTINE, arg4: LPVOID, arg5: LPBOOL, arg6: DWORD, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:fa5d4846238c
    pub fn CreateEventW( arg1: LPSECURITY_ATTRIBUTES, bManualReset: BOOL, bInitialState: BOOL, lpName: LPCWSTR, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:f162982b6326
    pub fn CreateFileW( arg1: LPCWSTR, arg2: DWORD, arg3: DWORD, arg4: LPSECURITY_ATTRIBUTES, arg5: DWORD, arg6: DWORD, arg7: HANDLE, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:90b2fdf62411
    pub fn CreateThread( arg1: LPSECURITY_ATTRIBUTES, arg2: DWORD, arg3: LPTHREAD_START_ROUTINE, arg4: PVOID, arg5: DWORD, arg6: PDWORD, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:29214eec4ab3
    pub fn DeleteCriticalSection(arg1: PCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:7893eb6ab4e4
    pub fn DeleteFileW(arg1: LPCWSTR) -> BOOL; // aclui-rust/src/types_i386.rs // gen:da3ff769de8e
    pub fn EnterCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:b4d73724c7aa
    pub fn GetLastError() -> DWORD; // aclui-rust/src/types_i386.rs // gen:50e246193424
    pub fn GetTempFileNameW(arg1: LPCWSTR, arg2: LPCWSTR, arg3: UINT, arg4: LPWSTR) -> UINT; // aclui-rust/src/types_i386.rs // gen:8301f5dedab4
    pub fn GetTempPathW(arg1: DWORD, arg2: LPWSTR) -> DWORD; // aclui-rust/src/types_i386.rs // gen:f4e2a5f33faa
    pub fn InitializeCriticalSectionEx( lpCriticalSection: LPCRITICAL_SECTION, dwSpinCount: u32, Flags: u32, ) -> BOOL; // msvcrt-sys/src/bindgen_i386.rs // gen:90fdae6c8e87
    pub fn LeaveCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:d32c25758174
    pub fn MoveFileExW(arg1: LPCWSTR, arg2: LPCWSTR, arg3: DWORD) -> BOOL; // aclui-rust/src/types_i386.rs // gen:5ab1066850e6
    pub fn RegisterServiceCtrlHandlerExW( arg1: LPCWSTR, arg2: LPHANDLER_FUNCTION_EX, arg3: LPVOID, ) -> SERVICE_STATUS_HANDLE; // setupapi-rust/src/types_i386.rs // gen:67b1db05ebe4
    pub fn ResetEvent(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:f83aa24fa569
    pub fn SetEvent(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:198f85e2baee
    pub fn SetServiceStatus(arg1: SERVICE_STATUS_HANDLE, arg2: LPSERVICE_STATUS) -> BOOL; // setupapi-rust/src/types_i386.rs // gen:416d3f8be204
    pub fn WaitForMultipleObjects( nCount: DWORD, lpHandles: *const HANDLE, bWaitAll: BOOL, dwMilliseconds: DWORD, ) -> DWORD; // aclui-rust/src/types_i386.rs // gen:3fdba2409d32
    pub fn WaitForSingleObject(hHandle: HANDLE, dwMilliseconds: DWORD) -> DWORD; // aclui-rust/src/types_i386.rs // gen:0d4f240a125e
    pub fn WinHttpCloseHandle(handle: HINTERNET) -> BOOL; // winhttp-rust/src/winhttp/session.rs // gen:87e6e903764f
    pub fn WinHttpConnect(hsession: HINTERNET, server: LPCWSTR, port: INTERNET_PORT, reserved: DWORD,) -> HINTERNET; // winhttp-rust/src/winhttp/session.rs // gen:57fcd75f3e29
    pub fn WinHttpCrackUrl(url: LPCWSTR, len: DWORD, flags: DWORD, uc: LPURL_COMPONENTSW,) -> BOOL; // winhttp-rust/src/winhttp/url.rs // gen:a192fbd99d3c
    pub fn WinHttpOpen(agent: LPCWSTR, access: DWORD, proxy: LPCWSTR, bypass: LPCWSTR, flags: DWORD,) -> HINTERNET; // winhttp-rust/src/winhttp/session.rs // gen:3f5794c7104f
    pub fn WinHttpOpenRequest(hconnect: HINTERNET, verb: LPCWSTR, object: LPCWSTR, version: LPCWSTR, referrer: LPCWSTR, types: *mut LPCWSTR, flags: DWORD) -> HINTERNET; // winhttp-rust/src/winhttp/session.rs // gen:afa3c609b3b9
    pub fn WinHttpQueryHeaders(hrequest: HINTERNET, level: DWORD, name: LPCWSTR, buffer: LPVOID, buflen: LPDWORD, index: LPDWORD,) -> BOOL; // winhttp-rust/src/winhttp/request.rs // gen:5304c68b7da5
    pub fn WinHttpReadData(hrequest: HINTERNET, buffer: LPVOID, to_read: DWORD, read: LPDWORD,) -> BOOL; // winhttp-rust/src/winhttp/request.rs // gen:dadfded774c4
    pub fn WinHttpReceiveResponse(hrequest: HINTERNET, reserved: LPVOID) -> BOOL; // winhttp-rust/src/winhttp/request.rs // gen:0a0b3a1924d7
    pub fn WinHttpSendRequest(hrequest: HINTERNET, headers: LPCWSTR, headers_len: DWORD, optional: LPVOID, optional_len: DWORD, total_len: DWORD, context: DWORD_PTR,) -> BOOL; // winhttp-rust/src/winhttp/request.rs // gen:82420638fa68
    pub fn WinHttpSetCredentials(hrequest: HINTERNET, target: DWORD, scheme: DWORD, username: LPCWSTR, password: LPCWSTR, params: LPVOID,) -> BOOL; // winhttp-rust/src/winhttp/request.rs // gen:ce507be33907
    pub fn WinHttpSetOption(handle: HINTERNET, option: DWORD, buffer: LPVOID, buflen: DWORD) -> BOOL; // winhttp-rust/src/winhttp/session.rs // gen:283b0021e04b
    pub fn WinHttpSetStatusCallback(handle: HINTERNET, callback: WINHTTP_STATUS_CALLBACK, flags: DWORD, reserved: DWORD_PTR,) -> usize; // winhttp-rust/src/winhttp/session.rs // gen:3a4550e9d30c
    pub fn WriteFile( arg1: HANDLE, arg2: LPCVOID, arg3: DWORD, arg4: LPDWORD, arg5: LPOVERLAPPED, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:5af3a6d97065
    pub fn lstrcpyW(lpString1: LPWSTR, lpString2: LPCWSTR) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:eea6eb419b40
    pub fn lstrlenW(arg1: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:244f3df56f54
}
// ==== end port resolve ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfExW, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, RtlUnicodeStringPrintf, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbLengthW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfExW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCbLengthW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};
pub use conutils_h::{AnsiText, Binary, CON_STREAM, CON_STREAM_MODE, CON_WRITE_FUNC, ConInitStdStreams, ConInitStdStreamsAndMode, ConMsgPrintf, ConMsgPuts, ConPrintf, ConPrintfV, ConPuts, ConResMsgPrintf, ConResMsgPrintfEx, ConResPrintf, ConResPrintfEx, ConResPrintfV, ConResPuts, ConResPutsEx, ConSetThreadUILanguage, ConStdStreamsSetCacheCodePage, ConStreamGetOSHandle, ConStreamInit, ConStreamInitEx, ConStreamSetCacheCodePage, ConStreamSetMode, ConStreamSetOSHandle, ConStreamWrite, ConWrite, INVALID_CP, K32LoadStringW, PCON_STREAM, StdErr, StdIn, StdOut, UTF16Text, UTF8Text, WideText, csStdErr, csStdIn, csStdOut};
pub use winelist_rust::{list_add_after, list_add_before, list_add_head, list_add_tail, list_count, list_empty, list_head, list_init, list_move_head, list_move_tail, list_next, list_prev, list_remove, list_tail};

// ==== port facts: constants evaluated by clang from the C headers (generated -- `rustconv port resolve`) ====
pub const BG_E_EMPTY: u32 = 0x80200003; // clang, job.c
pub const BG_E_ERROR_INFORMATION_UNAVAILABLE: u32 = 0x8020000F; // clang, job.c
pub const BG_E_FILE_NOT_AVAILABLE: u32 = 0x80200004; // clang, job.c
pub const BG_E_HTTP_ERROR_400: u32 = 0x80190190; // clang, file.c
pub const BG_E_HTTP_ERROR_401: u32 = 0x80190191; // clang, file.c
pub const BG_E_HTTP_ERROR_404: u32 = 0x80190194; // clang, file.c
pub const BG_E_HTTP_ERROR_407: u32 = 0x80190197; // clang, file.c
pub const BG_E_HTTP_ERROR_414: u32 = 0x8019019E; // clang, file.c
pub const BG_E_HTTP_ERROR_501: u32 = 0x801901F5; // clang, file.c
pub const BG_E_HTTP_ERROR_503: u32 = 0x801901F7; // clang, file.c
pub const BG_E_HTTP_ERROR_504: u32 = 0x801901F8; // clang, file.c
pub const BG_E_HTTP_ERROR_505: u32 = 0x801901F9; // clang, file.c
pub const BG_E_INVALID_AUTH_SCHEME: u32 = 0x80200028; // clang, job.c
pub const BG_E_INVALID_AUTH_TARGET: u32 = 0x80200027; // clang, job.c
pub const BG_E_INVALID_STATE: u32 = 0x80200002; // clang, job.c
pub const BG_E_NOT_FOUND: u32 = 0x80200001; // clang, qmgr.c
pub const BG_E_STRING_TOO_LONG: u32 = 0x80200021; // clang, job.c
pub const BG_SIZE_UNKNOWN: UINT64 = (1 as u64).wrapping_neg(); // clang, file.c
pub const BG_S_PARTIAL_COMPLETE: i32 = 0x200017; // clang, job.c
pub const BG_S_UNABLE_TO_DELETE_FILES: i32 = 0x20001A; // clang, job.c
// ==== end port facts ====

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// ==== end port local types ====

// ==== port externs: C functions declared outside the island -- c2rust signature, clang calling convention (generated -- `rustconv port resolve`) ====
extern "C" {
    pub fn _wcsdup(_Str: *const u16) -> *mut u16; // tftpd-rust/src/types_i386.rs
    pub fn _wcsnicmp(_Str1: *const u16, _Str2: *const u16, _MaxCount: usize) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs
}
pub use crate::prelude::_wcsdup as wcsdup; // sdk alias
pub use crate::prelude::_wcsnicmp as wcsnicmp; // sdk alias
// ==== end port externs ====

// ==== port resolve: wine debug channels (generated) ====
#[repr(C)]
pub struct __wine_debug_channel { // wine/debug.h
    pub flags: ::core::ffi::c_uchar,
    pub name: [::core::ffi::c_char; 15],
}
pub static mut __wine_dbch_qmgr: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x71\x6d\x67\x72\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch___default: *mut __wine_debug_channel =
    unsafe { &raw mut __wine_dbch_qmgr };
// ==== end wine debug channels ====

// ==== port macros: SDK header macros, lowered from the preprocessor's own expansion (generated -- re-run `rustconv port macros`) ====
#[macro_export] macro_rules! min { ($p0:expr, $p1:expr $(,)?) => { (if ((($p0 < $p1) as c_int)) as isize != 0 { $p0 } else { $p1 }) }; } // gen:fb1d8a90940a
pub const CLASS_E_NOAGGREGATION: HRESULT = ((0x80040110u32) as HRESULT); // gen:01676cfea511
pub const E_INVALIDARG: HRESULT = ((0x80070057u32) as HRESULT); // gen:cd8a52171603
pub const E_NOINTERFACE: HRESULT = ((0x80004002u32) as HRESULT); // gen:80daa5b2ffa6
pub const E_NOTIMPL: HRESULT = ((0x80004001u32) as HRESULT); // gen:cbf314acc21c
pub const E_OUTOFMEMORY: HRESULT = ((0x8007000Eu32) as HRESULT); // gen:98bee37aa995
#[inline] // gen:337b04f35eb2
pub unsafe fn IBackgroundCopyCallback2_JobTransferred(This: *mut IBackgroundCopyCallback2, pJob: *mut IBackgroundCopyJob) -> HRESULT { ((*(*This).lpVtbl).JobTransferred.unwrap_unchecked())(This, pJob) } // widl C wrapper
#[inline] // gen:344e4e338e37
pub unsafe fn IBackgroundCopyCallback2_Release(This: *mut IBackgroundCopyCallback2) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:b030364a7e1a
pub unsafe fn IBackgroundCopyError_AddRef(This: *mut IBackgroundCopyError) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:c2d81d2de7ee
pub unsafe fn IBackgroundCopyFile2_AddRef(This: *mut IBackgroundCopyFile2) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:17e8f91db037
pub unsafe fn IBackgroundCopyFile2_Release(This: *mut IBackgroundCopyFile2) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:76373085235e
pub unsafe fn IBackgroundCopyJob4_AddFileSet(This: *mut IBackgroundCopyJob4, cFileCount: ULONG, pFileSet: *mut BG_FILE_INFO) -> HRESULT { ((*(*This).lpVtbl).AddFileSet.unwrap_unchecked())(This, cFileCount, pFileSet) } // widl C wrapper
#[inline] // gen:3460e39a77f1
pub unsafe fn IBackgroundCopyJob4_AddRef(This: *mut IBackgroundCopyJob4) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:0a6730ffa042
pub unsafe fn IBackgroundCopyJob4_QueryInterface(This: *mut IBackgroundCopyJob4, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:7dfd54a0619c
pub unsafe fn IBackgroundCopyJob4_Release(This: *mut IBackgroundCopyJob4) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:619c440d8bf6
pub unsafe fn IBackgroundCopyJob_AddRef(This: *mut IBackgroundCopyJob) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:22b9bdd89354
pub unsafe fn IBackgroundCopyManager_AddRef(This: *mut IBackgroundCopyManager) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:b2037bb447a7
pub unsafe fn IEnumBackgroundCopyFiles_AddRef(This: *mut IEnumBackgroundCopyFiles) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:6c87e807acd0
pub unsafe fn IEnumBackgroundCopyJobs_AddRef(This: *mut IEnumBackgroundCopyJobs) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:6ad0b58c268c
pub unsafe fn IUnknown_AddRef(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:38acc17a31e7
pub unsafe fn IUnknown_QueryInterface(This: *mut IUnknown, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:aa234a85a98a
pub unsafe fn IUnknown_Release(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
pub type REFGUID = *const GUID; // gen:4c78e76f64d6
pub type REFIID = *const IID; // gen:c79168ffaea6
pub const S_FALSE: HRESULT = ((1) as HRESULT); // gen:b1b8213e7dac
pub const S_OK: HRESULT = ((0) as HRESULT); // gen:9969a2c48b97
pub use crate::{min};
// ==== end SDK header macros ====

// hand-edited, so kept out of the generated block below (generated_items.py); delete to regenerate
// dll/win32/qmgr/qmgr.h:118: header-inline `co_strdupW`
#[allow(dead_code)]
#[inline]
pub unsafe fn co_strdupW(src: *const WCHAR) -> *mut WCHAR {
    let dst = CoTaskMemAlloc(((lstrlenW(src) + 1) as usize * core::mem::size_of::<WCHAR>()) as SIZE_T) as *mut WCHAR;
    if !dst.is_null() {
        lstrcpyW(dst, src);
    }
    dst
}
// hand-edited, so kept out of the generated block below (generated_items.py); delete to regenerate
// dll/win32/qmgr/qmgr.h:125: header-inline `return_strval`
#[allow(dead_code)]
#[inline]
pub unsafe fn return_strval(str: *const WCHAR, ret: *mut *mut WCHAR) -> HRESULT {
    if ret.is_null() {
        return E_INVALIDARG;
    }

    let len = lstrlenW(str);
    *ret = CoTaskMemAlloc(((len + 1) as usize * core::mem::size_of::<WCHAR>()) as SIZE_T) as *mut WCHAR;
    if (*ret).is_null() {
        return E_OUTOFMEMORY;
    }
    lstrcpyW(*ret, str);
    S_OK
}

// ==== port macros: the module's own C macros (generated -- `rustconv port macros`) ====
// ==== end port macros ====
