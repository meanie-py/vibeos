//! vbscript-rust prelude — the single import surface the translated modules use.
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
pub use win32macros_rust::{ALIGN_UP, ARRAYSIZE, ARRAY_SIZE, ASSERT, C_ASSERT, CopyMemory, DBG_TYPECHECK, DBG_UNREFERENCED_LOCAL_VARIABLE, DECLARE_CONST_UNICODE_STRING, DPRINT1, DWLP_DLGPROC, DWLP_MSGRESULT, DWLP_USER, ERR_ON, FAILED_UNEXPECTEDLY, FD_SET, FD_ZERO, FIELD_OFFSET, FIXME_ON, GET_WHEEL_DELTA_WPARAM, GET_X_LPARAM, GET_Y_LPARAM, GetAValue, GetBValue, GetGValue, GetRValue, HIBYTE, HIWORD, HRESULT_FROM_WIN32, HandleToUlong, IDE_SET_ADVANCE_PIO_MODE, IDE_SET_DEFAULT_PIO_MODE, IDE_SET_MWDMA_MODE, IDE_SET_SWDMA_MODE, IDE_SET_UDMA_MODE, INVALID_HANDLE_VALUE, IS_INTRESOURCE, InitializeObjectAttributes, IntToPtr, InterlockedCompareExchange, InterlockedCompareExchangePointer, InterlockedDecrement, InterlockedDecrement64, InterlockedExchange, InterlockedExchangePointer, InterlockedIncrement, InterlockedIncrement64, IsContainerPartition, IsEqualGUID, IsFTPartition, IsRecognizedPartition, LANGIDFROMLCID, LOBYTE, LOWORD, LongToHandle, LongToPtr, MAKEINTATOM, MAKEINTRESOURCEA, MAKEINTRESOURCEW, MAKELANGID, MAKELCID, MAKELONG, MAKEWORD, MoveMemory, PAGE_ROUND_UP, PRIMARYLANGID, PtrToInt, PtrToLong, PtrToUint, PtrToUlong, RGB, RGBA, RTL_CONSTANT_STRING, RTL_CONTAINS_FIELD, RTL_FIELD_SIZE, RTL_NUMBER_OF, RTL_NUMBER_OF_FIELD, RTL_SIZEOF_THROUGH_FIELD, RtlCopyMemory, RtlFillMemory, RtlGetProcessHeap, RtlMoveMemory, RtlSecureZeroMemory, RtlZeroMemory, SORTIDFROMLCID, SRB_STATUS, SUBLANGID, SecureZeroMemory, TRACE_ON, UIntToPtr, ULongToHandle, ULongToPtr, UNICODE_NULL, UNIMPLEMENTED_DBGBREAK, UNREACHABLE, UNREFERENCED_PARAMETER, UintToPtr, UlongToHandle, UlongToPtr, WARN_ON, WINE_ERR, WINE_ERR_, WINE_FIXME, WINE_FIXME_, WINE_TRACE, WINE_TRACE_, WINE_WARN, WINE_WARN_, ZeroMemory, __HRESULT_FROM_WIN32, __debugbreak, __p___argc, __p___argv, __p___wargv, __p__environ, __p__pgmptr, __p__wenviron, __p__wpgmptr, __wine_dprintf, __wine_is_debug_on, _byteswap_uint64, _byteswap_ulong, _byteswap_ushort, _countof, debugstr_a, debugstr_an, debugstr_fourcc, debugstr_guid, debugstr_time, debugstr_variant, debugstr_vt, debugstr_w, debugstr_wn, heap_alloc, heap_alloc_zero, heap_calloc, heap_free, heap_realloc, iswalnum, iswalpha, iswcntrl, iswdigit, iswgraph, iswlower, iswprint, iswpunct, iswspace, iswupper, iswxdigit, lrintf, strlenW, tolowerW, wide_bytes, wine_dbgstr_a, wine_dbgstr_fourcc, wine_dbgstr_guid, wine_dbgstr_longlong, wine_dbgstr_point, wine_dbgstr_rect, wine_dbgstr_variant, wine_dbgstr_vt, wine_dbgstr_w, wmemchr};
// <assert.h>-style `assert!`: win32macros_rust's, forwarded so it beats core's prelude `assert!`.
macro_rules! assert {
    ($($t:tt)*) => { ::win32macros_rust::assert!($($t)*) };
}

// The island re-exports the base NT identity: pub use ntdll_sys::nt::*;

// ==== port facts: constants evaluated by clang from the C headers (generated -- `rustconv port resolve`) ====
pub const VT_ARRAY: i32 = 0x2000; // clang, global.c
pub const VT_BYREF: i32 = 0x4000; // clang, global.c
pub const VT_DISPATCH: i32 = 9; // clang, global.c
pub const VT_VARIANT: i32 = 0xC; // clang, global.c
// ==== end port facts ====

// ==== port resolve: tree consensus (generated -- re-run `rustconv port resolve`) ====
pub const ARG_ADDR: instr_arg_type_t = instr_arg_type_t_ARG_ADDR; // island enum // gen:b44709ba09f0
pub const ARG_BSTR: instr_arg_type_t = instr_arg_type_t_ARG_BSTR; // island enum // gen:f4dfff40223e
pub const ARG_DOUBLE: instr_arg_type_t = instr_arg_type_t_ARG_DOUBLE; // island enum // gen:26f1ff707402
pub const ARG_INT: instr_arg_type_t = instr_arg_type_t_ARG_INT; // island enum // gen:e2595dd4e6e2
pub const ARG_NONE: instr_arg_type_t = instr_arg_type_t_ARG_NONE; // island enum // gen:a4953247d653
pub const ARG_STR: instr_arg_type_t = instr_arg_type_t_ARG_STR; // island enum // gen:48d106fc3f29
pub const ARG_UINT: instr_arg_type_t = instr_arg_type_t_ARG_UINT; // island enum // gen:c91bc961fd09
pub const CLSCTX_INPROC_SERVER: tagCLSCTX = tagCLSCTX_CLSCTX_INPROC_SERVER; // island enum // gen:a0abdc106437
pub const CLSCTX_LOCAL_SERVER: tagCLSCTX = tagCLSCTX_CLSCTX_LOCAL_SERVER; // island enum // gen:684ba9c1e426
pub const EXPR_ADD: expression_type_t = expression_type_t_EXPR_ADD; // island enum // gen:9e0e90445431
pub const EXPR_AND: expression_type_t = expression_type_t_EXPR_AND; // island enum // gen:0e1bd28fa369
pub const EXPR_BOOL: expression_type_t = expression_type_t_EXPR_BOOL; // island enum // gen:61aeeb25e044
pub const EXPR_BRACKETS: expression_type_t = expression_type_t_EXPR_BRACKETS; // island enum // gen:fb7556dc15f9
pub const EXPR_CONCAT: expression_type_t = expression_type_t_EXPR_CONCAT; // island enum // gen:4d20d8035892
pub const EXPR_DIV: expression_type_t = expression_type_t_EXPR_DIV; // island enum // gen:f7a8f87cce6c
pub const EXPR_DOUBLE: expression_type_t = expression_type_t_EXPR_DOUBLE; // island enum // gen:31c1cf4b36f6
pub const EXPR_EMPTY: expression_type_t = expression_type_t_EXPR_EMPTY; // island enum // gen:791f36594317
pub const EXPR_EQUAL: expression_type_t = expression_type_t_EXPR_EQUAL; // island enum // gen:3c464d50d31b
pub const EXPR_EQV: expression_type_t = expression_type_t_EXPR_EQV; // island enum // gen:c421bbad829f
pub const EXPR_EXP: expression_type_t = expression_type_t_EXPR_EXP; // island enum // gen:0fe8079d2f2c
pub const EXPR_GT: expression_type_t = expression_type_t_EXPR_GT; // island enum // gen:d44d23d2da8a
pub const EXPR_GTEQ: expression_type_t = expression_type_t_EXPR_GTEQ; // island enum // gen:03b11ea387ac
pub const EXPR_IDIV: expression_type_t = expression_type_t_EXPR_IDIV; // island enum // gen:5442d8e9bf82
pub const EXPR_IMP: expression_type_t = expression_type_t_EXPR_IMP; // island enum // gen:5a676bb8eb26
pub const EXPR_INT: expression_type_t = expression_type_t_EXPR_INT; // island enum // gen:1acb5d2c814d
pub const EXPR_IS: expression_type_t = expression_type_t_EXPR_IS; // island enum // gen:437fba654937
pub const EXPR_LT: expression_type_t = expression_type_t_EXPR_LT; // island enum // gen:4cd3b30dc11d
pub const EXPR_LTEQ: expression_type_t = expression_type_t_EXPR_LTEQ; // island enum // gen:16ace8c4ffe4
pub const EXPR_ME: expression_type_t = expression_type_t_EXPR_ME; // island enum // gen:403abf1d3f01
pub const EXPR_MEMBER: expression_type_t = expression_type_t_EXPR_MEMBER; // island enum // gen:b0339adb17c0
pub const EXPR_MOD: expression_type_t = expression_type_t_EXPR_MOD; // island enum // gen:4f7ff9972a3f
pub const EXPR_MUL: expression_type_t = expression_type_t_EXPR_MUL; // island enum // gen:d32e8eda7f21
pub const EXPR_NEG: expression_type_t = expression_type_t_EXPR_NEG; // island enum // gen:07cdd1b6a08f
pub const EXPR_NEQUAL: expression_type_t = expression_type_t_EXPR_NEQUAL; // island enum // gen:c77bc48052df
pub const EXPR_NEW: expression_type_t = expression_type_t_EXPR_NEW; // island enum // gen:a0ed2ac1a8c9
pub const EXPR_NOARG: expression_type_t = expression_type_t_EXPR_NOARG; // island enum // gen:e5f90dc05a77
pub const EXPR_NOT: expression_type_t = expression_type_t_EXPR_NOT; // island enum // gen:c1ff317eefff
pub const EXPR_NOTHING: expression_type_t = expression_type_t_EXPR_NOTHING; // island enum // gen:b2015abba6da
pub const EXPR_NULL: expression_type_t = expression_type_t_EXPR_NULL; // island enum // gen:2ab1859b482f
pub const EXPR_OR: expression_type_t = expression_type_t_EXPR_OR; // island enum // gen:5f21e64eb2d9
pub const EXPR_STRING: expression_type_t = expression_type_t_EXPR_STRING; // island enum // gen:2591c591dd1e
pub const EXPR_SUB: expression_type_t = expression_type_t_EXPR_SUB; // island enum // gen:3c1507bdf91a
pub const EXPR_XOR: expression_type_t = expression_type_t_EXPR_XOR; // island enum // gen:959ccb6ae7d5
pub const FUNC_DEFGET: function_type_t = function_type_t_FUNC_DEFGET; // island enum // gen:a86cae4fe668
pub const FUNC_FUNCTION: function_type_t = function_type_t_FUNC_FUNCTION; // island enum // gen:9a0ff21e379a
pub const FUNC_GLOBAL: function_type_t = function_type_t_FUNC_GLOBAL; // island enum // gen:662077071a24
pub const FUNC_PROPGET: function_type_t = function_type_t_FUNC_PROPGET; // island enum // gen:a1ece3785d09
pub const FUNC_PROPLET: function_type_t = function_type_t_FUNC_PROPLET; // island enum // gen:96878dd97f26
pub const FUNC_PROPSET: function_type_t = function_type_t_FUNC_PROPSET; // island enum // gen:b28543da37ec
pub const FUNC_SUB: function_type_t = function_type_t_FUNC_SUB; // island enum // gen:f93f4a943309
pub const OP_LAST: vbsop_t = vbsop_t_OP_LAST; // island enum // gen:2d9a792a841d
pub const OP_add: vbsop_t = vbsop_t_OP_add; // island enum // gen:eea3a92ffc93
pub const OP_and: vbsop_t = vbsop_t_OP_and; // island enum // gen:904c83a3fd72
pub const OP_assign_ident: vbsop_t = vbsop_t_OP_assign_ident; // island enum // gen:b5a15edad41a
pub const OP_assign_member: vbsop_t = vbsop_t_OP_assign_member; // island enum // gen:bbc993a9399b
pub const OP_bool: vbsop_t = vbsop_t_OP_bool; // island enum // gen:507a00042285
pub const OP_case: vbsop_t = vbsop_t_OP_case; // island enum // gen:f1af82b3a0a5
pub const OP_catch: vbsop_t = vbsop_t_OP_catch; // island enum // gen:f3eb123600b7
pub const OP_concat: vbsop_t = vbsop_t_OP_concat; // island enum // gen:73fdc3d1c69d
pub const OP_const: vbsop_t = vbsop_t_OP_const; // island enum // gen:5fcbb4bfe12a
pub const OP_dim: vbsop_t = vbsop_t_OP_dim; // island enum // gen:3866c1d7b6e6
pub const OP_div: vbsop_t = vbsop_t_OP_div; // island enum // gen:7d0e7687f3b1
pub const OP_double: vbsop_t = vbsop_t_OP_double; // island enum // gen:f02d98e3d2f1
pub const OP_empty: vbsop_t = vbsop_t_OP_empty; // island enum // gen:681c7a082741
pub const OP_enumnext: vbsop_t = vbsop_t_OP_enumnext; // island enum // gen:ea6ee1724ed5
pub const OP_equal: vbsop_t = vbsop_t_OP_equal; // island enum // gen:24aecf9f235e
pub const OP_eqv: vbsop_t = vbsop_t_OP_eqv; // island enum // gen:90a1160b42d4
pub const OP_errmode: vbsop_t = vbsop_t_OP_errmode; // island enum // gen:414de4260b71
pub const OP_exp: vbsop_t = vbsop_t_OP_exp; // island enum // gen:9f16948a84bc
pub const OP_gt: vbsop_t = vbsop_t_OP_gt; // island enum // gen:efed0438e6d4
pub const OP_gteq: vbsop_t = vbsop_t_OP_gteq; // island enum // gen:17ba9c2b1b55
pub const OP_hres: vbsop_t = vbsop_t_OP_hres; // island enum // gen:906daab475a9
pub const OP_icall: vbsop_t = vbsop_t_OP_icall; // island enum // gen:7230ae4f79fe
pub const OP_icallv: vbsop_t = vbsop_t_OP_icallv; // island enum // gen:dd3c837d9730
pub const OP_idiv: vbsop_t = vbsop_t_OP_idiv; // island enum // gen:5084863dd3a6
pub const OP_imp: vbsop_t = vbsop_t_OP_imp; // island enum // gen:74f211e3bddf
pub const OP_incc: vbsop_t = vbsop_t_OP_incc; // island enum // gen:f331e314c326
pub const OP_int: vbsop_t = vbsop_t_OP_int; // island enum // gen:e7e106c81a49
pub const OP_is: vbsop_t = vbsop_t_OP_is; // island enum // gen:ead08e165b41
pub const OP_jmp: vbsop_t = vbsop_t_OP_jmp; // island enum // gen:70a7192c0a56
pub const OP_jmp_false: vbsop_t = vbsop_t_OP_jmp_false; // island enum // gen:fb99677a6b63
pub const OP_jmp_true: vbsop_t = vbsop_t_OP_jmp_true; // island enum // gen:b641cf2dcb1f
pub const OP_lt: vbsop_t = vbsop_t_OP_lt; // island enum // gen:c88ebfe78c09
pub const OP_lteq: vbsop_t = vbsop_t_OP_lteq; // island enum // gen:eca38cc5abfb
pub const OP_mcall: vbsop_t = vbsop_t_OP_mcall; // island enum // gen:fdd0677e1fa5
pub const OP_mcallv: vbsop_t = vbsop_t_OP_mcallv; // island enum // gen:22ce8d1dc3ee
pub const OP_me: vbsop_t = vbsop_t_OP_me; // island enum // gen:42f5caf0a28d
pub const OP_mod: vbsop_t = vbsop_t_OP_mod; // island enum // gen:8f0b3bb1a632
pub const OP_mul: vbsop_t = vbsop_t_OP_mul; // island enum // gen:872dc681f0a8
pub const OP_neg: vbsop_t = vbsop_t_OP_neg; // island enum // gen:7bb029107a67
pub const OP_nequal: vbsop_t = vbsop_t_OP_nequal; // island enum // gen:d3952eb4ff93
pub const OP_new: vbsop_t = vbsop_t_OP_new; // island enum // gen:6eccee6c1a11
pub const OP_newenum: vbsop_t = vbsop_t_OP_newenum; // island enum // gen:4288e927d0f4
pub const OP_not: vbsop_t = vbsop_t_OP_not; // island enum // gen:835e1ae5dc17
pub const OP_nothing: vbsop_t = vbsop_t_OP_nothing; // island enum // gen:f5dd78ab1da7
pub const OP_null: vbsop_t = vbsop_t_OP_null; // island enum // gen:6e21e3a94e11
pub const OP_or: vbsop_t = vbsop_t_OP_or; // island enum // gen:aad96f9c3331
pub const OP_pop: vbsop_t = vbsop_t_OP_pop; // island enum // gen:4d12b26e261b
pub const OP_ret: vbsop_t = vbsop_t_OP_ret; // island enum // gen:60227bb1a80e
pub const OP_retval: vbsop_t = vbsop_t_OP_retval; // island enum // gen:fd9130de5d54
pub const OP_set_ident: vbsop_t = vbsop_t_OP_set_ident; // island enum // gen:a04e33e08d69
pub const OP_set_member: vbsop_t = vbsop_t_OP_set_member; // island enum // gen:e3846dc1299f
pub const OP_step: vbsop_t = vbsop_t_OP_step; // island enum // gen:c85bba5c6f68
pub const OP_stop: vbsop_t = vbsop_t_OP_stop; // island enum // gen:4018e70cc222
pub const OP_string: vbsop_t = vbsop_t_OP_string; // island enum // gen:6ad474da160c
pub const OP_sub: vbsop_t = vbsop_t_OP_sub; // island enum // gen:b9b98d5abd3f
pub const OP_val: vbsop_t = vbsop_t_OP_val; // island enum // gen:0c9165760cee
pub const OP_xor: vbsop_t = vbsop_t_OP_xor; // island enum // gen:e4ce9eb41e28
pub const SCRIPTSTATE_CLOSED: tagSCRIPTSTATE = tagSCRIPTSTATE_SCRIPTSTATE_CLOSED; // island enum // gen:184f17be0d9d
pub const SCRIPTSTATE_CONNECTED: tagSCRIPTSTATE = tagSCRIPTSTATE_SCRIPTSTATE_CONNECTED; // island enum // gen:1a5641009f74
pub const SCRIPTSTATE_DISCONNECTED: tagSCRIPTSTATE = tagSCRIPTSTATE_SCRIPTSTATE_DISCONNECTED; // island enum // gen:c6169c3ccf1e
pub const SCRIPTSTATE_INITIALIZED: tagSCRIPTSTATE = tagSCRIPTSTATE_SCRIPTSTATE_INITIALIZED; // island enum // gen:350853ea95ad
pub const SCRIPTSTATE_STARTED: tagSCRIPTSTATE = tagSCRIPTSTATE_SCRIPTSTATE_STARTED; // island enum // gen:29d0ddcfaa76
pub const SCRIPTSTATE_UNINITIALIZED: tagSCRIPTSTATE = tagSCRIPTSTATE_SCRIPTSTATE_UNINITIALIZED; // island enum // gen:8f9c5b8c171c
pub const SCRIPTUICHANDLING_ALLOW: tagSCRIPTUICHANDLING = tagSCRIPTUICHANDLING_SCRIPTUICHANDLING_ALLOW; // island enum // gen:c113a0efdc26
pub const SCRIPTUICHANDLING_NOUIDEFAULT: tagSCRIPTUICHANDLING = tagSCRIPTUICHANDLING_SCRIPTUICHANDLING_NOUIDEFAULT; // island enum // gen:fba2f58e6d6d
pub const SCRIPTUICITEM_MSGBOX: tagSCRIPTUICITEM = tagSCRIPTUICITEM_SCRIPTUICITEM_MSGBOX; // island enum // gen:52c83eb2ccbf
pub const STAT_ASSIGN: statement_type_t = statement_type_t_STAT_ASSIGN; // island enum // gen:b2354ae219b6
pub const STAT_CALL: statement_type_t = statement_type_t_STAT_CALL; // island enum // gen:8efbe6782af4
pub const STAT_CONST: statement_type_t = statement_type_t_STAT_CONST; // island enum // gen:82be4b877cfe
pub const STAT_DIM: statement_type_t = statement_type_t_STAT_DIM; // island enum // gen:804a9179fa74
pub const STAT_DOUNTIL: statement_type_t = statement_type_t_STAT_DOUNTIL; // island enum // gen:d7aba0b14382
pub const STAT_DOWHILE: statement_type_t = statement_type_t_STAT_DOWHILE; // island enum // gen:1b0e82581dd3
pub const STAT_EXITDO: statement_type_t = statement_type_t_STAT_EXITDO; // island enum // gen:5c40ce09da56
pub const STAT_EXITFOR: statement_type_t = statement_type_t_STAT_EXITFOR; // island enum // gen:83cfd4f0237b
pub const STAT_EXITFUNC: statement_type_t = statement_type_t_STAT_EXITFUNC; // island enum // gen:80f8f3c35771
pub const STAT_EXITPROP: statement_type_t = statement_type_t_STAT_EXITPROP; // island enum // gen:e2953633e60a
pub const STAT_EXITSUB: statement_type_t = statement_type_t_STAT_EXITSUB; // island enum // gen:74a0c8643010
pub const STAT_FOREACH: statement_type_t = statement_type_t_STAT_FOREACH; // island enum // gen:541b0fead9d5
pub const STAT_FORTO: statement_type_t = statement_type_t_STAT_FORTO; // island enum // gen:31e63a628189
pub const STAT_FUNC: statement_type_t = statement_type_t_STAT_FUNC; // island enum // gen:e0114c4381ca
pub const STAT_IF: statement_type_t = statement_type_t_STAT_IF; // island enum // gen:7bbb04ccc51e
pub const STAT_ONERROR: statement_type_t = statement_type_t_STAT_ONERROR; // island enum // gen:5c2701645871
pub const STAT_RETVAL: statement_type_t = statement_type_t_STAT_RETVAL; // island enum // gen:beff6e64173c
pub const STAT_SELECT: statement_type_t = statement_type_t_STAT_SELECT; // island enum // gen:91c75ef7933d
pub const STAT_SET: statement_type_t = statement_type_t_STAT_SET; // island enum // gen:f207364d23e6
pub const STAT_STOP: statement_type_t = statement_type_t_STAT_STOP; // island enum // gen:71acce4b5b8b
pub const STAT_UNTIL: statement_type_t = statement_type_t_STAT_UNTIL; // island enum // gen:f69c332f0854
pub const STAT_WHILE: statement_type_t = statement_type_t_STAT_WHILE; // island enum // gen:18f5257027bc
pub const STAT_WHILELOOP: statement_type_t = statement_type_t_STAT_WHILELOOP; // island enum // gen:468838515beb
pub const VBDISP_ANY: vbdisp_invoke_type_t = vbdisp_invoke_type_t_VBDISP_ANY; // island enum // gen:e29145e93181
pub const VBDISP_CALLGET: vbdisp_invoke_type_t = vbdisp_invoke_type_t_VBDISP_CALLGET; // island enum // gen:24f2c736ef38
pub const VBDISP_LET: vbdisp_invoke_type_t = vbdisp_invoke_type_t_VBDISP_LET; // island enum // gen:eb9e8a13ca56
pub const VBDISP_SET: vbdisp_invoke_type_t = vbdisp_invoke_type_t_VBDISP_SET; // island enum // gen:684ee2acf66c
pub const VT_BOOL: VARENUM = VARENUM_VT_BOOL; // island enum // gen:c4d7afe1136c
pub const VT_BSTR: VARENUM = VARENUM_VT_BSTR; // island enum // gen:a461f7adde45
pub const VT_CY: VARENUM = VARENUM_VT_CY; // island enum // gen:d83851890950
pub const VT_DATE: VARENUM = VARENUM_VT_DATE; // island enum // gen:8d037b28ccdb
pub const VT_DECIMAL: VARENUM = VARENUM_VT_DECIMAL; // island enum // gen:e0a77b5247cd
pub const VT_EMPTY: VARENUM = VARENUM_VT_EMPTY; // island enum // gen:0c7d1552c581
pub const VT_ERROR: VARENUM = VARENUM_VT_ERROR; // island enum // gen:be14332cb7e1
pub const VT_I2: VARENUM = VARENUM_VT_I2; // island enum // gen:010912d91b32
pub const VT_I4: VARENUM = VARENUM_VT_I4; // island enum // gen:325d4c78ebc7
pub const VT_NULL: VARENUM = VARENUM_VT_NULL; // island enum // gen:4386074ba27a
pub const VT_R4: VARENUM = VARENUM_VT_R4; // island enum // gen:98fb144f74a6
pub const VT_R8: VARENUM = VARENUM_VT_R8; // island enum // gen:9236ca0d94f6
pub const VT_TYPEMASK: VARENUM = VARENUM_VT_TYPEMASK; // island enum // gen:83e1550069bb
pub const VT_UI1: VARENUM = VARENUM_VT_UI1; // island enum // gen:0a4d59b8f3a6
pub const VT_UNKNOWN: VARENUM = VARENUM_VT_UNKNOWN; // island enum // gen:b467b4210365
pub const __WINE_DBCL_TRACE: __wine_debug_class = __wine_debug_class___WINE_DBCL_TRACE; // island enum // gen:344450ff492f
pub const tAND: yytokentype = yytokentype_tAND; // island enum // gen:b47779612f8f
pub const tBYREF: yytokentype = yytokentype_tBYREF; // island enum // gen:6c520b90ca1a
pub const tBYVAL: yytokentype = yytokentype_tBYVAL; // island enum // gen:7a1193f8d305
pub const tCALL: yytokentype = yytokentype_tCALL; // island enum // gen:f4caf5792214
pub const tCASE: yytokentype = yytokentype_tCASE; // island enum // gen:9d3f4954274b
pub const tCLASS: yytokentype = yytokentype_tCLASS; // island enum // gen:c58ddb84a6ca
pub const tCONST: yytokentype = yytokentype_tCONST; // island enum // gen:7c643e292573
pub const tDEFAULT: yytokentype = yytokentype_tDEFAULT; // island enum // gen:4d509605cfae
pub const tDIM: yytokentype = yytokentype_tDIM; // island enum // gen:be888c3b9910
pub const tDO: yytokentype = yytokentype_tDO; // island enum // gen:a7ffbabc66a4
pub const tDouble: yytokentype = yytokentype_tDouble; // island enum // gen:86c82cda2808
pub const tEACH: yytokentype = yytokentype_tEACH; // island enum // gen:a08147230aaf
pub const tELSE: yytokentype = yytokentype_tELSE; // island enum // gen:b2be4a95d597
pub const tELSEIF: yytokentype = yytokentype_tELSEIF; // island enum // gen:338f1fc97b45
pub const tEMPTY: yytokentype = yytokentype_tEMPTY; // island enum // gen:f756d22c7ad1
pub const tEMPTYBRACKETS: yytokentype = yytokentype_tEMPTYBRACKETS; // island enum // gen:917f783c4f9f
pub const tEND: yytokentype = yytokentype_tEND; // island enum // gen:bc3516545895
pub const tEOF: yytokentype = yytokentype_tEOF; // island enum // gen:795c458c9f25
pub const tEQV: yytokentype = yytokentype_tEQV; // island enum // gen:92de1e5f0117
pub const tERROR: yytokentype = yytokentype_tERROR; // island enum // gen:9ff63ca6ae43
pub const tEXIT: yytokentype = yytokentype_tEXIT; // island enum // gen:832aea1287f5
pub const tEXPLICIT: yytokentype = yytokentype_tEXPLICIT; // island enum // gen:af8983ca6751
pub const tEXPRESSION: yytokentype = yytokentype_tEXPRESSION; // island enum // gen:1afb11a7b1f5
pub const tFALSE: yytokentype = yytokentype_tFALSE; // island enum // gen:b089adf111d2
pub const tFOR: yytokentype = yytokentype_tFOR; // island enum // gen:8b714da2503b
pub const tFUNCTION: yytokentype = yytokentype_tFUNCTION; // island enum // gen:21f5dd9940ff
pub const tGET: yytokentype = yytokentype_tGET; // island enum // gen:38bf72b6b76c
pub const tGOTO: yytokentype = yytokentype_tGOTO; // island enum // gen:5386f31815f9
pub const tGTEQ: yytokentype = yytokentype_tGTEQ; // island enum // gen:af5091ffa871
pub const tIF: yytokentype = yytokentype_tIF; // island enum // gen:090bbf0d0c1d
pub const tIMP: yytokentype = yytokentype_tIMP; // island enum // gen:bf5214109662
pub const tIN: yytokentype = yytokentype_tIN; // island enum // gen:42d51d57138a
pub const tIS: yytokentype = yytokentype_tIS; // island enum // gen:c331d0980e56
pub const tIdentifier: yytokentype = yytokentype_tIdentifier; // island enum // gen:7cfd43695b51
pub const tInt: yytokentype = yytokentype_tInt; // island enum // gen:47ade1003bc3
pub const tLET: yytokentype = yytokentype_tLET; // island enum // gen:816c7296a892
pub const tLOOP: yytokentype = yytokentype_tLOOP; // island enum // gen:b42ea2d59395
pub const tLTEQ: yytokentype = yytokentype_tLTEQ; // island enum // gen:0b553db49155
pub const tME: yytokentype = yytokentype_tME; // island enum // gen:d34663700b96
pub const tMOD: yytokentype = yytokentype_tMOD; // island enum // gen:719cba11e845
pub const tNEQ: yytokentype = yytokentype_tNEQ; // island enum // gen:2378a8f1e81b
pub const tNEW: yytokentype = yytokentype_tNEW; // island enum // gen:aa41a0cd8514
pub const tNEXT: yytokentype = yytokentype_tNEXT; // island enum // gen:966f40e3aadd
pub const tNL: yytokentype = yytokentype_tNL; // island enum // gen:f8756624cd6c
pub const tNOT: yytokentype = yytokentype_tNOT; // island enum // gen:97c2cc8d6eac
pub const tNOTHING: yytokentype = yytokentype_tNOTHING; // island enum // gen:1bb22c3c28ec
pub const tNULL: yytokentype = yytokentype_tNULL; // island enum // gen:852d769cd5bc
pub const tON: yytokentype = yytokentype_tON; // island enum // gen:8c60652e2b81
pub const tOPTION: yytokentype = yytokentype_tOPTION; // island enum // gen:257091d1d46a
pub const tOR: yytokentype = yytokentype_tOR; // island enum // gen:febdbd5111ee
pub const tPRIVATE: yytokentype = yytokentype_tPRIVATE; // island enum // gen:60ef3b2f9b2e
pub const tPROPERTY: yytokentype = yytokentype_tPROPERTY; // island enum // gen:48700489dfbe
pub const tPUBLIC: yytokentype = yytokentype_tPUBLIC; // island enum // gen:80f0f9a5ef3c
pub const tREM: yytokentype = yytokentype_tREM; // island enum // gen:f79e8c592e40
pub const tRESUME: yytokentype = yytokentype_tRESUME; // island enum // gen:a12f9d4e043f
pub const tSELECT: yytokentype = yytokentype_tSELECT; // island enum // gen:4407babb997e
pub const tSET: yytokentype = yytokentype_tSET; // island enum // gen:729188afdf99
pub const tSTEP: yytokentype = yytokentype_tSTEP; // island enum // gen:c68af248cd37
pub const tSTOP: yytokentype = yytokentype_tSTOP; // island enum // gen:345b62825ccb
pub const tSUB: yytokentype = yytokentype_tSUB; // island enum // gen:6d8fe663060e
pub const tString: yytokentype = yytokentype_tString; // island enum // gen:82b46d991f62
pub const tTHEN: yytokentype = yytokentype_tTHEN; // island enum // gen:4f9922dd61ef
pub const tTO: yytokentype = yytokentype_tTO; // island enum // gen:fb0c85118da1
pub const tTRUE: yytokentype = yytokentype_tTRUE; // island enum // gen:082c3c7d0c97
pub const tUNTIL: yytokentype = yytokentype_tUNTIL; // island enum // gen:f4255ba112a2
pub const tWEND: yytokentype = yytokentype_tWEND; // island enum // gen:d4cbc31ff9c4
pub const tWHILE: yytokentype = yytokentype_tWHILE; // island enum // gen:fd54227e155e
pub const tXOR: yytokentype = yytokentype_tXOR; // island enum // gen:8066a7f84795
pub type __tagVARIANT = tagVARIANT__bindgen_ty_1___tagVARIANT; // island nested // gen:55ad3a256248
extern "C" {
    pub fn __wine_dbg_get_channel_flags(channel: *mut __wine_debug_channel) -> ::core::ffi::c_uchar; // winegdi-rust/src/types_i386.rs // gen:87d449b869a7
    pub fn __wine_register_resources(module: HMODULE) -> HRESULT; // ddraw-rust/src/types_i386.rs // gen:dc8ad721bc93
    pub fn __wine_unregister_resources(module: HMODULE) -> HRESULT; // ddraw-rust/src/types_i386.rs // gen:b6b85bb09cf2
    pub fn _finite(x: f64) -> i32; // calc-rust/src/prelude.rs // gen:fbba3be37245
    pub fn _isnan(x: f64) -> i32; // calc-rust/src/prelude.rs // gen:0c9c3fe9a2cb
    pub fn atan(x: f64) -> f64; // calc-rust/src/prelude.rs // gen:0fd416a7f094
    pub fn cos(x: f64) -> f64; // calc-rust/src/prelude.rs // gen:dc973bb6d849
    pub fn exp(x: f64) -> f64; // calc-rust/src/prelude.rs // gen:70e3d16f1ed2
    pub fn isalnum(c: i32) -> i32; // cmd-rust/src/prelude.rs // gen:e6acc01ed9c4
    pub fn log(x: f64) -> f64; // calc-rust/src/prelude.rs // gen:09d82f3d19bb
    pub fn parser_release(_: *mut parser_ctx_t); // jscript-rust/src/prelude.rs // gen:5f5957c88967
    pub fn pow(x: f64, y: f64) -> f64; // beepmidi-rust/src/prelude.rs // gen:8218403ae7c2
    pub fn ros_dbg_log( cls: ::core::ffi::c_uint, ch: *mut __wine_debug_channel, file: *const ::core::ffi::c_char, func: *const ::core::ffi::c_char, line: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ... ) -> ::core::ffi::c_int; // winegdi-rust/src/types_i386.rs // gen:3291f684b033
    pub fn sin(x: f64) -> f64; // calc-rust/src/prelude.rs // gen:bb7374f0a882
    pub fn sqrt(x: f64) -> f64; // calc-rust/src/prelude.rs // gen:c7f92507f753
    pub fn tan(x: f64) -> f64; // calc-rust/src/prelude.rs // gen:48662f9e6476
    pub fn towlower(c: u16) -> u16; // cleanmgr-rust/src/prelude.rs // gen:fc55c20856b2
    pub fn towupper(c: wint_t) -> wint_t; // at-rust/src/prelude.rs // gen:5ec8b0002df2
    pub fn wcscmp(_Str1: *const u16, _Str2: *const u16) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs // gen:2fd78daa01b3
    pub fn wcspbrk(_Str: *const u16, _Control: *const u16) -> *const u16; // tftpd-rust/src/types_i386.rs // gen:1eb18c2738a5
    pub fn wcsstr(_Str: *const u16, _SubStr: *const u16) -> *const u16; // tftpd-rust/src/types_i386.rs // gen:7cf3c8c98827
}
extern "system" {
    pub fn CLSIDFromProgID(progid: LPCOLESTR, riid: LPCLSID) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:7325bee7cc77
    pub fn CoGetClassObject( rclsid: *const CLSID, dwClsContext: DWORD, pServerInfo: *mut COSERVERINFO, iid: *const IID, ppv: *mut LPVOID, ) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:5b93887992d0
    pub fn CoTaskMemFree(ptr: LPVOID); // aclui-rust/src/types_i386.rs // gen:846a5162273d
    pub fn CreateBindCtx(reserved: DWORD, ppbc: *mut LPBC) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:1679e744220f
    pub fn DisableThreadLibraryCalls(arg1: HMODULE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:111127023c7f
    pub fn GetACP() -> UINT; // desk-rust/src/types_i386.rs // gen:5a3b24df4650
    pub fn GetCPInfo(arg1: UINT, arg2: LPCPINFO) -> BOOL; // desk-rust/src/types_i386.rs // gen:897ad4d7b806
    pub fn GetCurrentThreadId() -> DWORD; // aclui-rust/src/types_i386.rs // gen:b82f9257e472
    pub fn GetLocalTime(arg1: LPSYSTEMTIME); // aclui-rust/src/types_i386.rs // gen:12c71e2e89e2
    pub fn IsDBCSLeadByteEx(arg1: UINT, arg2: BYTE) -> BOOL; // desk-rust/src/types_i386.rs // gen:3a6f868b4ebd
    pub fn LoadStringW( hInstance: HINSTANCE, uID: UINT, lpBuffer: LPWSTR, cchBufferMax: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:cb1bdfb02278
    pub fn LoadTypeLib(arg1: *const OLECHAR, arg2: *mut *mut ITypeLib) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:15ed9c22a714
    pub fn MessageBoxW( hWnd: HWND, lpText: LPCWSTR, lpCaption: LPCWSTR, uType: UINT, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:b02599d26998
    pub fn MkParseDisplayName( pbc: LPBC, szUserName: LPCOLESTR, pchEaten: *mut ULONG, ppmk: *mut LPMONIKER, ) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:79e0edfa0e0b
    pub fn MultiByteToWideChar( arg1: UINT, arg2: DWORD, arg3: LPCSTR, arg4: ::core::ffi::c_int, arg5: LPWSTR, arg6: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:364345b52ec2
    pub fn SafeArrayAccessData( arg1: *mut SAFEARRAY, arg2: *mut *mut ::core::ffi::c_void, ) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:a317d39637f0
    pub fn SafeArrayCreate(arg1: ::core::ffi::c_ushort, arg2: UINT, arg3: *mut SAFEARRAYBOUND) -> *mut SAFEARRAY; // msctf-rust/src/types_i386.rs // gen:0be7f8c96e97
    pub fn SafeArrayDestroy(arg1: *mut SAFEARRAY) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:4de9b7305497
    pub fn SafeArrayGetUBound(arg1: *mut SAFEARRAY, arg2: UINT, arg3: *mut LONG) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:db5b48036143
    pub fn SafeArrayLock(arg1: *mut SAFEARRAY) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:5dca10c1383c
    pub fn SafeArrayPtrOfIndex( psa: *mut SAFEARRAY, arg1: *mut LONG, arg2: *mut *mut ::core::ffi::c_void, ) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:dbb7cc909985
    pub fn SafeArrayUnaccessData(arg1: *mut SAFEARRAY) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:ba1bb9061edb
    pub fn SafeArrayUnlock(arg1: *mut SAFEARRAY) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:2136fde773b7
    pub fn SysAllocString(arg1: *const OLECHAR) -> BSTR; // msctf-rust/src/types_i386.rs // gen:03b4c5b87ae3
    pub fn SysAllocStringLen(arg1: *const OLECHAR, ui: UINT) -> BSTR; // msctf-rust/src/types_i386.rs // gen:7656d3e73f6d
    pub fn SysFreeString(arg1: BSTR); // msctf-rust/src/types_i386.rs // gen:08ee99caa9e6
    pub fn SysStringLen(pbstr: BSTR) -> UINT; // msctf-rust/src/types_i386.rs // gen:3187d3f98618
    pub fn SystemTimeToVariantTime(arg1: LPSYSTEMTIME, arg2: *mut f64) -> INT; // msctf-rust/src/types_i386.rs // gen:bbace311c434
    pub fn VarAbs(arg1: LPVARIANT, arg2: LPVARIANT) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:d028173b23aa
    pub fn VarAdd(arg1: LPVARIANT, arg2: LPVARIANT, arg3: LPVARIANT) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:3240221493aa
    pub fn VarAnd(arg1: LPVARIANT, arg2: LPVARIANT, arg3: LPVARIANT) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:91c98ad80014
    pub fn VarCat(arg1: LPVARIANT, arg2: LPVARIANT, arg3: LPVARIANT) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:386118a82582
    pub fn VarCmp(arg1: LPVARIANT, arg2: LPVARIANT, arg3: LCID, arg4: ULONG) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:ed9fffdd71a3
    pub fn VarDateFromUdateEx( arg1: *mut UDATE, arg2: LCID, arg3: ULONG, arg4: *mut DATE, ) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:5454d9089137
    pub fn VarDiv(arg1: LPVARIANT, arg2: LPVARIANT, arg3: LPVARIANT) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:af4bdbf89d35
    pub fn VarEqv(arg1: LPVARIANT, arg2: LPVARIANT, arg3: LPVARIANT) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:2817dbbc6117
    pub fn VarFix(arg1: LPVARIANT, arg2: LPVARIANT) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:6cd136efa1ce
    pub fn VarIdiv(arg1: LPVARIANT, arg2: LPVARIANT, arg3: LPVARIANT) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:685e089c4bdb
    pub fn VarImp(arg1: LPVARIANT, arg2: LPVARIANT, arg3: LPVARIANT) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:fc27667638ca
    pub fn VarInt(arg1: LPVARIANT, arg2: LPVARIANT) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:11fa1dfe8ed2
    pub fn VarMod(arg1: LPVARIANT, arg2: LPVARIANT, arg3: LPVARIANT) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:fe78d261d154
    pub fn VarMonthName( arg1: ::core::ffi::c_int, arg2: ::core::ffi::c_int, arg3: ULONG, arg4: *mut BSTR, ) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:efa44cb108d1
    pub fn VarMul(arg1: LPVARIANT, arg2: LPVARIANT, arg3: LPVARIANT) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:c45b0b03e5ed
    pub fn VarNeg(arg1: LPVARIANT, arg2: LPVARIANT) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:190c6bd05f0c
    pub fn VarNot(arg1: LPVARIANT, arg2: LPVARIANT) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:a347085435dd
    pub fn VarOr(arg1: LPVARIANT, arg2: LPVARIANT, arg3: LPVARIANT) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:645e5f221efc
    pub fn VarPow(arg1: LPVARIANT, arg2: LPVARIANT, arg3: LPVARIANT) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:8758d11325c9
    pub fn VarSub(arg1: LPVARIANT, arg2: LPVARIANT, arg3: LPVARIANT) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:93455d088d4a
    pub fn VarWeekdayName( arg1: ::core::ffi::c_int, arg2: ::core::ffi::c_int, arg3: ::core::ffi::c_int, arg4: ULONG, arg5: *mut BSTR, ) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:885ee21af6ec
    pub fn VarXor(arg1: LPVARIANT, arg2: LPVARIANT, arg3: LPVARIANT) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:2da50b008a91
    pub fn VariantChangeType( arg1: *mut VARIANTARG, arg2: *const VARIANTARG, arg3: USHORT, arg4: ::core::ffi::c_ushort, ) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:2b9e75060127
    pub fn VariantClear(arg1: *mut VARIANT) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:8c6dc22b6e59
    pub fn VariantCopy(arg1: *mut VARIANTARG, arg2: *const VARIANTARG) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:2c505245827f
    pub fn VariantCopyInd(arg1: *mut VARIANT, arg2: *const VARIANTARG) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:f8a0096d5002
    pub fn VariantTimeToSystemTime(arg1: DOUBLE, arg2: LPSYSTEMTIME) -> INT; // msctf-rust/src/types_i386.rs // gen:60a5f4b8b181
    pub fn lstrcpyW(lpString1: LPWSTR, lpString2: LPCWSTR) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:eea6eb419b40
    pub fn lstrlenW(arg1: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:244f3df56f54
}
// ==== end port resolve ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfExW, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, RtlUnicodeStringPrintf, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbLengthW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfExW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCbLengthW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};
pub use conutils_h::{AnsiText, Binary, CON_STREAM, CON_STREAM_MODE, CON_WRITE_FUNC, ConInitStdStreams, ConInitStdStreamsAndMode, ConMsgPrintf, ConMsgPuts, ConPrintf, ConPrintfV, ConPuts, ConResMsgPrintf, ConResMsgPrintfEx, ConResPrintf, ConResPrintfEx, ConResPrintfV, ConResPuts, ConResPutsEx, ConSetThreadUILanguage, ConStdStreamsSetCacheCodePage, ConStreamGetOSHandle, ConStreamInit, ConStreamInitEx, ConStreamSetCacheCodePage, ConStreamSetMode, ConStreamSetOSHandle, ConStreamWrite, ConWrite, INVALID_CP, K32LoadStringW, PCON_STREAM, StdErr, StdIn, StdOut, UTF16Text, UTF8Text, WideText, csStdErr, csStdIn, csStdOut};
pub use winelist_rust::{list_add_after, list_add_before, list_add_head, list_add_tail, list_count, list_empty, list_head, list_init, list_move_head, list_move_tail, list_next, list_prev, list_remove, list_tail};

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// ==== end port local types ====

// ==== port externs: C functions declared outside the island -- c2rust signature, clang calling convention (generated -- `rustconv port resolve`) ====
extern "C" {
    pub fn _wcsicmp(_Str1: *const u16, _Str2: *const u16) -> ::core::ffi::c_int; // tftpd-rust/src/types_i386.rs
    pub fn parse_script(_: *mut parser_ctx_t, _: *const WCHAR, _: *const WCHAR, _: DWORD) -> HRESULT; // compile.c
    pub fn parser_alloc(_: *mut parser_ctx_t, _: size_t) -> *mut ::core::ffi::c_void; // lex.c
}
pub use crate::types::IID_IInternetHostSecurityManager as SID_SInternetHostSecurityManager; // sdk alias
pub use crate::prelude::_wcsicmp as wcsicmp; // sdk alias
// ==== end port externs ====

// ==== port resolve: wine debug channels (generated) ====
pub static mut __wine_dbch_vbscript: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x76\x62\x73\x63\x72\x69\x70\x74\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch_vbscript_disas: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x76\x62\x73\x63\x72\x69\x70\x74\x5f\x64\x69\x73\x61\x73\x00") },
};
pub static mut __wine_dbch_heap: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x68\x65\x61\x70\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch___default: *mut __wine_debug_channel =
    unsafe { &raw mut __wine_dbch_vbscript };
// ==== end wine debug channels ====

// hand-edited, so kept out of the generated block below (generated_items.py); delete to regenerate
#[macro_export] macro_rules! isinf { ($p0:expr $(,)?) => { ((((((((_finite((($p0) as f64))) as isize == 0) as c_int)) as isize) != 0) && ((((((_isnan((($p0) as f64))) as isize == 0) as c_int)) as isize) != 0)) as c_int) }; }
pub use crate::isinf;

// ==== port macros: SDK header macros, lowered from the preprocessor's own expansion (generated -- re-run `rustconv port macros`) ====
#[macro_export] macro_rules! HRESULT_CODE { ($p0:expr $(,)?) => { (::win32macros_rust::c_arith::c_and($p0, 0xFFFFi32)) }; } // gen:1686272814c2
#[macro_export] macro_rules! HRESULT_FACILITY { ($p0:expr $(,)?) => { (::win32macros_rust::c_arith::c_and((::win32macros_rust::c_arith::c_shr($p0, 16i32)), 0x1FFFi32)) }; } // gen:5ca56fc6acab
#[macro_export] macro_rules! V_ARRAY { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.parray }; } // gen:3d65c5e7153c
#[macro_export] macro_rules! V_ARRAYREF { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.pparray }; } // gen:263b31f92694
#[macro_export] macro_rules! V_BOOL { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.boolVal }; } // gen:10deecc53a7c
#[macro_export] macro_rules! V_BSTR { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.bstrVal }; } // gen:4066e24ecd24
#[macro_export] macro_rules! V_BYREF { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.byref }; } // gen:e9db9ef45dee
#[macro_export] macro_rules! V_DISPATCH { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.pdispVal }; } // gen:6140ee7924c5
#[macro_export] macro_rules! V_DISPATCHREF { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.ppdispVal }; } // gen:6dbed6591581
#[macro_export] macro_rules! V_ERROR { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.scode }; } // gen:d57be90ab767
#[macro_export] macro_rules! V_I2 { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.iVal }; } // gen:de2ee070a5e0
#[macro_export] macro_rules! V_I4 { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.lVal }; } // gen:2acba8bc60fa
#[macro_export] macro_rules! V_ISBYREF { ($p0:expr $(,)?) => { (::win32macros_rust::c_arith::c_and((*$p0).n1.n2.vt, VT_BYREF)) }; } // gen:570cc3d27a80
#[macro_export] macro_rules! V_R8 { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.dblVal }; } // gen:ee78e50acb47
#[macro_export] macro_rules! V_UNKNOWN { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.punkVal }; } // gen:79ae51ee2046
#[macro_export] macro_rules! V_VARIANTREF { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.pvarVal }; } // gen:b322dad263ec
#[macro_export] macro_rules! V_VT { ($p0:expr $(,)?) => { (*$p0).n1.n2.vt }; } // gen:bb0eb6ad6416
pub const CLASS_E_CLASSNOTAVAILABLE: HRESULT = ((0x80040111u32) as HRESULT); // gen:1197fd83f980
pub const CO_E_APPDIDNTREG: HRESULT = ((0x800401FEu32) as HRESULT); // gen:f21fe7542d74
pub const CO_E_APPNOTFOUND: HRESULT = ((0x800401F5u32) as HRESULT); // gen:2af467e7a2a9
pub const CO_E_CLASSSTRING: HRESULT = ((0x800401F3u32) as HRESULT); // gen:6540f65d9a83
pub const CO_E_SERVER_EXEC_FAILURE: HRESULT = ((0x80080005u32) as HRESULT); // gen:c99e807e45a2
pub const DISP_E_ARRAYISLOCKED: HRESULT = ((0x8002000Du32) as HRESULT); // gen:e054e859b7b1
pub const DISP_E_BADINDEX: HRESULT = ((0x8002000Bu32) as HRESULT); // gen:6eb8a8ce45bb
pub const DISP_E_BADPARAMCOUNT: HRESULT = ((0x8002000Eu32) as HRESULT); // gen:d806c8c10a46
pub const DISP_E_BADVARTYPE: HRESULT = ((0x80020008u32) as HRESULT); // gen:fe6e0ba7c0f1
pub const DISP_E_EXCEPTION: HRESULT = ((0x80020009u32) as HRESULT); // gen:ea4562a712b6
pub const DISP_E_MEMBERNOTFOUND: HRESULT = ((0x80020003u32) as HRESULT); // gen:55554da60ac3
pub const DISP_E_NONAMEDARGS: HRESULT = ((0x80020007u32) as HRESULT); // gen:8936b247ad1b
pub const DISP_E_NOTACOLLECTION: HRESULT = ((0x80020011u32) as HRESULT); // gen:a59c85af1f82
pub const DISP_E_OVERFLOW: HRESULT = ((0x8002000Au32) as HRESULT); // gen:e8cc89cf010d
pub const DISP_E_PARAMNOTFOUND: HRESULT = ((0x80020004u32) as HRESULT); // gen:69908e8e1203
pub const DISP_E_PARAMNOTOPTIONAL: HRESULT = ((0x8002000Fu32) as HRESULT); // gen:18616cc891cf
pub const DISP_E_TYPEMISMATCH: HRESULT = ((0x80020005u32) as HRESULT); // gen:beebef7fa6c9
pub const DISP_E_UNKNOWNINTERFACE: HRESULT = ((0x80020001u32) as HRESULT); // gen:e12c5c716d0b
pub const DISP_E_UNKNOWNLCID: HRESULT = ((0x8002000Cu32) as HRESULT); // gen:6c3aca118839
pub const DISP_E_UNKNOWNNAME: HRESULT = ((0x80020006u32) as HRESULT); // gen:73760490f905
pub const E_ACCESSDENIED: HRESULT = ((0x80070005u32) as HRESULT); // gen:97ace9e06777
pub const E_FAIL: HRESULT = ((0x80004005u32) as HRESULT); // gen:1275c1cb9e8d
pub const E_INVALIDARG: HRESULT = ((0x80070057u32) as HRESULT); // gen:cd8a52171603
pub const E_NOINTERFACE: HRESULT = ((0x80004002u32) as HRESULT); // gen:80daa5b2ffa6
pub const E_NOTIMPL: HRESULT = ((0x80004001u32) as HRESULT); // gen:cbf314acc21c
pub const E_OUTOFMEMORY: HRESULT = ((0x8007000Eu32) as HRESULT); // gen:98bee37aa995
pub const E_POINTER: HRESULT = ((0x80004003u32) as HRESULT); // gen:f72eeacc5d42
pub const E_UNEXPECTED: HRESULT = ((0x8000FFFFu32) as HRESULT); // gen:c1fe647c5e73
#[cfg(target_pointer_width = "64")] // gen:ed7c927933be
pub type IActiveScriptDebug = IActiveScriptDebug64;
#[cfg(target_pointer_width = "32")]
pub type IActiveScriptDebug = IActiveScriptDebug32;
#[inline] // gen:96bca49e588b
pub unsafe fn IActiveScriptError_Release(This: *mut IActiveScriptError) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[cfg(target_pointer_width = "64")] // gen:0a20a8a5712a
pub type IActiveScriptParse = IActiveScriptParse64;
#[cfg(target_pointer_width = "32")]
pub type IActiveScriptParse = IActiveScriptParse32;
#[cfg(target_pointer_width = "64")] // gen:1d7b158f571c
pub type IActiveScriptParseProcedure2 = IActiveScriptParseProcedure2_64;
#[cfg(target_pointer_width = "32")]
pub type IActiveScriptParseProcedure2 = IActiveScriptParseProcedure2_32;
#[inline] // gen:7448c429457b
pub unsafe fn IActiveScriptSiteUIControl_GetUIBehavior(This: *mut IActiveScriptSiteUIControl, UicItem: SCRIPTUICITEM, pUicHandling: *mut SCRIPTUICHANDLING) -> HRESULT { ((*(*This).lpVtbl).GetUIBehavior.unwrap_unchecked())(This, UicItem, pUicHandling) } // widl C wrapper
#[inline] // gen:e01636cbeecc
pub unsafe fn IActiveScriptSiteUIControl_Release(This: *mut IActiveScriptSiteUIControl) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:00a0e2247fad
pub unsafe fn IActiveScriptSiteWindow_EnableModeless(This: *mut IActiveScriptSiteWindow, fEnable: BOOL) -> HRESULT { ((*(*This).lpVtbl).EnableModeless.unwrap_unchecked())(This, fEnable) } // widl C wrapper
#[inline] // gen:a2d262a7d7de
pub unsafe fn IActiveScriptSiteWindow_GetWindow(This: *mut IActiveScriptSiteWindow, phwnd: *mut HWND) -> HRESULT { ((*(*This).lpVtbl).GetWindow.unwrap_unchecked())(This, phwnd) } // widl C wrapper
#[inline] // gen:8ad76c52c1e2
pub unsafe fn IActiveScriptSiteWindow_Release(This: *mut IActiveScriptSiteWindow) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:91066cfce4cd
pub unsafe fn IActiveScriptSite_AddRef(This: *mut IActiveScriptSite) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:edce565a11c2
pub unsafe fn IActiveScriptSite_GetItemInfo(This: *mut IActiveScriptSite, pstrName: LPCOLESTR, dwReturnMask: DWORD, ppiunkItem: *mut *mut IUnknown, ppti: *mut *mut ITypeInfo) -> HRESULT { ((*(*This).lpVtbl).GetItemInfo.unwrap_unchecked())(This, pstrName, dwReturnMask, ppiunkItem, ppti) } // widl C wrapper
#[inline] // gen:7a52049b1b2b
pub unsafe fn IActiveScriptSite_GetLCID(This: *mut IActiveScriptSite, plcid: *mut LCID) -> HRESULT { ((*(*This).lpVtbl).GetLCID.unwrap_unchecked())(This, plcid) } // widl C wrapper
#[inline] // gen:fc2a75795541
pub unsafe fn IActiveScriptSite_OnEnterScript(This: *mut IActiveScriptSite) -> HRESULT { ((*(*This).lpVtbl).OnEnterScript.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:4c2e989ff603
pub unsafe fn IActiveScriptSite_OnLeaveScript(This: *mut IActiveScriptSite) -> HRESULT { ((*(*This).lpVtbl).OnLeaveScript.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:56834ff55eb5
pub unsafe fn IActiveScriptSite_OnScriptError(This: *mut IActiveScriptSite, pscripterror: *mut IActiveScriptError) -> HRESULT { ((*(*This).lpVtbl).OnScriptError.unwrap_unchecked())(This, pscripterror) } // widl C wrapper
#[inline] // gen:4dee80ad11ec
pub unsafe fn IActiveScriptSite_OnStateChange(This: *mut IActiveScriptSite, ssScriptState: SCRIPTSTATE) -> HRESULT { ((*(*This).lpVtbl).OnStateChange.unwrap_unchecked())(This, ssScriptState) } // widl C wrapper
#[inline] // gen:89e8ab6fc3c8
pub unsafe fn IActiveScriptSite_QueryInterface(This: *mut IActiveScriptSite, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:814e03ce7647
pub unsafe fn IActiveScriptSite_Release(This: *mut IActiveScriptSite) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:740b333563fc
pub unsafe fn IActiveScript_AddRef(This: *mut IActiveScript) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:a8aa151fdfb5
pub unsafe fn IActiveScript_QueryInterface(This: *mut IActiveScript, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:66052458aa6b
pub unsafe fn IActiveScript_Release(This: *mut IActiveScript) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:6f23f50a8915
pub unsafe fn IBindCtx_Release(This: *mut IBindCtx) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:11144a400000
pub unsafe fn IClassFactoryEx_Release(This: *mut IClassFactoryEx) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:753028696ce2
pub unsafe fn IClassFactory_CreateInstance(This: *mut IClassFactory, pUnkOuter: *mut IUnknown, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).CreateInstance.unwrap_unchecked())(This, pUnkOuter, riid, ppvObject) } // widl C wrapper
#[inline] // gen:cadbabb17eeb
pub unsafe fn IClassFactory_QueryInterface(This: *mut IClassFactory, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:4c7fd74354e9
pub unsafe fn IDispatchEx_AddRef(This: *mut IDispatchEx) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:ce2e1583c751
pub unsafe fn IDispatchEx_GetDispID(This: *mut IDispatchEx, bstrName: BSTR, grfdex: DWORD, pid: *mut DISPID) -> HRESULT { ((*(*This).lpVtbl).GetDispID.unwrap_unchecked())(This, bstrName, grfdex, pid) } // widl C wrapper
#[inline] // gen:c93bd308af8f
pub unsafe fn IDispatchEx_InvokeEx(This: *mut IDispatchEx, id: DISPID, lcid: LCID, wFlags: WORD, pdp: *mut DISPPARAMS, pvarRes: *mut VARIANT, pei: *mut EXCEPINFO, pspCaller: *mut IServiceProvider) -> HRESULT { ((*(*This).lpVtbl).InvokeEx.unwrap_unchecked())(This, id, lcid, wFlags, pdp, pvarRes, pei, pspCaller) } // widl C wrapper
#[inline] // gen:d15e7403d618
pub unsafe fn IDispatchEx_Release(This: *mut IDispatchEx) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:26419aa8cc16
pub unsafe fn IDispatch_AddRef(This: *mut IDispatch) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:56d170a628cb
pub unsafe fn IDispatch_GetIDsOfNames(This: *mut IDispatch, riid: *const IID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT { ((*(*This).lpVtbl).GetIDsOfNames.unwrap_unchecked())(This, riid, rgszNames, cNames, lcid, rgDispId) } // widl C wrapper
#[inline] // gen:0e6599a31c2e
pub unsafe fn IDispatch_Invoke(This: *mut IDispatch, dispIdMember: DISPID, riid: *const IID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).Invoke.unwrap_unchecked())(This, dispIdMember, riid, lcid, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr) } // widl C wrapper
#[inline] // gen:87dc4bda7a0f
pub unsafe fn IDispatch_QueryInterface(This: *mut IDispatch, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:2dd34cc31a72
pub unsafe fn IDispatch_Release(This: *mut IDispatch) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:1acdbf888797
pub unsafe fn IEnumVARIANT_Next(This: *mut IEnumVARIANT, celt: ULONG, rgVar: *mut VARIANT, pCeltFetched: *mut ULONG) -> HRESULT { ((*(*This).lpVtbl).Next.unwrap_unchecked())(This, celt, rgVar, pCeltFetched) } // widl C wrapper
#[inline] // gen:f06278eb0a22
pub unsafe fn IInternetHostSecurityManager_ProcessUrlAction(This: *mut IInternetHostSecurityManager, dwAction: DWORD, pPolicy: *mut BYTE, cbPolicy: DWORD, pContext: *mut BYTE, cbContext: DWORD, dwFlags: DWORD, dwReserved: DWORD) -> HRESULT { ((*(*This).lpVtbl).ProcessUrlAction.unwrap_unchecked())(This, dwAction, pPolicy, cbPolicy, pContext, cbContext, dwFlags, dwReserved) } // widl C wrapper
#[inline] // gen:23bb9fe6cdc7
pub unsafe fn IInternetHostSecurityManager_QueryCustomPolicy(This: *mut IInternetHostSecurityManager, guidKey: *const GUID, ppPolicy: *mut *mut BYTE, pcbPolicy: *mut DWORD, pContext: *mut BYTE, cbContext: DWORD, dwReserved: DWORD) -> HRESULT { ((*(*This).lpVtbl).QueryCustomPolicy.unwrap_unchecked())(This, guidKey, ppPolicy, pcbPolicy, pContext, cbContext, dwReserved) } // widl C wrapper
#[inline] // gen:58a47796e89b
pub unsafe fn IInternetHostSecurityManager_Release(This: *mut IInternetHostSecurityManager) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:8a0ec66b81cb
pub unsafe fn IMatch2_AddRef(This: *mut IMatch2) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:6d4f63d33804
pub unsafe fn IMatch2_GetIDsOfNames(This: *mut IMatch2, riid: *const IID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT { ((*(*This).lpVtbl).GetIDsOfNames.unwrap_unchecked())(This, riid, rgszNames, cNames, lcid, rgDispId) } // widl C wrapper
#[inline] // gen:f76354687632
pub unsafe fn IMatch2_GetTypeInfo(This: *mut IMatch2, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT { ((*(*This).lpVtbl).GetTypeInfo.unwrap_unchecked())(This, iTInfo, lcid, ppTInfo) } // widl C wrapper
#[inline] // gen:749adfa5a3a2
pub unsafe fn IMatch2_GetTypeInfoCount(This: *mut IMatch2, pctinfo: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).GetTypeInfoCount.unwrap_unchecked())(This, pctinfo) } // widl C wrapper
#[inline] // gen:fc12a4433607
pub unsafe fn IMatch2_Invoke(This: *mut IMatch2, dispIdMember: DISPID, riid: *const IID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).Invoke.unwrap_unchecked())(This, dispIdMember, riid, lcid, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr) } // widl C wrapper
#[inline] // gen:290ba4969fc3
pub unsafe fn IMatch2_QueryInterface(This: *mut IMatch2, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:198d6e8a3fc2
pub unsafe fn IMatch2_Release(This: *mut IMatch2) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:f9c25d3b0031
pub unsafe fn IMatch2_get_FirstIndex(This: *mut IMatch2, pFirstIndex: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).get_FirstIndex.unwrap_unchecked())(This, pFirstIndex) } // widl C wrapper
#[inline] // gen:2e85debe2189
pub unsafe fn IMatch2_get_Length(This: *mut IMatch2, pLength: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).get_Length.unwrap_unchecked())(This, pLength) } // widl C wrapper
#[inline] // gen:0c3c2e6b5971
pub unsafe fn IMatch2_get_Value(This: *mut IMatch2, pValue: *mut BSTR) -> HRESULT { ((*(*This).lpVtbl).get_Value.unwrap_unchecked())(This, pValue) } // widl C wrapper
#[inline] // gen:b1b43b3228c2
pub unsafe fn IMatchCollection2_AddRef(This: *mut IMatchCollection2) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:9e02b052c4a7
pub unsafe fn IMatchCollection2_GetIDsOfNames(This: *mut IMatchCollection2, riid: *const IID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT { ((*(*This).lpVtbl).GetIDsOfNames.unwrap_unchecked())(This, riid, rgszNames, cNames, lcid, rgDispId) } // widl C wrapper
#[inline] // gen:eaf14b523909
pub unsafe fn IMatchCollection2_GetTypeInfo(This: *mut IMatchCollection2, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT { ((*(*This).lpVtbl).GetTypeInfo.unwrap_unchecked())(This, iTInfo, lcid, ppTInfo) } // widl C wrapper
#[inline] // gen:90e2ab15ae10
pub unsafe fn IMatchCollection2_GetTypeInfoCount(This: *mut IMatchCollection2, pctinfo: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).GetTypeInfoCount.unwrap_unchecked())(This, pctinfo) } // widl C wrapper
#[inline] // gen:152ff5737728
pub unsafe fn IMatchCollection2_Invoke(This: *mut IMatchCollection2, dispIdMember: DISPID, riid: *const IID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).Invoke.unwrap_unchecked())(This, dispIdMember, riid, lcid, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr) } // widl C wrapper
#[inline] // gen:bcd2c19856c2
pub unsafe fn IMatchCollection2_QueryInterface(This: *mut IMatchCollection2, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:2ad3b7348df0
pub unsafe fn IMatchCollection2_Release(This: *mut IMatchCollection2) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:55a0398702d6
pub unsafe fn IMatchCollection2_get_Count(This: *mut IMatchCollection2, pCount: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).get_Count.unwrap_unchecked())(This, pCount) } // widl C wrapper
#[inline] // gen:47162816e406
pub unsafe fn IMatchCollection2_get_Item(This: *mut IMatchCollection2, index: LONG, ppMatch: *mut *mut IDispatch) -> HRESULT { ((*(*This).lpVtbl).get_Item.unwrap_unchecked())(This, index, ppMatch) } // widl C wrapper
#[inline] // gen:9d1b59dbdbb6
pub unsafe fn IMatchCollection2_get__NewEnum(This: *mut IMatchCollection2, ppEnum: *mut *mut IUnknown) -> HRESULT { ((*(*This).lpVtbl).get__NewEnum.unwrap_unchecked())(This, ppEnum) } // widl C wrapper
#[inline] // gen:e4dd8fbc1708
pub unsafe fn IMoniker_BindToObject(This: *mut IMoniker, pbc: *mut IBindCtx, pmkToLeft: *mut IMoniker, riidResult: *const IID, ppvResult: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).BindToObject.unwrap_unchecked())(This, pbc, pmkToLeft, riidResult, ppvResult) } // widl C wrapper
#[inline] // gen:614795dfe34f
pub unsafe fn IMoniker_Release(This: *mut IMoniker) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:7373530985a5
pub unsafe fn IObjectIdentity_IsEqualObject(This: *mut IObjectIdentity, punk: *mut IUnknown) -> HRESULT { ((*(*This).lpVtbl).IsEqualObject.unwrap_unchecked())(This, punk) } // widl C wrapper
#[inline] // gen:2a15cca34b2d
pub unsafe fn IObjectIdentity_Release(This: *mut IObjectIdentity) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:080577aa1ac2
pub unsafe fn IObjectWithSite_Release(This: *mut IObjectWithSite) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:e132732e6e0a
pub unsafe fn IObjectWithSite_SetSite(This: *mut IObjectWithSite, pUnkSite: *mut IUnknown) -> HRESULT { ((*(*This).lpVtbl).SetSite.unwrap_unchecked())(This, pUnkSite) } // widl C wrapper
#[inline] // gen:6a1409572928
pub unsafe fn IRegExp2_AddRef(This: *mut IRegExp2) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:d20bf51c2fb2
pub unsafe fn IRegExp2_Execute(This: *mut IRegExp2, sourceString: BSTR, ppMatches: *mut *mut IDispatch) -> HRESULT { ((*(*This).lpVtbl).Execute.unwrap_unchecked())(This, sourceString, ppMatches) } // widl C wrapper
#[inline] // gen:c843e79d4d1d
pub unsafe fn IRegExp2_GetIDsOfNames(This: *mut IRegExp2, riid: *const IID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT { ((*(*This).lpVtbl).GetIDsOfNames.unwrap_unchecked())(This, riid, rgszNames, cNames, lcid, rgDispId) } // widl C wrapper
#[inline] // gen:cf2ad08c9b60
pub unsafe fn IRegExp2_GetTypeInfo(This: *mut IRegExp2, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT { ((*(*This).lpVtbl).GetTypeInfo.unwrap_unchecked())(This, iTInfo, lcid, ppTInfo) } // widl C wrapper
#[inline] // gen:f7afcadaac5f
pub unsafe fn IRegExp2_GetTypeInfoCount(This: *mut IRegExp2, pctinfo: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).GetTypeInfoCount.unwrap_unchecked())(This, pctinfo) } // widl C wrapper
#[inline] // gen:104a8796e5db
pub unsafe fn IRegExp2_Invoke(This: *mut IRegExp2, dispIdMember: DISPID, riid: *const IID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).Invoke.unwrap_unchecked())(This, dispIdMember, riid, lcid, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr) } // widl C wrapper
#[inline] // gen:c8226abc5503
pub unsafe fn IRegExp2_QueryInterface(This: *mut IRegExp2, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:706bdbb6801c
pub unsafe fn IRegExp2_Release(This: *mut IRegExp2) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:c1e886ca1390
pub unsafe fn IRegExp2_Replace(This: *mut IRegExp2, sourceString: BSTR, replaceVar: VARIANT, pDestString: *mut BSTR) -> HRESULT { ((*(*This).lpVtbl).Replace.unwrap_unchecked())(This, sourceString, replaceVar, pDestString) } // widl C wrapper
#[inline] // gen:42645c5b4119
pub unsafe fn IRegExp2_Test(This: *mut IRegExp2, sourceString: BSTR, pMatch: *mut VARIANT_BOOL) -> HRESULT { ((*(*This).lpVtbl).Test.unwrap_unchecked())(This, sourceString, pMatch) } // widl C wrapper
#[inline] // gen:294662dacbc5
pub unsafe fn IRegExp2_get_Global(This: *mut IRegExp2, pGlobal: *mut VARIANT_BOOL) -> HRESULT { ((*(*This).lpVtbl).get_Global.unwrap_unchecked())(This, pGlobal) } // widl C wrapper
#[inline] // gen:83b56c5156b8
pub unsafe fn IRegExp2_get_IgnoreCase(This: *mut IRegExp2, pIgnoreCase: *mut VARIANT_BOOL) -> HRESULT { ((*(*This).lpVtbl).get_IgnoreCase.unwrap_unchecked())(This, pIgnoreCase) } // widl C wrapper
#[inline] // gen:47c413e10327
pub unsafe fn IRegExp2_get_Pattern(This: *mut IRegExp2, pPattern: *mut BSTR) -> HRESULT { ((*(*This).lpVtbl).get_Pattern.unwrap_unchecked())(This, pPattern) } // widl C wrapper
#[inline] // gen:5500dc8f0d96
pub unsafe fn IRegExp2_put_Global(This: *mut IRegExp2, pGlobal: VARIANT_BOOL) -> HRESULT { ((*(*This).lpVtbl).put_Global.unwrap_unchecked())(This, pGlobal) } // widl C wrapper
#[inline] // gen:3aae81f05e87
pub unsafe fn IRegExp2_put_IgnoreCase(This: *mut IRegExp2, pIgnoreCase: VARIANT_BOOL) -> HRESULT { ((*(*This).lpVtbl).put_IgnoreCase.unwrap_unchecked())(This, pIgnoreCase) } // widl C wrapper
#[inline] // gen:77e616d499ca
pub unsafe fn IRegExp2_put_Pattern(This: *mut IRegExp2, pPattern: BSTR) -> HRESULT { ((*(*This).lpVtbl).put_Pattern.unwrap_unchecked())(This, pPattern) } // widl C wrapper
#[inline] // gen:95899110c9d2
pub unsafe fn IServiceProvider_QueryService(This: *mut IServiceProvider, guidService: *const GUID, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryService.unwrap_unchecked())(This, guidService, riid, ppvObject) } // widl C wrapper
#[inline] // gen:8748b95f2e30
pub unsafe fn IServiceProvider_Release(This: *mut IServiceProvider) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:6a2c26afbd4a
pub unsafe fn ISubMatches_AddRef(This: *mut ISubMatches) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:9dc1a392cfda
pub unsafe fn ISubMatches_Release(This: *mut ISubMatches) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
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
pub const MK_E_CANTOPENFILE: HRESULT = ((0x800401EAu32) as HRESULT); // gen:c629c8e7bae6
pub const MK_E_INVALIDEXTENSION: HRESULT = ((0x800401E6u32) as HRESULT); // gen:690f2d9c4a62
pub const MK_E_SYNTAX: HRESULT = ((0x800401E4u32) as HRESULT); // gen:6cdf4aa23f4b
pub const MK_E_UNAVAILABLE: HRESULT = ((0x800401E3u32) as HRESULT); // gen:048a0a214630
pub type REFIID = *const IID; // gen:c79168ffaea6
pub const REGDB_E_CLASSNOTREG: HRESULT = ((0x80040154u32) as HRESULT); // gen:b3928eb86c06
pub const STG_E_ACCESSDENIED: HRESULT = ((0x80030005u32) as HRESULT); // gen:273b6a1444cc
pub const STG_E_CANTSAVE: HRESULT = ((0x80030103u32) as HRESULT); // gen:980516456fbe
pub const STG_E_DISKISWRITEPROTECTED: HRESULT = ((0x80030013u32) as HRESULT); // gen:26b55ecce324
pub const STG_E_FILEALREADYEXISTS: HRESULT = ((0x80030050u32) as HRESULT); // gen:4440a21ddfa3
pub const STG_E_FILENOTFOUND: HRESULT = ((0x80030002u32) as HRESULT); // gen:7dd51827812c
pub const STG_E_INSUFFICIENTMEMORY: HRESULT = ((0x80030008u32) as HRESULT); // gen:3e00ce984444
pub const STG_E_INUSE: HRESULT = ((0x80030100u32) as HRESULT); // gen:35697edbfdda
pub const STG_E_INVALIDNAME: HRESULT = ((0x800300FCu32) as HRESULT); // gen:2f8c4514c9cf
pub const STG_E_LOCKVIOLATION: HRESULT = ((0x80030021u32) as HRESULT); // gen:554722fab4ce
pub const STG_E_MEDIUMFULL: HRESULT = ((0x80030070u32) as HRESULT); // gen:31f72f527c59
pub const STG_E_NOMOREFILES: HRESULT = ((0x80030012u32) as HRESULT); // gen:17cc58869f4e
pub const STG_E_NOTCURRENT: HRESULT = ((0x80030101u32) as HRESULT); // gen:110f79710394
pub const STG_E_PATHNOTFOUND: HRESULT = ((0x80030003u32) as HRESULT); // gen:7a009ca469d1
pub const STG_E_READFAULT: HRESULT = ((0x8003001Eu32) as HRESULT); // gen:6de8dd7ad009
pub const STG_E_SHAREVIOLATION: HRESULT = ((0x80030020u32) as HRESULT); // gen:844bdb7cefdd
pub const STG_E_TOOMANYOPENFILES: HRESULT = ((0x80030004u32) as HRESULT); // gen:555f3f818cc9
pub const STG_E_WRITEFAULT: HRESULT = ((0x8003001Du32) as HRESULT); // gen:cece1d5582b3
pub const S_FALSE: HRESULT = ((1) as HRESULT); // gen:b1b8213e7dac
pub const S_OK: HRESULT = ((0) as HRESULT); // gen:9969a2c48b97
pub const TYPE_E_CANTCREATETMPFILE: HRESULT = ((0x80028CA3u32) as HRESULT); // gen:e98225f079d0
pub const TYPE_E_DLLFUNCTIONNOTFOUND: HRESULT = ((0x8002802Fu32) as HRESULT); // gen:0b104294a713
pub const TYPE_E_IOERROR: HRESULT = ((0x80028CA2u32) as HRESULT); // gen:7a668918ca39
pub const TYPE_E_OUTOFBOUNDS: HRESULT = ((0x80028CA1u32) as HRESULT); // gen:0d6a38e7ae6d
pub const TYPE_E_TYPEMISMATCH: HRESULT = ((0x80028CA0u32) as HRESULT); // gen:242f086f51b7
pub const VARIANT_FALSE: VARIANT_BOOL = 0x0usize as VARIANT_BOOL; // gen:80e3b4c527b0
pub const VARIANT_TRUE: VARIANT_BOOL = 0xffffusize as VARIANT_BOOL; // gen:80f078b25726
pub use crate::{HRESULT_CODE, HRESULT_FACILITY, V_ARRAY, V_ARRAYREF, V_BOOL, V_BSTR, V_BYREF, V_DISPATCH, V_DISPATCHREF, V_ERROR, V_I2, V_I4, V_ISBYREF, V_R8, V_UNKNOWN, V_VARIANTREF, V_VT};
// ==== end SDK header macros ====

// hand-edited, so kept out of the generated block below (generated_items.py); delete to regenerate
// dll/win32/vbscript/vbscript.h:387: header-inline `heap_strdupW`
#[allow(dead_code)]
#[inline]
pub unsafe fn heap_strdupW(str: LPCWSTR) -> LPWSTR {
    let mut ret: LPWSTR = core::ptr::null_mut();

    if !str.is_null() {
        let size: DWORD = ((lstrlenW(str) + 1) as DWORD)
            * (core::mem::size_of::<WCHAR>() as DWORD);
        ret = heap_alloc((size) as _) as LPWSTR;
        if !ret.is_null() {
            memcpy(ret as _, str as _, size as _);
        }
    }

    ret
}

// ==== port macros: the module's own C macros (generated -- `rustconv port macros`) ====
// dll/win32/vbscript/regexp.c:333: #define GET_ARG(pc) ((WORD)(((pc)[0] << 8) | (pc)[1])) // gen:8df251fc03cb
#[allow(unused_macros)]
macro_rules! GET_ARG {
    ($pc:expr $(,)?) => {
        ((::win32macros_rust::c_arith::c_or((::win32macros_rust::c_arith::c_shl(((*($pc).add(0)) as WORD), 8i32)), ((*($pc).add(1)) as WORD)))) as WORD
    };
}
#[allow(unused_imports)]
pub(crate) use GET_ARG;
// dll/win32/vbscript/regexp.c:339: #define GET_OFFSET(pc) GET_ARG(pc) // gen:4b437c7a47a9
#[allow(unused_macros)]
macro_rules! GET_OFFSET {
    ($pc:expr $(,)?) => {
        (GET_ARG!($pc))
    };
}
#[allow(unused_imports)]
pub(crate) use GET_OFFSET;
// dll/win32/vbscript/regexp.c:91: #define JS7_ISDEC(c) ((((unsigned)(c)) - '0') <= 9) // gen:9c3686ecffc1
#[allow(unused_macros)]
macro_rules! JS7_ISDEC {
    ($c:expr $(,)?) => {
        ((($c) as u32).wrapping_sub('0' as u32) <= 9)
    };
}
#[allow(unused_imports)]
pub(crate) use JS7_ISDEC;
// dll/win32/vbscript/regexp.c:92: #define JS7_UNDEC(c) ((c) - '0') // gen:2f704c8a0535
#[allow(unused_macros)]
macro_rules! JS7_UNDEC {
    ($c:expr $(,)?) => {
        ((($c) as i32) - ('0' as i32))
    };
}
#[allow(unused_imports)]
pub(crate) use JS7_UNDEC;
// dll/win32/vbscript/regexp.c:50: #define JS_COUNT_OPERATION(a, b)  // gen:4a07c75c3b42
#[allow(unused_macros)]
macro_rules! JS_COUNT_OPERATION {
    ($a:expr, $b:expr $(,)?) => {{ }};
}
#[allow(unused_imports)]
pub(crate) use JS_COUNT_OPERATION;
// dll/win32/vbscript/regexp.c:89: #define JS_ISWORD(c) ((c) < 128 && (isalnum(c) || (c) == '_')) // gen:6e700ad90b73
#[allow(unused_macros)]
macro_rules! JS_ISWORD {
    ($c:expr $(,)?) => {
        ((($c) as i32) < 128 && (isalnum(($c) as i32) != 0 || (($c) as i32) == ('_' as i32)))
    };
}
#[allow(unused_imports)]
pub(crate) use JS_ISWORD;
// dll/win32/vbscript/regexp.c:46: #define JS_ReportErrorNumber(a, b, c, d)  // gen:e05a481a93b6
#[allow(unused_macros)]
macro_rules! JS_ReportErrorNumber {
    ($a:expr, $b:expr, $c:expr, $d:expr $(,)?) => {{ }};
}
#[allow(unused_imports)]
pub(crate) use JS_ReportErrorNumber;
// dll/win32/vbscript/regexp.c:49: #define JS_ReportOutOfMemory(a)  // gen:57da555f4f9b
#[allow(unused_macros)]
macro_rules! JS_ReportOutOfMemory {
    ($a:expr $(,)?) => {{ }};
}
#[allow(unused_imports)]
pub(crate) use JS_ReportOutOfMemory;
// dll/win32/vbscript/regexp.c:452: #define JUMP_OFFSET_HI(off) ((jsbytecode)((off) >> 8)) // gen:e99566646972
#[allow(unused_macros)]
macro_rules! JUMP_OFFSET_HI {
    ($off:expr $(,)?) => {
        ((::win32macros_rust::c_arith::c_shr(($off), 8i32)) as u8)
    };
}
#[allow(unused_imports)]
pub(crate) use JUMP_OFFSET_HI;
// dll/win32/vbscript/regexp.c:453: #define JUMP_OFFSET_LO(off) ((jsbytecode)(off)) // gen:36af6bb5c3de
#[allow(unused_macros)]
macro_rules! JUMP_OFFSET_LO {
    ($off:expr $(,)?) => {
        (($off) as u8)
    };
}
#[allow(unused_imports)]
pub(crate) use JUMP_OFFSET_LO;
// dll/win32/vbscript/vbscript.h:379: #define MAKE_VBSERROR(code) MAKE_HRESULT(SEVERITY_ERROR, FACILITY_VBS, code) // gen:37a199e3304a
#[allow(unused_macros)]
macro_rules! MAKE_VBSERROR {
    ($code:expr $(,)?) => {
        (MAKE_HRESULT(SEVERITY_ERROR, FACILITY_VBS, $code))
    };
}
#[allow(unused_imports)]
pub(crate) use MAKE_VBSERROR;
// dll/win32/vbscript/regexp.c:147: #define REOP_IS_SIMPLE(op) ((op) <= REOP_NCLASS) // gen:83fe94f75f9d
#[allow(unused_macros)]
macro_rules! REOP_IS_SIMPLE {
    ($op:expr $(,)?) => {
        (($op) <= REOP_NCLASS)
    };
}
#[allow(unused_imports)]
pub(crate) use REOP_IS_SIMPLE;
// dll/win32/vbscript/regexp.c:84: #define RE_IS_LETTER(c) (((c >= 'A') && (c <= 'Z')) || ((c >= 'a') && (c <= 'z')) ) // gen:e92651d2409a
#[allow(unused_macros)]
macro_rules! RE_IS_LETTER {
    ($c:expr $(,)?) => {
        (((($c) as i32) >= ('A' as i32) && (($c) as i32) <= ('Z' as i32))
            || ((($c) as i32) >= ('a' as i32) && (($c) as i32) <= ('z' as i32)))
    };
}
#[allow(unused_imports)]
pub(crate) use RE_IS_LETTER;
// dll/win32/vbscript/regexp.c:86: #define RE_IS_LINE_TERM(c) ((c == '\n') || (c == '\r') || (c == LINE_SEPARATOR) || (c == PARA_SEPARATOR)) // gen:7293a1cfef5c
#[allow(unused_macros)]
macro_rules! RE_IS_LINE_TERM {
    ($c:expr $(,)?) => {
        ((($c) as i32) == ('\n' as i32)
            || (($c) as i32) == ('\r' as i32)
            || (($c) as i32) == (LINE_SEPARATOR as i32)
            || (($c) as i32) == (PARA_SEPARATOR as i32))
    };
}
#[allow(unused_imports)]
pub(crate) use RE_IS_LINE_TERM;
// dll/win32/vbscript/regexp.c:44: #define ReportRegExpError(a, b, c)  // gen:970aa9d7f065
#[allow(unused_macros)]
macro_rules! ReportRegExpError {
    ($a:expr, $b:expr, $c:expr $(,)?) => {{ }};
}
#[allow(unused_imports)]
pub(crate) use ReportRegExpError;
// dll/win32/vbscript/regexp.c:45: #define ReportRegExpErrorHelper(a, b, c, d)  // gen:5c1bf8043de1
#[allow(unused_macros)]
macro_rules! ReportRegExpErrorHelper {
    ($a:expr, $b:expr, $c:expr, $d:expr $(,)?) => {{ }};
}
#[allow(unused_imports)]
pub(crate) use ReportRegExpErrorHelper;
// dll/win32/vbscript/regexp.c:334: #define SET_ARG(pc, arg) ((pc)[0] = (jsbytecode) ((arg) >> 8), (pc)[1] = (jsbytecode) (arg)) // gen:6289d8f8a1ac
#[allow(unused_macros)]
macro_rules! SET_ARG {
    ($pc:expr, $arg:expr $(,)?) => {{
        *($pc).add(0) = (::win32macros_rust::c_arith::c_shr(($arg), 8i32)) as u8;
        *($pc).add(1) = ($arg) as u8;
    }};
}
#[allow(unused_imports)]
pub(crate) use SET_ARG;
// dll/win32/vbscript/regexp.h:72: header-inline `alloc_match_state` // gen:8773b3934c1d
#[allow(dead_code)]
#[inline]
pub unsafe fn alloc_match_state(
    regexp: *mut regexp_t,
    pool: *mut heap_pool_t,
    pos: *const WCHAR,
) -> *mut match_state_t {
    let size = core::mem::offset_of!(match_state_t, parens)
        + (*regexp).parenCount as usize * core::mem::size_of::<RECapture>();
    let ret: *mut match_state_t = if !pool.is_null() {
        heap_pool_alloc(pool, size) as *mut match_state_t
    } else {
        heap_alloc(size) as *mut match_state_t
    };
    if ret.is_null() {
        return core::ptr::null_mut();
    }

    (*ret).cp = pos;
    ret
}
// dll/win32/vbscript/vbscript.h:162: header-inline `arg_cnt` // gen:d77863dc69c4
#[allow(dead_code)]
#[inline]
pub unsafe fn arg_cnt(dp: *const DISPPARAMS) -> unsigned {
    (*dp).cArgs - (*dp).cNamedArgs
}
// dll/win32/vbscript/vbscript.h:167: header-inline `get_arg` // gen:f273435c1f0a
#[allow(dead_code)]
#[inline]
pub unsafe fn get_arg(dp: *mut DISPPARAMS, i: DWORD) -> *mut VARIANT {
    (*dp)
        .rgvarg
        .add((*dp).cArgs.wrapping_sub(i).wrapping_sub(1) as usize)
}
// dll/win32/vbscript/regexp.c:48: #define js_ReportOutOfScriptQuota(a)  // gen:e60e0f1419c5
#[allow(unused_macros)]
macro_rules! js_ReportOutOfScriptQuota {
    ($a:expr $(,)?) => {{ }};
}
#[allow(unused_imports)]
pub(crate) use js_ReportOutOfScriptQuota;
// ==== end port macros ====

// ==== port resolve: cross-TU definitions (generated) ====
pub use crate::vbscript::vbscript_main::heap_pool_alloc;
// ==== end cross-TU definitions ====

// ==== vbscript-rust hand additions (hand-written; NOT generated, `rustconv` never rewrites this block) ====
// C type names the translated bodies spell in parameter lists (`unsigned argc`), as jscript's.
pub type unsigned = core::ffi::c_uint;
// winerror.h: `((HRESULT)(((unsigned long)(sev)<<31) | ((unsigned long)(fac)<<16) |
// ((unsigned long)(code))))`. A function, because the generated MAKE_VBSERROR! calls it as one.
pub const fn MAKE_HRESULT(sev: u32, fac: u32, code: u32) -> HRESULT {
    ((sev << 31) | (fac << 16) | code) as HRESULT
}
// guiddef.h:98 `#define IID_NULL GUID_NULL`, the all-zero GUID (as jscript-rust).
pub static GUID_NULL: GUID = GUID { Data1: 0, Data2: 0, Data3: 0, Data4: [0; 8] };
pub static IID_NULL: GUID = GUID_NULL;
// vbscript.h: `#define DEFAULT_UNREACHABLE default: __builtin_unreachable()`. Every site the
// model kept as a bare `DEFAULT_UNREACHABLE;` statement is followed by its own
// `unreachable!()`, so the name only has to exist; a unit const emits no call.
#[allow(non_upper_case_globals)]
pub const DEFAULT_UNREACHABLE: () = ();
unsafe extern "C" {
    // C99 round (half away from zero): from the static CRT (msvcrtex), as global.c's link.
    pub fn round(x: f64) -> f64;
}
