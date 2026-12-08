use crate::comdlg32::cdlg32::COMDLG32_SetCommDlgExtendedError;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_40B47FC807F7: [u16; 13] = [
    0x0043u16, 0x0048, 0x004F, 0x004F, 0x0053, 0x0045, 0x005F, 0x0043, 0x004F, 0x004C,
    0x004F, 0x0052, 0x0000,
];
pub static RUSTCONV_WSTR_98D72BBBAEA6: [u16; 17] = [
    0x0063u16, 0x006F, 0x006C, 0x006F, 0x0075, 0x0072, 0x0064, 0x0069, 0x0061, 0x006C,
    0x006F, 0x0067, 0x0070, 0x0072, 0x006F, 0x0070, 0x0000,
];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub const COLOROKSTRINGA: [::core::ffi::c_char; 16] =
    unsafe { ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(*b"commdlg_ColorOK\0") };

pub const SETRGBSTRINGA: [::core::ffi::c_char; 20] = unsafe {
    ::core::mem::transmute::<[u8; 20], [::core::ffi::c_char; 20]>(*b"commdlg_SetRGBColor\0")
};

pub const HELPMSGSTRINGA: [::core::ffi::c_char; 13] =
    unsafe { ::core::mem::transmute::<[u8; 13], [::core::ffi::c_char; 13]>(*b"commdlg_help\0") };

static mut predefcolors: [[COLORREF; 8]; 6] = [
    [
        0x8080ff as ::core::ffi::c_long as COLORREF,
        0x80ffff as ::core::ffi::c_long as COLORREF,
        0x80ff80 as ::core::ffi::c_long as COLORREF,
        0x80ff00 as ::core::ffi::c_long as COLORREF,
        0xffff80 as ::core::ffi::c_long as COLORREF,
        0xff8000 as ::core::ffi::c_long as COLORREF,
        0xc080ff as ::core::ffi::c_long as COLORREF,
        0xff80ff as ::core::ffi::c_long as COLORREF,
    ],
    [
        0xff as ::core::ffi::c_long as COLORREF,
        0xffff as ::core::ffi::c_long as COLORREF,
        0xff80 as ::core::ffi::c_long as COLORREF,
        0x40ff00 as ::core::ffi::c_long as COLORREF,
        0xffff00 as ::core::ffi::c_long as COLORREF,
        0xc08000 as ::core::ffi::c_long as COLORREF,
        0xc08080 as ::core::ffi::c_long as COLORREF,
        0xff00ff as ::core::ffi::c_long as COLORREF,
    ],
    [
        0x404080 as ::core::ffi::c_long as COLORREF,
        0x4080ff as ::core::ffi::c_long as COLORREF,
        0xff00 as ::core::ffi::c_long as COLORREF,
        0x808000 as ::core::ffi::c_long as COLORREF,
        0x804000 as ::core::ffi::c_long as COLORREF,
        0xff8080 as ::core::ffi::c_long as COLORREF,
        0x400080 as ::core::ffi::c_long as COLORREF,
        0x8000ff as ::core::ffi::c_long as COLORREF,
    ],
    [
        0x80 as ::core::ffi::c_long as COLORREF,
        0x80ff as ::core::ffi::c_long as COLORREF,
        0x8000 as ::core::ffi::c_long as COLORREF,
        0x408000 as ::core::ffi::c_long as COLORREF,
        0xff0000 as ::core::ffi::c_long as COLORREF,
        0xa00000 as ::core::ffi::c_long as COLORREF,
        0x800080 as ::core::ffi::c_long as COLORREF,
        0xff0080 as ::core::ffi::c_long as COLORREF,
    ],
    [
        0x40 as ::core::ffi::c_long as COLORREF,
        0x4080 as ::core::ffi::c_long as COLORREF,
        0x4000 as ::core::ffi::c_long as COLORREF,
        0x404000 as ::core::ffi::c_long as COLORREF,
        0x800000 as ::core::ffi::c_long as COLORREF,
        0x400000 as ::core::ffi::c_long as COLORREF,
        0x400040 as ::core::ffi::c_long as COLORREF,
        0x800040 as ::core::ffi::c_long as COLORREF,
    ],
    [
        0 as ::core::ffi::c_long as COLORREF,
        0x8080 as ::core::ffi::c_long as COLORREF,
        0x408080 as ::core::ffi::c_long as COLORREF,
        0x808080 as ::core::ffi::c_long as COLORREF,
        0x808040 as ::core::ffi::c_long as COLORREF,
        0xc0c0c0 as ::core::ffi::c_long as COLORREF,
        0x400040 as ::core::ffi::c_long as COLORREF,
        0xffffff as ::core::ffi::c_long as COLORREF,
    ],
];

// WINE_DEFAULT_DEBUG_CHANNEL(commdlg): debug channel macro, no Rust declaration emitted.
// ColorDlgProc prototype: function declaration, omitted here.
// CONV_LPARAMTOPOINT: function-like macro, omitted (inlined by the functions).
// predefcolors: supplied by c2rust file-scope data, not emitted here.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CCPRIVATE {
    pub lpcc: LPCHOOSECOLORW,
    pub hwndSelf: HWND,
    pub nextuserdef: i32,
    pub hdcMem: HDC,
    pub hbmMem: HBITMAP,
    pub fullsize: RECT,
    pub msetrgb: UINT,
    pub old3angle: RECT,
    pub oldcross: RECT,
    pub updating: BOOL,
    pub h: i32,
    pub s: i32,
    pub l: i32,
    pub capturedGraph: i32,
    pub focusRect: RECT,
    pub hwndFocus: HWND,
}

pub type CCPRIV = CCPRIVATE;
pub type PCCPRIV = *mut CCPRIVATE;

pub const DISTANCE: i32 = 4;
pub const MAXVERT: i32 = 240;
pub const MAXHORI: i32 = 239;
pub const XSTEPS: i32 = 48;
pub const YSTEPS: i32 = 24;

unsafe extern "C" fn hsl_to_x(mut hue: i32, mut sat: i32, mut lum: i32) -> i32 {
    let mut res: i32 = 0;
    let mut maxrgb: i32;

    /* l below 120 */
    maxrgb = (256 * min!(120, lum)) / 120;  /* 0 .. 256 */
    if hue < 80 {
        res = 0;
    } else {
        if hue < 120 {
            res = (hue - 80) * maxrgb;           /* 0...10240 */
            res /= 40;                        /* 0...256 */
        } else {
            if hue < 200 {
                res = maxrgb;
            } else {
                res = (240 - hue) * maxrgb;
                res /= 40;
            }
        }
    }
    res = res - maxrgb / 2;                 /* -128...128 */

    /* saturation */
    res = maxrgb / 2 + (sat * res) / 240;    /* 0..256 */

    /* lum above 120 */
    if lum > 120 && res < 256 {
        res += ((lum - 120) * (256 - res)) / 120;
    }

    return min!(res, 255);
}

unsafe extern "C" fn CC_HSLtoRGB(hue: i32, sat: i32, lum: i32) -> COLORREF {
    let mut h: i32;
    let mut r: i32;
    let mut g: i32;
    let mut b: i32;

    /* r */
    h = if hue > 80 { hue - 80 } else { hue + 160 };
    r = hsl_to_x(h, sat, lum);
    /* g */
    h = if hue > 160 { hue - 160 } else { hue + 80 };
    g = hsl_to_x(h, sat, lum);
    /* b */
    b = hsl_to_x(hue, sat, lum);

    return RGB!(r, g, b);
}

unsafe extern "C" fn CC_RGBtoHSL(mut c: ::core::ffi::c_char, mut rgb: COLORREF) -> ::core::ffi::c_int {
    let mut maxi: WORD = 0;
    let mut mini: WORD = 0;
    let mut mmsum: WORD = 0;
    let mut mmdif: WORD = 0;
    let mut result: WORD = 0 as WORD;
    let mut iresult: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut r: ::core::ffi::c_int = 0;
    let mut g: ::core::ffi::c_int = 0;
    let mut b: ::core::ffi::c_int = 0;

    r = GetRValue!(rgb) as ::core::ffi::c_int;
    g = GetGValue!(rgb) as ::core::ffi::c_int;
    b = GetBValue!(rgb) as ::core::ffi::c_int;

    maxi = max!(r, b) as WORD;
    maxi = max!(maxi as ::core::ffi::c_int, g) as WORD;
    mini = min!(r, b) as WORD;
    mini = min!(mini as ::core::ffi::c_int, g) as WORD;

    mmsum = (maxi as ::core::ffi::c_int + mini as ::core::ffi::c_int) as WORD;
    mmdif = (maxi as ::core::ffi::c_int - mini as ::core::ffi::c_int) as WORD;

    match c as u8 {
        b'L' => {
            mmsum = (mmsum as ::core::ffi::c_int * 120) as WORD;
            result = (mmsum as ::core::ffi::c_int / 255) as WORD;
        }
        b'S' => {
            if mmsum == 0 {
                result = 0 as WORD;
            } else if mini == 0 || maxi as ::core::ffi::c_int == 255 {
                result = 240 as WORD;
            } else {
                result = (mmdif as ::core::ffi::c_int * 240) as WORD;
                result = (result as ::core::ffi::c_int
                    / (if mmsum as ::core::ffi::c_int > 255 {
                        510 - mmsum as ::core::ffi::c_int
                    } else {
                        mmsum as ::core::ffi::c_int
                    })) as WORD;
            }
        }
        b'H' => {
            if mmdif == 0 {
                result = 160 as WORD;
            } else {
                if maxi as ::core::ffi::c_int == r {
                    iresult = 40 * (g - b);
                    iresult /= mmdif as ::core::ffi::c_int;
                    if iresult < 0 {
                        iresult += 240;
                    }
                } else if maxi as ::core::ffi::c_int == g {
                    iresult = 40 * (b - r);
                    iresult /= mmdif as ::core::ffi::c_int;
                    iresult += 80;
                } else if maxi as ::core::ffi::c_int == b {
                    iresult = 40 * (r - g);
                    iresult /= mmdif as ::core::ffi::c_int;
                    iresult += 160;
                }
                result = iresult as WORD;
            }
        }
        _ => {}
    }
    return result as ::core::ffi::c_int;
}

unsafe extern "C" fn CC_DrawCurrentFocusRect(lpp: *const CCPRIV) {
    if !(*lpp).hwndFocus.is_null() {
        let hdc: HDC = GetDC((*lpp).hwndFocus);
        DrawFocusRect(hdc, core::ptr::addr_of!((*lpp).focusRect));
        ReleaseDC((*lpp).hwndFocus, hdc);
    }
}

unsafe extern "C" fn CC_DrawFocusRect(lpp: *mut CCPRIV, hwnd: HWND, x: i32, y: i32, rows: i32, cols: i32) {
    let mut rect: RECT = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    let mut dx: i32;
    let mut dy: i32;
    let mut hdc: HDC;

    CC_DrawCurrentFocusRect(lpp); /* remove current focus rect */
    /* calculate new rect */
    GetClientRect(hwnd, &mut rect as *mut RECT);
    dx = (rect.right - rect.left) / cols;
    dy = (rect.bottom - rect.top) / rows;
    rect.left += (x * dx) - 2;
    rect.top += (y * dy) - 2;
    rect.right = rect.left + dx;
    rect.bottom = rect.top + dy;
    /* draw it */
    hdc = GetDC(hwnd);
    DrawFocusRect(hdc, &mut rect as *mut RECT);
    (*lpp).focusRect = rect;
    (*lpp).hwndFocus = hwnd;
    ReleaseDC(hwnd, hdc);
}

unsafe extern "C" fn CC_MouseCheckPredefColorArray(
    lpp: *mut CCPRIV,
    rows: i32,
    cols: i32,
    lParam: LPARAM,
) -> BOOL {
    let mut hwnd: HWND = core::ptr::null_mut();
    let mut point: POINT = POINT { x: 0, y: 0 };
    let mut rect: RECT = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    let mut dx: i32 = 0;
    let mut dy: i32 = 0;
    let mut x: i32 = 0;
    let mut y: i32 = 0;

    CONV_LPARAMTOPOINT!(lParam, core::ptr::addr_of_mut!(point));
    ClientToScreen((*lpp).hwndSelf, core::ptr::addr_of_mut!(point));
    hwnd = GetDlgItem((*lpp).hwndSelf, (COLOR_BOX1 as i32));
    GetWindowRect(hwnd, core::ptr::addr_of_mut!(rect));
    if PtInRect(core::ptr::addr_of_mut!(rect) as *const RECT, point) != 0 {
        dx = (rect.right - rect.left) / cols;
        dy = (rect.bottom - rect.top) / rows;
        ScreenToClient(hwnd, core::ptr::addr_of_mut!(point));

        if point.x % dx < (dx - DISTANCE)
            && point.y % dy < (dy - DISTANCE)
        {
            x = point.x / dx;
            y = point.y / dy;
            (*(*lpp).lpcc).rgbResult = predefcolors[y as usize][x as usize];
            CC_DrawFocusRect(lpp, hwnd, x, y, rows, cols);
            return (TRUE) as BOOL;
        }
    }
    return (FALSE) as BOOL;
}

unsafe extern "C" fn CC_MouseCheckUserColorArray(lpp: *mut CCPRIV, rows: core::ffi::c_int, cols: core::ffi::c_int, lParam: LPARAM) -> BOOL {
    let mut hwnd: HWND = core::ptr::null_mut();
    let mut point: POINT = POINT { x: 0, y: 0 };
    let mut rect: RECT = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    let mut dx: core::ffi::c_int;
    let mut dy: core::ffi::c_int;
    let mut x: core::ffi::c_int;
    let mut y: core::ffi::c_int;
    let crarr: *mut COLORREF = (*(*lpp).lpcc).lpCustColors;

    // CONV_LPARAMTOPOINT(lParam, &point)
    point.x = ((lParam as usize) & 0xffff) as u16 as i16 as LONG;
    point.y = ((((lParam as usize) >> 16) & 0xffff) as u16 as i16) as LONG;

    ClientToScreen((*lpp).hwndSelf, core::ptr::addr_of_mut!(point));
    hwnd = GetDlgItem((*lpp).hwndSelf, (COLOR_CUSTOM1 as i32));
    GetWindowRect(hwnd, core::ptr::addr_of_mut!(rect));
    if PtInRect(core::ptr::addr_of_mut!(rect) as LPCRECT, point) != 0 {
        dx = ((rect.right - rect.left) / cols as LONG) as core::ffi::c_int;
        dy = ((rect.bottom - rect.top) / rows as LONG) as core::ffi::c_int;
        ScreenToClient(hwnd, core::ptr::addr_of_mut!(point));

        if (point.x % dx as LONG) < (dx - DISTANCE) as LONG
            && (point.y % dy as LONG) < (dy - DISTANCE) as LONG
        {
            x = (point.x / dx as LONG) as core::ffi::c_int;
            y = (point.y / dy as LONG) as core::ffi::c_int;
            (*(*lpp).lpcc).rgbResult = *crarr.offset((x + cols * y) as isize);
            CC_DrawFocusRect(lpp, hwnd, x, y, rows, cols);
            return (TRUE) as BOOL;
        }
    }
    return (FALSE) as BOOL;
}

unsafe extern "C" fn CC_MouseCheckColorGraph(
    mut hDlg: HWND,
    mut dlgitem: ::core::ffi::c_int,
    mut hori: *mut ::core::ffi::c_int,
    mut vert: *mut ::core::ffi::c_int,
    mut lParam: LPARAM,
) -> BOOL {
    let mut hwnd: HWND = core::ptr::null_mut();
    let mut point: POINT = POINT { x: 0, y: 0 };
    let mut rect: RECT = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    let mut x: ::core::ffi::c_int;
    let mut y: ::core::ffi::c_int;

    // CONV_LPARAMTOPOINT(lParam, &point);
    point.x = ((lParam as DWORD_PTR) & 0xffff as DWORD_PTR) as WORD as ::core::ffi::c_short as LONG;
    point.y = (((lParam as DWORD_PTR) >> 16) & 0xffff as DWORD_PTR) as WORD as ::core::ffi::c_short as LONG;

    ClientToScreen(hDlg, core::ptr::addr_of_mut!(point));
    hwnd = GetDlgItem(hDlg, dlgitem);
    GetWindowRect(hwnd, core::ptr::addr_of_mut!(rect));

    if PtInRect(core::ptr::addr_of!(rect), point) == 0 {
        return (FALSE) as BOOL;
    }

    GetClientRect(hwnd, core::ptr::addr_of_mut!(rect));
    ScreenToClient(hwnd, core::ptr::addr_of_mut!(point));

    x = ((point.x * MAXHORI as LONG) / rect.right) as ::core::ffi::c_int;
    y = (((rect.bottom - point.y) * MAXVERT as LONG) / rect.bottom) as ::core::ffi::c_int;

    if x < 0 {
        x = 0;
    }
    if y < 0 {
        y = 0;
    }
    if x > MAXHORI {
        x = MAXHORI;
    }
    if y > MAXVERT {
        y = MAXVERT;
    }

    if !hori.is_null() {
        *hori = x;
    }
    if !vert.is_null() {
        *vert = y;
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn CC_MouseCheckResultWindow(mut hDlg: HWND, mut lParam: LPARAM) -> BOOL {
    let mut hwnd: HWND = core::ptr::null_mut::<HWND__>();
    let mut point: POINT = POINT { x: 0, y: 0 };
    let mut rect: RECT = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    (*core::ptr::addr_of_mut!(point)).x = (lParam as DWORD_PTR & 0xffff as DWORD_PTR) as WORD as ::core::ffi::c_short as LONG;
    (*core::ptr::addr_of_mut!(point)).y = ((lParam as DWORD_PTR >> 16 as ::core::ffi::c_int) & 0xffff as DWORD_PTR) as WORD as ::core::ffi::c_short as LONG;
    ClientToScreen(hDlg, core::ptr::addr_of_mut!(point));
    hwnd = GetDlgItem(hDlg, (COLOR_CURRENT as i32));
    GetWindowRect(hwnd, core::ptr::addr_of_mut!(rect));
    if PtInRect(core::ptr::addr_of_mut!(rect) as LPCRECT, point) != 0 {
        PostMessageA(hDlg, WM_COMMAND, (COLOR_SOLID) as WPARAM, 0);
        return (TRUE) as BOOL;
    }
    return (FALSE) as BOOL;
}

unsafe extern "C" fn CC_CheckDigitsInEdit(
    mut infoPtr: *mut CCPRIV,
    mut hwnd: HWND,
    mut maxval: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut result: ::core::ffi::c_int = 0;
    let mut value: ::core::ffi::c_int = 0;
    let mut buffer: [::core::ffi::c_char; 30 as usize] =
        [0; 30 as usize];

    GetWindowTextA(
        hwnd,
        &raw mut buffer as LPSTR,
        ARRAY_SIZE!(buffer) as ::core::ffi::c_int,
    );
    m = strlen(&raw mut buffer as *mut ::core::ffi::c_char) as ::core::ffi::c_int;
    result = 0 as ::core::ffi::c_int;

    i = 0 as ::core::ffi::c_int;
    while i < m {
        if (buffer[i as usize] as ::core::ffi::c_int) < '0' as i32
            || buffer[i as usize] as ::core::ffi::c_int > '9' as i32
        {
            k = i + 1 as ::core::ffi::c_int;
            while k <= m {
                buffer[i as usize] = buffer[k as usize];
                m -= 1;
                k += 1;
            }
            buffer[m as usize] = 0 as ::core::ffi::c_char;
            result = 1 as ::core::ffi::c_int;
        }
        i += 1;
    }

    value = atoi(&raw mut buffer as *mut ::core::ffi::c_char) as ::core::ffi::c_int;
    if value > maxval {
        value = maxval;
        sprintf(
            &raw mut buffer as *mut ::core::ffi::c_char,
            b"%d\0" as *const u8 as *const ::core::ffi::c_char,
            maxval,
        );
        result = 2 as ::core::ffi::c_int;
    }
    if result != 0 {
        let mut editpos: LRESULT = SendMessageA(
            hwnd,
            EM_GETSEL as UINT,
            0 as WPARAM,
            0 as LPARAM,
        );
        (*infoPtr).updating = TRUE as BOOL;
        SetWindowTextA(
            hwnd,
            &raw mut buffer as *mut ::core::ffi::c_char as LPCSTR,
        );
        SendMessageA(
            hwnd,
            EM_SETSEL as UINT,
            0 as WPARAM,
            editpos as LPARAM,
        );
        (*infoPtr).updating = FALSE as BOOL;
    }
    return value;
}

unsafe extern "C" fn CC_PaintSelectedColor(infoPtr: *const CCPRIV) {
    if IsWindowVisible(GetDlgItem((*infoPtr).hwndSelf, (COLOR_RAINBOW as i32))) != 0 {
        let mut rect: RECT = core::mem::zeroed();
        let mut hdc: HDC = core::ptr::null_mut();
        let mut hBrush: HBRUSH = core::ptr::null_mut();
        let mut hwnd: HWND = GetDlgItem((*infoPtr).hwndSelf, (COLOR_CURRENT as i32));

        hdc = GetDC(hwnd);
        GetClientRect(hwnd, core::ptr::addr_of_mut!(rect));
        hBrush = CreateSolidBrush((*(*infoPtr).lpcc).rgbResult);
        if !hBrush.is_null() {
            FillRect(hdc, core::ptr::addr_of_mut!(rect), hBrush);
            DrawEdge(hdc, core::ptr::addr_of_mut!(rect), BDR_SUNKENOUTER, BF_RECT);
            DeleteObject((hBrush).cast());
        }
        ReleaseDC(hwnd, hdc);
    }
}

unsafe extern "C" fn CC_PaintTriangle(infoPtr: *mut CCPRIV) {
    let mut hDC: HDC = core::ptr::null_mut();
    let mut temp: i32;
    let mut w: i32 = LOWORD!(GetDialogBaseUnits()) as i32 / 2;
    let mut points: [POINT; 3] = core::mem::zeroed();
    let mut height: i32;
    let mut oben: i32;
    let mut rect: RECT = core::mem::zeroed();
    let mut hbr: HBRUSH = core::ptr::null_mut();
    let hwnd: HWND = GetDlgItem((*infoPtr).hwndSelf, (COLOR_LUMSCROLL as i32));

    if IsWindowVisible(GetDlgItem((*infoPtr).hwndSelf, (COLOR_RAINBOW as i32))) != 0
    {
        /* if full size */
        GetClientRect(hwnd, core::ptr::addr_of_mut!(rect));
        height = rect.bottom;
        hDC = GetDC((*infoPtr).hwndSelf);
        points[0].y = rect.top;
        points[0].x = rect.right; /*  |  /|  */
        ClientToScreen(hwnd, points.as_mut_ptr()); /*  | / |  */
        ScreenToClient((*infoPtr).hwndSelf, points.as_mut_ptr()); /*  |<  |  */
        oben = points[0].y; /*  | \ |  */
        /*  |  \|  */

        temp = height * (*infoPtr).l;
        points[0].x += 1;
        points[0].y = oben + height - temp / MAXVERT;
        points[1].y = points[0].y + w;
        points[2].y = points[0].y - w;
        let xv = points[0].x + w;
        points[1].x = xv;
        points[2].x = xv;

        hbr = GetClassLongPtrW(hwnd, GCLP_HBRBACKGROUND) as HBRUSH;
        if hbr.is_null() {
            hbr = GetSysColorBrush((COLOR_BTNFACE as i32));
        }
        FillRect(hDC, core::ptr::addr_of_mut!((*infoPtr).old3angle) as LPCRECT, hbr);
        (*infoPtr).old3angle.left = points[0].x;
        (*infoPtr).old3angle.right = points[1].x + 1;
        (*infoPtr).old3angle.top = points[2].y - 1;
        (*infoPtr).old3angle.bottom = points[1].y + 1;

        hbr = SelectObject(hDC, GetStockObject((BLACK_BRUSH as i32))) as HBRUSH;
        Polygon(hDC, points.as_mut_ptr(), 3);
        SelectObject(hDC, hbr as HGDIOBJ);

        ReleaseDC((*infoPtr).hwndSelf, hDC);
    }
}

unsafe extern "C" fn CC_PaintCross(infoPtr: *mut CCPRIV) {
    let hwnd: HWND = GetDlgItem((*infoPtr).hwndSelf, (COLOR_RAINBOW as i32));

    if IsWindowVisible(hwnd) != 0 {   /* if full size */
        let mut hDC: HDC = core::ptr::null_mut();
        let w: core::ffi::c_int;
        let wc: core::ffi::c_int;
        // __REACTOS__ branch selected; non-REACTOS branch kept as dead code so its callees stay in the body
        if true {
            w = 8;
            wc = 6;
        } else {
            w = GetDialogBaseUnits() - 1;
            wc = GetDialogBaseUnits() * 3 / 4;
        }
        let mut rect: RECT = core::mem::zeroed();
        let mut point: POINT = core::mem::zeroed();
        let mut p: POINT = core::mem::zeroed();
        let mut region: HRGN = core::ptr::null_mut();
        let mut hPen: HPEN = core::ptr::null_mut();
        let x: core::ffi::c_int;
        let y: core::ffi::c_int;

        x = (*infoPtr).h;
        y = (*infoPtr).s;

        GetClientRect(hwnd, core::ptr::addr_of_mut!(rect));
        hDC = GetDC(hwnd);
        region = CreateRectRgnIndirect(core::ptr::addr_of_mut!(rect));
        SelectClipRgn(hDC, region);
        DeleteObject((region).cast());

        point.x = (rect.right * x) / MAXHORI;
        point.y = rect.bottom - (rect.bottom * y) / MAXVERT;
        if (*infoPtr).oldcross.left != (*infoPtr).oldcross.right {
            BitBlt(
                hDC,
                (*infoPtr).oldcross.left,
                (*infoPtr).oldcross.top,
                (*infoPtr).oldcross.right - (*infoPtr).oldcross.left,
                (*infoPtr).oldcross.bottom - (*infoPtr).oldcross.top,
                (*infoPtr).hdcMem,
                (*infoPtr).oldcross.left,
                (*infoPtr).oldcross.top,
                SRCCOPY,
            );
        }

        (*infoPtr).oldcross.left = point.x - w - 3;
        (*infoPtr).oldcross.right = point.x + w + 3;
        (*infoPtr).oldcross.top = point.y - w - 3;
        (*infoPtr).oldcross.bottom = point.y + w + 3;

        hPen = CreatePen((PS_SOLID as i32), 3, RGB!(0, 0, 0)); /* -black- color */
        hPen = (SelectObject(hDC, (hPen).cast())).cast();
        MoveToEx(hDC, point.x - w, point.y, core::ptr::addr_of_mut!(p));
        LineTo(hDC, point.x - wc, point.y);
        MoveToEx(hDC, point.x + wc, point.y, core::ptr::addr_of_mut!(p));
        LineTo(hDC, point.x + w, point.y);
        MoveToEx(hDC, point.x, point.y - w, core::ptr::addr_of_mut!(p));
        LineTo(hDC, point.x, point.y - wc);
        MoveToEx(hDC, point.x, point.y + wc, core::ptr::addr_of_mut!(p));
        LineTo(hDC, point.x, point.y + w);
        DeleteObject(SelectObject(hDC, (hPen).cast()));

        ReleaseDC(hwnd, hDC);
    }
}

unsafe extern "C" fn CC_PrepareColorGraph(infoPtr: *mut CCPRIV) {
    let mut sdif: ::core::ffi::c_int = 0;
    let mut hdif: ::core::ffi::c_int = 0;
    let mut xdif: ::core::ffi::c_int = 0;
    let mut ydif: ::core::ffi::c_int = 0;
    let mut hue: ::core::ffi::c_int = 0;
    let mut sat: ::core::ffi::c_int = 0;
    let mut hwnd: HWND = GetDlgItem((*infoPtr).hwndSelf, (COLOR_RAINBOW as i32));
    let mut hbrush: HBRUSH = core::ptr::null_mut();
    let mut hdc: HDC = core::ptr::null_mut();
    let mut rect: RECT = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    let mut client: RECT = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    let mut hcursor: HCURSOR = SetCursor(LoadCursorW(
        core::ptr::null_mut(),
        IDC_WAIT as LPCWSTR,
    ));

    GetClientRect(hwnd, core::ptr::addr_of_mut!(client));
    hdc = GetDC(hwnd);
    (*infoPtr).hdcMem = CreateCompatibleDC(hdc);
    (*infoPtr).hbmMem = CreateCompatibleBitmap(hdc, client.right, client.bottom);
    SelectObject((*infoPtr).hdcMem, ((*infoPtr).hbmMem).cast());

    xdif = client.right / XSTEPS;
    ydif = client.bottom / YSTEPS + 1;
    hdif = 239 / XSTEPS;
    sdif = 240 / YSTEPS;
    hue = 0;
    rect.left = hue;
    while hue < 239 + hdif {
        rect.right = rect.left + xdif;
        rect.bottom = client.bottom;
        sat = 0;
        while sat < 240 + sdif {
            rect.top = rect.bottom - ydif;
            hbrush = CreateSolidBrush(CC_HSLtoRGB(hue, sat, 120));
            FillRect((*infoPtr).hdcMem, core::ptr::addr_of_mut!(rect), hbrush);
            DeleteObject((hbrush).cast());
            rect.bottom = rect.top;
            sat += sdif;
        }
        rect.left = rect.right;
        hue += hdif;
    }
    ReleaseDC(hwnd, hdc);
    SetCursor(hcursor);
}

unsafe extern "C" fn CC_PaintColorGraph(infoPtr: *mut CCPRIV) {
    let hwnd: HWND = GetDlgItem((*infoPtr).hwndSelf, (COLOR_RAINBOW as i32));
    let mut hDC: HDC = core::ptr::null_mut();
    let mut rect: RECT = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };

    if IsWindowVisible(hwnd) != 0 {
        if (*infoPtr).hdcMem.is_null() {
            CC_PrepareColorGraph(infoPtr);
        }

        hDC = GetDC(hwnd);
        GetClientRect(hwnd, core::ptr::addr_of_mut!(rect));
        if !(*infoPtr).hdcMem.is_null() {
            BitBlt(
                hDC,
                0,
                0,
                rect.right,
                rect.bottom,
                (*infoPtr).hdcMem,
                0,
                0,
                SRCCOPY,
            );
        } else {
            WARN!("choose color: hdcMem is not defined\n");
        }
        ReleaseDC(hwnd, hDC);
    }
}

unsafe extern "C" fn CC_PaintLumBar(infoPtr: *const CCPRIV) {
    let mut hwnd: HWND = GetDlgItem((*infoPtr).hwndSelf, (COLOR_LUMSCROLL as i32));
    let mut rect: RECT = core::mem::zeroed();
    let mut client: RECT = core::mem::zeroed();
    let mut lum: i32;
    let mut ldif: i32;
    let mut ydif: i32;
    let mut hbrush: HBRUSH = core::ptr::null_mut();
    let mut hDC: HDC = core::ptr::null_mut();

    if IsWindowVisible(hwnd) != 0 {
        hDC = GetDC(hwnd);
        GetClientRect(hwnd, core::ptr::addr_of_mut!(client));
        rect = client;

        ldif = 240 / YSTEPS;
        ydif = client.bottom / YSTEPS + 1;
        lum = 0;
        while lum < 240 + ldif {
            rect.top = max!(0, rect.bottom - ydif);
            hbrush = CreateSolidBrush(CC_HSLtoRGB((*infoPtr).h, (*infoPtr).s, lum));
            FillRect(hDC, core::ptr::addr_of_mut!(rect), hbrush);
            DeleteObject((hbrush).cast());
            rect.bottom = rect.top;
            lum += ldif;
        }
        GetClientRect(hwnd, core::ptr::addr_of_mut!(rect));
        DrawEdge(
            hDC,
            core::ptr::addr_of_mut!(rect),
            BDR_SUNKENOUTER as u32,
            BF_RECT as u32,
        );
        ReleaseDC(hwnd, hDC);
    }
}

unsafe extern "C" fn CC_EditSetRGB(infoPtr: *mut CCPRIV) {
    if IsWindowVisible(GetDlgItem((*infoPtr).hwndSelf, (COLOR_RAINBOW as i32))) != 0 {   /* if full size */
        let mut cr: COLORREF = (*(*infoPtr).lpcc).rgbResult;
        let mut r: ::core::ffi::c_int = GetRValue!(cr) as ::core::ffi::c_int;
        let mut g: ::core::ffi::c_int = GetGValue!(cr) as ::core::ffi::c_int;
        let mut b: ::core::ffi::c_int = GetBValue!(cr) as ::core::ffi::c_int;

        (*infoPtr).updating = (TRUE as i32);
        SetDlgItemInt((*infoPtr).hwndSelf, (COLOR_RED as i32), r as UINT, (TRUE) as BOOL);
        SetDlgItemInt((*infoPtr).hwndSelf, (COLOR_GREEN as i32), g as UINT, (TRUE) as BOOL);
        SetDlgItemInt((*infoPtr).hwndSelf, (COLOR_BLUE as i32), b as UINT, (TRUE) as BOOL);
        (*infoPtr).updating = (FALSE as i32);
    }
}

unsafe extern "C" fn CC_EditSetHSL(infoPtr: *mut CCPRIV) {
    if IsWindowVisible(GetDlgItem((*infoPtr).hwndSelf, (COLOR_RAINBOW as i32))) != 0 {
        (*infoPtr).updating = (TRUE as i32);
        SetDlgItemInt((*infoPtr).hwndSelf, (COLOR_HUE as i32), (*infoPtr).h as UINT, (TRUE) as BOOL);
        SetDlgItemInt((*infoPtr).hwndSelf, (COLOR_SAT as i32), (*infoPtr).s as UINT, (TRUE) as BOOL);
        SetDlgItemInt((*infoPtr).hwndSelf, (COLOR_LUM as i32), (*infoPtr).l as UINT, (TRUE) as BOOL);
        (*infoPtr).updating = (FALSE as i32);
    }
    CC_PaintLumBar(infoPtr);
}

unsafe extern "C" fn CC_SwitchToFullSize(infoPtr: *mut CCPRIV, lprect: *const RECT) {
 let mut i: core::ffi::c_int;

 EnableWindow(GetDlgItem((*infoPtr).hwndSelf, (COLOR_MIX as i32)), (FALSE) as BOOL);
 CC_PrepareColorGraph(infoPtr);
 i = (COLOR_HUE as i32);
 while i <= (COLOR_BLUE as i32) {
   ShowWindow(GetDlgItem((*infoPtr).hwndSelf, i), (SW_SHOW as i32));
   i += 1;
 }
 i = (COLOR_HUEACCEL as i32);
 while i <= (COLOR_BLUEACCEL as i32) {
   ShowWindow(GetDlgItem((*infoPtr).hwndSelf, i), (SW_SHOW as i32));
   i += 1;
 }
 ShowWindow(GetDlgItem((*infoPtr).hwndSelf, (COLOR_SOLID as i32)), (SW_SHOW as i32));
 ShowWindow(GetDlgItem((*infoPtr).hwndSelf, (COLOR_ADD as i32)), (SW_SHOW as i32));
 ShowWindow(GetDlgItem((*infoPtr).hwndSelf, 1090), (SW_SHOW as i32));

 if !lprect.is_null() {
   SetWindowPos((*infoPtr).hwndSelf, core::ptr::null_mut(), 0, 0, (*lprect).right - (*lprect).left,
     (*lprect).bottom - (*lprect).top, SWP_NOMOVE | SWP_NOZORDER);
 }

 ShowWindow(GetDlgItem((*infoPtr).hwndSelf, (COLOR_LUMSCROLL as i32)), (SW_SHOW as i32));
 ShowWindow(GetDlgItem((*infoPtr).hwndSelf, (COLOR_CURRENT as i32)), (SW_SHOW as i32));

 CC_EditSetRGB(infoPtr);
 CC_EditSetHSL(infoPtr);
 ShowWindow(GetDlgItem((*infoPtr).hwndSelf, (COLOR_RAINBOW as i32)), (SW_SHOW as i32));
 UpdateWindow(GetDlgItem((*infoPtr).hwndSelf, (COLOR_RAINBOW as i32)));
}

unsafe extern "C" fn CC_PaintPredefColorArray(infoPtr: *const CCPRIV, rows: ::core::ffi::c_int, cols: ::core::ffi::c_int) {
    let mut hwnd: HWND = GetDlgItem((*infoPtr).hwndSelf, (COLOR_BOX1 as i32));
    let mut rect: RECT = tagRECT { left: 0, top: 0, right: 0, bottom: 0 };
    let mut blockrect: RECT = tagRECT { left: 0, top: 0, right: 0, bottom: 0 };
    let mut hdc: HDC = ::core::ptr::null_mut::<HDC__>();
    let mut hBrush: HBRUSH = ::core::ptr::null_mut::<HBRUSH__>();
    let mut dx: ::core::ffi::c_int = 0;
    let mut dy: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;

    GetClientRect(hwnd, core::ptr::addr_of_mut!(rect));
    dx = (rect.right / cols as LONG) as ::core::ffi::c_int;
    dy = (rect.bottom / rows as LONG) as ::core::ffi::c_int;
    k = rect.left as ::core::ffi::c_int;

    hdc = GetDC(hwnd);
    GetClientRect(hwnd, core::ptr::addr_of_mut!(rect));
    hBrush = GetClassLongPtrW(hwnd, GCLP_HBRBACKGROUND) as HBRUSH;
    if hBrush.is_null() {
        hBrush = GetSysColorBrush((COLOR_BTNFACE as i32));
    }
    FillRect(hdc, core::ptr::addr_of_mut!(rect), hBrush);

    j = 0 as ::core::ffi::c_int;
    while j < rows {
        i = 0 as ::core::ffi::c_int;
        while i < cols {
            hBrush = CreateSolidBrush(predefcolors[j as usize][i as usize]);
            if !hBrush.is_null() {
                blockrect.left = rect.left;
                blockrect.top = rect.top;
                blockrect.right = rect.left + dx as LONG - DISTANCE as LONG;
                blockrect.bottom = rect.top + dy as LONG - DISTANCE as LONG;
                FillRect(hdc, core::ptr::addr_of_mut!(blockrect), hBrush);
                DrawEdge(hdc, core::ptr::addr_of_mut!(blockrect), BDR_SUNKEN as UINT, BF_RECT as UINT);
                DeleteObject((hBrush).cast());
            }
            rect.left += dx as LONG;
            i += 1;
        }
        rect.top += dy as LONG;
        rect.left = k as LONG;
        j += 1;
    }

    ReleaseDC(hwnd, hdc);
    if (*infoPtr).hwndFocus == hwnd {
        CC_DrawCurrentFocusRect(infoPtr);
    }
}

unsafe extern "C" fn CC_PaintUserColorArray(mut infoPtr: *const CCPRIV, mut rows: ::core::ffi::c_int, mut cols: ::core::ffi::c_int) {
    let mut hwnd: HWND = GetDlgItem((*infoPtr).hwndSelf, (COLOR_CUSTOM1 as i32));
    let mut rect: RECT = tagRECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    let mut blockrect: RECT = tagRECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    let mut hdc: HDC = ::core::ptr::null_mut::<HDC__>();
    let mut hBrush: HBRUSH = ::core::ptr::null_mut::<HBRUSH__>();
    let mut dx: ::core::ffi::c_int = 0;
    let mut dy: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    GetClientRect(hwnd, &raw mut rect);
    dx = (rect.right / cols as LONG) as ::core::ffi::c_int;
    dy = (rect.bottom / rows as LONG) as ::core::ffi::c_int;
    k = rect.left as ::core::ffi::c_int;
    hdc = GetDC(hwnd);
    if !hdc.is_null() {
        hBrush = GetClassLongPtrW(hwnd, GCLP_HBRBACKGROUND) as HBRUSH;
        if hBrush.is_null() {
            hBrush = GetSysColorBrush((COLOR_BTNFACE as i32));
        }
        FillRect(hdc, &raw mut rect as LPCRECT, hBrush);
        j = 0 as ::core::ffi::c_int;
        while j < rows {
            i = 0 as ::core::ffi::c_int;
            while i < cols {
                hBrush = CreateSolidBrush(
                    *(*(*infoPtr).lpcc)
                        .lpCustColors
                        .offset((i + j * cols) as isize),
                );
                if !hBrush.is_null() {
                    blockrect.left = rect.left;
                    blockrect.top = rect.top;
                    blockrect.right = rect.left + dx as LONG - DISTANCE as LONG;
                    blockrect.bottom = rect.top + dy as LONG - DISTANCE as LONG;
                    FillRect(hdc, &raw mut blockrect as LPCRECT, hBrush);
                    DrawEdge(hdc, &raw mut blockrect, BDR_SUNKEN as UINT, BF_RECT as UINT);
                    DeleteObject(hBrush as HGDIOBJ);
                }
                rect.left += dx as LONG;
                i += 1;
            }
            rect.top += dy as LONG;
            rect.left = k as LONG;
            j += 1;
        }
        ReleaseDC(hwnd, hdc);
    }
    if (*infoPtr).hwndFocus == hwnd {
        CC_DrawCurrentFocusRect(infoPtr);
    }
}

unsafe extern "C" fn CC_HookCallChk(lpcc: *const CHOOSECOLORW) -> BOOL {
    if !lpcc.is_null() {
        if ((*lpcc).Flags & (CC_ENABLEHOOK as DWORD)) != 0 {
            if core::ptr::addr_of!((*lpcc).lpfnHook).read_unaligned().is_some() {
                return (TRUE) as BOOL;
            }
        }
    }
    return (FALSE) as BOOL;
}

unsafe extern "C" fn CC_WMInitDialog(hDlg: HWND, wParam: WPARAM, lParam: LPARAM) -> LRESULT {
    let cc: *mut CHOOSECOLORW = lParam as *mut CHOOSECOLORW;
    let mut i: i32 = 0;
    let mut res: i32 = 0;
    let mut r: i32 = 0;
    let mut g: i32 = 0;
    let mut b: i32 = 0;
    let mut hwnd: HWND = core::ptr::null_mut();
    let mut rect: RECT = core::mem::zeroed();
    let mut point: POINT = core::mem::zeroed();
    let mut lpp: *mut CCPRIV = core::ptr::null_mut();

    if (*cc).lStructSize as usize != (core::mem::size_of::<CHOOSECOLORW>()) as usize {
        EndDialog(hDlg, (0) as INT_PTR);
        return (FALSE) as LRESULT;
    }

    lpp = heap_alloc_zero((core::mem::size_of::<CCPRIV>() as SIZE_T) as _) as *mut CCPRIV;
    (*lpp).lpcc = cc as LPCHOOSECOLORW;
    (*lpp).hwndSelf = hDlg;

    SetPropW(hDlg, RUSTCONV_WSTR_98D72BBBAEA6.as_ptr(), lpp as HANDLE);

    if ((*(*lpp).lpcc).Flags & ((CC_SHOWHELP) as DWORD)) == 0 {
        ShowWindow(
            GetDlgItem(hDlg, (pshHelp as i32)),
            (SW_HIDE) as INT,
        );
    }
    (*lpp).msetrgb = RegisterWindowMessageA(((SETRGBSTRINGA)).as_ptr() as LPCSTR);

    GetWindowRect(hDlg, core::ptr::addr_of_mut!((*lpp).fullsize));
    if ((*(*lpp).lpcc).Flags & ((CC_FULLOPEN) as DWORD)) != 0
        || ((*(*lpp).lpcc).Flags & ((CC_PREVENTFULLOPEN) as DWORD)) != 0
    {
        hwnd = GetDlgItem(hDlg, (COLOR_MIX) as i32);
        EnableWindow(hwnd, (FALSE) as BOOL);
    }
    if ((*(*lpp).lpcc).Flags & ((CC_FULLOPEN) as DWORD)) == 0
        || ((*(*lpp).lpcc).Flags & ((CC_PREVENTFULLOPEN) as DWORD)) != 0
    {
        rect = (*lpp).fullsize;
        res = (rect.bottom - rect.top) as i32;
        hwnd = GetDlgItem(hDlg, (COLOR_RAINBOW) as i32); /* cut at left border */
        point.y = (0) as LONG;
        point.x = point.y;
        ClientToScreen(hwnd, core::ptr::addr_of_mut!(point));
        ScreenToClient(hDlg, core::ptr::addr_of_mut!(point));
        GetClientRect(hDlg, core::ptr::addr_of_mut!(rect));
        point.x += GetSystemMetrics((SM_CXDLGFRAME) as i32) as LONG;
        SetWindowPos(
            hDlg,
            (0) as HWND,
            (0) as i32,
            (0) as i32,
            point.x as i32,
            res,
            ((SWP_NOMOVE) | (SWP_NOZORDER)) as UINT,
        );

        i = COLOR_HUE as i32;
        while i <= COLOR_BLUE as i32 {
            ShowWindow(
                GetDlgItem(hDlg, i),
                (SW_HIDE) as i32,
            );
            i += 1;
        }
        i = COLOR_HUEACCEL as i32;
        while i <= COLOR_BLUEACCEL as i32 {
            ShowWindow(
                GetDlgItem(hDlg, i),
                (SW_HIDE) as i32,
            );
            i += 1;
        }
        ShowWindow(
            GetDlgItem(hDlg, (COLOR_SOLID) as i32),
            (SW_HIDE) as i32,
        );
        ShowWindow(
            GetDlgItem(hDlg, (COLOR_ADD) as i32),
            (SW_HIDE) as i32,
        );
        ShowWindow(
            GetDlgItem(hDlg, (COLOR_RAINBOW) as i32),
            (SW_HIDE) as i32,
        );
        ShowWindow(
            GetDlgItem(hDlg, (COLOR_CURRENT) as i32),
            (SW_HIDE) as i32,
        );
        ShowWindow(
            GetDlgItem(hDlg, (1090) as i32),
            (SW_HIDE) as i32,
        );
    } else {
        CC_SwitchToFullSize(lpp, core::ptr::null::<RECT>());
    }
    res = (TRUE) as i32;
    i = COLOR_HUE as i32;
    while i <= COLOR_BLUE as i32 {
        SendMessageA(
            GetDlgItem(hDlg, i),
            (EM_LIMITTEXT) as UINT,
            (3) as WPARAM,
            (0) as LPARAM,
        ); /* max 3 digits:  xyz  */
        i += 1;
    }
    if CC_HookCallChk((*lpp).lpcc as *const CHOOSECOLORW) != 0 {
        res = CallWindowProcA(
            core::mem::transmute::<LPCCHOOKPROC, WNDPROC>((*(*lpp).lpcc).lpfnHook),
            hDlg,
            (WM_INITDIALOG) as UINT,
            wParam,
            lParam,
        ) as i32;
    }

    /* Set the initial values of the color chooser dialog */
    r = GetRValue!((*(*lpp).lpcc).rgbResult) as i32;
    g = GetGValue!((*(*lpp).lpcc).rgbResult) as i32;
    b = GetBValue!((*(*lpp).lpcc).rgbResult) as i32;

    CC_PaintSelectedColor(lpp);
    (*lpp).h = CC_RGBtoHSL('H' as i8, (*(*lpp).lpcc).rgbResult);
    (*lpp).s = CC_RGBtoHSL('S' as i8, (*(*lpp).lpcc).rgbResult);
    (*lpp).l = CC_RGBtoHSL('L' as i8, (*(*lpp).lpcc).rgbResult);

    /* Doing it the long way because CC_EditSetRGB/HSL doesn't seem to work */
    SetDlgItemInt(hDlg, (COLOR_HUE) as i32, (*lpp).h as UINT, (TRUE) as BOOL);
    SetDlgItemInt(hDlg, (COLOR_SAT) as i32, (*lpp).s as UINT, (TRUE) as BOOL);
    SetDlgItemInt(hDlg, (COLOR_LUM) as i32, (*lpp).l as UINT, (TRUE) as BOOL);
    SetDlgItemInt(hDlg, (COLOR_RED) as i32, r as UINT, (TRUE) as BOOL);
    SetDlgItemInt(hDlg, (COLOR_GREEN) as i32, g as UINT, (TRUE) as BOOL);
    SetDlgItemInt(hDlg, (COLOR_BLUE) as i32, b as UINT, (TRUE) as BOOL);

    CC_PaintCross(lpp);
    CC_PaintTriangle(lpp);

    return res as LRESULT;
}

unsafe extern "C" fn CC_WMCommand(
    lpp: *mut CCPRIV,
    wParam: WPARAM,
    lParam: LPARAM,
    notifyCode: WORD,
    hwndCtl: HWND,
) -> LRESULT {
    let mut r: core::ffi::c_int = 0;
    let mut g: core::ffi::c_int = 0;
    let mut b: core::ffi::c_int = 0;
    let mut i: core::ffi::c_int = 0;
    let mut xx: core::ffi::c_int = 0;
    let mut cokmsg: UINT = 0;
    let mut hdc: HDC = core::ptr::null_mut();
    let mut cr: *mut COLORREF = core::ptr::null_mut();

    'sw: {
        match (LOWORD!(wParam)) as u32 {
            COLOR_RED | COLOR_GREEN | COLOR_BLUE => {
                if notifyCode == (EN_UPDATE as WORD) && (*lpp).updating == 0 {
                    i = CC_CheckDigitsInEdit(lpp, hwndCtl, 255);
                    r = GetRValue!((*(*lpp).lpcc).rgbResult) as core::ffi::c_int;
                    g = GetGValue!((*(*lpp).lpcc).rgbResult) as core::ffi::c_int;
                    b = GetBValue!((*(*lpp).lpcc).rgbResult) as core::ffi::c_int;
                    xx = 0;
                    match (LOWORD!(wParam)) as u32 {
                        COLOR_RED => {
                            xx = (i != r) as core::ffi::c_int;
                            if xx != 0 {
                                r = i;
                            }
                        }
                        COLOR_GREEN => {
                            xx = (i != g) as core::ffi::c_int;
                            if xx != 0 {
                                g = i;
                            }
                        }
                        COLOR_BLUE => {
                            xx = (i != b) as core::ffi::c_int;
                            if xx != 0 {
                                b = i;
                            }
                        }
                        _ => {}
                    }
                    if xx != 0 {
                        (*(*lpp).lpcc).rgbResult = RGB!(r as BYTE, g as BYTE, b as BYTE);
                        CC_PaintSelectedColor(lpp);
                        (*lpp).h = CC_RGBtoHSL('H' as core::ffi::c_char, (*(*lpp).lpcc).rgbResult);
                        (*lpp).s = CC_RGBtoHSL('S' as core::ffi::c_char, (*(*lpp).lpcc).rgbResult);
                        (*lpp).l = CC_RGBtoHSL('L' as core::ffi::c_char, (*(*lpp).lpcc).rgbResult);
                        CC_EditSetHSL(lpp);
                        CC_PaintCross(lpp);
                        CC_PaintTriangle(lpp);
                        CC_PaintLumBar(lpp);
                    }
                }
                break 'sw;
            }

            COLOR_HUE | COLOR_SAT | COLOR_LUM => {
                if notifyCode == (EN_UPDATE as WORD) && (*lpp).updating == 0 {
                    i = CC_CheckDigitsInEdit(
                        lpp,
                        hwndCtl,
                        if LOWORD!(wParam) == (COLOR_HUE as u16) {
                            239
                        } else {
                            240
                        },
                    );
                    xx = 0;
                    match (LOWORD!(wParam)) as u32 {
                        COLOR_HUE => {
                            xx = (i != (*lpp).h) as core::ffi::c_int;
                            if xx != 0 {
                                (*lpp).h = i;
                            }
                        }
                        COLOR_SAT => {
                            xx = (i != (*lpp).s) as core::ffi::c_int;
                            if xx != 0 {
                                (*lpp).s = i;
                            }
                        }
                        COLOR_LUM => {
                            xx = (i != (*lpp).l) as core::ffi::c_int;
                            if xx != 0 {
                                (*lpp).l = i;
                            }
                        }
                        _ => {}
                    }
                    if xx != 0 {
                        (*(*lpp).lpcc).rgbResult = CC_HSLtoRGB((*lpp).h, (*lpp).s, (*lpp).l);
                        CC_PaintSelectedColor(lpp);
                        CC_EditSetRGB(lpp);
                        CC_PaintCross(lpp);
                        CC_PaintTriangle(lpp);
                        CC_PaintLumBar(lpp);
                    }
                }
                break 'sw;
            }

            COLOR_MIX => {
                CC_SwitchToFullSize(lpp, core::ptr::addr_of_mut!((*lpp).fullsize));
                SetFocus(GetDlgItem((*lpp).hwndSelf, (COLOR_HUE as i32)));
                break 'sw;
            }

            COLOR_ADD => {
                cr = (*(*lpp).lpcc).lpCustColors;
                *cr.offset(
                    (((*lpp).nextuserdef % 2) * 8
                        + (*lpp).nextuserdef / 2) as isize,
                ) = (*(*lpp).lpcc).rgbResult;
                (*lpp).nextuserdef += 1;
                if (*lpp).nextuserdef == 16 {
                    (*lpp).nextuserdef = 0;
                }
                CC_PaintUserColorArray(lpp, 2, 8);
                break 'sw;
            }

            COLOR_SOLID => {
                hdc = GetDC((*lpp).hwndSelf);
                (*(*lpp).lpcc).rgbResult = GetNearestColor(hdc, (*(*lpp).lpcc).rgbResult);
                ReleaseDC((*lpp).hwndSelf, hdc);
                CC_EditSetRGB(lpp);
                CC_PaintSelectedColor(lpp);
                (*lpp).h = CC_RGBtoHSL('H' as core::ffi::c_char, (*(*lpp).lpcc).rgbResult);
                (*lpp).s = CC_RGBtoHSL('S' as core::ffi::c_char, (*(*lpp).lpcc).rgbResult);
                (*lpp).l = CC_RGBtoHSL('L' as core::ffi::c_char, (*(*lpp).lpcc).rgbResult);
                CC_EditSetHSL(lpp);
                CC_PaintCross(lpp);
                CC_PaintTriangle(lpp);
                break 'sw;
            }

            pshHelp => {
                i = RegisterWindowMessageA((HELPMSGSTRINGA).as_ptr()) as core::ffi::c_int;
                if !(*(*lpp).lpcc).hwndOwner.is_null() {
                    SendMessageA(
                        (*(*lpp).lpcc).hwndOwner,
                        i as UINT,
                        0,
                        (*lpp).lpcc as LPARAM,
                    );
                }
                if CC_HookCallChk((*lpp).lpcc as *const CHOOSECOLORW) != 0 {
                    CallWindowProcA(
                        ::core::mem::transmute::<LPCCHOOKPROC, WNDPROC>((*(*lpp).lpcc).lpfnHook),
                        (*lpp).hwndSelf,
                        WM_COMMAND,
                        psh15 as WPARAM,
                        (*lpp).lpcc as LPARAM,
                    );
                }
                break 'sw;
            }

            IDOK => {
                cokmsg = RegisterWindowMessageA((COLOROKSTRINGA).as_ptr());
                if !(*(*lpp).lpcc).hwndOwner.is_null() {
                    if SendMessageA(
                        (*(*lpp).lpcc).hwndOwner,
                        cokmsg,
                        0,
                        (*lpp).lpcc as LPARAM,
                    ) != 0
                    {
                        break 'sw; /* do NOT close */
                    }
                }
                EndDialog((*lpp).hwndSelf, 1);
                return (TRUE) as LRESULT;
            }

            IDCANCEL => {
                EndDialog((*lpp).hwndSelf, 0);
                return (TRUE) as LRESULT;
            }

            _ => {}
        }
    }
    return (FALSE) as LRESULT;
}

unsafe extern "C" fn CC_WMPaint(lpp: *mut CCPRIV) -> LRESULT {
    let mut ps: PAINTSTRUCT = core::mem::zeroed();

    BeginPaint((*lpp).hwndSelf, core::ptr::addr_of_mut!(ps));
    /* we have to paint dialog children except text and buttons */
    CC_PaintPredefColorArray(lpp, 6, 8);
    CC_PaintUserColorArray(lpp, 2, 8);
    CC_PaintLumBar(lpp);
    CC_PaintTriangle(lpp);
    CC_PaintSelectedColor(lpp);
    CC_PaintColorGraph(lpp);
    CC_PaintCross(lpp);
    EndPaint((*lpp).hwndSelf, core::ptr::addr_of_mut!(ps));

    return (TRUE) as LRESULT;
}

unsafe extern "C" fn CC_WMLButtonUp(infoPtr: *mut CCPRIV) -> LRESULT {
    if (*infoPtr).capturedGraph != 0 {
        ClipCursor(core::ptr::null());
        (*infoPtr).capturedGraph = 0;
        ReleaseCapture();
        CC_PaintCross(infoPtr);
        return 1;
    }
    return 0;
}

unsafe extern "C" fn CC_WMMouseMove(infoPtr: *mut CCPRIV, lParam: LPARAM) -> LRESULT {
    if (*infoPtr).capturedGraph != 0 {
        let mut ptrh: *mut core::ffi::c_int = core::ptr::null_mut();
        let mut ptrs: *mut core::ffi::c_int = core::ptr::addr_of_mut!((*infoPtr).l);
        if (*infoPtr).capturedGraph == (COLOR_RAINBOW as i32) {
            ptrh = core::ptr::addr_of_mut!((*infoPtr).h);
            ptrs = core::ptr::addr_of_mut!((*infoPtr).s);
        }
        if CC_MouseCheckColorGraph(
            (*infoPtr).hwndSelf,
            (*infoPtr).capturedGraph,
            ptrh,
            ptrs,
            lParam,
        ) != 0
        {
            (*(*infoPtr).lpcc).rgbResult =
                CC_HSLtoRGB((*infoPtr).h, (*infoPtr).s, (*infoPtr).l);
            CC_EditSetRGB(infoPtr);
            CC_EditSetHSL(infoPtr);
            CC_PaintCross(infoPtr);
            CC_PaintTriangle(infoPtr);
            CC_PaintSelectedColor(infoPtr);
        } else {
            ReleaseCapture();
            (*infoPtr).capturedGraph = 0;
        }
        return 1;
    }
    return 0;
}

unsafe extern "C" fn CC_WMLButtonDown(infoPtr: *mut CCPRIV, lParam: LPARAM) -> LRESULT {
    let mut i: ::core::ffi::c_int = 0;

    if CC_MouseCheckPredefColorArray(infoPtr, 6, 8, lParam) != 0 {
        i = 1;
    } else if CC_MouseCheckUserColorArray(infoPtr, 2, 8, lParam) != 0 {
        i = 1;
    } else if CC_MouseCheckColorGraph(
        (*infoPtr).hwndSelf,
        (COLOR_RAINBOW as i32),
        &raw mut (*infoPtr).h,
        &raw mut (*infoPtr).s,
        lParam,
    ) != 0
    {
        i = 2;
        (*infoPtr).capturedGraph = (COLOR_RAINBOW as i32);
    } else if CC_MouseCheckColorGraph(
        (*infoPtr).hwndSelf,
        (COLOR_LUMSCROLL as i32),
        core::ptr::null_mut::<::core::ffi::c_int>(),
        &raw mut (*infoPtr).l,
        lParam,
    ) != 0
    {
        i = 2;
        (*infoPtr).capturedGraph = (COLOR_LUMSCROLL as i32);
    }
    if i == 2 {
        SetCapture((*infoPtr).hwndSelf);
        (*(*infoPtr).lpcc).rgbResult = CC_HSLtoRGB((*infoPtr).h, (*infoPtr).s, (*infoPtr).l);
    }
    if i == 1 {
        (*infoPtr).h = CC_RGBtoHSL('H' as i32 as ::core::ffi::c_char, (*(*infoPtr).lpcc).rgbResult);
        (*infoPtr).s = CC_RGBtoHSL('S' as i32 as ::core::ffi::c_char, (*(*infoPtr).lpcc).rgbResult);
        (*infoPtr).l = CC_RGBtoHSL('L' as i32 as ::core::ffi::c_char, (*(*infoPtr).lpcc).rgbResult);
    }
    if i != 0 {
        if (*infoPtr).capturedGraph != 0 {
            let mut rect: RECT = RECT {
                left: 0,
                top: 0,
                right: 0,
                bottom: 0,
            };
            GetWindowRect(
                GetDlgItem((*infoPtr).hwndSelf, (*infoPtr).capturedGraph),
                &raw mut rect,
            );
            ClipCursor(&raw mut rect);
        }
        CC_EditSetRGB(infoPtr);
        CC_EditSetHSL(infoPtr);
        CC_PaintCross(infoPtr);
        CC_PaintTriangle(infoPtr);
        CC_PaintSelectedColor(infoPtr);
        return TRUE as LRESULT;
    }
    return FALSE as LRESULT;
}

unsafe extern "system" fn ColorDlgProc(
    hDlg: HWND,
    message: UINT,
    wParam: WPARAM,
    lParam: LPARAM,
) -> INT_PTR {
    let mut res: ::core::ffi::c_int;
    let mut lpp: *mut CCPRIV = GetPropW(hDlg, RUSTCONV_WSTR_98D72BBBAEA6.as_ptr()) as *mut CCPRIV;

    if message != WM_INITDIALOG as UINT {
        if lpp.is_null() {
            return FALSE as INT_PTR;
        }
        res = 0 as ::core::ffi::c_int;
        if CC_HookCallChk((*lpp).lpcc as *const CHOOSECOLORW) != 0 {
            res = CallWindowProcA(
                ::core::mem::transmute::<LPCCHOOKPROC, WNDPROC>((*(*lpp).lpcc).lpfnHook),
                hDlg,
                message,
                wParam,
                lParam,
            ) as ::core::ffi::c_int;
        }
        if res != 0 {
            return res as INT_PTR;
        }
    }

    match message {
        WM_INITDIALOG => {
            return CC_WMInitDialog(hDlg, wParam, lParam) as INT_PTR;
        }
        WM_NCDESTROY => {
            ClipCursor(core::ptr::null_mut());
            DeleteDC((*lpp).hdcMem);
            DeleteObject((*lpp).hbmMem as HGDIOBJ);
            heap_free(lpp as *mut ::core::ffi::c_void);
            RemovePropW(hDlg, RUSTCONV_WSTR_98D72BBBAEA6.as_ptr());
        }
        WM_COMMAND => {
            if CC_WMCommand(
                lpp,
                wParam,
                lParam,
                HIWORD!(wParam) as WORD,
                lParam as HWND,
            ) != 0
            {
                return TRUE as INT_PTR;
            }
        }
        WM_PAINT => {
            if CC_WMPaint(lpp) != 0 {
                return TRUE as INT_PTR;
            }
        }
        WM_LBUTTONDBLCLK => {
            if CC_MouseCheckResultWindow(hDlg, lParam) != 0 {
                return TRUE as INT_PTR;
            }
        }
        WM_MOUSEMOVE => {
            if CC_WMMouseMove(lpp, lParam) != 0 {
                return TRUE as INT_PTR;
            }
        }
        WM_LBUTTONUP => {
            if CC_WMLButtonUp(lpp) != 0 {
                return TRUE as INT_PTR;
            }
        }
        WM_LBUTTONDOWN => {
            if CC_WMLButtonDown(lpp, lParam) != 0 {
                return TRUE as INT_PTR;
            }
        }
        _ => {}
    }

    return FALSE as INT_PTR;
}

#[no_mangle]
pub unsafe extern "system" fn ChooseColorW(lpChCol: *mut CHOOSECOLORW) -> BOOL {
    let mut hDlgTmpl: HANDLE = core::ptr::null_mut();
    let mut template: *const core::ffi::c_void = core::ptr::null();

    if lpChCol.is_null() {
        return (FALSE) as BOOL;
    }

    if ((*lpChCol).Flags & CC_ENABLETEMPLATEHANDLE) != 0 {
        template = LockResource(((*lpChCol).hInstance).cast()) as *const core::ffi::c_void;
        if template.is_null() {
            COMDLG32_SetCommDlgExtendedError(CDERR_LOADRESFAILURE);
            return (FALSE) as BOOL;
        }
    } else if ((*lpChCol).Flags & CC_ENABLETEMPLATE) != 0 {
        let mut hResInfo: HRSRC;
        hResInfo = FindResourceW(
            (*lpChCol).hInstance as HINSTANCE,
            (*lpChCol).lpTemplateName,
            (RT_DIALOG as LPWSTR),
        );
        if hResInfo.is_null() {
            COMDLG32_SetCommDlgExtendedError(CDERR_FINDRESFAILURE);
            return (FALSE) as BOOL;
        }
        hDlgTmpl = LoadResource((*lpChCol).hInstance as HINSTANCE, hResInfo) as HANDLE;
        if hDlgTmpl.is_null() || {
            template = LockResource(hDlgTmpl) as *const core::ffi::c_void;
            template.is_null()
        } {
            COMDLG32_SetCommDlgExtendedError(CDERR_LOADRESFAILURE);
            return (FALSE) as BOOL;
        }
    } else {
        let mut hResInfo: HRSRC;
        let mut hDlgTmpl: HGLOBAL;
        hResInfo = FindResourceW(
            COMDLG32_hInstance as HINSTANCE,
            RUSTCONV_WSTR_40B47FC807F7.as_ptr(),
            (RT_DIALOG as LPWSTR),
        );
        if hResInfo.is_null() {
            COMDLG32_SetCommDlgExtendedError(CDERR_FINDRESFAILURE);
            return (FALSE) as BOOL;
        }
        hDlgTmpl = LoadResource(COMDLG32_hInstance as HINSTANCE, hResInfo) as HGLOBAL;
        if hDlgTmpl.is_null() || {
            template = LockResource(hDlgTmpl) as *const core::ffi::c_void;
            template.is_null()
        } {
            COMDLG32_SetCommDlgExtendedError(CDERR_LOADRESFAILURE);
            return (FALSE) as BOOL;
        }
    }

    return DialogBoxIndirectParamW(
        COMDLG32_hInstance as HINSTANCE,
        template as LPCDLGTEMPLATE,
        (*lpChCol).hwndOwner,
        Some(ColorDlgProc),
        lpChCol as LPARAM,
    ) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn ChooseColorA(lpChCol: LPCHOOSECOLORA) -> BOOL {
    let mut template_name: LPWSTR = core::ptr::null_mut();
    let mut ret: BOOL = 0;

    let lpcc: *mut CHOOSECOLORW =
        heap_alloc_zero((core::mem::size_of::<CHOOSECOLORW>() as SIZE_T) as _) as *mut CHOOSECOLORW;
    (*lpcc).lStructSize = core::mem::size_of::<CHOOSECOLORW>() as DWORD;
    (*lpcc).hwndOwner = (*lpChCol).hwndOwner;
    (*lpcc).hInstance = (*lpChCol).hInstance;
    (*lpcc).rgbResult = (*lpChCol).rgbResult;
    (*lpcc).lpCustColors = (*lpChCol).lpCustColors;
    (*lpcc).Flags = (*lpChCol).Flags;
    (*lpcc).lCustData = (*lpChCol).lCustData;
    (*lpcc).lpfnHook = (*lpChCol).lpfnHook;
    if ((*lpcc).Flags & (CC_ENABLETEMPLATE as DWORD)) != 0 && !(*lpChCol).lpTemplateName.is_null() {
        if IS_INTRESOURCE!((*lpChCol).lpTemplateName) == false {
            let len: INT = MultiByteToWideChar(
                CP_ACP as UINT,
                0 as DWORD,
                (*lpChCol).lpTemplateName,
                -(1 as ::core::ffi::c_int),
                core::ptr::null_mut(),
                0 as ::core::ffi::c_int,
            ) as INT;
            template_name = heap_alloc(
                ((len as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T)) as _,
            ) as LPWSTR;
            MultiByteToWideChar(
                CP_ACP as UINT,
                0 as DWORD,
                (*lpChCol).lpTemplateName,
                -(1 as ::core::ffi::c_int),
                template_name,
                len as ::core::ffi::c_int,
            );
            (*lpcc).lpTemplateName = template_name as LPCWSTR;
        } else {
            (*lpcc).lpTemplateName = (*lpChCol).lpTemplateName as LPCWSTR;
        }
    }

    ret = ChooseColorW(lpcc);

    if ret != 0 {
        (*lpChCol).rgbResult = (*lpcc).rgbResult;
    }

    heap_free(template_name as *mut ::core::ffi::c_void);
    heap_free(lpcc as *mut ::core::ffi::c_void);
    return ret;
}
