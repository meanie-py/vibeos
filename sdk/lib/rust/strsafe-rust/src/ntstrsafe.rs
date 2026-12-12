//! `sdk/include/ddk/ntstrsafe.h`, the NTSTATUS twin of strsafe.h, ported once.
//!
//! Every function here is `NTSTRSAFEAPI` (`static __inline NTSTATUS NTAPI`), so, exactly like
//! strsafe.h, no object file defines any of them: a translated module calling
//! `RtlStringCchCopyW` either links this or names a symbol nothing exports. Tree consensus had
//! already copied `extern` declarations of five of them into setuplib's prelude — they compile,
//! and fail at link.
//!
//! Transcribed from the header, NOT aliased onto the HRESULT family next door: the two differ
//! in more than the codes. ntstrsafe's Cch entry points NUL the destination when `cchDest`
//! exceeds the maximum, and its workers report `STATUS_BUFFER_OVERFLOW` (an NTSTATUS warning,
//! `NT_SUCCESS` false) where strsafe reports an HRESULT failure. Line numbers are ntstrsafe.h's.
//!
//! The printf entry points are variadic, which stable Rust can declare but not define, so they
//! are macros over msvcrt's `_snwprintf` (declared in the crate root) — the same shape as
//! [`StringCchPrintfW!`](crate::StringCchPrintfW).

use crate::WCHAR;
use core::ffi::c_char;

pub type NTSTATUS = i32;

/// ntstrsafe.h:23.
pub const NTSTRSAFE_MAX_CCH: usize = 2147483647;
/// ntstatus.h: `((NTSTATUS)0x80000005)` and `((NTSTATUS)0xC000000D)`.
pub const STATUS_BUFFER_OVERFLOW: NTSTATUS = 0x8000_0005u32 as i32;
pub const STATUS_INVALID_PARAMETER: NTSTATUS = 0xC000_000Du32 as i32;
pub const STATUS_SUCCESS: NTSTATUS = 0;
/// ntstatus.h: `((NTSTATUS)0xC0000095)`, ntintsafe's `INTSAFE_E_ARITHMETIC_OVERFLOW`.
pub const STATUS_INTEGER_OVERFLOW: NTSTATUS = 0xC000_0095u32 as i32;

/// :3170 `RtlStringLengthWorkerW`.
pub unsafe fn RtlStringLengthWorkerW(
    mut psz: *const WCHAR,
    mut cchMax: usize,
    pcchLength: *mut usize,
) -> NTSTATUS {
    let mut status = STATUS_SUCCESS;
    let cch_max_prev = cchMax;
    while cchMax != 0 && *psz != 0 {
        psz = psz.add(1);
        cchMax -= 1;
    }
    if cchMax == 0 {
        status = STATUS_INVALID_PARAMETER;
    }
    if !pcchLength.is_null() {
        *pcchLength = if status >= 0 {
            cch_max_prev - cchMax
        } else {
            0
        };
    }
    status
}

/// :1702 `RtlStringCopyWorkerW`, and :2001 `RtlStringCopyNWorkerW` with `cchToCopy` unbounded.
unsafe fn copy_worker<T: Copy + PartialEq + Default>(
    mut pszDest: *mut T,
    mut cchDest: usize,
    mut pszSrc: *const T,
    mut cchToCopy: usize,
) -> NTSTATUS {
    if cchDest == 0 {
        return STATUS_INVALID_PARAMETER;
    }
    let nul = T::default();
    let mut status = STATUS_SUCCESS;
    while cchDest != 0 && cchToCopy != 0 && *pszSrc != nul {
        *pszDest = *pszSrc;
        pszDest = pszDest.add(1);
        pszSrc = pszSrc.add(1);
        cchDest -= 1;
        cchToCopy -= 1;
    }
    if cchDest == 0 {
        pszDest = pszDest.sub(1);
        status = STATUS_BUFFER_OVERFLOW;
    }
    *pszDest = nul;
    status
}

/// :1702.
pub unsafe fn RtlStringCopyWorkerW(
    pszDest: *mut WCHAR,
    cchDest: usize,
    pszSrc: *const WCHAR,
) -> NTSTATUS {
    copy_worker(pszDest, cchDest, pszSrc, usize::MAX)
}

/// :2001.
pub unsafe fn RtlStringCopyNWorkerW(
    pszDest: *mut WCHAR,
    cchDest: usize,
    pszSrc: *const WCHAR,
    cchToCopy: usize,
) -> NTSTATUS {
    copy_worker(pszDest, cchDest, pszSrc, cchToCopy)
}

/// :2298 `RtlStringCatWorkerW`.
pub unsafe fn RtlStringCatWorkerW(
    pszDest: *mut WCHAR,
    cchDest: usize,
    pszSrc: *const WCHAR,
) -> NTSTATUS {
    RtlStringCatNWorkerW(pszDest, cchDest, pszSrc, usize::MAX)
}

/// :2548 `RtlStringCatNWorkerW`.
pub unsafe fn RtlStringCatNWorkerW(
    pszDest: *mut WCHAR,
    cchDest: usize,
    pszSrc: *const WCHAR,
    cchToAppend: usize,
) -> NTSTATUS {
    let mut len = 0usize;
    let status = RtlStringLengthWorkerW(pszDest, cchDest, &mut len);
    if status < 0 {
        return status;
    }
    copy_worker(pszDest.add(len), cchDest - len, pszSrc, cchToAppend)
}

/// :127 `RtlStringCchCopyW`.
pub unsafe fn RtlStringCchCopyW(
    pszDest: *mut WCHAR,
    cchDest: usize,
    pszSrc: *const WCHAR,
) -> NTSTATUS {
    if cchDest > NTSTRSAFE_MAX_CCH {
        if cchDest > 0 {
            *pszDest = 0;
        }
        return STATUS_INVALID_PARAMETER;
    }
    RtlStringCopyWorkerW(pszDest, cchDest, pszSrc)
}

/// `RtlStringCbCopyW`: the Cch form with `cbDest / sizeof(wchar_t)`.
pub unsafe fn RtlStringCbCopyW(
    pszDest: *mut WCHAR,
    cbDest: usize,
    pszSrc: *const WCHAR,
) -> NTSTATUS {
    RtlStringCchCopyW(pszDest, cbDest / core::mem::size_of::<WCHAR>(), pszSrc)
}

/// `RtlStringCchCopyNW`.
pub unsafe fn RtlStringCchCopyNW(
    pszDest: *mut WCHAR,
    cchDest: usize,
    pszSrc: *const WCHAR,
    cchToCopy: usize,
) -> NTSTATUS {
    if cchDest > NTSTRSAFE_MAX_CCH || cchToCopy > NTSTRSAFE_MAX_CCH {
        if cchDest > 0 {
            *pszDest = 0;
        }
        return STATUS_INVALID_PARAMETER;
    }
    RtlStringCopyNWorkerW(pszDest, cchDest, pszSrc, cchToCopy)
}

/// `RtlStringCbCopyNW`.
pub unsafe fn RtlStringCbCopyNW(
    pszDest: *mut WCHAR,
    cbDest: usize,
    pszSrc: *const WCHAR,
    cbToCopy: usize,
) -> NTSTATUS {
    let w = core::mem::size_of::<WCHAR>();
    RtlStringCchCopyNW(pszDest, cbDest / w, pszSrc, cbToCopy / w)
}

/// `RtlStringCbCopyNA`: the narrow twin, `sizeof(char)` is 1.
pub unsafe fn RtlStringCbCopyNA(
    pszDest: *mut i8,
    cbDest: usize,
    pszSrc: *const i8,
    cbToCopy: usize,
) -> NTSTATUS {
    if cbDest > NTSTRSAFE_MAX_CCH || cbToCopy > NTSTRSAFE_MAX_CCH {
        if cbDest > 0 {
            *pszDest = 0;
        }
        return STATUS_INVALID_PARAMETER;
    }
    copy_worker(pszDest, cbDest, pszSrc, cbToCopy)
}

/// :63 `RtlStringCopyWorkerA`: :1702's worker over `char`.
pub unsafe fn RtlStringCopyWorkerA(
    pszDest: *mut core::ffi::c_char,
    cchDest: usize,
    pszSrc: *const core::ffi::c_char,
) -> NTSTATUS {
    copy_worker(pszDest, cchDest, pszSrc, usize::MAX)
}

/// :110 `RtlStringCchCopyA`. Like every ntstrsafe entry point it is `static __inline`, so
/// no object exports it: usetup's prelude had copied an `extern` declaration of it from
/// another crate by tree consensus, which compiles and fails at link.
pub unsafe fn RtlStringCchCopyA(
    pszDest: *mut core::ffi::c_char,
    cchDest: usize,
    pszSrc: *const core::ffi::c_char,
) -> NTSTATUS {
    if cchDest > NTSTRSAFE_MAX_CCH {
        if cchDest > 0 {
            *pszDest = 0;
        }
        return STATUS_INVALID_PARAMETER;
    }
    RtlStringCopyWorkerA(pszDest, cchDest, pszSrc)
}

/// `RtlStringCchCatW`. Note: unlike the Copy entry points, Cat does NOT nul an oversized
/// destination (the header returns at once).
pub unsafe fn RtlStringCchCatW(
    pszDest: *mut WCHAR,
    cchDest: usize,
    pszSrc: *const WCHAR,
) -> NTSTATUS {
    if cchDest > NTSTRSAFE_MAX_CCH {
        return STATUS_INVALID_PARAMETER;
    }
    RtlStringCatWorkerW(pszDest, cchDest, pszSrc)
}

/// `RtlStringCbCatW`.
pub unsafe fn RtlStringCbCatW(
    pszDest: *mut WCHAR,
    cbDest: usize,
    pszSrc: *const WCHAR,
) -> NTSTATUS {
    RtlStringCchCatW(pszDest, cbDest / core::mem::size_of::<WCHAR>(), pszSrc)
}

/// `RtlStringCchCatNW`.
pub unsafe fn RtlStringCchCatNW(
    pszDest: *mut WCHAR,
    cchDest: usize,
    pszSrc: *const WCHAR,
    cchToAppend: usize,
) -> NTSTATUS {
    if cchDest > NTSTRSAFE_MAX_CCH {
        return STATUS_INVALID_PARAMETER;
    }
    RtlStringCatNWorkerW(pszDest, cchDest, pszSrc, cchToAppend)
}

/// `RtlStringCbCatNW`.
pub unsafe fn RtlStringCbCatNW(
    pszDest: *mut WCHAR,
    cbDest: usize,
    pszSrc: *const WCHAR,
    cbToAppend: usize,
) -> NTSTATUS {
    let w = core::mem::size_of::<WCHAR>();
    RtlStringCchCatNW(pszDest, cbDest / w, pszSrc, cbToAppend / w)
}

/// :2853 `RtlpStringVPrintfWorkerW`'s tail, given `_vsnwprintf`'s return for `cchDest - 1`.
pub unsafe fn ntstrsafe_printf_finish(pszDest: *mut WCHAR, cchDest: usize, iRet: i32) -> NTSTATUS {
    let cch_max = cchDest - 1;
    if iRet < 0 || iRet as usize > cch_max {
        *pszDest.add(cch_max) = 0;
        return STATUS_BUFFER_OVERFLOW;
    }
    if iRet as usize == cch_max {
        *pszDest.add(cch_max) = 0;
    }
    STATUS_SUCCESS
}

/// :1110 `RtlStringCchPrintfW(pszDest, cchDest, pszFormat, ...)`.
#[macro_export]
macro_rules! RtlStringCchPrintfW {
    ($pszDest:expr, $cchDest:expr, $pszFormat:expr $(, $arg:expr)* $(,)?) => {{
        let pszDest: *mut $crate::WCHAR = $pszDest as _;
        let cchDest: usize = $cchDest as usize;
        if cchDest > $crate::ntstrsafe::NTSTRSAFE_MAX_CCH {
            if cchDest > 0 {
                *pszDest = 0;
            }
            $crate::ntstrsafe::STATUS_INVALID_PARAMETER
        } else if cchDest == 0 {
            // RtlStringVPrintfWorkerW (:2882) refuses an empty buffer before formatting.
            $crate::ntstrsafe::STATUS_INVALID_PARAMETER
        } else {
            let iRet = $crate::_snwprintf(pszDest, cchDest - 1, $pszFormat as _ $(, $arg)*);
            $crate::ntstrsafe::ntstrsafe_printf_finish(pszDest, cchDest, iRet)
        }
    }};
}

/// :2797 `RtlStringVPrintfWorkerA`'s tail, given `_vsnprintf`'s return for `cchDest - 1`:
/// the same contract as the wide worker, over `char`.
pub unsafe fn ntstrsafe_printf_finish_a(
    pszDest: *mut core::ffi::c_char,
    cchDest: usize,
    iRet: i32,
) -> NTSTATUS {
    let cch_max = cchDest - 1;
    if iRet < 0 || iRet as usize > cch_max {
        *pszDest.add(cch_max) = 0;
        return STATUS_BUFFER_OVERFLOW;
    }
    if iRet as usize == cch_max {
        *pszDest.add(cch_max) = 0;
    }
    STATUS_SUCCESS
}

/// ntstrsafe.h:27 -- the most characters a UNICODE_STRING may hold.
pub const NTSTRSAFE_UNICODE_STRING_MAX_CCH: usize = 32767;

/// :3241 `RtlUnicodeStringPrintf(DestinationString, pszFormat, ...)`. A macro, not a fn: each
/// island has its own nominal UNICODE_STRING, so the fields are read by name in the caller's
/// type. Validates as `RtlpUnicodeStringValidate` (:3199) with no flags, formats into all
/// `MaximumLength / sizeof(WCHAR)` characters WITHOUT forcing a terminator
/// (`RtlpArrayVPrintfWorkerW`, :2830 -- a UNICODE_STRING is counted), and sets `Length` on
/// success or on overflow.
#[macro_export]
macro_rules! RtlUnicodeStringPrintf {
    ($dest:expr, $pszFormat:expr $(, $arg:expr)* $(,)?) => {{
        let d = $dest;
        let fmt = $pszFormat;
        let w = core::mem::size_of::<$crate::WCHAR>();
        if d.is_null() || fmt.is_null() {
            $crate::ntstrsafe::STATUS_INVALID_PARAMETER
        } else if ((*d).Length as usize) % w != 0
            || ((*d).MaximumLength as usize) % w != 0
            || (*d).Length > (*d).MaximumLength
            || (*d).MaximumLength as usize > $crate::ntstrsafe::NTSTRSAFE_UNICODE_STRING_MAX_CCH * w
            || ((*d).Buffer.is_null() && ((*d).Length != 0 || (*d).MaximumLength != 0))
        {
            $crate::ntstrsafe::STATUS_INVALID_PARAMETER
        } else {
            let cch = (*d).MaximumLength as usize / w;
            let iRet = $crate::_snwprintf((*d).Buffer as *mut $crate::WCHAR, cch, fmt as _ $(, $arg)*);
            let (status, fin) = if iRet < 0 || iRet as usize > cch {
                ($crate::ntstrsafe::STATUS_BUFFER_OVERFLOW, cch)
            } else {
                ($crate::ntstrsafe::STATUS_SUCCESS, iRet as usize)
            };
            (*d).Length = (fin * w) as _;
            status
        }
    }};
}

/// :1085 `RtlStringCchPrintfA(pszDest, cchDest, pszFormat, ...)`.
#[macro_export]
macro_rules! RtlStringCchPrintfA {
    ($pszDest:expr, $cchDest:expr, $pszFormat:expr $(, $arg:expr)* $(,)?) => {{
        let pszDest: *mut core::ffi::c_char = $pszDest as _;
        let cchDest: usize = $cchDest as usize;
        if cchDest > $crate::ntstrsafe::NTSTRSAFE_MAX_CCH {
            if cchDest > 0 {
                *pszDest = 0;
            }
            $crate::ntstrsafe::STATUS_INVALID_PARAMETER
        } else if cchDest == 0 {
            // RtlStringVPrintfWorkerA (:2805) refuses an empty buffer before formatting.
            $crate::ntstrsafe::STATUS_INVALID_PARAMETER
        } else {
            let iRet = $crate::_snprintf(pszDest, cchDest - 1, $pszFormat as _ $(, $arg)*);
            $crate::ntstrsafe::ntstrsafe_printf_finish_a(pszDest, cchDest, iRet)
        }
    }};
}

/// :1148 `RtlStringCbPrintfA`: `sizeof(char)` is 1, so it is the Cch form on `cbDest`.
#[macro_export]
macro_rules! RtlStringCbPrintfA {
    ($pszDest:expr, $cbDest:expr, $pszFormat:expr $(, $arg:expr)* $(,)?) => {
        $crate::RtlStringCchPrintfA!($pszDest, $cbDest, $pszFormat $(, $arg)*)
    };
}

/// `RtlStringCbPrintfW`: the Cch form with `cbDest / sizeof(wchar_t)`.
#[macro_export]
macro_rules! RtlStringCbPrintfW {
    ($pszDest:expr, $cbDest:expr, $pszFormat:expr $(, $arg:expr)* $(,)?) => {
        $crate::RtlStringCchPrintfW!(
            $pszDest,
            ($cbDest as usize) / core::mem::size_of::<$crate::WCHAR>(),
            $pszFormat
            $(, $arg)*
        )
    };
}

/// :3017 `RtlpStringVPrintfExWorkerW` (with `pcchDestNewLen` NULL, as `RtlStringCchPrintfExW`
/// passes it), its one `_vsnwprintf` handed in as `print(dest, cch, format)` the way the
/// HRESULT family's `printf_ex_worker` does. Unlike that family -- and unlike this crate's
/// `RtlStringCchPrintfW!` -- ReactOS's Ex worker formats into all `cchDest` characters
/// (`RtlpArrayVPrintfWorkerW`) and does NOT force a terminator; that is ported as written.
#[doc(hidden)]
#[allow(clippy::too_many_arguments)]
pub unsafe fn ntstrsafe_printf_ex_worker(
    pszDest: *mut WCHAR,
    cchDest: usize,
    cbDest: usize,
    ppszDestEnd: *mut *mut WCHAR,
    pcchRemaining: *mut usize,
    dwFlags: crate::DWORD,
    mut pszFormat: *const WCHAR,
    print: impl FnOnce(*mut WCHAR, usize, *const WCHAR) -> core::ffi::c_int,
) -> NTSTATUS {
    use crate::{
        STRSAFE_FILL_BEHIND_NULL, STRSAFE_FILL_ON_FAILURE, STRSAFE_IGNORE_NULLS,
        STRSAFE_NO_TRUNCATION, STRSAFE_NULL_ON_FAILURE, STRSAFE_VALID_FLAGS,
    };
    let mut status = STATUS_SUCCESS;
    let mut pszDestEnd = pszDest;
    let mut cchRemaining: usize = 0;
    if dwFlags & !STRSAFE_VALID_FLAGS != 0 {
        status = STATUS_INVALID_PARAMETER;
    } else {
        if dwFlags & STRSAFE_IGNORE_NULLS != 0 {
            if pszDest.is_null() && (cchDest != 0 || cbDest != 0) {
                status = STATUS_INVALID_PARAMETER;
            }
            if pszFormat.is_null() {
                pszFormat = crate::EMPTY.as_ptr();
            }
        }
        if status >= 0 {
            if cchDest == 0 {
                pszDestEnd = pszDest;
                cchRemaining = 0;
                if *pszFormat != 0 {
                    status = if pszDest.is_null() {
                        STATUS_INVALID_PARAMETER
                    } else {
                        STATUS_BUFFER_OVERFLOW
                    };
                }
            } else {
                // :2830 RtlpArrayVPrintfWorkerW
                let iRet = print(pszDest, cchDest, pszFormat);
                let cchDestNewLen = if iRet < 0 || iRet as usize > cchDest {
                    status = STATUS_BUFFER_OVERFLOW;
                    cchDest
                } else {
                    iRet as usize
                };
                pszDestEnd = pszDest.add(cchDestNewLen);
                cchRemaining = cchDest - cchDestNewLen;
                if status >= 0 && dwFlags & STRSAFE_FILL_BEHIND_NULL != 0 && cchRemaining != 0 {
                    crate::memset(
                        pszDestEnd as *mut core::ffi::c_void,
                        crate::fill_pattern(dwFlags),
                        cchRemaining * core::mem::size_of::<WCHAR>()
                            + cbDest % core::mem::size_of::<WCHAR>(),
                    );
                }
            }
        }
    }
    if status < 0 && !pszDest.is_null() {
        if dwFlags & STRSAFE_FILL_ON_FAILURE != 0 {
            crate::memset(pszDest as *mut core::ffi::c_void, crate::fill_pattern(dwFlags), cbDest);
            if crate::fill_pattern(dwFlags) == 0 {
                pszDestEnd = pszDest;
                cchRemaining = cchDest;
            } else if cchDest > 0 {
                pszDestEnd = pszDest.add(cchDest - 1);
                cchRemaining = 1;
                *pszDestEnd = 0;
            }
        }
        if dwFlags & (STRSAFE_NULL_ON_FAILURE | STRSAFE_NO_TRUNCATION) != 0 && cchDest > 0 {
            pszDestEnd = pszDest;
            cchRemaining = cchDest;
            *pszDestEnd = 0;
        }
    }
    if status >= 0 || status == STATUS_BUFFER_OVERFLOW {
        if !ppszDestEnd.is_null() {
            *ppszDestEnd = pszDestEnd;
        }
        if !pcchRemaining.is_null() {
            *pcchRemaining = cchRemaining;
        }
    }
    status
}

/// :1641 `RtlStringCbLengthW`: the length worker in WCHARs, reported in bytes; zero on failure.
pub unsafe fn RtlStringCbLengthW(psz: *const WCHAR, cbMax: usize, pcbLength: *mut usize) -> NTSTATUS {
    let cchMax = cbMax / core::mem::size_of::<WCHAR>();
    let mut cchLength = 0usize;
    let status = if psz.is_null() || cchMax > NTSTRSAFE_MAX_CCH {
        STATUS_INVALID_PARAMETER
    } else {
        RtlStringLengthWorkerW(psz, cchMax, &mut cchLength)
    };
    if !pcbLength.is_null() {
        *pcbLength = if status >= 0 { cchLength * core::mem::size_of::<WCHAR>() } else { 0 };
    }
    status
}

/// :1335 `RtlStringCbPrintfExW(pszDest, cbDest, ppszDestEnd, pcbRemaining, dwFlags,
/// pszFormat, ...)`: the Cch worker given the byte count as written (not `cch * 2`), and the
/// remainder reported in BYTES, an odd trailing byte included. usbhub3's USB4 reference.
#[macro_export]
macro_rules! RtlStringCbPrintfExW {
    ($pszDest:expr, $cbDest:expr, $ppszDestEnd:expr, $pcbRemaining:expr, $dwFlags:expr,
     $pszFormat:expr $(, $arg:expr)* $(,)?) => {{
        let pszDest: *mut $crate::WCHAR = $pszDest as _;
        let cbDest: usize = $cbDest as usize;
        let cchDest: usize = cbDest / core::mem::size_of::<$crate::WCHAR>();
        let pcbRemaining: *mut usize = $pcbRemaining as _;
        if cchDest > $crate::ntstrsafe::NTSTRSAFE_MAX_CCH {
            if cchDest > 0 {
                *pszDest = 0;
            }
            $crate::ntstrsafe::STATUS_INVALID_PARAMETER
        } else {
            let mut cchRemaining: usize = 0;
            let status = $crate::ntstrsafe::ntstrsafe_printf_ex_worker(
                pszDest,
                cchDest,
                cbDest,
                $ppszDestEnd as _,
                &mut cchRemaining,
                $dwFlags as _,
                $pszFormat as _,
                |d, n, f| $crate::_snwprintf(d, n, f $(, $arg)*),
            );
            if (status >= 0 || status == $crate::ntstrsafe::STATUS_BUFFER_OVERFLOW)
                && !pcbRemaining.is_null()
            {
                *pcbRemaining = cchRemaining * core::mem::size_of::<$crate::WCHAR>()
                    + cbDest % core::mem::size_of::<$crate::WCHAR>();
            }
            status
        }
    }};
}

/// :1246 `RtlStringCchPrintfExW(pszDest, cchDest, ppszDestEnd, pcchRemaining, dwFlags,
/// pszFormat, ...)`. pciidex builds its multi-sz hardware IDs with it.
#[macro_export]
macro_rules! RtlStringCchPrintfExW {
    ($pszDest:expr, $cchDest:expr, $ppszDestEnd:expr, $pcchRemaining:expr, $dwFlags:expr,
     $pszFormat:expr $(, $arg:expr)* $(,)?) => {{
        let pszDest: *mut $crate::WCHAR = $pszDest as _;
        let cchDest: usize = $cchDest as usize;
        if cchDest > $crate::ntstrsafe::NTSTRSAFE_MAX_CCH {
            if cchDest > 0 {
                *pszDest = 0;
            }
            $crate::ntstrsafe::STATUS_INVALID_PARAMETER
        } else {
            $crate::ntstrsafe::ntstrsafe_printf_ex_worker(
                pszDest,
                cchDest,
                cchDest * core::mem::size_of::<$crate::WCHAR>(),
                $ppszDestEnd as _,
                $pcchRemaining as _,
                $dwFlags as _,
                $pszFormat as _,
                |d, n, f| $crate::_snwprintf(d, n, f $(, $arg)*),
            )
        }
    }};
}

/// :2894 `RtlStringVPrintfExWorkerA`, its `_vsnprintf` handed in as `print`. NOT the W worker
/// at another width: the A one formats into `cchDest - 1` characters and always terminates
/// (the classic strsafe contract), where ReactOS's W worker goes through
/// `RtlpArrayVPrintfWorkerW` and does neither. Ported as written, both.
#[doc(hidden)]
#[allow(clippy::too_many_arguments)]
pub unsafe fn ntstrsafe_printf_ex_worker_a(
    pszDest: *mut c_char,
    cchDest: usize,
    cbDest: usize,
    ppszDestEnd: *mut *mut c_char,
    pcchRemaining: *mut usize,
    dwFlags: crate::DWORD,
    mut pszFormat: *const c_char,
    print: impl FnOnce(*mut c_char, usize, *const c_char) -> core::ffi::c_int,
) -> NTSTATUS {
    use crate::{
        STRSAFE_FILL_BEHIND_NULL, STRSAFE_FILL_ON_FAILURE, STRSAFE_IGNORE_NULLS,
        STRSAFE_NO_TRUNCATION, STRSAFE_NULL_ON_FAILURE, STRSAFE_VALID_FLAGS,
    };
    let mut status = STATUS_SUCCESS;
    let mut pszDestEnd = pszDest;
    let mut cchRemaining: usize = 0;
    if dwFlags & !STRSAFE_VALID_FLAGS != 0 {
        status = STATUS_INVALID_PARAMETER;
    } else {
        if dwFlags & STRSAFE_IGNORE_NULLS != 0 {
            if pszDest.is_null() && (cchDest != 0 || cbDest != 0) {
                status = STATUS_INVALID_PARAMETER;
            }
            if pszFormat.is_null() {
                pszFormat = c"".as_ptr();
            }
        }
        if status >= 0 {
            if cchDest == 0 {
                pszDestEnd = pszDest;
                cchRemaining = 0;
                if *pszFormat != 0 {
                    status = if pszDest.is_null() {
                        STATUS_INVALID_PARAMETER
                    } else {
                        STATUS_BUFFER_OVERFLOW
                    };
                }
            } else {
                let cchMax = cchDest - 1;
                let iRet = print(pszDest, cchMax, pszFormat);
                if iRet < 0 || iRet as usize > cchMax {
                    pszDestEnd = pszDest.add(cchMax);
                    cchRemaining = 1;
                    *pszDestEnd = 0;
                    status = STATUS_BUFFER_OVERFLOW;
                } else if iRet as usize == cchMax {
                    pszDestEnd = pszDest.add(cchMax);
                    cchRemaining = 1;
                    *pszDestEnd = 0;
                } else {
                    pszDestEnd = pszDest.add(iRet as usize);
                    cchRemaining = cchDest - iRet as usize;
                    if dwFlags & STRSAFE_FILL_BEHIND_NULL != 0 {
                        crate::memset(
                            pszDestEnd.add(1) as *mut core::ffi::c_void,
                            crate::fill_pattern(dwFlags),
                            cchRemaining - 1,
                        );
                    }
                }
            }
        }
    }
    if status < 0 && !pszDest.is_null() {
        if dwFlags & STRSAFE_FILL_ON_FAILURE != 0 {
            crate::memset(pszDest as *mut core::ffi::c_void, crate::fill_pattern(dwFlags), cbDest);
            if crate::fill_pattern(dwFlags) == 0 {
                pszDestEnd = pszDest;
                cchRemaining = cchDest;
            } else if cchDest > 0 {
                pszDestEnd = pszDest.add(cchDest - 1);
                cchRemaining = 1;
                *pszDestEnd = 0;
            }
        }
        if dwFlags & (STRSAFE_NULL_ON_FAILURE | STRSAFE_NO_TRUNCATION) != 0 && cchDest > 0 {
            pszDestEnd = pszDest;
            cchRemaining = cchDest;
            *pszDestEnd = 0;
        }
    }
    if status >= 0 || status == STATUS_BUFFER_OVERFLOW {
        if !ppszDestEnd.is_null() {
            *ppszDestEnd = pszDestEnd;
        }
        if !pcchRemaining.is_null() {
            *pcchRemaining = cchRemaining;
        }
    }
    status
}

/// :1218 `RtlStringCchPrintfExA(pszDest, cchDest, ppszDestEnd, pcchRemaining, dwFlags,
/// pszFormat, ...)`, over `_snprintf`. atapi formats its serial number with it.
#[macro_export]
macro_rules! RtlStringCchPrintfExA {
    ($pszDest:expr, $cchDest:expr, $ppszDestEnd:expr, $pcchRemaining:expr, $dwFlags:expr,
     $pszFormat:expr $(, $arg:expr)* $(,)?) => {{
        let pszDest: *mut core::ffi::c_char = $pszDest as _;
        let cchDest: usize = $cchDest as usize;
        if cchDest > $crate::ntstrsafe::NTSTRSAFE_MAX_CCH {
            if cchDest > 0 {
                *pszDest = 0;
            }
            $crate::ntstrsafe::STATUS_INVALID_PARAMETER
        } else {
            $crate::ntstrsafe::ntstrsafe_printf_ex_worker_a(
                pszDest,
                cchDest,
                cchDest,
                $ppszDestEnd as _,
                $pcchRemaining as _,
                $dwFlags as _,
                $pszFormat as _,
                |d, n, f| $crate::_snprintf(d, n, f $(, $arg)*),
            )
        }
    }};
}

/// intsafe.h:755 `DEFINE_SAFE_MULT_U32(ULongMult, ULONG, ULongLongToULong)` under
/// ntintsafe.h's `INTSAFE_NAME(name) Rtl##name`: the 64-bit product, narrowed by
/// `ULongLongToULong`, which stores `ULONG_ERROR` and fails when it does not fit. Like the rest
/// of this header it is `__forceinline`, so no object in the tree defines it.
#[inline]
pub unsafe fn RtlULongMult(Multiplicand: u32, Multiplier: u32, pOutput: *mut u32) -> NTSTATUS {
    let Result = Multiplicand as u64 * Multiplier as u64;
    if Result <= u32::MAX as u64 {
        *pOutput = Result as u32;
        STATUS_SUCCESS
    } else {
        *pOutput = 0xffff_ffff;
        STATUS_INTEGER_OVERFLOW
    }
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;
    use std::vec::Vec;

    fn w(s: &str) -> Vec<u16> {
        s.encode_utf16().chain([0]).collect()
    }

    #[test]
    fn copy_truncates_and_reports_overflow() {
        let src = w("abcdef");
        let mut buf = [0xFFFFu16; 4];
        let st = unsafe { RtlStringCchCopyW(buf.as_mut_ptr(), 4, src.as_ptr()) };
        assert_eq!(st, STATUS_BUFFER_OVERFLOW);
        assert_eq!(&buf, &[b'a' as u16, b'b' as u16, b'c' as u16, 0]);
        let mut big = [0u16; 8];
        assert_eq!(
            unsafe { RtlStringCchCopyW(big.as_mut_ptr(), 8, src.as_ptr()) },
            0
        );
        assert_eq!(&big[..7], &src[..]);
        assert_eq!(
            unsafe { RtlStringCchCopyW(big.as_mut_ptr(), 0, src.as_ptr()) },
            STATUS_INVALID_PARAMETER
        );
    }

    #[test]
    fn oversized_copy_nuls_but_oversized_cat_does_not() {
        let src = w("x");
        let mut buf = [7u16; 2];
        assert_eq!(
            unsafe { RtlStringCchCopyW(buf.as_mut_ptr(), NTSTRSAFE_MAX_CCH + 1, src.as_ptr()) },
            STATUS_INVALID_PARAMETER
        );
        assert_eq!(buf[0], 0);
        let mut buf = [7u16; 2];
        assert_eq!(
            unsafe { RtlStringCchCatW(buf.as_mut_ptr(), NTSTRSAFE_MAX_CCH + 1, src.as_ptr()) },
            STATUS_INVALID_PARAMETER
        );
        assert_eq!(buf[0], 7);
    }

    #[test]
    fn cat_appends_within_bounds_and_cb_divides_by_two() {
        let mut buf = [0u16; 8];
        let a = w("ab");
        let b = w("cdefgh");
        unsafe {
            assert_eq!(RtlStringCbCopyW(buf.as_mut_ptr(), 16, a.as_ptr()), 0);
            assert_eq!(
                RtlStringCbCatW(buf.as_mut_ptr(), 16, b.as_ptr()),
                STATUS_BUFFER_OVERFLOW
            );
        }
        assert_eq!(&buf, &w("abcdefg")[..]);
        let mut buf = [0u16; 8];
        unsafe {
            RtlStringCchCopyW(buf.as_mut_ptr(), 8, a.as_ptr());
            assert_eq!(RtlStringCbCatNW(buf.as_mut_ptr(), 16, b.as_ptr(), 4), 0);
        }
        assert_eq!(&buf[..5], &w("abcd")[..]);
    }

    #[test]
    fn length_worker_fails_without_a_terminator_inside_the_bound() {
        let s = [b'a' as u16; 3];
        let mut n = 99usize;
        assert_eq!(
            unsafe { RtlStringLengthWorkerW(s.as_ptr(), 3, &mut n) },
            STATUS_INVALID_PARAMETER
        );
        assert_eq!(n, 0);
    }

    #[test]
    fn narrow_copy_and_printf_finish_match_the_wide_ones() {
        let mut buf = [1i8; 4];
        let src = [b'a' as i8, b'b' as i8, b'c' as i8, b'd' as i8, 0];
        assert_eq!(
            unsafe { RtlStringCchCopyA(buf.as_mut_ptr(), 4, src.as_ptr()) },
            STATUS_BUFFER_OVERFLOW
        );
        assert_eq!(buf, [b'a' as i8, b'b' as i8, b'c' as i8, 0]);
        let mut buf = [1i8; 4];
        assert_eq!(unsafe { ntstrsafe_printf_finish_a(buf.as_mut_ptr(), 4, 2) }, 0);
        assert_eq!(buf[3], 1);
        assert_eq!(
            unsafe { ntstrsafe_printf_finish_a(buf.as_mut_ptr(), 4, -1) },
            STATUS_BUFFER_OVERFLOW
        );
        assert_eq!(buf[3], 0);
    }

    #[test]
    fn printf_finish_matches_the_worker() {
        let mut buf = [1u16; 4];
        assert_eq!(
            unsafe { ntstrsafe_printf_finish(buf.as_mut_ptr(), 4, -1) },
            STATUS_BUFFER_OVERFLOW
        );
        assert_eq!(buf[3], 0);
        let mut buf = [1u16; 4];
        assert_eq!(
            unsafe { ntstrsafe_printf_finish(buf.as_mut_ptr(), 4, 3) },
            0
        );
        assert_eq!(buf[3], 0);
        let mut buf = [1u16; 4];
        assert_eq!(
            unsafe { ntstrsafe_printf_finish(buf.as_mut_ptr(), 4, 2) },
            0
        );
        assert_eq!(buf[3], 1);
    }

    #[test]
    fn printf_ex_a_formats_one_short_and_chains_like_atapis_serial_number() {
        // enum.c: `RtlStringCchPrintfExA(End, Remaining, &End, &Remaining, 0, "%2x", b)` per
        // byte. The A worker hands `_vsnprintf` cchDest - 1 and terminates, so each call's
        // End lands ON the terminator and Remaining still counts it.
        let mut buf = [0x55 as c_char; 5];
        let mut end: *mut c_char = core::ptr::null_mut();
        let mut rem = 0usize;
        let st = unsafe {
            ntstrsafe_printf_ex_worker_a(buf.as_mut_ptr(), 5, 5, &mut end, &mut rem, 0, c"%2x".as_ptr(), |d, n, _f| {
                assert_eq!(n, 4);
                *d = b'a' as c_char;
                *d.add(1) = b'b' as c_char;
                *d.add(2) = 0;
                2
            })
        };
        assert_eq!(st, STATUS_SUCCESS);
        assert_eq!(unsafe { end.offset_from(buf.as_ptr()) }, 2);
        assert_eq!(rem, 3);
        // Exactly full: terminated in the last slot, one character "remaining" (the NUL).
        let st = unsafe {
            ntstrsafe_printf_ex_worker_a(buf.as_mut_ptr(), 3, 3, &mut end, &mut rem, 0, c"x".as_ptr(), |_d, _n, _f| 2)
        };
        assert_eq!(st, STATUS_SUCCESS);
        assert_eq!((unsafe { end.offset_from(buf.as_ptr()) }, rem, buf[2]), (2, 1, 0));
        // Too long: overflow, still terminated, End/Remaining still reported.
        let st = unsafe {
            ntstrsafe_printf_ex_worker_a(buf.as_mut_ptr(), 3, 3, &mut end, &mut rem, 0, c"x".as_ptr(), |_d, _n, _f| -1)
        };
        assert_eq!(st, STATUS_BUFFER_OVERFLOW);
        assert_eq!((unsafe { end.offset_from(buf.as_ptr()) }, rem, buf[2]), (2, 1, 0));
    }

    #[test]
    fn printf_ex_reports_end_and_remaining_and_does_not_force_a_terminator() {
        let mut buf = [0xFFFFu16; 8];
        let mut end: *mut WCHAR = core::ptr::null_mut();
        let mut rem: usize = 0;
        let st = unsafe {
            ntstrsafe_printf_ex_worker(buf.as_mut_ptr(), 8, 16, &mut end, &mut rem, 0, w("x").as_ptr(), |d, _n, _f| {
                *d = b'a' as u16;
                *d.add(1) = b'b' as u16;
                *d.add(2) = 0;
                2
            })
        };
        assert_eq!(st, STATUS_SUCCESS);
        assert_eq!(rem, 6);
        assert_eq!(end, unsafe { buf.as_mut_ptr().add(2) });
        // Overflow: the whole buffer is used, nothing remains, and no NUL is forced.
        let st = unsafe {
            ntstrsafe_printf_ex_worker(buf.as_mut_ptr(), 8, 16, &mut end, &mut rem, 0, w("x").as_ptr(), |_d, _n, _f| -1)
        };
        assert_eq!(st, STATUS_BUFFER_OVERFLOW);
        assert_eq!(rem, 0);
        assert_eq!(end, unsafe { buf.as_mut_ptr().add(8) });
        // An invalid flag is refused and leaves the outputs alone.
        rem = 99;
        let st = unsafe {
            ntstrsafe_printf_ex_worker(buf.as_mut_ptr(), 8, 16, &mut end, &mut rem, 0x8000_0000, w("x").as_ptr(), |_d, _n, _f| 0)
        };
        assert_eq!(st, STATUS_INVALID_PARAMETER);
        assert_eq!(rem, 99);
    }

    #[test]
    fn ulong_mult_narrows_or_reports_overflow_with_ulong_error() {
        let mut out = 7u32;
        assert_eq!(unsafe { RtlULongMult(0x1_0000, 0xffff, &mut out) }, STATUS_SUCCESS);
        assert_eq!(out, 0xffff_0000);
        assert_eq!(unsafe { RtlULongMult(0x1_0000, 0x1_0000, &mut out) }, STATUS_INTEGER_OVERFLOW);
        assert_eq!(out, 0xffff_ffff);
    }
}
