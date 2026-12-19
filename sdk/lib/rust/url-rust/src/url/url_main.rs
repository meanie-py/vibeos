use crate::prelude::*;
use core::ffi::c_void;

#[no_mangle]
pub unsafe extern "system" fn AddMIMEFileTypesPS(
    unknown1: *mut core::ffi::c_void,
    lppsh: LPPROPSHEETHEADERA,
) -> DWORD {
    FIXME!("(%p, %p): stub!\n", unknown1, lppsh);
    return 0;
}

#[no_mangle]
pub unsafe extern "system" fn InetIsOffline(flags: DWORD) -> BOOL {
    FIXME!("(%08lx): stub!\n", flags);
    (FALSE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn FileProtocolHandlerA(hWnd: HWND, hInst: HINSTANCE, pszUrl: LPCSTR, nShowCmd: i32) {
    let mut pszPath: [CHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut size: DWORD = MAX_PATH as DWORD;
    let mut createpath: HRESULT = PathCreateFromUrlA(
        pszUrl,
        core::ptr::addr_of_mut!(pszPath) as LPSTR,
        core::ptr::addr_of_mut!(size),
        0 as DWORD,
    );
    TRACE!(
        "(%p, %s, %d)\n",
        hWnd,
        debugstr_a(pszUrl as *const i8),
        nShowCmd
    );
    ShellExecuteA(
        hWnd,
        core::ptr::null_mut::<CHAR>(),
        if createpath == S_OK {
            core::ptr::addr_of_mut!(pszPath) as *mut CHAR as LPCSTR
        } else {
            pszUrl
        },
        core::ptr::null_mut::<CHAR>(),
        core::ptr::null_mut::<CHAR>(),
        nShowCmd,
    );
}

#[no_mangle]
pub unsafe extern "system" fn OpenURLA(hwnd: HWND, inst: HINSTANCE, cmdline: LPCSTR, show: i32) {
    // The `#ifdef __REACTOS__` arm (the `#else` FIXME stub is not compiled here).
    TRACE!("(%p, %p, %s, %d)\n", hwnd, inst, debugstr_a(cmdline), show);
    ShellExecuteA(hwnd, core::ptr::null_mut(), cmdline, core::ptr::null_mut(), core::ptr::null_mut(), show);
}

#[no_mangle]
pub unsafe extern "system" fn TelnetProtocolHandlerA(hWnd: HWND, lpStr: LPSTR) -> HRESULT {
    FIXME!("(%p, %p): stub!\n",hWnd,lpStr);
    E_NOTIMPL
}
