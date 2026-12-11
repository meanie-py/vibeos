// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_01523C8463BC: [u16; 19] = [
    0x0044u16, 0x0069, 0x0072, 0x0065, 0x0063, 0x0074, 0x0053, 0x0068, 0x006F, 0x0077,
    0x0020, 0x0046, 0x0069, 0x006C, 0x0074, 0x0065, 0x0072, 0x0073, 0x0000,
];
pub static RUSTCONV_WSTR_5877110273DD: [u16; 15] = [
    0x004Du16, 0x0069, 0x0064, 0x0069, 0x0020, 0x0052, 0x0065, 0x006E, 0x0064, 0x0065,
    0x0072, 0x0065, 0x0072, 0x0073, 0x0000,
];
pub static RUSTCONV_WSTR_7F9E5558E935: [u16; 19] = [
    0x0045u16, 0x0078, 0x0074, 0x0065, 0x0072, 0x006E, 0x0061, 0x006C, 0x0020, 0x0052,
    0x0065, 0x006E, 0x0064, 0x0065, 0x0072, 0x0065, 0x0072, 0x0073, 0x0000,
];
pub static RUSTCONV_WSTR_A968BD939E95: [u16; 18] = [
    0x0056u16, 0x0069, 0x0064, 0x0065, 0x006F, 0x0020, 0x0043, 0x006F, 0x006D, 0x0070,
    0x0072, 0x0065, 0x0073, 0x0073, 0x006F, 0x0072, 0x0073, 0x0000,
];
pub static RUSTCONV_WSTR_B3652133B8EC: [u16; 23] = [
    0x0044u16, 0x0065, 0x0076, 0x0069, 0x0063, 0x0065, 0x0020, 0x0043, 0x006F, 0x006E,
    0x0074, 0x0072, 0x006F, 0x006C, 0x0020, 0x0046, 0x0069, 0x006C, 0x0074, 0x0065,
    0x0072, 0x0073, 0x0000,
];
pub static RUSTCONV_WSTR_C780E9EA34BB: [u16; 18] = [
    0x0041u16, 0x0075, 0x0064, 0x0069, 0x006F, 0x0020, 0x0043, 0x006F, 0x006D, 0x0070,
    0x0072, 0x0065, 0x0073, 0x0073, 0x006F, 0x0072, 0x0073, 0x0000,
];
pub static RUSTCONV_WSTR_EAD61378A76A: [u16; 16] = [
    0x0041u16, 0x0075, 0x0064, 0x0069, 0x006F, 0x0020, 0x0052, 0x0065, 0x006E, 0x0064,
    0x0065, 0x0072, 0x0065, 0x0072, 0x0073, 0x0000,
];
pub static RUSTCONV_WSTR_EC82A7B1A0F5: [u16; 22] = [
    0x0041u16, 0x0075, 0x0064, 0x0069, 0x006F, 0x0020, 0x0043, 0x0061, 0x0070, 0x0074,
    0x0075, 0x0072, 0x0065, 0x0020, 0x0053, 0x006F, 0x0075, 0x0072, 0x0063, 0x0065,
    0x0073, 0x0000,
];
pub static RUSTCONV_WSTR_F7FC99831AC8: [u16; 22] = [
    0x0056u16, 0x0069, 0x0064, 0x0065, 0x006F, 0x0020, 0x0043, 0x0061, 0x0070, 0x0074,
    0x0075, 0x0072, 0x0065, 0x0020, 0x0053, 0x006F, 0x0075, 0x0072, 0x0063, 0x0065,
    0x0073, 0x0000,
];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)

static mut create_devenum_cf: class_factory = unsafe {
    class_factory {
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const ClassFactory_vtbl,
        },
        obj: &raw const devenum_factory as *mut ICreateDevEnum as *mut IUnknown,
    }
};

static mut device_moniker_cf: class_factory = unsafe {
    class_factory {
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const ClassFactory_vtbl,
        },
        obj: &raw const devenum_parser as *mut IParseDisplayName as *mut IUnknown,
    }
};

// WINE_DEFAULT_DEBUG_CHANNEL(devenum): debug channel declaration, handled by the crate's DPRINT/WARN/ERR macros; no Rust item emitted.
#[repr(C)]
pub struct class_factory {
    pub IClassFactory_iface: IClassFactory,
    pub obj: *mut IUnknown,
}

unsafe extern "C" fn impl_from_IClassFactory(iface: *mut IClassFactory) -> *mut class_factory {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(class_factory, IClassFactory_iface)) as *mut class_factory;
}

unsafe extern "system" fn ClassFactory_QueryInterface(iface: *mut IClassFactory, iid: REFIID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IUnknown)) != false || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IClassFactory)) != false {
        IClassFactory_AddRef(iface);
        *obj = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    *obj = core::ptr::null_mut();
    WARN!("no interface for %s\n", debugstr_guid(iid));
    return E_NOINTERFACE;
}
unsafe extern "system" fn ClassFactory_AddRef(iface: *mut IClassFactory) -> ULONG {
    2
}
unsafe extern "system" fn ClassFactory_Release(iface: *mut IClassFactory) -> ULONG {
    1
}

unsafe extern "system" fn ClassFactory_CreateInstance(
    iface: *mut IClassFactory,
    outer: *mut IUnknown,
    iid: *const IID,
    obj: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut class_factory = impl_from_IClassFactory(iface);

    if obj.is_null() {
        return E_POINTER;
    }

    if !outer.is_null() {
        return CLASS_E_NOAGGREGATION;
    }

    return IUnknown_QueryInterface((*This).obj, iid, obj);
}
unsafe extern "system" fn ClassFactory_LockServer(
    iface: *mut IClassFactory,
    lock: BOOL,
) -> HRESULT {
    // TRACE("iface %p, lock %d.\n", iface, lock);
    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn DllGetClassObject(clsid: *const GUID, iid: *const GUID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    *obj = core::ptr::null_mut();

    if IsEqualGUID!(clsid, core::ptr::addr_of!(CLSID_SystemDeviceEnum)) != false {
        return IClassFactory_QueryInterface(core::ptr::addr_of_mut!(create_devenum_cf.IClassFactory_iface), iid, obj);
    } else if IsEqualGUID!(clsid, core::ptr::addr_of!(CLSID_CDeviceMoniker)) != false {
        return IClassFactory_QueryInterface(core::ptr::addr_of_mut!(device_moniker_cf.IClassFactory_iface), iid, obj);
    }

    return CLASS_E_CLASSNOTAVAILABLE;
}

#[no_mangle]
pub unsafe extern "system" fn DllRegisterServer() -> HRESULT {
    let mut res: HRESULT = 0;
    let mut pMapper: *mut IFilterMapper2 = core::ptr::null_mut();
    let mut mapvptr: LPVOID = core::ptr::null_mut();

    res = __wine_register_resources();
    if res < 0 {
        return res;
    }

    res = CoCreateInstance(
        core::ptr::addr_of!(CLSID_FilterMapper2),
        core::ptr::null_mut(),
        CLSCTX_INPROC,
        core::ptr::addr_of!(IID_IFilterMapper2),
        core::ptr::addr_of_mut!(mapvptr),
    );
    if res >= 0 {
        pMapper = mapvptr as *mut IFilterMapper2;

        IFilterMapper2_CreateCategory(pMapper, core::ptr::addr_of!(CLSID_AudioCompressorCategory), MERIT_DO_NOT_USE, RUSTCONV_WSTR_C780E9EA34BB.as_ptr());
        IFilterMapper2_CreateCategory(pMapper, core::ptr::addr_of!(CLSID_AudioInputDeviceCategory), MERIT_DO_NOT_USE, RUSTCONV_WSTR_EC82A7B1A0F5.as_ptr());
        IFilterMapper2_CreateCategory(pMapper, core::ptr::addr_of!(CLSID_AudioRendererCategory), MERIT_NORMAL, RUSTCONV_WSTR_EAD61378A76A.as_ptr());
        IFilterMapper2_CreateCategory(pMapper, core::ptr::addr_of!(CLSID_DeviceControlCategory), MERIT_DO_NOT_USE, RUSTCONV_WSTR_B3652133B8EC.as_ptr());
        IFilterMapper2_CreateCategory(pMapper, core::ptr::addr_of!(CLSID_LegacyAmFilterCategory), MERIT_NORMAL, RUSTCONV_WSTR_01523C8463BC.as_ptr());
        IFilterMapper2_CreateCategory(pMapper, core::ptr::addr_of!(CLSID_MidiRendererCategory), MERIT_NORMAL, RUSTCONV_WSTR_5877110273DD.as_ptr());
        IFilterMapper2_CreateCategory(pMapper, core::ptr::addr_of!(CLSID_TransmitCategory), MERIT_DO_NOT_USE, RUSTCONV_WSTR_7F9E5558E935.as_ptr());
        IFilterMapper2_CreateCategory(pMapper, core::ptr::addr_of!(CLSID_VideoInputDeviceCategory), MERIT_DO_NOT_USE, RUSTCONV_WSTR_F7FC99831AC8.as_ptr());
        IFilterMapper2_CreateCategory(pMapper, core::ptr::addr_of!(CLSID_VideoCompressorCategory), MERIT_DO_NOT_USE, RUSTCONV_WSTR_A968BD939E95.as_ptr());

        IFilterMapper2_Release(pMapper);
    }

    return res;
}

#[no_mangle]
pub unsafe extern "system" fn DllUnregisterServer() -> HRESULT {
    // FIXME("stub!\n");
    __wine_unregister_resources()
}

// COM vtable tables — generated from devenum_main.c by vtbl_gen.py
/// devenum_main.c:85 `static const IClassFactoryVtbl ClassFactory_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static ClassFactory_vtbl: IClassFactoryVtbl = IClassFactoryVtbl {
    QueryInterface: Some(ClassFactory_QueryInterface),
    AddRef: Some(ClassFactory_AddRef),
    Release: Some(ClassFactory_Release),
    CreateInstance: Some(ClassFactory_CreateInstance),
    LockServer: Some(ClassFactory_LockServer),
};
