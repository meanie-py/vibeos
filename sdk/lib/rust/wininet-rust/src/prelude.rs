//! wininet-rust prelude — the single import surface the translated modules use.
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

// ================= wininet hand additions (not generated; the port generator never writes here) ===
// Winsock / CRT / SDK items that neither the bindgen islands nor the generated blocks carry.
// Each one is transcribed from the SDK header named beside it.
pub type u_short = c_ushort; // sdk/include/psdk/winsock2.h:50
pub type u_int = c_uint; // sdk/include/psdk/winsock2.h:51
pub const FD_SETSIZE: usize = 64; // sdk/include/psdk/winsock2.h:69
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fd_set { // sdk/include/psdk/winsock2.h:81-84
    pub fd_count: u_int,
    pub fd_array: [SOCKET; FD_SETSIZE],
}
// sdk/include/psdk/winsock2.h:553-573 (WSAData). The field order differs between _WIN64 and
// 32-bit builds, so the layout is picked by pointer width, as the #ifdef _WIN64 does.
#[repr(C)]
#[derive(Copy, Clone)]
#[cfg(target_pointer_width = "64")]
pub struct WSAData {
    pub wVersion: WORD,
    pub wHighVersion: WORD,
    pub iMaxSockets: c_ushort,
    pub iMaxUdpDg: c_ushort,
    pub lpVendorInfo: *mut c_char,
    pub szDescription: [c_char; 257], // WSADESCRIPTION_LEN+1, winsock2.h:233
    pub szSystemStatus: [c_char; 129], // WSASYS_STATUS_LEN+1, winsock2.h:234
}
#[repr(C)]
#[derive(Copy, Clone)]
#[cfg(target_pointer_width = "32")]
pub struct WSAData {
    pub wVersion: WORD,
    pub wHighVersion: WORD,
    pub szDescription: [c_char; 257], // WSADESCRIPTION_LEN+1, winsock2.h:233
    pub szSystemStatus: [c_char; 129], // WSASYS_STATUS_LEN+1, winsock2.h:234
    pub iMaxSockets: c_ushort,
    pub iMaxUdpDg: c_ushort,
    pub lpVendorInfo: *mut c_char,
}
pub type LPWSADATA = *mut WSAData; // winsock2.h:573 (FAR is empty)
// sdk/include/psdk/wininet.h:915: ((INTERNET_STATUS_CALLBACK)(-1)). A non-null sentinel bit
// pattern that is never called; the C compares against it by value.
// Runtime value, not a const item: const-eval rejects the non-function bit pattern as UB, and the
// C only ever RETURNS this sentinel (internet.c:2498, 2526), never calls it. Never invoke it.
#[inline(always)]
pub fn INTERNET_INVALID_STATUS_CALLBACK() -> INTERNET_STATUS_CALLBACK {
    unsafe { core::mem::transmute::<usize, INTERNET_STATUS_CALLBACK>(usize::MAX) }
}
// sdk/include/psdk/winbase.h:591 -> xdk/rtltypes.h:322: RTL_RUN_ONCE_INIT {0}
pub const INIT_ONCE_STATIC_INIT: INIT_ONCE = unsafe { core::mem::zeroed() };
// sdk/include/psdk/sspi.h:58-61: both ULONG_PTRs set to (ULONG_PTR)(INT_PTR)-1
#[macro_export]
macro_rules! SecInvalidateHandle {
    ($x:expr $(,)?) => {{
        (*($x as PSecHandle)).dwLower = (-1isize) as ULONG_PTR;
        (*($x as PSecHandle)).dwUpper = (-1isize) as ULONG_PTR;
    }};
}
// dll/win32/wininet/internet.c:4793-4796: URL_GET_COMP_LENGTH(url, component) token-pastes
// dw##component##Length and lpsz##component. Rust has no paste, so the two field names are
// passed explicitly: URL_GET_COMP_LENGTH!(url, UserName, dwUserNameLength, lpszUserName).
#[macro_export]
macro_rules! URL_GET_COMP_LENGTH {
    ($url:expr, $component:ident, $dwlen:ident, $lpsz:ident $(,)?) => {
        (if (*$url).$dwlen != 0 { (*$url).$dwlen } else { lstrlenW((*$url).$lpsz) as DWORD })
    };
}
pub use crate::{SecInvalidateHandle, URL_GET_COMP_LENGTH};
// CRT / SDK prototypes the C calls but no island carries.
extern "C" {
    pub fn strnlen(s: *const c_char, maxlen: usize) -> usize; // sdk/include/crt/string.h:173
    pub fn wcsnlen(s: *const WCHAR, maxlen: usize) -> usize; // sdk/include/crt/string.h:754
    // The C sees the ISO sized swprintf(buf, count, fmt, ...) (wininet does not define
    // _CRT_NON_CONFORMING_SWPRINTFS). The msvcrt export named `swprintf` is the non-conforming
    // (buf, fmt, ...) form. The conforming swprintf the C compiles (wchar.h:1385) is an inline
    // over `_vsnwprintf(buf, count, fmt, args)`, whose varargs export is `_snwprintf`.
    pub fn _snwprintf(buf: *mut WCHAR, count: usize, format: *const WCHAR, ...) -> c_int;
}
// ================= end wininet hand additions =================================================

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
// wchar.h's wmemchr is a header inline, not an msvcrt export (win32macros-rust says why).
pub use win32macros_rust::wmemchr;

// The island re-exports the base NT identity: pub use ntdll_sys::nt::*;

// ==== port resolve: tree consensus (generated -- re-run `rustconv port resolve`) ====
pub const CHAR_BIT: u32 = 8; // d3dwine-rust/src/prelude.rs // gen:81d417306aff
pub const COLLECT_CLEANUP: collect_type_t = collect_type_t_COLLECT_CLEANUP; // island enum // gen:b41a7bd0a6ae
pub const COLLECT_CONNECTIONS: collect_type_t = collect_type_t_COLLECT_CONNECTIONS; // island enum // gen:2dbb2914b6d7
pub const COLLECT_TIMEOUT: collect_type_t = collect_type_t_COLLECT_TIMEOUT; // island enum // gen:3ba679e24143
pub const COOKIE_STATE_ACCEPT: InternetCookieState = InternetCookieState_COOKIE_STATE_ACCEPT; // island enum // gen:771815bb6f54
pub const COOKIE_STATE_REJECT: InternetCookieState = InternetCookieState_COOKIE_STATE_REJECT; // island enum // gen:2d720b1e0a2e
pub const COOKIE_STATE_UNKNOWN: InternetCookieState = InternetCookieState_COOKIE_STATE_UNKNOWN; // island enum // gen:32054de1e718
pub const FIONBIO: DWORD = 0x8004667E; // msafd-rust/src/glue.rs // gen:037e55baf82f
pub const FIONREAD: DWORD = 0x4004667F; // msafd-rust/src/glue.rs // gen:79833249be60
pub const GAA_FLAG_INCLUDE_GATEWAYS: u32 = 128; // iphlpapi-rust/src/types_amd64.rs // gen:f128ff2cdce3
pub const GAA_FLAG_SKIP_ANYCAST: u32 = 2; // iphlpapi-rust/src/types_amd64.rs // gen:484c189d809e
pub const GAA_FLAG_SKIP_DNS_SERVER: u32 = 8; // iphlpapi-rust/src/types_amd64.rs // gen:744c2f53e74e
pub const GAA_FLAG_SKIP_FRIENDLY_NAME: u32 = 32; // iphlpapi-rust/src/types_amd64.rs // gen:e91922706d4b
pub const GAA_FLAG_SKIP_MULTICAST: u32 = 4; // iphlpapi-rust/src/types_amd64.rs // gen:e3abf9fcaf5f
pub const IF_TYPE_SOFTWARE_LOOPBACK: u32 = 24; // inetmib1-rust/src/types_amd64.rs // gen:704b39c4512f
pub const INTERNET_SCHEME_DEFAULT: INTERNET_SCHEME = INTERNET_SCHEME_INTERNET_SCHEME_DEFAULT; // island enum // gen:941efc13bbed
pub const INTERNET_SCHEME_FILE: INTERNET_SCHEME = INTERNET_SCHEME_INTERNET_SCHEME_FILE; // island enum // gen:4723dce63607
pub const INTERNET_SCHEME_FIRST: INTERNET_SCHEME = INTERNET_SCHEME_INTERNET_SCHEME_FIRST; // island enum // gen:eacc0184854d
pub const INTERNET_SCHEME_FTP: INTERNET_SCHEME = INTERNET_SCHEME_INTERNET_SCHEME_FTP; // island enum // gen:01403a09baf5
pub const INTERNET_SCHEME_GOPHER: INTERNET_SCHEME = INTERNET_SCHEME_INTERNET_SCHEME_GOPHER; // island enum // gen:84d6e74d5562
pub const INTERNET_SCHEME_HTTP: INTERNET_SCHEME = INTERNET_SCHEME_INTERNET_SCHEME_HTTP; // island enum // gen:f5af22e2414b
pub const INTERNET_SCHEME_HTTPS: INTERNET_SCHEME = INTERNET_SCHEME_INTERNET_SCHEME_HTTPS; // island enum // gen:bb568959197c
pub const INTERNET_SCHEME_RES: INTERNET_SCHEME = INTERNET_SCHEME_INTERNET_SCHEME_RES; // island enum // gen:09ceb145ae1f
pub const INTERNET_SCHEME_UNKNOWN: INTERNET_SCHEME = INTERNET_SCHEME_INTERNET_SCHEME_UNKNOWN; // island enum // gen:dc055992d826
pub const INVALID_SET_FILE_POINTER: u32 = 4294967295; // cmd-rust/src/prelude.rs // gen:1fe0489c8709
pub const IPPROTO_TCP: IPPROTO = IPPROTO_IPPROTO_TCP; // island enum // gen:8a548d300e8b
pub const MAX_ADAPTER_NAME_LENGTH: u32 = 256; // ipconfig-rust/src/prelude.rs // gen:cd14023f8717
pub const MSG_PEEK: u32 = 2; // arp-rust/src/types_amd64.rs // gen:dedc664d3113
pub const MSG_WAITALL: u32 = 8; // arp-rust/src/types_amd64.rs // gen:d24abc3228f2
pub const STIF_DEFAULT: u32 = 0; // acppage-rust/src/types_amd64.rs // gen:fe0732a04280
pub const TLS_OUT_OF_INDEXES: DWORD = 0xFFFF_FFFF; // comdlg32-rust/src/prelude.rs // gen:a6cc0b016cdf
pub const UINT_MAX: u32 = 4294967295; // comctl32-rust/src/prelude.rs // gen:1b06153cd4a1
pub const ULONG_MAX: u32 = 4294967295; // calc-rust/src/prelude.rs // gen:a0a19a93bced
pub const WH_HFILE: WH_TYPE = WH_TYPE_WH_HFILE; // island enum // gen:ba20ebbad318
pub const WH_HFTPFINDNEXT: WH_TYPE = WH_TYPE_WH_HFTPFINDNEXT; // island enum // gen:5abc95dd70d3
pub const WH_HFTPSESSION: WH_TYPE = WH_TYPE_WH_HFTPSESSION; // island enum // gen:9fc2065602df
pub const WH_HHTTPREQ: WH_TYPE = WH_TYPE_WH_HHTTPREQ; // island enum // gen:11b03f23ae9f
pub const WH_HHTTPSESSION: WH_TYPE = WH_TYPE_WH_HHTTPSESSION; // island enum // gen:532fa86c0bd4
pub const WH_HINIT: WH_TYPE = WH_TYPE_WH_HINIT; // island enum // gen:7188e4b849b7
extern "C" {
    pub fn _errno() -> *mut c_int; // cmd-rust/src/prelude.rs // gen:c634a96f9fb8
    pub fn _ltow(value: i32, string: *mut u16, radix: i32) -> *mut u16; // cnt-rust/src/cabi/generated.rs // gen:02ca78f0b644
    pub fn _wgetenv(arg1: *const wchar_t) -> *mut wchar_t; // msvcrt-sys/src/bindgen_i386.rs // gen:3814c4a8a496
    pub fn calloc(arg1: ::core::ffi::c_uint, arg2: ::core::ffi::c_uint) -> *mut ::core::ffi::c_void; // msvcrt-sys/src/bindgen_i386.rs // gen:d3193c100ce5
    pub fn free(p: *mut c_void); // activeds-rust/src/prelude.rs // gen:0ad441c3c230
    pub fn isdigit(c: i32) -> i32; // arp-rust/src/prelude.rs // gen:98c05ad9bc93
    pub fn malloc(size: usize) -> *mut c_void; // activeds-rust/src/prelude.rs // gen:86a212c6fd14
    pub fn memchr(s: *const c_void, c: i32, n: usize) -> *mut c_void; // cmd-rust/src/prelude.rs // gen:40376f9ab53d
    pub fn qsort(base: *mut c_void, num: usize, width: usize, comp: Option<unsafe extern "C" fn(*const c_void, *const c_void) -> c_int>); // cmd-rust/src/prelude.rs // gen:038a9bc4bb3d
    pub fn rand() -> c_int; // cmd-rust/src/prelude.rs // gen:7eba232c6ec5
    pub fn realloc(p: *mut c_void, size: usize) -> *mut c_void; // activeds-rust/src/prelude.rs // gen:ce18447a16eb
    pub fn sscanf(s: *const i8, fmt: *const i8, ...) -> i32; // arp-rust/src/prelude.rs // gen:449a48721d25
    pub fn strdup(s: *const c_char) -> *mut c_char; // crt-shared-rust/src/prelude.rs // gen:edf6026ca4a7
    pub fn stricmp(a: *const c_char, b: *const c_char) -> c_int; // d3dwine-rust/src/prelude.rs // gen:b740f9408c11
    pub fn time(t: *mut time_t) -> time_t; // msvcrt's is _time32 on i386, _time64 elsewhere // finger-rust/src/prelude.rs // gen:3ec0b87a2087
    pub fn towlower(c: u16) -> u16; // cleanmgr-rust/src/prelude.rs // gen:fc55c20856b2
    pub fn wcscmp(a: *const u16, b: *const u16) -> c_int; // apphelp-rust/src/prelude.rs // gen:6f1e26b8a292
    pub fn wcscspn(s: *const u16, set: *const u16) -> usize; // comctl32-rust/src/prelude.rs // gen:9dfd97657af6
    pub fn wcsdup(s: *const u16) -> *mut u16; // comdlg32-rust/src/prelude.rs // gen:46bfd46e05ae
    pub fn wcsicmp(a: *const u16, b: *const u16) -> c_int; // browser-rust/src/prelude.rs // gen:d9102022f7d3
    pub fn wcslen(s: *const u16) -> usize; // access-rust/src/prelude.rs // gen:1246e81e5c62
    pub fn wcsncmp(a: *const u16, b: *const u16, n: usize) -> c_int; // apphelp-rust/src/prelude.rs // gen:12a747e973fa
    pub fn wcsnicmp(a: *const wchar_t, b: *const wchar_t, n: usize) -> c_int; // crt-shared-rust/src/prelude.rs // gen:1a5324f4d6fe
    pub fn wcsspn(s: *const u16, accept: *const u16) -> usize; // doskey-rust/src/prelude.rs // gen:c3d1584de98b
    pub fn wcsstr(haystack: LPCWSTR, needle: LPCWSTR) -> LPWSTR; // appwiz-rust/src/prelude.rs // gen:27e3f6f3f416
    pub fn wcstol(s: *const u16, endptr: *mut *mut u16, base: i32) -> i32; // cleanmgr-rust/src/prelude.rs // gen:023a9919fcb7
    pub fn wcstoul(s: *const u16, endptr: *mut *mut u16, base: i32) -> u32; // at-rust/src/prelude.rs // gen:f486c3da2733
    pub fn wine_dbg_sprintf(format: *const ::core::ffi::c_char, ...) -> *const ::core::ffi::c_char; // winegdi-rust/src/types_i386.rs // gen:64f2d13938b7
    pub fn wsprintfW(arg1: LPWSTR, arg2: LPCWSTR, ...) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:4bffac11aa02
}
extern "system" {
    pub fn AcquireCredentialsHandleW( pszPrincipal: *mut SEC_WCHAR, pszPackage: *mut SEC_WCHAR, fCredentialsUse: ULONG, pvLogonID: PLUID, pAuthData: PVOID, pGetKeyFn: SEC_GET_KEY_FN, pvGetKeyArgument: PVOID, phCredential: PCredHandle, ptsExpiry: PTimeStamp, ) -> SECURITY_STATUS; // msv1_0-rust/src/types_i386.rs // gen:562203feb055
    pub fn CertCreateCertificateContext( dwCertEncodingType: DWORD, pbCertEncoded: *const BYTE, cbCertEncoded: DWORD, ) -> PCCERT_CONTEXT; // certmgr-rust/src/types_i386.rs // gen:2a1c8c15ae23
    pub fn CertDuplicateCertificateChain( pChainContext: PCCERT_CHAIN_CONTEXT, ) -> PCCERT_CHAIN_CONTEXT; // certmgr-rust/src/types_i386.rs // gen:cc008c1c98cc
    pub fn CertFreeCertificateChain(pChainContext: PCCERT_CHAIN_CONTEXT); // certmgr-rust/src/types_i386.rs // gen:9894dea18408
    pub fn CertFreeCertificateContext(pCertContext: PCCERT_CONTEXT) -> BOOL; // certmgr-rust/src/types_i386.rs // gen:887c8174b71f
    pub fn CharLowerW(arg1: LPWSTR) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:304a0a4ee6d7
    pub fn CloseHandle(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:4a43278b42fd
    pub fn CompareFileTime(arg1: *const FILETIME, arg2: *const FILETIME) -> LONG; // aclui-rust/src/types_i386.rs // gen:01018ee28ba8
    pub fn CompareStringW( Locale: LCID, dwCmpFlags: DWORD, lpString1: LPCWSTR, cchCount1: ::core::ffi::c_int, lpString2: LPCWSTR, cchCount2: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:56e947675cd0
    pub fn CreateDirectoryW( lpPathName: LPCWSTR, lpSecurityAttributes: LPSECURITY_ATTRIBUTES, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:24e1a381207a
    pub fn CreateEventW( arg1: LPSECURITY_ATTRIBUTES, bManualReset: BOOL, bInitialState: BOOL, lpName: LPCWSTR, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:f162982b6326
    pub fn CreateFileA( arg1: LPCSTR, arg2: DWORD, arg3: DWORD, arg4: LPSECURITY_ATTRIBUTES, arg5: DWORD, arg6: DWORD, arg7: HANDLE, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:1313a31ff51f
    pub fn CreateFileMappingW( arg1: HANDLE, arg2: LPSECURITY_ATTRIBUTES, arg3: DWORD, arg4: DWORD, arg5: DWORD, arg6: LPCWSTR, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:8dbb86e9775c
    pub fn CreateFileW( arg1: LPCWSTR, arg2: DWORD, arg3: DWORD, arg4: LPSECURITY_ATTRIBUTES, arg5: DWORD, arg6: DWORD, arg7: HANDLE, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:90b2fdf62411
    pub fn CreateMutexW(arg1: LPSECURITY_ATTRIBUTES, arg2: BOOL, arg3: LPCWSTR) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:11d3acc96de6
    pub fn CreateSemaphoreW( arg1: LPSECURITY_ATTRIBUTES, arg2: LONG, arg3: LONG, arg4: LPCWSTR, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:a8f0a29b02d6
    pub fn CreateThread( arg1: LPSECURITY_ATTRIBUTES, arg2: DWORD, arg3: LPTHREAD_START_ROUTINE, arg4: PVOID, arg5: DWORD, arg6: PDWORD, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:29214eec4ab3
    pub fn CryptUIDlgViewCertificateW( pCertViewInfo: PCCRYPTUI_VIEWCERTIFICATE_STRUCTW, pfPropertiesChanged: *mut BOOL, ) -> BOOL; // certmgr-rust/src/types_i386.rs // gen:a759fd5fb150
    pub fn DecryptMessage( phContext: PCtxtHandle, pMessage: PSecBufferDesc, MessageSeqNo: ULONG, pfQOP: PULONG, ) -> SECURITY_STATUS; // msv1_0-rust/src/types_i386.rs // gen:40e8bd2723b8
    pub fn DeleteCriticalSection(arg1: PCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:7893eb6ab4e4
    pub fn DeleteFileW(arg1: LPCWSTR) -> BOOL; // aclui-rust/src/types_i386.rs // gen:da3ff769de8e
    pub fn DeleteSecurityContext(phContext: PCtxtHandle) -> SECURITY_STATUS; // msv1_0-rust/src/types_i386.rs // gen:e385964f060b
    pub fn DhcpRequestParams(Flags: DWORD, Reserved: PVOID, AdapterName: LPWSTR, ClassId: LPDHCPCAPI_CLASSID, SendParams: DHCPCAPI_PARAMS_ARRAY, RecdParams: DHCPCAPI_PARAMS_ARRAY, Buffer: LPBYTE, pSize: LPDWORD, RequestIdStr: LPWSTR,) -> DWORD; // dhcpcsvc-rust/src/dhcpcsvc/dhcpcsvc.rs // gen:060be01dfcb8
    pub fn DialogBoxParamW( arg1: HINSTANCE, arg2: LPCWSTR, arg3: HWND, arg4: DLGPROC, arg5: LPARAM, ) -> INT_PTR; // aclui-rust/src/types_i386.rs // gen:ff91da798971
    pub fn DosDateTimeToFileTime(arg1: WORD, arg2: WORD, arg3: LPFILETIME) -> BOOL; // aclui-rust/src/types_i386.rs // gen:580fa0325cb5
    pub fn EncryptMessage( phContext: PCtxtHandle, fQOP: ULONG, pMessage: PSecBufferDesc, MessageSeqNo: ULONG, ) -> SECURITY_STATUS; // msv1_0-rust/src/types_i386.rs // gen:a789b474b127
    pub fn EndDialog(arg1: HWND, arg2: INT_PTR) -> BOOL; // aclui-rust/src/types_i386.rs // gen:0772d2cbe8ed
    pub fn EnterCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:b4d73724c7aa
    pub fn FileTimeToDosDateTime(arg1: *const FILETIME, arg2: LPWORD, arg3: LPWORD) -> BOOL; // aclui-rust/src/types_i386.rs // gen:af5fa8c38b85
    pub fn FileTimeToSystemTime(arg1: *const FILETIME, arg2: LPSYSTEMTIME) -> BOOL; // aclui-rust/src/types_i386.rs // gen:ad07598c9e6d
    pub fn FreeAddrInfoW(pAddrInfo: PADDRINFOW); // tracert-rust/src/types_i386.rs // gen:f231ec016472
    pub fn FreeContextBuffer(pv: PVOID) -> SECURITY_STATUS; // msv1_0-rust/src/types_i386.rs // gen:adf989cd622c
    pub fn FreeCredentialsHandle(phCredential: PCredHandle) -> SECURITY_STATUS; // msv1_0-rust/src/types_i386.rs // gen:e0a4b0723a1d
    pub fn FreeLibrary(arg1: HMODULE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:fcc80d36382e
    pub fn FreeLibraryAndExitThread(arg1: HMODULE, arg2: DWORD) -> !; // aclui-rust/src/types_i386.rs // gen:ee650b60881b
    pub fn GetAdaptersAddresses( arg1: ULONG, arg2: ULONG, arg3: PVOID, arg4: PIP_ADAPTER_ADDRESSES, arg5: PULONG, ) -> DWORD; // tracert-rust/src/types_i386.rs // gen:7c01f255ae09
    pub fn GetAddrInfoW( pNodeName: PCWSTR, pServiceName: PCWSTR, pHints: *const ADDRINFOW, ppResult: *mut PADDRINFOW, ) -> INT; // tracert-rust/src/types_i386.rs // gen:5b2b7effc43d
    pub fn GetComputerNameExA(arg1: COMPUTER_NAME_FORMAT, arg2: LPSTR, arg3: LPDWORD) -> BOOL; // aclui-rust/src/types_i386.rs // gen:981044316133
    pub fn GetCurrentThread() -> HANDLE; // aclui-rust/src/types_i386.rs // gen:dde70d52bf8b
    pub fn GetDateFormatA( arg1: LCID, arg2: DWORD, arg3: *const SYSTEMTIME, arg4: LPCSTR, arg5: LPSTR, arg6: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:41bbf8ebbcbf
    pub fn GetDiskFreeSpaceExA( arg1: LPCSTR, arg2: PULARGE_INTEGER, arg3: PULARGE_INTEGER, arg4: PULARGE_INTEGER, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:e082dcba930c
    pub fn GetDlgItem(arg1: HWND, arg2: ::core::ffi::c_int) -> HWND; // aclui-rust/src/types_i386.rs // gen:102d2f98c4f8
    pub fn GetEnvironmentVariableW(arg1: LPCWSTR, arg2: LPWSTR, arg3: DWORD) -> DWORD; // aclui-rust/src/types_i386.rs // gen:320968944414
    pub fn GetFileAttributesExW( lpFileName: LPCWSTR, fInfoLevelId: GET_FILEEX_INFO_LEVELS, lpFileInformation: PVOID, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:f06b429de098
    pub fn GetFileInformationByHandle(arg1: HANDLE, arg2: LPBY_HANDLE_FILE_INFORMATION) -> BOOL; // aclui-rust/src/types_i386.rs // gen:51d18f8fc8ff
    pub fn GetFileSize(arg1: HANDLE, arg2: PDWORD) -> DWORD; // aclui-rust/src/types_i386.rs // gen:8fafee364f22
    pub fn GetLastError() -> DWORD; // aclui-rust/src/types_i386.rs // gen:50e246193424
    pub fn GetLocalTime(arg1: LPSYSTEMTIME); // aclui-rust/src/types_i386.rs // gen:12c71e2e89e2
    pub fn GetModuleHandleExW(arg1: DWORD, arg2: LPCWSTR, arg3: *mut HMODULE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:e24f313d56d9
    pub fn GetShortPathNameW(arg1: LPCWSTR, arg2: LPWSTR, arg3: DWORD) -> DWORD; // aclui-rust/src/types_i386.rs // gen:87afe7a3e216
    pub fn GetSystemTime(lpSystemTime: LPSYSTEMTIME); // aclui-rust/src/types_i386.rs // gen:7b797389209a
    pub fn GetSystemTimeAsFileTime(arg1: LPFILETIME); // aclui-rust/src/types_i386.rs // gen:ee31e2d67b51
    pub fn GetTickCount64() -> ULONGLONG; // shell32-rust/src/island_i386.rs // gen:782015570092
    pub fn GetTimeFormatA( arg1: LCID, arg2: DWORD, arg3: *const SYSTEMTIME, arg4: LPCSTR, arg5: LPSTR, arg6: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:d7e2638c8d25
    pub fn GetUserNameW(lpBuffer: LPWSTR, pcbBuffer: LPDWORD) -> BOOL; // aclui-rust/src/types_i386.rs // gen:1e2aae1e0aa2
    #[cfg_attr(target_arch = "x86", link_name = "GetWindowLongW")]
    pub fn GetWindowLongPtrW(hWnd: HWND, nIndex: INT) -> LONG_PTR; // charmap-rust/src/prelude.rs // gen:79545aae4953
    pub fn GetWindowTextW( hWnd: HWND, lpString: LPWSTR, nMaxCount: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:26465c0666ad
    pub fn GlobalAlloc(arg1: UINT, arg2: SIZE_T) -> HGLOBAL; // aclui-rust/src/types_i386.rs // gen:11e043ac3ce1
    pub fn IdnToAscii( dwFlags: DWORD, lpUnicodeCharStr: LPCWSTR, cchUnicodeChar: ::core::ffi::c_int, lpASCIICharStr: LPWSTR, cchASCIIChar: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:331f0afb9d6a
    pub fn IdnToUnicode( dwFlags: DWORD, lpASCIICharStr: LPCWSTR, cchASCIIChar: ::core::ffi::c_int, lpUnicodeCharStr: LPWSTR, cchUnicodeChar: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:7c3b4e255ff4
    pub fn InitOnceExecuteOnce( InitOnce: PINIT_ONCE, InitFn: PINIT_ONCE_FN, Parameter: PVOID, Context: *mut LPVOID, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:83c0e9b23bf1
    pub fn InitializeCriticalSectionEx( lpCriticalSection: LPCRITICAL_SECTION, dwSpinCount: u32, Flags: u32, ) -> BOOL; // msvcrt-sys/src/bindgen_i386.rs // gen:90fdae6c8e87
    pub fn InitializeSecurityContextW( phCredential: PCredHandle, phContext: PCtxtHandle, pszTargetName: *mut SEC_WCHAR, fContextReq: ULONG, Reserved1: ULONG, TargetDataRep: ULONG, pInput: PSecBufferDesc, Reserved2: ULONG, phNewContext: PCtxtHandle, pOutput: PSecBufferDesc, pfContextAttr: *mut ULONG, ptsExpiry: PTimeStamp, ) -> SECURITY_STATUS; // msv1_0-rust/src/types_i386.rs // gen:0ac011e2f7e1
    pub fn IsBadReadPtr(arg1: *const ::core::ffi::c_void, arg2: UINT_PTR) -> BOOL; // aclui-rust/src/types_i386.rs // gen:8480f7ee53e5
    pub fn IsBadStringPtrA(arg1: LPCSTR, arg2: UINT_PTR) -> BOOL; // aclui-rust/src/types_i386.rs // gen:570c69b1d448
    pub fn LeaveCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:d32c25758174
    pub fn LoadStringA( hInstance: HINSTANCE, uID: UINT, lpBuffer: LPSTR, cchBufferMax: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:35944ff35301
    pub fn LoadStringW( hInstance: HINSTANCE, uID: UINT, lpBuffer: LPWSTR, cchBufferMax: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:cb1bdfb02278
    pub fn LocalAlloc(arg1: UINT, arg2: SIZE_T) -> HLOCAL; // aclui-rust/src/types_i386.rs // gen:68642d9620a9
    pub fn LocalFree(arg1: HLOCAL) -> HLOCAL; // aclui-rust/src/types_i386.rs // gen:7fcc067b765c
    pub fn MapViewOfFile( arg1: HANDLE, arg2: DWORD, arg3: DWORD, arg4: DWORD, arg5: SIZE_T, ) -> PVOID; // aclui-rust/src/types_i386.rs // gen:dbd1b9e35493
    pub fn MultiByteToWideChar( arg1: UINT, arg2: DWORD, arg3: LPCSTR, arg4: ::core::ffi::c_int, arg5: LPWSTR, arg6: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:364345b52ec2
    pub fn OpenFileMappingW(arg1: DWORD, arg2: BOOL, arg3: LPCWSTR) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:409225463585
    pub fn PathCreateFromUrlW( pszUrl: LPCWSTR, pszPath: LPWSTR, pcchPath: LPDWORD, dwFlags: DWORD, ) -> HRESULT; // acppage-rust/src/types_i386.rs // gen:960cdb07f102
    pub fn PathMatchSpecW(pszFile: LPCWSTR, pszSpec: LPCWSTR) -> BOOL; // acppage-rust/src/types_i386.rs // gen:22ef1a58dd3b
    pub fn QueryContextAttributesW( phContext: PCtxtHandle, ulAttribute: ULONG, pBuffer: *mut ::core::ffi::c_void, ) -> SECURITY_STATUS; // msv1_0-rust/src/types_i386.rs // gen:81635ef77f57
    pub fn QueryCredentialsAttributesA( phCredential: PCredHandle, ulAttribute: ULONG, pBuffer: *mut ::core::ffi::c_void, ) -> SECURITY_STATUS; // msv1_0-rust/src/types_i386.rs // gen:4401dc10344b
    pub fn QuerySecurityPackageInfoW( pszPackageName: *mut SEC_WCHAR, ppPackageInfo: *mut PSecPkgInfoW, ) -> SECURITY_STATUS; // msv1_0-rust/src/types_i386.rs // gen:7a544aa68d68
    pub fn QueueUserWorkItem(arg1: LPTHREAD_START_ROUTINE, arg2: PVOID, arg3: ULONG) -> BOOL; // aclui-rust/src/types_i386.rs // gen:ce48ecbbe986
    pub fn ReadFile( arg1: HANDLE, arg2: PVOID, arg3: DWORD, arg4: PDWORD, arg5: LPOVERLAPPED, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:49bda6930c6d
    pub fn RegCloseKey(hKey: HKEY) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:d83c13224bef
    pub fn RegCreateKeyExW( hKey: HKEY, lpSubKey: LPCWSTR, Reserved: DWORD, lpClass: LPWSTR, dwOptions: DWORD, samDesired: REGSAM, lpSecurityAttributes: LPSECURITY_ATTRIBUTES, phkResult: PHKEY, lpdwDisposition: PDWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:987a8cb30309
    pub fn RegDeleteValueW(arg1: HKEY, arg2: LPCWSTR) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:305078a7d5c4
    pub fn RegOpenKeyW(arg1: HKEY, arg2: LPCWSTR, arg3: PHKEY) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:e1e8c8c8bfe6
    pub fn RegQueryValueExW( hKey: HKEY, lpValueName: LPCWSTR, lpReserved: LPDWORD, lpType: LPDWORD, lpData: LPBYTE, lpcbData: LPDWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:cef016468a4f
    pub fn RegSetValueExW( hKey: HKEY, lpValueName: LPCWSTR, Reserved: DWORD, dwType: DWORD, lpData: *const BYTE, cbData: DWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:0e225f333c0f
    pub fn ReleaseMutex(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:6a12a8f4cfce
    pub fn ReleaseSemaphore(arg1: HANDLE, arg2: LONG, arg3: LPLONG) -> BOOL; // aclui-rust/src/types_i386.rs // gen:1ea006080465
    pub fn SHFileOperationW(arg1: LPSHFILEOPSTRUCTW) -> ::core::ffi::c_int; // acppage-rust/src/types_i386.rs // gen:359b3f5a4867
    pub fn SHGetSpecialFolderPathW( hwndOwner: HWND, szPath: LPWSTR, nFolder: ::core::ffi::c_int, bCreate: BOOL, ) -> BOOL; // acppage-rust/src/types_i386.rs // gen:aa68d7026ae6
    pub fn SendMessageW(arg1: HWND, arg2: UINT, arg3: WPARAM, arg4: LPARAM) -> LRESULT; // aclui-rust/src/types_i386.rs // gen:9028b9ea3245
    pub fn SetEndOfFile(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:43dfd8404fb7
    pub fn SetEvent(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:198f85e2baee
    pub fn SetFilePointer(arg1: HANDLE, arg2: LONG, arg3: PLONG, arg4: DWORD) -> DWORD; // aclui-rust/src/types_i386.rs // gen:5bf26683f6db
    pub fn SetFilePointerEx( arg1: HANDLE, arg2: LARGE_INTEGER, arg3: PLARGE_INTEGER, arg4: DWORD, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:714a68e003fa
    pub fn SetLastError(arg1: DWORD); // aclui-rust/src/types_i386.rs // gen:08f4ac87288b
    pub fn SetThreadDescription(hThread: *mut ::core::ffi::c_void, lpThreadDescription: PCWSTR) -> HRESULT; // winlogon-sys/src/bindgen_i386.rs // gen:071c8128c0c9
    #[cfg_attr(target_arch = "x86", link_name = "SetWindowLongW")]
    pub fn SetWindowLongPtrW(hWnd: HWND, nIndex: INT, dwNewLong: LONG_PTR) -> LONG_PTR; // charmap-rust/src/prelude.rs // gen:07cfdf4cb040
    pub fn SetWindowTextW(arg1: HWND, arg2: LPCWSTR) -> BOOL; // aclui-rust/src/types_i386.rs // gen:ae46b8770144
    pub fn Sleep(arg1: DWORD); // aclui-rust/src/types_i386.rs // gen:7db6e72c3950
    pub fn StrStrIA(pszFirst: LPCSTR, pszSrch: LPCSTR) -> LPSTR; // acppage-rust/src/types_i386.rs // gen:997d9e1eb8a3
    pub fn StrToInt64ExW(arg1: LPCWSTR, arg2: DWORD, arg3: *mut LONGLONG) -> BOOL; // acppage-rust/src/types_i386.rs // gen:fe2d54ee43ce
    pub fn SystemTimeToFileTime(arg1: *const SYSTEMTIME, arg2: LPFILETIME) -> BOOL; // aclui-rust/src/types_i386.rs // gen:0739554715e5
    pub fn TlsAlloc() -> DWORD; // aclui-rust/src/types_i386.rs // gen:67961a36e037
    pub fn TlsFree(arg1: DWORD) -> BOOL; // aclui-rust/src/types_i386.rs // gen:c939accad583
    pub fn TlsGetValue(arg1: DWORD) -> PVOID; // aclui-rust/src/types_i386.rs // gen:b6c80b186b22
    pub fn TlsSetValue(arg1: DWORD, arg2: PVOID) -> BOOL; // aclui-rust/src/types_i386.rs // gen:3adc17cda88c
    pub fn TryEnterCriticalSection(arg1: LPCRITICAL_SECTION) -> BOOL; // aclui-rust/src/types_i386.rs // gen:9cfc8fca9e49
    pub fn UnmapViewOfFile(arg1: LPCVOID) -> BOOL; // aclui-rust/src/types_i386.rs // gen:80b0457f5c41
    pub fn UrlCanonicalizeA( arg1: LPCSTR, arg2: LPSTR, pcchCanonicalized: LPDWORD, arg3: DWORD, ) -> HRESULT; // acppage-rust/src/types_i386.rs // gen:7759283e4bf0
    pub fn UrlCanonicalizeW( arg1: LPCWSTR, arg2: LPWSTR, pcchCanonicalized: LPDWORD, arg3: DWORD, ) -> HRESULT; // acppage-rust/src/types_i386.rs // gen:0ce55199b78f
    pub fn UrlCombineA( arg1: LPCSTR, arg2: LPCSTR, arg3: LPSTR, pcchCombined: LPDWORD, arg4: DWORD, ) -> HRESULT; // acppage-rust/src/types_i386.rs // gen:6531fb72c576
    pub fn UrlCombineW( arg1: LPCWSTR, arg2: LPCWSTR, arg3: LPWSTR, pcchCombined: LPDWORD, arg4: DWORD, ) -> HRESULT; // acppage-rust/src/types_i386.rs // gen:cc179e24f834
    pub fn UrlEscapeW(arg1: LPCWSTR, arg2: LPWSTR, pcchEscaped: LPDWORD, arg3: DWORD) -> HRESULT; // acppage-rust/src/types_i386.rs // gen:399452a1e375
    pub fn WNetCachePassword( arg1: LPSTR, arg2: u16, arg3: LPSTR, arg4: u16, arg5: u8, arg6: u16, ) -> DWORD; // shell32-rust/src/island_i386.rs // gen:1e373c8da1f3
    pub fn WNetGetCachedPassword( arg1: LPSTR, arg2: u16, arg3: LPSTR, arg4: LPWORD, arg5: u8, ) -> DWORD; // shell32-rust/src/island_i386.rs // gen:c0f421f60727
    pub fn WSACleanup() -> ::core::ffi::c_int; // netshell-rust/src/types_i386.rs // gen:c37ff922d75d
    pub fn WSAGetLastError() -> ::core::ffi::c_int; // netshell-rust/src/types_i386.rs // gen:4736618eefd8
    pub fn WaitForSingleObject(hHandle: HANDLE, dwMilliseconds: DWORD) -> DWORD; // aclui-rust/src/types_i386.rs // gen:0d4f240a125e
    pub fn WideCharToMultiByte( arg1: UINT, arg2: DWORD, arg3: LPCWSTR, arg4: ::core::ffi::c_int, arg5: LPSTR, arg6: ::core::ffi::c_int, arg7: LPCSTR, arg8: LPBOOL, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:0e129f7cfff2
    pub fn WriteFile( arg1: HANDLE, arg2: LPCVOID, arg3: DWORD, arg4: LPDWORD, arg5: LPOVERLAPPED, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:5af3a6d97065
    pub fn accept(s: SOCKET, addr: *mut sockaddr, addrlen: *mut ::core::ffi::c_int) -> SOCKET; // netshell-rust/src/types_i386.rs // gen:22cde2ad19d5
    pub fn bind( s: SOCKET, addr: *const sockaddr, namelen: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // netshell-rust/src/types_i386.rs // gen:1734ce5e1b79
    pub fn closesocket(s: SOCKET) -> ::core::ffi::c_int; // netshell-rust/src/types_i386.rs // gen:8be542d496f1
    pub fn connect( s: SOCKET, name: *const sockaddr, namelen: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // netshell-rust/src/types_i386.rs // gen:8b68ec0ce263
    pub fn freeaddrinfo(pAddrInfo: PADDRINFOA); // tracert-rust/src/types_i386.rs // gen:4c03e013ca81
    pub fn getaddrinfo( pNodeName: PCSTR, pServiceName: PCSTR, pHints: *const ADDRINFOA, ppResult: *mut PADDRINFOA, ) -> INT; // tracert-rust/src/types_i386.rs // gen:a43e25191d6a
    pub fn getnameinfo( pSockaddr: *const SOCKADDR, SockaddrLength: ::core::ffi::c_int, pNodeBuffer: PCHAR, NodeBufferSize: DWORD, pServiceBuffer: PCHAR, ServiceBufferSize: DWORD, Flags: INT, ) -> INT; // tracert-rust/src/types_i386.rs // gen:8c79f472be21
    pub fn getsockname( s: SOCKET, name: *mut sockaddr, namelen: *mut ::core::ffi::c_int, ) -> ::core::ffi::c_int; // netshell-rust/src/types_i386.rs // gen:772c379dc775
    pub fn getsockopt( s: SOCKET, level: ::core::ffi::c_int, optname: ::core::ffi::c_int, optval: *mut ::core::ffi::c_char, optlen: *mut ::core::ffi::c_int, ) -> ::core::ffi::c_int; // netshell-rust/src/types_i386.rs // gen:e2ba663d5e51
    pub fn htons(hostshort: u16) -> u16; // dhcpcsvc-rust/src/prelude.rs // gen:6aeaa7db7a90
    pub fn inet_ntop(Family: i32, pAddr: *const core::ffi::c_void, pStringBuf: PSTR, StringBufSize: usize,) -> PCSTR; // ws2_32-rust/src/src/addrconv.rs // gen:bbd0688cf647
    pub fn ioctlsocket(s: SOCKET, cmd: LONG, argp: *mut ULONG,) -> i32; // ws2_32-rust/src/src/ioctl.rs // gen:94ebd83e01e0
    pub fn listen(s: SOCKET, backlog: ::core::ffi::c_int) -> ::core::ffi::c_int; // netshell-rust/src/types_i386.rs // gen:ac51ca5b9b7e
    pub fn lstrcatW(lpString1: LPWSTR, lpString2: LPCWSTR) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:09f7e4d3dd9f
    pub fn lstrcpyW(lpString1: LPWSTR, lpString2: LPCWSTR) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:eea6eb419b40
    pub fn lstrcpynW(arg1: LPWSTR, arg2: LPCWSTR, arg3: ::core::ffi::c_int) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:0abd4a9770ae
    pub fn lstrlenW(arg1: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:244f3df56f54
    pub fn recv( s: SOCKET, buf: *mut ::core::ffi::c_char, len: ::core::ffi::c_int, flags: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // netshell-rust/src/types_i386.rs // gen:854b4fc62ac0
    pub fn send( s: SOCKET, buf: *const ::core::ffi::c_char, len: ::core::ffi::c_int, flags: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // netshell-rust/src/types_i386.rs // gen:07d033104839
    pub fn setsockopt( s: SOCKET, level: ::core::ffi::c_int, optname: ::core::ffi::c_int, optval: *const ::core::ffi::c_char, optlen: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // netshell-rust/src/types_i386.rs // gen:8afd014bab96
    pub fn socket( af: ::core::ffi::c_int, type_: ::core::ffi::c_int, protocol: ::core::ffi::c_int, ) -> SOCKET; // netshell-rust/src/types_i386.rs // gen:c85dde08eeaa
}
// ==== end port resolve ====

// ==== port resolve: cross-TU definitions (generated) ====
pub use crate::wininet::urlcache::CommitUrlCacheEntryW;
pub use crate::wininet::urlcache::CreateUrlCacheEntryW;
pub use crate::wininet::urlcache::DeleteUrlCacheEntryW;
pub use crate::wininet::utility::GetAddress;
pub use crate::wininet::urlcache::GetUrlCacheEntryInfoW;
pub use crate::wininet::http::HttpQueryInfoW;
pub use crate::wininet::internet::INET_QueryOption;
pub use crate::wininet::internet::INET_SetOption;
pub use crate::wininet::internet::INTERNET_AsyncCall;
pub use crate::wininet::internet::INTERNET_FindProxyForProtocol;
pub use crate::wininet::internet::INTERNET_GetLastError;
pub use crate::wininet::internet::INTERNET_GetResponseBuffer;
pub use crate::wininet::utility::INTERNET_SendCallback;
pub use crate::wininet::internet::INTERNET_SetLastError;
pub use crate::wininet::internet::InternetCombineUrlW;
pub use crate::wininet::internet::InternetCrackUrlW;
pub use crate::wininet::internet::InternetCreateUrlW;
pub use crate::wininet::internet::InternetQueryOptionW;
pub use crate::wininet::internet::InternetTimeToSystemTimeW;
pub use crate::wininet::netconnection::NETCON_GetCert;
pub use crate::wininet::netconnection::NETCON_GetCipherStrength;
pub use crate::wininet::netconnection::NETCON_is_alive;
pub use crate::wininet::netconnection::NETCON_recv;
pub use crate::wininet::netconnection::NETCON_secure_connect;
pub use crate::wininet::netconnection::NETCON_send;
pub use crate::wininet::netconnection::NETCON_set_timeout;
pub use crate::wininet::netconnection::NETCON_unload;
pub use crate::wininet::urlcache::ReadUrlCacheEntryStream;
pub use crate::wininet::urlcache::RetrieveUrlCacheEntryStreamW;
pub use crate::wininet::urlcache::UnlockUrlCacheEntryStream;
pub use crate::wininet::internet::WININET_AddRef;
pub use crate::wininet::internet::WININET_Release;
pub use crate::wininet::internet::alloc_async_task;
pub use crate::wininet::internet::alloc_object;
pub use crate::wininet::netconnection::close_netconn;
pub use crate::wininet::netconnection::create_netconn;
pub use crate::wininet::internet::create_req_file;
pub use crate::wininet::netconnection::free_netconn;
pub use crate::wininet::urlcache::free_urlcache;
pub use crate::wininet::internet::get_handle_object;
pub use crate::wininet::inflate::inflate;
pub use crate::wininet::inflate::inflateEnd;
pub use crate::wininet::inflate::inflateInit2;
pub use crate::wininet::urlcache::init_urlcache;
pub use crate::wininet::netconnection::init_winsock;
pub use crate::wininet::netconnection::is_valid_netconn;
pub use crate::wininet::internet::req_file_release;
pub use crate::wininet::netconnection::sock_recv;
pub use crate::wininet::netconnection::sock_send;
// ==== end cross-TU definitions ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, RtlUnicodeStringPrintf, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbLengthW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfExW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};
pub use conutils_h::{AnsiText, Binary, CON_STREAM, CON_STREAM_MODE, CON_WRITE_FUNC, ConInitStdStreams, ConInitStdStreamsAndMode, ConMsgPrintf, ConMsgPuts, ConPrintf, ConPrintfV, ConPuts, ConResMsgPrintf, ConResMsgPrintfEx, ConResPrintf, ConResPrintfEx, ConResPrintfV, ConResPuts, ConResPutsEx, ConSetThreadUILanguage, ConStdStreamsSetCacheCodePage, ConStreamGetOSHandle, ConStreamInit, ConStreamInitEx, ConStreamSetCacheCodePage, ConStreamSetMode, ConStreamSetOSHandle, ConStreamWrite, ConWrite, INVALID_CP, K32LoadStringW, PCON_STREAM, StdErr, StdIn, StdOut, UTF16Text, UTF8Text, WideText, csStdErr, csStdIn, csStdOut};
pub use winelist_rust::{list_add_after, list_add_before, list_add_head, list_add_tail, list_count, list_empty, list_head, list_init, list_move_head, list_move_tail, list_next, list_prev, list_remove, list_tail};

// ==== port facts: constants evaluated by clang from the C headers (generated -- `rustconv port resolve`) ====
pub const CERT_CHAIN_POLICY_SSL: LPCSTR = 0x4usize as LPCSTR; // clang, netconnection.c
pub const INTERNET_FLAG_TRANSFER_ASCII: i32 = 1; // clang, ftp.c
pub const INTERNET_FLAG_TRANSFER_BINARY: i32 = 2; // clang, internet.c
pub const SEC_E_INCOMPLETE_MESSAGE: HRESULT = 0x80090318_u32 as HRESULT; // clang, netconnection.c
pub const SEC_E_OK: HRESULT = 0; // clang, http.c
pub const SEC_I_CONTEXT_EXPIRED: HRESULT = 0x90317; // clang, netconnection.c
pub const SOCKET_ERROR: i32 = 0xFFFFFFFF_u32 as i32; // clang, netconnection.c
// ==== end port facts ====

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// HttpAuthInfo: c2rust, http.c
#[derive(Copy, Clone)]
#[repr(C)]
pub struct HttpAuthInfo {
    pub scheme: LPWSTR,
    pub cred: CredHandle,
    pub ctx: CtxtHandle,
    pub exp: TimeStamp,
    pub attr: ULONG,
    pub max_token: ULONG,
    pub auth_data: *mut ::core::ffi::c_void,
    pub auth_data_len: ::core::ffi::c_uint,
    pub finished: BOOL,
}
// IP_ADAPTER_ADDRESSES: c2rust, internet.c
pub type IP_ADAPTER_ADDRESSES = IP_ADAPTER_ADDRESSES_LH;
// TIMEVAL: c2rust, netconnection.c
pub type TIMEVAL = timeval;
// WSADATA: c2rust, netconnection.c
pub type WSADATA = WSAData;
// data_stream_vtbl_t: c2rust, http.c
#[derive(Copy, Clone)]
#[repr(C)]
pub struct data_stream_vtbl_t {
    pub end_of_data: Option<unsafe extern "C" fn(*mut data_stream_t, *mut http_request_t) -> BOOL>,
    pub read: Option<
        unsafe extern "C" fn(
            *mut data_stream_t,
            *mut http_request_t,
            *mut BYTE,
            DWORD,
            *mut DWORD,
            BOOL,
        ) -> DWORD,
    >,
    pub drain_content:
        Option<unsafe extern "C" fn(*mut data_stream_t, *mut http_request_t, BOOL) -> DWORD>,
    pub destroy: Option<unsafe extern "C" fn(*mut data_stream_t) -> ()>,
}
// ==== end port local types ====

// ==== port externs: C functions declared outside the island -- c2rust signature, clang calling convention (generated -- `rustconv port resolve`) ====
extern "C" {
    pub fn __wine_dbg_get_channel_flags(channel: *mut __wine_debug_channel) -> ::core::ffi::c_uchar; // http.c
    pub fn _scprintf(_Format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int; // http.c
    pub fn _snprintf(
        _Dest: *mut ::core::ffi::c_char,
        _Count: size_t,
        _Format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int; // http.c
    pub fn atoi(_Str: *const ::core::ffi::c_char) -> ::core::ffi::c_int; // ftp.c
    pub fn atol(_Str: *const ::core::ffi::c_char) -> ::core::ffi::c_long; // ftp.c
    pub fn ros_dbg_log(
        cls: __wine_debug_class,
        ch: *mut __wine_debug_channel,
        file: *const ::core::ffi::c_char,
        func: *const ::core::ffi::c_char,
        line: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int; // cookie.c
    pub fn sprintf(
        _Dest: *mut ::core::ffi::c_char,
        _Format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int; // cookie.c
    pub fn strcat(
        _Dest: *mut ::core::ffi::c_char,
        _Source: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char; // ftp.c
    pub fn strchr(
        _Str: *const ::core::ffi::c_char,
        _Val: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char; // cookie.c
    pub fn strcmp(
        _Str1: *const ::core::ffi::c_char,
        _Str2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int; // urlcache.c
    pub fn strcpy(
        _Dest: *mut ::core::ffi::c_char,
        _Source: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char; // internet.c
    pub fn strlen(_Str: *const ::core::ffi::c_char) -> size_t; // cookie.c
    pub fn strncmp(
        _Str1: *const ::core::ffi::c_char,
        _Str2: *const ::core::ffi::c_char,
        _MaxCount: size_t,
    ) -> ::core::ffi::c_int; // urlcache.c
    pub fn strtok(
        _Str: *mut ::core::ffi::c_char,
        _Delim: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char; // ftp.c
    pub fn system(_Command: *const ::core::ffi::c_char) -> ::core::ffi::c_int; // internet.c
    pub fn wcschr(_Str: *const wchar_t, _Ch: wchar_t) -> *mut ::core::ffi::c_ushort; // cookie.c
    pub fn wcsrchr(_Str: *const wchar_t, _Ch: wchar_t) -> *mut wchar_t; // dialogs.c
}
extern "system" {
    pub fn CertGetCertificateChain(
        hChainEngine: HCERTCHAINENGINE,
        pCertContext: PCCERT_CONTEXT,
        pTime: LPFILETIME,
        hAdditionalStore: HCERTSTORE,
        pChainPara: PCERT_CHAIN_PARA,
        dwFlags: DWORD,
        pvReserved: LPVOID,
        ppChainContext: *mut PCCERT_CHAIN_CONTEXT,
    ) -> BOOL; // netconnection.c
    pub fn CertNameToStrA(
        dwCertEncodingType: DWORD,
        pName: PCERT_NAME_BLOB,
        dwStrType: DWORD,
        psz: LPSTR,
        csz: DWORD,
    ) -> DWORD; // http.c
    pub fn CertVerifyCertificateChainPolicy(
        pszPolicyOID: LPCSTR,
        pChainContext: PCCERT_CHAIN_CONTEXT,
        pPolicyPara: PCERT_CHAIN_POLICY_PARA,
        pPolicyStatus: PCERT_CHAIN_POLICY_STATUS,
    ) -> BOOL; // netconnection.c
    pub fn WSAStartup(wVersionRequired: WORD, lpWSAData: LPWSADATA) -> ::core::ffi::c_int; // netconnection.c
    pub fn select(
        nfds: ::core::ffi::c_int,
        readfds: *mut fd_set,
        writefds: *mut fd_set,
        exceptfds: *mut fd_set,
        timeout: *const timeval,
    ) -> ::core::ffi::c_int; // ftp.c
}
pub use win32macros_rust::WINE_ERR as ERR; // sdk alias
pub use win32macros_rust::WINE_FIXME as FIXME; // sdk alias
pub use win32macros_rust::WINE_TRACE as TRACE; // sdk alias
pub use win32macros_rust::WINE_WARN as WARN; // sdk alias
pub use crate::prelude::_snprintf as snprintf; // sdk alias
pub use crate::prelude::memcpy as zmemcpy; // sdk alias
// ==== end port externs ====

// ==== port resolve: wine debug channels (generated) ====
pub type __wine_debug_class = ::core::ffi::c_int; // enum, wine/debug.h
#[repr(C)]
pub struct __wine_debug_channel { // wine/debug.h
    pub flags: ::core::ffi::c_uchar,
    pub name: [::core::ffi::c_char; 15],
}
pub static mut __wine_dbch_wininet: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x77\x69\x6e\x69\x6e\x65\x74\x00\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch___default: *mut __wine_debug_channel =
    unsafe { &raw mut __wine_dbch_wininet };
// ==== end wine debug channels ====

// ==== port macros: SDK header macros, lowered from the preprocessor's own expansion (generated -- re-run `rustconv port macros`) ====
#[macro_export] macro_rules! SecIsValidHandle { ($p0:expr $(,)?) => { ((((((((*(($p0) as PSecHandle)).dwLower != (((((-(1 as c_int))) as INT_PTR)) as ULONG_PTR)) as c_int)) as isize) != 0) && ((((((*(($p0) as PSecHandle)).dwUpper != (((((-(1 as c_int))) as INT_PTR)) as ULONG_PTR)) as c_int)) as isize) != 0)) as c_int) }; } // gen:5412af251053
#[macro_export] macro_rules! max { ($p0:expr, $p1:expr $(,)?) => { (if ((($p0 > $p1) as c_int)) as isize != 0 { $p0 } else { $p1 }) }; } // gen:29bb71d79dfd
#[macro_export] macro_rules! min { ($p0:expr, $p1:expr $(,)?) => { (if ((($p0 < $p1) as c_int)) as isize != 0 { $p0 } else { $p1 }) }; } // gen:fb1d8a90940a
pub const CERT_E_CN_NO_MATCH: HRESULT = ((0x800B010Fu32) as HRESULT); // gen:c9ae57fa321e
pub const E_INVALIDARG: HRESULT = ((0x80070057u32) as HRESULT); // gen:cd8a52171603
pub const E_OUTOFMEMORY: HRESULT = ((0x8007000Eu32) as HRESULT); // gen:98bee37aa995
pub const E_POINTER: HRESULT = ((0x80004003u32) as HRESULT); // gen:f72eeacc5d42
pub const HKEY_CURRENT_USER: HKEY = ((((((0x80000001u32) as LONG)) as LONG_PTR)) as HKEY); // gen:f003d9cba1a1
pub const LOCALE_INVARIANT: DWORD = ((((((((0x0) as USHORT)) as DWORD) << 16) | ((((((((((0x00) as USHORT)) as c_int) << 10) | ((((0x7f) as USHORT)) as c_int))) as USHORT)) as DWORD))) as DWORD); // gen:dde9a4be80d5
pub const LOCALE_SYSTEM_DEFAULT: DWORD = ((((((((0x0) as USHORT)) as DWORD) << 16) | ((((((((((0x02) as USHORT)) as c_int) << 10) | ((((0x00) as USHORT)) as c_int))) as USHORT)) as DWORD))) as DWORD); // gen:2e6e0be784d6
pub const LOCALE_USER_DEFAULT: DWORD = ((((((((0x0) as USHORT)) as DWORD) << 16) | ((((((((((0x01) as USHORT)) as c_int) << 10) | ((((0x00) as USHORT)) as c_int))) as USHORT)) as DWORD))) as DWORD); // gen:2d64a44f0c5a
pub const SEC_I_CONTINUE_NEEDED: HRESULT = ((0x00090312) as HRESULT); // gen:68d65f745599
pub const S_OK: HRESULT = ((0) as HRESULT); // gen:9969a2c48b97
pub use crate::{SecIsValidHandle, max, min};
// ==== end SDK header macros ====

// hand-edited, so kept out of the generated block below (generated_items.py); delete to regenerate
// dll/win32/wininet/internet.h:180: header-inline `WININET_find_data_WtoA`
#[allow(dead_code)]
#[inline]
pub unsafe fn WININET_find_data_WtoA(dataW: LPWIN32_FIND_DATAW, dataA: LPWIN32_FIND_DATAA) {
    (*dataA).dwFileAttributes = (*dataW).dwFileAttributes;
    (*dataA).ftCreationTime = (*dataW).ftCreationTime;
    (*dataA).ftLastAccessTime = (*dataW).ftLastAccessTime;
    (*dataA).ftLastWriteTime = (*dataW).ftLastWriteTime;
    (*dataA).nFileSizeHigh = (*dataW).nFileSizeHigh;
    (*dataA).nFileSizeLow = (*dataW).nFileSizeLow;
    (*dataA).dwReserved0 = (*dataW).dwReserved0;
    (*dataA).dwReserved1 = (*dataW).dwReserved1;
    WideCharToMultiByte(
        CP_ACP,
        0,
        (*dataW).cFileName.as_ptr(),
        -1,
        (*dataA).cFileName.as_mut_ptr(),
        core::mem::size_of_val(&(*dataA).cFileName) as ::core::ffi::c_int,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    );
    WideCharToMultiByte(
        CP_ACP,
        0,
        (*dataW).cAlternateFileName.as_ptr(),
        -1,
        (*dataA).cAlternateFileName.as_mut_ptr(),
        core::mem::size_of_val(&(*dataA).cAlternateFileName) as ::core::ffi::c_int,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    );
}
// hand-edited, so kept out of the generated block below (generated_items.py); delete to regenerate
// dll/win32/wininet/internet.h:134: header-inline `strdupAtoW`
#[allow(dead_code)]
#[inline]
pub unsafe fn strdupAtoW(str: *const ::core::ffi::c_char) -> *mut WCHAR {
    let mut ret: *mut WCHAR = core::ptr::null_mut();

    if !str.is_null() {
        let len: DWORD = MultiByteToWideChar(CP_ACP, 0, str, -1, core::ptr::null_mut(), 0) as DWORD;
        ret = malloc((len as usize) * core::mem::size_of::<WCHAR>()) as *mut WCHAR;
        if !ret.is_null() {
            MultiByteToWideChar(CP_ACP, 0, str, -1, ret, len as ::core::ffi::c_int);
        }
    }

    ret
}
// hand-edited, so kept out of the generated block below (generated_items.py); delete to regenerate
// dll/win32/wininet/internet.h:150: header-inline `strdupWtoA`
#[allow(dead_code)]
#[inline]
pub unsafe fn strdupWtoA(str: *const WCHAR) -> *mut ::core::ffi::c_char {
    let mut ret: *mut ::core::ffi::c_char = core::ptr::null_mut();

    if !str.is_null() {
        let size: DWORD = WideCharToMultiByte(
            CP_ACP,
            0,
            str,
            -1,
            core::ptr::null_mut(),
            0,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
        ) as DWORD;
        ret = malloc(size as usize) as *mut ::core::ffi::c_char;
        if !ret.is_null() {
            WideCharToMultiByte(
                CP_ACP,
                0,
                str,
                -1,
                ret,
                size as ::core::ffi::c_int,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
            );
        }
    }

    ret
}
// hand-edited, so kept out of the generated block below (generated_items.py); delete to regenerate
// dll/win32/wininet/internet.h:112: header-inline `strndupAtoW`
#[allow(dead_code)]
#[inline]
pub unsafe fn strndupAtoW(str: *const ::core::ffi::c_char, mut len_a: ::core::ffi::c_int, len_w: *mut DWORD) -> *mut WCHAR {
    let mut ret: *mut WCHAR = core::ptr::null_mut();

    if !str.is_null() {
        if len_a < 0 {
            len_a = strlen(str) as ::core::ffi::c_int;
        } else if len_a > 0 {
            len_a = strnlen(str, len_a as usize) as ::core::ffi::c_int;
        }
        let len = MultiByteToWideChar(CP_ACP, 0, str, len_a, core::ptr::null_mut(), 0) as usize;
        ret = malloc((len + 1) * core::mem::size_of::<WCHAR>()) as *mut WCHAR;
        if !ret.is_null() {
            MultiByteToWideChar(CP_ACP, 0, str, len_a, ret, len as ::core::ffi::c_int);
            *ret.add(len) = 0;
            *len_w = len as DWORD;
        }
    }

    ret
}
// hand-edited, so kept out of the generated block below (generated_items.py); delete to regenerate
// dll/win32/wininet/internet.h:169: header-inline `substr`
#[allow(dead_code)]
#[inline]
pub unsafe fn substr(str: *const WCHAR, len: size_t) -> substr_t {
    substr_t { str_: str, len: len }
}

// ==== port macros: the module's own C macros (generated -- `rustconv port macros`) ====
// dll/win32/wininet/inflate.c:57: #define DO1(buf, i) {adler += (buf)[i]; sum2 += adler;} // gen:30b5b1e78d88
#[allow(unused_macros)]
macro_rules! DO1 {
    ($buf:expr, $i:expr $(,)?) => {{
        adler += ($buf)[$i];
        sum2 += adler;
    }};
}
#[allow(unused_imports)]
pub(crate) use DO1;
// dll/win32/wininet/inflate.c:61: #define DO16(buf) DO8(buf,0); DO8(buf,8); // gen:713c3dd87cd6
#[allow(unused_macros)]
macro_rules! DO16 {
    ($buf:expr $(,)?) => {{
        DO8!($buf, 0);
        DO8!($buf, 8);
    }};
}
#[allow(unused_imports)]
pub(crate) use DO16;
// dll/win32/wininet/inflate.c:58: #define DO2(buf, i) DO1(buf,i); DO1(buf,i+1); // gen:1a87fe1336bb
#[allow(unused_macros)]
macro_rules! DO2 {
    ($buf:expr, $i:expr $(,)?) => {{
        DO1!($buf, $i);
        DO1!($buf, ::win32macros_rust::c_arith::c_add(($i), 1i32));
    }};
}
#[allow(unused_imports)]
pub(crate) use DO2;
// dll/win32/wininet/inflate.c:59: #define DO4(buf, i) DO2(buf,i); DO2(buf,i+2); // gen:9139a578599a
#[allow(unused_macros)]
macro_rules! DO4 {
    ($buf:expr, $i:expr $(,)?) => {{
        DO2!($buf, $i);
        DO2!($buf, ::win32macros_rust::c_arith::c_add(($i), 2i32));
    }};
}
#[allow(unused_imports)]
pub(crate) use DO4;
// dll/win32/wininet/inflate.c:60: #define DO8(buf, i) DO4(buf,i); DO4(buf,i+4); // gen:eb76c22cd9fc
#[allow(unused_macros)]
macro_rules! DO8 {
    ($buf:expr, $i:expr $(,)?) => {{
        DO4!($buf, $i);
        DO4!($buf, ::win32macros_rust::c_arith::c_add(($i), 4i32));
    }};
}
#[allow(unused_imports)]
pub(crate) use DO8;
// dll/win32/wininet/urlcache.c:92: #define DWORD_ALIGN(x) ( (DWORD)(((DWORD)(x)+sizeof(DWORD)-1)/sizeof(DWORD))*sizeof(DWORD) ) // gen:1dd0911ba074
#[allow(unused_macros)]
macro_rules! DWORD_ALIGN {
    ($x:expr $(,)?) => {(
        ((((($x) as DWORD) + (core::mem::size_of::<DWORD>() as DWORD) - 1)
            / (core::mem::size_of::<DWORD>() as DWORD))
            * (core::mem::size_of::<DWORD>() as DWORD))
    )};
}
#[allow(unused_imports)]
pub(crate) use DWORD_ALIGN;
// dll/win32/wininet/urlcache.c:68: #define FILE_SIZE(blocks) ((blocks) * BLOCKSIZE + ENTRY_START_OFFSET) // gen:a46955486450
#[allow(unused_macros)]
macro_rules! FILE_SIZE {
    ($blocks:expr $(,)?) => {(
        (::win32macros_rust::c_arith::c_add(::win32macros_rust::c_arith::c_mul(($blocks), BLOCKSIZE), ENTRY_START_OFFSET))
    )};
}
#[allow(unused_imports)]
pub(crate) use FILE_SIZE;
// dll/win32/wininet/inflate.c:63: #define MOD(a) a %= BASE // gen:77bcc4d29b0c
#[allow(unused_macros)]
macro_rules! MOD {
    ($a:expr $(,)?) => {{
        $a %= BASE;
    }};
}
#[allow(unused_imports)]
pub(crate) use MOD;
// dll/win32/wininet/inflate.c:64: #define MOD28(a) a %= BASE // gen:4da8ee2f0ac1
#[allow(unused_macros)]
macro_rules! MOD28 {
    ($a:expr $(,)?) => {{
        $a %= BASE;
    }};
}
#[allow(unused_imports)]
pub(crate) use MOD28;
// dll/win32/wininet/inflate.c:38: #define Tracev(x)  // gen:bc60bf07a6b5
#[allow(unused_macros)]
macro_rules! Tracev {
    ($x:expr $(,)?) => {{}};
}
#[allow(unused_imports)]
pub(crate) use Tracev;
// dll/win32/wininet/inflate.c:39: #define Tracevv(x)  // gen:9c1d1d851057
#[allow(unused_macros)]
macro_rules! Tracevv {
    ($x:expr $(,)?) => {{}};
}
#[allow(unused_imports)]
pub(crate) use Tracevv;
// dll/win32/wininet/inflate.c:44: #define ZALLOC(strm, items, size) (*((strm)->zalloc))((strm)->opaque, (items), (size)) // gen:0ed3754b9305
#[allow(unused_macros)]
macro_rules! ZALLOC {
    ($strm:expr, $items:expr, $size:expr $(,)?) => {(
        ((*$strm).zalloc.unwrap_unchecked())((*$strm).opaque, ($items), ($size))
    )};
}
#[allow(unused_imports)]
pub(crate) use ZALLOC;
// dll/win32/wininet/inflate.c:46: #define ZFREE(strm, addr) (*((strm)->zfree))((strm)->opaque, (voidpf)(addr)) // gen:9a2a97c32c65
#[allow(unused_macros)]
macro_rules! ZFREE {
    ($strm:expr, $addr:expr $(,)?) => {(
        ((*$strm).zfree.unwrap_unchecked())((*$strm).opaque, ($addr) as voidpf)
    )};
}
#[allow(unused_imports)]
pub(crate) use ZFREE;
// dll/win32/wininet/internet.h:417: header-inline `req_file_addref` // gen:39231a75707a
#[allow(dead_code)]
#[inline]
pub unsafe fn req_file_addref(req_file: *mut req_file_t) -> *mut req_file_t {
    InterlockedIncrement(&mut (*req_file).ref_);
    req_file
}
// dll/win32/wininet/internet.h:91: header-inline `strndupW` // gen:98a073f34450
#[allow(dead_code)]
#[inline]
pub unsafe fn strndupW(str: *const WCHAR, max_len: UINT) -> *mut WCHAR {
    if str.is_null() {
        return core::ptr::null_mut();
    }

    let mut len: UINT = 0;
    while len < max_len {
        if *str.add(len as usize) == 0 {
            break;
        }
        len += 1;
    }

    let ret = malloc(core::mem::size_of::<WCHAR>() * ((len as usize) + 1)) as *mut WCHAR;
    if !ret.is_null() {
        memcpy(
            ret as *mut core::ffi::c_void,
            str as *const core::ffi::c_void,
            core::mem::size_of::<WCHAR>() * (len as usize),
        );
        *ret.add(len as usize) = 0;
    }

    ret
}
// dll/win32/wininet/internet.h:175: header-inline `substrz` // gen:8ce77a86eda6
#[allow(dead_code)]
#[inline]
pub unsafe fn substrz(str: *const WCHAR) -> substr_t {
    substr(str, lstrlenW(str) as size_t)
}
// ==== end port macros ====
