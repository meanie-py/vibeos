use crate::atl::atl::AtlPixelToHiMetric;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_2FC7889C1703: [u16; 9] = [0x0041u16, 0x0074, 0x006C, 0x0041, 0x0078, 0x0057, 0x0069, 0x006E, 0x0000];
pub static RUSTCONV_WSTR_93B50B47AE4A: [u16; 6] = [0x0041u16, 0x0058, 0x0057, 0x0049, 0x004E, 0x0000];
pub static RUSTCONV_WSTR_F4AAD34A8946: [u16; 8] = [0x006Du16, 0x0073, 0x0068, 0x0074, 0x006D, 0x006C, 0x003A, 0x0000];
pub static RUSTCONV_WSTR_FD5177E0238E: [u16; 16] = [
    0x005Fu16, 0x005F, 0x0057, 0x0049, 0x004E, 0x0045, 0x005F, 0x0041, 0x0054, 0x004C,
    0x005F, 0x0049, 0x004F, 0x0043, 0x0053, 0x0000,
];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
#[repr(C)]
#[derive(Copy, Clone)]
pub struct IOCS {
    pub IOleClientSite_iface: IOleClientSite,
    pub IOleContainer_iface: IOleContainer,
    pub IOleInPlaceSiteWindowless_iface: IOleInPlaceSiteWindowless,
    pub IOleInPlaceFrame_iface: IOleInPlaceFrame,
    pub IOleControlSite_iface: IOleControlSite,
    pub ref_: LONG,
    pub hWnd: HWND,
    pub control: *mut IOleObject,
    pub size: RECT,
    pub OrigWndProc: WNDPROC,
    pub fActive: BOOL,
    pub fInPlace: BOOL,
    pub fWindowless: BOOL,
}
pub type PIOCS = *mut IOCS;

pub const IsEmpty: u32 = 0;
pub const IsGUID: u32 = 1;
pub const IsHTML: u32 = 2;
pub const IsURL: u32 = 3;
pub const IsUnknown: u32 = 4;
unsafe extern "system" fn AtlAxWin_wndproc(hWnd: HWND, wMsg: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT {
    if wMsg == WM_CREATE {
            let len: DWORD = GetWindowTextLengthW(hWnd) as DWORD + 1;
            let ptr: *mut WCHAR = malloc((len as usize) * core::mem::size_of::<WCHAR>()) as *mut WCHAR;
            if ptr.is_null() {
                return 1;
            }
            GetWindowTextW(hWnd, ptr, len as i32);
            AtlAxCreateControlEx(ptr, hWnd, core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut());
            free(ptr as *mut core::ffi::c_void);
            return 0;
    }
    return DefWindowProcW(hWnd, wMsg, wParam, lParam);
}

#[no_mangle]
pub unsafe extern "system" fn AtlAxWinInit() -> BOOL {
    let mut wcex: WNDCLASSEXW = core::mem::zeroed();
    // `L"AtlAxWin" ATL_NAME_SUFFIX`: the suffix is the version, empty at <= 3.0 (atl.dll),
    // "80" for atl80, "100" for atl100. (The C's 9.0/11.0 arms have no DLL here.)
    #[cfg(not(any(feature = "atl80", feature = "atl100")))]
    static AtlAxWinW: [u16; 9] = ['A' as u16, 't' as u16, 'l' as u16, 'A' as u16, 'x' as u16, 'W' as u16, 'i' as u16, 'n' as u16, 0];
    #[cfg(feature = "atl80")]
    static AtlAxWinW: [u16; 11] = ['A' as u16, 't' as u16, 'l' as u16, 'A' as u16, 'x' as u16, 'W' as u16, 'i' as u16, 'n' as u16, '8' as u16, '0' as u16, 0];
    #[cfg(feature = "atl100")]
    static AtlAxWinW: [u16; 12] = ['A' as u16, 't' as u16, 'l' as u16, 'A' as u16, 'x' as u16, 'W' as u16, 'i' as u16, 'n' as u16, '1' as u16, '0' as u16, '0' as u16, 0];

    FIXME!("version %04x semi-stub\n", ATL_VER);

    if (OleInitialize(core::ptr::null_mut()) as i32) < 0 {
        return (FALSE) as BOOL;
    }

    wcex.cbSize = core::mem::size_of::<WNDCLASSEXW>() as u32;
    wcex.style = CS_GLOBALCLASS | (if ATL_VER > _ATL_VER_30 { CS_DBLCLKS } else { 0 });
    wcex.cbClsExtra = 0;
    wcex.cbWndExtra = 0;
    wcex.hInstance = GetModuleHandleW(core::ptr::null()) as HINSTANCE;
    wcex.hIcon = core::ptr::null_mut();
    wcex.hCursor = core::ptr::null_mut();
    wcex.hbrBackground = core::ptr::null_mut();
    wcex.lpszMenuName = core::ptr::null();
    wcex.hIconSm = core::ptr::null_mut();

    wcex.lpfnWndProc = Some(AtlAxWin_wndproc);
    wcex.lpszClassName = AtlAxWinW.as_ptr();
    if RegisterClassExW(&mut wcex) == 0 {
        return (FALSE) as BOOL;
    }

    if ATL_VER > _ATL_VER_30 {
        // `L"AtlAxWinLic" ATL_NAME_SUFFIX`. The translation (built at 3.0) had dropped the
        // suffix; at 3.0 this block never runs.
        #[cfg(not(any(feature = "atl80", feature = "atl100")))]
        static AtlAxWinLicW: [u16; 12] = ['A' as u16, 't' as u16, 'l' as u16, 'A' as u16, 'x' as u16, 'W' as u16, 'i' as u16, 'n' as u16, 'L' as u16, 'i' as u16, 'c' as u16, 0];
        #[cfg(feature = "atl80")]
        static AtlAxWinLicW: [u16; 14] = ['A' as u16, 't' as u16, 'l' as u16, 'A' as u16, 'x' as u16, 'W' as u16, 'i' as u16, 'n' as u16, 'L' as u16, 'i' as u16, 'c' as u16, '8' as u16, '0' as u16, 0];
        #[cfg(feature = "atl100")]
        static AtlAxWinLicW: [u16; 15] = ['A' as u16, 't' as u16, 'l' as u16, 'A' as u16, 'x' as u16, 'W' as u16, 'i' as u16, 'n' as u16, 'L' as u16, 'i' as u16, 'c' as u16, '1' as u16, '0' as u16, '0' as u16, 0];

        wcex.lpszClassName = AtlAxWinLicW.as_ptr();
        if RegisterClassExW(&mut wcex) == 0 {
            return (FALSE) as BOOL;
        }
    }

    (TRUE as i32)
}

unsafe extern "C" fn impl_from_IOleClientSite(iface: *mut IOleClientSite) -> *mut IOCS {
    return CONTAINING_RECORD!(iface, IOCS, IOleClientSite_iface);
}

unsafe extern "C" fn IOCS_Detach(This: *mut IOCS) -> HRESULT {
    if !(*This).hWnd.is_null() {
        SetWindowLongPtrW(
            (*This).hWnd,
            GWLP_WNDPROC,
            ::core::mem::transmute::<WNDPROC, ULONG_PTR>((*This).OrigWndProc) as LONG_PTR,
        );
        RemovePropW((*This).hWnd, RUSTCONV_WSTR_FD5177E0238E.as_ptr());
        (*This).hWnd = ::core::ptr::null_mut::<HWND__>();
    }
    if !(*This).control.is_null() {
        let control: *mut IOleObject = (*This).control;
        (*This).control = ::core::ptr::null_mut::<IOleObject>();
        IOleObject_Close(control, OLECLOSE_NOSAVE);
        IOleObject_SetClientSite(control, ::core::ptr::null_mut::<IOleClientSite>());
        IOleObject_Release(control);
    }
    return S_OK;
}

unsafe extern "system" fn OleClientSite_QueryInterface(iface: *mut IOleClientSite, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut IOCS = impl_from_IOleClientSite(iface);

    *ppv = core::ptr::null_mut();

    if IsEqualIID!(&raw const IID_IUnknown, riid) != 0 ||
        IsEqualIID!(&raw const IID_IOleClientSite, riid) != 0
    {
        *ppv = iface as *mut core::ffi::c_void;
    }
    else if IsEqualIID!(&raw const IID_IOleContainer, riid) != 0
    {
        *ppv = &raw mut (*This).IOleContainer_iface as *mut core::ffi::c_void;
    }
    else if IsEqualIID!(&raw const IID_IOleInPlaceSite, riid) != 0 ||
             IsEqualIID!(&raw const IID_IOleInPlaceSiteEx, riid) != 0 ||
             IsEqualIID!(&raw const IID_IOleInPlaceSiteWindowless, riid) != 0
    {
        *ppv = &raw mut (*This).IOleInPlaceSiteWindowless_iface as *mut core::ffi::c_void;
    }
    else if IsEqualIID!(&raw const IID_IOleInPlaceFrame, riid) != 0
    {
        *ppv = &raw mut (*This).IOleInPlaceFrame_iface as *mut core::ffi::c_void;
    }
    else if IsEqualIID!(&raw const IID_IOleControlSite, riid) != 0
    {
        *ppv = &raw mut (*This).IOleControlSite_iface as *mut core::ffi::c_void;
    }

    if !(*ppv).is_null()
    {
        IOleClientSite_AddRef(iface);
        return S_OK;
    }

    WARN!("unsupported interface %s\n", debugstr_guid(riid));
    return E_NOINTERFACE;
}

unsafe extern "system" fn OleClientSite_AddRef(iface: *mut IOleClientSite) -> ULONG {
    let mut This: *mut IOCS = impl_from_IOleClientSite(iface);
    let mut ref_0: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut ::core::ffi::c_long) as ULONG;
    return ref_0;
}

unsafe extern "system" fn OleClientSite_Release(iface: *mut IOleClientSite) -> ULONG {
    let This: *mut IOCS = impl_from_IOleClientSite(iface);
    let ref_0: ULONG = InterlockedDecrement(&raw mut (*This).ref_ as *mut core::ffi::c_long) as ULONG;

    if ref_0 == 0 {
        IOCS_Detach(This);
        free(This as *mut core::ffi::c_void);
    }

    return ref_0;
}

unsafe extern "system" fn OleClientSite_SaveObject(iface: *mut IOleClientSite) -> HRESULT {
    let mut This: *mut IOCS = impl_from_IOleClientSite(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn OleClientSite_GetMoniker(
    iface: *mut IOleClientSite,
    dwAssign: DWORD,
    dwWhichMoniker: DWORD,
    ppmk: *mut *mut IMoniker,
) -> HRESULT {
    let This: *mut IOCS = impl_from_IOleClientSite(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn OleClientSite_GetContainer(iface: *mut IOleClientSite, container: *mut *mut IOleContainer) -> HRESULT {
    let This: *mut IOCS = impl_from_IOleClientSite(iface);
    return IOleClientSite_QueryInterface(iface, core::ptr::addr_of!(IID_IOleContainer), container as *mut *mut core::ffi::c_void);
}

unsafe extern "system" fn OleClientSite_ShowObject(iface: *mut IOleClientSite) -> HRESULT {
    let This: *mut IOCS = impl_from_IOleClientSite(iface);
    return S_OK;
}

unsafe extern "system" fn OleClientSite_OnShowWindow(
    iface: *mut IOleClientSite,
    fShow: BOOL,
) -> HRESULT {
    let This: *mut IOCS = impl_from_IOleClientSite(iface);
    FIXME!(
        "(%p, %s) - stub\n",
        This,
        if fShow != 0 { "TRUE" } else { "FALSE" }
    );
    return E_NOTIMPL;
}

unsafe extern "system" fn OleClientSite_RequestNewObjectLayout(iface: *mut IOleClientSite) -> HRESULT {
    let This: *mut IOCS = impl_from_IOleClientSite(iface);
    E_NOTIMPL
}

unsafe extern "C" fn impl_from_IOleContainer(iface: *mut IOleContainer) -> *mut IOCS {
    return CONTAINING_RECORD!(iface, IOCS, IOleContainer_iface);
}

unsafe extern "system" fn OleContainer_QueryInterface(iface: *mut IOleContainer, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut IOCS = impl_from_IOleContainer(iface);
    return IOleClientSite_QueryInterface(core::ptr::addr_of_mut!((*This).IOleClientSite_iface), riid, ppv);
}

unsafe extern "system" fn OleContainer_AddRef(iface: *mut IOleContainer) -> ULONG {
    let This: *mut IOCS = impl_from_IOleContainer(iface);
    return IOleClientSite_AddRef(core::ptr::addr_of_mut!((*This).IOleClientSite_iface));
}

unsafe extern "system" fn OleContainer_Release(iface: *mut IOleContainer) -> ULONG {
    let This: *mut IOCS = impl_from_IOleContainer(iface);
    return IOleClientSite_Release(core::ptr::addr_of_mut!((*This).IOleClientSite_iface));
}
unsafe extern "system" fn OleContainer_ParseDisplayName(
    mut iface: *mut IOleContainer,
    mut pbc: *mut IBindCtx,
    mut pszDisplayName: LPOLESTR,
    mut pchEaten: *mut ULONG,
    mut ppmkOut: *mut *mut IMoniker,
) -> HRESULT {
    let mut This: *mut IOCS = impl_from_IOleContainer(iface);
    WINE_FIXME!("(%p,%p,%s,%p,%p) - stub\n", This, pbc, debugstr_w(pszDisplayName), pchEaten, ppmkOut);
    return E_NOTIMPL;
}
unsafe extern "system" fn OleContainer_EnumObjects(iface: *mut IOleContainer, grfFlags: DWORD, ppenum: *mut *mut IEnumUnknown) -> HRESULT {
    let mut This: *mut IOCS = impl_from_IOleContainer(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn OleContainer_LockContainer(iface: *mut IOleContainer, fLock: BOOL) -> HRESULT {
    let mut This: *mut IOCS = impl_from_IOleContainer(iface);
    WINE_FIXME!("(%p, %s) - stub\n", This, if fLock != 0 { b"TRUE\0" as *const u8 as *const i8 } else { b"FALSE\0" as *const u8 as *const i8 });
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_IOleInPlaceSiteWindowless(
    iface: *mut IOleInPlaceSiteWindowless,
) -> *mut IOCS {
    CONTAINING_RECORD!(iface, IOCS, IOleInPlaceSiteWindowless_iface)
}

unsafe extern "system" fn OleInPlaceSiteWindowless_QueryInterface(
    iface: *mut IOleInPlaceSiteWindowless,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut IOCS = impl_from_IOleInPlaceSiteWindowless(iface);
    return IOleClientSite_QueryInterface(core::ptr::addr_of_mut!((*This).IOleClientSite_iface), riid, ppv);
}

unsafe extern "system" fn OleInPlaceSiteWindowless_AddRef(iface: *mut IOleInPlaceSiteWindowless) -> ULONG {
    let This: *mut IOCS = impl_from_IOleInPlaceSiteWindowless(iface);
    return IOleClientSite_AddRef(core::ptr::addr_of_mut!((*This).IOleClientSite_iface));
}

unsafe extern "system" fn OleInPlaceSiteWindowless_Release(iface: *mut IOleInPlaceSiteWindowless) -> ULONG {
    let This: *mut IOCS = impl_from_IOleInPlaceSiteWindowless(iface);
    return IOleClientSite_Release(core::ptr::addr_of_mut!((*This).IOleClientSite_iface));
}

unsafe extern "system" fn OleInPlaceSiteWindowless_GetWindow(iface: *mut IOleInPlaceSiteWindowless, phwnd: *mut HWND) -> HRESULT {
    let mut This: *mut IOCS = impl_from_IOleInPlaceSiteWindowless(iface);
    *phwnd = (*This).hWnd;
    return S_OK;
}
unsafe extern "system" fn OleInPlaceSiteWindowless_ContextSensitiveHelp(iface: *mut IOleInPlaceSiteWindowless, fEnterMode: BOOL) -> HRESULT {
    let This: *mut IOCS = impl_from_IOleInPlaceSiteWindowless(iface);
    FIXME!("(%p,%d) - stub\n", This, fEnterMode);
    return E_NOTIMPL;
}

unsafe extern "system" fn OleInPlaceSiteWindowless_CanInPlaceActivate(iface: *mut IOleInPlaceSiteWindowless) -> HRESULT {
    let mut This: *mut IOCS = impl_from_IOleInPlaceSiteWindowless(iface);
    return S_OK;
}

unsafe extern "system" fn OleInPlaceSiteWindowless_OnInPlaceActivate(iface: *mut IOleInPlaceSiteWindowless) -> HRESULT {
    let This: *mut IOCS = impl_from_IOleInPlaceSiteWindowless(iface);

    (*This).fInPlace = (TRUE as i32);
    return S_OK;
}
unsafe extern "system" fn OleInPlaceSiteWindowless_OnUIActivate(
    iface: *mut IOleInPlaceSiteWindowless,
) -> HRESULT {
    let This: *mut IOCS = impl_from_IOleInPlaceSiteWindowless(iface);

    return S_OK;
}

unsafe extern "system" fn OleInPlaceSiteWindowless_GetWindowContext(
    iface: *mut IOleInPlaceSiteWindowless,
    frame: *mut *mut IOleInPlaceFrame,
    ppDoc: *mut *mut IOleInPlaceUIWindow,
    lprcPosRect: LPRECT,
    lprcClipRect: LPRECT,
    lpFrameInfo: LPOLEINPLACEFRAMEINFO,
) -> HRESULT {
    let This: *mut IOCS = impl_from_IOleInPlaceSiteWindowless(iface);

    if !lprcClipRect.is_null() {
        *lprcClipRect = (*This).size;
    }
    if !lprcPosRect.is_null() {
        *lprcPosRect = (*This).size;
    }

    if !frame.is_null() {
        *frame = core::ptr::addr_of_mut!((*This).IOleInPlaceFrame_iface);
        IOleInPlaceFrame_AddRef(*frame);
    }

    if !ppDoc.is_null() {
        *ppDoc = core::ptr::null_mut();
    }

    if !lpFrameInfo.is_null() {
        (*lpFrameInfo).fMDIApp = (FALSE as i32);
        (*lpFrameInfo).hwndFrame = (*This).hWnd;
        (*lpFrameInfo).haccel = core::ptr::null_mut();
        (*lpFrameInfo).cAccelEntries = 0;
    }

    S_OK
}

unsafe extern "system" fn OleInPlaceSiteWindowless_Scroll(iface: *mut IOleInPlaceSiteWindowless, scrollExtent: SIZE) -> HRESULT {
    let This: *mut IOCS = impl_from_IOleInPlaceSiteWindowless(iface);
    E_NOTIMPL
}

unsafe extern "system" fn OleInPlaceSiteWindowless_OnUIDeactivate(
    iface: *mut IOleInPlaceSiteWindowless,
    fUndoable: BOOL,
) -> HRESULT {
    let This: *mut IOCS = impl_from_IOleInPlaceSiteWindowless(iface);
    FIXME!("(%p,%d) - stub\n", This, fUndoable);
    return E_NOTIMPL;
}

unsafe extern "system" fn OleInPlaceSiteWindowless_OnInPlaceDeactivate(iface: *mut IOleInPlaceSiteWindowless) -> HRESULT {
    let This: *mut IOCS = impl_from_IOleInPlaceSiteWindowless(iface);

    (*This).fWindowless = FALSE as i32;
    (*This).fInPlace = (*This).fWindowless;
    return S_OK;
}
unsafe extern "system" fn OleInPlaceSiteWindowless_DiscardUndoState(iface: *mut IOleInPlaceSiteWindowless) -> HRESULT {
    let mut This: *mut IOCS = impl_from_IOleInPlaceSiteWindowless(iface);
    E_NOTIMPL
}
unsafe extern "system" fn OleInPlaceSiteWindowless_DeactivateAndUndo(iface: *mut IOleInPlaceSiteWindowless) -> HRESULT {
    let This: *mut IOCS = impl_from_IOleInPlaceSiteWindowless(iface);
    E_NOTIMPL
}

unsafe extern "system" fn OleInPlaceSiteWindowless_OnPosRectChange(
    iface: *mut IOleInPlaceSiteWindowless,
    lprcPosRect: LPCRECT,
) -> HRESULT {
    let This: *mut IOCS = impl_from_IOleInPlaceSiteWindowless(iface);
    let _ = lprcPosRect;
    E_NOTIMPL
}

unsafe extern "system" fn OleInPlaceSiteWindowless_OnInPlaceActivateEx(iface: *mut IOleInPlaceSiteWindowless, pfNoRedraw: *mut BOOL, dwFlags: DWORD) -> HRESULT {
    let mut This: *mut IOCS = impl_from_IOleInPlaceSiteWindowless(iface);

    (*This).fActive = (TRUE as i32);
    (*This).fInPlace = (*This).fActive;
    if dwFlags & ACTIVATE_WINDOWLESS != 0 {
        (*This).fWindowless = (TRUE as i32);
    }
    return S_OK;
}
unsafe extern "system" fn OleInPlaceSiteWindowless_OnInPlaceDeactivateEx(iface: *mut IOleInPlaceSiteWindowless, fNoRedraw: BOOL) -> HRESULT {
    let This: *mut IOCS = impl_from_IOleInPlaceSiteWindowless(iface);

    (*This).fActive = (FALSE as i32);
    (*This).fInPlace = (FALSE as i32);
    (*This).fWindowless = (FALSE as i32);
    return S_OK;
}
unsafe extern "system" fn OleInPlaceSiteWindowless_RequestUIActivate(
    iface: *mut IOleInPlaceSiteWindowless,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}
unsafe extern "system" fn OleInPlaceSiteWindowless_CanWindowlessActivate(
    iface: *mut IOleInPlaceSiteWindowless,
) -> HRESULT {
    // FIXME("\n");
    S_OK
}
unsafe extern "system" fn OleInPlaceSiteWindowless_GetCapture(
    iface: *mut IOleInPlaceSiteWindowless,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}
unsafe extern "system" fn OleInPlaceSiteWindowless_SetCapture(
    iface: *mut IOleInPlaceSiteWindowless,
    fCapture: BOOL,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}
unsafe extern "system" fn OleInPlaceSiteWindowless_GetFocus(
    iface: *mut IOleInPlaceSiteWindowless,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}
unsafe extern "system" fn OleInPlaceSiteWindowless_SetFocus(
    iface: *mut IOleInPlaceSiteWindowless,
    fFocus: BOOL,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}
unsafe extern "system" fn OleInPlaceSiteWindowless_GetDC(
    iface: *mut IOleInPlaceSiteWindowless,
    pRect: LPCRECT,
    grfFlags: DWORD,
    phDC: *mut HDC,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}
unsafe extern "system" fn OleInPlaceSiteWindowless_ReleaseDC(
    iface: *mut IOleInPlaceSiteWindowless,
    hDC: HDC,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}
unsafe extern "system" fn OleInPlaceSiteWindowless_InvalidateRect(
    iface: *mut IOleInPlaceSiteWindowless,
    pRect: LPCRECT,
    fErase: BOOL,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}
unsafe extern "system" fn OleInPlaceSiteWindowless_InvalidateRgn(
    iface: *mut IOleInPlaceSiteWindowless,
    hRGN: HRGN,
    fErase: BOOL,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}
unsafe extern "system" fn OleInPlaceSiteWindowless_ScrollRect(
    iface: *mut IOleInPlaceSiteWindowless,
    dx: INT,
    dy: INT,
    pRectScroll: LPCRECT,
    pRectClip: LPCRECT,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}
unsafe extern "system" fn OleInPlaceSiteWindowless_AdjustRect(
    iface: *mut IOleInPlaceSiteWindowless,
    prc: LPRECT,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}
unsafe extern "system" fn OleInPlaceSiteWindowless_OnDefWindowMessage(
    iface: *mut IOleInPlaceSiteWindowless,
    msg: UINT,
    wParam: WPARAM,
    lParam: LPARAM,
    plResult: *mut LRESULT,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}

unsafe extern "C" fn impl_from_IOleInPlaceFrame(iface: *mut IOleInPlaceFrame) -> *mut IOCS {
    return CONTAINING_RECORD!(iface, IOCS, IOleInPlaceFrame_iface);
}

unsafe extern "system" fn OleInPlaceFrame_QueryInterface(iface: *mut IOleInPlaceFrame, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut IOCS = impl_from_IOleInPlaceFrame(iface);
    return IOleClientSite_QueryInterface(&raw mut (*This).IOleClientSite_iface, riid, ppv);
}
unsafe extern "system" fn OleInPlaceFrame_AddRef(iface: *mut IOleInPlaceFrame) -> ULONG {
    let This: *mut IOCS = impl_from_IOleInPlaceFrame(iface);
    return IOleClientSite_AddRef(&raw mut (*This).IOleClientSite_iface);
}

unsafe extern "system" fn OleInPlaceFrame_Release(iface: *mut IOleInPlaceFrame) -> ULONG {
    let This: *mut IOCS = impl_from_IOleInPlaceFrame(iface);
    return IOleClientSite_Release(&raw mut (*This).IOleClientSite_iface);
}

unsafe extern "system" fn OleInPlaceFrame_GetWindow(iface: *mut IOleInPlaceFrame, phWnd: *mut HWND) -> HRESULT {
    let This: *mut IOCS = impl_from_IOleInPlaceFrame(iface);
    *phWnd = (*This).hWnd;
    return S_OK;
}

unsafe extern "system" fn OleInPlaceFrame_ContextSensitiveHelp(iface: *mut IOleInPlaceFrame, fEnterMode: BOOL) -> HRESULT {
    let This: *mut IOCS = impl_from_IOleInPlaceFrame(iface);
    ERR!("(%p,%d) - stub\n", This, fEnterMode);
    return E_NOTIMPL;
}
unsafe extern "system" fn OleInPlaceFrame_GetBorder(
    iface: *mut IOleInPlaceFrame,
    lprectBorder: LPRECT,
) -> HRESULT {
    let This: *mut IOCS = impl_from_IOleInPlaceFrame(iface);
    let _ = lprectBorder;
    E_NOTIMPL
}
unsafe extern "system" fn OleInPlaceFrame_RequestBorderSpace(
    iface: *mut IOleInPlaceFrame,
    pborderwidths: LPCBORDERWIDTHS,
) -> HRESULT {
    let This: *mut IOCS = impl_from_IOleInPlaceFrame(iface);
    FIXME!("(%p,%p) - stub\n", This, pborderwidths);
    return E_NOTIMPL;
}
unsafe extern "system" fn OleInPlaceFrame_SetBorderSpace(iface: *mut IOleInPlaceFrame, pborderwidths: LPCBORDERWIDTHS) -> HRESULT {
    let This: *mut IOCS = impl_from_IOleInPlaceFrame(iface);

    E_NOTIMPL
}

unsafe extern "system" fn OleInPlaceFrame_SetActiveObject(iface: *mut IOleInPlaceFrame, pActiveObject: *mut IOleInPlaceActiveObject, pszObjName: LPCOLESTR) -> HRESULT {
    let This: *mut IOCS = impl_from_IOleInPlaceFrame(iface);
    S_OK
}

unsafe extern "system" fn OleInPlaceFrame_InsertMenus(iface: *mut IOleInPlaceFrame, hmenuShared: HMENU, lpMenuWidths: LPOLEMENUGROUPWIDTHS) -> HRESULT {
    let mut This: *mut IOCS = impl_from_IOleInPlaceFrame(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn OleInPlaceFrame_SetMenu(iface: *mut IOleInPlaceFrame, hmenuShared: HMENU, holemenu: HOLEMENU, hwndActiveObject: HWND) -> HRESULT {
    let mut This: *mut IOCS = impl_from_IOleInPlaceFrame(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn OleInPlaceFrame_RemoveMenus(
    iface: *mut IOleInPlaceFrame,
    hmenuShared: HMENU,
) -> HRESULT {
    let This: *mut IOCS = impl_from_IOleInPlaceFrame(iface);

    FIXME!("(%p, %p) - stub\n", This, hmenuShared);
    return E_NOTIMPL;
}
unsafe extern "system" fn OleInPlaceFrame_SetStatusText(iface: *mut IOleInPlaceFrame, pszStatusText: LPCOLESTR) -> HRESULT {
    let mut This: *mut IOCS = impl_from_IOleInPlaceFrame(iface);
    E_NOTIMPL
}

unsafe extern "system" fn OleInPlaceFrame_EnableModeless(iface: *mut IOleInPlaceFrame, fEnable: BOOL) -> HRESULT {
    let This: *mut IOCS = impl_from_IOleInPlaceFrame(iface);
    E_NOTIMPL
}

unsafe extern "system" fn OleInPlaceFrame_TranslateAccelerator(iface: *mut IOleInPlaceFrame, lpmsg: LPMSG, wID: WORD) -> HRESULT {
    let This: *mut IOCS = impl_from_IOleInPlaceFrame(iface);
    FIXME!("(%p, %p, %x) - stub\n", This, lpmsg, wID as i32);
    E_NOTIMPL
}

unsafe extern "C" fn impl_from_IOleControlSite(iface: *mut IOleControlSite) -> *mut IOCS {
    CONTAINING_RECORD!(iface, IOCS, IOleControlSite_iface)
}

unsafe extern "system" fn OleControlSite_QueryInterface(iface: *mut IOleControlSite, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut IOCS = impl_from_IOleControlSite(iface);
    return IOleClientSite_QueryInterface(core::ptr::addr_of_mut!((*This).IOleClientSite_iface), riid, ppv);
}

unsafe extern "system" fn OleControlSite_AddRef(iface: *mut IOleControlSite) -> ULONG {
    let This: *mut IOCS = impl_from_IOleControlSite(iface);
    return IOleClientSite_AddRef(&raw mut (*This).IOleClientSite_iface);
}

unsafe extern "system" fn OleControlSite_Release(iface: *mut IOleControlSite) -> ULONG {
    let This: *mut IOCS = impl_from_IOleControlSite(iface);
    return IOleClientSite_Release(core::ptr::addr_of_mut!((*This).IOleClientSite_iface));
}
unsafe extern "system" fn OleControlSite_OnControlInfoChanged(
    This: *mut IOleControlSite,
) -> HRESULT {
    // FIXME( "\n" );
    E_NOTIMPL
}
unsafe extern "system" fn OleControlSite_LockInPlaceActive(
    This: *mut IOleControlSite,
    fLock: BOOL,
) -> HRESULT {
    // FIXME( "\n" );
    E_NOTIMPL
}
unsafe extern "system" fn OleControlSite_GetExtendedControl(
    This: *mut IOleControlSite,
    ppDisp: *mut *mut IDispatch,
) -> HRESULT {
    // FIXME( "\n" );
    E_NOTIMPL
}
unsafe extern "system" fn OleControlSite_TransformCoords(
    This: *mut IOleControlSite,
    pPtlHimetric: *mut POINTL,
    pPtfContainer: *mut POINTF,
    dwFlags: DWORD,
) -> HRESULT {
    // FIXME( "\n" );
    E_NOTIMPL
}
unsafe extern "system" fn OleControlSite_TranslateAccelerator(
    This: *mut IOleControlSite,
    pMsg: *mut MSG,
    grfModifiers: DWORD,
) -> HRESULT {
    // FIXME( "\n" );
    E_NOTIMPL
}
unsafe extern "system" fn OleControlSite_OnFocus(
    This: *mut IOleControlSite,
    fGotFocus: BOOL,
) -> HRESULT {
    // FIXME( "\n" );
    E_NOTIMPL
}
unsafe extern "system" fn OleControlSite_ShowPropertyFrame(
    This: *mut IOleControlSite,
) -> HRESULT {
    // FIXME( "\n" );
    E_NOTIMPL
}

unsafe extern "C" fn IOCS_OnSize(This: *mut IOCS, rect: LPCRECT) {
    let mut inPix: SIZEL = core::mem::zeroed();
    let mut inHi: SIZEL = core::mem::zeroed();

    (*This).size = *rect;

    if (*This).control.is_null() {
        return;
    }

    inPix.cx = (*rect).right - (*rect).left;
    inPix.cy = (*rect).bottom - (*rect).top;
    AtlPixelToHiMetric(&raw mut inPix, &raw mut inHi);
    IOleObject_SetExtent((*This).control, DVASPECT_CONTENT, &raw mut inHi);

    if (*This).fInPlace != 0 {
        let mut wl: *mut IOleInPlaceObject = core::ptr::null_mut();

        if IOleObject_QueryInterface(
            (*This).control,
            &raw const IID_IOleInPlaceObject,
            &raw mut wl as *mut *mut core::ffi::c_void,
        ) >= 0 as HRESULT
        {
            IOleInPlaceObject_SetObjectRects(wl, rect, rect);
            IOleInPlaceObject_Release(wl);
        }
    }
}

unsafe extern "C" fn IOCS_OnShow(This: *mut IOCS, fShow: BOOL) {
    if (*This).control.is_null() || (*This).fActive != 0 || fShow == 0 {
        return;
    }
    (*This).fActive = (TRUE as i32);
}

unsafe extern "C" fn IOCS_OnDraw(This: *mut IOCS) {
    let mut view: *mut IViewObject = core::ptr::null_mut::<IViewObject>();
    if (*This).control.is_null() || (*This).fWindowless == 0 {
        return;
    }
    if IOleObject_QueryInterface(
        (*This).control,
        &raw const IID_IViewObject,
        &raw mut view as *mut *mut core::ffi::c_void,
    ) >= 0 as HRESULT
    {
        let dc: HDC = GetDC((*This).hWnd);
        let mut rect: RECTL = RECTL {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        rect.left = (*This).size.left;
        rect.top = (*This).size.top;
        rect.bottom = (*This).size.bottom;
        rect.right = (*This).size.right;
        IViewObject_Draw(
            view,
            DVASPECT_CONTENT as DWORD,
            !0 as LONG,
            core::ptr::null_mut(),
            core::ptr::null_mut::<DVTARGETDEVICE>(),
            0 as *mut HDC__,
            dc,
            &raw mut rect as LPCRECTL,
            &raw mut rect as LPCRECTL,
            None,
            0 as ULONG_PTR,
        );
        IViewObject_Release(view);
        ReleaseDC((*This).hWnd, dc);
    }
}

unsafe extern "C" fn IOCS_OnWndProc(
    This: *mut IOCS,
    hWnd: HWND,
    uMsg: UINT,
    wParam: WPARAM,
    lParam: LPARAM,
) -> LRESULT {
    let OrigWndProc: WNDPROC = (*This).OrigWndProc;

    match uMsg {
        WM_DESTROY => {
            IOCS_Detach(This);
        }
        WM_SIZE => {
            let mut r: RECT = core::mem::zeroed();
            SetRect(
                &mut r,
                0,
                0,
                LOWORD!(lParam as u32) as i32,
                HIWORD!(lParam as u32) as i32,
            );
            IOCS_OnSize(This, &mut r);
        }
        WM_SHOWWINDOW => {
            IOCS_OnShow(This, wParam as BOOL);
        }
        WM_PAINT => {
            IOCS_OnDraw(This);
        }
        _ => {}
    }

    CallWindowProcW(OrigWndProc, hWnd, uMsg, wParam, lParam)
}

unsafe extern "system" fn AtlHost_wndproc(
    hWnd: HWND,
    wMsg: UINT,
    wParam: WPARAM,
    lParam: LPARAM,
) -> LRESULT {
    let This: *mut IOCS = GetPropW(hWnd, RUSTCONV_WSTR_FD5177E0238E.as_ptr()) as *mut IOCS;
    return IOCS_OnWndProc(This, hWnd, wMsg, wParam, lParam);
}

unsafe extern "C" fn IOCS_Attach(This: *mut IOCS, hWnd: HWND, pUnkControl: *mut IUnknown) -> HRESULT {
    (*This).hWnd = hWnd;
    (*(*pUnkControl).lpVtbl).QueryInterface.unwrap_unchecked()(
        pUnkControl,
        &raw const IID_IOleObject,
        &raw mut (*This).control as *mut *mut ::core::ffi::c_void,
    );
    IOleObject_SetClientSite((*This).control, &raw mut (*This).IOleClientSite_iface);
    SetPropW(hWnd, RUSTCONV_WSTR_FD5177E0238E.as_ptr(), This as HANDLE);
    (*This).OrigWndProc = ::core::mem::transmute::<isize, WNDPROC>(
        SetWindowLongPtrW(
            hWnd,
            GWLP_WNDPROC,
            ::core::mem::transmute::<
                Option<unsafe extern "system" fn(HWND, UINT, WPARAM, LPARAM) -> LRESULT>,
                ULONG_PTR,
            >(Some(
                AtlHost_wndproc,
            )) as LONG_PTR,
        ) as isize,
    );

    S_OK
}

unsafe extern "C" fn IOCS_Init(This: *mut IOCS) -> HRESULT {
    let mut rect: RECT = RECT { left: 0, top: 0, right: 0, bottom: 0 };

    IOleObject_SetHostNames((*This).control, RUSTCONV_WSTR_93B50B47AE4A.as_ptr(), RUSTCONV_WSTR_93B50B47AE4A.as_ptr());

    GetClientRect((*This).hWnd, &raw mut rect);
    IOCS_OnSize(This, &raw mut rect as LPCRECT);
    IOleObject_DoVerb(
        (*This).control,
        OLEIVERB_INPLACEACTIVATE,
        core::ptr::null_mut(),
        &raw mut (*This).IOleClientSite_iface,
        0,
        (*This).hWnd,
        &raw mut rect as LPCRECT,
    );

    return S_OK;
}

unsafe extern "C" fn IOCS_Create(
    hWnd: HWND,
    pUnkControl: *mut IUnknown,
    container: *mut *mut IUnknown,
) -> HRESULT {
    let mut hr: HRESULT;
    let mut This: *mut IOCS;

    if container.is_null() {
        return S_OK;
    }

    *container = core::ptr::null_mut();
    This = malloc(core::mem::size_of::<IOCS>()) as *mut IOCS;

    if This.is_null() {
        return E_OUTOFMEMORY;
    }

    (*This).IOleClientSite_iface.lpVtbl = &raw const OleClientSite_vtbl;
    (*This).IOleContainer_iface.lpVtbl = &raw const OleContainer_vtbl;
    (*This).IOleInPlaceSiteWindowless_iface.lpVtbl = &raw const OleInPlaceSiteWindowless_vtbl;
    (*This).IOleInPlaceFrame_iface.lpVtbl = &raw const OleInPlaceFrame_vtbl;
    (*This).IOleControlSite_iface.lpVtbl = &raw const OleControlSite_vtbl;
    (*This).ref_ = 1;

    (*This).OrigWndProc = None;
    (*This).hWnd = core::ptr::null_mut();
    (*This).fWindowless = {
        (*This).fActive = {
            (*This).fInPlace = (FALSE as i32);
            (*This).fInPlace
        };
        (*This).fActive
    };

    hr = IOCS_Attach(This, hWnd, pUnkControl);
    if hr >= 0 {
        hr = IOCS_Init(This);
    }
    if hr >= 0 {
        *container = &raw mut (*This).IOleClientSite_iface as *mut IUnknown;
    } else {
        IOCS_Detach(This);
        free((This).cast());
    }

    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn AtlAxCreateControl(
    lpszName: LPCOLESTR,
    hWnd: HWND,
    pStream: *mut IStream,
    ppUnkContainer: *mut *mut IUnknown,
) -> HRESULT {
    return AtlAxCreateControlEx(
        lpszName as *const WCHAR,
        hWnd,
        pStream,
        ppUnkContainer,
        core::ptr::null_mut::<*mut IUnknown>(),
        core::ptr::null::<IID>(),
        core::ptr::null_mut::<IUnknown>(),
    );
}

unsafe extern "C" fn get_content_type(name: LPCOLESTR, control_id: *mut CLSID) -> content {
    let mut new_urlW: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut size: DWORD = MAX_PATH;

    if name.is_null() || *name.offset(0 as isize) == 0 {
        WARN!("name %s\n", wine_dbgstr_w(name));
        return IsEmpty;
    }

    if CLSIDFromString(name, control_id as LPCLSID) == S_OK
        || CLSIDFromProgID(name, control_id as LPCLSID) == S_OK
    {
        return IsGUID;
    }

    if PathIsURLW(name as LPCWSTR) != 0
        || UrlApplySchemeW(
            name as LPCWSTR,
            &raw mut new_urlW as LPWSTR,
            &raw mut size,
            (URL_APPLY_GUESSSCHEME | URL_APPLY_GUESSFILE) as DWORD,
        ) == S_OK
    {
        *control_id = CLSID_WebBrowser as CLSID;
        return IsURL;
    }

    if wcsnicmp(
        name as *const wchar_t,
        RUSTCONV_WSTR_F4AAD34A8946.as_ptr() as *const wchar_t,
        7 as size_t,
    ) == 0
    {
        *control_id = CLSID_WebBrowser as CLSID;
        return IsHTML;
    }

    return IsUnknown;
}

#[no_mangle]
pub unsafe extern "system" fn AtlAxCreateControlLicEx(
    lpszName: LPCOLESTR,
    hWnd: HWND,
    pStream: *mut IStream,
    ppUnkContainer: *mut *mut IUnknown,
    ppUnkControl: *mut *mut IUnknown,
    iidSink: REFIID,
    punkSink: *mut IUnknown,
    lic: BSTR,
) -> HRESULT {
    let mut controlId: CLSID = core::mem::zeroed();
    let mut hRes: HRESULT;
    let mut pControl: *mut IOleObject = core::ptr::null_mut();
    let mut pUnkControl: *mut IUnknown = core::ptr::null_mut();
    let mut pPSInit: *mut IPersistStreamInit = core::ptr::null_mut();
    let mut pContainer: *mut IUnknown = core::ptr::null_mut();
    let mut content: content;

    if !lic.is_null() {
        FIXME!("semi stub\n");
    }

    if !ppUnkContainer.is_null() {
        *ppUnkContainer = core::ptr::null_mut();
    }
    if !ppUnkControl.is_null() {
        *ppUnkControl = core::ptr::null_mut();
    }

    content = get_content_type(lpszName, &mut controlId);

    if content == IsEmpty {
        return S_OK;
    }

    if content == IsUnknown {
        return CO_E_CLASSSTRING;
    }

    hRes = CoCreateInstance(
        &mut controlId,
        core::ptr::null_mut(),
        CLSCTX_ALL,
        &IID_IOleObject,
        &mut pControl as *mut *mut IOleObject as *mut *mut core::ffi::c_void,
    );
    if hRes < 0 {
        WARN!(
            "cannot create ActiveX control %s instance - error 0x%08lx\n",
            debugstr_guid(&mut controlId),
            hRes
        );
        return hRes;
    }

    hRes = IOleObject_QueryInterface(
        pControl,
        &IID_IPersistStreamInit,
        &mut pPSInit as *mut *mut IPersistStreamInit as *mut *mut core::ffi::c_void,
    );
    if hRes >= 0 {
        if pStream.is_null() {
            IPersistStreamInit_InitNew(pPSInit);
        } else {
            IPersistStreamInit_Load(pPSInit, pStream);
        }
        IPersistStreamInit_Release(pPSInit);
    } else {
        WARN!("cannot get IID_IPersistStreamInit out of control\n");
    }

    IOleObject_QueryInterface(
        pControl,
        &IID_IUnknown,
        &mut pUnkControl as *mut *mut IUnknown as *mut *mut core::ffi::c_void,
    );
    IOleObject_Release(pControl);

    hRes = AtlAxAttachControl(pUnkControl, hWnd, &mut pContainer);
    if hRes < 0 {
        WARN!("cannot attach control to window\n");
    }

    if content == IsURL {
        let mut browser: *mut IWebBrowser2 = core::ptr::null_mut();

        hRes = IOleObject_QueryInterface(
            pControl,
            &IID_IWebBrowser2,
            &mut browser as *mut *mut IWebBrowser2 as *mut *mut core::ffi::c_void,
        );
        if browser.is_null() {
            WARN!("Cannot query IWebBrowser2 interface: %08lx\n", hRes);
        } else {
            let mut url: VARIANT = core::mem::zeroed();

            IWebBrowser2_put_Visible(browser, VARIANT_TRUE);

            V_VT!(&mut url) = (VT_BSTR as u16);
            V_BSTR!(&mut url) = SysAllocString(lpszName);

            hRes = IWebBrowser2_Navigate2(
                browser,
                &mut url,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
            );
            if hRes < 0 {
                WARN!("IWebBrowser2::Navigate2 failed: %08lx\n", hRes);
            }
            SysFreeString(V_BSTR!(&mut url));

            IWebBrowser2_Release(browser);
        }
    }

    if !ppUnkContainer.is_null() {
        *ppUnkContainer = pContainer;
        if !pContainer.is_null() {
            IUnknown_AddRef(pContainer);
        }
    }
    if !ppUnkControl.is_null() {
        *ppUnkControl = pUnkControl;
        if !pUnkControl.is_null() {
            IUnknown_AddRef(pUnkControl);
        }
    }

    if !pUnkControl.is_null() {
        IUnknown_Release(pUnkControl);
    }
    if !pContainer.is_null() {
        IUnknown_Release(pContainer);
    }

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn AtlAxAttachControl(
    control: *mut IUnknown,
    hWnd: HWND,
    container: *mut *mut IUnknown,
) -> HRESULT {
    let mut hr: HRESULT;

    if control.is_null() {
        return E_INVALIDARG;
    }

    hr = IOCS_Create(hWnd, control, container);
    return if !hWnd.is_null() { hr } else { S_FALSE };
}

unsafe extern "C" fn advance_array(
    pptr: *mut *mut WORD,
    palloc: *mut DWORD,
    pfilled: *mut DWORD,
    data: *const WORD,
    size: DWORD,
) -> BOOL {
    if (*pfilled + size) > *palloc {
        *palloc = ((*pfilled + size) + 0xFF) & !0xFF;
        *pptr = realloc(
            *pptr as *mut core::ffi::c_void,
            *palloc as usize * core::mem::size_of::<WORD>(),
        ) as *mut WORD;
        if (*pptr).is_null() {
            return (FALSE) as BOOL;
        }
    }
    RtlMoveMemory!(
        (*pptr).add(*pfilled as usize) as *mut core::ffi::c_void,
        data as *const core::ffi::c_void,
        size as usize * core::mem::size_of::<WORD>(),
    );
    *pfilled += size;
    (TRUE as i32)
}

unsafe extern "C" fn AX_ConvertDialogTemplate(src_tmpl: LPCDLGTEMPLATEW) -> LPDLGTEMPLATEW {
    let mut tmp: *const WORD;
    let mut src: *const WORD = src_tmpl as *const WORD;
    let mut output: *mut WORD;
    let mut allocated: DWORD;
    let mut filled: DWORD; /* in WORDs */
    let mut ext: BOOL;
    let mut signature: WORD;
    let mut dlgver: WORD;
    let mut rescount: WORD;
    let mut style: DWORD;

    filled = 0;
    allocated = 256;
    output = malloc((allocated as usize).wrapping_mul(core::mem::size_of::<WORD>())) as *mut WORD;
    if output.is_null() {
        return core::ptr::null_mut();
    }

    /* header */
    tmp = src;
    signature = *src;
    dlgver = *src.offset(1 as isize);
    if signature == 1 && dlgver == 0xFFFF {
        ext = (TRUE) as BOOL;
        src = src.offset(6 as isize);
        style = *(src as *const DWORD);
        src = src.offset(2 as isize);
        let fresh_rescount = src;
        src = src.offset(1);
        rescount = *fresh_rescount;
        src = src.offset(4 as isize);
        if *src == 0xFFFF {
            /* menu */
            src = src.offset(2 as isize);
        } else {
            src = src.offset((lstrlenW(src) + 1) as isize);
        }
        if *src == 0xFFFF {
            /* class */
            src = src.offset(2 as isize);
        } else {
            src = src.offset((lstrlenW(src) + 1) as isize);
        }
        src = src.offset((lstrlenW(src) + 1) as isize); /* title */
        if style & (DS_SETFONT | DS_SHELLFONT) != 0 {
            src = src.offset(3 as isize);
            src = src.offset((lstrlenW(src) + 1) as isize);
        }
    } else {
        ext = (FALSE) as BOOL;
        style = *(src as *const DWORD);
        src = src.offset(4 as isize);
        let fresh_rescount = src;
        src = src.offset(1);
        rescount = *fresh_rescount;
        src = src.offset(4 as isize);
        if *src == 0xFFFF {
            /* menu */
            src = src.offset(2 as isize);
        } else {
            src = src.offset((lstrlenW(src) + 1) as isize);
        }
        if *src == 0xFFFF {
            /* class */
            src = src.offset(2 as isize);
        } else {
            src = src.offset((lstrlenW(src) + 1) as isize);
        }
        src = src.offset((lstrlenW(src) + 1) as isize); /* title */
        if style & DS_SETFONT != 0 {
            src = src.offset(1);
            src = src.offset((lstrlenW(src) + 1) as isize);
        }
    }
    if advance_array(&mut output, &mut allocated, &mut filled, tmp, src.offset_from(tmp) as DWORD) == 0 {
        return core::ptr::null_mut();
    }

    while rescount != 0 {
        rescount = rescount.wrapping_sub(1);
        src = ((src as ULONG_PTR).wrapping_add(3) & !3) as *const WORD as *const WORD;
        filled = (filled + 1) & !1; /* depends on DWORD-aligned allocation unit */

        tmp = src;
        if ext != 0 {
            src = src.offset(12 as isize);
        } else {
            src = src.offset(9 as isize);
        }
        if advance_array(&mut output, &mut allocated, &mut filled, tmp, src.offset_from(tmp) as DWORD) == 0 {
            return core::ptr::null_mut();
        }

        tmp = src;
        if *src == 0xFFFF {
            /* class */
            src = src.offset(2 as isize);
        } else {
            src = src.offset((lstrlenW(src) + 1) as isize);
        }
        src = src.offset((lstrlenW(src) + 1) as isize); /* title */
        if *tmp == '{' as u16 {
            /* all this mess created because of this line */
            if advance_array(
                &mut output,
                &mut allocated,
                &mut filled,
                RUSTCONV_WSTR_2FC7889C1703.as_ptr(),
                ARRAY_SIZE!(RUSTCONV_WSTR_2FC7889C1703) as DWORD,
            ) == 0
            {
                return core::ptr::null_mut();
            }
            if advance_array(
                &mut output,
                &mut allocated,
                &mut filled,
                tmp,
                (lstrlenW(tmp) + 1) as DWORD,
            ) == 0
            {
                return core::ptr::null_mut();
            }
        } else if advance_array(&mut output, &mut allocated, &mut filled, tmp, src.offset_from(tmp) as DWORD) == 0 {
            return core::ptr::null_mut();
        }

        if *src != 0 {
            let size: WORD = ((*src as usize)
                .wrapping_add(core::mem::size_of::<WORD>())
                .wrapping_sub(1)
                / core::mem::size_of::<WORD>()) as WORD; /* quite ugly :( Maybe use BYTE* instead of WORD* everywhere ? */
            if advance_array(&mut output, &mut allocated, &mut filled, src, size as DWORD) == 0 {
                return core::ptr::null_mut();
            }
            src = src.offset(size as isize);
        } else {
            let mut w: WORD = 0;
            if advance_array(&mut output, &mut allocated, &mut filled, &mut w as *mut WORD, 1) == 0 {
                return core::ptr::null_mut();
            }
            src = src.offset(1);
        }
    }
    output as LPDLGTEMPLATEW
}

#[no_mangle]
pub unsafe extern "system" fn AtlAxCreateDialogA(
    hInst: HINSTANCE,
    name: LPCSTR,
    owner: HWND,
    dlgProc: DLGPROC,
    param: LPARAM,
) -> HWND {
    let mut res: HWND = core::ptr::null_mut();
    let mut length: i32;
    let mut nameW: *mut WCHAR;

    if (name as usize) >> 16 == 0 {
        return AtlAxCreateDialogW(hInst, name as LPCWSTR, owner, dlgProc, param);
    }

    length = MultiByteToWideChar(
        CP_ACP,
        0,
        name,
        -1,
        core::ptr::null_mut(),
        0,
    );
    nameW = malloc((length as usize) * core::mem::size_of::<WCHAR>()) as *mut WCHAR;
    if !nameW.is_null() {
        MultiByteToWideChar(
            CP_ACP,
            0,
            name,
            -1,
            nameW,
            length,
        );
        res = AtlAxCreateDialogW(hInst, nameW, owner, dlgProc, param);
        free(nameW as *mut core::ffi::c_void);
    }
    return res;
}

#[no_mangle]
pub unsafe extern "system" fn AtlAxCreateDialogW(
    hInst: HINSTANCE,
    name: LPCWSTR,
    owner: HWND,
    dlgProc: DLGPROC,
    param: LPARAM,
) -> HWND {
    let mut hrsrc: HRSRC;
    let mut hgl: HGLOBAL;
    let mut ptr: LPCDLGTEMPLATEW;
    let mut newptr: LPDLGTEMPLATEW;
    let mut res: HWND;

    hrsrc = FindResourceW(hInst, name, RT_DIALOG as LPWSTR);
    if hrsrc.is_null() {
        return core::ptr::null_mut();
    }
    hgl = LoadResource(hInst, hrsrc);
    if hgl.is_null() {
        return core::ptr::null_mut();
    }
    ptr = LockResource(hgl) as LPCDLGTEMPLATEW;
    if ptr.is_null() {
        FreeResource(hgl);
        return core::ptr::null_mut();
    }
    newptr = AX_ConvertDialogTemplate(ptr);
    if !newptr.is_null() {
        res = CreateDialogIndirectParamW(hInst, newptr as LPCDLGTEMPLATE, owner, dlgProc, param);
        free(newptr as *mut core::ffi::c_void);
    } else {
        res = core::ptr::null_mut();
    }
    FreeResource(hrsrc as HGLOBAL);
    res
}

#[no_mangle]
pub unsafe extern "system" fn AtlAxGetHost(hWnd: HWND, host: *mut *mut IUnknown) -> HRESULT {
    let mut This: *mut IOCS;

    *host = core::ptr::null_mut();

    This = GetPropW(hWnd, RUSTCONV_WSTR_FD5177E0238E.as_ptr()) as *mut IOCS;
    if This.is_null() {
        WARN!("No container attached to %p\n", hWnd);
        return E_FAIL;
    }

    return IOleClientSite_QueryInterface(&raw mut (*This).IOleClientSite_iface, &raw const IID_IUnknown, host as *mut *mut core::ffi::c_void);
}

#[no_mangle]
pub unsafe extern "system" fn AtlAxGetControl(hWnd: HWND, pUnk: *mut *mut IUnknown) -> HRESULT {
    let mut This: *mut IOCS;

    *pUnk = core::ptr::null_mut();

    This = GetPropW(hWnd, RUSTCONV_WSTR_FD5177E0238E.as_ptr()) as *mut IOCS;
    if This.is_null() || (*This).control.is_null() {
        WARN!("No control attached to %p\n", hWnd);
        return E_FAIL;
    }

    return IOleObject_QueryInterface((*This).control, &IID_IUnknown, pUnk as *mut *mut core::ffi::c_void);
}

#[no_mangle]
pub unsafe extern "system" fn AtlAxDialogBoxW(
    instance: HINSTANCE,
    name: *const WCHAR,
    owner: HWND,
    proc_: DLGPROC,
    param: LPARAM,
) -> INT_PTR {
    let mut resource: HRSRC;
    let mut global: HGLOBAL;
    let mut template: *mut DLGTEMPLATE;
    let mut ret: INT_PTR;

    resource = FindResourceW(instance, name, RT_DIALOG as *const WCHAR);
    if resource.is_null() {
        return 0;
    }

    global = LoadResource(instance, resource);
    if global.is_null() {
        return 0;
    }

    template = AX_ConvertDialogTemplate((LockResource(global)).cast_const().cast()) as *mut DLGTEMPLATE;
    if template.is_null() {
        return 0;
    }

    ret = DialogBoxIndirectParamW(instance, template as LPCDLGTEMPLATEW as LPCDLGTEMPLATE, owner, proc_, param);
    free(template as *mut ::core::ffi::c_void);
    ret
}

#[no_mangle]
pub unsafe extern "system" fn AtlAxDialogBoxA(
    instance: HINSTANCE,
    name: *const i8,
    owner: HWND,
    proc_: DLGPROC,
    param: LPARAM,
) -> INT_PTR {
    let mut nameW: *mut WCHAR;
    let mut len: i32;
    let mut ret: INT_PTR;

    if IS_INTRESOURCE!(name) {
        return AtlAxDialogBoxW(instance, name as *const WCHAR, owner, proc_, param);
    }

    len = MultiByteToWideChar(CP_ACP, 0, name, -1, core::ptr::null_mut(), 0);
    nameW = malloc((len as usize) * core::mem::size_of::<WCHAR>()) as *mut WCHAR;
    if nameW.is_null() {
        return 0;
    }
    MultiByteToWideChar(CP_ACP, 0, name, -1, nameW, len);
    ret = AtlAxDialogBoxW(instance, nameW, owner, proc_, param);
    free(nameW as *mut core::ffi::c_void);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn AtlAxCreateControlLic(
    lpTricsData: *const WCHAR,
    hwnd: HWND,
    stream: *mut IStream,
    container: *mut *mut IUnknown,
    lic: BSTR,
) -> HRESULT {
    return AtlAxCreateControlLicEx(
        lpTricsData as LPCOLESTR,
        hwnd,
        stream,
        container,
        core::ptr::null_mut::<*mut IUnknown>(),
        core::ptr::null::<IID>(),
        core::ptr::null_mut::<IUnknown>(),
        lic,
    );
}

#[no_mangle]
pub unsafe extern "system" fn AtlAxCreateControlEx(
    lpTricsData: *const u16,
    hwnd: HWND,
    stream: *mut IStream,
    container: *mut *mut IUnknown,
    control: *mut *mut IUnknown,
    iidSink: *const CLSID,
    punkSink: *mut IUnknown,
) -> HRESULT {
    AtlAxCreateControlLicEx(
        lpTricsData,
        hwnd,
        stream,
        container,
        control,
        iidSink,
        punkSink,
        core::ptr::null_mut(),
    )
}

// COM vtable tables — generated from atl_ax.c by vtbl_gen.py
/// atl_ax.c:740 `static const IOleClientSiteVtbl OleClientSite_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static OleClientSite_vtbl: IOleClientSiteVtbl = IOleClientSiteVtbl {
    QueryInterface: Some(OleClientSite_QueryInterface),
    AddRef: Some(OleClientSite_AddRef),
    Release: Some(OleClientSite_Release),
    SaveObject: Some(OleClientSite_SaveObject),
    GetMoniker: Some(OleClientSite_GetMoniker),
    GetContainer: Some(OleClientSite_GetContainer),
    ShowObject: Some(OleClientSite_ShowObject),
    OnShowWindow: Some(OleClientSite_OnShowWindow),
    RequestNewObjectLayout: Some(OleClientSite_RequestNewObjectLayout),
};

/// atl_ax.c:751 `static const IOleContainerVtbl OleContainer_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static OleContainer_vtbl: IOleContainerVtbl = IOleContainerVtbl {
    QueryInterface: Some(OleContainer_QueryInterface),
    AddRef: Some(OleContainer_AddRef),
    Release: Some(OleContainer_Release),
    ParseDisplayName: Some(OleContainer_ParseDisplayName),
    EnumObjects: Some(OleContainer_EnumObjects),
    LockContainer: Some(OleContainer_LockContainer),
};

/// atl_ax.c:759 `static const IOleInPlaceSiteWindowlessVtbl OleInPlaceSiteWindowless_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static OleInPlaceSiteWindowless_vtbl: IOleInPlaceSiteWindowlessVtbl = IOleInPlaceSiteWindowlessVtbl {
    QueryInterface: Some(OleInPlaceSiteWindowless_QueryInterface),
    AddRef: Some(OleInPlaceSiteWindowless_AddRef),
    Release: Some(OleInPlaceSiteWindowless_Release),
    GetWindow: Some(OleInPlaceSiteWindowless_GetWindow),
    ContextSensitiveHelp: Some(OleInPlaceSiteWindowless_ContextSensitiveHelp),
    CanInPlaceActivate: Some(OleInPlaceSiteWindowless_CanInPlaceActivate),
    OnInPlaceActivate: Some(OleInPlaceSiteWindowless_OnInPlaceActivate),
    OnUIActivate: Some(OleInPlaceSiteWindowless_OnUIActivate),
    GetWindowContext: Some(OleInPlaceSiteWindowless_GetWindowContext),
    Scroll: Some(OleInPlaceSiteWindowless_Scroll),
    OnUIDeactivate: Some(OleInPlaceSiteWindowless_OnUIDeactivate),
    OnInPlaceDeactivate: Some(OleInPlaceSiteWindowless_OnInPlaceDeactivate),
    DiscardUndoState: Some(OleInPlaceSiteWindowless_DiscardUndoState),
    DeactivateAndUndo: Some(OleInPlaceSiteWindowless_DeactivateAndUndo),
    OnPosRectChange: Some(OleInPlaceSiteWindowless_OnPosRectChange),
    OnInPlaceActivateEx: Some(OleInPlaceSiteWindowless_OnInPlaceActivateEx),
    OnInPlaceDeactivateEx: Some(OleInPlaceSiteWindowless_OnInPlaceDeactivateEx),
    RequestUIActivate: Some(OleInPlaceSiteWindowless_RequestUIActivate),
    CanWindowlessActivate: Some(OleInPlaceSiteWindowless_CanWindowlessActivate),
    GetCapture: Some(OleInPlaceSiteWindowless_GetCapture),
    SetCapture: Some(OleInPlaceSiteWindowless_SetCapture),
    GetFocus: Some(OleInPlaceSiteWindowless_GetFocus),
    SetFocus: Some(OleInPlaceSiteWindowless_SetFocus),
    GetDC: Some(OleInPlaceSiteWindowless_GetDC),
    ReleaseDC: Some(OleInPlaceSiteWindowless_ReleaseDC),
    InvalidateRect: Some(OleInPlaceSiteWindowless_InvalidateRect),
    InvalidateRgn: Some(OleInPlaceSiteWindowless_InvalidateRgn),
    ScrollRect: Some(OleInPlaceSiteWindowless_ScrollRect),
    AdjustRect: Some(OleInPlaceSiteWindowless_AdjustRect),
    OnDefWindowMessage: Some(OleInPlaceSiteWindowless_OnDefWindowMessage),
};

/// atl_ax.c:791 `static const IOleInPlaceFrameVtbl OleInPlaceFrame_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static OleInPlaceFrame_vtbl: IOleInPlaceFrameVtbl = IOleInPlaceFrameVtbl {
    QueryInterface: Some(OleInPlaceFrame_QueryInterface),
    AddRef: Some(OleInPlaceFrame_AddRef),
    Release: Some(OleInPlaceFrame_Release),
    GetWindow: Some(OleInPlaceFrame_GetWindow),
    ContextSensitiveHelp: Some(OleInPlaceFrame_ContextSensitiveHelp),
    GetBorder: Some(OleInPlaceFrame_GetBorder),
    RequestBorderSpace: Some(OleInPlaceFrame_RequestBorderSpace),
    SetBorderSpace: Some(OleInPlaceFrame_SetBorderSpace),
    SetActiveObject: Some(OleInPlaceFrame_SetActiveObject),
    InsertMenus: Some(OleInPlaceFrame_InsertMenus),
    SetMenu: Some(OleInPlaceFrame_SetMenu),
    RemoveMenus: Some(OleInPlaceFrame_RemoveMenus),
    SetStatusText: Some(OleInPlaceFrame_SetStatusText),
    EnableModeless: Some(OleInPlaceFrame_EnableModeless),
    TranslateAccelerator: Some(OleInPlaceFrame_TranslateAccelerator),
};

/// atl_ax.c:809 `static const IOleControlSiteVtbl OleControlSite_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static OleControlSite_vtbl: IOleControlSiteVtbl = IOleControlSiteVtbl {
    QueryInterface: Some(OleControlSite_QueryInterface),
    AddRef: Some(OleControlSite_AddRef),
    Release: Some(OleControlSite_Release),
    OnControlInfoChanged: Some(OleControlSite_OnControlInfoChanged),
    LockInPlaceActive: Some(OleControlSite_LockInPlaceActive),
    GetExtendedControl: Some(OleControlSite_GetExtendedControl),
    TransformCoords: Some(OleControlSite_TransformCoords),
    TranslateAccelerator: Some(OleControlSite_TranslateAccelerator),
    OnFocus: Some(OleControlSite_OnFocus),
    ShowPropertyFrame: Some(OleControlSite_ShowPropertyFrame),
};
