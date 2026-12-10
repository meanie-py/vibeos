// rustconv-assembly: whole-tu
use crate::prelude::*;
use crate::winmm::driver::OpenDriverA;
use crate::winmm::driver::SendDriverMessage;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut JOY_Sticks: [WINE_JOYSTICK; 31] = [tagWINE_JOYSTICK {
    ji: joyinfo_tag {
        wXpos: 0,
        wYpos: 0,
        wZpos: 0,
        wButtons: 0,
    },
    hCapture: ::core::ptr::null::<HWND__>() as *mut HWND__,
    wTimer: 0,
    threshold: 0,
    bChanged: 0,
    hDriver: ::core::ptr::null::<HDRVR__>() as *mut HDRVR__,
}; 31];

pub const MAXJOYSTICK: usize = (JOYSTICKID2 + 30) as usize;

pub const JOY_PERIOD_MIN: u32 = 10;

pub const JOY_PERIOD_MAX: u32 = 1000;

pub type WINE_JOYSTICK = tagWINE_JOYSTICK;
unsafe extern "C" fn JOY_LoadDriver(dwJoyID: DWORD) -> BOOL {
    static mut winejoystick_missing: BOOL = (FALSE as i32);

    if dwJoyID >= (MAXJOYSTICK) as _ || winejoystick_missing != 0 {
        return (FALSE) as BOOL;
    }
    if !JOY_Sticks[dwJoyID as usize].hDriver.is_null() {
        return (TRUE) as BOOL;
    }

    JOY_Sticks[dwJoyID as usize].hDriver = OpenDriverA(
        b"winejoystick.drv\0".as_ptr() as LPCSTR,
        core::ptr::null(),
        dwJoyID as LPARAM,
    );

    if JOY_Sticks[dwJoyID as usize].hDriver.is_null() {
        WARN!(b"OpenDriverA(\"winejoystick.drv\") failed\n\0".as_ptr() as PCSTR);

        winejoystick_missing = (TRUE as i32);
    }

    return (JOY_Sticks[dwJoyID as usize].hDriver != core::ptr::null_mut()) as BOOL;
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn JOY_Timer(hWnd: HWND, wMsg: UINT, wTimer: UINT_PTR, dwTime: DWORD) {
    let mut i: core::ffi::c_int = 0;
    let mut joy: *mut WINE_JOYSTICK = core::ptr::null_mut();
    let mut ji: JOYINFO = core::mem::zeroed();
    let mut pos: LONG = 0;
    let mut buttonChange: core::ffi::c_uint = 0;
    i = 0 as core::ffi::c_int;
    while i < MAXJOYSTICK as core::ffi::c_int {
        joy = (&raw mut JOY_Sticks as *mut WINE_JOYSTICK).offset(i as isize);

        if (*joy).hCapture == hWnd {
            joyGetPos(i as UINT, &raw mut ji);
            pos = MAKELONG!(ji.wXpos, ji.wYpos) as LONG;

            if (*joy).bChanged == 0
                || (abs((*joy).ji.wXpos as core::ffi::c_int - ji.wXpos as core::ffi::c_int) as DWORD) > (*joy).threshold
                || (abs((*joy).ji.wYpos as core::ffi::c_int - ji.wYpos as core::ffi::c_int) as DWORD) > (*joy).threshold
            {
                SendMessageA(
                    (*joy).hCapture,
                    (MM_JOY1MOVE as ::core::ffi::c_int + i) as UINT,
                    ji.wButtons as WPARAM,
                    pos as LPARAM,
                );
                (*joy).ji.wXpos = ji.wXpos;
                (*joy).ji.wYpos = ji.wYpos;
            }
            if (*joy).bChanged == 0
                || (abs((*joy).ji.wZpos as core::ffi::c_int - ji.wZpos as core::ffi::c_int) as DWORD) > (*joy).threshold
            {
                SendMessageA(
                    (*joy).hCapture,
                    (MM_JOY1ZMOVE as ::core::ffi::c_int + i) as UINT,
                    ji.wButtons as WPARAM,
                    pos as LPARAM,
                );
                (*joy).ji.wZpos = ji.wZpos;
            }
            buttonChange = ((*joy).ji.wButtons ^ ji.wButtons) as core::ffi::c_uint;
            if buttonChange != 0 as core::ffi::c_uint {
                if (ji.wButtons as core::ffi::c_uint & buttonChange) != 0 {
                    SendMessageA(
                        (*joy).hCapture,
                        (MM_JOY1BUTTONDOWN as ::core::ffi::c_int + i) as UINT,
                        ((buttonChange << 8)
                            | (ji.wButtons as core::ffi::c_uint & buttonChange)) as WPARAM,
                        pos as LPARAM,
                    );
                }
                if ((*joy).ji.wButtons as core::ffi::c_uint & buttonChange) != 0 {
                    SendMessageA(
                        (*joy).hCapture,
                        (MM_JOY1BUTTONUP as ::core::ffi::c_int + i) as UINT,
                        ((buttonChange << 8)
                            | ((*joy).ji.wButtons as core::ffi::c_uint & buttonChange)) as WPARAM,
                        pos as LPARAM,
                    );
                }
                (*joy).ji.wButtons = ji.wButtons;
            }
        }
        i += 1;
    }
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn JOY_Timer(hWnd: HWND, wMsg: UINT, wTimer: UINT_PTR, dwTime: DWORD) {
    let mut i: core::ffi::c_int = 0;
    let mut joy: *mut WINE_JOYSTICK = core::ptr::null_mut();
    let mut ji: JOYINFO = core::mem::zeroed();
    let mut pos: LONG = 0;
    let mut buttonChange: core::ffi::c_uint = 0;
    i = 0 as core::ffi::c_int;
    while i < MAXJOYSTICK as core::ffi::c_int {
        joy = (&raw mut JOY_Sticks as *mut WINE_JOYSTICK).offset(i as isize);

        if (*joy).hCapture == hWnd {
            joyGetPos(i as UINT, &raw mut ji);
            pos = MAKELONG!(ji.wXpos, ji.wYpos) as LONG;

            if (*joy).bChanged == 0
                || (abs((*joy).ji.wXpos as core::ffi::c_int - ji.wXpos as core::ffi::c_int) as DWORD) > (*joy).threshold
                || (abs((*joy).ji.wYpos as core::ffi::c_int - ji.wYpos as core::ffi::c_int) as DWORD) > (*joy).threshold
            {
                SendMessageA(
                    (*joy).hCapture,
                    (MM_JOY1MOVE + (i) as u32) as UINT,
                    ji.wButtons as WPARAM,
                    pos as LPARAM,
                );
                (*joy).ji.wXpos = ji.wXpos;
                (*joy).ji.wYpos = ji.wYpos;
            }
            if (*joy).bChanged == 0
                || (abs((*joy).ji.wZpos as core::ffi::c_int - ji.wZpos as core::ffi::c_int) as DWORD) > (*joy).threshold
            {
                SendMessageA(
                    (*joy).hCapture,
                    (MM_JOY1ZMOVE + (i) as u32) as UINT,
                    ji.wButtons as WPARAM,
                    pos as LPARAM,
                );
                (*joy).ji.wZpos = ji.wZpos;
            }
            buttonChange = ((*joy).ji.wButtons ^ ji.wButtons) as core::ffi::c_uint;
            if buttonChange != 0 as core::ffi::c_uint {
                if (ji.wButtons as core::ffi::c_uint & buttonChange) != 0 {
                    SendMessageA(
                        (*joy).hCapture,
                        (MM_JOY1BUTTONDOWN + (i) as u32) as UINT,
                        ((buttonChange << 8)
                            | (ji.wButtons as core::ffi::c_uint & buttonChange)) as WPARAM,
                        pos as LPARAM,
                    );
                }
                if ((*joy).ji.wButtons as core::ffi::c_uint & buttonChange) != 0 {
                    SendMessageA(
                        (*joy).hCapture,
                        (MM_JOY1BUTTONUP + (i) as u32) as UINT,
                        ((buttonChange << 8)
                            | ((*joy).ji.wButtons as core::ffi::c_uint & buttonChange)) as WPARAM,
                        pos as LPARAM,
                    );
                }
                (*joy).ji.wButtons = ji.wButtons;
            }
        }
        i += 1;
    }
}

#[no_mangle]
pub unsafe extern "system" fn joyConfigChanged(flags: DWORD) -> MMRESULT {
    FIXME!(b"(%x) - stub\n\0".as_ptr() as PCHAR, flags);
    if flags != 0 {
        return JOYERR_PARMS;
    }

    return JOYERR_NOERROR;
}

#[no_mangle]
pub unsafe extern "system" fn joyGetNumDevs() -> UINT {
    let mut ret: UINT = 0 as UINT;
    let mut i: core::ffi::c_int;
    i = 0 as core::ffi::c_int;
    while i < MAXJOYSTICK as core::ffi::c_int {
        if JOY_LoadDriver(i as DWORD) != 0 {
            ret = ret.wrapping_add(SendDriverMessage(
                JOY_Sticks[i as usize].hDriver,
                JDD_GETNUMDEVS as UINT,
                0 as LPARAM,
                0 as LPARAM,
            ) as UINT);
        }
        i += 1;
    }
    ret
}

#[no_mangle]
pub unsafe extern "system" fn joyGetDevCapsW(wID: UINT_PTR, lpCaps: LPJOYCAPSW, wSize: UINT) -> MMRESULT {
    if wID >= MAXJOYSTICK as UINT_PTR {
        return JOYERR_PARMS as MMRESULT;
    }
    if JOY_LoadDriver(wID as DWORD) == 0 {
        return MMSYSERR_NODRIVER as MMRESULT;
    }

    (*lpCaps).wPeriodMin = JOY_PERIOD_MIN as UINT;
    (*lpCaps).wPeriodMax = JOY_PERIOD_MAX as UINT;

    return SendDriverMessage(
        JOY_Sticks[wID as usize].hDriver,
        JDD_GETDEVCAPS as UINT,
        lpCaps as LPARAM,
        wSize as LPARAM,
    ) as MMRESULT;
}

#[no_mangle]
pub unsafe extern "system" fn joyGetDevCapsA(
    mut wID: UINT_PTR,
    mut lpCaps: LPJOYCAPSA,
    mut wSize: UINT,
) -> MMRESULT {
    let mut jcw: JOYCAPSW = core::mem::zeroed();
    let mut ret: MMRESULT = 0;
    if lpCaps.is_null() {
        return MMSYSERR_INVALPARAM as MMRESULT;
    }
    ret = joyGetDevCapsW(
        wID,
        &raw mut jcw,
        ::core::mem::size_of::<JOYCAPSW>() as UINT,
    );
    if ret == JOYERR_NOERROR as MMRESULT {
        (*lpCaps).wMid = jcw.wMid;
        (*lpCaps).wPid = jcw.wPid;
        WideCharToMultiByte(
            CP_ACP as UINT,
            0 as DWORD,
            &raw mut jcw.szPname as *mut WCHAR as LPCWSTR,
            -(1 as ::core::ffi::c_int),
            &raw mut (*lpCaps).szPname as LPSTR,
            ::core::mem::size_of::<[CHAR; 32]>() as ::core::ffi::c_int,
            ::core::ptr::null::<CHAR>(),
            ::core::ptr::null_mut::<BOOL>(),
        );
        (*lpCaps).wXmin = jcw.wXmin;
        (*lpCaps).wXmax = jcw.wXmax;
        (*lpCaps).wYmin = jcw.wYmin;
        (*lpCaps).wYmax = jcw.wYmax;
        (*lpCaps).wZmin = jcw.wZmin;
        (*lpCaps).wZmax = jcw.wZmax;
        (*lpCaps).wNumButtons = jcw.wNumButtons;
        (*lpCaps).wPeriodMin = jcw.wPeriodMin;
        (*lpCaps).wPeriodMax = jcw.wPeriodMax;
        if wSize as usize >= ::core::mem::size_of::<JOYCAPSA>() as usize {
            (*lpCaps).wRmin = jcw.wRmin;
            (*lpCaps).wRmax = jcw.wRmax;
            (*lpCaps).wUmin = jcw.wUmin;
            (*lpCaps).wUmax = jcw.wUmax;
            (*lpCaps).wVmin = jcw.wVmin;
            (*lpCaps).wVmax = jcw.wVmax;
            (*lpCaps).wCaps = jcw.wCaps;
            (*lpCaps).wMaxAxes = jcw.wMaxAxes;
            (*lpCaps).wNumAxes = jcw.wNumAxes;
            (*lpCaps).wMaxButtons = jcw.wMaxButtons;
            WideCharToMultiByte(
                CP_ACP as UINT,
                0 as DWORD,
                &raw mut jcw.szRegKey as *mut WCHAR as LPCWSTR,
                -(1 as ::core::ffi::c_int),
                &raw mut (*lpCaps).szRegKey as LPSTR,
                ::core::mem::size_of::<[CHAR; 32]>() as ::core::ffi::c_int,
                ::core::ptr::null::<CHAR>(),
                ::core::ptr::null_mut::<BOOL>(),
            );
            WideCharToMultiByte(
                CP_ACP as UINT,
                0 as DWORD,
                &raw mut jcw.szOEMVxD as *mut WCHAR as LPCWSTR,
                -(1 as ::core::ffi::c_int),
                &raw mut (*lpCaps).szOEMVxD as LPSTR,
                ::core::mem::size_of::<[CHAR; 260]>() as ::core::ffi::c_int,
                ::core::ptr::null::<CHAR>(),
                ::core::ptr::null_mut::<BOOL>(),
            );
        }
    }
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn joyGetPosEx(wID: UINT, lpInfo: LPJOYINFOEX) -> MMRESULT {
    if wID >= MAXJOYSTICK as UINT {
        return JOYERR_PARMS as MMRESULT;
    }
    if JOY_LoadDriver(wID as DWORD) == 0 {
        return MMSYSERR_NODRIVER as MMRESULT;
    }

    (*lpInfo).dwXpos = 0 as DWORD;
    (*lpInfo).dwYpos = 0 as DWORD;
    (*lpInfo).dwZpos = 0 as DWORD;
    (*lpInfo).dwRpos = 0 as DWORD;
    (*lpInfo).dwUpos = 0 as DWORD;
    (*lpInfo).dwVpos = 0 as DWORD;
    (*lpInfo).dwButtons = 0 as DWORD;
    (*lpInfo).dwButtonNumber = 0 as DWORD;
    (*lpInfo).dwPOV = 0 as DWORD;
    (*lpInfo).dwReserved1 = 0 as DWORD;
    (*lpInfo).dwReserved2 = 0 as DWORD;

    return SendDriverMessage(
        JOY_Sticks[wID as usize].hDriver,
        JDD_GETPOSEX as UINT,
        lpInfo as LPARAM,
        0 as LPARAM,
    ) as MMRESULT;
}

#[no_mangle]
pub unsafe extern "system" fn joyGetPos(wID: UINT, lpInfo: LPJOYINFO) -> MMRESULT {
    if wID >= MAXJOYSTICK as UINT {
        return JOYERR_PARMS as MMRESULT;
    }
    if JOY_LoadDriver(wID as DWORD) == 0 {
        return MMSYSERR_NODRIVER as MMRESULT;
    }

    (*lpInfo).wXpos = 0 as UINT;
    (*lpInfo).wYpos = 0 as UINT;
    (*lpInfo).wZpos = 0 as UINT;
    (*lpInfo).wButtons = 0 as UINT;

    return SendDriverMessage(
        JOY_Sticks[wID as usize].hDriver,
        JDD_GETPOS as UINT,
        lpInfo as LPARAM,
        0 as LPARAM,
    ) as MMRESULT;
}

#[no_mangle]
pub unsafe extern "system" fn joyGetThreshold(wID: UINT, lpThreshold: LPUINT) -> MMRESULT {
    if wID >= (MAXJOYSTICK) as _ {
        return JOYERR_PARMS;
    }

    *lpThreshold = JOY_Sticks[wID as usize].threshold;
    JOYERR_NOERROR
}

#[no_mangle]
pub unsafe extern "system" fn joyReleaseCapture(wID: UINT) -> MMRESULT {
    if wID >= (MAXJOYSTICK) as _ {
        return JOYERR_PARMS as MMRESULT;
    }
    if JOY_LoadDriver(wID as DWORD) == 0 {
        return MMSYSERR_NODRIVER as MMRESULT;
    }
    if JOY_Sticks[wID as usize].hCapture.is_null() {
        return JOYERR_NOCANDO as MMRESULT;
    }

    KillTimer(
        JOY_Sticks[wID as usize].hCapture,
        JOY_Sticks[wID as usize].wTimer as UINT_PTR,
    );
    JOY_Sticks[wID as usize].hCapture = core::ptr::null_mut();
    JOY_Sticks[wID as usize].wTimer = 0;

    return JOYERR_NOERROR as MMRESULT;
}

#[no_mangle]
pub unsafe extern "system" fn joySetCapture(hWnd: HWND, wID: UINT, wPeriod: UINT, bChanged: BOOL) -> MMRESULT {
    if wID >= (MAXJOYSTICK as UINT) || hWnd == (0 as HWND) {
        return JOYERR_PARMS as MMRESULT;
    }
    if wPeriod < (JOY_PERIOD_MIN as UINT) || wPeriod > (JOY_PERIOD_MAX as UINT) {
        return JOYERR_PARMS as MMRESULT;
    }
    if JOY_LoadDriver(wID as DWORD) == 0 {
        return MMSYSERR_NODRIVER as MMRESULT;
    }
    if !JOY_Sticks[wID as usize].hCapture.is_null() || IsWindow(hWnd) == 0 {
        return JOYERR_NOCANDO as MMRESULT;
    }
    if joyGetPos(wID, &raw mut JOY_Sticks[wID as usize].ji) != (JOYERR_NOERROR as MMRESULT) {
        return JOYERR_UNPLUGGED as MMRESULT;
    }
    JOY_Sticks[wID as usize].wTimer = SetTimer(
        hWnd,
        0 as UINT_PTR,
        wPeriod,
        Some(JOY_Timer),
    ) as UINT;
    if JOY_Sticks[wID as usize].wTimer == (0 as UINT) {
        return JOYERR_NOCANDO as MMRESULT;
    }
    JOY_Sticks[wID as usize].hCapture = hWnd;
    JOY_Sticks[wID as usize].bChanged = bChanged;
    return JOYERR_NOERROR as MMRESULT;
}

#[no_mangle]
pub unsafe extern "system" fn joySetThreshold(wID: UINT, wThreshold: UINT) -> MMRESULT {
    if wID >= MAXJOYSTICK as UINT {
        return MMSYSERR_INVALPARAM as MMRESULT;
    }
    JOY_Sticks[wID as usize].threshold = wThreshold as DWORD;
    return JOYERR_NOERROR as MMRESULT;
}


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /* -*- tab-width: 8; c-basic-offset: 4 -*- */
// /*
//  * joystick functions
//  *
//  * Copyright 1997 Andreas Mohr
//  *	     2000 Wolfgang Schwotzer
//  *                Eric Pouech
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
// #include "winemm.h"
//
// #ifdef HAVE_UNISTD_H
// # include <unistd.h>
// #endif
//
// #include <stdlib.h>
//
// #ifdef HAVE_SYS_IOCTL_H
// #include <sys/ioctl.h>
// #endif
//
// WINE_DEFAULT_DEBUG_CHANNEL(winmm);
//
// #define MAXJOYSTICK (JOYSTICKID2 + 30)
// #define JOY_PERIOD_MIN	(10)	/* min Capture time period */
// #define JOY_PERIOD_MAX	(1000)	/* max Capture time period */
//
// typedef struct tagWINE_JOYSTICK {
//     JOYINFO	ji;
//     HWND	hCapture;
//     UINT	wTimer;
//     DWORD	threshold;
//     BOOL	bChanged;
//     HDRVR	hDriver;
// } WINE_JOYSTICK;
//
// static	WINE_JOYSTICK	JOY_Sticks[MAXJOYSTICK];
//
// /**************************************************************************
//  * 				JOY_LoadDriver		[internal]
//  */
// static	BOOL JOY_LoadDriver(DWORD dwJoyID)
// {
//     static BOOL winejoystick_missing = FALSE;
//
//     if (dwJoyID >= MAXJOYSTICK || winejoystick_missing)
// 	return FALSE;
//     if (JOY_Sticks[dwJoyID].hDriver)
// 	return TRUE;
//
//     JOY_Sticks[dwJoyID].hDriver = OpenDriverA("winejoystick.drv", 0, dwJoyID);
//
//     if (!JOY_Sticks[dwJoyID].hDriver)
//     {
//         WARN("OpenDriverA(\"winejoystick.drv\") failed\n");
//
//         /* The default driver is missing, don't attempt to load it again */
//         winejoystick_missing = TRUE;
//     }
//
//     return (JOY_Sticks[dwJoyID].hDriver != 0);
// }
//
// /**************************************************************************
//  * 				JOY_Timer		[internal]
//  */
// static	void	__stdcall	JOY_Timer(HWND hWnd, UINT wMsg, UINT_PTR wTimer, DWORD dwTime)
// {
//     int			i;
//     WINE_JOYSTICK*	joy;
//     JOYINFO		ji;
//     LONG		pos;
//     unsigned 		buttonChange;
//
//     for (i = 0; i < MAXJOYSTICK; i++) {
// 	joy = &JOY_Sticks[i];
//
// 	if (joy->hCapture != hWnd) continue;
//
// 	joyGetPos(i, &ji);
// 	pos = MAKELONG(ji.wXpos, ji.wYpos);
//
// 	if (!joy->bChanged ||
// 	    abs(joy->ji.wXpos - ji.wXpos) > joy->threshold ||
// 	    abs(joy->ji.wYpos - ji.wYpos) > joy->threshold) {
// 	    SendMessageA(joy->hCapture, MM_JOY1MOVE + i, ji.wButtons, pos);
// 	    joy->ji.wXpos = ji.wXpos;
// 	    joy->ji.wYpos = ji.wYpos;
// 	}
// 	if (!joy->bChanged ||
// 	    abs(joy->ji.wZpos - ji.wZpos) > joy->threshold) {
// 	    SendMessageA(joy->hCapture, MM_JOY1ZMOVE + i, ji.wButtons, pos);
// 	    joy->ji.wZpos = ji.wZpos;
// 	}
// 	if ((buttonChange = joy->ji.wButtons ^ ji.wButtons) != 0) {
// 	    if (ji.wButtons & buttonChange)
// 		SendMessageA(joy->hCapture, MM_JOY1BUTTONDOWN + i,
// 			     (buttonChange << 8) | (ji.wButtons & buttonChange), pos);
// 	    if (joy->ji.wButtons & buttonChange)
// 		SendMessageA(joy->hCapture, MM_JOY1BUTTONUP + i,
// 			     (buttonChange << 8) | (joy->ji.wButtons & buttonChange), pos);
// 	    joy->ji.wButtons = ji.wButtons;
// 	}
//     }
// }
//
// /**************************************************************************
//  *                              joyConfigChanged        [WINMM.@]
//  */
// MMRESULT WINAPI joyConfigChanged(DWORD flags)
// {
//     FIXME("(%x) - stub\n", flags);
//
//     if (flags)
// 	return JOYERR_PARMS;
//
//     return JOYERR_NOERROR;
// }
//
// /**************************************************************************
//  * 				joyGetNumDevs		[WINMM.@]
//  */
// UINT WINAPI DECLSPEC_HOTPATCH joyGetNumDevs(void)
// {
//     UINT	ret = 0;
//     int		i;
//
//     for (i = 0; i < MAXJOYSTICK; i++) {
// 	if (JOY_LoadDriver(i)) {
//             ret += SendDriverMessage(JOY_Sticks[i].hDriver, JDD_GETNUMDEVS, 0, 0);
// 	}
//     }
//     return ret;
// }
//
// /**************************************************************************
//  * 				joyGetDevCapsW		[WINMM.@]
//  */
// MMRESULT WINAPI DECLSPEC_HOTPATCH joyGetDevCapsW(UINT_PTR wID, LPJOYCAPSW lpCaps, UINT wSize)
// {
//     if (wID >= MAXJOYSTICK)	return JOYERR_PARMS;
//     if (!JOY_LoadDriver(wID))	return MMSYSERR_NODRIVER;
//
//     lpCaps->wPeriodMin = JOY_PERIOD_MIN; /* FIXME */
//     lpCaps->wPeriodMax = JOY_PERIOD_MAX; /* FIXME (same as MS Joystick Driver) */
//
//     return SendDriverMessage(JOY_Sticks[wID].hDriver, JDD_GETDEVCAPS, (LPARAM)lpCaps, wSize);
// }
//
// /**************************************************************************
//  * 				joyGetDevCapsA		[WINMM.@]
//  */
// MMRESULT WINAPI DECLSPEC_HOTPATCH joyGetDevCapsA(UINT_PTR wID, LPJOYCAPSA lpCaps, UINT wSize)
// {
//     JOYCAPSW	jcw;
//     MMRESULT	ret;
//
//     if (lpCaps == NULL) return MMSYSERR_INVALPARAM;
//
//     ret = joyGetDevCapsW(wID, &jcw, sizeof(jcw));
//
//     if (ret == JOYERR_NOERROR)
//     {
//         lpCaps->wMid = jcw.wMid;
//         lpCaps->wPid = jcw.wPid;
//         WideCharToMultiByte( CP_ACP, 0, jcw.szPname, -1, lpCaps->szPname,
//                              sizeof(lpCaps->szPname), NULL, NULL );
//         lpCaps->wXmin = jcw.wXmin;
//         lpCaps->wXmax = jcw.wXmax;
//         lpCaps->wYmin = jcw.wYmin;
//         lpCaps->wYmax = jcw.wYmax;
//         lpCaps->wZmin = jcw.wZmin;
//         lpCaps->wZmax = jcw.wZmax;
//         lpCaps->wNumButtons = jcw.wNumButtons;
//         lpCaps->wPeriodMin = jcw.wPeriodMin;
//         lpCaps->wPeriodMax = jcw.wPeriodMax;
//
//         if (wSize >= sizeof(JOYCAPSA)) { /* Win95 extensions ? */
//             lpCaps->wRmin = jcw.wRmin;
//             lpCaps->wRmax = jcw.wRmax;
//             lpCaps->wUmin = jcw.wUmin;
//             lpCaps->wUmax = jcw.wUmax;
//             lpCaps->wVmin = jcw.wVmin;
//             lpCaps->wVmax = jcw.wVmax;
//             lpCaps->wCaps = jcw.wCaps;
//             lpCaps->wMaxAxes = jcw.wMaxAxes;
//             lpCaps->wNumAxes = jcw.wNumAxes;
//             lpCaps->wMaxButtons = jcw.wMaxButtons;
//             WideCharToMultiByte( CP_ACP, 0, jcw.szRegKey, -1, lpCaps->szRegKey,
//                                  sizeof(lpCaps->szRegKey), NULL, NULL );
//             WideCharToMultiByte( CP_ACP, 0, jcw.szOEMVxD, -1, lpCaps->szOEMVxD,
//                                  sizeof(lpCaps->szOEMVxD), NULL, NULL );
//         }
//     }
//
//     return ret;
// }
//
// /**************************************************************************
//  *                              joyGetPosEx             [WINMM.@]
//  */
// MMRESULT WINAPI DECLSPEC_HOTPATCH joyGetPosEx(UINT wID, LPJOYINFOEX lpInfo)
// {
//     TRACE("(%d, %p);\n", wID, lpInfo);
//
//     if (wID >= MAXJOYSTICK)	return JOYERR_PARMS;
//     if (!JOY_LoadDriver(wID))	return MMSYSERR_NODRIVER;
//
//     lpInfo->dwXpos = 0;
//     lpInfo->dwYpos = 0;
//     lpInfo->dwZpos = 0;
//     lpInfo->dwRpos = 0;
//     lpInfo->dwUpos = 0;
//     lpInfo->dwVpos = 0;
//     lpInfo->dwButtons = 0;
//     lpInfo->dwButtonNumber = 0;
//     lpInfo->dwPOV = 0;
//     lpInfo->dwReserved1 = 0;
//     lpInfo->dwReserved2 = 0;
//
//     return SendDriverMessage(JOY_Sticks[wID].hDriver, JDD_GETPOSEX, (LPARAM)lpInfo, 0);
// }
//
// /**************************************************************************
//  * 				joyGetPos	       	[WINMM.@]
//  */
// MMRESULT WINAPI joyGetPos(UINT wID, LPJOYINFO lpInfo)
// {
//     TRACE("(%d, %p);\n", wID, lpInfo);
//
//     if (wID >= MAXJOYSTICK)	return JOYERR_PARMS;
//     if (!JOY_LoadDriver(wID))	return MMSYSERR_NODRIVER;
//
//     lpInfo->wXpos = 0;
//     lpInfo->wYpos = 0;
//     lpInfo->wZpos = 0;
//     lpInfo->wButtons = 0;
//
//     return SendDriverMessage(JOY_Sticks[wID].hDriver, JDD_GETPOS, (LPARAM)lpInfo, 0);
// }
//
// /**************************************************************************
//  * 				joyGetThreshold		[WINMM.@]
//  */
// MMRESULT WINAPI joyGetThreshold(UINT wID, LPUINT lpThreshold)
// {
//     TRACE("(%04X, %p);\n", wID, lpThreshold);
//
//     if (wID >= MAXJOYSTICK)	return JOYERR_PARMS;
//
//     *lpThreshold = JOY_Sticks[wID].threshold;
//     return JOYERR_NOERROR;
// }
//
// /**************************************************************************
//  * 				joyReleaseCapture	[WINMM.@]
//  */
// MMRESULT WINAPI joyReleaseCapture(UINT wID)
// {
//     TRACE("(%04X);\n", wID);
//
//     if (wID >= MAXJOYSTICK)		return JOYERR_PARMS;
//     if (!JOY_LoadDriver(wID))		return MMSYSERR_NODRIVER;
//     if (!JOY_Sticks[wID].hCapture)	return JOYERR_NOCANDO;
//
//     KillTimer(JOY_Sticks[wID].hCapture, JOY_Sticks[wID].wTimer);
//     JOY_Sticks[wID].hCapture = 0;
//     JOY_Sticks[wID].wTimer = 0;
//
//     return JOYERR_NOERROR;
// }
//
// /**************************************************************************
//  * 				joySetCapture		[WINMM.@]
//  */
// MMRESULT WINAPI joySetCapture(HWND hWnd, UINT wID, UINT wPeriod, BOOL bChanged)
// {
//     TRACE("(%p, %04X, %d, %d);\n",  hWnd, wID, wPeriod, bChanged);
//
//     if (wID >= MAXJOYSTICK || hWnd == 0) return JOYERR_PARMS;
//     if (wPeriod<JOY_PERIOD_MIN || wPeriod>JOY_PERIOD_MAX) return JOYERR_PARMS;
//     if (!JOY_LoadDriver(wID)) return MMSYSERR_NODRIVER;
//
//     if (JOY_Sticks[wID].hCapture || !IsWindow(hWnd))
// 	return JOYERR_NOCANDO; /* FIXME: what should be returned ? */
//
//     if (joyGetPos(wID, &JOY_Sticks[wID].ji) != JOYERR_NOERROR)
// 	return JOYERR_UNPLUGGED;
//
//     if ((JOY_Sticks[wID].wTimer = SetTimer(hWnd, 0, wPeriod, JOY_Timer)) == 0)
// 	return JOYERR_NOCANDO;
//
//     JOY_Sticks[wID].hCapture = hWnd;
//     JOY_Sticks[wID].bChanged = bChanged;
//
//     return JOYERR_NOERROR;
// }
//
// /**************************************************************************
//  * 				joySetThreshold		[WINMM.@]
//  */
// MMRESULT WINAPI joySetThreshold(UINT wID, UINT wThreshold)
// {
//     TRACE("(%04X, %d);\n", wID, wThreshold);
//
//     if (wID >= MAXJOYSTICK) return MMSYSERR_INVALPARAM;
//
//     JOY_Sticks[wID].threshold = wThreshold;
//
//     return JOYERR_NOERROR;
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
