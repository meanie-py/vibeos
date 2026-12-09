use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub const TRACKBAR_CLASSW: [::core::ffi::c_ushort; 18] = unsafe {
    ::core::mem::transmute::<[u8; 36], [::core::ffi::c_ushort; 18]>(
        *b"m\0s\0c\0t\0l\0s\0_\0t\0r\0a\0c\0k\0b\0a\0r\x003\x002\0\0\0",
    )
};

static mut mciWndClassW: [WCHAR; 12] = [
    'M' as i32 as WCHAR,
    'C' as i32 as WCHAR,
    'I' as i32 as WCHAR,
    'W' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'C' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    's' as i32 as WCHAR,
    's' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut mciWndNameW: [WCHAR; 25] = [
    'M' as i32 as WCHAR,
    'C' as i32 as WCHAR,
    'I' as i32 as WCHAR,
    'W' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'C' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'W' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'I' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

// WINE_DEFAULT_DEBUG_CHANNEL(mci): debug-channel macro, no Rust declaration emitted.

#[repr(C)]
#[derive(Copy, Clone)]
pub struct MCIWndInfo {
    pub dwStyle: DWORD,
    pub mci: UINT,
    pub hdrv: HANDLE,
    pub alias: i32,
    pub dev_type: UINT,
    pub mode: UINT,
    pub position: LONG,
    pub size: SIZE,
    pub zoom: i32,
    pub lpName: LPWSTR,
    pub hWnd: HWND,
    pub hwndOwner: HWND,
    pub uTimer: UINT,
    pub lasterror: DWORD,
    pub return_string: [WCHAR; 128],
    pub active_timer: WORD,
    pub inactive_timer: WORD,
}

pub type PMCIWndInfo = *mut MCIWndInfo;

// static LRESULT WINAPI MCIWndProc(...): prototype only, definition emitted with its function.

pub const CTL_PLAYSTOP: i32 = 0x3200;

pub const CTL_MENU: i32 = 0x3201;

pub const CTL_TRACKBAR: i32 = 0x3202;

#[no_mangle]
pub unsafe extern "C" fn MCIWndRegisterClass() -> BOOL {
    let mut wc: WNDCLASSW = core::mem::zeroed();

    wc.style = (CS_VREDRAW | CS_HREDRAW | CS_DBLCLKS | CS_OWNDC | CS_GLOBALCLASS) as UINT;
    wc.lpfnWndProc = Some(MCIWndProc);
    wc.cbClsExtra = 0 as core::ffi::c_int;
    wc.cbWndExtra = core::mem::size_of::<*mut MCIWndInfo>() as core::ffi::c_int;
    wc.hInstance = MSVFW32_hModule as HINSTANCE;
    wc.hIcon = 0 as HICON;
    wc.hCursor = LoadCursorW(0 as HINSTANCE, (IDC_ARROW as LPWSTR) as LPCWSTR);
    wc.hbrBackground = (COLOR_WINDOW + 1) as HBRUSH;
    wc.lpszMenuName = core::ptr::null::<WCHAR>();
    wc.lpszClassName = core::ptr::addr_of!(mciWndClassW) as *const WCHAR as LPCWSTR;

    if RegisterClassW(core::ptr::addr_of_mut!(wc)) != 0 {
        return (TRUE) as BOOL;
    }
    if GetLastError() == ERROR_CLASS_ALREADY_EXISTS as DWORD {
        return (TRUE) as BOOL;
    }

    return (FALSE) as BOOL;
}

#[no_mangle]
pub unsafe extern "C" fn MCIWndCreateW(
    mut hwndParent: HWND,
    mut hInstance: HINSTANCE,
    mut dwStyle: DWORD,
    mut szFile: LPCWSTR,
) -> HWND {
    TRACE!("%p %p %lx %s\n", hwndParent, hInstance, dwStyle, debugstr_w(szFile));
    MCIWndRegisterClass();
    if hInstance.is_null() {
        hInstance = GetModuleHandleW(core::ptr::null()) as HINSTANCE;
    }
    if !hwndParent.is_null() {
        dwStyle |= (WS_VISIBLE | WS_BORDER) as DWORD;
    } else {
        dwStyle |= (WS_VISIBLE
            | WS_CAPTION
            | WS_SYSMENU
            | WS_THICKFRAME
            | WS_MINIMIZEBOX
            | WS_MAXIMIZEBOX) as DWORD;
    }
    return CreateWindowExW(
        0 as DWORD,
        &raw const mciWndClassW as LPCWSTR,
        &raw const mciWndNameW as LPCWSTR,
        dwStyle | (WS_CLIPSIBLINGS | WS_CLIPCHILDREN) as DWORD,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        300 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        hwndParent,
        core::ptr::null_mut(),
        hInstance,
        szFile as LPVOID,
    );
}

#[no_mangle]
pub unsafe extern "C" fn MCIWndCreateA(
    hwndParent: HWND,
    hInstance: HINSTANCE,
    dwStyle: DWORD,
    szFile: LPCSTR,
) -> HWND {
    let mut ret: HWND = core::ptr::null_mut();
    let mut fileW: _UNICODE_STRING = _UNICODE_STRING {
        Length: 0,
        MaximumLength: 0,
        Buffer: core::ptr::null_mut(),
    };

    if !szFile.is_null() {
        RtlCreateUnicodeStringFromAsciiz(core::ptr::addr_of_mut!(fileW), szFile);
    } else {
        fileW.Buffer = core::ptr::null_mut();
    }

    ret = MCIWndCreateW(hwndParent, hInstance, dwStyle, fileW.Buffer as LPCWSTR);

    RtlFreeUnicodeString(core::ptr::addr_of_mut!(fileW));
    return ret;
}

unsafe extern "C" fn MCIWND_notify_mode(mut mwi: *mut MCIWndInfo) {
    if ((*mwi).dwStyle & MCIWNDF_NOTIFYMODE as DWORD) != 0 {
        let mut new_mode: UINT = SendMessageW(
            (*mwi).hWnd,
            MCIWNDM_GETMODEW as UINT,
            0 as WPARAM,
            0 as LPARAM,
        ) as UINT;
        if new_mode != (*mwi).mode {
            (*mwi).mode = new_mode;
            SendMessageW(
                (*mwi).hwndOwner,
                MCIWNDM_NOTIFYMODE as UINT,
                (*mwi).hWnd as WPARAM,
                new_mode as LPARAM,
            );
        }
    }
}

unsafe extern "C" fn MCIWND_notify_pos(mwi: *mut MCIWndInfo) {
    if ((*mwi).dwStyle & MCIWNDF_NOTIFYPOS as DWORD) != 0 {
        let new_pos: LONG = SendMessageW(
            (*mwi).hWnd,
            MCIWNDM_GETPOSITIONW as UINT,
            0 as WPARAM,
            0 as LPARAM,
        ) as LONG;
        if new_pos != (*mwi).position {
            (*mwi).position = new_pos;
            SendMessageW(
                (*mwi).hwndOwner,
                MCIWNDM_NOTIFYPOS as UINT,
                (*mwi).hWnd as WPARAM,
                new_pos as LPARAM,
            );
        }
    }
}

unsafe extern "C" fn MCIWND_notify_size(mwi: *mut MCIWndInfo) {
    if (*mwi).dwStyle & MCIWNDF_NOTIFYSIZE as DWORD != 0 {
        SendMessageW(
            (*mwi).hwndOwner,
            MCIWNDM_NOTIFYSIZE as UINT,
            (*mwi).hWnd as WPARAM,
            0 as LPARAM,
        );
    }
}

unsafe extern "C" fn MCIWND_notify_error(mwi: *mut MCIWndInfo) {
    if (*mwi).dwStyle & MCIWNDF_NOTIFYERROR as DWORD != 0 {
        SendMessageW(
            (*mwi).hwndOwner,
            MCIWNDM_NOTIFYERROR as UINT,
            (*mwi).hWnd as WPARAM,
            (*mwi).lasterror as LPARAM,
        );
    }
}

unsafe extern "C" fn MCIWND_UpdateState(mwi: *mut MCIWndInfo) {
    let mut buffer: [WCHAR; 1024] = [0; 1024];

    if (*mwi).mci == 0 {
        /* FIXME: get this from resources */
        static no_deviceW: [WCHAR; 10] = [0x004Eu16, 0x006F, 0x0020, 0x0044, 0x0065, 0x0076, 0x0069, 0x0063, 0x0065, 0x0000];
        SetWindowTextW((*mwi).hWnd, no_deviceW.as_ptr());
        return;
    }

    MCIWND_notify_pos(mwi);

    if ((*mwi).dwStyle & MCIWNDF_NOPLAYBAR) == 0 {
        SendDlgItemMessageW((*mwi).hWnd, CTL_TRACKBAR, TBM_SETPOS, (TRUE) as WPARAM, ((*mwi).position) as LPARAM);
    }

    if ((*mwi).dwStyle & MCIWNDF_SHOWALL) == 0 {
        return;
    }

    if ((*mwi).dwStyle & MCIWNDF_SHOWNAME) != 0 && !(*mwi).lpName.is_null() {
        lstrcpyW(buffer.as_mut_ptr(), (*mwi).lpName);
    } else {
        *buffer.as_mut_ptr() = 0;
    }

    if ((*mwi).dwStyle & (MCIWNDF_SHOWPOS | MCIWNDF_SHOWMODE)) != 0 {
        static spaceW: [WCHAR; 2] = [0x0020u16, 0x0000];
        static l_braceW: [WCHAR; 2] = [0x0028u16, 0x0000];

        if *buffer.as_ptr() != 0 {
            lstrcatW(buffer.as_mut_ptr(), spaceW.as_ptr());
        }
        lstrcatW(buffer.as_mut_ptr(), l_braceW.as_ptr());
    }

    if ((*mwi).dwStyle & MCIWNDF_SHOWPOS) != 0 {
        let mut posW: [WCHAR; 64] = [0; 64];

        posW[0] = 0;
        SendMessageW((*mwi).hWnd, MCIWNDM_GETPOSITIONW, 64, posW.as_mut_ptr() as LPARAM);
        lstrcatW(buffer.as_mut_ptr(), posW.as_ptr());
    }

    if ((*mwi).dwStyle & (MCIWNDF_SHOWPOS | MCIWNDF_SHOWMODE)) == (MCIWNDF_SHOWPOS | MCIWNDF_SHOWMODE) {
        static dashW: [WCHAR; 4] = [0x0020u16, 0x002D, 0x0020, 0x0000];
        lstrcatW(buffer.as_mut_ptr(), dashW.as_ptr());
    }

    if ((*mwi).dwStyle & MCIWNDF_SHOWMODE) != 0 {
        let mut modeW: [WCHAR; 64] = [0; 64];

        modeW[0] = 0;
        SendMessageW((*mwi).hWnd, MCIWNDM_GETMODEW, 64, modeW.as_mut_ptr() as LPARAM);
        lstrcatW(buffer.as_mut_ptr(), modeW.as_ptr());
    }

    if ((*mwi).dwStyle & (MCIWNDF_SHOWPOS | MCIWNDF_SHOWMODE)) != 0 {
        static r_braceW: [WCHAR; 2] = [0x0029u16, 0x0000];
        lstrcatW(buffer.as_mut_ptr(), r_braceW.as_ptr());
    }

    SetWindowTextW((*mwi).hWnd, buffer.as_ptr());
}

unsafe extern "C" fn MCIWND_Create(hWnd: HWND, cs: LPCREATESTRUCTW) -> LRESULT {
    let mut hChld: HWND;
    let mut mwi: *mut MCIWndInfo;
    static buttonW: [u16; 7] = [0x0062u16, 0x0075, 0x0074, 0x0074, 0x006F, 0x006E, 0x0000];

    mwi = calloc(1 as size_t, core::mem::size_of::<MCIWndInfo>() as size_t) as *mut MCIWndInfo;
    if mwi.is_null() {
        return -(1 as LRESULT);
    }

    SetWindowLongPtrW(hWnd, 0 as ::core::ffi::c_int, mwi as LPARAM);

    (*mwi).dwStyle = (*cs).style as DWORD;
    /* There is no need to show stats if there is no caption */
    if ((*mwi).dwStyle & (WS_CAPTION as DWORD)) != (WS_CAPTION as DWORD) {
        (*mwi).dwStyle &= !(MCIWNDF_SHOWALL as DWORD);
    }

    (*mwi).hWnd = hWnd;
    (*mwi).hwndOwner = (*cs).hwndParent;
    (*mwi).active_timer = 500 as WORD;
    (*mwi).inactive_timer = 2000 as WORD;
    (*mwi).mode = MCI_MODE_NOT_READY as UINT;
    (*mwi).position = -(1 as LONG);
    (*mwi).zoom = 100 as ::core::ffi::c_int;

    if ((*mwi).dwStyle & (MCIWNDF_NOMENU as DWORD)) == 0 {
        static menuW: [u16; 5] = [0x004Du16, 0x0065, 0x006E, 0x0075, 0x0000];

        hChld = CreateWindowExW(
            0 as DWORD,
            core::ptr::addr_of!(buttonW) as *const u16 as LPCWSTR,
            core::ptr::addr_of!(menuW) as *const u16 as LPCWSTR,
            (WS_CHILD | WS_VISIBLE) as DWORD,
            32 as ::core::ffi::c_int,
            (*cs).cy,
            32 as ::core::ffi::c_int,
            32 as ::core::ffi::c_int,
            hWnd,
            CTL_MENU as HMENU,
            (*cs).hInstance,
            0 as LPVOID,
        );
    }

    if ((*mwi).dwStyle & (MCIWNDF_NOPLAYBAR as DWORD)) == 0 {
        let mut init: INITCOMMONCONTROLSEX = core::mem::zeroed::<INITCOMMONCONTROLSEX>();
        static playW: [u16; 5] = [0x0050u16, 0x006C, 0x0061, 0x0079, 0x0000];

        /* adding the other elements: play/stop button, menu button, status */
        hChld = CreateWindowExW(
            0 as DWORD,
            core::ptr::addr_of!(buttonW) as *const u16 as LPCWSTR,
            core::ptr::addr_of!(playW) as *const u16 as LPCWSTR,
            (WS_CHILD | WS_VISIBLE) as DWORD,
            0 as ::core::ffi::c_int,
            (*cs).cy,
            32 as ::core::ffi::c_int,
            32 as ::core::ffi::c_int,
            hWnd,
            CTL_PLAYSTOP as HMENU,
            (*cs).hInstance,
            0 as LPVOID,
        );

        init.dwSize = core::mem::size_of::<INITCOMMONCONTROLSEX>() as DWORD;
        init.dwICC = ICC_BAR_CLASSES as DWORD;
        InitCommonControlsEx(core::ptr::addr_of_mut!(init));

        hChld = CreateWindowExW(
            0 as DWORD,
            (TRACKBAR_CLASSW).as_ptr() as LPCWSTR,
            core::ptr::null_mut(),
            (WS_CHILD | WS_VISIBLE) as DWORD,
            64 as ::core::ffi::c_int,
            (*cs).cy,
            (*cs).cx - 64 as ::core::ffi::c_int,
            32 as ::core::ffi::c_int,
            hWnd,
            CTL_TRACKBAR as HMENU,
            (*cs).hInstance,
            0 as LPVOID,
        );
    }

    /* This sets the default window size */
    SendMessageW(hWnd, MCI_CLOSE as UINT, 0 as WPARAM, 0 as LPARAM);

    if !(*cs).lpCreateParams.is_null() {
        let mut lParam: LPARAM;

        /* MCI wnd class is prepared to be embedded as an MDI child window */
        if ((*cs).dwExStyle & (WS_EX_MDICHILD as DWORD)) != 0 {
            let mdics: *mut MDICREATESTRUCTW = (*cs).lpCreateParams as *mut MDICREATESTRUCTW;
            lParam = (*mdics).lParam;
        } else {
            lParam = (*cs).lpCreateParams as LPARAM;
        }

        /* If it's our internal window name, we are being called from MCIWndCreateA/W,
         * so file name is a unicode string */
        if lstrcmpW((*cs).lpszName, core::ptr::addr_of!(mciWndNameW) as *const u16 as LPCWSTR) == 0 {
            SendMessageW(hWnd, MCIWNDM_OPENW as UINT, 0 as WPARAM, lParam);
        } else {
            /* Otherwise let's try to figure out what string format is used */
            let mut parent: HWND = (*cs).hwndParent;
            if parent.is_null() {
                parent = GetWindow(hWnd, GW_OWNER as UINT);
            }

            SendMessageW(
                hWnd,
                (if IsWindowUnicode(parent) != 0 {
                    MCIWNDM_OPENW
                } else {
                    MCIWNDM_OPENA
                }) as UINT,
                0 as WPARAM,
                lParam,
            );
        }
    }

    return 0 as LRESULT;
}

unsafe extern "C" fn MCIWND_ToggleState(mwi: *mut MCIWndInfo) {
    match SendMessageW(
        (*mwi).hWnd,
        MCIWNDM_GETMODEW,
        0,
        0,
    ) {
        __c if __c == MCI_MODE_NOT_READY as _ || __c == MCI_MODE_RECORD as _ || __c == MCI_MODE_SEEK as _ || __c == MCI_MODE_OPEN as _ => {
            TRACE!("Cannot do much...\n");
        }
        __c if __c == MCI_MODE_PAUSE as _ => {
            SendMessageW(
                (*mwi).hWnd,
                MCI_RESUME,
                0,
                0,
            );
        }
        __c if __c == MCI_MODE_PLAY as _ => {
            SendMessageW(
                (*mwi).hWnd,
                MCI_PAUSE,
                0,
                0,
            );
        }
        __c if __c == MCI_MODE_STOP as _ => {
            SendMessageW(
                (*mwi).hWnd,
                MCI_STOP,
                0,
                0,
            );
        }
        _ => {}
    }
}

unsafe extern "C" fn MCIWND_Command(mwi: *mut MCIWndInfo, wParam: WPARAM, lParam: LPARAM) -> LRESULT {
    match LOWORD!(wParam) as i32 {
        CTL_PLAYSTOP => { MCIWND_ToggleState(mwi); }
        CTL_MENU | CTL_TRACKBAR | _ => {
            FIXME!("support for command %04x not implement yet\n", LOWORD!(wParam) as ::core::ffi::c_uint);
        }
    }
    return 0 as LRESULT;
}

unsafe extern "C" fn MCIWND_notify_media(mwi: *mut MCIWndInfo) {
    if (*mwi).dwStyle & (MCIWNDF_NOTIFYMEDIAA | MCIWNDF_NOTIFYMEDIAW) as DWORD != 0 {
        if (*mwi).lpName.is_null() {
            static mut empty_str: [WCHAR; 1] = [0; 1];
            SendMessageW(
                (*mwi).hwndOwner,
                MCIWNDM_NOTIFYMEDIA as UINT,
                (*mwi).hWnd as WPARAM,
                core::ptr::addr_of!(empty_str) as *const WCHAR as LPARAM,
            );
        } else if (*mwi).dwStyle & MCIWNDF_NOTIFYANSI as DWORD != 0 {
            let mut ansi_name: *mut ::core::ffi::c_char =
                ::core::ptr::null_mut::<::core::ffi::c_char>();
            let mut len: ::core::ffi::c_int = 0;

            len = WideCharToMultiByte(
                CP_ACP as UINT,
                0 as DWORD,
                (*mwi).lpName as LPCWSTR,
                -(1 as ::core::ffi::c_int),
                ::core::ptr::null_mut::<CHAR>(),
                0 as ::core::ffi::c_int,
                ::core::ptr::null::<CHAR>(),
                ::core::ptr::null_mut::<BOOL>(),
            );
            ansi_name = malloc(len as usize) as *mut ::core::ffi::c_char;
            WideCharToMultiByte(
                CP_ACP as UINT,
                0 as DWORD,
                (*mwi).lpName as LPCWSTR,
                -(1 as ::core::ffi::c_int),
                ansi_name as LPSTR,
                len,
                ::core::ptr::null::<CHAR>(),
                ::core::ptr::null_mut::<BOOL>(),
            );

            SendMessageW(
                (*mwi).hwndOwner,
                MCIWNDM_NOTIFYMEDIA as UINT,
                (*mwi).hWnd as WPARAM,
                ansi_name as LPARAM,
            );

            free(ansi_name as *mut ::core::ffi::c_void);
        } else {
            SendMessageW(
                (*mwi).hwndOwner,
                MCIWNDM_NOTIFYMEDIA as UINT,
                (*mwi).hWnd as WPARAM,
                (*mwi).lpName as LPARAM,
            );
        }
    }
}

unsafe extern "C" fn mci_generic_command(mwi: *mut MCIWndInfo, cmd: UINT) -> MCIERROR {
    let mut mci_generic: MCI_GENERIC_PARMS = core::mem::zeroed();

    mci_generic.dwCallback = 0 as DWORD_PTR;
    (*mwi).lasterror = mciSendCommandW(
        (*mwi).mci,
        cmd,
        0 as DWORD_PTR,
        core::ptr::addr_of_mut!(mci_generic) as DWORD_PTR,
    );

    if (*mwi).lasterror != 0 {
        return (*mwi).lasterror;
    }

    MCIWND_notify_mode(mwi);
    MCIWND_UpdateState(mwi);
    return 0 as MCIERROR;
}

unsafe extern "C" fn mci_get_devcaps(mwi: *mut MCIWndInfo, cap: UINT) -> LRESULT {
    let mut mci_devcaps: MCI_GETDEVCAPS_PARMS = tagMCI_GETDEVCAPS_PARMS {
        dwCallback: 0,
        dwReturn: 0,
        dwItem: 0,
    };
    mci_devcaps.dwItem = cap as DWORD;
    (*mwi).lasterror = mciSendCommandW(
        (*mwi).mci,
        MCI_GETDEVCAPS,
        (MCI_GETDEVCAPS_ITEM) as DWORD_PTR,
        core::ptr::addr_of_mut!(mci_devcaps) as DWORD_PTR,
    );
    if (*mwi).lasterror != 0 {
        return 0;
    }

    return mci_devcaps.dwReturn as LRESULT;
}

unsafe extern "C" fn MCIWND_KeyDown(mut mwi: *mut MCIWndInfo, mut key: UINT) -> LRESULT {
    match key {
        VK_ESCAPE => {
            SendMessageW((*mwi).hWnd, MCI_STOP, 0, 0);
            return 0;
        }
        _ => return 0,
    }
}

unsafe extern "system" fn MCIWndProc(hWnd: HWND, wMsg: UINT, wParam: WPARAM, mut lParam: LPARAM) -> LRESULT {
    let mut current_block: u8 = 0;

    let mut mwi: *mut MCIWndInfo = GetWindowLongPtrW(hWnd, 0) as *mut MCIWndInfo;
    if mwi.is_null() && wMsg != WM_CREATE {
        return DefWindowProcW(hWnd, wMsg, wParam, lParam);
    }

    match wMsg {
        WM_CREATE => {
            MCIWND_Create(hWnd, lParam as LPCREATESTRUCTW);
        }

        WM_DESTROY => {
            if (*mwi).uTimer != 0 {
                KillTimer(hWnd, (*mwi).uTimer as _);
            }

            if (*mwi).mci != 0 {
                SendMessageW(hWnd, MCI_CLOSE, 0, 0);
            }

            free((mwi).cast());

            DestroyWindow(GetDlgItem(hWnd, CTL_MENU));
            DestroyWindow(GetDlgItem(hWnd, CTL_PLAYSTOP));
            DestroyWindow(GetDlgItem(hWnd, CTL_TRACKBAR));
        }

        WM_PAINT => {
            let mut mci_update: MCI_DGV_UPDATE_PARMS = core::mem::zeroed();
            let mut ps: PAINTSTRUCT = core::mem::zeroed();

            mci_update.hDC = if wParam != 0 {
                wParam as HDC
            } else {
                BeginPaint(hWnd, core::ptr::addr_of_mut!(ps))
            };

            mciSendCommandW(
                (*mwi).mci,
                MCI_UPDATE,
                (MCI_DGV_UPDATE_HDC | MCI_DGV_UPDATE_PAINT) as DWORD_PTR,
                core::ptr::addr_of_mut!(mci_update) as DWORD_PTR,
            );

            if wParam == 0 {
                EndPaint(hWnd, core::ptr::addr_of_mut!(ps));
            }
            return 1 as LRESULT;
        }

        WM_COMMAND => {
            return MCIWND_Command(mwi, wParam, lParam) as LRESULT;
        }

        WM_KEYDOWN => {
            return MCIWND_KeyDown(mwi, (wParam) as UINT) as LRESULT;
        }

        WM_NCACTIVATE => {
            if (*mwi).uTimer != 0 {
                KillTimer(hWnd, (*mwi).uTimer as _);
                (*mwi).uTimer = SetTimer(
                    hWnd,
                    1,
                    (if wParam != 0 { (*mwi).active_timer } else { (*mwi).inactive_timer }) as _,
                    None,
                ) as _;
            }
        }

        WM_TIMER => {
            MCIWND_UpdateState(mwi);
            return 0 as LRESULT;
        }

        WM_SIZE => {
            SetWindowPos(
                GetDlgItem(hWnd, CTL_PLAYSTOP),
                core::ptr::null_mut(),
                0,
                (HIWORD!(lParam) as c_int) - 32,
                0,
                0,
                SWP_NOSIZE | SWP_NOACTIVATE,
            );
            SetWindowPos(
                GetDlgItem(hWnd, CTL_MENU),
                core::ptr::null_mut(),
                32,
                (HIWORD!(lParam) as c_int) - 32,
                0,
                0,
                SWP_NOSIZE | SWP_NOACTIVATE,
            );
            SetWindowPos(
                GetDlgItem(hWnd, CTL_TRACKBAR),
                core::ptr::null_mut(),
                64,
                (HIWORD!(lParam) as c_int) - 32,
                (LOWORD!(lParam) as c_int) - 64,
                32,
                SWP_NOACTIVATE,
            );

            if ((*mwi).dwStyle & MCIWNDF_NOAUTOSIZEMOVIE) == 0 {
                let mut rc: RECT = core::mem::zeroed();

                rc.top = 0 as LONG;
                rc.left = rc.top;
                rc.right = LOWORD!(lParam) as LONG;
                rc.bottom = HIWORD!(lParam) as LONG;
                if ((*mwi).dwStyle & MCIWNDF_NOPLAYBAR) == 0 {
                    rc.bottom -= 32 as LONG; /* subtract the height of the playbar */
                }
                SendMessageW(
                    hWnd,
                    MCIWNDM_PUT_DEST,
                    0,
                    core::ptr::addr_of_mut!(rc) as LPARAM,
                );
            }
            MCIWND_notify_size(mwi);
        }

        MM_MCINOTIFY => {
            MCIWND_notify_mode(mwi);
            MCIWND_UpdateState(mwi);
            return 0 as LRESULT;
        }

        MCIWNDM_OPENA => {
            let mut nameW: _UNICODE_STRING = core::mem::zeroed();

            RtlCreateUnicodeStringFromAsciiz(core::ptr::addr_of_mut!(nameW), lParam as LPCSTR);
            lParam = nameW.Buffer as LPARAM;
            current_block = 1; /* fall through */
        }
        MCIWNDM_OPENW => {
            current_block = 1;
        }

        MCIWNDM_GETDEVICEID => {
            TRACE!("MCIWNDM_GETDEVICEID\n");
            return (*mwi).mci as LRESULT;
        }

        MCIWNDM_GETALIAS => {
            TRACE!("MCIWNDM_GETALIAS\n");
            return (*mwi).alias as LRESULT;
        }

        MCIWNDM_GET_SOURCE => {
            let mut mci_rect: MCI_DGV_RECT_PARMS = core::mem::zeroed();

            (*mwi).lasterror = mciSendCommandW(
                (*mwi).mci,
                MCI_WHERE,
                (MCI_DGV_WHERE_SOURCE) as DWORD_PTR,
                core::ptr::addr_of_mut!(mci_rect) as DWORD_PTR,
            );
            if (*mwi).lasterror != 0 {
                MCIWND_notify_error(mwi);
                return (*mwi).lasterror as LRESULT;
            }
            *(lParam as *mut RECT) = mci_rect.rc;
            return 0 as LRESULT;
        }

        MCIWNDM_GET_DEST => {
            let mut mci_rect: MCI_DGV_RECT_PARMS = core::mem::zeroed();

            (*mwi).lasterror = mciSendCommandW(
                (*mwi).mci,
                MCI_WHERE,
                (MCI_DGV_WHERE_DESTINATION) as DWORD_PTR,
                core::ptr::addr_of_mut!(mci_rect) as DWORD_PTR,
            );
            if (*mwi).lasterror != 0 {
                MCIWND_notify_error(mwi);
                return (*mwi).lasterror as LRESULT;
            }
            *(lParam as *mut RECT) = mci_rect.rc;
            return 0 as LRESULT;
        }

        MCIWNDM_PUT_SOURCE => {
            let mut mci_put: MCI_DGV_PUT_PARMS = core::mem::zeroed();

            mci_put.rc = *(lParam as *mut RECT);
            (*mwi).lasterror = mciSendCommandW(
                (*mwi).mci,
                MCI_PUT,
                (MCI_DGV_PUT_SOURCE) as DWORD_PTR,
                core::ptr::addr_of_mut!(mci_put) as DWORD_PTR,
            );
            if (*mwi).lasterror != 0 {
                MCIWND_notify_error(mwi);
                return (*mwi).lasterror as LRESULT;
            }
            return 0 as LRESULT;
        }

        MCIWNDM_PUT_DEST => {
            let mut mci_put: MCI_DGV_PUT_PARMS = core::mem::zeroed();

            mci_put.rc = *(lParam as *mut RECT);
            (*mwi).lasterror = mciSendCommandW(
                (*mwi).mci,
                MCI_PUT,
                (MCI_DGV_PUT_DESTINATION | MCI_DGV_RECT) as DWORD_PTR,
                core::ptr::addr_of_mut!(mci_put) as DWORD_PTR,
            );
            if (*mwi).lasterror != 0 {
                MCIWND_notify_error(mwi);
                return (*mwi).lasterror as LRESULT;
            }
            return 0 as LRESULT;
        }

        MCIWNDM_GETLENGTH => {
            let mut mci_status: MCI_STATUS_PARMS = core::mem::zeroed();

            mci_status.dwItem = MCI_STATUS_LENGTH;
            (*mwi).lasterror = mciSendCommandW(
                (*mwi).mci,
                MCI_STATUS,
                (MCI_STATUS_ITEM) as DWORD_PTR,
                core::ptr::addr_of_mut!(mci_status) as DWORD_PTR,
            );
            if (*mwi).lasterror != 0 {
                MCIWND_notify_error(mwi);
                return 0 as LRESULT;
            }
            return mci_status.dwReturn as LRESULT;
        }

        MCIWNDM_GETSTART => {
            let mut mci_status: MCI_STATUS_PARMS = core::mem::zeroed();

            mci_status.dwItem = MCI_STATUS_POSITION;
            (*mwi).lasterror = mciSendCommandW(
                (*mwi).mci,
                MCI_STATUS,
                (MCI_STATUS_ITEM | MCI_STATUS_START) as DWORD_PTR,
                core::ptr::addr_of_mut!(mci_status) as DWORD_PTR,
            );
            if (*mwi).lasterror != 0 {
                MCIWND_notify_error(mwi);
                return 0 as LRESULT;
            }
            return mci_status.dwReturn as LRESULT;
        }

        MCIWNDM_GETEND => {
            let mut start: LRESULT;
            let mut length: LRESULT;

            start = SendMessageW(hWnd, MCIWNDM_GETSTART, 0, 0);
            length = SendMessageW(hWnd, MCIWNDM_GETLENGTH, 0, 0);
            return start + length;
        }

        MCIWNDM_GETPOSITIONA | MCIWNDM_GETPOSITIONW => {
            let mut mci_status: MCI_STATUS_PARMS = core::mem::zeroed();

            /* get position string if requested */
            if wParam != 0 && lParam != 0 {
                if wMsg == MCIWNDM_GETPOSITIONA {
                    let mut cmd: [core::ffi::c_char; 64] = [0; 64];

                    wsprintfA(
                        core::ptr::addr_of_mut!(cmd) as LPSTR,
                        b"status %d position\0".as_ptr() as LPCSTR,
                        (*mwi).alias,
                    );
                    (*mwi).lasterror = mciSendStringA(
                        core::ptr::addr_of_mut!(cmd) as LPCSTR,
                        lParam as LPSTR,
                        wParam as UINT,
                        core::ptr::null_mut(),
                    );
                } else {
                    let mut cmdW: [WCHAR; 64] = [0; 64];
                    static formatW: [u16; 19] = [
    0x0073u16, 0x0074, 0x0061, 0x0074, 0x0075, 0x0073, 0x0020, 0x0025, 0x0064, 0x0020,
    0x0070, 0x006F, 0x0073, 0x0069, 0x0074, 0x0069, 0x006F, 0x006E, 0x0000,
];

                    wsprintfW(
                        core::ptr::addr_of_mut!(cmdW) as LPWSTR,
                        core::ptr::addr_of!(formatW) as LPCWSTR,
                        (*mwi).alias,
                    );
                    (*mwi).lasterror = mciSendStringW(
                        core::ptr::addr_of_mut!(cmdW) as LPCWSTR,
                        lParam as LPWSTR,
                        wParam as UINT,
                        core::ptr::null_mut(),
                    );
                }

                if (*mwi).lasterror != 0 {
                    return 0 as LRESULT;
                }
            }

            mci_status.dwItem = MCI_STATUS_POSITION;
            (*mwi).lasterror = mciSendCommandW(
                (*mwi).mci,
                MCI_STATUS,
                (MCI_STATUS_ITEM) as DWORD_PTR,
                core::ptr::addr_of_mut!(mci_status) as DWORD_PTR,
            );
            if (*mwi).lasterror != 0 {
                return 0 as LRESULT;
            }

            return mci_status.dwReturn as LRESULT;
        }

        MCIWNDM_GETMODEA | MCIWNDM_GETMODEW => {
            let mut mci_status: MCI_STATUS_PARMS = core::mem::zeroed();

            if (*mwi).mci == 0 {
                return MCI_MODE_NOT_READY as LRESULT;
            }

            /* get mode string if requested */
            if wParam != 0 && lParam != 0 {
                if wMsg == MCIWNDM_GETMODEA {
                    let mut cmd: [core::ffi::c_char; 64] = [0; 64];

                    wsprintfA(
                        core::ptr::addr_of_mut!(cmd) as LPSTR,
                        b"status %d mode\0".as_ptr() as LPCSTR,
                        (*mwi).alias,
                    );
                    (*mwi).lasterror = mciSendStringA(
                        core::ptr::addr_of_mut!(cmd) as LPCSTR,
                        lParam as LPSTR,
                        wParam as UINT,
                        core::ptr::null_mut(),
                    );
                } else {
                    let mut cmdW: [WCHAR; 64] = [0; 64];
                    static formatW: [u16; 15] = [
    0x0073u16, 0x0074, 0x0061, 0x0074, 0x0075, 0x0073, 0x0020, 0x0025, 0x0064, 0x0020,
    0x006D, 0x006F, 0x0064, 0x0065, 0x0000,
];

                    wsprintfW(
                        core::ptr::addr_of_mut!(cmdW) as LPWSTR,
                        core::ptr::addr_of!(formatW) as LPCWSTR,
                        (*mwi).alias,
                    );
                    (*mwi).lasterror = mciSendStringW(
                        core::ptr::addr_of_mut!(cmdW) as LPCWSTR,
                        lParam as LPWSTR,
                        wParam as UINT,
                        core::ptr::null_mut(),
                    );
                }

                if (*mwi).lasterror != 0 {
                    return MCI_MODE_NOT_READY as LRESULT;
                }
            }

            mci_status.dwItem = MCI_STATUS_MODE;
            (*mwi).lasterror = mciSendCommandW(
                (*mwi).mci,
                MCI_STATUS,
                (MCI_STATUS_ITEM) as DWORD_PTR,
                core::ptr::addr_of_mut!(mci_status) as DWORD_PTR,
            );
            if (*mwi).lasterror != 0 {
                return MCI_MODE_NOT_READY as LRESULT;
            }

            return mci_status.dwReturn as LRESULT;
        }

        MCIWNDM_PLAYFROM => {
            let mut mci_play: MCI_PLAY_PARMS = core::mem::zeroed();

            mci_play.dwCallback = hWnd as DWORD_PTR;
            mci_play.dwFrom = lParam as DWORD;
            (*mwi).lasterror = mciSendCommandW(
                (*mwi).mci,
                MCI_PLAY,
                (MCI_FROM | MCI_NOTIFY) as DWORD_PTR,
                core::ptr::addr_of_mut!(mci_play) as DWORD_PTR,
            );
            if (*mwi).lasterror != 0 {
                MCIWND_notify_error(mwi);
                return (*mwi).lasterror as LRESULT;
            }

            MCIWND_notify_mode(mwi);
            MCIWND_UpdateState(mwi);
            return 0 as LRESULT;
        }

        MCIWNDM_PLAYTO => {
            let mut mci_play: MCI_PLAY_PARMS = core::mem::zeroed();

            mci_play.dwCallback = hWnd as DWORD_PTR;
            mci_play.dwTo = lParam as DWORD;
            (*mwi).lasterror = mciSendCommandW(
                (*mwi).mci,
                MCI_PLAY,
                (MCI_TO | MCI_NOTIFY) as DWORD_PTR,
                core::ptr::addr_of_mut!(mci_play) as DWORD_PTR,
            );
            if (*mwi).lasterror != 0 {
                MCIWND_notify_error(mwi);
                return (*mwi).lasterror as LRESULT;
            }

            MCIWND_notify_mode(mwi);
            MCIWND_UpdateState(mwi);
            return 0 as LRESULT;
        }

        MCIWNDM_PLAYREVERSE => {
            let mut mci_play: MCI_PLAY_PARMS = core::mem::zeroed();
            let mut flags: DWORD = MCI_NOTIFY as DWORD;

            mci_play.dwCallback = hWnd as DWORD_PTR;
            mci_play.dwFrom = lParam as DWORD;
            match (*mwi).dev_type {
                MCI_DEVTYPE_DIGITAL_VIDEO => {
                    flags |= MCI_DGV_PLAY_REVERSE as DWORD;
                }
                // No VCR arm: the C's is under `#ifdef MCI_VCR_PLAY_REVERSE`, which no header
                // defines, so a VCR takes the default (ANIMATION) arm there too.
                MCI_DEVTYPE_VIDEODISC => {
                    flags |= MCI_VD_PLAY_REVERSE as DWORD;
                }
                _ => {  // C: `default: case MCI_DEVTYPE_ANIMATION:`
                    flags |= MCI_ANIM_PLAY_REVERSE as DWORD;
                }
            }
            (*mwi).lasterror = mciSendCommandW(
                (*mwi).mci,
                MCI_PLAY,
                (flags) as DWORD_PTR,
                core::ptr::addr_of_mut!(mci_play) as DWORD_PTR,
            );
            if (*mwi).lasterror != 0 {
                MCIWND_notify_error(mwi);
                return (*mwi).lasterror as LRESULT;
            }

            MCIWND_notify_mode(mwi);
            MCIWND_UpdateState(mwi);
            return 0 as LRESULT;
        }

        MCIWNDM_GETERRORA => {
            mciGetErrorStringA((*mwi).lasterror, lParam as LPSTR, wParam as _);
            return (*mwi).lasterror as LRESULT;
        }

        MCIWNDM_GETERRORW => {
            mciGetErrorStringW((*mwi).lasterror, lParam as LPWSTR, wParam as _);
            return (*mwi).lasterror as LRESULT;
        }

        MCIWNDM_SETOWNER => {
            TRACE!("MCIWNDM_SETOWNER %p\n", wParam as HWND);
            (*mwi).hwndOwner = wParam as HWND;
            return 0 as LRESULT;
        }

        MCIWNDM_SENDSTRINGA => {
            let mut stringW: _UNICODE_STRING = core::mem::zeroed();

            RtlCreateUnicodeStringFromAsciiz(core::ptr::addr_of_mut!(stringW), lParam as LPCSTR);
            lParam = stringW.Buffer as LPARAM;
            current_block = 2; /* fall through */
        }
        MCIWNDM_SENDSTRINGW => {
            current_block = 2;
        }

        MCIWNDM_RETURNSTRINGA => {
            WideCharToMultiByte(
                CP_ACP,
                0,
                core::ptr::addr_of_mut!((*mwi).return_string) as _,
                -(1),
                lParam as LPSTR,
                wParam as _,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
            );
            return (*mwi).lasterror as LRESULT;
        }

        MCIWNDM_RETURNSTRINGW => {
            lstrcpynW(
                lParam as LPWSTR,
                core::ptr::addr_of_mut!((*mwi).return_string) as LPWSTR,
                wParam as _,
            );
            return (*mwi).lasterror as LRESULT;
        }

        MCIWNDM_SETTIMERS => {
            TRACE!("MCIWNDM_SETTIMERS active %d ms, inactive %d ms\n", wParam as c_int, lParam as c_int);
            (*mwi).active_timer = wParam as WORD;
            (*mwi).inactive_timer = lParam as WORD;
            return 0 as LRESULT;
        }

        MCIWNDM_SETACTIVETIMER => {
            TRACE!("MCIWNDM_SETACTIVETIMER %d ms\n", wParam as c_int);
            (*mwi).active_timer = wParam as WORD;
            return 0 as LRESULT;
        }

        MCIWNDM_SETINACTIVETIMER => {
            TRACE!("MCIWNDM_SETINACTIVETIMER %d ms\n", wParam as c_int);
            (*mwi).inactive_timer = wParam as WORD;
            return 0 as LRESULT;
        }

        MCIWNDM_GETACTIVETIMER => {
            TRACE!("MCIWNDM_GETACTIVETIMER: %d ms\n", (*mwi).active_timer as c_int);
            return (*mwi).active_timer as LRESULT;
        }

        MCIWNDM_GETINACTIVETIMER => {
            TRACE!("MCIWNDM_GETINACTIVETIMER: %d ms\n", (*mwi).inactive_timer as c_int);
            return (*mwi).inactive_timer as LRESULT;
        }

        MCIWNDM_CHANGESTYLES => {
            TRACE!("MCIWNDM_CHANGESTYLES mask %08Ix, set %08Ix\n", wParam, lParam);
            /* FIXME: update the visual window state as well:
             * add/remove trackbar, autosize, etc.
             */
            (*mwi).dwStyle &= !(wParam as DWORD);
            (*mwi).dwStyle |= (lParam as DWORD) & (wParam as DWORD);
            return 0 as LRESULT;
        }

        MCIWNDM_GETSTYLES => {
            TRACE!("MCIWNDM_GETSTYLES: %08lx\n", (*mwi).dwStyle & 0xffff);
            return ((*mwi).dwStyle & 0xffff) as LRESULT;
        }

        MCIWNDM_GETDEVICEA => {
            let mut len: c_int = 0 as c_int;
            let mut str: *mut c_char = lParam as *mut c_char;
            let mut mci_sysinfo: MCI_SYSINFO_PARMSA = core::mem::zeroed();

            mci_sysinfo.lpstrReturn = str as LPSTR;
            mci_sysinfo.dwRetSize = wParam as DWORD;
            (*mwi).lasterror = mciSendCommandA(
                (*mwi).mci,
                MCI_SYSINFO,
                (MCI_SYSINFO_INSTALLNAME) as DWORD_PTR,
                core::ptr::addr_of_mut!(mci_sysinfo) as DWORD_PTR,
            );
            while (len as WPARAM) < wParam && *str.offset(len as isize) != 0 {
                len += 1;
            }
            return 0 as LRESULT;
        }

        MCIWNDM_GETDEVICEW => {
            let mut len: c_int = 0 as c_int;
            let mut str: *mut WCHAR = lParam as *mut WCHAR;
            let mut mci_sysinfo: MCI_SYSINFO_PARMSW = core::mem::zeroed();

            mci_sysinfo.lpstrReturn = str as LPWSTR;
            mci_sysinfo.dwRetSize = wParam as DWORD;
            (*mwi).lasterror = mciSendCommandW(
                (*mwi).mci,
                MCI_SYSINFO,
                (MCI_SYSINFO_INSTALLNAME) as DWORD_PTR,
                core::ptr::addr_of_mut!(mci_sysinfo) as DWORD_PTR,
            );
            while (len as WPARAM) < wParam && *str.offset(len as isize) != 0 {
                len += 1;
            }
            return 0 as LRESULT;
        }

        MCIWNDM_VALIDATEMEDIA => {
            TRACE!("MCIWNDM_VALIDATEMEDIA\n");
            if (*mwi).mci != 0 {
                SendMessageW(hWnd, MCIWNDM_GETSTART, 0, 0);
                SendMessageW(hWnd, MCIWNDM_GETLENGTH, 0, 0);
            }
            return 0 as LRESULT;
        }

        MCIWNDM_GETFILENAMEA => {
            TRACE!("MCIWNDM_GETFILENAMEA: %s\n", debugstr_w((*mwi).lpName));
            if !(*mwi).lpName.is_null() {
                WideCharToMultiByte(
                    CP_ACP,
                    0,
                    (*mwi).lpName,
                    -(1),
                    lParam as LPSTR,
                    wParam as _,
                    core::ptr::null_mut(),
                    core::ptr::null_mut(),
                );
            }
            return 0 as LRESULT;
        }

        MCIWNDM_GETFILENAMEW => {
            TRACE!("MCIWNDM_GETFILENAMEW: %s\n", debugstr_w((*mwi).lpName));
            if !(*mwi).lpName.is_null() {
                lstrcpynW(lParam as LPWSTR, (*mwi).lpName, wParam as _);
            }
            return 0 as LRESULT;
        }

        MCIWNDM_GETTIMEFORMATA | MCIWNDM_GETTIMEFORMATW => {
            let mut mci_status: MCI_STATUS_PARMS = core::mem::zeroed();

            /* get format string if requested */
            if wParam != 0 && lParam != 0 {
                if wMsg == MCIWNDM_GETTIMEFORMATA {
                    let mut cmd: [core::ffi::c_char; 64] = [0; 64];

                    wsprintfA(
                        core::ptr::addr_of_mut!(cmd) as LPSTR,
                        b"status %d time format\0".as_ptr() as LPCSTR,
                        (*mwi).alias,
                    );
                    (*mwi).lasterror = mciSendStringA(
                        core::ptr::addr_of_mut!(cmd) as LPCSTR,
                        lParam as LPSTR,
                        wParam as UINT,
                        core::ptr::null_mut(),
                    );
                    if (*mwi).lasterror != 0 {
                        return 0 as LRESULT;
                    }
                } else {
                    let mut cmdW: [WCHAR; 64] = [0; 64];
                    static formatW: [u16; 22] = [
    0x0073u16, 0x0074, 0x0061, 0x0074, 0x0075, 0x0073, 0x0020, 0x0025, 0x0064, 0x0020,
    0x0074, 0x0069, 0x006D, 0x0065, 0x0020, 0x0066, 0x006F, 0x0072, 0x006D, 0x0061,
    0x0074, 0x0000,
];

                    wsprintfW(
                        core::ptr::addr_of_mut!(cmdW) as LPWSTR,
                        core::ptr::addr_of!(formatW) as LPCWSTR,
                        (*mwi).alias,
                    );
                    (*mwi).lasterror = mciSendStringW(
                        core::ptr::addr_of_mut!(cmdW) as LPCWSTR,
                        lParam as LPWSTR,
                        wParam as UINT,
                        core::ptr::null_mut(),
                    );
                    if (*mwi).lasterror != 0 {
                        return 0 as LRESULT;
                    }
                }
            }

            mci_status.dwItem = MCI_STATUS_TIME_FORMAT as DWORD;
            (*mwi).lasterror = mciSendCommandW(
                (*mwi).mci,
                MCI_STATUS,
                (MCI_STATUS_ITEM) as DWORD_PTR,
                core::ptr::addr_of_mut!(mci_status) as DWORD_PTR,
            );
            if (*mwi).lasterror != 0 {
                return 0 as LRESULT;
            }

            return mci_status.dwReturn as LRESULT;
        }

        MCIWNDM_SETTIMEFORMATA => {
            let mut stringW: _UNICODE_STRING = core::mem::zeroed();

            RtlCreateUnicodeStringFromAsciiz(core::ptr::addr_of_mut!(stringW), lParam as LPCSTR);
            lParam = stringW.Buffer as LPARAM;
            current_block = 3; /* fall through */
        }
        MCIWNDM_SETTIMEFORMATW => {
            current_block = 3;
        }

        MCIWNDM_CAN_PLAY => {
            TRACE!("MCIWNDM_CAN_PLAY\n");
            if (*mwi).mci != 0 {
                return mci_get_devcaps(mwi, MCI_GETDEVCAPS_CAN_PLAY) as LRESULT;
            }
            return 0 as LRESULT;
        }

        MCIWNDM_CAN_RECORD => {
            TRACE!("MCIWNDM_CAN_RECORD\n");
            if (*mwi).mci != 0 {
                return mci_get_devcaps(mwi, MCI_GETDEVCAPS_CAN_RECORD) as LRESULT;
            }
            return 0 as LRESULT;
        }

        MCIWNDM_CAN_SAVE => {
            TRACE!("MCIWNDM_CAN_SAVE\n");
            if (*mwi).mci != 0 {
                return mci_get_devcaps(mwi, MCI_GETDEVCAPS_CAN_SAVE) as LRESULT;
            }
            return 0 as LRESULT;
        }

        MCIWNDM_CAN_EJECT => {
            TRACE!("MCIWNDM_CAN_EJECT\n");
            if (*mwi).mci != 0 {
                return mci_get_devcaps(mwi, MCI_GETDEVCAPS_CAN_EJECT) as LRESULT;
            }
            return 0 as LRESULT;
        }

        MCIWNDM_CAN_WINDOW => {
            TRACE!("MCIWNDM_CAN_WINDOW\n");
            match (*mwi).dev_type {
                MCI_DEVTYPE_ANIMATION | MCI_DEVTYPE_DIGITAL_VIDEO | MCI_DEVTYPE_OVERLAY => {
                    return 1 as LRESULT;
                }
                _ => {}
            }
            return 0 as LRESULT;
        }

        MCIWNDM_CAN_CONFIG => {
            TRACE!("MCIWNDM_CAN_CONFIG\n");
            if !(*mwi).hdrv.is_null() {
                return SendDriverMessage(
                    ((*mwi).hdrv).cast(),
                    DRV_QUERYCONFIGURE,
                    0,
                    0,
                ) as LRESULT;
            }
            return 0 as LRESULT;
        }

        MCIWNDM_SETZOOM => {
            TRACE!("MCIWNDM_SETZOOM %Id\n", lParam);
            (*mwi).zoom = lParam as c_int;

            if (*mwi).mci != 0 && ((*mwi).dwStyle & MCIWNDF_NOAUTOSIZEWINDOW) == 0 {
                let mut rc: RECT = core::mem::zeroed();

                rc.top = 0 as LONG;
                rc.left = rc.top;
                rc.right = MulDiv((*mwi).size.cx, (*mwi).zoom, 100) as LONG;
                rc.bottom = MulDiv((*mwi).size.cy, (*mwi).zoom, 100) as LONG;

                if ((*mwi).dwStyle & MCIWNDF_NOPLAYBAR) == 0 {
                    rc.bottom += 32 as LONG; /* add the height of the playbar */
                }
                AdjustWindowRect(
                    core::ptr::addr_of_mut!(rc),
                    GetWindowLongW(hWnd, GWL_STYLE) as _,
                    (FALSE) as BOOL,
                );
                SetWindowPos(
                    hWnd,
                    core::ptr::null_mut(),
                    0,
                    0,
                    (rc.right - rc.left) as _,
                    (rc.bottom - rc.top) as _,
                    SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
                );
            }
            return 0 as LRESULT;
        }

        MCIWNDM_GETZOOM => {
            TRACE!("MCIWNDM_GETZOOM: %d\n", (*mwi).zoom);
            return (*mwi).zoom as LRESULT;
        }

        MCIWNDM_EJECT => {
            let mut mci_set: MCI_SET_PARMS = core::mem::zeroed();

            mci_set.dwCallback = hWnd as DWORD_PTR;
            (*mwi).lasterror = mciSendCommandW(
                (*mwi).mci,
                MCI_SET,
                (MCI_SET_DOOR_OPEN | MCI_NOTIFY) as DWORD_PTR,
                core::ptr::addr_of_mut!(mci_set) as DWORD_PTR,
            );
            MCIWND_notify_mode(mwi);
            MCIWND_UpdateState(mwi);
            return (*mwi).lasterror as LRESULT;
        }

        MCIWNDM_SETVOLUME
        | MCIWNDM_GETVOLUME
        | MCIWNDM_SETSPEED
        | MCIWNDM_GETSPEED
        | MCIWNDM_SETREPEAT
        | MCIWNDM_GETREPEAT
        | MCIWNDM_REALIZE
        | MCIWNDM_GETPALETTE
        | MCIWNDM_SETPALETTE
        | MCIWNDM_NEWA
        | MCIWNDM_NEWW
        | MCIWNDM_PALETTEKICK
        | MCIWNDM_OPENINTERFACE => {
            FIXME!("support for MCIWNDM_ message WM_USER+%d not implemented\n", wMsg - WM_USER);
            return 0 as LRESULT;
        }

        MCI_PLAY => {
            let end: LRESULT = SendMessageW(hWnd, MCIWNDM_GETEND, 0, 0);
            return SendMessageW(hWnd, MCIWNDM_PLAYTO, 0, end) as LRESULT;
        }

        MCI_SEEK | MCI_STEP => {
            let mut mci_seek: MCI_SEEK_PARMS = core::mem::zeroed(); /* Layout is usable as MCI_XYZ_STEP_PARMS */
            let mut flags: DWORD = (if MCI_STEP == wMsg {
                0
            } else if MCIWND_START as LPARAM == lParam {
                MCI_SEEK_TO_START
            } else if MCIWND_END as LPARAM == lParam {
                MCI_SEEK_TO_END
            } else {
                MCI_TO
            }) as DWORD;

            mci_seek.dwTo = lParam as DWORD;
            (*mwi).lasterror = mciSendCommandW(
                (*mwi).mci,
                wMsg,
                (flags) as DWORD_PTR,
                core::ptr::addr_of_mut!(mci_seek) as DWORD_PTR,
            );
            if (*mwi).lasterror != 0 {
                MCIWND_notify_error(mwi);
                return (*mwi).lasterror as LRESULT;
            } else {
                /* update window to reflect the state */
                InvalidateRect(hWnd, core::ptr::null_mut(), (TRUE) as BOOL);
            }
            return 0 as LRESULT;
        }

        MCI_CLOSE => {
            let mut rc: RECT = core::mem::zeroed();
            let mut mci_generic: MCI_GENERIC_PARMS = core::mem::zeroed();

            if !(*mwi).hdrv.is_null() {
                CloseDriver(((*mwi).hdrv).cast(), 0, 0);
                (*mwi).hdrv = 0 as _;
            }

            if (*mwi).mci != 0 {
                mci_generic.dwCallback = 0 as DWORD_PTR;
                (*mwi).lasterror = mciSendCommandW(
                    (*mwi).mci,
                    MCI_CLOSE,
                    0,
                    core::ptr::addr_of_mut!(mci_generic) as DWORD_PTR,
                );
                (*mwi).mci = 0 as _;
            }

            (*mwi).mode = MCI_MODE_NOT_READY as _;
            (*mwi).position = (-(1)) as LONG;

            free((*mwi).lpName as _);
            (*mwi).lpName = core::ptr::null_mut();
            MCIWND_UpdateState(mwi);

            GetClientRect(hWnd, core::ptr::addr_of_mut!(rc));
            rc.bottom = rc.top;
            if ((*mwi).dwStyle & MCIWNDF_NOPLAYBAR) == 0 {
                rc.bottom += 32 as LONG; /* add the height of the playbar */
            }
            AdjustWindowRect(
                core::ptr::addr_of_mut!(rc),
                GetWindowLongW(hWnd, GWL_STYLE) as _,
                (FALSE) as BOOL,
            );
            SetWindowPos(
                hWnd,
                core::ptr::null_mut(),
                0,
                0,
                (rc.right - rc.left) as _,
                (rc.bottom - rc.top) as _,
                SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
            );

            MCIWND_notify_media(mwi);
            return 0 as LRESULT;
        }

        MCI_PAUSE | MCI_STOP | MCI_RESUME => {
            mci_generic_command(mwi, wMsg);
            return (*mwi).lasterror as LRESULT;
        }

        MCI_CONFIGURE => {
            if !(*mwi).hdrv.is_null() {
                SendDriverMessage(((*mwi).hdrv).cast(), DRV_CONFIGURE, hWnd as LPARAM, 0);
            }
            return 0 as LRESULT;
        }

        MCI_BREAK
        | MCI_CAPTURE
        | MCI_COPY
        | MCI_CUE
        | MCI_CUT
        | MCI_DELETE
        | MCI_ESCAPE
        | MCI_FREEZE
        | MCI_GETDEVCAPS
        /*case MCI_INDEX:*/
        | MCI_INFO
        | MCI_LIST
        | MCI_LOAD
        /*case MCI_MARK:*/
        | MCI_MONITOR
        | MCI_OPEN
        | MCI_PASTE
        | MCI_PUT
        | MCI_QUALITY
        | MCI_REALIZE
        | MCI_RECORD
        | MCI_RESERVE
        | MCI_RESTORE
        | MCI_SAVE
        | MCI_SET
        | MCI_SETAUDIO
        /*case MCI_SETTIMECODE:*/
        /*case MCI_SETTUNER:*/
        | MCI_SETVIDEO
        | MCI_SIGNAL
        | MCI_SPIN
        | MCI_STATUS
        | MCI_SYSINFO
        | MCI_UNDO
        | MCI_UNFREEZE
        | MCI_UPDATE
        | MCI_WHERE
        | MCI_WINDOW => {
            FIXME!("support for MCI_ command %04x not implemented\n", wMsg);
            return 0 as LRESULT;
        }

        _ => {}
    }

    match current_block {
        1 => {
            /* case 54 body (entered by fall through from case 53) */
            let mut rc: RECT = core::mem::zeroed();
            let mut hCursor: HCURSOR = core::ptr::null_mut();
            let mut mci_open: MCI_OPEN_PARMSW = core::mem::zeroed();
            let mut mci_devcaps: MCI_GETDEVCAPS_PARMS = core::mem::zeroed();
            let mut aliasW: [WCHAR; 64] = [0; 64];
            let mut drv_name: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
            static formatW: [u16; 3] = [0x0025u16, 0x0064, 0x0000];
            static mci32W: [u16; 6] = [0x006Du16, 0x0063, 0x0069, 0x0033, 0x0032, 0x0000];
            static system_iniW: [u16; 11] = [
    0x0073u16, 0x0079, 0x0073, 0x0074, 0x0065, 0x006D, 0x002E, 0x0069, 0x006E, 0x0069,
    0x0000,
];

            'end_of_mci_open: {
                if wParam == MCIWNDOPENF_NEW as WPARAM {
                    SendMessageW(hWnd, MCIWNDM_NEWW, 0, lParam);
                    break 'end_of_mci_open;
                }

                if (*mwi).uTimer != 0 {
                    KillTimer(hWnd, (*mwi).uTimer as _);
                    (*mwi).uTimer = 0 as _;
                }

                hCursor = LoadCursorW(0 as _, IDC_WAIT as _);
                hCursor = SetCursor(hCursor);

                mci_open.lpstrElementName = lParam as _;
                wsprintfW(
                    core::ptr::addr_of_mut!(aliasW) as LPWSTR,
                    core::ptr::addr_of!(formatW) as LPCWSTR,
                    (hWnd as LONG_PTR as LONG) + 1,
                );
                mci_open.lpstrAlias = core::ptr::addr_of_mut!(aliasW) as LPCWSTR;
                (*mwi).lasterror = mciSendCommandW(
                    (*mwi).mci,
                    MCI_OPEN,
                    (MCI_OPEN_ELEMENT | MCI_OPEN_ALIAS | MCI_WAIT) as DWORD_PTR,
                    core::ptr::addr_of_mut!(mci_open) as DWORD_PTR,
                );
                SetCursor(hCursor);

                if (*mwi).lasterror != 0 && ((*mwi).dwStyle & MCIWNDF_NOERRORDLG) == 0 {
                    /* FIXME: get the caption from resources */
                    static caption: [u16; 10] = [0x004Du16, 0x0043, 0x0049, 0x0020, 0x0045, 0x0072, 0x0072, 0x006F, 0x0072, 0x0000];
                    let mut error_str: [WCHAR; (MAXERRORLENGTH) as _] = [0; (MAXERRORLENGTH) as _];

                    mciGetErrorStringW(
                        (*mwi).lasterror,
                        core::ptr::addr_of_mut!(error_str) as LPWSTR,
                        MAXERRORLENGTH,
                    );
                    MessageBoxW(
                        hWnd,
                        core::ptr::addr_of_mut!(error_str) as LPCWSTR,
                        core::ptr::addr_of!(caption) as LPCWSTR,
                        MB_ICONEXCLAMATION | MB_OK,
                    );
                    MCIWND_notify_error(mwi);
                    break 'end_of_mci_open;
                }

                (*mwi).mci = mci_open.wDeviceID;
                (*mwi).alias = ((hWnd as LONG_PTR as LONG) + 1) as c_int;
                (*mwi).lpName = wcsdup(lParam as *mut WCHAR) as _;

                MCIWND_UpdateState(mwi);

                mci_devcaps.dwItem = MCI_GETDEVCAPS_DEVICE_TYPE as DWORD;
                (*mwi).lasterror = mciSendCommandW(
                    (*mwi).mci,
                    MCI_GETDEVCAPS,
                    (MCI_GETDEVCAPS_ITEM) as DWORD_PTR,
                    core::ptr::addr_of_mut!(mci_devcaps) as DWORD_PTR,
                );
                if (*mwi).lasterror != 0 {
                    MCIWND_notify_error(mwi);
                    break 'end_of_mci_open;
                }

                (*mwi).dev_type = mci_devcaps.dwReturn as UINT;

                drv_name[0 as usize] = 0 as WCHAR;
                SendMessageW(hWnd, MCIWNDM_GETDEVICEW, 256, core::ptr::addr_of_mut!(drv_name) as LPARAM);
                if drv_name[0 as usize] != 0
                    && GetPrivateProfileStringW(
                        core::ptr::addr_of!(mci32W) as LPCWSTR,
                        core::ptr::addr_of_mut!(drv_name) as LPCWSTR,
                        core::ptr::null_mut(),
                        core::ptr::addr_of_mut!(drv_name) as LPWSTR,
                        MAX_PATH,
                        core::ptr::addr_of!(system_iniW) as LPCWSTR,
                    ) != 0
                {
                    (*mwi).hdrv = OpenDriver(
                        core::ptr::addr_of_mut!(drv_name) as LPCWSTR,
                        core::ptr::null_mut(),
                        0 as _,
                    ) as _;
                }

                if (*mwi).dev_type == MCI_DEVTYPE_DIGITAL_VIDEO as UINT {
                    let mut mci_window: MCI_DGV_WINDOW_PARMSW = core::mem::zeroed();

                    mci_window.hWnd = hWnd;
                    (*mwi).lasterror = mciSendCommandW(
                        (*mwi).mci,
                        MCI_WINDOW,
                        (MCI_DGV_WINDOW_HWND) as DWORD_PTR,
                        core::ptr::addr_of_mut!(mci_window) as DWORD_PTR,
                    );
                    if (*mwi).lasterror != 0 {
                        MCIWND_notify_error(mwi);
                        break 'end_of_mci_open;
                    }
                }

                if SendMessageW(hWnd, MCIWNDM_GET_DEST, 0, core::ptr::addr_of_mut!(rc) as LPARAM)
                    == 0 as LRESULT
                {
                    (*mwi).size.cx = rc.right - rc.left;
                    (*mwi).size.cy = rc.bottom - rc.top;

                    rc.right = MulDiv((*mwi).size.cx, (*mwi).zoom, 100) as LONG;
                    rc.bottom = MulDiv((*mwi).size.cy, (*mwi).zoom, 100) as LONG;
                    SendMessageW(hWnd, MCIWNDM_PUT_DEST, 0, core::ptr::addr_of_mut!(rc) as LPARAM);
                } else {
                    GetClientRect(hWnd, core::ptr::addr_of_mut!(rc));
                    rc.bottom = rc.top;
                }

                if ((*mwi).dwStyle & MCIWNDF_NOPLAYBAR) == 0 {
                    rc.bottom += 32 as LONG; /* add the height of the playbar */
                }
                AdjustWindowRect(
                    core::ptr::addr_of_mut!(rc),
                    GetWindowLongW(hWnd, GWL_STYLE) as _,
                    (FALSE) as BOOL,
                );
                SetWindowPos(
                    hWnd,
                    core::ptr::null_mut(),
                    0,
                    0,
                    rc.right - rc.left,
                    rc.bottom - rc.top,
                    SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
                );

                SendDlgItemMessageW(hWnd, CTL_TRACKBAR, TBM_SETRANGEMIN, 0, 0);
                SendDlgItemMessageW(
                    hWnd,
                    CTL_TRACKBAR,
                    TBM_SETRANGEMAX,
                    1,
                    SendMessageW(hWnd, MCIWNDM_GETLENGTH, 0, 0),
                );
                (*mwi).uTimer = SetTimer(
                    hWnd,
                    1,
                    (*mwi).active_timer as _,
                    None,
                ) as _;

                MCIWND_notify_media(mwi);
            }
            /* end_of_mci_open: */
            if wMsg == MCIWNDM_OPENA {
                free(lParam as *mut c_void);
            }
            return (*mwi).lasterror as LRESULT;
        }

        2 => {
            /* case 205 body (entered by fall through from case 204) */
            let mut cmdW: *mut WCHAR = core::ptr::null_mut();
            let mut p: *mut WCHAR = core::ptr::null_mut();

            TRACE!("MCIWNDM_SENDSTRINGW %s\n", debugstr_w(lParam as LPCWSTR));

            p = wcschr(lParam as LPCWSTR, ' ' as _) as *mut WCHAR;
            if !p.is_null() {
                static formatW: [u16; 4] = [0x0025u16, 0x0064, 0x0020, 0x0000];
                let mut len: c_int;
                let mut pos: c_int;

                pos = (p.offset_from(lParam as *mut WCHAR) as isize + 1 as isize) as c_int;
                len = lstrlenW(lParam as LPCWSTR) + 64 as c_int;

                cmdW = malloc((len as usize) * core::mem::size_of::<WCHAR>()) as *mut WCHAR;

                memcpy(cmdW as *mut c_void, lParam as *mut c_void, (pos as usize) * core::mem::size_of::<WCHAR>());
                wsprintfW(cmdW.offset(pos as isize), core::ptr::addr_of!(formatW) as LPCWSTR, (*mwi).alias);
                lstrcatW(cmdW, (lParam as *mut WCHAR).offset(pos as isize));
            } else {
                cmdW = lParam as *mut WCHAR;
            }

            (*mwi).lasterror = mciSendStringW(
                cmdW as LPCWSTR,
                core::ptr::addr_of_mut!((*mwi).return_string) as LPWSTR,
                ARRAY_SIZE!((*mwi).return_string) as _,
                core::ptr::null_mut(),
            );
            if (*mwi).lasterror != 0 {
                MCIWND_notify_error(mwi);
            }

            if cmdW != lParam as *mut WCHAR {
                free(cmdW as *mut c_void);
            }

            if wMsg == MCIWNDM_SENDSTRINGA {
                free(lParam as *mut c_void);
            }

            MCIWND_UpdateState(mwi);
            return (*mwi).lasterror as LRESULT;
        }

        3 => {
            /* case 267 body (entered by fall through from case 266) */
            static formatW: [u16; 20] = [
    0x0073u16, 0x0065, 0x0074, 0x0020, 0x0025, 0x0064, 0x0020, 0x0074, 0x0069, 0x006D,
    0x0065, 0x0020, 0x0066, 0x006F, 0x0072, 0x006D, 0x0061, 0x0074, 0x0020, 0x0000,
];
            let mut cmdW: *mut WCHAR = core::ptr::null_mut();

            if (*mwi).mci != 0 {
                cmdW = malloc(
                    ((wcslen(lParam as LPCWSTR) + (64 as c_int) as usize) as usize)
                        * core::mem::size_of::<WCHAR>(),
                ) as *mut WCHAR;
                wsprintfW(cmdW as LPWSTR, core::ptr::addr_of!(formatW) as LPCWSTR, (*mwi).alias);
                lstrcatW(cmdW as LPWSTR, lParam as LPWSTR);

                (*mwi).lasterror = mciSendStringW(
                    cmdW as LPCWSTR,
                    core::ptr::null_mut(),
                    0,
                    core::ptr::null_mut(),
                );

                /* fix the range tracking according to the new time format */
                if (*mwi).lasterror == 0 {
                    SendDlgItemMessageW(
                        hWnd,
                        CTL_TRACKBAR,
                        TBM_SETRANGEMAX,
                        1,
                        SendMessageW(hWnd, MCIWNDM_GETLENGTH, 0, 0),
                    );
                }

                free(cmdW as *mut c_void);
            }

            if wMsg == MCIWNDM_SETTIMEFORMATA {
                free(lParam as *mut c_void);
            }

            return 0 as LRESULT;
        }

        _ => {}
    }

    if wMsg >= WM_USER {
        FIXME!("support for MCIWNDM_ message WM_USER+%d not implemented\n", wMsg - WM_USER);
        return 0 as LRESULT;
    }

    if (GetWindowLongW(hWnd, GWL_EXSTYLE) & (WS_EX_MDICHILD as i32)) != 0 {
        return DefMDIChildProcW(hWnd, wMsg, wParam, lParam) as LRESULT;
    }

    return DefWindowProcW(hWnd, wMsg, wParam, lParam) as LRESULT;
}
