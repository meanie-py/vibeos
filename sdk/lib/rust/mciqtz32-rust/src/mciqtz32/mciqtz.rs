// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_9F162BF901B0: [u16; 7] = [0x004Du16, 0x0043, 0x0049, 0x0041, 0x0056, 0x0049, 0x0000];

use core::ffi::c_void;

extern "system" {
    fn DefWindowProcW(hwnd: HWND, msg: UINT, wparam: WPARAM, lparam: LPARAM) -> LRESULT;
    fn WaitForSingleObject(hHandle: HANDLE, dwMilliseconds: DWORD) -> DWORD;
    fn MessageBoxA(hWnd: HWND, lpText: LPCSTR, lpCaption: LPCSTR, uType: UINT) -> i32;
    fn DefDriverProc(dwDevID: DWORD_PTR, hDriv: HDRVR, wMsg: UINT, dwParam1: LPARAM, dwParam2: LPARAM) -> LRESULT;
}

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut mciqtz_class: [WCHAR; 14] = unsafe {
    ::core::mem::transmute::<[u8; 28], [WCHAR; 14]>(*b"M\0C\0I\0Q\0T\0Z\0_\0W\0i\0n\0d\0o\0w\0\0\0")
};

static mut MCIQTZ_hInstance: HINSTANCE = ::core::ptr::null::<HINSTANCE__>() as *mut HINSTANCE__;

// WINE_DEFAULT_DEBUG_CHANNEL(mciqtz): debug channel handled by the crate's DPRINT macros.
// MCIQTZ_mciClose / MCIQTZ_mciStop: forward declarations only, not needed in Rust.
// mciqtz_class and MCIQTZ_hInstance: provided by the file-scope data pass.

#[no_mangle]
pub unsafe extern "system" fn DllMain(hInstDLL: HINSTANCE, fdwReason: DWORD, fImpLoad: LPVOID) -> BOOL {
    match fdwReason {
        DLL_PROCESS_ATTACH => {
            DisableThreadLibraryCalls(hInstDLL as HMODULE);
            MCIQTZ_hInstance = hInstDLL;
        }
        _ => {}
    }
    return (TRUE) as BOOL;
}

unsafe extern "C" fn MCIQTZ_mciGetOpenDev(wDevID: UINT) -> *mut WINE_MCIQTZ {
    let mut wma: *mut WINE_MCIQTZ = mciGetDriverData(wDevID) as *mut WINE_MCIQTZ;

    if wma.is_null() {
        WARN!("Invalid wDevID=%u\n", wDevID);
        return core::ptr::null_mut();
    }
    return wma;
}

unsafe extern "C" fn unregister_class() {
    UnregisterClassW(core::ptr::addr_of!(mciqtz_class) as LPCWSTR, MCIQTZ_hInstance);
}

unsafe extern "C" fn register_class() -> bool {
    let mut class: WNDCLASSW = core::mem::zeroed();

    class.lpfnWndProc = Some(DefWindowProcW);
    class.cbWndExtra = core::mem::size_of::<MCIDEVICEID>() as core::ffi::c_int;
    class.hInstance = MCIQTZ_hInstance;
    class.hCursor = LoadCursorW(
        core::ptr::null_mut(),
        IDC_ARROW as LPCWSTR,
    );
    class.lpszClassName = core::ptr::addr_of!(mciqtz_class) as *const WCHAR as LPCWSTR;

    return (RegisterClassW(core::ptr::addr_of_mut!(class)) as core::ffi::c_int != 0)
        || (GetLastError() == ERROR_CLASS_ALREADY_EXISTS as DWORD);
}

unsafe extern "C" fn MCIQTZ_drvOpen(str: LPCWSTR, modp: LPMCI_OPEN_DRIVER_PARMSW) -> DWORD {
    let mut wma: *mut WINE_MCIQTZ = core::ptr::null_mut();

    /* session instance */
    if modp.is_null() {
        return 0xFFFFFFFF;
    }

    if !register_class() {
        return 0;
    }

    wma = HeapAlloc(
        GetProcessHeap(),
        HEAP_ZERO_MEMORY,
        core::mem::size_of::<WINE_MCIQTZ>() as SIZE_T,
    ) as *mut WINE_MCIQTZ;
    if wma.is_null() {
        return 0;
    }

    (*wma).stop_event = CreateEventW(
        core::ptr::null_mut(),
        (FALSE) as BOOL,
        (FALSE) as BOOL,
        core::ptr::null(),
    );
    (*modp).wType = MCI_DEVTYPE_DIGITAL_VIDEO;
    (*wma).wDevID = (*modp).wDeviceID;
    (*wma).command_table = mciLoadCommandResource(
        MCIQTZ_hInstance,
        RUSTCONV_WSTR_9F162BF901B0.as_ptr(),
        0,
    );
    (*modp).wCustomCommandTable = (*wma).command_table;
    mciSetDriverData((*wma).wDevID, wma as DWORD_PTR);

    return (*modp).wDeviceID;
}

unsafe extern "C" fn MCIQTZ_drvClose(mut dwDevID: DWORD) -> DWORD {
    let mut wma: *mut WINE_MCIQTZ = core::ptr::null_mut();

    wma = MCIQTZ_mciGetOpenDev(dwDevID);

    if !wma.is_null() {
        /* finish all outstanding things */
        MCIQTZ_mciClose(dwDevID, MCI_WAIT, core::ptr::null_mut());

        unregister_class();
        mciFreeCommandResource((*wma).command_table);
        mciSetDriverData(dwDevID, 0);
        CloseHandle((*wma).stop_event);
        HeapFree(GetProcessHeap(), 0, wma as PVOID);
        return 1;
    }

    return (if dwDevID == 0xFFFFFFFF {
        1
    } else {
        0
    }) as DWORD;
}

unsafe extern "C" fn MCIQTZ_drvConfigure(mut dwDevID: DWORD) -> DWORD {
    let mut wma: *mut WINE_MCIQTZ;

    wma = MCIQTZ_mciGetOpenDev(dwDevID as UINT);
    if wma.is_null() {
        return 0;
    }

    MCIQTZ_mciStop(
        dwDevID as UINT,
        MCI_WAIT as DWORD,
        core::ptr::null_mut(),
    );

    MessageBoxA(
        0 as HWND,
        b"Sample QTZ Wine Driver !\0".as_ptr() as LPCSTR,
        b"MM-Wine Driver\0".as_ptr() as LPCSTR,
        MB_OK as UINT,
    );

    return 1;
}

unsafe extern "C" fn create_window(wma: *mut WINE_MCIQTZ, flags: DWORD, params: *const MCI_DGV_OPEN_PARMSW) -> bool {
    let mut style: DWORD = ((WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN) & !WS_MAXIMIZEBOX) as DWORD;
    let mut width: LONG = 0;
    let mut height: LONG = 0;
    let mut min_width: LONG = 0;
    let mut parent: HWND = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    let mut rc: RECT = RECT { left: 0, top: 0, right: 0, bottom: 0 };

    if (flags & (MCI_DGV_OPEN_PARENT as DWORD)) != 0 {
        parent = (*params).hWndParent;
    }
    if (flags & (MCI_DGV_OPEN_WS as DWORD)) != 0 {
        style = (*params).dwStyle;
    }

    hr = IBasicVideo_GetVideoSize((*wma).vidbasic, core::ptr::addr_of_mut!(width), core::ptr::addr_of_mut!(height));
    if hr == E_NOINTERFACE {
        return true; /* audio file */
    } else if hr < 0 {
        ERR!("Failed to get video size, hr %#lx.\n", hr);
        return false;
    }

    /* Native always assumes an overlapped window
     * when calculating default video window size. */
    SetRect(core::ptr::addr_of_mut!(rc), 0, 0, width, height);
    AdjustWindowRect(core::ptr::addr_of_mut!(rc), WS_OVERLAPPEDWINDOW, (FALSE) as BOOL);
    min_width = GetSystemMetrics((SM_CXMIN as i32)) as LONG;
    width = max!(rc.right - rc.left, min_width);
    height = rc.bottom - rc.top;

    (*wma).window = CreateWindowW!(
        core::ptr::addr_of!(mciqtz_class) as LPCWSTR,
        (*params).lpstrElementName as LPCWSTR,
        style,
        CW_USEDEFAULT,
        CW_USEDEFAULT,
        width,
        height,
        parent,
        core::ptr::null_mut(),
        MCIQTZ_hInstance,
        core::ptr::null_mut(),
    );

    if (*wma).window.is_null() {
        ERR!("Failed to create window, error %lu.\n", GetLastError());
        return false;
    }

    IVideoWindow_put_AutoShow((*wma).vidwin, (OAFALSE) as LONG);
    IVideoWindow_put_MessageDrain((*wma).vidwin, (*wma).window as OAHWND);
    IVideoWindow_put_Owner((*wma).vidwin, (*wma).window as OAHWND);
    IVideoWindow_put_WindowStyle((*wma).vidwin, (WS_CHILD) as LONG); /* reset window style */

    if (style & ((WS_POPUP | WS_CHILD) as DWORD)) != 0 {
        IBasicVideo_GetVideoSize((*wma).vidbasic, core::ptr::addr_of_mut!(width), core::ptr::addr_of_mut!(height));
    } else {
        GetClientRect((*wma).window, core::ptr::addr_of_mut!(rc));
        width = rc.right;
        height = rc.bottom;
    }

    IVideoWindow_SetWindowPosition((*wma).vidwin, 0, 0, width, height);
    IVideoWindow_put_Visible((*wma).vidwin, OATRUE);
    (*wma).parent = (*wma).window;

    return true;
}

unsafe extern "C" fn MCIQTZ_mciNotify(hWndCallBack: DWORD_PTR, wma: *mut WINE_MCIQTZ, wStatus: UINT) {
    let mut wDevID: MCIDEVICEID = (*wma).notify_devid;
    let mut old: HANDLE = InterlockedExchangePointer(
        core::ptr::addr_of_mut!((*wma).callback) as *mut *mut core::ffi::c_void,
        core::ptr::null_mut(),
    ) as HANDLE;
    if !old.is_null() {
        mciDriverNotify(old as HWND, wDevID as UINT, MCI_NOTIFY_SUPERSEDED as UINT);
    }
    mciDriverNotify(HWND_32!(LOWORD!(hWndCallBack)), wDevID as UINT, wStatus);
}

unsafe extern "C" fn MCIQTZ_mciOpen(wDevID: UINT, dwFlags: DWORD, lpOpenParms: LPMCI_DGV_OPEN_PARMSW) -> DWORD {
    let mut wma: *mut WINE_MCIQTZ = core::ptr::null_mut();
    let mut hr: HRESULT;

    if lpOpenParms.is_null() {
        return MCIERR_NULL_PARAMETER_BLOCK as DWORD;
    }

    wma = MCIQTZ_mciGetOpenDev(wDevID);
    if wma.is_null() {
        return MCIERR_INVALID_DEVICE_ID as DWORD;
    }

    MCIQTZ_mciStop(wDevID, MCI_WAIT as DWORD, core::ptr::null_mut());

    hr = CoInitializeEx(core::ptr::null_mut(), COINIT_MULTITHREADED as DWORD);
    (*wma).uninit = (hr >= (0 as HRESULT)) as BOOL;

    hr = CoCreateInstance(
        core::ptr::addr_of!(CLSID_FilterGraph),
        core::ptr::null_mut(),
        CLSCTX_INPROC_SERVER as DWORD,
        core::ptr::addr_of!(IID_IGraphBuilder),
        core::ptr::addr_of_mut!((*wma).pgraph) as *mut LPVOID,
    );

    'err: {
        if hr < (0 as HRESULT) {
            TRACE!("Cannot create filtergraph (hr = %lx)\n", hr);
            break 'err;
        }

        hr = IGraphBuilder_QueryInterface(
            (*wma).pgraph,
            core::ptr::addr_of!(IID_IMediaControl),
            core::ptr::addr_of_mut!((*wma).pmctrl) as *mut LPVOID,
        );
        if hr < (0 as HRESULT) {
            TRACE!("Cannot get IMediaControl interface (hr = %lx)\n", hr);
            break 'err;
        }

        hr = IGraphBuilder_QueryInterface(
            (*wma).pgraph,
            core::ptr::addr_of!(IID_IMediaSeeking),
            core::ptr::addr_of_mut!((*wma).seek) as *mut LPVOID,
        );
        if hr < (0 as HRESULT) {
            TRACE!("Cannot get IMediaSeeking interface (hr = %lx)\n", hr);
            break 'err;
        }

        hr = IGraphBuilder_QueryInterface(
            (*wma).pgraph,
            core::ptr::addr_of!(IID_IMediaEvent),
            core::ptr::addr_of_mut!((*wma).mevent) as *mut LPVOID,
        );
        if hr < (0 as HRESULT) {
            TRACE!("Cannot get IMediaEvent interface (hr = %lx)\n", hr);
            break 'err;
        }

        hr = IGraphBuilder_QueryInterface(
            (*wma).pgraph,
            core::ptr::addr_of!(IID_IVideoWindow),
            core::ptr::addr_of_mut!((*wma).vidwin) as *mut LPVOID,
        );
        if hr < (0 as HRESULT) {
            TRACE!("Cannot get IVideoWindow interface (hr = %lx)\n", hr);
            break 'err;
        }

        hr = IGraphBuilder_QueryInterface(
            (*wma).pgraph,
            core::ptr::addr_of!(IID_IBasicVideo),
            core::ptr::addr_of_mut!((*wma).vidbasic) as *mut LPVOID,
        );
        if hr < (0 as HRESULT) {
            TRACE!("Cannot get IBasicVideo interface (hr = %lx)\n", hr);
            break 'err;
        }

        hr = IGraphBuilder_QueryInterface(
            (*wma).pgraph,
            core::ptr::addr_of!(IID_IBasicAudio),
            core::ptr::addr_of_mut!((*wma).audio) as *mut LPVOID,
        );
        if hr < (0 as HRESULT) {
            TRACE!("Cannot get IBasicAudio interface (hr = %lx)\n", hr);
            break 'err;
        }

        if (dwFlags & (MCI_OPEN_ELEMENT as DWORD)) == 0
            || (dwFlags & (MCI_OPEN_ELEMENT_ID as DWORD)) != 0
        {
            TRACE!("Wrong dwFlags %lx\n", dwFlags);
            break 'err;
        }

        if (*lpOpenParms).lpstrElementName.is_null()
            || *(*lpOpenParms).lpstrElementName.offset(0 as isize) == 0
        {
            TRACE!("Invalid filename specified\n");
            break 'err;
        }

        TRACE!("Open file %s\n", debugstr_w((*lpOpenParms).lpstrElementName as *const WCHAR));
        hr = IGraphBuilder_RenderFile(
            (*wma).pgraph,
            (*lpOpenParms).lpstrElementName as LPCWSTR,
            core::ptr::null::<WCHAR>(),
        );
        if hr < (0 as HRESULT) {
            TRACE!("Cannot render file (hr = %lx)\n", hr);
            break 'err;
        }

        if !create_window(wma, dwFlags, lpOpenParms) {
            break 'err;
        }
        (*wma).opened = TRUE as BOOL;

        if (dwFlags & (MCI_NOTIFY as DWORD)) != 0 {
            mciDriverNotify(
                HWND_32!(LOWORD!((*lpOpenParms).dwCallback)),
                wDevID,
                MCI_NOTIFY_SUCCESSFUL as UINT,
            );
        }

        return 0 as DWORD;
    }

    // err:
    if !(*wma).audio.is_null() {
        IBasicAudio_Release((*wma).audio);
    }
    (*wma).audio = core::ptr::null_mut();
    if !(*wma).vidbasic.is_null() {
        IBasicVideo_Release((*wma).vidbasic);
    }
    (*wma).vidbasic = core::ptr::null_mut();
    if !(*wma).seek.is_null() {
        IMediaSeeking_Release((*wma).seek);
    }
    (*wma).seek = core::ptr::null_mut();
    if !(*wma).vidwin.is_null() {
        IVideoWindow_Release((*wma).vidwin);
    }
    (*wma).vidwin = core::ptr::null_mut();
    if !(*wma).pgraph.is_null() {
        IGraphBuilder_Release((*wma).pgraph);
    }
    (*wma).pgraph = core::ptr::null_mut();
    if !(*wma).mevent.is_null() {
        IMediaEvent_Release((*wma).mevent);
    }
    (*wma).mevent = core::ptr::null_mut();
    if !(*wma).pmctrl.is_null() {
        IMediaControl_Release((*wma).pmctrl);
    }
    (*wma).pmctrl = core::ptr::null_mut();

    if (*wma).uninit != 0 {
        CoUninitialize();
    }
    (*wma).uninit = FALSE as BOOL;

    return MCIERR_INTERNAL as DWORD;
}

unsafe extern "C" fn MCIQTZ_mciClose(wDevID: UINT, dwFlags: DWORD, lpParms: LPMCI_GENERIC_PARMS) -> DWORD {
    let mut wma: *mut WINE_MCIQTZ;

    wma = MCIQTZ_mciGetOpenDev(wDevID);
    if wma.is_null() {
        return MCIERR_INVALID_DEVICE_ID;
    }

    MCIQTZ_mciStop(wDevID, MCI_WAIT, core::ptr::null_mut());

    if (*wma).opened != 0 {
        if !(*wma).window.is_null() {
            IVideoWindow_put_MessageDrain((*wma).vidwin, core::ptr::null_mut::<core::ffi::c_void>() as OAHWND);
            IVideoWindow_put_Owner((*wma).vidwin, core::ptr::null_mut::<core::ffi::c_void>() as OAHWND);
            DestroyWindow((*wma).window);
            (*wma).window = core::ptr::null_mut();
        }
        IVideoWindow_Release((*wma).vidwin);
        IBasicVideo_Release((*wma).vidbasic);
        IBasicAudio_Release((*wma).audio);
        IMediaSeeking_Release((*wma).seek);
        IMediaEvent_Release((*wma).mevent);
        IGraphBuilder_Release((*wma).pgraph);
        IMediaControl_Release((*wma).pmctrl);
        if (*wma).uninit != 0 {
            CoUninitialize();
        }
        (*wma).opened = (FALSE as i32);
    }

    return 0;
}

unsafe extern "system" fn MCIQTZ_notifyThread(parm: LPVOID) -> DWORD {
    let wma: *mut WINE_MCIQTZ = parm as *mut WINE_MCIQTZ;
    let mut hr: HRESULT;
    let mut handle: [HANDLE; 2] = [core::ptr::null_mut(); 2];
    let mut n: DWORD = 0;
    let mut ret: DWORD = 0;

    let idx0 = n as usize;
    n += 1;
    handle[idx0] = (*wma).stop_event;
    let idx1 = n as usize;
    n += 1;
    IMediaEvent_GetEventHandle((*wma).mevent, &raw mut handle[idx1] as *mut OAEVENT);

    loop {
        let mut r: DWORD;
        let mut old: HANDLE;

        r = WaitForMultipleObjects(n, &raw mut handle as *mut HANDLE, (FALSE) as BOOL, INFINITE);
        if r == WAIT_OBJECT_0 {
            TRACE!("got stop event\n");
            old = InterlockedExchangePointer(&raw mut (*wma).callback as *mut *mut core::ffi::c_void, core::ptr::null_mut()) as HANDLE;
            if !old.is_null() {
                mciDriverNotify(old as HWND, (*wma).notify_devid as UINT, MCI_NOTIFY_ABORTED as UINT);
            }
            break;
        } else if r == (WAIT_OBJECT_0 + 1) as DWORD {
            let mut event_code: LONG = 0;
            let mut p1: LONG_PTR = 0;
            let mut p2: LONG_PTR = 0;
            loop {
                hr = IMediaEvent_GetEvent((*wma).mevent, &raw mut event_code, &raw mut p1, &raw mut p2, 0);
                if hr >= 0 {
                    TRACE!("got event_code = 0x%02lx\n", event_code);
                    IMediaEvent_FreeEventParams((*wma).mevent, event_code, p1, p2);
                }
                if !(hr == S_OK && event_code != (EC_COMPLETE as LONG)) {
                    break;
                }
            }
            if !(hr == S_OK && event_code == (EC_COMPLETE as LONG)) {
                continue;
            }
            /* Repeat the music by seeking and running again */
            if ((*wma).mci_flags & MCI_DGV_PLAY_REPEAT) != 0 {
                TRACE!("repeat media as requested\n");
                IMediaControl_Stop((*wma).pmctrl);
                IMediaSeeking_SetPositions(
                    (*wma).seek,
                    &raw mut (*wma).seek_start,
                    AM_SEEKING_AbsolutePositioning as DWORD,
                    &raw mut (*wma).seek_stop,
                    AM_SEEKING_AbsolutePositioning as DWORD,
                );
                IMediaControl_Run((*wma).pmctrl);
                continue;
            }
            old = InterlockedExchangePointer(&raw mut (*wma).callback as *mut *mut core::ffi::c_void, core::ptr::null_mut()) as HANDLE;
            if !old.is_null() {
                mciDriverNotify(old as HWND, (*wma).notify_devid as UINT, MCI_NOTIFY_SUCCESSFUL as UINT);
            }
            break;
        } else {
            TRACE!("Unknown error (%d)\n", r as core::ffi::c_int);
            break;
        }
    }

    hr = IMediaControl_Stop((*wma).pmctrl);
    if hr < 0 {
        TRACE!("Cannot stop filtergraph (hr = %lx)\n", hr);
        ret = MCIERR_INTERNAL;
    }

    return ret;
}

unsafe extern "C" fn MCIQTZ_mciPlay(wDevID: UINT, dwFlags: DWORD, lpParms: LPMCI_PLAY_PARMS) -> DWORD {
    let mut wma: *mut WINE_MCIQTZ = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    let mut format: GUID = GUID {
        Data1: 0,
        Data2: 0,
        Data3: 0,
        Data4: [0; 8],
    };
    let mut start_flags: DWORD = 0;
    WINE_TRACE!("(%04x, %08lX, %p)\n", wDevID, dwFlags, lpParms);
    if lpParms.is_null() {
        return MCIERR_NULL_PARAMETER_BLOCK as DWORD;
    }

    wma = MCIQTZ_mciGetOpenDev(wDevID);
    if wma.is_null() {
        return MCIERR_INVALID_DEVICE_ID as DWORD;
    }

    ResetEvent((*wma).stop_event);
    if (dwFlags & MCI_NOTIFY as DWORD) != 0 {
        let mut old: HANDLE = core::ptr::null_mut::<::core::ffi::c_void>();
        old = InterlockedExchangePointer(
            &raw mut (*wma).callback as *mut *mut ::core::ffi::c_void,
            HWND_32!(LOWORD!((*lpParms).dwCallback)) as *mut ::core::ffi::c_void,
        ) as HANDLE;
        if !old.is_null() {
            mciDriverNotify(
                old as HWND,
                (*wma).notify_devid as UINT,
                MCI_NOTIFY_ABORTED as UINT,
            );
        }
    }

    (*wma).mci_flags = dwFlags;
    IMediaSeeking_GetTimeFormat((*wma).seek, &raw mut format);
    if (dwFlags & MCI_FROM as DWORD) != 0 {
        (*wma).seek_start = (*lpParms).dwFrom as REFERENCE_TIME;
        if IsEqualGUID!(&raw const format, &raw const TIME_FORMAT_MEDIA_TIME) != false {
            (*wma).seek_start *= 10000 as REFERENCE_TIME;
        }

        start_flags = AM_SEEKING_AbsolutePositioning as ::core::ffi::c_int as DWORD;
    } else {
        (*wma).seek_start = 0 as REFERENCE_TIME;
        start_flags = AM_SEEKING_NoPositioning as ::core::ffi::c_int as DWORD;
    }
    if (dwFlags & MCI_TO as DWORD) != 0 {
        (*wma).seek_stop = (*lpParms).dwTo as REFERENCE_TIME;
        if IsEqualGUID!(&raw const format, &raw const TIME_FORMAT_MEDIA_TIME) != false {
            (*wma).seek_stop *= 10000 as REFERENCE_TIME;
        }
    } else {
        (*wma).seek_stop = 0 as REFERENCE_TIME;
        IMediaSeeking_GetDuration((*wma).seek, &raw mut (*wma).seek_stop);
    }
    IMediaSeeking_SetPositions(
        (*wma).seek,
        &raw mut (*wma).seek_start,
        start_flags,
        &raw mut (*wma).seek_stop,
        AM_SEEKING_AbsolutePositioning as ::core::ffi::c_int as DWORD,
    );

    hr = IMediaControl_Run((*wma).pmctrl);
    if hr < 0 as HRESULT {
        WINE_TRACE!("Cannot run filtergraph (hr = %lx)\n", hr);
        return MCIERR_INTERNAL as DWORD;
    }

    if !(*wma).parent.is_null() {
        ShowWindow((*wma).parent, SW_SHOW as ::core::ffi::c_int);
    }

    if (*wma).thread.is_null() {
        (*wma).thread = CreateThread(
            core::ptr::null_mut::<_SECURITY_ATTRIBUTES>(),
            0 as DWORD,
            Some(MCIQTZ_notifyThread),
            wma as PVOID,
            0 as DWORD,
            core::ptr::null_mut::<DWORD>(),
        );
        if (*wma).thread.is_null() {
            WINE_TRACE!("Can't create thread\n");
            return MCIERR_INTERNAL as DWORD;
        }
    }
    return 0 as DWORD;
}

unsafe extern "C" fn MCIQTZ_mciSeek(mut wDevID: UINT, mut dwFlags: DWORD, mut lpParms: LPMCI_SEEK_PARMS) -> DWORD {
    let mut wma: *mut WINE_MCIQTZ;
    let mut hr: HRESULT;
    let mut newpos: LONGLONG;

    if lpParms.is_null() {
        return MCIERR_NULL_PARAMETER_BLOCK;
    }

    wma = MCIQTZ_mciGetOpenDev(wDevID);
    if wma.is_null() {
        return MCIERR_INVALID_DEVICE_ID;
    }

    MCIQTZ_mciStop(wDevID, MCI_WAIT, core::ptr::null_mut());

    if (dwFlags & MCI_SEEK_TO_START) != 0 {
        newpos = 0;
    } else if (dwFlags & MCI_SEEK_TO_END) != 0 {
        return MCIERR_INTERNAL;
    } else if (dwFlags & MCI_TO) != 0 {
        return MCIERR_INTERNAL;
    } else {
        WARN!("dwFlag doesn't tell where to seek to...\n");
        return MCIERR_MISSING_PARAMETER;
    }

    hr = IMediaSeeking_SetPositions(
        (*wma).seek,
        core::ptr::addr_of_mut!(newpos),
        AM_SEEKING_AbsolutePositioning,
        core::ptr::null_mut(),
        AM_SEEKING_NoPositioning,
    );
    if hr < 0 {
        return MCIERR_INTERNAL;
    }

    if (dwFlags & MCI_NOTIFY) != 0 {
        MCIQTZ_mciNotify((*lpParms).dwCallback, wma, MCI_NOTIFY_SUCCESSFUL);
    }

    return 0;
}

unsafe extern "C" fn MCIQTZ_mciStop(
    mut wDevID: UINT,
    mut dwFlags: DWORD,
    mut lpParms: LPMCI_GENERIC_PARMS,
) -> DWORD {
    let mut wma: *mut WINE_MCIQTZ = core::ptr::null_mut();
    WINE_TRACE!("(%04x, %08lX, %p)\n", wDevID, dwFlags, lpParms);
    wma = MCIQTZ_mciGetOpenDev(wDevID);
    if wma.is_null() {
        return MCIERR_INVALID_DEVICE_ID;
    }
    if (*wma).opened == 0 {
        return 0;
    }
    if !(*wma).thread.is_null() {
        SetEvent((*wma).stop_event);
        WaitForSingleObject((*wma).thread, INFINITE);
        CloseHandle((*wma).thread);
        (*wma).thread = core::ptr::null_mut();
    }
    return 0;
}

unsafe extern "C" fn MCIQTZ_mciPause(mut wDevID: UINT, mut dwFlags: DWORD, mut lpParms: LPMCI_GENERIC_PARMS) -> DWORD {
    let mut wma: *mut WINE_MCIQTZ = core::ptr::null_mut();
    let mut hr: HRESULT;

    wma = MCIQTZ_mciGetOpenDev(wDevID);
    if wma.is_null() {
        return MCIERR_INVALID_DEVICE_ID;
    }

    hr = IMediaControl_Pause((*wma).pmctrl);
    if hr < 0 {
        return MCIERR_INTERNAL;
    }

    return 0;
}

unsafe extern "C" fn MCIQTZ_mciResume(wDevID: UINT, dwFlags: DWORD, lpParms: LPMCI_GENERIC_PARMS) -> DWORD {
    let mut wma: *mut WINE_MCIQTZ = core::ptr::null_mut();
    let mut hr: HRESULT;

    wma = MCIQTZ_mciGetOpenDev(wDevID);
    if wma.is_null() {
        return MCIERR_INVALID_DEVICE_ID;
    }

    hr = IMediaControl_Run((*wma).pmctrl);
    if hr < 0 {
        return MCIERR_INTERNAL;
    }

    return 0;
}

unsafe extern "C" fn MCIQTZ_mciGetDevCaps(wDevID: UINT, dwFlags: DWORD, lpParms: LPMCI_GETDEVCAPS_PARMS) -> DWORD {
    let mut wma: *mut WINE_MCIQTZ = core::ptr::null_mut();

    if lpParms.is_null() {
        return MCIERR_NULL_PARAMETER_BLOCK;
    }

    wma = MCIQTZ_mciGetOpenDev(wDevID);
    if wma.is_null() {
        return MCIERR_INVALID_DEVICE_ID;
    }

    if (dwFlags & MCI_GETDEVCAPS_ITEM) == 0 {
        return MCIERR_MISSING_PARAMETER;
    }

    match (*lpParms).dwItem {
        MCI_GETDEVCAPS_CAN_RECORD => {
            (*lpParms).dwReturn = (MAKEMCIRESOURCE!(FALSE, MCI_FALSE)) as u32;
        }
        MCI_GETDEVCAPS_HAS_AUDIO => {
            (*lpParms).dwReturn = (MAKEMCIRESOURCE!(TRUE, MCI_TRUE)) as u32;
        }
        MCI_GETDEVCAPS_HAS_VIDEO => {
            (*lpParms).dwReturn = (MAKEMCIRESOURCE!(TRUE, MCI_TRUE)) as u32;
        }
        MCI_GETDEVCAPS_DEVICE_TYPE => {
            (*lpParms).dwReturn = (MAKEMCIRESOURCE!(MCI_DEVTYPE_DIGITAL_VIDEO, MCI_DEVTYPE_DIGITAL_VIDEO)) as u32;
        }
        MCI_GETDEVCAPS_USES_FILES => {
            (*lpParms).dwReturn = (MAKEMCIRESOURCE!(TRUE, MCI_TRUE)) as u32;
        }
        MCI_GETDEVCAPS_COMPOUND_DEVICE => {
            (*lpParms).dwReturn = (MAKEMCIRESOURCE!(TRUE, MCI_TRUE)) as u32;
        }
        MCI_GETDEVCAPS_CAN_EJECT => {
            (*lpParms).dwReturn = (MAKEMCIRESOURCE!(FALSE, MCI_FALSE)) as u32;
        }
        MCI_GETDEVCAPS_CAN_PLAY => {
            (*lpParms).dwReturn = (MAKEMCIRESOURCE!(TRUE, MCI_TRUE)) as u32;
        }
        MCI_GETDEVCAPS_CAN_SAVE => {
            (*lpParms).dwReturn = (MAKEMCIRESOURCE!(FALSE, MCI_FALSE)) as u32;
        }
        MCI_DGV_GETDEVCAPS_CAN_REVERSE => {
            (*lpParms).dwReturn = (MAKEMCIRESOURCE!(FALSE, MCI_FALSE)) as u32;
        }
        MCI_DGV_GETDEVCAPS_CAN_STRETCH => {
            // FIXME
            (*lpParms).dwReturn = (MAKEMCIRESOURCE!(FALSE, MCI_FALSE)) as u32;
        }
        MCI_DGV_GETDEVCAPS_CAN_LOCK => {
            (*lpParms).dwReturn = (MAKEMCIRESOURCE!(FALSE, MCI_FALSE)) as u32;
        }
        MCI_DGV_GETDEVCAPS_CAN_FREEZE => {
            (*lpParms).dwReturn = (MAKEMCIRESOURCE!(FALSE, MCI_FALSE)) as u32;
        }
        MCI_DGV_GETDEVCAPS_CAN_STR_IN => {
            (*lpParms).dwReturn = (MAKEMCIRESOURCE!(FALSE, MCI_FALSE)) as u32;
        }
        MCI_DGV_GETDEVCAPS_HAS_STILL => {
            (*lpParms).dwReturn = (MAKEMCIRESOURCE!(FALSE, MCI_FALSE)) as u32;
        }
        MCI_DGV_GETDEVCAPS_CAN_TEST => {
            // FIXME
            (*lpParms).dwReturn = (MAKEMCIRESOURCE!(FALSE, MCI_FALSE)) as u32;
        }
        MCI_DGV_GETDEVCAPS_MAX_WINDOWS => {
            (*lpParms).dwReturn = 1;
            return 0;
        }
        MCI_DGV_GETDEVCAPS_MAXIMUM_RATE | MCI_DGV_GETDEVCAPS_MINIMUM_RATE => {
            return MCIERR_UNSUPPORTED_FUNCTION;
        }
        _ => {
            WARN!("Unknown capability %08lx\n", (*lpParms).dwItem);
            return MCIERR_UNSUPPORTED_FUNCTION;
        }
    }

    return MCI_RESOURCE_RETURNED;
}

unsafe extern "C" fn MCIQTZ_mciSet(wDevID: UINT, dwFlags: DWORD, lpParms: LPMCI_DGV_SET_PARMS) -> DWORD {
    let mut wma: *mut WINE_MCIQTZ;

    if lpParms.is_null() {
        return MCIERR_NULL_PARAMETER_BLOCK;
    }

    wma = MCIQTZ_mciGetOpenDev(wDevID);
    if wma.is_null() {
        return MCIERR_INVALID_DEVICE_ID;
    }

    if (dwFlags & MCI_SET_TIME_FORMAT) != 0 {
        match (*lpParms).dwTimeFormat {
            MCI_FORMAT_MILLISECONDS => {
                TRACE!("MCI_SET_TIME_FORMAT = MCI_FORMAT_MILLISECONDS\n");
                (*wma).time_format = MCI_FORMAT_MILLISECONDS;
            }
            MCI_FORMAT_FRAMES => {
                TRACE!("MCI_SET_TIME_FORMAT = MCI_FORMAT_FRAMES\n");
                (*wma).time_format = MCI_FORMAT_FRAMES;
            }
            _ => {
                WARN!("Bad time format %lu\n", (*lpParms).dwTimeFormat);
                return MCIERR_BAD_TIME_FORMAT;
            }
        }
    }

    if (dwFlags & MCI_SET_DOOR_OPEN) != 0 {
        FIXME!("MCI_SET_DOOR_OPEN not implemented yet\n");
    }
    if (dwFlags & MCI_SET_DOOR_CLOSED) != 0 {
        FIXME!("MCI_SET_DOOR_CLOSED not implemented yet\n");
    }
    if (dwFlags & MCI_SET_AUDIO) != 0 {
        FIXME!("MCI_SET_AUDIO not implemented yet\n");
    }
    if (dwFlags & MCI_SET_VIDEO) != 0 {
        FIXME!("MCI_SET_VIDEO not implemented yet\n");
    }
    if (dwFlags & MCI_SET_ON) != 0 {
        FIXME!("MCI_SET_ON not implemented yet\n");
    }
    if (dwFlags & MCI_SET_OFF) != 0 {
        FIXME!("MCI_SET_OFF not implemented yet\n");
    }
    if (dwFlags & MCI_SET_AUDIO_LEFT) != 0 {
        FIXME!("MCI_SET_AUDIO_LEFT not implemented yet\n");
    }
    if (dwFlags & MCI_SET_AUDIO_RIGHT) != 0 {
        FIXME!("MCI_SET_AUDIO_RIGHT not implemented yet\n");
    }

    if (dwFlags & !(0x7f03)) != 0 {
        ERR!("Unknown flags %08lx\n", dwFlags & !(0x7f03));
    }

    return 0;
}

unsafe extern "C" fn MCIQTZ_mciStatus(wDevID: UINT, dwFlags: DWORD, lpParms: LPMCI_DGV_STATUS_PARMSW) -> DWORD {
    let mut wma: *mut WINE_MCIQTZ = core::ptr::null_mut();
    let mut hr: HRESULT;
    let mut ret: DWORD = MCI_INTEGER_RETURNED;

    if lpParms.is_null() {
        return MCIERR_NULL_PARAMETER_BLOCK;
    }

    wma = MCIQTZ_mciGetOpenDev(wDevID);
    if wma.is_null() {
        return MCIERR_INVALID_DEVICE_ID;
    }

    if (dwFlags & MCI_STATUS_ITEM) == 0 {
        WARN!("No status item specified\n");
        return MCIERR_UNRECOGNIZED_COMMAND;
    }

    'sw: {
        match (*lpParms).dwItem {
            MCI_STATUS_LENGTH => {
                let mut duration: LONGLONG = -1;
                let mut format: GUID = core::mem::zeroed();
                match (*wma).time_format {
                    MCI_FORMAT_MILLISECONDS => {
                        format = TIME_FORMAT_MEDIA_TIME;
                    }
                    MCI_FORMAT_FRAMES => {
                        format = TIME_FORMAT_FRAME;
                    }
                    _ => {
                        ERR!("Unhandled format %lx\n", (*wma).time_format);
                    }
                }
                hr = IMediaSeeking_SetTimeFormat((*wma).seek, core::ptr::addr_of_mut!(format));
                if hr < 0 {
                    (*lpParms).dwReturn = 0 as DWORD_PTR;
                    break 'sw;
                }
                hr = IMediaSeeking_GetDuration((*wma).seek, core::ptr::addr_of_mut!(duration));
                if hr < 0 || duration < 0 {
                    (*lpParms).dwReturn = 0 as DWORD_PTR;
                } else if (*wma).time_format != MCI_FORMAT_MILLISECONDS {
                    (*lpParms).dwReturn = duration as DWORD_PTR;
                } else {
                    (*lpParms).dwReturn = (duration / 10000) as DWORD_PTR;
                }
                break 'sw;
            }
            MCI_STATUS_POSITION => {
                let mut curpos: REFERENCE_TIME = 0;

                hr = IMediaSeeking_GetCurrentPosition((*wma).seek, core::ptr::addr_of_mut!(curpos));
                if hr < 0 {
                    return MCIERR_INTERNAL;
                }
                (*lpParms).dwReturn = (curpos / 10000) as DWORD_PTR;
                break 'sw;
            }
            MCI_STATUS_NUMBER_OF_TRACKS => {
                FIXME!("MCI_STATUS_NUMBER_OF_TRACKS not implemented yet\n");
                return MCIERR_UNRECOGNIZED_COMMAND;
            }
            MCI_STATUS_MODE => {
                let mut state: LONG = State_Stopped as LONG;
                IMediaControl_GetState((*wma).pmctrl, -1, core::ptr::addr_of_mut!(state));
                if state == State_Stopped as LONG {
                    (*lpParms).dwReturn = MAKEMCIRESOURCE!(MCI_MODE_STOP, MCI_MODE_STOP) as DWORD_PTR;
                } else if state == State_Running as LONG {
                    (*lpParms).dwReturn = MAKEMCIRESOURCE!(MCI_MODE_PLAY, MCI_MODE_PLAY) as DWORD_PTR;
                    if (*wma).thread.is_null()
                        || WaitForSingleObject((*wma).thread, 0) == WAIT_OBJECT_0
                    {
                        (*lpParms).dwReturn = MAKEMCIRESOURCE!(MCI_MODE_STOP, MCI_MODE_STOP) as DWORD_PTR;
                    }
                } else if state == State_Paused as LONG {
                    (*lpParms).dwReturn = MAKEMCIRESOURCE!(MCI_MODE_PAUSE, MCI_MODE_PAUSE) as DWORD_PTR;
                }
                ret = MCI_RESOURCE_RETURNED;
                break 'sw;
            }
            MCI_STATUS_MEDIA_PRESENT => {
                FIXME!("MCI_STATUS_MEDIA_PRESENT not implemented yet\n");
                return MCIERR_UNRECOGNIZED_COMMAND;
            }
            MCI_STATUS_TIME_FORMAT => {
                (*lpParms).dwReturn = MAKEMCIRESOURCE!((*wma).time_format, MCI_FORMAT_RETURN_BASE + ((*wma).time_format) as i32) as DWORD_PTR;
                ret = MCI_RESOURCE_RETURNED;
                break 'sw;
            }
            MCI_STATUS_READY => {
                FIXME!("MCI_STATUS_READY not implemented yet\n");
                return MCIERR_UNRECOGNIZED_COMMAND;
            }
            MCI_STATUS_CURRENT_TRACK => {
                FIXME!("MCI_STATUS_CURRENT_TRACK not implemented yet\n");
                return MCIERR_UNRECOGNIZED_COMMAND;
            }
            _ => {
                FIXME!("Unknown command %08lX\n", (*lpParms).dwItem);
                return MCIERR_UNRECOGNIZED_COMMAND;
            }
        }
    }

    if (dwFlags & MCI_NOTIFY) != 0 {
        MCIQTZ_mciNotify((*lpParms).dwCallback, wma, MCI_NOTIFY_SUCCESSFUL);
    }

    return ret;
}

unsafe extern "C" fn MCIQTZ_mciWhere(wDevID: UINT, dwFlags: DWORD, lpParms: LPMCI_DGV_RECT_PARMS) -> DWORD {
    let mut wma: *mut WINE_MCIQTZ = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    let mut hWnd: HWND = core::ptr::null_mut();
    let mut rc: RECT = core::mem::zeroed();
    let mut ret: DWORD = MCIERR_UNRECOGNIZED_COMMAND as DWORD;

    if lpParms.is_null() {
        return MCIERR_NULL_PARAMETER_BLOCK as DWORD;
    }

    wma = MCIQTZ_mciGetOpenDev(wDevID);
    if wma.is_null() {
        return MCIERR_INVALID_DEVICE_ID as DWORD;
    }

    hr = IVideoWindow_get_Owner((*wma).vidwin, &raw mut hWnd as *mut OAHWND);
    if hr < 0 as HRESULT {
        return MCIERR_NO_WINDOW as DWORD;
    }

    'out: {
        if dwFlags & MCI_DGV_WHERE_SOURCE as DWORD != 0 {
            if dwFlags & MCI_DGV_WHERE_MAX as DWORD != 0 {
                FIXME!("MCI_DGV_WHERE_SOURCE_MAX stub\n");
            }
            IBasicVideo_GetSourcePosition(
                (*wma).vidbasic,
                core::ptr::addr_of_mut!(rc.left),
                core::ptr::addr_of_mut!(rc.top),
                core::ptr::addr_of_mut!(rc.right),
                core::ptr::addr_of_mut!(rc.bottom),
            );
        }
        if dwFlags & MCI_DGV_WHERE_DESTINATION as DWORD != 0 {
            if dwFlags & MCI_DGV_WHERE_MAX as DWORD != 0 {
                FIXME!("MCI_DGV_WHERE_DESTINATION_MAX stub\n");
            }
            IBasicVideo_GetDestinationPosition(
                (*wma).vidbasic,
                core::ptr::addr_of_mut!(rc.left),
                core::ptr::addr_of_mut!(rc.top),
                core::ptr::addr_of_mut!(rc.right),
                core::ptr::addr_of_mut!(rc.bottom),
            );
        }
        if dwFlags & MCI_DGV_WHERE_FRAME as DWORD != 0 {
            if dwFlags & MCI_DGV_WHERE_MAX as DWORD != 0 {
                FIXME!("MCI_DGV_WHERE_FRAME_MAX not supported yet\n");
            } else {
                FIXME!("MCI_DGV_WHERE_FRAME not supported yet\n");
            }
            break 'out;
        }
        if dwFlags & MCI_DGV_WHERE_VIDEO as DWORD != 0 {
            if dwFlags & MCI_DGV_WHERE_MAX as DWORD != 0 {
                FIXME!("MCI_DGV_WHERE_VIDEO_MAX not supported yet\n");
            } else {
                FIXME!("MCI_DGV_WHERE_VIDEO not supported yet\n");
            }
            break 'out;
        }
        if dwFlags & MCI_DGV_WHERE_WINDOW as DWORD != 0 {
            if dwFlags & MCI_DGV_WHERE_MAX as DWORD != 0 {
                GetWindowRect(GetDesktopWindow(), core::ptr::addr_of_mut!(rc));
                rc.right -= rc.left;
                rc.bottom -= rc.top;
            } else {
                GetWindowRect((*wma).parent, core::ptr::addr_of_mut!(rc));
                rc.right -= rc.left;
                rc.bottom -= rc.top;
            }
        }
        ret = 0 as DWORD;
    }
    (*lpParms).rc = rc;
    return ret;
}

unsafe extern "C" fn MCIQTZ_mciWindow(wDevID: UINT, dwFlags: DWORD, lpParms: LPMCI_DGV_WINDOW_PARMSW) -> DWORD {
    let wma: *mut WINE_MCIQTZ = MCIQTZ_mciGetOpenDev(wDevID);

    if lpParms.is_null() {
        return MCIERR_NULL_PARAMETER_BLOCK as DWORD;
    }

    if wma.is_null() {
        return MCIERR_INVALID_DEVICE_ID as DWORD;
    }
    if (dwFlags & (MCI_TEST as DWORD)) != 0 {
        return 0 as DWORD;
    }

    if (dwFlags & (MCI_DGV_WINDOW_HWND as DWORD)) != 0 {
        let mut hwnd: HWND = core::ptr::null_mut();
        if !(*lpParms).hWnd.is_null() && IsWindow((*lpParms).hWnd) == 0 {
            return MCIERR_NO_WINDOW as DWORD;
        }
        if (*wma).parent.is_null() {
            return MCIERR_INTERNAL as DWORD;
        }
        hwnd = if !(*lpParms).hWnd.is_null() {
            (*lpParms).hWnd
        } else {
            (*wma).window
        };

        if (*wma).parent != hwnd {
            let mut width: LONG = 0;
            let mut height: LONG = 0;

            IVideoWindow_put_MessageDrain((*wma).vidwin, hwnd as OAHWND);
            IVideoWindow_put_Owner((*wma).vidwin, hwnd as OAHWND);

            IBasicVideo_GetVideoSize(
                (*wma).vidbasic,
                core::ptr::addr_of_mut!(width),
                core::ptr::addr_of_mut!(height),
            );
            IVideoWindow_SetWindowPosition(
                (*wma).vidwin,
                0 as LONG,
                0 as LONG,
                width,
                height,
            );

            if (*wma).parent == (*wma).window {
                ShowWindow((*wma).window, SW_HIDE as i32);
            } else if hwnd == (*wma).window {
                ShowWindow((*wma).window, SW_SHOW as i32);
            }

            (*wma).parent = hwnd;
        }
    }
    if (dwFlags & (MCI_DGV_WINDOW_STATE as DWORD)) != 0 {
        if (*wma).parent.is_null() {
            return MCIERR_NO_WINDOW as DWORD;
        }
        ShowWindow((*wma).parent, ((*lpParms).nCmdShow) as i32);
    }
    if (dwFlags & (MCI_DGV_WINDOW_TEXT as DWORD)) != 0 {
        if (*wma).parent.is_null() {
            return MCIERR_NO_WINDOW as DWORD;
        }
        SetWindowTextW((*wma).parent, (*lpParms).lpstrText as LPCWSTR);
    }
    return 0 as DWORD;
}

unsafe extern "C" fn MCIQTZ_mciPut(mut wDevID: UINT, mut dwFlags: DWORD, mut lpParms: *mut MCI_GENERIC_PARMS) -> DWORD {
    let mut wma: *mut WINE_MCIQTZ = MCIQTZ_mciGetOpenDev(wDevID);
    let mut rectparms: *mut MCI_DGV_RECT_PARMS = core::ptr::null_mut::<MCI_DGV_RECT_PARMS>();
    let mut hr: HRESULT;

    TRACE!("(%04x, %08lX, %p)\n", wDevID, dwFlags, lpParms);

    if lpParms.is_null() {
        return MCIERR_NULL_PARAMETER_BLOCK as DWORD;
    }

    if wma.is_null() {
        return MCIERR_INVALID_DEVICE_ID as DWORD;
    }

    if (dwFlags & (MCI_DGV_RECT as DWORD)) == 0 {
        FIXME!("No support for non-RECT MCI_PUT\n");
        return 1 as DWORD;
    }

    if (dwFlags & (MCI_TEST as DWORD)) != 0 {
        return 0 as DWORD;
    }

    dwFlags &= !(MCI_DGV_RECT as DWORD);
    rectparms = lpParms as *mut MCI_DGV_RECT_PARMS;

    if (dwFlags & (MCI_DGV_PUT_DESTINATION as DWORD)) != 0 {
        hr = IVideoWindow_SetWindowPosition(
            (*wma).vidwin,
            (*rectparms).rc.left,
            (*rectparms).rc.top,
            (*rectparms).rc.right - (*rectparms).rc.left,
            (*rectparms).rc.bottom - (*rectparms).rc.top,
        );
        if hr < (0 as HRESULT) {
            WARN!("IVideoWindow_SetWindowPosition failed: 0x%lx\n", hr);
        }

        dwFlags &= !(MCI_DGV_PUT_DESTINATION as DWORD);
    }

    if (dwFlags & (MCI_NOTIFY as DWORD)) != 0 {
        MCIQTZ_mciNotify((*lpParms).dwCallback, wma, MCI_NOTIFY_SUCCESSFUL as UINT);
        dwFlags &= !(MCI_NOTIFY as DWORD);
    }

    if dwFlags != 0 {
        FIXME!("No support for some flags: 0x%lx\n", dwFlags);
    }

    return 0 as DWORD;
}

unsafe extern "C" fn MCIQTZ_mciUpdate(wDevID: UINT, dwFlags: DWORD, lpParms: LPMCI_DGV_UPDATE_PARMS) -> DWORD {
    let mut wma: *mut WINE_MCIQTZ = core::ptr::null_mut();
    let mut res: DWORD = 0 as DWORD;

    if lpParms.is_null() {
        return MCIERR_NULL_PARAMETER_BLOCK as DWORD;
    }

    wma = MCIQTZ_mciGetOpenDev(wDevID);
    if wma.is_null() {
        return MCIERR_INVALID_DEVICE_ID as DWORD;
    }

    if dwFlags & (MCI_DGV_UPDATE_HDC as DWORD) != 0 {
        let mut state: LONG = 0;
        let mut size: LONG = 0;
        let mut data: *mut BYTE = core::ptr::null_mut();
        let mut info: *mut BITMAPINFO = core::ptr::null_mut();
        let mut hr: HRESULT = 0;
        let mut src: RECT = tagRECT { left: 0, top: 0, right: 0, bottom: 0 };
        let mut dest: RECT = tagRECT { left: 0, top: 0, right: 0, bottom: 0 };
        let mut visible: LONG = OATRUE as LONG;

        res = MCIERR_INTERNAL as DWORD;
        IMediaControl_GetState((*wma).pmctrl, -(1 as LONG), addr_of_mut!(state));
        if state == State_Running as LONG {
            return MCIERR_UNSUPPORTED_FUNCTION as DWORD;
        }
        /* If in stopped state, nothing has been drawn to screen
         * moving to pause, which is needed for the old dib renderer, will result
         * in a single frame drawn, so hide the window here */
        IVideoWindow_get_Visible((*wma).vidwin, addr_of_mut!(visible));
        if !(*wma).parent.is_null() {
            IVideoWindow_put_Visible((*wma).vidwin, OAFALSE as LONG);
        }
        /* FIXME: Should we check the original state and restore it? */
        IMediaControl_Pause((*wma).pmctrl);
        IMediaControl_GetState((*wma).pmctrl, -(1 as LONG), addr_of_mut!(state));
        hr = IBasicVideo_GetCurrentImage((*wma).vidbasic, addr_of_mut!(size), core::ptr::null_mut());
        if hr < (0 as HRESULT) {
            WARN!("Could not get image size (hr = %lx)\n", hr);
            // goto out
        } else {
            data = HeapAlloc(GetProcessHeap(), 0 as DWORD, size as SIZE_T) as *mut BYTE;
            info = data as *mut BITMAPINFO;
            IBasicVideo_GetCurrentImage((*wma).vidbasic, addr_of_mut!(size), data as *mut LONG);
            data = data.offset((*info).bmiHeader.biSize as isize);

            IBasicVideo_GetSourcePosition(
                (*wma).vidbasic,
                addr_of_mut!(src.left),
                addr_of_mut!(src.top),
                addr_of_mut!(src.right),
                addr_of_mut!(src.bottom),
            );
            IBasicVideo_GetDestinationPosition(
                (*wma).vidbasic,
                addr_of_mut!(dest.left),
                addr_of_mut!(dest.top),
                addr_of_mut!(dest.right),
                addr_of_mut!(dest.bottom),
            );
            StretchDIBits(
                (*lpParms).hDC,
                dest.left as core::ffi::c_int,
                dest.top as core::ffi::c_int,
                (dest.right + dest.left) as core::ffi::c_int,
                (dest.bottom + dest.top) as core::ffi::c_int,
                src.left as core::ffi::c_int,
                src.top as core::ffi::c_int,
                (src.right + src.left) as core::ffi::c_int,
                (src.bottom + src.top) as core::ffi::c_int,
                data as *const core::ffi::c_void,
                info,
                DIB_RGB_COLORS as UINT,
                SRCCOPY as DWORD,
            );
            HeapFree(GetProcessHeap(), 0 as DWORD, data as PVOID);
            res = 0 as DWORD;
        }
        // out:
        if !(*wma).parent.is_null() {
            IVideoWindow_put_Visible((*wma).vidwin, visible);
        }
    } else if dwFlags != 0 {
        FIXME!("Unhandled flags %lx\n", dwFlags);
    }
    return res;
}

unsafe extern "C" fn MCIQTZ_mciSetAudio(wDevID: UINT, dwFlags: DWORD, lpParms: LPMCI_DGV_SETAUDIO_PARMSW) -> DWORD {
    let mut wma: *mut WINE_MCIQTZ;
    let mut ret: DWORD = 0;

    if lpParms.is_null() {
        return MCIERR_NULL_PARAMETER_BLOCK;
    }

    wma = MCIQTZ_mciGetOpenDev(wDevID);
    if wma.is_null() {
        return MCIERR_INVALID_DEVICE_ID;
    }

    if !(dwFlags & MCI_DGV_SETAUDIO_ITEM != 0) {
        return 0;
    }

    if dwFlags & MCI_DGV_SETAUDIO_ITEM != 0 {
        'sw: {
            match (*lpParms).dwItem {
                MCI_DGV_SETAUDIO_VOLUME => {
                    if dwFlags & MCI_DGV_SETAUDIO_VALUE != 0 {
                        let mut vol: LONG;
                        let mut hr: HRESULT;
                        if (*lpParms).dwValue > 1000 {
                            ret = MCIERR_OUTOFRANGE;
                            break 'sw;
                        }
                        if dwFlags & MCI_TEST != 0 {
                            break 'sw;
                        }
                        if (*lpParms).dwValue != 0 {
                            vol = (2000.0f64
                                * (log10((*lpParms).dwValue as f64) - 3.0f64))
                                as LONG;
                        } else {
                            vol = -(10000 as LONG);
                        }
                        hr = IBasicAudio_put_Volume((*wma).audio, vol);
                        if hr < 0 {
                            WARN!("Cannot set volume (hr = %lx)\n", hr);
                            ret = MCIERR_INTERNAL;
                        }
                    }
                    break 'sw;
                }
                _ => {
                    FIXME!("Unknown item %08lx\n", (*lpParms).dwItem);
                    break 'sw;
                }
            }
        }
    }

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn MCIQTZ_DriverProc(
    dwDevID: DWORD_PTR,
    hDriv: HDRVR,
    wMsg: UINT,
    dwParam1: LPARAM,
    dwParam2: LPARAM,
) -> LRESULT {
    TRACE!("(%08IX, %p, %08X, %08IX, %08IX)\n", dwDevID, hDriv, wMsg, dwParam1, dwParam2);

    match wMsg {
        DRV_LOAD => return 1 as LRESULT,
        DRV_FREE => return 1 as LRESULT,
        DRV_OPEN => {
            return MCIQTZ_drvOpen(dwParam1 as LPCWSTR, dwParam2 as LPMCI_OPEN_DRIVER_PARMSW) as LRESULT;
        }
        DRV_CLOSE => return MCIQTZ_drvClose(dwDevID as DWORD) as LRESULT,
        DRV_ENABLE => return 1 as LRESULT,
        DRV_DISABLE => return 1 as LRESULT,
        DRV_QUERYCONFIGURE => return 1 as LRESULT,
        DRV_CONFIGURE => return MCIQTZ_drvConfigure(dwDevID as DWORD) as LRESULT,
        DRV_INSTALL => return DRVCNF_RESTART as LRESULT,
        DRV_REMOVE => return DRVCNF_RESTART as LRESULT,
        _ => {}
    }

    /* session instance */
    if dwDevID == 0xFFFFFFFF as DWORD_PTR {
        return 1 as LRESULT;
    }

    match wMsg {
        MCI_OPEN_DRIVER => {
            return MCIQTZ_mciOpen(dwDevID as UINT, dwParam1 as DWORD, dwParam2 as LPMCI_DGV_OPEN_PARMSW) as LRESULT;
        }
        MCI_CLOSE_DRIVER => {
            return MCIQTZ_mciClose(dwDevID as UINT, dwParam1 as DWORD, dwParam2 as LPMCI_GENERIC_PARMS) as LRESULT;
        }
        MCI_PLAY => {
            return MCIQTZ_mciPlay(dwDevID as UINT, dwParam1 as DWORD, dwParam2 as LPMCI_PLAY_PARMS) as LRESULT;
        }
        MCI_SEEK => {
            return MCIQTZ_mciSeek(dwDevID as UINT, dwParam1 as DWORD, dwParam2 as LPMCI_SEEK_PARMS) as LRESULT;
        }
        MCI_STOP => {
            return MCIQTZ_mciStop(dwDevID as UINT, dwParam1 as DWORD, dwParam2 as LPMCI_GENERIC_PARMS) as LRESULT;
        }
        MCI_PAUSE => {
            return MCIQTZ_mciPause(dwDevID as UINT, dwParam1 as DWORD, dwParam2 as LPMCI_GENERIC_PARMS) as LRESULT;
        }
        MCI_RESUME => {
            return MCIQTZ_mciResume(dwDevID as UINT, dwParam1 as DWORD, dwParam2 as LPMCI_GENERIC_PARMS) as LRESULT;
        }
        MCI_GETDEVCAPS => {
            return MCIQTZ_mciGetDevCaps(dwDevID as UINT, dwParam1 as DWORD, dwParam2 as LPMCI_GETDEVCAPS_PARMS) as LRESULT;
        }
        MCI_SET => {
            return MCIQTZ_mciSet(dwDevID as UINT, dwParam1 as DWORD, dwParam2 as LPMCI_DGV_SET_PARMS) as LRESULT;
        }
        MCI_STATUS => {
            return MCIQTZ_mciStatus(dwDevID as UINT, dwParam1 as DWORD, dwParam2 as LPMCI_DGV_STATUS_PARMSW) as LRESULT;
        }
        MCI_WHERE => {
            return MCIQTZ_mciWhere(dwDevID as UINT, dwParam1 as DWORD, dwParam2 as LPMCI_DGV_RECT_PARMS) as LRESULT;
        }
        /* Digital Video specific */
        MCI_SETAUDIO => {
            return MCIQTZ_mciSetAudio(dwDevID as UINT, dwParam1 as DWORD, dwParam2 as LPMCI_DGV_SETAUDIO_PARMSW) as LRESULT;
        }
        MCI_UPDATE => {
            return MCIQTZ_mciUpdate(dwDevID as UINT, dwParam1 as DWORD, dwParam2 as LPMCI_DGV_UPDATE_PARMS) as LRESULT;
        }
        MCI_WINDOW => {
            return MCIQTZ_mciWindow(dwDevID as UINT, dwParam1 as DWORD, dwParam2 as LPMCI_DGV_WINDOW_PARMSW) as LRESULT;
        }
        MCI_PUT => {
            return MCIQTZ_mciPut(dwDevID as UINT, dwParam1 as DWORD, dwParam2 as *mut MCI_GENERIC_PARMS) as LRESULT;
        }
        MCI_RECORD
        | MCI_INFO
        | MCI_LOAD
        | MCI_SAVE
        | MCI_FREEZE
        | MCI_REALIZE
        | MCI_UNFREEZE
        | MCI_STEP
        | MCI_COPY
        | MCI_CUT
        | MCI_DELETE
        | MCI_PASTE
        | MCI_CUE
        /* Digital Video specific */
        | MCI_CAPTURE
        | MCI_MONITOR
        | MCI_RESERVE
        | MCI_SIGNAL
        | MCI_SETVIDEO
        | MCI_QUALITY
        | MCI_LIST
        | MCI_UNDO
        | MCI_CONFIGURE
        | MCI_RESTORE => {
            FIXME!("Unimplemented command [%08X]\n", wMsg);
        }
        MCI_SPIN | MCI_ESCAPE => {
            WARN!("Unsupported command [%08X]\n", wMsg);
        }
        MCI_OPEN | MCI_CLOSE => {
            FIXME!("Shouldn't receive a MCI_OPEN or CLOSE message\n");
        }
        _ => {
            TRACE!("Sending msg [%08X] to default driver proc\n", wMsg);
            return DefDriverProc(dwDevID, hDriv, wMsg, dwParam1, dwParam2);
        }
    }

    return MCIERR_UNRECOGNIZED_COMMAND as LRESULT;
}
