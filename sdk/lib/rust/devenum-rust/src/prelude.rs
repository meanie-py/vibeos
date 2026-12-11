//! devenum-rust prelude — the single import surface the translated modules use.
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

// ==== port facts: constants evaluated by clang from the C headers (generated -- `rustconv port resolve`) ====
pub const VT_ARRAY: i32 = 0x2000; // clang, createdevenum.c
pub const VT_BSTR: i32 = 8; // clang, createdevenum.c
pub const VT_I4: i32 = 3; // clang, createdevenum.c
pub const VT_UI1: i32 = 0x11; // clang, createdevenum.c
// ==== end port facts ====

// ==== port resolve: tree consensus (generated -- re-run `rustconv port resolve`) ====
pub const CLSCTX_ALL: DWORD = 0x17; // appwiz-rust/src/prelude.rs // gen:268eceb591b9
pub const CLSCTX_INPROC: u32 = 3; // cleanmgr-rust/src/prelude.rs // gen:cb5fecedc5ff
pub const CLSCTX_INPROC_SERVER: DWORD = 0x1; // acppage-rust/src/prelude.rs // gen:b43ac871f918
pub const DEVICE_CODEC: device_type = device_type_DEVICE_CODEC; // island enum // gen:a95299e2c1bf
pub const DEVICE_DMO: device_type = device_type_DEVICE_DMO; // island enum // gen:f4b5f4c88f9c
pub const DEVICE_FILTER: device_type = device_type_DEVICE_FILTER; // island enum // gen:0621b086e4e7
pub const ICTYPE_VIDEO: DWORD = 0x63646976; // comctl32-rust/src/prelude.rs // gen:f757dc7bf81f
pub const VT_EMPTY: u16 = 0; // cabview-rust/src/prelude.rs // gen:cd816230e75b
extern "C" {
    pub fn calloc(_NumOfElements: usize, _SizeOfElements: usize) -> *mut ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:ac9fcfaa03b4
    pub fn free(_Memory: *mut ::core::ffi::c_void); // tftpd-rust/src/types_i386.rs // gen:129efe726342
    pub fn malloc(_Size: usize) -> *mut ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:0a85876e0f04
    pub fn realloc(_Memory: *mut ::core::ffi::c_void, _NewSize: usize) -> *mut ::core::ffi::c_void; // tftpd-rust/src/types_i386.rs // gen:005a307f30f1
    #[link_name = "_snwprintf"]
    pub fn swprintf(s: *mut u16, n: usize, fmt: *const u16, ...) -> c_int; // comdlg32-rust/src/prelude.rs // gen:190a2356c9e8
    pub fn wcscat(_Dest: *mut u16, _Source: *const u16) -> *mut u16; // tftpd-rust/src/types_i386.rs // gen:767b1e10ba3e
    pub fn wcschr(_Str: *const u16, _Ch: u16) -> *const u16; // tftpd-rust/src/types_i386.rs // gen:353263a15129
    pub fn wcscmp(_Str1: *const u16, _Str2: *const u16) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs // gen:2fd78daa01b3
    pub fn wcscpy(_Dest: *mut u16, _Source: *const u16) -> *mut u16; // tftpd-rust/src/types_i386.rs // gen:7dd539a8e42e
    pub fn wcslen(_Str: *const u16) -> usize; // tftpd-rust/src/types_i386.rs // gen:9965a43d4532
    pub fn wcsncmp(_Str1: *const u16, _Str2: *const u16, _MaxCount: usize) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs // gen:a98bda7b6939
    pub static CLSID_AVICo: GUID; // amstream-rust/src/types_amd64.rs // gen:c47996d8b233
    pub static CLSID_AVIMIDIRender: GUID; // amstream-rust/src/types_amd64.rs // gen:57e30ed42d13
    pub static CLSID_AudioCompressorCategory: GUID; // amstream-rust/src/types_amd64.rs // gen:651aa5755d6c
    pub static CLSID_AudioInputDeviceCategory: GUID; // amstream-rust/src/types_amd64.rs // gen:f921d7630e33
    pub static CLSID_AudioRecord: GUID; // amstream-rust/src/types_amd64.rs // gen:a30efe520ea0
    pub static CLSID_AudioRender: GUID; // amstream-rust/src/types_amd64.rs // gen:f0ed130e21bc
    pub static CLSID_AudioRendererCategory: GUID; // amstream-rust/src/types_amd64.rs // gen:d75e53ab6bb9
    pub static CLSID_CDeviceMoniker: GUID; // amstream-rust/src/types_amd64.rs // gen:a295d3a3d62f
    pub static CLSID_DSoundRender: GUID; // amstream-rust/src/types_amd64.rs // gen:c2ca17d08d57
    pub static CLSID_DeviceControlCategory: GUID; // amstream-rust/src/types_amd64.rs // gen:e7f823465a8c
    pub static CLSID_FilterMapper2: GUID; // amstream-rust/src/types_amd64.rs // gen:841301346121
    pub static CLSID_LegacyAmFilterCategory: GUID; // amstream-rust/src/types_amd64.rs // gen:2a0264e4726e
    pub static CLSID_MidiRendererCategory: GUID; // amstream-rust/src/types_amd64.rs // gen:2c58d173d251
    pub static CLSID_SystemDeviceEnum: GUID; // amstream-rust/src/types_amd64.rs // gen:c9b1010280a7
    pub static CLSID_TransmitCategory: GUID; // amstream-rust/src/types_amd64.rs // gen:a88077f11c09
    pub static CLSID_VfwCapture: GUID; // amstream-rust/src/types_amd64.rs // gen:ee5a77ce3f90
    pub static CLSID_VideoCompressorCategory: GUID; // amstream-rust/src/types_amd64.rs // gen:f10454942db9
    pub static CLSID_VideoInputDeviceCategory: GUID; // amstream-rust/src/types_amd64.rs // gen:76bff633162e
    pub static GUID_NULL: IID; // evr-rust/src/types_amd64.rs // gen:baf72c332eee
    pub static MEDIASUBTYPE_None: GUID; // amstream-rust/src/types_amd64.rs // gen:c0cd9469cbcd
    pub static MEDIASUBTYPE_PCM: GUID; // amstream-rust/src/types_amd64.rs // gen:df5ef974fc10
    pub static MEDIATYPE_Audio: GUID; // amstream-rust/src/types_amd64.rs // gen:29b9259507db
    pub static MEDIATYPE_Midi: GUID; // amstream-rust/src/types_amd64.rs // gen:747c2be6e2a7
    pub static MEDIATYPE_Video: GUID; // amstream-rust/src/types_amd64.rs // gen:2cafaa9a64a4
}
extern "system" {
    pub fn CLSIDFromString(arg1: LPCOLESTR, arg2: LPCLSID) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:027bd053c436
    pub fn CoCreateInstance( rclsid: *const CLSID, pUnkOuter: LPUNKNOWN, dwClsContext: DWORD, iid: *const IID, ppv: *mut LPVOID, ) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:37c979b076a1
    pub fn CoTaskMemAlloc(size: SIZE_T) -> LPVOID; // aclui-rust/src/types_i386.rs // gen:08edf66ac946
    pub fn CoTaskMemFree(ptr: LPVOID); // aclui-rust/src/types_i386.rs // gen:846a5162273d
    pub fn CoTaskMemRealloc(ptr: LPVOID, size: SIZE_T) -> LPVOID; // aclui-rust/src/types_i386.rs // gen:4860dc8f7b8c
    pub fn CreateBindCtx(reserved: DWORD, ppbc: *mut LPBC) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:1679e744220f
    pub fn DirectSoundEnumerateW(_: LPDSENUMCALLBACKW, _: LPVOID) -> HRESULT; // dxdiag-rust/src/prelude.rs // gen:6845a1a9e64d
    pub fn ICClose(hic: HIC) -> LRESULT; // quartz-rust/src/prelude.rs // gen:9382e63815b9
    pub fn RegCloseKey(hKey: HKEY) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:d83c13224bef
    pub fn RegCreateKeyExW( hKey: HKEY, lpSubKey: LPCWSTR, Reserved: DWORD, lpClass: LPWSTR, dwOptions: DWORD, samDesired: REGSAM, lpSecurityAttributes: LPSECURITY_ATTRIBUTES, phkResult: PHKEY, lpdwDisposition: PDWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:987a8cb30309
    pub fn RegDeleteTreeW(arg1: HKEY, arg2: LPCWSTR) -> LSTATUS; // fontext-rust/src/types_i386.rs // gen:7e9cdd05f4e1
    pub fn RegEnumKeyExW( hKey: HKEY, dwIndex: DWORD, lpName: LPWSTR, lpcchName: LPDWORD, lpReserved: LPDWORD, lpClass: LPWSTR, lpcchClass: LPDWORD, lpftLastWriteTime: PFILETIME, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:8762af9c2c00
    pub fn RegEnumKeyW(hKey: HKEY, dwIndex: DWORD, lpName: LPWSTR, cchName: DWORD) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:28185a2f7567
    pub fn RegOpenKeyExW( arg1: HKEY, arg2: LPCWSTR, arg3: DWORD, arg4: REGSAM, arg5: PHKEY, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:a5045db5aff0
    pub fn RegOpenKeyW(arg1: HKEY, arg2: LPCWSTR, arg3: PHKEY) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:e1e8c8c8bfe6
    pub fn RegQueryInfoKeyW( hKey: HKEY, lpClass: LPWSTR, lpcchClass: LPDWORD, lpReserved: LPDWORD, lpcSubKeys: LPDWORD, lpcbMaxSubKeyLen: LPDWORD, lpcbMaxClassLen: LPDWORD, lpcValues: LPDWORD, lpcbMaxValueNameLen: LPDWORD, lpcbMaxValueLen: LPDWORD, lpcbSecurityDescriptor: LPDWORD, lpftLastWriteTime: PFILETIME, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:39a7cbd12206
    pub fn RegQueryValueExW( hKey: HKEY, lpValueName: LPCWSTR, lpReserved: LPDWORD, lpType: LPDWORD, lpData: LPBYTE, lpcbData: LPDWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:cef016468a4f
    pub fn RegSetValueExW( hKey: HKEY, lpValueName: LPCWSTR, Reserved: DWORD, dwType: DWORD, lpData: *const BYTE, cbData: DWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:0e225f333c0f
    pub fn SafeArrayAccessData( arg1: *mut SAFEARRAY, arg2: *mut *mut ::core::ffi::c_void, ) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:a317d39637f0
    pub fn SafeArrayCreate(arg1: ::core::ffi::c_ushort, arg2: UINT, arg3: *mut SAFEARRAYBOUND) -> *mut SAFEARRAY; // msctf-rust/src/types_i386.rs // gen:0be7f8c96e97
    pub fn SafeArrayCreateVector(arg1: ::core::ffi::c_ushort, arg2: LONG, arg3: ULONG) -> *mut SAFEARRAY; // msctf-rust/src/types_i386.rs // gen:f479b416d4f8
    pub fn SafeArrayGetLBound(arg1: *mut SAFEARRAY, arg2: UINT, arg3: *mut LONG) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:41abbb0c0670
    pub fn SafeArrayGetUBound(arg1: *mut SAFEARRAY, arg2: UINT, arg3: *mut LONG) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:db5b48036143
    pub fn SafeArrayUnaccessData(arg1: *mut SAFEARRAY) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:ba1bb9061edb
    pub fn StringFromGUID2(id: *const GUID, str_: LPOLESTR, cmax: INT) -> INT; // aclui-rust/src/types_i386.rs // gen:e4bd2163ab64
    pub fn SysAllocString(arg1: *const OLECHAR) -> BSTR; // msctf-rust/src/types_i386.rs // gen:03b4c5b87ae3
    pub fn SysAllocStringLen(arg1: *const OLECHAR, ui: UINT) -> BSTR; // msctf-rust/src/types_i386.rs // gen:7656d3e73f6d
    pub fn VariantClear(arg1: *mut VARIANT) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:8c6dc22b6e59
    pub fn VariantInit(arg1: *mut VARIANT); // msctf-rust/src/types_i386.rs // gen:fca98c79a4f1
    pub fn capGetDriverDescriptionW(wDriverIndex: WORD, lpszName: LPWSTR, cbName: INT, lpszVer: LPWSTR, cbVer: INT,) -> BOOL; // avicap32-rust/src/avicap32/avicap32.rs // gen:ebf366232fc0
    pub fn lstrcpynW(arg1: LPWSTR, arg2: LPCWSTR, arg3: ::core::ffi::c_int) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:0abd4a9770ae
    pub fn midiOutGetDevCapsW(uDeviceID: UINT_PTR, pmoc: LPMIDIOUTCAPSW, cbmoc: UINT) -> MMRESULT; // dsound-rust/src/types_i386.rs // gen:8b3e34bc618d
    pub fn midiOutGetNumDevs() -> UINT; // dsound-rust/src/types_i386.rs // gen:1f78786dd7c1
    pub fn waveInGetDevCapsW(uDeviceID: UINT_PTR, pwic: LPWAVEINCAPSW, cbwic: UINT) -> MMRESULT; // dsound-rust/src/types_i386.rs // gen:c9101bb7d612
    pub fn waveInGetNumDevs() -> UINT; // dsound-rust/src/types_i386.rs // gen:9a7ba7f417e9
    pub fn waveOutGetDevCapsW(arg1: UINT_PTR, arg2: LPWAVEOUTCAPSW, arg3: UINT) -> MMRESULT; // dsound-rust/src/types_i386.rs // gen:a1c0e20598ce
    pub fn waveOutGetNumDevs() -> UINT; // dsound-rust/src/types_i386.rs // gen:d98b97c904ea
}
// ==== end port resolve ====

// ==== port resolve: cross-TU definitions (generated) ====
pub use crate::devenum::mediacatenum::enum_moniker_create;
// ==== end cross-TU definitions ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, RtlUnicodeStringPrintf, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbLengthW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfExW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};
pub use conutils_h::{AnsiText, Binary, CON_STREAM, CON_STREAM_MODE, CON_WRITE_FUNC, ConInitStdStreams, ConInitStdStreamsAndMode, ConMsgPrintf, ConMsgPuts, ConPrintf, ConPrintfV, ConPuts, ConResMsgPrintf, ConResMsgPrintfEx, ConResPrintf, ConResPrintfEx, ConResPrintfV, ConResPuts, ConResPutsEx, ConSetThreadUILanguage, ConStdStreamsSetCacheCodePage, ConStreamGetOSHandle, ConStreamInit, ConStreamInitEx, ConStreamSetCacheCodePage, ConStreamSetMode, ConStreamSetOSHandle, ConStreamWrite, ConWrite, INVALID_CP, K32LoadStringW, PCON_STREAM, StdErr, StdIn, StdOut, UTF16Text, UTF8Text, WideText, csStdErr, csStdIn, csStdOut};

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// ==== end port local types ====

// ==== port externs: C functions declared outside the island -- c2rust signature, clang calling convention (generated -- `rustconv port resolve`) ====
extern "C" {
    pub fn __wine_register_resources_new() -> HRESULT; // devenum_main.c
    pub fn __wine_unregister_resources_new() -> HRESULT; // devenum_main.c
    pub fn _wcsdup(_Str: *const u16) -> *mut u16; // tftpd-rust/src/types_i386.rs
    pub fn _wcsicmp(_Str1: *const u16, _Str2: *const u16) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs
    pub fn ros_dbg_log(
        cls: __wine_debug_class,
        ch: *mut __wine_debug_channel,
        file: *const ::core::ffi::c_char,
        func: *const ::core::ffi::c_char,
        line: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int; // createdevenum.c
}
extern "system" {
    pub fn DMOEnum(
        _: *const GUID,
        _: DWORD,
        _: DWORD,
        _: *const DMO_PARTIAL_MEDIATYPE,
        _: DWORD,
        _: *const DMO_PARTIAL_MEDIATYPE,
        _: *mut *mut IEnumDMO,
    ) -> HRESULT; // mediacatenum.c
    pub fn DMOGetName(_: *const CLSID, _: *mut WCHAR) -> HRESULT; // mediacatenum.c
    pub fn DMOGetTypes(
        _: *const CLSID,
        _: ULONG,
        _: *mut ULONG,
        _: *mut DMO_PARTIAL_MEDIATYPE,
        _: ULONG,
        _: *mut ULONG,
        _: *mut DMO_PARTIAL_MEDIATYPE,
    ) -> HRESULT; // mediacatenum.c
    pub fn ICGetInfo(hic: HIC, picinfo: *mut ICINFO, cb: DWORD) -> LRESULT; // createdevenum.c
    pub fn ICInfo(fccType: DWORD, fccHandler: DWORD, lpicinfo: *mut ICINFO) -> BOOL; // createdevenum.c
    pub fn ICOpen(fccType: DWORD, fccHandler: DWORD, wMode: UINT) -> HIC; // createdevenum.c
}
pub use crate::prelude::__wine_register_resources_new as __wine_register_resources; // sdk alias
pub use crate::prelude::__wine_unregister_resources_new as __wine_unregister_resources; // sdk alias
pub use crate::prelude::_wcsdup as wcsdup; // sdk alias
pub use crate::prelude::_wcsicmp as wcsicmp; // sdk alias
// ==== end port externs ====

// ==== port resolve: wine debug channels (generated) ====
pub type __wine_debug_class = ::core::ffi::c_int; // enum, wine/debug.h
#[repr(C)]
pub struct __wine_debug_channel { // wine/debug.h
    pub flags: ::core::ffi::c_uchar,
    pub name: [::core::ffi::c_char; 15],
}
pub static mut __wine_dbch_devenum: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x64\x65\x76\x65\x6e\x75\x6d\x00\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch___default: *mut __wine_debug_channel =
    unsafe { &raw mut __wine_dbch_devenum };
// ==== end wine debug channels ====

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

// ==== port macros: SDK header macros, lowered from the preprocessor's own expansion (generated -- re-run `rustconv port macros`) ====
#[macro_export] macro_rules! IsEqualCLSID { ($p0:expr, $p1:expr $(,)?) => { (((memcmp((($p0) as _), (($p1) as _), ((core::mem::size_of::<GUID>()) as _))) as isize == 0) as c_int) }; } // gen:f2d273a54bca
#[macro_export] macro_rules! V_ARRAY { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.parray }; } // gen:3d65c5e7153c
#[macro_export] macro_rules! V_BSTR { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.bstrVal }; } // gen:4066e24ecd24
#[macro_export] macro_rules! V_I4 { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.lVal }; } // gen:2acba8bc60fa
#[macro_export] macro_rules! V_VT { ($p0:expr $(,)?) => { (*$p0).n1.n2.vt }; } // gen:bb0eb6ad6416
#[macro_export] macro_rules! max { ($p0:expr, $p1:expr $(,)?) => { (if ((($p0 > $p1) as c_int)) as isize != 0 { $p0 } else { $p1 }) }; } // gen:29bb71d79dfd
pub const CLASS_E_CLASSNOTAVAILABLE: HRESULT = ((0x80040111u32) as HRESULT); // gen:1197fd83f980
pub const CLASS_E_NOAGGREGATION: HRESULT = ((0x80040110u32) as HRESULT); // gen:01676cfea511
pub const E_ACCESSDENIED: HRESULT = ((0x80070005u32) as HRESULT); // gen:97ace9e06777
pub const E_INVALIDARG: HRESULT = ((0x80070057u32) as HRESULT); // gen:cd8a52171603
pub const E_NOINTERFACE: HRESULT = ((0x80004002u32) as HRESULT); // gen:80daa5b2ffa6
pub const E_NOTIMPL: HRESULT = ((0x80004001u32) as HRESULT); // gen:cbf314acc21c
pub const E_OUTOFMEMORY: HRESULT = ((0x8007000Eu32) as HRESULT); // gen:98bee37aa995
pub const E_POINTER: HRESULT = ((0x80004003u32) as HRESULT); // gen:f72eeacc5d42
pub const HKEY_CLASSES_ROOT: HKEY = ((((((0x80000000u32) as LONG)) as LONG_PTR)) as HKEY); // gen:76d941b315d7
pub const HKEY_CURRENT_USER: HKEY = ((((((0x80000001u32) as LONG)) as LONG_PTR)) as HKEY); // gen:f003d9cba1a1
#[inline] // gen:864fc7ff34a3
pub unsafe fn IAMFilterData_CreateFilterData(This: *mut IAMFilterData, regfilter: *mut REGFILTER2, data: *mut *mut BYTE, size: *mut ULONG) -> HRESULT { ((*(*This).lpVtbl).CreateFilterData.unwrap_unchecked())(This, regfilter, data, size) } // widl C wrapper
#[inline] // gen:99d859c35d27
pub unsafe fn IAMFilterData_Release(This: *mut IAMFilterData) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:6f23f50a8915
pub unsafe fn IBindCtx_Release(This: *mut IBindCtx) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:dc9a16403a7a
pub unsafe fn IClassFactory_AddRef(This: *mut IClassFactory) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:cadbabb17eeb
pub unsafe fn IClassFactory_QueryInterface(This: *mut IClassFactory, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:41838816031e
pub unsafe fn ICreateDevEnum_AddRef(This: *mut ICreateDevEnum) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:dbf338b45263
pub unsafe fn IDMOWrapperFilter_Init(This: *mut IDMOWrapperFilter, clsid: *const CLSID, category: *const CLSID) -> HRESULT { ((*(*This).lpVtbl).Init.unwrap_unchecked())(This, clsid, category) } // widl C wrapper
#[inline] // gen:4c7fc83d4e80
pub unsafe fn IDMOWrapperFilter_QueryInterface(This: *mut IDMOWrapperFilter, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:dd0decbceebe
pub unsafe fn IDMOWrapperFilter_Release(This: *mut IDMOWrapperFilter) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:75c709fa3b61
pub unsafe fn IEnumDMO_Next(This: *mut IEnumDMO, cItemsToFetch: DWORD, pCLSID: *mut CLSID, Names: *mut *mut WCHAR, pcItemsFetched: *mut DWORD) -> HRESULT { ((*(*This).lpVtbl).Next.unwrap_unchecked())(This, cItemsToFetch, pCLSID, Names, pcItemsFetched) } // widl C wrapper
#[inline] // gen:576010adeac8
pub unsafe fn IEnumDMO_Release(This: *mut IEnumDMO) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:a2f3c0ec7f2d
pub unsafe fn IEnumDMO_Reset(This: *mut IEnumDMO) -> HRESULT { ((*(*This).lpVtbl).Reset.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:f45a0752d913
pub unsafe fn IEnumDMO_Skip(This: *mut IEnumDMO, cItemsToSkip: DWORD) -> HRESULT { ((*(*This).lpVtbl).Skip.unwrap_unchecked())(This, cItemsToSkip) } // widl C wrapper
#[inline] // gen:1b9cab79ed9e
pub unsafe fn IEnumMoniker_AddRef(This: *mut IEnumMoniker) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:d698f3022267
pub unsafe fn IEnumMoniker_Next(This: *mut IEnumMoniker, celt: ULONG, rgelt: *mut *mut IMoniker, pceltFetched: *mut ULONG) -> HRESULT { ((*(*This).lpVtbl).Next.unwrap_unchecked())(This, celt, rgelt, pceltFetched) } // widl C wrapper
#[inline] // gen:a81ab1aa6edb
pub unsafe fn IEnumMoniker_Release(This: *mut IEnumMoniker) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:53ca78f630a5
pub unsafe fn IEnumMoniker_Reset(This: *mut IEnumMoniker) -> HRESULT { ((*(*This).lpVtbl).Reset.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:aa1dca159b2d
pub unsafe fn IFilterMapper2_CreateCategory(This: *mut IFilterMapper2, clsidCategory: *const CLSID, dwCategoryMerit: DWORD, Description: LPCWSTR) -> HRESULT { ((*(*This).lpVtbl).CreateCategory.unwrap_unchecked())(This, clsidCategory, dwCategoryMerit, Description) } // widl C wrapper
#[inline] // gen:24265bd162a3
pub unsafe fn IFilterMapper2_Release(This: *mut IFilterMapper2) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:da886eba39c7
pub unsafe fn IMoniker_AddRef(This: *mut IMoniker) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:7a3284198eb0
pub unsafe fn IMoniker_BindToStorage(This: *mut IMoniker, pbc: *mut IBindCtx, pmkToLeft: *mut IMoniker, riid: *const IID, ppvObj: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).BindToStorage.unwrap_unchecked())(This, pbc, pmkToLeft, riid, ppvObj) } // widl C wrapper
#[inline] // gen:03078e2abb39
pub unsafe fn IMoniker_GetClassID(This: *mut IMoniker, pClassID: *mut CLSID) -> HRESULT { ((*(*This).lpVtbl).GetClassID.unwrap_unchecked())(This, pClassID) } // widl C wrapper
#[inline] // gen:a73daeddcc95
pub unsafe fn IMoniker_GetDisplayName(This: *mut IMoniker, pbc: *mut IBindCtx, pmkToLeft: *mut IMoniker, ppszDisplayName: *mut LPOLESTR) -> HRESULT { ((*(*This).lpVtbl).GetDisplayName.unwrap_unchecked())(This, pbc, pmkToLeft, ppszDisplayName) } // widl C wrapper
#[inline] // gen:614795dfe34f
pub unsafe fn IMoniker_Release(This: *mut IMoniker) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:2439ed27f616
pub unsafe fn IParseDisplayName_AddRef(This: *mut IParseDisplayName) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:2d2a8f29212a
pub unsafe fn IParseDisplayName_ParseDisplayName(This: *mut IParseDisplayName, pbc: *mut IBindCtx, pszDisplayName: LPOLESTR, pchEaten: *mut ULONG, ppmkOut: *mut *mut IMoniker) -> HRESULT { ((*(*This).lpVtbl).ParseDisplayName.unwrap_unchecked())(This, pbc, pszDisplayName, pchEaten, ppmkOut) } // widl C wrapper
#[inline] // gen:68e5ba5444e3
pub unsafe fn IParseDisplayName_Release(This: *mut IParseDisplayName) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:3419e79287c1
pub unsafe fn IPersistPropertyBag_Load(This: *mut IPersistPropertyBag, pPropBag: *mut IPropertyBag, pErrorLog: *mut IErrorLog) -> HRESULT { ((*(*This).lpVtbl).Load.unwrap_unchecked())(This, pPropBag, pErrorLog) } // widl C wrapper
#[inline] // gen:c62c66abb6b8
pub unsafe fn IPersistPropertyBag_Release(This: *mut IPersistPropertyBag) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:714bd34d5f34
pub unsafe fn IPropertyBag_AddRef(This: *mut IPropertyBag) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:4fc8c1efeb41
pub unsafe fn IPropertyBag_Read(This: *mut IPropertyBag, pszPropName: LPCOLESTR, pVar: *mut VARIANT, pErrorLog: *mut IErrorLog) -> HRESULT { ((*(*This).lpVtbl).Read.unwrap_unchecked())(This, pszPropName, pVar, pErrorLog) } // widl C wrapper
#[inline] // gen:649f7e739631
pub unsafe fn IPropertyBag_Release(This: *mut IPropertyBag) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:b69c86059611
pub unsafe fn IPropertyBag_Write(This: *mut IPropertyBag, pszPropName: LPCOLESTR, pVar: *mut VARIANT) -> HRESULT { ((*(*This).lpVtbl).Write.unwrap_unchecked())(This, pszPropName, pVar) } // widl C wrapper
#[inline] // gen:38acc17a31e7
pub unsafe fn IUnknown_QueryInterface(This: *mut IUnknown, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:aa234a85a98a
pub unsafe fn IUnknown_Release(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
pub const MK_E_NOINVERSE: HRESULT = ((0x800401ECu32) as HRESULT); // gen:a873e8e5e7c8
pub const MK_E_NOPREFIX: HRESULT = ((0x800401EEu32) as HRESULT); // gen:18b696cf7695
pub const MK_E_NOSTORAGE: HRESULT = ((0x800401EDu32) as HRESULT); // gen:387fc6608f92
pub const MK_E_SYNTAX: HRESULT = ((0x800401E4u32) as HRESULT); // gen:6cdf4aa23f4b
pub const MK_E_UNAVAILABLE: HRESULT = ((0x800401E3u32) as HRESULT); // gen:048a0a214630
pub const MK_S_HIM: HRESULT = ((0x000401E5) as HRESULT); // gen:458a4574dffa
pub const MK_S_REDUCED_TO_SELF: HRESULT = ((0x000401E2) as HRESULT); // gen:c6c216c208f0
pub type REFIID = *const IID; // gen:c79168ffaea6
pub const STG_E_CANTSAVE: HRESULT = ((0x80030103u32) as HRESULT); // gen:980516456fbe
pub const S_FALSE: HRESULT = ((1) as HRESULT); // gen:b1b8213e7dac
pub const S_OK: HRESULT = ((0) as HRESULT); // gen:9969a2c48b97
pub use crate::{IsEqualCLSID, V_ARRAY, V_BSTR, V_I4, V_VT, max};
// ==== end SDK header macros ====
