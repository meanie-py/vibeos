use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]
pub static mut hInst: HINSTANCE = ::core::ptr::null::<HINSTANCE__>() as *mut HINSTANCE__;

#[no_mangle]
pub static mut szTitle: [TCHAR; 100] = [0; 100];

#[no_mangle]
pub static mut szWindowClass: [TCHAR; 100] = [0; 100];

#[no_mangle]
pub static mut hMainWnd: HWND = ::core::ptr::null::<HWND__>() as *mut HWND__;

#[no_mangle]
pub static mut hDisplayWnd: HWND = ::core::ptr::null::<HWND__>() as *mut HWND__;

#[no_mangle]
pub static mut hEditWnd: HWND = ::core::ptr::null::<HWND__>() as *mut HWND__;

#[no_mangle]
pub static mut strComPort: [TCHAR; 260] = unsafe {
    ::core::mem::transmute::<
        [u8; 520],
        [TCHAR; 260],
    >(
        *b"C\0O\0M\x001\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    )
};

#[no_mangle]
pub static mut strBaudRate: [TCHAR; 260] = unsafe {
    ::core::mem::transmute::<
        [u8; 520],
        [TCHAR; 260],
    >(
        *b"1\x001\x005\x002\x000\x000\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    )
};

#[no_mangle]
pub static mut strCaptureFileName: [TCHAR; 260] = unsafe {
    ::core::mem::transmute::<
        [u8; 520],
        [TCHAR; 260],
    >(
        *b"\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    )
};

#[no_mangle]
pub static mut bConnected: BOOL = FALSE as BOOL;

#[no_mangle]
pub static mut bCapturing: BOOL = FALSE as BOOL;

#[no_mangle]
pub static mut bLocalEcho: BOOL = FALSE as BOOL;

#[no_mangle]
pub static mut hCaptureFile: HANDLE =
    ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void;

#[no_mangle]
pub static mut dwThreadId: DWORD = 0 as DWORD;

pub const MAX_LOADSTRING: usize = 100;

#[no_mangle]
pub unsafe extern "system" fn wWinMain(
    hInstance: HINSTANCE,
    hPrevInstance: HINSTANCE,
    lpCmdLine: LPTSTR,
    nCmdShow: i32,
) -> i32 {
    // TODO: Place code here.
    let mut msg: MSG = core::mem::zeroed();
    let mut hAccelTable: HACCEL = core::ptr::null_mut();

    UNREFERENCED_PARAMETER!(lpCmdLine);
    UNREFERENCED_PARAMETER!(hPrevInstance);

    // Initialize global strings
    LoadString(hInstance, IDS_APP_TITLE, core::ptr::addr_of_mut!(szTitle) as LPTSTR, MAX_LOADSTRING as i32);
    LoadString(hInstance, IDC_FDEBUG, core::ptr::addr_of_mut!(szWindowClass) as LPTSTR, MAX_LOADSTRING as i32);
    MyRegisterClass(hInstance);

    // Perform application initialization:
    if InitInstance(hInstance, nCmdShow) == 0 {
        return FALSE as i32;
    }

    hAccelTable = LoadAccelerators(hInstance, IDC_FDEBUG as LPCTSTR);

    // Main message loop:
    while GetMessage(core::ptr::addr_of_mut!(msg), core::ptr::null_mut(), 0, 0) != 0 {
        if TranslateAccelerator(hMainWnd, hAccelTable, core::ptr::addr_of_mut!(msg)) == 0 {
            TranslateMessage(core::ptr::addr_of_mut!(msg));
            DispatchMessage(core::ptr::addr_of_mut!(msg));
        }
    }

    return msg.wParam as i32;
}
#[no_mangle]
pub unsafe extern "C" fn MyRegisterClass(hInstance: HINSTANCE) -> ATOM {
    let mut wcex: WNDCLASSEX = core::mem::zeroed();

    wcex.cbSize = core::mem::size_of::<WNDCLASSEX>() as UINT;

    wcex.style = CS_HREDRAW | CS_VREDRAW;
    wcex.lpfnWndProc = Some(WndProc);
    wcex.cbClsExtra = 0;
    wcex.cbWndExtra = 0;
    wcex.hInstance = hInstance;
    wcex.hIcon = LoadIcon(hInstance, MAKEINTRESOURCE!(IDI_FDEBUG));
    wcex.hCursor = LoadCursor(core::ptr::null_mut(), IDC_ARROW);
    wcex.hbrBackground = core::ptr::null_mut(); //(HBRUSH)(COLOR_WINDOW+1);
    wcex.lpszMenuName = MAKEINTRESOURCE!(IDC_FDEBUG);
    wcex.lpszClassName = core::ptr::addr_of_mut!(szWindowClass) as *mut TCHAR as LPCTSTR;
    wcex.hIconSm = LoadImage(
        hInstance,
        MAKEINTRESOURCE!(IDI_FDEBUG),
        IMAGE_ICON,
        16,
        16,
        LR_SHARED,
    ) as HICON;

    return RegisterClassEx(core::ptr::addr_of_mut!(wcex));
}
#[no_mangle]
pub unsafe extern "C" fn InitInstance(hInstance: HINSTANCE, nCmdShow: i32) -> BOOL {
    let mut hWnd: HWND;

    hInst = hInstance;

    hWnd = CreateWindow!(
        addr_of_mut!(szWindowClass) as *mut TCHAR as LPCTSTR,
        addr_of_mut!(szTitle) as *mut TCHAR as LPCTSTR,
        WS_OVERLAPPEDWINDOW,
        CW_USEDEFAULT,
        0,
        CW_USEDEFAULT,
        0,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        hInstance,
        core::ptr::null_mut(),
    );

    if hWnd.is_null() {
        return FALSE as BOOL;
    }

    hMainWnd = hWnd;

    ShowWindow(hWnd, nCmdShow);
    UpdateWindow(hWnd);

    return TRUE as BOOL;
}
#[no_mangle]
pub unsafe extern "system" fn WndProc(hWnd: HWND, message: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT {
    let mut wmId: ::core::ffi::c_int = 0;
    let mut wmEvent: ::core::ffi::c_int = 0;
    let mut ps: PAINTSTRUCT = core::mem::zeroed();
    let mut hdc: HDC = core::ptr::null_mut();
    let mut rc: RECT = core::mem::zeroed();
    let mut WndText: [TCHAR; MAX_PATH as usize] = [0; MAX_PATH as usize];
    let mut Index: DWORD = 0;
    let mut ncm: NONCLIENTMETRICS = core::mem::zeroed();
    let mut hFont: HFONT = core::ptr::null_mut();

    match message {
        WM_CREATE => {
            hEditWnd = CreateWindowEx(
                WS_EX_CLIENTEDGE as DWORD,
                ['E' as u16, 'D' as u16, 'I' as u16, 'T' as u16, 0].as_ptr() as LPCTSTR,
                [0u16].as_ptr() as LPCTSTR,
                (WS_CHILD | WS_VISIBLE | WS_VSCROLL | ES_AUTOHSCROLL | ES_LEFT | ES_MULTILINE) as DWORD,
                0,
                0,
                0,
                0,
                hWnd,
                core::ptr::null_mut(),
                hInst,
                core::ptr::null_mut(),
            );
            hDisplayWnd = CreateWindowEx(
                WS_EX_CLIENTEDGE as DWORD,
                ['E' as u16, 'D' as u16, 'I' as u16, 'T' as u16, 0].as_ptr() as LPCTSTR,
                [0u16].as_ptr() as LPCTSTR,
                (WS_CHILD | WS_VISIBLE | WS_HSCROLL | WS_VSCROLL | ES_MULTILINE) as DWORD,
                0,
                0,
                0,
                0,
                hWnd,
                core::ptr::null_mut(),
                hInst,
                core::ptr::null_mut(),
            );

            ZeroMemory!(core::ptr::addr_of_mut!(ncm) as PVOID, core::mem::size_of::<NONCLIENTMETRICS>());
            ncm.cbSize = core::mem::size_of::<NONCLIENTMETRICS>() as UINT;
            SystemParametersInfo(
                SPI_GETNONCLIENTMETRICS as UINT,
                core::mem::size_of::<NONCLIENTMETRICS>() as UINT,
                core::ptr::addr_of_mut!(ncm) as PVOID,
                0 as UINT,
            );

            hFont = CreateFontIndirect(core::ptr::addr_of_mut!(ncm.lfMessageFont));

            SendMessage(hEditWnd, WM_SETFONT as UINT, hFont as WPARAM, TRUE as LPARAM);
            SendMessage(hDisplayWnd, WM_SETFONT as UINT, hFont as WPARAM, TRUE as LPARAM);
        }
        WM_COMMAND => {
            'wm_command: {
                wmId = LOWORD!(wParam) as ::core::ffi::c_int;
                wmEvent = HIWORD!(wParam) as ::core::ffi::c_int;

                if (lParam == (hEditWnd as LPARAM)) && wmEvent == EN_CHANGE as ::core::ffi::c_int {
                    GetWindowText(hEditWnd, core::ptr::addr_of_mut!(WndText) as LPTSTR, MAX_PATH as ::core::ffi::c_int);

                    if _tcslen(core::ptr::addr_of_mut!(WndText) as *mut TCHAR) > (0 as usize) {
                        SetWindowText(hEditWnd, [0u16].as_ptr() as LPCTSTR);

                        if bConnected == 0 {
                            MessageBox(
                                hWnd,
                                [
                                    'Y' as u16, 'o' as u16, 'u' as u16, ' ' as u16, 'a' as u16, 'r' as u16, 'e' as u16,
                                    ' ' as u16, 'n' as u16, 'o' as u16, 't' as u16, ' ' as u16, 'c' as u16, 'u' as u16,
                                    'r' as u16, 'r' as u16, 'e' as u16, 'n' as u16, 't' as u16, 'l' as u16, 'y' as u16,
                                    ' ' as u16, 'c' as u16, 'o' as u16, 'n' as u16, 'n' as u16, 'e' as u16, 'c' as u16,
                                    't' as u16, 'e' as u16, 'd' as u16, '!' as u16, 0,
                                ].as_ptr() as LPCTSTR,
                                ['E' as u16, 'r' as u16, 'r' as u16, 'o' as u16, 'r' as u16, 0].as_ptr() as LPCTSTR,
                                (MB_OK | MB_ICONSTOP) as UINT,
                            );
                            break 'wm_command;
                        }

                        Index = 0 as DWORD;
                        while (Index as usize) < (_tcslen(core::ptr::addr_of_mut!(WndText) as *mut TCHAR) as usize) {
                            if dwThreadId != 0 {
                                PostThreadMessage(
                                    dwThreadId,
                                    WM_CHAR as UINT,
                                    WndText[Index as usize] as WPARAM,
                                    0 as LPARAM,
                                );
                            }
                            Index = Index.wrapping_add(1);
                        }
                    }
                }

                // Parse the menu selections:
                match wmId as u32 {
                    IDM_ABOUT => {
                        DialogBox!(
                            hInst,
                            IDD_ABOUTBOX as LPCTSTR,
                            hWnd,
                            Some(About as unsafe extern "system" fn(HWND, UINT, WPARAM, LPARAM) -> INT_PTR),
                        );
                    }
                    IDM_EXIT => {
                        DestroyWindow(hWnd);
                    }
                    IDM_FILE_CLEARDISPLAY => {
                        SetWindowText(hDisplayWnd, [0u16].as_ptr() as LPCTSTR);
                    }
                    IDM_FILE_CONNECT => {
                        if bConnected != 0 {
                            MessageBox(
                                hWnd,
                                ['Y' as u16, 'o' as u16, 'u' as u16, ' ' as u16, 'a' as u16, 'r' as u16, 'e' as u16,
                                 ' ' as u16, 'a' as u16, 'l' as u16, 'r' as u16, 'e' as u16, 'a' as u16, 'd' as u16,
                                 'y' as u16, ' ' as u16, 'c' as u16, 'o' as u16, 'n' as u16, 'n' as u16, 'e' as u16,
                                 'c' as u16, 't' as u16, 'e' as u16, 'd' as u16, '!' as u16, 0].as_ptr() as LPCTSTR,
                                ['E' as u16, 'r' as u16, 'r' as u16, 'o' as u16, 'r' as u16, 0].as_ptr() as LPCTSTR,
                                (MB_OK | MB_ICONSTOP) as UINT,
                            );
                        } else {
                            if DialogBox!(
                                hInst,
                                IDD_CONNECTION as LPCTSTR,
                                hWnd,
                                Some(ConnectionDialogProc as unsafe extern "system" fn(HWND, UINT, WPARAM, LPARAM) -> INT_PTR),
                            ) == IDOK as INT_PTR {
                                bConnected = TRUE as BOOL;
                                EnableFileMenuItemByID(IDM_FILE_DISCONNECT as UINT, TRUE as BOOL);
                                EnableFileMenuItemByID(IDM_FILE_CONNECT as UINT, FALSE as BOOL);
                                _beginthread(
                                    Some(Rs232Thread as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()),
                                    0 as ::core::ffi::c_uint,
                                    core::ptr::null_mut(),
                                );
                            }
                        }
                    }
                    IDM_FILE_DISCONNECT => {
                        if bConnected != 0 {
                            bConnected = FALSE as BOOL;
                            EnableFileMenuItemByID(IDM_FILE_DISCONNECT as UINT, FALSE as BOOL);
                            EnableFileMenuItemByID(IDM_FILE_CONNECT as UINT, TRUE as BOOL);
                        } else {
                            MessageBox(
                                hWnd,
                                ['Y' as u16, 'o' as u16, 'u' as u16, ' ' as u16, 'a' as u16, 'r' as u16, 'e' as u16,
                                 ' ' as u16, 'n' as u16, 'o' as u16, 't' as u16, ' ' as u16, 'c' as u16, 'u' as u16,
                                 'r' as u16, 'r' as u16, 'e' as u16, 'n' as u16, 't' as u16, 'l' as u16, 'y' as u16,
                                 ' ' as u16, 'c' as u16, 'o' as u16, 'n' as u16, 'n' as u16, 'e' as u16, 'c' as u16,
                                 't' as u16, 'e' as u16, 'd' as u16, '!' as u16, 0].as_ptr() as LPCTSTR,
                                ['E' as u16, 'r' as u16, 'r' as u16, 'o' as u16, 'r' as u16, 0].as_ptr() as LPCTSTR,
                                (MB_OK | MB_ICONSTOP) as UINT,
                            );
                        }
                    }
                    IDM_FILE_STARTCAPTURE => {
                        if DialogBox!(
                            hInst,
                            IDD_CAPTURE as LPCTSTR,
                            hWnd,
                            Some(CaptureDialogProc as unsafe extern "system" fn(HWND, UINT, WPARAM, LPARAM) -> INT_PTR),
                        ) == IDOK as INT_PTR {
                            bCapturing = TRUE as BOOL;
                            EnableFileMenuItemByID(IDM_FILE_STOPCAPTURE as UINT, TRUE as BOOL);
                            EnableFileMenuItemByID(IDM_FILE_STARTCAPTURE as UINT, FALSE as BOOL);
                            hCaptureFile = CreateFile(
                                core::ptr::addr_of_mut!(strCaptureFileName) as LPCTSTR,
                                FILE_APPEND_DATA as DWORD,
                                (FILE_SHARE_READ | FILE_SHARE_WRITE) as DWORD,
                                core::ptr::null_mut(),
                                OPEN_ALWAYS as DWORD,
                                FILE_ATTRIBUTE_NORMAL as DWORD,
                                core::ptr::null_mut(),
                            );
                        }
                    }
                    IDM_FILE_STOPCAPTURE => {
                        if bCapturing != 0 {
                            bCapturing = FALSE as BOOL;
                            EnableFileMenuItemByID(IDM_FILE_STOPCAPTURE as UINT, FALSE as BOOL);
                            EnableFileMenuItemByID(IDM_FILE_STARTCAPTURE as UINT, TRUE as BOOL);
                            CloseHandle(hCaptureFile);
                            hCaptureFile = core::ptr::null_mut();
                        }
                    }
                    IDM_FILE_LOCALECHO => {
                        if bLocalEcho != 0 {
                            bLocalEcho = FALSE as BOOL;
                            CheckLocalEchoMenuItem(bLocalEcho);
                        } else {
                            bLocalEcho = TRUE as BOOL;
                            CheckLocalEchoMenuItem(bLocalEcho);
                        }
                    }
                    _ => {
                        return DefWindowProc(hWnd, message, wParam, lParam);
                    }
                }
            }
        }
        WM_PAINT => {
            hdc = BeginPaint(hWnd, core::ptr::addr_of_mut!(ps));
            let _ = hdc; // FIXME
            EndPaint(hWnd, core::ptr::addr_of_mut!(ps));
        }
        WM_SIZE => {
            GetClientRect(hWnd, core::ptr::addr_of_mut!(rc));

            MoveWindow(
                hDisplayWnd,
                rc.left,
                rc.top,
                rc.right - rc.left,
                rc.bottom - rc.top - 20,
                TRUE as BOOL,
            );
            MoveWindow(
                hEditWnd,
                rc.left,
                rc.bottom - 20,
                rc.right - rc.left,
                20,
                TRUE as BOOL,
            );
        }
        WM_DESTROY => {
            PostQuitMessage(0);
        }
        _ => {
            return DefWindowProc(hWnd, message, wParam, lParam);
        }
    }
    return 0 as LRESULT;
}
#[no_mangle]
pub unsafe extern "system" fn About(hDlg: HWND, message: UINT, wParam: WPARAM, lParam: LPARAM) -> INT_PTR {
    let mut hLicenseEditWnd: HWND = core::ptr::null_mut();
    let mut strLicense: [TCHAR; 0x1000] = [0; 0x1000];

    UNREFERENCED_PARAMETER!(lParam);

    match message {
        WM_INITDIALOG => {
            hLicenseEditWnd = GetDlgItem(hDlg, IDC_LICENSE_EDIT as c_int);

            LoadString(
                hInst,
                IDS_LICENSE as UINT,
                core::ptr::addr_of_mut!(strLicense) as LPTSTR,
                0x1000 as c_int,
            );

            SetWindowText(
                hLicenseEditWnd,
                core::ptr::addr_of_mut!(strLicense) as LPCTSTR,
            );

            return TRUE as INT_PTR;
        }
        WM_COMMAND => {
            if LOWORD!(wParam) as UINT == IDOK as UINT
                || LOWORD!(wParam) as UINT == IDCANCEL as UINT
            {
                EndDialog(hDlg, LOWORD!(wParam) as INT_PTR);
                return TRUE as INT_PTR;
            }
        }
        _ => {}
    }
    return FALSE as INT_PTR;
}
#[no_mangle]
pub unsafe extern "system" fn ConnectionDialogProc(hDlg: HWND, message: UINT, wParam: WPARAM, lParam: LPARAM) -> INT_PTR {
    UNREFERENCED_PARAMETER!(lParam);

    match message {
        WM_INITDIALOG => {
            SetWindowText(GetDlgItem(hDlg, IDC_COMPORT as ::core::ffi::c_int), core::ptr::addr_of_mut!(strComPort) as *mut TCHAR as LPCTSTR);
            SetWindowText(GetDlgItem(hDlg, IDC_BAUTRATE as ::core::ffi::c_int), core::ptr::addr_of_mut!(strBaudRate) as *mut TCHAR as LPCTSTR);

            return TRUE as INT_PTR;
        }
        WM_COMMAND => {
            if LOWORD!(wParam) as ::core::ffi::c_int == IDOK as ::core::ffi::c_int {
                GetWindowText(GetDlgItem(hDlg, IDC_COMPORT as ::core::ffi::c_int), core::ptr::addr_of_mut!(strComPort) as LPTSTR, MAX_PATH as ::core::ffi::c_int);
                GetWindowText(GetDlgItem(hDlg, IDC_BAUTRATE as ::core::ffi::c_int), core::ptr::addr_of_mut!(strBaudRate) as LPTSTR, MAX_PATH as ::core::ffi::c_int);
            }

            if LOWORD!(wParam) as ::core::ffi::c_int == IDOK as ::core::ffi::c_int || LOWORD!(wParam) as ::core::ffi::c_int == IDCANCEL as ::core::ffi::c_int {
                EndDialog(hDlg, LOWORD!(wParam) as INT_PTR);
                return TRUE as INT_PTR;
            }
        }
        _ => {}
    }
    return FALSE as INT_PTR;
}
#[no_mangle]
pub unsafe extern "system" fn CaptureDialogProc(hDlg: HWND, message: UINT, wParam: WPARAM, lParam: LPARAM) -> INT_PTR {
    let mut ofn: OPENFILENAME = core::mem::zeroed();

    UNREFERENCED_PARAMETER!(lParam);

    if message == WM_INITDIALOG {
        SetWindowText(GetDlgItem(hDlg, IDC_CAPTUREFILENAME as i32), core::ptr::addr_of_mut!(strCaptureFileName) as *mut TCHAR as LPCWSTR);

        return TRUE as INT_PTR;
    } else if message == WM_COMMAND {
        if LOWORD!(wParam) as i32 == IDC_BROWSE as i32 {
            ZeroMemory!(core::ptr::addr_of_mut!(ofn) as *mut core::ffi::c_void, core::mem::size_of::<OPENFILENAME>());
            ofn.lStructSize = core::mem::size_of::<OPENFILENAME>() as DWORD;
            ofn.hwndOwner = hDlg;
            ofn.hInstance = hInst;
            ofn.lpstrFilter = core::ptr::null();
            ofn.lpstrCustomFilter = core::ptr::null_mut();
            ofn.nMaxCustFilter = 0;
            ofn.nFilterIndex = 0;
            ofn.lpstrFile = core::ptr::addr_of_mut!(strCaptureFileName) as *mut TCHAR as LPWSTR;
            ofn.nMaxFile = MAX_PATH;
            ofn.lpstrFileTitle = core::ptr::null_mut();
            ofn.nMaxFileTitle = 0;
            ofn.lpstrInitialDir = core::ptr::null();
            ofn.lpstrTitle = core::ptr::null();
            ofn.Flags = OFN_HIDEREADONLY | OFN_NOREADONLYRETURN;

            if GetOpenFileName(core::ptr::addr_of_mut!(ofn)) != 0 {
                SetWindowText(GetDlgItem(hDlg, IDC_CAPTUREFILENAME as i32), core::ptr::addr_of_mut!(strCaptureFileName) as *mut TCHAR as LPCWSTR);
            }
        }

        if LOWORD!(wParam) as i32 == IDOK as i32 {
            GetWindowText(GetDlgItem(hDlg, IDC_CAPTUREFILENAME as i32), core::ptr::addr_of_mut!(strCaptureFileName) as *mut TCHAR as LPWSTR, MAX_PATH as i32);
        }

        if LOWORD!(wParam) as i32 == IDOK as i32 || LOWORD!(wParam) as i32 == IDCANCEL as i32 {
            EndDialog(hDlg, LOWORD!(wParam) as INT_PTR);
            return TRUE as INT_PTR;
        }
    }
    return FALSE as INT_PTR;
}
#[no_mangle]
pub unsafe extern "C" fn EnableFileMenuItemByID(Id: UINT, Enable: BOOL) {
    let mut hMenuBar: HMENU = core::ptr::null_mut();
    let mut hFileMenu: HMENU = core::ptr::null_mut();
    hMenuBar = GetMenu(hMainWnd);
    hFileMenu = GetSubMenu(hMenuBar, 0);
    EnableMenuItem(hFileMenu, Id, (MF_BYCOMMAND | (if Enable != 0 { MF_ENABLED } else { MF_GRAYED })) as UINT);
}
#[no_mangle]
pub unsafe extern "C" fn CheckLocalEchoMenuItem(Checked: BOOL) {
    let mut hMenuBar: HMENU = core::ptr::null_mut();
    let mut hFileMenu: HMENU = core::ptr::null_mut();

    hMenuBar = GetMenu(hMainWnd);
    hFileMenu = GetSubMenu(hMenuBar, 0);
    CheckMenuItem(hFileMenu, IDM_FILE_LOCALECHO, (MF_BYCOMMAND | (if Checked != 0 { MF_CHECKED } else { MF_UNCHECKED })) as UINT);
}
#[no_mangle]
pub unsafe extern "C" fn Rs232Thread(Parameter: *mut core::ffi::c_void) {
    let mut Byte: BYTE = 0;
    let mut String: [TCHAR; MAX_PATH as usize] = [0; MAX_PATH as usize];
    let mut msg: MSG = core::mem::zeroed();
    let mut dwNumberOfBytesWritten: DWORD = 0;

    // "Error opening port!"
    let szErrOpen: [u16; 20] = [
        'E' as u16, 'r' as u16, 'r' as u16, 'o' as u16, 'r' as u16, ' ' as u16,
        'o' as u16, 'p' as u16, 'e' as u16, 'n' as u16, 'i' as u16, 'n' as u16,
        'g' as u16, ' ' as u16, 'p' as u16, 'o' as u16, 'r' as u16, 't' as u16,
        '!' as u16, 0u16,
    ];
    // "Error"
    let szError: [u16; 6] = [
        'E' as u16, 'r' as u16, 'r' as u16, 'o' as u16, 'r' as u16, 0u16,
    ];
    // "Error configuring port!"
    let szErrConfig: [u16; 24] = [
        'E' as u16, 'r' as u16, 'r' as u16, 'o' as u16, 'r' as u16, ' ' as u16,
        'c' as u16, 'o' as u16, 'n' as u16, 'f' as u16, 'i' as u16, 'g' as u16,
        'u' as u16, 'r' as u16, 'i' as u16, 'n' as u16, 'g' as u16, ' ' as u16,
        'p' as u16, 'o' as u16, 'r' as u16, 't' as u16, '!' as u16, 0u16,
    ];
    // "%s,n,8,1"
    let szFmtBaud: [u16; 9] = [
        '%' as u16, 's' as u16, ',' as u16, 'n' as u16, ',' as u16,
        '8' as u16, ',' as u16, '1' as u16, 0u16,
    ];
    // "%c"
    let szFmtChar: [u16; 3] = ['%' as u16, 'c' as u16, 0u16];

    UNREFERENCED_PARAMETER!(Parameter);

    dwThreadId = GetCurrentThreadId();

    if !(Rs232OpenPortWin32(core::ptr::addr_of_mut!(strComPort) as *mut TCHAR) != 0) {
        MessageBox(
            hMainWnd,
            szErrOpen.as_ptr(),
            szError.as_ptr(),
            MB_OK | MB_ICONSTOP,
        );
        bConnected = FALSE as BOOL;
        return;
    }

    _stprintf(
        core::ptr::addr_of_mut!(String) as *mut TCHAR,
        szFmtBaud.as_ptr(),
        core::ptr::addr_of_mut!(strBaudRate) as *mut TCHAR,
    );
    if !(Rs232ConfigurePortWin32(core::ptr::addr_of_mut!(String) as *mut TCHAR) != 0) {
        MessageBox(
            hMainWnd,
            szErrConfig.as_ptr(),
            szError.as_ptr(),
            MB_OK | MB_ICONSTOP,
        );
        bConnected = FALSE as BOOL;
        return;
    }

    while bConnected != 0 {
        if PeekMessage(
            core::ptr::addr_of_mut!(msg),
            core::ptr::null_mut(),
            0,
            0,
            PM_REMOVE,
        ) != 0
        {
            if msg.message == WM_CHAR {
                Rs232WriteByteWin32(msg.wParam as BYTE);

                if bLocalEcho != 0 && msg.wParam != ('\r' as u16 as WPARAM) {
                    PostMessage(
                        hDisplayWnd,
                        WM_CHAR,
                        msg.wParam,
                        0 as LPARAM,
                    );

                    if !hCaptureFile.is_null() {
                        WriteFile(
                            hCaptureFile,
                            core::ptr::addr_of_mut!(msg.wParam) as LPCVOID,
                            core::mem::size_of::<TCHAR>() as DWORD,
                            core::ptr::addr_of_mut!(dwNumberOfBytesWritten),
                            core::ptr::null_mut(),
                        );
                    }
                }
            }
        }

        if Rs232ReadByteWin32(core::ptr::addr_of_mut!(Byte)) != 0 {
            _stprintf(
                core::ptr::addr_of_mut!(String) as *mut TCHAR,
                szFmtChar.as_ptr(),
                Byte as ::core::ffi::c_int,
            );

            PostMessage(
                hDisplayWnd,
                WM_CHAR,
                String[0 as usize] as WPARAM,
                0 as LPARAM,
            );

            if !hCaptureFile.is_null() {
                WriteFile(
                    hCaptureFile,
                    core::ptr::addr_of_mut!(String[0 as usize]) as LPCVOID,
                    core::mem::size_of::<TCHAR>() as DWORD,
                    core::ptr::addr_of_mut!(dwNumberOfBytesWritten),
                    core::ptr::null_mut(),
                );
            }
        }
    }

    dwThreadId = 0;
    Rs232ClosePortWin32();
}
