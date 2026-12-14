use crate::qmgr::qmgr::fileTransfer;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_B40079845E1F: [u16; 5] = [0x0042u16, 0x0049, 0x0054, 0x0053, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]
pub static mut stop_event: HANDLE = NULL;

static mut status_handle: SERVICE_STATUS_HANDLE =
    ::core::ptr::null::<SERVICE_STATUS_HANDLE__>() as *mut SERVICE_STATUS_HANDLE__;

static mut status: SERVICE_STATUS = _SERVICE_STATUS {
    dwServiceType: 0,
    dwCurrentState: 0,
    dwControlsAccepted: 0,
    dwWin32ExitCode: 0,
    dwServiceSpecificExitCode: 0,
    dwCheckPoint: 0,
    dwWaitHint: 0,
};

unsafe extern "C" fn UpdateStatus(dwCurrentState: DWORD, dwWin32ExitCode: DWORD, dwWaitHint: DWORD) {
    status.dwServiceType = SERVICE_WIN32_OWN_PROCESS;
    status.dwCurrentState = dwCurrentState;
    if dwCurrentState == SERVICE_START_PENDING {
        status.dwControlsAccepted = 0;
    } else {
        status.dwControlsAccepted = SERVICE_ACCEPT_STOP | SERVICE_ACCEPT_PAUSE_CONTINUE | SERVICE_ACCEPT_SHUTDOWN;
    }
    status.dwWin32ExitCode = 0;
    status.dwServiceSpecificExitCode = 0;
    status.dwCheckPoint = 0;
    status.dwWaitHint = dwWaitHint;

    if SetServiceStatus(status_handle, &raw mut status) == 0 {
        ERR!("failed to set service status\n");
        SetEvent(stop_event);
    }
}

unsafe extern "system" fn ServiceHandler(ctrl: DWORD, event_type: DWORD, event_data: LPVOID, context: LPVOID) -> DWORD {
    match ctrl {
        SERVICE_CONTROL_STOP | SERVICE_CONTROL_SHUTDOWN => {
            TRACE!("shutting down service\n");
            UpdateStatus(SERVICE_STOP_PENDING, NO_ERROR, 0);
            SetEvent(stop_event);
        }
        _ => {
            FIXME!("ignoring handle service ctrl %lx\n", ctrl);
            UpdateStatus(status.dwCurrentState, NO_ERROR, 0);
        }
    }

    NO_ERROR
}

unsafe extern "C" fn StartCount() -> BOOL {
    let mut hr: HRESULT;
    let mut dwReg: DWORD = 0;

    hr = CoInitializeEx(NULL, COINIT_MULTITHREADED);
    if hr < 0 {
        return (FALSE) as BOOL;
    }

    hr = CoInitializeSecurity(
        NULL,
        -1,
        (NULL).cast(),
        NULL,
        RPC_C_AUTHN_LEVEL_NONE,
        RPC_C_IMP_LEVEL_IMPERSONATE,
        NULL,
        EOAC_NONE,
        NULL,
    );
    if hr < 0 {
        return (FALSE) as BOOL;
    }

    hr = CoRegisterClassObject(
        &raw const CLSID_BackgroundCopyManager,
        &raw mut BITS_ClassFactory.IClassFactory_iface as LPUNKNOWN,
        CLSCTX_LOCAL_SERVER,
        REGCLS_MULTIPLEUSE,
        &raw mut dwReg,
    );
    if hr < 0 {
        return (FALSE) as BOOL;
    }

    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn ServiceMain(dwArgc: DWORD, lpszArgv: *mut LPWSTR) {
    let mut fileTxThread: HANDLE;
    let mut threadId: DWORD = 0;

    stop_event = CreateEventW(core::ptr::null_mut(), (TRUE) as BOOL, (FALSE) as BOOL, core::ptr::null_mut());
    if stop_event.is_null() {
        ERR!("failed to create stop_event\n");
        return;
    }

    status_handle = RegisterServiceCtrlHandlerExW(RUSTCONV_WSTR_B40079845E1F.as_ptr(), Some(ServiceHandler), core::ptr::null_mut());
    if status_handle.is_null() {
        ERR!("failed to register handler: %lu\n", GetLastError());
        return;
    }

    UpdateStatus(SERVICE_START_PENDING, NO_ERROR, 3000);
    if StartCount() == 0 {
        ERR!("failed starting service thread\n");
        UpdateStatus(SERVICE_STOPPED, NO_ERROR, 0);
        return;
    }

    globalMgr.jobEvent = CreateEventW(core::ptr::null_mut(), (TRUE) as BOOL, (FALSE) as BOOL, core::ptr::null_mut());
    if globalMgr.jobEvent.is_null() {
        ERR!("Couldn't create event: error %ld\n", GetLastError());
        UpdateStatus(SERVICE_STOPPED, NO_ERROR, 0);
        return;
    }

    fileTxThread = CreateThread(core::ptr::null_mut(), 0, Some(fileTransfer), core::ptr::null_mut(), 0, &mut threadId);
    if fileTxThread.is_null() {
        ERR!("Failed starting file transfer thread\n");
        UpdateStatus(SERVICE_STOPPED, NO_ERROR, 0);
        return;
    }

    UpdateStatus(SERVICE_RUNNING, NO_ERROR, 0);

    WaitForSingleObject(fileTxThread, INFINITE);
    UpdateStatus(SERVICE_STOPPED, NO_ERROR, 0);
    CloseHandle(stop_event);

    CoUninitialize();
}
