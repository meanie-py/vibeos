// rustconv-assembly: whole-tu
use crate::prelude::*;
use crate::winmm::driver::CloseDriver;
use crate::winmm::driver::DRIVER_GetLibName;
use crate::winmm::driver::DRIVER_TryOpenDriver32;
use crate::winmm::driver::GetDriverModuleHandle;
use crate::winmm::playsound::PlaySoundW;
use crate::winmm::driver::SendDriverMessage;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
pub static RUSTCONV_WSTR_336D4A6E104B: [u16; 6] = [0x0074u16, 0x0079, 0x0070, 0x0065, 0x0020, 0x0000];
pub static RUSTCONV_WSTR_35829D1B9A44: [u16; 20] = [
    0x0025u16, 0x0030, 0x0032, 0x0064, 0x003A, 0x0025, 0x0030, 0x0032, 0x0064, 0x003A,
    0x0025, 0x0030, 0x0032, 0x0064, 0x003A, 0x0025, 0x0030, 0x0032, 0x0064, 0x0000,
];
pub static RUSTCONV_WSTR_3A94F0AC4001: [u16; 13] = [
    0x006Fu16, 0x0070, 0x0065, 0x006E, 0x0020, 0x0025, 0x0073, 0x0020, 0x0077, 0x0061,
    0x0069, 0x0074, 0x0000,
];
pub static RUSTCONV_WSTR_3AD33953A668: [u16; 4] = [0x006Eu16, 0x0065, 0x0077, 0x0000];
pub static RUSTCONV_WSTR_489B5AD88AD0: [u16; 4] = [0x004Du16, 0x0043, 0x0049, 0x0000];
pub static RUSTCONV_WSTR_586D10EF13C3: [u16; 12] = [
    0x0025u16, 0x0064, 0x0020, 0x0025, 0x0064, 0x0020, 0x0025, 0x0064, 0x0020, 0x0025,
    0x0064, 0x0000,
];
pub static RUSTCONV_WSTR_644087D9AC10: [u16; 8] = [0x0020u16, 0x0061, 0x006C, 0x0069, 0x0061, 0x0073, 0x0020, 0x0000];
pub static RUSTCONV_WSTR_677E1F4E1F53: [u16; 15] = [
    0x0025u16, 0x0030, 0x0032, 0x0064, 0x003A, 0x0025, 0x0030, 0x0032, 0x0064, 0x003A,
    0x0025, 0x0030, 0x0032, 0x0064, 0x0000,
];
pub static RUSTCONV_WSTR_79D041263997: [u16; 5] = [0x0043u16, 0x004F, 0x0052, 0x0045, 0x0000];
pub static RUSTCONV_WSTR_7D4373A07441: [u16; 60] = [
    0x0053u16, 0x004F, 0x0046, 0x0054, 0x0057, 0x0041, 0x0052, 0x0045, 0x005C, 0x004D,
    0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C, 0x0057,
    0x0069, 0x006E, 0x0064, 0x006F, 0x0077, 0x0073, 0x0020, 0x004E, 0x0054, 0x005C,
    0x0043, 0x0075, 0x0072, 0x0072, 0x0065, 0x006E, 0x0074, 0x0056, 0x0065, 0x0072,
    0x0073, 0x0069, 0x006F, 0x006E, 0x005C, 0x004D, 0x0043, 0x0049, 0x0020, 0x0045,
    0x0078, 0x0074, 0x0065, 0x006E, 0x0073, 0x0069, 0x006F, 0x006E, 0x0073, 0x0000,
];
pub static RUSTCONV_WSTR_7EF8D2448D12: [u16; 4] = [0x0041u16, 0x004C, 0x004C, 0x0000];
pub static RUSTCONV_WSTR_82DB442E7A60: [u16; 5] = [0x006Fu16, 0x0070, 0x0065, 0x006E, 0x0000];
pub static RUSTCONV_WSTR_96A296D224F2: [u16; 1] = [0x0000u16];
pub static RUSTCONV_WSTR_98880C58B650: [u16; 11] = [
    0x0073u16, 0x0079, 0x0073, 0x0074, 0x0065, 0x006D, 0x002E, 0x0069, 0x006E, 0x0069,
    0x0000,
];
pub static RUSTCONV_WSTR_A9EDBA2FC474: [u16; 3] = [0x0025u16, 0x0064, 0x0000];
pub static RUSTCONV_WSTR_E9BD3839C6F7: [u16; 4] = [0x0025u16, 0x0049, 0x0064, 0x0000];
pub static RUSTCONV_WSTR_F73EAF0B3BF4: [u16; 8] = [0x0043u16, 0x0044, 0x0041, 0x0055, 0x0044, 0x0049, 0x004F, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut wszHklmMci: [WCHAR; 49] = unsafe {
    ::core::mem::transmute::<
        [u8; 98],
        [WCHAR; 49],
    >(
        *b"S\0o\0f\0t\0w\0a\0r\0e\0\\\0M\0i\0c\0r\0o\0s\0o\0f\0t\0\\\0W\0i\0n\0d\0o\0w\0s\0 \0N\0T\0\\\0C\0u\0r\0r\0e\0n\0t\0V\0e\0r\0s\0i\0o\0n\0\\\0M\0C\0I\0\0\0",
    )
};

static mut MciDrivers: *mut WINE_MCIDRIVER =
    ::core::ptr::null::<WINE_MCIDRIVER>() as *mut WINE_MCIDRIVER;

static mut S_MciCmdTable: [WINE_MCICMDTABLE; 20] = [tagWINE_MCICMDTABLE {
    uDevType: 0,
    hMem: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
    lpTable: ::core::ptr::null::<BYTE>(),
    nVerbs: 0,
    aVerbs: ::core::ptr::null::<LPCWSTR>() as *mut LPCWSTR,
}; 20];

pub const MCI_MAGIC: u32 = 0x0001;

pub const MAX_MCICMDTABLE: usize = 20;

pub const MCI_COMMAND_TABLE_NOT_LOADED: UINT = 0xFFFE;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct tagWINE_MCICMDTABLE {
    pub uDevType: UINT,
    pub hMem: HGLOBAL,
    pub lpTable: *const BYTE,
    pub nVerbs: UINT,
    pub aVerbs: *mut LPCWSTR,
}
pub type WINE_MCICMDTABLE = tagWINE_MCICMDTABLE;

pub type LPWINE_MCICMDTABLE = *mut WINE_MCICMDTABLE;

pub const MCI_DATA_SIZE: usize = 16;

// mci.c mciSendStringW: the anonymous union `data` (generic|open|sound|sysinfo|dw[MCI_DATA_SIZE]).
#[repr(C)]
#[derive(Copy, Clone)]
pub union C2RustUnnamed_5 {
    pub generic: MCI_GENERIC_PARMS,
    pub open: MCI_OPEN_PARMSW,
    pub sound: MCI_SOUND_PARMSW,
    pub sysinfo: MCI_SYSINFO_PARMSW,
    pub dw: [DWORD; MCI_DATA_SIZE],
}
unsafe extern "C" fn str_dup_upper(str: LPCWSTR) -> LPWSTR {
    let len: INT = (lstrlenW(str) + 1) * core::mem::size_of::<WCHAR>() as INT;
    let p: LPWSTR = HeapAlloc(GetProcessHeap(), 0, len as SIZE_T) as LPWSTR;
    if !p.is_null() {
        memcpy(p as *mut core::ffi::c_void, str as *const core::ffi::c_void, len as usize);
        CharUpperW(p);
    }
    return p;
}
unsafe extern "C" fn MCI_GetDriver(wDevID: UINT) -> LPWINE_MCIDRIVER {
    let mut wmd: LPWINE_MCIDRIVER = core::ptr::null_mut();

    EnterCriticalSection(&raw mut WINMM_cs);
    wmd = MciDrivers as LPWINE_MCIDRIVER;
    while !wmd.is_null() {
        if (*wmd).wDeviceID == wDevID {
            break;
        }
        wmd = (*wmd).lpNext as LPWINE_MCIDRIVER;
    }
    LeaveCriticalSection(&raw mut WINMM_cs);
    return wmd;
}
unsafe extern "C" fn MCI_GetDriverFromString(lpstrName: LPCWSTR) -> UINT {
    let mut wmd: LPWINE_MCIDRIVER;
    let mut ret: UINT = 0;
    if lpstrName.is_null() {
        return 0;
    }
    if wcsicmp(lpstrName, RUSTCONV_WSTR_7EF8D2448D12.as_ptr()) == 0 {
        return MCI_ALL_DEVICE_ID;
    }
    EnterCriticalSection(core::ptr::addr_of_mut!(WINMM_cs));
    wmd = MciDrivers as LPWINE_MCIDRIVER;
    while !wmd.is_null() {
        if !(*wmd).lpstrAlias.is_null()
            && wcsicmp((*wmd).lpstrAlias, lpstrName) == 0
        {
            ret = (*wmd).wDeviceID;
            break;
        }
        wmd = (*wmd).lpNext as LPWINE_MCIDRIVER;
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!(WINMM_cs));
    ret
}
unsafe extern "C" fn MCI_MessageToString(wMsg: UINT) -> *const ::core::ffi::c_char {
    match wMsg {
        1 => return b"DRV_LOAD\0".as_ptr() as *const ::core::ffi::c_char,
        2 => return b"DRV_ENABLE\0".as_ptr() as *const ::core::ffi::c_char,
        3 => return b"DRV_OPEN\0".as_ptr() as *const ::core::ffi::c_char,
        4 => return b"DRV_CLOSE\0".as_ptr() as *const ::core::ffi::c_char,
        5 => return b"DRV_DISABLE\0".as_ptr() as *const ::core::ffi::c_char,
        6 => return b"DRV_FREE\0".as_ptr() as *const ::core::ffi::c_char,
        7 => return b"DRV_CONFIGURE\0".as_ptr() as *const ::core::ffi::c_char,
        8 => return b"DRV_QUERYCONFIGURE\0".as_ptr() as *const ::core::ffi::c_char,
        9 => return b"DRV_INSTALL\0".as_ptr() as *const ::core::ffi::c_char,
        10 => return b"DRV_REMOVE\0".as_ptr() as *const ::core::ffi::c_char,
        11 => return b"DRV_EXITSESSION\0".as_ptr() as *const ::core::ffi::c_char,
        12 => return b"DRV_EXITAPPLICATION\0".as_ptr() as *const ::core::ffi::c_char,
        15 => return b"DRV_POWER\0".as_ptr() as *const ::core::ffi::c_char,
        2065 => return b"MCI_BREAK\0".as_ptr() as *const ::core::ffi::c_char,
        2052 => return b"MCI_CLOSE\0".as_ptr() as *const ::core::ffi::c_char,
        2050 => return b"MCI_CLOSE_DRIVER\0".as_ptr() as *const ::core::ffi::c_char,
        2130 => return b"MCI_COPY\0".as_ptr() as *const ::core::ffi::c_char,
        2096 => return b"MCI_CUE\0".as_ptr() as *const ::core::ffi::c_char,
        2129 => return b"MCI_CUT\0".as_ptr() as *const ::core::ffi::c_char,
        2134 => return b"MCI_DELETE\0".as_ptr() as *const ::core::ffi::c_char,
        2053 => return b"MCI_ESCAPE\0".as_ptr() as *const ::core::ffi::c_char,
        2116 => return b"MCI_FREEZE\0".as_ptr() as *const ::core::ffi::c_char,
        2057 => return b"MCI_PAUSE\0".as_ptr() as *const ::core::ffi::c_char,
        2054 => return b"MCI_PLAY\0".as_ptr() as *const ::core::ffi::c_char,
        2059 => return b"MCI_GETDEVCAPS\0".as_ptr() as *const ::core::ffi::c_char,
        2058 => return b"MCI_INFO\0".as_ptr() as *const ::core::ffi::c_char,
        2128 => return b"MCI_LOAD\0".as_ptr() as *const ::core::ffi::c_char,
        2051 => return b"MCI_OPEN\0".as_ptr() as *const ::core::ffi::c_char,
        2049 => return b"MCI_OPEN_DRIVER\0".as_ptr() as *const ::core::ffi::c_char,
        2131 => return b"MCI_PASTE\0".as_ptr() as *const ::core::ffi::c_char,
        2114 => return b"MCI_PUT\0".as_ptr() as *const ::core::ffi::c_char,
        2112 => return b"MCI_REALIZE\0".as_ptr() as *const ::core::ffi::c_char,
        2063 => return b"MCI_RECORD\0".as_ptr() as *const ::core::ffi::c_char,
        2133 => return b"MCI_RESUME\0".as_ptr() as *const ::core::ffi::c_char,
        2067 => return b"MCI_SAVE\0".as_ptr() as *const ::core::ffi::c_char,
        2055 => return b"MCI_SEEK\0".as_ptr() as *const ::core::ffi::c_char,
        2061 => return b"MCI_SET\0".as_ptr() as *const ::core::ffi::c_char,
        2066 => return b"MCI_SOUND\0".as_ptr() as *const ::core::ffi::c_char,
        2060 => return b"MCI_SPIN\0".as_ptr() as *const ::core::ffi::c_char,
        2068 => return b"MCI_STATUS\0".as_ptr() as *const ::core::ffi::c_char,
        2062 => return b"MCI_STEP\0".as_ptr() as *const ::core::ffi::c_char,
        2056 => return b"MCI_STOP\0".as_ptr() as *const ::core::ffi::c_char,
        2064 => return b"MCI_SYSINFO\0".as_ptr() as *const ::core::ffi::c_char,
        2117 => return b"MCI_UNFREEZE\0".as_ptr() as *const ::core::ffi::c_char,
        2132 => return b"MCI_UPDATE\0".as_ptr() as *const ::core::ffi::c_char,
        2115 => return b"MCI_WHERE\0".as_ptr() as *const ::core::ffi::c_char,
        2113 => return b"MCI_WINDOW\0".as_ptr() as *const ::core::ffi::c_char,
        2160 => return b"MCI_CAPTURE\0".as_ptr() as *const ::core::ffi::c_char,
        2161 => return b"MCI_MONITOR\0".as_ptr() as *const ::core::ffi::c_char,
        2162 => return b"MCI_RESERVE\0".as_ptr() as *const ::core::ffi::c_char,
        2163 => return b"MCI_SETAUDIO\0".as_ptr() as *const ::core::ffi::c_char,
        2165 => return b"MCI_SIGNAL\0".as_ptr() as *const ::core::ffi::c_char,
        2166 => return b"MCI_SETVIDEO\0".as_ptr() as *const ::core::ffi::c_char,
        2167 => return b"MCI_QUALITY\0".as_ptr() as *const ::core::ffi::c_char,
        2168 => return b"MCI_LIST\0".as_ptr() as *const ::core::ffi::c_char,
        2169 => return b"MCI_UNDO\0".as_ptr() as *const ::core::ffi::c_char,
        2170 => return b"MCI_CONFIGURE\0".as_ptr() as *const ::core::ffi::c_char,
        2171 => return b"MCI_RESTORE\0".as_ptr() as *const ::core::ffi::c_char,
        _ => {
            return wine_dbg_sprintf(
                b"MCI_<<%04X>>\0" as *const u8 as *const ::core::ffi::c_char,
                wMsg,
            );
        }
    }
}
unsafe extern "C" fn MCI_strdupAtoW(str: LPCSTR) -> LPWSTR {
    let mut ret: LPWSTR = core::ptr::null_mut();
    let mut len: INT;
    if str.is_null() {
        return core::ptr::null_mut();
    }
    len = MultiByteToWideChar(CP_ACP, 0, str, -1, core::ptr::null_mut(), 0) as INT;
    ret = HeapAlloc(GetProcessHeap(), 0, (len as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T)) as LPWSTR;
    if !ret.is_null() {
        MultiByteToWideChar(CP_ACP, 0, str, -1, ret, len);
    }
    return ret;
}
unsafe extern "C" fn MCI_MapMsgAtoW(msg: UINT, dwParam1: DWORD_PTR, dwParam2: *mut DWORD_PTR) -> ::core::ffi::c_int {
    if msg < DRV_RESERVED as UINT {
        return 0 as ::core::ffi::c_int;
    }
    match msg {
        MCI_CLOSE
        | MCI_CONFIGURE
        | MCI_PLAY
        | MCI_SEEK
        | MCI_STOP
        | MCI_PAUSE
        | MCI_GETDEVCAPS
        | MCI_SPIN
        | MCI_SET
        | MCI_STEP
        | MCI_RECORD
        | MCI_BREAK
        | MCI_STATUS
        | MCI_CUE
        | MCI_REALIZE
        | MCI_PUT
        | MCI_WHERE
        | MCI_FREEZE
        | MCI_UNFREEZE
        | MCI_CUT
        | MCI_COPY
        | MCI_PASTE
        | MCI_UPDATE
        | MCI_RESUME
        | MCI_DELETE
        | MCI_MONITOR
        | MCI_SIGNAL
        | MCI_UNDO => {
            return 0 as ::core::ffi::c_int;
        }
        MCI_OPEN => {
            let mci_openA: *mut MCI_ANIM_OPEN_PARMSA = *dwParam2 as *mut MCI_ANIM_OPEN_PARMSA;
            let mut mci_openW: *mut MCI_ANIM_OPEN_PARMSW = core::ptr::null_mut();
            let mut ptr: *mut DWORD_PTR = core::ptr::null_mut();
            // DIVERGES from the C, which passes 0: nothing here sets the W block's
            // wDeviceID, yet MCI_UnmapMsgAtoW copies it back into the caller's A struct even
            // when the open FAILED, so a failed mciSendCommandA(MCI_OPEN) handed the caller
            // indeterminate heap bytes (Wine's mci.c test read 79 on the C and a heap pointer
            // on the Rust as `wDeviceID`, then used it as a device id). Zeroed, a failed open
            // reports device id 0, which no device has.
            ptr = HeapAlloc(
                GetProcessHeap(),
                HEAP_ZERO_MEMORY as DWORD,
                (core::mem::size_of::<DWORD_PTR>() as SIZE_T)
                    .wrapping_add(core::mem::size_of::<MCI_ANIM_OPEN_PARMSW>() as SIZE_T),
            ) as *mut DWORD_PTR;
            if ptr.is_null() {
                return -(1 as ::core::ffi::c_int);
            }
            let fresh = ptr;
            ptr = ptr.add(1);
            *fresh = *dwParam2;
            *dwParam2 = ptr as DWORD_PTR;
            mci_openW = ptr as *mut MCI_ANIM_OPEN_PARMSW;

            if (dwParam1 & (MCI_NOTIFY as DWORD_PTR)) != 0 {
                (*mci_openW).dwCallback = (*mci_openA).dwCallback;
            }

            if (dwParam1 & (MCI_OPEN_TYPE as DWORD_PTR)) != 0 {
                if (dwParam1 & (MCI_OPEN_TYPE_ID as DWORD_PTR)) != 0 {
                    (*mci_openW).lpstrDeviceType = (*mci_openA).lpstrDeviceType as LPCWSTR;
                } else {
                    (*mci_openW).lpstrDeviceType =
                        MCI_strdupAtoW((*mci_openA).lpstrDeviceType) as LPCWSTR;
                }
            }
            if (dwParam1 & (MCI_OPEN_ELEMENT as DWORD_PTR)) != 0 {
                if (dwParam1 & (MCI_OPEN_ELEMENT_ID as DWORD_PTR)) != 0 {
                    (*mci_openW).lpstrElementName = (*mci_openA).lpstrElementName as LPCWSTR;
                } else {
                    (*mci_openW).lpstrElementName =
                        MCI_strdupAtoW((*mci_openA).lpstrElementName) as LPCWSTR;
                }
            }
            if (dwParam1 & (MCI_OPEN_ALIAS as DWORD_PTR)) != 0 {
                (*mci_openW).lpstrAlias = MCI_strdupAtoW((*mci_openA).lpstrAlias) as LPCWSTR;
            }
            if HIWORD!(dwParam1 as DWORD) != 0 {
                memcpy(
                    core::ptr::addr_of_mut!((*mci_openW).dwStyle) as *mut ::core::ffi::c_void,
                    core::ptr::addr_of!((*mci_openA).dwStyle) as *const ::core::ffi::c_void,
                    (core::mem::size_of::<MCI_ANIM_OPEN_PARMSW>()
                        - core::mem::size_of::<MCI_OPEN_PARMSW>()) as usize,
                );
            }
        }
        1 => {
            return 1 as ::core::ffi::c_int;
        }
        MCI_WINDOW => {
            if (dwParam1 & (MCI_ANIM_WINDOW_TEXT as DWORD_PTR)) != 0 {
                let mci_windowA: *mut MCI_ANIM_WINDOW_PARMSA = *dwParam2 as *mut MCI_ANIM_WINDOW_PARMSA;
                let mut mci_windowW: *mut MCI_ANIM_WINDOW_PARMSW = core::ptr::null_mut();

                mci_windowW = HeapAlloc(
                    GetProcessHeap(),
                    0 as DWORD,
                    core::mem::size_of::<MCI_ANIM_WINDOW_PARMSW>() as SIZE_T,
                ) as *mut MCI_ANIM_WINDOW_PARMSW;
                if mci_windowW.is_null() {
                    return -(1 as ::core::ffi::c_int);
                }

                *dwParam2 = mci_windowW as DWORD_PTR;

                (*mci_windowW).lpstrText = MCI_strdupAtoW((*mci_windowA).lpstrText) as LPCWSTR;

                if (dwParam1 & (MCI_NOTIFY as DWORD_PTR)) != 0 {
                    (*mci_windowW).dwCallback = (*mci_windowA).dwCallback;
                }
                if (dwParam1 & (MCI_ANIM_WINDOW_HWND as DWORD_PTR)) != 0 {
                    (*mci_windowW).hWnd = (*mci_windowA).hWnd;
                }
                if (dwParam1 & (MCI_ANIM_WINDOW_STATE as DWORD_PTR)) != 0 {
                    (*mci_windowW).nCmdShow = (*mci_windowA).nCmdShow;
                }

                return 1 as ::core::ffi::c_int;
            }
            return 0 as ::core::ffi::c_int;
        }
        MCI_SYSINFO => {
            if (dwParam1 & ((MCI_SYSINFO_INSTALLNAME | MCI_SYSINFO_NAME) as DWORD_PTR)) != 0 {
                let mci_sysinfoA: *mut MCI_SYSINFO_PARMSA = *dwParam2 as *mut MCI_SYSINFO_PARMSA;
                let mut mci_sysinfoW: *mut MCI_SYSINFO_PARMSW = core::ptr::null_mut();
                let mut ptr: *mut DWORD_PTR = core::ptr::null_mut();

                ptr = HeapAlloc(
                    GetProcessHeap(),
                    0 as DWORD,
                    (core::mem::size_of::<MCI_SYSINFO_PARMSW>() as SIZE_T)
                        .wrapping_add(core::mem::size_of::<DWORD_PTR>() as SIZE_T),
                ) as *mut DWORD_PTR;
                if ptr.is_null() {
                    return -(1 as ::core::ffi::c_int);
                }

                let fresh = ptr;
                ptr = ptr.add(1);
                *fresh = *dwParam2;
                *dwParam2 = ptr as DWORD_PTR;
                mci_sysinfoW = ptr as *mut MCI_SYSINFO_PARMSW;

                if (dwParam1 & (MCI_NOTIFY as DWORD_PTR)) != 0 {
                    (*mci_sysinfoW).dwCallback = (*mci_sysinfoA).dwCallback;
                }

                (*mci_sysinfoW).dwRetSize = (*mci_sysinfoA).dwRetSize;
                (*mci_sysinfoW).lpstrReturn = HeapAlloc(
                    GetProcessHeap(),
                    0 as DWORD,
                    ((*mci_sysinfoW).dwRetSize as SIZE_T)
                        .wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T),
                ) as LPWSTR;
                (*mci_sysinfoW).dwNumber = (*mci_sysinfoA).dwNumber;
                (*mci_sysinfoW).wDeviceType = (*mci_sysinfoA).wDeviceType;
                return 1 as ::core::ffi::c_int;
            }
            return 0 as ::core::ffi::c_int;
        }
        MCI_INFO => {
            let mci_infoA: *mut MCI_DGV_INFO_PARMSA = *dwParam2 as *mut MCI_DGV_INFO_PARMSA;
            let mut mci_infoW: *mut MCI_DGV_INFO_PARMSW = core::ptr::null_mut();
            let mut ptr: *mut DWORD_PTR = core::ptr::null_mut();

            ptr = HeapAlloc(
                GetProcessHeap(),
                0 as DWORD,
                (core::mem::size_of::<MCI_DGV_INFO_PARMSW>() as SIZE_T)
                    .wrapping_add(core::mem::size_of::<DWORD_PTR>() as SIZE_T),
            ) as *mut DWORD_PTR;
            if ptr.is_null() {
                return -(1 as ::core::ffi::c_int);
            }

            let fresh = ptr;
            ptr = ptr.add(1);
            *fresh = *dwParam2;
            *dwParam2 = ptr as DWORD_PTR;
            mci_infoW = ptr as *mut MCI_DGV_INFO_PARMSW;

            if (dwParam1 & (MCI_NOTIFY as DWORD_PTR)) != 0 {
                (*mci_infoW).dwCallback = (*mci_infoA).dwCallback;
            }

            (*mci_infoW).dwRetSize = (*mci_infoA).dwRetSize;
            (*mci_infoW).lpstrReturn = HeapAlloc(
                GetProcessHeap(),
                0 as DWORD,
                ((*mci_infoW).dwRetSize as SIZE_T)
                    .wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T),
            ) as LPWSTR;
            if (dwParam1 & (MCI_DGV_INFO_ITEM as DWORD_PTR)) != 0 {
                (*mci_infoW).dwItem = (*mci_infoA).dwItem;
            }
            return 1 as ::core::ffi::c_int;
        }
        MCI_SAVE
        | MCI_LOAD
        | MCI_CAPTURE
        | MCI_RESTORE => {
            let mci_loadA: *mut MCI_OVLY_LOAD_PARMSA = *dwParam2 as *mut MCI_OVLY_LOAD_PARMSA;
            let mut mci_loadW: *mut MCI_OVLY_LOAD_PARMSW = core::ptr::null_mut();

            mci_loadW = HeapAlloc(
                GetProcessHeap(),
                0 as DWORD,
                core::mem::size_of::<MCI_OVLY_LOAD_PARMSW>() as SIZE_T,
            ) as *mut MCI_OVLY_LOAD_PARMSW;
            if mci_loadW.is_null() {
                return -(1 as ::core::ffi::c_int);
            }

            *dwParam2 = mci_loadW as DWORD_PTR;
            if (dwParam1 & (MCI_NOTIFY as DWORD_PTR)) != 0 {
                (*mci_loadW).dwCallback = (*mci_loadA).dwCallback;
            }
            (*mci_loadW).lpfilename = MCI_strdupAtoW((*mci_loadA).lpfilename) as LPCWSTR;
            if ((MCI_SAVE as UINT) == msg && (dwParam1 & (MCI_DGV_RECT as DWORD_PTR)) != 0)
                || ((MCI_LOAD as UINT) == msg && (dwParam1 & (MCI_OVLY_RECT as DWORD_PTR)) != 0)
                || ((MCI_CAPTURE as UINT) == msg && (dwParam1 & (MCI_DGV_CAPTURE_AT as DWORD_PTR)) != 0)
                || ((MCI_RESTORE as UINT) == msg && (dwParam1 & (MCI_DGV_RESTORE_AT as DWORD_PTR)) != 0)
            {
                (*mci_loadW).rc = (*mci_loadA).rc;
            }
            return 1 as ::core::ffi::c_int;
        }
        MCI_SOUND | MCI_ESCAPE => {
            let mci_vd_escapeA: *mut MCI_VD_ESCAPE_PARMSA = *dwParam2 as *mut MCI_VD_ESCAPE_PARMSA;
            let mut mci_vd_escapeW: *mut MCI_VD_ESCAPE_PARMSW = core::ptr::null_mut();

            mci_vd_escapeW = HeapAlloc(
                GetProcessHeap(),
                0 as DWORD,
                core::mem::size_of::<MCI_VD_ESCAPE_PARMSW>() as SIZE_T,
            ) as *mut MCI_VD_ESCAPE_PARMSW;
            if mci_vd_escapeW.is_null() {
                return -(1 as ::core::ffi::c_int);
            }

            *dwParam2 = mci_vd_escapeW as DWORD_PTR;
            if (dwParam1 & (MCI_NOTIFY as DWORD_PTR)) != 0 {
                (*mci_vd_escapeW).dwCallback = (*mci_vd_escapeA).dwCallback;
            }
            (*mci_vd_escapeW).lpstrCommand = MCI_strdupAtoW((*mci_vd_escapeA).lpstrCommand) as LPCWSTR;
            return 1 as ::core::ffi::c_int;
        }
        MCI_SETAUDIO | MCI_SETVIDEO => {
            if (dwParam1
                & ((MCI_DGV_SETVIDEO_QUALITY
                    | MCI_DGV_SETVIDEO_ALG
                    | MCI_DGV_SETAUDIO_QUALITY
                    | MCI_DGV_SETAUDIO_ALG) as DWORD_PTR))
                == 0
            {
                return 0 as ::core::ffi::c_int;
            }
        }
        MCI_RESERVE | MCI_QUALITY | MCI_LIST | _ => {}
    }
    WINE_FIXME!("Message %s needs translation\n", MCI_MessageToString(msg));
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn MCI_UnmapMsgAtoW(msg: UINT, dwParam1: DWORD_PTR, dwParam2: DWORD_PTR, result: DWORD) {
    if msg == MCI_OPEN as UINT {
        let ptr: *mut DWORD_PTR = (dwParam2 as *mut DWORD_PTR).offset(-(1 as isize));
        let mci_openA: *mut MCI_OPEN_PARMSA = *ptr as *mut MCI_OPEN_PARMSA;
        let mci_openW: *mut MCI_OPEN_PARMSW = dwParam2 as *mut MCI_OPEN_PARMSW;
        (*mci_openA).wDeviceID = (*mci_openW).wDeviceID;
        if dwParam1 & MCI_OPEN_TYPE as DWORD_PTR != 0 {
            if dwParam1 & MCI_OPEN_TYPE_ID as DWORD_PTR == 0 {
                HeapFree(
                    GetProcessHeap(),
                    0 as DWORD,
                    (*mci_openW).lpstrDeviceType as LPWSTR as PVOID,
                );
            }
        }
        if dwParam1 & MCI_OPEN_ELEMENT as DWORD_PTR != 0 {
            if dwParam1 & MCI_OPEN_ELEMENT_ID as DWORD_PTR == 0 {
                HeapFree(
                    GetProcessHeap(),
                    0 as DWORD,
                    (*mci_openW).lpstrElementName as LPWSTR as PVOID,
                );
            }
        }
        if dwParam1 & MCI_OPEN_ALIAS as DWORD_PTR != 0 {
            HeapFree(
                GetProcessHeap(),
                0 as DWORD,
                (*mci_openW).lpstrAlias as LPWSTR as PVOID,
            );
        }
        HeapFree(
            GetProcessHeap(),
            0 as DWORD,
            ptr as PVOID,
        );
    } else if msg == MCI_WINDOW as UINT {
        if dwParam1 & MCI_ANIM_WINDOW_TEXT as DWORD_PTR != 0 {
            let mci_windowW: *mut MCI_ANIM_WINDOW_PARMSW = dwParam2 as *mut MCI_ANIM_WINDOW_PARMSW;
            HeapFree(
                GetProcessHeap(),
                0 as DWORD,
                (*mci_windowW).lpstrText as PVOID,
            );
            HeapFree(
                GetProcessHeap(),
                0 as DWORD,
                mci_windowW as PVOID,
            );
        }
    } else if msg == MCI_SYSINFO as UINT {
        if dwParam1 & (MCI_SYSINFO_INSTALLNAME | MCI_SYSINFO_NAME) as DWORD_PTR != 0 {
            let ptr: *mut DWORD_PTR = (dwParam2 as *mut DWORD_PTR).offset(-(1 as isize));
            let mci_sysinfoA: *mut MCI_SYSINFO_PARMSA = *ptr as *mut MCI_SYSINFO_PARMSA;
            let mci_sysinfoW: *mut MCI_SYSINFO_PARMSW = dwParam2 as *mut MCI_SYSINFO_PARMSW;
            if result == 0 {
                WideCharToMultiByte(
                    CP_ACP as UINT,
                    0 as DWORD,
                    (*mci_sysinfoW).lpstrReturn as LPCWSTR,
                    -(1 as ::core::ffi::c_int),
                    (*mci_sysinfoA).lpstrReturn,
                    (*mci_sysinfoA).dwRetSize as ::core::ffi::c_int,
                    ::core::ptr::null_mut::<CHAR>(),
                    ::core::ptr::null_mut::<BOOL>(),
                );
            }
            HeapFree(
                GetProcessHeap(),
                0 as DWORD,
                (*mci_sysinfoW).lpstrReturn as PVOID,
            );
            HeapFree(
                GetProcessHeap(),
                0 as DWORD,
                ptr as PVOID,
            );
        }
    } else if msg == MCI_INFO as UINT {
        let ptr: *mut DWORD_PTR = (dwParam2 as *mut DWORD_PTR).offset(-(1 as isize));
        let mci_infoA: *mut MCI_INFO_PARMSA = *ptr as *mut MCI_INFO_PARMSA;
        let mci_infoW: *mut MCI_INFO_PARMSW = dwParam2 as *mut MCI_INFO_PARMSW;
        if result == 0 {
            WideCharToMultiByte(
                CP_ACP as UINT,
                0 as DWORD,
                (*mci_infoW).lpstrReturn as LPCWSTR,
                -(1 as ::core::ffi::c_int),
                (*mci_infoA).lpstrReturn,
                (*mci_infoA).dwRetSize as ::core::ffi::c_int,
                ::core::ptr::null_mut::<CHAR>(),
                ::core::ptr::null_mut::<BOOL>(),
            );
        }
        HeapFree(
            GetProcessHeap(),
            0 as DWORD,
            (*mci_infoW).lpstrReturn as PVOID,
        );
        HeapFree(
            GetProcessHeap(),
            0 as DWORD,
            ptr as PVOID,
        );
    } else if msg == MCI_SAVE as UINT
        || msg == MCI_LOAD as UINT
        || msg == MCI_CAPTURE as UINT
        || msg == MCI_RESTORE as UINT
    {
        let mci_loadW: *mut MCI_OVLY_LOAD_PARMSW = dwParam2 as *mut MCI_OVLY_LOAD_PARMSW;
        HeapFree(
            GetProcessHeap(),
            0 as DWORD,
            (*mci_loadW).lpfilename as PVOID,
        );
        HeapFree(
            GetProcessHeap(),
            0 as DWORD,
            mci_loadW as PVOID,
        );
    } else if msg == MCI_SOUND as UINT || msg == MCI_ESCAPE as UINT {
        let mci_vd_escapeW: *mut MCI_VD_ESCAPE_PARMSW = dwParam2 as *mut MCI_VD_ESCAPE_PARMSW;
        HeapFree(
            GetProcessHeap(),
            0 as DWORD,
            (*mci_vd_escapeW).lpstrCommand as PVOID,
        );
        HeapFree(
            GetProcessHeap(),
            0 as DWORD,
            mci_vd_escapeW as PVOID,
        );
    } else {
        WINE_FIXME!("Message %s needs unmapping\n", MCI_MessageToString(msg));
    }
}
unsafe extern "C" fn MCI_GetDevTypeFromFileName(fileName: LPCWSTR, buf: LPWSTR, len: UINT) -> DWORD {
    let mut hKey: HKEY = core::ptr::null_mut();
    let tmp: LPCWSTR = wcsrchr(fileName, '.' as u16) as LPCWSTR;
    if !tmp.is_null() {
        if RegOpenKeyExW(
            HKEY_LOCAL_MACHINE,
            RUSTCONV_WSTR_7D4373A07441.as_ptr(),
            0 as DWORD,
            KEY_QUERY_VALUE as REGSAM,
            &raw mut hKey,
        ) == ERROR_SUCCESS as LSTATUS
        {
            let mut dwLen: DWORD = len as DWORD;
            let lRet: LONG = RegQueryValueExW(
                hKey,
                tmp.offset(1 as isize),
                0 as LPDWORD,
                0 as LPDWORD,
                buf as *mut ::core::ffi::c_void as LPBYTE,
                &raw mut dwLen,
            );
            RegCloseKey(hKey);
            if lRet == ERROR_SUCCESS as LONG {
                return 0 as DWORD;
            }
        }
    }
    MCIERR_EXTENSION_NOT_FOUND as DWORD
}
unsafe extern "C" fn MCI_GetDevTypeFromResource(lpstrName: LPCWSTR) -> UINT {
    let mut buf: [WCHAR; 32] = [0; 32];
    let mut uDevType: UINT;
    uDevType = MCI_DEVTYPE_FIRST;
    while uDevType <= MCI_DEVTYPE_LAST {
        if LoadStringW(hWinMM32Instance, uDevType, buf.as_mut_ptr(), ARRAY_SIZE!(buf) as ::core::ffi::c_int) != 0 {
            if wcsicmp(buf.as_ptr(), lpstrName) == 0 {
                return uDevType;
            }
        }
        uDevType = uDevType.wrapping_add(1);
    }
    return 0;
}
unsafe extern "C" fn MCI_IsCommandTableValid(uTbl: UINT) -> BOOL {
    let mut lmem: *const BYTE;
    let mut str: LPCWSTR;
    let mut flg: DWORD;
    let mut eid: WORD;
    let mut idx: core::ffi::c_int = 0;
    let mut inCst: BOOL = (FALSE) as BOOL;

    if uTbl >= (MAX_MCICMDTABLE as UINT) || S_MciCmdTable[uTbl as usize].lpTable.is_null() {
        return (FALSE) as BOOL;
    }

    lmem = S_MciCmdTable[uTbl as usize].lpTable;
    loop {
        str = lmem as LPCWSTR;
        lmem = lmem.offset(
            ((lstrlenW(str) + 1) as usize)
                .wrapping_mul(core::mem::size_of::<WCHAR>()) as isize,
        );
        flg = *(lmem as *const DWORD);
        eid = *(lmem.offset(core::mem::size_of::<DWORD>() as isize) as *const WORD);
        lmem = lmem.offset(
            (core::mem::size_of::<DWORD>()).wrapping_add(core::mem::size_of::<WORD>())
                as isize,
        );
        idx += 1;
        match (eid as core::ffi::c_int) as u32 {
            MCI_COMMAND_HEAD => {
                if *str == 0 || flg == 0 {
                    return (FALSE) as BOOL;
                }
                idx = 0;
            }
            MCI_STRING => {
                if inCst != 0 {
                    return (FALSE) as BOOL;
                }
            }
            MCI_HWND | MCI_HPAL | MCI_HDC | MCI_INTEGER => {
                if *str == 0 {
                    return (FALSE) as BOOL;
                }
            }
            MCI_END_COMMAND => {
                if *str != 0 || flg != 0 || idx == 0 {
                    return (FALSE) as BOOL;
                }
                idx = 0;
            }
            MCI_RETURN => {
                if *str != 0 || idx != 1 {
                    return (FALSE) as BOOL;
                }
            }
            MCI_FLAG => {
                if *str == 0 {
                    return FALSE as BOOL;
                }
            }
            MCI_END_COMMAND_LIST => {
                if *str != 0 || flg != 0 {
                    return FALSE as BOOL;
                }
                idx = 0;
            }
            MCI_RECT => {
                if *str == 0 || inCst != 0 {
                    return FALSE as BOOL;
                }
            }
            MCI_CONSTANT => {
                if inCst != 0 {
                    return FALSE as BOOL;
                }
                inCst = (TRUE) as BOOL;
            }
            MCI_END_CONSTANT => {
                if *str != 0 || flg != 0 || inCst == 0 {
                    return FALSE as BOOL;
                }
                inCst = (FALSE) as BOOL;
            }
            _ => return FALSE as BOOL,
        }
        if !(eid as core::ffi::c_int != (MCI_END_COMMAND_LIST as i32)) {
            break;
        }
    }
    return TRUE as BOOL;
}
unsafe extern "C" fn MCI_DumpCommandTable(uTbl: UINT) -> BOOL {
    let mut lmem: *const BYTE = core::ptr::null::<BYTE>();
    let mut str: LPCWSTR = core::ptr::null::<WCHAR>();
    let mut eid: WORD = 0;
    if MCI_IsCommandTableValid(uTbl) == 0 {
        ERR!("Ooops: %d is not valid\n", uTbl);
        return (FALSE) as BOOL;
    }
    lmem = S_MciCmdTable[uTbl as usize].lpTable;
    loop {
        loop {
            str = lmem as LPCWSTR;
            lmem = lmem.offset(
                ((lstrlenW(str) + 1) as usize)
                    .wrapping_mul(core::mem::size_of::<WCHAR>()) as isize,
            );
            eid = *(lmem.offset(core::mem::size_of::<DWORD>() as isize) as *const WORD);
            lmem = lmem.offset(
                (core::mem::size_of::<DWORD>()
                    + core::mem::size_of::<WORD>()) as isize,
            );
            if !(eid as core::ffi::c_int != MCI_END_COMMAND as core::ffi::c_int
                && eid as core::ffi::c_int != MCI_END_COMMAND_LIST as core::ffi::c_int)
            {
                break;
            }
        }
        if !(eid as core::ffi::c_int != MCI_END_COMMAND_LIST as core::ffi::c_int) {
            break;
        }
    }
    return (TRUE) as BOOL;
}
unsafe extern "C" fn MCI_GetCommandTable(uDevType: UINT) -> UINT {
    let mut uTbl: UINT = 0;
    let mut buf: [WCHAR; 32] = [0; 32];
    let mut str: LPCWSTR = core::ptr::null();
    uTbl = 0 as UINT;
    while uTbl < MAX_MCICMDTABLE as UINT {
        if !S_MciCmdTable[uTbl as usize].lpTable.is_null() && S_MciCmdTable[uTbl as usize].uDevType == uDevType {
            return uTbl;
        }
        uTbl = uTbl.wrapping_add(1);
    }
    if uDevType >= MCI_DEVTYPE_FIRST as UINT && uDevType <= MCI_DEVTYPE_LAST as UINT {
        if LoadStringW(hWinMM32Instance, uDevType, buf.as_mut_ptr(), (ARRAY_SIZE!(buf)) as i32) != 0 {
            str = buf.as_ptr();
        }
    } else if uDevType == 0 as UINT {
        str = RUSTCONV_WSTR_79D041263997.as_ptr();
    }
    uTbl = MCI_NO_COMMAND_TABLE as UINT;
    if !str.is_null() {
        let hRsrc: HRSRC = FindResourceW(hWinMM32Instance, str, RT_RCDATA as LPCWSTR);
        let mut hMem: HANDLE = 0 as HANDLE;
        if !hRsrc.is_null() {
            hMem = LoadResource(hWinMM32Instance, hRsrc);
        }
        if !hMem.is_null() {
            uTbl = MCI_SetCommandTable(hMem, uDevType);
        } else {
            WARN!(
                b"No command table found in resource %p[%s]\n\0".as_ptr() as PCHAR,
                hWinMM32Instance,
                debugstr_w(str),
            );
        }
    }
    TRACE!(b"=> %d\n\0".as_ptr() as PCHAR, uTbl);
    uTbl
}
unsafe extern "C" fn MCI_SetCommandTable(hMem: HGLOBAL, uDevType: UINT) -> UINT {
    let mut uTbl: ::core::ffi::c_int;
    static mut bInitDone: BOOL = (FALSE as i32);

    if bInitDone == 0 {
        bInitDone = TRUE as BOOL;
        MCI_GetCommandTable(0 as UINT);
    }

    uTbl = 0;
    while ((uTbl) as u32) < (MAX_MCICMDTABLE as UINT) {
        if S_MciCmdTable[uTbl as usize].lpTable.is_null() {
            let mut lmem: *const BYTE;
            let mut str: LPCWSTR;
            let mut eid: WORD;
            let mut count: WORD;

            S_MciCmdTable[uTbl as usize].uDevType = uDevType;
            S_MciCmdTable[uTbl as usize].lpTable = LockResource(hMem) as *const BYTE;
            S_MciCmdTable[uTbl as usize].hMem = hMem;

            if ((((*__wine_dbch___default).flags as c_int) & (1 << __WINE_DBCL_TRACE as c_int)) != 0
                && (__wine_dbg_get_channel_flags(__wine_dbch___default) as c_int & (1 << __WINE_DBCL_TRACE as c_int)) != 0) {
                MCI_DumpCommandTable(uTbl as UINT);
            }

            lmem = S_MciCmdTable[uTbl as usize].lpTable;
            count = 0 as WORD;
            loop {
                str = lmem as LPCWSTR;
                lmem = lmem.add(
                    ((lstrlenW(str) + 1) as usize)
                        * core::mem::size_of::<WCHAR>(),
                );
                eid = *(lmem.add(core::mem::size_of::<DWORD>()) as *const WORD);
                lmem = lmem.add(
                    core::mem::size_of::<DWORD>()
                        + core::mem::size_of::<WORD>(),
                );
                if eid == MCI_COMMAND_HEAD as WORD {
                    count = count.wrapping_add(1);
                }
                if eid == MCI_END_COMMAND_LIST as WORD {
                    break;
                }
            }

            S_MciCmdTable[uTbl as usize].aVerbs = HeapAlloc(
                GetProcessHeap(),
                0 as DWORD,
                ((count as usize) * core::mem::size_of::<LPCWSTR>()) as SIZE_T,
            ) as *mut LPCWSTR;
            S_MciCmdTable[uTbl as usize].nVerbs = count as UINT;

            lmem = S_MciCmdTable[uTbl as usize].lpTable;
            count = 0 as WORD;
            loop {
                str = lmem as LPCWSTR;
                lmem = lmem.add(
                    ((lstrlenW(str) + 1) as usize)
                        * core::mem::size_of::<WCHAR>(),
                );
                eid = *(lmem.add(core::mem::size_of::<DWORD>()) as *const WORD);
                lmem = lmem.add(
                    core::mem::size_of::<DWORD>()
                        + core::mem::size_of::<WORD>(),
                );
                if eid == MCI_COMMAND_HEAD as WORD {
                    *S_MciCmdTable[uTbl as usize].aVerbs.add(count as usize) = str;
                    count = count.wrapping_add(1);
                }
                if eid == MCI_END_COMMAND_LIST as WORD {
                    break;
                }
            }
            return uTbl as UINT;
        }
        uTbl += 1;
    }

    return MCI_NO_COMMAND_TABLE as UINT;
}
unsafe extern "C" fn MCI_UnLoadMciDriver(wmd: LPWINE_MCIDRIVER) -> BOOL {
    let mut tmp: *mut LPWINE_MCIDRIVER;

    if wmd.is_null() {
        return (TRUE) as BOOL;
    }

    CloseDriver((*wmd).hDriver, 0 as LPARAM, 0 as LPARAM);

    if (*wmd).dwPrivate != 0 as DWORD_PTR {
        WARN!("Unloading mci driver with non nul dwPrivate field\n");
    }

    EnterCriticalSection(&raw mut WINMM_cs);
    tmp = &raw mut MciDrivers as *mut LPWINE_MCIDRIVER;
    while !(*tmp).is_null() {
        if *tmp == wmd {
            *tmp = (*wmd).lpNext as LPWINE_MCIDRIVER;
            break;
        } else {
            tmp = &raw mut (**tmp).lpNext as *mut LPWINE_MCIDRIVER;
        }
    }
    LeaveCriticalSection(&raw mut WINMM_cs);

    HeapFree(GetProcessHeap(), 0 as DWORD, (*wmd).lpstrDeviceType as PVOID);
    HeapFree(GetProcessHeap(), 0 as DWORD, (*wmd).lpstrAlias as PVOID);

    HeapFree(GetProcessHeap(), 0 as DWORD, wmd as PVOID);
    return (TRUE) as BOOL;
}
unsafe extern "C" fn MCI_OpenMciDriver(wmd: LPWINE_MCIDRIVER, drvTyp: LPCWSTR, lp: DWORD_PTR) -> BOOL {
    let mut libName: [WCHAR; 128] = [0; 128];

    if DRIVER_GetLibName(
        drvTyp,
        RUSTCONV_WSTR_489B5AD88AD0.as_ptr(),
        libName.as_mut_ptr(),
        ::core::mem::size_of_val(&libName) as ::core::ffi::c_int,
    ) == 0
    {
        return (FALSE) as BOOL;
    }

    (*wmd).hDriver = DRIVER_TryOpenDriver32(libName.as_ptr() as LPCWSTR, lp as LPARAM) as HDRVR;
    return ((*wmd).hDriver != (core::ptr::null_mut() as HDRVR)) as BOOL;
}
unsafe extern "C" fn MCI_LoadMciDriver(_strDevTyp: LPCWSTR, lpwmd: *mut LPWINE_MCIDRIVER) -> DWORD {
    let mut strDevTyp: LPWSTR = str_dup_upper(_strDevTyp);
    let mut wmd: LPWINE_MCIDRIVER = HeapAlloc(
        GetProcessHeap(),
        HEAP_ZERO_MEMORY,
        (::core::mem::size_of::<WINE_MCIDRIVER>()) as SIZE_T,
    ) as LPWINE_MCIDRIVER;
    let mut modp: MCI_OPEN_DRIVER_PARMSW = core::mem::zeroed();
    let mut dwRet: DWORD = 0;

    'errCleanUp: {
        if wmd.is_null() || strDevTyp.is_null() {
            dwRet = MCIERR_OUT_OF_MEMORY;
            break 'errCleanUp;
        }

        (*wmd).lpfnYieldProc = Some(MCI_DefYieldProc);
        (*wmd).dwYieldData = VK_CANCEL;
        (*wmd).CreatorThread = GetCurrentThreadId();

        EnterCriticalSection(&raw mut WINMM_cs);
        (*wmd).lpNext = MciDrivers;
        MciDrivers = wmd;

        modp.wDeviceID = MCI_MAGIC;
        while MCI_GetDriver(modp.wDeviceID) != core::ptr::null_mut() {
            modp.wDeviceID = modp.wDeviceID.wrapping_add(1);
        }

        (*wmd).wDeviceID = modp.wDeviceID;

        LeaveCriticalSection(&raw mut WINMM_cs);

        TRACE!(b"wDevID=%04X\n\0".as_ptr() as PCHAR, modp.wDeviceID as ::core::ffi::c_uint);

        modp.lpstrParams = core::ptr::null_mut();

        if MCI_OpenMciDriver(wmd, strDevTyp as LPCWSTR, &raw mut modp as DWORD_PTR) == 0 {
            if wcsicmp(strDevTyp as LPCWSTR, RUSTCONV_WSTR_7EF8D2448D12.as_ptr()) == 0 {
                dwRet = MCIERR_CANNOT_USE_ALL;
            } else {
                FIXME!(b"Couldn't load driver for type %s.\n\0".as_ptr() as PCHAR, debugstr_w(strDevTyp as LPCWSTR));
                dwRet = MCIERR_DEVICE_NOT_INSTALLED;
            }
            break 'errCleanUp;
        }

        (*wmd).uSpecificCmdTable = LOWORD!(modp.wCustomCommandTable) as UINT;
        (*wmd).uTypeCmdTable = MCI_COMMAND_TABLE_NOT_LOADED;

        TRACE!(b"Loaded driver %p (%s), type is %d, cmdTable=%08x\n\0".as_ptr() as PCHAR, (*wmd).hDriver, debugstr_w(strDevTyp as LPCWSTR), modp.wType as ::core::ffi::c_int, modp.wCustomCommandTable as ::core::ffi::c_uint);

        (*wmd).lpstrDeviceType = strDevTyp;
        (*wmd).wType = modp.wType;

        TRACE!(b"mcidev=%d, uDevTyp=%04X wDeviceID=%04X !\n\0".as_ptr() as PCHAR, modp.wDeviceID as ::core::ffi::c_int, modp.wType as ::core::ffi::c_uint, modp.wDeviceID as ::core::ffi::c_uint);

        *lpwmd = wmd;
        return 0;
    }

    MCI_UnLoadMciDriver(wmd);
    HeapFree(GetProcessHeap(), 0, strDevTyp as PVOID);
    *lpwmd = core::ptr::null_mut();
    return dwRet;
}
unsafe extern "C" fn MCI_SendCommandFrom32(
    mut wDevID: MCIDEVICEID,
    mut wMsg: UINT16,
    mut dwParam1: DWORD_PTR,
    mut dwParam2: DWORD_PTR,
) -> DWORD {
    let mut dwRet: DWORD = MCIERR_INVALID_DEVICE_ID as DWORD;
    let mut wmd: LPWINE_MCIDRIVER = MCI_GetDriver(wDevID as UINT);
    if !wmd.is_null() {
        if (*wmd).CreatorThread != GetCurrentThreadId() {
            return MCIERR_INVALID_DEVICE_NAME as DWORD;
        }
        dwRet = SendDriverMessage(
            (*wmd).hDriver,
            wMsg as UINT,
            dwParam1 as LPARAM,
            dwParam2 as LPARAM,
        ) as DWORD;
    }
    return dwRet;
}
unsafe extern "C" fn MCI_FinishOpen(
    mut wmd: LPWINE_MCIDRIVER,
    mut lpParms: LPMCI_OPEN_PARMSW,
    mut dwParam: DWORD,
) -> DWORD {
    let mut alias: LPCWSTR = core::ptr::null();
    if (dwParam & MCI_OPEN_ALIAS) != 0 {
        alias = (*lpParms).lpstrAlias;
        if MCI_GetDriverFromString(alias) != 0 {
            return MCIERR_DUPLICATE_ALIAS;
        }
    } else {
        if (dwParam & MCI_OPEN_ELEMENT) != 0 && (dwParam & MCI_OPEN_ELEMENT_ID) == 0 {
            alias = (*lpParms).lpstrElementName;
        } else if (dwParam & MCI_OPEN_TYPE) != 0 {
            alias = (*wmd).lpstrDeviceType;
        }
        if !alias.is_null() && MCI_GetDriverFromString(alias) != 0 {
            return MCIERR_DEVICE_OPEN;
        }
    }
    if !alias.is_null() {
        (*wmd).lpstrAlias = HeapAlloc(
            GetProcessHeap(),
            0,
            ((lstrlenW(alias) + 1) as SIZE_T)
                .wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T),
        ) as LPWSTR;
        if (*wmd).lpstrAlias.is_null() {
            return MCIERR_OUT_OF_MEMORY;
        }
        lstrcpyW((*wmd).lpstrAlias, alias);
    }
    (*lpParms).wDeviceID = (*wmd).wDeviceID as MCIDEVICEID;

    return MCI_SendCommandFrom32(
        (*wmd).wDeviceID as MCIDEVICEID,
        (MCI_OPEN_DRIVER) as UINT16,
        dwParam as DWORD_PTR,
        lpParms as DWORD_PTR,
    );
}
unsafe extern "C" fn MCI_FindCommand(uTbl: UINT, verb: LPCWSTR) -> LPCWSTR {
    let mut idx: UINT = 0;
    if uTbl >= (MAX_MCICMDTABLE as UINT) || S_MciCmdTable[uTbl as usize].lpTable.is_null() {
        return core::ptr::null();
    }
    while idx < S_MciCmdTable[uTbl as usize].nVerbs {
        if wcsicmp(*S_MciCmdTable[uTbl as usize].aVerbs.add(idx as usize), verb) == 0 {
            return *S_MciCmdTable[uTbl as usize].aVerbs.add(idx as usize);
        }
        idx = idx.wrapping_add(1);
    }
    core::ptr::null()
}
unsafe extern "C" fn MCI_GetReturnType(mut lpCmd: LPCWSTR) -> DWORD {
    lpCmd = ((lpCmd.offset(lstrlenW(lpCmd) as isize + 1 as isize) as *const BYTE)
        .offset((core::mem::size_of::<DWORD>() + core::mem::size_of::<WORD>()) as isize)) as LPCWSTR;
    if *lpCmd == '\0' as WCHAR
        && ((((lpCmd.offset(1 as isize)) as *const BYTE)
            .offset(core::mem::size_of::<DWORD>() as isize)) as *const WORD)
            .read_unaligned()
            == MCI_RETURN as WORD
    {
        return (lpCmd.offset(1 as isize) as *const DWORD).read_unaligned();
    }
    0 as DWORD
}
unsafe extern "C" fn MCI_GetMessage(lpCmd: LPCWSTR) -> WORD {
    let offset = lstrlenW(lpCmd) as isize + 1 as isize;
    (*(lpCmd.offset(offset) as *const DWORD)) as WORD
}
unsafe extern "C" fn MCI_GetDWord(data: *mut DWORD, ptr: *mut LPWSTR) -> BOOL {
    let mut ret: LPWSTR = *ptr;
    let mut total: DWORD = 0 as DWORD;
    let mut shift: DWORD = 0 as DWORD;
    let mut sign: BOOL = FALSE as BOOL;
    let mut digits: BOOL = FALSE as BOOL;

    while *ret == ' ' as u16 || *ret == '\t' as u16 {
        ret = ret.add(1);
    }
    if *ret == '-' as u16 {
        ret = ret.add(1);
        sign = TRUE as BOOL;
    }
    loop {
        let mut val: DWORD = 0 as DWORD;
        while '0' as u16 <= *ret && *ret <= '9' as u16 {
            let fresh = *ret;
            ret = ret.add(1);
            val = ((fresh as DWORD).wrapping_sub('0' as DWORD))
                .wrapping_add((10 as DWORD).wrapping_mul(val));
            digits = TRUE as BOOL;
        }
        match *ret as u32 {
            0 => {}
            9 | 32 => {
                ret = ret.add(1);
            }
            58 => {
                if val >= 256 as DWORD || shift >= 24 as DWORD {
                    return FALSE as BOOL;
                }
                total |= val << shift;
                shift = shift.wrapping_add(8 as DWORD);
                ret = ret.add(1);
                continue;
            }
            _ => return FALSE as BOOL,
        }

        if digits == 0 {
            return FALSE as BOOL;
        }
        if shift != 0 && (val >= 256 as DWORD || sign != 0) {
            return FALSE as BOOL;
        }
        total |= val << shift;
        *data = if sign != 0 {
            total.wrapping_neg()
        } else {
            total
        };
        *ptr = ret;
        return TRUE as BOOL;
    }
}
unsafe extern "C" fn MCI_GetString(str: *mut LPWSTR, args: *mut LPWSTR) -> DWORD {
    let mut ptr: LPWSTR = *args;
    if *ptr == '"' as u16 {
        *str = ptr.offset(1 as isize);
        ptr = wcschr(*str, '"' as u16);
        if ptr.is_null() {
            return MCIERR_NO_CLOSING_QUOTE;
        }
        if *ptr.offset(-(1 as isize)) == '\\' as u16 {
            WINE_TRACE!("Ooops: un-escaped \"\n");
        }
        *ptr = 0;
        ptr = ptr.offset(1);
        if *ptr != ' ' as u16 && *ptr != 0 {
            return MCIERR_EXTRA_CHARACTERS;
        }
    } else {
        ptr = wcschr(ptr, ' ' as u16);
        if !ptr.is_null() {
            *ptr = 0;
            ptr = ptr.offset(1);
        } else {
            ptr = (*args).offset(lstrlenW(*args as LPCWSTR) as isize);
        }
        *str = *args;
    }
    *args = ptr;
    return 0;
}
unsafe extern "C" fn MCI_ParseOptArgs(
    data: *mut DWORD,
    _offset: ::core::ffi::c_int,
    lpCmd: LPCWSTR,
    mut args: LPWSTR,
    dwFlags: LPDWORD,
) -> DWORD {
    let mut len: ::core::ffi::c_int;
    let mut offset: ::core::ffi::c_int;
    let mut lmem: *const ::core::ffi::c_char;
    let mut str: LPCWSTR = ::core::ptr::null::<WCHAR>();
    let mut dwRet: DWORD;
    let mut flg: DWORD;
    let mut cflg: DWORD = 0 as DWORD;
    let mut eid: WORD;
    let mut inCst: BOOL;
    let mut found: BOOL;

    while *args != 0 {
        lmem = lpCmd as *const ::core::ffi::c_char;
        inCst = FALSE as BOOL;
        found = inCst;
        offset = _offset;

        while *args == ' ' as WCHAR {
            args = args.offset(1);
        }
        TRACE!(b"args=%s\n\0".as_ptr() as PCHAR, debugstr_w(args as *const WCHAR));

        loop {
            str = lmem as LPCWSTR;
            len = lstrlenW(str);
            lmem = lmem.offset(
                ((len + 1) as isize)
                    * (::core::mem::size_of::<WCHAR>() as isize),
            );
            flg = *(lmem as *const DWORD);
            eid = *(lmem.offset(::core::mem::size_of::<DWORD>() as isize)
                as *const WORD);
            lmem = lmem.offset(
                (::core::mem::size_of::<DWORD>()
                    + ::core::mem::size_of::<WORD>()) as isize,
            );

            match (eid) as u32 {
                MCI_CONSTANT => {
                    inCst = TRUE as BOOL;
                    cflg = flg;
                }
                MCI_END_CONSTANT => {
                    if inCst != 0
                        && MCI_GetDWord(
                            data.offset(offset as isize),
                            &raw mut args,
                        ) != 0
                    {
                        *dwFlags |= cflg;
                    }
                    inCst = FALSE as BOOL;
                    cflg = 0 as DWORD;
                }
                MCI_RETURN => {
                    if offset != _offset {
                        FIXME!(b"MCI_RETURN not in first position\n\0".as_ptr() as PCHAR);
                        return MCIERR_PARSER_INTERNAL as DWORD;
                    }
                }
                _ => {}
            }

            if wcsnicmp(args as *const WCHAR, str, len as usize)
                == 0
                && ((eid == (MCI_STRING as WORD) && len == 0)
                    || *args.offset(len as isize) == 0 as WCHAR
                    || *args.offset(len as isize) == ' ' as WCHAR)
            {
                args = args.offset(len as isize);
                while *args == ' ' as WCHAR {
                    args = args.offset(1);
                }
                found = TRUE as BOOL;

                match (eid) as u32 {
                    MCI_COMMAND_HEAD
                    | MCI_RETURN
                    | MCI_END_COMMAND
                    | MCI_END_COMMAND_LIST
                    | MCI_CONSTANT
                    | MCI_END_CONSTANT => {}
                    MCI_FLAG => {
                        *dwFlags |= flg;
                        TRACE!(b"flag=%08lx\n\0".as_ptr() as PCHAR, flg as ::core::ffi::c_ulong);
                    }
                    MCI_HWND
                    | MCI_HPAL
                    | MCI_HDC
                    | MCI_INTEGER => {
                        if inCst != 0 {
                            *data.offset(offset as isize) |= flg;
                            *dwFlags |= cflg;
                            inCst = FALSE as BOOL;
                            TRACE!(b"flag=%08lx constant=%08lx\n\0".as_ptr() as PCHAR, cflg as ::core::ffi::c_ulong, flg as ::core::ffi::c_ulong);
                        } else {
                            *dwFlags |= flg;
                            if MCI_GetDWord(
                                data.offset(offset as isize),
                                &raw mut args,
                            ) == 0
                            {
                                return MCIERR_BAD_INTEGER as DWORD;
                            }
                        }
                        TRACE!(b"flag=%08lx int=%ld\n\0".as_ptr() as PCHAR, flg as ::core::ffi::c_ulong, *data.offset(offset as isize) as ::core::ffi::c_long);
                    }
                    MCI_RECT => {
                        *dwFlags |= flg;
                        if MCI_GetDWord(
                            data.offset((offset + 0) as isize),
                            &raw mut args,
                        ) == 0
                            || MCI_GetDWord(
                                data.offset((offset + 1) as isize),
                                &raw mut args,
                            ) == 0
                            || MCI_GetDWord(
                                data.offset((offset + 2) as isize),
                                &raw mut args,
                            ) == 0
                            || MCI_GetDWord(
                                data.offset((offset + 3) as isize),
                                &raw mut args,
                            ) == 0
                        {
                            return MCIERR_BAD_INTEGER as DWORD;
                        }
                        TRACE!(b"flag=%08lx for rectangle\n\0".as_ptr() as PCHAR, flg as ::core::ffi::c_ulong);
                    }
                    MCI_STRING => {
                        *dwFlags |= flg;
                        dwRet = MCI_GetString(
                            data.offset(offset as isize) as *mut LPWSTR,
                            &raw mut args,
                        );
                        if dwRet != 0 {
                            return dwRet;
                        }
                        TRACE!(b"flag=%08lx string=%s\n\0".as_ptr() as PCHAR, flg as ::core::ffi::c_ulong, debugstr_w(*(data.offset(offset as isize) as *const LPCWSTR)));
                    }
                    _ => {
                        ERR!(b"oops\n\0".as_ptr() as *const ::core::ffi::c_char);
                    }
                }

                if inCst == 0 || eid != (MCI_CONSTANT as WORD) {
                    eid = MCI_END_COMMAND as WORD;
                }
            } else {
                match (eid) as u32 {
                    MCI_COMMAND_HEAD
                    | MCI_RETURN
                    | MCI_END_COMMAND
                    | MCI_END_COMMAND_LIST
                    | MCI_CONSTANT
                    | MCI_FLAG => {}
                    MCI_HWND
                    | MCI_HPAL
                    | MCI_HDC => {
                        if inCst == 0 {
                            offset += (::core::mem::size_of::<HANDLE>()
                                / ::core::mem::size_of::<DWORD>())
                                as ::core::ffi::c_int;
                        }
                    }
                    MCI_INTEGER => {
                        if inCst == 0 {
                            offset += 1;
                        }
                    }
                    MCI_END_CONSTANT => {
                        offset += 1;
                    }
                    MCI_STRING => {
                        offset += (::core::mem::size_of::<LPWSTR>()
                            / ::core::mem::size_of::<DWORD>())
                            as ::core::ffi::c_int;
                    }
                    MCI_RECT => {
                        offset += 4 as ::core::ffi::c_int;
                    }
                    _ => {
                        ERR!(b"oops\n\0".as_ptr() as *const ::core::ffi::c_char);
                    }
                }
            }

            if eid == (MCI_END_COMMAND as WORD) {
                break;
            }
        }

        if found == 0 {
            WARN!(
                b"Optarg %s not found\n\0".as_ptr() as *const ::core::ffi::c_char,
                debugstr_w(args as *const WCHAR),
            );
            return MCIERR_UNRECOGNIZED_COMMAND as DWORD;
        }
        if offset == (MCI_DATA_SIZE as i32) {
            FIXME!(b"Internal data[] buffer overflow\n\0".as_ptr() as PCHAR);
            return MCIERR_PARSER_INTERNAL as DWORD;
        }
    }
    return 0 as DWORD;
}
unsafe extern "C" fn MCI_HandleReturnValues(
    dwRet: DWORD,
    wmd: LPWINE_MCIDRIVER,
    retType: DWORD,
    params: *mut MCI_GENERIC_PARMS,
    lpstrRet: LPWSTR,
    uRetLen: UINT,
) -> DWORD {
    if !lpstrRet.is_null() {
        if retType == 0 {
        } else if retType == MCI_INTEGER {
            let data: DWORD = *(params.offset(1 as isize) as *mut DWORD);
            let sel = dwRet & 0xFFFF0000;
            if sel == 0 || sel == MCI_INTEGER_RETURNED {
                swprintf(lpstrRet, uRetLen as size_t, RUSTCONV_WSTR_A9EDBA2FC474.as_ptr(), data);
            } else if sel == MCI_RESOURCE_RETURNED {
                LoadStringW(hWinMM32Instance, HIWORD!(data) as UINT, lpstrRet, uRetLen as c_int);
            } else if sel == (MCI_RESOURCE_RETURNED | MCI_RESOURCE_DRIVER) {
                LoadStringW(
                    GetDriverModuleHandle((*wmd).hDriver) as HINSTANCE,
                    HIWORD!(data) as UINT,
                    lpstrRet,
                    uRetLen as c_int,
                );
            } else if sel == MCI_COLONIZED3_RETURN {
                swprintf(
                    lpstrRet,
                    uRetLen as size_t,
                    RUSTCONV_WSTR_677E1F4E1F53.as_ptr(),
                    (LOBYTE!(LOWORD!(data)) as c_int),
                    (HIBYTE!(LOWORD!(data)) as c_int),
                    (LOBYTE!(HIWORD!(data)) as c_int),
                );
            } else if sel == MCI_COLONIZED4_RETURN {
                swprintf(
                    lpstrRet,
                    uRetLen as size_t,
                    RUSTCONV_WSTR_35829D1B9A44.as_ptr(),
                    (LOBYTE!(LOWORD!(data)) as c_int),
                    (HIBYTE!(LOWORD!(data)) as c_int),
                    (LOBYTE!(HIWORD!(data)) as c_int),
                    (HIBYTE!(HIWORD!(data)) as c_int),
                );
            } else {
                ERR!(b"Ooops (%04X)\n\0".as_ptr() as LPCSTR, (HIWORD!(dwRet) as c_int));
            }
        } else if retType == 13 {
            let data: DWORD_PTR = *(params.offset(1 as isize) as *mut DWORD_PTR);
            let sel = dwRet & 0xFFFF0000;
            if sel == 0 || sel == MCI_INTEGER_RETURNED {
                swprintf(lpstrRet, uRetLen as size_t, RUSTCONV_WSTR_E9BD3839C6F7.as_ptr(), data);
            } else if sel == MCI_RESOURCE_RETURNED {
                LoadStringW(hWinMM32Instance, HIWORD!(data) as UINT, lpstrRet, uRetLen as c_int);
            } else if sel == (MCI_RESOURCE_RETURNED | MCI_RESOURCE_DRIVER) {
                LoadStringW(
                    GetDriverModuleHandle((*wmd).hDriver) as HINSTANCE,
                    HIWORD!(data) as UINT,
                    lpstrRet,
                    uRetLen as c_int,
                );
            } else if sel == MCI_COLONIZED3_RETURN {
                swprintf(
                    lpstrRet,
                    uRetLen as size_t,
                    RUSTCONV_WSTR_677E1F4E1F53.as_ptr(),
                    (LOBYTE!(LOWORD!(data)) as c_int),
                    (HIBYTE!(LOWORD!(data)) as c_int),
                    (LOBYTE!(HIWORD!(data)) as c_int),
                );
            } else if sel == MCI_COLONIZED4_RETURN {
                swprintf(
                    lpstrRet,
                    uRetLen as size_t,
                    RUSTCONV_WSTR_35829D1B9A44.as_ptr(),
                    (LOBYTE!(LOWORD!(data)) as c_int),
                    (HIBYTE!(LOWORD!(data)) as c_int),
                    (LOBYTE!(HIWORD!(data)) as c_int),
                    (HIBYTE!(HIWORD!(data)) as c_int),
                );
            } else {
                ERR!(b"Ooops (%04X)\n\0".as_ptr() as LPCSTR, (HIWORD!(dwRet) as c_int));
            }
        } else if retType == MCI_STRING {
            let sel = dwRet & 0xFFFF0000;
            if sel == 0 {
            } else if sel == MCI_INTEGER_RETURNED {
                let data: *mut DWORD = params.offset(1 as isize) as *mut DWORD;
                *data = *(lpstrRet as LPDWORD);
                swprintf(lpstrRet, uRetLen as size_t, RUSTCONV_WSTR_A9EDBA2FC474.as_ptr(), *data);
            } else {
                WARN!(b"Oooch. MCI_STRING and HIWORD(dwRet)=%04x\n\0".as_ptr() as LPCSTR, (HIWORD!(dwRet) as c_int));
            }
        } else if retType == MCI_RECT {
            let data: *mut DWORD = params.offset(1 as isize) as *mut DWORD;
            if (dwRet & 0xFFFF0000) != 0 {
                WARN!(b"Oooch. MCI_STRING and HIWORD(dwRet)=%04x\n\0".as_ptr() as LPCSTR, (HIWORD!(dwRet) as c_int));
            }
            swprintf(
                lpstrRet,
                uRetLen as size_t,
                RUSTCONV_WSTR_586D10EF13C3.as_ptr(),
                *data.offset(0 as isize),
                *data.offset(1 as isize),
                *data.offset(2 as isize),
                *data.offset(3 as isize),
            );
        } else {
            FIXME!(b"Unknown MCI return type %ld\n\0".as_ptr() as LPCSTR, retType);
        }
    }
    return LOWORD!(dwRet) as DWORD;
}

#[no_mangle]
pub unsafe extern "system" fn mciSendStringW(
    lpstrCommand: LPCWSTR,
    lpstrRet: LPWSTR,
    uRetLen: UINT,
    hwndCallback: HWND,
) -> DWORD {
    let mut verb: LPWSTR = core::ptr::null_mut();
    let mut dev: LPWSTR = core::ptr::null_mut();
    let mut args: LPWSTR = core::ptr::null_mut();
    let mut devType: LPWSTR = core::ptr::null_mut();
    let mut wmd: LPWINE_MCIDRIVER = core::ptr::null_mut();
    let mut uDevID: MCIDEVICEID = 0;
    let mut auto_open: MCIDEVICEID = 0;
    let mut dwFlags: DWORD = 0;
    let mut dwRet: DWORD = 0;
    let mut offset: ::core::ffi::c_int = 0;
    let mut retType: DWORD = 0;
    let mut lpCmd: LPCWSTR = core::ptr::null();
    let mut wMsg: WORD = 0;
    let mut data: C2RustUnnamed_5 = core::mem::zeroed();
    debug_assert_eq!(data.dw.len(), MCI_DATA_SIZE as usize);

    TRACE!(b"(%s, %p, %d, %p)\n\0".as_ptr() as PCHAR, debugstr_w(lpstrCommand), lpstrRet, uRetLen as ::core::ffi::c_uint, hwndCallback);
    if !lpstrRet.is_null() && uRetLen != 0 {
        *lpstrRet = 0 as WCHAR;
    }

    if *lpstrCommand.add(0 as usize) == 0 {
        return MCIERR_MISSING_COMMAND_STRING;
    }

    verb = HeapAlloc(
        GetProcessHeap(),
        0,
        (((lstrlenW(lpstrCommand) + 1) as usize)
            * core::mem::size_of::<WCHAR>()) as SIZE_T,
    ) as LPWSTR;
    if verb.is_null() {
        return MCIERR_OUT_OF_MEMORY;
    }
    lstrcpyW(verb, lpstrCommand);
    CharLowerW(verb);

    memset(
        core::ptr::addr_of_mut!(data) as *mut ::core::ffi::c_void,
        0,
        core::mem::size_of_val(&data),
    );

    'err_clean_up: {
        args = wcschr(verb, ' ' as WCHAR) as LPWSTR;
        if args.is_null() {
            dwRet = MCIERR_MISSING_DEVICE_NAME;
            break 'err_clean_up;
        }
        let fresh_args = args;
        args = args.add(1);
        *fresh_args = 0 as WCHAR;

        dwRet = MCI_GetString(core::ptr::addr_of_mut!(dev), core::ptr::addr_of_mut!(args));
        if dwRet != 0 {
            break 'err_clean_up;
        }

        uDevID = if wcsicmp(dev, RUSTCONV_WSTR_7EF8D2448D12.as_ptr()) != 0 {
            0
        } else {
            MCI_ALL_DEVICE_ID
        };

        if wcscmp(verb, RUSTCONV_WSTR_82DB442E7A60.as_ptr()) == 0 {
            let mut tmp: LPWSTR = core::ptr::null_mut();
            let mut buf: [WCHAR; 128] = [0; 128];

            if wcscmp(dev, RUSTCONV_WSTR_3AD33953A668.as_ptr()) == 0 {
                dev = core::ptr::null_mut();
                devType = wcsstr(args, RUSTCONV_WSTR_336D4A6E104B.as_ptr()) as LPWSTR;
                if !devType.is_null() {
                    devType = devType.offset(5 as isize);
                    tmp = wcschr(devType, ' ' as WCHAR) as LPWSTR;
                    if !tmp.is_null() {
                        *tmp = 0 as WCHAR;
                    }
                    devType = str_dup_upper(devType as LPCWSTR);
                    if !tmp.is_null() {
                        *tmp = ' ' as WCHAR;
                    }
                } else {
                    WARN!(b"open new requires device type\n\0".as_ptr() as *const ::core::ffi::c_char);
                    dwRet = MCIERR_MISSING_DEVICE_NAME;
                    break 'err_clean_up;
                }
                dwFlags |= MCI_OPEN_ELEMENT;
                data.open.lpstrElementName = RUSTCONV_WSTR_96A296D224F2.as_ptr().add(0 as usize);
            } else {
                devType = wcschr(dev, '!' as WCHAR) as LPWSTR;
                if !devType.is_null() {
                    let fresh_dt = devType;
                    devType = devType.add(1);
                    *fresh_dt = 0 as WCHAR;
                    tmp = devType;
                    devType = dev;
                    dev = tmp;

                    dwFlags |= MCI_OPEN_TYPE;
                    data.open.lpstrDeviceType = devType as LPCWSTR;
                    devType = str_dup_upper(devType as LPCWSTR);
                    dwFlags |= MCI_OPEN_ELEMENT;
                    data.open.lpstrElementName = dev as LPCWSTR;
                } else if DRIVER_GetLibName(
                    dev as LPCWSTR,
                    RUSTCONV_WSTR_489B5AD88AD0.as_ptr(),
                    buf.as_mut_ptr(),
                    core::mem::size_of_val(&buf) as ::core::ffi::c_int,
                ) != 0
                {
                    tmp = wcschr(dev, ' ' as WCHAR) as LPWSTR;
                    if !tmp.is_null() {
                        *tmp = 0 as WCHAR;
                    }
                    data.open.lpstrDeviceType = dev as LPCWSTR;
                    devType = str_dup_upper(dev as LPCWSTR);
                    if !tmp.is_null() {
                        *tmp = ' ' as WCHAR;
                    }
                    dwFlags |= MCI_OPEN_TYPE;
                } else {
                    devType = wcsstr(args, RUSTCONV_WSTR_336D4A6E104B.as_ptr()) as LPWSTR;
                    if !devType.is_null() {
                        devType = devType.offset(5 as isize);
                        tmp = wcschr(devType, ' ' as WCHAR) as LPWSTR;
                        if !tmp.is_null() {
                            *tmp = 0 as WCHAR;
                        }
                        devType = str_dup_upper(devType as LPCWSTR);
                        if !tmp.is_null() {
                            *tmp = ' ' as WCHAR;
                        }
                    } else {
                        dwRet = MCI_GetDevTypeFromFileName(
                            dev as LPCWSTR,
                            buf.as_mut_ptr(),
                            core::mem::size_of_val(&buf) as UINT,
                        );
                        if dwRet != 0 {
                            break 'err_clean_up;
                        }
                        devType = str_dup_upper(buf.as_mut_ptr() as LPCWSTR);
                    }
                    dwFlags |= MCI_OPEN_ELEMENT;
                    data.open.lpstrElementName = dev as LPCWSTR;
                }
            }

            if MCI_ALL_DEVICE_ID == uDevID {
                dwRet = MCIERR_CANNOT_USE_ALL;
                break 'err_clean_up;
            }
            if (wcsstr(args, RUSTCONV_WSTR_644087D9AC10.as_ptr()) as LPWSTR).is_null() && dev.is_null() {
                dwRet = MCIERR_NEW_REQUIRES_ALIAS;
                break 'err_clean_up;
            }

            dwRet = MCI_LoadMciDriver(devType as LPCWSTR, core::ptr::addr_of_mut!(wmd));
            if dwRet == MCIERR_DEVICE_NOT_INSTALLED {
                dwRet = MCIERR_INVALID_DEVICE_NAME;
            }
            if dwRet != 0 {
                break 'err_clean_up;
            }
        } else {
            let mut cond = false;
            if MCI_ALL_DEVICE_ID != uDevID {
                wmd = MCI_GetDriver(mciGetDeviceIDW(dev as LPCWSTR) as UINT);
                if wmd.is_null() {
                    lpCmd = MCI_FindCommand(
                        MCI_GetCommandTable(0),
                        verb as LPCWSTR,
                    );
                    cond = !lpCmd.is_null();
                }
            }
            if cond {
                match (MCI_GetMessage(lpCmd) as ::core::ffi::c_int) as u32 {
                    MCI_SOUND | MCI_SYSINFO => {}
                    MCI_CLOSE | MCI_BREAK => {
                        dwRet = MCIERR_INVALID_DEVICE_NAME;
                        break 'err_clean_up;
                    }
                    _ => {
                        let mut buf: [WCHAR; 138] = [0; 138];
                        let mut retbuf: [WCHAR; 6] = [0; 6];
                        swprintf(
                            buf.as_mut_ptr(),
                            ARRAY_SIZE!(buf) as size_t,
                            RUSTCONV_WSTR_3A94F0AC4001.as_ptr(),
                            dev,
                        );
                        dwRet = mciSendStringW(
                            buf.as_mut_ptr() as LPCWSTR,
                            retbuf.as_mut_ptr(),
                            ARRAY_SIZE!(retbuf) as UINT,
                            core::ptr::null_mut(),
                        );
                        if dwRet != 0 {
                            break 'err_clean_up;
                        }
                        auto_open = wcstoul(
                            retbuf.as_mut_ptr(),
                            core::ptr::null_mut(),
                            10,
                        ) as MCIDEVICEID;
                        TRACE!(b"auto-opened %u for %s\n\0".as_ptr() as PCHAR, auto_open as ::core::ffi::c_uint, debugstr_w(dev as LPCWSTR));

                        wmd = MCI_GetDriver(auto_open as UINT);
                        if wmd.is_null() {
                            ERR!(
                                b"No auto-open device %u\n\0".as_ptr() as *const ::core::ffi::c_char,
                                auto_open,
                            );
                            dwRet = MCIERR_INVALID_DEVICE_ID;
                            break 'err_clean_up;
                        }
                    }
                }
            }
        }

        if !wmd.is_null() {
            lpCmd = MCI_FindCommand((*wmd).uSpecificCmdTable, verb as LPCWSTR);
            if lpCmd.is_null() {
                if (*wmd).uTypeCmdTable == MCI_COMMAND_TABLE_NOT_LOADED {
                    (*wmd).uTypeCmdTable = MCI_GetCommandTable((*wmd).wType);
                }
                if (*wmd).uTypeCmdTable != MCI_NO_COMMAND_TABLE {
                    lpCmd = MCI_FindCommand((*wmd).uTypeCmdTable, verb as LPCWSTR);
                }
            }
        }
        if lpCmd.is_null() {
            lpCmd = MCI_FindCommand(
                MCI_GetCommandTable(0),
                verb as LPCWSTR,
            );
        }

        if lpCmd.is_null() {
            TRACE!(b"Command %s not found!\n\0".as_ptr() as PCHAR, debugstr_w(verb as LPCWSTR));
            dwRet = MCIERR_UNRECOGNIZED_COMMAND;
            break 'err_clean_up;
        }
        wMsg = MCI_GetMessage(lpCmd);

        offset = core::mem::size_of::<MCI_GENERIC_PARMS>() as ::core::ffi::c_int;
        retType = MCI_GetReturnType(lpCmd);
        match retType {
            0 => {}
            MCI_INTEGER => {
                offset += core::mem::size_of::<DWORD>() as ::core::ffi::c_int;
            }
            MCI_STRING => {
                data.sysinfo.lpstrReturn = lpstrRet;
                data.sysinfo.dwRetSize = uRetLen;
                offset = FIELD_OFFSET!(MCI_SYSINFO_PARMSW, dwNumber) as ::core::ffi::c_int;
            }
            MCI_RECT => {
                offset += (4 as usize * core::mem::size_of::<DWORD>()) as ::core::ffi::c_int;
            }
            13 => {
                offset += core::mem::size_of::<DWORD_PTR>() as ::core::ffi::c_int;
            }
            _ => {
                FIXME!(b"Unknown MCI return type %ld\n\0".as_ptr() as PCHAR, retType as ::core::ffi::c_long);
                dwRet = MCIERR_PARSER_INTERNAL;
                break 'err_clean_up;
            }
        }

        TRACE!(b"verb=%s on dev=%s; offset=%d\n\0".as_ptr() as PCHAR, debugstr_w(verb as LPCWSTR), debugstr_w(dev as LPCWSTR), offset as ::core::ffi::c_int);
        dwRet = MCI_ParseOptArgs(
            data.dw.as_mut_ptr(),
            ((offset as usize) / core::mem::size_of::<DWORD>()) as ::core::ffi::c_int,
            lpCmd,
            args,
            core::ptr::addr_of_mut!(dwFlags),
        );
        if dwRet != 0 {
            break 'err_clean_up;
        }

        if auto_open != 0 {
            if (dwFlags & MCI_NOTIFY) != 0 {
                dwRet = MCIERR_NOTIFY_ON_AUTO_OPEN;
                break 'err_clean_up;
            }
        }
        if (dwFlags & MCI_NOTIFY) != 0 {
            data.generic.dwCallback = hwndCallback as DWORD_PTR;
        }

        match (wMsg as ::core::ffi::c_int) as u32 {
            MCI_OPEN => {
                if wcscmp(verb as LPCWSTR, RUSTCONV_WSTR_82DB442E7A60.as_ptr()) != 0 {
                    FIXME!(b"Cannot open with command %s\n\0".as_ptr() as PCHAR, debugstr_w(verb as LPCWSTR));
                    dwRet = MCIERR_DRIVER_INTERNAL;
                    wMsg = 0;
                    break 'err_clean_up;
                }
            }
            MCI_SYSINFO => {
                data.sysinfo.wDeviceType = MCI_ALL_DEVICE_ID;
                if uDevID != MCI_ALL_DEVICE_ID {
                    if (dwFlags & MCI_SYSINFO_INSTALLNAME) != 0 {
                        wmd = MCI_GetDriver(mciGetDeviceIDW(dev as LPCWSTR) as UINT);
                    } else {
                        data.sysinfo.wDeviceType = MCI_GetDevTypeFromResource(dev as LPCWSTR);
                        if data.sysinfo.wDeviceType == 0 {
                            dwRet = MCIERR_DEVICE_TYPE_REQUIRED;
                            break 'err_clean_up;
                        }
                    }
                }
            }
            MCI_SOUND => {
                data.sound.lpstrSoundName = dev as LPCWSTR;
                dwFlags |= MCI_SOUND_NAME;
            }
            _ => {}
        }

        TRACE!(b"[%d, %s, %08lx, %08lx %08lx %08lx %08lx %08lx %08lx %08lx %08lx %08lx %08lx]\n\0".as_ptr() as PCHAR, (if !wmd.is_null() { (*wmd).wDeviceID as ::core::ffi::c_uint } else { uDevID as ::core::ffi::c_uint }), MCI_MessageToString(wMsg as UINT), dwFlags as ::core::ffi::c_ulong, data.dw[0] as ::core::ffi::c_ulong, data.dw[1] as ::core::ffi::c_ulong, data.dw[2] as ::core::ffi::c_ulong, data.dw[3] as ::core::ffi::c_ulong, data.dw[4] as ::core::ffi::c_ulong, data.dw[5] as ::core::ffi::c_ulong, data.dw[6] as ::core::ffi::c_ulong, data.dw[7] as ::core::ffi::c_ulong, data.dw[8] as ::core::ffi::c_ulong, data.dw[9] as ::core::ffi::c_ulong);
        if (wMsg as ::core::ffi::c_int) == (MCI_OPEN as i32) {
            dwRet = MCI_FinishOpen(wmd, core::ptr::addr_of_mut!(data.open), dwFlags);
            if dwRet != 0 {
                break 'err_clean_up;
            }
        } else {
            dwRet = MCI_SendCommand(
                if !wmd.is_null() { (*wmd).wDeviceID } else { uDevID as UINT },
                wMsg as UINT16,
                dwFlags as DWORD_PTR,
                core::ptr::addr_of_mut!(data) as DWORD_PTR,
            );
        }
        if LOWORD!(dwRet) == 0 {
            TRACE!(b"=> 1/ %lx (%s)\n\0".as_ptr() as PCHAR, dwRet as ::core::ffi::c_ulong, debugstr_w(lpstrRet as LPCWSTR));
            dwRet = MCI_HandleReturnValues(
                dwRet,
                wmd,
                retType,
                core::ptr::addr_of_mut!(data.generic),
                lpstrRet,
                uRetLen,
            );
            TRACE!(b"=> 2/ %lx (%s)\n\0".as_ptr() as PCHAR, dwRet as ::core::ffi::c_ulong, debugstr_w(lpstrRet as LPCWSTR));
        } else {
            TRACE!(b"=> %lx\n\0".as_ptr() as PCHAR, dwRet as ::core::ffi::c_ulong);
        }
    }

    if auto_open != 0 {
        if LOWORD!(dwRet) != 0
            || !((wMsg as ::core::ffi::c_int) == (MCI_PLAY as i32)
                || (wMsg as ::core::ffi::c_int) == (MCI_RECORD as i32))
        {
            MCI_SendCommand(
                auto_open as UINT,
                MCI_CLOSE as UINT16,
                0 as DWORD_PTR,
                0 as DWORD_PTR,
            );
        } else {
            FIXME!(b"leaking auto-open device %u\n\0".as_ptr() as PCHAR, auto_open as ::core::ffi::c_uint);
        }
    }
    if (wMsg as ::core::ffi::c_int) == (MCI_OPEN as i32) && LOWORD!(dwRet) != 0 && !wmd.is_null() {
        MCI_UnLoadMciDriver(wmd);
    }
    HeapFree(GetProcessHeap(), 0, devType as PVOID);
    HeapFree(GetProcessHeap(), 0, verb as PVOID);
    return dwRet;
}

#[no_mangle]
pub unsafe extern "system" fn mciSendStringA(
    lpstrCommand: LPCSTR,
    lpstrRet: LPSTR,
    uRetLen: UINT,
    hwndCallback: HWND,
) -> DWORD {
    let mut lpwstrCommand: LPWSTR = core::ptr::null_mut();
    let mut lpwstrRet: LPWSTR = core::ptr::null_mut();
    let mut ret: UINT;
    let mut len: INT;

    len = MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        lpstrCommand,
        -(1 as ::core::ffi::c_int),
        core::ptr::null_mut(),
        0 as ::core::ffi::c_int,
    ) as INT;
    lpwstrCommand = HeapAlloc(
        GetProcessHeap(),
        0 as DWORD,
        (len as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T),
    ) as LPWSTR;
    MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        lpstrCommand,
        -(1 as ::core::ffi::c_int),
        lpwstrCommand,
        len as ::core::ffi::c_int,
    );
    if !lpstrRet.is_null() {
        if uRetLen != 0 {
            *lpstrRet = '\0' as i32 as CHAR;
        }
        lpwstrRet = HeapAlloc(
            GetProcessHeap(),
            0 as DWORD,
            (uRetLen as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T),
        ) as LPWSTR;
        if lpwstrRet.is_null() {
            HeapFree(
                GetProcessHeap(),
                0 as DWORD,
                lpwstrCommand as PVOID,
            );
            return MCIERR_OUT_OF_MEMORY as DWORD;
        }
    }
    ret = mciSendStringW(lpwstrCommand as LPCWSTR, lpwstrRet, uRetLen, hwndCallback) as UINT;
    if ret == 0 && !lpwstrRet.is_null() {
        WideCharToMultiByte(
            CP_ACP as UINT,
            0 as DWORD,
            lpwstrRet as LPCWSTR,
            -(1 as ::core::ffi::c_int),
            lpstrRet,
            uRetLen as ::core::ffi::c_int,
            core::ptr::null::<CHAR>(),
            core::ptr::null_mut::<BOOL>(),
        );
    }
    HeapFree(
        GetProcessHeap(),
        0 as DWORD,
        lpwstrCommand as PVOID,
    );
    HeapFree(
        GetProcessHeap(),
        0 as DWORD,
        lpwstrRet as PVOID,
    );
    return ret as DWORD;
}

#[no_mangle]
pub unsafe extern "system" fn mciExecute(lpstrCommand: LPCSTR) -> BOOL {
    let mut strRet: [core::ffi::c_char; 256] = [0; 256];
    let mut ret: DWORD;

    ret = mciSendStringA(
        lpstrCommand,
        strRet.as_mut_ptr() as LPSTR,
        core::mem::size_of_val(&strRet) as UINT,
        0 as HWND,
    );
    if ret != 0 {
        if mciGetErrorStringA(
            ret as MCIERROR,
            strRet.as_mut_ptr() as LPSTR,
            core::mem::size_of_val(&strRet) as UINT,
        ) == 0
        {
            sprintf(
                strRet.as_mut_ptr(),
                b"Unknown MCI error (%ld)\0".as_ptr() as *const core::ffi::c_char,
                ret,
            );
        }
        MessageBoxA(
            0 as HWND,
            strRet.as_mut_ptr() as LPCSTR,
            b"Error in mciExecute()\0".as_ptr() as LPCSTR,
            MB_OK as UINT,
        );
    }
    (TRUE as i32)
}
#[no_mangle]
pub unsafe extern "system" fn mciLoadCommandResource(hInst: HINSTANCE, resNameW: LPCWSTR, type_: UINT) -> UINT {
    let mut ret: UINT = MCI_NO_COMMAND_TABLE;
    let mut hRsrc: HRSRC = core::ptr::null_mut();
    let mut hMem: HGLOBAL = core::ptr::null_mut();
    if type_ == 0 {
    }
    if {
        hRsrc = FindResourceW(
            hInst as HMODULE,
            resNameW,
            (RT_RCDATA as usize as LPWSTR) as LPCWSTR,
        );
        !hRsrc.is_null()
    } && {
        hMem = LoadResource(hInst, hRsrc);
        !hMem.is_null()
    } {
        ret = MCI_SetCommandTable(hMem, type_);
        FreeResource(hMem);
    } else {
        WARN!(
            b"No command table found in module for %s\n\0".as_ptr() as *const core::ffi::c_char,
            debugstr_w(resNameW),
        );
    }
    ret
}

#[no_mangle]
pub unsafe extern "system" fn mciFreeCommandResource(uTable: UINT) -> BOOL {
    if uTable >= (MAX_MCICMDTABLE as UINT) || S_MciCmdTable[uTable as usize].lpTable.is_null() {
        return (FALSE) as BOOL;
    }

    FreeResource(S_MciCmdTable[uTable as usize].hMem);
    S_MciCmdTable[uTable as usize].hMem = core::ptr::null_mut();
    S_MciCmdTable[uTable as usize].lpTable = core::ptr::null::<BYTE>();
    HeapFree(GetProcessHeap(), 0, S_MciCmdTable[uTable as usize].aVerbs as PVOID);
    S_MciCmdTable[uTable as usize].aVerbs = core::ptr::null_mut();
    S_MciCmdTable[uTable as usize].nVerbs = 0;
    return (TRUE) as BOOL;
}
unsafe extern "C" fn MCI_Open(mut dwParam: DWORD, mut lpParms: LPMCI_OPEN_PARMSW) -> DWORD {
    let mut strDevTyp: [WCHAR; 128] = [0; 128];
    let mut dwRet: DWORD = 0;
    let mut wmd: LPWINE_MCIDRIVER = core::ptr::null_mut();

    TRACE!(b"(%08lX, %p)\n\0".as_ptr() as PCHAR, dwParam as ::core::ffi::c_ulong, lpParms);

    'errCleanUp: {
        if lpParms.is_null() {
            return MCIERR_NULL_PARAMETER_BLOCK;
        }

        if (dwParam & !WINE_MCIDRIVER_SUPP) != 0 {
            FIXME!(b"Unsupported yet dwFlags=%08lX\n\0".as_ptr() as PCHAR, dwParam as ::core::ffi::c_ulong);
        }

        strDevTyp[0 as usize] = 0 as WCHAR;

        if (dwParam & MCI_OPEN_TYPE) != 0 {
            if (dwParam & MCI_OPEN_TYPE_ID) != 0 {
                let uDevType: WORD = LOWORD!((*lpParms).lpstrDeviceType as DWORD_PTR);

                if (uDevType as UINT) < MCI_DEVTYPE_FIRST as UINT
                    || (uDevType as UINT) > MCI_DEVTYPE_LAST as UINT
                    || LoadStringW(
                        hWinMM32Instance,
                        uDevType as UINT,
                        strDevTyp.as_mut_ptr() as LPWSTR,
                        ARRAY_SIZE!(strDevTyp) as i32,
                    ) == 0
                {
                    dwRet = MCIERR_BAD_INTEGER;
                    break 'errCleanUp;
                }
            } else {
                let mut ptr: LPWSTR = core::ptr::null_mut();
                if (*lpParms).lpstrDeviceType.is_null() {
                    dwRet = MCIERR_NULL_PARAMETER_BLOCK;
                    break 'errCleanUp;
                }
                lstrcpyW(strDevTyp.as_mut_ptr() as LPWSTR, (*lpParms).lpstrDeviceType);
                ptr = wcschr(strDevTyp.as_mut_ptr() as *mut WCHAR, '!' as WCHAR) as LPWSTR;
                if !ptr.is_null() {
                    if (dwParam & MCI_OPEN_ELEMENT) != 0 {
                        ERR!(
                            b"Both MCI_OPEN_ELEMENT(%s) and %s are used\n\0".as_ptr() as *const i8,
                            debugstr_w((*lpParms).lpstrElementName),
                            debugstr_w(strDevTyp.as_mut_ptr() as *mut WCHAR),
                        );
                        dwRet = MCIERR_UNRECOGNIZED_KEYWORD;
                        break 'errCleanUp;
                    }
                    dwParam |= MCI_OPEN_ELEMENT;
                    *ptr = 0 as WCHAR;
                    ptr = ptr.add(1);
                    (*lpParms).lpstrElementName = ptr as LPCWSTR;
                }
            }
            TRACE!(b"devType=%s !\n\0".as_ptr() as PCHAR, debugstr_w(strDevTyp.as_ptr() as LPCWSTR));
        }

        if (dwParam & MCI_OPEN_ELEMENT) != 0 {
            TRACE!(b"lpstrElementName=%s\n\0".as_ptr() as PCHAR, debugstr_w((*lpParms).lpstrElementName));
            if (dwParam & MCI_OPEN_ELEMENT_ID) != 0 {
                FIXME!(b"Unsupported yet flag MCI_OPEN_ELEMENT_ID\n\0".as_ptr() as PCHAR);
                dwRet = MCIERR_UNRECOGNIZED_KEYWORD;
                break 'errCleanUp;
            }

            if (*lpParms).lpstrElementName.is_null() {
                dwRet = MCIERR_NULL_PARAMETER_BLOCK;
                break 'errCleanUp;
            }

            if strDevTyp[0 as usize] == 0
                && MCI_GetDevTypeFromFileName(
                    (*lpParms).lpstrElementName,
                    strDevTyp.as_mut_ptr() as LPWSTR,
                    core::mem::size_of::<[WCHAR; 128]>() as UINT,
                ) != 0
            {
                if GetDriveTypeW((*lpParms).lpstrElementName) != DRIVE_CDROM as UINT {
                    dwRet = MCIERR_EXTENSION_NOT_FOUND;
                    break 'errCleanUp;
                }
                lstrcpyW(strDevTyp.as_mut_ptr() as LPWSTR, RUSTCONV_WSTR_F73EAF0B3BF4.as_ptr());
            }
        }

        if strDevTyp[0 as usize] == 0 as WCHAR {
            FIXME!(b"Couldn't load driver\n\0".as_ptr() as PCHAR);
            dwRet = MCIERR_INVALID_DEVICE_NAME;
            break 'errCleanUp;
        }

        if (dwParam & MCI_OPEN_ALIAS) != 0 {
            TRACE!(b"Alias=%s !\n\0".as_ptr() as PCHAR, debugstr_w((*lpParms).lpstrAlias));
            if (*lpParms).lpstrAlias.is_null() {
                dwRet = MCIERR_NULL_PARAMETER_BLOCK;
                break 'errCleanUp;
            }
        }

        dwRet = MCI_LoadMciDriver(strDevTyp.as_ptr() as LPCWSTR, &raw mut wmd);
        if dwRet != 0 {
            break 'errCleanUp;
        }

        dwRet = MCI_FinishOpen(wmd, lpParms, dwParam);
        if dwRet != 0 {
            TRACE!(b"Failed to open driver (MCI_OPEN_DRIVER) [%08lx], closing\n\0".as_ptr() as PCHAR, dwRet as ::core::ffi::c_ulong);
            break 'errCleanUp;
        }

        TRACE!(b"wDevID=%04X wDeviceID=%d dwRet=%ld\n\0".as_ptr() as PCHAR, (*wmd).wDeviceID as ::core::ffi::c_uint, (*lpParms).wDeviceID as ::core::ffi::c_int, dwRet as ::core::ffi::c_long);
        return 0;
    }

    if !wmd.is_null() {
        MCI_UnLoadMciDriver(wmd);
    }
    return dwRet;
}
unsafe extern "C" fn MCI_Close(mut wDevID: UINT, mut dwParam: DWORD, mut lpParms: LPMCI_GENERIC_PARMS) -> DWORD {
    let mut dwRet: DWORD;
    let mut wmd: LPWINE_MCIDRIVER;
    if (wDevID as UINT16) == (MCI_ALL_DEVICE_ID as UINT16) {
        while !MciDrivers.is_null() {
            EnterCriticalSection(&raw mut WINMM_cs);
            if MciDrivers.is_null() {
                LeaveCriticalSection(&raw mut WINMM_cs);
                break;
            }
            wDevID = (*MciDrivers).wDeviceID;
            LeaveCriticalSection(&raw mut WINMM_cs);
            MCI_Close(wDevID, dwParam, lpParms);
        }
        return 0 as DWORD;
    }
    wmd = MCI_GetDriver(wDevID);
    if wmd.is_null() {
        return MCIERR_INVALID_DEVICE_ID as DWORD;
    }
    if (*wmd).CreatorThread != GetCurrentThreadId() {
        return MCIERR_INVALID_DEVICE_NAME as DWORD;
    }
    dwRet = MCI_SendCommandFrom32(
        wDevID as MCIDEVICEID,
        MCI_CLOSE_DRIVER as UINT16,
        dwParam as DWORD_PTR,
        lpParms as DWORD_PTR,
    );
    MCI_UnLoadMciDriver(wmd);
    return dwRet;
}
unsafe extern "C" fn MCI_WriteString(lpDstStr: LPWSTR, dstSize: DWORD, lpSrcStr: LPCWSTR) -> DWORD {
    let mut ret: DWORD = 0 as DWORD;

    if !lpSrcStr.is_null() {
        if dstSize <= lstrlenW(lpSrcStr) as DWORD {
            ret = MCIERR_PARAM_OVERFLOW as DWORD;
        } else {
            lstrcpyW(lpDstStr, lpSrcStr);
        }
    } else {
        *lpDstStr = 0 as WCHAR;
    }
    ret
}
unsafe extern "C" fn MCI_SysInfo(mut uDevID: UINT, dwFlags: DWORD, lpParms: LPMCI_SYSINFO_PARMSW) -> DWORD {
    let mut ret: DWORD = MCIERR_INVALID_DEVICE_ID;
    let mut cnt: DWORD = 0;
    let mut buf: [WCHAR; 2048] = [0; 2048];
    let mut s: LPWSTR = core::ptr::null_mut();
    let mut p: LPWSTR = core::ptr::null_mut();
    let mut wmd: LPWINE_MCIDRIVER = core::ptr::null_mut();
    let mut hKey: HKEY = core::ptr::null_mut();

    if lpParms.is_null() {
        return MCIERR_NULL_PARAMETER_BLOCK;
    }
    if (*lpParms).lpstrReturn.is_null() {
        return MCIERR_PARAM_OVERFLOW;
    }
    TRACE!(b"(%08x, %08lX, %p[num=%ld, wDevTyp=%u])\n\0".as_ptr() as PCHAR, uDevID as ::core::ffi::c_uint, dwFlags as ::core::ffi::c_ulong, lpParms, (*lpParms).dwNumber as ::core::ffi::c_long, (*lpParms).wDeviceType as ::core::ffi::c_uint);
    if (MCI_ALL_DEVICE_ID as WORD) == LOWORD!(uDevID) {
        uDevID = MCI_ALL_DEVICE_ID;
    }
    match dwFlags & !(MCI_SYSINFO_OPEN | MCI_NOTIFY | MCI_WAIT) {
        MCI_SYSINFO_QUANTITY => {
            if (*lpParms).dwRetSize < core::mem::size_of::<DWORD>() as DWORD {
                return MCIERR_PARAM_OVERFLOW;
            }
            if uDevID == MCI_ALL_DEVICE_ID {
                if (dwFlags & MCI_SYSINFO_OPEN) != 0 {
                    TRACE!(b"MCI_SYSINFO_QUANTITY: # of open MCI drivers\n\0".as_ptr() as PCHAR);
                    EnterCriticalSection(&raw mut WINMM_cs);
                    wmd = MciDrivers;
                    while !wmd.is_null() {
                        cnt = cnt.wrapping_add(1);
                        wmd = (*wmd).lpNext;
                    }
                    LeaveCriticalSection(&raw mut WINMM_cs);
                } else {
                    TRACE!(b"MCI_SYSINFO_QUANTITY: # of installed MCI drivers\n\0".as_ptr() as PCHAR);
                    if RegOpenKeyExW(
                        HKEY_LOCAL_MACHINE,
                        &raw const wszHklmMci as LPCWSTR,
                        0,
                        KEY_QUERY_VALUE,
                        &raw mut hKey,
                    ) == (ERROR_SUCCESS as LSTATUS)
                    {
                        RegQueryInfoKeyW(
                            hKey,
                            core::ptr::null_mut(),
                            core::ptr::null_mut(),
                            core::ptr::null_mut(),
                            &raw mut cnt,
                            core::ptr::null_mut(),
                            core::ptr::null_mut(),
                            core::ptr::null_mut(),
                            core::ptr::null_mut(),
                            core::ptr::null_mut(),
                            core::ptr::null_mut(),
                            core::ptr::null_mut(),
                        );
                        RegCloseKey(hKey);
                    }
                    if GetPrivateProfileStringW(
                        RUSTCONV_WSTR_489B5AD88AD0.as_ptr(),
                        core::ptr::null(),
                        RUSTCONV_WSTR_96A296D224F2.as_ptr(),
                        buf.as_mut_ptr(),
                        ARRAY_SIZE!(buf) as DWORD,
                        RUSTCONV_WSTR_98880C58B650.as_ptr(),
                    ) != 0
                    {
                        s = buf.as_mut_ptr();
                        while *s != 0 {
                            cnt = cnt.wrapping_add(1);
                            s = s.offset(
                                (lstrlenW(s as LPCWSTR) + 1) as isize,
                            );
                        }
                    }
                }
            } else {
                if (dwFlags & MCI_SYSINFO_OPEN) != 0 {
                    TRACE!(b"MCI_SYSINFO_QUANTITY: # of open MCI drivers of type %d\n\0".as_ptr() as PCHAR, (*lpParms).wDeviceType as ::core::ffi::c_int);
                    EnterCriticalSection(&raw mut WINMM_cs);
                    wmd = MciDrivers;
                    while !wmd.is_null() {
                        if (*wmd).wType == (*lpParms).wDeviceType {
                            cnt = cnt.wrapping_add(1);
                        }
                        wmd = (*wmd).lpNext;
                    }
                    LeaveCriticalSection(&raw mut WINMM_cs);
                } else {
                    TRACE!(b"MCI_SYSINFO_QUANTITY: # of installed MCI drivers of type %d\n\0".as_ptr() as PCHAR, (*lpParms).wDeviceType as ::core::ffi::c_int);
                    FIXME!(b"Don't know how to get # of MCI devices of a given type\n\0".as_ptr() as PCHAR);
                    match LOWORD!((*lpParms).wDeviceType) as UINT {
                        MCI_DEVTYPE_CD_AUDIO | MCI_DEVTYPE_WAVEFORM_AUDIO | MCI_DEVTYPE_SEQUENCER => {
                            cnt = 1;
                        }
                        _ => {
                            cnt = 0;
                        }
                    }
                }
            }
            *((*lpParms).lpstrReturn as *mut DWORD) = cnt;
            TRACE!(b"(%ld) => '%ld'\n\0".as_ptr() as PCHAR, (*lpParms).dwNumber as ::core::ffi::c_long, *((*lpParms).lpstrReturn as *mut DWORD) as ::core::ffi::c_long);
            ret = MCI_INTEGER_RETURNED;
        }
        MCI_SYSINFO_INSTALLNAME => {
            TRACE!(b"MCI_SYSINFO_INSTALLNAME\n\0".as_ptr() as PCHAR);
            wmd = MCI_GetDriver(uDevID);
            if !wmd.is_null() {
                ret = MCI_WriteString(
                    (*lpParms).lpstrReturn,
                    (*lpParms).dwRetSize,
                    (*wmd).lpstrDeviceType,
                );
            } else {
                ret = if uDevID == MCI_ALL_DEVICE_ID {
                    MCIERR_CANNOT_USE_ALL
                } else {
                    MCIERR_INVALID_DEVICE_NAME
                };
            }
            TRACE!(b"(%ld) => %s\n\0".as_ptr() as PCHAR, (*lpParms).dwNumber as ::core::ffi::c_long, debugstr_w((*lpParms).lpstrReturn as LPCWSTR));
        }

        MCI_SYSINFO_NAME => {
            s = core::ptr::null_mut();
            if (dwFlags & MCI_SYSINFO_OPEN) != 0 {
                TRACE!(b"MCI_SYSINFO_NAME: nth alias of type %d\n\0".as_ptr() as PCHAR, (if uDevID == MCI_ALL_DEVICE_ID { MCI_ALL_DEVICE_ID as ::core::ffi::c_uint } else { (*lpParms).wDeviceType as ::core::ffi::c_uint }));
                EnterCriticalSection(&raw mut WINMM_cs);
                wmd = MciDrivers;
                while !wmd.is_null() {
                    if uDevID == MCI_ALL_DEVICE_ID || (*lpParms).wDeviceType == (*wmd).wType {
                        cnt = cnt.wrapping_add(1);
                        if cnt == (*lpParms).dwNumber {
                            s = (*wmd).lpstrAlias as LPWSTR;
                            break;
                        }
                    }
                    wmd = (*wmd).lpNext;
                }
                LeaveCriticalSection(&raw mut WINMM_cs);
                ret = if !s.is_null() {
                    MCI_WriteString((*lpParms).lpstrReturn, (*lpParms).dwRetSize, s as LPCWSTR)
                } else {
                    MCIERR_OUTOFRANGE
                };
            } else if MCI_ALL_DEVICE_ID == uDevID {
                TRACE!(b"MCI_SYSINFO_NAME: device #%ld\n\0".as_ptr() as PCHAR, (*lpParms).dwNumber as ::core::ffi::c_long);
                if RegOpenKeyExW(
                    HKEY_LOCAL_MACHINE,
                    &raw const wszHklmMci as LPCWSTR,
                    0,
                    KEY_QUERY_VALUE,
                    &raw mut hKey,
                ) == (ERROR_SUCCESS as LSTATUS)
                {
                    if RegQueryInfoKeyW(
                        hKey,
                        core::ptr::null_mut(),
                        core::ptr::null_mut(),
                        core::ptr::null_mut(),
                        &raw mut cnt,
                        core::ptr::null_mut(),
                        core::ptr::null_mut(),
                        core::ptr::null_mut(),
                        core::ptr::null_mut(),
                        core::ptr::null_mut(),
                        core::ptr::null_mut(),
                        core::ptr::null_mut(),
                    ) == (ERROR_SUCCESS as LSTATUS)
                        && (*lpParms).dwNumber <= cnt
                    {
                        let mut bufLen: DWORD = ARRAY_SIZE!(buf) as DWORD;
                        if RegEnumKeyExW(
                            hKey,
                            (*lpParms).dwNumber.wrapping_sub(1),
                            buf.as_mut_ptr(),
                            &raw mut bufLen,
                            core::ptr::null_mut(),
                            core::ptr::null_mut(),
                            core::ptr::null_mut(),
                            core::ptr::null_mut(),
                        ) == (ERROR_SUCCESS as LSTATUS)
                        {
                            s = buf.as_mut_ptr();
                        }
                    }
                    RegCloseKey(hKey);
                }
                if s.is_null() {
                    if GetPrivateProfileStringW(
                        RUSTCONV_WSTR_489B5AD88AD0.as_ptr(),
                        core::ptr::null(),
                        RUSTCONV_WSTR_96A296D224F2.as_ptr(),
                        buf.as_mut_ptr(),
                        ARRAY_SIZE!(buf) as DWORD,
                        RUSTCONV_WSTR_98880C58B650.as_ptr(),
                    ) != 0
                    {
                        p = buf.as_mut_ptr();
                        while *p != 0 {
                            TRACE!(b"%ld: %s\n\0".as_ptr() as PCHAR, cnt as ::core::ffi::c_long, debugstr_w(p as LPCWSTR));
                            if cnt == (*lpParms).dwNumber.wrapping_sub(1) {
                                s = p;
                                break;
                            }
                            p = p.offset(
                                (lstrlenW(p as LPCWSTR) + 1) as isize,
                            );
                            cnt = cnt.wrapping_add(1);
                        }
                    }
                }
                ret = if !s.is_null() {
                    MCI_WriteString((*lpParms).lpstrReturn, (*lpParms).dwRetSize, s as LPCWSTR)
                } else {
                    MCIERR_OUTOFRANGE
                };
            } else {
                FIXME!(b"MCI_SYSINFO_NAME: nth device of type %d\n\0".as_ptr() as PCHAR, (*lpParms).wDeviceType as ::core::ffi::c_int);
                if 1 != (*lpParms).dwNumber
                    || (*lpParms).wDeviceType < MCI_DEVTYPE_FIRST
                    || (*lpParms).wDeviceType > MCI_DEVTYPE_LAST
                {
                    ret = MCIERR_OUTOFRANGE;
                } else {
                    LoadStringW(
                        hWinMM32Instance,
                        LOWORD!((*lpParms).wDeviceType) as UINT,
                        (*lpParms).lpstrReturn,
                        (*lpParms).dwRetSize as c_int,
                    );
                    ret = 0;
                }
            }
            TRACE!(b"(%ld) => %s\n\0".as_ptr() as PCHAR, (*lpParms).dwNumber as ::core::ffi::c_long, debugstr_w((*lpParms).lpstrReturn as LPCWSTR));
        }
        _ => {
            TRACE!(b"Unsupported flag value=%08lx\n\0".as_ptr() as PCHAR, dwFlags as ::core::ffi::c_ulong);
            ret = MCIERR_UNRECOGNIZED_KEYWORD;
        }
    }
    if (dwFlags & MCI_NOTIFY) != 0 && HRESULT_CODE(ret) == 0 {
        mciDriverNotify((*lpParms).dwCallback as HWND, uDevID, MCI_NOTIFY_SUCCESSFUL);
    }
    return ret;
}
unsafe extern "C" fn MCI_Break(wDevID: UINT, dwFlags: DWORD, lpParms: LPMCI_BREAK_PARMS) -> DWORD {
    let mut dwRet: DWORD;
    if lpParms.is_null() {
        return MCIERR_NULL_PARAMETER_BLOCK as DWORD;
    }
    dwRet = MCI_SendCommandFrom32(
        wDevID as MCIDEVICEID,
        MCI_BREAK as UINT16,
        dwFlags as DWORD_PTR,
        lpParms as DWORD_PTR,
    );
    if dwRet == 0 && (dwFlags & (MCI_NOTIFY as DWORD)) != 0 {
        mciDriverNotify(
            (*lpParms).dwCallback as HWND,
            wDevID as MCIDEVICEID,
            MCI_NOTIFY_SUCCESSFUL as UINT,
        );
    }
    return dwRet;
}
unsafe extern "C" fn MCI_Sound(wDevID: UINT, dwFlags: DWORD, lpParms: LPMCI_SOUND_PARMSW) -> DWORD {
    let mut dwRet: DWORD;
    if dwFlags & MCI_SOUND_NAME as DWORD != 0 {
        if lpParms.is_null() {
            return MCIERR_NULL_PARAMETER_BLOCK as DWORD;
        } else {
            dwRet = (if PlaySoundW(
                (*lpParms).lpstrSoundName,
                core::ptr::null_mut(),
                (SND_ALIAS | (if dwFlags & MCI_WAIT as DWORD != 0 {
                    SND_SYNC
                } else {
                    SND_ASYNC
                })) as DWORD,
            ) != 0 {
                0
            } else {
                MCIERR_HARDWARE
            }) as DWORD;
        }
    } else {
        dwRet = (if PlaySoundW(
            SND_ALIAS_SYSTEMDEFAULT as LPCWSTR,
            core::ptr::null_mut(),
            (SND_ALIAS_ID | (if dwFlags & MCI_WAIT as DWORD != 0 {
                SND_SYNC
            } else {
                SND_ASYNC
            })) as DWORD,
        ) != 0 {
            0
        } else {
            MCIERR_HARDWARE
        }) as DWORD;
    }
    if dwRet == 0 && !lpParms.is_null() && dwFlags & MCI_NOTIFY as DWORD != 0 {
        mciDriverNotify(
            (*lpParms).dwCallback as HWND,
            wDevID as MCIDEVICEID,
            MCI_NOTIFY_SUCCESSFUL as UINT,
        );
    }
    return dwRet;
}
#[no_mangle]
pub unsafe extern "C" fn MCI_SendCommand(mut wDevID: UINT, mut wMsg: UINT16, mut dwParam1: DWORD_PTR, mut dwParam2: DWORD_PTR) -> DWORD {
    let mut dwRet: DWORD = MCIERR_UNRECOGNIZED_COMMAND as DWORD;
    match (wMsg as ::core::ffi::c_int) as u32 {
        MCI_OPEN => {
            dwRet = MCI_Open(dwParam1 as DWORD, dwParam2 as LPMCI_OPEN_PARMSW);
        }
        MCI_CLOSE => {
            dwRet = MCI_Close(wDevID, dwParam1 as DWORD, dwParam2 as LPMCI_GENERIC_PARMS);
        }
        MCI_SYSINFO => {
            dwRet = MCI_SysInfo(wDevID, dwParam1 as DWORD, dwParam2 as LPMCI_SYSINFO_PARMSW);
        }
        MCI_BREAK => {
            dwRet = MCI_Break(wDevID, dwParam1 as DWORD, dwParam2 as LPMCI_BREAK_PARMS);
        }
        MCI_SOUND => {
            dwRet = MCI_Sound(wDevID, dwParam1 as DWORD, dwParam2 as LPMCI_SOUND_PARMSW);
        }
        _ => {
            if (wDevID as UINT16) == (MCI_ALL_DEVICE_ID as UINT16) {
                FIXME!(b"unhandled MCI_ALL_DEVICE_ID\n\0".as_ptr() as PCHAR);
                dwRet = MCIERR_CANNOT_USE_ALL as DWORD;
            } else {
                dwRet = MCI_SendCommandFrom32(wDevID as MCIDEVICEID, wMsg, dwParam1, dwParam2);
            }
        }
    }
    return dwRet;
}
unsafe extern "C" fn MCI_CleanUp(dwRet: LRESULT, wMsg: UINT, dwParam2: DWORD_PTR) -> LRESULT {
    if LOWORD!(dwRet) != 0 {
        return LOWORD!(dwRet) as LRESULT;
    }
    match wMsg {
        MCI_GETDEVCAPS => match (dwRet as DWORD) & 0xFFFF0000 {
            0 | MCI_COLONIZED3_RETURN | MCI_COLONIZED4_RETURN | MCI_INTEGER_RETURNED => {}
            x if (x) as u32 == MCI_RESOURCE_RETURNED | MCI_RESOURCE_DRIVER => {
                let mut lmgp: LPMCI_GETDEVCAPS_PARMS = ::core::ptr::null_mut::<tagMCI_GETDEVCAPS_PARMS>();
                lmgp = dwParam2 as LPMCI_GETDEVCAPS_PARMS;
                TRACE!(b"Changing %08lx to %08x\n\0".as_ptr() as PCHAR, (*lmgp).dwReturn as ::core::ffi::c_ulong, LOWORD!((*lmgp).dwReturn) as ::core::ffi::c_uint);
                (*lmgp).dwReturn = LOWORD!((*lmgp).dwReturn) as DWORD;
            }
            __c if __c == MCI_RESOURCE_RETURNED as _ => {
                let mut lmgp: LPMCI_GETDEVCAPS_PARMS = ::core::ptr::null_mut::<tagMCI_GETDEVCAPS_PARMS>();
                lmgp = dwParam2 as LPMCI_GETDEVCAPS_PARMS;
                TRACE!(b"Changing %08lx to %08x\n\0".as_ptr() as PCHAR, (*lmgp).dwReturn as ::core::ffi::c_ulong, LOWORD!((*lmgp).dwReturn) as ::core::ffi::c_uint);
                (*lmgp).dwReturn = LOWORD!((*lmgp).dwReturn) as DWORD;
            }
            _ => {
                WINE_FIXME!("Unsupported value for hiword (%04x) returned by DriverProc(%s)\n", HIWORD!(dwRet) as ::core::ffi::c_int, MCI_MessageToString(wMsg));
            }
        },
        MCI_STATUS => match (dwRet as DWORD) & 0xFFFF0000 {
            0 | MCI_COLONIZED3_RETURN | MCI_COLONIZED4_RETURN | MCI_INTEGER_RETURNED => {}
            x if (x) as u32 == MCI_RESOURCE_RETURNED | MCI_RESOURCE_DRIVER => {
                let mut lsp: LPMCI_STATUS_PARMS = ::core::ptr::null_mut::<tagMCI_STATUS_PARMS>();
                lsp = dwParam2 as LPMCI_STATUS_PARMS;
                TRACE!(b"Changing %08Ix to %08x\n\0".as_ptr() as PCHAR, (*lsp).dwReturn as usize, LOWORD!((*lsp).dwReturn) as ::core::ffi::c_uint);
                (*lsp).dwReturn = LOWORD!((*lsp).dwReturn) as DWORD_PTR;
            }
            __c if __c == MCI_RESOURCE_RETURNED as _ => {
                let mut lsp: LPMCI_STATUS_PARMS = ::core::ptr::null_mut::<tagMCI_STATUS_PARMS>();
                lsp = dwParam2 as LPMCI_STATUS_PARMS;
                TRACE!(b"Changing %08Ix to %08x\n\0".as_ptr() as PCHAR, (*lsp).dwReturn as usize, LOWORD!((*lsp).dwReturn) as ::core::ffi::c_uint);
                (*lsp).dwReturn = LOWORD!((*lsp).dwReturn) as DWORD_PTR;
            }
            _ => {
                WINE_FIXME!("Unsupported value for hiword (%04x) returned by DriverProc(%s)\n", HIWORD!(dwRet) as ::core::ffi::c_int, MCI_MessageToString(wMsg));
            }
        },
        MCI_SYSINFO => match (dwRet as DWORD) & 0xFFFF0000 {
            0 | MCI_INTEGER_RETURNED => {}
            _ => {
                WINE_FIXME!("Unsupported value for hiword (%04x)\n", HIWORD!(dwRet) as ::core::ffi::c_int);
            }
        },
        _ => {
            if (HIWORD!(dwRet) as c_int) != 0 {
                WINE_FIXME!("Got non null hiword for dwRet=0x%08Ix for command %s\n", dwRet, MCI_MessageToString(wMsg));
            }
        }
    }
    return LOWORD!(dwRet) as LRESULT;
}

#[no_mangle]
pub unsafe extern "system" fn mciGetErrorStringW(wError: MCIERROR, lpstrBuffer: LPWSTR, uLength: UINT) -> BOOL {
    let mut ret: BOOL = (FALSE) as BOOL;
    if !lpstrBuffer.is_null() && uLength > 0 && wError >= MCIERR_BASE && wError <= MCIERR_CUSTOM_DRIVER_BASE {
        if LoadStringW(hWinMM32Instance, wError, lpstrBuffer, (uLength) as i32) > 0 {
            ret = (TRUE) as BOOL;
        }
    }
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn mciGetErrorStringA(dwError: MCIERROR, lpstrBuffer: LPSTR, uLength: UINT) -> BOOL {
    let mut ret: BOOL = FALSE as BOOL;

    if !lpstrBuffer.is_null()
        && uLength > 0 as UINT
        && dwError >= MCIERR_BASE as MCIERROR
        && dwError <= MCIERR_CUSTOM_DRIVER_BASE as MCIERROR
    {
        if LoadStringA(
            hWinMM32Instance,
            dwError as UINT,
            lpstrBuffer,
            uLength as ::core::ffi::c_int,
        ) > 0 as ::core::ffi::c_int
        {
            ret = TRUE as BOOL;
        }
    }
    ret
}

#[no_mangle]
pub unsafe extern "system" fn mciDriverNotify(hWndCallBack: HWND, wDevID: MCIDEVICEID, wStatus: UINT) -> BOOL {
    return PostMessageW(hWndCallBack, MM_MCINOTIFY as UINT, wStatus as WPARAM, wDevID as LPARAM);
}

#[no_mangle]
pub unsafe extern "system" fn mciGetDriverData(uDeviceID: MCIDEVICEID) -> DWORD_PTR {
    let mut wmd: LPWINE_MCIDRIVER;

    wmd = MCI_GetDriver(uDeviceID);

    if wmd.is_null() {
        WARN!(b"Bad uDeviceID\n\0".as_ptr() as PCHAR);
        return 0;
    }

    (*wmd).dwPrivate
}

#[no_mangle]
pub unsafe extern "system" fn mciSetDriverData(uDeviceID: MCIDEVICEID, data: DWORD_PTR) -> BOOL {
    let mut wmd: LPWINE_MCIDRIVER;

    wmd = MCI_GetDriver(uDeviceID);

    if wmd.is_null() {
        WARN!(b"Bad uDeviceID\n\0".as_ptr() as PCHAR);
        return (FALSE) as BOOL;
    }

    (*wmd).dwPrivate = data;
    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn mciSendCommandW(wDevID: MCIDEVICEID, wMsg: UINT, dwParam1: DWORD_PTR, dwParam2: DWORD_PTR) -> DWORD {
    let mut dwRet: DWORD;

    dwRet = MCI_SendCommand(wDevID, (wMsg) as UINT16, dwParam1, dwParam2);
    dwRet = (MCI_CleanUp((dwRet) as LRESULT, wMsg, dwParam2)) as DWORD;
    return dwRet;
}

#[no_mangle]
pub unsafe extern "system" fn mciSendCommandA(wDevID: MCIDEVICEID, wMsg: UINT, dwParam1: DWORD_PTR, mut dwParam2: DWORD_PTR) -> DWORD {
    let mut ret: DWORD;
    let mut mapped: core::ffi::c_int;

    TRACE!(b"(%08x, %s, %08Ix, %08Ix)\n\0".as_ptr() as PCHAR, wDevID as ::core::ffi::c_uint, MCI_MessageToString(wMsg), dwParam1 as usize, dwParam2 as usize);

    mapped = MCI_MapMsgAtoW(wMsg, dwParam1, &raw mut dwParam2);
    if mapped == -1 {
        FIXME!(b"message %04x mapping failed\n\0".as_ptr() as PCHAR, wMsg as ::core::ffi::c_uint);
        return MCIERR_OUT_OF_MEMORY;
    }
    ret = mciSendCommandW(wDevID, wMsg, dwParam1, dwParam2);
    if mapped != 0 {
        MCI_UnmapMsgAtoW(wMsg, dwParam1, dwParam2, ret);
    }
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn mciGetDeviceIDA(lpstrName: LPCSTR) -> UINT {
    let w: LPWSTR = MCI_strdupAtoW(lpstrName);
    let mut ret: UINT = MCIERR_OUT_OF_MEMORY;

    if !w.is_null() {
        ret = mciGetDeviceIDW(w as LPCWSTR);
        HeapFree(GetProcessHeap(), 0, w as PVOID);
    }
    ret
}

#[no_mangle]
pub unsafe extern "system" fn mciGetDeviceIDW(lpwstrName: LPCWSTR) -> UINT {
    MCI_GetDriverFromString(lpwstrName)
}

unsafe extern "system" fn MCI_DefYieldProc(wDevID: MCIDEVICEID, data: DWORD) -> UINT {
    let mut ret: INT16;
    let mut msg: MSG = core::mem::zeroed();

    if (HIWORD!(data) != 0 && HWND_16(GetActiveWindow()) != HIWORD!(data))
        || (GetAsyncKeyState(LOWORD!(data) as c_int) & 1) == 0
    {
        PeekMessageW(
            &raw mut msg,
            core::ptr::null_mut(),
            0,
            0,
            PM_REMOVE | PM_QS_SENDMESSAGE,
        );
        ret = 0;
    } else {
        msg.hwnd = HWND_32(HIWORD!(data));
        while ((PeekMessageW(
            &raw mut msg,
            msg.hwnd,
            WM_KEYFIRST,
            WM_KEYLAST,
            PM_REMOVE,
        )) == 0) {}
        ret = -1;
    }

    ret as UINT
}

#[no_mangle]
pub unsafe extern "system" fn mciSetYieldProc(uDeviceID: MCIDEVICEID, fpYieldProc: YIELDPROC, dwYieldData: DWORD) -> BOOL {
    let mut wmd: LPWINE_MCIDRIVER;

    wmd = MCI_GetDriver(uDeviceID);
    if wmd.is_null() {
        WARN!(b"Bad uDeviceID\n\0".as_ptr() as PCHAR);
        return (FALSE) as BOOL;
    }

    (*wmd).lpfnYieldProc = fpYieldProc;
    (*wmd).dwYieldData = dwYieldData;

    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn mciGetDeviceIDFromElementIDA(dwElementID: DWORD, lpstrType: LPCSTR) -> UINT {
    let w: LPWSTR = MCI_strdupAtoW(lpstrType);
    let mut ret: UINT = 0;

    if !w.is_null() {
        ret = mciGetDeviceIDFromElementIDW(dwElementID, w as LPCWSTR);
        HeapFree(GetProcessHeap(), 0, w as *mut core::ffi::c_void);
    }
    ret
}

#[no_mangle]
pub unsafe extern "system" fn mciGetDeviceIDFromElementIDW(
    dwElementID: DWORD,
    lpstrType: LPCWSTR,
) -> UINT {
    FIXME!(b"(%lu, %s) stub\n\0".as_ptr() as PCHAR, dwElementID as ::core::ffi::c_ulong, debugstr_w(lpstrType));
    0
}

#[no_mangle]
pub unsafe extern "system" fn mciGetYieldProc(uDeviceID: MCIDEVICEID, lpdwYieldData: *mut DWORD) -> YIELDPROC {
    let mut wmd: LPWINE_MCIDRIVER;

    wmd = MCI_GetDriver(uDeviceID as UINT);
    if wmd.is_null() {
        WARN!("Bad uDeviceID\n");
        return None;
    }
    if (*wmd).lpfnYieldProc.is_none() {
        WARN!("No proc set\n");
        return None;
    }
    if !lpdwYieldData.is_null() {
        *lpdwYieldData = (*wmd).dwYieldData;
    }
    (*wmd).lpfnYieldProc
}

#[no_mangle]
pub unsafe extern "system" fn mciGetCreatorTask(uDeviceID: MCIDEVICEID) -> HTASK {
    let wmd: LPWINE_MCIDRIVER = MCI_GetDriver(uDeviceID);
    let mut ret: HTASK = core::ptr::null_mut();
    if !wmd.is_null() {
        ret = (*wmd).CreatorThread as DWORD_PTR as HTASK;
    }
    ret
}


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * MCI internal functions
//  *
//  * Copyright 1998/1999 Eric Pouech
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
// /* TODO:
//  * - implement WINMM (32bit) multitasking and use it in all MCI drivers
//  *   instead of the home grown one
//  * - 16bit mmTaskXXX functions are currently broken because the 16
//  *   loader does not support binary command lines => provide Wine's
//  *   own mmtask.tsk not using binary command line.
//  * - correctly handle the MCI_ALL_DEVICE_ID in functions.
//  * - finish mapping 16 <=> 32 of MCI structures and commands
//  * - implement auto-open feature (ie, when a string command is issued
//  *   for a not yet opened device, MCI automatically opens it)
//  * - use a default registry setting to replace the [mci] section in
//  *   configuration file (layout of info in registry should be compatible
//  *   with all Windows' version - which use different layouts of course)
//  * - implement automatic open
//  *      + only works on string interface, on regular devices (don't work on all
//  *        nor custom devices)
//  * - command table handling isn't thread safe
//  */
//
// #include <stdlib.h>
// #include <stdarg.h>
// #include <stdio.h>
// #include <string.h>
//
// #include "windef.h"
// #include "winbase.h"
// #include "wingdi.h"
// #include "mmsystem.h"
// #include "winuser.h"
// #include "winnls.h"
// #include "winreg.h"
// #include "wownt32.h"
//
// #include "digitalv.h"
// #include "winemm.h"
//
// #include "wine/debug.h"
//
// WINE_DEFAULT_DEBUG_CHANNEL(mci);
//
// /* First MCI valid device ID (0 means error) */
// #define MCI_MAGIC 0x0001
//
// /* MCI settings */
// static const WCHAR wszHklmMci  [] = L"Software\\Microsoft\\Windows NT\\CurrentVersion\\MCI";
//
// static WINE_MCIDRIVER *MciDrivers;
//
// static UINT WINAPI MCI_DefYieldProc(MCIDEVICEID wDevID, DWORD data);
// static UINT MCI_SetCommandTable(HGLOBAL hMem, UINT uDevType);
//
// /* dup a string and uppercase it */
// static inline LPWSTR str_dup_upper( LPCWSTR str )
// {
//     INT len = (lstrlenW(str) + 1) * sizeof(WCHAR);
//     LPWSTR p = HeapAlloc( GetProcessHeap(), 0, len );
//     if (p)
//     {
//         memcpy( p, str, len );
//         CharUpperW( p );
//     }
//     return p;
// }
//
// /**************************************************************************
//  * 				MCI_GetDriver			[internal]
//  */
// static LPWINE_MCIDRIVER	MCI_GetDriver(UINT wDevID)
// {
//     LPWINE_MCIDRIVER	wmd = 0;
//
//     EnterCriticalSection(&WINMM_cs);
//     for (wmd = MciDrivers; wmd; wmd = wmd->lpNext) {
// 	if (wmd->wDeviceID == wDevID)
// 	    break;
//     }
//     LeaveCriticalSection(&WINMM_cs);
//     return wmd;
// }
//
// /**************************************************************************
//  * 				MCI_GetDriverFromString		[internal]
//  */
// static UINT MCI_GetDriverFromString(LPCWSTR lpstrName)
// {
//     LPWINE_MCIDRIVER	wmd;
//     UINT		ret = 0;
//
//     if (!lpstrName)
// 	return 0;
//
//     if (!wcsicmp(lpstrName, L"ALL"))
// 	return MCI_ALL_DEVICE_ID;
//
//     EnterCriticalSection(&WINMM_cs);
//     for (wmd = MciDrivers; wmd; wmd = wmd->lpNext) {
// 	if (wmd->lpstrAlias && wcsicmp(wmd->lpstrAlias, lpstrName) == 0) {
// 	    ret = wmd->wDeviceID;
// 	    break;
// 	}
//     }
//     LeaveCriticalSection(&WINMM_cs);
//
//     return ret;
// }
//
// /**************************************************************************
//  * 			MCI_MessageToString			[internal]
//  */
// static const char* MCI_MessageToString(UINT wMsg)
// {
//
//
//     switch (wMsg) {
//         case (DRV_LOAD): return #DRV_LOAD;
//         case (DRV_ENABLE): return #DRV_ENABLE;
//         case (DRV_OPEN): return #DRV_OPEN;
//         case (DRV_CLOSE): return #DRV_CLOSE;
//         case (DRV_DISABLE): return #DRV_DISABLE;
//         case (DRV_FREE): return #DRV_FREE;
//         case (DRV_CONFIGURE): return #DRV_CONFIGURE;
//         case (DRV_QUERYCONFIGURE): return #DRV_QUERYCONFIGURE;
//         case (DRV_INSTALL): return #DRV_INSTALL;
//         case (DRV_REMOVE): return #DRV_REMOVE;
//         case (DRV_EXITSESSION): return #DRV_EXITSESSION;
//         case (DRV_EXITAPPLICATION): return #DRV_EXITAPPLICATION;
//         case (DRV_POWER): return #DRV_POWER;
// 	case (MCI_BREAK): return #MCI_BREAK;
// 	case (MCI_CLOSE): return #MCI_CLOSE;
// 	case (MCI_CLOSE_DRIVER): return #MCI_CLOSE_DRIVER;
// 	case (MCI_COPY): return #MCI_COPY;
// 	case (MCI_CUE): return #MCI_CUE;
// 	case (MCI_CUT): return #MCI_CUT;
// 	case (MCI_DELETE): return #MCI_DELETE;
// 	case (MCI_ESCAPE): return #MCI_ESCAPE;
// 	case (MCI_FREEZE): return #MCI_FREEZE;
// 	case (MCI_PAUSE): return #MCI_PAUSE;
// 	case (MCI_PLAY): return #MCI_PLAY;
// 	case (MCI_GETDEVCAPS): return #MCI_GETDEVCAPS;
// 	case (MCI_INFO): return #MCI_INFO;
// 	case (MCI_LOAD): return #MCI_LOAD;
// 	case (MCI_OPEN): return #MCI_OPEN;
// 	case (MCI_OPEN_DRIVER): return #MCI_OPEN_DRIVER;
// 	case (MCI_PASTE): return #MCI_PASTE;
// 	case (MCI_PUT): return #MCI_PUT;
// 	case (MCI_REALIZE): return #MCI_REALIZE;
// 	case (MCI_RECORD): return #MCI_RECORD;
// 	case (MCI_RESUME): return #MCI_RESUME;
// 	case (MCI_SAVE): return #MCI_SAVE;
// 	case (MCI_SEEK): return #MCI_SEEK;
// 	case (MCI_SET): return #MCI_SET;
// 	case (MCI_SOUND): return #MCI_SOUND;
// 	case (MCI_SPIN): return #MCI_SPIN;
// 	case (MCI_STATUS): return #MCI_STATUS;
// 	case (MCI_STEP): return #MCI_STEP;
// 	case (MCI_STOP): return #MCI_STOP;
// 	case (MCI_SYSINFO): return #MCI_SYSINFO;
// 	case (MCI_UNFREEZE): return #MCI_UNFREEZE;
// 	case (MCI_UPDATE): return #MCI_UPDATE;
// 	case (MCI_WHERE): return #MCI_WHERE;
// 	case (MCI_WINDOW): return #MCI_WINDOW;
// 	/* constants for digital video */
// 	case (MCI_CAPTURE): return #MCI_CAPTURE;
// 	case (MCI_MONITOR): return #MCI_MONITOR;
// 	case (MCI_RESERVE): return #MCI_RESERVE;
// 	case (MCI_SETAUDIO): return #MCI_SETAUDIO;
// 	case (MCI_SIGNAL): return #MCI_SIGNAL;
// 	case (MCI_SETVIDEO): return #MCI_SETVIDEO;
// 	case (MCI_QUALITY): return #MCI_QUALITY;
// 	case (MCI_LIST): return #MCI_LIST;
// 	case (MCI_UNDO): return #MCI_UNDO;
// 	case (MCI_CONFIGURE): return #MCI_CONFIGURE;
// 	case (MCI_RESTORE): return #MCI_RESTORE;
// #undef CASE
//     default:
//         return wine_dbg_sprintf("MCI_<<%04X>>", wMsg);
//     }
// }
//
// static LPWSTR MCI_strdupAtoW( LPCSTR str )
// {
//     LPWSTR ret;
//     INT len;
//
//     if (!str) return NULL;
//     len = MultiByteToWideChar( CP_ACP, 0, str, -1, NULL, 0 );
//     ret = HeapAlloc( GetProcessHeap(), 0, len * sizeof(WCHAR) );
//     if (ret) MultiByteToWideChar( CP_ACP, 0, str, -1, ret, len );
//     return ret;
// }
//
// static int MCI_MapMsgAtoW(UINT msg, DWORD_PTR dwParam1, DWORD_PTR *dwParam2)
// {
//     if (msg < DRV_RESERVED) return 0;
//
//     switch (msg)
//     {
//     case MCI_CLOSE:
//     case MCI_CONFIGURE:
//     case MCI_PLAY:
//     case MCI_SEEK:
//     case MCI_STOP:
//     case MCI_PAUSE:
//     case MCI_GETDEVCAPS:
//     case MCI_SPIN:
//     case MCI_SET:
//     case MCI_STEP:
//     case MCI_RECORD:
//     case MCI_BREAK:
//     case MCI_STATUS:
//     case MCI_CUE:
//     case MCI_REALIZE:
//     case MCI_PUT:
//     case MCI_WHERE:
//     case MCI_FREEZE:
//     case MCI_UNFREEZE:
//     case MCI_CUT:
//     case MCI_COPY:
//     case MCI_PASTE:
//     case MCI_UPDATE:
//     case MCI_RESUME:
//     case MCI_DELETE:
//     case MCI_MONITOR:
//     case MCI_SIGNAL:
//     case MCI_UNDO:
//         return 0;
//
//     case MCI_OPEN:
//         {   /* MCI_ANIM_OPEN_PARMS is the largest known MCI_OPEN_PARMS
//              * structure, larger than MCI_WAVE_OPEN_PARMS */
//             MCI_ANIM_OPEN_PARMSA *mci_openA = (MCI_ANIM_OPEN_PARMSA*)*dwParam2;
//             MCI_ANIM_OPEN_PARMSW *mci_openW;
//             DWORD_PTR *ptr;
//
//             ptr = HeapAlloc(GetProcessHeap(), 0, sizeof(DWORD_PTR) + sizeof(*mci_openW));
//             if (!ptr) return -1;
//
//             *ptr++ = *dwParam2; /* save the previous pointer */
//             *dwParam2 = (DWORD_PTR)ptr;
//             mci_openW = (MCI_ANIM_OPEN_PARMSW *)ptr;
//
//             if (dwParam1 & MCI_NOTIFY)
//                 mci_openW->dwCallback = mci_openA->dwCallback;
//
//             if (dwParam1 & MCI_OPEN_TYPE)
//             {
//                 if (dwParam1 & MCI_OPEN_TYPE_ID)
//                     mci_openW->lpstrDeviceType = (LPCWSTR)mci_openA->lpstrDeviceType;
//                 else
//                     mci_openW->lpstrDeviceType = MCI_strdupAtoW(mci_openA->lpstrDeviceType);
//             }
//             if (dwParam1 & MCI_OPEN_ELEMENT)
//             {
//                 if (dwParam1 & MCI_OPEN_ELEMENT_ID)
//                     mci_openW->lpstrElementName = (LPCWSTR)mci_openA->lpstrElementName;
//                 else
//                     mci_openW->lpstrElementName = MCI_strdupAtoW(mci_openA->lpstrElementName);
//             }
//             if (dwParam1 & MCI_OPEN_ALIAS)
//                 mci_openW->lpstrAlias = MCI_strdupAtoW(mci_openA->lpstrAlias);
//             /* We don't know how many DWORD follow, as
//              * the structure depends on the device. */
//             if (HIWORD(dwParam1))
//                 memcpy(&mci_openW->dwStyle, &mci_openA->dwStyle, sizeof(MCI_ANIM_OPEN_PARMSW) - sizeof(MCI_OPEN_PARMSW));
//         }
//         return 1;
//
//     case MCI_WINDOW:
//         if (dwParam1 & MCI_ANIM_WINDOW_TEXT)
//         {
//             MCI_ANIM_WINDOW_PARMSA *mci_windowA = (MCI_ANIM_WINDOW_PARMSA *)*dwParam2;
//             MCI_ANIM_WINDOW_PARMSW *mci_windowW;
//
//             mci_windowW = HeapAlloc(GetProcessHeap(), 0, sizeof(*mci_windowW));
//             if (!mci_windowW) return -1;
//
//             *dwParam2 = (DWORD_PTR)mci_windowW;
//
//             mci_windowW->lpstrText = MCI_strdupAtoW(mci_windowA->lpstrText);
//
//             if (dwParam1 & MCI_NOTIFY)
//                 mci_windowW->dwCallback = mci_windowA->dwCallback;
//             if (dwParam1 & MCI_ANIM_WINDOW_HWND)
//                 mci_windowW->hWnd = mci_windowA->hWnd;
//             if (dwParam1 & MCI_ANIM_WINDOW_STATE)
//                 mci_windowW->nCmdShow = mci_windowA->nCmdShow;
//
//             return 1;
//         }
//         return 0;
//
//     case MCI_SYSINFO:
//         if (dwParam1 & (MCI_SYSINFO_INSTALLNAME | MCI_SYSINFO_NAME))
//         {
//             MCI_SYSINFO_PARMSA *mci_sysinfoA = (MCI_SYSINFO_PARMSA *)*dwParam2;
//             MCI_SYSINFO_PARMSW *mci_sysinfoW;
//             DWORD_PTR *ptr;
//
//             ptr = HeapAlloc(GetProcessHeap(), 0, sizeof(*mci_sysinfoW) + sizeof(DWORD_PTR));
//             if (!ptr) return -1;
//
//             *ptr++ = *dwParam2; /* save the previous pointer */
//             *dwParam2 = (DWORD_PTR)ptr;
//             mci_sysinfoW = (MCI_SYSINFO_PARMSW *)ptr;
//
//             if (dwParam1 & MCI_NOTIFY)
//                 mci_sysinfoW->dwCallback = mci_sysinfoA->dwCallback;
//
//             /* Size is measured in numbers of characters, despite what MSDN says. */
//             mci_sysinfoW->dwRetSize = mci_sysinfoA->dwRetSize;
//             mci_sysinfoW->lpstrReturn = HeapAlloc(GetProcessHeap(), 0, mci_sysinfoW->dwRetSize * sizeof(WCHAR));
//             mci_sysinfoW->dwNumber = mci_sysinfoA->dwNumber;
//             mci_sysinfoW->wDeviceType = mci_sysinfoA->wDeviceType;
//             return 1;
//         }
//         return 0;
//     case MCI_INFO:
//         {
//             MCI_DGV_INFO_PARMSA *mci_infoA = (MCI_DGV_INFO_PARMSA *)*dwParam2;
//             MCI_DGV_INFO_PARMSW *mci_infoW;
//             DWORD_PTR *ptr;
//
//             ptr = HeapAlloc(GetProcessHeap(), 0, sizeof(*mci_infoW) + sizeof(DWORD_PTR));
//             if (!ptr) return -1;
//
//             *ptr++ = *dwParam2; /* save the previous pointer */
//             *dwParam2 = (DWORD_PTR)ptr;
//             mci_infoW = (MCI_DGV_INFO_PARMSW *)ptr;
//
//             if (dwParam1 & MCI_NOTIFY)
//                 mci_infoW->dwCallback = mci_infoA->dwCallback;
//
//             /* Size is measured in numbers of characters. */
//             mci_infoW->dwRetSize = mci_infoA->dwRetSize;
//             mci_infoW->lpstrReturn = HeapAlloc(GetProcessHeap(), 0, mci_infoW->dwRetSize * sizeof(WCHAR));
//             if (dwParam1 & MCI_DGV_INFO_ITEM)
//                 mci_infoW->dwItem = mci_infoA->dwItem;
//             return 1;
//         }
//     case MCI_SAVE:
//     case MCI_LOAD:
//     case MCI_CAPTURE:
//     case MCI_RESTORE:
//         {   /* All these commands have the same layout: callback + string + optional rect */
//             MCI_OVLY_LOAD_PARMSA *mci_loadA = (MCI_OVLY_LOAD_PARMSA *)*dwParam2;
//             MCI_OVLY_LOAD_PARMSW *mci_loadW;
//
//             mci_loadW = HeapAlloc(GetProcessHeap(), 0, sizeof(*mci_loadW));
//             if (!mci_loadW) return -1;
//
//             *dwParam2 = (DWORD_PTR)mci_loadW;
//             if (dwParam1 & MCI_NOTIFY)
//                 mci_loadW->dwCallback = mci_loadA->dwCallback;
//             mci_loadW->lpfilename = MCI_strdupAtoW(mci_loadA->lpfilename);
//             if ((MCI_SAVE    == msg && dwParam1 & MCI_DGV_RECT) ||
//                 (MCI_LOAD    == msg && dwParam1 & MCI_OVLY_RECT) ||
//                 (MCI_CAPTURE == msg && dwParam1 & MCI_DGV_CAPTURE_AT) ||
//                 (MCI_RESTORE == msg && dwParam1 & MCI_DGV_RESTORE_AT))
//                 mci_loadW->rc = mci_loadA->rc;
//             return 1;
//         }
//     case MCI_SOUND:
//     case MCI_ESCAPE:
//         {   /* All these commands have the same layout: callback + string */
//             MCI_VD_ESCAPE_PARMSA *mci_vd_escapeA = (MCI_VD_ESCAPE_PARMSA *)*dwParam2;
//             MCI_VD_ESCAPE_PARMSW *mci_vd_escapeW;
//
//             mci_vd_escapeW = HeapAlloc(GetProcessHeap(), 0, sizeof(*mci_vd_escapeW));
//             if (!mci_vd_escapeW) return -1;
//
//             *dwParam2 = (DWORD_PTR)mci_vd_escapeW;
//             if (dwParam1 & MCI_NOTIFY)
//                 mci_vd_escapeW->dwCallback = mci_vd_escapeA->dwCallback;
//             mci_vd_escapeW->lpstrCommand = MCI_strdupAtoW(mci_vd_escapeA->lpstrCommand);
//             return 1;
//         }
//     case MCI_SETAUDIO:
//     case MCI_SETVIDEO:
//         if (!(dwParam1 & (MCI_DGV_SETVIDEO_QUALITY | MCI_DGV_SETVIDEO_ALG
//                         | MCI_DGV_SETAUDIO_QUALITY | MCI_DGV_SETAUDIO_ALG)))
//             return 0;
//         /* fall through to default */
//     case MCI_RESERVE:
//     case MCI_QUALITY:
//     case MCI_LIST:
//     default:
//         FIXME("Message %s needs translation\n", MCI_MessageToString(msg));
//         return 0; /* pass through untouched */
//     }
// }
//
// static void MCI_UnmapMsgAtoW(UINT msg, DWORD_PTR dwParam1, DWORD_PTR dwParam2,
//                               DWORD result)
// {
//     switch (msg)
//     {
//     case MCI_OPEN:
//         {
//             DWORD_PTR *ptr = (DWORD_PTR *)dwParam2 - 1;
//             MCI_OPEN_PARMSA *mci_openA = (MCI_OPEN_PARMSA *)*ptr;
//             MCI_OPEN_PARMSW *mci_openW = (MCI_OPEN_PARMSW *)dwParam2;
//
//             mci_openA->wDeviceID = mci_openW->wDeviceID;
//
//             if (dwParam1 & MCI_OPEN_TYPE)
//             {
//                 if (!(dwParam1 & MCI_OPEN_TYPE_ID))
//                     HeapFree(GetProcessHeap(), 0, (LPWSTR)mci_openW->lpstrDeviceType);
//             }
//             if (dwParam1 & MCI_OPEN_ELEMENT)
//             {
//                 if (!(dwParam1 & MCI_OPEN_ELEMENT_ID))
//                     HeapFree(GetProcessHeap(), 0, (LPWSTR)mci_openW->lpstrElementName);
//             }
//             if (dwParam1 & MCI_OPEN_ALIAS)
//                 HeapFree(GetProcessHeap(), 0, (LPWSTR)mci_openW->lpstrAlias);
//             HeapFree(GetProcessHeap(), 0, ptr);
//         }
//         break;
//     case MCI_WINDOW:
//         if (dwParam1 & MCI_ANIM_WINDOW_TEXT)
//         {
//             MCI_ANIM_WINDOW_PARMSW *mci_windowW = (MCI_ANIM_WINDOW_PARMSW *)dwParam2;
//
//             HeapFree(GetProcessHeap(), 0, (void*)mci_windowW->lpstrText);
//             HeapFree(GetProcessHeap(), 0, mci_windowW);
//         }
//         break;
//
//     case MCI_SYSINFO:
//         if (dwParam1 & (MCI_SYSINFO_INSTALLNAME | MCI_SYSINFO_NAME))
//         {
//             DWORD_PTR *ptr = (DWORD_PTR *)dwParam2 - 1;
//             MCI_SYSINFO_PARMSA *mci_sysinfoA = (MCI_SYSINFO_PARMSA *)*ptr;
//             MCI_SYSINFO_PARMSW *mci_sysinfoW = (MCI_SYSINFO_PARMSW *)dwParam2;
//
//             if (!result)
//             {
//                 WideCharToMultiByte(CP_ACP, 0,
//                                     mci_sysinfoW->lpstrReturn, -1,
//                                     mci_sysinfoA->lpstrReturn, mci_sysinfoA->dwRetSize,
//                                     NULL, NULL);
//             }
//
//             HeapFree(GetProcessHeap(), 0, mci_sysinfoW->lpstrReturn);
//             HeapFree(GetProcessHeap(), 0, ptr);
//         }
//         break;
//     case MCI_INFO:
//         {
//             DWORD_PTR *ptr = (DWORD_PTR *)dwParam2 - 1;
//             MCI_INFO_PARMSA *mci_infoA = (MCI_INFO_PARMSA *)*ptr;
//             MCI_INFO_PARMSW *mci_infoW = (MCI_INFO_PARMSW *)dwParam2;
//
//             if (!result)
//             {
//                 WideCharToMultiByte(CP_ACP, 0,
//                                     mci_infoW->lpstrReturn, -1,
//                                     mci_infoA->lpstrReturn, mci_infoA->dwRetSize,
//                                     NULL, NULL);
//             }
//
//             HeapFree(GetProcessHeap(), 0, mci_infoW->lpstrReturn);
//             HeapFree(GetProcessHeap(), 0, ptr);
//         }
//         break;
//     case MCI_SAVE:
//     case MCI_LOAD:
//     case MCI_CAPTURE:
//     case MCI_RESTORE:
//         {   /* All these commands have the same layout: callback + string + optional rect */
//             MCI_OVLY_LOAD_PARMSW *mci_loadW = (MCI_OVLY_LOAD_PARMSW *)dwParam2;
//
//             HeapFree(GetProcessHeap(), 0, (void*)mci_loadW->lpfilename);
//             HeapFree(GetProcessHeap(), 0, mci_loadW);
//         }
//         break;
//     case MCI_SOUND:
//     case MCI_ESCAPE:
//         {   /* All these commands have the same layout: callback + string */
//             MCI_VD_ESCAPE_PARMSW *mci_vd_escapeW = (MCI_VD_ESCAPE_PARMSW *)dwParam2;
//
//             HeapFree(GetProcessHeap(), 0, (void*)mci_vd_escapeW->lpstrCommand);
//             HeapFree(GetProcessHeap(), 0, mci_vd_escapeW);
//         }
//         break;
//
//     default:
//         FIXME("Message %s needs unmapping\n", MCI_MessageToString(msg));
//         break;
//     }
// }
//
// /**************************************************************************
//  * 				MCI_GetDevTypeFromFileName	[internal]
//  */
// static	DWORD	MCI_GetDevTypeFromFileName(LPCWSTR fileName, LPWSTR buf, UINT len)
// {
//     LPCWSTR	tmp;
//     HKEY	hKey;
//     if ((tmp = wcsrchr(fileName, '.'))) {
// 	if (RegOpenKeyExW( HKEY_LOCAL_MACHINE,
// 			   L"SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\MCI Extensions",
// 			   0, KEY_QUERY_VALUE, &hKey ) == ERROR_SUCCESS) {
// 	    DWORD dwLen = len;
// 	    LONG lRet = RegQueryValueExW( hKey, tmp + 1, 0, 0, (void*)buf, &dwLen );
// 	    RegCloseKey( hKey );
// 	    if (lRet == ERROR_SUCCESS) return 0;
//         }
// 	TRACE("No ...\\MCI Extensions entry for %s found.\n", debugstr_w(tmp));
//     }
//     return MCIERR_EXTENSION_NOT_FOUND;
// }
//
// /**************************************************************************
//  * 				MCI_GetDevTypeFromResource	[internal]
//  */
// static	UINT	MCI_GetDevTypeFromResource(LPCWSTR lpstrName)
// {
//     WCHAR	buf[32];
//     UINT	uDevType;
//     for (uDevType = MCI_DEVTYPE_FIRST; uDevType <= MCI_DEVTYPE_LAST; uDevType++) {
// 	if (LoadStringW(hWinMM32Instance, uDevType, buf, ARRAY_SIZE(buf))) {
// 	    /* FIXME: ignore digits suffix */
// 	    if (!wcsicmp(buf, lpstrName))
// 		return uDevType;
// 	}
//     }
//     return 0;
// }
//
// #define	MAX_MCICMDTABLE			20
// #define MCI_COMMAND_TABLE_NOT_LOADED	0xFFFE
//
// typedef struct tagWINE_MCICMDTABLE {
//     UINT		uDevType;
//     HGLOBAL             hMem;
//     const BYTE*		lpTable;
//     UINT		nVerbs;		/* number of verbs in command table */
//     LPCWSTR*		aVerbs;		/* array of verbs to speed up the verb look up process */
// } WINE_MCICMDTABLE, *LPWINE_MCICMDTABLE;
//
// static WINE_MCICMDTABLE S_MciCmdTable[MAX_MCICMDTABLE];
//
// /**************************************************************************
//  * 				MCI_IsCommandTableValid		[internal]
//  */
// static	BOOL		MCI_IsCommandTableValid(UINT uTbl)
// {
//     const BYTE* lmem;
//     LPCWSTR     str;
//     DWORD	flg;
//     WORD	eid;
//     int		idx = 0;
//     BOOL	inCst = FALSE;
//
//     TRACE("Dumping cmdTbl=%d [lpTable=%p devType=%d]\n",
// 	  uTbl, S_MciCmdTable[uTbl].lpTable, S_MciCmdTable[uTbl].uDevType);
//
//     if (uTbl >= MAX_MCICMDTABLE || !S_MciCmdTable[uTbl].lpTable)
// 	return FALSE;
//
//     lmem = S_MciCmdTable[uTbl].lpTable;
//     do {
//         str = (LPCWSTR)lmem;
//         lmem += (lstrlenW(str) + 1) * sizeof(WCHAR);
//         flg = *(const DWORD*)lmem;
//         eid = *(const WORD*)(lmem + sizeof(DWORD));
//         lmem += sizeof(DWORD) + sizeof(WORD);
//         idx ++;
//         /* TRACE("cmd=%s %08lx %04x\n", debugstr_w(str), flg, eid); */
//         switch (eid) {
//         case MCI_COMMAND_HEAD:          if (!*str || !flg) return FALSE; idx = 0;		break;	/* check unicity of str in table */
//         case MCI_STRING:                if (inCst) return FALSE;				break;
//         case MCI_HWND:                  /* Occurs inside MCI_CONSTANT as in "window handle default" */
//         case MCI_HPAL:
//         case MCI_HDC:
//         case MCI_INTEGER:               if (!*str) return FALSE;				break;
//         case MCI_END_COMMAND:           if (*str || flg || idx == 0) return FALSE; idx = 0;	break;
//         case MCI_RETURN:		if (*str || idx != 1) return FALSE;			break;
//         case MCI_FLAG:		        if (!*str) return FALSE;				break;
//         case MCI_END_COMMAND_LIST:	if (*str || flg) return FALSE;	idx = 0;		break;
//         case MCI_RECT:		        if (!*str || inCst) return FALSE;			break;
//         case MCI_CONSTANT:              if (inCst) return FALSE; inCst = TRUE;			break;
//         case MCI_END_CONSTANT:	        if (*str || flg || !inCst) return FALSE; inCst = FALSE; break;
//         default:			return FALSE;
//         }
//     } while (eid != MCI_END_COMMAND_LIST);
//     return TRUE;
// }
//
// /**************************************************************************
//  * 				MCI_DumpCommandTable		[internal]
//  */
// static	BOOL		MCI_DumpCommandTable(UINT uTbl)
// {
//     const BYTE*	lmem;
//     LPCWSTR	str;
//     WORD	eid;
//
//     if (!MCI_IsCommandTableValid(uTbl)) {
// 	ERR("Ooops: %d is not valid\n", uTbl);
// 	return FALSE;
//     }
//
//     lmem = S_MciCmdTable[uTbl].lpTable;
//     do {
// 	do {
// 	    /* DWORD flg; */
// 	    str = (LPCWSTR)lmem;
// 	    lmem += (lstrlenW(str) + 1) * sizeof(WCHAR);
// 	    /* flg = *(const DWORD*)lmem; */
// 	    eid = *(const WORD*)(lmem + sizeof(DWORD));
//             /* TRACE("cmd=%s %08lx %04x\n", debugstr_w(str), flg, eid); */
// 	    lmem += sizeof(DWORD) + sizeof(WORD);
// 	} while (eid != MCI_END_COMMAND && eid != MCI_END_COMMAND_LIST);
//         /* EPP TRACE(" => end of command%s\n", (eid == MCI_END_COMMAND_LIST) ? " list" : ""); */
//     } while (eid != MCI_END_COMMAND_LIST);
//     return TRUE;
// }
//
//
// /**************************************************************************
//  * 				MCI_GetCommandTable		[internal]
//  */
// static	UINT		MCI_GetCommandTable(UINT uDevType)
// {
//     UINT	uTbl;
//     WCHAR	buf[32];
//     LPCWSTR	str = NULL;
//
//     /* first look up existing for existing devType */
//     for (uTbl = 0; uTbl < MAX_MCICMDTABLE; uTbl++) {
// 	if (S_MciCmdTable[uTbl].lpTable && S_MciCmdTable[uTbl].uDevType == uDevType)
// 	    return uTbl;
//     }
//
//     /* well try to load id */
//     if (uDevType >= MCI_DEVTYPE_FIRST && uDevType <= MCI_DEVTYPE_LAST) {
// 	if (LoadStringW(hWinMM32Instance, uDevType, buf, ARRAY_SIZE(buf))) {
// 	    str = buf;
// 	}
//     } else if (uDevType == 0) {
// 	str = L"CORE";
//     }
//     uTbl = MCI_NO_COMMAND_TABLE;
//     if (str) {
// 	HRSRC 	hRsrc = FindResourceW(hWinMM32Instance, str, (LPCWSTR)RT_RCDATA);
// 	HANDLE	hMem = 0;
//
// 	if (hRsrc) hMem = LoadResource(hWinMM32Instance, hRsrc);
// 	if (hMem) {
// 	    uTbl = MCI_SetCommandTable(hMem, uDevType);
// 	} else {
// 	    WARN("No command table found in resource %p[%s]\n",
// 		 hWinMM32Instance, debugstr_w(str));
// 	}
//     }
//     TRACE("=> %d\n", uTbl);
//     return uTbl;
// }
//
// /**************************************************************************
//  * 				MCI_SetCommandTable		[internal]
//  */
// static UINT MCI_SetCommandTable(HGLOBAL hMem, UINT uDevType)
// {
//     int		        uTbl;
//     static	BOOL	bInitDone = FALSE;
//
//     /* <HACK>
//      * The CORE command table must be loaded first, so that MCI_GetCommandTable()
//      * can be called with 0 as a uDevType to retrieve it.
//      * </HACK>
//      */
//     if (!bInitDone) {
// 	bInitDone = TRUE;
// 	MCI_GetCommandTable(0);
//     }
//     TRACE("(%p, %u)\n", hMem, uDevType);
//     for (uTbl = 0; uTbl < MAX_MCICMDTABLE; uTbl++) {
// 	if (!S_MciCmdTable[uTbl].lpTable) {
// 	    const BYTE* lmem;
// 	    LPCWSTR 	str;
// 	    WORD	eid;
// 	    WORD	count;
//
// 	    S_MciCmdTable[uTbl].uDevType = uDevType;
// 	    S_MciCmdTable[uTbl].lpTable = LockResource(hMem);
// 	    S_MciCmdTable[uTbl].hMem = hMem;
//
// 	    if (TRACE_ON!(__wine_dbch_mci)) {
// 		MCI_DumpCommandTable(uTbl);
// 	    }
//
// 	    /* create the verbs table */
// 	    /* get # of entries */
// 	    lmem = S_MciCmdTable[uTbl].lpTable;
// 	    count = 0;
// 	    do {
// 		str = (LPCWSTR)lmem;
// 		lmem += (lstrlenW(str) + 1) * sizeof(WCHAR);
// 		eid = *(const WORD*)(lmem + sizeof(DWORD));
// 		lmem += sizeof(DWORD) + sizeof(WORD);
// 		if (eid == MCI_COMMAND_HEAD)
// 		    count++;
// 	    } while (eid != MCI_END_COMMAND_LIST);
//
// 	    S_MciCmdTable[uTbl].aVerbs = HeapAlloc(GetProcessHeap(), 0, count * sizeof(LPCWSTR));
// 	    S_MciCmdTable[uTbl].nVerbs = count;
//
// 	    lmem = S_MciCmdTable[uTbl].lpTable;
// 	    count = 0;
// 	    do {
// 		str = (LPCWSTR)lmem;
// 		lmem += (lstrlenW(str) + 1) * sizeof(WCHAR);
// 		eid = *(const WORD*)(lmem + sizeof(DWORD));
// 		lmem += sizeof(DWORD) + sizeof(WORD);
// 		if (eid == MCI_COMMAND_HEAD)
// 		    S_MciCmdTable[uTbl].aVerbs[count++] = str;
// 	    } while (eid != MCI_END_COMMAND_LIST);
// 	    /* assert(count == S_MciCmdTable[uTbl].nVerbs); */
// 	    return uTbl;
// 	}
//     }
//
//     return MCI_NO_COMMAND_TABLE;
// }
//
// /**************************************************************************
//  * 				MCI_UnLoadMciDriver		[internal]
//  */
// static	BOOL	MCI_UnLoadMciDriver(LPWINE_MCIDRIVER wmd)
// {
//     LPWINE_MCIDRIVER*		tmp;
//
//     if (!wmd)
// 	return TRUE;
//
//     CloseDriver(wmd->hDriver, 0, 0);
//
//     if (wmd->dwPrivate != 0)
// 	WARN("Unloading mci driver with non nul dwPrivate field\n");
//
//     EnterCriticalSection(&WINMM_cs);
//     for (tmp = &MciDrivers; *tmp; tmp = &(*tmp)->lpNext) {
// 	if (*tmp == wmd) {
// 	    *tmp = wmd->lpNext;
// 	    break;
// 	}
//     }
//     LeaveCriticalSection(&WINMM_cs);
//
//     HeapFree(GetProcessHeap(), 0, wmd->lpstrDeviceType);
//     HeapFree(GetProcessHeap(), 0, wmd->lpstrAlias);
//
//     HeapFree(GetProcessHeap(), 0, wmd);
//     return TRUE;
// }
//
// /**************************************************************************
//  * 				MCI_OpenMciDriver		[internal]
//  */
// static	BOOL	MCI_OpenMciDriver(LPWINE_MCIDRIVER wmd, LPCWSTR drvTyp, DWORD_PTR lp)
// {
//     WCHAR	libName[128];
//
//     if (!DRIVER_GetLibName(drvTyp, L"MCI", libName, sizeof(libName)))
// 	return FALSE;
//
//     /* First load driver */
//     wmd->hDriver = (HDRVR)DRIVER_TryOpenDriver32(libName, lp);
//     return wmd->hDriver != NULL;
// }
//
// /**************************************************************************
//  * 				MCI_LoadMciDriver		[internal]
//  */
// static	DWORD	MCI_LoadMciDriver(LPCWSTR _strDevTyp, LPWINE_MCIDRIVER* lpwmd)
// {
//     LPWSTR			strDevTyp = str_dup_upper(_strDevTyp);
//     LPWINE_MCIDRIVER		wmd = HeapAlloc(GetProcessHeap(), HEAP_ZERO_MEMORY, sizeof(*wmd));
//     MCI_OPEN_DRIVER_PARMSW	modp;
//     DWORD			dwRet = 0;
//
//     if (!wmd || !strDevTyp) {
// 	dwRet = MCIERR_OUT_OF_MEMORY;
// 	goto errCleanUp;
//     }
//
//     wmd->lpfnYieldProc = MCI_DefYieldProc;
//     wmd->dwYieldData = VK_CANCEL;
//     wmd->CreatorThread = GetCurrentThreadId();
//
//     EnterCriticalSection(&WINMM_cs);
//     /* wmd must be inserted in list before sending opening the driver, because it
//      * may want to lookup at wDevID
//      */
//     wmd->lpNext = MciDrivers;
//     MciDrivers = wmd;
//
//     for (modp.wDeviceID = MCI_MAGIC;
// 	 MCI_GetDriver(modp.wDeviceID) != 0;
// 	 modp.wDeviceID++);
//
//     wmd->wDeviceID = modp.wDeviceID;
//
//     LeaveCriticalSection(&WINMM_cs);
//
//     TRACE("wDevID=%04X\n", modp.wDeviceID);
//
//     modp.lpstrParams = NULL;
//
//     if (!MCI_OpenMciDriver(wmd, strDevTyp, (DWORD_PTR)&modp)) {
// 	/* silence warning if all is used... some bogus program use commands like
// 	 * 'open all'...
// 	 */
// 	if (wcsicmp(strDevTyp, L"ALL") == 0) {
// 	    dwRet = MCIERR_CANNOT_USE_ALL;
// 	} else {
// 	    FIXME("Couldn't load driver for type %s.\n",
// 		  debugstr_w(strDevTyp));
// 	    dwRet = MCIERR_DEVICE_NOT_INSTALLED;
// 	}
// 	goto errCleanUp;
//     }
//
//     /* FIXME: should also check that module's description is of the form
//      * MODULENAME:[MCI] comment
//      */
//
//     /* some drivers will return 0x0000FFFF, some others 0xFFFFFFFF */
//     wmd->uSpecificCmdTable = LOWORD(modp.wCustomCommandTable);
//     wmd->uTypeCmdTable = MCI_COMMAND_TABLE_NOT_LOADED;
//
//     TRACE("Loaded driver %p (%s), type is %d, cmdTable=%08x\n",
// 	  wmd->hDriver, debugstr_w(strDevTyp), modp.wType, modp.wCustomCommandTable);
//
//     wmd->lpstrDeviceType = strDevTyp;
//     wmd->wType = modp.wType;
//
//     TRACE("mcidev=%d, uDevTyp=%04X wDeviceID=%04X !\n",
// 	  modp.wDeviceID, modp.wType, modp.wDeviceID);
//     *lpwmd = wmd;
//     return 0;
// errCleanUp:
//     MCI_UnLoadMciDriver(wmd);
//     HeapFree(GetProcessHeap(), 0, strDevTyp);
//     *lpwmd = 0;
//     return dwRet;
// }
//
// /**************************************************************************
//  * 			MCI_SendCommandFrom32			[internal]
//  */
// static DWORD MCI_SendCommandFrom32(MCIDEVICEID wDevID, UINT16 wMsg, DWORD_PTR dwParam1, DWORD_PTR dwParam2)
// {
//     DWORD		dwRet = MCIERR_INVALID_DEVICE_ID;
//     LPWINE_MCIDRIVER	wmd = MCI_GetDriver(wDevID);
//
//     if (wmd) {
//         if(wmd->CreatorThread != GetCurrentThreadId())
//             return MCIERR_INVALID_DEVICE_NAME;
//
//         dwRet = SendDriverMessage(wmd->hDriver, wMsg, dwParam1, dwParam2);
//     }
//     return dwRet;
// }
//
// /**************************************************************************
//  * 			MCI_FinishOpen				[internal]
//  *
//  * Three modes of operation:
//  * 1 open foo.ext ...        -> OPEN_ELEMENT with lpstrElementName=foo.ext
//  *   open sequencer!foo.ext     same         with lpstrElementName=foo.ext
//  * 2 open new type waveaudio -> OPEN_ELEMENT with empty ("") lpstrElementName
//  * 3 open sequencer          -> OPEN_ELEMENT unset, and
//  *   capability sequencer       (auto-open)  likewise
//  */
// static	DWORD	MCI_FinishOpen(LPWINE_MCIDRIVER wmd, LPMCI_OPEN_PARMSW lpParms,
// 			       DWORD dwParam)
// {
//     LPCWSTR alias = NULL;
//     /* Open always defines an alias for further reference */
//     if (dwParam & MCI_OPEN_ALIAS) {         /* open ... alias */
//         alias = lpParms->lpstrAlias;
//         if (MCI_GetDriverFromString(alias))
//             return MCIERR_DUPLICATE_ALIAS;
//     } else {
//         if ((dwParam & MCI_OPEN_ELEMENT)    /* open file.wav */
//             && !(dwParam & MCI_OPEN_ELEMENT_ID))
//             alias = lpParms->lpstrElementName;
//         else if (dwParam & MCI_OPEN_TYPE )  /* open cdaudio */
//             alias = wmd->lpstrDeviceType;
//         if (alias && MCI_GetDriverFromString(alias))
//             return MCIERR_DEVICE_OPEN;
//     }
//     if (alias) {
//         wmd->lpstrAlias = HeapAlloc(GetProcessHeap(), 0, (lstrlenW(alias)+1) * sizeof(WCHAR));
//         if (!wmd->lpstrAlias) return MCIERR_OUT_OF_MEMORY;
//         lstrcpyW( wmd->lpstrAlias, alias);
//         /* In most cases, natives adds MCI_OPEN_ALIAS to the flags passed to the driver.
//          * Don't.  The drivers don't care about the winmm alias. */
//     }
//     lpParms->wDeviceID = wmd->wDeviceID;
//
//     return MCI_SendCommandFrom32(wmd->wDeviceID, MCI_OPEN_DRIVER, dwParam,
// 				 (DWORD_PTR)lpParms);
// }
//
// /**************************************************************************
//  * 				MCI_FindCommand		[internal]
//  */
// static	LPCWSTR		MCI_FindCommand(UINT uTbl, LPCWSTR verb)
// {
//     UINT	idx;
//
//     if (uTbl >= MAX_MCICMDTABLE || !S_MciCmdTable[uTbl].lpTable)
// 	return NULL;
//
//     /* another improvement would be to have the aVerbs array sorted,
//      * so that we could use a dichotomic search on it, rather than this dumb
//      * array look up
//      */
//     for (idx = 0; idx < S_MciCmdTable[uTbl].nVerbs; idx++) {
// 	if (wcsicmp(S_MciCmdTable[uTbl].aVerbs[idx], verb) == 0)
// 	    return S_MciCmdTable[uTbl].aVerbs[idx];
//     }
//
//     return NULL;
// }
//
// /**************************************************************************
//  * 				MCI_GetReturnType		[internal]
//  */
// static	DWORD		MCI_GetReturnType(LPCWSTR lpCmd)
// {
//     lpCmd = (LPCWSTR)((const BYTE*)(lpCmd + lstrlenW(lpCmd) + 1) + sizeof(DWORD) + sizeof(WORD));
//     if (*lpCmd == '\0' && *(const WORD*)((const BYTE*)(lpCmd + 1) + sizeof(DWORD)) == MCI_RETURN) {
// 	return *(const DWORD*)(lpCmd + 1);
//     }
//     return 0L;
// }
//
// /**************************************************************************
//  * 				MCI_GetMessage			[internal]
//  */
// static	WORD		MCI_GetMessage(LPCWSTR lpCmd)
// {
//     return (WORD)*(const DWORD*)(lpCmd + lstrlenW(lpCmd) + 1);
// }
//
// /**************************************************************************
//  * 				MCI_GetDWord			[internal]
//  *
//  * Accept 0 -1 255 255:0 255:255:255:255 :::1 1::: 2::3 ::4: 12345678
//  * Refuse -1:0 0:-1 :: 256:0 1:256 0::::1
//  */
// static	BOOL		MCI_GetDWord(DWORD* data, LPWSTR* ptr)
// {
//     LPWSTR	ret = *ptr;
//     DWORD	total = 0, shift = 0;
//     BOOL	sign = FALSE, digits = FALSE;
//
//     while (*ret == ' ' || *ret == '\t') ret++;
//     if (*ret == '-') {
// 	ret++;
// 	sign = TRUE;
//     }
//     for(;;) {
// 	DWORD	val = 0;
// 	while ('0' <= *ret && *ret <= '9') {
// 	    val = *ret++ - '0' + 10 * val;
// 	    digits = TRUE;
// 	}
// 	switch (*ret) {
// 	case '\0':	break;
// 	case '\t':
// 	case ' ':	ret++; break;
// 	default:	return FALSE;
// 	case ':':
// 	    if ((val >= 256) || (shift >= 24))	return FALSE;
// 	    total |= val << shift;
// 	    shift += 8;
// 	    ret++;
// 	    continue;
// 	}
//
// 	if (!digits)				return FALSE;
// 	if (shift && (val >= 256 || sign))	return FALSE;
// 	total |= val << shift;
// 	*data = sign ? -total : total;
// 	*ptr = ret;
// 	return TRUE;
//     }
// }
//
// /**************************************************************************
//  * 				MCI_GetString		[internal]
//  */
// static	DWORD	MCI_GetString(LPWSTR* str, LPWSTR* args)
// {
//     LPWSTR      ptr = *args;
//
//     /* see if we have a quoted string */
//     if (*ptr == '"') {
// 	ptr = wcschr(*str = ptr + 1, '"');
// 	if (!ptr) return MCIERR_NO_CLOSING_QUOTE;
// 	/* FIXME: shall we escape \" from string ?? */
// 	if (ptr[-1] == '\\') TRACE("Ooops: un-escaped \"\n");
// 	*ptr++ = '\0'; /* remove trailing " */
// 	if (*ptr != ' ' && *ptr != '\0') return MCIERR_EXTRA_CHARACTERS;
//     } else {
// 	ptr = wcschr(ptr, ' ');
//
// 	if (ptr) {
// 	    *ptr++ = '\0';
// 	} else {
// 	    ptr = *args + lstrlenW(*args);
// 	}
// 	*str = *args;
//     }
//
//     *args = ptr;
//     return 0;
// }
//
// #define	MCI_DATA_SIZE	16
//
// /**************************************************************************
//  * 				MCI_ParseOptArgs		[internal]
//  */
// static	DWORD	MCI_ParseOptArgs(DWORD* data, int _offset, LPCWSTR lpCmd,
// 				 LPWSTR args, LPDWORD dwFlags)
// {
//     int		len, offset;
//     const char* lmem;
//     LPCWSTR     str;
//     DWORD	dwRet, flg, cflg = 0;
//     WORD	eid;
//     BOOL	inCst, found;
//
//     /* loop on arguments */
//     while (*args) {
// 	lmem = (const char*)lpCmd;
// 	found = inCst = FALSE;
// 	offset = _offset;
//
// 	/* skip any leading white space(s) */
// 	while (*args == ' ') args++;
// 	TRACE("args=%s\n", debugstr_w(args));
//
// 	do { /* loop on options for command table for the requested verb */
// 	    str = (LPCWSTR)lmem;
// 	    lmem += ((len = lstrlenW(str)) + 1) * sizeof(WCHAR);
// 	    flg = *(const DWORD*)lmem;
// 	    eid = *(const WORD*)(lmem + sizeof(DWORD));
// 	    lmem += sizeof(DWORD) + sizeof(WORD);
//             /* TRACE("\tcmd=%s inCst=%c eid=%04x\n", debugstr_w(str), inCst ? 'Y' : 'N', eid); */
//
// 	    switch (eid) {
// 	    case MCI_CONSTANT:
// 		inCst = TRUE;	cflg = flg;	break;
// 	    case MCI_END_CONSTANT:
// 		/* there may be additional integral values after flag in constant */
// 		if (inCst && MCI_GetDWord(&(data[offset]), &args)) {
// 		    *dwFlags |= cflg;
// 		}
// 		inCst = FALSE;	cflg = 0;
// 		break;
// 	    case MCI_RETURN:
// 		if (offset != _offset) {
// 		    FIXME("MCI_RETURN not in first position\n");
// 		    return MCIERR_PARSER_INTERNAL;
// 		}
// 	    }
//
// 	    if (wcsnicmp(args, str, len) == 0 &&
//                 ((eid == MCI_STRING && len == 0) || args[len] == 0 || args[len] == ' ')) {
// 		/* store good values into data[] */
// 		args += len;
// 		while (*args == ' ') args++;
// 		found = TRUE;
//
// 		switch (eid) {
// 		case MCI_COMMAND_HEAD:
// 		case MCI_RETURN:
// 		case MCI_END_COMMAND:
// 		case MCI_END_COMMAND_LIST:
// 		case MCI_CONSTANT: 	/* done above */
// 		case MCI_END_CONSTANT:  /* done above */
// 		    break;
// 		case MCI_FLAG:
// 		    *dwFlags |= flg;
// 		    TRACE("flag=%08lx\n", flg);
// 		    break;
// 		case MCI_HWND:
// 		case MCI_HPAL:
// 		case MCI_HDC:
// 		case MCI_INTEGER:
// 		    if (inCst) {
// 			data[offset] |= flg;
// 			*dwFlags |= cflg;
// 			inCst = FALSE;
// 			TRACE("flag=%08lx constant=%08lx\n", cflg, flg);
// 		    } else {
// 			*dwFlags |= flg;
// 			if (!MCI_GetDWord(&(data[offset]), &args)) {
// 			    return MCIERR_BAD_INTEGER;
// 			}
// 			TRACE("flag=%08lx int=%ld\n", flg, data[offset]);
// 		    }
// 		    break;
// 		case MCI_RECT:
// 		    /* store rect in data (offset..offset+3) */
// 		    *dwFlags |= flg;
// 		    if (!MCI_GetDWord(&(data[offset+0]), &args) ||
// 			!MCI_GetDWord(&(data[offset+1]), &args) ||
// 			!MCI_GetDWord(&(data[offset+2]), &args) ||
// 			!MCI_GetDWord(&(data[offset+3]), &args)) {
// 			return MCIERR_BAD_INTEGER;
// 		    }
// 		    TRACE("flag=%08lx for rectangle\n", flg);
// 		    break;
// 		case MCI_STRING:
// 		    *dwFlags |= flg;
// 		    if ((dwRet = MCI_GetString((LPWSTR*)&data[offset], &args)))
// 			return dwRet;
// 		    TRACE("flag=%08lx string=%s\n", flg, debugstr_w(*(LPWSTR*)&data[offset]));
// 		    break;
// 		default:	ERR("oops\n");
// 		}
// 		/* exit inside while loop, except if just entered in constant area definition */
// 		if (!inCst || eid != MCI_CONSTANT) eid = MCI_END_COMMAND;
// 	    } else {
// 		/* have offset incremented if needed */
// 		switch (eid) {
// 		case MCI_COMMAND_HEAD:
// 		case MCI_RETURN:
// 		case MCI_END_COMMAND:
// 		case MCI_END_COMMAND_LIST:
// 		case MCI_CONSTANT:
// 		case MCI_FLAG:			break;
// 		case MCI_HWND:
// 		case MCI_HPAL:
// 		case MCI_HDC:			if (!inCst) offset += sizeof(HANDLE)/sizeof(DWORD); break;
// 		case MCI_INTEGER:		if (!inCst) offset++;	break;
// 		case MCI_END_CONSTANT:		offset++; break;
// 		case MCI_STRING:		offset += sizeof(LPWSTR)/sizeof(DWORD); break;
// 		case MCI_RECT:			offset += 4; break;
// 		default:			ERR("oops\n");
// 		}
// 	    }
// 	} while (eid != MCI_END_COMMAND);
// 	if (!found) {
// 	    WARN("Optarg %s not found\n", debugstr_w(args));
// 	    return MCIERR_UNRECOGNIZED_COMMAND;
// 	}
// 	if (offset == MCI_DATA_SIZE) {
// 	    FIXME("Internal data[] buffer overflow\n");
// 	    return MCIERR_PARSER_INTERNAL;
// 	}
//     }
//     return 0;
// }
//
// /**************************************************************************
//  * 				MCI_HandleReturnValues	[internal]
//  */
// static	DWORD	MCI_HandleReturnValues(DWORD dwRet, LPWINE_MCIDRIVER wmd, DWORD retType,
//                                        MCI_GENERIC_PARMS *params, LPWSTR lpstrRet, UINT uRetLen)
// {
//     if (lpstrRet) {
// 	switch (retType) {
// 	case 0: /* nothing to return */
// 	    break;
// 	case MCI_INTEGER:
//         {
//             DWORD data = *(DWORD *)(params + 1);
// 	    switch (dwRet & 0xFFFF0000ul) {
// 	    case 0:
// 	    case MCI_INTEGER_RETURNED:
// 		swprintf(lpstrRet, uRetLen, L"%d", data);
// 		break;
// 	    case MCI_RESOURCE_RETURNED:
// 		/* return string which ID is HIWORD(data),
// 		 * string is loaded from mmsystem.dll */
// 		LoadStringW(hWinMM32Instance, HIWORD(data), lpstrRet, uRetLen);
// 		break;
// 	    case MCI_RESOURCE_RETURNED|MCI_RESOURCE_DRIVER:
// 		/* return string which ID is HIWORD(data),
// 		 * string is loaded from driver */
// 		/* FIXME: this is wrong for a 16 bit handle */
// 		LoadStringW(GetDriverModuleHandle(wmd->hDriver),
// 			    HIWORD(data), lpstrRet, uRetLen);
// 		break;
// 	    case MCI_COLONIZED3_RETURN:
// 		swprintf(lpstrRet, uRetLen, L"%02d:%02d:%02d",
// 			  LOBYTE(LOWORD(data)), HIBYTE(LOWORD(data)),
// 			  LOBYTE(HIWORD(data)));
// 		break;
// 	    case MCI_COLONIZED4_RETURN:
// 		swprintf(lpstrRet, uRetLen, L"%02d:%02d:%02d:%02d",
// 			  LOBYTE(LOWORD(data)), HIBYTE(LOWORD(data)),
// 			  LOBYTE(HIWORD(data)), HIBYTE(HIWORD(data)));
// 		break;
// 	    default:	ERR("Ooops (%04X)\n", HIWORD(dwRet));
// 	    }
// 	    break;
//         }
// 	case 13: /* MCI_INTEGER64 */
//         {
// 	    DWORD_PTR data = *(DWORD_PTR *)(params + 1);
// 	    switch (dwRet & 0xFFFF0000ul) {
// 	    case 0:
// 	    case MCI_INTEGER_RETURNED:
// 		swprintf(lpstrRet, uRetLen, L"%Id", data);
// 		break;
// 	    case MCI_RESOURCE_RETURNED:
// 		/* return string which ID is HIWORD(data),
// 		 * string is loaded from mmsystem.dll */
// 		LoadStringW(hWinMM32Instance, HIWORD(data), lpstrRet, uRetLen);
// 		break;
// 	    case MCI_RESOURCE_RETURNED|MCI_RESOURCE_DRIVER:
// 		/* return string which ID is HIWORD(data),
// 		 * string is loaded from driver */
// 		/* FIXME: this is wrong for a 16 bit handle */
// 		LoadStringW(GetDriverModuleHandle(wmd->hDriver),
// 			    HIWORD(data), lpstrRet, uRetLen);
// 		break;
// 	    case MCI_COLONIZED3_RETURN:
// 		swprintf(lpstrRet, uRetLen, L"%02d:%02d:%02d",
// 			  LOBYTE(LOWORD(data)), HIBYTE(LOWORD(data)),
// 			  LOBYTE(HIWORD(data)));
// 		break;
// 	    case MCI_COLONIZED4_RETURN:
// 		swprintf(lpstrRet, uRetLen, L"%02d:%02d:%02d:%02d",
// 			  LOBYTE(LOWORD(data)), HIBYTE(LOWORD(data)),
// 			  LOBYTE(HIWORD(data)), HIBYTE(HIWORD(data)));
// 		break;
// 	    default:	ERR("Ooops (%04X)\n", HIWORD(dwRet));
// 	    }
// 	    break;
//         }
// 	case MCI_STRING:
// 	    switch (dwRet & 0xFFFF0000ul) {
// 	    case 0:
// 		/* nothing to do data[0] == lpstrRet */
// 		break;
// 	    case MCI_INTEGER_RETURNED:
//             {
//                 DWORD *data = (DWORD *)(params + 1);
// 		*data = *(LPDWORD)lpstrRet;
// 		swprintf(lpstrRet, uRetLen, L"%d", *data);
// 		break;
//             }
// 	    default:
// 		WARN("Oooch. MCI_STRING and HIWORD(dwRet)=%04x\n", HIWORD(dwRet));
// 		break;
// 	    }
// 	    break;
// 	case MCI_RECT:
//         {
//             DWORD *data = (DWORD *)(params + 1);
// 	    if (dwRet & 0xFFFF0000ul)
// 		WARN("Oooch. MCI_STRING and HIWORD(dwRet)=%04x\n", HIWORD(dwRet));
// 	    swprintf(lpstrRet, uRetLen, L"%d %d %d %d", data[0], data[1], data[2], data[3]);
// 	    break;
//         }
// 	default:		FIXME("Unknown MCI return type %ld\n", retType);
// 	}
//     }
//     return LOWORD(dwRet);
// }
//
// /**************************************************************************
//  * 				mciSendStringW		[WINMM.@]
//  */
// DWORD WINAPI mciSendStringW(LPCWSTR lpstrCommand, LPWSTR lpstrRet,
// 			    UINT uRetLen, HWND hwndCallback)
// {
//     LPWSTR		verb, dev, args, devType = NULL;
//     LPWINE_MCIDRIVER	wmd = 0;
//     MCIDEVICEID		uDevID, auto_open = 0;
//     DWORD		dwFlags = 0, dwRet = 0;
//     int			offset = 0;
//     DWORD		retType;
//     LPCWSTR		lpCmd = 0;
//     WORD		wMsg = 0;
//     union
//     {
//         MCI_GENERIC_PARMS  generic;
//         MCI_OPEN_PARMSW    open;
//         MCI_SOUND_PARMSW   sound;
//         MCI_SYSINFO_PARMSW sysinfo;
//         DWORD              dw[MCI_DATA_SIZE];
//     } data;
//
//     TRACE("(%s, %p, %d, %p)\n",
//           debugstr_w(lpstrCommand), lpstrRet, uRetLen, hwndCallback);
//     if (lpstrRet && uRetLen) *lpstrRet = '\0';
//
//     if (!lpstrCommand[0])
//         return MCIERR_MISSING_COMMAND_STRING;
//
//     /* format is <command> <device> <optargs> */
//     if (!(verb = HeapAlloc(GetProcessHeap(), 0, (lstrlenW(lpstrCommand)+1) * sizeof(WCHAR))))
// 	return MCIERR_OUT_OF_MEMORY;
//     lstrcpyW( verb, lpstrCommand );
//     CharLowerW(verb);
//
//     memset(&data, 0, sizeof(data));
//
//     if (!(args = wcschr(verb, ' '))) {
// 	dwRet = MCIERR_MISSING_DEVICE_NAME;
// 	goto errCleanUp;
//     }
//     *args++ = '\0';
//     if ((dwRet = MCI_GetString(&dev, &args))) {
// 	goto errCleanUp;
//     }
//     uDevID = wcsicmp(dev, L"ALL") ? 0 : MCI_ALL_DEVICE_ID;
//
//     /* Determine devType from open */
//     if (!wcscmp(verb, L"open")) {
// 	LPWSTR	tmp;
//         WCHAR	buf[128];
//
// 	/* case dev == 'new' has to be handled */
// 	if (!wcscmp(dev, L"new")) {
// 	    dev = 0;
// 	    if ((devType = wcsstr(args, L"type ")) != NULL) {
// 		devType += 5;
// 		tmp = wcschr(devType, ' ');
// 		if (tmp) *tmp = '\0';
// 		devType = str_dup_upper(devType);
// 		if (tmp) *tmp = ' ';
// 		/* dwFlags and data[2] will be correctly set in ParseOpt loop */
// 	    } else {
// 		WARN("open new requires device type\n");
// 		dwRet = MCIERR_MISSING_DEVICE_NAME;
// 		goto errCleanUp;
// 	    }
// 	    dwFlags |= MCI_OPEN_ELEMENT;
// 	    data.open.lpstrElementName = &L""[0];
// 	} else if ((devType = wcschr(dev, '!')) != NULL) {
// 	    *devType++ = '\0';
// 	    tmp = devType; devType = dev; dev = tmp;
//
// 	    dwFlags |= MCI_OPEN_TYPE;
// 	    data.open.lpstrDeviceType = devType;
// 	    devType = str_dup_upper(devType);
// 	    dwFlags |= MCI_OPEN_ELEMENT;
// 	    data.open.lpstrElementName = dev;
// 	} else if (DRIVER_GetLibName(dev, L"MCI", buf, sizeof(buf))) {
//             /* this is the name of a mci driver's type */
// 	    tmp = wcschr(dev, ' ');
// 	    if (tmp) *tmp = '\0';
// 	    data.open.lpstrDeviceType = dev;
// 	    devType = str_dup_upper(dev);
// 	    if (tmp) *tmp = ' ';
// 	    dwFlags |= MCI_OPEN_TYPE;
// 	} else {
// 	    if ((devType = wcsstr(args, L"type ")) != NULL) {
// 		devType += 5;
// 		tmp = wcschr(devType, ' ');
// 		if (tmp) *tmp = '\0';
// 		devType = str_dup_upper(devType);
// 		if (tmp) *tmp = ' ';
// 		/* dwFlags and lpstrDeviceType will be correctly set in ParseOpt loop */
// 	    } else {
// 		if ((dwRet = MCI_GetDevTypeFromFileName(dev, buf, sizeof(buf))))
// 		    goto errCleanUp;
//
// 		devType = str_dup_upper(buf);
// 	    }
// 	    dwFlags |= MCI_OPEN_ELEMENT;
// 	    data.open.lpstrElementName = dev;
// 	}
// 	if (MCI_ALL_DEVICE_ID == uDevID) {
// 	    dwRet = MCIERR_CANNOT_USE_ALL;
// 	    goto errCleanUp;
// 	}
// 	if (!wcsstr(args, L" alias ") && !dev) {
// 	    dwRet = MCIERR_NEW_REQUIRES_ALIAS;
// 	    goto errCleanUp;
// 	}
//
// 	dwRet = MCI_LoadMciDriver(devType, &wmd);
// 	if (dwRet == MCIERR_DEVICE_NOT_INSTALLED)
// 	    dwRet = MCIERR_INVALID_DEVICE_NAME;
// 	if (dwRet)
// 	    goto errCleanUp;
//     } else if ((MCI_ALL_DEVICE_ID != uDevID) && !(wmd = MCI_GetDriver(mciGetDeviceIDW(dev)))
// 	       && (lpCmd = MCI_FindCommand(MCI_GetCommandTable(0), verb))) {
// 	/* auto-open uses the core command table */
// 	switch (MCI_GetMessage(lpCmd)) {
// 	case MCI_SOUND:   /* command does not use a device name */
// 	case MCI_SYSINFO:
// 	    break;
// 	case MCI_CLOSE:   /* don't auto-open for close */
// 	case MCI_BREAK:   /* no auto-open for system commands */
// 	    dwRet = MCIERR_INVALID_DEVICE_NAME;
// 	    goto errCleanUp;
// 	    break;
// 	default:
// 	    {
// 		WCHAR   buf[138], retbuf[6];
// 		swprintf(buf, ARRAY_SIZE(buf), L"open %s wait", dev);
// 		/* open via mciSendString handles quoting, dev!file syntax and alias creation */
// 		if ((dwRet = mciSendStringW(buf, retbuf, ARRAY_SIZE(retbuf), 0)) != 0)
// 		    goto errCleanUp;
// 		auto_open = wcstoul(retbuf, NULL, 10);
// 		TRACE("auto-opened %u for %s\n", auto_open, debugstr_w(dev));
//
// 		/* FIXME: test for notify flag (how to preparse?) before opening */
// 		wmd = MCI_GetDriver(auto_open);
// 		if (!wmd) {
// 		    ERR("No auto-open device %u\n", auto_open);
// 		    dwRet = MCIERR_INVALID_DEVICE_ID;
// 		    goto errCleanUp;
// 		}
// 	    }
// 	}
//     }
//
//     /* get the verb in the different command tables */
//     if (wmd) {
// 	/* try the device specific command table */
// 	lpCmd = MCI_FindCommand(wmd->uSpecificCmdTable, verb);
// 	if (!lpCmd) {
// 	    /* try the type specific command table */
// 	    if (wmd->uTypeCmdTable == MCI_COMMAND_TABLE_NOT_LOADED)
// 		wmd->uTypeCmdTable = MCI_GetCommandTable(wmd->wType);
// 	    if (wmd->uTypeCmdTable != MCI_NO_COMMAND_TABLE)
// 		lpCmd = MCI_FindCommand(wmd->uTypeCmdTable, verb);
// 	}
//     }
//     /* try core command table */
//     if (!lpCmd) lpCmd = MCI_FindCommand(MCI_GetCommandTable(0), verb);
//
//     if (!lpCmd) {
// 	TRACE("Command %s not found!\n", debugstr_w(verb));
// 	dwRet = MCIERR_UNRECOGNIZED_COMMAND;
// 	goto errCleanUp;
//     }
//     wMsg = MCI_GetMessage(lpCmd);
//
//     /* set return information */
//     offset = sizeof(data.generic);
//     switch (retType = MCI_GetReturnType(lpCmd)) {
//     case 0:
//         break;
//     case MCI_INTEGER:
//         offset += sizeof(DWORD);
//         break;
//     case MCI_STRING:
//         data.sysinfo.lpstrReturn = lpstrRet;
//         data.sysinfo.dwRetSize = uRetLen;
//         offset = FIELD_OFFSET( MCI_SYSINFO_PARMSW, dwNumber );
//         break;
//     case MCI_RECT:
//         offset += 4 * sizeof(DWORD);
//         break;
//     case 13: /* MCI_INTEGER64 */
// 	offset += sizeof(DWORD_PTR);
//         break;
//     default:
// 	FIXME("Unknown MCI return type %ld\n", retType);
// 	dwRet = MCIERR_PARSER_INTERNAL;
// 	goto errCleanUp;
//     }
//
//     TRACE("verb=%s on dev=%s; offset=%d\n",
//           debugstr_w(verb), debugstr_w(dev), offset);
//
//     if ((dwRet = MCI_ParseOptArgs(data.dw, offset / sizeof(DWORD), lpCmd, args, &dwFlags)))
// 	goto errCleanUp;
//
//     /* set up call back */
//     if (auto_open) {
// 	if (dwFlags & MCI_NOTIFY) {
// 	    dwRet = MCIERR_NOTIFY_ON_AUTO_OPEN;
// 	    goto errCleanUp;
// 	}
// 	/* FIXME: the command should get its own notification window set up and
// 	 * ask for device closing while processing the notification mechanism.
// 	 * hwndCallback = ...
// 	 * dwFlags |= MCI_NOTIFY;
// 	 * In the meantime special-case all commands but PLAY and RECORD below. */
//     }
//     if (dwFlags & MCI_NOTIFY) {
// 	data.generic.dwCallback = (DWORD_PTR)hwndCallback;
//     }
//
//     switch (wMsg) {
//     case MCI_OPEN:
// 	if (wcscmp(verb, L"open")) {
// 	    FIXME("Cannot open with command %s\n", debugstr_w(verb));
// 	    dwRet = MCIERR_DRIVER_INTERNAL;
// 	    wMsg = 0;
// 	    goto errCleanUp;
// 	}
// 	break;
//     case MCI_SYSINFO:
// 	/* Requirements on dev depend on the flags:
// 	 * alias with INSTALLNAME, name like "digitalvideo"
// 	 * with QUANTITY and NAME. */
// 	{
// 	    data.sysinfo.wDeviceType = MCI_ALL_DEVICE_ID;
// 	    if (uDevID != MCI_ALL_DEVICE_ID) {
// 		if (dwFlags & MCI_SYSINFO_INSTALLNAME)
// 		    wmd = MCI_GetDriver(mciGetDeviceIDW(dev));
// 		else if (!(data.sysinfo.wDeviceType = MCI_GetDevTypeFromResource(dev))) {
// 		    dwRet = MCIERR_DEVICE_TYPE_REQUIRED;
// 		    goto errCleanUp;
// 		}
// 	    }
// 	}
// 	break;
//     case MCI_SOUND:
// 	/* FIXME: name is optional, "sound" is a valid command.
// 	 * FIXME: Parse "sound notify" as flag, not as name. */
// 	data.sound.lpstrSoundName = dev;
// 	dwFlags |= MCI_SOUND_NAME;
// 	break;
//     }
//
//     TRACE("[%d, %s, %08lx, %08lx %08lx %08lx %08lx %08lx %08lx %08lx %08lx %08lx %08lx]\n",
// 	  wmd ? wmd->wDeviceID : uDevID, MCI_MessageToString(wMsg), dwFlags,
// 	  data.dw[0], data.dw[1], data.dw[2], data.dw[3], data.dw[4],
// 	  data.dw[5], data.dw[6], data.dw[7], data.dw[8], data.dw[9]);
//
//     if (wMsg == MCI_OPEN) {
// 	if ((dwRet = MCI_FinishOpen(wmd, &data.open, dwFlags)))
// 	    goto errCleanUp;
// 	/* FIXME: notification is not properly shared across two opens */
//     } else {
// 	dwRet = MCI_SendCommand(wmd ? wmd->wDeviceID : uDevID, wMsg, dwFlags, (DWORD_PTR)&data);
//     }
//     if (!LOWORD(dwRet)) {
// 	TRACE("=> 1/ %lx (%s)\n", dwRet, debugstr_w(lpstrRet));
// 	dwRet = MCI_HandleReturnValues(dwRet, wmd, retType, &data.generic, lpstrRet, uRetLen);
// 	TRACE("=> 2/ %lx (%s)\n", dwRet, debugstr_w(lpstrRet));
//     } else
// 	TRACE("=> %lx\n", dwRet);
//
// errCleanUp:
//     if (auto_open) {
// 	/* PLAY and RECORD are the only known non-immediate commands */
// 	if (LOWORD(dwRet) || !(wMsg == MCI_PLAY || wMsg == MCI_RECORD))
// 	    MCI_SendCommand(auto_open, MCI_CLOSE, 0, 0);
// 	else
// 	    FIXME("leaking auto-open device %u\n", auto_open);
//     }
//     if (wMsg == MCI_OPEN && LOWORD(dwRet) && wmd)
// 	MCI_UnLoadMciDriver(wmd);
//     HeapFree(GetProcessHeap(), 0, devType);
//     HeapFree(GetProcessHeap(), 0, verb);
//     return dwRet;
// }
//
// /**************************************************************************
//  * 				mciSendStringA			[WINMM.@]
//  */
// DWORD WINAPI mciSendStringA(LPCSTR lpstrCommand, LPSTR lpstrRet,
// 			    UINT uRetLen, HWND hwndCallback)
// {
//     LPWSTR 	lpwstrCommand;
//     LPWSTR      lpwstrRet = NULL;
//     UINT	ret;
//     INT len;
//
//     /* FIXME: is there something to do with lpstrReturnString ? */
//     len = MultiByteToWideChar( CP_ACP, 0, lpstrCommand, -1, NULL, 0 );
//     lpwstrCommand = HeapAlloc( GetProcessHeap(), 0, len * sizeof(WCHAR) );
//     MultiByteToWideChar( CP_ACP, 0, lpstrCommand, -1, lpwstrCommand, len );
//     if (lpstrRet)
//     {
//         if (uRetLen) *lpstrRet = '\0'; /* NT-w2k3 use memset(lpstrRet, 0, uRetLen); */
//         lpwstrRet = HeapAlloc(GetProcessHeap(), 0, uRetLen * sizeof(WCHAR));
//         if (!lpwstrRet) {
//             HeapFree( GetProcessHeap(), 0, lpwstrCommand );
//             return MCIERR_OUT_OF_MEMORY;
//         }
//     }
//     ret = mciSendStringW(lpwstrCommand, lpwstrRet, uRetLen, hwndCallback);
//     if (!ret && lpwstrRet)
//         WideCharToMultiByte( CP_ACP, 0, lpwstrRet, -1, lpstrRet, uRetLen, NULL, NULL );
//     HeapFree(GetProcessHeap(), 0, lpwstrCommand);
//     HeapFree(GetProcessHeap(), 0, lpwstrRet);
//     return ret;
// }
//
// /**************************************************************************
//  * 				mciExecute			[WINMM.@]
//  */
// BOOL WINAPI mciExecute(LPCSTR lpstrCommand)
// {
//     char	strRet[256];
//     DWORD	ret;
//
//     TRACE("(%s)!\n", lpstrCommand);
//
//     ret = mciSendStringA(lpstrCommand, strRet, sizeof(strRet), 0);
//     if (ret != 0) {
// 	if (!mciGetErrorStringA(ret, strRet, sizeof(strRet))) {
// 	    sprintf(strRet, "Unknown MCI error (%ld)", ret);
// 	}
// 	MessageBoxA(0, strRet, "Error in mciExecute()", MB_OK);
//     }
//     /* FIXME: what shall I return ? */
//     return TRUE;
// }
//
// /**************************************************************************
//  *                    	mciLoadCommandResource  		[WINMM.@]
//  *
//  * Strangely, this function only exists as a UNICODE one.
//  */
// UINT WINAPI mciLoadCommandResource(HINSTANCE hInst, LPCWSTR resNameW, UINT type)
// {
//     UINT        ret = MCI_NO_COMMAND_TABLE;
//     HRSRC	hRsrc = 0;
//     HGLOBAL     hMem;
//
//     TRACE("(%p, %s, %d)!\n", hInst, debugstr_w(resNameW), type);
//
//     /* if a file named "resname.mci" exits, then load resource "resname" from it
//      * otherwise directly from driver
//      * We don't support it (who uses this feature ?), but we check anyway
//      */
//     if (!type) {
//     }
//     if ((hRsrc = FindResourceW(hInst, resNameW, (LPWSTR)RT_RCDATA)) &&
//         (hMem = LoadResource(hInst, hRsrc))) {
//         ret = MCI_SetCommandTable(hMem, type);
//         FreeResource(hMem);
//     }
//     else WARN("No command table found in module for %s\n", debugstr_w(resNameW));
//
//     TRACE("=> %04x\n", ret);
//     return ret;
// }
//
// /**************************************************************************
//  *                    	mciFreeCommandResource			[WINMM.@]
//  */
// BOOL WINAPI mciFreeCommandResource(UINT uTable)
// {
//     TRACE("(%08x)!\n", uTable);
//
//     if (uTable >= MAX_MCICMDTABLE || !S_MciCmdTable[uTable].lpTable)
// 	return FALSE;
//
//     FreeResource(S_MciCmdTable[uTable].hMem);
//     S_MciCmdTable[uTable].hMem = NULL;
//     S_MciCmdTable[uTable].lpTable = NULL;
//     HeapFree(GetProcessHeap(), 0, S_MciCmdTable[uTable].aVerbs);
//     S_MciCmdTable[uTable].aVerbs = 0;
//     S_MciCmdTable[uTable].nVerbs = 0;
//     return TRUE;
// }
//
// /**************************************************************************
//  * 			MCI_Open				[internal]
//  */
// static	DWORD MCI_Open(DWORD dwParam, LPMCI_OPEN_PARMSW lpParms)
// {
//     WCHAR			strDevTyp[128];
//     DWORD 			dwRet;
//     LPWINE_MCIDRIVER		wmd = NULL;
//
//     TRACE("(%08lX, %p)\n", dwParam, lpParms);
//     if (lpParms == NULL) return MCIERR_NULL_PARAMETER_BLOCK;
//
//     /* only two low bytes are generic, the other ones are dev type specific */
// #define WINE_MCIDRIVER_SUPP	(0xFFFF0000|MCI_OPEN_SHAREABLE|MCI_OPEN_ELEMENT| \
//                          MCI_OPEN_ALIAS|MCI_OPEN_TYPE|MCI_OPEN_TYPE_ID| \
//                          MCI_NOTIFY|MCI_WAIT)
//     if ((dwParam & ~WINE_MCIDRIVER_SUPP) != 0)
//         FIXME("Unsupported yet dwFlags=%08lX\n", dwParam);
// #undef WINE_MCIDRIVER_SUPP
//
//     strDevTyp[0] = 0;
//
//     if (dwParam & MCI_OPEN_TYPE) {
// 	if (dwParam & MCI_OPEN_TYPE_ID) {
// 	    WORD uDevType = LOWORD(lpParms->lpstrDeviceType);
//
// 	    if (uDevType < MCI_DEVTYPE_FIRST || uDevType > MCI_DEVTYPE_LAST ||
// 		!LoadStringW(hWinMM32Instance, uDevType, strDevTyp, ARRAY_SIZE(strDevTyp))) {
// 		dwRet = MCIERR_BAD_INTEGER;
// 		goto errCleanUp;
// 	    }
// 	} else {
// 	    LPWSTR	ptr;
// 	    if (lpParms->lpstrDeviceType == NULL) {
// 		dwRet = MCIERR_NULL_PARAMETER_BLOCK;
// 		goto errCleanUp;
// 	    }
// 	    lstrcpyW(strDevTyp, lpParms->lpstrDeviceType);
// 	    ptr = wcschr(strDevTyp, '!');
// 	    if (ptr) {
// 		/* this behavior is not documented in windows. However, since, in
// 		 * some occasions, MCI_OPEN handling is translated by WinMM into
// 		 * a call to mciSendString("open <type>"); this code shall be correct
// 		 */
// 		if (dwParam & MCI_OPEN_ELEMENT) {
// 		    ERR("Both MCI_OPEN_ELEMENT(%s) and %s are used\n",
// 			debugstr_w(lpParms->lpstrElementName),
//                         debugstr_w(strDevTyp));
// 		    dwRet = MCIERR_UNRECOGNIZED_KEYWORD;
// 		    goto errCleanUp;
// 		}
// 		dwParam |= MCI_OPEN_ELEMENT;
// 		*ptr++ = 0;
// 		/* FIXME: not a good idea to write in user supplied buffer */
// 		lpParms->lpstrElementName = ptr;
// 	    }
//
// 	}
// 	TRACE("devType=%s !\n", debugstr_w(strDevTyp));
//     }
//
//     if (dwParam & MCI_OPEN_ELEMENT) {
// 	TRACE("lpstrElementName=%s\n", debugstr_w(lpParms->lpstrElementName));
//
// 	if (dwParam & MCI_OPEN_ELEMENT_ID) {
// 	    FIXME("Unsupported yet flag MCI_OPEN_ELEMENT_ID\n");
// 	    dwRet = MCIERR_UNRECOGNIZED_KEYWORD;
// 	    goto errCleanUp;
// 	}
//
// 	if (!lpParms->lpstrElementName) {
// 	    dwRet = MCIERR_NULL_PARAMETER_BLOCK;
// 	    goto errCleanUp;
// 	}
//
// 	/* type, if given as a parameter, supersedes file extension */
// 	if (!strDevTyp[0] &&
// 	    MCI_GetDevTypeFromFileName(lpParms->lpstrElementName,
// 				       strDevTyp, sizeof(strDevTyp))) {
// 	    if (GetDriveTypeW(lpParms->lpstrElementName) != DRIVE_CDROM) {
// 		dwRet = MCIERR_EXTENSION_NOT_FOUND;
// 		goto errCleanUp;
// 	    }
// 	    /* FIXME: this will not work if several CDROM drives are installed on the machine */
// 	    lstrcpyW(strDevTyp, L"CDAUDIO");
// 	}
//     }
//
//     if (strDevTyp[0] == 0) {
// 	FIXME("Couldn't load driver\n");
// 	dwRet = MCIERR_INVALID_DEVICE_NAME;
// 	goto errCleanUp;
//     }
//
//     if (dwParam & MCI_OPEN_ALIAS) {
// 	TRACE("Alias=%s !\n", debugstr_w(lpParms->lpstrAlias));
// 	if (!lpParms->lpstrAlias) {
// 	    dwRet = MCIERR_NULL_PARAMETER_BLOCK;
// 	    goto errCleanUp;
// 	}
//     }
//
//     if ((dwRet = MCI_LoadMciDriver(strDevTyp, &wmd))) {
// 	goto errCleanUp;
//     }
//
//     if ((dwRet = MCI_FinishOpen(wmd, lpParms, dwParam))) {
// 	TRACE("Failed to open driver (MCI_OPEN_DRIVER) [%08lx], closing\n", dwRet);
// 	/* FIXME: is dwRet the correct ret code ? */
// 	goto errCleanUp;
//     }
//
//     /* only handled devices fall through */
//     TRACE("wDevID=%04X wDeviceID=%d dwRet=%ld\n", wmd->wDeviceID, lpParms->wDeviceID, dwRet);
//     return 0;
//
// errCleanUp:
//     if (wmd) MCI_UnLoadMciDriver(wmd);
//     return dwRet;
// }
//
// /**************************************************************************
//  * 			MCI_Close				[internal]
//  */
// static	DWORD MCI_Close(UINT wDevID, DWORD dwParam, LPMCI_GENERIC_PARMS lpParms)
// {
//     DWORD		dwRet;
//     LPWINE_MCIDRIVER	wmd;
//
//     TRACE("(%04x, %08lX, %p)\n", wDevID, dwParam, lpParms);
//
//     /* Every device must handle MCI_NOTIFY on its own. */
//     if ((UINT16)wDevID == (UINT16)MCI_ALL_DEVICE_ID) {
// 	while (MciDrivers) {
//             /* Retrieve the device ID under lock, but send the message without,
//              * the driver might be calling some winmm functions from another
//              * thread before being fully stopped.
//              */
//             EnterCriticalSection(&WINMM_cs);
//             if (!MciDrivers)
//             {
//                 LeaveCriticalSection(&WINMM_cs);
//                 break;
//             }
//             wDevID = MciDrivers->wDeviceID;
//             LeaveCriticalSection(&WINMM_cs);
//             MCI_Close(wDevID, dwParam, lpParms);
// 	}
// 	return 0;
//     }
//
//     if (!(wmd = MCI_GetDriver(wDevID))) {
// 	return MCIERR_INVALID_DEVICE_ID;
//     }
//
//     if(wmd->CreatorThread != GetCurrentThreadId())
//         return MCIERR_INVALID_DEVICE_NAME;
//
//     dwRet = MCI_SendCommandFrom32(wDevID, MCI_CLOSE_DRIVER, dwParam, (DWORD_PTR)lpParms);
//
//     MCI_UnLoadMciDriver(wmd);
//
//     return dwRet;
// }
//
// /**************************************************************************
//  * 			MCI_WriteString				[internal]
//  */
// static DWORD MCI_WriteString(LPWSTR lpDstStr, DWORD dstSize, LPCWSTR lpSrcStr)
// {
//     DWORD	ret = 0;
//
//     if (lpSrcStr) {
// 	if (dstSize <= lstrlenW(lpSrcStr)) {
// 	    ret = MCIERR_PARAM_OVERFLOW;
// 	} else {
// 	    lstrcpyW(lpDstStr, lpSrcStr);
// 	}
//     } else {
// 	*lpDstStr = 0;
//     }
//     return ret;
// }
//
// /**************************************************************************
//  * 			MCI_Sysinfo				[internal]
//  */
// static	DWORD MCI_SysInfo(UINT uDevID, DWORD dwFlags, LPMCI_SYSINFO_PARMSW lpParms)
// {
//     DWORD		ret = MCIERR_INVALID_DEVICE_ID, cnt = 0;
//     WCHAR		buf[2048], *s, *p;
//     LPWINE_MCIDRIVER	wmd;
//     HKEY		hKey;
//
//     if (lpParms == NULL)			return MCIERR_NULL_PARAMETER_BLOCK;
//     if (lpParms->lpstrReturn == NULL)		return MCIERR_PARAM_OVERFLOW;
//
//     TRACE("(%08x, %08lX, %p[num=%ld, wDevTyp=%u])\n",
// 	  uDevID, dwFlags, lpParms, lpParms->dwNumber, lpParms->wDeviceType);
//     if ((WORD)MCI_ALL_DEVICE_ID == LOWORD(uDevID))
// 	uDevID = MCI_ALL_DEVICE_ID; /* Be compatible with Win9x */
//
//     switch (dwFlags & ~(MCI_SYSINFO_OPEN|MCI_NOTIFY|MCI_WAIT)) {
//     case MCI_SYSINFO_QUANTITY:
// 	if (lpParms->dwRetSize < sizeof(DWORD))
// 	    return MCIERR_PARAM_OVERFLOW;
// 	/* Win9x returns 0 for 0 < uDevID < (UINT16)MCI_ALL_DEVICE_ID */
// 	if (uDevID == MCI_ALL_DEVICE_ID) {
// 	    /* wDeviceType == MCI_ALL_DEVICE_ID is not recognized. */
// 	    if (dwFlags & MCI_SYSINFO_OPEN) {
// 		TRACE("MCI_SYSINFO_QUANTITY: # of open MCI drivers\n");
// 		EnterCriticalSection(&WINMM_cs);
// 		for (wmd = MciDrivers; wmd; wmd = wmd->lpNext) {
// 		    cnt++;
// 		}
// 		LeaveCriticalSection(&WINMM_cs);
// 	    } else {
// 		TRACE("MCI_SYSINFO_QUANTITY: # of installed MCI drivers\n");
// 		if (RegOpenKeyExW( HKEY_LOCAL_MACHINE, wszHklmMci,
// 			  	   0, KEY_QUERY_VALUE, &hKey ) == ERROR_SUCCESS) {
// 		    RegQueryInfoKeyW( hKey, 0, 0, 0, &cnt, 0, 0, 0, 0, 0, 0, 0);
// 		    RegCloseKey( hKey );
// 		}
// 		if (GetPrivateProfileStringW(L"MCI", 0, L"", buf, ARRAY_SIZE(buf), L"system.ini"))
// 		    for (s = buf; *s; s += lstrlenW(s) + 1) cnt++;
// 	    }
// 	} else {
// 	    if (dwFlags & MCI_SYSINFO_OPEN) {
// 		TRACE("MCI_SYSINFO_QUANTITY: # of open MCI drivers of type %d\n", lpParms->wDeviceType);
// 		EnterCriticalSection(&WINMM_cs);
// 		for (wmd = MciDrivers; wmd; wmd = wmd->lpNext) {
// 		    if (wmd->wType == lpParms->wDeviceType) cnt++;
// 		}
// 		LeaveCriticalSection(&WINMM_cs);
// 	    } else {
// 		TRACE("MCI_SYSINFO_QUANTITY: # of installed MCI drivers of type %d\n", lpParms->wDeviceType);
// 		FIXME("Don't know how to get # of MCI devices of a given type\n");
// 		/* name = LoadStringW(hWinMM32Instance, LOWORD(lpParms->wDeviceType))
// 		 * then lookup registry and/or system.ini for name, ignoring digits suffix */
// 		switch (LOWORD(lpParms->wDeviceType)) {
// 		case MCI_DEVTYPE_CD_AUDIO:
// 		case MCI_DEVTYPE_WAVEFORM_AUDIO:
// 		case MCI_DEVTYPE_SEQUENCER:
// 		    cnt = 1;
// 		    break;
// 		default: /* "digitalvideo" gets 0 because it's not in the registry */
// 		    cnt = 0;
// 		}
// 	    }
// 	}
// 	*(DWORD*)lpParms->lpstrReturn = cnt;
// 	TRACE("(%ld) => '%ld'\n", lpParms->dwNumber, *(DWORD*)lpParms->lpstrReturn);
// 	ret = MCI_INTEGER_RETURNED;
// 	/* return ret; Only Win9x sends a notification in this case. */
// 	break;
//     case MCI_SYSINFO_INSTALLNAME:
// 	TRACE("MCI_SYSINFO_INSTALLNAME\n");
// 	if ((wmd = MCI_GetDriver(uDevID))) {
// 	    ret = MCI_WriteString(lpParms->lpstrReturn, lpParms->dwRetSize,
// 				  wmd->lpstrDeviceType);
// 	} else {
// 	    ret = (uDevID == MCI_ALL_DEVICE_ID)
// 		? MCIERR_CANNOT_USE_ALL : MCIERR_INVALID_DEVICE_NAME;
// 	}
// 	TRACE("(%ld) => %s\n", lpParms->dwNumber, debugstr_w(lpParms->lpstrReturn));
// 	break;
//     case MCI_SYSINFO_NAME:
// 	s = NULL;
// 	if (dwFlags & MCI_SYSINFO_OPEN) {
// 	    /* Win9x returns 0 for 0 < uDevID < (UINT16)MCI_ALL_DEVICE_ID */
// 	    TRACE("MCI_SYSINFO_NAME: nth alias of type %d\n",
// 		  uDevID == MCI_ALL_DEVICE_ID ? MCI_ALL_DEVICE_ID : lpParms->wDeviceType);
// 	    EnterCriticalSection(&WINMM_cs);
// 	    for (wmd = MciDrivers; wmd; wmd = wmd->lpNext) {
// 		/* wDeviceType == MCI_ALL_DEVICE_ID is not recognized. */
// 		if (uDevID == MCI_ALL_DEVICE_ID ||
// 		    lpParms->wDeviceType == wmd->wType) {
// 		    cnt++;
// 		    if (cnt == lpParms->dwNumber) {
// 			s = wmd->lpstrAlias;
// 			break;
// 		    }
// 		}
// 	    }
// 	    LeaveCriticalSection(&WINMM_cs);
// 	    ret = s ? MCI_WriteString(lpParms->lpstrReturn, lpParms->dwRetSize, s) : MCIERR_OUTOFRANGE;
// 	} else if (MCI_ALL_DEVICE_ID == uDevID) {
// 	    TRACE("MCI_SYSINFO_NAME: device #%ld\n", lpParms->dwNumber);
// 	    if (RegOpenKeyExW( HKEY_LOCAL_MACHINE, wszHklmMci, 0,
//                                KEY_QUERY_VALUE, &hKey ) == ERROR_SUCCESS) {
// 		if (RegQueryInfoKeyW( hKey, 0, 0, 0, &cnt,
//                                       0, 0, 0, 0, 0, 0, 0) == ERROR_SUCCESS &&
//                     lpParms->dwNumber <= cnt) {
// 		    DWORD bufLen = ARRAY_SIZE(buf);
// 		    if (RegEnumKeyExW(hKey, lpParms->dwNumber - 1,
//                                       buf, &bufLen, 0, 0, 0, 0) == ERROR_SUCCESS)
//                         s = buf;
// 		}
// 	        RegCloseKey( hKey );
// 	    }
// 	    if (!s) {
// 		if (GetPrivateProfileStringW(L"MCI", 0, L"", buf, ARRAY_SIZE(buf), L"system.ini")) {
// 		    for (p = buf; *p; p += lstrlenW(p) + 1, cnt++) {
//                         TRACE("%ld: %s\n", cnt, debugstr_w(p));
// 			if (cnt == lpParms->dwNumber - 1) {
// 			    s = p;
// 			    break;
// 			}
// 		    }
// 		}
// 	    }
// 	    ret = s ? MCI_WriteString(lpParms->lpstrReturn, lpParms->dwRetSize, s) : MCIERR_OUTOFRANGE;
// 	} else {
// 	    FIXME("MCI_SYSINFO_NAME: nth device of type %d\n", lpParms->wDeviceType);
// 	    /* Cheating: what is asked for is the nth device from the registry. */
// 	    if (1 != lpParms->dwNumber || /* Handle only one of each kind. */
// 		lpParms->wDeviceType < MCI_DEVTYPE_FIRST || lpParms->wDeviceType > MCI_DEVTYPE_LAST)
// 		ret = MCIERR_OUTOFRANGE;
// 	    else {
// 		LoadStringW(hWinMM32Instance, LOWORD(lpParms->wDeviceType),
// 			    lpParms->lpstrReturn, lpParms->dwRetSize);
// 		ret = 0;
// 	    }
// 	}
// 	TRACE("(%ld) => %s\n", lpParms->dwNumber, debugstr_w(lpParms->lpstrReturn));
// 	break;
//     default:
// 	TRACE("Unsupported flag value=%08lx\n", dwFlags);
// 	ret = MCIERR_UNRECOGNIZED_KEYWORD;
//     }
//     if ((dwFlags & MCI_NOTIFY) && HRESULT_CODE(ret)==0)
// 	mciDriverNotify((HWND)lpParms->dwCallback, uDevID, MCI_NOTIFY_SUCCESSFUL);
//     return ret;
// }
//
// /**************************************************************************
//  * 			MCI_Break				[internal]
//  */
// static	DWORD MCI_Break(UINT wDevID, DWORD dwFlags, LPMCI_BREAK_PARMS lpParms)
// {
//     DWORD dwRet;
//
//     if (lpParms == NULL)
//         return MCIERR_NULL_PARAMETER_BLOCK;
//
//     TRACE("(%08x, %08lX, vkey %04X, hwnd %p)\n", wDevID, dwFlags,
//           lpParms->nVirtKey, lpParms->hwndBreak);
//
//     dwRet = MCI_SendCommandFrom32(wDevID, MCI_BREAK, dwFlags, (DWORD_PTR)lpParms);
//     if (!dwRet && (dwFlags & MCI_NOTIFY))
//         mciDriverNotify((HWND)lpParms->dwCallback, wDevID, MCI_NOTIFY_SUCCESSFUL);
//     return dwRet;
// }
//
// /**************************************************************************
//  * 			MCI_Sound				[internal]
//  */
// static	DWORD MCI_Sound(UINT wDevID, DWORD dwFlags, LPMCI_SOUND_PARMSW lpParms)
// {
//     DWORD	dwRet;
//
//     if (dwFlags & MCI_SOUND_NAME) {
// 	if (lpParms == NULL)	return MCIERR_NULL_PARAMETER_BLOCK;
// 	else dwRet = PlaySoundW(lpParms->lpstrSoundName, NULL,
// 				SND_ALIAS    | (dwFlags & MCI_WAIT ? SND_SYNC : SND_ASYNC))
// 		? 0 : MCIERR_HARDWARE;
//     } else   dwRet = PlaySoundW((LPCWSTR)SND_ALIAS_SYSTEMDEFAULT, NULL,
// 				SND_ALIAS_ID | (dwFlags & MCI_WAIT ? SND_SYNC : SND_ASYNC))
// 		? 0 : MCIERR_HARDWARE;
//
//     if (!dwRet && lpParms && (dwFlags & MCI_NOTIFY))
//         mciDriverNotify((HWND)lpParms->dwCallback, wDevID, MCI_NOTIFY_SUCCESSFUL);
//     return dwRet;
// }
//
// /**************************************************************************
//  * 			MCI_SendCommand				[internal]
//  */
// DWORD	MCI_SendCommand(UINT wDevID, UINT16 wMsg, DWORD_PTR dwParam1, DWORD_PTR dwParam2)
// {
//     DWORD		dwRet = MCIERR_UNRECOGNIZED_COMMAND;
//
//     switch (wMsg) {
//     case MCI_OPEN:
//         dwRet = MCI_Open(dwParam1, (LPMCI_OPEN_PARMSW)dwParam2);
// 	break;
//     case MCI_CLOSE:
//         dwRet = MCI_Close(wDevID, dwParam1, (LPMCI_GENERIC_PARMS)dwParam2);
// 	break;
//     case MCI_SYSINFO:
//         dwRet = MCI_SysInfo(wDevID, dwParam1, (LPMCI_SYSINFO_PARMSW)dwParam2);
// 	break;
//     case MCI_BREAK:
//         dwRet = MCI_Break(wDevID, dwParam1, (LPMCI_BREAK_PARMS)dwParam2);
// 	break;
//     case MCI_SOUND:
//         dwRet = MCI_Sound(wDevID, dwParam1, (LPMCI_SOUND_PARMSW)dwParam2);
// 	break;
//     default:
//       if ((UINT16)wDevID == (UINT16)MCI_ALL_DEVICE_ID) {
// 	    FIXME("unhandled MCI_ALL_DEVICE_ID\n");
// 	    dwRet = MCIERR_CANNOT_USE_ALL;
// 	} else {
// 	    dwRet = MCI_SendCommandFrom32(wDevID, wMsg, dwParam1, dwParam2);
// 	}
// 	break;
//     }
//     return dwRet;
// }
//
// /**************************************************************************
//  * 				MCI_CleanUp			[internal]
//  *
//  * Some MCI commands need to be cleaned-up (when not called from
//  * mciSendString), because MCI drivers return extra information for string
//  * transformation. This function gets rid of them.
//  */
// static LRESULT	MCI_CleanUp(LRESULT dwRet, UINT wMsg, DWORD_PTR dwParam2)
// {
//     if (LOWORD(dwRet))
// 	return LOWORD(dwRet);
//
//     switch (wMsg) {
//     case MCI_GETDEVCAPS:
// 	switch (dwRet & 0xFFFF0000ul) {
// 	case 0:
// 	case MCI_COLONIZED3_RETURN:
// 	case MCI_COLONIZED4_RETURN:
// 	case MCI_INTEGER_RETURNED:
// 	    /* nothing to do */
// 	    break;
// 	case MCI_RESOURCE_RETURNED:
// 	case MCI_RESOURCE_RETURNED|MCI_RESOURCE_DRIVER:
// 	    {
// 		LPMCI_GETDEVCAPS_PARMS	lmgp;
//
// 		lmgp = (LPMCI_GETDEVCAPS_PARMS)dwParam2;
// 		TRACE("Changing %08lx to %08x\n", lmgp->dwReturn, LOWORD(lmgp->dwReturn));
// 		lmgp->dwReturn = LOWORD(lmgp->dwReturn);
// 	    }
// 	    break;
// 	default:
// 	    FIXME("Unsupported value for hiword (%04x) returned by DriverProc(%s)\n",
// 		  HIWORD(dwRet), MCI_MessageToString(wMsg));
// 	}
// 	break;
//     case MCI_STATUS:
// 	switch (dwRet & 0xFFFF0000ul) {
// 	case 0:
// 	case MCI_COLONIZED3_RETURN:
// 	case MCI_COLONIZED4_RETURN:
// 	case MCI_INTEGER_RETURNED:
// 	    /* nothing to do */
// 	    break;
// 	case MCI_RESOURCE_RETURNED:
// 	case MCI_RESOURCE_RETURNED|MCI_RESOURCE_DRIVER:
// 	    {
// 		LPMCI_STATUS_PARMS	lsp;
//
// 		lsp = (LPMCI_STATUS_PARMS)dwParam2;
// 		TRACE("Changing %08Ix to %08x\n", lsp->dwReturn, LOWORD(lsp->dwReturn));
// 		lsp->dwReturn = LOWORD(lsp->dwReturn);
// 	    }
// 	    break;
// 	default:
// 	    FIXME("Unsupported value for hiword (%04x) returned by DriverProc(%s)\n",
// 		  HIWORD(dwRet), MCI_MessageToString(wMsg));
// 	}
// 	break;
//     case MCI_SYSINFO:
// 	switch (dwRet & 0xFFFF0000ul) {
// 	case 0:
// 	case MCI_INTEGER_RETURNED:
// 	    /* nothing to do */
// 	    break;
// 	default:
// 	    FIXME("Unsupported value for hiword (%04x)\n", HIWORD(dwRet));
// 	}
// 	break;
//     default:
// 	if (HIWORD(dwRet)) {
// 	    FIXME("Got non null hiword for dwRet=0x%08Ix for command %s\n",
// 		  dwRet, MCI_MessageToString(wMsg));
// 	}
// 	break;
//     }
//     return LOWORD(dwRet);
// }
//
// /**************************************************************************
//  * 				mciGetErrorStringW		[WINMM.@]
//  */
// BOOL WINAPI mciGetErrorStringW(MCIERROR wError, LPWSTR lpstrBuffer, UINT uLength)
// {
//     BOOL		ret = FALSE;
//
//     if (lpstrBuffer != NULL && uLength > 0 &&
// 	wError >= MCIERR_BASE && wError <= MCIERR_CUSTOM_DRIVER_BASE) {
//
// 	if (LoadStringW(hWinMM32Instance, wError, lpstrBuffer, uLength) > 0) {
// 	    ret = TRUE;
// 	}
//     }
//     return ret;
// }
//
// /**************************************************************************
//  * 				mciGetErrorStringA		[WINMM.@]
//  */
// BOOL WINAPI mciGetErrorStringA(MCIERROR dwError, LPSTR lpstrBuffer, UINT uLength)
// {
//     BOOL		ret = FALSE;
//
//     if (lpstrBuffer != NULL && uLength > 0 &&
// 	dwError >= MCIERR_BASE && dwError <= MCIERR_CUSTOM_DRIVER_BASE) {
//
// 	if (LoadStringA(hWinMM32Instance, dwError, lpstrBuffer, uLength) > 0) {
// 	    ret = TRUE;
// 	}
//     }
//     return ret;
// }
//
// /**************************************************************************
//  *			mciDriverNotify				[WINMM.@]
//  */
// BOOL WINAPI mciDriverNotify(HWND hWndCallBack, MCIDEVICEID wDevID, UINT wStatus)
// {
//     TRACE("(%p, %04x, %04X)\n", hWndCallBack, wDevID, wStatus);
//
//     return PostMessageW(hWndCallBack, MM_MCINOTIFY, wStatus, wDevID);
// }
//
// /**************************************************************************
//  * 			mciGetDriverData			[WINMM.@]
//  */
// DWORD_PTR WINAPI mciGetDriverData(MCIDEVICEID uDeviceID)
// {
//     LPWINE_MCIDRIVER	wmd;
//
//     TRACE("(%04x)\n", uDeviceID);
//
//     wmd = MCI_GetDriver(uDeviceID);
//
//     if (!wmd) {
// 	WARN("Bad uDeviceID\n");
// 	return 0L;
//     }
//
//     return wmd->dwPrivate;
// }
//
// /**************************************************************************
//  * 			mciSetDriverData			[WINMM.@]
//  */
// BOOL WINAPI mciSetDriverData(MCIDEVICEID uDeviceID, DWORD_PTR data)
// {
//     LPWINE_MCIDRIVER	wmd;
//
//     TRACE("(%04x, %08Ix)\n", uDeviceID, data);
//
//     wmd = MCI_GetDriver(uDeviceID);
//
//     if (!wmd) {
// 	WARN("Bad uDeviceID\n");
// 	return FALSE;
//     }
//
//     wmd->dwPrivate = data;
//     return TRUE;
// }
//
// /**************************************************************************
//  * 				mciSendCommandW			[WINMM.@]
//  *
//  */
// DWORD WINAPI mciSendCommandW(MCIDEVICEID wDevID, UINT wMsg, DWORD_PTR dwParam1, DWORD_PTR dwParam2)
// {
//     DWORD	dwRet;
//
//     TRACE("(%08x, %s, %08Ix, %08Ix)\n",
// 	  wDevID, MCI_MessageToString(wMsg), dwParam1, dwParam2);
//
//     dwRet = MCI_SendCommand(wDevID, wMsg, dwParam1, dwParam2);
//     dwRet = MCI_CleanUp(dwRet, wMsg, dwParam2);
//     TRACE("=> %08lx\n", dwRet);
//     return dwRet;
// }
//
// /**************************************************************************
//  * 				mciSendCommandA			[WINMM.@]
//  */
// DWORD WINAPI mciSendCommandA(MCIDEVICEID wDevID, UINT wMsg, DWORD_PTR dwParam1, DWORD_PTR dwParam2)
// {
//     DWORD ret;
//     int mapped;
//
//     TRACE("(%08x, %s, %08Ix, %08Ix)\n",
// 	  wDevID, MCI_MessageToString(wMsg), dwParam1, dwParam2);
//
//     mapped = MCI_MapMsgAtoW(wMsg, dwParam1, &dwParam2);
//     if (mapped == -1)
//     {
//         FIXME("message %04x mapping failed\n", wMsg);
//         return MCIERR_OUT_OF_MEMORY;
//     }
//     ret = mciSendCommandW(wDevID, wMsg, dwParam1, dwParam2);
//     if (mapped)
//         MCI_UnmapMsgAtoW(wMsg, dwParam1, dwParam2, ret);
//     return ret;
// }
//
// /**************************************************************************
//  * 				mciGetDeviceIDA    		[WINMM.@]
//  */
// UINT WINAPI mciGetDeviceIDA(LPCSTR lpstrName)
// {
//     LPWSTR w = MCI_strdupAtoW(lpstrName);
//     UINT ret = MCIERR_OUT_OF_MEMORY;
//
//     if (w)
//     {
//         ret = mciGetDeviceIDW(w);
//         HeapFree(GetProcessHeap(), 0, w);
//     }
//     return ret;
// }
//
// /**************************************************************************
//  * 				mciGetDeviceIDW		       	[WINMM.@]
//  */
// UINT WINAPI mciGetDeviceIDW(LPCWSTR lpwstrName)
// {
//     return MCI_GetDriverFromString(lpwstrName);
// }
//
// /**************************************************************************
//  * 				MCI_DefYieldProc	       	[internal]
//  */
// static UINT WINAPI MCI_DefYieldProc(MCIDEVICEID wDevID, DWORD data)
// {
//     INT16	ret;
//     MSG		msg;
//
//     TRACE("(0x%04x, 0x%08lx)\n", wDevID, data);
//
//     if ((HIWORD(data) != 0 && HWND_16(GetActiveWindow()) != HIWORD(data)) ||
// 	(GetAsyncKeyState(LOWORD(data)) & 1) == 0) {
//         PeekMessageW(&msg, 0, 0, 0, PM_REMOVE | PM_QS_SENDMESSAGE);
// 	ret = 0;
//     } else {
// 	msg.hwnd = HWND_32(HIWORD(data));
// 	while (!PeekMessageW(&msg, msg.hwnd, WM_KEYFIRST, WM_KEYLAST, PM_REMOVE));
// 	ret = -1;
//     }
//     return ret;
// }
//
// /**************************************************************************
//  * 				mciSetYieldProc			[WINMM.@]
//  */
// BOOL WINAPI mciSetYieldProc(MCIDEVICEID uDeviceID, YIELDPROC fpYieldProc, DWORD dwYieldData)
// {
//     LPWINE_MCIDRIVER	wmd;
//
//     TRACE("(%u, %p, %08lx)\n", uDeviceID, fpYieldProc, dwYieldData);
//
//     if (!(wmd = MCI_GetDriver(uDeviceID))) {
// 	WARN("Bad uDeviceID\n");
// 	return FALSE;
//     }
//
//     wmd->lpfnYieldProc = fpYieldProc;
//     wmd->dwYieldData   = dwYieldData;
//
//     return TRUE;
// }
//
// /**************************************************************************
//  * 				mciGetDeviceIDFromElementIDA	[WINMM.@]
//  */
// UINT WINAPI mciGetDeviceIDFromElementIDA(DWORD dwElementID, LPCSTR lpstrType)
// {
//     LPWSTR w = MCI_strdupAtoW(lpstrType);
//     UINT ret = 0;
//
//     if (w)
//     {
//         ret = mciGetDeviceIDFromElementIDW(dwElementID, w);
//         HeapFree(GetProcessHeap(), 0, w);
//     }
//     return ret;
// }
//
// /**************************************************************************
//  * 				mciGetDeviceIDFromElementIDW	[WINMM.@]
//  */
// UINT WINAPI mciGetDeviceIDFromElementIDW(DWORD dwElementID, LPCWSTR lpstrType)
// {
//     /* FIXME: that's rather strange, there is no
//      * mciGetDeviceIDFromElementID32A in winmm.spec
//      */
//     FIXME("(%lu, %s) stub\n", dwElementID, debugstr_w(lpstrType));
//     return 0;
// }
//
// /**************************************************************************
//  * 				mciGetYieldProc			[WINMM.@]
//  */
// YIELDPROC WINAPI mciGetYieldProc(MCIDEVICEID uDeviceID, DWORD* lpdwYieldData)
// {
//     LPWINE_MCIDRIVER	wmd;
//
//     TRACE("(%u, %p)\n", uDeviceID, lpdwYieldData);
//
//     if (!(wmd = MCI_GetDriver(uDeviceID))) {
// 	WARN("Bad uDeviceID\n");
// 	return NULL;
//     }
//     if (!wmd->lpfnYieldProc) {
// 	WARN("No proc set\n");
// 	return NULL;
//     }
//     if (lpdwYieldData) *lpdwYieldData = wmd->dwYieldData;
//     return wmd->lpfnYieldProc;
// }
//
// /**************************************************************************
//  * 				mciGetCreatorTask		[WINMM.@]
//  */
// HTASK WINAPI mciGetCreatorTask(MCIDEVICEID uDeviceID)
// {
//     LPWINE_MCIDRIVER	wmd;
//     HTASK ret = 0;
//
//     if ((wmd = MCI_GetDriver(uDeviceID))) ret = (HTASK)(DWORD_PTR)wmd->CreatorThread;
//
//     TRACE("(%u) => %p\n", uDeviceID, ret);
//     return ret;
// }
//
// /**************************************************************************
//  * 			mciDriverYield				[WINMM.@]
//  */
// UINT WINAPI mciDriverYield(MCIDEVICEID uDeviceID)
// {
//     LPWINE_MCIDRIVER	wmd;
//     UINT		ret = 0;
//
//     TRACE("(%04x)\n", uDeviceID);
//
//     if (!(wmd = MCI_GetDriver(uDeviceID)) || !wmd->lpfnYieldProc) {
//         MSG msg;
//         PeekMessageW(&msg, 0, 0, 0, PM_REMOVE | PM_QS_SENDMESSAGE);
//     } else {
// 	ret = wmd->lpfnYieldProc(uDeviceID, wmd->dwYieldData);
//     }
//
//     return ret;
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================

/// mci.c mciDriverYield [WINMM.@]. Hand-written: the paid translation rejected it (damaged
/// fact envelope), so the file was assembled with `--skip-fn mciDriverYield`.
#[no_mangle]
pub unsafe extern "system" fn mciDriverYield(uDeviceID: MCIDEVICEID) -> UINT {
    let mut ret: UINT = 0;
    let wmd: LPWINE_MCIDRIVER = MCI_GetDriver(uDeviceID);

    TRACE!(b"(%04x)\n\0".as_ptr() as PCHAR, uDeviceID as c_int);

    let yieldproc: YIELDPROC = if wmd.is_null() { None } else { (*wmd).lpfnYieldProc };
    match yieldproc {
        None => {
            let mut msg: MSG = core::mem::zeroed();
            PeekMessageW(&raw mut msg, core::ptr::null_mut(), 0, 0, PM_REMOVE | PM_QS_SENDMESSAGE);
        }
        Some(f) => {
            ret = f(uDeviceID, (*wmd).dwYieldData);
        }
    }

    ret
}
