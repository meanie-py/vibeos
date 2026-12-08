use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut optionsW: [WCHAR; 13] = [
    'a' as i32 as WCHAR,
    'b' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'f' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    'j' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'v' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut flagsW: [WCHAR; 6] = [
    'q' as i32 as WCHAR,
    'w' as i32 as WCHAR,
    'y' as i32 as WCHAR,
    'z' as i32 as WCHAR,
    'Z' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

unsafe extern "C" fn get_next_wstr(mut cx: *mut context_t) -> LPWSTR {
    let mut ptr: LPWSTR = ::core::ptr::null_mut::<WCHAR>();
    ptr = (*cx).pNextCharW;
    if !ptr.is_null() && *ptr.offset(0 as isize) != 0 {
        (*cx).pNextCharW = ::core::ptr::null_mut::<WCHAR>();
        return ptr;
    }
    if (*cx).next_arg < (*cx).argc {
        ptr = *(*cx).argv.offset((*cx).next_arg as isize);
        (*cx).next_arg += 1;
        (*cx).pNextCharW = ::core::ptr::null_mut::<WCHAR>();
        return ptr;
    }
    return ::core::ptr::null_mut::<WCHAR>();
}

unsafe extern "C" fn get_next_wchar(cx: *mut context_t, use_next_parameter: BOOL) -> WCHAR {
    let mut c: WCHAR;

    /* Try the next WCHAR in the actual Parameter */
    if !(*cx).pNextCharW.is_null() {
        c = *(*cx).pNextCharW;
        if c != 0 {
            (*cx).pNextCharW = (*cx).pNextCharW.offset(1);
            return c;
        }
        /* We reached the end of the Parameter */
        (*cx).pNextCharW = core::ptr::null_mut();
    }

    /* Get the next Parameter, when available and allowed */
    if (*cx).pNextCharW.is_null() && (*cx).next_arg < (*cx).argc && use_next_parameter != 0 {
        (*cx).pNextCharW = *(*cx).argv.offset((*cx).next_arg as isize);
        (*cx).next_arg += 1;
    }

    if !(*cx).pNextCharW.is_null() {
        c = *(*cx).pNextCharW;
        if c != 0 {
            (*cx).pNextCharW = (*cx).pNextCharW.offset(1);
        } else {
            /* We reached the end of the Parameter */
            (*cx).pNextCharW = core::ptr::null_mut();
        }
        return c;
    }
    return 0 as WCHAR;
}

unsafe extern "C" fn parse_rundll(cx: *mut context_t) -> BOOL {
    let mut ptr: LPWSTR = core::ptr::null_mut();
    let mut index: DWORD = 0;
    let mut txtW: [WCHAR; 2] = [0; 2];
    let mut c: WCHAR = 0;
    c = get_next_wchar(cx, TRUE as BOOL);
    txtW[1] = '\0' as WCHAR;
    while c != 0 {
        while c == (' ' as WCHAR) || c == ('\t' as WCHAR) {
            c = get_next_wchar(cx, TRUE as BOOL);
        }
        txtW[0] = c;
        if c == ('@' as WCHAR) {
            /* read commands from a File */
            ptr = get_next_wstr(cx);
            return FALSE as BOOL;
        } else if c == ('/' as WCHAR) {
            c = get_next_wchar(cx, FALSE as BOOL);
            while c != 0 {
                txtW[0] = c;
                ptr = wcschr(core::ptr::addr_of!(optionsW) as *const WCHAR, c) as LPWSTR;
                if !ptr.is_null() {
                    index = ptr.offset_from(core::ptr::addr_of!(optionsW) as *const WCHAR) as isize as DWORD;
                    (*cx).options[index as usize] = get_next_wstr(cx);
                    c = 0;
                } else {
                    ptr = wcschr(core::ptr::addr_of!(flagsW) as *const WCHAR, c) as LPWSTR;
                    if !ptr.is_null() {
                        index = ptr.offset_from(core::ptr::addr_of!(flagsW) as *const WCHAR) as isize as DWORD;
                        (*cx).flags[index as usize] = TRUE as BOOL;
                    } else {
                        (*cx).command = c;
                        (*cx).subcommand = '\0' as WCHAR;
                    }

                    /* help has priority over all commands */
                    if c == ('?' as WCHAR) {
                        return TRUE as BOOL;
                    }

                    c = get_next_wchar(cx, FALSE as BOOL);

                    /* Some commands use two wchar */
                    if (*cx).command == ('d' as WCHAR)
                        || (*cx).command == ('g' as WCHAR)
                        || (*cx).command == ('i' as WCHAR)
                        || (*cx).command == ('S' as WCHAR)
                        || (*cx).command == ('X' as WCHAR)
                    {
                        (*cx).subcommand = c;
                        txtW[0] = c;
                        c = get_next_wchar(cx, FALSE as BOOL);
                    }
                }
            }
            c = get_next_wchar(cx, TRUE as BOOL);
        } else {
            /* The commands 'S' and 'X' have additional Parameter */
            if (*cx).command == ('S' as WCHAR) || (*cx).command == ('X' as WCHAR) {
                /* the actual WCHAR is the start from the extra Parameter */
                (*cx).pNextCharW = (*cx).pNextCharW.offset(-1);
                return TRUE as BOOL;
            }
            return FALSE as BOOL;
        }
    }
    return TRUE as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn PrintUIEntryW(
    hWnd: HWND,
    hInst: HINSTANCE,
    pCommand: LPCWSTR,
    nCmdShow: DWORD,
) {
    let mut cx: context_t = core::mem::zeroed();
    let mut res: BOOL = FALSE as BOOL;

    memset(
        core::ptr::addr_of_mut!(cx) as *mut core::ffi::c_void,
        0,
        core::mem::size_of::<context_t>(),
    );
    cx.hWnd = hWnd;
    cx.nCmdShow = nCmdShow;

    if !pCommand.is_null() && *pCommand.offset(0 as isize) != 0 {
        /* result is allocated with LocalAlloc() */
        cx.argv = CommandLineToArgvW(pCommand, core::ptr::addr_of_mut!(cx.argc));

        WINE_TRACE!("got %d args at %p\n", cx.argc, cx.argv);

        res = parse_rundll(core::ptr::addr_of_mut!(cx));
    }

    if res != 0 && cx.command != 0 {
        match cx.command as core::ffi::c_int {
            _ => {
                let mut txtW: [WCHAR; 3] = [0; 3];
                txtW[0 as usize] = cx.command;
                txtW[1 as usize] = cx.subcommand;
                txtW[2 as usize] = '\0' as WCHAR;

                WINE_FIXME!("command not implemented: %s\n", debugstr_w(core::ptr::addr_of_mut!(txtW) as *mut WCHAR));
            }
        }
    }

    if res == FALSE as BOOL || cx.command == '\0' as WCHAR {
        WINE_FIXME!("dialog: Printer / The operation was not successful\n");
    }

    LocalFree(cx.argv as HLOCAL);
}
