//! dxdiagn-rust prelude — the single import surface the translated modules use.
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
// reactos/debug.h DPRINT is a no-op MACRO, never an out-of-line fn; UNIMPLEMENTED PRINTS under
// DBG=1 and forwards to win32macros-rust's form
// (field manual §9.65: an out-of-line no-op is an optimization barrier). debug_macros.py
// rewrites C's bare `UNIMPLEMENTED;` to `UNIMPLEMENTED!()`, so the prelude must have it.
// DPRINT1 PRINTS in this DBG=1 tree, kernel and user mode alike: it comes from
// win32macros-rust with the other macros. DPRINT is off, but its arguments still
// type-check (DBG_TYPECHECK: a never-called closure), so a stale one is a compile error
// rather than silently swallowed tokens.
#[macro_export] macro_rules! DPRINT {
    ($($arg:tt)*) => { ::win32macros_rust::DBG_TYPECHECK!($($arg)*) };
}
#[macro_export] macro_rules! UNIMPLEMENTED { () => { ::win32macros_rust::UNIMPLEMENTED!() }; }
#[macro_export] macro_rules! UNIMPLEMENTED_ONCE { () => { ::win32macros_rust::UNIMPLEMENTED_ONCE!() }; }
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
pub use win32macros_rust::{ALIGN_UP, ARRAYSIZE, ARRAY_SIZE, ASSERT, C_ASSERT, CopyMemory, DBG_TYPECHECK, DBG_UNREFERENCED_LOCAL_VARIABLE, DECLARE_CONST_UNICODE_STRING, DPRINT1, DWLP_DLGPROC, DWLP_MSGRESULT, DWLP_USER, ERR_ON, FAILED_UNEXPECTEDLY, FD_SET, FD_ZERO, FIELD_OFFSET, FIXME_ON, GET_WHEEL_DELTA_WPARAM, GET_X_LPARAM, GET_Y_LPARAM, GetAValue, GetBValue, GetGValue, GetRValue, HIBYTE, HIWORD, HRESULT_FROM_WIN32, HandleToUlong, IDE_SET_ADVANCE_PIO_MODE, IDE_SET_DEFAULT_PIO_MODE, IDE_SET_MWDMA_MODE, IDE_SET_SWDMA_MODE, IDE_SET_UDMA_MODE, INVALID_HANDLE_VALUE, IS_INTRESOURCE, InitializeObjectAttributes, IntToPtr, InterlockedCompareExchange, InterlockedCompareExchangePointer, InterlockedDecrement, InterlockedDecrement64, InterlockedExchange, InterlockedExchangePointer, InterlockedIncrement, InterlockedIncrement64, IsContainerPartition, IsEqualGUID, IsFTPartition, IsRecognizedPartition, LANGIDFROMLCID, LOBYTE, LOWORD, LongToHandle, LongToPtr, MAKEINTATOM, MAKEINTRESOURCEA, MAKEINTRESOURCEW, MAKELANGID, MAKELCID, MAKELONG, MAKEWORD, MoveMemory, PAGE_ROUND_UP, PRIMARYLANGID, PtrToInt, PtrToLong, PtrToUint, PtrToUlong, RGB, RGBA, RTL_CONSTANT_STRING, RTL_CONTAINS_FIELD, RTL_FIELD_SIZE, RTL_NUMBER_OF, RTL_NUMBER_OF_FIELD, RTL_SIZEOF_THROUGH_FIELD, RtlCopyMemory, RtlFillMemory, RtlGetProcessHeap, RtlMoveMemory, RtlSecureZeroMemory, RtlZeroMemory, SORTIDFROMLCID, SRB_STATUS, SUBLANGID, SecureZeroMemory, TRACE_ON, UIntToPtr, ULongToHandle, ULongToPtr, UNICODE_NULL, UNIMPLEMENTED_DBGBREAK, UNREACHABLE, UNREFERENCED_PARAMETER, UintToPtr, UlongToHandle, UlongToPtr, WARN_ON, WINE_ERR, WINE_ERR_, WINE_FIXME, WINE_FIXME_, WINE_TRACE, WINE_TRACE_, WINE_WARN, WINE_WARN_, ZeroMemory, __HRESULT_FROM_WIN32, __debugbreak, __p___argc, __p___argv, __p___wargv, __p__environ, __p__pgmptr, __p__wenviron, __p__wpgmptr, __wine_dprintf, __wine_is_debug_on, _byteswap_uint64, _byteswap_ulong, _byteswap_ushort, _countof, debugstr_a, debugstr_an, debugstr_fourcc, debugstr_guid, debugstr_time, debugstr_variant, debugstr_vt, debugstr_w, debugstr_wn, heap_alloc, heap_alloc_zero, heap_calloc, heap_free, heap_realloc, iswalnum, iswalpha, iswcntrl, iswdigit, iswgraph, iswlower, iswprint, iswpunct, iswspace, iswupper, iswxdigit, lrintf, strlenW, tolowerW, wide_bytes, wine_dbgstr_a, wine_dbgstr_fourcc, wine_dbgstr_guid, wine_dbgstr_longlong, wine_dbgstr_point, wine_dbgstr_rect, wine_dbgstr_variant, wine_dbgstr_vt, wine_dbgstr_w, wmemchr};
// <assert.h>-style `assert!`: win32macros_rust's, forwarded so it beats core's prelude `assert!`.
macro_rules! assert {
    ($($t:tt)*) => { ::win32macros_rust::assert!($($t)*) };
}

// The island re-exports the base NT identity: pub use ntdll_sys::nt::*;

// dxdiag_private.h's `static inline` module refcount helpers, used by all three TUs.
pub(crate) use crate::dxdiagn::dxdiag_private_h::{DXDIAGN_LockModule, DXDIAGN_UnlockModule};

// ==== port resolve: tree consensus (generated -- re-run `rustconv port resolve`) ====
pub const CLSCTX_INPROC: u32 = 3; // cleanmgr-rust/src/prelude.rs // gen:cb5fecedc5ff
pub const CLSCTX_INPROC_SERVER: DWORD = 0x1; // acppage-rust/src/prelude.rs // gen:b43ac871f918
pub const D3DDEVTYPE_HAL: _D3DDEVTYPE = _D3DDEVTYPE_D3DDEVTYPE_HAL; // island enum // gen:ed6d85cbb155
pub const D3DFMT_P8: _D3DFORMAT = _D3DFORMAT_D3DFMT_P8; // island enum // gen:4885307876d4
pub const D3DFMT_R5G6B5: _D3DFORMAT = _D3DFORMAT_D3DFMT_R5G6B5; // island enum // gen:435d5f64d38c
pub const D3DFMT_X1R5G5B5: _D3DFORMAT = _D3DFORMAT_D3DFMT_X1R5G5B5; // island enum // gen:b1217078b2eb
pub const D3DFMT_X8R8G8B8: _D3DFORMAT = _D3DFORMAT_D3DFMT_X8R8G8B8; // island enum // gen:c6e7a7970fd6
pub const VS_FF_DEBUG: DWORD = 0x00000001; // version-rust/src/lib.rs // gen:658de4f75a67
pub const VS_FF_PRERELEASE: DWORD = 0x00000002; // version-rust/src/lib.rs // gen:3ecf467baea1
pub const VT_BOOL: u16 = 11; // mi-rust/src/sys.rs // gen:4b8e78df36cd
pub const VT_BSTR: DWORD = 8; // activeds-rust/src/prelude.rs // gen:5b9db3dfe459
pub const VT_I4: DWORD = 3; // ctfmon-rust/src/prelude.rs // gen:319314283630
pub const VT_LPWSTR: u16 = 31; // mf-rust/src/prelude.rs // gen:c7067e218449
pub const VT_UI4: DWORD = 19; // cabview-rust/src/prelude.rs // gen:4447d78cda82
pub const VT_UI8: DWORD = 0x15; // mfplat-rust/src/prelude.rs // gen:0b7fa5163fdf
pub const WBEM_FLAG_SYSTEM_ONLY: tag_WBEM_CONDITION_FLAG_TYPE = tag_WBEM_CONDITION_FLAG_TYPE_WBEM_FLAG_SYSTEM_ONLY; // island enum // gen:640379220ac5
pub const __WINE_DBCL_TRACE: __wine_debug_class = 3; // activeds-rust/src/prelude.rs // gen:845fcd2ce5ae
pub const eAll: _EDataFlow = _EDataFlow_eAll; // island enum // gen:dc29fa77f3ef
extern "C" {
    #[link_name = "_snwprintf"]
    pub fn swprintf(s: *mut u16, n: usize, fmt: *const u16, ...) -> c_int; // comdlg32-rust/src/prelude.rs // gen:190a2356c9e8
    pub fn wcschr(_Str: *const u16, _Ch: u16) -> *const u16; // tftpd-rust/src/types_i386.rs // gen:353263a15129
    pub fn wcsrchr(_Str: *const u16, _Ch: u16) -> *const u16; // tftpd-rust/src/types_i386.rs // gen:189ab473992d
    pub fn wcsstr(_Str: *const u16, _SubStr: *const u16) -> *const u16; // tftpd-rust/src/types_i386.rs // gen:7cf3c8c98827
    pub fn wsprintfW(arg1: LPWSTR, arg2: LPCWSTR, ...) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:4bffac11aa02
    pub static IID_IExternalConnection: GUID; // aclui-rust/src/types_amd64.rs // gen:c7bd43557ccd
    pub static IID_IMarshal: GUID; // aclui-rust/src/types_amd64.rs // gen:0e66a008cc4b
}
extern "system" {
    pub fn CLSIDFromString(arg1: LPCOLESTR, arg2: LPCLSID) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:027bd053c436
    pub fn CloseHandle(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:4a43278b42fd
    pub fn CoCreateInstance( rclsid: *const CLSID, pUnkOuter: LPUNKNOWN, dwClsContext: DWORD, iid: *const IID, ppv: *mut LPVOID, ) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:37c979b076a1
    pub fn CoTaskMemFree(ptr: LPVOID); // aclui-rust/src/types_i386.rs // gen:846a5162273d
    pub fn Direct3DCreate9(sdk_version: UINT) -> *mut IDirect3D9; // d3d9-rust/src/d3d9/d3d9_main.rs // gen:aa0e830ad555
    pub fn DirectDrawCreateEx(driver_guid: *mut GUID, ddraw: *mut *mut core::ffi::c_void, interface_iid: *const GUID, outer: *mut IUnknown,) -> HRESULT; // ddraw-rust/src/ddraw/main.rs // gen:1a2c9b1b9b88
    pub fn DirectSoundCaptureEnumerateW(lpDSEnumCallback: LPDSENUMCALLBACKW, lpContext: LPVOID,) -> HRESULT; // dsound-rust/src/dsound/dsound_main.rs // gen:2a0835aafa96
    pub fn DirectSoundEnumerateW(_: LPDSENUMCALLBACKW, _: LPVOID) -> HRESULT; // dxdiag-rust/src/prelude.rs // gen:6845a1a9e64d
    pub fn DisableThreadLibraryCalls(arg1: HMODULE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:111127023c7f
    pub fn EnumDisplayDevicesW(lpDevice: *const u16, iDevNum: u32, lpDisplayDevice: *mut core::ffi::c_void, dwFlags: u32,) -> i32; // user32-rust/src/misc/display.rs // gen:c8fed6bd0d94
    pub fn EnumProcessModules(arg1: HANDLE, arg2: *mut HMODULE, arg3: DWORD, arg4: LPDWORD) -> BOOL; // drwtsn32-rust/src/types_i386.rs // gen:440f383e9aa3
    pub fn EnumProcesses(arg1: *mut DWORD, arg2: DWORD, arg3: *mut DWORD) -> BOOL; // drwtsn32-rust/src/types_i386.rs // gen:2421ffe3874d
    pub fn FormatMessageW( dwFlags: DWORD, lpSource: LPCVOID, dwMessageId: DWORD, dwLanguageId: DWORD, lpBuffer: LPWSTR, nSize: DWORD, Arguments: *mut va_list, ) -> DWORD; // aclui-rust/src/types_i386.rs // gen:a7412a9e388e
    pub fn GetComputerNameW(lpBuffer: LPWSTR, nSize: LPDWORD) -> BOOL; // aclui-rust/src/types_i386.rs // gen:e1c183be5b2a
    pub fn GetDateFormatW( arg1: LCID, arg2: DWORD, arg3: *const SYSTEMTIME, arg4: LPCWSTR, arg5: LPWSTR, arg6: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:e5a81696b92f
    pub fn GetFileVersionInfoSizeW(arg1: LPCWSTR, arg2: PDWORD) -> DWORD; // devmgr-rust/src/types_i386.rs // gen:8fce872bc005
    pub fn GetFileVersionInfoW(arg1: LPCWSTR, arg2: DWORD, arg3: DWORD, arg4: PVOID) -> BOOL; // devmgr-rust/src/types_i386.rs // gen:8e99df02daed
    pub fn GetLocalTime(arg1: LPSYSTEMTIME); // aclui-rust/src/types_i386.rs // gen:12c71e2e89e2
    pub fn GetLocaleInfoW( Locale: LCID, LCType: LCTYPE, lpLCData: LPWSTR, cchData: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:89449470c118
    pub fn GetModuleBaseNameW(arg1: HANDLE, arg2: HMODULE, arg3: LPWSTR, arg4: DWORD) -> DWORD; // drwtsn32-rust/src/types_i386.rs // gen:4716690f1549
    pub fn GetProcessHeap() -> HANDLE; // aclui-rust/src/types_i386.rs // gen:8b50fa1e44f3
    pub fn GetSystemDirectoryW(arg1: LPWSTR, arg2: UINT) -> UINT; // aclui-rust/src/types_i386.rs // gen:c8aa2a87df2b
    pub fn GetTimeFormatW( arg1: LCID, arg2: DWORD, arg3: *const SYSTEMTIME, arg4: LPCWSTR, arg5: LPWSTR, arg6: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:86df0163d090
    pub fn GetVersionExW(arg1: LPOSVERSIONINFOW) -> BOOL; // aclui-rust/src/types_i386.rs // gen:a5a1b9e0a808
    pub fn GetWindowsDirectoryW(arg1: LPWSTR, arg2: UINT) -> UINT; // aclui-rust/src/types_i386.rs // gen:6b988ffe950e
    pub fn GlobalMemoryStatusEx(arg1: LPMEMORYSTATUSEX) -> BOOL; // aclui-rust/src/types_i386.rs // gen:8cb4f652cb9e
    pub fn HeapAlloc(arg1: HANDLE, arg2: DWORD, arg3: SIZE_T) -> PVOID; // aclui-rust/src/types_i386.rs // gen:3aaa7317691b
    pub fn HeapFree(arg1: HANDLE, arg2: DWORD, arg3: PVOID) -> BOOL; // aclui-rust/src/types_i386.rs // gen:cd40b76d9b6b
    pub fn HeapReAlloc(arg1: HANDLE, arg2: DWORD, arg3: PVOID, arg4: SIZE_T) -> PVOID; // aclui-rust/src/types_i386.rs // gen:13245079d396
    pub fn LoadStringW( hInstance: HINSTANCE, uID: UINT, lpBuffer: LPWSTR, cchBufferMax: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:cb1bdfb02278
    pub fn MultiByteToWideChar( arg1: UINT, arg2: DWORD, arg3: LPCSTR, arg4: ::core::ffi::c_int, arg5: LPWSTR, arg6: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:364345b52ec2
    pub fn OpenProcess(arg1: DWORD, arg2: BOOL, arg3: DWORD) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:1a246a26c648
    pub fn PropVariantClear(pvar: *mut PROPVARIANT) -> HRESULT; // mf-rust/src/prelude.rs // gen:29dd8f18153d
    pub fn SafeArrayAccessData( arg1: *mut SAFEARRAY, arg2: *mut *mut ::core::ffi::c_void, ) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:a317d39637f0
    pub fn SafeArrayUnaccessData(arg1: *mut SAFEARRAY) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:ba1bb9061edb
    pub fn StringFromGUID2(id: *const GUID, str_: LPOLESTR, cmax: INT) -> INT; // aclui-rust/src/types_i386.rs // gen:e4bd2163ab64
    pub fn SysAllocString(arg1: *const OLECHAR) -> BSTR; // msctf-rust/src/types_i386.rs // gen:03b4c5b87ae3
    pub fn SysFreeString(arg1: BSTR); // msctf-rust/src/types_i386.rs // gen:08ee99caa9e6
    pub fn VariantChangeType( arg1: *mut VARIANTARG, arg2: *const VARIANTARG, arg3: USHORT, arg4: ::core::ffi::c_ushort, ) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:2b9e75060127
    pub fn VariantClear(arg1: *mut VARIANT) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:8c6dc22b6e59
    pub fn VariantCopy(arg1: *mut VARIANTARG, arg2: *const VARIANTARG) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:2c505245827f
    pub fn VariantInit(arg1: *mut VARIANT); // msctf-rust/src/types_i386.rs // gen:fca98c79a4f1
    pub fn VerQueryValueW(arg1: LPCVOID, arg2: LPCWSTR, arg3: *mut LPVOID, arg4: PUINT) -> BOOL; // devmgr-rust/src/types_i386.rs // gen:badba334abb8
    pub fn lstrcatW(lpString1: LPWSTR, lpString2: LPCWSTR) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:09f7e4d3dd9f
    pub fn lstrcmpW(arg1: LPCWSTR, arg2: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:4862658b57c4
    pub fn lstrcpyW(lpString1: LPWSTR, lpString2: LPCWSTR) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:eea6eb419b40
    pub fn lstrcpynW(arg1: LPWSTR, arg2: LPCWSTR, arg3: ::core::ffi::c_int) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:0abd4a9770ae
    pub fn lstrlenW(arg1: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:244f3df56f54
}
// ==== end port resolve ====

// ==== port resolve: cross-TU definitions (generated) ====
pub use crate::dxdiagn::provider::DXDiag_CreateDXDiagProvider;
// ==== end cross-TU definitions ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfExW, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, RtlUnicodeStringPrintf, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbLengthW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfExW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCbLengthW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};
pub use conutils_h::{AnsiText, Binary, CON_STREAM, CON_STREAM_MODE, CON_WRITE_FUNC, ConInitStdStreams, ConInitStdStreamsAndMode, ConMsgPrintf, ConMsgPuts, ConPrintf, ConPrintfV, ConPuts, ConResMsgPrintf, ConResMsgPrintfEx, ConResPrintf, ConResPrintfEx, ConResPrintfV, ConResPuts, ConResPutsEx, ConSetThreadUILanguage, ConStdStreamsSetCacheCodePage, ConStreamGetOSHandle, ConStreamInit, ConStreamInitEx, ConStreamSetCacheCodePage, ConStreamSetMode, ConStreamSetOSHandle, ConStreamWrite, ConWrite, INVALID_CP, K32LoadStringW, PCON_STREAM, StdErr, StdIn, StdOut, UTF16Text, UTF8Text, WideText, csStdErr, csStdIn, csStdOut};
pub use winelist_rust::{list_add_after, list_add_before, list_add_head, list_add_tail, list_count, list_empty, list_head, list_init, list_move_head, list_move_tail, list_next, list_prev, list_remove, list_tail};

// ==== port facts: constants evaluated by clang from the C headers (generated -- `rustconv port resolve`) ====
// ==== end port facts ====

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// DISPLAY_DEVICEW: c2rust, provider.c
pub type DISPLAY_DEVICEW = _DISPLAY_DEVICEW;
// VS_FIXEDFILEINFO: c2rust, provider.c
pub type VS_FIXEDFILEINFO = tagVS_FIXEDFILEINFO;
// ==== end port local types ====

// ==== port externs: C functions declared outside the island -- c2rust signature, clang calling convention (generated -- `rustconv port resolve`) ====
extern "C" {
    pub fn _wcsicmp(_Str1: *const u16, _Str2: *const u16) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs
    pub fn _wcsnicmp(_Str1: *const u16, _Str2: *const u16, _MaxCount: usize) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs
    pub fn ros_dbg_log(
        cls: __wine_debug_class,
        ch: *mut __wine_debug_channel,
        file: *const ::core::ffi::c_char,
        func: *const ::core::ffi::c_char,
        line: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int; // container.c
}
pub use crate::prelude::_wcsicmp as wcsicmp; // sdk alias
pub use crate::prelude::_wcsnicmp as wcsnicmp; // sdk alias
// ==== end port externs ====

// ==== port resolve: wine debug channels (generated) ====
pub type __wine_debug_class = ::core::ffi::c_int; // enum, wine/debug.h
#[repr(C)]
pub struct __wine_debug_channel { // wine/debug.h
    pub flags: ::core::ffi::c_uchar,
    pub name: [::core::ffi::c_char; 15],
}
pub static mut __wine_dbch_dxdiag: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x64\x78\x64\x69\x61\x67\x00\x00\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch___default: *mut __wine_debug_channel =
    unsafe { &raw mut __wine_dbch_dxdiag };
// ==== end wine debug channels ====

// ==== port resolve: INITGUID storage (generated) ====
#[no_mangle]
pub static IID_IDxDiagContainer: GUID = GUID { Data1: 0x7D0F462F, Data2: 0x4064, Data3: 0x4862, Data4: [0xBC, 0x7F, 0x93, 0x3E, 0x50, 0x58, 0xC1, 0x0F] };
#[no_mangle]
pub static IID_IDxDiagProvider: GUID = GUID { Data1: 0x9C6B4CB0, Data2: 0x23F8, Data3: 0x49CC, Data4: [0xA3, 0xED, 0x45, 0xA5, 0x50, 0x00, 0xA6, 0xD2] };
// ==== end INITGUID storage ====

// ==== port macros: SDK header macros, lowered from the preprocessor's own expansion (generated -- re-run `rustconv port macros`) ====
#[macro_export] macro_rules! PropVariantInit { ($p0:expr $(,)?) => { memset((($p0) as _), ((0) as _), ((core::mem::size_of::<PROPVARIANT>()) as _)) }; } // gen:f24837ee355e
#[macro_export] macro_rules! V_ARRAY { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.parray }; } // gen:3d65c5e7153c
#[macro_export] macro_rules! V_BSTR { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.bstrVal }; } // gen:4066e24ecd24
#[macro_export] macro_rules! V_I4 { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.lVal }; } // gen:2acba8bc60fa
#[macro_export] macro_rules! V_UI4 { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.ulVal }; } // gen:419fb51bc82e
#[macro_export] macro_rules! V_UI8 { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.ullVal }; } // gen:58d84a6f4116
#[macro_export] macro_rules! V_VT { ($p0:expr $(,)?) => { (*$p0).n1.n2.vt }; } // gen:bb0eb6ad6416
pub const CLASS_E_CLASSNOTAVAILABLE: HRESULT = ((0x80040111u32) as HRESULT); // gen:1197fd83f980
pub const CLASS_E_NOAGGREGATION: HRESULT = ((0x80040110u32) as HRESULT); // gen:01676cfea511
pub const CO_E_NOTINITIALIZED: HRESULT = ((0x800401F0u32) as HRESULT); // gen:f1208a85983a
pub const DXDIAG_E_INSUFFICIENT_BUFFER: HRESULT = (((((((1) as c_uint) << 31) | (((0x007) as c_uint) << 16)) | ((0x007A) as c_uint))) as HRESULT); // gen:51d94c15e15b
pub const E_FAIL: HRESULT = ((0x80004005u32) as HRESULT); // gen:1275c1cb9e8d
pub const E_INVALIDARG: HRESULT = ((0x80070057u32) as HRESULT); // gen:cd8a52171603
pub const E_NOINTERFACE: HRESULT = ((0x80004002u32) as HRESULT); // gen:80daa5b2ffa6
pub const E_OUTOFMEMORY: HRESULT = ((0x8007000Eu32) as HRESULT); // gen:98bee37aa995
pub const E_POINTER: HRESULT = ((0x80004003u32) as HRESULT); // gen:f72eeacc5d42
#[inline] // gen:e70ebeeaf84b
pub unsafe fn IAMFilterData_ParseFilterData(This: *mut IAMFilterData, data: *mut BYTE, size: ULONG, regfilter: *mut *mut BYTE) -> HRESULT { ((*(*This).lpVtbl).ParseFilterData.unwrap_unchecked())(This, data, size, regfilter) } // widl C wrapper
#[inline] // gen:99d859c35d27
pub unsafe fn IAMFilterData_Release(This: *mut IAMFilterData) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:dc9a16403a7a
pub unsafe fn IClassFactory_AddRef(This: *mut IClassFactory) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:555a8fb026b6
pub unsafe fn ICreateDevEnum_CreateClassEnumerator(This: *mut ICreateDevEnum, clsidDeviceClass: *const CLSID, ppEnumMoniker: *mut *mut IEnumMoniker, dwFlags: DWORD) -> HRESULT { ((*(*This).lpVtbl).CreateClassEnumerator.unwrap_unchecked())(This, clsidDeviceClass, ppEnumMoniker, dwFlags) } // widl C wrapper
#[inline] // gen:74bf392dfe8f
pub unsafe fn ICreateDevEnum_Release(This: *mut ICreateDevEnum) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:714d3508d7b0
pub unsafe fn IDirect3D9_GetAdapterCount(This: *mut IDirect3D9) -> UINT { ((*(*This).lpVtbl).GetAdapterCount.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:174a478bd79e
pub unsafe fn IDirect3D9_GetAdapterDisplayMode(This: *mut IDirect3D9, Adapter: UINT, pMode: *mut D3DDISPLAYMODE) -> HRESULT { ((*(*This).lpVtbl).GetAdapterDisplayMode.unwrap_unchecked())(This, Adapter, pMode) } // widl C wrapper
#[inline] // gen:dbc2a903554c
pub unsafe fn IDirect3D9_GetAdapterIdentifier(This: *mut IDirect3D9, Adapter: UINT, Flags: DWORD, pIdentifier: *mut D3DADAPTER_IDENTIFIER9) -> HRESULT { ((*(*This).lpVtbl).GetAdapterIdentifier.unwrap_unchecked())(This, Adapter, Flags, pIdentifier) } // widl C wrapper
#[inline] // gen:4884ccc25a72
pub unsafe fn IDirect3D9_GetDeviceCaps(This: *mut IDirect3D9, Adapter: UINT, DeviceType: D3DDEVTYPE, pCaps: *mut D3DCAPS9) -> HRESULT { ((*(*This).lpVtbl).GetDeviceCaps.unwrap_unchecked())(This, Adapter, DeviceType, pCaps) } // widl C wrapper
#[inline] // gen:5671c13d30f9
pub unsafe fn IDirect3D9_Release(This: *mut IDirect3D9) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:a9c35fd25687
pub unsafe fn IDirectDraw7_GetAvailableVidMem(This: *mut IDirectDraw7, arg1: LPDDSCAPS2, arg2: LPDWORD, arg3: LPDWORD) -> HRESULT { ((*(*This).lpVtbl).GetAvailableVidMem.unwrap_unchecked())(This, arg1, arg2, arg3) } // widl C wrapper
#[inline] // gen:8c1750e2010b
pub unsafe fn IDirectDraw7_GetDisplayMode(This: *mut IDirectDraw7, arg1: LPDDSURFACEDESC2) -> HRESULT { ((*(*This).lpVtbl).GetDisplayMode.unwrap_unchecked())(This, arg1) } // widl C wrapper
#[inline] // gen:1b8e6bd03da4
pub unsafe fn IDirectDraw7_Release(This: *mut IDirectDraw7) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:65e5e72c9d5f
pub unsafe fn IDxDiagProvider_AddRef(This: *mut IDxDiagProvider) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:b11e29855755
pub unsafe fn IDxDiagProvider_Release(This: *mut IDxDiagProvider) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:d698f3022267
pub unsafe fn IEnumMoniker_Next(This: *mut IEnumMoniker, celt: ULONG, rgelt: *mut *mut IMoniker, pceltFetched: *mut ULONG) -> HRESULT { ((*(*This).lpVtbl).Next.unwrap_unchecked())(This, celt, rgelt, pceltFetched) } // widl C wrapper
#[inline] // gen:a81ab1aa6edb
pub unsafe fn IEnumMoniker_Release(This: *mut IEnumMoniker) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:4c8356664507
pub unsafe fn IEnumWbemClassObject_Next(This: *mut IEnumWbemClassObject, lTimeout: LONG, uCount: ULONG, apObjects: *mut *mut IWbemClassObject, puReturned: *mut ULONG) -> HRESULT { ((*(*This).lpVtbl).Next.unwrap_unchecked())(This, lTimeout, uCount, apObjects, puReturned) } // widl C wrapper
#[inline] // gen:0a7f139e124c
pub unsafe fn IEnumWbemClassObject_Release(This: *mut IEnumWbemClassObject) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:c4d62d500d52
pub unsafe fn IFilterMapper2_QueryInterface(This: *mut IFilterMapper2, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:24265bd162a3
pub unsafe fn IFilterMapper2_Release(This: *mut IFilterMapper2) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:dee13d44b203
pub unsafe fn IMMDeviceCollection_GetCount(This: *mut IMMDeviceCollection, pcDevices: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).GetCount.unwrap_unchecked())(This, pcDevices) } // widl C wrapper
#[inline] // gen:db25e2287989
pub unsafe fn IMMDeviceCollection_Item(This: *mut IMMDeviceCollection, nDevice: UINT, ppdevice: *mut *mut IMMDevice) -> HRESULT { ((*(*This).lpVtbl).Item.unwrap_unchecked())(This, nDevice, ppdevice) } // widl C wrapper
#[inline] // gen:f282aebd3108
pub unsafe fn IMMDeviceCollection_Release(This: *mut IMMDeviceCollection) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:9cec3617f086
pub unsafe fn IMMDeviceEnumerator_EnumAudioEndpoints(This: *mut IMMDeviceEnumerator, dataFlow: EDataFlow, dwStateMask: DWORD, ppDevices: *mut *mut IMMDeviceCollection) -> HRESULT { ((*(*This).lpVtbl).EnumAudioEndpoints.unwrap_unchecked())(This, dataFlow, dwStateMask, ppDevices) } // widl C wrapper
#[inline] // gen:f025893555f2
pub unsafe fn IMMDeviceEnumerator_Release(This: *mut IMMDeviceEnumerator) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:f099b521d749
pub unsafe fn IMMDevice_OpenPropertyStore(This: *mut IMMDevice, stgmAccess: DWORD, ppProperties: *mut *mut IPropertyStore) -> HRESULT { ((*(*This).lpVtbl).OpenPropertyStore.unwrap_unchecked())(This, stgmAccess, ppProperties) } // widl C wrapper
#[inline] // gen:bcd4354f34fd
pub unsafe fn IMMDevice_Release(This: *mut IMMDevice) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:7a3284198eb0
pub unsafe fn IMoniker_BindToStorage(This: *mut IMoniker, pbc: *mut IBindCtx, pmkToLeft: *mut IMoniker, riid: *const IID, ppvObj: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).BindToStorage.unwrap_unchecked())(This, pbc, pmkToLeft, riid, ppvObj) } // widl C wrapper
#[inline] // gen:614795dfe34f
pub unsafe fn IMoniker_Release(This: *mut IMoniker) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:4fc8c1efeb41
pub unsafe fn IPropertyBag_Read(This: *mut IPropertyBag, pszPropName: LPCOLESTR, pVar: *mut VARIANT, pErrorLog: *mut IErrorLog) -> HRESULT { ((*(*This).lpVtbl).Read.unwrap_unchecked())(This, pszPropName, pVar, pErrorLog) } // widl C wrapper
#[inline] // gen:649f7e739631
pub unsafe fn IPropertyBag_Release(This: *mut IPropertyBag) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:9f726ec68d45
pub unsafe fn IPropertyStore_GetValue(This: *mut IPropertyStore, key: *const PROPERTYKEY, pv: *mut PROPVARIANT) -> HRESULT { ((*(*This).lpVtbl).GetValue.unwrap_unchecked())(This, key, pv) } // widl C wrapper
#[inline] // gen:d5271fc96c77
pub unsafe fn IPropertyStore_Release(This: *mut IPropertyStore) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:6ad0b58c268c
pub unsafe fn IUnknown_AddRef(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:c2e50052c406
pub unsafe fn IWbemClassObject_Get(This: *mut IWbemClassObject, wszName: LPCWSTR, lFlags: LONG, pVal: *mut VARIANT, pType: *mut CIMTYPE, plFlavor: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).Get.unwrap_unchecked())(This, wszName, lFlags, pVal, pType, plFlavor) } // widl C wrapper
#[inline] // gen:4e1d94f7c552
pub unsafe fn IWbemClassObject_Release(This: *mut IWbemClassObject) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:0279b7c07efd
pub unsafe fn IWbemLocator_ConnectServer(This: *mut IWbemLocator, strNetworkResource: BSTR, strUser: BSTR, strPassword: BSTR, strLocale: BSTR, lSecurityFlags: LONG, strAuthority: BSTR, pCtx: *mut IWbemContext, ppNamespace: *mut *mut IWbemServices) -> HRESULT { ((*(*This).lpVtbl).ConnectServer.unwrap_unchecked())(This, strNetworkResource, strUser, strPassword, strLocale, lSecurityFlags, strAuthority, pCtx, ppNamespace) } // widl C wrapper
#[inline] // gen:0134d766cd98
pub unsafe fn IWbemLocator_Release(This: *mut IWbemLocator) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:015e18a09b40
pub unsafe fn IWbemServices_CreateInstanceEnum(This: *mut IWbemServices, strFilter: BSTR, lFlags: LONG, pCtx: *mut IWbemContext, ppEnum: *mut *mut IEnumWbemClassObject) -> HRESULT { ((*(*This).lpVtbl).CreateInstanceEnum.unwrap_unchecked())(This, strFilter, lFlags, pCtx, ppEnum) } // widl C wrapper
#[inline] // gen:899bf66b42b0
pub unsafe fn IWbemServices_Release(This: *mut IWbemServices) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
pub const LOCALE_NEUTRAL: DWORD = ((((((((0x0) as USHORT)) as DWORD) << 16) | ((((((((((0x00) as USHORT)) as c_int) << 10) | ((((0x00) as USHORT)) as c_int))) as USHORT)) as DWORD))) as DWORD); // gen:a7635abb06b7
pub const LOCALE_SYSTEM_DEFAULT: DWORD = ((((((((0x0) as USHORT)) as DWORD) << 16) | ((((((((((0x02) as USHORT)) as c_int) << 10) | ((((0x00) as USHORT)) as c_int))) as USHORT)) as DWORD))) as DWORD); // gen:2e6e0be784d6
pub const LOCALE_USER_DEFAULT: DWORD = ((((((((0x0) as USHORT)) as DWORD) << 16) | ((((((((((0x01) as USHORT)) as c_int) << 10) | ((((0x00) as USHORT)) as c_int))) as USHORT)) as DWORD))) as DWORD); // gen:2d64a44f0c5a
pub type REFIID = *const IID; // gen:c79168ffaea6
pub const S_FALSE: HRESULT = ((1) as HRESULT); // gen:b1b8213e7dac
pub const S_OK: HRESULT = ((0) as HRESULT); // gen:9969a2c48b97
pub const VARIANT_FALSE: VARIANT_BOOL = 0x0usize as VARIANT_BOOL; // gen:80e3b4c527b0
pub const VARIANT_TRUE: VARIANT_BOOL = 0xffffusize as VARIANT_BOOL; // gen:80f078b25726
pub use crate::{PropVariantInit, V_ARRAY, V_BSTR, V_I4, V_UI4, V_UI8, V_VT};
// ==== end SDK header macros ====
