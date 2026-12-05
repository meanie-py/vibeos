use crate::comdlg32::filedlg::FILEDLG95_FILENAME_FillFromSelection;
use crate::comdlg32::filedlg::FILEDLG95_LOOKIN_SelectItem;
use crate::comdlg32::filedlg::GetParentPidl;
use crate::comdlg32::filedlg::GetPidlFromDataObject;
use crate::comdlg32::filedlg::GetShellFolderFromPidl;
use crate::comdlg32::filedlg::SendCustomDlgNotificationMessage;
use crate::comdlg32::filedlg::get_filedlg_infoptr;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_23 {
    pub mask: DWORD,
    pub name: *const ::core::ffi::c_char,
}

#[repr(C)]
pub struct IShellBrowserImpl {
    pub IShellBrowser_iface: IShellBrowser,
    pub ICommDlgBrowser_iface: ICommDlgBrowser,
    pub IServiceProvider_iface: IServiceProvider,
    pub ref_: LONG,
    pub hwndOwner: HWND,
}



unsafe extern "C" fn impl_from_IShellBrowser(iface: *mut IShellBrowser) -> *mut IShellBrowserImpl {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(IShellBrowserImpl, IShellBrowser_iface)) as *mut IShellBrowserImpl;
}

unsafe extern "C" fn impl_from_ICommDlgBrowser(iface: *mut ICommDlgBrowser) -> *mut IShellBrowserImpl {
    return CONTAINING_RECORD!(iface, IShellBrowserImpl, ICommDlgBrowser_iface);
}

unsafe extern "C" fn impl_from_IServiceProvider(mut iface: *mut IServiceProvider) -> *mut IShellBrowserImpl {
    return ((iface as usize).wrapping_sub(core::mem::offset_of!(IShellBrowserImpl, IServiceProvider_iface))) as *mut IShellBrowserImpl;
}

unsafe extern "C" fn COMDLG32_DumpSBSPFlags(uflags: UINT) {
    if ((TRACE_ON!(__wine_dbch_commdlg)) != 0) {
        let mut i: ::core::ffi::c_uint;
        static mut flags: [C2RustUnnamed_23; 15] = [
            C2RustUnnamed_23 {
                mask: SBSP_SAMEBROWSER as DWORD,
                name: b"SBSP_SAMEBROWSER\0".as_ptr() as *const ::core::ffi::c_char,
            },
            C2RustUnnamed_23 {
                mask: SBSP_NEWBROWSER as DWORD,
                name: b"SBSP_NEWBROWSER\0".as_ptr() as *const ::core::ffi::c_char,
            },
            C2RustUnnamed_23 {
                mask: SBSP_OPENMODE as DWORD,
                name: b"SBSP_OPENMODE\0".as_ptr() as *const ::core::ffi::c_char,
            },
            C2RustUnnamed_23 {
                mask: SBSP_EXPLOREMODE as DWORD,
                name: b"SBSP_EXPLOREMODE\0".as_ptr() as *const ::core::ffi::c_char,
            },
            C2RustUnnamed_23 {
                mask: SBSP_HELPMODE as DWORD,
                name: b"SBSP_HELPMODE\0".as_ptr() as *const ::core::ffi::c_char,
            },
            C2RustUnnamed_23 {
                mask: SBSP_NOTRANSFERHIST as DWORD,
                name: b"SBSP_NOTRANSFERHIST\0".as_ptr() as *const ::core::ffi::c_char,
            },
            C2RustUnnamed_23 {
                mask: SBSP_RELATIVE as DWORD,
                name: b"SBSP_RELATIVE\0".as_ptr() as *const ::core::ffi::c_char,
            },
            C2RustUnnamed_23 {
                mask: SBSP_PARENT as DWORD,
                name: b"SBSP_PARENT\0".as_ptr() as *const ::core::ffi::c_char,
            },
            C2RustUnnamed_23 {
                mask: SBSP_NAVIGATEBACK as DWORD,
                name: b"SBSP_NAVIGATEBACK\0".as_ptr() as *const ::core::ffi::c_char,
            },
            C2RustUnnamed_23 {
                mask: SBSP_NAVIGATEFORWARD as DWORD,
                name: b"SBSP_NAVIGATEFORWARD\0".as_ptr() as *const ::core::ffi::c_char,
            },
            C2RustUnnamed_23 {
                mask: SBSP_ALLOW_AUTONAVIGATE as DWORD,
                name: b"SBSP_ALLOW_AUTONAVIGATE\0".as_ptr() as *const ::core::ffi::c_char,
            },
            C2RustUnnamed_23 {
                mask: SBSP_NOAUTOSELECT as DWORD,
                name: b"SBSP_NOAUTOSELECT\0".as_ptr() as *const ::core::ffi::c_char,
            },
            C2RustUnnamed_23 {
                mask: SBSP_WRITENOHISTORY as DWORD,
                name: b"SBSP_WRITENOHISTORY\0".as_ptr() as *const ::core::ffi::c_char,
            },
            C2RustUnnamed_23 {
                mask: SBSP_REDIRECT as DWORD,
                name: b"SBSP_REDIRECT\0".as_ptr() as *const ::core::ffi::c_char,
            },
            C2RustUnnamed_23 {
                mask: SBSP_INITIATEDBYHLINKFRAME as DWORD,
                name: b"SBSP_INITIATEDBYHLINKFRAME\0".as_ptr() as *const ::core::ffi::c_char,
            },
        ];
        TRACE!("SBSP Flags: %08x =", uflags);
        i = 0 as ::core::ffi::c_uint;
        while (i as usize) < ARRAY_SIZE!(flags) as usize {
            if flags[i as usize].mask & uflags as DWORD != 0 {
                TRACE!("%s ", flags[i as usize].name);
            }
            i = i.wrapping_add(1);
        }
    }
}

unsafe extern "C" fn COMDLG32_UpdateCurrentDir(fodInfos: *const FileOpenDlgInfos) {
    let mut psfDesktop: LPSHELLFOLDER = core::ptr::null_mut();
    let mut strret: STRRET = core::mem::zeroed();
    let mut res: HRESULT = 0;

    res = SHGetDesktopFolder(core::ptr::addr_of_mut!(psfDesktop));
    if res < 0 {
        return;
    }

    res = IShellFolder_GetDisplayNameOf(
        psfDesktop,
        (*fodInfos).ShellInfos.pidlAbsCurrent,
        SHGDN_FORPARSING,
        core::ptr::addr_of_mut!(strret),
    );
    if res >= 0 {
        let mut wszCurrentDir: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];

        res = StrRetToBufW(
            core::ptr::addr_of_mut!(strret),
            (*fodInfos).ShellInfos.pidlAbsCurrent,
            core::ptr::addr_of_mut!(wszCurrentDir) as LPWSTR,
            MAX_PATH,
        );
        if res >= 0 {
            SetCurrentDirectoryW(core::ptr::addr_of_mut!(wszCurrentDir) as *mut WCHAR as LPCWSTR);
        }
    }
    DoUpdateAutoCompleteWithCWD(fodInfos, (*fodInfos).ShellInfos.pidlAbsCurrent);

    IShellFolder_Release(psfDesktop);
}

unsafe extern "C" fn COMDLG32_StrRetToStrNW(
    mut dest: LPVOID,
    mut len: DWORD,
    mut src: LPSTRRET,
    mut pidl: LPCITEMIDLIST,
) -> BOOL {
    WINE_TRACE!("dest=%p len=0x%lx strret=%p pidl=%p\n", dest, len, src, pidl);
    match (*src).uType {
        STRRET_WSTR => {
            lstrcpynW(
                dest as LPWSTR,
                (*src).__bindgen_anon_1.pOleStr as LPCWSTR,
                len as ::core::ffi::c_int,
            );
            CoTaskMemFree((*src).__bindgen_anon_1.pOleStr as LPVOID);
        }
        STRRET_CSTR => {
            if len != 0
                && MultiByteToWideChar(
                    CP_ACP as UINT,
                    0 as DWORD,
                    &raw mut (*src).__bindgen_anon_1.cStr as *mut ::core::ffi::c_char as LPCSTR,
                    -(1 as ::core::ffi::c_int),
                    dest as LPWSTR,
                    len as ::core::ffi::c_int,
                ) == 0
            {
                *(dest as LPWSTR).offset(len.wrapping_sub(1 as DWORD) as isize) =
                    0;
            }
        }
        STRRET_OFFSET => {
            if !pidl.is_null() {
                if len != 0
                    && MultiByteToWideChar(
                        CP_ACP as UINT,
                        0 as DWORD,
                        (&raw const (*pidl).mkid as LPCSTR)
                            .offset((*src).__bindgen_anon_1.uOffset as isize),
                        -(1 as ::core::ffi::c_int),
                        dest as LPWSTR,
                        len as ::core::ffi::c_int,
                    ) == 0
                {
                    *(dest as LPWSTR).offset(len.wrapping_sub(1 as DWORD) as isize) =
                        0;
                }
            }
        }
        _ => {
            WINE_FIXME!("unknown type!\n");
            if len != 0 {
                *(dest as LPWSTR) = '\0' as i32 as WCHAR;
            }
            return FALSE as BOOL;
        }
    }
    return TRUE as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn IShellBrowserImpl_Construct(hwndOwner: HWND) -> *mut IShellBrowser {
    let mut fodInfos: *mut FileOpenDlgInfos = get_filedlg_infoptr(hwndOwner);
    let mut sb: *mut IShellBrowserImpl = core::ptr::null_mut();

    sb = heap_alloc((core::mem::size_of::<IShellBrowserImpl>() as SIZE_T) as _) as *mut IShellBrowserImpl;

    /* Initialisation of the member variables */
    (*sb).ref_ = 1;
    (*sb).hwndOwner = hwndOwner;

    /* Initialisation of the vTables */
    (*sb).IShellBrowser_iface.lpVtbl = core::ptr::addr_of!(IShellBrowserImpl_Vtbl);
    (*sb).ICommDlgBrowser_iface.lpVtbl = core::ptr::addr_of!(IShellBrowserImpl_ICommDlgBrowser_Vtbl);
    (*sb).IServiceProvider_iface.lpVtbl = core::ptr::addr_of!(IShellBrowserImpl_IServiceProvider_Vtbl);
    SHGetSpecialFolderLocation(
        hwndOwner,
        (CSIDL_DESKTOP as i32),
        core::ptr::addr_of_mut!((*fodInfos).ShellInfos.pidlAbsCurrent),
    );

    WINE_TRACE!("%p\n", sb);

    return core::ptr::addr_of_mut!((*sb).IShellBrowser_iface);
}

unsafe extern "system" fn IShellBrowserImpl_QueryInterface(iface: *mut IShellBrowser, riid: REFIID, ppvObj: *mut *mut c_void) -> HRESULT {
    let This: *mut IShellBrowserImpl = impl_from_IShellBrowser(iface);

    TRACE!("(%p)->(%s, %p)\n", This, debugstr_guid(riid), ppvObj);

    *ppvObj = core::ptr::null_mut();

    if IsEqualIID!(riid, core::ptr::addr_of!(IID_IUnknown)) != false {
        *ppvObj = core::ptr::addr_of_mut!((*This).IShellBrowser_iface) as *mut c_void;
    } else if IsEqualIID!(riid, core::ptr::addr_of!(IID_IOleWindow)) != false {
        *ppvObj = core::ptr::addr_of_mut!((*This).IShellBrowser_iface) as *mut c_void;
    } else if IsEqualIID!(riid, core::ptr::addr_of!(IID_IShellBrowser)) != false {
        *ppvObj = core::ptr::addr_of_mut!((*This).IShellBrowser_iface) as *mut c_void;
    } else if IsEqualIID!(riid, core::ptr::addr_of!(IID_ICommDlgBrowser)) != false {
        *ppvObj = core::ptr::addr_of_mut!((*This).ICommDlgBrowser_iface) as *mut c_void;
    } else if IsEqualIID!(riid, core::ptr::addr_of!(IID_IServiceProvider)) != false {
        *ppvObj = core::ptr::addr_of_mut!((*This).IServiceProvider_iface) as *mut c_void;
    }

    if !(*ppvObj).is_null() {
        (*(*(*ppvObj as *mut IUnknown)).lpVtbl)
            .AddRef
            .unwrap_unchecked()(*ppvObj as *mut IUnknown);
        return S_OK;
    }

    {
        TRACE!("unsupported interface, %s\n", debugstr_guid(riid));
    }
    return E_NOINTERFACE;
}

unsafe extern "system" fn IShellBrowserImpl_AddRef(iface: *mut IShellBrowser) -> ULONG {
    let mut This: *mut IShellBrowserImpl = impl_from_IShellBrowser(iface);
    let mut ref_0: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut core::ffi::c_long) as ULONG;
    WINE_TRACE!("(%p,%lu)\n", This, ref_0.wrapping_sub(1 as ULONG));
    return ref_0;
}
unsafe extern "system" fn IShellBrowserImpl_Release(iface: *mut IShellBrowser) -> ULONG {
    let This: *mut IShellBrowserImpl = impl_from_IShellBrowser(iface);
    let ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut ::core::ffi::c_long) as ULONG;

    if ref_0 == 0 {
        heap_free(This as *mut ::core::ffi::c_void);
    }

    return ref_0;
}

unsafe extern "system" fn IShellBrowserImpl_GetWindow(
    iface: *mut IShellBrowser,
    phwnd: *mut HWND,
) -> HRESULT {
    let mut This: *mut IShellBrowserImpl = impl_from_IShellBrowser(iface);

    if (*This).hwndOwner.is_null() {
        return E_FAIL;
    }

    *phwnd = (*This).hwndOwner;

    return if !(*phwnd).is_null() {
        S_OK
    } else {
        E_UNEXPECTED
    };
}

unsafe extern "system" fn IShellBrowserImpl_ContextSensitiveHelp(
    mut iface: *mut IShellBrowser,
    mut fEnterMode: BOOL,
) -> HRESULT {
    let mut This: *mut IShellBrowserImpl = impl_from_IShellBrowser(iface);
    WINE_TRACE!("(%p)\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn IShellBrowserImpl_BrowseObject(
    iface: *mut IShellBrowser,
    pidl: LPCITEMIDLIST,
    wFlags: UINT,
) -> HRESULT {
    let mut hRes: HRESULT = 0;
    let mut folder: *mut IShellFolder = core::ptr::null_mut();
    let mut psvTmp: *mut IShellView = core::ptr::null_mut();
    let mut fodInfos: *mut FileOpenDlgInfos = core::ptr::null_mut();
    let mut pidlTmp: LPITEMIDLIST = core::ptr::null_mut();
    let mut hwndView: HWND = core::ptr::null_mut();
    let mut hDlgWnd: HWND = core::ptr::null_mut();
    let mut bViewHasFocus: BOOL = 0;
    let mut rectView: RECT = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };

    let mut This: *mut IShellBrowserImpl = impl_from_IShellBrowser(iface);

    COMDLG32_DumpSBSPFlags(wFlags);

    fodInfos = get_filedlg_infoptr((*This).hwndOwner);

    /* Format the pidl according to its parameter's category */
    if (wFlags & SBSP_RELATIVE) != 0 {
        /* SBSP_RELATIVE  A relative pidl (relative from the current folder) */
        hRes = IShellFolder_BindToObject(
            (*fodInfos).Shell.FOIShellFolder,
            pidl,
            core::ptr::null_mut(),
            core::ptr::addr_of!(IID_IShellFolder),
            core::ptr::addr_of_mut!(folder) as *mut *mut core::ffi::c_void,
        );
        if hRes < 0 {
            ERR!("bind to object failed\n");
            return hRes;
        }
        /* create an absolute pidl */
        pidlTmp = ILCombine((*fodInfos).ShellInfos.pidlAbsCurrent, pidl);
    } else if (wFlags & SBSP_PARENT) != 0 {
        /* Browse the parent folder (ignores the pidl) */
        pidlTmp = GetParentPidl((*fodInfos).ShellInfos.pidlAbsCurrent);
        folder = GetShellFolderFromPidl(pidlTmp);
    } else {
        /* SBSP_ABSOLUTE is 0x0000 */
        /* An absolute pidl (relative from the desktop) */
        pidlTmp = ILClone(pidl);
        folder = GetShellFolderFromPidl(pidlTmp);
    }

    if folder.is_null() {
        ERR!("could not browse to folder\n");
        ILFree(pidlTmp);
        return E_FAIL;
    }

    /* If the pidl to browse to is equal to the actual pidl ...
       do nothing and pretend you did it*/
    if ILIsEqual(pidlTmp, (*fodInfos).ShellInfos.pidlAbsCurrent) != 0 {
        IShellFolder_Release(folder);
        ILFree(pidlTmp);
        return S_OK;
    }

    /* Release the current DataObject */
    if !(*fodInfos).Shell.FOIDataObject.is_null() {
        IDataObject_Release((*fodInfos).Shell.FOIDataObject);
        (*fodInfos).Shell.FOIDataObject = core::ptr::null_mut();
    }

    /* Create the associated view */
    hRes = IShellFolder_CreateViewObject(
        folder,
        (*fodInfos).ShellInfos.hwndOwner,
        core::ptr::addr_of!(IID_IShellView),
        core::ptr::addr_of_mut!(psvTmp) as *mut *mut core::ffi::c_void,
    );
    if hRes < 0 {
        IShellFolder_Release(folder);
        ILFree(pidlTmp);
        return hRes;
    }

    /* Check if listview has focus */
    bViewHasFocus = IsChild((*fodInfos).ShellInfos.hwndView, GetFocus());

    /* Get the foldersettings from the old view */
    if !(*fodInfos).Shell.FOIShellView.is_null() {
        IShellView_GetCurrentInfo(
            (*fodInfos).Shell.FOIShellView,
            core::ptr::addr_of_mut!((*fodInfos).ShellInfos.folderSettings),
        );
    }

    /* Release the old fodInfos->Shell.FOIShellView and update its value.
    We have to update this early since ShellView_CreateViewWindow of native
    shell32 calls OnStateChange and needs the correct view here.*/
    if !(*fodInfos).Shell.FOIShellView.is_null() {
        IShellView_DestroyViewWindow((*fodInfos).Shell.FOIShellView);
        IShellView_Release((*fodInfos).Shell.FOIShellView);
    }
    (*fodInfos).Shell.FOIShellView = psvTmp;

    /* Release old FOIShellFolder and update its value */
    if !(*fodInfos).Shell.FOIShellFolder.is_null() {
        IShellFolder_Release((*fodInfos).Shell.FOIShellFolder);
    }
    (*fodInfos).Shell.FOIShellFolder = folder;

    /* Release old pidlAbsCurrent and update its value */
    ILFree((*fodInfos).ShellInfos.pidlAbsCurrent);
    (*fodInfos).ShellInfos.pidlAbsCurrent = pidlTmp;

    COMDLG32_UpdateCurrentDir(fodInfos);

    GetWindowRect(
        GetDlgItem((*This).hwndOwner, (IDC_SHELLSTATIC as i32)),
        core::ptr::addr_of_mut!(rectView),
    );
    MapWindowPoints(
        core::ptr::null_mut(),
        (*This).hwndOwner,
        core::ptr::addr_of_mut!(rectView) as LPPOINT,
        2,
    );

    /* Create the window */
    hRes = IShellView_CreateViewWindow(
        psvTmp,
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!((*fodInfos).ShellInfos.folderSettings),
        (*fodInfos).Shell.FOIShellBrowser,
        core::ptr::addr_of_mut!(rectView),
        core::ptr::addr_of_mut!(hwndView),
    );
    if hRes < 0 {
        WARN!("Failed to create view window, hr %#lx.\n", hRes);
        return hRes;
    }

    (*fodInfos).ShellInfos.hwndView = hwndView;

    /* Set view window control id to 5002 */
    SetWindowLongPtrW(hwndView, GWLP_ID, lst2 as LONG_PTR);
    SendMessageW(
        hwndView,
        WM_SETFONT as UINT,
        SendMessageW(
            GetParent(hwndView),
            WM_GETFONT as UINT,
            0 as WPARAM,
            0 as LPARAM,
        ) as WPARAM,
        FALSE as LPARAM,
    );

    /* Select the new folder in the Look In combo box of the Open file dialog */
    FILEDLG95_LOOKIN_SelectItem(
        (*fodInfos).DlgInfos.hwndLookInCB,
        (*fodInfos).ShellInfos.pidlAbsCurrent,
    );

    /* changes the tab order of the ListView to reflect the window's File Dialog */
    hDlgWnd = GetDlgItem(
        GetParent(hwndView),
        (IDC_LOOKIN as i32),
    );
    SetWindowPos(
        hwndView,
        hDlgWnd,
        0 as i32,
        0 as i32,
        0 as i32,
        0 as i32,
        (SWP_NOMOVE | SWP_NOSIZE) as UINT,
    );

    /* Since we destroyed the old view if it had focus set focus to the newly created view */
    if bViewHasFocus != 0 {
        SetFocus((*fodInfos).ShellInfos.hwndView);
    }

    return hRes;
}

unsafe extern "system" fn IShellBrowserImpl_EnableModelessSB(
    iface: *mut IShellBrowser,
    fEnable: BOOL,
) -> HRESULT {
    let mut This: *mut IShellBrowserImpl = impl_from_IShellBrowser(iface);

    /* Feature not implemented */
    return E_NOTIMPL;
}

unsafe extern "system" fn IShellBrowserImpl_GetControlWindow(iface: *mut IShellBrowser, id: UINT, lphwnd: *mut HWND) -> HRESULT {
    let mut This: *mut IShellBrowserImpl = impl_from_IShellBrowser(iface);

    /* Feature not implemented */
    return E_NOTIMPL;
}

unsafe extern "system" fn IShellBrowserImpl_GetViewStateStream(
    iface: *mut IShellBrowser,
    grfMode: DWORD,
    ppStrm: *mut LPSTREAM,
) -> HRESULT {
    let mut This: *mut IShellBrowserImpl = impl_from_IShellBrowser(iface);
    FIXME!("(%p 0x%08lx %p)\n", This, grfMode, ppStrm);
    return E_NOTIMPL;
}

unsafe extern "system" fn IShellBrowserImpl_InsertMenusSB(
    mut iface: *mut IShellBrowser,
    mut hmenuShared: HMENU,
    mut lpMenuWidths: LPOLEMENUGROUPWIDTHS,
) -> HRESULT {
    let mut This: *mut IShellBrowserImpl = impl_from_IShellBrowser(iface);
    WINE_TRACE!("(%p)\n", This);
    /* Feature not implemented */
    return E_NOTIMPL;
}

unsafe extern "system" fn IShellBrowserImpl_OnViewWindowActive(
    mut iface: *mut IShellBrowser,
    mut ppshv: *mut IShellView,
) -> HRESULT {
    let mut This: *mut IShellBrowserImpl = impl_from_IShellBrowser(iface);

    /* Feature not implemented */
    return E_NOTIMPL;
}
unsafe extern "system" fn IShellBrowserImpl_QueryActiveShellView(
    mut iface: *mut IShellBrowser,
    mut ppshv: *mut *mut IShellView,
) -> HRESULT {
    let mut This: *mut IShellBrowserImpl = impl_from_IShellBrowser(iface);
    let mut fodInfos: *mut FileOpenDlgInfos = core::ptr::null_mut::<FileOpenDlgInfos>();
    WINE_TRACE!("(%p)\n", This);
    fodInfos = get_filedlg_infoptr((*This).hwndOwner);
    *ppshv = (*fodInfos).Shell.FOIShellView;
    if (*ppshv).is_null() {
        return E_FAIL;
    }
    IShellView_AddRef((*fodInfos).Shell.FOIShellView);
    return NOERROR;
}

unsafe extern "system" fn IShellBrowserImpl_RemoveMenusSB(
    iface: *mut IShellBrowser,
    hmenuShared: HMENU,
) -> HRESULT {
    let mut This: *mut IShellBrowserImpl = impl_from_IShellBrowser(iface);

    /* Feature not implemented */
    return E_NOTIMPL;
}

unsafe extern "system" fn IShellBrowserImpl_SendControlMsg(
    iface: *mut IShellBrowser,
    id: UINT,
    uMsg: UINT,
    wParam: WPARAM,
    lParam: LPARAM,
    pret: *mut LRESULT,
) -> HRESULT {
    let mut This: *mut IShellBrowserImpl = impl_from_IShellBrowser(iface);
    let mut lres: LRESULT;

    match id {
        FCW_TOOLBAR => {
            lres = SendDlgItemMessageA((*This).hwndOwner, (IDC_TOOLBAR as i32), uMsg, wParam, lParam);
        }
        _ => {
            TRACE!("ctrl id: %x\n", id);
            return E_NOTIMPL;
        }
    }
    if !pret.is_null() {
        *pret = lres;
    }
    return S_OK;
}
unsafe extern "system" fn IShellBrowserImpl_SetMenuSB(
    mut iface: *mut IShellBrowser,
    mut hmenuShared: HMENU,
    mut holemenuReserved: HOLEMENU,
    mut hwndActiveObject: HWND,
) -> HRESULT {
    let mut This: *mut IShellBrowserImpl = impl_from_IShellBrowser(iface);
    WINE_TRACE!("(%p)\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn IShellBrowserImpl_SetStatusTextSB(iface: *mut IShellBrowser, lpszStatusText: LPCOLESTR) -> HRESULT {
    let mut This: *mut IShellBrowserImpl = impl_from_IShellBrowser(iface);

    /* Feature not implemented */
    return E_NOTIMPL;
}

unsafe extern "system" fn IShellBrowserImpl_SetToolbarItems(
    iface: *mut IShellBrowser,
    lpButtons: LPTBBUTTON,
    nButtons: UINT,
    uFlags: UINT,
) -> HRESULT {
    let mut This: *mut IShellBrowserImpl = impl_from_IShellBrowser(iface);
    let _ = (This, lpButtons, nButtons, uFlags);

    /* Feature not implemented */
    return E_NOTIMPL;
}

unsafe extern "system" fn IShellBrowserImpl_TranslateAcceleratorSB(iface: *mut IShellBrowser, lpmsg: LPMSG, wID: WORD) -> HRESULT {
    let mut This: *mut IShellBrowserImpl = impl_from_IShellBrowser(iface);

    /* Feature not implemented */
    return E_NOTIMPL;
}
unsafe extern "system" fn IShellBrowserImpl_ICommDlgBrowser_QueryInterface(
	iface: *mut ICommDlgBrowser,
	riid: *const IID,
	ppvObj: *mut LPVOID,
) -> HRESULT {
    let This: *mut IShellBrowserImpl = impl_from_ICommDlgBrowser(iface);

    return IShellBrowserImpl_QueryInterface(core::ptr::addr_of_mut!((*This).IShellBrowser_iface), riid, ppvObj as *mut *mut core::ffi::c_void);
}
unsafe extern "system" fn IShellBrowserImpl_ICommDlgBrowser_AddRef(mut iface: *mut ICommDlgBrowser) -> ULONG {
    let mut This: *mut IShellBrowserImpl = impl_from_ICommDlgBrowser(iface);
    WINE_TRACE!("(%p)\n", This);
    return IShellBrowserImpl_AddRef(core::ptr::addr_of_mut!((*This).IShellBrowser_iface));
}

unsafe extern "system" fn IShellBrowserImpl_ICommDlgBrowser_Release(iface: *mut ICommDlgBrowser) -> ULONG {
    let mut This: *mut IShellBrowserImpl = impl_from_ICommDlgBrowser(iface);
    WINE_TRACE!("(%p)\n", This);
    return IShellBrowserImpl_Release(core::ptr::addr_of_mut!((*This).IShellBrowser_iface));
}

unsafe extern "system" fn IShellBrowserImpl_ICommDlgBrowser_OnDefaultCommand(
    iface: *mut ICommDlgBrowser,
    ppshv: *mut IShellView,
) -> HRESULT {
    let mut pidl: LPITEMIDLIST = core::ptr::null_mut();
    let mut fodInfos: *mut FileOpenDlgInfos = core::ptr::null_mut();

    let This: *mut IShellBrowserImpl = impl_from_ICommDlgBrowser(iface);

    fodInfos = get_filedlg_infoptr((*This).hwndOwner);

    /* If the selected object is not a folder, send an IDOK command to parent window */
    pidl = GetPidlFromDataObject(
        (*fodInfos).Shell.FOIDataObject,
        1 as UINT,
    );
    if !pidl.is_null() {
        let mut hRes: HRESULT = 0;

        let mut ulAttr: ULONG = (SFGAO_FOLDER as ULONG)
            | (SFGAO_HASSUBFOLDER as ULONG)
            | (SFGAO_FILESYSANCESTOR as ULONG);
        IShellFolder_GetAttributesOf(
            (*fodInfos).Shell.FOIShellFolder,
            1 as UINT,
            core::ptr::addr_of_mut!(pidl) as *mut LPCITEMIDLIST as PCUITEMID_CHILD_ARRAY,
            core::ptr::addr_of_mut!(ulAttr),
        );
        if (ulAttr & (SFGAO_FOLDER as ULONG | SFGAO_HASSUBFOLDER as ULONG)) != 0
            && (ulAttr & (SFGAO_FILESYSANCESTOR as ULONG)) != 0
        {
            hRes = IShellBrowser_BrowseObject(
                core::ptr::addr_of_mut!((*This).IShellBrowser_iface),
                pidl as PCUIDLIST_RELATIVE,
                SBSP_RELATIVE as UINT,
            );
            if ((*(*fodInfos).ofnInfos).Flags & (OFN_EXPLORER as DWORD)) != 0 {
                SendCustomDlgNotificationMessage((*This).hwndOwner, CDN_FOLDERCHANGE);
            }
        } else {
            /* Tell the dialog that the user selected a file */
            PostMessageA(
                (*This).hwndOwner,
                WM_COMMAND as UINT,
                IDOK as WPARAM,
                0 as LPARAM,
            );
            hRes = S_OK as HRESULT;
        }

        ILFree(pidl as PIDLIST_RELATIVE);

        return hRes;
    }

    return E_FAIL as HRESULT;
}

unsafe extern "C" fn IShellBrowserImpl_OnSelChange(
    mut This: *mut IShellBrowserImpl,
    mut ppshv: *const IShellView,
) -> HRESULT {
    let mut fodInfos: *mut FileOpenDlgInfos = ::core::ptr::null_mut::<FileOpenDlgInfos>();
    fodInfos = get_filedlg_infoptr((*This).hwndOwner);
    WINE_TRACE!("(%p do=%p view=%p)\n", This, (*fodInfos).Shell.FOIDataObject, (*fodInfos).Shell.FOIShellView);
    if !(*fodInfos).Shell.FOIDataObject.is_null() {
        IDataObject_Release((*fodInfos).Shell.FOIDataObject);
    }
    if IShellView_GetItemObject(
        (*fodInfos).Shell.FOIShellView,
        SVGIO_SELECTION as ::core::ffi::c_int as UINT,
        core::ptr::addr_of!(IID_IDataObject),
        core::ptr::addr_of_mut!((*fodInfos).Shell.FOIDataObject) as *mut *mut ::core::ffi::c_void,
    ) < 0 as HRESULT
    {
        return E_FAIL;
    }
    FILEDLG95_FILENAME_FillFromSelection((*This).hwndOwner);
    if (*(*fodInfos).ofnInfos).Flags & OFN_EXPLORER as DWORD != 0 {
        SendCustomDlgNotificationMessage((*This).hwndOwner, CDN_SELCHANGE);
    }
    return S_OK;
}

unsafe extern "system" fn IShellBrowserImpl_ICommDlgBrowser_OnStateChange(iface: *mut ICommDlgBrowser, ppshv: *mut IShellView, uChange: ULONG) -> HRESULT {
    let mut This: *mut IShellBrowserImpl = impl_from_ICommDlgBrowser(iface);

    match uChange {
        CDBOSC_SETFOCUS => {
            /* FIXME: Reset the default button.
            This should be taken care of by defdlg. If control
            other than button receives focus the default button
            should be restored. */
            SendMessageA((*This).hwndOwner, DM_SETDEFID as UINT, IDOK as WPARAM, 0 as LPARAM);

        }
        CDBOSC_KILLFOCUS => {
            let mut fodInfos: *mut FileOpenDlgInfos = get_filedlg_infoptr((*This).hwndOwner);
            if ((*fodInfos).DlgInfos.dwDlgProp & FODPROP_SAVEDLG as DWORD) != 0 {
                let mut szSave: [WCHAR; 16] = [0; 16];
                LoadStringW(COMDLG32_hInstance, IDS_SAVE_BUTTON as UINT, szSave.as_mut_ptr(), ARRAY_SIZE!(szSave) as ::core::ffi::c_int);
                SetDlgItemTextW((*fodInfos).ShellInfos.hwndOwner, IDOK as ::core::ffi::c_int, szSave.as_mut_ptr());
            }
        }
        CDBOSC_SELCHANGE => {
            return IShellBrowserImpl_OnSelChange(This, ppshv);
        }
        CDBOSC_RENAME => {
            /* nothing to do */
        }
        _ => {}
    }

    return NOERROR;
}

unsafe extern "C" fn send_includeitem_notification(
    mut hwndParentDlg: HWND,
    mut pidl: LPCITEMIDLIST,
) -> LRESULT {
    let mut hook_result: LRESULT = 0 as LRESULT;
    let mut fodInfos: *mut FileOpenDlgInfos = get_filedlg_infoptr(hwndParentDlg);
    if fodInfos.is_null() {
        return 0 as LRESULT;
    }
    if !(*fodInfos).DlgInfos.hwndCustomDlg.is_null() {
        WINE_TRACE!("call notify CDN_INCLUDEITEM for pidl=%p\n", pidl);
        if (*fodInfos).unicode != 0 {
            let mut ofnNotify: OFNOTIFYEXW = _OFNOTIFYEXW {
                hdr: tagNMHDR {
                    hwndFrom: ::core::ptr::null_mut::<HWND__>(),
                    idFrom: 0,
                    code: 0,
                },
                lpOFN: ::core::ptr::null_mut::<tagOFNW>(),
                psf: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                pidl: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            };
            ofnNotify.psf = (*fodInfos).Shell.FOIShellFolder as LPVOID;
            ofnNotify.pidl = pidl as LPITEMIDLIST as LPVOID;
            ofnNotify.hdr.hwndFrom = hwndParentDlg;
            ofnNotify.hdr.idFrom = 0 as UINT_PTR;
            ofnNotify.hdr.code = CDN_INCLUDEITEM as UINT;
            ofnNotify.lpOFN = (*fodInfos).ofnInfos;
            hook_result = SendMessageW(
                (*fodInfos).DlgInfos.hwndCustomDlg,
                WM_NOTIFY as UINT,
                0 as WPARAM,
                &raw mut ofnNotify as LPARAM,
            );
        } else {
            let mut ofnNotify_0: OFNOTIFYEXA = _OFNOTIFYEXA {
                hdr: tagNMHDR {
                    hwndFrom: ::core::ptr::null_mut::<HWND__>(),
                    idFrom: 0,
                    code: 0,
                },
                lpOFN: ::core::ptr::null_mut::<tagOFNA>(),
                psf: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                pidl: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            };
            ofnNotify_0.psf = (*fodInfos).Shell.FOIShellFolder as LPVOID;
            ofnNotify_0.pidl = pidl as LPITEMIDLIST as LPVOID;
            ofnNotify_0.hdr.hwndFrom = hwndParentDlg;
            ofnNotify_0.hdr.idFrom = 0 as UINT_PTR;
            ofnNotify_0.hdr.code = CDN_INCLUDEITEM as UINT;
            ofnNotify_0.lpOFN = (*fodInfos).ofnInfos as LPOPENFILENAMEA;
            hook_result = SendMessageA(
                (*fodInfos).DlgInfos.hwndCustomDlg,
                WM_NOTIFY as UINT,
                0 as WPARAM,
                &raw mut ofnNotify_0 as LPARAM,
            );
        }
    }
    WINE_TRACE!("Retval: 0x%08Ix\n", hook_result);
    return hook_result;
}

unsafe extern "system" fn IShellBrowserImpl_ICommDlgBrowser_IncludeObject(
    iface: *mut ICommDlgBrowser,
    ppshv: *mut IShellView,
    pidl: LPCITEMIDLIST,
) -> HRESULT {
    let mut fodInfos: *mut FileOpenDlgInfos;
    let mut ulAttr: ULONG;
    let mut str: STRRET = core::mem::zeroed();
    let mut szPathW: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut pidl = pidl;

    let This: *mut IShellBrowserImpl = impl_from_ICommDlgBrowser(iface);

    WINE_TRACE!("(%p)\n", This);

    fodInfos = get_filedlg_infoptr((*This).hwndOwner);

    ulAttr = SFGAO_HIDDEN | SFGAO_FOLDER | SFGAO_FILESYSTEM | SFGAO_FILESYSANCESTOR | SFGAO_LINK;
    IShellFolder_GetAttributesOf(
        (*fodInfos).Shell.FOIShellFolder,
        1,
        &raw mut pidl as PCUITEMID_CHILD_ARRAY,
        &raw mut ulAttr,
    );

    if (ulAttr & SFGAO_HIDDEN) != 0
        || (ulAttr & (SFGAO_FILESYSTEM | SFGAO_FILESYSANCESTOR)) == 0
    {
        return S_FALSE;
    }

    /* always include directories and links */
    if (ulAttr & (SFGAO_FOLDER | SFGAO_LINK)) != 0 {
        return S_OK;
    }

    /* if the application takes care of including the item we are done */
    if (*(*fodInfos).ofnInfos).Flags & OFN_ENABLEINCLUDENOTIFY != 0
        && send_includeitem_notification((*This).hwndOwner, pidl) != 0
    {
        return S_OK;
    }

    /* Check if there is a mask to apply if not */
    if (*fodInfos).ShellInfos.lpstrCurrentFilter.is_null()
        || *(*fodInfos)
            .ShellInfos
            .lpstrCurrentFilter
            .offset(0 as isize)
            == 0
    {
        return S_OK;
    }

    if IShellFolder_GetDisplayNameOf(
        (*fodInfos).Shell.FOIShellFolder,
        pidl as PCUITEMID_CHILD,
        (SHGDN_INFOLDER | SHGDN_FORPARSING) as SHGDNF,
        &raw mut str,
    ) >= 0
    {
        if COMDLG32_StrRetToStrNW(
            &raw mut szPathW as *mut WCHAR as LPVOID,
            MAX_PATH as DWORD,
            &raw mut str,
            pidl,
        ) != 0
        {
            if PathMatchSpecW(
                &raw mut szPathW as *mut WCHAR as LPCWSTR,
                (*fodInfos).ShellInfos.lpstrCurrentFilter as LPCWSTR,
            ) != 0
            {
                return S_OK;
            }
        }
    }
    return S_FALSE;
}

unsafe extern "system" fn IShellBrowserImpl_IServiceProvider_QueryInterface(
    iface: *mut IServiceProvider,
    riid: REFIID,
    ppvObj: *mut LPVOID,
) -> HRESULT {
    let This: *mut IShellBrowserImpl = impl_from_IServiceProvider(iface);

    return IShellBrowserImpl_QueryInterface(core::ptr::addr_of_mut!((*This).IShellBrowser_iface), riid, ppvObj);
}
unsafe extern "system" fn IShellBrowserImpl_IServiceProvider_AddRef(mut iface: *mut IServiceProvider) -> ULONG {
    let mut This: *mut IShellBrowserImpl = impl_from_IServiceProvider(iface);
    WINE_FIXME!("(%p)\n", This);
    return IShellBrowserImpl_AddRef(core::ptr::addr_of_mut!((*This).IShellBrowser_iface));
}
unsafe extern "system" fn IShellBrowserImpl_IServiceProvider_Release(iface: *mut IServiceProvider) -> ULONG {
    let mut This: *mut IShellBrowserImpl = impl_from_IServiceProvider(iface);

    return IShellBrowserImpl_Release(core::ptr::addr_of_mut!((*This).IShellBrowser_iface));
}
unsafe extern "system" fn IShellBrowserImpl_IServiceProvider_QueryService(
    iface: *mut IServiceProvider,
    guidService: REFGUID,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut IShellBrowserImpl = impl_from_IServiceProvider(iface);

    *ppv = core::ptr::null_mut();
    if !guidService.is_null() && IsEqualIID!(guidService, &raw const SID_STopLevelBrowser) != false {
        return IShellBrowserImpl_QueryInterface(&raw mut (*This).IShellBrowser_iface, riid, ppv);
    }

    return E_NOINTERFACE;
}

// COM vtable tables — generated from filedlgbrowser.c by vtbl_gen.py
/// filedlgbrowser.c:697 `static const IShellBrowserVtbl IShellBrowserImpl_Vtbl`  (slot order: rust:types_amd64.rs)
pub static IShellBrowserImpl_Vtbl: IShellBrowserVtbl = IShellBrowserVtbl {
    QueryInterface: Some(IShellBrowserImpl_QueryInterface),
    AddRef: Some(IShellBrowserImpl_AddRef),
    Release: Some(IShellBrowserImpl_Release),
    GetWindow: Some(IShellBrowserImpl_GetWindow),
    ContextSensitiveHelp: Some(IShellBrowserImpl_ContextSensitiveHelp),
    InsertMenusSB: Some(IShellBrowserImpl_InsertMenusSB),
    SetMenuSB: Some(IShellBrowserImpl_SetMenuSB),
    RemoveMenusSB: Some(IShellBrowserImpl_RemoveMenusSB),
    SetStatusTextSB: Some(IShellBrowserImpl_SetStatusTextSB),
    EnableModelessSB: Some(IShellBrowserImpl_EnableModelessSB),
    TranslateAcceleratorSB: Some(IShellBrowserImpl_TranslateAcceleratorSB),
    BrowseObject: Some(IShellBrowserImpl_BrowseObject),
    GetViewStateStream: Some(IShellBrowserImpl_GetViewStateStream),
    GetControlWindow: Some(IShellBrowserImpl_GetControlWindow),
    SendControlMsg: Some(IShellBrowserImpl_SendControlMsg),
    QueryActiveShellView: Some(IShellBrowserImpl_QueryActiveShellView),
    OnViewWindowActive: Some(IShellBrowserImpl_OnViewWindowActive),
    SetToolbarItems: Some(IShellBrowserImpl_SetToolbarItems),
};

/// filedlgbrowser.c:980 `static const ICommDlgBrowserVtbl IShellBrowserImpl_ICommDlgBrowser_Vtbl`  (slot order: rust:types_amd64.rs)
pub static IShellBrowserImpl_ICommDlgBrowser_Vtbl: ICommDlgBrowserVtbl = ICommDlgBrowserVtbl {
    QueryInterface: Some(IShellBrowserImpl_ICommDlgBrowser_QueryInterface),
    AddRef: Some(IShellBrowserImpl_ICommDlgBrowser_AddRef),
    Release: Some(IShellBrowserImpl_ICommDlgBrowser_Release),
    OnDefaultCommand: Some(IShellBrowserImpl_ICommDlgBrowser_OnDefaultCommand),
    OnStateChange: Some(IShellBrowserImpl_ICommDlgBrowser_OnStateChange),
    IncludeObject: Some(IShellBrowserImpl_ICommDlgBrowser_IncludeObject),
};

/// filedlgbrowser.c:1068 `static const IServiceProviderVtbl IShellBrowserImpl_IServiceProvider_Vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static IShellBrowserImpl_IServiceProvider_Vtbl: IServiceProviderVtbl = IServiceProviderVtbl {
    QueryInterface: Some(IShellBrowserImpl_IServiceProvider_QueryInterface),
    AddRef: Some(IShellBrowserImpl_IServiceProvider_AddRef),
    Release: Some(IShellBrowserImpl_IServiceProvider_Release),
    QueryService: Some(IShellBrowserImpl_IServiceProvider_QueryService),
};
