//! dmime-rust prelude — the single import surface the translated modules use.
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
pub const DMUS_FOURCC_GUID_CHUNK: DWORD = 0x64697567; // dmusic-rust/src/prelude.rs // gen:b8dfba9f0965
pub const DMUS_FOURCC_UNFO_LIST: DWORD = 0x4F464E55; // dmusic-rust/src/prelude.rs // gen:c72635221869
pub const DMUS_FOURCC_VERSION_CHUNK: DWORD = 0x73726576; // dmusic-rust/src/prelude.rs // gen:03c08e4cde30
pub const DMUS_NOTEF_NOTEON: enumDMUS_NOTEF_FLAGS = enumDMUS_NOTEF_FLAGS_DMUS_NOTEF_NOTEON; // island enum // gen:ef67b87592bf
pub const DMUS_PMSGF_MUSICTIME: enumDMUS_PMSGF_FLAGS = enumDMUS_PMSGF_FLAGS_DMUS_PMSGF_MUSICTIME; // island enum // gen:42321b6ef5fb
pub const DMUS_PMSGF_REFTIME: enumDMUS_PMSGF_FLAGS = enumDMUS_PMSGF_FLAGS_DMUS_PMSGF_REFTIME; // island enum // gen:95450fdebc63
pub const DMUS_PMSGF_TOOL_ATTIME: enumDMUS_PMSGF_FLAGS = enumDMUS_PMSGF_FLAGS_DMUS_PMSGF_TOOL_ATTIME; // island enum // gen:02a29db152e9
pub const DMUS_PMSGF_TOOL_IMMEDIATE: enumDMUS_PMSGF_FLAGS = enumDMUS_PMSGF_FLAGS_DMUS_PMSGF_TOOL_IMMEDIATE; // island enum // gen:e0175198d4fb
pub const DMUS_PMSGF_TOOL_QUEUE: enumDMUS_PMSGF_FLAGS = enumDMUS_PMSGF_FLAGS_DMUS_PMSGF_TOOL_QUEUE; // island enum // gen:17cde2695fd6
pub const DMUS_PMSGT_CURVE: enumDMUS_PMSGT_TYPES = enumDMUS_PMSGT_TYPES_DMUS_PMSGT_CURVE; // island enum // gen:67236cb58462
pub const DMUS_PMSGT_DIRTY: enumDMUS_PMSGT_TYPES = enumDMUS_PMSGT_TYPES_DMUS_PMSGT_DIRTY; // island enum // gen:c48585bf7b25
pub const DMUS_PMSGT_MIDI: enumDMUS_PMSGT_TYPES = enumDMUS_PMSGT_TYPES_DMUS_PMSGT_MIDI; // island enum // gen:d591d2e32627
pub const DMUS_PMSGT_NOTE: enumDMUS_PMSGT_TYPES = enumDMUS_PMSGT_TYPES_DMUS_PMSGT_NOTE; // island enum // gen:1c74a15cb688
pub const DMUS_PMSGT_NOTIFICATION: enumDMUS_PMSGT_TYPES = enumDMUS_PMSGT_TYPES_DMUS_PMSGT_NOTIFICATION; // island enum // gen:9e45582c7ec9
pub const DMUS_PMSGT_PATCH: enumDMUS_PMSGT_TYPES = enumDMUS_PMSGT_TYPES_DMUS_PMSGT_PATCH; // island enum // gen:958cbb885757
pub const DMUS_PMSGT_WAVE: enumDMUS_PMSGT_TYPES = enumDMUS_PMSGT_TYPES_DMUS_PMSGT_WAVE; // island enum // gen:d0191f5c3edd
pub const DMUS_SEGF_CONTROL: enumDMUS_SEGF_FLAGS = enumDMUS_SEGF_FLAGS_DMUS_SEGF_CONTROL; // island enum // gen:7618d3ce35ba
pub const DMUS_SEGF_DEFAULT: enumDMUS_SEGF_FLAGS = enumDMUS_SEGF_FLAGS_DMUS_SEGF_DEFAULT; // island enum // gen:d8b7a6871ae0
pub const DMUS_SEGF_SECONDARY: enumDMUS_SEGF_FLAGS = enumDMUS_SEGF_FLAGS_DMUS_SEGF_SECONDARY; // island enum // gen:b63f3f51a6d1
pub const DMUS_TRACKF_DIRTY: enumDMUS_TRACKF_FLAGS = enumDMUS_TRACKF_FLAGS_DMUS_TRACKF_DIRTY; // island enum // gen:39b16578c2d5
pub const DMUS_TRACKF_LOOP: enumDMUS_TRACKF_FLAGS = enumDMUS_TRACKF_FLAGS_DMUS_TRACKF_LOOP; // island enum // gen:c81552a89f43
pub const DMUS_TRACKF_SEEK: enumDMUS_TRACKF_FLAGS = enumDMUS_TRACKF_FLAGS_DMUS_TRACKF_SEEK; // island enum // gen:4a829d168df3
pub const DMUS_TRACKF_START: enumDMUS_TRACKF_FLAGS = enumDMUS_TRACKF_FLAGS_DMUS_TRACKF_START; // island enum // gen:394a484fb544
pub const FOURCC_LIST: DWORD = 0x5453494C; // dmusic-rust/src/prelude.rs // gen:7abcb4d671e5
pub const FOURCC_RIFF: DWORD = 0x46464952; // comctl32-rust/src/prelude.rs // gen:e2d033ce2135
pub const MIDI_CC_BANK_LSB: midi_control = midi_control_MIDI_CC_BANK_LSB; // island enum // gen:ced241f665a3
pub const MIDI_CC_BANK_MSB: midi_control = midi_control_MIDI_CC_BANK_MSB; // island enum // gen:388681962d37
pub const MIDI_CHANNEL_PRESSURE: midi_message = midi_message_MIDI_CHANNEL_PRESSURE; // island enum // gen:2cd7f06a7a86
pub const MIDI_CONTROL_CHANGE: midi_message = midi_message_MIDI_CONTROL_CHANGE; // island enum // gen:336c5c2ae9f4
pub const MIDI_META: midi_message = midi_message_MIDI_META; // island enum // gen:cb63bf9f08b4
pub const MIDI_NOTE_OFF: midi_message = midi_message_MIDI_NOTE_OFF; // island enum // gen:af4046d99546
pub const MIDI_NOTE_ON: midi_message = midi_message_MIDI_NOTE_ON; // island enum // gen:45bfc281126e
pub const MIDI_PITCH_BEND_CHANGE: midi_message = midi_message_MIDI_PITCH_BEND_CHANGE; // island enum // gen:7c636b009670
pub const MIDI_PROGRAM_CHANGE: midi_message = midi_message_MIDI_PROGRAM_CHANGE; // island enum // gen:8a05a43b0963
pub const MIDI_SYSEX1: midi_message = midi_message_MIDI_SYSEX1; // island enum // gen:a29c160e1450
pub const MIDI_SYSEX2: midi_message = midi_message_MIDI_SYSEX2; // island enum // gen:a80ca5eb2d08
pub const MIDI_SYSTEM_RESET: midi_message = midi_message_MIDI_SYSTEM_RESET; // island enum // gen:d1c9fc80b761
pub const STREAM_SEEK_CUR: DWORD = 1; // comctl32-rust/src/prelude.rs // gen:fb3424458022
pub const STREAM_SEEK_SET: DWORD = 0; // comctl32-rust/src/prelude.rs // gen:7efdff3b6280
pub const WAVE_FORMAT_PCM: u32 = 1; // audiosrv-rust/src/types_amd64.rs // gen:a714b3b1550a
pub const __WINE_DBCL_FIXME: __wine_debug_class = 0; // comctl32-rust/src/prelude.rs // gen:2780c6213b17
pub const __WINE_DBCL_TRACE: __wine_debug_class = 3; // activeds-rust/src/prelude.rs // gen:845fcd2ce5ae
extern "C" {
    pub fn band_add_instrument(iface: *mut IDirectMusicBand, instrument: *mut DMUS_IO_INSTRUMENT) -> HRESULT; // dmusic-rust/src/dmusic/band.rs // gen:02621601331d
    pub fn calloc(_NumOfElements: usize, _SizeOfElements: usize) -> *mut ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:ac9fcfaa03b4
    pub fn debugstr_chunk(chunk: *const chunk_entry) -> *const ::core::ffi::c_char; // dmusic-rust/src/dmusic/dmobject.rs // gen:64031e86d1ea
    pub fn debugstr_dmguid(id: *const GUID) -> *const ::core::ffi::c_char; // dmusic-rust/src/dmusic/dmobject.rs // gen:ca4ffb37a431
    pub fn dmobj_parsedescriptor(stream: *mut IStream, riff: *const chunk_entry, desc: *mut DMUS_OBJECTDESC, supported: DWORD) -> HRESULT; // dmusic-rust/src/dmusic/dmobject.rs // gen:75245c21dbc3
    pub fn dmobj_parsereference(stream: *mut IStream, list: *const chunk_entry, dmobj: *mut *mut IDirectMusicObject,) -> HRESULT; // dmusic-rust/src/dmusic/dmobject.rs // gen:d00a4c5aa622
    pub fn dmobject_init(dmobj: *mut dmobject, class: *const GUID, outer_unk: *mut IUnknown); // dmusic-rust/src/dmusic/dmobject.rs // gen:095a9b8634c2
    pub fn dump_DMUS_OBJECTDESC(desc: *mut DMUS_OBJECTDESC); // dmusic-rust/src/dmusic/dmobject.rs // gen:bd2395b2fde9
    pub fn free(_Memory: *mut ::core::ffi::c_void); // tftpd-rust/src/types_i386.rs // gen:129efe726342
    pub fn malloc(_Size: usize) -> *mut ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:0a85876e0f04
    pub fn qsort( _Base: *mut ::core::ffi::c_void, _NumOfElements: usize, _SizeOfElements: usize, _PtFuncCompare: ::core::option::Option< unsafe extern "C" fn( arg1: *const ::core::ffi::c_void, arg2: *const ::core::ffi::c_void, ) -> ::core::ffi::c_int, >, ); // tftpd-rust/src/types_i386.rs // gen:d097b5aa8efd
    pub fn stream_chunk_get_array(stream: *mut IStream, chunk: *const chunk_entry, array: *mut *mut core::ffi::c_void, count: *mut core::ffi::c_uint, elem_size: DWORD,) -> HRESULT; // dmusic-rust/src/dmusic/dmobject.rs // gen:cdb30a7bc725
    pub fn stream_chunk_get_data(stream: *mut IStream, chunk: *const chunk_entry, data: *mut ::core::ffi::c_void, size: ULONG) -> HRESULT; // dmusic-rust/src/dmusic/dmobject.rs // gen:942775a91de4
    pub fn stream_chunk_get_wstr(stream: *mut IStream, chunk: *const chunk_entry, str: *mut WCHAR, size: ULONG,) -> HRESULT; // dmusic-rust/src/dmusic/dmobject.rs // gen:14da04865e09
    pub fn stream_get_chunk(stream: *mut IStream, chunk: *mut chunk_entry) -> HRESULT; // dmusic-rust/src/dmusic/dmobject.rs // gen:65156978a1d9
    pub fn stream_next_chunk(stream: *mut IStream, chunk: *mut chunk_entry) -> HRESULT; // dmusic-rust/src/dmusic/dmobject.rs // gen:76e1dbaef6ad
    pub fn stream_read(stream: *mut IStream, data: *mut ::core::ffi::c_void, size: ULONG) -> HRESULT; // dmusic-rust/src/dmusic/dmobject.rs // gen:42b55b3e5bae
    pub fn stream_skip_chunk(stream: *mut IStream, chunk: *const chunk_entry) -> HRESULT; // dmusic-rust/src/dmusic/dmobject.rs // gen:cadf3238412d
    pub fn wave_create_from_chunk(stream: *mut IStream, parent: *mut chunk_entry, ret_iface: *mut *mut IDirectMusicObject) -> HRESULT; // dmusic-rust/src/dmusic/wave.rs // gen:1f2f677adcba
    pub fn wave_download_to_dsound(iface: *mut IDirectMusicObject, dsound: *mut IDirectSound, ret_iface: *mut *mut IDirectSoundBuffer) -> HRESULT; // dmusic-rust/src/dmusic/wave.rs // gen:d58bc720b98f
    pub fn wave_get_duration(iface: *mut IDirectMusicObject, duration: *mut REFERENCE_TIME) -> HRESULT; // dmusic-rust/src/dmusic/wave.rs // gen:87c4de9c900e
    pub static GUID_NULL: IID; // evr-rust/src/types_amd64.rs // gen:baf72c332eee
}
extern "system" {
    pub fn CloseHandle(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:4a43278b42fd
    pub fn CoCreateInstance( rclsid: *const CLSID, pUnkOuter: LPUNKNOWN, dwClsContext: DWORD, iid: *const IID, ppv: *mut LPVOID, ) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:37c979b076a1
    pub fn CreateThread( arg1: LPSECURITY_ATTRIBUTES, arg2: DWORD, arg3: LPTHREAD_START_ROUTINE, arg4: PVOID, arg5: DWORD, arg6: PDWORD, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:29214eec4ab3
    pub fn DeleteCriticalSection(arg1: PCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:7893eb6ab4e4
    pub fn DirectSoundCreate(lpcGUID: LPCGUID, ppDS: *mut LPDIRECTSOUND, pUnkOuter: *mut IUnknown,) -> HRESULT; // dsound-rust/src/dsound/dsound.rs // gen:4a95de81f279
    pub fn EnterCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:b4d73724c7aa
    pub fn GetCurrentThread() -> HANDLE; // aclui-rust/src/types_i386.rs // gen:dde70d52bf8b
    pub fn GetForegroundWindow() -> HWND; // aclui-rust/src/types_i386.rs // gen:e7b5ca97e8ff
    pub fn GetLastError() -> DWORD; // aclui-rust/src/types_i386.rs // gen:50e246193424
    pub fn InitializeCriticalSectionEx( lpCriticalSection: LPCRITICAL_SECTION, dwSpinCount: u32, Flags: u32, ) -> BOOL; // msvcrt-sys/src/bindgen_i386.rs // gen:90fdae6c8e87
    pub fn LeaveCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:d32c25758174
    pub fn SetEvent(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:198f85e2baee
    pub fn SetThreadDescription(hThread: *mut ::core::ffi::c_void, lpThreadDescription: PCWSTR) -> HRESULT; // winlogon-sys/src/bindgen_i386.rs // gen:071c8128c0c9
    pub fn SleepConditionVariableCS(ConditionVariable: PRTL_CONDITION_VARIABLE, CriticalSection: PRTL_CRITICAL_SECTION, Timeout: DWORD,) -> BOOL; // kernel32-vista-rust/src/sync.rs // gen:a1992efda5d9
    pub fn WaitForSingleObject(hHandle: HANDLE, dwMilliseconds: DWORD) -> DWORD; // aclui-rust/src/types_i386.rs // gen:0d4f240a125e
    pub fn WakeConditionVariable(ConditionVariable: PRTL_CONDITION_VARIABLE); // kernel32-vista-rust/src/sync.rs // gen:328d4f042ce9
    pub fn dmobj_IDirectMusicObject_AddRef(iface: *mut IDirectMusicObject) -> ULONG; // dmusic-rust/src/dmusic/dmobject.rs // gen:66edadfdabd4
    pub fn dmobj_IDirectMusicObject_GetDescriptor(iface: *mut IDirectMusicObject, desc: *mut DMUS_OBJECTDESC) -> HRESULT; // dmusic-rust/src/dmusic/dmobject.rs // gen:25a23b1b05b3
    pub fn dmobj_IDirectMusicObject_QueryInterface(iface: *mut IDirectMusicObject, riid: *const IID, ret_iface: *mut *mut ::core::ffi::c_void) -> HRESULT; // dmusic-rust/src/dmusic/dmobject.rs // gen:8a4355ef8550
    pub fn dmobj_IDirectMusicObject_Release(iface: *mut IDirectMusicObject) -> ULONG; // dmusic-rust/src/dmusic/dmobject.rs // gen:4502775d5681
    pub fn dmobj_IDirectMusicObject_SetDescriptor(iface: *mut IDirectMusicObject, desc: *mut DMUS_OBJECTDESC) -> HRESULT; // dmusic-rust/src/dmusic/dmobject.rs // gen:bd117cfadca2
    pub fn dmobj_IPersistStream_AddRef(iface: *mut IPersistStream) -> ULONG; // dmusic-rust/src/dmusic/dmobject.rs // gen:dbabe5963d44
    pub fn dmobj_IPersistStream_GetClassID(iface: *mut IPersistStream, class: *mut CLSID) -> HRESULT; // dmusic-rust/src/dmusic/dmobject.rs // gen:fe8998662953
    pub fn dmobj_IPersistStream_QueryInterface(iface: *mut IPersistStream, riid: *const IID, ret_iface: *mut *mut ::core::ffi::c_void) -> HRESULT; // dmusic-rust/src/dmusic/dmobject.rs // gen:0e3373977b54
    pub fn dmobj_IPersistStream_Release(iface: *mut IPersistStream) -> ULONG; // dmusic-rust/src/dmusic/dmobject.rs // gen:f841047bcab5
    pub fn unimpl_IPersistStream_GetSizeMax(iface: *mut IPersistStream, size: *mut ULARGE_INTEGER) -> HRESULT; // dmusic-rust/src/dmusic/dmobject.rs // gen:f9b34baff443
    pub fn unimpl_IPersistStream_IsDirty(iface: *mut IPersistStream) -> HRESULT; // dmusic-rust/src/dmusic/dmobject.rs // gen:5a64935f3c1b
    pub fn unimpl_IPersistStream_Save(iface: *mut IPersistStream, stream: *mut IStream, clear_dirty: BOOL) -> HRESULT; // dmusic-rust/src/dmusic/dmobject.rs // gen:6177b023fd45
}
// ==== end port resolve ====

// ==== port resolve: cross-TU definitions (generated) ====
pub use crate::dmime::performance::channel;
pub use crate::dmime::graph::create_dmgraph;
pub use crate::dmime::lyricstrack::create_dmlyricstrack;
pub use crate::dmime::markertrack::create_dmmarkertrack;
pub use crate::dmime::paramcontroltrack::create_dmparamcontroltrack;
pub use crate::dmime::performance::create_dmperformance;
pub use crate::dmime::segment::create_dmsegment;
pub use crate::dmime::segmentstate::create_dmsegmentstate;
pub use crate::dmime::segtriggertrack::create_dmsegtriggertrack;
pub use crate::dmime::seqtrack::create_dmseqtrack;
pub use crate::dmime::sysextrack::create_dmsysextrack;
pub use crate::dmime::tempotrack::create_dmtempotrack;
pub use crate::dmime::timesigtrack::create_dmtimesigtrack;
pub use crate::dmime::wavetrack::create_dmwavetrack;
pub use crate::dmime::midi::midi_seqtrack_item;
pub use crate::dmime::segmentstate::segment_state_create;
pub use crate::dmime::segmentstate::segment_state_end_play;
pub use crate::dmime::segmentstate::segment_state_has_segment;
pub use crate::dmime::segmentstate::segment_state_has_track;
pub use crate::dmime::segmentstate::segment_state_play;
pub use crate::dmime::segmentstate::segment_state_stop;
pub use crate::dmime::segmentstate::segment_state_tick;
pub use crate::dmime::seqtrack::sequence_track_set_items;
pub use crate::dmime::dmobject_h::stream_reset_chunk_data;
pub use crate::dmime::dmobject_h::stream_reset_chunk_start;
pub use crate::dmime::wavetrack::wave_track_create_from_chunk;
// ==== end cross-TU definitions ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, RtlUnicodeStringPrintf, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbLengthW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfExW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};
pub use conutils_h::{AnsiText, Binary, CON_STREAM, CON_STREAM_MODE, CON_WRITE_FUNC, ConInitStdStreams, ConInitStdStreamsAndMode, ConMsgPrintf, ConMsgPuts, ConPrintf, ConPrintfV, ConPuts, ConResMsgPrintf, ConResMsgPrintfEx, ConResPrintf, ConResPrintfEx, ConResPrintfV, ConResPuts, ConResPutsEx, ConSetThreadUILanguage, ConStdStreamsSetCacheCodePage, ConStreamGetOSHandle, ConStreamInit, ConStreamInitEx, ConStreamSetCacheCodePage, ConStreamSetMode, ConStreamSetOSHandle, ConStreamWrite, ConWrite, INVALID_CP, K32LoadStringW, PCON_STREAM, StdErr, StdIn, StdOut, UTF16Text, UTF8Text, WideText, csStdErr, csStdIn, csStdOut};
pub use winelist_rust::{list_add_after, list_add_before, list_add_head, list_add_tail, list_count, list_empty, list_head, list_init, list_move_head, list_move_tail, list_next, list_prev, list_remove, list_tail};

// ==== port facts: constants evaluated by clang from the C headers (generated -- `rustconv port resolve`) ====
pub const DMUS_FOURCC_AUDIOPATH_FORM: DWORD = 0x50414D44; // clang, audiopath.c
pub const DMUS_FOURCC_CURVE_LIST: DWORD = 0x6C727563; // clang, seqtrack.c
pub const DMUS_FOURCC_DSBUFFER_LIST: DWORD = 0x6C666264; // clang, audiopath.c
pub const DMUS_FOURCC_LYRICSTRACKEVENTHEADER_CHUNK: DWORD = 0x6872796C; // clang, lyricstrack.c
pub const DMUS_FOURCC_LYRICSTRACKEVENTS_LIST: DWORD = 0x6C72796C; // clang, lyricstrack.c
pub const DMUS_FOURCC_LYRICSTRACKEVENTTEXT_CHUNK: DWORD = 0x6E72796C; // clang, lyricstrack.c
pub const DMUS_FOURCC_LYRICSTRACKEVENT_LIST: DWORD = 0x6572796C; // clang, lyricstrack.c
pub const DMUS_FOURCC_LYRICSTRACK_LIST: DWORD = 0x7472796C; // clang, lyricstrack.c
pub const DMUS_FOURCC_PCHANNELS_ITEM: DWORD = 0x68686370; // clang, audiopath.c
pub const DMUS_FOURCC_PCHANNELS_LIST: DWORD = 0x6C686370; // clang, audiopath.c
pub const DMUS_FOURCC_PORTCONFIGS_LIST: DWORD = 0x6C736370; // clang, audiopath.c
pub const DMUS_FOURCC_PORTCONFIG_ITEM: DWORD = 0x68666370; // clang, audiopath.c
pub const DMUS_FOURCC_PORTCONFIG_LIST: DWORD = 0x6C666370; // clang, audiopath.c
pub const DMUS_FOURCC_PORTPARAMS_ITEM: DWORD = 0x68727070; // clang, audiopath.c
pub const DMUS_FOURCC_REF_LIST: DWORD = 0x46524D44; // clang, segtriggertrack.c
pub const DMUS_FOURCC_SEGMENTITEMNAME_CHUNK: DWORD = 0x6D616E73; // clang, segtriggertrack.c
pub const DMUS_FOURCC_SEGMENTITEM_CHUNK: DWORD = 0x68696773; // clang, segtriggertrack.c
pub const DMUS_FOURCC_SEGMENTS_LIST: DWORD = 0x6C67736C; // clang, segtriggertrack.c
pub const DMUS_FOURCC_SEGMENT_CHUNK: DWORD = 0x68676573; // clang, segment.c
pub const DMUS_FOURCC_SEGMENT_FORM: DWORD = 0x47534D44; // clang, segment.c
pub const DMUS_FOURCC_SEGMENT_LIST: DWORD = 0x6765736C; // clang, segtriggertrack.c
pub const DMUS_FOURCC_SEGTRACK_CHUNK: DWORD = 0x68746773; // clang, segtriggertrack.c
pub const DMUS_FOURCC_SEGTRACK_LIST: DWORD = 0x74676573; // clang, segtriggertrack.c
pub const DMUS_FOURCC_SEQ_LIST: DWORD = 0x6C747665; // clang, seqtrack.c
pub const DMUS_FOURCC_SEQ_TRACK: DWORD = 0x74716573; // clang, seqtrack.c
pub const DMUS_FOURCC_TEMPO_TRACK: DWORD = 0x72746574; // clang, tempotrack.c
pub const DMUS_FOURCC_TIMESIGNATURE_TRACK: DWORD = 0x736D6974; // clang, timesigtrack.c
pub const DMUS_FOURCC_TIMESIGTRACK_LIST: DWORD = 0x534D4954; // clang, timesigtrack.c
pub const DMUS_FOURCC_TOOLGRAPH_FORM: DWORD = 0x47544D44; // clang, graph.c
pub const DMUS_FOURCC_TRACK_CHUNK: DWORD = 0x686B7274; // clang, segment.c
pub const DMUS_FOURCC_TRACK_EXTRAS_CHUNK: DWORD = 0x786B7274; // clang, segment.c
pub const DMUS_FOURCC_TRACK_FORM: DWORD = 0x4B544D44; // clang, segment.c
pub const DMUS_FOURCC_TRACK_LIST: DWORD = 0x6C6B7274; // clang, segment.c
pub const DMUS_FOURCC_WAVEITEM_CHUNK: DWORD = 0x68696177; // clang, wavetrack.c
pub const DMUS_FOURCC_WAVEITEM_LIST: DWORD = 0x69766177; // clang, wavetrack.c
pub const DMUS_FOURCC_WAVEPART_CHUNK: DWORD = 0x68706177; // clang, wavetrack.c
pub const DMUS_FOURCC_WAVEPART_LIST: DWORD = 0x70766177; // clang, wavetrack.c
pub const DMUS_FOURCC_WAVETRACK_CHUNK: DWORD = 0x68746177; // clang, wavetrack.c
pub const DMUS_FOURCC_WAVETRACK_LIST: DWORD = 0x74766177; // clang, wavetrack.c
pub const DMUS_FOURCC_WAVE_LIST: DWORD = 0x65766177; // clang, wavetrack.c
// ==== end port facts ====

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// CONDITION_VARIABLE: c2rust, performance.c
pub type CONDITION_VARIABLE = RTL_CONDITION_VARIABLE;
// DMUS_CHORD_KEY: c2rust, performance.c
pub type DMUS_CHORD_KEY = _DMUS_CHORD_KEY;
// IDirectMusicAudioPathImpl: c2rust, audiopath.c
#[derive(Copy, Clone)]
#[repr(C)]
pub struct IDirectMusicAudioPathImpl {
    pub IDirectMusicAudioPath_iface: IDirectMusicAudioPath,
    pub ref_: LONG,
    pub pPerf: *mut IDirectMusicPerformance8,
    pub pToolGraph: *mut IDirectMusicGraph,
    pub pDSBuffer: *mut IDirectSoundBuffer,
    pub pPrimary: *mut IDirectSoundBuffer,
    pub fActive: BOOL,
}
// channel_block: c2rust, performance.c
#[derive(Copy, Clone)]
#[repr(C)]
pub struct channel_block {
    pub block_num: DWORD,
    pub channels: [channel; 16],
    pub entry: rb_entry,
}
// midi_parser: c2rust, midi.c
#[derive(Copy, Clone)]
#[repr(C)]
pub struct midi_parser {
    pub seqtrack: *mut IDirectMusicTrack8,
    pub seqtrack_items_count: ULONG,
    pub seqtrack_items: list,
    pub note_states: [*mut midi_seqtrack_item; 2048],
    pub chordtrack: *mut IDirectMusicTrack,
    pub bandtrack: *mut IDirectMusicTrack,
    pub tempotrack: *mut IDirectMusicTrack,
    pub time: MUSIC_TIME,
    pub stream: *mut IStream,
    pub division: DWORD,
}
// ==== end port local types ====

// ==== port externs: C functions declared outside the island -- c2rust signature, clang calling convention (generated -- `rustconv port resolve`) ====
extern "C" {
    pub fn __wine_dbg_get_channel_flags(channel: *mut __wine_debug_channel) -> ::core::ffi::c_uchar; // seqtrack.c
    pub fn ros_dbg_log(
        cls: __wine_debug_class,
        ch: *mut __wine_debug_channel,
        file: *const ::core::ffi::c_char,
        func: *const ::core::ffi::c_char,
        line: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int; // audiopath.c
}
// ==== end port externs ====

// ==== port resolve: wine debug channels (generated) ====
pub type __wine_debug_class = ::core::ffi::c_int; // enum, wine/debug.h
#[repr(C)]
pub struct __wine_debug_channel { // wine/debug.h
    pub flags: ::core::ffi::c_uchar,
    pub name: [::core::ffi::c_char; 15],
}
pub static mut __wine_dbch_dmime: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x64\x6d\x69\x6d\x65\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch_dmfile: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x64\x6d\x66\x69\x6c\x65\x00\x00\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch___default: *mut __wine_debug_channel =
    unsafe { &raw mut __wine_dbch_dmime };
// ==== end wine debug channels ====

// ==== port macros: SDK header macros, lowered from the preprocessor's own expansion (generated -- re-run `rustconv port macros`) ====
#[macro_export] macro_rules! GET_BE_DWORD { ($p0:expr $(,)?) => { RtlUlongByteSwap((($p0) as _)) }; } // gen:6d54c573d931
#[macro_export] macro_rules! GET_BE_WORD { ($p0:expr $(,)?) => { RtlUshortByteSwap((($p0) as _)) }; } // gen:5a5ad0c607de
#[macro_export] macro_rules! IsEqualCLSID { ($p0:expr, $p1:expr $(,)?) => { (((memcmp((($p0) as _), (($p1) as _), ((core::mem::size_of::<GUID>()) as _))) as isize == 0) as c_int) }; } // gen:f2d273a54bca
#[macro_export] macro_rules! IsEqualIID { ($p0:expr, $p1:expr $(,)?) => { (((memcmp((($p0) as _), (($p1) as _), ((core::mem::size_of::<GUID>()) as _))) as isize == 0) as c_int) }; } // gen:aa85287a8771
#[macro_export] macro_rules! MAKEFOURCC { ($p0:expr, $p1:expr, $p2:expr, $p3:expr $(,)?) => { ((((((($p0) as BYTE)) as DWORD) | ((((($p1) as BYTE)) as DWORD) << 8)) | ((((($p2) as BYTE)) as DWORD) << 16)) | ((((($p3) as BYTE)) as DWORD) << 24)) }; } // gen:67ca4a0bacc7
#[macro_export] macro_rules! MAKE_IDTYPE { ($p0:expr, $p1:expr $(,)?) => { (((($p1) as UINT64) << 32) | (($p0) as UINT64)) }; } // gen:640651fd1ed6
#[macro_export] macro_rules! max { ($p0:expr, $p1:expr $(,)?) => { (if ((($p0 > $p1) as c_int)) as isize != 0 { $p0 } else { $p1 }) }; } // gen:29bb71d79dfd
#[macro_export] macro_rules! min { ($p0:expr, $p1:expr $(,)?) => { (if ((($p0 < $p1) as c_int)) as isize != 0 { $p0 } else { $p1 }) }; } // gen:fb1d8a90940a
#[macro_export] macro_rules! mmioFOURCC { ($p0:expr, $p1:expr, $p2:expr, $p3:expr $(,)?) => { ((((((($p0) as BYTE)) as DWORD) | ((((($p1) as BYTE)) as DWORD) << 8)) | ((((($p2) as BYTE)) as DWORD) << 16)) | ((((($p3) as BYTE)) as DWORD) << 24)) }; } // gen:1c4ece2a2146
pub const CLASS_E_CLASSNOTAVAILABLE: HRESULT = ((0x80040111u32) as HRESULT); // gen:1197fd83f980
pub const CLASS_E_NOAGGREGATION: HRESULT = ((0x80040110u32) as HRESULT); // gen:01676cfea511
pub const DMUS_E_ALREADY_EXISTS: HRESULT = (((((((1) as c_uint) << 31) | (((2168) as c_uint) << 16)) | (((0x1000 + 0x0201)) as c_uint))) as HRESULT); // gen:f84a5941c9b0
pub const DMUS_E_ALREADY_INITED: HRESULT = (((((((1) as c_uint) << 31) | (((2168) as c_uint) << 16)) | (((0x1000 + 0x0151)) as c_uint))) as HRESULT); // gen:14406616e885
pub const DMUS_E_ALREADY_SENT: HRESULT = (((((((1) as c_uint) << 31) | (((2168) as c_uint) << 16)) | (((0x1000 + 0x0204)) as c_uint))) as HRESULT); // gen:6f522d55552f
pub const DMUS_E_AUDIOPATHS_IN_USE: HRESULT = (((((((1) as c_uint) << 31) | (((2168) as c_uint) << 16)) | (((0x1000 + 0x0227)) as c_uint))) as HRESULT); // gen:89fef6f3d701
pub const DMUS_E_AUDIOPATH_INACTIVE: HRESULT = (((((((1) as c_uint) << 31) | (((2168) as c_uint) << 16)) | (((0x1000 + 0x0229)) as c_uint))) as HRESULT); // gen:3d7362d80702
pub const DMUS_E_CANNOT_FREE: HRESULT = (((((((1) as c_uint) << 31) | (((2168) as c_uint) << 16)) | (((0x1000 + 0x0205)) as c_uint))) as HRESULT); // gen:9f4ee3fefff3
pub const DMUS_E_CHUNKNOTFOUND: HRESULT = (((((((1) as c_uint) << 31) | (((2168) as c_uint) << 16)) | (((0x1000 + 0x0117)) as c_uint))) as HRESULT); // gen:2f3e3ad98ded
pub const DMUS_E_GET_UNSUPPORTED: HRESULT = (((((((1) as c_uint) << 31) | (((2168) as c_uint) << 16)) | (((0x1000 + 0x0124)) as c_uint))) as HRESULT); // gen:f039bf149fc4
pub const DMUS_E_INVALID_SEGMENTTRIGGERTRACK: HRESULT = (((((((1) as c_uint) << 31) | (((2168) as c_uint) << 16)) | (((0x1000 + 0x0220)) as c_uint))) as HRESULT); // gen:49cf6a41416c
pub const DMUS_E_INVALID_TRACK_HDR: HRESULT = (((((((1) as c_uint) << 31) | (((2168) as c_uint) << 16)) | (((0x1000 + 0x0157)) as c_uint))) as HRESULT); // gen:f87e82cd46da
pub const DMUS_E_NOT_FOUND: HRESULT = (((((((1) as c_uint) << 31) | (((2168) as c_uint) << 16)) | (((0x1000 + 0x0161)) as c_uint))) as HRESULT); // gen:69f17809d68f
pub const DMUS_E_NOT_INIT: HRESULT = (((((((1) as c_uint) << 31) | (((2168) as c_uint) << 16)) | (((0x1000 + 0x0162)) as c_uint))) as HRESULT); // gen:664df31d19f3
pub const DMUS_E_NO_MASTER_CLOCK: HRESULT = (((((((1) as c_uint) << 31) | (((2168) as c_uint) << 16)) | (((0x1000 + 0x0170)) as c_uint))) as HRESULT); // gen:3da567b4da38
pub const DMUS_E_OUT_OF_RANGE: HRESULT = (((((((1) as c_uint) << 31) | (((2168) as c_uint) << 16)) | (((0x1000 + 0x0202)) as c_uint))) as HRESULT); // gen:49d71cf85444
pub const DMUS_E_SET_UNSUPPORTED: HRESULT = (((((((1) as c_uint) << 31) | (((2168) as c_uint) << 16)) | (((0x1000 + 0x0123)) as c_uint))) as HRESULT); // gen:16dfa9d9ad00
pub const DMUS_E_TRACK_HDR_NOT_FIRST_CK: HRESULT = (((((((1) as c_uint) << 31) | (((2168) as c_uint) << 16)) | (((0x1000 + 0x0155)) as c_uint))) as HRESULT); // gen:0e39c57ee9dd
pub const DMUS_E_TRACK_NOT_FOUND: HRESULT = (((((((1) as c_uint) << 31) | (((2168) as c_uint) << 16)) | (((0x1000 + 0x0166)) as c_uint))) as HRESULT); // gen:3da88e5c7021
pub const DMUS_E_TYPE_DISABLED: HRESULT = (((((((1) as c_uint) << 31) | (((2168) as c_uint) << 16)) | (((0x1000 + 0x0163)) as c_uint))) as HRESULT); // gen:c6d0382504f5
pub const DMUS_E_TYPE_UNSUPPORTED: HRESULT = (((((((1) as c_uint) << 31) | (((2168) as c_uint) << 16)) | (((0x1000 + 0x0164)) as c_uint))) as HRESULT); // gen:c9155b730a29
pub const DMUS_E_UNSUPPORTED_STREAM: HRESULT = (((((((1) as c_uint) << 31) | (((2168) as c_uint) << 16)) | (((0x1000 + 0x0150)) as c_uint))) as HRESULT); // gen:5be5be72b906
pub const DMUS_S_FREE: HRESULT = (((((((0) as c_uint) << 31) | (((2168) as c_uint) << 16)) | (((0x1000 + 0x201)) as c_uint))) as HRESULT); // gen:01d4f5ef227c
pub const DMUS_S_LAST_TOOL: HRESULT = (((((((0) as c_uint) << 31) | (((2168) as c_uint) << 16)) | (((0x1000 + 0x211)) as c_uint))) as HRESULT); // gen:7c614bb30b98
pub const DMUS_S_REQUEUE: HRESULT = (((((((0) as c_uint) << 31) | (((2168) as c_uint) << 16)) | (((0x1000 + 0x200)) as c_uint))) as HRESULT); // gen:2d525f371702
pub const DSERR_BUFFERLOST: HRESULT = (((((((1) as c_uint) << 31) | (((0x878) as c_uint) << 16)) | ((150) as c_uint))) as HRESULT); // gen:786261f7f8c1
pub const E_FAIL: HRESULT = ((0x80004005u32) as HRESULT); // gen:1275c1cb9e8d
pub const E_INVALIDARG: HRESULT = ((0x80070057u32) as HRESULT); // gen:cd8a52171603
pub const E_NOINTERFACE: HRESULT = ((0x80004002u32) as HRESULT); // gen:80daa5b2ffa6
pub const E_NOTIMPL: HRESULT = ((0x80004001u32) as HRESULT); // gen:cbf314acc21c
pub const E_OUTOFMEMORY: HRESULT = ((0x8007000Eu32) as HRESULT); // gen:98bee37aa995
pub const E_POINTER: HRESULT = ((0x80004003u32) as HRESULT); // gen:f72eeacc5d42
pub const E_UNEXPECTED: HRESULT = ((0x8000FFFFu32) as HRESULT); // gen:c1fe647c5e73
#[inline] // gen:dc9a16403a7a
pub unsafe fn IClassFactory_AddRef(This: *mut IClassFactory) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:b0880d9e8d88
pub unsafe fn IDirectMusic8_AddRef(This: *mut IDirectMusic8) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:9d40f128ef73
pub unsafe fn IDirectMusic8_CreatePort(This: *mut IDirectMusic8, rclsidPort: *const CLSID, pPortParams: LPDMUS_PORTPARAMS, ppPort: *mut LPDIRECTMUSICPORT, pUnkOuter: LPUNKNOWN) -> HRESULT { ((*(*This).lpVtbl).CreatePort.unwrap_unchecked())(This, rclsidPort, pPortParams, ppPort, pUnkOuter) } // widl C wrapper
#[inline] // gen:2f810c0a3687
pub unsafe fn IDirectMusic8_GetDefaultPort(This: *mut IDirectMusic8, pguidPort: LPGUID) -> HRESULT { ((*(*This).lpVtbl).GetDefaultPort.unwrap_unchecked())(This, pguidPort) } // widl C wrapper
#[inline] // gen:aea4bb96c9b0
pub unsafe fn IDirectMusic8_Release(This: *mut IDirectMusic8) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:c3b7b63f5c3b
pub unsafe fn IDirectMusic8_SetDirectSound(This: *mut IDirectMusic8, pDirectSound: LPDIRECTSOUND, hWnd: HWND) -> HRESULT { ((*(*This).lpVtbl).SetDirectSound.unwrap_unchecked())(This, pDirectSound, hWnd) } // widl C wrapper
#[inline] // gen:0de3ae743f79
pub unsafe fn IDirectMusicAudioPath_Activate(This: *mut IDirectMusicAudioPath, fActivate: BOOL) -> HRESULT { ((*(*This).lpVtbl).Activate.unwrap_unchecked())(This, fActivate) } // widl C wrapper
#[inline] // gen:a02f34924e08
pub unsafe fn IDirectMusicAudioPath_AddRef(This: *mut IDirectMusicAudioPath) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:37a7184a5632
pub unsafe fn IDirectMusicAudioPath_GetObjectInPath(This: *mut IDirectMusicAudioPath, dwPChannel: DWORD, dwStage: DWORD, dwBuffer: DWORD, guidObject: *const GUID, dwIndex: DWORD, iidInterface: *const GUID, ppObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).GetObjectInPath.unwrap_unchecked())(This, dwPChannel, dwStage, dwBuffer, guidObject, dwIndex, iidInterface, ppObject) } // widl C wrapper
#[inline] // gen:24c1943e07ef
pub unsafe fn IDirectMusicAudioPath_QueryInterface(This: *mut IDirectMusicAudioPath, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:3f119233369e
pub unsafe fn IDirectMusicAudioPath_Release(This: *mut IDirectMusicAudioPath) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:e69d494e5131
pub unsafe fn IDirectMusicBand_Release(This: *mut IDirectMusicBand) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:7e1d55c4f37a
pub unsafe fn IDirectMusicBuffer_PackStructured(This: *mut IDirectMusicBuffer, rt: REFERENCE_TIME, dwChannelGroup: DWORD, dwChannelMessage: DWORD) -> HRESULT { ((*(*This).lpVtbl).PackStructured.unwrap_unchecked())(This, rt, dwChannelGroup, dwChannelMessage) } // widl C wrapper
#[inline] // gen:77cfd6d6956d
pub unsafe fn IDirectMusicBuffer_Release(This: *mut IDirectMusicBuffer) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:ff3e19f453dd
pub unsafe fn IDirectMusicGraph_AddRef(This: *mut IDirectMusicGraph) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:f67bfdedb00a
pub unsafe fn IDirectMusicGraph_QueryInterface(This: *mut IDirectMusicGraph, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:f2d8e7d2e97e
pub unsafe fn IDirectMusicGraph_Release(This: *mut IDirectMusicGraph) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:6795b868e947
pub unsafe fn IDirectMusicGraph_StampPMsg(This: *mut IDirectMusicGraph, pPMSG: *mut DMUS_PMSG) -> HRESULT { ((*(*This).lpVtbl).StampPMsg.unwrap_unchecked())(This, pPMSG) } // widl C wrapper
#[inline] // gen:1b0d0979346b
pub unsafe fn IDirectMusicObject_GetDescriptor(This: *mut IDirectMusicObject, pDesc: LPDMUS_OBJECTDESC) -> HRESULT { ((*(*This).lpVtbl).GetDescriptor.unwrap_unchecked())(This, pDesc) } // widl C wrapper
#[inline] // gen:12ac7a59c66c
pub unsafe fn IDirectMusicObject_ParseDescriptor(This: *mut IDirectMusicObject, pStream: LPSTREAM, pDesc: LPDMUS_OBJECTDESC) -> HRESULT { ((*(*This).lpVtbl).ParseDescriptor.unwrap_unchecked())(This, pStream, pDesc) } // widl C wrapper
#[inline] // gen:a9cbf55e5d46
pub unsafe fn IDirectMusicObject_Release(This: *mut IDirectMusicObject) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:e62a07fe9836
pub unsafe fn IDirectMusicPerformance8_AddRef(This: *mut IDirectMusicPerformance8) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:2d5999108169
pub unsafe fn IDirectMusicPerformance8_AllocPMsg(This: *mut IDirectMusicPerformance8, cb: ULONG, ppPMSG: *mut *mut DMUS_PMSG) -> HRESULT { ((*(*This).lpVtbl).AllocPMsg.unwrap_unchecked())(This, cb, ppPMSG) } // widl C wrapper
#[inline] // gen:0f9272c0f131
pub unsafe fn IDirectMusicPerformance8_AssignPChannelBlock(This: *mut IDirectMusicPerformance8, dwBlockNum: DWORD, pPort: *mut IDirectMusicPort, dwGroup: DWORD) -> HRESULT { ((*(*This).lpVtbl).AssignPChannelBlock.unwrap_unchecked())(This, dwBlockNum, pPort, dwGroup) } // widl C wrapper
#[inline] // gen:1bbc25d16221
pub unsafe fn IDirectMusicPerformance8_CreateStandardAudioPath(This: *mut IDirectMusicPerformance8, dwType: DWORD, dwPChannelCount: DWORD, fActivate: BOOL, ppNewPath: *mut *mut IDirectMusicAudioPath) -> HRESULT { ((*(*This).lpVtbl).CreateStandardAudioPath.unwrap_unchecked())(This, dwType, dwPChannelCount, fActivate, ppNewPath) } // widl C wrapper
#[inline] // gen:08841d753b27
pub unsafe fn IDirectMusicPerformance8_FreePMsg(This: *mut IDirectMusicPerformance8, pPMSG: *mut DMUS_PMSG) -> HRESULT { ((*(*This).lpVtbl).FreePMsg.unwrap_unchecked())(This, pPMSG) } // widl C wrapper
#[inline] // gen:9bc69dd7bc67
pub unsafe fn IDirectMusicPerformance8_GetGlobalParam(This: *mut IDirectMusicPerformance8, rguidType: *const GUID, pParam: *mut ::core::ffi::c_void, dwSize: DWORD) -> HRESULT { ((*(*This).lpVtbl).GetGlobalParam.unwrap_unchecked())(This, rguidType, pParam, dwSize) } // widl C wrapper
#[inline] // gen:4c97582ed7a6
pub unsafe fn IDirectMusicPerformance8_GetGraph(This: *mut IDirectMusicPerformance8, ppGraph: *mut *mut IDirectMusicGraph) -> HRESULT { ((*(*This).lpVtbl).GetGraph.unwrap_unchecked())(This, ppGraph) } // widl C wrapper
#[inline] // gen:5571a447ac20
pub unsafe fn IDirectMusicPerformance8_GetTime(This: *mut IDirectMusicPerformance8, prtNow: *mut REFERENCE_TIME, pmtNow: *mut MUSIC_TIME) -> HRESULT { ((*(*This).lpVtbl).GetTime.unwrap_unchecked())(This, prtNow, pmtNow) } // widl C wrapper
#[inline] // gen:f4daefe96054
pub unsafe fn IDirectMusicPerformance8_Init(This: *mut IDirectMusicPerformance8, ppDirectMusic: *mut *mut IDirectMusic, pDirectSound: LPDIRECTSOUND, hWnd: HWND) -> HRESULT { ((*(*This).lpVtbl).Init.unwrap_unchecked())(This, ppDirectMusic, pDirectSound, hWnd) } // widl C wrapper
#[inline] // gen:44dacac89eab
pub unsafe fn IDirectMusicPerformance8_MusicToReferenceTime(This: *mut IDirectMusicPerformance8, mtTime: MUSIC_TIME, prtTime: *mut REFERENCE_TIME) -> HRESULT { ((*(*This).lpVtbl).MusicToReferenceTime.unwrap_unchecked())(This, mtTime, prtTime) } // widl C wrapper
#[inline] // gen:e948b914a759
pub unsafe fn IDirectMusicPerformance8_PlaySegmentEx(This: *mut IDirectMusicPerformance8, pSource: *mut IUnknown, pwzSegmentName: *mut WCHAR, pTransition: *mut IUnknown, dwFlags: DWORD, i64StartTime: ::core::ffi::c_longlong, ppSegmentState: *mut *mut IDirectMusicSegmentState, pFrom: *mut IUnknown, pAudioPath: *mut IUnknown) -> HRESULT { ((*(*This).lpVtbl).PlaySegmentEx.unwrap_unchecked())(This, pSource, pwzSegmentName, pTransition, dwFlags, i64StartTime, ppSegmentState, pFrom, pAudioPath) } // widl C wrapper
#[inline] // gen:d9b1011c3ab1
pub unsafe fn IDirectMusicPerformance8_QueryInterface(This: *mut IDirectMusicPerformance8, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:10fac82146ed
pub unsafe fn IDirectMusicPerformance8_ReferenceToMusicTime(This: *mut IDirectMusicPerformance8, rtTime: REFERENCE_TIME, pmtTime: *mut MUSIC_TIME) -> HRESULT { ((*(*This).lpVtbl).ReferenceToMusicTime.unwrap_unchecked())(This, rtTime, pmtTime) } // widl C wrapper
#[inline] // gen:f827176b7759
pub unsafe fn IDirectMusicPerformance8_Release(This: *mut IDirectMusicPerformance8) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:250010a61e9a
pub unsafe fn IDirectMusicPerformance8_SendPMsg(This: *mut IDirectMusicPerformance8, pPMSG: *mut DMUS_PMSG) -> HRESULT { ((*(*This).lpVtbl).SendPMsg.unwrap_unchecked())(This, pPMSG) } // widl C wrapper
#[inline] // gen:372f4998086b
pub unsafe fn IDirectMusicPerformance8_SetGraph(This: *mut IDirectMusicPerformance8, pGraph: *mut IDirectMusicGraph) -> HRESULT { ((*(*This).lpVtbl).SetGraph.unwrap_unchecked())(This, pGraph) } // widl C wrapper
#[inline] // gen:5b9da92d4bb3
pub unsafe fn IDirectMusicPerformance_AllocPMsg(This: *mut IDirectMusicPerformance, cb: ULONG, ppPMSG: *mut *mut DMUS_PMSG) -> HRESULT { ((*(*This).lpVtbl).AllocPMsg.unwrap_unchecked())(This, cb, ppPMSG) } // widl C wrapper
#[inline] // gen:83aebc313374
pub unsafe fn IDirectMusicPerformance_CloseDown(This: *mut IDirectMusicPerformance) -> HRESULT { ((*(*This).lpVtbl).CloseDown.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:06adc8c2b9c8
pub unsafe fn IDirectMusicPerformance_FreePMsg(This: *mut IDirectMusicPerformance, pPMSG: *mut DMUS_PMSG) -> HRESULT { ((*(*This).lpVtbl).FreePMsg.unwrap_unchecked())(This, pPMSG) } // widl C wrapper
#[inline] // gen:82c229088cbf
pub unsafe fn IDirectMusicPerformance_GetLatencyTime(This: *mut IDirectMusicPerformance, prtTime: *mut REFERENCE_TIME) -> HRESULT { ((*(*This).lpVtbl).GetLatencyTime.unwrap_unchecked())(This, prtTime) } // widl C wrapper
#[inline] // gen:270d96d55f3d
pub unsafe fn IDirectMusicPerformance_GetParam(This: *mut IDirectMusicPerformance, rguidType: *const GUID, dwGroupBits: DWORD, dwIndex: DWORD, mtTime: MUSIC_TIME, pmtNext: *mut MUSIC_TIME, pParam: *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).GetParam.unwrap_unchecked())(This, rguidType, dwGroupBits, dwIndex, mtTime, pmtNext, pParam) } // widl C wrapper
#[inline] // gen:64a807dd7c81
pub unsafe fn IDirectMusicPerformance_PChannelInfo(This: *mut IDirectMusicPerformance, dwPChannel: DWORD, ppPort: *mut *mut IDirectMusicPort, pdwGroup: *mut DWORD, pdwMChannel: *mut DWORD) -> HRESULT { ((*(*This).lpVtbl).PChannelInfo.unwrap_unchecked())(This, dwPChannel, ppPort, pdwGroup, pdwMChannel) } // widl C wrapper
#[inline] // gen:8b68de6d096b
pub unsafe fn IDirectMusicPerformance_QueryInterface(This: *mut IDirectMusicPerformance, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:7a20f1785b23
pub unsafe fn IDirectMusicPerformance_ReferenceToMusicTime(This: *mut IDirectMusicPerformance, rtTime: REFERENCE_TIME, pmtTime: *mut MUSIC_TIME) -> HRESULT { ((*(*This).lpVtbl).ReferenceToMusicTime.unwrap_unchecked())(This, rtTime, pmtTime) } // widl C wrapper
#[inline] // gen:68f21698dd9e
pub unsafe fn IDirectMusicPerformance_Release(This: *mut IDirectMusicPerformance) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:333956977c37
pub unsafe fn IDirectMusicPerformance_SendPMsg(This: *mut IDirectMusicPerformance, pPMSG: *mut DMUS_PMSG) -> HRESULT { ((*(*This).lpVtbl).SendPMsg.unwrap_unchecked())(This, pPMSG) } // widl C wrapper
#[inline] // gen:ba5375d6bfb0
pub unsafe fn IDirectMusicPort_Activate(This: *mut IDirectMusicPort, fActive: BOOL) -> HRESULT { ((*(*This).lpVtbl).Activate.unwrap_unchecked())(This, fActive) } // widl C wrapper
#[inline] // gen:9fa6c53d1a59
pub unsafe fn IDirectMusicPort_AddRef(This: *mut IDirectMusicPort) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:1cae8cc7e968
pub unsafe fn IDirectMusicPort_DownloadInstrument(This: *mut IDirectMusicPort, pInstrument: *mut IDirectMusicInstrument, ppDownloadedInstrument: *mut *mut IDirectMusicDownloadedInstrument, pNoteRanges: *mut DMUS_NOTERANGE, dwNumNoteRanges: DWORD) -> HRESULT { ((*(*This).lpVtbl).DownloadInstrument.unwrap_unchecked())(This, pInstrument, ppDownloadedInstrument, pNoteRanges, dwNumNoteRanges) } // widl C wrapper
#[inline] // gen:810a73d49c3b
pub unsafe fn IDirectMusicPort_GetLatencyClock(This: *mut IDirectMusicPort, ppClock: *mut *mut IReferenceClock) -> HRESULT { ((*(*This).lpVtbl).GetLatencyClock.unwrap_unchecked())(This, ppClock) } // widl C wrapper
#[inline] // gen:f07fdd3a6b99
pub unsafe fn IDirectMusicPort_PlayBuffer(This: *mut IDirectMusicPort, pBuffer: LPDIRECTMUSICBUFFER) -> HRESULT { ((*(*This).lpVtbl).PlayBuffer.unwrap_unchecked())(This, pBuffer) } // widl C wrapper
#[inline] // gen:4235305623bf
pub unsafe fn IDirectMusicPort_Release(This: *mut IDirectMusicPort) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:c1b7ad9978c0
pub unsafe fn IDirectMusicPort_SetDirectSound(This: *mut IDirectMusicPort, pDirectSound: LPDIRECTSOUND, pDirectSoundBuffer: LPDIRECTSOUNDBUFFER) -> HRESULT { ((*(*This).lpVtbl).SetDirectSound.unwrap_unchecked())(This, pDirectSound, pDirectSoundBuffer) } // widl C wrapper
#[inline] // gen:6f6b0d32194d
pub unsafe fn IDirectMusicSegment8_InsertTrack(This: *mut IDirectMusicSegment8, pTrack: *mut IDirectMusicTrack, dwGroupBits: DWORD) -> HRESULT { ((*(*This).lpVtbl).InsertTrack.unwrap_unchecked())(This, pTrack, dwGroupBits) } // widl C wrapper
#[inline] // gen:2b474c4a08e3
pub unsafe fn IDirectMusicSegment8_QueryInterface(This: *mut IDirectMusicSegment8, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:4f2e197112bb
pub unsafe fn IDirectMusicSegment8_Release(This: *mut IDirectMusicSegment8) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:a32d590f780f
pub unsafe fn IDirectMusicSegment8_SetLength(This: *mut IDirectMusicSegment8, mtLength: MUSIC_TIME) -> HRESULT { ((*(*This).lpVtbl).SetLength.unwrap_unchecked())(This, mtLength) } // widl C wrapper
#[inline] // gen:aaede0c07dd3
pub unsafe fn IDirectMusicSegment8_SetParam(This: *mut IDirectMusicSegment8, rguidType: *const GUID, dwGroupBits: DWORD, dwIndex: DWORD, mtTime: MUSIC_TIME, pParam: *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).SetParam.unwrap_unchecked())(This, rguidType, dwGroupBits, dwIndex, mtTime, pParam) } // widl C wrapper
#[inline] // gen:d805a819948d
pub unsafe fn IDirectMusicSegmentState8_AddRef(This: *mut IDirectMusicSegmentState8) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:97e65e3aec1f
pub unsafe fn IDirectMusicSegmentState8_QueryInterface(This: *mut IDirectMusicSegmentState8, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:a8bf9951c31a
pub unsafe fn IDirectMusicSegmentState8_Release(This: *mut IDirectMusicSegmentState8) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:2420c83b6d89
pub unsafe fn IDirectMusicSegmentState_AddRef(This: *mut IDirectMusicSegmentState) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:3d2b1bb74d6e
pub unsafe fn IDirectMusicSegmentState_Release(This: *mut IDirectMusicSegmentState) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:ab848afd8787
pub unsafe fn IDirectMusicSegment_AddRef(This: *mut IDirectMusicSegment) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:1f4ec89d984f
pub unsafe fn IDirectMusicSegment_GetLength(This: *mut IDirectMusicSegment, pmtLength: *mut MUSIC_TIME) -> HRESULT { ((*(*This).lpVtbl).GetLength.unwrap_unchecked())(This, pmtLength) } // widl C wrapper
#[inline] // gen:0cc35c536cf1
pub unsafe fn IDirectMusicSegment_GetLoopPoints(This: *mut IDirectMusicSegment, pmtStart: *mut MUSIC_TIME, pmtEnd: *mut MUSIC_TIME) -> HRESULT { ((*(*This).lpVtbl).GetLoopPoints.unwrap_unchecked())(This, pmtStart, pmtEnd) } // widl C wrapper
#[inline] // gen:a3bb3db40dc8
pub unsafe fn IDirectMusicSegment_GetParam(This: *mut IDirectMusicSegment, rguidType: *const GUID, dwGroupBits: DWORD, dwIndex: DWORD, mtTime: MUSIC_TIME, pmtNext: *mut MUSIC_TIME, pParam: *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).GetParam.unwrap_unchecked())(This, rguidType, dwGroupBits, dwIndex, mtTime, pmtNext, pParam) } // widl C wrapper
#[inline] // gen:8e20f756b94f
pub unsafe fn IDirectMusicSegment_GetRepeats(This: *mut IDirectMusicSegment, pdwRepeats: *mut DWORD) -> HRESULT { ((*(*This).lpVtbl).GetRepeats.unwrap_unchecked())(This, pdwRepeats) } // widl C wrapper
#[inline] // gen:4b1ed8dcb419
pub unsafe fn IDirectMusicSegment_GetStartPoint(This: *mut IDirectMusicSegment, pmtStart: *mut MUSIC_TIME) -> HRESULT { ((*(*This).lpVtbl).GetStartPoint.unwrap_unchecked())(This, pmtStart) } // widl C wrapper
#[inline] // gen:a2b82941b31c
pub unsafe fn IDirectMusicSegment_GetTrack(This: *mut IDirectMusicSegment, rguidType: *const GUID, dwGroupBits: DWORD, dwIndex: DWORD, ppTrack: *mut *mut IDirectMusicTrack) -> HRESULT { ((*(*This).lpVtbl).GetTrack.unwrap_unchecked())(This, rguidType, dwGroupBits, dwIndex, ppTrack) } // widl C wrapper
#[inline] // gen:87b00b62be0c
pub unsafe fn IDirectMusicSegment_Release(This: *mut IDirectMusicSegment) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:b21e0e174ee6
pub unsafe fn IDirectMusicSegment_SetParam(This: *mut IDirectMusicSegment, rguidType: *const GUID, dwGroupBits: DWORD, dwIndex: DWORD, mtTime: MUSIC_TIME, pParam: *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).SetParam.unwrap_unchecked())(This, rguidType, dwGroupBits, dwIndex, mtTime, pParam) } // widl C wrapper
#[inline] // gen:f780f45b8f96
pub unsafe fn IDirectMusicTool_AddRef(This: *mut IDirectMusicTool) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:af71d041c153
pub unsafe fn IDirectMusicTool_GetMsgDeliveryType(This: *mut IDirectMusicTool, pdwDeliveryType: *mut DWORD) -> HRESULT { ((*(*This).lpVtbl).GetMsgDeliveryType.unwrap_unchecked())(This, pdwDeliveryType) } // widl C wrapper
#[inline] // gen:c5b32eac9987
pub unsafe fn IDirectMusicTool_Init(This: *mut IDirectMusicTool, pGraph: *mut IDirectMusicGraph) -> HRESULT { ((*(*This).lpVtbl).Init.unwrap_unchecked())(This, pGraph) } // widl C wrapper
#[inline] // gen:f51b399e3c2e
pub unsafe fn IDirectMusicTool_ProcessPMsg(This: *mut IDirectMusicTool, pPerf: *mut IDirectMusicPerformance, pPMSG: *mut DMUS_PMSG) -> HRESULT { ((*(*This).lpVtbl).ProcessPMsg.unwrap_unchecked())(This, pPerf, pPMSG) } // widl C wrapper
#[inline] // gen:8a22435515d4
pub unsafe fn IDirectMusicTool_Release(This: *mut IDirectMusicTool) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:72e0c45696a2
pub unsafe fn IDirectMusicTrack8_QueryInterface(This: *mut IDirectMusicTrack8, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:6cd24fb14590
pub unsafe fn IDirectMusicTrack8_Release(This: *mut IDirectMusicTrack8) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:36f667263390
pub unsafe fn IDirectMusicTrack_AddRef(This: *mut IDirectMusicTrack) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:05f10a88e382
pub unsafe fn IDirectMusicTrack_Clone(This: *mut IDirectMusicTrack, mtStart: MUSIC_TIME, mtEnd: MUSIC_TIME, ppTrack: *mut *mut IDirectMusicTrack) -> HRESULT { ((*(*This).lpVtbl).Clone.unwrap_unchecked())(This, mtStart, mtEnd, ppTrack) } // widl C wrapper
#[inline] // gen:b43667d8b3ef
pub unsafe fn IDirectMusicTrack_EndPlay(This: *mut IDirectMusicTrack, pStateData: *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).EndPlay.unwrap_unchecked())(This, pStateData) } // widl C wrapper
#[inline] // gen:6462ce400802
pub unsafe fn IDirectMusicTrack_GetParam(This: *mut IDirectMusicTrack, rguidType: *const GUID, mtTime: MUSIC_TIME, pmtNext: *mut MUSIC_TIME, pParam: *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).GetParam.unwrap_unchecked())(This, rguidType, mtTime, pmtNext, pParam) } // widl C wrapper
#[inline] // gen:63cc9d58e2ea
pub unsafe fn IDirectMusicTrack_Init(This: *mut IDirectMusicTrack, pSegment: *mut IDirectMusicSegment) -> HRESULT { ((*(*This).lpVtbl).Init.unwrap_unchecked())(This, pSegment) } // widl C wrapper
#[inline] // gen:560ecfe84580
pub unsafe fn IDirectMusicTrack_InitPlay(This: *mut IDirectMusicTrack, pSegmentState: *mut IDirectMusicSegmentState, pPerformance: *mut IDirectMusicPerformance, ppStateData: *mut *mut ::core::ffi::c_void, dwVirtualTrackID: DWORD, dwFlags: DWORD) -> HRESULT { ((*(*This).lpVtbl).InitPlay.unwrap_unchecked())(This, pSegmentState, pPerformance, ppStateData, dwVirtualTrackID, dwFlags) } // widl C wrapper
#[inline] // gen:aa55b98c4a27
pub unsafe fn IDirectMusicTrack_IsParamSupported(This: *mut IDirectMusicTrack, rguidType: *const GUID) -> HRESULT { ((*(*This).lpVtbl).IsParamSupported.unwrap_unchecked())(This, rguidType) } // widl C wrapper
#[inline] // gen:b1e2fdc9e446
pub unsafe fn IDirectMusicTrack_QueryInterface(This: *mut IDirectMusicTrack, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:35a04332cdca
pub unsafe fn IDirectMusicTrack_Release(This: *mut IDirectMusicTrack) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:10286ce5bbe2
pub unsafe fn IDirectMusicTrack_SetParam(This: *mut IDirectMusicTrack, rguidType: *const GUID, mtTime: MUSIC_TIME, pParam: *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).SetParam.unwrap_unchecked())(This, rguidType, mtTime, pParam) } // widl C wrapper
#[inline] // gen:14637dd6b9e4
pub unsafe fn IDirectMusic_AddRef(This: *mut IDirectMusic) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:770716b8fd9c
pub unsafe fn IDirectMusic_CreateMusicBuffer(This: *mut IDirectMusic, pBufferDesc: LPDMUS_BUFFERDESC, ppBuffer: *mut LPDIRECTMUSICBUFFER, pUnkOuter: LPUNKNOWN) -> HRESULT { ((*(*This).lpVtbl).CreateMusicBuffer.unwrap_unchecked())(This, pBufferDesc, ppBuffer, pUnkOuter) } // widl C wrapper
#[inline] // gen:f4cc10ff5275
pub unsafe fn IDirectMusic_SetDirectSound(This: *mut IDirectMusic, pDirectSound: LPDIRECTSOUND, hWnd: HWND) -> HRESULT { ((*(*This).lpVtbl).SetDirectSound.unwrap_unchecked())(This, pDirectSound, hWnd) } // widl C wrapper
#[inline] // gen:3382662c652e
pub unsafe fn IDirectSoundBuffer_Play(This: *mut IDirectSoundBuffer, dwReserved1: DWORD, dwReserved2: DWORD, dwFlags: DWORD) -> HRESULT { ((*(*This).lpVtbl).Play.unwrap_unchecked())(This, dwReserved1, dwReserved2, dwFlags) } // widl C wrapper
#[inline] // gen:f1c9f901df1f
pub unsafe fn IDirectSoundBuffer_QueryInterface(This: *mut IDirectSoundBuffer, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:4ad4ac66aa8a
pub unsafe fn IDirectSoundBuffer_Release(This: *mut IDirectSoundBuffer) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:65fc5fd17146
pub unsafe fn IDirectSoundBuffer_Stop(This: *mut IDirectSoundBuffer) -> HRESULT { ((*(*This).lpVtbl).Stop.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:993d8287ee5d
pub unsafe fn IDirectSound_AddRef(This: *mut IDirectSound) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:ca4de4faf670
pub unsafe fn IDirectSound_CreateSoundBuffer(This: *mut IDirectSound, lpcDSBufferDesc: LPCDSBUFFERDESC, lplpDirectSoundBuffer: LPLPDIRECTSOUNDBUFFER, pUnkOuter: *mut IUnknown) -> HRESULT { ((*(*This).lpVtbl).CreateSoundBuffer.unwrap_unchecked())(This, lpcDSBufferDesc, lplpDirectSoundBuffer, pUnkOuter) } // widl C wrapper
#[inline] // gen:44a97cdad89d
pub unsafe fn IDirectSound_Release(This: *mut IDirectSound) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:191db124750d
pub unsafe fn IDirectSound_SetCooperativeLevel(This: *mut IDirectSound, hwnd: HWND, dwLevel: DWORD) -> HRESULT { ((*(*This).lpVtbl).SetCooperativeLevel.unwrap_unchecked())(This, hwnd, dwLevel) } // widl C wrapper
#[inline] // gen:5b32dc7321b9
pub unsafe fn IPersistStream_GetClassID(This: *mut IPersistStream, pClassID: *mut CLSID) -> HRESULT { ((*(*This).lpVtbl).GetClassID.unwrap_unchecked())(This, pClassID) } // widl C wrapper
#[inline] // gen:13bcdecdceff
pub unsafe fn IPersistStream_Load(This: *mut IPersistStream, pStm: *mut IStream) -> HRESULT { ((*(*This).lpVtbl).Load.unwrap_unchecked())(This, pStm) } // widl C wrapper
#[inline] // gen:c8380c005683
pub unsafe fn IPersistStream_Release(This: *mut IPersistStream) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:1137c42638f3
pub unsafe fn IReferenceClock_GetTime(This: *mut IReferenceClock, pTime: *mut REFERENCE_TIME) -> HRESULT { ((*(*This).lpVtbl).GetTime.unwrap_unchecked())(This, pTime) } // widl C wrapper
#[inline] // gen:10d7957abd0b
pub unsafe fn IReferenceClock_Release(This: *mut IReferenceClock) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:0a1347f446dd
pub unsafe fn IStream_AddRef(This: *mut IStream) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:f65aad61261f
pub unsafe fn IStream_Clone(This: *mut IStream, ppstm: *mut *mut IStream) -> HRESULT { ((*(*This).lpVtbl).Clone.unwrap_unchecked())(This, ppstm) } // widl C wrapper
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
#[inline] // gen:aa234a85a98a
pub unsafe fn IUnknown_Release(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
pub type REFGUID = *const GUID; // gen:4c78e76f64d6
pub type REFIID = *const IID; // gen:c79168ffaea6
pub const S_FALSE: HRESULT = ((1) as HRESULT); // gen:b1b8213e7dac
pub const S_OK: HRESULT = ((0) as HRESULT); // gen:9969a2c48b97
pub type wine_rb_entry = rb_entry; // gen:50fa556f323c
pub type wine_rb_tree = rb_tree; // gen:edcab44af885
pub use crate::{GET_BE_DWORD, GET_BE_WORD, IsEqualCLSID, IsEqualIID, MAKEFOURCC, MAKE_IDTYPE, max, min, mmioFOURCC};
// ==== end SDK header macros ====

// wine/rbtree.h (sdk/lib/rust/winerbtree-rust), expanded against this island's rb_entry/rb_tree:
// performance.c keeps its channel blocks in one. Hand-written, outside the generated blocks.
winerbtree_rust::wine_rb_inlines!();
pub use winerbtree_rust::{RB_ENTRY_VALUE, WINE_RB_ENTRY_VALUE};

/// math.h `round`: half away from zero. msvcrt has no export, and `f64::round` is std-only.
/// `a - t` is exact below 2^52, so the comparison cannot misround a value like
/// 0.49999999999999994. (mfplat-rust carries the same body.)
pub fn round(x: f64) -> f64 {
    let a = if x < 0.0 { -x } else { x };
    if !(a < 4503599627370496.0) {
        return x; // NaN, infinity, or already integral
    }
    let t = (a as u64) as f64;
    let r = if a - t >= 0.5 { t + 1.0 } else { t };
    if x.is_sign_negative() { -r } else { r }
}

/// winnt.h's `RtlUlongByteSwap`, which GET_BE_DWORD expands to: an intrinsic on amd64/arm64
/// and an ntdll fastcall on i386 that this module does not import. The byte swap itself.
#[inline(always)]
pub fn RtlUlongByteSwap(x: u32) -> u32 {
    x.swap_bytes()
}
/// GET_BE_WORD's `RtlUshortByteSwap`: the same story. The resolver found byteswap-rust's
/// `#[no_mangle]` copy and declared it extern, but no user-mode DLL links that crate.
#[inline(always)]
pub fn RtlUshortByteSwap(x: u16) -> u16 {
    x.swap_bytes()
}
