//! shlwapi_shims-rust prelude — the single import surface the translated modules use.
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

// ================= ATL ========================================================================
// ATL's CStringW/CComPtr/containers, ported once in atlclasses-rust.
pub use atl_rust::{atl_format, atl_format_id, CA2WEX, CW2AEX, CAtlArray, CAtlList, CComPtr, CHeapPtr, CSimpleArray, CLocalAllocator, CSimpleMap, CStringA, CStringW, POSITION, _AtlBaseModule};
pub use atl_rust::CStringW as CSimpleString;
pub use atl_rust::CStringW as CString;
pub use atl_rust::CComHeapPtr;
pub use atl_rust::CComVariant;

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

// ==== port facts: constants evaluated by clang from the C headers (generated -- `rustconv port resolve`) ====
pub const VT_BOOL: u32 = 0xB; // clang, propbag.cpp
pub const VT_BSTR: u32 = 8; // clang, propbag.cpp
pub const VT_EMPTY: u32 = 0; // clang, propbag.cpp
pub const VT_I1: u32 = 0x10; // clang, propbag.cpp
pub const VT_I2: u32 = 2; // clang, propbag.cpp
pub const VT_I4: u32 = 3; // clang, propbag.cpp
pub const VT_INT: u32 = 0x16; // clang, propbag.cpp
pub const VT_UI1: u32 = 0x11; // clang, propbag.cpp
pub const VT_UI2: u32 = 0x12; // clang, propbag.cpp
pub const VT_UI4: u32 = 0x13; // clang, propbag.cpp
pub const VT_UINT: u32 = 0x17; // clang, propbag.cpp
pub const VT_UNKNOWN: u32 = 0xD; // clang, propbag.cpp
// ==== end port facts ====

// ==== port cppapp: the module's C++ classes (generated -- `rustconv port cppapp`) ====
pub use crate::shlwapi_shims::cpp_classes::*;
pub use crate::shlwapi_shims::cpp_classes::{CBasePropertyBag, CBasePropertyBag__IPropertyBag2_VTBL, CBasePropertyBag__IPropertyBag_VTBL, CBasePropertyBag__VTBL_own, CBasePropertyBag__delete, CBasePropertyBag__make_0, CBasePropertyBag__new_0, CBasePropertyBag__new_in_0, CBasePropertyBag__vtbl, CBasePropertyBag__zeroed, CDesktopUpgradePropertyBag, CDesktopUpgradePropertyBag__VTBL_b0, CDesktopUpgradePropertyBag____base0___base0_IPropertyBag_VTBL, CDesktopUpgradePropertyBag____base0___base1_IPropertyBag2_VTBL, CDesktopUpgradePropertyBag__delete, CDesktopUpgradePropertyBag__make_0, CDesktopUpgradePropertyBag__new_0, CDesktopUpgradePropertyBag__new_in_0, CDesktopUpgradePropertyBag__zeroed, CIniPropertyBag, CIniPropertyBag__VTBL_b0, CIniPropertyBag____base0___base0_IPropertyBag_VTBL, CIniPropertyBag____base0___base1_IPropertyBag2_VTBL, CIniPropertyBag__delete, CIniPropertyBag__make_0, CIniPropertyBag__new_0, CIniPropertyBag__new_in_0, CIniPropertyBag__zeroed, CMemPropertyBag, CMemPropertyBag__VTBL_b0, CMemPropertyBag____base0___base0_IPropertyBag_VTBL, CMemPropertyBag____base0___base1_IPropertyBag2_VTBL, CMemPropertyBag__delete, CMemPropertyBag__make_0, CMemPropertyBag__new_0, CMemPropertyBag__new_in_0, CMemPropertyBag__zeroed, CPolicyCache, CPolicyCache__delete, CPolicyCache__make_0, CPolicyCache__new_0, CPolicyCache__new_in_0, CPolicyCache__zeroed, CPropMapEqual, CPropMapEqual__delete, CPropMapEqual__make_0, CPropMapEqual__new_0, CPropMapEqual__new_in_0, CPropMapEqual__zeroed, CRegPropertyBag, CRegPropertyBag__VTBL_b0, CRegPropertyBag____base0___base0_IPropertyBag_VTBL, CRegPropertyBag____base0___base1_IPropertyBag2_VTBL, CRegPropertyBag__delete, CRegPropertyBag__make_0, CRegPropertyBag__new_0, CRegPropertyBag__new_in_0, CRegPropertyBag__zeroed, CRegistryEnumBase, CRegistryEnumBase__IEnumString_VTBL, CRegistryEnumBase__VTBL_own, CRegistryEnumBase__delete, CRegistryEnumBase__make_0, CRegistryEnumBase__new_0, CRegistryEnumBase__new_in_0, CRegistryEnumBase__vtbl, CRegistryEnumBase__zeroed, CRegistryEnumKeys, CRegistryEnumKeys__VTBL_b0, CRegistryEnumKeys__delete, CRegistryEnumKeys__make_0, CRegistryEnumKeys__new_0, CRegistryEnumKeys__new_in_0, CRegistryEnumKeys__zeroed, CRegistryEnumValues, CRegistryEnumValues__VTBL_b0, CRegistryEnumValues__delete, CRegistryEnumValues__make_0, CRegistryEnumValues__new_0, CRegistryEnumValues__new_in_0, CRegistryEnumValues__zeroed, CRegistrySource, CRegistrySource__IObjectWithRegistryKeyOld_VTBL, CRegistrySource__IObjectWithRegistryKey_VTBL, CRegistrySource__IQuerySourceOld_VTBL, CRegistrySource__IQuerySource_VTBL, CRegistrySource__delete, CRegistrySource__make_0, CRegistrySource__new_0, CRegistrySource__new_in_0, CRegistrySource__zeroed, CViewStatePropertyBag, CViewStatePropertyBag__VTBL_b0, CViewStatePropertyBag____base0___base0_IPropertyBag_VTBL, CViewStatePropertyBag____base0___base1_IPropertyBag2_VTBL, CViewStatePropertyBag__delete, CViewStatePropertyBag__make_0, CViewStatePropertyBag__new_0, CViewStatePropertyBag__new_in_0, CViewStatePropertyBag__zeroed, POLICY_STATE_CACHED, POLICY_STATE_NOT_FOUND, POLICY_STATE_UNCACHED, RETRY_DATA, RETRY_DATA__delete, RETRY_DATA__make_0, RETRY_DATA__new_0, RETRY_DATA__new_in_0, RETRY_DATA__zeroed, cpp_alloc, cpp_delete, cpp_delete_array, cpp_free, cpp_new, cpp_new_array, cpp_new_in, cpp_pure_virtual_call, g_RetryData, tagOLD_STREAM_HEADER, tagOLD_STREAM_HEADER__delete, tagOLD_STREAM_HEADER__make_0, tagOLD_STREAM_HEADER__new_0, tagOLD_STREAM_HEADER__new_in_0, tagOLD_STREAM_HEADER__zeroed, tagPOLICY_STATE, tagSHPOLICY_CONSTRAINT, tagSHPOLICY_CONSTRAINT__delete, tagSHPOLICY_CONSTRAINT__make_0, tagSHPOLICY_CONSTRAINT__new_0, tagSHPOLICY_CONSTRAINT__new_in_0, tagSHPOLICY_CONSTRAINT__zeroed, tagSHPOLICY_ITEM, tagSHPOLICY_ITEM__delete, tagSHPOLICY_ITEM__make_0, tagSHPOLICY_ITEM__new_0, tagSHPOLICY_ITEM__new_in_0, tagSHPOLICY_ITEM__zeroed, tagSHPOLICY_RESULT, tagSHPOLICY_RESULT__delete, tagSHPOLICY_RESULT__make_0, tagSHPOLICY_RESULT__new_0, tagSHPOLICY_RESULT__new_in_0, tagSHPOLICY_RESULT__zeroed};
// ==== end port cppapp ====

// ==== port macros: SDK header macros, lowered from the preprocessor's own expansion (generated -- re-run `rustconv port macros`) ====
#[macro_export] macro_rules! V_BSTR { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.bstrVal }; } // gen:4066e24ecd24
#[macro_export] macro_rules! V_UI4 { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.ulVal }; } // gen:419fb51bc82e
#[macro_export] macro_rules! V_UINT { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.uintVal }; } // gen:13fc198118f2
#[macro_export] macro_rules! V_UNKNOWN { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.punkVal }; } // gen:79ae51ee2046
#[macro_export] macro_rules! V_VT { ($p0:expr $(,)?) => { (*$p0).n1.n2.vt }; } // gen:bb0eb6ad6416
#[macro_export] macro_rules! min { ($p0:expr, $p1:expr $(,)?) => { (if ((($p0 < $p1) as c_int)) as isize != 0 { $p0 } else { $p1 }) }; } // gen:fb1d8a90940a
pub const E_ACCESSDENIED: HRESULT = ((0x80070005u32) as HRESULT); // gen:97ace9e06777
pub const E_FAIL: HRESULT = ((0x80004005u32) as HRESULT); // gen:1275c1cb9e8d
pub const E_INVALIDARG: HRESULT = ((0x80070057u32) as HRESULT); // gen:cd8a52171603
pub const E_NOINTERFACE: HRESULT = ((0x80004002u32) as HRESULT); // gen:80daa5b2ffa6
pub const E_NOTIMPL: HRESULT = ((0x80004001u32) as HRESULT); // gen:cbf314acc21c
pub const E_OUTOFMEMORY: HRESULT = ((0x8007000Eu32) as HRESULT); // gen:98bee37aa995
pub const E_POINTER: HRESULT = ((0x80004003u32) as HRESULT); // gen:f72eeacc5d42
pub const E_UNEXPECTED: HRESULT = ((0x8000FFFFu32) as HRESULT); // gen:c1fe647c5e73
pub const HKEY_CURRENT_USER: HKEY = ((((((0x80000001u32) as LONG)) as LONG_PTR)) as HKEY); // gen:f003d9cba1a1
pub const HKEY_LOCAL_MACHINE: HKEY = ((((((0x80000002u32) as LONG)) as LONG_PTR)) as HKEY); // gen:6463b26ca00d
pub const IDC_WAIT: ULONG_PTR = ((((32514) as WORD)) as ULONG_PTR); // gen:02338ff02add
pub const INVALID_FILE_ATTRIBUTES: DWORD = (((-(1 as c_int))) as DWORD); // gen:da773c86944d
pub type REFGUID = *const GUID; // gen:4c78e76f64d6
pub type REFIID = *const IID; // gen:c79168ffaea6
pub const S_FALSE: HRESULT = ((1) as HRESULT); // gen:b1b8213e7dac
pub const S_OK: HRESULT = ((0) as HRESULT); // gen:9969a2c48b97
pub use crate::{V_BSTR, V_UI4, V_UINT, V_UNKNOWN, V_VT, min};
// ==== end SDK header macros ====

// ==== port macros: the module's own C macros (generated -- `rustconv port macros`) ====
// dll/win32/shlwapi/propbag.cpp:22: #define MODE_CAN_READ(dwMode) (((dwMode) & (STGM_READ | STGM_WRITE | STGM_READWRITE)) != STGM_WRITE) // gen:d62450773cb5
#[allow(unused_macros)]
macro_rules! MODE_CAN_READ {
    ($dwMode:expr $(,)?) => {
        (::win32macros_rust::c_arith::c_ne((::win32macros_rust::c_arith::c_and(($dwMode), (STGM_READ | STGM_WRITE | STGM_READWRITE))), STGM_WRITE))
    };
}
#[allow(unused_imports)]
pub(crate) use MODE_CAN_READ;
// dll/win32/shlwapi/propbag.cpp:24: #define MODE_CAN_WRITE(dwMode) (((dwMode) & (STGM_READ | STGM_WRITE | STGM_READWRITE)) != STGM_READ) // gen:5740326d6da0
#[allow(unused_macros)]
macro_rules! MODE_CAN_WRITE {
    ($dwMode:expr $(,)?) => {
        (::win32macros_rust::c_arith::c_ne((::win32macros_rust::c_arith::c_and(($dwMode), (STGM_READ | STGM_WRITE | STGM_READWRITE))), STGM_READ))
    };
}
#[allow(unused_imports)]
pub(crate) use MODE_CAN_WRITE;
// ==== end port macros ====

// ==== port resolve: tree consensus (generated -- re-run `rustconv port resolve`) ====
pub const CLSCTX_INPROC_SERVER: DWORD = 0x1; // acppage-rust/src/prelude.rs // gen:b43ac871f918
pub const CMIC_MASK_FLAG_LOG_USAGE: u32 = 67108864; // cabview-rust/src/types_amd64.rs // gen:545d546b659a
pub const CMIC_MASK_FLAG_NO_UI: u32 = 1024; // cabview-rust/src/types_amd64.rs // gen:702bb68f8451
pub const CMIC_MASK_UNICODE: u32 = 16384; // cabview-rust/src/types_amd64.rs // gen:7b305a92501c
pub const CP_ACP: u32 = 0; // advapi32-sys/src/bindgen_amd64.rs // gen:b2344a3cbdb6
pub const CP_UTF7: u32 = 65000; // advapi32-sys/src/bindgen_amd64.rs // gen:b0f254ddaf32
pub const SHGDN_FORADDRESSBAR: tagSHGDN = tagSHGDN_SHGDN_FORADDRESSBAR; // island enum // gen:bcc04c8a99c3
pub const SHGDN_FOREDITING: tagSHGDN = tagSHGDN_SHGDN_FOREDITING; // island enum // gen:f67a535ae16f
pub const SHGDN_FORPARSING: tagSHGDN = tagSHGDN_SHGDN_FORPARSING; // island enum // gen:adc87fec1855
pub const SHGDN_INFOLDER: tagSHGDN = tagSHGDN_SHGDN_INFOLDER; // island enum // gen:91165c2140db
pub const SHGDN_NORMAL: tagSHGDN = tagSHGDN_SHGDN_NORMAL; // island enum // gen:a5dd771df8cc
pub const SHKEY_Key_Shell: _shellkey_flags = _shellkey_flags_SHKEY_Key_Shell; // island enum // gen:885375ff5fb7
pub const SHKEY_Key_ShellNoRoam: _shellkey_flags = _shellkey_flags_SHKEY_Key_ShellNoRoam; // island enum // gen:4da73a4828de
pub const SHKEY_Root_HKCU: _shellkey_flags = _shellkey_flags_SHKEY_Root_HKCU; // island enum // gen:579c5871ac2b
pub const SHKEY_Root_HKLM: _shellkey_flags = _shellkey_flags_SHKEY_Root_HKLM; // island enum // gen:3a92aca9ba29
pub const STGM_CREATE: u32 = 4096; // activeds-rust/src/types_amd64.rs // gen:b38e4d184253
pub const STGM_READ: u32 = 0; // acppage-rust/src/prelude.rs // gen:c63d44154d01
pub const STGM_READWRITE: u32 = 2; // activeds-rust/src/types_amd64.rs // gen:bc4097f202b7
pub const STGM_WRITE: u32 = 1; // activeds-rust/src/types_amd64.rs // gen:d6b05a6ada23
pub const STREAM_SEEK_CUR: DWORD = 1; // comctl32-rust/src/prelude.rs // gen:fb3424458022
pub const STREAM_SEEK_SET: DWORD = 0; // comctl32-rust/src/prelude.rs // gen:7efdff3b6280
extern "C" {
    pub fn ros_dbg_log( cls: ::core::ffi::c_uint, ch: *mut __wine_debug_channel, file: *const ::core::ffi::c_char, func: *const ::core::ffi::c_char, line: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ... ) -> ::core::ffi::c_int; // winegdi-rust/src/types_i386.rs // gen:3291f684b033
    pub static GUID_NULL: IID; // evr-rust/src/types_amd64.rs // gen:baf72c332eee
    pub static IID_IStream: GUID; // aclui-rust/src/types_amd64.rs // gen:fa5c22881679
}
extern "system" {
    pub fn CloseHandle(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:4a43278b42fd
    pub fn CoCreateInstance( rclsid: *const CLSID, pUnkOuter: LPUNKNOWN, dwClsContext: DWORD, iid: *const IID, ppv: *mut LPVOID, ) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:37c979b076a1
    pub fn CoTaskMemAlloc(size: SIZE_T) -> LPVOID; // aclui-rust/src/types_i386.rs // gen:08edf66ac946
    pub fn CoTaskMemFree(ptr: LPVOID); // aclui-rust/src/types_i386.rs // gen:846a5162273d
    pub fn CreateBindCtx(reserved: DWORD, ppbc: *mut LPBC) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:1679e744220f
    pub fn CreateFileW( arg1: LPCWSTR, arg2: DWORD, arg3: DWORD, arg4: LPSECURITY_ATTRIBUTES, arg5: DWORD, arg6: DWORD, arg7: HANDLE, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:90b2fdf62411
    pub fn CreatePopupMenu() -> HMENU; // aclui-rust/src/types_i386.rs // gen:c2b6cb88071b
    pub fn DeleteCriticalSection(arg1: PCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:7893eb6ab4e4
    pub fn DestroyMenu(arg1: HMENU) -> BOOL; // aclui-rust/src/types_i386.rs // gen:5f33e0f590fb
    pub fn EnterCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:b4d73724c7aa
    pub fn GUIDFromStringW(psz: PCWSTR, pguid: LPGUID) -> BOOL; // netshell-rust/src/types_i386.rs // gen:092a31f006db
    pub fn GetDC(arg1: HWND) -> HDC; // aclui-rust/src/types_i386.rs // gen:39c5b894d19a
    pub fn GetFileAttributesW(lpFileName: LPCWSTR) -> DWORD; // aclui-rust/src/types_i386.rs // gen:9a4eff018916
    pub fn GetLastError() -> DWORD; // aclui-rust/src/types_i386.rs // gen:50e246193424
    pub fn GetMenuDefaultItem(hMenu: HMENU, fByPos: UINT, gmdiFlags: UINT) -> UINT; // aclui-rust/src/types_i386.rs // gen:49e05945f9ee
    pub fn GetPrivateProfileStringW( lpAppName: LPCWSTR, lpKeyName: LPCWSTR, lpDefault: LPCWSTR, lpReturnedString: LPWSTR, nSize: DWORD, lpFileName: LPCWSTR, ) -> DWORD; // aclui-rust/src/types_i386.rs // gen:e751495e0765
    pub fn GetSystemMetrics(arg1: ::core::ffi::c_int) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:33a0dab07dca
    pub fn GetVersion() -> DWORD; // aclui-rust/src/types_i386.rs // gen:4652a0b3e9c8
    pub fn InitializeCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:4cc9a88dd118
    pub fn LeaveCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:d32c25758174
    pub fn LoadCursorW(arg1: HINSTANCE, arg2: LPCWSTR) -> HCURSOR; // aclui-rust/src/types_i386.rs // gen:88639451dc1c
    pub fn LocalAlloc(arg1: UINT, arg2: SIZE_T) -> HLOCAL; // aclui-rust/src/types_i386.rs // gen:68642d9620a9
    pub fn LocalFree(arg1: HLOCAL) -> HLOCAL; // aclui-rust/src/types_i386.rs // gen:7fcc067b765c
    pub fn MultiByteToWideChar( arg1: UINT, arg2: DWORD, arg3: LPCSTR, arg4: ::core::ffi::c_int, arg5: LPWSTR, arg6: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:364345b52ec2
    pub fn ReleaseDC(arg1: HWND, arg2: HDC) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:0952239cd2d2
    pub fn SetCursor(arg1: HCURSOR) -> HCURSOR; // aclui-rust/src/types_i386.rs // gen:2ccc224e8201
    pub fn SysAllocString(arg1: *const OLECHAR) -> BSTR; // msctf-rust/src/types_i386.rs // gen:03b4c5b87ae3
    pub fn SysAllocStringByteLen(arg1: LPCSTR, arg2: UINT) -> BSTR; // msctf-rust/src/types_i386.rs // gen:7136119ce302
    pub fn VariantChangeType( arg1: *mut VARIANTARG, arg2: *const VARIANTARG, arg3: USHORT, arg4: ::core::ffi::c_ushort, ) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:2b9e75060127
    pub fn VariantClear(arg1: *mut VARIANT) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:8c6dc22b6e59
    pub fn VariantCopy(arg1: *mut VARIANTARG, arg2: *const VARIANTARG) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:2c505245827f
    pub fn VariantInit(arg1: *mut VARIANT); // msctf-rust/src/types_i386.rs // gen:fca98c79a4f1
    pub fn WritePrivateProfileStringW( arg1: LPCWSTR, arg2: LPCWSTR, arg3: LPCWSTR, arg4: LPCWSTR, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:a228bf4cf3d5
    pub fn lstrcmpiW(arg1: LPCWSTR, arg2: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:f3454dea79d1
    pub fn lstrlenW(arg1: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:244f3df56f54
}
// ==== end port resolve ====

// ==== port resolve: cross-TU definitions (generated) ====
pub use crate::shlwapi_shims::policy_cpp_h::POLICY_STATE;
pub use crate::shlwapi_shims::policy_cpp_h::PSHPOLICY_RESULT;
pub use crate::shlwapi_shims::policy_cpp_h::SHPOLICY_CONSTRAINT;
pub use crate::shlwapi_shims::policy_cpp_h::SHPOLICY_ITEM;
// ==== end cross-TU definitions ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, RtlUnicodeStringPrintf, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbLengthW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfExW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};
pub use conutils_h::{AnsiText, Binary, CON_STREAM, CON_STREAM_MODE, CON_WRITE_FUNC, ConInitStdStreams, ConInitStdStreamsAndMode, ConMsgPrintf, ConMsgPuts, ConPrintf, ConPrintfV, ConPuts, ConResMsgPrintf, ConResMsgPrintfEx, ConResPrintf, ConResPrintfEx, ConResPrintfV, ConResPuts, ConResPutsEx, ConSetThreadUILanguage, ConStdStreamsSetCacheCodePage, ConStreamGetOSHandle, ConStreamInit, ConStreamInitEx, ConStreamSetCacheCodePage, ConStreamSetMode, ConStreamSetOSHandle, ConStreamWrite, ConWrite, INVALID_CP, K32LoadStringW, PCON_STREAM, StdErr, StdIn, StdOut, UTF16Text, UTF8Text, WideText, csStdErr, csStdIn, csStdOut};

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// ==== end port local types ====

// ==== port externs: C functions declared outside the island -- c2rust signature, clang calling convention (generated -- `rustconv port resolve`) ====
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

/// shlwapi_undoc.h: `HRESULT_FROM_WIN32(ERROR_DATATYPE_MISMATCH)`, a function-like macro
/// bindgen drops. ERROR_DATATYPE_MISMATCH is 1629 (0x65D).
pub const E_DATATYPE_MISMATCH: HRESULT = 0x8007_065D_u32 as HRESULT;

// ==== port resolve: wine debug channels (generated) ====
#[repr(C)]
pub struct __wine_debug_channel { // wine/debug.h
    pub flags: ::core::ffi::c_uchar,
    pub name: [::core::ffi::c_char; 15],
}
pub static mut __wine_dbch_shell: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x73\x68\x65\x6c\x6c\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch___default: *mut __wine_debug_channel =
    unsafe { &raw mut __wine_dbch_shell };
// ==== end wine debug channels ====
