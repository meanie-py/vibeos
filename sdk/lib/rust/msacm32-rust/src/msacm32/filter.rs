use crate::msacm32::driver::acmDriverClose;
use crate::msacm32::driver::acmDriverID;
use crate::msacm32::driver::acmDriverOpen;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// NOBITMAP: empty object-like define, no value to emit.
// WINE_DEFAULT_DEBUG_CHANNEL(msacm): debug-channel registration macro, handled by the crate's logging setup.

#[repr(C)]
#[derive(Copy, Clone)]
pub struct MSACM_FilterEnumWtoA_Instance {
    pub pafda: PACMFILTERDETAILSA,
    pub dwInstance: DWORD_PTR,
    pub fnCallback: ACMFILTERENUMCBA,
}
pub type PMSACM_FilterEnumWtoA_Instance = *mut MSACM_FilterEnumWtoA_Instance;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct MSACM_FilterTagEnumWtoA_Instance {
    pub paftda: PACMFILTERTAGDETAILSA,
    pub dwInstance: DWORD_PTR,
    pub fnCallback: ACMFILTERTAGENUMCBA,
}
pub type PMSACM_FilterTagEnumWtoA_Instance = *mut MSACM_FilterTagEnumWtoA_Instance;

#[no_mangle]
pub unsafe extern "system" fn acmFilterChooseA(pafltrc: PACMFILTERCHOOSEA) -> MMRESULT {
    SetLastError(ERROR_CALL_NOT_IMPLEMENTED as DWORD);
    return MMSYSERR_ERROR;
}

#[no_mangle]
pub unsafe extern "system" fn acmFilterChooseW(pafltrc: PACMFILTERCHOOSEW) -> MMRESULT {
    SetLastError(ERROR_CALL_NOT_IMPLEMENTED as DWORD);
    return MMSYSERR_ERROR;
}

#[no_mangle]
pub unsafe extern "system" fn acmFilterDetailsA(had: HACMDRIVER, pafd: PACMFILTERDETAILSA, fdwDetails: DWORD) -> MMRESULT {
    let mut afdw: ACMFILTERDETAILSW = core::mem::zeroed();
    let mut mmr: MMRESULT;

    memset(core::ptr::addr_of_mut!(afdw) as *mut core::ffi::c_void, 0, core::mem::size_of::<ACMFILTERDETAILSW>());
    afdw.cbStruct = core::mem::size_of::<ACMFILTERDETAILSW>() as DWORD;
    afdw.dwFilterIndex = (*pafd).dwFilterIndex;
    afdw.dwFilterTag = (*pafd).dwFilterTag;
    afdw.pwfltr = (*pafd).pwfltr;
    afdw.cbwfltr = (*pafd).cbwfltr;

    mmr = acmFilterDetailsW(had, core::ptr::addr_of_mut!(afdw), fdwDetails);
    if mmr == MMSYSERR_NOERROR {
        (*pafd).dwFilterTag = afdw.dwFilterTag;
        (*pafd).fdwSupport = afdw.fdwSupport;
        WideCharToMultiByte(
            CP_ACP,
            0,
            core::ptr::addr_of_mut!(afdw.szFilter) as *mut WCHAR as LPCWSTR,
            -1,
            core::ptr::addr_of_mut!((*pafd).szFilter) as LPSTR,
            core::mem::size_of::<[CHAR; 128]>() as core::ffi::c_int,
            core::ptr::null::<CHAR>(),
            core::ptr::null_mut::<BOOL>(),
        );
    }
    return mmr;
}

#[no_mangle]
pub unsafe extern "system" fn acmFilterDetailsW(mut had: HACMDRIVER, pafd: PACMFILTERDETAILSW, fdwDetails: DWORD) -> MMRESULT {
    let mut mmr: MMRESULT = 0;
    let mut aftd: ACMFILTERTAGDETAILSA = core::mem::zeroed();

    memset(&raw mut aftd as *mut core::ffi::c_void, 0, core::mem::size_of::<ACMFILTERTAGDETAILSA>());
    aftd.cbStruct = core::mem::size_of::<ACMFILTERTAGDETAILSA>() as DWORD;

    if ((*pafd).cbStruct as usize) < core::mem::size_of::<ACMFILTERDETAILSW>() {
        return MMSYSERR_INVALPARAM;
    }

    match fdwDetails {
        ACM_FILTERDETAILSF_FILTER => {
            if (*pafd).dwFilterTag != (*(*pafd).pwfltr).dwFilterTag {
                mmr = MMSYSERR_INVALPARAM;
                // break
            } else if had.is_null() {
                let mut padid: PWINE_ACMDRIVERID = core::ptr::null_mut();

                mmr = ACMERR_NOTPOSSIBLE;
                padid = MSACM_pFirstACMDriverID;
                while !padid.is_null() {
                    /* should check for codec only */
                    if ((*padid).fdwSupport & ACMDRIVERDETAILS_SUPPORTF_DISABLED) == 0
                        && acmDriverOpen(&raw mut had, padid as HACMDRIVERID, 0) == 0
                    {
                        mmr = MSACM_Message(had, ACMDM_FILTER_DETAILS, pafd as LPARAM, fdwDetails as LPARAM);
                        acmDriverClose(had, 0);
                        if mmr == MMSYSERR_NOERROR {
                            break;
                        }
                    }
                    padid = (*padid).pNextACMDriverID;
                }
            } else {
                mmr = MSACM_Message(had, ACMDM_FILTER_DETAILS, pafd as LPARAM, fdwDetails as LPARAM);
            }
        }
        ACM_FILTERDETAILSF_INDEX => {
            /* should check pafd->dwFilterIndex < aftd->cStandardFilters */
            mmr = MSACM_Message(had, ACMDM_FILTER_DETAILS, pafd as LPARAM, fdwDetails as LPARAM);
        }
        _ => {
            WARN!("Unknown fdwDetails %08x\n", fdwDetails);
            mmr = MMSYSERR_INVALFLAG;
        }
    }

    return mmr;
}

unsafe extern "system" fn MSACM_FilterEnumCallbackWtoA(
    mut hadid: HACMDRIVERID,
    mut pafdw: PACMFILTERDETAILSW,
    mut dwInstance: DWORD_PTR,
    mut fdwSupport: DWORD,
) -> BOOL {
    let mut pafei: *mut MSACM_FilterEnumWtoA_Instance = core::ptr::null_mut();

    pafei = dwInstance as *mut MSACM_FilterEnumWtoA_Instance;

    (*(*pafei).pafda).dwFilterIndex = (*pafdw).dwFilterIndex;
    (*(*pafei).pafda).dwFilterTag = (*pafdw).dwFilterTag;
    (*(*pafei).pafda).fdwSupport = (*pafdw).fdwSupport;
    WideCharToMultiByte(
        CP_ACP as UINT,
        0 as DWORD,
        core::ptr::addr_of_mut!((*pafdw).szFilter) as LPCWSTR,
        -(1 as ::core::ffi::c_int),
        core::ptr::addr_of_mut!((*(*pafei).pafda).szFilter) as LPSTR,
        ::core::mem::size_of::<[CHAR; 128]>() as ::core::ffi::c_int,
        core::ptr::null(),
        core::ptr::null_mut(),
    );

    return ((*pafei).fnCallback)(
        hadid,
        (*pafei).pafda,
        (*pafei).dwInstance,
        fdwSupport,
    );
}

#[no_mangle]
pub unsafe extern "system" fn acmFilterEnumA(
    had: HACMDRIVER,
    pafda: PACMFILTERDETAILSA,
    fnCallback: ACMFILTERENUMCBA,
    dwInstance: DWORD_PTR,
    fdwEnum: DWORD,
) -> MMRESULT {
    let mut afdw: ACMFILTERDETAILSW = core::mem::zeroed();
    let mut afei: MSACM_FilterEnumWtoA_Instance = core::mem::zeroed();

    memset(
        core::ptr::addr_of_mut!(afdw) as *mut core::ffi::c_void,
        0 as core::ffi::c_int,
        core::mem::size_of::<ACMFILTERDETAILSW>() as size_t,
    );
    afdw.cbStruct = core::mem::size_of::<ACMFILTERDETAILSW>() as DWORD;
    afdw.dwFilterIndex = (*pafda).dwFilterIndex;
    afdw.dwFilterTag = (*pafda).dwFilterTag;
    afdw.pwfltr = (*pafda).pwfltr;
    afdw.cbwfltr = (*pafda).cbwfltr;

    afei.pafda = pafda;
    afei.dwInstance = dwInstance;
    afei.fnCallback = fnCallback;

    return acmFilterEnumW(
        had,
        core::ptr::addr_of_mut!(afdw),
        Some(
            MSACM_FilterEnumCallbackWtoA
                as unsafe extern "C" fn(HACMDRIVERID, PACMFILTERDETAILSW, DWORD_PTR, DWORD) -> BOOL,
        ),
        core::ptr::addr_of_mut!(afei) as DWORD_PTR,
        fdwEnum,
    );
}

unsafe extern "C" fn MSACM_FilterEnumHelper(
    mut padid: PWINE_ACMDRIVERID,
    mut had: HACMDRIVER,
    mut pafd: PACMFILTERDETAILSW,
    mut fnCallback: ACMFILTERENUMCBW,
    mut dwInstance: DWORD_PTR,
    mut fdwEnum: DWORD,
) -> BOOL {
    let mut aftd: ACMFILTERTAGDETAILSW = core::mem::zeroed();
    let mut i: ::core::ffi::c_uint = 0;
    let mut j: ::core::ffi::c_uint = 0;
    i = 0 as ::core::ffi::c_uint;
    while (i as DWORD) < (*padid).cFilterTags {
        memset(
            &raw mut aftd as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<ACMFILTERTAGDETAILSW>() as size_t,
        );
        aftd.cbStruct = ::core::mem::size_of::<ACMFILTERTAGDETAILSW>() as DWORD;
        aftd.dwFilterTagIndex = i as DWORD;
        if !(acmFilterTagDetailsW(had, &raw mut aftd, ACM_FILTERTAGDETAILSF_INDEX as DWORD)
            != MMSYSERR_NOERROR as MMRESULT)
        {
            if !(fdwEnum & ACM_FILTERENUMF_DWFILTERTAG as DWORD != 0
                && aftd.dwFilterTag != (*(*pafd).pwfltr).dwFilterTag)
            {
                j = 0 as ::core::ffi::c_uint;
                while (j as DWORD) < aftd.cStandardFilters {
                    (*pafd).dwFilterIndex = j as DWORD;
                    (*pafd).dwFilterTag = aftd.dwFilterTag;
                    if !(acmFilterDetailsW(had, pafd, ACM_FILTERDETAILSF_INDEX as DWORD)
                        != MMSYSERR_NOERROR as MMRESULT)
                    {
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
            }
        }
        i = i.wrapping_add(1);
    }
    return TRUE as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn acmFilterEnumW(
    mut had: HACMDRIVER,
    mut pafd: PACMFILTERDETAILSW,
    mut fnCallback: ACMFILTERENUMCBW,
    mut dwInstance: DWORD_PTR,
    mut fdwEnum: DWORD,
) -> MMRESULT {
    let mut padid: PWINE_ACMDRIVERID = core::ptr::null_mut::<_WINE_ACMDRIVERID>();
    let mut ret: BOOL = 0;

    TRACE!("(%p, %p, %p, %ld, %d)\n", had, pafd, fnCallback, dwInstance, fdwEnum);

    if ((*pafd).cbStruct as usize) < core::mem::size_of::<ACMFILTERDETAILSW>() {
        return MMSYSERR_INVALPARAM;
    }

    if (fdwEnum & !((ACM_FILTERENUMF_DWFILTERTAG) as DWORD)) != 0 {
        FIXME!("Unsupported fdwEnum values\n");
    }

    if !had.is_null() {
        let mut hadid: HACMDRIVERID = core::ptr::null_mut::<HACMDRIVERID__>();
        if acmDriverID(had as HACMOBJ, core::ptr::addr_of_mut!(hadid), 0) != MMSYSERR_NOERROR {
            return MMSYSERR_INVALHANDLE;
        }
        MSACM_FilterEnumHelper(
            MSACM_GetDriverID(hadid),
            had,
            pafd,
            fnCallback,
            dwInstance,
            fdwEnum,
        );
        return MMSYSERR_NOERROR;
    }

    padid = MSACM_pFirstACMDriverID;
    while !padid.is_null() {
        /* should check for codec only */
        if !(((*padid).fdwSupport & ((ACMDRIVERDETAILS_SUPPORTF_DISABLED) as DWORD)) != 0
            || acmDriverOpen(
                core::ptr::addr_of_mut!(had),
                padid as HACMDRIVERID,
                0,
            ) != MMSYSERR_NOERROR)
        {
            ret = MSACM_FilterEnumHelper(padid, had, pafd, fnCallback, dwInstance, fdwEnum);
            acmDriverClose(had, 0);
            if ret == 0 {
                break;
            }
        }
        padid = (*padid).pNextACMDriverID;
    }

    return MMSYSERR_NOERROR;
}

#[no_mangle]
pub unsafe extern "system" fn acmFilterTagDetailsA(
    had: HACMDRIVER,
    paftda: PACMFILTERTAGDETAILSA,
    fdwDetails: DWORD,
) -> MMRESULT {
    let mut aftdw: ACMFILTERTAGDETAILSW = core::mem::zeroed();
    let mut mmr: MMRESULT;

    memset(
        core::ptr::addr_of_mut!(aftdw) as *mut core::ffi::c_void,
        0 as core::ffi::c_int,
        core::mem::size_of::<ACMFILTERTAGDETAILSW>() as usize,
    );
    aftdw.cbStruct = core::mem::size_of::<ACMFILTERTAGDETAILSW>() as DWORD;
    aftdw.dwFilterTagIndex = (*paftda).dwFilterTagIndex;
    aftdw.dwFilterTag = (*paftda).dwFilterTag;

    mmr = acmFilterTagDetailsW(had, core::ptr::addr_of_mut!(aftdw), fdwDetails);
    if mmr == MMSYSERR_NOERROR as MMRESULT {
        (*paftda).dwFilterTag = aftdw.dwFilterTag;
        (*paftda).dwFilterTagIndex = aftdw.dwFilterTagIndex;
        (*paftda).cbFilterSize = aftdw.cbFilterSize;
        (*paftda).fdwSupport = aftdw.fdwSupport;
        (*paftda).cStandardFilters = aftdw.cStandardFilters;
        WideCharToMultiByte(
            CP_ACP as UINT,
            0 as DWORD,
            core::ptr::addr_of_mut!(aftdw.szFilterTag) as *mut WCHAR as LPCWSTR,
            -(1 as core::ffi::c_int),
            core::ptr::addr_of_mut!((*paftda).szFilterTag) as LPSTR,
            core::mem::size_of::<[CHAR; 48]>() as core::ffi::c_int,
            core::ptr::null::<CHAR>(),
            core::ptr::null_mut::<BOOL>(),
        );
    }
    return mmr;
}

#[no_mangle]
pub unsafe extern "system" fn acmFilterTagDetailsW(mut had: HACMDRIVER, mut paftd: PACMFILTERTAGDETAILSW, mut fdwDetails: DWORD) -> MMRESULT {
    let mut padid: PWINE_ACMDRIVERID = core::ptr::null_mut();
    let mut mmr: MMRESULT;

    TRACE!("(%p, %p, %d)\n", had, paftd, fdwDetails);

    if (fdwDetails & !(ACM_FILTERTAGDETAILSF_FILTERTAG | ACM_FILTERTAGDETAILSF_INDEX | ACM_FILTERTAGDETAILSF_LARGESTSIZE)) != 0 {
        return MMSYSERR_INVALFLAG;
    }

    match fdwDetails {
        ACM_FILTERTAGDETAILSF_FILTERTAG => {
            if had.is_null() {
                mmr = ACMERR_NOTPOSSIBLE;
                padid = MSACM_pFirstACMDriverID;
                while !padid.is_null() {
                    /* should check for codec only */
                    if ((*padid).fdwSupport & ACMDRIVERDETAILS_SUPPORTF_DISABLED) == 0
                        && acmDriverOpen(core::ptr::addr_of_mut!(had), padid as HACMDRIVERID, 0) == 0
                    {
                        mmr = MSACM_Message(had, ACMDM_FILTERTAG_DETAILS, paftd as LPARAM, fdwDetails as LPARAM);
                        acmDriverClose(had, 0);
                        if mmr == MMSYSERR_NOERROR {
                            break;
                        }
                    }
                    padid = (*padid).pNextACMDriverID;
                }
            } else {
                mmr = MSACM_Message(had, ACMDM_FILTERTAG_DETAILS, paftd as LPARAM, fdwDetails as LPARAM);
            }
        }

        ACM_FILTERTAGDETAILSF_INDEX => {
            /* FIXME should check paftd->dwFilterTagIndex < add.cFilterTags */
            mmr = MSACM_Message(had, ACMDM_FILTERTAG_DETAILS, paftd as LPARAM, fdwDetails as LPARAM);
        }

        ACM_FILTERTAGDETAILSF_LARGESTSIZE => {
            if had.is_null() {
                let mut tmp: ACMFILTERTAGDETAILSW = core::mem::zeroed();
                let mut ft: DWORD = (*paftd).dwFilterTag;

                mmr = ACMERR_NOTPOSSIBLE;
                padid = MSACM_pFirstACMDriverID;
                while !padid.is_null() {
                    /* should check for codec only */
                    if ((*padid).fdwSupport & ACMDRIVERDETAILS_SUPPORTF_DISABLED) == 0
                        && acmDriverOpen(core::ptr::addr_of_mut!(had), padid as HACMDRIVERID, 0) == 0
                    {
                        memset(core::ptr::addr_of_mut!(tmp) as *mut core::ffi::c_void, 0, core::mem::size_of::<ACMFILTERTAGDETAILSW>() as size_t);
                        tmp.cbStruct = core::mem::size_of::<ACMFILTERTAGDETAILSW>() as DWORD;
                        tmp.dwFilterTag = ft;

                        if MSACM_Message(had, ACMDM_FILTERTAG_DETAILS, core::ptr::addr_of_mut!(tmp) as LPARAM, fdwDetails as LPARAM) == MMSYSERR_NOERROR {
                            if mmr == ACMERR_NOTPOSSIBLE || (*paftd).cbFilterSize < tmp.cbFilterSize {
                                *paftd = tmp;
                                mmr = MMSYSERR_NOERROR;
                            }
                        }
                        acmDriverClose(had, 0);
                    }
                    padid = (*padid).pNextACMDriverID;
                }
            } else {
                mmr = MSACM_Message(had, ACMDM_FILTERTAG_DETAILS, paftd as LPARAM, fdwDetails as LPARAM);
            }
        }

        _ => {
            WARN!("Unsupported fdwDetails=%08x\n", fdwDetails);
            mmr = MMSYSERR_ERROR;
        }
    }

    if mmr == MMSYSERR_NOERROR
        && (*paftd).dwFilterTag == WAVE_FORMAT_PCM
        && (*paftd).szFilterTag[0 as usize] == 0
    {
        MultiByteToWideChar(
            CP_ACP,
            0,
            b"PCM\0".as_ptr() as LPCSTR,
            -1 as core::ffi::c_int,
            (*paftd).szFilterTag.as_mut_ptr(),
            ARRAY_SIZE!((*paftd).szFilterTag) as core::ffi::c_int,
        );
    }

    return mmr;
}
unsafe extern "system" fn MSACM_FilterTagEnumCallbackWtoA(
    mut hadid: HACMDRIVERID,
    mut paftdw: PACMFILTERTAGDETAILSW,
    mut dwInstance: DWORD_PTR,
    mut fdwSupport: DWORD,
) -> BOOL {
    let mut paftei: *mut MSACM_FilterTagEnumWtoA_Instance =
        ::core::ptr::null_mut::<MSACM_FilterTagEnumWtoA_Instance>();
    paftei = dwInstance as *mut MSACM_FilterTagEnumWtoA_Instance;
    (*(*paftei).paftda).dwFilterTagIndex = (*paftdw).dwFilterTagIndex;
    (*(*paftei).paftda).dwFilterTag = (*paftdw).dwFilterTag;
    (*(*paftei).paftda).cbFilterSize = (*paftdw).cbFilterSize;
    (*(*paftei).paftda).fdwSupport = (*paftdw).fdwSupport;
    (*(*paftei).paftda).cStandardFilters = (*paftdw).cStandardFilters;
    WideCharToMultiByte(
        CP_ACP as UINT,
        0 as DWORD,
        ::core::ptr::addr_of_mut!((*paftdw).szFilterTag) as *mut WCHAR as LPCWSTR,
        -(1 as ::core::ffi::c_int),
        ::core::ptr::addr_of_mut!((*(*paftei).paftda).szFilterTag) as LPSTR,
        ::core::mem::size_of::<[CHAR; 48]>() as ::core::ffi::c_int,
        ::core::ptr::null::<CHAR>(),
        ::core::ptr::null_mut::<BOOL>(),
    );
    return (*paftei).fnCallback.unwrap_unchecked()(
        hadid,
        (*paftei).paftda,
        (*paftei).dwInstance,
        fdwSupport,
    );
}

#[no_mangle]
pub unsafe extern "system" fn acmFilterTagEnumA(
    had: HACMDRIVER,
    paftda: PACMFILTERTAGDETAILSA,
    fnCallback: ACMFILTERTAGENUMCBA,
    dwInstance: DWORD_PTR,
    fdwEnum: DWORD,
) -> MMRESULT {
    let mut aftdw: ACMFILTERTAGDETAILSW = core::mem::zeroed();
    let mut aftei: MSACM_FilterTagEnumWtoA_Instance = core::mem::zeroed();

    memset(
        core::ptr::addr_of_mut!(aftdw) as *mut core::ffi::c_void,
        0 as core::ffi::c_int,
        core::mem::size_of::<ACMFILTERTAGDETAILSW>() as size_t,
    );
    aftdw.cbStruct = core::mem::size_of::<ACMFILTERTAGDETAILSW>() as DWORD;
    aftdw.dwFilterTagIndex = (*paftda).dwFilterTagIndex;
    aftdw.dwFilterTag = (*paftda).dwFilterTag;

    aftei.paftda = paftda;
    aftei.dwInstance = dwInstance;
    aftei.fnCallback = fnCallback;

    return acmFilterTagEnumW(
        had,
        core::ptr::addr_of_mut!(aftdw),
        Some(
            MSACM_FilterTagEnumCallbackWtoA
                as unsafe extern "C" fn(
                    HACMDRIVERID,
                    PACMFILTERTAGDETAILSW,
                    DWORD_PTR,
                    DWORD,
                ) -> BOOL,
        ),
        core::ptr::addr_of_mut!(aftei) as DWORD_PTR,
        fdwEnum,
    );
}

#[no_mangle]
pub unsafe extern "system" fn acmFilterTagEnumW(
    mut had: HACMDRIVER,
    mut paftd: PACMFILTERTAGDETAILSW,
    mut fnCallback: ACMFILTERTAGENUMCBW,
    mut dwInstance: DWORD_PTR,
    mut fdwEnum: DWORD,
) -> MMRESULT {
    let mut padid: PWINE_ACMDRIVERID = ::core::ptr::null_mut::<_WINE_ACMDRIVERID>();
    let mut i: ::core::ffi::c_uint = 0;
    TRACE!(
        "(%p, %p, %p, %ld, %d)\n",
        had,
        paftd,
        fnCallback,
        dwInstance,
        fdwEnum
    );
    if ((*paftd).cbStruct as usize) < ::core::mem::size_of::<ACMFILTERTAGDETAILSW>() as usize {
        return MMSYSERR_INVALPARAM as MMRESULT;
    }
    if !had.is_null() {
        FIXME!("had != NULL, not supported\n");
    }
    padid = MSACM_pFirstACMDriverID;
    while !padid.is_null() {
        if ((*padid).fdwSupport as ::core::ffi::c_ulong & ACMDRIVERDETAILS_SUPPORTF_DISABLED) == 0
            && acmDriverOpen(&raw mut had, padid as HACMDRIVERID, 0 as DWORD)
                == MMSYSERR_NOERROR as MMRESULT
        {
            i = 0 as ::core::ffi::c_uint;
            while (i as DWORD) < (*padid).cFilterTags {
                (*paftd).dwFilterTagIndex = i as DWORD;
                if acmFilterTagDetailsW(had, paftd, ACM_FILTERTAGDETAILSF_INDEX as DWORD)
                    == MMSYSERR_NOERROR as MMRESULT
                {
                    if fnCallback.unwrap_unchecked()(
                        padid as HACMDRIVERID,
                        paftd,
                        dwInstance,
                        (*padid).fdwSupport,
                    ) == 0
                    {
                        padid = ::core::ptr::null_mut::<_WINE_ACMDRIVERID>();
                        break;
                    }
                }
                i = i.wrapping_add(1);
            }
            acmDriverClose(had, 0 as DWORD);
        }
        padid = (*padid).pNextACMDriverID;
    }
    return MMSYSERR_NOERROR as MMRESULT;
}
