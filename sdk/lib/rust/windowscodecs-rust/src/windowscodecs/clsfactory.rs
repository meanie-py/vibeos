use crate::windowscodecs::bmpdecode::BmpDecoder_CreateInstance;
use crate::windowscodecs::bmpencode::BmpEncoder_CreateInstance;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]
pub static mut CLSID_WineTgaDecoder: GUID = _GUID {
    Data1: 0xb11fc79a as ::core::ffi::c_uint,
    Data2: 0x67cc as ::core::ffi::c_ushort,
    Data3: 0x43e6 as ::core::ffi::c_ushort,
    Data4: [
        0xa9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xce as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xe3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xd5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x49 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x45 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xd3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

static mut wic_classes: [classinfo; 31] = unsafe {
    [
        classinfo {
            classid: &raw const CLSID_WICImagingFactory,
            constructor: Some(
                ImagingFactory_CreateInstance
                    as unsafe extern "C" fn(*const IID, *mut *mut ::core::ffi::c_void) -> HRESULT,
            ),
        },
        classinfo {
            classid: &raw const CLSID_WICImagingFactory2,
            constructor: Some(
                ImagingFactory_CreateInstance
                    as unsafe extern "C" fn(*const IID, *mut *mut ::core::ffi::c_void) -> HRESULT,
            ),
        },
        classinfo {
            classid: &raw const CLSID_WICBmpDecoder,
            constructor: Some(
                BmpDecoder_CreateInstance
                    as unsafe extern "C" fn(*const IID, *mut *mut ::core::ffi::c_void) -> HRESULT,
            ),
        },
        classinfo {
            classid: &raw const CLSID_WICPngDecoder,
            constructor: Some(
                PngDecoder_CreateInstance
                    as unsafe extern "C" fn(*const IID, *mut *mut ::core::ffi::c_void) -> HRESULT,
            ),
        },
        classinfo {
            classid: &raw const CLSID_WICPngDecoder2,
            constructor: Some(
                PngDecoder_CreateInstance
                    as unsafe extern "C" fn(*const IID, *mut *mut ::core::ffi::c_void) -> HRESULT,
            ),
        },
        classinfo {
            classid: &raw const CLSID_WICPngEncoder,
            constructor: Some(
                PngEncoder_CreateInstance
                    as unsafe extern "C" fn(*const IID, *mut *mut ::core::ffi::c_void) -> HRESULT,
            ),
        },
        classinfo {
            classid: &raw const CLSID_WICBmpEncoder,
            constructor: Some(
                BmpEncoder_CreateInstance
                    as unsafe extern "C" fn(*const IID, *mut *mut ::core::ffi::c_void) -> HRESULT,
            ),
        },
        classinfo {
            classid: &raw const CLSID_WICGifDecoder,
            constructor: Some(
                GifDecoder_CreateInstance
                    as unsafe extern "C" fn(*const IID, *mut *mut ::core::ffi::c_void) -> HRESULT,
            ),
        },
        classinfo {
            classid: &raw const CLSID_WICGifEncoder,
            constructor: Some(
                GifEncoder_CreateInstance
                    as unsafe extern "C" fn(*const IID, *mut *mut ::core::ffi::c_void) -> HRESULT,
            ),
        },
        classinfo {
            classid: &raw const CLSID_WICIcoDecoder,
            constructor: Some(
                IcoDecoder_CreateInstance
                    as unsafe extern "C" fn(*const IID, *mut *mut ::core::ffi::c_void) -> HRESULT,
            ),
        },
        classinfo {
            classid: &raw const CLSID_WICJpegDecoder,
            constructor: Some(
                JpegDecoder_CreateInstance
                    as unsafe extern "C" fn(*const IID, *mut *mut ::core::ffi::c_void) -> HRESULT,
            ),
        },
        classinfo {
            classid: &raw const CLSID_WICJpegEncoder,
            constructor: Some(
                JpegEncoder_CreateInstance
                    as unsafe extern "C" fn(*const IID, *mut *mut ::core::ffi::c_void) -> HRESULT,
            ),
        },
        classinfo {
            classid: &raw const CLSID_WICTiffDecoder,
            constructor: Some(
                TiffDecoder_CreateInstance
                    as unsafe extern "C" fn(*const IID, *mut *mut ::core::ffi::c_void) -> HRESULT,
            ),
        },
        classinfo {
            classid: &raw const CLSID_WICTiffEncoder,
            constructor: Some(
                TiffEncoder_CreateInstance
                    as unsafe extern "C" fn(*const IID, *mut *mut ::core::ffi::c_void) -> HRESULT,
            ),
        },
        classinfo {
            classid: &raw const CLSID_WICDdsDecoder,
            constructor: Some(
                DdsDecoder_CreateInstance
                    as unsafe extern "C" fn(*const IID, *mut *mut ::core::ffi::c_void) -> HRESULT,
            ),
        },
        classinfo {
            classid: &raw const CLSID_WICDdsEncoder,
            constructor: Some(
                DdsEncoder_CreateInstance
                    as unsafe extern "C" fn(*const IID, *mut *mut ::core::ffi::c_void) -> HRESULT,
            ),
        },
        classinfo {
            classid: &raw const CLSID_WICDefaultFormatConverter,
            constructor: Some(
                FormatConverter_CreateInstance
                    as unsafe extern "C" fn(*const IID, *mut *mut ::core::ffi::c_void) -> HRESULT,
            ),
        },
        classinfo {
            classid: &raw const CLSID_WineTgaDecoder,
            constructor: Some(
                TgaDecoder_CreateInstance
                    as unsafe extern "C" fn(*const IID, *mut *mut ::core::ffi::c_void) -> HRESULT,
            ),
        },
        classinfo {
            classid: &raw const CLSID_WICUnknownMetadataReader,
            constructor: Some(
                UnknownMetadataReader_CreateInstance
                    as unsafe extern "C" fn(*const IID, *mut *mut ::core::ffi::c_void) -> HRESULT,
            ),
        },
        classinfo {
            classid: &raw const CLSID_WICIfdMetadataReader,
            constructor: Some(
                IfdMetadataReader_CreateInstance
                    as unsafe extern "C" fn(*const IID, *mut *mut ::core::ffi::c_void) -> HRESULT,
            ),
        },
        classinfo {
            classid: &raw const CLSID_WICPngChrmMetadataReader,
            constructor: Some(
                PngChrmReader_CreateInstance
                    as unsafe extern "C" fn(*const IID, *mut *mut ::core::ffi::c_void) -> HRESULT,
            ),
        },
        classinfo {
            classid: &raw const CLSID_WICPngGamaMetadataReader,
            constructor: Some(
                PngGamaReader_CreateInstance
                    as unsafe extern "C" fn(*const IID, *mut *mut ::core::ffi::c_void) -> HRESULT,
            ),
        },
        classinfo {
            classid: &raw const CLSID_WICPngHistMetadataReader,
            constructor: Some(
                PngHistReader_CreateInstance
                    as unsafe extern "C" fn(*const IID, *mut *mut ::core::ffi::c_void) -> HRESULT,
            ),
        },
        classinfo {
            classid: &raw const CLSID_WICPngTextMetadataReader,
            constructor: Some(
                PngTextReader_CreateInstance
                    as unsafe extern "C" fn(*const IID, *mut *mut ::core::ffi::c_void) -> HRESULT,
            ),
        },
        classinfo {
            classid: &raw const CLSID_WICPngTimeMetadataReader,
            constructor: Some(
                PngTimeReader_CreateInstance
                    as unsafe extern "C" fn(*const IID, *mut *mut ::core::ffi::c_void) -> HRESULT,
            ),
        },
        classinfo {
            classid: &raw const CLSID_WICLSDMetadataReader,
            constructor: Some(
                LSDReader_CreateInstance
                    as unsafe extern "C" fn(*const IID, *mut *mut ::core::ffi::c_void) -> HRESULT,
            ),
        },
        classinfo {
            classid: &raw const CLSID_WICIMDMetadataReader,
            constructor: Some(
                IMDReader_CreateInstance
                    as unsafe extern "C" fn(*const IID, *mut *mut ::core::ffi::c_void) -> HRESULT,
            ),
        },
        classinfo {
            classid: &raw const CLSID_WICGCEMetadataReader,
            constructor: Some(
                GCEReader_CreateInstance
                    as unsafe extern "C" fn(*const IID, *mut *mut ::core::ffi::c_void) -> HRESULT,
            ),
        },
        classinfo {
            classid: &raw const CLSID_WICAPEMetadataReader,
            constructor: Some(
                APEReader_CreateInstance
                    as unsafe extern "C" fn(*const IID, *mut *mut ::core::ffi::c_void) -> HRESULT,
            ),
        },
        classinfo {
            classid: &raw const CLSID_WICGifCommentMetadataReader,
            constructor: Some(
                GifCommentReader_CreateInstance
                    as unsafe extern "C" fn(*const IID, *mut *mut ::core::ffi::c_void) -> HRESULT,
            ),
        },
        classinfo {
            classid: ::core::ptr::null::<CLSID>(),
            constructor: None,
        },
    ]
};



#[repr(C)]
pub struct classinfo {
    pub classid: REFCLSID,
    pub constructor: class_constructor,
}

#[repr(C)]
pub struct ClassFactoryImpl {
    pub IClassFactory_iface: IClassFactory,
    pub ref_: LONG,
    pub info: *const classinfo,
}

pub type PClassFactoryImpl = *mut ClassFactoryImpl;

unsafe extern "C" fn impl_from_IClassFactory(iface: *mut IClassFactory) -> *mut ClassFactoryImpl {
    return CONTAINING_RECORD!(iface, ClassFactoryImpl, IClassFactory_iface);
}

unsafe extern "system" fn ClassFactoryImpl_QueryInterface(iface: *mut IClassFactory, iid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut ClassFactoryImpl = impl_from_IClassFactory(iface);

    if ppv.is_null() {
        return E_INVALIDARG;
    }

    if IsEqualIID!(core::ptr::addr_of!(IID_IUnknown), iid) != 0
        || IsEqualIID!(core::ptr::addr_of!(IID_IClassFactory), iid) != 0
    {
        *ppv = core::ptr::addr_of_mut!((*This).IClassFactory_iface) as *mut core::ffi::c_void;
    } else {
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}
unsafe extern "system" fn ClassFactoryImpl_AddRef(mut iface: *mut IClassFactory) -> ULONG {
    let mut This: *mut ClassFactoryImpl = impl_from_IClassFactory(iface);
    let mut ref_0: ULONG =
        InterlockedIncrement(&raw mut (*This).ref_ as *mut ::core::ffi::c_long)
            as ULONG;
    WINE_TRACE!("(%p) refcount=%lu\n", iface, ref_0);
    return ref_0;
}
unsafe extern "system" fn ClassFactoryImpl_Release(mut iface: *mut IClassFactory) -> ULONG {
    let mut This: *mut ClassFactoryImpl = impl_from_IClassFactory(iface);
    let mut ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut core::ffi::c_long) as ULONG;
    WINE_TRACE!("(%p) refcount=%lu\n", iface, ref_0);
    if ref_0 == 0 as ULONG {
        free(This as *mut core::ffi::c_void);
    }
    return ref_0;
}

unsafe extern "system" fn ClassFactoryImpl_CreateInstance(
    iface: *mut IClassFactory,
    pUnkOuter: *mut IUnknown,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut ClassFactoryImpl = impl_from_IClassFactory(iface);

    *ppv = core::ptr::null_mut();

    if !pUnkOuter.is_null() {
        return CLASS_E_NOAGGREGATION;
    }

    return (*(*This).info)
        .constructor
        .unwrap_unchecked()(riid, ppv);
}
unsafe extern "system" fn ClassFactoryImpl_LockServer(
    iface: *mut IClassFactory,
    lock: BOOL,
) -> HRESULT {
    // TRACE("(%p, %i): stub\n", iface, lock);
    E_NOTIMPL
}

unsafe extern "C" fn ClassFactoryImpl_Constructor(info: *const classinfo, riid: REFIID, ppv: *mut LPVOID) -> HRESULT {
    let mut This: *mut ClassFactoryImpl = core::ptr::null_mut();
    let mut ret: HRESULT = 0;

    *ppv = core::ptr::null_mut();

    This = malloc(core::mem::size_of::<ClassFactoryImpl>() as usize) as *mut ClassFactoryImpl;
    if This.is_null() {
        return E_OUTOFMEMORY;
    }

    (*This).IClassFactory_iface.lpVtbl = core::ptr::addr_of!(ClassFactoryImpl_Vtbl);
    (*This).ref_ = 1;
    (*This).info = info;

    ret = IClassFactory_QueryInterface(core::ptr::addr_of_mut!((*This).IClassFactory_iface), riid, ppv as *mut *mut core::ffi::c_void);
    IClassFactory_Release(core::ptr::addr_of_mut!((*This).IClassFactory_iface));

    return ret;
}
#[no_mangle]
pub unsafe extern "system" fn DllGetClassObject(
    rclsid: *const CLSID,
    iid: *const IID,
    mut ppv: *mut LPVOID,
) -> HRESULT {
    let mut ret: HRESULT = 0;
    let mut info: *const classinfo = core::ptr::null::<classinfo>();
    let mut i: ::core::ffi::c_int = 0;
    WINE_TRACE!("(%s,%s,%p)\n", debugstr_guid(rclsid as *const _GUID), debugstr_guid(iid as *const _GUID), ppv);
    if rclsid.is_null() || iid.is_null() || ppv.is_null() {
        return E_INVALIDARG;
    }
    *ppv = core::ptr::null_mut();
    i = 0;
    while !wic_classes[i as usize].classid.is_null() {
        if ((IsEqualCLSID!(wic_classes[i as usize].classid, rclsid)) != 0) {
            info = (&raw const wic_classes as *const classinfo).offset(i as isize)
                as *const classinfo;
            break;
        } else {
            i += 1;
        }
    }
    if !info.is_null() {
        ret = ClassFactoryImpl_Constructor(info, iid, ppv);
    } else {
        ret = WIC_DllGetClassObject(rclsid, iid, ppv);
    }
    WINE_TRACE!("<-- %08lX\n", ret);
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn create_instance(clsid: *const CLSID, iid: *const IID, ppv: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut i: core::ffi::c_int = 0;
    i = 0 as core::ffi::c_int;
    while !wic_classes[i as usize].classid.is_null() {
        if IsEqualCLSID!(wic_classes[i as usize].classid, clsid) != 0 {
            return wic_classes[i as usize]
                .constructor
                .unwrap_unchecked()(iid, ppv);
        }
        i += 1;
    }
    return CoCreateInstance(
        clsid,
        core::ptr::null_mut(),
        CLSCTX_INPROC_SERVER as DWORD,
        iid,
        ppv as *mut LPVOID,
    );
}

// COM vtable tables — generated from clsfactory.c by vtbl_gen.py
/// clsfactory.c:153 `static const IClassFactoryVtbl ClassFactoryImpl_Vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static ClassFactoryImpl_Vtbl: IClassFactoryVtbl = IClassFactoryVtbl {
    QueryInterface: Some(ClassFactoryImpl_QueryInterface),
    AddRef: Some(ClassFactoryImpl_AddRef),
    Release: Some(ClassFactoryImpl_Release),
    CreateInstance: Some(ClassFactoryImpl_CreateInstance),
    LockServer: Some(ClassFactoryImpl_LockServer),
};
