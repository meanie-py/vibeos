//! uxtheme-rust prelude — the single import surface the translated modules use.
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
#[macro_export] macro_rules! UNIMPLEMENTED { ($($arg:tt)*) => {{}}; }
#[macro_export] macro_rules! UNIMPLEMENTED_ONCE { ($($arg:tt)*) => {{}}; }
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
pub const ABS_DOWNDISABLED: ARROWBTNSTATES = ARROWBTNSTATES_ABS_DOWNDISABLED; // island enum // gen:bdaeae8b372a
pub const ABS_DOWNHOT: ARROWBTNSTATES = ARROWBTNSTATES_ABS_DOWNHOT; // island enum // gen:215caafdfddd
pub const ABS_DOWNNORMAL: ARROWBTNSTATES = ARROWBTNSTATES_ABS_DOWNNORMAL; // island enum // gen:4c85d22d64d4
pub const ABS_DOWNPRESSED: ARROWBTNSTATES = ARROWBTNSTATES_ABS_DOWNPRESSED; // island enum // gen:072201b784f5
pub const ABS_LEFTDISABLED: ARROWBTNSTATES = ARROWBTNSTATES_ABS_LEFTDISABLED; // island enum // gen:c32d3dec48d7
pub const ABS_LEFTHOT: ARROWBTNSTATES = ARROWBTNSTATES_ABS_LEFTHOT; // island enum // gen:d61ed8cf25d7
pub const ABS_LEFTNORMAL: ARROWBTNSTATES = ARROWBTNSTATES_ABS_LEFTNORMAL; // island enum // gen:3b6393005b8d
pub const ABS_LEFTPRESSED: ARROWBTNSTATES = ARROWBTNSTATES_ABS_LEFTPRESSED; // island enum // gen:fc67ffaadce3
pub const ABS_RIGHTDISABLED: ARROWBTNSTATES = ARROWBTNSTATES_ABS_RIGHTDISABLED; // island enum // gen:d677ade90ee0
pub const ABS_RIGHTHOT: ARROWBTNSTATES = ARROWBTNSTATES_ABS_RIGHTHOT; // island enum // gen:feed031c1ff2
pub const ABS_RIGHTNORMAL: ARROWBTNSTATES = ARROWBTNSTATES_ABS_RIGHTNORMAL; // island enum // gen:984b3924fd78
pub const ABS_RIGHTPRESSED: ARROWBTNSTATES = ARROWBTNSTATES_ABS_RIGHTPRESSED; // island enum // gen:e8553dc0f189
pub const ABS_UPDISABLED: ARROWBTNSTATES = ARROWBTNSTATES_ABS_UPDISABLED; // island enum // gen:d94c10a85cab
pub const ABS_UPHOT: ARROWBTNSTATES = ARROWBTNSTATES_ABS_UPHOT; // island enum // gen:7b2612dd4c10
pub const ABS_UPNORMAL: ARROWBTNSTATES = ARROWBTNSTATES_ABS_UPNORMAL; // island enum // gen:c4ab31ac225f
pub const ABS_UPPRESSED: ARROWBTNSTATES = ARROWBTNSTATES_ABS_UPPRESSED; // island enum // gen:10a2b73a8696
pub const BPBF_COMPATIBLEBITMAP: _BP_BUFFERFORMAT = _BP_BUFFERFORMAT_BPBF_COMPATIBLEBITMAP; // island enum // gen:f76641bb6a83
pub const BPBF_DIB: _BP_BUFFERFORMAT = _BP_BUFFERFORMAT_BPBF_DIB; // island enum // gen:298ada0e24ea
pub const BPBF_TOPDOWNDIB: _BP_BUFFERFORMAT = _BP_BUFFERFORMAT_BPBF_TOPDOWNDIB; // island enum // gen:9a0933e61994
pub const BPBF_TOPDOWNMONODIB: _BP_BUFFERFORMAT = _BP_BUFFERFORMAT_BPBF_TOPDOWNMONODIB; // island enum // gen:12b3a023bf51
pub const BP_CHECKBOX: BUTTONPARTS = BUTTONPARTS_BP_CHECKBOX; // island enum // gen:14c72be0fdef
pub const BP_GROUPBOX: BUTTONPARTS = BUTTONPARTS_BP_GROUPBOX; // island enum // gen:2cfe93e341d3
pub const BP_PUSHBUTTON: BUTTONPARTS = BUTTONPARTS_BP_PUSHBUTTON; // island enum // gen:9ee440fd1797
pub const BP_RADIOBUTTON: BUTTONPARTS = BUTTONPARTS_BP_RADIOBUTTON; // island enum // gen:46ef4fca813b
pub const BP_USERBUTTON: BUTTONPARTS = BUTTONPARTS_BP_USERBUTTON; // island enum // gen:41d191c911d7
pub const BSS_FLAT: BORDERSTATES = BORDERSTATES_BSS_FLAT; // island enum // gen:004bb0c3bb5b
pub const BSS_RAISED: BORDERSTATES = BORDERSTATES_BSS_RAISED; // island enum // gen:9d6512afbbc6
pub const BSS_SUNKEN: BORDERSTATES = BORDERSTATES_BSS_SUNKEN; // island enum // gen:d15bd15b4bc2
pub const BT_BORDERFILL: BGTYPE = BGTYPE_BT_BORDERFILL; // island enum // gen:3ea207a8310a
pub const BT_ELLIPSE: BORDERTYPE = BORDERTYPE_BT_ELLIPSE; // island enum // gen:4773bf2c3784
pub const BT_IMAGEFILE: BGTYPE = BGTYPE_BT_IMAGEFILE; // island enum // gen:0356a03c522f
pub const BT_NONE: BGTYPE = BGTYPE_BT_NONE; // island enum // gen:83b505e8ddfe
pub const BT_RECT: BORDERTYPE = BORDERTYPE_BT_RECT; // island enum // gen:543ee2d2eb0a
pub const BT_ROUNDRECT: BORDERTYPE = BORDERTYPE_BT_ROUNDRECT; // island enum // gen:ab61815100c9
pub const BUTTON_DISABLED: THEME_BUTTON_STATES = THEME_BUTTON_STATES_BUTTON_DISABLED; // island enum // gen:74dc5937908b
pub const BUTTON_HOT: THEME_BUTTON_STATES = THEME_BUTTON_STATES_BUTTON_HOT; // island enum // gen:8a745310fe9b
pub const BUTTON_INACTIVE: THEME_BUTTON_STATES = THEME_BUTTON_STATES_BUTTON_INACTIVE; // island enum // gen:a461774b7b4d
pub const BUTTON_INACTIVE_DISABLED: THEME_BUTTON_STATES = THEME_BUTTON_STATES_BUTTON_INACTIVE_DISABLED; // island enum // gen:cc2eca445cd6
pub const BUTTON_INACTIVE_HOT: THEME_BUTTON_STATES = THEME_BUTTON_STATES_BUTTON_INACTIVE_HOT; // island enum // gen:64e21a285e2d
pub const BUTTON_INACTIVE_PRESSED: THEME_BUTTON_STATES = THEME_BUTTON_STATES_BUTTON_INACTIVE_PRESSED; // island enum // gen:cddb21c064a6
pub const BUTTON_NORMAL: THEME_BUTTON_STATES = THEME_BUTTON_STATES_BUTTON_NORMAL; // island enum // gen:2b43f5c3a065
pub const BUTTON_PRESSED: THEME_BUTTON_STATES = THEME_BUTTON_STATES_BUTTON_PRESSED; // island enum // gen:8aade84ebd8f
pub const CA_CENTER: CONTENTALIGNMENT = CONTENTALIGNMENT_CA_CENTER; // island enum // gen:f868430a0df8
pub const CA_LEFT: CONTENTALIGNMENT = CONTENTALIGNMENT_CA_LEFT; // island enum // gen:7b1629980b77
pub const CA_RIGHT: CONTENTALIGNMENT = CONTENTALIGNMENT_CA_RIGHT; // island enum // gen:3c27e690be46
pub const CBS_CHECKEDDISABLED: CHECKBOXSTATES = CHECKBOXSTATES_CBS_CHECKEDDISABLED; // island enum // gen:ce63f17416ca
pub const CBS_CHECKEDHOT: CHECKBOXSTATES = CHECKBOXSTATES_CBS_CHECKEDHOT; // island enum // gen:b20939c9e7da
pub const CBS_CHECKEDNORMAL: CHECKBOXSTATES = CHECKBOXSTATES_CBS_CHECKEDNORMAL; // island enum // gen:141c9b562ba6
pub const CBS_CHECKEDPRESSED: CHECKBOXSTATES = CHECKBOXSTATES_CBS_CHECKEDPRESSED; // island enum // gen:df9444b21a7a
pub const CBS_DISABLED: CLOSEBUTTONSTATES = CLOSEBUTTONSTATES_CBS_DISABLED; // island enum // gen:0cd3303358c4
pub const CBS_HOT: CLOSEBUTTONSTATES = CLOSEBUTTONSTATES_CBS_HOT; // island enum // gen:6cab70289089
pub const CBS_MIXEDDISABLED: CHECKBOXSTATES = CHECKBOXSTATES_CBS_MIXEDDISABLED; // island enum // gen:8e02fc6ccafc
pub const CBS_MIXEDHOT: CHECKBOXSTATES = CHECKBOXSTATES_CBS_MIXEDHOT; // island enum // gen:2a11c3c7271e
pub const CBS_MIXEDNORMAL: CHECKBOXSTATES = CHECKBOXSTATES_CBS_MIXEDNORMAL; // island enum // gen:de31c93de170
pub const CBS_MIXEDPRESSED: CHECKBOXSTATES = CHECKBOXSTATES_CBS_MIXEDPRESSED; // island enum // gen:8d9eb0bb746b
pub const CBS_NORMAL: CLOSEBUTTONSTATES = CLOSEBUTTONSTATES_CBS_NORMAL; // island enum // gen:1327efc9ef60
pub const CBS_PUSHED: CLOSEBUTTONSTATES = CLOSEBUTTONSTATES_CBS_PUSHED; // island enum // gen:af4b14e794bf
pub const CBS_UNCHECKEDDISABLED: CHECKBOXSTATES = CHECKBOXSTATES_CBS_UNCHECKEDDISABLED; // island enum // gen:aea9c6b36d90
pub const CBS_UNCHECKEDHOT: CHECKBOXSTATES = CHECKBOXSTATES_CBS_UNCHECKEDHOT; // island enum // gen:79b9b1996d8f
pub const CBS_UNCHECKEDNORMAL: CHECKBOXSTATES = CHECKBOXSTATES_CBS_UNCHECKEDNORMAL; // island enum // gen:279a6698bd74
pub const CBS_UNCHECKEDPRESSED: CHECKBOXSTATES = CHECKBOXSTATES_CBS_UNCHECKEDPRESSED; // island enum // gen:1b9249bef655
pub const CBXS_DISABLED: COMBOBOXSTATES = COMBOBOXSTATES_CBXS_DISABLED; // island enum // gen:dda591fc2760
pub const CBXS_HOT: COMBOBOXSTATES = COMBOBOXSTATES_CBXS_HOT; // island enum // gen:5433fd1c416d
pub const CBXS_NORMAL: COMBOBOXSTATES = COMBOBOXSTATES_CBXS_NORMAL; // island enum // gen:df9d7a4e9f2c
pub const CBXS_PRESSED: COMBOBOXSTATES = COMBOBOXSTATES_CBXS_PRESSED; // island enum // gen:10150f734977
pub const CHEVS_HOT: CHEVRONSTATES = CHEVRONSTATES_CHEVS_HOT; // island enum // gen:e5edd065e042
pub const CHEVS_NORMAL: CHEVRONSTATES = CHEVRONSTATES_CHEVS_NORMAL; // island enum // gen:8726386cdccd
pub const CHEVS_PRESSED: CHEVRONSTATES = CHEVRONSTATES_CHEVS_PRESSED; // island enum // gen:4a34695b032b
pub const CLOSEBUTTON: CAPTIONBUTTON = CAPTIONBUTTON_CLOSEBUTTON; // island enum // gen:fb24f257a8bb
pub const CLP_TIME: CLOCKPARTS = CLOCKPARTS_CLP_TIME; // island enum // gen:f7d1977b7c39
pub const CLS_NORMAL: CLOCKSTATES = CLOCKSTATES_CLS_NORMAL; // island enum // gen:bb8d07037468
pub const CP_DROPDOWNBUTTON: COMBOBOXPARTS = COMBOBOXPARTS_CP_DROPDOWNBUTTON; // island enum // gen:842af8d6501e
pub const CS_ACTIVE: CAPTIONSTATES = CAPTIONSTATES_CS_ACTIVE; // island enum // gen:a28a9d898f77
pub const CS_DISABLED: CAPTIONSTATES = CAPTIONSTATES_CS_DISABLED; // island enum // gen:c5df448e09ca
pub const CS_INACTIVE: CAPTIONSTATES = CAPTIONSTATES_CS_INACTIVE; // island enum // gen:633b3f69bf5b
pub const DNHZS_DISABLED: DOWNHORZSTATES = DOWNHORZSTATES_DNHZS_DISABLED; // island enum // gen:e826d5bebb56
pub const DNHZS_HOT: DOWNHORZSTATES = DOWNHORZSTATES_DNHZS_HOT; // island enum // gen:c019e1c111af
pub const DNHZS_NORMAL: DOWNHORZSTATES = DOWNHORZSTATES_DNHZS_NORMAL; // island enum // gen:0c3aebbf76bb
pub const DNHZS_PRESSED: DOWNHORZSTATES = DOWNHORZSTATES_DNHZS_PRESSED; // island enum // gen:825e35c23657
pub const DNS_DISABLED: DOWNSTATES = DOWNSTATES_DNS_DISABLED; // island enum // gen:e1787f652298
pub const DNS_HOT: DOWNSTATES = DOWNSTATES_DNS_HOT; // island enum // gen:96d7642a82eb
pub const DNS_NORMAL: DOWNSTATES = DOWNSTATES_DNS_NORMAL; // island enum // gen:0805d0984c55
pub const DNS_PRESSED: DOWNSTATES = DOWNSTATES_DNS_PRESSED; // island enum // gen:6015ee88fc85
pub const EBHC_HOT: HEADERCLOSESTATES = HEADERCLOSESTATES_EBHC_HOT; // island enum // gen:81bc9c7fd75c
pub const EBHC_NORMAL: HEADERCLOSESTATES = HEADERCLOSESTATES_EBHC_NORMAL; // island enum // gen:20cb8e12b34d
pub const EBHC_PRESSED: HEADERCLOSESTATES = HEADERCLOSESTATES_EBHC_PRESSED; // island enum // gen:d540565cb8b7
pub const EBHP_HOT: HEADERPINSTATES = HEADERPINSTATES_EBHP_HOT; // island enum // gen:bd1863db5f79
pub const EBHP_NORMAL: HEADERPINSTATES = HEADERPINSTATES_EBHP_NORMAL; // island enum // gen:4325cbf14dfa
pub const EBHP_PRESSED: HEADERPINSTATES = HEADERPINSTATES_EBHP_PRESSED; // island enum // gen:23fb66e72ae5
pub const EBHP_SELECTEDHOT: HEADERPINSTATES = HEADERPINSTATES_EBHP_SELECTEDHOT; // island enum // gen:d32e80ea4a31
pub const EBHP_SELECTEDNORMAL: HEADERPINSTATES = HEADERPINSTATES_EBHP_SELECTEDNORMAL; // island enum // gen:7b766434b9d9
pub const EBHP_SELECTEDPRESSED: HEADERPINSTATES = HEADERPINSTATES_EBHP_SELECTEDPRESSED; // island enum // gen:eba93a760632
pub const EBM_HOT: IEBARMENUSTATES = IEBARMENUSTATES_EBM_HOT; // island enum // gen:eddfbe65ccd1
pub const EBM_NORMAL: IEBARMENUSTATES = IEBARMENUSTATES_EBM_NORMAL; // island enum // gen:6520f38b0842
pub const EBM_PRESSED: IEBARMENUSTATES = IEBARMENUSTATES_EBM_PRESSED; // island enum // gen:a95e2bf329cf
pub const EBNGC_HOT: NORMALGROUPCOLLAPSESTATES = NORMALGROUPCOLLAPSESTATES_EBNGC_HOT; // island enum // gen:d6124b3458df
pub const EBNGC_NORMAL: NORMALGROUPCOLLAPSESTATES = NORMALGROUPCOLLAPSESTATES_EBNGC_NORMAL; // island enum // gen:45a7ff71c2be
pub const EBNGC_PRESSED: NORMALGROUPCOLLAPSESTATES = NORMALGROUPCOLLAPSESTATES_EBNGC_PRESSED; // island enum // gen:aded337c2d4c
pub const EBNGE_HOT: NORMALGROUPEXPANDSTATES = NORMALGROUPEXPANDSTATES_EBNGE_HOT; // island enum // gen:30b44f595839
pub const EBNGE_NORMAL: NORMALGROUPEXPANDSTATES = NORMALGROUPEXPANDSTATES_EBNGE_NORMAL; // island enum // gen:6ad8d03cdbff
pub const EBNGE_PRESSED: NORMALGROUPEXPANDSTATES = NORMALGROUPEXPANDSTATES_EBNGE_PRESSED; // island enum // gen:bca04cd4e6ae
pub const EBP_HEADERBACKGROUND: EXPLORERBARPARTS = EXPLORERBARPARTS_EBP_HEADERBACKGROUND; // island enum // gen:02e09cb8eed7
pub const EBP_HEADERCLOSE: EXPLORERBARPARTS = EXPLORERBARPARTS_EBP_HEADERCLOSE; // island enum // gen:06b592fac26b
pub const EBP_HEADERPIN: EXPLORERBARPARTS = EXPLORERBARPARTS_EBP_HEADERPIN; // island enum // gen:346c02e64551
pub const EBP_IEBARMENU: EXPLORERBARPARTS = EXPLORERBARPARTS_EBP_IEBARMENU; // island enum // gen:5eeb0edc7963
pub const EBP_NORMALGROUPBACKGROUND: EXPLORERBARPARTS = EXPLORERBARPARTS_EBP_NORMALGROUPBACKGROUND; // island enum // gen:c59f63f83753
pub const EBP_NORMALGROUPCOLLAPSE: EXPLORERBARPARTS = EXPLORERBARPARTS_EBP_NORMALGROUPCOLLAPSE; // island enum // gen:bc8853552166
pub const EBP_NORMALGROUPEXPAND: EXPLORERBARPARTS = EXPLORERBARPARTS_EBP_NORMALGROUPEXPAND; // island enum // gen:cfd28a5c318b
pub const EBP_NORMALGROUPHEAD: EXPLORERBARPARTS = EXPLORERBARPARTS_EBP_NORMALGROUPHEAD; // island enum // gen:b7f811392b91
pub const EBP_SPECIALGROUPBACKGROUND: EXPLORERBARPARTS = EXPLORERBARPARTS_EBP_SPECIALGROUPBACKGROUND; // island enum // gen:fcf77113b016
pub const EBP_SPECIALGROUPCOLLAPSE: EXPLORERBARPARTS = EXPLORERBARPARTS_EBP_SPECIALGROUPCOLLAPSE; // island enum // gen:fe03996b83cb
pub const EBP_SPECIALGROUPEXPAND: EXPLORERBARPARTS = EXPLORERBARPARTS_EBP_SPECIALGROUPEXPAND; // island enum // gen:34d0710eb7db
pub const EBP_SPECIALGROUPHEAD: EXPLORERBARPARTS = EXPLORERBARPARTS_EBP_SPECIALGROUPHEAD; // island enum // gen:737e04aec35f
pub const EBSGC_HOT: SPECIALGROUPCOLLAPSESTATES = SPECIALGROUPCOLLAPSESTATES_EBSGC_HOT; // island enum // gen:e3917ed61bfe
pub const EBSGC_NORMAL: SPECIALGROUPCOLLAPSESTATES = SPECIALGROUPCOLLAPSESTATES_EBSGC_NORMAL; // island enum // gen:e0cc9c8604c7
pub const EBSGC_PRESSED: SPECIALGROUPCOLLAPSESTATES = SPECIALGROUPCOLLAPSESTATES_EBSGC_PRESSED; // island enum // gen:da09d1dbd2fc
pub const EBSGE_HOT: SPECIALGROUPEXPANDSTATES = SPECIALGROUPEXPANDSTATES_EBSGE_HOT; // island enum // gen:36497b741062
pub const EBSGE_NORMAL: SPECIALGROUPEXPANDSTATES = SPECIALGROUPEXPANDSTATES_EBSGE_NORMAL; // island enum // gen:f80780fff288
pub const EBSGE_PRESSED: SPECIALGROUPEXPANDSTATES = SPECIALGROUPEXPANDSTATES_EBSGE_PRESSED; // island enum // gen:7d23d4522147
pub const EP_CARET: EDITPARTS = EDITPARTS_EP_CARET; // island enum // gen:5f240dc49c62
pub const EP_EDITTEXT: EDITPARTS = EDITPARTS_EP_EDITTEXT; // island enum // gen:1846687c6e1c
pub const ETS_ASSIST: EDITTEXTSTATES = EDITTEXTSTATES_ETS_ASSIST; // island enum // gen:c0876dba6f9a
pub const ETS_DISABLED: EDITTEXTSTATES = EDITTEXTSTATES_ETS_DISABLED; // island enum // gen:916d09994f92
pub const ETS_FOCUSED: EDITTEXTSTATES = EDITTEXTSTATES_ETS_FOCUSED; // island enum // gen:0a8849c59a9d
pub const ETS_HOT: EDITTEXTSTATES = EDITTEXTSTATES_ETS_HOT; // island enum // gen:edee514dad6f
pub const ETS_NORMAL: EDITTEXTSTATES = EDITTEXTSTATES_ETS_NORMAL; // island enum // gen:d19df6766d5c
pub const ETS_READONLY: EDITTEXTSTATES = EDITTEXTSTATES_ETS_READONLY; // island enum // gen:44728e81b3dc
pub const ETS_SELECTED: EDITTEXTSTATES = EDITTEXTSTATES_ETS_SELECTED; // island enum // gen:09d818f018bf
pub const FS_ACTIVE: FRAMESTATES = FRAMESTATES_FS_ACTIVE; // island enum // gen:78a89f77107f
pub const FS_INACTIVE: FRAMESTATES = FRAMESTATES_FS_INACTIVE; // island enum // gen:8e097ead149f
pub const FT_HORZGRADIENT: FILLTYPE = FILLTYPE_FT_HORZGRADIENT; // island enum // gen:79488bb818b9
pub const FT_RADIALGRADIENT: FILLTYPE = FILLTYPE_FT_RADIALGRADIENT; // island enum // gen:3f52682a6f5d
pub const FT_SOLID: FILLTYPE = FILLTYPE_FT_SOLID; // island enum // gen:bcef95f18175
pub const FT_TILEIMAGE: FILLTYPE = FILLTYPE_FT_TILEIMAGE; // island enum // gen:5d1a9be542df
pub const FT_VERTGRADIENT: FILLTYPE = FILLTYPE_FT_VERTGRADIENT; // island enum // gen:cafe27d5345e
pub const GBS_DISABLED: GROUPBOXSTATES = GROUPBOXSTATES_GBS_DISABLED; // island enum // gen:60d5339d28c5
pub const GBS_NORMAL: GROUPBOXSTATES = GROUPBOXSTATES_GBS_NORMAL; // island enum // gen:76654bb76c47
pub const GFST_DPI: GLYPHFONTSIZINGTYPE = GLYPHFONTSIZINGTYPE_GFST_DPI; // island enum // gen:ab7e84a19176
pub const GFST_NONE: GLYPHFONTSIZINGTYPE = GLYPHFONTSIZINGTYPE_GFST_NONE; // island enum // gen:c0bb1389995a
pub const GFST_SIZE: GLYPHFONTSIZINGTYPE = GLYPHFONTSIZINGTYPE_GFST_SIZE; // island enum // gen:30700b927702
pub const GLPS_CLOSED: GLYPHSTATES = GLYPHSTATES_GLPS_CLOSED; // island enum // gen:636e9bc7b5a9
pub const GLPS_OPENED: GLYPHSTATES = GLYPHSTATES_GLPS_OPENED; // island enum // gen:70e68ce94071
pub const GP_BORDER: GLOBALSPARTS = GLOBALSPARTS_GP_BORDER; // island enum // gen:f7611470d209
pub const GP_LINEHORZ: GLOBALSPARTS = GLOBALSPARTS_GP_LINEHORZ; // island enum // gen:3be18ce48f3b
pub const GP_LINEVERT: GLOBALSPARTS = GLOBALSPARTS_GP_LINEVERT; // island enum // gen:1d6f19595b9d
pub const GT_FONTGLYPH: GLYPHTYPE = GLYPHTYPE_GT_FONTGLYPH; // island enum // gen:6c3eeada5a06
pub const GT_IMAGEGLYPH: GLYPHTYPE = GLYPHTYPE_GT_IMAGEGLYPH; // island enum // gen:650a501bf57f
pub const GT_NONE: GLYPHTYPE = GLYPHTYPE_GT_NONE; // island enum // gen:9fe5c9e750e4
pub const HA_CENTER: HALIGN = HALIGN_HA_CENTER; // island enum // gen:3640159c8f29
pub const HA_LEFT: HALIGN = HALIGN_HA_LEFT; // island enum // gen:141880cce7f8
pub const HA_RIGHT: HALIGN = HALIGN_HA_RIGHT; // island enum // gen:0ccddada35cd
pub const HBS_DISABLED: HELPBUTTONSTATES = HELPBUTTONSTATES_HBS_DISABLED; // island enum // gen:49e41407cadf
pub const HBS_HOT: HELPBUTTONSTATES = HELPBUTTONSTATES_HBS_HOT; // island enum // gen:007ec28c255b
pub const HBS_NORMAL: HELPBUTTONSTATES = HELPBUTTONSTATES_HBS_NORMAL; // island enum // gen:3729489800dd
pub const HBS_PUSHED: HELPBUTTONSTATES = HELPBUTTONSTATES_HBS_PUSHED; // island enum // gen:9ad4260e538f
pub const HELPBUTTON: CAPTIONBUTTON = CAPTIONBUTTON_HELPBUTTON; // island enum // gen:585cd70ca917
pub const HILS_HOT: HEADERITEMLEFTSTATES = HEADERITEMLEFTSTATES_HILS_HOT; // island enum // gen:63c0c1cfb499
pub const HILS_NORMAL: HEADERITEMLEFTSTATES = HEADERITEMLEFTSTATES_HILS_NORMAL; // island enum // gen:3689d994a9e1
pub const HILS_PRESSED: HEADERITEMLEFTSTATES = HEADERITEMLEFTSTATES_HILS_PRESSED; // island enum // gen:df07f4dac6a6
pub const HIRS_HOT: HEADERITEMRIGHTSTATES = HEADERITEMRIGHTSTATES_HIRS_HOT; // island enum // gen:769ce47e3235
pub const HIRS_NORMAL: HEADERITEMRIGHTSTATES = HEADERITEMRIGHTSTATES_HIRS_NORMAL; // island enum // gen:253a491509ca
pub const HIRS_PRESSED: HEADERITEMRIGHTSTATES = HEADERITEMRIGHTSTATES_HIRS_PRESSED; // island enum // gen:9de90fab60c2
pub const HIS_HOT: HEADERITEMSTATES = HEADERITEMSTATES_HIS_HOT; // island enum // gen:a9697971d81f
pub const HIS_NORMAL: HEADERITEMSTATES = HEADERITEMSTATES_HIS_NORMAL; // island enum // gen:ea4949627fee
pub const HIS_PRESSED: HEADERITEMSTATES = HEADERITEMSTATES_HIS_PRESSED; // island enum // gen:8694f8da14e0
pub const HP_HEADERITEM: HEADERPARTS = HEADERPARTS_HP_HEADERITEM; // island enum // gen:5dc1e8a4f7ee
pub const HP_HEADERITEMLEFT: HEADERPARTS = HEADERPARTS_HP_HEADERITEMLEFT; // island enum // gen:7ddec9910ad9
pub const HP_HEADERITEMRIGHT: HEADERPARTS = HEADERPARTS_HP_HEADERITEMRIGHT; // island enum // gen:848b8fea0f9a
pub const HP_HEADERSORTARROW: HEADERPARTS = HEADERPARTS_HP_HEADERSORTARROW; // island enum // gen:6dfbb6860734
pub const HSAS_SORTEDDOWN: HEADERSORTARROWSTATES = HEADERSORTARROWSTATES_HSAS_SORTEDDOWN; // island enum // gen:032c6021a968
pub const HSAS_SORTEDUP: HEADERSORTARROWSTATES = HEADERSORTARROWSTATES_HSAS_SORTEDUP; // island enum // gen:1f7453142718
pub const HSS_DISABLED: HORZSCROLLSTATES = HORZSCROLLSTATES_HSS_DISABLED; // island enum // gen:1df30ea23971
pub const HSS_HOT: HORZSCROLLSTATES = HORZSCROLLSTATES_HSS_HOT; // island enum // gen:95f4e79adae7
pub const HSS_NORMAL: HORZSCROLLSTATES = HORZSCROLLSTATES_HSS_NORMAL; // island enum // gen:329d2588d569
pub const HSS_PUSHED: HORZSCROLLSTATES = HORZSCROLLSTATES_HSS_PUSHED; // island enum // gen:be1d89de1392
pub const HTS_DISABLED: HORZTHUMBSTATES = HORZTHUMBSTATES_HTS_DISABLED; // island enum // gen:a7d0de60e7a7
pub const HTS_HOT: HORZTHUMBSTATES = HORZTHUMBSTATES_HTS_HOT; // island enum // gen:f7af1ba114f7
pub const HTS_NORMAL: HORZTHUMBSTATES = HORZTHUMBSTATES_HTS_NORMAL; // island enum // gen:cdc1c680e934
pub const HTS_PUSHED: HORZTHUMBSTATES = HORZTHUMBSTATES_HTS_PUSHED; // island enum // gen:c4c931b9a910
pub const ICE_ALPHA: ICONEFFECT = ICONEFFECT_ICE_ALPHA; // island enum // gen:b3b21cd7fa40
pub const ICE_GLOW: ICONEFFECT = ICONEFFECT_ICE_GLOW; // island enum // gen:50feeeed5fd7
pub const ICE_NONE: ICONEFFECT = ICONEFFECT_ICE_NONE; // island enum // gen:2b890bea5ad9
pub const ICE_PULSE: ICONEFFECT = ICONEFFECT_ICE_PULSE; // island enum // gen:1e5177cb032d
pub const ICE_SHADOW: ICONEFFECT = ICONEFFECT_ICE_SHADOW; // island enum // gen:23e3acf4fa97
pub const IL_HORIZONTAL: IMAGELAYOUT = IMAGELAYOUT_IL_HORIZONTAL; // island enum // gen:5b5a5aac1ca9
pub const IL_VERTICAL: IMAGELAYOUT = IMAGELAYOUT_IL_VERTICAL; // island enum // gen:83e90970ce93
pub const IST_DPI: IMAGESELECTTYPE = IMAGESELECTTYPE_IST_DPI; // island enum // gen:bf02a1f8e920
pub const IST_NONE: IMAGESELECTTYPE = IMAGESELECTTYPE_IST_NONE; // island enum // gen:e14bac06e6cf
pub const IST_SIZE: IMAGESELECTTYPE = IMAGESELECTTYPE_IST_SIZE; // island enum // gen:1dbc971fbd85
pub const LHS_FLAT: LINEHORZSTATES = LINEHORZSTATES_LHS_FLAT; // island enum // gen:28a8f4596197
pub const LHS_RAISED: LINEHORZSTATES = LINEHORZSTATES_LHS_RAISED; // island enum // gen:52338048cf38
pub const LHS_SUNKEN: LINEHORZSTATES = LINEHORZSTATES_LHS_SUNKEN; // island enum // gen:9fd74a78cb30
pub const LIS_DISABLED: LISTITEMSTATES = LISTITEMSTATES_LIS_DISABLED; // island enum // gen:a1027ad025e6
pub const LIS_HOT: LISTITEMSTATES = LISTITEMSTATES_LIS_HOT; // island enum // gen:5eb39567d7ec
pub const LIS_NORMAL: LISTITEMSTATES = LISTITEMSTATES_LIS_NORMAL; // island enum // gen:b3b79da1ce3e
pub const LIS_SELECTED: LISTITEMSTATES = LISTITEMSTATES_LIS_SELECTED; // island enum // gen:8957da1db63a
pub const LIS_SELECTEDNOTFOCUS: LISTITEMSTATES = LISTITEMSTATES_LIS_SELECTEDNOTFOCUS; // island enum // gen:88a0cda8d4c6
pub const LVP_EMPTYTEXT: LISTVIEWPARTS = LISTVIEWPARTS_LVP_EMPTYTEXT; // island enum // gen:fc844c2ccad9
pub const LVP_LISTDETAIL: LISTVIEWPARTS = LISTVIEWPARTS_LVP_LISTDETAIL; // island enum // gen:6b78fcd18ad0
pub const LVP_LISTGROUP: LISTVIEWPARTS = LISTVIEWPARTS_LVP_LISTGROUP; // island enum // gen:aa0bf50d3cc2
pub const LVP_LISTITEM: LISTVIEWPARTS = LISTVIEWPARTS_LVP_LISTITEM; // island enum // gen:67486cc673c8
pub const LVP_LISTSORTEDDETAIL: LISTVIEWPARTS = LISTVIEWPARTS_LVP_LISTSORTEDDETAIL; // island enum // gen:13f87da630c0
pub const LVS_FLAT: LINEVERTSTATES = LINEVERTSTATES_LVS_FLAT; // island enum // gen:bdc2327a730a
pub const LVS_RAISED: LINEVERTSTATES = LINEVERTSTATES_LVS_RAISED; // island enum // gen:d7db975fd517
pub const LVS_SUNKEN: LINEVERTSTATES = LINEVERTSTATES_LVS_SUNKEN; // island enum // gen:8cca538ed769
pub const MAXBS_DISABLED: MAXBUTTONSTATES = MAXBUTTONSTATES_MAXBS_DISABLED; // island enum // gen:61dfa5ddd861
pub const MAXBS_HOT: MAXBUTTONSTATES = MAXBUTTONSTATES_MAXBS_HOT; // island enum // gen:6376913149a5
pub const MAXBS_NORMAL: MAXBUTTONSTATES = MAXBUTTONSTATES_MAXBS_NORMAL; // island enum // gen:8fb386de16bf
pub const MAXBS_PUSHED: MAXBUTTONSTATES = MAXBUTTONSTATES_MAXBS_PUSHED; // island enum // gen:f0b76178b638
pub const MAXBUTTON: CAPTIONBUTTON = CAPTIONBUTTON_MAXBUTTON; // island enum // gen:055e1c3b57f3
pub const MDP_NEWAPPBUTTON: MENUBANDPARTS = MENUBANDPARTS_MDP_NEWAPPBUTTON; // island enum // gen:f7c8693415db
pub const MDP_SEPERATOR: MENUBANDPARTS = MENUBANDPARTS_MDP_SEPERATOR; // island enum // gen:cd0bf479f295
pub const MDS_CHECKED: MENUBANDSTATES = MENUBANDSTATES_MDS_CHECKED; // island enum // gen:d39491137d14
pub const MDS_DISABLED: MENUBANDSTATES = MENUBANDSTATES_MDS_DISABLED; // island enum // gen:a01ec1413eb4
pub const MDS_HOT: MENUBANDSTATES = MENUBANDSTATES_MDS_HOT; // island enum // gen:77ff547ed4a9
pub const MDS_HOTCHECKED: MENUBANDSTATES = MENUBANDSTATES_MDS_HOTCHECKED; // island enum // gen:af5ee137b9b7
pub const MDS_NORMAL: MENUBANDSTATES = MENUBANDSTATES_MDS_NORMAL; // island enum // gen:492527feeb78
pub const MDS_PRESSED: MENUBANDSTATES = MENUBANDSTATES_MDS_PRESSED; // island enum // gen:aac73c27d5ef
pub const MINBS_DISABLED: MINBUTTONSTATES = MINBUTTONSTATES_MINBS_DISABLED; // island enum // gen:bfee4b4cc7af
pub const MINBS_HOT: MINBUTTONSTATES = MINBUTTONSTATES_MINBS_HOT; // island enum // gen:e1ea9dce6bf1
pub const MINBS_NORMAL: MINBUTTONSTATES = MINBUTTONSTATES_MINBS_NORMAL; // island enum // gen:0699a7e08697
pub const MINBS_PUSHED: MINBUTTONSTATES = MINBUTTONSTATES_MINBS_PUSHED; // island enum // gen:7ec99c1a779b
pub const MINBUTTON: CAPTIONBUTTON = CAPTIONBUTTON_MINBUTTON; // island enum // gen:86f825095cbe
pub const MNCS_ACTIVE: MINCAPTIONSTATES = MINCAPTIONSTATES_MNCS_ACTIVE; // island enum // gen:c04c290ca027
pub const MNCS_DISABLED: MINCAPTIONSTATES = MINCAPTIONSTATES_MNCS_DISABLED; // island enum // gen:109cb537f8a3
pub const MNCS_INACTIVE: MINCAPTIONSTATES = MINCAPTIONSTATES_MNCS_INACTIVE; // island enum // gen:214004cc8f17
pub const MP_CHEVRON: MENUPARTS = MENUPARTS_MP_CHEVRON; // island enum // gen:e35f9f666aa5
pub const MP_MENUBARDROPDOWN: MENUPARTS = MENUPARTS_MP_MENUBARDROPDOWN; // island enum // gen:2e751f343eb0
pub const MP_MENUBARITEM: MENUPARTS = MENUPARTS_MP_MENUBARITEM; // island enum // gen:f745e1eca03d
pub const MP_MENUDROPDOWN: MENUPARTS = MENUPARTS_MP_MENUDROPDOWN; // island enum // gen:88d9e42045b9
pub const MP_MENUITEM: MENUPARTS = MENUPARTS_MP_MENUITEM; // island enum // gen:7890ab710aaf
pub const MP_SEPARATOR: MENUPARTS = MENUPARTS_MP_SEPARATOR; // island enum // gen:d138f786d04f
pub const MS_DEMOTED: MENUSTATES = MENUSTATES_MS_DEMOTED; // island enum // gen:3c952a5cb3b3
pub const MS_NORMAL: MENUSTATES = MENUSTATES_MS_NORMAL; // island enum // gen:8e3c1c4a678e
pub const MS_SELECTED: MENUSTATES = MENUSTATES_MS_SELECTED; // island enum // gen:01b2ea157fa2
pub const MXCS_ACTIVE: MAXCAPTIONSTATES = MAXCAPTIONSTATES_MXCS_ACTIVE; // island enum // gen:fdd70dcb6d9b
pub const MXCS_DISABLED: MAXCAPTIONSTATES = MAXCAPTIONSTATES_MXCS_DISABLED; // island enum // gen:2dad7c781004
pub const MXCS_INACTIVE: MAXCAPTIONSTATES = MAXCAPTIONSTATES_MXCS_INACTIVE; // island enum // gen:9b5645599075
pub const OT_ABOVELASTBUTTON: OFFSETTYPE = OFFSETTYPE_OT_ABOVELASTBUTTON; // island enum // gen:a30c69b7161a
pub const OT_BELOWLASTBUTTON: OFFSETTYPE = OFFSETTYPE_OT_BELOWLASTBUTTON; // island enum // gen:e0637c120801
pub const OT_BOTTOMLEFT: OFFSETTYPE = OFFSETTYPE_OT_BOTTOMLEFT; // island enum // gen:1f74e11727fa
pub const OT_BOTTOMMIDDLE: OFFSETTYPE = OFFSETTYPE_OT_BOTTOMMIDDLE; // island enum // gen:e9d74620118a
pub const OT_BOTTOMRIGHT: OFFSETTYPE = OFFSETTYPE_OT_BOTTOMRIGHT; // island enum // gen:02eb9238f777
pub const OT_LEFTOFCAPTION: OFFSETTYPE = OFFSETTYPE_OT_LEFTOFCAPTION; // island enum // gen:fbb9f15a7082
pub const OT_LEFTOFLASTBUTTON: OFFSETTYPE = OFFSETTYPE_OT_LEFTOFLASTBUTTON; // island enum // gen:5e8da00a05f9
pub const OT_MIDDLELEFT: OFFSETTYPE = OFFSETTYPE_OT_MIDDLELEFT; // island enum // gen:3fa28fd8c01d
pub const OT_MIDDLERIGHT: OFFSETTYPE = OFFSETTYPE_OT_MIDDLERIGHT; // island enum // gen:d0b73c6f77f8
pub const OT_RIGHTOFCAPTION: OFFSETTYPE = OFFSETTYPE_OT_RIGHTOFCAPTION; // island enum // gen:c0bf8a2d97d1
pub const OT_RIGHTOFLASTBUTTON: OFFSETTYPE = OFFSETTYPE_OT_RIGHTOFLASTBUTTON; // island enum // gen:66e4b1d006c9
pub const OT_TOPLEFT: OFFSETTYPE = OFFSETTYPE_OT_TOPLEFT; // island enum // gen:86dc307b26fc
pub const OT_TOPMIDDLE: OFFSETTYPE = OFFSETTYPE_OT_TOPMIDDLE; // island enum // gen:32e035390847
pub const OT_TOPRIGHT: OFFSETTYPE = OFFSETTYPE_OT_TOPRIGHT; // island enum // gen:65076007a86d
pub const PBS_DEFAULTED: PUSHBUTTONSTATES = PUSHBUTTONSTATES_PBS_DEFAULTED; // island enum // gen:545d4df10021
pub const PBS_DISABLED: PUSHBUTTONSTATES = PUSHBUTTONSTATES_PBS_DISABLED; // island enum // gen:dbb6286822c6
pub const PBS_HOT: PUSHBUTTONSTATES = PUSHBUTTONSTATES_PBS_HOT; // island enum // gen:be426f284bea
pub const PBS_NORMAL: PUSHBUTTONSTATES = PUSHBUTTONSTATES_PBS_NORMAL; // island enum // gen:62c780143a07
pub const PBS_PRESSED: PUSHBUTTONSTATES = PUSHBUTTONSTATES_PBS_PRESSED; // island enum // gen:f671fa5d18a9
pub const PGRP_DOWN: PAGEPARTS = PAGEPARTS_PGRP_DOWN; // island enum // gen:cf4668c94e9b
pub const PGRP_DOWNHORZ: PAGEPARTS = PAGEPARTS_PGRP_DOWNHORZ; // island enum // gen:699dc91b4427
pub const PGRP_UP: PAGEPARTS = PAGEPARTS_PGRP_UP; // island enum // gen:e09bc49cfa65
pub const PGRP_UPHORZ: PAGEPARTS = PAGEPARTS_PGRP_UPHORZ; // island enum // gen:135d23910fce
pub const PO_CLASS: PROPERTYORIGIN = PROPERTYORIGIN_PO_CLASS; // island enum // gen:c7baff67fbde
pub const PO_GLOBAL: PROPERTYORIGIN = PROPERTYORIGIN_PO_GLOBAL; // island enum // gen:f1a5338dbc20
pub const PO_NOTFOUND: PROPERTYORIGIN = PROPERTYORIGIN_PO_NOTFOUND; // island enum // gen:b304d76a4aad
pub const PO_PART: PROPERTYORIGIN = PROPERTYORIGIN_PO_PART; // island enum // gen:fc858961587b
pub const PO_STATE: PROPERTYORIGIN = PROPERTYORIGIN_PO_STATE; // island enum // gen:aa2da0b85000
pub const PP_BAR: PROGRESSPARTS = PROGRESSPARTS_PP_BAR; // island enum // gen:b109b1853205
pub const PP_BARVERT: PROGRESSPARTS = PROGRESSPARTS_PP_BARVERT; // island enum // gen:a431f6f1e806
pub const PP_CHUNK: PROGRESSPARTS = PROGRESSPARTS_PP_CHUNK; // island enum // gen:3d2752105e27
pub const PP_CHUNKVERT: PROGRESSPARTS = PROGRESSPARTS_PP_CHUNKVERT; // island enum // gen:8123a50040c4
pub const RBS_CHECKEDDISABLED: RADIOBUTTONSTATES = RADIOBUTTONSTATES_RBS_CHECKEDDISABLED; // island enum // gen:03ff69f5676d
pub const RBS_CHECKEDHOT: RADIOBUTTONSTATES = RADIOBUTTONSTATES_RBS_CHECKEDHOT; // island enum // gen:7879cf11653f
pub const RBS_CHECKEDNORMAL: RADIOBUTTONSTATES = RADIOBUTTONSTATES_RBS_CHECKEDNORMAL; // island enum // gen:196bb12837c8
pub const RBS_CHECKEDPRESSED: RADIOBUTTONSTATES = RADIOBUTTONSTATES_RBS_CHECKEDPRESSED; // island enum // gen:9c4996cdbf9c
pub const RBS_DISABLED: RESTOREBUTTONSTATES = RESTOREBUTTONSTATES_RBS_DISABLED; // island enum // gen:d7dcb21a13e4
pub const RBS_HOT: RESTOREBUTTONSTATES = RESTOREBUTTONSTATES_RBS_HOT; // island enum // gen:9d6ef98638c2
pub const RBS_NORMAL: RESTOREBUTTONSTATES = RESTOREBUTTONSTATES_RBS_NORMAL; // island enum // gen:6d26aa196e6e
pub const RBS_PUSHED: RESTOREBUTTONSTATES = RESTOREBUTTONSTATES_RBS_PUSHED; // island enum // gen:1e68e94ffe48
pub const RBS_UNCHECKEDDISABLED: RADIOBUTTONSTATES = RADIOBUTTONSTATES_RBS_UNCHECKEDDISABLED; // island enum // gen:a44ee3c8893e
pub const RBS_UNCHECKEDHOT: RADIOBUTTONSTATES = RADIOBUTTONSTATES_RBS_UNCHECKEDHOT; // island enum // gen:5400fa45b0da
pub const RBS_UNCHECKEDNORMAL: RADIOBUTTONSTATES = RADIOBUTTONSTATES_RBS_UNCHECKEDNORMAL; // island enum // gen:bedf8751d1f9
pub const RBS_UNCHECKEDPRESSED: RADIOBUTTONSTATES = RADIOBUTTONSTATES_RBS_UNCHECKEDPRESSED; // island enum // gen:a440e2a77a5b
pub const RP_BAND: REBARPARTS = REBARPARTS_RP_BAND; // island enum // gen:8a9b7aeb4a7c
pub const RP_CHEVRON: REBARPARTS = REBARPARTS_RP_CHEVRON; // island enum // gen:46cc8875f33e
pub const RP_CHEVRONVERT: REBARPARTS = REBARPARTS_RP_CHEVRONVERT; // island enum // gen:097141378e3e
pub const RP_GRIPPER: REBARPARTS = REBARPARTS_RP_GRIPPER; // island enum // gen:412f94f42b83
pub const RP_GRIPPERVERT: REBARPARTS = REBARPARTS_RP_GRIPPERVERT; // island enum // gen:d2aa75264d54
pub const SBP_ARROWBTN: SCROLLBARPARTS = SCROLLBARPARTS_SBP_ARROWBTN; // island enum // gen:94928c9874fb
pub const SBP_GRIPPERHORZ: SCROLLBARPARTS = SCROLLBARPARTS_SBP_GRIPPERHORZ; // island enum // gen:2ba20daa8c95
pub const SBP_GRIPPERVERT: SCROLLBARPARTS = SCROLLBARPARTS_SBP_GRIPPERVERT; // island enum // gen:a165a518587c
pub const SBP_LOWERTRACKHORZ: SCROLLBARPARTS = SCROLLBARPARTS_SBP_LOWERTRACKHORZ; // island enum // gen:efcb2a1744d7
pub const SBP_LOWERTRACKVERT: SCROLLBARPARTS = SCROLLBARPARTS_SBP_LOWERTRACKVERT; // island enum // gen:6a0557cdf53a
pub const SBP_SIZEBOX: SCROLLBARPARTS = SCROLLBARPARTS_SBP_SIZEBOX; // island enum // gen:3e56d2c16101
pub const SBP_THUMBBTNHORZ: SCROLLBARPARTS = SCROLLBARPARTS_SBP_THUMBBTNHORZ; // island enum // gen:17d314c0fdfd
pub const SBP_THUMBBTNVERT: SCROLLBARPARTS = SCROLLBARPARTS_SBP_THUMBBTNVERT; // island enum // gen:6c57890c930a
pub const SBP_UPPERTRACKHORZ: SCROLLBARPARTS = SCROLLBARPARTS_SBP_UPPERTRACKHORZ; // island enum // gen:44842af1aa91
pub const SBP_UPPERTRACKVERT: SCROLLBARPARTS = SCROLLBARPARTS_SBP_UPPERTRACKVERT; // island enum // gen:f49d6e81eaa8
pub const SBS_DISABLED: SYSBUTTONSTATES = SYSBUTTONSTATES_SBS_DISABLED; // island enum // gen:422459ec4601
pub const SBS_HOT: SYSBUTTONSTATES = SYSBUTTONSTATES_SBS_HOT; // island enum // gen:fdeae1220e44
pub const SBS_NORMAL: SYSBUTTONSTATES = SYSBUTTONSTATES_SBS_NORMAL; // island enum // gen:bfc8c6847a86
pub const SBS_PUSHED: SYSBUTTONSTATES = SYSBUTTONSTATES_SBS_PUSHED; // island enum // gen:df3027b61d41
pub const SCRBS_DISABLED: SCROLLBARSTATES = SCROLLBARSTATES_SCRBS_DISABLED; // island enum // gen:6f990df9cadc
pub const SCRBS_HOT: SCROLLBARSTATES = SCROLLBARSTATES_SCRBS_HOT; // island enum // gen:7f08eacf344a
pub const SCRBS_NORMAL: SCROLLBARSTATES = SCROLLBARSTATES_SCRBS_NORMAL; // island enum // gen:905df958898d
pub const SCRBS_PRESSED: SCROLLBARSTATES = SCROLLBARSTATES_SCRBS_PRESSED; // island enum // gen:6a64d574a00d
pub const SCROLL_BOTTOM_ARROW: SCROLL_HITTEST = SCROLL_HITTEST_SCROLL_BOTTOM_ARROW; // island enum // gen:bb05886a5be0
pub const SCROLL_BOTTOM_RECT: SCROLL_HITTEST = SCROLL_HITTEST_SCROLL_BOTTOM_RECT; // island enum // gen:169fc2cde011
pub const SCROLL_NOWHERE: SCROLL_HITTEST = SCROLL_HITTEST_SCROLL_NOWHERE; // island enum // gen:bca4a28e5b4d
pub const SCROLL_THUMB: SCROLL_HITTEST = SCROLL_HITTEST_SCROLL_THUMB; // island enum // gen:5373de002185
pub const SCROLL_TOP_ARROW: SCROLL_HITTEST = SCROLL_HITTEST_SCROLL_TOP_ARROW; // island enum // gen:f299234cd413
pub const SCROLL_TOP_RECT: SCROLL_HITTEST = SCROLL_HITTEST_SCROLL_TOP_RECT; // island enum // gen:bc42fb37c976
pub const SPLS_HOT: LOGOFFBUTTONSSTATES = LOGOFFBUTTONSSTATES_SPLS_HOT; // island enum // gen:0a3529def79d
pub const SPLS_NORMAL: LOGOFFBUTTONSSTATES = LOGOFFBUTTONSSTATES_SPLS_NORMAL; // island enum // gen:873afd99365f
pub const SPLS_PRESSED: LOGOFFBUTTONSSTATES = LOGOFFBUTTONSSTATES_SPLS_PRESSED; // island enum // gen:9b9c68b4a3d0
pub const SPNP_DOWN: SPINPARTS = SPINPARTS_SPNP_DOWN; // island enum // gen:3ab50e69e93c
pub const SPNP_DOWNHORZ: SPINPARTS = SPINPARTS_SPNP_DOWNHORZ; // island enum // gen:b22fce796354
pub const SPNP_UP: SPINPARTS = SPINPARTS_SPNP_UP; // island enum // gen:27510ab44559
pub const SPNP_UPHORZ: SPINPARTS = SPINPARTS_SPNP_UPHORZ; // island enum // gen:fc7b73c4153e
pub const SPP_LOGOFF: STARTPANELPARTS = STARTPANELPARTS_SPP_LOGOFF; // island enum // gen:097875894bcc
pub const SPP_LOGOFFBUTTONS: STARTPANELPARTS = STARTPANELPARTS_SPP_LOGOFFBUTTONS; // island enum // gen:9215f8464b32
pub const SPP_MOREPROGRAMS: STARTPANELPARTS = STARTPANELPARTS_SPP_MOREPROGRAMS; // island enum // gen:2c30086d51bf
pub const SPP_MOREPROGRAMSARROW: STARTPANELPARTS = STARTPANELPARTS_SPP_MOREPROGRAMSARROW; // island enum // gen:62b7df1f5431
pub const SPP_PLACESLIST: STARTPANELPARTS = STARTPANELPARTS_SPP_PLACESLIST; // island enum // gen:d032e8c224c3
pub const SPP_PLACESLISTSEPARATOR: STARTPANELPARTS = STARTPANELPARTS_SPP_PLACESLISTSEPARATOR; // island enum // gen:4f853fceeb14
pub const SPP_PREVIEW: STARTPANELPARTS = STARTPANELPARTS_SPP_PREVIEW; // island enum // gen:32735dc4624b
pub const SPP_PROGLIST: STARTPANELPARTS = STARTPANELPARTS_SPP_PROGLIST; // island enum // gen:7b369d02307f
pub const SPP_PROGLISTSEPARATOR: STARTPANELPARTS = STARTPANELPARTS_SPP_PROGLISTSEPARATOR; // island enum // gen:4c5c9265f148
pub const SPP_USERPANE: STARTPANELPARTS = STARTPANELPARTS_SPP_USERPANE; // island enum // gen:28f91476afc1
pub const SPP_USERPICTURE: STARTPANELPARTS = STARTPANELPARTS_SPP_USERPICTURE; // island enum // gen:83a58ee18778
pub const SPS_HOT: MOREPROGRAMSARROWSTATES = MOREPROGRAMSARROWSTATES_SPS_HOT; // island enum // gen:d0200a7ba8c4
pub const SPS_NORMAL: MOREPROGRAMSARROWSTATES = MOREPROGRAMSARROWSTATES_SPS_NORMAL; // island enum // gen:f84eed9e6bb0
pub const SPS_PRESSED: MOREPROGRAMSARROWSTATES = MOREPROGRAMSARROWSTATES_SPS_PRESSED; // island enum // gen:e4c756d2ffb9
pub const SP_GRIPPER: STATUSPARTS = STATUSPARTS_SP_GRIPPER; // island enum // gen:0c92855e1c88
pub const SP_GRIPPERPANE: STATUSPARTS = STATUSPARTS_SP_GRIPPERPANE; // island enum // gen:a65d69f13980
pub const SP_PANE: STATUSPARTS = STATUSPARTS_SP_PANE; // island enum // gen:71f0bf9874da
pub const ST_STRETCH: SIZINGTYPE = SIZINGTYPE_ST_STRETCH; // island enum // gen:5e20bc546352
pub const ST_TILE: SIZINGTYPE = SIZINGTYPE_ST_TILE; // island enum // gen:6c20091f9f0e
pub const ST_TRUESIZE: SIZINGTYPE = SIZINGTYPE_ST_TRUESIZE; // island enum // gen:7ba67b05b04e
pub const SZB_LEFTALIGN: SIZEBOXSTATES = SIZEBOXSTATES_SZB_LEFTALIGN; // island enum // gen:d91cd9535e46
pub const SZB_RIGHTALIGN: SIZEBOXSTATES = SIZEBOXSTATES_SZB_RIGHTALIGN; // island enum // gen:82608670ed59
pub const TABP_BODY: TABPARTS = TABPARTS_TABP_BODY; // island enum // gen:f63a7428acd8
pub const TABP_PANE: TABPARTS = TABPARTS_TABP_PANE; // island enum // gen:83653397a923
pub const TABP_TABITEM: TABPARTS = TABPARTS_TABP_TABITEM; // island enum // gen:de8c2a9f4718
pub const TABP_TABITEMBOTHEDGE: TABPARTS = TABPARTS_TABP_TABITEMBOTHEDGE; // island enum // gen:ed3482cd7c27
pub const TABP_TABITEMLEFTEDGE: TABPARTS = TABPARTS_TABP_TABITEMLEFTEDGE; // island enum // gen:518abe25dba2
pub const TABP_TABITEMRIGHTEDGE: TABPARTS = TABPARTS_TABP_TABITEMRIGHTEDGE; // island enum // gen:9aa3527a774d
pub const TABP_TOPTABITEM: TABPARTS = TABPARTS_TABP_TOPTABITEM; // island enum // gen:4fe47842b9c9
pub const TABP_TOPTABITEMBOTHEDGE: TABPARTS = TABPARTS_TABP_TOPTABITEMBOTHEDGE; // island enum // gen:c590bc366ed2
pub const TABP_TOPTABITEMLEFTEDGE: TABPARTS = TABPARTS_TABP_TOPTABITEMLEFTEDGE; // island enum // gen:9b7778acf2b1
pub const TABP_TOPTABITEMRIGHTEDGE: TABPARTS = TABPARTS_TABP_TOPTABITEMRIGHTEDGE; // island enum // gen:04a520e34071
pub const TBP_BACKGROUNDBOTTOM: TASKBARPARTS = TASKBARPARTS_TBP_BACKGROUNDBOTTOM; // island enum // gen:1054cf1ba547
pub const TBP_BACKGROUNDLEFT: TASKBARPARTS = TASKBARPARTS_TBP_BACKGROUNDLEFT; // island enum // gen:313135ffbb63
pub const TBP_BACKGROUNDRIGHT: TASKBARPARTS = TASKBARPARTS_TBP_BACKGROUNDRIGHT; // island enum // gen:d5353afe9950
pub const TBP_BACKGROUNDTOP: TASKBARPARTS = TASKBARPARTS_TBP_BACKGROUNDTOP; // island enum // gen:b61a253546d5
pub const TBP_SIZINGBARBOTTOM: TASKBARPARTS = TASKBARPARTS_TBP_SIZINGBARBOTTOM; // island enum // gen:5c5e5dae53f2
pub const TBP_SIZINGBARLEFT: TASKBARPARTS = TASKBARPARTS_TBP_SIZINGBARLEFT; // island enum // gen:0a1835ce2fc2
pub const TBP_SIZINGBARRIGHT: TASKBARPARTS = TASKBARPARTS_TBP_SIZINGBARRIGHT; // island enum // gen:59ec615ed87f
pub const TBP_SIZINGBARTOP: TASKBARPARTS = TASKBARPARTS_TBP_SIZINGBARTOP; // island enum // gen:489337179c17
pub const TDP_FLASHBUTTON: TASKBANDPARTS = TASKBANDPARTS_TDP_FLASHBUTTON; // island enum // gen:021385045186
pub const TDP_FLASHBUTTONGROUPMENU: TASKBANDPARTS = TASKBANDPARTS_TDP_FLASHBUTTONGROUPMENU; // island enum // gen:14eac533484b
pub const TDP_GROUPCOUNT: TASKBANDPARTS = TASKBANDPARTS_TDP_GROUPCOUNT; // island enum // gen:56f14a64976e
pub const TIBES_DISABLED: TABITEMBOTHEDGESSTATES = TABITEMBOTHEDGESSTATES_TIBES_DISABLED; // island enum // gen:c7246bf32da3
pub const TIBES_FOCUSED: TABITEMBOTHEDGESSTATES = TABITEMBOTHEDGESSTATES_TIBES_FOCUSED; // island enum // gen:0b15e6f097fd
pub const TIBES_HOT: TABITEMBOTHEDGESSTATES = TABITEMBOTHEDGESSTATES_TIBES_HOT; // island enum // gen:54f056996e1d
pub const TIBES_NORMAL: TABITEMBOTHEDGESSTATES = TABITEMBOTHEDGESSTATES_TIBES_NORMAL; // island enum // gen:08c78bccfaf4
pub const TIBES_SELECTED: TABITEMBOTHEDGESSTATES = TABITEMBOTHEDGESSTATES_TIBES_SELECTED; // island enum // gen:f5e76643972e
pub const TILES_DISABLED: TABITEMLEFTEDGESTATES = TABITEMLEFTEDGESTATES_TILES_DISABLED; // island enum // gen:f7f4db6d17d7
pub const TILES_FOCUSED: TABITEMLEFTEDGESTATES = TABITEMLEFTEDGESTATES_TILES_FOCUSED; // island enum // gen:098736dd1761
pub const TILES_HOT: TABITEMLEFTEDGESTATES = TABITEMLEFTEDGESTATES_TILES_HOT; // island enum // gen:f4fc7f97975c
pub const TILES_NORMAL: TABITEMLEFTEDGESTATES = TABITEMLEFTEDGESTATES_TILES_NORMAL; // island enum // gen:24d27f350db6
pub const TILES_SELECTED: TABITEMLEFTEDGESTATES = TABITEMLEFTEDGESTATES_TILES_SELECTED; // island enum // gen:660ec2358250
pub const TIRES_DISABLED: TABITEMRIGHTEDGESTATES = TABITEMRIGHTEDGESTATES_TIRES_DISABLED; // island enum // gen:0997cecce55b
pub const TIRES_FOCUSED: TABITEMRIGHTEDGESTATES = TABITEMRIGHTEDGESTATES_TIRES_FOCUSED; // island enum // gen:891b46cf159c
pub const TIRES_HOT: TABITEMRIGHTEDGESTATES = TABITEMRIGHTEDGESTATES_TIRES_HOT; // island enum // gen:8376179d9440
pub const TIRES_NORMAL: TABITEMRIGHTEDGESTATES = TABITEMRIGHTEDGESTATES_TIRES_NORMAL; // island enum // gen:436d1719cfe8
pub const TIRES_SELECTED: TABITEMRIGHTEDGESTATES = TABITEMRIGHTEDGESTATES_TIRES_SELECTED; // island enum // gen:91b72cb473db
pub const TIS_DISABLED: TABITEMSTATES = TABITEMSTATES_TIS_DISABLED; // island enum // gen:08550f9b70fc
pub const TIS_FOCUSED: TABITEMSTATES = TABITEMSTATES_TIS_FOCUSED; // island enum // gen:bc3bfdff0cb8
pub const TIS_HOT: TABITEMSTATES = TABITEMSTATES_TIS_HOT; // island enum // gen:ea66aabbaee0
pub const TIS_NORMAL: TABITEMSTATES = TABITEMSTATES_TIS_NORMAL; // island enum // gen:85976ef8ff2a
pub const TIS_SELECTED: TABITEMSTATES = TABITEMSTATES_TIS_SELECTED; // island enum // gen:b5388fcdda5f
pub const TKP_THUMB: TRACKBARPARTS = TRACKBARPARTS_TKP_THUMB; // island enum // gen:9e18f7918f32
pub const TKP_THUMBBOTTOM: TRACKBARPARTS = TRACKBARPARTS_TKP_THUMBBOTTOM; // island enum // gen:63062e90082c
pub const TKP_THUMBLEFT: TRACKBARPARTS = TRACKBARPARTS_TKP_THUMBLEFT; // island enum // gen:8e54e578563c
pub const TKP_THUMBRIGHT: TRACKBARPARTS = TRACKBARPARTS_TKP_THUMBRIGHT; // island enum // gen:afb8c9c8068b
pub const TKP_THUMBTOP: TRACKBARPARTS = TRACKBARPARTS_TKP_THUMBTOP; // island enum // gen:a168440eb986
pub const TKP_THUMBVERT: TRACKBARPARTS = TRACKBARPARTS_TKP_THUMBVERT; // island enum // gen:8aec6eaa4b6d
pub const TKP_TICS: TRACKBARPARTS = TRACKBARPARTS_TKP_TICS; // island enum // gen:c89ee305f84c
pub const TKP_TICSVERT: TRACKBARPARTS = TRACKBARPARTS_TKP_TICSVERT; // island enum // gen:aae9313976a1
pub const TKP_TRACK: TRACKBARPARTS = TRACKBARPARTS_TKP_TRACK; // island enum // gen:2966e38c07f5
pub const TKP_TRACKVERT: TRACKBARPARTS = TRACKBARPARTS_TKP_TRACKVERT; // island enum // gen:25608b16bd9c
pub const TLS_OUT_OF_INDEXES: DWORD = 0xFFFF_FFFF; // d3dwine-rust/src/prelude.rs // gen:309ce9a2b83e
pub const TMT_ACCENTCOLORHINT: PropValues = PropValues_TMT_ACCENTCOLORHINT; // island enum // gen:fd98fd472b81
pub const TMT_ACTIVEBORDER: PropValues = PropValues_TMT_ACTIVEBORDER; // island enum // gen:12cab87b6bfa
pub const TMT_ACTIVECAPTION: PropValues = PropValues_TMT_ACTIVECAPTION; // island enum // gen:b0e4f8ef2682
pub const TMT_ALPHALEVEL: PropValues = PropValues_TMT_ALPHALEVEL; // island enum // gen:71591d1685b4
pub const TMT_ALPHATHRESHOLD: PropValues = PropValues_TMT_ALPHATHRESHOLD; // island enum // gen:5024b20e18cb
pub const TMT_ALWAYSSHOWSIZINGBAR: PropValues = PropValues_TMT_ALWAYSSHOWSIZINGBAR; // island enum // gen:870db319c529
pub const TMT_APPWORKSPACE: PropValues = PropValues_TMT_APPWORKSPACE; // island enum // gen:d3435870e14b
pub const TMT_AUTHOR: PropValues = PropValues_TMT_AUTHOR; // island enum // gen:22a3a275afe7
pub const TMT_AUTOSIZE: PropValues = PropValues_TMT_AUTOSIZE; // island enum // gen:423f7cc4b672
pub const TMT_BACKGROUND: PropValues = PropValues_TMT_BACKGROUND; // island enum // gen:7da5942689cd
pub const TMT_BGFILL: PropValues = PropValues_TMT_BGFILL; // island enum // gen:c4c732a9fbed
pub const TMT_BGTYPE: PropValues = PropValues_TMT_BGTYPE; // island enum // gen:b730dcff2e8e
pub const TMT_BLENDCOLOR: PropValues = PropValues_TMT_BLENDCOLOR; // island enum // gen:9c4d82e9ff3a
pub const TMT_BOOL: PropValues = PropValues_TMT_BOOL; // island enum // gen:90f4ea99e637
pub const TMT_BORDERCOLOR: PropValues = PropValues_TMT_BORDERCOLOR; // island enum // gen:135f260ae082
pub const TMT_BORDERCOLORHINT: PropValues = PropValues_TMT_BORDERCOLORHINT; // island enum // gen:dbd5f7226dd6
pub const TMT_BORDERONLY: PropValues = PropValues_TMT_BORDERONLY; // island enum // gen:5e23dbbbdd87
pub const TMT_BORDERSIZE: PropValues = PropValues_TMT_BORDERSIZE; // island enum // gen:31a2ddf6ea2c
pub const TMT_BORDERTYPE: PropValues = PropValues_TMT_BORDERTYPE; // island enum // gen:f158c69e6244
pub const TMT_BTNFACE: PropValues = PropValues_TMT_BTNFACE; // island enum // gen:2574207158e4
pub const TMT_BTNHIGHLIGHT: PropValues = PropValues_TMT_BTNHIGHLIGHT; // island enum // gen:63310651136d
pub const TMT_BTNSHADOW: PropValues = PropValues_TMT_BTNSHADOW; // island enum // gen:cc945880dac3
pub const TMT_BTNTEXT: PropValues = PropValues_TMT_BTNTEXT; // island enum // gen:914c54833eca
pub const TMT_BUTTONALTERNATEFACE: PropValues = PropValues_TMT_BUTTONALTERNATEFACE; // island enum // gen:72e88a63cd10
pub const TMT_CAPTIONBARHEIGHT: PropValues = PropValues_TMT_CAPTIONBARHEIGHT; // island enum // gen:f0136cdf8eb9
pub const TMT_CAPTIONBARWIDTH: PropValues = PropValues_TMT_CAPTIONBARWIDTH; // island enum // gen:68ca4b43f3ca
pub const TMT_CAPTIONFONT: PropValues = PropValues_TMT_CAPTIONFONT; // island enum // gen:cb975f6d73d3
pub const TMT_CAPTIONMARGINS: PropValues = PropValues_TMT_CAPTIONMARGINS; // island enum // gen:b79d118fc965
pub const TMT_CAPTIONTEXT: PropValues = PropValues_TMT_CAPTIONTEXT; // island enum // gen:37b4b73d6a04
pub const TMT_CHARSET: PropValues = PropValues_TMT_CHARSET; // island enum // gen:e6b70b5c4c23
pub const TMT_COLOR: PropValues = PropValues_TMT_COLOR; // island enum // gen:4ed1c6fca354
pub const TMT_COLORSCHEMES: PropValues = PropValues_TMT_COLORSCHEMES; // island enum // gen:1289cad907e8
pub const TMT_COMPANY: PropValues = PropValues_TMT_COMPANY; // island enum // gen:aaa4ee354b87
pub const TMT_COMPOSITED: PropValues = PropValues_TMT_COMPOSITED; // island enum // gen:851f6b291dfa
pub const TMT_CONTENTALIGNMENT: PropValues = PropValues_TMT_CONTENTALIGNMENT; // island enum // gen:57a753c349af
pub const TMT_CONTENTMARGINS: PropValues = PropValues_TMT_CONTENTMARGINS; // island enum // gen:4aa0b267d7ef
pub const TMT_COPYRIGHT: PropValues = PropValues_TMT_COPYRIGHT; // island enum // gen:c7b82260203b
pub const TMT_CSSNAME: PropValues = PropValues_TMT_CSSNAME; // island enum // gen:42130133f2ff
pub const TMT_DEFAULTPANESIZE: PropValues = PropValues_TMT_DEFAULTPANESIZE; // island enum // gen:a2763ad4876f
pub const TMT_DESCRIPTION: PropValues = PropValues_TMT_DESCRIPTION; // island enum // gen:ea4aeabf2f9a
pub const TMT_DISPLAYNAME: PropValues = PropValues_TMT_DISPLAYNAME; // island enum // gen:12c73f87cfc7
pub const TMT_DKSHADOW3D: PropValues = PropValues_TMT_DKSHADOW3D; // island enum // gen:bc7bebc22d6a
pub const TMT_EDGEDKSHADOWCOLOR: PropValues = PropValues_TMT_EDGEDKSHADOWCOLOR; // island enum // gen:f810370ef262
pub const TMT_EDGEFILLCOLOR: PropValues = PropValues_TMT_EDGEFILLCOLOR; // island enum // gen:70fb6178a829
pub const TMT_EDGEHIGHLIGHTCOLOR: PropValues = PropValues_TMT_EDGEHIGHLIGHTCOLOR; // island enum // gen:1c8e7ae9a371
pub const TMT_EDGELIGHTCOLOR: PropValues = PropValues_TMT_EDGELIGHTCOLOR; // island enum // gen:bee6e3e95532
pub const TMT_EDGESHADOWCOLOR: PropValues = PropValues_TMT_EDGESHADOWCOLOR; // island enum // gen:e4bbe93c1cc7
pub const TMT_FILENAME: PropValues = PropValues_TMT_FILENAME; // island enum // gen:a00acec89aba
pub const TMT_FILLCOLOR: PropValues = PropValues_TMT_FILLCOLOR; // island enum // gen:7eeb69c59cf2
pub const TMT_FILLCOLORHINT: PropValues = PropValues_TMT_FILLCOLORHINT; // island enum // gen:7dda41ec151e
pub const TMT_FILLTYPE: PropValues = PropValues_TMT_FILLTYPE; // island enum // gen:b0ab5d52f79c
pub const TMT_FIRSTCOLOR: u32 = 1601; // comctl32-rust/src/types_amd64.rs // gen:210c1786e689
pub const TMT_FIRSTINT: u32 = 1301; // comctl32-rust/src/types_amd64.rs // gen:f687ebba2883
pub const TMT_FIRSTSTRING: u32 = 1401; // comctl32-rust/src/types_amd64.rs // gen:6f85f822a79a
pub const TMT_FLATMENUS: PropValues = PropValues_TMT_FLATMENUS; // island enum // gen:f2e06b724696
pub const TMT_FONT: PropValues = PropValues_TMT_FONT; // island enum // gen:198ec2d76007
pub const TMT_FROMCOLOR1: PropValues = PropValues_TMT_FROMCOLOR1; // island enum // gen:7ea61d4b0b25
pub const TMT_FROMCOLOR2: PropValues = PropValues_TMT_FROMCOLOR2; // island enum // gen:d0d462da49ac
pub const TMT_FROMCOLOR3: PropValues = PropValues_TMT_FROMCOLOR3; // island enum // gen:8785da94618a
pub const TMT_FROMCOLOR4: PropValues = PropValues_TMT_FROMCOLOR4; // island enum // gen:2e76b886824a
pub const TMT_FROMCOLOR5: PropValues = PropValues_TMT_FROMCOLOR5; // island enum // gen:e3c37d8b2071
pub const TMT_FROMHUE1: PropValues = PropValues_TMT_FROMHUE1; // island enum // gen:6d4e2769f471
pub const TMT_FROMHUE2: PropValues = PropValues_TMT_FROMHUE2; // island enum // gen:ab6cf1cbe056
pub const TMT_FROMHUE3: PropValues = PropValues_TMT_FROMHUE3; // island enum // gen:132420fa3d14
pub const TMT_FROMHUE4: PropValues = PropValues_TMT_FROMHUE4; // island enum // gen:d590a487d891
pub const TMT_FROMHUE5: PropValues = PropValues_TMT_FROMHUE5; // island enum // gen:e0a3f54135be
pub const TMT_GLOWCOLOR: PropValues = PropValues_TMT_GLOWCOLOR; // island enum // gen:8f9a468fe1ee
pub const TMT_GLYPHFONT: PropValues = PropValues_TMT_GLYPHFONT; // island enum // gen:fa6f669b0315
pub const TMT_GLYPHFONTSIZINGTYPE: PropValues = PropValues_TMT_GLYPHFONTSIZINGTYPE; // island enum // gen:51af179fdc6a
pub const TMT_GLYPHIMAGEFILE: PropValues = PropValues_TMT_GLYPHIMAGEFILE; // island enum // gen:78966feafd37
pub const TMT_GLYPHINDEX: PropValues = PropValues_TMT_GLYPHINDEX; // island enum // gen:d0b76319753f
pub const TMT_GLYPHONLY: PropValues = PropValues_TMT_GLYPHONLY; // island enum // gen:bedd49d867bf
pub const TMT_GLYPHTEXTCOLOR: PropValues = PropValues_TMT_GLYPHTEXTCOLOR; // island enum // gen:0c4a256eb079
pub const TMT_GLYPHTRANSPARENT: PropValues = PropValues_TMT_GLYPHTRANSPARENT; // island enum // gen:d31f33f40a6f
pub const TMT_GLYPHTRANSPARENTCOLOR: PropValues = PropValues_TMT_GLYPHTRANSPARENTCOLOR; // island enum // gen:4ee64347148c
pub const TMT_GLYPHTYPE: PropValues = PropValues_TMT_GLYPHTYPE; // island enum // gen:e722adb124d2
pub const TMT_GRADIENTACTIVECAPTION: PropValues = PropValues_TMT_GRADIENTACTIVECAPTION; // island enum // gen:f62d3cffeb2c
pub const TMT_GRADIENTCOLOR1: PropValues = PropValues_TMT_GRADIENTCOLOR1; // island enum // gen:36205c6544b5
pub const TMT_GRADIENTCOLOR2: PropValues = PropValues_TMT_GRADIENTCOLOR2; // island enum // gen:66101cba2ff5
pub const TMT_GRADIENTCOLOR3: PropValues = PropValues_TMT_GRADIENTCOLOR3; // island enum // gen:e8d1e771e1e4
pub const TMT_GRADIENTCOLOR4: PropValues = PropValues_TMT_GRADIENTCOLOR4; // island enum // gen:ab2443a682f4
pub const TMT_GRADIENTCOLOR5: PropValues = PropValues_TMT_GRADIENTCOLOR5; // island enum // gen:7b50f8d8b0c6
pub const TMT_GRADIENTINACTIVECAPTION: PropValues = PropValues_TMT_GRADIENTINACTIVECAPTION; // island enum // gen:ef7727301142
pub const TMT_GRADIENTRATIO1: PropValues = PropValues_TMT_GRADIENTRATIO1; // island enum // gen:597cbadb1323
pub const TMT_GRADIENTRATIO2: PropValues = PropValues_TMT_GRADIENTRATIO2; // island enum // gen:b6c4db0738ba
pub const TMT_GRADIENTRATIO3: PropValues = PropValues_TMT_GRADIENTRATIO3; // island enum // gen:e1515f44c3ae
pub const TMT_GRADIENTRATIO4: PropValues = PropValues_TMT_GRADIENTRATIO4; // island enum // gen:7a6835a26bc4
pub const TMT_GRADIENTRATIO5: PropValues = PropValues_TMT_GRADIENTRATIO5; // island enum // gen:e83eadbc7b28
pub const TMT_GRAYTEXT: PropValues = PropValues_TMT_GRAYTEXT; // island enum // gen:c7be7f46d1f7
pub const TMT_HALIGN: PropValues = PropValues_TMT_HALIGN; // island enum // gen:1a9f1e45bfd4
pub const TMT_HEIGHT: PropValues = PropValues_TMT_HEIGHT; // island enum // gen:5b19ed89afc6
pub const TMT_HIGHLIGHT: PropValues = PropValues_TMT_HIGHLIGHT; // island enum // gen:675a985f8d7c
pub const TMT_HIGHLIGHTTEXT: PropValues = PropValues_TMT_HIGHLIGHTTEXT; // island enum // gen:99741fb99650
pub const TMT_HOTTRACKING: PropValues = PropValues_TMT_HOTTRACKING; // island enum // gen:700af2093670
pub const TMT_ICONEFFECT: PropValues = PropValues_TMT_ICONEFFECT; // island enum // gen:f3b56d145433
pub const TMT_ICONTITLEFONT: PropValues = PropValues_TMT_ICONTITLEFONT; // island enum // gen:06fb7baee5da
pub const TMT_IMAGECOUNT: PropValues = PropValues_TMT_IMAGECOUNT; // island enum // gen:494abac863fa
pub const TMT_IMAGEFILE1: PropValues = PropValues_TMT_IMAGEFILE1; // island enum // gen:178983fe1a94
pub const TMT_IMAGEFILE2: PropValues = PropValues_TMT_IMAGEFILE2; // island enum // gen:e08ac6d2d1bb
pub const TMT_IMAGEFILE3: PropValues = PropValues_TMT_IMAGEFILE3; // island enum // gen:237ce726a7d7
pub const TMT_IMAGEFILE4: PropValues = PropValues_TMT_IMAGEFILE4; // island enum // gen:d48c6dc6a236
pub const TMT_IMAGEFILE5: PropValues = PropValues_TMT_IMAGEFILE5; // island enum // gen:ac6594e1db36
pub const TMT_IMAGEFILE: PropValues = PropValues_TMT_IMAGEFILE; // island enum // gen:bb4f8a79c4fd
pub const TMT_IMAGELAYOUT: PropValues = PropValues_TMT_IMAGELAYOUT; // island enum // gen:6f1cc3698347
pub const TMT_IMAGESELECTTYPE: PropValues = PropValues_TMT_IMAGESELECTTYPE; // island enum // gen:5589b31da5b1
pub const TMT_INACTIVEBORDER: PropValues = PropValues_TMT_INACTIVEBORDER; // island enum // gen:97c797ff5c08
pub const TMT_INACTIVECAPTION: PropValues = PropValues_TMT_INACTIVECAPTION; // island enum // gen:21e1b111663c
pub const TMT_INACTIVECAPTIONTEXT: PropValues = PropValues_TMT_INACTIVECAPTIONTEXT; // island enum // gen:8019f699fc50
pub const TMT_INFOBK: PropValues = PropValues_TMT_INFOBK; // island enum // gen:b91b6a34cebb
pub const TMT_INFOTEXT: PropValues = PropValues_TMT_INFOTEXT; // island enum // gen:1060aed6933a
pub const TMT_INT: PropValues = PropValues_TMT_INT; // island enum // gen:119ba7ba43dd
pub const TMT_INTEGRALSIZING: PropValues = PropValues_TMT_INTEGRALSIZING; // island enum // gen:0d253a03303e
pub const TMT_INTLIST: PropValues = PropValues_TMT_INTLIST; // island enum // gen:aa99c1551782
pub const TMT_LASTINT: u32 = 1301; // comctl32-rust/src/types_amd64.rs // gen:5259da53855a
pub const TMT_LASTSTRING: u32 = 1404; // comctl32-rust/src/types_amd64.rs // gen:41e3f84bc5dd
pub const TMT_LIGHT3D: PropValues = PropValues_TMT_LIGHT3D; // island enum // gen:329500ed5d0a
pub const TMT_MARGINS: PropValues = PropValues_TMT_MARGINS; // island enum // gen:2f41dad18d1f
pub const TMT_MENU: PropValues = PropValues_TMT_MENU; // island enum // gen:9d5b26702f73
pub const TMT_MENUBAR: PropValues = PropValues_TMT_MENUBAR; // island enum // gen:12ff9be90a31
pub const TMT_MENUBARHEIGHT: PropValues = PropValues_TMT_MENUBARHEIGHT; // island enum // gen:e833c1c81445
pub const TMT_MENUBARWIDTH: PropValues = PropValues_TMT_MENUBARWIDTH; // island enum // gen:90f7aa767e9f
pub const TMT_MENUFONT: PropValues = PropValues_TMT_MENUFONT; // island enum // gen:52fc69e2b453
pub const TMT_MENUHILIGHT: PropValues = PropValues_TMT_MENUHILIGHT; // island enum // gen:aecca93375dc
pub const TMT_MENUTEXT: PropValues = PropValues_TMT_MENUTEXT; // island enum // gen:52c47df0d7da
pub const TMT_MINCOLORDEPTH: PropValues = PropValues_TMT_MINCOLORDEPTH; // island enum // gen:51fd93ed2916
pub const TMT_MINDPI1: PropValues = PropValues_TMT_MINDPI1; // island enum // gen:86475fe8c37e
pub const TMT_MINDPI2: PropValues = PropValues_TMT_MINDPI2; // island enum // gen:0d9a69ee4053
pub const TMT_MINDPI3: PropValues = PropValues_TMT_MINDPI3; // island enum // gen:3f62009c44ce
pub const TMT_MINDPI4: PropValues = PropValues_TMT_MINDPI4; // island enum // gen:d4fcb80f5fd7
pub const TMT_MINDPI5: PropValues = PropValues_TMT_MINDPI5; // island enum // gen:0ca370455c85
pub const TMT_MINSIZE1: PropValues = PropValues_TMT_MINSIZE1; // island enum // gen:aeeb4e711daf
pub const TMT_MINSIZE2: PropValues = PropValues_TMT_MINSIZE2; // island enum // gen:34d23fcddb95
pub const TMT_MINSIZE3: PropValues = PropValues_TMT_MINSIZE3; // island enum // gen:109d088d6959
pub const TMT_MINSIZE4: PropValues = PropValues_TMT_MINSIZE4; // island enum // gen:71b5709957de
pub const TMT_MINSIZE5: PropValues = PropValues_TMT_MINSIZE5; // island enum // gen:7079270aa50c
pub const TMT_MINSIZE: PropValues = PropValues_TMT_MINSIZE; // island enum // gen:328df46807b3
pub const TMT_MIRRORIMAGE: PropValues = PropValues_TMT_MIRRORIMAGE; // island enum // gen:04d7fd922b21
pub const TMT_MSGBOXFONT: PropValues = PropValues_TMT_MSGBOXFONT; // island enum // gen:5370b31ee24b
pub const TMT_NORMALSIZE: PropValues = PropValues_TMT_NORMALSIZE; // island enum // gen:d236229afa7b
pub const TMT_OFFSET: PropValues = PropValues_TMT_OFFSET; // island enum // gen:6504630a8eb0
pub const TMT_OFFSETTYPE: PropValues = PropValues_TMT_OFFSETTYPE; // island enum // gen:a65c7767e420
pub const TMT_POSITION: PropValues = PropValues_TMT_POSITION; // island enum // gen:7a95592f478f
pub const TMT_PROGRESSCHUNKSIZE: PropValues = PropValues_TMT_PROGRESSCHUNKSIZE; // island enum // gen:e446ce201840
pub const TMT_PROGRESSSPACESIZE: PropValues = PropValues_TMT_PROGRESSSPACESIZE; // island enum // gen:3f4078dc1e0d
pub const TMT_RECT: PropValues = PropValues_TMT_RECT; // island enum // gen:24a2716e3c91
pub const TMT_ROUNDCORNERHEIGHT: PropValues = PropValues_TMT_ROUNDCORNERHEIGHT; // island enum // gen:b9f81144246c
pub const TMT_ROUNDCORNERWIDTH: PropValues = PropValues_TMT_ROUNDCORNERWIDTH; // island enum // gen:f792c0c4b142
pub const TMT_SATURATION: PropValues = PropValues_TMT_SATURATION; // island enum // gen:9b5d6e5615e0
pub const TMT_SCROLLBAR: PropValues = PropValues_TMT_SCROLLBAR; // island enum // gen:f205ca624e79
pub const TMT_SCROLLBARHEIGHT: PropValues = PropValues_TMT_SCROLLBARHEIGHT; // island enum // gen:b0dc91f00e08
pub const TMT_SCROLLBARWIDTH: PropValues = PropValues_TMT_SCROLLBARWIDTH; // island enum // gen:bd2753b6a866
pub const TMT_SHADOWCOLOR: PropValues = PropValues_TMT_SHADOWCOLOR; // island enum // gen:e9733a4e37e5
pub const TMT_SIZE: PropValues = PropValues_TMT_SIZE; // island enum // gen:00214123f88c
pub const TMT_SIZES: PropValues = PropValues_TMT_SIZES; // island enum // gen:4894f7a2a082
pub const TMT_SIZINGBORDERWIDTH: PropValues = PropValues_TMT_SIZINGBORDERWIDTH; // island enum // gen:0ebfddc72e45
pub const TMT_SIZINGMARGINS: PropValues = PropValues_TMT_SIZINGMARGINS; // island enum // gen:afb14e026bc2
pub const TMT_SIZINGTYPE: PropValues = PropValues_TMT_SIZINGTYPE; // island enum // gen:2845edbc7329
pub const TMT_SMALLCAPTIONFONT: PropValues = PropValues_TMT_SMALLCAPTIONFONT; // island enum // gen:f447cf0648a0
pub const TMT_SMCAPTIONBARHEIGHT: PropValues = PropValues_TMT_SMCAPTIONBARHEIGHT; // island enum // gen:f2af34eecda4
pub const TMT_SMCAPTIONBARWIDTH: PropValues = PropValues_TMT_SMCAPTIONBARWIDTH; // island enum // gen:428250907e58
pub const TMT_SOURCEGROW: PropValues = PropValues_TMT_SOURCEGROW; // island enum // gen:4ccf135e0bdb
pub const TMT_SOURCESHRINK: PropValues = PropValues_TMT_SOURCESHRINK; // island enum // gen:2177b35cd33e
pub const TMT_STATUSFONT: PropValues = PropValues_TMT_STATUSFONT; // island enum // gen:22544545a563
pub const TMT_STOCKIMAGEFILE: PropValues = PropValues_TMT_STOCKIMAGEFILE; // island enum // gen:fa6681fa09c8
pub const TMT_STRING: PropValues = PropValues_TMT_STRING; // island enum // gen:58f0a36e3b76
pub const TMT_TEXT: PropValues = PropValues_TMT_TEXT; // island enum // gen:55b8cbc44408
pub const TMT_TEXTBORDERCOLOR: PropValues = PropValues_TMT_TEXTBORDERCOLOR; // island enum // gen:29dd297d9a37
pub const TMT_TEXTBORDERSIZE: PropValues = PropValues_TMT_TEXTBORDERSIZE; // island enum // gen:f4e90c7e589e
pub const TMT_TEXTCOLOR: PropValues = PropValues_TMT_TEXTCOLOR; // island enum // gen:b52b7166efd7
pub const TMT_TEXTSHADOWCOLOR: PropValues = PropValues_TMT_TEXTSHADOWCOLOR; // island enum // gen:b9c7dc2941be
pub const TMT_TEXTSHADOWOFFSET: PropValues = PropValues_TMT_TEXTSHADOWOFFSET; // island enum // gen:b3ebb599e450
pub const TMT_TEXTSHADOWTYPE: PropValues = PropValues_TMT_TEXTSHADOWTYPE; // island enum // gen:8971edd87679
pub const TMT_TOCOLOR1: PropValues = PropValues_TMT_TOCOLOR1; // island enum // gen:df6a47cf9a84
pub const TMT_TOCOLOR2: PropValues = PropValues_TMT_TOCOLOR2; // island enum // gen:d2ff85260e48
pub const TMT_TOCOLOR3: PropValues = PropValues_TMT_TOCOLOR3; // island enum // gen:a273782226a6
pub const TMT_TOCOLOR4: PropValues = PropValues_TMT_TOCOLOR4; // island enum // gen:4e174db0b2e4
pub const TMT_TOCOLOR5: PropValues = PropValues_TMT_TOCOLOR5; // island enum // gen:b83e86389ea7
pub const TMT_TOHUE1: PropValues = PropValues_TMT_TOHUE1; // island enum // gen:d0d4711ba5e5
pub const TMT_TOHUE2: PropValues = PropValues_TMT_TOHUE2; // island enum // gen:36417fa007e9
pub const TMT_TOHUE3: PropValues = PropValues_TMT_TOHUE3; // island enum // gen:67008620b7e6
pub const TMT_TOHUE4: PropValues = PropValues_TMT_TOHUE4; // island enum // gen:d1b6921f87c2
pub const TMT_TOHUE5: PropValues = PropValues_TMT_TOHUE5; // island enum // gen:7a3019456231
pub const TMT_TOOLTIP: PropValues = PropValues_TMT_TOOLTIP; // island enum // gen:2f0d42b2d420
pub const TMT_TRANSPARENT: PropValues = PropValues_TMT_TRANSPARENT; // island enum // gen:dd901b5f7732
pub const TMT_TRANSPARENTCOLOR: PropValues = PropValues_TMT_TRANSPARENTCOLOR; // island enum // gen:99268ecd7c90
pub const TMT_TRUESIZESCALINGTYPE: PropValues = PropValues_TMT_TRUESIZESCALINGTYPE; // island enum // gen:b5a8c90f35d3
pub const TMT_TRUESIZESTRETCHMARK: PropValues = PropValues_TMT_TRUESIZESTRETCHMARK; // island enum // gen:a5ea706c197e
pub const TMT_UNIFORMSIZING: PropValues = PropValues_TMT_UNIFORMSIZING; // island enum // gen:f7d9feee20ad
pub const TMT_URL: PropValues = PropValues_TMT_URL; // island enum // gen:22cc84ef8a5f
pub const TMT_USERPICTURE: PropValues = PropValues_TMT_USERPICTURE; // island enum // gen:1860595445bc
pub const TMT_VALIGN: PropValues = PropValues_TMT_VALIGN; // island enum // gen:85fbe93b0ccb
pub const TMT_VERSION: PropValues = PropValues_TMT_VERSION; // island enum // gen:b46b42e06d08
pub const TMT_WIDTH: PropValues = PropValues_TMT_WIDTH; // island enum // gen:9e899eebea7b
pub const TMT_WINDOW: PropValues = PropValues_TMT_WINDOW; // island enum // gen:6d8e070cae1e
pub const TMT_WINDOWFRAME: PropValues = PropValues_TMT_WINDOWFRAME; // island enum // gen:20d2f4a36dce
pub const TMT_WINDOWTEXT: PropValues = PropValues_TMT_WINDOWTEXT; // island enum // gen:77a40348df5c
pub const TMT_XMLNAME: PropValues = PropValues_TMT_XMLNAME; // island enum // gen:a0c4e5e291e5
pub const TNP_ANIMBACKGROUND: TRAYNOTIFYPARTS = TRAYNOTIFYPARTS_TNP_ANIMBACKGROUND; // island enum // gen:9381d44d7dda
pub const TNP_BACKGROUND: TRAYNOTIFYPARTS = TRAYNOTIFYPARTS_TNP_BACKGROUND; // island enum // gen:b1a6b478350b
pub const TP_BUTTON: TOOLBARPARTS = TOOLBARPARTS_TP_BUTTON; // island enum // gen:491785380e92
pub const TP_DROPDOWNBUTTON: TOOLBARPARTS = TOOLBARPARTS_TP_DROPDOWNBUTTON; // island enum // gen:d8f058c5756b
pub const TP_SEPARATOR: TOOLBARPARTS = TOOLBARPARTS_TP_SEPARATOR; // island enum // gen:6356ec769cac
pub const TP_SEPARATORVERT: TOOLBARPARTS = TOOLBARPARTS_TP_SEPARATORVERT; // island enum // gen:14d6fe6a8e34
pub const TP_SPLITBUTTON: TOOLBARPARTS = TOOLBARPARTS_TP_SPLITBUTTON; // island enum // gen:ad67bf05fc66
pub const TP_SPLITBUTTONDROPDOWN: TOOLBARPARTS = TOOLBARPARTS_TP_SPLITBUTTONDROPDOWN; // island enum // gen:9d5a71e1cc46
pub const TREIS_DISABLED: TREEITEMSTATES = TREEITEMSTATES_TREIS_DISABLED; // island enum // gen:cb35152dacd2
pub const TREIS_HOT: TREEITEMSTATES = TREEITEMSTATES_TREIS_HOT; // island enum // gen:8499c153a34b
pub const TREIS_NORMAL: TREEITEMSTATES = TREEITEMSTATES_TREIS_NORMAL; // island enum // gen:83d242c489e8
pub const TREIS_SELECTED: TREEITEMSTATES = TREEITEMSTATES_TREIS_SELECTED; // island enum // gen:057f6d1b0b3c
pub const TREIS_SELECTEDNOTFOCUS: TREEITEMSTATES = TREEITEMSTATES_TREIS_SELECTEDNOTFOCUS; // island enum // gen:a6643e647a8f
pub const TRS_NORMAL: TRACKSTATES = TRACKSTATES_TRS_NORMAL; // island enum // gen:832a1db5299f
pub const TRVS_NORMAL: TRACKVERTSTATES = TRACKVERTSTATES_TRVS_NORMAL; // island enum // gen:d76b5f794cfe
pub const TSST_DPI: TRUESIZESCALINGTYPE = TRUESIZESCALINGTYPE_TSST_DPI; // island enum // gen:283c88ed4d38
pub const TSST_NONE: TRUESIZESCALINGTYPE = TRUESIZESCALINGTYPE_TSST_NONE; // island enum // gen:a2e652bc9f41
pub const TSST_SIZE: TRUESIZESCALINGTYPE = TRUESIZESCALINGTYPE_TSST_SIZE; // island enum // gen:15123e2db906
pub const TSS_NORMAL: TICSSTATES = TICSSTATES_TSS_NORMAL; // island enum // gen:7d43ffa4f633
pub const TST_CONTINUOUS: TEXTSHADOWTYPE = TEXTSHADOWTYPE_TST_CONTINUOUS; // island enum // gen:1b99275c6e68
pub const TST_NONE: TEXTSHADOWTYPE = TEXTSHADOWTYPE_TST_NONE; // island enum // gen:11c9303ea46c
pub const TST_SINGLE: TEXTSHADOWTYPE = TEXTSHADOWTYPE_TST_SINGLE; // island enum // gen:5bbbedd7fec1
pub const TSVS_NORMAL: TICSVERTSTATES = TICSVERTSTATES_TSVS_NORMAL; // island enum // gen:2cbbaabd1c85
pub const TS_CHECKED: TOOLBARSTATES = TOOLBARSTATES_TS_CHECKED; // island enum // gen:3d1053e5ae0d
pub const TS_DISABLED: TOOLBARSTATES = TOOLBARSTATES_TS_DISABLED; // island enum // gen:19cef0d78a22
pub const TS_DRAW: THEMESIZE = THEMESIZE_TS_DRAW; // island enum // gen:9c6a22f22452
pub const TS_HOT: TOOLBARSTATES = TOOLBARSTATES_TS_HOT; // island enum // gen:39bd18e62a3c
pub const TS_HOTCHECKED: TOOLBARSTATES = TOOLBARSTATES_TS_HOTCHECKED; // island enum // gen:44e52e95ffe1
pub const TS_MIN: THEMESIZE = THEMESIZE_TS_MIN; // island enum // gen:9609ddd76d19
pub const TS_NORMAL: TOOLBARSTATES = TOOLBARSTATES_TS_NORMAL; // island enum // gen:ad4be399f60d
pub const TS_PRESSED: TOOLBARSTATES = TOOLBARSTATES_TS_PRESSED; // island enum // gen:c2f7110a9307
pub const TS_TRUE: THEMESIZE = THEMESIZE_TS_TRUE; // island enum // gen:e4490981772b
pub const TTBS_LINK: BALLOONSTATES = BALLOONSTATES_TTBS_LINK; // island enum // gen:81fc20efdf11
pub const TTBS_NORMAL: BALLOONSTATES = BALLOONSTATES_TTBS_NORMAL; // island enum // gen:c39c06f85c8c
pub const TTCS_HOT: CLOSESTATES = CLOSESTATES_TTCS_HOT; // island enum // gen:1d99f82d6668
pub const TTCS_NORMAL: CLOSESTATES = CLOSESTATES_TTCS_NORMAL; // island enum // gen:b6a1f17376de
pub const TTCS_PRESSED: CLOSESTATES = CLOSESTATES_TTCS_PRESSED; // island enum // gen:5d5afed96926
pub const TTIBES_DISABLED: TOPTABITEMBOTHEDGESSTATES = TOPTABITEMBOTHEDGESSTATES_TTIBES_DISABLED; // island enum // gen:dbfb647e33df
pub const TTIBES_FOCUSED: TOPTABITEMBOTHEDGESSTATES = TOPTABITEMBOTHEDGESSTATES_TTIBES_FOCUSED; // island enum // gen:1b417316a6e3
pub const TTIBES_HOT: TOPTABITEMBOTHEDGESSTATES = TOPTABITEMBOTHEDGESSTATES_TTIBES_HOT; // island enum // gen:829158c2c3cf
pub const TTIBES_NORMAL: TOPTABITEMBOTHEDGESSTATES = TOPTABITEMBOTHEDGESSTATES_TTIBES_NORMAL; // island enum // gen:a8d5078bed63
pub const TTIBES_SELECTED: TOPTABITEMBOTHEDGESSTATES = TOPTABITEMBOTHEDGESSTATES_TTIBES_SELECTED; // island enum // gen:1be75763b57e
pub const TTILES_DISABLED: TOPTABITEMLEFTEDGESTATES = TOPTABITEMLEFTEDGESTATES_TTILES_DISABLED; // island enum // gen:8c024f28626d
pub const TTILES_FOCUSED: TOPTABITEMLEFTEDGESTATES = TOPTABITEMLEFTEDGESTATES_TTILES_FOCUSED; // island enum // gen:7b728074d9cb
pub const TTILES_HOT: TOPTABITEMLEFTEDGESTATES = TOPTABITEMLEFTEDGESTATES_TTILES_HOT; // island enum // gen:959b029ef95e
pub const TTILES_NORMAL: TOPTABITEMLEFTEDGESTATES = TOPTABITEMLEFTEDGESTATES_TTILES_NORMAL; // island enum // gen:fd95d89f7f37
pub const TTILES_SELECTED: TOPTABITEMLEFTEDGESTATES = TOPTABITEMLEFTEDGESTATES_TTILES_SELECTED; // island enum // gen:8fa344f19894
pub const TTIRES_DISABLED: TOPTABITEMRIGHTEDGESTATES = TOPTABITEMRIGHTEDGESTATES_TTIRES_DISABLED; // island enum // gen:9a19e18011cd
pub const TTIRES_FOCUSED: TOPTABITEMRIGHTEDGESTATES = TOPTABITEMRIGHTEDGESTATES_TTIRES_FOCUSED; // island enum // gen:97f93bddd6b0
pub const TTIRES_HOT: TOPTABITEMRIGHTEDGESTATES = TOPTABITEMRIGHTEDGESTATES_TTIRES_HOT; // island enum // gen:d9e31fe41c19
pub const TTIRES_NORMAL: TOPTABITEMRIGHTEDGESTATES = TOPTABITEMRIGHTEDGESTATES_TTIRES_NORMAL; // island enum // gen:085ef600b11e
pub const TTIRES_SELECTED: TOPTABITEMRIGHTEDGESTATES = TOPTABITEMRIGHTEDGESTATES_TTIRES_SELECTED; // island enum // gen:51dc1de87261
pub const TTIS_DISABLED: TOPTABITEMSTATES = TOPTABITEMSTATES_TTIS_DISABLED; // island enum // gen:e02c48070578
pub const TTIS_FOCUSED: TOPTABITEMSTATES = TOPTABITEMSTATES_TTIS_FOCUSED; // island enum // gen:a35a95e20c4a
pub const TTIS_HOT: TOPTABITEMSTATES = TOPTABITEMSTATES_TTIS_HOT; // island enum // gen:499cf84f5277
pub const TTIS_NORMAL: TOPTABITEMSTATES = TOPTABITEMSTATES_TTIS_NORMAL; // island enum // gen:c76da8578068
pub const TTIS_SELECTED: TOPTABITEMSTATES = TOPTABITEMSTATES_TTIS_SELECTED; // island enum // gen:dbe86fe346ae
pub const TTP_BALLOON: TOOLTIPPARTS = TOOLTIPPARTS_TTP_BALLOON; // island enum // gen:1a5a4db57822
pub const TTP_BALLOONTITLE: TOOLTIPPARTS = TOOLTIPPARTS_TTP_BALLOONTITLE; // island enum // gen:cd6e07c1ffc7
pub const TTP_CLOSE: TOOLTIPPARTS = TOOLTIPPARTS_TTP_CLOSE; // island enum // gen:f0c557010294
pub const TTP_STANDARD: TOOLTIPPARTS = TOOLTIPPARTS_TTP_STANDARD; // island enum // gen:ea27763acb11
pub const TTP_STANDARDTITLE: TOOLTIPPARTS = TOOLTIPPARTS_TTP_STANDARDTITLE; // island enum // gen:bd2cad4997f3
pub const TTSS_LINK: STANDARDSTATES = STANDARDSTATES_TTSS_LINK; // island enum // gen:a6e79a4e6c31
pub const TTSS_NORMAL: STANDARDSTATES = STANDARDSTATES_TTSS_NORMAL; // island enum // gen:7087a0fcf1b4
pub const TUBS_DISABLED: THUMBBOTTOMSTATES = THUMBBOTTOMSTATES_TUBS_DISABLED; // island enum // gen:b4558666f39f
pub const TUBS_FOCUSED: THUMBBOTTOMSTATES = THUMBBOTTOMSTATES_TUBS_FOCUSED; // island enum // gen:f7bfb377efeb
pub const TUBS_HOT: THUMBBOTTOMSTATES = THUMBBOTTOMSTATES_TUBS_HOT; // island enum // gen:e551448f7784
pub const TUBS_NORMAL: THUMBBOTTOMSTATES = THUMBBOTTOMSTATES_TUBS_NORMAL; // island enum // gen:9dbd8bffb466
pub const TUBS_PRESSED: THUMBBOTTOMSTATES = THUMBBOTTOMSTATES_TUBS_PRESSED; // island enum // gen:1df203f463fc
pub const TUS_DISABLED: THUMBSTATES = THUMBSTATES_TUS_DISABLED; // island enum // gen:2d81a82e5cae
pub const TUS_FOCUSED: THUMBSTATES = THUMBSTATES_TUS_FOCUSED; // island enum // gen:18fececa3b87
pub const TUS_HOT: THUMBSTATES = THUMBSTATES_TUS_HOT; // island enum // gen:9ea077a255e0
pub const TUS_NORMAL: THUMBSTATES = THUMBSTATES_TUS_NORMAL; // island enum // gen:5305aef85a15
pub const TUS_PRESSED: THUMBSTATES = THUMBSTATES_TUS_PRESSED; // island enum // gen:5d1e03a6cec7
pub const TUTS_DISABLED: THUMBTOPSTATES = THUMBTOPSTATES_TUTS_DISABLED; // island enum // gen:1a7af7724517
pub const TUTS_FOCUSED: THUMBTOPSTATES = THUMBTOPSTATES_TUTS_FOCUSED; // island enum // gen:6faf8011c1e6
pub const TUTS_HOT: THUMBTOPSTATES = THUMBTOPSTATES_TUTS_HOT; // island enum // gen:413ccede5b8f
pub const TUTS_NORMAL: THUMBTOPSTATES = THUMBTOPSTATES_TUTS_NORMAL; // island enum // gen:37c3d095b37b
pub const TUTS_PRESSED: THUMBTOPSTATES = THUMBTOPSTATES_TUTS_PRESSED; // island enum // gen:823d3d59e4ad
pub const TUVLS_DISABLED: THUMBLEFTSTATES = THUMBLEFTSTATES_TUVLS_DISABLED; // island enum // gen:89786ea0280f
pub const TUVLS_FOCUSED: THUMBLEFTSTATES = THUMBLEFTSTATES_TUVLS_FOCUSED; // island enum // gen:3fcba6b8d680
pub const TUVLS_HOT: THUMBLEFTSTATES = THUMBLEFTSTATES_TUVLS_HOT; // island enum // gen:9155c8c9766c
pub const TUVLS_NORMAL: THUMBLEFTSTATES = THUMBLEFTSTATES_TUVLS_NORMAL; // island enum // gen:c2939547df57
pub const TUVLS_PRESSED: THUMBLEFTSTATES = THUMBLEFTSTATES_TUVLS_PRESSED; // island enum // gen:be10c430d78f
pub const TUVRS_DISABLED: THUMBRIGHTSTATES = THUMBRIGHTSTATES_TUVRS_DISABLED; // island enum // gen:b3d1eef13f94
pub const TUVRS_FOCUSED: THUMBRIGHTSTATES = THUMBRIGHTSTATES_TUVRS_FOCUSED; // island enum // gen:e53ac4270597
pub const TUVRS_HOT: THUMBRIGHTSTATES = THUMBRIGHTSTATES_TUVRS_HOT; // island enum // gen:bf9fd6d37e5f
pub const TUVRS_NORMAL: THUMBRIGHTSTATES = THUMBRIGHTSTATES_TUVRS_NORMAL; // island enum // gen:2fb1fa2a6b09
pub const TUVRS_PRESSED: THUMBRIGHTSTATES = THUMBRIGHTSTATES_TUVRS_PRESSED; // island enum // gen:24853716d697
pub const TUVS_DISABLED: THUMBVERTSTATES = THUMBVERTSTATES_TUVS_DISABLED; // island enum // gen:e8591a99187a
pub const TUVS_FOCUSED: THUMBVERTSTATES = THUMBVERTSTATES_TUVS_FOCUSED; // island enum // gen:4a07c799533f
pub const TUVS_HOT: THUMBVERTSTATES = THUMBVERTSTATES_TUVS_HOT; // island enum // gen:97a8f8b8bfac
pub const TUVS_NORMAL: THUMBVERTSTATES = THUMBVERTSTATES_TUVS_NORMAL; // island enum // gen:a9257030e49e
pub const TUVS_PRESSED: THUMBVERTSTATES = THUMBVERTSTATES_TUVS_PRESSED; // island enum // gen:62e62e1d7467
pub const TVP_BRANCH: TREEVIEWPARTS = TREEVIEWPARTS_TVP_BRANCH; // island enum // gen:a13c8d979a2b
pub const TVP_GLYPH: TREEVIEWPARTS = TREEVIEWPARTS_TVP_GLYPH; // island enum // gen:8bed797d9575
pub const TVP_TREEITEM: TREEVIEWPARTS = TREEVIEWPARTS_TVP_TREEITEM; // island enum // gen:26588ef9f580
pub const UPHZS_DISABLED: UPHORZSTATES = UPHORZSTATES_UPHZS_DISABLED; // island enum // gen:0ba54b4e43cb
pub const UPHZS_HOT: UPHORZSTATES = UPHORZSTATES_UPHZS_HOT; // island enum // gen:7298dfb50599
pub const UPHZS_NORMAL: UPHORZSTATES = UPHORZSTATES_UPHZS_NORMAL; // island enum // gen:9241c62699d6
pub const UPHZS_PRESSED: UPHORZSTATES = UPHORZSTATES_UPHZS_PRESSED; // island enum // gen:e48690e54b1c
pub const UPS_DISABLED: UPSTATES = UPSTATES_UPS_DISABLED; // island enum // gen:64621968c74a
pub const UPS_HOT: UPSTATES = UPSTATES_UPS_HOT; // island enum // gen:38762e39d46e
pub const UPS_NORMAL: UPSTATES = UPSTATES_UPS_NORMAL; // island enum // gen:f5626ad0d675
pub const UPS_PRESSED: UPSTATES = UPSTATES_UPS_PRESSED; // island enum // gen:e40a585d69a8
pub const VA_BOTTOM: VALIGN = VALIGN_VA_BOTTOM; // island enum // gen:76fc3dd6805e
pub const VA_CENTER: VALIGN = VALIGN_VA_CENTER; // island enum // gen:7558743eded2
pub const VA_TOP: VALIGN = VALIGN_VA_TOP; // island enum // gen:0397e69d2b2c
pub const VSS_DISABLED: VERTSCROLLSTATES = VERTSCROLLSTATES_VSS_DISABLED; // island enum // gen:81957e90f736
pub const VSS_HOT: VERTSCROLLSTATES = VERTSCROLLSTATES_VSS_HOT; // island enum // gen:d357f2b6d32d
pub const VSS_NORMAL: VERTSCROLLSTATES = VERTSCROLLSTATES_VSS_NORMAL; // island enum // gen:56386eda972f
pub const VSS_PUSHED: VERTSCROLLSTATES = VERTSCROLLSTATES_VSS_PUSHED; // island enum // gen:fa775219cca6
pub const VTS_DISABLED: VERTTHUMBSTATES = VERTTHUMBSTATES_VTS_DISABLED; // island enum // gen:e77e8f5058d0
pub const VTS_HOT: VERTTHUMBSTATES = VERTTHUMBSTATES_VTS_HOT; // island enum // gen:20025ac67a05
pub const VTS_NORMAL: VERTTHUMBSTATES = VERTTHUMBSTATES_VTS_NORMAL; // island enum // gen:04f08a2d5be8
pub const VTS_PUSHED: VERTTHUMBSTATES = VERTTHUMBSTATES_VTS_PUSHED; // island enum // gen:132f4afe171b
pub const WP_CAPTION: WINDOWPARTS = WINDOWPARTS_WP_CAPTION; // island enum // gen:fb3f2682649f
pub const WP_CAPTIONSIZINGTEMPLATE: WINDOWPARTS = WINDOWPARTS_WP_CAPTIONSIZINGTEMPLATE; // island enum // gen:33184c96dd2b
pub const WP_CLOSEBUTTON: WINDOWPARTS = WINDOWPARTS_WP_CLOSEBUTTON; // island enum // gen:e18cc9a1bae1
pub const WP_DIALOG: WINDOWPARTS = WINDOWPARTS_WP_DIALOG; // island enum // gen:8f1a352c104e
pub const WP_FRAMEBOTTOM: WINDOWPARTS = WINDOWPARTS_WP_FRAMEBOTTOM; // island enum // gen:9b6860df9735
pub const WP_FRAMEBOTTOMSIZINGTEMPLATE: WINDOWPARTS = WINDOWPARTS_WP_FRAMEBOTTOMSIZINGTEMPLATE; // island enum // gen:602ac753beec
pub const WP_FRAMELEFT: WINDOWPARTS = WINDOWPARTS_WP_FRAMELEFT; // island enum // gen:f7d89d43b1ce
pub const WP_FRAMELEFTSIZINGTEMPLATE: WINDOWPARTS = WINDOWPARTS_WP_FRAMELEFTSIZINGTEMPLATE; // island enum // gen:b49981372701
pub const WP_FRAMERIGHT: WINDOWPARTS = WINDOWPARTS_WP_FRAMERIGHT; // island enum // gen:1f8702ed73cf
pub const WP_FRAMERIGHTSIZINGTEMPLATE: WINDOWPARTS = WINDOWPARTS_WP_FRAMERIGHTSIZINGTEMPLATE; // island enum // gen:61218757aff7
pub const WP_HELPBUTTON: WINDOWPARTS = WINDOWPARTS_WP_HELPBUTTON; // island enum // gen:b03146e870f7
pub const WP_HORZSCROLL: WINDOWPARTS = WINDOWPARTS_WP_HORZSCROLL; // island enum // gen:b155d41a06ac
pub const WP_HORZTHUMB: WINDOWPARTS = WINDOWPARTS_WP_HORZTHUMB; // island enum // gen:c1941e23011e
pub const WP_MAXBUTTON: WINDOWPARTS = WINDOWPARTS_WP_MAXBUTTON; // island enum // gen:cef4a2143f93
pub const WP_MAXCAPTION: WINDOWPARTS = WINDOWPARTS_WP_MAXCAPTION; // island enum // gen:a2e642a51868
pub const WP_MDICLOSEBUTTON: WINDOWPARTS = WINDOWPARTS_WP_MDICLOSEBUTTON; // island enum // gen:e9adf31daf5c
pub const WP_MDIHELPBUTTON: WINDOWPARTS = WINDOWPARTS_WP_MDIHELPBUTTON; // island enum // gen:74d372a0ce0b
pub const WP_MDIMINBUTTON: WINDOWPARTS = WINDOWPARTS_WP_MDIMINBUTTON; // island enum // gen:87080d8ded60
pub const WP_MDIRESTOREBUTTON: WINDOWPARTS = WINDOWPARTS_WP_MDIRESTOREBUTTON; // island enum // gen:5e3ffe324da8
pub const WP_MDISYSBUTTON: WINDOWPARTS = WINDOWPARTS_WP_MDISYSBUTTON; // island enum // gen:02a681372394
pub const WP_MINBUTTON: WINDOWPARTS = WINDOWPARTS_WP_MINBUTTON; // island enum // gen:80736cdc412b
pub const WP_MINCAPTION: WINDOWPARTS = WINDOWPARTS_WP_MINCAPTION; // island enum // gen:aa0fec5d907d
pub const WP_RESTOREBUTTON: WINDOWPARTS = WINDOWPARTS_WP_RESTOREBUTTON; // island enum // gen:a7afe1f38f2d
pub const WP_SMALLCAPTION: WINDOWPARTS = WINDOWPARTS_WP_SMALLCAPTION; // island enum // gen:65b0c32c8cf8
pub const WP_SMALLCAPTIONSIZINGTEMPLATE: WINDOWPARTS = WINDOWPARTS_WP_SMALLCAPTIONSIZINGTEMPLATE; // island enum // gen:15d4483e64c2
pub const WP_SMALLCLOSEBUTTON: WINDOWPARTS = WINDOWPARTS_WP_SMALLCLOSEBUTTON; // island enum // gen:609043b243f0
pub const WP_SMALLFRAMEBOTTOM: WINDOWPARTS = WINDOWPARTS_WP_SMALLFRAMEBOTTOM; // island enum // gen:86c990b259f5
pub const WP_SMALLFRAMEBOTTOMSIZINGTEMPLATE: WINDOWPARTS = WINDOWPARTS_WP_SMALLFRAMEBOTTOMSIZINGTEMPLATE; // island enum // gen:ff81b80a0bbd
pub const WP_SMALLFRAMELEFT: WINDOWPARTS = WINDOWPARTS_WP_SMALLFRAMELEFT; // island enum // gen:934ee8a50e19
pub const WP_SMALLFRAMELEFTSIZINGTEMPLATE: WINDOWPARTS = WINDOWPARTS_WP_SMALLFRAMELEFTSIZINGTEMPLATE; // island enum // gen:75138d56f76d
pub const WP_SMALLFRAMERIGHT: WINDOWPARTS = WINDOWPARTS_WP_SMALLFRAMERIGHT; // island enum // gen:71c2f2bfc4f6
pub const WP_SMALLFRAMERIGHTSIZINGTEMPLATE: WINDOWPARTS = WINDOWPARTS_WP_SMALLFRAMERIGHTSIZINGTEMPLATE; // island enum // gen:91778f27e764
pub const WP_SMALLMAXCAPTION: WINDOWPARTS = WINDOWPARTS_WP_SMALLMAXCAPTION; // island enum // gen:231065873a6b
pub const WP_SMALLMINCAPTION: WINDOWPARTS = WINDOWPARTS_WP_SMALLMINCAPTION; // island enum // gen:702fc6446ee7
pub const WP_SYSBUTTON: WINDOWPARTS = WINDOWPARTS_WP_SYSBUTTON; // island enum // gen:749ce1666441
pub const WP_VERTSCROLL: WINDOWPARTS = WINDOWPARTS_WP_VERTSCROLL; // island enum // gen:b9563494f3c9
pub const WP_VERTTHUMB: WINDOWPARTS = WINDOWPARTS_WP_VERTTHUMB; // island enum // gen:2c7d44830aa0
pub const _MAX_DIR: u32 = 256; // msvcrt-sys/src/bindgen_amd64.rs // gen:1865c22eb736
pub const _MAX_DRIVE: u32 = 3; // msvcrt-sys/src/bindgen_amd64.rs // gen:5d597626742a
pub const _MAX_EXT: u32 = 256; // msvcrt-sys/src/bindgen_amd64.rs // gen:b8c3dc018d1b
pub const _MAX_FNAME: u32 = 256; // msvcrt-sys/src/bindgen_amd64.rs // gen:eb6a01638417
pub const _MAX_PATH: u32 = 260; // comp-rust/src/prelude.rs // gen:6a7f5af9007f
pub const __WINE_DBCL_FIXME: __wine_debug_class = 0; // comctl32-rust/src/prelude.rs // gen:2780c6213b17
pub const __WINE_DBCL_TRACE: __wine_debug_class = 3; // activeds-rust/src/prelude.rs // gen:845fcd2ce5ae
pub const uahLoadInit: _UAPIHK = _UAPIHK_uahLoadInit; // island enum // gen:05f50a34ca91
extern "C" {
    pub fn _wsplitpath(path: *const u16, drive: *mut u16, dir: *mut u16, fname: *mut u16, ext: *mut u16) -> (); // cnt-rust/src/cabi/generated.rs // gen:1d4f4fc0dd2e
    pub fn abs(x: i32) -> i32; // charmap-rust/src/prelude.rs // gen:0d23679e353a
    pub fn isspace(c: i32) -> i32; // cnt-ctype/src/lib.rs // gen:bd320cdfba63
    pub fn ros_dbg_log( cls: ::core::ffi::c_uint, ch: *mut __wine_debug_channel, file: *const ::core::ffi::c_char, func: *const ::core::ffi::c_char, line: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ... ) -> ::core::ffi::c_int; // winegdi-rust/src/types_i386.rs // gen:3291f684b033
    pub fn sscanf(s: *const i8, fmt: *const i8, ...) -> i32; // arp-rust/src/prelude.rs // gen:449a48721d25
    pub fn wcscmp(a: *const u16, b: *const u16) -> c_int; // apphelp-rust/src/prelude.rs // gen:6f1e26b8a292
    pub fn wcsncpy(d: *mut u16, s: *const u16, n: usize) -> *mut u16; // charmap-rust/src/prelude.rs // gen:6d9b5405546b
    pub fn wsprintfW(arg1: LPWSTR, arg2: LPCWSTR, ...) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:4bffac11aa02
}
extern "system" {
    pub fn AddAtomW(arg1: LPCWSTR) -> ATOM; // aclui-rust/src/types_i386.rs // gen:3ff4cb03b37a
    pub fn AdjustWindowRectEx(arg1: LPRECT, arg2: DWORD, arg3: BOOL, arg4: DWORD) -> BOOL; // aclui-rust/src/types_i386.rs // gen:a8f999718935
    pub fn BitBlt( hdcDest: HDC, xDest: INT, yDest: INT, cxDest: INT, cyDest: INT, hdcSrc: HDC, xSrc: INT, ySrc: INT, dwRop: DWORD, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:6e151f759486
    pub fn CallMsgFilterW(arg1: LPMSG, arg2: INT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:4c30caf75d9d
    pub fn ClientToScreen(arg1: HWND, arg2: LPPOINT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:c97a37b41925
    pub fn CombineRgn( hrgnDest: HRGN, hrgnSrc1: HRGN, hrgnSrc2: HRGN, fnCombineMode: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:feb3c6425366
    pub fn CompareStringW( Locale: LCID, dwCmpFlags: DWORD, lpString1: LPCWSTR, cchCount1: ::core::ffi::c_int, lpString2: LPCWSTR, cchCount2: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:56e947675cd0
    pub fn CopyRect(arg1: LPRECT, arg2: LPCRECT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:be423d627262
    pub fn CreateCompatibleBitmap(hdc: HDC, cx: INT, cy: INT) -> HBITMAP; // aclui-rust/src/types_i386.rs // gen:5b439b6d8159
    pub fn CreateCompatibleDC(hdc: HDC) -> HDC; // aclui-rust/src/types_i386.rs // gen:791328af02e4
    pub fn CreateDIBSection( hdc: HDC, pbmi: *const BITMAPINFO, usage: UINT, ppvBits: *mut *mut ::core::ffi::c_void, hSection: HANDLE, offset: DWORD, ) -> HBITMAP; // aclui-rust/src/types_i386.rs // gen:f98efd08b26f
    pub fn CreateFontIndirectW(arg1: *const LOGFONTW) -> HFONT; // aclui-rust/src/types_i386.rs // gen:6613fc3d512a
    pub fn CreatePatternBrush(arg1: HBITMAP) -> HBRUSH; // aclui-rust/src/types_i386.rs // gen:343e2c4eb14c
    pub fn CreatePen(arg1: ::core::ffi::c_int, arg2: ::core::ffi::c_int, arg3: COLORREF) -> HPEN; // aclui-rust/src/types_i386.rs // gen:11217e7ea3e1
    pub fn CreateRectRgn( arg1: ::core::ffi::c_int, arg2: ::core::ffi::c_int, arg3: ::core::ffi::c_int, arg4: ::core::ffi::c_int, ) -> HRGN; // aclui-rust/src/types_i386.rs // gen:c0a65bdcc8c6
    pub fn CreateRectRgnIndirect(arg1: LPCRECT) -> HRGN; // aclui-rust/src/types_i386.rs // gen:7bbf35bcadff
    pub fn CreateSolidBrush(arg1: COLORREF) -> HBRUSH; // aclui-rust/src/types_i386.rs // gen:d5d302ae374f
    pub fn CreateWindowExW( dwExStyle: DWORD, lpClassName: LPCWSTR, lpWindowName: LPCWSTR, dwStyle: DWORD, X: ::core::ffi::c_int, Y: ::core::ffi::c_int, nWidth: ::core::ffi::c_int, nHeight: ::core::ffi::c_int, hWndParent: HWND, hMenu: HMENU, hInstance: HINSTANCE, lpParam: LPVOID, ) -> HWND; // aclui-rust/src/types_i386.rs // gen:13b93f968a36
    pub fn DefWindowProcW(arg1: HWND, arg2: UINT, arg3: WPARAM, arg4: LPARAM) -> LRESULT; // aclui-rust/src/types_i386.rs // gen:aca94375b75d
    pub fn DeleteAtom(arg1: ATOM) -> ATOM; // aclui-rust/src/types_i386.rs // gen:5e82e3a0a59c
    pub fn DeleteDC(arg1: HDC) -> BOOL; // aclui-rust/src/types_i386.rs // gen:879520c6bc24
    pub fn DeleteObject(arg1: HGDIOBJ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:000f9d795415
    pub fn DestroyWindow(arg1: HWND) -> BOOL; // aclui-rust/src/types_i386.rs // gen:b6137cacf702
    pub fn DisableThreadLibraryCalls(arg1: HMODULE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:111127023c7f
    pub fn DispatchMessageW(arg1: *const MSG) -> LRESULT; // aclui-rust/src/types_i386.rs // gen:a39094df6b0b
    pub fn DrawEdge(arg1: HDC, arg2: LPRECT, arg3: UINT, arg4: UINT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:8f7568b73769
    pub fn DrawIconEx( arg1: HDC, arg2: ::core::ffi::c_int, arg3: ::core::ffi::c_int, arg4: HICON, arg5: ::core::ffi::c_int, arg6: ::core::ffi::c_int, arg7: UINT, arg8: HBRUSH, arg9: UINT, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:19bb2dbf9580
    pub fn DrawTextW( hdc: HDC, lpchText: LPCWSTR, cchText: ::core::ffi::c_int, lprc: LPRECT, format: UINT, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:7aafb2c6f792
    pub fn EnableScrollBar(arg1: HWND, arg2: UINT, arg3: UINT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:1a28b5e40c6a
    pub fn EnumChildWindows(arg1: HWND, arg2: WNDENUMPROC, arg3: LPARAM) -> BOOL; // aclui-rust/src/types_i386.rs // gen:15c6f8ba6002
    pub fn EnumPropsExW(arg1: HWND, arg2: PROPENUMPROCEXW, lParam: LPARAM) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:1f1365815238
    pub fn EnumWindows(lpEnumFunc: WNDENUMPROC, lParam: LPARAM) -> BOOL; // aclui-rust/src/types_i386.rs // gen:5f83927fc162
    pub fn ExpandEnvironmentStringsW(arg1: LPCWSTR, arg2: LPWSTR, arg3: DWORD) -> DWORD; // aclui-rust/src/types_i386.rs // gen:5d86047a10cc
    pub fn ExtCreateRegion(lpx: *const XFORM, nCount: DWORD, lpData: *const RGNDATA) -> HRGN; // aclui-rust/src/types_i386.rs // gen:778d58a60911
    pub fn FillRect(arg1: HDC, arg2: LPCRECT, arg3: HBRUSH) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:b5824b2fd432
    pub fn FindClose(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:0f80793a5268
    pub fn FindFirstFileW(arg1: LPCWSTR, arg2: LPWIN32_FIND_DATAW) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:08dcd32fadea
    pub fn FindNextFileW(arg1: HANDLE, arg2: LPWIN32_FIND_DATAW) -> BOOL; // aclui-rust/src/types_i386.rs // gen:1a65a8f74265
    pub fn FindResourceW(arg1: HMODULE, arg2: LPCWSTR, arg3: LPCWSTR) -> HRSRC; // aclui-rust/src/types_i386.rs // gen:dfe1c91ccd15
    pub fn FormatMessageW( dwFlags: DWORD, lpSource: LPCVOID, dwMessageId: DWORD, dwLanguageId: DWORD, lpBuffer: LPWSTR, nSize: DWORD, Arguments: *mut va_list, ) -> DWORD; // aclui-rust/src/types_i386.rs // gen:a7412a9e388e
    pub fn FreeLibrary(arg1: HMODULE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:fcc80d36382e
    pub fn GdiDrawStream(dc: HDC, l: ULONG, pDS: PGDI_DRAW_STREAM) -> BOOL; // fontext-rust/src/types_i386.rs // gen:2aa40b7b7eb8
    pub fn GetAncestor(arg1: HWND, arg2: UINT) -> HWND; // aclui-rust/src/types_i386.rs // gen:15ff8f922c6e
    pub fn GetAtomNameW(nAtom: ATOM, lpBuffer: LPWSTR, nSize: ::core::ffi::c_int) -> UINT; // aclui-rust/src/types_i386.rs // gen:df6846310015
    pub fn GetCapture() -> HWND; // aclui-rust/src/types_i386.rs // gen:6003369a157a
    #[cfg_attr(target_arch = "x86", link_name = "GetClassLongW")]
    pub fn GetClassLongPtrW(hWnd: HWND, nIndex: i32) -> ULONG_PTR; // rapps-rust/src/prelude.rs // gen:6e8cc185b0e2
    pub fn GetClassNameW( hWnd: HWND, lpClassName: LPWSTR, nMaxCount: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:3686ab1265e3
    pub fn GetClientRect(arg1: HWND, arg2: LPRECT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:ef10fc0cc6f5
    pub fn GetClipRgn(arg1: HDC, arg2: HRGN) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:f1bea2ca490a
    pub fn GetCurrentProcessId() -> DWORD; // aclui-rust/src/types_i386.rs // gen:5381fab34a2f
    pub fn GetDC(arg1: HWND) -> HDC; // aclui-rust/src/types_i386.rs // gen:39c5b894d19a
    pub fn GetDCEx(arg1: HWND, arg2: HRGN, arg3: DWORD) -> HDC; // aclui-rust/src/types_i386.rs // gen:c98bd9210ebb
    pub fn GetDesktopWindow() -> HWND; // aclui-rust/src/types_i386.rs // gen:dec8495c75ca
    pub fn GetDeviceCaps(arg1: HDC, arg2: ::core::ffi::c_int) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:6d490a0cfd9b
    pub fn GetFocus() -> HWND; // aclui-rust/src/types_i386.rs // gen:000a8244204a
    pub fn GetForegroundWindow() -> HWND; // aclui-rust/src/types_i386.rs // gen:e7b5ca97e8ff
    pub fn GetFullPathNameW(arg1: LPCWSTR, arg2: DWORD, arg3: LPWSTR, arg4: *mut LPWSTR) -> DWORD; // aclui-rust/src/types_i386.rs // gen:496f60eb8c23
    pub fn GetLastError() -> DWORD; // aclui-rust/src/types_i386.rs // gen:50e246193424
    pub fn GetMenu(arg1: HWND) -> HMENU; // aclui-rust/src/types_i386.rs // gen:89b364e05d75
    pub fn GetMenuState(arg1: HMENU, arg2: UINT, arg3: UINT) -> UINT; // aclui-rust/src/types_i386.rs // gen:4ecbd5d39784
    pub fn GetMessageW(arg1: LPMSG, arg2: HWND, arg3: UINT, arg4: UINT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:2b769d30b290
    pub fn GetModuleFileNameW(hModule: HINSTANCE, lpFilename: LPWSTR, nSize: DWORD) -> DWORD; // aclui-rust/src/types_i386.rs // gen:43bdbe105f12
    pub fn GetModuleHandleW(arg1: LPCWSTR) -> HMODULE; // aclui-rust/src/types_i386.rs // gen:be8cca7cb13f
    pub fn GetObjectW(h: HANDLE, c: ::core::ffi::c_int, pv: LPVOID) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:aec63b366473
    pub fn GetParent(arg1: HWND) -> HWND; // aclui-rust/src/types_i386.rs // gen:b32eec491703
    pub fn GetProcAddress(arg1: HINSTANCE, arg2: LPCSTR) -> FARPROC; // aclui-rust/src/types_i386.rs // gen:2f213353c565
    pub fn GetProcessHeap() -> HANDLE; // aclui-rust/src/types_i386.rs // gen:8b50fa1e44f3
    pub fn GetPropW(arg1: HWND, arg2: LPCWSTR) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:cfdf49a723d0
    pub fn GetScrollBarInfo(arg1: HWND, arg2: LONG, arg3: PSCROLLBARINFO) -> BOOL; // aclui-rust/src/types_i386.rs // gen:56df17fab687
    pub fn GetScrollInfo(arg1: HWND, arg2: ::core::ffi::c_int, arg3: LPSCROLLINFO) -> BOOL; // aclui-rust/src/types_i386.rs // gen:40875ca60636
    pub fn GetStockObject(arg1: ::core::ffi::c_int) -> HGDIOBJ; // aclui-rust/src/types_i386.rs // gen:8772d4db357e
    pub fn GetSysColor(arg1: ::core::ffi::c_int) -> DWORD; // aclui-rust/src/types_i386.rs // gen:c9941b9f7982
    pub fn GetSysColorBrush(arg1: ::core::ffi::c_int) -> HBRUSH; // aclui-rust/src/types_i386.rs // gen:eadd433c79a8
    pub fn GetSystemMenu(arg1: HWND, arg2: BOOL) -> HMENU; // aclui-rust/src/types_i386.rs // gen:cdf8304385a9
    pub fn GetSystemMetrics(arg1: ::core::ffi::c_int) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:33a0dab07dca
    pub fn GetTextColor(arg1: HDC) -> COLORREF; // aclui-rust/src/types_i386.rs // gen:a6ca70c20c1b
    pub fn GetTextMetricsW(arg1: HDC, arg2: LPTEXTMETRICW) -> BOOL; // aclui-rust/src/types_i386.rs // gen:8da3730fd8d4
    pub fn GetUserDefaultUILanguage() -> LANGID; // desk-rust/src/types_i386.rs // gen:0a7a5ee21a72
    pub fn GetWindowInfo(arg1: HWND, arg2: PWINDOWINFO) -> BOOL; // aclui-rust/src/types_i386.rs // gen:d16556d9e437
    pub fn GetWindowLongW(arg1: HWND, arg2: ::core::ffi::c_int) -> LONG; // aclui-rust/src/types_i386.rs // gen:f8e45f883779
    pub fn GetWindowRect(arg1: HWND, arg2: LPRECT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:c643e52829aa
    pub fn GetWindowThreadProcessId(hWnd: HWND, lpdwProcessId: PDWORD) -> DWORD; // aclui-rust/src/types_i386.rs // gen:6e6ec69d00ea
    pub fn GlobalAddAtomW(arg1: LPCWSTR) -> ATOM; // aclui-rust/src/types_i386.rs // gen:c8fc7f473e17
    pub fn GlobalGetAtomNameW(nAtom: ATOM, lpBuffer: LPWSTR, nSize: ::core::ffi::c_int) -> UINT; // aclui-rust/src/types_i386.rs // gen:d0e0c16dac9e
    pub fn GradientFill( hdc: HDC, pVertex: PTRIVERTEX, nVertex: ULONG, pMesh: PVOID, nMesh: ULONG, ulMode: ULONG, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:c83dfb999624
    pub fn HeapAlloc(arg1: HANDLE, arg2: DWORD, arg3: SIZE_T) -> PVOID; // aclui-rust/src/types_i386.rs // gen:3aaa7317691b
    pub fn HeapFree(arg1: HANDLE, arg2: DWORD, arg3: PVOID) -> BOOL; // aclui-rust/src/types_i386.rs // gen:cd40b76d9b6b
    pub fn HeapReAlloc(arg1: HANDLE, arg2: DWORD, arg3: PVOID, arg4: SIZE_T) -> PVOID; // aclui-rust/src/types_i386.rs // gen:13245079d396
    pub fn HideCaret(arg1: HWND) -> BOOL; // aclui-rust/src/types_i386.rs // gen:38680f3832e6
    pub fn InflateRect(arg1: LPRECT, arg2: ::core::ffi::c_int, arg3: ::core::ffi::c_int) -> BOOL; // aclui-rust/src/types_i386.rs // gen:9abd4088e245
    pub fn InternalGetWindowText( hWnd: HWND, pString: LPWSTR, cchMaxCount: ::core::ffi::c_int, ) -> INT; // aclui-rust/src/types_i386.rs // gen:40c2edc11837
    pub fn IntersectClipRect( arg1: HDC, arg2: ::core::ffi::c_int, arg3: ::core::ffi::c_int, arg4: ::core::ffi::c_int, arg5: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:263f1f33c87c
    pub fn IsBadReadPtr(arg1: *const ::core::ffi::c_void, arg2: UINT_PTR) -> BOOL; // aclui-rust/src/types_i386.rs // gen:8480f7ee53e5
    pub fn IsChild(arg1: HWND, arg2: HWND) -> BOOL; // aclui-rust/src/types_i386.rs // gen:9e5d054d1c63
    pub fn IsRectEmpty(arg1: LPCRECT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:56044909b2d0
    pub fn IsWindow(arg1: HWND) -> BOOL; // aclui-rust/src/types_i386.rs // gen:40af86961eab
    pub fn KillSystemTimer(arg1: HWND, arg2: UINT_PTR) -> BOOL; // aclui-rust/src/types_i386.rs // gen:1c1f1a359ba1
    pub fn LineTo(arg1: HDC, arg2: ::core::ffi::c_int, arg3: ::core::ffi::c_int) -> BOOL; // aclui-rust/src/types_i386.rs // gen:2ca41db96a19
    pub fn LoadIconW(hInstance: HINSTANCE, lpIconName: LPCWSTR) -> HICON; // aclui-rust/src/types_i386.rs // gen:188f1eee97bb
    pub fn LoadImageW( hInst: HINSTANCE, name: LPCWSTR, type_: UINT, cx: ::core::ffi::c_int, cy: ::core::ffi::c_int, fuLoad: UINT, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:b8f760afa374
    pub fn LoadLibraryExW(arg1: LPCWSTR, arg2: HANDLE, arg3: DWORD) -> HINSTANCE; // aclui-rust/src/types_i386.rs // gen:04330743bd1e
    pub fn LoadLibraryW(arg1: LPCWSTR) -> HINSTANCE; // aclui-rust/src/types_i386.rs // gen:5bdbdeebfcb7
    pub fn LoadResource(arg1: HINSTANCE, arg2: HRSRC) -> HGLOBAL; // aclui-rust/src/types_i386.rs // gen:d8e6509045a9
    pub fn LoadStringW( hInstance: HINSTANCE, uID: UINT, lpBuffer: LPWSTR, cchBufferMax: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:cb1bdfb02278
    pub fn LocalAlloc(arg1: UINT, arg2: SIZE_T) -> HLOCAL; // aclui-rust/src/types_i386.rs // gen:68642d9620a9
    pub fn LocalFree(arg1: HLOCAL) -> HLOCAL; // aclui-rust/src/types_i386.rs // gen:7fcc067b765c
    pub fn MapWindowPoints( hWndFrom: HWND, hWndTo: HWND, lpPoints: LPPOINT, cPoints: UINT, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:9c84986486a6
    pub fn MoveToEx( arg1: HDC, arg2: ::core::ffi::c_int, arg3: ::core::ffi::c_int, arg4: LPPOINT, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:efb447b179a8
    pub fn MulDiv( arg1: ::core::ffi::c_int, arg2: ::core::ffi::c_int, arg3: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:eaeee7dbe282
    pub fn OffsetRect(arg1: LPRECT, arg2: ::core::ffi::c_int, arg3: ::core::ffi::c_int) -> BOOL; // aclui-rust/src/types_i386.rs // gen:268f21e4edae
    pub fn OffsetViewportOrgEx( arg1: HDC, arg2: ::core::ffi::c_int, arg3: ::core::ffi::c_int, arg4: LPPOINT, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:c41f18c06b95
    pub fn PatBlt( arg1: HDC, arg2: ::core::ffi::c_int, arg3: ::core::ffi::c_int, arg4: ::core::ffi::c_int, arg5: ::core::ffi::c_int, arg6: DWORD, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:77de93b1ebf2
    pub fn Polygon(hdc: HDC, apt: *const POINT, cpt: ::core::ffi::c_int) -> BOOL; // aclui-rust/src/types_i386.rs // gen:eec0b180d1a0
    pub fn Polyline(hdc: HDC, apt: *const POINT, cpt: ::core::ffi::c_int) -> BOOL; // aclui-rust/src/types_i386.rs // gen:43f22f988c02
    pub fn PtInRect(arg1: LPCRECT, arg2: POINT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:a30b09acfd34
    pub fn RegCloseKey(hKey: HKEY) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:d83c13224bef
    pub fn RegCreateKeyExW( hKey: HKEY, lpSubKey: LPCWSTR, Reserved: DWORD, lpClass: LPWSTR, dwOptions: DWORD, samDesired: REGSAM, lpSecurityAttributes: LPSECURITY_ATTRIBUTES, phkResult: PHKEY, lpdwDisposition: PDWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:987a8cb30309
    pub fn RegCreateKeyW(hKey: HKEY, lpSubKey: LPCWSTR, phkResult: PHKEY) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:d7a8638de5e7
    pub fn RegDeleteValueW(arg1: HKEY, arg2: LPCWSTR) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:305078a7d5c4
    pub fn RegOpenKeyExW( arg1: HKEY, arg2: LPCWSTR, arg3: DWORD, arg4: REGSAM, arg5: PHKEY, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:a5045db5aff0
    pub fn RegOpenKeyW(arg1: HKEY, arg2: LPCWSTR, arg3: PHKEY) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:e1e8c8c8bfe6
    pub fn RegQueryValueExA( hKey: HKEY, lpValueName: LPCSTR, lpReserved: LPDWORD, lpType: LPDWORD, lpData: LPBYTE, lpcbData: LPDWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:6bcb7f4421b5
    pub fn RegQueryValueExW( hKey: HKEY, lpValueName: LPCWSTR, lpReserved: LPDWORD, lpType: LPDWORD, lpData: LPBYTE, lpcbData: LPDWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:cef016468a4f
    pub fn RegSetValueExA( hKey: HKEY, lpValueName: LPCSTR, Reserved: DWORD, dwType: DWORD, lpData: *const BYTE, cbData: DWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:dc4e7a64bf23
    pub fn RegSetValueExW( hKey: HKEY, lpValueName: LPCWSTR, Reserved: DWORD, dwType: DWORD, lpData: *const BYTE, cbData: DWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:0e225f333c0f
    pub fn RegisterClassExW(arg1: *const WNDCLASSEXW) -> ATOM; // aclui-rust/src/types_i386.rs // gen:e47f01fe05d8
    pub fn ReleaseCapture() -> BOOL; // aclui-rust/src/types_i386.rs // gen:f65ac03e873d
    pub fn ReleaseDC(arg1: HWND, arg2: HDC) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:0952239cd2d2
    pub fn RemovePropW(arg1: HWND, arg2: LPCWSTR) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:4cad4e571740
    pub fn ScreenToClient(arg1: HWND, arg2: LPPOINT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:e0b384d622d2
    pub fn SelectClipRgn(arg1: HDC, arg2: HRGN) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:a49728d1b0b7
    pub fn SelectObject(arg1: HDC, arg2: HGDIOBJ) -> HGDIOBJ; // aclui-rust/src/types_i386.rs // gen:6f8d653c63e8
    pub fn SendMessageW(arg1: HWND, arg2: UINT, arg3: WPARAM, arg4: LPARAM) -> LRESULT; // aclui-rust/src/types_i386.rs // gen:9028b9ea3245
    pub fn SetBkMode(arg1: HDC, arg2: ::core::ffi::c_int) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:9b06fd5ac7e7
    pub fn SetCapture(hWnd: HWND) -> HWND; // aclui-rust/src/types_i386.rs // gen:6f0f3e8f4f32
    pub fn SetLastError(arg1: DWORD); // aclui-rust/src/types_i386.rs // gen:08f4ac87288b
    pub fn SetPropW(arg1: HWND, arg2: LPCWSTR, arg3: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:543c23f38d91
    pub fn SetRect( arg1: LPRECT, arg2: ::core::ffi::c_int, arg3: ::core::ffi::c_int, arg4: ::core::ffi::c_int, arg5: ::core::ffi::c_int, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:9d720f054480
    pub fn SetScrollInfo( arg1: HWND, arg2: ::core::ffi::c_int, arg3: LPCSCROLLINFO, arg4: BOOL, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:700e4d4e8342
    pub fn SetSysColors( cElements: ::core::ffi::c_int, lpaElements: *const INT, lpaRgbValues: *const COLORREF, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:0d78a8e4f2e2
    pub fn SetSystemTimer(arg1: HWND, arg2: UINT_PTR, arg3: UINT, arg4: TIMERPROC) -> UINT_PTR; // aclui-rust/src/types_i386.rs // gen:45a033226d0c
    pub fn SetTextColor(arg1: HDC, arg2: COLORREF) -> COLORREF; // aclui-rust/src/types_i386.rs // gen:fdf2d6a2a524
    pub fn SetViewportOrgEx( arg1: HDC, arg2: ::core::ffi::c_int, arg3: ::core::ffi::c_int, arg4: LPPOINT, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:5a3129aff9be
    pub fn SetWindowOrgEx( arg1: HDC, arg2: ::core::ffi::c_int, arg3: ::core::ffi::c_int, arg4: LPPOINT, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:2e9c57d49fcb
    pub fn SetWindowPos( arg1: HWND, arg2: HWND, arg3: ::core::ffi::c_int, arg4: ::core::ffi::c_int, arg5: ::core::ffi::c_int, arg6: ::core::ffi::c_int, arg7: UINT, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:bbf7b4058eae
    pub fn SetWindowTextW(arg1: HWND, arg2: LPCWSTR) -> BOOL; // aclui-rust/src/types_i386.rs // gen:ae46b8770144
    pub fn ShowCaret(arg1: HWND) -> BOOL; // aclui-rust/src/types_i386.rs // gen:87bb3248c105
    pub fn SizeofResource(arg1: HINSTANCE, arg2: HRSRC) -> DWORD; // aclui-rust/src/types_i386.rs // gen:c7c25cdaea0f
    pub fn SystemParametersInfoA( uiAction: UINT, uiParam: UINT, pvParam: PVOID, fWinIni: UINT, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:0c504eed10eb
    pub fn SystemParametersInfoW( uiAction: UINT, uiParam: UINT, pvParam: PVOID, fWinIni: UINT, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:4749b0b0b1c0
    pub fn TlsAlloc() -> DWORD; // aclui-rust/src/types_i386.rs // gen:67961a36e037
    pub fn TlsFree(arg1: DWORD) -> BOOL; // aclui-rust/src/types_i386.rs // gen:c939accad583
    pub fn TlsGetValue(arg1: DWORD) -> PVOID; // aclui-rust/src/types_i386.rs // gen:b6c80b186b22
    pub fn TlsSetValue(arg1: DWORD, arg2: PVOID) -> BOOL; // aclui-rust/src/types_i386.rs // gen:3adc17cda88c
    pub fn TrackMouseEvent(arg1: LPTRACKMOUSEEVENT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:7fb6cee05445
    pub fn TranslateMessage(arg1: *const MSG) -> BOOL; // aclui-rust/src/types_i386.rs // gen:66dd7ed322c3
    pub fn UnregisterClassW(arg1: LPCWSTR, arg2: HINSTANCE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:840c9d3f3b80
    pub fn UnregisterUserApiHook() -> BOOL; // winlogon-sys/src/bindgen_i386.rs // gen:0ec303742030
    pub fn lstrcatW(lpString1: LPWSTR, lpString2: LPCWSTR) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:09f7e4d3dd9f
    pub fn lstrcmpiW(arg1: LPCWSTR, arg2: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:f3454dea79d1
    pub fn lstrcpyW(lpString1: LPWSTR, lpString2: LPCWSTR) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:eea6eb419b40
    pub fn lstrcpynW(arg1: LPWSTR, arg2: LPCWSTR, arg3: ::core::ffi::c_int) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:0abd4a9770ae
    pub fn lstrlenW(arg1: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:244f3df56f54
}
// ==== end port resolve ====

// ==== port resolve: cross-TU definitions (generated) ====
pub use crate::uxtheme::system::CloseThemeData;
pub use crate::uxtheme::themehooks::GetNCCaptionTheme;
pub use crate::uxtheme::themehooks::GetNCScrollbarTheme;
pub use crate::uxtheme::property::GetThemeBool;
pub use crate::uxtheme::property::GetThemeColor;
pub use crate::uxtheme::property::GetThemeEnumValue;
pub use crate::uxtheme::property::GetThemeFont;
pub use crate::uxtheme::property::GetThemeInt;
pub use crate::uxtheme::property::GetThemeIntList;
pub use crate::uxtheme::property::GetThemeMargins;
pub use crate::uxtheme::property::GetThemePosition;
pub use crate::uxtheme::msstyles::MSSTYLES_FindMetric;
pub use crate::uxtheme::msstyles::MSSTYLES_FindProperty;
pub use crate::uxtheme::msstyles::MSSTYLES_GetPropertyBool;
pub use crate::uxtheme::msstyles::MSSTYLES_GetPropertyColor;
pub use crate::uxtheme::msstyles::MSSTYLES_GetPropertyFont;
pub use crate::uxtheme::msstyles::MSSTYLES_GetPropertyInt;
pub use crate::uxtheme::msstyles::MSSTYLES_GetPropertyString;
pub use crate::uxtheme::msstyles::MSSTYLES_LoadBitmap;
pub use crate::uxtheme::stylemap::MSSTYLES_LookupEnum;
pub use crate::uxtheme::stylemap::MSSTYLES_LookupPartState;
pub use crate::uxtheme::stylemap::MSSTYLES_LookupProperty;
pub use crate::uxtheme::system::OpenThemeDataFromFile;
pub use crate::uxtheme::system::OpenThemeFile;
pub use crate::uxtheme::system::SetWindowTheme;
pub use crate::uxtheme::nonclient::ThemeCleanupDrawContext;
pub use crate::uxtheme::themehooks::ThemeGetWndData;
pub use crate::uxtheme::nonclient::ThemeInitDrawContext;
pub use crate::uxtheme::uxini::UXINI_CloseINI;
pub use crate::uxtheme::uxini::UXINI_FindSection;
pub use crate::uxtheme::uxini::UXINI_FindValue;
pub use crate::uxtheme::uxini::UXINI_GetNextSection;
pub use crate::uxtheme::uxini::UXINI_GetNextValue;
pub use crate::uxtheme::uxini::UXINI_LoadINI;
pub use crate::uxtheme::system::UXTHEME_InitSystem;
pub use crate::uxtheme::system::UXTHEME_UnInitSystem;
pub use crate::uxtheme::system::ValidateHandle;
pub use crate::uxtheme::system::atDialogThemeEnabled;
pub use crate::uxtheme::themehooks::g_bThemeHooksActive;
pub use crate::uxtheme::system::gdwErrorInfoTlsIndex;
pub use crate::uxtheme::system::hDllInst;
// ==== end cross-TU definitions ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, RtlUnicodeStringPrintf, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbLengthW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfExW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};
pub use conutils_h::{AnsiText, Binary, CON_STREAM, CON_STREAM_MODE, CON_WRITE_FUNC, ConInitStdStreams, ConInitStdStreamsAndMode, ConMsgPrintf, ConMsgPuts, ConPrintf, ConPrintfV, ConPuts, ConResMsgPrintf, ConResMsgPrintfEx, ConResPrintf, ConResPrintfEx, ConResPrintfV, ConResPuts, ConResPutsEx, ConSetThreadUILanguage, ConStdStreamsSetCacheCodePage, ConStreamGetOSHandle, ConStreamInit, ConStreamInitEx, ConStreamSetCacheCodePage, ConStreamSetMode, ConStreamSetOSHandle, ConStreamWrite, ConWrite, INVALID_CP, K32LoadStringW, PCON_STREAM, StdErr, StdIn, StdOut, UTF16Text, UTF8Text, WideText, csStdErr, csStdIn, csStdOut};

// ==== port facts: constants evaluated by clang from the C headers (generated -- `rustconv port resolve`) ====
// ==== end port facts ====

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// BP_BUFFERFORMAT: c2rust, buffer.c
pub type BP_BUFFERFORMAT = _BP_BUFFERFORMAT;
// HIMAGELIST: c2rust, draw.c
pub type HIMAGELIST = *mut _IMAGELIST;
// MSSTYLES_CLASS_MAP: c2rust, stylemap.c
pub type MSSTYLES_CLASS_MAP = _MSSTYLES_CLASS_MAP;
// MSSTYLES_CLASS_NAME: c2rust, stylemap.c
pub type MSSTYLES_CLASS_NAME = _MSSTYLES_CLASS_NAME;
// MSSTYLES_ENUM_MAP: c2rust, stylemap.c
pub type MSSTYLES_ENUM_MAP = _MSSTYLES_ENUM_MAP;
// MSSTYLES_PROPERTY_MAP: c2rust, stylemap.c
pub type MSSTYLES_PROPERTY_MAP = _MSSTYLES_PROPERTY_MAP;
// NONCLIENTMETRICSW: c2rust, metric.c
pub type NONCLIENTMETRICSW = tagNONCLIENTMETRICSW;
// UAPIHK: c2rust, themehooks.c
pub type UAPIHK = _UAPIHK;
// UXINI_FILE: c2rust, uxini.c
pub type UXINI_FILE = _UXINI_FILE;
// _MSSTYLES_CLASS_MAP: c2rust, stylemap.c
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _MSSTYLES_CLASS_MAP {
    pub dwPartID: WORD,
    pub dwStateID: WORD,
    pub szName: [WCHAR; 31],
}
// _MSSTYLES_CLASS_NAME: c2rust, stylemap.c
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _MSSTYLES_CLASS_NAME {
    pub lpMap: *const MSSTYLES_CLASS_MAP,
    pub pszClass: [WCHAR; 12],
}
// _MSSTYLES_ENUM_MAP: c2rust, stylemap.c
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _MSSTYLES_ENUM_MAP {
    pub dwEnum: WORD,
    pub dwValue: WORD,
    pub szValueName: [WCHAR; 18],
}
// _MSSTYLES_PROPERTY_MAP: c2rust, stylemap.c
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _MSSTYLES_PROPERTY_MAP {
    pub dwPrimitiveType: WORD,
    pub dwPropertyID: WORD,
    pub szPropertyName: [WCHAR; 24],
}
// _UXINI_FILE: c2rust, uxini.c
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _UXINI_FILE {
    pub lpIni: LPCWSTR,
    pub lpCurLoc: LPCWSTR,
    pub lpEnd: LPCWSTR,
}
// ==== end port local types ====

// ==== port externs: C functions declared outside the island -- c2rust signature, clang calling convention (generated -- `rustconv port resolve`) ====
extern "C" {
    pub fn sprintf(
        _Dest: *mut ::core::ffi::c_char,
        _Format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int; // system.c
    pub fn strlen(_Str: *const ::core::ffi::c_char) -> size_t; // system.c
}
extern "system" {
    #[cfg_attr(target_arch = "x86", link_name = "GetClassLongA")]
    pub fn GetClassLongPtrA(hWnd: HWND, nIndex: i32) -> ULONG_PTR; // user32-rust/src/windows/class.rs
    pub fn GetModuleHandleA(_: LPCSTR) -> HMODULE; // themehooks.c
    pub fn GetVersionExA(_: LPOSVERSIONINFOA) -> BOOL; // themehooks.c
    pub fn PaintMenuBar(
        hWnd: HWND,
        hDC: HDC,
        left: ULONG,
        right: ULONG,
        top: ULONG,
        bActive: BOOL,
    ) -> BOOL; // nonclient.c
    pub fn SendMessageA(_: HWND, _: UINT, _: WPARAM, _: LPARAM) -> LRESULT; // nonclient.c
    pub fn SendMessageTimeoutA(
        _: HWND,
        _: UINT,
        _: WPARAM,
        _: LPARAM,
        _: UINT,
        _: UINT,
        _: PDWORD_PTR,
    ) -> LRESULT; // nonclient.c
    #[cfg_attr(target_arch = "x86", link_name = "SetWindowLongA")]
    pub fn SetWindowLongPtrA(hWnd: HWND, nIndex: i32, dwNewLong: isize) -> LONG_PTR; // d3dwine-rust/src/prelude.rs
}
pub use win32macros_rust::WINE_ERR as ERR; // sdk alias
pub use win32macros_rust::WINE_FIXME as FIXME; // sdk alias
pub use crate::prelude::GetClassLongPtrA as GetClassLongPtr; // sdk alias
pub use crate::prelude::GetModuleHandleA as GetModuleHandle; // sdk alias
pub use crate::prelude::GetVersionExA as GetVersionEx; // sdk alias
pub use crate::prelude::SendMessageA as SendMessage; // sdk alias
pub use crate::prelude::SendMessageTimeoutA as SendMessageTimeout; // sdk alias
pub use crate::prelude::SetWindowLongPtrA as SetWindowLongPtr; // sdk alias
pub use win32macros_rust::WINE_TRACE as TRACE; // sdk alias
pub use win32macros_rust::WINE_WARN as WARN; // sdk alias
// ==== end port externs ====

// ==== port resolve: wine debug channels (generated) ====
pub type __wine_debug_class = ::core::ffi::c_int; // enum, wine/debug.h
pub static mut __wine_dbch_uxtheme: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x75\x78\x74\x68\x65\x6d\x65\x00\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch___default: *mut __wine_debug_channel =
    unsafe { &raw mut __wine_dbch_uxtheme };
// ==== end wine debug channels ====

// ==== uxtheme hand-resolved: header constants, C macros and CRT helpers the module uses ====
// Values: sdk/include psdk/winerror.h, psdk/vfwmsgs.h, psdk/winuser.h, xdk/ntbasedef.h.
pub const S_OK: HRESULT = 0;
pub const E_FAIL: HRESULT = 0x8000_4005u32 as HRESULT;
pub const E_NOTIMPL: HRESULT = 0x8000_4001u32 as HRESULT;
pub const E_POINTER: HRESULT = 0x8000_4003u32 as HRESULT;
pub const E_HANDLE: HRESULT = 0x8007_0006u32 as HRESULT;
pub const E_OUTOFMEMORY: HRESULT = 0x8007_000Eu32 as HRESULT;
pub const E_INVALIDARG: HRESULT = 0x8007_0057u32 as HRESULT;
pub const E_PROP_ID_UNSUPPORTED: HRESULT = 0x8007_0490u32 as HRESULT;
pub const STG_E_INVALIDPARAMETER: HRESULT = 0x8003_0057u32 as HRESULT;
pub const HKEY_CURRENT_USER: HKEY = 0x8000_0001u32 as i32 as isize as HKEY;
pub const OBJID_HSCROLL: LONG = 0xFFFF_FFFAu32 as i32;
pub const OBJID_VSCROLL: LONG = 0xFFFF_FFFBu32 as i32;
// MAKELCID(LANG_SYSTEM_DEFAULT, SORT_DEFAULT): LANG_SYSTEM_DEFAULT = MAKELANGID(0, 2) = 0x800.
pub const LOCALE_SYSTEM_DEFAULT: LCID = 0x0800;
// winuser.h: #define IDI_WINLOGO MAKEINTRESOURCE(32517) -- callers cast it to LPCWSTR.
pub const IDI_WINLOGO: usize = 32517;

// max/min are the C <minmax> helpers; core's generic forms take both operands of one type.
pub use core::cmp::{max, min};

extern "C" {
    pub fn wcschr(s: *const u16, c: u16) -> *mut u16;
}
// wine/unicode.h: #define strchrW(s,c) wcschr((s),(c))
#[inline(always)]
pub unsafe fn strchrW(s: *const WCHAR, c: WCHAR) -> *mut WCHAR {
    wcschr(s, c)
}

// uxthemep.h: HT_ISBUTTON(ht) -- a C int result, used as a condition.
#[macro_export]
macro_rules! HT_ISBUTTON {
    ($ht:expr) => {{
        let __ht = $ht;
        __ht == (HTMINBUTTON as _) || __ht == (HTMAXBUTTON as _) || __ht == (HTCLOSE as _) || __ht == (HTHELP as _)
    }};
}
// uxthemep.h: HAS_MENU(hwnd,style) -- an int, compared against 0 by callers.
#[macro_export]
macro_rules! HAS_MENU {
    ($hwnd:expr, $style:expr) => {
        ((((($style) as DWORD) & (WS_CHILD | WS_POPUP)) != WS_CHILD) && ($crate::prelude::GetMenu($hwnd) as usize != 0)) as c_int
    };
}
// uxthemep.h: HASSIZEGRIP(...) -- an int, compared against 0 by callers.
#[macro_export]
macro_rules! HASSIZEGRIP {
    ($style:expr, $exstyle:expr, $pstyle:expr, $wr:expr, $pcr:expr $(,)?) => {
        ((((($style) & WS_CHILD) == 0 && (($style) & WS_THICKFRAME) != 0 && (($style) & WS_MAXIMIZE) == 0)
            || ((($style) & WS_CHILD) != 0
                && ((($pstyle) as DWORD) & WS_THICKFRAME) != 0
                && ((($pstyle) as DWORD) & WS_MAXIMIZE) == 0
                && (($wr).right - ($wr).left == ($pcr).right)
                && (($wr).bottom - ($wr).top == ($pcr).bottom))) as c_int)
    };
}
// draw.c: #define PT_IN_RECT(lprc,x,y) -- lprc is a LPCRECT pointer.
#[macro_export]
macro_rules! PT_IN_RECT {
    ($lprc:expr, $x:expr, $y:expr) => {{
        let __rc = $lprc;
        let __x = $x;
        let __y = $y;
        __x >= (*__rc).left && __x < (*__rc).right && __y >= (*__rc).top && __y < (*__rc).bottom
    }};
}
// undocuser.h: #define UAH_HOOK_MESSAGE(uahowp, msg) uahowp.MsgBitArray[msg/8] |= (1 << (msg % 8));
#[macro_export]
macro_rules! UAH_HOOK_MESSAGE {
    ($uahowp:expr, $msg:expr) => {{
        let __m = ($msg) as usize;
        *($uahowp).MsgBitArray.add(__m / 8) |= (1 as BYTE) << (__m % 8);
    }};
}
// winuser.h: MAKEWPARAM/MAKELPARAM cast MAKELONG through DWORD (zero-extending the high word).
#[macro_export]
macro_rules! MAKEWPARAM {
    ($lo:expr, $hi:expr $(,)?) => { ($crate::prelude::MAKELONG!($lo, $hi) as DWORD as WPARAM) };
}
#[macro_export]
macro_rules! MAKELPARAM {
    ($lo:expr, $hi:expr $(,)?) => { ($crate::prelude::MAKELONG!($lo, $hi) as DWORD as LPARAM) };
}
pub use crate::{HASSIZEGRIP, HAS_MENU, HT_ISBUTTON, MAKELPARAM, MAKEWPARAM, PT_IN_RECT, UAH_HOOK_MESSAGE};
// ==== end uxtheme hand-resolved ====
