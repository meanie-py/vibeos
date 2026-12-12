//! mscoree-rust prelude — the single import surface the translated modules use.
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

// ================= hand =======================================================================
// winbase.h `INIT_ONCE_STATIC_INIT` = RTL_RUN_ONCE_INIT `{0}`: all zeroes (as dpnet/mfplat).
pub const INIT_ONCE_STATIC_INIT: INIT_ONCE = unsafe { core::mem::zeroed() };

// The island re-exports the base NT identity: pub use ntdll_sys::nt::*;

// ==== port macros: the module's own C macros (generated -- `rustconv port macros`) ====
// dll/win32/mscoree/metahost.c:1427: #define IS_OPTION_FALSE(ch) ((ch) == 'n' || (ch) == 'N' || (ch) == 'f' || (ch) == 'F' || (ch) == '0') // gen:6da500ed9dac
#[allow(unused_macros)]
macro_rules! IS_OPTION_FALSE {
    ($ch:expr $(,)?) => {
        (($ch) as u8 == b'n' || ($ch) as u8 == b'N' || ($ch) as u8 == b'f' || ($ch) as u8 == b'F' || ($ch) as u8 == b'0')
    };
}
#[allow(unused_imports)]
pub(crate) use IS_OPTION_FALSE;
// dll/win32/mscoree/metahost.c:1425: #define IS_OPTION_TRUE(ch) ((ch) == 'y' || (ch) == 'Y' || (ch) == 't' || (ch) == 'T' || (ch) == '1') // gen:ddf1a50d93db
#[allow(unused_macros)]
macro_rules! IS_OPTION_TRUE {
    ($ch:expr $(,)?) => {
        (($ch) as u8 == b'y' || ($ch) as u8 == b'Y' || ($ch) as u8 == b't' || ($ch) as u8 == b'T' || ($ch) as u8 == b'1')
    };
}
#[allow(unused_imports)]
pub(crate) use IS_OPTION_TRUE;
// ==== end port macros ====

// ==== port resolve: tree consensus (generated -- re-run `rustconv port resolve`) ====
pub const CLSCTX_INPROC_SERVER: DWORD = 0x1; // acppage-rust/src/prelude.rs // gen:b43ac871f918
pub const COINIT_APARTMENTTHREADED: tagCOINIT = tagCOINIT_COINIT_APARTMENTTHREADED; // island enum // gen:7310b6b36881
pub const METAHOST_POLICY_APPLY_UPGRADE_POLICY: __WIDL_metahost_generated_name_0000001D = __WIDL_metahost_generated_name_0000001D_METAHOST_POLICY_APPLY_UPGRADE_POLICY; // island enum // gen:c988ef37a19e
pub const METAHOST_POLICY_USE_PROCESS_IMAGE_PATH: __WIDL_metahost_generated_name_0000001D = __WIDL_metahost_generated_name_0000001D_METAHOST_POLICY_USE_PROCESS_IMAGE_PATH; // island enum // gen:215e4564c196
pub const MONO_AOT_MODE_INTERP_ONLY: MonoAotMode = MonoAotMode_MONO_AOT_MODE_INTERP_ONLY; // island enum // gen:47ccf594dd4b
pub const MONO_AOT_MODE_NONE: MonoAotMode = MonoAotMode_MONO_AOT_MODE_NONE; // island enum // gen:d8af04a9bfc6
pub const MONO_IMAGE_OK: MonoImageOpenStatus = MonoImageOpenStatus_MONO_IMAGE_OK; // island enum // gen:bb60dbcff568
pub const RUNTIME_INFO_UPGRADE_VERSION: RUNTIME_INFO_FLAGS = RUNTIME_INFO_FLAGS_RUNTIME_INFO_UPGRADE_VERSION; // island enum // gen:4d4e68b834e2
pub const TLS_OUT_OF_INDEXES: DWORD = 0xFFFF_FFFF; // comdlg32-rust/src/prelude.rs // gen:a6cc0b016cdf
pub const VT_UNKNOWN: u16 = 13; // mf-rust/src/prelude.rs // gen:e39bfb010e19
pub type __tagVARIANT = tagVARIANT__bindgen_ty_1___tagVARIANT; // island nested // gen:55ad3a256248
extern "C" {
    pub fn _strnicmp( _Str1: *const ::core::ffi::c_char, _Str2: *const ::core::ffi::c_char, _MaxCount: usize, ) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs // gen:1a30cc04baef
    pub fn _wgetenv(_VarName: *const u16) -> *mut u16; // tftpd-rust/src/types_i386.rs // gen:3aff7d10e2fa
    pub fn atoi(_Str: *const ::core::ffi::c_char) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs // gen:8bb93231ce47
    pub fn calloc(_NumOfElements: usize, _SizeOfElements: usize) -> *mut ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:ac9fcfaa03b4
    pub fn free(_Memory: *mut ::core::ffi::c_void); // tftpd-rust/src/types_i386.rs // gen:129efe726342
    pub fn getenv(_VarName: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char; // tftpd-rust/src/types_i386.rs // gen:ed78db4f544f
    pub fn malloc(_Size: usize) -> *mut ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:0a85876e0f04
    pub fn memchr( _Buf: *const ::core::ffi::c_void, _Val: ::core::ffi::c_int, _MaxCount: usize, ) -> *const ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:c31862bc5f19
    pub fn ros_dbg_log( cls: ::core::ffi::c_uint, ch: *mut __wine_debug_channel, file: *const ::core::ffi::c_char, func: *const ::core::ffi::c_char, line: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ... ) -> ::core::ffi::c_int; // winegdi-rust/src/types_i386.rs // gen:3291f684b033
    pub fn sprintf( _Dest: *mut ::core::ffi::c_char, _Format: *const ::core::ffi::c_char, ... ) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs // gen:511e7f039c95
    pub fn strchr( _Str: *const ::core::ffi::c_char, _Val: ::core::ffi::c_int, ) -> *const ::core::ffi::c_char; // tftpd-rust/src/types_i386.rs // gen:7dc86cb66122
    pub fn strcmp( _Str1: *const ::core::ffi::c_char, _Str2: *const ::core::ffi::c_char, ) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs // gen:a2142618ede5
    pub fn strcpy( _Dest: *mut ::core::ffi::c_char, _Source: *const ::core::ffi::c_char, ) -> *mut ::core::ffi::c_char; // tftpd-rust/src/types_i386.rs // gen:754d59edd197
    pub fn strlen(_Str: *const ::core::ffi::c_char) -> usize; // tftpd-rust/src/types_i386.rs // gen:94aae5f3c72f
    pub fn strrchr( _Str: *const ::core::ffi::c_char, _Ch: ::core::ffi::c_int, ) -> *const ::core::ffi::c_char; // tftpd-rust/src/types_i386.rs // gen:974115e27719
    pub fn wcscat(_Dest: *mut u16, _Source: *const u16) -> *mut u16; // tftpd-rust/src/types_i386.rs // gen:767b1e10ba3e
    pub fn wcschr(_Str: *const u16, _Ch: u16) -> *const u16; // tftpd-rust/src/types_i386.rs // gen:353263a15129
    pub fn wcscmp(_Str1: *const u16, _Str2: *const u16) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs // gen:2fd78daa01b3
    pub fn wcscpy(_Dest: *mut u16, _Source: *const u16) -> *mut u16; // tftpd-rust/src/types_i386.rs // gen:7dd539a8e42e
    pub fn wcslen(_Str: *const u16) -> usize; // tftpd-rust/src/types_i386.rs // gen:9965a43d4532
    pub fn wcsncmp(_Str1: *const u16, _Str2: *const u16, _MaxCount: usize) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs // gen:a98bda7b6939
    pub fn wcsrchr(_Str: *const u16, _Ch: u16) -> *const u16; // tftpd-rust/src/types_i386.rs // gen:189ab473992d
    pub fn wcstok(_Str: *mut u16, _Delim: *const u16) -> *mut u16; // tftpd-rust/src/types_i386.rs // gen:b4150fe29497
    pub fn wine_dbg_printf(format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int; // winegdi-rust/src/types_i386.rs // gen:fd01fecb35ba
    pub static IID_IEnumUnknown: GUID; // aclui-rust/src/types_amd64.rs // gen:0b52c2fe2496
    pub static IID_IStream: GUID; // aclui-rust/src/types_amd64.rs // gen:fa5c22881679
}
extern "system" {
    pub fn CloseHandle(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:4a43278b42fd
    pub fn CoCreateInstance( rclsid: *const CLSID, pUnkOuter: LPUNKNOWN, dwClsContext: DWORD, iid: *const IID, ppv: *mut LPVOID, ) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:37c979b076a1
    pub fn CoInitialize(lpReserved: LPVOID) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:d94f033775ad
    pub fn CoInitializeEx(lpReserved: LPVOID, dwCoInit: DWORD) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:2431352e9bcb
    pub fn CoUninitialize(); // aclui-rust/src/types_i386.rs // gen:663c56975056
    pub fn CommandLineToArgvW(arg1: LPCWSTR, arg2: *mut ::core::ffi::c_int) -> *mut LPWSTR; // acppage-rust/src/types_i386.rs // gen:843ff5d41013
    pub fn CreateFileMappingW( arg1: HANDLE, arg2: LPSECURITY_ATTRIBUTES, arg3: DWORD, arg4: DWORD, arg5: DWORD, arg6: LPCWSTR, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:8dbb86e9775c
    pub fn CreateFileW( arg1: LPCWSTR, arg2: DWORD, arg3: DWORD, arg4: LPSECURITY_ATTRIBUTES, arg5: DWORD, arg6: DWORD, arg7: HANDLE, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:90b2fdf62411
    pub fn CreateProcessW( arg1: LPCWSTR, arg2: LPWSTR, arg3: LPSECURITY_ATTRIBUTES, arg4: LPSECURITY_ATTRIBUTES, arg5: BOOL, arg6: DWORD, arg7: PVOID, arg8: LPCWSTR, arg9: LPSTARTUPINFOW, arg10: LPPROCESS_INFORMATION, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:fd1fce13f31c
    pub fn DisableThreadLibraryCalls(arg1: HMODULE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:111127023c7f
    pub fn DuplicateHandle( arg1: HANDLE, arg2: HANDLE, arg3: HANDLE, arg4: PHANDLE, arg5: DWORD, arg6: BOOL, arg7: DWORD, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:adcab531758b
    pub fn EnterCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:b4d73724c7aa
    pub fn ExitProcess(arg1: UINT) -> !; // aclui-rust/src/types_i386.rs // gen:d346b8e3eada
    pub fn FindActCtxSectionGuid( arg1: DWORD, arg2: *const GUID, arg3: ULONG, arg4: *const GUID, arg5: PACTCTX_SECTION_KEYED_DATA, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:ef1e6f10c06d
    pub fn FreeLibrary(arg1: HMODULE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:fcc80d36382e
    pub fn GetCommandLineW() -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:127f73cc1f5f
    pub fn GetCurrentProcess() -> HANDLE; // aclui-rust/src/types_i386.rs // gen:0dfc645e02a4
    pub fn GetEnvironmentVariableA(arg1: LPCSTR, arg2: LPSTR, arg3: DWORD) -> DWORD; // aclui-rust/src/types_i386.rs // gen:59eb4ab3fdc7
    pub fn GetFileAttributesW(lpFileName: LPCWSTR) -> DWORD; // aclui-rust/src/types_i386.rs // gen:9a4eff018916
    pub fn GetLastError() -> DWORD; // aclui-rust/src/types_i386.rs // gen:50e246193424
    pub fn GetModuleFileNameW(hModule: HINSTANCE, lpFilename: LPWSTR, nSize: DWORD) -> DWORD; // aclui-rust/src/types_i386.rs // gen:43bdbe105f12
    pub fn GetModuleHandleA(arg1: LPCSTR) -> HMODULE; // aclui-rust/src/types_i386.rs // gen:f6b080237bcc
    pub fn GetModuleHandleW(arg1: LPCWSTR) -> HMODULE; // aclui-rust/src/types_i386.rs // gen:be8cca7cb13f
    pub fn GetProcAddress(arg1: HINSTANCE, arg2: LPCSTR) -> FARPROC; // aclui-rust/src/types_i386.rs // gen:2f213353c565
    pub fn GetSystemDirectoryW(arg1: LPWSTR, arg2: UINT) -> UINT; // aclui-rust/src/types_i386.rs // gen:c8aa2a87df2b
    pub fn GetWindowsDirectoryW(arg1: LPWSTR, arg2: UINT) -> UINT; // aclui-rust/src/types_i386.rs // gen:6b988ffe950e
    pub fn HeapAlloc(arg1: HANDLE, arg2: DWORD, arg3: SIZE_T) -> PVOID; // aclui-rust/src/types_i386.rs // gen:3aaa7317691b
    pub fn HeapCreate(arg1: DWORD, arg2: SIZE_T, arg3: SIZE_T) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:28b3eb8611b5
    pub fn HeapDestroy(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:62f88ac42fb0
    pub fn HeapFree(arg1: HANDLE, arg2: DWORD, arg3: PVOID) -> BOOL; // aclui-rust/src/types_i386.rs // gen:cd40b76d9b6b
    pub fn ImageNtHeader(arg1: PVOID) -> PIMAGE_NT_HEADERS; // drwtsn32-rust/src/types_i386.rs // gen:e25d3b0677c5
    pub fn ImageRvaToVa( arg1: PIMAGE_NT_HEADERS, arg2: PVOID, arg3: ULONG, arg4: *mut PIMAGE_SECTION_HEADER, ) -> PVOID; // drwtsn32-rust/src/types_i386.rs // gen:fb986d62bad2
    pub fn InitOnceExecuteOnce( InitOnce: PINIT_ONCE, InitFn: PINIT_ONCE_FN, Parameter: PVOID, Context: *mut LPVOID, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:83c0e9b23bf1
    pub fn InitializeCriticalSectionEx( lpCriticalSection: LPCRITICAL_SECTION, dwSpinCount: u32, Flags: u32, ) -> BOOL; // msvcrt-sys/src/bindgen_i386.rs // gen:90fdae6c8e87
    pub fn IsWow64Process(arg1: HANDLE, arg2: PBOOL) -> BOOL; // aclui-rust/src/types_i386.rs // gen:6144d25fd435
    pub fn LeaveCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:d32c25758174
    pub fn LoadLibraryA(arg1: LPCSTR) -> HINSTANCE; // aclui-rust/src/types_i386.rs // gen:fd1cf5811182
    pub fn LoadLibraryW(arg1: LPCWSTR) -> HINSTANCE; // aclui-rust/src/types_i386.rs // gen:5bdbdeebfcb7
    pub fn LocalFree(arg1: HLOCAL) -> HLOCAL; // aclui-rust/src/types_i386.rs // gen:7fcc067b765c
    pub fn MapViewOfFile( arg1: HANDLE, arg2: DWORD, arg3: DWORD, arg4: DWORD, arg5: SIZE_T, ) -> PVOID; // aclui-rust/src/types_i386.rs // gen:dbd1b9e35493
    pub fn MultiByteToWideChar( arg1: UINT, arg2: DWORD, arg3: LPCSTR, arg4: ::core::ffi::c_int, arg5: LPWSTR, arg6: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:364345b52ec2
    pub fn PathAppendW(arg1: LPWSTR, arg2: LPCWSTR) -> BOOL; // acppage-rust/src/types_i386.rs // gen:7aab5f3b4bfc
    pub fn PathRemoveFileSpecW(arg1: LPWSTR) -> BOOL; // acppage-rust/src/types_i386.rs // gen:6a04c8e39cb7
    pub fn QueryActCtxW( dwFlags: DWORD, hActCtx: HANDLE, pvSubInstance: PVOID, ulInfoClass: ULONG, pvBuffer: PVOID, cbBuffer: SIZE_T, pcbWrittenOrRequired: *mut SIZE_T, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:2bb03d2ad0f1
    pub fn ReadFile( arg1: HANDLE, arg2: PVOID, arg3: DWORD, arg4: PDWORD, arg5: LPOVERLAPPED, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:49bda6930c6d
    pub fn RegCloseKey(hKey: HKEY) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:d83c13224bef
    pub fn RegEnumKeyExW( hKey: HKEY, dwIndex: DWORD, lpName: LPWSTR, lpcchName: LPDWORD, lpReserved: LPDWORD, lpClass: LPWSTR, lpcchClass: LPDWORD, lpftLastWriteTime: PFILETIME, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:8762af9c2c00
    pub fn RegGetValueW( hkey: HKEY, lpSubKey: LPCWSTR, lpValue: LPCWSTR, dwFlags: DWORD, pdwType: LPDWORD, pvData: PVOID, pcbData: LPDWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:6b953dafc98b
    pub fn RegOpenKeyA(arg1: HKEY, arg2: LPCSTR, arg3: PHKEY) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:86e841a4c587
    pub fn RegOpenKeyExW( arg1: HKEY, arg2: LPCWSTR, arg3: DWORD, arg4: REGSAM, arg5: PHKEY, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:a5045db5aff0
    pub fn RegOpenKeyW(arg1: HKEY, arg2: LPCWSTR, arg3: PHKEY) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:e1e8c8c8bfe6
    pub fn RegQueryInfoKeyW( hKey: HKEY, lpClass: LPWSTR, lpcchClass: LPDWORD, lpReserved: LPDWORD, lpcSubKeys: LPDWORD, lpcbMaxSubKeyLen: LPDWORD, lpcbMaxClassLen: LPDWORD, lpcValues: LPDWORD, lpcbMaxValueNameLen: LPDWORD, lpcbMaxValueLen: LPDWORD, lpcbSecurityDescriptor: LPDWORD, lpftLastWriteTime: PFILETIME, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:39a7cbd12206
    pub fn RegQueryValueExA( hKey: HKEY, lpValueName: LPCSTR, lpReserved: LPDWORD, lpType: LPDWORD, lpData: LPBYTE, lpcbData: LPDWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:6bcb7f4421b5
    pub fn RegQueryValueExW( hKey: HKEY, lpValueName: LPCWSTR, lpReserved: LPDWORD, lpType: LPDWORD, lpData: LPBYTE, lpcbData: LPDWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:cef016468a4f
    pub fn ReleaseActCtx(arg1: HANDLE); // aclui-rust/src/types_i386.rs // gen:8ef81952d246
    pub fn ResumeThread(arg1: HANDLE) -> DWORD; // aclui-rust/src/types_i386.rs // gen:6b2822824bd9
    pub fn StringFromGUID2(id: *const GUID, str_: LPOLESTR, cmax: INT) -> INT; // aclui-rust/src/types_i386.rs // gen:e4bd2163ab64
    pub fn TerminateProcess(hProcess: HANDLE, uExitCode: UINT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:7423762028a2
    pub fn TlsAlloc() -> DWORD; // aclui-rust/src/types_i386.rs // gen:67961a36e037
    pub fn TlsFree(arg1: DWORD) -> BOOL; // aclui-rust/src/types_i386.rs // gen:c939accad583
    pub fn TlsGetValue(arg1: DWORD) -> PVOID; // aclui-rust/src/types_i386.rs // gen:b6c80b186b22
    pub fn TlsSetValue(arg1: DWORD, arg2: PVOID) -> BOOL; // aclui-rust/src/types_i386.rs // gen:3adc17cda88c
    pub fn UnmapViewOfFile(arg1: LPCVOID) -> BOOL; // aclui-rust/src/types_i386.rs // gen:80b0457f5c41
    pub fn WaitForSingleObject(hHandle: HANDLE, dwMilliseconds: DWORD) -> DWORD; // aclui-rust/src/types_i386.rs // gen:0d4f240a125e
    pub fn WideCharToMultiByte( arg1: UINT, arg2: DWORD, arg3: LPCWSTR, arg4: ::core::ffi::c_int, arg5: LPSTR, arg6: ::core::ffi::c_int, arg7: LPCSTR, arg8: LPBOOL, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:0e129f7cfff2
    pub fn lstrcatW(lpString1: LPWSTR, lpString2: LPCWSTR) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:09f7e4d3dd9f
    pub fn lstrcpyW(lpString1: LPWSTR, lpString2: LPCWSTR) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:eea6eb419b40
    pub fn lstrlenW(arg1: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:244f3df56f54
}
// ==== end port resolve ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfExW, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, RtlUnicodeStringPrintf, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbLengthW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfExW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCbLengthW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};
pub use conutils_h::{AnsiText, Binary, CON_STREAM, CON_STREAM_MODE, CON_WRITE_FUNC, ConInitStdStreams, ConInitStdStreamsAndMode, ConMsgPrintf, ConMsgPuts, ConPrintf, ConPrintfV, ConPuts, ConResMsgPrintf, ConResMsgPrintfEx, ConResPrintf, ConResPrintfEx, ConResPrintfV, ConResPuts, ConResPutsEx, ConSetThreadUILanguage, ConStdStreamsSetCacheCodePage, ConStreamGetOSHandle, ConStreamInit, ConStreamInitEx, ConStreamSetCacheCodePage, ConStreamSetMode, ConStreamSetOSHandle, ConStreamWrite, ConWrite, INVALID_CP, K32LoadStringW, PCON_STREAM, StdErr, StdIn, StdOut, UTF16Text, UTF8Text, WideText, csStdErr, csStdIn, csStdOut};
pub use winelist_rust::{list_add_after, list_add_before, list_add_head, list_add_tail, list_count, list_empty, list_head, list_init, list_move_head, list_move_tail, list_next, list_prev, list_remove, list_tail};

// ==== port facts: constants evaluated by clang from the C headers (generated -- `rustconv port resolve`) ====
pub const CLR_E_SHIM_RUNTIME: HRESULT = 0x80131700_u32 as HRESULT; // clang, metahost.c
pub const CLR_E_SHIM_RUNTIMEEXPORT: HRESULT = 0x80131701_u32 as HRESULT; // clang, mscoree_main.c
pub const COR_E_FILENOTFOUND: HRESULT = 0x80070002_u32 as HRESULT; // clang, config.c
pub const COR_E_NULLREFERENCE: HRESULT = 0x80004003_u32 as HRESULT; // clang, config.c
pub const E_NOT_SUFFICIENT_BUFFER: HRESULT = 0x8007007A_u32 as HRESULT; // clang, metahost.c
pub const HOST_E_INVALIDOPERATION: HRESULT = 0x80131022_u32 as HRESULT; // clang, metahost.c
// ==== end port facts ====

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// ==== end port local types ====

// ==== port externs: C functions declared outside the island -- c2rust signature, clang calling convention (generated -- `rustconv port resolve`) ====
extern "C" {
    pub fn __wine_unregister_resources_new() -> HRESULT; // mscoree_main.c
    pub fn _snprintf(
        _Dest: *mut ::core::ffi::c_char,
        _Count: size_t,
        _Format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int; // metahost.c
    pub fn _wcsdup(_Str: *const u16) -> *mut u16; // tftpd-rust/src/types_i386.rs
}
pub use crate::prelude::__wine_unregister_resources_new as __wine_unregister_resources; // sdk alias
pub use crate::prelude::_snprintf as snprintf; // sdk alias
pub use crate::prelude::_wcsdup as wcsdup; // sdk alias
// ==== end port externs ====

// ==== port resolve: wine debug channels (generated) ====
#[repr(C)]
pub struct __wine_debug_channel { // wine/debug.h
    pub flags: ::core::ffi::c_uchar,
    pub name: [::core::ffi::c_char; 15],
}
pub static mut __wine_dbch_mscoree: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x6d\x73\x63\x6f\x72\x65\x65\x00\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch_winediag: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x77\x69\x6e\x65\x64\x69\x61\x67\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch___default: *mut __wine_debug_channel =
    unsafe { &raw mut __wine_dbch_mscoree };
// ==== end wine debug channels ====

// ==== port resolve: INITGUID storage (generated) ====
#[no_mangle]
pub static CLSID_CLRRuntimeHost: GUID = GUID { Data1: 0x90f1a06e, Data2: 0x7712, Data3: 0x4762, Data4: [0x86, 0xb5, 0x7a, 0x5e, 0xba, 0x6b, 0xdb, 0x02] };
#[no_mangle]
pub static CLSID_CorMetaDataDispenser: GUID = GUID { Data1: 0xe5cb7a31, Data2: 0x7512, Data3: 0x11d2, Data4: [0x89, 0xce, 0x00, 0x80, 0xc7, 0x92, 0xe5, 0xd8] };
#[no_mangle]
pub static CLSID_CorMetaDataDispenserRuntime: GUID = GUID { Data1: 0x1ec2de53, Data2: 0x75cc, Data3: 0x11d2, Data4: [0x97, 0x75, 0x00, 0xa0, 0xc9, 0xb4, 0xd5, 0x0c] };
#[no_mangle]
pub static CLSID_CorRuntimeHost: GUID = GUID { Data1: 0xcb2f6723, Data2: 0xab3a, Data3: 0x11d2, Data4: [0x9c, 0x40, 0x00, 0xc0, 0x4f, 0xa3, 0x0a, 0x3e] };
#[no_mangle]
pub static CLSID_SAXXMLReader: GUID = GUID { Data1: 0x079aa557, Data2: 0x4a18, Data3: 0x424a, Data4: [0x8e, 0xee, 0xe3, 0x9f, 0x0a, 0x8d, 0x41, 0xb9] };
#[no_mangle]
pub static IID_ICLRMetaHost: GUID = GUID { Data1: 0xd332db9e, Data2: 0xb9b3, Data3: 0x4125, Data4: [0x82, 0x07, 0xa1, 0x48, 0x84, 0xf5, 0x32, 0x16] };
#[no_mangle]
pub static IID_ICLRMetaHostPolicy: GUID = GUID { Data1: 0xe2190695, Data2: 0x77b2, Data3: 0x492e, Data4: [0x8e, 0x14, 0xc4, 0xb3, 0xa7, 0xfd, 0xd5, 0x93] };
#[no_mangle]
pub static IID_ICorDebugController: GUID = GUID { Data1: 0x3d6f5f62, Data2: 0x7538, Data3: 0x11d3, Data4: [0x8d, 0x5b, 0x00, 0x10, 0x4b, 0x35, 0xe7, 0xef] };
#[no_mangle]
pub static IID_ICorDebugEnum: GUID = GUID { Data1: 0xcc7bcb01, Data2: 0x8a68, Data3: 0x11d2, Data4: [0x98, 0x3c, 0x00, 0x00, 0xf8, 0x08, 0x34, 0x2d] };
#[no_mangle]
pub static IID_ICorDebugManagedCallback2: GUID = GUID { Data1: 0x250e5eea, Data2: 0xdb5c, Data3: 0x4c76, Data4: [0xb6, 0xf3, 0x8c, 0x46, 0xf1, 0x2e, 0x32, 0x03] };
#[no_mangle]
pub static IID_ICorDebugProcess: GUID = GUID { Data1: 0x3d6f5f64, Data2: 0x7538, Data3: 0x11d3, Data4: [0x8d, 0x5b, 0x00, 0x10, 0x4b, 0x35, 0xe7, 0xef] };
#[no_mangle]
pub static IID_ICorDebugProcessEnum: GUID = GUID { Data1: 0xcc7bcb05, Data2: 0x8a68, Data3: 0x11d2, Data4: [0x98, 0x3c, 0x00, 0x00, 0xf8, 0x08, 0x34, 0x2d] };
#[no_mangle]
pub static IID_IMetaDataDispenser: GUID = GUID { Data1: 0x809c652e, Data2: 0x7396, Data3: 0x11d2, Data4: [0x97, 0x71, 0x00, 0xa0, 0xc9, 0xb4, 0xd5, 0x0c] };
#[no_mangle]
pub static IID_IMetaDataDispenserEx: GUID = GUID { Data1: 0x31bcfce2, Data2: 0xdafb, Data3: 0x11d2, Data4: [0x9f, 0x81, 0x00, 0xc0, 0x4f, 0x79, 0xa0, 0xa3] };
#[no_mangle]
pub static IID_ISAXContentHandler: GUID = GUID { Data1: 0x1545cdfa, Data2: 0x9e4e, Data3: 0x4497, Data4: [0xa8, 0xa4, 0x2b, 0xf7, 0xd0, 0x11, 0x2c, 0x44] };
#[no_mangle]
pub static IID_ISAXErrorHandler: GUID = GUID { Data1: 0xa60511c4, Data2: 0xccf5, Data3: 0x479e, Data4: [0x98, 0xa3, 0xdc, 0x8d, 0xc5, 0x45, 0xb7, 0xd0] };
#[no_mangle]
pub static IID_ISAXXMLReader: GUID = GUID { Data1: 0xa4f96ed0, Data2: 0xf829, Data3: 0x476e, Data4: [0x81, 0xc0, 0xcd, 0xc7, 0xbd, 0x2a, 0x08, 0x02] };
// ==== end INITGUID storage ====

// ==== port resolve: cross-TU definitions (generated) ====
pub use crate::mscoree::mscoree_main::LoadLibraryShim;
pub use crate::mscoree::mscoree_main::WtoA;
pub use crate::mscoree::mscoree_main::mono_log_handler_fn;
pub use crate::mscoree::mscoree_main::mono_print_handler_fn;
// ==== end cross-TU definitions ====

// ==== port macros: SDK header macros, lowered from the preprocessor's own expansion (generated -- re-run `rustconv port macros`) ====
#[macro_export] macro_rules! IsEqualIID { ($p0:expr, $p1:expr $(,)?) => { (((memcmp((($p0) as _), (($p1) as _), ((core::mem::size_of::<GUID>()) as _))) as isize == 0) as c_int) }; } // gen:aa85287a8771
pub const CLASS_E_CLASSNOTAVAILABLE: HRESULT = ((0x80040111u32) as HRESULT); // gen:1197fd83f980
pub const CLASS_E_NOAGGREGATION: HRESULT = ((0x80040110u32) as HRESULT); // gen:01676cfea511
pub const E_FAIL: HRESULT = ((0x80004005u32) as HRESULT); // gen:1275c1cb9e8d
pub const E_HANDLE: HRESULT = ((0x80070006u32) as HRESULT); // gen:66b5f70fc222
pub const E_INVALIDARG: HRESULT = ((0x80070057u32) as HRESULT); // gen:cd8a52171603
pub const E_NOINTERFACE: HRESULT = ((0x80004002u32) as HRESULT); // gen:80daa5b2ffa6
pub const E_NOTIMPL: HRESULT = ((0x80004001u32) as HRESULT); // gen:cbf314acc21c
pub const E_OUTOFMEMORY: HRESULT = ((0x8007000Eu32) as HRESULT); // gen:98bee37aa995
pub const E_POINTER: HRESULT = ((0x80004003u32) as HRESULT); // gen:f72eeacc5d42
pub const HKEY_CLASSES_ROOT: HKEY = ((((((0x80000000u32) as LONG)) as LONG_PTR)) as HKEY); // gen:76d941b315d7
pub const HKEY_CURRENT_USER: HKEY = ((((((0x80000001u32) as LONG)) as LONG_PTR)) as HKEY); // gen:f003d9cba1a1
pub const HKEY_LOCAL_MACHINE: HKEY = ((((((0x80000002u32) as LONG)) as LONG_PTR)) as HKEY); // gen:6463b26ca00d
#[inline] // gen:35c3d301fcd1
pub unsafe fn IAssemblyCache_QueryAssemblyInfo(This: *mut IAssemblyCache, dwFlags: DWORD, pszAssemblyName: LPCWSTR, pAsmInfo: *mut ASSEMBLY_INFO) -> HRESULT { ((*(*This).lpVtbl).QueryAssemblyInfo.unwrap_unchecked())(This, dwFlags, pszAssemblyName, pAsmInfo) } // widl C wrapper
#[inline] // gen:290f925ce9c6
pub unsafe fn IAssemblyCache_Release(This: *mut IAssemblyCache) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:b7676e4d444f
pub unsafe fn ICLRMetaHostPolicy_AddRef(This: *mut ICLRMetaHostPolicy) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:0c559620b8c0
pub unsafe fn ICLRMetaHostPolicy_QueryInterface(This: *mut ICLRMetaHostPolicy, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:42c4cac2e9d0
pub unsafe fn ICLRMetaHost_AddRef(This: *mut ICLRMetaHost) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:48b8af11bd88
pub unsafe fn ICLRMetaHost_QueryInterface(This: *mut ICLRMetaHost, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:a59d41939b46
pub unsafe fn ICLRRuntimeHost_AddRef(This: *mut ICLRRuntimeHost) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:cf388e975e51
pub unsafe fn ICLRRuntimeHost_Release(This: *mut ICLRRuntimeHost) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:471353cc1994
pub unsafe fn ICLRRuntimeInfo_AddRef(This: *mut ICLRRuntimeInfo) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:fd73b8e6f3ee
pub unsafe fn ICLRRuntimeInfo_GetInterface(This: *mut ICLRRuntimeInfo, rclsid: *const CLSID, riid: *const IID, ppUnk: *mut LPVOID) -> HRESULT { ((*(*This).lpVtbl).GetInterface.unwrap_unchecked())(This, rclsid, riid, ppUnk) } // widl C wrapper
#[inline] // gen:d51391ca357e
pub unsafe fn ICLRRuntimeInfo_GetRuntimeDirectory(This: *mut ICLRRuntimeInfo, pwzBuffer: LPWSTR, pcchBuffer: *mut DWORD) -> HRESULT { ((*(*This).lpVtbl).GetRuntimeDirectory.unwrap_unchecked())(This, pwzBuffer, pcchBuffer) } // widl C wrapper
#[inline] // gen:058b3bf2f92a
pub unsafe fn ICLRRuntimeInfo_GetVersionString(This: *mut ICLRRuntimeInfo, pwzBuffer: LPWSTR, pcchBuffer: *mut DWORD) -> HRESULT { ((*(*This).lpVtbl).GetVersionString.unwrap_unchecked())(This, pwzBuffer, pcchBuffer) } // widl C wrapper
#[inline] // gen:5d94f08cdfb4
pub unsafe fn ICLRRuntimeInfo_QueryInterface(This: *mut ICLRRuntimeInfo, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:07054b6f5393
pub unsafe fn ICLRRuntimeInfo_Release(This: *mut ICLRRuntimeInfo) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:dc9a16403a7a
pub unsafe fn IClassFactory_AddRef(This: *mut IClassFactory) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:753028696ce2
pub unsafe fn IClassFactory_CreateInstance(This: *mut IClassFactory, pUnkOuter: *mut IUnknown, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).CreateInstance.unwrap_unchecked())(This, pUnkOuter, riid, ppvObject) } // widl C wrapper
#[inline] // gen:cadbabb17eeb
pub unsafe fn IClassFactory_QueryInterface(This: *mut IClassFactory, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:766761f8085d
pub unsafe fn IClassFactory_Release(This: *mut IClassFactory) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:89c5d5519f05
pub unsafe fn ICorDebugManagedCallback2_Release(This: *mut ICorDebugManagedCallback2) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:d8c03385ba06
pub unsafe fn ICorDebugManagedCallback_AddRef(This: *mut ICorDebugManagedCallback) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:648b09662a9f
pub unsafe fn ICorDebugManagedCallback_CreateProcess(This: *mut ICorDebugManagedCallback, pProcess: *mut ICorDebugProcess) -> HRESULT { ((*(*This).lpVtbl).CreateProcess.unwrap_unchecked())(This, pProcess) } // widl C wrapper
#[inline] // gen:08be459aa23d
pub unsafe fn ICorDebugManagedCallback_QueryInterface(This: *mut ICorDebugManagedCallback, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:2b3ba1e72d15
pub unsafe fn ICorDebugManagedCallback_Release(This: *mut ICorDebugManagedCallback) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:965b9b9c114b
pub unsafe fn ICorDebugProcessEnum_AddRef(This: *mut ICorDebugProcessEnum) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:76f9eb7d8c0e
pub unsafe fn ICorDebugProcess_AddRef(This: *mut ICorDebugProcess) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:bc133e0ede86
pub unsafe fn ICorDebugProcess_Release(This: *mut ICorDebugProcess) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:8d5343167cad
pub unsafe fn ICorDebugProcess_Terminate(This: *mut ICorDebugProcess, exitCode: UINT) -> HRESULT { ((*(*This).lpVtbl).Terminate.unwrap_unchecked())(This, exitCode) } // widl C wrapper
#[inline] // gen:475d45b44e6b
pub unsafe fn ICorDebug_AddRef(This: *mut ICorDebug) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:59077fb78620
pub unsafe fn ICorDebug_Release(This: *mut ICorDebug) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:3d3f56d16f10
pub unsafe fn ICorRuntimeHost_AddRef(This: *mut ICorRuntimeHost) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:015374d7f6c7
pub unsafe fn ICorRuntimeHost_CreateDomainEx(This: *mut ICorRuntimeHost, friendlyName: LPCWSTR, setup: *mut IUnknown, evidence: *mut IUnknown, appDomain: *mut *mut IUnknown) -> HRESULT { ((*(*This).lpVtbl).CreateDomainEx.unwrap_unchecked())(This, friendlyName, setup, evidence, appDomain) } // widl C wrapper
#[inline] // gen:084df12e10cf
pub unsafe fn ICorRuntimeHost_Release(This: *mut ICorRuntimeHost) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:e73e227d121e
pub unsafe fn IEnumUnknown_AddRef(This: *mut IEnumUnknown) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:3378afacb002
pub unsafe fn IMetaDataDispenserEx_AddRef(This: *mut IMetaDataDispenserEx) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
pub const INVALID_FILE_ATTRIBUTES: DWORD = (((-(1 as c_int))) as DWORD); // gen:da773c86944d
#[inline] // gen:67cc9cb70692
pub unsafe fn ISAXAttributes_getValueFromName(This: *mut ISAXAttributes, pUri: *const WCHAR, nUri: ::core::ffi::c_int, pLocalName: *const WCHAR, nLocalName: ::core::ffi::c_int, pValue: *mut *const WCHAR, nValue: *mut ::core::ffi::c_int) -> HRESULT { ((*(*This).lpVtbl).getValueFromName.unwrap_unchecked())(This, pUri, nUri, pLocalName, nLocalName, pValue, nValue) } // widl C wrapper
#[inline] // gen:5fce445f6f2c
pub unsafe fn ISAXContentHandler_AddRef(This: *mut ISAXContentHandler) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:d15b43446fe9
pub unsafe fn ISAXContentHandler_QueryInterface(This: *mut ISAXContentHandler, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:685de84fd1c4
pub unsafe fn ISAXContentHandler_Release(This: *mut ISAXContentHandler) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:546e4e45e736
pub unsafe fn ISAXXMLReader_Release(This: *mut ISAXXMLReader) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:62430233a5ae
pub unsafe fn ISAXXMLReader_parse(This: *mut ISAXXMLReader, varInput: VARIANT) -> HRESULT { ((*(*This).lpVtbl).parse.unwrap_unchecked())(This, varInput) } // widl C wrapper
#[inline] // gen:cdf54977061f
pub unsafe fn ISAXXMLReader_putContentHandler(This: *mut ISAXXMLReader, contentHandler: *mut ISAXContentHandler) -> HRESULT { ((*(*This).lpVtbl).putContentHandler.unwrap_unchecked())(This, contentHandler) } // widl C wrapper
#[inline] // gen:8264e1d66482
pub unsafe fn ISAXXMLReader_putErrorHandler(This: *mut ISAXXMLReader, errorHandler: *mut ISAXErrorHandler) -> HRESULT { ((*(*This).lpVtbl).putErrorHandler.unwrap_unchecked())(This, errorHandler) } // widl C wrapper
#[inline] // gen:41d6f1edc6ec
pub unsafe fn IStream_Release(This: *mut IStream) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:6ad0b58c268c
pub unsafe fn IUnknown_AddRef(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:38acc17a31e7
pub unsafe fn IUnknown_QueryInterface(This: *mut IUnknown, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:aa234a85a98a
pub unsafe fn IUnknown_Release(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
pub type REFCLSID = *const CLSID; // gen:4a91e3a9efb2
pub type REFGUID = *const GUID; // gen:4c78e76f64d6
pub type REFIID = *const IID; // gen:c79168ffaea6
pub const S_FALSE: HRESULT = ((1) as HRESULT); // gen:b1b8213e7dac
pub const S_OK: HRESULT = ((0) as HRESULT); // gen:9969a2c48b97
pub use crate::{IsEqualIID};
// ==== end SDK header macros ====
