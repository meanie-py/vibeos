//! vfatlib-rust prelude — the single import surface the translated modules use.
//! Bridges the bindgen `types` island and the translated C. Anything bindgen leaves out
//! (CRT, inlines, sibling-C externs, hand-transcribed consts) is declared here ONCE.
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

pub use crate::types::*;
pub use core::ffi::{c_char, c_int, c_long, c_short, c_uchar, c_uint, c_ushort, c_void};
// C's `size_t`: bindgen spells it `usize` inline, so no island carries the name the C uses.
pub type size_t = usize;
pub use core::ptr::{addr_of, addr_of_mut};

// ================= debug ======================================================================
// reactos/debug.h DPRINT/UNIMPLEMENTED — MACROS, never out-of-line fns
// (field manual §9.65: an out-of-line no-op is an optimization barrier). debug_macros.py
// rewrites C's bare `UNIMPLEMENTED;` to `UNIMPLEMENTED!()`, so the prelude must have it.
// DPRINT1 and UNIMPLEMENTED PRINT in this DBG=1 tree, kernel and user mode alike: it comes from
// win32macros-rust with the other macros.
#[macro_export] macro_rules! DPRINT  { ($($arg:tt)*) => { ::win32macros_rust::DBG_TYPECHECK!($($arg)*) }; }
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
pub use win32macros_rust::{ALIGN_UP, ARRAYSIZE, ARRAY_SIZE, ASSERT, C_ASSERT, CopyMemory, DBG_UNREFERENCED_LOCAL_VARIABLE, DPRINT1, DWLP_DLGPROC, DWLP_MSGRESULT, DWLP_USER, ERR_ON, FAILED_UNEXPECTEDLY, FIELD_OFFSET, FIXME_ON, GET_WHEEL_DELTA_WPARAM, GET_X_LPARAM, GET_Y_LPARAM, GetAValue, GetBValue, GetGValue, GetRValue, HIBYTE, HIWORD, HRESULT_FROM_WIN32, HandleToUlong, IDE_SET_ADVANCE_PIO_MODE, IDE_SET_DEFAULT_PIO_MODE, IDE_SET_MWDMA_MODE, IDE_SET_SWDMA_MODE, IDE_SET_UDMA_MODE, INVALID_HANDLE_VALUE, IS_INTRESOURCE, InitializeObjectAttributes, IntToPtr, InterlockedCompareExchange, InterlockedDecrement, InterlockedExchange, InterlockedIncrement, IsContainerPartition, IsEqualGUID, IsFTPartition, IsRecognizedPartition, LANGIDFROMLCID, LOBYTE, LOWORD, LongToHandle, LongToPtr, MAKEINTATOM, MAKEINTRESOURCEA, MAKEINTRESOURCEW, MAKELANGID, MAKELCID, MAKELONG, MAKEWORD, MoveMemory, PAGE_ROUND_UP, PRIMARYLANGID, PtrToInt, PtrToLong, PtrToUint, PtrToUlong, RGB, RGBA, RTL_CONSTANT_STRING, RTL_CONTAINS_FIELD, RTL_FIELD_SIZE, RTL_NUMBER_OF, RTL_NUMBER_OF_FIELD, RTL_SIZEOF_THROUGH_FIELD, RtlCopyMemory, RtlFillMemory, RtlGetProcessHeap, RtlMoveMemory, RtlZeroMemory, SORTIDFROMLCID, SRB_STATUS, SUBLANGID, TRACE_ON, UIntToPtr, ULongToHandle, ULongToPtr, UNICODE_NULL, UNIMPLEMENTED_DBGBREAK, UNREACHABLE, UNREFERENCED_PARAMETER, UintToPtr, UlongToHandle, UlongToPtr, WARN_ON, WINE_ERR, WINE_FIXME, WINE_TRACE, WINE_WARN, ZeroMemory, __HRESULT_FROM_WIN32, __p___argc, __p___argv, __p___wargv, __p__environ, __p__pgmptr, __p__wenviron, __p__wpgmptr, __wine_dprintf, __wine_is_debug_on, _countof, debugstr_a, debugstr_an, debugstr_guid, debugstr_w, debugstr_wn, heap_alloc, heap_alloc_zero, heap_calloc, heap_free, heap_realloc, iswalnum, iswalpha, iswcntrl, iswdigit, iswgraph, iswlower, iswprint, iswpunct, iswspace, iswupper, iswxdigit, wide_bytes, wine_dbgstr_a, wine_dbgstr_guid, wine_dbgstr_w};

// The island re-exports the base NT identity: pub use ntdll_sys::nt::*;

// <stdint.h>, for the vendored dosfstools functions' prototypes (update_free): the same
// width on every target, so a plain alias is exact.
pub type uint32_t = u32;

// ==== port resolve: tree consensus (generated -- re-run `rustconv port resolve`) ====
pub const FAT_12: FAT_TYPE = FAT_TYPE_FAT_12; // island enum
pub const FAT_16: FAT_TYPE = FAT_TYPE_FAT_16; // island enum
pub const FAT_32: FAT_TYPE = FAT_TYPE_FAT_32; // island enum
pub const FAT_UNKNOWN: FAT_TYPE = FAT_TYPE_FAT_UNKNOWN; // island enum
pub const FILE_GENERIC_READ: u32 = 1179785; // apphelp-rust/src/prelude.rs
pub const FILE_GENERIC_WRITE: u32 = 1179926; // apphelp-rust/src/prelude.rs
pub const FSCTL_DISMOUNT_VOLUME: ULONG = 0x00090020; // diskpart-rust/src/prelude.rs
pub const FSCTL_LOCK_VOLUME: ULONG = 0x00090018; // diskpart-rust/src/prelude.rs
pub const FSCTL_UNLOCK_VOLUME: ULONG = 0x0009001c; // diskpart-rust/src/prelude.rs
pub const IOCTL_DISK_GET_DRIVE_GEOMETRY: u32 = 0x00070000; // diskpart-rust/src/prelude.rs
pub const IOCTL_DISK_GET_PARTITION_INFO_EX: u32 = 0x00070048; // setuplib-rust/src/prelude.rs
pub const OUTPUT: CALLBACKCOMMAND = CALLBACKCOMMAND_OUTPUT; // island enum
pub const PROGRESS: CALLBACKCOMMAND = CALLBACKCOMMAND_PROGRESS; // island enum
pub const VOLUMEINUSE: CALLBACKCOMMAND = CALLBACKCOMMAND_VOLUMEINUSE; // island enum
pub const fdt_drop: FD_TYPE = FD_TYPE_fdt_drop; // island enum
pub const fdt_undelete: FD_TYPE = FD_TYPE_fdt_undelete; // island enum
extern "C" {
    pub fn _vsnprintf(buf: *mut c_char, count: usize, format: *const c_char, args: *mut c_char) -> c_int; // dhcpcsvc-rust/src/prelude.rs
}
// ==== end port resolve ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};
pub use conutils_h::{AnsiText, Binary, CON_STREAM, CON_STREAM_MODE, CON_WRITE_FUNC, ConInitStdStreams, ConInitStdStreamsAndMode, ConMsgPrintf, ConMsgPuts, ConPrintf, ConPrintfV, ConPuts, ConResMsgPrintf, ConResMsgPrintfEx, ConResPrintf, ConResPrintfEx, ConResPrintfV, ConResPuts, ConResPutsEx, ConSetThreadUILanguage, ConStdStreamsSetCacheCodePage, ConStreamGetOSHandle, ConStreamInit, ConStreamInitEx, ConStreamSetCacheCodePage, ConStreamSetMode, ConStreamSetOSHandle, ConStreamWrite, ConWrite, INVALID_CP, K32LoadStringW, PCON_STREAM, StdErr, StdIn, StdOut, UTF16Text, UTF8Text, WideText, csStdErr, csStdIn, csStdOut};

// ==== port facts: constants evaluated by clang from the C headers (generated -- `rustconv port resolve`) ====
pub const FSCHECK_INTERACTIVE: i32 = 1; // clang, vfatlib.c
pub const FSCHECK_LIST_FILES: i32 = 2; // clang, vfatlib.c
pub const FSCHECK_READ_WRITE: i32 = 0x10; // clang, vfatlib.c
pub const FSCHECK_VERBOSE: i32 = 4; // clang, vfatlib.c
// ==== end port facts ====

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// ==== end port local types ====

// ==== port externs: C functions declared outside the island -- c2rust signature, clang calling convention (generated -- `rustconv port resolve`) ====
extern "C" {
    pub fn file_unused(); // vfatlib.c
    pub fn fix_bad(fs: *mut DOS_FS); // vfatlib.c
    pub fn fs_changed() -> ::core::ffi::c_int; // vfatlib.c
    pub fn fs_close(write: ::core::ffi::c_int) -> ::core::ffi::c_int; // vfatlib.c
    pub fn fs_dismount(); // vfatlib.c
    pub fn fs_flush(state_byte: i32) -> NTSTATUS; // vendor/dosfstools/io.c
    pub fn fs_finish() -> NTSTATUS; // vendor/dosfstools/io.c
    pub fn fs_marked() -> i32; // vendor/dosfstools/io.c
    pub fn fs_forget(); // vendor/dosfstools/io.c
    pub fn fs_stop_writes(Stop: BOOLEAN) -> NTSTATUS; // vendor/dosfstools/io.c
    pub fn fs_read(pos: i64, size: i32, data: *mut core::ffi::c_void);
    pub fn fs_write(pos: i64, size: i32, data: *mut core::ffi::c_void);
    pub fn fs_safe(on: i32); // vendor/dosfstools/io.c
    pub fn fs_risky() -> i32; // vendor/dosfstools/io.c
    pub fn fs_changed_from(pos: i64) -> i32; // vendor/dosfstools/io.c
    pub fn fs_isdirty() -> BOOLEAN; // vfatlib.c
    pub fn fs_lock(LockVolume: BOOLEAN) -> NTSTATUS; // vfatlib.c
    pub fn fs_open(DriveRoot: PUNICODE_STRING, read_write: ::core::ffi::c_int) -> NTSTATUS; // vfatlib.c
    pub fn get_key(
        valid: *const ::core::ffi::c_char,
        prompt: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_char; // vfatlib.c
    pub fn qfree(root: *mut *mut ::core::ffi::c_void); // vfatlib.c
    pub fn read_boot(fs: *mut DOS_FS); // vfatlib.c
    pub fn read_fat(fs: *mut DOS_FS); // vfatlib.c
    pub fn reclaim_file(fs: *mut DOS_FS); // vfatlib.c
    pub fn reclaim_free(fs: *mut DOS_FS); // vfatlib.c
    pub fn scan_root(fs: *mut DOS_FS) -> ::core::ffi::c_int; // vfatlib.c
    pub fn update_free(fs: *mut DOS_FS) -> uint32_t; // vfatlib.c
}
// ==== end port externs ====

// ==== port macros: SDK header macros, lowered from the preprocessor's own expansion (generated -- re-run `rustconv port macros`) ====
#[macro_export] macro_rules! va_end { ($p0:expr $(,)?) => { __builtin_va_end((($p0) as _)) }; }
#[macro_export] macro_rules! va_start { ($p0:expr, $p1:expr $(,)?) => { __builtin_va_start((($p0) as _), (($p1) as _)) }; }
pub const STATUS_DISK_CORRUPT_ERROR: NTSTATUS = 0xc0000032usize as NTSTATUS;
pub use crate::{va_end, va_start};
// ==== end SDK header macros ====

// ==== port variadic: C-variadic entry points, va_entry! thunks in the crate's src/va_entries.rs (generated -- `rustconv port integrate`) ====
extern "C" {
    pub fn VfatPrint(Format: PCHAR, ...);
}
// ==== end port variadic ====

pub use crate::vfatlib::vfatlib::run_guarded;
