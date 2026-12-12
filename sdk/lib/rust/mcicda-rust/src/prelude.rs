//! mcicda-rust prelude — the single import surface the translated modules use.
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
// `UNIMPLEMENTED;`), so the Wine prelude carries the ReactOS debug macros as well.
// reactos/debug.h DPRINT/UNIMPLEMENTED — MACROS, never out-of-line fns
// (field manual §9.65: an out-of-line no-op is an optimization barrier). debug_macros.py
// rewrites C's bare `UNIMPLEMENTED;` to `UNIMPLEMENTED!()`, so the prelude must have it.
// DPRINT1 and UNIMPLEMENTED PRINT in this DBG=1 tree, kernel and user mode alike: they come
// from win32macros-rust with the other macros. DPRINT is off, but its arguments still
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
pub use win32macros_rust::{ALIGN_UP, ARRAYSIZE, ARRAY_SIZE, ARRAY_SIZE_PACKED, ASSERT, C_ASSERT, CopyMemory, DBG_TYPECHECK, DBG_UNREFERENCED_LOCAL_VARIABLE, DECLARE_CONST_UNICODE_STRING, DPRINT1, DWLP_DLGPROC, DWLP_MSGRESULT, DWLP_USER, ERR_ON, FAILED_UNEXPECTEDLY, FD_SET, FD_ZERO, FIELD_OFFSET, FIXME_ON, GET_WHEEL_DELTA_WPARAM, GET_X_LPARAM, GET_Y_LPARAM, GetAValue, GetBValue, GetGValue, GetRValue, HIBYTE, HIWORD, HRESULT_FROM_WIN32, HandleToUlong, IDE_SET_ADVANCE_PIO_MODE, IDE_SET_DEFAULT_PIO_MODE, IDE_SET_MWDMA_MODE, IDE_SET_SWDMA_MODE, IDE_SET_UDMA_MODE, INVALID_HANDLE_VALUE, IS_INTRESOURCE, InitializeObjectAttributes, IntToPtr, InterlockedCompareExchange, InterlockedCompareExchangePointer, InterlockedDecrement, InterlockedDecrement64, InterlockedExchange, InterlockedExchangePointer, InterlockedIncrement, InterlockedIncrement64, IsContainerPartition, IsEqualGUID, IsFTPartition, IsRecognizedPartition, LANGIDFROMLCID, LOBYTE, LOWORD, LongToHandle, LongToPtr, MAKEINTATOM, MAKEINTRESOURCEA, MAKEINTRESOURCEW, MAKELANGID, MAKELCID, MAKELONG, MAKEWORD, MoveMemory, PAGE_ROUND_UP, PRIMARYLANGID, PtrToInt, PtrToLong, PtrToUint, PtrToUlong, RGB, RGBA, RTL_CONSTANT_STRING, RTL_CONTAINS_FIELD, RTL_FIELD_SIZE, RTL_NUMBER_OF, RTL_NUMBER_OF_FIELD, RTL_SIZEOF_THROUGH_FIELD, RtlCopyMemory, RtlFillMemory, RtlGetProcessHeap, RtlMoveMemory, RtlSecureZeroMemory, RtlZeroMemory, SORTIDFROMLCID, SRB_STATUS, SUBLANGID, SecureZeroMemory, TRACE_ON, UIntToPtr, ULongToHandle, ULongToPtr, UNICODE_NULL, UNIMPLEMENTED_DBGBREAK, UNREACHABLE, UNREFERENCED_PARAMETER, UintToPtr, UlongToHandle, UlongToPtr, WARN_ON, WINE_ERR, WINE_ERR_, WINE_FIXME, WINE_FIXME_, WINE_TRACE, WINE_TRACE_, WINE_UNIMPLEMENTED, WINE_WARN, WINE_WARN_, ZeroMemory, __FUNCTION__, __HRESULT_FROM_WIN32, __debugbreak, __p___argc, __p___argv, __p___wargv, __p__environ, __p__pgmptr, __p__wenviron, __p__wpgmptr, __va_call, __wine_dprintf, __wine_is_debug_on, _byteswap_uint64, _byteswap_ulong, _byteswap_ushort, _copysignf, _countof, acosf, array_len_raw, asinf, atan2f, atanf, ceilf, copysignf, cosf, coshf, debugstr_a, debugstr_an, debugstr_fourcc, debugstr_guid, debugstr_time, debugstr_variant, debugstr_vt, debugstr_w, debugstr_wn, expf, fabsf, floorf, fmax, fmaxf, fmin, fminf, fmodf, heap_alloc, heap_alloc_zero, heap_calloc, heap_free, heap_realloc, iswalnum, iswalpha, iswcntrl, iswdigit, iswgraph, iswlower, iswprint, iswpunct, iswspace, iswupper, iswxdigit, log10f, log2, log2f, logf, lrint, lrintf, powf, rint, rintf, round, roundf, sinf, sinhf, sqrtf, strlenW, tanf, tanhf, tolowerW, wide_bytes, wine_dbgstr_a, wine_dbgstr_fourcc, wine_dbgstr_guid, wine_dbgstr_longlong, wine_dbgstr_point, wine_dbgstr_rect, wine_dbgstr_variant, wine_dbgstr_vt, wine_dbgstr_w, wmemchr};
// <assert.h>-style `assert!`: win32macros_rust's, forwarded so it beats core's prelude `assert!`.
macro_rules! assert {
    ($($t:tt)*) => { ::win32macros_rust::assert!($($t)*) };
}

// The island re-exports the base NT identity: pub use ntdll_sys::nt::*;

// hand-edited, so kept out of the generated block below (generated_items.py); delete to regenerate
// dll/win32/mcicda/mcicda.c:48: #define FRAME_OF_ADDR(a) ((a)[1] * CDFRAMES_PERMIN + (a)[2] * CDFRAMES_PERSEC + (a)[3])
// `a` is a UCHAR[4]; C promotes each byte to int before the multiply.
#[allow(unused_macros)]
macro_rules! FRAME_OF_ADDR {
    ($a:expr $(,)?) => {
        ((($a)[1] as c_int) * CDFRAMES_PERMIN + (($a)[2] as c_int) * CDFRAMES_PERSEC + (($a)[3] as c_int))
    };
}
#[allow(unused_imports)]
pub(crate) use FRAME_OF_ADDR;
// hand-edited, so kept out of the generated block below (generated_items.py); delete to regenerate
// dll/win32/mcicda/mcicda.c:49: #define FRAME_OF_TOC(toc, idx) FRAME_OF_ADDR((toc).TrackData[idx - (toc).FirstTrack].Address)
// FirstTrack is a UCHAR promoted to int; the index is idx - FirstTrack in C's arithmetic.
#[allow(unused_macros)]
macro_rules! FRAME_OF_TOC {
    ($toc:expr, $idx:expr $(,)?) => {
        FRAME_OF_ADDR!(($toc).TrackData[((($idx) as c_int) - (($toc).FirstTrack as c_int)) as usize].Address)
    };
}
#[allow(unused_imports)]
pub(crate) use FRAME_OF_TOC;

// ==== port macros: SDK header macros, lowered from the preprocessor's own expansion (generated -- re-run `rustconv port macros`) ====
#[macro_export] macro_rules! HRESULT_CODE { ($p0:expr $(,)?) => { ($p0 & 0xFFFF) }; } // gen:cf237b6d05e9
#[macro_export] macro_rules! HWND_32 { ($p0:expr $(,)?) => { (((($p0) as ULONG_PTR)) as HWND) }; } // gen:e60cdcc949f9
#[macro_export] macro_rules! MAKEMCIRESOURCE { ($p0:expr, $p1:expr $(,)?) => { (((((((((((((($p0) as DWORD_PTR) & 0xffff)) as WORD)) as DWORD) | (((((((($p1) as DWORD_PTR) & 0xffff)) as WORD)) as DWORD) << 16))) as LONG)) as DWORD)) as LRESULT) }; } // gen:fc9149184b0a
#[macro_export] macro_rules! MCI_MAKE_MSF { ($p0:expr, $p1:expr, $p2:expr $(,)?) => { (((((((((($p0) as BYTE)) as c_int) | ((((($p1) as WORD)) as c_int) << 8))) as DWORD) | ((((($p2) as BYTE)) as DWORD) << 16))) as DWORD) }; } // gen:eb5165f820b0
#[macro_export] macro_rules! MCI_MAKE_TMSF { ($p0:expr, $p1:expr, $p2:expr, $p3:expr $(,)?) => { (((((((((($p0) as BYTE)) as c_int) | ((((($p1) as WORD)) as c_int) << 8))) as DWORD) | (((((($p2) as BYTE)) as DWORD) | ((((((($p3) as WORD)) as c_int) << 8)) as DWORD)) << 16))) as DWORD) }; } // gen:57461ca10393
#[macro_export] macro_rules! MCI_MSF_FRAME { ($p0:expr $(,)?) => { ((($p0 >> 16)) as BYTE) }; } // gen:d517d2afd7f6
#[macro_export] macro_rules! MCI_MSF_MINUTE { ($p0:expr $(,)?) => { (($p0) as BYTE) }; } // gen:7866beda62cf
#[macro_export] macro_rules! MCI_MSF_SECOND { ($p0:expr $(,)?) => { ((((((($p0) as WORD)) as c_int) >> 8)) as BYTE) }; } // gen:accf4e7d3a3b
#[macro_export] macro_rules! MCI_TMSF_FRAME { ($p0:expr $(,)?) => { ((($p0 >> 24)) as BYTE) }; } // gen:b36ba37055fa
#[macro_export] macro_rules! MCI_TMSF_MINUTE { ($p0:expr $(,)?) => { ((((((($p0) as WORD)) as c_int) >> 8)) as BYTE) }; } // gen:08b0567d3017
#[macro_export] macro_rules! MCI_TMSF_SECOND { ($p0:expr $(,)?) => { ((($p0 >> 16)) as BYTE) }; } // gen:98e4ff98ef12
#[macro_export] macro_rules! MCI_TMSF_TRACK { ($p0:expr $(,)?) => { (($p0) as BYTE) }; } // gen:44d0156b9de2
#[macro_export] macro_rules! min { ($p0:expr, $p1:expr $(,)?) => { (if ((($p0 < $p1) as c_int)) as isize != 0 { $p0 } else { $p1 }) }; } // gen:fb1d8a90940a
pub const DSERR_BUFFERLOST: HRESULT = (((((((1) as c_uint) << 31) | (((0x878) as c_uint) << 16)) | ((150) as c_uint))) as HRESULT); // gen:786261f7f8c1
#[inline] // gen:1021092c5132
pub unsafe fn IDirectSoundBuffer_GetCaps(This: *mut IDirectSoundBuffer, lpDSBufferCaps: LPDSBCAPS) -> HRESULT { ((*(*This).lpVtbl).GetCaps.unwrap_unchecked())(This, lpDSBufferCaps) } // widl C wrapper
#[inline] // gen:c666a9aa90cd
pub unsafe fn IDirectSoundBuffer_GetCurrentPosition(This: *mut IDirectSoundBuffer, lpdwCurrentPlayCursor: LPDWORD, lpdwCurrentWriteCursor: LPDWORD) -> HRESULT { ((*(*This).lpVtbl).GetCurrentPosition.unwrap_unchecked())(This, lpdwCurrentPlayCursor, lpdwCurrentWriteCursor) } // widl C wrapper
#[inline] // gen:cb5b3f78feb9
pub unsafe fn IDirectSoundBuffer_GetStatus(This: *mut IDirectSoundBuffer, lpdwStatus: LPDWORD) -> HRESULT { ((*(*This).lpVtbl).GetStatus.unwrap_unchecked())(This, lpdwStatus) } // widl C wrapper
#[inline] // gen:d492103fccac
pub unsafe fn IDirectSoundBuffer_Lock(This: *mut IDirectSoundBuffer, dwOffset: DWORD, dwBytes: DWORD, ppvAudioPtr1: *mut LPVOID, pdwAudioBytes1: LPDWORD, ppvAudioPtr2: *mut LPVOID, pdwAudioBytes2: LPDWORD, dwFlags: DWORD) -> HRESULT { ((*(*This).lpVtbl).Lock.unwrap_unchecked())(This, dwOffset, dwBytes, ppvAudioPtr1, pdwAudioBytes1, ppvAudioPtr2, pdwAudioBytes2, dwFlags) } // widl C wrapper
#[inline] // gen:3382662c652e
pub unsafe fn IDirectSoundBuffer_Play(This: *mut IDirectSoundBuffer, dwReserved1: DWORD, dwReserved2: DWORD, dwFlags: DWORD) -> HRESULT { ((*(*This).lpVtbl).Play.unwrap_unchecked())(This, dwReserved1, dwReserved2, dwFlags) } // widl C wrapper
#[inline] // gen:4ad4ac66aa8a
pub unsafe fn IDirectSoundBuffer_Release(This: *mut IDirectSoundBuffer) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:66c8ff80a8fb
pub unsafe fn IDirectSoundBuffer_Restore(This: *mut IDirectSoundBuffer) -> HRESULT { ((*(*This).lpVtbl).Restore.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:65fc5fd17146
pub unsafe fn IDirectSoundBuffer_Stop(This: *mut IDirectSoundBuffer) -> HRESULT { ((*(*This).lpVtbl).Stop.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:90573472ab44
pub unsafe fn IDirectSoundBuffer_Unlock(This: *mut IDirectSoundBuffer, pvAudioPtr1: LPVOID, dwAudioBytes1: DWORD, pvAudioPtr2: LPVOID, dwAudioPtr2: DWORD) -> HRESULT { ((*(*This).lpVtbl).Unlock.unwrap_unchecked())(This, pvAudioPtr1, dwAudioBytes1, pvAudioPtr2, dwAudioPtr2) } // widl C wrapper
#[inline] // gen:ca4de4faf670
pub unsafe fn IDirectSound_CreateSoundBuffer(This: *mut IDirectSound, lpcDSBufferDesc: LPCDSBUFFERDESC, lplpDirectSoundBuffer: LPLPDIRECTSOUNDBUFFER, pUnkOuter: *mut IUnknown) -> HRESULT { ((*(*This).lpVtbl).CreateSoundBuffer.unwrap_unchecked())(This, lpcDSBufferDesc, lplpDirectSoundBuffer, pUnkOuter) } // widl C wrapper
#[inline] // gen:44a97cdad89d
pub unsafe fn IDirectSound_Release(This: *mut IDirectSound) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:191db124750d
pub unsafe fn IDirectSound_SetCooperativeLevel(This: *mut IDirectSound, hwnd: HWND, dwLevel: DWORD) -> HRESULT { ((*(*This).lpVtbl).SetCooperativeLevel.unwrap_unchecked())(This, hwnd, dwLevel) } // widl C wrapper
pub use crate::{HRESULT_CODE, HWND_32, MAKEMCIRESOURCE, MCI_MAKE_MSF, MCI_MAKE_TMSF, MCI_MSF_FRAME, MCI_MSF_MINUTE, MCI_MSF_SECOND, MCI_TMSF_FRAME, MCI_TMSF_MINUTE, MCI_TMSF_SECOND, MCI_TMSF_TRACK, min};
// ==== end SDK header macros ====

// ==== port macros: the module's own C macros (generated -- `rustconv port macros`) ====
// ==== end port macros ====

// ==== port resolve: tree consensus (generated -- re-run `rustconv port resolve`) ====
pub const CDDA: _TRACK_MODE_TYPE = _TRACK_MODE_TYPE_CDDA; // island enum // gen:fae0c4e6c77f
pub const MCI_FORMAT_RETURN_BASE: i32 = 0x215; // mciavi32-rust/src/prelude.rs // gen:1aafb9e1b497
extern "C" {
    pub fn isalpha(c: i32) -> i32; // cmd-rust/src/prelude.rs // gen:81307123678d
    pub fn ros_dbg_log( cls: ::core::ffi::c_uint, ch: *mut __wine_debug_channel, file: *const ::core::ffi::c_char, func: *const ::core::ffi::c_char, line: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ... ) -> ::core::ffi::c_int; // winegdi-rust/src/types_i386.rs // gen:3291f684b033
    #[link_name = "_snwprintf"]
    pub fn swprintf(s: *mut u16, n: usize, fmt: *const u16, ...) -> c_int; // comdlg32-rust/src/prelude.rs // gen:190a2356c9e8
    pub fn toupper(c: i32) -> i32; // apphelp-rust/src/prelude.rs // gen:0bc5a45681e8
    pub fn wine_dbg_sprintf(format: *const ::core::ffi::c_char, ...) -> *const ::core::ffi::c_char; // winegdi-rust/src/types_i386.rs // gen:64f2d13938b7
}
extern "system" {
    pub fn CloseHandle(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:4a43278b42fd
    pub fn CreateEventA( lpEventAttributes: LPSECURITY_ATTRIBUTES, bManualReset: BOOL, bInitialState: BOOL, lpName: LPCSTR, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:e9126a36b163
    pub fn CreateFileW( arg1: LPCWSTR, arg2: DWORD, arg3: DWORD, arg4: LPSECURITY_ATTRIBUTES, arg5: DWORD, arg6: DWORD, arg7: HANDLE, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:90b2fdf62411
    pub fn CreateThread( arg1: LPSECURITY_ATTRIBUTES, arg2: DWORD, arg3: LPTHREAD_START_ROUTINE, arg4: PVOID, arg5: DWORD, arg6: PDWORD, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:29214eec4ab3
    pub fn DefDriverProc( arg1: DWORD_PTR, arg2: HDRVR, arg3: UINT, arg4: LPARAM, arg5: LPARAM, ) -> LRESULT; // dsound-rust/src/types_i386.rs // gen:29422f909b88
    pub fn DeleteCriticalSection(arg1: PCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:7893eb6ab4e4
    pub fn DeviceIoControl( hDevice: *mut c_void, dwIoControlCode: u32, lpInBuffer: *mut c_void, nInBufferSize: u32, lpOutBuffer: *mut c_void, nOutBufferSize: u32, lpBytesReturned: LPDWORD, lpOverlapped: LPOVERLAPPED, ) -> BOOL; // fmifs-rust/src/prelude.rs // gen:c2f2cb3efd4e
    pub fn EnterCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:b4d73724c7aa
    pub fn GetDesktopWindow() -> HWND; // aclui-rust/src/types_i386.rs // gen:dec8495c75ca
    pub fn GetDriveTypeW(arg1: LPCWSTR) -> UINT; // aclui-rust/src/types_i386.rs // gen:94e1e8f87ab0
    pub fn GetLastError() -> DWORD; // aclui-rust/src/types_i386.rs // gen:50e246193424
    pub fn GetProcAddress(arg1: HINSTANCE, arg2: LPCSTR) -> FARPROC; // aclui-rust/src/types_i386.rs // gen:2f213353c565
    pub fn GetProcessHeap() -> HANDLE; // aclui-rust/src/types_i386.rs // gen:8b50fa1e44f3
    pub fn HeapAlloc(arg1: HANDLE, arg2: DWORD, arg3: SIZE_T) -> PVOID; // aclui-rust/src/types_i386.rs // gen:3aaa7317691b
    pub fn HeapFree(arg1: HANDLE, arg2: DWORD, arg3: PVOID) -> BOOL; // aclui-rust/src/types_i386.rs // gen:cd40b76d9b6b
    pub fn InitializeCriticalSectionEx( lpCriticalSection: LPCRITICAL_SECTION, dwSpinCount: u32, Flags: u32, ) -> BOOL; // msvcrt-sys/src/bindgen_i386.rs // gen:90fdae6c8e87
    pub fn LeaveCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:d32c25758174
    pub fn LoadLibraryA(arg1: LPCSTR) -> HINSTANCE; // aclui-rust/src/types_i386.rs // gen:fd1cf5811182
    pub fn MessageBoxA( hWnd: HWND, lpText: LPCSTR, lpCaption: LPCSTR, uType: UINT, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:779e8d865e63
    pub fn SetEvent(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:198f85e2baee
    pub fn Sleep(arg1: DWORD); // aclui-rust/src/types_i386.rs // gen:7db6e72c3950
    pub fn WaitForSingleObject(hHandle: HANDLE, dwMilliseconds: DWORD) -> DWORD; // aclui-rust/src/types_i386.rs // gen:0d4f240a125e
    pub fn lstrcpynW(arg1: LPWSTR, arg2: LPCWSTR, arg3: ::core::ffi::c_int) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:0abd4a9770ae
    pub fn mciDriverNotify(hwndCallback: HWND, uDeviceID: UINT, uStatus: UINT) -> BOOL; // dsound-rust/src/types_i386.rs // gen:010f3f20a15b
    pub fn mciGetDriverData(uDeviceID: UINT) -> DWORD_PTR; // dsound-rust/src/types_i386.rs // gen:54ae9d2e177b
    pub fn mciSetDriverData(uDeviceID: UINT, dwData: DWORD_PTR) -> BOOL; // dsound-rust/src/types_i386.rs // gen:3b21111f65cc
}
// ==== end port resolve ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfExW, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, RtlUnicodeStringPrintf, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbLengthW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfExW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCbLengthW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};
pub use conutils_h::{AnsiText, Binary, CON_STREAM, CON_STREAM_MODE, CON_WRITE_FUNC, ConInitStdStreams, ConInitStdStreamsAndMode, ConMsgPrintf, ConMsgPuts, ConPrintf, ConPrintfV, ConPuts, ConResMsgPrintf, ConResMsgPrintfEx, ConResPrintf, ConResPrintfEx, ConResPrintfV, ConResPuts, ConResPutsEx, ConSetThreadUILanguage, ConStdStreamsSetCacheCodePage, ConStreamGetOSHandle, ConStreamInit, ConStreamInitEx, ConStreamSetCacheCodePage, ConStreamSetMode, ConStreamSetOSHandle, ConStreamWrite, ConWrite, INVALID_CP, K32LoadStringW, PCON_STREAM, StdErr, StdIn, StdOut, UTF16Text, UTF8Text, WideText, csStdErr, csStdIn, csStdOut};

// ==== port facts: constants evaluated by clang from the C headers (generated -- `rustconv port resolve`) ====
pub const IOCTL_CDROM_PAUSE_AUDIO: i32 = 0x2400C; // clang, mcicda.c
pub const IOCTL_CDROM_PLAY_AUDIO_MSF: i32 = 0x24018; // clang, mcicda.c
pub const IOCTL_CDROM_RAW_READ: i32 = 0x2403E; // clang, mcicda.c
pub const IOCTL_CDROM_READ_Q_CHANNEL: i32 = 0x2402C; // clang, mcicda.c
pub const IOCTL_CDROM_READ_TOC: i32 = 0x24000; // clang, mcicda.c
pub const IOCTL_CDROM_RESUME_AUDIO: i32 = 0x24010; // clang, mcicda.c
pub const IOCTL_CDROM_SEEK_AUDIO_MSF: i32 = 0x24004; // clang, mcicda.c
pub const IOCTL_CDROM_STOP_AUDIO: i32 = 0x24008; // clang, mcicda.c
pub const IOCTL_STORAGE_EJECT_MEDIA: i32 = 0x2D4808; // clang, mcicda.c
pub const IOCTL_STORAGE_LOAD_MEDIA: i32 = 0x2D480C; // clang, mcicda.c
// ==== end port facts ====

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// ==== end port local types ====

// ==== port externs: C functions declared outside the island -- c2rust signature, clang calling convention (generated -- `rustconv port resolve`) ====
// ==== end port externs ====

// ==== port resolve: wine debug channels (generated) ====
#[repr(C)]
pub struct __wine_debug_channel { // wine/debug.h
    pub flags: ::core::ffi::c_uchar,
    pub name: [::core::ffi::c_char; 15],
}
pub static mut __wine_dbch_mcicda: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x6d\x63\x69\x63\x64\x61\x00\x00\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch___default: *mut __wine_debug_channel =
    unsafe { &raw mut __wine_dbch_mcicda };
// ==== end wine debug channels ====
