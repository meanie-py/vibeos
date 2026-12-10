use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub static HKLM_DRIVERS32: [::core::ffi::c_char; 55] = unsafe {
    ::core::mem::transmute::<[u8; 55], [::core::ffi::c_char; 55]>(
        *b"Software\\Microsoft\\Windows NT\\CurrentVersion\\Drivers32\0",
    )
};

static mut MSVIDEO_FirstHic: *mut WINE_HIC = ::core::ptr::null::<WINE_HIC>() as *mut WINE_HIC;

static mut reg_driver_list: list = unsafe {
    list {
        next: &raw const reg_driver_list as *mut list,
        prev: &raw const reg_driver_list as *mut list,
    }
};

#[no_mangle]
pub static mut MSVFW32_hModule: HMODULE = ::core::ptr::null::<HINSTANCE__>() as *mut HINSTANCE__;

static mut IC_HandleRef: DWORD = 1 as DWORD;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct reg_driver {
    pub fccType: DWORD,
    pub fccHandler: DWORD,
    pub proc: DRIVERPROC,
    pub entry: list,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct choose_compressor {
    pub flags: UINT,
    pub title: LPCSTR,
    pub cv: COMPVARS,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct codec_info {
    pub hic: HIC,
    pub icinfo: ICINFO,
}


// The C's `XX(x)` is `case (x): str = #x;` -- each arm returns the constant's NAME. The
// patterns are the island's ICERR_* constants, never retyped values; bindgen types the
// positive ones u32 and the negative ones i32, so each is cast to the switch's int.
unsafe extern "C" fn wine_dbgstr_icerr(ret: ::core::ffi::c_int) -> *const ::core::ffi::c_char {
    if ret <= ICERR_CUSTOM {
        return wine_dbg_sprintf(c"ICERR_CUSTOM (%d)".as_ptr(), ret);
    }
    const OK: ::core::ffi::c_int = ICERR_OK as ::core::ffi::c_int;
    const DONTDRAW: ::core::ffi::c_int = ICERR_DONTDRAW as ::core::ffi::c_int;
    const NEWPALETTE: ::core::ffi::c_int = ICERR_NEWPALETTE as ::core::ffi::c_int;
    const GOTOKEYFRAME: ::core::ffi::c_int = ICERR_GOTOKEYFRAME as ::core::ffi::c_int;
    const STOPDRAWING: ::core::ffi::c_int = ICERR_STOPDRAWING as ::core::ffi::c_int;
    const UNSUPPORTED: ::core::ffi::c_int = ICERR_UNSUPPORTED as ::core::ffi::c_int;
    const BADFORMAT: ::core::ffi::c_int = ICERR_BADFORMAT as ::core::ffi::c_int;
    const MEMORY: ::core::ffi::c_int = ICERR_MEMORY as ::core::ffi::c_int;
    const INTERNAL: ::core::ffi::c_int = ICERR_INTERNAL as ::core::ffi::c_int;
    const BADFLAGS: ::core::ffi::c_int = ICERR_BADFLAGS as ::core::ffi::c_int;
    const BADPARAM: ::core::ffi::c_int = ICERR_BADPARAM as ::core::ffi::c_int;
    const BADSIZE: ::core::ffi::c_int = ICERR_BADSIZE as ::core::ffi::c_int;
    const BADHANDLE: ::core::ffi::c_int = ICERR_BADHANDLE as ::core::ffi::c_int;
    const CANTUPDATE: ::core::ffi::c_int = ICERR_CANTUPDATE as ::core::ffi::c_int;
    const ABORT: ::core::ffi::c_int = ICERR_ABORT as ::core::ffi::c_int;
    const ERROR: ::core::ffi::c_int = ICERR_ERROR as ::core::ffi::c_int;
    const BADBITDEPTH: ::core::ffi::c_int = ICERR_BADBITDEPTH as ::core::ffi::c_int;
    const BADIMAGESIZE: ::core::ffi::c_int = ICERR_BADIMAGESIZE as ::core::ffi::c_int;
    match ret {
        OK => c"ICERR_OK".as_ptr(),
        DONTDRAW => c"ICERR_DONTDRAW".as_ptr(),
        NEWPALETTE => c"ICERR_NEWPALETTE".as_ptr(),
        GOTOKEYFRAME => c"ICERR_GOTOKEYFRAME".as_ptr(),
        STOPDRAWING => c"ICERR_STOPDRAWING".as_ptr(),
        UNSUPPORTED => c"ICERR_UNSUPPORTED".as_ptr(),
        BADFORMAT => c"ICERR_BADFORMAT".as_ptr(),
        MEMORY => c"ICERR_MEMORY".as_ptr(),
        INTERNAL => c"ICERR_INTERNAL".as_ptr(),
        BADFLAGS => c"ICERR_BADFLAGS".as_ptr(),
        BADPARAM => c"ICERR_BADPARAM".as_ptr(),
        BADSIZE => c"ICERR_BADSIZE".as_ptr(),
        BADHANDLE => c"ICERR_BADHANDLE".as_ptr(),
        CANTUPDATE => c"ICERR_CANTUPDATE".as_ptr(),
        ABORT => c"ICERR_ABORT".as_ptr(),
        ERROR => c"ICERR_ERROR".as_ptr(),
        BADBITDEPTH => c"ICERR_BADBITDEPTH".as_ptr(),
        BADIMAGESIZE => c"ICERR_BADIMAGESIZE".as_ptr(),
        _ => wine_dbg_sprintf(c"UNKNOWN (%d)".as_ptr(), ret),
    }
}

#[no_mangle]
pub unsafe extern "system" fn DllMain(hinst: HINSTANCE, reason: DWORD, reserved: LPVOID) -> BOOL {
    if reason == DLL_PROCESS_ATTACH {
        DisableThreadLibraryCalls(hinst);
        MSVFW32_hModule = hinst;
    }
    return (TRUE) as BOOL;
}

unsafe extern "C" fn MSVIDEO_SendMessage(
    whic: *mut WINE_HIC,
    msg: UINT,
    lParam1: DWORD_PTR,
    lParam2: DWORD_PTR,
) -> LRESULT {
    let mut ret: LRESULT;

    match msg {
        DRV_LOAD => {
            let _ = DRV_LOAD;
            if ((*__wine_dbch___default).flags as i32 & (1i32 << (__WINE_DBCL_TRACE as i32))) != 0 {
                ros_dbg_log(__WINE_DBCL_TRACE, __wine_dbch___default, b"dll/win32/msvfw32/msvideo_main.c\0".as_ptr() as *const ::core::ffi::c_char, b"MSVIDEO_SendMessage\0".as_ptr() as *const ::core::ffi::c_char, 132, b"(%p,DRV_LOAD,0x%08Ix,0x%08Ix)\n\0".as_ptr() as *const ::core::ffi::c_char, whic, lParam1, lParam2);
            }
        }
        DRV_ENABLE => {
            let _ = DRV_ENABLE;
            if ((*__wine_dbch___default).flags as i32 & (1i32 << (__WINE_DBCL_TRACE as i32))) != 0 {
                ros_dbg_log(__WINE_DBCL_TRACE, __wine_dbch___default, b"dll/win32/msvfw32/msvideo_main.c\0".as_ptr() as *const ::core::ffi::c_char, b"MSVIDEO_SendMessage\0".as_ptr() as *const ::core::ffi::c_char, 133, b"(%p,DRV_ENABLE,0x%08Ix,0x%08Ix)\n\0".as_ptr() as *const ::core::ffi::c_char, whic, lParam1, lParam2);
            }
        }
        DRV_OPEN => {
            let _ = DRV_OPEN;
            if ((*__wine_dbch___default).flags as i32 & (1i32 << (__WINE_DBCL_TRACE as i32))) != 0 {
                ros_dbg_log(__WINE_DBCL_TRACE, __wine_dbch___default, b"dll/win32/msvfw32/msvideo_main.c\0".as_ptr() as *const ::core::ffi::c_char, b"MSVIDEO_SendMessage\0".as_ptr() as *const ::core::ffi::c_char, 134, b"(%p,DRV_OPEN,0x%08Ix,0x%08Ix)\n\0".as_ptr() as *const ::core::ffi::c_char, whic, lParam1, lParam2);
            }
        }
        DRV_CLOSE => {
            let _ = DRV_CLOSE;
            if ((*__wine_dbch___default).flags as i32 & (1i32 << (__WINE_DBCL_TRACE as i32))) != 0 {
                ros_dbg_log(__WINE_DBCL_TRACE, __wine_dbch___default, b"dll/win32/msvfw32/msvideo_main.c\0".as_ptr() as *const ::core::ffi::c_char, b"MSVIDEO_SendMessage\0".as_ptr() as *const ::core::ffi::c_char, 135, b"(%p,DRV_CLOSE,0x%08Ix,0x%08Ix)\n\0".as_ptr() as *const ::core::ffi::c_char, whic, lParam1, lParam2);
            }
        }
        DRV_DISABLE => {
            let _ = DRV_DISABLE;
            if ((*__wine_dbch___default).flags as i32 & (1i32 << (__WINE_DBCL_TRACE as i32))) != 0 {
                ros_dbg_log(__WINE_DBCL_TRACE, __wine_dbch___default, b"dll/win32/msvfw32/msvideo_main.c\0".as_ptr() as *const ::core::ffi::c_char, b"MSVIDEO_SendMessage\0".as_ptr() as *const ::core::ffi::c_char, 136, b"(%p,DRV_DISABLE,0x%08Ix,0x%08Ix)\n\0".as_ptr() as *const ::core::ffi::c_char, whic, lParam1, lParam2);
            }
        }
        DRV_FREE => {
            let _ = DRV_FREE;
            if ((*__wine_dbch___default).flags as i32 & (1i32 << (__WINE_DBCL_TRACE as i32))) != 0 {
                ros_dbg_log(__WINE_DBCL_TRACE, __wine_dbch___default, b"dll/win32/msvfw32/msvideo_main.c\0".as_ptr() as *const ::core::ffi::c_char, b"MSVIDEO_SendMessage\0".as_ptr() as *const ::core::ffi::c_char, 137, b"(%p,DRV_FREE,0x%08Ix,0x%08Ix)\n\0".as_ptr() as *const ::core::ffi::c_char, whic, lParam1, lParam2);
            }
        }
        ICM_ABOUT => {
            let _ = ICM_ABOUT;
            if ((*__wine_dbch___default).flags as i32 & (1i32 << (__WINE_DBCL_TRACE as i32))) != 0 {
                ros_dbg_log(__WINE_DBCL_TRACE, __wine_dbch___default, b"dll/win32/msvfw32/msvideo_main.c\0".as_ptr() as *const ::core::ffi::c_char, b"MSVIDEO_SendMessage\0".as_ptr() as *const ::core::ffi::c_char, 139, b"(%p,ICM_ABOUT,0x%08Ix,0x%08Ix)\n\0".as_ptr() as *const ::core::ffi::c_char, whic, lParam1, lParam2);
            }
        }
        ICM_CONFIGURE => {
            let _ = ICM_CONFIGURE;
            if ((*__wine_dbch___default).flags as i32 & (1i32 << (__WINE_DBCL_TRACE as i32))) != 0 {
                ros_dbg_log(__WINE_DBCL_TRACE, __wine_dbch___default, b"dll/win32/msvfw32/msvideo_main.c\0".as_ptr() as *const ::core::ffi::c_char, b"MSVIDEO_SendMessage\0".as_ptr() as *const ::core::ffi::c_char, 140, b"(%p,ICM_CONFIGURE,0x%08Ix,0x%08Ix)\n\0".as_ptr() as *const ::core::ffi::c_char, whic, lParam1, lParam2);
            }
        }
        ICM_GET => {
            let _ = ICM_GET;
            if ((*__wine_dbch___default).flags as i32 & (1i32 << (__WINE_DBCL_TRACE as i32))) != 0 {
                ros_dbg_log(__WINE_DBCL_TRACE, __wine_dbch___default, b"dll/win32/msvfw32/msvideo_main.c\0".as_ptr() as *const ::core::ffi::c_char, b"MSVIDEO_SendMessage\0".as_ptr() as *const ::core::ffi::c_char, 141, b"(%p,ICM_GET,0x%08Ix,0x%08Ix)\n\0".as_ptr() as *const ::core::ffi::c_char, whic, lParam1, lParam2);
            }
        }
        ICM_GETINFO => {
            let _ = ICM_GETINFO;
            if ((*__wine_dbch___default).flags as i32 & (1i32 << (__WINE_DBCL_TRACE as i32))) != 0 {
                ros_dbg_log(__WINE_DBCL_TRACE, __wine_dbch___default, b"dll/win32/msvfw32/msvideo_main.c\0".as_ptr() as *const ::core::ffi::c_char, b"MSVIDEO_SendMessage\0".as_ptr() as *const ::core::ffi::c_char, 142, b"(%p,ICM_GETINFO,0x%08Ix,0x%08Ix)\n\0".as_ptr() as *const ::core::ffi::c_char, whic, lParam1, lParam2);
            }
        }
        ICM_GETDEFAULTQUALITY => {
            let _ = ICM_GETDEFAULTQUALITY;
            if ((*__wine_dbch___default).flags as i32 & (1i32 << (__WINE_DBCL_TRACE as i32))) != 0 {
                ros_dbg_log(__WINE_DBCL_TRACE, __wine_dbch___default, b"dll/win32/msvfw32/msvideo_main.c\0".as_ptr() as *const ::core::ffi::c_char, b"MSVIDEO_SendMessage\0".as_ptr() as *const ::core::ffi::c_char, 143, b"(%p,ICM_GETDEFAULTQUALITY,0x%08Ix,0x%08Ix)\n\0".as_ptr() as *const ::core::ffi::c_char, whic, lParam1, lParam2);
            }
        }
        ICM_GETQUALITY => {
            let _ = ICM_GETQUALITY;
            if ((*__wine_dbch___default).flags as i32 & (1i32 << (__WINE_DBCL_TRACE as i32))) != 0 {
                ros_dbg_log(__WINE_DBCL_TRACE, __wine_dbch___default, b"dll/win32/msvfw32/msvideo_main.c\0".as_ptr() as *const ::core::ffi::c_char, b"MSVIDEO_SendMessage\0".as_ptr() as *const ::core::ffi::c_char, 144, b"(%p,ICM_GETQUALITY,0x%08Ix,0x%08Ix)\n\0".as_ptr() as *const ::core::ffi::c_char, whic, lParam1, lParam2);
            }
        }
        ICM_GETSTATE => {
            let _ = ICM_GETSTATE;
            if ((*__wine_dbch___default).flags as i32 & (1i32 << (__WINE_DBCL_TRACE as i32))) != 0 {
                ros_dbg_log(__WINE_DBCL_TRACE, __wine_dbch___default, b"dll/win32/msvfw32/msvideo_main.c\0".as_ptr() as *const ::core::ffi::c_char, b"MSVIDEO_SendMessage\0".as_ptr() as *const ::core::ffi::c_char, 145, b"(%p,ICM_GETSTATE,0x%08Ix,0x%08Ix)\n\0".as_ptr() as *const ::core::ffi::c_char, whic, lParam1, lParam2);
            }
        }
        ICM_SETQUALITY => {
            let _ = ICM_SETQUALITY;
            if ((*__wine_dbch___default).flags as i32 & (1i32 << (__WINE_DBCL_TRACE as i32))) != 0 {
                ros_dbg_log(__WINE_DBCL_TRACE, __wine_dbch___default, b"dll/win32/msvfw32/msvideo_main.c\0".as_ptr() as *const ::core::ffi::c_char, b"MSVIDEO_SendMessage\0".as_ptr() as *const ::core::ffi::c_char, 146, b"(%p,ICM_SETQUALITY,0x%08Ix,0x%08Ix)\n\0".as_ptr() as *const ::core::ffi::c_char, whic, lParam1, lParam2);
            }
        }
        ICM_SET => {
            let _ = ICM_SET;
            if ((*__wine_dbch___default).flags as i32 & (1i32 << (__WINE_DBCL_TRACE as i32))) != 0 {
                ros_dbg_log(__WINE_DBCL_TRACE, __wine_dbch___default, b"dll/win32/msvfw32/msvideo_main.c\0".as_ptr() as *const ::core::ffi::c_char, b"MSVIDEO_SendMessage\0".as_ptr() as *const ::core::ffi::c_char, 147, b"(%p,ICM_SET,0x%08Ix,0x%08Ix)\n\0".as_ptr() as *const ::core::ffi::c_char, whic, lParam1, lParam2);
            }
        }
        ICM_SETSTATE => {
            let _ = ICM_SETSTATE;
            if ((*__wine_dbch___default).flags as i32 & (1i32 << (__WINE_DBCL_TRACE as i32))) != 0 {
                ros_dbg_log(__WINE_DBCL_TRACE, __wine_dbch___default, b"dll/win32/msvfw32/msvideo_main.c\0".as_ptr() as *const ::core::ffi::c_char, b"MSVIDEO_SendMessage\0".as_ptr() as *const ::core::ffi::c_char, 148, b"(%p,ICM_SETSTATE,0x%08Ix,0x%08Ix)\n\0".as_ptr() as *const ::core::ffi::c_char, whic, lParam1, lParam2);
            }
        }
        ICM_COMPRESS_FRAMES_INFO => {
            let _ = ICM_COMPRESS_FRAMES_INFO;
            if ((*__wine_dbch___default).flags as i32 & (1i32 << (__WINE_DBCL_TRACE as i32))) != 0 {
                ros_dbg_log(__WINE_DBCL_TRACE, __wine_dbch___default, b"dll/win32/msvfw32/msvideo_main.c\0".as_ptr() as *const ::core::ffi::c_char, b"MSVIDEO_SendMessage\0".as_ptr() as *const ::core::ffi::c_char, 150, b"(%p,ICM_COMPRESS_FRAMES_INFO,0x%08Ix,0x%08Ix)\n\0".as_ptr() as *const ::core::ffi::c_char, whic, lParam1, lParam2);
            }
        }
        ICM_COMPRESS_GET_FORMAT => {
            let _ = ICM_COMPRESS_GET_FORMAT;
            if ((*__wine_dbch___default).flags as i32 & (1i32 << (__WINE_DBCL_TRACE as i32))) != 0 {
                ros_dbg_log(__WINE_DBCL_TRACE, __wine_dbch___default, b"dll/win32/msvfw32/msvideo_main.c\0".as_ptr() as *const ::core::ffi::c_char, b"MSVIDEO_SendMessage\0".as_ptr() as *const ::core::ffi::c_char, 151, b"(%p,ICM_COMPRESS_GET_FORMAT,0x%08Ix,0x%08Ix)\n\0".as_ptr() as *const ::core::ffi::c_char, whic, lParam1, lParam2);
            }
        }
        ICM_COMPRESS_GET_SIZE => {
            let _ = ICM_COMPRESS_GET_SIZE;
            if ((*__wine_dbch___default).flags as i32 & (1i32 << (__WINE_DBCL_TRACE as i32))) != 0 {
                ros_dbg_log(__WINE_DBCL_TRACE, __wine_dbch___default, b"dll/win32/msvfw32/msvideo_main.c\0".as_ptr() as *const ::core::ffi::c_char, b"MSVIDEO_SendMessage\0".as_ptr() as *const ::core::ffi::c_char, 152, b"(%p,ICM_COMPRESS_GET_SIZE,0x%08Ix,0x%08Ix)\n\0".as_ptr() as *const ::core::ffi::c_char, whic, lParam1, lParam2);
            }
        }
        ICM_COMPRESS_QUERY => {
            let _ = ICM_COMPRESS_QUERY;
            if ((*__wine_dbch___default).flags as i32 & (1i32 << (__WINE_DBCL_TRACE as i32))) != 0 {
                ros_dbg_log(__WINE_DBCL_TRACE, __wine_dbch___default, b"dll/win32/msvfw32/msvideo_main.c\0".as_ptr() as *const ::core::ffi::c_char, b"MSVIDEO_SendMessage\0".as_ptr() as *const ::core::ffi::c_char, 153, b"(%p,ICM_COMPRESS_QUERY,0x%08Ix,0x%08Ix)\n\0".as_ptr() as *const ::core::ffi::c_char, whic, lParam1, lParam2);
            }
        }
        ICM_COMPRESS_BEGIN => {
            let _ = ICM_COMPRESS_BEGIN;
            if ((*__wine_dbch___default).flags as i32 & (1i32 << (__WINE_DBCL_TRACE as i32))) != 0 {
                ros_dbg_log(__WINE_DBCL_TRACE, __wine_dbch___default, b"dll/win32/msvfw32/msvideo_main.c\0".as_ptr() as *const ::core::ffi::c_char, b"MSVIDEO_SendMessage\0".as_ptr() as *const ::core::ffi::c_char, 154, b"(%p,ICM_COMPRESS_BEGIN,0x%08Ix,0x%08Ix)\n\0".as_ptr() as *const ::core::ffi::c_char, whic, lParam1, lParam2);
            }
        }
        ICM_COMPRESS => {
            let _ = ICM_COMPRESS;
            if ((*__wine_dbch___default).flags as i32 & (1i32 << (__WINE_DBCL_TRACE as i32))) != 0 {
                ros_dbg_log(__WINE_DBCL_TRACE, __wine_dbch___default, b"dll/win32/msvfw32/msvideo_main.c\0".as_ptr() as *const ::core::ffi::c_char, b"MSVIDEO_SendMessage\0".as_ptr() as *const ::core::ffi::c_char, 155, b"(%p,ICM_COMPRESS,0x%08Ix,0x%08Ix)\n\0".as_ptr() as *const ::core::ffi::c_char, whic, lParam1, lParam2);
            }
        }
        ICM_COMPRESS_END => {
            let _ = ICM_COMPRESS_END;
            if ((*__wine_dbch___default).flags as i32 & (1i32 << (__WINE_DBCL_TRACE as i32))) != 0 {
                ros_dbg_log(__WINE_DBCL_TRACE, __wine_dbch___default, b"dll/win32/msvfw32/msvideo_main.c\0".as_ptr() as *const ::core::ffi::c_char, b"MSVIDEO_SendMessage\0".as_ptr() as *const ::core::ffi::c_char, 156, b"(%p,ICM_COMPRESS_END,0x%08Ix,0x%08Ix)\n\0".as_ptr() as *const ::core::ffi::c_char, whic, lParam1, lParam2);
            }
        }
        ICM_DECOMPRESS_GET_FORMAT => {
            let _ = ICM_DECOMPRESS_GET_FORMAT;
            if ((*__wine_dbch___default).flags as i32 & (1i32 << (__WINE_DBCL_TRACE as i32))) != 0 {
                ros_dbg_log(__WINE_DBCL_TRACE, __wine_dbch___default, b"dll/win32/msvfw32/msvideo_main.c\0".as_ptr() as *const ::core::ffi::c_char, b"MSVIDEO_SendMessage\0".as_ptr() as *const ::core::ffi::c_char, 157, b"(%p,ICM_DECOMPRESS_GET_FORMAT,0x%08Ix,0x%08Ix)\n\0".as_ptr() as *const ::core::ffi::c_char, whic, lParam1, lParam2);
            }
        }
        ICM_DECOMPRESS_QUERY => {
            let _ = ICM_DECOMPRESS_QUERY;
            if ((*__wine_dbch___default).flags as i32 & (1i32 << (__WINE_DBCL_TRACE as i32))) != 0 {
                ros_dbg_log(__WINE_DBCL_TRACE, __wine_dbch___default, b"dll/win32/msvfw32/msvideo_main.c\0".as_ptr() as *const ::core::ffi::c_char, b"MSVIDEO_SendMessage\0".as_ptr() as *const ::core::ffi::c_char, 158, b"(%p,ICM_DECOMPRESS_QUERY,0x%08Ix,0x%08Ix)\n\0".as_ptr() as *const ::core::ffi::c_char, whic, lParam1, lParam2);
            }
        }
        ICM_DECOMPRESS_BEGIN => {
            let _ = ICM_DECOMPRESS_BEGIN;
            if ((*__wine_dbch___default).flags as i32 & (1i32 << (__WINE_DBCL_TRACE as i32))) != 0 {
                ros_dbg_log(__WINE_DBCL_TRACE, __wine_dbch___default, b"dll/win32/msvfw32/msvideo_main.c\0".as_ptr() as *const ::core::ffi::c_char, b"MSVIDEO_SendMessage\0".as_ptr() as *const ::core::ffi::c_char, 159, b"(%p,ICM_DECOMPRESS_BEGIN,0x%08Ix,0x%08Ix)\n\0".as_ptr() as *const ::core::ffi::c_char, whic, lParam1, lParam2);
            }
        }
        ICM_DECOMPRESS => {
            let _ = ICM_DECOMPRESS;
            if ((*__wine_dbch___default).flags as i32 & (1i32 << (__WINE_DBCL_TRACE as i32))) != 0 {
                ros_dbg_log(__WINE_DBCL_TRACE, __wine_dbch___default, b"dll/win32/msvfw32/msvideo_main.c\0".as_ptr() as *const ::core::ffi::c_char, b"MSVIDEO_SendMessage\0".as_ptr() as *const ::core::ffi::c_char, 160, b"(%p,ICM_DECOMPRESS,0x%08Ix,0x%08Ix)\n\0".as_ptr() as *const ::core::ffi::c_char, whic, lParam1, lParam2);
            }
        }
        ICM_DECOMPRESS_END => {
            let _ = ICM_DECOMPRESS_END;
            if ((*__wine_dbch___default).flags as i32 & (1i32 << (__WINE_DBCL_TRACE as i32))) != 0 {
                ros_dbg_log(__WINE_DBCL_TRACE, __wine_dbch___default, b"dll/win32/msvfw32/msvideo_main.c\0".as_ptr() as *const ::core::ffi::c_char, b"MSVIDEO_SendMessage\0".as_ptr() as *const ::core::ffi::c_char, 161, b"(%p,ICM_DECOMPRESS_END,0x%08Ix,0x%08Ix)\n\0".as_ptr() as *const ::core::ffi::c_char, whic, lParam1, lParam2);
            }
        }
        ICM_DECOMPRESS_SET_PALETTE => {
            let _ = ICM_DECOMPRESS_SET_PALETTE;
            if ((*__wine_dbch___default).flags as i32 & (1i32 << (__WINE_DBCL_TRACE as i32))) != 0 {
                ros_dbg_log(__WINE_DBCL_TRACE, __wine_dbch___default, b"dll/win32/msvfw32/msvideo_main.c\0".as_ptr() as *const ::core::ffi::c_char, b"MSVIDEO_SendMessage\0".as_ptr() as *const ::core::ffi::c_char, 162, b"(%p,ICM_DECOMPRESS_SET_PALETTE,0x%08Ix,0x%08Ix)\n\0".as_ptr() as *const ::core::ffi::c_char, whic, lParam1, lParam2);
            }
        }
        ICM_DECOMPRESS_GET_PALETTE => {
            let _ = ICM_DECOMPRESS_GET_PALETTE;
            if ((*__wine_dbch___default).flags as i32 & (1i32 << (__WINE_DBCL_TRACE as i32))) != 0 {
                ros_dbg_log(__WINE_DBCL_TRACE, __wine_dbch___default, b"dll/win32/msvfw32/msvideo_main.c\0".as_ptr() as *const ::core::ffi::c_char, b"MSVIDEO_SendMessage\0".as_ptr() as *const ::core::ffi::c_char, 163, b"(%p,ICM_DECOMPRESS_GET_PALETTE,0x%08Ix,0x%08Ix)\n\0".as_ptr() as *const ::core::ffi::c_char, whic, lParam1, lParam2);
            }
        }
        ICM_DRAW_QUERY => {
            let _ = ICM_DRAW_QUERY;
            if ((*__wine_dbch___default).flags as i32 & (1i32 << (__WINE_DBCL_TRACE as i32))) != 0 {
                ros_dbg_log(__WINE_DBCL_TRACE, __wine_dbch___default, b"dll/win32/msvfw32/msvideo_main.c\0".as_ptr() as *const ::core::ffi::c_char, b"MSVIDEO_SendMessage\0".as_ptr() as *const ::core::ffi::c_char, 164, b"(%p,ICM_DRAW_QUERY,0x%08Ix,0x%08Ix)\n\0".as_ptr() as *const ::core::ffi::c_char, whic, lParam1, lParam2);
            }
        }
        ICM_DRAW_BEGIN => {
            let _ = ICM_DRAW_BEGIN;
            if ((*__wine_dbch___default).flags as i32 & (1i32 << (__WINE_DBCL_TRACE as i32))) != 0 {
                ros_dbg_log(__WINE_DBCL_TRACE, __wine_dbch___default, b"dll/win32/msvfw32/msvideo_main.c\0".as_ptr() as *const ::core::ffi::c_char, b"MSVIDEO_SendMessage\0".as_ptr() as *const ::core::ffi::c_char, 165, b"(%p,ICM_DRAW_BEGIN,0x%08Ix,0x%08Ix)\n\0".as_ptr() as *const ::core::ffi::c_char, whic, lParam1, lParam2);
            }
        }
        ICM_DRAW_GET_PALETTE => {
            let _ = ICM_DRAW_GET_PALETTE;
            if ((*__wine_dbch___default).flags as i32 & (1i32 << (__WINE_DBCL_TRACE as i32))) != 0 {
                ros_dbg_log(__WINE_DBCL_TRACE, __wine_dbch___default, b"dll/win32/msvfw32/msvideo_main.c\0".as_ptr() as *const ::core::ffi::c_char, b"MSVIDEO_SendMessage\0".as_ptr() as *const ::core::ffi::c_char, 166, b"(%p,ICM_DRAW_GET_PALETTE,0x%08Ix,0x%08Ix)\n\0".as_ptr() as *const ::core::ffi::c_char, whic, lParam1, lParam2);
            }
        }
        ICM_DRAW_START => {
            let _ = ICM_DRAW_START;
            if ((*__wine_dbch___default).flags as i32 & (1i32 << (__WINE_DBCL_TRACE as i32))) != 0 {
                ros_dbg_log(__WINE_DBCL_TRACE, __wine_dbch___default, b"dll/win32/msvfw32/msvideo_main.c\0".as_ptr() as *const ::core::ffi::c_char, b"MSVIDEO_SendMessage\0".as_ptr() as *const ::core::ffi::c_char, 167, b"(%p,ICM_DRAW_START,0x%08Ix,0x%08Ix)\n\0".as_ptr() as *const ::core::ffi::c_char, whic, lParam1, lParam2);
            }
        }
        ICM_DRAW_STOP => {
            let _ = ICM_DRAW_STOP;
            if ((*__wine_dbch___default).flags as i32 & (1i32 << (__WINE_DBCL_TRACE as i32))) != 0 {
                ros_dbg_log(__WINE_DBCL_TRACE, __wine_dbch___default, b"dll/win32/msvfw32/msvideo_main.c\0".as_ptr() as *const ::core::ffi::c_char, b"MSVIDEO_SendMessage\0".as_ptr() as *const ::core::ffi::c_char, 168, b"(%p,ICM_DRAW_STOP,0x%08Ix,0x%08Ix)\n\0".as_ptr() as *const ::core::ffi::c_char, whic, lParam1, lParam2);
            }
        }
        ICM_DRAW_END => {
            let _ = ICM_DRAW_END;
            if ((*__wine_dbch___default).flags as i32 & (1i32 << (__WINE_DBCL_TRACE as i32))) != 0 {
                ros_dbg_log(__WINE_DBCL_TRACE, __wine_dbch___default, b"dll/win32/msvfw32/msvideo_main.c\0".as_ptr() as *const ::core::ffi::c_char, b"MSVIDEO_SendMessage\0".as_ptr() as *const ::core::ffi::c_char, 169, b"(%p,ICM_DRAW_END,0x%08Ix,0x%08Ix)\n\0".as_ptr() as *const ::core::ffi::c_char, whic, lParam1, lParam2);
            }
        }
        ICM_DRAW_GETTIME => {
            let _ = ICM_DRAW_GETTIME;
            if ((*__wine_dbch___default).flags as i32 & (1i32 << (__WINE_DBCL_TRACE as i32))) != 0 {
                ros_dbg_log(__WINE_DBCL_TRACE, __wine_dbch___default, b"dll/win32/msvfw32/msvideo_main.c\0".as_ptr() as *const ::core::ffi::c_char, b"MSVIDEO_SendMessage\0".as_ptr() as *const ::core::ffi::c_char, 170, b"(%p,ICM_DRAW_GETTIME,0x%08Ix,0x%08Ix)\n\0".as_ptr() as *const ::core::ffi::c_char, whic, lParam1, lParam2);
            }
        }
        ICM_DRAW => {
            let _ = ICM_DRAW;
            if ((*__wine_dbch___default).flags as i32 & (1i32 << (__WINE_DBCL_TRACE as i32))) != 0 {
                ros_dbg_log(__WINE_DBCL_TRACE, __wine_dbch___default, b"dll/win32/msvfw32/msvideo_main.c\0".as_ptr() as *const ::core::ffi::c_char, b"MSVIDEO_SendMessage\0".as_ptr() as *const ::core::ffi::c_char, 171, b"(%p,ICM_DRAW,0x%08Ix,0x%08Ix)\n\0".as_ptr() as *const ::core::ffi::c_char, whic, lParam1, lParam2);
            }
        }
        ICM_DRAW_WINDOW => {
            let _ = ICM_DRAW_WINDOW;
            if ((*__wine_dbch___default).flags as i32 & (1i32 << (__WINE_DBCL_TRACE as i32))) != 0 {
                ros_dbg_log(__WINE_DBCL_TRACE, __wine_dbch___default, b"dll/win32/msvfw32/msvideo_main.c\0".as_ptr() as *const ::core::ffi::c_char, b"MSVIDEO_SendMessage\0".as_ptr() as *const ::core::ffi::c_char, 172, b"(%p,ICM_DRAW_WINDOW,0x%08Ix,0x%08Ix)\n\0".as_ptr() as *const ::core::ffi::c_char, whic, lParam1, lParam2);
            }
        }
        ICM_DRAW_SETTIME => {
            let _ = ICM_DRAW_SETTIME;
            if ((*__wine_dbch___default).flags as i32 & (1i32 << (__WINE_DBCL_TRACE as i32))) != 0 {
                ros_dbg_log(__WINE_DBCL_TRACE, __wine_dbch___default, b"dll/win32/msvfw32/msvideo_main.c\0".as_ptr() as *const ::core::ffi::c_char, b"MSVIDEO_SendMessage\0".as_ptr() as *const ::core::ffi::c_char, 173, b"(%p,ICM_DRAW_SETTIME,0x%08Ix,0x%08Ix)\n\0".as_ptr() as *const ::core::ffi::c_char, whic, lParam1, lParam2);
            }
        }
        ICM_DRAW_REALIZE => {
            let _ = ICM_DRAW_REALIZE;
            if ((*__wine_dbch___default).flags as i32 & (1i32 << (__WINE_DBCL_TRACE as i32))) != 0 {
                ros_dbg_log(__WINE_DBCL_TRACE, __wine_dbch___default, b"dll/win32/msvfw32/msvideo_main.c\0".as_ptr() as *const ::core::ffi::c_char, b"MSVIDEO_SendMessage\0".as_ptr() as *const ::core::ffi::c_char, 174, b"(%p,ICM_DRAW_REALIZE,0x%08Ix,0x%08Ix)\n\0".as_ptr() as *const ::core::ffi::c_char, whic, lParam1, lParam2);
            }
        }
        ICM_DRAW_FLUSH => {
            let _ = ICM_DRAW_FLUSH;
            if ((*__wine_dbch___default).flags as i32 & (1i32 << (__WINE_DBCL_TRACE as i32))) != 0 {
                ros_dbg_log(__WINE_DBCL_TRACE, __wine_dbch___default, b"dll/win32/msvfw32/msvideo_main.c\0".as_ptr() as *const ::core::ffi::c_char, b"MSVIDEO_SendMessage\0".as_ptr() as *const ::core::ffi::c_char, 175, b"(%p,ICM_DRAW_FLUSH,0x%08Ix,0x%08Ix)\n\0".as_ptr() as *const ::core::ffi::c_char, whic, lParam1, lParam2);
            }
        }
        ICM_DRAW_RENDERBUFFER => {
            let _ = ICM_DRAW_RENDERBUFFER;
            if ((*__wine_dbch___default).flags as i32 & (1i32 << (__WINE_DBCL_TRACE as i32))) != 0 {
                ros_dbg_log(__WINE_DBCL_TRACE, __wine_dbch___default, b"dll/win32/msvfw32/msvideo_main.c\0".as_ptr() as *const ::core::ffi::c_char, b"MSVIDEO_SendMessage\0".as_ptr() as *const ::core::ffi::c_char, 176, b"(%p,ICM_DRAW_RENDERBUFFER,0x%08Ix,0x%08Ix)\n\0".as_ptr() as *const ::core::ffi::c_char, whic, lParam1, lParam2);
            }
        }
        ICM_DRAW_START_PLAY => {
            let _ = ICM_DRAW_START_PLAY;
            if ((*__wine_dbch___default).flags as i32 & (1i32 << (__WINE_DBCL_TRACE as i32))) != 0 {
                ros_dbg_log(__WINE_DBCL_TRACE, __wine_dbch___default, b"dll/win32/msvfw32/msvideo_main.c\0".as_ptr() as *const ::core::ffi::c_char, b"MSVIDEO_SendMessage\0".as_ptr() as *const ::core::ffi::c_char, 177, b"(%p,ICM_DRAW_START_PLAY,0x%08Ix,0x%08Ix)\n\0".as_ptr() as *const ::core::ffi::c_char, whic, lParam1, lParam2);
            }
        }
        ICM_DRAW_STOP_PLAY => {
            let _ = ICM_DRAW_STOP_PLAY;
            if ((*__wine_dbch___default).flags as i32 & (1i32 << (__WINE_DBCL_TRACE as i32))) != 0 {
                ros_dbg_log(__WINE_DBCL_TRACE, __wine_dbch___default, b"dll/win32/msvfw32/msvideo_main.c\0".as_ptr() as *const ::core::ffi::c_char, b"MSVIDEO_SendMessage\0".as_ptr() as *const ::core::ffi::c_char, 178, b"(%p,ICM_DRAW_STOP_PLAY,0x%08Ix,0x%08Ix)\n\0".as_ptr() as *const ::core::ffi::c_char, whic, lParam1, lParam2);
            }
        }
        ICM_DRAW_SUGGESTFORMAT => {
            let _ = ICM_DRAW_SUGGESTFORMAT;
            if ((*__wine_dbch___default).flags as i32 & (1i32 << (__WINE_DBCL_TRACE as i32))) != 0 {
                ros_dbg_log(__WINE_DBCL_TRACE, __wine_dbch___default, b"dll/win32/msvfw32/msvideo_main.c\0".as_ptr() as *const ::core::ffi::c_char, b"MSVIDEO_SendMessage\0".as_ptr() as *const ::core::ffi::c_char, 179, b"(%p,ICM_DRAW_SUGGESTFORMAT,0x%08Ix,0x%08Ix)\n\0".as_ptr() as *const ::core::ffi::c_char, whic, lParam1, lParam2);
            }
        }
        ICM_DRAW_CHANGEPALETTE => {
            let _ = ICM_DRAW_CHANGEPALETTE;
            if ((*__wine_dbch___default).flags as i32 & (1i32 << (__WINE_DBCL_TRACE as i32))) != 0 {
                ros_dbg_log(__WINE_DBCL_TRACE, __wine_dbch___default, b"dll/win32/msvfw32/msvideo_main.c\0".as_ptr() as *const ::core::ffi::c_char, b"MSVIDEO_SendMessage\0".as_ptr() as *const ::core::ffi::c_char, 180, b"(%p,ICM_DRAW_CHANGEPALETTE,0x%08Ix,0x%08Ix)\n\0".as_ptr() as *const ::core::ffi::c_char, whic, lParam1, lParam2);
            }
        }
        ICM_GETBUFFERSWANTED => {
            let _ = ICM_GETBUFFERSWANTED;
            if ((*__wine_dbch___default).flags as i32 & (1i32 << (__WINE_DBCL_TRACE as i32))) != 0 {
                ros_dbg_log(__WINE_DBCL_TRACE, __wine_dbch___default, b"dll/win32/msvfw32/msvideo_main.c\0".as_ptr() as *const ::core::ffi::c_char, b"MSVIDEO_SendMessage\0".as_ptr() as *const ::core::ffi::c_char, 181, b"(%p,ICM_GETBUFFERSWANTED,0x%08Ix,0x%08Ix)\n\0".as_ptr() as *const ::core::ffi::c_char, whic, lParam1, lParam2);
            }
        }
        ICM_GETDEFAULTKEYFRAMERATE => {
            let _ = ICM_GETDEFAULTKEYFRAMERATE;
            if ((*__wine_dbch___default).flags as i32 & (1i32 << (__WINE_DBCL_TRACE as i32))) != 0 {
                ros_dbg_log(__WINE_DBCL_TRACE, __wine_dbch___default, b"dll/win32/msvfw32/msvideo_main.c\0".as_ptr() as *const ::core::ffi::c_char, b"MSVIDEO_SendMessage\0".as_ptr() as *const ::core::ffi::c_char, 182, b"(%p,ICM_GETDEFAULTKEYFRAMERATE,0x%08Ix,0x%08Ix)\n\0".as_ptr() as *const ::core::ffi::c_char, whic, lParam1, lParam2);
            }
        }
        ICM_DECOMPRESSEX_BEGIN => {
            let _ = ICM_DECOMPRESSEX_BEGIN;
            if ((*__wine_dbch___default).flags as i32 & (1i32 << (__WINE_DBCL_TRACE as i32))) != 0 {
                ros_dbg_log(__WINE_DBCL_TRACE, __wine_dbch___default, b"dll/win32/msvfw32/msvideo_main.c\0".as_ptr() as *const ::core::ffi::c_char, b"MSVIDEO_SendMessage\0".as_ptr() as *const ::core::ffi::c_char, 183, b"(%p,ICM_DECOMPRESSEX_BEGIN,0x%08Ix,0x%08Ix)\n\0".as_ptr() as *const ::core::ffi::c_char, whic, lParam1, lParam2);
            }
        }
        ICM_DECOMPRESSEX_QUERY => {
            let _ = ICM_DECOMPRESSEX_QUERY;
            if ((*__wine_dbch___default).flags as i32 & (1i32 << (__WINE_DBCL_TRACE as i32))) != 0 {
                ros_dbg_log(__WINE_DBCL_TRACE, __wine_dbch___default, b"dll/win32/msvfw32/msvideo_main.c\0".as_ptr() as *const ::core::ffi::c_char, b"MSVIDEO_SendMessage\0".as_ptr() as *const ::core::ffi::c_char, 184, b"(%p,ICM_DECOMPRESSEX_QUERY,0x%08Ix,0x%08Ix)\n\0".as_ptr() as *const ::core::ffi::c_char, whic, lParam1, lParam2);
            }
        }
        ICM_DECOMPRESSEX => {
            let _ = ICM_DECOMPRESSEX;
            if ((*__wine_dbch___default).flags as i32 & (1i32 << (__WINE_DBCL_TRACE as i32))) != 0 {
                ros_dbg_log(__WINE_DBCL_TRACE, __wine_dbch___default, b"dll/win32/msvfw32/msvideo_main.c\0".as_ptr() as *const ::core::ffi::c_char, b"MSVIDEO_SendMessage\0".as_ptr() as *const ::core::ffi::c_char, 185, b"(%p,ICM_DECOMPRESSEX,0x%08Ix,0x%08Ix)\n\0".as_ptr() as *const ::core::ffi::c_char, whic, lParam1, lParam2);
            }
        }
        ICM_DECOMPRESSEX_END => {
            let _ = ICM_DECOMPRESSEX_END;
            if ((*__wine_dbch___default).flags as i32 & (1i32 << (__WINE_DBCL_TRACE as i32))) != 0 {
                ros_dbg_log(__WINE_DBCL_TRACE, __wine_dbch___default, b"dll/win32/msvfw32/msvideo_main.c\0".as_ptr() as *const ::core::ffi::c_char, b"MSVIDEO_SendMessage\0".as_ptr() as *const ::core::ffi::c_char, 186, b"(%p,ICM_DECOMPRESSEX_END,0x%08Ix,0x%08Ix)\n\0".as_ptr() as *const ::core::ffi::c_char, whic, lParam1, lParam2);
            }
        }
        ICM_SET_STATUS_PROC => {
            let _ = ICM_SET_STATUS_PROC;
            if ((*__wine_dbch___default).flags as i32 & (1i32 << (__WINE_DBCL_TRACE as i32))) != 0 {
                ros_dbg_log(__WINE_DBCL_TRACE, __wine_dbch___default, b"dll/win32/msvfw32/msvideo_main.c\0".as_ptr() as *const ::core::ffi::c_char, b"MSVIDEO_SendMessage\0".as_ptr() as *const ::core::ffi::c_char, 187, b"(%p,ICM_SET_STATUS_PROC,0x%08Ix,0x%08Ix)\n\0".as_ptr() as *const ::core::ffi::c_char, whic, lParam1, lParam2);
            }
        }
        _ => {
            if ((*__wine_dbch___default).flags as i32 & (1i32 << (__WINE_DBCL_FIXME as i32))) != 0 {
                ros_dbg_log(__WINE_DBCL_FIXME, __wine_dbch___default, b"dll/win32/msvfw32/msvideo_main.c\0".as_ptr() as *const ::core::ffi::c_char, b"MSVIDEO_SendMessage\0".as_ptr() as *const ::core::ffi::c_char, 189, b"(%p,0x%08x,0x%08Ix,0x%08Ix) unknown message\n\0".as_ptr() as *const ::core::ffi::c_char, whic, msg, lParam1, lParam2);
            }
        }
    }

    if (*whic).driverproc.is_some() {
        /* dwDriverId parameter is the value returned by the DRV_OPEN */
        ret = (*whic).driverproc.unwrap_unchecked()(
            (*whic).driverId as DWORD_PTR,
            (*whic).hdrv,
            msg,
            lParam1 as LPARAM,
            lParam2 as LPARAM,
        );
    } else {
        ret = SendDriverMessage((*whic).hdrv, msg, lParam1 as LPARAM, lParam2 as LPARAM);
    }

    if ((*__wine_dbch___default).flags as i32 & (1i32 << (__WINE_DBCL_TRACE as i32))) != 0 {
        ros_dbg_log(__WINE_DBCL_TRACE, __wine_dbch___default, b"dll/win32/msvfw32/msvideo_main.c\0".as_ptr() as *const ::core::ffi::c_char, b"MSVIDEO_SendMessage\0".as_ptr() as *const ::core::ffi::c_char, 201, b"\t-> %s\n\0".as_ptr() as *const ::core::ffi::c_char, wine_dbgstr_icerr(ret as ::core::ffi::c_int));
    }
    return ret;
}

unsafe extern "C" fn compare_fourcc(mut fcc1: DWORD, mut fcc2: DWORD) -> ::core::ffi::c_int {
    let mut fcc_str1: [::core::ffi::c_char; 4] = [0; 4];
    let mut fcc_str2: [::core::ffi::c_char; 4] = [0; 4];
    fourcc_to_string!(fcc_str1.as_mut_ptr(), fcc1);
    fourcc_to_string!(fcc_str2.as_mut_ptr(), fcc2);
    return _strnicmp(
        fcc_str1.as_mut_ptr(),
        fcc_str2.as_mut_ptr(),
        4 as size_t,
    );
}

unsafe extern "C" fn get_size_image(width: LONG, height: LONG, depth: WORD) -> DWORD {
    let mut ret: DWORD = (width.wrapping_mul(depth as LONG)) as DWORD;
    ret = ret.wrapping_add(7).wrapping_div(8);
    ret = ret.wrapping_add(3) & !(3 as DWORD);
    ret = ret.wrapping_mul(abs(height as ::core::ffi::c_int) as DWORD);
    return ret;
}

unsafe extern "C" fn MSVIDEO_GetHicPtr(hic: HIC) -> *mut WINE_HIC {
    let mut whic: *mut WINE_HIC = core::ptr::null_mut();
    whic = MSVIDEO_FirstHic;
    while !whic.is_null() && (*whic).hic != hic {
        whic = (*whic).next as *mut WINE_HIC;
    }
    return whic;
}

#[no_mangle]
pub unsafe extern "system" fn VideoForWindowsVersion() -> DWORD {
    0x040003B6
}

#[no_mangle]
pub unsafe extern "system" fn ICInfo(type_0: DWORD, handler: DWORD, info: *mut ICINFO) -> BOOL {
    let mut name_buf: [::core::ffi::c_char; 10] = [0; 10];
    let mut buf: [::core::ffi::c_char; 2048] = [0; 2048];
    let mut ret_type: DWORD = 0;
    let mut ret_handler: DWORD = 0;
    let mut driver: *mut reg_driver = ::core::ptr::null_mut::<reg_driver>();
    let mut i: DWORD = 0;
    let mut count: DWORD = 0 as DWORD;
    let mut res: LONG = 0;
    let mut key: HKEY = ::core::ptr::null_mut::<HKEY__>();

    memset(info as *mut ::core::ffi::c_void, 0 as ::core::ffi::c_int, ::core::mem::size_of::<ICINFO>() as size_t);
    (*info).dwSize = ::core::mem::size_of::<ICINFO>() as DWORD;
    (*info).dwVersionICM = ICVERSION as DWORD;

    if RegOpenKeyExA(HKEY_LOCAL_MACHINE, (HKLM_DRIVERS32).as_ptr(), 0, KEY_QUERY_VALUE, &raw mut key) == 0
    {
        i = 0 as DWORD;
        loop {
            let mut name_len: DWORD = ARRAY_SIZE!(name_buf) as DWORD;
            let mut driver_len: DWORD = ARRAY_SIZE!((*info).szDriver) as DWORD;

            let fresh_i = i;
            i = i.wrapping_add(1);
            res = RegEnumValueA(key, fresh_i, name_buf.as_mut_ptr() as LPSTR, &raw mut name_len, core::ptr::null_mut(), core::ptr::null_mut(), buf.as_mut_ptr() as LPBYTE, &raw mut driver_len) as LONG;
            if res == ERROR_NO_MORE_ITEMS as LONG {
                break;
            }

            if name_len != 9 as DWORD || name_buf[4 as usize] as ::core::ffi::c_int != '.' as i32 {
                continue;
            }
            ret_type = mmioStringToFOURCCA(name_buf.as_mut_ptr() as LPCSTR, 0 as UINT) as DWORD;
            ret_handler = mmioStringToFOURCCA(name_buf.as_mut_ptr().offset(5 as isize) as LPCSTR, 0 as UINT) as DWORD;
            if type_0 != 0 && compare_fourcc(type_0, ret_type) != 0 {
                continue;
            }
            if compare_fourcc(handler, ret_handler) != 0 && {
                let fresh_count = count;
                count = count.wrapping_add(1);
                handler != fresh_count
            } {
                continue;
            }

            (*info).fccType = ret_type;
            (*info).fccHandler = ret_handler;
            MultiByteToWideChar(CP_ACP as UINT, 0 as DWORD, buf.as_mut_ptr() as LPCSTR, -(1 as ::core::ffi::c_int), &raw mut (*info).szDriver as LPWSTR, ARRAY_SIZE!((*info).szDriver) as ::core::ffi::c_int);

            return (TRUE) as BOOL;
        }
        RegCloseKey(key);
    }

    if GetPrivateProfileSectionA(
        b"drivers32\0".as_ptr() as LPCSTR,
        buf.as_mut_ptr() as LPSTR,
        ::core::mem::size_of::<[::core::ffi::c_char; 2048]>() as DWORD,
        b"system.ini\0".as_ptr() as LPCSTR,
    ) != 0
    {
        let mut s: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
        s = buf.as_mut_ptr();
        while *s != 0 {
            'body: {
                if *s.offset(4 as isize) as ::core::ffi::c_int != '.' as i32
                    || *s.offset(9 as isize) as ::core::ffi::c_int != '=' as i32
                {
                    break 'body;
                }
                ret_type = mmioStringToFOURCCA(s as LPCSTR, 0 as UINT) as DWORD;
                ret_handler = mmioStringToFOURCCA(s.offset(5 as isize) as LPCSTR, 0 as UINT) as DWORD;
                if type_0 != 0 && compare_fourcc(type_0, ret_type) != 0 {
                    break 'body;
                }
                if compare_fourcc(handler, ret_handler) != 0 && {
                    let fresh_count = count;
                    count = count.wrapping_add(1);
                    handler != fresh_count
                } {
                    break 'body;
                }

                (*info).fccType = ret_type;
                (*info).fccHandler = ret_handler;
                MultiByteToWideChar(CP_ACP as UINT, 0 as DWORD, s.offset(10 as isize) as LPCSTR, -(1 as ::core::ffi::c_int), &raw mut (*info).szDriver as LPWSTR, ARRAY_SIZE!((*info).szDriver) as ::core::ffi::c_int);

                return (TRUE) as BOOL;
            }
            s = s.offset(
                (strlen(s) as isize) + (1 as isize),
            );
        }
    }

    driver = (reg_driver_list.next as *mut ::core::ffi::c_char).offset(
        -(::core::mem::offset_of!(reg_driver, entry) as isize),
    ) as *mut reg_driver;
    while &raw mut (*driver).entry != &raw mut reg_driver_list {
        'body: {
            if type_0 != 0 && compare_fourcc(type_0, (*driver).fccType) != 0 {
                break 'body;
            }
            if compare_fourcc(handler, (*driver).fccHandler) != 0 && {
                let fresh_count = count;
                count = count.wrapping_add(1);
                handler != fresh_count
            } {
                break 'body;
            }
            if (*driver).proc.unwrap_unchecked()(
                0 as DWORD_PTR,
                ::core::ptr::null_mut::<HDRVR__>(),
                ICM_GETINFO as UINT,
                info as DWORD_PTR as LPARAM,
                ::core::mem::size_of::<ICINFO>() as LPARAM,
            ) as usize
                == ::core::mem::size_of::<ICINFO>() as usize
            {
                return (TRUE) as BOOL;
            }
        }
        driver = ((*driver).entry.next as *mut ::core::ffi::c_char).offset(
            -(::core::mem::offset_of!(reg_driver, entry) as isize),
        ) as *mut reg_driver;
    }

    (*info).fccType = type_0;
    (*info).fccHandler = handler;
    WARN!("No driver found for codec %s.%s.\n", debugstr_fourcc(type_0 as ::core::ffi::c_uint), debugstr_fourcc(handler as ::core::ffi::c_uint));
    return (FALSE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn ICInstall(
    type_0: DWORD,
    handler: DWORD,
    lparam: LPARAM,
    desc: *mut ::core::ffi::c_char,
    flags: UINT,
) -> BOOL {
    let mut driver: *mut reg_driver = ::core::ptr::null_mut::<reg_driver>();
    TRACE!(
        "type %s, handler %s, lparam %#Ix, desc %s, flags %#x.\n",
        debugstr_fourcc(type_0),
        debugstr_fourcc(handler),
        lparam,
        debugstr_a(desc),
        flags
    );
    driver = (reg_driver_list.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(reg_driver, entry) as isize),
    ) as *mut reg_driver;
    while &raw mut (*driver).entry != &raw mut reg_driver_list {
        if compare_fourcc(type_0, (*driver).fccType) == 0
            && compare_fourcc(handler, (*driver).fccHandler) == 0
        {
            return (FALSE) as BOOL;
        }
        driver = ((*driver).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(reg_driver, entry) as isize),
        ) as *mut reg_driver;
    }

    match flags {
        ICINSTALL_FUNCTION => {
            driver = calloc(
                1,
                core::mem::size_of::<reg_driver>() as size_t,
            ) as *mut reg_driver;
            if driver.is_null() {
                return (FALSE) as BOOL;
            }
            (*driver).fccType = type_0;
            (*driver).fccHandler = handler;
            (*driver).proc =
                ::core::mem::transmute::<isize, DRIVERPROC>(lparam as isize);
            list_add_tail(&raw mut reg_driver_list, &raw mut (*driver).entry);
            return (TRUE) as BOOL;
        }
        ICINSTALL_DRIVER => {
            let driver_0: *const ::core::ffi::c_char = lparam as *const ::core::ffi::c_char;
            let mut value: [::core::ffi::c_char; 10] =
                [0; 10];
            let mut key: HKEY = ::core::ptr::null_mut::<HKEY__>();
            let mut res: LONG = 0;

            if RegOpenKeyExA(
                HKEY_LOCAL_MACHINE,
                (HKLM_DRIVERS32).as_ptr(),
                0,
                KEY_SET_VALUE,
                &raw mut key,
            ) != 0
            {
                return (FALSE) as BOOL;
            }

            // fourcc_to_string(value, type)
            value[0] = ((type_0 & 0xff) as BYTE) as ::core::ffi::c_char;
            value[1] = (((type_0 >> 8) & 0xff) as BYTE) as ::core::ffi::c_char;
            value[2] = (((type_0 >> 16) & 0xff) as BYTE) as ::core::ffi::c_char;
            value[3] = (((type_0 >> 24) & 0xff) as BYTE) as ::core::ffi::c_char;

            value[4] = '.' as i32 as ::core::ffi::c_char;

            // fourcc_to_string(value + FACT_0013, handler)
            let base: usize = 5 as usize;
            value[base] = ((handler & 0xff) as BYTE) as ::core::ffi::c_char;
            value[base + 1] = (((handler >> 8) & 0xff) as BYTE) as ::core::ffi::c_char;
            value[base + 2] = (((handler >> 16) & 0xff) as BYTE) as ::core::ffi::c_char;
            value[base + 3] = (((handler >> 24) & 0xff) as BYTE) as ::core::ffi::c_char;

            value[9] = 0 as ::core::ffi::c_char;

            res = RegSetValueExA(
                key,
                &raw mut value as *mut ::core::ffi::c_char as LPCSTR,
                0,
                REG_SZ,
                driver_0 as *const BYTE,
                (strlen(driver_0) + 1) as DWORD,
            ) as LONG;
            RegCloseKey(key);
            return (res == 0) as ::core::ffi::c_int;
        }
        _ => {
            FIXME!("Unhandled flags %#x.\n", flags);
            return (FALSE) as BOOL;
        }
    }
}

#[no_mangle]
pub unsafe extern "system" fn ICRemove(type_0: DWORD, handler: DWORD, flags: UINT) -> BOOL {
    let mut driver: *mut reg_driver = core::ptr::null_mut::<reg_driver>();
    let mut value: [::core::ffi::c_char; 10] = [0; 10];
    let mut key: HKEY = core::ptr::null_mut::<HKEY__>();
    let mut res: LONG = 0;
    let _ = flags;

    driver = (reg_driver_list.next as *mut u8)
        .sub(core::mem::offset_of!(reg_driver, entry)) as *mut reg_driver;
    while core::ptr::addr_of_mut!((*driver).entry) != core::ptr::addr_of_mut!(reg_driver_list) {
        if compare_fourcc(type_0, (*driver).fccType) == 0
            && compare_fourcc(handler, (*driver).fccHandler) == 0
        {
            list_remove(core::ptr::addr_of_mut!((*driver).entry));
            free(driver as *mut core::ffi::c_void);
            return (TRUE) as BOOL;
        }
        driver = ((*driver).entry.next as *mut u8)
            .sub(core::mem::offset_of!(reg_driver, entry)) as *mut reg_driver;
    }

    if RegOpenKeyExA(
        HKEY_LOCAL_MACHINE,
        HKLM_DRIVERS32.as_ptr() as LPCSTR,
        0,
        KEY_SET_VALUE,
        core::ptr::addr_of_mut!(key),
    ) == 0
    {
        fourcc_to_string!(value.as_mut_ptr(), type_0);
        value[4] = '.' as ::core::ffi::c_char;
        fourcc_to_string!(value.as_mut_ptr().add(5), handler);
        value[9] = 0;
        res = RegDeleteValueA(key, value.as_mut_ptr() as LPCSTR) as LONG;
        RegCloseKey(key);
        return (res == 0) as BOOL;
    }

    return (FALSE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn ICOpen(mut fccType: DWORD, mut fccHandler: DWORD, mut wMode: UINT) -> HIC {
    let mut codecname: [WCHAR; 10] = [0; 10];
    let mut icopen: ICOPEN = ::core::mem::zeroed();
    let mut whic: *mut WINE_HIC = ::core::ptr::null_mut();
    static drv32W: [WCHAR; 10] = [0x0064u16, 0x0072, 0x0069, 0x0076, 0x0065, 0x0072, 0x0073, 0x0033, 0x0032, 0x0000];
    let mut driver: *mut reg_driver = ::core::ptr::null_mut();
    let mut hdrv: HDRVR = ::core::ptr::null_mut();

    WINE_TRACE!("(%s,%s,0x%08x)\n", debugstr_fourcc(fccType as ::core::ffi::c_uint), debugstr_fourcc(fccHandler as ::core::ffi::c_uint), wMode);

    if fccHandler == 0 {
        let mut local: HIC = ::core::ptr::null_mut();
        let mut info: ICINFO = ::core::mem::zeroed();
        let mut loop_0: DWORD = 0 as DWORD;
        info.dwSize = ::core::mem::size_of::<ICINFO>() as DWORD;
        loop {
            let fresh15 = loop_0;
            loop_0 = loop_0.wrapping_add(1);
            if !(ICInfo(fccType, fresh15, &raw mut info) != 0) {
                break;
            }
            if info.fccHandler == 0 {
                continue;
            }
            local = ICOpen(fccType, info.fccHandler, wMode);
            if local != (0 as HIC) {
                WINE_TRACE!("Returning %s as default handler for %s\n", debugstr_fourcc(info.fccHandler as ::core::ffi::c_uint), debugstr_fourcc(fccType as ::core::ffi::c_uint));
                return local;
            }
        }
    }

    driver = (reg_driver_list.next as *mut ::core::ffi::c_char)
        .offset(-(::core::mem::offset_of!(reg_driver, entry) as isize))
        as *mut reg_driver;
    while &raw mut (*driver).entry != &raw mut reg_driver_list {
        if compare_fourcc(fccType, (*driver).fccType) == 0
            && compare_fourcc(fccHandler, (*driver).fccHandler) == 0
        {
            return ICOpenFunction(
                (*driver).fccType,
                (*driver).fccHandler,
                wMode,
                (*driver).proc,
            );
        }
        driver = ((*driver).entry.next as *mut ::core::ffi::c_char)
            .offset(-(::core::mem::offset_of!(reg_driver, entry) as isize))
            as *mut reg_driver;
    }

    icopen.dwSize = core::mem::size_of::<ICOPEN>() as DWORD;
    icopen.fccType = fccType;
    icopen.fccHandler = fccHandler;
    icopen.dwVersion = 0x00001000 as DWORD;
    icopen.dwFlags = wMode;
    icopen.dwError = 0 as LRESULT;
    icopen.pV1Reserved = ::core::ptr::null_mut();
    icopen.pV2Reserved = ::core::ptr::null_mut();
    icopen.dnDevNode = 0 as DWORD;

    if hdrv.is_null() {
        *(&raw mut fccType as *mut ::core::ffi::c_char)
            .offset(0 as isize) = tolower(
            *(&raw mut fccType as *mut ::core::ffi::c_char)
                .offset(0 as isize) as ::core::ffi::c_int,
        ) as ::core::ffi::c_char;
        *(&raw mut fccType as *mut ::core::ffi::c_char)
            .offset(1 as isize) = tolower(
            *(&raw mut fccType as *mut ::core::ffi::c_char)
                .offset(1 as isize) as ::core::ffi::c_int,
        ) as ::core::ffi::c_char;
        *(&raw mut fccType as *mut ::core::ffi::c_char)
            .offset(2 as isize) = tolower(
            *(&raw mut fccType as *mut ::core::ffi::c_char)
                .offset(2 as isize) as ::core::ffi::c_int,
        ) as ::core::ffi::c_char;
        *(&raw mut fccType as *mut ::core::ffi::c_char)
            .offset(3 as isize) = tolower(
            *(&raw mut fccType as *mut ::core::ffi::c_char)
                .offset(3 as isize) as ::core::ffi::c_int,
        ) as ::core::ffi::c_char;
        icopen.fccType = fccType;

        // fourcc_to_string(codecname, fccType), expanded inline
        codecname[0] = (fccType & 0xff) as WCHAR;
        codecname[1] = ((fccType >> 8) & 0xff) as WCHAR;
        codecname[2] = ((fccType >> 16) & 0xff) as WCHAR;
        codecname[3] = ((fccType >> 24) & 0xff) as WCHAR;

        codecname[4 as usize] = '.' as WCHAR;

        // fourcc_to_string(codecname + FACT_0017, fccHandler), expanded inline
        codecname[(5 as usize) + 0] = (fccHandler & 0xff) as WCHAR;
        codecname[(5 as usize) + 1] = ((fccHandler >> 8) & 0xff) as WCHAR;
        codecname[(5 as usize) + 2] = ((fccHandler >> 16) & 0xff) as WCHAR;
        codecname[(5 as usize) + 3] = ((fccHandler >> 24) & 0xff) as WCHAR;

        codecname[9 as usize] = '\0' as WCHAR;

        hdrv = OpenDriver(
            codecname.as_ptr(),
            drv32W.as_ptr(),
            &raw mut icopen as LPARAM,
        );
        if hdrv.is_null() {
            return 0 as HIC;
        }
    }

    whic = malloc(
        ::core::mem::size_of::<WINE_HIC>() as usize,
    ) as *mut WINE_HIC;
    if whic.is_null() {
        CloseDriver(
            hdrv,
            0 as LPARAM,
            0 as LPARAM,
        );
        return FALSE as HIC;
    }
    (*whic).hdrv = hdrv;
    (*whic).driverproc = None;
    (*whic).type_ = fccType;
    (*whic).handler = fccHandler;
    while !MSVIDEO_GetHicPtr(IC_HandleRef as ULONG_PTR as HIC).is_null() {
        IC_HandleRef = IC_HandleRef.wrapping_add(1);
    }
    let fresh16 = IC_HandleRef;
    IC_HandleRef = IC_HandleRef.wrapping_add(1);
    (*whic).hic = fresh16 as ULONG_PTR as HIC;
    (*whic).next = MSVIDEO_FirstHic as *mut tagWINE_HIC;
    MSVIDEO_FirstHic = whic;

    WINE_TRACE!("=> %p\n", (*whic).hic);
    return (*whic).hic;
}

#[no_mangle]
pub unsafe extern "system" fn ICOpenFunction(
    fccType: DWORD,
    fccHandler: DWORD,
    wMode: UINT,
    lpfnHandler: DRIVERPROC,
) -> HIC {
    let mut icopen: ICOPEN = core::mem::zeroed();
    let mut whic: *mut WINE_HIC = core::ptr::null_mut();

    icopen.dwSize = core::mem::size_of::<ICOPEN>() as DWORD;
    icopen.fccType = fccType;
    icopen.fccHandler = fccHandler;
    icopen.dwVersion = ICVERSION as DWORD;
    icopen.dwFlags = wMode as DWORD;
    icopen.dwError = (0 as DWORD) as _;
    icopen.pV1Reserved = core::ptr::null_mut();
    icopen.pV2Reserved = core::ptr::null_mut();
    icopen.dnDevNode = 0 as DWORD;

    whic = malloc(core::mem::size_of::<WINE_HIC>())
        as *mut WINE_HIC;
    if whic.is_null() {
        return core::ptr::null_mut();
    }

    (*whic).driverproc = lpfnHandler;
    while !MSVIDEO_GetHicPtr(IC_HandleRef as ULONG_PTR as HIC).is_null() {
        IC_HandleRef = IC_HandleRef.wrapping_add(1);
    }
    let fresh0 = IC_HandleRef;
    IC_HandleRef = IC_HandleRef.wrapping_add(1);
    (*whic).hic = fresh0 as ULONG_PTR as HIC;
    (*whic).next = MSVIDEO_FirstHic;
    MSVIDEO_FirstHic = whic;

    /* Now try opening/loading the driver. Taken from DRIVER_AddToList */
    /* What if the function is used more than once? */

    if MSVIDEO_SendMessage(
        whic,
        DRV_LOAD as UINT,
        0 as DWORD_PTR,
        0 as DWORD_PTR,
    ) != DRV_SUCCESS as LRESULT
    {
        WARN!("DRV_LOAD failed for hic %p\n", (*whic).hic);
        MSVIDEO_FirstHic = (*whic).next;
        free((whic).cast());
        return core::ptr::null_mut();
    }
    /* return value is not checked */
    MSVIDEO_SendMessage(
        whic,
        DRV_ENABLE as UINT,
        0 as DWORD_PTR,
        0 as DWORD_PTR,
    );

    (*whic).driverId = MSVIDEO_SendMessage(
        whic,
        DRV_OPEN as UINT,
        0 as DWORD_PTR,
        core::ptr::addr_of_mut!(icopen) as DWORD_PTR,
    ) as DWORD;
    /* FIXME: What should we put here? */
    (*whic).hdrv = core::ptr::null_mut();

    if (*whic).driverId == 0 as DWORD {
        WARN!("DRV_OPEN failed for hic %p\n", (*whic).hic);
        MSVIDEO_FirstHic = (*whic).next;
        free((whic).cast());
        return core::ptr::null_mut();
    }

    return (*whic).hic;
}

#[no_mangle]
pub unsafe extern "system" fn ICGetInfo(hic: HIC, picinfo: *mut ICINFO, cb: DWORD) -> LRESULT {
    let mut ret: LRESULT = 0;
    let whic: *mut WINE_HIC = MSVIDEO_GetHicPtr(hic);

    if whic.is_null() {
        return ICERR_BADHANDLE as LRESULT;
    }
    if picinfo.is_null() {
        return MMSYSERR_INVALPARAM as LRESULT;
    }

    if cb as usize >= core::mem::size_of::<ICINFO>() as usize {
        (*picinfo).szDriver[0 as usize] = 0 as WCHAR;
    }

    ret = ICSendMessage(
        hic,
        ICM_GETINFO as UINT,
        picinfo as DWORD_PTR,
        cb as DWORD_PTR,
    );

    if cb as usize >= core::mem::size_of::<ICINFO>() as usize
        && (*picinfo).szDriver[0 as usize] == 0 as WCHAR
    {
        let mut ii: ICINFO = ICINFO {
            dwSize: 0,
            fccType: 0,
            fccHandler: 0,
            dwFlags: 0,
            dwVersion: 0,
            dwVersionICM: 0,
            szName: [0; 16],
            szDescription: [0; 128],
            szDriver: [0; 128],
        };

        memset(
            core::ptr::addr_of_mut!(ii) as *mut core::ffi::c_void,
            0 as core::ffi::c_int,
            core::mem::size_of::<ICINFO>() as size_t,
        );
        ii.dwSize = core::mem::size_of::<ICINFO>() as DWORD;
        ICInfo(
            (*picinfo).fccType,
            (*picinfo).fccHandler,
            core::ptr::addr_of_mut!(ii),
        );
        lstrcpyW(
            core::ptr::addr_of_mut!((*picinfo).szDriver) as *mut WCHAR as LPWSTR,
            core::ptr::addr_of_mut!(ii.szDriver) as *mut WCHAR as LPCWSTR,
        );
    }

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ICLocate(
    type_0: DWORD,
    handler: DWORD,
    in_0: *mut BITMAPINFOHEADER,
    out: *mut BITMAPINFOHEADER,
    mode: WORD,
) -> HIC {
    let mut info: ICINFO = core::mem::zeroed();
    info.dwSize = core::mem::size_of::<ICINFO>() as DWORD;
    let mut msg: UINT = 0;
    let mut hic: HIC = core::ptr::null_mut();
    let mut i: DWORD = 0;

    match (mode) as u32 {
        ICMODE_FASTCOMPRESS | ICMODE_COMPRESS => {
            msg = ICM_COMPRESS_QUERY;
        }
        ICMODE_FASTDECOMPRESS | ICMODE_DECOMPRESS => {
            msg = ICM_DECOMPRESS_QUERY;
        }
        ICMODE_DRAW => {
            msg = ICM_DRAW_QUERY;
        }
        _ => {
            FIXME!("Unhandled mode %#x.\n", mode as core::ffi::c_uint);
            return core::ptr::null_mut();
        }
    }

    hic = ICOpen(type_0, handler, mode as UINT);
    if !hic.is_null() {
        if ICSendMessage(hic, msg, in_0 as DWORD_PTR, out as DWORD_PTR) == 0 {
            return hic;
        }
        ICClose(hic);
    }

    i = 0;
    while ICInfo(type_0, i, &raw mut info) != 0 {
        hic = ICOpen(info.fccType, info.fccHandler, mode as UINT);
        if !hic.is_null() {
            if ICSendMessage(hic, msg, in_0 as DWORD_PTR, out as DWORD_PTR) == 0 {
                return hic;
            }
            ICClose(hic);
        }
        i = i.wrapping_add(1);
    }

    if type_0 == streamtypeVIDEO {
        return ICLocate(ICTYPE_VIDEO, handler, in_0, out, mode);
    }

    WARN!(
        "Could not find a driver for codec %s.%s.\n",
        debugstr_fourcc(type_0),
        debugstr_fourcc(handler)
    );

    return core::ptr::null_mut();
}

#[no_mangle]
pub unsafe extern "system" fn ICGetDisplayFormat(hic: HIC, in_: *mut BITMAPINFOHEADER, out: *mut BITMAPINFOHEADER, mut depth: i32, mut width: i32, mut height: i32) -> HIC {
    let mut tmphic: HIC = hic;

    if tmphic.is_null() {
        tmphic = ICLocate(ICTYPE_VIDEO, 0, in_, core::ptr::null_mut(), (ICMODE_DECOMPRESS) as WORD);
        if tmphic.is_null() {
            return core::ptr::null_mut();
        }
    }

    'err: {
        if ICDecompressQuery!(tmphic, in_, core::ptr::null_mut::<BITMAPINFOHEADER>()) != 0 {
            break 'err;
        }

        if width <= 0 || height <= 0 {
            width = (*in_).biWidth as i32;
            height = (*in_).biHeight as i32;
        }

        if depth == 0 {
            depth = 32;
        }

        *out = *in_;
        (*out).biSize = core::mem::size_of::<BITMAPINFOHEADER>() as DWORD;
        (*out).biWidth = width as LONG;
        (*out).biHeight = height as LONG;
        (*out).biCompression = BI_RGB;
        (*out).biSizeImage = get_size_image(width as LONG, height as LONG, depth as WORD);

        /* first try the given depth */
        (*out).biBitCount = depth as WORD;
        (*out).biSizeImage = get_size_image(width as LONG, height as LONG, (*out).biBitCount);
        if ICDecompressQuery!(tmphic, in_, out) == 0 {
            if depth == 8 {
                ICDecompressGetPalette!(tmphic, in_, out);
            }
            return tmphic;
        }

        /* then try 16, both with BI_RGB and BI_BITFIELDS */
        if depth <= 16 {
            (*out).biBitCount = 16;
            (*out).biSizeImage = get_size_image(width as LONG, height as LONG, (*out).biBitCount);
            if ICDecompressQuery!(tmphic, in_, out) == 0 {
                return tmphic;
            }

            (*out).biCompression = BI_BITFIELDS;
            if ICDecompressQuery!(tmphic, in_, out) == 0 {
                return tmphic;
            }
            (*out).biCompression = BI_RGB;
        }

        /* then try 24 */
        if depth <= 24 {
            (*out).biBitCount = 24;
            (*out).biSizeImage = get_size_image(width as LONG, height as LONG, (*out).biBitCount);
            if ICDecompressQuery!(tmphic, in_, out) == 0 {
                return tmphic;
            }
        }

        /* then try 32 */
        if depth <= 32 {
            (*out).biBitCount = 32;
            (*out).biSizeImage = get_size_image(width as LONG, height as LONG, (*out).biBitCount);
            if ICDecompressQuery!(tmphic, in_, out) == 0 {
                return tmphic;
            }
        }

        /* as a last resort, try 32 bpp with the original width and height */
        (*out).biWidth = (*in_).biWidth;
        (*out).biHeight = (*in_).biHeight;
        (*out).biBitCount = 32;
        (*out).biSizeImage = get_size_image((*out).biWidth, (*out).biHeight, (*out).biBitCount);
        if ICDecompressQuery!(tmphic, in_, out) == 0 {
            return tmphic;
        }

        /* finally, ask the compressor for its default output format */
        if ICSendMessage(tmphic, ICM_DECOMPRESS_GET_FORMAT, in_ as DWORD_PTR, out as DWORD_PTR) == 0 {
            return tmphic;
        }
    }

    if hic != tmphic {
        ICClose(tmphic);
    }

    core::ptr::null_mut()
}

#[no_mangle]
pub unsafe extern "C" fn ICCompress(
    mut hic: HIC,
    mut dwFlags: DWORD,
    mut lpbiOutput: LPBITMAPINFOHEADER,
    mut lpData: LPVOID,
    mut lpbiInput: LPBITMAPINFOHEADER,
    mut lpBits: LPVOID,
    mut lpckid: LPDWORD,
    mut lpdwFlags: LPDWORD,
    mut lFrameNum: LONG,
    mut dwFrameSize: DWORD,
    mut dwQuality: DWORD,
    mut lpbiPrev: LPBITMAPINFOHEADER,
    mut lpPrev: LPVOID,
) -> DWORD {
    let mut iccmp: ICCOMPRESS = ICCOMPRESS {
        dwFlags: 0,
        lpbiOutput: core::ptr::null_mut(),
        lpOutput: core::ptr::null_mut(),
        lpbiInput: core::ptr::null_mut(),
        lpInput: core::ptr::null_mut(),
        lpckid: core::ptr::null_mut(),
        lpdwFlags: core::ptr::null_mut(),
        lFrameNum: 0,
        dwFrameSize: 0,
        dwQuality: 0,
        lpbiPrev: core::ptr::null_mut(),
        lpPrev: core::ptr::null_mut(),
    };
    WINE_TRACE!("(%p,%ld,%p,%p,%p,%p,...)\n", hic, dwFlags, lpbiOutput, lpData, lpbiInput, lpBits);
    iccmp.dwFlags = dwFlags;
    iccmp.lpbiOutput = lpbiOutput;
    iccmp.lpOutput = lpData;
    iccmp.lpbiInput = lpbiInput;
    iccmp.lpInput = lpBits;
    iccmp.lpckid = lpckid;
    iccmp.lpdwFlags = lpdwFlags;
    iccmp.lFrameNum = lFrameNum;
    iccmp.dwFrameSize = dwFrameSize;
    iccmp.dwQuality = dwQuality;
    iccmp.lpbiPrev = lpbiPrev;
    iccmp.lpPrev = lpPrev;
    return ICSendMessage(
        hic,
        ICM_COMPRESS as UINT,
        &raw mut iccmp as DWORD_PTR,
        core::mem::size_of::<ICCOMPRESS>() as DWORD_PTR,
    ) as DWORD;
}

#[no_mangle]
pub unsafe extern "C" fn ICDecompress(
    hic: HIC,
    dwFlags: DWORD,
    lpbiFormat: LPBITMAPINFOHEADER,
    lpData: LPVOID,
    lpbi: LPBITMAPINFOHEADER,
    lpBits: LPVOID,
) -> DWORD {
    let mut icd: ICDECOMPRESS = core::mem::zeroed();
    let mut ret: DWORD;

    icd.dwFlags = dwFlags;
    icd.lpbiInput = lpbiFormat;
    icd.lpInput = lpData;

    icd.lpbiOutput = lpbi;
    icd.lpOutput = lpBits;
    icd.ckid = 0 as DWORD;
    ret = ICSendMessage(
        hic,
        ICM_DECOMPRESS as UINT,
        core::ptr::addr_of_mut!(icd) as DWORD_PTR,
        core::mem::size_of::<ICDECOMPRESS>() as DWORD_PTR,
    ) as DWORD;

    return ret;
}

unsafe extern "C" fn enum_compressors(list: HWND, pcv: *mut COMPVARS, enum_all: BOOL) -> BOOL {
    let mut id: UINT = 0;
    let mut total: UINT = 0;
    let mut icinfo: ICINFO = core::mem::zeroed();
    while ICInfo((*pcv).fccType, id as DWORD, core::ptr::addr_of_mut!(icinfo)) != 0 {
        let mut ic: *mut codec_info;
        let mut idx: DWORD;
        let mut hic: HIC;
        id = id.wrapping_add(1);
        hic = ICOpen(icinfo.fccType, icinfo.fccHandler, ICMODE_COMPRESS);
        if !hic.is_null() {
            /* for unknown reason fccHandler reported by the driver
             * doesn't always work, use the one returned by ICInfo instead.
             */
            let fccHandler: DWORD = icinfo.fccHandler;
            if enum_all == 0 && !(*pcv).lpbiIn.is_null() {
                if ICCompressQuery!(hic, (*pcv).lpbiIn, core::ptr::null_mut::<BITMAPINFO>()) != ICERR_OK as LRESULT {
                    TRACE!(
                        "fccHandler %s doesn't support input DIB format %ld\n",
                        debugstr_fourcc(icinfo.fccHandler),
                        (*(*pcv).lpbiIn).bmiHeader.biCompression
                    );
                    ICClose(hic);
                    // C-faithful: msvideo_main.c's `while` takes this `continue` past its
                    // trailing `total++` too, so a codec that refuses the input format is
                    // not counted (scan_dowhile_continue's baseline holds this site).
                    continue;
                }
            }
            ICGetInfo(
                hic,
                core::ptr::addr_of_mut!(icinfo),
                core::mem::size_of::<ICINFO>() as DWORD,
            );
            icinfo.fccHandler = fccHandler;
            idx = SendMessageW(
                list,
                CB_ADDSTRING,
                0,
                core::ptr::addr_of_mut!(icinfo.szDescription) as *mut WCHAR as LPARAM,
            ) as DWORD;
            ic = malloc(core::mem::size_of::<codec_info>() as usize) as *mut codec_info;
            (*ic).icinfo = icinfo;
            (*ic).hic = hic;
            SendMessageW(list, CB_SETITEMDATA, idx as WPARAM, ic as LPARAM);
        }
        total = total.wrapping_add(1);
    }
    return (total != 0) as BOOL;
}

unsafe extern "system" fn icm_choose_compressor_dlgproc(
    hdlg: HWND,
    msg: UINT,
    wparam: WPARAM,
    lparam: LPARAM,
) -> INT_PTR {
    match msg {
        WM_INITDIALOG => {
            let mut ic: *mut codec_info = core::ptr::null_mut();
            let mut buf: [WCHAR; 128] = [0; 128];
            let mut choose_comp: *mut choose_compressor = lparam as *mut choose_compressor;

            SetWindowLongPtrW(hdlg, DWLP_USER as INT, lparam as LONG_PTR);

            /* FIXME */
            (*choose_comp).flags &= !(ICMF_CHOOSE_DATARATE | ICMF_CHOOSE_KEYFRAME) as UINT;

            if !(*choose_comp).title.is_null() {
                SetWindowTextA(hdlg, (*choose_comp).title);
            }

            if ((*choose_comp).flags & (ICMF_CHOOSE_DATARATE as UINT)) == 0 {
                ShowWindow(GetDlgItem(hdlg, (IDC_DATARATE_CHECKBOX as i32)), (SW_HIDE as i32));
                ShowWindow(GetDlgItem(hdlg, (IDC_DATARATE as i32)), (SW_HIDE as i32));
                ShowWindow(GetDlgItem(hdlg, (IDC_DATARATE_KB as i32)), (SW_HIDE as i32));
            }

            if ((*choose_comp).flags & (ICMF_CHOOSE_KEYFRAME as UINT)) == 0 {
                ShowWindow(GetDlgItem(hdlg, (IDC_KEYFRAME_CHECKBOX as i32)), (SW_HIDE as i32));
                ShowWindow(GetDlgItem(hdlg, (IDC_KEYFRAME as i32)), (SW_HIDE as i32));
                ShowWindow(GetDlgItem(hdlg, (IDC_KEYFRAME_FRAMES as i32)), (SW_HIDE as i32));
            }

            /* FIXME */
            EnableWindow(GetDlgItem(hdlg, (IDC_QUALITY_SCROLL as i32)), (FALSE) as BOOL);
            EnableWindow(GetDlgItem(hdlg, (IDC_QUALITY_TXT as i32)), (FALSE) as BOOL);

            /*if (!(choose_comp->flags & ICMF_CHOOSE_PREVIEW))
                ShowWindow(GetDlgItem(hdlg, IDC_PREVIEW), SW_HIDE);*/

            LoadStringW(
                MSVFW32_hModule as HINSTANCE,
                IDS_FULLFRAMES as UINT,
                core::ptr::addr_of_mut!(buf) as LPWSTR,
                128 as INT,
            );
            SendDlgItemMessageW(
                hdlg,
                (IDC_COMP_LIST as i32),
                CB_ADDSTRING as UINT,
                0 as WPARAM,
                core::ptr::addr_of_mut!(buf) as *mut WCHAR as LPARAM,
            );

            ic = malloc(core::mem::size_of::<codec_info>() as usize) as *mut codec_info;
            (*ic).icinfo.fccType = streamtypeVIDEO;
            (*ic).icinfo.fccHandler = comptypeDIB;
            (*ic).hic = core::ptr::null_mut();
            SendDlgItemMessageW(
                hdlg,
                (IDC_COMP_LIST as i32),
                CB_SETITEMDATA as UINT,
                0 as WPARAM,
                ic as LPARAM,
            );

            enum_compressors(
                GetDlgItem(hdlg, (IDC_COMP_LIST as i32)),
                core::ptr::addr_of_mut!((*choose_comp).cv),
                ((*choose_comp).flags & (ICMF_CHOOSE_ALLCOMPRESSORS as UINT)) as BOOL,
            );

            SendDlgItemMessageW(
                hdlg,
                (IDC_COMP_LIST as i32),
                CB_SETCURSEL as UINT,
                0 as WPARAM,
                0 as LPARAM,
            );
            SetFocus(GetDlgItem(hdlg, (IDC_COMP_LIST as i32)));

            SetWindowLongPtrW(
                hdlg,
                DWLP_USER as INT,
                choose_comp as ULONG_PTR as LONG_PTR,
            );
        }

        WM_COMMAND => {
            'sw: {
                match LOWORD!(wparam) as UINT {
                    IDC_COMP_LIST => {
                        let mut cur_sel: INT = 0;
                        let mut ic: *mut codec_info = core::ptr::null_mut();
                        let mut can_configure: BOOL = (FALSE) as BOOL;
                        let mut can_about: BOOL = (FALSE) as BOOL;
                        let mut choose_comp: *mut choose_compressor = core::ptr::null_mut();

                        if HIWORD!(wparam) != (CBN_SELCHANGE as u16) && HIWORD!(wparam) != (CBN_SETFOCUS as u16) {
                            break 'sw;
                        }

                        choose_comp = GetWindowLongPtrW(hdlg, DWLP_USER) as *mut choose_compressor;

                        cur_sel = SendMessageW(
                            lparam as HWND,
                            CB_GETCURSEL,
                            0 as WPARAM,
                            0 as LPARAM,
                        ) as INT;

                        ic = SendMessageW(
                            lparam as HWND,
                            CB_GETITEMDATA,
                            cur_sel as WPARAM,
                            0 as LPARAM,
                        ) as *mut codec_info;
                        if !ic.is_null() && !(*ic).hic.is_null() {
                            if ICQueryConfigure!((*ic).hic) == (DRVCNF_OK as i32) {
                                can_configure = (TRUE) as BOOL;
                            }
                            if ICQueryAbout!((*ic).hic) == (DRVCNF_OK as i32) {
                                can_about = (TRUE) as BOOL;
                            }
                        }
                        EnableWindow(GetDlgItem(hdlg, (IDC_CONFIGURE as i32)), can_configure);
                        EnableWindow(GetDlgItem(hdlg, (IDC_ABOUT as i32)), can_about);

                        if ((*choose_comp).flags & (ICMF_CHOOSE_DATARATE as UINT)) != 0 {
                            /* FIXME */
                        }
                        if ((*choose_comp).flags & (ICMF_CHOOSE_KEYFRAME as UINT)) != 0 {
                            /* FIXME */
                        }

                        break 'sw;
                    }

                    IDC_CONFIGURE | IDC_ABOUT => {
                        let list: HWND = GetDlgItem(hdlg, (IDC_COMP_LIST as i32));
                        let mut cur_sel: INT = 0;
                        let mut ic: *mut codec_info = core::ptr::null_mut();

                        if HIWORD!(wparam) != (BN_CLICKED as u16) {
                            break 'sw;
                        }

                        cur_sel = SendMessageW(
                            list,
                            CB_GETCURSEL,
                            0 as WPARAM,
                            0 as LPARAM,
                        ) as INT;

                        ic = SendMessageW(
                            list,
                            CB_GETITEMDATA,
                            cur_sel as WPARAM,
                            0 as LPARAM,
                        ) as *mut codec_info;
                        if !ic.is_null() && !(*ic).hic.is_null() {
                            if LOWORD!(wparam) == (IDC_CONFIGURE as u16) {
                                ICConfigure!((*ic).hic, hdlg);
                            } else {
                                ICAbout!((*ic).hic, hdlg);
                            }
                        }

                        break 'sw;
                    }

                    IDOK => {
                        let list: HWND = GetDlgItem(hdlg, (IDC_COMP_LIST as i32));
                        let mut cur_sel: INT = 0;
                        let mut ic: *mut codec_info = core::ptr::null_mut();

                        if HIWORD!(wparam) != (BN_CLICKED as u16) {
                            break 'sw;
                        }

                        cur_sel = SendMessageW(
                            list,
                            CB_GETCURSEL,
                            0 as WPARAM,
                            0 as LPARAM,
                        ) as INT;
                        ic = SendMessageW(
                            list,
                            CB_GETITEMDATA,
                            cur_sel as WPARAM,
                            0 as LPARAM,
                        ) as *mut codec_info;
                        if !ic.is_null() {
                            let choose_comp: *mut choose_compressor =
                                GetWindowLongPtrW(hdlg, DWLP_USER) as *mut choose_compressor;

                            (*choose_comp).cv.hic = (*ic).hic;
                            (*choose_comp).cv.fccType = (*ic).icinfo.fccType;
                            (*choose_comp).cv.fccHandler = (*ic).icinfo.fccHandler;
                            /* FIXME: fill everything else */

                            /* prevent closing the codec handle below */
                            (*ic).hic = core::ptr::null_mut();
                        }
                        /* fall through */
                    }

                    IDCANCEL => {}

                    _ => break 'sw,
                }

                /* body of case COMMENT_TOKEN_ECHO____ (reached by fall-through or directly) */
                {
                    let list: HWND = GetDlgItem(hdlg, (IDC_COMP_LIST as i32));
                    let mut idx: INT = 0;

                    if HIWORD!(wparam) != (BN_CLICKED as u16) {
                        break 'sw;
                    }

                    while 1 != 0 {
                        let mut ic: *mut codec_info = core::ptr::null_mut();

                        let fresh22 = idx;
                        idx = idx + 1;
                        ic = SendMessageW(
                            list,
                            CB_GETITEMDATA,
                            fresh22 as WPARAM,
                            0 as LPARAM,
                        ) as *mut codec_info;

                        if ic.is_null() || ic as LONG_PTR == CB_ERR as LONG_PTR {
                            break;
                        }

                        if !(*ic).hic.is_null() {
                            ICClose((*ic).hic);
                        }
                        free(ic as *mut core::ffi::c_void);
                    }

                    EndDialog(
                        hdlg,
                        ((LOWORD!(wparam) == (IDOK as u16)) as INT_PTR),
                    );
                }
            }
        }

        _ => {}
    }

    return FALSE as INT_PTR;
}

#[no_mangle]
pub unsafe extern "system" fn ICCompressorChoose(
    hwnd: HWND,
    uiFlags: UINT,
    pvIn: LPVOID,
    lpData: LPVOID,
    pc: PCOMPVARS,
    lpszTitle: LPSTR,
) -> BOOL {
    let mut choose_comp: choose_compressor = choose_compressor {
        flags: 0,
        title: ::core::ptr::null::<CHAR>(),
        cv: COMPVARS {
            cbSize: 0,
            dwFlags: 0,
            hic: ::core::ptr::null_mut::<HIC__>(),
            fccType: 0,
            fccHandler: 0,
            lpbiIn: ::core::ptr::null_mut::<tagBITMAPINFO>(),
            lpbiOut: ::core::ptr::null_mut::<tagBITMAPINFO>(),
            lpBitsOut: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            lpBitsPrev: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            lFrame: 0,
            lKey: 0,
            lDataRate: 0,
            lQ: 0,
            lKeyCount: 0,
            lpState: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            cbState: 0,
        },
    };
    let mut ret: BOOL = 0;
    WINE_TRACE!("(%p,%08x,%p,%p,%p,%s)\n", hwnd, uiFlags, pvIn, lpData, pc, lpszTitle);
    if pc.is_null() || (*pc).cbSize as usize != core::mem::size_of::<COMPVARS>() as usize {
        return (FALSE) as BOOL;
    }
    if (*pc).dwFlags & ICMF_COMPVARS_VALID as DWORD == 0 {
        (*pc).dwFlags = 0 as DWORD;
        (*pc).fccHandler = 0 as DWORD;
        (*pc).fccType = (*pc).fccHandler;
        (*pc).hic = core::ptr::null_mut::<HIC__>();
        (*pc).lpbiIn = core::ptr::null_mut::<tagBITMAPINFO>();
        (*pc).lpbiOut = core::ptr::null_mut::<tagBITMAPINFO>();
        (*pc).lpState = NULL as LPVOID;
        (*pc).lpBitsPrev = (*pc).lpState;
        (*pc).lpBitsOut = (*pc).lpBitsPrev;
        (*pc).lQ = ICQUALITY_DEFAULT as LONG;
        (*pc).lKey = -(1) as LONG;
        (*pc).lDataRate = 300 as LONG; /* kB */
        (*pc).lpState = NULL as LPVOID;
        (*pc).cbState = 0 as LONG;
    }
    if (*pc).fccType == 0 as DWORD {
        (*pc).fccType = ICTYPE_VIDEO as DWORD;
    }
    choose_comp.cv = *pc as COMPVARS;
    choose_comp.flags = uiFlags;
    choose_comp.title = lpszTitle as LPCSTR;
    ret = DialogBoxParamW(
        MSVFW32_hModule as HINSTANCE,
        MAKEINTRESOURCEW!(ICM_CHOOSE_COMPRESSOR) as LPCWSTR,
        hwnd,
        Some(
            icm_choose_compressor_dlgproc,
        ),
        core::ptr::addr_of_mut!(choose_comp) as LPARAM,
    ) as BOOL;
    if ret != 0 {
        *pc = choose_comp.cv as COMPVARS;
        (*pc).dwFlags |= ICMF_COMPVARS_VALID as DWORD;
    }
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ICCompressorFree(pc: PCOMPVARS) {
    if !pc.is_null() && (*pc).cbSize as usize == core::mem::size_of::<COMPVARS>() {
        if !(*pc).hic.is_null() {
            ICClose((*pc).hic);
            (*pc).hic = core::ptr::null_mut();
        }
        free((*pc).lpbiIn as *mut core::ffi::c_void);
        (*pc).lpbiIn = core::ptr::null_mut();
        free((*pc).lpBitsOut as *mut core::ffi::c_void);
        (*pc).lpBitsOut = core::ptr::null_mut();
        free((*pc).lpBitsPrev as *mut core::ffi::c_void);
        (*pc).lpBitsPrev = core::ptr::null_mut();
        free((*pc).lpState as *mut core::ffi::c_void);
        (*pc).lpState = core::ptr::null_mut();
        (*pc).dwFlags = 0;
    }
}

#[no_mangle]
pub unsafe extern "system" fn ICSendMessage(hic: HIC, msg: UINT, lParam1: DWORD_PTR, lParam2: DWORD_PTR) -> LRESULT {
    let whic: *mut WINE_HIC = MSVIDEO_GetHicPtr(hic);

    if whic.is_null() {
        return ICERR_BADHANDLE as LRESULT;
    }
    return MSVIDEO_SendMessage(whic, msg, lParam1, lParam2);
}

#[no_mangle]
pub unsafe extern "C" fn ICDrawBegin(
    hic: HIC,
    dwFlags: DWORD,
    hpal: HPALETTE,
    hwnd: HWND,
    hdc: HDC,
    xDst: INT,
    yDst: INT,
    dxDst: INT,
    dyDst: INT,
    lpbi: LPBITMAPINFOHEADER,
    xSrc: INT,
    ySrc: INT,
    dxSrc: INT,
    dySrc: INT,
    dwRate: DWORD,
    dwScale: DWORD,
) -> DWORD {
    let mut icdb: ICDRAWBEGIN = core::mem::zeroed();

    icdb.dwFlags = dwFlags;
    icdb.hpal = hpal;
    icdb.hwnd = hwnd;
    icdb.hdc = hdc;
    icdb.xDst = xDst;
    icdb.yDst = yDst;
    icdb.dxDst = dxDst;
    icdb.dyDst = dyDst;
    icdb.lpbi = lpbi;
    icdb.xSrc = xSrc;
    icdb.ySrc = ySrc;
    icdb.dxSrc = dxSrc;
    icdb.dySrc = dySrc;
    icdb.dwRate = dwRate;
    icdb.dwScale = dwScale;
    return ICSendMessage(
        hic,
        ICM_DRAW_BEGIN as UINT,
        core::ptr::addr_of_mut!(icdb) as DWORD_PTR,
        core::mem::size_of::<ICDRAWBEGIN>() as DWORD_PTR,
    ) as DWORD;
}

#[no_mangle]
pub unsafe extern "C" fn ICDraw(
    hic: HIC,
    dwFlags: DWORD,
    lpFormat: LPVOID,
    lpData: LPVOID,
    cbData: DWORD,
    lTime: LONG,
) -> DWORD {
    let mut icd: ICDRAW = core::mem::zeroed();
    WINE_TRACE!("(%p,%ld,%p,%p,%ld,%ld)\n", hic, dwFlags, lpFormat, lpData, cbData, lTime);
    icd.dwFlags = dwFlags;
    icd.lpFormat = lpFormat;
    icd.lpData = lpData;
    icd.cbData = cbData;
    icd.lTime = lTime;

    return ICSendMessage(
        hic,
        ICM_DRAW as UINT,
        core::ptr::addr_of_mut!(icd) as DWORD_PTR,
        core::mem::size_of::<ICDRAW>() as DWORD_PTR,
    ) as DWORD;
}

#[no_mangle]
pub unsafe extern "system" fn ICClose(hic: HIC) -> LRESULT {
    let whic: *mut WINE_HIC = MSVIDEO_GetHicPtr(hic);
    let mut p: *mut *mut WINE_HIC;

    if whic.is_null() {
        return (ICERR_BADHANDLE) as LRESULT;
    }

    if (*whic).driverproc.is_some() {
        MSVIDEO_SendMessage(whic, DRV_CLOSE, 0, 0);
        MSVIDEO_SendMessage(whic, DRV_DISABLE, 0, 0);
        MSVIDEO_SendMessage(whic, DRV_FREE, 0, 0);
    } else {
        CloseDriver((*whic).hdrv, 0, 0);
    }

    /* remove whic from list */
    p = core::ptr::addr_of_mut!(MSVIDEO_FirstHic);
    while !(*p).is_null() {
        if *p == whic {
            *p = (*whic).next as *mut WINE_HIC;
            break;
        } else {
            p = core::ptr::addr_of_mut!((**p).next) as *mut *mut WINE_HIC;
        }
    }

    free(whic as *mut core::ffi::c_void);
    return 0;
}

#[no_mangle]
pub unsafe extern "system" fn ICImageCompress(
    hic: HIC,
    uiFlags: UINT,
    lpbiIn: LPBITMAPINFO,
    lpBits: LPVOID,
    lpbiOut: LPBITMAPINFO,
    lQuality: LONG,
    plSize: *mut LONG,
) -> HANDLE {
    // FIXME("(%p,%08x,%p,%p,%p,%ld,%p)\n", hic, uiFlags, lpbiIn, lpBits, lpbiOut, lQuality, plSize);
    NULL
}

#[no_mangle]
pub unsafe extern "system" fn ICImageDecompress(
    mut hic: HIC,
    uiFlags: UINT,
    mut lpbiIn: LPBITMAPINFO,
    lpBits: LPVOID,
    mut lpbiOut: LPBITMAPINFO,
) -> HANDLE {
    let mut hMem: HGLOBAL = core::ptr::null_mut();
    let mut pMem: *mut BYTE = core::ptr::null_mut();
    let mut bReleaseIC: BOOL = (FALSE) as BOOL;
    let mut pHdr: *mut BYTE = core::ptr::null_mut();
    let mut cbHdr: ULONG = 0;
    let mut bSucceeded: BOOL = (FALSE) as BOOL;
    let mut bInDecompress: BOOL = (FALSE) as BOOL;
    let mut biSizeImage: DWORD;

    'err: {
        if hic.is_null() {
            hic = ICDecompressOpen!(
                ICTYPE_VIDEO,
                0,
                core::ptr::addr_of_mut!((*lpbiIn).bmiHeader),
                if !lpbiOut.is_null() {
                    core::ptr::addr_of_mut!((*lpbiOut).bmiHeader)
                } else {
                    core::ptr::null_mut()
                },
            );
            if hic.is_null() {
                WARN!("no handler\n");
                break 'err;
            }
            bReleaseIC = (TRUE) as BOOL;
        }
        if uiFlags != 0 {
            break 'err;
        }
        if lpbiIn.is_null() || lpBits.is_null() {
            WARN!("invalid argument\n");
            break 'err;
        }

        if !lpbiOut.is_null() {
            if (*lpbiOut).bmiHeader.biSize as usize
                != core::mem::size_of::<BITMAPINFOHEADER>()
            {
                break 'err;
            }
            cbHdr = core::mem::size_of::<BITMAPINFOHEADER>() as ULONG;
            if (*lpbiOut).bmiHeader.biCompression == 3 {
                cbHdr += (core::mem::size_of::<DWORD>() * (3) as usize) as ULONG;
            } else if (*lpbiOut).bmiHeader.biBitCount <= 8 {
                if (*lpbiOut).bmiHeader.biClrUsed == 0 {
                    cbHdr += (core::mem::size_of::<RGBQUAD>()
                        * ((1) << (*lpbiOut).bmiHeader.biBitCount) as usize)
                        as ULONG;
                } else {
                    cbHdr += (core::mem::size_of::<RGBQUAD>()
                        * (*lpbiOut).bmiHeader.biClrUsed as usize) as ULONG;
                }
            }
        } else {
            cbHdr = ICDecompressGetFormatSize!(hic, lpbiIn) as ULONG;
            if (cbHdr as usize) < core::mem::size_of::<BITMAPINFOHEADER>() {
                break 'err;
            }
            pHdr = calloc(
                1,
                (cbHdr as usize)
                    .wrapping_add(core::mem::size_of::<RGBQUAD>() * (256) as usize),
            ) as *mut BYTE;
            if pHdr.is_null() {
                break 'err;
            }
            if ICDecompressGetFormat!(hic, lpbiIn, pHdr as LPVOID) != (ICERR_OK as i32) {
                break 'err;
            }
            lpbiOut = pHdr as *mut BITMAPINFO as LPBITMAPINFO;
            if (*lpbiOut).bmiHeader.biBitCount <= 8
                && ICDecompressGetPalette!(hic, lpbiIn, lpbiOut) != ICERR_OK as LRESULT
                && (*lpbiIn).bmiHeader.biBitCount == (*lpbiOut).bmiHeader.biBitCount
            {
                if (*lpbiIn).bmiHeader.biClrUsed == 0 {
                    memcpy(
                        core::ptr::addr_of_mut!((*lpbiOut).bmiColors) as *mut core::ffi::c_void,
                        core::ptr::addr_of!((*lpbiIn).bmiColors) as *const core::ffi::c_void,
                        core::mem::size_of::<RGBQUAD>()
                            * ((1) << (*lpbiOut).bmiHeader.biBitCount) as usize,
                    );
                } else {
                    memcpy(
                        core::ptr::addr_of_mut!((*lpbiOut).bmiColors) as *mut core::ffi::c_void,
                        core::ptr::addr_of!((*lpbiIn).bmiColors) as *const core::ffi::c_void,
                        core::mem::size_of::<RGBQUAD>() * (*lpbiIn).bmiHeader.biClrUsed as usize,
                    );
                }
            }
            if (*lpbiOut).bmiHeader.biBitCount <= 8
                && (*lpbiOut).bmiHeader.biClrUsed == 0
            {
                (*lpbiOut).bmiHeader.biClrUsed = (1) << (*lpbiOut).bmiHeader.biBitCount;
            }

            (*lpbiOut).bmiHeader.biSize = core::mem::size_of::<BITMAPINFOHEADER>() as DWORD;
            cbHdr = (core::mem::size_of::<BITMAPINFOHEADER>()
                + core::mem::size_of::<RGBQUAD>() * (*lpbiOut).bmiHeader.biClrUsed as usize)
                as ULONG;
        }

        biSizeImage = (*lpbiOut).bmiHeader.biSizeImage;
        if biSizeImage == 0 {
            biSizeImage = get_size_image(
                (*lpbiOut).bmiHeader.biWidth,
                (*lpbiOut).bmiHeader.biHeight,
                (*lpbiOut).bmiHeader.biBitCount,
            );
        }

        if ICDecompressBegin!(hic, lpbiIn, lpbiOut) != ICERR_OK as LRESULT {
            break 'err;
        }
        bInDecompress = (TRUE) as BOOL;

        hMem = GlobalAlloc(
            (GMEM_MOVEABLE | GMEM_ZEROINIT) as UINT,
            (cbHdr as DWORD).wrapping_add(biSizeImage) as SIZE_T,
        );
        if hMem.is_null() {
            WARN!("out of memory\n");
            break 'err;
        }
        pMem = GlobalLock(hMem) as *mut BYTE;
        if pMem.is_null() {
            break 'err;
        }
        memcpy(
            pMem as *mut core::ffi::c_void,
            lpbiOut as *const core::ffi::c_void,
            cbHdr as usize,
        );

        if ICDecompress(
            hic,
            0,
            core::ptr::addr_of_mut!((*lpbiIn).bmiHeader),
            lpBits,
            core::ptr::addr_of_mut!((*lpbiOut).bmiHeader),
            pMem.add(cbHdr as usize) as LPVOID,
        ) != ICERR_OK
        {
            break 'err;
        }

        bSucceeded = (TRUE) as BOOL;
    }
    if bInDecompress != 0 {
        ICDecompressEnd!(hic);
    }
    if bReleaseIC != 0 {
        ICClose(hic);
    }
    free(pHdr as *mut core::ffi::c_void);
    if !pMem.is_null() {
        GlobalUnlock(hMem);
    }
    if bSucceeded == 0 && !hMem.is_null() {
        GlobalFree(hMem);
        hMem = core::ptr::null_mut();
    }

    return hMem as HANDLE;
}

#[no_mangle]
pub unsafe extern "system" fn ICSeqCompressFrame(pc: PCOMPVARS, uiFlags: UINT, lpBits: LPVOID, pfKey: *mut BOOL, plSize: *mut LONG) -> LPVOID {
    let icComp: *mut ICCOMPRESS = (*pc).lpState as *mut ICCOMPRESS;
    let mut ret: DWORD;

    if (*pc).cbState as usize != core::mem::size_of::<ICCOMPRESS>() {
        ERR!("Invalid cbState %li\n", (*pc).cbState);
        return core::ptr::null_mut();
    }

    let fresh23 = (*pc).lKeyCount;
    (*pc).lKeyCount = fresh23 + 1;
    if fresh23 == 0 {
        (*icComp).dwFlags = ICCOMPRESS_KEYFRAME as DWORD;
    } else {
        if (*pc).lKey != 0 && (*pc).lKeyCount == (*pc).lKey - 1 {
            /* No key frames if pc->lKey == 0 */
            (*pc).lKeyCount = 0 as LONG;
        }
        (*icComp).dwFlags = 0 as DWORD;
    }

    (*icComp).lpInput = lpBits;
    let fresh24 = (*pc).lFrame;
    (*pc).lFrame = fresh24 + 1;
    (*icComp).lFrameNum = fresh24;
    (*icComp).lpOutput = (*pc).lpBitsOut;
    (*icComp).lpPrev = (*pc).lpBitsPrev;
    ret = ICSendMessage(
        (*pc).hic,
        ICM_COMPRESS as UINT,
        icComp as DWORD_PTR,
        core::mem::size_of::<ICCOMPRESS>() as DWORD_PTR,
    ) as DWORD;

    if ret == ICERR_OK as DWORD {
        let mut oldprev: LPVOID = core::ptr::null_mut();
        let mut oldout: LPVOID = core::ptr::null_mut();

        if ((*icComp).dwFlags & AVIIF_KEYFRAME as DWORD) != 0 {
            (*pc).lKeyCount = 1 as LONG;
            *pfKey = TRUE as BOOL;
        } else {
            *pfKey = FALSE as BOOL;
        }

        *plSize = (*(*icComp).lpbiOutput).biSizeImage as LONG;

        /* We shift Prev and Out, so we don't have to allocate and release memory */
        oldprev = (*pc).lpBitsPrev;
        oldout = (*pc).lpBitsOut;
        (*pc).lpBitsPrev = oldout;
        (*pc).lpBitsOut = oldprev;

        return (*icComp).lpOutput;
    }
    core::ptr::null_mut()
}

unsafe extern "C" fn clear_compvars(pc: PCOMPVARS) {
    free((*pc).lpbiIn as *mut core::ffi::c_void);
    free((*pc).lpBitsPrev as *mut core::ffi::c_void);
    free((*pc).lpBitsOut as *mut core::ffi::c_void);
    free((*pc).lpState as *mut core::ffi::c_void);
    (*pc).lpbiIn = core::ptr::null_mut();
    (*pc).lpBitsPrev = core::ptr::null_mut();
    (*pc).lpBitsOut = core::ptr::null_mut();
    (*pc).lpState = core::ptr::null_mut();
    if (*pc).dwFlags & 0x80000000 != 0 {
        free((*pc).lpbiOut as *mut core::ffi::c_void);
        (*pc).lpbiOut = core::ptr::null_mut();
        (*pc).dwFlags &= !0x80000000;
    }
}

#[no_mangle]
pub unsafe extern "system" fn ICSeqCompressFrameEnd(pc: PCOMPVARS) {
    ICSendMessage((*pc).hic, ICM_COMPRESS_END, 0, 0);
    clear_compvars(pc);
}

unsafe extern "C" fn copy_bitmapinfo(src: *const BITMAPINFO) -> *mut BITMAPINFO {
    let mut num_colors: ::core::ffi::c_int;
    let mut size: ::core::ffi::c_uint;
    let mut dst: *mut BITMAPINFO;

    if (*src).bmiHeader.biClrUsed != 0 {
        num_colors = min!((*src).bmiHeader.biClrUsed, 256 as DWORD) as ::core::ffi::c_int;
    } else {
        num_colors = if (*src).bmiHeader.biBitCount as ::core::ffi::c_int > 8 as ::core::ffi::c_int {
            0 as ::core::ffi::c_int
        } else {
            (1 as ::core::ffi::c_int) << ((*src).bmiHeader.biBitCount as ::core::ffi::c_int)
        };
    }

    size = (core::mem::offset_of!(BITMAPINFO, bmiColors) as usize
        + (num_colors as usize) * core::mem::size_of::<RGBQUAD>()) as ::core::ffi::c_uint;
    if (*src).bmiHeader.biCompression == BI_BITFIELDS as DWORD {
        size = size.wrapping_add(
            (3 as ::core::ffi::c_uint)
                .wrapping_mul(core::mem::size_of::<DWORD>() as ::core::ffi::c_uint),
        );
    }

    dst = malloc(size as usize) as *mut BITMAPINFO;
    if dst.is_null() {
        return core::ptr::null_mut();
    }

    memcpy(
        dst as *mut ::core::ffi::c_void,
        src as *const ::core::ffi::c_void,
        size as usize,
    );
    return dst;
}

#[no_mangle]
pub unsafe extern "system" fn ICSeqCompressFrameStart(pc: PCOMPVARS, lpbiIn: LPBITMAPINFO) -> BOOL {
    let mut ret: DWORD = 0;
    let mut icComp: *mut ICCOMPRESS = core::ptr::null_mut();

    'error: {
        (*pc).lpbiIn = copy_bitmapinfo(lpbiIn as *const BITMAPINFO) as LPBITMAPINFO;
        if (*pc).lpbiIn.is_null() {
            return (FALSE) as BOOL;
        }

        (*pc).lpState = malloc(
            (core::mem::size_of::<ICCOMPRESS>()
                + core::mem::size_of::<DWORD>()
                + core::mem::size_of::<DWORD>()) as size_t,
        ) as LPVOID;
        if (*pc).lpState.is_null() {
            break 'error;
        }

        (*pc).cbState = core::mem::size_of::<ICCOMPRESS>() as LONG;

        if (*pc).lpbiOut.is_null() {
            /* Ask compressor for needed header size */
            let size: ::core::ffi::c_int = ICSendMessage(
                (*pc).hic,
                ICM_COMPRESS_GET_FORMAT as UINT,
                (*pc).lpbiIn as DWORD_PTR,
                0 as DWORD_PTR,
            ) as ::core::ffi::c_int;
            if size <= 0 as ::core::ffi::c_int {
                break 'error;
            }

            (*pc).lpbiOut = calloc(
                1 as size_t,
                size as size_t,
            ) as LPBITMAPINFO;
            if (*pc).lpbiOut.is_null() {
                break 'error;
            }
            /* Flag to show that we allocated lpbiOut for proper cleanup */
            (*pc).dwFlags |= 0x80000000 as DWORD;

            ret = ICSendMessage(
                (*pc).hic,
                ICM_COMPRESS_GET_FORMAT as UINT,
                (*pc).lpbiIn as DWORD_PTR,
                (*pc).lpbiOut as DWORD_PTR,
            ) as DWORD;
            if ret != ICERR_OK as DWORD {
                ERR!("Could not get output format from compressor\n");
                break 'error;
            }
            if (*(*pc).lpbiOut).bmiHeader.biSizeImage == 0 {
                /* If we can't know the output frame size for sure at least allocate
                 * the same size of the input frame and also at least 8Kb to be sure
                 * that poor compressors will have enough memory to work if the input
                 * frame is too small.
                 */
                (*(*pc).lpbiOut).bmiHeader.biSizeImage = max!(
                    8192 as DWORD,
                    (*(*pc).lpbiIn).bmiHeader.biSizeImage,
                );
                ERR!("Bad codec! Invalid output frame size, guessing from input\n");
            }
        }

        TRACE!(
            "Input: %lux%lu, fcc %s, bpp %u, size %lu\n",
            (*(*pc).lpbiIn).bmiHeader.biWidth,
            (*(*pc).lpbiIn).bmiHeader.biHeight,
            debugstr_fourcc((*(*pc).lpbiIn).bmiHeader.biCompression as ::core::ffi::c_uint),
            (*(*pc).lpbiIn).bmiHeader.biBitCount as ::core::ffi::c_int,
            (*(*pc).lpbiIn).bmiHeader.biSizeImage,
        );
        TRACE!(
            "Output: %lux%lu, fcc %s, bpp %u, size %lu\n",
            (*(*pc).lpbiOut).bmiHeader.biWidth,
            (*(*pc).lpbiOut).bmiHeader.biHeight,
            debugstr_fourcc((*(*pc).lpbiOut).bmiHeader.biCompression as ::core::ffi::c_uint),
            (*(*pc).lpbiOut).bmiHeader.biBitCount as ::core::ffi::c_int,
            (*(*pc).lpbiOut).bmiHeader.biSizeImage,
        );

        /* Buffer for compressed frame data */
        (*pc).lpBitsOut = malloc(
            (*(*pc).lpbiOut).bmiHeader.biSizeImage as size_t,
        ) as LPVOID;
        if (*pc).lpBitsOut.is_null() {
            break 'error;
        }

        /* Buffer for previous compressed frame data */
        (*pc).lpBitsPrev = malloc(
            (*(*pc).lpbiOut).bmiHeader.biSizeImage as size_t,
        ) as LPVOID;
        if (*pc).lpBitsPrev.is_null() {
            break 'error;
        }

        TRACE!(
            "Compvars:\n\tsize: %lu\n\tflags: 0x%lx\n\thic: %p\n\ttype: %s\n\thandler: %s\n\tin/out: %p/%p\n\tkey/data/quality: %li/%li/%li\n",
            (*pc).cbSize,
            (*pc).dwFlags,
            (*pc).hic,
            debugstr_fourcc((*pc).fccType as ::core::ffi::c_uint),
            debugstr_fourcc((*pc).fccHandler as ::core::ffi::c_uint),
            (*pc).lpbiIn,
            (*pc).lpbiOut,
            (*pc).lKey,
            (*pc).lDataRate,
            (*pc).lQ,
        );

        ret = ICSendMessage(
            (*pc).hic,
            ICM_COMPRESS_BEGIN as UINT,
            (*pc).lpbiIn as DWORD_PTR,
            (*pc).lpbiOut as DWORD_PTR,
        ) as DWORD;
        if ret == ICERR_OK as DWORD {
            icComp = (*pc).lpState as *mut ICCOMPRESS;
            /* Initialise some variables */
            (*pc).lFrame = 0 as LONG;
            (*pc).lKeyCount = 0 as LONG;

            (*icComp).lpbiOutput = core::ptr::addr_of_mut!((*(*pc).lpbiOut).bmiHeader) as LPBITMAPINFOHEADER;
            (*icComp).lpbiInput = core::ptr::addr_of_mut!((*(*pc).lpbiIn).bmiHeader) as LPBITMAPINFOHEADER;
            (*icComp).lpckid = icComp.offset(1 as isize) as *mut DWORD as LPDWORD;
            *(*icComp).lpckid = 0 as DWORD;
            (*icComp).lpdwFlags = ((icComp.offset(1 as isize)) as *mut ::core::ffi::c_char)
                .offset(core::mem::size_of::<DWORD>() as isize) as *mut DWORD as LPDWORD;
            *(*icComp).lpdwFlags = 0 as DWORD;
            (*icComp).dwFrameSize = 0 as DWORD;
            (*icComp).dwQuality = (*pc).lQ as DWORD;
            (*icComp).lpbiPrev = core::ptr::addr_of_mut!((*(*pc).lpbiIn).bmiHeader) as LPBITMAPINFOHEADER;
            return (TRUE) as BOOL;
        }
    }

    clear_compvars(pc);
    return (FALSE) as BOOL;
}

// Hand-ported: Haiku scrambled the call envelope twice (a call placeholder pasted into the
// fn-pointer type). Semi-stub, as in Wine: resolves comdlg32's Get{Open,Save}FileName{A,W}
// by name and calls it with the caller's OPENFILENAME, without the preview hook.
unsafe fn GetFileNamePreview(lpofn: LPVOID, bSave: BOOL, bUnicode: BOOL) -> BOOL {
    extern "system" {
        fn lstrcpyA(dst: LPSTR, src: LPCSTR) -> LPSTR;
        fn lstrcatA(dst: LPSTR, src: LPCSTR) -> LPSTR;
        fn LoadLibraryA(name: LPCSTR) -> HMODULE;
        fn GetProcAddress(module: HMODULE, name: LPCSTR) -> FARPROC;
        fn FreeLibrary(module: HMODULE) -> BOOL;
    }
    let mut szFunctionName: [CHAR; 20] = [0; 20];
    FIXME!("(%p,%d,%d), semi-stub!\n", lpofn, bSave, bUnicode);
    lstrcpyA(
        szFunctionName.as_mut_ptr(),
        if bSave != 0 { c"GetSaveFileName".as_ptr() } else { c"GetOpenFileName".as_ptr() },
    );
    lstrcatA(
        szFunctionName.as_mut_ptr(),
        if bUnicode != 0 { c"W".as_ptr() } else { c"A".as_ptr() },
    );
    let hComdlg32 = LoadLibraryA(c"COMDLG32.DLL".as_ptr());
    if hComdlg32.is_null() {
        return (FALSE) as BOOL;
    }
    let Some(proc) = GetProcAddress(hComdlg32, szFunctionName.as_ptr()) else {
        FreeLibrary(hComdlg32);
        return (FALSE) as BOOL;
    };
    // stdcall, though the C declares `BOOL (*)(LPVOID)` (cdecl): GetOpenFileNameA and
    // friends are WINAPI, and on i386 the cdecl call only works because of the frame pointer.
    let fnGetFileName: unsafe extern "system" fn(LPVOID) -> BOOL = core::mem::transmute(proc);
    let ret = fnGetFileName(lpofn);
    FreeLibrary(hComdlg32);
    ret
}

#[no_mangle]
pub unsafe extern "system" fn GetOpenFileNamePreviewA(lpofn: LPOPENFILENAMEA) -> BOOL {
    return GetFileNamePreview(lpofn as LPVOID, (FALSE) as BOOL, (FALSE) as BOOL);
}

#[no_mangle]
pub unsafe extern "system" fn GetOpenFileNamePreviewW(lpofn: LPOPENFILENAMEW) -> BOOL {
    return GetFileNamePreview(lpofn as LPVOID, (FALSE) as BOOL, (TRUE) as BOOL);
}

#[no_mangle]
pub unsafe extern "system" fn GetSaveFileNamePreviewA(lpofn: LPOPENFILENAMEA) -> BOOL {
    return GetFileNamePreview(lpofn as LPVOID, (TRUE) as BOOL, (FALSE) as BOOL);
}

#[no_mangle]
pub unsafe extern "system" fn GetSaveFileNamePreviewW(lpofn: LPOPENFILENAMEW) -> BOOL {
    return GetFileNamePreview(lpofn as LPVOID, (TRUE) as BOOL, (TRUE) as BOOL);
}
