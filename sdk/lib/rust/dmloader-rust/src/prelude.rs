//! dmloader-rust prelude — the single import surface the translated modules use.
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
pub const CLSCTX_INPROC_SERVER: DWORD = 0x1; // acppage-rust/src/prelude.rs // gen:b43ac871f918
pub const DMUS_FOURCC_BAND_FORM: DWORD = 0x44424D44; // dmusic-rust/src/prelude.rs // gen:3886d3c60787
pub const DMUS_FOURCC_UNAM_CHUNK: DWORD = 0x4D414E55; // dmusic-rust/src/prelude.rs // gen:1e158dd0fdfa
pub const FOURCC_DLS: DWORD = 0x20534C44; // dmusic-rust/src/prelude.rs // gen:b7b721e61d5c
pub const FOURCC_RIFF: DWORD = 0x46464952; // comctl32-rust/src/prelude.rs // gen:e2d033ce2135
pub const STREAM_SEEK_CUR: DWORD = 1; // comctl32-rust/src/prelude.rs // gen:fb3424458022
pub const STREAM_SEEK_END: DWORD = 2; // ole32-rust/src/consts.rs // gen:a8d972053bc6
pub const STREAM_SEEK_SET: DWORD = 0; // comctl32-rust/src/prelude.rs // gen:7efdff3b6280
extern "C" {
    pub fn calloc(_NumOfElements: usize, _SizeOfElements: usize) -> *mut ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:ac9fcfaa03b4
    pub fn debugstr_chunk(chunk: *const chunk_entry) -> *const ::core::ffi::c_char; // dmusic-rust/src/dmusic/dmobject.rs // gen:64031e86d1ea
    pub fn debugstr_dmguid(id: *const GUID) -> *const ::core::ffi::c_char; // dmusic-rust/src/dmusic/dmobject.rs // gen:ca4ffb37a431
    pub fn dmobj_parsedescriptor(stream: *mut IStream, riff: *const chunk_entry, desc: *mut DMUS_OBJECTDESC, supported: DWORD) -> HRESULT; // dmusic-rust/src/dmusic/dmobject.rs // gen:75245c21dbc3
    pub fn dmobject_init(dmobj: *mut dmobject, class: *const GUID, outer_unk: *mut IUnknown); // dmusic-rust/src/dmusic/dmobject.rs // gen:095a9b8634c2
    pub fn dump_DMUS_OBJECTDESC(desc: *mut DMUS_OBJECTDESC); // dmusic-rust/src/dmusic/dmobject.rs // gen:bd2395b2fde9
    pub fn free(_Memory: *mut ::core::ffi::c_void); // tftpd-rust/src/types_i386.rs // gen:129efe726342
    pub fn malloc(_Size: usize) -> *mut ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:0a85876e0f04
    pub fn sprintf( _Dest: *mut ::core::ffi::c_char, _Format: *const ::core::ffi::c_char, ... ) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs // gen:511e7f039c95
    pub fn stream_get_chunk(stream: *mut IStream, chunk: *mut chunk_entry) -> HRESULT; // dmusic-rust/src/dmusic/dmobject.rs // gen:65156978a1d9
    pub fn stream_skip_chunk(stream: *mut IStream, chunk: *const chunk_entry) -> HRESULT; // dmusic-rust/src/dmusic/dmobject.rs // gen:cadf3238412d
    #[link_name = "_snwprintf"]
    pub fn swprintf(s: *mut u16, n: usize, fmt: *const u16, ...) -> c_int; // comdlg32-rust/src/prelude.rs // gen:190a2356c9e8
    pub fn wcscpy(_Dest: *mut u16, _Source: *const u16) -> *mut u16; // tftpd-rust/src/types_i386.rs // gen:7dd539a8e42e
    pub fn wcsncmp(_Str1: *const u16, _Str2: *const u16, _MaxCount: usize) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs // gen:a98bda7b6939
    pub fn wine_dbg_sprintf(format: *const ::core::ffi::c_char, ...) -> *const ::core::ffi::c_char; // winegdi-rust/src/types_i386.rs // gen:64f2d13938b7
    pub static IID_IStream: GUID; // aclui-rust/src/types_amd64.rs // gen:fa5c22881679
}
extern "system" {
    pub fn CloseHandle(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:4a43278b42fd
    pub fn CoCreateInstance( rclsid: *const CLSID, pUnkOuter: LPUNKNOWN, dwClsContext: DWORD, iid: *const IID, ppv: *mut LPVOID, ) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:37c979b076a1
    pub fn CreateFileW( arg1: LPCWSTR, arg2: DWORD, arg3: DWORD, arg4: LPSECURITY_ATTRIBUTES, arg5: DWORD, arg6: DWORD, arg7: HANDLE, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:90b2fdf62411
    pub fn FileTimeToLocalFileTime(arg1: *const FILETIME, arg2: LPFILETIME) -> BOOL; // aclui-rust/src/types_i386.rs // gen:a287c77c8b41
    pub fn FindClose(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:0f80793a5268
    pub fn FindFirstFileW(arg1: LPCWSTR, arg2: LPWIN32_FIND_DATAW) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:08dcd32fadea
    pub fn FindNextFileW(arg1: HANDLE, arg2: LPWIN32_FIND_DATAW) -> BOOL; // aclui-rust/src/types_i386.rs // gen:1a65a8f74265
    pub fn GetFileAttributesW(lpFileName: LPCWSTR) -> DWORD; // aclui-rust/src/types_i386.rs // gen:9a4eff018916
    pub fn GetLastError() -> DWORD; // aclui-rust/src/types_i386.rs // gen:50e246193424
    pub fn GetProcessHeap() -> HANDLE; // aclui-rust/src/types_i386.rs // gen:8b50fa1e44f3
    pub fn HeapAlloc(arg1: HANDLE, arg2: DWORD, arg3: SIZE_T) -> PVOID; // aclui-rust/src/types_i386.rs // gen:3aaa7317691b
    pub fn IsBadReadPtr(arg1: *const ::core::ffi::c_void, arg2: UINT_PTR) -> BOOL; // aclui-rust/src/types_i386.rs // gen:8480f7ee53e5
    pub fn ReadFile( arg1: HANDLE, arg2: PVOID, arg3: DWORD, arg4: PDWORD, arg5: LPOVERLAPPED, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:49bda6930c6d
    pub fn RegCloseKey(hKey: HKEY) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:d83c13224bef
    pub fn RegOpenKeyExW( arg1: HKEY, arg2: LPCWSTR, arg3: DWORD, arg4: REGSAM, arg5: PHKEY, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:a5045db5aff0
    pub fn RegQueryValueExW( hKey: HKEY, lpValueName: LPCWSTR, lpReserved: LPDWORD, lpType: LPDWORD, lpData: LPBYTE, lpcbData: LPDWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:cef016468a4f
    pub fn SearchPathW( lpPath: LPCWSTR, lpFileName: LPCWSTR, lpExtension: LPCWSTR, nBufferLength: DWORD, lpBuffer: LPWSTR, lpFilePart: *mut LPWSTR, ) -> DWORD; // aclui-rust/src/types_i386.rs // gen:48975d036414
    pub fn SetFilePointer(arg1: HANDLE, arg2: LONG, arg3: PLONG, arg4: DWORD) -> DWORD; // aclui-rust/src/types_i386.rs // gen:5bf26683f6db
    pub fn dmobj_IDirectMusicObject_AddRef(iface: *mut IDirectMusicObject) -> ULONG; // dmusic-rust/src/dmusic/dmobject.rs // gen:66edadfdabd4
    pub fn dmobj_IDirectMusicObject_GetDescriptor(iface: *mut IDirectMusicObject, desc: *mut DMUS_OBJECTDESC) -> HRESULT; // dmusic-rust/src/dmusic/dmobject.rs // gen:25a23b1b05b3
    pub fn dmobj_IDirectMusicObject_QueryInterface(iface: *mut IDirectMusicObject, riid: *const IID, ret_iface: *mut *mut ::core::ffi::c_void) -> HRESULT; // dmusic-rust/src/dmusic/dmobject.rs // gen:8a4355ef8550
    pub fn dmobj_IDirectMusicObject_Release(iface: *mut IDirectMusicObject) -> ULONG; // dmusic-rust/src/dmusic/dmobject.rs // gen:4502775d5681
    pub fn dmobj_IDirectMusicObject_SetDescriptor(iface: *mut IDirectMusicObject, desc: *mut DMUS_OBJECTDESC) -> HRESULT; // dmusic-rust/src/dmusic/dmobject.rs // gen:bd117cfadca2
    pub fn dmobj_IPersistStream_AddRef(iface: *mut IPersistStream) -> ULONG; // dmusic-rust/src/dmusic/dmobject.rs // gen:dbabe5963d44
    pub fn dmobj_IPersistStream_GetClassID(iface: *mut IPersistStream, class: *mut CLSID) -> HRESULT; // dmusic-rust/src/dmusic/dmobject.rs // gen:fe8998662953
    pub fn dmobj_IPersistStream_QueryInterface(iface: *mut IPersistStream, riid: *const IID, ret_iface: *mut *mut ::core::ffi::c_void) -> HRESULT; // dmusic-rust/src/dmusic/dmobject.rs // gen:0e3373977b54
    pub fn dmobj_IPersistStream_Release(iface: *mut IPersistStream) -> ULONG; // dmusic-rust/src/dmusic/dmobject.rs // gen:f841047bcab5
    pub fn lstrcmpW(arg1: LPCWSTR, arg2: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:4862658b57c4
    pub fn lstrcpyW(lpString1: LPWSTR, lpString2: LPCWSTR) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:eea6eb419b40
    pub fn lstrcpynW(arg1: LPWSTR, arg2: LPCWSTR, arg3: ::core::ffi::c_int) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:0abd4a9770ae
    pub fn lstrlenW(arg1: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:244f3df56f54
    pub fn unimpl_IPersistStream_GetSizeMax(iface: *mut IPersistStream, size: *mut ULARGE_INTEGER) -> HRESULT; // dmusic-rust/src/dmusic/dmobject.rs // gen:f9b34baff443
    pub fn unimpl_IPersistStream_IsDirty(iface: *mut IPersistStream) -> HRESULT; // dmusic-rust/src/dmusic/dmobject.rs // gen:5a64935f3c1b
    pub fn unimpl_IPersistStream_Save(iface: *mut IPersistStream, stream: *mut IStream, clear_dirty: BOOL) -> HRESULT; // dmusic-rust/src/dmusic/dmobject.rs // gen:6177b023fd45
}
// ==== end port resolve ====

// ==== port resolve: cross-TU definitions (generated) ====
pub use crate::dmloader::loaderstream::DMUSIC_CreateDirectMusicLoaderResourceStream;
pub use crate::dmloader::loaderstream::IDirectMusicLoaderResourceStream_Attach;
pub use crate::dmloader::debug::IS_VALID_DMFORM;
pub use crate::dmloader::loader::create_dmloader;
pub use crate::dmloader::debug::debugstr_DMUS_IO_CONTAINED_OBJECT_HEADER;
pub use crate::dmloader::debug::debugstr_DMUS_IO_CONTAINER_HEADER;
pub use crate::dmloader::loaderstream::file_stream_create;
pub use crate::dmloader::loaderstream::loader_stream_create;
// ==== end cross-TU definitions ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, RtlUnicodeStringPrintf, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbLengthW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfExW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};
pub use conutils_h::{AnsiText, Binary, CON_STREAM, CON_STREAM_MODE, CON_WRITE_FUNC, ConInitStdStreams, ConInitStdStreamsAndMode, ConMsgPrintf, ConMsgPuts, ConPrintf, ConPrintfV, ConPuts, ConResMsgPrintf, ConResMsgPrintfEx, ConResPrintf, ConResPrintfEx, ConResPrintfV, ConResPuts, ConResPutsEx, ConSetThreadUILanguage, ConStdStreamsSetCacheCodePage, ConStreamGetOSHandle, ConStreamInit, ConStreamInitEx, ConStreamSetCacheCodePage, ConStreamSetMode, ConStreamSetOSHandle, ConStreamWrite, ConWrite, INVALID_CP, K32LoadStringW, PCON_STREAM, StdErr, StdIn, StdOut, UTF16Text, UTF8Text, WideText, csStdErr, csStdIn, csStdOut};
pub use winelist_rust::{list_add_after, list_add_before, list_add_head, list_add_tail, list_count, list_empty, list_head, list_init, list_move_head, list_move_tail, list_next, list_prev, list_remove, list_tail};

// ==== port facts: constants evaluated by clang from the C headers (generated -- `rustconv port resolve`) ====
pub const DMUS_FOURCC_AUDIOPATH_FORM: DWORD = 0x50414D44; // clang, debug.c
pub const DMUS_FOURCC_CATEGORY_CHUNK: DWORD = 0x67746163; // clang, container.c
pub const DMUS_FOURCC_CHORDMAP_FORM: DWORD = 0x52504D44; // clang, debug.c
pub const DMUS_FOURCC_CONTAINED_ALIAS_CHUNK: DWORD = 0x61626F63; // clang, container.c
pub const DMUS_FOURCC_CONTAINED_OBJECTS_LIST: DWORD = 0x6C736F63; // clang, container.c
pub const DMUS_FOURCC_CONTAINED_OBJECT_CHUNK: DWORD = 0x68626F63; // clang, container.c
pub const DMUS_FOURCC_CONTAINED_OBJECT_LIST: DWORD = 0x6C626F63; // clang, container.c
pub const DMUS_FOURCC_CONTAINER_CHUNK: DWORD = 0x686E6F63; // clang, container.c
pub const DMUS_FOURCC_CONTAINER_FORM: DWORD = 0x4E434D44; // clang, container.c
pub const DMUS_FOURCC_DATE_CHUNK: DWORD = 0x65746164; // clang, container.c
pub const DMUS_FOURCC_FILE_CHUNK: DWORD = 0x656C6966; // clang, container.c
pub const DMUS_FOURCC_GUID_CHUNK: DWORD = 0x64697567; // clang, container.c
pub const DMUS_FOURCC_NAME_CHUNK: DWORD = 0x656D616E; // clang, container.c
pub const DMUS_FOURCC_REF_CHUNK: DWORD = 0x68666572; // clang, container.c
pub const DMUS_FOURCC_REF_LIST: DWORD = 0x46524D44; // clang, container.c
pub const DMUS_FOURCC_SCRIPT_FORM: DWORD = 0x43534D44; // clang, debug.c
pub const DMUS_FOURCC_SEGMENT_FORM: DWORD = 0x47534D44; // clang, debug.c
pub const DMUS_FOURCC_STYLE_FORM: DWORD = 0x54534D44; // clang, debug.c
pub const DMUS_FOURCC_TOOLGRAPH_FORM: DWORD = 0x47544D44; // clang, debug.c
pub const DMUS_FOURCC_TRACK_FORM: DWORD = 0x4B544D44; // clang, debug.c
pub const DMUS_FOURCC_UNFO_LIST: DWORD = 0x4F464E55; // clang, container.c
pub const DMUS_FOURCC_VERSION_CHUNK: DWORD = 0x73726576; // clang, container.c
pub const FOURCC_LIST: DWORD = 0x5453494C; // clang, container.c
// ==== end port facts ====

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// ==== end port local types ====

// ==== port externs: C functions declared outside the island -- c2rust signature, clang calling convention (generated -- `rustconv port resolve`) ====
extern "C" {
    pub fn __wine_dbg_get_channel_flags(channel: *mut __wine_debug_channel) -> ::core::ffi::c_uchar; // loader.c
    pub fn _wcsicmp(_Str1: *const u16, _Str2: *const u16) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs
    pub fn ros_dbg_log(
        cls: __wine_debug_class,
        ch: *mut __wine_debug_channel,
        file: *const ::core::ffi::c_char,
        func: *const ::core::ffi::c_char,
        line: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int; // container.c
}
pub use crate::prelude::_wcsicmp as wcsicmp; // sdk alias
// ==== end port externs ====

// ==== port resolve: wine debug channels (generated) ====
pub type __wine_debug_class = ::core::ffi::c_int; // enum, wine/debug.h
#[repr(C)]
pub struct __wine_debug_channel { // wine/debug.h
    pub flags: ::core::ffi::c_uchar,
    pub name: [::core::ffi::c_char; 15],
}
pub static mut __wine_dbch_dmloader: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x64\x6d\x6c\x6f\x61\x64\x65\x72\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch_dmfile: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x64\x6d\x66\x69\x6c\x65\x00\x00\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch_dmfileraw: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x64\x6d\x66\x69\x6c\x65\x72\x61\x77\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch___default: *mut __wine_debug_channel =
    unsafe { &raw mut __wine_dbch_dmloader };
// ==== end wine debug channels ====

// ==== port macros: SDK header macros, lowered from the preprocessor's own expansion (generated -- re-run `rustconv port macros`) ====
#[macro_export] macro_rules! IDirectMusicLoader_GetObject { ($p0:expr, $p1:expr, $p2:expr, $p3:expr $(,)?) => { ((*(*$p0).lpVtbl)._GetObject).unwrap_unchecked()((($p0) as _), (($p1) as _), (($p2) as _), (($p3) as _)) }; } // gen:dc4a5b1fea1a
#[macro_export] macro_rules! IsEqualCLSID { ($p0:expr, $p1:expr $(,)?) => { (((memcmp((($p0) as _), (($p1) as _), ((core::mem::size_of::<GUID>()) as _))) as isize == 0) as c_int) }; } // gen:f2d273a54bca
#[macro_export] macro_rules! IsEqualIID { ($p0:expr, $p1:expr $(,)?) => { (((memcmp((($p0) as _), (($p1) as _), ((core::mem::size_of::<GUID>()) as _))) as isize == 0) as c_int) }; } // gen:aa85287a8771
#[macro_export] macro_rules! mmioFOURCC { ($p0:expr, $p1:expr, $p2:expr, $p3:expr $(,)?) => { ((((((($p0) as BYTE)) as DWORD) | ((((($p1) as BYTE)) as DWORD) << 8)) | ((((($p2) as BYTE)) as DWORD) << 16)) | ((((($p3) as BYTE)) as DWORD) << 24)) }; } // gen:1c4ece2a2146
pub const CLASS_E_CLASSNOTAVAILABLE: HRESULT = ((0x80040111u32) as HRESULT); // gen:1197fd83f980
pub const CLASS_E_NOAGGREGATION: HRESULT = ((0x80040110u32) as HRESULT); // gen:01676cfea511
pub const DMUS_E_ALREADY_LOADED: HRESULT = (((((((1) as c_uint) << 31) | (((2168) as c_uint) << 16)) | (((0x1000 + 0x0111)) as c_uint))) as HRESULT); // gen:560b38f18da3
pub const DMUS_E_DESCEND_CHUNK_FAIL: HRESULT = (((((((1) as c_uint) << 31) | (((2168) as c_uint) << 16)) | (((0x1000 + 0x0210)) as c_uint))) as HRESULT); // gen:709aa0de5e56
pub const DMUS_E_LOADER_BADPATH: HRESULT = (((((((1) as c_uint) << 31) | (((2168) as c_uint) << 16)) | (((0x1000 + 0x0181)) as c_uint))) as HRESULT); // gen:f95028576864
pub const DMUS_E_LOADER_FAILEDOPEN: HRESULT = (((((((1) as c_uint) << 31) | (((2168) as c_uint) << 16)) | (((0x1000 + 0x0182)) as c_uint))) as HRESULT); // gen:51f937d4085f
pub const DMUS_E_LOADER_FORMATNOTSUPPORTED: HRESULT = (((((((1) as c_uint) << 31) | (((2168) as c_uint) << 16)) | (((0x1000 + 0x0183)) as c_uint))) as HRESULT); // gen:def9b5e49e82
pub const DMUS_E_LOADER_NOCLASSID: HRESULT = (((((((1) as c_uint) << 31) | (((2168) as c_uint) << 16)) | (((0x1000 + 0x0180)) as c_uint))) as HRESULT); // gen:3c7630fe654d
pub const DMUS_E_LOADER_NOFILENAME: HRESULT = (((((((1) as c_uint) << 31) | (((2168) as c_uint) << 16)) | (((0x1000 + 0x0186)) as c_uint))) as HRESULT); // gen:7f2c28f86e70
pub const DMUS_E_LOADER_OBJECTNOTFOUND: HRESULT = (((((((1) as c_uint) << 31) | (((2168) as c_uint) << 16)) | (((0x1000 + 0x0185)) as c_uint))) as HRESULT); // gen:7ff86167f8f5
pub const DMUS_E_UNSUPPORTED_STREAM: HRESULT = (((((((1) as c_uint) << 31) | (((2168) as c_uint) << 16)) | (((0x1000 + 0x0150)) as c_uint))) as HRESULT); // gen:5be5be72b906
pub const DMUS_S_PARTIALLOAD: HRESULT = (((((((0) as c_uint) << 31) | (((2168) as c_uint) << 16)) | (((0x1000 + 0x091)) as c_uint))) as HRESULT); // gen:d88193e46494
pub const DMUS_S_STRING_TRUNCATED: HRESULT = (((((((0) as c_uint) << 31) | (((2168) as c_uint) << 16)) | (((0x1000 + 0x210)) as c_uint))) as HRESULT); // gen:75ad57851493
pub const E_FAIL: HRESULT = ((0x80004005u32) as HRESULT); // gen:1275c1cb9e8d
pub const E_INVALIDARG: HRESULT = ((0x80070057u32) as HRESULT); // gen:cd8a52171603
pub const E_NOINTERFACE: HRESULT = ((0x80004002u32) as HRESULT); // gen:80daa5b2ffa6
pub const E_NOTIMPL: HRESULT = ((0x80004001u32) as HRESULT); // gen:cbf314acc21c
pub const E_OUTOFMEMORY: HRESULT = ((0x8007000Eu32) as HRESULT); // gen:98bee37aa995
pub const E_POINTER: HRESULT = ((0x80004003u32) as HRESULT); // gen:f72eeacc5d42
pub const HKEY_LOCAL_MACHINE: HKEY = ((((((0x80000002u32) as LONG)) as LONG_PTR)) as HKEY); // gen:6463b26ca00d
#[inline] // gen:dc9a16403a7a
pub unsafe fn IClassFactory_AddRef(This: *mut IClassFactory) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:2c63a24ac4ab
pub unsafe fn IDirectMusicContainer_QueryInterface(This: *mut IDirectMusicContainer, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:e99691f89fed
pub unsafe fn IDirectMusicContainer_Release(This: *mut IDirectMusicContainer) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:a4d78a84cbe9
pub unsafe fn IDirectMusicGetLoader_AddRef(This: *mut IDirectMusicGetLoader) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:1e2fe438bfa8
pub unsafe fn IDirectMusicGetLoader_GetLoader(This: *mut IDirectMusicGetLoader, ppLoader: *mut *mut IDirectMusicLoader) -> HRESULT { ((*(*This).lpVtbl).GetLoader.unwrap_unchecked())(This, ppLoader) } // widl C wrapper
#[inline] // gen:7d93608b8951
pub unsafe fn IDirectMusicGetLoader_Release(This: *mut IDirectMusicGetLoader) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:b8b30563cd63
pub unsafe fn IDirectMusicLoader8_ClearCache(This: *mut IDirectMusicLoader8, rguidClass: *const GUID) -> HRESULT { ((*(*This).lpVtbl).ClearCache.unwrap_unchecked())(This, rguidClass) } // widl C wrapper
#[inline] // gen:0bf99d9e4512
pub unsafe fn IDirectMusicLoader8_ReleaseObject(This: *mut IDirectMusicLoader8, pObject: *mut IDirectMusicObject) -> HRESULT { ((*(*This).lpVtbl).ReleaseObject.unwrap_unchecked())(This, pObject) } // widl C wrapper
#[inline] // gen:7cc60d722edc
pub unsafe fn IDirectMusicLoader8_SetObject(This: *mut IDirectMusicLoader8, pDesc: LPDMUS_OBJECTDESC) -> HRESULT { ((*(*This).lpVtbl).SetObject.unwrap_unchecked())(This, pDesc) } // widl C wrapper
#[inline] // gen:90c415c64b6c
pub unsafe fn IDirectMusicLoader_AddRef(This: *mut IDirectMusicLoader) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:899647621cc5
pub unsafe fn IDirectMusicLoader_QueryInterface(This: *mut IDirectMusicLoader, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:fcefccebbbcb
pub unsafe fn IDirectMusicLoader_Release(This: *mut IDirectMusicLoader) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:4ba68c6e1dd2
pub unsafe fn IDirectMusicLoader_ReleaseObject(This: *mut IDirectMusicLoader, pObject: *mut IDirectMusicObject) -> HRESULT { ((*(*This).lpVtbl).ReleaseObject.unwrap_unchecked())(This, pObject) } // widl C wrapper
#[inline] // gen:936fbabc9b6e
pub unsafe fn IDirectMusicLoader_SetObject(This: *mut IDirectMusicLoader, pDesc: LPDMUS_OBJECTDESC) -> HRESULT { ((*(*This).lpVtbl).SetObject.unwrap_unchecked())(This, pDesc) } // widl C wrapper
#[inline] // gen:a0623c41ffa1
pub unsafe fn IDirectMusicObject_AddRef(This: *mut IDirectMusicObject) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:1b0d0979346b
pub unsafe fn IDirectMusicObject_GetDescriptor(This: *mut IDirectMusicObject, pDesc: LPDMUS_OBJECTDESC) -> HRESULT { ((*(*This).lpVtbl).GetDescriptor.unwrap_unchecked())(This, pDesc) } // widl C wrapper
#[inline] // gen:12ac7a59c66c
pub unsafe fn IDirectMusicObject_ParseDescriptor(This: *mut IDirectMusicObject, pStream: LPSTREAM, pDesc: LPDMUS_OBJECTDESC) -> HRESULT { ((*(*This).lpVtbl).ParseDescriptor.unwrap_unchecked())(This, pStream, pDesc) } // widl C wrapper
#[inline] // gen:648f962861da
pub unsafe fn IDirectMusicObject_QueryInterface(This: *mut IDirectMusicObject, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:a9cbf55e5d46
pub unsafe fn IDirectMusicObject_Release(This: *mut IDirectMusicObject) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
pub const INVALID_FILE_ATTRIBUTES: DWORD = (((-(1 as c_int))) as DWORD); // gen:da773c86944d
pub const INVALID_SET_FILE_POINTER: DWORD = (((-(1 as c_int))) as DWORD); // gen:213ce84313f7
#[inline] // gen:13bcdecdceff
pub unsafe fn IPersistStream_Load(This: *mut IPersistStream, pStm: *mut IStream) -> HRESULT { ((*(*This).lpVtbl).Load.unwrap_unchecked())(This, pStm) } // widl C wrapper
#[inline] // gen:c8380c005683
pub unsafe fn IPersistStream_Release(This: *mut IPersistStream) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:0a1347f446dd
pub unsafe fn IStream_AddRef(This: *mut IStream) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:f65aad61261f
pub unsafe fn IStream_Clone(This: *mut IStream, ppstm: *mut *mut IStream) -> HRESULT { ((*(*This).lpVtbl).Clone.unwrap_unchecked())(This, ppstm) } // widl C wrapper
#[inline] // gen:9ae2265f34c0
pub unsafe fn IStream_QueryInterface(This: *mut IStream, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:57df1036880d
pub unsafe fn IStream_Read(This: *mut IStream, pv: *mut ::core::ffi::c_void, cb: ULONG, pcbRead: *mut ULONG) -> HRESULT { ((*(*This).lpVtbl).Read.unwrap_unchecked())(This, pv, cb, pcbRead) } // widl C wrapper
#[inline] // gen:41d6f1edc6ec
pub unsafe fn IStream_Release(This: *mut IStream) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:74bd0263bdaf
pub unsafe fn IStream_Seek(This: *mut IStream, dlibMove: LARGE_INTEGER, dwOrigin: DWORD, plibNewPosition: *mut ULARGE_INTEGER) -> HRESULT { ((*(*This).lpVtbl).Seek.unwrap_unchecked())(This, dlibMove, dwOrigin, plibNewPosition) } // widl C wrapper
#[inline] // gen:6ad0b58c268c
pub unsafe fn IUnknown_AddRef(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:38acc17a31e7
pub unsafe fn IUnknown_QueryInterface(This: *mut IUnknown, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
pub type REFCLSID = *const CLSID; // gen:4a91e3a9efb2
pub type REFGUID = *const GUID; // gen:4c78e76f64d6
pub type REFIID = *const IID; // gen:c79168ffaea6
pub const REGDB_E_CLASSNOTREG: HRESULT = ((0x80040154u32) as HRESULT); // gen:b3928eb86c06
pub const S_FALSE: HRESULT = ((1) as HRESULT); // gen:b1b8213e7dac
pub const S_OK: HRESULT = ((0) as HRESULT); // gen:9969a2c48b97
pub use crate::{IDirectMusicLoader_GetObject, IsEqualCLSID, IsEqualIID, mmioFOURCC};
// ==== end SDK header macros ====

// ==== port macros: the module's own C macros (generated -- `rustconv port macros`) ====
// dll/directx/wine/dmloader/debug.h:30: #define DM_STRUCT_INIT(x) do { memset((x), 0, sizeof(*(x))); (x)->dwSize = sizeof(*x); } while (0) // gen:aa4f45ec89f0
#[allow(unused_macros)]
macro_rules! DM_STRUCT_INIT {
    ($x:expr $(,)?) => {{
        memset(($x) as *mut _, 0, core::mem::size_of_val(&*$x));
        (*$x).dwSize = core::mem::size_of_val(&*$x) as _;
    }};
}
#[allow(unused_imports)]
pub(crate) use DM_STRUCT_INIT;
// ==== end port macros ====

// dmloader_private.h's `ICOM_THIS_MULTI(impl, field, iface)` declares `This`; a macro cannot
// bind a name for its caller in Rust (hygiene), so it is the expression and the call site
// writes `let This = ICOM_THIS_MULTI!(..);`. Hand-written, outside the generated block.
#[allow(unused_macros)]
macro_rules! ICOM_THIS_MULTI {
    ($impl:ty, $field:ident, $iface:expr $(,)?) => {
        ($iface)
            .cast::<u8>()
            .wrapping_sub(core::mem::offset_of!($impl, $field))
            .cast::<$impl>()
    };
}
#[allow(unused_imports)]
pub(crate) use ICOM_THIS_MULTI;
