use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// #define COBJMACROS: no value, no Rust equivalent; omitted.
// WINE_DEFAULT_DEBUG_CHANNEL(msimtf): debug channel registration, handled by the crate's DPRINT/WARN/ERR macros.
pub const WINE_DEFAULT_DEBUG_CHANNEL_NAME: &str = "msimtf";

#[repr(C)]
#[derive(Copy, Clone)]
pub struct ActiveIMMApp {
    pub IActiveIMMApp_iface: IActiveIMMApp,
    pub IActiveIMMMessagePumpOwner_iface: IActiveIMMMessagePumpOwner,
    pub refCount: LONG,
}
pub type PActiveIMMApp = *mut ActiveIMMApp;

unsafe extern "C" fn impl_from_IActiveIMMApp(mut iface: *mut IActiveIMMApp) -> *mut ActiveIMMApp {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(ActiveIMMApp, IActiveIMMApp_iface))
        as *mut ActiveIMMApp;
}

unsafe extern "C" fn ActiveIMMApp_Destructor(This: *mut ActiveIMMApp) {
    TRACE!("\n");
    HeapFree(GetProcessHeap(), 0, This as LPVOID);
}

unsafe extern "system" fn ActiveIMMApp_QueryInterface(
    iface: *mut IActiveIMMApp,
    iid: REFIID,
    ppvOut: *mut LPVOID,
) -> HRESULT {
    let This: *mut ActiveIMMApp = impl_from_IActiveIMMApp(iface);
    *ppvOut = core::ptr::null_mut();

    if IsEqualIID!(iid, core::ptr::addr_of!(IID_IUnknown)) != 0
        || IsEqualIID!(iid, core::ptr::addr_of!(IID_IActiveIMMApp)) != 0
    {
        *ppvOut = core::ptr::addr_of_mut!((*This).IActiveIMMApp_iface) as LPVOID;
    }
    else if IsEqualIID!(iid, core::ptr::addr_of!(IID_IActiveIMMMessagePumpOwner)) != 0 {
        *ppvOut = core::ptr::addr_of_mut!((*This).IActiveIMMMessagePumpOwner_iface) as LPVOID;
    }

    if !(*ppvOut).is_null() {
        IUnknown_AddRef((iface).cast());
        return S_OK;
    }

    WARN!("unsupported interface: %s\n", debugstr_guid(iid));
    return E_NOINTERFACE;
}

unsafe extern "system" fn ActiveIMMApp_AddRef(iface: *mut IActiveIMMApp) -> ULONG {
    let This: *mut ActiveIMMApp = impl_from_IActiveIMMApp(iface);
    return InterlockedIncrement(core::ptr::addr_of_mut!((*This).refCount) as *mut LONG) as ULONG;
}

unsafe extern "system" fn ActiveIMMApp_Release(iface: *mut IActiveIMMApp) -> ULONG {
    let This: *mut ActiveIMMApp = impl_from_IActiveIMMApp(iface);
    let mut ret: ULONG;

    ret = InterlockedDecrement(core::ptr::addr_of_mut!((*This).refCount) as *mut i32) as ULONG;
    if ret == 0 {
        ActiveIMMApp_Destructor(This);
    }
    return ret;
}
unsafe extern "system" fn ActiveIMMApp_AssociateContext(
    mut iface: *mut IActiveIMMApp,
    mut hWnd: HWND,
    mut hIME: HIMC,
    mut phPrev: *mut HIMC,
) -> HRESULT {
    *phPrev = ImmAssociateContext(hWnd, hIME);
    return S_OK;
}

unsafe extern "system" fn ActiveIMMApp_ConfigureIMEA(
    This: *mut IActiveIMMApp,
    hKL: HKL,
    hwnd: HWND,
    dwMode: DWORD,
    pData: *mut REGISTERWORDA,
) -> HRESULT {
    let mut rc: BOOL;

    rc = ImmConfigureIMEA(hKL, hwnd, dwMode, pData as LPVOID);
    if rc != 0 {
        return E_FAIL;
    } else {
        return S_OK;
    }
}

unsafe extern "system" fn ActiveIMMApp_ConfigureIMEW(
    mut This: *mut IActiveIMMApp,
    mut hKL: HKL,
    mut hWnd: HWND,
    mut dwMode: DWORD,
    mut pData: *mut REGISTERWORDW,
) -> HRESULT {
    let mut rc: BOOL;

    rc = ImmConfigureIMEW(hKL, hWnd, dwMode, (pData).cast());
    if rc != 0 {
        return E_FAIL;
    } else {
        return S_OK;
    }
}

unsafe extern "system" fn ActiveIMMApp_CreateContext(This: *mut IActiveIMMApp, phIMC: *mut HIMC) -> HRESULT {
    *phIMC = ImmCreateContext();
    if !(*phIMC).is_null() {
        return S_OK;
    } else {
        return E_FAIL;
    }
}

unsafe extern "system" fn ActiveIMMApp_DestroyContext(
    This: *mut IActiveIMMApp,
    hIME: HIMC,
) -> HRESULT {
    let mut rc: BOOL = 0;
    rc = ImmDestroyContext(hIME);
    if rc != 0 {
        return S_OK;
    } else {
        return E_FAIL;
    }
}
unsafe extern "system" fn ActiveIMMApp_EnumRegisterWordA(
    This: *mut IActiveIMMApp,
    hKL: HKL,
    szReading: LPSTR,
    dwStyle: DWORD,
    szRegister: LPSTR,
    pData: LPVOID,
    pEnum: *mut *mut IEnumRegisterWordA,
) -> HRESULT {
    FIXME!("Stub\n");
    E_NOTIMPL
}
unsafe extern "system" fn ActiveIMMApp_EnumRegisterWordW(
    This: *mut IActiveIMMApp,
    hKL: HKL,
    szReading: LPWSTR,
    dwStyle: DWORD,
    szRegister: LPWSTR,
    pData: LPVOID,
    pEnum: *mut *mut IEnumRegisterWordW,
) -> HRESULT {
    FIXME!("Stub\n");
    E_NOTIMPL
}

unsafe extern "system" fn ActiveIMMApp_EscapeA(
    This: *mut IActiveIMMApp,
    hKL: HKL,
    hIMC: HIMC,
    uEscape: UINT,
    pData: LPVOID,
    plResult: *mut LRESULT,
) -> HRESULT {
    *plResult = ImmEscapeA(hKL, hIMC, uEscape, pData);
    return S_OK;
}

unsafe extern "system" fn ActiveIMMApp_EscapeW(
    mut This: *mut IActiveIMMApp,
    mut hKL: HKL,
    mut hIMC: HIMC,
    mut uEscape: UINT,
    mut pData: LPVOID,
    mut plResult: *mut LRESULT,
) -> HRESULT {
    *plResult = ImmEscapeW(hKL, hIMC, uEscape, pData);
    return S_OK;
}

unsafe extern "system" fn ActiveIMMApp_GetCandidateListA(
    This: *mut IActiveIMMApp,
    hIMC: HIMC,
    dwIndex: DWORD,
    uBufLen: UINT,
    pCandList: *mut CANDIDATELIST,
    puCopied: *mut UINT,
) -> HRESULT {
    *puCopied = ImmGetCandidateListA(
        hIMC,
        dwIndex,
        pCandList as LPCANDIDATELIST,
        uBufLen as DWORD,
    ) as UINT;
    return S_OK;
}

unsafe extern "system" fn ActiveIMMApp_GetCandidateListW(
    This: *mut IActiveIMMApp,
    hIMC: HIMC,
    dwIndex: DWORD,
    uBufLen: UINT,
    pCandList: *mut CANDIDATELIST,
    puCopied: *mut UINT,
) -> HRESULT {
    *puCopied = ImmGetCandidateListW(
        hIMC,
        dwIndex,
        pCandList as LPCANDIDATELIST,
        uBufLen as DWORD,
    ) as UINT;
    return S_OK;
}

unsafe extern "system" fn ActiveIMMApp_GetCandidateListCountA(
    This: *mut IActiveIMMApp,
    hIMC: HIMC,
    pdwListSize: *mut DWORD,
    pdwBufLen: *mut DWORD,
) -> HRESULT {
    *pdwBufLen = ImmGetCandidateListCountA(hIMC, pdwListSize);
    return S_OK;
}

unsafe extern "system" fn ActiveIMMApp_GetCandidateListCountW(
    This: *mut IActiveIMMApp,
    hIMC: HIMC,
    pdwListSize: *mut DWORD,
    pdwBufLen: *mut DWORD,
) -> HRESULT {
    *pdwBufLen = ImmGetCandidateListCountA(hIMC, pdwListSize);
    return S_OK;
}
unsafe extern "system" fn ActiveIMMApp_GetCandidateWindow(This: *mut IActiveIMMApp, hIMC: HIMC, dwIndex: DWORD, pCandidate: *mut CANDIDATEFORM) -> HRESULT {
    let mut rc: BOOL;
    rc = ImmGetCandidateWindow(hIMC, dwIndex, pCandidate);
    if rc != 0 {
        return S_OK;
    } else {
        return E_FAIL;
    }
}

unsafe extern "system" fn ActiveIMMApp_GetCompositionFontA(This: *mut IActiveIMMApp, hIMC: HIMC, plf: *mut LOGFONTA) -> HRESULT {
    let mut rc: BOOL;
    rc = ImmGetCompositionFontA(hIMC, plf);
    if rc != 0 {
        return S_OK;
    } else {
        return E_FAIL;
    }
}

unsafe extern "system" fn ActiveIMMApp_GetCompositionFontW(
    This: *mut IActiveIMMApp,
    hIMC: HIMC,
    plf: *mut LOGFONTW,
) -> HRESULT {
    let mut rc: BOOL;
    rc = ImmGetCompositionFontW(hIMC, plf);
    if rc != 0 {
        return S_OK;
    } else {
        return E_FAIL;
    }
}
unsafe extern "system" fn ActiveIMMApp_GetCompositionStringA(
    mut This: *mut IActiveIMMApp,
    mut hIMC: HIMC,
    mut dwIndex: DWORD,
    mut dwBufLen: DWORD,
    mut plCopied: *mut LONG,
    mut pBuf: LPVOID,
) -> HRESULT {
    *plCopied = ImmGetCompositionStringA(hIMC, dwIndex, pBuf, dwBufLen);
    return S_OK;
}

unsafe extern "system" fn ActiveIMMApp_GetCompositionStringW(
    This: *mut IActiveIMMApp,
    hIMC: HIMC,
    dwIndex: DWORD,
    dwBufLen: DWORD,
    plCopied: *mut LONG,
    pBuf: LPVOID,
) -> HRESULT {
    *plCopied = ImmGetCompositionStringW(hIMC, dwIndex, pBuf, dwBufLen);
    return S_OK;
}

unsafe extern "system" fn ActiveIMMApp_GetCompositionWindow(
    mut This: *mut IActiveIMMApp,
    mut hIMC: HIMC,
    mut pCompForm: *mut COMPOSITIONFORM,
) -> HRESULT {
    let mut rc: BOOL = 0;
    rc = ImmGetCompositionWindow(hIMC, pCompForm);
    if rc != 0 {
        return S_OK;
    } else {
        return E_FAIL;
    }
}

unsafe extern "system" fn ActiveIMMApp_GetContext(This: *mut IActiveIMMApp, hwnd: HWND, phIMC: *mut HIMC) -> HRESULT {
    *phIMC = ImmGetContext(hwnd);
    return S_OK;
}

unsafe extern "system" fn ActiveIMMApp_GetConversionListA(
    This: *mut IActiveIMMApp,
    hKL: HKL,
    hIMC: HIMC,
    pSrc: LPSTR,
    uBufLen: UINT,
    uFlag: UINT,
    pDst: *mut CANDIDATELIST,
    puCopied: *mut UINT,
) -> HRESULT {
    *puCopied = ImmGetConversionListA(
        hKL,
        hIMC,
        pSrc as LPCSTR,
        pDst as LPCANDIDATELIST,
        uBufLen as DWORD,
        uFlag,
    ) as UINT;
    return S_OK;
}

unsafe extern "system" fn ActiveIMMApp_GetConversionListW(This: *mut IActiveIMMApp, hKL: HKL, hIMC: HIMC, pSrc: LPWSTR, uBufLen: UINT, uFlag: UINT, pDst: *mut CANDIDATELIST, puCopied: *mut UINT) -> HRESULT {
    *puCopied = ImmGetConversionListW(hKL, hIMC, pSrc, pDst, uBufLen, uFlag) as UINT;
    return S_OK;
}

unsafe extern "system" fn ActiveIMMApp_GetConversionStatus(
    This: *mut IActiveIMMApp,
    hIMC: HIMC,
    pfdwConversion: *mut DWORD,
    pfdwSentence: *mut DWORD,
) -> HRESULT {
    let mut rc: BOOL;

    rc = ImmGetConversionStatus(hIMC, pfdwConversion, pfdwSentence);

    if rc != 0 {
        return S_OK;
    } else {
        return E_FAIL;
    }
}

unsafe extern "system" fn ActiveIMMApp_GetDefaultIMEWnd(
    This: *mut IActiveIMMApp,
    hWnd: HWND,
    phDefWnd: *mut HWND,
) -> HRESULT {
    *phDefWnd = ImmGetDefaultIMEWnd(hWnd);
    return S_OK;
}

unsafe extern "system" fn ActiveIMMApp_GetDescriptionA(This: *mut IActiveIMMApp, hKL: HKL, uBufLen: UINT, szDescription: LPSTR, puCopied: *mut UINT) -> HRESULT {
    *puCopied = ImmGetDescriptionA(hKL, szDescription, uBufLen);
    return S_OK;
}

unsafe extern "system" fn ActiveIMMApp_GetDescriptionW(
    This: *mut IActiveIMMApp,
    hKL: HKL,
    uBufLen: UINT,
    szDescription: LPWSTR,
    puCopied: *mut UINT,
) -> HRESULT {
    *puCopied = ImmGetDescriptionW(hKL, szDescription, uBufLen);
    return S_OK;
}

unsafe extern "system" fn ActiveIMMApp_GetGuideLineA(This: *mut IActiveIMMApp, hIMC: HIMC, dwIndex: DWORD, dwBufLen: DWORD, pBuf: LPSTR, pdwResult: *mut DWORD) -> HRESULT {
    *pdwResult = ImmGetGuideLineA(hIMC, dwIndex, pBuf, dwBufLen);
    return S_OK;
}

unsafe extern "system" fn ActiveIMMApp_GetGuideLineW(
    This: *mut IActiveIMMApp,
    hIMC: HIMC,
    dwIndex: DWORD,
    dwBufLen: DWORD,
    pBuf: LPWSTR,
    pdwResult: *mut DWORD,
) -> HRESULT {
    *pdwResult = ImmGetGuideLineW(hIMC, dwIndex, pBuf, dwBufLen);
    return S_OK;
}

unsafe extern "system" fn ActiveIMMApp_GetIMEFileNameA(This: *mut IActiveIMMApp, hKL: HKL, uBufLen: UINT, szFileName: LPSTR, puCopied: *mut UINT) -> HRESULT {
    *puCopied = ImmGetIMEFileNameA(hKL, szFileName, uBufLen);
    return S_OK;
}

unsafe extern "system" fn ActiveIMMApp_GetIMEFileNameW(
    This: *mut IActiveIMMApp,
    hKL: HKL,
    uBufLen: UINT,
    szFileName: LPWSTR,
    puCopied: *mut UINT,
) -> HRESULT {
    *puCopied = ImmGetIMEFileNameW(hKL, szFileName, uBufLen);
    return S_OK;
}
unsafe extern "system" fn ActiveIMMApp_GetOpenStatus(
    mut This: *mut IActiveIMMApp,
    mut hIMC: HIMC,
) -> HRESULT {
    return ImmGetOpenStatus(hIMC);
}

unsafe extern "system" fn ActiveIMMApp_GetProperty(This: *mut IActiveIMMApp, hKL: HKL, fdwIndex: DWORD, pdwProperty: *mut DWORD) -> HRESULT {
    *pdwProperty = ImmGetProperty(hKL, fdwIndex);
    return S_OK;
}

unsafe extern "system" fn ActiveIMMApp_GetRegisterWordStyleA(This: *mut IActiveIMMApp, hKL: HKL, nItem: UINT, pStyleBuf: *mut STYLEBUFA, puCopied: *mut UINT) -> HRESULT {
    *puCopied = ImmGetRegisterWordStyleA(hKL, nItem, pStyleBuf as LPSTYLEBUFA);
    return S_OK;
}
unsafe extern "system" fn ActiveIMMApp_GetRegisterWordStyleW(This: *mut IActiveIMMApp, hKL: HKL, nItem: UINT, pStyleBuf: *mut STYLEBUFW, puCopied: *mut UINT) -> HRESULT {
    *puCopied = ImmGetRegisterWordStyleW(hKL, nItem, pStyleBuf);
    return S_OK;
}

unsafe extern "system" fn ActiveIMMApp_GetStatusWindowPos(
    This: *mut IActiveIMMApp,
    hIMC: HIMC,
    pptPos: *mut POINT,
) -> HRESULT {
    let mut rc: BOOL = 0;
    rc = ImmGetStatusWindowPos(hIMC, pptPos);

    if rc != 0 {
        return S_OK;
    } else {
        return E_FAIL;
    }
}

unsafe extern "system" fn ActiveIMMApp_GetVirtualKey(This: *mut IActiveIMMApp, hWnd: HWND, puVirtualKey: *mut UINT) -> HRESULT {
    *puVirtualKey = ImmGetVirtualKey(hWnd);
    return S_OK;
}

unsafe extern "system" fn ActiveIMMApp_InstallIMEA(This: *mut IActiveIMMApp, szIMEFileName: LPSTR, szLayoutText: LPSTR, phKL: *mut HKL) -> HRESULT {
    *phKL = ImmInstallIMEA(szIMEFileName as *const i8, szLayoutText as *const i8);
    return S_OK;
}

unsafe extern "system" fn ActiveIMMApp_InstallIMEW(This: *mut IActiveIMMApp, szIMEFileName: LPWSTR, szLayoutText: LPWSTR, phKL: *mut HKL) -> HRESULT {
    *phKL = ImmInstallIMEW(szIMEFileName as *const u16, szLayoutText as *const u16);
    return S_OK;
}

unsafe extern "system" fn ActiveIMMApp_IsIME(This: *mut IActiveIMMApp, hKL: HKL) -> HRESULT {
    return ImmIsIME(hKL);
}

unsafe extern "system" fn ActiveIMMApp_IsUIMessageA(
    This: *mut IActiveIMMApp,
    hWndIME: HWND,
    msg: UINT,
    wParam: WPARAM,
    lParam: LPARAM,
) -> HRESULT {
    return ImmIsUIMessageA(hWndIME, msg, wParam, lParam);
}

unsafe extern "system" fn ActiveIMMApp_IsUIMessageW(This: *mut IActiveIMMApp, hWndIME: HWND, msg: UINT, wParam: WPARAM, lParam: LPARAM) -> HRESULT {
    return ImmIsUIMessageW(hWndIME, msg, wParam, lParam) as HRESULT;
}

unsafe extern "system" fn ActiveIMMApp_NotifyIME(
    mut This: *mut IActiveIMMApp,
    mut hIMC: HIMC,
    mut dwAction: DWORD,
    mut dwIndex: DWORD,
    mut dwValue: DWORD,
) -> HRESULT {
    let mut rc: BOOL = 0;

    rc = ImmNotifyIME(hIMC, dwAction, dwIndex, dwValue as DWORD_PTR);

    if rc != 0 {
        return S_OK;
    } else {
        return E_FAIL;
    }
}

unsafe extern "system" fn ActiveIMMApp_RegisterWordA(
    This: *mut IActiveIMMApp,
    hKL: HKL,
    szReading: LPSTR,
    dwStyle: DWORD,
    szRegister: LPSTR,
) -> HRESULT {
    let mut rc: BOOL;

    rc = ImmRegisterWordA(hKL, szReading as LPCSTR, dwStyle, szRegister as LPCSTR);

    if rc != 0 {
        return S_OK;
    } else {
        return E_FAIL;
    }
}

unsafe extern "system" fn ActiveIMMApp_RegisterWordW(
    This: *mut IActiveIMMApp,
    hKL: HKL,
    szReading: LPWSTR,
    dwStyle: DWORD,
    szRegister: LPWSTR,
) -> HRESULT {
    let mut rc: BOOL = 0;

    rc = ImmRegisterWordW(hKL, szReading as LPCWSTR, dwStyle, szRegister as LPCWSTR);

    if rc != 0 {
        return S_OK;
    } else {
        return E_FAIL;
    }
}

unsafe extern "system" fn ActiveIMMApp_ReleaseContext(
    This: *mut IActiveIMMApp,
    hWnd: HWND,
    hIMC: HIMC,
) -> HRESULT {
    let mut rc: BOOL;

    rc = ImmReleaseContext(hWnd, hIMC);

    if rc != 0 {
        return S_OK;
    } else {
        return E_FAIL;
    }
}
unsafe extern "system" fn ActiveIMMApp_SetCandidateWindow(This: *mut IActiveIMMApp, hIMC: HIMC, pCandidate: *mut CANDIDATEFORM) -> HRESULT {
    let mut rc: BOOL;

    rc = ImmSetCandidateWindow(hIMC, pCandidate);

    if rc != 0 {
        return S_OK;
    } else {
        return E_FAIL;
    }
}

unsafe extern "system" fn ActiveIMMApp_SetCompositionFontA(
    This: *mut IActiveIMMApp,
    hIMC: HIMC,
    plf: *mut LOGFONTA,
) -> HRESULT {
    let mut rc: BOOL;

    rc = ImmSetCompositionFontA(hIMC, plf);

    if rc != 0 {
        return S_OK;
    } else {
        return E_FAIL;
    }
}

unsafe extern "system" fn ActiveIMMApp_SetCompositionFontW(
    This: *mut IActiveIMMApp,
    hIMC: HIMC,
    plf: *mut LOGFONTW,
) -> HRESULT {
    let mut rc: BOOL = 0;

    rc = ImmSetCompositionFontW(hIMC, plf);

    if rc != 0 {
        return S_OK;
    } else {
        return E_FAIL;
    }
}

unsafe extern "system" fn ActiveIMMApp_SetCompositionStringA(This: *mut IActiveIMMApp, hIMC: HIMC, dwIndex: DWORD, pComp: LPVOID, dwCompLen: DWORD, pRead: LPVOID, dwReadLen: DWORD) -> HRESULT {
    let mut rc: BOOL;

    rc = ImmSetCompositionStringA(hIMC, dwIndex, pComp, dwCompLen, pRead, dwReadLen);

    if rc != 0 {
        return S_OK;
    } else {
        return E_FAIL;
    }
}

unsafe extern "system" fn ActiveIMMApp_SetCompositionStringW(
    This: *mut IActiveIMMApp,
    hIMC: HIMC,
    dwIndex: DWORD,
    pComp: LPVOID,
    dwCompLen: DWORD,
    pRead: LPVOID,
    dwReadLen: DWORD,
) -> HRESULT {
    let mut rc: BOOL;

    rc = ImmSetCompositionStringW(hIMC, dwIndex, pComp, dwCompLen, pRead, dwReadLen);

    if rc != 0 {
        return S_OK;
    } else {
        return E_FAIL;
    }
}

unsafe extern "system" fn ActiveIMMApp_SetCompositionWindow(
    This: *mut IActiveIMMApp,
    hIMC: HIMC,
    pCompForm: *mut COMPOSITIONFORM,
) -> HRESULT {
    let mut rc: BOOL;

    rc = ImmSetCompositionWindow(hIMC, pCompForm);

    if rc != 0 {
        return S_OK;
    } else {
        return E_FAIL;
    }
}

unsafe extern "system" fn ActiveIMMApp_SetConversionStatus(This: *mut IActiveIMMApp, hIMC: HIMC, fdwConversion: DWORD, fdwSentence: DWORD) -> HRESULT {
    let mut rc: BOOL;

    rc = ImmSetConversionStatus(hIMC, fdwConversion, fdwSentence);

    if rc != 0 {
        return S_OK;
    } else {
        return E_FAIL;
    }
}
unsafe extern "system" fn ActiveIMMApp_SetOpenStatus(This: *mut IActiveIMMApp, hIMC: HIMC, fOpen: BOOL) -> HRESULT {
    let mut rc: BOOL;

    rc = ImmSetOpenStatus(hIMC, fOpen);

    if rc != 0 {
        return S_OK;
    } else {
        return E_FAIL;
    }
}

unsafe extern "system" fn ActiveIMMApp_SetStatusWindowPos(
    This: *mut IActiveIMMApp,
    hIMC: HIMC,
    pptPos: *mut POINT,
) -> HRESULT {
    let mut rc: BOOL = 0;
    rc = ImmSetStatusWindowPos(hIMC, pptPos);

    if rc != 0 {
        return S_OK;
    } else {
        return E_FAIL;
    }
}

unsafe extern "system" fn ActiveIMMApp_SimulateHotKey(
    This: *mut IActiveIMMApp,
    hwnd: HWND,
    dwHotKeyID: DWORD,
) -> HRESULT {
    let mut rc: BOOL;

    rc = ImmSimulateHotKey(hwnd, dwHotKeyID);

    if rc != 0 {
        return S_OK;
    } else {
        return E_FAIL;
    }
}

unsafe extern "system" fn ActiveIMMApp_UnregisterWordA(This: *mut IActiveIMMApp, hKL: HKL, szReading: LPSTR, dwStyle: DWORD, szUnregister: LPSTR) -> HRESULT {
    let mut rc: BOOL;

    rc = ImmUnregisterWordA(hKL, szReading as LPCSTR, dwStyle, szUnregister as LPCSTR);

    if rc != 0 {
        return S_OK;
    } else {
        return E_FAIL;
    }
}
unsafe extern "system" fn ActiveIMMApp_UnregisterWordW(
    mut This: *mut IActiveIMMApp,
    mut hKL: HKL,
    mut szReading: LPWSTR,
    mut dwStyle: DWORD,
    mut szUnregister: LPWSTR,
) -> HRESULT {
    let mut rc: BOOL = 0;
    rc = ImmUnregisterWordW(hKL, szReading as *const u16, dwStyle, szUnregister as *const u16);
    if rc != 0 {
        return S_OK;
    } else {
        return E_FAIL;
    };
}
unsafe extern "system" fn ActiveIMMApp_Activate(
    This: *mut IActiveIMMApp,
    fRestoreLayout: BOOL,
) -> HRESULT {
    FIXME!("Stub\n");
    S_OK
}
unsafe extern "system" fn ActiveIMMApp_Deactivate(This: *mut IActiveIMMApp) -> HRESULT {
    FIXME!("Stub\n");
    S_OK
}
unsafe extern "system" fn ActiveIMMApp_OnDefWindowProc(
    This: *mut IActiveIMMApp,
    hWnd: HWND,
    Msg: UINT,
    wParam: WPARAM,
    lParam: LPARAM,
    plResult: *mut LRESULT,
) -> HRESULT {
    FIXME!("Stub (%p %x %Ix %Ix)\n",hWnd,Msg,wParam,lParam);
    E_FAIL
}
unsafe extern "system" fn ActiveIMMApp_FilterClientWindows(
    This: *mut IActiveIMMApp,
    aaClassList: *mut ATOM,
    uSize: UINT,
) -> HRESULT {
    FIXME!("Stub\n");
    S_OK
}
unsafe extern "system" fn ActiveIMMApp_GetCodePageA(
    This: *mut IActiveIMMApp,
    hKL: HKL,
    uCodePage: *mut UINT,
) -> HRESULT {
    FIXME!("Stub\n");
    E_NOTIMPL
}
unsafe extern "system" fn ActiveIMMApp_GetLangId(
    This: *mut IActiveIMMApp,
    hKL: HKL,
    plid: *mut LANGID,
) -> HRESULT {
    FIXME!("Stub\n");
    E_NOTIMPL
}

unsafe extern "system" fn ActiveIMMApp_AssociateContextEx(
    This: *mut IActiveIMMApp,
    hWnd: HWND,
    hIMC: HIMC,
    dwFlags: DWORD,
) -> HRESULT {
    let mut rc: BOOL;

    rc = ImmAssociateContextEx(hWnd, hIMC, dwFlags);

    if rc != 0 {
        return S_OK;
    } else {
        return E_FAIL;
    }
}

unsafe extern "system" fn ActiveIMMApp_DisableIME(This: *mut IActiveIMMApp, idThread: DWORD) -> HRESULT {
    let mut rc: BOOL;

    rc = ImmDisableIME(idThread);

    if rc != 0 {
        return S_OK;
    } else {
        return E_FAIL;
    }
}

unsafe extern "system" fn ActiveIMMApp_GetImeMenuItemsA(
    mut This: *mut IActiveIMMApp,
    mut hIMC: HIMC,
    mut dwFlags: DWORD,
    mut dwType: DWORD,
    mut pImeParentMenu: *mut IMEMENUITEMINFOA,
    mut pImeMenu: *mut IMEMENUITEMINFOA,
    mut dwSize: DWORD,
    mut pdwResult: *mut DWORD,
) -> HRESULT {
    *pdwResult = ImmGetImeMenuItemsA(
        hIMC,
        dwFlags,
        dwType,
        pImeParentMenu,
        pImeMenu,
        dwSize,
    );
    return S_OK;
}

unsafe extern "system" fn ActiveIMMApp_GetImeMenuItemsW(This: *mut IActiveIMMApp, hIMC: HIMC, dwFlags: DWORD, dwType: DWORD, pImeParentMenu: *mut IMEMENUITEMINFOW, pImeMenu: *mut IMEMENUITEMINFOW, dwSize: DWORD, pdwResult: *mut DWORD) -> HRESULT {
    *pdwResult = ImmGetImeMenuItemsW(hIMC, dwFlags, dwType, pImeParentMenu, pImeMenu, dwSize);
    return S_OK;
}
unsafe extern "system" fn ActiveIMMApp_EnumInputContext(
    This: *mut IActiveIMMApp,
    idThread: DWORD,
    ppEnum: *mut *mut IEnumInputContext,
) -> HRESULT {
    FIXME!("Stub\n");
    E_NOTIMPL
}

unsafe extern "C" fn impl_from_IActiveIMMMessagePumpOwner(
    iface: *mut IActiveIMMMessagePumpOwner,
) -> *mut ActiveIMMApp {
    return CONTAINING_RECORD!(iface, ActiveIMMApp, IActiveIMMMessagePumpOwner_iface);
}

unsafe extern "system" fn ActiveIMMMessagePumpOwner_QueryInterface(iface: *mut IActiveIMMMessagePumpOwner, iid: REFIID, ppvOut: *mut LPVOID) -> HRESULT {
    let mut This: *mut ActiveIMMApp = impl_from_IActiveIMMMessagePumpOwner(iface);
    return IActiveIMMApp_QueryInterface(core::ptr::addr_of_mut!((*This).IActiveIMMApp_iface), iid, ppvOut);
}

unsafe extern "system" fn ActiveIMMMessagePumpOwner_AddRef(
    iface: *mut IActiveIMMMessagePumpOwner,
) -> ULONG {
    let This: *mut ActiveIMMApp = impl_from_IActiveIMMMessagePumpOwner(iface);
    return IActiveIMMApp_AddRef(core::ptr::addr_of_mut!((*This).IActiveIMMApp_iface));
}

unsafe extern "system" fn ActiveIMMMessagePumpOwner_Release(iface: *mut IActiveIMMMessagePumpOwner) -> ULONG {
    let mut This: *mut ActiveIMMApp = impl_from_IActiveIMMMessagePumpOwner(iface);
    return IActiveIMMApp_Release(core::ptr::addr_of_mut!((*This).IActiveIMMApp_iface));
}

unsafe extern "system" fn ActiveIMMMessagePumpOwner_Start(iface: *mut IActiveIMMMessagePumpOwner) -> HRESULT {
    let mut This: *mut ActiveIMMApp = impl_from_IActiveIMMMessagePumpOwner(iface);
    WINE_FIXME!("(%p)->(): stub\n", This);
    return E_NOTIMPL;
}
unsafe extern "system" fn ActiveIMMMessagePumpOwner_End(mut iface: *mut IActiveIMMMessagePumpOwner) -> HRESULT {
    let mut This: *mut ActiveIMMApp = impl_from_IActiveIMMMessagePumpOwner(iface);
    WINE_FIXME!("(%p)->(): stub\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn ActiveIMMMessagePumpOwner_OnTranslateMessage(iface: *mut IActiveIMMMessagePumpOwner, msg: *const MSG) -> HRESULT {
    let mut This: *mut ActiveIMMApp = impl_from_IActiveIMMMessagePumpOwner(iface);
    FIXME!("(%p)->(%p): stub\n", This, msg);
    return E_NOTIMPL;
}

unsafe extern "system" fn ActiveIMMMessagePumpOwner_Pause(iface: *mut IActiveIMMMessagePumpOwner, cookie: *mut DWORD) -> HRESULT {
    let This: *mut ActiveIMMApp = impl_from_IActiveIMMMessagePumpOwner(iface);
    FIXME!("(%p)->(%p): stub\n", This, cookie);
    return E_NOTIMPL;
}

unsafe extern "system" fn ActiveIMMMessagePumpOwner_Resume(iface: *mut IActiveIMMMessagePumpOwner, cookie: DWORD) -> HRESULT {
    let mut This: *mut ActiveIMMApp = impl_from_IActiveIMMMessagePumpOwner(iface);
    FIXME!("(%p)->(%lu): stub\n", This, cookie);
    return E_NOTIMPL;
}
#[no_mangle]
pub unsafe extern "C" fn ActiveIMMApp_Constructor(
    mut pUnkOuter: *mut IUnknown,
    mut ppOut: *mut *mut IUnknown,
) -> HRESULT {
    let mut This: *mut ActiveIMMApp = core::ptr::null_mut::<ActiveIMMApp>();
    if !pUnkOuter.is_null() {
        return CLASS_E_NOAGGREGATION;
    }
    This = HeapAlloc(
        GetProcessHeap(),
        HEAP_ZERO_MEMORY as DWORD,
        core::mem::size_of::<ActiveIMMApp>() as SIZE_T,
    ) as *mut ActiveIMMApp;
    if This.is_null() {
        return E_OUTOFMEMORY;
    }
    (*This).IActiveIMMApp_iface.lpVtbl = &raw const ActiveIMMAppVtbl;
    (*This).IActiveIMMMessagePumpOwner_iface.lpVtbl = &raw const ActiveIMMMessagePumpOwnerVtbl;
    (*This).refCount = 1 as LONG;
    WINE_TRACE!("returning %p\n", This);
    *ppOut = &raw mut (*This).IActiveIMMApp_iface as *mut IUnknown;
    return S_OK;
}

// COM vtable tables — generated from activeimmapp.c by vtbl_gen.py
/// activeimmapp.c:739 `static const IActiveIMMAppVtbl ActiveIMMAppVtbl`  (slot order: rust:types_amd64.rs)
pub static ActiveIMMAppVtbl: IActiveIMMAppVtbl = IActiveIMMAppVtbl {
    QueryInterface: Some(ActiveIMMApp_QueryInterface),
    AddRef: Some(ActiveIMMApp_AddRef),
    Release: Some(ActiveIMMApp_Release),
    AssociateContext: Some(ActiveIMMApp_AssociateContext),
    ConfigureIMEA: Some(ActiveIMMApp_ConfigureIMEA),
    ConfigureIMEW: Some(ActiveIMMApp_ConfigureIMEW),
    CreateContext: Some(ActiveIMMApp_CreateContext),
    DestroyContext: Some(ActiveIMMApp_DestroyContext),
    EnumRegisterWordA: Some(ActiveIMMApp_EnumRegisterWordA),
    EnumRegisterWordW: Some(ActiveIMMApp_EnumRegisterWordW),
    EscapeA: Some(ActiveIMMApp_EscapeA),
    EscapeW: Some(ActiveIMMApp_EscapeW),
    GetCandidateListA: Some(ActiveIMMApp_GetCandidateListA),
    GetCandidateListW: Some(ActiveIMMApp_GetCandidateListW),
    GetCandidateListCountA: Some(ActiveIMMApp_GetCandidateListCountA),
    GetCandidateListCountW: Some(ActiveIMMApp_GetCandidateListCountW),
    GetCandidateWindow: Some(ActiveIMMApp_GetCandidateWindow),
    GetCompositionFontA: Some(ActiveIMMApp_GetCompositionFontA),
    GetCompositionFontW: Some(ActiveIMMApp_GetCompositionFontW),
    GetCompositionStringA: Some(ActiveIMMApp_GetCompositionStringA),
    GetCompositionStringW: Some(ActiveIMMApp_GetCompositionStringW),
    GetCompositionWindow: Some(ActiveIMMApp_GetCompositionWindow),
    GetContext: Some(ActiveIMMApp_GetContext),
    GetConversionListA: Some(ActiveIMMApp_GetConversionListA),
    GetConversionListW: Some(ActiveIMMApp_GetConversionListW),
    GetConversionStatus: Some(ActiveIMMApp_GetConversionStatus),
    GetDefaultIMEWnd: Some(ActiveIMMApp_GetDefaultIMEWnd),
    GetDescriptionA: Some(ActiveIMMApp_GetDescriptionA),
    GetDescriptionW: Some(ActiveIMMApp_GetDescriptionW),
    GetGuideLineA: Some(ActiveIMMApp_GetGuideLineA),
    GetGuideLineW: Some(ActiveIMMApp_GetGuideLineW),
    GetIMEFileNameA: Some(ActiveIMMApp_GetIMEFileNameA),
    GetIMEFileNameW: Some(ActiveIMMApp_GetIMEFileNameW),
    GetOpenStatus: Some(ActiveIMMApp_GetOpenStatus),
    GetProperty: Some(ActiveIMMApp_GetProperty),
    GetRegisterWordStyleA: Some(ActiveIMMApp_GetRegisterWordStyleA),
    GetRegisterWordStyleW: Some(ActiveIMMApp_GetRegisterWordStyleW),
    GetStatusWindowPos: Some(ActiveIMMApp_GetStatusWindowPos),
    GetVirtualKey: Some(ActiveIMMApp_GetVirtualKey),
    InstallIMEA: Some(ActiveIMMApp_InstallIMEA),
    InstallIMEW: Some(ActiveIMMApp_InstallIMEW),
    IsIME: Some(ActiveIMMApp_IsIME),
    IsUIMessageA: Some(ActiveIMMApp_IsUIMessageA),
    IsUIMessageW: Some(ActiveIMMApp_IsUIMessageW),
    NotifyIME: Some(ActiveIMMApp_NotifyIME),
    RegisterWordA: Some(ActiveIMMApp_RegisterWordA),
    RegisterWordW: Some(ActiveIMMApp_RegisterWordW),
    ReleaseContext: Some(ActiveIMMApp_ReleaseContext),
    SetCandidateWindow: Some(ActiveIMMApp_SetCandidateWindow),
    SetCompositionFontA: Some(ActiveIMMApp_SetCompositionFontA),
    SetCompositionFontW: Some(ActiveIMMApp_SetCompositionFontW),
    SetCompositionStringA: Some(ActiveIMMApp_SetCompositionStringA),
    SetCompositionStringW: Some(ActiveIMMApp_SetCompositionStringW),
    SetCompositionWindow: Some(ActiveIMMApp_SetCompositionWindow),
    SetConversionStatus: Some(ActiveIMMApp_SetConversionStatus),
    SetOpenStatus: Some(ActiveIMMApp_SetOpenStatus),
    SetStatusWindowPos: Some(ActiveIMMApp_SetStatusWindowPos),
    SimulateHotKey: Some(ActiveIMMApp_SimulateHotKey),
    UnregisterWordA: Some(ActiveIMMApp_UnregisterWordA),
    UnregisterWordW: Some(ActiveIMMApp_UnregisterWordW),
    Activate: Some(ActiveIMMApp_Activate),
    Deactivate: Some(ActiveIMMApp_Deactivate),
    OnDefWindowProc: Some(ActiveIMMApp_OnDefWindowProc),
    FilterClientWindows: Some(ActiveIMMApp_FilterClientWindows),
    GetCodePageA: Some(ActiveIMMApp_GetCodePageA),
    GetLangId: Some(ActiveIMMApp_GetLangId),
    AssociateContextEx: Some(ActiveIMMApp_AssociateContextEx),
    DisableIME: Some(ActiveIMMApp_DisableIME),
    GetImeMenuItemsA: Some(ActiveIMMApp_GetImeMenuItemsA),
    GetImeMenuItemsW: Some(ActiveIMMApp_GetImeMenuItemsW),
    EnumInputContext: Some(ActiveIMMApp_EnumInputContext),
};

/// activeimmapp.c:878 `static const IActiveIMMMessagePumpOwnerVtbl ActiveIMMMessagePumpOwnerVtbl`  (slot order: rust:types_amd64.rs)
pub static ActiveIMMMessagePumpOwnerVtbl: IActiveIMMMessagePumpOwnerVtbl = IActiveIMMMessagePumpOwnerVtbl {
    QueryInterface: Some(ActiveIMMMessagePumpOwner_QueryInterface),
    AddRef: Some(ActiveIMMMessagePumpOwner_AddRef),
    Release: Some(ActiveIMMMessagePumpOwner_Release),
    Start: Some(ActiveIMMMessagePumpOwner_Start),
    End: Some(ActiveIMMMessagePumpOwner_End),
    OnTranslateMessage: Some(ActiveIMMMessagePumpOwner_OnTranslateMessage),
    Pause: Some(ActiveIMMMessagePumpOwner_Pause),
    Resume: Some(ActiveIMMMessagePumpOwner_Resume),
};
