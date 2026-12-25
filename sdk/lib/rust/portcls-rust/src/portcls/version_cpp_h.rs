use crate::prelude::*;
use crate::portcls::miniport_cpp_h::cxx_operator_new;
use ntkrnl_sys::ddk::{HRESULT, IID, RtlFreeUnicodeString, RtlStringFromGUID};
use core::ffi::c_void;

// portcls.h's version enum: kVersionInvalid = -1, then Win98 = 0 ... Win2K_UAAQFE = 0xB,
// WinXP_UAAQFE = 0xC. The translation guessed 0 (Win98), which GetVersion returned.
const kVersionWinXP_UAAQFE: DWORD = 0xC;



#[no_mangle]
pub unsafe extern "C" fn NewPortClsVersion(OutVersion: *mut PPORTCLSVERSION) -> i32 {
    let mut This: *mut CPortClsVersion = CPortClsVersion__new_in_0(cxx_operator_new(core::mem::size_of::<CPortClsVersion>(), NonPagedPool, TAG_PORTCLASS) as *mut CPortClsVersion, core::ptr::null_mut());

    if This.is_null() {
        return STATUS_INSUFFICIENT_RESOURCES;
    }

    (*This).__base0.AddRef();

    *OutVersion = core::ptr::addr_of_mut!((*This).__base0.__base0) as PPORTCLSVERSION;

    return STATUS_SUCCESS;
}

impl CPortClsVersion {
    pub unsafe fn QueryInterface(&mut self, refiid: &IID, Output: *mut PVOID) -> HRESULT {
        let this_: *mut Self = self;
        let mut GuidString: _UNICODE_STRING = core::mem::zeroed();

        if IsEqualGUIDAligned(refiid as *const IID, core::ptr::addr_of!(IID_IPortClsVersion)) != false ||
            IsEqualGUIDAligned(refiid as *const IID, core::ptr::addr_of!(IID_IUnknown)) != false
        {
            *Output = core::ptr::addr_of_mut!((*this_).__base0.__base0) as PPORTCLSVERSION as PVOID;
            (*(*Output as PUNKNOWN)).AddRef();
            return STATUS_SUCCESS;
        }

        if RtlStringFromGUID(refiid as *const IID, core::ptr::addr_of_mut!(GuidString)) == STATUS_SUCCESS
        {
            DPRINT1!("CPortClsVersion::QueryInterface no interface!!! iface %S\n", GuidString.Buffer);
            RtlFreeUnicodeString(core::ptr::addr_of_mut!(GuidString));
        }

        return STATUS_UNSUCCESSFUL;
    }
    pub unsafe fn GetVersion(&mut self) -> DWORD {
        let this_: *mut Self = self;
        return kVersionWinXP_UAAQFE;
    }
    pub unsafe fn __ctor_0(&mut self, OuterUnknown: *mut IUnknown) {
        let this_: *mut Self = self;
        (*this_).__base0.__ctor_0();
        (*this_).__init_vtables();
        {
        }
    }
}
