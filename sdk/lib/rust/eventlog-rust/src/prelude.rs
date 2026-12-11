//! eventlog-rust prelude — the single import surface the translated modules use.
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
pub use win32macros_rust::{ALIGN_UP, ARRAYSIZE, ARRAY_SIZE, ASSERT, C_ASSERT, CopyMemory, DBG_UNREFERENCED_LOCAL_VARIABLE, DPRINT1, DWLP_DLGPROC, DWLP_MSGRESULT, DWLP_USER, FIELD_OFFSET, GET_WHEEL_DELTA_WPARAM, GET_X_LPARAM, GET_Y_LPARAM, GetAValue, GetBValue, GetGValue, GetRValue, HIBYTE, HIWORD, HandleToUlong, IDE_SET_ADVANCE_PIO_MODE, IDE_SET_DEFAULT_PIO_MODE, IDE_SET_MWDMA_MODE, IDE_SET_SWDMA_MODE, IDE_SET_UDMA_MODE, INVALID_HANDLE_VALUE, IS_INTRESOURCE, InitializeObjectAttributes, IntToPtr, InterlockedDecrement, InterlockedIncrement, IsContainerPartition, IsEqualGUID, IsFTPartition, IsRecognizedPartition, LANGIDFROMLCID, LOBYTE, LOWORD, LongToHandle, LongToPtr, MAKEINTATOM, MAKEINTRESOURCEA, MAKEINTRESOURCEW, MAKELANGID, MAKELCID, MAKELONG, MAKEWORD, MoveMemory, PAGE_ROUND_UP, PRIMARYLANGID, PtrToInt, PtrToLong, PtrToUint, PtrToUlong, RGB, RGBA, RTL_CONSTANT_STRING, RTL_CONTAINS_FIELD, RTL_FIELD_SIZE, RTL_NUMBER_OF, RTL_NUMBER_OF_FIELD, RTL_SIZEOF_THROUGH_FIELD, RtlCopyMemory, RtlFillMemory, RtlGetProcessHeap, RtlMoveMemory, RtlZeroMemory, SORTIDFROMLCID, SRB_STATUS, SUBLANGID, UIntToPtr, ULongToHandle, ULongToPtr, UNICODE_NULL, UNREFERENCED_PARAMETER, UintToPtr, UlongToHandle, UlongToPtr, ZeroMemory, _countof, debugstr_a, debugstr_an, debugstr_w, debugstr_wn, heap_alloc, heap_alloc_zero, heap_calloc, heap_free, heap_realloc, iswalnum, iswalpha, iswcntrl, iswdigit, iswgraph, iswlower, iswprint, iswpunct, iswspace, iswupper, iswxdigit, max, min, wide_bytes};

// The island re-exports the base NT identity: pub use ntdll_sys::nt::*;

// ==== port resolve: tree consensus (generated -- re-run `rustconv port resolve`) ====
pub const HKEY_LOCAL_MACHINE: HKEY = 0x8000_0002u32 as i32 as isize as HKEY; // console-rust/src/prelude.rs
pub const RPC_S_OK: RPC_STATUS = 0; // advapi32-rust/src/prelude.rs
pub const STATUS_INVALID_LEVEL: i32 = 0xC0000148u32 as i32; // classpnp-rust/src/glue.rs
extern "C" {
    pub fn _wcsicmp(s1: *const u16, s2: *const u16) -> i32; // inflib-rust/src/infcore.rs
    pub fn wcscpy(dst: *mut u16, src: *const u16) -> *mut u16; // advapi32-rust/src/prelude.rs
    pub fn wcslen(s: *const u16) -> usize; // access-rust/src/prelude.rs
}
extern "system" {
    pub fn CloseHandle(hObject: HANDLE) -> BOOL; // advapi32-rust/src/externs.rs
    pub fn CreateThread( arg1: LPSECURITY_ATTRIBUTES, arg2: DWORD, arg3: LPTHREAD_START_ROUTINE, arg4: PVOID, arg5: DWORD, arg6: PDWORD, ) -> HANDLE; // aclui-rust/src/types_amd64.rs
    pub fn DeleteCriticalSection(arg1: PCRITICAL_SECTION); // aclui-rust/src/types_amd64.rs
    pub fn ElfBackupFile(LogFile: *mut _EVTLOGFILE, BackupLogFile: *mut _EVTLOGFILE,) -> i32; // evtlib-rust/src/evtlib.rs
    pub fn ElfCloseFile(LogFile: *mut _EVTLOGFILE,); // evtlib-rust/src/evtlib.rs
    pub fn ElfCreateFile(LogFile: *mut _EVTLOGFILE, FileName: *mut UNICODE_STRING, FileSize: u32, MaxSize: u32, Retention: u32, CreateNew: u8, ReadOnly: u8, Allocate: PELF_ALLOCATE_ROUTINE, Free: PELF_FREE_ROUTINE, FileSetSize: PELF_FILE_SET_SIZE_ROUTINE, FileWrite: PELF_FILE_WRITE_ROUTINE, FileRead: PELF_FILE_READ_ROUTINE, FileFlush: PELF_FILE_FLUSH_ROUTINE,) -> i32; // evtlib-rust/src/evtlib.rs
    pub fn ElfFlushFile(LogFile: *mut _EVTLOGFILE,) -> i32; // evtlib-rust/src/evtlib.rs
    pub fn ElfGetCurrentRecord(LogFile: *mut _EVTLOGFILE,) -> u32; // evtlib-rust/src/evtlib.rs
    pub fn ElfGetFlags(LogFile: *mut _EVTLOGFILE,) -> u32; // evtlib-rust/src/evtlib.rs
    pub fn ElfGetOldestRecord(LogFile: *mut _EVTLOGFILE,) -> u32; // evtlib-rust/src/evtlib.rs
    pub fn ElfReCreateFile(LogFile: *mut _EVTLOGFILE,) -> i32; // evtlib-rust/src/evtlib.rs
    pub fn ElfReadRecord(LogFile: *mut _EVTLOGFILE, RecordNumber: u32, Record: *mut EVENTLOGRECORD, BufSize: usize, BytesRead: *mut usize, BytesNeeded: *mut usize,) -> i32; // evtlib-rust/src/evtlib.rs
    pub fn ElfWriteRecord(LogFile: *mut _EVTLOGFILE, Record: *mut EVENTLOGRECORD, BufSize: usize,) -> i32; // evtlib-rust/src/evtlib.rs
    pub fn EnterCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_amd64.rs
    pub fn ExpandEnvironmentStringsW(arg1: LPCWSTR, arg2: LPWSTR, arg3: DWORD) -> DWORD; // aclui-rust/src/types_amd64.rs
    pub fn GetComputerNameW(lpBuffer: LPWSTR, nSize: LPDWORD) -> BOOL; // aclui-rust/src/types_amd64.rs
    pub fn GetDriveTypeW(arg1: LPCWSTR) -> UINT; // aclui-rust/src/types_amd64.rs
    pub fn GetLastError() -> DWORD; // aclui-rust/src/types_amd64.rs
    pub fn GetProcessHeap() -> HANDLE; // aclui-rust/src/types_amd64.rs
    pub fn GetSystemWindowsDirectoryW(arg1: LPWSTR, arg2: UINT) -> UINT; // aclui-rust/src/types_amd64.rs
    pub fn GetVersionExW(arg1: LPOSVERSIONINFOW) -> BOOL; // aclui-rust/src/types_amd64.rs
    pub fn HeapAlloc(arg1: HANDLE, arg2: DWORD, arg3: SIZE_T) -> PVOID; // aclui-rust/src/types_amd64.rs
    pub fn HeapFree(hHeap: HANDLE, dwFlags: DWORD, lpMem: LPVOID) -> BOOL; // advapi32-rust/src/wine/security.rs
    pub fn HeapReAlloc(arg1: HANDLE, arg2: DWORD, arg3: PVOID, arg4: SIZE_T) -> PVOID; // aclui-rust/src/types_amd64.rs
    pub fn InitializeCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_amd64.rs
    pub fn LeaveCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_amd64.rs
    pub fn RegCloseKey(hKey: HKEY) -> LSTATUS; // desk-rust/src/types_amd64.rs
    pub fn RegEnumKeyExW( hKey: HKEY, dwIndex: DWORD, lpName: LPWSTR, lpcchName: LPDWORD, lpReserved: LPDWORD, lpClass: LPWSTR, lpcchClass: LPDWORD, lpftLastWriteTime: PFILETIME, ) -> LSTATUS; // desk-rust/src/types_amd64.rs
    pub fn RegOpenKeyExW( arg1: HKEY, arg2: LPCWSTR, arg3: DWORD, arg4: REGSAM, arg5: PHKEY, ) -> LSTATUS; // desk-rust/src/types_amd64.rs
    pub fn RegQueryInfoKeyW( hKey: HKEY, lpClass: LPWSTR, lpcchClass: LPDWORD, lpReserved: LPDWORD, lpcSubKeys: LPDWORD, lpcbMaxSubKeyLen: LPDWORD, lpcbMaxClassLen: LPDWORD, lpcValues: LPDWORD, lpcbMaxValueNameLen: LPDWORD, lpcbMaxValueLen: LPDWORD, lpcbSecurityDescriptor: LPDWORD, lpftLastWriteTime: PFILETIME, ) -> LSTATUS; // desk-rust/src/types_amd64.rs
    pub fn RegQueryValueExW( hKey: HKEY, lpValueName: LPCWSTR, lpReserved: LPDWORD, lpType: LPDWORD, lpData: LPBYTE, lpcbData: LPDWORD, ) -> LSTATUS; // desk-rust/src/types_amd64.rs
    pub fn RegSetValueExW( hKey: HKEY, lpValueName: LPCWSTR, Reserved: DWORD, dwType: DWORD, lpData: *const BYTE, cbData: DWORD, ) -> LSTATUS; // desk-rust/src/types_amd64.rs
    pub fn RegisterServiceCtrlHandlerExW( arg1: LPCWSTR, arg2: LPHANDLER_FUNCTION_EX, arg3: LPVOID, ) -> SERVICE_STATUS_HANDLE; // syssetup-rust/src/types_amd64.rs
    pub fn RpcMgmtStopServerListening(Binding: RPC_BINDING_HANDLE) -> RPC_STATUS; // browser-rust/src/prelude.rs
    pub fn RpcServerListen( MinimumCallThreads: ::core::ffi::c_uint, MaxCalls: ::core::ffi::c_uint, DontWait: ::core::ffi::c_uint, ) -> RPC_STATUS; // syssetup-rust/src/types_amd64.rs
    pub fn RpcServerRegisterIf( IfSpec: RPC_IF_HANDLE, MgrTypeUuid: *mut UUID, MgrEpv: *mut ::core::ffi::c_void, ) -> RPC_STATUS; // syssetup-rust/src/types_amd64.rs
    pub fn RpcServerUseProtseqEpW( Protseq: RPC_WSTR, MaxCalls: ::core::ffi::c_uint, Endpoint: RPC_WSTR, SecurityDescriptor: *mut ::core::ffi::c_void, ) -> RPC_STATUS; // syssetup-rust/src/types_amd64.rs
    pub fn SetServiceStatus(arg1: SERVICE_STATUS_HANDLE, arg2: LPSERVICE_STATUS) -> BOOL; // syssetup-rust/src/types_amd64.rs
}
// ==== end port resolve ====
pub use strsafe_rust::{StringCchPrintfExW, StringCchCopyExW, StringCbCopyNW, RtlStringCbPrintfA, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, StringCbCatW, StringCbCopyNExW, StringCbCopyW, StringCbPrintfExW, StringCbPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthW, StringCchPrintfW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};

// ==== port facts: constants evaluated by clang from the C headers (generated -- `rustconv port resolve`) ====
pub const STATUS_EVENTLOG_FILE_CORRUPT: NTSTATUS = 0xC000018E_u32 as NTSTATUS; // clang, file.c
pub const STATUS_LOG_FILE_FULL: NTSTATUS = 0xC0000188_u32 as NTSTATUS; // clang, file.c
pub const TAG_ELF: i32 = 0x20666C45; // clang, file.c
pub const TAG_ELF_BUF: i32 = 0x42666C45; // clang, file.c
// ==== end port facts ====

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// ==== end port local types ====

// ==== port externs: C functions declared outside the island -- c2rust signature, clang calling convention (generated -- `rustconv port resolve`) ====
extern "system" {
    pub fn StartServiceCtrlDispatcherW(_: *const SERVICE_TABLE_ENTRYW) -> BOOL; // eventlog.c
}
pub use crate::prelude::StartServiceCtrlDispatcherW as StartServiceCtrlDispatcher; // sdk alias
// ==== end port externs ====

// ==== port resolve: UNICODE TCHAR family (generated) ====
pub type TCHAR = WCHAR;
pub type PTCHAR = *mut WCHAR;
pub type TBYTE = WCHAR;
pub type PTBYTE = *mut WCHAR;
pub type LPTSTR = LPWSTR;
pub type LPCTSTR = LPCWSTR;
pub type PTSTR = LPWSTR;
pub type PCTSTR = LPCWSTR;
pub type LPTCH = LPWSTR;
pub type PTCH = LPWSTR;
// ==== end UNICODE TCHAR family ====

// ==== port resolve: cross-TU definitions (generated) ====
pub use crate::eventlog::eventsource::GetEventSourceByName;
pub use crate::eventlog::eventsource::InitEventSourceList;
pub use crate::eventlog::eventsource::LoadEventSources;
pub use crate::eventlog::file::LogfAllocAndBuildNewRecord;
pub use crate::eventlog::file::LogfBackupFile;
pub use crate::eventlog::file::LogfClearFile;
pub use crate::eventlog::file::LogfClose;
pub use crate::eventlog::file::LogfCloseAll;
pub use crate::eventlog::file::LogfCreate;
pub use crate::eventlog::file::LogfListInitialize;
pub use crate::eventlog::file::LogfListItemByIndex;
pub use crate::eventlog::file::LogfListItemByName;
pub use crate::eventlog::file::LogfListItemCount;
pub use crate::eventlog::file::LogfReadEvents;
pub use crate::eventlog::file::LogfReportEvent;
pub use crate::eventlog::file::LogfWriteRecord;
pub use crate::eventlog::logport::PortThreadRoutine;
pub use crate::eventlog::rpc::RpcThreadRoutine;
// ==== end cross-TU definitions ====

// ==== hand-ported module macros (outside the generated blocks) ===============================
// eventlog.h:23-24 / evtlib.h:31-35:
//   #define ROUND_DOWN(n, align) (((ULONG)n) & ~((align) - 1l))
//   #define ROUND_UP(n, align)   ROUND_DOWN(((ULONG)n) + (align) - 1, (align))
// Every call site passes a size_t `align` (sizeof), so C's usual arithmetic conversions widen the
// `(ULONG)n` to size_t and the result is size_t (SIZE_T, the island's spelling of it). `(ULONG)n` casts only the
// FIRST token of the unparenthesised argument in ROUND_UP, so the sum `+ align - 1` is NOT
// truncated to 32 bits -- matched here. Wrapping ops mirror C's unsigned arithmetic.
#[macro_export]
macro_rules! ROUND_DOWN {
    ($n:expr, $align:expr) => {{
        let align: $crate::types::SIZE_T = ($align) as $crate::types::SIZE_T;
        ((($n) as u32) as $crate::types::SIZE_T) & !align.wrapping_sub(1)
    }};
}
#[macro_export]
macro_rules! ROUND_UP {
    ($n:expr, $align:expr) => {{
        let align: $crate::types::SIZE_T = ($align) as $crate::types::SIZE_T;
        (((($n) as u32) as $crate::types::SIZE_T).wrapping_add(align).wrapping_sub(1)) & !align.wrapping_sub(1)
    }};
}
pub use crate::{ROUND_DOWN, ROUND_UP};

// eventlog.h:143 `static __inline void LogfFreeRecord(PEVENTLOGRECORD Record)` -- a header
// inline, so no object file defines it. Same body as the C.
#[inline]
pub unsafe fn LogfFreeRecord(Record: PEVENTLOGRECORD) {
    RtlFreeHeap(GetProcessHeap(), 0, Record as PVOID);
}

// ndk/rtlfuncs.h's RtlInitEmptyUnicodeString is FORCEINLINE: no DLL exports it, so the island's
// extern declaration of it is unresolvable at link time. The C's three stores.
pub unsafe fn RtlInitEmptyUnicodeString(UnicodeString: PUNICODE_STRING, Buffer: PWCHAR, BufferSize: USHORT) {
    (*UnicodeString).Length = 0;
    (*UnicodeString).MaximumLength = BufferSize;
    (*UnicodeString).Buffer = Buffer;
}
