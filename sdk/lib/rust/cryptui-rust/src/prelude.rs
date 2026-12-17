//! cryptui-rust prelude — the single import surface the translated modules use.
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
pub const CERT_CONFIDENCE_SIG: u32 = 268435456; // crypt32-rust/src/types_amd64.rs // gen:0cb7182d1507
pub const CERT_CONFIDENCE_TIME: u32 = 16777216; // crypt32-rust/src/types_amd64.rs // gen:4243a202a88b
pub const CERT_CONFIDENCE_TIMENEST: u32 = 1048576; // crypt32-rust/src/types_amd64.rs // gen:afc2cbcbc943
pub const DVASPECT_CONTENT: DWORD = 1; // acppage-rust/src/prelude.rs // gen:1b9ff62c6837
pub const HLNF_OPENINNEWWINDOW: __WIDL_hlink_generated_name_0000001D = __WIDL_hlink_generated_name_0000001D_HLNF_OPENINNEWWINDOW; // island enum // gen:ad8a4383af4c
pub const TYMED_GDI: tagTYMED = tagTYMED_TYMED_GDI; // island enum // gen:c95301a4859f
pub const WTD_CHOICE_CERT: u32 = 5; // crypt32-rust/src/types_amd64.rs // gen:c1128c168426
pub const WTD_REVOCATION_CHECK_CHAIN: u32 = 64; // crypt32-rust/src/types_amd64.rs // gen:f6812575e4d8
pub const WTD_REVOCATION_CHECK_CHAIN_EXCLUDE_ROOT: u32 = 128; // crypt32-rust/src/types_amd64.rs // gen:781b2d8a49b9
pub const WTD_REVOCATION_CHECK_END_CERT: u32 = 32; // crypt32-rust/src/types_amd64.rs // gen:1db438936c12
pub const WTD_STATEACTION_CLOSE: u32 = 2; // crypt32-rust/src/types_amd64.rs // gen:cd40a3842a4e
pub const WTD_STATEACTION_VERIFY: u32 = 1; // crypt32-rust/src/types_amd64.rs // gen:06480d186fea
pub const WTD_UI_NONE: u32 = 2; // crypt32-rust/src/types_amd64.rs // gen:ed73f1453687
extern "C" {
    pub fn calloc(_NumOfElements: usize, _SizeOfElements: usize) -> *mut ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:ac9fcfaa03b4
    pub fn free(_Memory: *mut ::core::ffi::c_void); // tftpd-rust/src/types_i386.rs // gen:129efe726342
    pub fn isdigit(c: i32) -> i32; // arp-rust/src/prelude.rs // gen:98c05ad9bc93
    pub fn malloc(_Size: usize) -> *mut ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:0a85876e0f04
    pub fn realloc(_Memory: *mut ::core::ffi::c_void, _NewSize: usize) -> *mut ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:005a307f30f1
    pub fn ros_dbg_log( cls: ::core::ffi::c_uint, ch: *mut __wine_debug_channel, file: *const ::core::ffi::c_char, func: *const ::core::ffi::c_char, line: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ... ) -> ::core::ffi::c_int; // winegdi-rust/src/types_i386.rs // gen:3291f684b033
    pub fn strchr( _Str: *const ::core::ffi::c_char, _Val: ::core::ffi::c_int, ) -> *const ::core::ffi::c_char; // tftpd-rust/src/types_i386.rs // gen:7dc86cb66122
    pub fn strcmp( _Str1: *const ::core::ffi::c_char, _Str2: *const ::core::ffi::c_char, ) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs // gen:a2142618ede5
    pub fn strcpy( _Dest: *mut ::core::ffi::c_char, _Source: *const ::core::ffi::c_char, ) -> *mut ::core::ffi::c_char; // tftpd-rust/src/types_i386.rs // gen:754d59edd197
    pub fn strlen(_Str: *const ::core::ffi::c_char) -> usize; // tftpd-rust/src/types_i386.rs // gen:94aae5f3c72f
    #[link_name = "_snwprintf"]
    pub fn swprintf(s: *mut u16, n: usize, fmt: *const u16, ...) -> c_int; // comdlg32-rust/src/prelude.rs // gen:190a2356c9e8
    pub fn wcslen(_Str: *const u16) -> usize; // tftpd-rust/src/types_i386.rs // gen:9965a43d4532
    pub fn wcsrchr(_Str: *const u16, _Ch: u16) -> *const u16; // tftpd-rust/src/types_i386.rs // gen:189ab473992d
}
extern "system" {
    pub fn CertAddCRLContextToStore( hCertStore: *mut ::core::ffi::c_void, pCrlContext: PCCRL_CONTEXT, dwAddDisposition: DWORD, ppStoreContext: *mut PCCRL_CONTEXT, ) -> BOOL; // certmgr-rust/src/types_i386.rs // gen:e2d634d18962
    pub fn CertAddCTLContextToStore( hCertStore: *mut ::core::ffi::c_void, pCtlContext: PCCTL_CONTEXT, dwAddDisposition: DWORD, ppStoreContext: *mut PCCTL_CONTEXT, ) -> BOOL; // certmgr-rust/src/types_i386.rs // gen:a2ce972a82ef
    pub fn CertAddCertificateContextToStore( hCertStore: *mut ::core::ffi::c_void, pCertContext: PCCERT_CONTEXT, dwAddDisposition: DWORD, ppStoreContext: *mut PCCERT_CONTEXT, ) -> BOOL; // certmgr-rust/src/types_i386.rs // gen:efc406215299
    pub fn CertAddStoreToCollection( hCollectionStore: *mut ::core::ffi::c_void, hSiblingStore: *mut ::core::ffi::c_void, dwUpdateFlags: DWORD, dwPriority: DWORD, ) -> BOOL; // certmgr-rust/src/types_i386.rs // gen:8ea879b5c551
    pub fn CertCloseStore(hCertStore: *mut ::core::ffi::c_void, dwFlags: DWORD) -> BOOL; // certmgr-rust/src/types_i386.rs // gen:c19930dc87be
    pub fn CertCreateCertificateChainEngine( pConfig: PCERT_CHAIN_ENGINE_CONFIG, phChainEngine: *mut HCERTCHAINENGINE, ) -> BOOL; // certmgr-rust/src/types_i386.rs // gen:6e0a3bef908f
    pub fn CertDeleteCertificateFromStore(pCertContext: PCCERT_CONTEXT) -> BOOL; // certmgr-rust/src/types_i386.rs // gen:edbca1946c20
    pub fn CertDuplicateCertificateContext(pCertContext: PCCERT_CONTEXT) -> PCCERT_CONTEXT; // certmgr-rust/src/types_i386.rs // gen:d94e1bef0026
    pub fn CertEnumCRLsInStore( hCertStore: *mut ::core::ffi::c_void, pPrevCrlContext: PCCRL_CONTEXT, ) -> PCCRL_CONTEXT; // certmgr-rust/src/types_i386.rs // gen:e2e06fe0d1c7
    pub fn CertEnumCTLsInStore( hCertStore: *mut ::core::ffi::c_void, pPrevCtlContext: PCCTL_CONTEXT, ) -> PCCTL_CONTEXT; // certmgr-rust/src/types_i386.rs // gen:dcaf2b4bcfa8
    pub fn CertEnumCertificatesInStore( hCertStore: *mut ::core::ffi::c_void, pPrev: PCCERT_CONTEXT, ) -> PCCERT_CONTEXT; // certmgr-rust/src/types_i386.rs // gen:75f2a7b0c256
    pub fn CertEnumSystemStore( dwFlags: DWORD, pvSystemStoreLocationPara: *mut ::core::ffi::c_void, pvArg: *mut ::core::ffi::c_void, pfnEnum: PFN_CERT_ENUM_SYSTEM_STORE, ) -> BOOL; // certmgr-rust/src/types_i386.rs // gen:ab84990caefd
    pub fn CertFindExtension( pszObjId: LPCSTR, cExtensions: DWORD, rgExtensions: *mut CERT_EXTENSION, ) -> PCERT_EXTENSION; // certmgr-rust/src/types_i386.rs // gen:008c725cb9a6
    pub fn CertFreeCRLContext(pCrlContext: PCCRL_CONTEXT) -> BOOL; // certmgr-rust/src/types_i386.rs // gen:5b290cb9091f
    pub fn CertFreeCTLContext(pCtlContext: PCCTL_CONTEXT) -> BOOL; // certmgr-rust/src/types_i386.rs // gen:4457f6b5acbe
    pub fn CertFreeCertificateChain(pChainContext: PCCERT_CHAIN_CONTEXT); // certmgr-rust/src/types_i386.rs // gen:9894dea18408
    pub fn CertFreeCertificateChainEngine(hChainEngine: HCERTCHAINENGINE); // certmgr-rust/src/types_i386.rs // gen:0fe016164dac
    pub fn CertFreeCertificateContext(pCertContext: PCCERT_CONTEXT) -> BOOL; // certmgr-rust/src/types_i386.rs // gen:887c8174b71f
    pub fn CertGetCertificateChain( hChainEngine: HCERTCHAINENGINE, pCertContext: PCCERT_CONTEXT, pTime: LPFILETIME, hAdditionalStore: *mut ::core::ffi::c_void, pChainPara: PCERT_CHAIN_PARA, dwFlags: DWORD, pvReserved: LPVOID, ppChainContext: *mut PCCERT_CHAIN_CONTEXT, ) -> BOOL; // certmgr-rust/src/types_i386.rs // gen:6d1657a41da8
    pub fn CertGetCertificateContextProperty( pCertContext: PCCERT_CONTEXT, dwPropId: DWORD, pvData: *mut ::core::ffi::c_void, pcbData: *mut DWORD, ) -> BOOL; // certmgr-rust/src/types_i386.rs // gen:15b8f10ccef6
    pub fn CertGetEnhancedKeyUsage( pCertContext: PCCERT_CONTEXT, dwFlags: DWORD, pUsage: PCERT_ENHKEY_USAGE, pcbUsage: *mut DWORD, ) -> BOOL; // certmgr-rust/src/types_i386.rs // gen:32c929585fba
    pub fn CertGetNameStringW( pCertContext: PCCERT_CONTEXT, dwType: DWORD, dwFlags: DWORD, pvTypePara: *mut ::core::ffi::c_void, pszNameString: LPWSTR, cchNameString: DWORD, ) -> DWORD; // certmgr-rust/src/types_i386.rs // gen:ad87845c8fe9
    pub fn CertGetPublicKeyLength( dwCertEncodingType: DWORD, pPublicKey: PCERT_PUBLIC_KEY_INFO, ) -> DWORD; // certmgr-rust/src/types_i386.rs // gen:c539c733d51d
    pub fn CertGetStoreProperty( hCertStore: *mut ::core::ffi::c_void, dwPropId: DWORD, pvData: *mut ::core::ffi::c_void, pcbData: *mut DWORD, ) -> BOOL; // certmgr-rust/src/types_i386.rs // gen:607aecd58f95
    pub fn CertGetValidUsages( cCerts: DWORD, rghCerts: *mut PCCERT_CONTEXT, cNumOIDs: *mut ::core::ffi::c_int, rghOIDs: *mut LPSTR, pcbOIDs: *mut DWORD, ) -> BOOL; // certmgr-rust/src/types_i386.rs // gen:c129e5c3a441
    pub fn CertNameToStrW( dwCertEncodingType: DWORD, pName: PCERT_NAME_BLOB, dwStrType: DWORD, psz: LPWSTR, csz: DWORD, ) -> DWORD; // certmgr-rust/src/types_i386.rs // gen:65b852c935d8
    pub fn CertOpenStore( lpszStoreProvider: LPCSTR, dwEncodingType: DWORD, hCryptProv: HCRYPTPROV_LEGACY, dwFlags: DWORD, pvPara: *const ::core::ffi::c_void, ) -> HCERTSTORE; // certmgr-rust/src/types_i386.rs // gen:290133c143d3
    pub fn CertOpenSystemStoreW( hProv: HCRYPTPROV_LEGACY, szSubSystemProtocol: LPCWSTR, ) -> HCERTSTORE; // certmgr-rust/src/types_i386.rs // gen:cb7b603e119b
    pub fn CertRDNValueToStrW( dwValueType: DWORD, pValue: PCERT_RDN_VALUE_BLOB, psz: LPWSTR, csz: DWORD, ) -> DWORD; // certmgr-rust/src/types_i386.rs // gen:8c7fca28a4ac
    pub fn CertSaveStore( hCertStore: *mut ::core::ffi::c_void, dwEncodingType: DWORD, dwSaveAs: DWORD, dwSaveTo: DWORD, pvSaveToPara: *mut ::core::ffi::c_void, dwFlags: DWORD, ) -> BOOL; // certmgr-rust/src/types_i386.rs // gen:cb43667cd819
    pub fn CertSetCertificateContextProperty( pCertContext: PCCERT_CONTEXT, dwPropId: DWORD, dwFlags: DWORD, pvData: *const ::core::ffi::c_void, ) -> BOOL; // certmgr-rust/src/types_i386.rs // gen:b97ce70ca55c
    pub fn CertSetEnhancedKeyUsage( pCertContext: PCCERT_CONTEXT, pUsage: PCERT_ENHKEY_USAGE, ) -> BOOL; // certmgr-rust/src/types_i386.rs // gen:f157528f2263
    pub fn CloseHandle(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:4a43278b42fd
    pub fn CompareFileTime(arg1: *const FILETIME, arg2: *const FILETIME) -> LONG; // aclui-rust/src/types_i386.rs // gen:01018ee28ba8
    pub fn CreateBindCtx(reserved: DWORD, ppbc: *mut LPBC) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:1679e744220f
    pub fn CreateFileW( arg1: LPCWSTR, arg2: DWORD, arg3: DWORD, arg4: LPSECURITY_ATTRIBUTES, arg5: DWORD, arg6: DWORD, arg7: HANDLE, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:90b2fdf62411
    pub fn CreateFontW( arg1: ::core::ffi::c_int, arg2: ::core::ffi::c_int, arg3: ::core::ffi::c_int, arg4: ::core::ffi::c_int, arg5: ::core::ffi::c_int, arg6: DWORD, arg7: DWORD, arg8: DWORD, arg9: DWORD, arg10: DWORD, arg11: DWORD, arg12: DWORD, arg13: DWORD, arg14: LPCWSTR, ) -> HFONT; // aclui-rust/src/types_i386.rs // gen:ec3a0ffd152a
    pub fn CryptAcquireContextW( arg1: *mut HCRYPTPROV, arg2: LPCWSTR, arg3: LPCWSTR, arg4: DWORD, arg5: DWORD, ) -> BOOL; // certmgr-rust/src/types_i386.rs // gen:0ceba5272b81
    pub fn CryptBinaryToStringA( pbBinary: *const BYTE, cbBinary: DWORD, dwFlags: DWORD, pszString: LPSTR, pcchString: *mut DWORD, ) -> BOOL; // certmgr-rust/src/types_i386.rs // gen:d48e4245b78c
    pub fn CryptDecodeObjectEx( dwCertEncodingType: DWORD, lpszStructType: LPCSTR, pbEncoded: *const BYTE, cbEncoded: DWORD, dwFlags: DWORD, pDecodePara: PCRYPT_DECODE_PARA, pvStructInfo: *mut ::core::ffi::c_void, pcbStructInfo: *mut DWORD, ) -> BOOL; // certmgr-rust/src/types_i386.rs // gen:0faf914b4367
    pub fn CryptDestroyKey(arg1: HCRYPTKEY) -> BOOL; // certmgr-rust/src/types_i386.rs // gen:7145457187d9
    pub fn CryptFindLocalizedName(pwszCryptName: LPCWSTR) -> LPCWSTR; // certmgr-rust/src/types_i386.rs // gen:4b36f01042e3
    pub fn CryptFindOIDInfo( dwKeyType: DWORD, pvKey: *mut ::core::ffi::c_void, dwGroupId: DWORD, ) -> PCCRYPT_OID_INFO; // certmgr-rust/src/types_i386.rs // gen:adedae01dc2f
    pub fn CryptFormatObject( dwCertEncodingType: DWORD, dwFormatType: DWORD, dwFormatStrType: DWORD, pFormatStruct: *mut ::core::ffi::c_void, lpszStructType: LPCSTR, pbEncoded: *const BYTE, cbEncoded: DWORD, pbFormat: *mut ::core::ffi::c_void, pcbFormat: *mut DWORD, ) -> BOOL; // certmgr-rust/src/types_i386.rs // gen:6bdfab8f362c
    pub fn CryptGetKeyParam( hKey: HCRYPTKEY, dwParam: DWORD, pbData: *mut BYTE, pdwDataLen: *mut DWORD, dwFlags: DWORD, ) -> BOOL; // certmgr-rust/src/types_i386.rs // gen:6b2b59359850
    pub fn CryptGetUserKey(arg1: HCRYPTPROV, arg2: DWORD, arg3: *mut HCRYPTKEY) -> BOOL; // certmgr-rust/src/types_i386.rs // gen:bdfd318510dd
    pub fn CryptQueryObject( dwObjectType: DWORD, pvObject: *const ::core::ffi::c_void, dwExpectedContentTypeFlags: DWORD, dwExpectedFormatTypeFlags: DWORD, dwFlags: DWORD, pdwMsgAndCertEncodingType: *mut DWORD, pdwContentType: *mut DWORD, pdwFormatType: *mut DWORD, phCertStore: *mut HCERTSTORE, phMsg: *mut HCRYPTMSG, ppvContext: *mut *const ::core::ffi::c_void, ) -> BOOL; // certmgr-rust/src/types_i386.rs // gen:8dda2ba15122
    pub fn CryptReleaseContext(arg1: HCRYPTPROV, arg2: DWORD) -> BOOL; // certmgr-rust/src/types_i386.rs // gen:0aaa90eb3672
    pub fn CryptSetProvParam(arg1: HCRYPTPROV, arg2: DWORD, arg3: *const BYTE, arg4: DWORD) -> BOOL; // certmgr-rust/src/types_i386.rs // gen:c7a06ad85705
    pub fn DeleteObject(arg1: HGDIOBJ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:000f9d795415
    pub fn DialogBoxParamW( arg1: HINSTANCE, arg2: LPCWSTR, arg3: HWND, arg4: DLGPROC, arg5: LPARAM, ) -> INT_PTR; // aclui-rust/src/types_i386.rs // gen:ff91da798971
    pub fn DisableThreadLibraryCalls(arg1: HMODULE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:111127023c7f
    pub fn EnableWindow(arg1: HWND, arg2: BOOL) -> BOOL; // aclui-rust/src/types_i386.rs // gen:8d3790002bb6
    pub fn EndDialog(arg1: HWND, arg2: INT_PTR) -> BOOL; // aclui-rust/src/types_i386.rs // gen:0772d2cbe8ed
    pub fn EnumChildWindows(arg1: HWND, arg2: WNDENUMPROC, arg3: LPARAM) -> BOOL; // aclui-rust/src/types_i386.rs // gen:15c6f8ba6002
    pub fn FileTimeToSystemTime(arg1: *const FILETIME, arg2: LPSYSTEMTIME) -> BOOL; // aclui-rust/src/types_i386.rs // gen:ad07598c9e6d
    pub fn FormatMessageW( dwFlags: DWORD, lpSource: LPCVOID, dwMessageId: DWORD, dwLanguageId: DWORD, lpBuffer: LPWSTR, nSize: DWORD, Arguments: *mut va_list, ) -> DWORD; // aclui-rust/src/types_i386.rs // gen:a7412a9e388e
    pub fn FreeLibrary(arg1: HMODULE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:fcc80d36382e
    pub fn GetClassLongW(arg1: HWND, arg2: ::core::ffi::c_int) -> DWORD; // aclui-rust/src/types_i386.rs // gen:d1496522fca9
    pub fn GetDC(arg1: HWND) -> HDC; // aclui-rust/src/types_i386.rs // gen:39c5b894d19a
    pub fn GetDateFormatW( arg1: LCID, arg2: DWORD, arg3: *const SYSTEMTIME, arg4: LPCWSTR, arg5: LPWSTR, arg6: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:e5a81696b92f
    pub fn GetDeviceCaps(arg1: HDC, arg2: ::core::ffi::c_int) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:6d490a0cfd9b
    pub fn GetDlgItem(arg1: HWND, arg2: ::core::ffi::c_int) -> HWND; // aclui-rust/src/types_i386.rs // gen:102d2f98c4f8
    pub fn GetLastError() -> DWORD; // aclui-rust/src/types_i386.rs // gen:50e246193424
    pub fn GetLocaleInfoW( Locale: LCID, LCType: LCTYPE, lpLCData: LPWSTR, cchData: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:89449470c118
    pub fn GetOpenFileNameW(arg1: LPOPENFILENAMEW) -> BOOL; // desk-rust/src/types_i386.rs // gen:21ae51e78a6e
    pub fn GetParent(arg1: HWND) -> HWND; // aclui-rust/src/types_i386.rs // gen:b32eec491703
    pub fn GetProcessHeap() -> HANDLE; // aclui-rust/src/types_i386.rs // gen:8b50fa1e44f3
    pub fn GetSaveFileNameW(arg1: LPOPENFILENAMEW) -> BOOL; // desk-rust/src/types_i386.rs // gen:818d5208a0f6
    #[cfg_attr(target_arch = "x86", link_name = "GetWindowLongW")]
    pub fn GetWindowLongPtrW(hWnd: HWND, nIndex: INT) -> LONG_PTR; // charmap-rust/src/prelude.rs // gen:79545aae4953
    pub fn GetWindowRect(arg1: HWND, arg2: LPRECT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:c643e52829aa
    pub fn HeapFree(arg1: HANDLE, arg2: DWORD, arg3: PVOID) -> BOOL; // aclui-rust/src/types_i386.rs // gen:cd40b76d9b6b
    pub fn HlinkSimpleNavigateToString(szTarget: LPCWSTR, szLocation: LPCWSTR, szTargetFrameName: LPCWSTR, pUnk: *mut IUnknown, pbc: *mut IBindCtx, pbsc: *mut IBindStatusCallback, grfHLNF: DWORD, dwReserved: DWORD,) -> HRESULT; // urlmon-rust/src/urlmon/umon.rs // gen:e0586881f68a
    pub fn ImageList_AddMasked( himl: HIMAGELIST, hbmImage: HBITMAP, crMask: COLORREF, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:53c572488fc3
    pub fn ImageList_Create( cx: ::core::ffi::c_int, cy: ::core::ffi::c_int, flags: UINT, cInitial: ::core::ffi::c_int, cGrow: ::core::ffi::c_int, ) -> HIMAGELIST; // aclui-rust/src/types_i386.rs // gen:df417a9da654
    pub fn ImageList_Destroy(himl: HIMAGELIST) -> BOOL; // aclui-rust/src/types_i386.rs // gen:70aa3175c1d5
    pub fn ImageList_SetBkColor(himl: HIMAGELIST, clrBk: COLORREF) -> COLORREF; // aclui-rust/src/types_i386.rs // gen:420859ee8077
    pub fn IsDlgButtonChecked(arg1: HWND, arg2: ::core::ffi::c_int) -> UINT; // aclui-rust/src/types_i386.rs // gen:0cb563261327
    pub fn LoadBitmapW(arg1: HINSTANCE, arg2: LPCWSTR) -> HBITMAP; // aclui-rust/src/types_i386.rs // gen:acaecfe97ea7
    pub fn LoadImageW( hInst: HINSTANCE, name: LPCWSTR, type_: UINT, cx: ::core::ffi::c_int, cy: ::core::ffi::c_int, fuLoad: UINT, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:b8f760afa374
    pub fn LoadLibraryW(arg1: LPCWSTR) -> HINSTANCE; // aclui-rust/src/types_i386.rs // gen:5bdbdeebfcb7
    pub fn LoadStringW( hInstance: HINSTANCE, uID: UINT, lpBuffer: LPWSTR, cchBufferMax: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:cb1bdfb02278
    pub fn LocalFree(arg1: HLOCAL) -> HLOCAL; // aclui-rust/src/types_i386.rs // gen:7fcc067b765c
    pub fn MapWindowPoints( hWndFrom: HWND, hWndTo: HWND, lpPoints: LPPOINT, cPoints: UINT, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:9c84986486a6
    pub fn MessageBoxW( hWnd: HWND, lpText: LPCWSTR, lpCaption: LPCWSTR, uType: UINT, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:b02599d26998
    pub fn MulDiv( arg1: ::core::ffi::c_int, arg2: ::core::ffi::c_int, arg3: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:eaeee7dbe282
    pub fn MultiByteToWideChar( arg1: UINT, arg2: DWORD, arg3: LPCSTR, arg4: ::core::ffi::c_int, arg5: LPWSTR, arg6: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:364345b52ec2
    pub fn OleCreateDefaultHandler( clsid: *const CLSID, pUnkOuter: LPUNKNOWN, riid: *const IID, ppvObj: *mut LPVOID, ) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:63a30c9bb27c
    pub fn PFXExportCertStore( hStore: *mut ::core::ffi::c_void, pPFX: *mut CRYPT_DATA_BLOB, szPassword: LPCWSTR, dwFlags: DWORD, ) -> BOOL; // certmgr-rust/src/types_i386.rs // gen:0b66cfeb9844
    pub fn PostMessageW(arg1: HWND, arg2: UINT, arg3: WPARAM, arg4: LPARAM) -> BOOL; // aclui-rust/src/types_i386.rs // gen:0a9a5cfcc4a2
    pub fn PropertySheetW(arg1: LPCPROPSHEETHEADERW) -> INT_PTR; // aclui-rust/src/types_i386.rs // gen:55894021f757
    pub fn RegCloseKey(hKey: HKEY) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:d83c13224bef
    pub fn RegCreateKeyExW( hKey: HKEY, lpSubKey: LPCWSTR, Reserved: DWORD, lpClass: LPWSTR, dwOptions: DWORD, samDesired: REGSAM, lpSecurityAttributes: LPSECURITY_ATTRIBUTES, phkResult: PHKEY, lpdwDisposition: PDWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:987a8cb30309
    pub fn RegDeleteValueA(arg1: HKEY, arg2: LPCSTR) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:cc889005a0ac
    pub fn RegQueryValueExA( hKey: HKEY, lpValueName: LPCSTR, lpReserved: LPDWORD, lpType: LPDWORD, lpData: LPBYTE, lpcbData: LPDWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:6bcb7f4421b5
    pub fn RegSetValueExA( hKey: HKEY, lpValueName: LPCSTR, Reserved: DWORD, dwType: DWORD, lpData: *const BYTE, cbData: DWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:dc4e7a64bf23
    pub fn ReleaseDC(arg1: HWND, arg2: HDC) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:0952239cd2d2
    pub fn SendMessageA(arg1: HWND, arg2: UINT, arg3: WPARAM, arg4: LPARAM) -> LRESULT; // aclui-rust/src/types_i386.rs // gen:29a0929ed8ee
    pub fn SendMessageW(arg1: HWND, arg2: UINT, arg3: WPARAM, arg4: LPARAM) -> LRESULT; // aclui-rust/src/types_i386.rs // gen:9028b9ea3245
    pub fn SetFocus(arg1: HWND) -> HWND; // aclui-rust/src/types_i386.rs // gen:d2a54359119f
    pub fn SetLastError(arg1: DWORD); // aclui-rust/src/types_i386.rs // gen:08f4ac87288b
    #[cfg_attr(target_arch = "x86", link_name = "SetWindowLongW")]
    pub fn SetWindowLongPtrW(hWnd: HWND, nIndex: INT, dwNewLong: LONG_PTR) -> LONG_PTR; // charmap-rust/src/prelude.rs // gen:07cfdf4cb040
    pub fn SetWindowPos( arg1: HWND, arg2: HWND, arg3: ::core::ffi::c_int, arg4: ::core::ffi::c_int, arg5: ::core::ffi::c_int, arg6: ::core::ffi::c_int, arg7: UINT, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:bbf7b4058eae
    pub fn ShowScrollBar(arg1: HWND, arg2: ::core::ffi::c_int, arg3: BOOL) -> BOOL; // aclui-rust/src/types_i386.rs // gen:00f3597efb74
    pub fn ShowWindow(arg1: HWND, arg2: ::core::ffi::c_int) -> BOOL; // aclui-rust/src/types_i386.rs // gen:a99a94e9f6ba
    pub fn WTHelperGetKnownUsages(action: u32, usages: *mut *mut PCCRYPT_OID_INFO) -> BOOL; // wintrust-rust/src/wintrust/wintrust_main.rs // gen:f2e79825c263
    pub fn WTHelperGetProvCertFromChain(pSgnr: *mut CRYPT_PROVIDER_SGNR, idxCert: u32,) -> *mut CRYPT_PROVIDER_CERT; // wintrust-rust/src/wintrust/wintrust_main.rs // gen:80a6bb526042
    pub fn WTHelperGetProvSignerFromChain(pProvData: *mut CRYPT_PROVIDER_DATA, idxSigner: u32, fCounterSigner: i32, idxCounterSigner: u32,) -> *mut CRYPT_PROVIDER_SGNR; // wintrust-rust/src/wintrust/wintrust_main.rs // gen:5ff2e3526502
    pub fn WTHelperProvDataFromStateData(hStateData: HANDLE) -> *mut CRYPT_PROVIDER_DATA; // wintrust-rust/src/wintrust/wintrust_main.rs // gen:20751f88e5a5
    pub fn WinVerifyTrust(hwnd: HWND, ActionID: *mut GUID, ActionData: LPVOID) -> LONG; // wintrust-rust/src/wintrust/wintrust_main.rs // gen:3eda8b94f3dd
    pub fn WriteFile( arg1: HANDLE, arg2: LPCVOID, arg3: DWORD, arg4: LPDWORD, arg5: LPOVERLAPPED, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:5af3a6d97065
    pub fn lstrcatW(lpString1: LPWSTR, lpString2: LPCWSTR) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:09f7e4d3dd9f
    pub fn lstrcmpW(arg1: LPCWSTR, arg2: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:4862658b57c4
    pub fn lstrcpyW(lpString1: LPWSTR, lpString2: LPCWSTR) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:eea6eb419b40
    pub fn lstrcpynW(arg1: LPWSTR, arg2: LPCWSTR, arg3: ::core::ffi::c_int) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:0abd4a9770ae
    pub fn lstrlenW(arg1: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:244f3df56f54
}
// ==== end port resolve ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfExW, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, RtlUnicodeStringPrintf, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbLengthW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfExW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCbLengthW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};
pub use conutils_h::{AnsiText, Binary, CON_STREAM, CON_STREAM_MODE, CON_WRITE_FUNC, ConInitStdStreams, ConInitStdStreamsAndMode, ConMsgPrintf, ConMsgPuts, ConPrintf, ConPrintfV, ConPuts, ConResMsgPrintf, ConResMsgPrintfEx, ConResPrintf, ConResPrintfEx, ConResPrintfV, ConResPuts, ConResPutsEx, ConSetThreadUILanguage, ConStdStreamsSetCacheCodePage, ConStreamGetOSHandle, ConStreamInit, ConStreamInitEx, ConStreamSetCacheCodePage, ConStreamSetMode, ConStreamSetOSHandle, ConStreamWrite, ConWrite, INVALID_CP, K32LoadStringW, PCON_STREAM, StdErr, StdIn, StdOut, UTF16Text, UTF8Text, WideText, csStdErr, csStdIn, csStdOut};

// ==== port facts: constants evaluated by clang from the C headers (generated -- `rustconv port resolve`) ====
pub const NM_CLICK: u32 = 0xFFFFFFFE; // clang, main.c
pub const NM_DBLCLK: u32 = 0xFFFFFFFD; // clang, main.c
pub const WC_DIALOG: ULONG_PTR = 0x8002; // clang, main.c
// ==== end port facts ====

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// CheckBitmapIndex: c2rust, main.c
pub type CheckBitmapIndex = ::core::ffi::c_uint;
// HIMAGELIST: c2rust, main.c
pub type HIMAGELIST = *mut _IMAGELIST;
// HTREEITEM: c2rust, main.c
pub type HTREEITEM = *mut _TREEITEM;
// PurposeFilter: c2rust, main.c
pub type PurposeFilter = ::core::ffi::c_uint;
// PurposeSelection: c2rust, main.c
pub type PurposeSelection = ::core::ffi::c_uint;
// WINTRUST_CERT_INFO: c2rust, main.c
pub type WINTRUST_CERT_INFO = WINTRUST_CERT_INFO_;
// ==== end port local types ====

// ==== port externs: C functions declared outside the island -- c2rust signature, clang calling convention (generated -- `rustconv port resolve`) ====
extern "C" {
    pub fn _strdup(_Src: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char; // tftpd-rust/src/types_i386.rs
    pub fn _wcsdup(_Str: *const u16) -> *mut u16; // tftpd-rust/src/types_i386.rs
    pub fn _wcsicmp(_Str1: *const u16, _Str2: *const u16) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs
}
pub use crate::prelude::_strdup as strdup; // sdk alias
pub use crate::prelude::_wcsdup as wcsdup; // sdk alias
pub use crate::prelude::_wcsicmp as wcsicmp; // sdk alias
// ==== end port externs ====

// ==== port resolve: wine debug channels (generated) ====
#[repr(C)]
pub struct __wine_debug_channel { // wine/debug.h
    pub flags: ::core::ffi::c_uchar,
    pub name: [::core::ffi::c_char; 15],
}
pub static mut __wine_dbch_cryptui: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x63\x72\x79\x70\x74\x75\x69\x00\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch___default: *mut __wine_debug_channel =
    unsafe { &raw mut __wine_dbch_cryptui };
// ==== end wine debug channels ====

// ==== port macros: SDK header macros, lowered from the preprocessor's own expansion (generated -- re-run `rustconv port macros`) ====
#[macro_export] macro_rules! DialogBoxW { ($p0:expr, $p1:expr, $p2:expr, $p3:expr $(,)?) => { DialogBoxParamW((($p0) as _), (($p1) as _), (($p2) as _), $p3, ((0) as _)) }; } // gen:c674d69a0b1b
#[macro_export] macro_rules! INDEXTOSTATEIMAGEMASK { ($p0:expr $(,)?) => { (::win32macros_rust::c_arith::c_shl($p0, 12i32)) }; } // gen:ec07598e104c
#[macro_export] macro_rules! min { ($p0:expr, $p1:expr $(,)?) => { (if ((($p0 < $p1) as c_int)) as isize != 0 { $p0 } else { $p1 }) }; } // gen:fb1d8a90940a
pub const CERT_STORE_PROV_COLLECTION: LPCSTR = 0xbusize as LPCSTR; // gen:ed4d0472e268
pub const CERT_STORE_PROV_MEMORY: LPCSTR = 0x2usize as LPCSTR; // gen:af4d0ce92919
pub const CERT_STORE_PROV_SYSTEM_W: LPCSTR = 0xausize as LPCSTR; // gen:025ca5db595e
pub const E_FAIL: HRESULT = ((0x80004005u32) as HRESULT); // gen:1275c1cb9e8d
pub const E_INVALIDARG: HRESULT = ((0x80070057u32) as HRESULT); // gen:cd8a52171603
pub const HKEY_CURRENT_USER: HKEY = ((((((0x80000001u32) as LONG)) as LONG_PTR)) as HKEY); // gen:f003d9cba1a1
#[inline] // gen:6f23f50a8915
pub unsafe fn IBindCtx_Release(This: *mut IBindCtx) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:f3d6fdaf1fe2
pub unsafe fn IDataObject_Release(This: *mut IDataObject) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:7197c3479cfd
pub unsafe fn IDataObject_SetData(This: *mut IDataObject, pformatetc: *mut FORMATETC, pmedium: *mut STGMEDIUM, fRelease: BOOL) -> HRESULT { ((*(*This).lpVtbl).SetData.unwrap_unchecked())(This, pformatetc, pmedium, fRelease) } // widl C wrapper
#[inline] // gen:8e03e56851c3
pub unsafe fn IOleCache_Cache(This: *mut IOleCache, pformatetc: *mut FORMATETC, advf: DWORD, pdwConnection: *mut DWORD) -> HRESULT { ((*(*This).lpVtbl).Cache.unwrap_unchecked())(This, pformatetc, advf, pdwConnection) } // widl C wrapper
#[inline] // gen:9d181c4fccbc
pub unsafe fn IOleCache_Release(This: *mut IOleCache) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:67097c59366f
pub unsafe fn IOleClientSite_Release(This: *mut IOleClientSite) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:3e89c07af941
pub unsafe fn IOleObject_GetUserClassID(This: *mut IOleObject, pClsid: *mut CLSID) -> HRESULT { ((*(*This).lpVtbl).GetUserClassID.unwrap_unchecked())(This, pClsid) } // widl C wrapper
#[inline] // gen:bf3b58142347
pub unsafe fn IOleObject_QueryInterface(This: *mut IOleObject, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:ad39217e203d
pub unsafe fn IOleObject_Release(This: *mut IOleObject) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:08be137bfcbf
pub unsafe fn IRichEditOle_GetClientSite(This: *mut IRichEditOle, lplpolesite: *mut LPOLECLIENTSITE) -> HRESULT { ((*(*This).lpVtbl).GetClientSite.unwrap_unchecked())(This, lplpolesite) } // widl C wrapper
#[inline] // gen:46887c117953
pub unsafe fn IRichEditOle_InsertObject(This: *mut IRichEditOle, lpreobject: *mut REOBJECT) -> HRESULT { ((*(*This).lpVtbl).InsertObject.unwrap_unchecked())(This, lpreobject) } // widl C wrapper
#[inline] // gen:dbf7ba99ebc2
pub unsafe fn IRichEditOle_Release(This: *mut IRichEditOle) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
pub const LOCALE_SYSTEM_DEFAULT: DWORD = ((((((((0x0) as USHORT)) as DWORD) << 16) | ((((((((((0x02) as USHORT)) as c_int) << 10) | ((((0x00) as USHORT)) as c_int))) as USHORT)) as DWORD))) as DWORD); // gen:2e6e0be784d6
pub const TRUST_E_CERT_SIGNATURE: HRESULT = ((0x80096004u32) as HRESULT); // gen:58f502325bed
pub const TVI_LAST: HTREEITEM = (((((-(0xfffe as c_int))) as ULONG_PTR)) as HTREEITEM); // gen:67ea6250a108
pub const TVI_ROOT: HTREEITEM = (((((-(0x10000 as c_int))) as ULONG_PTR)) as HTREEITEM); // gen:0427464169f3
pub const WINTRUST_ACTION_GENERIC_CERT_VERIFY: GUID = GUID { Data1: 0x189a3842, Data2: 0x3041, Data3: 0x11d1, Data4: [0x85, 0xe1, 0x00, 0xc0, 0x4f, 0xc2, 0x95, 0xee] }; // gen:532889fafb9a
pub const X509_CERT_POLICIES: LPCSTR = 0x10usize as LPCSTR; // gen:5ca2e95ccdf9
pub const X509_ENHANCED_KEY_USAGE: LPCSTR = 0x24usize as LPCSTR; // gen:283453575be8
pub const X509_NAME_VALUE: LPCSTR = 0x6usize as LPCSTR; // gen:11e682aa04db
pub const X509_PKIX_POLICY_QUALIFIER_USERNOTICE: LPCSTR = 0x2eusize as LPCSTR; // gen:75f36585b3da
pub use crate::{DialogBoxW, INDEXTOSTATEIMAGEMASK, min};
// ==== end SDK header macros ====
