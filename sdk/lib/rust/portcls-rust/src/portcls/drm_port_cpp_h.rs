use crate::prelude::*;
use ntkrnl_sys::ddk::{HRESULT, IID, PFILE_OBJECT, RtlFreeUnicodeString, RtlStringFromGUID};
use core::ffi::c_void;

#[no_mangle]
pub unsafe extern "C" fn NewIDrmPort(OutPort: *mut PDRMPORT2) -> NTSTATUS {
    let This: *mut CDrmPort2 = CDrmPort2__new_in_0(
        cxx_operator_new(
            core::mem::size_of::<CDrmPort2>(),
            (NonPagedPool) as POOL_TYPE,
            (TAG_PORTCLASS) as _,
        ) as *mut CDrmPort2,
        core::ptr::null_mut(),
    );
    if This.is_null() {
        return STATUS_INSUFFICIENT_RESOURCES;
    }

    (*This).__base0.AddRef();

    *OutPort = core::ptr::addr_of_mut!((*This).__base0.__base0) as PDRMPORT2;
    return STATUS_SUCCESS;
}

impl CDrmPort2 {
    pub unsafe fn QueryInterface(&mut self, refiid: &IID, Output: *mut PVOID) -> HRESULT {
        let this_: *mut Self = self;
        let mut GuidString: _UNICODE_STRING = core::mem::zeroed();

        if IsEqualGUIDAligned(refiid as *const IID, core::ptr::addr_of!(IID_IDrmPort)) != false ||
            IsEqualGUIDAligned(refiid as *const IID, core::ptr::addr_of!(IID_IDrmPort2)) != false ||
            IsEqualGUIDAligned(refiid as *const IID, core::ptr::addr_of!(IID_IUnknown)) != false
        {
            *Output = (core::ptr::addr_of_mut!((*this_).__base0.__base0) as PUNKNOWN) as PVOID;
            (*(*Output as PUNKNOWN)).AddRef();
            return STATUS_SUCCESS;
        }

        if RtlStringFromGUID(refiid as *const IID, core::ptr::addr_of_mut!(GuidString)) == STATUS_SUCCESS
        {
            DPRINT!(b"IDrmPort2_QueryInterface no interface!!! iface %S\n\0".as_ptr() as *const i8, GuidString.Buffer);
            RtlFreeUnicodeString(core::ptr::addr_of_mut!(GuidString));
        }
        return STATUS_UNSUCCESSFUL;
    }
    pub unsafe fn CreateContentMixed(&mut self, paContentId: PULONG, cContentId: ULONG, pMixedContentId: PULONG) -> NTSTATUS {
        let this_: *mut Self = self;
        PC_ASSERT_IRQL_EQUAL!(PASSIVE_LEVEL);
        return DrmCreateContentMixed(paContentId, cContentId, pMixedContentId);
    }
    pub unsafe fn DestroyContent(&mut self, ContentId: ULONG) -> NTSTATUS {
        let this_: *mut Self = self;
        PC_ASSERT_IRQL_EQUAL!(PASSIVE_LEVEL);
        return DrmDestroyContent(ContentId);
    }
    pub unsafe fn ForwardContentToFileObject(&mut self, ContentId: ULONG, FileObject: PFILE_OBJECT) -> NTSTATUS {
        let this_: *mut Self = self;
        return DrmForwardContentToFileObject(ContentId, FileObject);
    }
    pub unsafe fn ForwardContentToInterface(&mut self, ContentId: ULONG, pUnknown: PUNKNOWN, NumMethods: ULONG) -> NTSTATUS {
        let this_: *mut Self = self;
        PC_ASSERT_IRQL_EQUAL!(PASSIVE_LEVEL);
        return DrmForwardContentToInterface(ContentId, pUnknown, NumMethods);
    }
    pub unsafe fn GetContentRights(&mut self, ContentId: ULONG, DrmRights: PDRMRIGHTS) -> NTSTATUS {
        let this_: *mut Self = self;
        PC_ASSERT_IRQL_EQUAL!(PASSIVE_LEVEL);
        return DrmGetContentRights(ContentId, DrmRights);
    }
    pub unsafe fn AddContentHandlers(&mut self, ContentId: ULONG, paHandlers: *mut PVOID, NumHandlers: ULONG) -> NTSTATUS {
        let this_: *mut Self = self;
        PC_ASSERT_IRQL_EQUAL!(PASSIVE_LEVEL);
        return DrmAddContentHandlers(ContentId, paHandlers, NumHandlers);
    }
    pub unsafe fn ForwardContentToDeviceObject(&mut self, ContentId: ULONG, Reserved: PVOID, DrmForward: PCDRMFORWARD) -> NTSTATUS {
        let this_: *mut Self = self;
        PC_ASSERT_IRQL_EQUAL!(PASSIVE_LEVEL);
        return DrmForwardContentToDeviceObject(ContentId, Reserved, DrmForward);
    }
    pub unsafe fn __ctor_0(&mut self, OuterUnknown: *mut IUnknown) {
        let this_: *mut Self = self;
        (*this_).__base0.__ctor_0();
        (*this_).__init_vtables();
        {}
    }
}
