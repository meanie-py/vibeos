//! schannel-rust prelude — the single import surface the translated modules use.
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
pub use win32macros_rust::{ALIGN_UP, ARRAYSIZE, ARRAY_SIZE, ARRAY_SIZE_PACKED, ASSERT, C_ASSERT, CopyMemory, DBG_TYPECHECK, DBG_UNREFERENCED_LOCAL_VARIABLE, DECLARE_CONST_UNICODE_STRING, DPRINT1, DWLP_DLGPROC, DWLP_MSGRESULT, DWLP_USER, ERR_ON, FAILED_UNEXPECTEDLY, FD_SET, FD_ZERO, FIELD_OFFSET, FIXME_ON, GET_WHEEL_DELTA_WPARAM, GET_X_LPARAM, GET_Y_LPARAM, GetAValue, GetBValue, GetGValue, GetRValue, HIBYTE, HIWORD, HRESULT_FROM_WIN32, HandleToUlong, IDE_SET_ADVANCE_PIO_MODE, IDE_SET_DEFAULT_PIO_MODE, IDE_SET_MWDMA_MODE, IDE_SET_SWDMA_MODE, IDE_SET_UDMA_MODE, INVALID_HANDLE_VALUE, IS_INTRESOURCE, InitializeObjectAttributes, IntToPtr, InterlockedCompareExchange, InterlockedCompareExchangePointer, InterlockedDecrement, InterlockedDecrement64, InterlockedExchange, InterlockedExchangeAdd, InterlockedExchangePointer, InterlockedIncrement, InterlockedIncrement64, IsContainerPartition, IsEqualGUID, IsFTPartition, IsRecognizedPartition, LANGIDFROMLCID, LOBYTE, LOWORD, LongToHandle, LongToPtr, MAKEINTATOM, MAKEINTRESOURCEA, MAKEINTRESOURCEW, MAKELANGID, MAKELCID, MAKELONG, MAKEWORD, MoveMemory, PAGE_ROUND_UP, PRIMARYLANGID, PtrToInt, PtrToLong, PtrToUint, PtrToUlong, RGB, RGBA, RTL_CONSTANT_STRING, RTL_CONTAINS_FIELD, RTL_FIELD_SIZE, RTL_NUMBER_OF, RTL_NUMBER_OF_FIELD, RTL_SIZEOF_THROUGH_FIELD, RtlCopyMemory, RtlFillMemory, RtlGetProcessHeap, RtlMoveMemory, RtlSecureZeroMemory, RtlZeroMemory, SORTIDFROMLCID, SRB_STATUS, SUBLANGID, SecureZeroMemory, TRACE_ON, UIntToPtr, ULongToHandle, ULongToPtr, UNICODE_NULL, UNIMPLEMENTED_DBGBREAK, UNREACHABLE, UNREFERENCED_PARAMETER, UintToPtr, UlongToHandle, UlongToPtr, WARN_ON, WINE_ERR, WINE_ERR_, WINE_FIXME, WINE_FIXME_, WINE_TRACE, WINE_TRACE_, WINE_UNIMPLEMENTED, WINE_WARN, WINE_WARN_, ZeroMemory, __FUNCTION__, __HRESULT_FROM_WIN32, __debugbreak, __fmt_is_rust_style, __p___argc, __p___argv, __p___wargv, __p__environ, __p__pgmptr, __p__wenviron, __p__wpgmptr, __va_call, __wine_dprintf, __wine_is_debug_on, _byteswap_uint64, _byteswap_ulong, _byteswap_ushort, _copysignf, _countof, acosf, array_len_raw, asinf, atan2f, atanf, ceilf, copysignf, cosf, coshf, debugstr_a, debugstr_an, debugstr_fourcc, debugstr_guid, debugstr_time, debugstr_variant, debugstr_vt, debugstr_w, debugstr_wn, expf, fabsf, floorf, fmax, fmaxf, fmin, fminf, fmodf, heap_alloc, heap_alloc_zero, heap_calloc, heap_free, heap_realloc, iswalnum, iswalpha, iswcntrl, iswdigit, iswgraph, iswlower, iswprint, iswpunct, iswspace, iswupper, iswxdigit, log10f, log2, log2f, logf, lrint, lrintf, powf, rint, rintf, round, roundf, sinf, sinhf, sqrtf, strlenW, tanf, tanhf, tolowerW, wide_bytes, wine_dbgstr_a, wine_dbgstr_fourcc, wine_dbgstr_guid, wine_dbgstr_longlong, wine_dbgstr_point, wine_dbgstr_rect, wine_dbgstr_variant, wine_dbgstr_vt, wine_dbgstr_w, wmemchr};
// <assert.h>-style `assert!`: win32macros_rust's, forwarded so it beats core's prelude `assert!`.
macro_rules! assert {
    ($($t:tt)*) => { ::win32macros_rust::assert!($($t)*) };
}

// The island re-exports the base NT identity: pub use ntdll_sys::nt::*;

// ==== port macros: SDK header macros, lowered from the preprocessor's own expansion (generated -- re-run `rustconv port macros`) ====
pub const CERT_STORE_PROV_MEMORY: LPCSTR = 0x2usize as LPCSTR; // gen:af4d0ce92919
pub const HKEY_LOCAL_MACHINE: HKEY = ((((((0x80000002u32) as LONG)) as LONG_PTR)) as HKEY); // gen:6463b26ca00d
pub const SEC_E_INCOMPLETE_MESSAGE: HRESULT = ((0x80090318u32) as HRESULT); // gen:613e7369ab7b
pub const SEC_E_INSUFFICIENT_MEMORY: HRESULT = ((0x80090300u32) as HRESULT); // gen:b4f044bc5158
pub const SEC_E_INTERNAL_ERROR: HRESULT = ((0x80090304u32) as HRESULT); // gen:448329a54305
pub const SEC_E_INVALID_HANDLE: HRESULT = ((0x80090301u32) as HRESULT); // gen:ee87376beefa
pub const SEC_E_INVALID_TOKEN: HRESULT = ((0x80090308u32) as HRESULT); // gen:723f5544bfa1
pub const SEC_E_NO_AUTHENTICATING_AUTHORITY: HRESULT = ((0x80090311u32) as HRESULT); // gen:fbea2c3d453e
pub const SEC_E_NO_CREDENTIALS: HRESULT = ((0x8009030Eu32) as HRESULT); // gen:4cb2f5b4e507
pub const SEC_E_OK: HRESULT = ((0) as HRESULT); // gen:5bf5445d7666
pub const SEC_E_UNKNOWN_CREDENTIALS: HRESULT = ((0x8009030Du32) as HRESULT); // gen:c5f8e988eac8
pub const SEC_E_UNSUPPORTED_FUNCTION: HRESULT = ((0x80090302u32) as HRESULT); // gen:676972fce3c7
pub const SEC_I_CONTINUE_NEEDED: HRESULT = ((0x00090312) as HRESULT); // gen:68d65f745599
// ==== end SDK header macros ====

// ==== port macros: the module's own C macros (generated -- `rustconv port macros`) ====
// dll/win32/schannel/schannel_mbedtls.c:60: #define ROS_SCHAN_IS_BLOCKING(read_len) ((read_len & 0xFFF00000) == 0xCCC00000) // gen:ad1efaf47ed1
#[allow(unused_macros)]
macro_rules! ROS_SCHAN_IS_BLOCKING {
    ($read_len:expr $(,)?) => {
        ((($read_len) as u64 & 0xFFF00000u64) == 0xCCC00000u64)
    };
}
#[allow(unused_imports)]
pub(crate) use ROS_SCHAN_IS_BLOCKING;
// dll/win32/schannel/schannel_mbedtls.c:61: #define ROS_SCHAN_IS_BLOCKING_MARSHALL(read_len) ((read_len & 0x000FFFFF) | 0xCCC00000) // gen:609f73bbd61a
#[allow(unused_macros)]
macro_rules! ROS_SCHAN_IS_BLOCKING_MARSHALL {
    ($read_len:expr $(,)?) => {
        ((($read_len) as u64 & 0x000FFFFFu64) | 0xCCC00000u64)
    };
}
#[allow(unused_imports)]
pub(crate) use ROS_SCHAN_IS_BLOCKING_MARSHALL;
// dll/win32/schannel/schannel_mbedtls.c:62: #define ROS_SCHAN_IS_BLOCKING_RETRIEVE(read_len) (read_len & 0x000FFFFF) // gen:442ea81e915e
#[allow(unused_macros)]
macro_rules! ROS_SCHAN_IS_BLOCKING_RETRIEVE {
    ($read_len:expr $(,)?) => {
        ($read_len & 0x000FFFFF)
    };
}
#[allow(unused_imports)]
pub(crate) use ROS_SCHAN_IS_BLOCKING_RETRIEVE;
// ==== end port macros ====

// ==== port resolve: tree consensus (generated -- re-run `rustconv port resolve`) ====
pub const MBEDTLS_CIPHER_AES_128_CBC: mbedtls_cipher_type_t = mbedtls_cipher_type_t_MBEDTLS_CIPHER_AES_128_CBC; // island enum // gen:5466a033c8b8
pub const MBEDTLS_CIPHER_AES_128_CCM: mbedtls_cipher_type_t = mbedtls_cipher_type_t_MBEDTLS_CIPHER_AES_128_CCM; // island enum // gen:a0abb88513d5
pub const MBEDTLS_CIPHER_AES_128_CFB128: mbedtls_cipher_type_t = mbedtls_cipher_type_t_MBEDTLS_CIPHER_AES_128_CFB128; // island enum // gen:e5cfa112c629
pub const MBEDTLS_CIPHER_AES_128_CTR: mbedtls_cipher_type_t = mbedtls_cipher_type_t_MBEDTLS_CIPHER_AES_128_CTR; // island enum // gen:5032a53df314
pub const MBEDTLS_CIPHER_AES_128_ECB: mbedtls_cipher_type_t = mbedtls_cipher_type_t_MBEDTLS_CIPHER_AES_128_ECB; // island enum // gen:e34190385068
pub const MBEDTLS_CIPHER_AES_128_GCM: mbedtls_cipher_type_t = mbedtls_cipher_type_t_MBEDTLS_CIPHER_AES_128_GCM; // island enum // gen:e9b133f0fcbc
pub const MBEDTLS_CIPHER_AES_192_CBC: mbedtls_cipher_type_t = mbedtls_cipher_type_t_MBEDTLS_CIPHER_AES_192_CBC; // island enum // gen:aa0332267163
pub const MBEDTLS_CIPHER_AES_192_CCM: mbedtls_cipher_type_t = mbedtls_cipher_type_t_MBEDTLS_CIPHER_AES_192_CCM; // island enum // gen:b0a8361dac59
pub const MBEDTLS_CIPHER_AES_192_CFB128: mbedtls_cipher_type_t = mbedtls_cipher_type_t_MBEDTLS_CIPHER_AES_192_CFB128; // island enum // gen:273ba8361482
pub const MBEDTLS_CIPHER_AES_192_CTR: mbedtls_cipher_type_t = mbedtls_cipher_type_t_MBEDTLS_CIPHER_AES_192_CTR; // island enum // gen:65ee501795d4
pub const MBEDTLS_CIPHER_AES_192_ECB: mbedtls_cipher_type_t = mbedtls_cipher_type_t_MBEDTLS_CIPHER_AES_192_ECB; // island enum // gen:03337bf704b8
pub const MBEDTLS_CIPHER_AES_192_GCM: mbedtls_cipher_type_t = mbedtls_cipher_type_t_MBEDTLS_CIPHER_AES_192_GCM; // island enum // gen:888e39f8d551
pub const MBEDTLS_CIPHER_AES_256_CBC: mbedtls_cipher_type_t = mbedtls_cipher_type_t_MBEDTLS_CIPHER_AES_256_CBC; // island enum // gen:96e3411d0a58
pub const MBEDTLS_CIPHER_AES_256_CCM: mbedtls_cipher_type_t = mbedtls_cipher_type_t_MBEDTLS_CIPHER_AES_256_CCM; // island enum // gen:c80ae51b79c0
pub const MBEDTLS_CIPHER_AES_256_CFB128: mbedtls_cipher_type_t = mbedtls_cipher_type_t_MBEDTLS_CIPHER_AES_256_CFB128; // island enum // gen:45688b1c4808
pub const MBEDTLS_CIPHER_AES_256_CTR: mbedtls_cipher_type_t = mbedtls_cipher_type_t_MBEDTLS_CIPHER_AES_256_CTR; // island enum // gen:fb090adeac17
pub const MBEDTLS_CIPHER_AES_256_ECB: mbedtls_cipher_type_t = mbedtls_cipher_type_t_MBEDTLS_CIPHER_AES_256_ECB; // island enum // gen:1b20e4bf0801
pub const MBEDTLS_CIPHER_AES_256_GCM: mbedtls_cipher_type_t = mbedtls_cipher_type_t_MBEDTLS_CIPHER_AES_256_GCM; // island enum // gen:48d94fcfa56a
pub const MBEDTLS_CIPHER_CAMELLIA_128_CBC: mbedtls_cipher_type_t = mbedtls_cipher_type_t_MBEDTLS_CIPHER_CAMELLIA_128_CBC; // island enum // gen:c63405ac1129
pub const MBEDTLS_CIPHER_CAMELLIA_128_CFB128: mbedtls_cipher_type_t = mbedtls_cipher_type_t_MBEDTLS_CIPHER_CAMELLIA_128_CFB128; // island enum // gen:5dbb73a13362
pub const MBEDTLS_CIPHER_CAMELLIA_128_CTR: mbedtls_cipher_type_t = mbedtls_cipher_type_t_MBEDTLS_CIPHER_CAMELLIA_128_CTR; // island enum // gen:3a4e016748e0
pub const MBEDTLS_CIPHER_CAMELLIA_128_ECB: mbedtls_cipher_type_t = mbedtls_cipher_type_t_MBEDTLS_CIPHER_CAMELLIA_128_ECB; // island enum // gen:2473df1f4b0a
pub const MBEDTLS_CIPHER_CAMELLIA_128_GCM: mbedtls_cipher_type_t = mbedtls_cipher_type_t_MBEDTLS_CIPHER_CAMELLIA_128_GCM; // island enum // gen:03b11b5ef058
pub const MBEDTLS_CIPHER_CAMELLIA_192_CBC: mbedtls_cipher_type_t = mbedtls_cipher_type_t_MBEDTLS_CIPHER_CAMELLIA_192_CBC; // island enum // gen:47bcf52b3815
pub const MBEDTLS_CIPHER_CAMELLIA_192_CFB128: mbedtls_cipher_type_t = mbedtls_cipher_type_t_MBEDTLS_CIPHER_CAMELLIA_192_CFB128; // island enum // gen:5fb9ddc7ee3b
pub const MBEDTLS_CIPHER_CAMELLIA_192_CTR: mbedtls_cipher_type_t = mbedtls_cipher_type_t_MBEDTLS_CIPHER_CAMELLIA_192_CTR; // island enum // gen:94fb178562bf
pub const MBEDTLS_CIPHER_CAMELLIA_192_ECB: mbedtls_cipher_type_t = mbedtls_cipher_type_t_MBEDTLS_CIPHER_CAMELLIA_192_ECB; // island enum // gen:b9657c16fba8
pub const MBEDTLS_CIPHER_CAMELLIA_192_GCM: mbedtls_cipher_type_t = mbedtls_cipher_type_t_MBEDTLS_CIPHER_CAMELLIA_192_GCM; // island enum // gen:c35f761da153
pub const MBEDTLS_CIPHER_CAMELLIA_256_CBC: mbedtls_cipher_type_t = mbedtls_cipher_type_t_MBEDTLS_CIPHER_CAMELLIA_256_CBC; // island enum // gen:16adf927ab18
pub const MBEDTLS_CIPHER_CAMELLIA_256_CFB128: mbedtls_cipher_type_t = mbedtls_cipher_type_t_MBEDTLS_CIPHER_CAMELLIA_256_CFB128; // island enum // gen:129687ef53ee
pub const MBEDTLS_CIPHER_CAMELLIA_256_CTR: mbedtls_cipher_type_t = mbedtls_cipher_type_t_MBEDTLS_CIPHER_CAMELLIA_256_CTR; // island enum // gen:31d60308039b
pub const MBEDTLS_CIPHER_CAMELLIA_256_ECB: mbedtls_cipher_type_t = mbedtls_cipher_type_t_MBEDTLS_CIPHER_CAMELLIA_256_ECB; // island enum // gen:b3c22d4299fc
pub const MBEDTLS_CIPHER_CAMELLIA_256_GCM: mbedtls_cipher_type_t = mbedtls_cipher_type_t_MBEDTLS_CIPHER_CAMELLIA_256_GCM; // island enum // gen:16caa29c9d44
pub const MBEDTLS_CIPHER_DES_CBC: mbedtls_cipher_type_t = mbedtls_cipher_type_t_MBEDTLS_CIPHER_DES_CBC; // island enum // gen:01de5eb996e2
pub const MBEDTLS_CIPHER_DES_ECB: mbedtls_cipher_type_t = mbedtls_cipher_type_t_MBEDTLS_CIPHER_DES_ECB; // island enum // gen:3f08007ec051
pub const MBEDTLS_CIPHER_DES_EDE3_CBC: mbedtls_cipher_type_t = mbedtls_cipher_type_t_MBEDTLS_CIPHER_DES_EDE3_CBC; // island enum // gen:f26277a126e7
pub const MBEDTLS_CIPHER_DES_EDE3_ECB: mbedtls_cipher_type_t = mbedtls_cipher_type_t_MBEDTLS_CIPHER_DES_EDE3_ECB; // island enum // gen:0a912c6a13e5
pub const MBEDTLS_CIPHER_DES_EDE_CBC: mbedtls_cipher_type_t = mbedtls_cipher_type_t_MBEDTLS_CIPHER_DES_EDE_CBC; // island enum // gen:72d4b6801532
pub const MBEDTLS_CIPHER_DES_EDE_ECB: mbedtls_cipher_type_t = mbedtls_cipher_type_t_MBEDTLS_CIPHER_DES_EDE_ECB; // island enum // gen:b6997eb2267f
pub const MBEDTLS_CIPHER_NONE: mbedtls_cipher_type_t = mbedtls_cipher_type_t_MBEDTLS_CIPHER_NONE; // island enum // gen:935b3ccde3c3
pub const MBEDTLS_CIPHER_NULL: mbedtls_cipher_type_t = mbedtls_cipher_type_t_MBEDTLS_CIPHER_NULL; // island enum // gen:c7c7a25d2cd0
pub const MBEDTLS_KEY_EXCHANGE_DHE_PSK: mbedtls_key_exchange_type_t = mbedtls_key_exchange_type_t_MBEDTLS_KEY_EXCHANGE_DHE_PSK; // island enum // gen:642aa2fc5784
pub const MBEDTLS_KEY_EXCHANGE_DHE_RSA: mbedtls_key_exchange_type_t = mbedtls_key_exchange_type_t_MBEDTLS_KEY_EXCHANGE_DHE_RSA; // island enum // gen:aa5a78655438
pub const MBEDTLS_KEY_EXCHANGE_ECDHE_ECDSA: mbedtls_key_exchange_type_t = mbedtls_key_exchange_type_t_MBEDTLS_KEY_EXCHANGE_ECDHE_ECDSA; // island enum // gen:c0e430cc4f68
pub const MBEDTLS_KEY_EXCHANGE_ECDHE_PSK: mbedtls_key_exchange_type_t = mbedtls_key_exchange_type_t_MBEDTLS_KEY_EXCHANGE_ECDHE_PSK; // island enum // gen:6346ff1f530d
pub const MBEDTLS_KEY_EXCHANGE_ECDHE_RSA: mbedtls_key_exchange_type_t = mbedtls_key_exchange_type_t_MBEDTLS_KEY_EXCHANGE_ECDHE_RSA; // island enum // gen:e31ecf1ac887
pub const MBEDTLS_KEY_EXCHANGE_ECDH_ECDSA: mbedtls_key_exchange_type_t = mbedtls_key_exchange_type_t_MBEDTLS_KEY_EXCHANGE_ECDH_ECDSA; // island enum // gen:91a06882909d
pub const MBEDTLS_KEY_EXCHANGE_ECDH_RSA: mbedtls_key_exchange_type_t = mbedtls_key_exchange_type_t_MBEDTLS_KEY_EXCHANGE_ECDH_RSA; // island enum // gen:94f7c94c8187
pub const MBEDTLS_KEY_EXCHANGE_NONE: mbedtls_key_exchange_type_t = mbedtls_key_exchange_type_t_MBEDTLS_KEY_EXCHANGE_NONE; // island enum // gen:34a82e486201
pub const MBEDTLS_KEY_EXCHANGE_PSK: mbedtls_key_exchange_type_t = mbedtls_key_exchange_type_t_MBEDTLS_KEY_EXCHANGE_PSK; // island enum // gen:bda74a1b06ca
pub const MBEDTLS_KEY_EXCHANGE_RSA: mbedtls_key_exchange_type_t = mbedtls_key_exchange_type_t_MBEDTLS_KEY_EXCHANGE_RSA; // island enum // gen:27a5859c4293
pub const MBEDTLS_KEY_EXCHANGE_RSA_PSK: mbedtls_key_exchange_type_t = mbedtls_key_exchange_type_t_MBEDTLS_KEY_EXCHANGE_RSA_PSK; // island enum // gen:5909d353e30f
pub const MBEDTLS_MD_MD5: mbedtls_md_type_t = mbedtls_md_type_t_MBEDTLS_MD_MD5; // island enum // gen:35c823eac95d
pub const MBEDTLS_MD_NONE: mbedtls_md_type_t = mbedtls_md_type_t_MBEDTLS_MD_NONE; // island enum // gen:13ccfd21eed7
pub const MBEDTLS_MD_RIPEMD160: mbedtls_md_type_t = mbedtls_md_type_t_MBEDTLS_MD_RIPEMD160; // island enum // gen:e80998d977c7
pub const MBEDTLS_MD_SHA1: mbedtls_md_type_t = mbedtls_md_type_t_MBEDTLS_MD_SHA1; // island enum // gen:edf93e823459
pub const MBEDTLS_MD_SHA224: mbedtls_md_type_t = mbedtls_md_type_t_MBEDTLS_MD_SHA224; // island enum // gen:a21671b71f82
pub const MBEDTLS_MD_SHA256: mbedtls_md_type_t = mbedtls_md_type_t_MBEDTLS_MD_SHA256; // island enum // gen:7ba57fd2f0e6
pub const MBEDTLS_MD_SHA384: mbedtls_md_type_t = mbedtls_md_type_t_MBEDTLS_MD_SHA384; // island enum // gen:5510634aed4d
pub const MBEDTLS_MD_SHA512: mbedtls_md_type_t = mbedtls_md_type_t_MBEDTLS_MD_SHA512; // island enum // gen:de3c80032fa1
pub const MBEDTLS_SSL_VERSION_TLS1_2: mbedtls_ssl_protocol_version = mbedtls_ssl_protocol_version_MBEDTLS_SSL_VERSION_TLS1_2; // island enum // gen:272a31176dd0
extern "C" {
    pub fn __iob_func() -> *mut FILE; // crt-startup-rust/src/misc.rs // gen:511d2316bdbe
    pub fn ros_dbg_log( cls: ::core::ffi::c_uint, ch: *mut __wine_debug_channel, file: *const ::core::ffi::c_char, func: *const ::core::ffi::c_char, line: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ... ) -> ::core::ffi::c_int; // winegdi-rust/src/types_i386.rs // gen:3291f684b033
}
extern "system" {
    pub fn CertAddEncodedCertificateToStore(hCertStore: *mut ::core::ffi::c_void, dwCertEncodingType: DWORD, pbCertEncoded: *const BYTE, cbCertEncoded: DWORD, dwAddDisposition: DWORD, ppCertContext: *mut PCCERT_CONTEXT,) -> BOOL; // crypt32-rust/src/crypt32/cert.rs // gen:3b5043536646
    pub fn CertCloseStore(hCertStore: *mut ::core::ffi::c_void, dwFlags: DWORD) -> BOOL; // crypt32-rust/src/crypt32/store.rs // gen:d64043b1d0b2
    pub fn CertDuplicateCertificateContext(pCertContext: PCCERT_CONTEXT) -> PCCERT_CONTEXT; // crypt32-rust/src/crypt32/cert.rs // gen:e11651099258
    pub fn CertFreeCertificateContext(pCertContext: PCCERT_CONTEXT) -> BOOL; // crypt32-rust/src/crypt32/cert.rs // gen:1571945ecfd2
    pub fn CertOpenStore( lpszStoreProvider: LPCSTR, dwEncodingType: DWORD, hCryptProv: HCRYPTPROV_LEGACY, dwFlags: DWORD, pvPara: *const ::core::ffi::c_void, ) -> HCERTSTORE; // cryptnet-rust/src/prelude.rs // gen:93115335ed31
    pub fn CryptAcquireCertificatePrivateKey(pCert: PCCERT_CONTEXT, dwFlags: DWORD, pvReserved: *mut ::core::ffi::c_void, phCryptProv: *mut HCRYPTPROV_OR_NCRYPT_KEY_HANDLE, pdwKeySpec: *mut DWORD, pfCallerFreeProv: *mut BOOL,) -> BOOL; // crypt32-rust/src/crypt32/cert.rs // gen:c7fe86f40393
    pub fn CryptReleaseContext(arg1: HCRYPTPROV, arg2: DWORD) -> BOOL; // crypt32-rust/src/prelude.rs // gen:20ccfc16f154
    pub fn DisableThreadLibraryCalls(arg1: HMODULE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:111127023c7f
    pub fn EnterCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:b4d73724c7aa
    pub fn GetLastError() -> DWORD; // aclui-rust/src/types_i386.rs // gen:50e246193424
    pub fn GetProcessHeap() -> HANDLE; // aclui-rust/src/types_i386.rs // gen:8b50fa1e44f3
    pub fn HeapAlloc(arg1: HANDLE, arg2: DWORD, arg3: SIZE_T) -> PVOID; // aclui-rust/src/types_i386.rs // gen:3aaa7317691b
    pub fn HeapFree(arg1: HANDLE, arg2: DWORD, arg3: PVOID) -> BOOL; // aclui-rust/src/types_i386.rs // gen:cd40b76d9b6b
    pub fn HeapReAlloc(arg1: HANDLE, arg2: DWORD, arg3: PVOID, arg4: SIZE_T) -> PVOID; // aclui-rust/src/types_i386.rs // gen:13245079d396
    pub fn LeaveCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:d32c25758174
    pub fn MultiByteToWideChar( arg1: UINT, arg2: DWORD, arg3: LPCSTR, arg4: ::core::ffi::c_int, arg5: LPWSTR, arg6: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:364345b52ec2
    pub fn RegCloseKey(hKey: HKEY) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:d83c13224bef
    pub fn RegOpenKeyExW( arg1: HKEY, arg2: LPCWSTR, arg3: DWORD, arg4: REGSAM, arg5: PHKEY, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:a5045db5aff0
    pub fn RegQueryValueExW( hKey: HKEY, lpValueName: LPCWSTR, lpReserved: LPDWORD, lpType: LPDWORD, lpData: LPBYTE, lpcbData: LPDWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:cef016468a4f
    pub fn WideCharToMultiByte( arg1: UINT, arg2: DWORD, arg3: LPCWSTR, arg4: ::core::ffi::c_int, arg5: LPSTR, arg6: ::core::ffi::c_int, arg7: LPCSTR, arg8: LPBOOL, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:0e129f7cfff2
    pub fn lstrcatW(lpString1: LPWSTR, lpString2: LPCWSTR) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:09f7e4d3dd9f
    pub fn lstrcpyW(lpString1: LPWSTR, lpString2: LPCWSTR) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:eea6eb419b40
    pub fn lstrlenA(arg1: LPCSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:144411e62218
    pub fn lstrlenW(arg1: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:244f3df56f54
}
// ==== end port resolve ====

// ==== port resolve: cross-TU definitions (generated) ====
pub use crate::schannel::schannel_wine::SECUR32_initSchannelSP;
pub use crate::schannel::schannel_mbedtls::schan_imp_enabled_protocols;
pub use crate::schannel::schannel_wine::schan_pull;
pub use crate::schannel::schannel_wine::schan_push;
// ==== end cross-TU definitions ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfExW, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, RtlUnicodeStringPrintf, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbLengthW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfExW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCbLengthW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};
pub use conutils_h::{AnsiText, Binary, CON_STREAM, CON_STREAM_MODE, CON_WRITE_FUNC, ConInitStdStreams, ConInitStdStreamsAndMode, ConMsgPrintf, ConMsgPuts, ConPrintf, ConPrintfV, ConPuts, ConResMsgPrintf, ConResMsgPrintfEx, ConResPrintf, ConResPrintfEx, ConResPrintfV, ConResPuts, ConResPutsEx, ConSetThreadUILanguage, ConStdStreamsSetCacheCodePage, ConStreamGetOSHandle, ConStreamInit, ConStreamInitEx, ConStreamSetCacheCodePage, ConStreamSetMode, ConStreamSetOSHandle, ConStreamWrite, ConWrite, INVALID_CP, K32LoadStringW, PCON_STREAM, StdErr, StdIn, StdOut, UTF16Text, UTF8Text, WideText, csStdErr, csStdIn, csStdOut};
pub use winelist_rust::{list_add_after, list_add_before, list_add_head, list_add_tail, list_count, list_empty, list_head, list_init, list_move_head, list_move_tail, list_next, list_prev, list_remove, list_tail};

// ==== port facts: constants evaluated by clang from the C headers (generated -- `rustconv port resolve`) ====
// ==== end port facts ====

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// schan_handle_type: c2rust, schannel_wine.c
pub type schan_handle_type = ::core::ffi::c_uint;
// schan_imp_session: c2rust, schannel_mbedtls.c
pub type schan_imp_session = *mut schan_imp_session_opaque;
// ==== end port local types ====

// ==== port externs: C functions declared outside the island -- c2rust signature, clang calling convention (generated -- `rustconv port resolve`) ====
extern "C" {
    pub fn mbedtls_cipher_info_from_type(
        cipher_type: mbedtls_cipher_type_t,
    ) -> *const mbedtls_cipher_info_t; // schannel_mbedtls.c
    pub fn mbedtls_ctr_drbg_free(ctx: *mut mbedtls_ctr_drbg_context); // schannel_mbedtls.c
    pub fn mbedtls_ctr_drbg_init(ctx: *mut mbedtls_ctr_drbg_context); // schannel_mbedtls.c
    pub fn mbedtls_ctr_drbg_random(
        p_rng: *mut ::core::ffi::c_void,
        output: *mut ::core::ffi::c_uchar,
        output_len: size_t,
    ) -> ::core::ffi::c_int; // schannel_mbedtls.c
    pub fn mbedtls_ctr_drbg_seed(
        ctx: *mut mbedtls_ctr_drbg_context,
        f_entropy: Option<
            unsafe extern "C" fn(
                *mut ::core::ffi::c_void,
                *mut ::core::ffi::c_uchar,
                size_t,
            ) -> ::core::ffi::c_int,
        >,
        p_entropy: *mut ::core::ffi::c_void,
        custom: *const ::core::ffi::c_uchar,
        len: size_t,
    ) -> ::core::ffi::c_int; // schannel_mbedtls.c
    pub fn mbedtls_entropy_free(ctx: *mut mbedtls_entropy_context); // schannel_mbedtls.c
    pub fn mbedtls_entropy_func(
        data: *mut ::core::ffi::c_void,
        output: *mut ::core::ffi::c_uchar,
        len: size_t,
    ) -> ::core::ffi::c_int; // schannel_mbedtls.c
    pub fn mbedtls_entropy_init(ctx: *mut mbedtls_entropy_context); // schannel_mbedtls.c
    pub fn mbedtls_md_get_size(md_info: *const mbedtls_md_info_t) -> ::core::ffi::c_uchar; // schannel_mbedtls.c
    pub fn mbedtls_md_info_from_type(md_type: mbedtls_md_type_t) -> *const mbedtls_md_info_t; // schannel_mbedtls.c
    pub fn mbedtls_pk_get_bitlen(ctx: *const mbedtls_pk_context) -> size_t; // schannel_mbedtls.c
    pub fn mbedtls_ssl_ciphersuite_from_id(
        ciphersuite_id: ::core::ffi::c_int,
    ) -> *const mbedtls_ssl_ciphersuite_t; // schannel_mbedtls.c
    pub fn mbedtls_ssl_ciphersuite_get_cipher_key_bitlen(
        info: *const mbedtls_ssl_ciphersuite_t,
    ) -> size_t; // schannel_mbedtls.c
    pub fn mbedtls_ssl_conf_authmode(conf: *mut mbedtls_ssl_config, authmode: ::core::ffi::c_int); // schannel_mbedtls.c
    pub fn mbedtls_ssl_conf_dbg(
        conf: *mut mbedtls_ssl_config,
        f_dbg: Option<
            unsafe extern "C" fn(
                *mut ::core::ffi::c_void,
                ::core::ffi::c_int,
                *const ::core::ffi::c_char,
                ::core::ffi::c_int,
                *const ::core::ffi::c_char,
            ) -> (),
        >,
        p_dbg: *mut ::core::ffi::c_void,
    ); // schannel_mbedtls.c
    pub fn mbedtls_ssl_conf_endpoint(conf: *mut mbedtls_ssl_config, endpoint: ::core::ffi::c_int); // schannel_mbedtls.c
    pub fn mbedtls_ssl_conf_rng(
        conf: *mut mbedtls_ssl_config,
        f_rng: Option<mbedtls_f_rng_t>,
        p_rng: *mut ::core::ffi::c_void,
    ); // schannel_mbedtls.c
    pub fn mbedtls_ssl_config_defaults(
        conf: *mut mbedtls_ssl_config,
        endpoint: ::core::ffi::c_int,
        transport: ::core::ffi::c_int,
        preset: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int; // schannel_mbedtls.c
    pub fn mbedtls_ssl_config_free(conf: *mut mbedtls_ssl_config); // schannel_mbedtls.c
    pub fn mbedtls_ssl_config_init(conf: *mut mbedtls_ssl_config); // schannel_mbedtls.c
    pub fn mbedtls_ssl_free(ssl: *mut mbedtls_ssl_context); // schannel_mbedtls.c
    pub fn mbedtls_ssl_get_ciphersuite(ssl: *const mbedtls_ssl_context) -> *const ::core::ffi::c_char; // schannel_mbedtls.c
    pub fn mbedtls_ssl_get_ciphersuite_id(
        ciphersuite_name: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int; // schannel_mbedtls.c
    pub fn mbedtls_ssl_get_max_out_record_payload(
        ssl: *const mbedtls_ssl_context,
    ) -> ::core::ffi::c_int; // schannel_mbedtls.c
    pub fn mbedtls_ssl_get_peer_cert(ssl: *const mbedtls_ssl_context) -> *const mbedtls_x509_crt; // schannel_mbedtls.c
    pub fn mbedtls_ssl_get_version(ssl: *const mbedtls_ssl_context) -> *const ::core::ffi::c_char; // schannel_mbedtls.c
    pub fn mbedtls_ssl_handshake(ssl: *mut mbedtls_ssl_context) -> ::core::ffi::c_int; // schannel_mbedtls.c
    pub fn mbedtls_ssl_init(ssl: *mut mbedtls_ssl_context); // schannel_mbedtls.c
    pub fn mbedtls_ssl_read(
        ssl: *mut mbedtls_ssl_context,
        buf: *mut ::core::ffi::c_uchar,
        len: size_t,
    ) -> ::core::ffi::c_int; // schannel_mbedtls.c
    pub fn mbedtls_ssl_set_bio(
        ssl: *mut mbedtls_ssl_context,
        p_bio: *mut ::core::ffi::c_void,
        f_send: Option<mbedtls_ssl_send_t>,
        f_recv: Option<mbedtls_ssl_recv_t>,
        f_recv_timeout: Option<mbedtls_ssl_recv_timeout_t>,
    ); // schannel_mbedtls.c
    pub fn mbedtls_ssl_set_hostname(
        ssl: *mut mbedtls_ssl_context,
        hostname: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int; // schannel_mbedtls.c
    pub fn mbedtls_ssl_setup(
        ssl: *mut mbedtls_ssl_context,
        conf: *const mbedtls_ssl_config,
    ) -> ::core::ffi::c_int; // schannel_mbedtls.c
    pub fn mbedtls_ssl_write(
        ssl: *mut mbedtls_ssl_context,
        buf: *const ::core::ffi::c_uchar,
        len: size_t,
    ) -> ::core::ffi::c_int; // schannel_mbedtls.c
}
// ==== end port externs ====

// ==== port resolve: wine debug channels (generated) ====
pub static mut __wine_dbch_schannel: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x73\x63\x68\x61\x6e\x6e\x65\x6c\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch___default: *mut __wine_debug_channel =
    unsafe { &raw mut __wine_dbch_schannel };
// ==== end wine debug channels ====
