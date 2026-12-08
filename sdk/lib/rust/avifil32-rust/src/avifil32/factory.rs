use crate::avifil32::acmstream::AVIFILE_CreateACMStream;
use crate::avifil32::avifile::AVIFILE_CreateAVIFile;
use crate::avifil32::icmstream::AVIFILE_CreateICMStream;
use crate::avifil32::wavfile::AVIFILE_CreateWAVFile;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]
pub static mut CLSID_AVIFile: GUID = _GUID {
    Data1: 0x20000 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0 as ::core::ffi::c_ushort,
    Data3: 0 as ::core::ffi::c_ushort,
    Data4: [
        0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x46 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut CLSID_ICMStream: GUID = _GUID {
    Data1: 0x20001 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0 as ::core::ffi::c_ushort,
    Data3: 0 as ::core::ffi::c_ushort,
    Data4: [
        0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x46 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut CLSID_WAVFile: GUID = _GUID {
    Data1: 0x20003 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0 as ::core::ffi::c_ushort,
    Data3: 0 as ::core::ffi::c_ushort,
    Data4: [
        0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x46 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut CLSID_ACMStream: GUID = _GUID {
    Data1: 0x2000f as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0 as ::core::ffi::c_ushort,
    Data3: 0 as ::core::ffi::c_ushort,
    Data4: [
        0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x46 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut AVIFILE_hModule: HMODULE = ::core::ptr::null::<HINSTANCE__>() as *mut HINSTANCE__;

#[repr(C)]
pub struct IClassFactoryImpl {
    pub IClassFactory_iface: IClassFactory,
    pub ref_: LONG,
    pub clsid: CLSID,
}

pub type PIClassFactoryImpl = *mut IClassFactoryImpl;
unsafe extern "C" fn impl_from_IClassFactory(iface: *mut IClassFactory) -> *mut IClassFactoryImpl {
    (iface as *mut u8).sub(core::mem::offset_of!(IClassFactoryImpl, IClassFactory_iface)) as *mut IClassFactoryImpl
}

unsafe extern "system" fn IClassFactory_fnQueryInterface(
    iface: *mut IClassFactory,
    riid: *const IID,
    ppobj: *mut *mut core::ffi::c_void,
) -> HRESULT {
    if IsEqualGUID!(&IID_IUnknown, riid) || IsEqualGUID!(&IID_IClassFactory, riid) {
        *ppobj = iface as *mut core::ffi::c_void;
        IClassFactory_AddRef(iface);
        return S_OK;
    }

    return E_NOINTERFACE;
}

unsafe extern "system" fn IClassFactory_fnAddRef(iface: *mut IClassFactory) -> ULONG {
    let This: *mut IClassFactoryImpl = impl_from_IClassFactory(iface);
    let ref_: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_)) as ULONG;

    ref_
}

unsafe extern "system" fn IClassFactory_fnRelease(iface: *mut IClassFactory) -> ULONG {
    let This: *mut IClassFactoryImpl = impl_from_IClassFactory(iface);
    let ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut core::ffi::c_long) as ULONG;

    if ref_0 == 0 {
        free(This as *mut core::ffi::c_void);
    }

    return ref_0;
}

unsafe extern "system" fn IClassFactory_fnCreateInstance(iface: *mut IClassFactory, pOuter: *mut IUnknown, riid: REFIID, ppobj: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut IClassFactoryImpl = impl_from_IClassFactory(iface);

    if ppobj.is_null() {
        return E_INVALIDARG;
    }
    *ppobj = core::ptr::null_mut();

    if !pOuter.is_null() && !IsEqualGUID!(&raw const IID_IUnknown, riid) {
        return E_INVALIDARG;
    }

    if IsEqualGUID!(&raw const CLSID_AVIFile, &raw const (*This).clsid) {
        return AVIFILE_CreateAVIFile(pOuter, riid, ppobj);
    }
    if IsEqualGUID!(&raw const CLSID_WAVFile, &raw const (*This).clsid) {
        return AVIFILE_CreateWAVFile(pOuter, riid, ppobj);
    }

    if !pOuter.is_null() {
        return CLASS_E_NOAGGREGATION;
    }

    if IsEqualGUID!(&raw const CLSID_ICMStream, &raw const (*This).clsid) {
        return AVIFILE_CreateICMStream(riid, ppobj);
    }
    if IsEqualGUID!(&raw const CLSID_ACMStream, &raw const (*This).clsid) {
        return AVIFILE_CreateACMStream(riid, ppobj);
    }

    return E_NOINTERFACE;
}
unsafe extern "system" fn IClassFactory_fnLockServer(
    iface: *mut IClassFactory,
    dolock: BOOL,
) -> HRESULT {
    // TRACE("(%p,%d)\n",iface,dolock);
    S_OK
}
unsafe extern "C" fn AVIFILE_CreateClassFactory(clsid: *const CLSID, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut cf: *mut IClassFactoryImpl = core::ptr::null_mut::<IClassFactoryImpl>();
    let mut hr: HRESULT;
    *ppv = core::ptr::null_mut();
    cf = malloc(core::mem::size_of::<IClassFactoryImpl>() as size_t) as *mut IClassFactoryImpl;
    if cf.is_null() {
        return E_OUTOFMEMORY;
    }
    (*cf).IClassFactory_iface.lpVtbl = &raw const iclassfact;
    (*cf).ref_ = 1;
    (*cf).clsid = *clsid;
    hr = IClassFactory_QueryInterface(&raw mut (*cf).IClassFactory_iface, riid, ppv);
    IClassFactory_Release(&raw mut (*cf).IClassFactory_iface);
    hr
}
#[no_mangle]
pub unsafe extern "C" fn AVIFILE_BasenameW(szPath: LPCWSTR) -> LPCWSTR {
    let mut szCur: LPCWSTR;
    szCur = szPath.offset(lstrlenW(szPath) as isize);
    while szCur > szPath
        && !(*szCur == '/' as WCHAR || *szCur == '\\' as WCHAR)
        && *szCur != ':' as WCHAR
    {
        szCur = szCur.offset(-1);
    }
    if szCur == szPath {
        szCur
    } else {
        szCur.offset(1 as isize)
    }
}

#[no_mangle]
pub unsafe extern "system" fn DllGetClassObject(pclsid: *const CLSID, piid: *const IID, ppv: *mut LPVOID) -> HRESULT {
    let mut hr: HRESULT;

    if pclsid.is_null() || piid.is_null() || ppv.is_null() {
        return E_FAIL;
    }

    hr = AVIFILE_CreateClassFactory(pclsid, piid, ppv as *mut *mut core::ffi::c_void);
    if hr >= 0 {
        return hr;
    }

    avifil32_DllGetClassObject(pclsid, piid, ppv)
}
#[no_mangle]
pub unsafe extern "system" fn DllMain(hInstDll: HINSTANCE, fdwReason: DWORD, lpvReserved: LPVOID) -> BOOL {
    if fdwReason == DLL_PROCESS_ATTACH {
        DisableThreadLibraryCalls(hInstDll as HMODULE);
        AVIFILE_hModule = hInstDll as HMODULE;
    }

    return (TRUE) as BOOL;
}

// COM vtable tables — generated from factory.c by vtbl_gen.py
/// factory.c:128 `static const IClassFactoryVtbl iclassfact`  (slot order: com-sys/bindgen_i386.rs)
pub static iclassfact: IClassFactoryVtbl = IClassFactoryVtbl {
    QueryInterface: Some(IClassFactory_fnQueryInterface),
    AddRef: Some(IClassFactory_fnAddRef),
    Release: Some(IClassFactory_fnRelease),
    CreateInstance: Some(IClassFactory_fnCreateInstance),
    LockServer: Some(IClassFactory_fnLockServer),
};
