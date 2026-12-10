use crate::msacm32::internal::MSACM_GetObj;
use crate::msacm32::internal::MSACM_RegisterAllDrivers;
use crate::msacm32::internal::MSACM_UnregisterAllDrivers;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]
pub static mut MSACM_hInstance32: HINSTANCE =
    ::core::ptr::null::<HINSTANCE__>() as *mut HINSTANCE__;

#[no_mangle]
pub unsafe extern "system" fn DllMain(
    mut hInstDLL: HINSTANCE,
    mut fdwReason: DWORD,
    mut lpvReserved: LPVOID,
) -> BOOL {
    WINE_TRACE!("%p 0x%x %p\n", hInstDLL, fdwReason, lpvReserved);
    match fdwReason {
        DLL_PROCESS_ATTACH => {
            DisableThreadLibraryCalls(hInstDLL as HMODULE);
            MSACM_hHeap = HeapCreate(
                0 as DWORD,
                0x10000 as SIZE_T,
                0 as SIZE_T,
            );
            MSACM_hInstance32 = hInstDLL;
            MSACM_RegisterAllDrivers();
        }
        DLL_PROCESS_DETACH => {
            MSACM_UnregisterAllDrivers();
            if !lpvReserved.is_null() {
                return (TRUE) as BOOL;
            }
            HeapDestroy(MSACM_hHeap);
        }
        _ => {}
    }
    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn acmGetVersion() -> DWORD {
    let mut version: OSVERSIONINFOA = core::mem::zeroed();

    version.dwOSVersionInfoSize = core::mem::size_of::<OSVERSIONINFOA>() as DWORD;
    if GetVersionExA(core::ptr::addr_of_mut!(version)) == 0 {
        return 0x04030000;
    }

    let platform: DWORD = version.dwPlatformId;
    if platform == VER_PLATFORM_WIN32_NT {
        return 0x04000565; /* 4.0.1381 */
    } else if platform == VER_PLATFORM_WIN32s {
        return 0x02010000; /* 2.1 */
    } else if platform == VER_PLATFORM_WIN32_WINDOWS {
        return 0x04030000; /* 4.3.0 */
    } else {
        FIXME!("%x not supported\n", version.dwPlatformId);
        /* fall through */
        return 0x04030000; /* 4.3.0 */
    }
}

#[no_mangle]
pub unsafe extern "system" fn acmMetrics(mut hao: HACMOBJ, mut uMetric: UINT, mut pMetric: LPVOID) -> MMRESULT {
    let mut pao: PWINE_ACMOBJ = MSACM_GetObj(hao, WINE_ACMOBJ_DONTCARE);
    let mut bLocal: BOOL = (TRUE) as BOOL;
    let mut padid: PWINE_ACMDRIVERID = core::ptr::null_mut();
    let mut val: DWORD = 0;
    let mut i: u32 = 0;
    let mut mmr: MMRESULT = MMSYSERR_NOERROR;
    let mut group: u32 = 0;

    match uMetric {
        ACM_METRIC_COUNT_DRIVERS => {
            bLocal = (FALSE) as BOOL;
            group = 1;
        }
        ACM_METRIC_COUNT_LOCAL_DRIVERS => {
            group = 1;
        }
        ACM_METRIC_COUNT_CODECS => {
            bLocal = (FALSE) as BOOL;
            group = 2;
        }
        ACM_METRIC_COUNT_LOCAL_CODECS => {
            group = 2;
        }
        ACM_METRIC_COUNT_CONVERTERS => {
            bLocal = (FALSE) as BOOL;
            group = 3;
        }
        ACM_METRIC_COUNT_LOCAL_CONVERTERS => {
            group = 3;
        }
        ACM_METRIC_COUNT_FILTERS => {
            bLocal = (FALSE) as BOOL;
            group = 4;
        }
        ACM_METRIC_COUNT_LOCAL_FILTERS => {
            group = 4;
        }
        ACM_METRIC_COUNT_DISABLED => {
            bLocal = (FALSE) as BOOL;
            group = 5;
        }
        ACM_METRIC_COUNT_LOCAL_DISABLED => {
            group = 5;
        }
        ACM_METRIC_MAX_SIZE_FORMAT => {
            if hao.is_null() {
                padid = MSACM_pFirstACMDriverID;
                while !padid.is_null() {
                    if ((*padid).fdwSupport & ACMDRIVERDETAILS_SUPPORTF_DISABLED) == 0 {
                        i = 0 as u32;
                        while (i as DWORD) < (*padid).cFormatTags {
                            if val < (*(*padid).aFormatTag.offset(i as isize)).cbwfx {
                                val = (*(*padid).aFormatTag.offset(i as isize)).cbwfx;
                            }
                            i = i.wrapping_add(1);
                        }
                    }
                    padid = (*padid).pNextACMDriverID;
                }
            } else if !pao.is_null() {
                match (*pao).dwType {
                    WINE_ACMOBJ_DRIVER | WINE_ACMOBJ_DRIVERID => {
                        padid = (*pao).pACMDriverID;
                    }
                    _ => return MMSYSERR_INVALHANDLE as MMRESULT,
                }
                if ((*padid).fdwSupport & ACMDRIVERDETAILS_SUPPORTF_DISABLED) == 0 {
                    i = 0 as u32;
                    while (i as DWORD) < (*padid).cFormatTags {
                        if val < (*(*padid).aFormatTag.offset(i as isize)).cbwfx {
                            val = (*(*padid).aFormatTag.offset(i as isize)).cbwfx;
                        }
                        i = i.wrapping_add(1);
                    }
                }
            } else {
                return MMSYSERR_INVALHANDLE as MMRESULT;
            }
            if pMetric.is_null() {
                return MMSYSERR_INVALPARAM as MMRESULT;
            }
            *(pMetric as LPDWORD) = val;
        }
        ACM_METRIC_COUNT_HARDWARE => {
            if !hao.is_null() {
                return MMSYSERR_INVALHANDLE as MMRESULT;
            }
            if pMetric.is_null() {
                return MMSYSERR_INVALPARAM as MMRESULT;
            }
            *(pMetric as LPDWORD) = 0 as DWORD;
            FIXME!("ACM_METRIC_COUNT_HARDWARE not implemented\n");
        }
        ACM_METRIC_DRIVER_PRIORITY => {
            /* Return current list position of driver */
            if hao.is_null() {
                return MMSYSERR_INVALHANDLE as MMRESULT;
            }
            mmr = MMSYSERR_INVALHANDLE as MMRESULT;
            i = 1 as u32;
            padid = MSACM_pFirstACMDriverID;
            while !padid.is_null() {
                if padid == hao as PWINE_ACMDRIVERID {
                    if !pMetric.is_null() {
                        *(pMetric as LPDWORD) = i as DWORD;
                        mmr = MMSYSERR_NOERROR as MMRESULT;
                    } else {
                        mmr = MMSYSERR_INVALPARAM as MMRESULT;
                    }
                    break;
                }
                i = i.wrapping_add(1);
                padid = (*padid).pNextACMDriverID;
            }
        }
        ACM_METRIC_DRIVER_SUPPORT => {
            /* Return fdwSupport for driver */
            if hao.is_null() {
                return MMSYSERR_INVALHANDLE as MMRESULT;
            }
            mmr = MMSYSERR_INVALHANDLE as MMRESULT;
            padid = MSACM_pFirstACMDriverID;
            while !padid.is_null() {
                if padid == hao as PWINE_ACMDRIVERID {
                    if !pMetric.is_null() {
                        *(pMetric as LPDWORD) = (*padid).fdwSupport;
                        mmr = MMSYSERR_NOERROR as MMRESULT;
                    } else {
                        mmr = MMSYSERR_INVALPARAM as MMRESULT;
                    }
                    break;
                }
                padid = (*padid).pNextACMDriverID;
            }
        }
        ACM_METRIC_HARDWARE_WAVE_INPUT | ACM_METRIC_HARDWARE_WAVE_OUTPUT | ACM_METRIC_MAX_SIZE_FILTER | _ => {
            FIXME!("(%p, %d, %p): stub\n", hao, uMetric, pMetric);
            mmr = MMSYSERR_NOTSUPPORTED as MMRESULT;
        }
    }

    match group {
        // C: `if (hao) return MMSYSERR_INVALHANDLE;` -- a count takes no handle. The
        // translation tested `hao.is_null()` in all five groups; Wine's msacm suite
        // (acmMetrics, msacm.c:784-802) failed 40 checks on it.
        1 => {
            if !hao.is_null() {
                return MMSYSERR_INVALHANDLE as MMRESULT;
            }
            if pMetric.is_null() {
                return MMSYSERR_INVALPARAM as MMRESULT;
            }
            padid = MSACM_pFirstACMDriverID;
            while !padid.is_null() {
                if ((*padid).fdwSupport & ACMDRIVERDETAILS_SUPPORTF_DISABLED) == 0
                    && (bLocal == 0
                        || (*padid).fdwSupport & ACMDRIVERDETAILS_SUPPORTF_LOCAL as DWORD != 0)
                {
                    val = val.wrapping_add(1);
                }
                padid = (*padid).pNextACMDriverID;
            }
            *(pMetric as LPDWORD) = val;
        }
        2 => {
            if !hao.is_null() {
                return MMSYSERR_INVALHANDLE as MMRESULT;
            }
            if pMetric.is_null() {
                return MMSYSERR_INVALPARAM as MMRESULT;
            }
            padid = MSACM_pFirstACMDriverID;
            while !padid.is_null() {
                if ((*padid).fdwSupport & ACMDRIVERDETAILS_SUPPORTF_DISABLED) == 0
                    && (*padid).fdwSupport & ACMDRIVERDETAILS_SUPPORTF_CODEC as DWORD != 0
                    && (bLocal == 0
                        || (*padid).fdwSupport & ACMDRIVERDETAILS_SUPPORTF_LOCAL as DWORD != 0)
                {
                    val = val.wrapping_add(1);
                }
                padid = (*padid).pNextACMDriverID;
            }
            *(pMetric as LPDWORD) = val;
        }
        3 => {
            if !hao.is_null() {
                return MMSYSERR_INVALHANDLE as MMRESULT;
            }
            if pMetric.is_null() {
                return MMSYSERR_INVALPARAM as MMRESULT;
            }
            padid = MSACM_pFirstACMDriverID;
            while !padid.is_null() {
                if ((*padid).fdwSupport & ACMDRIVERDETAILS_SUPPORTF_DISABLED) == 0
                    && (*padid).fdwSupport & ACMDRIVERDETAILS_SUPPORTF_CONVERTER as DWORD != 0
                    && (bLocal == 0
                        || (*padid).fdwSupport & ACMDRIVERDETAILS_SUPPORTF_LOCAL as DWORD != 0)
                {
                    val = val.wrapping_add(1);
                }
                padid = (*padid).pNextACMDriverID;
            }
            *(pMetric as LPDWORD) = val;
        }
        4 => {
            if !hao.is_null() {
                return MMSYSERR_INVALHANDLE as MMRESULT;
            }
            if pMetric.is_null() {
                return MMSYSERR_INVALPARAM as MMRESULT;
            }
            padid = MSACM_pFirstACMDriverID;
            while !padid.is_null() {
                if ((*padid).fdwSupport & ACMDRIVERDETAILS_SUPPORTF_DISABLED) == 0
                    && (*padid).fdwSupport & ACMDRIVERDETAILS_SUPPORTF_FILTER as DWORD != 0
                    && (bLocal == 0
                        || (*padid).fdwSupport & ACMDRIVERDETAILS_SUPPORTF_LOCAL as DWORD != 0)
                {
                    val = val.wrapping_add(1);
                }
                padid = (*padid).pNextACMDriverID;
            }
            *(pMetric as LPDWORD) = val;
        }
        5 => {
            if !hao.is_null() {
                return MMSYSERR_INVALHANDLE as MMRESULT;
            }
            if pMetric.is_null() {
                return MMSYSERR_INVALPARAM as MMRESULT;
            }
            padid = MSACM_pFirstACMDriverID;
            while !padid.is_null() {
                if (*padid).fdwSupport & ACMDRIVERDETAILS_SUPPORTF_DISABLED as DWORD != 0
                    && (bLocal == 0
                        || (*padid).fdwSupport & ACMDRIVERDETAILS_SUPPORTF_LOCAL as DWORD != 0)
                {
                    val = val.wrapping_add(1);
                }
                padid = (*padid).pNextACMDriverID;
            }
            *(pMetric as LPDWORD) = val;
        }
        _ => {}
    }
    return mmr;
}
