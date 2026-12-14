//! dbghelp-rust prelude — the single import surface the translated modules use.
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
// wine/debug.h:409 `#define TRACE_(ch) WINE_TRACE_(ch)`. The C names the channel as an ident and
// pastes `__wine_dbch_##ch`; Rust cannot paste, so callers pass the full channel static name.
#[macro_export] macro_rules! TRACE_ { ($ch:ident, $($arg:tt)*) => { win32macros_rust::WINE_TRACE_!($ch, $($arg)*) }; }
pub use crate::TRACE_;
// sdk/include/psdk/basetsd.h:128-129 `static inline unsigned long HandleToUlong(const void* h)`.
// basetsd.h:89 `#define HandleToULong(h) HandleToUlong(h)` makes the capitalised spelling the same function.
#[allow(non_snake_case)]
#[inline]
pub fn HandleToUlong(h: *const c_void) -> ULONG {
    (h as ULONG_PTR) as ULONG
}
pub use HandleToUlong as HandleToULong;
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
// rtlfuncs.h:3222: `_byteswap_ulong`, an intrinsic, not an import.
#[inline(always)]
pub fn RtlUlongByteSwap(source: u32) -> u32 {
    source.swap_bytes()
}
extern "C" {
    pub fn memcpy(dest: *mut c_void, src: *const c_void, n: usize) -> *mut c_void;
    pub fn memset(dest: *mut c_void, c: c_int, n: usize) -> *mut c_void;
    pub fn memmove(dest: *mut c_void, src: *const c_void, n: usize) -> *mut c_void;
    pub fn memcmp(a: *const c_void, b: *const c_void, n: usize) -> c_int;
}

// bindgen does not emit NULL (a macro) nor NT_SUCCESS (an inline).
pub const NULL: *mut c_void = core::ptr::null_mut();
// windef.h: `#define TRUE 1` / `#define FALSE 0`. The bindgen island (ntdll_sys) types them as
// u32 while BOOL is c_int, so every `return FALSE;` in a BOOL function fails to type-check.
// Shadow the glob re-export with the BOOL-typed constants (values from the header, unchanged).
pub const TRUE: BOOL = 1;
pub const FALSE: BOOL = 0;
// winnt.h / ntimage.h `IMAGE_FIRST_SECTION` (sdk/include/ddk/ntimage.h:428): a macro, not an
// island item. Its expansion is the first section header past the optional header.
#[macro_export]
macro_rules! IMAGE_FIRST_SECTION {
    ($nt:expr $(,)?) => {
        ((($nt) as *mut u8).add(
            core::mem::offset_of!(IMAGE_NT_HEADERS, OptionalHeader)
                + (*($nt)).FileHeader.SizeOfOptionalHeader as usize,
        ) as *mut IMAGE_SECTION_HEADER)
    };
}
pub use crate::IMAGE_FIRST_SECTION;
// Module-private C structs translated in their owning files; these explicit re-exports shadow the
// opaque `_address: u8` placeholders the islands generated for them.
pub use crate::dbghelp::dwarf::dwarf2_module_info_s;
pub use crate::dbghelp::msc::pdb_module_info;
pub use crate::dbghelp::pe_module::pe_module_info;
// sdk/include/ndk/rtltypes.h:2029-2031: the UNWIND_INFO flags (plain #defines, not in the island).
pub const UNW_FLAG_EHANDLER: u32 = 0x1;
pub const UNW_FLAG_UHANDLER: u32 = 0x2;
pub const UNW_FLAG_CHAININFO: u32 = 0x4;
// sdk/include/wine/mscvpdb.h:1849 `static inline codeview_linetab2_next_block`: the header's
// `(const char*)(lt2 + 1) + lt2->size_of_block`, i.e. skip the block header and its payload.
#[allow(dead_code)]
#[inline]
pub unsafe fn codeview_linetab2_next_block(lt2: *const codeview_linetab2) -> *const codeview_linetab2 {
    ((lt2.add(1) as *const c_char).add((*lt2).size_of_block as usize)) as *const codeview_linetab2
}
// zlib.h (dll/win32/dbghelp/zlib.h:109-149): these are plain int literals in C, used as return
// codes and flush arguments. The bindgen island types them u32, which mismatches every int
// return, so they are re-declared here with the header's values. Z_NULL is a null pointer
// (zlib.h: `#define Z_NULL 0`) and is spelled as core::ptr::null*() at each use.
pub const Z_OK: c_int = 0;
pub const Z_STREAM_END: c_int = 1;
pub const Z_NEED_DICT: c_int = 2;
pub const Z_STREAM_ERROR: c_int = -2;
pub const Z_DATA_ERROR: c_int = -3;
pub const Z_MEM_ERROR: c_int = -4;
pub const Z_BUF_ERROR: c_int = -5;
pub const Z_FINISH: c_int = 4;
pub const Z_BLOCK: c_int = 5;
pub const Z_TREES: c_int = 6;
pub const Z_DEFLATED: c_int = 8;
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
pub use win32macros_rust::{ALIGN_UP, ARRAYSIZE, ARRAY_SIZE, ASSERT, C_ASSERT, CopyMemory, DBG_TYPECHECK, DBG_UNREFERENCED_LOCAL_VARIABLE, DPRINT1, DWLP_DLGPROC, DWLP_MSGRESULT, DWLP_USER, ERR_ON, FAILED_UNEXPECTEDLY, FD_SET, FD_ZERO, FIELD_OFFSET, FIXME_ON, GET_WHEEL_DELTA_WPARAM, GET_X_LPARAM, GET_Y_LPARAM, GetAValue, GetBValue, GetGValue, GetRValue, HIBYTE, HIWORD, HRESULT_FROM_WIN32, HandleToUlong, IDE_SET_ADVANCE_PIO_MODE, IDE_SET_DEFAULT_PIO_MODE, IDE_SET_MWDMA_MODE, IDE_SET_SWDMA_MODE, IDE_SET_UDMA_MODE, INVALID_HANDLE_VALUE, IS_INTRESOURCE, InitializeObjectAttributes, IntToPtr, InterlockedCompareExchange, InterlockedCompareExchangePointer, InterlockedDecrement, InterlockedDecrement64, InterlockedExchange, InterlockedExchangePointer, InterlockedIncrement, InterlockedIncrement64, IsContainerPartition, IsEqualGUID, IsFTPartition, IsRecognizedPartition, LANGIDFROMLCID, LOBYTE, LOWORD, LongToHandle, LongToPtr, MAKEINTATOM, MAKEINTRESOURCEA, MAKEINTRESOURCEW, MAKELANGID, MAKELCID, MAKELONG, MAKEWORD, MoveMemory, PAGE_ROUND_UP, PRIMARYLANGID, PtrToInt, PtrToLong, PtrToUint, PtrToUlong, RGB, RGBA, RTL_CONSTANT_STRING, RTL_CONTAINS_FIELD, RTL_FIELD_SIZE, RTL_NUMBER_OF, RTL_NUMBER_OF_FIELD, RTL_SIZEOF_THROUGH_FIELD, RtlCopyMemory, RtlFillMemory, RtlGetProcessHeap, RtlMoveMemory, RtlSecureZeroMemory, RtlZeroMemory, SORTIDFROMLCID, SRB_STATUS, SUBLANGID, SecureZeroMemory, TRACE_ON, UIntToPtr, ULongToHandle, ULongToPtr, UNICODE_NULL, UNIMPLEMENTED_DBGBREAK, UNREACHABLE, UNREFERENCED_PARAMETER, UintToPtr, UlongToHandle, UlongToPtr, WARN_ON, WINE_ERR, WINE_ERR_, WINE_FIXME, WINE_FIXME_, WINE_TRACE, WINE_TRACE_, WINE_WARN, WINE_WARN_, ZeroMemory, __HRESULT_FROM_WIN32, __debugbreak, __p___argc, __p___argv, __p___wargv, __p__environ, __p__pgmptr, __p__wenviron, __p__wpgmptr, __wine_dprintf, __wine_is_debug_on, _byteswap_uint64, _byteswap_ulong, _byteswap_ushort, _countof, debugstr_a, debugstr_an, debugstr_fourcc, debugstr_guid, debugstr_variant, debugstr_vt, debugstr_w, debugstr_wn, heap_alloc, heap_alloc_zero, heap_calloc, heap_free, heap_realloc, iswalnum, iswalpha, iswcntrl, iswdigit, iswgraph, iswlower, iswprint, iswpunct, iswspace, iswupper, iswxdigit, lrintf, strlenW, tolowerW, wide_bytes, wine_dbgstr_a, wine_dbgstr_fourcc, wine_dbgstr_guid, wine_dbgstr_longlong, wine_dbgstr_point, wine_dbgstr_rect, wine_dbgstr_variant, wine_dbgstr_vt, wine_dbgstr_w};

// The island re-exports the base NT identity: pub use ntdll_sys::nt::*;

// ==== port resolve: tree consensus (generated -- re-run `rustconv port resolve`) ====
pub const AddrMode1616: ADDRESS_MODE = ADDRESS_MODE_AddrMode1616; // island enum // gen:1bab27fbdf5e
pub const AddrMode1632: ADDRESS_MODE = ADDRESS_MODE_AddrMode1632; // island enum // gen:db2ddc9d7fe1
pub const AddrModeFlat: ADDRESS_MODE = ADDRESS_MODE_AddrModeFlat; // island enum // gen:53a3a141ce36
pub const AddrModeReal: ADDRESS_MODE = ADDRESS_MODE_AddrModeReal; // island enum // gen:c32c0f592357
pub const CV_AMD64_CS: CV_HREG_e = CV_HREG_e_CV_AMD64_CS; // island enum // gen:5119accb61ae
pub const CV_AMD64_CTRL: CV_HREG_e = CV_HREG_e_CV_AMD64_CTRL; // island enum // gen:561109b5dd3d
pub const CV_AMD64_DS: CV_HREG_e = CV_HREG_e_CV_AMD64_DS; // island enum // gen:4a33bfef079e
pub const CV_AMD64_EFLAGS: CV_HREG_e = CV_HREG_e_CV_AMD64_EFLAGS; // island enum // gen:7973c54e956a
pub const CV_AMD64_ES: CV_HREG_e = CV_HREG_e_CV_AMD64_ES; // island enum // gen:0e34d6ca5eb6
pub const CV_AMD64_FS: CV_HREG_e = CV_HREG_e_CV_AMD64_FS; // island enum // gen:0ade5e7ca413
pub const CV_AMD64_GS: CV_HREG_e = CV_HREG_e_CV_AMD64_GS; // island enum // gen:cee43ba30c82
pub const CV_AMD64_LDTR: CV_HREG_e = CV_HREG_e_CV_AMD64_LDTR; // island enum // gen:4234d6790b76
pub const CV_AMD64_MXCSR: CV_HREG_e = CV_HREG_e_CV_AMD64_MXCSR; // island enum // gen:e8c9b66bb159
pub const CV_AMD64_R10: CV_HREG_e = CV_HREG_e_CV_AMD64_R10; // island enum // gen:5981b79868ef
pub const CV_AMD64_R11: CV_HREG_e = CV_HREG_e_CV_AMD64_R11; // island enum // gen:65ab3227fc47
pub const CV_AMD64_R12: CV_HREG_e = CV_HREG_e_CV_AMD64_R12; // island enum // gen:8d77193101d1
pub const CV_AMD64_R13: CV_HREG_e = CV_HREG_e_CV_AMD64_R13; // island enum // gen:1f712a148581
pub const CV_AMD64_R14: CV_HREG_e = CV_HREG_e_CV_AMD64_R14; // island enum // gen:057acb4492ab
pub const CV_AMD64_R15: CV_HREG_e = CV_HREG_e_CV_AMD64_R15; // island enum // gen:81a7697cd401
pub const CV_AMD64_R8: CV_HREG_e = CV_HREG_e_CV_AMD64_R8; // island enum // gen:f30c63193e06
pub const CV_AMD64_R9: CV_HREG_e = CV_HREG_e_CV_AMD64_R9; // island enum // gen:f1965a9231da
pub const CV_AMD64_RAX: CV_HREG_e = CV_HREG_e_CV_AMD64_RAX; // island enum // gen:d9d7879f73a3
pub const CV_AMD64_RBP: CV_HREG_e = CV_HREG_e_CV_AMD64_RBP; // island enum // gen:16d41bb6d951
pub const CV_AMD64_RBX: CV_HREG_e = CV_HREG_e_CV_AMD64_RBX; // island enum // gen:95448c0fd06a
pub const CV_AMD64_RCX: CV_HREG_e = CV_HREG_e_CV_AMD64_RCX; // island enum // gen:3cc50f5b3ace
pub const CV_AMD64_RDI: CV_HREG_e = CV_HREG_e_CV_AMD64_RDI; // island enum // gen:9ca005559b6f
pub const CV_AMD64_RDX: CV_HREG_e = CV_HREG_e_CV_AMD64_RDX; // island enum // gen:8b4d7cad4975
pub const CV_AMD64_RIP: CV_HREG_e = CV_HREG_e_CV_AMD64_RIP; // island enum // gen:8c6a0914c153
pub const CV_AMD64_RSI: CV_HREG_e = CV_HREG_e_CV_AMD64_RSI; // island enum // gen:e9a6545419e8
pub const CV_AMD64_RSP: CV_HREG_e = CV_HREG_e_CV_AMD64_RSP; // island enum // gen:1152241ded5b
pub const CV_AMD64_SS: CV_HREG_e = CV_HREG_e_CV_AMD64_SS; // island enum // gen:21924a4ebebb
pub const CV_AMD64_ST0: CV_HREG_e = CV_HREG_e_CV_AMD64_ST0; // island enum // gen:d305333cf192
pub const CV_AMD64_STAT: CV_HREG_e = CV_HREG_e_CV_AMD64_STAT; // island enum // gen:a6c4e7b59990
pub const CV_AMD64_TR: CV_HREG_e = CV_HREG_e_CV_AMD64_TR; // island enum // gen:c5de77873383
pub const CV_AMD64_XMM0: CV_HREG_e = CV_HREG_e_CV_AMD64_XMM0; // island enum // gen:05cb8bb7fdda
pub const CV_AMD64_XMM8: CV_HREG_e = CV_HREG_e_CV_AMD64_XMM8; // island enum // gen:1cc5a190897b
pub const CV_ARM64_FP: CV_HREG_e = CV_HREG_e_CV_ARM64_FP; // island enum // gen:acd9c7a56705
pub const CV_ARM64_LR: CV_HREG_e = CV_HREG_e_CV_ARM64_LR; // island enum // gen:f5a8b5ee6427
pub const CV_ARM64_NOREG: CV_HREG_e = CV_HREG_e_CV_ARM64_NOREG; // island enum // gen:e2bcffd8fae3
pub const CV_ARM64_PC: CV_HREG_e = CV_HREG_e_CV_ARM64_PC; // island enum // gen:5b040e1046e2
pub const CV_ARM64_PSTATE: CV_HREG_e = CV_HREG_e_CV_ARM64_PSTATE; // island enum // gen:92670a8f9973
pub const CV_ARM64_Q0: CV_HREG_e = CV_HREG_e_CV_ARM64_Q0; // island enum // gen:bdc3fa794a0b
pub const CV_ARM64_SP: CV_HREG_e = CV_HREG_e_CV_ARM64_SP; // island enum // gen:8f5167129a95
pub const CV_ARM64_X0: CV_HREG_e = CV_HREG_e_CV_ARM64_X0; // island enum // gen:375421140f6d
pub const CV_ARM_CPSR: CV_HREG_e = CV_HREG_e_CV_ARM_CPSR; // island enum // gen:f01251a4f7fa
pub const CV_ARM_LR: CV_HREG_e = CV_HREG_e_CV_ARM_LR; // island enum // gen:9fdd0031e8f5
pub const CV_ARM_NOREG: CV_HREG_e = CV_HREG_e_CV_ARM_NOREG; // island enum // gen:dd1d84fa977b
pub const CV_ARM_PC: CV_HREG_e = CV_HREG_e_CV_ARM_PC; // island enum // gen:78a6f49b110e
pub const CV_ARM_R0: CV_HREG_e = CV_HREG_e_CV_ARM_R0; // island enum // gen:0df9c15ef294
pub const CV_ARM_SP: CV_HREG_e = CV_HREG_e_CV_ARM_SP; // island enum // gen:b6bdf43ec530
pub const CV_CALL_FAR_C: CV_call_e = CV_call_e_CV_CALL_FAR_C; // island enum // gen:ea5f67ffc685
pub const CV_REG_CS: CV_HREG_e = CV_HREG_e_CV_REG_CS; // island enum // gen:218198967ab1
pub const CV_REG_CTRL: CV_HREG_e = CV_HREG_e_CV_REG_CTRL; // island enum // gen:1540e7e60436
pub const CV_REG_DS: CV_HREG_e = CV_HREG_e_CV_REG_DS; // island enum // gen:8af1280239dc
pub const CV_REG_EAX: CV_HREG_e = CV_HREG_e_CV_REG_EAX; // island enum // gen:49c60aa52ac4
pub const CV_REG_EBP: CV_HREG_e = CV_HREG_e_CV_REG_EBP; // island enum // gen:563bbf4fbfdc
pub const CV_REG_EBX: CV_HREG_e = CV_HREG_e_CV_REG_EBX; // island enum // gen:f08b7d03c0fd
pub const CV_REG_ECX: CV_HREG_e = CV_HREG_e_CV_REG_ECX; // island enum // gen:b4d13a2e21de
pub const CV_REG_EDI: CV_HREG_e = CV_HREG_e_CV_REG_EDI; // island enum // gen:546708bd06e9
pub const CV_REG_EDX: CV_HREG_e = CV_HREG_e_CV_REG_EDX; // island enum // gen:1b78dc1fa84f
pub const CV_REG_EFLAGS: CV_HREG_e = CV_HREG_e_CV_REG_EFLAGS; // island enum // gen:510c88382002
pub const CV_REG_EIP: CV_HREG_e = CV_HREG_e_CV_REG_EIP; // island enum // gen:e1d6cc802781
pub const CV_REG_ES: CV_HREG_e = CV_HREG_e_CV_REG_ES; // island enum // gen:b6634b3bd5d1
pub const CV_REG_ESI: CV_HREG_e = CV_HREG_e_CV_REG_ESI; // island enum // gen:5be3cbcf93b6
pub const CV_REG_ESP: CV_HREG_e = CV_HREG_e_CV_REG_ESP; // island enum // gen:d25f31ccc213
pub const CV_REG_FPCS: CV_HREG_e = CV_HREG_e_CV_REG_FPCS; // island enum // gen:b31040b2f9d0
pub const CV_REG_FPDO: CV_HREG_e = CV_HREG_e_CV_REG_FPDO; // island enum // gen:eef2d398bbe2
pub const CV_REG_FPDS: CV_HREG_e = CV_HREG_e_CV_REG_FPDS; // island enum // gen:85e4787c6001
pub const CV_REG_FPIP: CV_HREG_e = CV_HREG_e_CV_REG_FPIP; // island enum // gen:f42f171c4075
pub const CV_REG_FS: CV_HREG_e = CV_HREG_e_CV_REG_FS; // island enum // gen:b90bd7745285
pub const CV_REG_GS: CV_HREG_e = CV_HREG_e_CV_REG_GS; // island enum // gen:a964d60f9ef9
pub const CV_REG_MM0: CV_HREG_e = CV_HREG_e_CV_REG_MM0; // island enum // gen:180a861f8ee6
pub const CV_REG_MXCSR: CV_HREG_e = CV_HREG_e_CV_REG_MXCSR; // island enum // gen:5133583a31e5
pub const CV_REG_NONE: CV_HREG_e = CV_HREG_e_CV_REG_NONE; // island enum // gen:09e4f9b7beb1
pub const CV_REG_SS: CV_HREG_e = CV_HREG_e_CV_REG_SS; // island enum // gen:1e663cc74965
pub const CV_REG_ST0: CV_HREG_e = CV_HREG_e_CV_REG_ST0; // island enum // gen:96204c277647
pub const CV_REG_STAT: CV_HREG_e = CV_HREG_e_CV_REG_STAT; // island enum // gen:cb143adc34c0
pub const CV_REG_TAG: CV_HREG_e = CV_HREG_e_CV_REG_TAG; // island enum // gen:d2949db31f27
pub const CV_REG_XMM0: CV_HREG_e = CV_HREG_e_CV_REG_XMM0; // island enum // gen:9b0b337e4cd1
pub const DFI_DWARF: format_info = format_info_DFI_DWARF; // island enum // gen:9f0cae726359
pub const DFI_LAST: format_info = format_info_DFI_LAST; // island enum // gen:bb17fb54125f
pub const DFI_PDB: format_info = format_info_DFI_PDB; // island enum // gen:5284b183fe29
pub const DFI_PE: format_info = format_info_DFI_PE; // island enum // gen:4f4db899ce76
pub const DMT_DBG: module_type = module_type_DMT_DBG; // island enum // gen:08ddfb44c539
pub const DMT_ELF: module_type = module_type_DMT_ELF; // island enum // gen:ed4ac26bfa88
pub const DMT_MACHO: module_type = module_type_DMT_MACHO; // island enum // gen:9d8ecd11e99c
pub const DMT_PDB: module_type = module_type_DMT_PDB; // island enum // gen:fa9b1f1e00b6
pub const DMT_PE: module_type = module_type_DMT_PE; // island enum // gen:6d949065ebec
pub const DMT_UNKNOWN: module_type = module_type_DMT_UNKNOWN; // island enum // gen:8cf35168e86d
pub const DataIsConstant: DataKind = DataKind_DataIsConstant; // island enum // gen:6d456f351db4
pub const DataIsFileStatic: DataKind = DataKind_DataIsFileStatic; // island enum // gen:7dc4da846392
pub const DataIsGlobal: DataKind = DataKind_DataIsGlobal; // island enum // gen:8d50a61c11b8
pub const DataIsLocal: DataKind = DataKind_DataIsLocal; // island enum // gen:4bad8ded8b87
pub const DataIsMember: DataKind = DataKind_DataIsMember; // island enum // gen:be83458916eb
pub const DataIsParam: DataKind = DataKind_DataIsParam; // island enum // gen:bffbc08f6317
pub const ExceptionStream: _MINIDUMP_STREAM_TYPE = _MINIDUMP_STREAM_TYPE_ExceptionStream; // island enum // gen:6e764f2030a2
pub const Memory64ListStream: _MINIDUMP_STREAM_TYPE = _MINIDUMP_STREAM_TYPE_Memory64ListStream; // island enum // gen:955f2f3337ad
pub const MemoryListStream: _MINIDUMP_STREAM_TYPE = _MINIDUMP_STREAM_TYPE_MemoryListStream; // island enum // gen:d4a0b20330a2
pub const MiniDumpFilterMemory: _MINIDUMP_TYPE = _MINIDUMP_TYPE_MiniDumpFilterMemory; // island enum // gen:355ec08c18aa
pub const MiniDumpScanMemory: _MINIDUMP_TYPE = _MINIDUMP_TYPE_MiniDumpScanMemory; // island enum // gen:23e43197e80b
pub const MiniDumpWithCodeSegs: _MINIDUMP_TYPE = _MINIDUMP_TYPE_MiniDumpWithCodeSegs; // island enum // gen:e8116a565618
pub const MiniDumpWithDataSegs: _MINIDUMP_TYPE = _MINIDUMP_TYPE_MiniDumpWithDataSegs; // island enum // gen:6644de1c2a83
pub const MiniDumpWithFullMemory: _MINIDUMP_TYPE = _MINIDUMP_TYPE_MiniDumpWithFullMemory; // island enum // gen:8d996429cef3
pub const MiniDumpWithHandleData: _MINIDUMP_TYPE = _MINIDUMP_TYPE_MiniDumpWithHandleData; // island enum // gen:f19003eec0c3
pub const MiniDumpWithProcessThreadData: _MINIDUMP_TYPE = _MINIDUMP_TYPE_MiniDumpWithProcessThreadData; // island enum // gen:28dbdccbe0a8
pub const MiniDumpWithThreadInfo: _MINIDUMP_TYPE = _MINIDUMP_TYPE_MiniDumpWithThreadInfo; // island enum // gen:768ce67b9fc2
pub const MiscInfoStream: _MINIDUMP_STREAM_TYPE = _MINIDUMP_STREAM_TYPE_MiscInfoStream; // island enum // gen:9fd9915fe742
pub const ModuleCallback: _MINIDUMP_CALLBACK_TYPE = _MINIDUMP_CALLBACK_TYPE_ModuleCallback; // island enum // gen:96026ab399e3
pub const ModuleListStream: _MINIDUMP_STREAM_TYPE = _MINIDUMP_STREAM_TYPE_ModuleListStream; // island enum // gen:ba8a130d97a2
pub const ModuleWriteCodeSegs: _MODULE_WRITE_FLAGS = _MODULE_WRITE_FLAGS_ModuleWriteCodeSegs; // island enum // gen:76d2711e3ce0
pub const ModuleWriteCvRecord: _MODULE_WRITE_FLAGS = _MODULE_WRITE_FLAGS_ModuleWriteCvRecord; // island enum // gen:f99d106947a9
pub const ModuleWriteDataSeg: _MODULE_WRITE_FLAGS = _MODULE_WRITE_FLAGS_ModuleWriteDataSeg; // island enum // gen:4ebe6ba198cb
pub const ModuleWriteMiscRecord: _MODULE_WRITE_FLAGS = _MODULE_WRITE_FLAGS_ModuleWriteMiscRecord; // island enum // gen:7419f3875457
pub const ModuleWriteModule: _MODULE_WRITE_FLAGS = _MODULE_WRITE_FLAGS_ModuleWriteModule; // island enum // gen:5950256e35a2
pub const ModuleWriteTlsData: _MODULE_WRITE_FLAGS = _MODULE_WRITE_FLAGS_ModuleWriteTlsData; // island enum // gen:fb3223f412a0
pub const PDB_DS: pdb_kind = pdb_kind_PDB_DS; // island enum // gen:76d86371ad97
pub const PDB_JG: pdb_kind = pdb_kind_PDB_JG; // island enum // gen:2d05711201d6
pub const SYMOPT_EX_WINE_NATIVE_MODULES: IMAGEHLP_EXTENDED_OPTIONS = IMAGEHLP_EXTENDED_OPTIONS_SYMOPT_EX_WINE_NATIVE_MODULES; // island enum // gen:248e2a78d62d
pub const SymCoff: SYM_TYPE = SYM_TYPE_SymCoff; // island enum // gen:5e8abedef13a
pub const SymCv: SYM_TYPE = SYM_TYPE_SymCv; // island enum // gen:b2be1cf461ad
pub const SymDeferred: SYM_TYPE = SYM_TYPE_SymDeferred; // island enum // gen:f5ace973f529
pub const SymDia: SYM_TYPE = SYM_TYPE_SymDia; // island enum // gen:c51111ffe5ef
pub const SymExport: SYM_TYPE = SYM_TYPE_SymExport; // island enum // gen:fbaac4239c48
pub const SymNone: SYM_TYPE = SYM_TYPE_SymNone; // island enum // gen:408628042c46
pub const SymPdb: SYM_TYPE = SYM_TYPE_SymPdb; // island enum // gen:50079d7629a2
pub const SymTagArrayType: SymTagEnum = SymTagEnum_SymTagArrayType; // island enum // gen:a48d7a061b26
pub const SymTagBaseType: SymTagEnum = SymTagEnum_SymTagBaseType; // island enum // gen:ca14717f37c7
pub const SymTagBlock: SymTagEnum = SymTagEnum_SymTagBlock; // island enum // gen:ac90f7976a40
pub const SymTagCompiland: SymTagEnum = SymTagEnum_SymTagCompiland; // island enum // gen:c2a9b4b46ebd
pub const SymTagCustom: SymTagEnum = SymTagEnum_SymTagCustom; // island enum // gen:985ebe0475ec
pub const SymTagData: SymTagEnum = SymTagEnum_SymTagData; // island enum // gen:263820c63499
pub const SymTagEnum: SymTagEnum = SymTagEnum_SymTagEnum; // island enum // gen:99f2fe5b61e0
pub const SymTagFuncDebugEnd: SymTagEnum = SymTagEnum_SymTagFuncDebugEnd; // island enum // gen:089d3116449a
pub const SymTagFuncDebugStart: SymTagEnum = SymTagEnum_SymTagFuncDebugStart; // island enum // gen:1db9c547155d
pub const SymTagFunction: SymTagEnum = SymTagEnum_SymTagFunction; // island enum // gen:0900d990e04c
pub const SymTagFunctionArgType: SymTagEnum = SymTagEnum_SymTagFunctionArgType; // island enum // gen:5a812ae986e1
pub const SymTagFunctionType: SymTagEnum = SymTagEnum_SymTagFunctionType; // island enum // gen:dbb70885b752
pub const SymTagLabel: SymTagEnum = SymTagEnum_SymTagLabel; // island enum // gen:9112a32f3947
pub const SymTagNull: SymTagEnum = SymTagEnum_SymTagNull; // island enum // gen:fb6232cf1c19
pub const SymTagPointerType: SymTagEnum = SymTagEnum_SymTagPointerType; // island enum // gen:ec03075c3f36
pub const SymTagPublicSymbol: SymTagEnum = SymTagEnum_SymTagPublicSymbol; // island enum // gen:009378fe249c
pub const SymTagThunk: SymTagEnum = SymTagEnum_SymTagThunk; // island enum // gen:b58f236b91be
pub const SymTagTypedef: SymTagEnum = SymTagEnum_SymTagTypedef; // island enum // gen:2c9a40eeeeb7
pub const SymTagUDT: SymTagEnum = SymTagEnum_SymTagUDT; // island enum // gen:e378e0e50e4a
pub const SymVirtual: SYM_TYPE = SYM_TYPE_SymVirtual; // island enum // gen:fefbbad633de
pub const SystemInfoStream: _MINIDUMP_STREAM_TYPE = _MINIDUMP_STREAM_TYPE_SystemInfoStream; // island enum // gen:e37617168d21
// dbghelp builds at _WIN32_WINNT 0x502 (pre-Vista NTDDI), where winnt_old.h's THREAD_ALL_ACCESS
// is ...|0x3FF; the 0x1FFFFF copied from win32k-sys's island is the Vista value.
pub const THREAD_ALL_ACCESS: u32 = 0x1F03FF; // winnt_old.h, NTDDI < VISTA
pub const TI_FINDCHILDREN: _IMAGEHLP_SYMBOL_TYPE_INFO = _IMAGEHLP_SYMBOL_TYPE_INFO_TI_FINDCHILDREN; // island enum // gen:8c3c0b787b4b
pub const TI_GET_ADDRESS: _IMAGEHLP_SYMBOL_TYPE_INFO = _IMAGEHLP_SYMBOL_TYPE_INFO_TI_GET_ADDRESS; // island enum // gen:3193237e8723
pub const TI_GET_ADDRESSOFFSET: _IMAGEHLP_SYMBOL_TYPE_INFO = _IMAGEHLP_SYMBOL_TYPE_INFO_TI_GET_ADDRESSOFFSET; // island enum // gen:5f55fa821d1b
pub const TI_GET_ARRAYINDEXTYPEID: _IMAGEHLP_SYMBOL_TYPE_INFO = _IMAGEHLP_SYMBOL_TYPE_INFO_TI_GET_ARRAYINDEXTYPEID; // island enum // gen:5a3c6af56fb2
pub const TI_GET_BASETYPE: _IMAGEHLP_SYMBOL_TYPE_INFO = _IMAGEHLP_SYMBOL_TYPE_INFO_TI_GET_BASETYPE; // island enum // gen:a5a6a4054fe4
pub const TI_GET_BITPOSITION: _IMAGEHLP_SYMBOL_TYPE_INFO = _IMAGEHLP_SYMBOL_TYPE_INFO_TI_GET_BITPOSITION; // island enum // gen:d0c2bfd44dfc
pub const TI_GET_CALLING_CONVENTION: _IMAGEHLP_SYMBOL_TYPE_INFO = _IMAGEHLP_SYMBOL_TYPE_INFO_TI_GET_CALLING_CONVENTION; // island enum // gen:5bf478b0e5cd
pub const TI_GET_CHILDRENCOUNT: _IMAGEHLP_SYMBOL_TYPE_INFO = _IMAGEHLP_SYMBOL_TYPE_INFO_TI_GET_CHILDRENCOUNT; // island enum // gen:d9c36e7bf12d
pub const TI_GET_CLASSPARENTID: _IMAGEHLP_SYMBOL_TYPE_INFO = _IMAGEHLP_SYMBOL_TYPE_INFO_TI_GET_CLASSPARENTID; // island enum // gen:7737e4bf20ec
pub const TI_GET_COUNT: _IMAGEHLP_SYMBOL_TYPE_INFO = _IMAGEHLP_SYMBOL_TYPE_INFO_TI_GET_COUNT; // island enum // gen:4492c486f7ed
pub const TI_GET_DATAKIND: _IMAGEHLP_SYMBOL_TYPE_INFO = _IMAGEHLP_SYMBOL_TYPE_INFO_TI_GET_DATAKIND; // island enum // gen:33cdff757214
pub const TI_GET_LENGTH: _IMAGEHLP_SYMBOL_TYPE_INFO = _IMAGEHLP_SYMBOL_TYPE_INFO_TI_GET_LENGTH; // island enum // gen:936a1151908d
pub const TI_GET_LEXICALPARENT: _IMAGEHLP_SYMBOL_TYPE_INFO = _IMAGEHLP_SYMBOL_TYPE_INFO_TI_GET_LEXICALPARENT; // island enum // gen:61b8becbc40b
pub const TI_GET_NESTED: _IMAGEHLP_SYMBOL_TYPE_INFO = _IMAGEHLP_SYMBOL_TYPE_INFO_TI_GET_NESTED; // island enum // gen:081ed3f6b8b0
pub const TI_GET_OFFSET: _IMAGEHLP_SYMBOL_TYPE_INFO = _IMAGEHLP_SYMBOL_TYPE_INFO_TI_GET_OFFSET; // island enum // gen:4da34b840e4d
pub const TI_GET_SYMINDEX: _IMAGEHLP_SYMBOL_TYPE_INFO = _IMAGEHLP_SYMBOL_TYPE_INFO_TI_GET_SYMINDEX; // island enum // gen:79b6c265c686
pub const TI_GET_SYMNAME: _IMAGEHLP_SYMBOL_TYPE_INFO = _IMAGEHLP_SYMBOL_TYPE_INFO_TI_GET_SYMNAME; // island enum // gen:9f5e799e8499
pub const TI_GET_SYMTAG: _IMAGEHLP_SYMBOL_TYPE_INFO = _IMAGEHLP_SYMBOL_TYPE_INFO_TI_GET_SYMTAG; // island enum // gen:1948c9eda6eb
pub const TI_GET_THISADJUST: _IMAGEHLP_SYMBOL_TYPE_INFO = _IMAGEHLP_SYMBOL_TYPE_INFO_TI_GET_THISADJUST; // island enum // gen:5e392b64ed37
pub const TI_GET_TYPE: _IMAGEHLP_SYMBOL_TYPE_INFO = _IMAGEHLP_SYMBOL_TYPE_INFO_TI_GET_TYPE; // island enum // gen:952c1424aa84
pub const TI_GET_TYPEID: _IMAGEHLP_SYMBOL_TYPE_INFO = _IMAGEHLP_SYMBOL_TYPE_INFO_TI_GET_TYPEID; // island enum // gen:78bd9b81141b
pub const TI_GET_UDTKIND: _IMAGEHLP_SYMBOL_TYPE_INFO = _IMAGEHLP_SYMBOL_TYPE_INFO_TI_GET_UDTKIND; // island enum // gen:e8959e043fe2
pub const TI_GET_VALUE: _IMAGEHLP_SYMBOL_TYPE_INFO = _IMAGEHLP_SYMBOL_TYPE_INFO_TI_GET_VALUE; // island enum // gen:327741dcbd97
pub const TI_GET_VIRTUALBASECLASS: _IMAGEHLP_SYMBOL_TYPE_INFO = _IMAGEHLP_SYMBOL_TYPE_INFO_TI_GET_VIRTUALBASECLASS; // island enum // gen:d69fa7385e60
pub const TI_GET_VIRTUALBASEPOINTEROFFSET: _IMAGEHLP_SYMBOL_TYPE_INFO = _IMAGEHLP_SYMBOL_TYPE_INFO_TI_GET_VIRTUALBASEPOINTEROFFSET; // island enum // gen:f44679c2f216
pub const TI_GET_VIRTUALTABLESHAPEID: _IMAGEHLP_SYMBOL_TYPE_INFO = _IMAGEHLP_SYMBOL_TYPE_INFO_TI_GET_VIRTUALTABLESHAPEID; // island enum // gen:2aa42677a351
pub const TI_IS_EQUIV_TO: _IMAGEHLP_SYMBOL_TYPE_INFO = _IMAGEHLP_SYMBOL_TYPE_INFO_TI_IS_EQUIV_TO; // island enum // gen:1970ab047be4
pub const ThreadCallback: _MINIDUMP_CALLBACK_TYPE = _MINIDUMP_CALLBACK_TYPE_ThreadCallback; // island enum // gen:988cc94c0834
pub const ThreadListStream: _MINIDUMP_STREAM_TYPE = _MINIDUMP_STREAM_TYPE_ThreadListStream; // island enum // gen:0e7b97728423
pub const ThreadWriteContext: _THREAD_WRITE_FLAGS = _THREAD_WRITE_FLAGS_ThreadWriteContext; // island enum // gen:a31fb985e32d
pub const ThreadWriteInstructionWindow: _THREAD_WRITE_FLAGS = _THREAD_WRITE_FLAGS_ThreadWriteInstructionWindow; // island enum // gen:c173c003ca93
pub const ThreadWriteStack: _THREAD_WRITE_FLAGS = _THREAD_WRITE_FLAGS_ThreadWriteStack; // island enum // gen:57b1e852ea48
pub const ThreadWriteThread: _THREAD_WRITE_FLAGS = _THREAD_WRITE_FLAGS_ThreadWriteThread; // island enum // gen:3d67e2f6d9c8
pub const ThreadWriteThreadData: _THREAD_WRITE_FLAGS = _THREAD_WRITE_FLAGS_ThreadWriteThreadData; // island enum // gen:b85661155e15
pub const ThreadWriteThreadInfo: _THREAD_WRITE_FLAGS = _THREAD_WRITE_FLAGS_ThreadWriteThreadInfo; // island enum // gen:c51588f55ec0
pub const ULONG_MAX: u32 = 4294967295; // calc-rust/src/prelude.rs // gen:a0a19a93bced
pub const UdtClass: UdtKind = UdtKind_UdtClass; // island enum // gen:fd00ad887074
pub const UdtStruct: UdtKind = UdtKind_UdtStruct; // island enum // gen:aaf1028a71a7
pub const UdtUnion: UdtKind = UdtKind_UdtUnion; // island enum // gen:55bb8a932299
pub const UnusedStream: _MINIDUMP_STREAM_TYPE = _MINIDUMP_STREAM_TYPE_UnusedStream; // island enum // gen:113756a5f11c
pub const VT_BYREF: u16 = 16384; // oleaut32-rust/src/consts.rs // gen:fef12dda33a6
pub const VT_I8: DWORD = 0x14; // mf-rust/src/prelude.rs // gen:baecb5acacd9
pub const VT_R4: u16 = 4; // mf-rust/src/prelude.rs // gen:367a677abac8
pub const VT_R8: i32 = 5; // mfplat-rust/src/prelude.rs // gen:1e9bd0c8b011
pub const VT_UI8: DWORD = 0x15; // mfplat-rust/src/prelude.rs // gen:0b7fa5163fdf
pub const VT_UINT: u16 = 23; // mi-rust/src/sys.rs // gen:5b2029a682cc
pub const __WINE_DBCL_FIXME: __wine_debug_class = 0; // comctl32-rust/src/prelude.rs // gen:2780c6213b17
pub const __WINE_DBCL_TRACE: __wine_debug_class = 3; // activeds-rust/src/prelude.rs // gen:845fcd2ce5ae
pub const btBool: BasicType = BasicType_btBool; // island enum // gen:b340c9152faa
pub const btChar16: BasicType = BasicType_btChar16; // island enum // gen:6f0c69d746a5
pub const btChar32: BasicType = BasicType_btChar32; // island enum // gen:e195d993b5a4
pub const btChar: BasicType = BasicType_btChar; // island enum // gen:c1792a96c3b8
pub const btComplex: BasicType = BasicType_btComplex; // island enum // gen:66aef3cc0cc7
pub const btFloat: BasicType = BasicType_btFloat; // island enum // gen:7dc0c315d389
pub const btInt: BasicType = BasicType_btInt; // island enum // gen:f14cec20287a
pub const btNoType: BasicType = BasicType_btNoType; // island enum // gen:7ebc3d850126
pub const btUInt: BasicType = BasicType_btUInt; // island enum // gen:8f14f33313dc
pub const btULong: BasicType = BasicType_btULong; // island enum // gen:f8b8ba501291
pub const btVoid: BasicType = BasicType_btVoid; // island enum // gen:eb16a68043cd
pub const btWChar: BasicType = BasicType_btWChar; // island enum // gen:4c5b2788650a
pub const cpu_addr_frame: cpu_addr = cpu_addr_cpu_addr_frame; // island enum // gen:23560745391f
pub const cpu_addr_pc: cpu_addr = cpu_addr_cpu_addr_pc; // island enum // gen:736449be0588
pub const cpu_addr_stack: cpu_addr = cpu_addr_cpu_addr_stack; // island enum // gen:f5d3951559d1
pub const loc_absolute: location_kind = location_kind_loc_absolute; // island enum // gen:c5dda18708fb
pub const loc_err_cant_read: location_error = location_error_loc_err_cant_read; // island enum // gen:ce4a9d81b4cd
pub const loc_err_internal: location_error = location_error_loc_err_internal; // island enum // gen:e19e8dc720cf
pub const loc_err_no_location: location_error = location_error_loc_err_no_location; // island enum // gen:88ecca28e171
pub const loc_err_out_of_scope: location_error = location_error_loc_err_out_of_scope; // island enum // gen:f1e65c663f3c
pub const loc_err_too_complex: location_error = location_error_loc_err_too_complex; // island enum // gen:b959b999e379
pub const loc_error: location_kind = location_kind_loc_error; // island enum // gen:6ec1d4376bec
pub const loc_register: location_kind = location_kind_loc_register; // island enum // gen:5f6503372cdf
pub const loc_regrel: location_kind = location_kind_loc_regrel; // island enum // gen:1121a3a2b063
pub const loc_tlsrel: location_kind = location_kind_loc_tlsrel; // island enum // gen:3e310cef5131
pub const loc_user: location_kind = location_kind_loc_user; // island enum // gen:af4c7a03a234
pub type pe_file_map = image_file_map__bindgen_ty_1_pe_file_map; // island nested // gen:9b449aad2221
extern "C" {
    pub fn __iob_func() -> *mut FILE; // crt-startup-rust/src/misc.rs // gen:511d2316bdbe
    pub fn __wine_dbg_get_channel_flags(channel: *mut __wine_debug_channel) -> ::core::ffi::c_uchar; // winegdi-rust/src/types_i386.rs // gen:87d449b869a7
    pub fn _assert(message: *const i8, file: *const i8, line: u32); // comctl32-rust/src/prelude.rs // gen:babfe4f9f3dc
    pub fn _snprintf(buf: *mut c_char, count: usize, format: *const c_char, ...) -> c_int; // browser-rust/src/prelude.rs // gen:57ca2446320d
    pub fn abs(x: i32) -> i32; // charmap-rust/src/prelude.rs // gen:0d23679e353a
    pub fn free(p: *mut c_void); // activeds-rust/src/prelude.rs // gen:0ad441c3c230
    pub fn isdigit(c: i32) -> i32; // arp-rust/src/prelude.rs // gen:98c05ad9bc93
    pub fn malloc(size: usize) -> *mut c_void; // activeds-rust/src/prelude.rs // gen:86a212c6fd14
    pub fn qsort(base: *mut c_void, num: usize, width: usize, comp: Option<unsafe extern "C" fn(*const c_void, *const c_void) -> c_int>); // cmd-rust/src/prelude.rs // gen:038a9bc4bb3d
    pub fn realloc(p: *mut c_void, size: usize) -> *mut c_void; // activeds-rust/src/prelude.rs // gen:ce18447a16eb
    pub fn ros_dbg_log( cls: ::core::ffi::c_uint, ch: *mut __wine_debug_channel, file: *const ::core::ffi::c_char, func: *const ::core::ffi::c_char, line: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ... ) -> ::core::ffi::c_int; // winegdi-rust/src/types_i386.rs // gen:3291f684b033
    pub fn stricmp(a: *const c_char, b: *const c_char) -> c_int; // d3dwine-rust/src/prelude.rs // gen:b740f9408c11
    // msvcrt.spec maps `time` to _time32 on i386 (_USE_32BIT_TIME_T) and _time64 elsewhere:
    // declare it over the island's time_t, not finger's 64-bit spelling (EDX garbage on i386).
    pub fn time(t: *mut time_t) -> time_t;
    pub fn toupper(c: i32) -> i32; // apphelp-rust/src/prelude.rs // gen:0bc5a45681e8
    pub fn towlower(c: u16) -> u16; // cleanmgr-rust/src/prelude.rs // gen:fc55c20856b2
    pub fn towupper(c: wint_t) -> wint_t; // at-rust/src/prelude.rs // gen:5ec8b0002df2
    pub fn wcscmp(a: *const u16, b: *const u16) -> c_int; // apphelp-rust/src/prelude.rs // gen:6f1e26b8a292
    pub fn wine_dbg_sprintf(format: *const ::core::ffi::c_char, ...) -> *const ::core::ffi::c_char; // winegdi-rust/src/types_i386.rs // gen:64f2d13938b7
}
extern "system" {
    pub fn CreateDirectoryA( lpPathName: LPCSTR, lpSecurityAttributes: LPSECURITY_ATTRIBUTES, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:5ed8b10da719
    pub fn CreateFileA( arg1: LPCSTR, arg2: DWORD, arg3: DWORD, arg4: LPSECURITY_ATTRIBUTES, arg5: DWORD, arg6: DWORD, arg7: HANDLE, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:1313a31ff51f
    pub fn CreateFileMappingW( arg1: HANDLE, arg2: LPSECURITY_ATTRIBUTES, arg3: DWORD, arg4: DWORD, arg5: DWORD, arg6: LPCWSTR, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:8dbb86e9775c
    pub fn DisableThreadLibraryCalls(arg1: HMODULE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:111127023c7f
    pub fn EnumProcessModules(arg1: HANDLE, arg2: *mut HMODULE, arg3: DWORD, arg4: LPDWORD) -> BOOL; // drwtsn32-rust/src/types_i386.rs // gen:440f383e9aa3
    pub fn FindClose(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:0f80793a5268
    pub fn FindFirstFileW(arg1: LPCWSTR, arg2: LPWIN32_FIND_DATAW) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:08dcd32fadea
    pub fn FindNextFileW(arg1: HANDLE, arg2: LPWIN32_FIND_DATAW) -> BOOL; // aclui-rust/src/types_i386.rs // gen:1a65a8f74265
    pub fn GetCurrentProcess() -> HANDLE; // aclui-rust/src/types_i386.rs // gen:0dfc645e02a4
    pub fn GetCurrentThreadId() -> DWORD; // aclui-rust/src/types_i386.rs // gen:b82f9257e472
    pub fn GetEnvironmentVariableA(arg1: LPCSTR, arg2: LPSTR, arg3: DWORD) -> DWORD; // aclui-rust/src/types_i386.rs // gen:59eb4ab3fdc7
    pub fn GetEnvironmentVariableW(arg1: LPCWSTR, arg2: LPWSTR, arg3: DWORD) -> DWORD; // aclui-rust/src/types_i386.rs // gen:320968944414
    pub fn GetFileVersionInfoSizeW(arg1: LPCWSTR, arg2: PDWORD) -> DWORD; // drwtsn32-rust/src/types_i386.rs // gen:900d32fd18f5
    pub fn GetFileVersionInfoW(arg1: LPCWSTR, arg2: DWORD, arg3: DWORD, arg4: PVOID) -> BOOL; // drwtsn32-rust/src/types_i386.rs // gen:30676ff976f3
    pub fn GetLastError() -> DWORD; // aclui-rust/src/types_i386.rs // gen:50e246193424
    pub fn GetModuleBaseNameW(arg1: HANDLE, arg2: HMODULE, arg3: LPWSTR, arg4: DWORD) -> DWORD; // drwtsn32-rust/src/types_i386.rs // gen:4716690f1549
    pub fn GetModuleFileNameExW(arg1: HANDLE, arg2: HMODULE, arg3: LPWSTR, arg4: DWORD) -> DWORD; // drwtsn32-rust/src/types_i386.rs // gen:2850681536f3
    pub fn GetModuleHandleA(arg1: LPCSTR) -> HMODULE; // aclui-rust/src/types_i386.rs // gen:f6b080237bcc
    pub fn GetModuleInformation( arg1: HANDLE, arg2: HMODULE, arg3: LPMODULEINFO, arg4: DWORD, ) -> BOOL; // drwtsn32-rust/src/types_i386.rs // gen:499bf077468f
    pub fn GetProcAddress(arg1: HINSTANCE, arg2: LPCSTR) -> FARPROC; // aclui-rust/src/types_i386.rs // gen:2f213353c565
    pub fn GetProcessHeap() -> HANDLE; // aclui-rust/src/types_i386.rs // gen:8b50fa1e44f3
    pub fn GetProcessId(arg1: HANDLE) -> DWORD; // aclui-rust/src/types_i386.rs // gen:b9b7c7a54198
    pub fn GetSystemInfo(arg1: LPSYSTEM_INFO); // aclui-rust/src/types_i386.rs // gen:f081721b8f5f
    pub fn GetThreadContext(arg1: HANDLE, arg2: LPCONTEXT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:f50c15dfe5b4
    pub fn GetThreadSelectorEntry(arg1: HANDLE, arg2: DWORD, arg3: LPLDT_ENTRY) -> BOOL; // aclui-rust/src/types_i386.rs // gen:0eb6f1d185aa
    pub fn GetVersionExW(arg1: LPOSVERSIONINFOW) -> BOOL; // aclui-rust/src/types_i386.rs // gen:a5a1b9e0a808
    pub fn HeapFree(arg1: HANDLE, arg2: DWORD, arg3: PVOID) -> BOOL; // aclui-rust/src/types_i386.rs // gen:cd40b76d9b6b
    pub fn HeapValidate(arg1: HANDLE, arg2: DWORD, arg3: LPCVOID) -> BOOL; // aclui-rust/src/types_i386.rs // gen:e0a3670ddec6
    pub fn IsProcessorFeaturePresent(arg1: DWORD) -> BOOL; // aclui-rust/src/types_i386.rs // gen:c6d117b48cc8
    pub fn LoadLibraryW(arg1: LPCWSTR) -> HINSTANCE; // aclui-rust/src/types_i386.rs // gen:5bdbdeebfcb7
    pub fn OpenThread(arg1: DWORD, arg2: BOOL, arg3: DWORD) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:9f3888348613
    pub fn ReadFile( arg1: HANDLE, arg2: PVOID, arg3: DWORD, arg4: PDWORD, arg5: LPOVERLAPPED, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:49bda6930c6d
    pub fn ReadProcessMemory( arg1: HANDLE, arg2: LPCVOID, arg3: LPVOID, arg4: SIZE_T, arg5: PSIZE_T, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:76ecc9030e29
    pub fn ResumeThread(arg1: HANDLE) -> DWORD; // aclui-rust/src/types_i386.rs // gen:6b2822824bd9
    pub fn SearchPathA( lpPath: LPCSTR, lpFileName: LPCSTR, lpExtension: LPCSTR, nBufferLength: DWORD, lpBuffer: LPSTR, lpFilePart: *mut LPSTR, ) -> DWORD; // aclui-rust/src/types_i386.rs // gen:968f04902dba
    pub fn SearchPathW( lpPath: LPCWSTR, lpFileName: LPCWSTR, lpExtension: LPCWSTR, nBufferLength: DWORD, lpBuffer: LPWSTR, lpFilePart: *mut LPWSTR, ) -> DWORD; // aclui-rust/src/types_i386.rs // gen:48975d036414
    pub fn SetFilePointerEx( arg1: HANDLE, arg2: LARGE_INTEGER, arg3: PLARGE_INTEGER, arg4: DWORD, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:714a68e003fa
    pub fn SetLastError(arg1: DWORD); // aclui-rust/src/types_i386.rs // gen:08f4ac87288b
    pub fn SuspendThread(arg1: HANDLE) -> DWORD; // aclui-rust/src/types_i386.rs // gen:f015a8cdecde
    pub fn VerQueryValueW(arg1: LPCVOID, arg2: LPCWSTR, arg3: *mut LPVOID, arg4: PUINT) -> BOOL; // drwtsn32-rust/src/types_i386.rs // gen:259caf971476
    pub fn VirtualQueryEx( arg1: HANDLE, arg2: LPCVOID, arg3: PMEMORY_BASIC_INFORMATION, arg4: SIZE_T, ) -> SIZE_T; // aclui-rust/src/types_i386.rs // gen:c32226ef2d9f
    pub fn WriteFile( arg1: HANDLE, arg2: LPCVOID, arg3: DWORD, arg4: LPDWORD, arg5: LPOVERLAPPED, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:5af3a6d97065
}
// ==== end port resolve ====

// ==== port resolve: cross-TU definitions (generated) ====
pub use crate::dbghelp::module::EnumerateLoadedModulesW64;
pub use crate::dbghelp::module::S_ElfW;
pub use crate::dbghelp::module::S_SlashW;
pub use crate::dbghelp::module::S_WineLoaderW;
pub use crate::dbghelp::module::SymLoadModuleExW;
pub use crate::dbghelp::cpu_arm::cpu_arm;
pub use crate::dbghelp::dwarf::dwarf2_virtual_unwind;
pub use crate::dbghelp::path::get_dos_file_name;
pub use crate::dbghelp::storage::hash_table_add;
pub use crate::dbghelp::storage::hash_table_destroy;
pub use crate::dbghelp::storage::hash_table_init;
pub use crate::dbghelp::storage::hash_table_iter_init;
pub use crate::dbghelp::storage::hash_table_iter_up;
pub use crate::dbghelp::inflate::inflate;
pub use crate::dbghelp::inflate::inflateEnd;
pub use crate::dbghelp::inflate::inflateInit;
pub use crate::dbghelp::minidump::minidump_add_memory_block;
pub use crate::dbghelp::module::module_find_by_addr;
pub use crate::dbghelp::module::module_get_debug;
pub use crate::dbghelp::module::module_remove;
pub use crate::dbghelp::path::path_find_symbol_file;
pub use crate::dbghelp::msc::pdb_virtual_unwind;
pub use crate::dbghelp::pe_module::pe_load_builtin_module;
pub use crate::dbghelp::pe_module::pe_load_debug_info;
pub use crate::dbghelp::pe_module::pe_load_native_module;
pub use crate::dbghelp::pe_module::pe_load_nt_header;
pub use crate::dbghelp::pe_module::pe_map_directory;
pub use crate::dbghelp::pe_module::pe_map_file;
pub use crate::dbghelp::storage::pool_alloc;
pub use crate::dbghelp::storage::pool_destroy;
pub use crate::dbghelp::storage::pool_init;
pub use crate::dbghelp::storage::pool_strdup;
pub use crate::dbghelp::dbghelp::process_find_by_handle;
pub use crate::dbghelp::rsym::rsym_parse;
pub use crate::dbghelp::source::source_get;
pub use crate::dbghelp::source::source_new;
pub use crate::dbghelp::source::source_rb_compare;
pub use crate::dbghelp::storage::sparse_array_add;
pub use crate::dbghelp::storage::sparse_array_find;
pub use crate::dbghelp::storage::sparse_array_init;
pub use crate::dbghelp::storage::sparse_array_length;
pub use crate::dbghelp::stabs::stabs_parse;
pub use crate::dbghelp::stack::sw_module_base;
pub use crate::dbghelp::stack::sw_read_mem;
pub use crate::dbghelp::stack::sw_table_access;
pub use crate::dbghelp::stack::sw_xlat_addr;
pub use crate::dbghelp::r#type::symt_add_enum_element;
pub use crate::dbghelp::symbol::symt_add_func_line;
pub use crate::dbghelp::symbol::symt_add_func_local;
pub use crate::dbghelp::symbol::symt_add_function_point;
pub use crate::dbghelp::r#type::symt_add_function_signature_parameter;
pub use crate::dbghelp::r#type::symt_add_udt_element;
pub use crate::dbghelp::symbol::symt_close_func_block;
pub use crate::dbghelp::symbol::symt_cmp_addr;
pub use crate::dbghelp::symbol::symt_fill_func_line_info;
pub use crate::dbghelp::symbol::symt_find_nearest;
pub use crate::dbghelp::r#type::symt_get_address;
pub use crate::dbghelp::symbol::symt_get_func_line_next;
pub use crate::dbghelp::r#type::symt_get_info;
pub use crate::dbghelp::r#type::symt_get_name;
pub use crate::dbghelp::r#type::symt_get_nameW;
pub use crate::dbghelp::r#type::symt_new_array;
pub use crate::dbghelp::r#type::symt_new_basic;
pub use crate::dbghelp::symbol::symt_new_compiland;
pub use crate::dbghelp::symbol::symt_new_constant;
pub use crate::dbghelp::r#type::symt_new_enum;
pub use crate::dbghelp::symbol::symt_new_function;
pub use crate::dbghelp::r#type::symt_new_function_signature;
pub use crate::dbghelp::symbol::symt_new_global_variable;
pub use crate::dbghelp::symbol::symt_new_label;
pub use crate::dbghelp::r#type::symt_new_pointer;
pub use crate::dbghelp::symbol::symt_new_public;
pub use crate::dbghelp::symbol::symt_new_thunk;
pub use crate::dbghelp::r#type::symt_new_typedef;
pub use crate::dbghelp::r#type::symt_new_udt;
pub use crate::dbghelp::symbol::symt_normalize_function;
pub use crate::dbghelp::symbol::symt_open_func_block;
pub use crate::dbghelp::r#type::symt_set_udt_size;
pub use crate::dbghelp::storage::vector_add;
pub use crate::dbghelp::storage::vector_at;
pub use crate::dbghelp::storage::vector_init;
pub use crate::dbghelp::storage::vector_length;
pub use crate::dbghelp::dbghelp::wine_dbgstr_addr;
// ==== end cross-TU definitions ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, RtlUnicodeStringPrintf, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbLengthW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfExW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};
pub use conutils_h::{AnsiText, Binary, CON_STREAM, CON_STREAM_MODE, CON_WRITE_FUNC, ConInitStdStreams, ConInitStdStreamsAndMode, ConMsgPrintf, ConMsgPuts, ConPrintf, ConPrintfV, ConPuts, ConResMsgPrintf, ConResMsgPrintfEx, ConResPrintf, ConResPrintfEx, ConResPrintfV, ConResPuts, ConResPutsEx, ConSetThreadUILanguage, ConStdStreamsSetCacheCodePage, ConStreamGetOSHandle, ConStreamInit, ConStreamInitEx, ConStreamSetCacheCodePage, ConStreamSetMode, ConStreamSetOSHandle, ConStreamWrite, ConWrite, INVALID_CP, K32LoadStringW, PCON_STREAM, StdErr, StdIn, StdOut, UTF16Text, UTF8Text, WideText, csStdErr, csStdIn, csStdOut};
pub use winelist_rust::{list_add_after, list_add_before, list_add_head, list_add_tail, list_count, list_empty, list_head, list_init, list_move_head, list_move_tail, list_next, list_prev, list_remove, list_tail};

// ==== port facts: constants evaluated by clang from the C headers (generated -- `rustconv port resolve`) ====
pub const DW_CIE_ID: i32 = 0xFFFFFFFF_u32 as i32; // clang, dwarf.c
pub const DW_EH_PE_abs: i32 = 0; // clang, dwarf.c
pub const DW_EH_PE_data2: i32 = 2; // clang, dwarf.c
pub const DW_EH_PE_data4: i32 = 3; // clang, dwarf.c
pub const DW_EH_PE_data8: i32 = 4; // clang, dwarf.c
pub const DW_EH_PE_indirect: i32 = 0x80; // clang, dwarf.c
// msvcrt exports getenv cdecl: in the "system" block it linked as _getenv@4 on i386.
extern "C" {
    pub fn getenv(name: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char; // module.c:93 (C stdlib)
}
// dwarf.h's DW_EH_PE_* application bits. pcrel is a `match` PATTERN in
// dwarf2_parse_augmentation_ptr; while it was undefined here, the arm was a catch-all binding
// that treated every non-abs encoding as PC-relative and made the FIXME arm dead
// (verify_match_consts HIGH).
pub const DW_EH_PE_signed: i32 = 0x08; // dwarf.h
pub const DW_EH_PE_pcrel: i32 = 0x10; // dwarf.h
pub const DW_EH_PE_textrel: i32 = 0x20; // dwarf.h
pub const DW_EH_PE_datarel: i32 = 0x30; // dwarf.h
pub const DW_EH_PE_funcrel: i32 = 0x40; // dwarf.h
pub const DW_EH_PE_aligned: i32 = 0x50; // dwarf.h
pub const DW_EH_PE_leb128: i32 = 1; // clang, dwarf.c
pub const DW_EH_PE_native: i32 = 0; // clang, dwarf.c
pub const DW_EH_PE_omit: i32 = 0xFF; // clang, dwarf.c
pub const DW_INL_not_inlined: i32 = 0; // clang, dwarf.c
pub const VT_EMPTY: i32 = 0; // clang, dwarf.c
pub const VT_I1: i32 = 0x10; // clang, dwarf.c
pub const VT_I2: i32 = 2; // clang, msc.c
pub const VT_I4: i32 = 3; // clang, dwarf.c
pub const VT_UI1: i32 = 0x11; // clang, symbol.c
pub const VT_UI2: i32 = 0x12; // clang, msc.c
pub const VT_UI4: i32 = 0x13; // clang, dwarf.c
// ==== end port facts ====

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// STACK16FRAME: c2rust, cpu_i386.c
pub type STACK16FRAME = _STACK16FRAME;
// STACK32FRAME: c2rust, cpu_i386.c
pub type STACK32FRAME = _STACK32FRAME;
// source_rb: c2rust, source.c
#[derive(Copy, Clone)]
#[repr(C)]
pub struct source_rb {
    pub entry: rb_entry,
    pub source: ::core::ffi::c_uint,
}
// ==== end port local types ====

// ==== port externs: C functions declared outside the island -- c2rust signature, clang calling convention (generated -- `rustconv port resolve`) ====
extern "C" {
    pub fn _strtoui64(
        _String: *const ::core::ffi::c_char,
        _EndPtr: *mut *mut ::core::ffi::c_char,
        _Radix: ::core::ffi::c_int,
    ) -> ::core::ffi::c_ulonglong; // stabs.c
    pub fn atoi(_Str: *const ::core::ffi::c_char) -> ::core::ffi::c_int; // pe_module.c
    pub fn sprintf(
        _Dest: *mut ::core::ffi::c_char,
        _Format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int; // msc.c
    pub fn strcat(
        _Dest: *mut ::core::ffi::c_char,
        _Source: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char; // stabs.c
    pub fn strchr(
        _Str: *const ::core::ffi::c_char,
        _Val: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char; // path.c
    pub fn strcmp(
        _Str1: *const ::core::ffi::c_char,
        _Str2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int; // msc.c
    pub fn strcpy(
        _Dest: *mut ::core::ffi::c_char,
        _Source: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char; // dwarf.c
    pub fn strlen(_Str: *const ::core::ffi::c_char) -> size_t; // dwarf.c
    pub fn strtol(
        _Str: *const ::core::ffi::c_char,
        _EndPtr: *mut *mut ::core::ffi::c_char,
        _Radix: ::core::ffi::c_int,
    ) -> ::core::ffi::c_long; // msc.c
    pub fn wcschr(_Str: *const wchar_t, _Ch: wchar_t) -> *mut ::core::ffi::c_ushort; // path.c
    pub fn wcsicmp(_Str1: *const wchar_t, _Str2: *const wchar_t) -> ::core::ffi::c_int; // module.c
    pub fn wcsnicmp(
        _Str1: *const wchar_t,
        _Str2: *const wchar_t,
        _MaxCount: size_t,
    ) -> ::core::ffi::c_int; // dbghelp.c
    pub fn wcsrchr(_Str: *const wchar_t, _Ch: wchar_t) -> *mut wchar_t; // module.c
    pub fn wine_get_dos_file_name(str: LPCSTR) -> *mut WCHAR; // symbol.c
}
extern "system" {
    pub fn CloseHandle(_: HANDLE) -> BOOL; // minidump.c
    pub fn CreateFileW(
        _: LPCWSTR,
        _: DWORD,
        _: DWORD,
        _: LPSECURITY_ATTRIBUTES,
        _: DWORD,
        _: DWORD,
        _: HANDLE,
    ) -> HANDLE; // module.c
    pub fn GetFileSizeEx(_: HANDLE, _: PLARGE_INTEGER) -> BOOL; // pe_module.c
    pub fn HeapAlloc(_: HANDLE, _: DWORD, _: SIZE_T) -> PVOID; // coff.c
    pub fn HeapReAlloc(_: HANDLE, _: DWORD, _: PVOID, _: SIZE_T) -> PVOID; // coff.c
    pub fn IsWow64Process(_: HANDLE, _: PBOOL) -> BOOL; // dbghelp.c
    pub fn MapViewOfFile(_: HANDLE, _: DWORD, _: DWORD, _: DWORD, _: SIZE_T) -> PVOID; // msc.c
    pub fn MultiByteToWideChar(
        _: UINT,
        _: DWORD,
        _: LPCSTR,
        _: ::core::ffi::c_int,
        _: LPWSTR,
        _: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int; // dbghelp.c
    pub fn SetFilePointer(_: HANDLE, _: LONG, _: PLONG, _: DWORD) -> DWORD; // dbghelp.c
    pub fn UnmapViewOfFile(_: LPCVOID) -> BOOL; // msc.c
    pub fn WideCharToMultiByte(
        _: UINT,
        _: DWORD,
        _: LPCWSTR,
        _: ::core::ffi::c_int,
        _: LPSTR,
        _: ::core::ffi::c_int,
        _: LPCSTR,
        _: LPBOOL,
    ) -> ::core::ffi::c_int; // dbghelp.c
    pub fn lstrcpyW(lpString1: LPWSTR, lpString2: LPCWSTR) -> LPWSTR; // dbghelp.c
    pub fn lstrcatW(lpString1: LPWSTR, lpString2: LPCWSTR) -> LPWSTR; // module.c:215 (kernel32)
    pub fn lstrcpynA(_: LPSTR, _: LPCSTR, _: ::core::ffi::c_int) -> LPSTR; // symbol.c
    pub fn lstrcpynW(_: LPWSTR, _: LPCWSTR, _: ::core::ffi::c_int) -> LPWSTR; // dbghelp.c
    pub fn lstrlenW(_: LPCWSTR) -> ::core::ffi::c_int; // dbghelp.c
}
pub use crate::prelude::_snprintf as snprintf; // sdk alias
pub use crate::prelude::_strtoui64 as strtoull; // sdk alias
pub use crate::prelude::memcpy as zmemcpy; // sdk alias
// stdlib.h `llabs` (CRT, long long llabs(long long)); used by dwarf.c's DW_OP_abs evaluation.
extern "C" {
    pub fn llabs(j: ::core::ffi::c_longlong) -> ::core::ffi::c_longlong;
}
// ==== end port externs ====

// ==== port resolve: wine debug channels (generated) ====
pub type __wine_debug_class = ::core::ffi::c_int; // enum, wine/debug.h
#[repr(C)]
pub struct __wine_debug_channel { // wine/debug.h
    pub flags: ::core::ffi::c_uchar,
    pub name: [::core::ffi::c_char; 15],
}
pub static mut __wine_dbch_dbghelp_coff: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x64\x62\x67\x68\x65\x6c\x70\x5f\x63\x6f\x66\x66\x00\x00\x00") },
};
pub static mut __wine_dbch_dbghelp: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x64\x62\x67\x68\x65\x6c\x70\x00\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch_dbghelp_msc: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x64\x62\x67\x68\x65\x6c\x70\x5f\x6d\x73\x63\x00\x00\x00\x00") },
};
pub static mut __wine_dbch_dbghelp_symt: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x64\x62\x67\x68\x65\x6c\x70\x5f\x73\x79\x6d\x74\x00\x00\x00") },
};
pub static mut __wine_dbch___default: *mut __wine_debug_channel =
    unsafe { &raw mut __wine_dbch_dbghelp_coff };
// ==== end wine debug channels ====

// ==== port macros: SDK header macros, lowered from the preprocessor's own expansion (generated -- re-run `rustconv port macros`) ====
#[macro_export] macro_rules! ISFCN { ($p0:expr $(,)?) => { ((::win32macros_rust::c_arith::c_eq((::win32macros_rust::c_arith::c_and($p0, 0x0030i32)), (2i32 << 4i32))) as c_int) }; } // gen:62884d146dae
#[macro_export] macro_rules! OFFSETOF { ($p0:expr $(,)?) => { ((((($p0) as DWORD_PTR) & 0xffff)) as WORD) }; } // gen:446fdb87cdca
#[macro_export] macro_rules! SELECTOROF { ($p0:expr $(,)?) => { (((((($p0) as DWORD_PTR) >> 16) & 0xffff)) as WORD) }; } // gen:b3c263149210
#[macro_export] macro_rules! max { ($p0:expr, $p1:expr $(,)?) => { (if ((($p0 > $p1) as c_int)) as isize != 0 { $p0 } else { $p1 }) }; } // gen:29bb71d79dfd
#[macro_export] macro_rules! min { ($p0:expr, $p1:expr $(,)?) => { (if ((($p0 < $p1) as c_int)) as isize != 0 { $p0 } else { $p1 }) }; } // gen:fb1d8a90940a
pub const IMAGE_NO_MAP: *mut c_void = (((-(1 as c_int))) as *mut c_void); // gen:1c8e2ace5728
pub const STILL_ACTIVE: DWORD = ((0x00000103) as DWORD); // gen:71105ff8cf52
pub type wine_rb_entry = rb_entry; // gen:50fa556f323c
pub use crate::{ISFCN, OFFSETOF, SELECTOROF, max, min};
// wine/rbtree.h (sdk/lib/rust/winerbtree-rust), expanded against this island's rb_entry/rb_tree.
winerbtree_rust::wine_rb_inlines!();
pub use winerbtree_rust::{RB_ENTRY_VALUE, WINE_RB_ENTRY_VALUE};
// ==== end SDK header macros ====

// ==== port macros: the module's own C macros (generated -- `rustconv port macros`) ====
// dll/win32/dbghelp/inflate.c:62: #define DO1(buf, i) {adler += (buf)[i]; sum2 += adler;} // gen:1defa0488365
// adler32 unrolling macros (inflate.c). macro_rules hygiene: a bare `adler`/`sum2` in a macro
// body does not see the caller's locals, so the accumulators are passed in as identifiers
// (`$adler`, `$sum2`), and `buf[i]` is spelled as the pointer read it is in C.
#[allow(unused_macros)]
macro_rules! DO1 {
    ($adler:ident, $sum2:ident, $buf:expr, $i:expr $(,)?) => {{
        $adler = $adler.wrapping_add(*($buf).offset(($i) as isize) as _);
        $sum2 = $sum2.wrapping_add($adler);
    }};
}
#[allow(unused_imports)]
pub(crate) use DO1;

#[allow(unused_macros)]
macro_rules! DO16 {
    ($adler:ident, $sum2:ident, $buf:expr $(,)?) => {{
        DO8!($adler, $sum2, $buf, 0);
        DO8!($adler, $sum2, $buf, 8);
    }};
}
#[allow(unused_imports)]
pub(crate) use DO16;

#[allow(unused_macros)]
macro_rules! DO2 {
    ($adler:ident, $sum2:ident, $buf:expr, $i:expr $(,)?) => {{
        DO1!($adler, $sum2, $buf, $i);
        DO1!($adler, $sum2, $buf, ($i) + 1);
    }};
}
#[allow(unused_imports)]
pub(crate) use DO2;

#[allow(unused_macros)]
macro_rules! DO4 {
    ($adler:ident, $sum2:ident, $buf:expr, $i:expr $(,)?) => {{
        DO2!($adler, $sum2, $buf, $i);
        DO2!($adler, $sum2, $buf, ($i) + 2);
    }};
}
#[allow(unused_imports)]
pub(crate) use DO4;

#[allow(unused_macros)]
macro_rules! DO8 {
    ($adler:ident, $sum2:ident, $buf:expr, $i:expr $(,)?) => {{
        DO4!($adler, $sum2, $buf, $i);
        DO4!($adler, $sum2, $buf, ($i) + 4);
    }};
}
#[allow(unused_imports)]
pub(crate) use DO8;
// dll/win32/dbghelp/cpu_i386.c:38: #define IS_VM86_MODE(ctx) (ctx->EFlags & V86_FLAG) // gen:d29c811d5c7e
#[allow(unused_macros)]
macro_rules! IS_VM86_MODE {
    ($ctx:expr $(,)?) => {
        (::win32macros_rust::c_arith::c_and((*$ctx).EFlags, V86_FLAG))
    };
}
#[allow(unused_imports)]
pub(crate) use IS_VM86_MODE;
// dll/win32/dbghelp/inflate.c:68: #define MOD(a) a %= BASE // gen:6fc482fe60f3
#[allow(unused_macros)]
macro_rules! MOD {
    ($a:expr $(,)?) => {{
        $a %= BASE;
    }};
}
#[allow(unused_imports)]
pub(crate) use MOD;
// dll/win32/dbghelp/inflate.c:69: #define MOD28(a) a %= BASE // gen:62134c0fcc8a
#[allow(unused_macros)]
macro_rules! MOD28 {
    ($a:expr $(,)?) => {{
        $a %= BASE;
    }};
}
#[allow(unused_imports)]
pub(crate) use MOD28;
// dll/win32/dbghelp/msc.c:2965: #define PEV_ERROR(pev, msg) snprintf((pev)->error, sizeof((pev)->error), "%s", (msg)) // gen:1af1531d297c
#[allow(unused_macros)]
macro_rules! PEV_ERROR {
    ($pev:expr, $msg:expr $(,)?) => {
        (snprintf(
            (*$pev).error.as_mut_ptr(),
            core::mem::size_of_val(&(*$pev).error),
            c"%s".as_ptr(),
            ($msg)
        ))
    };
}
#[allow(unused_imports)]
pub(crate) use PEV_ERROR;
// dll/win32/dbghelp/msc.c:2966: #define PEV_ERROR1(pev, msg, pmt) snprintf((pev)->error, sizeof((pev)->error), (msg), (pmt)) // gen:22b55a4fffc2
#[allow(unused_macros)]
macro_rules! PEV_ERROR1 {
    ($pev:expr, $msg:expr, $pmt:expr $(,)?) => {
        (snprintf(
            (*$pev).error.as_mut_ptr(),
            core::mem::size_of_val(&(*$pev).error),
            ($msg),
            ($pmt)
        ))
    };
}
#[allow(unused_imports)]
pub(crate) use PEV_ERROR1;
// dll/win32/dbghelp/inflate.c:43: #define Tracev(x)  // gen:b6186f3061fa
#[allow(unused_macros)]
macro_rules! Tracev {
    ($x:expr $(,)?) => {{}};
}
#[allow(unused_imports)]
pub(crate) use Tracev;
// dll/win32/dbghelp/inflate.c:44: #define Tracevv(x)  // gen:c7c7467edcd6
#[allow(unused_macros)]
macro_rules! Tracevv {
    ($x:expr $(,)?) => {{}};
}
#[allow(unused_imports)]
pub(crate) use Tracevv;
// dll/win32/dbghelp/symbol.c:1879: #define WILDCHAR(x) (-(x)) // gen:1b67992b7b49
#[allow(unused_macros)]
macro_rules! WILDCHAR {
    ($x:expr $(,)?) => {
        // symbol.c:1879 `(-(x))` with x a char literal or byte: C promotes it to int first.
        (-(($x) as c_int))
    };
}
#[allow(unused_imports)]
pub(crate) use WILDCHAR;
// dll/win32/dbghelp/inflate.c:49: #define ZALLOC(strm, items, size) (*((strm)->zalloc))((strm)->opaque, (items), (size)) // gen:df21f764662f
#[allow(unused_macros)]
macro_rules! ZALLOC {
    ($strm:expr, $items:expr, $size:expr $(,)?) => {
        ((*$strm).zalloc.unwrap_unchecked())((*$strm).opaque, ($items), ($size))
    };
}
#[allow(unused_imports)]
pub(crate) use ZALLOC;
// dll/win32/dbghelp/inflate.c:51: #define ZFREE(strm, addr) (*((strm)->zfree))((strm)->opaque, (voidpf)(addr)) // gen:bc7a4c26d47a
#[allow(unused_macros)]
macro_rules! ZFREE {
    ($strm:expr, $addr:expr $(,)?) => {
        ((*$strm).zfree.unwrap_unchecked())((*$strm).opaque, ($addr) as voidpf)
    };
}
#[allow(unused_imports)]
pub(crate) use ZFREE;
// dll/win32/dbghelp/image_private.h:208: header-inline `image_find_section` // gen:63c199566905
#[allow(dead_code)]
#[inline]
pub unsafe fn image_find_section(
    fmap: *mut image_file_map,
    name: *const c_char,
    ism: *mut image_section_map,
) -> BOOL {
    let mut fmap = fmap;
    while !fmap.is_null() {
        if ((*(*fmap).ops).find_section.unwrap_unchecked())(fmap, name, ism) != 0 {
            return TRUE;
        }
        fmap = (*fmap).alternate;
    }
    (*ism).fmap = core::ptr::null_mut();
    (*ism).sidx = -1;
    FALSE
}
// dll/win32/dbghelp/image_private.h:240: header-inline `image_get_map_rva` // gen:6b0b7adc0f99
#[allow(dead_code)]
#[inline]
pub unsafe fn image_get_map_rva(ism: *const image_section_map) -> DWORD_PTR {
    if (*ism).fmap.is_null() {
        0
    } else {
        ((*(*(*ism).fmap).ops).get_map_rva.unwrap_unchecked())(ism)
    }
}
// dll/win32/dbghelp/image_private.h:245: header-inline `image_get_map_size` // gen:947a83a42db0
#[allow(dead_code)]
#[inline]
pub unsafe fn image_get_map_size(ism: *const image_section_map) -> c_uint {
    if (*ism).fmap.is_null() {
        0
    } else {
        ((*(*(*ism).fmap).ops).get_map_size.unwrap_unchecked())(ism)
    }
}
// dll/win32/dbghelp/image_private.h:230: header-inline `image_map_section` // gen:4875fd79eeaf
#[allow(dead_code)]
#[inline]
pub unsafe fn image_map_section(ism: *mut image_section_map) -> *const c_char {
    if (*ism).fmap.is_null() {
        core::ptr::null()
    } else {
        ((*(*(*ism).fmap).ops).map_section.unwrap_unchecked())(ism)
    }
}
// dll/win32/dbghelp/image_private.h:221: header-inline `image_unmap_file` // gen:309f0bc2d0ae
#[allow(dead_code)]
#[inline]
pub unsafe fn image_unmap_file(fmap: *mut image_file_map) {
    let mut fmap = fmap;
    while !fmap.is_null() {
        ((*(*fmap).ops).unmap_file.unwrap_unchecked())(fmap);
        fmap = (*fmap).alternate;
    }
}
// dll/win32/dbghelp/image_private.h:235: header-inline `image_unmap_section` // gen:7fbf947b30fb
#[allow(dead_code)]
#[inline]
pub unsafe fn image_unmap_section(ism: *mut image_section_map) {
    if !(*ism).fmap.is_null() {
        ((*(*(*ism).fmap).ops).unmap_section.unwrap_unchecked())(ism);
    }
}
// dll/win32/dbghelp/dbghelp_private.h:451: header-inline `read_process_memory` // gen:c6bedabc22e9
#[allow(dead_code)]
#[inline]
pub unsafe fn read_process_memory(
    process: *const process,
    addr: UINT64,
    buf: *mut c_void,
    size: size_t,
) -> BOOL {
    ReadProcessMemory(
        (*process).handle,
        (addr as UINT_PTR) as *mut c_void,
        buf,
        size as SIZE_T,
        core::ptr::null_mut(),
    )
}
// ==== end port macros ====
