//! rsaenh-rust prelude — the single import surface the translated modules use.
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
pub const SE_REGISTRY_KEY: _SE_OBJECT_TYPE = _SE_OBJECT_TYPE_SE_REGISTRY_KEY; // island enum // gen:c488da66716b
pub const SYMCRYPT_EXTERNAL_FAILURE: SYMCRYPT_ERROR = SYMCRYPT_ERROR_SYMCRYPT_EXTERNAL_FAILURE; // island enum // gen:63dd808e0744
pub const SYMCRYPT_NO_ERROR: SYMCRYPT_ERROR = SYMCRYPT_ERROR_SYMCRYPT_NO_ERROR; // island enum // gen:a770d6a8327d
pub const SYMCRYPT_NUMBER_FORMAT_LSB_FIRST: _SYMCRYPT_NUMBER_FORMAT = _SYMCRYPT_NUMBER_FORMAT_SYMCRYPT_NUMBER_FORMAT_LSB_FIRST; // island enum // gen:b68d2db21a6a
pub const SYMCRYPT_NUMBER_FORMAT_MSB_FIRST: _SYMCRYPT_NUMBER_FORMAT = _SYMCRYPT_NUMBER_FORMAT_SYMCRYPT_NUMBER_FORMAT_MSB_FIRST; // island enum // gen:2a88e943f21a
extern "C" {
    pub fn _aligned_free(block: *mut c_void); // ucrt-rust/src/align.rs // gen:ef0b7644bb91
    pub fn _aligned_malloc(size: usize, alignment: usize) -> *mut c_void; // ucrt-rust/src/align.rs // gen:aaa31956db47
    pub fn free(_Memory: *mut ::core::ffi::c_void); // tftpd-rust/src/types_i386.rs // gen:129efe726342
    pub fn malloc(_Size: usize) -> *mut ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:0a85876e0f04
    pub fn ros_dbg_log( cls: ::core::ffi::c_uint, ch: *mut __wine_debug_channel, file: *const ::core::ffi::c_char, func: *const ::core::ffi::c_char, line: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ... ) -> ::core::ffi::c_int; // winegdi-rust/src/types_i386.rs // gen:3291f684b033
    pub fn sprintf( _Dest: *mut ::core::ffi::c_char, _Format: *const ::core::ffi::c_char, ... ) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs // gen:511e7f039c95
    pub fn strcmp( _Str1: *const ::core::ffi::c_char, _Str2: *const ::core::ffi::c_char, ) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs // gen:a2142618ede5
    pub fn strlen(_Str: *const ::core::ffi::c_char) -> usize; // tftpd-rust/src/types_i386.rs // gen:94aae5f3c72f
}
extern "system" {
    pub fn CryptProtectData( pDataIn: *mut DATA_BLOB, szDataDescr: LPCWSTR, pOptionalEntropy: *mut DATA_BLOB, pvReserved: PVOID, pPromptStruct: *mut CRYPTPROTECT_PROMPTSTRUCT, dwFlags: DWORD, pDataOut: *mut DATA_BLOB, ) -> BOOL; // certmgr-rust/src/types_i386.rs // gen:8a09f92df356
    pub fn CryptUnprotectData( pDataIn: *mut DATA_BLOB, ppszDataDescr: *mut LPWSTR, pOptionalEntropy: *mut DATA_BLOB, pvReserved: PVOID, pPromptStruct: *mut CRYPTPROTECT_PROMPTSTRUCT, dwFlags: DWORD, pDataOut: *mut DATA_BLOB, ) -> BOOL; // certmgr-rust/src/types_i386.rs // gen:8f86909d8a22
    pub fn DeleteCriticalSection(arg1: PCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:7893eb6ab4e4
    pub fn DisableThreadLibraryCalls(arg1: HMODULE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:111127023c7f
    pub fn EnterCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:b4d73724c7aa
    pub fn GetSecurityDescriptorDacl( arg1: PSECURITY_DESCRIPTOR, arg2: LPBOOL, arg3: *mut PACL, arg4: LPBOOL, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:f8ba5f073a61
    pub fn GetSecurityDescriptorGroup( arg1: PSECURITY_DESCRIPTOR, arg2: *mut PSID, arg3: LPBOOL, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:f5bc0ff1b832
    pub fn GetSecurityDescriptorLength(arg1: PSECURITY_DESCRIPTOR) -> DWORD; // aclui-rust/src/types_i386.rs // gen:bbdee9516bb7
    pub fn GetSecurityDescriptorOwner( arg1: PSECURITY_DESCRIPTOR, arg2: *mut PSID, arg3: LPBOOL, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:ee1903be6195
    pub fn GetSecurityDescriptorSacl( arg1: PSECURITY_DESCRIPTOR, arg2: LPBOOL, arg3: *mut PACL, arg4: LPBOOL, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:4b3906e80170
    pub fn GetSecurityInfo( handle: HANDLE, ObjectType: SE_OBJECT_TYPE, SecurityInfo: SECURITY_INFORMATION, ppsidOwner: *mut PSID, ppsidGroup: *mut PSID, ppDacl: *mut PACL, ppSacl: *mut PACL, ppSecurityDescriptor: *mut PSECURITY_DESCRIPTOR, ) -> DWORD; // setupapi-rust/src/types_i386.rs // gen:1759d92915c0
    pub fn GetUserNameA(lpBuffer: LPSTR, pcbBuffer: LPDWORD) -> BOOL; // aclui-rust/src/types_i386.rs // gen:5ee1774e092d
    pub fn InitializeCriticalSectionEx( lpCriticalSection: LPCRITICAL_SECTION, dwSpinCount: u32, Flags: u32, ) -> BOOL; // msvcrt-sys/src/bindgen_i386.rs // gen:90fdae6c8e87
    pub fn LeaveCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:d32c25758174
    pub fn LocalFree(arg1: HLOCAL) -> HLOCAL; // aclui-rust/src/types_i386.rs // gen:7fcc067b765c
    pub fn RegCloseKey(hKey: HKEY) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:d83c13224bef
    pub fn RegCreateKeyExA( hKey: HKEY, lpSubKey: LPCSTR, Reserved: DWORD, lpClass: LPSTR, dwOptions: DWORD, samDesired: REGSAM, lpSecurityAttributes: LPSECURITY_ATTRIBUTES, phkResult: PHKEY, lpdwDisposition: PDWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:a9cd1c4e99f2
    pub fn RegDeleteKeyA(hKey: HKEY, lpSubKey: LPCSTR) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:f0125c1c036d
    pub fn RegEnumKeyExA( hKey: HKEY, dwIndex: DWORD, lpName: LPSTR, lpcchName: LPDWORD, lpReserved: LPDWORD, lpClass: LPSTR, lpcchClass: LPDWORD, lpftLastWriteTime: PFILETIME, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:b803d8f05287
    pub fn RegOpenKeyExA( arg1: HKEY, arg2: LPCSTR, arg3: DWORD, arg4: REGSAM, arg5: PHKEY, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:e57575460c08
    pub fn RegQueryValueExA( hKey: HKEY, lpValueName: LPCSTR, lpReserved: LPDWORD, lpType: LPDWORD, lpData: LPBYTE, lpcbData: LPDWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:6bcb7f4421b5
    pub fn RegSetValueExA( hKey: HKEY, lpValueName: LPCSTR, Reserved: DWORD, dwType: DWORD, lpData: *const BYTE, cbData: DWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:dc4e7a64bf23
    pub fn SetLastError(arg1: DWORD); // aclui-rust/src/types_i386.rs // gen:08f4ac87288b
    pub fn SetSecurityInfo( arg1: HANDLE, arg2: SE_OBJECT_TYPE, arg3: SECURITY_INFORMATION, arg4: PSID, arg5: PSID, arg6: PACL, arg7: PACL, ) -> DWORD; // setupapi-rust/src/types_i386.rs // gen:fdd92b7ef187
    pub fn lstrcpynA(arg1: LPSTR, arg2: LPCSTR, arg3: ::core::ffi::c_int) -> LPSTR; // aclui-rust/src/types_i386.rs // gen:dcf787d63821
    pub fn lstrlenW(arg1: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:244f3df56f54
}
// ==== end port resolve ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfExW, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, RtlUnicodeStringPrintf, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbLengthW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfExW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCbLengthW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};
pub use conutils_h::{AnsiText, Binary, CON_STREAM, CON_STREAM_MODE, CON_WRITE_FUNC, ConInitStdStreams, ConInitStdStreamsAndMode, ConMsgPrintf, ConMsgPuts, ConPrintf, ConPrintfV, ConPuts, ConResMsgPrintf, ConResMsgPrintfEx, ConResPrintf, ConResPrintfEx, ConResPrintfV, ConResPuts, ConResPutsEx, ConSetThreadUILanguage, ConStdStreamsSetCacheCodePage, ConStreamGetOSHandle, ConStreamInit, ConStreamInitEx, ConStreamSetCacheCodePage, ConStreamSetMode, ConStreamSetOSHandle, ConStreamWrite, ConWrite, INVALID_CP, K32LoadStringW, PCON_STREAM, StdErr, StdIn, StdOut, UTF16Text, UTF8Text, WideText, csStdErr, csStdIn, csStdOut};

// ==== port facts: constants evaluated by clang from the C headers (generated -- `rustconv port resolve`) ====
pub const SYMCRYPT_ASYM_ALIGN_VALUE: i32 = 0x10; // clang, implglue.c
pub const SYMCRYPT_RSAKEY_MAX_NUMOF_PRIMES: i32 = 2; // clang, implglue.c
// ==== end port facts ====

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// ==== end port local types ====

// ==== port externs: C functions declared outside the island -- c2rust signature, clang calling convention (generated -- `rustconv port resolve`) ====
extern "C" {
    pub fn SymCrypt3DesDecrypt(pExpandedKey: PCSYMCRYPT_3DES_EXPANDED_KEY, pbSrc: PCBYTE, pbDst: PBYTE); // implglue.c
    pub fn SymCrypt3DesEncrypt(pExpandedKey: PCSYMCRYPT_3DES_EXPANDED_KEY, pbSrc: PCBYTE, pbDst: PBYTE); // implglue.c
    pub fn SymCrypt3DesExpandKey(
        pExpandedKey: PSYMCRYPT_3DES_EXPANDED_KEY,
        pbKey: PCBYTE,
        cbKey: SIZE_T,
    ) -> SYMCRYPT_ERROR; // implglue.c
    pub fn SymCryptAesDecrypt(pExpandedKey: PCSYMCRYPT_AES_EXPANDED_KEY, pbSrc: PCBYTE, pbDst: PBYTE); // implglue.c
    pub fn SymCryptAesEncrypt(pExpandedKey: PCSYMCRYPT_AES_EXPANDED_KEY, pbSrc: PCBYTE, pbDst: PBYTE); // implglue.c
    pub fn SymCryptAesExpandKey(
        pExpandedKey: PSYMCRYPT_AES_EXPANDED_KEY,
        pbKey: PCBYTE,
        cbKey: SIZE_T,
    ) -> SYMCRYPT_ERROR; // implglue.c
    pub fn SymCryptAesKeyCopy(pSrc: PCSYMCRYPT_AES_EXPANDED_KEY, pDst: PSYMCRYPT_AES_EXPANDED_KEY); // implglue.c
    pub fn SymCryptCrtSolve(
        nCoprimes: UINT32,
        ppmCoprimes: *mut PCSYMCRYPT_MODULUS,
        ppeCrtInverses: *mut PCSYMCRYPT_MODELEMENT,
        ppeCrtRemainders: *mut PCSYMCRYPT_MODELEMENT,
        flags: UINT32,
        piSolution: PSYMCRYPT_INT,
        pbScratch: PBYTE,
        cbScratch: SIZE_T,
    ) -> SYMCRYPT_ERROR; // implglue.c
    pub fn SymCryptDesDecrypt(pExpandedKey: PCSYMCRYPT_DES_EXPANDED_KEY, pbSrc: PCBYTE, pbDst: PBYTE); // implglue.c
    pub fn SymCryptDesEncrypt(pExpandedKey: PCSYMCRYPT_DES_EXPANDED_KEY, pbSrc: PCBYTE, pbDst: PBYTE); // implglue.c
    pub fn SymCryptDesExpandKey(
        pExpandedKey: PSYMCRYPT_DES_EXPANDED_KEY,
        pbKey: PCBYTE,
        cbKey: SIZE_T,
    ) -> SYMCRYPT_ERROR; // implglue.c
    pub fn SymCryptDivisorFromModulus(pmSrc: PSYMCRYPT_MODULUS) -> PSYMCRYPT_DIVISOR; // implglue.c
    pub fn SymCryptHashAppend(pHash: PCSYMCRYPT_HASH, pState: PVOID, pbData: PCBYTE, cbData: SIZE_T); // implglue.c
    pub fn SymCryptHashInit(pHash: PCSYMCRYPT_HASH, pState: PVOID); // implglue.c
    pub fn SymCryptHashInputBlockSize(pHash: PCSYMCRYPT_HASH) -> SIZE_T; // implglue.c
    pub fn SymCryptHashResult(pHash: PCSYMCRYPT_HASH, pState: PVOID, pbResult: PBYTE, cbResult: SIZE_T); // implglue.c
    pub fn SymCryptHashResultSize(pHash: PCSYMCRYPT_HASH) -> SIZE_T; // implglue.c
    pub fn SymCryptIntBitsizeOfValue(piSrc: PCSYMCRYPT_INT) -> UINT32; // implglue.c
    pub fn SymCryptIntCreate(pbBuffer: PBYTE, cbBuffer: SIZE_T, nDigits: UINT32) -> PSYMCRYPT_INT; // implglue.c
    pub fn SymCryptIntDivMod(
        piSrc: PCSYMCRYPT_INT,
        pdDivisor: PCSYMCRYPT_DIVISOR,
        piQuotient: PSYMCRYPT_INT,
        piRemainder: PSYMCRYPT_INT,
        pbScratch: PBYTE,
        cbScratch: SIZE_T,
    ); // implglue.c
    pub fn SymCryptIntFromModulus(pmSrc: PSYMCRYPT_MODULUS) -> PSYMCRYPT_INT; // implglue.c
    pub fn SymCryptIntGetValue(
        piSrc: PCSYMCRYPT_INT,
        pbDst: PBYTE,
        cbDst: SIZE_T,
        format: SYMCRYPT_NUMBER_FORMAT,
    ) -> SYMCRYPT_ERROR; // implglue.c
    pub fn SymCryptIntIsLessThan(piSrc1: PCSYMCRYPT_INT, piSrc2: PCSYMCRYPT_INT) -> UINT32; // implglue.c
    pub fn SymCryptIntSetValue(
        pbSrc: PCBYTE,
        cbSrc: SIZE_T,
        format: SYMCRYPT_NUMBER_FORMAT,
        piDst: PSYMCRYPT_INT,
    ) -> SYMCRYPT_ERROR; // implglue.c
    pub fn SymCryptIntSetValueUint64(u64Src: UINT64, piDst: PSYMCRYPT_INT); // implglue.c
    pub fn SymCryptIntToModElement(
        piSrc: PCSYMCRYPT_INT,
        pmMod: PCSYMCRYPT_MODULUS,
        peDst: PSYMCRYPT_MODELEMENT,
        pbScratch: PBYTE,
        cbScratch: SIZE_T,
    ); // implglue.c
    pub fn SymCryptModElementCreate(
        pbBuffer: PBYTE,
        cbBuffer: SIZE_T,
        pmMod: PCSYMCRYPT_MODULUS,
    ) -> PSYMCRYPT_MODELEMENT; // implglue.c
    pub fn SymCryptModElementGetValue(
        pmMod: PCSYMCRYPT_MODULUS,
        peSrc: PCSYMCRYPT_MODELEMENT,
        pbDst: PBYTE,
        cbDst: SIZE_T,
        format: SYMCRYPT_NUMBER_FORMAT,
        pbScratch: PBYTE,
        cbScratch: SIZE_T,
    ) -> SYMCRYPT_ERROR; // implglue.c
    pub fn SymCryptModElementSetValue(
        pbSrc: PCBYTE,
        cbSrc: SIZE_T,
        format: SYMCRYPT_NUMBER_FORMAT,
        pmMod: PCSYMCRYPT_MODULUS,
        peDst: PSYMCRYPT_MODELEMENT,
        pbScratch: PBYTE,
        cbScratch: SIZE_T,
    ) -> SYMCRYPT_ERROR; // implglue.c
    pub fn SymCryptModExp(
        pmMod: PCSYMCRYPT_MODULUS,
        peBase: PCSYMCRYPT_MODELEMENT,
        piExp: PCSYMCRYPT_INT,
        nBitsExp: UINT32,
        flags: UINT32,
        peDst: PSYMCRYPT_MODELEMENT,
        pbScratch: PBYTE,
        cbScratch: SIZE_T,
    ); // implglue.c
    pub fn SymCryptRc2Decrypt(pExpandedKey: PCSYMCRYPT_RC2_EXPANDED_KEY, pbSrc: PCBYTE, pbDst: PBYTE); // implglue.c
    pub fn SymCryptRc2Encrypt(pExpandedKey: PCSYMCRYPT_RC2_EXPANDED_KEY, pbSrc: PCBYTE, pbDst: PBYTE); // implglue.c
    pub fn SymCryptRc2ExpandKeyEx(
        pExpandedKey: PSYMCRYPT_RC2_EXPANDED_KEY,
        pbKey: PCBYTE,
        cbKey: SIZE_T,
        effectiveKeySizeInBits: UINT32,
    ) -> SYMCRYPT_ERROR; // implglue.c
    pub fn SymCryptRc4Crypt(pState: PSYMCRYPT_RC4_STATE, pbSrc: PCBYTE, pbDst: PBYTE, cbData: SIZE_T); // implglue.c
    pub fn SymCryptRc4Init(pState: PSYMCRYPT_RC4_STATE, pbKey: PCBYTE, cbKey: SIZE_T)
        -> SYMCRYPT_ERROR; // implglue.c
    pub fn SymCryptRsakeyAllocate(pParams: PCSYMCRYPT_RSA_PARAMS, flags: UINT32) -> PSYMCRYPT_RSAKEY; // implglue.c
    pub fn SymCryptRsakeyFree(pkObj: PSYMCRYPT_RSAKEY); // implglue.c
    pub fn SymCryptRsakeyGenerate(
        pkRsakey: PSYMCRYPT_RSAKEY,
        pu64PubExp: PCUINT64,
        nPubExp: UINT32,
        flags: UINT32,
    ) -> SYMCRYPT_ERROR; // implglue.c
    pub fn SymCryptRsakeyGetCrtValue(
        pkRsakey: PCSYMCRYPT_RSAKEY,
        ppCrtExponents: *mut PBYTE,
        pcbCrtExponents: *mut SIZE_T,
        nCrtExponents: UINT32,
        pbCrtCoefficient: PBYTE,
        cbCrtCoefficient: SIZE_T,
        pbPrivateExponent: PBYTE,
        cbPrivateExponent: SIZE_T,
        numFormat: SYMCRYPT_NUMBER_FORMAT,
        flags: UINT32,
    ) -> SYMCRYPT_ERROR; // implglue.c
    pub fn SymCryptRsakeyGetValue(
        pkRsakey: PCSYMCRYPT_RSAKEY,
        pbModulus: PBYTE,
        cbModulus: SIZE_T,
        pu64PubExp: PUINT64,
        nPubExp: UINT32,
        ppPrimes: *mut PBYTE,
        pcbPrimes: *mut SIZE_T,
        nPrimes: UINT32,
        numFormat: SYMCRYPT_NUMBER_FORMAT,
        flags: UINT32,
    ) -> SYMCRYPT_ERROR; // implglue.c
    pub fn SymCryptRsakeyHasPrivateKey(pkRsakey: PCSYMCRYPT_RSAKEY) -> BOOLEAN; // implglue.c
    pub fn SymCryptRsakeySetValue(
        pbModulus: PCBYTE,
        cbModulus: SIZE_T,
        pu64PubExp: PCUINT64,
        nPubExp: UINT32,
        ppPrimes: *mut PCBYTE,
        pcbPrimes: *mut SIZE_T,
        nPrimes: UINT32,
        numFormat: SYMCRYPT_NUMBER_FORMAT,
        flags: UINT32,
        pkRsakey: PSYMCRYPT_RSAKEY,
    ) -> SYMCRYPT_ERROR; // implglue.c
    pub fn SymCryptRsakeySizeofModulus(pkRsakey: PCSYMCRYPT_RSAKEY) -> UINT32; // implglue.c
    pub fn SymCryptRsakeySizeofPrime(pkRsakey: PCSYMCRYPT_RSAKEY, index: UINT32) -> UINT32; // implglue.c
    pub fn SymCryptSizeofIntFromDigits(nDigits: UINT32) -> UINT32; // implglue.c
    pub fn SymCryptSizeofModElementFromModulus(pmMod: PCSYMCRYPT_MODULUS) -> UINT32; // implglue.c
}
extern "system" {
    pub fn SystemFunction036(_: PVOID, _: ULONG) -> BOOLEAN; // implglue.c
}
pub use crate::prelude::SystemFunction036 as RtlGenRandom; // sdk alias
// ==== end port externs ====

// ==== port resolve: wine debug channels (generated) ====
#[repr(C)]
pub struct __wine_debug_channel { // wine/debug.h
    pub flags: ::core::ffi::c_uchar,
    pub name: [::core::ffi::c_char; 15],
}
pub static mut __wine_dbch_handle: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x68\x61\x6e\x64\x6c\x65\x00\x00\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch___default: *mut __wine_debug_channel =
    unsafe { &raw mut __wine_dbch_handle };
// ==== end wine debug channels ====

// ==== port macros: SDK header macros, lowered from the preprocessor's own expansion (generated -- re-run `rustconv port macros`) ====
#[macro_export] macro_rules! GET_ALG_CLASS { ($p0:expr $(,)?) => { (::win32macros_rust::c_arith::c_and($p0, (7i32 << 13i32))) }; } // gen:dda648b8d871
#[macro_export] macro_rules! GET_ALG_SID { ($p0:expr $(,)?) => { (::win32macros_rust::c_arith::c_and($p0, 511i32)) }; } // gen:ae270d008e49
#[macro_export] macro_rules! GET_ALG_TYPE { ($p0:expr $(,)?) => { (::win32macros_rust::c_arith::c_and($p0, (15i32 << 9i32))) }; } // gen:f7af59ee59ef
#[macro_export] macro_rules! SYMCRYPT_ASYM_ALIGN_UP { ($p0:expr $(,)?) => { ((((((($p0) as SIZE_T) + 16) - 1) & (((!(16 - 1))) as SIZE_T))) as PBYTE) }; } // gen:7e1a4ac04928
#[macro_export] macro_rules! SYMCRYPT_MAX { ($p0:expr, $p1:expr $(,)?) => { (if ((($p0 > $p1) as c_int)) as isize != 0 { $p0 } else { $p1 }) }; } // gen:0bc2100cc719
#[macro_export] macro_rules! SYMCRYPT_SCRATCH_BYTES_FOR_COMMON_MOD_OPERATIONS { ($p0:expr $(,)?) => { (::win32macros_rust::c_arith::c_add((::win32macros_rust::c_arith::c_mul((::win32macros_rust::c_arith::c_mul(2i32, $p0)), 16i32)), (::win32macros_rust::c_arith::c_mul((::win32macros_rust::c_arith::c_add((::win32macros_rust::c_arith::c_mul(2i32, $p0)), 1i32)), 16i32)))) }; } // gen:60e3f249db45
#[macro_export] macro_rules! SYMCRYPT_SCRATCH_BYTES_FOR_CRT_SOLUTION { ($p0:expr $(,)?) => { (((((((::win32macros_rust::c_arith::c_mul($p0, 16i32))) as usize) + core::mem::size_of::<SYMCRYPT_INT>()) + (((::win32macros_rust::c_arith::c_mul($p0, 16i32))) as usize)) + ((((::win32macros_rust::c_arith::c_mul((::win32macros_rust::c_arith::c_mul(2i32, $p0)), 16i32))) as usize) + core::mem::size_of::<SYMCRYPT_INT>())) + (((::win32macros_rust::c_arith::c_promote(if (((::win32macros_rust::c_arith::c_gt((::win32macros_rust::c_arith::c_add((::win32macros_rust::c_arith::c_mul((::win32macros_rust::c_arith::c_mul(2i32, $p0)), 16i32)), (::win32macros_rust::c_arith::c_mul((::win32macros_rust::c_arith::c_add((::win32macros_rust::c_arith::c_mul(2i32, $p0)), 1i32)), 16i32)))), (::win32macros_rust::c_arith::c_mul(16i32, (::win32macros_rust::c_arith::c_mul(2i32, $p0)))))) as c_int)) as isize != 0 { (::win32macros_rust::c_arith::c_add((::win32macros_rust::c_arith::c_mul((::win32macros_rust::c_arith::c_mul(2i32, $p0)), 16i32)), (::win32macros_rust::c_arith::c_mul((::win32macros_rust::c_arith::c_add((::win32macros_rust::c_arith::c_mul(2i32, $p0)), 1i32)), 16i32)))) } else { (::win32macros_rust::c_arith::c_mul(16i32, (::win32macros_rust::c_arith::c_mul(2i32, $p0)))) }))) as usize)) }; } // gen:13427613b37a
#[macro_export] macro_rules! SYMCRYPT_SCRATCH_BYTES_FOR_INT_DIVMOD { ($p0:expr, $p1:expr $(,)?) => { (::win32macros_rust::c_arith::c_mul((::win32macros_rust::c_arith::c_add($p0, 1i32)), 16i32)) }; } // gen:426c9b7253a3
#[macro_export] macro_rules! SYMCRYPT_SCRATCH_BYTES_FOR_MODEXP { ($p0:expr $(,)?) => { (::win32macros_rust::c_arith::c_add((::win32macros_rust::c_arith::c_mul(((1i32 << 6i32) + 2i32), (::win32macros_rust::c_arith::c_mul($p0, 16i32)))), (::win32macros_rust::c_arith::c_add((::win32macros_rust::c_arith::c_mul((::win32macros_rust::c_arith::c_mul(2i32, $p0)), 16i32)), (::win32macros_rust::c_arith::c_mul((::win32macros_rust::c_arith::c_add((::win32macros_rust::c_arith::c_mul(2i32, $p0)), 1i32)), 16i32)))))) }; } // gen:918af8763b4c
#[macro_export] macro_rules! SYMCRYPT_SIZEOF_MODELEMENT_FROM_BITS { ($p0:expr $(,)?) => { (::win32macros_rust::c_arith::c_mul((::win32macros_rust::c_arith::c_add((::win32macros_rust::c_arith::c_div($p0, (8i32 * 16i32))), (::win32macros_rust::c_arith::c_div((::win32macros_rust::c_arith::c_add((::win32macros_rust::c_arith::c_and($p0, ((8i32 * 16i32) - 1i32))), ((8i32 * 16i32) - 1i32))), (8i32 * 16i32))))), 16i32)) }; } // gen:f7db8ecab513
#[macro_export] macro_rules! min { ($p0:expr, $p1:expr $(,)?) => { (if ((($p0 < $p1) as c_int)) as isize != 0 { $p0 } else { $p1 }) }; } // gen:fb1d8a90940a
pub const HKEY_CURRENT_USER: HKEY = ((((((0x80000001u32) as LONG)) as LONG_PTR)) as HKEY); // gen:f003d9cba1a1
pub const HKEY_LOCAL_MACHINE: HKEY = ((((((0x80000002u32) as LONG)) as LONG_PTR)) as HKEY); // gen:6463b26ca00d
pub const NTE_BAD_ALGID: HRESULT = ((0x80090008u32) as HRESULT); // gen:294cfca1f4f8
pub const NTE_BAD_DATA: HRESULT = ((0x80090005u32) as HRESULT); // gen:aac641299f8a
pub const NTE_BAD_FLAGS: HRESULT = ((0x80090009u32) as HRESULT); // gen:2efa8f945900
pub const NTE_BAD_HASH: HRESULT = ((0x80090002u32) as HRESULT); // gen:509d1a4fd9a0
pub const NTE_BAD_HASH_STATE: HRESULT = ((0x8009000Cu32) as HRESULT); // gen:63ce4b038e57
pub const NTE_BAD_KEY: HRESULT = ((0x80090003u32) as HRESULT); // gen:66294e8c8a77
pub const NTE_BAD_KEYSET: HRESULT = ((0x80090016u32) as HRESULT); // gen:42e4382c654b
pub const NTE_BAD_KEY_STATE: HRESULT = ((0x8009000Bu32) as HRESULT); // gen:aa30119bd3ac
pub const NTE_BAD_LEN: HRESULT = ((0x80090004u32) as HRESULT); // gen:0d11a4d87639
pub const NTE_BAD_PUBLIC_KEY: HRESULT = ((0x80090015u32) as HRESULT); // gen:56dd89d8ec1e
pub const NTE_BAD_SIGNATURE: HRESULT = ((0x80090006u32) as HRESULT); // gen:caae06333d02
pub const NTE_BAD_TYPE: HRESULT = ((0x8009000Au32) as HRESULT); // gen:3a73574a1594
pub const NTE_BAD_UID: HRESULT = ((0x80090001u32) as HRESULT); // gen:34bb208d5350
pub const NTE_EXISTS: HRESULT = ((0x8009000Fu32) as HRESULT); // gen:51a7553449dc
pub const NTE_FAIL: HRESULT = ((0x80090020u32) as HRESULT); // gen:069c35e0fb39
pub const NTE_NO_KEY: HRESULT = ((0x8009000Du32) as HRESULT); // gen:91cd44810d90
pub const NTE_NO_MEMORY: HRESULT = ((0x8009000Eu32) as HRESULT); // gen:17b25187817a
pub use crate::{GET_ALG_CLASS, GET_ALG_SID, GET_ALG_TYPE, SYMCRYPT_ASYM_ALIGN_UP, SYMCRYPT_MAX, SYMCRYPT_SCRATCH_BYTES_FOR_COMMON_MOD_OPERATIONS, SYMCRYPT_SCRATCH_BYTES_FOR_CRT_SOLUTION, SYMCRYPT_SCRATCH_BYTES_FOR_INT_DIVMOD, SYMCRYPT_SCRATCH_BYTES_FOR_MODEXP, SYMCRYPT_SIZEOF_MODELEMENT_FROM_BITS, min};
// ==== end SDK header macros ====

// hand-edited, so kept out of the generated block below (generated_items.py); delete to regenerate
// dll/win32/rsaenh/implglue.h:61: header-inline `finalize_hash_impl`
#[allow(dead_code)]
#[inline]
pub unsafe fn finalize_hash_impl(hash: *mut hash, hash_value: *mut BYTE, hash_size: DWORD) {
    SymCryptHashResult((*hash).desc, (&raw mut (*hash).state).cast(), hash_value, (hash_size) as SIZE_T);
}
// hand-edited, so kept out of the generated block below (generated_items.py); delete to regenerate
// dll/win32/rsaenh/implglue.h:71: header-inline `hash_block_len_impl`
#[allow(dead_code)]
#[inline]
pub unsafe fn hash_block_len_impl(hash: *const hash) -> DWORD {
    (SymCryptHashInputBlockSize((*hash).desc)) as u32
}
// hand-edited, so kept out of the generated block below (generated_items.py); delete to regenerate
// dll/win32/rsaenh/implglue.h:66: header-inline `hash_len_impl`
#[allow(dead_code)]
#[inline]
pub unsafe fn hash_len_impl(hash: *const hash) -> DWORD {
    (SymCryptHashResultSize((*hash).desc)) as u32
}
// hand-edited, so kept out of the generated block below (generated_items.py); delete to regenerate
// dll/win32/rsaenh/implglue.h:56: header-inline `update_hash_impl`
#[allow(dead_code)]
#[inline]
pub unsafe fn update_hash_impl(hash: *mut hash, data: *const BYTE, len: DWORD) {
    SymCryptHashAppend((*hash).desc, (&raw mut (*hash).state).cast(), data, (len) as SIZE_T);
}

// ==== port macros: the module's own C macros (generated -- `rustconv port macros`) ====
// dll/win32/rsaenh/handle.c:36: #define HANDLE2INDEX(h) ((h)-1) // gen:1853bcdfecf5
#[allow(unused_macros)]
macro_rules! HANDLE2INDEX {
    ($h:expr $(,)?) => {
        (::win32macros_rust::c_arith::c_sub(($h), 1i32))
    };
}
#[allow(unused_imports)]
pub(crate) use HANDLE2INDEX;
// dll/win32/rsaenh/handle.c:37: #define INDEX2HANDLE(i) ((i)+1) // gen:795b9678b14c
#[allow(unused_macros)]
macro_rules! INDEX2HANDLE {
    ($i:expr $(,)?) => {
        (::win32macros_rust::c_arith::c_add(($i), 1i32))
    };
}
#[allow(unused_imports)]
pub(crate) use INDEX2HANDLE;
// dll/win32/rsaenh/rsaenh.c:158: #define RSAENH_MIN(a, b) ((a)<(b)?(a):(b)) // gen:21aaafdce4b7
#[allow(unused_macros)]
macro_rules! RSAENH_MIN {
    ($a:expr, $b:expr $(,)?) => {
        (if ($a) < ($b) { $a } else { $b })
    };
}
#[allow(unused_imports)]
pub(crate) use RSAENH_MIN;
// ==== end port macros ====
