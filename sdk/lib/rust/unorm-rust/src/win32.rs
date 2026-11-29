//! The Win32 / NT contract of NormalizeString, IsNormalizedString and RtlNormalizeString
//! over [`normalize`]: the form numbers, the size estimate a zero-length destination gets,
//! and which failure reports which length. Shared by normaliz.dll and kernel32 so the two
//! exports cannot drift.
//!
//! Behaviour is Wine's (ntdll RtlNormalizeString + kernelbase NormalizeString), checked by
//! the tests below against Wine's test_NormalizeString (kernel32 locale.c): the estimate is
//! `srclen * 3` for C/D and `srclen * 18` for KC/KD, and past 64 it is
//! `max(64, srclen + srclen / 8)`; a too-small buffer reports the length actually needed.
use super::{is_normalized, normalize, Error, Form};

/// NORM_FORM values (winnls.h).
pub const NORMALIZATION_C: u32 = 1;
pub const NORMALIZATION_D: u32 = 2;
pub const NORMALIZATION_KC: u32 = 5;
pub const NORMALIZATION_KD: u32 = 6;

pub fn form(norm_form: u32) -> Option<Form> {
    match norm_form {
        NORMALIZATION_C => Some(Form::C),
        NORMALIZATION_D => Some(Form::D),
        NORMALIZATION_KC => Some(Form::KC),
        NORMALIZATION_KD => Some(Form::KD),
        _ => None,
    }
}

/// RtlNormalizeString's outcome, carrying the length it reports in `*DestinationLength`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Outcome {
    /// STATUS_SUCCESS: units written (or, for a zero-length destination, the estimate).
    Ok(usize),
    /// STATUS_BUFFER_TOO_SMALL: units the result needs.
    BufferTooSmall(usize),
    /// STATUS_NO_UNICODE_TRANSLATION: index of the lone surrogate in the source.
    NoUnicodeTranslation(usize),
    /// A NORM_FORM this does not implement (IDN forms included).
    UnknownForm,
}

/// The length a zero-length destination is told to allocate.
pub fn estimate(form: Form, srclen: usize) -> usize {
    let factor = if matches!(form, Form::C | Form::D) { 3 } else { 18 };
    let e = srclen * factor;
    if e > 64 {
        64.max(srclen + srclen / 8)
    } else {
        e
    }
}

/// RtlNormalizeString with the source length already resolved (-1 is the caller's job:
/// it includes the terminator). `dst_len` 0 is the size query.
pub fn rtl_normalize(norm_form: u32, src: &[u16], dst: &mut [u16], dst_len: usize) -> Outcome {
    let Some(form) = form(norm_form) else { return Outcome::UnknownForm };
    if dst_len == 0 {
        return Outcome::Ok(estimate(form, src.len()));
    }
    if src.is_empty() {
        return Outcome::Ok(0);
    }
    let n = dst_len.min(dst.len());
    let dst = &mut dst[..n];
    match normalize(form, src, dst) {
        Ok(n) => Outcome::Ok(n),
        Err(Error::BufferTooSmall(n)) => Outcome::BufferTooSmall(n),
        Err(Error::InvalidChar(i)) => Outcome::NoUnicodeTranslation(i),
    }
}

/// NormalizeString's return value and its last-error code (0, ERROR_INSUFFICIENT_BUFFER,
/// ERROR_NO_UNICODE_TRANSLATION or ERROR_INVALID_PARAMETER), which Windows sets on success
/// too. Failures return the reported length negated, as Windows documents.
pub fn normalize_string(norm_form: u32, src: &[u16], dst: &mut [u16], dst_len: usize) -> (i32, u32) {
    const ERROR_INSUFFICIENT_BUFFER: u32 = 122;
    match rtl_normalize(norm_form, src, dst, dst_len) {
        Outcome::Ok(n) => (n as i32, 0),
        Outcome::BufferTooSmall(n) => (-(n as i32), ERROR_INSUFFICIENT_BUFFER),
        Outcome::NoUnicodeTranslation(i) => (-(i as i32), ERROR_NO_UNICODE_TRANSLATION),
        Outcome::UnknownForm => (0, ERROR_INVALID_PARAMETER),
    }
}

/// IsNormalizedString / RtlIsNormalizedString: Some(normalized), or None for an unknown
/// form or a lone surrogate (Windows fails those calls).
pub fn is_normalized_string(norm_form: u32, src: &[u16]) -> Option<bool> {
    is_normalized(form(norm_form)?, src).ok()
}

/// Units of `s` up to and including its terminator (the -1 length of these APIs).
///
/// # Safety
/// `s` is a NUL-terminated UTF-16 string.
unsafe fn len_with_nul(s: *const u16) -> usize {
    let mut n = 0;
    while *s.add(n) != 0 {
        n += 1;
    }
    n + 1
}

const ERROR_INVALID_PARAMETER: u32 = 87;
const ERROR_NO_UNICODE_TRANSLATION: u32 = 1113;

/// The NormalizeString export (normaliz.dll; kernel32 from Vista): (return value, last
/// error to set). The caller sets the error, success included.
///
/// # Safety
/// The pointers are the caller's, as NormalizeString documents them.
pub unsafe fn normalize_string_raw(norm_form: u32, src: *const u16, srclen: i32, dst: *mut u16, dstlen: i32) -> (i32, u32) {
    if src.is_null() || srclen < -1 || dstlen < 0 || (dstlen > 0 && dst.is_null()) {
        return (0, ERROR_INVALID_PARAMETER);
    }
    let n = if srclen == -1 { len_with_nul(src) } else { srclen as usize };
    let s = core::slice::from_raw_parts(src, n);
    let d: &mut [u16] = if dstlen == 0 { &mut [] } else { core::slice::from_raw_parts_mut(dst, dstlen as usize) };
    normalize_string(norm_form, s, d, dstlen as usize)
}

/// The IsNormalizedString export: (result, last error to set).
///
/// # Safety
/// `s` points at `len` units, or at a NUL-terminated string when `len` is -1.
pub unsafe fn is_normalized_string_raw(norm_form: u32, s: *const u16, len: i32) -> (bool, u32) {
    if s.is_null() || len < -1 {
        return (false, ERROR_INVALID_PARAMETER);
    }
    let n = if len == -1 { len_with_nul(s) } else { len as usize };
    match is_normalized_string(norm_form, core::slice::from_raw_parts(s, n)) {
        Some(yes) => (yes, 0),
        None if form(norm_form).is_none() => (false, ERROR_INVALID_PARAMETER),
        None => (false, ERROR_NO_UNICODE_TRANSLATION),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn w(s: &[u16]) -> std::vec::Vec<u16> {
        s.to_vec()
    }

    extern crate std;

    #[test]
    fn wine_buffer_overflows() {
        // part0_str1 = U+1E0A + NUL; part0_str2 = D, U+0323, U+0307 + NUL.
        let s1 = w(&[0x1e0a, 0]);
        let s2 = w(&[0x0044, 0x0323, 0x0307, 0]);
        let mut dst = [0u16; 256];
        let (n, e) = normalize_string(NORMALIZATION_D, &s1, &mut dst, 1);
        assert!(n <= 0 && e == 122);
        let (n, e) = normalize_string(NORMALIZATION_C, &s2, &mut dst, 1);
        assert!(n <= 0 && e == 122);
        assert_eq!(normalize_string(NORMALIZATION_C, &s2, &mut [], 0), (12, 0));
        assert_eq!(normalize_string(NORMALIZATION_C, &s2, &mut dst, 3), (3, 0));
        assert_eq!(&dst[..3], &[0x1e0c, 0x0307, 0]);
        assert_eq!(normalize_string(NORMALIZATION_C, &[], &mut [], 0), (0, 0));
        assert_eq!(normalize_string(NORMALIZATION_C, &[], &mut dst, 3), (0, 0));
    }

    #[test]
    fn wine_size_estimates() {
        for j in 1..256usize {
            for (i, f) in [NORMALIZATION_C, NORMALIZATION_D, NORMALIZATION_KC, NORMALIZATION_KD].into_iter().enumerate() {
                let mut expect = if i < 2 { j * 3 } else { j * 18 };
                if expect > 64 {
                    expect = 64.max(j + j / 8);
                }
                let src = std::vec![b'A' as u16; j];
                assert_eq!(rtl_normalize(f, &src, &mut [], 0), Outcome::Ok(expect), "form {f} len {j}");
            }
        }
    }

    #[test]
    fn decomposition_that_outgrows_the_estimate_reports_the_real_length() {
        // Like Wine's composite_src: precomposed letters, which decompose to two units each.
        let src: std::vec::Vec<u16> = (0..100).map(|i| 0x00c0 + (i % 6) as u16).collect();
        let expect = estimate(Form::D, src.len());
        let mut dst = std::vec![0u16; expect];
        assert_eq!(normalize_string(NORMALIZATION_C, &src, &mut dst, expect), (src.len() as i32, 0));
        let (n, e) = normalize_string(NORMALIZATION_D, &src, &mut dst, expect);
        assert_eq!((n, e), (-200, 122));
    }

    #[test]
    fn lone_surrogate_and_unknown_form() {
        let mut dst = [0u16; 16];
        assert_eq!(normalize_string(NORMALIZATION_C, &[b'a' as u16, 0xd800, b'b' as u16], &mut dst, 16), (-1, 1113));
        assert_eq!(normalize_string(13, &[b'a' as u16], &mut dst, 16), (0, 87));
        assert_eq!(is_normalized_string(NORMALIZATION_D, &[0x1e0a]), Some(false));
        assert_eq!(is_normalized_string(NORMALIZATION_D, &[0x44, 0x307]), Some(true));
        assert_eq!(is_normalized_string(3, &[0x44]), None);
        let nul = [0x1e0au16, 0];
        assert_eq!(unsafe { is_normalized_string_raw(NORMALIZATION_C, nul.as_ptr(), -1) }, (true, 0));
        assert_eq!(unsafe { is_normalized_string_raw(NORMALIZATION_D, nul.as_ptr(), -1) }, (false, 0));
        assert_eq!(unsafe { normalize_string_raw(NORMALIZATION_D, nul.as_ptr(), -1, core::ptr::null_mut(), 0) }, (6, 0));
        assert_eq!(unsafe { normalize_string_raw(NORMALIZATION_D, core::ptr::null(), -1, core::ptr::null_mut(), 0) }, (0, 87));
    }
}
