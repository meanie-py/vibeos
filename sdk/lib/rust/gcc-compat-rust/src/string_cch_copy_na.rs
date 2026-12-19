//! `StringCchCopyNA.c` (MIT, Copyright 2024 Timo Kreuzer): strsafe.h's inline
//! `StringCchCopyNA`, exported under its own name for libc++.

use core::ffi::c_char;

/// `HRESULT WINAPI StringCchCopyNA(...)`: stdcall on i386 (`_StringCchCopyNA@16`).
#[no_mangle]
pub unsafe extern "system" fn StringCchCopyNA(pszDest: *mut c_char, cchDest: usize, pszSrc: *const c_char, cchToCopy: usize) -> i32 {
    strsafe_rust::StringCchCopyNA(pszDest, cchDest, pszSrc, cchToCopy)
}
