//! devmgr-rust prelude — the single import surface the translated modules use.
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

// ================= ATL ========================================================================
// ATL's CStringW/CComPtr/containers, ported once in atlclasses-rust.
pub use atl_rust::{atl_format, atl_format_id, CA2WEX, CW2AEX, CAtlArray, CAtlList, CComPtr, CHeapPtr, CSimpleArray, CLocalAllocator, CSimpleMap, CStringA, CStringW, POSITION, _AtlBaseModule};
pub use atl_rust::CStringW as CSimpleString;
pub use atl_rust::CStringW as CString;
pub use atl_rust::CStringW as CAtlStringW;
pub use atl_rust::CStringW as CAtlString;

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

// ==== port cppapp: the module's C++ classes (generated -- `rustconv port cppapp`) ====
pub use crate::devmgr::cpp_classes::*;
pub use crate::devmgr::cpp_classes::{CBus, CClassNode, CClassNode__VTBL_b0, CClassNode__delete, CClassNode__dynamic_cast, CClassNode__make_0, CClassNode__make_copy, CClassNode__new_0, CClassNode__new_copy, CClassNode__new_in_0, CClassNode__new_in_copy, CClassNode__zeroed, CDeviceManager, CDeviceManager__delete, CDeviceManager__make_0, CDeviceManager__new_0, CDeviceManager__new_in_0, CDeviceManager__zeroed, CDeviceNode, CDeviceNode__VTBL_b0, CDeviceNode__delete, CDeviceNode__dynamic_cast, CDeviceNode__make_0, CDeviceNode__make_1, CDeviceNode__new_0, CDeviceNode__new_1, CDeviceNode__new_in_0, CDeviceNode__new_in_1, CDeviceNode__vtbl, CDeviceNode__zeroed, CDeviceView, CDeviceView__delete, CDeviceView__make_0, CDeviceView__new_0, CDeviceView__new_in_0, CDeviceView__zeroed, CM_POWER_DATA, CM_Power_Data_s, CM_Power_Data_s__delete, CM_Power_Data_s__make_0, CM_Power_Data_s__new_0, CM_Power_Data_s__new_in_0, CM_Power_Data_s__zeroed, CNode, CNode__VTBL_own, CNode__delete, CNode__make_0, CNode__make_1, CNode__new_0, CNode__new_1, CNode__new_in_0, CNode__new_in_1, CNode__vtbl, CNode__zeroed, CResourceNode, CResourceNode__VTBL_b0, CResourceNode__delete, CResourceNode__make_0, CResourceNode__new_0, CResourceNode__new_in_0, CResourceNode__zeroed, CResourceTypeNode, CResourceTypeNode__VTBL_b0, CResourceTypeNode__delete, CResourceTypeNode__make_0, CResourceTypeNode__new_0, CResourceTypeNode__new_in_0, CResourceTypeNode__zeroed, CRootNode, CRootNode__VTBL_b0, CRootNode__delete, CRootNode__make_0, CRootNode__make_copy, CRootNode__new_0, CRootNode__new_copy, CRootNode__new_in_0, CRootNode__new_in_copy, CRootNode__zeroed, Eisa, HARDWARE_PAGE_DATA, HWCLASSDEVINFO, HWDEVINFO, InterfaceTypeUndefined, Internal, InternalPowerBus, Isa, MPIBus, MPSABus, MainMenuHintTable, MaximumInterfaceType, MicroChannel, NuBus, PCIBus, PCMCIABus, PCM_POWER_DATA, PHARDWARE_PAGE_DATA, PHWCLASSDEVINFO, PHWDEVINFO, PNPBus, PNPISABus, ProcessorInternal, RefreshThreadData, RefreshThreadData__delete, RefreshThreadData__make_0, RefreshThreadData__new_0, RefreshThreadData__new_in_0, RefreshThreadData__zeroed, SystemMenuHintTable, TurboChannel, VMEBus, Vmcs, _CM_FULL_RESOURCE_DESCRIPTOR, _CM_FULL_RESOURCE_DESCRIPTOR__delete, _CM_FULL_RESOURCE_DESCRIPTOR__make_0, _CM_FULL_RESOURCE_DESCRIPTOR__new_0, _CM_FULL_RESOURCE_DESCRIPTOR__new_in_0, _CM_FULL_RESOURCE_DESCRIPTOR__zeroed, _CM_PARTIAL_RESOURCE_DESCRIPTOR, _CM_PARTIAL_RESOURCE_DESCRIPTOR__delete, _CM_PARTIAL_RESOURCE_DESCRIPTOR__make_0, _CM_PARTIAL_RESOURCE_DESCRIPTOR__new_0, _CM_PARTIAL_RESOURCE_DESCRIPTOR__new_in_0, _CM_PARTIAL_RESOURCE_DESCRIPTOR__u__BusNumber, _CM_PARTIAL_RESOURCE_DESCRIPTOR__u__BusNumber__delete, _CM_PARTIAL_RESOURCE_DESCRIPTOR__u__BusNumber__make_0, _CM_PARTIAL_RESOURCE_DESCRIPTOR__u__BusNumber__new_0, _CM_PARTIAL_RESOURCE_DESCRIPTOR__u__BusNumber__new_in_0, _CM_PARTIAL_RESOURCE_DESCRIPTOR__u__BusNumber__zeroed, _CM_PARTIAL_RESOURCE_DESCRIPTOR__u__DevicePrivate, _CM_PARTIAL_RESOURCE_DESCRIPTOR__u__DevicePrivate__delete, _CM_PARTIAL_RESOURCE_DESCRIPTOR__u__DevicePrivate__make_0, _CM_PARTIAL_RESOURCE_DESCRIPTOR__u__DevicePrivate__new_0, _CM_PARTIAL_RESOURCE_DESCRIPTOR__u__DevicePrivate__new_in_0, _CM_PARTIAL_RESOURCE_DESCRIPTOR__u__DevicePrivate__zeroed, _CM_PARTIAL_RESOURCE_DESCRIPTOR__u__DeviceSpecificData, _CM_PARTIAL_RESOURCE_DESCRIPTOR__u__DeviceSpecificData__delete, _CM_PARTIAL_RESOURCE_DESCRIPTOR__u__DeviceSpecificData__make_0, _CM_PARTIAL_RESOURCE_DESCRIPTOR__u__DeviceSpecificData__new_0, _CM_PARTIAL_RESOURCE_DESCRIPTOR__u__DeviceSpecificData__new_in_0, _CM_PARTIAL_RESOURCE_DESCRIPTOR__u__DeviceSpecificData__zeroed, _CM_PARTIAL_RESOURCE_DESCRIPTOR__u__Dma, _CM_PARTIAL_RESOURCE_DESCRIPTOR__u__Dma__delete, _CM_PARTIAL_RESOURCE_DESCRIPTOR__u__Dma__make_0, _CM_PARTIAL_RESOURCE_DESCRIPTOR__u__Dma__new_0, _CM_PARTIAL_RESOURCE_DESCRIPTOR__u__Dma__new_in_0, _CM_PARTIAL_RESOURCE_DESCRIPTOR__u__Dma__zeroed, _CM_PARTIAL_RESOURCE_DESCRIPTOR__u__Generic, _CM_PARTIAL_RESOURCE_DESCRIPTOR__u__Generic__delete, _CM_PARTIAL_RESOURCE_DESCRIPTOR__u__Generic__make_0, _CM_PARTIAL_RESOURCE_DESCRIPTOR__u__Generic__new_0, _CM_PARTIAL_RESOURCE_DESCRIPTOR__u__Generic__new_in_0, _CM_PARTIAL_RESOURCE_DESCRIPTOR__u__Generic__zeroed, _CM_PARTIAL_RESOURCE_DESCRIPTOR__u__Interrupt, _CM_PARTIAL_RESOURCE_DESCRIPTOR__u__Interrupt__delete, _CM_PARTIAL_RESOURCE_DESCRIPTOR__u__Interrupt__make_0, _CM_PARTIAL_RESOURCE_DESCRIPTOR__u__Interrupt__new_0, _CM_PARTIAL_RESOURCE_DESCRIPTOR__u__Interrupt__new_in_0, _CM_PARTIAL_RESOURCE_DESCRIPTOR__u__Interrupt__zeroed, _CM_PARTIAL_RESOURCE_DESCRIPTOR__u__Memory, _CM_PARTIAL_RESOURCE_DESCRIPTOR__u__Memory__delete, _CM_PARTIAL_RESOURCE_DESCRIPTOR__u__Memory__make_0, _CM_PARTIAL_RESOURCE_DESCRIPTOR__u__Memory__new_0, _CM_PARTIAL_RESOURCE_DESCRIPTOR__u__Memory__new_in_0, _CM_PARTIAL_RESOURCE_DESCRIPTOR__u__Memory__zeroed, _CM_PARTIAL_RESOURCE_DESCRIPTOR__u__Port, _CM_PARTIAL_RESOURCE_DESCRIPTOR__u__Port__delete, _CM_PARTIAL_RESOURCE_DESCRIPTOR__u__Port__make_0, _CM_PARTIAL_RESOURCE_DESCRIPTOR__u__Port__new_0, _CM_PARTIAL_RESOURCE_DESCRIPTOR__u__Port__new_in_0, _CM_PARTIAL_RESOURCE_DESCRIPTOR__u__Port__zeroed, _CM_PARTIAL_RESOURCE_DESCRIPTOR__u__delete, _CM_PARTIAL_RESOURCE_DESCRIPTOR__u__make_0, _CM_PARTIAL_RESOURCE_DESCRIPTOR__u__new_0, _CM_PARTIAL_RESOURCE_DESCRIPTOR__u__new_in_0, _CM_PARTIAL_RESOURCE_DESCRIPTOR__u__zeroed, _CM_PARTIAL_RESOURCE_DESCRIPTOR__zeroed, _CM_PARTIAL_RESOURCE_LIST, _CM_PARTIAL_RESOURCE_LIST__delete, _CM_PARTIAL_RESOURCE_LIST__make_0, _CM_PARTIAL_RESOURCE_LIST__new_0, _CM_PARTIAL_RESOURCE_LIST__new_in_0, _CM_PARTIAL_RESOURCE_LIST__zeroed, _CM_RESOURCE_LIST, _CM_RESOURCE_LIST__delete, _CM_RESOURCE_LIST__make_0, _CM_RESOURCE_LIST__new_0, _CM_RESOURCE_LIST__new_in_0, _CM_RESOURCE_LIST__zeroed, _DEVADVPROP_INFO__anon0__anon0, _DEVADVPROP_INFO__anon0__anon0__delete, _DEVADVPROP_INFO__anon0__anon0__make_0, _DEVADVPROP_INFO__anon0__anon0__new_0, _DEVADVPROP_INFO__anon0__anon0__new_in_0, _DEVADVPROP_INFO__anon0__anon0__zeroed, _DEVADVPROP_INFO__anon0__delete, _DEVADVPROP_INFO__anon0__make_0, _DEVADVPROP_INFO__anon0__new_0, _DEVADVPROP_INFO__anon0__new_in_0, _DEVADVPROP_INFO__anon0__zeroed, _DEVADVPROP_INFO__delete, _DEVADVPROP_INFO__make_0, _DEVADVPROP_INFO__new_0, _DEVADVPROP_INFO__new_in_0, _DEVADVPROP_INFO__zeroed, _ENUMDRIVERFILES_CONTEXT__delete, _ENUMDRIVERFILES_CONTEXT__make_0, _ENUMDRIVERFILES_CONTEXT__new_0, _ENUMDRIVERFILES_CONTEXT__new_in_0, _ENUMDRIVERFILES_CONTEXT__zeroed, _HARDWARE_PAGE_DATA, _HARDWARE_PAGE_DATA__delete, _HARDWARE_PAGE_DATA__make_0, _HARDWARE_PAGE_DATA__new_0, _HARDWARE_PAGE_DATA__new_in_0, _HARDWARE_PAGE_DATA__zeroed, _HWCLASSDEVINFO, _HWCLASSDEVINFO__delete, _HWCLASSDEVINFO__make_0, _HWCLASSDEVINFO__new_0, _HWCLASSDEVINFO__new_in_0, _HWCLASSDEVINFO__zeroed, _HWDEVINFO, _HWDEVINFO__delete, _HWDEVINFO__make_0, _HWDEVINFO__new_0, _HWDEVINFO__new_in_0, _HWDEVINFO__zeroed, _INTERFACE_TYPE, _MENU_HINT__delete, _MENU_HINT__make_0, _MENU_HINT__new_0, _MENU_HINT__new_in_0, _MENU_HINT__zeroed, _bindgen_ty_1, _bindgen_ty_1__bindgen_ty_1, _bindgen_vtable, cpp_alloc, cpp_delete, cpp_delete_array, cpp_free, cpp_new, cpp_new_array, cpp_new_in, cpp_pure_virtual_call, gModule};
// ==== end port cppapp ====

// ==== port resolve: tree consensus (generated -- re-run `rustconv port resolve`) ====
pub const ClassNode: NodeType = NodeType_ClassNode; // island enum // gen:2aa699a43fb9
pub const DIGCDP_FLAG_REMOTE_ADVANCED: i32 = 4; // setupapi-rust/src/prelude.rs // gen:a82060fda74c
pub const DeviceNode: NodeType = NodeType_DeviceNode; // island enum // gen:41f755a2b118
pub const DevicesByConnection: ViewType = ViewType_DevicesByConnection; // island enum // gen:fec825116711
pub const DevicesByType: ViewType = ViewType_DevicesByType; // island enum // gen:9b1051d4b89e
pub const HWPD_LARGELIST: HWPAGE_DISPLAYMODE = HWPAGE_DISPLAYMODE_HWPD_LARGELIST; // island enum // gen:649096e5aa7c
pub const HWPD_MAX: HWPAGE_DISPLAYMODE = HWPAGE_DISPLAYMODE_HWPD_MAX; // island enum // gen:33a8182710a0
pub const HWPD_STANDARDLIST: HWPAGE_DISPLAYMODE = HWPAGE_DISPLAYMODE_HWPD_STANDARDLIST; // island enum // gen:d4a66fac5b30
pub const NM_DBLCLK: u32 = 0xFFFFFFFD; // certmgr-rust/src/prelude.rs // gen:22be2121912b
pub const NM_RCLICK: u32 = 0xFFFFFFFB; // comctl32-rust/src/prelude.rs // gen:2a5680c13cfd
pub const NM_RETURN: u32 = 0xFFFFFFFC; // acppage-rust/src/prelude.rs // gen:35f43780c464
pub const OverlayDisabled: IconOverlays = IconOverlays_OverlayDisabled; // island enum // gen:9266f653a729
pub const OverlayProblem: IconOverlays = IconOverlays_OverlayProblem; // island enum // gen:0a4b74da5a7e
pub const PowerDeviceD0: _DEVICE_POWER_STATE = _DEVICE_POWER_STATE_PowerDeviceD0; // island enum // gen:62f823c36cb8
pub const PowerDeviceD1: _DEVICE_POWER_STATE = _DEVICE_POWER_STATE_PowerDeviceD1; // island enum // gen:1d6d128b9a65
pub const PowerDeviceD2: _DEVICE_POWER_STATE = _DEVICE_POWER_STATE_PowerDeviceD2; // island enum // gen:44da9d22c979
pub const PowerDeviceD3: _DEVICE_POWER_STATE = _DEVICE_POWER_STATE_PowerDeviceD3; // island enum // gen:d960128db132
pub const PowerDeviceUnspecified: _DEVICE_POWER_STATE = _DEVICE_POWER_STATE_PowerDeviceUnspecified; // island enum // gen:a5c4d6945cce
pub const ResourceNode: NodeType = NodeType_ResourceNode; // island enum // gen:8e5ab9856fc9
pub const ResourceTypeNode: NodeType = NodeType_ResourceTypeNode; // island enum // gen:b2e02252b549
pub const ResourcesByConnection: ViewType = ViewType_ResourcesByConnection; // island enum // gen:d57b0a813218
pub const ResourcesByType: ViewType = ViewType_ResourcesByType; // island enum // gen:37ddea9b0050
pub const RootNode: NodeType = NodeType_RootNode; // island enum // gen:2f7e3ac27a73
pub const SB_SETTEXT: i32 = 0x40B; // charmap-rust/src/prelude.rs // gen:9badc2b20f43
pub const TTN_GETDISPINFO: u32 = 0xFFFFFDEE; // mplay32-rust/src/prelude.rs // gen:bae0138287a6
pub const TVHT_ONITEM: i32 = 0x46; // comctl32-rust/src/prelude.rs // gen:7adc37607a40
pub const TVN_SELCHANGED: u32 = 0xFFFFFE3D; // certmgr-rust/src/prelude.rs // gen:37e22e451faa
extern "C" {
    pub fn _beginthreadex( security: *mut c_void, stack_size: u32, start_address: Option<unsafe extern "system" fn(*mut c_void) -> u32>, arglist: *mut c_void, initflag: u32, thrdaddr: *mut u32, ) -> usize; // explorer-rust/src/explorer/syspager.rs // gen:48346135fa15
    pub fn _swprintf(buf: *mut WCHAR, fmt: *const WCHAR, ...) -> c_int; // at-rust/src/prelude.rs // gen:e92f447df785
    pub fn _wcsicmp(s1: *const u16, s2: *const u16) -> i32; // acppage-rust/src/prelude.rs // gen:f10f403758d0
    pub fn _wcsnicmp(s1: *const u16, s2: *const u16, n: usize) -> i32; // activeds-rust/src/prelude.rs // gen:1e75f90b8cc3
    pub fn _wtoi(s: *const u16) -> i32; // chcp-rust/src/prelude.rs // gen:5780a4605643
    pub fn wcscat(dst: *mut u16, src: *const u16) -> *mut u16; // activeds-rust/src/prelude.rs // gen:587742793a2c
    pub fn wcscmp(a: *const u16, b: *const u16) -> c_int; // apphelp-rust/src/prelude.rs // gen:6f1e26b8a292
    pub fn wcscpy(dst: *mut u16, src: *const u16) -> *mut u16; // activeds-rust/src/prelude.rs // gen:13391f57321c
    pub fn wcslen(s: *const u16) -> usize; // access-rust/src/prelude.rs // gen:1246e81e5c62
    pub fn wcsncpy(d: *mut u16, s: *const u16, n: usize) -> *mut u16; // charmap-rust/src/prelude.rs // gen:6d9b5405546b
    pub fn wcstoul(s: *const u16, endptr: *mut *mut u16, base: i32) -> u32; // at-rust/src/prelude.rs // gen:f486c3da2733
    pub static GUID_NULL: IID; // evr-rust/src/types_amd64.rs // gen:baf72c332eee
}
extern "system" {
    pub fn AdjustTokenPrivileges( arg1: HANDLE, arg2: BOOL, arg3: PTOKEN_PRIVILEGES, arg4: DWORD, arg5: PTOKEN_PRIVILEGES, arg6: PDWORD, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:33e72adaf9dd
    pub fn AppendMenuW(arg1: HMENU, arg2: UINT, arg3: UINT_PTR, arg4: LPCWSTR) -> BOOL; // aclui-rust/src/types_i386.rs // gen:dc87a8aac734
    pub fn BeginDeferWindowPos(arg1: ::core::ffi::c_int) -> HDWP; // aclui-rust/src/types_i386.rs // gen:37bf9d553d1a
    pub fn CLSIDFromString(arg1: LPCOLESTR, arg2: LPCLSID) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:027bd053c436
    pub fn CheckMenuItem(arg1: HMENU, arg2: UINT, arg3: UINT) -> DWORD; // aclui-rust/src/types_i386.rs // gen:57a58cacce1f
    pub fn CheckMenuRadioItem(arg1: HMENU, arg2: UINT, arg3: UINT, arg4: UINT, arg5: UINT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:55734a114b85
    pub fn CloseClipboard() -> BOOL; // aclui-rust/src/types_i386.rs // gen:71f0dd708f36
    pub fn CloseHandle(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:4a43278b42fd
    pub fn CreatePopupMenu() -> HMENU; // aclui-rust/src/types_i386.rs // gen:c2b6cb88071b
    pub fn CreateWindowExW( dwExStyle: DWORD, lpClassName: LPCWSTR, lpWindowName: LPCWSTR, dwStyle: DWORD, X: ::core::ffi::c_int, Y: ::core::ffi::c_int, nWidth: ::core::ffi::c_int, nHeight: ::core::ffi::c_int, hWndParent: HWND, hMenu: HMENU, hInstance: HINSTANCE, lpParam: LPVOID, ) -> HWND; // aclui-rust/src/types_i386.rs // gen:13b93f968a36
    pub fn DeferWindowPos( arg1: HDWP, arg2: HWND, arg3: HWND, arg4: ::core::ffi::c_int, arg5: ::core::ffi::c_int, arg6: ::core::ffi::c_int, arg7: ::core::ffi::c_int, arg8: UINT, ) -> HDWP; // aclui-rust/src/types_i386.rs // gen:a909e30ae8e7
    pub fn DeleteMenu(arg1: HMENU, arg2: UINT, arg3: UINT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:c6e121292dfd
    pub fn DestroyIcon(arg1: HICON) -> BOOL; // aclui-rust/src/types_i386.rs // gen:958585eb5152
    pub fn DestroyMenu(arg1: HMENU) -> BOOL; // aclui-rust/src/types_i386.rs // gen:5f33e0f590fb
    pub fn DestroyWindow(arg1: HWND) -> BOOL; // aclui-rust/src/types_i386.rs // gen:b6137cacf702
    pub fn DisableThreadLibraryCalls(arg1: HMODULE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:111127023c7f
    pub fn DispatchMessageW(arg1: *const MSG) -> LRESULT; // aclui-rust/src/types_i386.rs // gen:a39094df6b0b
    pub fn EmptyClipboard() -> BOOL; // aclui-rust/src/types_i386.rs // gen:5c1f8ecb0cde
    pub fn EnableMenuItem(arg1: HMENU, arg2: UINT, arg3: UINT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:2b056abaf099
    pub fn EnableWindow(arg1: HWND, arg2: BOOL) -> BOOL; // aclui-rust/src/types_i386.rs // gen:8d3790002bb6
    pub fn EndDeferWindowPos(arg1: HDWP) -> BOOL; // aclui-rust/src/types_i386.rs // gen:ea33909986b6
    pub fn EndDialog(arg1: HWND, arg2: INT_PTR) -> BOOL; // aclui-rust/src/types_i386.rs // gen:0772d2cbe8ed
    pub fn ExitWindowsEx(arg1: UINT, arg2: DWORD) -> BOOL; // aclui-rust/src/types_i386.rs // gen:9ee803826cac
    pub fn ExpandEnvironmentStringsW(arg1: LPCWSTR, arg2: LPWSTR, arg3: DWORD) -> DWORD; // aclui-rust/src/types_i386.rs // gen:5d86047a10cc
    pub fn FileTimeToSystemTime(arg1: *const FILETIME, arg2: LPSYSTEMTIME) -> BOOL; // aclui-rust/src/types_i386.rs // gen:ad07598c9e6d
    pub fn FindResourceW(arg1: HMODULE, arg2: LPCWSTR, arg3: LPCWSTR) -> HRSRC; // aclui-rust/src/types_i386.rs // gen:dfe1c91ccd15
    pub fn FormatMessageW( dwFlags: DWORD, lpSource: LPCVOID, dwMessageId: DWORD, dwLanguageId: DWORD, lpBuffer: LPWSTR, nSize: DWORD, Arguments: *mut va_list, ) -> DWORD; // aclui-rust/src/types_i386.rs // gen:a7412a9e388e
    pub fn FreeLibrary(arg1: HMODULE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:fcc80d36382e
    pub fn GetAncestor(arg1: HWND, arg2: UINT) -> HWND; // aclui-rust/src/types_i386.rs // gen:15ff8f922c6e
    pub fn GetClientRect(arg1: HWND, arg2: LPRECT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:ef10fc0cc6f5
    pub fn GetComputerNameW(lpBuffer: LPWSTR, nSize: LPDWORD) -> BOOL; // aclui-rust/src/types_i386.rs // gen:e1c183be5b2a
    pub fn GetCurrentProcess() -> HANDLE; // aclui-rust/src/types_i386.rs // gen:0dfc645e02a4
    pub fn GetCursorPos(arg1: LPPOINT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:4ebf9f96bef7
    pub fn GetDlgItem(arg1: HWND, arg2: ::core::ffi::c_int) -> HWND; // aclui-rust/src/types_i386.rs // gen:102d2f98c4f8
    pub fn GetLastError() -> DWORD; // aclui-rust/src/types_i386.rs // gen:50e246193424
    pub fn GetMenu(arg1: HWND) -> HMENU; // aclui-rust/src/types_i386.rs // gen:89b364e05d75
    pub fn GetMenuItemCount(arg1: HMENU) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:ef15aafc1058
    pub fn GetMenuItemRect(arg1: HWND, arg2: HMENU, arg3: UINT, arg4: LPRECT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:fab8dc0ebc71
    pub fn GetMenuState(arg1: HMENU, arg2: UINT, arg3: UINT) -> UINT; // aclui-rust/src/types_i386.rs // gen:4ecbd5d39784
    pub fn GetMessageW(arg1: LPMSG, arg2: HWND, arg3: UINT, arg4: UINT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:2b769d30b290
    pub fn GetModuleHandleW(arg1: LPCWSTR) -> HMODULE; // aclui-rust/src/types_i386.rs // gen:be8cca7cb13f
    pub fn GetParent(arg1: HWND) -> HWND; // aclui-rust/src/types_i386.rs // gen:b32eec491703
    pub fn GetProcAddress(arg1: HINSTANCE, arg2: LPCSTR) -> FARPROC; // aclui-rust/src/types_i386.rs // gen:2f213353c565
    pub fn GetProcessHeap() -> HANDLE; // aclui-rust/src/types_i386.rs // gen:8b50fa1e44f3
    pub fn GetSubMenu(arg1: HMENU, arg2: ::core::ffi::c_int) -> HMENU; // aclui-rust/src/types_i386.rs // gen:96a3f8dc3fb9
    pub fn GetSystemMetrics(arg1: ::core::ffi::c_int) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:33a0dab07dca
    pub fn GetWindowRect(arg1: HWND, arg2: LPRECT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:c643e52829aa
    pub fn GlobalAlloc(arg1: UINT, arg2: SIZE_T) -> HGLOBAL; // aclui-rust/src/types_i386.rs // gen:11e043ac3ce1
    pub fn GlobalFree(arg1: HGLOBAL) -> HGLOBAL; // aclui-rust/src/types_i386.rs // gen:02a360224daf
    pub fn GlobalLock(arg1: HGLOBAL) -> LPVOID; // aclui-rust/src/types_i386.rs // gen:d2174921f32f
    pub fn GlobalUnlock(arg1: HGLOBAL) -> BOOL; // aclui-rust/src/types_i386.rs // gen:004d9f695d6d
    pub fn HeapAlloc(arg1: HANDLE, arg2: DWORD, arg3: SIZE_T) -> PVOID; // aclui-rust/src/types_i386.rs // gen:3aaa7317691b
    pub fn HeapFree(arg1: HANDLE, arg2: DWORD, arg3: PVOID) -> BOOL; // aclui-rust/src/types_i386.rs // gen:cd40b76d9b6b
    pub fn HeapReAlloc(arg1: HANDLE, arg2: DWORD, arg3: PVOID, arg4: SIZE_T) -> PVOID; // aclui-rust/src/types_i386.rs // gen:13245079d396
    pub fn InsertMenuItemW(arg1: HMENU, arg2: UINT, arg3: BOOL, arg4: LPCMENUITEMINFOW) -> BOOL; // aclui-rust/src/types_i386.rs // gen:f9b4501ef1c6
    pub fn IsWindowVisible(arg1: HWND) -> BOOL; // aclui-rust/src/types_i386.rs // gen:284c2890a15a
    pub fn KillTimer(arg1: HWND, arg2: UINT_PTR) -> BOOL; // aclui-rust/src/types_i386.rs // gen:ba76aa7174f9
    pub fn LoadBitmapW(arg1: HINSTANCE, arg2: LPCWSTR) -> HBITMAP; // aclui-rust/src/types_i386.rs // gen:acaecfe97ea7
    pub fn LoadIconW(hInstance: HINSTANCE, lpIconName: LPCWSTR) -> HICON; // aclui-rust/src/types_i386.rs // gen:188f1eee97bb
    pub fn LoadLibraryExW(arg1: LPCWSTR, arg2: HANDLE, arg3: DWORD) -> HINSTANCE; // aclui-rust/src/types_i386.rs // gen:04330743bd1e
    pub fn LoadLibraryW(arg1: LPCWSTR) -> HINSTANCE; // aclui-rust/src/types_i386.rs // gen:5bdbdeebfcb7
    pub fn LoadResource(arg1: HINSTANCE, arg2: HRSRC) -> HGLOBAL; // aclui-rust/src/types_i386.rs // gen:d8e6509045a9
    pub fn LoadStringW( hInstance: HINSTANCE, uID: UINT, lpBuffer: LPWSTR, cchBufferMax: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:cb1bdfb02278
    pub fn LocalAlloc(arg1: UINT, arg2: SIZE_T) -> HLOCAL; // aclui-rust/src/types_i386.rs // gen:68642d9620a9
    pub fn LocalFree(arg1: HLOCAL) -> HLOCAL; // aclui-rust/src/types_i386.rs // gen:7fcc067b765c
    pub fn LockResource(arg1: HGLOBAL) -> PVOID; // aclui-rust/src/types_i386.rs // gen:052ec03930d2
    pub fn LookupPrivilegeValueW(arg1: LPCWSTR, arg2: LPCWSTR, arg3: PLUID) -> BOOL; // aclui-rust/src/types_i386.rs // gen:6fc252fef3c2
    pub fn MapWindowPoints( hWndFrom: HWND, hWndTo: HWND, lpPoints: LPPOINT, cPoints: UINT, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:9c84986486a6
    pub fn MessageBoxW( hWnd: HWND, lpText: LPCWSTR, lpCaption: LPCWSTR, uType: UINT, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:b02599d26998
    pub fn OpenClipboard(arg1: HWND) -> BOOL; // aclui-rust/src/types_i386.rs // gen:e915d24c5cc0
    pub fn OpenProcessToken(arg1: HANDLE, arg2: DWORD, arg3: PHANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:b240d6950849
    pub fn PostMessageW(arg1: HWND, arg2: UINT, arg3: WPARAM, arg4: LPARAM) -> BOOL; // aclui-rust/src/types_i386.rs // gen:0a9a5cfcc4a2
    pub fn PostQuitMessage(arg1: ::core::ffi::c_int); // aclui-rust/src/types_i386.rs // gen:e66160582a3c
    pub fn PtInRect(arg1: LPCRECT, arg2: POINT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:a30b09acfd34
    pub fn RegisterClassExW(arg1: *const WNDCLASSEXW) -> ATOM; // aclui-rust/src/types_i386.rs // gen:e47f01fe05d8
    pub fn ScreenToClient(arg1: HWND, arg2: LPPOINT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:e0b384d622d2
    pub fn SendMessageW(arg1: HWND, arg2: UINT, arg3: WPARAM, arg4: LPARAM) -> LRESULT; // aclui-rust/src/types_i386.rs // gen:9028b9ea3245
    pub fn SetClipboardData(arg1: UINT, arg2: HANDLE) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:b403fa076444
    pub fn SetFocus(arg1: HWND) -> HWND; // aclui-rust/src/types_i386.rs // gen:d2a54359119f
    pub fn SetLastError(arg1: DWORD); // aclui-rust/src/types_i386.rs // gen:08f4ac87288b
    pub fn SetMenuDefaultItem(arg1: HMENU, arg2: UINT, arg3: UINT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:6ce24c1201f0
    pub fn SetTimer(arg1: HWND, arg2: UINT_PTR, arg3: UINT, arg4: TIMERPROC) -> UINT_PTR; // aclui-rust/src/types_i386.rs // gen:4ec7a1ac58ac
    pub fn SetWindowPos( arg1: HWND, arg2: HWND, arg3: ::core::ffi::c_int, arg4: ::core::ffi::c_int, arg5: ::core::ffi::c_int, arg6: ::core::ffi::c_int, arg7: UINT, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:bbf7b4058eae
    pub fn ShowWindow(arg1: HWND, arg2: ::core::ffi::c_int) -> BOOL; // aclui-rust/src/types_i386.rs // gen:a99a94e9f6ba
    pub fn SystemTimeToTzSpecificLocalTime( arg1: *const TIME_ZONE_INFORMATION, arg2: *const SYSTEMTIME, arg3: LPSYSTEMTIME, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:65b3df3b688d
    pub fn TrackPopupMenu( arg1: HMENU, arg2: UINT, arg3: ::core::ffi::c_int, arg4: ::core::ffi::c_int, arg5: ::core::ffi::c_int, arg6: HWND, arg7: LPCRECT, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:61823a6c41db
    pub fn TrackPopupMenuEx( arg1: HMENU, arg2: UINT, arg3: ::core::ffi::c_int, arg4: ::core::ffi::c_int, arg5: HWND, arg6: LPTPMPARAMS, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:05ea5e871263
    pub fn TranslateMessage(arg1: *const MSG) -> BOOL; // aclui-rust/src/types_i386.rs // gen:66dd7ed322c3
    pub fn UnregisterClassW(arg1: LPCWSTR, arg2: HINSTANCE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:840c9d3f3b80
}
// ==== end port resolve ====

// ==== port resolve: cross-TU definitions (generated) ====
pub use crate::devmgr::misc_cpp_h::CanDisableDevice;
pub use crate::devmgr::misc_cpp_h::ConvertMultiByteToUnicode;
pub use crate::devmgr::devprblm_cpp_h::DeviceProblemTextW;
pub use crate::devmgr::api_cpp_h::DevicePropertiesExW;
pub use crate::devmgr::misc_cpp_h::EnableDevice;
pub use crate::devmgr::misc_cpp_h::FindCurrentDriver;
pub use crate::devmgr::misc_cpp_h::GetDeviceAndComputerName;
pub use crate::devmgr::misc_cpp_h::GetDeviceDescriptionString;
pub use crate::devmgr::misc_cpp_h::GetDeviceLocationString;
pub use crate::devmgr::misc_cpp_h::GetDeviceManufacturerString;
pub use crate::devmgr::misc_cpp_h::GetDeviceStatusString;
pub use crate::devmgr::misc_cpp_h::GetDeviceTypeString;
pub use crate::devmgr::misc_cpp_h::GetDriverDateString;
pub use crate::devmgr::misc_cpp_h::GetDriverProviderString;
pub use crate::devmgr::misc_cpp_h::GetDriverVersionString;
pub use crate::devmgr::hwresource_cpp_h::GetResourceList;
pub use crate::devmgr::misc_cpp_h::IsDeviceHidden;
pub use crate::devmgr::misc_cpp_h::IsDeviceStarted;
pub use crate::devmgr::misc_cpp_h::IsDriverInstalled;
pub use crate::devmgr::misc_cpp_h::LengthOfStrResource;
pub use crate::devmgr::misc_cpp_h::ListViewGetSelectedItemData;
pub use crate::devmgr::misc_cpp_h::LoadAndInitComctl32;
pub use crate::devmgr::hwresource_cpp_h::ResourcesProcDriverDlgProc;
pub use crate::devmgr::devprblm_cpp_h::ShowDeviceProblemWizard;
// ==== end cross-TU definitions ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, RtlUnicodeStringPrintf, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbLengthW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfExW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};
pub use conutils_h::{AnsiText, Binary, CON_STREAM, CON_STREAM_MODE, CON_WRITE_FUNC, ConInitStdStreams, ConInitStdStreamsAndMode, ConMsgPrintf, ConMsgPuts, ConPrintf, ConPrintfV, ConPuts, ConResMsgPrintf, ConResMsgPrintfEx, ConResPrintf, ConResPrintfEx, ConResPrintfV, ConResPuts, ConResPutsEx, ConSetThreadUILanguage, ConStdStreamsSetCacheCodePage, ConStreamGetOSHandle, ConStreamInit, ConStreamInitEx, ConStreamSetCacheCodePage, ConStreamSetMode, ConStreamSetOSHandle, ConStreamWrite, ConWrite, INVALID_CP, K32LoadStringW, PCON_STREAM, StdErr, StdIn, StdOut, UTF16Text, UTF8Text, WideText, csStdErr, csStdIn, csStdOut};

// ==== port facts: constants evaluated by clang from the C headers (generated -- `rustconv port resolve`) ====
pub const BTN_DISABLE_DRV: i32 = 3; // clang, MainWindow.cpp
pub const BTN_ENABLE_DRV: i32 = 2; // clang, MainWindow.cpp
pub const BTN_PROPERTIES: i32 = 0; // clang, MainWindow.cpp
pub const BTN_SCAN_HARDWARE: i32 = 1; // clang, MainWindow.cpp
pub const BTN_UNINSTALL_DRV: i32 = 5; // clang, MainWindow.cpp
pub const BTN_UPDATE_DRV: i32 = 4; // clang, MainWindow.cpp
pub const CX_TYPECOLUMN_WIDTH: i32 = 0x50; // clang, hwpage.cpp
pub const PDCAP_D0_SUPPORTED: i32 = 1; // clang, advprop.cpp
pub const PDCAP_D1_SUPPORTED: i32 = 2; // clang, advprop.cpp
pub const PDCAP_D2_SUPPORTED: i32 = 4; // clang, advprop.cpp
pub const PDCAP_D3_SUPPORTED: i32 = 8; // clang, advprop.cpp
pub const PDCAP_WAKE_FROM_D0_SUPPORTED: i32 = 0x10; // clang, advprop.cpp
pub const PDCAP_WAKE_FROM_D1_SUPPORTED: i32 = 0x20; // clang, advprop.cpp
pub const PDCAP_WAKE_FROM_D2_SUPPORTED: i32 = 0x40; // clang, advprop.cpp
pub const PDCAP_WAKE_FROM_D3_SUPPORTED: i32 = 0x80; // clang, advprop.cpp
pub const PDCAP_WARM_EJECT_SUPPORTED: i32 = 0x100; // clang, advprop.cpp
pub const REFRESH_TIMER: i32 = 1; // clang, MainWindow.cpp
// ==== end port facts ====

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// ==== end port local types ====

// ==== port externs: C functions declared outside the island -- c2rust signature, clang calling convention (generated -- `rustconv port resolve`) ====
extern "C" {
    pub fn wsprintfW(arg1: LPWSTR, arg2: LPCWSTR, ...) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs
}
extern "system" {
    pub fn CM_Connect_MachineW(UNCServerName: PCWSTR, phMachine: PHMACHINE) -> CONFIGRET; // desk-rust/src/types_i386.rs
    pub fn CM_Get_DevNode_Registry_PropertyW( dnDevInst: DEVINST, ulProperty: ULONG, pulRegDataType: PULONG, Buffer: PVOID, pulLength: PULONG, ulFlags: ULONG, ) -> CONFIGRET; // desk-rust/src/types_i386.rs
    pub fn CM_Get_HW_Prof_Flags_ExW( szDevInstName: DEVINSTID_W, ulHardwareProfile: ULONG, pulValue: PULONG, ulFlags: ULONG, hMachine: HMACHINE, ) -> CONFIGRET; // desk-rust/src/types_i386.rs
    pub fn CallWindowProcW( arg1: WNDPROC, arg2: HWND, arg3: UINT, arg4: WPARAM, arg5: LPARAM, ) -> LRESULT; // aclui-rust/src/types_i386.rs
    pub fn CreateDialogParamW( arg1: HINSTANCE, arg2: LPCWSTR, arg3: HWND, arg4: DLGPROC, arg5: LPARAM, ) -> HWND; // aclui-rust/src/types_i386.rs
    pub fn DefWindowProcW(arg1: HWND, arg2: UINT, arg3: WPARAM, arg4: LPARAM) -> LRESULT; // aclui-rust/src/types_i386.rs
    pub fn DialogBoxParamW( arg1: HINSTANCE, arg2: LPCWSTR, arg3: HWND, arg4: DLGPROC, arg5: LPARAM, ) -> INT_PTR; // aclui-rust/src/types_i386.rs
    pub fn GetDateFormatW( arg1: LCID, arg2: DWORD, arg3: *const SYSTEMTIME, arg4: LPCWSTR, arg5: LPWSTR, arg6: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs
    pub fn GetFileVersionInfoSizeW(arg1: LPCWSTR, arg2: PDWORD) -> DWORD; // drwtsn32-rust/src/types_i386.rs
    pub fn GetFileVersionInfoW(arg1: LPCWSTR, arg2: DWORD, arg3: DWORD, arg4: PVOID) -> BOOL; // drwtsn32-rust/src/types_i386.rs
    pub fn GetPropW(arg1: HWND, arg2: LPCWSTR) -> HANDLE; // aclui-rust/src/types_i386.rs
    #[cfg_attr(target_arch = "x86", link_name = "GetWindowLongW")]
    pub fn GetWindowLongPtrW(hWnd: HWND, nIndex: INT) -> LONG_PTR; // charmap-rust/src/prelude.rs
    pub fn GetWindowTextLengthW(arg1: HWND) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs
    pub fn LoadCursorW(arg1: HINSTANCE, arg2: LPCWSTR) -> HCURSOR; // aclui-rust/src/types_i386.rs
    pub fn LoadImageW( hInst: HINSTANCE, name: LPCWSTR, type_: UINT, cx: ::core::ffi::c_int, cy: ::core::ffi::c_int, fuLoad: UINT, ) -> HANDLE; // aclui-rust/src/types_i386.rs
    pub fn RegQueryValueExW( hKey: HKEY, lpValueName: LPCWSTR, lpReserved: LPDWORD, lpType: LPDWORD, lpData: LPBYTE, lpcbData: LPDWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs
    pub fn RemovePropW(arg1: HWND, arg2: LPCWSTR) -> HANDLE; // aclui-rust/src/types_i386.rs
    pub fn SendDlgItemMessageW( arg1: HWND, arg2: ::core::ffi::c_int, arg3: UINT, arg4: WPARAM, arg5: LPARAM, ) -> LRESULT; // aclui-rust/src/types_i386.rs
    pub fn SetDlgItemTextW(arg1: HWND, arg2: ::core::ffi::c_int, arg3: LPCWSTR) -> BOOL; // aclui-rust/src/types_i386.rs
    pub fn SetPropW(arg1: HWND, arg2: LPCWSTR, arg3: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs
    #[cfg_attr(target_arch = "x86", link_name = "SetWindowLongW")]
    pub fn SetWindowLongPtrW(hWnd: HWND, nIndex: INT, dwNewLong: LONG_PTR) -> LONG_PTR; // charmap-rust/src/prelude.rs
    pub fn SetWindowTextW(arg1: HWND, arg2: LPCWSTR) -> BOOL; // aclui-rust/src/types_i386.rs
    pub fn SetupDiCreateDeviceInfoListExW( arg1: *const GUID, arg2: HWND, arg3: PCWSTR, arg4: PVOID, ) -> HDEVINFO; // desk-rust/src/types_i386.rs
    pub fn SetupDiEnumDriverInfoW( arg1: HDEVINFO, arg2: PSP_DEVINFO_DATA, arg3: DWORD, arg4: DWORD, arg5: PSP_DRVINFO_DATA_W, ) -> BOOL; // desk-rust/src/types_i386.rs
    pub fn SetupDiGetClassDescriptionW( ClassGuid: *const GUID, ClassDescription: PWSTR, ClassDescriptionSize: DWORD, RequiredSize: PDWORD, ) -> BOOL; // desk-rust/src/types_i386.rs
    pub fn SetupDiGetClassDevPropertySheetsW( arg1: HDEVINFO, arg2: PSP_DEVINFO_DATA, arg3: LPPROPSHEETHEADERW, arg4: DWORD, arg5: PDWORD, arg6: DWORD, ) -> BOOL; // desk-rust/src/types_i386.rs
    pub fn SetupDiGetClassDevsW( arg1: *const GUID, arg2: PCWSTR, arg3: HWND, arg4: DWORD, ) -> HDEVINFO; // desk-rust/src/types_i386.rs
    pub fn SetupDiGetDeviceInstallParamsW( arg1: HDEVINFO, arg2: PSP_DEVINFO_DATA, arg3: PSP_DEVINSTALL_PARAMS_W, ) -> BOOL; // desk-rust/src/types_i386.rs
    pub fn SetupDiGetDeviceInstanceIdW( DeviceInfoSet: HDEVINFO, DeviceInfoData: PSP_DEVINFO_DATA, DeviceInstanceId: PWSTR, DeviceInstanceIdSize: DWORD, RequiredSize: PDWORD, ) -> BOOL; // desk-rust/src/types_i386.rs
    pub fn SetupDiGetDeviceRegistryPropertyW( DeviceInfoSet: HDEVINFO, DeviceInfoData: PSP_DEVINFO_DATA, Property: DWORD, PropertyRegDataType: PDWORD, PropertyBuffer: PBYTE, PropertyBufferSize: DWORD, RequiredSize: PDWORD, ) -> BOOL; // desk-rust/src/types_i386.rs
    pub fn SetupDiGetDriverInfoDetailW( DeviceInfoSet: HDEVINFO, DeviceInfoData: PSP_DEVINFO_DATA, DriverInfoData: PSP_DRVINFO_DATA_W, DriverInfoDetailData: PSP_DRVINFO_DETAIL_DATA_W, DriverInfoDetailDataSize: DWORD, RequiredSize: PDWORD, ) -> BOOL; // desk-rust/src/types_i386.rs
    pub fn SetupDiOpenDeviceInfoW( arg1: HDEVINFO, arg2: PCWSTR, arg3: HWND, arg4: DWORD, arg5: PSP_DEVINFO_DATA, ) -> BOOL; // desk-rust/src/types_i386.rs
    pub fn SetupDiSetClassInstallParamsW( DeviceInfoSet: HDEVINFO, DeviceInfoData: PSP_DEVINFO_DATA, ClassInstallParams: PSP_CLASSINSTALL_HEADER, ClassInstallParamsSize: DWORD, ) -> BOOL; // desk-rust/src/types_i386.rs
    pub fn SetupDiSetDeviceInstallParamsW( arg1: HDEVINFO, arg2: PSP_DEVINFO_DATA, arg3: PSP_DEVINSTALL_PARAMS_W, ) -> BOOL; // desk-rust/src/types_i386.rs
    pub fn SetupDiSetSelectedDriverW( arg1: HDEVINFO, arg2: PSP_DEVINFO_DATA, arg3: PSP_DRVINFO_DATA_W, ) -> BOOL; // desk-rust/src/types_i386.rs
    pub fn SetupScanFileQueueW( arg1: HSPFILEQ, arg2: DWORD, arg3: HWND, arg4: PSP_FILE_CALLBACK_W, arg5: PVOID, arg6: PDWORD, ) -> BOOL; // desk-rust/src/types_i386.rs
    pub fn VerQueryValueW(arg1: LPCVOID, arg2: LPCWSTR, arg3: *mut LPVOID, arg4: PUINT) -> BOOL; // drwtsn32-rust/src/types_i386.rs
}
pub use crate::prelude::CM_Connect_MachineW as CM_Connect_Machine; // sdk alias
pub use crate::prelude::CM_Get_DevNode_Registry_PropertyW as CM_Get_DevNode_Registry_Property; // sdk alias
pub use crate::prelude::CM_Get_HW_Prof_Flags_ExW as CM_Get_HW_Prof_Flags_Ex; // sdk alias
pub use crate::prelude::CallWindowProcW as CallWindowProc; // sdk alias
pub use crate::prelude::CreateDialogParamW as CreateDialogParam; // sdk alias
pub use crate::prelude::DefWindowProcW as DefWindowProc; // sdk alias
pub use crate::prelude::DialogBoxParamW as DialogBoxParam; // sdk alias
pub use crate::prelude::GetDateFormatW as GetDateFormat; // sdk alias
pub use crate::prelude::GetFileVersionInfoW as GetFileVersionInfo; // sdk alias
pub use crate::prelude::GetFileVersionInfoSizeW as GetFileVersionInfoSize; // sdk alias
pub use crate::prelude::GetPropW as GetProp; // sdk alias
pub use crate::prelude::GetWindowLongPtrW as GetWindowLongPtr; // sdk alias
pub use crate::prelude::GetWindowTextLengthW as GetWindowTextLength; // sdk alias
pub use crate::prelude::LoadCursorW as LoadCursor; // sdk alias
pub use crate::prelude::LoadIconW as LoadIcon; // sdk alias
pub use crate::prelude::LoadImageW as LoadImage; // sdk alias
pub use crate::prelude::LoadLibraryW as LoadLibrary; // sdk alias
pub use crate::prelude::LoadStringW as LoadString; // sdk alias
pub use crate::prelude::MessageBoxW as MessageBox; // sdk alias
pub use crate::prelude::PostMessageW as PostMessage; // sdk alias
pub use crate::prelude::RegQueryValueExW as RegQueryValueEx; // sdk alias
pub use crate::prelude::RemovePropW as RemoveProp; // sdk alias
pub use crate::prelude::SendDlgItemMessageW as SendDlgItemMessage; // sdk alias
pub use crate::prelude::SendMessageW as SendMessage; // sdk alias
pub use crate::prelude::SetDlgItemTextW as SetDlgItemText; // sdk alias
pub use crate::prelude::SetPropW as SetProp; // sdk alias
pub use crate::prelude::SetWindowLongPtrW as SetWindowLongPtr; // sdk alias
pub use crate::prelude::SetWindowTextW as SetWindowText; // sdk alias
pub use crate::prelude::SetupDiCreateDeviceInfoListExW as SetupDiCreateDeviceInfoListEx; // sdk alias
pub use crate::prelude::SetupDiEnumDriverInfoW as SetupDiEnumDriverInfo; // sdk alias
pub use crate::prelude::SetupDiGetClassDescriptionW as SetupDiGetClassDescription; // sdk alias
pub use crate::prelude::SetupDiGetClassDevPropertySheetsW as SetupDiGetClassDevPropertySheets; // sdk alias
pub use crate::prelude::SetupDiGetClassDevsW as SetupDiGetClassDevs; // sdk alias
pub use crate::prelude::SetupDiGetDeviceInstallParamsW as SetupDiGetDeviceInstallParams; // sdk alias
pub use crate::prelude::SetupDiGetDeviceInstanceIdW as SetupDiGetDeviceInstanceId; // sdk alias
pub use crate::prelude::SetupDiGetDeviceRegistryPropertyW as SetupDiGetDeviceRegistryProperty; // sdk alias
pub use crate::prelude::SetupDiGetDriverInfoDetailW as SetupDiGetDriverInfoDetail; // sdk alias
pub use crate::prelude::SetupDiOpenDeviceInfoW as SetupDiOpenDeviceInfo; // sdk alias
pub use crate::prelude::SetupDiSetClassInstallParamsW as SetupDiSetClassInstallParams; // sdk alias
pub use crate::prelude::SetupDiSetDeviceInstallParamsW as SetupDiSetDeviceInstallParams; // sdk alias
pub use crate::prelude::SetupDiSetSelectedDriverW as SetupDiSetSelectedDriver; // sdk alias
pub use crate::prelude::SetupScanFileQueueW as SetupScanFileQueue; // sdk alias
pub use crate::prelude::VerQueryValueW as VerQueryValue; // sdk alias
pub use crate::prelude::wsprintfW as wsprintf; // sdk alias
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

// ==== port macros: SDK header macros, lowered from the preprocessor's own expansion (generated -- re-run `rustconv port macros`) ====
#[macro_export] macro_rules! INDEXTOOVERLAYMASK { ($p0:expr $(,)?) => { (::win32macros_rust::c_arith::c_shl($p0, 8i32)) }; } // gen:2b0ec597756f
#[macro_export] macro_rules! ListView_DeleteAllItems { ($p0:expr $(,)?) => { ((SendMessageW((($p0) as _), (((0x1000 + 9)) as _), ((0) as _), ((0) as _))) as BOOL) }; } // gen:d9cc9460e98a
#[macro_export] macro_rules! ListView_GetItem { ($p0:expr, $p1:expr $(,)?) => { ((SendMessageW((($p0) as _), (((0x1000 + 75)) as _), ((0) as _), (($p1) as LPARAM))) as BOOL) }; } // gen:c3e93244705d
#[macro_export] macro_rules! ListView_GetItemCount { ($p0:expr $(,)?) => { ((SendMessageW((($p0) as _), (((0x1000 + 4)) as _), ((0) as _), ((0) as _))) as c_int) }; } // gen:d120d9ae80f8
#[macro_export] macro_rules! ListView_GetItemText { ($p0:expr, $p1:expr, $p2:expr, $p3:expr, $p4:expr $(,)?) => { { let mut _ms_lvi: LVITEMW = core::mem::zeroed(); { _ms_lvi.iSubItem = (($p2) as _); }; { _ms_lvi.cchTextMax = (($p4) as _); }; { _ms_lvi.pszText = (($p3) as _); }; SendMessageW((($p0) as _), (((0x1000 + 115)) as _), (($p1) as WPARAM), ((core::ptr::addr_of_mut!(_ms_lvi)) as LPARAM)); } }; } // gen:c6b75786c12b
#[macro_export] macro_rules! ListView_GetNextItem { ($p0:expr, $p1:expr, $p2:expr $(,)?) => { ((SendMessageW((($p0) as _), (((0x1000 + 12)) as _), (((($p1) as c_int)) as WPARAM), (((((((((((((($p2) as DWORD_PTR) & 0xffff)) as WORD)) as DWORD) | ((((((((0) as DWORD_PTR) & 0xffff)) as WORD)) as DWORD) << 16))) as LONG)) as DWORD)) as LPARAM))) as c_int) }; } // gen:b915293fb038
#[macro_export] macro_rules! ListView_GetSelectedCount { ($p0:expr $(,)?) => { ((SendMessageW((($p0) as _), (((0x1000 + 50)) as _), ((0) as _), ((0) as _))) as UINT) }; } // gen:f24d73f08f39
#[macro_export] macro_rules! ListView_GetSelectionMark { ($p0:expr $(,)?) => { ((SendMessageW((($p0) as _), (((0x1000 + 66)) as _), ((0) as _), ((0) as _))) as c_int) }; } // gen:d97c9e89ea31
#[macro_export] macro_rules! ListView_InsertColumn { ($p0:expr, $p1:expr, $p2:expr $(,)?) => { ((SendMessageW((($p0) as _), (((0x1000 + 97)) as _), (((($p1) as c_int)) as WPARAM), (($p2) as LPARAM))) as c_int) }; } // gen:2edecb7dc554
#[macro_export] macro_rules! ListView_InsertItem { ($p0:expr, $p1:expr $(,)?) => { ((SendMessageW((($p0) as _), (((0x1000 + 77)) as _), ((0) as _), (($p1) as LPARAM))) as c_int) }; } // gen:48f250667725
#[macro_export] macro_rules! ListView_SetColumn { ($p0:expr, $p1:expr, $p2:expr $(,)?) => { ((SendMessageW((($p0) as _), (((0x1000 + 96)) as _), (((($p1) as c_int)) as WPARAM), (($p2) as LPARAM))) as BOOL) }; } // gen:fff57d2b8421
#[macro_export] macro_rules! ListView_SetExtendedListViewStyle { ($p0:expr, $p1:expr $(,)?) => { ((SendMessageW((($p0) as _), (((0x1000 + 54)) as _), ((0) as _), (($p1) as _))) as DWORD) }; } // gen:6eb465746f12
#[macro_export] macro_rules! ListView_SetImageList { ($p0:expr, $p1:expr, $p2:expr $(,)?) => { ((SendMessageW((($p0) as _), (((0x1000 + 3)) as _), (($p2) as WPARAM), (($p1) as LPARAM))) as HIMAGELIST) }; } // gen:5e0bd3b75154
#[macro_export] macro_rules! ListView_SetItem { ($p0:expr, $p1:expr $(,)?) => { ((SendMessageW((($p0) as _), (((0x1000 + 76)) as _), ((0) as _), (($p1) as LPARAM))) as BOOL) }; } // gen:81670359fb29
#[macro_export] macro_rules! ListView_SetItemState { ($p0:expr, $p1:expr, $p2:expr, $p3:expr $(,)?) => { { let mut _ms_lvi: LVITEMW = core::mem::zeroed(); { _ms_lvi.stateMask = (($p3) as _); }; { _ms_lvi.state = (($p2) as _); }; SendMessageW((($p0) as _), (((0x1000 + 43)) as _), (($p1) as WPARAM), ((core::ptr::addr_of_mut!(_ms_lvi)) as LPARAM)); } }; } // gen:1b44f6ac3270
#[macro_export] macro_rules! MAKEINTRESOURCE { ($p0:expr $(,)?) => { ((((((((($p0) as DWORD_PTR) & 0xffff)) as WORD)) as ULONG_PTR)) as LPWSTR) }; } // gen:971027e46ae0
#[macro_export] macro_rules! MAKELPARAM { ($p0:expr, $p1:expr $(,)?) => { (((((((((((((($p0) as DWORD_PTR) & 0xffff)) as WORD)) as DWORD) | (((((((($p1) as DWORD_PTR) & 0xffff)) as WORD)) as DWORD) << 16))) as LONG)) as DWORD)) as LPARAM) }; } // gen:b08956c0c0dd
#[macro_export] macro_rules! PropSheet_AddPage { ($p0:expr, $p1:expr $(,)?) => { SendMessageW((($p0) as _), (((1024 + 103)) as _), ((0) as _), (($p1) as LPARAM)) }; } // gen:c627efc26ce5
#[macro_export] macro_rules! PropSheet_Changed { ($p0:expr, $p1:expr $(,)?) => { SendMessageW((($p0) as _), (((1024 + 104)) as _), (($p1) as WPARAM), ((0) as _)) }; } // gen:12c6f4d4b6b8
#[macro_export] macro_rules! PropSheet_RebootSystem { ($p0:expr $(,)?) => { SendMessageW((($p0) as _), (((1024 + 106)) as _), ((0) as _), ((0) as _)) }; } // gen:3282fdec6866
#[macro_export] macro_rules! PropSheet_RecalcPageSizes { ($p0:expr $(,)?) => { SendMessageW((($p0) as _), ((1160) as _), ((0) as _), ((0) as _)) }; } // gen:a51198882cb4
#[macro_export] macro_rules! PropSheet_RemovePage { ($p0:expr, $p1:expr, $p2:expr $(,)?) => { SendMessageW((($p0) as _), (((1024 + 102)) as _), (($p1) as _), (($p2) as LPARAM)) }; } // gen:b538c2f30516
#[macro_export] macro_rules! PropSheet_SetCurSelByID { ($p0:expr, $p1:expr $(,)?) => { SendMessageW((($p0) as _), ((1138) as _), ((0) as _), (($p1) as _)) }; } // gen:a35819f1a7bd
#[macro_export] macro_rules! PropSheet_SetTitle { ($p0:expr, $p1:expr, $p2:expr $(,)?) => { SendMessageW((($p0) as _), (((1024 + 120)) as _), (($p1) as _), (($p2) as LPARAM)) }; } // gen:5e6e4f06bcbc
#[macro_export] macro_rules! PropSheet_UnChanged { ($p0:expr, $p1:expr $(,)?) => { SendMessageW((($p0) as _), (((1024 + 109)) as _), (($p1) as WPARAM), ((0) as _)) }; } // gen:cabb2839b3f4
#[macro_export] macro_rules! TreeView_DeleteAllItems { ($p0:expr $(,)?) => { ((SendMessageW((($p0) as _), (((0x1100 + 1)) as _), ((0) as _), (((((-(0x10000 as c_int))) as ULONG_PTR)) as LPARAM))) as BOOL) }; } // gen:8aa91ab59f50
#[macro_export] macro_rules! TreeView_Expand { ($p0:expr, $p1:expr, $p2:expr $(,)?) => { ((SendMessageW((($p0) as _), (((0x1100 + 2)) as _), (($p2) as WPARAM), (($p1) as LPARAM))) as BOOL) }; } // gen:7702999bdfa0
#[macro_export] macro_rules! TreeView_GetChild { ($p0:expr, $p1:expr $(,)?) => { ((SendMessageW((($p0) as _), (((0x1100 + 10)) as _), ((0x4) as WPARAM), (($p1) as LPARAM))) as HTREEITEM) }; } // gen:60662373b2d2
#[macro_export] macro_rules! TreeView_GetItem { ($p0:expr, $p1:expr $(,)?) => { ((SendMessageW((($p0) as _), (((0x1100 + 62)) as _), ((0) as _), (($p1) as LPARAM))) as BOOL) }; } // gen:843a13b60b36
#[macro_export] macro_rules! TreeView_GetItemRect { ($p0:expr, $p1:expr, $p2:expr, $p3:expr $(,)?) => { { { (*(($p2) as *mut HTREEITEM)) = (($p1) as _); }; ((SendMessageW((($p0) as _), (((0x1100 + 4)) as _), (($p3) as WPARAM), (($p2) as LPARAM))) as BOOL) } }; } // gen:1ae9b28bdafa
#[macro_export] macro_rules! TreeView_GetNextSibling { ($p0:expr, $p1:expr $(,)?) => { ((SendMessageW((($p0) as _), (((0x1100 + 10)) as _), ((0x1) as WPARAM), (($p1) as LPARAM))) as HTREEITEM) }; } // gen:14e505b63bc3
#[macro_export] macro_rules! TreeView_GetRoot { ($p0:expr $(,)?) => { ((SendMessageW((($p0) as _), (((0x1100 + 10)) as _), ((0x0) as WPARAM), ((0) as LPARAM))) as HTREEITEM) }; } // gen:f06167ea18e6
#[macro_export] macro_rules! TreeView_GetSelection { ($p0:expr $(,)?) => { ((SendMessageW((($p0) as _), (((0x1100 + 10)) as _), ((0x9) as WPARAM), ((0) as LPARAM))) as HTREEITEM) }; } // gen:a02822de8d5d
#[macro_export] macro_rules! TreeView_HitTest { ($p0:expr, $p1:expr $(,)?) => { ((SendMessageW((($p0) as _), (((0x1100 + 17)) as _), ((0) as _), (($p1) as LPARAM))) as HTREEITEM) }; } // gen:436b7cd25d50
#[macro_export] macro_rules! TreeView_InsertItem { ($p0:expr, $p1:expr $(,)?) => { ((SendMessageW((($p0) as _), (((0x1100 + 50)) as _), ((0) as _), (($p1) as LPARAM))) as HTREEITEM) }; } // gen:f09989b8da59
#[macro_export] macro_rules! TreeView_SelectItem { ($p0:expr, $p1:expr $(,)?) => { ((SendMessageW((($p0) as _), (((0x1100 + 11)) as _), ((0x9) as WPARAM), (($p1) as LPARAM))) as BOOL) }; } // gen:c3869bda16d4
#[macro_export] macro_rules! TreeView_SetImageList { ($p0:expr, $p1:expr, $p2:expr $(,)?) => { ((SendMessageW((($p0) as _), (((0x1100 + 9)) as _), (($p2) as _), (($p1) as LPARAM))) as HIMAGELIST) }; } // gen:61839c5d536d
#[macro_export] macro_rules! TreeView_SortChildren { ($p0:expr, $p1:expr, $p2:expr $(,)?) => { ((SendMessageW((($p0) as _), (((0x1100 + 19)) as _), (($p2) as WPARAM), (($p1) as LPARAM))) as BOOL) }; } // gen:cead804fff72
#[macro_export] macro_rules! va_end { ($p0:expr $(,)?) => { __builtin_va_end((($p0) as _)) }; } // gen:70e72d575819
#[macro_export] macro_rules! va_start { ($p0:expr, $p1:expr $(,)?) => { __builtin_va_start((($p0) as _), (($p1) as _)) }; } // gen:ce7a1aa01504
pub const CW_USEDEFAULT: c_int = ((0x80000000u32) as c_int); // gen:5affe1df4577
pub const HKEY_LOCAL_MACHINE: HKEY = ((((((0x80000002u32) as LONG)) as LONG_PTR)) as HKEY); // gen:6463b26ca00d
pub const IDC_ARROW: LPWSTR = 0x7f00usize as LPWSTR; // gen:95dcdd88460c
pub const LOCALE_USER_DEFAULT: DWORD = ((((((((0x0) as USHORT)) as DWORD) << 16) | ((((((((((0x01) as USHORT)) as c_int) << 10) | ((((0x00) as USHORT)) as c_int))) as USHORT)) as DWORD))) as DWORD); // gen:2d64a44f0c5a
pub type LPPROPSHEETPAGE = LPPROPSHEETPAGEW; // gen:24f57e299212
pub type LPTOOLTIPTEXT = LPNMTTDISPINFOW; // gen:56b07330344c
pub type LVCOLUMN = LVCOLUMNW; // gen:ce3235c06a76
pub type LVITEM = LVITEMW; // gen:1cc8ee3b57d0
pub type LV_COLUMN = LVCOLUMNW; // gen:c1142bf2812a
pub type PROPSHEETHEADER = PROPSHEETHEADERW; // gen:3a01f5eac127
pub type PROPSHEETPAGE = PROPSHEETPAGEW; // gen:3ef1d2dd4058
pub type REFCLSID = *const CLSID; // gen:4a91e3a9efb2
pub type REFIID = *const IID; // gen:c79168ffaea6
pub const REGSTR_VAL_INFPATH: *const u16 = (&[0x0049, 0x006e, 0x0066, 0x0050, 0x0061, 0x0074, 0x0068, 0x0000u16]).as_ptr(); // L"InfPath" // gen:b8eb308f980f
pub const REGSTR_VAL_INFSECTION: *const u16 = (&[0x0049, 0x006e, 0x0066, 0x0053, 0x0065, 0x0063, 0x0074, 0x0069, 0x006f, 0x006e, 0x0000u16]).as_ptr(); // L"InfSection" // gen:bc53bc105cb9
pub const REGSTR_VAL_PROVIDER_NAME: *const u16 = (&[0x0050, 0x0072, 0x006f, 0x0076, 0x0069, 0x0064, 0x0065, 0x0072, 0x004e, 0x0061, 0x006d, 0x0065, 0x0000u16]).as_ptr(); // L"ProviderName" // gen:0700de714176
pub const RT_STRING: LPWSTR = 0x6usize as LPWSTR; // gen:4246a2db7b65
pub const SE_SHUTDOWN_NAME: *const u16 = (&[0x0053, 0x0065, 0x0053, 0x0068, 0x0075, 0x0074, 0x0064, 0x006f, 0x0077, 0x006e, 0x0050, 0x0072, 0x0069, 0x0076, 0x0069, 0x006c, 0x0065, 0x0067, 0x0065, 0x0000u16]).as_ptr(); // L"SeShutdownPrivilege" // gen:cc2ff7714c0b
pub const STATUSCLASSNAME: *const u16 = (&[0x006d, 0x0073, 0x0063, 0x0074, 0x006c, 0x0073, 0x005f, 0x0073, 0x0074, 0x0061, 0x0074, 0x0075, 0x0073, 0x0062, 0x0061, 0x0072, 0x0033, 0x0032, 0x0000u16]).as_ptr(); // L"msctls_statusbar32" // gen:a0eecd001d4f
pub const TOOLBARCLASSNAME: *const u16 = (&[0x0054, 0x006f, 0x006f, 0x006c, 0x0062, 0x0061, 0x0072, 0x0057, 0x0069, 0x006e, 0x0064, 0x006f, 0x0077, 0x0033, 0x0032, 0x0000u16]).as_ptr(); // L"ToolbarWindow32" // gen:6e02b3eb087e
pub type TV_INSERTSTRUCT = TVINSERTSTRUCTW; // gen:4f83a5ec6776
pub type TV_ITEM = TVITEMW; // gen:de5d3b553e67
pub type TV_ITEMW = TVITEMW; // gen:7d1fa9f91c8f
pub const WC_TREEVIEW: *const u16 = (&[0x0053, 0x0079, 0x0073, 0x0054, 0x0072, 0x0065, 0x0065, 0x0056, 0x0069, 0x0065, 0x0077, 0x0033, 0x0032, 0x0000u16]).as_ptr(); // L"SysTreeView32" // gen:cb58c2a66810
pub use crate::{INDEXTOOVERLAYMASK, ListView_DeleteAllItems, ListView_GetItem, ListView_GetItemCount, ListView_GetItemText, ListView_GetNextItem, ListView_GetSelectedCount, ListView_GetSelectionMark, ListView_InsertColumn, ListView_InsertItem, ListView_SetColumn, ListView_SetExtendedListViewStyle, ListView_SetImageList, ListView_SetItem, ListView_SetItemState, MAKEINTRESOURCE, MAKELPARAM, PropSheet_AddPage, PropSheet_Changed, PropSheet_RebootSystem, PropSheet_RecalcPageSizes, PropSheet_RemovePage, PropSheet_SetCurSelByID, PropSheet_SetTitle, PropSheet_UnChanged, TreeView_DeleteAllItems, TreeView_Expand, TreeView_GetChild, TreeView_GetItem, TreeView_GetItemRect, TreeView_GetNextSibling, TreeView_GetRoot, TreeView_GetSelection, TreeView_HitTest, TreeView_InsertItem, TreeView_SelectItem, TreeView_SetImageList, TreeView_SortChildren, va_end, va_start};
// ==== end SDK header macros ====

// ==== port variadic: C-variadic entry points, va_entry! thunks in the crate's src/va_entries.rs (generated -- `rustconv port integrate`) ====
extern "C" {
    pub fn LoadAndFormatString(hInstance: HINSTANCE, uID: UINT, lpTarget: *mut LPWSTR, ...) -> DWORD;
    pub fn LoadAndFormatStringsCat(hInstance: HINSTANCE, uID: *mut UINT, nIDs: UINT, lpTarget: *mut LPWSTR, ...) -> DWORD;
}
// ==== end port variadic ====

// Hand-ported (precomp.h): `#define DYNAMIC_FIELD_OFFSET(Type, Field)
// ((LONG)(LONG_PTR)&(((Type*) 0)->Field))`. hwpage passes `ClassDevInfo[uNumberOfGuids]`,
// an index PAST the declared `[1]` (the struct is allocated variable-length), which the
// translation spells as a third argument. The offset is the array member's plus index *
// element size -- the C's address arithmetic -- with the element size read off a raw
// pointer's TYPE (into a MaybeUninit, never projected through null, which is UB).
#[doc(hidden)]
pub const fn __dyn_field_elem_size<T, const N: usize>(_: *const [T; N]) -> usize {
    core::mem::size_of::<T>()
}
#[macro_export]
macro_rules! DYNAMIC_FIELD_OFFSET {
    ($t:ty, $f:ident $(,)?) => {
        (core::mem::offset_of!($t, $f) as LONG)
    };
    ($t:ty, $f:ident, $i:expr $(,)?) => {
        ((core::mem::offset_of!($t, $f)
            + ($i) as usize
                * {
                    let __u = core::mem::MaybeUninit::<$t>::uninit();
                    $crate::prelude::__dyn_field_elem_size(unsafe {
                        core::ptr::addr_of!((*__u.as_ptr()).$f)
                    })
                }) as LONG)
    };
}

// Hand-declared: msvcrt's `wcschr`. devmgr's .cpp TUs see C++'s const-overload pair, which
// c2rust extracts no prototype from, and the tree's copies disagree on the width of `c`.
// This is msvcrt's own definition (msvcrt-crt-rust: `wcschr(s: *const u16, c: u16)`).
unsafe extern "C" {
    pub fn wcschr(s: *const WCHAR, c: WCHAR) -> *mut WCHAR;
}
