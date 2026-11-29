use crate::prelude::*;

// The C (normalize.c) was a DPRINT1 + ERROR_CALL_NOT_IMPLEMENTED stub for both. They are
// unorm-rust's NFC/NFD/NFKC/NFKD with Windows's length contract (unorm_rust::win32), the
// same code kernel32's Vista exports run.

#[no_mangle]
pub unsafe extern "system" fn NormalizeString(
    NormForm: NORM_FORM,
    lpSrcString: LPCWSTR,
    cwSrcLength: INT,
    lpDstString: LPWSTR,
    cwDstLength: INT,
) -> INT {
    let (ret, err) = unorm_rust::win32::normalize_string_raw(NormForm as u32, lpSrcString, cwSrcLength, lpDstString, cwDstLength);
    SetLastError(err);
    ret
}

#[no_mangle]
pub unsafe extern "system" fn IsNormalizedString(NormForm: NORM_FORM, lpString: LPCWSTR, cwLength: INT) -> BOOL {
    let (ret, err) = unorm_rust::win32::is_normalized_string_raw(NormForm as u32, lpString, cwLength);
    SetLastError(err);
    ret as BOOL
}
