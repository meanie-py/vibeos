//! strmbase-rust prelude — the single import surface the translated modules use.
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
pub use win32macros_rust::{ALIGN_UP, ARRAYSIZE, ARRAY_SIZE, ASSERT, C_ASSERT, CopyMemory, DBG_TYPECHECK, DBG_UNREFERENCED_LOCAL_VARIABLE, DECLARE_CONST_UNICODE_STRING, DPRINT1, DWLP_DLGPROC, DWLP_MSGRESULT, DWLP_USER, ERR_ON, FAILED_UNEXPECTEDLY, FD_SET, FD_ZERO, FIELD_OFFSET, FIXME_ON, GET_WHEEL_DELTA_WPARAM, GET_X_LPARAM, GET_Y_LPARAM, GetAValue, GetBValue, GetGValue, GetRValue, HIBYTE, HIWORD, HRESULT_FROM_WIN32, HandleToUlong, IDE_SET_ADVANCE_PIO_MODE, IDE_SET_DEFAULT_PIO_MODE, IDE_SET_MWDMA_MODE, IDE_SET_SWDMA_MODE, IDE_SET_UDMA_MODE, INVALID_HANDLE_VALUE, IS_INTRESOURCE, InitializeObjectAttributes, IntToPtr, InterlockedCompareExchange, InterlockedCompareExchangePointer, InterlockedDecrement, InterlockedDecrement64, InterlockedExchange, InterlockedExchangePointer, InterlockedIncrement, InterlockedIncrement64, IsContainerPartition, IsEqualGUID, IsFTPartition, IsRecognizedPartition, LANGIDFROMLCID, LOBYTE, LOWORD, LongToHandle, LongToPtr, MAKEINTATOM, MAKEINTRESOURCEA, MAKEINTRESOURCEW, MAKELANGID, MAKELCID, MAKELONG, MAKEWORD, MoveMemory, PAGE_ROUND_UP, PRIMARYLANGID, PtrToInt, PtrToLong, PtrToUint, PtrToUlong, RGB, RGBA, RTL_CONSTANT_STRING, RTL_CONTAINS_FIELD, RTL_FIELD_SIZE, RTL_NUMBER_OF, RTL_NUMBER_OF_FIELD, RTL_SIZEOF_THROUGH_FIELD, RtlCopyMemory, RtlFillMemory, RtlGetProcessHeap, RtlMoveMemory, RtlSecureZeroMemory, RtlZeroMemory, SORTIDFROMLCID, SRB_STATUS, SUBLANGID, SecureZeroMemory, TRACE_ON, UIntToPtr, ULongToHandle, ULongToPtr, UNICODE_NULL, UNIMPLEMENTED_DBGBREAK, UNREACHABLE, UNREFERENCED_PARAMETER, UintToPtr, UlongToHandle, UlongToPtr, WARN_ON, WINE_ERR, WINE_ERR_, WINE_FIXME, WINE_FIXME_, WINE_TRACE, WINE_TRACE_, WINE_WARN, WINE_WARN_, ZeroMemory, __HRESULT_FROM_WIN32, __debugbreak, __p___argc, __p___argv, __p___wargv, __p__environ, __p__pgmptr, __p__wenviron, __p__wpgmptr, __wine_dprintf, __wine_is_debug_on, _byteswap_uint64, _byteswap_ulong, _byteswap_ushort, _countof, debugstr_a, debugstr_an, debugstr_fourcc, debugstr_guid, debugstr_time, debugstr_variant, debugstr_vt, debugstr_w, debugstr_wn, heap_alloc, heap_alloc_zero, heap_calloc, heap_free, heap_realloc, iswalnum, iswalpha, iswcntrl, iswdigit, iswgraph, iswlower, iswprint, iswpunct, iswspace, iswupper, iswxdigit, lrintf, strlenW, tolowerW, wide_bytes, wine_dbgstr_a, wine_dbgstr_fourcc, wine_dbgstr_guid, wine_dbgstr_longlong, wine_dbgstr_point, wine_dbgstr_rect, wine_dbgstr_variant, wine_dbgstr_vt, wine_dbgstr_w};

// The island re-exports the base NT identity: pub use ntdll_sys::nt::*;

// ==== port resolve: tree consensus (generated -- re-run `rustconv port resolve`) ====
pub const AM_SEEKING_AbsolutePositioning: AM_SEEKING_SeekingFlags = AM_SEEKING_SeekingFlags_AM_SEEKING_AbsolutePositioning; // island enum // gen:f57558033a9a
pub const AM_SEEKING_CanGetDuration: AM_SEEKING_SeekingCapabilities = AM_SEEKING_SeekingCapabilities_AM_SEEKING_CanGetDuration; // island enum // gen:7d07b36a8942
pub const AM_SEEKING_CanGetStopPos: AM_SEEKING_SeekingCapabilities = AM_SEEKING_SeekingCapabilities_AM_SEEKING_CanGetStopPos; // island enum // gen:f6d848f124f9
pub const AM_SEEKING_CanSeekAbsolute: AM_SEEKING_SeekingCapabilities = AM_SEEKING_SeekingCapabilities_AM_SEEKING_CanSeekAbsolute; // island enum // gen:88d419523598
pub const AM_SEEKING_CanSeekBackwards: AM_SEEKING_SeekingCapabilities = AM_SEEKING_SeekingCapabilities_AM_SEEKING_CanSeekBackwards; // island enum // gen:9e9209032095
pub const AM_SEEKING_CanSeekForwards: AM_SEEKING_SeekingCapabilities = AM_SEEKING_SeekingCapabilities_AM_SEEKING_CanSeekForwards; // island enum // gen:d4521939c942
pub const AM_SEEKING_IncrementalPositioning: AM_SEEKING_SeekingFlags = AM_SEEKING_SeekingFlags_AM_SEEKING_IncrementalPositioning; // island enum // gen:ae9eb41e9964
pub const AM_SEEKING_NoPositioning: AM_SEEKING_SeekingFlags = AM_SEEKING_SeekingFlags_AM_SEEKING_NoPositioning; // island enum // gen:b087562bf3bb
pub const AM_SEEKING_RelativePositioning: AM_SEEKING_SeekingFlags = AM_SEEKING_SeekingFlags_AM_SEEKING_RelativePositioning; // island enum // gen:8a6f2f79f96e
pub const AM_SEEKING_ReturnTime: AM_SEEKING_SeekingFlags = AM_SEEKING_SeekingFlags_AM_SEEKING_ReturnTime; // island enum // gen:29b1290ff5a3
pub const CLSCTX_INPROC_SERVER: DWORD = 0x1; // acppage-rust/src/prelude.rs // gen:b43ac871f918
pub const EC_COMPLETE: u32 = 1; // evr-rust/src/types_amd64.rs // gen:fd41c63a2ab7
pub const Famine: tagQualityMessageType = tagQualityMessageType_Famine; // island enum // gen:3d8e2bfb12fa
pub const Flood: tagQualityMessageType = tagQualityMessageType_Flood; // island enum // gen:06bfee1a6296
pub const IMediaPosition_tid: strmbase_type_id = strmbase_type_id_IMediaPosition_tid; // island enum // gen:c77637310df3
pub const PINDIR_INPUT: _PinDirection = _PinDirection_PINDIR_INPUT; // island enum // gen:2902775cbcf7
pub const PINDIR_OUTPUT: _PinDirection = _PinDirection_PINDIR_OUTPUT; // island enum // gen:2fd95f9ee6ea
pub const State_Paused: _FilterState = _FilterState_State_Paused; // island enum // gen:b14b70855898
pub const State_Running: _FilterState = _FilterState_State_Running; // island enum // gen:2413622763d1
pub const State_Stopped: _FilterState = _FilterState_State_Stopped; // island enum // gen:c1dc0b45a622
extern "C" {
    pub fn __wine_dbg_get_channel_flags(channel: *mut __wine_debug_channel) -> ::core::ffi::c_uchar; // winegdi-rust/src/types_i386.rs // gen:87d449b869a7
    pub fn ros_dbg_log( cls: ::core::ffi::c_uint, ch: *mut __wine_debug_channel, file: *const ::core::ffi::c_char, func: *const ::core::ffi::c_char, line: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ... ) -> ::core::ffi::c_int; // winegdi-rust/src/types_i386.rs // gen:3291f684b033
    pub fn wine_dbg_sprintf(format: *const ::core::ffi::c_char, ...) -> *const ::core::ffi::c_char; // winegdi-rust/src/types_i386.rs // gen:64f2d13938b7
    pub static AM_INTERFACESETID_Standard: GUID; // mfplat-rust/src/types_amd64.rs // gen:a3529a5cbef1
    pub static AM_KSCATEGORY_AUDIO: GUID; // mfplat-rust/src/types_amd64.rs // gen:59af6cf9fdc7
    pub static AM_KSCATEGORY_CAPTURE: GUID; // mfplat-rust/src/types_amd64.rs // gen:a74bee1a0c14
    pub static AM_KSCATEGORY_CROSSBAR: GUID; // mfplat-rust/src/types_amd64.rs // gen:639a1ea9c7ed
    pub static AM_KSCATEGORY_DATACOMPRESSOR: GUID; // mfplat-rust/src/types_amd64.rs // gen:4f030f1f68a4
    pub static AM_KSCATEGORY_RENDER: GUID; // mfplat-rust/src/types_amd64.rs // gen:5b60d3cd37ea
    pub static AM_KSCATEGORY_SPLITTER: GUID; // mfplat-rust/src/types_amd64.rs // gen:00dae902fa78
    pub static AM_KSCATEGORY_TVAUDIO: GUID; // mfplat-rust/src/types_amd64.rs // gen:bfaf7423f21f
    pub static AM_KSCATEGORY_TVTUNER: GUID; // mfplat-rust/src/types_amd64.rs // gen:2f9e710f4e1e
    pub static AM_KSCATEGORY_VBICODEC: GUID; // mfplat-rust/src/types_amd64.rs // gen:e112279d17e8
    pub static AM_KSCATEGORY_VBICODEC_MI: GUID; // mfplat-rust/src/types_amd64.rs // gen:ecdadb2da546
    pub static AM_KSCATEGORY_VIDEO: GUID; // mfplat-rust/src/types_amd64.rs // gen:9d31575aba80
    pub static AM_KSPROPSETID_AC3: GUID; // mfplat-rust/src/types_amd64.rs // gen:4013738fa062
    pub static AM_KSPROPSETID_CopyProt: GUID; // mfplat-rust/src/types_amd64.rs // gen:d5525f7fe26b
    pub static AM_KSPROPSETID_DVD_RateChange: GUID; // mfplat-rust/src/types_amd64.rs // gen:237dff07f4ec
    pub static AM_KSPROPSETID_DvdKaraoke: GUID; // mfplat-rust/src/types_amd64.rs // gen:f12d3fa52dc0
    pub static AM_KSPROPSETID_DvdSubPic: GUID; // mfplat-rust/src/types_amd64.rs // gen:662ef503cd2f
    pub static AM_KSPROPSETID_FrameStep: GUID; // mfplat-rust/src/types_amd64.rs // gen:92b09f42b905
    pub static AM_KSPROPSETID_MPEG4_MediaType_Attributes: GUID; // mfplat-rust/src/types_amd64.rs // gen:cd262e6b7ccb
    pub static AM_KSPROPSETID_TSRateChange: GUID; // mfplat-rust/src/types_amd64.rs // gen:223aea9f8995
    pub static FORMAT_DVD_LPCMAudio: GUID; // mfplat-rust/src/types_amd64.rs // gen:638b527f6249
    pub static FORMAT_DolbyAC3: GUID; // mfplat-rust/src/types_amd64.rs // gen:ca4dcb466a66
    pub static FORMAT_MPEG2Audio: GUID; // mfplat-rust/src/types_amd64.rs // gen:d03f4cb4dc88
    pub static FORMAT_MPEG2Video: GUID; // mfplat-rust/src/types_amd64.rs // gen:a007351cd779
    pub static FORMAT_MPEG2_VIDEO: GUID; // mfplat-rust/src/types_amd64.rs // gen:3f767a48d6c9
    pub static FORMAT_VIDEOINFO2: GUID; // mfplat-rust/src/types_amd64.rs // gen:781e1f4562ca
    pub static GUID_NULL: IID; // evr-rust/src/types_amd64.rs // gen:baf72c332eee
    pub static IID_IKsControl: GUID; // mfplat-rust/src/types_amd64.rs // gen:f28993ca8cdf
    pub static IID_IKsDataTypeHandler: GUID; // mfplat-rust/src/types_amd64.rs // gen:ae1b7fa16258
    pub static IID_IKsInterfaceHandler: GUID; // mfplat-rust/src/types_amd64.rs // gen:b2153e640ed6
    pub static IID_IKsPin: GUID; // mfplat-rust/src/types_amd64.rs // gen:8af628cf94d7
    pub static IID_IKsPinFactory: GUID; // mfplat-rust/src/types_amd64.rs // gen:25442659b2c0
    pub static MEDIASUBTYPE_ATSC_SI: GUID; // mfplat-rust/src/types_amd64.rs // gen:db8b23e50577
    pub static MEDIASUBTYPE_DOLBY_AC3: GUID; // mfplat-rust/src/types_amd64.rs // gen:536b6566068c
    pub static MEDIASUBTYPE_DTS: GUID; // mfplat-rust/src/types_amd64.rs // gen:b68099677d98
    pub static MEDIASUBTYPE_DVB_SI: GUID; // mfplat-rust/src/types_amd64.rs // gen:e82ddbe47134
    pub static MEDIASUBTYPE_DVD_LPCM_AUDIO: GUID; // mfplat-rust/src/types_amd64.rs // gen:483e5001772c
    pub static MEDIASUBTYPE_DVD_NAVIGATION_DSI: GUID; // mfplat-rust/src/types_amd64.rs // gen:5a71aab0406b
    pub static MEDIASUBTYPE_DVD_NAVIGATION_PCI: GUID; // mfplat-rust/src/types_amd64.rs // gen:7f1d5513f9cd
    pub static MEDIASUBTYPE_DVD_NAVIGATION_PROVIDER: GUID; // mfplat-rust/src/types_amd64.rs // gen:c41ec9efe2bd
    pub static MEDIASUBTYPE_DVD_SUBPICTURE: GUID; // mfplat-rust/src/types_amd64.rs // gen:da0e6a08dc96
    pub static MEDIASUBTYPE_ISDB_SI: GUID; // mfplat-rust/src/types_amd64.rs // gen:03158bb8d321
    pub static MEDIASUBTYPE_MPEG2DATA: GUID; // mfplat-rust/src/types_amd64.rs // gen:a4c6fcf2addc
    pub static MEDIASUBTYPE_MPEG2_AUDIO: GUID; // mfplat-rust/src/types_amd64.rs // gen:ad0717e2f27a
    pub static MEDIASUBTYPE_MPEG2_PBDA_TRANSPORT_PROCESSED: GUID; // mfplat-rust/src/types_amd64.rs // gen:93a61bee90bf
    pub static MEDIASUBTYPE_MPEG2_PBDA_TRANSPORT_RAW: GUID; // mfplat-rust/src/types_amd64.rs // gen:2c9e373d81f4
    pub static MEDIASUBTYPE_MPEG2_PROGRAM: GUID; // mfplat-rust/src/types_amd64.rs // gen:59161fb96b05
    pub static MEDIASUBTYPE_MPEG2_TRANSPORT: GUID; // mfplat-rust/src/types_amd64.rs // gen:4f9e009580f7
    pub static MEDIASUBTYPE_MPEG2_TRANSPORT_STRIDE: GUID; // mfplat-rust/src/types_amd64.rs // gen:76903d74bb9f
    pub static MEDIASUBTYPE_MPEG2_UDCR_TRANSPORT: GUID; // mfplat-rust/src/types_amd64.rs // gen:4bc4fe028b73
    pub static MEDIASUBTYPE_MPEG2_VERSIONED_TABLES: GUID; // mfplat-rust/src/types_amd64.rs // gen:223beae20277
    pub static MEDIASUBTYPE_MPEG2_VIDEO: GUID; // mfplat-rust/src/types_amd64.rs // gen:c9bd134ce274
    pub static MEDIASUBTYPE_MPEG2_WMDRM_TRANSPORT: GUID; // mfplat-rust/src/types_amd64.rs // gen:3c5c47c07b06
    pub static MEDIASUBTYPE_SDDS: GUID; // mfplat-rust/src/types_amd64.rs // gen:2bd4bf3f67d9
    pub static MEDIASUBTYPE_TIF_SI: GUID; // mfplat-rust/src/types_amd64.rs // gen:33f4c3d815af
    pub static MEDIATYPE_DVD_ENCRYPTED_PACK: GUID; // mfplat-rust/src/types_amd64.rs // gen:456b0e1743ef
    pub static MEDIATYPE_DVD_NAVIGATION: GUID; // mfplat-rust/src/types_amd64.rs // gen:b6e26efa733c
    pub static MEDIATYPE_MPEG2_PACK: GUID; // mfplat-rust/src/types_amd64.rs // gen:94ef00e6eff6
    pub static MEDIATYPE_MPEG2_PES: GUID; // mfplat-rust/src/types_amd64.rs // gen:da26414668f1
    pub static MEDIATYPE_MPEG2_SECTIONS: GUID; // mfplat-rust/src/types_amd64.rs // gen:60bf25d81de0
}
extern "system" {
    pub fn CloseHandle(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:4a43278b42fd
    pub fn CoCreateInstance( rclsid: *const CLSID, pUnkOuter: LPUNKNOWN, dwClsContext: DWORD, iid: *const IID, ppv: *mut LPVOID, ) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:37c979b076a1
    pub fn CoTaskMemAlloc(size: SIZE_T) -> LPVOID; // aclui-rust/src/types_i386.rs // gen:08edf66ac946
    pub fn CoTaskMemFree(ptr: LPVOID); // aclui-rust/src/types_i386.rs // gen:846a5162273d
    pub fn CreateEventW( arg1: LPSECURITY_ATTRIBUTES, bManualReset: BOOL, bInitialState: BOOL, lpName: LPCWSTR, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:f162982b6326
    pub fn DeleteCriticalSection(arg1: PCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:7893eb6ab4e4
    pub fn EnterCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:b4d73724c7aa
    pub fn InitializeCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:4cc9a88dd118
    pub fn InitializeCriticalSectionEx( lpCriticalSection: LPCRITICAL_SECTION, dwSpinCount: u32, Flags: u32, ) -> BOOL; // msvcrt-sys/src/bindgen_i386.rs // gen:90fdae6c8e87
    pub fn IsRectEmpty(arg1: LPCRECT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:56044909b2d0
    pub fn LeaveCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:d32c25758174
    pub fn LoadRegTypeLib( arg1: *const GUID, arg2: WORD, arg3: WORD, arg4: LCID, arg5: *mut *mut ITypeLib, ) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:ebb4b88a684c
    pub fn ResetEvent(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:f83aa24fa569
    pub fn SetEvent(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:198f85e2baee
    pub fn WaitForMultipleObjects( nCount: DWORD, lpHandles: *const HANDLE, bWaitAll: BOOL, dwMilliseconds: DWORD, ) -> DWORD; // aclui-rust/src/types_i386.rs // gen:3fdba2409d32
    pub fn WaitForSingleObject(hHandle: HANDLE, dwMilliseconds: DWORD) -> DWORD; // aclui-rust/src/types_i386.rs // gen:0d4f240a125e
    pub fn lstrcmpW(arg1: LPCWSTR, arg2: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:4862658b57c4
    pub fn lstrcpyW(lpString1: LPWSTR, lpString2: LPCWSTR) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:eea6eb419b40
    pub fn lstrcpynW(arg1: LPWSTR, arg2: LPCWSTR, arg3: ::core::ffi::c_int) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:0abd4a9770ae
    pub fn lstrlenW(arg1: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:244f3df56f54
}
// ==== end port resolve ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, RtlUnicodeStringPrintf, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbLengthW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfExW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};
pub use conutils_h::{AnsiText, Binary, CON_STREAM, CON_STREAM_MODE, CON_WRITE_FUNC, ConInitStdStreams, ConInitStdStreamsAndMode, ConMsgPrintf, ConMsgPuts, ConPrintf, ConPrintfV, ConPuts, ConResMsgPrintf, ConResMsgPrintfEx, ConResPrintf, ConResPrintfEx, ConResPrintfV, ConResPuts, ConResPutsEx, ConSetThreadUILanguage, ConStdStreamsSetCacheCodePage, ConStreamGetOSHandle, ConStreamInit, ConStreamInitEx, ConStreamSetCacheCodePage, ConStreamSetMode, ConStreamSetOSHandle, ConStreamWrite, ConWrite, INVALID_CP, K32LoadStringW, PCON_STREAM, StdErr, StdIn, StdOut, UTF16Text, UTF8Text, WideText, csStdErr, csStdIn, csStdOut};
pub use winelist_rust::{list_add_after, list_add_before, list_add_head, list_add_tail, list_count, list_empty, list_head, list_init, list_move_head, list_move_tail, list_next, list_prev, list_remove, list_tail};

// ==== port facts: constants evaluated by clang from the C headers (generated -- `rustconv port resolve`) ====
// ==== end port facts ====

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// ==== end port local types ====

// ==== port externs: C functions declared outside the island -- c2rust signature, clang calling convention (generated -- `rustconv port resolve`) ====
pub use win32macros_rust::WINE_ERR as ERR; // sdk alias
pub use win32macros_rust::WINE_FIXME as FIXME; // sdk alias
pub use win32macros_rust::WINE_TRACE as TRACE; // sdk alias
pub use win32macros_rust::WINE_WARN as WARN; // sdk alias
// ==== end port externs ====

// ==== port resolve: wine debug channels (generated) ====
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
#[macro_export] macro_rules! IsEqualIID { ($p0:expr, $p1:expr $(,)?) => { (((memcmp((($p0) as _), (($p1) as _), ((core::mem::size_of::<GUID>()) as _))) as isize == 0) as c_int) }; } // gen:aa85287a8771
pub const E_FAIL: HRESULT = ((0x80004005u32) as HRESULT); // gen:1275c1cb9e8d
pub const E_INVALIDARG: HRESULT = ((0x80070057u32) as HRESULT); // gen:cd8a52171603
pub const E_NOINTERFACE: HRESULT = ((0x80004002u32) as HRESULT); // gen:80daa5b2ffa6
pub const E_NOTIMPL: HRESULT = ((0x80004001u32) as HRESULT); // gen:cbf314acc21c
pub const E_OUTOFMEMORY: HRESULT = ((0x8007000Eu32) as HRESULT); // gen:98bee37aa995
pub const E_POINTER: HRESULT = ((0x80004003u32) as HRESULT); // gen:f72eeacc5d42
pub const E_UNEXPECTED: HRESULT = ((0x8000FFFFu32) as HRESULT); // gen:c1fe647c5e73
#[inline] // gen:4fd176083aab
pub unsafe fn IBaseFilter_AddRef(This: *mut IBaseFilter) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:cf9c7cfd4955
pub unsafe fn IBaseFilter_Release(This: *mut IBaseFilter) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:ca77a65d2411
pub unsafe fn IEnumMediaTypes_AddRef(This: *mut IEnumMediaTypes) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:e1d275be3439
pub unsafe fn IEnumMediaTypes_Next(This: *mut IEnumMediaTypes, cMediaTypes: ULONG, ppMediaTypes: *mut *mut AM_MEDIA_TYPE, pcFetched: *mut ULONG) -> HRESULT { ((*(*This).lpVtbl).Next.unwrap_unchecked())(This, cMediaTypes, ppMediaTypes, pcFetched) } // widl C wrapper
#[inline] // gen:c7c483144e7f
pub unsafe fn IEnumMediaTypes_Release(This: *mut IEnumMediaTypes) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:464c9affa59a
pub unsafe fn IEnumMediaTypes_Skip(This: *mut IEnumMediaTypes, cMediaTypes: ULONG) -> HRESULT { ((*(*This).lpVtbl).Skip.unwrap_unchecked())(This, cMediaTypes) } // widl C wrapper
#[inline] // gen:b8b805f79e9e
pub unsafe fn IEnumPins_AddRef(This: *mut IEnumPins) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:bb494bfbcc3b
pub unsafe fn IEnumPins_Skip(This: *mut IEnumPins, cPins: ULONG) -> HRESULT { ((*(*This).lpVtbl).Skip.unwrap_unchecked())(This, cPins) } // widl C wrapper
#[inline] // gen:682686eeeae4
pub unsafe fn IFilterGraph_AddRef(This: *mut IFilterGraph) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:761d063f076e
pub unsafe fn IFilterGraph_QueryInterface(This: *mut IFilterGraph, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:e7f5d49ad562
pub unsafe fn IMediaEventSink_Notify(This: *mut IMediaEventSink, EventCode: LONG, EventParam1: LONG_PTR, EventParam2: LONG_PTR) -> HRESULT { ((*(*This).lpVtbl).Notify.unwrap_unchecked())(This, EventCode, EventParam1, EventParam2) } // widl C wrapper
#[inline] // gen:294f12e8e0ee
pub unsafe fn IMediaEventSink_Release(This: *mut IMediaEventSink) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:38bab4ddeea6
pub unsafe fn IMediaPosition_CanSeekBackward(This: *mut IMediaPosition, pCanSeekBackward: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).CanSeekBackward.unwrap_unchecked())(This, pCanSeekBackward) } // widl C wrapper
#[inline] // gen:b2ae6249e1ea
pub unsafe fn IMediaPosition_CanSeekForward(This: *mut IMediaPosition, pCanSeekForward: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).CanSeekForward.unwrap_unchecked())(This, pCanSeekForward) } // widl C wrapper
#[inline] // gen:e210c489121d
pub unsafe fn IMediaPosition_Release(This: *mut IMediaPosition) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:36901f40575e
pub unsafe fn IMediaPosition_get_CurrentPosition(This: *mut IMediaPosition, pllTime: *mut REFTIME) -> HRESULT { ((*(*This).lpVtbl).get_CurrentPosition.unwrap_unchecked())(This, pllTime) } // widl C wrapper
#[inline] // gen:3977bd8b6a66
pub unsafe fn IMediaPosition_get_Duration(This: *mut IMediaPosition, plength: *mut REFTIME) -> HRESULT { ((*(*This).lpVtbl).get_Duration.unwrap_unchecked())(This, plength) } // widl C wrapper
#[inline] // gen:2c4532c0aa60
pub unsafe fn IMediaPosition_get_PrerollTime(This: *mut IMediaPosition, pllTime: *mut REFTIME) -> HRESULT { ((*(*This).lpVtbl).get_PrerollTime.unwrap_unchecked())(This, pllTime) } // widl C wrapper
#[inline] // gen:9ebeb700a2d5
pub unsafe fn IMediaPosition_get_Rate(This: *mut IMediaPosition, pdRate: *mut f64) -> HRESULT { ((*(*This).lpVtbl).get_Rate.unwrap_unchecked())(This, pdRate) } // widl C wrapper
#[inline] // gen:ab42637f427c
pub unsafe fn IMediaPosition_get_StopTime(This: *mut IMediaPosition, pllTime: *mut REFTIME) -> HRESULT { ((*(*This).lpVtbl).get_StopTime.unwrap_unchecked())(This, pllTime) } // widl C wrapper
#[inline] // gen:f49f3e393bb8
pub unsafe fn IMediaPosition_put_CurrentPosition(This: *mut IMediaPosition, llTime: REFTIME) -> HRESULT { ((*(*This).lpVtbl).put_CurrentPosition.unwrap_unchecked())(This, llTime) } // widl C wrapper
#[inline] // gen:2e39c45d2248
pub unsafe fn IMediaPosition_put_PrerollTime(This: *mut IMediaPosition, llTime: REFTIME) -> HRESULT { ((*(*This).lpVtbl).put_PrerollTime.unwrap_unchecked())(This, llTime) } // widl C wrapper
#[inline] // gen:e4a922c16289
pub unsafe fn IMediaPosition_put_Rate(This: *mut IMediaPosition, dRate: f64) -> HRESULT { ((*(*This).lpVtbl).put_Rate.unwrap_unchecked())(This, dRate) } // widl C wrapper
#[inline] // gen:25a675bcf3ce
pub unsafe fn IMediaPosition_put_StopTime(This: *mut IMediaPosition, llTime: REFTIME) -> HRESULT { ((*(*This).lpVtbl).put_StopTime.unwrap_unchecked())(This, llTime) } // widl C wrapper
#[inline] // gen:13df63af0bd8
pub unsafe fn IMediaSample_GetMediaType(This: *mut IMediaSample, ppMediaType: *mut *mut AM_MEDIA_TYPE) -> HRESULT { ((*(*This).lpVtbl).GetMediaType.unwrap_unchecked())(This, ppMediaType) } // widl C wrapper
#[inline] // gen:3951092866d0
pub unsafe fn IMediaSample_GetTime(This: *mut IMediaSample, pTimeStart: *mut REFERENCE_TIME, pTimeEnd: *mut REFERENCE_TIME) -> HRESULT { ((*(*This).lpVtbl).GetTime.unwrap_unchecked())(This, pTimeStart, pTimeEnd) } // widl C wrapper
#[inline] // gen:7e1ea9f04782
pub unsafe fn IMediaSeeking_CheckCapabilities(This: *mut IMediaSeeking, pCapabilities: *mut DWORD) -> HRESULT { ((*(*This).lpVtbl).CheckCapabilities.unwrap_unchecked())(This, pCapabilities) } // widl C wrapper
#[inline] // gen:a493b6cd85e0
pub unsafe fn IMediaSeeking_ConvertTimeFormat(This: *mut IMediaSeeking, pTarget: *mut LONGLONG, pTargetFormat: *const GUID, Source: LONGLONG, pSourceFormat: *const GUID) -> HRESULT { ((*(*This).lpVtbl).ConvertTimeFormat.unwrap_unchecked())(This, pTarget, pTargetFormat, Source, pSourceFormat) } // widl C wrapper
#[inline] // gen:220771d09a80
pub unsafe fn IMediaSeeking_GetAvailable(This: *mut IMediaSeeking, pEarliest: *mut LONGLONG, pLatest: *mut LONGLONG) -> HRESULT { ((*(*This).lpVtbl).GetAvailable.unwrap_unchecked())(This, pEarliest, pLatest) } // widl C wrapper
#[inline] // gen:5c282f9d86ae
pub unsafe fn IMediaSeeking_GetCapabilities(This: *mut IMediaSeeking, pCapabilities: *mut DWORD) -> HRESULT { ((*(*This).lpVtbl).GetCapabilities.unwrap_unchecked())(This, pCapabilities) } // widl C wrapper
#[inline] // gen:acea297e6ecf
pub unsafe fn IMediaSeeking_GetCurrentPosition(This: *mut IMediaSeeking, pCurrent: *mut LONGLONG) -> HRESULT { ((*(*This).lpVtbl).GetCurrentPosition.unwrap_unchecked())(This, pCurrent) } // widl C wrapper
#[inline] // gen:31079dbbd068
pub unsafe fn IMediaSeeking_GetDuration(This: *mut IMediaSeeking, pDuration: *mut LONGLONG) -> HRESULT { ((*(*This).lpVtbl).GetDuration.unwrap_unchecked())(This, pDuration) } // widl C wrapper
#[inline] // gen:c365c4b646bf
pub unsafe fn IMediaSeeking_GetPositions(This: *mut IMediaSeeking, pCurrent: *mut LONGLONG, pStop: *mut LONGLONG) -> HRESULT { ((*(*This).lpVtbl).GetPositions.unwrap_unchecked())(This, pCurrent, pStop) } // widl C wrapper
#[inline] // gen:00a46ddd7bf0
pub unsafe fn IMediaSeeking_GetPreroll(This: *mut IMediaSeeking, pllPreroll: *mut LONGLONG) -> HRESULT { ((*(*This).lpVtbl).GetPreroll.unwrap_unchecked())(This, pllPreroll) } // widl C wrapper
#[inline] // gen:0d128a995306
pub unsafe fn IMediaSeeking_GetRate(This: *mut IMediaSeeking, pdRate: *mut f64) -> HRESULT { ((*(*This).lpVtbl).GetRate.unwrap_unchecked())(This, pdRate) } // widl C wrapper
#[inline] // gen:bbb75a59a859
pub unsafe fn IMediaSeeking_GetStopPosition(This: *mut IMediaSeeking, pStop: *mut LONGLONG) -> HRESULT { ((*(*This).lpVtbl).GetStopPosition.unwrap_unchecked())(This, pStop) } // widl C wrapper
#[inline] // gen:a560e5bc5364
pub unsafe fn IMediaSeeking_GetTimeFormat(This: *mut IMediaSeeking, pFormat: *mut GUID) -> HRESULT { ((*(*This).lpVtbl).GetTimeFormat.unwrap_unchecked())(This, pFormat) } // widl C wrapper
#[inline] // gen:4640a5e50c05
pub unsafe fn IMediaSeeking_IsFormatSupported(This: *mut IMediaSeeking, pFormat: *const GUID) -> HRESULT { ((*(*This).lpVtbl).IsFormatSupported.unwrap_unchecked())(This, pFormat) } // widl C wrapper
#[inline] // gen:dc10d141a1e9
pub unsafe fn IMediaSeeking_IsUsingTimeFormat(This: *mut IMediaSeeking, pFormat: *const GUID) -> HRESULT { ((*(*This).lpVtbl).IsUsingTimeFormat.unwrap_unchecked())(This, pFormat) } // widl C wrapper
#[inline] // gen:14b79e027f06
pub unsafe fn IMediaSeeking_QueryPreferredFormat(This: *mut IMediaSeeking, pFormat: *mut GUID) -> HRESULT { ((*(*This).lpVtbl).QueryPreferredFormat.unwrap_unchecked())(This, pFormat) } // widl C wrapper
#[inline] // gen:a1cd0419d8b3
pub unsafe fn IMediaSeeking_Release(This: *mut IMediaSeeking) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:5ff5130e7291
pub unsafe fn IMediaSeeking_SetPositions(This: *mut IMediaSeeking, pCurrent: *mut LONGLONG, dwCurrentFlags: DWORD, pStop: *mut LONGLONG, dwStopFlags: DWORD) -> HRESULT { ((*(*This).lpVtbl).SetPositions.unwrap_unchecked())(This, pCurrent, dwCurrentFlags, pStop, dwStopFlags) } // widl C wrapper
#[inline] // gen:278f85016538
pub unsafe fn IMediaSeeking_SetRate(This: *mut IMediaSeeking, dRate: f64) -> HRESULT { ((*(*This).lpVtbl).SetRate.unwrap_unchecked())(This, dRate) } // widl C wrapper
#[inline] // gen:c2f61dd92a71
pub unsafe fn IMediaSeeking_SetTimeFormat(This: *mut IMediaSeeking, pFormat: *const GUID) -> HRESULT { ((*(*This).lpVtbl).SetTimeFormat.unwrap_unchecked())(This, pFormat) } // widl C wrapper
#[inline] // gen:c7d906687c86
pub unsafe fn IMemAllocator_AddRef(This: *mut IMemAllocator) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:7211da6f6c74
pub unsafe fn IMemAllocator_Release(This: *mut IMemAllocator) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:d8ccd7eebdab
pub unsafe fn IMemInputPin_GetAllocator(This: *mut IMemInputPin, ppAllocator: *mut *mut IMemAllocator) -> HRESULT { ((*(*This).lpVtbl).GetAllocator.unwrap_unchecked())(This, ppAllocator) } // widl C wrapper
#[inline] // gen:55aec7c9e97d
pub unsafe fn IMemInputPin_GetAllocatorRequirements(This: *mut IMemInputPin, pProps: *mut ALLOCATOR_PROPERTIES) -> HRESULT { ((*(*This).lpVtbl).GetAllocatorRequirements.unwrap_unchecked())(This, pProps) } // widl C wrapper
#[inline] // gen:e05f0206e5fc
pub unsafe fn IMemInputPin_NotifyAllocator(This: *mut IMemInputPin, pAllocator: *mut IMemAllocator, bReadOnly: BOOL) -> HRESULT { ((*(*This).lpVtbl).NotifyAllocator.unwrap_unchecked())(This, pAllocator, bReadOnly) } // widl C wrapper
#[inline] // gen:c4371a4b6fdb
pub unsafe fn IMemInputPin_Receive(This: *mut IMemInputPin, pSample: *mut IMediaSample) -> HRESULT { ((*(*This).lpVtbl).Receive.unwrap_unchecked())(This, pSample) } // widl C wrapper
#[inline] // gen:1a1a493be669
pub unsafe fn IMemInputPin_Release(This: *mut IMemInputPin) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:c21039cb289d
pub unsafe fn IPin_AddRef(This: *mut IPin) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:b5d649677d51
pub unsafe fn IPin_BeginFlush(This: *mut IPin) -> HRESULT { ((*(*This).lpVtbl).BeginFlush.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:edb8751cdd1a
pub unsafe fn IPin_ConnectedTo(This: *mut IPin, pPin: *mut *mut IPin) -> HRESULT { ((*(*This).lpVtbl).ConnectedTo.unwrap_unchecked())(This, pPin) } // widl C wrapper
#[inline] // gen:49dcc41ddabc
pub unsafe fn IPin_Disconnect(This: *mut IPin) -> HRESULT { ((*(*This).lpVtbl).Disconnect.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:85b57be86d8d
pub unsafe fn IPin_EndFlush(This: *mut IPin) -> HRESULT { ((*(*This).lpVtbl).EndFlush.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:61311070fc22
pub unsafe fn IPin_EndOfStream(This: *mut IPin) -> HRESULT { ((*(*This).lpVtbl).EndOfStream.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:2f234ece8668
pub unsafe fn IPin_EnumMediaTypes(This: *mut IPin, ppEnum: *mut *mut IEnumMediaTypes) -> HRESULT { ((*(*This).lpVtbl).EnumMediaTypes.unwrap_unchecked())(This, ppEnum) } // widl C wrapper
#[inline] // gen:596d25077ea6
pub unsafe fn IPin_NewSegment(This: *mut IPin, tStart: REFERENCE_TIME, tStop: REFERENCE_TIME, dRate: f64) -> HRESULT { ((*(*This).lpVtbl).NewSegment.unwrap_unchecked())(This, tStart, tStop, dRate) } // widl C wrapper
#[inline] // gen:2040501a8c37
pub unsafe fn IPin_QueryDirection(This: *mut IPin, pPinDir: *mut PIN_DIRECTION) -> HRESULT { ((*(*This).lpVtbl).QueryDirection.unwrap_unchecked())(This, pPinDir) } // widl C wrapper
#[inline] // gen:9c1e5b15e80e
pub unsafe fn IPin_QueryInterface(This: *mut IPin, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:a965aa104bff
pub unsafe fn IPin_ReceiveConnection(This: *mut IPin, pConnector: *mut IPin, pmt: *const AM_MEDIA_TYPE) -> HRESULT { ((*(*This).lpVtbl).ReceiveConnection.unwrap_unchecked())(This, pConnector, pmt) } // widl C wrapper
#[inline] // gen:dbbb41c5d551
pub unsafe fn IPin_Release(This: *mut IPin) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:bf92d30dd1d1
pub unsafe fn IQualityControl_Notify(This: *mut IQualityControl, pSelf: *mut IBaseFilter, q: Quality) -> HRESULT { ((*(*This).lpVtbl).Notify.unwrap_unchecked())(This, pSelf, q) } // widl C wrapper
#[inline] // gen:c2fe7e05d81f
pub unsafe fn IQualityControl_Release(This: *mut IQualityControl) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:73d8cdb9c42d
pub unsafe fn IReferenceClock_AddRef(This: *mut IReferenceClock) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:d098bc113e1b
pub unsafe fn IReferenceClock_AdviseTime(This: *mut IReferenceClock, baseTime: REFERENCE_TIME, streamTime: REFERENCE_TIME, hEvent: HEVENT, pdwAdviseCookie: *mut DWORD_PTR) -> HRESULT { ((*(*This).lpVtbl).AdviseTime.unwrap_unchecked())(This, baseTime, streamTime, hEvent, pdwAdviseCookie) } // widl C wrapper
#[inline] // gen:1137c42638f3
pub unsafe fn IReferenceClock_GetTime(This: *mut IReferenceClock, pTime: *mut REFERENCE_TIME) -> HRESULT { ((*(*This).lpVtbl).GetTime.unwrap_unchecked())(This, pTime) } // widl C wrapper
#[inline] // gen:10d7957abd0b
pub unsafe fn IReferenceClock_Release(This: *mut IReferenceClock) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:c67879103b55
pub unsafe fn IReferenceClock_Unadvise(This: *mut IReferenceClock, dwAdviseCookie: DWORD_PTR) -> HRESULT { ((*(*This).lpVtbl).Unadvise.unwrap_unchecked())(This, dwAdviseCookie) } // widl C wrapper
#[inline] // gen:81bca1b2b876
pub unsafe fn ISeekingPassThru_Init(This: *mut ISeekingPassThru, bSupportRendering: BOOL, pPin: *mut IPin) -> HRESULT { ((*(*This).lpVtbl).Init.unwrap_unchecked())(This, bSupportRendering, pPin) } // widl C wrapper
#[inline] // gen:3bd05b3f957e
pub unsafe fn ITypeInfo_AddRef(This: *mut ITypeInfo) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:93881e12eb8c
pub unsafe fn ITypeInfo_GetIDsOfNames(This: *mut ITypeInfo, rgszNames: *mut LPOLESTR, cNames: UINT, pMemId: *mut MEMBERID) -> HRESULT { ((*(*This).lpVtbl).GetIDsOfNames.unwrap_unchecked())(This, rgszNames, cNames, pMemId) } // widl C wrapper
#[inline] // gen:5f2092d45c2f
pub unsafe fn ITypeInfo_Invoke(This: *mut ITypeInfo, pvInstance: PVOID, memid: MEMBERID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).Invoke.unwrap_unchecked())(This, pvInstance, memid, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr) } // widl C wrapper
#[inline] // gen:6efeb03b8a4a
pub unsafe fn ITypeInfo_Release(This: *mut ITypeInfo) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:990088eb9f80
pub unsafe fn ITypeLib_GetTypeInfoOfGuid(This: *mut ITypeLib, guid: *const GUID, ppTinfo: *mut *mut ITypeInfo) -> HRESULT { ((*(*This).lpVtbl).GetTypeInfoOfGuid.unwrap_unchecked())(This, guid, ppTinfo) } // widl C wrapper
#[inline] // gen:dd27972783fa
pub unsafe fn ITypeLib_Release(This: *mut ITypeLib) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:6ad0b58c268c
pub unsafe fn IUnknown_AddRef(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:38acc17a31e7
pub unsafe fn IUnknown_QueryInterface(This: *mut IUnknown, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:aa234a85a98a
pub unsafe fn IUnknown_Release(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
pub const LOCALE_SYSTEM_DEFAULT: DWORD = ((((((((0x0) as USHORT)) as DWORD) << 16) | ((((((((((0x02) as USHORT)) as c_int) << 10) | ((((0x00) as USHORT)) as c_int))) as USHORT)) as DWORD))) as DWORD); // gen:2e6e0be784d6
pub type REFIID = *const IID; // gen:c79168ffaea6
pub const S_FALSE: HRESULT = ((1) as HRESULT); // gen:b1b8213e7dac
pub const S_OK: HRESULT = ((0) as HRESULT); // gen:9969a2c48b97
pub const VFW_E_ALREADY_CONNECTED: HRESULT = ((0x80040204u32) as HRESULT); // gen:24efc6923c04
pub const VFW_E_ENUM_OUT_OF_SYNC: HRESULT = ((0x80040203u32) as HRESULT); // gen:0c43fdccc3a5
pub const VFW_E_INVALID_DIRECTION: HRESULT = ((0x80040208u32) as HRESULT); // gen:a471c8598eab
pub const VFW_E_NOT_CONNECTED: HRESULT = ((0x80040209u32) as HRESULT); // gen:6f0710f9a94d
pub const VFW_E_NOT_FOUND: HRESULT = ((0x80040216u32) as HRESULT); // gen:ff922b6f09eb
pub const VFW_E_NOT_STOPPED: HRESULT = ((0x80040224u32) as HRESULT); // gen:068984e01c59
pub const VFW_E_NO_ACCEPTABLE_TYPES: HRESULT = ((0x80040207u32) as HRESULT); // gen:361e27fdab27
pub const VFW_E_NO_ALLOCATOR: HRESULT = ((0x8004020Au32) as HRESULT); // gen:bad36a564433
pub const VFW_E_TYPE_NOT_ACCEPTED: HRESULT = ((0x8004022Au32) as HRESULT); // gen:43dd54fc9c89
pub const VFW_E_UNSUPPORTED_AUDIO: HRESULT = ((0x8004025Cu32) as HRESULT); // gen:c5bbeb7b2156
pub const VFW_E_WRONG_STATE: HRESULT = ((0x80040227u32) as HRESULT); // gen:52d1a15b3ca5
pub const VFW_S_STATE_INTERMEDIATE: HRESULT = ((0x00040237) as HRESULT); // gen:132d6c1b8828
pub use crate::{IsEqualIID};
// ==== end SDK header macros ====

// ==== port macros: the module's own C macros (generated -- `rustconv port macros`) ====
// sdk/lib/strmbase/qualitycontrol.c:125: #define DO_RUNNING_AVG(avg, val, size) (((val) + ((size)-1) * (avg)) / (size)) // gen:452cc6ddc680
#[allow(unused_macros)]
macro_rules! DO_RUNNING_AVG {
    ($avg:expr, $val:expr, $size:expr $(,)?) => {
        (::win32macros_rust::c_arith::c_div((::win32macros_rust::c_arith::c_add(($val), ::win32macros_rust::c_arith::c_mul((::win32macros_rust::c_arith::c_sub(($size), 1i32)), ($avg)))), ($size)))
    };
}
#[allow(unused_imports)]
pub(crate) use DO_RUNNING_AVG;
// sdk/lib/strmbase/qualitycontrol.c:128: #define UPDATE_RUNNING_AVG(avg, val) DO_RUNNING_AVG(avg,val,8) // gen:c6783bdd6ba5
#[allow(unused_macros)]
macro_rules! UPDATE_RUNNING_AVG {
    ($avg:expr, $val:expr $(,)?) => {
        DO_RUNNING_AVG!($avg, $val, 8)
    };
}
#[allow(unused_imports)]
pub(crate) use UPDATE_RUNNING_AVG;
// sdk/lib/strmbase/qualitycontrol.c:134: #define UPDATE_RUNNING_AVG_N(avg, val) DO_RUNNING_AVG(avg,val,4) // gen:f88a2940b38e
#[allow(unused_macros)]
macro_rules! UPDATE_RUNNING_AVG_N {
    ($avg:expr, $val:expr $(,)?) => {
        DO_RUNNING_AVG!($avg, $val, 4)
    };
}
#[allow(unused_imports)]
pub(crate) use UPDATE_RUNNING_AVG_N;
// sdk/lib/strmbase/qualitycontrol.c:133: #define UPDATE_RUNNING_AVG_P(avg, val) DO_RUNNING_AVG(avg,val,16) // gen:4541a64b55aa
#[allow(unused_macros)]
macro_rules! UPDATE_RUNNING_AVG_P {
    ($avg:expr, $val:expr $(,)?) => {
        DO_RUNNING_AVG!($avg, $val, 16)
    };
}
#[allow(unused_imports)]
pub(crate) use UPDATE_RUNNING_AVG_P;
// ==== end port macros ====
