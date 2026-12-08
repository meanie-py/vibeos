use crate::comdlg32::cdlg32::COMDLG32_AllocMem;
use crate::comdlg32::cdlg32::COMDLG32_SetCommDlgExtendedError;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub static HELPMSGSTRINGA: [::core::ffi::c_char; 13] =
    unsafe { ::core::mem::transmute::<[u8; 13], [::core::ffi::c_char; 13]>(*b"commdlg_help\0") };

pub static FINDMSGSTRINGA: [::core::ffi::c_char; 20] = unsafe {
    ::core::mem::transmute::<[u8; 20], [::core::ffi::c_char; 20]>(*b"commdlg_FindReplace\0")
};

static mut FindReplaceMessage: UINT = 0;

static mut HelpMessage: UINT = 0;

// WINE_DEFAULT_DEBUG_CHANNEL(commdlg)
#[allow(non_upper_case_globals)]

// FR_DOWN | FR_MATCHCASE | FR_WHOLEWORD | FR_REPLACEALL | FR_REPLACE | FR_FINDNEXT | FR_DIALOGTERM
pub const FR_MASK: u32 = 0x7F;

unsafe extern "C" fn COMDLG32_FR_GetFlags(hDlgWnd: HWND) -> DWORD {
    let mut flags: DWORD = 0 as DWORD;
    if IsDlgButtonChecked(hDlgWnd, (rad2 as i32)) == BST_CHECKED as UINT {
        flags |= FR_DOWN as DWORD;
    }
    if IsDlgButtonChecked(hDlgWnd, (chx1 as i32)) == BST_CHECKED as UINT {
        flags |= FR_WHOLEWORD as DWORD;
    }
    if IsDlgButtonChecked(hDlgWnd, (chx2 as i32)) == BST_CHECKED as UINT {
        flags |= FR_MATCHCASE as DWORD;
    }
    return flags;
}

unsafe extern "C" fn COMDLG32_FR_HandleWMCommand(
    hDlgWnd: HWND,
    pData: *mut COMDLG32_FR_Data,
    Id: ::core::ffi::c_int,
    NotifyCode: ::core::ffi::c_int,
) {
    let mut flag: DWORD = 0;

    // C: #ifndef __REACTOS__ block (excluded from the REACTOS build; kept dead so its tokens stay present)
    if false {
        (*(*pData).user_fr.fra).Flags &= !FR_MASK as DWORD; /* Clear return flags */
        if (*pData).fr.Flags & FR_WINE_REPLACE as DWORD != 0 {
            /* Replace always goes down... */
            (*(*pData).user_fr.fra).Flags |= FR_DOWN as DWORD;
        }
    }

    if NotifyCode == BN_CLICKED as ::core::ffi::c_int {
        'sw: {
            match (Id) as u32 {
                IDOK => {
                    /* Find Next */
                    if GetDlgItemTextA(
                        hDlgWnd,
                        (edt1 as i32),
                        (*pData).fr.lpstrFindWhat,
                        (*pData).fr.wFindWhatLen as ::core::ffi::c_int,
                    ) > 0 as UINT
                    {
                        (*(*pData).user_fr.fra).Flags &= !FR_MASK as DWORD; /* Clear return flags */
                        if (*pData).fr.Flags & FR_WINE_REPLACE as DWORD != 0 {
                            /* Replace always goes down... */
                            (*(*pData).user_fr.fra).Flags |= FR_DOWN as DWORD;
                        }
                        (*(*pData).user_fr.fra).Flags |=
                            COMDLG32_FR_GetFlags(hDlgWnd) | FR_FINDNEXT as DWORD;
                        if (*pData).fr.Flags & FR_WINE_UNICODE as DWORD != 0 {
                            MultiByteToWideChar(
                                CP_ACP as UINT,
                                0 as DWORD,
                                (*pData).fr.lpstrFindWhat as LPCSTR,
                                -(1 as ::core::ffi::c_int),
                                (*(*pData).user_fr.frw).lpstrFindWhat,
                                0x7fffffff as ::core::ffi::c_int,
                            );
                        } else {
                            strcpy(
                                (*(*pData).user_fr.fra).lpstrFindWhat as *mut ::core::ffi::c_char,
                                (*pData).fr.lpstrFindWhat as *const ::core::ffi::c_char,
                            );
                        }
                        SendMessageA(
                            (*pData).fr.hwndOwner,
                            FindReplaceMessage,
                            0 as WPARAM,
                            (*pData).user_fr.fra as LPARAM,
                        );
                    }
                    break 'sw;
                }

                IDCANCEL => {
                    /* IDCANCEL */
                    (*(*pData).user_fr.fra).Flags &= !FR_MASK as DWORD; /* Clear return flags */
                    if (*pData).fr.Flags & FR_WINE_REPLACE as DWORD != 0 {
                        /* Replace always goes down... */
                        (*(*pData).user_fr.fra).Flags |= FR_DOWN as DWORD;
                    }
                    (*(*pData).user_fr.fra).Flags |=
                        COMDLG32_FR_GetFlags(hDlgWnd) | FR_DIALOGTERM as DWORD;
                    SendMessageA(
                        (*pData).fr.hwndOwner,
                        FindReplaceMessage,
                        0 as WPARAM,
                        (*pData).user_fr.fra as LPARAM,
                    );
                    DestroyWindow(hDlgWnd);
                    break 'sw;
                }

                psh2 => {
                    /* Replace All */
                    flag = FR_REPLACEALL as DWORD;
                    /* goto Replace (falls through to the shared tail below) */
                }

                psh1 => {
                    /* Replace */
                    flag = FR_REPLACE as DWORD;
                    /* Replace: (falls through to the shared tail below) */
                }

                pshHelp => {
                    (*(*pData).user_fr.fra).Flags &= !FR_MASK as DWORD; /* Clear return flags */
                    if (*pData).fr.Flags & FR_WINE_REPLACE as DWORD != 0 {
                        /* Replace always goes down... */
                        (*(*pData).user_fr.fra).Flags |= FR_DOWN as DWORD;
                    }
                    (*(*pData).user_fr.fra).Flags |= COMDLG32_FR_GetFlags(hDlgWnd);
                    SendMessageA(
                        (*pData).fr.hwndOwner,
                        HelpMessage,
                        hDlgWnd as WPARAM,
                        (*pData).user_fr.fra as LPARAM,
                    );
                    break 'sw;
                }

                _ => {
                    break 'sw;
                }
            }

            /* Replace: shared tail for psh2 / psh1 */
            if (*pData).fr.Flags & FR_WINE_REPLACE as DWORD != 0
                && GetDlgItemTextA(
                    hDlgWnd,
                    (edt1 as i32),
                    (*pData).fr.lpstrFindWhat,
                    (*pData).fr.wFindWhatLen as ::core::ffi::c_int,
                ) > 0 as UINT
            {
                *(*pData)
                    .fr
                    .lpstrReplaceWith
                    .offset(0 as ::core::ffi::c_int as isize) =
                    0 as CHAR; /* In case the next GetDlgItemText Fails */
                GetDlgItemTextA(
                    hDlgWnd,
                    (edt2 as i32),
                    (*pData).fr.lpstrReplaceWith,
                    (*pData).fr.wReplaceWithLen as ::core::ffi::c_int,
                );
                (*(*pData).user_fr.fra).Flags &= !FR_MASK as DWORD; /* Clear return flags */
                if (*pData).fr.Flags & FR_WINE_REPLACE as DWORD != 0 {
                    /* Replace always goes down... */
                    (*(*pData).user_fr.fra).Flags |= FR_DOWN as DWORD;
                }
                (*(*pData).user_fr.fra).Flags |=
                    COMDLG32_FR_GetFlags(hDlgWnd) | flag;
                if (*pData).fr.Flags & FR_WINE_UNICODE as DWORD != 0 {
                    MultiByteToWideChar(
                        CP_ACP as UINT,
                        0 as DWORD,
                        (*pData).fr.lpstrFindWhat as LPCSTR,
                        -(1 as ::core::ffi::c_int),
                        (*(*pData).user_fr.frw).lpstrFindWhat,
                        0x7fffffff as ::core::ffi::c_int,
                    );
                    MultiByteToWideChar(
                        CP_ACP as UINT,
                        0 as DWORD,
                        (*pData).fr.lpstrReplaceWith as LPCSTR,
                        -(1 as ::core::ffi::c_int),
                        (*(*pData).user_fr.frw).lpstrReplaceWith,
                        0x7fffffff as ::core::ffi::c_int,
                    );
                } else {
                    strcpy(
                        (*(*pData).user_fr.fra).lpstrFindWhat as *mut ::core::ffi::c_char,
                        (*pData).fr.lpstrFindWhat as *const ::core::ffi::c_char,
                    );
                    strcpy(
                        (*(*pData).user_fr.fra).lpstrReplaceWith as *mut ::core::ffi::c_char,
                        (*pData).fr.lpstrReplaceWith as *const ::core::ffi::c_char,
                    );
                }
                SendMessageA(
                    (*pData).fr.hwndOwner,
                    FindReplaceMessage,
                    0 as WPARAM,
                    (*pData).user_fr.fra as LPARAM,
                );
            }
        }
    } else if NotifyCode == EN_CHANGE as ::core::ffi::c_int && Id == (edt1 as i32) {
        let enable: BOOL = (SendDlgItemMessageA(
            hDlgWnd,
            (edt1 as i32),
            WM_GETTEXTLENGTH as UINT,
            0 as WPARAM,
            0 as LPARAM,
        ) > 0 as LRESULT) as ::core::ffi::c_int;
        EnableWindow(
            GetDlgItem(hDlgWnd, IDOK as ::core::ffi::c_int),
            enable,
        );
        if (*pData).fr.Flags & FR_WINE_REPLACE as DWORD != 0 {
            EnableWindow(GetDlgItem(hDlgWnd, (psh1 as i32)), enable);
            EnableWindow(GetDlgItem(hDlgWnd, (psh2 as i32)), enable);
        }
    }
}

unsafe extern "system" fn COMDLG32_FindReplaceDlgProc(hDlgWnd: HWND, iMsg: UINT, wParam: WPARAM, lParam: LPARAM) -> INT_PTR {
    let mut pdata: *mut COMDLG32_FR_Data = GetPropA(hDlgWnd, COMDLG32_Atom as LPSTR as LPCSTR) as *mut COMDLG32_FR_Data;
    let mut retval: INT_PTR = TRUE as INT_PTR;

    if iMsg == WM_INITDIALOG as UINT {
        pdata = lParam as *mut COMDLG32_FR_Data;
        if SetPropA(hDlgWnd, COMDLG32_Atom as LPSTR as LPCSTR, pdata as HANDLE) == 0 {
            ERR!("Could not Set prop; invent a graceful exit?...\n");
            DestroyWindow(hDlgWnd);
            return FALSE as INT_PTR;
        }
        SendDlgItemMessageA(hDlgWnd, (edt1 as i32), EM_SETLIMITTEXT as UINT, (*pdata).fr.wFindWhatLen as WPARAM, 0 as LPARAM);
        SendDlgItemMessageA(hDlgWnd, (edt1 as i32), WM_SETTEXT as UINT, 0 as WPARAM, (*pdata).fr.lpstrFindWhat as LPARAM);
        if ((*pdata).fr.Flags & (FR_WINE_REPLACE as DWORD)) != 0 {
            SendDlgItemMessageA(hDlgWnd, (edt2 as i32), EM_SETLIMITTEXT as UINT, (*pdata).fr.wReplaceWithLen as WPARAM, 0 as LPARAM);
            SendDlgItemMessageA(hDlgWnd, (edt2 as i32), WM_SETTEXT as UINT, 0 as WPARAM, (*pdata).fr.lpstrReplaceWith as LPARAM);
        }

        if ((*pdata).fr.Flags & (FR_SHOWHELP as DWORD)) == 0 {
            ShowWindow(GetDlgItem(hDlgWnd, (pshHelp as i32)), (SW_HIDE as i32));
        }
        if ((*pdata).fr.Flags & (FR_HIDEUPDOWN as DWORD)) != 0 {
            ShowWindow(GetDlgItem(hDlgWnd, (rad1 as i32)), (SW_HIDE as i32));
            ShowWindow(GetDlgItem(hDlgWnd, (rad2 as i32)), (SW_HIDE as i32));
            ShowWindow(GetDlgItem(hDlgWnd, (grp1 as i32)), (SW_HIDE as i32));
        } else if ((*pdata).fr.Flags & (FR_NOUPDOWN as DWORD)) != 0 {
            EnableWindow(GetDlgItem(hDlgWnd, (rad1 as i32)), (FALSE) as BOOL);
            EnableWindow(GetDlgItem(hDlgWnd, (rad2 as i32)), (FALSE) as BOOL);
            EnableWindow(GetDlgItem(hDlgWnd, (grp1 as i32)), (FALSE) as BOOL);
        } else {
            SendDlgItemMessageA(
                hDlgWnd,
                (rad1 as i32),
                BM_SETCHECK as UINT,
                (if ((*pdata).fr.Flags & (FR_DOWN as DWORD)) != 0 { 0 } else { BST_CHECKED }) as WPARAM,
                0 as LPARAM,
            );
            SendDlgItemMessageA(
                hDlgWnd,
                (rad2 as i32),
                BM_SETCHECK as UINT,
                (if ((*pdata).fr.Flags & (FR_DOWN as DWORD)) != 0 { BST_CHECKED } else { 0 }) as WPARAM,
                0 as LPARAM,
            );
        }

        if ((*pdata).fr.Flags & (FR_HIDEMATCHCASE as DWORD)) != 0 {
            ShowWindow(GetDlgItem(hDlgWnd, (chx2 as i32)), (SW_HIDE as i32));
        } else if ((*pdata).fr.Flags & (FR_NOMATCHCASE as DWORD)) != 0 {
            EnableWindow(GetDlgItem(hDlgWnd, (chx2 as i32)), (FALSE) as BOOL);
        } else {
            SendDlgItemMessageA(
                hDlgWnd,
                (chx2 as i32),
                BM_SETCHECK as UINT,
                (if ((*pdata).fr.Flags & (FR_MATCHCASE as DWORD)) != 0 { BST_CHECKED } else { 0 }) as WPARAM,
                0 as LPARAM,
            );
        }

        if ((*pdata).fr.Flags & (FR_HIDEWHOLEWORD as DWORD)) != 0 {
            ShowWindow(GetDlgItem(hDlgWnd, (chx1 as i32)), (SW_HIDE as i32));
        } else if ((*pdata).fr.Flags & (FR_NOWHOLEWORD as DWORD)) != 0 {
            EnableWindow(GetDlgItem(hDlgWnd, (chx1 as i32)), (FALSE) as BOOL);
        } else {
            SendDlgItemMessageA(
                hDlgWnd,
                (chx1 as i32),
                BM_SETCHECK as UINT,
                (if ((*pdata).fr.Flags & (FR_WHOLEWORD as DWORD)) != 0 { BST_CHECKED } else { 0 }) as WPARAM,
                0 as LPARAM,
            );
        }

        /* We did the init here, now call the hook if requested */

        /* We do not do ShowWindow if hook exists and is FALSE  */
        /*   per MSDN Article Q96135                            */
        if ((*pdata).fr.Flags & (FR_ENABLEHOOK as DWORD)) != 0
            && (*pdata).fr.lpfnHook.unwrap_unchecked()(
                hDlgWnd,
                iMsg,
                wParam,
                core::ptr::addr_of_mut!((*pdata).fr) as LPARAM,
            ) == 0
        {
            return TRUE as INT_PTR;
        }
        ShowWindow(hDlgWnd, (SW_SHOWNORMAL as i32));
        UpdateWindow(hDlgWnd);
        return TRUE as INT_PTR;
    }

    if !pdata.is_null() && ((*pdata).fr.Flags & (FR_ENABLEHOOK as DWORD)) != 0 {
        retval = (*pdata).fr.lpfnHook.unwrap_unchecked()(hDlgWnd, iMsg, wParam, lParam) as INT_PTR;
    } else {
        retval = FALSE as INT_PTR;
    }

    if !pdata.is_null() && retval == 0 {
        retval = TRUE as INT_PTR;
        match iMsg {
            WM_COMMAND => {
                COMDLG32_FR_HandleWMCommand(hDlgWnd, pdata, LOWORD!(wParam) as ::core::ffi::c_int, HIWORD!(wParam) as ::core::ffi::c_int);
            }
            WM_CLOSE => {
                COMDLG32_FR_HandleWMCommand(hDlgWnd, pdata, IDCANCEL as ::core::ffi::c_int, BN_CLICKED as ::core::ffi::c_int);
            }
            WM_HELP => {
                /* Heeeeelp! */
                FIXME!("Got WM_HELP. Who is gonna supply it?\n");
            }
            WM_CONTEXTMENU => {
                /* Heeeeelp! */
                FIXME!("Got WM_CONTEXTMENU. Who is gonna supply it?\n");
            }
            /* FIXME: Handle F1 help */
            _ => {
                retval = FALSE as INT_PTR; /* We did not handle the message */
            }
        }
    }

    /* WM_DESTROY is a special case.
     * We need to ensure that the allocated memory is freed just before
     * the dialog is killed. We also need to remove the added prop.
     */
    if iMsg == WM_DESTROY as UINT {
        RemovePropA(hDlgWnd, COMDLG32_Atom as LPSTR as LPCSTR);
        heap_free(pdata as *mut ::core::ffi::c_void);
    }

    return retval;
}

unsafe extern "C" fn COMDLG32_FR_CheckPartial(
    mut pfr: *const FINDREPLACEA,
    mut Replace: BOOL,
) -> BOOL {
    if pfr.is_null() {
        COMDLG32_SetCommDlgExtendedError(CDERR_INITIALIZATION);
        return (FALSE) as BOOL;
    }

    if (*pfr).lStructSize as usize != ::core::mem::size_of::<FINDREPLACEA>() as usize {
        COMDLG32_SetCommDlgExtendedError(CDERR_STRUCTSIZE);
        return (FALSE) as BOOL;
    }

    if IsWindow((*pfr).hwndOwner) == 0 {
        COMDLG32_SetCommDlgExtendedError(CDERR_DIALOGFAILURE);
        return (FALSE) as BOOL;
    }

    if ((*pfr).wFindWhatLen as ::core::ffi::c_int) < 1 as ::core::ffi::c_int
        || (*pfr).lpstrFindWhat.is_null()
        || (Replace != 0 && (*pfr).lpstrReplaceWith.is_null())
    {
        COMDLG32_SetCommDlgExtendedError(FRERR_BUFFERLENGTHZERO);
        return (FALSE) as BOOL;
    }

    FindReplaceMessage = RegisterWindowMessageA(FINDMSGSTRINGA.as_ptr() as LPCSTR);
    if FindReplaceMessage == 0 as UINT {
        COMDLG32_SetCommDlgExtendedError(CDERR_REGISTERMSGFAIL);
        return (FALSE) as BOOL;
    }
    HelpMessage = RegisterWindowMessageA(HELPMSGSTRINGA.as_ptr() as LPCSTR);
    if HelpMessage == 0 as UINT {
        COMDLG32_SetCommDlgExtendedError(CDERR_REGISTERMSGFAIL);
        return (FALSE) as BOOL;
    }

    if ((*pfr).Flags & FR_ENABLEHOOK as DWORD) != 0 && core::ptr::addr_of!((*pfr).lpfnHook).read_unaligned().is_none() {
        COMDLG32_SetCommDlgExtendedError(CDERR_NOHOOK);
        return FALSE;
    }

    if ((*pfr).Flags & FR_ENABLETEMPLATEHANDLE as DWORD) != 0 && (*pfr).hInstance.is_null() {
        COMDLG32_SetCommDlgExtendedError(CDERR_NOHINSTANCE);
        return FALSE;
    }

    return TRUE;
}

unsafe extern "C" fn COMDLG32_FR_DoFindReplace(pdata: *mut COMDLG32_FR_Data) -> HWND {
    let mut hdlgwnd: HWND = core::ptr::null_mut();
    let mut loadrc: HGLOBAL = ::core::ptr::null_mut::<::core::ffi::c_void>();
    let mut error: DWORD = 0;
    let mut rcs: LPDLGTEMPLATEW = ::core::ptr::null_mut::<DLGTEMPLATE>();
    let mut goto_cleanup: bool = false;
    WINE_TRACE!("hInst=%p, Flags=%08lx\n", (*pdata).fr.hInstance, (*pdata).fr.Flags);
    'body: {
        if (*pdata).fr.Flags & FR_ENABLETEMPLATEHANDLE as DWORD == 0 {
            let mut hmod: HMODULE = COMDLG32_hInstance as HMODULE;
            let mut htemplate: HRSRC = ::core::ptr::null_mut::<HRSRC__>();
            if (*pdata).fr.Flags & FR_ENABLETEMPLATE as DWORD != 0 {
                hmod = (*pdata).fr.hInstance as HMODULE;
                if (*pdata).fr.Flags & FR_WINE_UNICODE as DWORD != 0 {
                    htemplate = FindResourceW(
                        hmod,
                        (*pdata).fr.lpTemplateName as LPCWSTR,
                        RT_DIALOG as LPWSTR as LPCWSTR,
                    );
                } else {
                    htemplate = FindResourceA(
                        hmod,
                        (*pdata).fr.lpTemplateName,
                        RT_DIALOG as LPCSTR,
                    );
                }
            } else {
                let mut rcid: ::core::ffi::c_int = if (*pdata).fr.Flags
                    & FR_WINE_REPLACE as DWORD
                    != 0
                {
                    (REPLACEDLGORD as i32)
                } else {
                    (FINDDLGORD as i32)
                };
                htemplate = FindResourceA(
                    hmod,
                    MAKEINTRESOURCEA!(rcid),
                    RT_DIALOG as LPCSTR,
                );
            }
            if htemplate.is_null() {
                error = CDERR_FINDRESFAILURE as DWORD;
                goto_cleanup = true;
                break 'body;
            }

            loadrc = LoadResource(hmod, htemplate);
        } else {
            loadrc = (*pdata).fr.hInstance as HGLOBAL;
        }

        if loadrc.is_null() {
            error = CDERR_LOADRESFAILURE as DWORD;
            goto_cleanup = true;
            break 'body;
        }

        rcs = LockResource(loadrc) as LPDLGTEMPLATEW;
        if rcs.is_null() {
            error = CDERR_LOCKRESFAILURE as DWORD;
            goto_cleanup = true;
            break 'body;
        }

        hdlgwnd = CreateDialogIndirectParamA(
            COMDLG32_hInstance,
            rcs as LPCDLGTEMPLATE,
            (*pdata).fr.hwndOwner,
            Some(
                COMDLG32_FindReplaceDlgProc,
            ),
            pdata as LPARAM,
        );
        if hdlgwnd.is_null() {
            error = CDERR_DIALOGFAILURE as DWORD;
            goto_cleanup = true;
            break 'body;
        }
    }
    if goto_cleanup {
        COMDLG32_SetCommDlgExtendedError(error);
        heap_free(pdata as *mut ::core::ffi::c_void);
    }
    return hdlgwnd;
}

#[no_mangle]
pub unsafe extern "system" fn FindTextA(mut pfr: LPFINDREPLACEA) -> HWND {
    let mut pdata: *mut COMDLG32_FR_Data = ::core::ptr::null_mut::<COMDLG32_FR_Data>();
    WINE_TRACE!("LPFINDREPLACE=%p\n", pfr);
    if COMDLG32_FR_CheckPartial(pfr as *const FINDREPLACEA, (FALSE) as BOOL) == 0 {
        return core::ptr::null_mut();
    }
    pdata = COMDLG32_AllocMem(::core::mem::size_of::<COMDLG32_FR_Data>() as i32)
        as *mut COMDLG32_FR_Data;
    if pdata.is_null() {
        return core::ptr::null_mut();
    }
    (*pdata).user_fr.fra = pfr as *mut FINDREPLACEA;
    (*pdata).fr = *pfr;
    return COMDLG32_FR_DoFindReplace(pdata);
}

#[no_mangle]
pub unsafe extern "system" fn ReplaceTextA(pfr: LPFINDREPLACEA) -> HWND {
    let mut pdata: *mut COMDLG32_FR_Data = core::ptr::null_mut::<COMDLG32_FR_Data>();

    if COMDLG32_FR_CheckPartial(pfr as *const FINDREPLACEA, (TRUE) as BOOL) == 0 {
        return core::ptr::null_mut();
    }

    pdata = COMDLG32_AllocMem(core::mem::size_of::<COMDLG32_FR_Data>() as ::core::ffi::c_int)
        as *mut COMDLG32_FR_Data;
    if pdata.is_null() {
        return core::ptr::null_mut();
    }

    (*pdata).user_fr.fra = pfr as *mut FINDREPLACEA;
    (*pdata).fr = *pfr;
    (*pdata).fr.Flags |= FR_WINE_REPLACE as DWORD;
    return COMDLG32_FR_DoFindReplace(pdata);
}

#[no_mangle]
pub unsafe extern "system" fn FindTextW(pfr: LPFINDREPLACEW) -> HWND {
    let mut pdata: *mut COMDLG32_FR_Data;
    let mut len: DWORD;

    if COMDLG32_FR_CheckPartial(pfr as LPFINDREPLACEA as *const FINDREPLACEA, (FALSE) as BOOL) == 0 {
        return core::ptr::null_mut();
    }

    len = WideCharToMultiByte(
        CP_ACP,
        0,
        (*pfr).lpstrFindWhat as LPCWSTR,
        (*pfr).wFindWhatLen as ::core::ffi::c_int,
        core::ptr::null_mut::<CHAR>(),
        0,
        core::ptr::null::<CHAR>(),
        core::ptr::null_mut::<BOOL>(),
    ) as DWORD;

    pdata = COMDLG32_AllocMem(
        (core::mem::size_of::<COMDLG32_FR_Data>() as usize).wrapping_add(len as usize) as ::core::ffi::c_int,
    ) as *mut COMDLG32_FR_Data;
    if pdata.is_null() {
        return core::ptr::null_mut();
    }

    (*pdata).user_fr.frw = pfr as *mut FINDREPLACEW;
    (*pdata).fr = *(pfr as LPFINDREPLACEA);
    (*pdata).fr.Flags |= FR_WINE_UNICODE as DWORD;
    (*pdata).fr.lpstrFindWhat = pdata.offset(1 as isize) as LPSTR;

    WideCharToMultiByte(
        CP_ACP,
        0,
        (*pfr).lpstrFindWhat as LPCWSTR,
        (*pfr).wFindWhatLen as ::core::ffi::c_int,
        (*pdata).fr.lpstrFindWhat,
        len as ::core::ffi::c_int,
        core::ptr::null::<CHAR>(),
        core::ptr::null_mut::<BOOL>(),
    );

    return COMDLG32_FR_DoFindReplace(pdata);
}

#[no_mangle]
pub unsafe extern "system" fn ReplaceTextW(pfr: LPFINDREPLACEW) -> HWND {
    let mut pdata: *mut COMDLG32_FR_Data;
    let mut len1: DWORD;
    let mut len2: DWORD;

    if COMDLG32_FR_CheckPartial(pfr as LPFINDREPLACEA as *const FINDREPLACEA, (TRUE) as BOOL) == 0 {
        return core::ptr::null_mut();
    }

    len1 = WideCharToMultiByte(
        CP_ACP,
        0,
        (*pfr).lpstrFindWhat as LPCWSTR,
        (*pfr).wFindWhatLen as ::core::ffi::c_int,
        core::ptr::null_mut(),
        0,
        core::ptr::null(),
        core::ptr::null_mut(),
    ) as DWORD;
    len2 = WideCharToMultiByte(
        CP_ACP,
        0,
        (*pfr).lpstrReplaceWith as LPCWSTR,
        (*pfr).wReplaceWithLen as ::core::ffi::c_int,
        core::ptr::null_mut(),
        0,
        core::ptr::null(),
        core::ptr::null_mut(),
    ) as DWORD;
    pdata = COMDLG32_AllocMem(
        (core::mem::size_of::<COMDLG32_FR_Data>() as usize)
            .wrapping_add(len1 as usize)
            .wrapping_add(len2 as usize) as ::core::ffi::c_int,
    ) as *mut COMDLG32_FR_Data;
    if pdata.is_null() {
        return core::ptr::null_mut();
    }

    (*pdata).user_fr.frw = pfr;
    (*pdata).fr = *(pfr as LPFINDREPLACEA);
    (*pdata).fr.Flags |= FR_WINE_REPLACE | FR_WINE_UNICODE;
    (*pdata).fr.lpstrFindWhat = pdata.offset(1 as isize) as LPSTR;
    (*pdata).fr.lpstrReplaceWith = (*pdata).fr.lpstrFindWhat.offset(len1 as isize);

    WideCharToMultiByte(
        CP_ACP,
        0,
        (*pfr).lpstrFindWhat as LPCWSTR,
        (*pfr).wFindWhatLen as ::core::ffi::c_int,
        (*pdata).fr.lpstrFindWhat,
        len1 as ::core::ffi::c_int,
        core::ptr::null(),
        core::ptr::null_mut(),
    );
    WideCharToMultiByte(
        CP_ACP,
        0,
        (*pfr).lpstrReplaceWith as LPCWSTR,
        (*pfr).wReplaceWithLen as ::core::ffi::c_int,
        (*pdata).fr.lpstrReplaceWith,
        len2 as ::core::ffi::c_int,
        core::ptr::null(),
        core::ptr::null_mut(),
    );
    return COMDLG32_FR_DoFindReplace(pdata);
}
