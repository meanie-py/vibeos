use crate::prelude::*;
use core::ffi::c_void;

#[no_mangle]
pub unsafe extern "system" fn SRSetRestorePointA(mut pRestorePtSpec: PRESTOREPOINTINFOA, mut pStateMgrStatus: PSTATEMGRSTATUS) -> BOOL {
    let mut RPInfoW: RESTOREPOINTINFOW = core::mem::zeroed();

    DPRINT1!("SRSetRestorePointA is unimplemented\n");

    if pRestorePtSpec.is_null() {
        return (FALSE) as BOOL;
    }

    RPInfoW.dwEventType = (*pRestorePtSpec).dwEventType;
    RPInfoW.dwRestorePtType = (*pRestorePtSpec).dwRestorePtType;
    RPInfoW.llSequenceNumber = (*pRestorePtSpec).llSequenceNumber;

    if MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        &raw mut (*pRestorePtSpec).szDescription as *mut CHAR as LPCSTR,
        -(1 as ::core::ffi::c_int),
        &raw mut RPInfoW.szDescription as LPWSTR,
        (MAX_DESC_W as i32),
    ) == 0
    {
        return (FALSE) as BOOL;
    }

    return SRSetRestorePointW(&raw mut RPInfoW, pStateMgrStatus);
}

#[no_mangle]
pub unsafe extern "system" fn SRSetRestorePointW(pRestorePtSpec: PRESTOREPOINTINFOW, pStateMgrStatus: PSTATEMGRSTATUS) -> BOOL {
    DPRINT1!("SRSetRestorePointW is unimplemented\n");

    if pStateMgrStatus.is_null() {
        return (FALSE) as BOOL;
    }

    memset(
        pStateMgrStatus as *mut core::ffi::c_void,
        0,
        core::mem::size_of::<STATEMGRSTATUS>() as size_t,
    );
    (*pStateMgrStatus).nStatus = ERROR_SERVICE_DISABLED as DWORD;

    return (FALSE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn SRRemoveRestorePoint(dwNumber: DWORD) -> DWORD {
    DPRINT1!("SRRemoveRestorePoint is unimplemented\n");
    ERROR_SUCCESS
}
