// rustconv-assembly: whole-tu
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_3 {
    pub LowPart: DWORD,
    pub HighPart: LONG,
}

static mut TIME_hMMTimer: HANDLE =
    ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void;

static mut TIME_TimersList: LPWINE_TIMERENTRY =
    ::core::ptr::null::<tagWINE_TIMERENTRY>() as *mut tagWINE_TIMERENTRY;

static mut TIME_hKillEvent: HANDLE =
    ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void;

static mut TIME_hWakeEvent: HANDLE =
    ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void;

static mut TIME_TimeToDie: BOOL = (TRUE as i32);

static mut TIME_qpcFreq: LARGE_INTEGER = _LARGE_INTEGER { QuadPart: 0 };

static mut TIME_hiresRequests: LONG = 0;

#[derive(Copy, Clone)]
#[repr(C)]
pub struct tagWINE_TIMERENTRY {
    pub wDelay: UINT,
    pub wResol: UINT,
    pub lpFunc: LPTIMECALLBACK,
    pub dwUser: DWORD,
    pub wFlags: UINT16,
    pub wTimerID: UINT16,
    pub dwTriggerTime: DWORD,
    pub lpNext: *mut tagWINE_TIMERENTRY,
}
pub type WINE_TIMERENTRY = tagWINE_TIMERENTRY;
pub type LPWINE_TIMERENTRY = *mut tagWINE_TIMERENTRY;

pub const MMSYSTIME_MININTERVAL: UINT = 1;
pub const MMSYSTIME_MAXINTERVAL: UINT = 65535;

static mut nSizeLpTimers: core::ffi::c_int = 0;
static mut lpTimers: LPWINE_TIMERENTRY = core::ptr::null_mut();
unsafe extern "C" fn TIME_TriggerCallBack(lpTimer: LPWINE_TIMERENTRY) {
    match (*lpTimer).wFlags as UINT & 0x30 {
        TIME_CALLBACK_FUNCTION => {
            (*lpTimer).lpFunc.unwrap_unchecked()(
                (*lpTimer).wTimerID as UINT,
                0 as UINT,
                (*lpTimer).dwUser as DWORD_PTR,
                0 as DWORD_PTR,
                0 as DWORD_PTR,
            );
        }
        TIME_CALLBACK_EVENT_SET => {
            SetEvent(core::mem::transmute::<LPTIMECALLBACK, HANDLE>(
                (*lpTimer).lpFunc,
            ));
        }
        TIME_CALLBACK_EVENT_PULSE => {
            PulseEvent(core::mem::transmute::<LPTIMECALLBACK, HANDLE>(
                (*lpTimer).lpFunc,
            ));
        }
        _ => {
            FIXME!(
                b"Unknown callback type 0x%04x for mmtime callback (%p), ignored.\n\0".as_ptr()
                    as PCHAR,
                (*lpTimer).wFlags as UINT,
                (*lpTimer).lpFunc,
            );
        }
    }
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn TIME_MMSysTimeCallback() -> DWORD {
    let mut timer: LPWINE_TIMERENTRY = core::ptr::null_mut();
    let mut ptimer: *mut LPWINE_TIMERENTRY = core::ptr::null_mut();
    let mut next_ptimer: *mut LPWINE_TIMERENTRY = core::ptr::null_mut();
    let mut idx: core::ffi::c_int = 0;
    let mut cur_time: DWORD = 0;
    let mut delta_time: DWORD = 0;
    let mut ret_time: DWORD = INFINITE as DWORD;
    let mut adjust_time: DWORD = 0;

    if TIME_TimersList.is_null() {
        return ret_time;
    }

    idx = 0 as core::ffi::c_int;
    cur_time = GetTickCount();

    EnterCriticalSection(core::ptr::addr_of_mut!(WINMM_cs));
    ptimer = core::ptr::addr_of_mut!(TIME_TimersList);
    while !(*ptimer).is_null() {
        timer = *ptimer;
        next_ptimer = core::ptr::addr_of_mut!((*timer).lpNext);
        if cur_time >= (*timer).dwTriggerTime {
            if (*timer).lpFunc.is_some() {
                if idx == nSizeLpTimers {
                    nSizeLpTimers += 1;
                    if !lpTimers.is_null() {
                        lpTimers = HeapReAlloc(
                            GetProcessHeap(),
                            0 as DWORD,
                            lpTimers as PVOID,
                            (nSizeLpTimers as SIZE_T)
                                .wrapping_mul(core::mem::size_of::<WINE_TIMERENTRY>() as SIZE_T),
                        ) as LPWINE_TIMERENTRY;
                    } else {
                        lpTimers = HeapAlloc(
                            GetProcessHeap(),
                            0 as DWORD,
                            (nSizeLpTimers as SIZE_T)
                                .wrapping_mul(core::mem::size_of::<WINE_TIMERENTRY>() as SIZE_T),
                        ) as LPWINE_TIMERENTRY;
                    }
                }
                let fresh = idx;
                idx += 1;
                *lpTimers.offset(fresh as isize) = *timer;
            }

            (*timer).dwTriggerTime = (*timer)
                .dwTriggerTime
                .wrapping_add((*timer).wDelay as DWORD);

            if ((*timer).wFlags & (TIME_PERIODIC as UINT16)) == 0 {
                *ptimer = *next_ptimer;
                HeapFree(GetProcessHeap(), 0 as DWORD, timer as PVOID);
                delta_time = INFINITE as DWORD;
            } else if (*timer).dwTriggerTime <= cur_time {
                delta_time = 0 as DWORD;
            } else {
                delta_time = (*timer).dwTriggerTime.wrapping_sub(cur_time);
            }
        } else {
            delta_time = (*timer).dwTriggerTime.wrapping_sub(cur_time);
        }

        ret_time = min(ret_time, delta_time);

        ptimer = next_ptimer;
    }
    if !TIME_hKillEvent.is_null() {
        ResetEvent(TIME_hKillEvent);
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!(WINMM_cs));

    while idx > 0 as core::ffi::c_int {
        idx -= 1;
        TIME_TriggerCallBack(lpTimers.offset(idx as isize));
    }
    if !TIME_hKillEvent.is_null() {
        SetEvent(TIME_hKillEvent);
    }

    adjust_time = GetTickCount().wrapping_sub(cur_time);
    if adjust_time > ret_time {
        ret_time = 0 as DWORD;
    } else {
        ret_time = ret_time.wrapping_sub(adjust_time);
    }

    ret_time
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn TIME_MMSysTimeCallback() -> DWORD {
    let mut timer: LPWINE_TIMERENTRY = core::ptr::null_mut();
    let mut ptimer: *mut LPWINE_TIMERENTRY = core::ptr::null_mut();
    let mut next_ptimer: *mut LPWINE_TIMERENTRY = core::ptr::null_mut();
    let mut idx: core::ffi::c_int = 0;
    let mut cur_time: DWORD = 0;
    let mut delta_time: DWORD = 0;
    let mut ret_time: DWORD = INFINITE as DWORD;
    let mut adjust_time: DWORD = 0;

    if TIME_TimersList.is_null() {
        return ret_time;
    }

    idx = 0 as core::ffi::c_int;
    cur_time = GetTickCount();

    EnterCriticalSection(core::ptr::addr_of_mut!(WINMM_cs));
    ptimer = core::ptr::addr_of_mut!(TIME_TimersList);
    while !(*ptimer).is_null() {
        timer = *ptimer;
        next_ptimer = core::ptr::addr_of_mut!((*timer).lpNext);
        if cur_time >= (*timer).dwTriggerTime {
            if (*timer).lpFunc.is_some() {
                if idx == nSizeLpTimers {
                    nSizeLpTimers += 1;
                    if !lpTimers.is_null() {
                        lpTimers = HeapReAlloc(
                            GetProcessHeap(),
                            0 as DWORD,
                            lpTimers as PVOID,
                            (nSizeLpTimers as SIZE_T)
                                .wrapping_mul(core::mem::size_of::<WINE_TIMERENTRY>() as SIZE_T),
                        ) as LPWINE_TIMERENTRY;
                    } else {
                        lpTimers = HeapAlloc(
                            GetProcessHeap(),
                            0 as DWORD,
                            (nSizeLpTimers as SIZE_T)
                                .wrapping_mul(core::mem::size_of::<WINE_TIMERENTRY>() as SIZE_T),
                        ) as LPWINE_TIMERENTRY;
                    }
                }
                let fresh = idx;
                idx += 1;
                *lpTimers.offset(fresh as isize) = *timer;
            }

            (*timer).dwTriggerTime = (*timer)
                .dwTriggerTime
                .wrapping_add((*timer).wDelay as DWORD);

            if ((*timer).wFlags & (TIME_PERIODIC as UINT16)) == 0 {
                *ptimer = *next_ptimer;
                HeapFree(GetProcessHeap(), 0 as DWORD, timer as PVOID);
                delta_time = INFINITE as DWORD;
            } else if (*timer).dwTriggerTime <= cur_time {
                delta_time = 0 as DWORD;
            } else {
                delta_time = (*timer).dwTriggerTime.wrapping_sub(cur_time);
            }
        } else {
            delta_time = (*timer).dwTriggerTime.wrapping_sub(cur_time);
        }

        ret_time = min(ret_time, delta_time);

        ptimer = next_ptimer;
    }
    if !TIME_hKillEvent.is_null() {
        ResetEvent(TIME_hKillEvent);
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!(WINMM_cs));

    while idx > 0 as core::ffi::c_int {
        idx -= 1;
        TIME_TriggerCallBack(lpTimers.offset(idx as isize));
    }
    if !TIME_hKillEvent.is_null() {
        SetEvent(TIME_hKillEvent);
    }

    adjust_time = GetTickCount().wrapping_sub(cur_time);
    if adjust_time > ret_time {
        ret_time = 0 as DWORD;
    } else {
        ret_time = ret_time.wrapping_sub(adjust_time);
    }

    ret_time
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn TIME_MMSysTimeThread(arg: LPVOID) -> DWORD {
    let mut sleep_time: DWORD = 0;
    let mut rc: DWORD = 0;
    TRACE!(b"Starting main winmm thread\n\0".as_ptr() as PCHAR);
    while TIME_TimeToDie == 0 {
        sleep_time = TIME_MMSysTimeCallback();
        if sleep_time == 0 as DWORD {
            continue;
        }
        rc = WaitForSingleObject(TIME_hWakeEvent, sleep_time);
        if rc != WAIT_TIMEOUT as DWORD && rc != WAIT_OBJECT_0 as DWORD {
            FIXME!(b"Unexpected error %ld(%ld) in timer thread\n\0".as_ptr() as PCHAR, rc as core::ffi::c_long, GetLastError() as core::ffi::c_long);
            break;
        }
    }
    TRACE!(b"Exiting main winmm thread\n\0".as_ptr() as PCHAR);
    0 as DWORD
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn TIME_MMSysTimeThread(arg: LPVOID) -> DWORD {
    let mut sleep_time: DWORD = 0;
    let mut rc: DWORD = 0;
    TRACE!(b"Starting main winmm thread\n\0".as_ptr() as PCHAR);
    while TIME_TimeToDie == 0 {
        sleep_time = TIME_MMSysTimeCallback();
        if sleep_time == 0 as DWORD {
            continue;
        }
        rc = WaitForSingleObject(TIME_hWakeEvent, sleep_time);
        if rc != WAIT_TIMEOUT as DWORD && rc != WAIT_OBJECT_0 as DWORD {
            FIXME!(b"Unexpected error %ld(%ld) in timer thread\n\0".as_ptr() as PCHAR, rc as core::ffi::c_long, GetLastError() as core::ffi::c_long);
            break;
        }
    }
    TRACE!(b"Exiting main winmm thread\n\0".as_ptr() as PCHAR);
    0 as DWORD
}
#[no_mangle]
pub unsafe extern "C" fn TIME_MMTimeStart() {
    if TIME_hMMTimer.is_null() {
        TIME_TimersList = core::ptr::null_mut();
        TIME_hWakeEvent = CreateEventW(core::ptr::null_mut(), (FALSE) as BOOL, (FALSE) as BOOL, core::ptr::null_mut());
        TIME_TimeToDie = (FALSE as i32);
        TIME_hMMTimer = CreateThread(core::ptr::null_mut(), 0, Some(TIME_MMSysTimeThread), core::ptr::null_mut(), 0, core::ptr::null_mut());
        SetThreadPriority(TIME_hMMTimer, (THREAD_PRIORITY_TIME_CRITICAL as i32));
    }
}
#[no_mangle]
pub unsafe extern "C" fn TIME_MMTimeStop() {
    if !TIME_hMMTimer.is_null() {
        TIME_TimeToDie = (TRUE as i32);
        SetEvent(TIME_hWakeEvent);

        /* FIXME: in the worst case, we're going to wait 65 seconds here :-( */
        WaitForSingleObject(TIME_hMMTimer, INFINITE);

        CloseHandle(TIME_hMMTimer);
        CloseHandle(TIME_hWakeEvent);
        TIME_hMMTimer = core::ptr::null_mut();
        TIME_TimersList = core::ptr::null_mut();
    }
}

#[no_mangle]
pub unsafe extern "system" fn timeGetSystemTime(lpTime: LPMMTIME, wSize: UINT) -> MMRESULT {
    if wSize as usize >= core::mem::size_of_val(&*lpTime) {
        (*lpTime).wType = TIME_MS;
        (*lpTime).u.ms = GetTickCount();
    }

    0
}
#[no_mangle]
pub unsafe extern "C" fn TIME_SetEventInternal(wDelay: UINT, wResol: UINT, lpFunc: LPTIMECALLBACK, dwUser: DWORD, wFlags: UINT) -> WORD {
    let mut wNewID: WORD = 0 as WORD;
    let mut lpNewTimer: LPWINE_TIMERENTRY;
    let mut lpTimer: LPWINE_TIMERENTRY;

    if wDelay < MMSYSTIME_MININTERVAL as UINT || wDelay > MMSYSTIME_MAXINTERVAL as UINT {
        return 0 as WORD;
    }

    lpNewTimer = HeapAlloc(GetProcessHeap(), 0 as DWORD, core::mem::size_of::<WINE_TIMERENTRY>() as SIZE_T) as LPWINE_TIMERENTRY;
    if lpNewTimer.is_null() {
        return 0 as WORD;
    }

    TIME_MMTimeStart();

    (*lpNewTimer).wDelay = wDelay;
    (*lpNewTimer).dwTriggerTime = GetTickCount().wrapping_add(wDelay as DWORD);

    (*lpNewTimer).wResol = wResol;
    (*lpNewTimer).lpFunc = lpFunc;
    (*lpNewTimer).dwUser = dwUser;
    (*lpNewTimer).wFlags = wFlags as UINT16;

    EnterCriticalSection(core::ptr::addr_of_mut!(WINMM_cs));

    if (wFlags & TIME_KILL_SYNCHRONOUS as UINT) != 0 && TIME_hKillEvent.is_null() {
        TIME_hKillEvent = CreateEventW(core::ptr::null_mut(), TRUE as BOOL, TRUE as BOOL, core::ptr::null());
    }

    lpTimer = TIME_TimersList;
    while !lpTimer.is_null() {
        wNewID = max(wNewID, (*lpTimer).wTimerID);
        lpTimer = (*lpTimer).lpNext;
    }

    (*lpNewTimer).lpNext = TIME_TimersList;
    TIME_TimersList = lpNewTimer;
    (*lpNewTimer).wTimerID = wNewID.wrapping_add(1 as WORD);

    LeaveCriticalSection(core::ptr::addr_of_mut!(WINMM_cs));

    SetEvent(TIME_hWakeEvent);

    return wNewID.wrapping_add(1 as WORD);
}

#[no_mangle]
pub unsafe extern "system" fn timeSetEvent(
    wDelay: UINT,
    wResol: UINT,
    lpFunc: LPTIMECALLBACK,
    dwUser: DWORD_PTR,
    wFlags: UINT,
) -> MMRESULT {
    (TIME_SetEventInternal(wDelay, wResol, lpFunc, (dwUser) as DWORD, wFlags)) as _
}

#[no_mangle]
pub unsafe extern "system" fn timeKillEvent(wID: UINT) -> MMRESULT {
    let mut lpSelf: LPWINE_TIMERENTRY = core::ptr::null_mut();
    let mut lpTimer: *mut LPWINE_TIMERENTRY = core::ptr::null_mut();
    EnterCriticalSection(&raw mut WINMM_cs);
    lpTimer = &raw mut TIME_TimersList;
    while !(*lpTimer).is_null() {
        if wID == (**lpTimer).wTimerID as UINT {
            lpSelf = *lpTimer;
            *lpTimer = (**lpTimer).lpNext;
            break;
        }
        lpTimer = &raw mut (**lpTimer).lpNext;
    }
    LeaveCriticalSection(&raw mut WINMM_cs);
    if lpSelf.is_null() {
        WARN!(
            b"wID=%u is not a valid timer ID\n\0".as_ptr() as PCHAR,
            wID,
        );
        return MMSYSERR_INVALPARAM;
    }
    if ((*lpSelf).wFlags as UINT & TIME_KILL_SYNCHRONOUS) != 0 {
        WaitForSingleObject(TIME_hKillEvent, INFINITE);
    }
    HeapFree(GetProcessHeap(), 0, lpSelf as PVOID);
    return TIMERR_NOERROR;
}

#[no_mangle]
pub unsafe extern "system" fn timeGetDevCaps(lpCaps: LPTIMECAPS, wSize: UINT) -> MMRESULT {
    WINE_TRACE!("(%p, %u)\n", lpCaps, wSize);

    if lpCaps == core::ptr::null_mut() {
        WINE_WARN!("invalid lpCaps\n");
        return TIMERR_NOCANDO;
    }

    if (wSize as usize) < ::core::mem::size_of::<TIMECAPS>() {
        WINE_WARN!("invalid wSize\n");
        return TIMERR_NOCANDO;
    }

    (*lpCaps).wPeriodMin = MMSYSTIME_MININTERVAL;
    (*lpCaps).wPeriodMax = MMSYSTIME_MAXINTERVAL;
    return TIMERR_NOERROR;
}

#[no_mangle]
pub unsafe extern "system" fn timeBeginPeriod(wPeriod: UINT) -> MMRESULT {
    if wPeriod < MMSYSTIME_MININTERVAL as UINT || wPeriod > MMSYSTIME_MAXINTERVAL as UINT {
        return TIMERR_NOCANDO as MMRESULT;
    }

    if wPeriod <= 5 as UINT {
        if TIME_qpcFreq.QuadPart == 0 as LONGLONG {
            let mut freq: LARGE_INTEGER = core::mem::zeroed();
            if QueryPerformanceFrequency(core::ptr::addr_of_mut!(freq)) != 0
                && freq.QuadPart >= 1000 as LONGLONG
            {
                InterlockedCompareExchange64(
                    core::ptr::addr_of_mut!(TIME_qpcFreq.QuadPart),
                    freq.QuadPart / (1000 as LONGLONG),
                    0 as LONGLONG,
                );
            }
        }
        InterlockedIncrement(core::ptr::addr_of_mut!(TIME_hiresRequests));
    }

    if wPeriod > MMSYSTIME_MININTERVAL as UINT {
        WARN!(b"Stub; we set our timer resolution at minimum\n\0".as_ptr() as PCHAR);
    }

    return 0 as MMRESULT;
}

#[no_mangle]
pub unsafe extern "system" fn timeEndPeriod(mut wPeriod: UINT) -> MMRESULT {
    if wPeriod < MMSYSTIME_MININTERVAL as UINT || wPeriod > MMSYSTIME_MAXINTERVAL as UINT {
        return TIMERR_NOCANDO as MMRESULT;
    }
    if wPeriod <= 5 as UINT {
        let mut n: LONG = 0;
        loop {
            n = TIME_hiresRequests;
            if n <= 0 as LONG {
                break;
            }
            if InterlockedCompareExchange(
                &raw mut TIME_hiresRequests as *mut ::core::ffi::c_long,
                n as ::core::ffi::c_long - 1 as ::core::ffi::c_long,
                n as ::core::ffi::c_long,
            ) == n
            {
                break;
            }
        }
    }
    if wPeriod > MMSYSTIME_MININTERVAL as UINT {
        WINE_WARN!("Stub; we set our timer resolution at minimum\n");
    }
    return 0 as MMRESULT;
}

#[no_mangle]
pub unsafe extern "system" fn timeGetTime() -> DWORD {
    let mut perfCount: LARGE_INTEGER = core::mem::zeroed();
    // time.c: the ReleaseThunkLock/RestoreThunkLock block sits under
    // `#if defined(COMMENTOUTPRIORTODELETING)`, which no build defines, so it is not compiled.
    if TIME_hiresRequests > 0 {
        let freq: LONGLONG = InterlockedCompareExchange64(
            &raw mut TIME_qpcFreq.QuadPart,
            0,
            0,
        );
        if freq != 0 {
            QueryPerformanceCounter(&raw mut perfCount);
            return (perfCount.QuadPart / freq) as DWORD;
        }
    }
    GetTickCount()
}


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /* -*- tab-width: 8; c-basic-offset: 4 -*- */
//
// /*
//  * MMSYSTEM time functions
//  *
//  * Copyright 1993 Martin Ayotte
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
//  * Foundation, Inc., 59 Temple Place, Suite 330, Boston, MA  02111-1307  USA
//  */
//
// #include "winemm.h"
//
// #ifdef HAVE_SYS_TIME_H
// # include <sys/time.h>
// #endif
// #ifdef HAVE_UNISTD_H
// # include <unistd.h>
// #endif
//
// WINE_DEFAULT_DEBUG_CHANNEL(mmtime);
//
// typedef struct tagWINE_TIMERENTRY {
//     UINT			wDelay;
//     UINT			wResol;
//     LPTIMECALLBACK              lpFunc; /* can be lots of things */
//     DWORD			dwUser;
//     UINT16			wFlags;
//     UINT16			wTimerID;
//     DWORD			dwTriggerTime;
//     struct tagWINE_TIMERENTRY*	lpNext;
// } WINE_TIMERENTRY, *LPWINE_TIMERENTRY;
//
// static    HANDLE                TIME_hMMTimer;
// static    LPWINE_TIMERENTRY 	TIME_TimersList;
// static    HANDLE                TIME_hKillEvent;
// static    HANDLE                TIME_hWakeEvent;
// static    BOOL                  TIME_TimeToDie = TRUE;
// static    LARGE_INTEGER         TIME_qpcFreq;
// /* Outstanding timeBeginPeriod(<= 5 ms) requests. timeGetTime uses QPC while any are open.
//  * The frequency, once known, is never cleared: the old code zeroed it in timeEndPeriod
//  * while another thread's timeGetTime was between its "!= 0" test and the division
//  * (BUGCHECK-free but fatal: Chrome's browser died on STATUS_INTEGER_DIVIDE_BY_ZERO there),
//  * and one caller's timeEndPeriod also turned QPC off under every other caller. */
// static    LONG                  TIME_hiresRequests;
//
// /*
//  * Some observations on the behavior of winmm on Windows.
//  * First, the call to timeBeginPeriod(xx) can never be used
//  * to raise the timer resolution, only lower it.
//  *
//  * Second, a brief survey of a variety of Win 2k and Win X
//  * machines showed that a 'standard' (aka default) timer
//  * resolution was 1 ms (Win9x is documented as being 1).  However, one
//  * machine had a standard timer resolution of 10 ms.
//  *
//  * Further, if we set our default resolution to 1,
//  * the implementation of timeGetTime becomes GetTickCount(),
//  * and we can optimize the code to reduce overhead.
//  *
//  * Additionally, a survey of Event behaviors shows that
//  * if we request a Periodic event every 50 ms, then Windows
//  * makes sure to trigger that event 20 times in the next
//  * second.  If delays prevent that from happening on exact
//  * schedule, Windows will trigger the events as close
//  * to the original schedule as is possible, and will eventually
//  * bring the event triggers back onto a schedule that is
//  * consistent with what would have happened if there were
//  * no delays.
//  *
//  *   Jeremy White, October 2004
//  */
// #define MMSYSTIME_MININTERVAL (1)
// #define MMSYSTIME_MAXINTERVAL (65535)
//
//
// static	void	TIME_TriggerCallBack(LPWINE_TIMERENTRY lpTimer)
// {
//     TRACE("%04lx:CallBack => lpFunc=%p wTimerID=%04X dwUser=%08lX dwTriggerTime %ld(delta %ld)\n",
// 	  GetCurrentThreadId(), lpTimer->lpFunc, lpTimer->wTimerID, lpTimer->dwUser,
//           lpTimer->dwTriggerTime, GetTickCount() - lpTimer->dwTriggerTime);
//
//     /* - TimeProc callback that is called here is something strange, under Windows 3.1x it is called
//      * 		during interrupt time,  is allowed to execute very limited number of API calls (like
//      *	    	PostMessage), and must reside in DLL (therefore uses stack of active application). So I
//      *       guess current implementation via SetTimer has to be improved upon.
//      */
//     switch (lpTimer->wFlags & 0x30) {
//     case TIME_CALLBACK_FUNCTION:
// 	    (lpTimer->lpFunc)(lpTimer->wTimerID, 0, lpTimer->dwUser, 0, 0);
// 	break;
//     case TIME_CALLBACK_EVENT_SET:
// 	SetEvent((HANDLE)lpTimer->lpFunc);
// 	break;
//     case TIME_CALLBACK_EVENT_PULSE:
// 	PulseEvent((HANDLE)lpTimer->lpFunc);
// 	break;
//     default:
// 	FIXME("Unknown callback type 0x%04x for mmtime callback (%p), ignored.\n",
// 	      lpTimer->wFlags, lpTimer->lpFunc);
// 	break;
//     }
// }
//
// /**************************************************************************
//  *           TIME_MMSysTimeCallback
//  */
// static DWORD __stdcall TIME_MMSysTimeCallback()
// {
// static    int				nSizeLpTimers;
// static    LPWINE_TIMERENTRY		lpTimers;
//
//     LPWINE_TIMERENTRY   timer, *ptimer, *next_ptimer;
//     int			idx;
//     DWORD               cur_time;
//     DWORD               delta_time;
//     DWORD               ret_time = INFINITE;
//     DWORD               adjust_time;
//
//
//     /* optimize for the most frequent case  - no events */
//     if (! TIME_TimersList)
//         return(ret_time);
//
//     /* since timeSetEvent() and timeKillEvent() can be called
//      * from 16 bit code, there are cases where win16 lock is
//      * locked upon entering timeSetEvent(), and then the mm timer
//      * critical section is locked. This function cannot call the
//      * timer callback with the crit sect locked (because callback
//      * may need to acquire Win16 lock, thus providing a deadlock
//      * situation).
//      * To cope with that, we just copy the WINE_TIMERENTRY struct
//      * that need to trigger the callback, and call it without the
//      * mm timer crit sect locked.
//      * the hKillTimeEvent is used to mark the section where we
//      * handle the callbacks so we can do synchronous kills.
//      * EPP 99/07/13, updated 04/01/10
//      */
//     idx = 0;
//     cur_time = GetTickCount();
//
//     EnterCriticalSection(&WINMM_cs);
//     for (ptimer = &TIME_TimersList; *ptimer != NULL; ) {
//         timer = *ptimer;
//         next_ptimer = &timer->lpNext;
//         if (cur_time >= timer->dwTriggerTime)
//         {
//             if (timer->lpFunc) {
//                 if (idx == nSizeLpTimers) {
//                     if (lpTimers)
//                         lpTimers = (LPWINE_TIMERENTRY)
//                             HeapReAlloc(GetProcessHeap(), 0, lpTimers,
//                                         ++nSizeLpTimers * sizeof(WINE_TIMERENTRY));
//                     else
//                         lpTimers = (LPWINE_TIMERENTRY)
//                         HeapAlloc(GetProcessHeap(), 0,
//                                   ++nSizeLpTimers * sizeof(WINE_TIMERENTRY));
//                 }
//                 lpTimers[idx++] = *timer;
//
//             }
//
//             /* Update the time after we make the copy to preserve
//                the original trigger time    */
//             timer->dwTriggerTime += timer->wDelay;
//
//             /* TIME_ONESHOT is defined as 0 */
//             if (!(timer->wFlags & TIME_PERIODIC))
//             {
//                 /* unlink timer from timers list */
//                 *ptimer = *next_ptimer;
//                 HeapFree(GetProcessHeap(), 0, timer);
//
//                 /* We don't need to trigger oneshots again */
//                 delta_time = INFINITE;
//             }
//             else
//             {
//                 /* Compute when this event needs this function
//                     to be called again */
//                 if (timer->dwTriggerTime <= cur_time)
//                     delta_time = 0;
//                 else
//                     delta_time = timer->dwTriggerTime - cur_time;
//             }
//         }
//         else
//             delta_time = timer->dwTriggerTime - cur_time;
//
//         /* Determine when we need to return to this function */
//         ret_time = min(ret_time, delta_time);
//
//         ptimer = next_ptimer;
//     }
//     if (TIME_hKillEvent) ResetEvent(TIME_hKillEvent);
//     LeaveCriticalSection(&WINMM_cs);
//
//     while (idx > 0) TIME_TriggerCallBack(&lpTimers[--idx]);
//     if (TIME_hKillEvent) SetEvent(TIME_hKillEvent);
//
//     /* Finally, adjust the recommended wait time downward
//        by the amount of time the processing routines
//        actually took */
//     adjust_time = GetTickCount() - cur_time;
//     if (adjust_time > ret_time)
//         ret_time = 0;
//     else
//         ret_time -= adjust_time;
//
//     /* We return the amount of time our caller should sleep
//        before needing to check in on us again       */
//     return(ret_time);
// }
//
// /**************************************************************************
//  *           TIME_MMSysTimeThread
//  */
// static DWORD __stdcall TIME_MMSysTimeThread(LPVOID arg)
// {
//     DWORD sleep_time;
//     DWORD rc;
//
//     TRACE("Starting main winmm thread\n");
//
//     /* FIXME:  As an optimization, we could have
//                this thread die when there are no more requests
//                pending, and then get recreated on the first
//                new event; it's not clear if that would be worth
//                it or not.                 */
//
//     while (! TIME_TimeToDie)
//     {
// 	sleep_time = TIME_MMSysTimeCallback();
//
//         if (sleep_time == 0)
//             continue;
//
//         rc = WaitForSingleObject(TIME_hWakeEvent, sleep_time);
//         if (rc != WAIT_TIMEOUT && rc != WAIT_OBJECT_0)
//         {
//             FIXME("Unexpected error %ld(%ld) in timer thread\n", rc, GetLastError());
//             break;
//         }
//     }
//     TRACE("Exiting main winmm thread\n");
//     return 0;
// }
//
// /**************************************************************************
//  * 				TIME_MMTimeStart
//  */
// void	TIME_MMTimeStart(void)
// {
//     if (!TIME_hMMTimer) {
// 	TIME_TimersList = NULL;
//         TIME_hWakeEvent = CreateEventW(NULL, FALSE, FALSE, NULL);
//         TIME_TimeToDie = FALSE;
// 	TIME_hMMTimer = CreateThread(NULL, 0, TIME_MMSysTimeThread, NULL, 0, NULL);
//         SetThreadPriority(TIME_hMMTimer, THREAD_PRIORITY_TIME_CRITICAL);
//     }
// }
//
// /**************************************************************************
//  * 				TIME_MMTimeStop
//  */
// void	TIME_MMTimeStop(void)
// {
//     if (TIME_hMMTimer) {
//
//         TIME_TimeToDie = TRUE;
//         SetEvent(TIME_hWakeEvent);
//
//         /* FIXME: in the worst case, we're going to wait 65 seconds here :-( */
// 	WaitForSingleObject(TIME_hMMTimer, INFINITE);
//
// 	CloseHandle(TIME_hMMTimer);
// 	CloseHandle(TIME_hWakeEvent);
// 	TIME_hMMTimer = 0;
//         TIME_TimersList = NULL;
//     }
// }
//
// /**************************************************************************
//  * 				timeGetSystemTime	[WINMM.@]
//  */
// MMRESULT WINAPI timeGetSystemTime(LPMMTIME lpTime, UINT wSize)
// {
//
//     if (wSize >= sizeof(*lpTime)) {
// 	lpTime->wType = TIME_MS;
// 	lpTime->u.ms = GetTickCount();
//
//     }
//
//     return 0;
// }
//
// /**************************************************************************
//  * 				TIME_SetEventInternal	[internal]
//  */
// WORD	TIME_SetEventInternal(UINT wDelay, UINT wResol,
//                               LPTIMECALLBACK lpFunc, DWORD dwUser, UINT wFlags)
// {
//     WORD 		wNewID = 0;
//     LPWINE_TIMERENTRY	lpNewTimer;
//     LPWINE_TIMERENTRY	lpTimer;
//
//     TRACE("(%u, %u, %p, %08lX, %04X);\n", wDelay, wResol, lpFunc, dwUser, wFlags);
//
//     if (wDelay < MMSYSTIME_MININTERVAL || wDelay > MMSYSTIME_MAXINTERVAL)
// 	return 0;
//
//     lpNewTimer = HeapAlloc(GetProcessHeap(), 0, sizeof(WINE_TIMERENTRY));
//     if (lpNewTimer == NULL)
// 	return 0;
//
//     TIME_MMTimeStart();
//
//     lpNewTimer->wDelay = wDelay;
//     lpNewTimer->dwTriggerTime = GetTickCount() + wDelay;
//
//     /* FIXME - wResol is not respected, although it is not clear
//                that we could change our precision meaningfully  */
//     lpNewTimer->wResol = wResol;
//     lpNewTimer->lpFunc = lpFunc;
//     lpNewTimer->dwUser = dwUser;
//     lpNewTimer->wFlags = wFlags;
//
//     EnterCriticalSection(&WINMM_cs);
//
//     if ((wFlags & TIME_KILL_SYNCHRONOUS) && !TIME_hKillEvent)
//         TIME_hKillEvent = CreateEventW(NULL, TRUE, TRUE, NULL);
//
//     for (lpTimer = TIME_TimersList; lpTimer != NULL; lpTimer = lpTimer->lpNext) {
// 	wNewID = max(wNewID, lpTimer->wTimerID);
//     }
//
//     lpNewTimer->lpNext = TIME_TimersList;
//     TIME_TimersList = lpNewTimer;
//     lpNewTimer->wTimerID = wNewID + 1;
//
//     LeaveCriticalSection(&WINMM_cs);
//
//     /* Wake the service thread in case there is work to be done */
//     SetEvent(TIME_hWakeEvent);
//
//     TRACE("=> %u\n", wNewID + 1);
//
//     return wNewID + 1;
// }
//
// /**************************************************************************
//  * 				timeSetEvent		[WINMM.@]
//  */
// MMRESULT WINAPI timeSetEvent(UINT wDelay, UINT wResol, LPTIMECALLBACK lpFunc,
//                             DWORD_PTR dwUser, UINT wFlags)
// {
//     return TIME_SetEventInternal(wDelay, wResol, lpFunc,
//                                  dwUser, wFlags);
// }
//
// /**************************************************************************
//  * 				timeKillEvent		[WINMM.@]
//  */
// MMRESULT WINAPI timeKillEvent(UINT wID)
// {
//     LPWINE_TIMERENTRY   lpSelf = NULL, *lpTimer;
//
//     TRACE("(%u)\n", wID);
//     EnterCriticalSection(&WINMM_cs);
//     /* remove WINE_TIMERENTRY from list */
//     for (lpTimer = &TIME_TimersList; *lpTimer; lpTimer = &(*lpTimer)->lpNext) {
// 	if (wID == (*lpTimer)->wTimerID) {
//             lpSelf = *lpTimer;
//             /* unlink timer of id 'wID' */
//             *lpTimer = (*lpTimer)->lpNext;
// 	    break;
// 	}
//     }
//     LeaveCriticalSection(&WINMM_cs);
//
//     if (!lpSelf)
//     {
//         WARN("wID=%u is not a valid timer ID\n", wID);
//         return MMSYSERR_INVALPARAM;
//     }
//     if (lpSelf->wFlags & TIME_KILL_SYNCHRONOUS)
//         WaitForSingleObject(TIME_hKillEvent, INFINITE);
//     HeapFree(GetProcessHeap(), 0, lpSelf);
//     return TIMERR_NOERROR;
// }
//
// /**************************************************************************
//  * 				timeGetDevCaps		[WINMM.@]
//  */
// MMRESULT WINAPI timeGetDevCaps(LPTIMECAPS lpCaps, UINT wSize)
// {
//     TRACE("(%p, %u)\n", lpCaps, wSize);
//
//     if (lpCaps == 0) {
//         WARN("invalid lpCaps\n");
//         return TIMERR_NOCANDO;
//     }
//
//     if (wSize < sizeof(TIMECAPS)) {
//         WARN("invalid wSize\n");
//         return TIMERR_NOCANDO;
//     }
//
//     lpCaps->wPeriodMin = MMSYSTIME_MININTERVAL;
//     lpCaps->wPeriodMax = MMSYSTIME_MAXINTERVAL;
//     return TIMERR_NOERROR;
// }
//
// /**************************************************************************
//  * 				timeBeginPeriod		[WINMM.@]
//  */
// MMRESULT WINAPI timeBeginPeriod(UINT wPeriod)
// {
//     if (wPeriod < MMSYSTIME_MININTERVAL || wPeriod > MMSYSTIME_MAXINTERVAL)
//         return TIMERR_NOCANDO;
//
//     /*  High resolution timer requested, use QPC */
//     if (wPeriod <= 5)
//     {
//         if (TIME_qpcFreq.QuadPart == 0)
//         {
//             LARGE_INTEGER freq;
//             if (QueryPerformanceFrequency(&freq) && freq.QuadPart >= 1000)
//                 InterlockedCompareExchange64(&TIME_qpcFreq.QuadPart, freq.QuadPart / 1000, 0);
//         }
//         InterlockedIncrement(&TIME_hiresRequests);
//     }
//
//     if (wPeriod > MMSYSTIME_MININTERVAL)
//     {
//         WARN("Stub; we set our timer resolution at minimum\n");
//     }
//
//     return 0;
// }
//
// /**************************************************************************
//  * 				timeEndPeriod		[WINMM.@]
//  */
// MMRESULT WINAPI timeEndPeriod(UINT wPeriod)
// {
//     if (wPeriod < MMSYSTIME_MININTERVAL || wPeriod > MMSYSTIME_MAXINTERVAL)
//         return TIMERR_NOCANDO;
//
//     /*  High resolution timer no longer requested: stop using QPC once nobody wants it */
//     if (wPeriod <= 5)
//     {
//         LONG n;
//         do
//         {
//             n = TIME_hiresRequests;
//             if (n <= 0)
//                 break;
//         } while (InterlockedCompareExchange(&TIME_hiresRequests, n - 1, n) != n);
//     }
//
//     if (wPeriod > MMSYSTIME_MININTERVAL)
//     {
//         WARN("Stub; we set our timer resolution at minimum\n");
//     }
//     return 0;
// }
//
// /**************************************************************************
//  * 				timeGetTime    [MMSYSTEM.607]
//  * 				timeGetTime    [WINMM.@]
//  */
// DWORD WINAPI timeGetTime(void)
// {
//     LARGE_INTEGER perfCount;
// #if defined(COMMENTOUTPRIORTODELETING)
//     DWORD       count;
//
//     /* FIXME: releasing the win16 lock here is a temporary hack (I hope)
//      * that lets mciavi.drv run correctly
//      */
//     if (pFnReleaseThunkLock) pFnReleaseThunkLock(&count);
//     if (pFnRestoreThunkLock) pFnRestoreThunkLock(count);
// #endif
//     /* Use QPC if a high-resolution timer was requested (<= 5ms). Read the frequency once. */
//     if (TIME_hiresRequests > 0)
//     {
//         LONGLONG freq = InterlockedCompareExchange64(&TIME_qpcFreq.QuadPart, 0, 0);
//         if (freq != 0)
//         {
//             QueryPerformanceCounter(&perfCount);
//             return (DWORD)(perfCount.QuadPart / freq);
//         }
//     }
//     /* Otherwise continue using GetTickCount */
//     return GetTickCount();
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
