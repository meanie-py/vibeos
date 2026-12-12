//! winhttp-rust prelude — the single import surface the translated modules use.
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
pub const AutoLogonPolicy_Always: WinHttpRequestAutoLogonPolicy = WinHttpRequestAutoLogonPolicy_AutoLogonPolicy_Always; // island enum // gen:1fdfa30eaeb9
pub const AutoLogonPolicy_Never: WinHttpRequestAutoLogonPolicy = WinHttpRequestAutoLogonPolicy_AutoLogonPolicy_Never; // island enum // gen:6fbb895b145c
pub const AutoLogonPolicy_OnlyIfBypassProxy: WinHttpRequestAutoLogonPolicy = WinHttpRequestAutoLogonPolicy_AutoLogonPolicy_OnlyIfBypassProxy; // island enum // gen:68fb0506f194
pub const CP_ACP: u32 = 0; // advapi32-sys/src/bindgen_amd64.rs // gen:b2344a3cbdb6
pub const CP_UNIXCP: u32 = 0; // comctl32-rust/src/types_amd64.rs // gen:946d802c8ab6
pub const DISPATCH_METHOD: u32 = 1; // jsproxy-rust/src/prelude.rs // gen:c2c5d5394d80
pub const DISPATCH_PROPERTYGET: u32 = 2; // mmc-rust/src/types_amd64.rs // gen:ccbccc7498dc
pub const DISPATCH_PROPERTYPUT: u32 = 4; // mmc-rust/src/types_amd64.rs // gen:a207f355c8bc
pub const SCHEME_BASIC: auth_scheme = auth_scheme_SCHEME_BASIC; // island enum // gen:05c9e06cea73
pub const SCHEME_DIGEST: auth_scheme = auth_scheme_SCHEME_DIGEST; // island enum // gen:e9bc54ba8aa4
pub const SCHEME_MAX: auth_scheme = auth_scheme_SCHEME_MAX; // island enum // gen:ab6614cf45a0
pub const SCHEME_NEGOTIATE: auth_scheme = auth_scheme_SCHEME_NEGOTIATE; // island enum // gen:dc7c57a1c2b8
pub const SCHEME_NTLM: auth_scheme = auth_scheme_SCHEME_NTLM; // island enum // gen:a206cb29548c
pub const STREAM_SEEK_CUR: DWORD = 1; // comctl32-rust/src/prelude.rs // gen:fb3424458022
pub const STREAM_SEEK_END: DWORD = 2; // ole32-rust/src/consts.rs // gen:a8d972053bc6
pub const STREAM_SEEK_SET: DWORD = 0; // comctl32-rust/src/prelude.rs // gen:7efdff3b6280
pub const TARGET_MAX: auth_target = auth_target_TARGET_MAX; // island enum // gen:dd7ab8c80234
pub const VT_ARRAY: VARTYPE = 0x2000; // activeds-rust/src/prelude.rs // gen:a9097ddff745
pub const VT_BOOL: u16 = 11; // mi-rust/src/sys.rs // gen:4b8e78df36cd
pub const VT_BSTR: VARTYPE = 8; // activeds-rust/src/prelude.rs // gen:5b9db3dfe459
pub const VT_I4: VARTYPE = 3; // ctfmon-rust/src/prelude.rs // gen:319314283630
pub const VT_UI1: VARTYPE = 17; // cabview-rust/src/prelude.rs // gen:8be072612a50
pub const VT_UI4: VARTYPE = 19; // cabview-rust/src/prelude.rs // gen:4447d78cda82
pub const VT_UNKNOWN: u16 = 13; // mf-rust/src/prelude.rs // gen:e39bfb010e19
pub const WinHttpRequestOption_EnableRedirects: WinHttpRequestOption = WinHttpRequestOption_WinHttpRequestOption_EnableRedirects; // island enum // gen:9149332857d1
pub const WinHttpRequestOption_URLCodePage: WinHttpRequestOption = WinHttpRequestOption_WinHttpRequestOption_URLCodePage; // island enum // gen:ae1bab844199
extern "C" {
    pub fn CFDictionaryGetValue(dict: *const c_void, key: *const c_void) -> *const c_void; // kernel32-rust/src/string/nls_subst.rs // gen:62a689561f40
    pub fn CFRelease(cf: *const c_void); // kernel32-rust/src/string/nls_subst.rs // gen:79e0bd84acee
    pub fn CFStringGetCString( str_: *const c_void, buffer: *mut i8, bufferSize: isize, encoding: u32, ) -> u8; // kernel32-rust/src/string/nls_subst.rs // gen:a0aad00f33ee
    pub fn __wine_dbg_get_channel_flags(channel: *mut __wine_debug_channel) -> ::core::ffi::c_uchar; // winegdi-rust/src/types_i386.rs // gen:87d449b869a7
    pub fn __wine_register_resources(module: HMODULE) -> HRESULT; // ddraw-rust/src/types_i386.rs // gen:dc8ad721bc93
    pub fn __wine_unregister_resources(module: HMODULE) -> HRESULT; // ddraw-rust/src/types_i386.rs // gen:b6b85bb09cf2
    pub fn ros_dbg_log( cls: ::core::ffi::c_uint, ch: *mut __wine_debug_channel, file: *const ::core::ffi::c_char, func: *const ::core::ffi::c_char, line: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ... ) -> ::core::ffi::c_int; // winegdi-rust/src/types_i386.rs // gen:3291f684b033
    pub static IID_IStream: GUID; // aclui-rust/src/types_amd64.rs // gen:fa5c22881679
}
extern "system" {
    pub fn AcquireCredentialsHandleW( pszPrincipal: *mut SEC_WCHAR, pszPackage: *mut SEC_WCHAR, fCredentialsUse: ULONG, pvLogonID: PLUID, pAuthData: PVOID, pGetKeyFn: SEC_GET_KEY_FN, pvGetKeyArgument: PVOID, phCredential: PCredHandle, ptsExpiry: PTimeStamp, ) -> SECURITY_STATUS; // msv1_0-rust/src/types_i386.rs // gen:562203feb055
    pub fn CertDuplicateCertificateContext(pCertContext: PCCERT_CONTEXT) -> PCCERT_CONTEXT; // certmgr-rust/src/types_i386.rs // gen:d94e1bef0026
    pub fn CertFreeCertificateChain(pChainContext: PCCERT_CHAIN_CONTEXT); // certmgr-rust/src/types_i386.rs // gen:9894dea18408
    pub fn CertFreeCertificateContext(pCertContext: PCCERT_CONTEXT) -> BOOL; // certmgr-rust/src/types_i386.rs // gen:887c8174b71f
    pub fn CertGetCertificateChain( hChainEngine: HCERTCHAINENGINE, pCertContext: PCCERT_CONTEXT, pTime: LPFILETIME, hAdditionalStore: *mut ::core::ffi::c_void, pChainPara: PCERT_CHAIN_PARA, dwFlags: DWORD, pvReserved: LPVOID, ppChainContext: *mut PCCERT_CHAIN_CONTEXT, ) -> BOOL; // certmgr-rust/src/types_i386.rs // gen:6d1657a41da8
    pub fn CertNameToStrW( dwCertEncodingType: DWORD, pName: PCERT_NAME_BLOB, dwStrType: DWORD, psz: LPWSTR, csz: DWORD, ) -> DWORD; // certmgr-rust/src/types_i386.rs // gen:65b852c935d8
    pub fn CertVerifyCertificateChainPolicy( pszPolicyOID: LPCSTR, pChainContext: PCCERT_CHAIN_CONTEXT, pPolicyPara: PCERT_CHAIN_POLICY_PARA, pPolicyStatus: PCERT_CHAIN_POLICY_STATUS, ) -> BOOL; // certmgr-rust/src/types_i386.rs // gen:841da8252424
    pub fn CloseHandle(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:4a43278b42fd
    pub fn CreateEventW( arg1: LPSECURITY_ATTRIBUTES, bManualReset: BOOL, bInitialState: BOOL, lpName: LPCWSTR, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:f162982b6326
    pub fn CreateThread( arg1: LPSECURITY_ATTRIBUTES, arg2: DWORD, arg3: LPTHREAD_START_ROUTINE, arg4: PVOID, arg5: DWORD, arg6: PDWORD, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:29214eec4ab3
    pub fn CryptFindOIDInfo( dwKeyType: DWORD, pvKey: *mut ::core::ffi::c_void, dwGroupId: DWORD, ) -> PCCRYPT_OID_INFO; // certmgr-rust/src/types_i386.rs // gen:adedae01dc2f
    pub fn DecryptMessage( phContext: PCtxtHandle, pMessage: PSecBufferDesc, MessageSeqNo: ULONG, pfQOP: PULONG, ) -> SECURITY_STATUS; // msv1_0-rust/src/types_i386.rs // gen:40e8bd2723b8
    pub fn DeleteCriticalSection(arg1: PCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:7893eb6ab4e4
    pub fn DeleteSecurityContext(phContext: PCtxtHandle) -> SECURITY_STATUS; // msv1_0-rust/src/types_i386.rs // gen:e385964f060b
    pub fn DisableThreadLibraryCalls(arg1: HMODULE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:111127023c7f
    pub fn DispGetParam( arg1: *mut DISPPARAMS, arg2: UINT, arg3: ::core::ffi::c_ushort, arg4: *mut VARIANT, arg5: *mut UINT, ) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:209f4348ad3a
    pub fn DispatchMessageW(arg1: *const MSG) -> LRESULT; // aclui-rust/src/types_i386.rs // gen:a39094df6b0b
    pub fn EncryptMessage( phContext: PCtxtHandle, fQOP: ULONG, pMessage: PSecBufferDesc, MessageSeqNo: ULONG, ) -> SECURITY_STATUS; // msv1_0-rust/src/types_i386.rs // gen:a789b474b127
    pub fn EnterCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:b4d73724c7aa
    pub fn FreeAddrInfoW(pAddrInfo: PADDRINFOW); // tracert-rust/src/types_i386.rs // gen:f231ec016472
    pub fn FreeContextBuffer(pv: PVOID) -> SECURITY_STATUS; // msv1_0-rust/src/types_i386.rs // gen:adf989cd622c
    pub fn FreeCredentialsHandle(phCredential: PCredHandle) -> SECURITY_STATUS; // msv1_0-rust/src/types_i386.rs // gen:e0a4b0723a1d
    pub fn FreeLibrary(arg1: HMODULE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:fcc80d36382e
    pub fn FreeLibraryAndExitThread(arg1: HMODULE, arg2: DWORD) -> !; // aclui-rust/src/types_i386.rs // gen:ee650b60881b
    pub fn GetAddrInfoW( pNodeName: PCWSTR, pServiceName: PCWSTR, pHints: *const ADDRINFOW, ppResult: *mut PADDRINFOW, ) -> INT; // tracert-rust/src/types_i386.rs // gen:5b2b7effc43d
    pub fn GetComputerNameExA(arg1: COMPUTER_NAME_FORMAT, arg2: LPSTR, arg3: LPDWORD) -> BOOL; // aclui-rust/src/types_i386.rs // gen:981044316133
    pub fn GetExitCodeThread(arg1: HANDLE, arg2: PDWORD) -> BOOL; // aclui-rust/src/types_i386.rs // gen:d154c6afd001
    pub fn GetLastError() -> DWORD; // aclui-rust/src/types_i386.rs // gen:50e246193424
    pub fn GetModuleHandleExW(arg1: DWORD, arg2: LPCWSTR, arg3: *mut HMODULE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:e24f313d56d9
    pub fn GetSystemTime(lpSystemTime: LPSYSTEMTIME); // aclui-rust/src/types_i386.rs // gen:7b797389209a
    pub fn GetTickCount64() -> ULONGLONG; // shell32-rust/src/island_i386.rs // gen:782015570092
    pub fn GlobalAlloc(arg1: UINT, arg2: SIZE_T) -> HGLOBAL; // aclui-rust/src/types_i386.rs // gen:11e043ac3ce1
    pub fn GlobalFree(arg1: HGLOBAL) -> HGLOBAL; // aclui-rust/src/types_i386.rs // gen:02a360224daf
    pub fn InitOnceExecuteOnce( InitOnce: PINIT_ONCE, InitFn: PINIT_ONCE_FN, Parameter: PVOID, Context: *mut LPVOID, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:83c0e9b23bf1
    pub fn InitializeCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:4cc9a88dd118
    pub fn InitializeSecurityContextW( phCredential: PCredHandle, phContext: PCtxtHandle, pszTargetName: *mut SEC_WCHAR, fContextReq: ULONG, Reserved1: ULONG, TargetDataRep: ULONG, pInput: PSecBufferDesc, Reserved2: ULONG, phNewContext: PCtxtHandle, pOutput: PSecBufferDesc, pfContextAttr: *mut ULONG, ptsExpiry: PTimeStamp, ) -> SECURITY_STATUS; // msv1_0-rust/src/types_i386.rs // gen:0ac011e2f7e1
    pub fn InternetDeInitializeAutoProxyDll(mime: LPSTR, reserved: DWORD) -> BOOL; // jsproxy-rust/src/jsproxy/main.rs // gen:6ef24afca14c
    pub fn InternetGetProxyInfo(url: LPCSTR, len_url: DWORD, hostname: LPCSTR, len_hostname: DWORD, proxy: *mut LPSTR, len_proxy: LPDWORD,) -> BOOL; // jsproxy-rust/src/jsproxy/main.rs // gen:aa55dc040fa3
    pub fn InternetInitializeAutoProxyDll(dwVersion: DWORD, lpszDownloadedTempFile: LPSTR, lpszMime: LPSTR, lpAutoProxyCallbacks: *mut c_void, lpAutoProxyScriptBuffer: *mut c_void) -> BOOL; // shell32-rust/src/island_i386.rs // gen:f1ffde51c9ad
    pub fn LeaveCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:d32c25758174
    pub fn LoadRegTypeLib( arg1: *const GUID, arg2: WORD, arg3: WORD, arg4: LCID, arg5: *mut *mut ITypeLib, ) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:ebb4b88a684c
    pub fn LocalAlloc(arg1: UINT, arg2: SIZE_T) -> HLOCAL; // aclui-rust/src/types_i386.rs // gen:68642d9620a9
    pub fn MsgWaitForMultipleObjects( nCount: DWORD, pHandles: *const HANDLE, fWaitAll: BOOL, dwMilliseconds: DWORD, dwWakeMask: DWORD, ) -> DWORD; // aclui-rust/src/types_i386.rs // gen:a80b34e695dd
    pub fn MultiByteToWideChar( arg1: UINT, arg2: DWORD, arg3: LPCSTR, arg4: ::core::ffi::c_int, arg5: LPWSTR, arg6: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:364345b52ec2
    pub fn PeekMessageW(arg1: LPMSG, arg2: HWND, arg3: UINT, arg4: UINT, arg5: UINT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:8662c61ca102
    pub fn QueryContextAttributesW( phContext: PCtxtHandle, ulAttribute: ULONG, pBuffer: *mut ::core::ffi::c_void, ) -> SECURITY_STATUS; // msv1_0-rust/src/types_i386.rs // gen:81635ef77f57
    pub fn QuerySecurityPackageInfoW( pszPackageName: *mut SEC_WCHAR, ppPackageInfo: *mut PSecPkgInfoW, ) -> SECURITY_STATUS; // msv1_0-rust/src/types_i386.rs // gen:7a544aa68d68
    pub fn RegCloseKey(hKey: HKEY) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:d83c13224bef
    pub fn RegCreateKeyExW( hKey: HKEY, lpSubKey: LPCWSTR, Reserved: DWORD, lpClass: LPWSTR, dwOptions: DWORD, samDesired: REGSAM, lpSecurityAttributes: LPSECURITY_ATTRIBUTES, phkResult: PHKEY, lpdwDisposition: PDWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:987a8cb30309
    pub fn RegOpenKeyExW( arg1: HKEY, arg2: LPCWSTR, arg3: DWORD, arg4: REGSAM, arg5: PHKEY, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:a5045db5aff0
    pub fn RegQueryValueExW( hKey: HKEY, lpValueName: LPCWSTR, lpReserved: LPDWORD, lpType: LPDWORD, lpData: LPBYTE, lpcbData: LPDWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:cef016468a4f
    pub fn RegSetValueExW( hKey: HKEY, lpValueName: LPCWSTR, Reserved: DWORD, dwType: DWORD, lpData: *const BYTE, cbData: DWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:0e225f333c0f
    pub fn SafeArrayAccessData( arg1: *mut SAFEARRAY, arg2: *mut *mut ::core::ffi::c_void, ) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:a317d39637f0
    pub fn SafeArrayCreateVector(arg1: ::core::ffi::c_ushort, arg2: LONG, arg3: ULONG) -> *mut SAFEARRAY; // msctf-rust/src/types_i386.rs // gen:f479b416d4f8
    pub fn SafeArrayDestroy(arg1: *mut SAFEARRAY) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:4de9b7305497
    pub fn SafeArrayGetUBound(arg1: *mut SAFEARRAY, arg2: UINT, arg3: *mut LONG) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:db5b48036143
    pub fn SafeArrayUnaccessData(arg1: *mut SAFEARRAY) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:ba1bb9061edb
    pub fn SetEvent(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:198f85e2baee
    pub fn SetLastError(arg1: DWORD); // aclui-rust/src/types_i386.rs // gen:08f4ac87288b
    pub fn Sleep(arg1: DWORD); // aclui-rust/src/types_i386.rs // gen:7db6e72c3950
    pub fn SysAllocStringLen(arg1: *const OLECHAR, ui: UINT) -> BSTR; // msctf-rust/src/types_i386.rs // gen:7656d3e73f6d
    pub fn SysFreeString(arg1: BSTR); // msctf-rust/src/types_i386.rs // gen:08ee99caa9e6
    pub fn TranslateMessage(arg1: *const MSG) -> BOOL; // aclui-rust/src/types_i386.rs // gen:66dd7ed322c3
    pub fn VariantChangeType( arg1: *mut VARIANTARG, arg2: *const VARIANTARG, arg3: USHORT, arg4: ::core::ffi::c_ushort, ) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:2b9e75060127
    pub fn VariantClear(arg1: *mut VARIANT) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:8c6dc22b6e59
    pub fn VariantCopyInd(arg1: *mut VARIANT, arg2: *const VARIANTARG) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:f8a0096d5002
    pub fn VariantInit(arg1: *mut VARIANT); // msctf-rust/src/types_i386.rs // gen:fca98c79a4f1
    pub fn WSACleanup() -> ::core::ffi::c_int; // netshell-rust/src/types_i386.rs // gen:c37ff922d75d
    pub fn WSAGetLastError() -> ::core::ffi::c_int; // netshell-rust/src/types_i386.rs // gen:4736618eefd8
    pub fn WSAStartup(wVersionRequired: WORD, lpWSAData: LPWSADATA) -> ::core::ffi::c_int; // netshell-rust/src/types_i386.rs // gen:2bc062edf0e3
    pub fn WaitForMultipleObjects( nCount: DWORD, lpHandles: *const HANDLE, bWaitAll: BOOL, dwMilliseconds: DWORD, ) -> DWORD; // aclui-rust/src/types_i386.rs // gen:3fdba2409d32
    pub fn WaitForSingleObject(hHandle: HANDLE, dwMilliseconds: DWORD) -> DWORD; // aclui-rust/src/types_i386.rs // gen:0d4f240a125e
    pub fn WideCharToMultiByte( arg1: UINT, arg2: DWORD, arg3: LPCWSTR, arg4: ::core::ffi::c_int, arg5: LPSTR, arg6: ::core::ffi::c_int, arg7: LPCSTR, arg8: LPBOOL, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:0e129f7cfff2
    pub fn closesocket(s: SOCKET) -> ::core::ffi::c_int; // netshell-rust/src/types_i386.rs // gen:8be542d496f1
    pub fn freeaddrinfo(pAddrInfo: PADDRINFOA); // tracert-rust/src/types_i386.rs // gen:4c03e013ca81
    pub fn getaddrinfo( pNodeName: PCSTR, pServiceName: PCSTR, pHints: *const ADDRINFOA, ppResult: *mut PADDRINFOA, ) -> INT; // tracert-rust/src/types_i386.rs // gen:a43e25191d6a
    pub fn getnameinfo( pSockaddr: *const SOCKADDR, SockaddrLength: ::core::ffi::c_int, pNodeBuffer: PCHAR, NodeBufferSize: DWORD, pServiceBuffer: PCHAR, ServiceBufferSize: DWORD, Flags: INT, ) -> INT; // tracert-rust/src/types_i386.rs // gen:8c79f472be21
    pub fn getsockname( s: SOCKET, name: *mut sockaddr, namelen: *mut ::core::ffi::c_int, ) -> ::core::ffi::c_int; // netshell-rust/src/types_i386.rs // gen:772c379dc775
    pub fn htons(arg1: ::core::ffi::c_ushort) -> u_short; // netshell-rust/src/types_i386.rs // gen:5c904aa6f248
    pub fn inet_ntop(Family: i32, pAddr: *const core::ffi::c_void, pStringBuf: PSTR, StringBufSize: usize,) -> PCSTR; // ws2_32-rust/src/src/addrconv.rs // gen:bbd0688cf647
    pub fn ioctlsocket( s: SOCKET, cmd: ::core::ffi::c_long, argp: *mut u_long, ) -> ::core::ffi::c_int; // netshell-rust/src/types_i386.rs // gen:22dc45f1d5ee
    pub fn recv( s: SOCKET, buf: *mut ::core::ffi::c_char, len: ::core::ffi::c_int, flags: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // netshell-rust/src/types_i386.rs // gen:854b4fc62ac0
    pub fn select( nfds: ::core::ffi::c_int, arg1: *mut fd_set, arg2: *mut fd_set, arg3: *mut fd_set, arg4: *const timeval, ) -> ::core::ffi::c_int; // netshell-rust/src/types_i386.rs // gen:488e6cc80544
    pub fn send( s: SOCKET, buf: *const ::core::ffi::c_char, len: ::core::ffi::c_int, flags: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // netshell-rust/src/types_i386.rs // gen:07d033104839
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
// escape_flags: c2rust, request.c
pub type escape_flags = ::core::ffi::c_uint;
// type_id: c2rust, request.c
pub type type_id = ::core::ffi::c_uint;
// ==== end port local types ====

// ==== port externs: C functions declared outside the island -- c2rust signature, clang calling convention (generated -- `rustconv port resolve`) ====
extern "C" {
    pub fn _strnicmp(
        _Str1: *const ::core::ffi::c_char,
        _Str2: *const ::core::ffi::c_char,
        _MaxCount: size_t,
    ) -> ::core::ffi::c_int; // session.c
    pub fn _swprintf(_Dest: *mut wchar_t, _Format: *const wchar_t, ...) -> ::core::ffi::c_int; // request.c
    pub fn getenv(_VarName: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char; // session.c
    pub fn strcat(
        _Dest: *mut ::core::ffi::c_char,
        _Source: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char; // session.c
    pub fn strchr(
        _Str: *const ::core::ffi::c_char,
        _Val: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char; // request.c
    pub fn strcpy(
        _Dest: *mut ::core::ffi::c_char,
        _Source: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char; // request.c
    pub fn strlen(_Str: *const ::core::ffi::c_char) -> size_t; // request.c
    pub fn strncmp(
        _Str1: *const ::core::ffi::c_char,
        _Str2: *const ::core::ffi::c_char,
        _MaxCount: size_t,
    ) -> ::core::ffi::c_int; // session.c
}
pub use crate::prelude::_swprintf as sprintfW; // sdk alias
// ==== end port externs ====

// ==== port resolve: wine debug channels (generated) ====
#[repr(C)]
pub struct __wine_debug_channel { // wine/debug.h
    pub flags: ::core::ffi::c_uchar,
    pub name: [::core::ffi::c_char; 15],
}
pub static mut __wine_dbch_winhttp: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x77\x69\x6e\x68\x74\x74\x70\x00\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch___default: *mut __wine_debug_channel =
    unsafe { &raw mut __wine_dbch_winhttp };
// ==== end wine debug channels ====

// ==== winhttp hand-transcribed constants & types (not in the island; values from the Windows SDK headers) ====
// HRESULT / COM status (winerror.h, objbase.h); same values the sibling preludes carry.
pub const S_OK: HRESULT = ((0) as HRESULT);
pub const S_FALSE: HRESULT = ((1) as HRESULT);
pub const E_NOINTERFACE: HRESULT = ((0x80004002u32) as HRESULT);
pub const E_OUTOFMEMORY: HRESULT = ((0x8007000Eu32) as HRESULT);
pub const CLASS_E_NOAGGREGATION: HRESULT = 0x80040110u32 as HRESULT;
pub const CLASS_E_CLASSNOTAVAILABLE: HRESULT = ((0x80040111u32) as HRESULT);
pub const CERT_E_CN_NO_MATCH: HRESULT = ((0x800B010Fu32) as HRESULT);
// SSPI status codes (winerror.h SEC_E_*/SEC_I_*).
pub const SEC_E_OK: SECURITY_STATUS = 0x0000_0000u32 as i32;
pub const SEC_E_INCOMPLETE_MESSAGE: SECURITY_STATUS = 0x8009_0318u32 as i32;
pub const SEC_I_CONTINUE_NEEDED: SECURITY_STATUS = 0x0009_0312;
pub const SEC_I_CONTEXT_EXPIRED: SECURITY_STATUS = 0x0009_0317;
pub const SEC_WINNT_AUTH_IDENTITY_UNICODE: u32 = 2;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct _SEC_WINNT_AUTH_IDENTITY_W {
    pub User: *mut u16,
    pub UserLength: ULONG,
    pub Domain: *mut u16,
    pub DomainLength: ULONG,
    pub Password: *mut u16,
    pub PasswordLength: ULONG,
    pub Flags: ULONG,
}
pub type SEC_WINNT_AUTH_IDENTITY_W = _SEC_WINNT_AUTH_IDENTITY_W;
// wincrypt.h `#define CERT_CHAIN_POLICY_SSL ((LPCSTR)4)`: a resource-style integer pointer.
pub const CERT_CHAIN_POLICY_SSL: LPCSTR = 4usize as LPCSTR;
// winnls.h / winsock2.h / winbase.h
pub const CP_UTF8: u32 = 65001;
pub const FIONBIO: c_long = 0x8004_667Eu32 as c_long;
pub const INIT_ONCE_STATIC_INIT: INIT_ONCE = unsafe { core::mem::zeroed() };
// wine/debug.h `enum __wine_debug_class` (sdk/include/wine/debug.h): FIXME=0 ERR=1 WARN=2 TRACE=3.
pub type __wine_debug_class = c_uint;
pub const __WINE_DBCL_FIXME: __wine_debug_class = 0;
pub const __WINE_DBCL_ERR: __wine_debug_class = 1;
pub const __WINE_DBCL_WARN: __wine_debug_class = 2;
pub const __WINE_DBCL_TRACE: __wine_debug_class = 3;
// winhttp.h / the translated `enum auth_target` and `enum auth_scheme` (island consts, re-named).
pub const TARGET_SERVER: auth_target = auth_target_TARGET_SERVER;
pub const TARGET_PROXY: auth_target = auth_target_TARGET_PROXY;
pub const SCHEME_INVALID: auth_scheme = auth_scheme_SCHEME_INVALID;
extern "C" {
    // string.h memchr (C runtime; resolved by the cohab link, like memcpy above).
    pub fn memchr(s: *const c_void, c: c_int, n: usize) -> *mut c_void;
}
// ==== end winhttp hand-transcribed ====

// ==== port resolve: cross-TU definitions (generated) ====
pub use crate::winhttp::url::WinHttpCrackUrl;
pub use crate::winhttp::request::WinHttpQueryHeaders;
pub use crate::winhttp::request::WinHttpReadData;
pub use crate::winhttp::request::WinHttpReceiveResponse;
pub use crate::winhttp::request::WinHttpSendRequest;
pub use crate::winhttp::request::destroy_authinfo;
pub use crate::winhttp::request::process_header;
// ==== end cross-TU definitions ====

// ==== winhttp hand-translated: wine unicode.h / winhttp_private.h helpers ====
pub use core::ffi::c_ulong;
extern "system" {
    pub fn GetProcessHeap() -> HANDLE;
    pub fn HeapReAlloc(hHeap: HANDLE, dwFlags: DWORD, lpMem: LPVOID, dwBytes: SIZE_T) -> LPVOID;
}
pub const HEAP_ZERO_MEMORY: DWORD = 0x8;
// Each body is the C header text, translated. Wide CRT calls are declared extern (the C
// runtime resolves them at link); nothing here is an out-of-line stand-in for a debug macro.
extern "C" {
    pub fn wcscpy(dst: *mut WCHAR, src: *const WCHAR) -> *mut WCHAR;
    pub fn wcscat(dst: *mut WCHAR, src: *const WCHAR) -> *mut WCHAR;
    pub fn wcscmp(a: *const WCHAR, b: *const WCHAR) -> c_int;
    pub fn wcsncmp(a: *const WCHAR, b: *const WCHAR, n: usize) -> c_int;
    pub fn wcsncpy(dst: *mut WCHAR, src: *const WCHAR, n: usize) -> *mut WCHAR;
    pub fn _wcsicmp(a: *const WCHAR, b: *const WCHAR) -> c_int;
    pub fn _wcsnicmp(a: *const WCHAR, b: *const WCHAR, n: usize) -> c_int;
    pub fn wcschr(s: *const WCHAR, c: WCHAR) -> *mut WCHAR;
    pub fn wcsrchr(s: *const WCHAR, c: WCHAR) -> *mut WCHAR;
    pub fn wcsstr(hay: *const WCHAR, needle: *const WCHAR) -> *mut WCHAR;
    pub fn wcsspn(s: *const WCHAR, accept: *const WCHAR) -> usize;
    pub fn wcspbrk(s: *const WCHAR, accept: *const WCHAR) -> *mut WCHAR;
    pub fn wcstol(s: *const WCHAR, endptr: *mut *mut WCHAR, base: c_int) -> c_long;
    pub fn wcstoul(s: *const WCHAR, endptr: *mut *mut WCHAR, base: c_int) -> c_ulong;
    pub fn _wtoi(s: *const WCHAR) -> c_int;
    pub fn _wtol(s: *const WCHAR) -> c_long;
    pub fn towupper(c: WCHAR) -> WCHAR;
}

// wine/unicode.h: `#define strcpyW(d,s) wcscpy((d),(s))` and friends.
#[inline] pub unsafe fn strcpyW(d: *mut WCHAR, s: *const WCHAR) -> *mut WCHAR { wcscpy(d, s) }
#[inline] pub unsafe fn strcatW(d: *mut WCHAR, s: *const WCHAR) -> *mut WCHAR { wcscat(d, s) }
#[inline] pub unsafe fn strcmpW(s1: *const WCHAR, s2: *const WCHAR) -> c_int { wcscmp(s1, s2) }
#[inline] pub unsafe fn strcmpiW(s1: *const WCHAR, s2: *const WCHAR) -> c_int { _wcsicmp(s1, s2) }
#[inline] pub unsafe fn strncmpW(s1: *const WCHAR, s2: *const WCHAR, n: usize) -> c_int { wcsncmp(s1, s2, n) }
#[inline] pub unsafe fn strncmpiW(s1: *const WCHAR, s2: *const WCHAR, n: usize) -> c_int { _wcsnicmp(s1, s2, n) }
#[inline] pub unsafe fn strchrW(s: *const WCHAR, c: WCHAR) -> *mut WCHAR { wcschr(s, c) }
#[inline] pub unsafe fn strrchrW(s: *const WCHAR, c: WCHAR) -> *mut WCHAR { wcsrchr(s, c) }
#[inline] pub unsafe fn strstrW(h: *const WCHAR, n: *const WCHAR) -> *mut WCHAR { wcsstr(h, n) }
#[inline] pub unsafe fn strtolW(s: *const WCHAR, e: *mut *mut WCHAR, base: c_int) -> c_long { wcstol(s, e, base) }
#[inline] pub unsafe fn atoiW(s: *const WCHAR) -> c_int { _wtoi(s) }
#[inline] pub unsafe fn toupperW(n: WCHAR) -> WCHAR { towupper(n) }
#[inline] pub unsafe fn isdigitW(n: WCHAR) -> c_int { iswdigit(n) }
#[inline] pub unsafe fn isxdigitW(n: WCHAR) -> c_int { iswxdigit(n) }
#[inline] pub unsafe fn isalphaW(n: WCHAR) -> c_int { iswalpha(n) }

// wine/unicode.h: memchrW -- the C static inline, a plain forward scan of WCHARs.
#[inline]
pub unsafe fn memchrW(ptr: *const WCHAR, ch: WCHAR, n: usize) -> *mut WCHAR {
    let end = ptr.add(n);
    let mut p = ptr;
    while p < end {
        if *p == ch {
            return p as *mut WCHAR;
        }
        p = p.add(1);
    }
    core::ptr::null_mut()
}

// winhttp_private.h: heap_realloc_zero -- HeapReAlloc with HEAP_ZERO_MEMORY.
#[inline]
pub unsafe fn heap_realloc_zero(mem: LPVOID, size: SIZE_T) -> LPVOID {
    HeapReAlloc(GetProcessHeap(), HEAP_ZERO_MEMORY, mem, size)
}

// winhttp_private.h: strdupW -- NULL in, NULL out; otherwise a heap copy.
#[inline]
pub unsafe fn strdupW(src: *const WCHAR) -> *mut WCHAR {
    if src.is_null() {
        return core::ptr::null_mut();
    }
    let dst = heap_alloc((strlenW(src) + 1) * core::mem::size_of::<WCHAR>()) as *mut WCHAR;
    if !dst.is_null() {
        wcscpy(dst, src);
    }
    dst
}

// winhttp_private.h: strdupAW -- ANSI (CP_ACP) to a fresh WCHAR copy.
#[inline]
pub unsafe fn strdupAW(src: *const c_char) -> *mut WCHAR {
    let mut dst: *mut WCHAR = core::ptr::null_mut();
    if !src.is_null() {
        let len = MultiByteToWideChar(CP_ACP, 0, src, -1, core::ptr::null_mut(), 0) as DWORD;
        dst = heap_alloc(len as usize * core::mem::size_of::<WCHAR>()) as *mut WCHAR;
        if !dst.is_null() {
            MultiByteToWideChar(CP_ACP, 0, src, -1, dst, len as c_int);
        }
    }
    dst
}

// winhttp_private.h: strdupWA -- WCHAR to a fresh ANSI (CP_ACP) copy.
#[inline]
pub unsafe fn strdupWA(src: *const WCHAR) -> *mut c_char {
    let mut dst: *mut c_char = core::ptr::null_mut();
    if !src.is_null() {
        let len = WideCharToMultiByte(CP_ACP, 0, src, -1, core::ptr::null_mut(), 0, core::ptr::null(), core::ptr::null_mut());
        dst = heap_alloc(len as usize) as *mut c_char;
        if !dst.is_null() {
            WideCharToMultiByte(CP_ACP, 0, src, -1, dst, len, core::ptr::null(), core::ptr::null_mut());
        }
    }
    dst
}

// winhttp_private.h: strdupWA_sized -- `size` WCHARs, NUL-terminated in the ANSI copy.
#[inline]
pub unsafe fn strdupWA_sized(src: *const WCHAR, size: DWORD) -> *mut c_char {
    let mut dst: *mut c_char = core::ptr::null_mut();
    if !src.is_null() {
        let len = WideCharToMultiByte(CP_ACP, 0, src, size as c_int, core::ptr::null_mut(), 0, core::ptr::null(), core::ptr::null_mut()) + 1;
        dst = heap_alloc(len as usize) as *mut c_char;
        if !dst.is_null() {
            WideCharToMultiByte(CP_ACP, 0, src, len, dst, size as c_int, core::ptr::null(), core::ptr::null_mut());
            *dst.add((len - 1) as usize) = 0;
        }
    }
    dst
}

// winhttp.h / winbase.h / winerror.h / winreg.h / winnls.h / oleauto.h / guiddef.h constants.
pub const E_NOTIMPL: HRESULT = 0x8000_4001u32 as HRESULT;
pub const E_INVALIDARG: HRESULT = 0x8007_0057u32 as HRESULT;
pub const DISP_E_UNKNOWNINTERFACE: HRESULT = 0x8002_0001u32 as HRESULT;
pub const HKEY_CURRENT_USER: HKEY = 0x8000_0001u32 as i32 as isize as HKEY;
pub const HKEY_LOCAL_MACHINE: HKEY = 0x8000_0002u32 as i32 as isize as HKEY;
pub const VARIANT_TRUE: VARIANT_BOOL = -1;
pub const VARIANT_FALSE: VARIANT_BOOL = 0;
// MAKELCID(LANG_SYSTEM_DEFAULT, SORT_DEFAULT): LANG_SYSTEM_DEFAULT = 0x0800, SORT_DEFAULT = 0.
pub const LOCALE_SYSTEM_DEFAULT: u32 = 0x0800;
pub const IID_NULL: IID = IID { Data1: 0, Data2: 0, Data3: 0, Data4: [0; 8] };
pub type REFIID = *const IID;
pub type REFCLSID = *const CLSID;

// sdk/include/psdk/sspi.h: SecInvalidateHandle / SecIsValidHandle (-1 in both halves).
#[inline]
pub unsafe fn SecInvalidateHandle(x: PSecHandle) {
    (*x).dwLower = usize::MAX as ULONG_PTR;
    (*x).dwUpper = usize::MAX as ULONG_PTR;
}
#[inline]
pub unsafe fn SecIsValidHandle(x: PSecHandle) -> bool {
    (*x).dwLower != usize::MAX as ULONG_PTR && (*x).dwUpper != usize::MAX as ULONG_PTR
}

// Wine's `#define max(a,b)` from the CRT header, as a macro (no out-of-line barrier).
#[inline] pub fn max<T: PartialOrd>(a: T, b: T) -> T { if a > b { a } else { b } }

// ==== COM call wrappers: the widl/wine COBJMACROS shapes, through the vtbl slot ====
// `*(*This).lpVtbl` is the island's vtbl; the fn-pointer type carries the per-arch ABI.
#[inline] pub unsafe fn IUnknown_QueryInterface(This: *mut IUnknown, riid: *const IID, ppvObject: *mut *mut c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) }
#[inline] pub unsafe fn IUnknown_Release(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) }
#[inline] pub unsafe fn IClassFactory_QueryInterface(This: *mut IClassFactory, riid: *const IID, ppvObject: *mut *mut c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) }
#[inline] pub unsafe fn IClassFactory_AddRef(This: *mut IClassFactory) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) }
#[inline] pub unsafe fn IStream_AddRef(This: *mut IStream) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) }
#[inline] pub unsafe fn ITypeInfo_AddRef(This: *mut ITypeInfo) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) }
#[inline] pub unsafe fn ITypeInfo_Release(This: *mut ITypeInfo) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) }
#[inline] pub unsafe fn ITypeInfo_GetIDsOfNames(This: *mut ITypeInfo, rgszNames: *mut LPOLESTR, cNames: UINT, pMemId: *mut MEMBERID) -> HRESULT { ((*(*This).lpVtbl).GetIDsOfNames.unwrap_unchecked())(This, rgszNames, cNames, pMemId) }
#[inline] pub unsafe fn ITypeInfo_Invoke(This: *mut ITypeInfo, pvInstance: PVOID, memid: MEMBERID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).Invoke.unwrap_unchecked())(This, pvInstance, memid, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr) }
#[inline] pub unsafe fn ITypeLib_Release(This: *mut ITypeLib) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) }
#[inline] pub unsafe fn ITypeLib_GetTypeInfoOfGuid(This: *mut ITypeLib, guid: *const GUID, ppTinfo: *mut *mut ITypeInfo) -> HRESULT { ((*(*This).lpVtbl).GetTypeInfoOfGuid.unwrap_unchecked())(This, guid, ppTinfo) }
#[inline] pub unsafe fn IWinHttpRequest_AddRef(This: *mut IWinHttpRequest) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) }
#[inline] pub unsafe fn IWinHttpRequest_get_Option(This: *mut IWinHttpRequest, option: WinHttpRequestOption, value: *mut VARIANT) -> HRESULT { ((*(*This).lpVtbl).get_Option.unwrap_unchecked())(This, option, value) }
#[inline] pub unsafe fn IWinHttpRequest_put_Option(This: *mut IWinHttpRequest, option: WinHttpRequestOption, value: VARIANT) -> HRESULT { ((*(*This).lpVtbl).put_Option.unwrap_unchecked())(This, option, value) }

// oleauto.h VARIANT accessors: the C macros `V_VT(p)` etc. read the union member directly.
#[inline] pub unsafe fn V_VT(v: *const VARIANT) -> VARTYPE { (*v).n1.n2.vt }

// ==== winhttp hand-translated, part 2: wininet/winsock/ole/ctype items the C uses ====
extern "system" {
    pub fn connect(s: SOCKET, name: *const sockaddr, namelen: c_int) -> c_int;
}
// oleauto.h: IsEqualIID is IsEqualGUID, a 16-byte compare (C: `#define IsEqualIID(a,b) IsEqualGUID(a,b)`).
#[inline]
pub unsafe fn IsEqualIID(a: *const IID, b: *const IID) -> bool {
    memcmp(a as *const c_void, b as *const c_void, core::mem::size_of::<IID>()) == 0
}
// oleauto.h VARIANT accessors (the C macros read the union member directly).
#[inline] pub unsafe fn V_UI4(v: *const VARIANT) -> ULONG { (*v).n1.n2.n3.ulVal }
#[inline] pub unsafe fn V_I4(v: *const VARIANT) -> LONG { (*v).n1.n2.n3.lVal }
#[inline] pub unsafe fn V_BSTR(v: *const VARIANT) -> BSTR { (*v).n1.n2.n3.bstrVal }
#[inline] pub unsafe fn V_BOOL(v: *const VARIANT) -> VARIANT_BOOL { (*v).n1.n2.n3.boolVal }
#[inline] pub unsafe fn V_ARRAY(v: *const VARIANT) -> *mut SAFEARRAY { (*v).n1.n2.n3.parray }
#[inline] pub unsafe fn V_UNKNOWN(v: *const VARIANT) -> *mut IUnknown { (*v).n1.n2.n3.punkVal }

// Lvalue forms of the oleauto.h V_* macros (`*V_VT(p) = ...`): pointers to the union member.
#[inline] pub unsafe fn V_VT_mut(v: *mut VARIANT) -> *mut VARTYPE { &raw mut (*v).n1.n2.vt }
#[inline] pub unsafe fn V_I4_mut(v: *mut VARIANT) -> *mut LONG { &raw mut (*v).n1.n2.n3.lVal }
#[inline] pub unsafe fn V_ARRAY_mut(v: *mut VARIANT) -> *mut *mut SAFEARRAY { &raw mut (*v).n1.n2.n3.parray }
#[inline] pub unsafe fn V_UNKNOWN_mut(v: *mut VARIANT) -> *mut *mut IUnknown { &raw mut (*v).n1.n2.n3.punkVal }
