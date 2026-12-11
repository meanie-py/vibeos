use crate::inetcomm::imaptransport::IMAPTransportCF_Create;
use crate::inetcomm::internettransport::InternetTransport_RegisterClass;
use crate::inetcomm::internettransport::InternetTransport_UnregisterClass;
use crate::inetcomm::mimeole::MimeAllocator_create;
use crate::inetcomm::mimeole::MimeBody_create;
use crate::inetcomm::protocol::MimeHtmlProtocol_create;
use crate::inetcomm::mimeole::MimeMessage_create;
use crate::inetcomm::mimeole::MimeSecurity_create;
use crate::inetcomm::smtptransport::SMTPTransportCF_Create;
use crate::inetcomm::mimeole::VirtualStream_create;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]
pub static mut CLSID_IMimeBody: GUID = _GUID {
    Data1: 0xfd853cdb as ::core::ffi::c_uint,
    Data2: 0x7f86 as ::core::ffi::c_ushort,
    Data3: 0x11d0 as ::core::ffi::c_ushort,
    Data4: [
        0x82 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x52 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x4f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xd8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x5a as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut CLSID_IMimeAllocator: GUID = _GUID {
    Data1: 0xfd853cdd as ::core::ffi::c_uint,
    Data2: 0x7f86 as ::core::ffi::c_ushort,
    Data3: 0x11d0 as ::core::ffi::c_ushort,
    Data4: [
        0x82 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x52 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x4f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xd8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x5a as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut CLSID_IMimeMessage: GUID = _GUID {
    Data1: 0xfd853ce3 as ::core::ffi::c_uint,
    Data2: 0x7f86 as ::core::ffi::c_ushort,
    Data3: 0x11d0 as ::core::ffi::c_ushort,
    Data4: [
        0x82 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x52 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x4f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xd8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x5a as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut CLSID_IMimeSecurity: GUID = _GUID {
    Data1: 0xfd853cde as ::core::ffi::c_uint,
    Data2: 0x7f86 as ::core::ffi::c_ushort,
    Data3: 0x11d0 as ::core::ffi::c_ushort,
    Data4: [
        0x82 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x52 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x4f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xd8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x5a as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut CLSID_IVirtualStream: GUID = _GUID {
    Data1: 0xfd853cdf as ::core::ffi::c_uint,
    Data2: 0x7f86 as ::core::ffi::c_ushort,
    Data3: 0x11d0 as ::core::ffi::c_ushort,
    Data4: [
        0x82 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x52 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x4f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xd8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x5a as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut CLSID_IMimeHtmlProtocol: GUID = _GUID {
    Data1: 0x5300401 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xbcbc as ::core::ffi::c_ushort,
    Data3: 0x11d0 as ::core::ffi::c_ushort,
    Data4: [
        0x85 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xe3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x4f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xd8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x5a as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut CLSID_ISMTPTransport: GUID = _GUID {
    Data1: 0xfd853ce6 as ::core::ffi::c_uint,
    Data2: 0x7f86 as ::core::ffi::c_ushort,
    Data3: 0x11d0 as ::core::ffi::c_ushort,
    Data4: [
        0x82 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x52 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x4f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xd8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x5a as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut CLSID_ISMTPTransport2: GUID = _GUID {
    Data1: 0xdf2c7ec as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x3435 as ::core::ffi::c_ushort,
    Data3: 0x11d0 as ::core::ffi::c_ushort,
    Data4: [
        0x81 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xd0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x4f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xd8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x5a as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut CLSID_IPOP3Transport: GUID = _GUID {
    Data1: 0xfd853ce7 as ::core::ffi::c_uint,
    Data2: 0x7f86 as ::core::ffi::c_ushort,
    Data3: 0x11d0 as ::core::ffi::c_ushort,
    Data4: [
        0x82 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x52 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x4f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xd8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x5a as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut CLSID_IIMAPTransport: GUID = _GUID {
    Data1: 0xfd853ceb as ::core::ffi::c_uint,
    Data2: 0x7f86 as ::core::ffi::c_ushort,
    Data3: 0x11d0 as ::core::ffi::c_ushort,
    Data4: [
        0x82 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x52 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x4f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xd8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x5a as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

static mut mime_body_cf: cf = unsafe {
    cf {
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const cf_vtbl,
        },
        create_object: Some(
            MimeBody_create
                as unsafe extern "C" fn(*mut IUnknown, *mut *mut ::core::ffi::c_void) -> HRESULT,
        ),
    }
};

static mut mime_allocator_cf: cf = unsafe {
    cf {
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const cf_vtbl,
        },
        create_object: Some(
            MimeAllocator_create
                as unsafe extern "C" fn(*mut IUnknown, *mut *mut ::core::ffi::c_void) -> HRESULT,
        ),
    }
};

static mut mime_message_cf: cf = unsafe {
    cf {
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const cf_vtbl,
        },
        create_object: Some(
            MimeMessage_create
                as unsafe extern "C" fn(*mut IUnknown, *mut *mut ::core::ffi::c_void) -> HRESULT,
        ),
    }
};

static mut mime_security_cf: cf = unsafe {
    cf {
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const cf_vtbl,
        },
        create_object: Some(
            MimeSecurity_create
                as unsafe extern "C" fn(*mut IUnknown, *mut *mut ::core::ffi::c_void) -> HRESULT,
        ),
    }
};

static mut virtual_stream_cf: cf = unsafe {
    cf {
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const cf_vtbl,
        },
        create_object: Some(
            VirtualStream_create
                as unsafe extern "C" fn(*mut IUnknown, *mut *mut ::core::ffi::c_void) -> HRESULT,
        ),
    }
};

static mut mhtml_protocol_cf: cf = unsafe {
    cf {
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const cf_vtbl,
        },
        create_object: Some(
            MimeHtmlProtocol_create
                as unsafe extern "C" fn(*mut IUnknown, *mut *mut ::core::ffi::c_void) -> HRESULT,
        ),
    }
};

#[repr(C)]
#[derive(Copy, Clone)]
pub struct cf {
    pub IClassFactory_iface: IClassFactory,
    pub create_object: Option<unsafe extern "C" fn(*mut IUnknown, *mut *mut core::ffi::c_void) -> HRESULT>,
}

pub type Pcf = *mut cf;
#[no_mangle]
pub unsafe extern "system" fn DllMain(hinstDLL: HINSTANCE, fdwReason: DWORD, lpvReserved: LPVOID) -> BOOL {
    TRACE!("(%p, %ld, %p)\n", hinstDLL, fdwReason, lpvReserved);
    static mut international: *mut IMimeInternational = core::ptr::null_mut();
    match fdwReason {
        DLL_PROCESS_ATTACH => {
            DisableThreadLibraryCalls(hinstDLL as HMODULE);
            if InternetTransport_RegisterClass(hinstDLL) == 0 {
                return (FALSE) as BOOL;
            }
            MimeInternational_Construct(core::ptr::addr_of_mut!(international));
        }
        DLL_PROCESS_DETACH => {
            if !lpvReserved.is_null() {
                // nothing
            } else {
                IMimeInternational_Release(international);
                InternetTransport_UnregisterClass(hinstDLL);
            }
        }
        _ => {}
    }
    (TRUE as i32)
}

unsafe extern "C" fn impl_from_IClassFactory(iface: *mut IClassFactory) -> *mut cf {
    return CONTAINING_RECORD!(iface, cf, IClassFactory_iface);
}

unsafe extern "system" fn cf_QueryInterface(
    iface: *mut IClassFactory,
    riid: *const IID,
    ppobj: *mut LPVOID,
) -> HRESULT {
    if IsEqualGUID!(riid, &raw const IID_IUnknown)
        || IsEqualGUID!(riid, &raw const IID_IClassFactory)
    {
        IClassFactory_AddRef(iface);
        *ppobj = iface as LPVOID;
        return S_OK;
    }

    if !IsEqualGUID!(riid, &raw const IID_IInternetProtocolInfo) {
        FIXME!("interface %s not implemented\n", debugstr_guid(riid));
    }
    *ppobj = core::ptr::null_mut();
    return E_NOINTERFACE;
}
unsafe extern "system" fn cf_AddRef(iface: *mut IClassFactory) -> ULONG {
    2
}
unsafe extern "system" fn cf_Release(iface: *mut IClassFactory) -> ULONG {
    1
}

unsafe extern "system" fn cf_CreateInstance(
    iface: *mut IClassFactory,
    pOuter: LPUNKNOWN,
    riid: REFIID,
    ppobj: *mut LPVOID,
) -> HRESULT {
    let This: *mut cf = impl_from_IClassFactory(iface);
    let mut r: HRESULT;
    let mut punk: *mut IUnknown = core::ptr::null_mut();

    *ppobj = core::ptr::null_mut();

    if !pOuter.is_null() && !IsEqualGUID!(&raw const IID_IUnknown, riid) {
        return CLASS_E_NOAGGREGATION;
    }

    r = (((*This).create_object).unwrap_unchecked())(pOuter, &raw mut punk as *mut LPVOID);
    if r < 0 {
        return r;
    }

    if IsEqualGUID!(&raw const IID_IUnknown, riid) {
        *ppobj = punk as LPVOID;
        return S_OK;
    }

    r = IUnknown_QueryInterface(punk, riid, ppobj);
    IUnknown_Release(punk);
    r
}
unsafe extern "system" fn cf_LockServer(iface: *mut IClassFactory, dolock: BOOL) -> HRESULT {
    FIXME!("(%p)->(%d),stub!\n", iface, dolock);
    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn DllGetClassObject(rclsid: REFCLSID, iid: REFIID, ppv: *mut LPVOID) -> HRESULT {
    TRACE!("%s %s %p\n", debugstr_guid(rclsid), debugstr_guid(iid), ppv);
    let mut cf: *mut IClassFactory = core::ptr::null_mut();

    if ((IsEqualCLSID!(rclsid, &CLSID_ISMTPTransport)) != 0) {
        return SMTPTransportCF_Create(iid, ppv);
    }

    if ((IsEqualCLSID!(rclsid, &CLSID_ISMTPTransport2)) != 0) {
        return SMTPTransportCF_Create(iid, ppv);
    }

    if ((IsEqualCLSID!(rclsid, &CLSID_IIMAPTransport)) != 0) {
        return IMAPTransportCF_Create(iid, ppv);
    }

    if ((IsEqualCLSID!(rclsid, &CLSID_IPOP3Transport)) != 0) {
        return POP3TransportCF_Create(iid, ppv);
    }

    if ((IsEqualCLSID!(rclsid, &CLSID_IMimeSecurity)) != 0) {
        cf = core::ptr::addr_of_mut!(mime_security_cf.IClassFactory_iface);
    } else if ((IsEqualCLSID!(rclsid, &CLSID_IMimeMessage)) != 0) {
        cf = core::ptr::addr_of_mut!(mime_message_cf.IClassFactory_iface);
    } else if ((IsEqualCLSID!(rclsid, &CLSID_IMimeBody)) != 0) {
        cf = core::ptr::addr_of_mut!(mime_body_cf.IClassFactory_iface);
    } else if ((IsEqualCLSID!(rclsid, &CLSID_IMimeAllocator)) != 0) {
        cf = core::ptr::addr_of_mut!(mime_allocator_cf.IClassFactory_iface);
    } else if ((IsEqualCLSID!(rclsid, &CLSID_IVirtualStream)) != 0) {
        cf = core::ptr::addr_of_mut!(virtual_stream_cf.IClassFactory_iface);
    } else if ((IsEqualCLSID!(rclsid, &CLSID_IMimeHtmlProtocol)) != 0) {
        cf = core::ptr::addr_of_mut!(mhtml_protocol_cf.IClassFactory_iface);
    }

    if cf.is_null() {
        return CLASS_E_CLASSNOTAVAILABLE;
    }

    IClassFactory_QueryInterface(cf, iid, ppv)
}

// COM vtable tables — generated from inetcomm_main.c by vtbl_gen.py
/// inetcomm_main.c:138 `static const IClassFactoryVtbl cf_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static cf_vtbl: IClassFactoryVtbl = IClassFactoryVtbl {
    QueryInterface: Some(cf_QueryInterface),
    AddRef: Some(cf_AddRef),
    Release: Some(cf_Release),
    CreateInstance: Some(cf_CreateInstance),
    LockServer: Some(cf_LockServer),
};
