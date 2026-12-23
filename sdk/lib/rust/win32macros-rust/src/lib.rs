//! The Win32 header *macros* and folded constants, ported once.
//!
//! # Why this crate exists
//!
//! bindgen emits types, functions and object-like constants. It does not emit **function-like
//! macros**, and it drops the constants whose definition it cannot fold (a cast expression, a
//! `sizeof`, a pointer literal). Every module we translate therefore has to re-port the same
//! handful of `minwindef.h` / `winuser.h` / `wingdi.h` / `ntbasedef.h` macros into its own
//! prelude, by hand, from whatever the model wrote that day.
//!
//! By the time this crate was written, `LOWORD` alone existed **32 times across 12 crates in 8
//! distinct spellings**, `HIWORD` in 8, `ZeroMemory` in 6, and `DWLP_USER` in 9. That is not a
//! tidiness problem: each spelling is an independent chance to get one wrong, and nothing
//! compares them.
//!
//! # The type basis is core primitives, deliberately
//!
//! Consumers each have their own bindgen island and a shared crate cannot depend on any of them.
//! It does not need to. `WORD`, `BYTE`, `COLORREF`, `DWORD_PTR` and `LPWSTR` are transparent
//! aliases for `u16`, `u8`, `u32`, `usize` and `*mut u16` in every island in the tree, and Rust
//! unifies type aliases structurally — so a caller's `WORD` *is* this crate's `u16`. This is the
//! same basis `strsafe-rust` established.
//!
//! For that reason **the macro bodies spell the primitive, never the Win32 alias.** `macro_rules!`
//! is not hygienic for type paths: a body containing `as WORD` would resolve `WORD` at the *call
//! site*, so it would compile in a consumer whose prelude happens to glob `WORD` into scope and
//! fail in one that does not. Each macro's doc comment carries the C signature it is answering to.
//!
//! # Faithfulness
//!
//! The bodies below are transcribed from the headers in `sdk/include/`, not from the copies they
//! replace, and two of those copies turned out to disagree with the header:
//!
//! - **`RGB`** — `wingdi.h:3386` masks every component to `BYTE` *before* shifting. All four
//!   in-tree copies (aclui, desk, sysdm, syssetup) shifted the unmasked value, so a component
//!   above 255 bled into the next channel: `RGB(r, 0x1FF, b)` yielded `0x0001FF00 | b << 16`,
//!   green corrupting blue, where C yields `0xFF00`. Reachable only from a caller that does its
//!   own arithmetic on a channel; the tree's five call sites all pass `GetRValue`-style bytes,
//!   so this fixes a latent trap rather than a live bug.
//! - **`GetGValue`** — `wingdi.h:3382` truncates to `WORD` before `>> 8`; the in-tree copies
//!   shifted the full `COLORREF`. Same result for every input (both select bits 8..15), so this
//!   one is a re-spelling, not a fix. It is recorded because proving it *was* a re-spelling is
//!   the work, and the next reader should not have to redo it.
//!
//! # The boundary: fixed-width primitives only
//!
//! "Core primitive" is a narrower licence than it first looks, and the compiler drew the line
//! during this extraction rather than the design doing it up front:
//!
//! - **`HWND` is `*mut HWND__`**, a bindgen *opaque struct* emitted separately into every island.
//!   It is a NOMINAL type, so a shared `*mut c_void` does not unify with it. `HANDLE`, by
//!   contrast, really is `*mut c_void` everywhere, which is why `INVALID_HANDLE_VALUE` is here
//!   and `HWND_BROADCAST` is not.
//! - **`LPARAM`/`WPARAM`/`LRESULT` are not `isize`/`usize`.** They alias `LONG_PTR`/`UINT_PTR`,
//!   which bindgen emits as `c_long`/`c_uint` on i386 and `c_longlong`/`c_ulonglong` on the
//!   64-bit targets — that is, a *fixed-width* type that changes with the arch. `isize` is a
//!   distinct primitive from `i32` even where both are 32 bits, so a shared macro returning
//!   `isize` fails to compile against every one of them.
//!
//! So the rule for adding anything here: share it only if its result type is a fixed-width
//! primitive that is the SAME on all three targets (`u8`, `u16`, `u32`, `i32`, `*mut u16`).
//! Anything pointer-width or nominal belongs to the consumer, where the island's own alias is
//! in scope.
//!
//! # What is deliberately NOT here
//!
//! - **`MAKEINTRESOURCE`** (no suffix) — it is `MAKEINTRESOURCEW` only because these modules
//!   compile `-DUNICODE`. That is a per-consumer property, so the TCHAR-neutral spelling stays in
//!   each consumer's prelude as a one-line alias onto `MAKEINTRESOURCEW!`. A shared crate that
//!   exported it would silently impose UNICODE on a module that is not.
//! - **`ListView_*` / `PropSheet_*`** — they expand to `SendMessageW` against island *struct*
//!   types (`LVITEMW`). Struct layout is exactly what a shared crate cannot see, and the
//!   core-primitive basis above is the precondition that makes sharing safe at all.
//! - **`GetWindowLongPtr` / `SetWindowLongPtr`** — genuinely `#[cfg]`-split by pointer width and
//!   bound to each consumer's `extern` block.
//! - **The `as UINT` `LOWORD` family** — shell32 and menuband spell `LOWORD`/`HIWORD` with a
//!   `UINT` result across 21 sites. The value is identical (the mask makes the width
//!   irrelevant), but the *expression type* is not, so migrating them is a separate change
//!   against a separate crate and is not bundled here.

#![no_std]
#![allow(non_snake_case, non_upper_case_globals)]

use core::ffi::c_void;

// The Win32 spellings, for use in THIS crate's signatures and doc comments. Consumers do not
// need to import them — every alias below is the same type their own island already gives them.
pub type BYTE = u8;
pub type WORD = u16;
pub type DWORD = u32;
pub type LONG = i32;
pub type LANGID = u16;
pub type LCID = u32;
pub type COLORREF = u32;
pub type WCHAR = u16;
pub type LPWSTR = *mut u16;
pub type LPSTR = *mut i8;
pub type HANDLE = *mut c_void;

// ================= `L"..."` — a UTF-16 literal written as bytes, at 2-byte alignment ============

/// A UTF-16LE literal spelled as a byte string (`b"L\0i\0b\0\0\0"`, the form rustconv and
/// the translations write `L"Lib"` in), placed at a 2-byte-aligned address, as a `*const u16`.
///
/// `b"...".as_ptr() as LPCWSTR` compiles and usually works, and that is the trap: a byte
/// string has alignment 1, so the linker may put it at an ODD address. User-mode x86 code
/// reads it fine; the kernel does not. `ProbeForRead(p, len, sizeof(WCHAR))` raises
/// STATUS_DATATYPE_MISALIGNMENT, and ws2_32's `L"LibraryPath"` landing on 0x7be41b61 when
/// msvcrtex became Rust (2026-10-04) bugchecked the i386 guest. The bytes stay exactly as
/// written (`tools/lint_wide_strings.py` still checks their encoding); only the placement
/// changes. `tools/scan_unaligned_wide.py` flags the unaligned spelling.
#[macro_export]
macro_rules! wide_bytes {
    ($b:literal) => {{
        #[repr(C, align(2))]
        struct Aligned<const N: usize>([u8; N]);
        const BYTES: &[u8] = $b;
        static S: Aligned<{ BYTES.len() }> = Aligned(*$b);
        S.0.as_ptr() as *const u16
    }};
}

// ================= minwindef.h — word and byte extraction ====================================

/// `minwindef.h:189` — `#define LOWORD(l) ((WORD)((DWORD_PTR)(l) & 0xffff))`
///
/// Result is `WORD` (`u16`), which is what the C macro's outer cast says.
#[macro_export]
macro_rules! LOWORD {
    ($l:expr $(,)?) => {
        (($l as usize) & 0xffff) as u16
    };
}

/// `minwindef.h:190` — `#define HIWORD(l) ((WORD)(((DWORD_PTR)(l) >> 16) & 0xffff))`
#[macro_export]
macro_rules! HIWORD {
    ($l:expr $(,)?) => {
        ((($l as usize) >> 16) & 0xffff) as u16
    };
}

/// `minwindef.h:191` — `#define LOBYTE(w) ((BYTE)((DWORD_PTR)(w) & 0xff))`
#[macro_export]
macro_rules! LOBYTE {
    ($w:expr $(,)?) => {
        (($w as usize) & 0xff) as u8
    };
}

/// `minwindef.h:192` — `#define HIBYTE(w) ((BYTE)(((DWORD_PTR)(w) >> 8) & 0xff))`
#[macro_export]
macro_rules! HIBYTE {
    ($w:expr $(,)?) => {
        ((($w as usize) >> 8) & 0xff) as u8
    };
}

/// `minwindef.h:187` — `#define MAKEWORD(bLow, bHigh) ((WORD)(((BYTE)((DWORD_PTR)(bLow) & 0xff))
/// | (((WORD)((BYTE)((DWORD_PTR)(bHigh) & 0xff))) << 8)))`
#[macro_export]
macro_rules! MAKEWORD {
    ($low:expr, $high:expr $(,)?) => {
        ((($low as usize) & 0xff) as u16) | (((($high as usize) & 0xff) as u16) << 8)
    };
}

/// `minwindef.h:188` — `#define MAKELONG(wLow, wHigh) ((LONG)(((WORD)((DWORD_PTR)(wLow) &
/// 0xffff)) | (((DWORD)((WORD)((DWORD_PTR)(wHigh) & 0xffff))) << 16)))`
///
/// Result is `LONG` (`i32`), per the C macro's outer cast. Three in-tree copies (desk, intl,
/// sysdm) returned `DWORD` instead; the bit pattern is the same, so their call sites take an
/// `as u32` where they fed a `DWORD` parameter.
#[macro_export]
macro_rules! MAKELONG {
    ($low:expr, $high:expr $(,)?) => {
        (((($low as usize) & 0xffff) as u32) | (((($high as usize) & 0xffff) as u32) << 16)) as i32
    };
}

// MAKELPARAM / MAKEWPARAM / MAKELRESULT are NOT here — see "The boundary" in the module docs.
// They wrap MAKELONG in a cast to LPARAM/WPARAM/LRESULT, which are pointer-width island aliases,
// so they stay in each consumer's prelude spelled `$crate::MAKELONG!(..) as LPARAM`.

// ================= ntbasedef.h — language and locale identifiers ==============================

/// `ntbasedef.h:939` — `#define MAKELANGID(p, s) ((((USHORT)(s)) << 10) | (USHORT)(p))`
///
/// The C macro has no outer cast, so it formally yields `int` by integer promotion — but a
/// LANGID is 16 bits by definition and every caller in the tree assigns it to one, which is why
/// all three copies this replaces returned `WORD`. Result here is `LANGID` (`u16`).
#[macro_export]
macro_rules! MAKELANGID {
    ($primary:expr, $sub:expr $(,)?) => {
        (((($sub as u16) as u32) << 10) | (($primary as u16) as u32)) as u16
    };
}

/// `ntbasedef.h:940` — `#define PRIMARYLANGID(lgid) ((USHORT)(lgid) & 0x3ff)`
#[macro_export]
macro_rules! PRIMARYLANGID {
    ($lgid:expr $(,)?) => {
        (($lgid as u16) & 0x3ff) as u16
    };
}

/// `ntbasedef.h:941` — `#define SUBLANGID(lgid) ((USHORT)(lgid) >> 10)`
#[macro_export]
macro_rules! SUBLANGID {
    ($lgid:expr $(,)?) => {
        (($lgid as u16) >> 10) as u16
    };
}

/// `ntbasedef.h:942` — `#define MAKELCID(lgid, srtid) ((ULONG)(((ULONG)((USHORT)(srtid)) << 16)
/// | ((ULONG)((USHORT)(lgid)))))`
#[macro_export]
macro_rules! MAKELCID {
    ($lgid:expr, $srtid:expr $(,)?) => {
        (((($srtid as u16) as u32) << 16) | (($lgid as u16) as u32)) as u32
    };
}

/// `ntbasedef.h:947` — `#define LANGIDFROMLCID(lcid) ((USHORT)(lcid))`
#[macro_export]
macro_rules! LANGIDFROMLCID {
    ($lcid:expr $(,)?) => {
        ($lcid as u32) as u16
    };
}

/// `ntbasedef.h:948` — `#define SORTIDFROMLCID(lcid) ((USHORT)((((ULONG)(lcid)) >> 16) & 0xf))`
#[macro_export]
macro_rules! SORTIDFROMLCID {
    ($lcid:expr $(,)?) => {
        ((($lcid as u32) >> 16) & 0xf) as u16
    };
}

// ================= winuser.h — resource ids and mouse coordinates =============================

/// `winuser.h:582` — `#define MAKEINTRESOURCEW(i) ((LPWSTR)(ULONG_PTR)LOWORD(i))`
///
/// The TCHAR-neutral `MAKEINTRESOURCE` is NOT provided here: it is `-DUNICODE`-dependent and so
/// belongs to the consumer (see the module docs).
#[macro_export]
macro_rules! MAKEINTRESOURCEW {
    ($i:expr $(,)?) => {
        ((($i as usize) & 0xffff) as usize) as *mut u16
    };
}

/// `winuser.h` — `#define IS_INTRESOURCE(_r) ((((ULONG_PTR)(_r)) >> 16) == 0)`
///
/// `bool`, not C's `int`: the call sites test it both bare and with `!= 0`, and an `int` result
/// would let `!IS_INTRESOURCE(p)` compile as a bitwise NOT that is never zero. A `bool` turns
/// every `!= 0` site into a compile error instead.
#[macro_export]
macro_rules! IS_INTRESOURCE {
    ($r:expr $(,)?) => {
        ((($r) as usize) >> 16) == 0
    };
}

/// `winbase.h` — `#define MAKEINTATOM(i) (LPWSTR)((ULONG_PTR)((WORD)(i)))` (UNICODE).
#[macro_export]
macro_rules! MAKEINTATOM {
    ($i:expr $(,)?) => {
        ((($i) as usize) & 0xffff) as *mut u16
    };
}

/// `winuser.h` — `#define GET_WHEEL_DELTA_WPARAM(wParam) ((short)HIWORD(wParam))`
#[macro_export]
macro_rules! GET_WHEEL_DELTA_WPARAM {
    ($w:expr $(,)?) => {
        (((($w) as usize) >> 16) & 0xffff) as u16 as i16
    };
}

/// `winuser.h:581` — `#define MAKEINTRESOURCEA(i) ((LPSTR)(ULONG_PTR)LOWORD(i))`
#[macro_export]
macro_rules! MAKEINTRESOURCEA {
    ($i:expr $(,)?) => {
        ((($i as usize) & 0xffff) as usize) as *mut i8
    };
}

/// `windowsx.h:299` — `#define GET_X_LPARAM(lp) ((int)(short)LOWORD(lp))`
///
/// The `(short)` is load-bearing: mouse coordinates are signed and go negative on a multi-monitor
/// desktop whose secondary display is left of the primary.
#[macro_export]
macro_rules! GET_X_LPARAM {
    ($lp:expr $(,)?) => {
        ((($lp as usize) & 0xffff) as u16 as i16) as i32
    };
}

/// `windowsx.h:300` — `#define GET_Y_LPARAM(lp) ((int)(short)HIWORD(lp))`
#[macro_export]
macro_rules! GET_Y_LPARAM {
    ($lp:expr $(,)?) => {
        (((($lp as usize) >> 16) & 0xffff) as u16 as i16) as i32
    };
}

// ================= wingdi.h — colour ==========================================================

/// `wingdi.h:3386` — `#define RGB(r,g,b) ((COLORREF)(((BYTE)(r)|((WORD)((BYTE)(g))<<8))|
/// (((DWORD)(BYTE)(b))<<16)))`
///
/// Each component is masked to `BYTE` **before** it is shifted. Every in-tree copy shifted the
/// unmasked value, which lets an out-of-range component bleed into the next channel (module docs).
#[macro_export]
macro_rules! RGB {
    ($r:expr, $g:expr, $b:expr $(,)?) => {
        ((($r as u32) & 0xff) | ((($g as u32) & 0xff) << 8) | ((($b as u32) & 0xff) << 16)) as u32
    };
}

/// `wingdi.h:3381` — `#define GetRValue(rgb) ((BYTE)(rgb))`
#[macro_export]
macro_rules! GetRValue {
    ($rgb:expr $(,)?) => {
        (($rgb as u32) & 0xff) as u8
    };
}

/// `wingdi.h:3382` — `#define GetGValue(rgb) ((BYTE)(((WORD)(rgb)) >> 8))`
#[macro_export]
macro_rules! GetGValue {
    ($rgb:expr $(,)?) => {
        (((($rgb as u32) as u16) >> 8) & 0xff) as u8
    };
}

/// `wingdi.h:3383` — `#define GetBValue(rgb) ((BYTE)((rgb)>>16))`
#[macro_export]
macro_rules! GetBValue {
    ($rgb:expr $(,)?) => {
        ((($rgb as u32) >> 16) & 0xff) as u8
    };
}

/// `wingdi.h:3384` — `#define GetAValue(rgb) ((BYTE)((rgb)>>24))`
#[macro_export]
macro_rules! GetAValue {
    ($rgb:expr $(,)?) => {
        ((($rgb as u32) >> 24) & 0xff) as u8
    };
}

/// `wingdi.h:3387` — `#define RGBA(r,g,b,a) ((COLORREF)((((DWORD)(BYTE)(a))<<24) | RGB(r,g,b)))`
#[macro_export]
macro_rules! RGBA {
    ($r:expr, $g:expr, $b:expr, $a:expr $(,)?) => {
        (((($a as u32) & 0xff) << 24) | $crate::RGB!($r, $g, $b)) as u32
    };
}

// ================= winbase.h / crtdefs — the two odd ones =====================================

/// `winbase.h` — `#define ZeroMemory(Destination,Length) memset((Destination),0,(Length))`
///
/// Lowered to `core::ptr::write_bytes`, which LLVM emits as a `memset` call — NOT a hand-written
/// byte loop, which LLVM would fold back into a call to `memset` itself (AGENTS.md). Expands to a
/// statement, not a value: the C macro's `void*` result is never read, and all 135 call sites in
/// the tree use it as a statement.
///
/// # Safety
/// Caller must ensure `dst` is valid for `len` writes. Every call site is already inside `unsafe`.
/// `winsock.h` — `#define FD_ZERO(set) (((fd_set FAR*)(set))->fd_count=0)`.
///
/// Field-shaped, so it fits each crate's own island `fd_set` (the type is nominal per island).
#[macro_export]
macro_rules! FD_ZERO {
    ($set:expr $(,)?) => {{
        (*$set).fd_count = 0;
    }};
}

/// `winsock.h` — `FD_SET(fd, set)`: append `fd` while `fd_count < FD_SETSIZE` (64). Winsock's
/// `fd_set` is a count plus an array of SOCKETs, NOT the BSD bitmask: a module's own
/// `#ifdef sun` FD_SET writes a `fds_bits` field this struct does not have.
#[macro_export]
macro_rules! FD_SET {
    ($fd:expr, $set:expr $(,)?) => {{
        let set = $set;
        if ((*set).fd_count as usize) < 64 {
            (*set).fd_array[(*set).fd_count as usize] = $fd as _;
            (*set).fd_count += 1;
        }
    }};
}

#[macro_export]
macro_rules! ZeroMemory {
    ($dst:expr, $len:expr $(,)?) => {{
        core::ptr::write_bytes($dst as *mut u8, 0u8, $len as usize);
    }};
}

/// `winbase.h` — `#define RtlZeroMemory(Destination,Length) memset((Destination),0,(Length))`.
/// The NT spelling of [`ZeroMemory`]; both names appear in the same translated files.
///
/// # Safety
/// Same contract as [`ZeroMemory`].
#[macro_export]
macro_rules! RtlZeroMemory {
    ($dst:expr, $len:expr $(,)?) => {{
        core::ptr::write_bytes($dst as *mut u8, 0u8, $len as usize);
    }};
}

/// `ntdef.h` — `#define RtlCopyMemory(D, S, L) memcpy((D), (S), (L))`. The core intrinsic
/// lowers to the imported `memcpy`; that is only a hazard INSIDE a memcpy implementation.
#[macro_export]
macro_rules! RtlCopyMemory {
    ($dst:expr, $src:expr, $len:expr $(,)?) => {{
        core::ptr::copy_nonoverlapping($src as *const u8, $dst as *mut u8, $len as usize);
    }};
}

/// `winbase.h` — `#define CopyMemory RtlCopyMemory`.
#[macro_export]
macro_rules! CopyMemory {
    ($($args:tt)*) => {
        $crate::RtlCopyMemory!($($args)*)
    };
}

/// `winbase.h` — `#define MoveMemory RtlMoveMemory`.
#[macro_export]
macro_rules! MoveMemory {
    ($($args:tt)*) => {
        $crate::RtlMoveMemory!($($args)*)
    };
}

/// `ntdef.h` — `#define RtlMoveMemory(D, S, L) memmove((D), (S), (L))`: overlap allowed.
#[macro_export]
macro_rules! RtlMoveMemory {
    ($dst:expr, $src:expr, $len:expr $(,)?) => {{
        core::ptr::copy($src as *const u8, $dst as *mut u8, $len as usize);
    }};
}

/// `ntdef.h` — `#define RtlFillMemory(D, L, F) memset((D), (F), (L))`. NB the argument order:
/// LENGTH before FILL, unlike memset.
#[macro_export]
macro_rules! RtlFillMemory {
    ($dst:expr, $len:expr, $fill:expr $(,)?) => {{
        core::ptr::write_bytes($dst as *mut u8, ($fill) as u8, $len as usize);
    }};
}

/// MSVC's `_countof(a)` — `(sizeof(a)/sizeof(a[0]))`.
///
/// Result is `u32`, not `usize`. C's is `size_t`, but this is the spelling the four crates it
/// replaces settled on because every one of the 201 call sites feeds a `DWORD`/`UINT` parameter
/// of a Win32 API. A site that wants a length takes an `as usize`.
#[macro_export]
macro_rules! _countof {
    ($a:expr $(,)?) => {
        ($a).len() as u32
    };
}

/// `winnt.h` — `#define ARRAYSIZE(A) RTL_NUMBER_OF_V2(A)`. The SAL spelling of [`_countof`],
/// same result type for the same reason.
#[macro_export]
macro_rules! ARRAYSIZE {
    ($a:expr $(,)?) => {
        ($a).len() as u32
    };
}

/// The element count of the array behind *p*, read from its TYPE: no reference is made, so
/// it is sound on a field of a `#[repr(packed)]` struct, where `ARRAY_SIZE!`'s `.len()`
/// auto-borrows the field and is rejected (E0793). msacm32's ACM structs are `pack(1)`:
/// `ARRAY_SIZE(paftd->szFormatTag)` is `ARRAY_SIZE_PACKED!((*paftd).szFormatTag)`.
pub const fn array_len_raw<T, const N: usize>(_p: *const [T; N]) -> usize {
    N
}

/// [`ARRAY_SIZE`] for a PLACE of array type that may sit in a packed struct; `u32` like it.
#[macro_export]
macro_rules! ARRAY_SIZE_PACKED {
    ($a:expr $(,)?) => {
        $crate::array_len_raw(::core::ptr::addr_of!($a)) as u32
    };
}

/// Wine's `#define ARRAY_SIZE(x) (sizeof(x) / sizeof((x)[0]))` — the Wine-derived DLLs'
/// spelling of [`ARRAYSIZE`], `u32` for the same reason: comctl32's 63 sites feed `UINT`/`INT`.
#[macro_export]
macro_rules! ARRAY_SIZE {
    ($a:expr $(,)?) => {
        ($a).len() as u32
    };
}

/// `ntbasedef.h` — `#define RTL_NUMBER_OF(A) (sizeof(A)/sizeof((A)[0]))` (`RTL_NUMBER_OF_V1`).
/// The kernel's spelling of [`ARRAYSIZE`], and `u32` for the same reason as [`_countof`]: the
/// kernel call sites compare it against `ULONG` indices (pciidex's chipset tables: 14 sites).
#[macro_export]
macro_rules! RTL_NUMBER_OF {
    ($a:expr $(,)?) => {
        ($a).len() as u32
    };
}

/// `ntbasedef.h:715` — `#define RTL_NUMBER_OF_FIELD(type, field)
/// (RTL_NUMBER_OF(RTL_FIELD_TYPE(type, field)))`: the element count of an array FIELD, taken
/// from the type alone. C uses it as an array bound (setup's `WCHAR PathBuffer[
/// RTL_NUMBER_OF_FIELD(VOLINFO, DeviceName) + 1]`), so this is const-evaluable and `usize`.
/// No instance is read: the field's address is formed in an uninitialised slot, never a null.
#[macro_export]
macro_rules! RTL_NUMBER_OF_FIELD {
    (@field $t:ty, $($f:tt)+) => {{
        const fn __len<T, const N: usize>(_: *const [T; N]) -> usize {
            N
        }
        let slot = core::mem::MaybeUninit::<$t>::uninit();
        __len(unsafe { core::ptr::addr_of!((*slot.as_ptr()).$($f)+) })
    }};
    // One field name, with the trailing comma rustfmt adds to a call it wraps over lines
    // (usetup's `RTL_NUMBER_OF_FIELD(\n VOLINFO,\n DeviceName,\n)`), which the `tt` arm
    // below would swallow into the field path.
    ($t:ty, $f:ident $(,)?) => {
        $crate::RTL_NUMBER_OF_FIELD!(@field $t, $f)
    };
    ($t:ty, $($f:tt)+) => {
        $crate::RTL_NUMBER_OF_FIELD!(@field $t, $($f)+)
    };
}

/// The pieces `DPRINT1!` expands to. Not for direct use.
#[doc(hidden)]
pub mod dprint {
    extern "C" {
        /// ntdll's `ULONG __cdecl DbgPrint(PCCH Format, ...)`.
        pub fn DbgPrint(Format: *const core::ffi::c_char, ...) -> u32;
    }

    /// The enclosing function's name from a `type_name_of_val` path ending in the probe
    /// item (`a::b::Func::__here`, `a::Func::{{closure}}::__here`), copied NUL-terminated
    /// and truncated into `buf`.
    pub fn function_name(path: &str, buf: &mut [u8; 128]) -> *const core::ffi::c_char {
        let mut segs = path.rsplit("::").skip(1);
        let mut name = segs.next().unwrap_or("");
        while name == "{{closure}}" {
            name = segs.next().unwrap_or("");
        }
        let n = name.len().min(buf.len() - 1);
        buf[..n].copy_from_slice(&name.as_bytes()[..n]);
        buf[n] = 0;
        buf.as_ptr() as *const core::ffi::c_char
    }

    /// A DPRINT1 format, NUL-terminated: used in place if it already is, else copied
    /// (truncated) into the caller's stack buffer. Translations spell the format three ways
    /// (a str literal, a byte literal, a pointer).
    pub trait DprintFmt {
        fn fmt_ptr(self, buf: &mut [u8; 512]) -> *const core::ffi::c_char;
    }
    fn terminated(bytes: &[u8], buf: &mut [u8; 512]) -> *const core::ffi::c_char {
        if bytes.last() == Some(&0) {
            return bytes.as_ptr() as *const core::ffi::c_char;
        }
        let n = bytes.len().min(buf.len() - 1);
        buf[..n].copy_from_slice(&bytes[..n]);
        buf[n] = 0;
        buf.as_ptr() as *const core::ffi::c_char
    }
    impl DprintFmt for &'static str {
        fn fmt_ptr(self, buf: &mut [u8; 512]) -> *const core::ffi::c_char {
            terminated(self.as_bytes(), buf)
        }
    }
    impl<const N: usize> DprintFmt for &'static [u8; N] {
        fn fmt_ptr(self, buf: &mut [u8; 512]) -> *const core::ffi::c_char {
            terminated(self, buf)
        }
    }
    impl DprintFmt for *const i8 {
        fn fmt_ptr(self, _: &mut [u8; 512]) -> *const core::ffi::c_char {
            self as *const core::ffi::c_char
        }
    }
    impl DprintFmt for *const u8 {
        fn fmt_ptr(self, _: &mut [u8; 512]) -> *const core::ffi::c_char {
            self as *const core::ffi::c_char
        }
    }
    impl DprintFmt for *mut i8 {
        fn fmt_ptr(self, _: &mut [u8; 512]) -> *const core::ffi::c_char {
            self as *const core::ffi::c_char
        }
    }
}

/// `reactos/debug.h` `DPRINT1` as this tree builds it (`-DDBG=1`): `if (DbgPrint("(%s:%d) "
/// fmt, __RELFILE__, __LINE__, ...)) DbgPrint("(%s:%d) DbgPrint() failed!\n", ..)`, the prefix
/// printed separately because Rust cannot paste it onto a runtime format. The file is the
/// Rust one. A MACRO, never an out-of-line fn (an out-of-line no-op is an optimization
/// barrier). setuplib carried this by hand; every crate `rustconv port` scaffolded after it
/// got a no-op, and the deferred lint (`scan_dropped_prints`) caught two of them.
#[macro_export]
macro_rules! DPRINT1 {
    ($fmt:expr $(, $arg:expr)* $(,)?) => {{
        let mut __dprint1_buf = [0u8; 512];
        let __dprint1_fmt = $crate::dprint::DprintFmt::fmt_ptr($fmt, &mut __dprint1_buf);
        let __dprint1_file = concat!(file!(), "\0").as_ptr() as *const core::ffi::c_char;
        $crate::dprint::DbgPrint(b"(%s:%d) \0".as_ptr() as *const core::ffi::c_char, __dprint1_file, line!());
        if $crate::dprint::DbgPrint(__dprint1_fmt $(, $arg)*) != 0 {
            $crate::dprint::DbgPrint(
                b"(%s:%d) DbgPrint() failed!\n\0".as_ptr() as *const core::ffi::c_char,
                __dprint1_file,
                line!(),
            );
        }
    }};
}

/// C's `__FUNCTION__` at the macro's call site, NUL-terminated in the caller's buffer
/// (`&mut [u8; 128]`). A
/// local `fn __here` names its enclosing item path (`crate::m::Func::__here`); the
/// enclosing function is the last segment once `__here` and any `{{closure}}` are dropped.
#[macro_export]
macro_rules! __FUNCTION__ {
    ($buf:expr) => {{
        fn __here() {}
        $crate::dprint::function_name(::core::any::type_name_of_val(&__here), $buf)
    }};
}

/// reactos/debug.h's DBG=1 `UNIMPLEMENTED`:
/// `__NOTICE(WARNING, "is UNIMPLEMENTED!\n")`, i.e.
/// `DbgPrint("WARNING:  %s at %s:%d is UNIMPLEMENTED!\n", __FUNCTION__, __RELFILE__, __LINE__)`.
/// It PRINTS in this DBG=1 tree. 308 scaffolded preludes had it as a no-op until 2026-12-09.
/// The file is the Rust one, as in `DPRINT1!`. Wine modules use wine/debug.h's form instead
/// (`FIXME("%s is UNIMPLEMENTED!\n", __FUNCTION__)`): see `WINE_UNIMPLEMENTED!`.
#[macro_export]
macro_rules! UNIMPLEMENTED {
    () => {{
        let mut __unimpl_fn = [0u8; 128];
        let __unimpl_name = $crate::__FUNCTION__!(&mut __unimpl_fn);
        $crate::dprint::DbgPrint(
            b"WARNING:  %s at %s:%d is UNIMPLEMENTED!\n\0".as_ptr() as *const core::ffi::c_char,
            __unimpl_name,
            concat!(file!(), "\0").as_ptr() as *const core::ffi::c_char,
            line!(),
        );
    }};
}

/// reactos/debug.h's `UNIMPLEMENTED_ONCE`: `UNIMPLEMENTED` the first time this call site runs.
#[macro_export]
macro_rules! UNIMPLEMENTED_ONCE {
    () => {{
        static __WARNED: ::core::sync::atomic::AtomicBool = ::core::sync::atomic::AtomicBool::new(false);
        if !__WARNED.swap(true, ::core::sync::atomic::Ordering::Relaxed) {
            $crate::UNIMPLEMENTED!();
        }
    }};
}

/// wine/debug.h's `UNIMPLEMENTED`: `WINE_FIXME("%s is UNIMPLEMENTED!\n", __FUNCTION__)`, on
/// the expanding crate's default channel (as `WINE_FIXME!`).
#[macro_export]
macro_rules! WINE_UNIMPLEMENTED {
    () => {{
        let mut __unimpl_fn = [0u8; 128];
        let __unimpl_name = $crate::__FUNCTION__!(&mut __unimpl_fn);
        $crate::WINE_FIXME!("%s is UNIMPLEMENTED!\n", __unimpl_name);
    }};
}

/// `guiddef.h:147` — `#define IsEqualGUID(rguid1, rguid2) (!memcmp(rguid1, rguid2,
/// sizeof(GUID)))`, for C callers (C++ gets an inline operator). `GUID` is 16 bytes on every
/// target, so the shared crate needs no GUID type: each argument may be a reference or a raw
/// pointer to one. Eight crates had re-ported this by hand, three with different signatures.
#[macro_export]
macro_rules! IsEqualGUID {
    ($a:expr, $b:expr $(,)?) => {{
        let a = $a as *const _ as *const u8;
        let b = $b as *const _ as *const u8;
        #[allow(unused_unsafe)]
        unsafe {
            core::slice::from_raw_parts(a, 16) == core::slice::from_raw_parts(b, 16)
        }
    }};
}

/// `ntbasedef.h:110` — `#define FIELD_OFFSET(Type, Field) ((LONG)__builtin_offsetof(Type,
/// Field))`. `LONG` is `i32` on every target (LLP64), so the result type is fixed.
#[macro_export]
macro_rules! FIELD_OFFSET {
    // `FIELD_OFFSET(DEVICE_RELATIONS, Objects[Count])` -- the size of a variable-length
    // struct holding `Count` elements. `offset_of!` refuses an index, so add the element
    // stride by hand: offsetof(field) + index * sizeof(element), as clang folds it.
    // `$(,)?`: rustfmt splits a long call and leaves a trailing comma (dbghelp cpu_i386).
    ($t:ty, $($f:ident).+ [ $idx:expr ] $(,)?) => {{
        const fn __elem<T, const N: usize>(_: *const [T; N]) -> usize {
            core::mem::size_of::<T>()
        }
        let slot = core::mem::MaybeUninit::<$t>::uninit();
        let stride = __elem(unsafe { core::ptr::addr_of!((*slot.as_ptr()).$($f).+) });
        ((core::mem::offset_of!($t, $($f).+) + ($idx) as usize * stride) as i32)
    }};
    ($t:ty, $($f:ident).+ $(,)?) => {
        (core::mem::offset_of!($t, $($f).+) as i32)
    };
    // An index INSIDE the path (`List[0].PartialResourceList.PartialDescriptors`):
    // offset_of! refuses it, so take the member's address in an uninitialised slot and
    // subtract the base. No reference is formed and nothing is read.
    ($t:ty, $($f:tt)+) => {{
        let slot = core::mem::MaybeUninit::<$t>::uninit();
        let base = slot.as_ptr();
        let field = unsafe { core::ptr::addr_of!((*base).$($f)+) };
        ((field as *const u8 as usize) - (base as *const u8 as usize)) as i32
    }};
}

/// `ntbasedef.h:682` — `#define RTL_FIELD_SIZE(type, field) (sizeof(((type *)0)->field))`, a
/// `size_t`. Const-evaluable; the field's address is formed in an uninitialised slot.
#[macro_export]
macro_rules! RTL_FIELD_SIZE {
    ($t:ty, $($f:tt)+) => {{
        const fn __size<T>(_: *const T) -> usize {
            core::mem::size_of::<T>()
        }
        let slot = core::mem::MaybeUninit::<$t>::uninit();
        __size(unsafe { core::ptr::addr_of!((*slot.as_ptr()).$($f)+) })
    }};
}

/// `ntbasedef.h:684` — `FIELD_OFFSET(type, field) + RTL_FIELD_SIZE(type, field)`: `LONG +
/// size_t` is a `size_t` in C, so this is `usize`.
#[macro_export]
macro_rules! RTL_SIZEOF_THROUGH_FIELD {
    // Through FIELD_OFFSET!, which also takes a path with an index in it.
    ($t:ty, $($f:tt)+) => {
        ($crate::FIELD_OFFSET!($t, $($f)+) as usize + $crate::RTL_FIELD_SIZE!($t, $($f)+))
    };
}

/// `ndk/rtlfuncs.h` — `#define RtlGetProcessHeap() (NtCurrentPeb()->ProcessHeap)`. The one
/// macro here that names something outside `core`: `NtCurrentPeb` resolves at the CALL SITE,
/// which every user-mode crate has through its island's `ntdll_sys::nt` glob. A macro rather
/// than a fn so it can never collide with the `fn RtlGetProcessHeap` several crates already
/// define (a different namespace), and `port resolve` does not import it into those.
#[macro_export]
macro_rules! RtlGetProcessHeap {
    () => {
        (*NtCurrentPeb()).ProcessHeap
    };
}

/// `ntbasedef.h:329` — `#define UNREFERENCED_PARAMETER(P) ((void)(P))`.
#[macro_export]
macro_rules! UNREFERENCED_PARAMETER {
    ($($p:expr),+ $(,)?) => {{
        $(let _ = &$p;)+
    }};
}

/// `ntdddisk.h:315` — `IsFTPartition(t)`: the NTFT bit (0x80) set and, with the VALID_NTFT
/// bits (0xC0) cleared, HUGE (0x06), IFS (0x07), FAT32 (0x0B) or FAT32_XINT13 (0x0C).
/// The partition-type macros take a `UCHAR` and are spelled with literal values, never the
/// `PARTITION_*` names, which would resolve in the caller's scope (see the top of the file).
#[macro_export]
macro_rules! IsFTPartition {
    ($t:expr $(,)?) => {{
        let t = ($t) as u8;
        (t & 0x80) != 0 && matches!(t & !0xC0, 0x06 | 0x07 | 0x0B | 0x0C)
    }};
}

/// `ntdddisk.h:321` — EXTENDED (0x05) or XINT13_EXTENDED (0x0F).
#[macro_export]
macro_rules! IsContainerPartition {
    ($t:expr $(,)?) => {
        matches!(($t) as u8, 0x05 | 0x0F)
    };
}

/// `ntdddisk.h:326`, the `__REACTOS__` arm (the tree always builds it): IsFTPartition, or FAT_12
/// 0x01, FAT_16 0x04, HUGE 0x06, IFS 0x07, FAT32 0x0B, FAT32_XINT13 0x0C, XINT13 0x0E,
/// LINUX 0x83, OLD_LINUX 0x43, ISO9660 0x96, FREEBSD 0xA5, OPENBSD 0xA6, NETBSD 0xA9.
#[macro_export]
macro_rules! IsRecognizedPartition {
    ($t:expr $(,)?) => {{
        let t = ($t) as u8;
        $crate::IsFTPartition!(t)
            || matches!(
                t,
                0x01 | 0x04
                    | 0x06
                    | 0x07
                    | 0x0B
                    | 0x0C
                    | 0x0E
                    | 0x83
                    | 0x43
                    | 0x96
                    | 0xA5
                    | 0xA6
                    | 0xA9
            )
    }};
}

/// `ntdef.h` / `obtypes.h` — `InitializeObjectAttributes(p, n, a, r, s)`, a BLOCK macro that
/// fills an `OBJECT_ATTRIBUTES` field by field. It stays a macro: it writes through the
/// destination pointer, so a function would need a `&mut` and change every call site. Hand
/// ported into kernel32 and ntmarta before this. `Length` uses the inferred pointee type, so
/// the body never names `OBJECT_ATTRIBUTES` (see the hygiene note at the top); `p` is
/// evaluated once, where C evaluates it six times — the same for every side-effect-free `p`.
#[macro_export]
macro_rules! InitializeObjectAttributes {
    ($p:expr, $n:expr, $a:expr, $r:expr, $s:expr $(,)?) => {{
        let p = $p;
        // The destination may still be uninitialized. Infer T without borrowing it.
        fn object_size<T>(_: *const T) -> usize { core::mem::size_of::<T>() }
        (*p).Length = object_size(p) as _;
        (*p).RootDirectory = $r;
        (*p).Attributes = $a as _;
        (*p).ObjectName = $n;
        (*p).SecurityDescriptor = $s;
        (*p).SecurityQualityOfService = core::ptr::null_mut();
    }};
}

// ================= ntdef.h / debug.h — assertions, strings, pointer and page helpers ==========

/// The arguments of a debug macro whose channel is OFF (`TRACE`/`WARN`, a stubbed `DPRINT`),
/// TYPE-CHECKED but never evaluated or emitted. They sit in a closure that is never called:
/// the closure body is name-resolved and type-checked like any code, but no call means no codegen,
/// so a debug helper that is declared and never linked still links. A swallowing
/// `($($t:tt)*) => {{}}` compiles nothing, so a stale argument (a renamed local, a field
/// that moved) rots silently, and every value computed only for a trace reads as unused.
/// No catch-all arm: a call that is not `fmt, args..` must fail, not vanish.
#[macro_export]
macro_rules! DBG_TYPECHECK {
    () => {{}};
    ($fmt:expr $(, $arg:expr)* $(,)?) => {{
        let _ = || {
            // wine/debug.h's string helpers, in scope for the check even in a crate that
            // never imported them (a stale `debugstr_w` was the commonest rotted argument).
            #[allow(unused_imports)]
            use $crate::{debugstr_a, debugstr_an, debugstr_guid, debugstr_w, debugstr_wn};
            #[allow(unused_unsafe)]
            unsafe {
                // `let _ = place;` binds nothing: no read, no move, no borrow, so a packed
                // field or a moved local is fine, and the name still resolves and type-checks.
                let _ = $fmt;
                $(let _ = $arg;)*
            }
        };
    }};
}

/// shellutils.h:88 `FAILED_UNEXPECTEDLY(hr)` -- `_ROS_FAILED_HELPER`: `FAILED(hr)`, and on
/// failure the trace `<file>:<line>: Unexpected failure (<expr>)=<hr>.` The header selects this
/// arm with `#if 1`, so it is the shipping behaviour, not a debug extra; every port of it as a
/// bare `< 0` dropped the one line that says which shell call failed. The C sends it through
/// OutputDebugStringA; DbgPrint is where that lands without a debugger, and this crate links
/// no kernel32. The file is the Rust one.
/// C also calls it as a bare statement for the trace alone (fontext, stobject), so the value
/// goes through a binding: a bare `<` in statement position is an `unused_must_use`.
#[macro_export]
macro_rules! FAILED_UNEXPECTEDLY {
    ($hr:expr $(,)?) => {{
        let __hr: i32 = ($hr) as i32;
        let failed: bool = __hr < 0;
        if failed {
            $crate::dprint::DbgPrint(
                b"%s:%d: Unexpected failure (%s)=%08x.\n\0".as_ptr() as *const core::ffi::c_char,
                concat!(file!(), "\0").as_ptr() as *const core::ffi::c_char,
                line!(),
                concat!(stringify!($hr), "\0").as_ptr() as *const core::ffi::c_char,
                __hr,
            );
        }
        failed
    }};
}

/// MSVC's `__debugbreak()` intrinsic: the breakpoint instruction inline, never a call (the
/// compiler emits `int3` / `brk #0xf000` in place, so there is no import to resolve).
#[inline(always)]
pub unsafe fn __debugbreak() {
    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    core::arch::asm!("int3");
    #[cfg(target_arch = "aarch64")]
    core::arch::asm!("brk #0xf000");
}

/// debug.h `UNIMPLEMENTED_DBGBREAK(...)`: an ERROR notice, then `DbgBreakPoint()`. Unconditional
/// in the header (not under DBG), so it is ported as written -- without a debugger attached the
/// break is an unhandled STATUS_BREAKPOINT, exactly as the C. The optional printf message is
/// not carried.
#[macro_export]
macro_rules! UNIMPLEMENTED_DBGBREAK {
    ($($t:tt)*) => {{
        extern "C" {
            fn DbgPrint(format: *const u8, ...) -> u32;
        }
        extern "system" {
            fn DbgBreakPoint();
        }
        DbgPrint(
            "(%s:%d) ERROR is UNIMPLEMENTED!\n\0".as_ptr(),
            concat!(file!(), "\0").as_ptr(),
            line!() as i32,
        );
        DbgBreakPoint();
    }};
}

/// `UNREACHABLE` — ntbasedef.h:815 `#define UNREACHABLE __builtin_unreachable()`. The C makes
/// reaching it undefined behaviour; this stops loudly instead (`unreachable!()`), because
/// `unreachable_unchecked` licenses LLVM to delete the very check that would have caught a
/// broken assumption (scan_assert_to_ub). Same meaning when the C is right; a crash, not
/// silent corruption, when it is not.
#[macro_export]
macro_rules! UNREACHABLE {
    () => {
        unreachable!()
    };
}

/// `debug.h` — `ASSERT(exp)`. Inert, matching the release (`!DBG`) build where the header
/// defines it to `((VOID)0)`: the expression is TYPE-CHECKED but never evaluated, so a body
/// that asserts on a name it never defines still fails to compile, and no side effect of the
/// expression runs. Any scalar C would accept is accepted (`ASSERT(FALSE)`, `ASSERT(p)`), which
/// `debug_assert!` (bool only) would not. A `macro_rules!`, never an out-of-line no-op `fn`
/// (AGENTS.md: a no-op call is an optimisation barrier that uncloaks ABI mismatches).
#[macro_export]
macro_rules! ASSERT {
    ($e:expr $(,)?) => {{
        if false {
            let _ = &$e;
        }
    }};
}

/// C's truth test, for `assert!` below: any scalar or pointer C would accept in `if (x)`.
pub trait CTruth {
    fn c_truth(self) -> bool;
}
macro_rules! c_truth_int {
    ($($t:ty)*) => { $(impl CTruth for $t { #[inline(always)] fn c_truth(self) -> bool { self != 0 } })* };
}
c_truth_int!(i8 u8 i16 u16 i32 u32 i64 u64 isize usize);
impl CTruth for bool {
    #[inline(always)]
    fn c_truth(self) -> bool {
        self
    }
}
impl<T: ?Sized> CTruth for *const T {
    #[inline(always)]
    fn c_truth(self) -> bool {
        !self.is_null()
    }
}
impl<T: ?Sized> CTruth for *mut T {
    #[inline(always)]
    fn c_truth(self) -> bool {
        !self.is_null()
    }
}

/// `<assert.h>` — `assert(e)` as a module built WITHOUT `NDEBUG` has it (every wine DLL here:
/// none of their CMakeLists define it): a false expression calls the CRT's `_assert(expr,
/// file, line)`, which reports and aborts. Unlike `ASSERT!` above this one is LIVE. A client
/// forwards to it from a `macro_rules! assert` in its `#[macro_use]` prelude (d3d11-rust): that
/// TEXTUAL scope beats core's `assert!` -- which takes only a `bool` and panics instead of
/// reaching the CRT -- whereas a glob-imported `pub use` of it is ambiguous with core's (E0659).
/// First copy was comctl32's prelude; d3d11 was the second (2026-12-06), so it lives here.
// In its own module so the `macro_rules!` TEXTUAL scope ends there: placed at file scope it
// would capture every later bare `assert!` in this crate (C_ASSERT's const one, the tests'
// formatted ones). `#[macro_export]` still publishes it as `win32macros_rust::assert`.
mod c_assert {
    #[macro_export]
    macro_rules! assert {
        ($e:expr $(,)?) => {{
            if !$crate::CTruth::c_truth($e) {
                extern "C" {
                    fn _assert(message: *const i8, file: *const i8, line: u32);
                }
                unsafe {
                    _assert(
                        concat!(stringify!($e), "\0").as_ptr() as _,
                        concat!(file!(), "\0").as_ptr() as _,
                        line!(),
                    );
                }
            }
        }};
    }
}

/// `ntdef.h` — `C_ASSERT(e)`: a compile-time assertion, usable as a statement in a body. C
/// asserts the value is NONZERO, so any constant scalar is accepted, as `ASSERT!` accepts
/// one: cabview's `C_ASSERT(FLATFOLDER)` is a `UINT`. With `assert!($e)` alone rustc blamed
/// the call site for the `bool`, and crate-repair's c_truthiness wrapped the whole statement
/// in `(.. != 0)`, which no longer parses.
#[macro_export]
macro_rules! C_ASSERT {
    ($e:expr $(,)?) => {
        const _: () = ::core::assert!(($e) as i64 != 0);
    };
}

/// A wide string `RTL_CONSTANT_STRING!` can measure: a `[u16; N]` array (C's `sizeof`, NULs
/// included, exactly) or a NUL-terminated pointer (walked to its NUL — what `sizeof` of the
/// literal it points at gives, for a literal with no embedded NUL).
pub trait WideSource {
    fn wide_ptr(&self) -> *mut u16;
    /// Bytes C's `sizeof(s)` reports: the terminator included.
    fn wide_bytes(&self) -> usize;
}

impl<const N: usize> WideSource for [u16; N] {
    fn wide_ptr(&self) -> *mut u16 {
        self.as_ptr() as *mut u16
    }
    fn wide_bytes(&self) -> usize {
        core::mem::size_of_val(self)
    }
}

impl WideSource for *const u16 {
    fn wide_ptr(&self) -> *mut u16 {
        *self as *mut u16
    }
    fn wide_bytes(&self) -> usize {
        let mut n = 0usize;
        // SAFETY: RTL_CONSTANT_STRING is only ever applied to a NUL-terminated literal.
        unsafe {
            while *self.add(n) != 0 {
                n += 1;
            }
        }
        (n + 1) * core::mem::size_of::<u16>()
    }
}

impl WideSource for *mut u16 {
    fn wide_ptr(&self) -> *mut u16 {
        *self
    }
    fn wide_bytes(&self) -> usize {
        (*self as *const u16).wide_bytes()
    }
}

/// The number of UTF-16 units in `s`.
pub const fn utf16_len(s: &str) -> usize {
    let bytes = s.as_bytes();
    let (mut i, mut units) = (0, 0);
    while i < bytes.len() {
        // One unit per leading byte, two for the four-byte forms (a surrogate pair).
        if bytes[i] & 0xC0 != 0x80 {
            units += if bytes[i] >= 0xF0 { 2 } else { 1 };
        }
        i += 1;
    }
    units
}

/// `s` in UTF-16 with a terminating NUL: `N` is `utf16_len(s) + 1`.
pub const fn utf16z<const N: usize>(s: &str) -> [u16; N] {
    let bytes = s.as_bytes();
    let mut out = [0u16; N];
    let (mut i, mut units) = (0, 0);
    while i < bytes.len() {
        let (mut c, extra) = match bytes[i] {
            b if b < 0x80 => (b as u32, 0),
            b if b < 0xE0 => ((b & 0x1F) as u32, 1),
            b if b < 0xF0 => ((b & 0x0F) as u32, 2),
            b => ((b & 0x07) as u32, 3),
        };
        let mut k = 1;
        while k <= extra {
            c = (c << 6) | (bytes[i + k] & 0x3F) as u32;
            k += 1;
        }
        i += extra + 1;
        if c >= 0x1_0000 {
            c -= 0x1_0000;
            out[units] = 0xD800 + (c >> 10) as u16;
            units += 1;
            c = 0xDC00 + (c & 0x3FF);
        }
        out[units] = c as u16;
        units += 1;
    }
    core::assert!(units + 1 == N);
    out
}

/// `ntdef.h` — `RTL_CONSTANT_STRING(s)` = `{ sizeof(s) - sizeof((s)[0]), sizeof(s), (PWSTR)(s) }`.
/// `Length` excludes the terminator and `MaximumLength` includes it: a hand-inlined copy in
/// setuplib counted the NUL in both. Builds the CALLER's `_UNICODE_STRING` (bindgen's struct
/// tag, emitted into every island) — the one type this crate cannot share, see "The boundary".
///
/// Given a literal, `RTL_CONSTANT_STRING!("\\Registry\\Machine")`, it is a constant expression
/// and needs no `w!`, so it also initialises a `static`. Prefer it to writing the numbers.
#[macro_export]
macro_rules! RTL_CONSTANT_STRING {
    ($s:literal $(,)?) => {{
        const WIDE: &[u16; $crate::utf16_len($s) + 1] = &$crate::utf16z($s);
        const BYTES: usize = core::mem::size_of_val(WIDE);
        const { core::assert!(BYTES <= u16::MAX as usize, "longer than a UNICODE_STRING can say") };
        _UNICODE_STRING {
            Length: (BYTES - core::mem::size_of::<u16>()) as u16,
            MaximumLength: BYTES as u16,
            Buffer: WIDE.as_ptr() as *mut u16 as _,
        }
    }};
    ($s:expr $(,)?) => {{
        // BORROW the place: `let src = $s;` would copy an array argument, and Buffer would
        // point at that stack copy (the known-answer test below caught exactly that).
        let src = &$s;
        let bytes = $crate::WideSource::wide_bytes(src);
        _UNICODE_STRING {
            Length: (bytes - core::mem::size_of::<u16>()) as u16,
            MaximumLength: bytes as u16,
            Buffer: $crate::WideSource::wide_ptr(src) as _,
        }
    }};
}

/// `ntdef.h` — `DECLARE_CONST_UNICODE_STRING(name, L"..")` declares a `const UNICODE_STRING`
/// over a static buffer. A translation writes it as an expression,
/// `let KeyName = DECLARE_CONST_UNICODE_STRING!(KeyName, BUF.as_ptr());`, so this is
/// `RTL_CONSTANT_STRING` of the source -- the name is the `let`'s, not the macro's.
#[macro_export]
macro_rules! DECLARE_CONST_UNICODE_STRING {
    ($name:ident, $s:expr $(,)?) => {
        $crate::RTL_CONSTANT_STRING!($s)
    };
    // The value-only spelling a translation writes as `let Name = DECLARE_..(L"..")`.
    ($s:expr $(,)?) => {
        $crate::RTL_CONSTANT_STRING!($s)
    };
}

/// `basetsd.h` — `UlongToPtr(ul)` = `(PVOID)(ULONG_PTR)(ul)`: zero-extended, never sign-extended.
#[macro_export]
macro_rules! UlongToPtr {
    ($ul:expr $(,)?) => {
        (($ul) as u32 as usize as *mut core::ffi::c_void)
    };
}

// basetsd.h's integer <-> pointer conversions. On i386 these are MACROS, on _WIN64 `static
// inline` functions with the same bodies; the results are `void*` / 32-bit integers on every
// arch, so one definition serves all three. Signed sources SIGN-extend through `INT_PTR` /
// `LONG_PTR`; unsigned ones zero-extend through `UINT_PTR` / `ULONG_PTR`.

/// `IntToPtr(i)` = `((VOID*)(INT_PTR)((int)i))`.
#[macro_export]
macro_rules! IntToPtr {
    ($i:expr $(,)?) => {
        (($i) as i32 as isize as *mut core::ffi::c_void)
    };
}

/// `LongToPtr(l)` = `((VOID*)(LONG_PTR)((long)l))` (`long` is 32-bit on Windows).
#[macro_export]
macro_rules! LongToPtr {
    ($l:expr $(,)?) => {
        (($l) as i32 as isize as *mut core::ffi::c_void)
    };
}

/// `UIntToPtr(ui)` = `((VOID*)(UINT_PTR)((unsigned int)ui))`; `UintToPtr` is an alias.
#[macro_export]
macro_rules! UIntToPtr {
    ($ui:expr $(,)?) => {
        (($ui) as u32 as usize as *mut core::ffi::c_void)
    };
}

/// basetsd.h `#define UintToPtr(ui) UIntToPtr(ui)`.
#[macro_export]
macro_rules! UintToPtr {
    ($ui:expr $(,)?) => {
        $crate::UIntToPtr!($ui)
    };
}

/// `ULongToPtr(ul)` = `((VOID*)(ULONG_PTR)((unsigned long)ul))`.
#[macro_export]
macro_rules! ULongToPtr {
    ($ul:expr $(,)?) => {
        (($ul) as u32 as usize as *mut core::ffi::c_void)
    };
}

/// `ULongToHandle(h)` = `((HANDLE)(ULONG_PTR)(h))`; `UlongToHandle` is an alias.
#[macro_export]
macro_rules! ULongToHandle {
    ($h:expr $(,)?) => {
        (($h) as u32 as usize as *mut core::ffi::c_void)
    };
}

/// basetsd.h `#define UlongToHandle(ul) ULongToHandle(ul)`.
#[macro_export]
macro_rules! UlongToHandle {
    ($h:expr $(,)?) => {
        $crate::ULongToHandle!($h)
    };
}

/// `LongToHandle(h)` = `((HANDLE)(LONG_PTR)(h))`.
#[macro_export]
macro_rules! LongToHandle {
    ($h:expr $(,)?) => {
        (($h) as i32 as isize as *mut core::ffi::c_void)
    };
}

/// `PtrToInt(p)` = `((INT)(INT_PTR)(p))`; `PtrToLong` is the same width on Windows.
#[macro_export]
macro_rules! PtrToInt {
    ($p:expr $(,)?) => {
        (($p) as isize as i32)
    };
}

/// `PtrToLong(p)` = `((LONG)(LONG_PTR)(p))`.
#[macro_export]
macro_rules! PtrToLong {
    ($p:expr $(,)?) => {
        (($p) as isize as i32)
    };
}

/// `PtrToUint(p)` = `((UINT)(UINT_PTR)(p))`.
#[macro_export]
macro_rules! PtrToUint {
    ($p:expr $(,)?) => {
        (($p) as usize as u32)
    };
}

/// `HandleToUlong(h)` = `((ULONG)(ULONG_PTR)(h))`.
#[macro_export]
macro_rules! HandleToUlong {
    ($h:expr $(,)?) => {
        (($h) as usize as u32)
    };
}

/// `HandleToLong(h)` = `((LONG)(LONG_PTR)(h))`: sign-extending, so a predefined key such as
/// `HKEY_CURRENT_USER` (0x80000001) round-trips through `LongToHandle` on 64-bit too.
#[macro_export]
macro_rules! HandleToLong {
    ($h:expr $(,)?) => {
        (($h) as isize as i32)
    };
}

/// `ndk/mmtypes.h` — `PAGE_ROUND_UP(x)` = `(((ULONG_PTR)(x) + PAGE_SIZE - 1) & ~(PAGE_SIZE - 1))`.
/// The arithmetic is `ULONG_PTR` (`usize`) and so is the result; `PAGE_SIZE` is the caller's.
#[macro_export]
macro_rules! PAGE_ROUND_UP {
    ($x:expr $(,)?) => {
        ((($x) as usize).wrapping_add(PAGE_SIZE as usize - 1) & !(PAGE_SIZE as usize - 1))
    };
}

/// `basetsd.h` — `PtrToUlong(p)` = `(ULONG)(ULONG_PTR)(p)`: the low 32 bits of the pointer.
#[macro_export]
macro_rules! PtrToUlong {
    ($p:expr $(,)?) => {
        (($p) as usize as u32)
    };
}

/// `ntbasedef.h` — `DBG_UNREFERENCED_LOCAL_VARIABLE(L)` = `((void)(L))`.
#[macro_export]
macro_rules! DBG_UNREFERENCED_LOCAL_VARIABLE {
    ($l:expr $(,)?) => {{
        let _ = &$l;
    }};
}

/// `mmfuncs.h` — `ALIGN_UP(size, type)` = `ALIGN_UP_BY(size, sizeof(type))`, rounding `size` up
/// to a multiple of `sizeof(type)` in `ULONG_PTR` arithmetic.
///
/// The second argument is a TYPE in C. A translation that already lowered it to
/// `core::mem::size_of::<T>() as U` is accepted too (the first arms): atapi's port wrote exactly
/// that, and it names the same alignment.
#[macro_export]
macro_rules! ALIGN_UP {
    ($size:expr, core::mem::size_of::<$t:ty>() $(as $u:ty)? $(,)?) => {
        $crate::ALIGN_UP!($size, $t)
    };
    ($size:expr, size_of::<$t:ty>() $(as $u:ty)? $(,)?) => {
        $crate::ALIGN_UP!($size, $t)
    };
    ($size:expr, $t:ty $(,)?) => {
        ((($size) as usize).wrapping_add(core::mem::size_of::<$t>() - 1)
            & !(core::mem::size_of::<$t>() - 1))
    };
}

/// `ntbasedef.h` — `RTL_CONTAINS_FIELD(Struct, Size, Field)`: does a buffer of `Size` bytes at
/// `Struct` reach the END of `Field`? C's comparison is an `int`, so this is `i32` 0/1.
/// `Struct` is evaluated more than once, as in C.
#[macro_export]
macro_rules! RTL_CONTAINS_FIELD {
    ($s:expr, $size:expr, $($f:ident).+ $(,)?) => {{
        const fn __size<T>(_: *const T) -> usize {
            core::mem::size_of::<T>()
        }
        let field = core::ptr::addr_of!((*$s).$($f).+);
        ((field as *const u8).wrapping_add(__size(field))
            <= ($s as *const u8).wrapping_add(($size) as usize)) as i32
    }};
}

// ================= srb.h / ata.h — storage request macros =====================================
// Each yields C's own result type (`int` for SRB_STATUS, the `(UCHAR)` cast for IDE_SET_*);
// the conversion C does implicitly at the use (`Mode = IDE_SET_UDMA_MODE(m)` stores a UCHAR
// into a ULONG) is the CALL SITE's, which crate-repair casts there. An `as _` here could not
// infer under `match SRB_STATUS!(s) { .. }`.

/// `srb.h` — `SRB_STATUS(Status)`: the status with its two flag bits cleared,
/// SRB_STATUS_AUTOSENSE_VALID (`0x80`) and SRB_STATUS_QUEUE_FROZEN (`0x40`). `int` arithmetic in C.
#[macro_export]
macro_rules! SRB_STATUS {
    ($s:expr $(,)?) => {
        ((($s) as i32) & !(0x80 | 0x40))
    };
}

/// `ata.h` — `IDE_SET_DEFAULT_PIO_MODE(mode)` = `(UCHAR)1`; `mode` is not evaluated.
#[macro_export]
macro_rules! IDE_SET_DEFAULT_PIO_MODE {
    ($m:expr $(,)?) => {
        1u8
    };
}

/// `ata.h` — `IDE_SET_ADVANCE_PIO_MODE(mode)` = `(UCHAR)((1 << 3) | (mode))`.
#[macro_export]
macro_rules! IDE_SET_ADVANCE_PIO_MODE {
    ($m:expr $(,)?) => {
        (((1 << 3) | ($m)) as u8)
    };
}

/// `ata.h` — `IDE_SET_SWDMA_MODE(mode)` = `(UCHAR)((1 << 4) | (mode))`.
#[macro_export]
macro_rules! IDE_SET_SWDMA_MODE {
    ($m:expr $(,)?) => {
        (((1 << 4) | ($m)) as u8)
    };
}

/// `ata.h` — `IDE_SET_MWDMA_MODE(mode)` = `(UCHAR)((1 << 5) | (mode))`.
#[macro_export]
macro_rules! IDE_SET_MWDMA_MODE {
    ($m:expr $(,)?) => {
        (((1 << 5) | ($m)) as u8)
    };
}

/// `ata.h` — `IDE_SET_UDMA_MODE(mode)` = `(UCHAR)((1 << 6) | (mode))`.
#[macro_export]
macro_rules! IDE_SET_UDMA_MODE {
    ($m:expr $(,)?) => {
        (((1 << 6) | ($m)) as u8)
    };
}

// ================= constants bindgen folds away ===============================================

/// `ntbasedef.h:619` — `#define UNICODE_NULL ((WCHAR)0)`. A cast expression, so bindgen drops it.
pub const UNICODE_NULL: WCHAR = 0;

/// `ndk/extypes.h:77` — `#define INVALID_HANDLE_VALUE (HANDLE)-1`. A pointer literal.
pub const INVALID_HANDLE_VALUE: HANDLE = -1isize as HANDLE;

// ================= CRT function-like macros ===================================================
//
// In C these are macros, so no DLL exports them under these names and resolve will not declare
// them `extern`; a module that calls them got nothing at all. They are functions here, not
// `macro_rules!`, because the translated C spells them as calls (`iswspace(c)`, `min(a, b)`).

/// `minmax.h` / `stdlib.h` — `#define min(a,b) (((a) < (b)) ? (a) : (b))`. Generic because the
/// macro is: the result has the CALLER's type, so nothing width-dependent is shared.
///
/// `extern "C"`, not the Rust ABI: i386 user code builds without SSE, where the Rust ABI
/// cannot pass an f64 at all and rejects the `min::<f64>` instantiation at codegen (opengl32,
/// winegdi). The C ABI passes it on the stack (field manual, "i386 no-SSE float ABI").
#[inline]
pub extern "C" fn min<T: PartialOrd>(a: T, b: T) -> T {
    if a < b { a } else { b }
}

/// `minmax.h` / `stdlib.h` — `#define max(a,b) (((a) > (b)) ? (a) : (b))`.
#[inline]
pub extern "C" fn max<T: PartialOrd>(a: T, b: T) -> T {
    if a > b { a } else { b }
}

// ================= wine/heap.h =================================================================
//
// `static inline` in the header, so no DLL exports them and every wine-derived crate carried a
// hand copy (wldap32, advapi32, ...). One copy here. `SIZE_T` is `usize` on every target.

extern "system" {
    // kernel32. Private, like iswctype below: a consumer's own declarations stay its own.
    fn GetProcessHeap() -> *mut core::ffi::c_void;
    fn HeapAlloc(heap: *mut core::ffi::c_void, flags: u32, bytes: usize) -> *mut core::ffi::c_void;
    fn HeapReAlloc(
        heap: *mut core::ffi::c_void,
        flags: u32,
        mem: *mut core::ffi::c_void,
        bytes: usize,
    ) -> *mut core::ffi::c_void;
    fn HeapFree(heap: *mut core::ffi::c_void, flags: u32, mem: *mut core::ffi::c_void) -> i32;
}

/// `winnt.h` — `#define HEAP_ZERO_MEMORY 8`.
const HEAP_ZERO_MEMORY: u32 = 0x8;

/// `wine/heap.h` — `HeapAlloc(GetProcessHeap(), 0, len)`.
#[inline]
pub unsafe fn heap_alloc(len: usize) -> *mut core::ffi::c_void {
    unsafe { HeapAlloc(GetProcessHeap(), 0, len) }
}

/// `wine/heap.h` — `HeapAlloc(GetProcessHeap(), HEAP_ZERO_MEMORY, len)`.
#[inline]
pub unsafe fn heap_alloc_zero(len: usize) -> *mut core::ffi::c_void {
    unsafe { HeapAlloc(GetProcessHeap(), HEAP_ZERO_MEMORY, len) }
}

/// `wine/heap.h` — a NULL `mem` allocates, as `realloc` does.
#[inline]
pub unsafe fn heap_realloc(mem: *mut core::ffi::c_void, len: usize) -> *mut core::ffi::c_void {
    if mem.is_null() {
        return unsafe { HeapAlloc(GetProcessHeap(), 0, len) };
    }
    unsafe { HeapReAlloc(GetProcessHeap(), 0, mem, len) }
}

/// `wine/heap.h` — returns nothing; HeapFree's BOOL is dropped, as in the C.
#[inline]
pub unsafe fn heap_free(mem: *mut core::ffi::c_void) {
    unsafe { HeapFree(GetProcessHeap(), 0, mem) };
}

/// `wine/heap.h` — NULL when `count * size` overflows. `checked_mul` is the C's
/// `size && len / size != count` test.
#[inline]
pub unsafe fn heap_calloc(count: usize, size: usize) -> *mut core::ffi::c_void {
    match count.checked_mul(size) {
        Some(len) => unsafe { HeapAlloc(GetProcessHeap(), HEAP_ZERO_MEMORY, len) },
        None => core::ptr::null_mut(),
    }
}

// ================= wine/debug.h string helpers ==================================================
//
// `static __inline` over libwine's `wine_dbgstr_wn`/`wine_dbgstr_an`, so they link only into a
// module that links `wine` -- which every module that names them does (they are wine/debug.h).
// A per-crate `extern` copy of `debugstr_w` (the consensus route) links to nothing: inetcpl.

extern "C" {
    fn wine_dbgstr_wn(s: *const u16, n: i32) -> *const core::ffi::c_char;
    fn wine_dbgstr_an(s: *const core::ffi::c_char, n: i32) -> *const core::ffi::c_char;
}

/// `wine/debug.h` — `wine_dbgstr_wn(s, n)`.
#[inline]
pub unsafe fn debugstr_wn(s: *const u16, n: i32) -> *const core::ffi::c_char {
    unsafe { wine_dbgstr_wn(s, n) }
}

/// `wine/debug.h` — `wine_dbgstr_wn(s, -1)`.
#[inline]
pub unsafe fn debugstr_w(s: *const u16) -> *const core::ffi::c_char {
    unsafe { wine_dbgstr_wn(s, -1) }
}

/// `wine/debug.h` — `wine_dbgstr_an(s, n)`.
#[inline]
pub unsafe fn debugstr_an(s: *const core::ffi::c_char, n: i32) -> *const core::ffi::c_char {
    unsafe { wine_dbgstr_an(s, n) }
}

/// `wine/debug.h` — `wine_dbgstr_an(s, -1)`.
#[inline]
pub unsafe fn debugstr_a(s: *const core::ffi::c_char) -> *const core::ffi::c_char {
    unsafe { wine_dbgstr_an(s, -1) }
}

/// wine/debug.h: `static __inline const char *wine_dbgstr_w(const WCHAR *s) { return
/// wine_dbgstr_wn(s, -1); }`. An inline in the header, exported by nothing: extrac32 took a
/// tree-consensus `extern fn wine_dbgstr_w` and failed to link on all three arches.
#[inline(always)]
pub unsafe fn wine_dbgstr_w(s: *const u16) -> *const core::ffi::c_char {
    unsafe { wine_dbgstr_wn(s, -1) }
}

extern "C" {
    fn wine_dbg_sprintf(format: *const core::ffi::c_char, ...) -> *const core::ffi::c_char;
}

/// GUID's layout: fixed-width fields, the same on every target (shareable, unlike `HWND`).
#[repr(C)]
struct GuidLayout {
    data1: u32,
    data2: u16,
    data3: u16,
    data4: [u8; 8],
}

/// wine/debug.h:181 `wine_dbgstr_guid`, an inline no library exports (rpcss found it defined
/// nowhere; comctl32 carries its own copy). Generic over the pointee so each island's own
/// `GUID` passes straight in.
pub unsafe fn wine_dbgstr_guid<T>(id: *const T) -> *const core::ffi::c_char {
    if id.is_null() {
        return b"(null)\0".as_ptr() as *const core::ffi::c_char;
    }
    if (id as usize) >> 16 == 0 {
        return unsafe {
            wine_dbg_sprintf(b"<guid-0x%04lx>\0".as_ptr() as *const core::ffi::c_char, (id as usize) & 0xffff)
        };
    }
    let g = unsafe { &*(id as *const GuidLayout) };
    let d = g.data4;
    unsafe {
        wine_dbg_sprintf(
            b"{%08x-%04x-%04x-%02x%02x-%02x%02x%02x%02x%02x%02x}\0".as_ptr() as *const core::ffi::c_char,
            g.data1 as core::ffi::c_uint, g.data2 as core::ffi::c_uint, g.data3 as core::ffi::c_uint,
            d[0] as core::ffi::c_uint, d[1] as core::ffi::c_uint, d[2] as core::ffi::c_uint,
            d[3] as core::ffi::c_uint, d[4] as core::ffi::c_uint, d[5] as core::ffi::c_uint,
            d[6] as core::ffi::c_uint, d[7] as core::ffi::c_uint,
        )
    }
}

/// xdk/rtlfuncs.h `RtlSecureZeroMemory`, a FORCEINLINE no DLL exports -- so ntdll-sys's bindgen
/// declaration of it links nothing (ddraw: `undefined symbol: _RtlSecureZeroMemory`, all three
/// arches). credui and pdh each carried a copy of this; the third consumer moved it here.
/// Volatile stores, so the clear of a secret cannot be dropped as a dead write (the reason
/// the function exists) -- and never a plain byte loop, which LLVM folds into `memset`.
///
/// Generic over the length: each island's `SIZE_T` is its own `ULONG_PTR` (`c_ulong` on
/// i386, `c_ulonglong` on 64-bit), never `usize`, so a fixed parameter type fits no caller.
#[inline]
pub unsafe fn RtlSecureZeroMemory<L: Into<u64>>(
    Buffer: *mut core::ffi::c_void,
    Length: L,
) -> *mut core::ffi::c_void {
    let p = Buffer as *mut u8;
    for i in 0..Length.into() as usize {
        unsafe { core::ptr::write_volatile(p.add(i), 0) };
    }
    Buffer
}

/// winbase.h: `#define SecureZeroMemory RtlSecureZeroMemory`.
#[inline(always)]
pub unsafe fn SecureZeroMemory<L: Into<u64>>(
    Buffer: *mut core::ffi::c_void,
    Length: L,
) -> *mut core::ffi::c_void {
    unsafe { RtlSecureZeroMemory(Buffer, Length) }
}

/// windef.h `RECT`: four `LONG`s on every target, so the helpers below read any island's.
#[repr(C)]
struct RectLayout {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

/// wine/debug.h:218 `wine_dbgstr_rect`, an inline no library exports (ddraw: 18 callers).
/// Generic over the pointee, as `wine_dbgstr_guid` is, so each island's own `RECT` passes in.
pub unsafe fn wine_dbgstr_rect<T>(rect: *const T) -> *const core::ffi::c_char {
    if rect.is_null() {
        return c"(null)".as_ptr();
    }
    let r = unsafe { &*(rect as *const RectLayout) };
    unsafe {
        wine_dbg_sprintf(
            c"(%ld,%ld)-(%ld,%ld)".as_ptr(),
            r.left as core::ffi::c_long,
            r.top as core::ffi::c_long,
            r.right as core::ffi::c_long,
            r.bottom as core::ffi::c_long,
        )
    }
}

/// wine/debug.h `wine_dbgstr_point`: two `LONG`s on every target, so any island's `POINT`
/// passes in (generic, as `wine_dbgstr_rect`). `#[inline]` for the import reason below.
#[inline]
pub unsafe fn wine_dbgstr_point<T>(pt: *const T) -> *const core::ffi::c_char {
    if pt.is_null() {
        return c"(null)".as_ptr();
    }
    let p = unsafe { &*(pt as *const [i32; 2]) };
    unsafe { wine_dbg_sprintf(c"(%ld,%ld)".as_ptr(), p[0] as core::ffi::c_long, p[1] as core::ffi::c_long) }
}

/// wine/debug.h:194 `wine_dbgstr_fourcc`: `'DXT1'` when all four bytes print, else hex.
/// `#[inline]` like every helper here that calls an import: a plain `pub fn` is compiled into
/// this rlib, and its `wine_dbg_sprintf` reference then reached apphelp, which imports none
/// (`undefined symbol: _wine_dbg_sprintf` on all three arches).
#[inline]
pub unsafe fn wine_dbgstr_fourcc(fourcc: u32) -> *const core::ffi::c_char {
    let s = fourcc.to_le_bytes();
    if fourcc == 0 {
        return c"''".as_ptr();
    }
    // C's isprint() in the "C" locale: 0x20..=0x7e.
    if s.iter().all(|&b| (0x20..=0x7e).contains(&b)) {
        return unsafe { wine_dbg_sprintf(c"'%.4s'".as_ptr(), s.as_ptr() as *const core::ffi::c_char) };
    }
    unsafe { wine_dbg_sprintf(c"0x%08x".as_ptr(), fourcc as core::ffi::c_uint) }
}

/// wine/debug.h:397 `debugstr_fourcc(cc)` is `wine_dbgstr_fourcc(cc)`.
#[inline(always)]
pub unsafe fn debugstr_fourcc(cc: u32) -> *const core::ffi::c_char {
    unsafe { wine_dbgstr_fourcc(cc) }
}

/// wine/debug.h:392 `debugstr_guid(id)` is `wine_dbgstr_guid(id)`.
#[inline(always)]
pub unsafe fn debugstr_guid<T>(id: *const T) -> *const core::ffi::c_char {
    unsafe { wine_dbgstr_guid(id) }
}

// Every item from here that calls libwine is `#[inline]` or generic, so it is codegened only in
// a crate that calls it. A plain `pub fn` lands in this rlib's own object, which every consumer
// pulls in for the macros' helpers, and apphelp (no libwine) failed to link `wine_dbg_sprintf`.

/// `debugstr_time`: a REFERENCE_TIME (100 ns units) as seconds, `"1.5"`, `"-0.0000001"`.
/// The same static inline in Wine's strmbase.h, mfplat_private.h and mf_private.h.
/// Trailing zeros go, but never the one right after the point.
/// `#[inline]` like its neighbours: an out-of-line body is codegen'd into EVERY crate that
/// links this one, and its `wine_dbg_sprintf` import then fails non-Wine links (apphelp).
#[inline]
pub unsafe fn debugstr_time(time: i64) -> *const core::ffi::c_char {
    // C's `-time` on LLONG_MIN wraps to itself; as ULONGLONG that is 2^63, which is the
    // magnitude. `unsigned_abs` says so directly.
    let mut abstime: u64 = time.unsigned_abs();
    let mut buffer = [0u8; 23];
    let mut rev = [0u8; 23];
    let (mut i, mut j) = (0usize, 0usize);
    while abstime != 0 || i <= 8 {
        buffer[i] = b'0' + (abstime % 10) as u8;
        i += 1;
        abstime /= 10;
        if i == 7 {
            buffer[i] = b'.';
            i += 1;
        }
    }
    if time < 0 {
        buffer[i] = b'-';
        i += 1;
    }
    while i > 0 {
        i -= 1;
        rev[j] = buffer[i];
        j += 1;
    }
    while rev[j - 1] == b'0' && rev[j - 2] != b'.' {
        j -= 1;
    }
    rev[j] = 0;
    unsafe { wine_dbg_sprintf(c"%s".as_ptr(), rev.as_ptr() as *const core::ffi::c_char) }
}

/// wine/debug.h:228 `wine_dbgstr_longlong`: hex, the high half only when it is nonzero.
#[inline]
pub unsafe fn wine_dbgstr_longlong(ll: u64) -> *const core::ffi::c_char {
    // `unsigned long` is 32 bits on every Windows target (LLP64), so `%lx` takes a u32.
    unsafe {
        if ll >> 32 != 0 {
            wine_dbg_sprintf(c"%lx%08lx".as_ptr(), (ll >> 32) as u32, ll as u32)
        } else {
            wine_dbg_sprintf(c"%lx".as_ptr(), ll as u32)
        }
    }
}

// oaidl.h VARTYPE bits (wtypes.h).
const VT_TYPEMASK: u16 = 0x0fff;
const VT_VECTOR: u16 = 0x1000;
const VT_ARRAY: u16 = 0x2000;
const VT_BYREF: u16 = 0x4000;
const VT_BSTR_BLOB: u16 = 0x0fff;
const VT_EMPTY: u16 = 0;
const VT_NULL: u16 = 1;
const VT_I2: u16 = 2;
const VT_I4: u16 = 3;
const VT_R4: u16 = 4;
const VT_R8: u16 = 5;
const VT_CY: u16 = 6;
const VT_DATE: u16 = 7;
const VT_BSTR: u16 = 8;
const VT_DISPATCH: u16 = 9;
const VT_ERROR: u16 = 10;
const VT_BOOL: u16 = 11;
const VT_VARIANT: u16 = 12;
const VT_UNKNOWN: u16 = 13;
const VT_I1: u16 = 16;
const VT_UI1: u16 = 17;
const VT_UI2: u16 = 18;
const VT_UI4: u16 = 19;
const VT_I8: u16 = 20;
const VT_UI8: u16 = 21;
const VT_INT: u16 = 22;
const VT_UINT: u16 = 23;
const VT_VOID: u16 = 24;
const VT_RECORD: u16 = 36;

const VARIANT_TYPES: [&core::ffi::CStr; 74] = [
    c"VT_EMPTY", c"VT_NULL", c"VT_I2", c"VT_I4", c"VT_R4", c"VT_R8", c"VT_CY", c"VT_DATE",
    c"VT_BSTR", c"VT_DISPATCH", c"VT_ERROR", c"VT_BOOL", c"VT_VARIANT", c"VT_UNKNOWN",
    c"VT_DECIMAL", c"15", c"VT_I1", c"VT_UI1", c"VT_UI2", c"VT_UI4", c"VT_I8", c"VT_UI8",
    c"VT_INT", c"VT_UINT", c"VT_VOID", c"VT_HRESULT", c"VT_PTR", c"VT_SAFEARRAY",
    c"VT_CARRAY", c"VT_USERDEFINED", c"VT_LPSTR", c"VT_LPWSTR", c"32", c"33", c"34", c"35",
    c"VT_RECORD", c"VT_INT_PTR", c"VT_UINT_PTR", c"39", c"40", c"41", c"42", c"43", c"44", c"45",
    c"46", c"47", c"48", c"49", c"50", c"51", c"52", c"53", c"54", c"55", c"56", c"57", c"58", c"59",
    c"60", c"61", c"62", c"63", c"VT_FILETIME", c"VT_BLOB", c"VT_STREAM", c"VT_STORAGE",
    c"VT_STREAMED_OBJECT", c"VT_STORED_OBJECT", c"VT_BLOB_OBJECT", c"VT_CF", c"VT_CLSID",
    c"VT_VERSIONED_STREAM",
];

const VARIANT_FLAGS: [&core::ffi::CStr; 16] = [
    c"", c"|VT_VECTOR", c"|VT_ARRAY", c"|VT_VECTOR|VT_ARRAY", c"|VT_BYREF",
    c"|VT_VECTOR|VT_BYREF", c"|VT_ARRAY|VT_BYREF", c"|VT_VECTOR|VT_ARRAY|VT_BYREF",
    c"|VT_RESERVED", c"|VT_VECTOR|VT_RESERVED", c"|VT_ARRAY|VT_RESERVED",
    c"|VT_VECTOR|VT_ARRAY|VT_RESERVED", c"|VT_BYREF|VT_RESERVED",
    c"|VT_VECTOR|VT_BYREF|VT_RESERVED", c"|VT_ARRAY|VT_BYREF|VT_RESERVED",
    c"|VT_VECTOR|VT_ARRAY|VT_BYREF|VT_RESERVED",
];

/// wine/debug.h:238 `wine_dbgstr_vt`.
#[inline]
pub unsafe fn wine_dbgstr_vt(vt: u16) -> *const core::ffi::c_char {
    if vt & !VT_TYPEMASK != 0 {
        return unsafe {
            wine_dbg_sprintf(
                c"%s%s".as_ptr(),
                wine_dbgstr_vt(vt & VT_TYPEMASK),
                VARIANT_FLAGS[(vt >> 12) as usize].as_ptr(),
            )
        };
    }
    if let Some(name) = VARIANT_TYPES.get(vt as usize) {
        return name.as_ptr();
    }
    if vt == VT_BSTR_BLOB {
        return c"VT_BSTR_BLOB".as_ptr();
    }
    unsafe { wine_dbg_sprintf(c"vt(invalid %x)".as_ptr(), vt as core::ffi::c_uint) }
}

/// wine/debug.h `debugstr_vt(vt)` is `wine_dbgstr_vt(vt)`.
#[inline(always)]
pub unsafe fn debugstr_vt(vt: u16) -> *const core::ffi::c_char {
    unsafe { wine_dbgstr_vt(vt) }
}

/// wine/debug.h:302 `wine_dbgstr_variant`. Generic over the pointee, like `wine_dbgstr_guid`,
/// so each island's own `VARIANT` passes straight in. The layout read here is oaidl.h's and the
/// same on every target: `vt` at 0, three reserved WORDs, the value union at 8 (pointer-sized
/// members included, since the union is 8-aligned for its `LONGLONG`/`DOUBLE` members), and
/// `BRECORD`'s second pointer `pRecInfo` right after `pvRecord`.
pub unsafe fn wine_dbgstr_variant<T>(v: *const T) -> *const core::ffi::c_char {
    use core::ffi::{c_int, c_uint, c_void};
    if v.is_null() {
        return c"(null)".as_ptr();
    }
    let vt = unsafe { *(v as *const u16) };
    let val = unsafe { (v as *const u8).add(8) };
    // Every `at!` read is inside the `unsafe` block below: `v` is a VARIANT, whose union is
    // 16 bytes on every target.
    macro_rules! at {
        ($t:ty) => { *(val as *const $t) };
    }
    let p = v as *const c_void;
    unsafe {
        if vt & VT_BYREF != 0 {
            if vt == VT_VARIANT | VT_BYREF {
                return wine_dbg_sprintf(
                    c"%p {VT_VARIANT|VT_BYREF: %s}".as_ptr(),
                    p,
                    wine_dbgstr_variant(at!(*const u8)),
                );
            }
            if vt == VT_BSTR | VT_BYREF {
                let r = at!(*const *const u16);
                return wine_dbg_sprintf(
                    c"%p {VT_BSTR|VT_BYREF: %s}".as_ptr(),
                    p,
                    if r.is_null() { c"(none)".as_ptr() } else { wine_dbgstr_w(*r) },
                );
            }
            return wine_dbg_sprintf(c"%p {%s %p}".as_ptr(), p, wine_dbgstr_vt(vt), at!(*const c_void));
        }
        if vt & (VT_ARRAY | VT_VECTOR) != 0 {
            return wine_dbg_sprintf(c"%p {%s %p}".as_ptr(), p, wine_dbgstr_vt(vt), at!(*const c_void));
        }
        // C's variadic promotions: short/char to int, float to double.
        match vt {
            VT_EMPTY => wine_dbg_sprintf(c"%p {VT_EMPTY}".as_ptr(), p),
            VT_NULL => wine_dbg_sprintf(c"%p {VT_NULL}".as_ptr(), p),
            VT_I2 => wine_dbg_sprintf(c"%p {VT_I2: %d}".as_ptr(), p, at!(i16) as c_int),
            VT_I4 => wine_dbg_sprintf(c"%p {VT_I4: %d}".as_ptr(), p, at!(i32)),
            VT_R4 => wine_dbg_sprintf(c"%p {VT_R4: %f}".as_ptr(), p, at!(f32) as f64),
            VT_R8 => wine_dbg_sprintf(c"%p {VT_R8: %lf}".as_ptr(), p, at!(f64)),
            VT_CY => wine_dbg_sprintf(c"%p {VT_CY: %s}".as_ptr(), p, wine_dbgstr_longlong(at!(u64))),
            VT_DATE => wine_dbg_sprintf(c"%p {VT_DATE: %lf}".as_ptr(), p, at!(f64)),
            VT_BSTR => wine_dbg_sprintf(c"%p {VT_BSTR: %s}".as_ptr(), p, wine_dbgstr_w(at!(*const u16))),
            VT_DISPATCH => wine_dbg_sprintf(c"%p {VT_DISPATCH: %p}".as_ptr(), p, at!(*const c_void)),
            VT_ERROR => wine_dbg_sprintf(c"%p {VT_ERROR: %08x}".as_ptr(), p, at!(u32)),
            VT_BOOL => wine_dbg_sprintf(c"%p {VT_BOOL: %x}".as_ptr(), p, at!(i16) as c_int),
            VT_UNKNOWN => wine_dbg_sprintf(c"%p {VT_UNKNOWN: %p}".as_ptr(), p, at!(*const c_void)),
            VT_I1 => wine_dbg_sprintf(c"%p {VT_I1: %d}".as_ptr(), p, at!(i8) as c_int),
            VT_UI1 => wine_dbg_sprintf(c"%p {VT_UI1: %u}".as_ptr(), p, at!(u8) as c_uint),
            VT_UI2 => wine_dbg_sprintf(c"%p {VT_UI2: %d}".as_ptr(), p, at!(u16) as c_int),
            VT_UI4 => wine_dbg_sprintf(c"%p {VT_UI4: %d}".as_ptr(), p, at!(u32)),
            VT_I8 => wine_dbg_sprintf(c"%p {VT_I8: %s}".as_ptr(), p, wine_dbgstr_longlong(at!(u64))),
            VT_UI8 => wine_dbg_sprintf(c"%p {VT_UI8: %s}".as_ptr(), p, wine_dbgstr_longlong(at!(u64))),
            VT_INT => wine_dbg_sprintf(c"%p {VT_INT: %d}".as_ptr(), p, at!(i32)),
            VT_UINT => wine_dbg_sprintf(c"%p {VT_UINT: %u}".as_ptr(), p, at!(u32)),
            VT_VOID => wine_dbg_sprintf(c"%p {VT_VOID}".as_ptr(), p),
            VT_RECORD => wine_dbg_sprintf(
                c"%p {VT_RECORD: %p %p}".as_ptr(),
                p,
                at!(*const c_void),
                *(val.add(core::mem::size_of::<usize>()) as *const *const c_void),
            ),
            _ => wine_dbg_sprintf(c"%p {vt %s}".as_ptr(), p, wine_dbgstr_vt(vt)),
        }
    }
}

/// wine/debug.h `debugstr_variant(v)` is `wine_dbgstr_variant(v)`.
#[inline(always)]
pub unsafe fn debugstr_variant<T>(v: *const T) -> *const core::ffi::c_char {
    unsafe { wine_dbgstr_variant(v) }
}

/// wine/debug.h: `wine_dbgstr_a(s)` is `wine_dbgstr_an(s, -1)`, an inline like the above.
#[inline(always)]
pub unsafe fn wine_dbgstr_a(s: *const core::ffi::c_char) -> *const core::ffi::c_char {
    unsafe { wine_dbgstr_an(s, -1) }
}

extern "C" {
    // `int __cdecl iswctype(wint_t, wctype_t)`, exported by both ntdll and msvcrt. Private:
    // consumers that declare it themselves keep their own declaration.
    fn iswctype(c: u16, ty: u16) -> i32;
}

// `ctype.h:65-76` class masks.
const _UPPER: u16 = 0x1;
const _LOWER: u16 = 0x2;
const _DIGIT: u16 = 0x4;
const _SPACE: u16 = 0x8;
const _PUNCT: u16 = 0x10;
const _CONTROL: u16 = 0x20;
const _BLANK: u16 = 0x40;
const _HEX: u16 = 0x80;
const _ALPHA: u16 = 0x0100 | _UPPER | _LOWER;

extern "C" {
    // msvcrt's `size_t wcslen(const wchar_t *)` and `wint_t towlower(wint_t)`, private for
    // the same reason as iswctype.
    fn wcslen(s: *const u16) -> usize;
    fn towlower(c: u16) -> u16;
}

/// ReactOS `wine/unicode.h:28` — `#define strlenW(s) wcslen((s))` (not Wine's own inline,
/// which returns `unsigned int`; ours is msvcrt's `size_t`).
#[inline]
pub unsafe fn strlenW(s: *const u16) -> usize {
    unsafe { wcslen(s) }
}

/// `wchar.h:2602` — `__CRT_INLINE wchar_t *wmemchr(const wchar_t *, wchar_t, size_t)`. A header
/// inline, never a CRT export: the C never imports it, and an `extern` declaration of it in
/// a Rust crate links only where some other archive happens to define it (jscript-rust's
/// linked on i386/amd64 and was `undefined symbol: wmemchr` on arm64; windowscodecs' failed
/// to link on every arch the same way).
#[inline]
pub unsafe fn wmemchr(s: *const u16, c: u16, n: usize) -> *mut u16 {
    let mut i = 0;
    while i < n {
        if unsafe { *s.add(i) } == c {
            return unsafe { s.add(i) } as *mut u16;
        }
        i += 1;
    }
    core::ptr::null_mut()
}

/// ReactOS `wine/unicode.h:44` — `#define tolowerW(n) towlower((n))`.
#[inline]
pub unsafe fn tolowerW(c: u16) -> u16 {
    unsafe { towlower(c) }
}

/// `ctype.h:664` — `#define iswalpha(_c) (iswctype(_c,_ALPHA))`. `wint_t` is `u16`.
#[inline]
pub unsafe fn iswalpha(c: u16) -> i32 {
    unsafe { iswctype(c, _ALPHA) }
}

/// `ctype.h:665` — `iswctype(_c,_UPPER)`.
#[inline]
pub unsafe fn iswupper(c: u16) -> i32 {
    unsafe { iswctype(c, _UPPER) }
}

/// `ctype.h:666` — `iswctype(_c,_LOWER)`.
#[inline]
pub unsafe fn iswlower(c: u16) -> i32 {
    unsafe { iswctype(c, _LOWER) }
}

/// `ctype.h:667` — `iswctype(_c,_DIGIT)`.
#[inline]
pub unsafe fn iswdigit(c: u16) -> i32 {
    unsafe { iswctype(c, _DIGIT) }
}

/// `ctype.h:668` — `iswctype(_c,_HEX)`.
#[inline]
pub unsafe fn iswxdigit(c: u16) -> i32 {
    unsafe { iswctype(c, _HEX) }
}

/// `ctype.h:669` — `iswctype(_c,_SPACE)`.
#[inline]
pub unsafe fn iswspace(c: u16) -> i32 {
    unsafe { iswctype(c, _SPACE) }
}

/// `ctype.h:670` — `iswctype(_c,_PUNCT)`.
#[inline]
pub unsafe fn iswpunct(c: u16) -> i32 {
    unsafe { iswctype(c, _PUNCT) }
}

/// `ctype.h:671` — `iswctype(_c,_ALPHA|_DIGIT)`.
#[inline]
pub unsafe fn iswalnum(c: u16) -> i32 {
    unsafe { iswctype(c, _ALPHA | _DIGIT) }
}

/// `ctype.h:672` — `iswctype(_c,_BLANK|_PUNCT|_ALPHA|_DIGIT)`.
#[inline]
pub unsafe fn iswprint(c: u16) -> i32 {
    unsafe { iswctype(c, _BLANK | _PUNCT | _ALPHA | _DIGIT) }
}

/// `ctype.h:673` — `iswctype(_c,_PUNCT|_ALPHA|_DIGIT)`.
#[inline]
pub unsafe fn iswgraph(c: u16) -> i32 {
    unsafe { iswctype(c, _PUNCT | _ALPHA | _DIGIT) }
}

/// `ctype.h:674` — `iswctype(_c,_CONTROL)`.
#[inline]
pub unsafe fn iswcntrl(c: u16) -> i32 {
    unsafe { iswctype(c, _CONTROL) }
}

// HWND_BROADCAST is NOT here: `HWND` is `*mut HWND__`, a nominal opaque struct that bindgen
// emits into each island separately, so a shared definition cannot unify with a consumer's.
// It stays a one-liner in each prelude. (See "The boundary" above.)

/// `winuser.h` dialog-window extra-bytes offsets. These are `sizeof` expressions, so bindgen
/// cannot fold them and **they must stay computed** — `sizeof(LRESULT)` and `sizeof(DLGPROC)` are
/// both the pointer width, so `DWLP_USER` is 8 on i386 and 16 on amd64/arm64. A baked literal is
/// correct on exactly one of our three targets.
pub const DWLP_MSGRESULT: i32 = 0;
/// See [`DWLP_MSGRESULT`]. `DWLP_MSGRESULT + sizeof(LRESULT)`.
pub const DWLP_DLGPROC: i32 = DWLP_MSGRESULT + core::mem::size_of::<isize>() as i32;
/// See [`DWLP_MSGRESULT`]. `DWLP_DLGPROC + sizeof(DLGPROC)`.
pub const DWLP_USER: i32 = DWLP_DLGPROC + core::mem::size_of::<*mut c_void>() as i32;

#[cfg(test)]
mod tests {
    //! Known-answer tests. Every expected value is computed from the C macro in the header cited
    //! on the item, by hand, not by running the Rust — a test that re-derives the answer the same
    //! way the implementation does proves nothing.

    #[test]
    fn function_name_is_the_enclosing_fn_even_inside_a_closure() {
        fn DrvGetDefaultCommConfigW(b: &mut [u8; 128]) -> &core::ffi::CStr {
            let p = crate::__FUNCTION__!(b);
            unsafe { core::ffi::CStr::from_ptr(p) }
        }
        let mut b = [0u8; 128];
        assert_eq!(DrvGetDefaultCommConfigW(&mut b).to_bytes(), b"DrvGetDefaultCommConfigW");
        let mut c = [0u8; 128];
        let in_closure = |c: &mut [u8; 128]| {
            let p = crate::__FUNCTION__!(c);
            unsafe { core::ffi::CStr::from_ptr(p) }.to_bytes().len()
        };
        let want = b"function_name_is_the_enclosing_fn_even_inside_a_closure";
        assert_eq!(in_closure(&mut c), want.len());
        assert_eq!(&c[..want.len()], want);
        // Truncated to the buffer, still NUL-terminated.
        let mut small = [0u8; 128];
        let long = concat!("a::", "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx", "::__here");
        let p = crate::dprint::function_name(long, &mut small);
        assert_eq!(unsafe { core::ffi::CStr::from_ptr(p) }.to_bytes().len(), 127);
    }

    use crate::{DWLP_DLGPROC, DWLP_MSGRESULT, DWLP_USER, INVALID_HANDLE_VALUE, UNICODE_NULL};

    #[allow(non_camel_case_types, non_snake_case)]
    #[derive(Debug, PartialEq)]
    struct _UNICODE_STRING {
        Length: u16,
        MaximumLength: u16,
        Buffer: *mut u16,
    }

    #[test]
    fn rtl_constant_string_excludes_the_nul_from_length_only() {
        // L"ab" is 3 WCHARs: sizeof = 6, Length = 6 - 2 = 4.
        static W: [u16; 3] = [b'a' as u16, b'b' as u16, 0];
        let a = RTL_CONSTANT_STRING!(W);
        assert_eq!((a.Length, a.MaximumLength), (4, 6));
        assert_eq!(a.Buffer as *const u16, W.as_ptr());
        // The pointer form the translations pass (`X.as_ptr()`) measures the same.
        let p = RTL_CONSTANT_STRING!(W.as_ptr());
        assert_eq!((p.Length, p.MaximumLength), (4, 6));
    }

    #[test]
    fn rtl_constant_string_of_a_literal_is_counted_and_terminated() {
        const IN_A_CONST: _UNICODE_STRING = RTL_CONSTANT_STRING!("\\Registry\\Machine");
        for (built, text) in [
            (IN_A_CONST, "\\Registry\\Machine"),
            (RTL_CONSTANT_STRING!("Root"), "Root"),
            (RTL_CONSTANT_STRING!("\u{e9}\u{20ac}\u{1f600}"), "\u{e9}\u{20ac}\u{1f600}"),
            (RTL_CONSTANT_STRING!(""), ""),
        ] {
            let units = text.encode_utf16().count();
            assert_eq!((built.Length as usize, built.MaximumLength as usize), (2 * units, 2 * units + 2));
            // SAFETY: Buffer points at a constant of MaximumLength bytes.
            let stored = unsafe { core::slice::from_raw_parts(built.Buffer, units + 1) };
            assert!(stored.iter().copied().eq(text.encode_utf16().chain([0])), "{text}");
        }
    }

    #[test]
    fn assert_type_checks_but_never_evaluates() {
        let mut hits = 0;
        let mut bump = || {
            hits += 1;
            0
        };
        ASSERT!(bump() == 1);
        ASSERT!(0);
        assert_eq!(hits, 0);
        C_ASSERT!(core::mem::size_of::<u16>() == 2);
    }

    #[test]
    fn page_round_up_and_ulong_to_ptr() {
        const PAGE_SIZE: u32 = 0x1000;
        assert_eq!(PAGE_ROUND_UP!(0u32), 0);
        assert_eq!(PAGE_ROUND_UP!(1u32), 0x1000);
        assert_eq!(PAGE_ROUND_UP!(0x1000u32), 0x1000);
        assert_eq!(PAGE_ROUND_UP!(0x1001u32), 0x2000);
        // Zero-extended: ULONG 0xFFFFFFFF is never a sign-extended -1 pointer.
        assert_eq!(UlongToPtr!(0xFFFF_FFFFu32) as usize, 0xFFFF_FFFFusize);
    }

    #[test]
    fn ddk_pointer_alignment_and_field_macros() {
        let p = 0x1_2345_6789usize as *const core::ffi::c_void;
        assert_eq!(PtrToUlong!(p), 0x2345_6789);
        // ALIGN_UP(5, ULONG) = 8; ALIGN_UP(8, ULONG) = 8; the size_of spelling is the same.
        assert_eq!(ALIGN_UP!(5u32, u32), 8);
        assert_eq!(ALIGN_UP!(8u32, u32), 8);
        assert_eq!(ALIGN_UP!(37usize, core::mem::size_of::<u32>() as u32), 40);
        #[repr(C)]
        struct S {
            a: u32,
            b: u16,
        }
        let s = S { a: 0, b: 0 };
        let ps: *const S = &s;
        let x = 0;
        DBG_UNREFERENCED_LOCAL_VARIABLE!(x);
        // `b` ends at byte 6: a 6-byte buffer contains it, a 5-byte one does not.
        unsafe {
            assert_eq!(RTL_CONTAINS_FIELD!(ps, 6u32, b), 1);
            assert_eq!(RTL_CONTAINS_FIELD!(ps, 5u32, b), 0);
            assert_eq!(RTL_CONTAINS_FIELD!(ps, 4u32, a,), 1);
        }
        let _ = (s.a, s.b);
    }

    #[test]
    fn storage_request_macros_match_srb_h_and_ata_h() {
        // SRB_STATUS_ERROR (0x04) | AUTOSENSE_VALID (0x80) | QUEUE_FROZEN (0x40) -> 0x04.
        let st: i32 = SRB_STATUS!(0xC4u8);
        assert_eq!(st, 0x04);
        match SRB_STATUS!(0x41u8) {
            0x01 => {}
            _ => panic!("SRB_STATUS must strip QUEUE_FROZEN"),
        }
        // UDMA mode 5: 0x40 | 5 = 0x45.
        assert_eq!(IDE_SET_UDMA_MODE!(5u32), 0x45u8);
        assert_eq!(IDE_SET_MWDMA_MODE!(2u32), 0x22u8);
        assert_eq!(IDE_SET_SWDMA_MODE!(1u32), 0x11u8);
        assert_eq!(IDE_SET_ADVANCE_PIO_MODE!(4u32), 0x0Cu8);
        assert_eq!(IDE_SET_DEFAULT_PIO_MODE!(9u32), 1u8);
    }

    #[test]
    fn word_and_byte_extraction_selects_the_documented_bits() {
        assert_eq!(LOWORD!(0x1234_5678_u32), 0x5678);
        assert_eq!(HIWORD!(0x1234_5678_u32), 0x1234);
        assert_eq!(LOBYTE!(0x1234_u32), 0x34);
        assert_eq!(HIBYTE!(0x1234_u32), 0x12);
        // The mask, not the width, is what makes the result: a 64-bit input keeps bits 0..15
        // and 16..31 exactly as a 32-bit one does.
        assert_eq!(LOWORD!(0xdead_beef_1234_5678_u64), 0x5678);
        assert_eq!(HIWORD!(0xdead_beef_1234_5678_u64), 0x1234);
    }

    #[test]
    fn make_word_and_long_pack_low_then_high() {
        assert_eq!(MAKEWORD!(0x34_u32, 0x12_u32), 0x1234_u16);
        assert_eq!(MAKELONG!(0x5678_u32, 0x1234_u32), 0x1234_5678_u32 as i32);
        // Both arguments are masked before packing, so an over-wide low cannot reach the high half.
        assert_eq!(
            MAKELONG!(0xdead_5678_u32, 0x1234_u32),
            0x1234_5678_u32 as i32
        );
        assert_eq!(MAKEWORD!(0xff34_u32, 0xff12_u32), 0x1234_u16);
    }

    #[test]
    fn make_long_is_signed_because_the_c_macro_casts_to_long() {
        // 0x8000_0000 as LONG is negative. Three in-tree copies returned DWORD and would have
        // given 2147483648 here; the header says LONG.
        let v = MAKELONG!(0x0000_u32, 0x8000_u32);
        assert_eq!(v, i32::MIN);
        assert!(v < 0);
    }

    #[test]
    fn language_identifiers_pack_sublang_into_the_high_six_bits() {
        // LANG_ENGLISH = 0x09, SUBLANG_ENGLISH_US = 0x01 -> 0x0409, the canonical en-US LANGID.
        assert_eq!(MAKELANGID!(0x09_u16, 0x01_u16), 0x0409);
        assert_eq!(PRIMARYLANGID!(0x0409_u16), 0x09);
        assert_eq!(SUBLANGID!(0x0409_u16), 0x01);
        // MAKELCID(0x0409, SORT_DEFAULT=0) is 0x0000_0409.
        assert_eq!(MAKELCID!(0x0409_u16, 0x0_u16), 0x0000_0409_u32);
        assert_eq!(LANGIDFROMLCID!(0x0004_0409_u32), 0x0409);
        assert_eq!(SORTIDFROMLCID!(0x0004_0409_u32), 0x4);
    }

    #[test]
    fn make_int_resource_keeps_only_the_low_word() {
        assert_eq!(MAKEINTRESOURCEW!(102_u32) as usize, 102);
        assert_eq!(MAKEINTRESOURCEA!(102_u32) as usize, 102);
        // A pointer this small is never dereferenced: the WORD *is* the resource id, and
        // FindResourceW tells them apart by IS_INTRESOURCE (the high bits being zero).
        assert_eq!(MAKEINTRESOURCEW!(0x1234_5678_u32) as usize, 0x5678);
    }

    #[test]
    fn mouse_coordinates_are_signed() {
        assert_eq!(GET_X_LPARAM!(0x0010_0020_usize), 0x20);
        assert_eq!(GET_Y_LPARAM!(0x0010_0020_usize), 0x10);
        // A window left of the primary monitor reports a negative x. 0xFFF0 as short is -16;
        // an unsigned port would report 65520 and place the click off-screen to the right.
        assert_eq!(GET_X_LPARAM!(0x0000_fff0_usize), -16);
        assert_eq!(GET_Y_LPARAM!(0xfff0_0000_usize), -16);
    }

    #[test]
    fn rgb_masks_each_component_before_shifting_it() {
        assert_eq!(RGB!(0x12_u32, 0x34_u32, 0x56_u32), 0x0056_3412);
        assert_eq!(GetRValue!(0x0056_3412_u32), 0x12);
        assert_eq!(GetGValue!(0x0056_3412_u32), 0x34);
        assert_eq!(GetBValue!(0x0056_3412_u32), 0x56);
    }

    #[test]
    fn an_out_of_range_component_cannot_bleed_into_the_next_channel() {
        // This is the case every in-tree copy got wrong: unmasked, 0x1FF << 8 is 0x0001_FF00,
        // so green would have overwritten blue's low bit.
        assert_eq!(RGB!(0_u32, 0x1ff_u32, 0_u32), 0x0000_ff00);
        assert_eq!(GetBValue!(RGB!(0_u32, 0x1ff_u32, 0_u32)), 0);
    }

    #[test]
    fn get_g_value_truncates_to_word_first_exactly_as_the_header_does() {
        // wingdi.h casts to WORD before >> 8. Bits above 15 must not reach the result.
        assert_eq!(GetGValue!(0xffff_3400_u32), 0x34);
    }

    #[test]
    fn zero_memory_writes_the_whole_length() {
        let mut buf = [0xAAu8; 8];
        unsafe { ZeroMemory!(buf.as_mut_ptr(), 6) };
        assert_eq!(buf, [0, 0, 0, 0, 0, 0, 0xAA, 0xAA]);
    }

    #[test]
    fn countof_is_the_element_count_not_the_byte_count() {
        let wide = [0u16; 260];
        assert_eq!(_countof!(wide), 260u32);
    }

    #[test]
    fn dwlp_offsets_track_the_pointer_width_of_the_target() {
        // The whole reason these are computed. A literal 8 is right on i386 and wrong on the
        // other two targets; a literal 16 is the reverse.
        let ptr = core::mem::size_of::<usize>() as i32;
        assert_eq!(DWLP_MSGRESULT, 0);
        assert_eq!(DWLP_DLGPROC, ptr);
        assert_eq!(DWLP_USER, 2 * ptr);
        assert_eq!(
            DWLP_USER,
            if cfg!(target_pointer_width = "32") {
                8
            } else {
                16
            }
        );
    }

    #[test]
    fn wide_bytes_are_aligned_and_unchanged() {
        // Several in a row, so at least one would land odd if alignment were 1.
        let ps = [
            wide_bytes!(b"A\0\0\0"),
            wide_bytes!(b"L\0i\0b\0r\0a\0r\0y\0P\0a\0t\0h\0\0\0"),
            wide_bytes!(b"x\0\0\0"),
        ];
        for p in ps {
            assert_eq!(p as usize % 2, 0);
        }
        let s = unsafe { core::slice::from_raw_parts(ps[1], 12) };
        let want: [u16; 12] = [76, 105, 98, 114, 97, 114, 121, 80, 97, 116, 104, 0];
        assert_eq!(s, &want);
    }

    #[test]
    fn is_equal_guid_compares_all_sixteen_bytes() {
        let a: [u32; 4] = [1, 2, 3, 4];
        let mut b = a;
        assert!(IsEqualGUID!(&a, &b));
        b[3] = 5;
        assert!(!IsEqualGUID!(&a, core::ptr::addr_of!(b)));
    }

    #[test]
    fn number_of_field_is_the_array_length_and_usable_as_a_bound() {
        #[allow(dead_code)]
        struct VolInfo {
            flags: u32,
            device_name: [u16; 260],
        }
        let buf: [u16; RTL_NUMBER_OF_FIELD!(VolInfo, device_name) + 1] =
            [0; RTL_NUMBER_OF_FIELD!(VolInfo, device_name) + 1];
        assert_eq!(buf.len(), 261);
        #[rustfmt::skip]
        let wrapped = RTL_NUMBER_OF_FIELD!(
            VolInfo,
            device_name,
        );
        assert_eq!(wrapped, 260);
    }

    #[test]
    fn field_macros_match_the_layout() {
        #[allow(dead_code)]
        #[repr(C)]
        struct Opts {
            signature: [u8; 8],
            path: *const u16,
            options: *const u16,
        }
        let p = core::mem::size_of::<*const u16>();
        assert_eq!(FIELD_OFFSET!(Opts, path), 8);
        assert_eq!(FIELD_OFFSET!(Opts, options), (8 + p) as i32);
        assert_eq!(RTL_FIELD_SIZE!(Opts, signature), 8);
        assert_eq!(RTL_SIZEOF_THROUGH_FIELD!(Opts, path), 8 + p);
        // A field PATH, as C's `field` may be (the anon-union rule writes `__bindgen_anon_1.Mbr`)
        #[allow(dead_code)]
        struct Outer {
            tag: u32,
            inner: Opts,
        }
        assert_eq!(RTL_FIELD_SIZE!(Outer, inner.signature), 8);
        assert_eq!(
            RTL_SIZEOF_THROUGH_FIELD!(Outer, inner.signature),
            core::mem::offset_of!(Outer, inner) + 8
        );
        assert_eq!(
            FIELD_OFFSET!(Outer, inner.path),
            (core::mem::offset_of!(Outer, inner) + 8) as i32
        );
        let unused = 3;
        UNREFERENCED_PARAMETER!(unused);
    }

    #[test]
    fn field_offset_takes_an_index_where_c_does() {
        #[repr(C)]
        #[allow(dead_code)]
        struct Desc {
            kind: u8,
            data: [u32; 3],
        }
        #[repr(C)]
        #[allow(dead_code)]
        struct List {
            count: u32,
            list: [Desc; 1],
        }
        let d = core::mem::size_of::<Desc>();
        let base = core::mem::offset_of!(List, list);
        // A trailing index past the declared length: DEVICE_RELATIONS' Objects[Count].
        assert_eq!(FIELD_OFFSET!(List, list[3]), (base + 3 * d) as i32);
        let table = [0u16; 7];
        assert_eq!(RTL_NUMBER_OF!(table), 7u32);
        // An index inside the path: CM_RESOURCE_LIST's List[0].PartialResourceList....
        assert_eq!(
            FIELD_OFFSET!(List, list[0].data),
            (base + core::mem::offset_of!(Desc, data)) as i32
        );
    }

    #[test]
    fn copy_move_fill_follow_the_ntdef_argument_order() {
        let src = [1u8, 2, 3, 4];
        let mut dst = [0u8; 4];
        unsafe {
            RtlCopyMemory!(dst.as_mut_ptr(), src.as_ptr(), 3);
        }
        assert_eq!(dst, [1, 2, 3, 0]);
        unsafe {
            RtlMoveMemory!(dst.as_mut_ptr().add(1), dst.as_ptr(), 3);
            RtlFillMemory!(dst.as_mut_ptr(), 1, 0xAA);
        }
        assert_eq!(dst, [0xAA, 1, 2, 3]);
    }

    #[test]
    fn partition_type_predicates_match_ntdddisk() {
        assert!(
            IsContainerPartition!(0x05u8)
                && IsContainerPartition!(0x0F)
                && !IsContainerPartition!(0x07)
        );
        assert!(IsFTPartition!(0x86u8) && IsFTPartition!(0xC7u8) && !IsFTPartition!(0x81u8));
        for t in [
            0x01u8, 0x04, 0x06, 0x07, 0x0B, 0x0C, 0x0E, 0x83, 0x43, 0x96, 0xA5, 0xA6, 0xA9, 0x86,
        ] {
            assert!(IsRecognizedPartition!(t), "{t:#x}");
        }
        for t in [0x00u8, 0x05, 0x0F, 0x81, 0x84, 0xEE] {
            assert!(!IsRecognizedPartition!(t), "{t:#x}");
        }
    }

    #[test]
    fn initialize_object_attributes_fills_every_field() {
        #[allow(non_snake_case)]
        struct Oa {
            Length: u32,
            RootDirectory: *mut u8,
            ObjectName: *mut u8,
            Attributes: u32,
            SecurityDescriptor: *mut u8,
            SecurityQualityOfService: *mut u8,
        }
        let mut root = 0u8;
        let mut o = Oa {
            Length: 7,
            RootDirectory: core::ptr::null_mut(),
            ObjectName: core::ptr::null_mut(),
            Attributes: 0,
            SecurityDescriptor: core::ptr::null_mut(),
            SecurityQualityOfService: 1 as *mut u8,
        };
        unsafe {
            InitializeObjectAttributes!(
                &mut o as *mut Oa,
                core::ptr::null_mut(),
                0x40,
                &mut root,
                core::ptr::null_mut()
            );
        }
        assert_eq!(o.Length as usize, core::mem::size_of::<Oa>());
        assert_eq!(o.Attributes, 0x40);
        assert_eq!(o.RootDirectory, &mut root as *mut u8);
        assert!(o.SecurityQualityOfService.is_null());

        // The macro is also the first initialization of a stack object.
        let mut fresh = core::mem::MaybeUninit::<Oa>::uninit();
        let initialized = unsafe {
            InitializeObjectAttributes!(
                fresh.as_mut_ptr(),
                core::ptr::null_mut(),
                0x80,
                &mut root,
                core::ptr::null_mut()
            );
            fresh.assume_init()
        };
        assert_eq!(initialized.Length as usize, core::mem::size_of::<Oa>());
        assert_eq!(initialized.Attributes, 0x80);
        assert_eq!(initialized.RootDirectory, &mut root as *mut u8);
        assert!(initialized.ObjectName.is_null());
        assert!(initialized.SecurityDescriptor.is_null());
        assert!(initialized.SecurityQualityOfService.is_null());
    }

    #[test]
    fn the_folded_constants_are_the_values_their_headers_cast() {
        assert_eq!(UNICODE_NULL, 0u16);
        assert_eq!(INVALID_HANDLE_VALUE as isize, -1);
    }
}

/// `InterlockedExchangeAdd`: adds `value` atomically and returns the PRIOR value
/// (rtworkq's `if (InterlockedExchangeAdd(&startup_count, -1) == 1)`). Same atomic as
/// [`InterlockedIncrement`].
#[inline(always)]
pub unsafe fn InterlockedExchangeAdd(addend: *mut i32, value: i32) -> i32 {
    (*(addend as *const core::sync::atomic::AtomicI32))
        .fetch_add(value, core::sync::atomic::Ordering::SeqCst)
}

/// `winnt.h` `InterlockedIncrement` / `InterlockedDecrement` — intrinsics under MSVC and
/// `static __inline` here, so no object file defines them. Rust's atomics are the portable
/// spelling of the same LOCK-prefixed read-modify-write, returning the NEW value as Win32 does.
/// `LONG` is `i32` on all three targets, which is what lets this be shared.
#[inline(always)]
pub unsafe fn InterlockedIncrement(addend: *mut i32) -> i32 {
    (*(addend as *const core::sync::atomic::AtomicI32))
        .fetch_add(1, core::sync::atomic::Ordering::SeqCst)
        + 1
}

/// See [`InterlockedIncrement`].
#[inline(always)]
pub unsafe fn InterlockedDecrement(addend: *mut i32) -> i32 {
    (*(addend as *const core::sync::atomic::AtomicI32))
        .fetch_sub(1, core::sync::atomic::Ordering::SeqCst)
        - 1
}

/// `winnt.h` `InterlockedIncrement64` / `InterlockedDecrement64` over a `LONGLONG` (`i64` on
/// all three targets; `lock cmpxchg8b` on i386). The NEW value, wrapping as the hardware does.
/// rapps' `CAppInfoDisplay::ContentID` counter carried a private copy before this one.
#[inline(always)]
pub unsafe fn InterlockedIncrement64(addend: *mut i64) -> i64 {
    (*(addend as *const core::sync::atomic::AtomicI64))
        .fetch_add(1, core::sync::atomic::Ordering::SeqCst)
        .wrapping_add(1)
}

/// See [`InterlockedIncrement64`].
#[inline(always)]
pub unsafe fn InterlockedDecrement64(addend: *mut i64) -> i64 {
    (*(addend as *const core::sync::atomic::AtomicI64))
        .fetch_sub(1, core::sync::atomic::Ordering::SeqCst)
        .wrapping_sub(1)
}

// ================= wine/debug.h: WINE_TRACE / WINE_ERR / ..._ON(ch) =================
// `__WINE_DPRINTF`: a flag test on the channel, then `ros_dbg_log`. MACROS (never out-of-line
// fns, field manual §9.65), expanded in the CONSUMER, so `__wine_dbch___default`,
// `__wine_debug_channel` and `ros_dbg_log` are the consumer's own (port resolve writes the
// channel storage; the extern comes from tree consensus). extrac32 spelled these and found
// them defined nowhere. Class values are wine/debug.h's enum: FIXME 0, ERR 1, WARN 2, TRACE 3.
/// True when a debug-macro format literal is a RUST format (`{}`, `{:p}`, `{:08x}`) and not
/// the C printf one `ros_dbg_log` actually reads. The model writes these when it reaches for
/// `format!` instead of the C's string; they compile, and the trace prints the braces
/// literally while every argument goes unread (ieframe's `bind_to_object` logged
/// `BindToObject failed: {:08x}` where the C said `%08lx`). `{%ld %ld}` stays C.
#[doc(hidden)]
pub const fn __fmt_is_rust_style(fmt: &str) -> bool {
    let b = fmt.as_bytes();
    let mut i = 0;
    while i + 1 < b.len() {
        if b[i] == b'{' && (b[i + 1] == b'}' || b[i + 1] == b':') {
            return true;
        }
        i += 1;
    }
    false
}
const _: () = {
    ::core::assert!(__fmt_is_rust_style("{:p}, {}.\n") && __fmt_is_rust_style("({})"));
    ::core::assert!(!__fmt_is_rust_style("(%p)->(%s)\n") && !__fmt_is_rust_style("{%ld %ld}"));
};
#[doc(hidden)]
// C's default argument promotions, for the printf behind __wine_dprintf: a `float` goes to a
// variadic as `double`, and anything narrower than `int` as `int`. Rust refuses those types at
// a variadic call (E0617), so a restored `TRACE!("scale %.8e", f)` with `f: f32` did not
// compile. Autoref specialization: `(&__VaArg(x)).__va()` finds `__VaPromote` (implemented on
// `__VaArg<narrow>` itself) before `__VaPass` (on `&__VaArg<T>`, one autoref further), so a
// narrow type is promoted and every other argument passes through unchanged.
#[doc(hidden)]
pub struct __VaArg<T>(pub T);
// The call itself, one argument at a time: a LITERAL goes through untouched -- an unsuffixed
// `0` is an `{integer}` the method call below cannot resolve (E0282, mf's
// `WARN!("%p/%u", node, 0)`), and C passes it as `int` (or `double`) anyway, which is
// exactly Rust's fallback. Every other argument is promoted.
#[doc(hidden)]
#[macro_export]
macro_rules! __va_call {
    ($f:path; [$($done:expr),*];) => { $f($($done),*) };
    ($f:path; [$($done:expr),*]; $l:literal $(, $($rest:tt)*)?) => {
        $crate::__va_call!($f; [$($done,)* $l]; $($($rest)*)?)
    };
    ($f:path; [$($done:expr),*]; $e:expr $(, $($rest:tt)*)?) => {
        $crate::__va_call!($f; [$($done,)* (&$crate::__VaArg($e)).__va()]; $($($rest)*)?)
    };
}
#[doc(hidden)]
pub trait __VaPromote {
    type Out;
    // The "C" ABI: i386 user crates build without SSE, and a Rust-ABI fn returning f64
    // needs it (strmbase); the C ABI returns a double in x87 st(0).
    extern "C" fn __va(&self) -> Self::Out;
}
macro_rules! __va_promote {
    ($($t:ty => $o:ty),*) => {$(
        impl __VaPromote for __VaArg<$t> {
            type Out = $o;
            #[inline(always)]
            extern "C" fn __va(&self) -> $o { self.0 as $o }
        }
    )*};
}
__va_promote!(f32 => f64, i8 => core::ffi::c_int, u8 => core::ffi::c_int,
    i16 => core::ffi::c_int, u16 => core::ffi::c_int, bool => core::ffi::c_int);
#[doc(hidden)]
pub trait __VaPass<T> {
    extern "C" fn __va(&self) -> T;
}
impl<T: Copy> __VaPass<T> for &__VaArg<T> {
    #[inline(always)]
    extern "C" fn __va(&self) -> T { self.0 }
}
#[cfg(test)]
mod va_promote_tests {
    use super::{__VaArg, __VaPass as _, __VaPromote as _};
    #[test]
    fn promotes_like_c() {
        let f: f64 = (&__VaArg(1.5f32)).__va();
        let b: core::ffi::c_int = (&__VaArg(200u8)).__va();
        let s: core::ffi::c_int = (&__VaArg(-3i16)).__va();
        let t: core::ffi::c_int = (&__VaArg(true)).__va();
        let u: u32 = (&__VaArg(7u32)).__va();
        let p: *const u8 = (&__VaArg(core::ptr::null::<u8>())).__va();
        assert_eq!((f, b, s, t, u, p.is_null()), (1.5, 200, -3, 1, 7, true));
    }
    // What the call receives: a variadic fn cannot be DEFINED on stable, and the muncher only
    // builds the argument list, so a fixed-arity callee shows the same types.
    fn sum(n: core::ffi::c_int, a: f64, b: f64, c: core::ffi::c_int) -> f64 {
        n as f64 + a + b + c as f64
    }
    #[test]
    fn literals_pass_through_and_floats_promote() {
        let x = 2.5f32;
        // `1.0` is a literal (f64 fallback), `x` an f32 promoted to f64.
        let t = crate::__va_call!(sum; [2]; 1.0, x, 0);
        assert_eq!(t, 5.5);
    }
}
#[macro_export]
macro_rules! __wine_dprintf {
    // A translation keeps C's format as a Rust string literal (`WARN!("x %lu\n", e)`); the
    // callee is C printf, so it gets the NUL-terminated bytes.
    ($cls:expr, $dbch:expr, $fmt:literal $(, $a:expr)* $(,)?) => {{
        // A `const _` ITEM, not an inline `const {}` block: `cargo check` never evaluates an
        // inline const in a non-generic fn (only codegen does), so the block form passed every
        // check and failed at the cell link (qmgr.rs:122 in batch 363; evr on arm64).
        // `::core::assert!`: some crate preludes shadow `assert!` with a one-argument C ASSERT.
        const _: () = ::core::assert!(
            !$crate::__fmt_is_rust_style($fmt),
            "a Wine debug macro takes a C printf format (%p, %lu), not Rust's brace placeholders"
        );
        $crate::__wine_dprintf!($cls, $dbch,
            concat!($fmt, "\0").as_ptr() as *const core::ffi::c_char $(, $a)*)
    }};
    ($cls:expr, $dbch:expr, $fmt:expr $(, $a:expr)* $(,)?) => {{
        let __dbch: *mut __wine_debug_channel = $dbch;
        if (*__dbch).flags as core::ffi::c_int & (1 << $cls) != 0 {
            #[allow(unused_imports)]
            use $crate::{__VaPromote as _, __VaPass as _};
            $crate::__va_call!(ros_dbg_log; [$cls as _, __dbch,
                concat!(file!(), "\0").as_ptr() as *const core::ffi::c_char,
                b"\0".as_ptr() as *const core::ffi::c_char, line!() as core::ffi::c_int, $fmt];
                $($a),*);
        }
    }};
}
#[macro_export]
macro_rules! WINE_FIXME { ($($a:tt)*) => { $crate::__wine_dprintf!(0, __wine_dbch___default, $($a)*) }; }
#[macro_export]
macro_rules! WINE_ERR { ($($a:tt)*) => { $crate::__wine_dprintf!(1, __wine_dbch___default, $($a)*) }; }
#[macro_export]
macro_rules! WINE_WARN { ($($a:tt)*) => { $crate::__wine_dprintf!(2, __wine_dbch___default, $($a)*) }; }
#[macro_export]
macro_rules! WINE_TRACE { ($($a:tt)*) => { $crate::__wine_dprintf!(3, __wine_dbch___default, $($a)*) }; }
// wine/debug.h's NAMED-channel forms, `ERR_(winediag)("..")`: the channel is token-pasted
// to `__wine_dbch_winediag`, which no macro_rules! can do, so these take that static by name
// (`port integrate` rewrites `ERR_!(winediag, ..)` to `WINE_ERR_!(__wine_dbch_winediag, ..)`;
// `port resolve` then writes the channel's storage, as for the default one).
#[macro_export]
macro_rules! WINE_ERR_ { ($ch:ident, $($a:tt)*) => { $crate::__wine_dprintf!(1, &raw mut $ch, $($a)*) }; }
#[macro_export]
macro_rules! WINE_WARN_ { ($ch:ident, $($a:tt)*) => { $crate::__wine_dprintf!(2, &raw mut $ch, $($a)*) }; }
#[macro_export]
macro_rules! WINE_FIXME_ { ($ch:ident, $($a:tt)*) => { $crate::__wine_dprintf!(0, &raw mut $ch, $($a)*) }; }
#[macro_export]
macro_rules! WINE_TRACE_ { ($ch:ident, $($a:tt)*) => { $crate::__wine_dprintf!(3, &raw mut $ch, $($a)*) }; }

// `__WINE_IS_DEBUG_ON(dbcl, &__wine_dbch_##ch)`, as an `int` like the C. The argument is the
// channel STATIC (`TRACE_ON!(__wine_dbch_extrac32)`): macro_rules cannot paste `##ch`, so
// `port integrate` rewrites the C spelling `TRACE_ON(extrac32)` to that.
#[doc(hidden)]
#[macro_export]
macro_rules! __wine_is_debug_on {
    ($cls:expr, $dbch:ident) => {
        ((((*core::ptr::addr_of_mut!($dbch)).flags as core::ffi::c_int & (1 << $cls)) != 0
            && (__wine_dbg_get_channel_flags(core::ptr::addr_of_mut!($dbch)) as core::ffi::c_int
                & (1 << $cls))
                != 0) as core::ffi::c_int)
    };
}
#[macro_export]
macro_rules! FIXME_ON { ($dbch:ident) => { $crate::__wine_is_debug_on!(0, $dbch) }; }
#[macro_export]
macro_rules! ERR_ON { ($dbch:ident) => { $crate::__wine_is_debug_on!(1, $dbch) }; }
#[macro_export]
macro_rules! WARN_ON { ($dbch:ident) => { $crate::__wine_is_debug_on!(2, $dbch) }; }
#[macro_export]
macro_rules! TRACE_ON { ($dbch:ident) => { $crate::__wine_is_debug_on!(3, $dbch) }; }

// ================= stdlib.h: the CRT's exported data (__argc, __wargv, _environ, ...) =========
// `_CRTIMP extern int __argc;` is dllimport DATA: the import library carries only the
// `__imp_` IAT slot, holding the variable's ADDRESS (crt-startup-rust's IMP_ACMDLN pattern;
// i686-windows-gnu prepends `_` to a link_name, so the i386 spelling has one fewer). The
// accessors are named after stdlib.h's own `_M_CEE_PURE` form, `#define __argc
// (*__p___argc())`, and `port integrate` rewrites a bare `__argc` to exactly that (clipbrd
// and mplay32 found `__argc`/`__wargv` defined nowhere). msvcrt.spec exports `__p___argc`
// itself on i386 only, so these are this crate's, not imports.
mod crt_data {
    extern "C" {
        #[cfg_attr(target_arch = "x86", link_name = "_imp____argc")]
        #[cfg_attr(not(target_arch = "x86"), link_name = "__imp___argc")]
        pub static IMP_ARGC: *mut core::ffi::c_int;
        #[cfg_attr(target_arch = "x86", link_name = "_imp____argv")]
        #[cfg_attr(not(target_arch = "x86"), link_name = "__imp___argv")]
        pub static IMP_ARGV: *mut *mut *mut core::ffi::c_char;
        #[cfg_attr(target_arch = "x86", link_name = "_imp____wargv")]
        #[cfg_attr(not(target_arch = "x86"), link_name = "__imp___wargv")]
        pub static IMP_WARGV: *mut *mut *mut u16;
        #[cfg_attr(target_arch = "x86", link_name = "_imp___environ")]
        #[cfg_attr(not(target_arch = "x86"), link_name = "__imp__environ")]
        pub static IMP_ENVIRON: *mut *mut *mut core::ffi::c_char;
        #[cfg_attr(target_arch = "x86", link_name = "_imp___wenviron")]
        #[cfg_attr(not(target_arch = "x86"), link_name = "__imp__wenviron")]
        pub static IMP_WENVIRON: *mut *mut *mut u16;
        #[cfg_attr(target_arch = "x86", link_name = "_imp___pgmptr")]
        #[cfg_attr(not(target_arch = "x86"), link_name = "__imp__pgmptr")]
        pub static IMP_PGMPTR: *mut *mut core::ffi::c_char;
        #[cfg_attr(target_arch = "x86", link_name = "_imp___wpgmptr")]
        #[cfg_attr(not(target_arch = "x86"), link_name = "__imp__wpgmptr")]
        pub static IMP_WPGMPTR: *mut *mut u16;
    }
}
#[inline(always)]
pub unsafe fn __p___argc() -> *mut core::ffi::c_int {
    unsafe { crt_data::IMP_ARGC }
}
#[inline(always)]
pub unsafe fn __p___argv() -> *mut *mut *mut core::ffi::c_char {
    unsafe { crt_data::IMP_ARGV }
}
#[inline(always)]
pub unsafe fn __p___wargv() -> *mut *mut *mut u16 {
    unsafe { crt_data::IMP_WARGV }
}
#[inline(always)]
pub unsafe fn __p__environ() -> *mut *mut *mut core::ffi::c_char {
    unsafe { crt_data::IMP_ENVIRON }
}
#[inline(always)]
pub unsafe fn __p__wenviron() -> *mut *mut *mut u16 {
    unsafe { crt_data::IMP_WENVIRON }
}
#[inline(always)]
pub unsafe fn __p__pgmptr() -> *mut *mut core::ffi::c_char {
    unsafe { crt_data::IMP_PGMPTR }
}
#[inline(always)]
pub unsafe fn __p__wpgmptr() -> *mut *mut u16 {
    unsafe { crt_data::IMP_WPGMPTR }
}

// ================= winerror.h: HRESULT_FROM_WIN32 =================
// `#define __HRESULT_FROM_WIN32(x) ((HRESULT)(x) > 0 ? ((HRESULT)(((x) & 0x0000FFFF) |
// (FACILITY_WIN32 << 16) | 0x80000000)) : (HRESULT)(x))`. Lowered per crate it kept C's
// `0x80000000` -- an `unsigned int` literal in C, out of range for `i32` in Rust (sdbinst).
// The OR is done in u32 as C's usual arithmetic conversions do, then reinterpreted.
#[macro_export]
macro_rules! HRESULT_FROM_WIN32 {
    ($x:expr $(,)?) => {{
        let __x = ($x) as i32;
        if __x > 0 {
            (((__x as u32) & 0x0000_FFFF) | (7u32 << 16) | 0x8000_0000) as i32
        } else {
            __x
        }
    }};
}
#[macro_export]
macro_rules! __HRESULT_FROM_WIN32 { ($($t:tt)*) => { $crate::HRESULT_FROM_WIN32!($($t)*) }; }

#[cfg(test)]
mod no_symbols_tests {
    /// Cargo.toml's promise, "nothing here emits a symbol": every `pub fn` is `#[inline]` or
    /// generic, so it is codegened only in a crate that calls it. A plain one lands in this
    /// rlib's object, every consumer links it, and one that imports libwine (`wine_dbgstr_vt`)
    /// broke apphelp's link, which has no libwine.
    extern crate std;
    use std::{format, vec::Vec};

    #[test]
    fn every_pub_fn_is_inline_or_generic() {
        let src = include_str!("lib.rs");
        let lines: Vec<&str> = src.lines().collect();
        let mut plain = Vec::new();
        for (i, line) in lines.iter().enumerate() {
            let l = line.trim_start();
            let Some(rest) = l.strip_prefix("pub unsafe fn ").or_else(|| l.strip_prefix("pub fn "))
            else {
                continue;
            };
            if line.starts_with(' ') || rest.split('(').next().unwrap_or("").contains('<') {
                continue; // a method or nested item, or generic
            }
            let attrs = lines[..i].iter().rev().take_while(|p| p.trim_start().starts_with("#[") || p.trim_start().starts_with("///"));
            if !attrs.into_iter().any(|a| a.contains("#[inline")) {
                plain.push(format!("lib.rs:{}: {}", i + 1, l));
            }
        }
        assert!(plain.is_empty(), "not #[inline] and not generic:\n{}", plain.join("\n"));
    }
}

#[cfg(test)]
mod variant_name_tests {
    //! wine/debug.h's tables, indexed by VARTYPE (wtypes.h). Only the tables: the formatting
    //! goes through libwine's `wine_dbg_sprintf`, which a host test cannot link.
    use super::*;

    #[test]
    fn variant_types_are_indexed_by_vartype() {
        let name = |vt: u16| VARIANT_TYPES[vt as usize].to_str().unwrap();
        assert_eq!(name(VT_EMPTY), "VT_EMPTY");
        assert_eq!(name(VT_UNKNOWN), "VT_UNKNOWN");
        assert_eq!(name(15), "15");
        assert_eq!(name(VT_VOID), "VT_VOID");
        assert_eq!(name(VT_RECORD), "VT_RECORD");
        assert_eq!(name(64), "VT_FILETIME");
        assert_eq!(name(73), "VT_VERSIONED_STREAM");
    }

    #[test]
    fn variant_flags_are_indexed_by_the_top_nibble() {
        let flags = |vt: u16| VARIANT_FLAGS[(vt >> 12) as usize].to_str().unwrap();
        assert_eq!(flags(VT_VECTOR), "|VT_VECTOR");
        assert_eq!(flags(VT_ARRAY | VT_BYREF), "|VT_ARRAY|VT_BYREF");
        assert_eq!(flags(0x8000), "|VT_RESERVED");
    }
}

#[cfg(test)]
mod hresult_tests {
    #[test]
    fn hresult_from_win32_matches_winerror_h() {
        assert_eq!(HRESULT_FROM_WIN32!(0u32), 0);
        assert_eq!(HRESULT_FROM_WIN32!(5u32), 0x8007_0005u32 as i32); // ERROR_ACCESS_DENIED
        assert_eq!(HRESULT_FROM_WIN32!(122), 0x8007_007Au32 as i32); // ERROR_INSUFFICIENT_BUFFER
        assert_eq!(HRESULT_FROM_WIN32!(0x8007_0002u32), 0x8007_0002u32 as i32); // already an HRESULT
    }
}

/// `InterlockedExchange`: returns the OLD value. An intrinsic on amd64/arm64 with no symbol to
/// import; gdi32_vista's resolve copied a kernel shim's `_InterlockedExchange` extern instead,
/// which no user-mode DLL can link.
#[inline(always)]
pub unsafe fn InterlockedExchange(target: *mut i32, value: i32) -> i32 {
    (*(target as *const core::sync::atomic::AtomicI32))
        .swap(value, core::sync::atomic::Ordering::SeqCst)
}

/// `InterlockedExchangePointer(Target, Value)`: swaps a pointer-sized slot, returning the OLD
/// pointer. An intrinsic on every target (no export to import). advapi32, mfplat and eventvwr
/// had each hand-ported it; setupapi's stringtable was the fourth.
#[inline(always)]
pub unsafe fn InterlockedExchangePointer(
    target: *mut *mut core::ffi::c_void,
    value: *mut core::ffi::c_void,
) -> *mut core::ffi::c_void {
    (*(target as *const core::sync::atomic::AtomicPtr<core::ffi::c_void>))
        .swap(value, core::sync::atomic::Ordering::SeqCst)
}

/// `InterlockedCompareExchangePointer(Destination, Exchange, Comperand)`: stores `exchange`
/// only when the slot holds `comperand`, and returns the value it held either way.
#[inline(always)]
pub unsafe fn InterlockedCompareExchangePointer(
    destination: *mut *mut core::ffi::c_void,
    exchange: *mut core::ffi::c_void,
    comperand: *mut core::ffi::c_void,
) -> *mut core::ffi::c_void {
    match (*(destination as *const core::sync::atomic::AtomicPtr<core::ffi::c_void>)).compare_exchange(
        comperand,
        exchange,
        core::sync::atomic::Ordering::SeqCst,
        core::sync::atomic::Ordering::SeqCst,
    ) {
        Ok(old) | Err(old) => old,
    }
}

/// `InterlockedCompareExchange(Destination, Exchange, Comperand)`: stores `exchange` only when
/// the current value equals `comperand`, and returns the value it found either way.
#[inline(always)]
pub unsafe fn InterlockedCompareExchange(destination: *mut i32, exchange: i32, comperand: i32) -> i32 {
    match (*(destination as *const core::sync::atomic::AtomicI32)).compare_exchange(
        comperand,
        exchange,
        core::sync::atomic::Ordering::SeqCst,
        core::sync::atomic::Ordering::SeqCst,
    ) {
        Ok(v) | Err(v) => v,
    }
}

// ================= intrin.h / math.h header inlines ===========================================
// kmixer and wdmaud.drv's sample-format conversions call these; no import library exports them.

/// intrin.h `unsigned short _byteswap_ushort(unsigned short)`.
#[inline(always)]
pub const fn _byteswap_ushort(value: u16) -> u16 {
    value.swap_bytes()
}

/// intrin.h `unsigned long _byteswap_ulong(unsigned long)` (`unsigned long` is 32-bit on Windows).
#[inline(always)]
pub const fn _byteswap_ulong(value: u32) -> u32 {
    value.swap_bytes()
}

/// intrin.h `unsigned __int64 _byteswap_uint64(unsigned __int64)`.
#[inline(always)]
pub const fn _byteswap_uint64(value: u64) -> u64 {
    value.swap_bytes()
}

/// math.h's `__CRT_INLINE long lrintf(float x)`, as the header writes it — round half away
/// from zero, NOT C99's current-rounding-mode lrintf: `(long)((x < 0) ? (x - 0.5f) : (x + 0.5))`.
/// The positive arm adds a `double` 0.5, so it is evaluated in double; the negative arm in float.
#[inline(always)]
pub fn lrintf(x: f32) -> i32 {
    if x < 0.0 {
        (x - 0.5f32) as i32
    } else {
        (x as f64 + 0.5) as i32
    }
}

// C's integer promotion + usual arithmetic conversions for lowered macro bodies (c_arith.rs).
pub mod c_arith;
// The lowered bodies name `::win32macros_rust::c_arith`; this crate's own tests expand them.
#[cfg(test)]
extern crate self as win32macros_rust;

// math.h's float/C99 inlines (sqrtf, roundf, fmin...): crt_math.rs says why they are not imports.
mod crt_math;
pub use crt_math::*;

#[cfg(test)]
mod header_inline_tests {
    use super::*;

    #[test]
    fn byteswaps_and_lrintf_match_the_headers() {
        assert_eq!(_byteswap_ushort(0x1234), 0x3412);
        assert_eq!(_byteswap_ulong(0x1234_5678), 0x7856_3412);
        assert_eq!(lrintf(2.5), 3);
        assert_eq!(lrintf(-2.5), -3);
        assert_eq!(lrintf(1.4), 1);
        assert_eq!(lrintf(-1.4), -1);
    }
}
