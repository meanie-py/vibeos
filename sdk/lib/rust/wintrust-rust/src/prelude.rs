//! wintrust-rust prelude — the single import surface the translated modules use.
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
extern "C" {
    pub fn calloc(_NumOfElements: usize, _SizeOfElements: usize) -> *mut ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:ac9fcfaa03b4
    pub fn free(_Memory: *mut ::core::ffi::c_void); // tftpd-rust/src/types_i386.rs // gen:129efe726342
    pub fn malloc(_Size: usize) -> *mut ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:0a85876e0f04
    pub fn realloc(_Memory: *mut ::core::ffi::c_void, _NewSize: usize) -> *mut ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:005a307f30f1
    pub fn ros_dbg_log( cls: ::core::ffi::c_uint, ch: *mut __wine_debug_channel, file: *const ::core::ffi::c_char, func: *const ::core::ffi::c_char, line: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ... ) -> ::core::ffi::c_int; // winegdi-rust/src/types_i386.rs // gen:3291f684b033
    pub fn sprintf( _Dest: *mut ::core::ffi::c_char, _Format: *const ::core::ffi::c_char, ... ) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs // gen:511e7f039c95
    pub fn sscanf( _Src: *const ::core::ffi::c_char, _Format: *const ::core::ffi::c_char, ... ) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs // gen:43963f5484ce
    pub fn strcmp( _Str1: *const ::core::ffi::c_char, _Str2: *const ::core::ffi::c_char, ) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs // gen:a2142618ede5
    pub fn strlen(_Str: *const ::core::ffi::c_char) -> usize; // tftpd-rust/src/types_i386.rs // gen:94aae5f3c72f
    #[link_name = "_snwprintf"]
    pub fn swprintf(s: *mut u16, n: usize, fmt: *const u16, ...) -> c_int; // comdlg32-rust/src/prelude.rs // gen:190a2356c9e8
    pub fn wcschr(_Str: *const u16, _Ch: u16) -> *const u16; // tftpd-rust/src/types_i386.rs // gen:353263a15129
    pub fn wcscmp(_Str1: *const u16, _Str2: *const u16) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs // gen:2fd78daa01b3
    pub fn wcslen(_Str: *const u16) -> usize; // tftpd-rust/src/types_i386.rs // gen:9965a43d4532
    pub fn wsprintfW(arg1: LPWSTR, arg2: LPCWSTR, ...) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:4bffac11aa02
}
extern "system" {
    pub fn CertAddStoreToCollection( hCollectionStore: *mut ::core::ffi::c_void, hSiblingStore: *mut ::core::ffi::c_void, dwUpdateFlags: DWORD, dwPriority: DWORD, ) -> BOOL; // certmgr-rust/src/types_i386.rs // gen:8ea879b5c551
    pub fn CertCloseStore(hCertStore: *mut ::core::ffi::c_void, dwFlags: DWORD) -> BOOL; // certmgr-rust/src/types_i386.rs // gen:c19930dc87be
    pub fn CertCompareCertificateName( dwCertEncodingType: DWORD, pCertName1: PCERT_NAME_BLOB, pCertName2: PCERT_NAME_BLOB, ) -> BOOL; // certmgr-rust/src/types_i386.rs // gen:2bda0cd4d432
    pub fn CertCompareIntegerBlob(pInt1: PCRYPT_INTEGER_BLOB, pInt2: PCRYPT_INTEGER_BLOB) -> BOOL; // certmgr-rust/src/types_i386.rs // gen:9c561aef2561
    pub fn CertDuplicateCertificateContext(pCertContext: PCCERT_CONTEXT) -> PCCERT_CONTEXT; // certmgr-rust/src/types_i386.rs // gen:d94e1bef0026
    pub fn CertDuplicateStore(hCertStore: *mut ::core::ffi::c_void) -> HCERTSTORE; // certmgr-rust/src/types_i386.rs // gen:c999c2f0287a
    pub fn CertFindCertificateInStore( hCertStore: *mut ::core::ffi::c_void, dwCertEncodingType: DWORD, dwFindFlags: DWORD, dwFindType: DWORD, pvFindPara: *const ::core::ffi::c_void, pPrevCertContext: PCCERT_CONTEXT, ) -> PCCERT_CONTEXT; // certmgr-rust/src/types_i386.rs // gen:4671861263f9
    pub fn CertFindExtension( pszObjId: LPCSTR, cExtensions: DWORD, rgExtensions: *mut CERT_EXTENSION, ) -> PCERT_EXTENSION; // certmgr-rust/src/types_i386.rs // gen:008c725cb9a6
    pub fn CertFreeCertificateChain(pChainContext: PCCERT_CHAIN_CONTEXT); // certmgr-rust/src/types_i386.rs // gen:9894dea18408
    pub fn CertFreeCertificateContext(pCertContext: PCCERT_CONTEXT) -> BOOL; // certmgr-rust/src/types_i386.rs // gen:887c8174b71f
    pub fn CertGetCertificateChain( hChainEngine: HCERTCHAINENGINE, pCertContext: PCCERT_CONTEXT, pTime: LPFILETIME, hAdditionalStore: *mut ::core::ffi::c_void, pChainPara: PCERT_CHAIN_PARA, dwFlags: DWORD, pvReserved: LPVOID, ppChainContext: *mut PCCERT_CHAIN_CONTEXT, ) -> BOOL; // certmgr-rust/src/types_i386.rs // gen:6d1657a41da8
    pub fn CertGetCertificateContextProperty( pCertContext: PCCERT_CONTEXT, dwPropId: DWORD, pvData: *mut ::core::ffi::c_void, pcbData: *mut DWORD, ) -> BOOL; // certmgr-rust/src/types_i386.rs // gen:15b8f10ccef6
    pub fn CertGetSubjectCertificateFromStore( hCertStore: *mut ::core::ffi::c_void, dwCertEncodingType: DWORD, pCertId: PCERT_INFO, ) -> PCCERT_CONTEXT; // certmgr-rust/src/types_i386.rs // gen:0423191214f7
    pub fn CertOIDToAlgId(pszObjId: LPCSTR) -> DWORD; // certmgr-rust/src/types_i386.rs // gen:c8dc19ddbc3e
    pub fn CertOpenStore( lpszStoreProvider: LPCSTR, dwEncodingType: DWORD, hCryptProv: HCRYPTPROV_LEGACY, dwFlags: DWORD, pvPara: *const ::core::ffi::c_void, ) -> HCERTSTORE; // certmgr-rust/src/types_i386.rs // gen:290133c143d3
    pub fn CertVerifyCertificateChainPolicy( pszPolicyOID: LPCSTR, pChainContext: PCCERT_CHAIN_CONTEXT, pPolicyPara: PCERT_CHAIN_POLICY_PARA, pPolicyStatus: PCERT_CHAIN_POLICY_STATUS, ) -> BOOL; // certmgr-rust/src/types_i386.rs // gen:841da8252424
    pub fn CloseHandle(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:4a43278b42fd
    pub fn CopyFileW( lpExistingFileName: LPCWSTR, lpNewFileName: LPCWSTR, bFailIfExists: BOOL, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:7c1b132336eb
    pub fn CreateDirectoryW( lpPathName: LPCWSTR, lpSecurityAttributes: LPSECURITY_ATTRIBUTES, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:24e1a381207a
    pub fn CreateFileMappingW( arg1: HANDLE, arg2: LPSECURITY_ATTRIBUTES, arg3: DWORD, arg4: DWORD, arg5: DWORD, arg6: LPCWSTR, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:8dbb86e9775c
    pub fn CreateFileW( arg1: LPCWSTR, arg2: DWORD, arg3: DWORD, arg4: LPSECURITY_ATTRIBUTES, arg5: DWORD, arg6: DWORD, arg7: HANDLE, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:90b2fdf62411
    pub fn CryptAcquireContextW( arg1: *mut HCRYPTPROV, arg2: LPCWSTR, arg3: LPCWSTR, arg4: DWORD, arg5: DWORD, ) -> BOOL; // certmgr-rust/src/types_i386.rs // gen:0ceba5272b81
    pub fn CryptCreateHash( arg1: HCRYPTPROV, arg2: ::core::ffi::c_uint, arg3: HCRYPTKEY, arg4: DWORD, arg5: *mut HCRYPTHASH, ) -> BOOL; // certmgr-rust/src/types_i386.rs // gen:cfdff8be8212
    pub fn CryptDecodeObject( dwCertEncodingType: DWORD, lpszStructType: LPCSTR, pbEncoded: *const BYTE, cbEncoded: DWORD, dwFlags: DWORD, pvStructInfo: *mut ::core::ffi::c_void, pcbStructInfo: *mut DWORD, ) -> BOOL; // certmgr-rust/src/types_i386.rs // gen:261b04256f59
    pub fn CryptDecodeObjectEx( dwCertEncodingType: DWORD, lpszStructType: LPCSTR, pbEncoded: *const BYTE, cbEncoded: DWORD, dwFlags: DWORD, pDecodePara: PCRYPT_DECODE_PARA, pvStructInfo: *mut ::core::ffi::c_void, pcbStructInfo: *mut DWORD, ) -> BOOL; // certmgr-rust/src/types_i386.rs // gen:0faf914b4367
    pub fn CryptDestroyHash(arg1: HCRYPTHASH) -> BOOL; // certmgr-rust/src/types_i386.rs // gen:6bdc3e064151
    pub fn CryptEnumOIDInfo( dwGroupId: DWORD, dwFlags: DWORD, pvArg: *mut ::core::ffi::c_void, pfnEnumOIDInfo: PFN_CRYPT_ENUM_OID_INFO, ) -> BOOL; // certmgr-rust/src/types_i386.rs // gen:143a84fa3b10
    pub fn CryptGetHashParam( hHash: HCRYPTHASH, dwParam: DWORD, pbData: *mut BYTE, pdwDataLen: *mut DWORD, dwFlags: DWORD, ) -> BOOL; // certmgr-rust/src/types_i386.rs // gen:0314c57f294a
    pub fn CryptHashData( hHash: HCRYPTHASH, pbData: *const BYTE, dwDataLen: DWORD, dwFlags: DWORD, ) -> BOOL; // certmgr-rust/src/types_i386.rs // gen:15d2f5711a54
    pub fn CryptMemAlloc(cbSize: ULONG) -> LPVOID; // certmgr-rust/src/types_i386.rs // gen:69bfadf47c1c
    pub fn CryptMemFree(pv: LPVOID); // certmgr-rust/src/types_i386.rs // gen:c81a1afff43d
    pub fn CryptMsgClose(hCryptMsg: *mut ::core::ffi::c_void) -> BOOL; // certmgr-rust/src/types_i386.rs // gen:d9dd685f5a4b
    pub fn CryptMsgControl( hCryptMsg: *mut ::core::ffi::c_void, dwFlags: DWORD, dwCtrlType: DWORD, pvCtrlPara: *const ::core::ffi::c_void, ) -> BOOL; // certmgr-rust/src/types_i386.rs // gen:21a241b8343c
    pub fn CryptMsgDuplicate(hCryptMsg: *mut ::core::ffi::c_void) -> HCRYPTMSG; // certmgr-rust/src/types_i386.rs // gen:e876b07b7676
    pub fn CryptMsgGetParam( hCryptMsg: *mut ::core::ffi::c_void, dwParamType: DWORD, dwIndex: DWORD, pvData: *mut ::core::ffi::c_void, pcbData: *mut DWORD, ) -> BOOL; // certmgr-rust/src/types_i386.rs // gen:af601ae1bb0f
    pub fn CryptMsgOpenToDecode( dwMsgEncodingType: DWORD, dwFlags: DWORD, dwMsgType: DWORD, hCryptProv: HCRYPTPROV_LEGACY, pRecipientInfo: PCERT_INFO, pStreamInfo: PCMSG_STREAM_INFO, ) -> HCRYPTMSG; // certmgr-rust/src/types_i386.rs // gen:d4ab7d000322
    pub fn CryptMsgUpdate( hCryptMsg: *mut ::core::ffi::c_void, pbData: *const BYTE, cbData: DWORD, fFinal: BOOL, ) -> BOOL; // certmgr-rust/src/types_i386.rs // gen:51b2285bbd19
    pub fn CryptReleaseContext(arg1: HCRYPTPROV, arg2: DWORD) -> BOOL; // certmgr-rust/src/types_i386.rs // gen:0aaa90eb3672
    pub fn CryptSIPAddProvider(psNewProv: *mut SIP_ADD_NEWPROVIDER) -> BOOL; // crypt32-rust/src/crypt32/sip.rs // gen:b5f620a7a0e0
    pub fn CryptSIPLoad(pgSubject: *const GUID, dwFlags: DWORD, pSipDispatch: *mut SIP_DISPATCH_INFO,) -> BOOL; // crypt32-rust/src/crypt32/sip.rs // gen:4440a62f23ca
    pub fn CryptSIPRetrieveSubjectGuid(FileName: LPCWSTR, hFileIn: HANDLE, pgSubject: *mut GUID,) -> BOOL; // crypt32-rust/src/crypt32/sip.rs // gen:fbb26cc9bc82
    pub fn DeleteFileW(arg1: LPCWSTR) -> BOOL; // aclui-rust/src/types_i386.rs // gen:da3ff769de8e
    pub fn EnterCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:b4d73724c7aa
    pub fn FileTimeToSystemTime(arg1: *const FILETIME, arg2: LPSYSTEMTIME) -> BOOL; // aclui-rust/src/types_i386.rs // gen:ad07598c9e6d
    pub fn FindClose(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:0f80793a5268
    pub fn FindFirstFileW(arg1: LPCWSTR, arg2: LPWIN32_FIND_DATAW) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:08dcd32fadea
    pub fn FindNextFileW(arg1: HANDLE, arg2: LPWIN32_FIND_DATAW) -> BOOL; // aclui-rust/src/types_i386.rs // gen:1a65a8f74265
    pub fn GetDateFormatA( arg1: LCID, arg2: DWORD, arg3: *const SYSTEMTIME, arg4: LPCSTR, arg5: LPSTR, arg6: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:41bbf8ebbcbf
    pub fn GetDesktopWindow() -> HWND; // aclui-rust/src/types_i386.rs // gen:dec8495c75ca
    pub fn GetFileSize(arg1: HANDLE, arg2: PDWORD) -> DWORD; // aclui-rust/src/types_i386.rs // gen:8fafee364f22
    pub fn GetFileSizeEx(arg1: HANDLE, arg2: PLARGE_INTEGER) -> BOOL; // aclui-rust/src/types_i386.rs // gen:42db974baa0e
    pub fn GetFileTime(arg1: HANDLE, arg2: LPFILETIME, arg3: LPFILETIME, arg4: LPFILETIME) -> BOOL; // aclui-rust/src/types_i386.rs // gen:b57e38b02ea4
    pub fn GetLastError() -> DWORD; // aclui-rust/src/types_i386.rs // gen:50e246193424
    pub fn GetLocaleInfoA( Locale: LCID, LCType: LCTYPE, lpLCData: LPSTR, cchData: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:e50112f4c62a
    pub fn GetProcAddress(arg1: HINSTANCE, arg2: LPCSTR) -> FARPROC; // aclui-rust/src/types_i386.rs // gen:2f213353c565
    pub fn GetSystemDirectoryW(arg1: LPWSTR, arg2: UINT) -> UINT; // aclui-rust/src/types_i386.rs // gen:c8aa2a87df2b
    pub fn GetSystemTime(lpSystemTime: LPSYSTEMTIME); // aclui-rust/src/types_i386.rs // gen:7b797389209a
    pub fn ImageAddCertificate(FileHandle: HANDLE, Certificate: LPWIN_CERTIFICATE, Index: PDWORD,) -> BOOL; // imagehlp-rust/src/imagehlp/integrity.rs // gen:8b255b56ee2a
    pub fn ImageGetCertificateData(handle: HANDLE, Index: DWORD, Certificate: LPWIN_CERTIFICATE, RequiredLength: PDWORD) -> BOOL; // imagehlp-rust/src/imagehlp/integrity.rs // gen:2bc2bf488afb
    pub fn ImageGetCertificateHeader(handle: HANDLE, index: DWORD, pCert: LPWIN_CERTIFICATE,) -> BOOL; // imagehlp-rust/src/imagehlp/integrity.rs // gen:984817bdaeee
    pub fn ImageNtHeader(arg1: PVOID) -> PIMAGE_NT_HEADERS; // drwtsn32-rust/src/types_i386.rs // gen:e25d3b0677c5
    pub fn LeaveCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:d32c25758174
    pub fn LoadLibraryW(arg1: LPCWSTR) -> HINSTANCE; // aclui-rust/src/types_i386.rs // gen:5bdbdeebfcb7
    pub fn LocalFree(arg1: HLOCAL) -> HLOCAL; // aclui-rust/src/types_i386.rs // gen:7fcc067b765c
    pub fn MapViewOfFile( arg1: HANDLE, arg2: DWORD, arg3: DWORD, arg4: DWORD, arg5: SIZE_T, ) -> PVOID; // aclui-rust/src/types_i386.rs // gen:dbd1b9e35493
    pub fn MultiByteToWideChar( arg1: UINT, arg2: DWORD, arg3: LPCSTR, arg4: ::core::ffi::c_int, arg5: LPWSTR, arg6: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:364345b52ec2
    pub fn ReadFile( arg1: HANDLE, arg2: PVOID, arg3: DWORD, arg4: PDWORD, arg5: LPOVERLAPPED, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:49bda6930c6d
    pub fn RegCloseKey(hKey: HKEY) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:d83c13224bef
    pub fn RegCreateKeyExW( hKey: HKEY, lpSubKey: LPCWSTR, Reserved: DWORD, lpClass: LPWSTR, dwOptions: DWORD, samDesired: REGSAM, lpSecurityAttributes: LPSECURITY_ATTRIBUTES, phkResult: PHKEY, lpdwDisposition: PDWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:987a8cb30309
    pub fn RegDeleteKeyW(hKey: HKEY, lpSubKey: LPCWSTR) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:76786a34a2a4
    pub fn RegOpenKeyExW( arg1: HKEY, arg2: LPCWSTR, arg3: DWORD, arg4: REGSAM, arg5: PHKEY, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:a5045db5aff0
    pub fn RegQueryValueExA( hKey: HKEY, lpValueName: LPCSTR, lpReserved: LPDWORD, lpType: LPDWORD, lpData: LPBYTE, lpcbData: LPDWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:6bcb7f4421b5
    pub fn RegQueryValueExW( hKey: HKEY, lpValueName: LPCWSTR, lpReserved: LPDWORD, lpType: LPDWORD, lpData: LPBYTE, lpcbData: LPDWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:cef016468a4f
    pub fn RegSetValueExW( hKey: HKEY, lpValueName: LPCWSTR, Reserved: DWORD, dwType: DWORD, lpData: *const BYTE, cbData: DWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:0e225f333c0f
    pub fn SetFileAttributesW(lpFileName: LPCWSTR, dwFileAttributes: DWORD) -> BOOL; // aclui-rust/src/types_i386.rs // gen:81c6ae746086
    pub fn SetFilePointer(arg1: HANDLE, arg2: LONG, arg3: PLONG, arg4: DWORD) -> DWORD; // aclui-rust/src/types_i386.rs // gen:5bf26683f6db
    pub fn SetLastError(arg1: DWORD); // aclui-rust/src/types_i386.rs // gen:08f4ac87288b
    pub fn SystemTimeToFileTime(arg1: *const SYSTEMTIME, arg2: LPFILETIME) -> BOOL; // aclui-rust/src/types_i386.rs // gen:0739554715e5
    pub fn UnmapViewOfFile(arg1: LPCVOID) -> BOOL; // aclui-rust/src/types_i386.rs // gen:80b0457f5c41
    pub fn lstrcatW(lpString1: LPWSTR, lpString2: LPCWSTR) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:09f7e4d3dd9f
    pub fn lstrcpyW(lpString1: LPWSTR, lpString2: LPCWSTR) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:eea6eb419b40
    pub fn lstrlenW(arg1: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:244f3df56f54
}
// ==== end port resolve ====

// ==== port resolve: cross-TU definitions (generated) ====
pub use crate::wintrust::wintrust_main::WINTRUST_AddCert;
pub use crate::wintrust::wintrust_main::WINTRUST_AddPrivData;
pub use crate::wintrust::wintrust_main::WINTRUST_AddSgnr;
pub use crate::wintrust::wintrust_main::WINTRUST_AddStore;
// ==== end cross-TU definitions ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, RtlUnicodeStringPrintf, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbLengthW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfExW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};
pub use conutils_h::{AnsiText, Binary, CON_STREAM, CON_STREAM_MODE, CON_WRITE_FUNC, ConInitStdStreams, ConInitStdStreamsAndMode, ConMsgPrintf, ConMsgPuts, ConPrintf, ConPrintfV, ConPuts, ConResMsgPrintf, ConResMsgPrintfEx, ConResPrintf, ConResPrintfEx, ConResPrintfV, ConResPuts, ConResPutsEx, ConSetThreadUILanguage, ConStdStreamsSetCacheCodePage, ConStreamGetOSHandle, ConStreamInit, ConStreamInitEx, ConStreamSetCacheCodePage, ConStreamSetMode, ConStreamSetOSHandle, ConStreamWrite, ConWrite, INVALID_CP, K32LoadStringW, PCON_STREAM, StdErr, StdIn, StdOut, UTF16Text, UTF8Text, WideText, csStdErr, csStdIn, csStdOut};

// ==== port facts: constants evaluated by clang from the C headers (generated -- `rustconv port resolve`) ====
// ==== end port facts ====

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// ==== end port local types ====

// ==== port externs: C functions declared outside the island -- c2rust signature, clang calling convention (generated -- `rustconv port resolve`) ====
extern "C" {
    pub fn _snprintf(
        _Dest: *mut ::core::ffi::c_char,
        _Count: size_t,
        _Format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int; // asn.c
}
pub use crate::prelude::_snprintf as snprintf; // sdk alias
// ==== end port externs ====

// ==== port resolve: wine debug channels (generated) ====
pub static mut __wine_dbch_cryptasn: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x63\x72\x79\x70\x74\x61\x73\x6e\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch___default: *mut __wine_debug_channel =
    unsafe { &raw mut __wine_dbch_cryptasn };
// ==== end wine debug channels ====

// ==== port macros: SDK header macros, lowered from the preprocessor's own expansion (generated -- re-run `rustconv port macros`) ====
// asn.c: `#define hton16(x) RtlUshortByteSwap(x)` (little-endian arm). RtlUshortByteSwap is
// FASTCALL on i386; swap_bytes is the same operation with no FFI, on all three LE targets.
#[macro_export] macro_rules! hton16 { ($p0:expr $(,)?) => { u16::swap_bytes(($p0) as u16) }; }
#[macro_export] macro_rules! min { ($p0:expr, $p1:expr $(,)?) => { (if ((($p0 < $p1) as c_int)) as isize != 0 { $p0 } else { $p1 }) }; } // gen:fb1d8a90940a
pub const CAT_MEMBERINFO_STRUCT: LPCSTR = 0x8aeusize as LPCSTR; // gen:642ee047b7b8
pub const CAT_NAMEVALUE_STRUCT: LPCSTR = 0x8adusize as LPCSTR; // gen:1277a382721b
pub const CERT_CERTIFICATE_ACTION_VERIFY: GUID = GUID { Data1: 0x7801ebd0, Data2: 0xcf4b, Data3: 0x11d0, Data4: [0x85, 0x1f, 0x00, 0x60, 0x97, 0x93, 0x87, 0xea] }; // gen:9d14b3fdb063
pub const CERT_CHAIN_POLICY_AUTHENTICODE: LPCSTR = 0x2usize as LPCSTR; // gen:0098fca99eb0
pub const CERT_CHAIN_POLICY_BASE: LPCSTR = 0x1usize as LPCSTR; // gen:fc07563725ee
pub const CERT_E_CHAINING: HRESULT = ((0x800B010Au32) as HRESULT); // gen:b16e0d3e3f13
pub const CERT_E_CRITICAL: HRESULT = ((0x800B0105u32) as HRESULT); // gen:aa8539581ccd
pub const CERT_E_EXPIRED: HRESULT = ((0x800B0101u32) as HRESULT); // gen:76e6aef47278
pub const CERT_E_INVALID_NAME: HRESULT = ((0x800B0114u32) as HRESULT); // gen:f044bc544f96
pub const CERT_E_INVALID_POLICY: HRESULT = ((0x800B0113u32) as HRESULT); // gen:c293e9073027
pub const CERT_E_REVOCATION_FAILURE: HRESULT = ((0x800B010Eu32) as HRESULT); // gen:545e5e1bc5a9
pub const CERT_E_REVOKED: HRESULT = ((0x800B010Cu32) as HRESULT); // gen:52a09ed0c6b3
pub const CERT_E_UNTRUSTEDROOT: HRESULT = ((0x800B0109u32) as HRESULT); // gen:4dadb2c17f56
pub const CERT_E_VALIDITYPERIODNESTING: HRESULT = ((0x800B0102u32) as HRESULT); // gen:f8910e5ec23d
pub const CERT_E_WRONG_USAGE: HRESULT = ((0x800B0110u32) as HRESULT); // gen:01850c659e66
pub const CERT_STORE_PROV_COLLECTION: LPCSTR = 0xbusize as LPCSTR; // gen:ed4d0472e268
pub const CERT_STORE_PROV_MSG: LPCSTR = 0x1usize as LPCSTR; // gen:87e77ab0b966
pub const CERT_STORE_PROV_SYSTEM_W: LPCSTR = 0xausize as LPCSTR; // gen:025ca5db595e
pub const CMS_SIGNER_INFO: LPCSTR = 0x1f5usize as LPCSTR; // gen:7290fd70afd5
pub const CRYPT_E_ASN1_BADTAG: HRESULT = ((0x8009310Bu32) as HRESULT); // gen:6e4b32cebd2e
pub const CRYPT_E_ASN1_CORRUPT: HRESULT = ((0x80093103u32) as HRESULT); // gen:631d74265117
pub const CRYPT_E_ASN1_EOD: HRESULT = ((0x80093102u32) as HRESULT); // gen:c95c846f1158
pub const CRYPT_E_ASN1_ERROR: HRESULT = ((0x80093100u32) as HRESULT); // gen:cf02fd026b9a
pub const CRYPT_E_ASN1_LARGE: HRESULT = ((0x80093104u32) as HRESULT); // gen:e07cc8897c85
pub const CRYPT_E_ATTRIBUTES_MISSING: HRESULT = ((0x8009100Fu32) as HRESULT); // gen:7ff526ed44c8
pub const CRYPT_E_BAD_ENCODE: HRESULT = ((0x80092002u32) as HRESULT); // gen:0a59da8c1e74
pub const CRYPT_E_INVALID_IA5_STRING: HRESULT = ((0x80092022u32) as HRESULT); // gen:5d10c62b8ec3
pub const CRYPT_E_NOT_FOUND: HRESULT = ((0x80092004u32) as HRESULT); // gen:fcc8d64692de
pub const DRIVER_ACTION_VERIFY: GUID = GUID { Data1: 0xf750e6c3, Data2: 0x38ee, Data3: 0x11d1, Data4: [0x85, 0xe5, 0x00, 0xc0, 0x4f, 0xc2, 0x95, 0xee] }; // gen:200bf3061a3b
pub const E_FAIL: HRESULT = ((0x80004005u32) as HRESULT); // gen:1275c1cb9e8d
pub const E_INVALIDARG: HRESULT = ((0x80070057u32) as HRESULT); // gen:cd8a52171603
pub const E_NOTIMPL: HRESULT = ((0x80004001u32) as HRESULT); // gen:cbf314acc21c
pub const HKEY_CURRENT_USER: HKEY = ((((((0x80000001u32) as LONG)) as LONG_PTR)) as HKEY); // gen:f003d9cba1a1
pub const HKEY_LOCAL_MACHINE: HKEY = ((((((0x80000002u32) as LONG)) as LONG_PTR)) as HKEY); // gen:6463b26ca00d
pub const HTTPSPROV_ACTION: GUID = GUID { Data1: 0x573e31f8, Data2: 0xaaba, Data3: 0x11d0, Data4: [0x8c, 0xcb, 0x00, 0xc0, 0x4f, 0xc2, 0x95, 0xee] }; // gen:36c56be55178
pub const INVALID_SET_FILE_POINTER: DWORD = (((-(1 as c_int))) as DWORD); // gen:213ce84313f7
pub const LOCALE_SYSTEM_DEFAULT: DWORD = ((((((((0x0) as USHORT)) as DWORD) << 16) | ((((((((((0x02) as USHORT)) as c_int) << 10) | ((((0x00) as USHORT)) as c_int))) as USHORT)) as DWORD))) as DWORD); // gen:2e6e0be784d6
pub const NOERROR: HRESULT = ((0) as HRESULT); // gen:e8f751a60ae6
pub const NTE_BAD_ALGID: HRESULT = ((0x80090008u32) as HRESULT); // gen:294cfca1f4f8
pub const OFFICESIGN_ACTION_VERIFY: GUID = GUID { Data1: 0x5555c2cd, Data2: 0x17fb, Data3: 0x11d1, Data4: [0x85, 0xc4, 0x00, 0xc0, 0x4f, 0xc2, 0x95, 0xee] }; // gen:24769f91ea24
pub const SPC_CAB_DATA_STRUCT: LPCSTR = 0x7d8usize as LPCSTR; // gen:d747e5777cad
pub const SPC_FINANCIAL_CRITERIA_STRUCT: LPCSTR = 0x7d2usize as LPCSTR; // gen:28a7f294e273
pub const SPC_INDIRECT_DATA_CONTENT_STRUCT: LPCSTR = 0x7d3usize as LPCSTR; // gen:bd430e266750
pub const SPC_JAVA_CLASS_DATA_STRUCT: LPCSTR = 0x7d9usize as LPCSTR; // gen:a273916f6001
pub const SPC_LINK_STRUCT: LPCSTR = 0x7d5usize as LPCSTR; // gen:7853f2b8a252
pub const SPC_MINIMAL_CRITERIA_STRUCT: LPCSTR = 0x7d1usize as LPCSTR; // gen:a2b9a621a443
pub const SPC_PE_IMAGE_DATA_STRUCT: LPCSTR = 0x7d4usize as LPCSTR; // gen:372cd7d7843f
pub const SPC_SIGINFO_STRUCT: LPCSTR = 0x852usize as LPCSTR; // gen:e49b7c16e2fc
pub const SPC_SP_AGENCY_INFO_STRUCT: LPCSTR = 0x7d0usize as LPCSTR; // gen:7e064ae76f7b
pub const SPC_SP_OPUS_INFO_STRUCT: LPCSTR = 0x7d7usize as LPCSTR; // gen:faf3ed560087
pub const SPC_STATEMENT_TYPE_STRUCT: LPCSTR = 0x7d6usize as LPCSTR; // gen:4b0c069b5946
pub const S_FALSE: HRESULT = ((1) as HRESULT); // gen:b1b8213e7dac
pub const S_OK: HRESULT = ((0) as HRESULT); // gen:9969a2c48b97
pub const TRUST_E_BAD_DIGEST: HRESULT = ((0x80096010u32) as HRESULT); // gen:e8d425f9837c
pub const TRUST_E_BASIC_CONSTRAINTS: HRESULT = ((0x80096019u32) as HRESULT); // gen:5257b3896104
pub const TRUST_E_CERT_SIGNATURE: HRESULT = ((0x80096004u32) as HRESULT); // gen:58f502325bed
pub const TRUST_E_NOSIGNATURE: HRESULT = ((0x800B0100u32) as HRESULT); // gen:f43fafa868b1
pub const TRUST_E_NO_SIGNER_CERT: HRESULT = ((0x80096002u32) as HRESULT); // gen:695cd9ec156d
pub const TRUST_E_SUBJECT_FORM_UNKNOWN: HRESULT = ((0x800B0003u32) as HRESULT); // gen:4ee6dc89c571
pub const TRUST_E_SUBJECT_NOT_TRUSTED: HRESULT = ((0x800B0004u32) as HRESULT); // gen:acd365a0c28c
pub const TRUST_E_SYSTEM_ERROR: HRESULT = ((0x80096001u32) as HRESULT); // gen:6cd689544965
pub const WINTRUST_ACTION_GENERIC_CERT_VERIFY: GUID = GUID { Data1: 0x189a3842, Data2: 0x3041, Data3: 0x11d1, Data4: [0x85, 0xe1, 0x00, 0xc0, 0x4f, 0xc2, 0x95, 0xee] }; // gen:532889fafb9a
pub const WINTRUST_ACTION_GENERIC_CHAIN_VERIFY: GUID = GUID { Data1: 0xfc451c16, Data2: 0xac75, Data3: 0x11d1, Data4: [0xb4, 0xb8, 0x00, 0xc0, 0x4f, 0xb6, 0x6e, 0xa0] }; // gen:a48e14c98717
pub const WINTRUST_ACTION_GENERIC_VERIFY_V2: GUID = GUID { Data1: 0xaac56b, Data2: 0xcd44, Data3: 0x11d0, Data4: [0x8c, 0xc2, 0x00, 0xc0, 0x4f, 0xc2, 0x95, 0xee] }; // gen:f078ebd1fa38
pub const WINTRUST_ACTION_TRUSTPROVIDER_TEST: GUID = GUID { Data1: 0x573e31f8, Data2: 0xddba, Data3: 0x11d0, Data4: [0x8c, 0xcb, 0x00, 0xc0, 0x4f, 0xc2, 0x95, 0xee] }; // gen:23d0abbebd9c
pub const WIN_SPUB_ACTION_PUBLISHED_SOFTWARE: GUID = GUID { Data1: 0x64b9d180, Data2: 0x8da2, Data3: 0x11cf, Data4: [0x87, 0x36, 0x00, 0xaa, 0x00, 0xa4, 0x85, 0xeb] }; // gen:56dee103e447
pub const X509_AUTHORITY_KEY_ID: LPCSTR = 0x9usize as LPCSTR; // gen:e58b2829a393
pub const X509_AUTHORITY_KEY_ID2: LPCSTR = 0x1fusize as LPCSTR; // gen:94b7c0be159c
pub const X509_CHOICE_OF_TIME: LPCSTR = 0x1eusize as LPCSTR; // gen:70522ed5f1f4
pub const X509_MULTI_BYTE_INTEGER: LPCSTR = 0x1cusize as LPCSTR; // gen:422cc8cac22c
pub use crate::{hton16, min};
// ==== end SDK header macros ====

// ==== port macros: the module's own C macros (generated -- `rustconv port macros`) ====
// dll/win32/wintrust/asn.c:1471: #define ALIGN_DWORD_PTR(x) (((x) + sizeof(DWORD_PTR) - 1) & ~(sizeof(DWORD_PTR) - 1))
// HAND-PORTED (was generated): the C's arithmetic is in size_t because of the sizeof, so the
// operand widens to usize and so does the result, as in the C.
#[allow(unused_macros)]
macro_rules! ALIGN_DWORD_PTR {
    ($x:expr $(,)?) => {
        ((($x) as usize) + core::mem::size_of::<DWORD_PTR>() - 1)
            & !(core::mem::size_of::<DWORD_PTR>() - 1)
    };
}
#[allow(unused_imports)]
pub(crate) use ALIGN_DWORD_PTR;
// dll/win32/wintrust/crypt.c:1426: #define EndGetI16(a) ((((a)[1])<<8)|((a)[0]))
// HAND-PORTED (was generated): `a` is a BYTE POINTER in every C caller, which C indexes and
// Rust does not. The C's int result is only ever stored in or compared with a DWORD, so
// it is u32 here (same bits; the C's (BYTE)<<24 into a signed int is the only overflow).
#[allow(unused_macros)]
macro_rules! EndGetI16 {
    ($a:expr $(,)?) => {{
        let __p = ($a) as *const u8;
        ((*__p.add(1) as u32) << 8) | (*__p as u32)
    }};
}
#[allow(unused_imports)]
pub(crate) use EndGetI16;
// dll/win32/wintrust/crypt.c:1425: #define EndGetI32(a) ((((a)[3])<<24)|(((a)[2])<<16)|(((a)[1])<<8)|((a)[0]))
// HAND-PORTED (was generated): a BYTE pointer, as EndGetI16.
#[allow(unused_macros)]
macro_rules! EndGetI32 {
    ($a:expr $(,)?) => {{
        let __p = ($a) as *const u8;
        ((*__p.add(3) as u32) << 24)
            | ((*__p.add(2) as u32) << 16)
            | ((*__p.add(1) as u32) << 8)
            | (*__p as u32)
    }};
}
#[allow(unused_imports)]
pub(crate) use EndGetI32;
// dll/win32/wintrust/asn.c:1473: #define FINALMEMBERSIZE(s, member) (sizeof(s) - offsetof(s, member)) // gen:603158974c35
#[allow(unused_macros)]
macro_rules! FINALMEMBERSIZE {
    ($s:ty, $member:ident $(,)?) => {
        (core::mem::size_of::<$s>() - core::mem::offset_of!($s, $member))
    };
}
#[allow(unused_imports)]
pub(crate) use FINALMEMBERSIZE;
// dll/win32/wintrust/asn.c:1100: #define GET_LEN_BYTES(b) ((b) <= 0x7f ? 1 : 1 + ((b) & 0x7f)) // gen:c3be2fcb3237
#[allow(unused_macros)]
macro_rules! GET_LEN_BYTES {
    ($b:expr $(,)?) => {
        (::win32macros_rust::c_arith::c_promote(if ($b) <= 0x7f { 1 } else { ::win32macros_rust::c_arith::c_add(1i32, (::win32macros_rust::c_arith::c_and(($b), 0x7fi32))) }))
    };
}
#[allow(unused_imports)]
pub(crate) use GET_LEN_BYTES;
// dll/win32/wintrust/asn.c:1474: #define MEMBERSIZE(s, member, nextmember) (offsetof(s, nextmember) - offsetof(s, member)) // gen:c8dbf14f757b
#[allow(unused_macros)]
macro_rules! MEMBERSIZE {
    ($s:ty, $member:ident, $nextmember:ident $(,)?) => {
        (core::mem::offset_of!($s, $nextmember) - core::mem::offset_of!($s, $member))
    };
}
#[allow(unused_imports)]
pub(crate) use MEMBERSIZE;
// ==== end port macros ====

// ---- hand-ported SDK macros (outside the generated region) ----

/// An ASCII byte string as UTF-16, at compile time: softpub.h's provider names are all ASCII.
/// A `[u16; N]` static is 2-aligned, so the pointer `.as_ptr()` hands out is never odd.
pub const fn wstr<const N: usize>(b: [u8; N]) -> [u16; N] {
    let mut out = [0u16; N];
    let mut i = 0;
    while i < N {
        out[i] = b[i] as u16;
        i += 1;
    }
    out
}

/// softpub.h `#define SP_INIT_FUNCTION L"SoftpubInitialize"`; bindgen emits no wide-string macro.
pub static SP_INIT_FUNCTION: [u16; 18] = wstr(*b"SoftpubInitialize\0");
/// softpub.h `#define SP_OBJTRUST_FUNCTION L"SoftpubLoadMessage"`; bindgen emits no wide-string macro.
pub static SP_OBJTRUST_FUNCTION: [u16; 19] = wstr(*b"SoftpubLoadMessage\0");
/// softpub.h `#define SP_SIGTRUST_FUNCTION L"SoftpubLoadSignature"`; bindgen emits no wide-string macro.
pub static SP_SIGTRUST_FUNCTION: [u16; 21] = wstr(*b"SoftpubLoadSignature\0");
/// softpub.h `#define SP_CHKCERT_FUNCTION L"SoftpubCheckCert"`; bindgen emits no wide-string macro.
pub static SP_CHKCERT_FUNCTION: [u16; 17] = wstr(*b"SoftpubCheckCert\0");
/// softpub.h `#define SP_FINALPOLICY_FUNCTION L"SoftpubAuthenticode"`; bindgen emits no wide-string macro.
pub static SP_FINALPOLICY_FUNCTION: [u16; 20] = wstr(*b"SoftpubAuthenticode\0");
/// softpub.h `#define SP_CLEANUPPOLICY_FUNCTION L"SoftpubCleanup"`; bindgen emits no wide-string macro.
pub static SP_CLEANUPPOLICY_FUNCTION: [u16; 15] = wstr(*b"SoftpubCleanup\0");
/// softpub.h `#define SP_TESTDUMPPOLICY_FUNCTION_TEST L"SoftpubDumpStructure"`; bindgen emits no wide-string macro.
pub static SP_TESTDUMPPOLICY_FUNCTION_TEST: [u16; 21] = wstr(*b"SoftpubDumpStructure\0");
/// softpub.h `#define SP_GENERIC_CERT_INIT_FUNCTION L"SoftpubDefCertInit"`; bindgen emits no wide-string macro.
pub static SP_GENERIC_CERT_INIT_FUNCTION: [u16; 19] = wstr(*b"SoftpubDefCertInit\0");
/// softpub.h `#define OFFICE_POLICY_PROVIDER_DLL_NAME L"WINTRUST.DLL"`; bindgen emits no wide-string macro.
pub static OFFICE_POLICY_PROVIDER_DLL_NAME: [u16; 13] = wstr(*b"WINTRUST.DLL\0");
/// softpub.h `#define OFFICE_INITPROV_FUNCTION L"OfficeInitializePolicy"`; bindgen emits no wide-string macro.
pub static OFFICE_INITPROV_FUNCTION: [u16; 23] = wstr(*b"OfficeInitializePolicy\0");
/// softpub.h `#define OFFICE_CLEANUPPOLICY_FUNCTION L"OfficeCleanupPolicy"`; bindgen emits no wide-string macro.
pub static OFFICE_CLEANUPPOLICY_FUNCTION: [u16; 20] = wstr(*b"OfficeCleanupPolicy\0");
/// softpub.h `#define HTTPS_FINALPOLICY_FUNCTION L"HTTPSFinalProv"`; bindgen emits no wide-string macro.
pub static HTTPS_FINALPOLICY_FUNCTION: [u16; 15] = wstr(*b"HTTPSFinalProv\0");
/// softpub.h `#define HTTPS_CERTTRUST_FUNCTION L"HTTPSCertificateTrust"`; bindgen emits no wide-string macro.
pub static HTTPS_CERTTRUST_FUNCTION: [u16; 22] = wstr(*b"HTTPSCertificateTrust\0");
/// softpub.h `#define GENERIC_CHAIN_FINALPOLICY_FUNCTION L"GenericChainFinalProv"`; bindgen emits no wide-string macro.
pub static GENERIC_CHAIN_FINALPOLICY_FUNCTION: [u16; 22] = wstr(*b"GenericChainFinalProv\0");
/// softpub.h `#define GENERIC_CHAIN_CERTTRUST_FUNCTION L"GenericChainCertificateTrust"`; bindgen emits no wide-string macro.
pub static GENERIC_CHAIN_CERTTRUST_FUNCTION: [u16; 29] = wstr(*b"GenericChainCertificateTrust\0");
/// softpub.h `#define DRIVER_INITPROV_FUNCTION L"DriverInitializePolicy"`; bindgen emits no wide-string macro.
pub static DRIVER_INITPROV_FUNCTION: [u16; 23] = wstr(*b"DriverInitializePolicy\0");
/// softpub.h `#define DRIVER_FINALPOLPROV_FUNCTION L"DriverFinalPolicy"`; bindgen emits no wide-string macro.
pub static DRIVER_FINALPOLPROV_FUNCTION: [u16; 18] = wstr(*b"DriverFinalPolicy\0");
/// softpub.h `#define DRIVER_CLEANUPPOLICY_FUNCTION L"DriverCleanupPolicy"`; bindgen emits no wide-string macro.
pub static DRIVER_CLEANUPPOLICY_FUNCTION: [u16; 20] = wstr(*b"DriverCleanupPolicy\0");

/// wintrust.h `#define WVT_ISINSTRUCT(t,s,f) (WVT_OFFSETOF(t,f) + sizeof(((t*)0)->f) <= (s))`:
/// the caller's cbStruct covers member `f` (an older, shorter struct revision does not). An
/// int in the C, so a BOOL here; `addr_of!` on an uninit place reads nothing, it only names
/// the field so its size can be taken.
#[macro_export]
macro_rules! WVT_ISINSTRUCT {
    ($t:ty, $s:expr, $f:ident $(,)?) => {{
        fn __field_size<T>(_: *const T) -> usize {
            core::mem::size_of::<T>()
        }
        let __u = core::mem::MaybeUninit::<$t>::uninit();
        let __size = __field_size(unsafe { core::ptr::addr_of!((*__u.as_ptr()).$f) });
        ((core::mem::offset_of!($t, $f) + __size) <= ($s) as usize) as i32
    }};
}
/// wintrust.h: `#define WVT_IS_CBSTRUCT_GT_MEMBEROFFSET(t,s,f) WVT_ISINSTRUCT(t,s,f)`.
#[macro_export]
macro_rules! WVT_IS_CBSTRUCT_GT_MEMBEROFFSET {
    ($t:ty, $s:expr, $f:ident $(,)?) => {
        $crate::WVT_ISINSTRUCT!($t, $s, $f)
    };
}

extern "system" {
    /// cryptuiapi.h; cryptui is a DELAY import of the cell (wintrust-cargo build.rs).
    pub fn CryptUIDlgCertMgr(pCryptUICertMgr: PCCRYPTUI_CERT_MGR_STRUCT) -> BOOL;
}
