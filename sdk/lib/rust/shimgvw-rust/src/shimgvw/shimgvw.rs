use crate::shimgvw::anime::Anime_FreeInfo;
use crate::shimgvw::anime::Anime_LoadInfo;
use crate::shimgvw::anime::Anime_OnTimer;
use crate::shimgvw::anime::Anime_Pause;
use crate::shimgvw::anime::Anime_SetTimerWnd;
use crate::shimgvw::anime::Anime_Start;
use crate::shimgvw::loader::GetExtraExtensionsGdipList;
use crate::shimgvw::loader::LoadImageFromPath;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_0900FB226F72: [u16; 10] = [0x0025u16, 0x006C, 0x0073, 0x0020, 0x0028, 0x0025, 0x006C, 0x0073, 0x0029, 0x0000];
pub static RUSTCONV_WSTR_368075081DBB: [u16; 4] = [0x0070u16, 0x006E, 0x0067, 0x0000];
pub static RUSTCONV_WSTR_A8F12694C205: [u16; 4] = [0x0020u16, 0x002D, 0x0020, 0x0000];
pub static RUSTCONV_WSTR_B5434A1815D8: [u16; 25] = [
    0x0053u16, 0x006F, 0x0066, 0x0074, 0x0077, 0x0061, 0x0072, 0x0065, 0x005C, 0x0052,
    0x0065, 0x0061, 0x0063, 0x0074, 0x004F, 0x0053, 0x005C, 0x0073, 0x0068, 0x0069,
    0x006D, 0x0067, 0x0076, 0x0077, 0x0000,
];
pub static RUSTCONV_WSTR_C53F1704ADF8: [u16; 2] = [0x003Bu16, 0x0000];
pub static RUSTCONV_WSTR_D217C45C6798: [u16; 4] = [0x0025u16, 0x006C, 0x0073, 0x0000];
pub static RUSTCONV_WSTR_DACCBBBCFACF: [u16; 6] = [0x0070u16, 0x0072, 0x0069, 0x006E, 0x0074, 0x0000];
pub static RUSTCONV_WSTR_FDF5BD4663B6: [u16; 5] = [0x0065u16, 0x0064, 0x0069, 0x0074, 0x0000];
pub static RUSTCONV_WSTR_FE9467C4B48F: [u16; 9] = [0x0053u16, 0x0065, 0x0074, 0x0074, 0x0069, 0x006E, 0x0067, 0x0073, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]
pub static mut ImageFormatMemoryBMP: GUID = _GUID {
    Data1: 0xb96b3caa as ::core::ffi::c_uint,
    Data2: 0x728 as ::core::ffi::c_ushort,
    Data3: 0x11d3 as ::core::ffi::c_ushort,
    Data4: [
        0x9d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x7b as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xf8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x1e as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xf3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x2e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut ImageFormatBMP: GUID = _GUID {
    Data1: 0xb96b3cab as ::core::ffi::c_uint,
    Data2: 0x728 as ::core::ffi::c_ushort,
    Data3: 0x11d3 as ::core::ffi::c_ushort,
    Data4: [
        0x9d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x7b as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xf8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x1e as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xf3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x2e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

pub static TOOLBARCLASSNAMEW: [::core::ffi::c_ushort; 16] = unsafe {
    ::core::mem::transmute::<[u8; 32], [::core::ffi::c_ushort; 16]>(
        *b"T\0o\0o\0l\0b\0a\0r\0W\0i\0n\0d\0o\0w\x003\x002\0\0\0",
    )
};

pub static WC_PREVIEW: [::core::ffi::c_ushort; 20] = unsafe {
    ::core::mem::transmute::<[u8; 40], [::core::ffi::c_ushort; 20]>(
        *b"S\0h\0I\0m\0g\0V\0w\0:\0C\0P\0r\0e\0v\0i\0e\0w\0W\0n\0d\0\0\0",
    )
};

pub static WC_ZOOM: [::core::ffi::c_ushort; 17] = unsafe {
    ::core::mem::transmute::<[u8; 34], [::core::ffi::c_ushort; 17]>(
        *b"S\0h\0I\0m\0g\0V\0w\0:\0C\0Z\0o\0o\0m\0W\0n\0d\0\0\0",
    )
};

#[no_mangle]
pub static mut g_hInstance: HINSTANCE = ::core::ptr::null::<HINSTANCE__>() as *mut HINSTANCE__;

#[no_mangle]
pub static mut g_hMainWnd: HWND = ::core::ptr::null::<HWND__>() as *mut HWND__;

#[no_mangle]
pub static mut g_hwndFullscreen: HWND = ::core::ptr::null::<HWND__>() as *mut HWND__;

#[no_mangle]
pub static mut g_pCurrentFile: *mut SHIMGVW_FILENODE =
    ::core::ptr::null::<SHIMGVW_FILENODE>() as *mut SHIMGVW_FILENODE;

#[no_mangle]
pub static mut g_szFile: [WCHAR; 260] = [0; 260];

#[no_mangle]
pub static mut g_pImage: *mut GpImage = ::core::ptr::null::<GpImage>() as *mut GpImage;

#[no_mangle]
pub static mut g_Settings: SHIMGVW_SETTINGS = SHIMGVW_SETTINGS {
    Maximized: 0,
    X: 0,
    Y: 0,
    Width: 0,
    Height: 0,
};

#[no_mangle]
pub static mut g_ImageId: UINT = 0;

static mut s_ZoomSteps: [UINT; 11] = [
    5 as ::core::ffi::c_int as UINT,
    10 as ::core::ffi::c_int as UINT,
    25 as ::core::ffi::c_int as UINT,
    50 as ::core::ffi::c_int as UINT,
    100 as ::core::ffi::c_int as UINT,
    200 as ::core::ffi::c_int as UINT,
    300 as ::core::ffi::c_int as UINT,
    500 as ::core::ffi::c_int as UINT,
    1000 as ::core::ffi::c_int as UINT,
    2000 as ::core::ffi::c_int as UINT,
    4000 as ::core::ffi::c_int as UINT,
];

static mut s_Buttons: [TBBUTTON; 22] = [
    _TBBUTTON {
        iBitmap: (TBICON_PREV_PIC as i32),
        idCommand: (IDC_PREV_PIC as i32),
        fsState: TBSTATE_ENABLED as BYTE,
        fsStyle: BTNS_BUTTON as BYTE,
        bReserved: unsafe { ::core::mem::zeroed() },
        dwData: 0 as DWORD_PTR,
        iString: 0 as INT_PTR,
    },
    _TBBUTTON {
        iBitmap: (TBICON_NEXT_PIC as i32),
        idCommand: (IDC_NEXT_PIC as i32),
        fsState: TBSTATE_ENABLED as BYTE,
        fsStyle: BTNS_BUTTON as BYTE,
        bReserved: unsafe { ::core::mem::zeroed() },
        dwData: 0 as DWORD_PTR,
        iString: 0 as INT_PTR,
    },
    _TBBUTTON {
        iBitmap: -(1 as ::core::ffi::c_int),
        idCommand: 0 as ::core::ffi::c_int,
        fsState: TBSTATE_ENABLED as BYTE,
        fsStyle: BTNS_SEP as BYTE,
        bReserved: unsafe { ::core::mem::zeroed() },
        dwData: 0 as DWORD_PTR,
        iString: 0 as INT_PTR,
    },
    _TBBUTTON {
        iBitmap: (TBICON_BEST_FIT as i32),
        idCommand: (IDC_BEST_FIT as i32),
        fsState: TBSTATE_ENABLED as BYTE,
        fsStyle: BTNS_BUTTON as BYTE,
        bReserved: unsafe { ::core::mem::zeroed() },
        dwData: 0 as DWORD_PTR,
        iString: 0 as INT_PTR,
    },
    _TBBUTTON {
        iBitmap: (TBICON_REAL_SIZE as i32),
        idCommand: (IDC_REAL_SIZE as i32),
        fsState: TBSTATE_ENABLED as BYTE,
        fsStyle: BTNS_BUTTON as BYTE,
        bReserved: unsafe { ::core::mem::zeroed() },
        dwData: 0 as DWORD_PTR,
        iString: 0 as INT_PTR,
    },
    _TBBUTTON {
        iBitmap: (TBICON_SLIDE_SHOW as i32),
        idCommand: (IDC_SLIDE_SHOW as i32),
        fsState: TBSTATE_ENABLED as BYTE,
        fsStyle: BTNS_BUTTON as BYTE,
        bReserved: unsafe { ::core::mem::zeroed() },
        dwData: 0 as DWORD_PTR,
        iString: 0 as INT_PTR,
    },
    _TBBUTTON {
        iBitmap: -(1 as ::core::ffi::c_int),
        idCommand: 0 as ::core::ffi::c_int,
        fsState: TBSTATE_ENABLED as BYTE,
        fsStyle: BTNS_SEP as BYTE,
        bReserved: unsafe { ::core::mem::zeroed() },
        dwData: 0 as DWORD_PTR,
        iString: 0 as INT_PTR,
    },
    _TBBUTTON {
        iBitmap: (TBICON_ZOOM_IN as i32),
        idCommand: (IDC_ZOOM_IN as i32),
        fsState: TBSTATE_ENABLED as BYTE,
        fsStyle: BTNS_BUTTON as BYTE,
        bReserved: unsafe { ::core::mem::zeroed() },
        dwData: 0 as DWORD_PTR,
        iString: 0 as INT_PTR,
    },
    _TBBUTTON {
        iBitmap: (TBICON_ZOOM_OUT as i32),
        idCommand: (IDC_ZOOM_OUT as i32),
        fsState: TBSTATE_ENABLED as BYTE,
        fsStyle: BTNS_BUTTON as BYTE,
        bReserved: unsafe { ::core::mem::zeroed() },
        dwData: 0 as DWORD_PTR,
        iString: 0 as INT_PTR,
    },
    _TBBUTTON {
        iBitmap: -(1 as ::core::ffi::c_int),
        idCommand: 0 as ::core::ffi::c_int,
        fsState: TBSTATE_ENABLED as BYTE,
        fsStyle: BTNS_SEP as BYTE,
        bReserved: unsafe { ::core::mem::zeroed() },
        dwData: 0 as DWORD_PTR,
        iString: 0 as INT_PTR,
    },
    _TBBUTTON {
        iBitmap: (TBICON_ROT_CLOCKW as i32),
        idCommand: (IDC_ROT_CLOCKW as i32),
        fsState: TBSTATE_ENABLED as BYTE,
        fsStyle: BTNS_BUTTON as BYTE,
        bReserved: unsafe { ::core::mem::zeroed() },
        dwData: 0 as DWORD_PTR,
        iString: 0 as INT_PTR,
    },
    _TBBUTTON {
        iBitmap: (TBICON_ROT_COUNCW as i32),
        idCommand: (IDC_ROT_COUNCW as i32),
        fsState: TBSTATE_ENABLED as BYTE,
        fsStyle: BTNS_BUTTON as BYTE,
        bReserved: unsafe { ::core::mem::zeroed() },
        dwData: 0 as DWORD_PTR,
        iString: 0 as INT_PTR,
    },
    _TBBUTTON {
        iBitmap: -(1 as ::core::ffi::c_int),
        idCommand: 0 as ::core::ffi::c_int,
        fsState: TBSTATE_ENABLED as BYTE,
        fsStyle: BTNS_SEP as BYTE,
        bReserved: unsafe { ::core::mem::zeroed() },
        dwData: 0 as DWORD_PTR,
        iString: 0 as INT_PTR,
    },
    _TBBUTTON {
        iBitmap: (TBICON_ROT_CWSAVE as i32),
        idCommand: (IDC_ROT_CWSAVE as i32),
        fsState: TBSTATE_ENABLED as BYTE,
        fsStyle: BTNS_BUTTON as BYTE,
        bReserved: unsafe { ::core::mem::zeroed() },
        dwData: 0 as DWORD_PTR,
        iString: 0 as INT_PTR,
    },
    _TBBUTTON {
        iBitmap: (TBICON_ROT_CCWSAVE as i32),
        idCommand: (IDC_ROT_CCWSAVE as i32),
        fsState: TBSTATE_ENABLED as BYTE,
        fsStyle: BTNS_BUTTON as BYTE,
        bReserved: unsafe { ::core::mem::zeroed() },
        dwData: 0 as DWORD_PTR,
        iString: 0 as INT_PTR,
    },
    _TBBUTTON {
        iBitmap: -(1 as ::core::ffi::c_int),
        idCommand: 0 as ::core::ffi::c_int,
        fsState: TBSTATE_ENABLED as BYTE,
        fsStyle: BTNS_SEP as BYTE,
        bReserved: unsafe { ::core::mem::zeroed() },
        dwData: 0 as DWORD_PTR,
        iString: 0 as INT_PTR,
    },
    _TBBUTTON {
        iBitmap: (TBICON_DELETE as i32),
        idCommand: (IDC_DELETE as i32),
        fsState: TBSTATE_ENABLED as BYTE,
        fsStyle: BTNS_BUTTON as BYTE,
        bReserved: unsafe { ::core::mem::zeroed() },
        dwData: 0 as DWORD_PTR,
        iString: 0 as INT_PTR,
    },
    _TBBUTTON {
        iBitmap: (TBICON_PRINT as i32),
        idCommand: (IDC_PRINT as i32),
        fsState: TBSTATE_ENABLED as BYTE,
        fsStyle: BTNS_BUTTON as BYTE,
        bReserved: unsafe { ::core::mem::zeroed() },
        dwData: 0 as DWORD_PTR,
        iString: 0 as INT_PTR,
    },
    _TBBUTTON {
        iBitmap: (TBICON_SAVEAS as i32),
        idCommand: (IDC_SAVEAS as i32),
        fsState: TBSTATE_ENABLED as BYTE,
        fsStyle: BTNS_BUTTON as BYTE,
        bReserved: unsafe { ::core::mem::zeroed() },
        dwData: 0 as DWORD_PTR,
        iString: 0 as INT_PTR,
    },
    _TBBUTTON {
        iBitmap: (TBICON_MODIFY as i32),
        idCommand: (IDC_MODIFY as i32),
        fsState: TBSTATE_ENABLED as BYTE,
        fsStyle: BTNS_BUTTON as BYTE,
        bReserved: unsafe { ::core::mem::zeroed() },
        dwData: 0 as DWORD_PTR,
        iString: 0 as INT_PTR,
    },
    _TBBUTTON {
        iBitmap: -(1 as ::core::ffi::c_int),
        idCommand: 0 as ::core::ffi::c_int,
        fsState: TBSTATE_ENABLED as BYTE,
        fsStyle: BTNS_SEP as BYTE,
        bReserved: unsafe { ::core::mem::zeroed() },
        dwData: 0 as DWORD_PTR,
        iString: 0 as INT_PTR,
    },
    _TBBUTTON {
        iBitmap: (TBICON_HELP_TOC as i32),
        idCommand: (IDC_HELP_TOC as i32),
        fsState: TBSTATE_ENABLED as BYTE,
        fsStyle: BTNS_BUTTON as BYTE,
        bReserved: unsafe { ::core::mem::zeroed() },
        dwData: 0 as DWORD_PTR,
        iString: 0 as INT_PTR,
    },
];

static mut s_ButtonConfig: [TB_BUTTON_CONFIG; 16] = [
    TB_BUTTON_CONFIG {
        idb: IDB_PREV_PIC as DWORD,
        ids: IDS_TOOLTIP_PREV_PIC as DWORD,
    },
    TB_BUTTON_CONFIG {
        idb: IDB_NEXT_PIC as DWORD,
        ids: IDS_TOOLTIP_NEXT_PIC as DWORD,
    },
    TB_BUTTON_CONFIG {
        idb: IDB_BEST_FIT as DWORD,
        ids: IDS_TOOLTIP_BEST_FIT as DWORD,
    },
    TB_BUTTON_CONFIG {
        idb: IDB_REAL_SIZE as DWORD,
        ids: IDS_TOOLTIP_REAL_SIZE as DWORD,
    },
    TB_BUTTON_CONFIG {
        idb: IDB_SLIDE_SHOW as DWORD,
        ids: IDS_TOOLTIP_SLIDE_SHOW as DWORD,
    },
    TB_BUTTON_CONFIG {
        idb: IDB_ZOOM_IN as DWORD,
        ids: IDS_TOOLTIP_ZOOM_IN as DWORD,
    },
    TB_BUTTON_CONFIG {
        idb: IDB_ZOOM_OUT as DWORD,
        ids: IDS_TOOLTIP_ZOOM_OUT as DWORD,
    },
    TB_BUTTON_CONFIG {
        idb: IDB_ROT_CLOCKW as DWORD,
        ids: IDS_TOOLTIP_ROT_CLOCKW as DWORD,
    },
    TB_BUTTON_CONFIG {
        idb: IDB_ROT_COUNCW as DWORD,
        ids: IDS_TOOLTIP_ROT_COUNCW as DWORD,
    },
    TB_BUTTON_CONFIG {
        idb: IDB_ROT_CWSAVE as DWORD,
        ids: IDS_TOOLTIP_ROT_CWSAVE as DWORD,
    },
    TB_BUTTON_CONFIG {
        idb: IDB_ROT_CCWSAVE as DWORD,
        ids: IDS_TOOLTIP_ROT_CCWSAVE as DWORD,
    },
    TB_BUTTON_CONFIG {
        idb: IDB_DELETE as DWORD,
        ids: IDS_TOOLTIP_DELETE as DWORD,
    },
    TB_BUTTON_CONFIG {
        idb: IDB_PRINT as DWORD,
        ids: IDS_TOOLTIP_PRINT as DWORD,
    },
    TB_BUTTON_CONFIG {
        idb: IDB_SAVEAS as DWORD,
        ids: IDS_TOOLTIP_SAVEAS as DWORD,
    },
    TB_BUTTON_CONFIG {
        idb: IDB_MODIFY as DWORD,
        ids: IDS_TOOLTIP_MODIFY as DWORD,
    },
    TB_BUTTON_CONFIG {
        idb: IDB_HELP_TOC as DWORD,
        ids: IDS_TOOLTIP_HELP_TOC as DWORD,
    },
];

pub const TB_IMAGE_WIDTH: i32 = 16;

pub const TB_IMAGE_HEIGHT: i32 = 16;

pub const SLIDESHOW_TIMER_ID: u32 = 0xFACE;

pub const SLIDESHOW_TIMER_INTERVAL: u32 = 5000; // 5 seconds

pub const HIDECURSOR_TIMER_ID: u32 = 0xBABE;

pub const HIDECURSOR_TIMER_TIMEOUT: u32 = 3000;

// MIN_ZOOM / MAX_ZOOM: object-like macros expanding to s_ZoomSteps[...] (a c2rust-defined static);
// expanded inline at use sites as `s_ZoomSteps[0]` and `s_ZoomSteps[_countof(s_ZoomSteps) - 1]`.

// DEFINE_BTN_INFO / DEFINE_BTN_SEPARATOR / DEFINE_BTN_CONFIG: function-like token-paste macros, inlined at use sites.

#[repr(C)]
#[derive(Copy, Clone)]
pub struct TB_BUTTON_CONFIG {
    pub idb: DWORD, // Index to bitmap
    pub ids: DWORD, // Index to tooltip
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct PREVIEW_DATA {
    pub m_hwnd: HWND,
    pub m_hwndZoom: HWND,
    pub m_hwndToolBar: HWND,
    pub m_nZoomPercents: INT,
    pub m_Anime: ANIME, // Animation
    pub m_xScrollOffset: INT,
    pub m_yScrollOffset: INT,
    pub m_nMouseDownMsg: UINT,
    pub m_nTimerInterval: UINT,
    pub m_bHideCursor: BOOL,
    pub m_ptOrigin: POINT,
}

pub type PPREVIEW_DATA = *mut PREVIEW_DATA;

unsafe extern "C" fn Preview_GetData(hwnd: HWND) -> PPREVIEW_DATA {
    return GetWindowLongPtrW(hwnd, GWLP_USERDATA) as PPREVIEW_DATA;
}

unsafe extern "C" fn Preview_IsMainWnd(hwnd: HWND) -> BOOL {
    return (hwnd == g_hMainWnd) as BOOL;
}

unsafe extern "C" fn Preview_RestartTimer(hwnd: HWND) {
    if Preview_IsMainWnd(hwnd) == 0 {
        let mut pData: PPREVIEW_DATA = Preview_GetData(hwnd);
        KillTimer(hwnd, SLIDESHOW_TIMER_ID as UINT_PTR);
        if (*pData).m_nTimerInterval != 0 {
            SetTimer(
                hwnd,
                SLIDESHOW_TIMER_ID as UINT_PTR,
                (*pData).m_nTimerInterval,
                None,
            );
        }
    }
}

unsafe extern "C" fn Preview_ChangeSlideShowTimer(pData: PPREVIEW_DATA, bSlower: BOOL) {
    let IsFullscreen: BOOL = (Preview_IsMainWnd((*pData).m_hwnd) == 0) as BOOL;
    const mintime: UINT = 1000;
    const maxtime: UINT = SLIDESHOW_TIMER_INTERVAL * 3;
    const step: UINT = 1000;
    let mut interval: UINT = if (*pData).m_nTimerInterval != 0 {
        (*pData).m_nTimerInterval
    } else {
        SLIDESHOW_TIMER_INTERVAL
    };
    if IsFullscreen != 0 {
        interval = if bSlower != 0 {
            min!(interval.wrapping_add(step), maxtime)
        } else {
            max!(interval.wrapping_sub(step), mintime)
        };
        if (*pData).m_nTimerInterval != interval {
            (*pData).m_nTimerInterval = interval;
            Preview_RestartTimer((*pData).m_hwnd);
        }
    }
}

unsafe extern "C" fn ZoomWnd_UpdateScroll(mut pData: PPREVIEW_DATA, mut bResetPos: BOOL) {
    let mut hwnd: HWND = (*pData).m_hwndZoom;
    let mut rcClient: RECT = core::mem::zeroed();
    let mut ImageWidth: UINT = 0;
    let mut ImageHeight: UINT = 0;
    let mut ZoomedWidth: UINT = 0;
    let mut ZoomedHeight: UINT = 0;
    let mut si: SCROLLINFO = core::mem::zeroed();
    let mut bShowHorz: BOOL = 0;
    let mut bShowVert: BOOL = 0;

    if bResetPos != 0 {
        (*pData).m_yScrollOffset = 0;
        (*pData).m_xScrollOffset = (*pData).m_yScrollOffset;
    }

    if g_pImage.is_null() {
        ShowScrollBar(hwnd, (SB_BOTH as i32), (FALSE) as BOOL);
        InvalidateRect(hwnd, core::ptr::null::<RECT>(), (TRUE) as BOOL);
        return;
    }

    GdipGetImageWidth(g_pImage, &raw mut ImageWidth);
    GdipGetImageHeight(g_pImage, &raw mut ImageHeight);

    ZoomedWidth = ImageWidth
        .wrapping_mul((*pData).m_nZoomPercents as UINT)
        .wrapping_div(100 as UINT);
    ZoomedHeight = ImageHeight
        .wrapping_mul((*pData).m_nZoomPercents as UINT)
        .wrapping_div(100 as UINT);

    GetClientRect(hwnd, &raw mut rcClient);

    bShowHorz = ((rcClient.right as UINT) < ZoomedWidth) as BOOL;
    bShowVert = ((rcClient.bottom as UINT) < ZoomedHeight) as BOOL;
    ShowScrollBar(hwnd, (SB_HORZ as i32), bShowHorz);
    ShowScrollBar(hwnd, (SB_VERT as i32), bShowVert);

    GetClientRect(hwnd, &raw mut rcClient);

    ZeroMemory!(&raw mut si as *mut core::ffi::c_void, core::mem::size_of::<SCROLLINFO>());
    si.cbSize = core::mem::size_of::<SCROLLINFO>() as UINT;
    si.fMask = SIF_ALL as UINT;

    if bShowHorz != 0 {
        GetScrollInfo(hwnd, (SB_HORZ as i32), &raw mut si);
        si.nPage = rcClient.right as UINT;
        si.nMin = 0;
        si.nMax = ZoomedWidth as INT;
        si.nPos = (ZoomedWidth as core::ffi::c_ulong)
            .wrapping_sub(rcClient.right as core::ffi::c_ulong)
            .wrapping_div(2 as core::ffi::c_ulong)
            .wrapping_add((*pData).m_xScrollOffset as core::ffi::c_ulong)
            as INT;
        si.nPos = max!(min!(si.nPos, si.nMax - (si.nPage as INT)), si.nMin);
        SetScrollInfo(hwnd, (SB_HORZ as i32), &raw mut si, (TRUE) as BOOL);
        (*pData).m_xScrollOffset = (si.nPos as core::ffi::c_ulong).wrapping_sub(
            (ZoomedWidth as core::ffi::c_ulong)
                .wrapping_sub(rcClient.right as core::ffi::c_ulong)
                .wrapping_div(2 as core::ffi::c_ulong),
        ) as INT;
    } else {
        (*pData).m_xScrollOffset = 0;
    }

    if bShowVert != 0 {
        GetScrollInfo(hwnd, (SB_VERT as i32), &raw mut si);
        si.nPage = rcClient.bottom as UINT;
        si.nMin = 0;
        si.nMax = ZoomedHeight as INT;
        si.nPos = (ZoomedHeight as core::ffi::c_ulong)
            .wrapping_sub(rcClient.bottom as core::ffi::c_ulong)
            .wrapping_div(2 as core::ffi::c_ulong)
            .wrapping_add((*pData).m_yScrollOffset as core::ffi::c_ulong)
            as INT;
        si.nPos = max!(min!(si.nPos, si.nMax - (si.nPage as INT)), si.nMin);
        SetScrollInfo(hwnd, (SB_VERT as i32), &raw mut si, (TRUE) as BOOL);
        (*pData).m_yScrollOffset = (si.nPos as core::ffi::c_ulong).wrapping_sub(
            (ZoomedHeight as core::ffi::c_ulong)
                .wrapping_sub(rcClient.bottom as core::ffi::c_ulong)
                .wrapping_div(2 as core::ffi::c_ulong),
        ) as INT;
    } else {
        (*pData).m_yScrollOffset = 0;
    }

    InvalidateRect(hwnd, core::ptr::null::<RECT>(), (TRUE) as BOOL);
}

unsafe extern "C" fn Preview_UpdateZoom(
    mut pData: PPREVIEW_DATA,
    mut NewZoom: UINT,
    mut bEnableBestFit: BOOL,
    mut bEnableRealSize: BOOL,
) {
    let mut bEnableZoomIn: BOOL = 0;
    let mut bEnableZoomOut: BOOL = 0;
    let mut hToolBar: HWND = (*pData).m_hwndToolBar;

    (*pData).m_nZoomPercents = NewZoom as INT;

    /* Check if a zoom button of the toolbar must be grayed */
    bEnableZoomIn = (NewZoom < MAX_ZOOM) as BOOL;
    bEnableZoomOut = (NewZoom > MIN_ZOOM) as BOOL;

    /* Update toolbar buttons */
    SendMessageW(
        hToolBar,
        TB_ENABLEBUTTON as UINT,
        IDC_BEST_FIT as WPARAM,
        bEnableBestFit as LPARAM,
    );
    SendMessageW(
        hToolBar,
        TB_ENABLEBUTTON as UINT,
        IDC_REAL_SIZE as WPARAM,
        (NewZoom != 100) as LPARAM,
    );
    SendMessageW(
        hToolBar,
        TB_ENABLEBUTTON as UINT,
        IDC_ZOOM_IN as WPARAM,
        bEnableZoomIn as LPARAM,
    );
    SendMessageW(
        hToolBar,
        TB_ENABLEBUTTON as UINT,
        IDC_ZOOM_OUT as WPARAM,
        bEnableZoomOut as LPARAM,
    );

    /* Redraw the display window */
    InvalidateRect(
        (*pData).m_hwndZoom,
        ::core::ptr::null::<RECT>(),
        (TRUE) as BOOL,
    );

    /* Restart timer if necessary */
    Preview_RestartTimer((*pData).m_hwnd);

    /* Update scroll info */
    ZoomWnd_UpdateScroll(pData, (FALSE) as BOOL);
}

unsafe extern "C" fn Preview_ZoomInOrOut(pData: PPREVIEW_DATA, bZoomIn: BOOL) {
    let mut i: UINT;
    let mut NewZoom: UINT;
    if g_pImage.is_null() {
        return;
    }
    if bZoomIn != 0 {
        /* zoom in */
        /* find next step */
        i = 0;
        while (i as usize) < _countof!(s_ZoomSteps) as usize {
            if ((*pData).m_nZoomPercents as UINT) < s_ZoomSteps[i as usize] {
                break;
            }
            i = i.wrapping_add(1);
        }
        NewZoom = if i as usize >= _countof!(s_ZoomSteps) as usize {
            MAX_ZOOM
        } else {
            s_ZoomSteps[i as usize]
        };
    } else {
        /* zoom out */
        /* find previous step */
        i = _countof!(s_ZoomSteps) as UINT;
        while i > 0 {
            i = i.wrapping_sub(1);
            if s_ZoomSteps[i as usize] < (*pData).m_nZoomPercents as UINT {
                break;
            }
        }
        NewZoom = if i < 0 {
            MIN_ZOOM
        } else {
            s_ZoomSteps[i as usize]
        };
    }

    /* Update toolbar and refresh screen */
    Preview_UpdateZoom(pData, NewZoom, (TRUE) as BOOL, (TRUE) as BOOL);
}

unsafe extern "C" fn Preview_ResetZoom(pData: PPREVIEW_DATA) {
    let mut Rect: RECT = core::mem::zeroed();
    let mut ImageWidth: UINT = 0;
    let mut ImageHeight: UINT = 0;
    let mut NewZoom: UINT = 0;

    if g_pImage.is_null() {
        return;
    }

    /* get disp window size and image size */
    GetClientRect((*pData).m_hwndZoom, core::ptr::addr_of_mut!(Rect));
    GdipGetImageWidth(g_pImage, core::ptr::addr_of_mut!(ImageWidth));
    GdipGetImageHeight(g_pImage, core::ptr::addr_of_mut!(ImageHeight));

    /* compare two aspect rates. same as
       (ImageHeight / ImageWidth < Rect.bottom / Rect.right) in real */
    if ImageHeight.wrapping_mul(Rect.right as UINT) < (Rect.bottom as UINT).wrapping_mul(ImageWidth)
    {
        if (Rect.right as UINT) < ImageWidth {
            /* it's large, shrink it */
            NewZoom = (((Rect.right * 100) as UINT) / ImageWidth) as UINT;
        } else {
            /* it's small. show as original size */
            NewZoom = 100 as UINT;
        }
    } else {
        if (Rect.bottom as UINT) < ImageHeight {
            /* it's large, shrink it */
            NewZoom = (((Rect.bottom * 100) as UINT) / ImageHeight) as UINT;
        } else {
            /* it's small. show as original size */
            NewZoom = 100 as UINT;
        }
    }

    Preview_UpdateZoom(pData, NewZoom, (FALSE) as BOOL, (TRUE) as BOOL);
}

unsafe extern "C" fn Preview_UpdateTitle(pData: PPREVIEW_DATA, FileName: LPCWSTR) {
    let mut szText: [WCHAR; (MAX_PATH + 100) as _] = [0; (MAX_PATH + 100) as _];
    let mut pchFileTitle: LPWSTR = core::ptr::null_mut();

    LoadStringW(g_hInstance, IDS_APPTITLE as UINT, core::ptr::addr_of_mut!(szText) as LPWSTR, _countof!(szText) as core::ffi::c_int);

    pchFileTitle = PathFindFileNameW(FileName);
    if !pchFileTitle.is_null() && *pchFileTitle != 0 {
        StringCchCatW(core::ptr::addr_of_mut!(szText) as LPWSTR, (_countof!(szText)) as _, RUSTCONV_WSTR_A8F12694C205.as_ptr());
        StringCchCatW(core::ptr::addr_of_mut!(szText) as LPWSTR, (_countof!(szText)) as _, pchFileTitle);
    }

    SetWindowTextW((*pData).m_hwnd, core::ptr::addr_of_mut!(szText) as LPCWSTR);
}

unsafe extern "C" fn Preview_pFreeImage(pData: PPREVIEW_DATA) {
    Anime_FreeInfo(core::ptr::addr_of_mut!((*pData).m_Anime));

    if !g_pImage.is_null() {
        GdipDisposeImage(g_pImage);
        g_pImage = core::ptr::null_mut();
    }
}

unsafe extern "C" fn Preview_pLoadImage(pData: PPREVIEW_DATA, szOpenFileName: LPCWSTR) {
    let mut hr: HRESULT = 0;
    let mut bCanDel: BOOL = 0;
    Preview_pFreeImage(pData);
    InvalidateRect((*pData).m_hwnd, core::ptr::null_mut(), (FALSE) as BOOL);

    GetFullPathNameW(
        szOpenFileName,
        (*core::ptr::addr_of!(g_szFile)).len() as DWORD,
        core::ptr::addr_of_mut!(g_szFile) as LPWSTR,
        core::ptr::null_mut(),
    );
    hr = LoadImageFromPath(szOpenFileName, core::ptr::addr_of_mut!(g_pImage));
    bCanDel = (hr != HRESULT_FROM_WIN32!(ERROR_FILE_NOT_FOUND)
        && hr != HRESULT_FROM_WIN32!(ERROR_PATH_NOT_FOUND)) as BOOL;
    SendDlgItemMessageW(
        g_hMainWnd,
        (IDC_TOOLBAR as i32),
        TB_ENABLEBUTTON,
        (IDC_DELETE) as WPARAM,
        bCanDel as LPARAM,
    );
    if hr < 0 {
        DPRINT1!("GdipLoadImageFromStream() failed, %d\n", hr);
        Preview_pFreeImage(pData);
        Preview_UpdateTitle(pData, core::ptr::null_mut());
        return;
    }

    Anime_LoadInfo(core::ptr::addr_of_mut!((*pData).m_Anime));

    /* Reset zoom and redraw display */
    Preview_ResetZoom(pData);
    SHAddToRecentDocs(SHARD_PATHW, core::ptr::addr_of!(g_szFile) as LPCVOID);
    Preview_UpdateTitle(pData, core::ptr::addr_of!(g_szFile) as LPCWSTR);

    g_ImageId = g_ImageId.wrapping_add(1);
    EnableCommandIfVerbExists(
        g_ImageId,
        g_hMainWnd,
        IDC_PRINT,
        RUSTCONV_WSTR_DACCBBBCFACF.as_ptr(),
        core::ptr::addr_of!(g_szFile) as PCWSTR,
    );
    EnableCommandIfVerbExists(
        g_ImageId,
        g_hMainWnd,
        IDC_MODIFY,
        RUSTCONV_WSTR_FDF5BD4663B6.as_ptr(),
        core::ptr::addr_of!(g_szFile) as PCWSTR,
    );
}

unsafe extern "C" fn Preview_pLoadImageFromNode(pData: PPREVIEW_DATA, pNode: *mut SHIMGVW_FILENODE) {
    Preview_pLoadImage(
        pData,
        (if !pNode.is_null() {
            &raw mut (*pNode).FileName as *mut WCHAR
        } else {
            core::ptr::null_mut::<WCHAR>()
        }) as LPCWSTR,
    );
}

unsafe extern "C" fn Preview_pSaveImage(pData: PPREVIEW_DATA, pszFile: LPCWSTR) -> BOOL {
    let mut codecInfo: *mut ImageCodecInfo = core::ptr::null_mut();
    let mut rawFormat: GUID = core::mem::zeroed();
    let mut j: UINT;
    let mut num: UINT = 0;
    let mut nFilterIndex: UINT;
    let mut size: UINT = 0;
    let mut ret: BOOL = (FALSE) as BOOL;

    if g_pImage.is_null() {
        return (FALSE) as BOOL;
    }

    GdipGetImageEncodersSize(core::ptr::addr_of_mut!(num), core::ptr::addr_of_mut!(size));
    codecInfo = QuickAlloc((size) as SIZE_T, (FALSE) as BOOL) as *mut ImageCodecInfo;
    if codecInfo.is_null() {
        DPRINT1!("QuickAlloc() failed in pSaveImage()\n");
        return (FALSE) as BOOL;
    }
    GdipGetImageEncoders(num, size, codecInfo);

    GdipGetImageRawFormat(g_pImage, core::ptr::addr_of_mut!(rawFormat));
    if IsEqualGUID!(
        core::ptr::addr_of_mut!(rawFormat),
        core::ptr::addr_of!(ImageFormatMemoryBMP),
    ) != false
    {
        rawFormat = ImageFormatBMP;
    }

    nFilterIndex = 0;
    j = 0;
    while j < num {
        if IsEqualGUID!(
            core::ptr::addr_of_mut!(rawFormat),
            core::ptr::addr_of_mut!((*codecInfo.add(j as usize)).FormatID),
        ) != false
        {
            nFilterIndex = j + 1;
            break;
        }
        j += 1;
    }

    Anime_Pause(core::ptr::addr_of_mut!((*pData).m_Anime));

    let saveOk: bool = (nFilterIndex > 0)
        && (GdipSaveImageToFile(
            g_pImage,
            pszFile,
            core::ptr::addr_of_mut!(
                (*codecInfo.add((nFilterIndex - 1) as usize)).Clsid
            ),
            core::ptr::null_mut(),
        ) == Status_Ok);
    ret = saveOk as BOOL;
    if ret == 0 {
        DPRINT1!("GdipSaveImageToFile() failed\n");
    }

    Anime_Start(
        core::ptr::addr_of_mut!((*pData).m_Anime),
        0,
    );

    QuickFree(codecInfo as LPVOID);
    return ret;
}

unsafe extern "C" fn Preview_pSaveImageAs(pData: PPREVIEW_DATA) {
    let mut sfn: OPENFILENAMEW = core::mem::zeroed();
    let mut codecInfo: *mut ImageCodecInfo = core::ptr::null_mut();
    let mut szSaveFileName: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut szFilterMask: *mut WCHAR = core::ptr::null_mut();
    let mut rawFormat: GUID = core::mem::zeroed();
    let mut num: UINT = 0;
    let mut size: UINT = 0;
    let mut j: UINT = 0;
    let mut sizeRemain: size_t = 0;
    let mut c: *mut WCHAR = core::ptr::null_mut();
    let hwnd: HWND = (*pData).m_hwnd;

    if g_pImage.is_null() {
        return;
    }

    GdipGetImageEncodersSize(core::ptr::addr_of_mut!(num), core::ptr::addr_of_mut!(size));
    codecInfo = QuickAlloc(size as SIZE_T, (FALSE) as BOOL) as *mut ImageCodecInfo;
    if codecInfo.is_null() {
        DPRINT1!("QuickAlloc() failed in pSaveImageAs()\n");
        return;
    }

    GdipGetImageEncoders(num, size, codecInfo);

    GdipGetImageRawFormat(g_pImage, core::ptr::addr_of_mut!(rawFormat));
    if IsEqualGUID!(core::ptr::addr_of!(rawFormat), core::ptr::addr_of!(ImageFormatMemoryBMP)) != false {
        rawFormat = ImageFormatBMP;
    }

    sizeRemain = 0 as size_t;
    j = 0 as UINT;
    while j < num {
        // Every pair needs space for the Description, twice the Extensions, 1 char for the space, 2 for the braces and 2 for the NULL terminators.
        sizeRemain = sizeRemain + (((wcslen((*codecInfo.offset(j as isize)).FormatDescription as *const WCHAR) as size_t
            + (wcslen((*codecInfo.offset(j as isize)).FilenameExtension as *const WCHAR) as size_t * 2 as size_t)
            + 5 as size_t)
            * core::mem::size_of::<WCHAR>() as size_t)) as size_t;
        j = j + 1;
    }

    /* Add two more chars for the last terminator */
    sizeRemain += core::mem::size_of::<WCHAR>() as size_t * (2 as size_t);

    szFilterMask = QuickAlloc(sizeRemain as SIZE_T, (FALSE) as BOOL) as *mut WCHAR;
    if szFilterMask.is_null() {
        DPRINT1!("cannot allocate memory for filter mask in pSaveImageAs()");
        QuickFree(codecInfo as LPVOID);
        return;
    }

    ZeroMemory!(
        core::ptr::addr_of_mut!(szSaveFileName) as *mut WCHAR as *mut core::ffi::c_void,
        core::mem::size_of::<[WCHAR; (MAX_PATH) as _]>() as size_t,
    );
    ZeroMemory!(szFilterMask as *mut core::ffi::c_void, sizeRemain);
    ZeroMemory!(
        core::ptr::addr_of_mut!(sfn) as *mut core::ffi::c_void,
        core::mem::size_of::<OPENFILENAMEW>() as size_t,
    );
    sfn.lStructSize = core::mem::size_of::<OPENFILENAMEW>() as DWORD;
    sfn.hwndOwner = hwnd;
    sfn.lpstrFile = core::ptr::addr_of_mut!(szSaveFileName) as *mut WCHAR as LPWSTR;
    sfn.lpstrFilter = szFilterMask as LPCWSTR;
    sfn.nMaxFile = _countof!(szSaveFileName) as DWORD;
    sfn.Flags = (OFN_EXPLORER | OFN_OVERWRITEPROMPT | OFN_HIDEREADONLY) as DWORD;
    sfn.lpstrDefExt = RUSTCONV_WSTR_368075081DBB.as_ptr();

    c = szFilterMask;

    j = 0 as UINT;
    while j < num {
        StringCbPrintfExW!(
            c as STRSAFE_LPWSTR,
            sizeRemain,
            core::ptr::addr_of_mut!(c),
            core::ptr::addr_of_mut!(sizeRemain),
            0 as STRSAFE_DWORD,
            RUSTCONV_WSTR_0900FB226F72.as_ptr(),
            (*codecInfo.offset(j as isize)).FormatDescription,
            (*codecInfo.offset(j as isize)).FilenameExtension,
        );

        /* Skip the NULL character */
        c = c.offset(1);
        sizeRemain -= core::mem::size_of::<WCHAR>() as size_t;

        StringCbPrintfExW!(
            c as STRSAFE_LPWSTR,
            sizeRemain,
            core::ptr::addr_of_mut!(c),
            core::ptr::addr_of_mut!(sizeRemain),
            0 as STRSAFE_DWORD,
            RUSTCONV_WSTR_D217C45C6798.as_ptr(),
            (*codecInfo.offset(j as isize)).FilenameExtension,
        );

        /* Skip the NULL character */
        c = c.offset(1);
        sizeRemain -= core::mem::size_of::<WCHAR>() as size_t;

        if IsEqualGUID!(
            core::ptr::addr_of!(rawFormat),
            core::ptr::addr_of!((*codecInfo.offset(j as isize)).FormatID),
        ) != false
        {
            sfn.nFilterIndex = (j + 1 as UINT) as DWORD;
        }
        j = j + 1;
    }

    if GetSaveFileNameW(core::ptr::addr_of_mut!(sfn)) != 0 && sfn.nFilterIndex > 0 as DWORD {
        Anime_Pause(core::ptr::addr_of_mut!((*pData).m_Anime));

        if GdipSaveImageToFile(
            g_pImage,
            core::ptr::addr_of_mut!(szSaveFileName) as *mut WCHAR,
            core::ptr::addr_of!((*codecInfo.offset((sfn.nFilterIndex - 1 as DWORD) as isize)).Clsid),
            core::ptr::null(),
        ) != Status_Ok
        {
            DPRINT1!("GdipSaveImageToFile() failed\n");
        }

        Anime_Start(core::ptr::addr_of_mut!((*pData).m_Anime), 0 as DWORD);
    }

    QuickFree(szFilterMask as LPVOID);
    QuickFree(codecInfo as LPVOID);
}

unsafe extern "C" fn Preview_pPrintImage(pData: PPREVIEW_DATA) {
    ShellExecuteVerb(
        g_hMainWnd,
        RUSTCONV_WSTR_DACCBBBCFACF.as_ptr(),
        core::ptr::addr_of_mut!(g_szFile) as *mut WCHAR as PCWSTR,
        (FALSE) as BOOL,
    );
}

unsafe extern "C" fn Preview_UpdateUI(pData: PPREVIEW_DATA) {
    let bEnable: BOOL = (g_pImage != core::ptr::null_mut()) as BOOL;
    SendMessageW((*pData).m_hwndToolBar, TB_ENABLEBUTTON as UINT, IDC_SAVEAS as WPARAM, bEnable as LPARAM);
    // These will be validated and enabled later by EnableCommandIfVerbExists
    SendMessageW((*pData).m_hwndToolBar, TB_ENABLEBUTTON as UINT, IDC_PRINT as WPARAM, FALSE as LPARAM);
    SendMessageW((*pData).m_hwndToolBar, TB_ENABLEBUTTON as UINT, IDC_MODIFY as WPARAM, FALSE as LPARAM);
}

unsafe extern "C" fn Preview_UpdateImage(pData: PPREVIEW_DATA) {
    if Preview_IsMainWnd((*pData).m_hwnd) == 0 {
        Preview_ResetZoom(pData);
    }

    ZoomWnd_UpdateScroll(pData, (TRUE) as BOOL);
}

unsafe extern "C" fn Preview_LoadImage(pData: PPREVIEW_DATA, pNode: *mut SHIMGVW_FILENODE) {
    Preview_pLoadImageFromNode(pData, pNode);
    Preview_UpdateImage(pData);
    Preview_UpdateUI(pData);
}

unsafe extern "C" fn pBuildFileList(szFirstFile: LPCWSTR) -> *mut SHIMGVW_FILENODE {
    let mut hFindHandle: HANDLE = ::core::ptr::null_mut::<::core::ffi::c_void>();
    let mut extension: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut buffer: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut szSearchPath: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut szSearchMask: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut szFileTypes: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut findData: WIN32_FIND_DATAW = ::core::mem::zeroed::<WIN32_FIND_DATAW>();
    let mut currentNode: *mut SHIMGVW_FILENODE = ::core::ptr::null_mut::<SHIMGVW_FILENODE>();
    let mut root: *mut SHIMGVW_FILENODE = ::core::ptr::null_mut::<SHIMGVW_FILENODE>();
    let mut conductor: *mut SHIMGVW_FILENODE = ::core::ptr::null_mut::<SHIMGVW_FILENODE>();
    let mut codecInfo: *mut ImageCodecInfo = ::core::ptr::null_mut::<ImageCodecInfo>();
    let mut num: UINT = 0;
    let mut size: UINT = 0;
    let mut ExtraSize: UINT = 0;
    let mut j: UINT;

    let ExtraExtensions: PCWSTR = GetExtraExtensionsGdipList() as PCWSTR;
    let ExtraCount: UINT = (if *ExtraExtensions.offset(0 as isize) != 0 {
        1
    } else {
        0
    }) as UINT;
    if ExtraCount != 0 {
        ExtraSize = ExtraSize.wrapping_add(
            (::core::mem::size_of::<ImageCodecInfo>()
                .wrapping_add(
                    (wcslen(ExtraExtensions as *const wchar_t) as usize)
                        .wrapping_add(1 as usize)
                        .wrapping_mul(::core::mem::size_of::<WCHAR>()),
                )) as UINT,
        );
    }

    StringCbCopyW(
        &raw mut szSearchPath as *mut WCHAR,
        ::core::mem::size_of::<[WCHAR; (MAX_PATH) as _]>() as usize,
        szFirstFile,
    );
    PathRemoveFileSpecW(&raw mut szSearchPath as *mut WCHAR);

    GdipGetImageDecodersSize(&raw mut num, &raw mut size);
    codecInfo = QuickAlloc(
        size.wrapping_add(ExtraSize) as SIZE_T,
        (FALSE) as BOOL,
    ) as *mut ImageCodecInfo;
    if codecInfo.is_null() {
        DPRINT1!("QuickAlloc() failed in pLoadFileList()\n");
        return ::core::ptr::null_mut::<SHIMGVW_FILENODE>();
    }

    GdipGetImageDecoders(num, size, codecInfo);
    buffer = (codecInfo as usize)
        .wrapping_add(size as usize)
        .wrapping_add(
            (::core::mem::size_of::<ImageCodecInfo>() as usize).wrapping_mul(ExtraCount as usize),
        ) as *mut WCHAR;
    if ExtraCount != 0 {
        (*codecInfo.offset(num as isize)).FilenameExtension =
            wcscpy(buffer as *mut wchar_t, ExtraExtensions as *const wchar_t)
                as PWSTR;
    }
    num = num.wrapping_add(ExtraCount);

    root = QuickAlloc(
        ::core::mem::size_of::<SHIMGVW_FILENODE>() as SIZE_T,
        (FALSE) as BOOL,
    ) as *mut SHIMGVW_FILENODE;
    if root.is_null() {
        DPRINT1!("QuickAlloc() failed in pLoadFileList()\n");
        QuickFree(codecInfo as LPVOID);
        return ::core::ptr::null_mut::<SHIMGVW_FILENODE>();
    }

    conductor = root;

    j = 0;
    while j < num {
        StringCbCopyW(
            &raw mut szFileTypes as *mut WCHAR,
            ::core::mem::size_of::<[WCHAR; (MAX_PATH) as _]>() as usize,
            (*codecInfo.offset(j as isize)).FilenameExtension,
        );

        extension = wcstok(
            &raw mut szFileTypes as *mut wchar_t,
            RUSTCONV_WSTR_C53F1704ADF8.as_ptr(),
        ) as *mut WCHAR;
        while !extension.is_null() {
            PathCombineW(
                &raw mut szSearchMask as *mut WCHAR,
                &raw mut szSearchPath as *mut WCHAR,
                extension,
            );

            hFindHandle = FindFirstFileW(
                &raw mut szSearchMask as *mut WCHAR,
                &raw mut findData,
            );
            if hFindHandle != INVALID_HANDLE_VALUE {
                loop {
                    PathCombineW(
                        &raw mut (*conductor).FileName as *mut WCHAR,
                        &raw mut szSearchPath as *mut WCHAR,
                        &raw mut findData.cFileName as *mut WCHAR,
                    );

                    // compare the name of the requested file with the one currently found.
                    // if the name matches, the current node is returned by the function.
                    if _wcsicmp(
                        szFirstFile as *const wchar_t,
                        &raw mut (*conductor).FileName as *mut WCHAR,
                    ) == 0
                    {
                        currentNode = conductor;
                    }

                    (*conductor).Next = QuickAlloc(
                        ::core::mem::size_of::<SHIMGVW_FILENODE>() as SIZE_T,
                        (FALSE) as BOOL,
                    ) as *mut tagSHIMGVW_FILENODE;

                    // if QuickAlloc fails, make circular what we have and return it
                    if (*conductor).Next.is_null() {
                        DPRINT1!("QuickAlloc() failed in pLoadFileList()\n");

                        (*conductor).Next = root as *mut tagSHIMGVW_FILENODE;
                        (*root).Prev = conductor as *mut tagSHIMGVW_FILENODE;

                        FindClose(hFindHandle);
                        QuickFree(codecInfo as LPVOID);
                        return conductor;
                    }

                    (*(*conductor).Next).Prev = conductor as *mut tagSHIMGVW_FILENODE;
                    conductor = (*conductor).Next as *mut SHIMGVW_FILENODE;
                    if !(FindNextFileW(hFindHandle, &raw mut findData)
                        != 0)
                    {
                        break;
                    }
                }

                FindClose(hFindHandle);
            }

            extension = wcstok(
                ::core::ptr::null_mut::<wchar_t>(),
                RUSTCONV_WSTR_C53F1704ADF8.as_ptr(),
            ) as *mut WCHAR;
        }
        j = j.wrapping_add(1);
    }

    // we now have a node too much in the list. In case the requested file was not found,
    // we use this node to store the name of it, otherwise we free it.
    if currentNode.is_null() {
        StringCchCopyW(
            &raw mut (*conductor).FileName as *mut WCHAR,
            MAX_PATH as usize,
            szFirstFile,
        );
        currentNode = conductor;
    } else {
        conductor = (*conductor).Prev as *mut SHIMGVW_FILENODE;
        QuickFree((*conductor).Next as LPVOID);
    }

    // link the last node with the first one to make the list circular
    (*conductor).Next = root as *mut tagSHIMGVW_FILENODE;
    (*root).Prev = conductor as *mut tagSHIMGVW_FILENODE;
    conductor = currentNode;

    QuickFree(codecInfo as LPVOID);

    return conductor;
}

unsafe extern "C" fn pFreeFileList(mut root: *mut SHIMGVW_FILENODE) {
    let mut conductor: *mut SHIMGVW_FILENODE;
    if root.is_null() {
        return;
    }
    (*(*root).Prev).Next = core::ptr::null_mut();
    (*root).Prev = core::ptr::null_mut();
    while !root.is_null() {
        conductor = root;
        root = (*conductor).Next;
        QuickFree(conductor as LPVOID);
    }
}

unsafe extern "C" fn CreateCheckerBoardBrush() -> HBRUSH {
    static mut pattern: [CHAR; 233] = unsafe {
        ::core::mem::transmute::<
            [u8; 233],
            [CHAR; 233],
        >(
            *b"(\0\0\0\x10\0\0\0\x10\0\0\0\x01\0\x04\0\0\0\0\0\x80\0\0\0#.\0\0#.\0\0\x10\0\0\0\0\0\0\0\x99\x99\x99\0\xCC\xCC\xCC\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x11\x11\x11\x11\0\0\0\0\x11\x11\x11\x11\0\0\0\0\x11\x11\x11\x11\0\0\0\0\x11\x11\x11\x11\0\0\0\0\x11\x11\x11\x11\0\0\0\0\x11\x11\x11\x11\0\0\0\0\x11\x11\x11\x11\0\0\0\0\x11\x11\x11\x11\0\0\0\0\0\0\0\0\x11\x11\x11\x11\0\0\0\0\x11\x11\x11\x11\0\0\0\0\x11\x11\x11\x11\0\0\0\0\x11\x11\x11\x11\0\0\0\0\x11\x11\x11\x11\0\0\0\0\x11\x11\x11\x11\0\0\0\0\x11\x11\x11\x11\0\0\0\0\x11\x11\x11\x11\0",
        )
    };
    return CreateDIBPatternBrushPt(
        core::ptr::addr_of!(pattern) as *const CHAR as *const core::ffi::c_void,
        DIB_RGB_COLORS as UINT,
    );
}

unsafe extern "C" fn ZoomWnd_OnDraw(
    pData: PPREVIEW_DATA,
    hdc: HDC,
    prcPaint: LPRECT,
    prcClient: LPRECT,
) {
    let mut graphics: *mut GpGraphics = core::ptr::null_mut();
    let mut ZoomedWidth: INT = 0;
    let mut ZoomedHeight: INT = 0;
    let mut rect: RECT = core::mem::zeroed();
    let mut rcClient: RECT = *prcClient;
    let mut hdcMem: HDC = core::ptr::null_mut();
    let mut hBrush: HBRUSH = core::ptr::null_mut();
    let mut hPen: HPEN = core::ptr::null_mut();
    let mut hbrOld: HGDIOBJ = core::ptr::null_mut();
    let mut hbmOld: HGDIOBJ = core::ptr::null_mut();
    let mut hPenOld: HGDIOBJ = core::ptr::null_mut();
    let mut uFlags: UINT = 0;
    let mut hbmMem: HBITMAP = core::ptr::null_mut();
    let mut paintSize: SIZE = SIZE {
        cx: (*prcPaint).right - (*prcPaint).left,
        cy: (*prcPaint).bottom - (*prcPaint).top,
    };
    let mut color0: COLORREF = 0;
    let mut color1: COLORREF = 0;
    let mut imageAttributes: *mut GpImageAttributes = core::ptr::null_mut();

    /* We use a memory bitmap to reduce flickering */
    hdcMem = CreateCompatibleDC(hdc);
    hbmMem = CreateCompatibleBitmap(hdc, paintSize.cx, paintSize.cy);
    hbmOld = SelectObject(hdcMem, hbmMem as HGDIOBJ);

    /* Choose colors */
    if Preview_IsMainWnd((*pData).m_hwnd) != 0 {
        color0 = GetSysColor((COLOR_WINDOW as i32)) as COLORREF;
        color1 = GetSysColor((COLOR_WINDOWTEXT as i32)) as COLORREF;
    } else {
        color0 = RGB!(0, 0, 0);
        color1 = RGB!(255, 255, 255);
    }

    hBrush = CreateSolidBrush(color0);
    SetBkColor(hdcMem, color0);

    hPen = CreatePen((PS_SOLID as i32), 1, color1);
    SetTextColor(hdcMem, color1);

    /* Fill background */
    SetRect(
        core::ptr::addr_of_mut!(rect),
        0,
        0,
        paintSize.cx,
        paintSize.cy,
    );
    FillRect(hdcMem, core::ptr::addr_of_mut!(rect), hBrush);

    DeleteObject(hBrush as HGDIOBJ);

    if g_pImage.is_null() {
        let mut szText: [WCHAR; 128] = [0; 128];
        LoadStringW(
            g_hInstance,
            IDS_NOPREVIEW as UINT,
            szText.as_mut_ptr() as LPWSTR,
            (core::mem::size_of_val(&szText) / core::mem::size_of::<WCHAR>()) as INT,
        );

        SelectObject(hdcMem, GetStockFont!(DEFAULT_GUI_FONT) as HGDIOBJ);
        OffsetRect(core::ptr::addr_of_mut!(rcClient), -(*prcPaint).left, -(*prcPaint).top);
        DrawTextW(
            hdcMem,
            szText.as_mut_ptr() as LPCWSTR,
            -1,
            core::ptr::addr_of_mut!(rcClient),
            (DT_SINGLELINE | DT_CENTER | DT_VCENTER | DT_NOPREFIX) as UINT,
        );
    } else {
        let mut ImageWidth: UINT = 0;
        let mut ImageHeight: UINT = 0;

        GdipGetImageWidth(g_pImage, core::ptr::addr_of_mut!(ImageWidth));
        GdipGetImageHeight(g_pImage, core::ptr::addr_of_mut!(ImageHeight));

        ZoomedWidth = ImageWidth
            .wrapping_mul((*pData).m_nZoomPercents as UINT)
            .wrapping_div(100 as UINT) as INT;
        ZoomedHeight = ImageHeight
            .wrapping_mul((*pData).m_nZoomPercents as UINT)
            .wrapping_div(100 as UINT) as INT;

        GdipCreateFromHDC(hdcMem, core::ptr::addr_of_mut!(graphics));
        if graphics.is_null() {
            DPRINT1!("error: GdipCreateFromHDC\n");
            return;
        }

        GdipGetImageFlags(g_pImage, core::ptr::addr_of_mut!(uFlags));

        if (*pData).m_nZoomPercents % 100 == 0 {
            GdipSetInterpolationMode(graphics, InterpolationModeNearestNeighbor);
            GdipSetSmoothingMode(graphics, SmoothingModeNone);
        } else {
            GdipSetInterpolationMode(graphics, InterpolationModeHighQualityBilinear);
            GdipSetSmoothingMode(graphics, SmoothingModeHighQuality);
        }

        rect.left = (rcClient.right - ZoomedWidth) / 2;
        rect.top = (rcClient.bottom - ZoomedHeight) / 2;
        rect.right = rect.left + ZoomedWidth;
        rect.bottom = rect.top + ZoomedHeight;
        OffsetRect(
            core::ptr::addr_of_mut!(rect),
            -(*prcPaint).left - (*pData).m_xScrollOffset,
            -(*prcPaint).top - (*pData).m_yScrollOffset,
        );

        InflateRect(core::ptr::addr_of_mut!(rect), 1, 1); /* Add Rectangle() pen width */

        /* Draw a rectangle. Fill by checker board if necessary */
        if uFlags & (ImageFlagsHasAlpha as UINT | ImageFlagsHasTranslucent as UINT) != 0 {
            hbrOld = SelectObject(hdcMem, CreateCheckerBoardBrush() as HGDIOBJ);
        } else {
            hbrOld = SelectObject(hdcMem, GetStockBrush!(NULL_BRUSH) as HGDIOBJ);
        }
        hPenOld = SelectObject(hdcMem, hPen as HGDIOBJ);
        Rectangle(hdcMem, rect.left, rect.top, rect.right, rect.bottom);
        DeleteObject(SelectObject(hdcMem, hbrOld) as HGDIOBJ);
        DeleteObject(SelectObject(hdcMem, hPenOld) as HGDIOBJ);

        InflateRect(
            core::ptr::addr_of_mut!(rect),
            -1,
            -1,
        ); /* Subtract Rectangle() pen width */

        /* Image attributes are required to draw image correctly */
        GdipCreateImageAttributes(core::ptr::addr_of_mut!(imageAttributes));
        GdipSetImageAttributesWrapMode(
            imageAttributes,
            WrapModeTile,
            GetBkColor(hdcMem) as ARGB | 0xFF000000 as ARGB,
            (TRUE) as BOOL,
        );

        /* Draw image. -0.5f is used for interpolation */
        GdipDrawImageRectRect(
            graphics,
            g_pImage,
            rect.left as REAL,
            rect.top as REAL,
            (rect.right - rect.left) as REAL,
            (rect.bottom - rect.top) as REAL,
            -0.5f32,
            -0.5f32,
            ImageWidth as REAL,
            ImageHeight as REAL,
            UnitPixel,
            imageAttributes,
            None,
            core::ptr::null_mut(),
        );

        GdipDisposeImageAttributes(imageAttributes);
        GdipDeleteGraphics(graphics);
    }

    BitBlt(
        hdc,
        (*prcPaint).left,
        (*prcPaint).top,
        paintSize.cx,
        paintSize.cy,
        hdcMem,
        0 as INT,
        0 as INT,
        SRCCOPY as DWORD,
    );
    DeleteObject(SelectObject(hdcMem, hbmOld) as HGDIOBJ);
    DeleteDC(hdcMem);
}

unsafe extern "C" fn ZoomWnd_OnPaint(pData: PPREVIEW_DATA, hwnd: HWND) {
    let mut ps: PAINTSTRUCT = core::mem::zeroed();
    let mut hDC: HDC;
    let mut rcClient: RECT = core::mem::zeroed();

    hDC = BeginPaint(hwnd, core::ptr::addr_of_mut!(ps));
    if !hDC.is_null() {
        GetClientRect(hwnd, core::ptr::addr_of_mut!(rcClient));
        ZoomWnd_OnDraw(pData, hDC, core::ptr::addr_of_mut!(ps.rcPaint), core::ptr::addr_of_mut!(rcClient));
        EndPaint(hwnd, core::ptr::addr_of_mut!(ps));
    }
}

unsafe extern "C" fn ImageView_ResetSettings() {
    g_Settings.Maximized = (FALSE as i32);
    g_Settings.X = CW_USEDEFAULT;
    g_Settings.Y = CW_USEDEFAULT;
    g_Settings.Width = 520;
    g_Settings.Height = 400;
}

unsafe extern "C" fn ImageView_LoadSettings() -> BOOL {
    let mut hKey: HKEY = core::ptr::null_mut();
    let mut dwSize: DWORD = 0;
    let mut nError: LSTATUS = 0;

    nError = RegOpenKeyExW(
        HKEY_CURRENT_USER,
        RUSTCONV_WSTR_B5434A1815D8.as_ptr(),
        0,
        KEY_READ,
        core::ptr::addr_of_mut!(hKey),
    );
    if nError != (ERROR_SUCCESS as LSTATUS) {
        return (FALSE) as BOOL;
    }

    dwSize = core::mem::size_of::<SHIMGVW_SETTINGS>() as DWORD;
    nError = RegQueryValueExW(
        hKey,
        RUSTCONV_WSTR_FE9467C4B48F.as_ptr(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(g_Settings) as LPBYTE,
        core::ptr::addr_of_mut!(dwSize),
    );
    RegCloseKey(hKey);

    return ((nError == (ERROR_SUCCESS as LSTATUS))
        && (dwSize == core::mem::size_of::<SHIMGVW_SETTINGS>() as DWORD)) as BOOL;
}

unsafe extern "C" fn ImageView_SaveSettings() {
    let mut hKey: HKEY = core::ptr::null_mut();
    let mut nError: LSTATUS = 0;

    nError = RegCreateKeyExW(HKEY_CURRENT_USER, RUSTCONV_WSTR_B5434A1815D8.as_ptr(),
                             0, core::ptr::null_mut(), 0, KEY_WRITE, core::ptr::null_mut(), core::ptr::addr_of_mut!(hKey), core::ptr::null_mut());
    if nError != (ERROR_SUCCESS as LSTATUS) {
        return;
    }

    RegSetValueExW(hKey, RUSTCONV_WSTR_FE9467C4B48F.as_ptr(), 0, REG_BINARY, core::ptr::addr_of_mut!(g_Settings) as LPBYTE, core::mem::size_of::<SHIMGVW_SETTINGS>() as DWORD);
    RegCloseKey(hKey);
}

unsafe extern "C" fn Preview_CreateToolBar(pData: PPREVIEW_DATA) -> BOOL {
    let mut hwndToolBar: HWND;
    let mut hImageList: HIMAGELIST;
    let mut hOldImageList: HIMAGELIST;
    let mut style: DWORD = WS_CHILD as DWORD | WS_VISIBLE as DWORD | TBSTYLE_FLAT as DWORD | TBSTYLE_TOOLTIPS as DWORD;

    if Preview_IsMainWnd((*pData).m_hwnd) == 0 {
        return TRUE as BOOL; /* FIXME */
    }

    style |= CCS_BOTTOM as DWORD;
    hwndToolBar = CreateWindowExW(
        0 as DWORD,
        (TOOLBARCLASSNAMEW).as_ptr() as LPCWSTR,
        core::ptr::null::<WCHAR>(),
        style,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        (*pData).m_hwnd,
        IDC_TOOLBAR as HMENU,
        g_hInstance,
        core::ptr::null_mut(),
    );
    if hwndToolBar.is_null() {
        return FALSE as BOOL;
    }

    (*pData).m_hwndToolBar = hwndToolBar;

    SendMessageW(
        hwndToolBar,
        TB_BUTTONSTRUCTSIZE as UINT,
        core::mem::size_of::<TBBUTTON>() as WPARAM,
        0 as LPARAM,
    );
    SendMessageW(
        hwndToolBar,
        TB_SETEXTENDEDSTYLE as UINT,
        0 as WPARAM,
        TBSTYLE_EX_HIDECLIPPEDBUTTONS as LPARAM,
    );

    hImageList = ImageList_Create(
        TB_IMAGE_WIDTH as ::core::ffi::c_int,
        TB_IMAGE_HEIGHT as ::core::ffi::c_int,
        (ILC_MASK as UINT) | (ILC_COLOR24 as UINT),
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
    );
    if hImageList.is_null() {
        return FALSE as BOOL;
    }

    let mut n: UINT = 0 as UINT;
    while n < _countof!(s_ButtonConfig) as UINT {
        let mut hBitmap: HBITMAP = LoadBitmapW(
            g_hInstance,
            MAKEINTRESOURCEW!(s_ButtonConfig[n as usize].idb),
        );
        ImageList_AddMasked(
            hImageList,
            hBitmap,
            RGB!(
                255 as BYTE,
                255 as BYTE,
                255 as BYTE,
            ),
        );
        DeleteObject(hBitmap as HGDIOBJ);
        n = n.wrapping_add(1);
    }

    hOldImageList = SendMessageW(
        hwndToolBar,
        TB_SETIMAGELIST as UINT,
        0 as WPARAM,
        hImageList as LPARAM,
    ) as HIMAGELIST;
    ImageList_Destroy(hOldImageList);

    SendMessageW(
        hwndToolBar,
        TB_ADDBUTTONS as UINT,
        _countof!(s_Buttons) as WPARAM,
        core::ptr::addr_of!(s_Buttons) as *const TBBUTTON as LPARAM,
    );

    return TRUE as BOOL;
}

unsafe extern "C" fn Preview_EndSlideShow(hwnd: HWND) {
    if Preview_IsMainWnd(hwnd) != 0 {
        return;
    }

    KillTimer(hwnd, (SLIDESHOW_TIMER_ID) as UINT_PTR);
    ShowWindow(g_hMainWnd, (SW_SHOW as i32));
    ShowWindow(hwnd, (SW_HIDE as i32));
    Preview_ResetZoom(Preview_GetData(g_hMainWnd));
}

unsafe extern "C" fn GenerateSetCursor(hwnd: HWND, uMsg: UINT) {
    SendMessage(hwnd, WM_SETCURSOR, hwnd as WPARAM, (MAKELONG!(HTCLIENT, uMsg)) as LPARAM);
}

unsafe extern "C" fn ZoomWnd_StopHideCursor(pData: PPREVIEW_DATA) {
    (*pData).m_bHideCursor = (FALSE as i32);
    KillTimer((*pData).m_hwndZoom, (HIDECURSOR_TIMER_ID) as UINT_PTR);
}

unsafe extern "C" fn ZoomWnd_OnButtonDown(hwnd: HWND, uMsg: UINT, wParam: WPARAM, lParam: LPARAM) {
    let mut pData: PPREVIEW_DATA = Preview_GetData(hwnd);
    let mut hParent: HWND = GetParent(hwnd);
    if (uMsg == WM_LBUTTONDOWN) || (uMsg == WM_RBUTTONDOWN) {
        if Preview_IsMainWnd(hParent) == 0 {
            Preview_EndSlideShow(hParent);
        }
        return;
    }

    ZoomWnd_StopHideCursor(pData);
    (*pData).m_nMouseDownMsg = uMsg;
    (*pData).m_ptOrigin.x = GET_X_LPARAM!(lParam);
    (*pData).m_ptOrigin.y = GET_Y_LPARAM!(lParam);
    SetCapture(hwnd);
    SetCursor(LoadCursorW(
        g_hInstance,
        MAKEINTRESOURCEW!(IDC_HANDDRAG),
    ));
}

unsafe extern "C" fn ZoomWnd_OnMouseMove(hwnd: HWND, uMsg: UINT, wParam: WPARAM, lParam: LPARAM) {
    let pData: PPREVIEW_DATA = Preview_GetData(hwnd);
    let pt: POINT = POINT {
        x: GET_X_LPARAM!(lParam),
        y: GET_Y_LPARAM!(lParam),
    };

    if Preview_IsMainWnd((*pData).m_hwnd) == 0 {
        ZoomWnd_StopHideCursor(pData);
        if (*pData).m_nMouseDownMsg == 0 {
            SetTimer(
                hwnd,
                HIDECURSOR_TIMER_ID as UINT_PTR,
                HIDECURSOR_TIMER_TIMEOUT as UINT,
                None,
            );
        }
    }

    if (*pData).m_nMouseDownMsg == WM_MBUTTONDOWN as UINT {
        let x: INT = (GetScrollPos(hwnd, SB_HORZ as INT) - (pt.x - (*pData).m_ptOrigin.x)) as INT;
        let y: INT = (GetScrollPos(hwnd, SB_VERT as INT) - (pt.y - (*pData).m_ptOrigin.y)) as INT;
        SendMessageW(
            hwnd,
            WM_HSCROLL as UINT,
            MAKEWPARAM!(SB_THUMBPOSITION, x) as WPARAM,
            0 as LPARAM,
        );
        SendMessageW(
            hwnd,
            WM_VSCROLL as UINT,
            MAKEWPARAM!(SB_THUMBPOSITION, y) as WPARAM,
            0 as LPARAM,
        );
        (*pData).m_ptOrigin = pt;
    }
}

unsafe extern "C" fn ZoomWnd_OnSetCursor(
    hwnd: HWND,
    uMsg: UINT,
    wParam: WPARAM,
    lParam: LPARAM,
) -> BOOL {
    let mut pData: PPREVIEW_DATA = Preview_GetData(hwnd);
    if (*pData).m_nMouseDownMsg == WM_MBUTTONDOWN {
        SetCursor(LoadCursorW(
            g_hInstance,
            MAKEINTRESOURCEW!(IDC_HANDDRAG),
        ));
        return (TRUE) as BOOL;
    }
    if (*pData).m_bHideCursor != 0 {
        SetCursor(core::ptr::null_mut());
        return (TRUE) as BOOL;
    }
    return (FALSE) as BOOL;
}

unsafe extern "C" fn ZoomWnd_OnButtonUp(hwnd: HWND, uMsg: UINT, wParam: WPARAM, lParam: LPARAM) {
    let pData: PPREVIEW_DATA = Preview_GetData(hwnd);
    let wasdrag: BOOL = ((*pData).m_nMouseDownMsg == WM_MBUTTONDOWN as UINT) as BOOL;

    (*pData).m_nMouseDownMsg = 0 as UINT;
    if wasdrag != 0 {
        GenerateSetCursor(hwnd, uMsg); /* Reset to default cursor */
    }
    ReleaseCapture();

    if Preview_IsMainWnd((*pData).m_hwnd) == 0 {
        SetTimer(
            hwnd,
            HIDECURSOR_TIMER_ID as UINT_PTR,
            HIDECURSOR_TIMER_TIMEOUT as UINT,
            None,
        );
    }
}

unsafe extern "C" fn ZoomWnd_OnHVScroll(
    mut pData: PPREVIEW_DATA,
    mut hwnd: HWND,
    mut wParam: WPARAM,
    mut bVertical: BOOL,
) {
    let mut ImageWidth: UINT = 0;
    let mut ImageHeight: UINT = 0;
    let mut ZoomedWidth: UINT = 0;
    let mut ZoomedHeight: UINT = 0;
    let mut rcClient: RECT = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    let mut nBar: UINT = (if bVertical != 0 {
        SB_VERT
    } else {
        SB_HORZ
    }) as UINT;
    let mut si: SCROLLINFO = SCROLLINFO {
        cbSize: ::core::mem::size_of::<SCROLLINFO>() as UINT,
        fMask: SIF_ALL as UINT,
        nMin: 0,
        nMax: 0,
        nPage: 0,
        nPos: 0,
        nTrackPos: 0,
    };
    GetScrollInfo(hwnd, nBar as ::core::ffi::c_int, &raw mut si);
    if g_pImage.is_null() {
        return;
    }
    if bVertical != 0 {
        if GetWindowLongPtrW(hwnd, GWL_STYLE) as LONG_PTR
            & WS_VSCROLL as LONG_PTR
            == 0
        {
            return;
        }
    } else if GetWindowLongPtrW(hwnd, GWL_STYLE) as LONG_PTR
        & WS_HSCROLL as LONG_PTR
        == 0
    {
        return;
    }
    match (LOWORD!(wParam) as ::core::ffi::c_int) as u32 {
        SB_THUMBTRACK | SB_THUMBPOSITION => {
            si.nPos = HIWORD!(wParam) as SHORT as ::core::ffi::c_int;
        }
        SB_LINELEFT => {
            si.nPos -= 48 as ::core::ffi::c_int;
        }
        SB_LINERIGHT => {
            si.nPos += 48 as ::core::ffi::c_int;
        }
        SB_PAGELEFT => {
            si.nPos = (si.nPos as UINT).wrapping_sub(si.nPage) as ::core::ffi::c_int;
        }
        SB_PAGERIGHT => {
            si.nPos = (si.nPos as UINT).wrapping_add(si.nPage) as ::core::ffi::c_int;
        }
        _ => {}
    }
    si.fMask = SIF_POS as UINT;
    SetScrollInfo(
        hwnd,
        nBar as ::core::ffi::c_int,
        &raw mut si as LPCSCROLLINFO,
        TRUE as BOOL,
    );
    GetScrollInfo(hwnd, nBar as ::core::ffi::c_int, &raw mut si);

    GetClientRect(hwnd, &raw mut rcClient);

    if bVertical != 0 {
        GdipGetImageHeight(g_pImage, &raw mut ImageHeight);
        ZoomedHeight = ImageHeight
            .wrapping_mul((*pData).m_nZoomPercents as UINT)
            .wrapping_div(100 as UINT);
        (*pData).m_yScrollOffset = (si.nPos as ::core::ffi::c_ulong).wrapping_sub(
            (ZoomedHeight as ::core::ffi::c_ulong)
                .wrapping_sub(rcClient.bottom as ::core::ffi::c_ulong)
                .wrapping_div(2 as ::core::ffi::c_ulong),
        ) as INT;
    } else {
        GdipGetImageWidth(g_pImage, &raw mut ImageWidth);
        ZoomedWidth = ImageWidth
            .wrapping_mul((*pData).m_nZoomPercents as UINT)
            .wrapping_div(100 as UINT);
        (*pData).m_xScrollOffset = (si.nPos as ::core::ffi::c_ulong).wrapping_sub(
            (ZoomedWidth as ::core::ffi::c_ulong)
                .wrapping_sub(rcClient.right as ::core::ffi::c_ulong)
                .wrapping_div(2 as ::core::ffi::c_ulong),
        ) as INT;
    }

    InvalidateRect(hwnd, ::core::ptr::null::<RECT>(), TRUE as BOOL);
}

unsafe extern "C" fn ZoomWnd_OnMouseWheel(hwnd: HWND, x: INT, y: INT, zDelta: INT, fwKeys: UINT) {
    let pData: PPREVIEW_DATA = Preview_GetData(hwnd);
    if zDelta == 0 {
        return;
    }

    if (GetKeyState((VK_CONTROL as i32)) as INT) < 0 {
        Preview_ZoomInOrOut(pData, (zDelta > 0) as BOOL);
    } else if (GetKeyState((VK_SHIFT as i32)) as INT) < 0 {
        if zDelta > 0 {
            SendMessageW(hwnd, WM_HSCROLL, (SB_LINELEFT) as WPARAM, 0);
        } else {
            SendMessageW(hwnd, WM_HSCROLL, (SB_LINERIGHT) as WPARAM, 0);
        }
    } else {
        if zDelta > 0 {
            SendMessageW(hwnd, WM_VSCROLL, (SB_LINEUP) as WPARAM, 0);
        } else {
            SendMessageW(hwnd, WM_VSCROLL, (SB_LINEDOWN) as WPARAM, 0);
        }
    }
}

#[no_mangle]
pub unsafe extern "system" fn ZoomWndProc(hwnd: HWND, uMsg: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT {
    let mut pData: PPREVIEW_DATA = Preview_GetData(hwnd);
    match uMsg {
        WM_LBUTTONDOWN | WM_MBUTTONDOWN | WM_RBUTTONDOWN => {
            ZoomWnd_OnButtonDown(hwnd, uMsg, wParam, lParam);
        }
        WM_MOUSEMOVE => {
            ZoomWnd_OnMouseMove(hwnd, uMsg, wParam, lParam);
        }
        WM_SETCURSOR => {
            if ZoomWnd_OnSetCursor(hwnd, uMsg, wParam, lParam) == 0 {
                return DefWindowProcW(hwnd, uMsg, wParam, lParam);
            }
            ZoomWnd_OnButtonUp(hwnd, uMsg, wParam, lParam);
            return DefWindowProcW(hwnd, uMsg, wParam, lParam);
        }
        WM_LBUTTONUP | WM_MBUTTONUP | WM_RBUTTONUP => {
            ZoomWnd_OnButtonUp(hwnd, uMsg, wParam, lParam);
            return DefWindowProcW(hwnd, uMsg, wParam, lParam);
        }
        WM_LBUTTONDBLCLK => {
            if Preview_IsMainWnd((*pData).m_hwnd) != 0 {
                Preview_ToggleSlideShowEx(pData, (FALSE) as BOOL);
            }
        }
        WM_PAINT => {
            ZoomWnd_OnPaint(pData, hwnd);
        }
        WM_MOUSEWHEEL => {
            ZoomWnd_OnMouseWheel(
                hwnd,
                GET_X_LPARAM!(lParam),
                GET_Y_LPARAM!(lParam),
                (HIWORD!(wParam) as SHORT) as INT,
                LOWORD!(wParam) as UINT,
            );
        }
        WM_CONTEXTMENU => {
            if Preview_IsMainWnd((*pData).m_hwnd) != 0
                && *(core::ptr::addr_of_mut!(g_szFile) as *mut WCHAR) != 0
            {
                DoShellContextMenuOnFile(
                    hwnd,
                    core::ptr::addr_of_mut!(g_szFile) as *mut WCHAR as PCWSTR,
                    lParam,
                );
            }
        }
        WM_HSCROLL | WM_VSCROLL => {
            ZoomWnd_OnHVScroll(
                pData,
                hwnd,
                wParam,
                (uMsg == WM_VSCROLL) as BOOL,
            );
        }
        WM_TIMER => {
            if wParam == HIDECURSOR_TIMER_ID as WPARAM {
                ZoomWnd_StopHideCursor(pData);
                if IsWindowVisible(hwnd) != 0 {
                    (*pData).m_bHideCursor = (TRUE as i32);
                    GenerateSetCursor(hwnd, uMsg);
                }
            }
            if Anime_OnTimer(core::ptr::addr_of_mut!((*pData).m_Anime), wParam) != 0 {
                InvalidateRect(hwnd, core::ptr::null::<RECT>(), (FALSE) as BOOL);
            }
        }
        _ => {
            return DefWindowProcW(hwnd, uMsg, wParam, lParam);
        }
    }
    return 0 as LRESULT;
}

unsafe extern "C" fn Preview_OnCreate(mut hwnd: HWND, mut pCS: LPCREATESTRUCT) -> BOOL {
    let mut exstyle: DWORD = 0;
    let mut hwndZoom: HWND;
    let mut pData: PPREVIEW_DATA = QuickAlloc(
        core::mem::size_of::<PREVIEW_DATA>() as SIZE_T,
        (TRUE) as BOOL,
    ) as PPREVIEW_DATA;
    (*pData).m_hwnd = hwnd;
    SetWindowLongPtrW(hwnd, GWLP_USERDATA, pData as LONG_PTR);

    DragAcceptFiles(hwnd, (TRUE) as BOOL);

    if g_hMainWnd.is_null() {
        g_hMainWnd = hwnd;
        exstyle |= WS_EX_CLIENTEDGE;
    } else if g_hwndFullscreen.is_null() {
        g_hwndFullscreen = hwnd;
    } else {
        return (FALSE) as BOOL;
    }

    hwndZoom = CreateWindowExW(
        exstyle,
        (WC_ZOOM).as_ptr(),
        core::ptr::null::<WCHAR>(),
        (WS_CHILD | WS_VISIBLE) as DWORD,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        hwnd,
        core::ptr::null_mut::<HMENU__>(),
        g_hInstance,
        core::ptr::null_mut(),
    );
    if hwndZoom.is_null() {
        QuickFree(pData as LPVOID);
        return (FALSE) as BOOL;
    }

    (*pData).m_hwndZoom = hwndZoom;
    SetWindowLongPtrW(hwndZoom, GWLP_USERDATA, pData as LONG_PTR);
    Anime_SetTimerWnd(&raw mut (*pData).m_Anime, (*pData).m_hwndZoom);

    if Preview_CreateToolBar(pData) == 0 {
        QuickFree(pData as LPVOID);
        return (FALSE) as BOOL;
    }

    if !pCS.is_null() && !(*pCS).lpCreateParams.is_null() {
        let mut pszFileName: LPCWSTR = (*pCS).lpCreateParams as LPCWSTR;
        let mut szFile: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];

        /* Make sure the path has no quotes on it */
        StringCchCopyW(
            &raw mut szFile as STRSAFE_LPWSTR,
            (core::mem::size_of::<[WCHAR; (MAX_PATH) as _]>() as size_t)
                .wrapping_div(core::mem::size_of::<WCHAR>() as size_t),
            pszFileName as STRSAFE_LPCWSTR,
        );
        PathUnquoteSpacesW(&raw mut szFile as LPWSTR);

        g_pCurrentFile = pBuildFileList(&raw mut szFile as *mut WCHAR as LPCWSTR);
        Preview_LoadImage(pData, g_pCurrentFile);
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn Preview_OnMoveSize(hwnd: HWND) {
    let mut wp: WINDOWPLACEMENT = core::mem::zeroed();
    let mut prc: *mut RECT = core::ptr::null_mut();

    if IsIconic(hwnd) != 0 || Preview_IsMainWnd(hwnd) == 0 {
        return;
    }

    wp.length = core::mem::size_of::<WINDOWPLACEMENT>() as UINT;
    GetWindowPlacement(hwnd, core::ptr::addr_of_mut!(wp));

    /* Remember window position and size */
    prc = core::ptr::addr_of_mut!(wp.rcNormalPosition);
    g_Settings.X = (*prc).left as INT;
    g_Settings.Y = (*prc).top as INT;
    g_Settings.Width = ((*prc).right - (*prc).left) as INT;
    g_Settings.Height = ((*prc).bottom - (*prc).top) as INT;
    g_Settings.Maximized = IsZoomed(hwnd);
}

unsafe extern "C" fn Preview_OnSize(hwnd: HWND) {
    let mut rc: RECT = core::mem::zeroed();
    let mut rcClient: RECT = core::mem::zeroed();
    let pData: PPREVIEW_DATA = Preview_GetData(hwnd);
    let hToolBar: HWND = (*pData).m_hwndToolBar;
    let mut cx: INT;
    let mut cy: INT;

    /* We want 32-bit values. Don't use WM_SIZE lParam */
    GetClientRect(hwnd, core::ptr::addr_of_mut!(rcClient));
    cx = rcClient.right;
    cy = rcClient.bottom;

    if Preview_IsMainWnd((*pData).m_hwnd) != 0 {
        SendMessageW(hToolBar, TB_AUTOSIZE, 0, 0);
        GetWindowRect(hToolBar, core::ptr::addr_of_mut!(rc));

        MoveWindow((*pData).m_hwndZoom, 0, 0, cx, cy - (rc.bottom - rc.top), (TRUE) as BOOL);

        if (*pData).m_nZoomPercents > 100 {
            ZoomWnd_UpdateScroll(pData, (FALSE) as BOOL);
        } else if IsIconic(hwnd) == 0 { /* Is it not minimized? */
            Preview_ResetZoom(pData);
        }

        Preview_OnMoveSize(hwnd);
    } else {
        MoveWindow((*pData).m_hwndZoom, 0, 0, cx, cy, (TRUE) as BOOL);
    }
}

unsafe extern "C" fn Preview_Delete(pData: PPREVIEW_DATA) {
    let mut szCurFile: [WCHAR; (MAX_PATH + 1) as _] = [0; (MAX_PATH + 1) as _];
    let mut szNextFile: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut FileOp: SHFILEOPSTRUCTW = SHFILEOPSTRUCTW {
        hwnd: (*pData).m_hwnd,
        wFunc: FO_DELETE as UINT,
        pFrom: core::ptr::null::<WCHAR>(),
        pTo: core::ptr::null::<WCHAR>(),
        fFlags: 0,
        fAnyOperationsAborted: 0,
        hNameMappings: core::ptr::null_mut(),
        lpszProgressTitle: core::ptr::null::<WCHAR>(),
    };
    let mut error: UINT;

    /* FileOp.pFrom must be double-null-terminated */
    GetFullPathNameW(
        core::ptr::addr_of_mut!(g_szFile) as LPCWSTR,
        (_countof!(szCurFile) - 1) as DWORD,
        core::ptr::addr_of_mut!(szCurFile) as LPWSTR,
        core::ptr::null_mut(),
    );
    szCurFile[(_countof!(szCurFile) - 2) as usize] = UNICODE_NULL; /* Avoid buffer overrun */
    szCurFile[(lstrlenW(core::ptr::addr_of_mut!(szCurFile) as LPCWSTR) + 1) as usize] = UNICODE_NULL;

    szNextFile[0 as usize] = UNICODE_NULL;
    if !g_pCurrentFile.is_null() {
        GetFullPathNameW(
            addr_of_mut!((*(*g_pCurrentFile).Next).FileName) as LPCWSTR,
            _countof!(szNextFile) as DWORD,
            core::ptr::addr_of_mut!(szNextFile) as LPWSTR,
            core::ptr::null_mut(),
        );
        szNextFile[(_countof!(szNextFile) - 1) as usize] = UNICODE_NULL; /* Avoid buffer overrun */
    }

    /* Confirm file deletion and delete if allowed */
    FileOp.pFrom = core::ptr::addr_of_mut!(szCurFile) as LPCWSTR;
    FileOp.fFlags = (if (GetKeyState((VK_SHIFT as i32)) as i32) < 0 {
        0
    } else {
        FOF_ALLOWUNDO
    }) as FILEOP_FLAGS;
    error = (if g_szFile[0 as usize] != 0 {
        SHFileOperationW(core::ptr::addr_of_mut!(FileOp)) as UINT
    } else {
        ERROR_FILE_NOT_FOUND as UINT
    }) as UINT;
    if error != 0 {
        return;
    }

    /* Reload the file list and go next file */
    pFreeFileList(g_pCurrentFile);
    g_pCurrentFile = pBuildFileList(core::ptr::addr_of_mut!(szNextFile) as LPCWSTR);
    Preview_LoadImage(pData, g_pCurrentFile);
}

unsafe extern "C" fn Preview_Edit(hwnd: HWND) {
    let pData: PPREVIEW_DATA = Preview_GetData(g_hMainWnd);
    ShellExecuteVerb((*pData).m_hwnd, RUSTCONV_WSTR_FDF5BD4663B6.as_ptr() as PCWSTR, core::ptr::addr_of_mut!(g_szFile) as *mut WCHAR as PCWSTR, (TRUE) as BOOL);
}

unsafe extern "C" fn Preview_ToggleSlideShowEx(pData: PPREVIEW_DATA, StartTimer: BOOL) {
    if IsWindow(g_hwndFullscreen) == 0 {
        let mut style: DWORD = WS_POPUP | WS_CLIPSIBLINGS;
        let mut exstyle: DWORD = WS_EX_TOPMOST;
        let mut szTitle: [WCHAR; 256] = [0; 256];
        LoadStringW(
            g_hInstance,
            IDS_APPTITLE,
            szTitle.as_mut_ptr(),
            (_countof!(szTitle)) as i32,
        );
        g_hwndFullscreen = CreateWindowExW(
            exstyle,
            (WC_PREVIEW).as_ptr(),
            szTitle.as_mut_ptr(),
            style,
            0,
            0,
            0,
            0,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            g_hInstance,
            core::ptr::null_mut(),
        );
    }

    if IsWindowVisible(g_hwndFullscreen) != 0 {
        Preview_EndSlideShow(g_hwndFullscreen);
    } else {
        let pSlideData: PPREVIEW_DATA = Preview_GetData(g_hwndFullscreen);
        (*pSlideData).m_nTimerInterval = if StartTimer != 0 {
            SLIDESHOW_TIMER_INTERVAL
        } else {
            0
        };
        ShowWindow(g_hwndFullscreen, (SW_SHOWMAXIMIZED as i32));
        ShowWindow(g_hMainWnd, (SW_HIDE as i32));
        Preview_ResetZoom(pSlideData);
        Preview_RestartTimer(g_hwndFullscreen);
        PostMessage(
            (*pSlideData).m_hwndZoom,
            WM_MOUSEMOVE,
            0,
            0,
        ); // Start hide cursor
    }
}

unsafe extern "C" fn Preview_ToggleSlideShow(pData: PPREVIEW_DATA) {
    Preview_ToggleSlideShowEx(pData, (TRUE) as BOOL);
}

unsafe extern "C" fn Preview_GoNextPic(mut pData: PPREVIEW_DATA, mut bNext: BOOL) {
    Preview_RestartTimer((*pData).m_hwnd);
    if !g_pCurrentFile.is_null() {
        if bNext != 0 {
            g_pCurrentFile = (*g_pCurrentFile).Next as *mut SHIMGVW_FILENODE;
        } else {
            g_pCurrentFile = (*g_pCurrentFile).Prev as *mut SHIMGVW_FILENODE;
        }
        Preview_LoadImage(pData, g_pCurrentFile);
    }
}

unsafe extern "C" fn IsCommandEnabled(nCmdId: UINT) -> HRESULT {
    let hToolbar: HWND = GetDlgItem(g_hMainWnd, IDC_TOOLBAR as c_int);
    let ok: LRESULT = SendMessageW(
        hToolbar,
        TB_ISBUTTONENABLED as UINT,
        nCmdId as WPARAM,
        0 as LPARAM,
    );
    return if ok != 0 {
        S_OK
    } else if SendMessageW(
        hToolbar,
        TB_COMMANDTOINDEX as UINT,
        nCmdId as WPARAM,
        0 as LPARAM,
    ) != -(1 as LRESULT)
    {
        S_FALSE
    } else {
        E_FAIL
    };
}

unsafe extern "C" fn Preview_OnCommand(hwnd: HWND, wParam: WPARAM, lParam: LPARAM) {
    let pData: PPREVIEW_DATA = Preview_GetData(hwnd);
    let nCommandID: UINT = LOWORD!(wParam) as UINT;
    if (HIWORD!(wParam) == 0 || lParam == 0) && IsCommandEnabled(nCommandID) == S_FALSE
    {
        MessageBeep(MB_ICONWARNING);
        return;
    }

    match nCommandID {
        IDC_PREV_PIC => {
            Preview_GoNextPic(pData, (FALSE) as BOOL);
        }
        IDC_NEXT_PIC => {
            Preview_GoNextPic(pData, (TRUE) as BOOL);
        }
        IDC_BEST_FIT => {
            Preview_ResetZoom(pData);
        }
        IDC_REAL_SIZE => {
            Preview_UpdateZoom(pData, 100, (TRUE) as BOOL, (FALSE) as BOOL);
        }
        IDC_SLIDE_SHOW => {
            Preview_ToggleSlideShow(pData);
        }
        IDC_ZOOM_IN => {
            Preview_ZoomInOrOut(pData, (TRUE) as BOOL);
        }
        IDC_ZOOM_OUT => {
            Preview_ZoomInOrOut(pData, (FALSE) as BOOL);
        }
        IDC_ENDSLIDESHOW => {
            Preview_EndSlideShow(hwnd);
        }
        IDC_TOGGLEFULLSCREEN => {
            Preview_ToggleSlideShowEx(pData, (FALSE) as BOOL);
        }
        IDC_INCTIMER | IDC_DECTIMER => {
            Preview_ChangeSlideShowTimer(pData, (nCommandID == IDC_INCTIMER) as ::core::ffi::c_int);
        }
        _ => {}
    }

    if Preview_IsMainWnd(hwnd) == 0 {
        return;
    }

    // The following commands are for main window only:
    match nCommandID {
        IDC_SAVEAS => {
            Preview_pSaveImageAs(pData);
        }
        IDC_PRINT => {
            Preview_pPrintImage(pData);
        }
        IDC_ROT_CLOCKW => {
            if !g_pImage.is_null() {
                GdipImageRotateFlip(g_pImage, Rotate270FlipNone);
                Preview_UpdateImage(pData);
            }
        }
        IDC_ROT_COUNCW => {
            if !g_pImage.is_null() {
                GdipImageRotateFlip(g_pImage, Rotate90FlipNone);
                Preview_UpdateImage(pData);
            }
        }
        IDC_ROT_CWSAVE => {
            if !g_pImage.is_null() {
                GdipImageRotateFlip(g_pImage, Rotate270FlipNone);
                Preview_pSaveImage(pData, core::ptr::addr_of_mut!(g_szFile) as *mut WCHAR as LPCWSTR);
                Preview_UpdateImage(pData);
            }
        }
        IDC_ROT_CCWSAVE => {
            if !g_pImage.is_null() {
                GdipImageRotateFlip(g_pImage, Rotate90FlipNone);
                Preview_pSaveImage(pData, core::ptr::addr_of_mut!(g_szFile) as *mut WCHAR as LPCWSTR);
                Preview_UpdateImage(pData);
            }
        }
        IDC_DELETE => {
            Preview_Delete(pData);
        }
        IDC_MODIFY => {
            Preview_Edit(hwnd);
        }
        IDC_HELP_TOC => {
            DisplayHelp(hwnd);
        }
        _ => {}
    }
}

unsafe extern "C" fn Preview_OnNotify(hwnd: HWND, pnmhdr: LPNMHDR) -> LRESULT {
    match ((*pnmhdr).code) as i32 {
        TTN_GETDISPINFOW => {
            let lpttt: LPTOOLTIPTEXTW = pnmhdr as LPTOOLTIPTEXTW;
            (*lpttt).hinst = g_hInstance;
            (*lpttt).lpszText = MAKEINTRESOURCEW!(
                s_ButtonConfig[(*lpttt).hdr.idFrom.wrapping_sub(IDC_TOOL_BASE as UINT_PTR) as usize].ids as WORD,
            ) as LPWSTR;
            // break;
        }
        _ => {}
    }
    return 0 as LRESULT;
}

unsafe extern "C" fn Preview_OnDestroy(hwnd: HWND) {
    let pData: PPREVIEW_DATA = Preview_GetData(hwnd);

    KillTimer(hwnd, (SLIDESHOW_TIMER_ID) as UINT_PTR);
    KillTimer(hwnd, (HIDECURSOR_TIMER_ID) as UINT_PTR);

    pFreeFileList(g_pCurrentFile);
    g_pCurrentFile = core::ptr::null_mut();

    Preview_pFreeImage(pData);

    SetWindowLongPtrW((*pData).m_hwndZoom, GWLP_USERDATA, 0);
    DestroyWindow((*pData).m_hwndZoom);
    (*pData).m_hwndZoom = core::ptr::null_mut();

    DestroyWindow((*pData).m_hwndToolBar);
    (*pData).m_hwndToolBar = core::ptr::null_mut();

    SetWindowLongPtrW((*pData).m_hwnd, GWLP_USERDATA, 0);
    QuickFree(pData as LPVOID);

    PostQuitMessage(0);
}

unsafe extern "C" fn Preview_OnDropFiles(hwnd: HWND, hDrop: HDROP) {
    let mut szFile: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let pData: PPREVIEW_DATA = Preview_GetData(hwnd);

    DragQueryFileW(hDrop, 0 as UINT, addr_of_mut!(szFile) as LPWSTR, _countof!(szFile) as UINT);

    pFreeFileList(g_pCurrentFile);
    g_pCurrentFile = pBuildFileList(addr_of_mut!(szFile) as *mut WCHAR as LPCWSTR);
    Preview_LoadImage(pData, g_pCurrentFile);

    DragFinish(hDrop);
}

#[no_mangle]
pub unsafe extern "system" fn PreviewWndProc(hwnd: HWND, uMsg: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT {
    match uMsg {
        WM_CREATE => {
            if Preview_OnCreate(hwnd, lParam as LPCREATESTRUCT) == 0 {
                return -1 as LRESULT;
            }
        }
        WM_COMMAND => {
            Preview_OnCommand(hwnd, wParam, lParam);
        }
        WM_NOTIFY => {
            return Preview_OnNotify(hwnd, lParam as LPNMHDR);
        }
        WM_GETMINMAXINFO => {
            let pMMI: *mut MINMAXINFO = lParam as *mut MINMAXINFO;
            (*pMMI).ptMinTrackSize.x = 350 as LONG;
            (*pMMI).ptMinTrackSize.y = 290 as LONG;
        }
        WM_MOVE => {
            Preview_OnMoveSize(hwnd);
        }
        WM_SIZE => {
            Preview_OnSize(hwnd);
        }
        WM_DROPFILES => {
            Preview_OnDropFiles(hwnd, wParam as HDROP);
        }
        WM_SYSCOLORCHANGE => {
            let pData: PPREVIEW_DATA = Preview_GetData(hwnd);
            InvalidateRect((*pData).m_hwnd, core::ptr::null_mut(), TRUE as BOOL);
            InvalidateRect((*pData).m_hwndZoom, core::ptr::null_mut(), TRUE as BOOL);
        }
        WM_DESTROY => {
            Preview_OnDestroy(hwnd);
        }
        WM_CONTEXTMENU => {
            let pData: PPREVIEW_DATA = Preview_GetData(hwnd);
            if lParam as ::core::ffi::c_int == -1 {
                return ZoomWndProc((*pData).m_hwndZoom, uMsg, wParam, lParam);
            }
        }
        WM_TIMER => {
            if wParam == SLIDESHOW_TIMER_ID as WPARAM {
                let pData: PPREVIEW_DATA = Preview_GetData(hwnd);
                Preview_GoNextPic(pData, TRUE as BOOL);
            }
        }
        WM_UPDATECOMMANDSTATE => {
            let pData: PPREVIEW_DATA = Preview_GetData(g_hMainWnd);
            if g_ImageId as LPARAM == lParam {
                SendMessage(
                    (*pData).m_hwndToolBar,
                    TB_ENABLEBUTTON as UINT,
                    LOWORD!(wParam) as WPARAM,
                    HIWORD!(wParam) as LPARAM,
                );
            }
        }
        _ => {
            return DefWindowProcW(hwnd, uMsg, wParam, lParam);
        }
    }

    return 0 as LRESULT;
}
#[no_mangle]
pub unsafe extern "C" fn ImageView_Main(hwnd: HWND, szFileName: LPCWSTR) -> LONG {
    let mut gdiplusStartupInput: GdiplusStartupInput = core::mem::zeroed();
    let mut gdiplusToken: ULONG_PTR = 0;
    let mut WndClass: WNDCLASSW = core::mem::zeroed();
    let mut szTitle: [WCHAR; 256] = [0; 256];
    let mut hMainWnd: HWND = core::ptr::null_mut();
    let mut msg: MSG = core::mem::zeroed();
    let mut hAccel: HACCEL = core::ptr::null_mut();
    let mut hrCoInit: HRESULT;
    let mut Icc: INITCOMMONCONTROLSEX = INITCOMMONCONTROLSEX {
        dwSize: core::mem::size_of::<INITCOMMONCONTROLSEX>() as DWORD,
        dwICC: ICC_WIN95_CLASSES as DWORD,
    };
    g_szFile[0 as usize] = UNICODE_NULL as WCHAR;

    InitCommonControlsEx(core::ptr::addr_of_mut!(Icc));
    SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_ABOVE_NORMAL as ::core::ffi::c_int); // Give UI higher priority than background threads

    /* Initialize COM */
    hrCoInit = OleInitialize(core::ptr::null_mut());
    if hrCoInit < 0 as HRESULT {
        DPRINT1!("Warning, OleInitialize failed with code=%08X\n", hrCoInit as ::core::ffi::c_int);
    }

    if ImageView_LoadSettings() == 0 {
        ImageView_ResetSettings();
    }

    /* Initialize GDI+ */
    ZeroMemory!(
        core::ptr::addr_of_mut!(gdiplusStartupInput) as *mut ::core::ffi::c_void,
        core::mem::size_of::<GdiplusStartupInput>(),
    );
    gdiplusStartupInput.GdiplusVersion = 1 as UINT32;
    GdiplusStartup(
        core::ptr::addr_of_mut!(gdiplusToken),
        core::ptr::addr_of_mut!(gdiplusStartupInput),
        core::ptr::null_mut(),
    );

    /* Register window classes */
    ZeroMemory!(
        core::ptr::addr_of_mut!(WndClass) as *mut ::core::ffi::c_void,
        core::mem::size_of::<WNDCLASSW>(),
    );
    WndClass.lpszClassName = (WC_PREVIEW).as_ptr() as LPCWSTR;
    WndClass.lpfnWndProc =
        Some(PreviewWndProc);
    WndClass.hInstance = g_hInstance;
    WndClass.style = (CS_HREDRAW | CS_VREDRAW) as UINT;
    WndClass.hIcon = LoadIconW(
        g_hInstance,
        MAKEINTRESOURCEW!(IDI_APP_ICON) as LPCWSTR,
    );
    WndClass.hCursor = LoadCursorW(
        core::ptr::null_mut(),
        (IDC_ARROW as usize) as LPCWSTR,
    );
    WndClass.hbrBackground = GetStockBrush!(NULL_BRUSH) as HBRUSH; /* less flicker */
    if RegisterClassW(core::ptr::addr_of_mut!(WndClass)) == 0 {
        return -(1 as LONG);
    }
    WndClass.lpszClassName = (WC_ZOOM).as_ptr() as LPCWSTR;
    WndClass.lpfnWndProc =
        Some(ZoomWndProc);
    WndClass.style = (CS_HREDRAW | CS_VREDRAW | CS_DBLCLKS) as UINT;
    WndClass.hbrBackground = GetStockBrush!(NULL_BRUSH) as HBRUSH; /* less flicker */
    if RegisterClassW(core::ptr::addr_of_mut!(WndClass)) == 0 {
        return -(1 as LONG);
    }

    /* Create the main window */
    LoadStringW(
        g_hInstance,
        IDS_APPTITLE as UINT,
        core::ptr::addr_of_mut!(szTitle) as *mut WCHAR as LPWSTR,
        _countof!(szTitle) as ::core::ffi::c_int,
    );
    hMainWnd = CreateWindowExW(
        WS_EX_WINDOWEDGE as DWORD,
        (WC_PREVIEW).as_ptr() as LPCWSTR,
        core::ptr::addr_of_mut!(szTitle) as *mut WCHAR as LPCWSTR,
        (WS_OVERLAPPEDWINDOW | WS_CLIPSIBLINGS) as DWORD,
        g_Settings.X as ::core::ffi::c_int,
        g_Settings.Y as ::core::ffi::c_int,
        g_Settings.Width as ::core::ffi::c_int,
        g_Settings.Height as ::core::ffi::c_int,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        g_hInstance,
        szFileName as LPVOID,
    );

    /* Create accelerator table for keystrokes */
    hAccel = LoadAcceleratorsW(
        g_hInstance,
        MAKEINTRESOURCEW!(IDR_ACCELERATOR) as LPCWSTR,
    );

    /* Show the main window now */
    if g_Settings.Maximized != 0 {
        ShowWindow(hMainWnd, SW_SHOWMAXIMIZED as ::core::ffi::c_int);
    } else {
        ShowWindow(hMainWnd, SW_SHOWNORMAL as ::core::ffi::c_int);
    }

    UpdateWindow(hMainWnd);

    /* Message Loop */
    while GetMessageW(
        core::ptr::addr_of_mut!(msg),
        core::ptr::null_mut(),
        0 as UINT,
        0 as UINT,
    ) > 0 as ::core::ffi::c_int
    {
        let hwndFull: HWND = g_hwndFullscreen;
        if IsWindowVisible(hwndFull) != 0
            && TranslateAcceleratorW(hwndFull, hAccel, core::ptr::addr_of_mut!(msg)) != 0
        {
            continue;
        }
        if TranslateAcceleratorW(hMainWnd, hAccel, core::ptr::addr_of_mut!(msg)) != 0 {
            continue;
        }

        TranslateMessage(core::ptr::addr_of_mut!(msg));
        DispatchMessageW(core::ptr::addr_of_mut!(msg));
    }

    /* Destroy accelerator table */
    DestroyAcceleratorTable(hAccel);

    ImageView_SaveSettings();

    GdiplusShutdown(gdiplusToken);

    /* Release COM resources */
    if hrCoInit >= 0 as HRESULT {
        OleUninitialize();
    }

    return 0 as LONG;
}

#[no_mangle]
pub unsafe extern "system" fn ImageView_FullscreenW(hwnd: HWND, hInst: HINSTANCE, path: LPCWSTR, nShow: core::ffi::c_int) {
    ImageView_Main(hwnd, path);
}

#[no_mangle]
pub unsafe extern "system" fn ImageView_Fullscreen(hwnd: HWND, hInst: HINSTANCE, path: LPCWSTR, nShow: i32) {
    ImageView_Main(hwnd, path);
}

#[no_mangle]
pub unsafe extern "system" fn ImageView_FullscreenA(hwnd: HWND, hInst: HINSTANCE, path: LPCSTR, nShow: i32) {
    let mut szFile: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];

    if MultiByteToWideChar(CP_ACP as UINT, 0 as DWORD, path, -1, szFile.as_mut_ptr(), _countof!(szFile) as i32) != 0
    {
        ImageView_Main(hwnd, szFile.as_ptr());
    }
}

#[no_mangle]
pub unsafe extern "system" fn ImageView_PrintTo(
    hwnd: HWND,
    hInst: HINSTANCE,
    path: LPCWSTR,
    nShow: i32,
) {
    // DPRINT("ImageView_PrintTo() not implemented\n");
}

#[no_mangle]
pub unsafe extern "system" fn ImageView_PrintToA(
    hwnd: HWND,
    hInst: HINSTANCE,
    path: LPCSTR,
    nShow: i32,
) {
    // DPRINT("ImageView_PrintToA() not implemented\n");
}

#[no_mangle]
pub unsafe extern "system" fn ImageView_PrintToW(
    hwnd: HWND,
    hInst: HINSTANCE,
    path: LPCWSTR,
    nShow: i32,
) {
    // DPRINT("ImageView_PrintToW() not implemented\n");
}

#[no_mangle]
pub unsafe extern "system" fn DllMain(
    hinstDLL: HINSTANCE,
    dwReason: DWORD,
    lpvReserved: LPVOID,
) -> BOOL {
    match dwReason {
        DLL_PROCESS_ATTACH => {
            g_hInstance = hinstDLL;
        }
        _ => {}
    }

    return (TRUE) as BOOL;
}
