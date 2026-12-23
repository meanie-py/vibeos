//! Where msvcrt-crt-rust follows Windows 11 and not ReactOS's C, and what the C does instead.
//! tests/windows.rs grades each of these against Windows' own answers.
pub const WINDOWS_WINS: &[(&str, &str)] = &[
    ("wcsstr", "NULL for an empty needle in an empty string"),
    ("wcscat_s", "no errno and no handler on failure"),
    ("_memicmp", "bytes above 127 go through the NLS path and set EILSEQ"),
    ("_memicmp_l", "as _memicmp"),
    ("strtol", "a byte above 127 sets EILSEQ"),
    ("strtoul", "as strtol"),
    ("_atoi64", "as strtol"),
    ("_strtoi64", "as strtol"),
    ("_strtoui64", "as strtol"),
    ("_strtoi64_l", "as strtol"),
    ("_strtoui64_l", "as strtol"),
    ("_strtol_l", "as strtol"),
    ("_strtoul_l", "as strtol"),
    ("_atoi_l", "as strtol"),
    ("_atol_l", "as strtol"),
    ("_atoi64_l", "as strtol"),
    ("_wtoi", "saturates and sets ERANGE; Windows wraps"),
    ("_wtol", "as _wtoi"),
    ("_wtoi_l", "as _wtoi"),
    ("_wtol_l", "as _wtoi"),
    ("_wtoi64", "wraps; Windows saturates and sets ERANGE"),
    ("_wtoi64_l", "as _wtoi64"),
    ("atof", "clears errno and sets ERANGE"),
    ("_atof_l", "as atof"),
    ("_wtof", "as atof"),
    ("_wtof_l", "as atof"),
    ("wcstod", "does not clear errno"),
    ("_wcstod_l", "as wcstod"),
];

/// Whether `name` (perhaps with a suite's `" [NLS]"` tag) may differ from the C.
#[allow(dead_code)]
pub fn windows_wins(name: &str) -> bool {
    let name = name.split(' ').next().unwrap();
    WINDOWS_WINS.iter().any(|w| w.0 == name)
}
