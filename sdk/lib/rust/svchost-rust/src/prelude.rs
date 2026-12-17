//! svchost-rust prelude — the single import surface the translated modules use.
//! Bridges the bindgen `types` island and the translated C. Anything bindgen leaves out
//! (CRT, inlines, sibling-C externs, hand-transcribed consts) is declared here ONCE.
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

pub use crate::types::*;
pub use core::ffi::{c_char, c_int, c_long, c_short, c_uchar, c_uint, c_ushort, c_void};
// C's `size_t`: bindgen spells it `usize` inline, so no island carries the name the C uses.
pub type size_t = usize;
pub use core::ptr::{addr_of, addr_of_mut};

// ================= debug ======================================================================
// reactos/debug.h DPRINT/UNIMPLEMENTED — MACROS, never out-of-line fns
// (field manual §9.65: an out-of-line no-op is an optimization barrier). debug_macros.py
// rewrites C's bare `UNIMPLEMENTED;` to `UNIMPLEMENTED!()`, so the prelude must have it.
// DPRINT1 and UNIMPLEMENTED PRINT in this DBG=1 tree, kernel and user mode alike: it comes from
// win32macros-rust with the other macros.
#[macro_export] macro_rules! DPRINT  { ($($arg:tt)*) => { ::win32macros_rust::DBG_TYPECHECK!($($arg)*) }; }
#[macro_export] macro_rules! UNIMPLEMENTED { () => { ::win32macros_rust::UNIMPLEMENTED!() }; }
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
pub use win32macros_rust::{ALIGN_UP, ARRAYSIZE, ARRAY_SIZE, ARRAY_SIZE_PACKED, ASSERT, C_ASSERT, CopyMemory, DBG_TYPECHECK, DBG_UNREFERENCED_LOCAL_VARIABLE, DECLARE_CONST_UNICODE_STRING, DPRINT1, DWLP_DLGPROC, DWLP_MSGRESULT, DWLP_USER, ERR_ON, FAILED_UNEXPECTEDLY, FD_SET, FD_ZERO, FIELD_OFFSET, FIXME_ON, GET_WHEEL_DELTA_WPARAM, GET_X_LPARAM, GET_Y_LPARAM, GetAValue, GetBValue, GetGValue, GetRValue, HIBYTE, HIWORD, HRESULT_FROM_WIN32, HandleToUlong, IDE_SET_ADVANCE_PIO_MODE, IDE_SET_DEFAULT_PIO_MODE, IDE_SET_MWDMA_MODE, IDE_SET_SWDMA_MODE, IDE_SET_UDMA_MODE, INVALID_HANDLE_VALUE, IS_INTRESOURCE, InitializeObjectAttributes, IntToPtr, InterlockedCompareExchange, InterlockedCompareExchangePointer, InterlockedDecrement, InterlockedDecrement64, InterlockedExchange, InterlockedExchangePointer, InterlockedIncrement, InterlockedIncrement64, IsContainerPartition, IsEqualGUID, IsFTPartition, IsRecognizedPartition, LANGIDFROMLCID, LOBYTE, LOWORD, LongToHandle, LongToPtr, MAKEINTATOM, MAKEINTRESOURCEA, MAKEINTRESOURCEW, MAKELANGID, MAKELCID, MAKELONG, MAKEWORD, MoveMemory, PAGE_ROUND_UP, PRIMARYLANGID, PtrToInt, PtrToLong, PtrToUint, PtrToUlong, RGB, RGBA, RTL_CONSTANT_STRING, RTL_CONTAINS_FIELD, RTL_FIELD_SIZE, RTL_NUMBER_OF, RTL_NUMBER_OF_FIELD, RTL_SIZEOF_THROUGH_FIELD, RtlCopyMemory, RtlFillMemory, RtlGetProcessHeap, RtlMoveMemory, RtlSecureZeroMemory, RtlZeroMemory, SORTIDFROMLCID, SRB_STATUS, SUBLANGID, SecureZeroMemory, TRACE_ON, UIntToPtr, ULongToHandle, ULongToPtr, UNICODE_NULL, UNIMPLEMENTED_DBGBREAK, UNREACHABLE, UNREFERENCED_PARAMETER, UintToPtr, UlongToHandle, UlongToPtr, WARN_ON, WINE_ERR, WINE_ERR_, WINE_FIXME, WINE_FIXME_, WINE_TRACE, WINE_TRACE_, WINE_UNIMPLEMENTED, WINE_WARN, WINE_WARN_, ZeroMemory, __FUNCTION__, __HRESULT_FROM_WIN32, __debugbreak, __p___argc, __p___argv, __p___wargv, __p__environ, __p__pgmptr, __p__wenviron, __p__wpgmptr, __va_call, __wine_dprintf, __wine_is_debug_on, _byteswap_uint64, _byteswap_ulong, _byteswap_ushort, _copysignf, _countof, acosf, array_len_raw, asinf, atan2f, atanf, ceilf, copysignf, cosf, coshf, debugstr_a, debugstr_an, debugstr_fourcc, debugstr_guid, debugstr_time, debugstr_variant, debugstr_vt, debugstr_w, debugstr_wn, expf, fabsf, floorf, fmax, fmaxf, fmin, fminf, fmodf, heap_alloc, heap_alloc_zero, heap_calloc, heap_free, heap_realloc, iswalnum, iswalpha, iswcntrl, iswdigit, iswgraph, iswlower, iswprint, iswpunct, iswspace, iswupper, iswxdigit, log10f, log2, log2f, logf, lrint, lrintf, powf, rint, rintf, round, roundf, sinf, sinhf, sqrtf, strlenW, tanf, tanhf, tolowerW, wide_bytes, wine_dbgstr_a, wine_dbgstr_fourcc, wine_dbgstr_guid, wine_dbgstr_longlong, wine_dbgstr_point, wine_dbgstr_rect, wine_dbgstr_variant, wine_dbgstr_vt, wine_dbgstr_w, wmemchr};
// <assert.h>-style `assert!`: win32macros_rust's, forwarded so it beats core's prelude `assert!`.
macro_rules! assert {
    ($($t:tt)*) => { ::win32macros_rust::assert!($($t)*) };
}

// The island re-exports the base NT identity: pub use ntdll_sys::nt::*;

// ==== port resolve: tree consensus (generated -- re-run `rustconv port resolve`) ====
pub const CLSCTX_INPROC_SERVER: DWORD = 0x1; // acppage-rust/src/prelude.rs // gen:b43ac871f918
pub const COINIT_DISABLE_OLE1DDE: DWORD = 0x4; // ole32-rust/src/compobj/com.rs // gen:9307b455263a
pub const CP_ACP: u32 = 0; // advapi32-sys/src/bindgen_amd64.rs // gen:b2344a3cbdb6
pub const LANG_USER_DEFAULT: u32 = 1024; // arp-rust/src/prelude.rs // gen:a9e42c89e747
pub const LCMAP_LOWERCASE: u32 = 256; // advpack-rust/src/types_amd64.rs // gen:b8e0595817f1
pub const NO_MULTIPLE_TRUSTEE: _MULTIPLE_TRUSTEE_OPERATION = _MULTIPLE_TRUSTEE_OPERATION_NO_MULTIPLE_TRUSTEE; // island enum // gen:cd876a7a4a4d
pub const RPC_S_OK: RPC_STATUS = 0; // advapi32-rust/src/prelude.rs // gen:2cf5bd2da631
pub const SET_ACCESS: _ACCESS_MODE = _ACCESS_MODE_SET_ACCESS; // island enum // gen:4e6b6078e096
pub const TRUSTEE_IS_GROUP: _TRUSTEE_TYPE = _TRUSTEE_TYPE_TRUSTEE_IS_GROUP; // island enum // gen:1896d5053c78
pub const TRUSTEE_IS_SID: _TRUSTEE_FORM = _TRUSTEE_FORM_TRUSTEE_IS_SID; // island enum // gen:435edb7cc893
extern "C" {
    pub fn wcscat(dst: *mut u16, src: *const u16) -> *mut u16; // activeds-rust/src/prelude.rs // gen:587742793a2c
    pub fn wcscpy(dst: *mut u16, src: *const u16) -> *mut u16; // activeds-rust/src/prelude.rs // gen:13391f57321c
    pub fn wcslen(s: *const u16) -> usize; // access-rust/src/prelude.rs // gen:1246e81e5c62
    pub static CLSID_GlobalOptions: CLSID; // evr-rust/src/types_amd64.rs // gen:2298dbe3d70d
    pub static IID_IGlobalOptions: GUID; // aclui-rust/src/types_amd64.rs // gen:c97bad8e1d99
}
extern "system" {
    pub fn ActivateActCtx(arg1: HANDLE, arg2: *mut ULONG_PTR) -> BOOL; // aclui-rust/src/types_i386.rs // gen:29ed4658ed7c
    pub fn CoCreateInstance( rclsid: *const GUID, pUnkOuter: *mut c_void, dwClsContext: u32, riid: *const GUID, ppv: *mut LPVOID, ) -> HRESULT; // ifmon-rust/src/prelude.rs // gen:644cb71b42d0
    pub fn CoInitializeEx(lpReserved: LPVOID, dwCoInit: DWORD) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:2431352e9bcb
    pub fn CreateActCtxW(arg1: PCACTCTXW) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:d695af8d3c6d
    pub fn DeactivateActCtx(arg1: DWORD, arg2: ULONG_PTR) -> BOOL; // aclui-rust/src/types_i386.rs // gen:9e27d03e160d
    pub fn DebugBreak(); // aclui-rust/src/types_i386.rs // gen:f423611c3e66
    pub fn EnterCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:b4d73724c7aa
    pub fn ExitProcess(arg1: UINT) -> !; // aclui-rust/src/types_i386.rs // gen:d346b8e3eada
    pub fn ExpandEnvironmentStringsW(arg1: LPCWSTR, arg2: LPWSTR, arg3: DWORD) -> DWORD; // aclui-rust/src/types_i386.rs // gen:5d86047a10cc
    pub fn FreeLibrary(arg1: HMODULE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:fcc80d36382e
    pub fn GetCommandLineW() -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:127f73cc1f5f
    pub fn GetCurrentProcess() -> HANDLE; // aclui-rust/src/types_i386.rs // gen:0dfc645e02a4
    pub fn GetCurrentProcessId() -> DWORD; // aclui-rust/src/types_i386.rs // gen:5381fab34a2f
    pub fn GetCurrentThread() -> HANDLE; // aclui-rust/src/types_i386.rs // gen:dde70d52bf8b
    pub fn GetCurrentThreadId() -> DWORD; // aclui-rust/src/types_i386.rs // gen:b82f9257e472
    pub fn GetLastError() -> DWORD; // aclui-rust/src/types_i386.rs // gen:50e246193424
    pub fn GetProcAddress(arg1: HINSTANCE, arg2: LPCSTR) -> FARPROC; // aclui-rust/src/types_i386.rs // gen:2f213353c565
    pub fn GetProcessHeap() -> HANDLE; // aclui-rust/src/types_i386.rs // gen:8b50fa1e44f3
    pub fn GetTokenInformation( arg1: HANDLE, arg2: TOKEN_INFORMATION_CLASS, arg3: PVOID, arg4: DWORD, arg5: PDWORD, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:b5f5325287e0
    pub fn HeapAlloc(arg1: HANDLE, arg2: DWORD, arg3: SIZE_T) -> PVOID; // aclui-rust/src/types_i386.rs // gen:3aaa7317691b
    pub fn HeapFree(arg1: HANDLE, arg2: DWORD, arg3: PVOID) -> BOOL; // aclui-rust/src/types_i386.rs // gen:cd40b76d9b6b
    pub fn I_RpcMapWin32Status(Status: i32) -> NTSTATUS; // lsasrv-rust/src/lsasrv/lsarpc.rs // gen:4de0b3a9eb12
    pub fn InitializeCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:4cc9a88dd118
    pub fn InitializeSecurityDescriptor(arg1: PSECURITY_DESCRIPTOR, arg2: DWORD) -> BOOL; // aclui-rust/src/types_i386.rs // gen:729c1a54fbfc
    pub fn LCMapStringW( Locale: LCID, dwMapFlags: DWORD, lpSrcStr: LPCWSTR, cchSrc: ::core::ffi::c_int, lpDestStr: LPWSTR, cchDest: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:33c4c994a423
    pub fn LeaveCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:d32c25758174
    pub fn LoadLibraryExW(arg1: LPCWSTR, arg2: HANDLE, arg3: DWORD) -> HINSTANCE; // aclui-rust/src/types_i386.rs // gen:04330743bd1e
    pub fn LocalAlloc(arg1: UINT, arg2: SIZE_T) -> HLOCAL; // aclui-rust/src/types_i386.rs // gen:68642d9620a9
    pub fn LocalFree(arg1: HLOCAL) -> HLOCAL; // aclui-rust/src/types_i386.rs // gen:7fcc067b765c
    pub fn Netbios(ncb: PNCB) -> UCHAR; // netapi32-rust/src/netapi32/netbios.rs // gen:ab4db9cceaf2
    pub fn OpenProcessToken(arg1: HANDLE, arg2: DWORD, arg3: PHANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:b240d6950849
    pub fn OpenThreadToken(arg1: HANDLE, arg2: DWORD, arg3: BOOL, arg4: PHANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:75794f5c2124
    pub fn RegCloseKey(hKey: HKEY) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:d83c13224bef
    pub fn RegOpenKeyExW( arg1: HKEY, arg2: LPCWSTR, arg3: DWORD, arg4: REGSAM, arg5: PHKEY, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:a5045db5aff0
    pub fn RegQueryValueExW( hKey: HKEY, lpValueName: LPCWSTR, lpReserved: LPDWORD, lpType: LPDWORD, lpData: LPBYTE, lpcbData: LPDWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:cef016468a4f
    pub fn RegisterServiceCtrlHandlerW( arg1: LPCWSTR, arg2: LPHANDLER_FUNCTION, ) -> SERVICE_STATUS_HANDLE; // setupapi-rust/src/types_i386.rs // gen:bb0e3340f7de
    pub fn RegisterWaitForSingleObject( arg1: PHANDLE, arg2: HANDLE, arg3: WAITORTIMERCALLBACK, arg4: PVOID, arg5: ULONG, arg6: ULONG, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:fd015994accc
    pub fn ReleaseActCtx(arg1: HANDLE); // aclui-rust/src/types_i386.rs // gen:8ef81952d246
    pub fn RpcMgmtSetServerStackSize(ThreadStackSize: ULONG) -> RPC_STATUS; // syssetup-rust/src/types_i386.rs // gen:d8ab853b46c8
    pub fn RpcMgmtStopServerListening(Binding: RPC_BINDING_HANDLE) -> RPC_STATUS; // syssetup-rust/src/types_i386.rs // gen:2585c0c65f67
    pub fn RpcMgmtWaitServerListen() -> RPC_STATUS; // syssetup-rust/src/types_i386.rs // gen:19adde57e9e7
    pub fn RpcServerListen( MinimumCallThreads: ::core::ffi::c_uint, MaxCalls: ::core::ffi::c_uint, DontWait: ::core::ffi::c_uint, ) -> RPC_STATUS; // syssetup-rust/src/types_i386.rs // gen:f113b1c69f58
    pub fn RpcServerRegisterIf( IfSpec: *mut ::core::ffi::c_void, MgrTypeUuid: *mut UUID, MgrEpv: *mut ::core::ffi::c_void, ) -> RPC_STATUS; // syssetup-rust/src/types_i386.rs // gen:25d476dec417
    pub fn RpcServerUnregisterIf( IfSpec: *mut ::core::ffi::c_void, MgrTypeUuid: *mut UUID, WaitForCallsToComplete: ::core::ffi::c_uint, ) -> RPC_STATUS; // syssetup-rust/src/types_i386.rs // gen:6ae32db90d8d
    pub fn RpcServerUnregisterIfEx( IfSpec: *mut ::core::ffi::c_void, MgrTypeUuid: *mut UUID, RundownContextHandles: ::core::ffi::c_int, ) -> RPC_STATUS; // syssetup-rust/src/types_i386.rs // gen:7281928dc245
    pub fn RpcServerUseProtseqEpW( Protseq: *mut ::core::ffi::c_ushort, MaxCalls: ::core::ffi::c_uint, Endpoint: *mut ::core::ffi::c_ushort, SecurityDescriptor: *mut ::core::ffi::c_void, ) -> RPC_STATUS; // syssetup-rust/src/types_i386.rs // gen:76a0c0af7f09
    pub fn SetEntriesInAclW( cCountOfExplicitEntries: ULONG, pListOfExplicitEntries: PEXPLICIT_ACCESS_W, OldAcl: PACL, NewAcl: *mut PACL, ) -> DWORD; // setupapi-rust/src/types_i386.rs // gen:ab5a728304b7
    pub fn SetErrorMode(arg1: UINT) -> UINT; // aclui-rust/src/types_i386.rs // gen:5d4cd40b4dce
    pub fn SetSecurityDescriptorDacl( arg1: PSECURITY_DESCRIPTOR, arg2: BOOL, arg3: PACL, arg4: BOOL, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:f3432952b9cd
    pub fn SetSecurityDescriptorGroup(arg1: PSECURITY_DESCRIPTOR, arg2: PSID, arg3: BOOL) -> BOOL; // aclui-rust/src/types_i386.rs // gen:059b271f394c
    pub fn SetSecurityDescriptorOwner(arg1: PSECURITY_DESCRIPTOR, arg2: PSID, arg3: BOOL) -> BOOL; // aclui-rust/src/types_i386.rs // gen:35c910704961
    pub fn SetServiceStatus(arg1: SERVICE_STATUS_HANDLE, arg2: LPSERVICE_STATUS) -> BOOL; // setupapi-rust/src/types_i386.rs // gen:416d3f8be204
    pub fn SetUnhandledExceptionFilter( arg1: LPTOP_LEVEL_EXCEPTION_FILTER, ) -> LPTOP_LEVEL_EXCEPTION_FILTER; // aclui-rust/src/types_i386.rs // gen:c74b19a24bb2
    pub fn StartServiceCtrlDispatcherW(arg1: *const SERVICE_TABLE_ENTRYW) -> BOOL; // setupapi-rust/src/types_i386.rs // gen:0d0957d9f8b6
    pub fn WideCharToMultiByte( arg1: UINT, arg2: DWORD, arg3: LPCWSTR, arg4: ::core::ffi::c_int, arg5: LPSTR, arg6: ::core::ffi::c_int, arg7: LPCSTR, arg8: LPBOOL, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:0e129f7cfff2
    pub fn lstrcmpW(arg1: LPCWSTR, arg2: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:4862658b57c4
    pub fn lstrcmpiW(arg1: LPCWSTR, arg2: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:f3454dea79d1
    pub fn lstrlenW(arg1: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:244f3df56f54
}
// ==== end port resolve ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfExW, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, RtlUnicodeStringPrintf, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbLengthW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfExW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCbLengthW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};

// ==== port facts: constants evaluated by clang from the C headers (generated -- `rustconv port resolve`) ====
pub const EOAC_DISABLE_AAA: i32 = 0x1000; // clang, svchost.c
pub const EOAC_NO_CUSTOM_MARSHAL: i32 = 0x2000; // clang, svchost.c
// ==== end port facts ====

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// ==== end port local types ====

// ==== port externs: C functions declared outside the island -- c2rust signature, clang calling convention (generated -- `rustconv port resolve`) ====
// ==== end port externs ====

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

// ==== port resolve: cross-TU definitions (generated) ====
pub use crate::svchost::rpcsrv::RpcpInitRpcServer;
pub use crate::svchost::rpcsrv::RpcpStartRpcServer;
pub use crate::svchost::rpcsrv::RpcpStopRpcServer;
pub use crate::svchost::rpcsrv::RpcpStopRpcServerEx;
pub use crate::svchost::netbios::SvcNetBiosClose;
pub use crate::svchost::netbios::SvcNetBiosInit;
pub use crate::svchost::netbios::SvcNetBiosOpen;
pub use crate::svchost::netbios::SvcNetBiosReset;
pub use crate::svchost::svchost::SvcRegisterStopCallback;
// ==== end cross-TU definitions ====

// ================= hand: what the generated blocks above cannot supply ==========================
// svchost.h's debug macros: `SvchostDbgPrint(lev, fmt, ...)` is DbgPrintEx(DPFLTR_SVCHOST_ID,
// DPFLTR_MASK | lev, "[SVCHOST] %lx.%lx: " fmt, pid, tid, ...) -- the prefix PASTED onto the format
// literal, so the call sites pass the format as a literal and concat! joins them at compile time.
macro_rules! SvchostDbgPrint {
    ($lev:expr, $fmt:literal $(, $arg:expr)* $(,)?) => {
        DbgPrintEx(
            crate::types::_DPFLTR_TYPE_DPFLTR_SVCHOST_ID as ULONG,
            DPFLTR_MASK | $lev,
            concat!("[SVCHOST] %lx.%lx: ", $fmt, "\0").as_ptr() as PCSTR,
            GetCurrentProcessId(),
            GetCurrentThreadId()
            $(, $arg)*
        )
    };
}
macro_rules! DBG_ERR {
    ($fmt:literal $(, $arg:expr)* $(,)?) => { SvchostDbgPrint!(1, $fmt $(, $arg)*) };
}
macro_rules! DBG_TRACE {
    ($fmt:literal $(, $arg:expr)* $(,)?) => { SvchostDbgPrint!(4, $fmt $(, $arg)*) };
}
#[allow(unused_imports)]
pub(crate) use {DBG_ERR, DBG_TRACE, SvchostDbgPrint};

// security.cxx (C in a .cxx file) is Rust too: svchost/security.rs.
pub use crate::svchost::security::InitializeSecurity;

// Hand-declared for security.rs: `port resolve` leaves these unresolved. The COM ones
// are objidl.h/objbase.h items the C-mode island doesn't carry; HKEY_LOCAL_MACHINE
// and E_FAIL it copied from tree consensus before but dropped silently (2026-12-12).
pub const HKEY_LOCAL_MACHINE: HKEY = 0x8000_0002u32 as i32 as isize as HKEY; // winreg.h
pub const E_FAIL: HRESULT = 0x8000_4005u32 as HRESULT; // winerror.h
// objidl.h tagGLOBALOPT_PROPERTIES / tagGLOBALOPT_EH_VALUES (C enums: int-sized).
pub type GLOBALOPT_PROPERTIES = c_int;
pub const COMGLB_EXCEPTION_HANDLING: GLOBALOPT_PROPERTIES = 1;
pub const COMGLB_EXCEPTION_DONOT_HANDLE_FATAL: ULONG_PTR = 1;
pub const COMGLB_EXCEPTION_DONOT_HANDLE: ULONG_PTR = COMGLB_EXCEPTION_DONOT_HANDLE_FATAL;
/// objidl.h's IGlobalOptions (IUnknown + Set/Query), the C `lpVtbl` layout.
#[repr(C)]
pub struct IGlobalOptionsVtbl {
    pub QueryInterface: unsafe extern "system" fn(*mut IGlobalOptions, *const GUID, *mut *mut c_void) -> HRESULT,
    pub AddRef: unsafe extern "system" fn(*mut IGlobalOptions) -> ULONG,
    pub Release: unsafe extern "system" fn(*mut IGlobalOptions) -> ULONG,
    pub Set: unsafe extern "system" fn(*mut IGlobalOptions, GLOBALOPT_PROPERTIES, ULONG_PTR) -> HRESULT,
    pub Query: unsafe extern "system" fn(*mut IGlobalOptions, GLOBALOPT_PROPERTIES, *mut ULONG_PTR) -> HRESULT,
}
#[repr(C)]
pub struct IGlobalOptions {
    pub lpVtbl: *const IGlobalOptionsVtbl,
}
impl IGlobalOptions {
    /// IGlobalOptions_Set (COBJMACROS).
    pub unsafe fn Set(&mut self, property: GLOBALOPT_PROPERTIES, value: ULONG_PTR) -> HRESULT {
        ((*self.lpVtbl).Set)(self, property, value)
    }
    /// IGlobalOptions_Release (COBJMACROS).
    pub unsafe fn Release(&mut self) -> ULONG {
        ((*self.lpVtbl).Release)(self)
    }
}
extern "system" {
    // objbase.h. asAuthSvc is SOLE_AUTHENTICATION_SERVICE*; svchost passes NULL.
    pub fn CoInitializeSecurity(
        pSecDesc: PSECURITY_DESCRIPTOR, cAuthSvc: LONG, asAuthSvc: *mut c_void, pReserved1: *mut c_void,
        dwAuthnLevel: DWORD, dwImpLevel: DWORD, pReserved2: *mut c_void, dwCapabilities: DWORD,
        pReserved3: *mut c_void,
    ) -> HRESULT;
}
pub use conutils_h::{AnsiText, Binary, CON_STREAM, CON_STREAM_MODE, CON_WRITE_FUNC, ConInitStdStreams, ConInitStdStreamsAndMode, ConMsgPrintf, ConMsgPuts, ConPrintf, ConPrintfV, ConPuts, ConResMsgPrintf, ConResMsgPrintfEx, ConResPrintf, ConResPrintfEx, ConResPrintfV, ConResPuts, ConResPutsEx, ConSetThreadUILanguage, ConStdStreamsSetCacheCodePage, ConStreamGetOSHandle, ConStreamInit, ConStreamInitEx, ConStreamSetCacheCodePage, ConStreamSetMode, ConStreamSetOSHandle, ConStreamWrite, ConWrite, INVALID_CP, K32LoadStringW, PCON_STREAM, StdErr, StdIn, StdOut, UTF16Text, UTF8Text, WideText, csStdErr, csStdIn, csStdOut};
