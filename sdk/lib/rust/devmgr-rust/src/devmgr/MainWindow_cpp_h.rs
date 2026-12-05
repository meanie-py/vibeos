use crate::prelude::*;
// Deterministic UTF-16 literals from the selected C++ helper closure.
pub static CPP_COM_WSTR_960B7A428431: [WCHAR; 11] = [0x0064, 0x0065, 0x0076, 0x006D, 0x0067, 0x0072, 0x002E, 0x0064, 0x006C, 0x006C, 0x0000];
pub static CPP_COM_WSTR_96A296D224F2: [WCHAR; 1] = [0x0000];
pub static CPP_COM_WSTR_DD46EF511AA6: [WCHAR; 23] = [0x0052, 0x0065, 0x0061, 0x0063, 0x0074, 0x004F, 0x0053, 0x0020, 0x0044, 0x0065, 0x0076, 0x0069, 0x0063, 0x0065, 0x0020, 0x004D, 0x0061, 0x006E, 0x0061, 0x0067, 0x0065, 0x0072, 0x0000];
pub static CPP_COM_WSTR_E1595CC48307: [WCHAR; 16] = [0x0044, 0x0065, 0x0076, 0x004D, 0x0067, 0x006D, 0x0074, 0x0057, 0x006E, 0x0064, 0x0043, 0x006C, 0x0061, 0x0073, 0x0073, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----

#[no_mangle]
pub static mut g_hThisInstance: HINSTANCE = core::ptr::null_mut();
#[no_mangle]
pub static mut g_hParentInstance: HINSTANCE = core::ptr::null_mut();

// BTN_* and IDM_* are resource-ID macros defined elsewhere (resource.h); referenced by name.
pub static mut TbButtons: [TBBUTTON; 7] = [
    TBBUTTON { iBitmap: BTN_PROPERTIES, idCommand: (IDM_PROPERTIES as i32), fsState: (TBSTATE_ENABLED as u8), fsStyle: (BTNS_BUTTON as u8), bReserved: [0; _], dwData: 0, iString: 0 },
    TBBUTTON { iBitmap: BTN_SCAN_HARDWARE, idCommand: (IDM_SCAN_HARDWARE as i32), fsState: (TBSTATE_ENABLED as u8), fsStyle: (BTNS_BUTTON as u8), bReserved: [0; _], dwData: 0, iString: 0 },
    TBBUTTON { iBitmap: 2, idCommand: IDC_STATIC, fsState: (TBSTATE_ENABLED as u8), fsStyle: (BTNS_SEP as u8), bReserved: [0; _], dwData: 0, iString: 0 },
    TBBUTTON { iBitmap: BTN_ENABLE_DRV, idCommand: (IDM_ENABLE_DRV as i32), fsState: (TBSTATE_ENABLED as u8), fsStyle: (BTNS_BUTTON as u8), bReserved: [0; _], dwData: 0, iString: 0 },
    TBBUTTON { iBitmap: BTN_DISABLE_DRV, idCommand: (IDM_DISABLE_DRV as i32), fsState: (TBSTATE_ENABLED as u8), fsStyle: (BTNS_BUTTON as u8), bReserved: [0; _], dwData: 0, iString: 0 },
    TBBUTTON { iBitmap: BTN_UPDATE_DRV, idCommand: (IDM_UPDATE_DRV as i32), fsState: (TBSTATE_ENABLED as u8), fsStyle: (BTNS_BUTTON as u8), bReserved: [0; _], dwData: 0, iString: 0 },
    TBBUTTON { iBitmap: BTN_UNINSTALL_DRV, idCommand: (IDM_UNINSTALL_DRV as i32), fsState: (TBSTATE_ENABLED as u8), fsStyle: (BTNS_BUTTON as u8), bReserved: [0; _], dwData: 0, iString: 0 },
];





















impl CDeviceManager {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).m_hMainWnd = core::ptr::null_mut();
        (*this_).m_hStatusBar = core::ptr::null_mut();
        (*this_).m_hToolBar = core::ptr::null_mut();
        (*this_).m_CmdShow = 0;
        (*this_).m_RefreshPending = 0;
        (*this_).m_ClosePending = false;
        {
            (*this_).m_szMainWndClass = CStringW::from_ptr(CPP_COM_WSTR_E1595CC48307.as_ptr());
        }
    }
    pub unsafe fn Create(&mut self, arg0: HWND, hInst: HINSTANCE, arg2: LPCWSTR, nCmdShow: i32) -> bool {
        let this_: *mut Self = self;
        let mut MainWindow = CDeviceManager__make_0();
        let mut icex: INITCOMMONCONTROLSEX = core::mem::zeroed();
        let mut szAppName = CStringW::new();
        let mut Ret: i32 = 1;

        // Store the instances
        g_hParentInstance = hInst;
        g_hThisInstance = GetModuleHandleW(CPP_COM_WSTR_960B7A428431.as_ptr());

        // Initialize common controls
        icex.dwSize = core::mem::size_of::<INITCOMMONCONTROLSEX>() as u32;
        icex.dwICC = ICC_BAR_CLASSES | ICC_COOL_CLASSES;
        InitCommonControlsEx(core::ptr::addr_of_mut!(icex));

        // Load the application name
        if szAppName.LoadStringFrom(g_hThisInstance as *mut core::ffi::c_void, IDS_APPNAME) != 0
        {
            // Initialize the main window
            if MainWindow.Initialize(szAppName.GetString(), nCmdShow)
            {
                // Run the application
                Ret = MainWindow.Run();

                // Uninitialize the main window
                MainWindow.Uninitialize();
            }
        }

        return Ret == 0;
    }
    pub unsafe extern "system" fn MainWndProc(hwnd: HWND, msg: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT {
        let mut This: *mut CDeviceManager;
        let mut RetCode: LRESULT = 0;
        let mut at_default: bool = false;

        // Get the object pointer from window context
        This = GetWindowLongPtr(hwnd, GWLP_USERDATA) as *mut CDeviceManager;
        'sw: {
            if This.is_null() {
                // Check that this isn't a create message
                if msg != WM_CREATE {
                    // Don't handle null info pointer
                    at_default = true;
                } else {
                    match msg {
                        WM_CREATE => {
                            // Get the object pointer from the create param
                            This = (*(lParam as LPCREATESTRUCT)).lpCreateParams as *mut CDeviceManager;

                            // Store the pointer in the window's global user data
                            SetWindowLongPtr(hwnd, GWLP_USERDATA, This as LONG_PTR);

                            // Call the create handler
                            RetCode = (*This).OnCreate(hwnd);
                            break 'sw;
                        }
                        _ => {
                            at_default = true;
                        }
                    }
                }
            } else {
                match msg {
                    WM_CREATE => {
                        // Get the object pointer from the create param
                        This = (*(lParam as LPCREATESTRUCT)).lpCreateParams as *mut CDeviceManager;

                        // Store the pointer in the window's global user data
                        SetWindowLongPtr(hwnd, GWLP_USERDATA, This as LONG_PTR);

                        // Call the create handler
                        RetCode = (*This).OnCreate(hwnd);
                        break 'sw;
                    }

                    WM_SIZE => {
                        RetCode = (*This).OnSize();
                        break 'sw;
                    }

                    WM_NOTIFY => {
                        RetCode = (*This).OnNotify(lParam);
                        break 'sw;
                    }

                    WM_CONTEXTMENU => {
                        RetCode = (*This).OnContext(lParam);
                        break 'sw;
                    }

                    WM_MENUSELECT => {
                        if !(*This).m_hStatusBar.is_null() {
                            if !(*This).MainWndMenuHint(LOWORD!(wParam),
                                                        core::ptr::addr_of!(MainMenuHintTable) as *const MENU_HINT,
                                                        (core::mem::size_of_val(&MainMenuHintTable) / core::mem::size_of_val(&MainMenuHintTable[0])) as DWORD,
                                                        IDS_HINT_BLANK)
                            {
                                (*This).MainWndMenuHint(LOWORD!(wParam),
                                                        core::ptr::addr_of!(SystemMenuHintTable) as *const MENU_HINT,
                                                        (core::mem::size_of_val(&SystemMenuHintTable) / core::mem::size_of_val(&SystemMenuHintTable[0])) as DWORD,
                                                        IDS_HINT_BLANK);
                            }
                        }

                        break 'sw;
                    }

                    WM_COMMAND => {
                        // Handle the command message
                        RetCode = (*This).OnCommand(wParam, lParam);
                        if RetCode == -1 {
                            // Hand it off to the default message handler
                            at_default = true;
                            break 'sw;
                        }
                        break 'sw;
                    }

                    WM_DEVICECHANGE => {
                        if wParam == (DBT_DEVNODES_CHANGED as WPARAM) {
                            //
                            // The OS can send multiple change messages in quick succession. To avoid
                            // refreshing multiple times (and to avoid waiting in the message thread)
                            // we set a timer to run in 500ms, which should leave enough time for all
                            // the messages to come through. Wrap so we don't set multiple timers
                            //
                            if InterlockedCompareExchange(core::ptr::addr_of_mut!((*This).m_RefreshPending) as *mut LONG, (TRUE as i32), (FALSE as i32)) == (FALSE as i32) {
                                SetTimer(hwnd, (REFRESH_TIMER) as UINT_PTR, 500, None);
                            }
                        }
                        break 'sw;
                    }

                    WM_TIMER => {
                        if wParam == (REFRESH_TIMER as WPARAM) {
                            // Schedule a refresh (this just creates a thread and returns)
                            (*This).RefreshView((*(*This).m_DeviceView).GetCurrentView(), true);

                            // Cleanup the timer
                            KillTimer(hwnd, (REFRESH_TIMER) as UINT_PTR);

                            // Allow more change notifications
                            InterlockedExchange(core::ptr::addr_of_mut!((*This).m_RefreshPending) as *mut LONG, (FALSE as i32));
                        }
                        break 'sw;
                    }

                    WM_REFRESH_COMPLETE => {
                        (*(*This).m_DeviceView).OnRefreshComplete();

                        if (*This).m_ClosePending && !(*(*This).m_DeviceView).IsRefreshing() {
                            DestroyWindow(hwnd);
                        }
                        break 'sw;
                    }

                    WM_ENTERMENULOOP => {
                        (*This).UpdateStatusBar(true);
                        break 'sw;
                    }

                    WM_EXITMENULOOP => {
                        (*This).UpdateStatusBar(false);
                        break 'sw;
                    }

                    WM_CLOSE => {
                        // The refresh thread still uses the device view, so close once it posts back
                        if (*(*This).m_DeviceView).IsRefreshing() {
                            (*This).m_ClosePending = true;
                            break 'sw;
                        }

                        // Destroy the main window
                        DestroyWindow(hwnd);
                        break 'sw;
                    }

                    WM_ACTIVATE => {
                        if LOWORD!(hwnd) != 0 {
                            (*This).OnActivate();
                        }
                        break 'sw;
                    }

                    WM_DESTROY => {
                        // Call the destroy handler
                        RetCode = (*This).OnDestroy();
                        break 'sw;
                    }

                    _ => {
                        at_default = true;
                    }
                }
            }
        }

        if at_default {
            // HandleDefaultMessage:
            RetCode = DefWindowProc(hwnd, msg, wParam, lParam);
        }

        return RetCode;
    }
    pub unsafe fn Initialize(&mut self, lpCaption: LPCTSTR, nCmdShow: i32) -> bool {
        let this_: *mut Self = self;
        let mut szCaption = CStringW::new();
        let mut wc: WNDCLASSEXW = core::mem::zeroed();

        // Store the show window value
        (*this_).m_CmdShow = nCmdShow;

        // Setup the window class struct
        wc.cbSize = core::mem::size_of::<WNDCLASSEXW>() as u32;
        wc.lpfnWndProc = Some(CDeviceManager::MainWndProc);
        wc.hInstance = g_hThisInstance;
        wc.hIcon = LoadIcon(g_hThisInstance, MAKEINTRESOURCEW!(IDI_MAIN_ICON));
        wc.hCursor = LoadCursor(core::ptr::null_mut(), IDC_ARROW);
        wc.hbrBackground = (COLOR_BTNFACE + 1) as HBRUSH;
        wc.lpszMenuName = MAKEINTRESOURCEW!(IDM_MAINMENU);
        wc.lpszClassName = (*this_).m_szMainWndClass.GetString();
        wc.hIconSm = LoadImage(
            g_hThisInstance,
            MAKEINTRESOURCE!(IDI_MAIN_ICON),
            IMAGE_ICON,
            GetSystemMetrics((SM_CXSMICON as i32)),
            GetSystemMetrics((SM_CYSMICON as i32)),
            0,
        ) as HICON;

        // Register the window
        if RegisterClassExW(core::ptr::addr_of_mut!(wc)) != 0 {
            // Create the main window and store the object pointer
            (*this_).m_hMainWnd = CreateWindowExW(
                WS_EX_WINDOWEDGE,
                (*this_).m_szMainWndClass.GetString(),
                lpCaption,
                WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN | WS_CLIPSIBLINGS,
                CW_USEDEFAULT,
                CW_USEDEFAULT,
                550,
                500,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                g_hThisInstance,
                this_ as *mut core::ffi::c_void,
            );
        }

        // Return creation result
        return !(*this_).m_hMainWnd.is_null();
    }
    pub unsafe fn Run(&mut self) -> i32 {
        let this_: *mut Self = self;
        let mut Msg: MSG = core::mem::zeroed();

        // Pump the message queue
        while GetMessageW(core::ptr::addr_of_mut!(Msg), core::ptr::null_mut(), 0, 0) != 0 {
            TranslateMessage(core::ptr::addr_of_mut!(Msg));
            DispatchMessageW(core::ptr::addr_of_mut!(Msg));
        }

        0
    }
    pub unsafe fn Uninitialize(&mut self) {
        let this_: *mut Self = self;
        // Unregister the window class
        UnregisterClassW((*this_).m_szMainWndClass.GetString(), g_hThisInstance);
    }
    pub unsafe fn OnCreate(&mut self, hwnd: HWND) -> LRESULT {
        let this_: *mut Self = self;
        let mut RetCode: LRESULT;

        RetCode = -1;
        (*this_).m_hMainWnd = hwnd;

        // Store a handle to the main menu
        (*this_).m_hMenu = GetMenu((*this_).m_hMainWnd);

        // Create the toolbar and statusbar
        if (*this_).CreateToolBar() && (*this_).CreateStatusBar() {
            // Create the device view object
            (*this_).m_DeviceView = CDeviceView__new_0((*this_).m_hMainWnd);
            if (*(*this_).m_DeviceView).Initialize() {
                // Do the initial scan
                (*this_).RefreshView((*(*this_).m_DeviceView).GetCurrentView(), true);

                // Display the window according to the user request
                ShowWindow(hwnd, (*this_).m_CmdShow);
                RetCode = 0;
            }
        }

        return RetCode;
    }
    pub unsafe fn OnDestroy(&mut self) -> LRESULT {
        let this_: *mut Self = self;
        // Uninitialize the device view
        (*(*this_).m_DeviceView).Uninitialize();

        // Kill the object
        CDeviceView__delete((*this_).m_DeviceView);
        (*this_).m_DeviceView = core::ptr::null_mut();

        // Clear the user data pointer
        SetWindowLongPtr((*this_).m_hMainWnd, GWLP_USERDATA, 0);

        // Break the message loop
        PostQuitMessage(0);

        return 0;
    }
    pub unsafe fn OnSize(&mut self) -> LRESULT {
        let this_: *mut Self = self;
        let mut rcClient: RECT = core::mem::zeroed();
        let mut rcTool: RECT = core::mem::zeroed();
        let mut rcStatus: RECT = core::mem::zeroed();
        let mut lvHeight: i32;
        let mut iToolHeight: i32;
        let mut iStatusHeight: i32;

        // Autosize the toolbar
        SendMessage((*this_).m_hToolBar, TB_AUTOSIZE, 0, 0);

        // Get the toolbar rect and save the height
        GetWindowRect((*this_).m_hToolBar, core::ptr::addr_of_mut!(rcTool));
        iToolHeight = rcTool.bottom - rcTool.top;

        // Resize the status bar
        SendMessage((*this_).m_hStatusBar, WM_SIZE, 0, 0);

        // Get the statusbar rect and save the height
        GetWindowRect((*this_).m_hStatusBar, core::ptr::addr_of_mut!(rcStatus));
        iStatusHeight = rcStatus.bottom - rcStatus.top;

        // Get the full client rect
        GetClientRect((*this_).m_hMainWnd, core::ptr::addr_of_mut!(rcClient));

        // Calculate the remaining height for the treeview
        lvHeight = rcClient.bottom - iToolHeight - iStatusHeight;

        // Resize the device view
        (*(*this_).m_DeviceView).OnSize(0,
                             iToolHeight,
                             rcClient.right,
                             lvHeight);

        return 0;
    }
    pub unsafe fn OnNotify(&mut self, lParam: LPARAM) -> LRESULT {
        let this_: *mut Self = self;
        let NmHdr: LPNMHDR = lParam as LPNMHDR;
        let mut Ret: LRESULT = 0;

        if (*NmHdr).code == TVN_SELCHANGED {
            let hMenu: HMENU = GetSubMenu((*this_).m_hMenu, 1);
            let mut i: INT = GetMenuItemCount(hMenu) - 1;
            while i >= 0 {
                DeleteMenu(hMenu, (i) as UINT, MF_BYPOSITION);
                i -= 1;
            }
            (*(*this_).m_DeviceView).CreateActionMenu(hMenu, true);
            (*this_).UpdateToolbar();
        } else if (*NmHdr).code == NM_DBLCLK {
            Ret = (*(*this_).m_DeviceView).OnDoubleClick(NmHdr);
        } else if (*NmHdr).code == NM_RCLICK {
            Ret = (*(*this_).m_DeviceView).OnRightClick(NmHdr);
        } else if (*NmHdr).code == NM_RETURN {
            (*(*this_).m_DeviceView).DisplayPropertySheet();
        } else if (*NmHdr).code == TTN_GETDISPINFO {
            let lpttt: LPTOOLTIPTEXT = lParam as LPTOOLTIPTEXT;
            (*lpttt).hinst = g_hThisInstance;

            let idButton: UINT_PTR = (*lpttt).hdr.idFrom;
            if idButton == (IDM_PROPERTIES as UINT_PTR) {
                (*lpttt).lpszText = MAKEINTRESOURCEW!(IDS_TOOLTIP_PROPERTIES);
            } else if idButton == (IDM_SCAN_HARDWARE as UINT_PTR) {
                (*lpttt).lpszText = MAKEINTRESOURCEW!(IDS_TOOLTIP_SCAN);
            } else if idButton == (IDM_ENABLE_DRV as UINT_PTR) {
                (*lpttt).lpszText = MAKEINTRESOURCEW!(IDS_TOOLTIP_ENABLE);
            } else if idButton == (IDM_DISABLE_DRV as UINT_PTR) {
                (*lpttt).lpszText = MAKEINTRESOURCEW!(IDS_TOOLTIP_DISABLE);
            } else if idButton == (IDM_UPDATE_DRV as UINT_PTR) {
                (*lpttt).lpszText = MAKEINTRESOURCEW!(IDS_TOOLTIP_UPDATE);
            } else if idButton == (IDM_UNINSTALL_DRV as UINT_PTR) {
                (*lpttt).lpszText = MAKEINTRESOURCEW!(IDS_TOOLTIP_UNINSTALL);
            }
        }

        Ret
    }
    pub unsafe fn OnContext(&mut self, lParam: LPARAM) -> LRESULT {
        let this_: *mut Self = self;
        return (*(*this_).m_DeviceView).OnContextMenu(lParam);
    }
    pub unsafe fn OnCommand(&mut self, wParam: WPARAM, arg1: LPARAM) -> LRESULT {
        let this_: *mut Self = self;
        let mut RetCode: LRESULT = 0;
        let Msg: WORD;

        // Get the message
        Msg = LOWORD!(wParam);

        match (Msg) as u32 {
            IDM_PROPERTIES | IDM_SCAN_HARDWARE | IDM_ENABLE_DRV | IDM_DISABLE_DRV | IDM_UPDATE_DRV | IDM_UNINSTALL_DRV | IDM_ADD_HARDWARE => {
                (*(*this_).m_DeviceView).OnAction((Msg) as UINT);
            }

            IDM_ACTIONMENU => {
                // Create a popup menu with all the actions for the selected node
                let hMenu: HMENU = CreatePopupMenu();
                (*(*this_).m_DeviceView).CreateActionMenu(hMenu, true);

                // Calculate where to put the menu
                let mut rc: RECT = core::mem::zeroed();
                GetMenuItemRect((*this_).m_hMainWnd, (*this_).m_hMenu, 1, &mut rc);
                let Height: LONG = rc.bottom - rc.top;

                // Display the menu
                TrackPopupMenuEx(hMenu,
                                 TPM_RIGHTBUTTON,
                                 rc.left,
                                 rc.top + Height,
                                 (*this_).m_hMainWnd,
                                 core::ptr::null_mut());

                DestroyMenu(hMenu);
            }

            IDM_DEVBYTYPE => {
                (*this_).RefreshView(DevicesByType, false);
            }

            IDM_DEVBYCONN => {
                (*this_).RefreshView(DevicesByConnection, false);
            }

            IDM_RESBYTYPE => {
                (*this_).RefreshView(ResourcesByType, false);
            }

            IDM_SHOWHIDDEN => {
                // Get the current state
                let CurCheckState: UINT = GetMenuState((*this_).m_hMenu, IDM_SHOWHIDDEN, MF_BYCOMMAND);
                if CurCheckState == MF_CHECKED {
                    (*(*this_).m_DeviceView).SetHiddenDevices(false);
                    CheckMenuItem((*this_).m_hMenu, IDM_SHOWHIDDEN, MF_BYCOMMAND | MF_UNCHECKED);
                } else if CurCheckState == MF_UNCHECKED {
                    (*(*this_).m_DeviceView).SetHiddenDevices(true);
                    CheckMenuItem((*this_).m_hMenu, IDM_SHOWHIDDEN, MF_BYCOMMAND | MF_CHECKED);
                }
                // Refresh the device view
                let view = (*(*this_).m_DeviceView).GetCurrentView();
                (*this_).RefreshView(view, false);
            }

            IDM_ABOUT => {
                let mut szAppName: CAtlStringW = CStringW::new();
                let mut szAppAuthors: CAtlStringW = CStringW::new();

                if (szAppName.LoadStringFrom(((g_hThisInstance)).cast(), IDS_APPNAME)) == 0 {
                    szAppName = CStringW::from_ptr(CPP_COM_WSTR_DD46EF511AA6.as_ptr());
                }
                if (szAppAuthors.LoadStringFrom(((g_hThisInstance)).cast(), IDS_APP_AUTHORS)) == 0 {
                    szAppAuthors = CStringW::from_ptr(CPP_COM_WSTR_96A296D224F2.as_ptr());
                }
                ShellAboutW((*this_).m_hMainWnd, szAppName.GetString(), szAppAuthors.GetString(),
                            LoadIconW(g_hThisInstance, MAKEINTRESOURCEW!(IDI_MAIN_ICON)));

                // Set focus back to the treeview
                (*(*this_).m_DeviceView).SetFocus();
            }

            IDM_EXIT => {
                // Post a close message to the window
                PostMessageW((*this_).m_hMainWnd,
                             WM_CLOSE,
                             0,
                             0);
            }

            _ => {
                // We didn't handle it
                RetCode = -1;
            }
        }

        RetCode
    }
    pub unsafe fn OnActivate(&mut self) {
        let this_: *mut Self = self;
        (*(*this_).m_DeviceView).SetFocus();
    }
    pub unsafe fn CreateToolBar(&mut self) -> bool {
        let this_: *mut Self = self;
        let mut TbAddBitmap: TBADDBITMAP = core::mem::zeroed();

        let dwStyles: DWORD = WS_CHILDWINDOW | TBSTYLE_FLAT | TBSTYLE_WRAPABLE | TBSTYLE_TOOLTIPS | CCS_NODIVIDER;
        let dwExStyles: DWORD = WS_EX_LEFT | WS_EX_LTRREADING | WS_EX_RIGHTSCROLLBAR;

        // Create the toolbar window
        (*this_).m_hToolBar = CreateWindowExW(dwExStyles,
                                     TOOLBARCLASSNAME,
                                     core::ptr::null_mut(),
                                     dwStyles,
                                     0, 0, 0, 0,
                                     (*this_).m_hMainWnd,
                                     IDC_TOOLBAR as HMENU,
                                     g_hThisInstance,
                                     core::ptr::null_mut());
        if (*this_).m_hToolBar == core::ptr::null_mut() {
            return ((FALSE) != 0);
        }

        // Don't show clipped buttons
        SendMessageW((*this_).m_hToolBar,
                     TB_SETEXTENDEDSTYLE,
                     0,
                     (TBSTYLE_EX_HIDECLIPPEDBUTTONS) as LPARAM);

        SendMessageW((*this_).m_hToolBar, TB_SETBITMAPSIZE, 0, (MAKELONG!(16, 16)) as LPARAM);

        // Set the struct size, the toobar needs this...
        SendMessageW((*this_).m_hToolBar,
                     TB_BUTTONSTRUCTSIZE,
                     (core::mem::size_of::<TBBUTTON>()) as WPARAM,
                     0);

        TbAddBitmap.hInst = g_hThisInstance;
        TbAddBitmap.nID = (IDB_TOOLBAR as _);
        SendMessageW((*this_).m_hToolBar, TB_ADDBITMAP, (_countof!(TbButtons)) as WPARAM, core::ptr::addr_of_mut!(TbAddBitmap) as LPARAM);

        SendMessageW((*this_).m_hToolBar, TB_ADDBUTTONSW, (_countof!(TbButtons)) as WPARAM, core::ptr::addr_of!(TbButtons) as LPARAM);
        SendMessageW((*this_).m_hToolBar, TB_AUTOSIZE, 0, 0);

        if 1 != 0 {
            ShowWindow((*this_).m_hToolBar, (SW_SHOW as i32));
        }

        return ((TRUE) != 0);
    }
    pub unsafe fn CreateStatusBar(&mut self) -> bool {
        let this_: *mut Self = self;
        let mut StatWidths: [i32; 2] = [110, -1]; // widths of status bar
        let mut bRet: bool = ((FALSE) != 0);

        // Create the status bar
        (*this_).m_hStatusBar = CreateWindowExW(0,
                                       STATUSCLASSNAME,
                                       core::ptr::null_mut(),
                                       WS_CHILD | WS_VISIBLE | SBARS_SIZEGRIP,
                                       0, 0, 0, 0,
                                       (*this_).m_hMainWnd,
                                       IDC_STATUSBAR as HMENU,
                                       g_hThisInstance,
                                       core::ptr::null_mut());
        if !(*this_).m_hStatusBar.is_null() {
            // Set the width
            bRet = (SendMessageW((*this_).m_hStatusBar,
                                 SB_SETPARTS,
                                 (core::mem::size_of::<[i32; 2]>() / core::mem::size_of::<i32>()) as WPARAM,
                                 core::ptr::addr_of_mut!(StatWidths) as LPARAM) != 0);
        }

        return bRet;
    }
    pub unsafe fn UpdateToolbar(&mut self) {
        let this_: *mut Self = self;
        let mut State: WORD;

        let Node: *mut CNode = (*(*this_).m_DeviceView).GetSelectedNode();

        // properties button
        if (*Node).HasProperties() {
            State = (TBSTATE_ENABLED) as WORD;
        } else {
            State = (TBSTATE_HIDDEN) as WORD;
        }
        SendMessageW((*this_).m_hToolBar, TB_SETSTATE, (IDM_PROPERTIES) as WPARAM, MAKELPARAM!(State, 0));
        SendMessageW((*this_).m_hToolBar, TB_SETSTATE, (IDM_UPDATE_DRV) as WPARAM, MAKELPARAM!(State, 0)); //hack
        SendMessageW((*this_).m_hToolBar, TB_SETSTATE, (IDM_UNINSTALL_DRV) as WPARAM, MAKELPARAM!(State, 0)); // hack

        // enable driver button
        if (*Node).GetNodeType() == DeviceNode
            && (*CDeviceNode__dynamic_cast(Node)).IsDisabled()
        {
            State = (TBSTATE_ENABLED) as WORD;
        } else {
            State = (TBSTATE_HIDDEN) as WORD;
        }
        SendMessageW((*this_).m_hToolBar, TB_SETSTATE, (IDM_ENABLE_DRV) as WPARAM, MAKELPARAM!(State, 0));

        // disable driver button
        if (*Node).GetNodeType() == DeviceNode
            && (*CDeviceNode__dynamic_cast(Node)).CanDisable()
            && !(*CDeviceNode__dynamic_cast(Node)).IsDisabled()
        {
            State = (TBSTATE_ENABLED) as WORD;
        } else {
            State = (TBSTATE_HIDDEN) as WORD;
        }
        SendMessageW((*this_).m_hToolBar, TB_SETSTATE, (IDM_DISABLE_DRV) as WPARAM, MAKELPARAM!(State, 0));
    }
    pub unsafe fn StatusBarLoadString(&mut self, hStatusBar: HWND, PartId: INT, hInstance: HINSTANCE, uID: UINT) -> bool {
        let this_: *mut Self = self;
        let mut szMessage: CStringW = CStringW::new();
        let mut bRet: bool = false;

        // Load the string
        if szMessage.LoadStringFrom((hInstance).cast(), uID) != 0 {
            // Show the string on the status bar
            bRet = (SendMessageW(hStatusBar,
                                 (SB_SETTEXT) as UINT,
                                 PartId as WPARAM,
                                 szMessage.GetBuffer(0) as LPARAM) != 0);
        }

        return bRet;
    }
    pub unsafe fn UpdateStatusBar(&mut self, InMenuLoop: bool) {
        let this_: *mut Self = self;
        SendMessageW(
            (*this_).m_hStatusBar,
            SB_SIMPLE,
            InMenuLoop as WPARAM,
            0,
        );
    }
    pub unsafe fn MainWndMenuHint(&mut self, CmdId: WORD, mut HintArray: *const MENU_HINT, HintsCount: DWORD, DefHintId: UINT) -> bool {
        let this_: *mut Self = self;
        let mut Found: bool = false;
        let mut LastHint: *const MENU_HINT;
        let mut HintId: UINT = DefHintId;

        LastHint = HintArray.add(HintsCount as usize);
        while HintArray != LastHint {
            if (*HintArray).CmdId == CmdId {
                HintId = (*HintArray).HintId;
                Found = true;
                break;
            }
            HintArray = HintArray.add(1);
        }

        (*this_).StatusBarLoadString((*this_).m_hStatusBar,
                            (SB_SIMPLEID) as INT,
                            g_hThisInstance,
                            HintId);

        return Found;
    }
    pub unsafe fn RefreshView(&mut self, Type: ViewType, ScanForChanges: bool) -> bool {
        let this_: *mut Self = self;
        let mut CheckId: UINT = 0;

        // Refreshed the cached view
        (*(*this_).m_DeviceView).Refresh(Type, ScanForChanges, true);

        // Get the menu item id
        match Type {
            DevicesByType => {
                CheckId = IDM_DEVBYTYPE;
            }

            DevicesByConnection => {
                CheckId = IDM_DEVBYCONN;
            }

            ResourcesByType => {
                CheckId = IDM_RESBYTYPE;
            }

            ResourcesByConnection => {
                CheckId = IDM_RESBYCONN;
            }

            _ => {
                ATLASSERT!(FALSE);
            }
        }

        // Set the new check item
        CheckMenuRadioItem((*this_).m_hMenu,
                           IDM_DEVBYTYPE,
                           IDM_RESBYCONN,
                           CheckId,
                           MF_BYCOMMAND);

        return true;
    }
}
