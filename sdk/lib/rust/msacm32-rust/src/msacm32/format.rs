use crate::msacm32::driver::acmDriverClose;
use crate::msacm32::driver::acmDriverID;
use crate::msacm32::driver::acmDriverOpen;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub static ACMHELPMSGSTRINGW: [WCHAR; 15] = [
    'a' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    '_' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

pub static ACMHELPMSGCONTEXTMENUW: [WCHAR; 22] = [
    'a' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    '_' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'x' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut fmt_prop: [WCHAR; 8] = [
    'a' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    '\0' as i32 as WCHAR,
];

#[repr(C)]
#[derive(Copy, Clone)]


#[repr(C)]
#[derive(Copy, Clone)]
pub struct MSACM_FillFormatData {
    pub hWnd: HWND,
    pub mode: i32,
    pub szFormatTag: [WCHAR; ACMFORMATTAGDETAILS_FORMATTAG_CHARS],
    pub afc: PACMFORMATCHOOSEW,
    pub ret: DWORD,
}

pub const WINE_ACMFF_TAG: i32 = 0;
pub const WINE_ACMFF_FORMAT: i32 = 1;
pub const WINE_ACMFF_WFX: i32 = 2;


#[repr(C)]
#[derive(Copy, Clone)]
pub struct MSACM_FormatEnumWtoA_Instance {
    pub pafda: PACMFORMATDETAILSA,
    pub dwInstance: DWORD_PTR,
    pub fnCallback: ACMFORMATENUMCBA,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct MSACM_FormatTagEnumWtoA_Instance {
    pub paftda: PACMFORMATTAGDETAILSA,
    pub dwInstance: DWORD_PTR,
    pub fnCallback: ACMFORMATTAGENUMCBA,
}
unsafe extern "system" fn MSACM_FillFormatTagsCB(
    mut hadid: HACMDRIVERID,
    mut paftd: PACMFORMATTAGDETAILSW,
    mut dwInstance: DWORD_PTR,
    mut fdwSupport: DWORD,
) -> BOOL {
    let mut affd: *mut MSACM_FillFormatData = dwInstance as *mut MSACM_FillFormatData;

    match (*affd).mode {
        WINE_ACMFF_TAG => {
            if (*paftd).cStandardFormats > 0 as DWORD {
                if SendDlgItemMessageW(
                    (*affd).hWnd,
                    IDD_ACMFORMATCHOOSE_CMB_FORMATTAG as UINT,
                    CB_FINDSTRINGEXACT as UINT,
                    -(1 as ::core::ffi::c_int) as WPARAM,
                    core::ptr::addr_of_mut!((*paftd).szFormatTag) as *mut WCHAR as LPARAM,
                ) == CB_ERR as LRESULT
                {
                    let mut index: ::core::ffi::c_int = SendDlgItemMessageW(
                        (*affd).hWnd,
                        IDD_ACMFORMATCHOOSE_CMB_FORMATTAG as UINT,
                        CB_ADDSTRING as UINT,
                        0 as WPARAM,
                        core::ptr::addr_of_mut!((*paftd).szFormatTag) as *mut WCHAR as LPARAM,
                    ) as ::core::ffi::c_int;
                    if ((*(*affd).afc).fdwStyle & ACMFORMATCHOOSE_STYLEF_INITTOWFXSTRUCT as DWORD) != 0
                        && (*paftd).dwFormatTag == (*(*(*affd).afc).pwfx).wFormatTag as DWORD
                        || ((*(*affd).afc).fdwStyle & ACMFORMATCHOOSE_STYLEF_INITTOWFXSTRUCT as DWORD) == 0
                            && (*paftd).dwFormatTag == WAVE_FORMAT_PCM as DWORD
                    {
                        SendDlgItemMessageW(
                            (*affd).hWnd,
                            IDD_ACMFORMATCHOOSE_CMB_FORMATTAG as UINT,
                            CB_SETCURSEL as UINT,
                            index as WPARAM,
                            0 as LPARAM,
                        );
                    }
                }
            }
        }
        WINE_ACMFF_FORMAT => {
            if lstrcmpW(
                core::ptr::addr_of_mut!((*affd).szFormatTag) as *mut WCHAR as LPCWSTR,
                core::ptr::addr_of_mut!((*paftd).szFormatTag) as *mut WCHAR as LPCWSTR,
            ) == 0 as ::core::ffi::c_int
            {
                let mut had: HACMDRIVER = core::ptr::null_mut::<HACMDRIVER__>();
                if acmDriverOpen(
                    core::ptr::addr_of_mut!(had),
                    hadid,
                    0 as DWORD,
                ) == MMSYSERR_NOERROR as MMRESULT
                {
                    let mut afd: ACMFORMATDETAILSW = core::mem::zeroed::<ACMFORMATDETAILSW>();
                    let mut i: ::core::ffi::c_uint = 0;
                    let mut len: ::core::ffi::c_uint = 0;
                    let mut mmr: MMRESULT = 0;
                    let mut buffer: [WCHAR; ACMFORMATDETAILS_FORMAT_CHARS + 16] =
                        [0; ACMFORMATDETAILS_FORMAT_CHARS + 16];

                    afd.cbStruct = ::core::mem::size_of::<ACMFORMATDETAILSW>() as DWORD;
                    afd.dwFormatTag = (*paftd).dwFormatTag;
                    afd.pwfx = HeapAlloc(
                        MSACM_hHeap,
                        0 as DWORD,
                        (*paftd).cbFormatSize as SIZE_T,
                    ) as PWAVEFORMATEX;
                    if afd.pwfx.is_null() {
                        return FALSE as BOOL;
                    }
                    (*afd.pwfx).wFormatTag = (*paftd).dwFormatTag as WORD;
                    if (*paftd).dwFormatTag != WAVE_FORMAT_PCM as DWORD {
                        (*afd.pwfx).cbSize = ((*paftd).cbFormatSize as usize)
                            .wrapping_sub(core::mem::size_of::<WAVEFORMATEX>() as usize)
                            as WORD;
                    }
                    afd.cbwfx = (*paftd).cbFormatSize;

                    i = 0 as ::core::ffi::c_uint;
                    while (i as DWORD) < (*paftd).cStandardFormats {
                        static mut fmtW: [WCHAR; 8] = [0x0025u16, 0x0064, 0x0020, 0x004B, 0x006F, 0x002F, 0x0073, 0x0000];
                        let mut j: ::core::ffi::c_int = 0;
                        let mut index_0: ::core::ffi::c_int = 0;

                        afd.dwFormatIndex = i as DWORD;
                        afd.fdwSupport = 0 as DWORD;
                        mmr = acmFormatDetailsW(
                            had,
                            core::ptr::addr_of_mut!(afd),
                            ACM_FORMATDETAILSF_INDEX as DWORD,
                        );
                        if mmr == MMSYSERR_NOERROR as MMRESULT {
                            lstrcpynW(
                                core::ptr::addr_of_mut!(buffer) as LPWSTR,
                                core::ptr::addr_of_mut!(afd.szFormat) as *mut WCHAR as LPCWSTR,
                                ACMFORMATTAGDETAILS_FORMATTAG_CHARS as ::core::ffi::c_int
                                    + 1 as ::core::ffi::c_int,
                            );
                            len = lstrlenW(
                                core::ptr::addr_of_mut!(buffer) as *mut WCHAR as LPCWSTR,
                            ) as ::core::ffi::c_uint;
                            j = len as ::core::ffi::c_int;
                            while j < ACMFORMATTAGDETAILS_FORMATTAG_CHARS as ::core::ffi::c_int {
                                buffer[j as usize] = ' ' as WCHAR;
                                j += 1;
                            }
                            wsprintfW(
                                (core::ptr::addr_of_mut!(buffer) as *mut WCHAR)
                                    .offset(ACMFORMATTAGDETAILS_FORMATTAG_CHARS as isize),
                                core::ptr::addr_of!(fmtW) as LPCWSTR,
                                ((*afd.pwfx).nAvgBytesPerSec)
                                    .wrapping_add(512 as DWORD)
                                    / (1024 as DWORD),
                            );
                            index_0 = SendDlgItemMessageW(
                                (*affd).hWnd,
                                IDD_ACMFORMATCHOOSE_CMB_FORMAT as UINT,
                                CB_ADDSTRING as UINT,
                                0 as WPARAM,
                                core::ptr::addr_of_mut!(buffer) as *mut WCHAR as LPARAM,
                            ) as ::core::ffi::c_int;
                            if ((*(*affd).afc).fdwStyle & ACMFORMATCHOOSE_STYLEF_INITTOWFXSTRUCT as DWORD) != 0
                                && (*(*affd).afc).cbwfx >= (*paftd).cbFormatSize
                                && memcmp(
                                    afd.pwfx as *const ::core::ffi::c_void,
                                    (*(*affd).afc).pwfx as *const ::core::ffi::c_void,
                                    (*paftd).cbFormatSize as usize,
                                ) == 0
                            {
                                SendDlgItemMessageW(
                                    (*affd).hWnd,
                                    IDD_ACMFORMATCHOOSE_CMB_FORMAT as UINT,
                                    CB_SETCURSEL as UINT,
                                    index_0 as WPARAM,
                                    0 as LPARAM,
                                );
                            }
                        }
                        i = i.wrapping_add(1);
                    }
                    acmDriverClose(had, 0 as DWORD);
                    HeapFree(
                        MSACM_hHeap,
                        0 as DWORD,
                        afd.pwfx as PVOID,
                    );
                }
            }
        }
        WINE_ACMFF_WFX => {
            if lstrcmpW(
                core::ptr::addr_of_mut!((*affd).szFormatTag) as *mut WCHAR as LPCWSTR,
                core::ptr::addr_of_mut!((*paftd).szFormatTag) as *mut WCHAR as LPCWSTR,
            ) == 0 as ::core::ffi::c_int
            {
                let mut had_0: HACMDRIVER = core::ptr::null_mut::<HACMDRIVER__>();
                if acmDriverOpen(
                    core::ptr::addr_of_mut!(had_0),
                    hadid,
                    0 as DWORD,
                ) == MMSYSERR_NOERROR as MMRESULT
                {
                    let mut afd_0: ACMFORMATDETAILSW = core::mem::zeroed::<ACMFORMATDETAILSW>();

                    afd_0.cbStruct = ::core::mem::size_of::<ACMFORMATDETAILSW>() as DWORD;
                    afd_0.dwFormatTag = (*paftd).dwFormatTag;
                    afd_0.pwfx = (*(*affd).afc).pwfx;
                    afd_0.cbwfx = (*(*affd).afc).cbwfx;

                    afd_0.dwFormatIndex = SendDlgItemMessageW(
                        (*affd).hWnd,
                        IDD_ACMFORMATCHOOSE_CMB_FORMAT as UINT,
                        CB_GETCURSEL as UINT,
                        0 as WPARAM,
                        0 as LPARAM,
                    ) as DWORD;
                    (*affd).ret = acmFormatDetailsW(
                        had_0,
                        core::ptr::addr_of_mut!(afd_0),
                        ACM_FORMATDETAILSF_INDEX as DWORD,
                    ) as DWORD;
                    acmDriverClose(had_0, 0 as DWORD);
                    return TRUE as BOOL;
                }
            }
        }
        _ => {
            FIXME!("Unknown mode (%d)\n", (*affd).mode);
        }
    }
    return TRUE as BOOL;
}

unsafe extern "C" fn MSACM_FillFormatTags(mut hWnd: HWND, mut afc: PACMFORMATCHOOSEW) -> BOOL {
    let mut aftd: ACMFORMATTAGDETAILSW = core::mem::zeroed();
    let mut affd: MSACM_FillFormatData = core::mem::zeroed();

    memset(
        &raw mut aftd as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<ACMFORMATTAGDETAILSW>() as size_t,
    );
    aftd.cbStruct = ::core::mem::size_of::<ACMFORMATTAGDETAILSW>() as DWORD;

    affd.hWnd = hWnd;
    affd.mode = WINE_ACMFF_TAG as ::core::ffi::c_int;
    affd.afc = afc;

    acmFormatTagEnumW(
        ::core::ptr::null_mut(),
        &raw mut aftd,
        Some(
            MSACM_FillFormatTagsCB
                as unsafe extern "C" fn(
                    HACMDRIVERID,
                    PACMFORMATTAGDETAILSW,
                    DWORD_PTR,
                    DWORD,
                ) -> BOOL,
        ),
        &raw mut affd as DWORD_PTR,
        0 as DWORD,
    );
    if SendDlgItemMessageW(
        hWnd,
        IDD_ACMFORMATCHOOSE_CMB_FORMATTAG as ::core::ffi::c_int,
        CB_GETCURSEL as UINT,
        0 as WPARAM,
        0 as LPARAM,
    ) == CB_ERR as LRESULT
    {
        SendDlgItemMessageW(
            hWnd,
            IDD_ACMFORMATCHOOSE_CMB_FORMATTAG as ::core::ffi::c_int,
            CB_SETCURSEL as UINT,
            0 as WPARAM,
            0 as LPARAM,
        );
    }
    return TRUE as BOOL;
}

unsafe extern "C" fn MSACM_FillFormat(hWnd: HWND, afc: PACMFORMATCHOOSEW) -> BOOL {
    let mut aftd: ACMFORMATTAGDETAILSW = core::mem::zeroed();
    let mut affd: MSACM_FillFormatData = core::mem::zeroed();

    SendDlgItemMessageW(
        hWnd,
        IDD_ACMFORMATCHOOSE_CMB_FORMAT,
        CB_RESETCONTENT as UINT,
        0 as WPARAM,
        0 as LPARAM,
    );

    memset(
        &raw mut aftd as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<ACMFORMATTAGDETAILSW>() as size_t,
    );
    aftd.cbStruct = ::core::mem::size_of::<ACMFORMATTAGDETAILSW>() as DWORD;

    affd.hWnd = hWnd;
    affd.mode = WINE_ACMFF_FORMAT;
    affd.afc = afc;
    SendDlgItemMessageW(
        hWnd,
        IDD_ACMFORMATCHOOSE_CMB_FORMATTAG,
        CB_GETLBTEXT as UINT,
        SendDlgItemMessageW(
            hWnd,
            IDD_ACMFORMATCHOOSE_CMB_FORMATTAG,
            CB_GETCURSEL as UINT,
            0 as WPARAM,
            0 as LPARAM,
        ) as WPARAM,
        &raw mut affd.szFormatTag as *mut WCHAR as LPARAM,
    );

    acmFormatTagEnumW(
        core::ptr::null_mut::<HACMDRIVER__>(),
        &raw mut aftd,
        Some(
            MSACM_FillFormatTagsCB
                as unsafe extern "C" fn(
                    HACMDRIVERID,
                    PACMFORMATTAGDETAILSW,
                    DWORD_PTR,
                    DWORD,
                ) -> BOOL,
        ),
        &raw mut affd as DWORD_PTR,
        0 as DWORD,
    );
    if SendDlgItemMessageW(
        hWnd,
        IDD_ACMFORMATCHOOSE_CMB_FORMAT,
        CB_GETCURSEL as UINT,
        0 as WPARAM,
        0 as LPARAM,
    ) == CB_ERR as LRESULT
    {
        SendDlgItemMessageW(
            hWnd,
            IDD_ACMFORMATCHOOSE_CMB_FORMAT,
            CB_SETCURSEL as UINT,
            0 as WPARAM,
            0 as LPARAM,
        );
    }
    return TRUE;
}

unsafe extern "C" fn MSACM_GetWFX(mut hWnd: HWND, mut afc: PACMFORMATCHOOSEW) -> MMRESULT {
    let mut aftd: ACMFORMATTAGDETAILSW = ::core::mem::zeroed();
    let mut affd: MSACM_FillFormatData = ::core::mem::zeroed();
    memset(
        core::ptr::addr_of_mut!(aftd) as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        core::mem::size_of::<ACMFORMATTAGDETAILSW>() as size_t,
    );
    aftd.cbStruct = core::mem::size_of::<ACMFORMATTAGDETAILSW>() as DWORD;

    affd.hWnd = hWnd;
    affd.mode = WINE_ACMFF_WFX;
    affd.afc = afc;
    affd.ret = MMSYSERR_NOERROR as DWORD;
    SendDlgItemMessageW(
        hWnd,
        IDD_ACMFORMATCHOOSE_CMB_FORMATTAG,
        CB_GETLBTEXT as UINT,
        SendDlgItemMessageW(
            hWnd,
            IDD_ACMFORMATCHOOSE_CMB_FORMATTAG,
            CB_GETCURSEL as UINT,
            0 as WPARAM,
            0 as LPARAM,
        ) as WPARAM,
        core::ptr::addr_of_mut!(affd.szFormatTag) as *mut WCHAR as LPARAM,
    );

    acmFormatTagEnumW(
        core::ptr::null_mut::<HACMDRIVER__>(),
        core::ptr::addr_of_mut!(aftd),
        Some(
            MSACM_FillFormatTagsCB
                as unsafe extern "C" fn(
                    HACMDRIVERID,
                    PACMFORMATTAGDETAILSW,
                    DWORD_PTR,
                    DWORD,
                ) -> BOOL,
        ),
        core::ptr::addr_of_mut!(affd) as DWORD_PTR,
        0 as DWORD,
    );
    return affd.ret as MMRESULT;
}

unsafe extern "system" fn FormatChooseDlgProc(hWnd: HWND, msg: UINT, wParam: WPARAM, lParam: LPARAM) -> INT_PTR {
    let mut afc: PACMFORMATCHOOSEW = GetPropW(hWnd, fmt_prop.as_ptr()) as PACMFORMATCHOOSEW;

    match msg {
        WM_INITDIALOG => {
            afc = lParam as PACMFORMATCHOOSEW;
            SetPropW(hWnd, fmt_prop.as_ptr(), afc as HANDLE);
            MSACM_FillFormatTags(hWnd, afc);
            MSACM_FillFormat(hWnd, afc);
            if ((*afc).fdwStyle & !(ACMFORMATCHOOSE_STYLEF_CONTEXTHELP
                | ACMFORMATCHOOSE_STYLEF_SHOWHELP
                | ACMFORMATCHOOSE_STYLEF_INITTOWFXSTRUCT
                | ACMFORMATCHOOSE_STYLEF_ENABLETEMPLATEHANDLE
                | ACMFORMATCHOOSE_STYLEF_ENABLETEMPLATE)) != 0
            {
                FIXME!("Unsupported style %08x\n", (*afc).fdwStyle);
            }
            if ((*afc).fdwStyle & ACMFORMATCHOOSE_STYLEF_SHOWHELP) == 0 {
                ShowWindow(GetDlgItem(hWnd, IDD_ACMFORMATCHOOSE_BTN_HELP), SW_HIDE);
            }
            return TRUE;
        }
        WM_COMMAND => {
            match LOWORD!(wParam) {
                IDOK => {
                    EndDialog(hWnd, MSACM_GetWFX(hWnd, afc));
                    return TRUE;
                }
                IDCANCEL => {
                    EndDialog(hWnd, ACMERR_CANCELED);
                    return TRUE;
                }
                IDD_ACMFORMATCHOOSE_CMB_FORMATTAG => {
                    match HIWORD!(wParam) {
                        CBN_SELCHANGE => {
                            MSACM_FillFormat(hWnd, afc);
                        }
                        _ => {
                            TRACE!("Dropped dlgNotif (fmtTag): 0x%08x 0x%08lx\n",
                                HIWORD!(wParam), lParam);
                        }
                    }
                }
                IDD_ACMFORMATCHOOSE_BTN_HELP => {
                    if (*afc).fdwStyle & ACMFORMATCHOOSE_STYLEF_SHOWHELP != 0 {
                        SendMessageW((*afc).hwndOwner,
                            RegisterWindowMessageW(ACMHELPMSGSTRINGW.as_ptr()),
                            0,
                            0);
                    }
                }
                _ => {
                    TRACE!("Dropped dlgCmd: ctl=%d ntf=0x%04x 0x%08lx\n",
                        LOWORD!(wParam), HIWORD!(wParam), lParam);
                }
            }
        }
        WM_CONTEXTMENU => {
            if (*afc).fdwStyle & ACMFORMATCHOOSE_STYLEF_CONTEXTHELP != 0 {
                SendMessageW((*afc).hwndOwner,
                    RegisterWindowMessageW(ACMHELPMSGCONTEXTMENUW.as_ptr()),
                    wParam, lParam);
            }
        }
        WM_CONTEXTHELP => {
            if (*afc).fdwStyle & ACMFORMATCHOOSE_STYLEF_CONTEXTHELP != 0 {
                SendMessageW((*afc).hwndOwner,
                    RegisterWindowMessageW(ACMHELPMSGCONTEXTHELPW.as_ptr()),
                    wParam, lParam);
            }
        }
        _ => {
            TRACE!("Dropped dlgMsg: hwnd=%p msg=%i 0x%08lx 0x%08lx\n",
                hWnd, msg, wParam, lParam);
        }
    }
    return FALSE;
}

#[no_mangle]
pub unsafe extern "system" fn acmFormatChooseA(pafmtc: PACMFORMATCHOOSEA) -> MMRESULT {
    let mut afcw: ACMFORMATCHOOSEW = core::mem::zeroed();
    let mut ret: MMRESULT;
    let mut title: LPWSTR = core::ptr::null_mut();
    let mut name: LPWSTR = core::ptr::null_mut();
    let mut templ: LPWSTR = core::ptr::null_mut();
    let mut sz: DWORD;

    if ((*pafmtc).cbStruct as usize) < core::mem::size_of::<ACMFORMATCHOOSEA>() {
        return MMSYSERR_INVALPARAM as MMRESULT;
    }

    afcw.cbStruct = core::mem::size_of::<ACMFORMATCHOOSEW>() as DWORD;
    afcw.fdwStyle = (*pafmtc).fdwStyle;
    afcw.hwndOwner = (*pafmtc).hwndOwner;
    afcw.pwfx = (*pafmtc).pwfx;
    afcw.cbwfx = (*pafmtc).cbwfx;

    'done: {
        if !(*pafmtc).pszTitle.is_null() {
            sz = MultiByteToWideChar(
                CP_ACP as UINT,
                0 as DWORD,
                (*pafmtc).pszTitle,
                -(1 as ::core::ffi::c_int),
                core::ptr::null_mut::<WCHAR>(),
                0 as ::core::ffi::c_int,
            ) as DWORD;
            title = HeapAlloc(
                GetProcessHeap(),
                0 as DWORD,
                (sz as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
            ) as LPWSTR;
            if title.is_null() {
                ret = MMSYSERR_NOMEM as MMRESULT;
                break 'done;
            }
            MultiByteToWideChar(
                CP_ACP as UINT,
                0 as DWORD,
                (*pafmtc).pszTitle,
                -(1 as ::core::ffi::c_int),
                title,
                sz as ::core::ffi::c_int,
            );
        }
        afcw.pszTitle = title as LPCWSTR;

        if !(*pafmtc).pszName.is_null() {
            sz = MultiByteToWideChar(
                CP_ACP as UINT,
                0 as DWORD,
                (*pafmtc).pszName as LPCSTR,
                -(1 as ::core::ffi::c_int),
                core::ptr::null_mut::<WCHAR>(),
                0 as ::core::ffi::c_int,
            ) as DWORD;
            name = HeapAlloc(
                GetProcessHeap(),
                0 as DWORD,
                (sz as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
            ) as LPWSTR;
            if name.is_null() {
                ret = MMSYSERR_NOMEM as MMRESULT;
                break 'done;
            }
            MultiByteToWideChar(
                CP_ACP as UINT,
                0 as DWORD,
                (*pafmtc).pszName as LPCSTR,
                -(1 as ::core::ffi::c_int),
                name,
                sz as ::core::ffi::c_int,
            );
        }
        afcw.pszName = name;
        afcw.cchName = (*pafmtc).cchName;
        afcw.fdwEnum = (*pafmtc).fdwEnum;
        afcw.pwfxEnum = (*pafmtc).pwfxEnum as LPWAVEFORMATEX;
        afcw.hInstance = (*pafmtc).hInstance;

        if !(*pafmtc).pszTemplateName.is_null() {
            sz = MultiByteToWideChar(
                CP_ACP as UINT,
                0 as DWORD,
                (*pafmtc).pszTemplateName,
                -(1 as ::core::ffi::c_int),
                core::ptr::null_mut::<WCHAR>(),
                0 as ::core::ffi::c_int,
            ) as DWORD;
            templ = HeapAlloc(
                GetProcessHeap(),
                0 as DWORD,
                (sz as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
            ) as LPWSTR;
            if templ.is_null() {
                ret = MMSYSERR_NOMEM as MMRESULT;
                break 'done;
            }
            MultiByteToWideChar(
                CP_ACP as UINT,
                0 as DWORD,
                (*pafmtc).pszTemplateName,
                -(1 as ::core::ffi::c_int),
                templ,
                sz as ::core::ffi::c_int,
            );
        }
        afcw.pszTemplateName = templ as LPCWSTR;

        /* FIXME: hook procs not supported yet */
        if (*pafmtc).pfnHook.is_some() {
            WINE_FIXME!("Unsupported hook procs\n");
            ret = MMSYSERR_NOTSUPPORTED as MMRESULT;
            break 'done;
        }

        ret = acmFormatChooseW(core::ptr::addr_of_mut!(afcw));
        if ret == MMSYSERR_NOERROR as MMRESULT {
            WideCharToMultiByte(
                CP_ACP as UINT,
                0 as DWORD,
                core::ptr::addr_of_mut!(afcw.szFormatTag) as *mut WCHAR as LPCWSTR,
                -(1 as ::core::ffi::c_int),
                core::ptr::addr_of_mut!((*pafmtc).szFormatTag) as LPSTR,
                core::mem::size_of::<[CHAR; 48]>() as ::core::ffi::c_int,
                core::ptr::null::<CHAR>(),
                core::ptr::null_mut::<BOOL>(),
            );
            WideCharToMultiByte(
                CP_ACP as UINT,
                0 as DWORD,
                core::ptr::addr_of_mut!(afcw.szFormat) as *mut WCHAR as LPCWSTR,
                -(1 as ::core::ffi::c_int),
                core::ptr::addr_of_mut!((*pafmtc).szFormat) as LPSTR,
                core::mem::size_of::<[CHAR; 128]>() as ::core::ffi::c_int,
                core::ptr::null::<CHAR>(),
                core::ptr::null_mut::<BOOL>(),
            );
            if !(*pafmtc).pszName.is_null() {
                WideCharToMultiByte(
                    CP_ACP as UINT,
                    0 as DWORD,
                    afcw.pszName as LPCWSTR,
                    -(1 as ::core::ffi::c_int),
                    (*pafmtc).pszName,
                    (*pafmtc).cchName as ::core::ffi::c_int,
                    core::ptr::null::<CHAR>(),
                    core::ptr::null_mut::<BOOL>(),
                );
            }
        }
    }

    // done:
    HeapFree(GetProcessHeap(), 0 as DWORD, title as PVOID);
    HeapFree(GetProcessHeap(), 0 as DWORD, name as PVOID);
    HeapFree(GetProcessHeap(), 0 as DWORD, templ as PVOID);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn acmFormatChooseW(pafmtc: PACMFORMATCHOOSEW) -> MMRESULT {
    if ((*pafmtc).cbStruct as usize) < (core::mem::size_of::<ACMFORMATCHOOSEW>() as usize) {
        return MMSYSERR_INVALPARAM as MMRESULT;
    }
    if (*pafmtc).pwfx.is_null() {
        return MMSYSERR_INVALPARAM as MMRESULT;
    }
    if ((*pafmtc).fdwStyle & (ACMFORMATCHOOSE_STYLEF_ENABLETEMPLATEHANDLE as DWORD)) != 0 {
        return DialogBoxIndirectParamW(
            MSACM_hInstance32,
            (*pafmtc).hInstance as LPCDLGTEMPLATEW,
            (*pafmtc).hwndOwner,
            Some(FormatChooseDlgProc as unsafe extern "C" fn(HWND, UINT, WPARAM, LPARAM) -> INT_PTR),
            pafmtc as LPARAM,
        ) as MMRESULT;
    }
    if ((*pafmtc).fdwStyle & (ACMFORMATCHOOSE_STYLEF_ENABLETEMPLATE as DWORD)) != 0 {
        return DialogBoxParamW(
            (*pafmtc).hInstance,
            (*pafmtc).pszTemplateName,
            (*pafmtc).hwndOwner,
            Some(FormatChooseDlgProc as unsafe extern "C" fn(HWND, UINT, WPARAM, LPARAM) -> INT_PTR),
            pafmtc as LPARAM,
        ) as MMRESULT;
    }
    return DialogBoxParamW(
        MSACM_hInstance32,
        MAKEINTRESOURCEW!(DLG_ACMFORMATCHOOSE_ID) as LPCWSTR,
        (*pafmtc).hwndOwner,
        Some(FormatChooseDlgProc as unsafe extern "C" fn(HWND, UINT, WPARAM, LPARAM) -> INT_PTR),
        pafmtc as LPARAM,
    ) as MMRESULT;
}

#[no_mangle]
pub unsafe extern "system" fn acmFormatDetailsA(
    mut had: HACMDRIVER,
    mut pafd: PACMFORMATDETAILSA,
    mut fdwDetails: DWORD,
) -> MMRESULT {
    let mut afdw: ACMFORMATDETAILSW = core::mem::zeroed();
    let mut mmr: MMRESULT = 0;

    if pafd.is_null() {
        return MMSYSERR_INVALPARAM;
    }

    memset(
        &raw mut afdw as *mut ::core::ffi::c_void,
        0,
        ::core::mem::size_of::<ACMFORMATDETAILSW>() as usize,
    );
    afdw.cbStruct = ::core::mem::size_of::<ACMFORMATDETAILSW>() as DWORD;
    afdw.dwFormatIndex = (*pafd).dwFormatIndex;
    afdw.dwFormatTag = (*pafd).dwFormatTag;
    afdw.fdwSupport = (*pafd).fdwSupport;
    afdw.pwfx = (*pafd).pwfx;
    afdw.cbwfx = (*pafd).cbwfx;

    mmr = acmFormatDetailsW(had, &raw mut afdw, fdwDetails);
    if mmr == MMSYSERR_NOERROR {
        (*pafd).dwFormatTag = afdw.dwFormatTag;
        (*pafd).fdwSupport = afdw.fdwSupport;
        WideCharToMultiByte(
            CP_ACP as UINT,
            0 as DWORD,
            &raw mut afdw.szFormat as *mut WCHAR as LPCWSTR,
            -1 as ::core::ffi::c_int,
            &raw mut (*pafd).szFormat as LPSTR,
            ::core::mem::size_of::<[CHAR; 128]>() as ::core::ffi::c_int,
            ::core::ptr::null::<CHAR>(),
            ::core::ptr::null_mut::<BOOL>(),
        );
    }
    return mmr;
}

#[no_mangle]
pub unsafe extern "system" fn acmFormatDetailsW(
    mut had: HACMDRIVER,
    mut pafd: PACMFORMATDETAILSW,
    mut fdwDetails: DWORD,
) -> MMRESULT {
    let mut mmr: MMRESULT = 0;
    static FMT1: [WCHAR; 6] = [0x0025u16, 0x0064, 0x0020, 0x0048, 0x007A, 0x0000];
    static FMT2: [WCHAR; 10] = [0x003Bu16, 0x0020, 0x0025, 0x0064, 0x0020, 0x0062, 0x0069, 0x0074, 0x0073, 0x0000];
    let mut aftd: ACMFORMATTAGDETAILSW = core::mem::zeroed();

    TRACE!("(%p, %p, %d)\n", had, pafd, fdwDetails);

    if pafd.is_null() {
        return MMSYSERR_INVALPARAM;
    }

    if ((*pafd).cbStruct as usize) < ::core::mem::size_of::<_ACMFORMATDETAILSW>() as usize {
        return MMSYSERR_INVALPARAM;
    }

    if (*pafd).pwfx.is_null() {
        return MMSYSERR_INVALPARAM;
    }

    if ((*pafd).cbwfx as usize) < ::core::mem::size_of::<PCMWAVEFORMAT>() as usize {
        return MMSYSERR_INVALPARAM;
    }

    if (*pafd).fdwSupport != 0 {
        return MMSYSERR_INVALPARAM;
    }

    if (*pafd).dwFormatTag == WAVE_FORMAT_UNKNOWN {
        return MMSYSERR_INVALPARAM;
    }

    'sw: {
        match fdwDetails {
            ACM_FORMATDETAILSF_FORMAT => {
                if (*pafd).dwFormatTag != (*(*pafd).pwfx).wFormatTag as DWORD {
                    mmr = MMSYSERR_INVALPARAM;
                    break 'sw;
                }
                if had.is_null() {
                    let mut padid: PWINE_ACMDRIVERID = ::core::ptr::null_mut::<_WINE_ACMDRIVERID>();

                    mmr = ACMERR_NOTPOSSIBLE;
                    padid = MSACM_pFirstACMDriverID;
                    while !padid.is_null() {
                        /* should check for codec only */
                        if ((*padid).fdwSupport & ACMDRIVERDETAILS_SUPPORTF_DISABLED) == 0
                            && acmDriverOpen(&raw mut had, padid as HACMDRIVERID, 0) == 0
                        {
                            mmr = MSACM_Message(had, ACMDM_FORMAT_DETAILS, pafd as LPARAM, fdwDetails as LPARAM);
                            acmDriverClose(had, 0);
                            if mmr == MMSYSERR_NOERROR {
                                break;
                            }
                        }
                        padid = (*padid).pNextACMDriverID;
                    }
                } else {
                    mmr = MSACM_Message(had, ACMDM_FORMAT_DETAILS, pafd as LPARAM, fdwDetails as LPARAM);
                }
                break 'sw;
            }
            ACM_FORMATDETAILSF_INDEX => {
                aftd.cbStruct = ::core::mem::size_of::<ACMFORMATTAGDETAILSW>() as DWORD;
                aftd.dwFormatTag = (*pafd).dwFormatTag;
                mmr = acmFormatTagDetailsW(had, &raw mut aftd, ACM_FORMATTAGDETAILSF_FORMATTAG);
                if mmr != MMSYSERR_NOERROR {
                    break 'sw;
                }
                if (*pafd).dwFormatIndex >= aftd.cStandardFormats {
                    mmr = MMSYSERR_INVALPARAM;
                    break 'sw;
                }
                mmr = MSACM_Message(had, ACMDM_FORMAT_DETAILS, pafd as LPARAM, fdwDetails as LPARAM);
                break 'sw;
            }
            _ => {
                WARN!("Unknown fdwDetails %08x\n", fdwDetails);
                mmr = MMSYSERR_INVALFLAG;
                break 'sw;
            }
        }
    }

    if mmr == MMSYSERR_NOERROR && (*pafd).szFormat[0] == 0 {
        wsprintfW(
            (&raw mut (*pafd).szFormat) as *mut WCHAR,
            &raw const FMT1 as LPCWSTR,
            (*(*pafd).pwfx).nSamplesPerSec,
        );
        if (*(*pafd).pwfx).wBitsPerSample != 0 {
            wsprintfW(
                ((&raw mut (*pafd).szFormat) as *mut WCHAR)
                    .offset(lstrlenW((&raw mut (*pafd).szFormat) as *mut WCHAR as LPCWSTR) as isize),
                &raw const FMT2 as LPCWSTR,
                (*(*pafd).pwfx).wBitsPerSample as ::core::ffi::c_int,
            );
        }
        MultiByteToWideChar(
            CP_ACP,
            0,
            if (*(*pafd).pwfx).nChannels as ::core::ffi::c_int == 1 {
                b"; Mono\0" as *const u8 as LPCSTR
            } else {
                b"; Stereo\0" as *const u8 as LPCSTR
            },
            -1,
            ((&raw mut (*pafd).szFormat) as *mut WCHAR)
                .offset(lstrlenW((&raw mut (*pafd).szFormat) as *mut WCHAR as LPCWSTR) as isize),
            (ARRAY_SIZE!((*pafd).szFormat) as usize)
                .wrapping_sub(lstrlenW((&raw mut (*pafd).szFormat) as *mut WCHAR as LPCWSTR) as usize)
                as ::core::ffi::c_int,
        );
    }

    TRACE!("=> %d\n", mmr);
    return mmr;
}
unsafe extern "system" fn MSACM_FormatEnumCallbackWtoA(
    mut hadid: HACMDRIVERID,
    mut pafdw: PACMFORMATDETAILSW,
    mut dwInstance: DWORD_PTR,
    mut fdwSupport: DWORD,
) -> BOOL {
    let mut pafei: *mut MSACM_FormatEnumWtoA_Instance = core::ptr::null_mut::<MSACM_FormatEnumWtoA_Instance>();
    pafei = dwInstance as *mut MSACM_FormatEnumWtoA_Instance;
    (*(*pafei).pafda).dwFormatIndex = (*pafdw).dwFormatIndex;
    (*(*pafei).pafda).dwFormatTag = (*pafdw).dwFormatTag;
    (*(*pafei).pafda).fdwSupport = (*pafdw).fdwSupport;
    WideCharToMultiByte(
        CP_ACP as UINT,
        0 as DWORD,
        core::ptr::addr_of_mut!((*pafdw).szFormat) as *mut WCHAR as LPCWSTR,
        -(1 as core::ffi::c_int),
        core::ptr::addr_of_mut!((*(*pafei).pafda).szFormat) as LPSTR,
        core::mem::size_of::<[CHAR; 128]>() as core::ffi::c_int,
        core::ptr::null::<CHAR>(),
        core::ptr::null_mut::<BOOL>(),
    );
    return (*pafei).fnCallback.unwrap_unchecked()(
        hadid,
        (*pafei).pafda,
        (*pafei).dwInstance,
        fdwSupport,
    );
}

#[no_mangle]
pub unsafe extern "system" fn acmFormatEnumA(
    mut had: HACMDRIVER,
    mut pafda: PACMFORMATDETAILSA,
    mut fnCallback: ACMFORMATENUMCBA,
    mut dwInstance: DWORD_PTR,
    mut fdwEnum: DWORD,
) -> MMRESULT {
    let mut afdw: ACMFORMATDETAILSW = _ACMFORMATDETAILSW {
        cbStruct: 0,
        dwFormatIndex: 0,
        dwFormatTag: 0,
        fdwSupport: 0,
        pwfx: ::core::ptr::null_mut::<tWAVEFORMATEX>(),
        cbwfx: 0,
        szFormat: [0; 128],
    };
    let mut afei: MSACM_FormatEnumWtoA_Instance = MSACM_FormatEnumWtoA_Instance {
        pafda: ::core::ptr::null_mut::<_ACMFORMATDETAILSA>(),
        dwInstance: 0,
        fnCallback: None,
    };

    if pafda.is_null() {
        return MMSYSERR_INVALPARAM as MMRESULT;
    }

    if fnCallback.is_none() {
        return MMSYSERR_INVALPARAM as MMRESULT;
    }

    if ((*pafda).cbStruct as usize) < ::core::mem::size_of::<_ACMFORMATDETAILSA>() as usize {
        return MMSYSERR_INVALPARAM as MMRESULT;
    }

    memset(
        core::ptr::addr_of_mut!(afdw) as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<ACMFORMATDETAILSW>() as size_t,
    );
    afdw.cbStruct = ::core::mem::size_of::<ACMFORMATDETAILSW>() as DWORD;
    afdw.dwFormatIndex = (*pafda).dwFormatIndex;
    afdw.dwFormatTag = (*pafda).dwFormatTag;
    afdw.fdwSupport = (*pafda).fdwSupport;
    afdw.pwfx = (*pafda).pwfx;
    afdw.cbwfx = (*pafda).cbwfx;

    afei.pafda = pafda;
    afei.dwInstance = dwInstance;
    afei.fnCallback = fnCallback;

    return acmFormatEnumW(
        had,
        core::ptr::addr_of_mut!(afdw),
        Some(
            MSACM_FormatEnumCallbackWtoA
                as unsafe extern "C" fn(HACMDRIVERID, PACMFORMATDETAILSW, DWORD_PTR, DWORD) -> BOOL,
        ),
        core::ptr::addr_of_mut!(afei) as DWORD_PTR,
        fdwEnum,
    );
}

unsafe extern "C" fn MSACM_FormatEnumHelper(
    mut padid: PWINE_ACMDRIVERID,
    mut had: HACMDRIVER,
    mut pafd: PACMFORMATDETAILSW,
    mut pwfxRef: PWAVEFORMATEX,
    mut fnCallback: ACMFORMATENUMCBW,
    mut dwInstance: DWORD_PTR,
    mut fdwEnum: DWORD,
) -> BOOL {
    let mut aftd: ACMFORMATTAGDETAILSW = core::mem::zeroed();
    let mut i: ::core::ffi::c_uint = 0;
    let mut j: ::core::ffi::c_uint = 0;
    if (fdwEnum & ACM_FORMATENUMF_SUGGEST as DWORD) != 0 {
        let mut hdrvr: HDRVR = core::ptr::null_mut();
        let mut adfs: ACMDRVFORMATSUGGEST = core::mem::zeroed();
        (*pafd).dwFormatIndex = 0 as DWORD;
        memset(
            core::ptr::addr_of_mut!(aftd) as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<ACMFORMATTAGDETAILSW>() as size_t,
        );
        aftd.cbStruct = ::core::mem::size_of::<ACMFORMATTAGDETAILSW>() as DWORD;
        memset(
            core::ptr::addr_of_mut!(adfs) as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<ACMDRVFORMATSUGGEST>() as size_t,
        );
        adfs.cbStruct = ::core::mem::size_of::<ACMDRVFORMATSUGGEST>() as DWORD;

        i = 0 as ::core::ffi::c_uint;
        while (i as DWORD) < (*padid).cFormatTags {
            'next: {
                aftd.dwFormatTag = i as DWORD;
                (*pafd).dwFormatTag = aftd.dwFormatTag;
                (*(*pafd).pwfx).wFormatTag = (*pafd).dwFormatTag as WORD;

                if acmFormatTagDetailsW(
                    had,
                    core::ptr::addr_of_mut!(aftd),
                    ACM_FORMATTAGDETAILSF_INDEX as DWORD,
                ) != MMSYSERR_NOERROR as MMRESULT
                {
                    break 'next;
                }

                adfs.cbwfxSrc = aftd.cbFormatSize;
                adfs.cbwfxDst = aftd.cbFormatSize;
                adfs.pwfxSrc = pwfxRef;
                adfs.pwfxDst = (*pafd).pwfx;
                (*pafd).fdwSupport = (*padid).fdwSupport;

                if (fdwEnum & ACM_FORMATENUMF_WFORMATTAG as DWORD) != 0
                    && aftd.dwFormatTag != (*pwfxRef).wFormatTag as DWORD
                {
                    break 'next;
                }

                if (fdwEnum & ACM_FORMATENUMF_HARDWARE as DWORD) != 0
                    && ((*pafd).fdwSupport & (ACMDRIVERDETAILS_SUPPORTF_HARDWARE as DWORD)) == 0
                {
                    break 'next;
                }

                hdrvr = OpenDriver(
                    (*padid).pszFileName as LPCWSTR,
                    0 as LPCWSTR,
                    0 as LPARAM,
                );
                SendDriverMessage(
                    hdrvr,
                    ACMDM_FORMAT_SUGGEST as UINT,
                    core::ptr::addr_of_mut!(adfs) as LPARAM,
                    (fdwEnum & 0x000000FF as DWORD) as LPARAM,
                );

                if acmFormatDetailsW(
                    had,
                    pafd,
                    ACM_FORMATDETAILSF_FORMAT as DWORD,
                ) != MMSYSERR_NOERROR as MMRESULT
                {
                    break 'next;
                }

                (*pafd).cbwfx = ::core::mem::size_of::<tWAVEFORMATEX>() as DWORD;

                if fnCallback.unwrap_unchecked()(
                    padid as HACMDRIVERID,
                    pafd,
                    dwInstance,
                    (*padid).fdwSupport,
                ) == 0
                {
                    return FALSE as BOOL;
                }
            }
            i = i.wrapping_add(1);
        }
    } else {
        i = 0 as ::core::ffi::c_uint;
        while (i as DWORD) < (*padid).cFormatTags {
            'next: {
                memset(
                    core::ptr::addr_of_mut!(aftd) as *mut ::core::ffi::c_void,
                    0 as ::core::ffi::c_int,
                    ::core::mem::size_of::<ACMFORMATTAGDETAILSW>() as size_t,
                );
                aftd.cbStruct = ::core::mem::size_of::<ACMFORMATTAGDETAILSW>() as DWORD;
                aftd.dwFormatTagIndex = i as DWORD;

                if acmFormatTagDetailsW(
                    had,
                    core::ptr::addr_of_mut!(aftd),
                    ACM_FORMATTAGDETAILSF_INDEX as DWORD,
                ) != MMSYSERR_NOERROR as MMRESULT
                {
                    break 'next;
                }

                if (fdwEnum & ACM_FORMATENUMF_WFORMATTAG as DWORD) != 0
                    && aftd.dwFormatTag != (*pwfxRef).wFormatTag as DWORD
                {
                    break 'next;
                }

                j = 0 as ::core::ffi::c_uint;
                while (j as DWORD) < aftd.cStandardFormats {
                    'inner: {
                        (*pafd).dwFormatIndex = j as DWORD;
                        (*pafd).dwFormatTag = aftd.dwFormatTag;
                        (*pafd).fdwSupport = 0 as DWORD;

                        if acmFormatDetailsW(
                            had,
                            pafd,
                            ACM_FORMATDETAILSF_INDEX as DWORD,
                        ) != MMSYSERR_NOERROR as MMRESULT
                        {
                            break 'inner;
                        }

                        if (fdwEnum & ACM_FORMATENUMF_NCHANNELS as DWORD) != 0
                            && (*(*pafd).pwfx).nChannels as ::core::ffi::c_int
                                != (*pwfxRef).nChannels as ::core::ffi::c_int
                        {
                            break 'inner;
                        }
                        if (fdwEnum & ACM_FORMATENUMF_NSAMPLESPERSEC as DWORD) != 0
                            && (*(*pafd).pwfx).nSamplesPerSec != (*pwfxRef).nSamplesPerSec
                        {
                            break 'inner;
                        }
                        if (fdwEnum & ACM_FORMATENUMF_WBITSPERSAMPLE as DWORD) != 0
                            && (*(*pafd).pwfx).wBitsPerSample as ::core::ffi::c_int
                                != (*pwfxRef).wBitsPerSample as ::core::ffi::c_int
                        {
                            break 'inner;
                        }
                        if (fdwEnum & ACM_FORMATENUMF_HARDWARE as DWORD) != 0
                            && ((*pafd).fdwSupport & (ACMDRIVERDETAILS_SUPPORTF_HARDWARE as DWORD)) == 0
                        {
                            break 'inner;
                        }

                        /* more checks to be done on fdwEnum */

                        if fnCallback.unwrap_unchecked()(
                            padid as HACMDRIVERID,
                            pafd,
                            dwInstance,
                            (*padid).fdwSupport,
                        ) == 0
                        {
                            return FALSE as BOOL;
                        }
                    }
                    j = j.wrapping_add(1);
                }
                /* the "formats" used by the filters are also reported */
            }
            i = i.wrapping_add(1);
        }
    }
    return TRUE as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn acmFormatEnumW(
    mut had: HACMDRIVER,
    mut pafd: PACMFORMATDETAILSW,
    mut fnCallback: ACMFORMATENUMCBW,
    mut dwInstance: DWORD_PTR,
    mut fdwEnum: DWORD,
) -> MMRESULT {
    let mut padid: PWINE_ACMDRIVERID = core::ptr::null_mut::<_WINE_ACMDRIVERID>();
    let mut wfxRef: WAVEFORMATEX = core::mem::zeroed();
    let mut ret: BOOL = 0;
    let mut cbwfxMax: DWORD = 0;
    let mut mmr: MMRESULT = 0;

    WINE_TRACE!("(%p, %p, %p, %ld, %d)\n", had, pafd, fnCallback, dwInstance, fdwEnum);

    if pafd.is_null() {
        return MMSYSERR_INVALPARAM as MMRESULT;
    }

    if fnCallback.is_none() {
        return MMSYSERR_INVALPARAM as MMRESULT;
    }

    if ((*pafd).cbStruct as usize) < core::mem::size_of::<ACMFORMATDETAILSW>() as usize {
        return MMSYSERR_INVALPARAM as MMRESULT;
    }

    if (*pafd).fdwSupport != 0 {
        return MMSYSERR_INVALPARAM as MMRESULT;
    }

    if (*pafd).pwfx.is_null() {
        return MMSYSERR_INVALPARAM as MMRESULT;
    }

    if (fdwEnum
        & (ACM_FORMATENUMF_WFORMATTAG as DWORD
            | ACM_FORMATENUMF_NCHANNELS as DWORD
            | ACM_FORMATENUMF_NSAMPLESPERSEC as DWORD
            | ACM_FORMATENUMF_WBITSPERSAMPLE as DWORD
            | ACM_FORMATENUMF_CONVERT as DWORD
            | ACM_FORMATENUMF_SUGGEST as DWORD))
        != 0
    {
        wfxRef = *(*pafd).pwfx as WAVEFORMATEX;
    }

    if (fdwEnum & ACM_FORMATENUMF_HARDWARE as DWORD) != 0
        && (fdwEnum & (ACM_FORMATENUMF_INPUT as DWORD | ACM_FORMATENUMF_OUTPUT as DWORD)) == 0
    {
        return MMSYSERR_INVALPARAM as MMRESULT;
    }

    if (fdwEnum & ACM_FORMATENUMF_WFORMATTAG as DWORD) != 0
        && (*pafd).dwFormatTag != (*(*pafd).pwfx).wFormatTag as DWORD
    {
        return MMSYSERR_INVALPARAM as MMRESULT;
    }

    if (fdwEnum
        & (ACM_FORMATENUMF_CONVERT as DWORD
            | ACM_FORMATENUMF_INPUT as DWORD
            | ACM_FORMATENUMF_OUTPUT as DWORD))
        != 0
    {
        WINE_FIXME!("Unsupported fdwEnum values %08x\n", fdwEnum);
    }

    mmr = acmMetrics(
        had as HACMOBJ,
        ACM_METRIC_MAX_SIZE_FORMAT as UINT,
        &raw mut cbwfxMax as LPVOID,
    );
    if mmr != MMSYSERR_NOERROR as MMRESULT {
        return mmr;
    }
    if (*pafd).cbwfx < cbwfxMax {
        return MMSYSERR_INVALPARAM as MMRESULT;
    }

    if !had.is_null() {
        let mut hadid: HACMDRIVERID = core::ptr::null_mut::<HACMDRIVERID__>();
        if acmDriverID(
            had as HACMOBJ,
            &raw mut hadid,
            0 as DWORD,
        ) != MMSYSERR_NOERROR as MMRESULT
        {
            return MMSYSERR_INVALHANDLE as MMRESULT;
        }
        MSACM_FormatEnumHelper(
            MSACM_GetDriverID(hadid),
            had,
            pafd,
            &raw mut wfxRef,
            fnCallback,
            dwInstance,
            fdwEnum,
        );
        return MMSYSERR_NOERROR as MMRESULT;
    }

    padid = MSACM_pFirstACMDriverID;
    while !padid.is_null() {
        if ((*padid).fdwSupport as DWORD & ACMDRIVERDETAILS_SUPPORTF_DISABLED as DWORD) != 0
            || acmDriverOpen(
                &raw mut had,
                padid as HACMDRIVERID,
                0 as DWORD,
            ) != MMSYSERR_NOERROR as MMRESULT
        {
            padid = (*padid).pNextACMDriverID;
            continue;
        }
        ret = MSACM_FormatEnumHelper(
            padid,
            had,
            pafd,
            &raw mut wfxRef,
            fnCallback,
            dwInstance,
            fdwEnum,
        );
        acmDriverClose(had, 0 as DWORD);
        if ret == 0 {
            break;
        }
        padid = (*padid).pNextACMDriverID;
    }
    return MMSYSERR_NOERROR as MMRESULT;
}

#[no_mangle]
pub unsafe extern "system" fn acmFormatSuggest(
    mut had: HACMDRIVER,
    pwfxSrc: PWAVEFORMATEX,
    pwfxDst: PWAVEFORMATEX,
    cbwfxDst: DWORD,
    fdwSuggest: DWORD,
) -> MMRESULT {
    let mut aftd: ACMFORMATTAGDETAILSW = core::mem::zeroed();
    let mut adfg: ACMDRVFORMATSUGGEST = core::mem::zeroed();
    let mut mmr: MMRESULT = 0;

    WINE_TRACE!("(%p, %p, %p, %d, %d)\n", had, pwfxSrc, pwfxDst, cbwfxDst, fdwSuggest);

    if pwfxSrc.is_null() || pwfxDst.is_null() {
        return MMSYSERR_INVALPARAM;
    }

    if (fdwSuggest
        & !(ACM_FORMATSUGGESTF_NCHANNELS
            | ACM_FORMATSUGGESTF_NSAMPLESPERSEC
            | ACM_FORMATSUGGESTF_WBITSPERSAMPLE
            | ACM_FORMATSUGGESTF_WFORMATTAG))
        != 0
    {
        return MMSYSERR_INVALFLAG;
    }

    /* if we were given PCM, try to convert to PCM */
    if (*pwfxSrc).wFormatTag == WAVE_FORMAT_PCM
        && had.is_null()
        && (fdwSuggest & ACM_FORMATSUGGESTF_WFORMATTAG) == 0
    {
        let mut afd: ACMFORMATDETAILSW = core::mem::zeroed();
        afd.cbStruct = core::mem::size_of::<ACMFORMATDETAILSW>() as DWORD;
        afd.dwFormatTag = WAVE_FORMAT_PCM;
        afd.pwfx = pwfxSrc;
        afd.cbwfx = core::mem::size_of::<PCMWAVEFORMAT>() as DWORD;
        if acmFormatDetailsW(had, core::ptr::addr_of_mut!(afd), ACM_FORMATDETAILSF_FORMAT) == 0
        {
            memcpy(
                pwfxDst as *mut core::ffi::c_void,
                pwfxSrc as *const core::ffi::c_void,
                core::mem::size_of::<PCMWAVEFORMAT>() as usize,
            );
            return MMSYSERR_NOERROR;
        }
    }

    aftd.cbStruct = core::mem::size_of::<ACMFORMATTAGDETAILSW>() as DWORD;
    if (fdwSuggest & ACM_FORMATSUGGESTF_WFORMATTAG) != 0 {
        aftd.dwFormatTag = (*pwfxDst).wFormatTag as DWORD;
    }
    mmr = acmFormatTagDetailsW(had, core::ptr::addr_of_mut!(aftd), ACM_FORMATTAGDETAILSF_LARGESTSIZE);
    if (fdwSuggest & ACM_FORMATSUGGESTF_WFORMATTAG) != 0 && mmr == ACMERR_NOTPOSSIBLE {
        return ACMERR_NOTPOSSIBLE;
    }

    if cbwfxDst < aftd.cbFormatSize {
        return MMSYSERR_INVALPARAM;
    }

    adfg.cbStruct = core::mem::size_of::<ACMDRVFORMATSUGGEST>() as DWORD;
    adfg.fdwSuggest = fdwSuggest;
    adfg.pwfxSrc = pwfxSrc;
    adfg.cbwfxSrc = (if (*pwfxSrc).wFormatTag == WAVE_FORMAT_PCM {
        core::mem::size_of::<WAVEFORMATEX>() as usize
    } else {
        core::mem::size_of::<WAVEFORMATEX>().wrapping_add((*pwfxSrc).cbSize as usize)
    }) as DWORD;
    adfg.pwfxDst = pwfxDst;
    adfg.cbwfxDst = cbwfxDst;

    if had.is_null() {
        let mut padid: PWINE_ACMDRIVERID = core::ptr::null_mut::<_WINE_ACMDRIVERID>();

        /* MS doc says: ACM finds the best suggestion.
         * Well, first found will be the "best"
         */
        mmr = ACMERR_NOTPOSSIBLE;
        padid = MSACM_pFirstACMDriverID;
        while !padid.is_null() {
            /* should check for codec only */
            let skip = ((*padid).fdwSupport & ACMDRIVERDETAILS_SUPPORTF_DISABLED) != 0
                || acmDriverOpen(
                    core::ptr::addr_of_mut!(had),
                    padid as HACMDRIVERID,
                    0,
                ) != MMSYSERR_NOERROR;

            if !skip {
                if MSACM_Message(
                    had,
                    ACMDM_FORMAT_SUGGEST,
                    core::ptr::addr_of_mut!(adfg) as LPARAM,
                    0,
                ) == MMSYSERR_NOERROR
                {
                    mmr = MMSYSERR_NOERROR;
                    break;
                }
                acmDriverClose(had, 0);
            }
            padid = (*padid).pNextACMDriverID;
        }
    } else {
        mmr = MSACM_Message(
            had,
            ACMDM_FORMAT_SUGGEST,
            core::ptr::addr_of_mut!(adfg) as LPARAM,
            0,
        );
    }
    return mmr;
}

#[no_mangle]
pub unsafe extern "system" fn acmFormatTagDetailsA(
    had: HACMDRIVER,
    paftda: PACMFORMATTAGDETAILSA,
    fdwDetails: DWORD,
) -> MMRESULT {
    let mut aftdw: ACMFORMATTAGDETAILSW = core::mem::zeroed();
    let mut mmr: MMRESULT;

    memset(
        core::ptr::addr_of_mut!(aftdw) as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        core::mem::size_of::<ACMFORMATTAGDETAILSW>() as size_t,
    );
    aftdw.cbStruct = core::mem::size_of::<ACMFORMATTAGDETAILSW>() as DWORD;
    aftdw.dwFormatTagIndex = (*paftda).dwFormatTagIndex;
    aftdw.dwFormatTag = (*paftda).dwFormatTag;

    mmr = acmFormatTagDetailsW(had, core::ptr::addr_of_mut!(aftdw), fdwDetails);
    if mmr == MMSYSERR_NOERROR as MMRESULT {
        (*paftda).dwFormatTag = aftdw.dwFormatTag;
        (*paftda).dwFormatTagIndex = aftdw.dwFormatTagIndex;
        (*paftda).cbFormatSize = aftdw.cbFormatSize;
        (*paftda).fdwSupport = aftdw.fdwSupport;
        (*paftda).cStandardFormats = aftdw.cStandardFormats;
        WideCharToMultiByte(
            CP_ACP as UINT,
            0 as DWORD,
            core::ptr::addr_of_mut!(aftdw.szFormatTag) as *mut WCHAR as LPCWSTR,
            -(1 as ::core::ffi::c_int),
            core::ptr::addr_of_mut!((*paftda).szFormatTag) as LPSTR,
            core::mem::size_of::<[CHAR; 48]>() as ::core::ffi::c_int,
            core::ptr::null::<CHAR>(),
            core::ptr::null_mut::<BOOL>(),
        );
    }
    return mmr;
}

#[no_mangle]
pub unsafe extern "system" fn acmFormatTagDetailsW(
    mut had: HACMDRIVER,
    mut paftd: PACMFORMATTAGDETAILSW,
    mut fdwDetails: DWORD,
) -> MMRESULT {
    let mut padid: PWINE_ACMDRIVERID = core::ptr::null_mut();
    let mut mmr: MMRESULT = ACMERR_NOTPOSSIBLE as MMRESULT;

    TRACE!("(%p, %p, %d)\n", had, paftd, fdwDetails);

    if fdwDetails & !((ACM_FORMATTAGDETAILSF_FORMATTAG | ACM_FORMATTAGDETAILSF_INDEX | ACM_FORMATTAGDETAILSF_LARGESTSIZE) as DWORD) != 0 {
        return MMSYSERR_INVALFLAG as MMRESULT;
    }

    match fdwDetails {
        ACM_FORMATTAGDETAILSF_FORMATTAG => {
            if had.is_null() {
                padid = MSACM_pFirstACMDriverID;
                while !padid.is_null() {
                    /* should check for codec only */
                    if (*padid).fdwSupport & (ACMDRIVERDETAILS_SUPPORTF_DISABLED as _) == 0
                        && MSACM_FindFormatTagInCache(
                            padid as *const WINE_ACMDRIVERID,
                            (*paftd).dwFormatTag,
                            core::ptr::null_mut::<DWORD>(),
                        ) != 0
                        && acmDriverOpen(
                            core::ptr::addr_of_mut!(had),
                            padid as HACMDRIVERID,
                            0 as DWORD,
                        ) == 0 as MMRESULT
                    {
                        mmr = MSACM_Message(
                            had,
                            ACMDM_FORMATTAG_DETAILS as UINT,
                            paftd as LPARAM,
                            fdwDetails as LPARAM,
                        );
                        acmDriverClose(had, 0 as DWORD);
                        if mmr == MMSYSERR_NOERROR as MMRESULT {
                            break;
                        }
                    }
                    padid = (*padid).pNextACMDriverID;
                }
            } else {
                let pad: PWINE_ACMDRIVER = MSACM_GetDriver(had);

                if !pad.is_null()
                    && MSACM_FindFormatTagInCache(
                        (*pad).obj.pACMDriverID as *const WINE_ACMDRIVERID,
                        (*paftd).dwFormatTag,
                        core::ptr::null_mut::<DWORD>(),
                    ) != 0
                {
                    mmr = MSACM_Message(
                        had,
                        ACMDM_FORMATTAG_DETAILS as UINT,
                        paftd as LPARAM,
                        fdwDetails as LPARAM,
                    );
                }
            }
        }

        ACM_FORMATTAGDETAILSF_INDEX => {
            if !had.is_null() {
                let pad: PWINE_ACMDRIVER = MSACM_GetDriver(had);

                if !pad.is_null()
                    && (*paftd).dwFormatTagIndex < (*(*pad).obj.pACMDriverID).cFormatTags
                {
                    mmr = MSACM_Message(
                        had,
                        ACMDM_FORMATTAG_DETAILS as UINT,
                        paftd as LPARAM,
                        fdwDetails as LPARAM,
                    );
                }
            }
        }

        ACM_FORMATTAGDETAILSF_LARGESTSIZE => {
            if had.is_null() {
                let mut tmp: ACMFORMATTAGDETAILSW = core::mem::zeroed();
                let ft: DWORD = (*paftd).dwFormatTag;

                padid = MSACM_pFirstACMDriverID;
                while !padid.is_null() {
                    /* should check for codec only */
                    if (*padid).fdwSupport & (ACMDRIVERDETAILS_SUPPORTF_DISABLED as _) == 0
                        && acmDriverOpen(
                            core::ptr::addr_of_mut!(had),
                            padid as HACMDRIVERID,
                            0 as DWORD,
                        ) == 0 as MMRESULT
                    {
                        memset(
                            core::ptr::addr_of_mut!(tmp) as *mut core::ffi::c_void,
                            0 as core::ffi::c_int,
                            core::mem::size_of::<ACMFORMATTAGDETAILSW>() as size_t,
                        );
                        tmp.cbStruct = core::mem::size_of::<ACMFORMATTAGDETAILSW>() as DWORD;
                        tmp.dwFormatTag = ft;

                        if MSACM_Message(
                            had,
                            ACMDM_FORMATTAG_DETAILS as UINT,
                            core::ptr::addr_of_mut!(tmp) as LPARAM,
                            fdwDetails as LPARAM,
                        ) == MMSYSERR_NOERROR as MMRESULT
                        {
                            if mmr == ACMERR_NOTPOSSIBLE as MMRESULT
                                || (*paftd).cbFormatSize < tmp.cbFormatSize
                            {
                                *paftd = tmp;
                                mmr = MMSYSERR_NOERROR as MMRESULT;
                            }
                        }
                        acmDriverClose(had, 0 as DWORD);
                    }
                    padid = (*padid).pNextACMDriverID;
                }
            } else {
                mmr = MSACM_Message(
                    had,
                    ACMDM_FORMATTAG_DETAILS as UINT,
                    paftd as LPARAM,
                    fdwDetails as LPARAM,
                );
            }
        }

        _ => {
            WARN!("Unsupported fdwDetails=%08x\n", fdwDetails);
            mmr = MMSYSERR_ERROR as MMRESULT;
        }
    }

    if mmr == MMSYSERR_NOERROR as MMRESULT
        && (*paftd).dwFormatTag == WAVE_FORMAT_PCM as DWORD
        && (*paftd).szFormatTag[0 as usize] == (0 as WCHAR)
    {
        MultiByteToWideChar(
            CP_ACP as UINT,
            0 as DWORD,
            b"PCM\0".as_ptr() as LPCSTR,
            -(1 as core::ffi::c_int),
            core::ptr::addr_of_mut!((*paftd).szFormatTag) as LPWSTR,
            ARRAY_SIZE!((*paftd).szFormatTag) as core::ffi::c_int,
        );
    }

    return mmr;
}

unsafe extern "system" fn MSACM_FormatTagEnumCallbackWtoA(
    hadid: HACMDRIVERID,
    paftdw: PACMFORMATTAGDETAILSW,
    dwInstance: DWORD_PTR,
    fdwSupport: DWORD,
) -> BOOL {
    let mut paftei: *mut MSACM_FormatTagEnumWtoA_Instance =
        core::ptr::null_mut::<MSACM_FormatTagEnumWtoA_Instance>();

    paftei = dwInstance as *mut MSACM_FormatTagEnumWtoA_Instance;

    (*(*paftei).paftda).dwFormatTagIndex = (*paftdw).dwFormatTagIndex;
    (*(*paftei).paftda).dwFormatTag = (*paftdw).dwFormatTag;
    (*(*paftei).paftda).cbFormatSize = (*paftdw).cbFormatSize;
    (*(*paftei).paftda).fdwSupport = (*paftdw).fdwSupport;
    (*(*paftei).paftda).cStandardFormats = (*paftdw).cStandardFormats;
    WideCharToMultiByte(
        CP_ACP as UINT,
        0 as DWORD,
        &raw mut (*paftdw).szFormatTag as *mut WCHAR as LPCWSTR,
        -(1 as core::ffi::c_int),
        &raw mut (*(*paftei).paftda).szFormatTag as LPSTR,
        core::mem::size_of::<[CHAR; 48]>() as core::ffi::c_int,
        core::ptr::null::<CHAR>(),
        core::ptr::null_mut::<BOOL>(),
    );

    return (*paftei).fnCallback.unwrap_unchecked()(
        hadid,
        (*paftei).paftda,
        (*paftei).dwInstance,
        fdwSupport,
    );
}

#[no_mangle]
pub unsafe extern "system" fn acmFormatTagEnumA(
    had: HACMDRIVER,
    paftda: PACMFORMATTAGDETAILSA,
    fnCallback: ACMFORMATTAGENUMCBA,
    dwInstance: DWORD_PTR,
    fdwEnum: DWORD,
) -> MMRESULT {
    let mut aftdw: ACMFORMATTAGDETAILSW = core::mem::zeroed();
    let mut aftei: MSACM_FormatTagEnumWtoA_Instance = core::mem::zeroed();

    if paftda.is_null() {
        return MMSYSERR_INVALPARAM as MMRESULT;
    }

    if ((*paftda).cbStruct as usize) < core::mem::size_of::<_ACMFORMATTAGDETAILSA>() as usize {
        return MMSYSERR_INVALPARAM as MMRESULT;
    }

    if fdwEnum != 0 as DWORD {
        return MMSYSERR_INVALFLAG as MMRESULT;
    }

    memset(
        &raw mut aftdw as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        core::mem::size_of::<ACMFORMATTAGDETAILSW>() as size_t,
    );
    aftdw.cbStruct = core::mem::size_of::<ACMFORMATTAGDETAILSW>() as DWORD;
    aftdw.dwFormatTagIndex = (*paftda).dwFormatTagIndex;
    aftdw.dwFormatTag = (*paftda).dwFormatTag;

    aftei.paftda = paftda;
    aftei.dwInstance = dwInstance;
    aftei.fnCallback = fnCallback;

    return acmFormatTagEnumW(
        had,
        &raw mut aftdw,
        Some(
            MSACM_FormatTagEnumCallbackWtoA
                as unsafe extern "C" fn(
                    HACMDRIVERID,
                    PACMFORMATTAGDETAILSW,
                    DWORD_PTR,
                    DWORD,
                ) -> BOOL,
        ),
        &raw mut aftei as DWORD_PTR,
        fdwEnum,
    );
}

#[no_mangle]
pub unsafe extern "system" fn acmFormatTagEnumW(
    mut had: HACMDRIVER,
    mut paftd: PACMFORMATTAGDETAILSW,
    mut fnCallback: ACMFORMATTAGENUMCBW,
    mut dwInstance: DWORD_PTR,
    mut fdwEnum: DWORD,
) -> MMRESULT {
    let mut padid: PWINE_ACMDRIVERID = core::ptr::null_mut::<_WINE_ACMDRIVERID>();
    let mut i: ::core::ffi::c_uint = 0;
    let mut bPcmDone: BOOL = FALSE as BOOL;

    if paftd.is_null() {
        return MMSYSERR_INVALPARAM as MMRESULT;
    }

    if ((*paftd).cbStruct as usize) < core::mem::size_of::<_ACMFORMATTAGDETAILSW>() as usize {
        return MMSYSERR_INVALPARAM as MMRESULT;
    }

    if fdwEnum != 0 as DWORD {
        return MMSYSERR_INVALFLAG as MMRESULT;
    }

    if !had.is_null() {
        if acmDriverID(had as HACMOBJ, core::ptr::addr_of_mut!(padid) as PHACMDRIVERID, 0 as DWORD)
            != MMSYSERR_NOERROR as MMRESULT
        {
            return MMSYSERR_INVALHANDLE as MMRESULT;
        }

        i = 0 as ::core::ffi::c_uint;
        while (i as DWORD) < (*padid).cFormatTags {
            (*paftd).dwFormatTagIndex = i as DWORD;
            'next: {
                if MSACM_Message(
                    had,
                    ACMDM_FORMATTAG_DETAILS as UINT,
                    paftd as LPARAM,
                    ACM_FORMATTAGDETAILSF_INDEX as LPARAM,
                ) == MMSYSERR_NOERROR as MMRESULT
                {
                    if (*paftd).dwFormatTag == WAVE_FORMAT_PCM as DWORD {
                        if (*paftd).szFormatTag[0 as usize] as ::core::ffi::c_int
                            == 0 as ::core::ffi::c_int
                        {
                            MultiByteToWideChar(
                                CP_ACP as UINT,
                                0 as DWORD,
                                b"PCM\0" as *const u8 as LPCSTR,
                                -(1 as ::core::ffi::c_int),
                                core::ptr::addr_of_mut!((*paftd).szFormatTag) as LPWSTR,
                                ARRAY_SIZE!((*paftd).szFormatTag) as ::core::ffi::c_int,
                            );
                        }
                        if bPcmDone != 0 {
                            break 'next;
                        }
                        bPcmDone = TRUE as BOOL;
                    }
                    if (fnCallback.unwrap_unchecked())(
                        padid as HACMDRIVERID,
                        paftd,
                        dwInstance,
                        (*padid).fdwSupport,
                    ) == 0
                    {
                        return MMSYSERR_NOERROR as MMRESULT;
                    }
                }
            }
            i = i.wrapping_add(1);
        }
    }
    /* if had==0 then search for the first suitable driver */
    else {
        padid = MSACM_pFirstACMDriverID;
        while !padid.is_null() {
            if ((*padid).fdwSupport & ACMDRIVERDETAILS_SUPPORTF_DISABLED as DWORD) == 0
                && acmDriverOpen(core::ptr::addr_of_mut!(had), padid as HACMDRIVERID, 0 as DWORD)
                    == MMSYSERR_NOERROR as MMRESULT
            {
                i = 0 as ::core::ffi::c_uint;
                while (i as DWORD) < (*padid).cFormatTags {
                    (*paftd).dwFormatTagIndex = i as DWORD;
                    'next: {
                        if MSACM_Message(
                            had,
                            ACMDM_FORMATTAG_DETAILS as UINT,
                            paftd as LPARAM,
                            ACM_FORMATTAGDETAILSF_INDEX as LPARAM,
                        ) == MMSYSERR_NOERROR as MMRESULT
                        {
                            if (*paftd).dwFormatTag == WAVE_FORMAT_PCM as DWORD {
                                if (*paftd).szFormatTag[0 as usize] as ::core::ffi::c_int
                                    == 0 as ::core::ffi::c_int
                                {
                                    MultiByteToWideChar(
                                        CP_ACP as UINT,
                                        0 as DWORD,
                                        b"PCM\0" as *const u8 as LPCSTR,
                                        -(1 as ::core::ffi::c_int),
                                        core::ptr::addr_of_mut!((*paftd).szFormatTag) as LPWSTR,
                                        ARRAY_SIZE!((*paftd).szFormatTag) as ::core::ffi::c_int,
                                    );
                                }
                                /* FIXME (EPP): I'm not sure this is the correct
                                 * algorithm (should make more sense to apply the same
                                 * for all already loaded formats, but this will do
                                 * for now
                                 */
                                if bPcmDone != 0 {
                                    break 'next;
                                }
                                bPcmDone = TRUE as BOOL;
                            }
                            if (fnCallback.unwrap_unchecked())(
                                padid as HACMDRIVERID,
                                paftd,
                                dwInstance,
                                (*padid).fdwSupport,
                            ) == 0
                            {
                                acmDriverClose(had, 0 as DWORD);
                                return MMSYSERR_NOERROR as MMRESULT;
                            }
                        }
                    }
                    i = i.wrapping_add(1);
                }
                acmDriverClose(had, 0 as DWORD);
            }
            padid = (*padid).pNextACMDriverID;
        }
    }
    return MMSYSERR_NOERROR as MMRESULT;
}
