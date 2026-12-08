use crate::prelude::*;
use ntkrnl_sys::ddk::PFILE_OBJECT;
use core::ffi::c_void;

#[no_mangle]
pub unsafe extern "system" fn PcAddContentHandlers(ContentId: ULONG, paHandlers: *mut PVOID, NumHandlers: ULONG) -> NTSTATUS {
    PC_ASSERT_IRQL_EQUAL!(PASSIVE_LEVEL);
    return DrmAddContentHandlers(ContentId, paHandlers, NumHandlers);
}

#[no_mangle]
pub unsafe extern "system" fn PcCreateContentMixed(paContentId: *mut u32, cContentId: u32, pMixedContentId: *mut u32) -> i32 {
    PC_ASSERT_IRQL_EQUAL!(PASSIVE_LEVEL);
    return DrmCreateContentMixed(paContentId, cContentId, pMixedContentId);
}

#[no_mangle]
pub unsafe extern "system" fn PcDestroyContent(ContentId: u32) -> i32 {
    PC_ASSERT_IRQL_EQUAL!(PASSIVE_LEVEL);
    return DrmDestroyContent(ContentId);
}

#[no_mangle]
pub unsafe extern "system" fn PcForwardContentToDeviceObject(
    ContentId: u32,
    Reserved: *mut core::ffi::c_void,
    DrmForward: PCDRMFORWARD,
) -> NTSTATUS {
    PC_ASSERT_IRQL_EQUAL!(PASSIVE_LEVEL);
    return DrmForwardContentToDeviceObject(ContentId, Reserved, DrmForward);
}

#[no_mangle]
pub unsafe extern "system" fn PcForwardContentToFileObject(ContentId: ULONG, FileObject: PFILE_OBJECT) -> NTSTATUS {
    PC_ASSERT_IRQL_EQUAL!(PASSIVE_LEVEL);
    return DrmForwardContentToFileObject(ContentId, FileObject);
}

#[no_mangle]
pub unsafe extern "system" fn PcForwardContentToInterface(
    ContentId: ULONG,
    pUnknown: PUNKNOWN,
    NumMethods: ULONG,
) -> NTSTATUS {
    DrmForwardContentToInterface(ContentId, pUnknown, NumMethods)
}

#[no_mangle]
pub unsafe extern "system" fn PcGetContentRights(ContentId: ULONG, DrmRights: PDRMRIGHTS) -> NTSTATUS {
    PC_ASSERT_IRQL_EQUAL!(PASSIVE_LEVEL);
    return DrmGetContentRights(ContentId, DrmRights);
}
