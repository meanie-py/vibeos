//! dmstyle-rust prelude — the single import surface the translated modules use.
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
pub const DMUS_FOURCC_UNFO_LIST: DWORD = 0x4F464E55; // dmusic-rust/src/prelude.rs // gen:c72635221869
pub const FOURCC_LIST: DWORD = 0x5453494C; // dmusic-rust/src/prelude.rs // gen:7abcb4d671e5
pub const FOURCC_RIFF: DWORD = 0x46464952; // comctl32-rust/src/prelude.rs // gen:e2d033ce2135
pub const STREAM_SEEK_CUR: DWORD = 1; // comctl32-rust/src/prelude.rs // gen:fb3424458022
pub const STREAM_SEEK_SET: DWORD = 0; // comctl32-rust/src/prelude.rs // gen:7efdff3b6280
extern "C" {
    pub fn calloc(_NumOfElements: usize, _SizeOfElements: usize) -> *mut ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:ac9fcfaa03b4
    pub fn debugstr_dmguid(id: *const GUID) -> *const ::core::ffi::c_char; // dmusic-rust/src/dmusic/dmobject.rs // gen:ca4ffb37a431
    pub fn dmobj_parsedescriptor(stream: *mut IStream, riff: *const chunk_entry, desc: *mut DMUS_OBJECTDESC, supported: DWORD) -> HRESULT; // dmusic-rust/src/dmusic/dmobject.rs // gen:75245c21dbc3
    pub fn dmobj_parsereference(stream: *mut IStream, list: *const chunk_entry, dmobj: *mut *mut IDirectMusicObject,) -> HRESULT; // dmusic-rust/src/dmusic/dmobject.rs // gen:d00a4c5aa622
    pub fn dmobject_init(dmobj: *mut dmobject, class: *const GUID, outer_unk: *mut IUnknown); // dmusic-rust/src/dmusic/dmobject.rs // gen:095a9b8634c2
    pub fn dump_DMUS_OBJECTDESC(desc: *mut DMUS_OBJECTDESC); // dmusic-rust/src/dmusic/dmobject.rs // gen:bd2395b2fde9
    pub fn free(_Memory: *mut ::core::ffi::c_void); // tftpd-rust/src/types_i386.rs // gen:129efe726342
    pub fn malloc(_Size: usize) -> *mut ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:0a85876e0f04
    pub fn stream_chunk_get_array(stream: *mut IStream, chunk: *const chunk_entry, array: *mut *mut core::ffi::c_void, count: *mut core::ffi::c_uint, elem_size: DWORD,) -> HRESULT; // dmusic-rust/src/dmusic/dmobject.rs // gen:cdb30a7bc725
    pub fn stream_chunk_get_data(stream: *mut IStream, chunk: *const chunk_entry, data: *mut ::core::ffi::c_void, size: ULONG) -> HRESULT; // dmusic-rust/src/dmusic/dmobject.rs // gen:942775a91de4
    pub fn stream_get_chunk(stream: *mut IStream, chunk: *mut chunk_entry) -> HRESULT; // dmusic-rust/src/dmusic/dmobject.rs // gen:65156978a1d9
    pub fn stream_next_chunk(stream: *mut IStream, chunk: *mut chunk_entry) -> HRESULT; // dmusic-rust/src/dmusic/dmobject.rs // gen:76e1dbaef6ad
    pub fn stream_read(stream: *mut IStream, data: *mut ::core::ffi::c_void, size: ULONG) -> HRESULT; // dmusic-rust/src/dmusic/dmobject.rs // gen:42b55b3e5bae
    pub fn stream_skip_chunk(stream: *mut IStream, chunk: *const chunk_entry) -> HRESULT; // dmusic-rust/src/dmusic/dmobject.rs // gen:cadf3238412d
}
extern "system" {
    pub fn CoCreateInstance( rclsid: *const CLSID, pUnkOuter: LPUNKNOWN, dwClsContext: DWORD, iid: *const IID, ppv: *mut LPVOID, ) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:37c979b076a1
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
    pub fn lstrcpynW(arg1: LPWSTR, arg2: LPCWSTR, arg3: ::core::ffi::c_int) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:0abd4a9770ae
    pub fn unimpl_IPersistStream_GetSizeMax(iface: *mut IPersistStream, size: *mut ULARGE_INTEGER) -> HRESULT; // dmusic-rust/src/dmusic/dmobject.rs // gen:f9b34baff443
    pub fn unimpl_IPersistStream_IsDirty(iface: *mut IPersistStream) -> HRESULT; // dmusic-rust/src/dmusic/dmobject.rs // gen:5a64935f3c1b
    pub fn unimpl_IPersistStream_Save(iface: *mut IPersistStream, stream: *mut IStream, clear_dirty: BOOL) -> HRESULT; // dmusic-rust/src/dmusic/dmobject.rs // gen:6177b023fd45
}
// ==== end port resolve ====

// ==== port resolve: cross-TU definitions (generated) ====
pub use crate::dmstyle::motiftrack::create_dmmotiftrack;
pub use crate::dmstyle::mutetrack::create_dmmutetrack;
pub use crate::dmstyle::style::create_dmstyle;
pub use crate::dmstyle::styletrack::create_dmstyletrack;
pub use crate::dmstyle::dmobject_h::stream_reset_chunk_data;
pub use crate::dmstyle::dmobject_h::stream_reset_chunk_start;
// ==== end cross-TU definitions ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, RtlUnicodeStringPrintf, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbLengthW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfExW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};
pub use conutils_h::{AnsiText, Binary, CON_STREAM, CON_STREAM_MODE, CON_WRITE_FUNC, ConInitStdStreams, ConInitStdStreamsAndMode, ConMsgPrintf, ConMsgPuts, ConPrintf, ConPrintfV, ConPuts, ConResMsgPrintf, ConResMsgPrintfEx, ConResPrintf, ConResPrintfEx, ConResPrintfV, ConResPuts, ConResPutsEx, ConSetThreadUILanguage, ConStdStreamsSetCacheCodePage, ConStreamGetOSHandle, ConStreamInit, ConStreamInitEx, ConStreamSetCacheCodePage, ConStreamSetMode, ConStreamSetOSHandle, ConStreamWrite, ConWrite, INVALID_CP, K32LoadStringW, PCON_STREAM, StdErr, StdIn, StdOut, UTF16Text, UTF8Text, WideText, csStdErr, csStdIn, csStdOut};
pub use winelist_rust::{list_add_after, list_add_before, list_add_head, list_add_tail, list_count, list_empty, list_head, list_init, list_move_head, list_move_tail, list_next, list_prev, list_remove, list_tail};

// ==== port facts: constants evaluated by clang from the C headers (generated -- `rustconv port resolve`) ====
pub const DMUS_FOURCC_ANTICIPATION_CHUNK: DWORD = 0x6E706E61; // clang, style.c
pub const DMUS_FOURCC_CATEGORY_CHUNK: DWORD = 0x67746163; // clang, dmutils.c
pub const DMUS_FOURCC_CHORDTRACKBODY_CHUNK: DWORD = 0x62647263; // clang, chordtrack.c
pub const DMUS_FOURCC_CHORDTRACKHEADER_CHUNK: DWORD = 0x68647263; // clang, chordtrack.c
pub const DMUS_FOURCC_CHORDTRACK_LIST: DWORD = 0x64726F63; // clang, chordtrack.c
pub const DMUS_FOURCC_COMMANDTRACK_CHUNK: DWORD = 0x646E6D63; // clang, commandtrack.c
pub const DMUS_FOURCC_CURVE_CHUNK: DWORD = 0x65767263; // clang, style.c
pub const DMUS_FOURCC_DATE_CHUNK: DWORD = 0x65746164; // clang, dmutils.c
pub const DMUS_FOURCC_FILE_CHUNK: DWORD = 0x656C6966; // clang, dmutils.c
pub const DMUS_FOURCC_GUID_CHUNK: DWORD = 0x64697567; // clang, dmutils.c
pub const DMUS_FOURCC_MARKER_CHUNK: DWORD = 0x726B726D; // clang, style.c
pub const DMUS_FOURCC_MOTIFSETTINGS_CHUNK: DWORD = 0x7366746D; // clang, style.c
pub const DMUS_FOURCC_NAME_CHUNK: DWORD = 0x656D616E; // clang, dmutils.c
pub const DMUS_FOURCC_NOTE_CHUNK: DWORD = 0x65746F6E; // clang, style.c
pub const DMUS_FOURCC_PARTREF_CHUNK: DWORD = 0x63667270; // clang, style.c
pub const DMUS_FOURCC_PARTREF_LIST: DWORD = 0x66657270; // clang, style.c
pub const DMUS_FOURCC_PART_CHUNK: DWORD = 0x68747270; // clang, style.c
pub const DMUS_FOURCC_PART_LIST: DWORD = 0x74726170; // clang, style.c
pub const DMUS_FOURCC_PATTERN_CHUNK: DWORD = 0x686E7470; // clang, style.c
pub const DMUS_FOURCC_PATTERN_LIST: DWORD = 0x6E747470; // clang, style.c
pub const DMUS_FOURCC_REF_LIST: DWORD = 0x46524D44; // clang, styletrack.c
pub const DMUS_FOURCC_RESOLUTION_CHUNK: DWORD = 0x6E6C7372; // clang, style.c
pub const DMUS_FOURCC_RHYTHM_CHUNK: DWORD = 0x6D746872; // clang, style.c
pub const DMUS_FOURCC_STYLE_CHUNK: DWORD = 0x68797473; // clang, style.c
pub const DMUS_FOURCC_STYLE_FORM: DWORD = 0x54534D44; // clang, style.c
pub const DMUS_FOURCC_STYLE_REF_LIST: DWORD = 0x66727473; // clang, styletrack.c
pub const DMUS_FOURCC_STYLE_TRACK_LIST: DWORD = 0x72747473; // clang, styletrack.c
pub const DMUS_FOURCC_TIME_STAMP_CHUNK: DWORD = 0x706D7473; // clang, styletrack.c
pub const DMUS_FOURCC_UART_CHUNK: DWORD = 0x54524155; // clang, dmutils.c
pub const DMUS_FOURCC_UCMT_CHUNK: DWORD = 0x544D4355; // clang, dmutils.c
pub const DMUS_FOURCC_UCOP_CHUNK: DWORD = 0x504F4355; // clang, dmutils.c
pub const DMUS_FOURCC_USBJ_CHUNK: DWORD = 0x4A425355; // clang, dmutils.c
pub const DMUS_FOURCC_VERSION_CHUNK: DWORD = 0x73726576; // clang, dmutils.c
// ==== end port facts ====

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// ==== end port local types ====

// ==== port externs: C functions declared outside the island -- c2rust signature, clang calling convention (generated -- `rustconv port resolve`) ====
extern "C" {
    pub fn __wine_dbg_get_channel_flags(channel: *mut __wine_debug_channel) -> ::core::ffi::c_uchar; // commandtrack.c
    pub fn ros_dbg_log(
        cls: __wine_debug_class,
        ch: *mut __wine_debug_channel,
        file: *const ::core::ffi::c_char,
        func: *const ::core::ffi::c_char,
        line: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int; // auditiontrack.c
}
// ==== end port externs ====

// ==== port resolve: wine debug channels (generated) ====
pub type __wine_debug_class = ::core::ffi::c_int; // enum, wine/debug.h
#[repr(C)]
pub struct __wine_debug_channel { // wine/debug.h
    pub flags: ::core::ffi::c_uchar,
    pub name: [::core::ffi::c_char; 15],
}
pub static mut __wine_dbch_dmstyle: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x64\x6d\x73\x74\x79\x6c\x65\x00\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch_dmfile: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x64\x6d\x66\x69\x6c\x65\x00\x00\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch___default: *mut __wine_debug_channel =
    unsafe { &raw mut __wine_dbch_dmstyle };
// ==== end wine debug channels ====

// ==== port macros: SDK header macros, lowered from the preprocessor's own expansion (generated -- re-run `rustconv port macros`) ====
#[macro_export] macro_rules! IsEqualCLSID { ($p0:expr, $p1:expr $(,)?) => { (((memcmp((($p0) as _), (($p1) as _), ((core::mem::size_of::<GUID>()) as _))) as isize == 0) as c_int) }; } // gen:f2d273a54bca
#[macro_export] macro_rules! IsEqualIID { ($p0:expr, $p1:expr $(,)?) => { (((memcmp((($p0) as _), (($p1) as _), ((core::mem::size_of::<GUID>()) as _))) as isize == 0) as c_int) }; } // gen:aa85287a8771
#[macro_export] macro_rules! MAKE_IDTYPE { ($p0:expr, $p1:expr $(,)?) => { (((($p1) as UINT64) << 32) | (($p0) as UINT64)) }; } // gen:640651fd1ed6
pub const CLASS_E_CLASSNOTAVAILABLE: HRESULT = ((0x80040111u32) as HRESULT); // gen:1197fd83f980
pub const CLASS_E_NOAGGREGATION: HRESULT = ((0x80040110u32) as HRESULT); // gen:01676cfea511
pub const DMUS_E_CHUNKNOTFOUND: HRESULT = (((((((1) as c_uint) << 31) | (((2168) as c_uint) << 16)) | (((0x1000 + 0x0117)) as c_uint))) as HRESULT); // gen:2f3e3ad98ded
pub const DMUS_E_GET_UNSUPPORTED: HRESULT = (((((((1) as c_uint) << 31) | (((2168) as c_uint) << 16)) | (((0x1000 + 0x0124)) as c_uint))) as HRESULT); // gen:f039bf149fc4
pub const DMUS_E_INVALID_SEGMENTTRIGGERTRACK: HRESULT = (((((((1) as c_uint) << 31) | (((2168) as c_uint) << 16)) | (((0x1000 + 0x0220)) as c_uint))) as HRESULT); // gen:49cf6a41416c
pub const DMUS_E_NOT_FOUND: HRESULT = (((((((1) as c_uint) << 31) | (((2168) as c_uint) << 16)) | (((0x1000 + 0x0161)) as c_uint))) as HRESULT); // gen:69f17809d68f
pub const DMUS_E_SET_UNSUPPORTED: HRESULT = (((((((1) as c_uint) << 31) | (((2168) as c_uint) << 16)) | (((0x1000 + 0x0123)) as c_uint))) as HRESULT); // gen:16dfa9d9ad00
pub const DMUS_E_TRACK_NOT_FOUND: HRESULT = (((((((1) as c_uint) << 31) | (((2168) as c_uint) << 16)) | (((0x1000 + 0x0166)) as c_uint))) as HRESULT); // gen:3da88e5c7021
pub const DMUS_E_TYPE_UNSUPPORTED: HRESULT = (((((((1) as c_uint) << 31) | (((2168) as c_uint) << 16)) | (((0x1000 + 0x0164)) as c_uint))) as HRESULT); // gen:c9155b730a29
pub const E_FAIL: HRESULT = ((0x80004005u32) as HRESULT); // gen:1275c1cb9e8d
pub const E_NOINTERFACE: HRESULT = ((0x80004002u32) as HRESULT); // gen:80daa5b2ffa6
pub const E_NOTIMPL: HRESULT = ((0x80004001u32) as HRESULT); // gen:cbf314acc21c
pub const E_OUTOFMEMORY: HRESULT = ((0x8007000Eu32) as HRESULT); // gen:98bee37aa995
pub const E_POINTER: HRESULT = ((0x80004003u32) as HRESULT); // gen:f72eeacc5d42
#[inline] // gen:dc9a16403a7a
pub unsafe fn IClassFactory_AddRef(This: *mut IClassFactory) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:c654deb68504
pub unsafe fn IDirectMusicBand_AddRef(This: *mut IDirectMusicBand) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:a5bbdf4dad45
pub unsafe fn IDirectMusicBand_QueryInterface(This: *mut IDirectMusicBand, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:e69d494e5131
pub unsafe fn IDirectMusicBand_Release(This: *mut IDirectMusicBand) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:648f962861da
pub unsafe fn IDirectMusicObject_QueryInterface(This: *mut IDirectMusicObject, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:a9cbf55e5d46
pub unsafe fn IDirectMusicObject_Release(This: *mut IDirectMusicObject) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:76ad7279afc6
pub unsafe fn IDirectMusicStyle8_AddRef(This: *mut IDirectMusicStyle8) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:c83f31563642
pub unsafe fn IDirectMusicStyle8_QueryInterface(This: *mut IDirectMusicStyle8, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:e848f50f9517
pub unsafe fn IDirectMusicStyle8_Release(This: *mut IDirectMusicStyle8) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:72e0c45696a2
pub unsafe fn IDirectMusicTrack8_QueryInterface(This: *mut IDirectMusicTrack8, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:6cd24fb14590
pub unsafe fn IDirectMusicTrack8_Release(This: *mut IDirectMusicTrack8) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:35a04332cdca
pub unsafe fn IDirectMusicTrack_Release(This: *mut IDirectMusicTrack) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:13bcdecdceff
pub unsafe fn IPersistStream_Load(This: *mut IPersistStream, pStm: *mut IStream) -> HRESULT { ((*(*This).lpVtbl).Load.unwrap_unchecked())(This, pStm) } // widl C wrapper
#[inline] // gen:c8380c005683
pub unsafe fn IPersistStream_Release(This: *mut IPersistStream) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:57df1036880d
pub unsafe fn IStream_Read(This: *mut IStream, pv: *mut ::core::ffi::c_void, cb: ULONG, pcbRead: *mut ULONG) -> HRESULT { ((*(*This).lpVtbl).Read.unwrap_unchecked())(This, pv, cb, pcbRead) } // widl C wrapper
#[inline] // gen:74bd0263bdaf
pub unsafe fn IStream_Seek(This: *mut IStream, dlibMove: LARGE_INTEGER, dwOrigin: DWORD, plibNewPosition: *mut ULARGE_INTEGER) -> HRESULT { ((*(*This).lpVtbl).Seek.unwrap_unchecked())(This, dlibMove, dwOrigin, plibNewPosition) } // widl C wrapper
#[inline] // gen:6ad0b58c268c
pub unsafe fn IUnknown_AddRef(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
pub type REFCLSID = *const CLSID; // gen:4a91e3a9efb2
pub type REFGUID = *const GUID; // gen:4c78e76f64d6
pub type REFIID = *const IID; // gen:c79168ffaea6
pub const S_FALSE: HRESULT = ((1) as HRESULT); // gen:b1b8213e7dac
pub const S_OK: HRESULT = ((0) as HRESULT); // gen:9969a2c48b97
pub use crate::{IsEqualCLSID, IsEqualIID, MAKE_IDTYPE};
// ==== end SDK header macros ====
