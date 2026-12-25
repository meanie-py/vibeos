use crate::prelude::*;
use core::ffi::c_void;

#[no_mangle]
pub unsafe extern "system" fn GopherCreateLocatorA(
    lpszHost: LPCSTR,
    nServerPort: INTERNET_PORT,
    lpszDisplayString: LPCSTR,
    lpszSelectorString: LPCSTR,
    dwGopherType: DWORD,
    lpszLocator: LPSTR,
    lpdwBufferLength: LPDWORD,
) -> BOOL {
    // FIXME("stub\n");
    (FALSE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn GopherCreateLocatorW(
    lpszHost: LPCWSTR,
    nServerPort: INTERNET_PORT,
    lpszDisplayString: LPCWSTR,
    lpszSelectorString: LPCWSTR,
    dwHopherType: DWORD,
    lpszLocator: LPWSTR,
    lpdwBufferLength: LPDWORD,
) -> BOOL {
    // FIXME("stub\n");
    (FALSE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn GopherFindFirstFileA(
    hConnect: HINTERNET,
    lpszLocator: LPCSTR,
    lpszSearchString: LPCSTR,
    lpFindData: LPGOPHER_FIND_DATAA,
    dwFlags: DWORD,
    dwContext: DWORD_PTR,
) -> HINTERNET {
    // FIXME("stub\n");
    NULL
}

#[no_mangle]
pub unsafe extern "system" fn GopherFindFirstFileW(
    hConnect: HINTERNET,
    lpszLocator: LPCWSTR,
    lpszSearchString: LPCWSTR,
    lpFindData: LPGOPHER_FIND_DATAW,
    dwFlags: DWORD,
    dwContext: DWORD_PTR,
) -> HINTERNET {
    // FIXME("stub\n");
    NULL
}

#[no_mangle]
pub unsafe extern "system" fn GopherGetAttributeA(
    hConnect: HINTERNET,
    lpszLocator: LPCSTR,
    lpszAttributeName: LPCSTR,
    lpBuffer: LPBYTE,
    dwBufferLength: DWORD,
    lpdwCharactersReturned: LPDWORD,
    lpfnEnumerator: GOPHER_ATTRIBUTE_ENUMERATORA,
    dwContext: DWORD_PTR,
) -> BOOL {
    // FIXME("stub\n");
    (FALSE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn GopherGetAttributeW(
    hConnect: HINTERNET,
    lpszLocator: LPCWSTR,
    lpszAttributeName: LPCWSTR,
    lpBuffer: LPBYTE,
    dwBufferLength: DWORD,
    lpdwCharactersReturned: LPDWORD,
    lpfnEnumerator: GOPHER_ATTRIBUTE_ENUMERATORW,
    dwContext: DWORD_PTR,
) -> BOOL {
    // FIXME("stub\n");
    (FALSE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn GopherGetLocatorTypeA(
    lpszLocator: LPCSTR,
    lpdwGopherType: LPDWORD,
) -> BOOL {
    // FIXME("stub\n");
    (FALSE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn GopherGetLocatorTypeW(
    lpszLocator: LPCWSTR,
    lpdwGopherType: LPDWORD,
) -> BOOL {
    // FIXME("stub\n");
    (FALSE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn GopherOpenFileA(
    hConnect: HINTERNET,
    lpszLocator: LPCSTR,
    lpszView: LPCSTR,
    dwFlags: DWORD,
    dwContext: DWORD_PTR,
) -> HINTERNET {
    // FIXME("stub\n");
    NULL
}

#[no_mangle]
pub unsafe extern "system" fn GopherOpenFileW(
    hConnect: HINTERNET,
    lpszLocator: LPCWSTR,
    lpszView: LPCWSTR,
    dwFlags: DWORD,
    dwContext: DWORD_PTR,
) -> HINTERNET {
    // FIXME("stub\n");
    NULL
}
