//! winmm-rust prelude — the single import surface the translated modules use.
//! Bridges the bindgen `types` island and the translated C. Anything bindgen leaves out
//! (CRT, inlines, sibling-C externs, hand-transcribed consts) is declared here ONCE.
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

pub use crate::types::*;
pub use core::ffi::{c_char, c_int, c_long, c_short, c_uchar, c_uint, c_ulong, c_ushort, c_void};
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
pub const SND_ALIAS_SYSTEMDEFAULT: DWORD = 0x4453; // mmsys-rust/src/prelude.rs // gen:8ea9a8374015
pub const __WINE_DBCL_ERR: __wine_debug_class = 1; // appwiz-rust/src/prelude.rs // gen:dac17581090a
pub const __WINE_DBCL_FIXME: __wine_debug_class = 0; // comctl32-rust/src/prelude.rs // gen:2780c6213b17
pub const __WINE_DBCL_TRACE: __wine_debug_class = 3; // activeds-rust/src/prelude.rs // gen:845fcd2ce5ae
pub const __WINE_DBCL_WARN: __wine_debug_class = 2; // appwiz-rust/src/prelude.rs // gen:c0e447c40572
extern "C" {
    pub fn _wcsicmp(s1: *const u16, s2: *const u16) -> i32; // acppage-rust/src/prelude.rs // gen:f10f403758d0
    pub fn abs(x: i32) -> i32; // charmap-rust/src/prelude.rs // gen:0d23679e353a
    pub fn toupper(c: i32) -> i32; // apphelp-rust/src/prelude.rs // gen:0bc5a45681e8
}
extern "system" {
    pub fn CloseHandle(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:4a43278b42fd
    pub fn CreateEventW( arg1: LPSECURITY_ATTRIBUTES, bManualReset: BOOL, bInitialState: BOOL, lpName: LPCWSTR, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:f162982b6326
    pub fn CreateThread( arg1: LPSECURITY_ATTRIBUTES, arg2: DWORD, arg3: LPTHREAD_START_ROUTINE, arg4: PVOID, arg5: DWORD, arg6: PDWORD, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:29214eec4ab3
    pub fn DeleteCriticalSection(arg1: PCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:7893eb6ab4e4
    pub fn DisableThreadLibraryCalls(arg1: HMODULE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:111127023c7f
    pub fn DispatchMessageA(arg1: *const MSG) -> LRESULT; // aclui-rust/src/types_i386.rs // gen:f1ecec59e2dd
    pub fn EnterCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:b4d73724c7aa
    pub fn ExitThread(dwExitCode: DWORD) -> !; // aclui-rust/src/types_i386.rs // gen:dfc71fcd54d1
    pub fn ExpandEnvironmentStringsForUserW( arg1: HANDLE, arg2: LPCWSTR, arg3: LPWSTR, arg4: DWORD, ) -> BOOL; // syssetup-rust/src/types_i386.rs // gen:fd6a08b6b86b
    pub fn ExpandEnvironmentStringsW(arg1: LPCWSTR, arg2: LPWSTR, arg3: DWORD) -> DWORD; // aclui-rust/src/types_i386.rs // gen:5d86047a10cc
    pub fn FindResourceW(arg1: HMODULE, arg2: LPCWSTR, arg3: LPCWSTR) -> HRSRC; // aclui-rust/src/types_i386.rs // gen:dfe1c91ccd15
    pub fn FreeLibrary(arg1: HMODULE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:fcc80d36382e
    pub fn FreeResource(arg1: HGLOBAL) -> BOOL; // aclui-rust/src/types_i386.rs // gen:304c3df78c3d
    pub fn GetCurrentThread() -> HANDLE; // aclui-rust/src/types_i386.rs // gen:dde70d52bf8b
    pub fn GetCurrentThreadId() -> DWORD; // aclui-rust/src/types_i386.rs // gen:b82f9257e472
    pub fn GetFileAttributesA(lpFileName: LPCSTR) -> DWORD; // aclui-rust/src/types_i386.rs // gen:c3caa0621a20
    pub fn GetFileSize(arg1: HANDLE, arg2: PDWORD) -> DWORD; // aclui-rust/src/types_i386.rs // gen:8fafee364f22
    pub fn GetFullPathNameA(arg1: LPCSTR, arg2: DWORD, arg3: LPSTR, arg4: *mut LPSTR) -> DWORD; // aclui-rust/src/types_i386.rs // gen:77233b22cdee
    pub fn GetLastError() -> DWORD; // aclui-rust/src/types_i386.rs // gen:50e246193424
    pub fn GetMessageA(arg1: LPMSG, arg2: HWND, arg3: UINT, arg4: UINT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:dcd3bd111111
    pub fn GetModuleFileNameW(hModule: HINSTANCE, lpFilename: LPWSTR, nSize: DWORD) -> DWORD; // aclui-rust/src/types_i386.rs // gen:43bdbe105f12
    pub fn GetModuleHandleA(arg1: LPCSTR) -> HMODULE; // aclui-rust/src/types_i386.rs // gen:f6b080237bcc
    pub fn GetPrivateProfileStringW( lpAppName: LPCWSTR, lpKeyName: LPCWSTR, lpDefault: LPCWSTR, lpReturnedString: LPWSTR, nSize: DWORD, lpFileName: LPCWSTR, ) -> DWORD; // aclui-rust/src/types_i386.rs // gen:e751495e0765
    pub fn GetProcAddress(arg1: HINSTANCE, arg2: LPCSTR) -> FARPROC; // aclui-rust/src/types_i386.rs // gen:2f213353c565
    pub fn GetProcessHeap() -> HANDLE; // aclui-rust/src/types_i386.rs // gen:8b50fa1e44f3
    pub fn GetProfileStringW( lpAppName: LPCWSTR, lpKeyName: LPCWSTR, lpDefault: LPCWSTR, lpReturnedString: LPWSTR, nSize: DWORD, ) -> DWORD; // aclui-rust/src/types_i386.rs // gen:23688e4ce6cd
    pub fn GetTickCount() -> DWORD; // aclui-rust/src/types_i386.rs // gen:f624a448a1f6
    pub fn HeapAlloc(arg1: HANDLE, arg2: DWORD, arg3: SIZE_T) -> PVOID; // aclui-rust/src/types_i386.rs // gen:3aaa7317691b
    pub fn HeapFree(arg1: HANDLE, arg2: DWORD, arg3: PVOID) -> BOOL; // aclui-rust/src/types_i386.rs // gen:cd40b76d9b6b
    pub fn HeapReAlloc(arg1: HANDLE, arg2: DWORD, arg3: PVOID, arg4: SIZE_T) -> PVOID; // aclui-rust/src/types_i386.rs // gen:13245079d396
    pub fn InitializeCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:4cc9a88dd118
    pub fn IsWindow(arg1: HWND) -> BOOL; // aclui-rust/src/types_i386.rs // gen:40af86961eab
    pub fn KillTimer(arg1: HWND, arg2: UINT_PTR) -> BOOL; // aclui-rust/src/types_i386.rs // gen:ba76aa7174f9
    pub fn LeaveCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:d32c25758174
    pub fn LoadLibraryW(arg1: LPCWSTR) -> HINSTANCE; // aclui-rust/src/types_i386.rs // gen:5bdbdeebfcb7
    pub fn LoadResource(arg1: HINSTANCE, arg2: HRSRC) -> HGLOBAL; // aclui-rust/src/types_i386.rs // gen:d8e6509045a9
    pub fn LoadStringW( hInstance: HINSTANCE, uID: UINT, lpBuffer: LPWSTR, cchBufferMax: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:cb1bdfb02278
    pub fn LockResource(arg1: HGLOBAL) -> PVOID; // aclui-rust/src/types_i386.rs // gen:052ec03930d2
    pub fn MoveFileA(arg1: LPCSTR, arg2: LPCSTR) -> BOOL; // aclui-rust/src/types_i386.rs // gen:2aabc3b20326
    pub fn MsgWaitForMultipleObjects( nCount: DWORD, pHandles: *const HANDLE, fWaitAll: BOOL, dwMilliseconds: DWORD, dwWakeMask: DWORD, ) -> DWORD; // aclui-rust/src/types_i386.rs // gen:a80b34e695dd
    pub fn MultiByteToWideChar( arg1: UINT, arg2: DWORD, arg3: LPCSTR, arg4: ::core::ffi::c_int, arg5: LPWSTR, arg6: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:364345b52ec2
    pub fn OpenFile(arg1: LPCSTR, arg2: LPOFSTRUCT, arg3: UINT) -> HFILE; // aclui-rust/src/types_i386.rs // gen:0cb52dd821b0
    pub fn OpenThreadToken(arg1: HANDLE, arg2: DWORD, arg3: BOOL, arg4: PHANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:75794f5c2124
    pub fn PeekMessageA(arg1: LPMSG, arg2: HWND, arg3: UINT, arg4: UINT, arg5: UINT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:05cb6858b4ef
    pub fn PostMessageA(arg1: HWND, arg2: UINT, arg3: WPARAM, arg4: LPARAM) -> BOOL; // aclui-rust/src/types_i386.rs // gen:c9ba73dccf64
    pub fn PostMessageW(arg1: HWND, arg2: UINT, arg3: WPARAM, arg4: LPARAM) -> BOOL; // aclui-rust/src/types_i386.rs // gen:0a9a5cfcc4a2
    pub fn PostThreadMessageA(arg1: DWORD, arg2: UINT, arg3: WPARAM, arg4: LPARAM) -> BOOL; // aclui-rust/src/types_i386.rs // gen:97cbfb5e85b6
    pub fn PostThreadMessageW(arg1: DWORD, arg2: UINT, arg3: WPARAM, arg4: LPARAM) -> BOOL; // aclui-rust/src/types_i386.rs // gen:715d31b9109d
    pub fn PulseEvent(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:5a0c06ed9389
    pub fn QueryPerformanceCounter(arg1: PLARGE_INTEGER) -> BOOL; // aclui-rust/src/types_i386.rs // gen:e1a525d90389
    pub fn QueryPerformanceFrequency(arg1: PLARGE_INTEGER) -> BOOL; // aclui-rust/src/types_i386.rs // gen:9475484b8364
    pub fn RegCloseKey(hKey: HKEY) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:d83c13224bef
    pub fn RegOpenCurrentUser(arg1: REGSAM, arg2: PHKEY) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:ddab59fecc99
    pub fn RegOpenKeyA(arg1: HKEY, arg2: LPCSTR, arg3: PHKEY) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:86e841a4c587
    pub fn RegOpenKeyExW( arg1: HKEY, arg2: LPCWSTR, arg3: DWORD, arg4: REGSAM, arg5: PHKEY, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:a5045db5aff0
    pub fn RegOpenKeyW(arg1: HKEY, arg2: LPCWSTR, arg3: PHKEY) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:e1e8c8c8bfe6
    pub fn RegQueryValueExW( hKey: HKEY, lpValueName: LPCWSTR, lpReserved: LPDWORD, lpType: LPDWORD, lpData: LPBYTE, lpcbData: LPDWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:cef016468a4f
    pub fn ResetEvent(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:f83aa24fa569
    pub fn ResumeThread(arg1: HANDLE) -> DWORD; // aclui-rust/src/types_i386.rs // gen:6b2822824bd9
    pub fn SearchPathW( lpPath: LPCWSTR, lpFileName: LPCWSTR, lpExtension: LPCWSTR, nBufferLength: DWORD, lpBuffer: LPWSTR, lpFilePart: *mut LPWSTR, ) -> DWORD; // aclui-rust/src/types_i386.rs // gen:48975d036414
    pub fn SendMessageA(arg1: HWND, arg2: UINT, arg3: WPARAM, arg4: LPARAM) -> LRESULT; // aclui-rust/src/types_i386.rs // gen:29a0929ed8ee
    pub fn SetEvent(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:198f85e2baee
    pub fn SetThreadPriority(arg1: HANDLE, arg2: ::core::ffi::c_int) -> BOOL; // aclui-rust/src/types_i386.rs // gen:ebf7fb351df2
    pub fn SetTimer(arg1: HWND, arg2: UINT_PTR, arg3: UINT, arg4: TIMERPROC) -> UINT_PTR; // aclui-rust/src/types_i386.rs // gen:4ec7a1ac58ac
    pub fn Sleep(arg1: DWORD); // aclui-rust/src/types_i386.rs // gen:7db6e72c3950
    pub fn SuspendThread(arg1: HANDLE) -> DWORD; // aclui-rust/src/types_i386.rs // gen:f015a8cdecde
    pub fn WaitForSingleObject(hHandle: HANDLE, dwMilliseconds: DWORD) -> DWORD; // aclui-rust/src/types_i386.rs // gen:0d4f240a125e
    pub fn WideCharToMultiByte( arg1: UINT, arg2: DWORD, arg3: LPCWSTR, arg4: ::core::ffi::c_int, arg5: LPSTR, arg6: ::core::ffi::c_int, arg7: LPCSTR, arg8: LPBOOL, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:0e129f7cfff2
    pub fn _hwrite( hFile: HFILE, lpBuffer: LPCCH, lBytes: ::core::ffi::c_long, ) -> ::core::ffi::c_long; // aclui-rust/src/types_i386.rs // gen:2de6b4b66eeb
    pub fn _lclose(arg1: HFILE) -> HFILE; // aclui-rust/src/types_i386.rs // gen:8dd0bb056b76
    pub fn _llseek(arg1: HFILE, arg2: LONG, arg3: ::core::ffi::c_int) -> LONG; // aclui-rust/src/types_i386.rs // gen:502082f4dba8
    pub fn _lread(hFile: HFILE, lpBuffer: LPVOID, uBytes: UINT) -> UINT; // aclui-rust/src/types_i386.rs // gen:584fca605ae1
    pub fn lstrcpynA(arg1: LPSTR, arg2: LPCSTR, arg3: ::core::ffi::c_int) -> LPSTR; // aclui-rust/src/types_i386.rs // gen:dcf787d63821
    pub fn lstrcpynW(arg1: LPWSTR, arg2: LPCWSTR, arg3: ::core::ffi::c_int) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:0abd4a9770ae
    pub fn lstrlenW(arg1: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:244f3df56f54
}
// ==== end port resolve ====

// ==== port resolve: cross-TU definitions (generated) ====
pub use crate::winmm::registry::LoadRegistryMMEDrivers;
pub use crate::winmm::winmm::WINMM_CheckForMMSystem;
pub use crate::winmm::winmm::WINMM_ErrorToString;
pub use crate::winmm::winmm::waveOutClose;
pub use crate::winmm::winmm::waveOutOpen;
pub use crate::winmm::winmm::waveOutPrepareHeader;
pub use crate::winmm::winmm::waveOutReset;
pub use crate::winmm::winmm::waveOutUnprepareHeader;
pub use crate::winmm::winmm::waveOutWrite;
// ==== end cross-TU definitions ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, RtlUnicodeStringPrintf, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbLengthW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfExW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};
pub use conutils_h::{AnsiText, Binary, CON_STREAM, CON_STREAM_MODE, CON_WRITE_FUNC, ConInitStdStreams, ConInitStdStreamsAndMode, ConMsgPrintf, ConMsgPuts, ConPrintf, ConPrintfV, ConPuts, ConResMsgPrintf, ConResMsgPrintfEx, ConResPrintf, ConResPrintfEx, ConResPrintfV, ConResPuts, ConResPutsEx, ConSetThreadUILanguage, ConStdStreamsSetCacheCodePage, ConStreamGetOSHandle, ConStreamInit, ConStreamInitEx, ConStreamSetCacheCodePage, ConStreamSetMode, ConStreamSetOSHandle, ConStreamWrite, ConWrite, INVALID_CP, K32LoadStringW, PCON_STREAM, StdErr, StdIn, StdOut, UTF16Text, UTF8Text, WideText, csStdErr, csStdIn, csStdOut};

// ==== port facts: constants evaluated by clang from the C headers (generated -- `rustconv port resolve`) ====
pub const MEVT_COMMENT: BYTE = 0x82; // clang, winmm.c
pub const MEVT_LONGMSG: BYTE = 0x80; // clang, winmm.c
pub const MEVT_VERSION: BYTE = 0x84; // clang, winmm.c
pub const SND_ALIAS_SYSTEMASTERISK: DWORD = 0x2A53; // clang, playsound.c
pub const SND_ALIAS_SYSTEMEXCLAMATION: DWORD = 0x2153; // clang, playsound.c
pub const SND_ALIAS_SYSTEMEXIT: DWORD = 0x4553; // clang, playsound.c
pub const SND_ALIAS_SYSTEMHAND: DWORD = 0x4853; // clang, playsound.c
pub const SND_ALIAS_SYSTEMQUESTION: DWORD = 0x3F53; // clang, playsound.c
pub const SND_ALIAS_SYSTEMSTART: DWORD = 0x5353; // clang, playsound.c
pub const SND_ALIAS_SYSTEMWELCOME: DWORD = 0x5753; // clang, playsound.c
// ==== end port facts ====

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// tagWINE_JOYSTICK: c2rust, joystick.c
#[derive(Copy, Clone)]
#[repr(C)]
pub struct tagWINE_JOYSTICK {
    pub ji: JOYINFO,
    pub hCapture: HWND,
    pub wTimer: UINT,
    pub threshold: DWORD,
    pub bChanged: BOOL,
    pub hDriver: HDRVR,
}
// tagWINE_LLTYPE: c2rust, lolvldrv.c
#[derive(Copy, Clone)]
#[repr(C)]
pub struct tagWINE_LLTYPE {
    pub typestr: LPCSTR,
    pub bSupportMapper: BOOL,
    pub wMaxId: UINT,
    pub lpMlds: LPWINE_MLD,
    pub nMapper: ::core::ffi::c_int,
}
// ==== end port local types ====

// ==== port externs: C functions declared outside the island -- c2rust signature, clang calling convention (generated -- `rustconv port resolve`) ====
extern "C" {
    pub fn _stricmp(
        _Str1: *const ::core::ffi::c_char,
        _Str2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int; // registry.c
    pub fn _strnicmp(
        _Str1: *const ::core::ffi::c_char,
        _Str2: *const ::core::ffi::c_char,
        _MaxCount: size_t,
    ) -> ::core::ffi::c_int; // registry.c
    pub fn ros_dbg_log(
        cls: __wine_debug_class,
        ch: *mut __wine_debug_channel,
        file: *const ::core::ffi::c_char,
        func: *const ::core::ffi::c_char,
        line: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int; // driver.c
    pub fn sprintf(
        _Dest: *mut ::core::ffi::c_char,
        _Format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int; // mci.c
    pub fn strcmp(
        _Str1: *const ::core::ffi::c_char,
        _Str2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int; // lolvldrv.c
    pub fn strcpy(
        _Dest: *mut ::core::ffi::c_char,
        _Source: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char; // lolvldrv.c
    pub fn strlen(_Str: *const ::core::ffi::c_char) -> size_t; // lolvldrv.c
    pub fn strrchr(
        _Str: *const ::core::ffi::c_char,
        _Ch: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char; // mmio.c
}
extern "system" {
    pub fn RegEnumValueA(
        hKey: HKEY,
        dwIndex: DWORD,
        lpValueName: LPSTR,
        lpcchValueName: LPDWORD,
        lpReserved: LPDWORD,
        lpType: LPDWORD,
        lpData: LPBYTE,
        lpcbData: LPDWORD,
    ) -> LSTATUS; // registry.c
}
pub use crate::prelude::RegEnumValueA as RegEnumValue; // sdk alias
// ==== end port externs ====

// ==== port resolve: wine debug channels (generated) ====
pub type __wine_debug_class = ::core::ffi::c_int; // enum, wine/debug.h
#[repr(C)]
pub struct __wine_debug_channel { // wine/debug.h
    pub flags: ::core::ffi::c_uchar,
    pub name: [::core::ffi::c_char; 15],
}
pub static mut __wine_dbch_driver: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x64\x72\x69\x76\x65\x72\x00\x00\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch___default: *mut __wine_debug_channel =
    unsafe { &raw mut __wine_dbch_driver };
// ==== end wine debug channels ====

// ==== winmm header values (mmsystem.h / winbase.h / winreg.h / wine/unicode.h) ====
pub const HKEY_LOCAL_MACHINE: HKEY = 0x8000_0002u32 as i32 as isize as HKEY; // psdk/winreg.h
pub const HFILE_ERROR: HFILE = -1; // psdk/winbase.h: ((HFILE)-1), typedef int HFILE
pub const INVALID_FILE_ATTRIBUTES: DWORD = 0xFFFF_FFFF; // ((DWORD)-1)
pub const WAVE_MAPPER: UINT = 0xFFFF_FFFF; // psdk/mmsystem.h: ((UINT)-1)
pub const MCI_ALL_DEVICE_ID: MCIDEVICEID = 0xFFFF_FFFF; // psdk/mmsystem.h: ((MCIDEVICEID)-1), MCIDEVICEID = UINT
pub const FOURCC_RIFF: DWORD = 0x4646_4952; // mmioFOURCC('R','I','F','F')
pub const FOURCC_LIST: DWORD = 0x5453_494C; // mmioFOURCC('L','I','S','T')
pub const FOURCC_DOS: DWORD = 0x2053_4F44; // mmioFOURCC('D','O','S',' ')
pub const FOURCC_MEM: DWORD = 0x204D_454D; // mmioFOURCC('M','E','M',' ')
// psdk/mmsystem.h: #define mmioFOURCC(c0,c1,c2,c3) MAKEFOURCC(c0,c1,c2,c3)
#[inline(always)]
pub const fn mmioFOURCC(c0: BYTE, c1: BYTE, c2: BYTE, c3: BYTE) -> DWORD {
    (c0 as DWORD) | ((c1 as DWORD) << 8) | ((c2 as DWORD) << 16) | ((c3 as DWORD) << 24)
}
pub const MEVT_F_SHORT: DWORD = 0; // psdk/mmsystem.h
pub const MEVT_F_LONG: DWORD = 0x8000_0000;
pub const MEVT_F_CALLBACK: DWORD = 0x4000_0000;
pub const MEVT_SHORTMSG: BYTE = 0;
pub const MEVT_TEMPO: BYTE = 1;
pub const MEVT_NOP: BYTE = 2;
// psdk/mmsystem.h: MEVT_EVENTTYPE(x) ((BYTE)(((x)>>24)&0xFF)), MEVT_EVENTPARM(x) ((DWORD)((x)&0xFFFFFFL))
#[inline(always)]
pub const fn MEVT_EVENTTYPE(x: DWORD) -> BYTE {
    ((x >> 24) & 0xFF) as BYTE
}
#[inline(always)]
pub const fn MEVT_EVENTPARM(x: DWORD) -> DWORD {
    (x & 0xFF_FFFF) as DWORD
}
// C min()/max() from psdk/minwindef.h, as in the sibling preludes.
pub fn min<T: PartialOrd>(a: T, b: T) -> T {
    if a < b { a } else { b }
}
pub fn max<T: PartialOrd>(a: T, b: T) -> T {
    if a > b { a } else { b }
}
extern "C" {
    pub fn wcschr(s: *const u16, c: u16) -> *mut u16; // wide-char CRT
}
// wine/unicode.h: #define strchrW(s,c) wcschr((s),(c))
#[inline(always)]
pub unsafe fn strchrW(s: *const u16, c: u16) -> *mut u16 {
    wcschr(s, c)
}
// interlocked 64-bit (winbase.h), same signature as the sibling preludes.
#[inline(always)]
pub unsafe fn InterlockedCompareExchange64(target: *mut i64, exchange: i64, comparand: i64) -> i64 {
    use core::sync::atomic::{AtomicI64, Ordering::SeqCst};
    match (*(target as *const AtomicI64)).compare_exchange(comparand, exchange, SeqCst, SeqCst) {
        Ok(v) | Err(v) => v,
    }
}
// winuser.h: PM_QS_SENDMESSAGE is (QS_SENDMESSAGE << 16), QS_SENDMESSAGE = 64
pub const PM_QS_SENDMESSAGE: UINT = 64 << 16;
extern "system" {
    pub fn PeekMessageW(arg1: LPMSG, arg2: HWND, arg3: UINT, arg4: UINT, arg5: UINT) -> BOOL; // winuser.h, sibling preludes
}

// ==== winmm mci.c externs and header values (hand-written; sibling preludes' signatures) ====
extern "C" {
    pub fn wcsicmp(s1: *const u16, s2: *const u16) -> c_int;
    pub fn wcsnicmp(a: *const u16, b: *const u16, n: size_t) -> c_int;
    pub fn wcscmp(s1: *const u16, s2: *const u16) -> c_int;
    pub fn wcsrchr(s: *const u16, c: u16) -> *mut u16;
    pub fn wcsstr(s: *const u16, sub: *const u16) -> *mut u16;
    pub fn wcstoul(s: *const u16, end: *mut *mut u16, base: c_int) -> c_ulong;
    // The C's count-form `swprintf(buf, n, fmt, ...)` is a static inline in <stdio.h> over
    // `_vsnwprintf`; msvcrt's EXPORTED `swprintf` is the legacy `(buf, fmt, ...)`, which
    // would read `count` as the format pointer.
    #[link_name = "_snwprintf"]
    pub fn swprintf(buffer: *mut u16, count: size_t, format: *const u16, ...) -> c_int;
    pub fn wine_dbg_sprintf(format: *const c_char, ...) -> *const c_char;
    pub fn __wine_dbg_get_channel_flags(channel: *mut __wine_debug_channel) -> c_uchar;
}
extern "system" {
    pub fn CharUpperW(lpsz: LPWSTR) -> LPWSTR;
    pub fn CharLowerW(lpsz: LPWSTR) -> LPWSTR;
    pub fn lstrcpyW(lpString1: LPWSTR, lpString2: LPCWSTR) -> LPWSTR;
    pub fn LoadStringA(hInstance: HINSTANCE, uID: UINT, lpBuffer: LPSTR, cchBufferMax: c_int) -> c_int;
    pub fn MessageBoxA(hWnd: HWND, lpText: LPCSTR, lpCaption: LPCSTR, uType: UINT) -> c_int;
    pub fn GetDriveTypeW(lpRootPathName: LPCWSTR) -> UINT;
    pub fn GetActiveWindow() -> HWND;
    pub fn GetAsyncKeyState(vKey: c_int) -> SHORT;
    pub fn RegEnumKeyExW(
        hKey: HKEY,
        dwIndex: DWORD,
        lpName: LPWSTR,
        lpcchName: LPDWORD,
        lpReserved: LPDWORD,
        lpClass: LPWSTR,
        lpcchClass: LPDWORD,
        lpftLastWriteTime: PFILETIME,
    ) -> LSTATUS;
    pub fn RegQueryInfoKeyW(
        hKey: HKEY,
        lpClass: LPWSTR,
        lpcchClass: LPDWORD,
        lpReserved: LPDWORD,
        lpcSubKeys: LPDWORD,
        lpcbMaxSubKeyLen: LPDWORD,
        lpcbMaxClassLen: LPDWORD,
        lpcValues: LPDWORD,
        lpcbMaxValueNameLen: LPDWORD,
        lpcbMaxValueLen: LPDWORD,
        lpcbSecurityDescriptor: LPDWORD,
        lpftLastWriteTime: PFILETIME,
    ) -> LSTATUS;
}
// winbase.h / winuser.h / wine/wownt32.h / psdk/mmddk.h values
pub const RT_RCDATA: ULONG_PTR = 10; // winuser.h: MAKEINTRESOURCE(10)
// mci.c: #define WINE_MCIDRIVER_SUPP (0xFFFF0000|MCI_OPEN_SHAREABLE|MCI_OPEN_ELEMENT|...)
pub const WINE_MCIDRIVER_SUPP: DWORD = 0xFFFF_0000
    | MCI_OPEN_SHAREABLE
    | MCI_OPEN_ELEMENT
    | MCI_OPEN_ALIAS
    | MCI_OPEN_TYPE
    | MCI_OPEN_TYPE_ID
    | MCI_NOTIFY
    | MCI_WAIT;
// winerror.h: #define HRESULT_CODE(hr) ((hr) & 0xFFFF)
#[inline(always)]
pub const fn HRESULT_CODE(hr: DWORD) -> DWORD {
    hr & 0xFFFF
}
// wine/wownt32.h: HWND_16(h32) = LOWORD(h32), HWND_32(h16) = (HWND)(ULONG_PTR)(h16)
#[inline(always)]
pub fn HWND_16(h32: HWND) -> WORD {
    ((h32 as ULONG_PTR) & 0xFFFF) as WORD
}
#[inline(always)]
pub fn HWND_32(h16: WORD) -> HWND {
    (h16 as ULONG_PTR) as HWND
}
