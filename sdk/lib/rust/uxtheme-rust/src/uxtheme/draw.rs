// rustconv-assembly: whole-tu
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_88A26420BF90: [u16; 13] = [
    0x0063u16, 0x006F, 0x006D, 0x0063, 0x0074, 0x006C, 0x0033, 0x0032, 0x002E, 0x0064,
    0x006C, 0x006C, 0x0000,
];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_13 {
    pub themeProp: ::core::ffi::c_int,
    pub sysColor: ::core::ffi::c_int,
}

static mut EdgeColorMap: [C2RustUnnamed_13; 7] = [
    C2RustUnnamed_13 {
        themeProp: TMT_EDGELIGHTCOLOR as ::core::ffi::c_int,
        sysColor: (COLOR_3DLIGHT as i32),
    },
    C2RustUnnamed_13 {
        themeProp: TMT_EDGEHIGHLIGHTCOLOR as ::core::ffi::c_int,
        sysColor: (COLOR_BTNHIGHLIGHT as i32),
    },
    C2RustUnnamed_13 {
        themeProp: TMT_EDGESHADOWCOLOR as ::core::ffi::c_int,
        sysColor: (COLOR_BTNSHADOW as i32),
    },
    C2RustUnnamed_13 {
        themeProp: TMT_EDGEDKSHADOWCOLOR as ::core::ffi::c_int,
        sysColor: (COLOR_3DDKSHADOW as i32),
    },
    C2RustUnnamed_13 {
        themeProp: TMT_EDGEFILLCOLOR as ::core::ffi::c_int,
        sysColor: (COLOR_BTNFACE as i32),
    },
    C2RustUnnamed_13 {
        themeProp: -(1 as ::core::ffi::c_int),
        sysColor: (COLOR_WINDOW as i32),
    },
    C2RustUnnamed_13 {
        themeProp: -(1 as ::core::ffi::c_int),
        sysColor: (COLOR_WINDOWFRAME as i32),
    },
];

static mut LTInnerNormal: [::core::ffi::c_schar; 16] = [
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    EDGE_HIGHLIGHT as ::core::ffi::c_int as ::core::ffi::c_schar,
    EDGE_HIGHLIGHT as ::core::ffi::c_int as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    EDGE_DARKSHADOW as ::core::ffi::c_int as ::core::ffi::c_schar,
    EDGE_DARKSHADOW as ::core::ffi::c_int as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
];

static mut LTOuterNormal: [::core::ffi::c_schar; 16] = [
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    EDGE_LIGHT as ::core::ffi::c_int as ::core::ffi::c_schar,
    EDGE_SHADOW as ::core::ffi::c_int as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    EDGE_HIGHLIGHT as ::core::ffi::c_int as ::core::ffi::c_schar,
    EDGE_LIGHT as ::core::ffi::c_int as ::core::ffi::c_schar,
    EDGE_SHADOW as ::core::ffi::c_int as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    EDGE_DARKSHADOW as ::core::ffi::c_int as ::core::ffi::c_schar,
    EDGE_LIGHT as ::core::ffi::c_int as ::core::ffi::c_schar,
    EDGE_SHADOW as ::core::ffi::c_int as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    EDGE_LIGHT as ::core::ffi::c_int as ::core::ffi::c_schar,
    EDGE_SHADOW as ::core::ffi::c_int as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
];

static mut RBInnerNormal: [::core::ffi::c_schar; 16] = [
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    EDGE_SHADOW as ::core::ffi::c_int as ::core::ffi::c_schar,
    EDGE_SHADOW as ::core::ffi::c_int as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    EDGE_LIGHT as ::core::ffi::c_int as ::core::ffi::c_schar,
    EDGE_LIGHT as ::core::ffi::c_int as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
];

static mut RBOuterNormal: [::core::ffi::c_schar; 16] = [
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    EDGE_DARKSHADOW as ::core::ffi::c_int as ::core::ffi::c_schar,
    EDGE_HIGHLIGHT as ::core::ffi::c_int as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    EDGE_SHADOW as ::core::ffi::c_int as ::core::ffi::c_schar,
    EDGE_DARKSHADOW as ::core::ffi::c_int as ::core::ffi::c_schar,
    EDGE_HIGHLIGHT as ::core::ffi::c_int as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    EDGE_LIGHT as ::core::ffi::c_int as ::core::ffi::c_schar,
    EDGE_DARKSHADOW as ::core::ffi::c_int as ::core::ffi::c_schar,
    EDGE_HIGHLIGHT as ::core::ffi::c_int as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    EDGE_DARKSHADOW as ::core::ffi::c_int as ::core::ffi::c_schar,
    EDGE_HIGHLIGHT as ::core::ffi::c_int as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
];

static mut LTInnerSoft: [::core::ffi::c_schar; 16] = [
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    EDGE_LIGHT as ::core::ffi::c_int as ::core::ffi::c_schar,
    EDGE_LIGHT as ::core::ffi::c_int as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    EDGE_SHADOW as ::core::ffi::c_int as ::core::ffi::c_schar,
    EDGE_SHADOW as ::core::ffi::c_int as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
];

static mut LTOuterSoft: [::core::ffi::c_schar; 16] = [
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    EDGE_HIGHLIGHT as ::core::ffi::c_int as ::core::ffi::c_schar,
    EDGE_DARKSHADOW as ::core::ffi::c_int as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    EDGE_LIGHT as ::core::ffi::c_int as ::core::ffi::c_schar,
    EDGE_HIGHLIGHT as ::core::ffi::c_int as ::core::ffi::c_schar,
    EDGE_DARKSHADOW as ::core::ffi::c_int as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    EDGE_SHADOW as ::core::ffi::c_int as ::core::ffi::c_schar,
    EDGE_HIGHLIGHT as ::core::ffi::c_int as ::core::ffi::c_schar,
    EDGE_DARKSHADOW as ::core::ffi::c_int as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    EDGE_HIGHLIGHT as ::core::ffi::c_int as ::core::ffi::c_schar,
    EDGE_DARKSHADOW as ::core::ffi::c_int as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
];

static mut LTRBOuterMono: [::core::ffi::c_schar; 16] = [
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    EDGE_WINDOWFRAME as ::core::ffi::c_int as ::core::ffi::c_schar,
    EDGE_WINDOWFRAME as ::core::ffi::c_int as ::core::ffi::c_schar,
    EDGE_WINDOWFRAME as ::core::ffi::c_int as ::core::ffi::c_schar,
    EDGE_WINDOW as ::core::ffi::c_int as ::core::ffi::c_schar,
    EDGE_WINDOWFRAME as ::core::ffi::c_int as ::core::ffi::c_schar,
    EDGE_WINDOWFRAME as ::core::ffi::c_int as ::core::ffi::c_schar,
    EDGE_WINDOWFRAME as ::core::ffi::c_int as ::core::ffi::c_schar,
    EDGE_WINDOW as ::core::ffi::c_int as ::core::ffi::c_schar,
    EDGE_WINDOWFRAME as ::core::ffi::c_int as ::core::ffi::c_schar,
    EDGE_WINDOWFRAME as ::core::ffi::c_int as ::core::ffi::c_schar,
    EDGE_WINDOWFRAME as ::core::ffi::c_int as ::core::ffi::c_schar,
    EDGE_WINDOW as ::core::ffi::c_int as ::core::ffi::c_schar,
    EDGE_WINDOWFRAME as ::core::ffi::c_int as ::core::ffi::c_schar,
    EDGE_WINDOWFRAME as ::core::ffi::c_int as ::core::ffi::c_schar,
    EDGE_WINDOWFRAME as ::core::ffi::c_int as ::core::ffi::c_schar,
];

static mut LTRBInnerMono: [::core::ffi::c_schar; 16] = [
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    EDGE_WINDOW as ::core::ffi::c_int as ::core::ffi::c_schar,
    EDGE_WINDOW as ::core::ffi::c_int as ::core::ffi::c_schar,
    EDGE_WINDOW as ::core::ffi::c_int as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    EDGE_WINDOW as ::core::ffi::c_int as ::core::ffi::c_schar,
    EDGE_WINDOW as ::core::ffi::c_int as ::core::ffi::c_schar,
    EDGE_WINDOW as ::core::ffi::c_int as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    EDGE_WINDOW as ::core::ffi::c_int as ::core::ffi::c_schar,
    EDGE_WINDOW as ::core::ffi::c_int as ::core::ffi::c_schar,
    EDGE_WINDOW as ::core::ffi::c_int as ::core::ffi::c_schar,
];

static mut LTRBOuterFlat: [::core::ffi::c_schar; 16] = [
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    EDGE_SHADOW as ::core::ffi::c_int as ::core::ffi::c_schar,
    EDGE_SHADOW as ::core::ffi::c_int as ::core::ffi::c_schar,
    EDGE_SHADOW as ::core::ffi::c_int as ::core::ffi::c_schar,
    EDGE_FILL as ::core::ffi::c_int as ::core::ffi::c_schar,
    EDGE_SHADOW as ::core::ffi::c_int as ::core::ffi::c_schar,
    EDGE_SHADOW as ::core::ffi::c_int as ::core::ffi::c_schar,
    EDGE_SHADOW as ::core::ffi::c_int as ::core::ffi::c_schar,
    EDGE_FILL as ::core::ffi::c_int as ::core::ffi::c_schar,
    EDGE_SHADOW as ::core::ffi::c_int as ::core::ffi::c_schar,
    EDGE_SHADOW as ::core::ffi::c_int as ::core::ffi::c_schar,
    EDGE_SHADOW as ::core::ffi::c_int as ::core::ffi::c_schar,
    EDGE_FILL as ::core::ffi::c_int as ::core::ffi::c_schar,
    EDGE_SHADOW as ::core::ffi::c_int as ::core::ffi::c_schar,
    EDGE_SHADOW as ::core::ffi::c_int as ::core::ffi::c_schar,
    EDGE_SHADOW as ::core::ffi::c_int as ::core::ffi::c_schar,
];

static mut LTRBInnerFlat: [::core::ffi::c_schar; 16] = [
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    EDGE_FILL as ::core::ffi::c_int as ::core::ffi::c_schar,
    EDGE_FILL as ::core::ffi::c_int as ::core::ffi::c_schar,
    EDGE_FILL as ::core::ffi::c_int as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    EDGE_FILL as ::core::ffi::c_int as ::core::ffi::c_schar,
    EDGE_FILL as ::core::ffi::c_int as ::core::ffi::c_schar,
    EDGE_FILL as ::core::ffi::c_int as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    EDGE_FILL as ::core::ffi::c_int as ::core::ffi::c_schar,
    EDGE_FILL as ::core::ffi::c_int as ::core::ffi::c_schar,
    EDGE_FILL as ::core::ffi::c_int as ::core::ffi::c_schar,
];

pub const EDGE_LIGHT: i32 = 0;
pub const EDGE_HIGHLIGHT: i32 = 1;
pub const EDGE_SHADOW: i32 = 2;
pub const EDGE_DARKSHADOW: i32 = 3;
pub const EDGE_FILL: i32 = 4;
pub const EDGE_WINDOW: i32 = 5;
pub const EDGE_WINDOWFRAME: i32 = 6;
pub const EDGE_NUMCOLORS: i32 = 7;

#[repr(C)]
pub struct EdgeColorMapEntry {
    pub themeProp: i32,
    pub sysColor: i32,
}

use RBInnerNormal as RBInnerSoft;

use RBOuterNormal as RBOuterSoft;

pub type DRAWSHADOWTEXT = Option<
    unsafe extern "system" fn(
        hdc: HDC,
        pszText: LPCWSTR,
        cch: UINT,
        prc: *mut RECT,
        dwFlags: DWORD,
        crText: COLORREF,
        crShadow: COLORREF,
        ixOffset: i32,
        iyOffset: i32,
    ) -> i32,
>;

#[no_mangle]
pub unsafe extern "system" fn EnableThemeDialogTexture(hwnd: HWND, dwFlags: DWORD) -> HRESULT {
    static szTab: [WCHAR; 4] = [0x0054u16, 0x0061, 0x0062, 0x0000];
    let res: BOOL;
    res = SetPropW(hwnd, MAKEINTATOM!(atDialogThemeEnabled) as LPCWSTR, UlongToHandle!(dwFlags | 0x80000000));
    if res == 0 {
        return HRESULT_FROM_WIN32!(GetLastError());
    }
    if (dwFlags & ETDT_USETABTEXTURE) != 0 {
        return SetWindowTheme(hwnd, core::ptr::null(), szTab.as_ptr());
    } else {
        return S_OK;
    }
}

#[no_mangle]
pub unsafe extern "system" fn IsThemeDialogTextureEnabled(hwnd: HWND) -> BOOL {
    let mut dwDialogTextureFlags: DWORD;
    dwDialogTextureFlags = HandleToUlong!(GetPropW(hwnd, MAKEINTATOM!(atDialogThemeEnabled) as LPCWSTR) as *const core::ffi::c_void) as DWORD;
    if dwDialogTextureFlags == 0 {
        return (FALSE) as BOOL;
    }

    return ((dwDialogTextureFlags & ETDT_ENABLE as DWORD) != 0
        && (dwDialogTextureFlags & ETDT_DISABLE as DWORD) == 0) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn DrawThemeParentBackground(
    hwnd: HWND,
    hdc: HDC,
    prc: *mut RECT,
) -> HRESULT {
    let mut rt: RECT = core::mem::zeroed();
    let mut org: POINT = core::mem::zeroed();
    let mut hParent: HWND = core::ptr::null_mut();
    let mut clip: HRGN = core::ptr::null_mut();
    let mut hasClip: ::core::ffi::c_int = -(1);

    if IsWindow(hwnd) == 0 || hdc.is_null() {
        return E_HANDLE;
    }

    if !prc.is_null()
        && IsBadReadPtr(
            prc as *const ::core::ffi::c_void,
            core::mem::size_of::<RECT>() as UINT_PTR,
        ) != 0
    {
        return E_POINTER;
    }

    hParent = GetParent(hwnd);
    if hParent.is_null() {
        return S_OK;
    }

    if !prc.is_null() {
        rt = *prc;
        MapWindowPoints(
            hwnd,
            hParent,
            core::ptr::addr_of_mut!(rt) as LPPOINT,
            2 as UINT,
        );

        clip = CreateRectRgn(
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
        );
        hasClip = GetClipRgn(hdc, clip);
        if hasClip == -(1) {
        } else {
            IntersectClipRect(
                hdc,
                (*prc).left as ::core::ffi::c_int,
                (*prc).top as ::core::ffi::c_int,
                (*prc).right as ::core::ffi::c_int,
                (*prc).bottom as ::core::ffi::c_int,
            );
        }
    } else {
        GetClientRect(hwnd, core::ptr::addr_of_mut!(rt));
        MapWindowPoints(
            hwnd,
            hParent,
            core::ptr::addr_of_mut!(rt) as LPPOINT,
            2 as UINT,
        );
    }

    OffsetViewportOrgEx(
        hdc,
        -(rt.left as ::core::ffi::c_int),
        -(rt.top as ::core::ffi::c_int),
        core::ptr::addr_of_mut!(org),
    );

    SendMessageW(
        hParent,
        WM_ERASEBKGND as UINT,
        hdc as WPARAM,
        0 as LPARAM,
    );
    SendMessageW(
        hParent,
        WM_PRINTCLIENT as UINT,
        hdc as WPARAM,
        PRF_CLIENT as LPARAM,
    );

    SetViewportOrgEx(
        hdc,
        org.x as ::core::ffi::c_int,
        org.y as ::core::ffi::c_int,
        core::ptr::null_mut(),
    );
    if !prc.is_null() {
        if hasClip == 0 {
            SelectClipRgn(hdc, core::ptr::null_mut());
        } else if hasClip == 1 {
            SelectClipRgn(hdc, clip);
        }
        DeleteObject(clip as HGDIOBJ);
    }
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn DrawThemeBackground(hTheme: HTHEME, hdc: HDC, iPartId: core::ffi::c_int, iStateId: core::ffi::c_int, pRect: *const RECT, pClipRect: *const RECT) -> HRESULT {
    let mut opts: DTBGOPTS = core::mem::zeroed();
    opts.dwSize = core::mem::size_of::<DTBGOPTS>() as DWORD;
    opts.dwFlags = 0 as DWORD;
    if !pClipRect.is_null() {
        opts.dwFlags |= DTBG_CLIPRECT as DWORD;
        opts.rcClip = *pClipRect;
    }
    DrawThemeBackgroundEx(hTheme, hdc, iPartId, iStateId, pRect, core::ptr::addr_of_mut!(opts))
}
unsafe extern "C" fn UXTHEME_SelectImage(hTheme: HTHEME, hdc: HDC, iPartId: core::ffi::c_int, iStateId: core::ffi::c_int, pRect: *const RECT, glyph: BOOL) -> PTHEME_PROPERTY {
    let mut pClass: PTHEME_CLASS;
    let mut tp: PTHEME_PROPERTY;
    let mut imageselecttype: core::ffi::c_int = (IST_NONE) as i32;
    let mut i: core::ffi::c_int;
    let mut image: core::ffi::c_int;

    if glyph != 0 {
        image = (TMT_GLYPHIMAGEFILE) as i32;
    } else {
        image = (TMT_IMAGEFILE) as i32;
    }

    pClass = ValidateHandle(hTheme);
    tp = MSSTYLES_FindProperty(pClass, iPartId, iStateId, (TMT_FILENAME) as i32, image);
    if !tp.is_null() {
        return tp;
    }
    GetThemeEnumValue(hTheme, iPartId, iStateId, (TMT_IMAGESELECTTYPE) as i32, core::ptr::addr_of_mut!(imageselecttype));

    if (imageselecttype) as u32 == IST_DPI {
        let mut reqdpi: core::ffi::c_int = 0;
        let screendpi: core::ffi::c_int = GetDeviceCaps(hdc, (LOGPIXELSX as i32));
        i = 4;
        while i >= 0 {
            reqdpi = 0;
            if GetThemeInt(hTheme, iPartId, iStateId, i + (TMT_MINDPI1) as i32, core::ptr::addr_of_mut!(reqdpi)) >= 0 {
                if reqdpi != 0 && screendpi >= reqdpi {
                    return MSSTYLES_FindProperty(pClass, iPartId, iStateId, (TMT_FILENAME) as i32, i + (TMT_IMAGEFILE1) as i32);
                }
            }
            i -= 1;
        }
        /* If an image couldn't be selected, choose the first one */
        return MSSTYLES_FindProperty(pClass, iPartId, iStateId, (TMT_FILENAME) as i32, (TMT_IMAGEFILE1) as i32);
    } else if (imageselecttype) as u32 == IST_SIZE {
        let size: POINT = POINT {
            x: (*pRect).right - (*pRect).left,
            y: (*pRect).bottom - (*pRect).top,
        };
        let mut reqsize: POINT = POINT { x: 0, y: 0 };
        i = 4;
        while i >= 0 {
            'body: {
                let fileProp: PTHEME_PROPERTY = MSSTYLES_FindProperty(pClass, iPartId, iStateId, (TMT_FILENAME) as i32, i + (TMT_IMAGEFILE1) as i32);
                if fileProp.is_null() {
                    break 'body;
                }
                if GetThemePosition(hTheme, iPartId, iStateId, i + (TMT_MINSIZE1) as i32, core::ptr::addr_of_mut!(reqsize)) < 0 {
                    /* fall back to size of Nth image */
                    let mut szPath: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
                    let mut imagelayout: core::ffi::c_int = (IL_HORIZONTAL) as i32;
                    let mut imagecount: core::ffi::c_int = 1;
                    let mut bmp: BITMAP = core::mem::zeroed();
                    let mut hBmp: HBITMAP;
                    let mut hasAlpha: BOOL = 0;

                    lstrcpynW(
                        szPath.as_mut_ptr(),
                        (*fileProp).lpValue,
                        core::cmp::min(
                            (*fileProp).dwValueLen + 1 as DWORD,
                            szPath.len() as DWORD,
                        ) as core::ffi::c_int,
                    );
                    hBmp = MSSTYLES_LoadBitmap(pClass, szPath.as_ptr(), core::ptr::addr_of_mut!(hasAlpha));
                    if hBmp.is_null() {
                        break 'body;
                    }

                    GetThemeEnumValue(hTheme, iPartId, iStateId, (TMT_IMAGELAYOUT) as i32, core::ptr::addr_of_mut!(imagelayout));
                    GetThemeInt(hTheme, iPartId, iStateId, (TMT_IMAGECOUNT) as i32, core::ptr::addr_of_mut!(imagecount));

                    GetObjectW(hBmp as _, core::mem::size_of::<BITMAP>() as core::ffi::c_int, core::ptr::addr_of_mut!(bmp) as _);
                    if (imagelayout) as u32 == IL_VERTICAL {
                        reqsize.x = bmp.bmWidth;
                        reqsize.y = bmp.bmHeight / imagecount;
                    } else {
                        reqsize.x = bmp.bmWidth / imagecount;
                        reqsize.y = bmp.bmHeight;
                    }
                }
                if reqsize.x <= size.x && reqsize.y <= size.y {
                    return fileProp;
                }
            }
            i -= 1;
        }
        /* If an image couldn't be selected, choose the smallest one */
        return MSSTYLES_FindProperty(pClass, iPartId, iStateId, (TMT_FILENAME) as i32, (TMT_IMAGEFILE1) as i32);
    }
    return core::ptr::null_mut();
}
#[no_mangle]
pub unsafe extern "C" fn UXTHEME_LoadImage(hTheme: HTHEME, hdc: HDC, iPartId: ::core::ffi::c_int, iStateId: ::core::ffi::c_int, pRect: *const RECT, glyph: BOOL, hBmp: *mut HBITMAP, bmpRect: *mut RECT, hasImageAlpha: *mut BOOL) -> HRESULT {
    let mut imagelayout: core::ffi::c_int = (IL_HORIZONTAL) as i32;
    let mut imagecount: core::ffi::c_int = 1;
    let mut imagenum: core::ffi::c_int;
    let mut bmp: BITMAP = core::mem::zeroed();
    let mut szPath: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut tp: PTHEME_PROPERTY;
    let mut pClass: PTHEME_CLASS;

    pClass = ValidateHandle(hTheme);
    if pClass.is_null() {
        return E_HANDLE;
    }

    tp = UXTHEME_SelectImage(hTheme, hdc, iPartId, iStateId, pRect, glyph);
    if tp.is_null() {
        FIXME!(b"Couldn't determine image for part/state %d/%d, invalid theme?\n\0".as_ptr() as PCHAR, iPartId, iStateId);
        return E_PROP_ID_UNSUPPORTED;
    }
    lstrcpynW(
        szPath.as_mut_ptr(),
        (*tp).lpValue,
        min(
            (*tp).dwValueLen + 1 as DWORD,
            (core::mem::size_of_val(&szPath) / core::mem::size_of_val(&szPath[0])) as DWORD,
        ) as core::ffi::c_int,
    );
    *hBmp = MSSTYLES_LoadBitmap(pClass, szPath.as_mut_ptr() as LPCWSTR, hasImageAlpha);
    if (*hBmp).is_null() {
        TRACE!(b"Failed to load bitmap %s\n\0".as_ptr() as PCHAR, debugstr_w(szPath.as_ptr()));
        return HRESULT_FROM_WIN32!(GetLastError());
    }

    GetThemeEnumValue(hTheme, iPartId, iStateId, (TMT_IMAGELAYOUT) as i32, &raw mut imagelayout);
    GetThemeInt(hTheme, iPartId, iStateId, (TMT_IMAGECOUNT) as i32, &raw mut imagecount);

    imagenum = max(min(imagecount, iStateId), 1) - 1;
    GetObjectW(*hBmp as HANDLE, core::mem::size_of::<BITMAP>() as core::ffi::c_int, &raw mut bmp as LPVOID);

    if imagecount < 1 {
        imagecount = 1;
    }

    if (imagelayout) as u32 == IL_VERTICAL {
        let height: core::ffi::c_int = bmp.bmHeight as core::ffi::c_int / imagecount;
        (*bmpRect).left = 0;
        (*bmpRect).right = bmp.bmWidth;
        (*bmpRect).top = (imagenum * height) as LONG;
        (*bmpRect).bottom = ((*bmpRect).top as core::ffi::c_int + height) as LONG;
    } else {
        let width: core::ffi::c_int = bmp.bmWidth as core::ffi::c_int / imagecount;
        (*bmpRect).left = (imagenum * width) as LONG;
        (*bmpRect).right = ((*bmpRect).left as core::ffi::c_int + width) as LONG;
        (*bmpRect).top = 0;
        (*bmpRect).bottom = bmp.bmHeight;
    }
    return S_OK;
}
unsafe extern "C" fn get_transparency(hTheme: HTHEME, iPartId: core::ffi::c_int, iStateId: core::ffi::c_int, hasImageAlpha: BOOL, transparent: *mut INT, transparentcolor: *mut COLORREF, glyph: BOOL) {
    if hasImageAlpha != 0 {
        *transparent = (ALPHABLEND_FULL as i32);
        *transparentcolor = RGB!(255, 0, 255);
    } else {
        let mut trans: BOOL = (FALSE) as BOOL;
        GetThemeBool(
            hTheme,
            iPartId,
            iStateId,
            if glyph != 0 { (TMT_GLYPHTRANSPARENT) as i32 } else { (TMT_TRANSPARENT) as i32 },
            &mut trans,
        );
        if trans != 0 {
            *transparent = (ALPHABLEND_BINARY as i32);
            if GetThemeColor(
                hTheme,
                iPartId,
                iStateId,
                if glyph != 0 { (TMT_GLYPHTRANSPARENTCOLOR) as i32 } else { (TMT_TRANSPARENTCOLOR) as i32 },
                transparentcolor,
            ) < 0
            {
                *transparentcolor = RGB!(255, 0, 255);
            }
        } else {
            *transparent = (ALPHABLEND_NONE as i32);
        }
    }
}
unsafe extern "C" fn UXTHEME_DrawImageGlyph(hTheme: HTHEME, hdc: HDC, iPartId: core::ffi::c_int, iStateId: core::ffi::c_int, pRect: *mut RECT, pOptions: *const DTBGOPTS) -> HRESULT {
    let mut hr: HRESULT;
    let mut bmpSrc: HBITMAP = core::ptr::null_mut();
    let mut rcSrc: RECT = core::mem::zeroed();
    let mut transparent: INT = 0;
    let mut transparentcolor: COLORREF = 0;
    let mut valign: core::ffi::c_int = (VA_CENTER) as i32;
    let mut halign: core::ffi::c_int = (HA_CENTER) as i32;
    let mut dstSize: POINT = core::mem::zeroed();
    let mut srcSize: POINT = core::mem::zeroed();
    let mut hasAlpha: BOOL = 0;
    let mut rcDst: RECT = core::mem::zeroed();
    let mut DrawStream: GDI_DRAW_STREAM = core::mem::zeroed();

    hr = UXTHEME_LoadImage(
        hTheme,
        hdc,
        iPartId,
        iStateId,
        pRect,
        (TRUE) as BOOL,
        core::ptr::addr_of_mut!(bmpSrc),
        core::ptr::addr_of_mut!(rcSrc),
        core::ptr::addr_of_mut!(hasAlpha),
    );
    if hr < 0 {
        return hr;
    }

    dstSize.x = (*pRect).right - (*pRect).left;
    dstSize.y = (*pRect).bottom - (*pRect).top;
    srcSize.x = rcSrc.right - rcSrc.left;
    srcSize.y = rcSrc.bottom - rcSrc.top;

    get_transparency(
        hTheme,
        iPartId,
        iStateId,
        hasAlpha,
        core::ptr::addr_of_mut!(transparent),
        core::ptr::addr_of_mut!(transparentcolor),
        (TRUE) as BOOL,
    );
    GetThemeEnumValue(
        hTheme,
        iPartId,
        iStateId,
        (TMT_VALIGN) as i32,
        core::ptr::addr_of_mut!(valign),
    );
    GetThemeEnumValue(
        hTheme,
        iPartId,
        iStateId,
        (TMT_HALIGN) as i32,
        core::ptr::addr_of_mut!(halign),
    );

    rcDst = *pRect;
    if (halign) as u32 == HA_CENTER {
        rcDst.left += (dstSize.x / 2) - (srcSize.x / 2);
    } else if (halign) as u32 == HA_RIGHT {
        rcDst.left += dstSize.x - srcSize.x;
    }
    if (valign) as u32 == VA_CENTER {
        rcDst.top += (dstSize.y / 2) - (srcSize.y / 2);
    } else if (valign) as u32 == VA_BOTTOM {
        rcDst.top += dstSize.y - srcSize.y;
    }

    rcDst.right = rcDst.left + srcSize.x;
    rcDst.bottom = rcDst.top + srcSize.y;

    DrawStream.signature = 0x44727753;
    DrawStream.reserved = 0;
    DrawStream.unknown1 = 1;
    DrawStream.unknown2 = 9;
    DrawStream.hDC = hdc;
    DrawStream.hImage = bmpSrc;
    DrawStream.crTransparent = transparentcolor;
    DrawStream.rcSrc = rcSrc;
    DrawStream.rcDest = rcDst;
    DrawStream.leftSizingMargin = 0;
    DrawStream.rightSizingMargin = 0;
    DrawStream.topSizingMargin = 0;
    DrawStream.bottomSizingMargin = 0;
    DrawStream.drawOption = DS_TRUESIZE;

    if transparent == (ALPHABLEND_FULL as INT) {
        DrawStream.drawOption |= DS_TRANSPARENTALPHA;
    } else if transparent == (ALPHABLEND_BINARY as INT) {
        DrawStream.drawOption |= DS_TRANSPARENTCLR;
    }

    GdiDrawStream(
        hdc,
        core::mem::size_of::<GDI_DRAW_STREAM>() as ULONG,
        core::ptr::addr_of_mut!(DrawStream),
    );
    return HRESULT_FROM_WIN32!(GetLastError());
}
unsafe extern "C" fn UXTHEME_DrawGlyph(hTheme: HTHEME, hdc: HDC, iPartId: core::ffi::c_int, iStateId: core::ffi::c_int, pRect: *mut RECT, pOptions: *const DTBGOPTS) -> HRESULT {
    let mut glyphtype: core::ffi::c_int = GT_NONE as core::ffi::c_int;

    GetThemeEnumValue(hTheme, iPartId, iStateId, TMT_GLYPHTYPE as core::ffi::c_int, &raw mut glyphtype);

    if glyphtype == GT_IMAGEGLYPH as core::ffi::c_int {
        return UXTHEME_DrawImageGlyph(hTheme, hdc, iPartId, iStateId, pRect, pOptions);
    } else if glyphtype == GT_FONTGLYPH as core::ffi::c_int {
        /* Font glyphs are not used by any known themes; nothing to draw. */
        FIXME!(b"Font glyph\n\0".as_ptr() as PCHAR);
    }
    return S_OK as HRESULT;
}
unsafe extern "C" fn get_image_part_size(hTheme: HTHEME, hdc: HDC, iPartId: core::ffi::c_int, iStateId: core::ffi::c_int, prc: *mut RECT, eSize: THEMESIZE, psz: *mut POINT) -> HRESULT {
    let mut hr: HRESULT = S_OK;
    let mut bmpSrc: HBITMAP = core::ptr::null_mut();
    let mut rcSrc: RECT = core::mem::zeroed();
    let mut hasAlpha: BOOL = 0;
    hr = UXTHEME_LoadImage(hTheme, hdc, iPartId, iStateId, prc, (FALSE) as BOOL, &raw mut bmpSrc, &raw mut rcSrc, &raw mut hasAlpha);
    if hr < 0 {
        return hr;
    }

    let mut fallthrough = false;
    match eSize as core::ffi::c_uint {
        TS_DRAW => {
            if !prc.is_null() {
                let mut rcDst: RECT = core::mem::zeroed();
                let mut dstSize: POINT = core::mem::zeroed();
                let mut srcSize: POINT = core::mem::zeroed();
                let mut sizingtype: core::ffi::c_int = (ST_STRETCH) as i32;
                let mut uniformsizing: BOOL = (FALSE) as BOOL;

                rcDst = *prc;

                dstSize.x = rcDst.right - rcDst.left;
                dstSize.y = rcDst.bottom - rcDst.top;
                srcSize.x = rcSrc.right - rcSrc.left;
                srcSize.y = rcSrc.bottom - rcSrc.top;

                GetThemeBool(hTheme, iPartId, iStateId, (TMT_UNIFORMSIZING) as i32, &raw mut uniformsizing);
                if uniformsizing != 0 {
                    if dstSize.x * srcSize.y < dstSize.y * srcSize.x {
                        dstSize.y = MulDiv(srcSize.y as core::ffi::c_int, dstSize.x as core::ffi::c_int, srcSize.x as core::ffi::c_int) as LONG;
                        rcDst.bottom = rcDst.top + dstSize.y;
                    } else {
                        dstSize.x = MulDiv(srcSize.x as core::ffi::c_int, dstSize.y as core::ffi::c_int, srcSize.y as core::ffi::c_int) as LONG;
                        rcDst.right = rcDst.left + dstSize.x;
                    }
                }

                GetThemeEnumValue(hTheme, iPartId, iStateId, (TMT_SIZINGTYPE) as i32, &raw mut sizingtype);
                if (sizingtype) as u32 == ST_TRUESIZE {
                    let mut truesizestretchmark: core::ffi::c_int = 100;

                    if dstSize.x < 0 || dstSize.y < 0 {
                        let mut mirrorimage: BOOL = (TRUE) as BOOL;
                        GetThemeBool(hTheme, iPartId, iStateId, (TMT_MIRRORIMAGE) as i32, &raw mut mirrorimage);
                        if mirrorimage != 0 {
                            if dstSize.x < 0 {
                                rcDst.left += dstSize.x;
                                rcDst.right += dstSize.x;
                            }
                            if dstSize.y < 0 {
                                rcDst.top += dstSize.y;
                                rcDst.bottom += dstSize.y;
                            }
                        }
                    }
                    if dstSize.x < 0 || dstSize.y < 0
                        || (MulDiv(srcSize.x as core::ffi::c_int, 100, dstSize.x as core::ffi::c_int) > truesizestretchmark
                            && MulDiv(srcSize.y as core::ffi::c_int, 100, dstSize.y as core::ffi::c_int) > truesizestretchmark)
                    {
                        memcpy(psz as *mut core::ffi::c_void, &raw const dstSize as *const core::ffi::c_void, core::mem::size_of::<SIZE>() as _);
                    } else {
                        memcpy(psz as *mut core::ffi::c_void, &raw const srcSize as *const core::ffi::c_void, core::mem::size_of::<SIZE>() as _);
                    }
                } else {
                    (*psz).x = abs(dstSize.x as core::ffi::c_int) as LONG;
                    (*psz).y = abs(dstSize.y as core::ffi::c_int) as LONG;
                }
            } else {
                fallthrough = true;
            }
        }
        TS_MIN | TS_TRUE => {
            fallthrough = true;
        }
        _ => {}
    }
    if fallthrough {
        (*psz).x = rcSrc.right - rcSrc.left;
        (*psz).y = rcSrc.bottom - rcSrc.top;
    }
    return hr;
}
unsafe extern "C" fn UXTHEME_DrawImageBackground(hTheme: HTHEME, hdc: HDC, iPartId: core::ffi::c_int, iStateId: core::ffi::c_int, pRect: *mut RECT, pOptions: *const DTBGOPTS) -> HRESULT {
    let mut hr: HRESULT = S_OK;
    let mut bmpSrc: HBITMAP = core::ptr::null_mut();
    let mut rcSrc: RECT = core::mem::zeroed();
    let mut rcDst: RECT = core::mem::zeroed();
    let mut dstSize: POINT = core::mem::zeroed();
    let mut drawSize: POINT = core::mem::zeroed();
    let mut sizingtype: core::ffi::c_int = (ST_STRETCH) as i32;
    let mut transparent: INT = core::mem::zeroed();
    let mut transparentcolor: COLORREF = 0;
    let mut hasAlpha: BOOL = core::mem::zeroed();
    let mut sm: MARGINS = core::mem::zeroed();
    let mut DrawStream: GDI_DRAW_STREAM = core::mem::zeroed();

    hr = UXTHEME_LoadImage(hTheme, hdc, iPartId, iStateId, pRect, (FALSE) as BOOL, core::ptr::addr_of_mut!(bmpSrc), core::ptr::addr_of_mut!(rcSrc), core::ptr::addr_of_mut!(hasAlpha));
    if hr < 0 {
        return hr;
    }
    get_transparency(hTheme, iPartId, iStateId, hasAlpha, core::ptr::addr_of_mut!(transparent), core::ptr::addr_of_mut!(transparentcolor), (FALSE) as BOOL);

    rcDst = *pRect;
    dstSize.x = rcDst.right - rcDst.left;
    dstSize.y = rcDst.bottom - rcDst.top;

    GetThemeMargins(hTheme, hdc, iPartId, iStateId, (TMT_SIZINGMARGINS) as i32, core::ptr::null_mut(), core::ptr::addr_of_mut!(sm));
    GetThemeEnumValue(hTheme, iPartId, iStateId, (TMT_SIZINGTYPE) as i32, core::ptr::addr_of_mut!(sizingtype));

    if (sizingtype) as u32 == ST_TRUESIZE {
        let mut valign: core::ffi::c_int = (VA_CENTER) as i32;
        let mut halign: core::ffi::c_int = (HA_CENTER) as i32;

        get_image_part_size(hTheme, hdc, iPartId, iStateId, pRect, TS_DRAW, core::ptr::addr_of_mut!(drawSize));
        GetThemeEnumValue(hTheme, iPartId, iStateId, (TMT_VALIGN) as i32, core::ptr::addr_of_mut!(valign));
        GetThemeEnumValue(hTheme, iPartId, iStateId, (TMT_HALIGN) as i32, core::ptr::addr_of_mut!(halign));

        if (halign) as u32 == HA_CENTER {
            rcDst.left += (dstSize.x / 2) - (drawSize.x / 2);
        } else if (halign) as u32 == HA_RIGHT {
            rcDst.left = rcDst.right - drawSize.x;
        }
        if (valign) as u32 == VA_CENTER {
            rcDst.top += (dstSize.y / 2) - (drawSize.y / 2);
        } else if (valign) as u32 == VA_BOTTOM {
            rcDst.top = rcDst.bottom - drawSize.y;
        }
        rcDst.right = rcDst.left + drawSize.x;
        rcDst.bottom = rcDst.top + drawSize.y;
        *pRect = rcDst;
    }

    DrawStream.signature = 0x44727753;
    DrawStream.reserved = 0;
    DrawStream.unknown1 = 1;
    DrawStream.unknown2 = 9;
    DrawStream.hDC = hdc;
    DrawStream.hImage = bmpSrc;
    DrawStream.crTransparent = transparentcolor;
    DrawStream.rcSrc = rcSrc;
    DrawStream.rcDest = rcDst;
    DrawStream.leftSizingMargin = (sm.cxLeftWidth) as u32;
    DrawStream.rightSizingMargin = (sm.cxRightWidth) as u32;
    DrawStream.topSizingMargin = (sm.cyTopHeight) as u32;
    DrawStream.bottomSizingMargin = (sm.cyBottomHeight) as u32;
    DrawStream.drawOption = 0;

    if transparent == (ALPHABLEND_FULL as INT) {
        DrawStream.drawOption |= DS_TRANSPARENTALPHA;
    } else if transparent == (ALPHABLEND_BINARY as INT) {
        DrawStream.drawOption |= DS_TRANSPARENTCLR;
    }

    if (sizingtype) as u32 == ST_TILE {
        DrawStream.drawOption |= DS_TILE;
    } else if (sizingtype) as u32 == ST_TRUESIZE {
        DrawStream.drawOption |= DS_TRUESIZE;
    }

    GdiDrawStream(hdc, core::mem::size_of::<GDI_DRAW_STREAM>() as ULONG, core::ptr::addr_of_mut!(DrawStream));
    return HRESULT_FROM_WIN32!(GetLastError());
}
unsafe extern "C" fn UXTHEME_DrawBorderRectangle(hTheme: HTHEME, hdc: HDC, iPartId: core::ffi::c_int, iStateId: core::ffi::c_int, pRect: *mut RECT, pOptions: *const DTBGOPTS) -> HRESULT {
    let mut hr: HRESULT = S_OK;
    let mut hPen: HPEN = core::ptr::null_mut();
    let mut oldPen: HGDIOBJ = core::ptr::null_mut();
    let mut bordercolor: COLORREF = RGB!(0, 0, 0);
    let mut bordersize: core::ffi::c_int = 1;

    GetThemeInt(hTheme, iPartId, iStateId, (TMT_BORDERSIZE) as i32, &mut bordersize);
    if bordersize > 0 {
        let mut ptCorners: [POINT; 5] = core::mem::zeroed();
        ptCorners[0].x = (*pRect).left;
        ptCorners[0].y = (*pRect).top;
        ptCorners[1].x = (*pRect).right - 1;
        ptCorners[1].y = (*pRect).top;
        ptCorners[2].x = (*pRect).right - 1;
        ptCorners[2].y = (*pRect).bottom - 1;
        ptCorners[3].x = (*pRect).left;
        ptCorners[3].y = (*pRect).bottom - 1;
        ptCorners[4].x = (*pRect).left;
        ptCorners[4].y = (*pRect).top;

        InflateRect(pRect, -bordersize, -bordersize);
        if ((*pOptions).dwFlags & DTBG_OMITBORDER) != 0 {
            return S_OK;
        }
        GetThemeColor(hTheme, iPartId, iStateId, (TMT_BORDERCOLOR) as i32, &mut bordercolor);
        hPen = CreatePen((PS_SOLID as i32), bordersize, bordercolor);
        if hPen.is_null() {
            return HRESULT_FROM_WIN32!(GetLastError());
        }
        oldPen = SelectObject(hdc, hPen as HGDIOBJ);

        if Polyline(hdc, ptCorners.as_mut_ptr(), 5) == 0 {
            hr = HRESULT_FROM_WIN32!(GetLastError());
        }

        SelectObject(hdc, oldPen);
        DeleteObject(hPen as HGDIOBJ);
    }
    return hr;
}
unsafe extern "C" fn UXTHEME_DrawBackgroundFill(hTheme: HTHEME, hdc: HDC, iPartId: core::ffi::c_int, iStateId: core::ffi::c_int, pRect: *mut RECT, pOptions: *const DTBGOPTS) -> HRESULT {
    let mut hr: HRESULT = S_OK;
    let mut filltype: core::ffi::c_int = (FT_SOLID) as i32;

    TRACE!(b"(%d,%d,%d)\n\0".as_ptr() as PCHAR, iPartId, iStateId, (*pOptions).dwFlags as core::ffi::c_int);

    if ((*pOptions).dwFlags & DTBG_OMITCONTENT) != 0 {
        return S_OK;
    }

    GetThemeEnumValue(hTheme, iPartId, iStateId, (TMT_FILLTYPE) as i32, (&raw mut filltype as PVOID).cast());

    if (filltype) as u32 == FT_SOLID {
        let mut hBrush: HBRUSH = core::ptr::null_mut();
        let mut fillcolor: COLORREF = RGB!(255, 255, 255);

        GetThemeColor(hTheme, iPartId, iStateId, (TMT_FILLCOLOR) as i32, (&raw mut fillcolor as PVOID).cast());
        hBrush = CreateSolidBrush(fillcolor);
        if FillRect(hdc, pRect as LPCRECT, hBrush) == 0 {
            hr = HRESULT_FROM_WIN32!(GetLastError());
        }
        DeleteObject(hBrush as HGDIOBJ);
    } else if (filltype) as u32 == FT_VERTGRADIENT || (filltype) as u32 == FT_HORZGRADIENT {
        let mut gradient1: COLORREF = RGB!(0, 0, 0);
        let mut gradient2: COLORREF = RGB!(255, 255, 255);
        let mut vert: [TRIVERTEX; 2] = core::mem::zeroed();
        let mut gRect: GRADIENT_RECT = core::mem::zeroed();

        FIXME!(b"Gradient implementation not complete\n\0".as_ptr() as PCHAR);

        GetThemeColor(hTheme, iPartId, iStateId, (TMT_GRADIENTCOLOR1) as i32, (&raw mut gradient1 as PVOID).cast());
        GetThemeColor(hTheme, iPartId, iStateId, (TMT_GRADIENTCOLOR2) as i32, (&raw mut gradient2 as PVOID).cast());

        vert[0].x = (*pRect).left;
        vert[0].y = (*pRect).top;
        vert[0].Red = (GetRValue!(gradient1) as COLOR16) << 8;
        vert[0].Green = (GetGValue!(gradient1) as COLOR16) << 8;
        vert[0].Blue = (GetBValue!(gradient1) as COLOR16) << 8;
        vert[0].Alpha = 0xff00;

        vert[1].x = (*pRect).right;
        vert[1].y = (*pRect).bottom;
        vert[1].Red = (GetRValue!(gradient2) as COLOR16) << 8;
        vert[1].Green = (GetGValue!(gradient2) as COLOR16) << 8;
        vert[1].Blue = (GetBValue!(gradient2) as COLOR16) << 8;
        vert[1].Alpha = 0xff00;

        gRect.UpperLeft = 0;
        gRect.LowerRight = 1;
        GradientFill(hdc, vert.as_mut_ptr() as PTRIVERTEX, 2, &raw mut gRect as PVOID, 1, if (filltype) as u32 == FT_HORZGRADIENT { GRADIENT_FILL_RECT_H } else { GRADIENT_FILL_RECT_V });
    } else if (filltype) as u32 == FT_RADIALGRADIENT {
        FIXME!(b"Radial gradient\n\0".as_ptr() as PCHAR);
    } else if (filltype) as u32 == FT_TILEIMAGE {
        FIXME!(b"Tile image\n\0".as_ptr() as PCHAR);
    }
    return hr;
}
unsafe extern "C" fn UXTHEME_DrawBorderBackground(hTheme: HTHEME, hdc: HDC, iPartId: core::ffi::c_int, iStateId: core::ffi::c_int, pRect: *const RECT, pOptions: *const DTBGOPTS) -> HRESULT {
    let mut hr: HRESULT;
    let mut rt: RECT;

    rt = *pRect;

    hr = UXTHEME_DrawBorderRectangle(hTheme, hdc, iPartId, iStateId, core::ptr::addr_of_mut!(rt), pOptions);
    if hr < 0 {
        return hr;
    }
    return UXTHEME_DrawBackgroundFill(hTheme, hdc, iPartId, iStateId, core::ptr::addr_of_mut!(rt), pOptions);
}

#[no_mangle]
pub unsafe extern "system" fn DrawThemeBackgroundEx(hTheme: HTHEME, hdc: HDC, iPartId: core::ffi::c_int, iStateId: core::ffi::c_int, pRect: *const RECT, pOptions: *const DTBGOPTS) -> HRESULT {
    let mut hr: HRESULT = 0;
    let defaultOpts: DTBGOPTS = DTBGOPTS {
        dwSize: core::mem::size_of::<DTBGOPTS>() as DWORD,
        dwFlags: 0 as DWORD,
        rcClip: RECT {
            left: 0 as LONG,
            top: 0 as LONG,
            right: 0 as LONG,
            bottom: 0 as LONG,
        },
    };
    let mut opts: *const DTBGOPTS;
    let mut clip: HRGN = core::ptr::null_mut();
    let mut hasClip: core::ffi::c_int = -(1 as core::ffi::c_int);
    let mut bgtype: core::ffi::c_int = BT_BORDERFILL as core::ffi::c_int;
    let mut rt: RECT;

    TRACE!(b"(%p,%p,%d,%d,%d,%d)\n\0".as_ptr() as PCHAR, hTheme, hdc, iPartId, iStateId, (*pRect).left as core::ffi::c_int, (*pRect).top as core::ffi::c_int);

    if hTheme.is_null() {
        return E_HANDLE;
    }

    GetThemeEnumValue(hTheme, iPartId, iStateId, TMT_BGTYPE as core::ffi::c_int, &mut bgtype);
    if bgtype == BT_NONE as core::ffi::c_int {
        return S_OK;
    }

    opts = pOptions;
    if opts.is_null() {
        opts = &defaultOpts;
    }

    if ((*opts).dwFlags & (DTBG_CLIPRECT as DWORD)) != 0 {
        clip = CreateRectRgn(
            0 as core::ffi::c_int,
            0 as core::ffi::c_int,
            1 as core::ffi::c_int,
            1 as core::ffi::c_int,
        );
        hasClip = GetClipRgn(hdc, clip);
        if hasClip != -(1 as core::ffi::c_int) {
            IntersectClipRect(
                hdc,
                (*opts).rcClip.left as core::ffi::c_int,
                (*opts).rcClip.top as core::ffi::c_int,
                (*opts).rcClip.right as core::ffi::c_int,
                (*opts).rcClip.bottom as core::ffi::c_int,
            );
        } else {
            TRACE!(b"Failed to get original clipping region\n\0".as_ptr() as PCHAR);
        }
    }
    rt = *pRect;

    if bgtype == BT_IMAGEFILE as core::ffi::c_int {
        hr = UXTHEME_DrawImageBackground(hTheme, hdc, iPartId, iStateId, &mut rt, opts);
    } else if bgtype == BT_BORDERFILL as core::ffi::c_int {
        hr = UXTHEME_DrawBorderBackground(hTheme, hdc, iPartId, iStateId, pRect, opts);
    } else {
        FIXME!(b"Unknown background type\n\0".as_ptr() as PCHAR);
        hr = E_FAIL;
    }
    {
        let mut rcGlyph: RECT = *pRect;
        let mut margin: MARGINS = core::mem::zeroed();
        hr = GetThemeMargins(
            hTheme,
            hdc,
            iPartId,
            iStateId,
            TMT_CONTENTMARGINS as core::ffi::c_int,
            core::ptr::null_mut(),
            &mut margin,
        );
        if hr >= 0 {
            rcGlyph.left += margin.cxLeftWidth;
            rcGlyph.right -= margin.cxRightWidth;
            rcGlyph.top += margin.cyTopHeight;
            rcGlyph.bottom -= margin.cyBottomHeight;
        }
        hr = UXTHEME_DrawGlyph(hTheme, hdc, iPartId, iStateId, &mut rcGlyph, opts);
    }
    if ((*opts).dwFlags & (DTBG_CLIPRECT as DWORD)) != 0 {
        if hasClip == 0 as core::ffi::c_int {
            SelectClipRgn(hdc, core::ptr::null_mut());
        } else if hasClip == 1 as core::ffi::c_int {
            SelectClipRgn(hdc, clip);
        }
        DeleteObject(clip as HGDIOBJ);
    }
    return hr;
}
unsafe extern "C" fn get_edge_color(edgeType: core::ffi::c_int, theme: HTHEME, part: core::ffi::c_int, state: core::ffi::c_int) -> COLORREF {
    let mut col: COLORREF = 0;
    if EdgeColorMap[edgeType as usize].themeProp == -(1)
        || GetThemeColor(theme, part, state, EdgeColorMap[edgeType as usize].themeProp, &raw mut col) < 0
    {
        col = GetSysColor(EdgeColorMap[edgeType as usize].sysColor) as COLORREF;
    }
    return col;
}
unsafe extern "C" fn get_edge_pen(edgeType: core::ffi::c_int, theme: HTHEME, part: core::ffi::c_int, state: core::ffi::c_int) -> HPEN {
    CreatePen((PS_SOLID as i32), 1, get_edge_color(edgeType, theme, part, state))
}
unsafe extern "C" fn get_edge_brush(edgeType: core::ffi::c_int, theme: HTHEME, part: core::ffi::c_int, state: core::ffi::c_int) -> HBRUSH {
    return CreateSolidBrush(get_edge_color(edgeType, theme, part, state));
}
unsafe extern "C" fn draw_diag_edge(hdc: HDC, theme: HTHEME, part: core::ffi::c_int, state: core::ffi::c_int, rc: *const RECT, uType: UINT, uFlags: UINT, contentsRect: LPRECT) -> HRESULT {
    let mut Points: [POINT; 4] = core::mem::zeroed();
    let mut InnerI: core::ffi::c_schar;
    let mut OuterI: core::ffi::c_schar;
    let mut InnerPen: HPEN;
    let mut OuterPen: HPEN;
    let mut SavePoint: POINT = core::mem::zeroed();
    let mut SavePen: HPEN;
    let mut spx: core::ffi::c_int;
    let mut spy: core::ffi::c_int;
    let mut epx: core::ffi::c_int;
    let mut epy: core::ffi::c_int;
    let Width: core::ffi::c_int = ((*rc).right - (*rc).left) as core::ffi::c_int;
    let Height: core::ffi::c_int = ((*rc).bottom - (*rc).top) as core::ffi::c_int;
    let SmallDiam: core::ffi::c_int = if Width > Height { Height } else { Width };
    let retval: HRESULT = if (((uType & BDR_INNER) == BDR_INNER
        || (uType & BDR_OUTER) == BDR_OUTER)
        && (uFlags & (BF_FLAT | BF_MONO)) == 0) {
        E_FAIL
    } else {
        S_OK
    };
    let add: core::ffi::c_int = (if (LTRBInnerMono[(uType & (BDR_INNER | BDR_OUTER)) as usize] as core::ffi::c_int) != -1 { 1 } else { 0 })
        + (if (LTRBOuterMono[(uType & (BDR_INNER | BDR_OUTER)) as usize] as core::ffi::c_int) != -1 { 1 } else { 0 });

    /* Init some vars */
    InnerPen = GetStockObject((NULL_PEN as i32)) as HPEN;
    OuterPen = InnerPen;
    SavePen = SelectObject(hdc, InnerPen as HGDIOBJ) as HPEN;
    epy = 0;
    epx = epy;
    spy = epx;
    spx = spy;

    /* Determine the colors of the edges */
    if (uFlags & BF_MONO) != 0 {
        InnerI = LTRBInnerMono[(uType & (BDR_INNER | BDR_OUTER)) as usize];
        OuterI = LTRBOuterMono[(uType & (BDR_INNER | BDR_OUTER)) as usize];
    } else if (uFlags & BF_FLAT) != 0 {
        InnerI = LTRBInnerFlat[(uType & (BDR_INNER | BDR_OUTER)) as usize];
        OuterI = LTRBOuterFlat[(uType & (BDR_INNER | BDR_OUTER)) as usize];
    } else if (uFlags & BF_SOFT) != 0 {
        if (uFlags & BF_BOTTOM) != 0 {
            InnerI = RBInnerSoft[(uType & (BDR_INNER | BDR_OUTER)) as usize];
            OuterI = RBOuterSoft[(uType & (BDR_INNER | BDR_OUTER)) as usize];
        } else {
            InnerI = LTInnerSoft[(uType & (BDR_INNER | BDR_OUTER)) as usize];
            OuterI = LTOuterSoft[(uType & (BDR_INNER | BDR_OUTER)) as usize];
        }
    } else {
        if (uFlags & BF_BOTTOM) != 0 {
            InnerI = RBInnerNormal[(uType & (BDR_INNER | BDR_OUTER)) as usize];
            OuterI = RBOuterNormal[(uType & (BDR_INNER | BDR_OUTER)) as usize];
        } else {
            InnerI = LTInnerNormal[(uType & (BDR_INNER | BDR_OUTER)) as usize];
            OuterI = LTOuterNormal[(uType & (BDR_INNER | BDR_OUTER)) as usize];
        }
    }

    if (InnerI as core::ffi::c_int) != -1 {
        InnerPen = get_edge_pen(InnerI as core::ffi::c_int, theme, part, state);
    }
    if (OuterI as core::ffi::c_int) != -1 {
        OuterPen = get_edge_pen(OuterI as core::ffi::c_int, theme, part, state);
    }

    MoveToEx(hdc, 0, 0, &mut SavePoint);

    /* Don't ask me why, but this is what is visible... */
    /* This must be possible to do much simpler, but I fail to */
    /* see the logic in the MS implementation (sigh...). */
    /* So, this might look a bit brute force here (and it is), but */
    /* it gets the job done;) */

    // C's `case BF_RIGHT|BF_LEFT:` is ONE value, the bitwise OR. Written `(BF_RIGHT | BF_LEFT)`
    // in a Rust pattern it is an or-pattern, "BF_RIGHT or BF_LEFT": each half repeated an
    // earlier arm and the combined value fell through to `_ => {}`, leaving the endpoints
    // and the fill polygon unset. Named consts are the stable way to match a computed value.
    // (scan_bind_all_matches' unreachable patterns, 2026-12-13.)
    const CASE_BOTTOMRIGHT_LEFT: UINT = BF_BOTTOMRIGHT | BF_LEFT;
    const CASE_BOTTOMRIGHT_TOP: UINT = BF_BOTTOMRIGHT | BF_TOP;
    const CASE_BOTTOM_TOP: UINT = BF_BOTTOM | BF_TOP;
    const CASE_BOTTOM_TOP_LEFT: UINT = BF_BOTTOM | BF_TOP | BF_LEFT;
    const CASE_DIAGONAL_BOTTOM: UINT = BF_DIAGONAL | BF_BOTTOM;
    const CASE_DIAGONAL_BOTTOM_RIGHT_TOP: UINT = BF_DIAGONAL | BF_BOTTOM | BF_RIGHT | BF_TOP;
    const CASE_DIAGONAL_BOTTOM_RIGHT_TOP_LEFT: UINT = BF_DIAGONAL | BF_BOTTOM | BF_RIGHT | BF_TOP | BF_LEFT;
    const CASE_DIAGONAL_BOTTOM_TOP: UINT = BF_DIAGONAL | BF_BOTTOM | BF_TOP;
    const CASE_DIAGONAL_BOTTOM_TOP_LEFT: UINT = BF_DIAGONAL | BF_BOTTOM | BF_TOP | BF_LEFT;
    const CASE_DIAGONAL_LEFT: UINT = BF_DIAGONAL | BF_LEFT;
    const CASE_DIAGONAL_RIGHT: UINT = BF_DIAGONAL | BF_RIGHT;
    const CASE_DIAGONAL_RIGHT_LEFT: UINT = BF_DIAGONAL | BF_RIGHT | BF_LEFT;
    const CASE_DIAGONAL_RIGHT_LEFT_BOTTOM: UINT = BF_DIAGONAL | BF_RIGHT | BF_LEFT | BF_BOTTOM;
    const CASE_DIAGONAL_RIGHT_TOP_LEFT: UINT = BF_DIAGONAL | BF_RIGHT | BF_TOP | BF_LEFT;
    const CASE_DIAGONAL_TOP: UINT = BF_DIAGONAL | BF_TOP;
    const CASE_RIGHT_LEFT: UINT = BF_RIGHT | BF_LEFT;
    const CASE_RIGHT_LEFT_TOP: UINT = BF_RIGHT | BF_LEFT | BF_TOP;
    match uFlags & BF_RECT {
        0 | BF_LEFT | BF_BOTTOM | BF_BOTTOMLEFT => {
            /* Left bottom endpoint */
            epx = (*rc).left as core::ffi::c_int - 1;
            spx = epx + SmallDiam;
            epy = (*rc).bottom as core::ffi::c_int;
            spy = epy - SmallDiam;
        }
        BF_TOPLEFT | BF_BOTTOMRIGHT => {
            /* Left top endpoint */
            epx = (*rc).left as core::ffi::c_int - 1;
            spx = epx + SmallDiam;
            epy = (*rc).top as core::ffi::c_int - 1;
            spy = epy + SmallDiam;
        }
        BF_TOP | BF_RIGHT | BF_TOPRIGHT
        | CASE_RIGHT_LEFT
        | CASE_RIGHT_LEFT_TOP
        | CASE_BOTTOM_TOP
        | CASE_BOTTOM_TOP_LEFT
        | CASE_BOTTOMRIGHT_LEFT
        | CASE_BOTTOMRIGHT_TOP
        | BF_RECT => {
            /* Right top endpoint */
            spx = (*rc).left as core::ffi::c_int;
            epx = spx + SmallDiam;
            spy = (*rc).bottom as core::ffi::c_int - 1;
            epy = spy - SmallDiam;
        }
        _ => {}
    }

    MoveToEx(hdc, spx, spy, core::ptr::null_mut());
    SelectObject(hdc, OuterPen as HGDIOBJ);
    LineTo(hdc, epx, epy);

    SelectObject(hdc, InnerPen as HGDIOBJ);

    match uFlags & (BF_RECT | BF_DIAGONAL) {
        BF_DIAGONAL_ENDBOTTOMLEFT
        | CASE_DIAGONAL_BOTTOM
        | BF_DIAGONAL
        | CASE_DIAGONAL_LEFT => {
            MoveToEx(hdc, spx - 1, spy, core::ptr::null_mut());
            LineTo(hdc, epx, epy - 1);
            Points[0].x = (spx - add) as LONG;
            Points[0].y = spy as LONG;
            Points[1].x = (*rc).left;
            Points[1].y = (*rc).top;
            Points[2].x = (epx + 1) as LONG;
            Points[2].y = (epy - 1 - add) as LONG;
            Points[3] = Points[2];
        }

        BF_DIAGONAL_ENDBOTTOMRIGHT => {
            MoveToEx(hdc, spx - 1, spy, core::ptr::null_mut());
            LineTo(hdc, epx, epy + 1);
            Points[0].x = (spx - add) as LONG;
            Points[0].y = spy as LONG;
            Points[1].x = (*rc).left;
            Points[1].y = ((*rc).bottom as core::ffi::c_int - 1) as LONG;
            Points[2].x = (epx + 1) as LONG;
            Points[2].y = (epy + 1 + add) as LONG;
            Points[3] = Points[2];
        }

        CASE_DIAGONAL_BOTTOM_RIGHT_TOP
        | CASE_DIAGONAL_BOTTOM_RIGHT_TOP_LEFT
        | BF_DIAGONAL_ENDTOPRIGHT
        | CASE_DIAGONAL_RIGHT_TOP_LEFT => {
            MoveToEx(hdc, spx + 1, spy, core::ptr::null_mut());
            LineTo(hdc, epx, epy + 1);
            Points[0].x = (epx - 1) as LONG;
            Points[0].y = (epy + 1 + add) as LONG;
            Points[1].x = ((*rc).right as core::ffi::c_int - 1) as LONG;
            Points[1].y = ((*rc).top as core::ffi::c_int + add) as LONG;
            Points[2].x = ((*rc).right as core::ffi::c_int - 1) as LONG;
            Points[2].y = ((*rc).bottom as core::ffi::c_int - 1) as LONG;
            Points[3].x = (spx + add) as LONG;
            Points[3].y = spy as LONG;
        }

        BF_DIAGONAL_ENDTOPLEFT => {
            MoveToEx(hdc, spx, spy - 1, core::ptr::null_mut());
            LineTo(hdc, epx + 1, epy);
            Points[0].x = (epx + 1 + add) as LONG;
            Points[0].y = (epy + 1) as LONG;
            Points[1].x = ((*rc).right as core::ffi::c_int - 1) as LONG;
            Points[1].y = (*rc).top;
            Points[2].x = ((*rc).right as core::ffi::c_int - 1) as LONG;
            Points[2].y = ((*rc).bottom as core::ffi::c_int - 1 - add) as LONG;
            Points[3].x = spx as LONG;
            Points[3].y = (spy - add) as LONG;
        }

        CASE_DIAGONAL_TOP
        | CASE_DIAGONAL_BOTTOM_TOP
        | CASE_DIAGONAL_BOTTOM_TOP_LEFT => {
            MoveToEx(hdc, spx + 1, spy - 1, core::ptr::null_mut());
            LineTo(hdc, epx, epy);
            Points[0].x = (epx - 1) as LONG;
            Points[0].y = (epy + 1) as LONG;
            Points[1].x = ((*rc).right as core::ffi::c_int - 1) as LONG;
            Points[1].y = (*rc).top;
            Points[2].x = ((*rc).right as core::ffi::c_int - 1) as LONG;
            Points[2].y = ((*rc).bottom as core::ffi::c_int - 1 - add) as LONG;
            Points[3].x = (spx + add) as LONG;
            Points[3].y = (spy - add) as LONG;
        }

        CASE_DIAGONAL_RIGHT
        | CASE_DIAGONAL_RIGHT_LEFT
        | CASE_DIAGONAL_RIGHT_LEFT_BOTTOM => {
            MoveToEx(hdc, spx, spy, core::ptr::null_mut());
            LineTo(hdc, epx - 1, epy + 1);
            Points[0].x = spx as LONG;
            Points[0].y = spy as LONG;
            Points[1].x = (*rc).left;
            Points[1].y = ((*rc).top as core::ffi::c_int + add) as LONG;
            Points[2].x = (epx - 1 - add) as LONG;
            Points[2].y = (epy + 1 + add) as LONG;
            Points[3] = Points[2];
        }
        _ => {}
    }

    /* Fill the interior if asked */
    if (uFlags & BF_MIDDLE) != 0 && retval != 0 {
        let hbsave: HBRUSH;
        let hb: HBRUSH = get_edge_brush(
            if (uFlags & BF_MONO) != 0 { EDGE_WINDOW } else { EDGE_FILL },
            theme, part, state);
        let hpsave: HPEN;
        let hp: HPEN = get_edge_pen(
            if (uFlags & BF_MONO) != 0 { EDGE_WINDOW } else { EDGE_FILL },
            theme, part, state);
        hbsave = SelectObject(hdc, hb as HGDIOBJ) as HBRUSH;
        hpsave = SelectObject(hdc, hp as HGDIOBJ) as HPEN;
        Polygon(hdc, Points.as_mut_ptr(), 4);
        SelectObject(hdc, hbsave as HGDIOBJ);
        SelectObject(hdc, hpsave as HGDIOBJ);
        DeleteObject(hp as HGDIOBJ);
        DeleteObject(hb as HGDIOBJ);
    }

    /* Adjust rectangle if asked */
    if (uFlags & BF_ADJUST) != 0 {
        *contentsRect = *rc;
        if (uFlags & BF_LEFT) != 0 {
            (*contentsRect).left += add as LONG;
        }
        if (uFlags & BF_RIGHT) != 0 {
            (*contentsRect).right -= add as LONG;
        }
        if (uFlags & BF_TOP) != 0 {
            (*contentsRect).top += add as LONG;
        }
        if (uFlags & BF_BOTTOM) != 0 {
            (*contentsRect).bottom -= add as LONG;
        }
    }

    /* Cleanup */
    SelectObject(hdc, SavePen as HGDIOBJ);
    MoveToEx(hdc, SavePoint.x as core::ffi::c_int, SavePoint.y as core::ffi::c_int, core::ptr::null_mut());
    if (InnerI as core::ffi::c_int) != -1 {
        DeleteObject(InnerPen as HGDIOBJ);
    }
    if (OuterI as core::ffi::c_int) != -1 {
        DeleteObject(OuterPen as HGDIOBJ);
    }

    retval
}
unsafe extern "C" fn draw_rect_edge(hdc: HDC, theme: HTHEME, part: core::ffi::c_int, state: core::ffi::c_int, rc: *const RECT, uType: UINT, uFlags: UINT, contentsRect: LPRECT) -> HRESULT {
    let mut LTInnerI: core::ffi::c_schar = 0;
    let mut LTOuterI: core::ffi::c_schar = 0;
    let mut RBInnerI: core::ffi::c_schar = 0;
    let mut RBOuterI: core::ffi::c_schar = 0;
    let mut LTInnerPen: HPEN = core::ptr::null_mut();
    let mut LTOuterPen: HPEN = core::ptr::null_mut();
    let mut RBInnerPen: HPEN = core::ptr::null_mut();
    let mut RBOuterPen: HPEN = core::ptr::null_mut();
    let mut InnerRect: RECT = *rc;
    let mut SavePoint: POINT = core::mem::zeroed();
    let mut SavePen: HPEN = core::ptr::null_mut();
    let mut LBpenplus: core::ffi::c_int = 0 as core::ffi::c_int;
    let mut LTpenplus: core::ffi::c_int = 0 as core::ffi::c_int;
    let mut RTpenplus: core::ffi::c_int = 0 as core::ffi::c_int;
    let mut RBpenplus: core::ffi::c_int = 0 as core::ffi::c_int;
    let mut retval: HRESULT = if (((uType & (BDR_INNER as UINT)) == (BDR_INNER as UINT)
        || (uType & (BDR_OUTER as UINT)) == (BDR_OUTER as UINT))
        && (uFlags & ((BF_FLAT | BF_MONO) as UINT)) == 0)
    {
        E_FAIL
    } else {
        S_OK
    };

    LTInnerPen = (GetStockObject(NULL_PEN as core::ffi::c_int)).cast();
    LTOuterPen = LTInnerPen;
    RBInnerPen = LTOuterPen;
    RBOuterPen = RBInnerPen;
    SavePen = SelectObject(hdc, LTInnerPen as HGDIOBJ) as HPEN;

    if uFlags & (BF_MONO as UINT) != 0 {
        RBInnerI = LTRBInnerMono[(uType & ((BDR_INNER | BDR_OUTER) as UINT)) as usize];
        LTInnerI = RBInnerI;
        RBOuterI = LTRBOuterMono[(uType & ((BDR_INNER | BDR_OUTER) as UINT)) as usize];
        LTOuterI = RBOuterI;
    } else if uFlags & (BF_FLAT as UINT) != 0 {
        RBInnerI = LTRBInnerFlat[(uType & ((BDR_INNER | BDR_OUTER) as UINT)) as usize];
        LTInnerI = RBInnerI;
        RBOuterI = LTRBOuterFlat[(uType & ((BDR_INNER | BDR_OUTER) as UINT)) as usize];
        LTOuterI = RBOuterI;

        if LTInnerI as core::ffi::c_int != -(1 as core::ffi::c_int) {
            RBInnerI = EDGE_FILL as core::ffi::c_schar;
            LTInnerI = RBInnerI;
        }
    } else if uFlags & (BF_SOFT as UINT) != 0 {
        LTInnerI = LTInnerSoft[(uType & ((BDR_INNER | BDR_OUTER) as UINT)) as usize];
        LTOuterI = LTOuterSoft[(uType & ((BDR_INNER | BDR_OUTER) as UINT)) as usize];
        RBInnerI = RBInnerSoft[(uType & ((BDR_INNER | BDR_OUTER) as UINT)) as usize];
        RBOuterI = RBOuterSoft[(uType & ((BDR_INNER | BDR_OUTER) as UINT)) as usize];
    } else {
        LTInnerI = LTInnerNormal[(uType & ((BDR_INNER | BDR_OUTER) as UINT)) as usize];
        LTOuterI = LTOuterNormal[(uType & ((BDR_INNER | BDR_OUTER) as UINT)) as usize];
        RBInnerI = RBInnerNormal[(uType & ((BDR_INNER | BDR_OUTER) as UINT)) as usize];
        RBOuterI = RBOuterNormal[(uType & ((BDR_INNER | BDR_OUTER) as UINT)) as usize];
    }

    if (uFlags & (BF_BOTTOMLEFT as UINT)) == (BF_BOTTOMLEFT as UINT) {
        LBpenplus = 1 as core::ffi::c_int;
    }
    if (uFlags & (BF_TOPRIGHT as UINT)) == (BF_TOPRIGHT as UINT) {
        RTpenplus = 1 as core::ffi::c_int;
    }
    if (uFlags & (BF_BOTTOMRIGHT as UINT)) == (BF_BOTTOMRIGHT as UINT) {
        RBpenplus = 1 as core::ffi::c_int;
    }
    if (uFlags & (BF_TOPLEFT as UINT)) == (BF_TOPLEFT as UINT) {
        LTpenplus = 1 as core::ffi::c_int;
    }

    if LTInnerI as core::ffi::c_int != -(1 as core::ffi::c_int) {
        LTInnerPen = get_edge_pen(LTInnerI as core::ffi::c_int, theme, part, state);
    }
    if LTOuterI as core::ffi::c_int != -(1 as core::ffi::c_int) {
        LTOuterPen = get_edge_pen(LTOuterI as core::ffi::c_int, theme, part, state);
    }
    if RBInnerI as core::ffi::c_int != -(1 as core::ffi::c_int) {
        RBInnerPen = get_edge_pen(RBInnerI as core::ffi::c_int, theme, part, state);
    }
    if RBOuterI as core::ffi::c_int != -(1 as core::ffi::c_int) {
        RBOuterPen = get_edge_pen(RBOuterI as core::ffi::c_int, theme, part, state);
    }

    MoveToEx(hdc, 0 as core::ffi::c_int, 0 as core::ffi::c_int, &raw mut SavePoint);

    SelectObject(hdc, LTOuterPen as HGDIOBJ);
    if uFlags & (BF_TOP as UINT) != 0 {
        MoveToEx(hdc, InnerRect.left, InnerRect.top, core::ptr::null_mut());
        LineTo(hdc, InnerRect.right, InnerRect.top);
    }
    if uFlags & (BF_LEFT as UINT) != 0 {
        MoveToEx(hdc, InnerRect.left, InnerRect.top, core::ptr::null_mut());
        LineTo(hdc, InnerRect.left, InnerRect.bottom);
    }
    SelectObject(hdc, RBOuterPen as HGDIOBJ);
    if uFlags & (BF_BOTTOM as UINT) != 0 {
        MoveToEx(hdc, InnerRect.right - 1, InnerRect.bottom - 1, core::ptr::null_mut());
        LineTo(hdc, InnerRect.left - 1, InnerRect.bottom - 1);
    }
    if uFlags & (BF_RIGHT as UINT) != 0 {
        MoveToEx(hdc, InnerRect.right - 1, InnerRect.bottom - 1, core::ptr::null_mut());
        LineTo(hdc, InnerRect.right - 1, InnerRect.top - 1);
    }

    SelectObject(hdc, LTInnerPen as HGDIOBJ);
    if uFlags & (BF_TOP as UINT) != 0 {
        MoveToEx(hdc, InnerRect.left + LTpenplus, InnerRect.top + 1 as core::ffi::c_int, core::ptr::null_mut());
        LineTo(hdc, InnerRect.right - RTpenplus, InnerRect.top + 1 as core::ffi::c_int);
    }
    if uFlags & (BF_LEFT as UINT) != 0 {
        MoveToEx(hdc, InnerRect.left + 1 as core::ffi::c_int, InnerRect.top + LTpenplus, core::ptr::null_mut());
        LineTo(hdc, InnerRect.left + 1 as core::ffi::c_int, InnerRect.bottom - LBpenplus);
    }
    SelectObject(hdc, RBInnerPen as HGDIOBJ);
    if uFlags & (BF_BOTTOM as UINT) != 0 {
        MoveToEx(hdc, InnerRect.right - 1 as core::ffi::c_int - RBpenplus, InnerRect.bottom - 2 as core::ffi::c_int, core::ptr::null_mut());
        LineTo(hdc, InnerRect.left - 1 as core::ffi::c_int + LBpenplus, InnerRect.bottom - 2 as core::ffi::c_int);
    }
    if uFlags & (BF_RIGHT as UINT) != 0 {
        MoveToEx(hdc, InnerRect.right - 2 as core::ffi::c_int, InnerRect.bottom - 1 as core::ffi::c_int - RBpenplus, core::ptr::null_mut());
        LineTo(hdc, InnerRect.right - 2 as core::ffi::c_int, InnerRect.top - 1 as core::ffi::c_int + RTpenplus);
    }

    if ((uFlags & (BF_MIDDLE as UINT)) != 0 && retval != 0) || (uFlags & (BF_ADJUST as UINT)) != 0 {
        let mut add: core::ffi::c_int = (if LTRBInnerMono[(uType & ((BDR_INNER | BDR_OUTER) as UINT)) as usize] as core::ffi::c_int != -(1 as core::ffi::c_int) {
            1 as core::ffi::c_int
        } else {
            0 as core::ffi::c_int
        }) + (if LTRBOuterMono[(uType & ((BDR_INNER | BDR_OUTER) as UINT)) as usize] as core::ffi::c_int != -(1 as core::ffi::c_int) {
            1 as core::ffi::c_int
        } else {
            0 as core::ffi::c_int
        });

        if uFlags & (BF_LEFT as UINT) != 0 {
            InnerRect.left += add;
        }
        if uFlags & (BF_RIGHT as UINT) != 0 {
            InnerRect.right -= add;
        }
        if uFlags & (BF_TOP as UINT) != 0 {
            InnerRect.top += add;
        }
        if uFlags & (BF_BOTTOM as UINT) != 0 {
            InnerRect.bottom -= add;
        }

        if (uFlags & (BF_MIDDLE as UINT)) != 0 && retval != 0 {
            let mut br: HBRUSH = get_edge_brush(
                if uFlags & (BF_MONO as UINT) != 0 {
                    EDGE_WINDOW as core::ffi::c_int
                } else {
                    EDGE_FILL as core::ffi::c_int
                },
                theme,
                part,
                state,
            );
            FillRect(hdc, &raw mut InnerRect as LPCRECT, br);
            DeleteObject(br as HGDIOBJ);
        }

        if uFlags & (BF_ADJUST as UINT) != 0 {
            *contentsRect = InnerRect;
        }
    }

    SelectObject(hdc, SavePen as HGDIOBJ);
    MoveToEx(hdc, SavePoint.x, SavePoint.y, core::ptr::null_mut());
    if LTInnerI as core::ffi::c_int != -(1 as core::ffi::c_int) {
        DeleteObject(LTInnerPen as HGDIOBJ);
    }
    if LTOuterI as core::ffi::c_int != -(1 as core::ffi::c_int) {
        DeleteObject(LTOuterPen as HGDIOBJ);
    }
    if RBInnerI as core::ffi::c_int != -(1 as core::ffi::c_int) {
        DeleteObject(RBInnerPen as HGDIOBJ);
    }
    if RBOuterI as core::ffi::c_int != -(1 as core::ffi::c_int) {
        DeleteObject(RBOuterPen as HGDIOBJ);
    }
    return retval;
}

#[no_mangle]
pub unsafe extern "system" fn DrawThemeEdge(
    hTheme: HTHEME,
    hdc: HDC,
    iPartId: core::ffi::c_int,
    iStateId: core::ffi::c_int,
    pDestRect: *const RECT,
    uEdge: UINT,
    uFlags: UINT,
    pContentRect: *mut RECT,
) -> HRESULT {
    if hTheme.is_null() {
        return E_HANDLE;
    }
    if (uFlags & (BF_DIAGONAL as UINT)) != 0 {
        return draw_diag_edge(
            hdc,
            hTheme,
            iPartId,
            iStateId,
            pDestRect,
            uEdge,
            uFlags,
            pContentRect as LPRECT,
        );
    } else {
        return draw_rect_edge(
            hdc,
            hTheme,
            iPartId,
            iStateId,
            pDestRect,
            uEdge,
            uFlags,
            pContentRect as LPRECT,
        );
    }
}

#[no_mangle]
pub unsafe extern "system" fn DrawThemeIcon(
    hTheme: HTHEME,
    hdc: HDC,
    iPartId: core::ffi::c_int,
    iStateId: core::ffi::c_int,
    pRect: *const RECT,
    himl: HIMAGELIST,
    iImageIndex: core::ffi::c_int,
) -> HRESULT {
    FIXME!(b"%d %d: stub\n\0".as_ptr() as PCHAR, iPartId, iStateId);
    if hTheme.is_null() {
        return E_HANDLE;
    }
    return E_NOTIMPL;
}
pub unsafe extern "system" fn DrawThemeTextEx(hTheme: HTHEME, hdc: HDC, iPartId: ::core::ffi::c_int, iStateId: ::core::ffi::c_int, pszText: LPCWSTR, iCharCount: ::core::ffi::c_int, dwTextFlags: DWORD, pRect: LPRECT, options: *const DTTOPTS) -> HRESULT {
    let mut hr: HRESULT;
    let mut hFont: HFONT = core::ptr::null_mut();
    let mut oldFont: HGDIOBJ = core::ptr::null_mut();
    let mut logfont: LOGFONTW = core::mem::zeroed();
    let mut textColor: COLORREF;
    let mut oldTextColor: COLORREF;
    let mut shadowColor: COLORREF = 0;
    let mut ptShadowOffset: POINT = core::mem::zeroed();
    let mut oldBkMode: core::ffi::c_int;
    let mut rt: RECT = core::mem::zeroed();
    let mut iShadowType: core::ffi::c_int = 0;
    let mut optFlags: DWORD;

    if hTheme.is_null() {
        return E_HANDLE;
    }
    if options.is_null() {
        return E_NOTIMPL;
    }

    optFlags = (*options).dwFlags;

    hr = GetThemeFont(
        hTheme,
        hdc,
        iPartId,
        iStateId,
        TMT_FONT as core::ffi::c_int,
        core::ptr::addr_of_mut!(logfont),
    );
    if hr >= 0 {
        hFont = CreateFontIndirectW(core::ptr::addr_of_mut!(logfont)) as HFONT;
        if hFont.is_null() {
            ERR!(b"Failed to create font\n\0".as_ptr() as PCHAR);
        }
    }

    CopyRect(core::ptr::addr_of_mut!(rt), pRect as LPCRECT);
    if !hFont.is_null() {
        oldFont = SelectObject(hdc, hFont as HGDIOBJ);
    }

    oldBkMode = SetBkMode(hdc, TRANSPARENT as core::ffi::c_int);

    'cleanup: {
        if optFlags & DTT_TEXTCOLOR as DWORD != 0 {
            textColor = (*options).crText;
        } else {
            let mut textColorProp: core::ffi::c_int = TMT_TEXTCOLOR as core::ffi::c_int;
            if optFlags & DTT_COLORPROP as DWORD != 0 {
                textColorProp = (*options).iColorPropId;
            }

            let mut tc: COLORREF = 0;
            if GetThemeColor(
                hTheme,
                iPartId,
                iStateId,
                textColorProp,
                core::ptr::addr_of_mut!(tc),
            ) < 0
            {
                tc = GetTextColor(hdc);
            }
            textColor = tc;
        }

        hr = GetThemeEnumValue(
            hTheme,
            iPartId,
            iStateId,
            TMT_TEXTSHADOWTYPE as core::ffi::c_int,
            core::ptr::addr_of_mut!(iShadowType),
        );
        if hr >= 0 {
            hr = GetThemeColor(
                hTheme,
                iPartId,
                iStateId,
                TMT_TEXTSHADOWCOLOR as core::ffi::c_int,
                core::ptr::addr_of_mut!(shadowColor),
            );
            if hr < 0 {
                ERR!(b"GetThemeColor failed\n\0".as_ptr() as PCHAR);
            }

            hr = GetThemePosition(
                hTheme,
                iPartId,
                iStateId,
                TMT_TEXTSHADOWOFFSET as core::ffi::c_int,
                core::ptr::addr_of_mut!(ptShadowOffset),
            );
            if hr < 0 {
                ERR!(b"GetThemePosition failed\n\0".as_ptr() as PCHAR);
            }

            if iShadowType == TST_SINGLE as core::ffi::c_int {
                oldTextColor = SetTextColor(hdc, shadowColor);
                OffsetRect(
                    core::ptr::addr_of_mut!(rt),
                    ptShadowOffset.x,
                    ptShadowOffset.y,
                );
                DrawTextW(
                    hdc,
                    pszText,
                    iCharCount,
                    core::ptr::addr_of_mut!(rt),
                    dwTextFlags as UINT,
                );
                OffsetRect(
                    core::ptr::addr_of_mut!(rt),
                    -ptShadowOffset.x,
                    -ptShadowOffset.y,
                );
                SetTextColor(hdc, oldTextColor);
            } else if iShadowType == TST_CONTINUOUS as core::ffi::c_int {
                let mut hcomctl32: HANDLE =
                    GetModuleHandleW(RUSTCONV_WSTR_88A26420BF90.as_ptr()) as HANDLE;
                let mut pDrawShadowText: DRAWSHADOWTEXT;
                if hcomctl32.is_null() {
                    hcomctl32 = LoadLibraryW(RUSTCONV_WSTR_88A26420BF90.as_ptr()) as HANDLE;
                    if hcomctl32.is_null() {
                        ERR!(b"Failed to load comctl32\n\0".as_ptr() as PCHAR);
                    }
                }

                pDrawShadowText = core::mem::transmute::<FARPROC, DRAWSHADOWTEXT>(
                    GetProcAddress(
                        hcomctl32 as HINSTANCE,
                        b"DrawShadowText\0".as_ptr() as LPCSTR,
                    ),
                );
                if pDrawShadowText.is_some() {
                    (pDrawShadowText.unwrap_unchecked())(
                        hdc,
                        pszText,
                        iCharCount as UINT,
                        core::ptr::addr_of_mut!(rt),
                        dwTextFlags,
                        textColor,
                        shadowColor,
                        ptShadowOffset.x,
                        ptShadowOffset.y,
                    );
                    break 'cleanup;
                }
            }
        }

        oldTextColor = SetTextColor(hdc, textColor);
        DrawTextW(
            hdc,
            pszText,
            iCharCount,
            core::ptr::addr_of_mut!(rt),
            dwTextFlags as UINT,
        );
        SetTextColor(hdc, oldTextColor);
    }

    SetBkMode(hdc, oldBkMode);

    if !hFont.is_null() {
        SelectObject(hdc, oldFont);
        DeleteObject(hFont as HGDIOBJ);
    }
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn DrawThemeText(
    hTheme: HTHEME,
    hdc: HDC,
    iPartId: core::ffi::c_int,
    iStateId: core::ffi::c_int,
    pszText: LPCWSTR,
    iCharCount: core::ffi::c_int,
    dwTextFlags: DWORD,
    dwTextFlags2: DWORD,
    pRect: *const RECT,
) -> HRESULT {
    let mut opts: DTTOPTS = core::mem::zeroed();
    let mut rt: RECT = *pRect;

    if dwTextFlags2 & DTT_GRAYED != 0 {
        opts.dwFlags = DTT_TEXTCOLOR as DWORD;
        opts.crText = GetSysColor((COLOR_GRAYTEXT as i32)) as COLORREF;
    }
    opts.dwSize = core::mem::size_of::<DTTOPTS>() as DWORD;

    return DrawThemeTextEx(
        hTheme,
        hdc,
        iPartId,
        iStateId,
        pszText,
        iCharCount,
        dwTextFlags,
        core::ptr::addr_of_mut!(rt),
        core::ptr::addr_of_mut!(opts) as *const DTTOPTS,
    );
}

#[no_mangle]
pub unsafe extern "system" fn GetThemeBackgroundContentRect(hTheme: HTHEME, hdc: HDC, iPartId: i32, iStateId: i32, pBoundingRect: *const RECT, pContentRect: *mut RECT) -> HRESULT {
    let mut margin: MARGINS = core::mem::zeroed();
    let mut hr: HRESULT = 0;
    if hTheme.is_null() {
        return E_HANDLE;
    }
    hr = GetThemeMargins(hTheme, hdc, iPartId, iStateId, (TMT_CONTENTMARGINS) as i32, core::ptr::null_mut(), &raw mut margin);
    if hr >= 0 {
        (*pContentRect).left = (*pBoundingRect).left + margin.cxLeftWidth;
        (*pContentRect).top = (*pBoundingRect).top + margin.cyTopHeight;
        (*pContentRect).right = (*pBoundingRect).right - margin.cxRightWidth;
        (*pContentRect).bottom = (*pBoundingRect).bottom - margin.cyBottomHeight;
    } else {
        let mut bgtype: i32 = (BT_BORDERFILL) as i32;
        *pContentRect = *pBoundingRect;

        GetThemeEnumValue(hTheme, iPartId, iStateId, (TMT_BGTYPE) as i32, &raw mut bgtype);
        if (bgtype) as u32 == BT_BORDERFILL {
            let mut bordersize: i32 = 1;

            GetThemeInt(hTheme, iPartId, iStateId, (TMT_BORDERSIZE) as i32, &raw mut bordersize);
            InflateRect(pContentRect, -bordersize, -bordersize);
        } else if (bgtype) as u32 == BT_IMAGEFILE
            && {
                hr = GetThemeMargins(hTheme, hdc, iPartId, iStateId, (TMT_SIZINGMARGINS) as i32, core::ptr::null_mut(), &raw mut margin);
                hr >= 0
            }
        {
            (*pContentRect).left = (*pBoundingRect).left + margin.cxLeftWidth;
            (*pContentRect).top = (*pBoundingRect).top + margin.cyTopHeight;
            (*pContentRect).right = (*pBoundingRect).right - margin.cxRightWidth;
            (*pContentRect).bottom = (*pBoundingRect).bottom - margin.cyBottomHeight;
        }
    }

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn GetThemeBackgroundExtent(
    hTheme: HTHEME,
    hdc: HDC,
    iPartId: core::ffi::c_int,
    iStateId: core::ffi::c_int,
    pContentRect: *const RECT,
    pExtentRect: *mut RECT,
) -> HRESULT {
    let mut margin: MARGINS = core::mem::zeroed();
    let mut hr: HRESULT;

    if hTheme.is_null() {
        return E_HANDLE;
    }

    hr = GetThemeMargins(
        hTheme,
        hdc,
        iPartId,
        iStateId,
        (TMT_CONTENTMARGINS) as i32,
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(margin),
    );
    if hr >= 0 {
        (*pExtentRect).left = (*pContentRect).left - margin.cxLeftWidth;
        (*pExtentRect).top = (*pContentRect).top - margin.cyTopHeight;
        (*pExtentRect).right = (*pContentRect).right + margin.cxRightWidth;
        (*pExtentRect).bottom = (*pContentRect).bottom + margin.cyBottomHeight;
    } else {
        let mut bgtype: core::ffi::c_int = (BT_BORDERFILL) as i32;
        *pExtentRect = *pContentRect;

        GetThemeEnumValue(
            hTheme,
            iPartId,
            iStateId,
            (TMT_BGTYPE) as i32,
            core::ptr::addr_of_mut!(bgtype),
        );
        if (bgtype) as u32 == BT_BORDERFILL {
            let mut bordersize: core::ffi::c_int = 1;

            GetThemeInt(
                hTheme,
                iPartId,
                iStateId,
                (TMT_BORDERSIZE) as i32,
                core::ptr::addr_of_mut!(bordersize),
            );
            InflateRect(pExtentRect, bordersize, bordersize);
        } else if (bgtype) as u32 == BT_IMAGEFILE
            && {
                hr = GetThemeMargins(
                    hTheme,
                    hdc,
                    iPartId,
                    iStateId,
                    (TMT_SIZINGMARGINS) as i32,
                    core::ptr::null_mut(),
                    core::ptr::addr_of_mut!(margin),
                );
                hr >= 0
            }
        {
            (*pExtentRect).left = (*pContentRect).left - margin.cxLeftWidth;
            (*pExtentRect).top = (*pContentRect).top - margin.cyTopHeight;
            (*pExtentRect).right = (*pContentRect).right + margin.cxRightWidth;
            (*pExtentRect).bottom = (*pContentRect).bottom + margin.cyBottomHeight;
        }
    }

    return S_OK;
}
unsafe extern "C" fn UXTHEME_DrawThemePartToDib(hTheme: HTHEME, hdc: HDC, iPartId: core::ffi::c_int, iStateId: core::ffi::c_int, pRect: LPCRECT) -> HBITMAP {
    let mut hdcMem: HDC = core::ptr::null_mut();
    let mut bmi: BITMAPINFO = core::mem::zeroed();
    let mut hbmp: HBITMAP = core::ptr::null_mut();
    let mut hbmpOld: HBITMAP = core::ptr::null_mut();
    let mut hbrBack: HBRUSH = core::ptr::null_mut();

    hdcMem = CreateCompatibleDC(core::ptr::null_mut());

    memset(&mut bmi as *mut BITMAPINFO as *mut core::ffi::c_void, 0, core::mem::size_of::<BITMAPINFO>() as _);
    bmi.bmiHeader.biSize = core::mem::size_of::<BITMAPINFOHEADER>() as DWORD;
    bmi.bmiHeader.biWidth = (*pRect).right;
    bmi.bmiHeader.biHeight = -(*pRect).bottom;
    bmi.bmiHeader.biPlanes = 1 as WORD;
    bmi.bmiHeader.biBitCount = 32 as WORD;
    hbmp = CreateDIBSection(hdcMem, &mut bmi as *mut BITMAPINFO, DIB_RGB_COLORS as UINT, core::ptr::null_mut(), core::ptr::null_mut(), 0);

    hbmpOld = SelectObject(hdcMem, hbmp as HGDIOBJ) as HBITMAP;

    /* FIXME: use an internal function that doesn't do transparent blt */
    hbrBack = CreateSolidBrush(RGB!(255, 0, 255)) as HBRUSH;

    FillRect(hdcMem, pRect, hbrBack);

    DrawThemeBackground(hTheme, hdcMem, iPartId, iStateId, pRect, core::ptr::null());

    DeleteObject(hbrBack as HGDIOBJ);
    SelectObject(hdcMem, hbmpOld as HGDIOBJ);
    DeleteObject(hdcMem as HGDIOBJ);

    hbmp
}
unsafe extern "C" fn UXTHEME_RegionFromDibBits(pBuffer: *mut RGBQUAD, pclrTransparent: *mut RGBQUAD, pRect: LPCRECT) -> HRGN {
    let mut x: ::core::ffi::c_int = 0;
    let mut y: ::core::ffi::c_int = 0;
    let mut xstart: ::core::ffi::c_int = 0;
    let mut cMaxRgnRects: ::core::ffi::c_int = 0;
    let mut cRgnDataSize: ::core::ffi::c_int = 0;
    let mut cRgnRects: ::core::ffi::c_int = 0;
    let mut prcCurrent: *mut RECT = core::ptr::null_mut();
    let mut prgnData: PRGNDATA = core::ptr::null_mut();
    let mut clrTransparent: ULONG = 0;
    let mut pclrCurrent: *mut ULONG = core::ptr::null_mut();
    let mut hrgnRet: HRGN = core::ptr::null_mut();

    pclrCurrent = pBuffer as PULONG;
    clrTransparent = *(pclrTransparent as PULONG);

    cRgnRects = 0;
    cMaxRgnRects = (4 * ((*pRect).bottom - (*pRect).top)) as ::core::ffi::c_int;
    cRgnDataSize = (core::mem::size_of::<RGNDATA>()
        + (cMaxRgnRects as usize) * core::mem::size_of::<RECT>()) as ::core::ffi::c_int;

    prgnData = HeapAlloc(GetProcessHeap(), 0, cRgnDataSize as SIZE_T) as PRGNDATA;

    prcCurrent = core::ptr::addr_of_mut!((*prgnData).Buffer) as *mut RECT;

    y = 0;
    while y < (*pRect).bottom {
        x = 0;
        while x < (*pRect).right {
            if *pclrCurrent != clrTransparent && PT_IN_RECT!(pRect, x, y) {
                xstart = x;
                while x < (*pRect).right {
                    if *pclrCurrent == clrTransparent || !PT_IN_RECT!(pRect, x, y) {
                        break;
                    }
                    x += 1;
                    pclrCurrent = pclrCurrent.offset(1);
                }

                SetRect(prcCurrent as LPRECT, xstart, y, x, y + 1);
                prcCurrent = prcCurrent.offset(1);
                cRgnRects += 1;

                if cRgnRects == cMaxRgnRects {
                    cMaxRgnRects *= 2;
                    cRgnDataSize = (core::mem::size_of::<RGNDATA>()
                        + (cMaxRgnRects as usize) * core::mem::size_of::<RECT>()) as ::core::ffi::c_int;
                    prgnData = HeapReAlloc(
                        GetProcessHeap(),
                        0,
                        prgnData as PVOID,
                        cRgnDataSize as SIZE_T,
                    ) as PRGNDATA;
                    prcCurrent = (core::ptr::addr_of_mut!((*prgnData).Buffer) as *mut RECT)
                        .offset(cRgnRects as isize);
                }
            } else {
                x += 1;
                pclrCurrent = pclrCurrent.offset(1);
            }
        }
        y += 1;
    }

    (*prgnData).rdh.dwSize = core::mem::size_of::<RGNDATAHEADER>() as DWORD;
    (*prgnData).rdh.iType = RDH_RECTANGLES;
    (*prgnData).rdh.nCount = cRgnRects as DWORD;
    (*prgnData).rdh.nRgnSize = cRgnDataSize as DWORD;
    (*prgnData).rdh.rcBound = *pRect;

    hrgnRet = ExtCreateRegion(core::ptr::null(), cRgnDataSize as DWORD, prgnData as *const RGNDATA);

    HeapFree(GetProcessHeap(), 0, prgnData as PVOID);

    hrgnRet
}
#[no_mangle]
pub unsafe extern "C" fn UXTHEME_GetImageBackBackgroundRegion(hTheme: HTHEME, hdc: HDC, iPartId: core::ffi::c_int, iStateId: core::ffi::c_int, pRect: LPCRECT, pRegion: *mut HRGN) -> HRESULT {
    let mut hbmp: HBITMAP;
    let mut dib: DIBSECTION = core::mem::zeroed::<DIBSECTION>();
    let mut clrTransparent: RGBQUAD = RGBQUAD {
        rgbBlue: 0xFF as BYTE,
        rgbGreen: 0x0 as BYTE,
        rgbRed: 0xFF as BYTE,
        rgbReserved: 0x0 as BYTE,
    };

    hbmp = UXTHEME_DrawThemePartToDib(hTheme, hdc, iPartId, iStateId, pRect);

    GetObjectW(
        hbmp as HANDLE,
        ::core::mem::size_of::<DIBSECTION>() as ::core::ffi::c_int,
        &raw mut dib as LPVOID,
    );

    *pRegion = UXTHEME_RegionFromDibBits(
        dib.dsBm.bmBits as *mut RGBQUAD,
        &raw mut clrTransparent,
        pRect,
    );

    DeleteObject(hbmp as HGDIOBJ);

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn GetThemeBackgroundRegion(hTheme: HTHEME, hdc: HDC, iPartId: core::ffi::c_int, iStateId: core::ffi::c_int, pRect: LPCRECT, pRegion: *mut HRGN) -> HRESULT {
    let mut hr: HRESULT = S_OK;
    let mut bgtype: core::ffi::c_int = (BT_BORDERFILL) as i32;

    TRACE!(b"(%p,%p,%d,%d)\n\0".as_ptr() as PCHAR, hTheme, hdc, iPartId, iStateId);
    if hTheme.is_null() {
        return E_HANDLE;
    }
    if pRect.is_null() || pRegion.is_null() {
        return E_POINTER;
    }

    GetThemeEnumValue(hTheme, iPartId, iStateId, (TMT_BGTYPE) as i32, &mut bgtype);
    if (bgtype) as u32 == BT_IMAGEFILE {
        hr = UXTHEME_GetImageBackBackgroundRegion(hTheme, hdc, iPartId, iStateId, pRect, pRegion);
    } else if (bgtype) as u32 == BT_BORDERFILL {
        *pRegion = CreateRectRgn((*pRect).left, (*pRect).top, (*pRect).right, (*pRect).bottom);
        if (*pRegion).is_null() {
            hr = HRESULT_FROM_WIN32!(GetLastError());
        }
    } else {
        FIXME!(b"Unknown background type\n\0".as_ptr() as PCHAR);
        hr = E_FAIL;
    }
    return hr;
}
unsafe extern "C" fn get_border_background_size(hTheme: HTHEME, iPartId: ::core::ffi::c_int, iStateId: ::core::ffi::c_int, eSize: THEMESIZE, psz: *mut POINT) -> HRESULT {
    let mut hr: HRESULT = S_OK;
    let mut bordersize: ::core::ffi::c_int = 1;

    if ({
        hr = GetThemeInt(hTheme, iPartId, iStateId, (TMT_BORDERSIZE) as i32, &raw mut bordersize);
        hr
    }) >= 0
    {
        (*psz).y = (2 * bordersize) as LONG;
        (*psz).x = (*psz).y;
        if eSize != TS_MIN {
            (*psz).x += 1;
            (*psz).y += 1;
        }
    }
    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn GetThemePartSize(hTheme: HTHEME, hdc: HDC, iPartId: core::ffi::c_int, iStateId: core::ffi::c_int, prc: *mut RECT, eSize: THEMESIZE, psz: *mut SIZE) -> HRESULT {
    let mut bgtype: core::ffi::c_int = (BT_BORDERFILL) as i32;
    let mut hr: HRESULT = S_OK;
    let mut size: POINT = POINT { x: 1 as LONG, y: 1 as LONG };

    if hTheme.is_null() {
        return E_HANDLE;
    }

    GetThemeEnumValue(hTheme, iPartId, iStateId, TMT_BGTYPE as core::ffi::c_int, core::ptr::addr_of_mut!(bgtype));
    if (bgtype) as u32 == BT_NONE {
        /* do nothing */
    } else if (bgtype) as u32 == BT_IMAGEFILE {
        hr = get_image_part_size(hTheme, hdc, iPartId, iStateId, prc, eSize, core::ptr::addr_of_mut!(size));
    } else if (bgtype) as u32 == BT_BORDERFILL {
        hr = get_border_background_size(hTheme, iPartId, iStateId, eSize, core::ptr::addr_of_mut!(size));
    } else {
        FIXME!(b"Unknown background type\n\0".as_ptr() as PCHAR);
        hr = E_FAIL;
    }
    (*psz).cx = size.x;
    (*psz).cy = size.y;
    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn GetThemeTextExtent(
    hTheme: HTHEME,
    hdc: HDC,
    iPartId: ::core::ffi::c_int,
    iStateId: ::core::ffi::c_int,
    pszText: LPCWSTR,
    iCharCount: ::core::ffi::c_int,
    dwTextFlags: DWORD,
    pBoundingRect: *const RECT,
    pExtentRect: *mut RECT,
) -> HRESULT {
    let mut hr: HRESULT;
    let mut hFont: HFONT = core::ptr::null_mut();
    let mut oldFont: HGDIOBJ = core::ptr::null_mut();
    let mut logfont: LOGFONTW = core::mem::zeroed();
    let mut rt: RECT = RECT {
        left: 0,
        top: 0,
        right: 0xFFFF,
        bottom: 0xFFFF,
    };

    WINE_TRACE!("%d %d: stub\n", iPartId, iStateId);

    if hTheme.is_null() {
        return E_HANDLE;
    }

    if !pBoundingRect.is_null() {
        rt = *pBoundingRect;
    }

    hr = GetThemeFont(
        hTheme,
        hdc,
        iPartId,
        iStateId,
        (TMT_FONT) as i32,
        &mut logfont,
    );
    if hr >= 0 {
        hFont = CreateFontIndirectW(&mut logfont);
        if hFont.is_null() {
            WINE_TRACE!("Failed to create font\n");
        }
    }

    if !hFont.is_null() {
        oldFont = SelectObject(hdc, hFont as HGDIOBJ);
    }

    DrawTextW(
        hdc,
        pszText,
        iCharCount,
        &mut rt,
        dwTextFlags | DT_CALCRECT,
    );
    *pExtentRect = rt;

    if !hFont.is_null() {
        SelectObject(hdc, oldFont);
        DeleteObject((hFont).cast());
    }
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn GetThemeTextMetrics(
    hTheme: HTHEME,
    hdc: HDC,
    iPartId: ::core::ffi::c_int,
    iStateId: ::core::ffi::c_int,
    ptm: *mut TEXTMETRICW,
) -> HRESULT {
    let mut hr: HRESULT;
    let mut hFont: HFONT = core::ptr::null_mut();
    let mut oldFont: HGDIOBJ = core::ptr::null_mut();
    let mut logfont: LOGFONTW = core::mem::zeroed();

    if hTheme.is_null() {
        return E_HANDLE;
    }

    hr = GetThemeFont(
        hTheme,
        hdc,
        iPartId,
        iStateId,
        TMT_FONT as ::core::ffi::c_int,
        &mut logfont,
    );
    if hr >= 0 {
        hFont = CreateFontIndirectW(&mut logfont);
        if hFont.is_null() {
        }
    }
    if !hFont.is_null() {
        oldFont = SelectObject(hdc, hFont as HGDIOBJ);
    }

    if GetTextMetricsW(hdc, ptm as LPTEXTMETRICW) == 0 {
        hr = HRESULT_FROM_WIN32!(GetLastError());
    }

    if !hFont.is_null() {
        SelectObject(hdc, oldFont);
        DeleteObject(hFont as HGDIOBJ);
    }
    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn IsThemeBackgroundPartiallyTransparent(hTheme: HTHEME, iPartId: core::ffi::c_int, iStateId: core::ffi::c_int) -> BOOL {
    let mut bgtype: core::ffi::c_int = (BT_BORDERFILL) as i32;
    let mut rect: RECT = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    let mut bmpSrc: HBITMAP = core::ptr::null_mut();
    let mut rcSrc: RECT = core::mem::zeroed();
    let mut hasAlpha: BOOL = 0;
    let mut transparent: INT = 0;
    let mut transparentcolor: COLORREF = 0;

    if hTheme.is_null() {
        return (FALSE) as BOOL;
    }

    GetThemeEnumValue(hTheme, iPartId, iStateId, (TMT_BGTYPE) as i32, &mut bgtype);

    {
        if bgtype == BT_NONE as core::ffi::c_int {
            return TRUE as BOOL;
        }
    }
    if (bgtype) as u32 != BT_IMAGEFILE {
        return (FALSE) as BOOL;
    }

    if (UXTHEME_LoadImage(hTheme, core::ptr::null_mut(), iPartId, iStateId, &mut rect, (FALSE) as BOOL, &mut bmpSrc, &mut rcSrc, &mut hasAlpha)) < 0 {
        return (FALSE) as BOOL;
    }

    get_transparency(hTheme, iPartId, iStateId, hasAlpha, &mut transparent, &mut transparentcolor, (FALSE) as BOOL);
    (transparent != (ALPHABLEND_NONE as INT)) as BOOL
}


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * Win32 5.1 Theme drawing
//  *
//  * Copyright (C) 2003 Kevin Koltzau
//  *
//  * This library is free software; you can redistribute it and/or
//  * modify it under the terms of the GNU Lesser General Public
//  * License as published by the Free Software Foundation; either
//  * version 2.1 of the License, or (at your option) any later version.
//  *
//  * This library is distributed in the hope that it will be useful,
//  * but WITHOUT ANY WARRANTY; without even the implied warranty of
//  * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the GNU
//  * Lesser General Public License for more details.
//  *
//  * You should have received a copy of the GNU Lesser General Public
//  * License along with this library; if not, write to the Free Software
//  * Foundation, Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301, USA
//  */
//
// #include "uxthemep.h"
//
// #include <stdlib.h>
//
// /***********************************************************************
//  * Defines and global variables
//  */
//
// extern ATOM atDialogThemeEnabled;
//
// /***********************************************************************/
//
// /***********************************************************************
//  *      EnableThemeDialogTexture                            (UXTHEME.@)
//  */
// HRESULT WINAPI EnableThemeDialogTexture(HWND hwnd, DWORD dwFlags)
// {
//     static const WCHAR szTab[] = { 'T','a','b',0 };
//     BOOL res;
//
//     TRACE("(%p,0x%08x\n", hwnd, dwFlags);
//     res = SetPropW (hwnd, (LPCWSTR)MAKEINTATOM(atDialogThemeEnabled),
//                     UlongToHandle(dwFlags|0x80000000));
//         /* 0x80000000 serves as a "flags set" flag */
//     if (!res)
//           return HRESULT_FROM_WIN32(GetLastError());
//     if (dwFlags & ETDT_USETABTEXTURE)
//         return SetWindowTheme (hwnd, NULL, szTab);
//     else
//         return S_OK;
// }
//
// /***********************************************************************
//  *      IsThemeDialogTextureEnabled                         (UXTHEME.@)
//  */
// BOOL WINAPI IsThemeDialogTextureEnabled(HWND hwnd)
// {
//     DWORD dwDialogTextureFlags;
//     TRACE("(%p)\n", hwnd);
//
//     dwDialogTextureFlags = HandleToUlong( GetPropW( hwnd, (LPCWSTR)MAKEINTATOM(atDialogThemeEnabled) ));
//     if (dwDialogTextureFlags == 0)
//         /* Means EnableThemeDialogTexture wasn't called for this dialog */
//         return FALSE;
//
//     return (dwDialogTextureFlags & ETDT_ENABLE) && !(dwDialogTextureFlags & ETDT_DISABLE);
// }
//
// /***********************************************************************
//  *      DrawThemeParentBackground                           (UXTHEME.@)
//  */
// HRESULT WINAPI DrawThemeParentBackground(HWND hwnd, HDC hdc, RECT *prc)
// {
//     RECT rt;
//     POINT org;
//     HWND hParent;
//     HRGN clip = NULL;
//     int hasClip = -1;
//
//     TRACE("(%p,%p,%p)\n", hwnd, hdc, prc);
//
//     if (!IsWindow(hwnd) || !hdc)
//         return E_HANDLE;
//
//     if (prc && IsBadReadPtr (prc, sizeof(RECT)))
//         return E_POINTER;
//
//     hParent = GetParent(hwnd);
//     if(!hParent)
//         return S_OK;
//
//     if(prc) {
//         rt = *prc;
//         MapWindowPoints(hwnd, hParent, (LPPOINT)&rt, 2);
//
//         clip = CreateRectRgn(0,0,1,1);
//         hasClip = GetClipRgn(hdc, clip);
//         if(hasClip == -1)
//             TRACE("Failed to get original clipping region\n");
//         else
//             IntersectClipRect(hdc, prc->left, prc->top, prc->right, prc->bottom);
//     }
//     else {
//         GetClientRect(hwnd, &rt);
//         MapWindowPoints(hwnd, hParent, (LPPOINT)&rt, 2);
//     }
//
//     OffsetViewportOrgEx(hdc, -rt.left, -rt.top, &org);
//
//     SendMessageW(hParent, WM_ERASEBKGND, (WPARAM)hdc, 0);
//     SendMessageW(hParent, WM_PRINTCLIENT, (WPARAM)hdc, PRF_CLIENT);
//
//     SetViewportOrgEx(hdc, org.x, org.y, NULL);
//     if(prc) {
//         if(hasClip == 0)
//             SelectClipRgn(hdc, NULL);
//         else if(hasClip == 1)
//             SelectClipRgn(hdc, clip);
//         DeleteObject(clip);
//     }
//     return S_OK;
// }
//
//
// /***********************************************************************
//  *      DrawThemeBackground                                 (UXTHEME.@)
//  */
// HRESULT WINAPI DrawThemeBackground(HTHEME hTheme, HDC hdc, int iPartId,
//                                    int iStateId, const RECT *pRect,
//                                    const RECT *pClipRect)
// {
//     DTBGOPTS opts;
//     opts.dwSize = sizeof(DTBGOPTS);
//     opts.dwFlags = 0;
//     if(pClipRect) {
//         opts.dwFlags |= DTBG_CLIPRECT;
//         opts.rcClip = *pClipRect;
//     }
//     return DrawThemeBackgroundEx(hTheme, hdc, iPartId, iStateId, pRect, &opts);
// }
//
// /***********************************************************************
//  *      UXTHEME_SelectImage
//  *
//  * Select the image to use
//  */
// static PTHEME_PROPERTY UXTHEME_SelectImage(HTHEME hTheme, HDC hdc, int iPartId, int iStateId, const RECT *pRect, BOOL glyph)
// {
//     PTHEME_CLASS pClass;
//     PTHEME_PROPERTY tp;
//     int imageselecttype = IST_NONE;
//     int i;
//     int image;
//
//     if(glyph)
//         image = TMT_GLYPHIMAGEFILE;
//     else
//         image = TMT_IMAGEFILE;
//
//     pClass = ValidateHandle(hTheme);
//     if((tp=MSSTYLES_FindProperty(pClass, iPartId, iStateId, TMT_FILENAME, image)))
//         return tp;
//     GetThemeEnumValue(hTheme, iPartId, iStateId, TMT_IMAGESELECTTYPE, &imageselecttype);
//
//     if(imageselecttype == IST_DPI) {
//         int reqdpi = 0;
//         int screendpi = GetDeviceCaps(hdc, LOGPIXELSX);
//         for(i=4; i>=0; i--) {
//             reqdpi = 0;
//             if(SUCCEEDED(GetThemeInt(hTheme, iPartId, iStateId, i + TMT_MINDPI1, &reqdpi))) {
//                 if(reqdpi != 0 && screendpi >= reqdpi) {
//                     TRACE("Using %d DPI, image %d\n", reqdpi, i + TMT_IMAGEFILE1);
//                     return MSSTYLES_FindProperty(pClass, iPartId, iStateId, TMT_FILENAME, i + TMT_IMAGEFILE1);
//                 }
//             }
//         }
//         /* If an image couldn't be selected, choose the first one */
//         return MSSTYLES_FindProperty(pClass, iPartId, iStateId, TMT_FILENAME, TMT_IMAGEFILE1);
//     }
//     else if(imageselecttype == IST_SIZE) {
//         POINT size = {pRect->right-pRect->left, pRect->bottom-pRect->top};
//         POINT reqsize;
//         for(i=4; i>=0; i--) {
//             PTHEME_PROPERTY fileProp =
//                 MSSTYLES_FindProperty(pClass, iPartId, iStateId, TMT_FILENAME, i + TMT_IMAGEFILE1);
//             if (!fileProp) continue;
//             if(FAILED(GetThemePosition(hTheme, iPartId, iStateId, i + TMT_MINSIZE1, &reqsize))) {
//                 /* fall back to size of Nth image */
//                 WCHAR szPath[MAX_PATH];
//                 int imagelayout = IL_HORIZONTAL;
//                 int imagecount = 1;
//                 BITMAP bmp;
//                 HBITMAP hBmp;
//                 BOOL hasAlpha;
//
//                 lstrcpynW(szPath, fileProp->lpValue,
//                     min(fileProp->dwValueLen+1, sizeof(szPath)/sizeof(szPath[0])));
//                 hBmp = MSSTYLES_LoadBitmap(pClass, szPath, &hasAlpha);
//                 if(!hBmp) continue;
//
//                 GetThemeEnumValue(hTheme, iPartId, iStateId, TMT_IMAGELAYOUT, &imagelayout);
//                 GetThemeInt(hTheme, iPartId, iStateId, TMT_IMAGECOUNT, &imagecount);
//
//                 GetObjectW(hBmp, sizeof(bmp), &bmp);
//                 if(imagelayout == IL_VERTICAL) {
//                     reqsize.x = bmp.bmWidth;
//                     reqsize.y = bmp.bmHeight/imagecount;
//                 }
//                 else {
//                     reqsize.x = bmp.bmWidth/imagecount;
//                     reqsize.y = bmp.bmHeight;
//                 }
//             }
//             if(reqsize.x <= size.x && reqsize.y <= size.y) {
//                 TRACE("Using image size %dx%d, image %d\n", reqsize.x, reqsize.y, i + TMT_IMAGEFILE1);
//                 return fileProp;
//             }
//         }
//         /* If an image couldn't be selected, choose the smallest one */
//         return MSSTYLES_FindProperty(pClass, iPartId, iStateId, TMT_FILENAME, TMT_IMAGEFILE1);
//     }
//     return NULL;
// }
//
// /***********************************************************************
//  *      UXTHEME_LoadImage
//  *
//  * Load image for part/state
//  */
// HRESULT UXTHEME_LoadImage(HTHEME hTheme, HDC hdc, int iPartId, int iStateId, const RECT *pRect, BOOL glyph,
//                           HBITMAP *hBmp, RECT *bmpRect, BOOL* hasImageAlpha)
// {
//     int imagelayout = IL_HORIZONTAL;
//     int imagecount = 1;
//     int imagenum;
//     BITMAP bmp;
//     WCHAR szPath[MAX_PATH];
//     PTHEME_PROPERTY tp;
//     PTHEME_CLASS pClass;
//
//     pClass = ValidateHandle(hTheme);
//     if (!pClass)
//             return E_HANDLE;
//
//     tp = UXTHEME_SelectImage(hTheme, hdc, iPartId, iStateId, pRect, glyph);
//     if(!tp) {
//         FIXME("Couldn't determine image for part/state %d/%d, invalid theme?\n", iPartId, iStateId);
//         return E_PROP_ID_UNSUPPORTED;
//     }
//     lstrcpynW(szPath, tp->lpValue, min(tp->dwValueLen+1, sizeof(szPath)/sizeof(szPath[0])));
//     *hBmp = MSSTYLES_LoadBitmap(pClass, szPath, hasImageAlpha);
//     if(!*hBmp) {
//         TRACE("Failed to load bitmap %s\n", debugstr_w(szPath));
//         return HRESULT_FROM_WIN32(GetLastError());
//     }
//
//     GetThemeEnumValue(hTheme, iPartId, iStateId, TMT_IMAGELAYOUT, &imagelayout);
//     GetThemeInt(hTheme, iPartId, iStateId, TMT_IMAGECOUNT, &imagecount);
//
//     imagenum = max (min (imagecount, iStateId), 1) - 1;
//     GetObjectW(*hBmp, sizeof(bmp), &bmp);
//
//     if(imagecount < 1) imagecount = 1;
//
//     if(imagelayout == IL_VERTICAL) {
//         int height = bmp.bmHeight/imagecount;
//         bmpRect->left = 0;
//         bmpRect->right = bmp.bmWidth;
//         bmpRect->top = imagenum * height;
//         bmpRect->bottom = bmpRect->top + height;
//     }
//     else {
//         int width = bmp.bmWidth/imagecount;
//         bmpRect->left = imagenum * width;
//         bmpRect->right = bmpRect->left + width;
//         bmpRect->top = 0;
//         bmpRect->bottom = bmp.bmHeight;
//     }
//     return S_OK;
// }
//
// /* Get transparency parameters passed to UXTHEME_StretchBlt() - the parameters
//  * depend on whether the image has full alpha  or whether it is
//  * color-transparent or just opaque. */
// static inline void get_transparency (HTHEME hTheme, int iPartId, int iStateId,
//                                      BOOL hasImageAlpha, INT* transparent,
//                                      COLORREF* transparentcolor, BOOL glyph)
// {
//     if (hasImageAlpha)
//     {
//         *transparent = ALPHABLEND_FULL;
//         *transparentcolor = RGB (255, 0, 255);
//     }
//     else
//     {
//         BOOL trans = FALSE;
//         GetThemeBool(hTheme, iPartId, iStateId,
//             glyph ? TMT_GLYPHTRANSPARENT : TMT_TRANSPARENT, &trans);
//         if(trans) {
//             *transparent = ALPHABLEND_BINARY;
//             if(FAILED(GetThemeColor(hTheme, iPartId, iStateId,
//                 glyph ? TMT_GLYPHTRANSPARENTCOLOR : TMT_TRANSPARENTCOLOR,
//                 transparentcolor))) {
//                 /* If image is transparent, but no color was specified, use magenta */
//                 *transparentcolor = RGB(255, 0, 255);
//             }
//         }
//         else
//             *transparent = ALPHABLEND_NONE;
//     }
// }
//
// /***********************************************************************
//  *      UXTHEME_DrawImageGlyph
//  *
//  * Draw an imagefile glyph
//  */
// static HRESULT UXTHEME_DrawImageGlyph(HTHEME hTheme, HDC hdc, int iPartId,
//                                int iStateId, RECT *pRect,
//                                const DTBGOPTS *pOptions)
// {
//     HRESULT hr;
//     HBITMAP bmpSrc = NULL;
//     RECT rcSrc;
//     INT transparent = 0;
//     COLORREF transparentcolor;
//     int valign = VA_CENTER;
//     int halign = HA_CENTER;
//     POINT dstSize;
//     POINT srcSize;
//     BOOL hasAlpha;
//     RECT rcDst;
//     GDI_DRAW_STREAM DrawStream;
//
//     hr = UXTHEME_LoadImage(hTheme, hdc, iPartId, iStateId, pRect, TRUE,
//         &bmpSrc, &rcSrc, &hasAlpha);
//     if(FAILED(hr)) return hr;
//
//     dstSize.x = pRect->right-pRect->left;
//     dstSize.y = pRect->bottom-pRect->top;
//     srcSize.x = rcSrc.right-rcSrc.left;
//     srcSize.y = rcSrc.bottom-rcSrc.top;
//
//     get_transparency (hTheme, iPartId, iStateId, hasAlpha, &transparent,
//         &transparentcolor, TRUE);
//     GetThemeEnumValue(hTheme, iPartId, iStateId, TMT_VALIGN, &valign);
//     GetThemeEnumValue(hTheme, iPartId, iStateId, TMT_HALIGN, &halign);
//
//     rcDst = *pRect;
//     if(halign == HA_CENTER)      rcDst.left += (dstSize.x/2)-(srcSize.x/2);
//     else if(halign == HA_RIGHT)  rcDst.left += dstSize.x-srcSize.x;
//     if(valign == VA_CENTER)      rcDst.top += (dstSize.y/2)-(srcSize.y/2);
//     else if(valign == VA_BOTTOM) rcDst.top += dstSize.y-srcSize.y;
//
//     rcDst.right = rcDst.left + srcSize.x;
//     rcDst.bottom = rcDst.top + srcSize.y;
//
//     DrawStream.signature = 0x44727753;
//     DrawStream.reserved = 0;
//     DrawStream.unknown1 = 1;
//     DrawStream.unknown2 = 9;
//     DrawStream.hDC = hdc;
//     DrawStream.hImage = bmpSrc;
//     DrawStream.crTransparent = transparentcolor;
//     DrawStream.rcSrc = rcSrc;
//     DrawStream.rcDest = rcDst;
//     DrawStream.leftSizingMargin = 0;
//     DrawStream.rightSizingMargin = 0;
//     DrawStream.topSizingMargin = 0;
//     DrawStream.bottomSizingMargin = 0;
//     DrawStream.drawOption = DS_TRUESIZE;
//
//     if (transparent == ALPHABLEND_FULL)
//         DrawStream.drawOption |= DS_TRANSPARENTALPHA;
//     else if (transparent == ALPHABLEND_BINARY)
//         DrawStream.drawOption |= DS_TRANSPARENTCLR;
//
//     GdiDrawStream(hdc, sizeof(DrawStream), &DrawStream);
//     return HRESULT_FROM_WIN32(GetLastError());
// }
//
// /***********************************************************************
//  *      UXTHEME_DrawImageGlyph
//  *
//  * Draw glyph on top of background, if appropriate
//  */
// static HRESULT UXTHEME_DrawGlyph(HTHEME hTheme, HDC hdc, int iPartId,
//                                     int iStateId, RECT *pRect,
//                                     const DTBGOPTS *pOptions)
// {
//     int glyphtype = GT_NONE;
//
//     GetThemeEnumValue(hTheme, iPartId, iStateId, TMT_GLYPHTYPE, &glyphtype);
//
//     if(glyphtype == GT_IMAGEGLYPH) {
//         return UXTHEME_DrawImageGlyph(hTheme, hdc, iPartId, iStateId, pRect, pOptions);
//     }
//     else if(glyphtype == GT_FONTGLYPH) {
//         /* I don't know what a font glyph is, I've never seen it used in any themes */
//         FIXME("Font glyph\n");
//     }
//     return S_OK;
// }
//
// /***********************************************************************
//  * get_image_part_size
//  *
//  * Used by GetThemePartSize and UXTHEME_DrawImageBackground
//  */
// static HRESULT get_image_part_size (HTHEME hTheme, HDC hdc, int iPartId,
//                                     int iStateId, RECT *prc, THEMESIZE eSize,
//                                     POINT *psz)
// {
//     HRESULT hr = S_OK;
//     HBITMAP bmpSrc;
//     RECT rcSrc;
//     BOOL hasAlpha;
//
//     hr = UXTHEME_LoadImage(hTheme, hdc, iPartId, iStateId, prc, FALSE,
//         &bmpSrc, &rcSrc, &hasAlpha);
//     if (FAILED(hr)) return hr;
//
//     switch (eSize)
//     {
//         case TS_DRAW:
//             if (prc != NULL)
//             {
//                 RECT rcDst;
//                 POINT dstSize;
//                 POINT srcSize;
//                 int sizingtype = ST_STRETCH;
//                 BOOL uniformsizing = FALSE;
//
//                 rcDst = *prc;
//
//                 dstSize.x = rcDst.right-rcDst.left;
//                 dstSize.y = rcDst.bottom-rcDst.top;
//                 srcSize.x = rcSrc.right-rcSrc.left;
//                 srcSize.y = rcSrc.bottom-rcSrc.top;
//
//                 GetThemeBool(hTheme, iPartId, iStateId, TMT_UNIFORMSIZING, &uniformsizing);
//                 if(uniformsizing) {
//                     /* Scale height and width equally */
//                     if (dstSize.x*srcSize.y < dstSize.y*srcSize.x)
//                     {
//                         dstSize.y = MulDiv (srcSize.y, dstSize.x, srcSize.x);
//                         rcDst.bottom = rcDst.top + dstSize.y;
//                     }
//                     else
//                     {
//                         dstSize.x = MulDiv (srcSize.x, dstSize.y, srcSize.y);
//                         rcDst.right = rcDst.left + dstSize.x;
//                     }
//                 }
//
//                 GetThemeEnumValue(hTheme, iPartId, iStateId, TMT_SIZINGTYPE, &sizingtype);
//                 if(sizingtype == ST_TRUESIZE) {
//                     int truesizestretchmark = 100;
//
//                     if(dstSize.x < 0 || dstSize.y < 0) {
//                         BOOL mirrorimage = TRUE;
//                         GetThemeBool(hTheme, iPartId, iStateId, TMT_MIRRORIMAGE, &mirrorimage);
//                         if(mirrorimage) {
//                             if(dstSize.x < 0) {
//                                 rcDst.left += dstSize.x;
//                                 rcDst.right += dstSize.x;
//                             }
//                             if(dstSize.y < 0) {
//                                 rcDst.top += dstSize.y;
//                                 rcDst.bottom += dstSize.y;
//                             }
//                         }
//                     }
//                     /* Whatever TrueSizeStretchMark does - it does not seem to
//                      * be what's outlined below. It appears as if native
//                      * uxtheme always stretches if dest is smaller than source
//                      * (ie as if TrueSizeStretchMark==100 with the code below) */
//                     if(dstSize.x < 0 || dstSize.y < 0 ||
//                       (MulDiv(srcSize.x, 100, dstSize.x) > truesizestretchmark &&
//                       MulDiv(srcSize.y, 100, dstSize.y) > truesizestretchmark)) {
//                         memcpy (psz, &dstSize, sizeof (SIZE));
//                     }
//                     else {
//                         memcpy (psz, &srcSize, sizeof (SIZE));
//                     }
//                 }
//                 else
//                 {
//                     psz->x = abs(dstSize.x);
//                     psz->y = abs(dstSize.y);
//                 }
//                 break;
//             }
//             /* else fall through */
//         case TS_MIN:
//             /* FIXME: couldn't figure how native uxtheme computes min size */
//         case TS_TRUE:
//             psz->x = rcSrc.right - rcSrc.left;
//             psz->y = rcSrc.bottom - rcSrc.top;
//             break;
//     }
//     return hr;
// }
//
// /***********************************************************************
//  *      UXTHEME_DrawImageBackground
//  *
//  * Draw an imagefile background
//  */
// static HRESULT UXTHEME_DrawImageBackground(HTHEME hTheme, HDC hdc, int iPartId,
//                                     int iStateId, RECT *pRect,
//                                     const DTBGOPTS *pOptions)
// {
//     HRESULT hr = S_OK;
//     HBITMAP bmpSrc;
//     RECT rcSrc;
//     RECT rcDst;
//     POINT dstSize;
//     POINT drawSize;
//     int sizingtype = ST_STRETCH;
//     INT transparent;
//     COLORREF transparentcolor = 0;
//     BOOL hasAlpha;
//     MARGINS sm;
//     GDI_DRAW_STREAM DrawStream;
//
//     hr = UXTHEME_LoadImage(hTheme, hdc, iPartId, iStateId, pRect, FALSE, &bmpSrc, &rcSrc, &hasAlpha);
//     if(FAILED(hr))
//         return hr;
//     get_transparency (hTheme, iPartId, iStateId, hasAlpha, &transparent, &transparentcolor, FALSE);
//
//     rcDst = *pRect;
//     dstSize.x = rcDst.right-rcDst.left;
//     dstSize.y = rcDst.bottom-rcDst.top;
//
//     GetThemeMargins(hTheme, hdc, iPartId, iStateId, TMT_SIZINGMARGINS, NULL, &sm);
//     GetThemeEnumValue(hTheme, iPartId, iStateId, TMT_SIZINGTYPE, &sizingtype);
//
//     /*FIXME: Is this ever used? */
//     /*GetThemeBool(hTheme, iPartId, iStateId, TMT_BORDERONLY, &borderonly);*/
//
//     if(sizingtype == ST_TRUESIZE) {
//         int valign = VA_CENTER, halign = HA_CENTER;
//
//         get_image_part_size (hTheme, hdc, iPartId, iStateId, pRect, TS_DRAW, &drawSize);
//         GetThemeEnumValue(hTheme, iPartId, iStateId, TMT_VALIGN, &valign);
//         GetThemeEnumValue(hTheme, iPartId, iStateId, TMT_HALIGN, &halign);
//
//         if (halign == HA_CENTER)
//             rcDst.left += (dstSize.x/2)-(drawSize.x/2);
//         else if (halign == HA_RIGHT)
//             rcDst.left = rcDst.right - drawSize.x;
//         if (valign == VA_CENTER)
//             rcDst.top  += (dstSize.y/2)-(drawSize.y/2);
//         else if (valign == VA_BOTTOM)
//             rcDst.top = rcDst.bottom - drawSize.y;
//         rcDst.right = rcDst.left + drawSize.x;
//         rcDst.bottom = rcDst.top + drawSize.y;
//         *pRect = rcDst;
//     }
//
//     DrawStream.signature = 0x44727753;
//     DrawStream.reserved = 0;
//     DrawStream.unknown1 = 1;
//     DrawStream.unknown2 = 9;
//     DrawStream.hDC = hdc;
//     DrawStream.hImage = bmpSrc;
//     DrawStream.crTransparent = transparentcolor;
//     DrawStream.rcSrc = rcSrc;
//     DrawStream.rcDest = rcDst;
//     DrawStream.leftSizingMargin = sm.cxLeftWidth;
//     DrawStream.rightSizingMargin = sm.cxRightWidth;
//     DrawStream.topSizingMargin = sm.cyTopHeight;
//     DrawStream.bottomSizingMargin = sm.cyBottomHeight;
//     DrawStream.drawOption = 0;
//
//     if (transparent == ALPHABLEND_FULL)
//         DrawStream.drawOption |= DS_TRANSPARENTALPHA;
//     else if (transparent == ALPHABLEND_BINARY)
//         DrawStream.drawOption |= DS_TRANSPARENTCLR;
//
//     if (sizingtype == ST_TILE)
//         DrawStream.drawOption |= DS_TILE;
//     else if (sizingtype == ST_TRUESIZE)
//         DrawStream.drawOption |= DS_TRUESIZE;
//
//     GdiDrawStream(hdc, sizeof(DrawStream), &DrawStream);
//     return HRESULT_FROM_WIN32(GetLastError());
// }
//
// /***********************************************************************
//  *      UXTHEME_DrawBorderRectangle
//  *
//  * Draw the bounding rectangle for a borderfill background
//  */
// static HRESULT UXTHEME_DrawBorderRectangle(HTHEME hTheme, HDC hdc, int iPartId,
//                                     int iStateId, RECT *pRect,
//                                     const DTBGOPTS *pOptions)
// {
//     HRESULT hr = S_OK;
//     HPEN hPen;
//     HGDIOBJ oldPen;
//     COLORREF bordercolor = RGB(0,0,0);
//     int bordersize = 1;
//
//     GetThemeInt(hTheme, iPartId, iStateId, TMT_BORDERSIZE, &bordersize);
//     if(bordersize > 0) {
//         POINT ptCorners[5];
//         ptCorners[0].x = pRect->left;
//         ptCorners[0].y = pRect->top;
//         ptCorners[1].x = pRect->right-1;
//         ptCorners[1].y = pRect->top;
//         ptCorners[2].x = pRect->right-1;
//         ptCorners[2].y = pRect->bottom-1;
//         ptCorners[3].x = pRect->left;
//         ptCorners[3].y = pRect->bottom-1;
//         ptCorners[4].x = pRect->left;
//         ptCorners[4].y = pRect->top;
//
//         InflateRect(pRect, -bordersize, -bordersize);
//         if(pOptions->dwFlags & DTBG_OMITBORDER)
//             return S_OK;
//         GetThemeColor(hTheme, iPartId, iStateId, TMT_BORDERCOLOR, &bordercolor);
//         hPen = CreatePen(PS_SOLID, bordersize, bordercolor);
//         if(!hPen)
//             return HRESULT_FROM_WIN32(GetLastError());
//         oldPen = SelectObject(hdc, hPen);
//
//         if(!Polyline(hdc, ptCorners, 5))
//             hr = HRESULT_FROM_WIN32(GetLastError());
//
//         SelectObject(hdc, oldPen);
//         DeleteObject(hPen);
//     }
//     return hr;
// }
//
// /***********************************************************************
//  *      UXTHEME_DrawBackgroundFill
//  *
//  * Fill a borderfill background rectangle
//  */
// static HRESULT UXTHEME_DrawBackgroundFill(HTHEME hTheme, HDC hdc, int iPartId,
//                                    int iStateId, RECT *pRect,
//                                    const DTBGOPTS *pOptions)
// {
//     HRESULT hr = S_OK;
//     int filltype = FT_SOLID;
//
//     TRACE("(%d,%d,%d)\n", iPartId, iStateId, pOptions->dwFlags);
//
//     if(pOptions->dwFlags & DTBG_OMITCONTENT)
//         return S_OK;
//
//     GetThemeEnumValue(hTheme, iPartId, iStateId, TMT_FILLTYPE, &filltype);
//
//     if(filltype == FT_SOLID) {
//         HBRUSH hBrush;
//         COLORREF fillcolor = RGB(255,255,255);
//
//         GetThemeColor(hTheme, iPartId, iStateId, TMT_FILLCOLOR, &fillcolor);
//         hBrush = CreateSolidBrush(fillcolor);
//         if(!FillRect(hdc, pRect, hBrush))
//             hr = HRESULT_FROM_WIN32(GetLastError());
//         DeleteObject(hBrush);
//     }
//     else if(filltype == FT_VERTGRADIENT || filltype == FT_HORZGRADIENT) {
//         /* FIXME: This only accounts for 2 gradient colors (out of 5) and ignores
//             the gradient ratios (no idea how those work)
//             Few themes use this, and the ones I've seen only use 2 colors with
//             a gradient ratio of 0 and 255 respectively
//         */
//
//         COLORREF gradient1 = RGB(0,0,0);
//         COLORREF gradient2 = RGB(255,255,255);
//         TRIVERTEX vert[2];
//         GRADIENT_RECT gRect;
//
//         FIXME("Gradient implementation not complete\n");
//
//         GetThemeColor(hTheme, iPartId, iStateId, TMT_GRADIENTCOLOR1, &gradient1);
//         GetThemeColor(hTheme, iPartId, iStateId, TMT_GRADIENTCOLOR2, &gradient2);
//
//         vert[0].x     = pRect->left;
//         vert[0].y     = pRect->top;
//         vert[0].Red   = GetRValue(gradient1) << 8;
//         vert[0].Green = GetGValue(gradient1) << 8;
//         vert[0].Blue  = GetBValue(gradient1) << 8;
//         vert[0].Alpha = 0xff00;
//
//         vert[1].x     = pRect->right;
//         vert[1].y     = pRect->bottom;
//         vert[1].Red   = GetRValue(gradient2) << 8;
//         vert[1].Green = GetGValue(gradient2) << 8;
//         vert[1].Blue  = GetBValue(gradient2) << 8;
//         vert[1].Alpha = 0xff00;
//
//         gRect.UpperLeft  = 0;
//         gRect.LowerRight = 1;
//         GradientFill(hdc,vert,2,&gRect,1,filltype==FT_HORZGRADIENT?GRADIENT_FILL_RECT_H:GRADIENT_FILL_RECT_V);
//     }
//     else if(filltype == FT_RADIALGRADIENT) {
//         /* I've never seen this used in a theme */
//         FIXME("Radial gradient\n");
//     }
//     else if(filltype == FT_TILEIMAGE) {
//         /* I've never seen this used in a theme */
//         FIXME("Tile image\n");
//     }
//     return hr;
// }
//
// /***********************************************************************
//  *      UXTHEME_DrawBorderBackground
//  *
//  * Draw an imagefile background
//  */
// static HRESULT UXTHEME_DrawBorderBackground(HTHEME hTheme, HDC hdc, int iPartId,
//                                      int iStateId, const RECT *pRect,
//                                      const DTBGOPTS *pOptions)
// {
//     HRESULT hr;
//     RECT rt;
//
//     rt = *pRect;
//
//     hr = UXTHEME_DrawBorderRectangle(hTheme, hdc, iPartId, iStateId, &rt, pOptions);
//     if(FAILED(hr))
//         return hr;
//     return UXTHEME_DrawBackgroundFill(hTheme, hdc, iPartId, iStateId, &rt, pOptions);
// }
//
// /***********************************************************************
//  *      DrawThemeBackgroundEx                               (UXTHEME.@)
//  */
// HRESULT WINAPI DrawThemeBackgroundEx(HTHEME hTheme, HDC hdc, int iPartId,
//                                      int iStateId, const RECT *pRect,
//                                      const DTBGOPTS *pOptions)
// {
//     HRESULT hr;
//     const DTBGOPTS defaultOpts = {sizeof(DTBGOPTS), 0, {0,0,0,0}};
//     const DTBGOPTS *opts;
//     HRGN clip = NULL;
//     int hasClip = -1;
//     int bgtype = BT_BORDERFILL;
//     RECT rt;
//
//     TRACE("(%p,%p,%d,%d,%d,%d)\n", hTheme, hdc, iPartId, iStateId,pRect->left,pRect->top);
//     if(!hTheme)
//         return E_HANDLE;
//
//     GetThemeEnumValue(hTheme, iPartId, iStateId, TMT_BGTYPE, &bgtype);
//     if (bgtype == BT_NONE) return S_OK;
//
//     /* Ensure we have a DTBGOPTS structure available, simplifies some of the code */
//     opts = pOptions;
//     if(!opts) opts = &defaultOpts;
//
//     if(opts->dwFlags & DTBG_CLIPRECT) {
//         clip = CreateRectRgn(0,0,1,1);
//         hasClip = GetClipRgn(hdc, clip);
//         if(hasClip == -1)
//             TRACE("Failed to get original clipping region\n");
//         else
//             IntersectClipRect(hdc, opts->rcClip.left, opts->rcClip.top, opts->rcClip.right, opts->rcClip.bottom);
//     }
//     rt = *pRect;
//
//     if(bgtype == BT_IMAGEFILE)
//         hr = UXTHEME_DrawImageBackground(hTheme, hdc, iPartId, iStateId, &rt, opts);
//     else if(bgtype == BT_BORDERFILL)
//         hr = UXTHEME_DrawBorderBackground(hTheme, hdc, iPartId, iStateId, pRect, opts);
//     else {
//         FIXME("Unknown background type\n");
//         /* This should never happen, and hence I don't know what to return */
//         hr = E_FAIL;
//     }
//     {
//         RECT rcGlyph = *pRect;
//         MARGINS margin;
//         hr = GetThemeMargins(hTheme, hdc, iPartId, iStateId, TMT_CONTENTMARGINS, NULL, &margin);
//         if(SUCCEEDED(hr))
//         {
//             rcGlyph.left += margin.cxLeftWidth;
//             rcGlyph.right -= margin.cxRightWidth;
//             rcGlyph.top += margin.cyTopHeight;
//             rcGlyph.bottom -= margin.cyBottomHeight;
//         }
//         hr = UXTHEME_DrawGlyph(hTheme, hdc, iPartId, iStateId, &rcGlyph, opts);
//     }
//     if(opts->dwFlags & DTBG_CLIPRECT) {
//         if(hasClip == 0)
//             SelectClipRgn(hdc, NULL);
//         else if(hasClip == 1)
//             SelectClipRgn(hdc, clip);
//         DeleteObject(clip);
//     }
//     return hr;
// }
//
// /*
//  * DrawThemeEdge() implementation
//  *
//  * Since it basically is DrawEdge() with different colors, I copied its code
//  * from user32's uitools.c.
//  */
//
// enum
// {
//     EDGE_LIGHT,
//     EDGE_HIGHLIGHT,
//     EDGE_SHADOW,
//     EDGE_DARKSHADOW,
//     EDGE_FILL,
//
//     EDGE_WINDOW,
//     EDGE_WINDOWFRAME,
//
//     EDGE_NUMCOLORS
// };
//
// static const struct
// {
//     int themeProp;
//     int sysColor;
// } EdgeColorMap[EDGE_NUMCOLORS] = {
//     {TMT_EDGELIGHTCOLOR,                  COLOR_3DLIGHT},
//     {TMT_EDGEHIGHLIGHTCOLOR,              COLOR_BTNHIGHLIGHT},
//     {TMT_EDGESHADOWCOLOR,                 COLOR_BTNSHADOW},
//     {TMT_EDGEDKSHADOWCOLOR,               COLOR_3DDKSHADOW},
//     {TMT_EDGEFILLCOLOR,                   COLOR_BTNFACE},
//     {-1,                                  COLOR_WINDOW},
//     {-1,                                  COLOR_WINDOWFRAME}
// };
//
// static const signed char LTInnerNormal[] = {
//     -1,           -1,                 -1,                 -1,
//     -1,           EDGE_HIGHLIGHT,     EDGE_HIGHLIGHT,     -1,
//     -1,           EDGE_DARKSHADOW,    EDGE_DARKSHADOW,    -1,
//     -1,           -1,                 -1,                 -1
// };
//
// static const signed char LTOuterNormal[] = {
//     -1,                 EDGE_LIGHT,     EDGE_SHADOW, -1,
//     EDGE_HIGHLIGHT,     EDGE_LIGHT,     EDGE_SHADOW, -1,
//     EDGE_DARKSHADOW,    EDGE_LIGHT,     EDGE_SHADOW, -1,
//     -1,                 EDGE_LIGHT,     EDGE_SHADOW, -1
// };
//
// static const signed char RBInnerNormal[] = {
//     -1,           -1,                 -1,               -1,
//     -1,           EDGE_SHADOW,        EDGE_SHADOW,      -1,
//     -1,           EDGE_LIGHT,         EDGE_LIGHT,       -1,
//     -1,           -1,                 -1,               -1
// };
//
// static const signed char RBOuterNormal[] = {
//     -1,               EDGE_DARKSHADOW,  EDGE_HIGHLIGHT, -1,
//     EDGE_SHADOW,      EDGE_DARKSHADOW,  EDGE_HIGHLIGHT, -1,
//     EDGE_LIGHT,       EDGE_DARKSHADOW,  EDGE_HIGHLIGHT, -1,
//     -1,               EDGE_DARKSHADOW,  EDGE_HIGHLIGHT, -1
// };
//
// static const signed char LTInnerSoft[] = {
//     -1,                  -1,                -1,               -1,
//     -1,                  EDGE_LIGHT,        EDGE_LIGHT,       -1,
//     -1,                  EDGE_SHADOW,       EDGE_SHADOW,      -1,
//     -1,                  -1,                -1,               -1
// };
//
// static const signed char LTOuterSoft[] = {
//     -1,               EDGE_HIGHLIGHT, EDGE_DARKSHADOW, -1,
//     EDGE_LIGHT,       EDGE_HIGHLIGHT, EDGE_DARKSHADOW, -1,
//     EDGE_SHADOW,      EDGE_HIGHLIGHT, EDGE_DARKSHADOW, -1,
//     -1,               EDGE_HIGHLIGHT, EDGE_DARKSHADOW, -1
// };
//
// #define RBInnerSoft RBInnerNormal   /* These are the same */
// #define RBOuterSoft RBOuterNormal
//
// static const signed char LTRBOuterMono[] = {
//     -1,           EDGE_WINDOWFRAME, EDGE_WINDOWFRAME, EDGE_WINDOWFRAME,
//     EDGE_WINDOW,  EDGE_WINDOWFRAME, EDGE_WINDOWFRAME, EDGE_WINDOWFRAME,
//     EDGE_WINDOW,  EDGE_WINDOWFRAME, EDGE_WINDOWFRAME, EDGE_WINDOWFRAME,
//     EDGE_WINDOW,  EDGE_WINDOWFRAME, EDGE_WINDOWFRAME, EDGE_WINDOWFRAME,
// };
//
// static const signed char LTRBInnerMono[] = {
//     -1, -1,           -1,           -1,
//     -1, EDGE_WINDOW,  EDGE_WINDOW,  EDGE_WINDOW,
//     -1, EDGE_WINDOW,  EDGE_WINDOW,  EDGE_WINDOW,
//     -1, EDGE_WINDOW,  EDGE_WINDOW,  EDGE_WINDOW,
// };
//
// static const signed char LTRBOuterFlat[] = {
//     -1,                 EDGE_SHADOW, EDGE_SHADOW, EDGE_SHADOW,
//     EDGE_FILL,          EDGE_SHADOW, EDGE_SHADOW, EDGE_SHADOW,
//     EDGE_FILL,          EDGE_SHADOW, EDGE_SHADOW, EDGE_SHADOW,
//     EDGE_FILL,          EDGE_SHADOW, EDGE_SHADOW, EDGE_SHADOW,
// };
//
// static const signed char LTRBInnerFlat[] = {
//     -1, -1,               -1,               -1,
//     -1, EDGE_FILL,        EDGE_FILL,        EDGE_FILL,
//     -1, EDGE_FILL,        EDGE_FILL,        EDGE_FILL,
//     -1, EDGE_FILL,        EDGE_FILL,        EDGE_FILL,
// };
//
// static COLORREF get_edge_color (int edgeType, HTHEME theme, int part, int state)
// {
//     COLORREF col;
//     if ((EdgeColorMap[edgeType].themeProp == -1)
//         || FAILED (GetThemeColor (theme, part, state,
//             EdgeColorMap[edgeType].themeProp, &col)))
//         col = GetSysColor (EdgeColorMap[edgeType].sysColor);
//     return col;
// }
//
// static inline HPEN get_edge_pen (int edgeType, HTHEME theme, int part, int state)
// {
//     return CreatePen (PS_SOLID, 1, get_edge_color (edgeType, theme, part, state));
// }
//
// static inline HBRUSH get_edge_brush (int edgeType, HTHEME theme, int part, int state)
// {
//     return CreateSolidBrush (get_edge_color (edgeType, theme, part, state));
// }
//
// /***********************************************************************
//  *           draw_diag_edge
//  *
//  * Same as DrawEdge invoked with BF_DIAGONAL
//  */
// static HRESULT draw_diag_edge (HDC hdc, HTHEME theme, int part, int state,
//                                const RECT* rc, UINT uType,
//                                UINT uFlags, LPRECT contentsRect)
// {
//     POINT Points[4];
//     signed char InnerI, OuterI;
//     HPEN InnerPen, OuterPen;
//     POINT SavePoint;
//     HPEN SavePen;
//     int spx, spy;
//     int epx, epy;
//     int Width = rc->right - rc->left;
//     int Height= rc->bottom - rc->top;
//     int SmallDiam = Width > Height ? Height : Width;
//     HRESULT retval = (((uType & BDR_INNER) == BDR_INNER
//                        || (uType & BDR_OUTER) == BDR_OUTER)
//                       && !(uFlags & (BF_FLAT|BF_MONO)) ) ? E_FAIL : S_OK;
//     int add = (LTRBInnerMono[uType & (BDR_INNER|BDR_OUTER)] != -1 ? 1 : 0)
//             + (LTRBOuterMono[uType & (BDR_INNER|BDR_OUTER)] != -1 ? 1 : 0);
//
//     /* Init some vars */
//     OuterPen = InnerPen = GetStockObject(NULL_PEN);
//     SavePen = SelectObject(hdc, InnerPen);
//     spx = spy = epx = epy = 0; /* Satisfy the compiler... */
//
//     /* Determine the colors of the edges */
//     if(uFlags & BF_MONO)
//     {
//         InnerI = LTRBInnerMono[uType & (BDR_INNER|BDR_OUTER)];
//         OuterI = LTRBOuterMono[uType & (BDR_INNER|BDR_OUTER)];
//     }
//     else if(uFlags & BF_FLAT)
//     {
//         InnerI = LTRBInnerFlat[uType & (BDR_INNER|BDR_OUTER)];
//         OuterI = LTRBOuterFlat[uType & (BDR_INNER|BDR_OUTER)];
//     }
//     else if(uFlags & BF_SOFT)
//     {
//         if(uFlags & BF_BOTTOM)
//         {
//             InnerI = RBInnerSoft[uType & (BDR_INNER|BDR_OUTER)];
//             OuterI = RBOuterSoft[uType & (BDR_INNER|BDR_OUTER)];
//         }
//         else
//         {
//             InnerI = LTInnerSoft[uType & (BDR_INNER|BDR_OUTER)];
//             OuterI = LTOuterSoft[uType & (BDR_INNER|BDR_OUTER)];
//         }
//     }
//     else
//     {
//         if(uFlags & BF_BOTTOM)
//         {
//             InnerI = RBInnerNormal[uType & (BDR_INNER|BDR_OUTER)];
//             OuterI = RBOuterNormal[uType & (BDR_INNER|BDR_OUTER)];
//         }
//         else
//         {
//             InnerI = LTInnerNormal[uType & (BDR_INNER|BDR_OUTER)];
//             OuterI = LTOuterNormal[uType & (BDR_INNER|BDR_OUTER)];
//         }
//     }
//
//     if(InnerI != -1) InnerPen = get_edge_pen (InnerI, theme, part, state);
//     if(OuterI != -1) OuterPen = get_edge_pen (OuterI, theme, part, state);
//
//     MoveToEx(hdc, 0, 0, &SavePoint);
//
//     /* Don't ask me why, but this is what is visible... */
//     /* This must be possible to do much simpler, but I fail to */
//     /* see the logic in the MS implementation (sigh...). */
//     /* So, this might look a bit brute force here (and it is), but */
//     /* it gets the job done;) */
//
//     switch(uFlags & BF_RECT)
//     {
//     case 0:
//     case BF_LEFT:
//     case BF_BOTTOM:
//     case BF_BOTTOMLEFT:
//         /* Left bottom endpoint */
//         epx = rc->left-1;
//         spx = epx + SmallDiam;
//         epy = rc->bottom;
//         spy = epy - SmallDiam;
//         break;
//
//     case BF_TOPLEFT:
//     case BF_BOTTOMRIGHT:
//         /* Left top endpoint */
//         epx = rc->left-1;
//         spx = epx + SmallDiam;
//         epy = rc->top-1;
//         spy = epy + SmallDiam;
//         break;
//
//     case BF_TOP:
//     case BF_RIGHT:
//     case BF_TOPRIGHT:
//     case BF_RIGHT|BF_LEFT:
//     case BF_RIGHT|BF_LEFT|BF_TOP:
//     case BF_BOTTOM|BF_TOP:
//     case BF_BOTTOM|BF_TOP|BF_LEFT:
//     case BF_BOTTOMRIGHT|BF_LEFT:
//     case BF_BOTTOMRIGHT|BF_TOP:
//     case BF_RECT:
//         /* Right top endpoint */
//         spx = rc->left;
//         epx = spx + SmallDiam;
//         spy = rc->bottom-1;
//         epy = spy - SmallDiam;
//         break;
//     }
//
//     MoveToEx(hdc, spx, spy, NULL);
//     SelectObject(hdc, OuterPen);
//     LineTo(hdc, epx, epy);
//
//     SelectObject(hdc, InnerPen);
//
//     switch(uFlags & (BF_RECT|BF_DIAGONAL))
//     {
//     case BF_DIAGONAL_ENDBOTTOMLEFT:
//     case (BF_DIAGONAL|BF_BOTTOM):
//     case BF_DIAGONAL:
//     case (BF_DIAGONAL|BF_LEFT):
//         MoveToEx(hdc, spx-1, spy, NULL);
//         LineTo(hdc, epx, epy-1);
//         Points[0].x = spx-add;
//         Points[0].y = spy;
//         Points[1].x = rc->left;
//         Points[1].y = rc->top;
//         Points[2].x = epx+1;
//         Points[2].y = epy-1-add;
//         Points[3] = Points[2];
//         break;
//
//     case BF_DIAGONAL_ENDBOTTOMRIGHT:
//         MoveToEx(hdc, spx-1, spy, NULL);
//         LineTo(hdc, epx, epy+1);
//         Points[0].x = spx-add;
//         Points[0].y = spy;
//         Points[1].x = rc->left;
//         Points[1].y = rc->bottom-1;
//         Points[2].x = epx+1;
//         Points[2].y = epy+1+add;
//         Points[3] = Points[2];
//         break;
//
//     case (BF_DIAGONAL|BF_BOTTOM|BF_RIGHT|BF_TOP):
//     case (BF_DIAGONAL|BF_BOTTOM|BF_RIGHT|BF_TOP|BF_LEFT):
//     case BF_DIAGONAL_ENDTOPRIGHT:
//     case (BF_DIAGONAL|BF_RIGHT|BF_TOP|BF_LEFT):
//         MoveToEx(hdc, spx+1, spy, NULL);
//         LineTo(hdc, epx, epy+1);
//         Points[0].x = epx-1;
//         Points[0].y = epy+1+add;
//         Points[1].x = rc->right-1;
//         Points[1].y = rc->top+add;
//         Points[2].x = rc->right-1;
//         Points[2].y = rc->bottom-1;
//         Points[3].x = spx+add;
//         Points[3].y = spy;
//         break;
//
//     case BF_DIAGONAL_ENDTOPLEFT:
//         MoveToEx(hdc, spx, spy-1, NULL);
//         LineTo(hdc, epx+1, epy);
//         Points[0].x = epx+1+add;
//         Points[0].y = epy+1;
//         Points[1].x = rc->right-1;
//         Points[1].y = rc->top;
//         Points[2].x = rc->right-1;
//         Points[2].y = rc->bottom-1-add;
//         Points[3].x = spx;
//         Points[3].y = spy-add;
//         break;
//
//     case (BF_DIAGONAL|BF_TOP):
//     case (BF_DIAGONAL|BF_BOTTOM|BF_TOP):
//     case (BF_DIAGONAL|BF_BOTTOM|BF_TOP|BF_LEFT):
//         MoveToEx(hdc, spx+1, spy-1, NULL);
//         LineTo(hdc, epx, epy);
//         Points[0].x = epx-1;
//         Points[0].y = epy+1;
//         Points[1].x = rc->right-1;
//         Points[1].y = rc->top;
//         Points[2].x = rc->right-1;
//         Points[2].y = rc->bottom-1-add;
//         Points[3].x = spx+add;
//         Points[3].y = spy-add;
//         break;
//
//     case (BF_DIAGONAL|BF_RIGHT):
//     case (BF_DIAGONAL|BF_RIGHT|BF_LEFT):
//     case (BF_DIAGONAL|BF_RIGHT|BF_LEFT|BF_BOTTOM):
//         MoveToEx(hdc, spx, spy, NULL);
//         LineTo(hdc, epx-1, epy+1);
//         Points[0].x = spx;
//         Points[0].y = spy;
//         Points[1].x = rc->left;
//         Points[1].y = rc->top+add;
//         Points[2].x = epx-1-add;
//         Points[2].y = epy+1+add;
//         Points[3] = Points[2];
//         break;
//     }
//
//     /* Fill the interior if asked */
//     if((uFlags & BF_MIDDLE) && retval)
//     {
//         HBRUSH hbsave;
//         HBRUSH hb = get_edge_brush ((uFlags & BF_MONO) ? EDGE_WINDOW : EDGE_FILL,
//             theme, part, state);
//         HPEN hpsave;
//         HPEN hp = get_edge_pen ((uFlags & BF_MONO) ? EDGE_WINDOW : EDGE_FILL,
//             theme, part, state);
//         hbsave = SelectObject(hdc, hb);
//         hpsave = SelectObject(hdc, hp);
//         Polygon(hdc, Points, 4);
//         SelectObject(hdc, hbsave);
//         SelectObject(hdc, hpsave);
//         DeleteObject (hp);
//         DeleteObject (hb);
//     }
//
//     /* Adjust rectangle if asked */
//     if(uFlags & BF_ADJUST)
//     {
//         *contentsRect = *rc;
//         if(uFlags & BF_LEFT)   contentsRect->left   += add;
//         if(uFlags & BF_RIGHT)  contentsRect->right  -= add;
//         if(uFlags & BF_TOP)    contentsRect->top    += add;
//         if(uFlags & BF_BOTTOM) contentsRect->bottom -= add;
//     }
//
//     /* Cleanup */
//     SelectObject(hdc, SavePen);
//     MoveToEx(hdc, SavePoint.x, SavePoint.y, NULL);
//     if(InnerI != -1) DeleteObject (InnerPen);
//     if(OuterI != -1) DeleteObject (OuterPen);
//
//     return retval;
// }
//
// /***********************************************************************
//  *           draw_rect_edge
//  *
//  * Same as DrawEdge invoked without BF_DIAGONAL
//  */
// static HRESULT draw_rect_edge (HDC hdc, HTHEME theme, int part, int state,
//                                const RECT* rc, UINT uType,
//                                UINT uFlags, LPRECT contentsRect)
// {
//     signed char LTInnerI, LTOuterI;
//     signed char RBInnerI, RBOuterI;
//     HPEN LTInnerPen, LTOuterPen;
//     HPEN RBInnerPen, RBOuterPen;
//     RECT InnerRect = *rc;
//     POINT SavePoint;
//     HPEN SavePen;
//     int LBpenplus = 0;
//     int LTpenplus = 0;
//     int RTpenplus = 0;
//     int RBpenplus = 0;
//     HRESULT retval = (((uType & BDR_INNER) == BDR_INNER
//                        || (uType & BDR_OUTER) == BDR_OUTER)
//                       && !(uFlags & (BF_FLAT|BF_MONO)) ) ? E_FAIL : S_OK;
//
//     /* Init some vars */
//     LTInnerPen = LTOuterPen = RBInnerPen = RBOuterPen = GetStockObject(NULL_PEN);
//     SavePen = SelectObject(hdc, LTInnerPen);
//
//     /* Determine the colors of the edges */
//     if(uFlags & BF_MONO)
//     {
//         LTInnerI = RBInnerI = LTRBInnerMono[uType & (BDR_INNER|BDR_OUTER)];
//         LTOuterI = RBOuterI = LTRBOuterMono[uType & (BDR_INNER|BDR_OUTER)];
//     }
//     else if(uFlags & BF_FLAT)
//     {
//         LTInnerI = RBInnerI = LTRBInnerFlat[uType & (BDR_INNER|BDR_OUTER)];
//         LTOuterI = RBOuterI = LTRBOuterFlat[uType & (BDR_INNER|BDR_OUTER)];
//
//         if( LTInnerI != -1 ) LTInnerI = RBInnerI = EDGE_FILL;
//     }
//     else if(uFlags & BF_SOFT)
//     {
//         LTInnerI = LTInnerSoft[uType & (BDR_INNER|BDR_OUTER)];
//         LTOuterI = LTOuterSoft[uType & (BDR_INNER|BDR_OUTER)];
//         RBInnerI = RBInnerSoft[uType & (BDR_INNER|BDR_OUTER)];
//         RBOuterI = RBOuterSoft[uType & (BDR_INNER|BDR_OUTER)];
//     }
//     else
//     {
//         LTInnerI = LTInnerNormal[uType & (BDR_INNER|BDR_OUTER)];
//         LTOuterI = LTOuterNormal[uType & (BDR_INNER|BDR_OUTER)];
//         RBInnerI = RBInnerNormal[uType & (BDR_INNER|BDR_OUTER)];
//         RBOuterI = RBOuterNormal[uType & (BDR_INNER|BDR_OUTER)];
//     }
//
//     if((uFlags & BF_BOTTOMLEFT) == BF_BOTTOMLEFT)   LBpenplus = 1;
//     if((uFlags & BF_TOPRIGHT) == BF_TOPRIGHT)       RTpenplus = 1;
//     if((uFlags & BF_BOTTOMRIGHT) == BF_BOTTOMRIGHT) RBpenplus = 1;
//     if((uFlags & BF_TOPLEFT) == BF_TOPLEFT)         LTpenplus = 1;
//
//     if(LTInnerI != -1) LTInnerPen = get_edge_pen (LTInnerI, theme, part, state);
//     if(LTOuterI != -1) LTOuterPen = get_edge_pen (LTOuterI, theme, part, state);
//     if(RBInnerI != -1) RBInnerPen = get_edge_pen (RBInnerI, theme, part, state);
//     if(RBOuterI != -1) RBOuterPen = get_edge_pen (RBOuterI, theme, part, state);
//
//     MoveToEx(hdc, 0, 0, &SavePoint);
//
//     /* Draw the outer edge */
//     SelectObject(hdc, LTOuterPen);
//     if(uFlags & BF_TOP)
//     {
//         MoveToEx(hdc, InnerRect.left, InnerRect.top, NULL);
//         LineTo(hdc, InnerRect.right, InnerRect.top);
//     }
//     if(uFlags & BF_LEFT)
//     {
//         MoveToEx(hdc, InnerRect.left, InnerRect.top, NULL);
//         LineTo(hdc, InnerRect.left, InnerRect.bottom);
//     }
//     SelectObject(hdc, RBOuterPen);
//     if(uFlags & BF_BOTTOM)
//     {
//         MoveToEx(hdc, InnerRect.right-1, InnerRect.bottom-1, NULL);
//         LineTo(hdc, InnerRect.left-1, InnerRect.bottom-1);
//     }
//     if(uFlags & BF_RIGHT)
//     {
//         MoveToEx(hdc, InnerRect.right-1, InnerRect.bottom-1, NULL);
//         LineTo(hdc, InnerRect.right-1, InnerRect.top-1);
//     }
//
//     /* Draw the inner edge */
//     SelectObject(hdc, LTInnerPen);
//     if(uFlags & BF_TOP)
//     {
//         MoveToEx(hdc, InnerRect.left+LTpenplus, InnerRect.top+1, NULL);
//         LineTo(hdc, InnerRect.right-RTpenplus, InnerRect.top+1);
//     }
//     if(uFlags & BF_LEFT)
//     {
//         MoveToEx(hdc, InnerRect.left+1, InnerRect.top+LTpenplus, NULL);
//         LineTo(hdc, InnerRect.left+1, InnerRect.bottom-LBpenplus);
//     }
//     SelectObject(hdc, RBInnerPen);
//     if(uFlags & BF_BOTTOM)
//     {
//         MoveToEx(hdc, InnerRect.right-1-RBpenplus, InnerRect.bottom-2, NULL);
//         LineTo(hdc, InnerRect.left-1+LBpenplus, InnerRect.bottom-2);
//     }
//     if(uFlags & BF_RIGHT)
//     {
//         MoveToEx(hdc, InnerRect.right-2, InnerRect.bottom-1-RBpenplus, NULL);
//         LineTo(hdc, InnerRect.right-2, InnerRect.top-1+RTpenplus);
//     }
//
//     if( ((uFlags & BF_MIDDLE) && retval) || (uFlags & BF_ADJUST) )
//     {
//         int add = (LTRBInnerMono[uType & (BDR_INNER|BDR_OUTER)] != -1 ? 1 : 0)
//                 + (LTRBOuterMono[uType & (BDR_INNER|BDR_OUTER)] != -1 ? 1 : 0);
//
//         if(uFlags & BF_LEFT)   InnerRect.left   += add;
//         if(uFlags & BF_RIGHT)  InnerRect.right  -= add;
//         if(uFlags & BF_TOP)    InnerRect.top    += add;
//         if(uFlags & BF_BOTTOM) InnerRect.bottom -= add;
//
//         if((uFlags & BF_MIDDLE) && retval)
//         {
//             HBRUSH br = get_edge_brush ((uFlags & BF_MONO) ? EDGE_WINDOW : EDGE_FILL,
//                 theme, part, state);
//             FillRect(hdc, &InnerRect, br);
//             DeleteObject (br);
//         }
//
//         if(uFlags & BF_ADJUST)
//             *contentsRect = InnerRect;
//     }
//
//     /* Cleanup */
//     SelectObject(hdc, SavePen);
//     MoveToEx(hdc, SavePoint.x, SavePoint.y, NULL);
//     if(LTInnerI != -1) DeleteObject (LTInnerPen);
//     if(LTOuterI != -1) DeleteObject (LTOuterPen);
//     if(RBInnerI != -1) DeleteObject (RBInnerPen);
//     if(RBOuterI != -1) DeleteObject (RBOuterPen);
//     return retval;
// }
//
//
// /***********************************************************************
//  *      DrawThemeEdge                                       (UXTHEME.@)
//  *
//  * DrawThemeEdge() is pretty similar to the vanilla DrawEdge() - the
//  * difference is that it does not rely on the system colors alone, but
//  * also allows color specification in the theme.
//  */
// HRESULT WINAPI DrawThemeEdge(HTHEME hTheme, HDC hdc, int iPartId,
//                              int iStateId, const RECT *pDestRect, UINT uEdge,
//                              UINT uFlags, RECT *pContentRect)
// {
//     TRACE("%d %d 0x%08x 0x%08x\n", iPartId, iStateId, uEdge, uFlags);
//     if(!hTheme)
//         return E_HANDLE;
//
//     if(uFlags & BF_DIAGONAL)
//         return draw_diag_edge (hdc, hTheme, iPartId, iStateId, pDestRect,
//             uEdge, uFlags, pContentRect);
//     else
//         return draw_rect_edge (hdc, hTheme, iPartId, iStateId, pDestRect,
//             uEdge, uFlags, pContentRect);
// }
//
//
// /***********************************************************************
//  *      DrawThemeIcon                                       (UXTHEME.@)
//  */
// HRESULT WINAPI DrawThemeIcon(HTHEME hTheme, HDC hdc, int iPartId, int iStateId,
//                              const RECT *pRect, HIMAGELIST himl, int iImageIndex)
// {
//     FIXME("%d %d: stub\n", iPartId, iStateId);
//     if(!hTheme)
//         return E_HANDLE;
//     return E_NOTIMPL;
// }
//
// typedef int (WINAPI * DRAWSHADOWTEXT)(HDC hdc, LPCWSTR pszText, UINT cch, RECT *prc, DWORD dwFlags,
//                           COLORREF crText, COLORREF crShadow, int ixOffset, int iyOffset);
//
// /***********************************************************************
//  *      DrawThemeTextEx                                     (UXTHEME.@)
//  */
// HRESULT
// WINAPI
// DrawThemeTextEx(
//          HTHEME hTheme,
//          HDC hdc,
//          int iPartId,
//          int iStateId,
//          LPCWSTR pszText,
//          int iCharCount,
//          DWORD dwTextFlags,
//             LPRECT pRect,
//          const DTTOPTS *options
// )
// {
//     HRESULT hr;
//     HFONT hFont = NULL;
//     HGDIOBJ oldFont = NULL;
//     LOGFONTW logfont;
//     COLORREF textColor;
//     COLORREF oldTextColor;
//     COLORREF shadowColor;
//     POINT ptShadowOffset;
//     int oldBkMode;
//     RECT rt;
//     int iShadowType;
//     DWORD optFlags;
//
//     if(!hTheme)
//         return E_HANDLE;
//     if (!options)
//         return E_NOTIMPL;
//
//     optFlags = options->dwFlags;
//
//     hr = GetThemeFont(hTheme, hdc, iPartId, iStateId, TMT_FONT, &logfont);
//     if(SUCCEEDED(hr))
//     {
//         hFont = CreateFontIndirectW(&logfont);
//         if(!hFont)
//         {
//             ERR("Failed to create font\n");
//         }
//     }
//
//     CopyRect(&rt, pRect);
//     if(hFont)
//         oldFont = SelectObject(hdc, hFont);
//
//     oldBkMode = SetBkMode(hdc, TRANSPARENT);
//
//     if (optFlags & DTT_TEXTCOLOR)
//     {
//         textColor = options->crText;
//     }
//     else
//     {
//         int textColorProp = TMT_TEXTCOLOR;
//         if (optFlags & DTT_COLORPROP)
//             textColorProp = options->iColorPropId;
//
//         if (FAILED(GetThemeColor(hTheme, iPartId, iStateId, textColorProp, &textColor)))
//             textColor = GetTextColor(hdc);
//     }
//
//     hr = GetThemeEnumValue(hTheme, iPartId, iStateId, TMT_TEXTSHADOWTYPE, &iShadowType);
//     if (SUCCEEDED(hr))
//     {
//         hr = GetThemeColor(hTheme, iPartId, iStateId, TMT_TEXTSHADOWCOLOR, &shadowColor);
//         if (FAILED(hr))
//         {
//             ERR("GetThemeColor failed\n");
//         }
//
//         hr = GetThemePosition(hTheme, iPartId, iStateId, TMT_TEXTSHADOWOFFSET, &ptShadowOffset);
//         if (FAILED(hr))
//         {
//             ERR("GetThemePosition failed\n");
//         }
//
//         if (iShadowType == TST_SINGLE)
//         {
//             oldTextColor = SetTextColor(hdc, shadowColor);
//             OffsetRect(&rt, ptShadowOffset.x, ptShadowOffset.y);
//             DrawTextW(hdc, pszText, iCharCount, &rt, dwTextFlags);
//             OffsetRect(&rt, -ptShadowOffset.x, -ptShadowOffset.y);
//             SetTextColor(hdc, oldTextColor);
//         }
//         else if (iShadowType == TST_CONTINUOUS)
//         {
//             HANDLE hcomctl32 = GetModuleHandleW(L"comctl32.dll");
//             DRAWSHADOWTEXT pDrawShadowText;
//             if (!hcomctl32)
//             {
//                 hcomctl32 = LoadLibraryW(L"comctl32.dll");
//                 if (!hcomctl32)
//                     ERR("Failed to load comctl32\n");
//             }
//
//             pDrawShadowText = (DRAWSHADOWTEXT)GetProcAddress(hcomctl32, "DrawShadowText");
//             if (pDrawShadowText)
//             {
//                 pDrawShadowText(hdc, pszText, iCharCount, &rt, dwTextFlags, textColor, shadowColor, ptShadowOffset.x, ptShadowOffset.y);
//                 goto cleanup;
//             }
//         }
//     }
//
//     oldTextColor = SetTextColor(hdc, textColor);
//     DrawTextW(hdc, pszText, iCharCount, &rt, dwTextFlags);
//     SetTextColor(hdc, oldTextColor);
// cleanup:
//     SetBkMode(hdc, oldBkMode);
//
//     if(hFont) {
//         SelectObject(hdc, oldFont);
//         DeleteObject(hFont);
//     }
//     return S_OK;
// }
//
// /***********************************************************************
//  *      DrawThemeText                                       (UXTHEME.@)
//  */
// HRESULT WINAPI DrawThemeText(HTHEME hTheme, HDC hdc, int iPartId, int iStateId,
//                              LPCWSTR pszText, int iCharCount, DWORD dwTextFlags,
//                              DWORD dwTextFlags2, const RECT *pRect)
// {
//     DTTOPTS opts = { 0 };
//     RECT rt = *pRect;
//
//     TRACE("(%p %p %d %d %s:%d 0x%08lx 0x%08lx %p)\n", hTheme, hdc, iPartId, iStateId,
//         debugstr_wn(pszText, iCharCount), iCharCount, dwTextFlags, dwTextFlags2, pRect);
//
//     if (dwTextFlags2 & DTT_GRAYED)
//     {
//         opts.dwFlags = DTT_TEXTCOLOR;
//         opts.crText = GetSysColor(COLOR_GRAYTEXT);
//     }
//     opts.dwSize = sizeof(opts);
//
//     return DrawThemeTextEx(hTheme, hdc, iPartId, iStateId, pszText, iCharCount, dwTextFlags, &rt, &opts);
// }
//
// /***********************************************************************
//  *      GetThemeBackgroundContentRect                       (UXTHEME.@)
//  */
// HRESULT WINAPI GetThemeBackgroundContentRect(HTHEME hTheme, HDC hdc, int iPartId,
//                                              int iStateId,
//                                              const RECT *pBoundingRect,
//                                              RECT *pContentRect)
// {
//     MARGINS margin;
//     HRESULT hr;
//
//     TRACE("(%d,%d)\n", iPartId, iStateId);
//     if(!hTheme)
//         return E_HANDLE;
//
//     /* try content margins property... */
//     hr = GetThemeMargins(hTheme, hdc, iPartId, iStateId, TMT_CONTENTMARGINS, NULL, &margin);
//     if(SUCCEEDED(hr)) {
//         pContentRect->left = pBoundingRect->left + margin.cxLeftWidth;
//         pContentRect->top  = pBoundingRect->top + margin.cyTopHeight;
//         pContentRect->right = pBoundingRect->right - margin.cxRightWidth;
//         pContentRect->bottom = pBoundingRect->bottom - margin.cyBottomHeight;
//     } else {
//         /* otherwise, try to determine content rect from the background type and props */
//         int bgtype = BT_BORDERFILL;
//         *pContentRect = *pBoundingRect;
//
//         GetThemeEnumValue(hTheme, iPartId, iStateId, TMT_BGTYPE, &bgtype);
//         if(bgtype == BT_BORDERFILL) {
//             int bordersize = 1;
//
//             GetThemeInt(hTheme, iPartId, iStateId, TMT_BORDERSIZE, &bordersize);
//             InflateRect(pContentRect, -bordersize, -bordersize);
//         } else if ((bgtype == BT_IMAGEFILE)
//                 && (SUCCEEDED(hr = GetThemeMargins(hTheme, hdc, iPartId, iStateId,
//                 TMT_SIZINGMARGINS, NULL, &margin)))) {
//             pContentRect->left = pBoundingRect->left + margin.cxLeftWidth;
//             pContentRect->top  = pBoundingRect->top + margin.cyTopHeight;
//             pContentRect->right = pBoundingRect->right - margin.cxRightWidth;
//             pContentRect->bottom = pBoundingRect->bottom - margin.cyBottomHeight;
//         }
//         /* If nothing was found, leave unchanged */
//     }
//
//     TRACE("%s\n", wine_dbgstr_rect(pContentRect));
//
//     return S_OK;
// }
//
// /***********************************************************************
//  *      GetThemeBackgroundExtent                            (UXTHEME.@)
//  */
// HRESULT WINAPI GetThemeBackgroundExtent(HTHEME hTheme, HDC hdc, int iPartId,
//                                         int iStateId, const RECT *pContentRect,
//                                         RECT *pExtentRect)
// {
//     MARGINS margin;
//     HRESULT hr;
//
//     TRACE("(%d,%d)\n", iPartId, iStateId);
//     if(!hTheme)
//         return E_HANDLE;
//
//     /* try content margins property... */
//     hr = GetThemeMargins(hTheme, hdc, iPartId, iStateId, TMT_CONTENTMARGINS, NULL, &margin);
//     if(SUCCEEDED(hr)) {
//         pExtentRect->left = pContentRect->left - margin.cxLeftWidth;
//         pExtentRect->top  = pContentRect->top - margin.cyTopHeight;
//         pExtentRect->right = pContentRect->right + margin.cxRightWidth;
//         pExtentRect->bottom = pContentRect->bottom + margin.cyBottomHeight;
//     } else {
//         /* otherwise, try to determine content rect from the background type and props */
//         int bgtype = BT_BORDERFILL;
//         *pExtentRect = *pContentRect;
//
//         GetThemeEnumValue(hTheme, iPartId, iStateId, TMT_BGTYPE, &bgtype);
//         if(bgtype == BT_BORDERFILL) {
//             int bordersize = 1;
//
//             GetThemeInt(hTheme, iPartId, iStateId, TMT_BORDERSIZE, &bordersize);
//             InflateRect(pExtentRect, bordersize, bordersize);
//         } else if ((bgtype == BT_IMAGEFILE)
//                 && (SUCCEEDED(hr = GetThemeMargins(hTheme, hdc, iPartId, iStateId,
//                 TMT_SIZINGMARGINS, NULL, &margin)))) {
//             pExtentRect->left = pContentRect->left - margin.cxLeftWidth;
//             pExtentRect->top  = pContentRect->top - margin.cyTopHeight;
//             pExtentRect->right = pContentRect->right + margin.cxRightWidth;
//             pExtentRect->bottom = pContentRect->bottom + margin.cyBottomHeight;
//         }
//         /* If nothing was found, leave unchanged */
//     }
//
//     TRACE("%s\n", wine_dbgstr_rect(pExtentRect));
//
//     return S_OK;
// }
//
//
// static HBITMAP UXTHEME_DrawThemePartToDib(HTHEME hTheme, HDC hdc, int iPartId, int iStateId, LPCRECT pRect)
// {
//     HDC hdcMem;
//     BITMAPINFO bmi;
//     HBITMAP hbmp, hbmpOld;
//     HBRUSH hbrBack;
//
//     hdcMem = CreateCompatibleDC(0);
//
//     memset(&bmi, 0, sizeof(bmi));
//     bmi.bmiHeader.biSize = sizeof(bmi.bmiHeader);
//     bmi.bmiHeader.biWidth = pRect->right;
//     bmi.bmiHeader.biHeight = -pRect->bottom;
//     bmi.bmiHeader.biPlanes = 1;
//     bmi.bmiHeader.biBitCount = 32;
//     hbmp = CreateDIBSection(hdcMem, &bmi, DIB_RGB_COLORS , NULL, 0, 0);
//
//     hbmpOld = (HBITMAP)SelectObject(hdcMem, hbmp);
//
//     /* FIXME: use an internal function that doesn't do transparent blt */
//     hbrBack = CreateSolidBrush(RGB(255,0,255));
//
//     FillRect(hdcMem, pRect, hbrBack);
//
//     DrawThemeBackground(hTheme, hdcMem, iPartId, iStateId, pRect, NULL);
//
//     DeleteObject(hbrBack);
//     SelectObject(hdcMem, hbmpOld);
//     DeleteObject(hdcMem);
//
//     return hbmp;
// }
//
// #define PT_IN_RECT(lprc,x,y) ( x >= lprc->left && x < lprc->right && \
//                                y >= lprc->top  && y < lprc->bottom)
//
// static HRGN UXTHEME_RegionFromDibBits(RGBQUAD* pBuffer, RGBQUAD* pclrTransparent, LPCRECT pRect)
// {
//     int x, y, xstart;
//     int cMaxRgnRects, cRgnDataSize, cRgnRects;
//     RECT* prcCurrent;
//     PRGNDATA prgnData;
//     ULONG clrTransparent, *pclrCurrent;
//     HRGN hrgnRet;
//
//     pclrCurrent = (PULONG)pBuffer;
//     clrTransparent = *(PULONG)pclrTransparent;
//
//     /* Create a region and pre-allocate memory enough for 3 spaces in one row*/
//     cRgnRects = 0;
//     cMaxRgnRects = 4* (pRect->bottom-pRect->top);
//     cRgnDataSize = sizeof(RGNDATA) + cMaxRgnRects * sizeof(RECT);
//
//     /* Allocate the region data */
//     prgnData = (PRGNDATA)HeapAlloc(GetProcessHeap(), 0, cRgnDataSize);
//
//     prcCurrent = (PRECT)prgnData->Buffer;
//
//     /* Calculate the region rects */
//     y=0;
//     /* Scan each line of the bitmap */
//     while(y<pRect->bottom)
//     {
//         x=0;
//         /* Scan each pixel */
//         while (x<pRect->right)
//         {
//             /* Check if the pixel is not transparent and it is in the requested rect */
//             if(*pclrCurrent != clrTransparent && PT_IN_RECT(pRect,x,y))
//             {
//                 xstart = x;
//                 /* Find the end of the opaque row of pixels */
//                 while (x<pRect->right)
//                 {
//                     if(*pclrCurrent == clrTransparent || !PT_IN_RECT(pRect,x,y))
//                         break;
//                     x++;
//                     pclrCurrent++;
//                 }
//
//                 /* Add the scaned line to the region */
//                 SetRect(prcCurrent, xstart, y,x,y+1);
//                 prcCurrent++;
//                 cRgnRects++;
//
//                 /* Increase the size of the buffer if it is full */
//                 if(cRgnRects == cMaxRgnRects)
//                 {
//                     cMaxRgnRects *=2;
//                     cRgnDataSize = sizeof(RGNDATA) + cMaxRgnRects * sizeof(RECT);
//                     prgnData = (PRGNDATA)HeapReAlloc(GetProcessHeap(),
//                                                      0,
//                                                      prgnData,
//                                                      cRgnDataSize);
//                     prcCurrent = (RECT*)prgnData->Buffer + cRgnRects;
//                 }
//             }
//             else
//             {
//                 x++;
//                 pclrCurrent++;
//             }
//         }
//         y++;
//     }
//
//     /* Fill the region data header */
//     prgnData->rdh.dwSize = sizeof(prgnData->rdh);
//     prgnData->rdh.iType = RDH_RECTANGLES;
//     prgnData->rdh.nCount = cRgnRects;
//     prgnData->rdh.nRgnSize = cRgnDataSize;
//     prgnData->rdh.rcBound = *pRect;
//
//     /* Create the region*/
//     hrgnRet = ExtCreateRegion (NULL, cRgnDataSize, prgnData);
//
//     /* Free the region data*/
//     HeapFree(GetProcessHeap(),0,prgnData);
//
//     /* return the region*/
//     return hrgnRet;
// }
//
// HRESULT UXTHEME_GetImageBackBackgroundRegion(HTHEME hTheme, HDC hdc, int iPartId, int iStateId, LPCRECT pRect, HRGN *pRegion)
// {
//     HBITMAP hbmp;
//     DIBSECTION dib;
//     RGBQUAD clrTransparent = {0xFF,0x0, 0xFF,0x0};
//
//     /* Draw the theme part to a dib */
//     hbmp = UXTHEME_DrawThemePartToDib(hTheme, hdc, iPartId, iStateId, pRect);
//
//     /* Retrieve the info of the dib section */
//     GetObjectW(hbmp, sizeof (DIBSECTION), &dib);
//
//     /* Convert the bits of the dib section to a region */
//     *pRegion = UXTHEME_RegionFromDibBits((RGBQUAD*)dib.dsBm.bmBits, &clrTransparent, pRect);
//
//     /* Free the temp bitmap */
//     DeleteObject(hbmp);
//
//     return S_OK;
// }
//
// /***********************************************************************
//  *      GetThemeBackgroundRegion                            (UXTHEME.@)
//  *
//  * Calculate the background region, taking into consideration transparent areas
//  * of the background image.
//  */
// HRESULT WINAPI GetThemeBackgroundRegion(HTHEME hTheme, HDC hdc, int iPartId,
//                                         int iStateId, const RECT *pRect,
//                                         HRGN *pRegion)
// {
//     HRESULT hr = S_OK;
//     int bgtype = BT_BORDERFILL;
//
//     TRACE("(%p,%p,%d,%d)\n", hTheme, hdc, iPartId, iStateId);
//     if(!hTheme)
//         return E_HANDLE;
//     if(!pRect || !pRegion)
//         return E_POINTER;
//
//     GetThemeEnumValue(hTheme, iPartId, iStateId, TMT_BGTYPE, &bgtype);
//     if(bgtype == BT_IMAGEFILE) {
//         hr = UXTHEME_GetImageBackBackgroundRegion(hTheme, hdc, iPartId, iStateId, pRect, pRegion);
//     }
//     else if(bgtype == BT_BORDERFILL) {
//         *pRegion = CreateRectRgn(pRect->left, pRect->top, pRect->right, pRect->bottom);
//         if(!*pRegion)
//             hr = HRESULT_FROM_WIN32(GetLastError());
//     }
//     else {
//         FIXME("Unknown background type\n");
//         /* This should never happen, and hence I don't know what to return */
//         hr = E_FAIL;
//     }
//     return hr;
// }
//
// /* compute part size for "borderfill" backgrounds */
// static HRESULT get_border_background_size (HTHEME hTheme, int iPartId,
//                                            int iStateId, THEMESIZE eSize, POINT* psz)
// {
//     HRESULT hr = S_OK;
//     int bordersize = 1;
//
//     if (SUCCEEDED (hr = GetThemeInt(hTheme, iPartId, iStateId, TMT_BORDERSIZE,
//         &bordersize)))
//     {
//         psz->x = psz->y = 2*bordersize;
//         if (eSize != TS_MIN)
//         {
//             psz->x++;
//             psz->y++;
//         }
//     }
//     return hr;
// }
//
// /***********************************************************************
//  *      GetThemePartSize                                    (UXTHEME.@)
//  */
// HRESULT WINAPI GetThemePartSize(HTHEME hTheme, HDC hdc, int iPartId,
//                                 int iStateId, RECT *prc, THEMESIZE eSize,
//                                 SIZE *psz)
// {
//     int bgtype = BT_BORDERFILL;
//     HRESULT hr = S_OK;
//     POINT size = {1, 1};
//
//     if(!hTheme)
//         return E_HANDLE;
//
//     GetThemeEnumValue(hTheme, iPartId, iStateId, TMT_BGTYPE, &bgtype);
//     if (bgtype == BT_NONE)
//         /* do nothing */;
//     else if(bgtype == BT_IMAGEFILE)
//         hr = get_image_part_size (hTheme, hdc, iPartId, iStateId, prc, eSize, &size);
//     else if(bgtype == BT_BORDERFILL)
//         hr = get_border_background_size (hTheme, iPartId, iStateId, eSize, &size);
//     else {
//         FIXME("Unknown background type\n");
//         /* This should never happen, and hence I don't know what to return */
//         hr = E_FAIL;
//     }
//     psz->cx = size.x;
//     psz->cy = size.y;
//     return hr;
// }
//
//
// /***********************************************************************
//  *      GetThemeTextExtent                                  (UXTHEME.@)
//  */
// HRESULT WINAPI GetThemeTextExtent(HTHEME hTheme, HDC hdc, int iPartId,
//                                   int iStateId, LPCWSTR pszText, int iCharCount,
//                                   DWORD dwTextFlags, const RECT *pBoundingRect,
//                                   RECT *pExtentRect)
// {
//     HRESULT hr;
//     HFONT hFont = NULL;
//     HGDIOBJ oldFont = NULL;
//     LOGFONTW logfont;
//     RECT rt = {0,0,0xFFFF,0xFFFF};
//
//     TRACE("%d %d: stub\n", iPartId, iStateId);
//     if(!hTheme)
//         return E_HANDLE;
//
//     if(pBoundingRect)
//         rt = *pBoundingRect;
//
//     hr = GetThemeFont(hTheme, hdc, iPartId, iStateId, TMT_FONT, &logfont);
//     if(SUCCEEDED(hr)) {
//         hFont = CreateFontIndirectW(&logfont);
//         if(!hFont)
//             TRACE("Failed to create font\n");
//     }
//     if(hFont)
//         oldFont = SelectObject(hdc, hFont);
//
//     DrawTextW(hdc, pszText, iCharCount, &rt, dwTextFlags|DT_CALCRECT);
//     *pExtentRect = rt;
//
//     if(hFont) {
//         SelectObject(hdc, oldFont);
//         DeleteObject(hFont);
//     }
//     return S_OK;
// }
//
// /***********************************************************************
//  *      GetThemeTextMetrics                                 (UXTHEME.@)
//  */
// HRESULT WINAPI GetThemeTextMetrics(HTHEME hTheme, HDC hdc, int iPartId,
//                                    int iStateId, TEXTMETRICW *ptm)
// {
//     HRESULT hr;
//     HFONT hFont = NULL;
//     HGDIOBJ oldFont = NULL;
//     LOGFONTW logfont;
//
//     TRACE("(%p, %p, %d, %d)\n", hTheme, hdc, iPartId, iStateId);
//     if(!hTheme)
//         return E_HANDLE;
//
//     hr = GetThemeFont(hTheme, hdc, iPartId, iStateId, TMT_FONT, &logfont);
//     if(SUCCEEDED(hr)) {
//         hFont = CreateFontIndirectW(&logfont);
//         if(!hFont)
//             TRACE("Failed to create font\n");
//     }
//     if(hFont)
//         oldFont = SelectObject(hdc, hFont);
//
//     if(!GetTextMetricsW(hdc, ptm))
//         hr = HRESULT_FROM_WIN32(GetLastError());
//
//     if(hFont) {
//         SelectObject(hdc, oldFont);
//         DeleteObject(hFont);
//     }
//     return hr;
// }
//
// /***********************************************************************
//  *      IsThemeBackgroundPartiallyTransparent               (UXTHEME.@)
//  */
// BOOL WINAPI IsThemeBackgroundPartiallyTransparent(HTHEME hTheme, int iPartId,
//                                                   int iStateId)
// {
//     int bgtype = BT_BORDERFILL;
//     RECT rect = {0, 0, 0, 0};
//     HBITMAP bmpSrc;
//     RECT rcSrc;
//     BOOL hasAlpha;
//     INT transparent;
//     COLORREF transparentcolor;
//
//     TRACE("(%d,%d)\n", iPartId, iStateId);
//
//     if(!hTheme)
//         return FALSE;
//
//     GetThemeEnumValue(hTheme, iPartId, iStateId, TMT_BGTYPE, &bgtype);
//
// #ifdef __REACTOS__
//     if (bgtype == BT_NONE) return TRUE;
// #endif
//     if (bgtype != BT_IMAGEFILE) return FALSE;
//
//     if(FAILED (UXTHEME_LoadImage (hTheme, 0, iPartId, iStateId, &rect, FALSE,
//                                   &bmpSrc, &rcSrc, &hasAlpha)))
//         return FALSE;
//
//     get_transparency (hTheme, iPartId, iStateId, hasAlpha, &transparent,
//         &transparentcolor, FALSE);
//     return (transparent != ALPHABLEND_NONE);
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
