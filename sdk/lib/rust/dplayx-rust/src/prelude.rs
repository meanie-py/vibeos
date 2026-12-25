//! dplayx-rust prelude — the single import surface the translated modules use.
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
pub use win32macros_rust::{ALIGN_UP, ARRAYSIZE, ARRAY_SIZE, ASSERT, C_ASSERT, CopyMemory, DBG_TYPECHECK, DBG_UNREFERENCED_LOCAL_VARIABLE, DPRINT1, DWLP_DLGPROC, DWLP_MSGRESULT, DWLP_USER, ERR_ON, FAILED_UNEXPECTEDLY, FD_SET, FD_ZERO, FIELD_OFFSET, FIXME_ON, GET_WHEEL_DELTA_WPARAM, GET_X_LPARAM, GET_Y_LPARAM, GetAValue, GetBValue, GetGValue, GetRValue, HIBYTE, HIWORD, HRESULT_FROM_WIN32, HandleToUlong, IDE_SET_ADVANCE_PIO_MODE, IDE_SET_DEFAULT_PIO_MODE, IDE_SET_MWDMA_MODE, IDE_SET_SWDMA_MODE, IDE_SET_UDMA_MODE, INVALID_HANDLE_VALUE, IS_INTRESOURCE, InitializeObjectAttributes, IntToPtr, InterlockedCompareExchange, InterlockedCompareExchangePointer, InterlockedDecrement, InterlockedDecrement64, InterlockedExchange, InterlockedExchangePointer, InterlockedIncrement, InterlockedIncrement64, IsContainerPartition, IsEqualGUID, IsFTPartition, IsRecognizedPartition, LANGIDFROMLCID, LOBYTE, LOWORD, LongToHandle, LongToPtr, MAKEINTATOM, MAKEINTRESOURCEA, MAKEINTRESOURCEW, MAKELANGID, MAKELCID, MAKELONG, MAKEWORD, MoveMemory, PAGE_ROUND_UP, PRIMARYLANGID, PtrToInt, PtrToLong, PtrToUint, PtrToUlong, RGB, RGBA, RTL_CONSTANT_STRING, RTL_CONTAINS_FIELD, RTL_FIELD_SIZE, RTL_NUMBER_OF, RTL_NUMBER_OF_FIELD, RTL_SIZEOF_THROUGH_FIELD, RtlCopyMemory, RtlFillMemory, RtlGetProcessHeap, RtlMoveMemory, RtlSecureZeroMemory, RtlZeroMemory, SORTIDFROMLCID, SRB_STATUS, SUBLANGID, SecureZeroMemory, TRACE_ON, UIntToPtr, ULongToHandle, ULongToPtr, UNICODE_NULL, UNIMPLEMENTED_DBGBREAK, UNREACHABLE, UNREFERENCED_PARAMETER, UintToPtr, UlongToHandle, UlongToPtr, WARN_ON, WINE_ERR, WINE_ERR_, WINE_FIXME, WINE_FIXME_, WINE_TRACE, WINE_TRACE_, WINE_WARN, WINE_WARN_, ZeroMemory, __HRESULT_FROM_WIN32, __debugbreak, __p___argc, __p___argv, __p___wargv, __p__environ, __p__pgmptr, __p__wenviron, __p__wpgmptr, __wine_dprintf, __wine_is_debug_on, _byteswap_uint64, _byteswap_ulong, _byteswap_ushort, _countof, debugstr_a, debugstr_an, debugstr_fourcc, debugstr_guid, debugstr_variant, debugstr_vt, debugstr_w, debugstr_wn, heap_alloc, heap_alloc_zero, heap_calloc, heap_free, heap_realloc, iswalnum, iswalpha, iswcntrl, iswdigit, iswgraph, iswlower, iswprint, iswpunct, iswspace, iswupper, iswxdigit, lrintf, strlenW, tolowerW, wide_bytes, wine_dbgstr_a, wine_dbgstr_fourcc, wine_dbgstr_guid, wine_dbgstr_longlong, wine_dbgstr_rect, wine_dbgstr_variant, wine_dbgstr_vt, wine_dbgstr_w};

// The island re-exports the base NT identity: pub use ntdll_sys::nt::*;

// ==== port resolve: tree consensus (generated -- re-run `rustconv port resolve`) ====
pub const DP_LOBBY_PROVIDER: SPSTATE = SPSTATE_DP_LOBBY_PROVIDER; // island enum // gen:95bd5cec9b84
pub const DP_SERVICE_PROVIDER: SPSTATE = SPSTATE_DP_SERVICE_PROVIDER; // island enum // gen:ce1c55efd7cc
pub const INT_MAX: u32 = 2147483647; // comctl32-rust/src/prelude.rs // gen:e4589e538318
pub const NO_PROVIDER: SPSTATE = SPSTATE_NO_PROVIDER; // island enum // gen:c2948ddb914b
pub const UINT_MAX: u32 = 4294967295; // comctl32-rust/src/prelude.rs // gen:1b06153cd4a1
extern "C" {
    pub fn calloc(arg1: ::core::ffi::c_uint, arg2: ::core::ffi::c_uint) -> *mut ::core::ffi::c_void; // msvcrt-sys/src/bindgen_i386.rs // gen:d3193c100ce5
    pub fn free(p: *mut c_void); // activeds-rust/src/prelude.rs // gen:0ad441c3c230
    pub fn malloc(size: usize) -> *mut c_void; // activeds-rust/src/prelude.rs // gen:86a212c6fd14
    pub fn strdup(s: *const c_char) -> *mut c_char; // crt-shared-rust/src/prelude.rs // gen:edf6026ca4a7
    pub fn swscanf(_Src: *const wchar_t, _Format: *const wchar_t, ...) -> ::core::ffi::c_int; // winsrv-sys/src/bindgen_i386.rs // gen:95d2dbe95ced
    pub fn wcslen(s: *const u16) -> usize; // access-rust/src/prelude.rs // gen:1246e81e5c62
    pub fn wsprintfA(arg1: LPSTR, arg2: LPCSTR, ...) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:6bfc374dbdc8
    pub static GUID_NULL: IID; // evr-rust/src/types_amd64.rs // gen:baf72c332eee
}
extern "system" {
    pub fn CLSIDFromString(arg1: LPCOLESTR, arg2: LPCLSID) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:027bd053c436
    pub fn CloseHandle(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:4a43278b42fd
    pub fn CreateEventW( arg1: LPSECURITY_ATTRIBUTES, bManualReset: BOOL, bInitialState: BOOL, lpName: LPCWSTR, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:f162982b6326
    pub fn CreateFileMappingA( arg1: HANDLE, arg2: LPSECURITY_ATTRIBUTES, arg3: DWORD, arg4: DWORD, arg5: DWORD, arg6: LPCSTR, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:f59cf4d2e729
    pub fn CreateProcessA( arg1: LPCSTR, arg2: LPSTR, arg3: LPSECURITY_ATTRIBUTES, arg4: LPSECURITY_ATTRIBUTES, arg5: BOOL, arg6: DWORD, arg7: PVOID, arg8: LPCSTR, arg9: LPSTARTUPINFOA, arg10: LPPROCESS_INFORMATION, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:06af52a02737
    pub fn CreateSemaphoreA( arg1: LPSECURITY_ATTRIBUTES, arg2: LONG, arg3: LONG, arg4: LPCSTR, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:8e9c249ab11c
    pub fn CreateThread( arg1: LPSECURITY_ATTRIBUTES, arg2: DWORD, arg3: LPTHREAD_START_ROUTINE, arg4: PVOID, arg5: DWORD, arg6: PDWORD, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:29214eec4ab3
    pub fn DebugBreak(); // aclui-rust/src/types_i386.rs // gen:f423611c3e66
    pub fn DeleteCriticalSection(arg1: PCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:7893eb6ab4e4
    pub fn DisableThreadLibraryCalls(arg1: HMODULE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:111127023c7f
    pub fn DuplicateHandle( arg1: HANDLE, arg2: HANDLE, arg3: HANDLE, arg4: PHANDLE, arg5: DWORD, arg6: BOOL, arg7: DWORD, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:adcab531758b
    pub fn EnterCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:b4d73724c7aa
    pub fn FlushViewOfFile(arg1: LPCVOID, arg2: SIZE_T) -> BOOL; // aclui-rust/src/types_i386.rs // gen:b912100371ee
    pub fn FreeLibrary(arg1: HMODULE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:fcc80d36382e
    pub fn GetCurrentProcess() -> HANDLE; // aclui-rust/src/types_i386.rs // gen:0dfc645e02a4
    pub fn GetCurrentProcessId() -> DWORD; // aclui-rust/src/types_i386.rs // gen:5381fab34a2f
    pub fn GetLastError() -> DWORD; // aclui-rust/src/types_i386.rs // gen:50e246193424
    pub fn GetMessageW(arg1: LPMSG, arg2: HWND, arg3: UINT, arg4: UINT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:2b769d30b290
    pub fn GetProcAddress(arg1: HINSTANCE, arg2: LPCSTR) -> FARPROC; // aclui-rust/src/types_i386.rs // gen:2f213353c565
    pub fn InitOnceExecuteOnce( InitOnce: PINIT_ONCE, InitFn: PINIT_ONCE_FN, Parameter: PVOID, Context: *mut LPVOID, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:83c0e9b23bf1
    pub fn InitializeCriticalSectionEx( lpCriticalSection: LPCRITICAL_SECTION, dwSpinCount: u32, Flags: u32, ) -> BOOL; // msvcrt-sys/src/bindgen_i386.rs // gen:90fdae6c8e87
    pub fn LeaveCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:d32c25758174
    pub fn LoadLibraryA(arg1: LPCSTR) -> HINSTANCE; // aclui-rust/src/types_i386.rs // gen:fd1cf5811182
    pub fn MapViewOfFile( arg1: HANDLE, arg2: DWORD, arg3: DWORD, arg4: DWORD, arg5: SIZE_T, ) -> PVOID; // aclui-rust/src/types_i386.rs // gen:dbd1b9e35493
    pub fn MapViewOfFileEx( arg1: HANDLE, arg2: DWORD, arg3: DWORD, arg4: DWORD, arg5: SIZE_T, arg6: PVOID, ) -> PVOID; // aclui-rust/src/types_i386.rs // gen:5932170ec25d
    pub fn MultiByteToWideChar( arg1: UINT, arg2: DWORD, arg3: LPCSTR, arg4: ::core::ffi::c_int, arg5: LPWSTR, arg6: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:364345b52ec2
    pub fn RegCloseKey(hKey: HKEY) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:d83c13224bef
    pub fn RegEnumKeyExA( hKey: HKEY, dwIndex: DWORD, lpName: LPSTR, lpcchName: LPDWORD, lpReserved: LPDWORD, lpClass: LPSTR, lpcchClass: LPDWORD, lpftLastWriteTime: PFILETIME, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:b803d8f05287
    pub fn RegGetValueA( hkey: HKEY, lpSubKey: LPCSTR, lpValue: LPCSTR, dwFlags: DWORD, pdwType: LPDWORD, pvData: PVOID, pcbData: LPDWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:f69396ceac30
    pub fn RegGetValueW( hkey: HKEY, lpSubKey: LPCWSTR, lpValue: LPCWSTR, dwFlags: DWORD, pdwType: LPDWORD, pvData: PVOID, pcbData: LPDWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:6b953dafc98b
    pub fn RegOpenKeyExA( arg1: HKEY, arg2: LPCSTR, arg3: DWORD, arg4: REGSAM, arg5: PHKEY, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:e57575460c08
    pub fn RegQueryValueExA( hKey: HKEY, lpValueName: LPCSTR, lpReserved: LPDWORD, lpType: LPDWORD, lpData: LPBYTE, lpcbData: LPDWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:6bcb7f4421b5
    pub fn ReleaseSemaphore(arg1: HANDLE, arg2: LONG, arg3: LPLONG) -> BOOL; // aclui-rust/src/types_i386.rs // gen:1ea006080465
    pub fn ResumeThread(arg1: HANDLE) -> DWORD; // aclui-rust/src/types_i386.rs // gen:6b2822824bd9
    pub fn SetEvent(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:198f85e2baee
    pub fn SetLastError(arg1: DWORD); // aclui-rust/src/types_i386.rs // gen:08f4ac87288b
    pub fn SleepEx(arg1: DWORD, arg2: BOOL) -> DWORD; // aclui-rust/src/types_i386.rs // gen:e68076b69a4d
    pub fn TerminateThread(hThread: HANDLE, dwExitCode: DWORD) -> BOOL; // aclui-rust/src/types_i386.rs // gen:1c29d8825ce8
    pub fn UnmapViewOfFile(arg1: LPCVOID) -> BOOL; // aclui-rust/src/types_i386.rs // gen:80b0457f5c41
    pub fn WaitForSingleObject(hHandle: HANDLE, dwMilliseconds: DWORD) -> DWORD; // aclui-rust/src/types_i386.rs // gen:0d4f240a125e
    pub fn WideCharToMultiByte( arg1: UINT, arg2: DWORD, arg3: LPCWSTR, arg4: ::core::ffi::c_int, arg5: LPSTR, arg6: ::core::ffi::c_int, arg7: LPCSTR, arg8: LPBOOL, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:0e129f7cfff2
    pub fn lstrcpyW(lpString1: LPWSTR, lpString2: LPCWSTR) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:eea6eb419b40
    pub fn lstrcpynA(arg1: LPSTR, arg2: LPCSTR, arg3: ::core::ffi::c_int) -> LPSTR; // aclui-rust/src/types_i386.rs // gen:dcf787d63821
    pub fn lstrcpynW(arg1: LPWSTR, arg2: LPCWSTR, arg3: ::core::ffi::c_int) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:0abd4a9770ae
    pub fn lstrlenW(arg1: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:244f3df56f54
    pub fn timeGetTime() -> DWORD; // dsound-rust/src/types_i386.rs // gen:901f856d0d48
}
// ==== end port resolve ====

// ==== port resolve: cross-TU definitions (generated) ====
pub use crate::dplayx::dplayx_global::DPLAYX_HresultToString;
pub use crate::dplayx::dplobby::DPL_CreateCompoundAddress;
pub use crate::dplayx::dplobby::DPL_EnumAddress;
pub use crate::dplayx::dplaysp::DPSP_CreateSPPlayerData;
pub use crate::dplayx::dplayx_messages::DP_MSG_ComputeMessageSize;
pub use crate::dplayx::dplayx_messages::DP_MSG_ForwardPlayerCreation;
pub use crate::dplayx::dplayx_messages::DP_MSG_ReadPackedPlayer;
pub use crate::dplayx::dplayx_messages::DP_MSG_ReplyReceived;
pub use crate::dplayx::dplayx_messages::DP_MSG_SendAddForwardAck;
pub use crate::dplayx::dplayx_messages::DP_MSG_SendAddPlayerToGroup;
pub use crate::dplayx::dplayx_messages::DP_MSG_SendCreatePlayer;
pub use crate::dplayx::dplayx_messages::DP_MSG_SendPingReply;
pub use crate::dplayx::dplayx_messages::DP_MSG_SendRequestPlayerId;
pub use crate::dplayx::dplayx_messages::DP_MSG_ToSelf;
pub use crate::dplayx::name_server::NS_AddRemoteComputerAsNameServer;
pub use crate::dplayx::name_server::NS_DeleteSessionCache;
pub use crate::dplayx::name_server::NS_InitializeSessionCache;
pub use crate::dplayx::name_server::NS_InvalidateSessionCache;
pub use crate::dplayx::name_server::NS_PruneSessionCache;
pub use crate::dplayx::name_server::NS_ReplyToEnumSessionsRequest;
pub use crate::dplayx::name_server::NS_ResetSessionEnumeration;
pub use crate::dplayx::name_server::NS_SendSessionRequestBroadcast;
pub use crate::dplayx::name_server::NS_SetLocalAddr;
pub use crate::dplayx::name_server::NS_SetLocalComputerAsNameServer;
pub use crate::dplayx::name_server::NS_WalkSessions;
pub use crate::dplayx::dplaysp::__WINE_DBCL_FIXME;
pub use crate::dplayx::dplay::cbDeleteElemFromHeap;
pub use crate::dplayx::dplay::dplay_create;
pub use crate::dplayx::dplaysp::dplaysp_create;
pub use crate::dplayx::dplobby::dplobby_create;
pub use crate::dplayx::lobbysp::dplobbysp_create;
// ==== end cross-TU definitions ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, RtlUnicodeStringPrintf, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbLengthW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfExW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};
pub use conutils_h::{AnsiText, Binary, CON_STREAM, CON_STREAM_MODE, CON_WRITE_FUNC, ConInitStdStreams, ConInitStdStreamsAndMode, ConMsgPrintf, ConMsgPuts, ConPrintf, ConPrintfV, ConPuts, ConResMsgPrintf, ConResMsgPrintfEx, ConResPrintf, ConResPrintfEx, ConResPrintfV, ConResPuts, ConResPutsEx, ConSetThreadUILanguage, ConStdStreamsSetCacheCodePage, ConStreamGetOSHandle, ConStreamInit, ConStreamInitEx, ConStreamSetCacheCodePage, ConStreamSetMode, ConStreamSetOSHandle, ConStreamWrite, ConWrite, INVALID_CP, K32LoadStringW, PCON_STREAM, StdErr, StdIn, StdOut, UTF16Text, UTF8Text, WideText, csStdErr, csStdIn, csStdOut};
pub use winelist_rust::{list_add_after, list_add_before, list_add_head, list_add_tail, list_count, list_empty, list_head, list_init, list_move_head, list_move_tail, list_next, list_prev, list_remove, list_tail};

// ==== port facts: constants evaluated by clang from the C headers (generated -- `rustconv port resolve`) ====
pub const DPERR_ABORTED: HRESULT = 0x887701A4_u32 as HRESULT; // clang, dplayx_global.c
pub const DPERR_ACCESSDENIED: HRESULT = 0x8877000A_u32 as HRESULT; // clang, dplay.c
pub const DPERR_ACTIVEPLAYERS: HRESULT = 0x88770014_u32 as HRESULT; // clang, dplayx_global.c
pub const DPERR_ALREADYINITIALIZED: HRESULT = 0x88770005_u32 as HRESULT; // clang, dplay.c
pub const DPERR_ALREADYREGISTERED: HRESULT = 0x88770442_u32 as HRESULT; // clang, dplayx_global.c
pub const DPERR_APPNOTSTARTED: HRESULT = 0x887703FC_u32 as HRESULT; // clang, dplayx_global.c
pub const DPERR_AUTHENTICATIONFAILED: HRESULT = 0x887707D0_u32 as HRESULT; // clang, dplayx_global.c
pub const DPERR_BUFFERTOOLARGE: HRESULT = 0x887703E8_u32 as HRESULT; // clang, dplayx_global.c
pub const DPERR_BUFFERTOOSMALL: HRESULT = 0x8877001E_u32 as HRESULT; // clang, dplay.c
pub const DPERR_BUSY: HRESULT = 0x8877010E_u32 as HRESULT; // clang, dplayx_global.c
pub const DPERR_CANCELFAILED: HRESULT = 0x8877017C_u32 as HRESULT; // clang, dplayx_global.c
pub const DPERR_CANCELLED: HRESULT = 0x8877019A_u32 as HRESULT; // clang, dplayx_global.c
pub const DPERR_CANNOTCREATESERVER: HRESULT = 0x88770122_u32 as HRESULT; // clang, dplayx_global.c
pub const DPERR_CANTADDPLAYER: HRESULT = 0x88770028_u32 as HRESULT; // clang, dplay.c
pub const DPERR_CANTCREATEGROUP: HRESULT = 0x88770032_u32 as HRESULT; // clang, dplayx_global.c
pub const DPERR_CANTCREATEPLAYER: HRESULT = 0x8877003C_u32 as HRESULT; // clang, dplayx_global.c
pub const DPERR_CANTCREATEPROCESS: HRESULT = 0x887703F2_u32 as HRESULT; // clang, dplayx_global.c
pub const DPERR_CANTCREATESESSION: HRESULT = 0x88770046_u32 as HRESULT; // clang, dplayx_global.c
pub const DPERR_CANTLOADCAPI: HRESULT = 0x8877080C_u32 as HRESULT; // clang, dplayx_global.c
pub const DPERR_CANTLOADSECURITYPACKAGE: HRESULT = 0x887707F8_u32 as HRESULT; // clang, dplayx_global.c
pub const DPERR_CANTLOADSSPI: HRESULT = 0x887707DA_u32 as HRESULT; // clang, dplayx_global.c
pub const DPERR_CAPSNOTAVAILABLEYET: HRESULT = 0x88770050_u32 as HRESULT; // clang, dplayx_global.c
pub const DPERR_CONNECTING: HRESULT = 0x8877015E_u32 as HRESULT; // clang, dplay.c
pub const DPERR_CONNECTIONLOST: HRESULT = 0x88770168_u32 as HRESULT; // clang, dplayx_global.c
pub const DPERR_ENCRYPTIONFAILED: HRESULT = 0x887707E4_u32 as HRESULT; // clang, dplayx_global.c
pub const DPERR_ENCRYPTIONNOTSUPPORTED: HRESULT = 0x88770802_u32 as HRESULT; // clang, dplayx_global.c
pub const DPERR_EXCEPTION: HRESULT = 0x8877005A_u32 as HRESULT; // clang, dplayx_global.c
pub const DPERR_GENERIC: HRESULT = 0x80004005_u32 as HRESULT; // clang, dplay.c
pub const DPERR_INVALIDFLAGS: HRESULT = 0x88770078_u32 as HRESULT; // clang, dplay.c
pub const DPERR_INVALIDGROUP: HRESULT = 0x8877009B_u32 as HRESULT; // clang, dplay.c
pub const DPERR_INVALIDINTERFACE: HRESULT = 0x88770406_u32 as HRESULT; // clang, dplayx_global.c
pub const DPERR_INVALIDOBJECT: HRESULT = 0x88770082_u32 as HRESULT; // clang, dplay.c
pub const DPERR_INVALIDPARAMS: HRESULT = 0x80070057_u32 as HRESULT; // clang, dplay.c
pub const DPERR_INVALIDPASSWORD: HRESULT = 0x88770154_u32 as HRESULT; // clang, dplayx_global.c
pub const DPERR_INVALIDPLAYER: HRESULT = 0x88770096_u32 as HRESULT; // clang, dplay.c
pub const DPERR_INVALIDPRIORITY: HRESULT = 0x88770186_u32 as HRESULT; // clang, dplayx_global.c
pub const DPERR_LOGONDENIED: HRESULT = 0x88770820_u32 as HRESULT; // clang, dplayx_global.c
pub const DPERR_NOCAPS: HRESULT = 0x887700A0_u32 as HRESULT; // clang, dplayx_global.c
pub const DPERR_NOCONNECTION: HRESULT = 0x887700AA_u32 as HRESULT; // clang, dplayx_global.c
pub const DPERR_NOINTERFACE: HRESULT = 0x80004002_u32 as HRESULT; // clang, dplayx_global.c
pub const DPERR_NOMESSAGES: HRESULT = 0x887700BE_u32 as HRESULT; // clang, dplay.c
pub const DPERR_NONAMESERVERFOUND: HRESULT = 0x887700C8_u32 as HRESULT; // clang, dplayx_global.c
pub const DPERR_NONEWPLAYERS: HRESULT = 0x8877014A_u32 as HRESULT; // clang, dplayx_global.c
pub const DPERR_NOPLAYERS: HRESULT = 0x887700D2_u32 as HRESULT; // clang, dplayx_global.c
pub const DPERR_NOSERVICEPROVIDER: HRESULT = 0x88770410_u32 as HRESULT; // clang, dplayx_global.c
pub const DPERR_NOSESSIONS: HRESULT = 0x887700DC_u32 as HRESULT; // clang, dplay.c
pub const DPERR_NOTHANDLED: HRESULT = 0x88770190_u32 as HRESULT; // clang, dplayx_global.c
pub const DPERR_NOTLOBBIED: HRESULT = 0x8877042E_u32 as HRESULT; // clang, dplayx_global.c
pub const DPERR_NOTLOGGEDIN: HRESULT = 0x88770816_u32 as HRESULT; // clang, dplayx_global.c
pub const DPERR_NOTREGISTERED: HRESULT = 0x8877044C_u32 as HRESULT; // clang, dplayx_global.c
pub const DPERR_OUTOFMEMORY: HRESULT = 0x8007000E_u32 as HRESULT; // clang, dplay.c
pub const DPERR_PENDING: HRESULT = 0x8000000A_u32 as HRESULT; // clang, dplayx_global.c
pub const DPERR_PLAYERLOST: HRESULT = 0x8877012C_u32 as HRESULT; // clang, dplayx_global.c
pub const DPERR_SENDTOOBIG: HRESULT = 0x887700E6_u32 as HRESULT; // clang, dplayx_global.c
pub const DPERR_SERVICEPROVIDERLOADED: HRESULT = 0x88770438_u32 as HRESULT; // clang, dplayx_global.c
pub const DPERR_SESSIONLOST: HRESULT = 0x88770136_u32 as HRESULT; // clang, dplayx_global.c
pub const DPERR_SIGNFAILED: HRESULT = 0x887707EE_u32 as HRESULT; // clang, dplayx_global.c
pub const DPERR_TIMEOUT: HRESULT = 0x887700F0_u32 as HRESULT; // clang, dplayx_global.c
pub const DPERR_UNAVAILABLE: HRESULT = 0x887700FA_u32 as HRESULT; // clang, dplay.c
pub const DPERR_UNINITIALIZED: HRESULT = 0x88770140_u32 as HRESULT; // clang, dplay.c
pub const DPERR_UNKNOWNAPPLICATION: HRESULT = 0x8877041A_u32 as HRESULT; // clang, dplayx_global.c
pub const DPERR_UNKNOWNMESSAGE: HRESULT = 0x88770172_u32 as HRESULT; // clang, dplayx_global.c
pub const DPERR_UNSUPPORTED: HRESULT = 0x80004001_u32 as HRESULT; // clang, dplayx_global.c
pub const DPERR_USERCANCEL: HRESULT = 0x88770118_u32 as HRESULT; // clang, dplayx_global.c
pub const DPOPEN_RETURNSTATUS: i32 = 0x80; // clang, dplay.c
pub const DP_OK: HRESULT = 0; // clang, dplay.c
// ==== end port facts ====

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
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
    ) -> ::core::ffi::c_int; // dpclassfactory.c
    pub fn strcat(
        _Dest: *mut ::core::ffi::c_char,
        _Source: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char; // dplobby.c
    pub fn strcpy(
        _Dest: *mut ::core::ffi::c_char,
        _Source: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char; // dplayx_global.c
    pub fn strlen(_Str: *const ::core::ffi::c_char) -> size_t; // dplay.c
}
pub use crate::dplayx::name_server::compat_wcsnlen as wcsnlen; // dll/directx/wine/dplayx/name_server.c:49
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
#[macro_export] macro_rules! IDirectPlayLobby_ConnectEx { ($p0:expr, $p1:expr, $p2:expr, $p3:expr, $p4:expr $(,)?) => { ((*(*$p0).lpVtbl).ConnectEx).unwrap_unchecked()((($p0) as _), (($p1) as _), (($p2) as _), (($p3) as _), (($p4) as _)) }; } // gen:620f3a519856
#[macro_export] macro_rules! IDirectPlayX_AddGroupToGroup { ($p0:expr, $p1:expr, $p2:expr $(,)?) => { ((*(*$p0).lpVtbl).AddGroupToGroup).unwrap_unchecked()((($p0) as _), (($p1) as _), (($p2) as _)) }; } // gen:17d78bf56ec4
#[macro_export] macro_rules! IDirectPlayX_AddPlayerToGroup { ($p0:expr, $p1:expr, $p2:expr $(,)?) => { ((*(*$p0).lpVtbl).AddPlayerToGroup).unwrap_unchecked()((($p0) as _), (($p1) as _), (($p2) as _)) }; } // gen:09ca41ba5ea6
#[macro_export] macro_rules! IDirectPlayX_CancelMessage { ($p0:expr, $p1:expr, $p2:expr $(,)?) => { ((*(*$p0).lpVtbl).CancelMessage).unwrap_unchecked()((($p0) as _), (($p1) as _), (($p2) as _)) }; } // gen:09a5230f1683
#[macro_export] macro_rules! IDirectPlayX_CancelPriority { ($p0:expr, $p1:expr, $p2:expr, $p3:expr $(,)?) => { ((*(*$p0).lpVtbl).CancelPriority).unwrap_unchecked()((($p0) as _), (($p1) as _), (($p2) as _), (($p3) as _)) }; } // gen:eccad519db26
#[macro_export] macro_rules! IDirectPlayX_Close { ($p0:expr $(,)?) => { ((*(*$p0).lpVtbl).Close).unwrap_unchecked()((($p0) as _)) }; } // gen:1ad77cf24a0b
#[macro_export] macro_rules! IDirectPlayX_CreateGroup { ($p0:expr, $p1:expr, $p2:expr, $p3:expr, $p4:expr, $p5:expr $(,)?) => { ((*(*$p0).lpVtbl).CreateGroup).unwrap_unchecked()((($p0) as _), (($p1) as _), (($p2) as _), (($p3) as _), (($p4) as _), (($p5) as _)) }; } // gen:98ac34dcb5a3
#[macro_export] macro_rules! IDirectPlayX_CreateGroupInGroup { ($p0:expr, $p1:expr, $p2:expr, $p3:expr, $p4:expr, $p5:expr, $p6:expr $(,)?) => { ((*(*$p0).lpVtbl).CreateGroupInGroup).unwrap_unchecked()((($p0) as _), (($p1) as _), (($p2) as _), (($p3) as _), (($p4) as _), (($p5) as _), (($p6) as _)) }; } // gen:956b041982ff
#[macro_export] macro_rules! IDirectPlayX_CreatePlayer { ($p0:expr, $p1:expr, $p2:expr, $p3:expr, $p4:expr, $p5:expr, $p6:expr $(,)?) => { ((*(*$p0).lpVtbl).CreatePlayer).unwrap_unchecked()((($p0) as _), (($p1) as _), (($p2) as _), (($p3) as _), (($p4) as _), (($p5) as _), (($p6) as _)) }; } // gen:23825aa0428d
#[macro_export] macro_rules! IDirectPlayX_DeleteGroupFromGroup { ($p0:expr, $p1:expr, $p2:expr $(,)?) => { ((*(*$p0).lpVtbl).DeleteGroupFromGroup).unwrap_unchecked()((($p0) as _), (($p1) as _), (($p2) as _)) }; } // gen:a1333717d773
#[macro_export] macro_rules! IDirectPlayX_DeletePlayerFromGroup { ($p0:expr, $p1:expr, $p2:expr $(,)?) => { ((*(*$p0).lpVtbl).DeletePlayerFromGroup).unwrap_unchecked()((($p0) as _), (($p1) as _), (($p2) as _)) }; } // gen:3b26200d6332
#[macro_export] macro_rules! IDirectPlayX_DestroyGroup { ($p0:expr, $p1:expr $(,)?) => { ((*(*$p0).lpVtbl).DestroyGroup).unwrap_unchecked()((($p0) as _), (($p1) as _)) }; } // gen:ed200ae61b43
#[macro_export] macro_rules! IDirectPlayX_DestroyPlayer { ($p0:expr, $p1:expr $(,)?) => { ((*(*$p0).lpVtbl).DestroyPlayer).unwrap_unchecked()((($p0) as _), (($p1) as _)) }; } // gen:8e1825ecebbf
#[macro_export] macro_rules! IDirectPlayX_EnumConnections { ($p0:expr, $p1:expr, $p2:expr, $p3:expr, $p4:expr $(,)?) => { ((*(*$p0).lpVtbl).EnumConnections).unwrap_unchecked()((($p0) as _), (($p1) as _), (($p2) as _), (($p3) as _), (($p4) as _)) }; } // gen:627e5eed3e7b
#[macro_export] macro_rules! IDirectPlayX_EnumGroupPlayers { ($p0:expr, $p1:expr, $p2:expr, $p3:expr, $p4:expr, $p5:expr $(,)?) => { ((*(*$p0).lpVtbl).EnumGroupPlayers).unwrap_unchecked()((($p0) as _), (($p1) as _), (($p2) as _), (($p3) as _), (($p4) as _), (($p5) as _)) }; } // gen:9a7ca527958d
#[macro_export] macro_rules! IDirectPlayX_EnumGroups { ($p0:expr, $p1:expr, $p2:expr, $p3:expr, $p4:expr $(,)?) => { ((*(*$p0).lpVtbl).EnumGroups).unwrap_unchecked()((($p0) as _), (($p1) as _), (($p2) as _), (($p3) as _), (($p4) as _)) }; } // gen:119268be2629
#[macro_export] macro_rules! IDirectPlayX_EnumGroupsInGroup { ($p0:expr, $p1:expr, $p2:expr, $p3:expr, $p4:expr, $p5:expr $(,)?) => { ((*(*$p0).lpVtbl).EnumGroupsInGroup).unwrap_unchecked()((($p0) as _), (($p1) as _), (($p2) as _), (($p3) as _), (($p4) as _), (($p5) as _)) }; } // gen:16d87f5a00b8
#[macro_export] macro_rules! IDirectPlayX_EnumPlayers { ($p0:expr, $p1:expr, $p2:expr, $p3:expr, $p4:expr $(,)?) => { ((*(*$p0).lpVtbl).EnumPlayers).unwrap_unchecked()((($p0) as _), (($p1) as _), (($p2) as _), (($p3) as _), (($p4) as _)) }; } // gen:100f4de665c8
#[macro_export] macro_rules! IDirectPlayX_EnumSessions { ($p0:expr, $p1:expr, $p2:expr, $p3:expr, $p4:expr, $p5:expr $(,)?) => { ((*(*$p0).lpVtbl).EnumSessions).unwrap_unchecked()((($p0) as _), (($p1) as _), (($p2) as _), (($p3) as _), (($p4) as _), (($p5) as _)) }; } // gen:c076053a4a61
#[macro_export] macro_rules! IDirectPlayX_GetCaps { ($p0:expr, $p1:expr, $p2:expr $(,)?) => { ((*(*$p0).lpVtbl).GetCaps).unwrap_unchecked()((($p0) as _), (($p1) as _), (($p2) as _)) }; } // gen:f06172cdee1a
#[macro_export] macro_rules! IDirectPlayX_GetGroupConnectionSettings { ($p0:expr, $p1:expr, $p2:expr, $p3:expr, $p4:expr $(,)?) => { ((*(*$p0).lpVtbl).GetGroupConnectionSettings).unwrap_unchecked()((($p0) as _), (($p1) as _), (($p2) as _), (($p3) as _), (($p4) as _)) }; } // gen:967869015107
#[macro_export] macro_rules! IDirectPlayX_GetGroupData { ($p0:expr, $p1:expr, $p2:expr, $p3:expr, $p4:expr $(,)?) => { ((*(*$p0).lpVtbl).GetGroupData).unwrap_unchecked()((($p0) as _), (($p1) as _), (($p2) as _), (($p3) as _), (($p4) as _)) }; } // gen:24270b455de8
#[macro_export] macro_rules! IDirectPlayX_GetGroupFlags { ($p0:expr, $p1:expr, $p2:expr $(,)?) => { ((*(*$p0).lpVtbl).GetGroupFlags).unwrap_unchecked()((($p0) as _), (($p1) as _), (($p2) as _)) }; } // gen:638ba6450263
#[macro_export] macro_rules! IDirectPlayX_GetGroupName { ($p0:expr, $p1:expr, $p2:expr, $p3:expr $(,)?) => { ((*(*$p0).lpVtbl).GetGroupName).unwrap_unchecked()((($p0) as _), (($p1) as _), (($p2) as _), (($p3) as _)) }; } // gen:9cfd3726fd9a
#[macro_export] macro_rules! IDirectPlayX_GetGroupOwner { ($p0:expr, $p1:expr, $p2:expr $(,)?) => { ((*(*$p0).lpVtbl).GetGroupOwner).unwrap_unchecked()((($p0) as _), (($p1) as _), (($p2) as _)) }; } // gen:0d48ccd2b914
#[macro_export] macro_rules! IDirectPlayX_GetGroupParent { ($p0:expr, $p1:expr, $p2:expr $(,)?) => { ((*(*$p0).lpVtbl).GetGroupParent).unwrap_unchecked()((($p0) as _), (($p1) as _), (($p2) as _)) }; } // gen:63c8dabff07b
#[macro_export] macro_rules! IDirectPlayX_GetMessageCount { ($p0:expr, $p1:expr, $p2:expr $(,)?) => { ((*(*$p0).lpVtbl).GetMessageCount).unwrap_unchecked()((($p0) as _), (($p1) as _), (($p2) as _)) }; } // gen:2993eb2c6cb8
#[macro_export] macro_rules! IDirectPlayX_GetMessageQueue { ($p0:expr, $p1:expr, $p2:expr, $p3:expr, $p4:expr, $p5:expr $(,)?) => { ((*(*$p0).lpVtbl).GetMessageQueue).unwrap_unchecked()((($p0) as _), (($p1) as _), (($p2) as _), (($p3) as _), (($p4) as _), (($p5) as _)) }; } // gen:d45f5781d862
#[macro_export] macro_rules! IDirectPlayX_GetPlayerAccount { ($p0:expr, $p1:expr, $p2:expr, $p3:expr, $p4:expr $(,)?) => { ((*(*$p0).lpVtbl).GetPlayerAccount).unwrap_unchecked()((($p0) as _), (($p1) as _), (($p2) as _), (($p3) as _), (($p4) as _)) }; } // gen:e39806d56c9b
#[macro_export] macro_rules! IDirectPlayX_GetPlayerAddress { ($p0:expr, $p1:expr, $p2:expr, $p3:expr $(,)?) => { ((*(*$p0).lpVtbl).GetPlayerAddress).unwrap_unchecked()((($p0) as _), (($p1) as _), (($p2) as _), (($p3) as _)) }; } // gen:395e7ead4e26
#[macro_export] macro_rules! IDirectPlayX_GetPlayerCaps { ($p0:expr, $p1:expr, $p2:expr, $p3:expr $(,)?) => { ((*(*$p0).lpVtbl).GetPlayerCaps).unwrap_unchecked()((($p0) as _), (($p1) as _), (($p2) as _), (($p3) as _)) }; } // gen:b2bb39b39879
#[macro_export] macro_rules! IDirectPlayX_GetPlayerData { ($p0:expr, $p1:expr, $p2:expr, $p3:expr, $p4:expr $(,)?) => { ((*(*$p0).lpVtbl).GetPlayerData).unwrap_unchecked()((($p0) as _), (($p1) as _), (($p2) as _), (($p3) as _), (($p4) as _)) }; } // gen:4ddf0235f204
#[macro_export] macro_rules! IDirectPlayX_GetPlayerFlags { ($p0:expr, $p1:expr, $p2:expr $(,)?) => { ((*(*$p0).lpVtbl).GetPlayerFlags).unwrap_unchecked()((($p0) as _), (($p1) as _), (($p2) as _)) }; } // gen:26ad053be79e
#[macro_export] macro_rules! IDirectPlayX_GetPlayerName { ($p0:expr, $p1:expr, $p2:expr, $p3:expr $(,)?) => { ((*(*$p0).lpVtbl).GetPlayerName).unwrap_unchecked()((($p0) as _), (($p1) as _), (($p2) as _), (($p3) as _)) }; } // gen:9d5441caecb5
#[macro_export] macro_rules! IDirectPlayX_GetSessionDesc { ($p0:expr, $p1:expr, $p2:expr $(,)?) => { ((*(*$p0).lpVtbl).GetSessionDesc).unwrap_unchecked()((($p0) as _), (($p1) as _), (($p2) as _)) }; } // gen:bdbd11c7ce0a
#[macro_export] macro_rules! IDirectPlayX_Initialize { ($p0:expr, $p1:expr $(,)?) => { ((*(*$p0).lpVtbl).Initialize).unwrap_unchecked()((($p0) as _), (($p1) as _)) }; } // gen:f4fb6e211f93
#[macro_export] macro_rules! IDirectPlayX_InitializeConnection { ($p0:expr, $p1:expr, $p2:expr $(,)?) => { ((*(*$p0).lpVtbl).InitializeConnection).unwrap_unchecked()((($p0) as _), (($p1) as _), (($p2) as _)) }; } // gen:67e1d27267da
#[macro_export] macro_rules! IDirectPlayX_Open { ($p0:expr, $p1:expr, $p2:expr $(,)?) => { ((*(*$p0).lpVtbl).Open).unwrap_unchecked()((($p0) as _), (($p1) as _), (($p2) as _)) }; } // gen:346697ba7bb5
#[macro_export] macro_rules! IDirectPlayX_QueryInterface { ($p0:expr, $p1:expr, $p2:expr $(,)?) => { ((*(*$p0).lpVtbl).QueryInterface).unwrap_unchecked()((($p0) as _), (($p1) as _), (($p2) as _)) }; } // gen:dcf290875642
#[macro_export] macro_rules! IDirectPlayX_Receive { ($p0:expr, $p1:expr, $p2:expr, $p3:expr, $p4:expr, $p5:expr $(,)?) => { ((*(*$p0).lpVtbl).Receive).unwrap_unchecked()((($p0) as _), (($p1) as _), (($p2) as _), (($p3) as _), (($p4) as _), (($p5) as _)) }; } // gen:0eb1b1a9175e
#[macro_export] macro_rules! IDirectPlayX_Release { ($p0:expr $(,)?) => { ((*(*$p0).lpVtbl).Release).unwrap_unchecked()((($p0) as _)) }; } // gen:8c57f695df19
#[macro_export] macro_rules! IDirectPlayX_SecureOpen { ($p0:expr, $p1:expr, $p2:expr, $p3:expr, $p4:expr $(,)?) => { ((*(*$p0).lpVtbl).SecureOpen).unwrap_unchecked()((($p0) as _), (($p1) as _), (($p2) as _), (($p3) as _), (($p4) as _)) }; } // gen:30b8bfb5db36
#[macro_export] macro_rules! IDirectPlayX_Send { ($p0:expr, $p1:expr, $p2:expr, $p3:expr, $p4:expr, $p5:expr $(,)?) => { ((*(*$p0).lpVtbl).Send).unwrap_unchecked()((($p0) as _), (($p1) as _), (($p2) as _), (($p3) as _), (($p4) as _), (($p5) as _)) }; } // gen:c5a61de5c84e
#[macro_export] macro_rules! IDirectPlayX_SendChatMessage { ($p0:expr, $p1:expr, $p2:expr, $p3:expr, $p4:expr $(,)?) => { ((*(*$p0).lpVtbl).SendChatMessage).unwrap_unchecked()((($p0) as _), (($p1) as _), (($p2) as _), (($p3) as _), (($p4) as _)) }; } // gen:684cf13c91b4
#[macro_export] macro_rules! IDirectPlayX_SendEx { ($p0:expr, $p1:expr, $p2:expr, $p3:expr, $p4:expr, $p5:expr, $p6:expr, $p7:expr, $p8:expr, $p9:expr $(,)?) => { ((*(*$p0).lpVtbl).SendEx).unwrap_unchecked()((($p0) as _), (($p1) as _), (($p2) as _), (($p3) as _), (($p4) as _), (($p5) as _), (($p6) as _), (($p7) as _), (($p8) as _), (($p9) as _)) }; } // gen:b9686b00a836
#[macro_export] macro_rules! IDirectPlayX_SetGroupConnectionSettings { ($p0:expr, $p1:expr, $p2:expr, $p3:expr $(,)?) => { ((*(*$p0).lpVtbl).SetGroupConnectionSettings).unwrap_unchecked()((($p0) as _), (($p1) as _), (($p2) as _), (($p3) as _)) }; } // gen:9eee1a7a17ee
#[macro_export] macro_rules! IDirectPlayX_SetGroupData { ($p0:expr, $p1:expr, $p2:expr, $p3:expr, $p4:expr $(,)?) => { ((*(*$p0).lpVtbl).SetGroupData).unwrap_unchecked()((($p0) as _), (($p1) as _), (($p2) as _), (($p3) as _), (($p4) as _)) }; } // gen:6c6a71f6ff75
#[macro_export] macro_rules! IDirectPlayX_SetGroupName { ($p0:expr, $p1:expr, $p2:expr, $p3:expr $(,)?) => { ((*(*$p0).lpVtbl).SetGroupName).unwrap_unchecked()((($p0) as _), (($p1) as _), (($p2) as _), (($p3) as _)) }; } // gen:1a3490db21b9
#[macro_export] macro_rules! IDirectPlayX_SetGroupOwner { ($p0:expr, $p1:expr, $p2:expr $(,)?) => { ((*(*$p0).lpVtbl).SetGroupOwner).unwrap_unchecked()((($p0) as _), (($p1) as _), (($p2) as _)) }; } // gen:dd53cf7b04fe
#[macro_export] macro_rules! IDirectPlayX_SetPlayerData { ($p0:expr, $p1:expr, $p2:expr, $p3:expr, $p4:expr $(,)?) => { ((*(*$p0).lpVtbl).SetPlayerData).unwrap_unchecked()((($p0) as _), (($p1) as _), (($p2) as _), (($p3) as _), (($p4) as _)) }; } // gen:b5670c58c912
#[macro_export] macro_rules! IDirectPlayX_SetPlayerName { ($p0:expr, $p1:expr, $p2:expr, $p3:expr $(,)?) => { ((*(*$p0).lpVtbl).SetPlayerName).unwrap_unchecked()((($p0) as _), (($p1) as _), (($p2) as _), (($p3) as _)) }; } // gen:dd615367431e
#[macro_export] macro_rules! IDirectPlayX_SetSessionDesc { ($p0:expr, $p1:expr, $p2:expr $(,)?) => { ((*(*$p0).lpVtbl).SetSessionDesc).unwrap_unchecked()((($p0) as _), (($p1) as _), (($p2) as _)) }; } // gen:2d4e1e1de92f
#[macro_export] macro_rules! IDirectPlayX_StartSession { ($p0:expr, $p1:expr, $p2:expr $(,)?) => { ((*(*$p0).lpVtbl).StartSession).unwrap_unchecked()((($p0) as _), (($p1) as _), (($p2) as _)) }; } // gen:53f14cae6dcd
#[macro_export] macro_rules! IsEqualCLSID { ($p0:expr, $p1:expr $(,)?) => { (((memcmp((($p0) as _), (($p1) as _), ((core::mem::size_of::<GUID>()) as _))) as isize == 0) as c_int) }; } // gen:f2d273a54bca
pub const CLASS_E_CLASSNOTAVAILABLE: HRESULT = ((0x80040111u32) as HRESULT); // gen:1197fd83f980
pub const CLASS_E_NOAGGREGATION: HRESULT = ((0x80040110u32) as HRESULT); // gen:01676cfea511
pub const DPERR_INVALIDPARAM: HRESULT = ((0x80070057u32) as HRESULT); // gen:23607a1a31d0
pub const DPERR_NOMEMORY: HRESULT = ((0x8007000Eu32) as HRESULT); // gen:e86d536aff6c
pub const E_NOINTERFACE: HRESULT = ((0x80004002u32) as HRESULT); // gen:80daa5b2ffa6
pub const E_NOTIMPL: HRESULT = ((0x80004001u32) as HRESULT); // gen:cbf314acc21c
pub const HKEY_LOCAL_MACHINE: HKEY = ((((((0x80000002u32) as LONG)) as LONG_PTR)) as HKEY); // gen:6463b26ca00d
#[inline] // gen:dc9a16403a7a
pub unsafe fn IClassFactory_AddRef(This: *mut IClassFactory) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:cadbabb17eeb
pub unsafe fn IClassFactory_QueryInterface(This: *mut IClassFactory, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:a5031cdaccf8
pub unsafe fn IDirectPlayLobby_EnumAddressTypes(This: *mut IDirectPlayLobby, arg1: LPDPLENUMADDRESSTYPESCALLBACK, arg2: *const GUID, arg3: LPVOID, arg4: DWORD) -> HRESULT { ((*(*This).lpVtbl).EnumAddressTypes.unwrap_unchecked())(This, arg1, arg2, arg3, arg4) } // widl C wrapper
#[inline] // gen:332b8254e1c4
pub unsafe fn IDirectPlayLobby_EnumLocalApplications(This: *mut IDirectPlayLobby, arg1: LPDPLENUMLOCALAPPLICATIONSCALLBACK, arg2: LPVOID, arg3: DWORD) -> HRESULT { ((*(*This).lpVtbl).EnumLocalApplications.unwrap_unchecked())(This, arg1, arg2, arg3) } // widl C wrapper
#[inline] // gen:cf864de03388
pub unsafe fn IDirectPlayLobby_GetConnectionSettings(This: *mut IDirectPlayLobby, arg1: DWORD, arg2: LPVOID, arg3: LPDWORD) -> HRESULT { ((*(*This).lpVtbl).GetConnectionSettings.unwrap_unchecked())(This, arg1, arg2, arg3) } // widl C wrapper
#[inline] // gen:dbc68664fd45
pub unsafe fn IDirectPlayLobby_QueryInterface(This: *mut IDirectPlayLobby, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:ba6a57e00dda
pub unsafe fn IDirectPlayLobby_Release(This: *mut IDirectPlayLobby) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:bdbcbadc3fdc
pub unsafe fn IDirectPlayLobby_SetConnectionSettings(This: *mut IDirectPlayLobby, arg1: DWORD, arg2: DWORD, arg3: LPDPLCONNECTION) -> HRESULT { ((*(*This).lpVtbl).SetConnectionSettings.unwrap_unchecked())(This, arg1, arg2, arg3) } // widl C wrapper
#[inline] // gen:c067e96f42a2
pub unsafe fn IDirectPlaySP_AddRef(This: *mut IDirectPlaySP) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:6dd60669d876
pub unsafe fn IDirectPlaySP_GetSPPlayerData(This: *mut IDirectPlaySP, idPlayer: DPID, lplpData: *mut LPVOID, lpdwDataSize: LPDWORD, dwFlags: DWORD) -> HRESULT { ((*(*This).lpVtbl).GetSPPlayerData.unwrap_unchecked())(This, idPlayer, lplpData, lpdwDataSize, dwFlags) } // widl C wrapper
#[inline] // gen:f9100e5d5662
pub unsafe fn IDirectPlaySP_QueryInterface(This: *mut IDirectPlaySP, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:098b2d743f96
pub unsafe fn IDirectPlaySP_Release(This: *mut IDirectPlaySP) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:b352edafc712
pub unsafe fn IDirectPlaySP_SetSPPlayerData(This: *mut IDirectPlaySP, idPlayer: DPID, lpData: LPVOID, dwDataSize: DWORD, dwFlags: DWORD) -> HRESULT { ((*(*This).lpVtbl).SetSPPlayerData.unwrap_unchecked())(This, idPlayer, lpData, dwDataSize, dwFlags) } // widl C wrapper
#[inline] // gen:6ad0b58c268c
pub unsafe fn IUnknown_AddRef(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
pub type REFGUID = *const GUID; // gen:4c78e76f64d6
pub type REFIID = *const IID; // gen:c79168ffaea6
pub const S_OK: HRESULT = ((0) as HRESULT); // gen:9969a2c48b97
pub use crate::{IDirectPlayLobby_ConnectEx, IDirectPlayX_AddGroupToGroup, IDirectPlayX_AddPlayerToGroup, IDirectPlayX_CancelMessage, IDirectPlayX_CancelPriority, IDirectPlayX_Close, IDirectPlayX_CreateGroup, IDirectPlayX_CreateGroupInGroup, IDirectPlayX_CreatePlayer, IDirectPlayX_DeleteGroupFromGroup, IDirectPlayX_DeletePlayerFromGroup, IDirectPlayX_DestroyGroup, IDirectPlayX_DestroyPlayer, IDirectPlayX_EnumConnections, IDirectPlayX_EnumGroupPlayers, IDirectPlayX_EnumGroups, IDirectPlayX_EnumGroupsInGroup, IDirectPlayX_EnumPlayers, IDirectPlayX_EnumSessions, IDirectPlayX_GetCaps, IDirectPlayX_GetGroupConnectionSettings, IDirectPlayX_GetGroupData, IDirectPlayX_GetGroupFlags, IDirectPlayX_GetGroupName, IDirectPlayX_GetGroupOwner, IDirectPlayX_GetGroupParent, IDirectPlayX_GetMessageCount, IDirectPlayX_GetMessageQueue, IDirectPlayX_GetPlayerAccount, IDirectPlayX_GetPlayerAddress, IDirectPlayX_GetPlayerCaps, IDirectPlayX_GetPlayerData, IDirectPlayX_GetPlayerFlags, IDirectPlayX_GetPlayerName, IDirectPlayX_GetSessionDesc, IDirectPlayX_Initialize, IDirectPlayX_InitializeConnection, IDirectPlayX_Open, IDirectPlayX_QueryInterface, IDirectPlayX_Receive, IDirectPlayX_Release, IDirectPlayX_SecureOpen, IDirectPlayX_Send, IDirectPlayX_SendChatMessage, IDirectPlayX_SendEx, IDirectPlayX_SetGroupConnectionSettings, IDirectPlayX_SetGroupData, IDirectPlayX_SetGroupName, IDirectPlayX_SetGroupOwner, IDirectPlayX_SetPlayerData, IDirectPlayX_SetPlayerName, IDirectPlayX_SetSessionDesc, IDirectPlayX_StartSession, IsEqualCLSID};
// ==== end SDK header macros ====

// ==== port macros: the module's own C macros (generated -- `rustconv port macros`) ====
// dll/directx/wine/dplayx/dplayx_messages.h:291: #define DPLAYI_SUPERPACKEDPLAYER_PLAYER_COUNT_SIZE(mask) (((mask) >> 6) & 0x3) // gen:77bc74a40743
#[allow(unused_macros)]
macro_rules! DPLAYI_SUPERPACKEDPLAYER_PLAYER_COUNT_SIZE {
    ($mask:expr $(,)?) => { (::win32macros_rust::c_arith::c_and((::win32macros_rust::c_arith::c_shr(($mask), 6i32)), 0x3i32)) };
}
#[allow(unused_imports)]
pub(crate) use DPLAYI_SUPERPACKEDPLAYER_PLAYER_COUNT_SIZE;
// dll/directx/wine/dplayx/dplayx_messages.h:290: #define DPLAYI_SUPERPACKEDPLAYER_PLAYER_DATA_LENGTH_SIZE(mask) (((mask) >> 4) & 0x3) // gen:a7a5cd5ad70a
#[allow(unused_macros)]
macro_rules! DPLAYI_SUPERPACKEDPLAYER_PLAYER_DATA_LENGTH_SIZE {
    ($mask:expr $(,)?) => { (::win32macros_rust::c_arith::c_and((::win32macros_rust::c_arith::c_shr(($mask), 4i32)), 0x3i32)) };
}
#[allow(unused_imports)]
pub(crate) use DPLAYI_SUPERPACKEDPLAYER_PLAYER_DATA_LENGTH_SIZE;
// dll/directx/wine/dplayx/dplayx_messages.h:293: #define DPLAYI_SUPERPACKEDPLAYER_SHORTCUT_COUNT_SIZE(mask) (((mask) >> 9) & 0x3) // gen:860d9a2d5064
#[allow(unused_macros)]
macro_rules! DPLAYI_SUPERPACKEDPLAYER_SHORTCUT_COUNT_SIZE {
    ($mask:expr $(,)?) => { (::win32macros_rust::c_arith::c_and((::win32macros_rust::c_arith::c_shr(($mask), 9i32)), 0x3i32)) };
}
#[allow(unused_imports)]
pub(crate) use DPLAYI_SUPERPACKEDPLAYER_SHORTCUT_COUNT_SIZE;
// dll/directx/wine/dplayx/dplayx_messages.h:289: #define DPLAYI_SUPERPACKEDPLAYER_SP_DATA_LENGTH_SIZE(mask) (((mask) >> 2) & 0x3) // gen:447e2db2d6e4
#[allow(unused_macros)]
macro_rules! DPLAYI_SUPERPACKEDPLAYER_SP_DATA_LENGTH_SIZE {
    ($mask:expr $(,)?) => { (::win32macros_rust::c_arith::c_and((::win32macros_rust::c_arith::c_shr(($mask), 2i32)), 0x3i32)) };
}
#[allow(unused_imports)]
pub(crate) use DPLAYI_SUPERPACKEDPLAYER_SP_DATA_LENGTH_SIZE;
// dll/directx/wine/dplayx/dplayx_global.c:60: #define DPLAYX_AcquireSemaphore() TRACE( "Waiting for DPLAYX semaphore\n" ); WaitForSingleObject( hDplayxSema, INFINITE ); TRACE( "Through wait\n" ) // gen:83108d73b574
#[allow(unused_macros)]
macro_rules! DPLAYX_AcquireSemaphore {
    () => {{
        TRACE!("Waiting for DPLAYX semaphore\n");
        WaitForSingleObject(hDplayxSema, INFINITE);
        TRACE!("Through wait\n");
    }};
}
#[allow(unused_imports)]
pub(crate) use DPLAYX_AcquireSemaphore;
// dll/directx/wine/dplayx/dplayx_global.c:64: #define DPLAYX_ReleaseSemaphore() ReleaseSemaphore( hDplayxSema, 1, NULL ); TRACE( "DPLAYX Semaphore released\n" ) // gen:ef5a88031ef2
#[allow(unused_macros)]
macro_rules! DPLAYX_ReleaseSemaphore {
    () => {{
        ReleaseSemaphore(hDplayxSema, 1, core::ptr::null_mut());
        TRACE!("DPLAYX Semaphore released\n");
    }};
}
#[allow(unused_imports)]
pub(crate) use DPLAYX_ReleaseSemaphore;
// dll/directx/wine/dplayx/dplayx_queue.h:61: #define DPQ_FIRST(head) ( (head).lpQHFirst ) // gen:aedd9293209b
#[allow(unused_macros)]
macro_rules! DPQ_FIRST {
    ($head:expr $(,)?) => { (($head).lpQHFirst) };
}
#[allow(unused_imports)]
pub(crate) use DPQ_FIRST;
// dll/directx/wine/dplayx/dplayx_queue.h:54: #define DPQ_INIT(head) do{ (head).lpQHFirst = NULL; (head).lpQHLast = &(head).lpQHFirst; } while(0) // gen:ee2bb03d4a65
#[allow(unused_macros)]
macro_rules! DPQ_INIT {
    ($head:expr $(,)?) => {{
        ($head).lpQHFirst = core::ptr::null_mut();
        ($head).lpQHLast = core::ptr::addr_of_mut!(($head).lpQHFirst);
    }};
}
#[allow(unused_imports)]
pub(crate) use DPQ_INIT;
// dll/directx/wine/dplayx/dplayx_queue.h:34: #define DPQ_INSERT(a, b, c) DPQ_INSERT_IN_TAIL(a,b,c) // gen:7d79d8b82618
#[allow(unused_macros)]
macro_rules! DPQ_INSERT {
    ($a:expr, $b:expr, $c:ident $(,)?) => {
        DPQ_INSERT_IN_TAIL!($a, $b, $c)
    };
}
#[allow(unused_imports)]
pub(crate) use DPQ_INSERT;
// dll/directx/wine/dplayx/dplayx_queue.h:73: #define DPQ_INSERT_IN_TAIL(head, elm, field) do { (elm)->field.lpQNext = NULL; (elm)->field.lpQPrev = (head).lpQHLast; *(head).lpQHLast = (elm); (head).lpQHLast = &(elm)->field.lpQNext; } while(0) // gen:7f33dcd1a40f
#[allow(unused_macros)]
macro_rules! DPQ_INSERT_IN_TAIL {
    ($head:expr, $elm:expr, $field:ident $(,)?) => {{
        (*$elm).$field.lpQNext = core::ptr::null_mut();
        (*$elm).$field.lpQPrev = ($head).lpQHLast;
        *($head).lpQHLast = $elm;
        ($head).lpQHLast = core::ptr::addr_of_mut!((*$elm).$field.lpQNext);
    }};
}
#[allow(unused_imports)]
pub(crate) use DPQ_INSERT_IN_TAIL;
// dll/directx/wine/dplayx/dplayx_queue.h:67: #define DPQ_NEXT(elem) (elem).lpQNext // gen:a1a4d3033ce9
#[allow(unused_macros)]
macro_rules! DPQ_NEXT {
    ($elem:expr $(,)?) => { (($elem).lpQNext) };
}
#[allow(unused_imports)]
pub(crate) use DPQ_NEXT;
// dll/directx/wine/dplayx/dplayx_queue.h:82: #define DPQ_REMOVE(head, elm, field) do { if (((elm)->field.lpQNext) != NULL) (elm)->field.lpQNext->field.lpQPrev = (elm)->field.lpQPrev; else (head).lpQHLast = (elm)->field.lpQPrev; *(elm)->field.lpQPrev = (elm)->field.lpQNext; } while(0) // gen:a068ce95663a
#[allow(unused_macros)]
macro_rules! DPQ_REMOVE {
    ($head:expr, $elm:expr, $field:ident $(,)?) => {{
        if !(*$elm).$field.lpQNext.is_null() {
            (*(*$elm).$field.lpQNext).$field.lpQPrev = (*$elm).$field.lpQPrev;
        } else {
            ($head).lpQHLast = (*$elm).$field.lpQPrev;
        }
        *(*$elm).$field.lpQPrev = (*$elm).$field.lpQNext;
    }};
}
#[allow(unused_imports)]
pub(crate) use DPQ_REMOVE;
// dll/directx/wine/dplayx/lobbysp.h:493: #define IDPLobbySP_AddRef(p) (p)->lpVtbl->AddRef(p) // gen:e6b038b08960
#[allow(unused_macros)]
macro_rules! IDPLobbySP_AddRef {
    ($p:expr $(,)?) => {
        ((*(*$p).lpVtbl).AddRef.unwrap_unchecked())($p)
    };
}
#[allow(unused_imports)]
pub(crate) use IDPLobbySP_AddRef;
// dll/directx/wine/dplayx/lobbysp.h:492: #define IDPLobbySP_QueryInterface(p, a, b) (p)->lpVtbl->QueryInterface(p,a,b) // gen:64a740104e3d
#[allow(unused_macros)]
macro_rules! IDPLobbySP_QueryInterface {
    ($p:expr, $a:expr, $b:expr $(,)?) => {
        ((*(*$p).lpVtbl).QueryInterface.unwrap_unchecked())($p, $a, $b)
    };
}
#[allow(unused_imports)]
pub(crate) use IDPLobbySP_QueryInterface;
// dll/directx/wine/dplayx/lobbysp.h:494: #define IDPLobbySP_Release(p) (p)->lpVtbl->Release(p) // gen:851c8cb31137
#[allow(unused_macros)]
macro_rules! IDPLobbySP_Release {
    ($p:expr $(,)?) => {
        ((*(*$p).lpVtbl).Release.unwrap_unchecked())($p)
    };
}
#[allow(unused_imports)]
pub(crate) use IDPLobbySP_Release;
// ==== end port macros ====
