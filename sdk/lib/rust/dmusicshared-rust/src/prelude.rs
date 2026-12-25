//! dmusic-rust prelude — the single import surface the translated modules use.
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
pub const CLSCTX_INPROC: u32 = 3; // cleanmgr-rust/src/prelude.rs // gen:cb5fecedc5ff
pub const CLSCTX_INPROC_SERVER: DWORD = 0x1; // acppage-rust/src/prelude.rs // gen:b43ac871f918
pub const CP_ACP: u32 = 0; // advapi32-sys/src/bindgen_amd64.rs // gen:b2344a3cbdb6
pub const DMUS_PMSGF_MUSICTIME: enumDMUS_PMSGF_FLAGS = enumDMUS_PMSGF_FLAGS_DMUS_PMSGF_MUSICTIME; // island enum // gen:42321b6ef5fb
pub const DMUS_PMSGT_PATCH: enumDMUS_PMSGT_TYPES = enumDMUS_PMSGT_TYPES_DMUS_PMSGT_PATCH; // island enum // gen:958cbb885757
pub const E_NOT_SUFFICIENT_BUFFER: HRESULT = 0x8007_007Au32 as HRESULT; // mfplat-rust/src/prelude.rs // gen:6f07ab86ef3e
pub const FOURCC_RIFF: DWORD = 0x46464952; // comctl32-rust/src/prelude.rs // gen:e2d033ce2135
pub const STATFLAG_NONAME: DWORD = 1; // mfplat-rust/src/prelude.rs // gen:3d36e63ba282
pub const STREAM_SEEK_CUR: DWORD = 1; // comctl32-rust/src/prelude.rs // gen:fb3424458022
pub const STREAM_SEEK_SET: DWORD = 0; // comctl32-rust/src/prelude.rs // gen:7efdff3b6280
extern "C" {
    pub fn calloc(arg1: ::core::ffi::c_uint, arg2: ::core::ffi::c_uint) -> *mut ::core::ffi::c_void; // msvcrt-sys/src/bindgen_i386.rs // gen:d3193c100ce5
    pub fn free(p: *mut c_void); // activeds-rust/src/prelude.rs // gen:0ad441c3c230
    pub fn malloc(size: usize) -> *mut c_void; // activeds-rust/src/prelude.rs // gen:86a212c6fd14
    pub fn realloc(p: *mut c_void, size: usize) -> *mut c_void; // activeds-rust/src/prelude.rs // gen:ce18447a16eb
    pub fn wine_dbg_sprintf(format: *const ::core::ffi::c_char, ...) -> *const ::core::ffi::c_char; // winegdi-rust/src/types_i386.rs // gen:64f2d13938b7
    pub static GUID_NULL: IID; // evr-rust/src/types_amd64.rs // gen:baf72c332eee
    pub static IID_IStream: GUID; // aclui-rust/src/types_amd64.rs // gen:fa5c22881679
}
extern "system" {
    pub fn CLSIDFromString(arg1: LPCOLESTR, arg2: LPCLSID) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:027bd053c436
    pub fn CoCreateInstance( rclsid: *const CLSID, pUnkOuter: LPUNKNOWN, dwClsContext: DWORD, iid: *const IID, ppv: *mut LPVOID, ) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:37c979b076a1
    pub fn CreateStreamOnHGlobal( hGlobal: HGLOBAL, fDeleteOnRelease: BOOL, ppstm: *mut LPSTREAM, ) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:d826b33f324f
    pub fn FileTimeToSystemTime(arg1: *const FILETIME, arg2: LPSYSTEMTIME) -> BOOL; // aclui-rust/src/types_i386.rs // gen:ad07598c9e6d
    pub fn GetForegroundWindow() -> HWND; // aclui-rust/src/types_i386.rs // gen:e7b5ca97e8ff
    pub fn MultiByteToWideChar( arg1: UINT, arg2: DWORD, arg3: LPCSTR, arg4: ::core::ffi::c_int, arg5: LPWSTR, arg6: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:364345b52ec2
    pub fn QueryPerformanceCounter(arg1: PLARGE_INTEGER) -> BOOL; // aclui-rust/src/types_i386.rs // gen:e1a525d90389
    pub fn QueryPerformanceFrequency(arg1: PLARGE_INTEGER) -> BOOL; // aclui-rust/src/types_i386.rs // gen:9475484b8364
    pub fn RegOpenKeyExA( arg1: HKEY, arg2: LPCSTR, arg3: DWORD, arg4: REGSAM, arg5: PHKEY, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:e57575460c08
    pub fn RegQueryValueExA( hKey: HKEY, lpValueName: LPCSTR, lpReserved: LPDWORD, lpType: LPDWORD, lpData: LPBYTE, lpcbData: LPDWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:6bcb7f4421b5
    pub fn lstrcatW(lpString1: LPWSTR, lpString2: LPCWSTR) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:09f7e4d3dd9f
    pub fn lstrcpyW(lpString1: LPWSTR, lpString2: LPCWSTR) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:eea6eb419b40
    pub fn lstrcpynW(arg1: LPWSTR, arg2: LPCWSTR, arg3: ::core::ffi::c_int) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:0abd4a9770ae
    pub fn midiInGetDevCapsW(uDeviceID: UINT_PTR, pmic: LPMIDIINCAPSW, cbmic: UINT) -> MMRESULT; // dsound-rust/src/types_i386.rs // gen:c3052a0eee5f
    pub fn midiInGetNumDevs() -> UINT; // dsound-rust/src/types_i386.rs // gen:b3d8f6b48f86
    pub fn midiOutGetDevCapsW(uDeviceID: UINT_PTR, pmoc: LPMIDIOUTCAPSW, cbmoc: UINT) -> MMRESULT; // dsound-rust/src/types_i386.rs // gen:8b3e34bc618d
    pub fn midiOutGetNumDevs() -> UINT; // dsound-rust/src/types_i386.rs // gen:1f78786dd7c1
}
// ==== end port resolve ====

// ==== port resolve: cross-TU definitions (generated) ====
pub use crate::dmusic::dmobject::debugstr_chunk;
pub use crate::dmusic::dmobject::debugstr_dmguid;
pub use crate::dmusic::dmobject::dmobj_IDirectMusicObject_AddRef;
pub use crate::dmusic::dmobject::dmobj_IDirectMusicObject_GetDescriptor;
pub use crate::dmusic::dmobject::dmobj_IDirectMusicObject_QueryInterface;
pub use crate::dmusic::dmobject::dmobj_IDirectMusicObject_Release;
pub use crate::dmusic::dmobject::dmobj_IDirectMusicObject_SetDescriptor;
pub use crate::dmusic::dmobject::dmobj_IPersistStream_AddRef;
pub use crate::dmusic::dmobject::dmobj_IPersistStream_QueryInterface;
pub use crate::dmusic::dmobject::dmobj_IPersistStream_Release;
pub use crate::dmusic::dmobject::dmobj_parsedescriptor;
pub use crate::dmusic::dmobject::dmobj_parsereference;
pub use crate::dmusic::dmobject::dmobject_init;
pub use crate::dmusic::dmobject::dump_DMUS_OBJECTDESC;
pub use crate::dmusic::dmobject::stream_chunk_get_data;
pub use crate::dmusic::dmobject::stream_get_chunk;
pub use crate::dmusic::dmobject::stream_get_object;
pub use crate::dmusic::dmobject::stream_next_chunk;
pub use crate::dmusic::dmobject::stream_read;
pub use crate::dmusic::dmobject::stream_skip_chunk;
pub use crate::dmusic::dmobject::unimpl_IPersistStream_GetClassID;
pub use crate::dmusic::dmobject::unimpl_IPersistStream_GetSizeMax;
pub use crate::dmusic::dmobject::unimpl_IPersistStream_IsDirty;
pub use crate::dmusic::dmobject::unimpl_IPersistStream_Save;
pub use crate::dmusic::wave::wave_create_from_chunk;
pub use crate::dmusic::wave::wave_create_from_soundfont;
pub use crate::dmusic::wave::wave_download_to_port;
// ==== end cross-TU definitions ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, RtlUnicodeStringPrintf, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbLengthW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfExW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};
pub use conutils_h::{AnsiText, Binary, CON_STREAM, CON_STREAM_MODE, CON_WRITE_FUNC, ConInitStdStreams, ConInitStdStreamsAndMode, ConMsgPrintf, ConMsgPuts, ConPrintf, ConPrintfV, ConPuts, ConResMsgPrintf, ConResMsgPrintfEx, ConResPrintf, ConResPrintfEx, ConResPrintfV, ConResPuts, ConResPutsEx, ConSetThreadUILanguage, ConStdStreamsSetCacheCodePage, ConStreamGetOSHandle, ConStreamInit, ConStreamInitEx, ConStreamSetCacheCodePage, ConStreamSetMode, ConStreamSetOSHandle, ConStreamWrite, ConWrite, INVALID_CP, K32LoadStringW, PCON_STREAM, StdErr, StdIn, StdOut, UTF16Text, UTF8Text, WideText, csStdErr, csStdIn, csStdOut};
pub use winelist_rust::{list_add_after, list_add_before, list_add_head, list_add_tail, list_count, list_empty, list_head, list_init, list_move_head, list_move_tail, list_next, list_prev, list_remove, list_tail};

// ==== port facts: constants evaluated by clang from the C headers (generated -- `rustconv port resolve`) ====
pub const DMUS_FOURCC_BAND_FORM: DWORD = 0x44424D44; // clang, band.c
pub const DMUS_FOURCC_CATEGORY_CHUNK: DWORD = 0x67746163; // clang, dmobject.c
pub const DMUS_FOURCC_DATE_CHUNK: DWORD = 0x65746164; // clang, dmobject.c
pub const DMUS_FOURCC_FILE_CHUNK: DWORD = 0x656C6966; // clang, dmobject.c
pub const DMUS_FOURCC_GUID_CHUNK: DWORD = 0x64697567; // clang, band.c
pub const DMUS_FOURCC_INFO_LIST: DWORD = 0x4F464E49; // clang, collection.c
pub const DMUS_FOURCC_INSTRUMENTS_LIST: DWORD = 0x6C69626C; // clang, band.c
pub const DMUS_FOURCC_INSTRUMENT_CHUNK: DWORD = 0x736E6962; // clang, band.c
pub const DMUS_FOURCC_INSTRUMENT_LIST: DWORD = 0x6E69626C; // clang, band.c
pub const DMUS_FOURCC_NAME_CHUNK: DWORD = 0x656D616E; // clang, dmobject.c
pub const DMUS_FOURCC_REF_CHUNK: DWORD = 0x68666572; // clang, dmobject.c
pub const DMUS_FOURCC_UNAM_CHUNK: DWORD = 0x4D414E55; // clang, dmobject.c
pub const DMUS_FOURCC_UNFO_LIST: DWORD = 0x4F464E55; // clang, band.c
pub const DMUS_FOURCC_VERSION_CHUNK: DWORD = 0x73726576; // clang, band.c
pub const FOURCC_ART1: DWORD = 0x31747261; // clang, instrument.c
pub const FOURCC_COLH: DWORD = 0x686C6F63; // clang, collection.c
pub const FOURCC_DLID: DWORD = 0x64696C64; // clang, collection.c
pub const FOURCC_DLS: DWORD = 0x20534C44; // clang, collection.c
pub const FOURCC_INS: DWORD = 0x20736E69; // clang, collection.c
pub const FOURCC_INSH: DWORD = 0x68736E69; // clang, instrument.c
pub const FOURCC_LART: DWORD = 0x7472616C; // clang, instrument.c
pub const FOURCC_LINS: DWORD = 0x736E696C; // clang, collection.c
pub const FOURCC_LIST: DWORD = 0x5453494C; // clang, band.c
pub const FOURCC_LRGN: DWORD = 0x6E67726C; // clang, instrument.c
pub const FOURCC_PTBL: DWORD = 0x6C627470; // clang, collection.c
pub const FOURCC_RGN: DWORD = 0x206E6772; // clang, instrument.c
pub const FOURCC_RGNH: DWORD = 0x686E6772; // clang, instrument.c
pub const FOURCC_VERS: DWORD = 0x73726576; // clang, collection.c
pub const FOURCC_WLNK: DWORD = 0x6B6E6C77; // clang, instrument.c
pub const FOURCC_WSMP: DWORD = 0x706D7377; // clang, instrument.c
pub const FOURCC_WVPL: DWORD = 0x6C707677; // clang, collection.c
// ==== end port facts ====

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// collection: c2rust, collection.c
#[derive(Copy, Clone)]
#[repr(C)]
pub struct collection {
    pub IDirectMusicCollection_iface: IDirectMusicCollection,
    pub dmobj: dmobject,
    pub internal_ref: LONG,
    pub ref_: LONG,
    pub header: DLSHEADER,
    pub pool: *mut pool,
    pub instruments: list,
    pub waves: list,
}
// ==== end port local types ====

// ==== port externs: C functions declared outside the island -- c2rust signature, clang calling convention (generated -- `rustconv port resolve`) ====
extern "C" {
    pub fn __wine_dbg_get_channel_flags(channel: *mut __wine_debug_channel) -> ::core::ffi::c_uchar; // band.c
    pub fn _snprintf(
        _Dest: *mut ::core::ffi::c_char,
        _Count: size_t,
        _Format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int; // dmusic_main.c
    pub fn ros_dbg_log(
        cls: __wine_debug_class,
        ch: *mut __wine_debug_channel,
        file: *const ::core::ffi::c_char,
        func: *const ::core::ffi::c_char,
        line: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int; // band.c
    pub fn strlen(_Str: *const ::core::ffi::c_char) -> size_t; // instrument.c
}
extern "system" {
    pub fn DirectSoundCreate8(
        lpGUID: LPCGUID,
        ppDS8: *mut LPDIRECTSOUND8,
        pUnkOuter: LPUNKNOWN,
    ) -> HRESULT; // dmusic.c
}
pub use crate::types::GUID_StandardMIDIFile as GUID_IgnoreBankSelectForGM; // sdk alias
pub use crate::prelude::_snprintf as snprintf; // sdk alias
// ==== end port externs ====

// ==== port resolve: wine debug channels (generated) ====
pub type __wine_debug_class = ::core::ffi::c_int; // enum, wine/debug.h
#[repr(C)]
pub struct __wine_debug_channel { // wine/debug.h
    pub flags: ::core::ffi::c_uchar,
    pub name: [::core::ffi::c_char; 15],
}
pub static mut __wine_dbch_dmband: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x64\x6d\x62\x61\x6e\x64\x00\x00\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch_dmusic: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x64\x6d\x75\x73\x69\x63\x00\x00\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch_dmfile: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x64\x6d\x66\x69\x6c\x65\x00\x00\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch___default: *mut __wine_debug_channel =
    unsafe { &raw mut __wine_dbch_dmband };
// ==== end wine debug channels ====

// ==== port macros: SDK header macros, lowered from the preprocessor's own expansion (generated -- re-run `rustconv port macros`) ====
#[macro_export] macro_rules! DMUS_EVENT_SIZE { ($p0:expr $(,)?) => { (::win32macros_rust::c_arith::c_and((::win32macros_rust::c_arith::c_add((::win32macros_rust::c_arith::c_add(core::mem::size_of::<DMUS_EVENTHEADER>(), $p0)), 7i32)), (!7i32))) }; } // gen:8e6d6f22876d
#[macro_export] macro_rules! IDirectMusicLoader_GetObject { ($p0:expr, $p1:expr, $p2:expr, $p3:expr $(,)?) => { ((*(*$p0).lpVtbl)._GetObject).unwrap_unchecked()((($p0) as _), (($p1) as _), (($p2) as _), (($p3) as _)) }; } // gen:dc4a5b1fea1a
#[macro_export] macro_rules! IsEqualCLSID { ($p0:expr, $p1:expr $(,)?) => { (((memcmp((($p0) as _), (($p1) as _), ((core::mem::size_of::<GUID>()) as _))) as isize == 0) as c_int) }; } // gen:f2d273a54bca
#[macro_export] macro_rules! IsEqualIID { ($p0:expr, $p1:expr $(,)?) => { (((memcmp((($p0) as _), (($p1) as _), ((core::mem::size_of::<GUID>()) as _))) as isize == 0) as c_int) }; } // gen:aa85287a8771
#[macro_export] macro_rules! min { ($p0:expr, $p1:expr $(,)?) => { (if ((($p0 < $p1) as c_int)) as isize != 0 { $p0 } else { $p1 }) }; } // gen:fb1d8a90940a
#[macro_export] macro_rules! mmioFOURCC { ($p0:expr, $p1:expr, $p2:expr, $p3:expr $(,)?) => { ((((((($p0) as BYTE)) as DWORD) | ((((($p1) as BYTE)) as DWORD) << 8)) | ((((($p2) as BYTE)) as DWORD) << 16)) | ((((($p3) as BYTE)) as DWORD) << 24)) }; } // gen:1c4ece2a2146
pub const CLASS_E_CLASSNOTAVAILABLE: HRESULT = ((0x80040111u32) as HRESULT); // gen:1197fd83f980
pub const CLASS_E_NOAGGREGATION: HRESULT = ((0x80040110u32) as HRESULT); // gen:01676cfea511
pub const DMUS_E_ALREADY_DOWNLOADED: HRESULT = (((((((1) as c_uint) << 31) | (((2168) as c_uint) << 16)) | (((0x1000 + 0x0121)) as c_uint))) as HRESULT); // gen:78ba84a8c2b6
pub const DMUS_E_BUFFER_EMPTY: HRESULT = (((((((1) as c_uint) << 31) | (((2168) as c_uint) << 16)) | (((0x1000 + 0x0135)) as c_uint))) as HRESULT); // gen:44c97278511e
pub const DMUS_E_BUFFER_FULL: HRESULT = (((((((1) as c_uint) << 31) | (((2168) as c_uint) << 16)) | (((0x1000 + 0x0136)) as c_uint))) as HRESULT); // gen:af76d0a18263
pub const DMUS_E_CHUNKNOTFOUND: HRESULT = (((((((1) as c_uint) << 31) | (((2168) as c_uint) << 16)) | (((0x1000 + 0x0117)) as c_uint))) as HRESULT); // gen:2f3e3ad98ded
pub const DMUS_E_DSOUND_ALREADY_SET: HRESULT = (((((((1) as c_uint) << 31) | (((2168) as c_uint) << 16)) | (((0x1000 + 0x013E)) as c_uint))) as HRESULT); // gen:9a6afbac7fe3
pub const DMUS_E_DSOUND_NOT_SET: HRESULT = (((((((1) as c_uint) << 31) | (((2168) as c_uint) << 16)) | (((0x1000 + 0x0139)) as c_uint))) as HRESULT); // gen:de0c00ee4b4d
pub const DMUS_E_INVALIDPATCH: HRESULT = (((((((1) as c_uint) << 31) | (((2168) as c_uint) << 16)) | (((0x1000 + 0x0114)) as c_uint))) as HRESULT); // gen:e7cb815fe548
pub const DMUS_E_INVALID_BAND: HRESULT = (((((((1) as c_uint) << 31) | (((2168) as c_uint) << 16)) | (((0x1000 + 0x0152)) as c_uint))) as HRESULT); // gen:fa2bc0a69acb
pub const DMUS_E_INVALID_DOWNLOADID: HRESULT = (((((((1) as c_uint) << 31) | (((2168) as c_uint) << 16)) | (((0x1000 + 0x0119)) as c_uint))) as HRESULT); // gen:1bb301e5f578
pub const DMUS_E_INVALID_EVENT: HRESULT = (((((((1) as c_uint) << 31) | (((2168) as c_uint) << 16)) | (((0x1000 + 0x013F)) as c_uint))) as HRESULT); // gen:36421a42935b
pub const DMUS_E_NOTADLSCOL: HRESULT = (((((((1) as c_uint) << 31) | (((2168) as c_uint) << 16)) | (((0x1000 + 0x0108)) as c_uint))) as HRESULT); // gen:e2a12ac24821
pub const DMUS_E_NOT_DOWNLOADED_TO_PORT: HRESULT = (((((((1) as c_uint) << 31) | (((2168) as c_uint) << 16)) | (((0x1000 + 0x0120)) as c_uint))) as HRESULT); // gen:8e544ca69fa8
pub const DMUS_E_UNSUPPORTED_STREAM: HRESULT = (((((((1) as c_uint) << 31) | (((2168) as c_uint) << 16)) | (((0x1000 + 0x0150)) as c_uint))) as HRESULT); // gen:5be5be72b906
pub const E_FAIL: HRESULT = ((0x80004005u32) as HRESULT); // gen:1275c1cb9e8d
pub const E_INVALIDARG: HRESULT = ((0x80070057u32) as HRESULT); // gen:cd8a52171603
pub const E_NOINTERFACE: HRESULT = ((0x80004002u32) as HRESULT); // gen:80daa5b2ffa6
pub const E_NOTIMPL: HRESULT = ((0x80004001u32) as HRESULT); // gen:cbf314acc21c
pub const E_OUTOFMEMORY: HRESULT = ((0x8007000Eu32) as HRESULT); // gen:98bee37aa995
pub const E_POINTER: HRESULT = ((0x80004003u32) as HRESULT); // gen:f72eeacc5d42
pub const HKEY_LOCAL_MACHINE: HKEY = ((((((0x80000002u32) as LONG)) as LONG_PTR)) as HKEY); // gen:6463b26ca00d
#[inline] // gen:dc9a16403a7a
pub unsafe fn IClassFactory_AddRef(This: *mut IClassFactory) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:b0880d9e8d88
pub unsafe fn IDirectMusic8_AddRef(This: *mut IDirectMusic8) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:2f810c0a3687
pub unsafe fn IDirectMusic8_GetDefaultPort(This: *mut IDirectMusic8, pguidPort: LPGUID) -> HRESULT { ((*(*This).lpVtbl).GetDefaultPort.unwrap_unchecked())(This, pguidPort) } // widl C wrapper
#[inline] // gen:c654deb68504
pub unsafe fn IDirectMusicBand_AddRef(This: *mut IDirectMusicBand) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:a5bbdf4dad45
pub unsafe fn IDirectMusicBand_QueryInterface(This: *mut IDirectMusicBand, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:e69d494e5131
pub unsafe fn IDirectMusicBand_Release(This: *mut IDirectMusicBand) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:4747056dbbeb
pub unsafe fn IDirectMusicBuffer_AddRef(This: *mut IDirectMusicBuffer) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:8778dc9a3e60
pub unsafe fn IDirectMusicBuffer_GetRawBufferPtr(This: *mut IDirectMusicBuffer, ppData: *mut LPBYTE) -> HRESULT { ((*(*This).lpVtbl).GetRawBufferPtr.unwrap_unchecked())(This, ppData) } // widl C wrapper
#[inline] // gen:25319e0ebb36
pub unsafe fn IDirectMusicBuffer_GetStartTime(This: *mut IDirectMusicBuffer, prt: LPREFERENCE_TIME) -> HRESULT { ((*(*This).lpVtbl).GetStartTime.unwrap_unchecked())(This, prt) } // widl C wrapper
#[inline] // gen:4ae8e444003f
pub unsafe fn IDirectMusicBuffer_GetUsedBytes(This: *mut IDirectMusicBuffer, pcb: LPDWORD) -> HRESULT { ((*(*This).lpVtbl).GetUsedBytes.unwrap_unchecked())(This, pcb) } // widl C wrapper
#[inline] // gen:b60614bfcd6a
pub unsafe fn IDirectMusicCollection_AddRef(This: *mut IDirectMusicCollection) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:dc5adff86d60
pub unsafe fn IDirectMusicCollection_GetInstrument(This: *mut IDirectMusicCollection, dwPatch: DWORD, ppInstrument: *mut *mut IDirectMusicInstrument) -> HRESULT { ((*(*This).lpVtbl).GetInstrument.unwrap_unchecked())(This, dwPatch, ppInstrument) } // widl C wrapper
#[inline] // gen:208485b77114
pub unsafe fn IDirectMusicCollection_Release(This: *mut IDirectMusicCollection) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:6a5793e66682
pub unsafe fn IDirectMusicDownload_AddRef(This: *mut IDirectMusicDownload) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:44d38fbca75a
pub unsafe fn IDirectMusicDownload_GetBuffer(This: *mut IDirectMusicDownload, ppvBuffer: *mut *mut ::core::ffi::c_void, pdwSize: *mut DWORD) -> HRESULT { ((*(*This).lpVtbl).GetBuffer.unwrap_unchecked())(This, ppvBuffer, pdwSize) } // widl C wrapper
#[inline] // gen:6ed0816ecf7f
pub unsafe fn IDirectMusicDownload_Release(This: *mut IDirectMusicDownload) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:471c174d1a07
pub unsafe fn IDirectMusicDownloadedInstrument_AddRef(This: *mut IDirectMusicDownloadedInstrument) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:37ac234189c9
pub unsafe fn IDirectMusicDownloadedInstrument_Release(This: *mut IDirectMusicDownloadedInstrument) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:1e2fe438bfa8
pub unsafe fn IDirectMusicGetLoader_GetLoader(This: *mut IDirectMusicGetLoader, ppLoader: *mut *mut IDirectMusicLoader) -> HRESULT { ((*(*This).lpVtbl).GetLoader.unwrap_unchecked())(This, ppLoader) } // widl C wrapper
#[inline] // gen:7d93608b8951
pub unsafe fn IDirectMusicGetLoader_Release(This: *mut IDirectMusicGetLoader) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:6795b868e947
pub unsafe fn IDirectMusicGraph_StampPMsg(This: *mut IDirectMusicGraph, pPMSG: *mut DMUS_PMSG) -> HRESULT { ((*(*This).lpVtbl).StampPMsg.unwrap_unchecked())(This, pPMSG) } // widl C wrapper
#[inline] // gen:ba3bb164c691
pub unsafe fn IDirectMusicInstrument_AddRef(This: *mut IDirectMusicInstrument) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:2981f699b751
pub unsafe fn IDirectMusicInstrument_GetPatch(This: *mut IDirectMusicInstrument, pdwPatch: *mut DWORD) -> HRESULT { ((*(*This).lpVtbl).GetPatch.unwrap_unchecked())(This, pdwPatch) } // widl C wrapper
#[inline] // gen:c18a6b044101
pub unsafe fn IDirectMusicInstrument_Release(This: *mut IDirectMusicInstrument) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:fcefccebbbcb
pub unsafe fn IDirectMusicLoader_Release(This: *mut IDirectMusicLoader) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:a0623c41ffa1
pub unsafe fn IDirectMusicObject_AddRef(This: *mut IDirectMusicObject) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:648f962861da
pub unsafe fn IDirectMusicObject_QueryInterface(This: *mut IDirectMusicObject, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:a9cbf55e5d46
pub unsafe fn IDirectMusicObject_Release(This: *mut IDirectMusicObject) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:5b9da92d4bb3
pub unsafe fn IDirectMusicPerformance_AllocPMsg(This: *mut IDirectMusicPerformance, cb: ULONG, ppPMSG: *mut *mut DMUS_PMSG) -> HRESULT { ((*(*This).lpVtbl).AllocPMsg.unwrap_unchecked())(This, cb, ppPMSG) } // widl C wrapper
#[inline] // gen:8ddf114d275a
pub unsafe fn IDirectMusicPerformance_DownloadInstrument(This: *mut IDirectMusicPerformance, pInst: *mut IDirectMusicInstrument, dwPChannel: DWORD, ppDownInst: *mut *mut IDirectMusicDownloadedInstrument, pNoteRanges: *mut DMUS_NOTERANGE, dwNumNoteRanges: DWORD, ppPort: *mut *mut IDirectMusicPort, pdwGroup: *mut DWORD, pdwMChannel: *mut DWORD) -> HRESULT { ((*(*This).lpVtbl).DownloadInstrument.unwrap_unchecked())(This, pInst, dwPChannel, ppDownInst, pNoteRanges, dwNumNoteRanges, ppPort, pdwGroup, pdwMChannel) } // widl C wrapper
#[inline] // gen:06adc8c2b9c8
pub unsafe fn IDirectMusicPerformance_FreePMsg(This: *mut IDirectMusicPerformance, pPMSG: *mut DMUS_PMSG) -> HRESULT { ((*(*This).lpVtbl).FreePMsg.unwrap_unchecked())(This, pPMSG) } // widl C wrapper
#[inline] // gen:333956977c37
pub unsafe fn IDirectMusicPerformance_SendPMsg(This: *mut IDirectMusicPerformance, pPMSG: *mut DMUS_PMSG) -> HRESULT { ((*(*This).lpVtbl).SendPMsg.unwrap_unchecked())(This, pPMSG) } // widl C wrapper
#[inline] // gen:222becffc11a
pub unsafe fn IDirectMusicPortDownload_AllocateBuffer(This: *mut IDirectMusicPortDownload, dwSize: DWORD, ppIDMDownload: *mut *mut IDirectMusicDownload) -> HRESULT { ((*(*This).lpVtbl).AllocateBuffer.unwrap_unchecked())(This, dwSize, ppIDMDownload) } // widl C wrapper
#[inline] // gen:4654c4b265f8
pub unsafe fn IDirectMusicPortDownload_Download(This: *mut IDirectMusicPortDownload, pIDMDownload: *mut IDirectMusicDownload) -> HRESULT { ((*(*This).lpVtbl).Download.unwrap_unchecked())(This, pIDMDownload) } // widl C wrapper
#[inline] // gen:416e578b284d
pub unsafe fn IDirectMusicPortDownload_GetBuffer(This: *mut IDirectMusicPortDownload, dwDLId: DWORD, ppIDMDownload: *mut *mut IDirectMusicDownload) -> HRESULT { ((*(*This).lpVtbl).GetBuffer.unwrap_unchecked())(This, dwDLId, ppIDMDownload) } // widl C wrapper
#[inline] // gen:42e655474cd4
pub unsafe fn IDirectMusicPortDownload_GetDLId(This: *mut IDirectMusicPortDownload, pdwStartDLId: *mut DWORD, dwCount: DWORD) -> HRESULT { ((*(*This).lpVtbl).GetDLId.unwrap_unchecked())(This, pdwStartDLId, dwCount) } // widl C wrapper
#[inline] // gen:daf70f662b0a
pub unsafe fn IDirectMusicPortDownload_Unload(This: *mut IDirectMusicPortDownload, pIDMDownload: *mut IDirectMusicDownload) -> HRESULT { ((*(*This).lpVtbl).Unload.unwrap_unchecked())(This, pIDMDownload) } // widl C wrapper
#[inline] // gen:ba5375d6bfb0
pub unsafe fn IDirectMusicPort_Activate(This: *mut IDirectMusicPort, fActive: BOOL) -> HRESULT { ((*(*This).lpVtbl).Activate.unwrap_unchecked())(This, fActive) } // widl C wrapper
#[inline] // gen:9fa6c53d1a59
pub unsafe fn IDirectMusicPort_AddRef(This: *mut IDirectMusicPort) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:a00930a1df5a
pub unsafe fn IDirectMusicPort_QueryInterface(This: *mut IDirectMusicPort, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:4235305623bf
pub unsafe fn IDirectMusicPort_Release(This: *mut IDirectMusicPort) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:c1b7ad9978c0
pub unsafe fn IDirectMusicPort_SetDirectSound(This: *mut IDirectMusicPort, pDirectSound: LPDIRECTSOUND, pDirectSoundBuffer: LPDIRECTSOUNDBUFFER) -> HRESULT { ((*(*This).lpVtbl).SetDirectSound.unwrap_unchecked())(This, pDirectSound, pDirectSoundBuffer) } // widl C wrapper
#[inline] // gen:6e70fde4ba2c
pub unsafe fn IDirectMusicPort_UnloadInstrument(This: *mut IDirectMusicPort, pDownloadedInstrument: *mut IDirectMusicDownloadedInstrument) -> HRESULT { ((*(*This).lpVtbl).UnloadInstrument.unwrap_unchecked())(This, pDownloadedInstrument) } // widl C wrapper
#[inline] // gen:b21e0e174ee6
pub unsafe fn IDirectMusicSegment_SetParam(This: *mut IDirectMusicSegment, rguidType: *const GUID, dwGroupBits: DWORD, dwIndex: DWORD, mtTime: MUSIC_TIME, pParam: *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).SetParam.unwrap_unchecked())(This, rguidType, dwGroupBits, dwIndex, mtTime, pParam) } // widl C wrapper
#[inline] // gen:65829725cfcd
pub unsafe fn IDirectMusicSynth8_GetLatencyClock(This: *mut IDirectMusicSynth8, ppClock: *mut *mut IReferenceClock) -> HRESULT { ((*(*This).lpVtbl).GetLatencyClock.unwrap_unchecked())(This, ppClock) } // widl C wrapper
#[inline] // gen:7127ef47af32
pub unsafe fn IDirectMusicSynth8_GetPortCaps(This: *mut IDirectMusicSynth8, pCaps: LPDMUS_PORTCAPS) -> HRESULT { ((*(*This).lpVtbl).GetPortCaps.unwrap_unchecked())(This, pCaps) } // widl C wrapper
#[inline] // gen:794ae38effd0
pub unsafe fn IDirectMusicSynth8_Release(This: *mut IDirectMusicSynth8) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:716f23403031
pub unsafe fn IDirectMusicSynthSink_GetDesiredBufferSize(This: *mut IDirectMusicSynthSink, pdwBufferSizeInSamples: LPDWORD) -> HRESULT { ((*(*This).lpVtbl).GetDesiredBufferSize.unwrap_unchecked())(This, pdwBufferSizeInSamples) } // widl C wrapper
#[inline] // gen:d7b9c9ff3c96
pub unsafe fn IDirectMusicSynthSink_Release(This: *mut IDirectMusicSynthSink) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:8c35442608de
pub unsafe fn IDirectMusicSynthSink_SetDirectSound(This: *mut IDirectMusicSynthSink, pDirectSound: LPDIRECTSOUND, pDirectSoundBuffer: LPDIRECTSOUNDBUFFER) -> HRESULT { ((*(*This).lpVtbl).SetDirectSound.unwrap_unchecked())(This, pDirectSound, pDirectSoundBuffer) } // widl C wrapper
#[inline] // gen:a2034d1a9ea8
pub unsafe fn IDirectMusicSynthSink_SetMasterClock(This: *mut IDirectMusicSynthSink, pClock: *mut IReferenceClock) -> HRESULT { ((*(*This).lpVtbl).SetMasterClock.unwrap_unchecked())(This, pClock) } // widl C wrapper
#[inline] // gen:c4eb1541c9eb
pub unsafe fn IDirectMusicSynth_Activate(This: *mut IDirectMusicSynth, fEnable: BOOL) -> HRESULT { ((*(*This).lpVtbl).Activate.unwrap_unchecked())(This, fEnable) } // widl C wrapper
#[inline] // gen:3891faadf133
pub unsafe fn IDirectMusicSynth_Close(This: *mut IDirectMusicSynth) -> HRESULT { ((*(*This).lpVtbl).Close.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:99f2ecb850ce
pub unsafe fn IDirectMusicSynth_Download(This: *mut IDirectMusicSynth, phDownload: LPHANDLE, pvData: LPVOID, pbFree: LPBOOL) -> HRESULT { ((*(*This).lpVtbl).Download.unwrap_unchecked())(This, phDownload, pvData, pbFree) } // widl C wrapper
#[inline] // gen:a9d0587ea05b
pub unsafe fn IDirectMusicSynth_GetFormat(This: *mut IDirectMusicSynth, pWaveFormatEx: LPWAVEFORMATEX, pdwWaveFormatExSiz: LPDWORD) -> HRESULT { ((*(*This).lpVtbl).GetFormat.unwrap_unchecked())(This, pWaveFormatEx, pdwWaveFormatExSiz) } // widl C wrapper
#[inline] // gen:af082d341f5d
pub unsafe fn IDirectMusicSynth_GetPortCaps(This: *mut IDirectMusicSynth, pCaps: LPDMUS_PORTCAPS) -> HRESULT { ((*(*This).lpVtbl).GetPortCaps.unwrap_unchecked())(This, pCaps) } // widl C wrapper
#[inline] // gen:2c70ae3896f2
pub unsafe fn IDirectMusicSynth_Open(This: *mut IDirectMusicSynth, pPortParams: LPDMUS_PORTPARAMS) -> HRESULT { ((*(*This).lpVtbl).Open.unwrap_unchecked())(This, pPortParams) } // widl C wrapper
#[inline] // gen:a8cc8b199d5b
pub unsafe fn IDirectMusicSynth_PlayBuffer(This: *mut IDirectMusicSynth, rt: REFERENCE_TIME, pbBuffer: LPBYTE, cbBuffer: DWORD) -> HRESULT { ((*(*This).lpVtbl).PlayBuffer.unwrap_unchecked())(This, rt, pbBuffer, cbBuffer) } // widl C wrapper
#[inline] // gen:c6b8cd76ba1a
pub unsafe fn IDirectMusicSynth_Release(This: *mut IDirectMusicSynth) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:8cb8f4ce694b
pub unsafe fn IDirectMusicSynth_SetMasterClock(This: *mut IDirectMusicSynth, pClock: *mut IReferenceClock) -> HRESULT { ((*(*This).lpVtbl).SetMasterClock.unwrap_unchecked())(This, pClock) } // widl C wrapper
#[inline] // gen:e44baf81ace0
pub unsafe fn IDirectMusicSynth_SetSynthSink(This: *mut IDirectMusicSynth, pSynthSink: *mut IDirectMusicSynthSink) -> HRESULT { ((*(*This).lpVtbl).SetSynthSink.unwrap_unchecked())(This, pSynthSink) } // widl C wrapper
#[inline] // gen:f87b55daadb4
pub unsafe fn IDirectMusicSynth_Unload(This: *mut IDirectMusicSynth, hDownload: HANDLE, lpFreeHandle: ::core::option::Option< unsafe extern "system" fn(arg1: HANDLE, arg2: HANDLE) -> HRESULT, >, hUserData: HANDLE) -> HRESULT { ((*(*This).lpVtbl).Unload.unwrap_unchecked())(This, hDownload, lpFreeHandle, hUserData) } // widl C wrapper
#[inline] // gen:8b8bcb04f5f3
pub unsafe fn IDirectSoundBuffer_AddRef(This: *mut IDirectSoundBuffer) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:d492103fccac
pub unsafe fn IDirectSoundBuffer_Lock(This: *mut IDirectSoundBuffer, dwOffset: DWORD, dwBytes: DWORD, ppvAudioPtr1: *mut LPVOID, pdwAudioBytes1: LPDWORD, ppvAudioPtr2: *mut LPVOID, pdwAudioBytes2: LPDWORD, dwFlags: DWORD) -> HRESULT { ((*(*This).lpVtbl).Lock.unwrap_unchecked())(This, dwOffset, dwBytes, ppvAudioPtr1, pdwAudioBytes1, ppvAudioPtr2, pdwAudioBytes2, dwFlags) } // widl C wrapper
#[inline] // gen:4ad4ac66aa8a
pub unsafe fn IDirectSoundBuffer_Release(This: *mut IDirectSoundBuffer) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:90573472ab44
pub unsafe fn IDirectSoundBuffer_Unlock(This: *mut IDirectSoundBuffer, pvAudioPtr1: LPVOID, dwAudioBytes1: DWORD, pvAudioPtr2: LPVOID, dwAudioPtr2: DWORD) -> HRESULT { ((*(*This).lpVtbl).Unlock.unwrap_unchecked())(This, pvAudioPtr1, dwAudioBytes1, pvAudioPtr2, dwAudioPtr2) } // widl C wrapper
#[inline] // gen:993d8287ee5d
pub unsafe fn IDirectSound_AddRef(This: *mut IDirectSound) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:ca4de4faf670
pub unsafe fn IDirectSound_CreateSoundBuffer(This: *mut IDirectSound, lpcDSBufferDesc: LPCDSBUFFERDESC, lplpDirectSoundBuffer: LPLPDIRECTSOUNDBUFFER, pUnkOuter: *mut IUnknown) -> HRESULT { ((*(*This).lpVtbl).CreateSoundBuffer.unwrap_unchecked())(This, lpcDSBufferDesc, lplpDirectSoundBuffer, pUnkOuter) } // widl C wrapper
#[inline] // gen:44a97cdad89d
pub unsafe fn IDirectSound_Release(This: *mut IDirectSound) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:191db124750d
pub unsafe fn IDirectSound_SetCooperativeLevel(This: *mut IDirectSound, hwnd: HWND, dwLevel: DWORD) -> HRESULT { ((*(*This).lpVtbl).SetCooperativeLevel.unwrap_unchecked())(This, hwnd, dwLevel) } // widl C wrapper
#[inline] // gen:73d8cdb9c42d
pub unsafe fn IReferenceClock_AddRef(This: *mut IReferenceClock) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:10d7957abd0b
pub unsafe fn IReferenceClock_Release(This: *mut IReferenceClock) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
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
#[inline] // gen:3226c366765c
pub unsafe fn IStream_Stat(This: *mut IStream, pstatstg: *mut STATSTG, grfStatFlag: DWORD) -> HRESULT { ((*(*This).lpVtbl).Stat.unwrap_unchecked())(This, pstatstg, grfStatFlag) } // widl C wrapper
#[inline] // gen:79f3871c5a05
pub unsafe fn IStream_Write(This: *mut IStream, pv: *const ::core::ffi::c_void, cb: ULONG, pcbWritten: *mut ULONG) -> HRESULT { ((*(*This).lpVtbl).Write.unwrap_unchecked())(This, pv, cb, pcbWritten) } // widl C wrapper
#[inline] // gen:6ad0b58c268c
pub unsafe fn IUnknown_AddRef(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:38acc17a31e7
pub unsafe fn IUnknown_QueryInterface(This: *mut IUnknown, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:aa234a85a98a
pub unsafe fn IUnknown_Release(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
pub const MIDI_MAPPER: UINT = (((-(1 as c_int))) as UINT); // gen:43a998cfb20b
pub type REFIID = *const IID; // gen:c79168ffaea6
pub const S_FALSE: HRESULT = ((1) as HRESULT); // gen:b1b8213e7dac
pub const S_OK: HRESULT = ((0) as HRESULT); // gen:9969a2c48b97
pub use crate::{DMUS_EVENT_SIZE, IDirectMusicLoader_GetObject, IsEqualCLSID, IsEqualIID, min, mmioFOURCC};
// ==== end SDK header macros ====

// ==== port macros: the module's own C macros (generated -- `rustconv port macros`) ====
// dll/directx/wine/dmusic/dmusic_private.h:169: #define FE(x) { x, #x } // gen:ee236d47384a
#[allow(unused_macros)]
macro_rules! FE {
    ($x:expr $(,)?) => {
        ($x, stringify!($x))
    };
}
#[allow(unused_imports)]
pub(crate) use FE;
// dll/directx/wine/dmusic/dmobject.h:33: #define MAKE_IDTYPE(id, type) (((UINT64)type << 32) | (UINT64)id) // gen:50dee550ffba
#[allow(unused_macros)]
macro_rules! MAKE_IDTYPE {
    ($id:expr, $type:expr $(,)?) => {
        (((($type) as u64) << 32) | (($id) as u64))
    };
}
#[allow(unused_imports)]
pub(crate) use MAKE_IDTYPE;
// dll/directx/wine/dmusic/soundfont.h:266: header-inline `debugstr_sf_gen` // gen:a7f681554807
#[allow(dead_code)]
#[inline]
pub unsafe fn debugstr_sf_gen(gen_: *mut sf_gen) -> *const core::ffi::c_char {
    let name = debugstr_sf_generator((*gen_).oper);

    match ((*gen_).oper) as u32 {
        SF_GEN_KEY_RANGE | SF_GEN_VEL_RANGE => wine_dbg_sprintf(
            b"%s: %u-%u\0".as_ptr() as *const core::ffi::c_char,
            name,
            (*gen_).amount.range.low as core::ffi::c_uint,
            (*gen_).amount.range.high as core::ffi::c_uint,
        ),
        _ => wine_dbg_sprintf(b"%s: %u\0".as_ptr() as *const core::ffi::c_char, name, (*gen_).amount.value as core::ffi::c_uint),
    }
}
// dll/directx/wine/dmusic/soundfont.h:122: header-inline `debugstr_sf_generator` // gen:87e0b8756da8
#[allow(dead_code)]
#[inline]
pub unsafe fn debugstr_sf_generator(oper: sf_generator) -> *const core::ffi::c_char {
    let s: &[u8] = match (oper) as u32 {
        SF_GEN_START_ADDRS_OFFSET => b"start_addrs_offset\0",
        SF_GEN_END_ADDRS_OFFSET => b"end_addrs_offset\0",
        SF_GEN_STARTLOOP_ADDRS_OFFSET => b"startloop_addrs_offset\0",
        SF_GEN_ENDLOOP_ADDRS_OFFSET => b"endloop_addrs_offset\0",
        SF_GEN_START_ADDRS_COARSE_OFFSET => b"start_addrs_coarse_offset\0",
        SF_GEN_MOD_LFO_TO_PITCH => b"mod_lfo_to_pitch\0",
        SF_GEN_VIB_LFO_TO_PITCH => b"vib_lfo_to_pitch\0",
        SF_GEN_MOD_ENV_TO_PITCH => b"mod_env_to_pitch\0",
        SF_GEN_INITIAL_FILTER_FC => b"initial_filter_fc\0",
        SF_GEN_INITIAL_FILTER_Q => b"initial_filter_q\0",
        SF_GEN_MOD_LFO_TO_FILTER_FC => b"mod_lfo_to_filter_fc\0",
        SF_GEN_MOD_ENV_TO_FILTER_FC => b"mod_env_to_filter_fc\0",
        SF_GEN_END_ADDRS_COARSE_OFFSET => b"end_addrs_coarse_offset\0",
        SF_GEN_MOD_LFO_TO_VOLUME => b"mod_lfo_to_volume\0",
        SF_GEN_CHORUS_EFFECTS_SEND => b"chorus_effects_send\0",
        SF_GEN_REVERB_EFFECTS_SEND => b"reverb_effects_send\0",
        SF_GEN_PAN => b"pan\0",
        SF_GEN_DELAY_MOD_LFO => b"delay_mod_lfo\0",
        SF_GEN_FREQ_MOD_LFO => b"freq_mod_lfo\0",
        SF_GEN_DELAY_VIB_LFO => b"delay_vib_lfo\0",
        SF_GEN_FREQ_VIB_LFO => b"freq_vib_lfo\0",
        SF_GEN_DELAY_MOD_ENV => b"delay_mod_env\0",
        SF_GEN_ATTACK_MOD_ENV => b"attack_mod_env\0",
        SF_GEN_HOLD_MOD_ENV => b"hold_mod_env\0",
        SF_GEN_DECAY_MOD_ENV => b"decay_mod_env\0",
        SF_GEN_SUSTAIN_MOD_ENV => b"sustain_mod_env\0",
        SF_GEN_RELEASE_MOD_ENV => b"release_mod_env\0",
        SF_GEN_KEYNUM_TO_MOD_ENV_HOLD => b"keynum_to_mod_env_hold\0",
        SF_GEN_KEYNUM_TO_MOD_ENV_DECAY => b"keynum_to_mod_env_decay\0",
        SF_GEN_DELAY_VOL_ENV => b"delay_vol_env\0",
        SF_GEN_ATTACK_VOL_ENV => b"attack_vol_env\0",
        SF_GEN_HOLD_VOL_ENV => b"hold_vol_env\0",
        SF_GEN_DECAY_VOL_ENV => b"decay_vol_env\0",
        SF_GEN_SUSTAIN_VOL_ENV => b"sustain_vol_env\0",
        SF_GEN_RELEASE_VOL_ENV => b"release_vol_env\0",
        SF_GEN_KEYNUM_TO_VOL_ENV_HOLD => b"keynum_to_vol_env_hold\0",
        SF_GEN_KEYNUM_TO_VOL_ENV_DECAY => b"keynum_to_vol_env_decay\0",
        SF_GEN_INSTRUMENT => b"instrument\0",
        SF_GEN_KEY_RANGE => b"key_range\0",
        SF_GEN_VEL_RANGE => b"vel_range\0",
        SF_GEN_STARTLOOP_ADDRS_COARSE_OFFSET => b"startloop_addrs_coarse_offset\0",
        SF_GEN_KEYNUM => b"keynum\0",
        SF_GEN_VELOCITY => b"velocity\0",
        SF_GEN_INITIAL_ATTENUATION => b"initial_attenuation\0",
        SF_GEN_ENDLOOP_ADDRS_COARSE_OFFSET => b"endloop_addrs_coarse_offset\0",
        SF_GEN_COARSE_TUNE => b"coarse_tune\0",
        SF_GEN_FINE_TUNE => b"fine_tune\0",
        SF_GEN_SAMPLE_ID => b"sample_id\0",
        SF_GEN_SAMPLE_MODES => b"sample_modes\0",
        SF_GEN_SCALE_TUNING => b"scale_tuning\0",
        SF_GEN_EXCLUSIVE_CLASS => b"exclusive_class\0",
        SF_GEN_OVERRIDING_ROOT_KEY => b"overriding_root_key\0",
        SF_GEN_END_OPER => b"end_oper\0",
        _ => {
            return wine_dbg_sprintf(
                b"%u\0".as_ptr() as *const core::ffi::c_char,
                oper as core::ffi::c_uint,
            );
        }
    };
    s.as_ptr() as *const core::ffi::c_char
}
// dll/directx/wine/dmusic/dmobject.h:50: header-inline `stream_reset_chunk_data` // gen:0f6bc9c75317
#[allow(dead_code)]
#[inline]
pub unsafe fn stream_reset_chunk_data(
    stream: *mut IStream,
    chunk: *const chunk_entry,
) -> HRESULT {
    let mut offset: LARGE_INTEGER = LARGE_INTEGER {
        QuadPart: ((*chunk).offset.QuadPart
            + ((core::mem::size_of::<FOURCC>() + core::mem::size_of::<DWORD>()) as LONGLONG) as u64) as i64,
    };
    if (*chunk).id == FOURCC_RIFF || (*chunk).id == FOURCC_LIST {
        offset.QuadPart += core::mem::size_of::<FOURCC>() as LONGLONG;
    }

    IStream_Seek(stream, offset, STREAM_SEEK_SET, core::ptr::null_mut())
}
// ==== end port macros ====

// collection.c's file-local `struct pool` (POOLTABLE + flexible POOLCUE array), which a prelude
// struct above points at. dmusic-rust defines it in collection.rs, which is not compiled here;
// this is the same layout, with the C's own assert.
#[repr(C)]
pub struct pool {
    pub table: POOLTABLE,
    pub cues: [POOLCUE; 0],
}
const _: () = assert!(core::mem::size_of::<pool>() == core::mem::offset_of!(pool, cues));
