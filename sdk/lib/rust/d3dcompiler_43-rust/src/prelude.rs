//! d3dcompiler_43-rust prelude — the single import surface the translated modules use.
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

// ==== port resolve: tree consensus (generated -- re-run `rustconv port resolve`) ====
pub const BWRITERDECLUSAGE_COLOR: bwriterdeclusage = bwriterdeclusage_BWRITERDECLUSAGE_COLOR; // island enum // gen:d1c781b74e66
pub const BWRITERDECLUSAGE_FOG: bwriterdeclusage = bwriterdeclusage_BWRITERDECLUSAGE_FOG; // island enum // gen:496899704e49
pub const BWRITERDECLUSAGE_POSITION: bwriterdeclusage = bwriterdeclusage_BWRITERDECLUSAGE_POSITION; // island enum // gen:1960df725a26
pub const BWRITERDECLUSAGE_POSITIONT: bwriterdeclusage = bwriterdeclusage_BWRITERDECLUSAGE_POSITIONT; // island enum // gen:0c9c10f6155d
pub const BWRITERDECLUSAGE_PSIZE: bwriterdeclusage = bwriterdeclusage_BWRITERDECLUSAGE_PSIZE; // island enum // gen:dd7c93189ae0
pub const BWRITERDECLUSAGE_TEXCOORD: bwriterdeclusage = bwriterdeclusage_BWRITERDECLUSAGE_TEXCOORD; // island enum // gen:c3c1cbae14d2
pub const BWRITERSIO_ABS: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_ABS; // island enum // gen:8ffb170af506
pub const BWRITERSIO_ADD: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_ADD; // island enum // gen:43107177a9fe
pub const BWRITERSIO_BEM: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_BEM; // island enum // gen:a83510fa5dcf
pub const BWRITERSIO_BREAK: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_BREAK; // island enum // gen:dcb38bc673c5
pub const BWRITERSIO_BREAKC: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_BREAKC; // island enum // gen:0439807d3312
pub const BWRITERSIO_BREAKP: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_BREAKP; // island enum // gen:a2a15985cf7b
pub const BWRITERSIO_CALL: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_CALL; // island enum // gen:ed6aed427a45
pub const BWRITERSIO_CALLNZ: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_CALLNZ; // island enum // gen:521c3d7dbe5a
pub const BWRITERSIO_CMP: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_CMP; // island enum // gen:87321959290c
pub const BWRITERSIO_CND: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_CND; // island enum // gen:fdb5ce6c5b15
pub const BWRITERSIO_COMMENT: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_COMMENT; // island enum // gen:32084da58d43
pub const BWRITERSIO_CRS: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_CRS; // island enum // gen:4109f6b421b7
pub const BWRITERSIO_DCL: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_DCL; // island enum // gen:524aefa288a7
pub const BWRITERSIO_DEF: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_DEF; // island enum // gen:51f1857bf89c
pub const BWRITERSIO_DEFB: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_DEFB; // island enum // gen:eccce50778ff
pub const BWRITERSIO_DEFI: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_DEFI; // island enum // gen:2aba229110bb
pub const BWRITERSIO_DP2ADD: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_DP2ADD; // island enum // gen:4e5ec4879998
pub const BWRITERSIO_DP3: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_DP3; // island enum // gen:1905674253ef
pub const BWRITERSIO_DP4: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_DP4; // island enum // gen:6e9d1d7ea978
pub const BWRITERSIO_DST: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_DST; // island enum // gen:0963d133bc52
pub const BWRITERSIO_DSX: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_DSX; // island enum // gen:396bbeecd9df
pub const BWRITERSIO_DSY: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_DSY; // island enum // gen:e2ca9280e54e
pub const BWRITERSIO_ELSE: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_ELSE; // island enum // gen:b1539b498060
pub const BWRITERSIO_END: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_END; // island enum // gen:c78d534eb0b9
pub const BWRITERSIO_ENDIF: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_ENDIF; // island enum // gen:0867769feb64
pub const BWRITERSIO_ENDLOOP: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_ENDLOOP; // island enum // gen:0246afa78f0f
pub const BWRITERSIO_ENDREP: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_ENDREP; // island enum // gen:064d3015fd1e
pub const BWRITERSIO_EXP: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_EXP; // island enum // gen:dfc613a6ecf6
pub const BWRITERSIO_EXPP: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_EXPP; // island enum // gen:58c34e6a7676
pub const BWRITERSIO_FRC: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_FRC; // island enum // gen:c8945a6e95a5
pub const BWRITERSIO_IF: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_IF; // island enum // gen:ca17a31b135d
pub const BWRITERSIO_IFC: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_IFC; // island enum // gen:b113dac36728
pub const BWRITERSIO_LABEL: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_LABEL; // island enum // gen:803da943e5ee
pub const BWRITERSIO_LIT: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_LIT; // island enum // gen:9afc94edf55e
pub const BWRITERSIO_LOG: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_LOG; // island enum // gen:c6a5af7e13fa
pub const BWRITERSIO_LOGP: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_LOGP; // island enum // gen:e73ef33cda33
pub const BWRITERSIO_LOOP: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_LOOP; // island enum // gen:4b0293ffd94d
pub const BWRITERSIO_LRP: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_LRP; // island enum // gen:d0a14a520aa9
pub const BWRITERSIO_M3x2: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_M3x2; // island enum // gen:da36aca11371
pub const BWRITERSIO_M3x3: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_M3x3; // island enum // gen:4d88714e4707
pub const BWRITERSIO_M3x4: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_M3x4; // island enum // gen:2963fc2b93bb
pub const BWRITERSIO_M4x3: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_M4x3; // island enum // gen:f2abcc6d9ced
pub const BWRITERSIO_M4x4: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_M4x4; // island enum // gen:bec69d992055
pub const BWRITERSIO_MAD: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_MAD; // island enum // gen:1f1e698c4be5
pub const BWRITERSIO_MAX: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_MAX; // island enum // gen:315f7440cd11
pub const BWRITERSIO_MIN: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_MIN; // island enum // gen:e65a80d02324
pub const BWRITERSIO_MOV: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_MOV; // island enum // gen:53e66ff95a7a
pub const BWRITERSIO_MOVA: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_MOVA; // island enum // gen:ef33fb31eec5
pub const BWRITERSIO_MUL: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_MUL; // island enum // gen:8bbe774f2cad
pub const BWRITERSIO_NOP: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_NOP; // island enum // gen:61f3435be372
pub const BWRITERSIO_NRM: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_NRM; // island enum // gen:78777f6c9862
pub const BWRITERSIO_PHASE: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_PHASE; // island enum // gen:9a5c55e82a5f
pub const BWRITERSIO_POW: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_POW; // island enum // gen:812f2309ad25
pub const BWRITERSIO_RCP: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_RCP; // island enum // gen:ed52b8cd9fa0
pub const BWRITERSIO_REP: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_REP; // island enum // gen:3fc29c061fe5
pub const BWRITERSIO_RET: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_RET; // island enum // gen:5aa002b4728a
pub const BWRITERSIO_RSQ: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_RSQ; // island enum // gen:0a83721562b0
pub const BWRITERSIO_SETP: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_SETP; // island enum // gen:43fe06313274
pub const BWRITERSIO_SGE: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_SGE; // island enum // gen:e16922a4ec0e
pub const BWRITERSIO_SGN: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_SGN; // island enum // gen:b85c1066105b
pub const BWRITERSIO_SINCOS: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_SINCOS; // island enum // gen:f56fa2d76d78
pub const BWRITERSIO_SLT: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_SLT; // island enum // gen:62c4edaf26ad
pub const BWRITERSIO_SUB: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_SUB; // island enum // gen:c112dd4f8cf2
pub const BWRITERSIO_TEX: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_TEX; // island enum // gen:fc35859910dd
pub const BWRITERSIO_TEXBEM: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_TEXBEM; // island enum // gen:6c773a1b10f6
pub const BWRITERSIO_TEXBEML: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_TEXBEML; // island enum // gen:53e136fc8ccb
pub const BWRITERSIO_TEXCOORD: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_TEXCOORD; // island enum // gen:51c55c8b372e
pub const BWRITERSIO_TEXDEPTH: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_TEXDEPTH; // island enum // gen:cecbc65012f6
pub const BWRITERSIO_TEXDP3: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_TEXDP3; // island enum // gen:ea0e7051e422
pub const BWRITERSIO_TEXDP3TEX: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_TEXDP3TEX; // island enum // gen:6316c80e846d
pub const BWRITERSIO_TEXKILL: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_TEXKILL; // island enum // gen:6189fb205a6b
pub const BWRITERSIO_TEXLDB: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_TEXLDB; // island enum // gen:068f5455a1cb
pub const BWRITERSIO_TEXLDD: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_TEXLDD; // island enum // gen:d821e5076501
pub const BWRITERSIO_TEXLDL: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_TEXLDL; // island enum // gen:70531e5c2147
pub const BWRITERSIO_TEXLDP: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_TEXLDP; // island enum // gen:4d93e40ac61c
pub const BWRITERSIO_TEXM3x2DEPTH: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_TEXM3x2DEPTH; // island enum // gen:fd96569458a0
pub const BWRITERSIO_TEXM3x2PAD: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_TEXM3x2PAD; // island enum // gen:426e41265916
pub const BWRITERSIO_TEXM3x2TEX: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_TEXM3x2TEX; // island enum // gen:9e40b7931022
pub const BWRITERSIO_TEXM3x3: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_TEXM3x3; // island enum // gen:2ddbca5ae6d4
pub const BWRITERSIO_TEXM3x3PAD: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_TEXM3x3PAD; // island enum // gen:116e664b2d06
pub const BWRITERSIO_TEXM3x3SPEC: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_TEXM3x3SPEC; // island enum // gen:e946491b45fd
pub const BWRITERSIO_TEXM3x3TEX: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_TEXM3x3TEX; // island enum // gen:f0dd83404ffb
pub const BWRITERSIO_TEXM3x3VSPEC: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_TEXM3x3VSPEC; // island enum // gen:21791248117f
pub const BWRITERSIO_TEXREG2AR: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_TEXREG2AR; // island enum // gen:4d659d959dd4
pub const BWRITERSIO_TEXREG2GB: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_TEXREG2GB; // island enum // gen:33e4ce409c08
pub const BWRITERSIO_TEXREG2RGB: bwritershader_instruction_opcode_type = bwritershader_instruction_opcode_type_BWRITERSIO_TEXREG2RGB; // island enum // gen:5444b67b6b29
pub const BWRITERSPDM_MSAMPCENTROID: bwritershader_param_dstmod_type = bwritershader_param_dstmod_type_BWRITERSPDM_MSAMPCENTROID; // island enum // gen:0ff990bbf7e9
pub const BWRITERSPDM_PARTIALPRECISION: bwritershader_param_dstmod_type = bwritershader_param_dstmod_type_BWRITERSPDM_PARTIALPRECISION; // island enum // gen:51f445e6845d
pub const BWRITERSPDM_SATURATE: bwritershader_param_dstmod_type = bwritershader_param_dstmod_type_BWRITERSPDM_SATURATE; // island enum // gen:eee04c2f5330
pub const BWRITERSPR_ADDR: bwritershader_param_register_type = bwritershader_param_register_type_BWRITERSPR_ADDR; // island enum // gen:cd41a30af5c5
pub const BWRITERSPR_ATTROUT: bwritershader_param_register_type = bwritershader_param_register_type_BWRITERSPR_ATTROUT; // island enum // gen:aa36ec230713
pub const BWRITERSPR_COLOROUT: bwritershader_param_register_type = bwritershader_param_register_type_BWRITERSPR_COLOROUT; // island enum // gen:5e12e6d685d9
pub const BWRITERSPR_CONST: bwritershader_param_register_type = bwritershader_param_register_type_BWRITERSPR_CONST; // island enum // gen:1866025f67f9
pub const BWRITERSPR_CONSTBOOL: bwritershader_param_register_type = bwritershader_param_register_type_BWRITERSPR_CONSTBOOL; // island enum // gen:04bdc5b17c70
pub const BWRITERSPR_CONSTINT: bwritershader_param_register_type = bwritershader_param_register_type_BWRITERSPR_CONSTINT; // island enum // gen:b768b51f890e
pub const BWRITERSPR_DEPTHOUT: bwritershader_param_register_type = bwritershader_param_register_type_BWRITERSPR_DEPTHOUT; // island enum // gen:9ba7c6532ff7
pub const BWRITERSPR_INPUT: bwritershader_param_register_type = bwritershader_param_register_type_BWRITERSPR_INPUT; // island enum // gen:dfa43b11dd56
pub const BWRITERSPR_LABEL: bwritershader_param_register_type = bwritershader_param_register_type_BWRITERSPR_LABEL; // island enum // gen:cd863713e666
pub const BWRITERSPR_LOOP: bwritershader_param_register_type = bwritershader_param_register_type_BWRITERSPR_LOOP; // island enum // gen:2168b4c7779c
pub const BWRITERSPR_MISCTYPE: bwritershader_param_register_type = bwritershader_param_register_type_BWRITERSPR_MISCTYPE; // island enum // gen:a695bd030c22
pub const BWRITERSPR_OUTPUT: bwritershader_param_register_type = bwritershader_param_register_type_BWRITERSPR_OUTPUT; // island enum // gen:a292fd18c6b9
pub const BWRITERSPR_PREDICATE: bwritershader_param_register_type = bwritershader_param_register_type_BWRITERSPR_PREDICATE; // island enum // gen:56b069500c9a
pub const BWRITERSPR_RASTOUT: bwritershader_param_register_type = bwritershader_param_register_type_BWRITERSPR_RASTOUT; // island enum // gen:9018bffff94c
pub const BWRITERSPR_SAMPLER: bwritershader_param_register_type = bwritershader_param_register_type_BWRITERSPR_SAMPLER; // island enum // gen:176ee35af5bc
pub const BWRITERSPR_TEMP: bwritershader_param_register_type = bwritershader_param_register_type_BWRITERSPR_TEMP; // island enum // gen:e37c44f66dca
pub const BWRITERSPR_TEXCRDOUT: bwritershader_param_register_type = bwritershader_param_register_type_BWRITERSPR_TEXCRDOUT; // island enum // gen:52755a67afd5
pub const BWRITERSPR_TEXTURE: bwritershader_param_register_type = bwritershader_param_register_type_BWRITERSPR_TEXTURE; // island enum // gen:e04e74638ea1
pub const BWRITERSPSM_ABS: bwritershader_param_srcmod_type = bwritershader_param_srcmod_type_BWRITERSPSM_ABS; // island enum // gen:699ebd4a16d3
pub const BWRITERSPSM_ABSNEG: bwritershader_param_srcmod_type = bwritershader_param_srcmod_type_BWRITERSPSM_ABSNEG; // island enum // gen:107381c84e84
pub const BWRITERSPSM_BIAS: bwritershader_param_srcmod_type = bwritershader_param_srcmod_type_BWRITERSPSM_BIAS; // island enum // gen:a456da790307
pub const BWRITERSPSM_BIASNEG: bwritershader_param_srcmod_type = bwritershader_param_srcmod_type_BWRITERSPSM_BIASNEG; // island enum // gen:bd9cf4ecd0f4
pub const BWRITERSPSM_COMP: bwritershader_param_srcmod_type = bwritershader_param_srcmod_type_BWRITERSPSM_COMP; // island enum // gen:b61883b6d569
pub const BWRITERSPSM_DW: bwritershader_param_srcmod_type = bwritershader_param_srcmod_type_BWRITERSPSM_DW; // island enum // gen:079335e06d34
pub const BWRITERSPSM_DZ: bwritershader_param_srcmod_type = bwritershader_param_srcmod_type_BWRITERSPSM_DZ; // island enum // gen:12630c878244
pub const BWRITERSPSM_NEG: bwritershader_param_srcmod_type = bwritershader_param_srcmod_type_BWRITERSPSM_NEG; // island enum // gen:9f065d6a282f
pub const BWRITERSPSM_NONE: bwritershader_param_srcmod_type = bwritershader_param_srcmod_type_BWRITERSPSM_NONE; // island enum // gen:b2c8d07efb4c
pub const BWRITERSPSM_NOT: bwritershader_param_srcmod_type = bwritershader_param_srcmod_type_BWRITERSPSM_NOT; // island enum // gen:295f3633ae93
pub const BWRITERSPSM_SIGN: bwritershader_param_srcmod_type = bwritershader_param_srcmod_type_BWRITERSPSM_SIGN; // island enum // gen:45b9855cdb11
pub const BWRITERSPSM_SIGNNEG: bwritershader_param_srcmod_type = bwritershader_param_srcmod_type_BWRITERSPSM_SIGNNEG; // island enum // gen:782444ce9cdd
pub const BWRITERSPSM_X2: bwritershader_param_srcmod_type = bwritershader_param_srcmod_type_BWRITERSPSM_X2; // island enum // gen:ab37fb3edce5
pub const BWRITERSPSM_X2NEG: bwritershader_param_srcmod_type = bwritershader_param_srcmod_type_BWRITERSPSM_X2NEG; // island enum // gen:b44961369e86
pub const BWRITERSRO_FOG: bwritervs_rastout_offsets = bwritervs_rastout_offsets_BWRITERSRO_FOG; // island enum // gen:29a838a0efea
pub const BWRITERSRO_POINT_SIZE: bwritervs_rastout_offsets = bwritervs_rastout_offsets_BWRITERSRO_POINT_SIZE; // island enum // gen:87238f730487
pub const BWRITERSRO_POSITION: bwritervs_rastout_offsets = bwritervs_rastout_offsets_BWRITERSRO_POSITION; // island enum // gen:98fe4ad0c9c9
pub const BWRITERSTT_1D: bwritersampler_texture_type = bwritersampler_texture_type_BWRITERSTT_1D; // island enum // gen:7652f2c187f3
pub const BWRITERSTT_2D: bwritersampler_texture_type = bwritersampler_texture_type_BWRITERSTT_2D; // island enum // gen:c7afb552c6df
pub const BWRITERSTT_CUBE: bwritersampler_texture_type = bwritersampler_texture_type_BWRITERSTT_CUBE; // island enum // gen:68b51d7218c5
pub const BWRITERSTT_UNKNOWN: bwritersampler_texture_type = bwritersampler_texture_type_BWRITERSTT_UNKNOWN; // island enum // gen:68dbd86a77c2
pub const BWRITERSTT_VOLUME: bwritersampler_texture_type = bwritersampler_texture_type_BWRITERSTT_VOLUME; // island enum // gen:2e8ee8ea2109
pub const BWRITER_COMPARISON_EQ: bwriter_comparison_type = bwriter_comparison_type_BWRITER_COMPARISON_EQ; // island enum // gen:b362adb0bde4
pub const BWRITER_COMPARISON_GE: bwriter_comparison_type = bwriter_comparison_type_BWRITER_COMPARISON_GE; // island enum // gen:ff318700ad86
pub const BWRITER_COMPARISON_GT: bwriter_comparison_type = bwriter_comparison_type_BWRITER_COMPARISON_GT; // island enum // gen:dc7b7eefddff
pub const BWRITER_COMPARISON_LE: bwriter_comparison_type = bwriter_comparison_type_BWRITER_COMPARISON_LE; // island enum // gen:1c93ff450441
pub const BWRITER_COMPARISON_LT: bwriter_comparison_type = bwriter_comparison_type_BWRITER_COMPARISON_LT; // island enum // gen:61bea770cb2f
pub const BWRITER_COMPARISON_NE: bwriter_comparison_type = bwriter_comparison_type_BWRITER_COMPARISON_NE; // island enum // gen:af16988f9abd
pub const BWRITER_COMPARISON_NONE: bwriter_comparison_type = bwriter_comparison_type_BWRITER_COMPARISON_NONE; // island enum // gen:58dc3b4a707e
pub const CP_ACP: u32 = 0; // advapi32-sys/src/bindgen_amd64.rs // gen:b2344a3cbdb6
pub const D3DCOMPILER_STRIP_DEBUG_INFO: D3DCOMPILER_STRIP_FLAGS = D3DCOMPILER_STRIP_FLAGS_D3DCOMPILER_STRIP_DEBUG_INFO; // island enum // gen:0111cbafefee
pub const D3DCOMPILER_STRIP_REFLECTION_DATA: D3DCOMPILER_STRIP_FLAGS = D3DCOMPILER_STRIP_FLAGS_D3DCOMPILER_STRIP_REFLECTION_DATA; // island enum // gen:5f898b997f69
pub const D3DCOMPILER_STRIP_TEST_BLOBS: D3DCOMPILER_STRIP_FLAGS = D3DCOMPILER_STRIP_FLAGS_D3DCOMPILER_STRIP_TEST_BLOBS; // island enum // gen:8812268cfa3a
pub const D3DSIO_ABS: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_ABS; // island enum // gen:394b99636e00
pub const D3DSIO_ADD: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_ADD; // island enum // gen:7fb92392b699
pub const D3DSIO_BEM: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_BEM; // island enum // gen:b0d04ccda1b9
pub const D3DSIO_BREAK: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_BREAK; // island enum // gen:30c8f272227a
pub const D3DSIO_BREAKC: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_BREAKC; // island enum // gen:a61a20ea590d
pub const D3DSIO_BREAKP: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_BREAKP; // island enum // gen:8ca117ef4342
pub const D3DSIO_CALL: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_CALL; // island enum // gen:2a59bd5dc09d
pub const D3DSIO_CALLNZ: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_CALLNZ; // island enum // gen:539f8b8cde50
pub const D3DSIO_CMP: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_CMP; // island enum // gen:5386e22a6f2c
pub const D3DSIO_CND: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_CND; // island enum // gen:0181e7024f11
pub const D3DSIO_COMMENT: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_COMMENT; // island enum // gen:1009a2d4c4ea
pub const D3DSIO_CRS: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_CRS; // island enum // gen:7065348b0c5a
pub const D3DSIO_DCL: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_DCL; // island enum // gen:8f3b20bf4006
pub const D3DSIO_DEF: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_DEF; // island enum // gen:3c97a948aca1
pub const D3DSIO_DEFB: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_DEFB; // island enum // gen:3ced602287c7
pub const D3DSIO_DEFI: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_DEFI; // island enum // gen:3fb7fbad42c1
pub const D3DSIO_DP2ADD: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_DP2ADD; // island enum // gen:d1a5dcb15da1
pub const D3DSIO_DP3: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_DP3; // island enum // gen:f17d51a36f6b
pub const D3DSIO_DP4: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_DP4; // island enum // gen:a8ba3d284ba0
pub const D3DSIO_DST: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_DST; // island enum // gen:2f789a36a339
pub const D3DSIO_DSX: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_DSX; // island enum // gen:69f4e92dab97
pub const D3DSIO_DSY: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_DSY; // island enum // gen:2df8ec1d5f57
pub const D3DSIO_ELSE: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_ELSE; // island enum // gen:8915796e0c84
pub const D3DSIO_END: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_END; // island enum // gen:93e4e9fdd747
pub const D3DSIO_ENDIF: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_ENDIF; // island enum // gen:40a13fede8f0
pub const D3DSIO_ENDLOOP: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_ENDLOOP; // island enum // gen:2cff78f71140
pub const D3DSIO_ENDREP: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_ENDREP; // island enum // gen:59c48982a4dd
pub const D3DSIO_EXP: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_EXP; // island enum // gen:6db4e220e6d3
pub const D3DSIO_EXPP: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_EXPP; // island enum // gen:14e01e973912
pub const D3DSIO_FRC: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_FRC; // island enum // gen:b5932dc3155e
pub const D3DSIO_IF: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_IF; // island enum // gen:e4dd958c6179
pub const D3DSIO_IFC: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_IFC; // island enum // gen:7a0661c46a96
pub const D3DSIO_LABEL: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_LABEL; // island enum // gen:2f36269e3514
pub const D3DSIO_LIT: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_LIT; // island enum // gen:1b46b5e40821
pub const D3DSIO_LOG: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_LOG; // island enum // gen:80fa4da98975
pub const D3DSIO_LOGP: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_LOGP; // island enum // gen:372c61db47c3
pub const D3DSIO_LOOP: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_LOOP; // island enum // gen:f4de92f666b1
pub const D3DSIO_LRP: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_LRP; // island enum // gen:48db75ce8bb4
pub const D3DSIO_M3x2: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_M3x2; // island enum // gen:fa86fdbce17f
pub const D3DSIO_M3x3: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_M3x3; // island enum // gen:8bc2ed972b85
pub const D3DSIO_M3x4: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_M3x4; // island enum // gen:4a72af16918a
pub const D3DSIO_M4x3: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_M4x3; // island enum // gen:489ca0a98746
pub const D3DSIO_M4x4: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_M4x4; // island enum // gen:c3706df18814
pub const D3DSIO_MAD: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_MAD; // island enum // gen:37691d93afa4
pub const D3DSIO_MAX: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_MAX; // island enum // gen:3df26cb1f296
pub const D3DSIO_MIN: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_MIN; // island enum // gen:7cc2b98c9d8c
pub const D3DSIO_MOV: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_MOV; // island enum // gen:aa7df9e018a0
pub const D3DSIO_MOVA: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_MOVA; // island enum // gen:b878ca2fe981
pub const D3DSIO_MUL: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_MUL; // island enum // gen:1b5fcd45db84
pub const D3DSIO_NOP: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_NOP; // island enum // gen:68c2aea29263
pub const D3DSIO_NRM: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_NRM; // island enum // gen:3a41daf5ff38
pub const D3DSIO_PHASE: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_PHASE; // island enum // gen:33d4755f3c3a
pub const D3DSIO_POW: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_POW; // island enum // gen:cb9831d4858a
pub const D3DSIO_RCP: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_RCP; // island enum // gen:c99fd5219a85
pub const D3DSIO_REP: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_REP; // island enum // gen:c3747697c426
pub const D3DSIO_RET: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_RET; // island enum // gen:9e6790d65d6b
pub const D3DSIO_RSQ: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_RSQ; // island enum // gen:14e8fe7709a0
pub const D3DSIO_SETP: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_SETP; // island enum // gen:fad3603188ae
pub const D3DSIO_SGE: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_SGE; // island enum // gen:ab92c150103e
pub const D3DSIO_SGN: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_SGN; // island enum // gen:a33b83c38974
pub const D3DSIO_SINCOS: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_SINCOS; // island enum // gen:b6af996ef5dc
pub const D3DSIO_SLT: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_SLT; // island enum // gen:5a081367d6d3
pub const D3DSIO_SUB: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_SUB; // island enum // gen:c6cf71829587
pub const D3DSIO_TEX: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_TEX; // island enum // gen:98bb5aa4c865
pub const D3DSIO_TEXBEM: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_TEXBEM; // island enum // gen:9940805a63e0
pub const D3DSIO_TEXBEML: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_TEXBEML; // island enum // gen:800c8d04b289
pub const D3DSIO_TEXCOORD: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_TEXCOORD; // island enum // gen:3caaae9ed1b2
pub const D3DSIO_TEXDEPTH: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_TEXDEPTH; // island enum // gen:41f96934d0bb
pub const D3DSIO_TEXDP3: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_TEXDP3; // island enum // gen:4cf1557869e1
pub const D3DSIO_TEXDP3TEX: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_TEXDP3TEX; // island enum // gen:a43bdc32705f
pub const D3DSIO_TEXKILL: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_TEXKILL; // island enum // gen:094479643f92
pub const D3DSIO_TEXLDD: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_TEXLDD; // island enum // gen:034f249221a7
pub const D3DSIO_TEXLDL: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_TEXLDL; // island enum // gen:32a3bef7b436
pub const D3DSIO_TEXM3x2DEPTH: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_TEXM3x2DEPTH; // island enum // gen:d432426d9037
pub const D3DSIO_TEXM3x2PAD: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_TEXM3x2PAD; // island enum // gen:2186bcf8fa86
pub const D3DSIO_TEXM3x2TEX: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_TEXM3x2TEX; // island enum // gen:1343b35b524d
pub const D3DSIO_TEXM3x3: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_TEXM3x3; // island enum // gen:8784d095ba20
pub const D3DSIO_TEXM3x3PAD: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_TEXM3x3PAD; // island enum // gen:81d6379fe645
pub const D3DSIO_TEXM3x3SPEC: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_TEXM3x3SPEC; // island enum // gen:6bbf117a2873
pub const D3DSIO_TEXM3x3TEX: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_TEXM3x3TEX; // island enum // gen:48a2583d40f0
pub const D3DSIO_TEXM3x3VSPEC: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_TEXM3x3VSPEC; // island enum // gen:33a59f83dc71
pub const D3DSIO_TEXREG2AR: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_TEXREG2AR; // island enum // gen:600d1e5f2c61
pub const D3DSIO_TEXREG2GB: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_TEXREG2GB; // island enum // gen:1aaaedaf9b31
pub const D3DSIO_TEXREG2RGB: _D3DSHADER_INSTRUCTION_OPCODE_TYPE = _D3DSHADER_INSTRUCTION_OPCODE_TYPE_D3DSIO_TEXREG2RGB; // island enum // gen:e9c04a30cdab
pub const D3DSPC_EQ: _D3DSHADER_COMPARISON = _D3DSHADER_COMPARISON_D3DSPC_EQ; // island enum // gen:1f3fca7204f0
pub const D3DSPC_GE: _D3DSHADER_COMPARISON = _D3DSHADER_COMPARISON_D3DSPC_GE; // island enum // gen:da35240279a4
pub const D3DSPC_GT: _D3DSHADER_COMPARISON = _D3DSHADER_COMPARISON_D3DSPC_GT; // island enum // gen:c77387cd1afb
pub const D3DSPC_LE: _D3DSHADER_COMPARISON = _D3DSHADER_COMPARISON_D3DSPC_LE; // island enum // gen:20a8bb0a8fbe
pub const D3DSPC_LT: _D3DSHADER_COMPARISON = _D3DSHADER_COMPARISON_D3DSPC_LT; // island enum // gen:968861b048ae
pub const D3DSPC_NE: _D3DSHADER_COMPARISON = _D3DSHADER_COMPARISON_D3DSPC_NE; // island enum // gen:9c8cb5985c98
pub const D3DSPDM_MSAMPCENTROID: _D3DSHADER_PARAM_DSTMOD_TYPE = _D3DSHADER_PARAM_DSTMOD_TYPE_D3DSPDM_MSAMPCENTROID; // island enum // gen:ff60b7d3673c
pub const D3DSPDM_PARTIALPRECISION: _D3DSHADER_PARAM_DSTMOD_TYPE = _D3DSHADER_PARAM_DSTMOD_TYPE_D3DSPDM_PARTIALPRECISION; // island enum // gen:8b5264cecf1a
pub const D3DSPDM_SATURATE: _D3DSHADER_PARAM_DSTMOD_TYPE = _D3DSHADER_PARAM_DSTMOD_TYPE_D3DSPDM_SATURATE; // island enum // gen:a15862cd852c
pub const D3DSPR_ADDR: _D3DSHADER_PARAM_REGISTER_TYPE = _D3DSHADER_PARAM_REGISTER_TYPE_D3DSPR_ADDR; // island enum // gen:09f373803be0
pub const D3DSPR_ATTROUT: _D3DSHADER_PARAM_REGISTER_TYPE = _D3DSHADER_PARAM_REGISTER_TYPE_D3DSPR_ATTROUT; // island enum // gen:73d9e3642515
pub const D3DSPR_COLOROUT: _D3DSHADER_PARAM_REGISTER_TYPE = _D3DSHADER_PARAM_REGISTER_TYPE_D3DSPR_COLOROUT; // island enum // gen:a729944a2802
pub const D3DSPR_CONST: _D3DSHADER_PARAM_REGISTER_TYPE = _D3DSHADER_PARAM_REGISTER_TYPE_D3DSPR_CONST; // island enum // gen:751854df208b
pub const D3DSPR_CONSTBOOL: _D3DSHADER_PARAM_REGISTER_TYPE = _D3DSHADER_PARAM_REGISTER_TYPE_D3DSPR_CONSTBOOL; // island enum // gen:34903234c56f
pub const D3DSPR_CONSTINT: _D3DSHADER_PARAM_REGISTER_TYPE = _D3DSHADER_PARAM_REGISTER_TYPE_D3DSPR_CONSTINT; // island enum // gen:0855e25504f6
pub const D3DSPR_DEPTHOUT: _D3DSHADER_PARAM_REGISTER_TYPE = _D3DSHADER_PARAM_REGISTER_TYPE_D3DSPR_DEPTHOUT; // island enum // gen:20a88f40cd85
pub const D3DSPR_INPUT: _D3DSHADER_PARAM_REGISTER_TYPE = _D3DSHADER_PARAM_REGISTER_TYPE_D3DSPR_INPUT; // island enum // gen:db1abdd9c8a2
pub const D3DSPR_LABEL: _D3DSHADER_PARAM_REGISTER_TYPE = _D3DSHADER_PARAM_REGISTER_TYPE_D3DSPR_LABEL; // island enum // gen:a3febbd30cf4
pub const D3DSPR_LOOP: _D3DSHADER_PARAM_REGISTER_TYPE = _D3DSHADER_PARAM_REGISTER_TYPE_D3DSPR_LOOP; // island enum // gen:315b6fef41c9
pub const D3DSPR_MISCTYPE: _D3DSHADER_PARAM_REGISTER_TYPE = _D3DSHADER_PARAM_REGISTER_TYPE_D3DSPR_MISCTYPE; // island enum // gen:a767266faaa6
pub const D3DSPR_OUTPUT: _D3DSHADER_PARAM_REGISTER_TYPE = _D3DSHADER_PARAM_REGISTER_TYPE_D3DSPR_OUTPUT; // island enum // gen:cfdbb82d695c
pub const D3DSPR_PREDICATE: _D3DSHADER_PARAM_REGISTER_TYPE = _D3DSHADER_PARAM_REGISTER_TYPE_D3DSPR_PREDICATE; // island enum // gen:31b917458886
pub const D3DSPR_RASTOUT: _D3DSHADER_PARAM_REGISTER_TYPE = _D3DSHADER_PARAM_REGISTER_TYPE_D3DSPR_RASTOUT; // island enum // gen:2a77499f8836
pub const D3DSPR_SAMPLER: _D3DSHADER_PARAM_REGISTER_TYPE = _D3DSHADER_PARAM_REGISTER_TYPE_D3DSPR_SAMPLER; // island enum // gen:3ae2bd4f03e4
pub const D3DSPR_TEMP: _D3DSHADER_PARAM_REGISTER_TYPE = _D3DSHADER_PARAM_REGISTER_TYPE_D3DSPR_TEMP; // island enum // gen:deb1a8b1c6b1
pub const D3DSPR_TEXCRDOUT: _D3DSHADER_PARAM_REGISTER_TYPE = _D3DSHADER_PARAM_REGISTER_TYPE_D3DSPR_TEXCRDOUT; // island enum // gen:95a2e512c7e2
pub const D3DSPR_TEXTURE: _D3DSHADER_PARAM_REGISTER_TYPE = _D3DSHADER_PARAM_REGISTER_TYPE_D3DSPR_TEXTURE; // island enum // gen:e1fe7f08fb60
pub const D3DSPSM_ABS: _D3DSHADER_PARAM_SRCMOD_TYPE = _D3DSHADER_PARAM_SRCMOD_TYPE_D3DSPSM_ABS; // island enum // gen:07f3cc07526c
pub const D3DSPSM_ABSNEG: _D3DSHADER_PARAM_SRCMOD_TYPE = _D3DSHADER_PARAM_SRCMOD_TYPE_D3DSPSM_ABSNEG; // island enum // gen:41573ed61863
pub const D3DSPSM_BIAS: _D3DSHADER_PARAM_SRCMOD_TYPE = _D3DSHADER_PARAM_SRCMOD_TYPE_D3DSPSM_BIAS; // island enum // gen:31cbbe05f1d6
pub const D3DSPSM_BIASNEG: _D3DSHADER_PARAM_SRCMOD_TYPE = _D3DSHADER_PARAM_SRCMOD_TYPE_D3DSPSM_BIASNEG; // island enum // gen:af3c01124ca5
pub const D3DSPSM_COMP: _D3DSHADER_PARAM_SRCMOD_TYPE = _D3DSHADER_PARAM_SRCMOD_TYPE_D3DSPSM_COMP; // island enum // gen:36b756e06818
pub const D3DSPSM_DW: _D3DSHADER_PARAM_SRCMOD_TYPE = _D3DSHADER_PARAM_SRCMOD_TYPE_D3DSPSM_DW; // island enum // gen:224eb48db59b
pub const D3DSPSM_DZ: _D3DSHADER_PARAM_SRCMOD_TYPE = _D3DSHADER_PARAM_SRCMOD_TYPE_D3DSPSM_DZ; // island enum // gen:bc880c2ed53f
pub const D3DSPSM_NEG: _D3DSHADER_PARAM_SRCMOD_TYPE = _D3DSHADER_PARAM_SRCMOD_TYPE_D3DSPSM_NEG; // island enum // gen:caae7d6e0980
pub const D3DSPSM_NONE: _D3DSHADER_PARAM_SRCMOD_TYPE = _D3DSHADER_PARAM_SRCMOD_TYPE_D3DSPSM_NONE; // island enum // gen:20b81f918dd3
pub const D3DSPSM_NOT: _D3DSHADER_PARAM_SRCMOD_TYPE = _D3DSHADER_PARAM_SRCMOD_TYPE_D3DSPSM_NOT; // island enum // gen:9b59667e621e
pub const D3DSPSM_SIGN: _D3DSHADER_PARAM_SRCMOD_TYPE = _D3DSHADER_PARAM_SRCMOD_TYPE_D3DSPSM_SIGN; // island enum // gen:a3d5067867bd
pub const D3DSPSM_SIGNNEG: _D3DSHADER_PARAM_SRCMOD_TYPE = _D3DSHADER_PARAM_SRCMOD_TYPE_D3DSPSM_SIGNNEG; // island enum // gen:ef9742700965
pub const D3DSPSM_X2: _D3DSHADER_PARAM_SRCMOD_TYPE = _D3DSHADER_PARAM_SRCMOD_TYPE_D3DSPSM_X2; // island enum // gen:9e35b53e8736
pub const D3DSPSM_X2NEG: _D3DSHADER_PARAM_SRCMOD_TYPE = _D3DSHADER_PARAM_SRCMOD_TYPE_D3DSPSM_X2NEG; // island enum // gen:e5989ba95910
pub const D3DSRO_FOG: _D3DVS_RASTOUT_OFFSETS = _D3DVS_RASTOUT_OFFSETS_D3DSRO_FOG; // island enum // gen:bb7b092c13f4
pub const D3DSRO_POINT_SIZE: _D3DVS_RASTOUT_OFFSETS = _D3DVS_RASTOUT_OFFSETS_D3DSRO_POINT_SIZE; // island enum // gen:96d474cbeab9
pub const D3DSRO_POSITION: _D3DVS_RASTOUT_OFFSETS = _D3DVS_RASTOUT_OFFSETS_D3DSRO_POSITION; // island enum // gen:9d408f7972b4
pub const D3DSTT_1D: _D3DSAMPLER_TEXTURE_TYPE = _D3DSAMPLER_TEXTURE_TYPE_D3DSTT_1D; // island enum // gen:077a8c5c2cf1
pub const D3DSTT_2D: _D3DSAMPLER_TEXTURE_TYPE = _D3DSAMPLER_TEXTURE_TYPE_D3DSTT_2D; // island enum // gen:5aa32348e6f5
pub const D3DSTT_CUBE: _D3DSAMPLER_TEXTURE_TYPE = _D3DSAMPLER_TEXTURE_TYPE_D3DSTT_CUBE; // island enum // gen:a4e5f21673d1
pub const D3DSTT_UNKNOWN: _D3DSAMPLER_TEXTURE_TYPE = _D3DSAMPLER_TEXTURE_TYPE_D3DSTT_UNKNOWN; // island enum // gen:005fbdb39177
pub const D3DSTT_VOLUME: _D3DSAMPLER_TEXTURE_TYPE = _D3DSAMPLER_TEXTURE_TYPE_D3DSTT_VOLUME; // island enum // gen:a0cb5d8532d3
pub const D3DVS_ADDRMODE_RELATIVE: _D3DVS_ADDRESSMODE_TYPE = _D3DVS_ADDRESSMODE_TYPE_D3DVS_ADDRMODE_RELATIVE; // island enum // gen:ae90e2a1825d
pub const D3D_BLOB_ALL_SIGNATURE_BLOB: D3D_BLOB_PART = D3D_BLOB_PART_D3D_BLOB_ALL_SIGNATURE_BLOB; // island enum // gen:0b32b78c9201
pub const D3D_BLOB_DEBUG_INFO: D3D_BLOB_PART = D3D_BLOB_PART_D3D_BLOB_DEBUG_INFO; // island enum // gen:236a28f8599d
pub const D3D_BLOB_DEBUG_NAME: D3D_BLOB_PART = D3D_BLOB_PART_D3D_BLOB_DEBUG_NAME; // island enum // gen:0045e400b279
pub const D3D_BLOB_INPUT_AND_OUTPUT_SIGNATURE_BLOB: D3D_BLOB_PART = D3D_BLOB_PART_D3D_BLOB_INPUT_AND_OUTPUT_SIGNATURE_BLOB; // island enum // gen:dbc9806baeed
pub const D3D_BLOB_INPUT_SIGNATURE_BLOB: D3D_BLOB_PART = D3D_BLOB_PART_D3D_BLOB_INPUT_SIGNATURE_BLOB; // island enum // gen:2b71f07e3512
pub const D3D_BLOB_LEGACY_SHADER: D3D_BLOB_PART = D3D_BLOB_PART_D3D_BLOB_LEGACY_SHADER; // island enum // gen:06dccbf825b8
pub const D3D_BLOB_OUTPUT_SIGNATURE_BLOB: D3D_BLOB_PART = D3D_BLOB_PART_D3D_BLOB_OUTPUT_SIGNATURE_BLOB; // island enum // gen:1c7840b85017
pub const D3D_BLOB_PATCH_CONSTANT_SIGNATURE_BLOB: D3D_BLOB_PART = D3D_BLOB_PART_D3D_BLOB_PATCH_CONSTANT_SIGNATURE_BLOB; // island enum // gen:5b7056ca4d6e
pub const D3D_BLOB_PDB: D3D_BLOB_PART = D3D_BLOB_PART_D3D_BLOB_PDB; // island enum // gen:8ea06b660f4b
pub const D3D_BLOB_PRIVATE_DATA: D3D_BLOB_PART = D3D_BLOB_PART_D3D_BLOB_PRIVATE_DATA; // island enum // gen:02dfe5bbc531
pub const D3D_BLOB_ROOT_SIGNATURE: D3D_BLOB_PART = D3D_BLOB_PART_D3D_BLOB_ROOT_SIGNATURE; // island enum // gen:e0ce3197d90a
pub const D3D_BLOB_TEST_ALTERNATE_SHADER: D3D_BLOB_PART = D3D_BLOB_PART_D3D_BLOB_TEST_ALTERNATE_SHADER; // island enum // gen:659976985757
pub const D3D_BLOB_TEST_COMPILE_DETAILS: D3D_BLOB_PART = D3D_BLOB_PART_D3D_BLOB_TEST_COMPILE_DETAILS; // island enum // gen:193aacf89127
pub const D3D_BLOB_TEST_COMPILE_PERF: D3D_BLOB_PART = D3D_BLOB_PART_D3D_BLOB_TEST_COMPILE_PERF; // island enum // gen:d5ed5a5172ea
pub const D3D_BLOB_TEST_COMPILE_REPORT: D3D_BLOB_PART = D3D_BLOB_PART_D3D_BLOB_TEST_COMPILE_REPORT; // island enum // gen:01f9a6a2f347
pub const D3D_BLOB_XNA_PREPASS_SHADER: D3D_BLOB_PART = D3D_BLOB_PART_D3D_BLOB_XNA_PREPASS_SHADER; // island enum // gen:86357fc3aab3
pub const D3D_BLOB_XNA_SHADER: D3D_BLOB_PART = D3D_BLOB_PART_D3D_BLOB_XNA_SHADER; // island enum // gen:96118601f7eb
pub const PARSE_ERR: parse_status = parse_status_PARSE_ERR; // island enum // gen:22aa47b97c68
pub const PARSE_SUCCESS: parse_status = parse_status_PARSE_SUCCESS; // island enum // gen:97d96c1ff205
pub const PARSE_WARN: parse_status = parse_status_PARSE_WARN; // island enum // gen:8c01c2910d90
pub const ST_PIXEL: shader_type = shader_type_ST_PIXEL; // island enum // gen:b0d7d3e5e7b3
pub const ST_VERTEX: shader_type = shader_type_ST_VERTEX; // island enum // gen:44b7055cccf7
pub const VKD3D_ERROR: vkd3d_result = vkd3d_result_VKD3D_ERROR; // island enum // gen:06f062a7880b
pub const VKD3D_ERROR_INVALID_ARGUMENT: vkd3d_result = vkd3d_result_VKD3D_ERROR_INVALID_ARGUMENT; // island enum // gen:0ded9f4f4d7b
pub const VKD3D_ERROR_INVALID_SHADER: vkd3d_result = vkd3d_result_VKD3D_ERROR_INVALID_SHADER; // island enum // gen:0d31d48c2ef6
pub const VKD3D_ERROR_NOT_IMPLEMENTED: vkd3d_result = vkd3d_result_VKD3D_ERROR_NOT_IMPLEMENTED; // island enum // gen:ba3fc0966d5e
pub const VKD3D_ERROR_OUT_OF_MEMORY: vkd3d_result = vkd3d_result_VKD3D_ERROR_OUT_OF_MEMORY; // island enum // gen:c19aa60976e6
pub const VKD3D_OK: vkd3d_result = vkd3d_result_VKD3D_OK; // island enum // gen:f31b8955f3bd
pub const VKD3D_SHADER_LOG_INFO: vkd3d_shader_log_level = vkd3d_shader_log_level_VKD3D_SHADER_LOG_INFO; // island enum // gen:fc555ac26dfa
pub const VKD3D_SHADER_LOG_NONE: vkd3d_shader_log_level = vkd3d_shader_log_level_VKD3D_SHADER_LOG_NONE; // island enum // gen:80a28770486b
pub const VKD3D_SHADER_SOURCE_D3D_BYTECODE: vkd3d_shader_source_type = vkd3d_shader_source_type_VKD3D_SHADER_SOURCE_D3D_BYTECODE; // island enum // gen:6ef851cb85ad
pub const VKD3D_SHADER_SOURCE_DXBC_TPF: vkd3d_shader_source_type = vkd3d_shader_source_type_VKD3D_SHADER_SOURCE_DXBC_TPF; // island enum // gen:b4ebef77e9d6
pub const VKD3D_SHADER_SOURCE_NONE: vkd3d_shader_source_type = vkd3d_shader_source_type_VKD3D_SHADER_SOURCE_NONE; // island enum // gen:f5c4f8b36ba3
pub const VKD3D_SHADER_STRUCTURE_TYPE_COMPILE_INFO: vkd3d_shader_structure_type = vkd3d_shader_structure_type_VKD3D_SHADER_STRUCTURE_TYPE_COMPILE_INFO; // island enum // gen:1c9428a25d85
pub const VKD3D_SHADER_TARGET_D3D_ASM: vkd3d_shader_target_type = vkd3d_shader_target_type_VKD3D_SHADER_TARGET_D3D_ASM; // island enum // gen:ee642f7dc85f
pub const VKD3D_SHADER_TARGET_NONE: vkd3d_shader_target_type = vkd3d_shader_target_type_VKD3D_SHADER_TARGET_NONE; // island enum // gen:c6dc91e8e6fa
pub const __WINE_DBCL_ERR: __wine_debug_class = 1; // appwiz-rust/src/prelude.rs // gen:dac17581090a
pub const __WINE_DBCL_TRACE: __wine_debug_class = 3; // activeds-rust/src/prelude.rs // gen:845fcd2ce5ae
extern "C" {
    pub fn calloc(arg1: ::core::ffi::c_uint, arg2: ::core::ffi::c_uint) -> *mut ::core::ffi::c_void; // msvcrt-sys/src/bindgen_i386.rs // gen:d3193c100ce5
    pub fn free(p: *mut c_void); // activeds-rust/src/prelude.rs // gen:0ad441c3c230
    pub fn malloc(size: usize) -> *mut c_void; // activeds-rust/src/prelude.rs // gen:86a212c6fd14
    pub fn memchr(s: *const c_void, c: i32, n: usize) -> *mut c_void; // cmd-rust/src/prelude.rs // gen:40376f9ab53d
    pub fn realloc(p: *mut c_void, size: usize) -> *mut c_void; // activeds-rust/src/prelude.rs // gen:ce18447a16eb
    pub fn vkd3d_shader_compile( compile_info: *const vkd3d_shader_compile_info, out: *mut vkd3d_shader_code, messages: *mut *mut ::core::ffi::c_char, ) -> ::core::ffi::c_int; // d3dwine-rust/src/prelude.rs // gen:5f1fa6e034a8
    pub fn vkd3d_shader_free_dxbc(dxbc: *mut vkd3d_shader_dxbc_desc); // d3d10-rust/src/prelude.rs // gen:f46861b29b27
    pub fn vkd3d_shader_free_messages(messages: *mut ::core::ffi::c_char); // d3dwine-rust/src/prelude.rs // gen:becc4f05a8f2
    pub fn vkd3d_shader_free_shader_code(code: *mut vkd3d_shader_code); // d3dwine-rust/src/prelude.rs // gen:51aca8b4f34a
    pub fn vkd3d_shader_parse_dxbc( dxbc: *const vkd3d_shader_code, flags: u32, desc: *mut vkd3d_shader_dxbc_desc, messages: *mut *mut ::core::ffi::c_char, ) -> ::core::ffi::c_int; // d3d10-rust/src/prelude.rs // gen:eff492289a81
    pub fn wine_dbg_sprintf(format: *const ::core::ffi::c_char, ...) -> *const ::core::ffi::c_char; // winegdi-rust/src/types_i386.rs // gen:64f2d13938b7
}
extern "system" {
    pub fn CloseHandle(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:4a43278b42fd
    pub fn CreateFileA( arg1: LPCSTR, arg2: DWORD, arg3: DWORD, arg4: LPSECURITY_ATTRIBUTES, arg5: DWORD, arg6: DWORD, arg7: HANDLE, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:1313a31ff51f
    pub fn CreateFileW( arg1: LPCWSTR, arg2: DWORD, arg3: DWORD, arg4: LPSECURITY_ATTRIBUTES, arg5: DWORD, arg6: DWORD, arg7: HANDLE, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:90b2fdf62411
    pub fn EnterCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:b4d73724c7aa
    pub fn GetCurrentDirectoryA(arg1: DWORD, arg2: LPSTR) -> DWORD; // aclui-rust/src/types_i386.rs // gen:299ab07cf23d
    pub fn GetFileSize(arg1: HANDLE, arg2: PDWORD) -> DWORD; // aclui-rust/src/types_i386.rs // gen:8fafee364f22
    pub fn GetLastError() -> DWORD; // aclui-rust/src/types_i386.rs // gen:50e246193424
    pub fn LeaveCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:d32c25758174
    pub fn ReadFile( arg1: HANDLE, arg2: PVOID, arg3: DWORD, arg4: PDWORD, arg5: LPOVERLAPPED, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:49bda6930c6d
    pub fn WideCharToMultiByte( arg1: UINT, arg2: DWORD, arg3: LPCWSTR, arg4: ::core::ffi::c_int, arg5: LPSTR, arg6: ::core::ffi::c_int, arg7: LPCSTR, arg8: LPBOOL, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:0e129f7cfff2
    pub fn WriteFile( arg1: HANDLE, arg2: LPCVOID, arg3: DWORD, arg4: LPDWORD, arg5: LPOVERLAPPED, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:5af3a6d97065
    pub fn vkd3d_D3DCompile2VKD3D( data: *const ::core::ffi::c_void, data_size: SIZE_T, filename: *const ::core::ffi::c_char, defines: *const D3D_SHADER_MACRO, include: *mut ID3DInclude, entrypoint: *const ::core::ffi::c_char, target: *const ::core::ffi::c_char, flags: UINT, effect_flags: UINT, secondary_flags: UINT, secondary_data: *const ::core::ffi::c_void, secondary_data_size: SIZE_T, shader: *mut *mut ID3DBlob, error_messages: *mut *mut ID3DBlob, compiler_version: ::core::ffi::c_uint, ) -> HRESULT; // d3dx9_36-rust/src/prelude.rs // gen:68245752e689
}
// ==== end port resolve ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfExW, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, RtlUnicodeStringPrintf, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbLengthW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfExW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCbLengthW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};
pub use conutils_h::{AnsiText, Binary, CON_STREAM, CON_STREAM_MODE, CON_WRITE_FUNC, ConInitStdStreams, ConInitStdStreamsAndMode, ConMsgPrintf, ConMsgPuts, ConPrintf, ConPrintfV, ConPuts, ConResMsgPrintf, ConResMsgPrintfEx, ConResPrintf, ConResPrintfEx, ConResPrintfV, ConResPuts, ConResPutsEx, ConSetThreadUILanguage, ConStdStreamsSetCacheCodePage, ConStreamGetOSHandle, ConStreamInit, ConStreamInitEx, ConStreamSetCacheCodePage, ConStreamSetMode, ConStreamSetOSHandle, ConStreamWrite, ConWrite, INVALID_CP, K32LoadStringW, PCON_STREAM, StdErr, StdIn, StdOut, UTF16Text, UTF8Text, WideText, csStdErr, csStdIn, csStdOut};
pub use winelist_rust::{list_add_after, list_add_before, list_add_head, list_add_tail, list_count, list_empty, list_head, list_init, list_move_head, list_move_tail, list_next, list_prev, list_remove, list_tail};

// The cell's D3D_COMPILER_VERSION (33..47). One body serves thirteen cells; each compiles
// dll/directx/wine/d3dcompiler_43/compiler_version.c with its own value, so the version is
// read from there, never baked in (a const here was 43 in every cell).
extern "C" {
    static __d3dcompiler_version: ::core::ffi::c_uint;
}
#[inline]
pub fn d3d_compiler_version() -> u32 {
    unsafe { __d3dcompiler_version }
}

// ==== port facts: constants evaluated by clang from the C headers (generated -- `rustconv port resolve`) ====
pub const DXBC_HEADER_SIZE: u32 = 0x20; // clang, blob.c
pub const TAG_Aon9: DWORD = 0x396E6F41; // clang, blob.c
pub const TAG_DXBC: DWORD = 0x43425844; // clang, compiler.c
pub const TAG_ISGN: DWORD = 0x4E475349; // clang, blob.c
pub const TAG_OSG5: DWORD = 0x3547534F; // clang, blob.c
pub const TAG_OSGN: DWORD = 0x4E47534F; // clang, blob.c
pub const TAG_PCSG: DWORD = 0x47534350; // clang, blob.c
pub const TAG_RDEF: DWORD = 0x46454452; // clang, blob.c
pub const TAG_SDBG: DWORD = 0x47424453; // clang, blob.c
pub const TAG_STAT: DWORD = 0x54415453; // clang, blob.c
pub const TAG_XNAP: DWORD = 0x50414E58; // clang, blob.c
pub const TAG_XNAS: DWORD = 0x53414E58; // clang, blob.c
// ==== end port facts ====

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// ==== end port local types ====

// ==== port externs: C functions declared outside the island -- c2rust signature, clang calling convention (generated -- `rustconv port resolve`) ====
extern "C" {
    pub fn SlAssembleShader(
        text: *const ::core::ffi::c_char,
        messages: *mut *mut ::core::ffi::c_char,
    ) -> *mut bwriter_shader; // compiler.c
    pub fn __wine_dbg_get_channel_flags(channel: *mut __wine_debug_channel) -> ::core::ffi::c_uchar; // compiler.c
    pub fn asmparser_message(ctx: *mut asm_parser, fmt: *const ::core::ffi::c_char, ...); // asmparser.c
    pub fn ros_dbg_log(
        cls: __wine_debug_class,
        ch: *mut __wine_debug_channel,
        file: *const ::core::ffi::c_char,
        func: *const ::core::ffi::c_char,
        line: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int; // asmparser.c
    pub fn strcpy(
        _Dest: *mut ::core::ffi::c_char,
        _Source: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char; // compiler.c
    pub fn strlen(_Str: *const ::core::ffi::c_char) -> size_t; // compiler.c
    pub fn strrchr(
        _Str: *const ::core::ffi::c_char,
        _Ch: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char; // compiler.c
    pub fn vkd3d_shader_serialize_dxbc(
        section_count: size_t,
        sections: *const vkd3d_shader_dxbc_section_desc,
        dxbc: *mut vkd3d_shader_code,
        messages: *mut *mut ::core::ffi::c_char,
    ) -> ::core::ffi::c_int; // blob.c
}
extern "system" {
    pub fn vkd3d_D3DPreprocess(
        data: *const ::core::ffi::c_void,
        size: SIZE_T,
        filename: *const ::core::ffi::c_char,
        macros: *const D3D_SHADER_MACRO,
        include: *mut ID3DInclude,
        preprocessed_blob: *mut *mut ID3DBlob,
        messages_blob: *mut *mut ID3DBlob,
    ) -> HRESULT; // compiler.c
    pub fn vkd3d_D3DReflectVKD3D(
        data: *const ::core::ffi::c_void,
        data_size: SIZE_T,
        iid: *const IID,
        reflection: *mut *mut ::core::ffi::c_void,
        version: ::core::ffi::c_uint,
    ) -> HRESULT; // reflection.c
}
// ==== end port externs ====

// ==== port resolve: wine debug channels (generated) ====
pub type __wine_debug_class = ::core::ffi::c_int; // enum, wine/debug.h
#[repr(C)]
pub struct __wine_debug_channel { // wine/debug.h
    pub flags: ::core::ffi::c_uchar,
    pub name: [::core::ffi::c_char; 15],
}
pub static mut __wine_dbch_asmshader: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x61\x73\x6d\x73\x68\x61\x64\x65\x72\x00\x00\x00\x00\x00\x00") },
};
// msvcrt exports the C99 name as _vsnprintf (as in d3dwine's prelude).
extern "C" {
    #[link_name = "_vsnprintf"]
    pub fn vsnprintf(buf: *mut ::core::ffi::c_char, n: usize, fmt: *const ::core::ffi::c_char, ap: va_list) -> ::core::ffi::c_int;
}
pub static mut __wine_dbch_parsed_shader: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x70\x61\x72\x73\x65\x64\x5f\x73\x68\x61\x64\x65\x72\x00\x00") },
};
pub static mut __wine_dbch_d3dcompiler: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x64\x33\x64\x63\x6f\x6d\x70\x69\x6c\x65\x72\x00\x00\x00\x00") },
};
pub static mut __wine_dbch___default: *mut __wine_debug_channel =
    unsafe { &raw mut __wine_dbch_asmshader };
// ==== end wine debug channels ====

// ==== port resolve: INITGUID storage (generated) ====
#[no_mangle]
pub static IID_ID3D10Blob: GUID = GUID { Data1: 0x8ba5fb08, Data2: 0x5195, Data3: 0x40e2, Data4: [0xac, 0x58, 0x0d, 0x98, 0x9c, 0x3a, 0x01, 0x02] };
#[no_mangle]
pub static IID_ID3D11FunctionLinkingGraph: GUID = GUID { Data1: 0x54133220, Data2: 0x1ce8, Data3: 0x43d3, Data4: [0x82, 0x36, 0x98, 0x55, 0xc5, 0xce, 0xec, 0xff] };
#[no_mangle]
pub static IID_ID3D11Linker: GUID = GUID { Data1: 0x59a6cd0e, Data2: 0xe10d, Data3: 0x4c1f, Data4: [0x88, 0xc0, 0x63, 0xab, 0xa1, 0xda, 0xf3, 0x0e] };
// ==== end INITGUID storage ====

// ==== port macros: SDK header macros, lowered from the preprocessor's own expansion (generated -- re-run `rustconv port macros`) ====
#[macro_export] macro_rules! D3DPS_VERSION { ($p0:expr, $p1:expr $(,)?) => { ((0xFFFF0000u32 | ((($p0) as u32) << 8)) | (($p1) as u32)) }; } // gen:4b6922084b76
#[macro_export] macro_rules! D3DVS_VERSION { ($p0:expr, $p1:expr $(,)?) => { ((0xFFFE0000u32 | ((($p0) as u32) << 8)) | (($p1) as u32)) }; } // gen:143c24ebf58c
pub const D3D_COMPILE_STANDARD_FILE_INCLUDE: *mut ID3DInclude = 0x1usize as *mut ID3DInclude; // gen:1b8d79ed14e2
pub const E_FAIL: HRESULT = ((0x80004005u32) as HRESULT); // gen:1275c1cb9e8d
pub const E_INVALIDARG: HRESULT = ((0x80070057u32) as HRESULT); // gen:cd8a52171603
pub const E_NOINTERFACE: HRESULT = ((0x80004002u32) as HRESULT); // gen:80daa5b2ffa6
pub const E_NOTIMPL: HRESULT = ((0x80004001u32) as HRESULT); // gen:cbf314acc21c
pub const E_OUTOFMEMORY: HRESULT = ((0x8007000Eu32) as HRESULT); // gen:98bee37aa995
#[inline] // gen:8b1a92755e9b
pub unsafe fn ID3D10Blob_GetBufferPointer(This: *mut ID3D10Blob) -> *mut ::core::ffi::c_void { ((*(*This).lpVtbl).GetBufferPointer.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:0a226cf4aca8
pub unsafe fn ID3D10Blob_GetBufferSize(This: *mut ID3D10Blob) -> SIZE_T { ((*(*This).lpVtbl).GetBufferSize.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:d64d77f90ff9
pub unsafe fn ID3D10Blob_Release(This: *mut ID3D10Blob) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:6ad0b58c268c
pub unsafe fn IUnknown_AddRef(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
pub type REFIID = *const IID; // gen:c79168ffaea6
pub const S_OK: HRESULT = ((0) as HRESULT); // gen:9969a2c48b97
pub use crate::{D3DPS_VERSION, D3DVS_VERSION};
// ==== end SDK header macros ====

// ==== port macros: the module's own C macros (generated -- `rustconv port macros`) ====
// dll/directx/wine/d3dcompiler_43/utils.h:24: header-inline `read_u32` // gen:a14611d1b677
#[allow(dead_code)]
#[inline]
pub unsafe fn read_u32(ptr: *mut *const ::core::ffi::c_char) -> uint32_t {
    // C: memcpy(&r, *ptr, sizeof(r)) -- an unaligned read.
    let r: uint32_t = core::ptr::read_unaligned((*ptr).cast::<uint32_t>());
    *ptr = (*ptr).cast::<u8>().add(core::mem::size_of::<uint32_t>()).cast::<::core::ffi::c_char>();
    r
}
// dll/directx/wine/d3dcompiler_43/d3dcompiler_private.h:269: header-inline `set_parse_status` // gen:b83565b21f40
#[allow(dead_code)]
#[inline]
pub unsafe fn set_parse_status(current: *mut parse_status, update: parse_status) {
    if update == PARSE_ERR {
        *current = PARSE_ERR;
    } else if update == PARSE_WARN && *current == PARSE_SUCCESS {
        *current = PARSE_WARN;
    }
}
// ==== end port macros ====
