use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]
pub static mut FrameDimensionTime: GUID = _GUID {
    Data1: 0x6aedbd6d as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x3fb5 as ::core::ffi::c_ushort,
    Data3: 0x418a as ::core::ffi::c_ushort,
    Data4: [
        0x83 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xa6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x7f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x45 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x22 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x9d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut FrameDimensionPage: GUID = _GUID {
    Data1: 0x7462dc86 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x6180 as ::core::ffi::c_ushort,
    Data3: 0x4c7e as ::core::ffi::c_ushort,
    Data4: [
        0x8e as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x3f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xee as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x33 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xa7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xa4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x83 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

pub const ANIME_TIMER_ID: i32 = 9999;
#[no_mangle]
pub unsafe extern "C" fn Anime_FreeInfo(pAnime: PANIME) {
    if !(*pAnime).m_pDelayItem.is_null() {
        QuickFree((*pAnime).m_pDelayItem as LPVOID);
        (*pAnime).m_pDelayItem = core::ptr::null_mut();
    }
    (*pAnime).m_nFrameIndex = 0 as UINT;
    (*pAnime).m_nFrameCount = 0 as UINT;
    (*pAnime).m_nLoopIndex = 0 as UINT;
    (*pAnime).m_nLoopCount = (-(1 as i32)) as UINT;
}
#[no_mangle]
pub unsafe extern "C" fn Anime_SetTimerWnd(pAnime: PANIME, hwndTimer: HWND) {
    (*pAnime).m_hwndTimer = hwndTimer;
}
#[no_mangle]
pub unsafe extern "C" fn Anime_Pause(pAnime: PANIME) {
    KillTimer((*pAnime).m_hwndTimer, ANIME_TIMER_ID as UINT_PTR);
}
#[no_mangle]
pub unsafe extern "C" fn Anime_Start(pAnime: PANIME, dwDelay: DWORD) {
    if !(*pAnime).m_pDelayItem.is_null() {
        SetTimer((*pAnime).m_hwndTimer, ANIME_TIMER_ID as UINT_PTR, dwDelay as UINT, None);
    }
}
#[no_mangle]
pub unsafe extern "C" fn Anime_GetFrameDelay(mut pAnime: PANIME, mut nFrameIndex: UINT) -> DWORD {
    if nFrameIndex < (*pAnime).m_nFrameCount && !(*pAnime).m_pDelayItem.is_null() {
        return (*((*(*pAnime).m_pDelayItem).value as *mut DWORD)
            .offset((*pAnime).m_nFrameIndex as isize))
        .wrapping_mul(10 as DWORD);
    }
    return 0 as DWORD;
}
#[no_mangle]
pub unsafe extern "C" fn Anime_Step(mut pAnime: PANIME, mut pdwDelay: *mut DWORD) -> BOOL {
    *pdwDelay = INFINITE as DWORD;
    if (*pAnime).m_nLoopCount == (-(1 as i32)) as UINT {
        return FALSE as BOOL;
    }

    if (*pAnime).m_nFrameIndex.wrapping_add(1 as UINT) < (*pAnime).m_nFrameCount {
        *pdwDelay = Anime_GetFrameDelay(pAnime, (*pAnime).m_nFrameIndex);
        Anime_SetFrameIndex(pAnime, (*pAnime).m_nFrameIndex);
        (*pAnime).m_nFrameIndex = (*pAnime).m_nFrameIndex.wrapping_add(1);
        return TRUE as BOOL;
    }

    if (*pAnime).m_nLoopCount == 0 as UINT || (*pAnime).m_nLoopIndex < (*pAnime).m_nLoopCount {
        *pdwDelay = Anime_GetFrameDelay(pAnime, (*pAnime).m_nFrameIndex);
        Anime_SetFrameIndex(pAnime, (*pAnime).m_nFrameIndex);
        (*pAnime).m_nFrameIndex = 0 as UINT;
        (*pAnime).m_nLoopIndex = (*pAnime).m_nLoopIndex.wrapping_add(1);
        return TRUE as BOOL;
    }

    return FALSE as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn Anime_OnTimer(pAnime: PANIME, wParam: WPARAM) -> BOOL {
    let mut dwDelay: DWORD = 0;

    if wParam != ANIME_TIMER_ID as WPARAM {
        return (FALSE) as BOOL;
    }

    Anime_Pause(pAnime);
    if Anime_Step(pAnime, core::ptr::addr_of_mut!(dwDelay)) != 0 {
        Anime_Start(pAnime, dwDelay);
    }
    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn Anime_LoadInfo(pAnime: PANIME) -> BOOL {
    let mut nDimCount: UINT = 0;
    let mut cbItem: UINT;
    let mut result: UINT = 0;

    Anime_Pause(pAnime);
    Anime_FreeInfo(pAnime);

    if g_pImage.is_null() {
        return (FALSE) as BOOL;
    }

    GdipImageGetFrameDimensionsCount(g_pImage, core::ptr::addr_of_mut!(nDimCount));
    if nDimCount != 0 {
        let dims: *mut GUID = QuickAlloc(
            (nDimCount as SIZE_T).wrapping_mul(core::mem::size_of::<GUID>() as SIZE_T),
            (TRUE) as BOOL,
        ) as *mut GUID;
        if !dims.is_null() {
            GdipImageGetFrameDimensionsList(g_pImage, dims, nDimCount);
            GdipImageGetFrameCount(g_pImage, dims, core::ptr::addr_of_mut!(result));
            (*pAnime).m_nFrameCount = result;
            QuickFree(dims as LPVOID);
        }
    }

    result = 0;
    GdipGetPropertyItemSize(g_pImage, PropertyTagFrameDelay, core::ptr::addr_of_mut!(result));
    cbItem = result;
    if cbItem != 0 {
        (*pAnime).m_pDelayItem = QuickAlloc(cbItem as SIZE_T, (FALSE) as BOOL) as *mut PropertyItem;
        GdipGetPropertyItem(g_pImage, PropertyTagFrameDelay, cbItem, (*pAnime).m_pDelayItem);
    }

    result = 0;
    GdipGetPropertyItemSize(g_pImage, PropertyTagLoopCount, core::ptr::addr_of_mut!(result));
    cbItem = result;
    if cbItem != 0 {
        let pItem: *mut PropertyItem = QuickAlloc(cbItem as SIZE_T, (FALSE) as BOOL) as *mut PropertyItem;
        if !pItem.is_null() {
            if GdipGetPropertyItem(g_pImage, PropertyTagLoopCount, cbItem, pItem) == Status_Ok {
                (*pAnime).m_nLoopCount = *((*pItem).value as *const WORD) as UINT;
            }
            QuickFree(pItem as LPVOID);
        }
    }

    Anime_Start(pAnime, 0);

    return ((*pAnime).m_pDelayItem != core::ptr::null_mut()) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn Anime_SetFrameIndex(pAnime: PANIME, nFrameIndex: UINT) {
    if nFrameIndex < (*pAnime).m_nFrameCount {
        let mut guid: GUID = FrameDimensionTime;
        if 0 /* Ok */ != GdipImageSelectActiveFrame(g_pImage, core::ptr::addr_of_mut!(guid), nFrameIndex) {
            guid = FrameDimensionPage;
            GdipImageSelectActiveFrame(g_pImage, core::ptr::addr_of_mut!(guid), nFrameIndex);
        }
    }
    (*pAnime).m_nFrameIndex = nFrameIndex;
}
