//! qcap-rust prelude — the single import surface the translated modules use.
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
pub use win32macros_rust::{ALIGN_UP, ARRAYSIZE, ARRAY_SIZE, ASSERT, C_ASSERT, CopyMemory, DBG_TYPECHECK, DBG_UNREFERENCED_LOCAL_VARIABLE, DECLARE_CONST_UNICODE_STRING, DPRINT1, DWLP_DLGPROC, DWLP_MSGRESULT, DWLP_USER, ERR_ON, FAILED_UNEXPECTEDLY, FD_SET, FD_ZERO, FIELD_OFFSET, FIXME_ON, GET_WHEEL_DELTA_WPARAM, GET_X_LPARAM, GET_Y_LPARAM, GetAValue, GetBValue, GetGValue, GetRValue, HIBYTE, HIWORD, HRESULT_FROM_WIN32, HandleToUlong, IDE_SET_ADVANCE_PIO_MODE, IDE_SET_DEFAULT_PIO_MODE, IDE_SET_MWDMA_MODE, IDE_SET_SWDMA_MODE, IDE_SET_UDMA_MODE, INVALID_HANDLE_VALUE, IS_INTRESOURCE, InitializeObjectAttributes, IntToPtr, InterlockedCompareExchange, InterlockedCompareExchangePointer, InterlockedDecrement, InterlockedDecrement64, InterlockedExchange, InterlockedExchangePointer, InterlockedIncrement, InterlockedIncrement64, IsContainerPartition, IsEqualGUID, IsFTPartition, IsRecognizedPartition, LANGIDFROMLCID, LOBYTE, LOWORD, LongToHandle, LongToPtr, MAKEINTATOM, MAKEINTRESOURCEA, MAKEINTRESOURCEW, MAKELANGID, MAKELCID, MAKELONG, MAKEWORD, MoveMemory, PAGE_ROUND_UP, PRIMARYLANGID, PtrToInt, PtrToLong, PtrToUint, PtrToUlong, RGB, RGBA, RTL_CONSTANT_STRING, RTL_CONTAINS_FIELD, RTL_FIELD_SIZE, RTL_NUMBER_OF, RTL_NUMBER_OF_FIELD, RTL_SIZEOF_THROUGH_FIELD, RtlCopyMemory, RtlFillMemory, RtlGetProcessHeap, RtlMoveMemory, RtlSecureZeroMemory, RtlZeroMemory, SORTIDFROMLCID, SRB_STATUS, SUBLANGID, SecureZeroMemory, TRACE_ON, UIntToPtr, ULongToHandle, ULongToPtr, UNICODE_NULL, UNIMPLEMENTED_DBGBREAK, UNREACHABLE, UNREFERENCED_PARAMETER, UintToPtr, UlongToHandle, UlongToPtr, WARN_ON, WINE_ERR, WINE_ERR_, WINE_FIXME, WINE_FIXME_, WINE_TRACE, WINE_TRACE_, WINE_WARN, WINE_WARN_, ZeroMemory, __HRESULT_FROM_WIN32, __debugbreak, __p___argc, __p___argv, __p___wargv, __p__environ, __p__pgmptr, __p__wenviron, __p__wpgmptr, __wine_dprintf, __wine_is_debug_on, _byteswap_uint64, _byteswap_ulong, _byteswap_ushort, _countof, debugstr_a, debugstr_an, debugstr_fourcc, debugstr_guid, debugstr_time, debugstr_variant, debugstr_vt, debugstr_w, debugstr_wn, heap_alloc, heap_alloc_zero, heap_calloc, heap_free, heap_realloc, iswalnum, iswalpha, iswcntrl, iswdigit, iswgraph, iswlower, iswprint, iswpunct, iswspace, iswupper, iswxdigit, lrintf, strlenW, tolowerW, wide_bytes, wine_dbgstr_a, wine_dbgstr_fourcc, wine_dbgstr_guid, wine_dbgstr_longlong, wine_dbgstr_point, wine_dbgstr_rect, wine_dbgstr_variant, wine_dbgstr_vt, wine_dbgstr_w};

// The island re-exports the base NT identity: pub use ntdll_sys::nt::*;

// ==== port resolve: tree consensus (generated -- re-run `rustconv port resolve`) ====
pub const AMPROPERTY_PIN_CATEGORY: AMPROPERTY_PIN = AMPROPERTY_PIN_AMPROPERTY_PIN_CATEGORY; // island enum // gen:84c45cf09fab
pub const AM_FILTER_MISC_FLAGS_IS_RENDERER: _AM_FILTER_MISC_FLAGS = _AM_FILTER_MISC_FLAGS_AM_FILTER_MISC_FLAGS_IS_RENDERER; // island enum // gen:50c3a7e70276
pub const AM_FILTER_MISC_FLAGS_IS_SOURCE: _AM_FILTER_MISC_FLAGS = _AM_FILTER_MISC_FLAGS_AM_FILTER_MISC_FLAGS_IS_SOURCE; // island enum // gen:4f41b6c31f59
pub const AM_SAMPLE_SPLICEPOINT: tagAM_SAMPLE_PROPERTY_FLAGS = tagAM_SAMPLE_PROPERTY_FLAGS_AM_SAMPLE_SPLICEPOINT; // island enum // gen:0fe301708558
pub const AM_SAMPLE_TIMEDISCONTINUITY: tagAM_SAMPLE_PROPERTY_FLAGS = tagAM_SAMPLE_PROPERTY_FLAGS_AM_SAMPLE_TIMEDISCONTINUITY; // island enum // gen:4eb9c18acf17
pub const CLSCTX_INPROC_SERVER: DWORD = 0x1; // acppage-rust/src/prelude.rs // gen:b43ac871f918
pub const EC_COMPLETE: u32 = 1; // amstream-rust/src/prelude.rs // gen:2ee66ac0a61d
pub const EC_REPAINT: u32 = 5; // evr-rust/src/types_amd64.rs // gen:8a94af9a68e0
pub const INTERLEAVE_FULL: InterleavingMode = InterleavingMode_INTERLEAVE_FULL; // island enum // gen:81198d1ab17c
pub const INTERLEAVE_NONE_BUFFERED: InterleavingMode = InterleavingMode_INTERLEAVE_NONE_BUFFERED; // island enum // gen:15c37e3952a0
pub const PINDIR_INPUT: _PinDirection = _PinDirection_PINDIR_INPUT; // island enum // gen:2902775cbcf7
pub const PINDIR_OUTPUT: _PinDirection = _PinDirection_PINDIR_OUTPUT; // island enum // gen:2fd95f9ee6ea
pub const STREAM_SEEK_SET: DWORD = 0; // comctl32-rust/src/prelude.rs // gen:7efdff3b6280
pub const State_Paused: _FilterState = _FilterState_State_Paused; // island enum // gen:b14b70855898
pub const State_Running: _FilterState = _FilterState_State_Running; // island enum // gen:2413622763d1
pub const State_Stopped: _FilterState = _FilterState_State_Stopped; // island enum // gen:c1dc0b45a622
pub const VT_BSTR: DWORD = 8; // activeds-rust/src/prelude.rs // gen:5b9db3dfe459
pub const VT_I4: DWORD = 3; // ctfmon-rust/src/prelude.rs // gen:319314283630
pub const VideoProcAmp_Brightness: tagVideoProcAmpProperty = tagVideoProcAmpProperty_VideoProcAmp_Brightness; // island enum // gen:a44a9953a47f
pub const VideoProcAmp_Contrast: tagVideoProcAmpProperty = tagVideoProcAmpProperty_VideoProcAmp_Contrast; // island enum // gen:63b4408b20eb
pub const VideoProcAmp_Hue: tagVideoProcAmpProperty = tagVideoProcAmpProperty_VideoProcAmp_Hue; // island enum // gen:cddf32480ca8
pub const VideoProcAmp_Saturation: tagVideoProcAmpProperty = tagVideoProcAmpProperty_VideoProcAmp_Saturation; // island enum // gen:8974e80f6201
pub const __WINE_DBCL_FIXME: __wine_debug_class = 0; // comctl32-rust/src/prelude.rs // gen:2780c6213b17
pub const unix_funcs_count: unix_funcs = unix_funcs_unix_funcs_count; // island enum // gen:aee4685365d8
extern "C" {
    pub fn calloc(_NumOfElements: usize, _SizeOfElements: usize) -> *mut ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:ac9fcfaa03b4
    pub fn free(_Memory: *mut ::core::ffi::c_void); // tftpd-rust/src/types_i386.rs // gen:129efe726342
    pub fn malloc(_Size: usize) -> *mut ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:0a85876e0f04
    pub fn realloc(_Memory: *mut ::core::ffi::c_void, _NewSize: usize) -> *mut ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:005a307f30f1
    pub fn strmbase_dump_media_type(mt: *const AM_MEDIA_TYPE); // amstream-rust/src/prelude.rs // gen:e6e0ed3e98f3
    pub fn strmbase_filter_cleanup(filter: *mut strmbase_filter); // qedit-rust/src/prelude.rs // gen:3a4ee70ece07
    pub fn strmbase_filter_init( filter: *mut strmbase_filter, outer: *mut IUnknown, clsid: *const CLSID, func_table: *const strmbase_filter_ops, ); // qedit-rust/src/prelude.rs // gen:aa5371fced0e
    pub fn strmbase_sink_cleanup(pin: *mut strmbase_sink); // qedit-rust/src/prelude.rs // gen:86cf8171a8fb
    pub fn strmbase_sink_init( pin: *mut strmbase_sink, filter: *mut strmbase_filter, name: *const WCHAR, ops: *const strmbase_sink_ops, allocator: *mut IMemAllocator, ); // qedit-rust/src/prelude.rs // gen:7c91c45fd17f
    pub fn strmbase_source_cleanup(pin: *mut strmbase_source); // qedit-rust/src/prelude.rs // gen:8f60b1a1d58f
    pub fn strmbase_source_init( pin: *mut strmbase_source, filter: *mut strmbase_filter, name: *const WCHAR, func_table: *const strmbase_source_ops, ); // qedit-rust/src/prelude.rs // gen:4eb3784536c3
    #[link_name = "_snwprintf"]
    pub fn swprintf(s: *mut u16, n: usize, fmt: *const u16, ...) -> c_int; // comdlg32-rust/src/prelude.rs // gen:190a2356c9e8
    pub fn wcscpy(_Dest: *mut u16, _Source: *const u16) -> *mut u16; // tftpd-rust/src/types_i386.rs // gen:7dd539a8e42e
    pub static AMPROPSETID_Pin: GUID; // amstream-rust/src/types_amd64.rs // gen:32886bfda2d7
    pub static CLSID_AVICo: GUID; // amstream-rust/src/types_amd64.rs // gen:c47996d8b233
    pub static CLSID_AudioRecord: GUID; // amstream-rust/src/types_amd64.rs // gen:a30efe520ea0
    pub static CLSID_AviDest: GUID; // amstream-rust/src/types_amd64.rs // gen:1bcc32eba5a1
    pub static CLSID_CaptureGraphBuilder2: GUID; // amstream-rust/src/types_amd64.rs // gen:749771b2a2a0
    pub static CLSID_CaptureGraphBuilder: GUID; // amstream-rust/src/types_amd64.rs // gen:140963f2d4ee
    pub static CLSID_DSoundRender: GUID; // amstream-rust/src/types_amd64.rs // gen:c2ca17d08d57
    pub static CLSID_FileWriter: GUID; // amstream-rust/src/types_amd64.rs // gen:69d8618d0e47
    pub static CLSID_FilterMapper2: GUID; // amstream-rust/src/types_amd64.rs // gen:841301346121
    pub static CLSID_MemoryAllocator: GUID; // amstream-rust/src/types_amd64.rs // gen:b46a15e53f22
    pub static CLSID_SmartTee: GUID; // amstream-rust/src/types_amd64.rs // gen:ffc87e4def5f
    pub static CLSID_VfwCapture: GUID; // amstream-rust/src/types_amd64.rs // gen:ee5a77ce3f90
    pub static CLSID_VideoRenderer: GUID; // amstream-rust/src/types_amd64.rs // gen:2f9a2c876046
    pub static FORMAT_DvInfo: GUID; // amstream-rust/src/types_amd64.rs // gen:c79b8b03f9b4
    pub static FORMAT_VideoInfo: GUID; // amstream-rust/src/types_amd64.rs // gen:43b97b81b33c
    pub static FORMAT_WaveFormatEx: GUID; // amstream-rust/src/types_amd64.rs // gen:300e5002ad99
    pub static GUID_NULL: IID; // evr-rust/src/types_amd64.rs // gen:baf72c332eee
    pub static IID_IStream: GUID; // aclui-rust/src/types_amd64.rs // gen:fa5c22881679
    pub static LOOK_DOWNSTREAM_ONLY: GUID; // amstream-rust/src/types_amd64.rs // gen:f7b6b51df141
    pub static LOOK_UPSTREAM_ONLY: GUID; // amstream-rust/src/types_amd64.rs // gen:57f998015fac
    pub static MEDIASUBTYPE_Avi: GUID; // amstream-rust/src/types_amd64.rs // gen:765d11d4e7d0
    pub static MEDIASUBTYPE_PCM: GUID; // amstream-rust/src/types_amd64.rs // gen:df5ef974fc10
    pub static MEDIATYPE_Audio: GUID; // amstream-rust/src/types_amd64.rs // gen:29b9259507db
    pub static MEDIATYPE_Interleaved: GUID; // amstream-rust/src/types_amd64.rs // gen:a524d1f71018
    pub static MEDIATYPE_Stream: GUID; // amstream-rust/src/types_amd64.rs // gen:2cfb3da1b676
    pub static MEDIATYPE_Video: GUID; // amstream-rust/src/types_amd64.rs // gen:2cafaa9a64a4
    pub static PIN_CATEGORY_CAPTURE: GUID; // amstream-rust/src/types_amd64.rs // gen:a9cfd7725d11
    pub static PIN_CATEGORY_PREVIEW: GUID; // amstream-rust/src/types_amd64.rs // gen:a8a7090f6179
    pub static PIN_CATEGORY_VBI: GUID; // amstream-rust/src/types_amd64.rs // gen:eb736453d94d
}
extern "system" {
    pub fn BaseOutputPinImpl_AttemptConnection( pin: *mut strmbase_source, peer: *mut IPin, mt: *const AM_MEDIA_TYPE, ) -> HRESULT; // qedit-rust/src/prelude.rs // gen:b2ea7b1a03a1
    pub fn BaseOutputPinImpl_DecideAllocator(This: *mut strmbase_source, pPin: *mut IMemInputPin, pAlloc: *mut *mut IMemAllocator,) -> HRESULT; // strmbase-rust/src/strmbase/pin.rs // gen:1ae762fedbfc
    pub fn CloseHandle(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:4a43278b42fd
    pub fn CoCreateInstance( rclsid: *const CLSID, pUnkOuter: LPUNKNOWN, dwClsContext: DWORD, iid: *const IID, ppv: *mut LPVOID, ) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:37c979b076a1
    pub fn CoTaskMemAlloc(size: SIZE_T) -> LPVOID; // aclui-rust/src/types_i386.rs // gen:08edf66ac946
    pub fn CoTaskMemFree(ptr: LPVOID); // aclui-rust/src/types_i386.rs // gen:846a5162273d
    pub fn CopyMediaType(dest: *mut AM_MEDIA_TYPE, src: *const AM_MEDIA_TYPE) -> HRESULT; // amstream-rust/src/prelude.rs // gen:009c26f55ff2
    pub fn CreateEventW( arg1: LPSECURITY_ATTRIBUTES, bManualReset: BOOL, bInitialState: BOOL, lpName: LPCWSTR, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:f162982b6326
    pub fn CreateFileW( arg1: LPCWSTR, arg2: DWORD, arg3: DWORD, arg4: LPSECURITY_ATTRIBUTES, arg5: DWORD, arg6: DWORD, arg7: HANDLE, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:90b2fdf62411
    pub fn CreateThread( arg1: LPSECURITY_ATTRIBUTES, arg2: DWORD, arg3: LPTHREAD_START_ROUTINE, arg4: PVOID, arg5: DWORD, arg6: PDWORD, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:29214eec4ab3
    pub fn DeleteCriticalSection(arg1: PCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:7893eb6ab4e4
    pub fn DeleteMediaType(pMediaType: *mut AM_MEDIA_TYPE); // qedit-rust/src/prelude.rs // gen:83274885b2fb
    pub fn EnterCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:b4d73724c7aa
    pub fn FreeMediaType(pMediaType: *mut AM_MEDIA_TYPE); // amstream-rust/src/prelude.rs // gen:019f9d4a1027
    pub fn GetLastError() -> DWORD; // aclui-rust/src/types_i386.rs // gen:50e246193424
    pub fn ICClose(hic: HIC) -> LRESULT; // quartz-rust/src/prelude.rs // gen:9382e63815b9
    pub fn ICSendMessage(hic: HIC, msg: UINT, dw1: DWORD_PTR, dw2: DWORD_PTR) -> LRESULT; // quartz-rust/src/prelude.rs // gen:0ab1bd9c6c5d
    pub fn InitializeConditionVariable(ConditionVariable: PRTL_CONDITION_VARIABLE); // amstream-rust/src/prelude.rs // gen:4c84e5f85b18
    pub fn InitializeCriticalSectionEx( lpCriticalSection: LPCRITICAL_SECTION, dwSpinCount: u32, Flags: u32, ) -> BOOL; // msvcrt-sys/src/bindgen_i386.rs // gen:90fdae6c8e87
    pub fn LeaveCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:d32c25758174
    pub fn MulDiv( arg1: ::core::ffi::c_int, arg2: ::core::ffi::c_int, arg3: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:eaeee7dbe282
    pub fn SetEvent(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:198f85e2baee
    pub fn SetFilePointerEx( arg1: HANDLE, arg2: LARGE_INTEGER, arg3: PLARGE_INTEGER, arg4: DWORD, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:714a68e003fa
    pub fn SleepConditionVariableCS(ConditionVariable: PRTL_CONDITION_VARIABLE, CriticalSection: PRTL_CRITICAL_SECTION, Timeout: DWORD,) -> BOOL; // amstream-rust/src/prelude.rs // gen:d0a9313aa91a
    pub fn SysFreeString(arg1: BSTR); // msctf-rust/src/types_i386.rs // gen:08ee99caa9e6
    pub fn SysStringLen(pbstr: BSTR) -> UINT; // msctf-rust/src/types_i386.rs // gen:3187d3f98618
    pub fn VariantClear(arg1: *mut VARIANT) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:8c6dc22b6e59
    pub fn WaitForSingleObject(hHandle: HANDLE, dwMilliseconds: DWORD) -> DWORD; // aclui-rust/src/types_i386.rs // gen:0d4f240a125e
    pub fn WakeConditionVariable(ConditionVariable: PRTL_CONDITION_VARIABLE); // amstream-rust/src/prelude.rs // gen:6b264015ba50
    pub fn WriteFile( arg1: HANDLE, arg2: LPCVOID, arg3: DWORD, arg4: LPDWORD, arg5: LPOVERLAPPED, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:5af3a6d97065
    pub fn waveInAddBuffer(hwi: HWAVEIN, pwh: LPWAVEHDR, cbwh: UINT) -> MMRESULT; // dsound-rust/src/types_i386.rs // gen:6ff5312d8de7
    pub fn waveInClose(arg1: HWAVEIN) -> MMRESULT; // dsound-rust/src/types_i386.rs // gen:928ddec612ea
    pub fn waveInGetPosition(hwi: HWAVEIN, pmmt: LPMMTIME, cbmmt: UINT) -> MMRESULT; // dsound-rust/src/types_i386.rs // gen:e1c3b27f0fba
    pub fn waveInOpen( arg1: LPHWAVEIN, arg2: UINT, arg3: LPCWAVEFORMATEX, arg4: DWORD_PTR, arg5: DWORD_PTR, arg6: DWORD, ) -> MMRESULT; // dsound-rust/src/types_i386.rs // gen:ddfffee8751d
    pub fn waveInPrepareHeader(hwi: HWAVEIN, pwh: LPWAVEHDR, cbwh: UINT) -> MMRESULT; // dsound-rust/src/types_i386.rs // gen:eb7492f05b99
    pub fn waveInReset(arg1: HWAVEIN) -> MMRESULT; // dsound-rust/src/types_i386.rs // gen:b8f240174a19
    pub fn waveInStart(arg1: HWAVEIN) -> MMRESULT; // dsound-rust/src/types_i386.rs // gen:f099f3459679
    pub fn waveInStop(arg1: HWAVEIN) -> MMRESULT; // dsound-rust/src/types_i386.rs // gen:8af2be30a5c5
    pub fn waveInUnprepareHeader(hwi: HWAVEIN, pwh: LPWAVEHDR, cbwh: UINT) -> MMRESULT; // dsound-rust/src/types_i386.rs // gen:d7ea87637d68
}
// ==== end port resolve ====

// ==== port resolve: cross-TU definitions (generated) ====
pub use crate::qcap::smartteefilter::smart_tee_create;
pub use crate::qcap::vfwcapture::vfw_capture_create;
// ==== end cross-TU definitions ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, RtlUnicodeStringPrintf, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbLengthW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfExW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};
pub use conutils_h::{AnsiText, Binary, CON_STREAM, CON_STREAM_MODE, CON_WRITE_FUNC, ConInitStdStreams, ConInitStdStreamsAndMode, ConMsgPrintf, ConMsgPuts, ConPrintf, ConPrintfV, ConPuts, ConResMsgPrintf, ConResMsgPrintfEx, ConResPrintf, ConResPrintfEx, ConResPrintfV, ConResPuts, ConResPutsEx, ConSetThreadUILanguage, ConStdStreamsSetCacheCodePage, ConStreamGetOSHandle, ConStreamInit, ConStreamInitEx, ConStreamSetCacheCodePage, ConStreamSetMode, ConStreamSetOSHandle, ConStreamWrite, ConWrite, INVALID_CP, K32LoadStringW, PCON_STREAM, StdErr, StdIn, StdOut, UTF16Text, UTF8Text, WideText, csStdErr, csStdIn, csStdOut};

// ==== port facts: constants evaluated by clang from the C headers (generated -- `rustconv port resolve`) ====
// ==== end port facts ====

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// BITMAPINFO: c2rust, avimux.c
pub type BITMAPINFO = tagBITMAPINFO;
// CONDITION_VARIABLE: c2rust, audiorecord.c
pub type CONDITION_VARIABLE = RTL_CONDITION_VARIABLE;
// ==== end port local types ====

// ==== port externs: C functions declared outside the island -- c2rust signature, clang calling convention (generated -- `rustconv port resolve`) ====
extern "C" {
    pub fn ICCompress(
        hic: HIC,
        dwFlags: DWORD,
        lpbiOutput: LPBITMAPINFOHEADER,
        lpData: LPVOID,
        lpbiInput: LPBITMAPINFOHEADER,
        lpBits: LPVOID,
        lpckid: LPDWORD,
        lpdwFlags: LPDWORD,
        lFrameNum: LONG,
        dwFrameSize: DWORD,
        dwQuality: DWORD,
        lpbiPrev: LPBITMAPINFOHEADER,
        lpPrev: LPVOID,
    ) -> DWORD; // avico.c
    pub fn __wine_register_resources_new() -> HRESULT; // qcap_main.c
    pub fn __wine_unregister_resources_new() -> HRESULT; // qcap_main.c
    pub fn _close(fh: c_int) -> c_int; // appwiz-rust/src/prelude.rs
    pub fn _open(path: *const i8, flags: i32, ...) -> i32; // appwiz-rust/src/prelude.rs
    pub fn _read(fh: c_int, buf: *mut c_void, count: c_uint) -> c_int; // ucrt-rust/src/stdio/bufio/refill_flush.rs
    pub fn _wcsdup(_Str: *const u16) -> *mut u16; // tftpd-rust/src/types_i386.rs
    pub fn ros_dbg_log(
        cls: __wine_debug_class,
        ch: *mut __wine_debug_channel,
        file: *const ::core::ffi::c_char,
        func: *const ::core::ffi::c_char,
        line: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int; // audiorecord.c
}
extern "system" {
    pub fn ICGetInfo(hic: HIC, picinfo: *mut ICINFO, cb: DWORD) -> LRESULT; // avico.c
    pub fn ICOpen(fccType: DWORD, fccHandler: DWORD, wMode: UINT) -> HIC; // avico.c
}
pub use win32macros_rust::WINE_ERR as ERR; // sdk alias
pub use win32macros_rust::WINE_FIXME as FIXME; // sdk alias
pub use win32macros_rust::WINE_TRACE as TRACE; // sdk alias
pub use win32macros_rust::WINE_WARN as WARN; // sdk alias
pub use crate::prelude::__wine_register_resources_new as __wine_register_resources; // sdk alias
pub use crate::prelude::__wine_unregister_resources_new as __wine_unregister_resources; // sdk alias
pub use crate::prelude::_close as close; // sdk alias
pub use crate::prelude::_open as open; // sdk alias
pub use crate::prelude::_read as read; // sdk alias
pub use crate::prelude::_wcsdup as wcsdup; // sdk alias
// ==== end port externs ====

// ==== port resolve: wine debug channels (generated) ====
pub type __wine_debug_class = ::core::ffi::c_int; // enum, wine/debug.h
#[repr(C)]
pub struct __wine_debug_channel { // wine/debug.h
    pub flags: ::core::ffi::c_uchar,
    pub name: [::core::ffi::c_char; 15],
}
pub static mut __wine_dbch_quartz: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x71\x75\x61\x72\x74\x7a\x00\x00\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch___default: *mut __wine_debug_channel =
    unsafe { &raw mut __wine_dbch_quartz };
// ==== end wine debug channels ====

// ==== port macros: SDK header macros, lowered from the preprocessor's own expansion (generated -- re-run `rustconv port macros`) ====
#[macro_export] macro_rules! FCC { ($p0:expr, $p1:expr, $p2:expr, $p3:expr $(,)?) => { ((((((($p0) as BYTE)) as DWORD) | ((((($p1) as BYTE)) as DWORD) << 8)) | ((((($p2) as BYTE)) as DWORD) << 16)) | ((((($p3) as BYTE)) as DWORD) << 24)) }; } // gen:48ae79581253
#[macro_export] macro_rules! ICCompressEnd { ($p0:expr $(,)?) => { ICSendMessage((($p0) as _), ((((0x4000 + 0x0000) + 9)) as _), ((0) as _), ((0) as _)) }; } // gen:75c2f09ff273
#[macro_export] macro_rules! ICCompressGetFormat { ($p0:expr, $p1:expr, $p2:expr $(,)?) => { ICSendMessage((($p0) as _), ((((0x4000 + 0x0000) + 4)) as _), (($p1) as DWORD_PTR), (($p2) as DWORD_PTR)) }; } // gen:835bc79bdb60
#[macro_export] macro_rules! ICCompressGetFormatSize { ($p0:expr, $p1:expr $(,)?) => { ICSendMessage((($p0) as _), ((((0x4000 + 0x0000) + 4)) as _), (($p1) as DWORD_PTR), ((core::ptr::null_mut::<c_void>()) as DWORD_PTR)) }; } // gen:16d0e8a4d1fa
#[macro_export] macro_rules! ICCompressQuery { ($p0:expr, $p1:expr, $p2:expr $(,)?) => { ICSendMessage((($p0) as _), ((((0x4000 + 0x0000) + 6)) as _), (($p1) as DWORD_PTR), (($p2) as DWORD_PTR)) }; } // gen:2bbc32239bd6
#[macro_export] macro_rules! IsEqualIID { ($p0:expr, $p1:expr $(,)?) => { (((memcmp((($p0) as _), (($p1) as _), ((core::mem::size_of::<GUID>()) as _))) as isize == 0) as c_int) }; } // gen:aa85287a8771
#[macro_export] macro_rules! V_BSTR { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.bstrVal }; } // gen:4066e24ecd24
#[macro_export] macro_rules! V_I4 { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.lVal }; } // gen:2acba8bc60fa
#[macro_export] macro_rules! V_VT { ($p0:expr $(,)?) => { (*$p0).n1.n2.vt }; } // gen:bb0eb6ad6416
pub const CLASS_E_CLASSNOTAVAILABLE: HRESULT = ((0x80040111u32) as HRESULT); // gen:1197fd83f980
pub const CLASS_E_NOAGGREGATION: HRESULT = ((0x80040110u32) as HRESULT); // gen:01676cfea511
pub const E_FAIL: HRESULT = ((0x80004005u32) as HRESULT); // gen:1275c1cb9e8d
pub const E_INVALIDARG: HRESULT = ((0x80070057u32) as HRESULT); // gen:cd8a52171603
pub const E_NOINTERFACE: HRESULT = ((0x80004002u32) as HRESULT); // gen:80daa5b2ffa6
pub const E_NOTIMPL: HRESULT = ((0x80004001u32) as HRESULT); // gen:cbf314acc21c
pub const E_OUTOFMEMORY: HRESULT = ((0x8007000Eu32) as HRESULT); // gen:98bee37aa995
pub const E_POINTER: HRESULT = ((0x80004003u32) as HRESULT); // gen:f72eeacc5d42
pub const E_PROP_ID_UNSUPPORTED: HRESULT = ((0x80070490u32) as HRESULT); // gen:598429036114
pub const E_PROP_SET_UNSUPPORTED: HRESULT = ((0x80070492u32) as HRESULT); // gen:8050238da848
pub const E_UNEXPECTED: HRESULT = ((0x8000FFFFu32) as HRESULT); // gen:c1fe647c5e73
#[inline] // gen:4fd176083aab
pub unsafe fn IBaseFilter_AddRef(This: *mut IBaseFilter) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:58943aad6c87
pub unsafe fn IBaseFilter_EnumPins(This: *mut IBaseFilter, ppEnum: *mut *mut IEnumPins) -> HRESULT { ((*(*This).lpVtbl).EnumPins.unwrap_unchecked())(This, ppEnum) } // widl C wrapper
#[inline] // gen:ce954d7f2f19
pub unsafe fn IBaseFilter_FindPin(This: *mut IBaseFilter, Id: LPCWSTR, ppPin: *mut *mut IPin) -> HRESULT { ((*(*This).lpVtbl).FindPin.unwrap_unchecked())(This, Id, ppPin) } // widl C wrapper
#[inline] // gen:83150c454c14
pub unsafe fn IBaseFilter_GetClassID(This: *mut IBaseFilter, pClassID: *mut CLSID) -> HRESULT { ((*(*This).lpVtbl).GetClassID.unwrap_unchecked())(This, pClassID) } // widl C wrapper
#[inline] // gen:41a0e95184d3
pub unsafe fn IBaseFilter_QueryInterface(This: *mut IBaseFilter, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:cf9c7cfd4955
pub unsafe fn IBaseFilter_Release(This: *mut IBaseFilter) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:f169905f3153
pub unsafe fn ICaptureGraphBuilder2_AddRef(This: *mut ICaptureGraphBuilder2) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:7d5d956cd8ef
pub unsafe fn ICaptureGraphBuilder2_AllocCapFile(This: *mut ICaptureGraphBuilder2, lpstr: LPCOLESTR, dwlSize: DWORDLONG) -> HRESULT { ((*(*This).lpVtbl).AllocCapFile.unwrap_unchecked())(This, lpstr, dwlSize) } // widl C wrapper
#[inline] // gen:aedc836bb089
pub unsafe fn ICaptureGraphBuilder2_ControlStream(This: *mut ICaptureGraphBuilder2, pCategory: *const GUID, pType: *const GUID, pFilter: *mut IBaseFilter, pstart: *mut REFERENCE_TIME, pstop: *mut REFERENCE_TIME, wStartCookie: WORD, wStopCookie: WORD) -> HRESULT { ((*(*This).lpVtbl).ControlStream.unwrap_unchecked())(This, pCategory, pType, pFilter, pstart, pstop, wStartCookie, wStopCookie) } // widl C wrapper
#[inline] // gen:8a366bb91f1c
pub unsafe fn ICaptureGraphBuilder2_CopyCaptureFile(This: *mut ICaptureGraphBuilder2, lpwstrOld: LPOLESTR, lpwstrNew: LPOLESTR, fAllowEscAbort: ::core::ffi::c_int, pCallback: *mut IAMCopyCaptureFileProgress) -> HRESULT { ((*(*This).lpVtbl).CopyCaptureFile.unwrap_unchecked())(This, lpwstrOld, lpwstrNew, fAllowEscAbort, pCallback) } // widl C wrapper
#[inline] // gen:b32af8cfd45a
pub unsafe fn ICaptureGraphBuilder2_FindInterface(This: *mut ICaptureGraphBuilder2, pCategory: *const GUID, pType: *const GUID, pf: *mut IBaseFilter, riid: *const IID, ppint: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).FindInterface.unwrap_unchecked())(This, pCategory, pType, pf, riid, ppint) } // widl C wrapper
#[inline] // gen:592c90e50b03
pub unsafe fn ICaptureGraphBuilder2_FindPin(This: *mut ICaptureGraphBuilder2, pSource: *mut IUnknown, pindir: PIN_DIRECTION, pCategory: *const GUID, pType: *const GUID, fUnconnected: BOOL, num: ::core::ffi::c_int, ppPin: *mut *mut IPin) -> HRESULT { ((*(*This).lpVtbl).FindPin.unwrap_unchecked())(This, pSource, pindir, pCategory, pType, fUnconnected, num, ppPin) } // widl C wrapper
#[inline] // gen:6d939fb1662a
pub unsafe fn ICaptureGraphBuilder2_GetFiltergraph(This: *mut ICaptureGraphBuilder2, ppfg: *mut *mut IGraphBuilder) -> HRESULT { ((*(*This).lpVtbl).GetFiltergraph.unwrap_unchecked())(This, ppfg) } // widl C wrapper
#[inline] // gen:e1e79490cd73
pub unsafe fn ICaptureGraphBuilder2_QueryInterface(This: *mut ICaptureGraphBuilder2, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:c635d6d77d4c
pub unsafe fn ICaptureGraphBuilder2_Release(This: *mut ICaptureGraphBuilder2) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:09510f456e64
pub unsafe fn ICaptureGraphBuilder2_RenderStream(This: *mut ICaptureGraphBuilder2, pCategory: *const GUID, pType: *const GUID, pSource: *mut IUnknown, pfCompressor: *mut IBaseFilter, pfRenderer: *mut IBaseFilter) -> HRESULT { ((*(*This).lpVtbl).RenderStream.unwrap_unchecked())(This, pCategory, pType, pSource, pfCompressor, pfRenderer) } // widl C wrapper
#[inline] // gen:c56284590e89
pub unsafe fn ICaptureGraphBuilder2_SetFiltergraph(This: *mut ICaptureGraphBuilder2, pfg: *mut IGraphBuilder) -> HRESULT { ((*(*This).lpVtbl).SetFiltergraph.unwrap_unchecked())(This, pfg) } // widl C wrapper
#[inline] // gen:70d565c7dff7
pub unsafe fn ICaptureGraphBuilder2_SetOutputFileName(This: *mut ICaptureGraphBuilder2, pType: *const GUID, lpstrFile: LPCOLESTR, ppf: *mut *mut IBaseFilter, ppSink: *mut *mut IFileSinkFilter) -> HRESULT { ((*(*This).lpVtbl).SetOutputFileName.unwrap_unchecked())(This, pType, lpstrFile, ppf, ppSink) } // widl C wrapper
#[inline] // gen:dc9a16403a7a
pub unsafe fn IClassFactory_AddRef(This: *mut IClassFactory) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:cadbabb17eeb
pub unsafe fn IClassFactory_QueryInterface(This: *mut IClassFactory, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:e1d275be3439
pub unsafe fn IEnumMediaTypes_Next(This: *mut IEnumMediaTypes, cMediaTypes: ULONG, ppMediaTypes: *mut *mut AM_MEDIA_TYPE, pcFetched: *mut ULONG) -> HRESULT { ((*(*This).lpVtbl).Next.unwrap_unchecked())(This, cMediaTypes, ppMediaTypes, pcFetched) } // widl C wrapper
#[inline] // gen:c7c483144e7f
pub unsafe fn IEnumMediaTypes_Release(This: *mut IEnumMediaTypes) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:a1f1f5561228
pub unsafe fn IEnumPins_Next(This: *mut IEnumPins, cPins: ULONG, ppPins: *mut *mut IPin, pcFetched: *mut ULONG) -> HRESULT { ((*(*This).lpVtbl).Next.unwrap_unchecked())(This, cPins, ppPins, pcFetched) } // widl C wrapper
#[inline] // gen:7778fa45b19f
pub unsafe fn IEnumPins_Release(This: *mut IEnumPins) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:b5f015530d5a
pub unsafe fn IEnumPins_Reset(This: *mut IEnumPins) -> HRESULT { ((*(*This).lpVtbl).Reset.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:761d063f076e
pub unsafe fn IFilterGraph_QueryInterface(This: *mut IFilterGraph, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:cf3f92011e05
pub unsafe fn IFilterGraph_Reconnect(This: *mut IFilterGraph, ppin: *mut IPin) -> HRESULT { ((*(*This).lpVtbl).Reconnect.unwrap_unchecked())(This, ppin) } // widl C wrapper
#[inline] // gen:3edf64f19bd7
pub unsafe fn IFilterMapper2_RegisterFilter(This: *mut IFilterMapper2, clsidFilter: *const CLSID, Name: LPCWSTR, ppMoniker: *mut *mut IMoniker, pclsidCategory: *const CLSID, szInstance: LPCOLESTR, prf2: *const REGFILTER2) -> HRESULT { ((*(*This).lpVtbl).RegisterFilter.unwrap_unchecked())(This, clsidFilter, Name, ppMoniker, pclsidCategory, szInstance, prf2) } // widl C wrapper
#[inline] // gen:24265bd162a3
pub unsafe fn IFilterMapper2_Release(This: *mut IFilterMapper2) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:d1a7ecd92b0d
pub unsafe fn IFilterMapper2_UnregisterFilter(This: *mut IFilterMapper2, pclsidCategory: *const CLSID, szInstance: LPCOLESTR, Filter: *const CLSID) -> HRESULT { ((*(*This).lpVtbl).UnregisterFilter.unwrap_unchecked())(This, pclsidCategory, szInstance, Filter) } // widl C wrapper
#[inline] // gen:af7522f52663
pub unsafe fn IGraphBuilder_AddFilter(This: *mut IGraphBuilder, pFilter: *mut IBaseFilter, pName: LPCWSTR) -> HRESULT { ((*(*This).lpVtbl).AddFilter.unwrap_unchecked())(This, pFilter, pName) } // widl C wrapper
#[inline] // gen:1d93781f384f
pub unsafe fn IGraphBuilder_AddRef(This: *mut IGraphBuilder) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:af5cabf3dda3
pub unsafe fn IGraphBuilder_Connect(This: *mut IGraphBuilder, ppinOut: *mut IPin, ppinIn: *mut IPin) -> HRESULT { ((*(*This).lpVtbl).Connect.unwrap_unchecked())(This, ppinOut, ppinIn) } // widl C wrapper
#[inline] // gen:a68ccaff982d
pub unsafe fn IGraphBuilder_ConnectDirect(This: *mut IGraphBuilder, ppinOut: *mut IPin, ppinIn: *mut IPin, pmt: *const AM_MEDIA_TYPE) -> HRESULT { ((*(*This).lpVtbl).ConnectDirect.unwrap_unchecked())(This, ppinOut, ppinIn, pmt) } // widl C wrapper
#[inline] // gen:e1c33778459b
pub unsafe fn IGraphBuilder_QueryInterface(This: *mut IGraphBuilder, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:7d16d9427de2
pub unsafe fn IGraphBuilder_Release(This: *mut IGraphBuilder) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:67f4af1bbd12
pub unsafe fn IKsPropertySet_Get(This: *mut IKsPropertySet, guidPropSet: *const GUID, dwPropID: DWORD, pInstanceData: LPVOID, cbInstanceData: DWORD, pPropData: LPVOID, cbPropData: DWORD, pcbReturned: *mut DWORD) -> HRESULT { ((*(*This).lpVtbl).Get.unwrap_unchecked())(This, guidPropSet, dwPropID, pInstanceData, cbInstanceData, pPropData, cbPropData, pcbReturned) } // widl C wrapper
#[inline] // gen:6acb871d3d66
pub unsafe fn IKsPropertySet_Release(This: *mut IKsPropertySet) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:e7f5d49ad562
pub unsafe fn IMediaEventSink_Notify(This: *mut IMediaEventSink, EventCode: LONG, EventParam1: LONG_PTR, EventParam2: LONG_PTR) -> HRESULT { ((*(*This).lpVtbl).Notify.unwrap_unchecked())(This, EventCode, EventParam1, EventParam2) } // widl C wrapper
#[inline] // gen:294f12e8e0ee
pub unsafe fn IMediaEventSink_Release(This: *mut IMediaEventSink) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:2f98a0c47e46
pub unsafe fn IMediaEvent_CancelDefaultHandling(This: *mut IMediaEvent, lEvCode: LONG) -> HRESULT { ((*(*This).lpVtbl).CancelDefaultHandling.unwrap_unchecked())(This, lEvCode) } // widl C wrapper
#[inline] // gen:15a3ca56a8f7
pub unsafe fn IMediaEvent_Release(This: *mut IMediaEvent) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:924bdebf217e
pub unsafe fn IMediaSample2_GetProperties(This: *mut IMediaSample2, cbProperties: DWORD, pbProperties: *mut BYTE) -> HRESULT { ((*(*This).lpVtbl).GetProperties.unwrap_unchecked())(This, cbProperties, pbProperties) } // widl C wrapper
#[inline] // gen:602e705f8936
pub unsafe fn IMediaSample2_Release(This: *mut IMediaSample2) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:e9ce682e5d25
pub unsafe fn IMediaSample_AddRef(This: *mut IMediaSample) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:9e11368b184f
pub unsafe fn IMediaSample_GetActualDataLength(This: *mut IMediaSample) -> LONG { ((*(*This).lpVtbl).GetActualDataLength.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:cb69826db3a8
pub unsafe fn IMediaSample_GetMediaTime(This: *mut IMediaSample, pTimeStart: *mut LONGLONG, pTimeEnd: *mut LONGLONG) -> HRESULT { ((*(*This).lpVtbl).GetMediaTime.unwrap_unchecked())(This, pTimeStart, pTimeEnd) } // widl C wrapper
#[inline] // gen:13df63af0bd8
pub unsafe fn IMediaSample_GetMediaType(This: *mut IMediaSample, ppMediaType: *mut *mut AM_MEDIA_TYPE) -> HRESULT { ((*(*This).lpVtbl).GetMediaType.unwrap_unchecked())(This, ppMediaType) } // widl C wrapper
#[inline] // gen:3ada4286f22b
pub unsafe fn IMediaSample_GetPointer(This: *mut IMediaSample, ppBuffer: *mut *mut BYTE) -> HRESULT { ((*(*This).lpVtbl).GetPointer.unwrap_unchecked())(This, ppBuffer) } // widl C wrapper
#[inline] // gen:e3b6f408965a
pub unsafe fn IMediaSample_GetSize(This: *mut IMediaSample) -> LONG { ((*(*This).lpVtbl).GetSize.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:3951092866d0
pub unsafe fn IMediaSample_GetTime(This: *mut IMediaSample, pTimeStart: *mut REFERENCE_TIME, pTimeEnd: *mut REFERENCE_TIME) -> HRESULT { ((*(*This).lpVtbl).GetTime.unwrap_unchecked())(This, pTimeStart, pTimeEnd) } // widl C wrapper
#[inline] // gen:c296480d9e28
pub unsafe fn IMediaSample_IsDiscontinuity(This: *mut IMediaSample) -> HRESULT { ((*(*This).lpVtbl).IsDiscontinuity.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:7897ec45148e
pub unsafe fn IMediaSample_IsPreroll(This: *mut IMediaSample) -> HRESULT { ((*(*This).lpVtbl).IsPreroll.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:77587939228c
pub unsafe fn IMediaSample_IsSyncPoint(This: *mut IMediaSample) -> HRESULT { ((*(*This).lpVtbl).IsSyncPoint.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:c98c83659fff
pub unsafe fn IMediaSample_QueryInterface(This: *mut IMediaSample, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:da2b06d851cc
pub unsafe fn IMediaSample_Release(This: *mut IMediaSample) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:9fbbf1156ddd
pub unsafe fn IMediaSample_SetActualDataLength(This: *mut IMediaSample, length: LONG) -> HRESULT { ((*(*This).lpVtbl).SetActualDataLength.unwrap_unchecked())(This, length) } // widl C wrapper
#[inline] // gen:78af711fd8ee
pub unsafe fn IMediaSample_SetDiscontinuity(This: *mut IMediaSample, bDiscontinuity: BOOL) -> HRESULT { ((*(*This).lpVtbl).SetDiscontinuity.unwrap_unchecked())(This, bDiscontinuity) } // widl C wrapper
#[inline] // gen:028e6bfcd306
pub unsafe fn IMediaSample_SetMediaTime(This: *mut IMediaSample, pTimeStart: *mut LONGLONG, pTimeEnd: *mut LONGLONG) -> HRESULT { ((*(*This).lpVtbl).SetMediaTime.unwrap_unchecked())(This, pTimeStart, pTimeEnd) } // widl C wrapper
#[inline] // gen:2c2b4ac6c858
pub unsafe fn IMediaSample_SetMediaType(This: *mut IMediaSample, pMediaType: *mut AM_MEDIA_TYPE) -> HRESULT { ((*(*This).lpVtbl).SetMediaType.unwrap_unchecked())(This, pMediaType) } // widl C wrapper
#[inline] // gen:a8d91763b7a4
pub unsafe fn IMediaSample_SetPreroll(This: *mut IMediaSample, bIsPreroll: BOOL) -> HRESULT { ((*(*This).lpVtbl).SetPreroll.unwrap_unchecked())(This, bIsPreroll) } // widl C wrapper
#[inline] // gen:db52903a103c
pub unsafe fn IMediaSample_SetSyncPoint(This: *mut IMediaSample, bIsSyncPoint: BOOL) -> HRESULT { ((*(*This).lpVtbl).SetSyncPoint.unwrap_unchecked())(This, bIsSyncPoint) } // widl C wrapper
#[inline] // gen:7dba6e8bce28
pub unsafe fn IMediaSample_SetTime(This: *mut IMediaSample, pTimeStart: *mut REFERENCE_TIME, pTimeEnd: *mut REFERENCE_TIME) -> HRESULT { ((*(*This).lpVtbl).SetTime.unwrap_unchecked())(This, pTimeStart, pTimeEnd) } // widl C wrapper
#[inline] // gen:c365c4b646bf
pub unsafe fn IMediaSeeking_GetPositions(This: *mut IMediaSeeking, pCurrent: *mut LONGLONG, pStop: *mut LONGLONG) -> HRESULT { ((*(*This).lpVtbl).GetPositions.unwrap_unchecked())(This, pCurrent, pStop) } // widl C wrapper
#[inline] // gen:a1cd0419d8b3
pub unsafe fn IMediaSeeking_Release(This: *mut IMediaSeeking) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:c7d906687c86
pub unsafe fn IMemAllocator_AddRef(This: *mut IMemAllocator) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:a5f51854f7ed
pub unsafe fn IMemAllocator_Commit(This: *mut IMemAllocator) -> HRESULT { ((*(*This).lpVtbl).Commit.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:dd9f5116eac4
pub unsafe fn IMemAllocator_Decommit(This: *mut IMemAllocator) -> HRESULT { ((*(*This).lpVtbl).Decommit.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:eeb5b25ce49c
pub unsafe fn IMemAllocator_GetBuffer(This: *mut IMemAllocator, ppBuffer: *mut *mut IMediaSample, pStartTime: *mut REFERENCE_TIME, pEndTime: *mut REFERENCE_TIME, dwFlags: DWORD) -> HRESULT { ((*(*This).lpVtbl).GetBuffer.unwrap_unchecked())(This, ppBuffer, pStartTime, pEndTime, dwFlags) } // widl C wrapper
#[inline] // gen:5012ad8964df
pub unsafe fn IMemAllocator_GetProperties(This: *mut IMemAllocator, pProps: *mut ALLOCATOR_PROPERTIES) -> HRESULT { ((*(*This).lpVtbl).GetProperties.unwrap_unchecked())(This, pProps) } // widl C wrapper
#[inline] // gen:7211da6f6c74
pub unsafe fn IMemAllocator_Release(This: *mut IMemAllocator) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:9623b46766ca
pub unsafe fn IMemAllocator_SetProperties(This: *mut IMemAllocator, pRequest: *mut ALLOCATOR_PROPERTIES, pActual: *mut ALLOCATOR_PROPERTIES) -> HRESULT { ((*(*This).lpVtbl).SetProperties.unwrap_unchecked())(This, pRequest, pActual) } // widl C wrapper
#[inline] // gen:55aec7c9e97d
pub unsafe fn IMemInputPin_GetAllocatorRequirements(This: *mut IMemInputPin, pProps: *mut ALLOCATOR_PROPERTIES) -> HRESULT { ((*(*This).lpVtbl).GetAllocatorRequirements.unwrap_unchecked())(This, pProps) } // widl C wrapper
#[inline] // gen:e05f0206e5fc
pub unsafe fn IMemInputPin_NotifyAllocator(This: *mut IMemInputPin, pAllocator: *mut IMemAllocator, bReadOnly: BOOL) -> HRESULT { ((*(*This).lpVtbl).NotifyAllocator.unwrap_unchecked())(This, pAllocator, bReadOnly) } // widl C wrapper
#[inline] // gen:b41a00891068
pub unsafe fn IMemInputPin_QueryInterface(This: *mut IMemInputPin, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:c4371a4b6fdb
pub unsafe fn IMemInputPin_Receive(This: *mut IMemInputPin, pSample: *mut IMediaSample) -> HRESULT { ((*(*This).lpVtbl).Receive.unwrap_unchecked())(This, pSample) } // widl C wrapper
#[inline] // gen:6d547280c998
pub unsafe fn IMemInputPin_ReceiveCanBlock(This: *mut IMemInputPin) -> HRESULT { ((*(*This).lpVtbl).ReceiveCanBlock.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:c21039cb289d
pub unsafe fn IPin_AddRef(This: *mut IPin) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:edb8751cdd1a
pub unsafe fn IPin_ConnectedTo(This: *mut IPin, pPin: *mut *mut IPin) -> HRESULT { ((*(*This).lpVtbl).ConnectedTo.unwrap_unchecked())(This, pPin) } // widl C wrapper
#[inline] // gen:49dcc41ddabc
pub unsafe fn IPin_Disconnect(This: *mut IPin) -> HRESULT { ((*(*This).lpVtbl).Disconnect.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:2f234ece8668
pub unsafe fn IPin_EnumMediaTypes(This: *mut IPin, ppEnum: *mut *mut IEnumMediaTypes) -> HRESULT { ((*(*This).lpVtbl).EnumMediaTypes.unwrap_unchecked())(This, ppEnum) } // widl C wrapper
#[inline] // gen:1876dda2ab9d
pub unsafe fn IPin_QueryAccept(This: *mut IPin, pmt: *const AM_MEDIA_TYPE) -> HRESULT { ((*(*This).lpVtbl).QueryAccept.unwrap_unchecked())(This, pmt) } // widl C wrapper
#[inline] // gen:2040501a8c37
pub unsafe fn IPin_QueryDirection(This: *mut IPin, pPinDir: *mut PIN_DIRECTION) -> HRESULT { ((*(*This).lpVtbl).QueryDirection.unwrap_unchecked())(This, pPinDir) } // widl C wrapper
#[inline] // gen:9c1e5b15e80e
pub unsafe fn IPin_QueryInterface(This: *mut IPin, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:21922c930d52
pub unsafe fn IPin_QueryPinInfo(This: *mut IPin, pInfo: *mut PIN_INFO) -> HRESULT { ((*(*This).lpVtbl).QueryPinInfo.unwrap_unchecked())(This, pInfo) } // widl C wrapper
#[inline] // gen:dbbb41c5d551
pub unsafe fn IPin_Release(This: *mut IPin) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:4fc8c1efeb41
pub unsafe fn IPropertyBag_Read(This: *mut IPropertyBag, pszPropName: LPCOLESTR, pVar: *mut VARIANT, pErrorLog: *mut IErrorLog) -> HRESULT { ((*(*This).lpVtbl).Read.unwrap_unchecked())(This, pszPropName, pVar, pErrorLog) } // widl C wrapper
#[inline] // gen:41d6f1edc6ec
pub unsafe fn IStream_Release(This: *mut IStream) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:74bd0263bdaf
pub unsafe fn IStream_Seek(This: *mut IStream, dlibMove: LARGE_INTEGER, dwOrigin: DWORD, plibNewPosition: *mut ULARGE_INTEGER) -> HRESULT { ((*(*This).lpVtbl).Seek.unwrap_unchecked())(This, dlibMove, dwOrigin, plibNewPosition) } // widl C wrapper
#[inline] // gen:79f3871c5a05
pub unsafe fn IStream_Write(This: *mut IStream, pv: *const ::core::ffi::c_void, cb: ULONG, pcbWritten: *mut ULONG) -> HRESULT { ((*(*This).lpVtbl).Write.unwrap_unchecked())(This, pv, cb, pcbWritten) } // widl C wrapper
#[inline] // gen:6ad0b58c268c
pub unsafe fn IUnknown_AddRef(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:38acc17a31e7
pub unsafe fn IUnknown_QueryInterface(This: *mut IUnknown, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:aa234a85a98a
pub unsafe fn IUnknown_Release(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
pub type REFIID = *const IID; // gen:c79168ffaea6
pub const S_FALSE: HRESULT = ((1) as HRESULT); // gen:b1b8213e7dac
pub const S_OK: HRESULT = ((0) as HRESULT); // gen:9969a2c48b97
pub const VFW_E_BUFFER_OVERFLOW: HRESULT = ((0x8004020Du32) as HRESULT); // gen:fe4f17cf354b
pub const VFW_E_ENUM_OUT_OF_SYNC: HRESULT = ((0x80040203u32) as HRESULT); // gen:0c43fdccc3a5
pub const VFW_E_INVALIDMEDIATYPE: HRESULT = ((0x80040200u32) as HRESULT); // gen:b6c0db19d55e
pub const VFW_E_INVALID_DIRECTION: HRESULT = ((0x80040208u32) as HRESULT); // gen:a471c8598eab
pub const VFW_E_MEDIA_TIME_NOT_SET: HRESULT = ((0x80040251u32) as HRESULT); // gen:86472083ff5b
pub const VFW_E_NOT_COMMITTED: HRESULT = ((0x80040211u32) as HRESULT); // gen:a245d0ec36bf
pub const VFW_E_NOT_CONNECTED: HRESULT = ((0x80040209u32) as HRESULT); // gen:6f0710f9a94d
pub const VFW_E_NOT_STOPPED: HRESULT = ((0x80040224u32) as HRESULT); // gen:068984e01c59
pub const VFW_E_SAMPLE_TIME_NOT_SET: HRESULT = ((0x80040249u32) as HRESULT); // gen:b2adc6cdb5cf
pub const VFW_E_START_TIME_AFTER_END: HRESULT = ((0x80040228u32) as HRESULT); // gen:d0b9124ed63b
pub const VFW_E_TYPE_NOT_ACCEPTED: HRESULT = ((0x8004022Au32) as HRESULT); // gen:43dd54fc9c89
pub const VFW_S_CANT_CUE: HRESULT = ((0x00040268) as HRESULT); // gen:ca8ba2ccbafb
pub const VFW_S_NOPREVIEWPIN: HRESULT = ((0x0004027E) as HRESULT); // gen:25ef51085228
pub const VFW_S_NO_MORE_ITEMS: HRESULT = ((0x00040103) as HRESULT); // gen:acb1e74c7aec
pub const VFW_S_NO_STOP_TIME: HRESULT = ((0x00040270) as HRESULT); // gen:d286d5e4c2f4
pub use crate::{FCC, ICCompressEnd, ICCompressGetFormat, ICCompressGetFormatSize, ICCompressQuery, IsEqualIID, V_BSTR, V_I4, V_VT};
// ==== end SDK header macros ====

// ==== port macros: the module's own C macros (generated -- `rustconv port macros`) ====
// dll/directx/wine/qcap/avimux.c:28: #define ALIGN(x) ((x+1)/2*2) // gen:9ed6e58a74ee
#[allow(unused_macros)]
macro_rules! ALIGN {
    ($x:expr $(,)?) => {
        (::win32macros_rust::c_arith::c_mul(::win32macros_rust::c_arith::c_div((::win32macros_rust::c_arith::c_add($x, 1i32)), 2i32), 2i32))
    };
}
#[allow(unused_imports)]
pub(crate) use ALIGN;
// dll/directx/wine/qcap/vfwcapture.c:27: #define V4L_CALL(func, params) E_NOTIMPL // gen:5cf18f753a37
#[allow(unused_macros)]
macro_rules! V4L_CALL {
    ($func:expr, $params:expr $(,)?) => {
        (E_NOTIMPL)
    };
}
#[allow(unused_imports)]
pub(crate) use V4L_CALL;
// ==== end port macros ====

// ==== hand: FOURCC chunk ids (aviriff.h `FCC`, vfw.h `mmioFOURCC`) ====
// Both macros pack ch0 into the LOW byte, i.e. `from_le_bytes` of the four characters.
// Resolve could not take them: the facts pass refuses a function-like macro in the value.
pub const ckidAVISUPERINDEX: FOURCC = u32::from_le_bytes(*b"indx"); // aviriff.h:194
pub const ckidMAINAVIHEADER: FOURCC = u32::from_le_bytes(*b"avih"); // aviriff.h:53
pub const ckidSTREAMHEADER: FOURCC = u32::from_le_bytes(*b"strh"); // aviriff.h:88, vfw.h:893
pub const ckidSTREAMFORMAT: FOURCC = u32::from_le_bytes(*b"strf"); // vfw.h:894
pub const streamtypeVIDEO: FOURCC = u32::from_le_bytes(*b"vids"); // vfw.h:904
