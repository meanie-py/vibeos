use crate::prelude::*;
use core::ffi::c_void;

#[no_mangle]
pub unsafe extern "system" fn acmDriverAddA(
    phadid: PHACMDRIVERID,
    hinstModule: HINSTANCE,
    lParam: LPARAM,
    dwPriority: DWORD,
    fdwAdd: DWORD,
) -> MMRESULT {
    let mut resultW: MMRESULT = 0;
    let mut driverW: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut lParamW: LPARAM = lParam;

    if phadid.is_null() {
        WARN!("invalid parameter\n");
        return MMSYSERR_INVALPARAM as MMRESULT;
    }

    /* Check if any unknown flags */
    if (fdwAdd
        & !((ACM_DRIVERADDF_FUNCTION | ACM_DRIVERADDF_NOTIFYHWND | ACM_DRIVERADDF_GLOBAL) as DWORD))
        != 0
    {
        WARN!("invalid flag\n");
        return MMSYSERR_INVALFLAG as MMRESULT;
    }

    /* Check if any incompatible flags */
    if ((fdwAdd & (ACM_DRIVERADDF_FUNCTION as DWORD)) != 0)
        && ((fdwAdd & (ACM_DRIVERADDF_NOTIFYHWND as DWORD)) != 0)
    {
        WARN!("invalid flag\n");
        return MMSYSERR_INVALFLAG as MMRESULT;
    }

    /* A->W translation of name */
    if (fdwAdd & (ACM_DRIVERADDF_TYPEMASK as DWORD)) == (ACM_DRIVERADDF_NAME as DWORD) {
        let mut len: INT = 0;

        if lParam == (0 as LPARAM) {
            return MMSYSERR_INVALPARAM as MMRESULT;
        }
        len = MultiByteToWideChar(
            CP_ACP as UINT,
            0 as DWORD,
            lParam as LPSTR as LPCSTR,
            -(1 as ::core::ffi::c_int),
            core::ptr::null_mut::<WCHAR>(),
            0 as ::core::ffi::c_int,
        ) as INT;
        driverW = HeapAlloc(
            MSACM_hHeap,
            0 as DWORD,
            (len as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T),
        ) as *mut WCHAR;
        if driverW.is_null() {
            return MMSYSERR_NOMEM as MMRESULT;
        }
        MultiByteToWideChar(
            CP_ACP as UINT,
            0 as DWORD,
            lParam as LPSTR as LPCSTR,
            -(1 as ::core::ffi::c_int),
            driverW as LPWSTR,
            len as ::core::ffi::c_int,
        );
        lParamW = driverW as LPARAM;
    }

    resultW = acmDriverAddW(phadid, hinstModule, lParamW, dwPriority, fdwAdd);
    HeapFree(
        MSACM_hHeap,
        0 as DWORD,
        driverW as PVOID,
    );
    return resultW;
}

#[no_mangle]
pub unsafe extern "system" fn acmDriverAddW(
    phadid: PHACMDRIVERID,
    hinstModule: HINSTANCE,
    lParam: LPARAM,
    dwPriority: DWORD,
    mut fdwAdd: DWORD,
) -> MMRESULT {
    let mut pLocalDrv: PWINE_ACMLOCALDRIVER = core::ptr::null_mut();

    if phadid.is_null() {
        WARN!("invalid parameter\n");
        return MMSYSERR_INVALPARAM;
    }

    /* Check if any unknown flags */
    if fdwAdd & !(ACM_DRIVERADDF_FUNCTION | ACM_DRIVERADDF_NOTIFYHWND | ACM_DRIVERADDF_GLOBAL) != 0 {
        WARN!("invalid flag\n");
        return MMSYSERR_INVALFLAG;
    }

    /* Check if any incompatible flags */
    if (fdwAdd & ACM_DRIVERADDF_FUNCTION) != 0 && (fdwAdd & ACM_DRIVERADDF_NOTIFYHWND) != 0 {
        WARN!("invalid flag\n");
        return MMSYSERR_INVALFLAG;
    }

    match fdwAdd & ACM_DRIVERADDF_TYPEMASK {
        ACM_DRIVERADDF_NAME => {
            /*
                    hInstModule     (unused)
                    lParam          name of value in HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Drivers32
                    dwPriority      (unused, set to 0)
             */
            *phadid = MSACM_RegisterDriverFromRegistry(lParam as LPCWSTR) as HACMDRIVERID;
            if (*phadid).is_null() {
                ERR!("Unable to register driver via ACM_DRIVERADDF_NAME\n");
                return MMSYSERR_INVALPARAM;
            }
        }
        ACM_DRIVERADDF_FUNCTION => {
            /*
                    hInstModule     Handle of module which contains driver entry proc
                    lParam          Driver function address
                    dwPriority      (unused, set to 0)
             */
            fdwAdd &= !ACM_DRIVERADDF_TYPEMASK;
            /* FIXME: fdwAdd ignored */
            /* Application-supplied acmDriverProc's are placed at the top of the priority unless
               fdwAdd indicates ACM_DRIVERADDF_GLOBAL
             */
            pLocalDrv = MSACM_RegisterLocalDriver(
                hinstModule as HMODULE,
                core::mem::transmute::<isize, DRIVERPROC>(lParam as isize),
            );
            *phadid = if !pLocalDrv.is_null() {
                MSACM_RegisterDriver(
                    core::ptr::null_mut(),
                    core::ptr::null_mut(),
                    pLocalDrv,
                ) as HACMDRIVERID
            } else {
                core::ptr::null_mut()
            };
            if (*phadid).is_null() {
                ERR!("Unable to register driver via ACM_DRIVERADDF_FUNCTION\n");
                return MMSYSERR_INVALPARAM;
            }
        }
        ACM_DRIVERADDF_NOTIFYHWND => {
            /*
                    hInstModule     (unused)
                    lParam          Handle of notification window
                    dwPriority      Window message to send for notification broadcasts
             */
            *phadid = MSACM_RegisterNotificationWindow(lParam as HWND, dwPriority) as HACMDRIVERID;
            if (*phadid).is_null() {
                ERR!("Unable to register driver via ACM_DRIVERADDF_NOTIFYHWND\n");
                return MMSYSERR_INVALPARAM;
            }
        }
        _ => {
            ERR!("invalid flag value 0x%08x for fdwAdd\n", fdwAdd);
            return MMSYSERR_INVALFLAG;
        }
    }

    MSACM_BroadcastNotification();
    return MMSYSERR_NOERROR;
}

#[no_mangle]
pub unsafe extern "system" fn acmDriverClose(had: HACMDRIVER, fdwClose: DWORD) -> MMRESULT {
    let mut pad: PWINE_ACMDRIVER = core::ptr::null_mut();
    let mut padid: PWINE_ACMDRIVERID = core::ptr::null_mut();
    let mut tpad: *mut PWINE_ACMDRIVER = core::ptr::null_mut();

    if fdwClose != 0 {
        WARN!("invalid flag\n");
        return MMSYSERR_INVALFLAG as MMRESULT;
    }

    pad = MSACM_GetDriver(had);
    if pad.is_null() {
        WARN!("invalid handle\n");
        return MMSYSERR_INVALHANDLE as MMRESULT;
    }

    padid = (*pad).obj.pACMDriverID;

    /* remove driver from list */
    tpad = &raw mut (*padid).pACMDriverList;
    while !(*tpad).is_null() {
        if *tpad == pad {
            *tpad = (**tpad).pNextACMDriver;
            break;
        } else {
            tpad = &raw mut (**tpad).pNextACMDriver;
        }
    }

    /* close driver if it has been opened */
    if !(*pad).hDrvr.is_null() && (*pad).pLocalDrvrInst.is_null() {
        CloseDriver((*pad).hDrvr, 0 as LPARAM, 0 as LPARAM);
    } else if !(*pad).pLocalDrvrInst.is_null() {
        MSACM_CloseLocalDriver((*pad).pLocalDrvrInst);
    }

    (*pad).obj.dwType = 0 as DWORD;
    HeapFree(MSACM_hHeap, 0 as DWORD, pad as PVOID);

    return MMSYSERR_NOERROR as MMRESULT;
}

#[no_mangle]
pub unsafe extern "system" fn acmDriverDetailsA(hadid: HACMDRIVERID, padd: PACMDRIVERDETAILSA, fdwDetails: DWORD) -> MMRESULT {
    let mut mmr: MMRESULT;
    let mut addw: ACMDRIVERDETAILSW = core::mem::zeroed();

    if padd.is_null() {
        WARN!("invalid parameter\n");
        return MMSYSERR_INVALPARAM;
    }

    if (*padd).cbStruct < 4 {
        WARN!("invalid parameter\n");
        return MMSYSERR_INVALPARAM;
    }

    addw.cbStruct = core::mem::size_of::<ACMDRIVERDETAILSW>() as DWORD;
    mmr = acmDriverDetailsW(hadid, core::ptr::addr_of_mut!(addw), fdwDetails);
    if mmr == 0 {
        let mut padda: ACMDRIVERDETAILSA = core::mem::zeroed();

        padda.fccType = addw.fccType;
        padda.fccComp = addw.fccComp;
        padda.wMid = addw.wMid;
        padda.wPid = addw.wPid;
        padda.vdwACM = addw.vdwACM;
        padda.vdwDriver = addw.vdwDriver;
        padda.fdwSupport = addw.fdwSupport;
        padda.cFormatTags = addw.cFormatTags;
        padda.cFilterTags = addw.cFilterTags;
        padda.hicon = addw.hicon;
        WideCharToMultiByte(
            CP_ACP,
            0,
            core::ptr::addr_of_mut!(addw.szShortName) as *mut WCHAR as LPCWSTR,
            -(1),
            core::ptr::addr_of_mut!(padda.szShortName) as LPSTR,
            core::mem::size_of::<[CHAR; 32]>() as core::ffi::c_int,
            core::ptr::null::<CHAR>(),
            core::ptr::null_mut::<BOOL>(),
        );
        WideCharToMultiByte(
            CP_ACP,
            0,
            core::ptr::addr_of_mut!(addw.szLongName) as *mut WCHAR as LPCWSTR,
            -(1),
            core::ptr::addr_of_mut!(padda.szLongName) as LPSTR,
            core::mem::size_of::<[CHAR; 128]>() as core::ffi::c_int,
            core::ptr::null::<CHAR>(),
            core::ptr::null_mut::<BOOL>(),
        );
        WideCharToMultiByte(
            CP_ACP,
            0,
            core::ptr::addr_of_mut!(addw.szCopyright) as *mut WCHAR as LPCWSTR,
            -(1),
            core::ptr::addr_of_mut!(padda.szCopyright) as LPSTR,
            core::mem::size_of::<[CHAR; 80]>() as core::ffi::c_int,
            core::ptr::null::<CHAR>(),
            core::ptr::null_mut::<BOOL>(),
        );
        WideCharToMultiByte(
            CP_ACP,
            0,
            core::ptr::addr_of_mut!(addw.szLicensing) as *mut WCHAR as LPCWSTR,
            -(1),
            core::ptr::addr_of_mut!(padda.szLicensing) as LPSTR,
            core::mem::size_of::<[CHAR; 128]>() as core::ffi::c_int,
            core::ptr::null::<CHAR>(),
            core::ptr::null_mut::<BOOL>(),
        );
        WideCharToMultiByte(
            CP_ACP,
            0,
            core::ptr::addr_of_mut!(addw.szFeatures) as *mut WCHAR as LPCWSTR,
            -(1),
            core::ptr::addr_of_mut!(padda.szFeatures) as LPSTR,
            core::mem::size_of::<[CHAR; 512]>() as core::ffi::c_int,
            core::ptr::null::<CHAR>(),
            core::ptr::null_mut::<BOOL>(),
        );
        padda.cbStruct = min!((*padd).cbStruct as usize, core::mem::size_of::<ACMDRIVERDETAILSA>()) as DWORD;
        memcpy(
            padd as *mut core::ffi::c_void,
            core::ptr::addr_of_mut!(padda) as *const core::ffi::c_void,
            padda.cbStruct as usize,
        );
    }
    return mmr;
}

#[no_mangle]
pub unsafe extern "system" fn acmDriverDetailsW(hadid: HACMDRIVERID, padd: PACMDRIVERDETAILSW, fdwDetails: DWORD) -> MMRESULT {
    let mut acmDrvr: HACMDRIVER = core::ptr::null_mut();
    let mut mmr: MMRESULT = 0;

    if padd.is_null() {
        WARN!("invalid parameter\n");
        return MMSYSERR_INVALPARAM;
    }

    if (*padd).cbStruct < 4 {
        WARN!("invalid parameter\n");
        return MMSYSERR_INVALPARAM;
    }

    if fdwDetails != 0 {
        WARN!("invalid flag\n");
        return MMSYSERR_INVALFLAG;
    }

    mmr = acmDriverOpen(core::ptr::addr_of_mut!(acmDrvr), hadid, 0);
    if mmr == MMSYSERR_NOERROR {
        let mut paddw: ACMDRIVERDETAILSW = core::mem::zeroed();
        paddw.cbStruct = core::mem::size_of::<ACMDRIVERDETAILSW>() as DWORD;
        mmr = MSACM_Message(
            acmDrvr,
            ACMDM_DRIVER_DETAILS,
            core::ptr::addr_of_mut!(paddw) as LPARAM,
            0,
        );

        acmDriverClose(acmDrvr, 0);
        paddw.cbStruct = min!((*padd).cbStruct, core::mem::size_of::<ACMDRIVERDETAILSW>() as DWORD) as DWORD;
        memcpy(
            padd as *mut core::ffi::c_void,
            core::ptr::addr_of_mut!(paddw) as *const core::ffi::c_void,
            paddw.cbStruct as usize,
        );
    } else if mmr == MMSYSERR_NODRIVER {
        return MMSYSERR_NOTSUPPORTED;
    }

    return mmr;
}

#[no_mangle]
pub unsafe extern "system" fn acmDriverEnum(
    fnCallback: ACMDRIVERENUMCB,
    dwInstance: DWORD_PTR,
    fdwEnum: DWORD,
) -> MMRESULT {
    let mut padid: PWINE_ACMDRIVERID = core::ptr::null_mut();
    let mut fdwSupport: DWORD;

    if fnCallback.is_none() {
        WARN!("invalid parameter\n");
        return MMSYSERR_INVALPARAM as MMRESULT;
    }

    if fdwEnum & !(ACM_DRIVERENUMF_NOLOCAL as DWORD | ACM_DRIVERENUMF_DISABLED as DWORD) != 0 {
        WARN!("invalid flag\n");
        return MMSYSERR_INVALFLAG as MMRESULT;
    }

    padid = MSACM_pFirstACMDriverID;
    while !padid.is_null() {
        fdwSupport = (*padid).fdwSupport;

        let mut skip: bool = false;
        if (*padid).fdwSupport & ACMDRIVERDETAILS_SUPPORTF_DISABLED as DWORD != 0 {
            if fdwEnum & ACM_DRIVERENUMF_DISABLED as DWORD != 0 {
                fdwSupport |= ACMDRIVERDETAILS_SUPPORTF_DISABLED as DWORD;
            } else {
                skip = true;
            }
        }
        if !skip {
            if fnCallback.unwrap_unchecked()(
                padid as HACMDRIVERID,
                dwInstance,
                fdwSupport,
            ) == 0
            {
                break;
            }
        }
        padid = (*padid).pNextACMDriverID;
    }

    return MMSYSERR_NOERROR as MMRESULT;
}

#[no_mangle]
pub unsafe extern "system" fn acmDriverID(hao: HACMOBJ, phadid: PHACMDRIVERID, fdwDriverID: DWORD) -> MMRESULT {
    let mut pao: PWINE_ACMOBJ;

    if fdwDriverID != 0 {
        WARN!("invalid flag\n");
        return MMSYSERR_INVALFLAG;
    }

    pao = MSACM_GetObj(hao, WINE_ACMOBJ_DONTCARE);
    if pao.is_null() {
        WARN!("invalid handle\n");
        return MMSYSERR_INVALHANDLE;
    }

    if phadid.is_null() {
        WARN!("invalid parameter\n");
        return MMSYSERR_INVALPARAM;
    }

    *phadid = (*pao).pACMDriverID as HACMDRIVERID;

    return MMSYSERR_NOERROR;
}

#[no_mangle]
pub unsafe extern "system" fn acmDriverMessage(had: HACMDRIVER, uMsg: UINT, lParam1: LPARAM, lParam2: LPARAM) -> LRESULT {
    let mut had = had;
    let mut lParam2 = lParam2;
    if (uMsg >= ACMDM_USER && uMsg < ACMDM_RESERVED_LOW) ||
	uMsg == ACMDM_DRIVER_ABOUT ||
	uMsg == DRV_QUERYCONFIGURE ||
	uMsg == DRV_CONFIGURE
    {
        let mut padid: PWINE_ACMDRIVERID;
        let mut lResult: LRESULT;
        let mut pConfigInfo: LPDRVCONFIGINFO = core::ptr::null_mut();
        let mut section_name: LPWSTR = core::ptr::null_mut();
        let mut alias_name: LPWSTR = core::ptr::null_mut();

        /* Check whether handle is an HACMDRIVERID */
        padid = MSACM_GetDriverID(had as HACMDRIVERID);

        /* If the message is DRV_CONFIGURE, and the application provides no
           DRVCONFIGINFO structure, msacm must supply its own.
         */
        if uMsg == DRV_CONFIGURE && lParam2 == 0 {
            let mut pAlias: LPWSTR;

            /* Get the alias from the HACMDRIVERID */
            if !padid.is_null() {
                pAlias = (*padid).pszDriverAlias;
                if pAlias.is_null() {
                    WARN!("DRV_CONFIGURE: no alias for this driver, cannot self-supply alias\n");
                }
            } else {
                pAlias = core::ptr::null_mut();
            }

            if !pAlias.is_null() {
                /* DRVCONFIGINFO is only 12 bytes long, but native msacm
                 * reports a 16-byte structure to codecs, so allocate 16 bytes,
                 * just to be on the safe side.
                 */
                let iStructSize: core::ffi::c_uint = 16;
                pConfigInfo = HeapAlloc(MSACM_hHeap, 0, iStructSize as SIZE_T) as LPDRVCONFIGINFO;
                if pConfigInfo.is_null() {
                    ERR!("OOM while supplying DRVCONFIGINFO for DRV_CONFIGURE, using NULL\n");
                } else {
                    static drivers32: [u16; 10] = [0x0044u16, 0x0072, 0x0069, 0x0076, 0x0065, 0x0072, 0x0073, 0x0033, 0x0032, 0x0000];

                    (*pConfigInfo).dwDCISize = iStructSize as DWORD;

                    section_name = HeapAlloc(MSACM_hHeap, 0, ((lstrlenW(core::ptr::addr_of!(drivers32) as LPCWSTR) + 1) as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T)) as LPWSTR;
                    if !section_name.is_null() {
                        lstrcpyW(section_name, core::ptr::addr_of!(drivers32) as LPCWSTR);
                    }
                    (*pConfigInfo).lpszDCISectionName = section_name as LPCWSTR;
                    alias_name = HeapAlloc(MSACM_hHeap, 0, ((lstrlenW(pAlias as LPCWSTR) + 1) as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T)) as LPWSTR;
                    if !alias_name.is_null() {
                        lstrcpyW(alias_name, pAlias as LPCWSTR);
                    }
                    (*pConfigInfo).lpszDCIAliasName = alias_name as LPCWSTR;

                    if (*pConfigInfo).lpszDCISectionName.is_null() || (*pConfigInfo).lpszDCIAliasName.is_null() {
                        HeapFree(MSACM_hHeap, 0, alias_name as PVOID);
                        HeapFree(MSACM_hHeap, 0, section_name as PVOID);
                        HeapFree(MSACM_hHeap, 0, pConfigInfo as PVOID);
                        pConfigInfo = core::ptr::null_mut();
                        ERR!("OOM while supplying DRVCONFIGINFO for DRV_CONFIGURE, using NULL\n");
                    }
                }
            }

            lParam2 = pConfigInfo as LPARAM;
        }

        if !padid.is_null() {
            /* Handle is really an HACMDRIVERID, must have an open session to get an HACMDRIVER */
            if !(*padid).pACMDriverList.is_null() {
                lResult = MSACM_Message((*padid).pACMDriverList as HACMDRIVER, uMsg, lParam1, lParam2) as LRESULT;
            } else {
                let mut mmr: MMRESULT = acmDriverOpen(core::ptr::addr_of_mut!(had), padid as HACMDRIVERID, 0);
                if mmr != MMSYSERR_NOERROR {
                    lResult = MMSYSERR_INVALPARAM as LRESULT;
                } else {
                    lResult = acmDriverMessage(had, uMsg, lParam1, lParam2);
                    acmDriverClose(had, 0);
                }
            }
        } else {
            lResult = MSACM_Message(had, uMsg, lParam1, lParam2) as LRESULT;
        }
        if !pConfigInfo.is_null() {
            HeapFree(MSACM_hHeap, 0, alias_name as PVOID);
            HeapFree(MSACM_hHeap, 0, section_name as PVOID);
            HeapFree(MSACM_hHeap, 0, pConfigInfo as PVOID);
        }
        return lResult;
    }
    WARN!("invalid parameter\n");
    return MMSYSERR_INVALPARAM as LRESULT;
}

#[no_mangle]
pub unsafe extern "system" fn acmDriverOpen(phad: PHACMDRIVER, hadid: HACMDRIVERID, fdwOpen: DWORD) -> MMRESULT {
    let mut padid: PWINE_ACMDRIVERID = core::ptr::null_mut();
    let mut pad: PWINE_ACMDRIVER = core::ptr::null_mut();
    let mut ret: MMRESULT = 0;

    TRACE!("(%p, %p, %08u)\n", phad, hadid, fdwOpen);

    if phad.is_null() {
        WARN!("invalid parameter\n");
        return MMSYSERR_INVALPARAM;
    }

    if fdwOpen != 0 {
        WARN!("invalid flag\n");
        return MMSYSERR_INVALFLAG;
    }

    padid = MSACM_GetDriverID(hadid);
    if padid.is_null() {
        WARN!("invalid handle\n");
        return MMSYSERR_INVALHANDLE;
    }

    pad = HeapAlloc(MSACM_hHeap, 0, (core::mem::size_of::<WINE_ACMDRIVER>()) as SIZE_T) as PWINE_ACMDRIVER;
    if pad.is_null() {
        WARN!("no memory\n");
        return MMSYSERR_NOMEM;
    }

    (*pad).obj.dwType = WINE_ACMOBJ_DRIVER;
    (*pad).obj.pACMDriverID = padid;
    (*pad).hDrvr = core::ptr::null_mut();
    (*pad).pLocalDrvrInst = core::ptr::null_mut();

    'got_error: {
        if (*padid).pLocalDriver.is_null() {
            let mut adod: ACMDRVOPENDESCW = core::mem::zeroed();
            let mut len: ::core::ffi::c_int;
            let mut section_name: LPWSTR;

            /* this is not an externally added driver... need to actually load it */
            if (*padid).pszDriverAlias.is_null() {
                ret = MMSYSERR_ERROR;
                break 'got_error;
            }

            adod.cbStruct = core::mem::size_of::<ACMDRVOPENDESCW>() as DWORD;
            adod.fccType = ACMDRIVERDETAILS_FCCTYPE_AUDIOCODEC;
            adod.fccComp = ACMDRIVERDETAILS_FCCCOMP_UNDEFINED;
            adod.dwVersion = acmGetVersion();
            adod.dwFlags = fdwOpen;
            adod.dwError = 0;
            len = strlen(b"Drivers32\0".as_ptr() as *const ::core::ffi::c_char) as ::core::ffi::c_int + 1;
            section_name = HeapAlloc(MSACM_hHeap, 0, (len as SIZE_T) * (core::mem::size_of::<WCHAR>() as SIZE_T)) as LPWSTR;
            MultiByteToWideChar(CP_ACP, 0, b"Drivers32\0".as_ptr() as LPCSTR, -1, section_name, len);
            adod.pszSectionName = section_name as LPCWSTR;
            adod.pszAliasName = (*padid).pszDriverAlias as LPCWSTR;
            adod.dnDevNode = 0;

            (*pad).hDrvr = OpenDriver((*padid).pszDriverAlias as LPCWSTR, core::ptr::null(), &raw mut adod as DWORD_PTR as LPARAM);

            HeapFree(MSACM_hHeap, 0, section_name as PVOID);
            if (*pad).hDrvr.is_null() {
                ret = adod.dwError as MMRESULT;
                if ret == MMSYSERR_NOERROR {
                    ret = MMSYSERR_NODRIVER;
                }
                break 'got_error;
            }
        } else {
            let mut adod: ACMDRVOPENDESCW = core::mem::zeroed();

            (*pad).hDrvr = core::ptr::null_mut();

            adod.cbStruct = core::mem::size_of::<ACMDRVOPENDESCW>() as DWORD;
            adod.fccType = ACMDRIVERDETAILS_FCCTYPE_AUDIOCODEC;
            adod.fccComp = ACMDRIVERDETAILS_FCCCOMP_UNDEFINED;
            adod.dwVersion = acmGetVersion();
            adod.dwFlags = fdwOpen;
            adod.dwError = 0;
            adod.pszSectionName = core::ptr::null();
            adod.pszAliasName = core::ptr::null();
            adod.dnDevNode = 0;

            (*pad).pLocalDrvrInst = MSACM_OpenLocalDriver((*padid).pLocalDriver, &raw mut adod as DWORD_PTR as LPARAM);
            if (*pad).pLocalDrvrInst.is_null() {
                ret = adod.dwError as MMRESULT;
                if ret == MMSYSERR_NOERROR {
                    ret = MMSYSERR_NODRIVER;
                }
                break 'got_error;
            }
        }

        /* insert new pad at beg of list */
        (*pad).pNextACMDriver = (*padid).pACMDriverList;
        (*padid).pACMDriverList = pad;

        /* FIXME: Create a WINE_ACMDRIVER32 */
        *phad = pad as HACMDRIVER;

        TRACE!("%s => %p\n", debugstr_w((*padid).pszDriverAlias as *const WCHAR), pad);

        return MMSYSERR_NOERROR;
    }

    WARN!("failed: ret = %08x\n", ret);
    HeapFree(MSACM_hHeap, 0, pad as PVOID);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn acmDriverPriority(
    mut hadid: HACMDRIVERID,
    mut dwPriority: DWORD,
    mut fdwPriority: DWORD,
) -> MMRESULT {
    /* Check for unknown flags */
    if (fdwPriority
        & !((ACM_DRIVERPRIORITYF_ENABLE as DWORD)
            | (ACM_DRIVERPRIORITYF_DISABLE as DWORD)
            | (ACM_DRIVERPRIORITYF_BEGIN as DWORD)
            | (ACM_DRIVERPRIORITYF_END as DWORD)))
        != 0
    {
        WARN!("invalid flag\n");
        return MMSYSERR_INVALFLAG as MMRESULT;
    }

    /* Check for incompatible flags */
    if (fdwPriority & (ACM_DRIVERPRIORITYF_ENABLE as DWORD)) != 0
        && (fdwPriority & (ACM_DRIVERPRIORITYF_DISABLE as DWORD)) != 0
    {
        WARN!("invalid flag\n");
        return MMSYSERR_INVALFLAG as MMRESULT;
    }

    /* Check for incompatible flags */
    if (fdwPriority & (ACM_DRIVERPRIORITYF_BEGIN as DWORD)) != 0
        && (fdwPriority & (ACM_DRIVERPRIORITYF_END as DWORD)) != 0
    {
        WARN!("invalid flag\n");
        return MMSYSERR_INVALFLAG as MMRESULT;
    }

    /* According to MSDN, ACM_DRIVERPRIORITYF_BEGIN and ACM_DRIVERPRIORITYF_END
       may only appear by themselves, and in addition, hadid and dwPriority must
       both be zero */
    if (fdwPriority & (ACM_DRIVERPRIORITYF_BEGIN as DWORD)) != 0
        || (fdwPriority & (ACM_DRIVERPRIORITYF_END as DWORD)) != 0
    {
        if (fdwPriority
            & !((ACM_DRIVERPRIORITYF_BEGIN as DWORD) | (ACM_DRIVERPRIORITYF_END as DWORD)))
            != 0
        {
            WARN!("ACM_DRIVERPRIORITYF_[BEGIN|END] cannot be used with any other flags\n");
            return MMSYSERR_INVALPARAM as MMRESULT;
        }
        if dwPriority != 0 {
            WARN!("priority invalid with ACM_DRIVERPRIORITYF_[BEGIN|END]\n");
            return MMSYSERR_INVALPARAM as MMRESULT;
        }
        if !hadid.is_null() {
            WARN!("non-null hadid invalid with ACM_DRIVERPRIORITYF_[BEGIN|END]\n");
            return MMSYSERR_INVALPARAM as MMRESULT;
        }
        /* FIXME: MSDN wording suggests that deferred notification should be
           implemented as a system-wide lock held by a calling task, and that
           re-enabling notifications should broadcast them across all processes.
           This implementation uses a simple DWORD counter. One consequence of the
           current implementation is that applications will never see
           MMSYSERR_ALLOCATED as a return error.
         */
        if (fdwPriority & (ACM_DRIVERPRIORITYF_BEGIN as DWORD)) != 0 {
            MSACM_DisableNotifications();
        } else if (fdwPriority & (ACM_DRIVERPRIORITYF_END as DWORD)) != 0 {
            MSACM_EnableNotifications();
        }
        return MMSYSERR_NOERROR as MMRESULT;
    } else {
        let mut padid: PWINE_ACMDRIVERID = ::core::ptr::null_mut::<_WINE_ACMDRIVERID>();
        let mut panwnd: PWINE_ACMNOTIFYWND = ::core::ptr::null_mut::<_WINE_ACMNOTIFYWND>();
        let mut bPerformBroadcast: BOOL = FALSE as BOOL;

        /* Fetch driver ID */
        padid = MSACM_GetDriverID(hadid);
        panwnd = MSACM_GetNotifyWnd(hadid);
        if padid.is_null() && panwnd.is_null() {
            WARN!("invalid handle\n");
            return MMSYSERR_INVALHANDLE as MMRESULT;
        }

        if !padid.is_null() {
            /* Check whether driver ID is appropriate for requested op */
            if dwPriority != 0 {
                if ((*padid).fdwSupport & (ACMDRIVERDETAILS_SUPPORTF_LOCAL as DWORD)) != 0 {
                    return MMSYSERR_NOTSUPPORTED as MMRESULT;
                }
                if dwPriority != (1 as DWORD)
                    && dwPriority != (-(1 as i32)) as DWORD
                {
                    /* unexpected priority, using sign only */
                    if (dwPriority as i32) < (0 as i32) {
                        dwPriority = (-(1 as i32)) as DWORD;
                    }
                    if dwPriority > (0 as DWORD) {
                        dwPriority = 1 as DWORD;
                    }
                }

                if dwPriority == (1 as DWORD)
                    && ((*padid).pPrevACMDriverID.is_null()
                        || ((*(*padid).pPrevACMDriverID).fdwSupport
                            & (ACMDRIVERDETAILS_SUPPORTF_LOCAL as DWORD))
                            != 0)
                {
                    /* do nothing - driver is first of list, or first after last
                       local driver */
                } else if dwPriority == (-(1 as i32)) as DWORD
                    && (*padid).pNextACMDriverID.is_null()
                {
                    /* do nothing - driver is last of list */
                } else {
                    MSACM_RePositionDriver(padid, dwPriority);
                    bPerformBroadcast = TRUE as BOOL;
                }
            }

            /* Check whether driver ID should be enabled or disabled */
            if (fdwPriority & (ACM_DRIVERPRIORITYF_DISABLE as DWORD)) != 0 {
                if !(((*padid).fdwSupport & (ACMDRIVERDETAILS_SUPPORTF_DISABLED as DWORD)) != 0) {
                    (*padid).fdwSupport |= ACMDRIVERDETAILS_SUPPORTF_DISABLED as DWORD;
                    bPerformBroadcast = TRUE as BOOL;
                }
            } else if (fdwPriority & (ACM_DRIVERPRIORITYF_ENABLE as DWORD)) != 0 {
                if ((*padid).fdwSupport & (ACMDRIVERDETAILS_SUPPORTF_DISABLED as DWORD)) != 0 {
                    (*padid).fdwSupport &= !(ACMDRIVERDETAILS_SUPPORTF_DISABLED as DWORD);
                    bPerformBroadcast = TRUE as BOOL;
                }
            }
        }

        if !panwnd.is_null() {
            if dwPriority != 0 {
                return MMSYSERR_NOTSUPPORTED as MMRESULT;
            }

            /* Check whether notify window should be enabled or disabled */
            if (fdwPriority & (ACM_DRIVERPRIORITYF_DISABLE as DWORD)) != 0 {
                if !(((*panwnd).fdwSupport & (ACMDRIVERDETAILS_SUPPORTF_DISABLED as DWORD)) != 0) {
                    (*panwnd).fdwSupport |= ACMDRIVERDETAILS_SUPPORTF_DISABLED as DWORD;
                    bPerformBroadcast = TRUE as BOOL;
                }
            } else if (fdwPriority & (ACM_DRIVERPRIORITYF_ENABLE as DWORD)) != 0 {
                if ((*panwnd).fdwSupport & (ACMDRIVERDETAILS_SUPPORTF_DISABLED as DWORD)) != 0 {
                    (*panwnd).fdwSupport &= !(ACMDRIVERDETAILS_SUPPORTF_DISABLED as DWORD);
                    bPerformBroadcast = TRUE as BOOL;
                }
            }
        }

        /* Perform broadcast of changes */
        if bPerformBroadcast != 0 {
            MSACM_WriteCurrentPriorities();
            MSACM_BroadcastNotification();
        }
        return MMSYSERR_NOERROR as MMRESULT;
    }
}

#[no_mangle]
pub unsafe extern "system" fn acmDriverRemove(hadid: HACMDRIVERID, fdwRemove: DWORD) -> MMRESULT {
    let mut padid: PWINE_ACMDRIVERID = core::ptr::null_mut();
    let mut panwnd: PWINE_ACMNOTIFYWND = core::ptr::null_mut();

    padid = MSACM_GetDriverID(hadid);
    panwnd = MSACM_GetNotifyWnd(hadid);
    if padid.is_null() && panwnd.is_null() {
        WARN!("invalid handle\n");
        return MMSYSERR_INVALHANDLE;
    }

    if fdwRemove != 0 {
        WARN!("invalid flag\n");
        return MMSYSERR_INVALFLAG;
    }

    if !padid.is_null() {
        MSACM_UnregisterDriver(padid);
    }
    if !panwnd.is_null() {
        MSACM_UnRegisterNotificationWindow(panwnd);
    }
    MSACM_BroadcastNotification();

    return MMSYSERR_NOERROR;
}
