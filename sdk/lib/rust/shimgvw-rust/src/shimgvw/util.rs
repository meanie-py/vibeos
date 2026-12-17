// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_08F79C40983C: [u16; 7] = [0x0064u16, 0x0065, 0x006C, 0x0065, 0x0074, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_489900E51195: [u16; 4] = [0x0063u16, 0x0075, 0x0074, 0x0000];
pub static RUSTCONV_WSTR_82D71A03A368: [u16; 10] = [0x0070u16, 0x0061, 0x0073, 0x0074, 0x0065, 0x006C, 0x0069, 0x006E, 0x006B, 0x0000];
pub static RUSTCONV_WSTR_A8D2F8E5F119: [u16; 22] = [
    0x002Cu16, 0x0049, 0x006D, 0x0061, 0x0067, 0x0065, 0x0056, 0x0069, 0x0065, 0x0077,
    0x005F, 0x0046, 0x0075, 0x006C, 0x006C, 0x0073, 0x0063, 0x0072, 0x0065, 0x0065,
    0x006E, 0x0000,
];
pub static RUSTCONV_WSTR_AF0DA409AE40: [u16; 5] = [0x006Cu16, 0x0069, 0x006E, 0x006B, 0x0000];
pub static RUSTCONV_WSTR_B3A113B2D933: [u16; 6] = [0x0070u16, 0x0061, 0x0073, 0x0074, 0x0065, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]
pub static mut g_pContextMenu: *mut IContextMenu =
    ::core::ptr::null::<IContextMenu>() as *mut IContextMenu;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct _ENABLECOMMANDDATA {
    pub hwnd: HWND,
    pub Verb: PCWSTR,
    pub CmdId: UINT,
    pub ImageId: UINT,
    pub File: [WCHAR; (ANYSIZE_ARRAY as _)],
}

pub type ENABLECOMMANDDATA = _ENABLECOMMANDDATA;
pub type PENABLECOMMANDDATA = *mut _ENABLECOMMANDDATA;

unsafe extern "C" fn GetMenuItemIdByPos(hMenu: HMENU, pos: UINT) -> ::core::ffi::c_int {
    let mut mii: MENUITEMINFOW = core::mem::zeroed();
    mii.cbSize = core::mem::offset_of!(MENUITEMINFOW, hbmpItem) as UINT;
    mii.fMask = MIIM_ID as UINT;
    mii.cch = 0 as UINT;
    return if GetMenuItemInfoW(hMenu, (pos) as UINT, TRUE as i32, &raw mut mii) != 0 {
        mii.wID as ::core::ffi::c_int
    } else {
        -(1 as ::core::ffi::c_int)
    };
}

unsafe extern "C" fn IsMenuSeparator(hMenu: HMENU, pos: UINT) -> BOOL {
    let mut mii: MENUITEMINFOW = core::mem::zeroed();
    mii.cbSize = core::mem::offset_of!(MENUITEMINFOW, hbmpItem) as UINT;
    mii.fMask = MIIM_FTYPE as UINT;
    mii.cch = 0 as UINT;
    return (GetMenuItemInfoW(hMenu, (pos) as UINT, (TRUE) as BOOL, core::ptr::addr_of_mut!(mii)) != 0
        && (mii.fType & MFT_SEPARATOR as UINT) != 0) as BOOL;
}

unsafe extern "C" fn IsSelfShellVerb(Assoc: PCWSTR, Verb: PCWSTR) -> BOOL {
    let mut buf: [WCHAR; (MAX_PATH * 3) as _] = [0; (MAX_PATH * 3) as _];
    let mut cch: DWORD = _countof!(buf) as DWORD;
    let mut hr: HRESULT = AssocQueryStringW(
        ASSOCF_NOTRUNCATE,
        ASSOCSTR_COMMAND,
        Assoc,
        Verb,
        buf.as_mut_ptr(),
        core::ptr::addr_of_mut!(cch),
    );
    return if hr == S_OK
        && *Assoc == 0x002Eu16
        && !StrStrW(buf.as_mut_ptr(), RUSTCONV_WSTR_A8D2F8E5F119.as_ptr()).is_null()
    {
        1
    } else {
        0
    };
}

unsafe extern "C" fn ModifyShellContextMenu(
    mut pCM: *mut IContextMenu,
    mut hMenu: HMENU,
    mut CmdIdFirst: UINT,
    mut Assoc: PCWSTR,
) {
    let mut hr: HRESULT;
    let mut i: UINT = 0;
    let c: UINT = (GetMenuItemCount(hMenu)) as UINT;
    while i < c {
        let mut buf: [WCHAR; 200] = [0; 200];
        let id: UINT = (GetMenuItemIdByPos(hMenu, i)) as UINT;
        if id != (1 as UINT).wrapping_neg() {
            buf[0] = UNICODE_NULL;
            /* Note: We just ask for the wide string because all the items we care about come from shell32 and it handles both */
            hr = IContextMenu_GetCommandString(
                pCM,
                id.wrapping_sub(CmdIdFirst) as UINT_PTR,
                GCS_VERBW,
                core::ptr::null_mut(),
                buf.as_mut_ptr() as LPSTR,
                _countof!(buf),
            );
            if hr >= 0 {
                let mut remove: UINT = FALSE;
                if IsSelfShellVerb(Assoc, buf.as_mut_ptr() as PCWSTR) != 0 {
                    remove = remove.wrapping_add(1);
                } else if lstrcmpiW(RUSTCONV_WSTR_489900E51195.as_ptr(), buf.as_mut_ptr() as PCWSTR) == 0
                    || lstrcmpiW(RUSTCONV_WSTR_B3A113B2D933.as_ptr(), buf.as_mut_ptr() as PCWSTR) == 0
                    || lstrcmpiW(RUSTCONV_WSTR_82D71A03A368.as_ptr(), buf.as_mut_ptr() as PCWSTR) == 0
                    || lstrcmpiW(RUSTCONV_WSTR_08F79C40983C.as_ptr(), buf.as_mut_ptr() as PCWSTR) == 0
                    || lstrcmpiW(RUSTCONV_WSTR_AF0DA409AE40.as_ptr(), buf.as_mut_ptr() as PCWSTR) == 0
                {
                    remove = remove.wrapping_add(1);
                }

                if remove != 0 && DeleteMenu(hMenu, i, MF_BYPOSITION) != 0 {
                    let fresh: UINT = i;
                    i = i.wrapping_sub(1);
                    if fresh > 0 {
                        if IsMenuSeparator(hMenu, i) != 0
                            && IsMenuSeparator(hMenu, i.wrapping_add(1)) != 0
                        {
                            DeleteMenu(hMenu, i, MF_BYPOSITION);
                        }
                    }
                }
            }
        }
        i = i.wrapping_add(1);
    }

    while IsMenuSeparator(hMenu, 0) != 0
        && DeleteMenu(hMenu, 0, MF_BYPOSITION) != 0
    {}
}

unsafe extern "system" fn ShellContextMenuWindowProc(hwnd: HWND, uMsg: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT {
    let mut lRes: LRESULT = 0;
    if (SHForwardContextMenuMsg(g_pContextMenu as *mut IUnknown, uMsg, wParam, lParam, core::ptr::addr_of_mut!(lRes), (TRUE) as BOOL)) < 0 {
        lRes = DefWindowProc(hwnd, uMsg, wParam, lParam);
    }
    return lRes;
}

unsafe extern "C" fn DoShellContextMenu(mut hwnd: HWND, pCM: *mut IContextMenu, File: PCWSTR, lParam: LPARAM) {
    let first: UINT = 1;
    let last: UINT = 0x7fff;
    let mut hr: HRESULT = 0;
    let hMenu: HMENU = CreatePopupMenu();
    let cmf: UINT = ((if (GetKeyState((VK_SHIFT as i32)) as i32) < 0 {
        CMF_EXTENDEDVERBS
    } else {
        0
    }) as UINT);

    let mut pt: POINT = POINT {
        x: GET_X_LPARAM!(lParam),
        y: GET_Y_LPARAM!(lParam),
    };
    if (lParam as i32) == -1 {
        let mut rect: RECT = core::mem::zeroed();
        GetWindowRect(hwnd, core::ptr::addr_of_mut!(rect));
        pt.x = (rect.left + rect.right) / 2;
        pt.y = rect.top;
    }

    g_pContextMenu = pCM;
    hwnd = SHCreateWorkerWindowW(
        Some(ShellContextMenuWindowProc),
        hwnd,
        0,
        WS_VISIBLE | WS_CHILD,
        core::ptr::null_mut(),
        0,
    );
    'die: {
        if hwnd.is_null() {
            break 'die;
        }
        hr = IContextMenu_QueryContextMenu(
            pCM,
            hMenu,
            0,
            first,
            last,
            cmf | CMF_NODEFAULT,
        );
        if hr >= 0 {
            let mut id: UINT;
            ModifyShellContextMenu(
                pCM,
                hMenu,
                first,
                PathFindExtensionW(File),
            );
            id = TrackPopupMenuEx(
                hMenu,
                TPM_RETURNCMD,
                pt.x,
                pt.y,
                hwnd,
                core::ptr::null_mut(),
            ) as UINT;
            if id != 0 {
                let flags: UINT = (((if (GetKeyState((VK_SHIFT as i32)) as i32) < 0 {
                    CMIC_MASK_SHIFT_DOWN
                } else {
                    0
                }) | (if (GetKeyState((VK_CONTROL as i32)) as i32) < 0 {
                    CMIC_MASK_CONTROL_DOWN
                } else {
                    0
                })) as UINT);
                let mut ici: CMINVOKECOMMANDINFO = CMINVOKECOMMANDINFO {
                    cbSize: core::mem::size_of::<CMINVOKECOMMANDINFO>() as DWORD,
                    fMask: flags as DWORD,
                    hwnd: hwnd,
                    lpVerb: MAKEINTRESOURCEA!(id.wrapping_sub(first)),
                    lpParameters: core::ptr::null(),
                    lpDirectory: core::ptr::null(),
                    nShow: 0,
                    dwHotKey: 0,
                    hIcon: core::ptr::null_mut(),
                };
                ici.nShow = (SW_SHOW as i32);
                hr = IContextMenu_InvokeCommand(pCM, core::ptr::addr_of_mut!(ici));
            }
        }
        DestroyWindow(hwnd);
    }
    DestroyMenu(hMenu);
    g_pContextMenu = core::ptr::null_mut();
}
#[no_mangle]
pub unsafe extern "C" fn GetUIObjectOfPath(hwnd: HWND, File: PCWSTR, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut hr: HRESULT = HRESULT_FROM_WIN32!(ERROR_FILE_NOT_FOUND);
    let mut pSF: *mut IShellFolder = core::ptr::null_mut();
    let mut pidlItem: PCUITEMID_CHILD = core::ptr::null();
    let mut pidl: PIDLIST_ABSOLUTE = ILCreateFromPath(File);
    *ppv = core::ptr::null_mut();
    if !pidl.is_null()
        && (SHBindToParent(
            pidl as PCIDLIST_ABSOLUTE,
            &raw const IID_IShellFolder, (&raw mut pSF) as *mut *mut core::ffi::c_void,
            &raw mut pidlItem,
        ) >= 0)
    {
        hr = IShellFolder_GetUIObjectOf(
            pSF,
            hwnd,
            1,
            &raw mut pidlItem as PCUITEMID_CHILD_ARRAY,
            riid,
            core::ptr::null_mut(),
            ppv,
        );
        IShellFolder_Release(pSF);
    }
    SHFree(pidl as LPVOID);
    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn DoShellContextMenuOnFile(hwnd: HWND, File: PCWSTR, lParam: LPARAM) {
    let mut pCM: *mut IContextMenu = core::ptr::null_mut();
    let hr: HRESULT = GetUIObjectOfPath(hwnd, File, &raw const IID_IContextMenu, (core::ptr::addr_of_mut!(pCM)) as *mut *mut core::ffi::c_void);
    if hr >= 0 {
        DoShellContextMenu(hwnd, pCM, File, lParam);
        IContextMenu_Release(pCM);
    }
}

unsafe extern "system" fn EnableCommandIfVerbExistsProc(ThreadParam: LPVOID) -> DWORD {
    const first: UINT = 1 as UINT;
    const last: UINT = 0x7fff as UINT;
    let mut pData: *mut ENABLECOMMANDDATA = ThreadParam as *mut ENABLECOMMANDDATA;
    let mut pCM: *mut IContextMenu = core::ptr::null_mut::<IContextMenu>();
    let mut hr: HRESULT = GetUIObjectOfPath(
        (*pData).hwnd,
        &raw mut (*pData).File as *mut WCHAR as PCWSTR,
        &raw const IID_IContextMenu,
        &raw mut pCM as *mut *mut ::core::ffi::c_void,
    );
    if hr >= (0) as HRESULT {
        let mut hMenu: HMENU = CreatePopupMenu();
        hr = IContextMenu_QueryContextMenu(
            pCM,
            hMenu,
            0 as UINT,
            first,
            last,
            CMF_NORMAL as UINT,
        );
        if hr >= (0) as HRESULT {
            let mut i: UINT = 0 as UINT;
            let mut c: UINT = GetMenuItemCount(hMenu) as UINT;
            while i < c {
                let mut buf: [WCHAR; 200] = [0 as WCHAR; 200];
                let mut id: UINT = GetMenuItemIdByPos(hMenu, i) as UINT;
                if !(id == (-(1 as i32)) as UINT) {
                    *(&raw mut buf as *mut WCHAR) = UNICODE_NULL as WCHAR;
                    hr = IContextMenu_GetCommandString(
                        pCM,
                        id.wrapping_sub(first) as UINT_PTR,
                        GCS_VERBW as UINT,
                        core::ptr::null_mut::<UINT>(),
                        &raw mut buf as *mut WCHAR as LPSTR,
                        _countof!(buf) as UINT,
                    );
                    if hr >= (0) as HRESULT
                        && lstrcmpiW(
                            &raw mut buf as *mut WCHAR as LPCWSTR,
                            (*pData).Verb as LPCWSTR,
                        ) == 0
                    {
                        PostMessageW(
                            (*pData).hwnd,
                            WM_UPDATECOMMANDSTATE as UINT,
                            MAKELONG!((*pData).CmdId, TRUE as WORD) as WPARAM,
                            (*pData).ImageId as LPARAM,
                        );
                        break;
                    }
                }
                i = i.wrapping_add(1);
            }
        }
        DestroyMenu(hMenu);
        IContextMenu_Release(pCM);
    }
    SHFree(pData as LPVOID);
    return 0 as DWORD;
}
#[no_mangle]
pub unsafe extern "C" fn EnableCommandIfVerbExists(ImageId: UINT, hwnd: HWND, CmdId: UINT, Verb: PCWSTR, File: PCWSTR) {
    let cch: SIZE_T = (lstrlenW(File) + 1) as SIZE_T;
    let pData: *mut ENABLECOMMANDDATA = SHAlloc(
        (core::mem::offset_of!(ENABLECOMMANDDATA, File) + (cch as usize) * core::mem::size_of::<WCHAR>()) as SIZE_T
    ) as *mut ENABLECOMMANDDATA;
    if !pData.is_null() {
        (*pData).hwnd = hwnd;
        (*pData).Verb = Verb;
        (*pData).CmdId = CmdId;
        (*pData).ImageId = ImageId;
        CopyMemory!(
            core::ptr::addr_of_mut!((*pData).File) as *mut WCHAR as *mut core::ffi::c_void,
            File as *const core::ffi::c_void,
            (cch as usize) * core::mem::size_of::<WCHAR>(),
        );
        SHCreateThread(
            Some(EnableCommandIfVerbExistsProc),
            pData as *mut core::ffi::c_void,
            (CTF_COINIT | CTF_INSIST) as DWORD,
            None,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn ShellExecuteVerb(hwnd: HWND, Verb: PCWSTR, File: PCWSTR, Quit: BOOL) {
    let mut sei: SHELLEXECUTEINFOW = core::mem::zeroed();
    sei.cbSize = core::mem::size_of::<SHELLEXECUTEINFOW>() as DWORD;
    sei.fMask = SEE_MASK_INVOKEIDLIST | SEE_MASK_ASYNCOK;
    if *File == 0 {
        return;
    }

    sei.hwnd = hwnd;
    sei.lpVerb = Verb;
    sei.lpFile = File;
    sei.nShow = (SW_SHOW as i32);
    if ShellExecuteExW(core::ptr::addr_of_mut!(sei)) == 0 {
        let LastError = GetLastError();
        DPRINT1!("ShellExecuteExW(%ls, %ls) failed with code %ld\n", Verb, File, LastError);
    } else if Quit != 0 {
        // Destroy the window to quit the application
        DestroyWindow(hwnd);
    }
}

#[no_mangle]
pub unsafe extern "C" fn ErrorBox(hwnd: HWND, Error: UINT) -> UINT {
    SHELL_ErrorBox(hwnd, Error)
}
#[no_mangle]
pub unsafe extern "C" fn DisplayHelp(hwnd: HWND) {
    ErrorBox(hwnd, ERROR_NOT_SUPPORTED as UINT);
}
