use crate::comdlg32::cdlg32::COMDLG32_SetCommDlgExtendedError;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_0EA57802EFDC: [u16; 9] = [0x0025u16, 0x0064, 0x0025, 0x0063, 0x0025, 0x0030, 0x0033, 0x0064, 0x0000];
pub static RUSTCONV_WSTR_2859CDE1E97F: [u16; 13] = [
    0x0050u16, 0x0044, 0x0033, 0x0032, 0x005F, 0x0043, 0x004F, 0x004C, 0x004C, 0x0041,
    0x0054, 0x0045, 0x0000,
];
pub static RUSTCONV_WSTR_2E5A264A62BB: [u16; 15] = [
    0x0050u16, 0x0044, 0x0033, 0x0032, 0x005F, 0x004E, 0x004F, 0x0043, 0x004F, 0x004C,
    0x004C, 0x0041, 0x0054, 0x0045, 0x0000,
];
pub static RUSTCONV_WSTR_80657323397A: [u16; 15] = [
    0x0050u16, 0x0044, 0x0033, 0x0032, 0x005F, 0x004C, 0x0041, 0x004E, 0x0044, 0x0053,
    0x0043, 0x0041, 0x0050, 0x0045, 0x0000,
];
pub static RUSTCONV_WSTR_96A296D224F2: [u16; 1] = [0x0000u16];
pub static RUSTCONV_WSTR_A4BED7A491B3: [u16; 8] = [0x0025u16, 0x006C, 0x0064, 0x0020, 0x0064, 0x0070, 0x0069, 0x0000];
pub static RUSTCONV_WSTR_A9EDBA2FC474: [u16; 3] = [0x0025u16, 0x0064, 0x0000];
pub static RUSTCONV_WSTR_AA9BF137141D: [u16; 8] = [0x0050u16, 0x0052, 0x0049, 0x004E, 0x0054, 0x0033, 0x0032, 0x0000];
pub static RUSTCONV_WSTR_B096795350BB: [u16; 14] = [
    0x0050u16, 0x0044, 0x0033, 0x0032, 0x005F, 0x0050, 0x004F, 0x0052, 0x0054, 0x0052,
    0x0041, 0x0049, 0x0054, 0x0000,
];
pub static RUSTCONV_WSTR_C266E9EF9F76: [u16; 9] = [0x0025u16, 0x0064, 0x0025, 0x0063, 0x0025, 0x0030, 0x0032, 0x0064, 0x0000];
pub static RUSTCONV_WSTR_D3473CF08117: [u16; 14] = [
    0x0050u16, 0x0052, 0x0049, 0x004E, 0x0054, 0x0033, 0x0032, 0x005F, 0x0053, 0x0045,
    0x0054, 0x0055, 0x0050, 0x0000,
];
pub static RUSTCONV_WSTR_ED7520D05496: [u16; 18] = [
    0x0025u16, 0x006C, 0x0064, 0x0020, 0x0064, 0x0070, 0x0069, 0x0020, 0x0078, 0x0020,
    0x0025, 0x006C, 0x0064, 0x0020, 0x0064, 0x0070, 0x0069, 0x0000,
];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub const HELPMSGSTRINGA: [::core::ffi::c_char; 13] =
    unsafe { ::core::mem::transmute::<[u8; 13], [::core::ffi::c_char; 13]>(*b"commdlg_help\0") };

pub const HELPMSGSTRINGW: [::core::ffi::c_ushort; 13] = unsafe {
    ::core::mem::transmute::<[u8; 26], [::core::ffi::c_ushort; 13]>(
        *b"c\0o\0m\0m\0d\0l\0g\0_\0h\0e\0l\0p\0\0\0",
    )
};

static mut psd_flags: [pd_flags; 17] = [
    pd_flags {
        flag: PSD_MINMARGINS as DWORD,
        name: b"PSD_MINMARGINS\0" as *const u8 as LPCSTR,
    },
    pd_flags {
        flag: PSD_MARGINS as DWORD,
        name: b"PSD_MARGINS\0" as *const u8 as LPCSTR,
    },
    pd_flags {
        flag: PSD_INTHOUSANDTHSOFINCHES as DWORD,
        name: b"PSD_INTHOUSANDTHSOFINCHES\0" as *const u8 as LPCSTR,
    },
    pd_flags {
        flag: PSD_INHUNDREDTHSOFMILLIMETERS as DWORD,
        name: b"PSD_INHUNDREDTHSOFMILLIMETERS\0" as *const u8 as LPCSTR,
    },
    pd_flags {
        flag: PSD_DISABLEMARGINS as DWORD,
        name: b"PSD_DISABLEMARGINS\0" as *const u8 as LPCSTR,
    },
    pd_flags {
        flag: PSD_DISABLEPRINTER as DWORD,
        name: b"PSD_DISABLEPRINTER\0" as *const u8 as LPCSTR,
    },
    pd_flags {
        flag: PSD_NOWARNING as DWORD,
        name: b"PSD_NOWARNING\0" as *const u8 as LPCSTR,
    },
    pd_flags {
        flag: PSD_DISABLEORIENTATION as DWORD,
        name: b"PSD_DISABLEORIENTATION\0" as *const u8 as LPCSTR,
    },
    pd_flags {
        flag: PSD_RETURNDEFAULT as DWORD,
        name: b"PSD_RETURNDEFAULT\0" as *const u8 as LPCSTR,
    },
    pd_flags {
        flag: PSD_DISABLEPAPER as DWORD,
        name: b"PSD_DISABLEPAPER\0" as *const u8 as LPCSTR,
    },
    pd_flags {
        flag: PSD_SHOWHELP as DWORD,
        name: b"PSD_SHOWHELP\0" as *const u8 as LPCSTR,
    },
    pd_flags {
        flag: PSD_ENABLEPAGESETUPHOOK as DWORD,
        name: b"PSD_ENABLEPAGESETUPHOOK\0" as *const u8 as LPCSTR,
    },
    pd_flags {
        flag: PSD_ENABLEPAGESETUPTEMPLATE as DWORD,
        name: b"PSD_ENABLEPAGESETUPTEMPLATE\0" as *const u8 as LPCSTR,
    },
    pd_flags {
        flag: PSD_ENABLEPAGESETUPTEMPLATEHANDLE as DWORD,
        name: b"PSD_ENABLEPAGESETUPTEMPLATEHANDLE\0" as *const u8 as LPCSTR,
    },
    pd_flags {
        flag: PSD_ENABLEPAGEPAINTHOOK as DWORD,
        name: b"PSD_ENABLEPAGEPAINTHOOK\0" as *const u8 as LPCSTR,
    },
    pd_flags {
        flag: PSD_DISABLEPAGEPAINTING as DWORD,
        name: b"PSD_DISABLEPAGEPAINTING\0" as *const u8 as LPCSTR,
    },
    pd_flags {
        flag: -(1 as ::core::ffi::c_int) as DWORD,
        name: ::core::ptr::null::<CHAR>(),
    },
];

static mut pd_flags: [pd_flags; 23] = [
    pd_flags {
        flag: PD_SELECTION as DWORD,
        name: b"PD_SELECTION \0" as *const u8 as LPCSTR,
    },
    pd_flags {
        flag: PD_PAGENUMS as DWORD,
        name: b"PD_PAGENUMS \0" as *const u8 as LPCSTR,
    },
    pd_flags {
        flag: PD_NOSELECTION as DWORD,
        name: b"PD_NOSELECTION \0" as *const u8 as LPCSTR,
    },
    pd_flags {
        flag: PD_NOPAGENUMS as DWORD,
        name: b"PD_NOPAGENUMS \0" as *const u8 as LPCSTR,
    },
    pd_flags {
        flag: PD_COLLATE as DWORD,
        name: b"PD_COLLATE \0" as *const u8 as LPCSTR,
    },
    pd_flags {
        flag: PD_PRINTTOFILE as DWORD,
        name: b"PD_PRINTTOFILE \0" as *const u8 as LPCSTR,
    },
    pd_flags {
        flag: PD_PRINTSETUP as DWORD,
        name: b"PD_PRINTSETUP \0" as *const u8 as LPCSTR,
    },
    pd_flags {
        flag: PD_NOWARNING as DWORD,
        name: b"PD_NOWARNING \0" as *const u8 as LPCSTR,
    },
    pd_flags {
        flag: PD_RETURNDC as DWORD,
        name: b"PD_RETURNDC \0" as *const u8 as LPCSTR,
    },
    pd_flags {
        flag: PD_RETURNIC as DWORD,
        name: b"PD_RETURNIC \0" as *const u8 as LPCSTR,
    },
    pd_flags {
        flag: PD_RETURNDEFAULT as DWORD,
        name: b"PD_RETURNDEFAULT \0" as *const u8 as LPCSTR,
    },
    pd_flags {
        flag: PD_SHOWHELP as DWORD,
        name: b"PD_SHOWHELP \0" as *const u8 as LPCSTR,
    },
    pd_flags {
        flag: PD_ENABLEPRINTHOOK as DWORD,
        name: b"PD_ENABLEPRINTHOOK \0" as *const u8 as LPCSTR,
    },
    pd_flags {
        flag: PD_ENABLESETUPHOOK as DWORD,
        name: b"PD_ENABLESETUPHOOK \0" as *const u8 as LPCSTR,
    },
    pd_flags {
        flag: PD_ENABLEPRINTTEMPLATE as DWORD,
        name: b"PD_ENABLEPRINTTEMPLATE \0" as *const u8 as LPCSTR,
    },
    pd_flags {
        flag: PD_ENABLESETUPTEMPLATE as DWORD,
        name: b"PD_ENABLESETUPTEMPLATE \0" as *const u8 as LPCSTR,
    },
    pd_flags {
        flag: PD_ENABLEPRINTTEMPLATEHANDLE as DWORD,
        name: b"PD_ENABLEPRINTTEMPLATEHANDLE \0" as *const u8 as LPCSTR,
    },
    pd_flags {
        flag: PD_ENABLESETUPTEMPLATEHANDLE as DWORD,
        name: b"PD_ENABLESETUPTEMPLATEHANDLE \0" as *const u8 as LPCSTR,
    },
    pd_flags {
        flag: PD_USEDEVMODECOPIES as DWORD,
        name: b"PD_USEDEVMODECOPIES[ANDCOLLATE] \0" as *const u8 as LPCSTR,
    },
    pd_flags {
        flag: PD_DISABLEPRINTTOFILE as DWORD,
        name: b"PD_DISABLEPRINTTOFILE \0" as *const u8 as LPCSTR,
    },
    pd_flags {
        flag: PD_HIDEPRINTTOFILE as DWORD,
        name: b"PD_HIDEPRINTTOFILE \0" as *const u8 as LPCSTR,
    },
    pd_flags {
        flag: PD_NONETWORKBUTTON as DWORD,
        name: b"PD_NONETWORKBUTTON \0" as *const u8 as LPCSTR,
    },
    pd_flags {
        flag: -(1 as ::core::ffi::c_int) as DWORD,
        name: ::core::ptr::null::<CHAR>(),
    },
];

static mut lpfnStaticWndProc: WNDPROC = None;

static mut edit_wndproc: WNDPROC = None;

static mut wszFakeDocumentText: [WCHAR; 1024] = [0; 1024];

static mut printdlg_prop: [WCHAR; 20] = unsafe {
    ::core::mem::transmute::<[u8; 40], [WCHAR; 20]>(
        *b"_\0_\0W\0I\0N\0E\0_\0P\0R\0I\0N\0T\0D\0L\0G\0D\0A\0T\0A\0\0\0",
    )
};

static mut pagesetupdlg_prop: [WCHAR; 24] = unsafe {
    ::core::mem::transmute::<[u8; 48], [WCHAR; 24]>(
        *b"_\0_\0W\0I\0N\0E\0_\0P\0A\0G\0E\0S\0E\0T\0U\0P\0D\0L\0G\0D\0A\0T\0A\0\0\0",
    )
};

static mut cDriverName: [CHAR; 9] =
    unsafe { ::core::mem::transmute::<[u8; 9], [CHAR; 9]>(*b"winspool\0") };

static mut wDriverName: [WCHAR; 9] =
    unsafe { ::core::mem::transmute::<[u8; 18], [WCHAR; 9]>(*b"w\0i\0n\0s\0p\0o\0o\0l\0\0\0") };

// WINE_DEFAULT_DEBUG_CHANNEL(commdlg): debug-channel macro, handled by DPRINT1!/ERR!/WARN! in the crate.

pub const UPDOWN_ID: i32 = 0x270f;

pub const MAX_COPIES: i32 = 9999;

#[repr(C)]
pub struct PRINT_PTRA {
    pub lpDevMode: LPDEVMODEA,
    pub lpPrintDlg: LPPRINTDLGA,
    pub lpPrinterInfo: LPPRINTER_INFO_2A,
    pub lpDriverInfo: LPDRIVER_INFO_3A,
    pub HelpMessageID: u32,
    pub hCollateIcon: HICON,
    pub hNoCollateIcon: HICON,
    pub hPortraitIcon: HICON,
    pub hLandscapeIcon: HICON,
    pub hwndUpDown: HWND,
}
pub type PPRINT_PTRA = *mut PRINT_PTRA;

#[repr(C)]
pub struct PRINT_PTRW {
    pub lpDevMode: LPDEVMODEW,
    pub lpPrintDlg: LPPRINTDLGW,
    pub lpPrinterInfo: LPPRINTER_INFO_2W,
    pub lpDriverInfo: LPDRIVER_INFO_3W,
    pub HelpMessageID: u32,
    pub hCollateIcon: HICON,
    pub hNoCollateIcon: HICON,
    pub hPortraitIcon: HICON,
    pub hLandscapeIcon: HICON,
    pub hwndUpDown: HWND,
}
pub type PPRINT_PTRW = *mut PRINT_PTRW;

#[repr(C)]
pub struct pd_flags {
    pub flag: DWORD,
    pub name: LPCSTR,
}

#[repr(C)]
pub union pagesetup_data_u {
    pub dlga: LPPAGESETUPDLGA,
    pub dlgw: LPPAGESETUPDLGW,
}

#[repr(C)]
pub struct pagesetup_data {
    pub unicode: BOOL,
    pub u: pagesetup_data_u,
    pub hDlg: HWND,
    pub rtDrawRect: RECT,
}
pub type Ppagesetup_data = *mut pagesetup_data;

pub const devnames_driver_name: i32 = 0;
pub const devnames_device_name: i32 = 1;
pub const devnames_output_name: i32 = 2;
pub type devnames_name = i32;

pub const page_setup_hook: i32 = 0;
pub const page_paint_hook: i32 = 1;
pub type hook_type = i32;

#[repr(C)]
pub struct callback_data {
    pub callback: *mut IPrintDialogCallback,
    pub object: *mut IObjectWithSite,
}

unsafe extern "C" fn get_driver_infoW(hprn: HANDLE) -> *mut DRIVER_INFO_3W {
    let mut di3: *mut DRIVER_INFO_3W = core::ptr::null_mut::<DRIVER_INFO_3W>();
    let mut needed: DWORD = 0;
    let mut res: BOOL;

    res = GetPrinterDriverW(
        hprn,
        core::ptr::null_mut::<WCHAR>(),
        3,
        core::ptr::null_mut::<BYTE>(),
        0,
        core::ptr::addr_of_mut!(needed),
    ) as BOOL;
    if res == 0 && (GetLastError() == ERROR_INSUFFICIENT_BUFFER as DWORD) {
        di3 = malloc(needed as usize) as *mut DRIVER_INFO_3W;
        res = GetPrinterDriverW(
            hprn,
            core::ptr::null_mut::<WCHAR>(),
            3,
            di3 as LPBYTE,
            needed,
            core::ptr::addr_of_mut!(needed),
        ) as BOOL;
    }

    if res != 0 {
        return di3;
    }

    WINE_TRACE!("GetPrinterDriverW failed with %lu\n", GetLastError());

    free(di3 as *mut ::core::ffi::c_void);
    return core::ptr::null_mut::<DRIVER_INFO_3W>();
}

unsafe extern "C" fn get_driver_infoA(hprn: HANDLE) -> *mut DRIVER_INFO_3A {
    let mut di3: *mut DRIVER_INFO_3A = core::ptr::null_mut::<DRIVER_INFO_3A>();
    let mut needed: DWORD = 0;
    let mut res: BOOL;
    res = GetPrinterDriverA(
        hprn,
        core::ptr::null_mut::<CHAR>(),
        3,
        core::ptr::null_mut::<BYTE>(),
        0,
        core::ptr::addr_of_mut!(needed),
    );
    if res == 0 && GetLastError() == ERROR_INSUFFICIENT_BUFFER {
        di3 = malloc(needed as usize) as *mut DRIVER_INFO_3A;
        res = GetPrinterDriverA(
            hprn,
            core::ptr::null_mut::<CHAR>(),
            3,
            di3 as LPBYTE,
            needed,
            core::ptr::addr_of_mut!(needed),
        );
    }

    if res != 0 {
        return di3;
    }

    WINE_TRACE!("GetPrinterDriverA failed with %lu\n", GetLastError());

    free(di3 as *mut core::ffi::c_void);
    return core::ptr::null_mut::<DRIVER_INFO_3A>();
}

unsafe extern "C" fn get_printer_infoW(mut hprn: HANDLE) -> *mut PRINTER_INFO_2W {
    let mut pi2: *mut PRINTER_INFO_2W = core::ptr::null_mut::<PRINTER_INFO_2W>();
    let mut needed: DWORD = 0;
    let mut res: BOOL;

    res = GetPrinterW(
        hprn,
        2,
        core::ptr::null_mut::<BYTE>(),
        0,
        core::ptr::addr_of_mut!(needed),
    );
    if res == 0 && GetLastError() == (ERROR_INSUFFICIENT_BUFFER as DWORD) {
        pi2 = malloc(needed as usize) as *mut PRINTER_INFO_2W;
        res = GetPrinterW(
            hprn,
            2,
            pi2 as LPBYTE,
            needed,
            core::ptr::addr_of_mut!(needed),
        );
    }

    if res != 0 {
        return pi2;
    }
    WINE_TRACE!("GetPrinterW failed with %lu\n", GetLastError());
    free(pi2 as *mut core::ffi::c_void);
    return core::ptr::null_mut::<PRINTER_INFO_2W>();
}

unsafe extern "C" fn get_printer_infoA(hprn: HANDLE) -> *mut PRINTER_INFO_2A {
    let mut pi2: *mut PRINTER_INFO_2A = core::ptr::null_mut::<PRINTER_INFO_2A>();
    let mut needed: DWORD = 0;
    let mut res: BOOL;

    res = GetPrinterA(hprn, 2, core::ptr::null_mut::<BYTE>(), 0, &raw mut needed) as BOOL;
    if res == 0 && GetLastError() == ERROR_INSUFFICIENT_BUFFER {
        pi2 = malloc(needed as usize) as *mut PRINTER_INFO_2A;
        res = GetPrinterA(hprn, 2, pi2 as LPBYTE, needed, &raw mut needed) as BOOL;
    }

    if res != 0 {
        return pi2;
    }

    WINE_TRACE!("GetPrinterA failed with %lu\n", GetLastError());

    free(pi2 as *mut ::core::ffi::c_void);
    return core::ptr::null_mut::<PRINTER_INFO_2A>();
}

unsafe extern "C" fn update_devmode_handleW(mut hdm: HGLOBAL, mut dm: *mut DEVMODEW) -> HGLOBAL {
    let mut size: SIZE_T = GlobalSize(hdm);
    let mut ptr: LPVOID = core::ptr::null_mut();

    /* Increase / alloc the global memory block, when needed */
    if ((*dm).dmSize as ::core::ffi::c_int + (*dm).dmDriverExtra as ::core::ffi::c_int) as SIZE_T
        > size
    {
        if !hdm.is_null() {
            hdm = GlobalReAlloc(
                hdm,
                ((*dm).dmSize as ::core::ffi::c_int + (*dm).dmDriverExtra as ::core::ffi::c_int)
                    as SIZE_T,
                GMEM_MOVEABLE as UINT,
            );
        } else {
            hdm = GlobalAlloc(
                GMEM_MOVEABLE as UINT,
                ((*dm).dmSize as ::core::ffi::c_int + (*dm).dmDriverExtra as ::core::ffi::c_int)
                    as SIZE_T,
            );
        }
    }

    if !hdm.is_null() {
        ptr = GlobalLock(hdm);
        if !ptr.is_null() {
            memcpy(
                ptr as *mut ::core::ffi::c_void,
                dm as *const ::core::ffi::c_void,
                ((*dm).dmSize as ::core::ffi::c_int + (*dm).dmDriverExtra as ::core::ffi::c_int)
                    as size_t,
            );
            GlobalUnlock(hdm);
        } else {
            GlobalFree(hdm);
            hdm = core::ptr::null_mut();
        }
    }
    return hdm;
}

unsafe extern "C" fn update_devmode_handleA(mut hdm: HGLOBAL, mut dm: *mut DEVMODEA) -> HGLOBAL {
    let mut size: SIZE_T = GlobalSize(hdm);
    let mut ptr: LPVOID = core::ptr::null_mut::<core::ffi::c_void>();

    /* Increase / alloc the global memory block, when needed */
    if ((*dm).dmSize as core::ffi::c_int + (*dm).dmDriverExtra as core::ffi::c_int) as SIZE_T > size {
        if !hdm.is_null() {
            hdm = GlobalReAlloc(
                hdm,
                ((*dm).dmSize as core::ffi::c_int + (*dm).dmDriverExtra as core::ffi::c_int) as SIZE_T,
                GMEM_MOVEABLE as UINT,
            );
        } else {
            hdm = GlobalAlloc(
                GMEM_MOVEABLE as UINT,
                ((*dm).dmSize as core::ffi::c_int + (*dm).dmDriverExtra as core::ffi::c_int) as SIZE_T,
            );
        }
    }

    if !hdm.is_null() {
        ptr = GlobalLock(hdm);
        if !ptr.is_null() {
            memcpy(
                ptr as *mut core::ffi::c_void,
                dm as *const core::ffi::c_void,
                ((*dm).dmSize as core::ffi::c_int + (*dm).dmDriverExtra as core::ffi::c_int) as size_t,
            );
            GlobalUnlock(hdm);
        } else {
            GlobalFree(hdm);
            hdm = core::ptr::null_mut() as HGLOBAL;
        }
    }
    return hdm;
}

unsafe extern "C" fn convert_to_devmodeA(dmW: *const DEVMODEW) -> *mut DEVMODEA {
    let mut dmA: *mut DEVMODEA = ::core::ptr::null_mut::<DEVMODEA>();
    let mut size: DWORD;
    if dmW.is_null() {
        return ::core::ptr::null_mut::<DEVMODEA>();
    }
    size = ((*dmW).dmSize as DWORD)
        .wrapping_sub(CCHDEVICENAME as DWORD)
        .wrapping_sub(
            if (*dmW).dmSize as DWORD > core::mem::offset_of!(DEVMODEW, dmFormName) as DWORD {
                CCHFORMNAME as DWORD
            } else {
                0 as DWORD
            },
        );

    dmA = malloc(size.wrapping_add((*dmW).dmDriverExtra as DWORD) as usize) as *mut DEVMODEA;
    if dmA.is_null() {
        return ::core::ptr::null_mut::<DEVMODEA>();
    }

    WideCharToMultiByte(
        CP_ACP as UINT,
        0 as DWORD,
        &raw const (*dmW).dmDeviceName as LPCWSTR,
        -(1 as ::core::ffi::c_int),
        &raw mut (*dmA).dmDeviceName as *mut BYTE as LPSTR,
        CCHDEVICENAME as ::core::ffi::c_int,
        ::core::ptr::null::<CHAR>(),
        ::core::ptr::null_mut::<BOOL>(),
    );

    if core::mem::offset_of!(DEVMODEW, dmFormName) as DWORD >= (*dmW).dmSize as DWORD {
        memcpy(
            &raw mut (*dmA).dmSpecVersion as *mut ::core::ffi::c_void,
            &raw const (*dmW).dmSpecVersion as *const ::core::ffi::c_void,
            ((*dmW).dmSize as DWORD)
                .wrapping_sub(core::mem::offset_of!(DEVMODEW, dmSpecVersion) as DWORD)
                as usize,
        );
    } else {
        memcpy(
            &raw mut (*dmA).dmSpecVersion as *mut ::core::ffi::c_void,
            &raw const (*dmW).dmSpecVersion as *const ::core::ffi::c_void,
            (core::mem::offset_of!(DEVMODEW, dmFormName) as DWORD)
                .wrapping_sub(core::mem::offset_of!(DEVMODEW, dmSpecVersion) as DWORD)
                as usize,
        );
        WideCharToMultiByte(
            CP_ACP as UINT,
            0 as DWORD,
            &raw const (*dmW).dmFormName as LPCWSTR,
            -(1 as ::core::ffi::c_int),
            &raw mut (*dmA).dmFormName as *mut BYTE as LPSTR,
            CCHFORMNAME as ::core::ffi::c_int,
            ::core::ptr::null::<CHAR>(),
            ::core::ptr::null_mut::<BOOL>(),
        );

        memcpy(
            &raw mut (*dmA).dmLogPixels as *mut ::core::ffi::c_void,
            &raw const (*dmW).dmLogPixels as *const ::core::ffi::c_void,
            ((*dmW).dmSize as DWORD)
                .wrapping_sub(core::mem::offset_of!(DEVMODEW, dmLogPixels) as DWORD)
                as usize,
        );
    }

    (*dmA).dmSize = size as WORD;
    memcpy(
        (dmA as *mut ::core::ffi::c_char).offset((*dmA).dmSize as isize) as *mut ::core::ffi::c_void,
        (dmW as *const ::core::ffi::c_char).offset((*dmW).dmSize as isize) as *const ::core::ffi::c_void,
        (*dmW).dmDriverExtra as usize,
    );
    return dmA;
}

unsafe extern "C" fn PRINTDLG_OpenDefaultPrinter(hprn: *mut HANDLE) -> BOOL {
    let mut buf: [WCHAR; 260] = [0; 260];
    let mut dwBufLen: DWORD = ARRAY_SIZE!(buf);
    let mut res: BOOL;
    if GetDefaultPrinterW(core::ptr::addr_of_mut!(buf) as LPWSTR, core::ptr::addr_of_mut!(dwBufLen)) == 0 {
        return (FALSE) as BOOL;
    }
    res = OpenPrinterW(core::ptr::addr_of_mut!(buf) as LPWSTR, hprn as LPHANDLE, core::ptr::null_mut());
    if res == 0 {
        WARN!("Could not open printer %s\n", debugstr_w(core::ptr::addr_of_mut!(buf) as *mut WCHAR));
    }
    return res;
}

unsafe extern "C" fn PRINTDLG_SetUpPrinterListComboA(
    mut hDlg: HWND,
    mut id: UINT,
    mut name: LPCSTR,
) -> INT {
    let mut needed: DWORD = 0;
    let mut num: DWORD = 0;
    let mut i: INT = 0;
    let mut pi: LPPRINTER_INFO_2A = ::core::ptr::null_mut::<_PRINTER_INFO_2A>();
    EnumPrintersA(
        PRINTER_ENUM_LOCAL,
        ::core::ptr::null_mut::<CHAR>(),
        2,
        ::core::ptr::null_mut::<BYTE>(),
        0,
        core::ptr::addr_of_mut!(needed),
        core::ptr::addr_of_mut!(num),
    );
    pi = malloc(needed as usize) as LPPRINTER_INFO_2A;
    EnumPrintersA(
        PRINTER_ENUM_LOCAL,
        ::core::ptr::null_mut::<CHAR>(),
        2,
        pi as LPBYTE,
        needed,
        core::ptr::addr_of_mut!(needed),
        core::ptr::addr_of_mut!(num),
    );

    SendDlgItemMessageA(
        hDlg,
        id as ::core::ffi::c_int,
        CB_RESETCONTENT as UINT,
        0 as WPARAM,
        0 as LPARAM,
    );
    i = 0 as ::core::ffi::c_int as INT;
    while (i as DWORD) < num {
        SendDlgItemMessageA(
            hDlg,
            id as ::core::ffi::c_int,
            CB_ADDSTRING as UINT,
            0 as WPARAM,
            (*pi.offset(i as isize)).pPrinterName as LPARAM,
        );
        i += 1;
    }
    free(pi as *mut ::core::ffi::c_void);
    if name.is_null() || {
        i = SendDlgItemMessageA(
            hDlg,
            id as ::core::ffi::c_int,
            CB_FINDSTRINGEXACT as UINT,
            (-(1 as ::core::ffi::c_int)) as WPARAM,
            name as LPARAM,
        ) as INT;
        i == CB_ERR as INT
    } {
        let mut buf: [::core::ffi::c_char; 260] =
            [0; 260];
        let mut dwBufLen: DWORD = ARRAY_SIZE!(buf) as DWORD;
        if !name.is_null() {
            WARN!(
                "Can't find %s in printer list so trying to find default\n",
                debugstr_a(name as *const ::core::ffi::c_char)
            );
        }
        if GetDefaultPrinterA(
            buf.as_mut_ptr() as LPSTR,
            core::ptr::addr_of_mut!(dwBufLen),
        ) == 0
        {
            return num as INT;
        }
        i = SendDlgItemMessageA(
            hDlg,
            id as ::core::ffi::c_int,
            CB_FINDSTRINGEXACT as UINT,
            (-(1 as ::core::ffi::c_int)) as WPARAM,
            buf.as_mut_ptr() as LPARAM,
        ) as INT;
        if i == CB_ERR as INT {
            FIXME!("Can't find default printer in printer list\n");
        }
    }
    SendDlgItemMessageA(
        hDlg,
        id as ::core::ffi::c_int,
        CB_SETCURSEL as UINT,
        i as WPARAM,
        0 as LPARAM,
    );
    return num as INT;
}

unsafe extern "C" fn PRINTDLG_SetUpPrinterListComboW(hDlg: HWND, id: UINT, name: LPCWSTR) -> INT {
    let mut needed: DWORD = 0;
    let mut num: DWORD = 0;
    let mut i: INT = 0;
    let mut pi: LPPRINTER_INFO_2W = core::ptr::null_mut();
    EnumPrintersW(
        PRINTER_ENUM_LOCAL as DWORD,
        core::ptr::null_mut::<WCHAR>(),
        2 as DWORD,
        core::ptr::null_mut::<BYTE>(),
        0 as DWORD,
        core::ptr::addr_of_mut!(needed),
        core::ptr::addr_of_mut!(num),
    );
    pi = malloc(needed as size_t) as LPPRINTER_INFO_2W;
    EnumPrintersW(
        PRINTER_ENUM_LOCAL as DWORD,
        core::ptr::null_mut::<WCHAR>(),
        2 as DWORD,
        pi as LPBYTE,
        needed,
        core::ptr::addr_of_mut!(needed),
        core::ptr::addr_of_mut!(num),
    );

    i = 0 as INT;
    while (i as DWORD) < num {
        SendDlgItemMessageW(
            hDlg,
            id as ::core::ffi::c_int,
            CB_ADDSTRING as UINT,
            0 as WPARAM,
            (*pi.offset(i as isize)).pPrinterName as LPARAM,
        );
        i += 1;
    }
    free(pi as *mut ::core::ffi::c_void);
    if name.is_null() || {
        i = SendDlgItemMessageW(
            hDlg,
            id as ::core::ffi::c_int,
            CB_FINDSTRINGEXACT as UINT,
            -(1 as ::core::ffi::c_int) as WPARAM,
            name as LPARAM,
        ) as INT;
        i == CB_ERR as INT
    } {
        let mut buf: [WCHAR; 260] = [0; 260];
        let mut dwBufLen: DWORD = ARRAY_SIZE!(buf) as DWORD;
        if !name.is_null() {
            WARN!(
                "Can't find %s in printer list so trying to find default\n",
                debugstr_w(name)
            );
        }
        if GetDefaultPrinterW(
            core::ptr::addr_of_mut!(buf) as LPWSTR,
            core::ptr::addr_of_mut!(dwBufLen),
        ) == 0
        {
            return num as INT;
        }
        i = SendDlgItemMessageW(
            hDlg,
            id as ::core::ffi::c_int,
            CB_FINDSTRINGEXACT as UINT,
            -(1 as ::core::ffi::c_int) as WPARAM,
            core::ptr::addr_of_mut!(buf) as *mut WCHAR as LPARAM,
        ) as INT;
        if i == CB_ERR as INT {
            TRACE!("Can't find default printer in printer list\n");
        }
    }
    SendDlgItemMessageW(
        hDlg,
        id as ::core::ffi::c_int,
        CB_SETCURSEL as UINT,
        i as WPARAM,
        0 as LPARAM,
    );
    return num as INT;
}

unsafe extern "C" fn PRINTDLG_CreateDevNames(
    hmem: *mut HGLOBAL,
    mut DeviceDriverName: *const c_char,
    DeviceName: *const c_char,
    OutputPort: *const c_char,
) -> BOOL {
    let mut size: c_long;
    let mut pDevNamesSpace: *mut c_char = core::ptr::null_mut();
    let mut pTempPtr: *mut c_char = core::ptr::null_mut();
    let mut lpDevNames: LPDEVNAMES = core::ptr::null_mut();
    let mut buf: [c_char; 260] = [0; 260];
    let mut dwBufLen: DWORD = ARRAY_SIZE!(buf) as DWORD;
    let p: *const c_char;

    p = strrchr(DeviceDriverName, '\\' as i32);
    if !p.is_null() {
        DeviceDriverName = p.offset(1 as isize);
    }
    if false {
        // non-__REACTOS__ branch (compiled out; kept for token fidelity)
        size = (strlen(DeviceDriverName) as usize)
            .wrapping_add(1 as usize) as c_long;
        let _ = size;
    }
    size = (strlen(&raw const cDriverName as *const c_char) as usize)
        .wrapping_add(1 as usize)
        .wrapping_add(strlen(DeviceName) as usize)
        .wrapping_add(1 as usize)
        .wrapping_add(strlen(OutputPort) as usize)
        .wrapping_add(1 as usize)
        .wrapping_add(core::mem::size_of::<DEVNAMES>())
        as c_long;

    if !(*hmem).is_null() {
        *hmem = GlobalReAlloc(*hmem, size as SIZE_T, GMEM_MOVEABLE as UINT);
    } else {
        *hmem = GlobalAlloc(GMEM_MOVEABLE as UINT, size as SIZE_T);
    }
    if (*hmem as usize) == 0 {
        return (FALSE) as BOOL;
    }

    pDevNamesSpace = GlobalLock(*hmem) as *mut c_char;
    lpDevNames = pDevNamesSpace as LPDEVNAMES;

    pTempPtr = pDevNamesSpace.offset(core::mem::size_of::<DEVNAMES>() as isize);
    if false {
        // non-__REACTOS__ branch (compiled out; kept for token fidelity)
        strcpy(pTempPtr, DeviceDriverName);
    }
    strcpy(pTempPtr, &raw const cDriverName as *const c_char);
    (*lpDevNames).wDriverOffset = pTempPtr.offset_from(pDevNamesSpace) as WORD;

    pTempPtr = pTempPtr.offset(
        (strlen(DeviceDriverName) as usize)
            .wrapping_add(1 as usize) as isize,
    );
    strcpy(pTempPtr, DeviceName);
    (*lpDevNames).wDeviceOffset = pTempPtr.offset_from(pDevNamesSpace) as WORD;

    pTempPtr = pTempPtr.offset(
        (strlen(DeviceName) as usize)
            .wrapping_add(1 as usize) as isize,
    );
    strcpy(pTempPtr, OutputPort);
    (*lpDevNames).wOutputOffset = pTempPtr.offset_from(pDevNamesSpace) as WORD;

    GetDefaultPrinterA(&raw mut buf as LPSTR, &raw mut dwBufLen);
    (*lpDevNames).wDefault = (if strcmp(&raw mut buf as *mut c_char, DeviceName)
        == 0
    {
        1
    } else {
        0
    }) as WORD;
    GlobalUnlock(*hmem);
    return (TRUE) as BOOL;
}

unsafe extern "C" fn PRINTDLG_CreateDevNamesW(
    hmem: *mut HGLOBAL,
    mut DeviceDriverName: LPCWSTR,
    mut DeviceName: LPCWSTR,
    mut OutputPort: LPCWSTR,
) -> BOOL {
    let REACTOS: bool = true;
    let mut size: core::ffi::c_long;
    let mut pDevNamesSpace: LPWSTR = core::ptr::null_mut();
    let mut pTempPtr: LPWSTR = core::ptr::null_mut();
    let mut lpDevNames: LPDEVNAMES = core::ptr::null_mut();
    let mut bufW: [WCHAR; 260] = [0; 260];
    let mut dwBufLen: DWORD = ARRAY_SIZE!(bufW) as DWORD;
    let mut p: *const WCHAR = core::ptr::null();

    p = wcsrchr(DeviceDriverName, '\\' as WCHAR);
    if !p.is_null() {
        DeviceDriverName = p.offset(1 as isize) as LPCWSTR;
    }
    let size_name_part: core::ffi::c_long = if REACTOS {
        (core::mem::size_of::<WCHAR>() as core::ffi::c_long)
            * (lstrlenW(core::ptr::addr_of!(wDriverName) as LPCWSTR) as core::ffi::c_long)
            + 2 as core::ffi::c_long
    } else {
        (core::mem::size_of::<WCHAR>() as core::ffi::c_long)
            * (lstrlenW(DeviceDriverName) as core::ffi::c_long)
            + 2 as core::ffi::c_long
    };
    size = size_name_part
        + (core::mem::size_of::<WCHAR>() as core::ffi::c_long)
            * (lstrlenW(DeviceName) as core::ffi::c_long)
        + 2 as core::ffi::c_long
        + (core::mem::size_of::<WCHAR>() as core::ffi::c_long)
            * (lstrlenW(OutputPort) as core::ffi::c_long)
        + 2 as core::ffi::c_long
        + core::mem::size_of::<DEVNAMES>() as core::ffi::c_long;

    if !(*hmem).is_null() {
        *hmem = GlobalReAlloc(*hmem, size as SIZE_T, GMEM_MOVEABLE as UINT);
    } else {
        *hmem = GlobalAlloc(GMEM_MOVEABLE as UINT, size as SIZE_T);
    }
    if *hmem == 0 as HGLOBAL {
        return FALSE as BOOL;
    }

    pDevNamesSpace = GlobalLock(*hmem) as LPWSTR;
    lpDevNames = pDevNamesSpace as LPDEVNAMES;

    pTempPtr = (pDevNamesSpace as LPDEVNAMES).offset(1 as isize) as LPWSTR;
    if REACTOS {
        lstrcpyW(pTempPtr, core::ptr::addr_of!(wDriverName) as LPCWSTR);
    } else {
        lstrcpyW(pTempPtr, DeviceDriverName);
    }
    (*lpDevNames).wDriverOffset = pTempPtr.offset_from(pDevNamesSpace) as WORD;

    pTempPtr = pTempPtr.offset(
        (lstrlenW(DeviceDriverName) as isize) + 1 as isize,
    );
    lstrcpyW(pTempPtr, DeviceName);
    (*lpDevNames).wDeviceOffset = pTempPtr.offset_from(pDevNamesSpace) as WORD;

    pTempPtr = pTempPtr.offset(
        (lstrlenW(DeviceName) as isize) + 1 as isize,
    );
    lstrcpyW(pTempPtr, OutputPort);
    (*lpDevNames).wOutputOffset = pTempPtr.offset_from(pDevNamesSpace) as WORD;

    GetDefaultPrinterW(
        core::ptr::addr_of_mut!(bufW) as LPWSTR,
        core::ptr::addr_of_mut!(dwBufLen),
    );
    (*lpDevNames).wDefault = (if lstrcmpW(
        core::ptr::addr_of_mut!(bufW) as *mut WCHAR as LPCWSTR,
        DeviceName,
    ) == 0
    {
        1
    } else {
        0
    }) as WORD;
    GlobalUnlock(*hmem);
    return TRUE as BOOL;
}

unsafe extern "C" fn PRINTDLG_UpdatePrintDlgA(
    mut hDlg: HWND,
    mut PrintStructures: *mut PRINT_PTRA,
) -> BOOL {
    let mut lppd: LPPRINTDLGA = (*PrintStructures).lpPrintDlg;
    let mut lpdm: PDEVMODEA = (*PrintStructures).lpDevMode as PDEVMODEA;
    let mut pi: LPPRINTER_INFO_2A = (*PrintStructures).lpPrinterInfo;

    if lpdm.is_null() {
        WINE_FIXME!("No lpdm ptr?\n");
        return FALSE as BOOL;
    }

    if (*lppd).Flags & (PD_PRINTSETUP as DWORD) == 0 {
        if IsDlgButtonChecked(hDlg, (rad3 as i32)) == (BST_CHECKED as UINT) {
            let mut nToPage: WORD = 0;
            let mut nFromPage: WORD = 0;
            let mut translated: BOOL = 0;
            nFromPage = GetDlgItemInt(
                hDlg,
                (edt1 as i32),
                ::core::ptr::null_mut::<BOOL>(),
                (FALSE as BOOL),
            ) as WORD;
            nToPage = GetDlgItemInt(
                hDlg,
                (edt2 as i32),
                &raw mut translated,
                (FALSE as BOOL),
            ) as WORD;

            /* if no ToPage value is entered, use the FromPage value */
            if translated == 0 {
                nToPage = nFromPage;
            }

            if (nFromPage as ::core::ffi::c_int) < (*lppd).nMinPage as ::core::ffi::c_int
                || nFromPage as ::core::ffi::c_int > (*lppd).nMaxPage as ::core::ffi::c_int
                || (nToPage as ::core::ffi::c_int) < (*lppd).nMinPage as ::core::ffi::c_int
                || nToPage as ::core::ffi::c_int > (*lppd).nMaxPage as ::core::ffi::c_int
            {
                let mut resourcestr: [WCHAR; 256] =
                    [0; 256];
                let mut resultstr: [WCHAR; 256] =
                    [0; 256];
                LoadStringW(
                    COMDLG32_hInstance,
                    PD32_INVALID_PAGE_RANGE as UINT,
                    &raw mut resourcestr as LPWSTR,
                    (255 as ::core::ffi::c_int),
                );
                wsprintfW(
                    &raw mut resultstr as LPWSTR,
                    &raw mut resourcestr as *mut WCHAR as LPCWSTR,
                    (*lppd).nMinPage as ::core::ffi::c_int,
                    (*lppd).nMaxPage as ::core::ffi::c_int,
                );
                LoadStringW(
                    COMDLG32_hInstance,
                    PD32_PRINT_TITLE as UINT,
                    &raw mut resourcestr as LPWSTR,
                    (255 as ::core::ffi::c_int),
                );
                MessageBoxW(
                    hDlg,
                    &raw mut resultstr as *mut WCHAR as LPCWSTR,
                    &raw mut resourcestr as *mut WCHAR as LPCWSTR,
                    ((MB_OK as UINT) | (MB_ICONWARNING as UINT)),
                );
                return FALSE as BOOL;
            }
            (*lppd).nFromPage = nFromPage;
            (*lppd).nToPage = nToPage;
            (*lppd).Flags |= PD_PAGENUMS as DWORD;
        } else {
            (*lppd).Flags &= !(PD_PAGENUMS as DWORD);
        }

        if IsDlgButtonChecked(hDlg, (rad2 as i32)) == (BST_CHECKED as UINT) {
            (*lppd).Flags |= PD_SELECTION as DWORD;
        } else {
            (*lppd).Flags &= !(PD_SELECTION as DWORD);
        }

        if IsDlgButtonChecked(hDlg, (chx1 as i32)) == (BST_CHECKED as UINT) {
            static mut file: [::core::ffi::c_char; 6] =
                unsafe { ::core::mem::transmute::<[u8; 6], [::core::ffi::c_char; 6]>(*b"FILE:\0") };
            (*lppd).Flags |= PD_PRINTTOFILE as DWORD;
            (*pi).pPortName = &raw mut file as *mut ::core::ffi::c_char as LPSTR;
        }

        if IsDlgButtonChecked(hDlg, (chx2 as i32)) == (BST_CHECKED as UINT) {
            /* Collate */
            WINE_FIXME!("Collate lppd not yet implemented as output\n");
        }

        /* set PD_Collate and nCopies */
        if (*lppd).Flags & (PD_USEDEVMODECOPIESANDCOLLATE as DWORD) != 0 {
            /*  The application doesn't support multiple copies or collate...
             */
            (*lppd).Flags &= !(PD_COLLATE as DWORD);
            (*lppd).nCopies = 1 as WORD;
            /* if the printer driver supports it... store info there
             * otherwise no collate & multiple copies !
             */
            if (*lpdm).dmFields & (DM_COLLATE as DWORD) != 0 {
                (*lpdm).dmCollate = ((IsDlgButtonChecked(hDlg, (chx2 as i32))
                    == (BST_CHECKED as UINT))
                    as ::core::ffi::c_int) as ::core::ffi::c_short;
            }
            if (*lpdm).dmFields & (DM_COPIES as DWORD) != 0 {
                (*lpdm).__bindgen_anon_1.__bindgen_anon_1.dmCopies = GetDlgItemInt(
                    hDlg,
                    (edt3 as i32),
                    ::core::ptr::null_mut::<BOOL>(),
                    (FALSE as BOOL),
                ) as ::core::ffi::c_short;
            }
        } else {
            /* Application is responsible for multiple copies */
            if IsDlgButtonChecked(hDlg, (chx2 as i32)) == (BST_CHECKED as UINT) {
                (*lppd).Flags |= PD_COLLATE as DWORD;
            } else {
                (*lppd).Flags &= !(PD_COLLATE as DWORD);
            }
            (*lppd).nCopies = GetDlgItemInt(
                hDlg,
                (edt3 as i32),
                ::core::ptr::null_mut::<BOOL>(),
                (FALSE as BOOL),
            ) as WORD;
            /* multiple copies already included in the document. Driver must print only one copy */
            (*lpdm).__bindgen_anon_1.__bindgen_anon_1.dmCopies =
                1 as ::core::ffi::c_short;
        }

        /* Print quality, PrintDlg16 */
        if GetDlgItem(hDlg, (cmb1 as i32)) != core::ptr::null_mut() {
            let mut hQuality: HWND = GetDlgItem(hDlg, (cmb1 as i32));
            let mut Sel: ::core::ffi::c_int = SendMessageA(
                hQuality,
                CB_GETCURSEL as UINT,
                (0 as WPARAM),
                (0 as LPARAM),
            ) as ::core::ffi::c_int;

            if Sel != (CB_ERR as ::core::ffi::c_int) {
                let mut dpi: LONG = SendMessageA(
                    hQuality,
                    CB_GETITEMDATA as UINT,
                    Sel as WPARAM,
                    (0 as LPARAM),
                ) as LONG;
                (*lpdm).dmFields |=
                    ((DM_PRINTQUALITY as DWORD) | (DM_YRESOLUTION as DWORD)) as DWORD;
                (*lpdm).__bindgen_anon_1.__bindgen_anon_1.dmPrintQuality = LOWORD!(dpi as DWORD) as ::core::ffi::c_short;
                (*lpdm).dmYResolution = HIWORD!(dpi as DWORD) as ::core::ffi::c_short;
            }
        }
    }
    return TRUE as BOOL;
}

unsafe extern "C" fn PRINTDLG_UpdatePrintDlgW(
    mut hDlg: HWND,
    mut PrintStructures: *mut PRINT_PTRW,
) -> BOOL {
    let mut lppd: LPPRINTDLGW = (*PrintStructures).lpPrintDlg;
    let mut lpdm: PDEVMODEW = (*PrintStructures).lpDevMode as PDEVMODEW;
    let mut pi: LPPRINTER_INFO_2W = (*PrintStructures).lpPrinterInfo;
    if lpdm.is_null() {
        WINE_FIXME!("No lpdm ptr?\n");
        return (FALSE) as BOOL;
    }
    // C: !(lppd->Flags & PD_PRINTSETUP) is LOGICAL not, so compare to zero (not bitwise !)
    if ((*lppd).Flags & (PD_PRINTSETUP as DWORD)) == 0 {
        if IsDlgButtonChecked(hDlg, (rad3 as i32)) == (BST_CHECKED as UINT) {
            let mut nToPage: WORD = 0;
            let mut nFromPage: WORD = 0;
            let mut translated: BOOL = 0;
            nFromPage = GetDlgItemInt(
                hDlg,
                (edt1 as i32),
                ::core::ptr::null_mut::<BOOL>(),
                (FALSE) as BOOL,
            ) as WORD;
            nToPage = GetDlgItemInt(
                hDlg,
                (edt2 as i32),
                &raw mut translated,
                (FALSE) as BOOL,
            ) as WORD;
            if translated == 0 {
                nToPage = nFromPage;
            }
            if (nFromPage as ::core::ffi::c_int) < (*lppd).nMinPage as ::core::ffi::c_int
                || nFromPage as ::core::ffi::c_int > (*lppd).nMaxPage as ::core::ffi::c_int
                || (nToPage as ::core::ffi::c_int) < (*lppd).nMinPage as ::core::ffi::c_int
                || nToPage as ::core::ffi::c_int > (*lppd).nMaxPage as ::core::ffi::c_int
            {
                let mut resourcestr: [WCHAR; 256 as usize] =
                    [0; 256 as usize];
                let mut resultstr: [WCHAR; 256 as usize] =
                    [0; 256 as usize];
                let mut args: [DWORD_PTR; 2 as usize] =
                    [0; 2 as usize];
                LoadStringW(
                    COMDLG32_hInstance,
                    PD32_INVALID_PAGE_RANGE as UINT,
                    &raw mut resourcestr as LPWSTR,
                    255 as ::core::ffi::c_int,
                );
                args[0 as usize] = (*lppd).nMinPage as DWORD_PTR;
                args[1 as usize] = (*lppd).nMaxPage as DWORD_PTR;
                FormatMessageW(
                    (FORMAT_MESSAGE_FROM_STRING | FORMAT_MESSAGE_ARGUMENT_ARRAY) as DWORD,
                    &raw mut resourcestr as *mut WCHAR as LPCVOID,
                    0 as DWORD,
                    0 as DWORD,
                    &raw mut resultstr as LPWSTR,
                    ARRAY_SIZE!(resultstr) as DWORD,
                    &raw mut args as *mut DWORD_PTR as *mut va_list,
                );
                LoadStringW(
                    COMDLG32_hInstance,
                    PD32_PRINT_TITLE as UINT,
                    &raw mut resourcestr as LPWSTR,
                    255 as ::core::ffi::c_int,
                );
                MessageBoxW(
                    hDlg,
                    &raw mut resultstr as *mut WCHAR as LPCWSTR,
                    &raw mut resourcestr as *mut WCHAR as LPCWSTR,
                    (MB_OK | MB_ICONWARNING) as UINT,
                );
                return (FALSE) as BOOL;
            }
            (*lppd).nFromPage = nFromPage;
            (*lppd).nToPage = nToPage;
            (*lppd).Flags |= PD_PAGENUMS as DWORD;
        } else {
            (*lppd).Flags &= !(PD_PAGENUMS as DWORD);
        }
        if IsDlgButtonChecked(hDlg, (rad2 as i32)) == (BST_CHECKED as UINT) {
            (*lppd).Flags |= PD_SELECTION as DWORD;
        } else {
            (*lppd).Flags &= !(PD_SELECTION as DWORD);
        }
        if IsDlgButtonChecked(hDlg, (chx1 as i32)) == (BST_CHECKED as UINT) {
            static mut file: [WCHAR; 6] = [0x0046u16, 0x0049, 0x004C, 0x0045, 0x003A, 0x0000];
            (*lppd).Flags |= PD_PRINTTOFILE as DWORD;
            (*pi).pPortName = &raw mut file as *mut WCHAR as LPWSTR;
        }
        if IsDlgButtonChecked(hDlg, (chx2 as i32)) == (BST_CHECKED as UINT) {
            WINE_FIXME!("Collate lppd not yet implemented as output\n");
        }
        if (*lppd).Flags & (PD_USEDEVMODECOPIESANDCOLLATE as DWORD) != 0 {
            (*lppd).Flags &= !(PD_COLLATE as DWORD);
            (*lppd).nCopies = 1 as WORD;
            if (*lpdm).dmFields & (DM_COLLATE as DWORD) != 0 {
                (*lpdm).dmCollate = (IsDlgButtonChecked(hDlg, (chx2 as i32))
                    == (BST_CHECKED as UINT))
                    as ::core::ffi::c_int
                    as ::core::ffi::c_short;
            }
            if (*lpdm).dmFields & (DM_COPIES as DWORD) != 0 {
                (*lpdm).__bindgen_anon_1.__bindgen_anon_1.dmCopies = GetDlgItemInt(
                    hDlg,
                    (edt3 as i32),
                    ::core::ptr::null_mut::<BOOL>(),
                    (FALSE) as BOOL,
                ) as ::core::ffi::c_short;
            }
        } else {
            if IsDlgButtonChecked(hDlg, (chx2 as i32)) == (BST_CHECKED as UINT) {
                (*lppd).Flags |= PD_COLLATE as DWORD;
            } else {
                (*lppd).Flags &= !(PD_COLLATE as DWORD);
            }
            (*lppd).nCopies = GetDlgItemInt(
                hDlg,
                (edt3 as i32),
                ::core::ptr::null_mut::<BOOL>(),
                (FALSE) as BOOL,
            ) as WORD;
        }
    }
    return (TRUE) as BOOL;
}

unsafe extern "C" fn PRINTDLG_SetUpPaperComboBoxA(
    hDlg: HWND,
    mut nIDComboBox: core::ffi::c_int,
    PrinterName: *mut core::ffi::c_char,
    PortName: *mut core::ffi::c_char,
    dm: LPDEVMODEA,
) -> BOOL {
    let mut i: core::ffi::c_int;
    let mut NrOfEntries: core::ffi::c_int;
    let mut Names: *mut core::ffi::c_char;
    let mut Words: *mut WORD;
    let mut Sel: DWORD;
    let mut old_Sel: DWORD;
    let mut oldWord: WORD = 0 as WORD;
    let mut newWord: WORD = 0 as WORD;
    let mut NamesSize: core::ffi::c_int;
    let mut fwCapability_Names: core::ffi::c_int;
    let mut fwCapability_Words: core::ffi::c_int;

    /* query the dialog box for the current selected value */
    Sel = SendDlgItemMessageA(
        hDlg,
        nIDComboBox,
        CB_GETCURSEL as UINT,
        0 as WPARAM,
        0 as LPARAM,
    ) as DWORD;
    if Sel != (CB_ERR) as DWORD {
        /* we enter here only if a different printer is selected after
         * the Print Setup dialog is opened. The current settings are
         * stored into the newly selected printer.
         */
        oldWord = SendDlgItemMessageA(
            hDlg,
            nIDComboBox,
            CB_GETITEMDATA as UINT,
            Sel as WPARAM,
            0 as LPARAM,
        ) as WORD;
        if (oldWord as core::ffi::c_int) >= (DMPAPER_USER as core::ffi::c_int) {
            /* DMPAPER_USER == DMBIN_USER */
            oldWord = 0 as WORD;
            /* There's no point in trying to keep custom
               paper / bin sizes across printers */
        }
    }

    if !dm.is_null() {
        newWord = (if nIDComboBox == (cmb2 as i32) {
            (*dm).__bindgen_anon_1.__bindgen_anon_1.dmPaperSize as core::ffi::c_int
        } else {
            (*dm).__bindgen_anon_1.__bindgen_anon_1.dmDefaultSource as core::ffi::c_int
        }) as WORD;
    }

    if nIDComboBox == (cmb2 as i32) {
        NamesSize = 64 as core::ffi::c_int;
        fwCapability_Names = DC_PAPERNAMES as core::ffi::c_int;
        fwCapability_Words = DC_PAPERS as core::ffi::c_int;
    } else {
        nIDComboBox = (cmb3 as i32);
        NamesSize = 24 as core::ffi::c_int;
        fwCapability_Names = DC_BINNAMES as core::ffi::c_int;
        fwCapability_Words = DC_BINS as core::ffi::c_int;
    }

    NrOfEntries = DeviceCapabilitiesA(
        PrinterName as LPCSTR,
        PortName as LPCSTR,
        fwCapability_Names as WORD,
        core::ptr::null_mut(),
        dm as *const DEVMODEA,
    ) as core::ffi::c_int;
    if NrOfEntries == (0 as core::ffi::c_int) {
        WARN!("no Name Entries found!\n");
    } else if NrOfEntries < (0 as core::ffi::c_int) {
        return FALSE as BOOL;
    }

    if DeviceCapabilitiesA(
        PrinterName as LPCSTR,
        PortName as LPCSTR,
        fwCapability_Words as WORD,
        core::ptr::null_mut(),
        dm as *const DEVMODEA,
    ) != NrOfEntries as DWORD
    {
        ERR!("Number of caps is different\n");
        NrOfEntries = 0 as core::ffi::c_int;
    }

    Names = malloc(
        (NrOfEntries as usize)
            .wrapping_mul(core::mem::size_of::<core::ffi::c_char>())
            .wrapping_mul(NamesSize as usize),
    ) as *mut core::ffi::c_char;
    Words = malloc(
        (NrOfEntries as usize)
            .wrapping_mul(core::mem::size_of::<WORD>()),
    ) as *mut WORD;
    DeviceCapabilitiesA(
        PrinterName as LPCSTR,
        PortName as LPCSTR,
        fwCapability_Names as WORD,
        Names as LPSTR,
        dm as *const DEVMODEA,
    );
    NrOfEntries = DeviceCapabilitiesA(
        PrinterName as LPCSTR,
        PortName as LPCSTR,
        fwCapability_Words as WORD,
        Words as LPSTR,
        dm as *const DEVMODEA,
    ) as core::ffi::c_int;

    /* reset any current content in the combobox */
    SendDlgItemMessageA(
        hDlg,
        nIDComboBox,
        CB_RESETCONTENT as UINT,
        0 as WPARAM,
        0 as LPARAM,
    );

    /* store new content */
    i = 0 as core::ffi::c_int;
    while i < NrOfEntries {
        let mut pos: DWORD = SendDlgItemMessageA(
            hDlg,
            nIDComboBox,
            CB_ADDSTRING as UINT,
            0 as WPARAM,
            Names.offset((i * NamesSize) as isize) as LPARAM,
        ) as DWORD;
        SendDlgItemMessageA(
            hDlg,
            nIDComboBox,
            CB_SETITEMDATA as UINT,
            pos as WPARAM,
            *Words.offset(i as isize) as LPARAM,
        );
        i += 1;
    }

    /* Look for old selection or the new default.
       Can't do this is previous loop since item order will change as more items are added */
    Sel = 0 as DWORD;
    old_Sel = NrOfEntries as DWORD;
    i = 0 as core::ffi::c_int;
    while i < NrOfEntries {
        if (SendDlgItemMessageA(
            hDlg,
            nIDComboBox,
            CB_GETITEMDATA as UINT,
            i as WPARAM,
            0 as LPARAM,
        ) as LRESULT)
            == (oldWord as LRESULT)
        {
            old_Sel = i as DWORD;
            break;
        }
        if (SendDlgItemMessageA(
            hDlg,
            nIDComboBox,
            CB_GETITEMDATA as UINT,
            i as WPARAM,
            0 as LPARAM,
        ) as LRESULT)
            == (newWord as LRESULT)
        {
            Sel = i as DWORD;
        }
        i += 1;
    }

    if old_Sel < NrOfEntries as DWORD {
        if !dm.is_null() {
            if nIDComboBox == (cmb2 as i32) {
                (*dm).__bindgen_anon_1.__bindgen_anon_1.dmPaperSize = oldWord as core::ffi::c_short;
            } else {
                (*dm).__bindgen_anon_1.__bindgen_anon_1.dmDefaultSource = oldWord as core::ffi::c_short;
            }
        }
        Sel = old_Sel;
    }

    SendDlgItemMessageA(
        hDlg,
        nIDComboBox,
        CB_SETCURSEL as UINT,
        Sel as WPARAM,
        0 as LPARAM,
    );

    free(Words as *mut core::ffi::c_void);
    free(Names as *mut core::ffi::c_void);
    return TRUE as BOOL;
}

unsafe extern "C" fn PRINTDLG_SetUpPaperComboBoxW(
    hDlg: HWND,
    mut nIDComboBox: ::core::ffi::c_int,
    PrinterName: *const WCHAR,
    PortName: *const WCHAR,
    dm: LPDEVMODEW,
) -> BOOL {
    let mut i: ::core::ffi::c_int = 0;
    let mut NrOfEntries: ::core::ffi::c_int = 0;
    let mut Names: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut Words: *mut WORD = ::core::ptr::null_mut();
    let mut Sel: DWORD = 0;
    let mut old_Sel: DWORD = 0;
    let mut oldWord: WORD = 0;
    let mut newWord: WORD = 0;
    let mut NamesSize: ::core::ffi::c_int = 0;
    let mut fwCapability_Names: ::core::ffi::c_int = 0;
    let mut fwCapability_Words: ::core::ffi::c_int = 0;

    /* query the dialog box for the current selected value */
    Sel = SendDlgItemMessageW(
        hDlg,
        nIDComboBox,
        CB_GETCURSEL,
        0,
        0,
    ) as DWORD;
    if Sel != (CB_ERR) as u32 {
        /* we enter here only if a different printer is selected after
         * the Print Setup dialog is opened. The current settings are
         * stored into the newly selected printer.
         */
        oldWord = SendDlgItemMessageW(
            hDlg,
            nIDComboBox,
            CB_GETITEMDATA,
            Sel as WPARAM,
            0,
        ) as WORD;

        if oldWord as ::core::ffi::c_int >= (DMPAPER_USER as i32) {
            /* DMPAPER_USER == DMBIN_USER */
            oldWord = 0;
            /* There's no point in trying to keep custom
               paper / bin sizes across printers */
        }
    }

    if !dm.is_null() {
        newWord = (if nIDComboBox == (cmb2 as i32) {
            (*dm).__bindgen_anon_1.__bindgen_anon_1.dmPaperSize as ::core::ffi::c_int
        } else {
            (*dm).__bindgen_anon_1.__bindgen_anon_1.dmDefaultSource as ::core::ffi::c_int
        }) as WORD;
    }

    if nIDComboBox == (cmb2 as i32) {
        NamesSize = 64;
        fwCapability_Names = (DC_PAPERNAMES as i32);
        fwCapability_Words = (DC_PAPERS as i32);
    } else {
        nIDComboBox = (cmb3 as i32);
        NamesSize = 24;
        fwCapability_Names = (DC_BINNAMES as i32);
        fwCapability_Words = (DC_BINS as i32);
    }

    NrOfEntries = DeviceCapabilitiesW(
        PrinterName as LPCWSTR,
        PortName as LPCWSTR,
        fwCapability_Names as WORD,
        ::core::ptr::null_mut::<WCHAR>(),
        dm as *const DEVMODEW,
    ) as ::core::ffi::c_int;
    if NrOfEntries == 0 {
        WARN!("no Name Entries found!\n");
    } else if NrOfEntries < 0 {
        return (FALSE) as BOOL;
    }

    if (DeviceCapabilitiesW(
        PrinterName as LPCWSTR,
        PortName as LPCWSTR,
        fwCapability_Words as WORD,
        ::core::ptr::null_mut::<WCHAR>(),
        dm as *const DEVMODEW,
    ) as DWORD) != NrOfEntries as DWORD
    {
        ERR!("Number of caps is different\n");
        NrOfEntries = 0;
    }

    Names = malloc(
        (NrOfEntries as usize)
            .wrapping_mul(::core::mem::size_of::<WCHAR>())
            .wrapping_mul(NamesSize as usize),
    ) as *mut WCHAR;
    Words = malloc(
        (NrOfEntries as usize)
            .wrapping_mul(::core::mem::size_of::<WORD>()),
    ) as *mut WORD;
    DeviceCapabilitiesW(
        PrinterName as LPCWSTR,
        PortName as LPCWSTR,
        fwCapability_Names as WORD,
        Names as LPWSTR,
        dm as *const DEVMODEW,
    );
    NrOfEntries = DeviceCapabilitiesW(
        PrinterName as LPCWSTR,
        PortName as LPCWSTR,
        fwCapability_Words as WORD,
        Words as LPWSTR,
        dm as *const DEVMODEW,
    ) as ::core::ffi::c_int;

    /* reset any current content in the combobox */
    SendDlgItemMessageW(
        hDlg,
        nIDComboBox,
        CB_RESETCONTENT,
        0,
        0,
    );

    /* store new content */
    i = 0;
    while i < NrOfEntries {
        let pos: DWORD = SendDlgItemMessageW(
            hDlg,
            nIDComboBox,
            CB_ADDSTRING,
            0,
            Names.offset((i * NamesSize) as isize) as LPARAM,
        ) as DWORD;
        SendDlgItemMessageW(
            hDlg,
            nIDComboBox,
            CB_SETITEMDATA,
            pos as WPARAM,
            *Words.offset(i as isize) as LPARAM,
        );
        i += 1;
    }

    /* Look for old selection or the new default.
       Can't do this is previous loop since item order will change as more items are added */
    Sel = 0;
    old_Sel = NrOfEntries as DWORD;
    i = 0;
    while i < NrOfEntries {
        if SendDlgItemMessageW(
            hDlg,
            nIDComboBox,
            CB_GETITEMDATA,
            i as WPARAM,
            0,
        ) == oldWord as LRESULT
        {
            old_Sel = i as DWORD;
            break;
        }
        if SendDlgItemMessageA(
            hDlg,
            nIDComboBox,
            CB_GETITEMDATA,
            i as WPARAM,
            0,
        ) == newWord as LRESULT
        {
            Sel = i as DWORD;
        }
        i += 1;
    }

    if old_Sel < NrOfEntries as DWORD {
        if !dm.is_null() {
            if nIDComboBox == (cmb2 as i32) {
                (*dm).__bindgen_anon_1.__bindgen_anon_1.dmPaperSize = oldWord as ::core::ffi::c_short;
            } else {
                (*dm).__bindgen_anon_1.__bindgen_anon_1.dmDefaultSource = oldWord as ::core::ffi::c_short;
            }
        }
        Sel = old_Sel;
    }

    SendDlgItemMessageW(
        hDlg,
        nIDComboBox,
        CB_SETCURSEL,
        Sel as WPARAM,
        0,
    );

    free(Words as *mut ::core::ffi::c_void);
    free(Names as *mut ::core::ffi::c_void);
    return (TRUE) as BOOL;
}

unsafe extern "C" fn PRINTDLG_UpdatePrinterInfoTextsA(
    mut hDlg: HWND,
    mut flags: DWORD,
    mut pi: *const PRINTER_INFO_2A,
) {
    let mut StatusMsg: [::core::ffi::c_char; 256] = [0; 256];
    let mut ResourceString: [::core::ffi::c_char; 256] = [0; 256];
    let mut printer_name: [::core::ffi::c_char; 256] = [0; 256];
    let mut i: ::core::ffi::c_int = 0;

    /* Status Message */
    StatusMsg[0 as usize] = '\0' as i32 as ::core::ffi::c_char;

    /* add all status messages */
    i = 0 as ::core::ffi::c_int;
    while i < 25 as ::core::ffi::c_int {
        if (*pi).Status & (((1 as ::core::ffi::c_int) << i) as DWORD) != 0 {
            LoadStringA(
                COMDLG32_hInstance,
                (PD32_PRINTER_STATUS_PAUSED as ::core::ffi::c_int + i) as UINT,
                core::ptr::addr_of_mut!(ResourceString) as LPSTR,
                255 as ::core::ffi::c_int,
            );
            strcat(
                core::ptr::addr_of_mut!(StatusMsg) as *mut ::core::ffi::c_char,
                core::ptr::addr_of_mut!(ResourceString) as *mut ::core::ffi::c_char,
            );
        }
        i += 1;
    }
    /* append "ready" */
    /* FIXME: status==ready must only be appended if really so.
              but how to detect? */
    LoadStringA(
        COMDLG32_hInstance,
        PD32_PRINTER_STATUS_READY as UINT,
        core::ptr::addr_of_mut!(ResourceString) as LPSTR,
        255 as ::core::ffi::c_int,
    );
    strcat(
        core::ptr::addr_of_mut!(StatusMsg) as *mut ::core::ffi::c_char,
        core::ptr::addr_of_mut!(ResourceString) as *mut ::core::ffi::c_char,
    );
    SetDlgItemTextA(
        hDlg,
        (stc12 as i32),
        core::ptr::addr_of_mut!(StatusMsg) as *mut ::core::ffi::c_char as LPCSTR,
    );

    /* set all other printer info texts */
    if flags & (PD_PRINTSETUP as DWORD) != 0 {
        let mut dwBufLen: DWORD = ARRAY_SIZE!(printer_name) as DWORD;
        GetDefaultPrinterA(
            core::ptr::addr_of_mut!(printer_name) as LPSTR,
            &mut dwBufLen,
        );
    } else {
        /* FIXME: Windows decorates the printer name with text like 'System Printer' or 'on <port>'. */
        lstrcpynA(
            core::ptr::addr_of_mut!(printer_name) as LPSTR,
            (*pi).pPrinterName as LPCSTR,
            ARRAY_SIZE!(printer_name) as ::core::ffi::c_int,
        );
    }
    SetDlgItemTextA(
        hDlg,
        (stc1 as i32),
        core::ptr::addr_of_mut!(printer_name) as *mut ::core::ffi::c_char as LPCSTR,
    );
    SetDlgItemTextA(hDlg, (stc11 as i32), (*pi).pDriverName as LPCSTR);

    if !(*pi).pLocation.is_null()
        && *(*pi).pLocation.offset(0 as isize) as ::core::ffi::c_int
            != '\0' as i32
    {
        SetDlgItemTextA(hDlg, (stc14 as i32), (*pi).pLocation as LPCSTR);
    } else {
        SetDlgItemTextA(hDlg, (stc14 as i32), (*pi).pPortName as LPCSTR);
    }
    SetDlgItemTextA(
        hDlg,
        (stc13 as i32),
        if !(*pi).pComment.is_null() {
            (*pi).pComment as LPCSTR
        } else {
            b"\0".as_ptr() as LPCSTR
        },
    );
    return;
}

unsafe extern "C" fn PRINTDLG_UpdatePrinterInfoTextsW(hDlg: HWND, flags: DWORD, pi: *const PRINTER_INFO_2W) {
    let mut StatusMsg: [WCHAR; 256] = [0; 256];
    let mut ResourceString: [WCHAR; 256] = [0; 256];
    let mut printer_name: [WCHAR; 256] = [0; 256];
    let mut i: ::core::ffi::c_int = 0;

    /* Status Message */
    StatusMsg[0] = '\0' as WCHAR;

    /* add all status messages */
    i = 0;
    while i < 25 {
        if (*pi).Status & ((1 << i) as DWORD) != 0 {
            LoadStringW(
                COMDLG32_hInstance,
                (PD32_PRINTER_STATUS_PAUSED + (i) as u32) as UINT,
                &raw mut ResourceString as LPWSTR,
                255,
            );
            lstrcatW(
                &raw mut StatusMsg as LPWSTR,
                &raw mut ResourceString as LPCWSTR,
            );
        }
        i += 1;
    }
    /* append "ready" */
    /* FIXME: status==ready must only be appended if really so.
              but how to detect? */
    LoadStringW(
        COMDLG32_hInstance,
        PD32_PRINTER_STATUS_READY as UINT,
        &raw mut ResourceString as LPWSTR,
        255,
    );
    lstrcatW(
        &raw mut StatusMsg as LPWSTR,
        &raw mut ResourceString as LPCWSTR,
    );
    SetDlgItemTextW(hDlg, (stc12 as i32), &raw mut StatusMsg as LPCWSTR);

    /* set all other printer info texts */
    if flags & PD_PRINTSETUP as DWORD != 0 {
        let mut dwBufLen: DWORD = ARRAY_SIZE!(printer_name) as DWORD;
        GetDefaultPrinterW(&raw mut printer_name as LPWSTR, &raw mut dwBufLen);
    } else {
        /* FIXME: Windows decorates the printer name with text like 'System Printer' or 'on <port>'. */
        lstrcpynW(
            &raw mut printer_name as LPWSTR,
            (*pi).pPrinterName as LPCWSTR,
            ARRAY_SIZE!(printer_name) as ::core::ffi::c_int,
        );
    }
    SetDlgItemTextW(hDlg, (stc1 as i32), &raw mut printer_name as LPCWSTR);
    SetDlgItemTextW(hDlg, (stc11 as i32), (*pi).pDriverName as LPCWSTR);
    if !(*pi).pLocation.is_null()
        && *(*pi).pLocation.offset(0 as isize) != '\0' as WCHAR
    {
        SetDlgItemTextW(hDlg, (stc14 as i32), (*pi).pLocation as LPCWSTR);
    } else {
        SetDlgItemTextW(hDlg, (stc14 as i32), (*pi).pPortName as LPCWSTR);
    }
    SetDlgItemTextW(
        hDlg,
        (stc13 as i32),
        if !(*pi).pComment.is_null() {
            (*pi).pComment as LPCWSTR
        } else {
            RUSTCONV_WSTR_96A296D224F2.as_ptr()
        },
    );
}

unsafe extern "C" fn PRINTDLG_ChangePrinterA(hDlg: HWND, name: *mut ::core::ffi::c_char, PrintStructures: *mut PRINT_PTRA) -> BOOL {
    let lppd: LPPRINTDLGA = (*PrintStructures).lpPrintDlg;
    let mut lpdm: LPDEVMODEA = core::ptr::null_mut();
    let mut dmSize: LONG = 0;
    let mut needed: DWORD = 0;
    let mut hprn: HANDLE = core::ptr::null_mut();

    free((*PrintStructures).lpPrinterInfo as *mut ::core::ffi::c_void);
    free((*PrintStructures).lpDriverInfo as *mut ::core::ffi::c_void);
    if OpenPrinterA(name as LPSTR, core::ptr::addr_of_mut!(hprn), core::ptr::null_mut()) == 0 {
        ERR!("Can't open printer %s\n", name);
        return FALSE as BOOL;
    }
    GetPrinterA(hprn, 2 as DWORD, core::ptr::null_mut(), 0 as DWORD, core::ptr::addr_of_mut!(needed));
    (*PrintStructures).lpPrinterInfo = malloc(needed as usize) as LPPRINTER_INFO_2A;
    GetPrinterA(hprn, 2 as DWORD, (*PrintStructures).lpPrinterInfo as LPBYTE, needed, core::ptr::addr_of_mut!(needed));
    GetPrinterDriverA(hprn, core::ptr::null_mut(), 3 as DWORD, core::ptr::null_mut(), 0 as DWORD, core::ptr::addr_of_mut!(needed));
    (*PrintStructures).lpDriverInfo = malloc(needed as usize) as LPDRIVER_INFO_3A;
    if GetPrinterDriverA(hprn, core::ptr::null_mut(), 3 as DWORD, (*PrintStructures).lpDriverInfo as LPBYTE, needed, core::ptr::addr_of_mut!(needed)) == 0 {
        ERR!("GetPrinterDriverA failed for %s, fix your config!\n", (*(*PrintStructures).lpPrinterInfo).pPrinterName);
        return FALSE as BOOL;
    }
    ClosePrinter(hprn);

    PRINTDLG_UpdatePrinterInfoTextsA(hDlg, (*lppd).Flags, (*PrintStructures).lpPrinterInfo as *const PRINTER_INFO_2A);

    free((*PrintStructures).lpDevMode as *mut ::core::ffi::c_void);
    (*PrintStructures).lpDevMode = core::ptr::null_mut();

    dmSize = DocumentPropertiesA(0 as HWND, 0 as *mut ::core::ffi::c_void, name as LPSTR, core::ptr::null_mut(), core::ptr::null_mut(), 0 as DWORD);
    if dmSize == -(1 as LONG) {
        ERR!("DocumentProperties fails on %s\n", debugstr_a(name));
        return FALSE as BOOL;
    }
    (*PrintStructures).lpDevMode = malloc(dmSize as usize) as LPDEVMODEA;
    dmSize = DocumentPropertiesA(0 as HWND, 0 as *mut ::core::ffi::c_void, name as LPSTR, (*PrintStructures).lpDevMode as PDEVMODEA, core::ptr::null_mut(), DM_OUT_BUFFER as DWORD);
    if !(*lppd).hDevMode.is_null()
        && {
            lpdm = GlobalLock((*lppd).hDevMode) as LPDEVMODEA;
            !lpdm.is_null()
        }
        && lstrcmpA(
            core::ptr::addr_of_mut!((*lpdm).dmDeviceName) as *mut BYTE as LPSTR as LPCSTR,
            core::ptr::addr_of_mut!((*(*PrintStructures).lpDevMode).dmDeviceName) as *mut BYTE as LPSTR as LPCSTR,
        ) == 0
    {
        DocumentPropertiesA(0 as HWND, 0 as *mut ::core::ffi::c_void, name as LPSTR, (*PrintStructures).lpDevMode as PDEVMODEA, lpdm as PDEVMODEA, (DM_OUT_BUFFER | DM_IN_BUFFER) as DWORD);
    }
    if !lpdm.is_null() {
        GlobalUnlock((*lppd).hDevMode);
    }

    lpdm = (*PrintStructures).lpDevMode;

    if ((*lppd).Flags & PD_PRINTSETUP as DWORD) == 0 {
        if ((*lppd).nFromPage as ::core::ffi::c_int) != (0xffff as ::core::ffi::c_int) {
            SetDlgItemInt(hDlg, (edt1 as i32), (*lppd).nFromPage as UINT, FALSE as BOOL);
        }
        if ((*lppd).nToPage as ::core::ffi::c_int) != (0xffff as ::core::ffi::c_int) {
            SetDlgItemInt(hDlg, (edt2 as i32), (*lppd).nToPage as UINT, FALSE as BOOL);
        }

        CheckRadioButton(hDlg, (rad1 as i32), (rad3 as i32), (rad1 as i32));
        if ((*lppd).Flags & PD_NOSELECTION as DWORD) != 0 {
            EnableWindow(GetDlgItem(hDlg, (rad2 as i32)), FALSE as BOOL);
        } else if ((*lppd).Flags & PD_SELECTION as DWORD) != 0 {
            CheckRadioButton(hDlg, (rad1 as i32), (rad3 as i32), (rad2 as i32));
        }
        if ((*lppd).Flags & PD_NOPAGENUMS as DWORD) != 0 {
            EnableWindow(GetDlgItem(hDlg, (rad3 as i32)), FALSE as BOOL);
            EnableWindow(GetDlgItem(hDlg, (stc2 as i32)), FALSE as BOOL);
            EnableWindow(GetDlgItem(hDlg, (edt1 as i32)), FALSE as BOOL);
            EnableWindow(GetDlgItem(hDlg, (stc3 as i32)), FALSE as BOOL);
            EnableWindow(GetDlgItem(hDlg, (edt2 as i32)), FALSE as BOOL);
        } else {
            if (*lppd).Flags & PD_PAGENUMS as DWORD != 0 {
                CheckRadioButton(hDlg, (rad1 as i32), (rad3 as i32), (rad3 as i32));
            }
        }

        if ((*lppd).Flags & PD_COLLATE as DWORD) != 0 {
            SendDlgItemMessageA(hDlg, (ico3 as i32), STM_SETIMAGE as UINT, IMAGE_ICON as WPARAM, (*PrintStructures).hCollateIcon as LPARAM);
            CheckDlgButton(hDlg, (chx2 as i32), 1 as UINT);
        } else {
            SendDlgItemMessageA(hDlg, (ico3 as i32), STM_SETIMAGE as UINT, IMAGE_ICON as WPARAM, (*PrintStructures).hNoCollateIcon as LPARAM);
            CheckDlgButton(hDlg, (chx2 as i32), 0 as UINT);
        }

        if ((*lppd).Flags & PD_USEDEVMODECOPIESANDCOLLATE as DWORD) != 0 {
            if ((*lpdm).dmFields & DM_COLLATE as DWORD) == 0 {
                EnableWindow(GetDlgItem(hDlg, (chx2 as i32)), FALSE as BOOL);
                EnableWindow(GetDlgItem(hDlg, (ico3 as i32)), FALSE as BOOL);
            }
        }

        {
            let mut copies: INT = 0;
            if (*lppd).hDevMode == 0 as HGLOBAL {
                copies = (*lppd).nCopies as INT;
            } else {
                copies = (*lpdm).__bindgen_anon_1.__bindgen_anon_1.dmCopies as INT;
            }
            if copies == 0 as INT {
                copies = 1 as INT;
            } else if copies < 0 as INT {
                copies = MAX_COPIES as INT;
            }
            SetDlgItemInt(hDlg, (edt3 as i32), copies as UINT, FALSE as BOOL);
        }

        if ((*lppd).Flags & PD_USEDEVMODECOPIESANDCOLLATE as DWORD) != 0 {
            if ((*lpdm).dmFields & DM_COPIES as DWORD) == 0 {
                EnableWindow(GetDlgItem(hDlg, (edt3 as i32)), FALSE as BOOL);
                EnableWindow(GetDlgItem(hDlg, (stc5 as i32)), FALSE as BOOL);
            }
        }

        CheckDlgButton(hDlg, (chx1 as i32), (if ((*lppd).Flags & PD_PRINTTOFILE as DWORD) != 0 { 1 as UINT } else { 0 as UINT }));
        if ((*lppd).Flags & PD_DISABLEPRINTTOFILE as DWORD) != 0 {
            EnableWindow(GetDlgItem(hDlg, (chx1 as i32)), FALSE as BOOL);
        }
        if ((*lppd).Flags & PD_HIDEPRINTTOFILE as DWORD) != 0 {
            ShowWindow(GetDlgItem(hDlg, (chx1 as i32)), SW_HIDE as ::core::ffi::c_int);
        }

        if !GetDlgItem(hDlg, (cmb1 as i32)).is_null() {
            let mut numResolutions: DWORD = DeviceCapabilitiesA(
                (*(*PrintStructures).lpPrinterInfo).pPrinterName as LPCSTR,
                (*(*PrintStructures).lpPrinterInfo).pPortName as LPCSTR,
                DC_ENUMRESOLUTIONS as WORD,
                core::ptr::null_mut(),
                lpdm as *const DEVMODEA,
            );

            if numResolutions != ((-(1 as ::core::ffi::c_int)) as DWORD) {
                let mut hQuality: HWND = GetDlgItem(hDlg, (cmb1 as i32));
                let mut Resolutions: *mut LONG = core::ptr::null_mut();
                let mut buf: [::core::ffi::c_char; 255] = [0 as ::core::ffi::c_char; 255];
                let mut i: DWORD = 0;
                let mut dpiX: ::core::ffi::c_int = 0;
                let mut dpiY: ::core::ffi::c_int = 0;
                let mut hPrinterDC: HDC = CreateDCA(
                    (*(*PrintStructures).lpPrinterInfo).pDriverName as LPCSTR,
                    (*(*PrintStructures).lpPrinterInfo).pPrinterName as LPCSTR,
                    0 as *const ::core::ffi::c_char,
                    lpdm as *const DEVMODEA,
                );

                Resolutions = malloc(
                    (numResolutions as usize)
                        .wrapping_mul(core::mem::size_of::<LONG>())
                        .wrapping_mul(2 as usize),
                ) as *mut LONG;
                DeviceCapabilitiesA(
                    (*(*PrintStructures).lpPrinterInfo).pPrinterName as LPCSTR,
                    (*(*PrintStructures).lpPrinterInfo).pPortName as LPCSTR,
                    DC_ENUMRESOLUTIONS as WORD,
                    Resolutions as LPSTR,
                    lpdm as *const DEVMODEA,
                );

                dpiX = GetDeviceCaps(hPrinterDC, LOGPIXELSX as ::core::ffi::c_int);
                dpiY = GetDeviceCaps(hPrinterDC, LOGPIXELSY as ::core::ffi::c_int);
                DeleteDC(hPrinterDC);

                SendMessageA(hQuality, CB_RESETCONTENT as UINT, 0 as WPARAM, 0 as LPARAM);
                i = 0 as DWORD;
                while i < numResolutions.wrapping_mul(2 as DWORD) {
                    let mut IsDefault: BOOL = FALSE as BOOL;
                    let mut Index: LRESULT = 0;

                    if *Resolutions.offset(i as isize)
                        == *Resolutions.offset(i.wrapping_add(1 as DWORD) as isize)
                    {
                        if dpiX as LONG == *Resolutions.offset(i as isize) {
                            IsDefault = TRUE as BOOL;
                        }
                        sprintf(
                            core::ptr::addr_of_mut!(buf) as *mut ::core::ffi::c_char,
                            b"%ld dpi\0" as *const u8 as *const ::core::ffi::c_char,
                            *Resolutions.offset(i as isize),
                        );
                    } else {
                        if dpiX as LONG == *Resolutions.offset(i as isize)
                            && dpiY as LONG == *Resolutions.offset(i.wrapping_add(1 as DWORD) as isize)
                        {
                            IsDefault = TRUE as BOOL;
                        }
                        sprintf(
                            core::ptr::addr_of_mut!(buf) as *mut ::core::ffi::c_char,
                            b"%ld dpi x %ld dpi\0" as *const u8 as *const ::core::ffi::c_char,
                            *Resolutions.offset(i as isize),
                            *Resolutions.offset(i.wrapping_add(1 as DWORD) as isize),
                        );
                    }

                    Index = SendMessageA(
                        hQuality,
                        CB_ADDSTRING as UINT,
                        0 as WPARAM,
                        core::ptr::addr_of_mut!(buf) as *mut ::core::ffi::c_char as LPARAM,
                    );

                    if IsDefault != 0 {
                        SendMessageA(hQuality, CB_SETCURSEL as UINT, Index as WPARAM, 0 as LPARAM);
                    }

                    SendMessageA(
                        hQuality,
                        CB_SETITEMDATA as UINT,
                        Index as WPARAM,
                        MAKELONG!(
                            *Resolutions.offset(i as isize) as WORD,
                            *Resolutions.offset(i.wrapping_add(1 as DWORD) as isize) as WORD,
                        ) as LPARAM,
                    );
                    i = i.wrapping_add(2 as DWORD);
                }
                free(Resolutions as *mut ::core::ffi::c_void);
            }
        }
    } else {
        let mut bPortrait: BOOL = ((((*lpdm).__bindgen_anon_1.__bindgen_anon_1.dmOrientation as ::core::ffi::c_int) == (DMORIENT_PORTRAIT as ::core::ffi::c_int)) as ::core::ffi::c_int) as BOOL;

        PRINTDLG_SetUpPaperComboBoxA(
            hDlg,
            (cmb2 as i32),
            (*(*PrintStructures).lpPrinterInfo).pPrinterName as *mut ::core::ffi::c_char,
            (*(*PrintStructures).lpPrinterInfo).pPortName as *mut ::core::ffi::c_char,
            lpdm,
        );
        PRINTDLG_SetUpPaperComboBoxA(
            hDlg,
            (cmb3 as i32),
            (*(*PrintStructures).lpPrinterInfo).pPrinterName as *mut ::core::ffi::c_char,
            (*(*PrintStructures).lpPrinterInfo).pPortName as *mut ::core::ffi::c_char,
            lpdm,
        );
        CheckRadioButton(hDlg, (rad1 as i32), (rad2 as i32), if bPortrait != 0 { (rad1 as i32) } else { (rad2 as i32) });
        SendDlgItemMessageA(
            hDlg,
            (ico1 as i32),
            STM_SETIMAGE as UINT,
            IMAGE_ICON as WPARAM,
            (if bPortrait != 0 {
                (*PrintStructures).hPortraitIcon
            } else {
                (*PrintStructures).hLandscapeIcon
            }) as LPARAM,
        );
    }

    /* help button */
    if ((*lppd).Flags & PD_SHOWHELP as DWORD) == (0 as DWORD) {
        /* hide if PD_SHOWHELP not specified */
        ShowWindow(GetDlgItem(hDlg, (pshHelp as i32)), SW_HIDE as ::core::ffi::c_int);
    }
    return TRUE as BOOL;
}

unsafe extern "C" fn PRINTDLG_ChangePrinterW(hDlg: HWND, name: *mut WCHAR, PrintStructures: *mut PRINT_PTRW) -> BOOL {
    let lppd: LPPRINTDLGW = (*PrintStructures).lpPrintDlg;
    let mut lpdm: LPDEVMODEW = core::ptr::null_mut();
    let mut dmSize: LONG = 0;
    let mut needed: DWORD = 0;
    let mut hprn: HANDLE = core::ptr::null_mut();

    free((*PrintStructures).lpPrinterInfo as *mut core::ffi::c_void);
    free((*PrintStructures).lpDriverInfo as *mut core::ffi::c_void);
    if OpenPrinterW(name as LPWSTR, core::ptr::addr_of_mut!(hprn), core::ptr::null_mut()) == 0 {
        ERR!("Can't open printer %s\n", debugstr_w(name));
        return (FALSE) as BOOL;
    }
    GetPrinterW(hprn, 2, core::ptr::null_mut(), 0, core::ptr::addr_of_mut!(needed));
    (*PrintStructures).lpPrinterInfo = malloc(needed as size_t) as LPPRINTER_INFO_2W;
    GetPrinterW(
        hprn,
        2,
        (*PrintStructures).lpPrinterInfo as LPBYTE,
        needed,
        core::ptr::addr_of_mut!(needed),
    );
    GetPrinterDriverW(
        hprn,
        core::ptr::null_mut(),
        3,
        core::ptr::null_mut(),
        0,
        core::ptr::addr_of_mut!(needed),
    );
    (*PrintStructures).lpDriverInfo = malloc(needed as size_t) as LPDRIVER_INFO_3W;
    if GetPrinterDriverW(
        hprn,
        core::ptr::null_mut(),
        3,
        (*PrintStructures).lpDriverInfo as LPBYTE,
        needed,
        core::ptr::addr_of_mut!(needed),
    ) == 0
    {
        ERR!(
            "GetPrinterDriverA failed for %s, fix your config!\n",
            debugstr_w((*(*PrintStructures).lpPrinterInfo).pPrinterName as *const WCHAR)
        );
        return (FALSE) as BOOL;
    }
    ClosePrinter(hprn);

    PRINTDLG_UpdatePrinterInfoTextsW(hDlg, (*lppd).Flags, (*PrintStructures).lpPrinterInfo as *const PRINTER_INFO_2W);

    free((*PrintStructures).lpDevMode as *mut core::ffi::c_void);
    (*PrintStructures).lpDevMode = core::ptr::null_mut();

    dmSize = DocumentPropertiesW(
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        name as LPWSTR,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        0,
    );
    if dmSize == (-(1)) {
        ERR!("DocumentProperties fails on %s\n", debugstr_w(name));
        return (FALSE) as BOOL;
    }
    (*PrintStructures).lpDevMode = malloc(dmSize as size_t) as LPDEVMODEW;
    dmSize = DocumentPropertiesW(
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        name as LPWSTR,
        (*PrintStructures).lpDevMode as PDEVMODEW,
        core::ptr::null_mut(),
        DM_OUT_BUFFER,
    );
    if !(*lppd).hDevMode.is_null()
        && {
            lpdm = GlobalLock((*lppd).hDevMode) as LPDEVMODEW;
            !lpdm.is_null()
        }
        && lstrcmpW(
            core::ptr::addr_of_mut!((*lpdm).dmDeviceName) as *mut WCHAR as LPCWSTR,
            core::ptr::addr_of_mut!((*(*PrintStructures).lpDevMode).dmDeviceName) as *mut WCHAR as LPCWSTR,
        ) == 0
    {
        DocumentPropertiesW(
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            name as LPWSTR,
            (*PrintStructures).lpDevMode as PDEVMODEW,
            lpdm as PDEVMODEW,
            (DM_OUT_BUFFER | DM_IN_BUFFER),
        );
    }
    if !lpdm.is_null() {
        GlobalUnlock((*lppd).hDevMode);
    }

    lpdm = (*PrintStructures).lpDevMode;

    if ((*lppd).Flags & PD_PRINTSETUP) == 0 {
        /* Print range (All/Range/Selection) */
        if (*lppd).nFromPage != 0xffff {
            SetDlgItemInt(hDlg, (edt1 as i32), (*lppd).nFromPage as UINT, (FALSE) as BOOL);
        }
        if (*lppd).nToPage != 0xffff {
            SetDlgItemInt(hDlg, (edt2 as i32), (*lppd).nToPage as UINT, (FALSE) as BOOL);
        }

        CheckRadioButton(hDlg, (rad1 as i32), (rad3 as i32), (rad1 as i32)); /* default */
        if ((*lppd).Flags & PD_NOSELECTION) != 0 {
            EnableWindow(GetDlgItem(hDlg, (rad2 as i32)), (FALSE) as BOOL);
        } else {
            if ((*lppd).Flags & PD_SELECTION) != 0 {
                CheckRadioButton(hDlg, (rad1 as i32), (rad3 as i32), (rad2 as i32));
            }
        }
        if ((*lppd).Flags & PD_NOPAGENUMS) != 0 {
            EnableWindow(GetDlgItem(hDlg, (rad3 as i32)), (FALSE) as BOOL);
            EnableWindow(GetDlgItem(hDlg, (stc2 as i32)), (FALSE) as BOOL);
            EnableWindow(GetDlgItem(hDlg, (edt1 as i32)), (FALSE) as BOOL);
            EnableWindow(GetDlgItem(hDlg, (stc3 as i32)), (FALSE) as BOOL);
            EnableWindow(GetDlgItem(hDlg, (edt2 as i32)), (FALSE) as BOOL);
        } else {
            if ((*lppd).Flags & PD_PAGENUMS) != 0 {
                CheckRadioButton(hDlg, (rad1 as i32), (rad3 as i32), (rad3 as i32));
            }
        }

        /* Collate pages
         *
         * FIXME: The ico3 is not displayed for some reason. I don't know why.
         */
        if ((*lppd).Flags & PD_COLLATE) != 0 {
            SendDlgItemMessageW(
                hDlg,
                (ico3 as i32),
                STM_SETIMAGE,
                (IMAGE_ICON) as WPARAM,
                (*PrintStructures).hCollateIcon as LPARAM,
            );
            CheckDlgButton(hDlg, (chx2 as i32), 1);
        } else {
            SendDlgItemMessageW(
                hDlg,
                (ico3 as i32),
                STM_SETIMAGE,
                (IMAGE_ICON) as WPARAM,
                (*PrintStructures).hNoCollateIcon as LPARAM,
            );
            CheckDlgButton(hDlg, (chx2 as i32), 0);
        }

        if ((*lppd).Flags & PD_USEDEVMODECOPIESANDCOLLATE) != 0 {
            /* if printer doesn't support it: no Collate */
            if ((*lpdm).dmFields & DM_COLLATE) == 0 {
                EnableWindow(GetDlgItem(hDlg, (chx2 as i32)), (FALSE) as BOOL);
                EnableWindow(GetDlgItem(hDlg, (ico3 as i32)), (FALSE) as BOOL);
            }
        }

        /* nCopies */
        {
            let mut copies: INT = 0;
            if (*lppd).hDevMode == core::ptr::null_mut() {
                copies = (*lppd).nCopies as INT;
            } else {
                copies = (*lpdm).__bindgen_anon_1.__bindgen_anon_1.dmCopies as INT;
            }
            if copies == 0 {
                copies = 1;
            } else if copies < 0 {
                copies = MAX_COPIES;
            }
            SetDlgItemInt(hDlg, (edt3 as i32), copies as UINT, (FALSE) as BOOL);
        }

        if ((*lppd).Flags & PD_USEDEVMODECOPIESANDCOLLATE) != 0 {
            /* if printer doesn't support it: no nCopies */
            if ((*lpdm).dmFields & DM_COPIES) == 0 {
                EnableWindow(GetDlgItem(hDlg, (edt3 as i32)), (FALSE) as BOOL);
                EnableWindow(GetDlgItem(hDlg, (stc5 as i32)), (FALSE) as BOOL);
            }
        }

        /* print to file */
        CheckDlgButton(
            hDlg,
            (chx1 as i32),
            (if ((*lppd).Flags & PD_PRINTTOFILE) != 0 {
                1
            } else {
                0
            }) as UINT,
        );
        if ((*lppd).Flags & PD_DISABLEPRINTTOFILE) != 0 {
            EnableWindow(GetDlgItem(hDlg, (chx1 as i32)), (FALSE) as BOOL);
        }
        if ((*lppd).Flags & PD_HIDEPRINTTOFILE) != 0 {
            ShowWindow(GetDlgItem(hDlg, (chx1 as i32)), (SW_HIDE as i32));
        }

        /* Fill print quality combo, PrintDlg16 */
        if !GetDlgItem(hDlg, (cmb1 as i32)).is_null() {
            let mut num_resolutions: DWORD = DeviceCapabilitiesW(
                (*(*PrintStructures).lpPrinterInfo).pPrinterName as LPCWSTR,
                (*(*PrintStructures).lpPrinterInfo).pPortName as LPCWSTR,
                DC_ENUMRESOLUTIONS as WORD,
                core::ptr::null_mut(),
                lpdm as *const DEVMODEW,
            );

            if num_resolutions != ((1 as u32).wrapping_neg() as DWORD) {
                let mut quality: HWND = GetDlgItem(hDlg, (cmb1 as i32));
                let mut resolutions: *mut LONG = core::ptr::null_mut::<LONG>();
                let mut buf: [WCHAR; 255] = [0; 255];
                let mut i: DWORD = 0;
                let mut dpiX: core::ffi::c_int = 0;
                let mut dpiY: core::ffi::c_int = 0;
                let mut printer: HDC = CreateDCW(
                    (*(*PrintStructures).lpPrinterInfo).pDriverName as LPCWSTR,
                    (*(*PrintStructures).lpPrinterInfo).pPrinterName as LPCWSTR,
                    core::ptr::null(),
                    lpdm as *const DEVMODEW,
                );

                resolutions = malloc(
                    (num_resolutions as size_t)
                        .wrapping_mul(core::mem::size_of::<LONG>() as size_t)
                        .wrapping_mul(2 as size_t),
                ) as *mut LONG;
                DeviceCapabilitiesW(
                    (*(*PrintStructures).lpPrinterInfo).pPrinterName as LPCWSTR,
                    (*(*PrintStructures).lpPrinterInfo).pPortName as LPCWSTR,
                    DC_ENUMRESOLUTIONS as WORD,
                    resolutions as LPWSTR,
                    lpdm as *const DEVMODEW,
                );

                dpiX = GetDeviceCaps(printer, (LOGPIXELSX as i32));
                dpiY = GetDeviceCaps(printer, (LOGPIXELSY as i32));
                DeleteDC(printer);

                SendMessageW(quality, CB_RESETCONTENT, 0, 0);
                i = 0;
                while i < num_resolutions.wrapping_mul(2) {
                    let mut is_default: BOOL = (FALSE as i32);
                    let mut index: LRESULT = 0;

                    if *resolutions.offset(i as isize)
                        == *resolutions.offset(i.wrapping_add(1) as isize)
                    {
                        if dpiX as LONG == *resolutions.offset(i as isize) {
                            is_default = (TRUE as i32);
                        }
                        swprintf(
                            core::ptr::addr_of_mut!(buf) as *mut wchar_t,
                            core::mem::size_of::<[WCHAR; 255]>() as size_t,
                            RUSTCONV_WSTR_A4BED7A491B3.as_ptr(),
                            *resolutions.offset(i as isize),
                        );
                    } else {
                        if dpiX as LONG == *resolutions.offset(i as isize)
                            && dpiY as LONG
                                == *resolutions.offset(i.wrapping_add(1) as isize)
                        {
                            is_default = (TRUE as i32);
                        }
                        swprintf(
                            core::ptr::addr_of_mut!(buf) as *mut wchar_t,
                            core::mem::size_of::<[WCHAR; 255]>() as size_t,
                            RUSTCONV_WSTR_ED7520D05496.as_ptr(),
                            *resolutions.offset(i as isize),
                            *resolutions.offset(i.wrapping_add(1) as isize),
                        );
                    }

                    index = SendMessageW(
                        quality,
                        CB_ADDSTRING,
                        0 as WPARAM,
                        core::ptr::addr_of_mut!(buf) as *mut WCHAR as LPARAM,
                    );

                    if is_default != 0 {
                        SendMessageW(quality, CB_SETCURSEL, index as WPARAM, 0);
                    }

                    SendMessageW(
                        quality,
                        CB_SETITEMDATA,
                        index as WPARAM,
                        MAKELONG!(
                            *resolutions.offset(i as isize),
                            *resolutions.offset(i.wrapping_add(1) as isize),
                        ) as LPARAM,
                    );
                    i = i.wrapping_add(2);
                }
                free(resolutions as *mut core::ffi::c_void);
            }
        }
    } else { /* PD_PRINTSETUP */
        let mut bPortrait: BOOL = ((*lpdm).__bindgen_anon_1.__bindgen_anon_1.dmOrientation as core::ffi::c_int
            == (DMORIENT_PORTRAIT as i32)) as core::ffi::c_int;

        PRINTDLG_SetUpPaperComboBoxW(
            hDlg,
            (cmb2 as i32),
            (*(*PrintStructures).lpPrinterInfo).pPrinterName as *const WCHAR,
            (*(*PrintStructures).lpPrinterInfo).pPortName as *const WCHAR,
            lpdm,
        );
        PRINTDLG_SetUpPaperComboBoxW(
            hDlg,
            (cmb3 as i32),
            (*(*PrintStructures).lpPrinterInfo).pPrinterName as *const WCHAR,
            (*(*PrintStructures).lpPrinterInfo).pPortName as *const WCHAR,
            lpdm,
        );
        CheckRadioButton(hDlg, (rad1 as i32), (rad2 as i32), if bPortrait != 0 { (rad1 as i32) } else { (rad2 as i32) });
        SendDlgItemMessageW(
            hDlg,
            (ico1 as i32),
            STM_SETIMAGE,
            (IMAGE_ICON) as WPARAM,
            (if bPortrait != 0 {
                (*PrintStructures).hPortraitIcon
            } else {
                (*PrintStructures).hLandscapeIcon
            }) as LPARAM,
        );
    }

    /* help button */
    if ((*lppd).Flags & PD_SHOWHELP) == 0 {
        /* hide if PD_SHOWHELP not specified */
        ShowWindow(GetDlgItem(hDlg, (pshHelp as i32)), (SW_HIDE as i32));
    }
    return (TRUE) as BOOL;
}

unsafe extern "C" fn check_printer_setup(mut hDlg: HWND) -> LRESULT {
    let mut needed: DWORD = 0;
    let mut num: DWORD = 0;
    let mut resourcestr: [WCHAR; 256] = [0; 256];
    let mut resultstr: [WCHAR; 256] = [0; 256];

    EnumPrintersW(
        PRINTER_ENUM_LOCAL as DWORD,
        ::core::ptr::null_mut::<WCHAR>(),
        2 as DWORD,
        ::core::ptr::null_mut::<BYTE>(),
        0 as DWORD,
        core::ptr::addr_of_mut!(needed),
        core::ptr::addr_of_mut!(num),
    );
    if needed == 0 as DWORD {
        EnumPrintersW(
            PRINTER_ENUM_CONNECTIONS as DWORD,
            ::core::ptr::null_mut::<WCHAR>(),
            2 as DWORD,
            ::core::ptr::null_mut::<BYTE>(),
            0 as DWORD,
            core::ptr::addr_of_mut!(needed),
            core::ptr::addr_of_mut!(num),
        );
    }
    if needed > 0 as DWORD {
        return TRUE as LRESULT;
    } else {
        LoadStringW(
            COMDLG32_hInstance,
            PD32_NO_DEVICES as UINT,
            core::ptr::addr_of_mut!(resultstr) as LPWSTR,
            255 as ::core::ffi::c_int,
        );
        LoadStringW(
            COMDLG32_hInstance,
            PD32_PRINT_TITLE as UINT,
            core::ptr::addr_of_mut!(resourcestr) as LPWSTR,
            255 as ::core::ffi::c_int,
        );
        MessageBoxW(
            hDlg,
            core::ptr::addr_of_mut!(resultstr) as *mut WCHAR as LPCWSTR,
            core::ptr::addr_of_mut!(resourcestr) as *mut WCHAR as LPCWSTR,
            (MB_OK | MB_ICONWARNING) as UINT,
        );
        return FALSE as LRESULT;
    }
}

unsafe extern "C" fn PRINTDLG_WMInitDialog(
    hDlg: HWND,
    PrintStructures: *mut PRINT_PTRA,
) -> LRESULT {
    let mut lppd: LPPRINTDLGA = (*PrintStructures).lpPrintDlg;
    let mut pdn: *mut DEVNAMES = core::ptr::null_mut();
    let mut pdm: *mut DEVMODEA = core::ptr::null_mut();
    let mut name: *mut ::core::ffi::c_char = core::ptr::null_mut();
    let mut comboID: UINT = (if ((*lppd).Flags & (PD_PRINTSETUP as DWORD)) != 0 {
        cmb1
    } else {
        cmb4
    }) as UINT;

    /* load Collate ICONs */
    /* We load these with LoadImage because they are not a standard
       size and we don't want them rescaled */
    (*PrintStructures).hCollateIcon = LoadImageA(
        COMDLG32_hInstance,
        b"PD32_COLLATE\0".as_ptr() as LPCSTR,
        IMAGE_ICON as UINT,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as UINT,
    ) as HICON;
    (*PrintStructures).hNoCollateIcon = LoadImageA(
        COMDLG32_hInstance,
        b"PD32_NOCOLLATE\0".as_ptr() as LPCSTR,
        IMAGE_ICON as UINT,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as UINT,
    ) as HICON;

    /* These can be done with LoadIcon */
    (*PrintStructures).hPortraitIcon = LoadIconA(
        COMDLG32_hInstance,
        b"PD32_PORTRAIT\0".as_ptr() as LPCSTR,
    ) as HICON;
    (*PrintStructures).hLandscapeIcon = LoadIconA(
        COMDLG32_hInstance,
        b"PD32_LANDSCAPE\0".as_ptr() as LPCSTR,
    ) as HICON;

    /* display the collate/no_collate icon */
    SendDlgItemMessageA(
        hDlg,
        (ico3 as i32),
        STM_SETIMAGE as UINT,
        IMAGE_ICON as WPARAM,
        (*PrintStructures).hNoCollateIcon as LPARAM,
    );

    if (*PrintStructures).hCollateIcon == (0 as HICON)
        || (*PrintStructures).hNoCollateIcon == (0 as HICON)
        || (*PrintStructures).hPortraitIcon == (0 as HICON)
        || (*PrintStructures).hLandscapeIcon == (0 as HICON)
    {
        ERR!("no icon in resource file\n");
        COMDLG32_SetCommDlgExtendedError(CDERR_LOADRESFAILURE as DWORD);
        EndDialog(hDlg, FALSE as INT_PTR);
    }

    /*
     * if lppd->Flags PD_SHOWHELP is specified, a HELPMESGSTRING message
     * must be registered and the Help button must be shown.
     */
    if ((*lppd).Flags & (PD_SHOWHELP as DWORD)) != 0 {
        (*PrintStructures).HelpMessageID =
            RegisterWindowMessageA((HELPMSGSTRINGA).as_ptr() as LPCSTR) as UINT;
        if (*PrintStructures).HelpMessageID == (0 as UINT) {
            COMDLG32_SetCommDlgExtendedError(CDERR_REGISTERMSGFAIL as DWORD);
            return FALSE as LRESULT;
        }
    } else {
        (*PrintStructures).HelpMessageID = 0 as UINT;
    }

    if ((*lppd).Flags & (PD_PRINTSETUP as DWORD)) == 0 {
        (*PrintStructures).hwndUpDown = CreateUpDownControl(
            (WS_CHILD | WS_VISIBLE | WS_BORDER
                | UDS_NOTHOUSANDS | UDS_ARROWKEYS
                | UDS_ALIGNRIGHT | UDS_SETBUDDYINT) as DWORD,
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
            hDlg,
            UPDOWN_ID as ::core::ffi::c_int,
            COMDLG32_hInstance,
            GetDlgItem(hDlg, (edt3 as i32)),
            MAX_COPIES as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
        );
    }

    /* FIXME: I allow more freedom than either Win95 or WinNT,
     *        which do not agree on what errors should be thrown or not
     *        in case nToPage or nFromPage is out-of-range.
     */
    if (*lppd).nMaxPage < (*lppd).nMinPage {
        (*lppd).nMaxPage = (*lppd).nMinPage;
    }
    if (*lppd).nMinPage == (*lppd).nMaxPage {
        (*lppd).Flags |= PD_NOPAGENUMS as DWORD;
    }
    if (*lppd).nToPage < (*lppd).nMinPage {
        (*lppd).nToPage = (*lppd).nMinPage;
    }
    if (*lppd).nToPage > (*lppd).nMaxPage {
        (*lppd).nToPage = (*lppd).nMaxPage;
    }
    if (*lppd).nFromPage < (*lppd).nMinPage {
        (*lppd).nFromPage = (*lppd).nMinPage;
    }
    if (*lppd).nFromPage > (*lppd).nMaxPage {
        (*lppd).nFromPage = (*lppd).nMaxPage;
    }

    /* if we have the combo box, fill it */
    if !GetDlgItem(hDlg, comboID as ::core::ffi::c_int).is_null() {
        /* Fill Combobox
         */
        pdn = GlobalLock((*lppd).hDevNames) as *mut DEVNAMES;
        pdm = GlobalLock((*lppd).hDevMode) as *mut DEVMODEA;
        if !pdn.is_null() {
            name = (pdn as *mut ::core::ffi::c_char)
                .offset((*pdn).wDeviceOffset as ::core::ffi::c_int as isize);
        } else if !pdm.is_null() {
            name = core::ptr::addr_of_mut!((*pdm).dmDeviceName) as *mut ::core::ffi::c_char;
        }
        PRINTDLG_SetUpPrinterListComboA(hDlg, comboID, name as LPCSTR);
        if !pdm.is_null() {
            GlobalUnlock((*lppd).hDevMode);
        }
        if !pdn.is_null() {
            GlobalUnlock((*lppd).hDevNames);
        }

        /* Now find selected printer and update rest of dlg */
        name = malloc(256 as size_t) as *mut ::core::ffi::c_char;
        if GetDlgItemTextA(
            hDlg,
            comboID as ::core::ffi::c_int,
            name as LPSTR,
            255 as ::core::ffi::c_int,
        ) != 0
        {
            PRINTDLG_ChangePrinterA(hDlg, name, PrintStructures);
        }
        free(name as *mut ::core::ffi::c_void);
    } else {
        /* else use default printer */
        let mut name: [::core::ffi::c_char; 200 as usize] =
            [0; 200 as usize];
        let mut dwBufLen: DWORD = ARRAY_SIZE!(name) as DWORD;
        let mut ret: BOOL = GetDefaultPrinterA(
            core::ptr::addr_of_mut!(name) as LPSTR,
            core::ptr::addr_of_mut!(dwBufLen),
        ) as BOOL;

        if ret != 0 {
            PRINTDLG_ChangePrinterA(
                hDlg,
                core::ptr::addr_of_mut!(name) as *mut ::core::ffi::c_char,
                PrintStructures,
            );
        } else {
            FIXME!("No default printer found, expect problems!\n");
        }
    }
    return TRUE as LRESULT;
}

unsafe extern "C" fn PRINTDLG_WMInitDialogW(mut hDlg: HWND, mut PrintStructures: *mut PRINT_PTRW) -> LRESULT {
    let mut lppd: LPPRINTDLGW = (*PrintStructures).lpPrintDlg;
    let mut pdn: *mut DEVNAMES = core::ptr::null_mut();
    let mut pdm: *mut DEVMODEW = core::ptr::null_mut();
    let mut name: *mut WCHAR = core::ptr::null_mut();
    let mut comboID: UINT = (if (*lppd).Flags & PD_PRINTSETUP != 0 { cmb1 } else { cmb4 }) as UINT;

    /* load Collate ICONs */
    /* We load these with LoadImage because they are not a standard
       size and we don't want them rescaled */
    (*PrintStructures).hCollateIcon = LoadImageW(
        COMDLG32_hInstance,
        RUSTCONV_WSTR_2859CDE1E97F.as_ptr(),
        IMAGE_ICON,
        0,
        0,
        0,
    ) as HICON;
    (*PrintStructures).hNoCollateIcon = LoadImageW(
        COMDLG32_hInstance,
        RUSTCONV_WSTR_2E5A264A62BB.as_ptr(),
        IMAGE_ICON,
        0,
        0,
        0,
    ) as HICON;

    /* These can be done with LoadIcon */
    (*PrintStructures).hPortraitIcon = LoadIconW(COMDLG32_hInstance, RUSTCONV_WSTR_B096795350BB.as_ptr());
    (*PrintStructures).hLandscapeIcon = LoadIconW(COMDLG32_hInstance, RUSTCONV_WSTR_80657323397A.as_ptr());

    /* display the collate/no_collate icon */
    SendDlgItemMessageW(
        hDlg,
        (ico3 as i32),
        STM_SETIMAGE,
        (IMAGE_ICON) as WPARAM,
        (*PrintStructures).hNoCollateIcon as LPARAM,
    );

    if (*PrintStructures).hCollateIcon == core::ptr::null_mut()
        || (*PrintStructures).hNoCollateIcon == core::ptr::null_mut()
        || (*PrintStructures).hPortraitIcon == core::ptr::null_mut()
        || (*PrintStructures).hLandscapeIcon == core::ptr::null_mut()
    {
        ERR!("no icon in resource file\n");
        COMDLG32_SetCommDlgExtendedError(CDERR_LOADRESFAILURE);
        EndDialog(hDlg, (FALSE) as INT_PTR);
    }

    /*
     * if lppd->Flags PD_SHOWHELP is specified, a HELPMESGSTRING message
     * must be registered and the Help button must be shown.
     */
    if (*lppd).Flags & PD_SHOWHELP != 0 {
        (*PrintStructures).HelpMessageID = RegisterWindowMessageW((HELPMSGSTRINGW).as_ptr());
        if (*PrintStructures).HelpMessageID == 0 {
            COMDLG32_SetCommDlgExtendedError(CDERR_REGISTERMSGFAIL);
            return (FALSE) as LRESULT;
        }
    } else {
        (*PrintStructures).HelpMessageID = 0;
    }

    if !((*lppd).Flags & PD_PRINTSETUP != 0) {
        (*PrintStructures).hwndUpDown = CreateUpDownControl(
            WS_CHILD
                | WS_VISIBLE
                | WS_BORDER
                | UDS_NOTHOUSANDS
                | UDS_ARROWKEYS
                | UDS_ALIGNRIGHT
                | UDS_SETBUDDYINT,
            0,
            0,
            0,
            0,
            hDlg,
            UPDOWN_ID,
            COMDLG32_hInstance,
            GetDlgItem(hDlg, (edt3 as i32)),
            MAX_COPIES,
            1,
            1,
        );
    }

    /* FIXME: I allow more freedom than either Win95 or WinNT,
     *        which do not agree to what errors should be thrown or not
     *        in case nToPage or nFromPage is out-of-range.
     */
    if ((*lppd).nMaxPage as i32) < (*lppd).nMinPage as i32 {
        (*lppd).nMaxPage = (*lppd).nMinPage;
    }
    if (*lppd).nMinPage as i32 == (*lppd).nMaxPage as i32 {
        (*lppd).Flags |= PD_NOPAGENUMS;
    }
    if ((*lppd).nToPage as i32) < (*lppd).nMinPage as i32 {
        (*lppd).nToPage = (*lppd).nMinPage;
    }
    if (*lppd).nToPage as i32 > (*lppd).nMaxPage as i32 {
        (*lppd).nToPage = (*lppd).nMaxPage;
    }
    if ((*lppd).nFromPage as i32) < (*lppd).nMinPage as i32 {
        (*lppd).nFromPage = (*lppd).nMinPage;
    }
    if (*lppd).nFromPage as i32 > (*lppd).nMaxPage as i32 {
        (*lppd).nFromPage = (*lppd).nMaxPage;
    }

    /* if we have the combo box, fill it */
    if !GetDlgItem(hDlg, comboID as i32).is_null() {
        /* Fill Combobox
         */
        pdn = GlobalLock((*lppd).hDevNames) as *mut DEVNAMES;
        pdm = GlobalLock((*lppd).hDevMode) as *mut DEVMODEW;
        if !pdn.is_null() {
            name = (pdn as *mut WCHAR).offset((*pdn).wDeviceOffset as isize);
        } else if !pdm.is_null() {
            name = core::ptr::addr_of_mut!((*pdm).dmDeviceName) as *mut WCHAR;
        }
        PRINTDLG_SetUpPrinterListComboW(hDlg, comboID, name as LPCWSTR);
        if !pdm.is_null() {
            GlobalUnlock((*lppd).hDevMode);
        }
        if !pdn.is_null() {
            GlobalUnlock((*lppd).hDevNames);
        }

        /* Now find selected printer and update rest of dlg */
        /* ansi is ok here */
        name = malloc((256 as usize) * core::mem::size_of::<WCHAR>()) as *mut WCHAR;
        if GetDlgItemTextW(hDlg, comboID as i32, name as LPWSTR, 255) != 0 {
            PRINTDLG_ChangePrinterW(hDlg, name, PrintStructures);
        }
        free(name as *mut core::ffi::c_void);
    } else {
        /* else use default printer */
        let mut name: [WCHAR; 200] = [0; 200];
        let mut dwBufLen: DWORD = ARRAY_SIZE!(name) as DWORD;
        let mut ret: BOOL = GetDefaultPrinterW(
            core::ptr::addr_of_mut!(name) as LPWSTR,
            core::ptr::addr_of_mut!(dwBufLen),
        ) as BOOL;

        if ret != 0 {
            PRINTDLG_ChangePrinterW(hDlg, core::ptr::addr_of_mut!(name) as *mut WCHAR, PrintStructures);
        } else {
            FIXME!("No default printer found, expect problems!\n");
        }
    }
    return (TRUE) as LRESULT;
}

unsafe extern "C" fn PRINTDLG_WMCommandA(
    hDlg: HWND,
    wParam: WPARAM,
    PrintStructures: *mut PRINT_PTRA,
) -> LRESULT {
    let lppd: LPPRINTDLGA = (*PrintStructures).lpPrintDlg;
    let PrinterComboID: UINT =
        (if (*lppd).Flags & PD_PRINTSETUP != 0 { cmb1 } else { cmb4 }) as UINT;
    let lpdm: LPDEVMODEA = (*PrintStructures).lpDevMode;
    // block == 1 selects the cmb4 body (reached by fall-through from cmb1 or directly)
    let mut block: u8 = 0;

    match (LOWORD!(wParam)) as u32 {
        IDOK => {
            TRACE!(" OK button was hit\n");
            if PRINTDLG_UpdatePrintDlgA(hDlg, PrintStructures) == 0 {
                FIXME!("Update printdlg was not successful!\n");
                return (FALSE) as LRESULT;
            }
            EndDialog(hDlg, (TRUE) as INT_PTR);
            return (TRUE) as LRESULT;
        }
        IDCANCEL => {
            TRACE!(" CANCEL button was hit\n");
            EndDialog(hDlg, (FALSE) as INT_PTR);
            return (FALSE) as LRESULT;
        }
        pshHelp => {
            TRACE!(" HELP button was hit\n");
            SendMessageA(
                (*lppd).hwndOwner,
                (*PrintStructures).HelpMessageID,
                hDlg as WPARAM,
                lppd as LPARAM,
            );
        }
        chx2 => {
            if IsDlgButtonChecked(hDlg, (chx2 as i32)) == BST_CHECKED {
                SendDlgItemMessageA(
                    hDlg,
                    (ico3 as i32),
                    STM_SETIMAGE,
                    (IMAGE_ICON) as WPARAM,
                    (*PrintStructures).hCollateIcon as LPARAM,
                );
            } else {
                SendDlgItemMessageA(
                    hDlg,
                    (ico3 as i32),
                    STM_SETIMAGE,
                    (IMAGE_ICON) as WPARAM,
                    (*PrintStructures).hNoCollateIcon as LPARAM,
                );
            }
        }
        edt1 | edt2 => {
            if HIWORD!(wParam) == (EN_CHANGE as u16) {
                let mut nToPage: WORD;
                let mut nFromPage: WORD;
                nFromPage = GetDlgItemInt(
                    hDlg,
                    (edt1 as i32),
                    core::ptr::null_mut::<BOOL>(),
                    (FALSE) as BOOL,
                ) as WORD;
                nToPage = GetDlgItemInt(
                    hDlg,
                    (edt2 as i32),
                    core::ptr::null_mut::<BOOL>(),
                    (FALSE) as BOOL,
                ) as WORD;
                if nFromPage != (*lppd).nFromPage || nToPage != (*lppd).nToPage {
                    CheckRadioButton(hDlg, (rad1 as i32), (rad3 as i32), (rad3 as i32));
                }
            }
        }
        edt3 => {
            if HIWORD!(wParam) == (EN_CHANGE as u16) {
                let copies: INT = GetDlgItemInt(
                    hDlg,
                    (edt3 as i32),
                    core::ptr::null_mut::<BOOL>(),
                    (FALSE) as BOOL,
                ) as INT;
                if copies <= 1 {
                    EnableWindow(GetDlgItem(hDlg, (chx2 as i32)), (FALSE) as BOOL);
                } else {
                    EnableWindow(GetDlgItem(hDlg, (chx2 as i32)), (TRUE) as BOOL);
                }
            }
        }
        psh1 | psh2 => {
            let mut hPrinter: HANDLE = core::ptr::null_mut::<core::ffi::c_void>();
            let mut PrinterName: [core::ffi::c_char; 256] =
                [0; 256];

            GetDlgItemTextA(
                hDlg,
                PrinterComboID as INT,
                PrinterName.as_mut_ptr() as LPSTR,
                255,
            );
            if OpenPrinterA(
                PrinterName.as_mut_ptr() as LPSTR,
                core::ptr::addr_of_mut!(hPrinter),
                core::ptr::null_mut(),
            ) == 0
            {
                FIXME!("Call to OpenPrinter did not succeed!\n");
            } else {
                DocumentPropertiesA(
                    hDlg,
                    hPrinter,
                    PrinterName.as_mut_ptr() as LPSTR,
                    (*PrintStructures).lpDevMode,
                    (*PrintStructures).lpDevMode,
                    (DM_IN_BUFFER | DM_OUT_BUFFER | DM_IN_PROMPT)
                        as DWORD,
                );
                ClosePrinter(hPrinter);
            }
        }
        rad1 => {
            if (*lppd).Flags & PD_PRINTSETUP != 0 {
                (*lpdm).__bindgen_anon_1.__bindgen_anon_1.dmOrientation = (DMORIENT_PORTRAIT as i16);
                SendDlgItemMessageA(
                    hDlg,
                    (ico1 as i32),
                    STM_SETIMAGE,
                    (IMAGE_ICON) as WPARAM,
                    (*PrintStructures).hPortraitIcon as LPARAM,
                );
            }
        }
        rad2 => {
            if (*lppd).Flags & PD_PRINTSETUP != 0 {
                (*lpdm).__bindgen_anon_1.__bindgen_anon_1.dmOrientation = (DMORIENT_LANDSCAPE as i16);
                SendDlgItemMessageA(
                    hDlg,
                    (ico1 as i32),
                    STM_SETIMAGE,
                    (IMAGE_ICON) as WPARAM,
                    (*PrintStructures).hLandscapeIcon as LPARAM,
                );
            }
        }
        cmb1 => {
            // FALLTHROUGH into cmb4 when the combo id matches
            if PrinterComboID != (LOWORD!(wParam) as UINT) {
                // break
            } else {
                block = 1;
            }
        }
        cmb4 => {
            block = 1;
        }
        cmb2 => {
            let Sel: DWORD = SendDlgItemMessageA(
                hDlg,
                (cmb2 as i32),
                CB_GETCURSEL,
                0,
                0,
            ) as DWORD;
            if Sel != (CB_ERR) as u32 {
                (*lpdm).__bindgen_anon_1.__bindgen_anon_1.dmPaperSize = SendDlgItemMessageA(
                    hDlg,
                    (cmb2 as i32),
                    CB_GETITEMDATA,
                    Sel as WPARAM,
                    0,
                ) as i16;
                GetDlgItemTextA(
                    hDlg,
                    (cmb2 as i32),
                    (*lpdm).dmFormName.as_mut_ptr() as LPSTR,
                    (CCHFORMNAME as i32),
                );
            }
        }
        cmb3 => {
            let Sel_0: DWORD = SendDlgItemMessageA(
                hDlg,
                (cmb3 as i32),
                CB_GETCURSEL,
                0,
                0,
            ) as DWORD;
            if Sel_0 != (CB_ERR) as u32 {
                (*lpdm).__bindgen_anon_1.__bindgen_anon_1.dmDefaultSource = SendDlgItemMessageA(
                    hDlg,
                    (cmb3 as i32),
                    CB_GETITEMDATA,
                    Sel_0 as WPARAM,
                    0,
                ) as i16;
            }
        }
        _ => {}
    }

    if block == 1 {
        // cmb4 body (printer combobox)
        if HIWORD!(wParam) == (CBN_SELCHANGE as u16) {
            let mut PrinterName_0: *mut core::ffi::c_char = core::ptr::null_mut();
            let index: INT = SendDlgItemMessageA(
                hDlg,
                LOWORD!(wParam) as INT,
                CB_GETCURSEL,
                0,
                0,
            ) as INT;
            let length: INT = SendDlgItemMessageA(
                hDlg,
                LOWORD!(wParam) as INT,
                CB_GETLBTEXTLEN,
                index as WPARAM,
                0,
            ) as INT;
            PrinterName_0 =
                malloc((length + 1) as usize) as *mut core::ffi::c_char;
            SendDlgItemMessageA(
                hDlg,
                LOWORD!(wParam) as INT,
                CB_GETLBTEXT,
                index as WPARAM,
                PrinterName_0 as LPARAM,
            );
            PRINTDLG_ChangePrinterA(hDlg, PrinterName_0, PrintStructures);
            free(PrinterName_0 as *mut core::ffi::c_void);
        }
    }

    if (*lppd).Flags & PD_PRINTSETUP != 0 {
        match (LOWORD!(wParam)) as u32 {
            rad1 | rad2 => {
                if IsDlgButtonChecked(hDlg, (rad1 as i32)) == BST_CHECKED {
                    if (*lpdm).__bindgen_anon_1.__bindgen_anon_1.dmOrientation != (DMORIENT_PORTRAIT as i16) {
                        (*lpdm).__bindgen_anon_1.__bindgen_anon_1.dmOrientation = (DMORIENT_PORTRAIT as i16);
                        SendDlgItemMessageA(
                            hDlg,
                            (stc10 as i32),
                            STM_SETIMAGE,
                            (IMAGE_ICON) as WPARAM,
                            (*PrintStructures).hPortraitIcon as LPARAM,
                        );
                        SendDlgItemMessageA(
                            hDlg,
                            (ico1 as i32),
                            STM_SETIMAGE,
                            (IMAGE_ICON) as WPARAM,
                            (*PrintStructures).hPortraitIcon as LPARAM,
                        );
                    }
                } else {
                    if (*lpdm).__bindgen_anon_1.__bindgen_anon_1.dmOrientation != (DMORIENT_LANDSCAPE as i16) {
                        (*lpdm).__bindgen_anon_1.__bindgen_anon_1.dmOrientation = (DMORIENT_LANDSCAPE as i16);
                        SendDlgItemMessageA(
                            hDlg,
                            (stc10 as i32),
                            STM_SETIMAGE,
                            (IMAGE_ICON) as WPARAM,
                            (*PrintStructures).hLandscapeIcon as LPARAM,
                        );
                        SendDlgItemMessageA(
                            hDlg,
                            (ico1 as i32),
                            STM_SETIMAGE,
                            (IMAGE_ICON) as WPARAM,
                            (*PrintStructures).hLandscapeIcon as LPARAM,
                        );
                    }
                }
            }
            _ => {}
        }
    }
    return (FALSE) as LRESULT;
}

unsafe extern "C" fn PRINTDLG_WMCommandW(
    hDlg: HWND,
    wParam: WPARAM,
    PrintStructures: *mut PRINT_PTRW,
) -> LRESULT {
    let lppd: LPPRINTDLGW = (*PrintStructures).lpPrintDlg;
    let mut PrinterComboID: UINT = (if ((*lppd).Flags & PD_PRINTSETUP) != 0 {
        cmb1
    } else {
        cmb4
    }) as UINT;
    let lpdm: LPDEVMODEW = (*PrintStructures).lpDevMode;
    let mut do_cmb4: bool = false;
    match (LOWORD!(wParam) as ::core::ffi::c_int) as u32 {
        IDOK => {
            TRACE!(" OK button was hit\n");
            if PRINTDLG_UpdatePrintDlgW(hDlg, PrintStructures) == 0 {
                FIXME!("Update printdlg was not successful!\n");
                return FALSE as LRESULT;
            }
            EndDialog(hDlg, TRUE as INT_PTR);
            return TRUE as LRESULT;
        }
        IDCANCEL => {
            TRACE!(" CANCEL button was hit\n");
            EndDialog(hDlg, FALSE as INT_PTR);
            return FALSE as LRESULT;
        }
        pshHelp => {
            TRACE!(" HELP button was hit\n");
            SendMessageW(
                (*lppd).hwndOwner,
                (*PrintStructures).HelpMessageID,
                hDlg as WPARAM,
                lppd as LPARAM,
            );
        }
        chx2 => {
            if IsDlgButtonChecked(hDlg, (chx2 as i32)) == BST_CHECKED as UINT {
                SendDlgItemMessageW(
                    hDlg,
                    (ico3 as i32),
                    STM_SETIMAGE as UINT,
                    IMAGE_ICON as WPARAM,
                    (*PrintStructures).hCollateIcon as LPARAM,
                );
            } else {
                SendDlgItemMessageW(
                    hDlg,
                    (ico3 as i32),
                    STM_SETIMAGE as UINT,
                    IMAGE_ICON as WPARAM,
                    (*PrintStructures).hNoCollateIcon as LPARAM,
                );
            }
        }
        edt1 | edt2 => {
            if (HIWORD!(wParam) as ::core::ffi::c_int) == (EN_CHANGE as i32) {
                let mut nToPage: WORD = 0;
                let mut nFromPage: WORD = 0;
                nFromPage = GetDlgItemInt(
                    hDlg,
                    (edt1 as i32),
                    ::core::ptr::null_mut::<BOOL>(),
                    (FALSE) as BOOL,
                ) as WORD;
                nToPage = GetDlgItemInt(
                    hDlg,
                    (edt2 as i32),
                    ::core::ptr::null_mut::<BOOL>(),
                    (FALSE) as BOOL,
                ) as WORD;
                if (nFromPage as ::core::ffi::c_int) != ((*lppd).nFromPage as ::core::ffi::c_int)
                    || (nToPage as ::core::ffi::c_int) != ((*lppd).nToPage as ::core::ffi::c_int)
                {
                    CheckRadioButton(hDlg, (rad1 as i32), (rad3 as i32), (rad3 as i32));
                }
            }
        }
        edt3 => {
            if (HIWORD!(wParam) as ::core::ffi::c_int) == (EN_CHANGE as i32) {
                let copies: INT = GetDlgItemInt(
                    hDlg,
                    (edt3 as i32),
                    ::core::ptr::null_mut::<BOOL>(),
                    (FALSE) as BOOL,
                ) as INT;
                if copies <= 1 {
                    EnableWindow(
                        GetDlgItem(hDlg, (chx2 as i32)),
                        FALSE as BOOL,
                    );
                } else {
                    EnableWindow(
                        GetDlgItem(hDlg, (chx2 as i32)),
                        TRUE as BOOL,
                    );
                }
            }
        }
        psh1 | psh2 => {
            let mut hPrinter: HANDLE = ::core::ptr::null_mut::<::core::ffi::c_void>();
            let mut PrinterName: [WCHAR; 256] =
                [0; 256];
            'psh: {
                if GetDlgItemTextW(
                    hDlg,
                    PrinterComboID as ::core::ffi::c_int,
                    core::ptr::addr_of_mut!(PrinterName) as LPWSTR,
                    255,
                ) == 0
                {
                    break 'psh;
                }
                if OpenPrinterW(
                    core::ptr::addr_of_mut!(PrinterName) as LPWSTR,
                    core::ptr::addr_of_mut!(hPrinter),
                    ::core::ptr::null_mut::<_PRINTER_DEFAULTSW>(),
                ) == 0
                {
                    FIXME!(" Call to OpenPrinter did not succeed!\n");
                } else {
                    DocumentPropertiesW(
                        hDlg,
                        hPrinter,
                        core::ptr::addr_of_mut!(PrinterName) as LPWSTR,
                        (*PrintStructures).lpDevMode,
                        (*PrintStructures).lpDevMode,
                        (DM_IN_BUFFER | DM_OUT_BUFFER | DM_IN_PROMPT)
                            as DWORD,
                    );
                    ClosePrinter(hPrinter);
                }
            }
        }
        rad1 => {
            if ((*lppd).Flags & PD_PRINTSETUP) != 0 {
                (*lpdm).__bindgen_anon_1.__bindgen_anon_1.dmOrientation =
                    DMORIENT_PORTRAIT as ::core::ffi::c_short;
                SendDlgItemMessageW(
                    hDlg,
                    (ico1 as i32),
                    STM_SETIMAGE as UINT,
                    IMAGE_ICON as WPARAM,
                    (*PrintStructures).hPortraitIcon as LPARAM,
                );
            }
        }
        rad2 => {
            if ((*lppd).Flags & PD_PRINTSETUP) != 0 {
                (*lpdm).__bindgen_anon_1.__bindgen_anon_1.dmOrientation =
                    DMORIENT_LANDSCAPE as ::core::ffi::c_short;
                SendDlgItemMessageW(
                    hDlg,
                    (ico1 as i32),
                    STM_SETIMAGE as UINT,
                    IMAGE_ICON as WPARAM,
                    (*PrintStructures).hLandscapeIcon as LPARAM,
                );
            }
        }
        cmb1 => {
            if PrinterComboID == (LOWORD!(wParam) as UINT) {
                do_cmb4 = true;
            }
        }
        cmb4 => {
            do_cmb4 = true;
        }
        cmb2 => {
            let Sel: DWORD = SendDlgItemMessageW(
                hDlg,
                (cmb2 as i32),
                CB_GETCURSEL as UINT,
                0 as WPARAM,
                0 as LPARAM,
            ) as DWORD;
            if Sel != CB_ERR as DWORD {
                (*lpdm).__bindgen_anon_1.__bindgen_anon_1.dmPaperSize = SendDlgItemMessageW(
                    hDlg,
                    (cmb2 as i32),
                    CB_GETITEMDATA as UINT,
                    Sel as WPARAM,
                    0 as LPARAM,
                ) as ::core::ffi::c_short;
                GetDlgItemTextW(
                    hDlg,
                    (cmb2 as i32),
                    core::ptr::addr_of_mut!((*lpdm).dmFormName) as LPWSTR,
                    (CCHFORMNAME as i32),
                );
            }
        }
        cmb3 => {
            let Sel_0: DWORD = SendDlgItemMessageW(
                hDlg,
                (cmb3 as i32),
                CB_GETCURSEL as UINT,
                0 as WPARAM,
                0 as LPARAM,
            ) as DWORD;
            if Sel_0 != CB_ERR as DWORD {
                (*lpdm).__bindgen_anon_1.__bindgen_anon_1.dmDefaultSource = SendDlgItemMessageW(
                    hDlg,
                    (cmb3 as i32),
                    CB_GETITEMDATA as UINT,
                    Sel_0 as WPARAM,
                    0 as LPARAM,
                ) as ::core::ffi::c_short;
            }
        }
        _ => {}
    }
    if do_cmb4 {
        if (HIWORD!(wParam) as ::core::ffi::c_int) == (CBN_SELCHANGE as i32) {
            let mut PrinterName: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
            let index: INT = SendDlgItemMessageW(
                hDlg,
                LOWORD!(wParam) as ::core::ffi::c_int,
                CB_GETCURSEL as UINT,
                0 as WPARAM,
                0 as LPARAM,
            ) as INT;
            let length: INT = SendDlgItemMessageW(
                hDlg,
                LOWORD!(wParam) as ::core::ffi::c_int,
                CB_GETLBTEXTLEN as UINT,
                index as WPARAM,
                0 as LPARAM,
            ) as INT;
            PrinterName = malloc(
                (core::mem::size_of::<WCHAR>() as size_t)
                    .wrapping_mul((length + 1) as size_t),
            ) as *mut WCHAR;
            SendDlgItemMessageW(
                hDlg,
                LOWORD!(wParam) as ::core::ffi::c_int,
                CB_GETLBTEXT as UINT,
                index as WPARAM,
                PrinterName as LPARAM,
            );
            PRINTDLG_ChangePrinterW(hDlg, PrinterName, PrintStructures);
            free(PrinterName as *mut ::core::ffi::c_void);
        }
    }
    if ((*lppd).Flags & PD_PRINTSETUP) != 0 {
        match (LOWORD!(wParam) as ::core::ffi::c_int) as u32 {
            rad1 | rad2 => {
                if IsDlgButtonChecked(hDlg, (rad1 as i32)) == BST_CHECKED as UINT {
                    if (*lpdm).__bindgen_anon_1.__bindgen_anon_1.dmOrientation
                        as ::core::ffi::c_int
                        != (DMORIENT_PORTRAIT as i32)
                    {
                        (*lpdm).__bindgen_anon_1.__bindgen_anon_1.dmOrientation =
                            DMORIENT_PORTRAIT as ::core::ffi::c_short;
                        SendDlgItemMessageW(
                            hDlg,
                            (stc10 as i32),
                            STM_SETIMAGE as UINT,
                            IMAGE_ICON as WPARAM,
                            (*PrintStructures).hPortraitIcon as LPARAM,
                        );
                        SendDlgItemMessageW(
                            hDlg,
                            (ico1 as i32),
                            STM_SETIMAGE as UINT,
                            IMAGE_ICON as WPARAM,
                            (*PrintStructures).hPortraitIcon as LPARAM,
                        );
                    }
                } else {
                    if (*lpdm).__bindgen_anon_1.__bindgen_anon_1.dmOrientation
                        as ::core::ffi::c_int
                        != (DMORIENT_LANDSCAPE as i32)
                    {
                        (*lpdm).__bindgen_anon_1.__bindgen_anon_1.dmOrientation =
                            DMORIENT_LANDSCAPE as ::core::ffi::c_short;
                        SendDlgItemMessageW(
                            hDlg,
                            (stc10 as i32),
                            STM_SETIMAGE as UINT,
                            IMAGE_ICON as WPARAM,
                            (*PrintStructures).hLandscapeIcon as LPARAM,
                        );
                        SendDlgItemMessageW(
                            hDlg,
                            (ico1 as i32),
                            STM_SETIMAGE as UINT,
                            IMAGE_ICON as WPARAM,
                            (*PrintStructures).hLandscapeIcon as LPARAM,
                        );
                    }
                }
            }
            _ => {}
        }
    }
    return FALSE as LRESULT;
}

unsafe extern "system" fn PrintDlgProcA(
    mut hDlg: HWND,
    mut uMsg: UINT,
    mut wParam: WPARAM,
    mut lParam: LPARAM,
) -> INT_PTR {
    let mut PrintStructures: *mut PRINT_PTRA = core::ptr::null_mut();
    let mut res: INT_PTR = FALSE as INT_PTR;

    if uMsg != WM_INITDIALOG {
        PrintStructures = GetPropW(hDlg, core::ptr::addr_of!(printdlg_prop) as LPCWSTR) as *mut PRINT_PTRA;
        if PrintStructures.is_null() {
            return (FALSE) as INT_PTR;
        }
    } else {
        PrintStructures = lParam as *mut PRINT_PTRA;
        SetPropW(
            hDlg,
            core::ptr::addr_of!(printdlg_prop) as LPCWSTR,
            PrintStructures as HANDLE,
        );
        if check_printer_setup(hDlg) == 0 {
            EndDialog(hDlg, (FALSE) as INT_PTR);
            return (FALSE) as INT_PTR;
        }
        res = PRINTDLG_WMInitDialog(hDlg, PrintStructures) as INT_PTR;

        if ((*(*PrintStructures).lpPrintDlg).Flags & PD_ENABLEPRINTHOOK) != 0 {
            res = (*(*PrintStructures).lpPrintDlg)
                .lpfnPrintHook
                .unwrap_unchecked()(
                hDlg,
                uMsg,
                wParam,
                (*PrintStructures).lpPrintDlg as LPARAM,
            ) as INT_PTR;
        }
        return res;
    }

    if ((*(*PrintStructures).lpPrintDlg).Flags & PD_ENABLEPRINTHOOK) != 0 {
        res = (*(*PrintStructures).lpPrintDlg)
            .lpfnPrintHook
            .unwrap_unchecked()(hDlg, uMsg, wParam, lParam)
            as INT_PTR;
        if res != 0 {
            return res;
        }
    }

    match uMsg {
        WM_COMMAND => {
            return PRINTDLG_WMCommandA(hDlg, wParam, PrintStructures) as INT_PTR;
        }
        WM_DESTROY => {
            DestroyIcon((*PrintStructures).hCollateIcon);
            DestroyIcon((*PrintStructures).hNoCollateIcon);
            DestroyIcon((*PrintStructures).hPortraitIcon);
            DestroyIcon((*PrintStructures).hLandscapeIcon);
            if !(*PrintStructures).hwndUpDown.is_null() {
                DestroyWindow((*PrintStructures).hwndUpDown);
            }
            return (FALSE) as INT_PTR;
        }
        _ => {}
    }

    return res;
}

unsafe extern "system" fn PrintDlgProcW(
    hDlg: HWND,
    uMsg: UINT,
    wParam: WPARAM,
    lParam: LPARAM,
) -> INT_PTR {
    let mut PrintStructures: *mut PRINT_PTRW = core::ptr::null_mut();
    let mut res: INT_PTR = FALSE as INT_PTR;

    if uMsg != WM_INITDIALOG {
        PrintStructures = GetPropW(hDlg, core::ptr::addr_of!(printdlg_prop) as LPCWSTR) as *mut PRINT_PTRW;
        if PrintStructures.is_null() {
            return (FALSE) as INT_PTR;
        }
    } else {
        PrintStructures = lParam as *mut PRINT_PTRW;
        SetPropW(hDlg, core::ptr::addr_of!(printdlg_prop) as LPCWSTR, PrintStructures as HANDLE);
        if check_printer_setup(hDlg) == 0 {
            EndDialog(hDlg, (FALSE) as INT_PTR);
            return (FALSE) as INT_PTR;
        }
        res = PRINTDLG_WMInitDialogW(hDlg, PrintStructures) as INT_PTR;

        if (*(*PrintStructures).lpPrintDlg).Flags & PD_ENABLEPRINTHOOK != 0 {
            res = (*(*PrintStructures).lpPrintDlg)
                .lpfnPrintHook
                .unwrap_unchecked()(
                hDlg,
                uMsg,
                wParam,
                (*PrintStructures).lpPrintDlg as LPARAM,
            ) as INT_PTR;
        }
        return res;
    }

    if (*(*PrintStructures).lpPrintDlg).Flags & PD_ENABLEPRINTHOOK != 0 {
        res = (*(*PrintStructures).lpPrintDlg)
            .lpfnPrintHook
            .unwrap_unchecked()(hDlg, uMsg, wParam, lParam)
            as INT_PTR;
        if res != 0 {
            return res;
        }
    }

    match uMsg {
        WM_COMMAND => {
            return PRINTDLG_WMCommandW(hDlg, wParam, PrintStructures) as INT_PTR;
        }
        WM_DESTROY => {
            DestroyIcon((*PrintStructures).hCollateIcon);
            DestroyIcon((*PrintStructures).hNoCollateIcon);
            DestroyIcon((*PrintStructures).hPortraitIcon);
            DestroyIcon((*PrintStructures).hLandscapeIcon);
            if !(*PrintStructures).hwndUpDown.is_null() {
                DestroyWindow((*PrintStructures).hwndUpDown);
            }
            return (FALSE) as INT_PTR;
        }
        _ => {}
    }
    return res;
}

unsafe extern "C" fn PRINTDLG_GetDlgTemplateA(lppd: *const PRINTDLGA) -> HGLOBAL {
    let mut hResInfo: HRSRC = core::ptr::null_mut();
    let mut hDlgTmpl: HGLOBAL = core::ptr::null_mut();
    if ((*lppd).Flags & (PD_PRINTSETUP as DWORD)) != 0 {
        if ((*lppd).Flags & (PD_ENABLESETUPTEMPLATEHANDLE as DWORD)) != 0 {
            hDlgTmpl = (*lppd).hSetupTemplate;
        } else if ((*lppd).Flags & (PD_ENABLESETUPTEMPLATE as DWORD)) != 0 {
            hResInfo = FindResourceA(
                (*lppd).hInstance as HMODULE,
                (*lppd).lpSetupTemplateName,
                (RT_DIALOG as LPSTR) as LPCSTR,
            );
            hDlgTmpl = LoadResource((*lppd).hInstance, hResInfo);
        } else {
            hResInfo = FindResourceA(
                COMDLG32_hInstance as HMODULE,
                b"PRINT32_SETUP\0" as *const u8 as LPCSTR,
                (RT_DIALOG as LPSTR) as LPCSTR,
            );
            hDlgTmpl = LoadResource(COMDLG32_hInstance, hResInfo);
        }
    } else {
        if ((*lppd).Flags & (PD_ENABLEPRINTTEMPLATEHANDLE as DWORD)) != 0 {
            hDlgTmpl = (*lppd).hPrintTemplate;
        } else if ((*lppd).Flags & (PD_ENABLEPRINTTEMPLATE as DWORD)) != 0 {
            hResInfo = FindResourceA(
                (*lppd).hInstance as HMODULE,
                (*lppd).lpPrintTemplateName,
                (RT_DIALOG as LPSTR) as LPCSTR,
            );
            hDlgTmpl = LoadResource((*lppd).hInstance, hResInfo);
        } else {
            hResInfo = FindResourceA(
                COMDLG32_hInstance as HMODULE,
                b"PRINT32\0" as *const u8 as LPCSTR,
                (RT_DIALOG as LPSTR) as LPCSTR,
            );
            hDlgTmpl = LoadResource(COMDLG32_hInstance, hResInfo);
        }
    }
    return hDlgTmpl;
}

unsafe extern "C" fn PRINTDLG_GetDlgTemplateW(lppd: *const PRINTDLGW) -> HGLOBAL {
    let mut hResInfo: HRSRC = core::ptr::null_mut();
    let mut hDlgTmpl: HGLOBAL = core::ptr::null_mut();
    if ((*lppd).Flags & (PD_PRINTSETUP as DWORD)) != 0 {
        if ((*lppd).Flags & (PD_ENABLESETUPTEMPLATEHANDLE as DWORD)) != 0 {
            hDlgTmpl = (*lppd).hSetupTemplate;
        } else if ((*lppd).Flags & (PD_ENABLESETUPTEMPLATE as DWORD)) != 0 {
            hResInfo = FindResourceW(
                (*lppd).hInstance as HMODULE,
                (*lppd).lpSetupTemplateName,
                RT_DIALOG as LPWSTR as LPCWSTR,
            );
            hDlgTmpl = LoadResource((*lppd).hInstance, hResInfo);
        } else {
            hResInfo = FindResourceW(
                COMDLG32_hInstance as HMODULE,
                RUSTCONV_WSTR_D3473CF08117.as_ptr(),
                RT_DIALOG as LPWSTR as LPCWSTR,
            );
            hDlgTmpl = LoadResource(COMDLG32_hInstance, hResInfo);
        }
    } else {
        if ((*lppd).Flags & (PD_ENABLEPRINTTEMPLATEHANDLE as DWORD)) != 0 {
            hDlgTmpl = (*lppd).hPrintTemplate;
        } else if ((*lppd).Flags & (PD_ENABLEPRINTTEMPLATE as DWORD)) != 0 {
            hResInfo = FindResourceW(
                (*lppd).hInstance as HMODULE,
                (*lppd).lpPrintTemplateName,
                RT_DIALOG as LPWSTR as LPCWSTR,
            );
            hDlgTmpl = LoadResource((*lppd).hInstance, hResInfo);
        } else {
            hResInfo = FindResourceW(
                COMDLG32_hInstance as HMODULE,
                RUSTCONV_WSTR_AA9BF137141D.as_ptr(),
                RT_DIALOG as LPWSTR as LPCWSTR,
            );
            hDlgTmpl = LoadResource(COMDLG32_hInstance, hResInfo);
        }
    }
    return hDlgTmpl;
}

unsafe extern "C" fn PRINTDLG_CreateDCA(lppd: LPPRINTDLGA) -> BOOL {
    let pdn: *mut DEVNAMES = GlobalLock((*lppd).hDevNames) as *mut DEVNAMES;
    let pdm: *mut DEVMODEA = GlobalLock((*lppd).hDevMode) as *mut DEVMODEA;

    if ((*lppd).Flags & PD_RETURNDC as DWORD) != 0 {
        (*lppd).hDC = CreateDCA(
            (pdn as *mut ::core::ffi::c_char)
                .offset((*pdn).wDriverOffset as ::core::ffi::c_int as isize) as LPCSTR,
            (pdn as *mut ::core::ffi::c_char)
                .offset((*pdn).wDeviceOffset as ::core::ffi::c_int as isize) as LPCSTR,
            (pdn as *mut ::core::ffi::c_char)
                .offset((*pdn).wOutputOffset as ::core::ffi::c_int as isize) as LPCSTR,
            pdm,
        );
    } else if ((*lppd).Flags & PD_RETURNIC as DWORD) != 0 {
        (*lppd).hDC = CreateICA(
            (pdn as *mut ::core::ffi::c_char)
                .offset((*pdn).wDriverOffset as ::core::ffi::c_int as isize) as LPCSTR,
            (pdn as *mut ::core::ffi::c_char)
                .offset((*pdn).wDeviceOffset as ::core::ffi::c_int as isize) as LPCSTR,
            (pdn as *mut ::core::ffi::c_char)
                .offset((*pdn).wOutputOffset as ::core::ffi::c_int as isize) as LPCSTR,
            pdm,
        );
    }
    GlobalUnlock((*lppd).hDevNames);
    GlobalUnlock((*lppd).hDevMode);
    return ((*lppd).hDC != core::ptr::null_mut() as HDC) as ::core::ffi::c_int;
}

unsafe extern "C" fn PRINTDLG_CreateDCW(mut lppd: LPPRINTDLGW) -> BOOL {
    let mut pdn: *mut DEVNAMES = GlobalLock((*lppd).hDevNames) as *mut DEVNAMES;
    let mut pdm: *mut DEVMODEW = GlobalLock((*lppd).hDevMode) as *mut DEVMODEW;
    if ((*lppd).Flags & (PD_RETURNDC as DWORD)) != 0 {
        (*lppd).hDC = CreateDCW(
            (pdn as *mut WCHAR).offset((*pdn).wDriverOffset as ::core::ffi::c_int as isize)
                as LPCWSTR,
            (pdn as *mut WCHAR).offset((*pdn).wDeviceOffset as ::core::ffi::c_int as isize)
                as LPCWSTR,
            (pdn as *mut WCHAR).offset((*pdn).wOutputOffset as ::core::ffi::c_int as isize)
                as LPCWSTR,
            pdm,
        );
    } else if ((*lppd).Flags & (PD_RETURNIC as DWORD)) != 0 {
        (*lppd).hDC = CreateICW(
            (pdn as *mut WCHAR).offset((*pdn).wDriverOffset as ::core::ffi::c_int as isize)
                as LPCWSTR,
            (pdn as *mut WCHAR).offset((*pdn).wDeviceOffset as ::core::ffi::c_int as isize)
                as LPCWSTR,
            (pdn as *mut WCHAR).offset((*pdn).wOutputOffset as ::core::ffi::c_int as isize)
                as LPCWSTR,
            pdm,
        );
    }
    GlobalUnlock((*lppd).hDevNames);
    GlobalUnlock((*lppd).hDevMode);
    return ((*lppd).hDC != core::ptr::null_mut()) as ::core::ffi::c_int;
}

#[no_mangle]
pub unsafe extern "system" fn PrintDlgA(mut lppd: LPPRINTDLGA) -> BOOL {
    let mut bRet: BOOL = (FALSE as i32);
    let mut ptr: LPVOID = core::ptr::null_mut();
    let mut hInst: HINSTANCE = core::ptr::null_mut();

    if lppd.is_null() {
        COMDLG32_SetCommDlgExtendedError(CDERR_INITIALIZATION);
        return (FALSE) as BOOL;
    }

    if ((TRACE_ON!(__wine_dbch_commdlg)) != 0) {
        let mut flagstr: [::core::ffi::c_char; 1000] = [0; 1000];
        let mut pflag: *const pd_flags = core::ptr::addr_of!(pd_flags) as *const pd_flags;
        while !(*pflag).name.is_null() {
            if ((*lppd).Flags & (*pflag).flag) != 0 {
                strcat(
                    core::ptr::addr_of_mut!(flagstr) as *mut ::core::ffi::c_char,
                    (*pflag).name as *const ::core::ffi::c_char,
                );
            }
            pflag = pflag.offset(1);
        }
        TRACE!(
            "(%p): hwndOwner = %p, hDevMode = %p, hDevNames = %p\npp. %d-%d, min p %d, max p %d, copies %d, hinst %p\nflags %08lx (%s)\n",
            lppd,
            (*lppd).hwndOwner,
            (*lppd).hDevMode,
            (*lppd).hDevNames,
            (*lppd).nFromPage as ::core::ffi::c_int,
            (*lppd).nToPage as ::core::ffi::c_int,
            (*lppd).nMinPage as ::core::ffi::c_int,
            (*lppd).nMaxPage as ::core::ffi::c_int,
            (*lppd).nCopies as ::core::ffi::c_int,
            (*lppd).hInstance,
            (*lppd).Flags,
            core::ptr::addr_of_mut!(flagstr) as *mut ::core::ffi::c_char,
        );
    }

    if (*lppd).lStructSize as usize != core::mem::size_of::<PRINTDLGA>() {
        WARN!("structure size failure!!!\n");
        COMDLG32_SetCommDlgExtendedError(CDERR_STRUCTSIZE);
        return (FALSE) as BOOL;
    }

    if ((*lppd).Flags & PD_RETURNDEFAULT) != 0 {
        let mut pbuf: *mut PRINTER_INFO_2A = core::ptr::null_mut();
        let mut dbuf: *mut DRIVER_INFO_3A = core::ptr::null_mut();
        let mut hprn: HANDLE = core::ptr::null_mut();
        let mut needed: DWORD = 0;

        if !(*lppd).hDevMode.is_null() || !(*lppd).hDevNames.is_null() {
            WARN!("hDevMode or hDevNames non-zero for PD_RETURNDEFAULT\n");
            COMDLG32_SetCommDlgExtendedError(PDERR_RETDEFFAILURE);
            return (FALSE) as BOOL;
        }
        if PRINTDLG_OpenDefaultPrinter(core::ptr::addr_of_mut!(hprn)) == 0 {
            WARN!("Can't find default printer\n");
            COMDLG32_SetCommDlgExtendedError(PDERR_NODEFAULTPRN);
            return (FALSE) as BOOL;
        }

        GetPrinterA(
            hprn,
            2,
            core::ptr::null_mut(),
            0,
            core::ptr::addr_of_mut!(needed),
        );
        pbuf = malloc(needed as usize) as *mut PRINTER_INFO_2A;
        GetPrinterA(
            hprn,
            2,
            pbuf as LPBYTE,
            needed,
            core::ptr::addr_of_mut!(needed),
        );

        GetPrinterDriverA(
            hprn,
            core::ptr::null_mut(),
            3,
            core::ptr::null_mut(),
            0,
            core::ptr::addr_of_mut!(needed),
        );
        dbuf = malloc(needed as usize) as *mut DRIVER_INFO_3A;
        if GetPrinterDriverA(
            hprn,
            core::ptr::null_mut(),
            3,
            dbuf as LPBYTE,
            needed,
            core::ptr::addr_of_mut!(needed),
        ) == 0
        {
            ERR!(
                "GetPrinterDriverA failed, le %ld, fix your config for printer %s!\n",
                GetLastError(),
                (*pbuf).pPrinterName,
            );
            free(dbuf as *mut ::core::ffi::c_void);
            free(pbuf as *mut ::core::ffi::c_void);
            COMDLG32_SetCommDlgExtendedError(PDERR_RETDEFFAILURE);
            return (FALSE) as BOOL;
        }
        ClosePrinter(hprn);

        PRINTDLG_CreateDevNames(
            core::ptr::addr_of_mut!((*lppd).hDevNames),
            (*dbuf).pDriverPath as *const ::core::ffi::c_char,
            (*pbuf).pPrinterName as *const ::core::ffi::c_char,
            (*pbuf).pPortName as *const ::core::ffi::c_char,
        );
        (*lppd).hDevMode = GlobalAlloc(
            GMEM_MOVEABLE as UINT,
            ((*(*pbuf).pDevMode).dmSize as ::core::ffi::c_int
                + (*(*pbuf).pDevMode).dmDriverExtra as ::core::ffi::c_int) as SIZE_T,
        );
        ptr = GlobalLock((*lppd).hDevMode);
        memcpy(
            ptr as *mut ::core::ffi::c_void,
            (*pbuf).pDevMode as *const ::core::ffi::c_void,
            ((*(*pbuf).pDevMode).dmSize as ::core::ffi::c_int
                + (*(*pbuf).pDevMode).dmDriverExtra as ::core::ffi::c_int) as usize,
        );
        GlobalUnlock((*lppd).hDevMode);
        free(pbuf as *mut ::core::ffi::c_void);
        free(dbuf as *mut ::core::ffi::c_void);
        bRet = (TRUE as i32);
    } else {
        let mut hDlgTmpl: HGLOBAL = core::ptr::null_mut();
        let mut PrintStructures: *mut PRINT_PTRA = core::ptr::null_mut();

        hDlgTmpl = PRINTDLG_GetDlgTemplateA(lppd as *const PRINTDLGA);
        if hDlgTmpl.is_null() {
            COMDLG32_SetCommDlgExtendedError(CDERR_LOADRESFAILURE);
            return (FALSE) as BOOL;
        }
        ptr = LockResource(hDlgTmpl) as LPVOID;
        if ptr.is_null() {
            COMDLG32_SetCommDlgExtendedError(CDERR_LOADRESFAILURE);
            return FALSE;
        }

        PrintStructures = calloc(
            (1 as usize) as _,
            (core::mem::size_of::<PRINT_PTRA>()) as _,
        ) as *mut PRINT_PTRA;
        (*PrintStructures).lpPrintDlg = lppd;

        hInst = COMDLG32_hInstance;
        if ((*lppd).Flags & (PD_ENABLESETUPTEMPLATE | PD_ENABLEPRINTTEMPLATE)) != 0 {
            hInst = (*lppd).hInstance;
        }
        bRet = (0
            < DialogBoxIndirectParamA(
                hInst,
                ptr as LPCDLGTEMPLATE,
                (*lppd).hwndOwner,
                Some(PrintDlgProcA as unsafe extern "system" fn(HWND, UINT, WPARAM, LPARAM) -> INT_PTR),
                PrintStructures as LPARAM,
            )) as BOOL;

        if bRet != 0 {
            let mut lpdm: *mut DEVMODEA = (*PrintStructures).lpDevMode as *mut DEVMODEA;
            let mut lpdmReturn: *mut DEVMODEA = core::ptr::null_mut();
            let mut pi: *mut PRINTER_INFO_2A = (*PrintStructures).lpPrinterInfo as *mut PRINTER_INFO_2A;
            let mut di: *mut DRIVER_INFO_3A = (*PrintStructures).lpDriverInfo as *mut DRIVER_INFO_3A;

            if (*lppd).hDevMode as usize == 0 as usize {
                (*lppd).hDevMode = GlobalAlloc(
                    GMEM_MOVEABLE as UINT,
                    ((*lpdm).dmSize as ::core::ffi::c_int
                        + (*lpdm).dmDriverExtra as ::core::ffi::c_int) as SIZE_T,
                );
            } else {
                (*lppd).hDevMode = GlobalReAlloc(
                    (*lppd).hDevMode,
                    ((*lpdm).dmSize as ::core::ffi::c_int
                        + (*lpdm).dmDriverExtra as ::core::ffi::c_int) as SIZE_T,
                    GMEM_MOVEABLE as UINT,
                );
            }
            lpdmReturn = GlobalLock((*lppd).hDevMode) as *mut DEVMODEA;
            memcpy(
                lpdmReturn as *mut ::core::ffi::c_void,
                lpdm as *const ::core::ffi::c_void,
                ((*lpdm).dmSize as ::core::ffi::c_int
                    + (*lpdm).dmDriverExtra as ::core::ffi::c_int) as usize,
            );

            PRINTDLG_CreateDevNames(
                core::ptr::addr_of_mut!((*lppd).hDevNames),
                (*di).pDriverPath as *const ::core::ffi::c_char,
                (*pi).pPrinterName as *const ::core::ffi::c_char,
                (*pi).pPortName as *const ::core::ffi::c_char,
            );
            GlobalUnlock((*lppd).hDevMode);
        }
        free((*PrintStructures).lpDevMode as *mut ::core::ffi::c_void);
        free((*PrintStructures).lpPrinterInfo as *mut ::core::ffi::c_void);
        free((*PrintStructures).lpDriverInfo as *mut ::core::ffi::c_void);
        free(PrintStructures as *mut ::core::ffi::c_void);
    }

    if bRet != 0
        && (((*lppd).Flags & PD_RETURNDC) != 0 || ((*lppd).Flags & PD_RETURNIC) != 0)
    {
        bRet = PRINTDLG_CreateDCA(lppd);
    }

    if ((TRACE_ON!(__wine_dbch_commdlg)) != 0) {
        TRACE!("exit! (%d)\n", bRet);
    }
    return bRet;
}

#[no_mangle]
pub unsafe extern "system" fn PrintDlgW(lppd: LPPRINTDLGW) -> BOOL {
    let mut bRet: BOOL = (FALSE as i32);
    let mut ptr: LPVOID = core::ptr::null_mut();
    let mut hInst: HINSTANCE = core::ptr::null_mut();

    if lppd.is_null() {
        COMDLG32_SetCommDlgExtendedError(CDERR_INITIALIZATION);
        return (FALSE) as BOOL;
    }

    if ((TRACE_ON!(__wine_dbch_commdlg)) != 0) {
        let mut flagstr: [::core::ffi::c_char; 1000] = [0; 1000];
        let mut pflag: *const pd_flags = core::ptr::addr_of!(pd_flags) as *const pd_flags;
        while !(*pflag).name.is_null() {
            if ((*lppd).Flags & (*pflag).flag) != 0 {
                strcat(flagstr.as_mut_ptr(), (*pflag).name);
            }
            pflag = pflag.offset(1);
        }
    }

    if (*lppd).lStructSize != core::mem::size_of::<PRINTDLGW>() as DWORD {
        WARN!("structure size failure!!!\n");
        COMDLG32_SetCommDlgExtendedError(CDERR_STRUCTSIZE);
        return (FALSE) as BOOL;
    }

    if ((*lppd).Flags & PD_RETURNDEFAULT) != 0 {
        let mut pbuf: *mut PRINTER_INFO_2W = core::ptr::null_mut();
        let mut dbuf: *mut DRIVER_INFO_3W = core::ptr::null_mut();
        let mut hprn: HANDLE = core::ptr::null_mut();
        let mut needed: DWORD = 0;

        if !(*lppd).hDevMode.is_null() || !(*lppd).hDevNames.is_null() {
            WARN!("hDevMode or hDevNames non-zero for PD_RETURNDEFAULT\n");
            COMDLG32_SetCommDlgExtendedError(PDERR_RETDEFFAILURE);
            return (FALSE) as BOOL;
        }
        if PRINTDLG_OpenDefaultPrinter(core::ptr::addr_of_mut!(hprn)) == 0 {
            WARN!("Can't find default printer\n");
            COMDLG32_SetCommDlgExtendedError(PDERR_NODEFAULTPRN);
            return (FALSE) as BOOL;
        }

        GetPrinterW(
            hprn,
            2,
            core::ptr::null_mut(),
            0,
            core::ptr::addr_of_mut!(needed),
        );
        pbuf = malloc(needed as size_t) as *mut PRINTER_INFO_2W;
        GetPrinterW(
            hprn,
            2,
            pbuf as LPBYTE,
            needed,
            core::ptr::addr_of_mut!(needed),
        );

        GetPrinterDriverW(
            hprn,
            core::ptr::null_mut(),
            3,
            core::ptr::null_mut(),
            0,
            core::ptr::addr_of_mut!(needed),
        );
        dbuf = malloc(needed as size_t) as *mut DRIVER_INFO_3W;
        if GetPrinterDriverW(
            hprn,
            core::ptr::null_mut(),
            3,
            dbuf as LPBYTE,
            needed,
            core::ptr::addr_of_mut!(needed),
        ) == 0
        {
            ERR!(
                "GetPrinterDriverA failed, le %ld, fix your config for printer %s!\n",
                GetLastError(),
                debugstr_w((*pbuf).pPrinterName as *const WCHAR)
            );
            free(dbuf as *mut ::core::ffi::c_void);
            free(pbuf as *mut ::core::ffi::c_void);
            COMDLG32_SetCommDlgExtendedError(PDERR_RETDEFFAILURE);
            return (FALSE) as BOOL;
        }
        ClosePrinter(hprn);

        PRINTDLG_CreateDevNamesW(
            core::ptr::addr_of_mut!((*lppd).hDevNames),
            (*dbuf).pDriverPath as LPCWSTR,
            (*pbuf).pPrinterName as LPCWSTR,
            (*pbuf).pPortName as LPCWSTR,
        );
        (*lppd).hDevMode = GlobalAlloc(
            GMEM_MOVEABLE,
            ((*(*pbuf).pDevMode).dmSize as ::core::ffi::c_int
                + (*(*pbuf).pDevMode).dmDriverExtra as ::core::ffi::c_int) as SIZE_T,
        );
        ptr = GlobalLock((*lppd).hDevMode);
        memcpy(
            ptr as *mut ::core::ffi::c_void,
            (*pbuf).pDevMode as *const ::core::ffi::c_void,
            ((*(*pbuf).pDevMode).dmSize as ::core::ffi::c_int
                + (*(*pbuf).pDevMode).dmDriverExtra as ::core::ffi::c_int) as size_t,
        );
        GlobalUnlock((*lppd).hDevMode);
        free(pbuf as *mut ::core::ffi::c_void);
        free(dbuf as *mut ::core::ffi::c_void);
        bRet = (TRUE as i32);
    } else {
        let mut hDlgTmpl: HGLOBAL = core::ptr::null_mut();
        let mut PrintStructures: *mut PRINT_PTRW = core::ptr::null_mut();

        /* load Dialog resources,
         * depending on Flags indicates Print32 or Print32_setup dialog
         */
        hDlgTmpl = PRINTDLG_GetDlgTemplateW(lppd as *const PRINTDLGW);
        if hDlgTmpl.is_null() {
            COMDLG32_SetCommDlgExtendedError(CDERR_LOADRESFAILURE);
            return (FALSE) as BOOL;
        }
        ptr = LockResource(hDlgTmpl) as LPVOID;
        if ptr.is_null() {
            COMDLG32_SetCommDlgExtendedError(CDERR_LOADRESFAILURE);
            return FALSE;
        }

        PrintStructures = calloc(
            1,
            (core::mem::size_of::<PRINT_PTRW>() as size_t) as _,
        ) as *mut PRINT_PTRW;
        (*PrintStructures).lpPrintDlg = lppd;

        /* and create & process the dialog .
         * -1 is failure, 0 is broken hwnd, everything else is ok.
         */
        hInst = COMDLG32_hInstance;
        if ((*lppd).Flags & (PD_ENABLESETUPTEMPLATE | PD_ENABLEPRINTTEMPLATE)) != 0 {
            hInst = (*lppd).hInstance;
        }
        bRet = (0
            < DialogBoxIndirectParamW(
                hInst,
                ptr as LPCDLGTEMPLATE,
                (*lppd).hwndOwner,
                Some(PrintDlgProcW),
                PrintStructures as LPARAM,
            )) as ::core::ffi::c_int as BOOL;

        if bRet != 0 {
            let mut lpdm: *mut DEVMODEW = (*PrintStructures).lpDevMode as *mut DEVMODEW;
            let mut lpdmReturn: *mut DEVMODEW = core::ptr::null_mut();
            let mut pi: *mut PRINTER_INFO_2W = (*PrintStructures).lpPrinterInfo as *mut PRINTER_INFO_2W;
            let mut di: *mut DRIVER_INFO_3W = (*PrintStructures).lpDriverInfo as *mut DRIVER_INFO_3W;

            if (*lppd).hDevMode == core::ptr::null_mut() {
                (*lppd).hDevMode = GlobalAlloc(
                    GMEM_MOVEABLE,
                    ((*lpdm).dmSize as ::core::ffi::c_int
                        + (*lpdm).dmDriverExtra as ::core::ffi::c_int) as SIZE_T,
                );
            } else {
                let mut locks: WORD = 0;
                locks = (GlobalFlags((*lppd).hDevMode) & GMEM_LOCKCOUNT) as WORD;
                if locks != 0 {
                    WARN!("hDevMode has %d locks on it. Unlocking it now\n", locks as ::core::ffi::c_int);
                    loop {
                        let fresh15 = locks;
                        locks = locks.wrapping_sub(1);
                        if !(fresh15 != 0) {
                            break;
                        }
                        GlobalUnlock((*lppd).hDevMode);
                    }
                }
                (*lppd).hDevMode = GlobalReAlloc(
                    (*lppd).hDevMode,
                    ((*lpdm).dmSize as ::core::ffi::c_int
                        + (*lpdm).dmDriverExtra as ::core::ffi::c_int) as SIZE_T,
                    GMEM_MOVEABLE,
                );
            }
            lpdmReturn = GlobalLock((*lppd).hDevMode) as *mut DEVMODEW;
            memcpy(
                lpdmReturn as *mut ::core::ffi::c_void,
                lpdm as *const ::core::ffi::c_void,
                ((*lpdm).dmSize as ::core::ffi::c_int + (*lpdm).dmDriverExtra as ::core::ffi::c_int)
                    as size_t,
            );

            if (*lppd).hDevNames != core::ptr::null_mut() {
                let mut locks_0: WORD = 0;
                locks_0 = (GlobalFlags((*lppd).hDevNames) & GMEM_LOCKCOUNT) as WORD;
                if locks_0 != 0 {
                    WARN!("hDevNames has %d locks on it. Unlocking it now\n", locks_0 as ::core::ffi::c_int);
                    loop {
                        let fresh16 = locks_0;
                        locks_0 = locks_0.wrapping_sub(1);
                        if !(fresh16 != 0) {
                            break;
                        }
                        GlobalUnlock((*lppd).hDevNames);
                    }
                }
            }
            PRINTDLG_CreateDevNamesW(
                core::ptr::addr_of_mut!((*lppd).hDevNames),
                (*di).pDriverPath as LPCWSTR,
                (*pi).pPrinterName as LPCWSTR,
                (*pi).pPortName as LPCWSTR,
            );
            GlobalUnlock((*lppd).hDevMode);
        }
        free((*PrintStructures).lpDevMode as *mut ::core::ffi::c_void);
        free((*PrintStructures).lpPrinterInfo as *mut ::core::ffi::c_void);
        free((*PrintStructures).lpDriverInfo as *mut ::core::ffi::c_void);
        free(PrintStructures as *mut ::core::ffi::c_void);
    }
    if bRet != 0
        && (((*lppd).Flags & PD_RETURNDC) != 0 || ((*lppd).Flags & PD_RETURNIC) != 0)
    {
        bRet = PRINTDLG_CreateDCW(lppd);
    }

    return bRet;
}

unsafe extern "C" fn pagesetup_get_flags(data: *const pagesetup_data) -> DWORD {
    return (*(*data).u.dlgw).Flags;
}

unsafe extern "C" fn is_metric(data: *const pagesetup_data) -> BOOL {
    return (pagesetup_get_flags(data) & PSD_INHUNDREDTHSOFMILLIMETERS as DWORD) as BOOL;
}

unsafe extern "C" fn tenths_mm_to_size(data: *const pagesetup_data, size: LONG) -> LONG {
    if is_metric(data) != 0 {
        return 10 * size;
    } else {
        return 10 * size * 100 / 254;
    }
}

unsafe extern "C" fn thousandths_inch_to_size(data: *const pagesetup_data, size: LONG) -> LONG {
    if is_metric(data) != 0 {
        return size * 254 / 100;
    } else {
        return size;
    }
}

unsafe extern "C" fn get_decimal_sep() -> WCHAR {
    static mut sep: WCHAR = 0;

    if sep == 0 {
        let mut buf: [WCHAR; 2] = [0x002Eu16, 0x0000];
        GetLocaleInfoW(LOCALE_USER_DEFAULT, LOCALE_SDECIMAL, buf.as_mut_ptr(), ARRAY_SIZE!(buf) as ::core::ffi::c_int);
        sep = buf[0 as usize];
    }
    return sep;
}

unsafe extern "C" fn size2str(data: *const pagesetup_data, size: DWORD, strout: LPWSTR) {
    if is_metric(data) != 0 {
        if size % 100 != 0 {
            wsprintfW(
                strout,
                RUSTCONV_WSTR_C266E9EF9F76.as_ptr(),
                size / 100,
                get_decimal_sep() as ::core::ffi::c_int,
                size % 100,
            );
        } else {
            wsprintfW(strout, RUSTCONV_WSTR_A9EDBA2FC474.as_ptr(), size / 100);
        }
    } else {
        if size % 1000 != 0 {
            wsprintfW(
                strout,
                RUSTCONV_WSTR_0EA57802EFDC.as_ptr(),
                size / 1000,
                get_decimal_sep() as ::core::ffi::c_int,
                size % 1000,
            );
        } else {
            wsprintfW(strout, RUSTCONV_WSTR_A9EDBA2FC474.as_ptr(), size / 1000);
        }
    }
}

unsafe extern "C" fn is_default_metric() -> BOOL {
    let mut system: DWORD = 0;
    GetLocaleInfoW(
        LOCALE_USER_DEFAULT,
        (LOCALE_IMEASURE | LOCALE_RETURN_NUMBER) as LCTYPE,
        core::ptr::addr_of_mut!(system) as LPWSTR,
        core::mem::size_of::<DWORD>() as core::ffi::c_int,
    );
    return (system == 0) as BOOL;
}

unsafe extern "C" fn rotate_rect(rc: *mut RECT, sense: BOOL) {
    let mut tmp: INT = 0;
    if sense != 0 {
        tmp = (*rc).bottom as INT;
        (*rc).bottom = (*rc).right;
        (*rc).right = (*rc).top;
        (*rc).top = (*rc).left;
        (*rc).left = tmp as LONG;
    } else {
        tmp = (*rc).left as INT;
        (*rc).left = (*rc).top;
        (*rc).top = (*rc).right;
        (*rc).right = (*rc).bottom;
        (*rc).bottom = tmp as LONG;
    }
}

unsafe extern "C" fn pagesetup_set_orientation(data: *mut pagesetup_data, orient: WORD) {
    let mut dm: *mut DEVMODEW = GlobalLock((*(*data).u.dlgw).hDevMode) as *mut DEVMODEW;

    assert!(orient == (DMORIENT_PORTRAIT as WORD) || orient == (DMORIENT_LANDSCAPE as WORD));

    if (*data).unicode != 0 {
        (*dm).__bindgen_anon_1.__bindgen_anon_1.dmOrientation = orient as SHORT;
    } else {
        let mut dmA: *mut DEVMODEA = dm as *mut DEVMODEA;
        (*dmA).__bindgen_anon_1.__bindgen_anon_1.dmOrientation = orient as SHORT;
    }
    GlobalUnlock((*(*data).u.dlgw).hDevMode);
}

unsafe extern "C" fn pagesetup_get_orientation(data: *const pagesetup_data) -> WORD {
    let mut dm: *mut DEVMODEW = GlobalLock((*(*data).u.dlgw).hDevMode) as *mut DEVMODEW;
    let mut orient: WORD = 0;
    if (*data).unicode != 0 {
        orient = ((*dm).__bindgen_anon_1.__bindgen_anon_1.dmOrientation) as u16;
    } else {
        let mut dmA: *mut DEVMODEA = dm as *mut DEVMODEA;
        orient = ((*dmA).__bindgen_anon_1.__bindgen_anon_1.dmOrientation) as u16;
    }
    GlobalUnlock((*(*data).u.dlgw).hDevMode);
    return orient;
}

unsafe extern "C" fn pagesetup_set_papersize(mut data: *mut pagesetup_data, mut paper: WORD) {
    let mut dm: *mut DEVMODEW = GlobalLock((*(*data).u.dlgw).hDevMode) as *mut DEVMODEW;
    if (*data).unicode != 0 {
        (*dm).__bindgen_anon_1.__bindgen_anon_1.dmPaperSize = paper as ::core::ffi::c_short;
    } else {
        let mut dmA: *mut DEVMODEA = dm as *mut DEVMODEA;
        (*dmA).__bindgen_anon_1.__bindgen_anon_1.dmPaperSize = paper as ::core::ffi::c_short;
    }
    GlobalUnlock((*(*data).u.dlgw).hDevMode);
}

unsafe extern "C" fn pagesetup_get_papersize(data: *const pagesetup_data) -> WORD {
    let dm: *mut DEVMODEW = GlobalLock((*(*data).u.dlgw).hDevMode) as *mut DEVMODEW;
    let mut paper: WORD;

    if (*data).unicode != 0 {
        paper = ((*dm).__bindgen_anon_1.__bindgen_anon_1.dmPaperSize) as u16;
    } else {
        let dmA: *mut DEVMODEA = dm as *mut DEVMODEA;
        paper = ((*dmA).__bindgen_anon_1.__bindgen_anon_1.dmPaperSize) as u16;
    }
    GlobalUnlock((*(*data).u.dlgw).hDevMode);
    return paper;
}

unsafe extern "C" fn pagesetup_set_defaultsource(data: *mut pagesetup_data, source: WORD) {
    let dm: *mut DEVMODEW = GlobalLock((*(*data).u.dlgw).hDevMode) as *mut DEVMODEW;

    if (*data).unicode != 0 {
        (*dm).__bindgen_anon_1.__bindgen_anon_1.dmDefaultSource = source as ::core::ffi::c_short;
    } else {
        let dmA: *mut DEVMODEA = dm as *mut DEVMODEA;
        (*dmA).__bindgen_anon_1.__bindgen_anon_1.dmDefaultSource = source as ::core::ffi::c_short;
    }
    GlobalUnlock((*(*data).u.dlgw).hDevMode);
}

unsafe extern "C" fn get_devname_offset(dn: *const DEVNAMES, which: devnames_name) -> WORD {
    match which as core::ffi::c_uint {
        0 => return (*dn).wDriverOffset,
        1 => return (*dn).wDeviceOffset,
        2 => return (*dn).wOutputOffset,
        _ => {}
    }
    ERR!("Shouldn't be here\n");
    return 0;
}

unsafe extern "C" fn pagesetup_get_a_devname(data: *const pagesetup_data, which: devnames_name) -> *mut WCHAR {
    let mut dn: *mut DEVNAMES = core::ptr::null_mut::<DEVNAMES>();
    let mut name: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    dn = GlobalLock((*(*data).u.dlgw).hDevNames) as *mut DEVNAMES;
    if (*data).unicode != 0 {
        name = wcsdup(
            (dn as *mut WCHAR).offset(get_devname_offset(dn, which) as ::core::ffi::c_int as isize),
        ) as *mut WCHAR;
    } else {
        let mut len: ::core::ffi::c_int = MultiByteToWideChar(
            CP_ACP as UINT,
            0 as DWORD,
            (dn as *mut ::core::ffi::c_char)
                .offset(get_devname_offset(dn, which) as ::core::ffi::c_int as isize)
                as LPCSTR,
            -(1 as ::core::ffi::c_int),
            core::ptr::null_mut::<WCHAR>(),
            0 as ::core::ffi::c_int,
        );
        name = malloc(
            (len as usize) * core::mem::size_of::<WCHAR>(),
        ) as *mut WCHAR;
        MultiByteToWideChar(
            CP_ACP as UINT,
            0 as DWORD,
            (dn as *mut ::core::ffi::c_char)
                .offset(get_devname_offset(dn, which) as ::core::ffi::c_int as isize)
                as LPCSTR,
            -(1 as ::core::ffi::c_int),
            name as LPWSTR,
            len,
        );
    }
    GlobalUnlock((*(*data).u.dlgw).hDevNames);
    return name;
}

unsafe extern "C" fn pagesetup_get_drvname(data: *const pagesetup_data) -> *mut WCHAR {
    return pagesetup_get_a_devname(data, devnames_driver_name);
}

unsafe extern "C" fn pagesetup_get_devname(data: *const pagesetup_data) -> *mut WCHAR {
    return pagesetup_get_a_devname(data, devnames_device_name);
}

unsafe extern "C" fn pagesetup_get_portname(data: *const pagesetup_data) -> *mut WCHAR {
    return pagesetup_get_a_devname(data, devnames_output_name);
}

unsafe extern "C" fn pagesetup_release_a_devname(data: *const pagesetup_data, name: *mut WCHAR) {
    let _ = data;
    free(name as *mut core::ffi::c_void);
}

unsafe extern "C" fn pagesetup_set_devnames(
    data: *mut pagesetup_data,
    drv: LPCWSTR,
    devname: LPCWSTR,
    port: LPCWSTR,
) {
    let mut dn: *mut DEVNAMES = core::ptr::null_mut();
    let mut def: [WCHAR; 256] = [0; 256];
    let mut len: DWORD = core::mem::size_of::<DEVNAMES>() as DWORD;
    let mut drv_len: DWORD = 0;
    let mut dev_len: DWORD = 0;
    let mut port_len: DWORD = 0;

    if (*data).unicode != 0 {
        drv_len = ((lstrlenW(drv) + 1) as usize)
            .wrapping_mul(core::mem::size_of::<WCHAR>()) as DWORD;
        dev_len = ((lstrlenW(devname) + 1) as usize)
            .wrapping_mul(core::mem::size_of::<WCHAR>()) as DWORD;
        port_len = ((lstrlenW(port) + 1) as usize)
            .wrapping_mul(core::mem::size_of::<WCHAR>()) as DWORD;
    } else {
        drv_len = WideCharToMultiByte(
            CP_ACP as UINT,
            0 as DWORD,
            drv,
            -(1 as core::ffi::c_int),
            core::ptr::null_mut::<CHAR>(),
            0 as core::ffi::c_int,
            core::ptr::null::<CHAR>(),
            core::ptr::null_mut::<BOOL>(),
        ) as DWORD;
        dev_len = WideCharToMultiByte(
            CP_ACP as UINT,
            0 as DWORD,
            devname,
            -(1 as core::ffi::c_int),
            core::ptr::null_mut::<CHAR>(),
            0 as core::ffi::c_int,
            core::ptr::null::<CHAR>(),
            core::ptr::null_mut::<BOOL>(),
        ) as DWORD;
        port_len = WideCharToMultiByte(
            CP_ACP as UINT,
            0 as DWORD,
            port,
            -(1 as core::ffi::c_int),
            core::ptr::null_mut::<CHAR>(),
            0 as core::ffi::c_int,
            core::ptr::null::<CHAR>(),
            core::ptr::null_mut::<BOOL>(),
        ) as DWORD;
    }
    len = len.wrapping_add(drv_len.wrapping_add(dev_len).wrapping_add(port_len));

    if !(*(*data).u.dlgw).hDevNames.is_null() {
        (*(*data).u.dlgw).hDevNames = GlobalReAlloc(
            (*(*data).u.dlgw).hDevNames,
            len as SIZE_T,
            GMEM_MOVEABLE as UINT,
        );
    } else {
        (*(*data).u.dlgw).hDevNames = GlobalAlloc(
            GMEM_MOVEABLE as UINT,
            len as SIZE_T,
        );
    }

    dn = GlobalLock((*(*data).u.dlgw).hDevNames) as *mut DEVNAMES;

    if (*data).unicode != 0 {
        let mut ptr: *mut WCHAR = dn.offset(1 as isize) as *mut WCHAR;
        len = (core::mem::size_of::<DEVNAMES>() / core::mem::size_of::<WCHAR>()) as DWORD;
        (*dn).wDriverOffset = len as WORD;
        lstrcpyW(ptr as LPWSTR, drv);
        ptr = ptr.offset((drv_len as usize / core::mem::size_of::<WCHAR>()) as isize);
        len = len.wrapping_add((drv_len as usize / core::mem::size_of::<WCHAR>()) as DWORD);
        (*dn).wDeviceOffset = len as WORD;
        lstrcpyW(ptr as LPWSTR, devname);
        ptr = ptr.offset((dev_len as usize / core::mem::size_of::<WCHAR>()) as isize);
        len = len.wrapping_add((dev_len as usize / core::mem::size_of::<WCHAR>()) as DWORD);
        (*dn).wOutputOffset = len as WORD;
        lstrcpyW(ptr as LPWSTR, port);
    } else {
        let mut ptr_0: *mut core::ffi::c_char =
            dn.offset(1 as isize) as *mut core::ffi::c_char;
        len = core::mem::size_of::<DEVNAMES>() as DWORD;
        (*dn).wDriverOffset = len as WORD;
        WideCharToMultiByte(
            CP_ACP as UINT,
            0 as DWORD,
            drv,
            -(1 as core::ffi::c_int),
            ptr_0 as LPSTR,
            drv_len as core::ffi::c_int,
            core::ptr::null::<CHAR>(),
            core::ptr::null_mut::<BOOL>(),
        );
        ptr_0 = ptr_0.offset(drv_len as isize);
        len = len.wrapping_add(drv_len);
        (*dn).wDeviceOffset = len as WORD;
        WideCharToMultiByte(
            CP_ACP as UINT,
            0 as DWORD,
            devname,
            -(1 as core::ffi::c_int),
            ptr_0 as LPSTR,
            dev_len as core::ffi::c_int,
            core::ptr::null::<CHAR>(),
            core::ptr::null_mut::<BOOL>(),
        );
        ptr_0 = ptr_0.offset(dev_len as isize);
        len = len.wrapping_add(dev_len);
        (*dn).wOutputOffset = len as WORD;
        WideCharToMultiByte(
            CP_ACP as UINT,
            0 as DWORD,
            port,
            -(1 as core::ffi::c_int),
            ptr_0 as LPSTR,
            port_len as core::ffi::c_int,
            core::ptr::null::<CHAR>(),
            core::ptr::null_mut::<BOOL>(),
        );
    }

    (*dn).wDefault = 0 as WORD;
    len = ARRAY_SIZE!(def) as DWORD;
    GetDefaultPrinterW(def.as_mut_ptr() as LPWSTR, core::ptr::addr_of_mut!(len));
    if lstrcmpW(def.as_mut_ptr() as LPCWSTR, devname) == 0 {
        (*dn).wDefault = 1 as WORD;
    }

    GlobalUnlock((*(*data).u.dlgw).hDevNames);
}

unsafe extern "C" fn pagesetup_get_devmode(data: *const pagesetup_data) -> *mut DEVMODEW {
    let dm: *mut DEVMODEW = GlobalLock((*(*data).u.dlgw).hDevMode) as *mut DEVMODEW;
    let mut ret: *mut DEVMODEW;

    if (*data).unicode != 0 {
        /* We make a copy even in the unicode case because the ptr
           may get passed back to us in pagesetup_set_devmode. */
        ret = malloc(
            ((*dm).dmSize as usize) + ((*dm).dmDriverExtra as usize),
        ) as *mut DEVMODEW;
        memcpy(
            ret as *mut core::ffi::c_void,
            dm as *const core::ffi::c_void,
            ((*dm).dmSize as usize) + ((*dm).dmDriverExtra as usize),
        );
    } else {
        ret = GdiConvertToDevmodeW(dm as *mut DEVMODEA);
    }

    GlobalUnlock((*(*data).u.dlgw).hDevMode);
    return ret;
}

unsafe extern "C" fn pagesetup_release_devmode(data: *const pagesetup_data, dm: *mut DEVMODEW) {
    free(dm as *mut core::ffi::c_void);
}

unsafe extern "C" fn pagesetup_set_devmode(mut data: *mut pagesetup_data, mut dm: *mut DEVMODEW) {
    let mut dmA: *mut DEVMODEA = core::ptr::null_mut::<DEVMODEA>();
    let mut src: *mut core::ffi::c_void = core::ptr::null_mut::<core::ffi::c_void>();
    let mut dst: *mut core::ffi::c_void = core::ptr::null_mut::<core::ffi::c_void>();
    let mut size: DWORD = 0;
    if (*data).unicode != 0 {
        size = ((*dm).dmSize as core::ffi::c_int + (*dm).dmDriverExtra as core::ffi::c_int) as DWORD;
        src = dm as *mut core::ffi::c_void;
    } else {
        dmA = convert_to_devmodeA(dm);
        size = ((*dmA).dmSize as core::ffi::c_int + (*dmA).dmDriverExtra as core::ffi::c_int) as DWORD;
        src = dmA as *mut core::ffi::c_void;
    }
    if !(*(*data).u.dlgw).hDevMode.is_null() {
        (*(*data).u.dlgw).hDevMode = GlobalReAlloc(
            (*(*data).u.dlgw).hDevMode,
            size as SIZE_T,
            GMEM_MOVEABLE as UINT,
        );
    } else {
        (*(*data).u.dlgw).hDevMode = GlobalAlloc(GMEM_MOVEABLE as UINT, size as SIZE_T);
    }
    dst = GlobalLock((*(*data).u.dlgw).hDevMode) as *mut core::ffi::c_void;
    memcpy(dst, src, size as usize);
    GlobalUnlock((*(*data).u.dlgw).hDevMode);
    free(dmA as *mut core::ffi::c_void);
}

unsafe extern "C" fn pagesetup_get_papersize_pt(data: *const pagesetup_data) -> *mut POINT {
    return core::ptr::addr_of_mut!((*(*data).u.dlgw).ptPaperSize);
}

unsafe extern "C" fn pagesetup_get_margin_rect(data: *const pagesetup_data) -> *mut RECT {
    return core::ptr::addr_of_mut!((*(*data).u.dlgw).rtMargin);
}

unsafe extern "C" fn pagesetup_get_hook(
    data: *const pagesetup_data,
    which: hook_type,
) -> LPPAGESETUPHOOK {
    match which as ::core::ffi::c_uint {
        0 => return (*(*data).u.dlgw).lpfnPageSetupHook,
        1 => return (*(*data).u.dlgw).lpfnPagePaintHook as LPPAGESETUPHOOK,
        _ => {}
    }
    return None;
}

unsafe extern "C" fn pagesetup_get_dlg_struct(data: *const pagesetup_data) -> LPARAM {
    return (*data).u.dlgw as LPARAM;
}

unsafe extern "C" fn swap_point(pt: *mut POINT) {
    let tmp: LONG = (*pt).x;
    (*pt).x = (*pt).y;
    (*pt).y = tmp;
}

unsafe extern "C" fn pagesetup_update_papersize(data: *mut pagesetup_data) -> BOOL {
    let mut dm: *mut DEVMODEW;
    let mut devname: LPWSTR;
    let mut portname: LPWSTR;
    let mut i: ::core::ffi::c_int;
    let mut num: ::core::ffi::c_int;
    let mut words: *mut WORD = ::core::ptr::null_mut::<WORD>();
    let mut paperword: WORD;
    let mut points: *mut POINT = ::core::ptr::null_mut::<POINT>();
    let mut retval: BOOL = (FALSE as i32);

    dm = pagesetup_get_devmode(data);
    devname = pagesetup_get_devname(data) as LPWSTR;
    portname = pagesetup_get_portname(data) as LPWSTR;

    num = DeviceCapabilitiesW(
        devname as LPCWSTR,
        portname as LPCWSTR,
        DC_PAPERS as WORD,
        ::core::ptr::null_mut::<WCHAR>(),
        dm,
    ) as ::core::ffi::c_int;
    'end: {
        if num <= 0 {
            break 'end;
        }

        words = malloc(
            (num as size_t).wrapping_mul(::core::mem::size_of::<WORD>() as size_t),
        ) as *mut WORD;
        points = malloc(
            (num as size_t).wrapping_mul(::core::mem::size_of::<POINT>() as size_t),
        ) as *mut POINT;

        if num as DWORD
            != DeviceCapabilitiesW(
                devname as LPCWSTR,
                portname as LPCWSTR,
                DC_PAPERS as WORD,
                words as LPWSTR,
                dm,
            )
        {
            break 'end;
        }

        if num as DWORD
            != DeviceCapabilitiesW(
                devname as LPCWSTR,
                portname as LPCWSTR,
                DC_PAPERSIZE as WORD,
                points as LPWSTR,
                dm,
            )
        {
            break 'end;
        }

        paperword = pagesetup_get_papersize(data);

        i = 0;
        while i < num {
            if *words.offset(i as isize) as ::core::ffi::c_int == paperword as ::core::ffi::c_int {
                break;
            }
            i += 1;
        }

        if i == num {
            break 'end;
        }

        /* this is _10ths_ of a millimeter */
        (*pagesetup_get_papersize_pt(data)).x =
            tenths_mm_to_size(data, (*points.offset(i as isize)).x);
        (*pagesetup_get_papersize_pt(data)).y =
            tenths_mm_to_size(data, (*points.offset(i as isize)).y);

        if pagesetup_get_orientation(data) as ::core::ffi::c_int == (DMORIENT_LANDSCAPE as i32) {
            swap_point(pagesetup_get_papersize_pt(data));
        }

        retval = (TRUE as i32);
    }
    // end:
    free(words as *mut ::core::ffi::c_void);
    free(points as *mut ::core::ffi::c_void);
    pagesetup_release_a_devname(data, portname as *mut WCHAR);
    pagesetup_release_a_devname(data, devname as *mut WCHAR);
    pagesetup_release_devmode(data, dm);

    return retval;
}

unsafe extern "C" fn pagesetup_change_printer(mut name: LPWSTR, mut data: *mut pagesetup_data) -> BOOL {
    let mut hprn: HANDLE = core::ptr::null_mut();
    let mut needed: DWORD = 0;
    let mut prn_info: *mut PRINTER_INFO_2W = core::ptr::null_mut();
    let mut drv_info: *mut DRIVER_INFO_3W = core::ptr::null_mut();
    let mut dm: *mut DEVMODEW = core::ptr::null_mut();
    let mut retval: BOOL = (FALSE as i32);

    'end: {
        if OpenPrinterW(name, core::ptr::addr_of_mut!(hprn), core::ptr::null_mut()) == 0 {
            ERR!("Can't open printer %s\n", debugstr_w(name));
            break 'end;
        }

        GetPrinterW(
            hprn,
            2,
            core::ptr::null_mut(),
            0,
            core::ptr::addr_of_mut!(needed),
        );
        prn_info = malloc(needed as usize) as *mut PRINTER_INFO_2W;
        GetPrinterW(
            hprn,
            2,
            prn_info as LPBYTE,
            needed,
            core::ptr::addr_of_mut!(needed),
        );
        GetPrinterDriverW(
            hprn,
            core::ptr::null_mut(),
            3,
            core::ptr::null_mut(),
            0,
            core::ptr::addr_of_mut!(needed),
        );
        drv_info = malloc(needed as usize) as *mut DRIVER_INFO_3W;
        if GetPrinterDriverW(
            hprn,
            core::ptr::null_mut(),
            3,
            drv_info as LPBYTE,
            needed,
            core::ptr::addr_of_mut!(needed),
        ) == 0
        {
            ERR!(
                "GetPrinterDriverA failed for %s, fix your config!\n",
                debugstr_w((*prn_info).pPrinterName)
            );
            break 'end;
        }
        ClosePrinter(hprn);

        needed = DocumentPropertiesW(
            0 as HWND,
            0 as HANDLE,
            name,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            0,
        ) as DWORD;
        if needed == (-(1 as ::core::ffi::c_int)) as DWORD {
            ERR!("DocumentProperties fails on %s\n", debugstr_w(name));
            break 'end;
        }

        dm = malloc(needed as usize) as *mut DEVMODEW;
        DocumentPropertiesW(
            0 as HWND,
            0 as HANDLE,
            name,
            dm,
            core::ptr::null_mut(),
            DM_OUT_BUFFER,
        );

        pagesetup_set_devmode(data, dm);
        pagesetup_set_devnames(
            data,
            (*drv_info).pDriverPath as LPCWSTR,
            (*prn_info).pPrinterName as LPCWSTR,
            (*prn_info).pPortName as LPCWSTR,
        );

        retval = (TRUE as i32);
    }

    free(dm as *mut ::core::ffi::c_void);
    free(prn_info as *mut ::core::ffi::c_void);
    free(drv_info as *mut ::core::ffi::c_void);
    return retval;
}

unsafe extern "C" fn pagesetup_init_combos(mut hDlg: HWND, mut data: *mut pagesetup_data) {
    let mut dm: *mut DEVMODEW = core::ptr::null_mut::<DEVMODEW>();
    let mut devname: LPWSTR = core::ptr::null_mut::<WCHAR>();
    let mut portname: LPWSTR = core::ptr::null_mut::<WCHAR>();

    dm = pagesetup_get_devmode(data);
    devname = pagesetup_get_devname(data) as LPWSTR;
    portname = pagesetup_get_portname(data) as LPWSTR;

    PRINTDLG_SetUpPrinterListComboW(hDlg, cmb1 as UINT, devname as LPCWSTR);
    PRINTDLG_SetUpPaperComboBoxW(
        hDlg,
        (cmb2 as i32),
        devname as *const WCHAR,
        portname as *const WCHAR,
        dm as LPDEVMODEW,
    );
    PRINTDLG_SetUpPaperComboBoxW(
        hDlg,
        (cmb3 as i32),
        devname as *const WCHAR,
        portname as *const WCHAR,
        dm as LPDEVMODEW,
    );

    pagesetup_release_a_devname(data, portname as *mut WCHAR);
    pagesetup_release_a_devname(data, devname as *mut WCHAR);
    pagesetup_release_devmode(data, dm);
}

unsafe extern "C" fn pagesetup_change_printer_dialog(hDlg: HWND, data: *mut pagesetup_data) {
    let mut prnt: PRINTDLGW = core::mem::zeroed();
    let mut drvname: LPWSTR = core::ptr::null_mut();
    let mut devname: LPWSTR = core::ptr::null_mut();
    let mut portname: LPWSTR = core::ptr::null_mut();
    let mut tmp_dm: *mut DEVMODEW;
    let mut dm: *mut DEVMODEW;

    memset(
        &raw mut prnt as *mut core::ffi::c_void,
        0 as core::ffi::c_int,
        core::mem::size_of::<PRINTDLGW>() as size_t,
    );
    prnt.lStructSize = core::mem::size_of::<PRINTDLGW>() as DWORD;
    prnt.Flags = 0 as DWORD;
    prnt.hwndOwner = hDlg;

    drvname = pagesetup_get_drvname(data) as LPWSTR;
    devname = pagesetup_get_devname(data) as LPWSTR;
    portname = pagesetup_get_portname(data) as LPWSTR;
    prnt.hDevNames = core::ptr::null_mut();
    PRINTDLG_CreateDevNamesW(
        &raw mut prnt.hDevNames,
        drvname as LPCWSTR,
        devname as LPCWSTR,
        portname as LPCWSTR,
    );
    pagesetup_release_a_devname(data, portname as *mut WCHAR);
    pagesetup_release_a_devname(data, devname as *mut WCHAR);
    pagesetup_release_a_devname(data, drvname as *mut WCHAR);

    tmp_dm = pagesetup_get_devmode(data);
    prnt.hDevMode = GlobalAlloc(
        GMEM_MOVEABLE as UINT,
        ((*tmp_dm).dmSize as core::ffi::c_int + (*tmp_dm).dmDriverExtra as core::ffi::c_int)
            as SIZE_T,
    );
    dm = GlobalLock(prnt.hDevMode) as *mut DEVMODEW;
    memcpy(
        dm as *mut core::ffi::c_void,
        tmp_dm as *const core::ffi::c_void,
        ((*tmp_dm).dmSize as core::ffi::c_int + (*tmp_dm).dmDriverExtra as core::ffi::c_int)
            as size_t,
    );
    GlobalUnlock(prnt.hDevMode);
    pagesetup_release_devmode(data, tmp_dm);

    if PrintDlgW(&raw mut prnt) != 0 {
        let dm: *mut DEVMODEW = GlobalLock(prnt.hDevMode) as *mut DEVMODEW;
        let dn: *mut DEVNAMES = GlobalLock(prnt.hDevNames) as *mut DEVNAMES;

        pagesetup_set_devnames(
            data,
            (dn as *mut WCHAR).offset((*dn).wDriverOffset as core::ffi::c_int as isize),
            (dn as *mut WCHAR).offset((*dn).wDeviceOffset as core::ffi::c_int as isize),
            (dn as *mut WCHAR).offset((*dn).wOutputOffset as core::ffi::c_int as isize),
        );
        pagesetup_set_devmode(data, dm);
        GlobalUnlock(prnt.hDevNames);
        GlobalUnlock(prnt.hDevMode);
        pagesetup_init_combos(hDlg, data);
    }

    GlobalFree(prnt.hDevMode);
    GlobalFree(prnt.hDevNames);
}

unsafe extern "C" fn pagesetup_change_preview(data: *const pagesetup_data) {
    let mut width: LONG = 0;
    let mut height: LONG = 0;
    let mut x: LONG = 0;
    let mut y: LONG = 0;
    let mut tmp: RECT = core::mem::zeroed();
    let shadow: i32 = 4;

    if pagesetup_get_orientation(data) as i32 == (DMORIENT_LANDSCAPE as i32) {
        width = (*data).rtDrawRect.right - (*data).rtDrawRect.left;
        height = (*pagesetup_get_papersize_pt(data)).y * width / (*pagesetup_get_papersize_pt(data)).x;
    } else {
        height = (*data).rtDrawRect.bottom - (*data).rtDrawRect.top;
        width = (*pagesetup_get_papersize_pt(data)).x * height / (*pagesetup_get_papersize_pt(data)).y;
    }
    x = ((*data).rtDrawRect.right + (*data).rtDrawRect.left - width) / 2;
    y = ((*data).rtDrawRect.bottom + (*data).rtDrawRect.top - height) / 2;

    MoveWindow(
        GetDlgItem((*data).hDlg, (rct2 as i32)),
        (x + width) as i32,
        (y + shadow as LONG) as i32,
        shadow,
        height as i32,
        (FALSE) as BOOL,
    );
    MoveWindow(
        GetDlgItem((*data).hDlg, (rct3 as i32)),
        (x + shadow as LONG) as i32,
        (y + height) as i32,
        width as i32,
        shadow,
        (FALSE) as BOOL,
    );
    MoveWindow(
        GetDlgItem((*data).hDlg, (rct1 as i32)),
        x as i32,
        y as i32,
        width as i32,
        height as i32,
        (FALSE) as BOOL,
    );

    tmp = (*data).rtDrawRect;
    tmp.right += shadow as LONG;
    tmp.bottom += shadow as LONG;
    InvalidateRect((*data).hDlg, &raw mut tmp as LPCRECT, (TRUE) as BOOL);
}

unsafe extern "C" fn element_from_margin_id(rc: *mut RECT, id: WORD) -> *mut LONG {
    match (id as core::ffi::c_int) as u32 {
        edt4 => return core::ptr::addr_of_mut!((*rc).left),
        edt5 => return core::ptr::addr_of_mut!((*rc).top),
        edt6 => return core::ptr::addr_of_mut!((*rc).right),
        edt7 => return core::ptr::addr_of_mut!((*rc).bottom),
        _ => {}
    }
    return core::ptr::null_mut::<LONG>();
}

unsafe extern "C" fn update_margin_edits(
    hDlg: HWND,
    data: *const pagesetup_data,
    id: WORD,
) {
    let mut str: [WCHAR; 100] = [0; 100];
    let mut idx: WORD = 0;
    idx = edt4 as WORD;
    while idx as core::ffi::c_int <= (edt7 as i32) {
        if id as core::ffi::c_int == 0
            || id as core::ffi::c_int == idx as core::ffi::c_int
        {
            size2str(
                data,
                *element_from_margin_id(pagesetup_get_margin_rect(data), idx) as DWORD,
                core::ptr::addr_of_mut!(str) as LPWSTR,
            );
            SetDlgItemTextW(
                hDlg,
                idx as core::ffi::c_int,
                core::ptr::addr_of_mut!(str) as *mut WCHAR as LPCWSTR,
            );
        }
        idx = idx.wrapping_add(1);
    }
}

unsafe extern "C" fn margin_edit_notification(hDlg: HWND, data: *const pagesetup_data, msg: WORD, id: WORD) {
    match (msg) as u32 {
        EN_CHANGE => {
            let mut buf: [WCHAR; 10] = [0; 10];
            let mut val: LONG = 0;
            let value: *mut LONG = element_from_margin_id(pagesetup_get_margin_rect(data), id);

            if GetDlgItemTextW(hDlg, id as ::core::ffi::c_int, buf.as_mut_ptr(), ARRAY_SIZE!(buf) as ::core::ffi::c_int) != 0 {
                let mut end: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
                let decimal: WCHAR = get_decimal_sep();

                val = wcstol(buf.as_mut_ptr(), ::core::ptr::addr_of_mut!(end), 10 as ::core::ffi::c_int) as LONG;
                if end != buf.as_mut_ptr() || *end as ::core::ffi::c_int == decimal as ::core::ffi::c_int {
                    let mut mult: ::core::ffi::c_int = if is_metric(data) != 0 {
                        100
                    } else {
                        1000
                    };
                    val *= mult as LONG;
                    if *end as ::core::ffi::c_int == decimal as ::core::ffi::c_int {
                        while mult > 1 {
                            end = end.offset(1);
                            mult /= 10;
                            if iswdigit(*end) != 0 {
                                val += ((*end as ::core::ffi::c_int - '0' as ::core::ffi::c_int) * mult) as LONG;
                            } else {
                                break;
                            }
                        }
                    }
                }
            }
            *value = val;
            return;
        }

        EN_KILLFOCUS => {
            update_margin_edits(hDlg, data, id);
            return;
        }

        _ => {}
    }
}

unsafe extern "C" fn set_margin_groupbox_title(mut hDlg: HWND, mut data: *const pagesetup_data) {
    let mut title: [WCHAR; 256] = [0; 256];
    if LoadStringW(
        COMDLG32_hInstance,
        (if is_metric(data) != 0 {
            PD32_MARGINS_IN_MILLIMETERS
        } else {
            PD32_MARGINS_IN_INCHES
        }) as UINT,
        core::ptr::addr_of_mut!(title) as LPWSTR,
        ARRAY_SIZE!(title) as ::core::ffi::c_int,
    ) != 0
    {
        SetDlgItemTextW(hDlg, (grp4 as i32), core::ptr::addr_of_mut!(title) as *mut WCHAR as LPCWSTR);
    }
}

unsafe extern "C" fn pagesetup_update_orientation_buttons(hDlg: HWND, data: *const pagesetup_data) {
    if pagesetup_get_orientation(data) as i32 == (DMORIENT_LANDSCAPE as i32) {
        CheckRadioButton(hDlg, (rad1 as i32), (rad2 as i32), (rad2 as i32));
    } else {
        CheckRadioButton(hDlg, (rad1 as i32), (rad2 as i32), (rad1 as i32));
    }
}

unsafe extern "C" fn pagesetup_printer_properties(mut hDlg: HWND, mut data: *mut pagesetup_data) {
    let mut hprn: HANDLE = core::ptr::null_mut::<core::ffi::c_void>();
    let mut devname: LPWSTR = core::ptr::null_mut::<WCHAR>();
    let mut dm: *mut DEVMODEW = core::ptr::null_mut::<DEVMODEW>();
    let mut count: LRESULT = 0;
    let mut i: core::ffi::c_int = 0;

    devname = pagesetup_get_devname(data) as LPWSTR;

    if OpenPrinterW(
        devname,
        core::ptr::addr_of_mut!(hprn),
        core::ptr::null_mut::<_PRINTER_DEFAULTSW>(),
    ) == 0
    {
        FIXME!("Call to OpenPrinter did not succeed!\n");
        pagesetup_release_a_devname(data, devname as *mut WCHAR);
        return;
    }

    dm = pagesetup_get_devmode(data);
    DocumentPropertiesW(
        hDlg,
        hprn,
        devname,
        dm as PDEVMODEW,
        dm as PDEVMODEW,
        (DM_IN_BUFFER | DM_OUT_BUFFER | DM_IN_PROMPT) as DWORD,
    );
    pagesetup_set_devmode(data, dm);
    pagesetup_release_devmode(data, dm);
    pagesetup_release_a_devname(data, devname as *mut WCHAR);
    ClosePrinter(hprn);

    /* Changing paper */
    pagesetup_update_papersize(data);
    pagesetup_update_orientation_buttons(hDlg, data);

    /* Changing paper preview */
    pagesetup_change_preview(data);

    /* Selecting paper in combo */
    count = SendDlgItemMessageW(
        hDlg,
        (cmb2 as i32),
        CB_GETCOUNT as UINT,
        0 as WPARAM,
        0 as LPARAM,
    );
    if count != CB_ERR as LRESULT {
        let mut paperword: WORD = pagesetup_get_papersize(data);
        i = 0 as core::ffi::c_int;
        while (i as LRESULT) < count {
            if SendDlgItemMessageW(
                hDlg,
                (cmb2 as i32),
                CB_GETITEMDATA as UINT,
                i as WPARAM,
                0 as LPARAM,
            ) == paperword as LRESULT
            {
                SendDlgItemMessageW(
                    hDlg,
                    (cmb2 as i32),
                    CB_SETCURSEL as UINT,
                    i as WPARAM,
                    0 as LPARAM,
                );
                break;
            }
            i += 1;
        }
    }
}

unsafe extern "C" fn pagesetup_wm_command(
    mut hDlg: HWND,
    mut wParam: WPARAM,
    mut lParam: LPARAM,
    mut data: *mut pagesetup_data,
) -> BOOL {
    let mut msg: WORD = (wParam >> 16 as ::core::ffi::c_int & 0xffff as DWORD_PTR) as WORD;
    let mut id: WORD = (wParam & 0xffff as DWORD_PTR) as WORD;
    WINE_TRACE!("loword (lparam) %d, wparam 0x%Ix, lparam %08Ix\n", (lParam as DWORD_PTR & 0xffff as DWORD_PTR) as WORD as ::core::ffi::c_int, wParam, lParam);
    match (id as ::core::ffi::c_int) as u32 {
        IDOK => {
            EndDialog(hDlg, (TRUE) as INT_PTR);
            return (TRUE) as BOOL;
        }
        IDCANCEL => {
            EndDialog(hDlg, (FALSE) as INT_PTR);
            return (FALSE) as BOOL;
        }
        psh3 => {
            pagesetup_change_printer_dialog(hDlg, data);
            return (TRUE) as BOOL;
        }
        rad1 | rad2 => {
            if id as ::core::ffi::c_int == (rad1 as i32)
                && pagesetup_get_orientation(data) as ::core::ffi::c_int == (DMORIENT_LANDSCAPE as i32)
                || id as ::core::ffi::c_int == (rad2 as i32)
                    && pagesetup_get_orientation(data) as ::core::ffi::c_int == (DMORIENT_PORTRAIT as i32)
            {
                pagesetup_set_orientation(
                    data,
                    (if id as ::core::ffi::c_int == (rad1 as i32) {
                        DMORIENT_PORTRAIT
                    } else {
                        DMORIENT_LANDSCAPE
                    }) as WORD,
                );
                pagesetup_update_papersize(data);
                rotate_rect(
                    pagesetup_get_margin_rect(data),
                    (id as ::core::ffi::c_int == (rad2 as i32)) as ::core::ffi::c_int,
                );
                update_margin_edits(hDlg, data, 0 as WORD);
                pagesetup_change_preview(data);
            }
        }
        cmb1 => {
            if msg as ::core::ffi::c_int == (CBN_SELCHANGE as i32) {
                let mut name: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
                let mut index: INT = SendDlgItemMessageW(
                    hDlg,
                    id as ::core::ffi::c_int,
                    CB_GETCURSEL as UINT,
                    0 as WPARAM,
                    0 as LPARAM,
                ) as INT;
                let mut length: INT = SendDlgItemMessageW(
                    hDlg,
                    id as ::core::ffi::c_int,
                    CB_GETLBTEXTLEN as UINT,
                    index as WPARAM,
                    0 as LPARAM,
                ) as INT;
                name = malloc(
                    (::core::mem::size_of::<WCHAR>() as size_t).wrapping_mul(
                        (length as ::core::ffi::c_int + 1) as size_t,
                    ),
                ) as *mut WCHAR;
                SendDlgItemMessageW(
                    hDlg,
                    id as ::core::ffi::c_int,
                    CB_GETLBTEXT as UINT,
                    index as WPARAM,
                    name as LPARAM,
                );
                pagesetup_change_printer(name as LPWSTR, data);
                pagesetup_init_combos(hDlg, data);
                free(name as *mut ::core::ffi::c_void);
            }
        }
        cmb2 => {
            if msg as ::core::ffi::c_int == (CBN_SELCHANGE as i32) {
                let mut paperword: DWORD = SendDlgItemMessageW(
                    hDlg,
                    (cmb2 as i32),
                    CB_GETITEMDATA as UINT,
                    SendDlgItemMessageW(
                        hDlg,
                        (cmb2 as i32),
                        CB_GETCURSEL as UINT,
                        0 as WPARAM,
                        0 as LPARAM,
                    ) as WPARAM,
                    0 as LPARAM,
                ) as DWORD;
                if paperword != CB_ERR as DWORD {
                    pagesetup_set_papersize(data, paperword as WORD);
                    pagesetup_update_papersize(data);
                    pagesetup_change_preview(data);
                } else { WINE_FIXME!("could not get dialog text for papersize cmbbox?\n"); }
            }
        }
        cmb3 => {
            if msg as ::core::ffi::c_int == (CBN_SELCHANGE as i32) {
                let mut source: WORD = SendDlgItemMessageW(
                    hDlg,
                    (cmb3 as i32),
                    CB_GETITEMDATA as UINT,
                    SendDlgItemMessageW(
                        hDlg,
                        (cmb3 as i32),
                        CB_GETCURSEL as UINT,
                        0 as WPARAM,
                        0 as LPARAM,
                    ) as WPARAM,
                    0 as LPARAM,
                ) as WORD;
                pagesetup_set_defaultsource(data, source);
            }
        }
        psh2 => {
            pagesetup_printer_properties(hDlg, data);
        }
        edt4 | edt5 | edt6 | edt7 => {
            margin_edit_notification(hDlg, data, msg, id);
        }
        _ => {}
    }
    InvalidateRect(
        GetDlgItem(hDlg, (rct1 as i32)),
        ::core::ptr::null::<RECT>(),
        (TRUE) as BOOL,
    );
    return (FALSE) as BOOL;
}

unsafe extern "C" fn default_page_paint_hook(hwndDlg: HWND, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, data: *const pagesetup_data) -> UINT_PTR {
    let lprc: LPRECT = lParam as LPRECT;
    let hdc: HDC = wParam as HDC;
    let mut hpen: HPEN = core::ptr::null_mut();
    let mut holdpen: HPEN = core::ptr::null_mut();
    let mut lf: LOGFONTW = core::mem::zeroed();
    let mut hfont: HFONT = core::ptr::null_mut();
    let mut holdfont: HFONT = core::ptr::null_mut();
    let mut oldbkmode: INT = 0;

    /* Call user paint hook if enable */
    if (pagesetup_get_flags(data) & PSD_ENABLEPAGEPAINTHOOK) != 0 {
        if pagesetup_get_hook(data, page_paint_hook).unwrap_unchecked()(hwndDlg, uMsg, wParam, lParam) != 0 {
            return TRUE as UINT_PTR;
        }
    }

    match uMsg {
        /* LPPAGESETUPDLG in lParam */
        WM_PSD_PAGESETUPDLG |
        /* Inform about the sample page rectangle */
        WM_PSD_FULLPAGERECT |
        /* Inform about the margin rectangle */
        WM_PSD_MINMARGINRECT => {
            return FALSE as UINT_PTR;
        }

        /* Draw dashed rectangle showing margins */
        WM_PSD_MARGINRECT => {
            hpen = CreatePen((PS_DASH as i32), 1, GetSysColor((COLOR_3DSHADOW as i32)) as COLORREF);
            holdpen = SelectObject(hdc, hpen as HGDIOBJ) as HPEN;
            Rectangle(hdc, (*lprc).left as ::core::ffi::c_int, (*lprc).top as ::core::ffi::c_int, (*lprc).right as ::core::ffi::c_int, (*lprc).bottom as ::core::ffi::c_int);
            DeleteObject(SelectObject(hdc, holdpen as HGDIOBJ));
            return TRUE as UINT_PTR;
        }

        /* Draw the fake document */
        WM_PSD_GREEKTEXTRECT => {
            /* select a nice scalable font, because we want the text really small */
            SystemParametersInfoW(SPI_GETICONTITLELOGFONT, core::mem::size_of::<LOGFONTW>() as UINT, &raw mut lf as PVOID, 0);
            lf.lfHeight = 6; /* value chosen based on visual effect */
            hfont = CreateFontIndirectW(&raw mut lf);
            holdfont = SelectObject(hdc, hfont as HGDIOBJ) as HFONT;

            /* if text not loaded, then do so now */
            if wszFakeDocumentText[0 as usize] == '\0' as WCHAR {
                LoadStringW(COMDLG32_hInstance,
                    IDS_FAKEDOCTEXT,
                    (&raw mut wszFakeDocumentText) as LPWSTR,
                    ARRAY_SIZE!(wszFakeDocumentText) as ::core::ffi::c_int);
            }

            oldbkmode = SetBkMode(hdc, (TRANSPARENT as i32)) as INT;
            DrawTextW(hdc, (&raw mut wszFakeDocumentText) as LPCWSTR, -(1 as ::core::ffi::c_int), lprc, (DT_TOP | DT_LEFT | DT_NOPREFIX | DT_WORDBREAK) as UINT);
            SetBkMode(hdc, oldbkmode as ::core::ffi::c_int);

            DeleteObject(SelectObject(hdc, holdfont as HGDIOBJ));
            return TRUE as UINT_PTR;
        }

        /* Envelope stamp */
        WM_PSD_ENVSTAMPRECT |
        /* Return address */
        WM_PSD_YAFULLPAGERECT => {
            FIXME!("envelope/stamp is not implemented\n");
            return FALSE as UINT_PTR;
        }

        _ => {
            FIXME!("Unknown message %x\n", uMsg);
            return FALSE as UINT_PTR;
        }
    }
    return TRUE as UINT_PTR;
}

unsafe extern "system" fn PRINTDLG_PagePaintProc(hWnd: HWND, uMsg: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT {
    let mut ps: PAINTSTRUCT = core::mem::zeroed();
    let mut rcClient: RECT = core::mem::zeroed();
    let mut rcMargin: RECT = core::mem::zeroed();
    let mut hpen: HPEN = core::ptr::null_mut();
    let mut holdpen: HPEN = core::ptr::null_mut();
    let mut hdc: HDC = core::ptr::null_mut();
    let mut hbrush: HBRUSH = core::ptr::null_mut();
    let mut holdbrush: HBRUSH = core::ptr::null_mut();
    let mut data: *mut pagesetup_data = core::ptr::null_mut();
    let mut papersize: ::core::ffi::c_int = 0;
    let mut orientation: ::core::ffi::c_int = 0;
    let mut scalx: ::core::ffi::c_double;
    let mut scaly: ::core::ffi::c_double;

    if uMsg != WM_PAINT as UINT {
        return CallWindowProcA(lpfnStaticWndProc, hWnd, uMsg, wParam, lParam);
    }

    /* Processing WM_PAINT message */
    data = GetPropW(hWnd, core::ptr::addr_of!(pagesetupdlg_prop) as LPCWSTR) as *mut pagesetup_data;
    if data.is_null() {
        WARN!("__WINE_PAGESETUPDLGDATA prop not set?\n");
        return (FALSE) as LRESULT;
    }
    if default_page_paint_hook(
        hWnd,
        WM_PSD_PAGESETUPDLG as UINT,
        (MAKELONG!(papersize, orientation)) as WPARAM,
        pagesetup_get_dlg_struct(data),
        data,
    ) != 0
    {
        return (FALSE) as LRESULT;
    }

    hdc = BeginPaint(hWnd, &mut ps);
    GetClientRect(hWnd, &mut rcClient);

    scalx = rcClient.right as ::core::ffi::c_double / (*pagesetup_get_papersize_pt(data)).x as ::core::ffi::c_double;
    scaly = rcClient.bottom as ::core::ffi::c_double / (*pagesetup_get_papersize_pt(data)).y as ::core::ffi::c_double;
    rcMargin = rcClient;

    rcMargin.left = (rcMargin.left as ::core::ffi::c_double
        + (*pagesetup_get_margin_rect(data)).left as ::core::ffi::c_double * scalx) as LONG;
    rcMargin.top = (rcMargin.top as ::core::ffi::c_double
        + (*pagesetup_get_margin_rect(data)).top as ::core::ffi::c_double * scaly) as LONG;
    rcMargin.right = (rcMargin.right as ::core::ffi::c_double
        - (*pagesetup_get_margin_rect(data)).right as ::core::ffi::c_double * scalx) as LONG;
    rcMargin.bottom = (rcMargin.bottom as ::core::ffi::c_double
        - (*pagesetup_get_margin_rect(data)).bottom as ::core::ffi::c_double * scaly) as LONG;

    /* if the space is too small then we make sure to not draw anything */
    rcMargin.left = core::cmp::min(rcMargin.left, rcMargin.right);
    rcMargin.top = core::cmp::min(rcMargin.top, rcMargin.bottom);

    if default_page_paint_hook(
        hWnd,
        WM_PSD_FULLPAGERECT as UINT,
        hdc as WPARAM,
        &mut rcClient as *mut RECT as LPARAM,
        data,
    ) == 0
        && default_page_paint_hook(
            hWnd,
            WM_PSD_MINMARGINRECT as UINT,
            hdc as WPARAM,
            &mut rcMargin as *mut RECT as LPARAM,
            data,
        ) == 0
    {
        /* fill background */
        hbrush = GetSysColorBrush((COLOR_3DHIGHLIGHT as i32));
        FillRect(hdc, &mut rcClient as *mut RECT as LPCRECT, hbrush);
        holdbrush = SelectObject(hdc, hbrush as HGDIOBJ) as HBRUSH;

        hpen = CreatePen(
            (PS_SOLID as i32),
            1,
            GetSysColor((COLOR_3DSHADOW as i32)) as COLORREF,
        );
        holdpen = SelectObject(hdc, hpen as HGDIOBJ) as HPEN;

        /* paint left edge */
        MoveToEx(hdc, rcClient.left, rcClient.top, core::ptr::null_mut());
        LineTo(hdc, rcClient.left, rcClient.bottom - 1);

        /* paint top edge */
        MoveToEx(hdc, rcClient.left, rcClient.top, core::ptr::null_mut());
        LineTo(hdc, rcClient.right, rcClient.top);

        hpen = CreatePen(
            (PS_SOLID as i32),
            1,
            GetSysColor((COLOR_3DDKSHADOW as i32)) as COLORREF,
        );
        DeleteObject(SelectObject(hdc, hpen as HGDIOBJ));

        /* paint right edge */
        MoveToEx(hdc, rcClient.right - 1, rcClient.top, core::ptr::null_mut());
        LineTo(hdc, rcClient.right - 1, rcClient.bottom);

        /* paint bottom edge */
        MoveToEx(hdc, rcClient.left, rcClient.bottom - 1, core::ptr::null_mut());
        LineTo(hdc, rcClient.right, rcClient.bottom - 1);

        DeleteObject(SelectObject(hdc, holdpen as HGDIOBJ));
        DeleteObject(SelectObject(hdc, holdbrush as HGDIOBJ));

        default_page_paint_hook(
            hWnd,
            WM_PSD_MARGINRECT as UINT,
            hdc as WPARAM,
            &mut rcMargin as *mut RECT as LPARAM,
            data,
        );

        /* give text a bit of a space from the frame */
        InflateRect(&mut rcMargin, -2, -2);

        /* if the space is too small then we make sure to not draw anything */
        rcMargin.left = core::cmp::min(rcMargin.left, rcMargin.right);
        rcMargin.top = core::cmp::min(rcMargin.top, rcMargin.bottom);

        default_page_paint_hook(
            hWnd,
            WM_PSD_GREEKTEXTRECT as UINT,
            hdc as WPARAM,
            &mut rcMargin as *mut RECT as LPARAM,
            data,
        );
    }

    EndPaint(hWnd, &mut ps);
    return (FALSE) as LRESULT;
}

unsafe extern "system" fn pagesetup_margin_editproc(hwnd: HWND, msg: UINT, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if msg == WM_CHAR {
        let decimal: WCHAR = get_decimal_sep();
        let wc: WCHAR = wparam as WCHAR;
        if iswdigit(wc as wint_t) == 0 && wc != decimal && (wc as i32) != (VK_BACK as i32) {
            return 0;
        }
    }
    return CallWindowProcW(edit_wndproc, hwnd, msg, wparam, lparam);
}

unsafe extern "C" fn subclass_margin_edits(mut hDlg: HWND) {
    let mut id: ::core::ffi::c_int = 0;
    let mut old_proc: WNDPROC = None;
    id = (edt4 as i32);
    while id <= (edt7 as ::core::ffi::c_int) {
        old_proc = ::core::mem::transmute::<LONG_PTR, WNDPROC>(
            SetWindowLongPtrW(
                GetDlgItem(hDlg, id),
                GWLP_WNDPROC,
                (pagesetup_margin_editproc as ULONG_PTR) as LONG_PTR,
            ),
        );
        InterlockedCompareExchangePointer(
            ::core::ptr::addr_of_mut!(edit_wndproc) as *mut *mut ::core::ffi::c_void,
            ::core::mem::transmute::<WNDPROC, *mut ::core::ffi::c_void>(old_proc),
            core::ptr::null_mut(),
        );
        id += 1;
    }
}

unsafe extern "system" fn pagesetup_dlg_proc(
    hDlg: HWND,
    uMsg: UINT,
    wParam: WPARAM,
    lParam: LPARAM,
) -> INT_PTR {
    let mut data: *mut pagesetup_data = core::ptr::null_mut();
    let mut res: INT_PTR = FALSE as INT_PTR;
    let mut hDrawWnd: HWND = core::ptr::null_mut();

    if uMsg == WM_INITDIALOG as UINT { /*Init dialog*/
        data = lParam as *mut pagesetup_data;
        (*data).hDlg = hDlg;

        hDrawWnd = GetDlgItem(hDlg, (rct1 as i32));

        SetPropW(hDlg, core::ptr::addr_of!(pagesetupdlg_prop) as LPCWSTR, data as HANDLE);
        SetPropW(hDrawWnd, core::ptr::addr_of!(pagesetupdlg_prop) as LPCWSTR, data as HANDLE);
        GetWindowRect(hDrawWnd, core::ptr::addr_of_mut!((*data).rtDrawRect)); /* Calculating rect in client coordinates where paper draws */
        MapWindowPoints(core::ptr::null_mut(), hDlg, core::ptr::addr_of_mut!((*data).rtDrawRect) as LPPOINT, 2 as UINT);
        lpfnStaticWndProc = core::mem::transmute::<isize, WNDPROC>((SetWindowLongPtrW(
            hDrawWnd,
            GWLP_WNDPROC,
            PRINTDLG_PagePaintProc as ULONG_PTR as LONG_PTR,
        )) as _);

        /* FIXME: Paint hook. Must it be at begin of initialization or at end? */
        res = TRUE as INT_PTR;
        if (pagesetup_get_flags(data) & PSD_ENABLEPAGESETUPHOOK) != 0 {
            if pagesetup_get_hook(data, page_setup_hook).unwrap_unchecked()(
                hDlg,
                uMsg,
                wParam,
                pagesetup_get_dlg_struct(data),
            ) == 0
            {
                FIXME!("Setup page hook failed?\n");
            }
        }

        /* if printer button disabled */
        if (pagesetup_get_flags(data) & PSD_DISABLEPRINTER) != 0 {
            EnableWindow(GetDlgItem(hDlg, (psh3 as i32)), (FALSE) as BOOL);
        }
        /* if margin edit boxes disabled */
        if (pagesetup_get_flags(data) & PSD_DISABLEMARGINS) != 0 {
            EnableWindow(GetDlgItem(hDlg, (edt4 as i32)), (FALSE) as BOOL);
            EnableWindow(GetDlgItem(hDlg, (edt5 as i32)), (FALSE) as BOOL);
            EnableWindow(GetDlgItem(hDlg, (edt6 as i32)), (FALSE) as BOOL);
            EnableWindow(GetDlgItem(hDlg, (edt7 as i32)), (FALSE) as BOOL);
        }

        /* Set orientation radiobuttons properly */
        pagesetup_update_orientation_buttons(hDlg, data);

        /* if orientation disabled */
        if (pagesetup_get_flags(data) & PSD_DISABLEORIENTATION) != 0 {
            EnableWindow(GetDlgItem(hDlg, (rad1 as i32)), (FALSE) as BOOL);
            EnableWindow(GetDlgItem(hDlg, (rad2 as i32)), (FALSE) as BOOL);
        }

        /* We fill them out enabled or not */
        if (pagesetup_get_flags(data) & PSD_MARGINS) == 0 {
            /* default is 1 inch */
            let mut size: LONG = thousandths_inch_to_size(data, 1000);
            SetRect(
                pagesetup_get_margin_rect(data) as LPRECT,
                size,
                size,
                size,
                size,
            );
        }
        update_margin_edits(hDlg, data, 0 as WORD);
        subclass_margin_edits(hDlg);
        set_margin_groupbox_title(hDlg, data);

        /* if paper disabled */
        if (pagesetup_get_flags(data) & PSD_DISABLEPAPER) != 0 {
            EnableWindow(GetDlgItem(hDlg, (cmb2 as i32)), (FALSE) as BOOL);
            EnableWindow(GetDlgItem(hDlg, (cmb3 as i32)), (FALSE) as BOOL);
        }

        /* filling combos: printer, paper, source. selecting current printer (from DEVMODEA) */
        pagesetup_init_combos(hDlg, data);
        pagesetup_update_papersize(data);
        pagesetup_set_defaultsource(data, DMBIN_FORMSOURCE as WORD); /* FIXME: This is the auto select bin. Is this correct? */

        /* Drawing paper prev */
        pagesetup_change_preview(data);
        return TRUE as INT_PTR;
    } else {
        data = GetPropW(hDlg, core::ptr::addr_of!(pagesetupdlg_prop) as LPCWSTR) as *mut pagesetup_data;
        if data.is_null() {
            WARN!("__WINE_PAGESETUPDLGDATA prop not set?\n");
            return FALSE as INT_PTR;
        }
        if (pagesetup_get_flags(data) & PSD_ENABLEPAGESETUPHOOK) != 0 {
            res = pagesetup_get_hook(data, page_setup_hook).unwrap_unchecked()(
                hDlg, uMsg, wParam, lParam,
            ) as INT_PTR;
            if res != 0 {
                return res;
            }
        }
    }
    match uMsg {
        WM_COMMAND => {
            return pagesetup_wm_command(hDlg, wParam, lParam, data) as INT_PTR;
        }
        _ => {}
    }
    return FALSE as INT_PTR;
}

unsafe extern "C" fn get_default_printer() -> *mut WCHAR {
    let mut name: *mut WCHAR = core::ptr::null_mut();
    let mut len: DWORD = 0;

    GetDefaultPrinterW(core::ptr::null_mut(), core::ptr::addr_of_mut!(len));
    if len != 0 {
        name = malloc(len as usize * core::mem::size_of::<WCHAR>()) as *mut WCHAR;
        GetDefaultPrinterW(name, core::ptr::addr_of_mut!(len));
    }
    return name;
}

unsafe extern "C" fn pagesetup_dump_dlg_struct(data: *const pagesetup_data) {
    if ((TRACE_ON!(__wine_dbch_commdlg)) != 0) {
        let mut flagstr: [::core::ffi::c_char; 1000] = [0; 1000];
        let mut pflag: *const pd_flags = &raw const psd_flags as *const pd_flags;
        while !(*pflag).name.is_null() {
            if pagesetup_get_flags(data) & (*pflag).flag != 0 {
                strcat(
                    &raw mut flagstr as *mut ::core::ffi::c_char,
                    (*pflag).name as *const ::core::ffi::c_char,
                );
                strcat(
                    &raw mut flagstr as *mut ::core::ffi::c_char,
                    b"|\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            pflag = pflag.offset(1);
        }
    }
}

unsafe extern "C" fn pagesetup_get_template(data: *mut pagesetup_data) -> *mut core::ffi::c_void {
    let mut res: HRSRC = core::ptr::null_mut();
    let mut tmpl_handle: HGLOBAL = core::ptr::null_mut();

    if pagesetup_get_flags(data) & PSD_ENABLEPAGESETUPTEMPLATEHANDLE != 0 {
        tmpl_handle = (*(*data).u.dlgw).hPageSetupTemplate;
    } else if pagesetup_get_flags(data) & PSD_ENABLEPAGESETUPTEMPLATE != 0 {
        if (*data).unicode != 0 {
            res = FindResourceW(
                (*(*data).u.dlgw).hInstance as HMODULE,
                (*(*data).u.dlgw).lpPageSetupTemplateName,
                RT_DIALOG as LPWSTR as LPCWSTR,
            );
        } else {
            res = FindResourceA(
                (*(*data).u.dlga).hInstance as HMODULE,
                (*(*data).u.dlga).lpPageSetupTemplateName,
                RT_DIALOG as LPSTR as LPCSTR,
            );
        }
        tmpl_handle = LoadResource((*(*data).u.dlgw).hInstance, res);
    } else {
        res = FindResourceW(
            COMDLG32_hInstance as HMODULE,
            MAKEINTRESOURCEW!(PAGESETUPDLGORD) as LPWSTR as LPCWSTR,
            RT_DIALOG as LPWSTR as LPCWSTR,
        );
        tmpl_handle = LoadResource(COMDLG32_hInstance, res);
    }
    return LockResource(tmpl_handle) as *mut core::ffi::c_void;
}

unsafe extern "C" fn pagesetup_common(data: *mut pagesetup_data) -> BOOL {
    let mut ret: BOOL = 0;
    let mut tmpl: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    if pagesetup_get_dlg_struct(data) == 0 {
        COMDLG32_SetCommDlgExtendedError(CDERR_INITIALIZATION);
        return (FALSE) as BOOL;
    }
    pagesetup_dump_dlg_struct(data);
    if (*(*data).u.dlgw).lStructSize as usize != ::core::mem::size_of::<PAGESETUPDLGW>() as usize {
        COMDLG32_SetCommDlgExtendedError(CDERR_STRUCTSIZE);
        return (FALSE) as BOOL;
    }
    if (pagesetup_get_flags(data) & PSD_ENABLEPAGEPAINTHOOK) != 0
        && pagesetup_get_hook(data, page_paint_hook).is_none()
    {
        COMDLG32_SetCommDlgExtendedError(CDERR_NOHOOK);
        return (FALSE) as BOOL;
    }
    if (pagesetup_get_flags(data) & (PSD_INTHOUSANDTHSOFINCHES | PSD_INHUNDREDTHSOFMILLIMETERS)) == 0 {
        (*(*data).u.dlgw).Flags |= if is_default_metric() != 0 {
            PSD_INHUNDREDTHSOFMILLIMETERS
        } else {
            PSD_INTHOUSANDTHSOFINCHES
        };
    }
    if (*(*data).u.dlgw).hDevMode.is_null() || (*(*data).u.dlgw).hDevNames.is_null() {
        let def: *mut WCHAR = get_default_printer();
        if def.is_null() {
            if (pagesetup_get_flags(data) & PSD_NOWARNING) == 0 {
                let mut errstr: [WCHAR; 256] = [0; 256];
                LoadStringW(
                    COMDLG32_hInstance,
                    PD32_NO_DEFAULT_PRINTER as UINT,
                    errstr.as_mut_ptr(),
                    255 as ::core::ffi::c_int,
                );
                MessageBoxW(
                    (*(*data).u.dlgw).hwndOwner,
                    errstr.as_mut_ptr() as LPCWSTR,
                    core::ptr::null(),
                    (MB_OK | MB_ICONERROR) as UINT,
                );
            }
            COMDLG32_SetCommDlgExtendedError(PDERR_NODEFAULTPRN as DWORD);
            return (FALSE) as BOOL;
        }
        pagesetup_change_printer(def as LPWSTR, data);
        free(def as *mut ::core::ffi::c_void);
    }
    if (pagesetup_get_flags(data) & PSD_RETURNDEFAULT) != 0 {
        pagesetup_update_papersize(data);
        return (TRUE) as BOOL;
    }
    tmpl = pagesetup_get_template(data);
    ret = (DialogBoxIndirectParamW(
        (*(*data).u.dlgw).hInstance,
        tmpl as LPCDLGTEMPLATE,
        (*(*data).u.dlgw).hwndOwner,
        Some(pagesetup_dlg_proc as unsafe extern "system" fn(HWND, UINT, WPARAM, LPARAM) -> INT_PTR),
        data as LPARAM,
    ) > 0) as ::core::ffi::c_int as BOOL;
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn PageSetupDlgA(setupdlg: LPPAGESETUPDLGA) -> BOOL {
    let mut data: pagesetup_data = core::mem::zeroed();

    data.unicode = FALSE as BOOL;
    data.u.dlga = setupdlg;

    return pagesetup_common(core::ptr::addr_of_mut!(data));
}

#[no_mangle]
pub unsafe extern "system" fn PageSetupDlgW(setupdlg: LPPAGESETUPDLGW) -> BOOL {
    let mut data: pagesetup_data = core::mem::zeroed();

    data.unicode = (TRUE as i32);
    data.u.dlgw = setupdlg;

    return pagesetup_common(core::ptr::addr_of_mut!(data));
}

unsafe extern "C" fn pdlgex_to_pdlg(mut pdlgex: *const PRINTDLGEXW, mut pdlg: *mut PRINTDLGW) {
    (*pdlg).lStructSize = ::core::mem::size_of::<PRINTDLGW>() as DWORD;
    (*pdlg).hwndOwner = (*pdlgex).hwndOwner;
    (*pdlg).hDevMode = (*pdlgex).hDevMode;
    (*pdlg).hDevNames = (*pdlgex).hDevNames;
    (*pdlg).hDC = (*pdlgex).hDC;
    (*pdlg).Flags = (*pdlgex).Flags;
    if ((*pdlgex).Flags & (PD_NOPAGENUMS as DWORD)) != 0
        || (*pdlgex).nPageRanges == 0
        || (*pdlgex).lpPageRanges.is_null()
    {
        (*pdlg).nFromPage = 0 as WORD;
        (*pdlg).nToPage = 65534 as WORD;
    } else {
        (*pdlg).nFromPage = (*(*pdlgex)
            .lpPageRanges
            .offset(0 as isize))
        .nFromPage as WORD;
        (*pdlg).nToPage = (*(*pdlgex)
            .lpPageRanges
            .offset(0 as isize))
        .nToPage as WORD;
    }
    (*pdlg).nMinPage = (*pdlgex).nMinPage as WORD;
    (*pdlg).nMaxPage = (*pdlgex).nMaxPage as WORD;
    (*pdlg).nCopies = (*pdlgex).nCopies as WORD;
    (*pdlg).hInstance = (*pdlgex).hInstance;
    (*pdlg).lCustData = 0 as LPARAM;
    (*pdlg).lpfnPrintHook = None;
    (*pdlg).lpfnSetupHook = None;
    (*pdlg).lpPrintTemplateName = (*pdlgex).lpPrintTemplateName;
    (*pdlg).lpSetupTemplateName = ::core::ptr::null::<WCHAR>();
    (*pdlg).hPrintTemplate = core::ptr::null_mut();
    (*pdlg).hSetupTemplate = core::ptr::null_mut();
}

unsafe extern "C" fn pdlg_to_pdlgex(pdlg: *const PRINTDLGW, pdlgex: *mut PRINTDLGEXW) {
    (*pdlgex).hDevMode = (*pdlg).hDevMode;
    (*pdlgex).hDevNames = (*pdlg).hDevNames;
    (*pdlgex).hDC = (*pdlg).hDC;
    if ((*pdlgex).Flags & (PD_NOPAGENUMS as DWORD)) == 0
        && (*pdlgex).nPageRanges != 0
        && !(*pdlgex).lpPageRanges.is_null()
    {
        (*(*pdlgex)
            .lpPageRanges
            .offset(0 as isize))
        .nFromPage = (*pdlg).nFromPage as DWORD;
        (*(*pdlgex)
            .lpPageRanges
            .offset(0 as isize))
        .nToPage = (*pdlg).nToPage as DWORD;
    }
    (*pdlgex).nMinPage = (*pdlg).nMinPage as DWORD;
    (*pdlgex).nMaxPage = (*pdlg).nMaxPage as DWORD;
    (*pdlgex).nCopies = (*pdlg).nCopies as DWORD;
}

unsafe extern "system" fn pdlgex_hook_proc(hwnd: HWND, msg: UINT, wp: WPARAM, lp: LPARAM) -> UINT_PTR {
    if msg == WM_INITDIALOG {
        let pd: *mut PRINTDLGW = lp as *mut PRINTDLGW;
        let cb: *mut callback_data = (*pd).lCustData as *mut callback_data;

        if !(*cb).callback.is_null() {
            (*(*(*cb).callback).lpVtbl)
                .SelectionChange
                .unwrap_unchecked()((*cb).callback);
            (*(*(*cb).callback).lpVtbl)
                .InitDone
                .unwrap_unchecked()((*cb).callback);
        }
    } else {
        /* FIXME: store interface pointer somewhere in window properties and call it
        HRESULT hres;
        cb->callback->lpVtbl->HandleMessage(cb->callback, hwnd, msg, wp, lp, &hres);
        */
    }

    return 0;
}

#[no_mangle]
pub unsafe extern "system" fn PrintDlgExA(lppd: LPPRINTDLGEXA) -> HRESULT {
    let mut pbuf: *mut PRINTER_INFO_2A = core::ptr::null_mut();
    let mut dbuf: *mut DRIVER_INFO_3A = core::ptr::null_mut();
    let mut dm: *mut DEVMODEA = core::ptr::null_mut();
    let mut hr: HRESULT = S_OK;
    let mut hprn: HANDLE = core::ptr::null_mut();

    if lppd.is_null()
        || (*lppd).lStructSize as usize != core::mem::size_of::<PRINTDLGEXA>() as usize
    {
        return E_INVALIDARG;
    }

    if IsWindow((*lppd).hwndOwner) == 0 {
        return E_HANDLE;
    }

    if (*lppd).nStartPage != START_PAGE_GENERAL {
        if (*lppd).nPropertyPages == 0 {
            return E_INVALIDARG;
        }

        FIXME!(
            "custom property sheets (%ld at %p) not supported\n",
            (*lppd).nPropertyPages,
            (*lppd).lphPropertyPages,
        );
    }

    /* Use PD_NOPAGENUMS or set nMaxPageRanges and lpPageRanges */
    if ((*lppd).Flags & PD_NOPAGENUMS) == 0
        && ((*lppd).nMaxPageRanges == 0 || (*lppd).lpPageRanges.is_null())
    {
        return E_INVALIDARG;
    }

    if ((*lppd).Flags & PD_RETURNDEFAULT) != 0 {
        if !(*lppd).hDevMode.is_null() || !(*lppd).hDevNames.is_null() {
            WARN!("hDevMode or hDevNames non-zero for PD_RETURNDEFAULT\n");
            COMDLG32_SetCommDlgExtendedError(PDERR_RETDEFFAILURE);
            return E_INVALIDARG;
        }
        if PRINTDLG_OpenDefaultPrinter(core::ptr::addr_of_mut!(hprn)) == 0 {
            WARN!("Can't find default printer\n");
            COMDLG32_SetCommDlgExtendedError(PDERR_NODEFAULTPRN);
            return E_FAIL;
        }

        pbuf = get_printer_infoA(hprn);
        if pbuf.is_null() {
            ClosePrinter(hprn);
            return E_FAIL;
        }

        dbuf = get_driver_infoA(hprn);
        if dbuf.is_null() {
            free(pbuf as *mut core::ffi::c_void);
            COMDLG32_SetCommDlgExtendedError(PDERR_RETDEFFAILURE);
            ClosePrinter(hprn);
            return E_FAIL;
        }
        dm = (*pbuf).pDevMode as *mut DEVMODEA;
    } else {
        let mut pdlg: PRINTDLGA = core::mem::zeroed();
        let mut cb_data: callback_data = callback_data {
            callback: core::ptr::null_mut(),
            object: core::ptr::null_mut(),
        };

        if !(*lppd).lpCallback.is_null() {
            IUnknown_QueryInterface(
                (*lppd).lpCallback as *mut IUnknown,
                core::ptr::addr_of!(IID_IPrintDialogCallback),
                core::ptr::addr_of_mut!(cb_data.callback) as *mut *mut core::ffi::c_void,
            );
            IUnknown_QueryInterface(
                (*lppd).lpCallback as *mut IUnknown,
                core::ptr::addr_of!(IID_IObjectWithSite),
                core::ptr::addr_of_mut!(cb_data.object) as *mut *mut core::ffi::c_void,
            );
        }

        /*
         * PRINTDLGEXA/W and PRINTDLGA/W layout is the same for A and W variants.
         */
        pdlgex_to_pdlg(
            lppd as *const PRINTDLGEXW,
            core::ptr::addr_of_mut!(pdlg) as *mut PRINTDLGW,
        );
        pdlg.Flags |= PD_ENABLEPRINTHOOK;
        pdlg.lpfnPrintHook = Some(pdlgex_hook_proc);
        pdlg.lCustData = core::ptr::addr_of_mut!(cb_data) as LPARAM;

        if PrintDlgA(core::ptr::addr_of_mut!(pdlg)) != 0 {
            pdlg_to_pdlgex(
                core::ptr::addr_of!(pdlg) as *const PRINTDLGW,
                lppd as *mut PRINTDLGEXW,
            );
            (*lppd).dwResultAction = PD_RESULT_PRINT;
        } else {
            (*lppd).dwResultAction = PD_RESULT_CANCEL;
        }

        if !cb_data.callback.is_null() {
            ((*(*cb_data.callback).lpVtbl).Release.unwrap_unchecked())(
                cb_data.callback,
            );
        }
        if !cb_data.object.is_null() {
            ((*(*cb_data.object).lpVtbl).Release.unwrap_unchecked())(
                cb_data.object,
            );
        }

        return S_OK;
    }

    ClosePrinter(hprn);

    PRINTDLG_CreateDevNames(
        core::ptr::addr_of_mut!((*lppd).hDevNames),
        (*dbuf).pDriverPath as *const core::ffi::c_char,
        (*pbuf).pPrinterName as *const core::ffi::c_char,
        (*pbuf).pPortName as *const core::ffi::c_char,
    );
    if (*lppd).hDevNames.is_null() {
        hr = E_FAIL;
    }

    (*lppd).hDevMode = update_devmode_handleA((*lppd).hDevMode, dm);
    if hr == S_OK && !(*lppd).hDevMode.is_null() {
        if ((*lppd).Flags & PD_RETURNDC) != 0 {
            (*lppd).hDC = CreateDCA(
                (*dbuf).pDriverPath as LPCSTR,
                (*pbuf).pPrinterName as LPCSTR,
                (*pbuf).pPortName as LPCSTR,
                dm,
            );
            if (*lppd).hDC.is_null() {
                hr = E_FAIL;
            }
        } else if ((*lppd).Flags & PD_RETURNIC) != 0 {
            (*lppd).hDC = CreateICA(
                (*dbuf).pDriverPath as LPCSTR,
                (*pbuf).pPrinterName as LPCSTR,
                (*pbuf).pPortName as LPCSTR,
                dm,
            );
            if (*lppd).hDC.is_null() {
                hr = E_FAIL;
            }
        }
    } else {
        hr = E_FAIL;
    }

    free(pbuf as *mut core::ffi::c_void);
    free(dbuf as *mut core::ffi::c_void);

    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn PrintDlgExW(mut lppd: LPPRINTDLGEXW) -> HRESULT {
    let mut pbuf: *mut PRINTER_INFO_2W = core::ptr::null_mut();
    let mut dbuf: *mut DRIVER_INFO_3W = core::ptr::null_mut();
    let mut dm: *mut DEVMODEW = core::ptr::null_mut();
    let mut hr: HRESULT = S_OK;
    let mut hprn: HANDLE = core::ptr::null_mut();

    if lppd.is_null()
        || (*lppd).lStructSize as usize != core::mem::size_of::<PRINTDLGEXW>() as usize
    {
        return E_INVALIDARG;
    }

    if IsWindow((*lppd).hwndOwner) == 0 {
        return E_HANDLE;
    }

    if (*lppd).nStartPage != START_PAGE_GENERAL as DWORD {
        if (*lppd).nPropertyPages == 0 {
            return E_INVALIDARG;
        }
    }

    /* Use PD_NOPAGENUMS or set nMaxPageRanges and lpPageRanges */
    if ((*lppd).Flags & (PD_NOPAGENUMS as DWORD)) == 0
        && ((*lppd).nMaxPageRanges == 0 || (*lppd).lpPageRanges.is_null())
    {
        return E_INVALIDARG;
    }

    if (*lppd).Flags & (PD_RETURNDEFAULT as DWORD) != 0 {
        if !(*lppd).hDevMode.is_null() || !(*lppd).hDevNames.is_null() {
            WARN!("hDevMode or hDevNames non-zero for PD_RETURNDEFAULT\n");
            COMDLG32_SetCommDlgExtendedError(PDERR_RETDEFFAILURE as DWORD);
            return E_INVALIDARG;
        }
        if PRINTDLG_OpenDefaultPrinter(&raw mut hprn) == 0 {
            WARN!("Can't find default printer\n");
            COMDLG32_SetCommDlgExtendedError(PDERR_NODEFAULTPRN as DWORD);
            return E_FAIL;
        }

        pbuf = get_printer_infoW(hprn);
        if pbuf.is_null() {
            ClosePrinter(hprn);
            return E_FAIL;
        }

        dbuf = get_driver_infoW(hprn);
        if dbuf.is_null() {
            free(pbuf as *mut core::ffi::c_void);
            COMDLG32_SetCommDlgExtendedError(PDERR_RETDEFFAILURE as DWORD);
            ClosePrinter(hprn);
            return E_FAIL;
        }
        dm = (*pbuf).pDevMode as *mut DEVMODEW;
    } else {
        let mut pdlg: PRINTDLGW = core::mem::zeroed();
        let mut cb_data: callback_data = callback_data {
            callback: core::ptr::null_mut(),
            object: core::ptr::null_mut(),
        };

        FIXME!("(%p) semi-stub\n", lppd);

        if !(*lppd).lpCallback.is_null() {
            IUnknown_QueryInterface(
                (*lppd).lpCallback as *mut IUnknown,
                &raw const IID_IPrintDialogCallback,
                &raw mut cb_data.callback as *mut *mut core::ffi::c_void,
            );
            IUnknown_QueryInterface(
                (*lppd).lpCallback as *mut IUnknown,
                &raw const IID_IObjectWithSite,
                &raw mut cb_data.object as *mut *mut core::ffi::c_void,
            );
        }

        pdlgex_to_pdlg(lppd as *const PRINTDLGEXW, &raw mut pdlg);
        pdlg.Flags |= PD_ENABLEPRINTHOOK as DWORD;
        pdlg.lpfnPrintHook =
            Some(pdlgex_hook_proc);
        pdlg.lCustData = &raw mut cb_data as LPARAM;

        if PrintDlgW(&raw mut pdlg) != 0 {
            pdlg_to_pdlgex(&raw mut pdlg, lppd as *mut PRINTDLGEXW);
            (*lppd).dwResultAction = PD_RESULT_PRINT as DWORD;
        } else {
            (*lppd).dwResultAction = PD_RESULT_CANCEL as DWORD;
        }

        if !cb_data.callback.is_null() {
            (*(*cb_data.callback).lpVtbl)
                .Release
                .unwrap_unchecked()(cb_data.callback);
        }
        if !cb_data.object.is_null() {
            (*(*cb_data.object).lpVtbl)
                .Release
                .unwrap_unchecked()(cb_data.object);
        }

        return S_OK;
    }

    ClosePrinter(hprn);

    PRINTDLG_CreateDevNamesW(
        &raw mut (*lppd).hDevNames,
        (*dbuf).pDriverPath as LPCWSTR,
        (*pbuf).pPrinterName as LPCWSTR,
        (*pbuf).pPortName as LPCWSTR,
    );
    if (*lppd).hDevNames.is_null() {
        hr = E_FAIL;
    }

    (*lppd).hDevMode = update_devmode_handleW((*lppd).hDevMode, dm);
    if hr == S_OK && !(*lppd).hDevMode.is_null() {
        if (*lppd).Flags & (PD_RETURNDC as DWORD) != 0 {
            (*lppd).hDC = CreateDCW(
                (*dbuf).pDriverPath as LPCWSTR,
                (*pbuf).pPrinterName as LPCWSTR,
                (*pbuf).pPortName as LPCWSTR,
                dm,
            );
            if (*lppd).hDC.is_null() {
                hr = E_FAIL;
            }
        } else if (*lppd).Flags & (PD_RETURNIC as DWORD) != 0 {
            (*lppd).hDC = CreateICW(
                (*dbuf).pDriverPath as LPCWSTR,
                (*pbuf).pPrinterName as LPCWSTR,
                (*pbuf).pPortName as LPCWSTR,
                dm,
            );
            if (*lppd).hDC.is_null() {
                hr = E_FAIL;
            }
        }
    } else {
        hr = E_FAIL;
    }

    free(pbuf as *mut core::ffi::c_void);
    free(dbuf as *mut core::ffi::c_void);

    return hr;
}
