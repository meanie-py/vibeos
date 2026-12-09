use crate::scrrun::dictionary::Dictionary_CreateInstance;
use crate::scrrun::filesystem::FileSystem_CreateInstance;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]
pub static mut LIBID_Scripting: GUID = _GUID {
    Data1: 0x420b2830 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xe718 as ::core::ffi::c_ushort,
    Data3: 0x11cf as ::core::ffi::c_ushort,
    Data4: [
        0x89 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x3d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x42 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x28 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IDictionary: GUID = _GUID {
    Data1: 0x42c642c1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x97e1 as ::core::ffi::c_ushort,
    Data3: 0x11cf as ::core::ffi::c_ushort,
    Data4: [
        0x97 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x24 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x63 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xe0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IDrive: GUID = _GUID {
    Data1: 0xc7c3f5a0 as ::core::ffi::c_uint,
    Data2: 0x88a3 as ::core::ffi::c_ushort,
    Data3: 0x11d0 as ::core::ffi::c_ushort,
    Data4: [
        0xab as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xcb as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xf as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IDriveCollection: GUID = _GUID {
    Data1: 0xc7c3f5a1 as ::core::ffi::c_uint,
    Data2: 0x88a3 as ::core::ffi::c_ushort,
    Data3: 0x11d0 as ::core::ffi::c_ushort,
    Data4: [
        0xab as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xcb as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xf as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_ITextStream: GUID = _GUID {
    Data1: 0x53bad8c1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xe718 as ::core::ffi::c_ushort,
    Data3: 0x11cf as ::core::ffi::c_ushort,
    Data4: [
        0x89 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x3d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x42 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x28 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IFile: GUID = _GUID {
    Data1: 0xc7c3f5a4 as ::core::ffi::c_uint,
    Data2: 0x88a3 as ::core::ffi::c_ushort,
    Data3: 0x11d0 as ::core::ffi::c_ushort,
    Data4: [
        0xab as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xcb as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xf as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IFileCollection: GUID = _GUID {
    Data1: 0xc7c3f5a5 as ::core::ffi::c_uint,
    Data2: 0x88a3 as ::core::ffi::c_ushort,
    Data3: 0x11d0 as ::core::ffi::c_ushort,
    Data4: [
        0xab as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xcb as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xf as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IFolderCollection: GUID = _GUID {
    Data1: 0xc7c3f5a3 as ::core::ffi::c_uint,
    Data2: 0x88a3 as ::core::ffi::c_ushort,
    Data3: 0x11d0 as ::core::ffi::c_ushort,
    Data4: [
        0xab as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xcb as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xf as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IFolder: GUID = _GUID {
    Data1: 0xc7c3f5a2 as ::core::ffi::c_uint,
    Data2: 0x88a3 as ::core::ffi::c_ushort,
    Data3: 0x11d0 as ::core::ffi::c_ushort,
    Data4: [
        0xab as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xcb as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xf as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IFileSystem3: GUID = _GUID {
    Data1: 0x2a0b9d10 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x4b87 as ::core::ffi::c_ushort,
    Data3: 0x11d3 as ::core::ffi::c_ushort,
    Data4: [
        0xa9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x7a as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x10 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x4b as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x36 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x5c as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x9f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut CLSID_Dictionary: GUID = _GUID {
    Data1: 0xee09b103 as ::core::ffi::c_uint,
    Data2: 0x97e0 as ::core::ffi::c_ushort,
    Data3: 0x11cf as ::core::ffi::c_ushort,
    Data4: [
        0x97 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x24 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x63 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xe0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut CLSID_FileSystemObject: GUID = _GUID {
    Data1: 0xd43fe01 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xf093 as ::core::ffi::c_ushort,
    Data3: 0x11cf as ::core::ffi::c_ushort,
    Data4: [
        0x89 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x40 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x42 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x28 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

static mut FileSystemFactory: IClassFactory = unsafe {
    IClassFactory {
        lpVtbl: &raw const scrruncf_vtbl,
    }
};

static mut DictionaryFactory: IClassFactory = unsafe {
    IClassFactory {
        lpVtbl: &raw const dictcf_vtbl,
    }
};

static mut typelib: *mut ITypeLib = ::core::ptr::null::<ITypeLib>() as *mut ITypeLib;

static mut typeinfos: [*mut ITypeInfo; 10] =
    [::core::ptr::null::<ITypeInfo>() as *mut ITypeInfo; 10];

static mut tid_ids: [*const IID; 10] = unsafe {
    [
        &raw const GUID_NULL,
        &raw const IID_IDictionary,
        &raw const IID_IDrive,
        &raw const IID_IDriveCollection,
        &raw const IID_IFile,
        &raw const IID_IFileCollection,
        &raw const IID_IFileSystem3,
        &raw const IID_IFolder,
        &raw const IID_IFolderCollection,
        &raw const IID_ITextStream,
    ]
};

#[allow(non_camel_case_types)]
pub type fnCreateInstance = Option<unsafe extern "C" fn(ppObj: *mut LPVOID) -> HRESULT>;

unsafe extern "C" fn impl_from_IProvideClassInfo(iface: *mut IProvideClassInfo) -> *mut provideclassinfo {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(provideclassinfo, IProvideClassInfo_iface)) as *mut provideclassinfo;
}

unsafe extern "system" fn scrruncf_QueryInterface(iface: *mut IClassFactory, riid: REFIID, ppv: *mut LPVOID) -> HRESULT {
    *ppv = core::ptr::null_mut();

    if IsEqualGUID!(core::ptr::addr_of!(IID_IUnknown), riid) != false {
        *ppv = iface as LPVOID;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IClassFactory), riid) != false {
        *ppv = iface as LPVOID;
    }

    if !(*ppv).is_null() {
        IUnknown_AddRef(*ppv as *mut IUnknown);
        return S_OK;
    }

    WARN!("(%p)->(%s %p)\n", iface, debugstr_guid(riid), ppv);
    return E_NOINTERFACE;
}
unsafe extern "system" fn scrruncf_AddRef(iface: *mut IClassFactory) -> ULONG {
    // TRACE("(%p)\n", iface);
    2
}
unsafe extern "system" fn scrruncf_Release(iface: *mut IClassFactory) -> ULONG {
    // TRACE("(%p)\n", iface);
    1
}
unsafe extern "system" fn scrruncf_LockServer(
    iface: *mut IClassFactory,
    fLock: BOOL,
) -> HRESULT {
    // TRACE("(%p)->(%x)\n", iface, fLock);
    S_OK
}

unsafe extern "C" fn load_typelib() -> HRESULT {
    let mut hres: HRESULT;
    let mut tl: *mut ITypeLib = core::ptr::null_mut();

    if !typelib.is_null() {
        return S_OK;
    }

    hres = LoadRegTypeLib(
        core::ptr::addr_of!(LIBID_Scripting),
        1,
        0,
        LOCALE_SYSTEM_DEFAULT,
        core::ptr::addr_of_mut!(tl),
    );
    if hres < 0 {
        ERR!("LoadRegTypeLib failed: %#lx.\n", hres);
        return hres;
    }

    if !InterlockedCompareExchangePointer(
        core::ptr::addr_of_mut!(typelib) as *mut *mut core::ffi::c_void,
        tl as *mut core::ffi::c_void,
        core::ptr::null_mut(),
    )
    .is_null()
    {
        ITypeLib_Release(tl);
    }
    return hres;
}

unsafe extern "C" fn get_typeinfo_of_guid(guid: *const GUID, tinfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut hres: HRESULT;
    hres = load_typelib();
    if hres < 0 {
        return hres;
    }
    return ITypeLib_GetTypeInfoOfGuid(typelib, guid, tinfo);
}
#[no_mangle]
pub unsafe extern "C" fn get_typeinfo(tid: tid_t, typeinfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut hres: HRESULT = 0;
    hres = load_typelib();
    if hres < 0 {
        return hres;
    }
    if typeinfos[tid as usize].is_null() {
        let mut ti: *mut ITypeInfo = core::ptr::null_mut();
        hres = ITypeLib_GetTypeInfoOfGuid(typelib, tid_ids[tid as usize], core::ptr::addr_of_mut!(ti));
        if hres < 0 {
            ERR!(
                "GetTypeInfoOfGuid(%s) failed: %#lx.\n",
                debugstr_guid(tid_ids[tid as usize]),
                hres
            );
            return hres;
        }
        if !InterlockedCompareExchangePointer(
            (core::ptr::addr_of_mut!(typeinfos) as *mut *mut ITypeInfo).offset(tid as isize)
                as *mut *mut core::ffi::c_void as *mut *mut core::ffi::c_void,
            ti as *mut core::ffi::c_void,
            core::ptr::null_mut(),
        )
        .is_null()
        {
            ITypeInfo_Release(ti);
        }
    }
    *typeinfo = typeinfos[tid as usize];
    ITypeInfo_AddRef(typeinfos[tid as usize]);
    return S_OK;
}

unsafe extern "C" fn release_typelib() {
    let mut i: u32 = 0;
    if typelib.is_null() {
        return;
    }
    while (i as usize) < ARRAY_SIZE!(typeinfos) as usize {
        if !typeinfos[i as usize].is_null() {
            ITypeInfo_Release(typeinfos[i as usize]);
        }
        i = i.wrapping_add(1);
    }
    ITypeLib_Release(typelib);
}

unsafe extern "system" fn provideclassinfo_QueryInterface(iface: *mut IProvideClassInfo, riid: REFIID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut provideclassinfo = impl_from_IProvideClassInfo(iface);

    if IsEqualIID!(riid, core::ptr::addr_of!(IID_IProvideClassInfo) as *const GUID) != 0 {
        *obj = iface as *mut core::ffi::c_void;
        IProvideClassInfo_AddRef(iface);
        return S_OK;
    } else {
        return IUnknown_QueryInterface((*This).outer, riid, obj);
    }
}

unsafe extern "system" fn provideclassinfo_AddRef(iface: *mut IProvideClassInfo) -> ULONG {
    let mut This: *mut provideclassinfo = impl_from_IProvideClassInfo(iface);
    return IUnknown_AddRef((*This).outer);
}

unsafe extern "system" fn provideclassinfo_Release(iface: *mut IProvideClassInfo) -> ULONG {
    let This: *mut provideclassinfo = impl_from_IProvideClassInfo(iface);
    return IUnknown_Release((*This).outer);
}

unsafe extern "system" fn provideclassinfo_GetClassInfo(iface: *mut IProvideClassInfo, ti: *mut *mut ITypeInfo) -> HRESULT {
    let This: *mut provideclassinfo = impl_from_IProvideClassInfo(iface);
    TRACE!("(%p)->(%p)\n", This, ti);
    return get_typeinfo_of_guid((*This).guid, ti);
}
#[no_mangle]
pub unsafe extern "C" fn init_classinfo(
    guid: *const GUID,
    outer: *mut IUnknown,
    classinfo: *mut provideclassinfo,
) {
    (*classinfo).IProvideClassInfo_iface.lpVtbl = &raw const provideclassinfovtbl;
    (*classinfo).outer = outer;
    (*classinfo).guid = guid;
}

#[no_mangle]
pub unsafe extern "system" fn DllMain(hinst: HINSTANCE, reason: DWORD, reserved: LPVOID) -> BOOL {
    match reason {
        DLL_PROCESS_ATTACH => {
            DisableThreadLibraryCalls(hinst as HMODULE);
        }
        DLL_PROCESS_DETACH => {
            if !reserved.is_null() {
                // break
            } else {
                release_typelib();
            }
        }
        _ => {}
    }
    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn DllGetClassObject(rclsid: REFCLSID, riid: REFIID, ppv: *mut LPVOID) -> HRESULT {
    if IsEqualGUID!(core::ptr::addr_of!(CLSID_FileSystemObject), rclsid) != false {
        TRACE!(
            "(CLSID_FileSystemObject %s %p)\n",
            debugstr_guid(riid),
            ppv
        );
        return IClassFactory_QueryInterface(
            core::ptr::addr_of_mut!(FileSystemFactory) as *mut _,
            riid,
            ppv as *mut *mut core::ffi::c_void,
        );
    } else if IsEqualGUID!(core::ptr::addr_of!(CLSID_Dictionary), rclsid) != false {
        TRACE!(
            "(CLSID_Dictionary %s %p)\n",
            debugstr_guid(riid),
            ppv
        );
        return IClassFactory_QueryInterface(
            core::ptr::addr_of_mut!(DictionaryFactory) as *mut _,
            riid,
            ppv as *mut *mut core::ffi::c_void,
        );
    }
    FIXME!(
        "%s %s %p\n",
        debugstr_guid(rclsid),
        debugstr_guid(riid),
        ppv
    );
    return CLASS_E_CLASSNOTAVAILABLE;
}

// COM vtable tables — generated from scrrun.c by vtbl_gen.py
/// scrrun.c:82 `static const IClassFactoryVtbl scrruncf_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static scrruncf_vtbl: IClassFactoryVtbl = IClassFactoryVtbl {
    QueryInterface: Some(scrruncf_QueryInterface),
    AddRef: Some(scrruncf_AddRef),
    Release: Some(scrruncf_Release),
    CreateInstance: Some(FileSystem_CreateInstance),
    LockServer: Some(scrruncf_LockServer),
};

/// scrrun.c:91 `static const IClassFactoryVtbl dictcf_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static dictcf_vtbl: IClassFactoryVtbl = IClassFactoryVtbl {
    QueryInterface: Some(scrruncf_QueryInterface),
    AddRef: Some(scrruncf_AddRef),
    Release: Some(scrruncf_Release),
    CreateInstance: Some(Dictionary_CreateInstance),
    LockServer: Some(scrruncf_LockServer),
};

/// scrrun.c:223 `static const IProvideClassInfoVtbl provideclassinfovtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static provideclassinfovtbl: IProvideClassInfoVtbl = IProvideClassInfoVtbl {
    QueryInterface: Some(provideclassinfo_QueryInterface),
    AddRef: Some(provideclassinfo_AddRef),
    Release: Some(provideclassinfo_Release),
    GetClassInfo: Some(provideclassinfo_GetClassInfo),
};
