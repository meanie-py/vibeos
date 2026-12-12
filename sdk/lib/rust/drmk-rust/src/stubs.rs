//! stubs.cpp: the DRM kernel library's driver interface. ReactOS implements none of it;
//! each export logs and fails with STATUS_UNSUCCESSFUL, as the C does. The pointer
//! parameters keep their C names and are never dereferenced.

use super::{DbgPrint, PVOID, UNIMPLEMENTED};
use ntkrnl_sys::constants::STATUS_UNSUCCESSFUL;
use ntkrnl_sys::base::{NTSTATUS, ULONG};

#[no_mangle]
pub unsafe extern "system" fn DrmAddContentHandlers(ContentId: ULONG, paHandlers: *mut PVOID, NumHandlers: ULONG) -> NTSTATUS {
    let _ = (ContentId, paHandlers, NumHandlers);
    UNIMPLEMENTED!("DrmAddContentHandlers");
    STATUS_UNSUCCESSFUL
}

#[no_mangle]
pub unsafe extern "system" fn DrmCreateContentMixed(paContentId: *mut ULONG, cContentId: ULONG, pMixedContentId: *mut ULONG) -> NTSTATUS {
    let _ = (paContentId, cContentId, pMixedContentId);
    UNIMPLEMENTED!("DrmCreateContentMixed");
    STATUS_UNSUCCESSFUL
}

#[no_mangle]
pub unsafe extern "system" fn DrmDestroyContent(ContentId: ULONG) -> NTSTATUS {
    let _ = ContentId;
    UNIMPLEMENTED!("DrmDestroyContent");
    STATUS_UNSUCCESSFUL
}

/// `PCDRMFORWARD DrmForward`: a pointer to a const DRMFORWARD, never read here.
#[no_mangle]
pub unsafe extern "system" fn DrmForwardContentToDeviceObject(ContentId: ULONG, Reserved: PVOID, DrmForward: *const core::ffi::c_void) -> NTSTATUS {
    let _ = (ContentId, Reserved, DrmForward);
    UNIMPLEMENTED!("DrmForwardContentToDeviceObject");
    STATUS_UNSUCCESSFUL
}

/// `PFILE_OBJECT FileObject`, never read here.
#[no_mangle]
pub unsafe extern "system" fn DrmForwardContentToFileObject(ContentId: ULONG, FileObject: PVOID) -> NTSTATUS {
    let _ = (ContentId, FileObject);
    UNIMPLEMENTED!("DrmForwardContentToFileObject");
    STATUS_UNSUCCESSFUL
}

/// `PUNKNOWN pUnknown` (a COM interface pointer), never called here.
#[no_mangle]
pub unsafe extern "system" fn DrmForwardContentToInterface(ContentId: ULONG, pUnknown: PVOID, NumMethods: ULONG) -> NTSTATUS {
    let _ = (ContentId, pUnknown, NumMethods);
    UNIMPLEMENTED!("DrmForwardContentToInterface");
    STATUS_UNSUCCESSFUL
}

/// `PDRMRIGHTS DrmRights`, never written here.
#[no_mangle]
pub unsafe extern "system" fn DrmGetContentRights(ContentId: ULONG, DrmRights: PVOID) -> NTSTATUS {
    let _ = (ContentId, DrmRights);
    UNIMPLEMENTED!("DrmGetContentRights");
    STATUS_UNSUCCESSFUL
}
