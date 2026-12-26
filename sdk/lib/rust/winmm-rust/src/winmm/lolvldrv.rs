// rustconv-assembly: whole-tu
use crate::prelude::*;
use crate::winmm::driver::CloseDriver;
use crate::winmm::driver::DRIVER_FindFromHDrvr;
use crate::winmm::driver::OpenDriverA;
use core::ffi::c_void;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub static mut NT_MME_DRIVERS32_KEY: [::core::ffi::c_char; 55] = unsafe {
    ::core::mem::transmute::<[u8; 55], [::core::ffi::c_char; 55]>(
        *b"SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\Drivers32\0",
    )
};

pub static mut NT_MME_DRIVERS_KEY: [::core::ffi::c_char; 53] = unsafe {
    ::core::mem::transmute::<[u8; 53], [::core::ffi::c_char; 53]>(
        *b"SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\Drivers\0",
    )
};

static mut MMDrvsHi: ::core::ffi::c_int = 0;

static mut MMDrvs: [WINE_MM_DRIVER; 8] = [tagWINE_MM_DRIVER {
    hDriver: ::core::ptr::null::<HDRVR__>() as *mut HDRVR__,
    drvname: ::core::ptr::null::<CHAR>() as *mut CHAR,
    _bitfield_1: __BindgenBitfieldUnit::new([0; 1]),
    parts: [tagWINE_MM_DRIVER_PART {
        nIDMin: 0,
        nIDMax: 0,
        fnMessage32: None,
    }; 6],
}; 8];

static mut MM_MLDrvs: [LPWINE_MLD; 40] =
    [::core::ptr::null::<tagWINE_MLD>() as *mut tagWINE_MLD; 40];

pub const MAX_MM_MLDRVS: usize = (::core::mem::size_of::<[LPWINE_MLD; 40]>() as usize)
    .wrapping_div(::core::mem::size_of::<LPWINE_MLD>() as usize);

static mut llTypes: [WINE_LLTYPE; 6] = [
    tagWINE_LLTYPE {
        typestr: b"Aux\0" as *const u8 as LPCSTR,
        bSupportMapper: 1 as BOOL,
        wMaxId: 0 as UINT,
        lpMlds: ::core::ptr::null::<tagWINE_MLD>() as *mut tagWINE_MLD,
        nMapper: -(1 as ::core::ffi::c_int),
    },
    tagWINE_LLTYPE {
        typestr: b"Mixer\0" as *const u8 as LPCSTR,
        bSupportMapper: 0 as BOOL,
        wMaxId: 0 as UINT,
        lpMlds: ::core::ptr::null::<tagWINE_MLD>() as *mut tagWINE_MLD,
        nMapper: -(1 as ::core::ffi::c_int),
    },
    tagWINE_LLTYPE {
        typestr: b"MidiIn\0" as *const u8 as LPCSTR,
        bSupportMapper: 1 as BOOL,
        wMaxId: 0 as UINT,
        lpMlds: ::core::ptr::null::<tagWINE_MLD>() as *mut tagWINE_MLD,
        nMapper: -(1 as ::core::ffi::c_int),
    },
    tagWINE_LLTYPE {
        typestr: b"MidiOut\0" as *const u8 as LPCSTR,
        bSupportMapper: 1 as BOOL,
        wMaxId: 0 as UINT,
        lpMlds: ::core::ptr::null::<tagWINE_MLD>() as *mut tagWINE_MLD,
        nMapper: -(1 as ::core::ffi::c_int),
    },
    tagWINE_LLTYPE {
        typestr: b"WaveIn\0" as *const u8 as LPCSTR,
        bSupportMapper: 1 as BOOL,
        wMaxId: 0 as UINT,
        lpMlds: ::core::ptr::null::<tagWINE_MLD>() as *mut tagWINE_MLD,
        nMapper: -(1 as ::core::ffi::c_int),
    },
    tagWINE_LLTYPE {
        typestr: b"WaveOut\0" as *const u8 as LPCSTR,
        bSupportMapper: 1 as BOOL,
        wMaxId: 0 as UINT,
        lpMlds: ::core::ptr::null::<tagWINE_MLD>() as *mut tagWINE_MLD,
        nMapper: -(1 as ::core::ffi::c_int),
    },
];

pub type WINE_LLTYPE = tagWINE_LLTYPE;
#[no_mangle]
pub unsafe extern "C" fn MMDRV_GetNum(type_0: UINT) -> UINT {
    assert!(type_0 < MMDRV_MAX as UINT);
    return llTypes[type_0 as usize].wMaxId;
}

/// The *GetNumDevs entry points. MMDRV_Init runs once, at process attach, and a driver that
/// cannot load then (wdmaud.drv, while sysaudio and the sound card are not up yet) is not tried
/// again. On a boot where PnP installs the card after logon, explorer started before it and would
/// have no device for as long as it runs. So when a type has no devices, run MMDRV_Init again:
/// MMDRV_Install skips every driver already loaded (by name), and MMDRV_InitPerType appends the
/// new one's IDs and rebuilds the translation tables. At most once a second, so a machine without
/// audio does not reload drivers on every query: who is told of a new device inside that second
/// has to ask again after it (explorer's OnWinMMDeviceChange does). MMDRV_Alloc's own count check
/// keeps to MMDRV_GetNum.
pub fn MMDRV_GetNumRescan(type_0: UINT) -> UINT {
    // Milliseconds of the last rescan, never 0 once there was one. Only used under WINMM_cs.
    static LAST_RESCAN: AtomicU32 = AtomicU32::new(0);

    // SAFETY: MMDRV_GetNum checks the type. DllMain set WINMM_cs up before any caller could get
    // here, and MMDRV_Init only runs under it.
    unsafe {
        let count = MMDRV_GetNum(type_0);
        if count != 0 {
            return count;
        }

        EnterCriticalSection(&raw mut WINMM_cs);
        let now = GetTickCount();
        let last = LAST_RESCAN.load(Relaxed);
        if last == 0 || now.wrapping_sub(last) >= 1000 {
            LAST_RESCAN.store(now.max(1), Relaxed);
            MMDRV_Init();
        }
        LeaveCriticalSection(&raw mut WINMM_cs);
        MMDRV_GetNum(type_0)
    }
}
#[no_mangle]
pub unsafe extern "C" fn MMDRV_Message(mld: LPWINE_MLD, wMsg: UINT, dwParam1: DWORD_PTR, dwParam2: DWORD_PTR) -> DWORD {
    let mut lpDrv: LPWINE_MM_DRIVER = core::ptr::null_mut();
    let mut ret: DWORD = 0;
    let mut part: *mut WINE_MM_DRIVER_PART = core::ptr::null_mut();
    let llType: *mut WINE_LLTYPE =
        (&raw mut llTypes as *mut WINE_LLTYPE).offset((*mld).type_ as isize);
    let mut devID: ::core::ffi::c_int = 0;

    WINE_TRACE!("(%s %u %u 0x%08lx 0x%08lx 0x%08lx)\n", llTypes[(*mld).type_ as usize].typestr, (*mld).uDeviceID, wMsg, (*mld).dwDriverInstance, dwParam1, dwParam2);

    if (*mld).uDeviceID == (-(1 as ::core::ffi::c_int)) as UINT16 as UINT {
        if (*llType).bSupportMapper == 0 {
            WINE_WARN!("uDev=-1 requested on non-mappable ll type %s\n", llTypes[(*mld).type_ as usize].typestr);
            return MMSYSERR_BADDEVICEID as DWORD;
        }
        devID = -(1 as ::core::ffi::c_int);
    } else {
        if (*mld).uDeviceID >= (*llType).wMaxId {
            WINE_WARN!("uDev(%u) requested >= max (%d)\n", (*mld).uDeviceID, (*llType).wMaxId);
            return MMSYSERR_BADDEVICEID as DWORD;
        }
        devID = (*mld).uDeviceID as ::core::ffi::c_int;
    }

    lpDrv = (&raw mut MMDrvs as *mut WINE_MM_DRIVER).offset((*mld).mmdIndex as isize)
        as LPWINE_MM_DRIVER;
    part = (&raw mut (*lpDrv).parts as *mut WINE_MM_DRIVER_PART).offset((*mld).type_ as isize);

    assert!((*part).fnMessage32.is_some());

    WINE_TRACE!("Calling message(dev=%u msg=%u usr=0x%08lx p1=0x%08lx p2=0x%08lx)\n", (*mld).uDeviceID, wMsg, (*mld).dwDriverInstance, dwParam1, dwParam2);

    ret = (*part).fnMessage32.unwrap_unchecked()(
        (*mld).uDeviceID,
        wMsg,
        (*mld).dwDriverInstance,
        dwParam1,
        dwParam2,
    );

    WINE_TRACE!("=> %s\n", WINMM_ErrorToString(ret as MMRESULT));

    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn MMDRV_Alloc(size: UINT, type_0: UINT, hndl: LPHANDLE, dwFlags: *mut DWORD, dwCallback: *mut DWORD_PTR, dwInstance: *mut DWORD_PTR) -> LPWINE_MLD {
    let mut mld: LPWINE_MLD = HeapAlloc(GetProcessHeap(), HEAP_ZERO_MEMORY as DWORD, size as SIZE_T) as LPWINE_MLD;
    if mld.is_null() {
        return core::ptr::null_mut();
    }
    let mut i: UINT_PTR = 0 as UINT_PTR;
    while (i as usize) < MAX_MM_MLDRVS as usize {
        if MM_MLDrvs[i as usize].is_null() {
            break;
        }
        i = i.wrapping_add(1);
    }
    if (i as usize) == MAX_MM_MLDRVS as usize {
        ERR!(b"Too many open drivers\n\0".as_ptr() as PCHAR);
        HeapFree(GetProcessHeap(), 0 as DWORD, mld as PVOID);
        return core::ptr::null_mut();
    }
    MM_MLDrvs[i as usize] = mld;
    *hndl = (i | 0x8000 as UINT_PTR) as HANDLE;

    (*mld).type_ = type_0;
    if ((*hndl as UINT_PTR) < MMDRV_GetNum(type_0) as UINT_PTR)
        || ((*hndl as UINT_PTR) >> 16 != 0)
    {
        ERR!(b"Shouldn't happen. Bad allocation scheme\n\0".as_ptr() as PCHAR);
    }

    (*mld).dwFlags = HIWORD!(*dwFlags) as WORD;
    (*mld).dwCallback = *dwCallback;
    (*mld).dwClientInstance = *dwInstance;

    mld
}
#[no_mangle]
pub unsafe extern "C" fn MMDRV_Free(hndl: HANDLE, mld: LPWINE_MLD) {
    if (hndl as UINT_PTR) & (0x8000 as UINT_PTR) != 0 {
        let idx: UINT_PTR = (hndl as UINT_PTR) & !(0x8000 as UINT_PTR);
        if (idx as usize) < core::mem::size_of_val(&MM_MLDrvs) / core::mem::size_of_val(&MM_MLDrvs[0]) {
            MM_MLDrvs[idx as usize] = core::ptr::null_mut();
            HeapFree(GetProcessHeap(), 0, mld as PVOID);
            return;
        }
    }
    ERR!(b"Bad Handle %p at %p (not freed)\n\0".as_ptr() as PCHAR, hndl, mld);
}
#[no_mangle]
pub unsafe extern "C" fn MMDRV_Open(mld: LPWINE_MLD, wMsg: UINT, dwParam1: DWORD_PTR, dwFlags: DWORD) -> DWORD {
    let mut dwRet: DWORD = MMSYSERR_BADDEVICEID as DWORD;
    let mut dwInstance: DWORD_PTR = 0;
    let llType: *mut WINE_LLTYPE =
        (&raw mut llTypes as *mut WINE_LLTYPE).offset((*mld).type_ as isize);

    (*mld).dwDriverInstance = &raw mut dwInstance as DWORD_PTR;

    if (*mld).uDeviceID == ((-(1 as i64)) as UINT)
        || (*mld).uDeviceID == ((-(1 as i64)) as UINT16 as UINT)
    {
        if (*llType).bSupportMapper != 0 {
            if (*llType).nMapper == -(1 as i32) {
                (*mld).uDeviceID = 0 as UINT;
                while (*mld).uDeviceID < (*llType).wMaxId {
                    dwRet = MMDRV_Open(mld, wMsg, dwParam1, dwFlags);
                    if dwRet == MMSYSERR_NOERROR as DWORD {
                        dwInstance = (*mld).dwDriverInstance;
                        break;
                    } else {
                        (*mld).uDeviceID = (*mld).uDeviceID.wrapping_add(1);
                    }
                }
            } else {
                (*mld).uDeviceID = ((-(1 as i64)) as UINT16) as UINT;
                (*mld).mmdIndex =
                    (*(*llType).lpMlds.offset(-(1 as isize))).mmdIndex;
                dwRet = MMDRV_Message(mld, wMsg, dwParam1, dwFlags as DWORD_PTR);
            }
        }
    } else if (*mld).uDeviceID < (*llType).wMaxId {
        (*mld).mmdIndex = (*(*llType).lpMlds.offset((*mld).uDeviceID as isize)).mmdIndex;
        dwRet = MMDRV_Message(mld, wMsg, dwParam1, dwFlags as DWORD_PTR);
    }

    if dwRet == MMSYSERR_NOERROR as DWORD {
        (*mld).dwDriverInstance = dwInstance;
    }
    return dwRet;
}
#[no_mangle]
pub unsafe extern "C" fn MMDRV_Close(mld: LPWINE_MLD, wMsg: UINT) -> DWORD {
    return MMDRV_Message(mld, wMsg, 0, 0);
}
unsafe extern "C" fn MMDRV_GetByID(uDevID: UINT, type_: UINT) -> LPWINE_MLD {
    if uDevID < (*(&raw mut llTypes))[type_ as usize].wMaxId {
        return (*(&raw mut llTypes))[type_ as usize].lpMlds.offset(uDevID as isize);
    }
    if (uDevID == ((1 as u16).wrapping_neg() as UINT16) as UINT
        || uDevID == (1 as u32).wrapping_neg() as UINT)
        && (*(&raw mut llTypes))[type_ as usize].nMapper != -(1)
    {
        return (*(&raw mut llTypes))[type_ as usize].lpMlds.offset(-(1) as isize);
    }
    core::ptr::null_mut()
}
#[no_mangle]
pub unsafe extern "C" fn MMDRV_Get(_hndl: HANDLE, type_: UINT, bCanBeID: BOOL) -> LPWINE_MLD {
    let mut mld: LPWINE_MLD = core::ptr::null_mut::<tagWINE_MLD>();
    let hndl: UINT_PTR = _hndl as UINT_PTR;

    assert!(type_ < MMDRV_MAX);

    if hndl >= llTypes[type_ as usize].wMaxId as UINT_PTR
        && hndl != (-(1 as i32)) as UINT16 as UINT_PTR
        && hndl != (-(1 as i32)) as UINT as UINT_PTR
    {
        if (hndl & (0x8000 as UINT_PTR)) != 0 {
            let idx: UINT = (hndl & !(0x8000 as UINT_PTR)) as UINT;
            if (idx as usize)
                < (core::mem::size_of::<[LPWINE_MLD; 40]>()
                    / core::mem::size_of_val(&MM_MLDrvs[0 as usize]))
            {
                // lolvldrv.c: __TRY { ... } __EXCEPT_PAGE_FAULT { mld = NULL; }
                mld = ntdll_sys::seh::page_fault_try(|| {
                    let m = MM_MLDrvs[idx as usize];
                    if !m.is_null() && (*m).type_ != type_ {
                        core::ptr::null_mut::<tagWINE_MLD>()
                    } else {
                        m
                    }
                })
                .unwrap_or(core::ptr::null_mut::<tagWINE_MLD>());
            }
        }
    }

    if mld.is_null() && bCanBeID != 0 {
        mld = MMDRV_GetByID(hndl as UINT, type_);
    }

    mld
}
#[no_mangle]
pub unsafe extern "C" fn MMDRV_GetRelated(hndl: HANDLE, srcType: UINT, bSrcCanBeID: BOOL, dstType: UINT) -> LPWINE_MLD {
    let mld: LPWINE_MLD = MMDRV_Get(hndl, srcType, bSrcCanBeID);
    if !mld.is_null() {
        let drv = (&raw mut MMDrvs as *mut WINE_MM_DRIVER).offset((*mld).mmdIndex as isize);
        let part: *mut WINE_MM_DRIVER_PART =
            (&raw mut (*drv).parts as *mut WINE_MM_DRIVER_PART).offset(dstType as isize);
        if (*part).nIDMin < (*part).nIDMax {
            return MMDRV_GetByID((*part).nIDMin as UINT, dstType);
        }
    }
    core::ptr::null_mut()
}
#[no_mangle]
pub unsafe extern "C" fn MMDRV_PhysicalFeatures(mut mld: LPWINE_MLD, mut uMsg: UINT, mut dwParam1: DWORD_PTR, mut dwParam2: DWORD_PTR) -> UINT {
    let mut lpDrv: *mut WINE_MM_DRIVER =
        (&raw mut MMDrvs as *mut WINE_MM_DRIVER).offset((*mld).mmdIndex as isize);
    match uMsg {
        DRV_QUERYDRVENTRY => {
            lstrcpynA(
                dwParam1 as LPSTR,
                (*lpDrv).drvname as LPCSTR,
                LOWORD!(dwParam2) as ::core::ffi::c_int,
            );
        }
        DRV_QUERYDEVNODE => {
            *(dwParam1 as LPDWORD) = 0 as DWORD;
        }
        DRV_QUERYNAME => {
            WARN!("NIY QueryName\n");
        }
        DRV_QUERYDRIVERIDS => {
            WARN!("NIY call VxD\n");
        }
        DRV_QUERYMAPPABLE => {
            return if (*lpDrv).bIsMapper() != 0 {
                2 as UINT
            } else {
                0 as UINT
            };
        }
        DRVM_MAPPER_PREFERRED_GET => {
            if dwParam1 == 0 || dwParam2 == 0 {
                return MMSYSERR_INVALPARAM as UINT;
            }
            *(dwParam1 as LPDWORD) = -(1 as ::core::ffi::c_int) as DWORD;
            *(dwParam2 as LPDWORD) = 0 as DWORD;
        }
        DRV_QUERYDEVICEINTERFACE | DRV_QUERYDEVICEINTERFACESIZE => {
            return MMDRV_Message(mld, uMsg, dwParam1, dwParam2) as UINT;
        }
        DRV_QUERYDSOUNDIFACE | DRV_QUERYDSOUNDDESC => {
            return MMDRV_Message(mld, uMsg, dwParam1, dwParam2) as UINT;
        }
        _ => {
            WARN!("Unknown call %04x\n");
            return MMSYSERR_INVALPARAM as UINT;
        }
    }
    return 0 as UINT;
}
unsafe extern "C" fn MMDRV_InitPerType(lpDrv: LPWINE_MM_DRIVER, type_0: UINT, wMsg: UINT) -> BOOL {
    let part: *mut WINE_MM_DRIVER_PART = core::ptr::addr_of_mut!((*lpDrv).parts[type_0 as usize]);
    let mut ret: DWORD = 0;
    let mut count: UINT = 0;
    let mut i: core::ffi::c_int = 0;
    let mut k: core::ffi::c_int = 0;

    (*part).nIDMax = 0;
    (*part).nIDMin = (*part).nIDMax;

    if let Some(fnMessage32) = (*part).fnMessage32 {
        ret = fnMessage32(
            0,
            DRVM_INIT,
            0,
            0,
            0,
        );
        TRACE!(
            b"DRVM_INIT => %s\n\0".as_ptr() as LPCSTR,
            WINMM_ErrorToString(ret as MMRESULT),
        );
        count = fnMessage32(
            0,
            wMsg,
            0,
            0,
            0,
        ) as UINT;
    } else {
        return (FALSE) as BOOL;
    }

    TRACE!(
        b"Got %u dev for (%s:%s)\n\0".as_ptr() as LPCSTR,
        count,
        (*lpDrv).drvname,
        llTypes[type_0 as usize].typestr,
    );

    if HIWORD!(count) != 0 {
        return (FALSE) as BOOL;
    }

    if (*lpDrv).bIsMapper() != 0 {
        if llTypes[type_0 as usize].nMapper != -1 {
            ERR!(
                b"Two mappers for type %s (%d, %s)\n\0".as_ptr() as LPCSTR,
                llTypes[type_0 as usize].typestr,
                llTypes[type_0 as usize].nMapper,
                (*lpDrv).drvname,
            );
        }
        if count > 1 {
            ERR!(
                b"Strange: mapper with %d > 1 devices\n\0".as_ptr() as LPCSTR,
                count,
            );
        }
        llTypes[type_0 as usize].nMapper = MMDrvsHi;
    } else {
        if count == 0 {
            return (FALSE) as BOOL;
        }
        (*part).nIDMin = llTypes[type_0 as usize].wMaxId as core::ffi::c_int;
        llTypes[type_0 as usize].wMaxId = llTypes[type_0 as usize].wMaxId.wrapping_add(count);
        (*part).nIDMax = llTypes[type_0 as usize].wMaxId as core::ffi::c_int;
    }

    TRACE!(
        b"Setting min=%d max=%d (ttop=%d) for (%s:%s)\n\0".as_ptr() as LPCSTR,
        (*part).nIDMin,
        (*part).nIDMax,
        llTypes[type_0 as usize].wMaxId,
        (*lpDrv).drvname,
        llTypes[type_0 as usize].typestr,
    );

    if !llTypes[type_0 as usize].lpMlds.is_null() {
        llTypes[type_0 as usize].lpMlds = (HeapReAlloc(
            GetProcessHeap(),
            0,
            llTypes[type_0 as usize].lpMlds.offset(-(1)) as PVOID,
            (core::mem::size_of::<WINE_MLD>() as SIZE_T)
                .wrapping_mul(llTypes[type_0 as usize].wMaxId.wrapping_add(1) as SIZE_T),
        ) as LPWINE_MLD)
            .offset(1);
    } else {
        llTypes[type_0 as usize].lpMlds = (HeapAlloc(
            GetProcessHeap(),
            0,
            (core::mem::size_of::<WINE_MLD>() as SIZE_T)
                .wrapping_mul(llTypes[type_0 as usize].wMaxId.wrapping_add(1) as SIZE_T),
        ) as LPWINE_MLD)
            .offset(1);
    }

    if llTypes[type_0 as usize].nMapper != -1 {
        TRACE!(
            b"%s:Trans[%d] -> %s\n\0".as_ptr() as LPCSTR,
            llTypes[type_0 as usize].typestr,
            -1,
            MMDrvs[llTypes[type_0 as usize].nMapper as usize].drvname,
        );
        (*llTypes[type_0 as usize].lpMlds.offset(-(1))).uDeviceID =
            (1 as u16).wrapping_neg() as UINT16 as UINT;
        (*llTypes[type_0 as usize].lpMlds.offset(-(1))).type_ = type_0;
        (*llTypes[type_0 as usize].lpMlds.offset(-(1))).mmdIndex =
            llTypes[type_0 as usize].nMapper as UINT;
        (*llTypes[type_0 as usize].lpMlds.offset(-(1))).dwDriverInstance =
            0;
    }

    k = 0;
    i = k;
    while i <= MMDrvsHi {
        while MMDrvs[i as usize].parts[type_0 as usize].nIDMin <= k
            && k < MMDrvs[i as usize].parts[type_0 as usize].nIDMax
        {
            TRACE!(
                b"%s:Trans[%d] -> %s\n\0".as_ptr() as LPCSTR,
                llTypes[type_0 as usize].typestr,
                k,
                MMDrvs[i as usize].drvname,
            );
            (*llTypes[type_0 as usize].lpMlds.offset(k as isize)).uDeviceID = k as UINT;
            (*llTypes[type_0 as usize].lpMlds.offset(k as isize)).type_ = type_0;
            (*llTypes[type_0 as usize].lpMlds.offset(k as isize)).mmdIndex = i as UINT;
            (*llTypes[type_0 as usize].lpMlds.offset(k as isize)).dwDriverInstance =
                0;
            k += 1;
        }
        i += 1;
    }
    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn MMDRV_Install(drvRegName: LPCSTR, drvFileName: LPCSTR, bIsMapper: BOOL) -> BOOL {
    let mut i: ::core::ffi::c_int = 0;
    let mut count: ::core::ffi::c_int = 0;
    let lpDrv: LPWINE_MM_DRIVER =
        (&raw mut MMDrvs as *mut WINE_MM_DRIVER).offset(MMDrvsHi as isize) as LPWINE_MM_DRIVER;
    let mut d: LPWINE_DRIVER = core::ptr::null_mut();
    let mut func: WINEMM_msgFunc32 = None;

    TRACE!(
        b"('%s', '%s', mapper=%c);\n\0".as_ptr() as *const ::core::ffi::c_char,
        drvRegName,
        drvFileName,
        if bIsMapper != 0 { 'Y' as ::core::ffi::c_int } else { 'N' as ::core::ffi::c_int },
    );

    while i < MMDrvsHi {
        if strcmp(
            drvRegName as *const ::core::ffi::c_char,
            MMDrvs[i as usize].drvname as *const ::core::ffi::c_char,
        ) == 0
        {
            return (FALSE) as BOOL;
        }
        i += 1;
    }

    assert!(
        (MMDrvsHi as usize)
            <= (core::mem::size_of::<[WINE_MM_DRIVER; 8]>()
                / core::mem::size_of_val(&(*core::ptr::addr_of!(MMDrvs))[0 as usize])),
    );

    memset(
        lpDrv as *mut ::core::ffi::c_void,
        0,
        core::mem::size_of::<WINE_MM_DRIVER>() as usize,
    );

    (*lpDrv).hDriver = OpenDriverA(
        drvFileName,
        core::ptr::null(),
        0,
    );
    if (*lpDrv).hDriver.is_null() {
        WARN!(
            b"Couldn't open driver '%s'\n\0".as_ptr() as *const ::core::ffi::c_char,
            drvFileName,
        );
        return (FALSE) as BOOL;
    }

    d = DRIVER_FindFromHDrvr((*lpDrv).hDriver);

    if {
        d = DRIVER_FindFromHDrvr((*lpDrv).hDriver);
        d.is_null()
    } {
        CloseDriver(
            (*lpDrv).hDriver,
            0,
            0,
        );
        WARN!(
            b"Couldn't get the WINE internal structure for driver '%s'\n\0".as_ptr()
                as *const ::core::ffi::c_char,
            drvFileName,
        );
        return (FALSE) as BOOL;
    }

    if !(*d).hModule.is_null() {
        func = core::mem::transmute::<FARPROC, WINEMM_msgFunc32>(GetProcAddress(
            (*d).hModule as HINSTANCE,
            b"auxMessage\0".as_ptr() as LPCSTR,
        ));
        if func.is_some() {
            (*lpDrv).parts[MMDRV_AUX as usize].fnMessage32 = func;
            count += 1;
            TRACE!(
                b"Got %d bit func '%s'\n\0".as_ptr() as *const ::core::ffi::c_char,
                32 as ::core::ffi::c_int,
                b"auxMessage\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }

        func = core::mem::transmute::<FARPROC, WINEMM_msgFunc32>(GetProcAddress(
            (*d).hModule as HINSTANCE,
            b"mxdMessage\0".as_ptr() as LPCSTR,
        ));
        if func.is_some() {
            (*lpDrv).parts[MMDRV_MIXER as usize].fnMessage32 = func;
            count += 1;
            TRACE!(
                b"Got %d bit func '%s'\n\0".as_ptr() as *const ::core::ffi::c_char,
                32 as ::core::ffi::c_int,
                b"mxdMessage\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }

        func = core::mem::transmute::<FARPROC, WINEMM_msgFunc32>(GetProcAddress(
            (*d).hModule as HINSTANCE,
            b"midMessage\0".as_ptr() as LPCSTR,
        ));
        if func.is_some() {
            (*lpDrv).parts[MMDRV_MIDIIN as usize].fnMessage32 = func;
            count += 1;
            TRACE!(
                b"Got %d bit func '%s'\n\0".as_ptr() as *const ::core::ffi::c_char,
                32 as ::core::ffi::c_int,
                b"midMessage\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }

        func = core::mem::transmute::<FARPROC, WINEMM_msgFunc32>(GetProcAddress(
            (*d).hModule as HINSTANCE,
            b"modMessage\0".as_ptr() as LPCSTR,
        ));
        if func.is_some() {
            (*lpDrv).parts[MMDRV_MIDIOUT as usize].fnMessage32 = func;
            count += 1;
            TRACE!(
                b"Got %d bit func '%s'\n\0".as_ptr() as *const ::core::ffi::c_char,
                32 as ::core::ffi::c_int,
                b"modMessage\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }

        func = core::mem::transmute::<FARPROC, WINEMM_msgFunc32>(GetProcAddress(
            (*d).hModule as HINSTANCE,
            b"widMessage\0".as_ptr() as LPCSTR,
        ));
        if func.is_some() {
            (*lpDrv).parts[MMDRV_WAVEIN as usize].fnMessage32 = func;
            count += 1;
            TRACE!(
                b"Got %d bit func '%s'\n\0".as_ptr() as *const ::core::ffi::c_char,
                32 as ::core::ffi::c_int,
                b"widMessage\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }

        func = core::mem::transmute::<FARPROC, WINEMM_msgFunc32>(GetProcAddress(
            (*d).hModule as HINSTANCE,
            b"wodMessage\0".as_ptr() as LPCSTR,
        ));
        if func.is_some() {
            (*lpDrv).parts[MMDRV_WAVEOUT as usize].fnMessage32 = func;
            count += 1;
            TRACE!(
                b"Got %d bit func '%s'\n\0".as_ptr() as *const ::core::ffi::c_char,
                32 as ::core::ffi::c_int,
                b"wodMessage\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
    }

    if count == 0 {
        CloseDriver(
            (*lpDrv).hDriver,
            0,
            0,
        );
        WARN!(b"No message functions found\n\0".as_ptr() as *const ::core::ffi::c_char);
        return (FALSE) as BOOL;
    }

    (*lpDrv).set_bIsMapper(bIsMapper as ::core::ffi::c_uint);
    (*lpDrv).drvname = strcpy(
        HeapAlloc(
            GetProcessHeap(),
            0,
            (strlen(drvRegName as *const ::core::ffi::c_char) as SIZE_T)
                + (1 as SIZE_T),
        ) as *mut ::core::ffi::c_char,
        drvRegName as *const ::core::ffi::c_char,
    ) as LPSTR;

    i = 0;
    if MMDRV_InitPerType(lpDrv, MMDRV_AUX, AUXDM_GETNUMDEVS) != 0 {
        i = 1;
    }
    if MMDRV_InitPerType(lpDrv, MMDRV_MIXER, MXDM_GETNUMDEVS) != 0 {
        i = 1;
    }
    if MMDRV_InitPerType(lpDrv, MMDRV_MIDIIN, MIDM_GETNUMDEVS) != 0 {
        i = 1;
    }
    if MMDRV_InitPerType(lpDrv, MMDRV_MIDIOUT, MODM_GETNUMDEVS) != 0 {
        i = 1;
    }
    if MMDRV_InitPerType(lpDrv, MMDRV_WAVEIN, WIDM_GETNUMDEVS) != 0 {
        i = 1;
    }
    if MMDRV_InitPerType(lpDrv, MMDRV_WAVEOUT, WODM_GETNUMDEVS) != 0 {
        i = 1;
    }
    if i == 0 {
        CloseDriver(
            (*lpDrv).hDriver,
            0,
            0,
        );
        HeapFree(
            GetProcessHeap(),
            0 as DWORD,
            (*lpDrv).drvname as PVOID,
        );
        WARN!(b"Driver initialization failed\n\0".as_ptr() as *const ::core::ffi::c_char);
        return (FALSE) as BOOL;
    }

    MMDrvsHi += 1;

    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn MMDRV_Init() -> BOOL {
    let mut driver_count: INT = 0;

    driver_count += LoadRegistryMMEDrivers((NT_MME_DRIVERS_KEY).as_mut_ptr()) as INT;
    driver_count += LoadRegistryMMEDrivers((NT_MME_DRIVERS32_KEY).as_mut_ptr()) as INT;

    return (TRUE) as BOOL;
}
unsafe extern "C" fn MMDRV_ExitPerType(mut lpDrv: LPWINE_MM_DRIVER, mut type_0: UINT) -> BOOL {
    let part: *mut WINE_MM_DRIVER_PART = (*lpDrv).parts.as_mut_ptr().add(type_0 as usize);
    let mut ret: DWORD = 0;
    WINE_TRACE!("(%p, %04x)\n", lpDrv, type_0);
    if let Some(f) = (*part).fnMessage32 {
        ret = f(
            0,
            DRVM_EXIT,
            0,
            0,
            0,
        );
        WINE_TRACE!("DRVM_EXIT => %s\n", WINMM_ErrorToString(ret as MMRESULT));
    }
    (TRUE as i32)
}
#[no_mangle]
pub unsafe extern "C" fn MMDRV_Exit() {
    let mut i: core::ffi::c_uint = 0 as core::ffi::c_uint;
    TRACE!(b"()\n\0".as_ptr() as PCHAR);
    let mm_len: usize = core::mem::size_of::<[LPWINE_MLD; 40]>()
        / core::mem::size_of::<LPWINE_MLD>();
    while (i as usize) < mm_len {
        if !(*core::ptr::addr_of!(MM_MLDrvs))[i as usize].is_null() {
            FIXME!(b"Closing while ll-driver open\n\0".as_ptr() as PCHAR);
        }
        i = i.wrapping_add(1);
    }

    i = MMDrvsHi as core::ffi::c_uint;
    loop {
        let old = i;
        i = i.wrapping_sub(1);
        if !(old > 0 as core::ffi::c_uint) {
            break;
        }
        let drv: LPWINE_MM_DRIVER = (&raw mut MMDrvs as *mut WINE_MM_DRIVER).add(i as usize);
        MMDRV_ExitPerType(drv, MMDRV_AUX as UINT);
        MMDRV_ExitPerType(drv, MMDRV_MIXER as UINT);
        MMDRV_ExitPerType(drv, MMDRV_MIDIIN as UINT);
        MMDRV_ExitPerType(drv, MMDRV_MIDIOUT as UINT);
        MMDRV_ExitPerType(drv, MMDRV_WAVEIN as UINT);
        MMDRV_ExitPerType(drv, MMDRV_WAVEOUT as UINT);
        CloseDriver(
            (*drv).hDriver,
            0 as LPARAM,
            0 as LPARAM,
        );
    }

    if !(*core::ptr::addr_of!(llTypes))[MMDRV_AUX as usize].lpMlds.is_null() {
        HeapFree(
            GetProcessHeap(),
            0 as DWORD,
            (*core::ptr::addr_of!(llTypes))[MMDRV_AUX as usize]
                .lpMlds
                .offset(-(1 as isize)) as PVOID,
        );
    }
    if !(*core::ptr::addr_of!(llTypes))[MMDRV_MIXER as usize].lpMlds.is_null() {
        HeapFree(
            GetProcessHeap(),
            0 as DWORD,
            (*core::ptr::addr_of!(llTypes))[MMDRV_MIXER as usize]
                .lpMlds
                .offset(-(1 as isize)) as PVOID,
        );
    }
    if !(*core::ptr::addr_of!(llTypes))[MMDRV_MIDIIN as usize].lpMlds.is_null() {
        HeapFree(
            GetProcessHeap(),
            0 as DWORD,
            (*core::ptr::addr_of!(llTypes))[MMDRV_MIDIIN as usize]
                .lpMlds
                .offset(-(1 as isize)) as PVOID,
        );
    }
    if !(*core::ptr::addr_of!(llTypes))[MMDRV_MIDIOUT as usize].lpMlds.is_null() {
        HeapFree(
            GetProcessHeap(),
            0 as DWORD,
            (*core::ptr::addr_of!(llTypes))[MMDRV_MIDIOUT as usize]
                .lpMlds
                .offset(-(1 as isize)) as PVOID,
        );
    }
    if !(*core::ptr::addr_of!(llTypes))[MMDRV_WAVEIN as usize].lpMlds.is_null() {
        HeapFree(
            GetProcessHeap(),
            0 as DWORD,
            (*core::ptr::addr_of!(llTypes))[MMDRV_WAVEIN as usize]
                .lpMlds
                .offset(-(1 as isize)) as PVOID,
        );
    }
    if !(*core::ptr::addr_of!(llTypes))[MMDRV_WAVEOUT as usize].lpMlds.is_null() {
        HeapFree(
            GetProcessHeap(),
            0 as DWORD,
            (*core::ptr::addr_of!(llTypes))[MMDRV_WAVEOUT as usize]
                .lpMlds
                .offset(-(1 as isize)) as PVOID,
        );
    }
}


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /* -*- tab-width: 8; c-basic-offset: 4 -*- */
//
// /*
//  * MMSYSTEM low level drivers handling functions
//  *
//  * Copyright 1999 Eric Pouech
//  * Modified for use with ReactOS by Andrew Greenwood, 2007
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
// WINE_DEFAULT_DEBUG_CHANNEL(winmm);
//
// /* each known type of driver has an instance of this structure */
// typedef struct tagWINE_LLTYPE {
//     /* those attributes depend on the specification of the type */
//     LPCSTR		typestr;	/* name (for debugging) */
//     BOOL		bSupportMapper;	/* if type is allowed to support mapper */
//     /* those attributes reflect the loaded/current situation for the type */
//     UINT		wMaxId;		/* number of loaded devices (sum across all loaded drivers) */
//     LPWINE_MLD		lpMlds;		/* "static" mlds to access the part though device IDs */
//     int			nMapper;	/* index to mapper */
// } WINE_LLTYPE;
//
// static int		MMDrvsHi /* = 0 */;
// static WINE_MM_DRIVER	MMDrvs[8];
// static LPWINE_MLD	MM_MLDrvs[40];
// #define MAX_MM_MLDRVS	(sizeof(MM_MLDrvs) / sizeof(MM_MLDrvs[0]))
//
// #define A(_x,_y) {#_y, _x, 0, NULL, -1}
// /* Note: the indices of this array must match the definitions
//  *	 of the MMDRV_???? manifest constants
//  */
// static WINE_LLTYPE	llTypes[MMDRV_MAX] = {
//     A(TRUE,  Aux),
//     A(FALSE, Mixer),
//     A(TRUE,  MidiIn),
//     A(TRUE,  MidiOut),
//     A(TRUE,  WaveIn),
//     A(TRUE,  WaveOut),
// };
// #undef A
//
// /**************************************************************************
//  * 			MMDRV_GetNum				[internal]
//  */
// UINT	MMDRV_GetNum(UINT type)
// {
//     TRACE("(%04x)\n", type);
//     assert(type < MMDRV_MAX);
//     return llTypes[type].wMaxId;
// }
//
// /**************************************************************************
//  * 				MMDRV_Message			[internal]
//  */
// DWORD  MMDRV_Message(LPWINE_MLD mld, UINT wMsg, DWORD_PTR dwParam1,
//                      DWORD_PTR dwParam2)
// {
//     LPWINE_MM_DRIVER 		lpDrv;
//     DWORD			ret;
//     WINE_MM_DRIVER_PART*	part;
//     WINE_LLTYPE*		llType = &llTypes[mld->type];
//     int				devID;
//
//     TRACE("(%s %u %u 0x%08lx 0x%08lx 0x%08lx)\n",
// 	  llTypes[mld->type].typestr, mld->uDeviceID, wMsg,
// 	  mld->dwDriverInstance, dwParam1, dwParam2);
//
//     if (mld->uDeviceID == (UINT16)-1) {
// 	if (!llType->bSupportMapper) {
// 	    WARN("uDev=-1 requested on non-mappable ll type %s\n",
// 		 llTypes[mld->type].typestr);
// 	    return MMSYSERR_BADDEVICEID;
// 	}
// 	devID = -1;
//     } else {
// 	if (mld->uDeviceID >= llType->wMaxId) {
// 	    WARN("uDev(%u) requested >= max (%d)\n", mld->uDeviceID, llType->wMaxId);
// 	    return MMSYSERR_BADDEVICEID;
// 	}
// 	devID = mld->uDeviceID;
//     }
//
//     lpDrv = &MMDrvs[mld->mmdIndex];
//     part = &lpDrv->parts[mld->type];
//
//
//     assert(part->fnMessage32);
//
//     TRACE("Calling message(dev=%u msg=%u usr=0x%08lx p1=0x%08lx p2=0x%08lx)\n",
//           mld->uDeviceID, wMsg, mld->dwDriverInstance, dwParam1, dwParam2);
//     ret = part->fnMessage32(mld->uDeviceID, wMsg, mld->dwDriverInstance, dwParam1, dwParam2);
//     TRACE("=> %s\n", WINMM_ErrorToString(ret));
//
//     return ret;
// }
//
// /**************************************************************************
//  * 				MMDRV_Alloc			[internal]
//  */
// LPWINE_MLD	MMDRV_Alloc(UINT size, UINT type, LPHANDLE hndl, DWORD* dwFlags,
// 			    DWORD_PTR* dwCallback, DWORD_PTR* dwInstance)
// {
//     LPWINE_MLD	mld;
//     UINT_PTR i;
//     TRACE("(%d, %04x, %p, %p, %p, %p)\n",
//           size, type, hndl, dwFlags, dwCallback, dwInstance);
//
//     mld = HeapAlloc(GetProcessHeap(), HEAP_ZERO_MEMORY, size);
//     if (!mld)	return NULL;
//
//     /* find an empty slot in MM_MLDrvs table */
//     for (i = 0; i < MAX_MM_MLDRVS; i++) if (!MM_MLDrvs[i]) break;
//
//     if (i == MAX_MM_MLDRVS) {
// 	/* the MM_MLDrvs table could be made growable in the future if needed */
// 	ERR("Too many open drivers\n");
//         HeapFree(GetProcessHeap(), 0, mld);
// 	return NULL;
//     }
//     MM_MLDrvs[i] = mld;
//     *hndl = (HANDLE)(i | 0x8000);
//
//     mld->type = type;
//     if ((UINT_PTR)*hndl < MMDRV_GetNum(type) || ((UINT_PTR)*hndl >> 16)) {
// 	/* FIXME: those conditions must be fulfilled so that:
// 	 * - we can distinguish between device IDs and handles
// 	 * - we can use handles as 16 or 32 bit entities
// 	 */
// 	ERR("Shouldn't happen. Bad allocation scheme\n");
//     }
//
//     mld->dwFlags = HIWORD(*dwFlags);
//     mld->dwCallback = *dwCallback;
//     mld->dwClientInstance = *dwInstance;
//
//     return mld;
// }
//
// /**************************************************************************
//  * 				MMDRV_Free			[internal]
//  */
// void	MMDRV_Free(HANDLE hndl, LPWINE_MLD mld)
// {
//     TRACE("(%p, %p)\n", hndl, mld);
//
//     if ((UINT_PTR)hndl & 0x8000) {
// 	UINT_PTR idx = (UINT_PTR)hndl & ~0x8000;
// 	if (idx < sizeof(MM_MLDrvs) / sizeof(MM_MLDrvs[0])) {
// 	    MM_MLDrvs[idx] = NULL;
// 	    HeapFree(GetProcessHeap(), 0, mld);
// 	    return;
// 	}
//     }
//     ERR("Bad Handle %p at %p (not freed)\n", hndl, mld);
// }
//
// /**************************************************************************
//  * 				MMDRV_Open			[internal]
//  */
// DWORD MMDRV_Open(LPWINE_MLD mld, UINT wMsg, DWORD_PTR dwParam1, DWORD dwFlags)
// {
//     DWORD		dwRet = MMSYSERR_BADDEVICEID;
//     DWORD_PTR		dwInstance;
//     WINE_LLTYPE*	llType = &llTypes[mld->type];
//     TRACE("(%p, %04x, 0x%08lx, 0x%08x)\n", mld, wMsg, dwParam1, dwFlags);
//
//     mld->dwDriverInstance = (DWORD_PTR)&dwInstance;
//
//     if (mld->uDeviceID == (UINT)-1 || mld->uDeviceID == (UINT16)-1) {
// 	TRACE("MAPPER mode requested !\n");
// 	/* check if mapper is supported by type */
// 	if (llType->bSupportMapper) {
// 	    if (llType->nMapper == -1) {
// 		/* no driver for mapper has been loaded, try a dumb implementation */
// 		TRACE("No mapper loaded, doing it by hand\n");
// 		for (mld->uDeviceID = 0; mld->uDeviceID < llType->wMaxId; mld->uDeviceID++) {
// 		    if ((dwRet = MMDRV_Open(mld, wMsg, dwParam1, dwFlags)) == MMSYSERR_NOERROR) {
// 			/* to share this function epilog */
// 			dwInstance = mld->dwDriverInstance;
// 			break;
// 		    }
// 		}
// 	    } else {
// 		mld->uDeviceID = (UINT16)-1;
// 		mld->mmdIndex = llType->lpMlds[-1].mmdIndex;
// 		TRACE("Setting mmdIndex to %u\n", mld->mmdIndex);
// 		dwRet = MMDRV_Message(mld, wMsg, dwParam1, dwFlags);
// 	    }
// 	}
//     } else {
// 	if (mld->uDeviceID < llType->wMaxId) {
// 	    mld->mmdIndex = llType->lpMlds[mld->uDeviceID].mmdIndex;
// 	    TRACE("Setting mmdIndex to %u\n", mld->mmdIndex);
// 	    dwRet = MMDRV_Message(mld, wMsg, dwParam1, dwFlags);
// 	}
//     }
//     if (dwRet == MMSYSERR_NOERROR)
// 	mld->dwDriverInstance = dwInstance;
//     return dwRet;
// }
//
// /**************************************************************************
//  * 				MMDRV_Close			[internal]
//  */
// DWORD	MMDRV_Close(LPWINE_MLD mld, UINT wMsg)
// {
//     TRACE("(%p, %04x)\n", mld, wMsg);
//     return MMDRV_Message(mld, wMsg, 0L, 0L);
// }
//
// /**************************************************************************
//  * 				MMDRV_GetByID			[internal]
//  */
// static LPWINE_MLD MMDRV_GetByID(UINT uDevID, UINT type)
// {
//     TRACE("(%04x, %04x)\n", uDevID, type);
//     if (uDevID < llTypes[type].wMaxId)
// 	return &llTypes[type].lpMlds[uDevID];
//     if ((uDevID == (UINT16)-1 || uDevID == (UINT)-1) && llTypes[type].nMapper != -1)
// 	return &llTypes[type].lpMlds[-1];
//     return NULL;
// }
//
// /**************************************************************************
//  * 				MMDRV_Get			[internal]
//  */
// LPWINE_MLD	MMDRV_Get(HANDLE _hndl, UINT type, BOOL bCanBeID)
// {
//     LPWINE_MLD	mld = NULL;
//     UINT_PTR    hndl = (UINT_PTR)_hndl;
//     TRACE("(%p, %04x, %c)\n", _hndl, type, bCanBeID ? 'Y' : 'N');
//
//     assert(type < MMDRV_MAX);
//
//     if (hndl >= llTypes[type].wMaxId &&
// 	hndl != (UINT16)-1 && hndl != (UINT)-1) {
// 	if (hndl & 0x8000) {
// 	    UINT idx = hndl & ~0x8000;
// 	    if (idx < sizeof(MM_MLDrvs) / sizeof(MM_MLDrvs[0])) {
//                 __TRY
//                 {
//                     mld = MM_MLDrvs[idx];
//                     if (mld && mld->type != type) mld = NULL;
//                 }
//                 __EXCEPT_PAGE_FAULT
//                 {
//                     mld = NULL;
//                 }
//                 __ENDTRY;
// 	    }
// 	}
//     }
//     if (mld == NULL && bCanBeID) {
// 	mld = MMDRV_GetByID(hndl, type);
//     }
//     return mld;
// }
//
// /**************************************************************************
//  * 				MMDRV_GetRelated		[internal]
//  */
// LPWINE_MLD	MMDRV_GetRelated(HANDLE hndl, UINT srcType,
// 				 BOOL bSrcCanBeID, UINT dstType)
// {
//     LPWINE_MLD		mld;
//     TRACE("(%p, %04x, %c, %04x)\n",
//           hndl, srcType, bSrcCanBeID ? 'Y' : 'N', dstType);
//
//     if ((mld = MMDRV_Get(hndl, srcType, bSrcCanBeID)) != NULL) {
// 	WINE_MM_DRIVER_PART*	part = &MMDrvs[mld->mmdIndex].parts[dstType];
// 	if (part->nIDMin < part->nIDMax)
// 	    return MMDRV_GetByID(part->nIDMin, dstType);
//     }
//     return NULL;
// }
//
// /**************************************************************************
//  * 				MMDRV_PhysicalFeatures		[internal]
//  */
// UINT	MMDRV_PhysicalFeatures(LPWINE_MLD mld, UINT uMsg,
//                                DWORD_PTR dwParam1, DWORD_PTR dwParam2)
// {
//     WINE_MM_DRIVER*	lpDrv = &MMDrvs[mld->mmdIndex];
//
//     TRACE("(%p, %04x, %08lx, %08lx)\n", mld, uMsg, dwParam1, dwParam2);
//
//     /* all those function calls are undocumented */
//     switch (uMsg) {
//     case DRV_QUERYDRVENTRY:
//         lstrcpynA((LPSTR)dwParam1, lpDrv->drvname, LOWORD(dwParam2));
// 	break;
//     case DRV_QUERYDEVNODE:
//         *(LPDWORD)dwParam1 = 0L; /* should be DevNode */
// 	break;
//     case DRV_QUERYNAME:
// 	WARN("NIY QueryName\n");
// 	break;
//     case DRV_QUERYDRIVERIDS:
// 	WARN("NIY call VxD\n");
// 	/* should call VxD MMDEVLDR with (DevNode, dwParam1 and dwParam2) as pmts
// 	 * dwParam1 is buffer and dwParam2 is sizeof(buffer)
// 	 * I don't know where the result is stored though
// 	 */
// 	break;
//     case DRV_QUERYMAPPABLE:
// 	return (lpDrv->bIsMapper) ? 2 : 0;
//
//     case DRVM_MAPPER_PREFERRED_GET:
// 	/* FIXME: get from registry someday */
// #ifdef __REACTOS__
//         if (!dwParam1 || !dwParam2)
//             return MMSYSERR_INVALPARAM;
// #endif
//         *((LPDWORD)dwParam1) = -1;      /* No preferred device */
//         *((LPDWORD)dwParam2) = 0;
//         break;
//
//     case DRV_QUERYDEVICEINTERFACE:
//     case DRV_QUERYDEVICEINTERFACESIZE:
//         return MMDRV_Message(mld, uMsg, dwParam1, dwParam2);
//
//     case DRV_QUERYDSOUNDIFACE: /* Wine-specific: Retrieve DirectSound interface */
//     case DRV_QUERYDSOUNDDESC: /* Wine-specific: Retrieve DirectSound driver description*/
// 	return MMDRV_Message(mld, uMsg, dwParam1, dwParam2);
//
//     default:
// 	WARN("Unknown call %04x\n", uMsg);
// 	return MMSYSERR_INVALPARAM;
//     }
//     return 0L;
// }
//
// /**************************************************************************
//  * 				MMDRV_InitPerType		[internal]
//  */
// static  BOOL	MMDRV_InitPerType(LPWINE_MM_DRIVER lpDrv, UINT type, UINT wMsg)
// {
//     WINE_MM_DRIVER_PART*	part = &lpDrv->parts[type];
//     DWORD			ret;
//     UINT			count = 0;
//     int				i, k;
//     TRACE("(%p, %04x, %04x)\n", lpDrv, type, wMsg);
//
//     part->nIDMin = part->nIDMax = 0;
//
//     /* for DRVM_INIT and DRVM_ENABLE, dwParam2 should be PnP node */
//     /* the DRVM_ENABLE is only required when the PnP node is non zero */
//     if (part->fnMessage32) {
//         ret = part->fnMessage32(0, DRVM_INIT, 0L, 0L, 0L);
//         TRACE("DRVM_INIT => %s\n", WINMM_ErrorToString(ret));
//         count = part->fnMessage32(0, wMsg, 0L, 0L, 0L);
//     }
//     else return FALSE;
//
//     TRACE("Got %u dev for (%s:%s)\n", count, lpDrv->drvname, llTypes[type].typestr);
//
//     if (HIWORD(count))
//         return FALSE;
//
//     /* got some drivers */
//     if (lpDrv->bIsMapper) {
// 	/* it seems native mappers return 0 devices :-( */
// 	if (llTypes[type].nMapper != -1)
// 	    ERR("Two mappers for type %s (%d, %s)\n",
// 		llTypes[type].typestr, llTypes[type].nMapper, lpDrv->drvname);
// 	if (count > 1)
// 	    ERR("Strange: mapper with %d > 1 devices\n", count);
// 	llTypes[type].nMapper = MMDrvsHi;
//     } else {
// 	if (count == 0)
// 	    return FALSE;
// 	part->nIDMin = llTypes[type].wMaxId;
// 	llTypes[type].wMaxId += count;
// 	part->nIDMax = llTypes[type].wMaxId;
//     }
//     TRACE("Setting min=%d max=%d (ttop=%d) for (%s:%s)\n",
// 	  part->nIDMin, part->nIDMax, llTypes[type].wMaxId,
// 	  lpDrv->drvname, llTypes[type].typestr);
//     /* realloc translation table */
//     if (llTypes[type].lpMlds)
//         llTypes[type].lpMlds = (LPWINE_MLD)
// 	HeapReAlloc(GetProcessHeap(), 0, llTypes[type].lpMlds - 1,
// 		    sizeof(WINE_MLD) * (llTypes[type].wMaxId + 1)) + 1;
//     else
//         llTypes[type].lpMlds = (LPWINE_MLD)
// 	HeapAlloc(GetProcessHeap(), 0,
// 		    sizeof(WINE_MLD) * (llTypes[type].wMaxId + 1)) + 1;
//
//     /* re-build the translation table */
//     if (llTypes[type].nMapper != -1) {
// 	TRACE("%s:Trans[%d] -> %s\n", llTypes[type].typestr, -1, MMDrvs[llTypes[type].nMapper].drvname);
// 	llTypes[type].lpMlds[-1].uDeviceID = (UINT16)-1;
// 	llTypes[type].lpMlds[-1].type = type;
// 	llTypes[type].lpMlds[-1].mmdIndex = llTypes[type].nMapper;
// 	llTypes[type].lpMlds[-1].dwDriverInstance = 0;
//     }
//     for (i = k = 0; i <= MMDrvsHi; i++) {
// 	while (MMDrvs[i].parts[type].nIDMin <= k && k < MMDrvs[i].parts[type].nIDMax) {
// 	    TRACE("%s:Trans[%d] -> %s\n", llTypes[type].typestr, k, MMDrvs[i].drvname);
// 	    llTypes[type].lpMlds[k].uDeviceID = k;
// 	    llTypes[type].lpMlds[k].type = type;
// 	    llTypes[type].lpMlds[k].mmdIndex = i;
// 	    llTypes[type].lpMlds[k].dwDriverInstance = 0;
// 	    k++;
// 	}
//     }
//     return TRUE;
// }
//
// /**************************************************************************
//  * 				MMDRV_Install			[internal]
//  */
// BOOL	MMDRV_Install(LPCSTR drvRegName, LPCSTR drvFileName, BOOL bIsMapper)
// {
//     int			i, count = 0;
//     LPWINE_MM_DRIVER	lpDrv = &MMDrvs[MMDrvsHi];
//     LPWINE_DRIVER	d;
//     WINEMM_msgFunc32	func;
//
//     TRACE("('%s', '%s', mapper=%c);\n", drvRegName, drvFileName, bIsMapper ? 'Y' : 'N');
//
//     for (i = 0; i < MMDrvsHi; i++) {
//         if (!strcmp(drvRegName, MMDrvs[i].drvname)) return FALSE;
//     }
//
//     /* Be sure that size of MMDrvs matches the max number of loadable
//      * drivers !!
//      * If not just increase size of MMDrvs
//      */
//     assert(MMDrvsHi <= sizeof(MMDrvs)/sizeof(MMDrvs[0]));
//
//     memset(lpDrv, 0, sizeof(*lpDrv));
//
//     if (!(lpDrv->hDriver = OpenDriverA(drvFileName, 0, 0))) {
// 	WARN("Couldn't open driver '%s'\n", drvFileName);
// 	return FALSE;
//     }
//
//     d = DRIVER_FindFromHDrvr(lpDrv->hDriver);
//
//     if (!(d = DRIVER_FindFromHDrvr(lpDrv->hDriver))) {
// 	CloseDriver(lpDrv->hDriver, 0, 0);
// 	WARN("Couldn't get the WINE internal structure for driver '%s'\n", drvFileName);
// 	return FALSE;
//     }
//
//     /* Then look for xxxMessage functions */
// #define	AA(_h,_w,_x,_y,_z)					\
//     func = (WINEMM_msgFunc##_y) _z ((_h), #_x);			\
//     if (func != NULL) 						\
//         { lpDrv->parts[_w].fnMessage##_y = func; count++; 	\
//           TRACE("Got %d bit func '%s'\n", _y, #_x);         }
//
//     if (d->hModule) {
// #define A(_x,_y)	AA(d->hModule,_x,_y,32,GetProcAddress)
// 	    A(MMDRV_AUX,	auxMessage);
// 	    A(MMDRV_MIXER,	mxdMessage);
// 	    A(MMDRV_MIDIIN,	midMessage);
// 	    A(MMDRV_MIDIOUT, 	modMessage);
// 	    A(MMDRV_WAVEIN,	widMessage);
// 	    A(MMDRV_WAVEOUT,	wodMessage);
// #undef A
//     }
// #undef AA
//
//     if (!count) {
// 	CloseDriver(lpDrv->hDriver, 0, 0);
// 	WARN("No message functions found\n");
// 	return FALSE;
//     }
//
//     /* FIXME: being a mapper or not should be known by another way */
//     /* it's known for NE drvs (the description is of the form '*mapper: *'
//      * I don't have any clue for PE drvs
//      */
//     lpDrv->bIsMapper = bIsMapper;
//     lpDrv->drvname = strcpy(HeapAlloc(GetProcessHeap(), 0, strlen(drvRegName) + 1), drvRegName);
//
//     /* Finish init and get the count of the devices */
//     i = 0;
//     if (MMDRV_InitPerType(lpDrv, MMDRV_AUX,     AUXDM_GETNUMDEVS))	i = 1;
//     if (MMDRV_InitPerType(lpDrv, MMDRV_MIXER,   MXDM_GETNUMDEVS))	i = 1;
//     if (MMDRV_InitPerType(lpDrv, MMDRV_MIDIIN,  MIDM_GETNUMDEVS))	i = 1;
//     if (MMDRV_InitPerType(lpDrv, MMDRV_MIDIOUT, MODM_GETNUMDEVS))	i = 1;
//     if (MMDRV_InitPerType(lpDrv, MMDRV_WAVEIN,  WIDM_GETNUMDEVS))	i = 1;
//     if (MMDRV_InitPerType(lpDrv, MMDRV_WAVEOUT, WODM_GETNUMDEVS))	i = 1;
//     /* if all those func calls return FALSE, then the driver must be unloaded */
//     if (!i) {
// 	CloseDriver(lpDrv->hDriver, 0, 0);
// 	HeapFree(GetProcessHeap(), 0, lpDrv->drvname);
// 	WARN("Driver initialization failed\n");
// 	return FALSE;
//     }
//
//     MMDrvsHi++;
//
//     return TRUE;
// }
//
// /**************************************************************************
//  * 				MMDRV_Init
//  */
// BOOL	MMDRV_Init(void)
// {
// /* Redundant code, keeping this for reference only (for now) */
//     INT driver_count = 0;
//
//     driver_count += LoadRegistryMMEDrivers(NT_MME_DRIVERS_KEY);
//     driver_count += LoadRegistryMMEDrivers(NT_MME_DRIVERS32_KEY);
//
//     /* Explorer doesn't like us failing */
//     return TRUE;
// //    return ( driver_count > 0 );
// }
//
// /******************************************************************
//  *		ExitPerType
//  *
//  *
//  */
// static  BOOL	MMDRV_ExitPerType(LPWINE_MM_DRIVER lpDrv, UINT type)
// {
//     WINE_MM_DRIVER_PART*	part = &lpDrv->parts[type];
//     DWORD			ret;
//     TRACE("(%p, %04x)\n", lpDrv, type);
//
//     if (part->fnMessage32) {
//         ret = part->fnMessage32(0, DRVM_EXIT, 0L, 0L, 0L);
//         TRACE("DRVM_EXIT => %s\n", WINMM_ErrorToString(ret));
//     }
//
//     return TRUE;
// }
//
// /******************************************************************
//  *		Exit
//  *
//  *
//  */
// void    MMDRV_Exit(void)
// {
//     unsigned int i;
//     TRACE("()\n");
//
//     for (i = 0; i < sizeof(MM_MLDrvs) / sizeof(MM_MLDrvs[0]); i++)
//     {
//         if (MM_MLDrvs[i] != NULL)
//         {
//             FIXME("Closing while ll-driver open\n");
//         }
//     }
//
//     /* unload driver, in reverse order of loading */
//     i = MMDrvsHi;
//     while (i-- > 0)
//     {
//         MMDRV_ExitPerType(&MMDrvs[i], MMDRV_AUX);
//         MMDRV_ExitPerType(&MMDrvs[i], MMDRV_MIXER);
//         MMDRV_ExitPerType(&MMDrvs[i], MMDRV_MIDIIN);
//         MMDRV_ExitPerType(&MMDrvs[i], MMDRV_MIDIOUT);
//         MMDRV_ExitPerType(&MMDrvs[i], MMDRV_WAVEIN);
//         MMDRV_ExitPerType(&MMDrvs[i], MMDRV_WAVEOUT);
//         CloseDriver(MMDrvs[i].hDriver, 0, 0);
//     }
//     if (llTypes[MMDRV_AUX].lpMlds)
//         HeapFree(GetProcessHeap(), 0, llTypes[MMDRV_AUX].lpMlds - 1);
//     if (llTypes[MMDRV_MIXER].lpMlds)
//         HeapFree(GetProcessHeap(), 0, llTypes[MMDRV_MIXER].lpMlds - 1);
//     if (llTypes[MMDRV_MIDIIN].lpMlds)
//         HeapFree(GetProcessHeap(), 0, llTypes[MMDRV_MIDIIN].lpMlds - 1);
//     if (llTypes[MMDRV_MIDIOUT].lpMlds)
//         HeapFree(GetProcessHeap(), 0, llTypes[MMDRV_MIDIOUT].lpMlds - 1);
//     if (llTypes[MMDRV_WAVEIN].lpMlds)
//         HeapFree(GetProcessHeap(), 0, llTypes[MMDRV_WAVEIN].lpMlds - 1);
//     if (llTypes[MMDRV_WAVEOUT].lpMlds)
//         HeapFree(GetProcessHeap(), 0, llTypes[MMDRV_WAVEOUT].lpMlds - 1);
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
