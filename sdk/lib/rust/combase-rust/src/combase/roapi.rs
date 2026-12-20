use crate::combase::marshal::CoMarshalInterface;
use crate::combase::marshal::CoReleaseMarshalData;
use crate::combase::marshal::CoUnmarshalInterface;
use crate::combase::hglobalstream::CreateStreamOnHGlobal;
use crate::combase::combase::InternalIsProcessInitialized;
use crate::combase::string::WindowsGetStringRawBuffer;
use crate::combase::apartment::ensure_mta;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_8ED24CE42880: [u16; 8] = [0x0044u16, 0x006C, 0x006C, 0x0050, 0x0061, 0x0074, 0x0068, 0x0000];
pub static RUSTCONV_WSTR_C4B0888CE27B: [u16; 53] = [
    0x0053u16, 0x006F, 0x0066, 0x0074, 0x0077, 0x0061, 0x0072, 0x0065, 0x005C, 0x004D,
    0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C, 0x0057,
    0x0069, 0x006E, 0x0064, 0x006F, 0x0077, 0x0073, 0x0052, 0x0075, 0x006E, 0x0074,
    0x0069, 0x006D, 0x0065, 0x005C, 0x0041, 0x0063, 0x0074, 0x0069, 0x0076, 0x0061,
    0x0074, 0x0061, 0x0062, 0x006C, 0x0065, 0x0043, 0x006C, 0x0061, 0x0073, 0x0073,
    0x0049, 0x0064, 0x0000,
];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]
pub static mut IID_IActivationFactory: GUID = _GUID {
    Data1: 0x35 as ::core::ffi::c_uint,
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

#[repr(C)]
#[derive(Copy, Clone)]
pub struct activatable_class_data {
    pub size: ULONG,
    pub unk: DWORD,
    pub module_len: DWORD,
    pub module_offset: DWORD,
    pub threading_model: DWORD,
}
pub type Pactivatable_class_data = *mut activatable_class_data;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct agile_reference {
    pub IAgileReference_iface: IAgileReference,
    pub option: AgileReferenceOptions,
    pub marshal_stream: *mut IStream,
    pub cs: CRITICAL_SECTION,
    pub obj: *mut IUnknown,
    pub ref_: LONG,
}
pub type Pagile_reference = *mut agile_reference;

// (token-free helper declarations are provided by the integration; calls below are symbolic)

unsafe extern "C" fn get_library_for_classid(classid: *const WCHAR, out: *mut *mut WCHAR) -> HRESULT {
    let mut data: ACTCTX_SECTION_KEYED_DATA = core::mem::zeroed();
    let mut hkey_root: HKEY = core::ptr::null_mut();
    let mut hkey_class: HKEY = core::ptr::null_mut();
    let mut type_: DWORD = 0;
    let mut size: DWORD = 0;
    let mut hr: HRESULT;
    let mut buf: *mut WCHAR = core::ptr::null_mut();

    *out = core::ptr::null_mut();

    /* search activation context first */
    data.cbSize = core::mem::size_of::<ACTCTX_SECTION_KEYED_DATA>() as ULONG;
    if FindActCtxSectionStringW(FIND_ACTCTX_SECTION_KEY_RETURN_HACTCTX, core::ptr::null(),
            ACTIVATION_CONTEXT_SECTION_WINRT_ACTIVATABLE_CLASSES, classid as LPCWSTR, &mut data) != 0
    {
        let activatable_class = data.lpData as *mut activatable_class_data;
        let ptr = (data.lpSectionBase as *mut BYTE).offset((*activatable_class).module_offset as isize) as *mut core::ffi::c_void;
        *out = wcsdup(ptr as *const WCHAR);
        return S_OK;
    }

    /* load class registry key */
    if RegOpenKeyExW(HKEY_LOCAL_MACHINE, RUSTCONV_WSTR_C4B0888CE27B.as_ptr() as LPCWSTR,
                      0, KEY_READ, &mut hkey_root) != 0
        { return REGDB_E_READREGDB; }
    if RegOpenKeyExW(hkey_root, classid as LPCWSTR, 0, KEY_READ, &mut hkey_class) != 0
    {
        WARN!("Class %s not found in registry\n", debugstr_w(classid));
        RegCloseKey(hkey_root);
        return REGDB_E_CLASSNOTREG;
    }
    RegCloseKey(hkey_root);

    /* load (and expand) DllPath registry value */
    if RegQueryValueExW(hkey_class, RUSTCONV_WSTR_8ED24CE42880.as_ptr() as LPCWSTR, core::ptr::null_mut(), &mut type_, core::ptr::null_mut(), &mut size) != 0
    {
        hr = REGDB_E_READREGDB;
        free(buf as *mut core::ffi::c_void);
        RegCloseKey(hkey_class);
        return hr;
    }
    if type_ != REG_SZ && type_ != REG_EXPAND_SZ
    {
        hr = REGDB_E_READREGDB;
        free(buf as *mut core::ffi::c_void);
        RegCloseKey(hkey_class);
        return hr;
    }
    buf = malloc(size as usize) as *mut WCHAR;
    if buf.is_null()
    {
        hr = E_OUTOFMEMORY;
        free(buf as *mut core::ffi::c_void);
        RegCloseKey(hkey_class);
        return hr;
    }
    if RegQueryValueExW(hkey_class, RUSTCONV_WSTR_8ED24CE42880.as_ptr() as LPCWSTR, core::ptr::null_mut(), core::ptr::null_mut(), buf as LPBYTE, &mut size) != 0
    {
        hr = REGDB_E_READREGDB;
        free(buf as *mut core::ffi::c_void);
        RegCloseKey(hkey_class);
        return hr;
    }
    if type_ == REG_EXPAND_SZ
    {
        let mut expanded: *mut WCHAR;
        let len: DWORD = ExpandEnvironmentStringsW(buf as LPCWSTR, core::ptr::null_mut(), 0);
        expanded = malloc((len as usize) * core::mem::size_of::<WCHAR>()) as *mut WCHAR;
        if expanded.is_null()
        {
            hr = E_OUTOFMEMORY;
            free(buf as *mut core::ffi::c_void);
            RegCloseKey(hkey_class);
            return hr;
        }
        ExpandEnvironmentStringsW(buf as LPCWSTR, expanded as LPWSTR, len);
        free(buf as *mut core::ffi::c_void);
        buf = expanded;
    }

    *out = buf;
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn RoInitialize(type_: RO_INIT_TYPE) -> HRESULT {
    'fall: {
        match (type_) as i32 {
            RO_INIT_SINGLETHREADED => {
                return CoInitializeEx(NULL, COINIT_APARTMENTTHREADED);
            }
            RO_INIT_MULTITHREADED => {
                break 'fall;
            }
            _ => {
                FIXME!("type %d\n", type_);
                break 'fall;
            }
        }
    }
    return CoInitializeEx(NULL, COINIT_MULTITHREADED);
}

#[no_mangle]
pub unsafe extern "system" fn RoUninitialize() {
    CoUninitialize();
}

#[no_mangle]
pub unsafe extern "system" fn RoGetActivationFactory(
    classid: HSTRING,
    iid: *const IID,
    class_factory: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut pDllGetActivationFactory: PFNGETACTIVATIONFACTORY;
    let mut factory: *mut IActivationFactory = unsafe { core::mem::zeroed() };
    let mut library: *mut WCHAR = unsafe { core::mem::zeroed() };
    let mut module: HMODULE;
    let mut hr: HRESULT;

    if iid.is_null() || class_factory.is_null() {
        return E_INVALIDARG;
    }

    hr = ensure_mta();
    if hr < 0 {
        return hr;
    }

    hr = get_library_for_classid(WindowsGetStringRawBuffer(classid, core::ptr::null_mut()) as *const WCHAR, &mut library);
    if hr < 0 {
        ERR!("Failed to find library for %s\n", debugstr_hstring(classid));
        return hr;
    }

    module = LoadLibraryW(library);
    if module.is_null() {
        ERR!("Failed to load module %s\n", debugstr_w(library));
        hr = HRESULT_FROM_WIN32!(GetLastError());
        // goto done
        free((library).cast());
        if !module.is_null() {
            FreeLibrary(module);
        }
        return hr;
    }

    pDllGetActivationFactory = core::mem::transmute(GetProcAddress(module, b"DllGetActivationFactory\0".as_ptr() as *const i8));
    if pDllGetActivationFactory.is_none() {
        ERR!("Module %s does not implement DllGetActivationFactory\n", debugstr_w(library));
        hr = E_FAIL;
        // goto done
        free((library).cast());
        if !module.is_null() {
            FreeLibrary(module);
        }
        return hr;
    }

    hr = (pDllGetActivationFactory.unwrap_unchecked())(classid, &mut factory);
    if hr >= 0 {
        hr = IActivationFactory_QueryInterface(factory, iid, class_factory);
        if hr >= 0 {
            module = core::ptr::null_mut();
        }
        IActivationFactory_Release(factory);
    }

    // done:
    free((library).cast());
    if !module.is_null() {
        FreeLibrary(module);
    }
    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn RoGetParameterizedTypeInstanceIID(
    name_element_count: UINT32,
    name_elements: *mut *const WCHAR,
    meta_data_locator: *const IRoMetaDataLocator,
    iid: *mut GUID,
    hiid: *mut ROPARAMIIDHANDLE,
) -> HRESULT {
    if !iid.is_null() {
        *iid = GUID_NULL;
    }
    if !hiid.is_null() {
        *hiid = INVALID_HANDLE_VALUE;
    }
    return E_NOTIMPL;
}

#[no_mangle]
pub unsafe extern "system" fn RoActivateInstance(
    classid: HSTRING,
    instance: *mut *mut IInspectable,
) -> HRESULT {
    let mut factory: *mut IActivationFactory = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = RoGetActivationFactory(
        classid,
        core::ptr::addr_of!(IID_IActivationFactory),
        &mut factory as *mut *mut IActivationFactory as *mut *mut core::ffi::c_void,
    );
    if hr >= 0 {
        hr = IActivationFactory_ActivateInstance(factory, instance);
        IActivationFactory_Release(factory);
    }

    hr
}

unsafe extern "C" fn marshal_object_in_agile_reference(
    ref_0: *mut agile_reference,
    riid: REFIID,
    obj: *mut IUnknown,
) -> HRESULT {
    let mut hr: HRESULT;

    hr = CreateStreamOnHGlobal(
        core::ptr::null_mut(),
        (TRUE) as BOOL,
        &raw mut (*ref_0).marshal_stream,
    );
    if hr < 0 {
        return hr;
    }

    hr = CoMarshalInterface(
        (*ref_0).marshal_stream,
        riid,
        obj,
        (MSHCTX_INPROC) as DWORD,
        core::ptr::null_mut(),
        MSHLFLAGS_TABLESTRONG,
    );
    if hr < 0 {
        IStream_Release((*ref_0).marshal_stream);
        (*ref_0).marshal_stream = core::ptr::null_mut();
    }
    return hr;
}

unsafe extern "C" fn impl_from_IAgileReference(iface: *mut IAgileReference) -> *mut agile_reference {
    return CONTAINING_RECORD!(iface, agile_reference, IAgileReference_iface);
}

unsafe extern "system" fn agile_ref_QueryInterface(iface: *mut IAgileReference, riid: *const GUID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    if riid.is_null() || obj.is_null() { return E_INVALIDARG; }

    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown))
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IAgileObject))
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IAgileReference))
    {
        IUnknown_AddRef(iface as *mut _);
        *obj = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    *obj = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn agile_ref_AddRef(iface: *mut IAgileReference) -> ULONG {
    let impl_0: *mut agile_reference = impl_from_IAgileReference(iface);
    return InterlockedIncrement(&raw mut (*impl_0).ref_ as *mut LONG) as ULONG;
}

unsafe extern "system" fn agile_ref_Release(iface: *mut IAgileReference) -> ULONG {
    let impl_: *mut agile_reference = impl_from_IAgileReference(iface);
    let ref_: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*impl_).ref_)) as LONG;

    if ref_ == 0 {
        if !(*impl_).obj.is_null() {
            IUnknown_Release((*impl_).obj);
        }

        if !(*impl_).marshal_stream.is_null() {
            let mut zero: LARGE_INTEGER = core::mem::zeroed();

            IStream_Seek((*impl_).marshal_stream, zero, STREAM_SEEK_SET, core::ptr::null_mut());
            CoReleaseMarshalData((*impl_).marshal_stream);
            IStream_Release((*impl_).marshal_stream);
        }
        DeleteCriticalSection(core::ptr::addr_of_mut!((*impl_).cs));
        free(impl_ as *mut core::ffi::c_void);
    }

    ref_ as ULONG
}
unsafe extern "system" fn agile_ref_Resolve(
    iface: *mut IAgileReference,
    riid: *const IID,
    obj: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let impl_: *mut agile_reference = impl_from_IAgileReference(iface);
    let mut zero: LARGE_INTEGER = LARGE_INTEGER { QuadPart: 0 };
    let mut hr: HRESULT;

    EnterCriticalSection(core::ptr::addr_of_mut!((*impl_).cs));
    if (*impl_).option == (AGILEREFERENCE_DELAYEDMARSHAL as AgileReferenceOptions) && (*impl_).marshal_stream.is_null() {
        hr = marshal_object_in_agile_reference(impl_, riid, (*impl_).obj);
        if hr < 0 {
            LeaveCriticalSection(core::ptr::addr_of_mut!((*impl_).cs));
            return hr;
        }

        IUnknown_Release((*impl_).obj);
        (*impl_).obj = core::ptr::null_mut();
    }

    hr = IStream_Seek((*impl_).marshal_stream, zero, STREAM_SEEK_SET, core::ptr::null_mut());
    if hr >= 0 {
        hr = CoUnmarshalInterface((*impl_).marshal_stream, riid, obj);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*impl_).cs));
    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn RoGetAgileReference(
    option: AgileReferenceOptions,
    riid: *const IID,
    obj: *mut IUnknown,
    agile_reference: *mut *mut IAgileReference,
) -> HRESULT {
    let mut impl_: *mut agile_reference = core::ptr::null_mut();
    let mut unknown: *mut IUnknown = core::ptr::null_mut();
    let mut hr: HRESULT;

    if option as u32 != AGILEREFERENCE_DEFAULT as u32 && option as u32 != AGILEREFERENCE_DELAYEDMARSHAL as u32 {
        return E_INVALIDARG;
    }

    if InternalIsProcessInitialized() == 0 {
        ERR!("Apartment not initialized\n");
        return CO_E_NOTINITIALIZED;
    }

    hr = IUnknown_QueryInterface(obj, riid, &mut unknown as *mut *mut IUnknown as *mut *mut core::ffi::c_void);
    if hr < 0 {
        return E_NOINTERFACE;
    }
    IUnknown_Release(unknown);

    hr = IUnknown_QueryInterface(obj, &IID_INoMarshal, &mut unknown as *mut *mut IUnknown as *mut *mut core::ffi::c_void);
    if hr >= 0 {
        IUnknown_Release(unknown);
        return CO_E_NOT_SUPPORTED;
    }

    impl_ = calloc(1, core::mem::size_of::<agile_reference>()) as *mut agile_reference;
    if impl_.is_null() {
        return E_OUTOFMEMORY;
    }

    (*impl_).IAgileReference_iface.lpVtbl = &agile_ref_vtbl;
    (*impl_).option = option;
    (*impl_).ref_ = 1;

    if option as u32 == AGILEREFERENCE_DEFAULT as u32 {
        hr = marshal_object_in_agile_reference(impl_, riid, obj);
        if hr < 0 {
            free((impl_).cast());
            return hr;
        }
    } else if option as u32 == AGILEREFERENCE_DELAYEDMARSHAL as u32 {
        (*impl_).obj = obj;
        IUnknown_AddRef((*impl_).obj);
    }

    InitializeCriticalSection(core::ptr::addr_of_mut!((*impl_).cs));

    *agile_reference = core::ptr::addr_of_mut!((*impl_).IAgileReference_iface);
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn RoGetApartmentIdentifier(identifier: *mut UINT64) -> HRESULT {
    if identifier.is_null() {
        return E_INVALIDARG;
    }

    *identifier = 0xdeadbeef;
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn RoRegisterForApartmentShutdown(
    callback: *mut IApartmentShutdown,
    identifier: *mut UINT64,
    cookie: *mut APARTMENT_SHUTDOWN_REGISTRATION_COOKIE,
) -> HRESULT {
    let mut hr: HRESULT;

    hr = RoGetApartmentIdentifier(identifier);
    if hr < 0 {
        return hr;
    }

    if !cookie.is_null() {
        *cookie = 0xcafecafe as *mut ::core::ffi::c_void
            as APARTMENT_SHUTDOWN_REGISTRATION_COOKIE;
    }
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn RoGetServerActivatableClasses(name: HSTRING, classes: *mut *mut HSTRING, count: *mut DWORD) -> HRESULT {
    if !count.is_null() {
        *count = 0;
    }
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn RoRegisterActivationFactories(
    classes: *mut HSTRING,
    callbacks: *mut PFNGETACTIVATIONFACTORY,
    count: UINT32,
    cookie: *mut RO_REGISTRATION_COOKIE,
) -> HRESULT {
    // FIXME("(%p, %p, %d, %p): stub\n", classes, callbacks, count, cookie);
    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn GetRestrictedErrorInfo(
    info: *mut *mut IRestrictedErrorInfo,
) -> HRESULT {
    // FIXME( "(%p)\n", info );
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn SetRestrictedErrorInfo(
    info: *mut IRestrictedErrorInfo,
) -> HRESULT {
    // FIXME( "(%p)\n", info );
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn RoOriginateLanguageException(
    error: HRESULT,
    message: HSTRING,
    language_exception: *mut IUnknown,
) -> BOOL {
    WINE_FIXME!("%#lx, %s, %p: stub\n", error, debugstr_hstring(message as *mut HSTRING__), language_exception);
    return (FALSE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn RoOriginateError(error: HRESULT, message: HSTRING) -> BOOL {
    FIXME!(
        "%#lx, %s: stub\n",
        error,
        debugstr_hstring(message as *mut HSTRING__),
    );
    return (FALSE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn RoOriginateErrorW(
    error: HRESULT,
    max_len: UINT,
    message: *const WCHAR,
) -> BOOL {
    // FIXME("%#lx, %u, %p: stub\n", error, max_len, message);
    (FALSE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn RoSetErrorReportingFlags(flags: UINT32) -> HRESULT {
    // FIXME("(%08x): stub\n", flags);
    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn CleanupTlsOleState(unknown: *mut core::ffi::c_void) {
    // FIXME("(%p): stub\n", unknown);
}

#[no_mangle]
pub unsafe extern "system" fn DllGetActivationFactory(
    classid: HSTRING,
    factory: *mut *mut IActivationFactory,
) -> HRESULT {
    WINE_FIXME!("(%s, %p): stub\n", debugstr_hstring(classid as *mut HSTRING__), factory);
    return REGDB_E_CLASSNOTREG;
}

// COM vtable tables — generated from roapi.c by vtbl_gen.py
/// roapi.c:349 `static const IAgileReferenceVtbl agile_ref_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static agile_ref_vtbl: IAgileReferenceVtbl = IAgileReferenceVtbl {
    QueryInterface: Some(agile_ref_QueryInterface),
    AddRef: Some(agile_ref_AddRef),
    Release: Some(agile_ref_Release),
    Resolve: Some(agile_ref_Resolve),
};
