//! fusion-rust prelude — the single import surface the translated modules use.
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
pub use win32macros_rust::{ALIGN_UP, ARRAYSIZE, ARRAY_SIZE, ARRAY_SIZE_PACKED, ASSERT, C_ASSERT, CopyMemory, DBG_TYPECHECK, DBG_UNREFERENCED_LOCAL_VARIABLE, DECLARE_CONST_UNICODE_STRING, DPRINT1, DWLP_DLGPROC, DWLP_MSGRESULT, DWLP_USER, ERR_ON, FAILED_UNEXPECTEDLY, FD_SET, FD_ZERO, FIELD_OFFSET, FIXME_ON, GET_WHEEL_DELTA_WPARAM, GET_X_LPARAM, GET_Y_LPARAM, GetAValue, GetBValue, GetGValue, GetRValue, HIBYTE, HIWORD, HRESULT_FROM_WIN32, HandleToUlong, IDE_SET_ADVANCE_PIO_MODE, IDE_SET_DEFAULT_PIO_MODE, IDE_SET_MWDMA_MODE, IDE_SET_SWDMA_MODE, IDE_SET_UDMA_MODE, INVALID_HANDLE_VALUE, IS_INTRESOURCE, InitializeObjectAttributes, IntToPtr, InterlockedCompareExchange, InterlockedCompareExchangePointer, InterlockedDecrement, InterlockedDecrement64, InterlockedExchange, InterlockedExchangePointer, InterlockedIncrement, InterlockedIncrement64, IsContainerPartition, IsEqualGUID, IsFTPartition, IsRecognizedPartition, LANGIDFROMLCID, LOBYTE, LOWORD, LongToHandle, LongToPtr, MAKEINTATOM, MAKEINTRESOURCEA, MAKEINTRESOURCEW, MAKELANGID, MAKELCID, MAKELONG, MAKEWORD, MoveMemory, PAGE_ROUND_UP, PRIMARYLANGID, PtrToInt, PtrToLong, PtrToUint, PtrToUlong, RGB, RGBA, RTL_CONSTANT_STRING, RTL_CONTAINS_FIELD, RTL_FIELD_SIZE, RTL_NUMBER_OF, RTL_NUMBER_OF_FIELD, RTL_SIZEOF_THROUGH_FIELD, RtlCopyMemory, RtlFillMemory, RtlGetProcessHeap, RtlMoveMemory, RtlSecureZeroMemory, RtlZeroMemory, SORTIDFROMLCID, SRB_STATUS, SUBLANGID, SecureZeroMemory, TRACE_ON, UIntToPtr, ULongToHandle, ULongToPtr, UNICODE_NULL, UNIMPLEMENTED_DBGBREAK, UNREACHABLE, UNREFERENCED_PARAMETER, UintToPtr, UlongToHandle, UlongToPtr, WARN_ON, WINE_ERR, WINE_ERR_, WINE_FIXME, WINE_FIXME_, WINE_TRACE, WINE_TRACE_, WINE_WARN, WINE_WARN_, ZeroMemory, __HRESULT_FROM_WIN32, __debugbreak, __p___argc, __p___argv, __p___wargv, __p__environ, __p__pgmptr, __p__wenviron, __p__wpgmptr, __wine_dprintf, __wine_is_debug_on, _byteswap_uint64, _byteswap_ulong, _byteswap_ushort, _countof, array_len_raw, debugstr_a, debugstr_an, debugstr_fourcc, debugstr_guid, debugstr_time, debugstr_variant, debugstr_vt, debugstr_w, debugstr_wn, heap_alloc, heap_alloc_zero, heap_calloc, heap_free, heap_realloc, iswalnum, iswalpha, iswcntrl, iswdigit, iswgraph, iswlower, iswprint, iswpunct, iswspace, iswupper, iswxdigit, lrintf, strlenW, tolowerW, wide_bytes, wine_dbgstr_a, wine_dbgstr_fourcc, wine_dbgstr_guid, wine_dbgstr_longlong, wine_dbgstr_point, wine_dbgstr_rect, wine_dbgstr_variant, wine_dbgstr_vt, wine_dbgstr_w, wmemchr};
// <assert.h>-style `assert!`: win32macros_rust's, forwarded so it beats core's prelude `assert!`.
macro_rules! assert {
    ($($t:tt)*) => { ::win32macros_rust::assert!($($t)*) };
}

// The island re-exports the base NT identity: pub use ntdll_sys::nt::*;

// ==== port resolve: tree consensus (generated -- re-run `rustconv port resolve`) ====
pub const ASM_CACHE_DOWNLOAD: __WIDL_fusion_generated_name_0000000C = __WIDL_fusion_generated_name_0000000C_ASM_CACHE_DOWNLOAD; // island enum // gen:a9c6f4fbc20a
pub const ASM_CACHE_GAC: __WIDL_fusion_generated_name_0000000C = __WIDL_fusion_generated_name_0000000C_ASM_CACHE_GAC; // island enum // gen:5f9a5d059740
pub const ASM_CACHE_ROOT: __WIDL_fusion_generated_name_0000000C = __WIDL_fusion_generated_name_0000000C_ASM_CACHE_ROOT; // island enum // gen:e0e48a703a84
pub const ASM_CACHE_ROOT_EX: __WIDL_fusion_generated_name_0000000C = __WIDL_fusion_generated_name_0000000C_ASM_CACHE_ROOT_EX; // island enum // gen:176f768d90cc
pub const ASM_CACHE_ZAP: __WIDL_fusion_generated_name_0000000C = __WIDL_fusion_generated_name_0000000C_ASM_CACHE_ZAP; // island enum // gen:60525b4bd6c1
pub const ASM_CMPF_BUILD_NUMBER: __WIDL_fusion_generated_name_00000011 = __WIDL_fusion_generated_name_00000011_ASM_CMPF_BUILD_NUMBER; // island enum // gen:d173bde985d6
pub const ASM_CMPF_CULTURE: __WIDL_fusion_generated_name_00000011 = __WIDL_fusion_generated_name_00000011_ASM_CMPF_CULTURE; // island enum // gen:224c16138d07
pub const ASM_CMPF_IL_ALL: __WIDL_fusion_generated_name_00000011 = __WIDL_fusion_generated_name_00000011_ASM_CMPF_IL_ALL; // island enum // gen:2b171e2edcfe
pub const ASM_CMPF_MAJOR_VERSION: __WIDL_fusion_generated_name_00000011 = __WIDL_fusion_generated_name_00000011_ASM_CMPF_MAJOR_VERSION; // island enum // gen:8304932c4f4d
pub const ASM_CMPF_MINOR_VERSION: __WIDL_fusion_generated_name_00000011 = __WIDL_fusion_generated_name_00000011_ASM_CMPF_MINOR_VERSION; // island enum // gen:d7ee9383ef35
pub const ASM_CMPF_NAME: __WIDL_fusion_generated_name_00000011 = __WIDL_fusion_generated_name_00000011_ASM_CMPF_NAME; // island enum // gen:bd5068975f98
pub const ASM_CMPF_PUBLIC_KEY_TOKEN: __WIDL_fusion_generated_name_00000011 = __WIDL_fusion_generated_name_00000011_ASM_CMPF_PUBLIC_KEY_TOKEN; // island enum // gen:3a081ad52632
pub const ASM_CMPF_REVISION_NUMBER: __WIDL_fusion_generated_name_00000011 = __WIDL_fusion_generated_name_00000011_ASM_CMPF_REVISION_NUMBER; // island enum // gen:aa2174791a5a
pub const ASM_DISPLAYF_CULTURE: __WIDL_fusion_generated_name_00000010 = __WIDL_fusion_generated_name_00000010_ASM_DISPLAYF_CULTURE; // island enum // gen:f475a1fc1207
pub const ASM_DISPLAYF_PROCESSORARCHITECTURE: __WIDL_fusion_generated_name_00000010 = __WIDL_fusion_generated_name_00000010_ASM_DISPLAYF_PROCESSORARCHITECTURE; // island enum // gen:e356dcfe7dbb
pub const ASM_DISPLAYF_PUBLIC_KEY_TOKEN: __WIDL_fusion_generated_name_00000010 = __WIDL_fusion_generated_name_00000010_ASM_DISPLAYF_PUBLIC_KEY_TOKEN; // island enum // gen:0a18e9d64a61
pub const ASM_DISPLAYF_VERSION: __WIDL_fusion_generated_name_00000010 = __WIDL_fusion_generated_name_00000010_ASM_DISPLAYF_VERSION; // island enum // gen:b684bcab2703
pub const ASM_NAME_ARCHITECTURE: __WIDL_fusion_generated_name_0000000F = __WIDL_fusion_generated_name_0000000F_ASM_NAME_ARCHITECTURE; // island enum // gen:064391f61057
pub const ASM_NAME_BUILD_NUMBER: __WIDL_fusion_generated_name_0000000F = __WIDL_fusion_generated_name_0000000F_ASM_NAME_BUILD_NUMBER; // island enum // gen:b9cff2c35d5b
pub const ASM_NAME_CULTURE: __WIDL_fusion_generated_name_0000000F = __WIDL_fusion_generated_name_0000000F_ASM_NAME_CULTURE; // island enum // gen:034f1a9b2f95
pub const ASM_NAME_MAJOR_VERSION: __WIDL_fusion_generated_name_0000000F = __WIDL_fusion_generated_name_0000000F_ASM_NAME_MAJOR_VERSION; // island enum // gen:430cb77d5e90
pub const ASM_NAME_MINOR_VERSION: __WIDL_fusion_generated_name_0000000F = __WIDL_fusion_generated_name_0000000F_ASM_NAME_MINOR_VERSION; // island enum // gen:22a56e3405da
pub const ASM_NAME_NAME: __WIDL_fusion_generated_name_0000000F = __WIDL_fusion_generated_name_0000000F_ASM_NAME_NAME; // island enum // gen:4cb936957ecc
pub const ASM_NAME_NULL_CUSTOM: __WIDL_fusion_generated_name_0000000F = __WIDL_fusion_generated_name_0000000F_ASM_NAME_NULL_CUSTOM; // island enum // gen:5842daf5811f
pub const ASM_NAME_NULL_PUBLIC_KEY: __WIDL_fusion_generated_name_0000000F = __WIDL_fusion_generated_name_0000000F_ASM_NAME_NULL_PUBLIC_KEY; // island enum // gen:12f693fbbdbd
pub const ASM_NAME_NULL_PUBLIC_KEY_TOKEN: __WIDL_fusion_generated_name_0000000F = __WIDL_fusion_generated_name_0000000F_ASM_NAME_NULL_PUBLIC_KEY_TOKEN; // island enum // gen:12b95bb2e923
pub const ASM_NAME_PUBLIC_KEY_TOKEN: __WIDL_fusion_generated_name_0000000F = __WIDL_fusion_generated_name_0000000F_ASM_NAME_PUBLIC_KEY_TOKEN; // island enum // gen:81f2f80831e7
pub const ASM_NAME_REVISION_NUMBER: __WIDL_fusion_generated_name_0000000F = __WIDL_fusion_generated_name_0000000F_ASM_NAME_REVISION_NUMBER; // island enum // gen:35b55c963500
pub const CANOF_PARSE_DISPLAY_NAME: __WIDL_fusion_generated_name_0000000E = __WIDL_fusion_generated_name_0000000E_CANOF_PARSE_DISPLAY_NAME; // island enum // gen:3209059ac613
pub const CP_ACP: u32 = 0; // advapi32-sys/src/bindgen_amd64.rs // gen:b2344a3cbdb6
pub const mdtAssembly: CorTokenType = CorTokenType_mdtAssembly; // island enum // gen:daa81f249cc8
pub const mdtAssemblyRef: CorTokenType = CorTokenType_mdtAssemblyRef; // island enum // gen:b4abf7ff9c9d
pub const mdtCustomAttribute: CorTokenType = CorTokenType_mdtCustomAttribute; // island enum // gen:f45487819c68
pub const mdtEvent: CorTokenType = CorTokenType_mdtEvent; // island enum // gen:68669973bdf3
pub const mdtExportedType: CorTokenType = CorTokenType_mdtExportedType; // island enum // gen:e5d1f54c1029
pub const mdtFieldDef: CorTokenType = CorTokenType_mdtFieldDef; // island enum // gen:abfb2243547e
pub const mdtFile: CorTokenType = CorTokenType_mdtFile; // island enum // gen:63f688490321
pub const mdtInterfaceImpl: CorTokenType = CorTokenType_mdtInterfaceImpl; // island enum // gen:dbb36bcfa257
pub const mdtManifestResource: CorTokenType = CorTokenType_mdtManifestResource; // island enum // gen:96393e1cb0b5
pub const mdtMemberRef: CorTokenType = CorTokenType_mdtMemberRef; // island enum // gen:98baac52bb47
pub const mdtMethodDef: CorTokenType = CorTokenType_mdtMethodDef; // island enum // gen:831e4ee99691
pub const mdtModule: CorTokenType = CorTokenType_mdtModule; // island enum // gen:bd673bf718b9
pub const mdtModuleRef: CorTokenType = CorTokenType_mdtModuleRef; // island enum // gen:f73fb51373af
pub const mdtParamDef: CorTokenType = CorTokenType_mdtParamDef; // island enum // gen:8dae76fd9031
pub const mdtPermission: CorTokenType = CorTokenType_mdtPermission; // island enum // gen:ac274a05ca88
pub const mdtProperty: CorTokenType = CorTokenType_mdtProperty; // island enum // gen:e885d04926fc
pub const mdtSignature: CorTokenType = CorTokenType_mdtSignature; // island enum // gen:49ef2322e49f
pub const mdtTypeDef: CorTokenType = CorTokenType_mdtTypeDef; // island enum // gen:fda5d2c5a67c
pub const mdtTypeRef: CorTokenType = CorTokenType_mdtTypeRef; // island enum // gen:001c22004660
pub const mdtTypeSpec: CorTokenType = CorTokenType_mdtTypeSpec; // island enum // gen:6b00827c56b9
pub const peAMD64: __WIDL_fusion_generated_name_0000000D = __WIDL_fusion_generated_name_0000000D_peAMD64; // island enum // gen:4167b1f779d6
pub const peI386: __WIDL_fusion_generated_name_0000000D = __WIDL_fusion_generated_name_0000000D_peI386; // island enum // gen:3b2417f48104
pub const peIA64: __WIDL_fusion_generated_name_0000000D = __WIDL_fusion_generated_name_0000000D_peIA64; // island enum // gen:646a3817b801
pub const peMSIL: __WIDL_fusion_generated_name_0000000D = __WIDL_fusion_generated_name_0000000D_peMSIL; // island enum // gen:67a478dcfe2a
pub const peNone: __WIDL_fusion_generated_name_0000000D = __WIDL_fusion_generated_name_0000000D_peNone; // island enum // gen:c801eecbfa48
extern "C" {
    pub fn calloc(_NumOfElements: usize, _SizeOfElements: usize) -> *mut ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:ac9fcfaa03b4
    pub fn free(_Memory: *mut ::core::ffi::c_void); // tftpd-rust/src/types_i386.rs // gen:129efe726342
    pub fn malloc(_Size: usize) -> *mut ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:0a85876e0f04
    pub fn ros_dbg_log( cls: ::core::ffi::c_uint, ch: *mut __wine_debug_channel, file: *const ::core::ffi::c_char, func: *const ::core::ffi::c_char, line: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ... ) -> ::core::ffi::c_int; // winegdi-rust/src/types_i386.rs // gen:3291f684b033
    pub fn strcmp( _Str1: *const ::core::ffi::c_char, _Str2: *const ::core::ffi::c_char, ) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs // gen:a2142618ede5
    #[link_name = "_snwprintf"]
    pub fn swprintf(s: *mut u16, n: usize, fmt: *const u16, ...) -> c_int; // comdlg32-rust/src/prelude.rs // gen:190a2356c9e8
    pub fn wcschr(_Str: *const u16, _Ch: u16) -> *const u16; // tftpd-rust/src/types_i386.rs // gen:353263a15129
    pub fn wcsrchr(_Str: *const u16, _Ch: u16) -> *const u16; // tftpd-rust/src/types_i386.rs // gen:189ab473992d
    pub fn wcsstr(_Str: *const u16, _SubStr: *const u16) -> *const u16; // tftpd-rust/src/types_i386.rs // gen:7cf3c8c98827
    pub fn wcstol( _Str: *const u16, _EndPtr: *mut *mut u16, _Radix: ::core::ffi::c_int, ) -> ::core::ffi::c_long; // tftpd-rust/src/types_i386.rs // gen:c32f4e6ed5cc
    pub fn wsprintfW(arg1: LPWSTR, arg2: LPCWSTR, ...) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:4bffac11aa02
}
extern "system" {
    pub fn CloseHandle(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:4a43278b42fd
    pub fn CopyFileW( lpExistingFileName: LPCWSTR, lpNewFileName: LPCWSTR, bFailIfExists: BOOL, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:7c1b132336eb
    pub fn CreateDirectoryW( lpPathName: LPCWSTR, lpSecurityAttributes: LPSECURITY_ATTRIBUTES, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:24e1a381207a
    pub fn CreateFileMappingW( arg1: HANDLE, arg2: LPSECURITY_ATTRIBUTES, arg3: DWORD, arg4: DWORD, arg5: DWORD, arg6: LPCWSTR, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:8dbb86e9775c
    pub fn CreateFileW( arg1: LPCWSTR, arg2: DWORD, arg3: DWORD, arg4: LPSECURITY_ATTRIBUTES, arg5: DWORD, arg6: DWORD, arg7: HANDLE, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:90b2fdf62411
    pub fn CreateMutexW(arg1: LPSECURITY_ATTRIBUTES, arg2: BOOL, arg3: LPCWSTR) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:11d3acc96de6
    pub fn DeleteFileW(arg1: LPCWSTR) -> BOOL; // aclui-rust/src/types_i386.rs // gen:da3ff769de8e
    pub fn FindClose(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:0f80793a5268
    pub fn FindFirstFileW(arg1: LPCWSTR, arg2: LPWIN32_FIND_DATAW) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:08dcd32fadea
    pub fn FindNextFileW(arg1: HANDLE, arg2: LPWIN32_FIND_DATAW) -> BOOL; // aclui-rust/src/types_i386.rs // gen:1a65a8f74265
    pub fn FreeLibrary(arg1: HMODULE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:fcc80d36382e
    pub fn GetFileAttributesW(lpFileName: LPCWSTR) -> DWORD; // aclui-rust/src/types_i386.rs // gen:9a4eff018916
    pub fn GetLastError() -> DWORD; // aclui-rust/src/types_i386.rs // gen:50e246193424
    pub fn GetNativeSystemInfo(arg1: LPSYSTEM_INFO); // aclui-rust/src/types_i386.rs // gen:b26ce9df5d2e
    pub fn GetProcAddress(arg1: HINSTANCE, arg2: LPCSTR) -> FARPROC; // aclui-rust/src/types_i386.rs // gen:2f213353c565
    pub fn GetWindowsDirectoryW(arg1: LPWSTR, arg2: UINT) -> UINT; // aclui-rust/src/types_i386.rs // gen:6b988ffe950e
    pub fn ImageNtHeader(arg1: PVOID) -> PIMAGE_NT_HEADERS; // drwtsn32-rust/src/types_i386.rs // gen:e25d3b0677c5
    pub fn ImageRvaToVa( arg1: PIMAGE_NT_HEADERS, arg2: PVOID, arg3: ULONG, arg4: *mut PIMAGE_SECTION_HEADER, ) -> PVOID; // drwtsn32-rust/src/types_i386.rs // gen:fb986d62bad2
    pub fn LoadLibraryA(arg1: LPCSTR) -> HINSTANCE; // aclui-rust/src/types_i386.rs // gen:fd1cf5811182
    pub fn MapViewOfFile( arg1: HANDLE, arg2: DWORD, arg3: DWORD, arg4: DWORD, arg5: SIZE_T, ) -> PVOID; // aclui-rust/src/types_i386.rs // gen:dbd1b9e35493
    pub fn MultiByteToWideChar( arg1: UINT, arg2: DWORD, arg3: LPCSTR, arg4: ::core::ffi::c_int, arg5: LPWSTR, arg6: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:364345b52ec2
    pub fn ReleaseMutex(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:6a12a8f4cfce
    pub fn RemoveDirectoryW(arg1: LPCWSTR) -> BOOL; // aclui-rust/src/types_i386.rs // gen:f76e8add31ac
    pub fn UnmapViewOfFile(arg1: LPCVOID) -> BOOL; // aclui-rust/src/types_i386.rs // gen:80b0457f5c41
    pub fn WaitForSingleObject(hHandle: HANDLE, dwMilliseconds: DWORD) -> DWORD; // aclui-rust/src/types_i386.rs // gen:0d4f240a125e
    pub fn lstrcatW(lpString1: LPWSTR, lpString2: LPCWSTR) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:09f7e4d3dd9f
    pub fn lstrcmpA(arg1: LPCSTR, arg2: LPCSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:6254df28289b
    pub fn lstrcmpW(arg1: LPCWSTR, arg2: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:4862658b57c4
    pub fn lstrcmpiW(arg1: LPCWSTR, arg2: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:f3454dea79d1
    pub fn lstrcpyW(lpString1: LPWSTR, lpString2: LPCWSTR) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:eea6eb419b40
    pub fn lstrlenA(arg1: LPCSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:144411e62218
    pub fn lstrlenW(arg1: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:244f3df56f54
}
// ==== end port resolve ====

// ==== port resolve: cross-TU definitions (generated) ====
pub use crate::fusion::asmenum::CreateAssemblyEnum;
pub use crate::fusion::asmname::CreateAssemblyNameObject;
pub use crate::fusion::fusion::GetCachePath;
pub use crate::fusion::asmname::IAssemblyName_GetPath;
pub use crate::fusion::asmname::IAssemblyName_SetPath;
pub use crate::fusion::assembly::assembly_create;
pub use crate::fusion::assembly::assembly_get_architecture;
pub use crate::fusion::assembly::assembly_get_external_files;
pub use crate::fusion::assembly::assembly_get_name;
pub use crate::fusion::assembly::assembly_get_path;
pub use crate::fusion::assembly::assembly_get_pubkey_token;
pub use crate::fusion::assembly::assembly_get_runtime_version;
pub use crate::fusion::assembly::assembly_get_version;
pub use crate::fusion::assembly::assembly_release;
// ==== end cross-TU definitions ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfExW, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, RtlUnicodeStringPrintf, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbLengthW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfExW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCbLengthW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};
pub use conutils_h::{AnsiText, Binary, CON_STREAM, CON_STREAM_MODE, CON_WRITE_FUNC, ConInitStdStreams, ConInitStdStreamsAndMode, ConMsgPrintf, ConMsgPuts, ConPrintf, ConPrintfV, ConPuts, ConResMsgPrintf, ConResMsgPrintfEx, ConResPrintf, ConResPrintfEx, ConResPrintfV, ConResPuts, ConResPutsEx, ConSetThreadUILanguage, ConStdStreamsSetCacheCodePage, ConStreamGetOSHandle, ConStreamInit, ConStreamInitEx, ConStreamSetCacheCodePage, ConStreamSetMode, ConStreamSetOSHandle, ConStreamWrite, ConWrite, INVALID_CP, K32LoadStringW, PCON_STREAM, StdErr, StdIn, StdOut, UTF16Text, UTF8Text, WideText, csStdErr, csStdIn, csStdOut};
pub use winelist_rust::{list_add_after, list_add_before, list_add_head, list_add_tail, list_count, list_empty, list_head, list_init, list_move_head, list_move_tail, list_next, list_prev, list_remove, list_tail};

// ==== port facts: constants evaluated by clang from the C headers (generated -- `rustconv port resolve`) ====
pub const E_NOT_SUFFICIENT_BUFFER: HRESULT = 0x8007007A_u32 as HRESULT; // clang, asmname.c
pub const STRSAFE_E_INSUFFICIENT_BUFFER: HRESULT = 0x8007007A_u32 as HRESULT; // clang, asmname.c
// ==== end port facts ====

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// ==== end port local types ====

// ==== port externs: C functions declared outside the island -- c2rust signature, clang calling convention (generated -- `rustconv port resolve`) ====
extern "C" {
    pub fn _wcsdup(_Str: *const u16) -> *mut u16; // tftpd-rust/src/types_i386.rs
    pub fn _wcsicmp(_Str1: *const u16, _Str2: *const u16) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs
    pub fn _wcsnicmp(_Str1: *const u16, _Str2: *const u16, _MaxCount: usize) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs
}
extern "system" {
    pub fn BCryptHash(
        _: BCRYPT_ALG_HANDLE,
        _: PUCHAR,
        _: ULONG,
        _: PUCHAR,
        _: ULONG,
        _: PUCHAR,
        _: ULONG,
    ) -> NTSTATUS; // assembly.c
}
pub use crate::prelude::_wcsdup as wcsdup; // sdk alias
pub use crate::prelude::_wcsicmp as wcsicmp; // sdk alias
pub use crate::prelude::_wcsnicmp as wcsnicmp; // sdk alias
// ==== end port externs ====

// ==== port resolve: wine debug channels (generated) ====
#[repr(C)]
pub struct __wine_debug_channel { // wine/debug.h
    pub flags: ::core::ffi::c_uchar,
    pub name: [::core::ffi::c_char; 15],
}
pub static mut __wine_dbch_fusion: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x66\x75\x73\x69\x6f\x6e\x00\x00\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch___default: *mut __wine_debug_channel =
    unsafe { &raw mut __wine_dbch_fusion };
// ==== end wine debug channels ====

// ==== port resolve: INITGUID storage (generated) ====
#[no_mangle]
pub static IID_IAssemblyCache: GUID = GUID { Data1: 0xe707dcde, Data2: 0xd1cd, Data3: 0x11d2, Data4: [0xba, 0xb9, 0x00, 0xc0, 0x4f, 0x8e, 0xce, 0xae] };
#[no_mangle]
pub static IID_IAssemblyCacheItem: GUID = GUID { Data1: 0x9e3aaeb4, Data2: 0xd1cd, Data3: 0x11d2, Data4: [0xba, 0xb9, 0x00, 0xc0, 0x4f, 0x8e, 0xce, 0xae] };
#[no_mangle]
pub static IID_IAssemblyEnum: GUID = GUID { Data1: 0x21b8916c, Data2: 0xf28e, Data3: 0x11d2, Data4: [0xa4, 0x73, 0x00, 0xc0, 0x4f, 0x8e, 0xf4, 0x48] };
// ==== end INITGUID storage ====

// ==== port macros: SDK header macros, lowered from the preprocessor's own expansion (generated -- re-run `rustconv port macros`) ====
#[macro_export] macro_rules! IMAGE_FIRST_SECTION { ($p0:expr $(,)?) => { (((((($p0) as ULONG_PTR) + (((((core::mem::offset_of!(IMAGE_NT_HEADERS, OptionalHeader))) as LONG)) as ULONG_PTR)) + ((*(($p0) as PIMAGE_NT_HEADERS)).FileHeader.SizeOfOptionalHeader as ULONG_PTR))) as PIMAGE_SECTION_HEADER) }; } // gen:5168e1b59384
#[macro_export] macro_rules! IsEqualIID { ($p0:expr, $p1:expr $(,)?) => { (((memcmp((($p0) as _), (($p1) as _), ((core::mem::size_of::<GUID>()) as _))) as isize == 0) as c_int) }; } // gen:aa85287a8771
#[macro_export] macro_rules! max { ($p0:expr, $p1:expr $(,)?) => { (if ((($p0 > $p1) as c_int)) as isize != 0 { $p0 } else { $p1 }) }; } // gen:29bb71d79dfd
pub const BCRYPT_SHA1_ALG_HANDLE: BCRYPT_ALG_HANDLE = 0x31usize as BCRYPT_ALG_HANDLE; // gen:07dca51161b0
pub const COR_E_ASSEMBLYEXPECTED: HRESULT = (((((((1) as c_uint) << 31) | (((19) as c_uint) << 16)) | ((0x1018) as c_uint))) as HRESULT); // gen:6daa9bd57244
pub const E_FAIL: HRESULT = ((0x80004005u32) as HRESULT); // gen:1275c1cb9e8d
pub const E_INVALIDARG: HRESULT = ((0x80070057u32) as HRESULT); // gen:cd8a52171603
pub const E_NOINTERFACE: HRESULT = ((0x80004002u32) as HRESULT); // gen:80daa5b2ffa6
pub const E_NOTIMPL: HRESULT = ((0x80004001u32) as HRESULT); // gen:cbf314acc21c
pub const E_OUTOFMEMORY: HRESULT = ((0x8007000Eu32) as HRESULT); // gen:98bee37aa995
pub const FUSION_E_INVALID_NAME: HRESULT = (((((((1) as c_uint) << 31) | (((19) as c_uint) << 16)) | ((0x1047) as c_uint))) as HRESULT); // gen:114b5eb98175
pub const FUSION_E_PRIVATE_ASM_DISALLOWED: HRESULT = (((((((1) as c_uint) << 31) | (((19) as c_uint) << 16)) | ((0x1044) as c_uint))) as HRESULT); // gen:f4f9b778f48a
#[inline] // gen:f1762a653e25
pub unsafe fn IAssemblyCacheItem_AddRef(This: *mut IAssemblyCacheItem) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:ec85556d2f3e
pub unsafe fn IAssemblyCache_AddRef(This: *mut IAssemblyCache) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:66f2665c78e5
pub unsafe fn IAssemblyEnum_AddRef(This: *mut IAssemblyEnum) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:b81865497c38
pub unsafe fn IAssemblyEnum_GetNextAssembly(This: *mut IAssemblyEnum, pvReserved: LPVOID, ppName: *mut *mut IAssemblyName, dwFlags: DWORD) -> HRESULT { ((*(*This).lpVtbl).GetNextAssembly.unwrap_unchecked())(This, pvReserved, ppName, dwFlags) } // widl C wrapper
#[inline] // gen:39ed4c402825
pub unsafe fn IAssemblyEnum_Release(This: *mut IAssemblyEnum) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:d16afa8d48cc
pub unsafe fn IAssemblyName_AddRef(This: *mut IAssemblyName) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:923e4dec9c61
pub unsafe fn IAssemblyName_GetName(This: *mut IAssemblyName, lpcwBuffer: LPDWORD, pwzName: *mut WCHAR) -> HRESULT { ((*(*This).lpVtbl).GetName.unwrap_unchecked())(This, lpcwBuffer, pwzName) } // widl C wrapper
#[inline] // gen:fdbeba2f67fb
pub unsafe fn IAssemblyName_GetProperty(This: *mut IAssemblyName, PropertyId: DWORD, pvProperty: LPVOID, pcbProperty: LPDWORD) -> HRESULT { ((*(*This).lpVtbl).GetProperty.unwrap_unchecked())(This, PropertyId, pvProperty, pcbProperty) } // widl C wrapper
#[inline] // gen:e3c64966c6af
pub unsafe fn IAssemblyName_IsEqual(This: *mut IAssemblyName, pName: *mut IAssemblyName, dwCmpFlags: DWORD) -> HRESULT { ((*(*This).lpVtbl).IsEqual.unwrap_unchecked())(This, pName, dwCmpFlags) } // widl C wrapper
#[inline] // gen:c14099b1141d
pub unsafe fn IAssemblyName_Release(This: *mut IAssemblyName) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
pub const INVALID_FILE_ATTRIBUTES: DWORD = (((-(1 as c_int))) as DWORD); // gen:da773c86944d
pub type REFIID = *const IID; // gen:c79168ffaea6
pub const S_FALSE: HRESULT = ((1) as HRESULT); // gen:b1b8213e7dac
pub const S_OK: HRESULT = ((0) as HRESULT); // gen:9969a2c48b97
pub use crate::{IMAGE_FIRST_SECTION, IsEqualIID, max};
// ==== end SDK header macros ====

// ==== port macros: the module's own C macros (generated -- `rustconv port macros`) ====
// dll/win32/fusion/assembly.c:39: #define TableFromToken(tk) (TypeFromToken(tk) >> 24) // gen:f2f8460edb75
#[allow(unused_macros)]
macro_rules! TableFromToken {
    // corhdr.h: `#define TypeFromToken(tk) ((ULONG32)((tk) & 0xff000000))`, inlined.
    ($tk:expr $(,)?) => {
        (((($tk) as ULONG32) & 0xff000000) >> 24)
    };
}
#[allow(unused_imports)]
pub(crate) use TableFromToken;
// dll/win32/fusion/assembly.c:40: #define TokenFromTable(idx) (idx << 24) // gen:337efbfd5931
#[allow(unused_macros)]
macro_rules! TokenFromTable {
    ($idx:expr $(,)?) => {
        (::win32macros_rust::c_arith::c_shl($idx, 24i32))
    };
}
#[allow(unused_imports)]
pub(crate) use TokenFromTable;
// dll/win32/fusion/fusionpriv.h:453: header-inline `token_to_str` // gen:70b769aaa1d2
#[allow(dead_code)]
#[inline]
pub unsafe fn token_to_str(bytes: *mut BYTE, str: LPWSTR) {
    let hexval: [WCHAR; 16] = [
        b'0' as WCHAR, b'1' as WCHAR, b'2' as WCHAR, b'3' as WCHAR,
        b'4' as WCHAR, b'5' as WCHAR, b'6' as WCHAR, b'7' as WCHAR,
        b'8' as WCHAR, b'9' as WCHAR, b'a' as WCHAR, b'b' as WCHAR,
        b'c' as WCHAR, b'd' as WCHAR, b'e' as WCHAR, b'f' as WCHAR,
    ];

    let mut i: DWORD = 0;
    while i < BYTES_PER_TOKEN {
        *str.add((i * 2) as usize) = hexval[((*bytes.add(i as usize) >> 4) & 0xF) as usize];
        *str.add((i * 2 + 1) as usize) = hexval[(*bytes.add(i as usize) & 0x0F) as usize];
        i += 1;
    }
    *str.add((i * 2) as usize) = 0;
}
// ==== end port macros ====
