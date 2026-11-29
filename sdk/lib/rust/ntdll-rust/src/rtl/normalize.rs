//! RtlNormalizeString / RtlIsNormalizedString: ntdll.spec exports them at 0x600+, and
//! ntdll_vista.spec at every version (ntdll forwards there below 0x600). Both DLLs link
//! ntdll-rust, so this one body serves both, as rtl/ntuserpfn.rs does. The same unorm-rust code as NormalizeString in kernel32 and
//! normaliz.dll, behind the NT status contract of Wine's ntdll: STATUS_BUFFER_TOO_SMALL and
//! STATUS_NO_UNICODE_TRANSLATION store a length in *DestinationLength too (the units needed,
//! the index of the lone surrogate), and a zero *DestinationLength is the size estimate.
//! User mode only, which is why it is here and not in rtl-sync: ntoskrnl links that, and
//! has no use for the Unicode tables.
//!
//! Form 13 (NormalizationIDNA) is nameprep's mapping step alone: RFC 3491 B.1 (map to
//! nothing) and B.2 (case fold), then NFKC. Unlike IdnToNameprepUnicode it applies none of
//! the prohibition, unassigned or bidi checks, which is what Wine's test_IdnToNameprepUnicode
//! measures Windows doing (a private-use character, U+0380 and "a..a" all succeed); the one
//! failure is a NUL that is not the last unit.
use unorm_rust::win32::{form, is_normalized_string, rtl_normalize, Outcome};
use unorm_rust::{normalize, Error, Form};

// Wine's generated StringPrep tables, the same file kernel32 (client/idn.rs) and normaliz
// compile into their own DLLs; this is ntdll's (and ntdll_vista's) copy.
#[allow(dead_code, non_upper_case_globals, unused_imports)]
#[path = "../../../normaliz-rust/src/normaliz/nameprep/mod.rs"]
mod nameprep_tables;

const NORMALIZATION_IDNA: u32 = 13;
/// Mapped-text scratch for form 13, on the stack. IDN input is a host name (at most 255
/// units); a longer string fails with STATUS_INSUFFICIENT_RESOURCES instead of truncating.
const IDNA_MAX: usize = 4096;
const STATUS_INSUFFICIENT_RESOURCES: NTSTATUS = 0xC000_009A_u32 as i32;

/// B.1/B.2 of a BMP unit: [0,0,0] maps to itself, [ffff,ffff,ffff] to nothing, otherwise up
/// to three units, zero-terminated (Wine's three-level table, as kernel32's np_map).
fn np_map(ch: u16) -> [u16; 3] {
    // SAFETY: the generated table is never written; the indices are in range by its
    // construction.
    let m = unsafe { &*core::ptr::addr_of!(nameprep_tables::nameprep_mapping) };
    let a = m[(ch >> 8) as usize] as usize;
    let b = m[a + ((ch >> 4) & 0x0f) as usize] as usize + 3 * (ch & 0x0f) as usize;
    [m[b], m[b + 1], m[b + 2]]
}

/// Form 13 into `dst` (empty: size query). Ok(units) or the Outcome to report.
fn idna_map_normalize(src: &[u16], dst: &mut [u16]) -> Result<usize, Outcome> {
    let mut mapped = [0u16; IDNA_MAX];
    let mut n = 0usize;
    for (i, &c) in src.iter().enumerate() {
        if c == 0 && i != src.len() - 1 {
            return Err(Outcome::NoUnicodeTranslation(i));
        }
        let units = if (0xd800..0xe000).contains(&c) || c == 0 {
            [c, 0, 0] // pairs are checked by normalize; the terminator stays
        } else {
            match np_map(c) {
                [0xffff, 0xffff, 0xffff] => continue,
                [0, _, _] => [c, 0, 0],
                m => m,
            }
        };
        let k = if c == 0 { 1 } else { units.iter().take_while(|&&u| u != 0).count() };
        if n + k > IDNA_MAX {
            return Err(Outcome::UnknownForm); // mapped to STATUS_INSUFFICIENT_RESOURCES below
        }
        mapped[n..n + k].copy_from_slice(&units[..k]);
        n += k;
    }
    match normalize(Form::KC, &mapped[..n], dst) {
        Ok(len) => Ok(len),
        Err(Error::BufferTooSmall(len)) => Err(Outcome::BufferTooSmall(len)),
        Err(Error::InvalidChar(_)) => Err(Outcome::NoUnicodeTranslation(0)),
    }
}

type NTSTATUS = i32;
const STATUS_SUCCESS: NTSTATUS = 0;
const STATUS_INVALID_PARAMETER: NTSTATUS = 0xC000_000D_u32 as i32;
// Wine's ntdll answers a NORM_FORM it has no table for with STATUS_OBJECT_NAME_NOT_FOUND
// (the missing normnfX.nls); kernelbase turns it into ERROR_INVALID_PARAMETER.
const STATUS_OBJECT_NAME_NOT_FOUND: NTSTATUS = 0xC000_0034_u32 as i32;
const STATUS_BUFFER_TOO_SMALL: NTSTATUS = 0xC000_0023_u32 as i32;
const STATUS_NO_UNICODE_TRANSLATION: NTSTATUS = 0xC000_0717_u32 as i32;

unsafe fn source<'a>(s: *const u16, len: i32) -> Option<&'a [u16]> {
    if s.is_null() || len < -1 {
        return None;
    }
    let n = if len == -1 {
        let mut n = 0;
        while *s.add(n) != 0 {
            n += 1;
        }
        n + 1
    } else {
        len as usize
    };
    Some(core::slice::from_raw_parts(s, n))
}

#[no_mangle]
pub unsafe extern "system" fn RtlNormalizeString(
    NormForm: u32,
    SourceString: *const u16,
    SourceStringLength: i32,
    DestinationString: *mut u16,
    DestinationStringLength: *mut i32,
) -> NTSTATUS {
    if DestinationStringLength.is_null() || *DestinationStringLength < 0 {
        return STATUS_INVALID_PARAMETER;
    }
    let Some(src) = source(SourceString, SourceStringLength) else { return STATUS_INVALID_PARAMETER };
    let dst_len = *DestinationStringLength as usize;
    if dst_len > 0 && DestinationString.is_null() {
        return STATUS_INVALID_PARAMETER;
    }
    let dst: &mut [u16] = if dst_len == 0 { &mut [] } else { core::slice::from_raw_parts_mut(DestinationString, dst_len) };
    if NormForm == NORMALIZATION_IDNA {
        // A zero length asks for the size; for this form that is the exact length.
        let (status, len) = match idna_map_normalize(src, dst) {
            Ok(n) => (STATUS_SUCCESS, n),
            Err(Outcome::BufferTooSmall(n)) => (STATUS_BUFFER_TOO_SMALL, n),
            Err(Outcome::NoUnicodeTranslation(i)) => (STATUS_NO_UNICODE_TRANSLATION, i),
            Err(_) => return STATUS_INSUFFICIENT_RESOURCES,
        };
        *DestinationStringLength = len as i32;
        return status;
    }
    let (status, len) = match rtl_normalize(NormForm, src, dst, dst_len) {
        Outcome::Ok(n) => (STATUS_SUCCESS, n),
        Outcome::BufferTooSmall(n) => (STATUS_BUFFER_TOO_SMALL, n),
        Outcome::NoUnicodeTranslation(i) => (STATUS_NO_UNICODE_TRANSLATION, i),
        Outcome::UnknownForm => return STATUS_OBJECT_NAME_NOT_FOUND,
    };
    *DestinationStringLength = len as i32;
    status
}

#[no_mangle]
pub unsafe extern "system" fn RtlIsNormalizedString(NormForm: u32, SourceString: *const u16, SourceStringLength: i32, Normalized: *mut u8) -> NTSTATUS {
    if Normalized.is_null() {
        return STATUS_INVALID_PARAMETER;
    }
    let Some(src) = source(SourceString, SourceStringLength) else { return STATUS_INVALID_PARAMETER };
    if form(NormForm).is_none() {
        return STATUS_OBJECT_NAME_NOT_FOUND;
    }
    match is_normalized_string(NormForm, src) {
        Some(yes) => {
            *Normalized = yes as u8;
            STATUS_SUCCESS
        }
        None => STATUS_NO_UNICODE_TRANSLATION,
    }
}
