use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]
pub static mut CLSID_WbemLocator: GUID = _GUID {
    Data1: 0x4590f811 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x1d3a as ::core::ffi::c_ushort,
    Data3: 0x11d0 as ::core::ffi::c_ushort,
    Data4: [
        0x89 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x1f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x4b as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x2e as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x24 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut LIBID_WbemScripting: GUID = _GUID {
    Data1: 0x565783c6 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xcb41 as ::core::ffi::c_ushort,
    Data3: 0x11d1 as ::core::ffi::c_ushort,
    Data4: [
        0x8b as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x60 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xd9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_ISWbemLocator: GUID = _GUID {
    Data1: 0x76a6415b as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xcb41 as ::core::ffi::c_ushort,
    Data3: 0x11d1 as ::core::ffi::c_ushort,
    Data4: [
        0x8b as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x60 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xd9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_ISWbemObject: GUID = _GUID {
    Data1: 0x76a6415a as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xcb41 as ::core::ffi::c_ushort,
    Data3: 0x11d1 as ::core::ffi::c_ushort,
    Data4: [
        0x8b as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x60 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xd9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_ISWbemObjectSet: GUID = _GUID {
    Data1: 0x76a6415f as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xcb41 as ::core::ffi::c_ushort,
    Data3: 0x11d1 as ::core::ffi::c_ushort,
    Data4: [
        0x8b as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x60 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xd9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_ISWbemProperty: GUID = _GUID {
    Data1: 0x1a388f98 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xd4ba as ::core::ffi::c_ushort,
    Data3: 0x11d1 as ::core::ffi::c_ushort,
    Data4: [
        0x8b as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x60 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xd9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_ISWbemPropertySet: GUID = _GUID {
    Data1: 0xdea0a7b2 as ::core::ffi::c_uint,
    Data2: 0xd4ba as ::core::ffi::c_ushort,
    Data3: 0x11d1 as ::core::ffi::c_ushort,
    Data4: [
        0x8b as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x60 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xd9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_ISWbemSecurity: GUID = _GUID {
    Data1: 0xb54d66e6 as ::core::ffi::c_uint,
    Data2: 0x2287 as ::core::ffi::c_ushort,
    Data3: 0x11d2 as ::core::ffi::c_ushort,
    Data4: [
        0x8b as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x33 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x60 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xd9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_ISWbemServices: GUID = _GUID {
    Data1: 0x76a6415c as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xcb41 as ::core::ffi::c_ushort,
    Data3: 0x11d1 as ::core::ffi::c_ushort,
    Data4: [
        0x8b as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x60 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xd9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

static mut wbemdisp_typelib: *mut ITypeLib = ::core::ptr::null::<ITypeLib>() as *mut ITypeLib;

static mut wbemdisp_typeinfo: [*mut ITypeInfo; 7] =
    [::core::ptr::null::<ITypeInfo>() as *mut ITypeInfo; 7];

static mut wbemdisp_tid_id: [*const IID; 7] = unsafe {
    [
        &raw const IID_ISWbemLocator,
        &raw const IID_ISWbemObject,
        &raw const IID_ISWbemObjectSet,
        &raw const IID_ISWbemProperty,
        &raw const IID_ISWbemPropertySet,
        &raw const IID_ISWbemServices,
        &raw const IID_ISWbemSecurity,
    ]
};

pub const DISPID_BASE: u32 = 0x1800000;
pub const DISPID_BASE_METHOD: u32 = 0x1000000;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct property {
    pub ISWbemProperty_iface: ISWbemProperty,
    pub refs: LONG,
    pub object: *mut IWbemClassObject,
    pub name: BSTR,
}
pub type PPROPERTY = *mut property;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct propertyset {
    pub ISWbemPropertySet_iface: ISWbemPropertySet,
    pub refs: LONG,
    pub object: *mut IWbemClassObject,
}
pub type PPROPERTYSET = *mut propertyset;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct member {
    pub name: BSTR,
    pub is_method: BOOL,
    pub dispid: DISPID,
}
pub type PMEMBER = *mut member;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct object {
    pub ISWbemObject_iface: ISWbemObject,
    pub refs: LONG,
    pub object: *mut IWbemClassObject,
    pub members: *mut member,
    pub nb_members: UINT,
    pub last_dispid: DISPID,
    pub last_dispid_method: DISPID,
}
pub type POBJECT = *mut object;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct objectset {
    pub ISWbemObjectSet_iface: ISWbemObjectSet,
    pub refs: LONG,
    pub objectenum: *mut IEnumWbemClassObject,
    pub count: LONG,
}
pub type POBJECTSET = *mut objectset;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct enumvar {
    pub IEnumVARIANT_iface: IEnumVARIANT,
    pub refs: LONG,
    pub objectenum: *mut IEnumWbemClassObject,
}
pub type PENUMVAR = *mut enumvar;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct services {
    pub ISWbemServices_iface: ISWbemServices,
    pub refs: LONG,
    pub services: *mut IWbemServices,
}
pub type PSERVICES = *mut services;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct locator {
    pub ISWbemLocator_iface: ISWbemLocator,
    pub refs: LONG,
    pub locator: *mut IWbemLocator,
}
pub type PLOCATOR = *mut locator;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct security {
    pub ISWbemSecurity_iface: ISWbemSecurity,
    pub refs: LONG,
    pub implevel: WbemImpersonationLevelEnum,
    pub authlevel: WbemAuthenticationLevelEnum,
}
pub type PSECURITY = *mut security;

pub const ISWbemLocator_tid: u32 = 0;
pub const ISWbemObject_tid: u32 = 1;
pub const ISWbemObjectSet_tid: u32 = 2;
pub const ISWbemProperty_tid: u32 = 3;
pub const ISWbemPropertySet_tid: u32 = 4;
pub const ISWbemServices_tid: u32 = 5;
pub const ISWbemSecurity_tid: u32 = 6;
pub const last_tid: u32 = 7;

unsafe extern "C" fn get_typeinfo(tid: type_id, ret: *mut *mut ITypeInfo) -> HRESULT {
    let mut hr: HRESULT = 0;

    if wbemdisp_typelib.is_null() {
        let mut typelib: *mut ITypeLib = core::ptr::null_mut();

        hr = LoadRegTypeLib(
            &raw const LIBID_WbemScripting,
            1,
            2,
            LOCALE_SYSTEM_DEFAULT,
            &raw mut typelib,
        );
        if hr < 0 {
            ERR!(
                "LoadRegTypeLib failed: %08x\n",
                hr
            );
            return hr;
        }
        if !InterlockedCompareExchangePointer(
            &raw mut wbemdisp_typelib as *mut *mut core::ffi::c_void,
            typelib as *mut core::ffi::c_void,
            core::ptr::null_mut(),
        )
        .is_null()
        {
            ITypeLib_Release(typelib);
        }
    }

    if wbemdisp_typeinfo[tid as usize].is_null() {
        let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();

        hr = ITypeLib_GetTypeInfoOfGuid(
            wbemdisp_typelib,
            wbemdisp_tid_id[tid as usize],
            &raw mut typeinfo,
        );
        if hr < 0 {
            ERR!(
                "GetTypeInfoOfGuid(%s) failed: %08x\n",
                debugstr_guid(wbemdisp_tid_id[tid as usize]),
                hr
            );
            return hr;
        }
        if !InterlockedCompareExchangePointer(
            (&raw mut wbemdisp_typeinfo as *mut *mut ITypeInfo)
                .offset(tid as core::ffi::c_uint as isize)
                as *mut *mut core::ffi::c_void,
            typeinfo as *mut core::ffi::c_void,
            core::ptr::null_mut(),
        )
        .is_null()
        {
            ITypeInfo_Release(typeinfo);
        }
    }

    *ret = wbemdisp_typeinfo[tid as usize];
    ITypeInfo_AddRef(*ret);
    return S_OK;
}

unsafe extern "C" fn impl_from_ISWbemProperty(iface: *mut ISWbemProperty) -> *mut property {
    return CONTAINING_RECORD!(iface, property, ISWbemProperty_iface);
}

unsafe extern "system" fn property_AddRef(iface: *mut ISWbemProperty) -> ULONG {
    let property: *mut property = impl_from_ISWbemProperty(iface);
    return InterlockedIncrement(core::ptr::addr_of_mut!((*property).refs)) as ULONG;
}

unsafe extern "system" fn property_Release(iface: *mut ISWbemProperty) -> ULONG {
    let property: *mut property = impl_from_ISWbemProperty(iface);
    let refs: LONG = InterlockedDecrement(&raw mut (*property).refs);
    if refs == 0 {
        IWbemClassObject_Release((*property).object);
        SysFreeString((*property).name);
        heap_free(property as *mut ::core::ffi::c_void);
    }
    return refs as ULONG;
}
unsafe extern "system" fn property_QueryInterface(
    iface: *mut ISWbemProperty,
    riid: *const IID,
    obj: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let property: *mut property = impl_from_ISWbemProperty(iface);

    if IsEqualGUID!(riid, &raw const IID_ISWbemProperty)
        || IsEqualGUID!(riid, &raw const IID_IDispatch)
        || IsEqualGUID!(riid, &raw const IID_IUnknown)
    {
        *obj = iface as *mut ::core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }
    ISWbemProperty_AddRef(iface);
    return S_OK;
}

unsafe extern "system" fn property_GetTypeInfoCount(iface: *mut ISWbemProperty, count: *mut UINT) -> HRESULT {
    let property: *mut property = impl_from_ISWbemProperty(iface);
    *count = 1;
    return S_OK;
}
unsafe extern "system" fn property_GetTypeInfo(iface: *mut ISWbemProperty, index: UINT, lcid: LCID, info: *mut *mut ITypeInfo) -> HRESULT {
    let property: *mut property = impl_from_ISWbemProperty(iface);
    return get_typeinfo(ISWbemProperty_tid, info);
}

unsafe extern "system" fn property_GetIDsOfNames(
    iface: *mut ISWbemProperty,
    riid: *const IID,
    names: *mut LPOLESTR,
    count: UINT,
    lcid: LCID,
    dispid: *mut DISPID,
) -> HRESULT {
    let property: *mut property = impl_from_ISWbemProperty(iface);
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT;

    if names.is_null() || count == 0 || dispid.is_null() {
        return E_INVALIDARG;
    }

    hr = get_typeinfo(ISWbemProperty_tid, &mut typeinfo);
    if ((hr) >= 0) {
        hr = ITypeInfo_GetIDsOfNames(typeinfo, names, count, dispid);
        ITypeInfo_Release(typeinfo);
    }
    return hr;
}

unsafe extern "system" fn property_Invoke(
    iface: *mut ISWbemProperty,
    member: DISPID,
    riid: REFIID,
    lcid: LCID,
    flags: WORD,
    params: *mut DISPPARAMS,
    result: *mut VARIANT,
    excep_info: *mut EXCEPINFO,
    arg_err: *mut UINT,
) -> HRESULT {
    let property: *mut property = impl_from_ISWbemProperty(iface);
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = get_typeinfo(ISWbemProperty_tid, &mut typeinfo);
    if hr >= 0 {
        hr = ITypeInfo_Invoke(
            typeinfo,
            (core::ptr::addr_of_mut!((*property).ISWbemProperty_iface)).cast(),
            member,
            flags,
            params,
            result,
            excep_info,
            arg_err,
        );
        ITypeInfo_Release(typeinfo);
    }
    hr
}

unsafe extern "system" fn property_get_Value(iface: *mut ISWbemProperty, value: *mut VARIANT) -> HRESULT {
    let property: *mut property = impl_from_ISWbemProperty(iface);

    return IWbemClassObject_Get((*property).object, (*property).name, 0, value, core::ptr::null_mut(), core::ptr::null_mut());
}
unsafe extern "system" fn property_put_Value(
    iface: *mut ISWbemProperty,
    varValue: *mut VARIANT,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn property_get_Name(
    iface: *mut ISWbemProperty,
    strName: *mut BSTR,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn property_get_IsLocal(
    iface: *mut ISWbemProperty,
    bIsLocal: *mut VARIANT_BOOL,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn property_get_Origin(
    iface: *mut ISWbemProperty,
    strOrigin: *mut BSTR,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn property_get_CIMType(
    iface: *mut ISWbemProperty,
    iCimType: *mut WbemCimtypeEnum,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn property_get_Qualifiers_(
    iface: *mut ISWbemProperty,
    objWbemQualifierSet: *mut *mut ISWbemQualifierSet,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn property_get_IsArray(
    iface: *mut ISWbemProperty,
    bIsArray: *mut VARIANT_BOOL,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}

unsafe extern "C" fn SWbemProperty_create(wbem_object: *mut IWbemClassObject, name: BSTR, obj: *mut *mut ISWbemProperty) -> HRESULT {
    TRACE!("%p, %p\n", obj, wbem_object);
    let mut property: *mut property = core::ptr::null_mut::<property>();

    property = heap_alloc((core::mem::size_of::<property>() as SIZE_T) as _) as *mut property;
    if property.is_null() {
        return E_OUTOFMEMORY;
    }
    (*property).ISWbemProperty_iface.lpVtbl = core::ptr::addr_of!(property_vtbl);
    (*property).refs = 1;
    (*property).object = wbem_object;
    IWbemClassObject_AddRef((*property).object);
    (*property).name = SysAllocStringLen(name as *const OLECHAR, SysStringLen(name));
    *obj = core::ptr::addr_of_mut!((*property).ISWbemProperty_iface);
    return S_OK;
}

unsafe extern "C" fn impl_from_ISWbemPropertySet(iface: *mut ISWbemPropertySet) -> *mut propertyset {
    return CONTAINING_RECORD!(iface, propertyset, ISWbemPropertySet_iface);
}

unsafe extern "system" fn propertyset_AddRef(iface: *mut ISWbemPropertySet) -> ULONG {
    let propertyset: *mut propertyset = impl_from_ISWbemPropertySet(iface);
    return InterlockedIncrement(core::ptr::addr_of_mut!((*propertyset).refs)) as ULONG;
}

unsafe extern "system" fn propertyset_Release(iface: *mut ISWbemPropertySet) -> ULONG {
    let propertyset: *mut propertyset = impl_from_ISWbemPropertySet(iface);
    let refs: LONG = InterlockedDecrement(&raw mut (*propertyset).refs as *mut ::core::ffi::c_long) as LONG;
    if refs == 0 {
        IWbemClassObject_Release((*propertyset).object);
        heap_free(propertyset as *mut ::core::ffi::c_void);
    }
    return refs as ULONG;
}
unsafe extern "system" fn propertyset_QueryInterface(
    iface: *mut ISWbemPropertySet,
    riid: REFIID,
    obj: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let propertyset: *mut propertyset = impl_from_ISWbemPropertySet(iface);

    if IsEqualGUID!(riid, &raw const IID_ISWbemPropertySet)
        || IsEqualGUID!(riid, &raw const IID_IDispatch)
        || IsEqualGUID!(riid, &raw const IID_IUnknown)
    {
        *obj = iface as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }
    ISWbemPropertySet_AddRef(iface);
    S_OK
}
unsafe extern "system" fn propertyset_GetTypeInfoCount(
    mut iface: *mut ISWbemPropertySet,
    mut count: *mut UINT,
) -> HRESULT {
    let mut propertyset: *mut propertyset = impl_from_ISWbemPropertySet(iface);
    *count = 1;
    return S_OK;
}
unsafe extern "system" fn propertyset_GetTypeInfo(
    iface: *mut ISWbemPropertySet,
    index: UINT,
    lcid: LCID,
    info: *mut *mut ITypeInfo,
) -> HRESULT {
    let propertyset: *mut propertyset = impl_from_ISWbemPropertySet(iface);

    return get_typeinfo(ISWbemPropertySet_tid, info);
}
unsafe extern "system" fn propertyset_GetIDsOfNames(
    iface: *mut ISWbemPropertySet,
    riid: *const IID,
    names: *mut LPOLESTR,
    count: UINT,
    lcid: LCID,
    dispid: *mut DISPID,
) -> HRESULT {
    let propertyset: *mut propertyset = impl_from_ISWbemPropertySet(iface);
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT;

    if names.is_null() || count == 0 || dispid.is_null() {
        return E_INVALIDARG;
    }

    hr = get_typeinfo(ISWbemPropertySet_tid, &raw mut typeinfo);
    if hr >= 0 {
        hr = ITypeInfo_GetIDsOfNames(typeinfo, names, count, dispid as *mut MEMBERID);
        ITypeInfo_Release(typeinfo);
    }
    return hr;
}

unsafe extern "system" fn propertyset_Invoke(
    iface: *mut ISWbemPropertySet,
    member: DISPID,
    riid: REFIID,
    lcid: LCID,
    flags: WORD,
    params: *mut DISPPARAMS,
    result: *mut VARIANT,
    excep_info: *mut EXCEPINFO,
    arg_err: *mut UINT,
) -> HRESULT {
    let propertyset: *mut propertyset = impl_from_ISWbemPropertySet(iface);
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT;

    WINE_TRACE!("%p, %d, %s, %d, %d, %p, %p, %p, %p\n", propertyset, member, debugstr_guid(riid as *const _GUID), lcid, flags as i32, params, result, excep_info, arg_err);

    hr = get_typeinfo(ISWbemPropertySet_tid, &mut typeinfo);
    if ((hr) >= 0) {
        hr = ITypeInfo_Invoke(
            typeinfo,
            core::ptr::addr_of_mut!((*propertyset).ISWbemPropertySet_iface) as PVOID,
            member as MEMBERID,
            flags,
            params,
            result,
            excep_info,
            arg_err,
        );
        ITypeInfo_Release(typeinfo);
    }
    hr
}
unsafe extern "system" fn propertyset_get__NewEnum(
    iface: *mut ISWbemPropertySet,
    unk: *mut *mut IUnknown,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}

unsafe extern "system" fn propertyset_Item(
    iface: *mut ISWbemPropertySet,
    name: BSTR,
    flags: LONG,
    prop: *mut *mut ISWbemProperty,
) -> HRESULT {
    let propertyset: *mut propertyset = impl_from_ISWbemPropertySet(iface);
    let mut hr: HRESULT;
    let mut var: VARIANT = core::mem::zeroed();

    hr = IWbemClassObject_Get((*propertyset).object, name, 0, &mut var, core::ptr::null_mut(), core::ptr::null_mut());
    if 0 <= hr {
        hr = SWbemProperty_create((*propertyset).object, name, prop);
        VariantClear(&mut var);
    }
    return hr;
}

unsafe extern "system" fn propertyset_get_Count(iface: *mut ISWbemPropertySet, count: *mut LONG) -> HRESULT {
    static propcountW: [u16; 17] = [
    0x005Fu16, 0x005F, 0x0050, 0x0052, 0x004F, 0x0050, 0x0045, 0x0052, 0x0054, 0x0059,
    0x005F, 0x0043, 0x004F, 0x0055, 0x004E, 0x0054, 0x0000,
];
    let propertyset: *mut propertyset = impl_from_ISWbemPropertySet(iface);
    let mut hr: HRESULT;
    let mut val: VARIANT = core::mem::zeroed();

    hr = IWbemClassObject_Get((*propertyset).object, propcountW.as_ptr(), 0, &mut val, core::ptr::null_mut(), core::ptr::null_mut());
    if hr >= 0 {
        *count = V_I4!(&mut val);
    }
    return hr;
}
unsafe extern "system" fn propertyset_Add(
    iface: *mut ISWbemPropertySet,
    name: BSTR,
    r#type: WbemCimtypeEnum,
    is_array: VARIANT_BOOL,
    flags: LONG,
    prop: *mut *mut ISWbemProperty,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn propertyset_Remove(
    iface: *mut ISWbemPropertySet,
    name: BSTR,
    flags: LONG,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}

unsafe extern "C" fn SWbemPropertySet_create(
    wbem_object: *mut IWbemClassObject,
    obj: *mut *mut ISWbemPropertySet,
) -> HRESULT {
    TRACE!("%p, %p\n", obj, wbem_object);
    let mut propertyset: *mut propertyset = core::ptr::null_mut();

    propertyset = heap_alloc((core::mem::size_of::<propertyset>() as SIZE_T) as _) as *mut propertyset;
    if propertyset.is_null() {
        return E_OUTOFMEMORY;
    }
    (*propertyset).ISWbemPropertySet_iface.lpVtbl = &raw const propertyset_vtbl;
    (*propertyset).refs = 1;
    (*propertyset).object = wbem_object;
    IWbemClassObject_AddRef((*propertyset).object);
    *obj = &raw mut (*propertyset).ISWbemPropertySet_iface;

    return S_OK;
}

unsafe extern "C" fn impl_from_ISWbemObject(iface: *mut ISWbemObject) -> *mut object {
    return CONTAINING_RECORD!(iface, object, ISWbemObject_iface);
}

unsafe extern "system" fn object_AddRef(iface: *mut ISWbemObject) -> ULONG {
    let object: *mut object = impl_from_ISWbemObject(iface);
    return InterlockedIncrement(core::ptr::addr_of_mut!((*object).refs)) as ULONG;
}

unsafe extern "system" fn object_Release(iface: *mut ISWbemObject) -> ULONG {
    let object: *mut object = impl_from_ISWbemObject(iface);
    let refs: LONG = InterlockedDecrement(&raw mut (*object).refs as *mut LONG);
    if refs == 0 {
        let mut i: UINT;
        IWbemClassObject_Release((*object).object);
        i = 0;
        while i < (*object).nb_members {
            SysFreeString((*(*object).members.offset(i as isize)).name);
            i = i.wrapping_add(1);
        }
        heap_free(((*object).members).cast());
        heap_free((object).cast());
    }
    return refs as ULONG;
}
unsafe extern "system" fn object_QueryInterface(
    iface: *mut ISWbemObject,
    riid: *const IID,
    ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let object: *mut object = impl_from_ISWbemObject(iface);

    if IsEqualGUID!(riid, &raw const IID_ISWbemObject)
        || IsEqualGUID!(riid, &raw const IID_IDispatch)
        || IsEqualGUID!(riid, &raw const IID_IUnknown)
    {
        *ppvObject = iface as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }
    ISWbemObject_AddRef(iface);
    return S_OK;
}

unsafe extern "system" fn object_GetTypeInfoCount(
    iface: *mut ISWbemObject,
    count: *mut UINT,
) -> HRESULT {
    let object: *mut object = impl_from_ISWbemObject(iface);

    *count = 1;
    return S_OK;
}

unsafe extern "system" fn object_GetTypeInfo(
    iface: *mut ISWbemObject,
    index: UINT,
    lcid: LCID,
    info: *mut *mut ITypeInfo,
) -> HRESULT {
    let object: *mut object = impl_from_ISWbemObject(iface);
    return E_NOTIMPL;
}

unsafe extern "C" fn init_members(object: *mut object) -> HRESULT {
    let mut sig_in: *mut IWbemClassObject = core::ptr::null_mut();
    let mut sig_out: *mut IWbemClassObject = core::ptr::null_mut();
    let mut i: LONG = 0;
    let mut count: LONG = 0;
    let mut name: BSTR = core::mem::zeroed();
    let mut hr: HRESULT;

    if !(*object).members.is_null() {
        return S_OK;
    }

    hr = IWbemClassObject_BeginEnumeration((*object).object, 0);
    if hr >= 0 {
        while IWbemClassObject_Next((*object).object, 0, core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut()) == S_OK {
            count += 1;
        }
        IWbemClassObject_EndEnumeration((*object).object);
    }

    hr = IWbemClassObject_BeginMethodEnumeration((*object).object, 0);
    if hr >= 0 {
        while IWbemClassObject_NextMethod((*object).object, 0, &raw mut name, &raw mut sig_in, &raw mut sig_out) == S_OK {
            count += 1;
            SysFreeString(name);
            if !sig_in.is_null() {
                IWbemClassObject_Release(sig_in);
            }
            if !sig_out.is_null() {
                IWbemClassObject_Release(sig_out);
            }
        }
        IWbemClassObject_EndMethodEnumeration((*object).object);
    }

    (*object).members = heap_alloc(((core::mem::size_of::<member>() as SIZE_T).wrapping_mul(count as SIZE_T)) as _) as *mut member;
    if (*object).members.is_null() {
        return E_OUTOFMEMORY;
    }

    hr = IWbemClassObject_BeginEnumeration((*object).object, 0);
    if hr >= 0 {
        while IWbemClassObject_Next((*object).object, 0, &raw mut name, core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut()) == S_OK {
            (*(*object).members.offset(i as isize)).name = name;
            (*(*object).members.offset(i as isize)).is_method = (FALSE as i32);
            (*(*object).members.offset(i as isize)).dispid = 0;
            i += 1;
            if i > count {
                IWbemClassObject_EndEnumeration((*object).object);
                // goto error
                return error_path(object, i, count);
            }
        }
        IWbemClassObject_EndEnumeration((*object).object);
    }

    hr = IWbemClassObject_BeginMethodEnumeration((*object).object, 0);
    if hr >= 0 {
        while IWbemClassObject_NextMethod((*object).object, 0, &raw mut name, &raw mut sig_in, &raw mut sig_out) == S_OK {
            (*(*object).members.offset(i as isize)).name = name;
            (*(*object).members.offset(i as isize)).is_method = (TRUE as i32);
            (*(*object).members.offset(i as isize)).dispid = 0;
            i += 1;
            if i > count {
                IWbemClassObject_EndMethodEnumeration((*object).object);
                // goto error
                return error_path(object, i, count);
            }
            if !sig_in.is_null() {
                IWbemClassObject_Release(sig_in);
            }
            if !sig_out.is_null() {
                IWbemClassObject_Release(sig_out);
            }
        }
        IWbemClassObject_EndMethodEnumeration((*object).object);
    }

    (*object).nb_members = count as UINT;
    return S_OK;
}

unsafe fn error_path(object: *mut object, mut i: LONG, _count: LONG) -> HRESULT {
    i -= 1;
    while i >= 0 {
        SysFreeString((*(*object).members.offset(i as isize)).name);
        i -= 1;
    }
    heap_free((*object).members as *mut core::ffi::c_void);
    (*object).members = core::ptr::null_mut();
    (*object).nb_members = 0;
    return E_FAIL;
}

unsafe extern "C" fn get_member_dispid(object: *mut object, name: *const WCHAR) -> DISPID {
    let mut i: UINT;
    i = 0;
    while i < (*object).nb_members {
        if wcsicmp((*(*object).members.offset(i as isize)).name as *const wchar_t, name as *const wchar_t) == 0 {
            if (*(*object).members.offset(i as isize)).dispid == 0 {
                if (*(*object).members.offset(i as isize)).is_method != 0 {
                    (*object).last_dispid_method += 1;
                    (*(*object).members.offset(i as isize)).dispid = (*object).last_dispid_method;
                } else {
                    (*object).last_dispid += 1;
                    (*(*object).members.offset(i as isize)).dispid = (*object).last_dispid;
                }
            }
            return (*(*object).members.offset(i as isize)).dispid;
        }
        i = i.wrapping_add(1);
    }
    return DISPID_UNKNOWN;
}
unsafe extern "system" fn object_GetIDsOfNames(
    iface: *mut ISWbemObject,
    riid: *const IID,
    names: *mut LPOLESTR,
    count: UINT,
    lcid: LCID,
    dispid: *mut DISPID,
) -> HRESULT {
    let object: *mut object = impl_from_ISWbemObject(iface);
    let mut hr: HRESULT;
    let mut i: UINT;
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();

    if names.is_null() || count == 0 || dispid.is_null() {
        return E_INVALIDARG;
    }

    hr = init_members(object);
    if hr < 0 {
        return hr;
    }

    hr = get_typeinfo(ISWbemObject_tid, &mut typeinfo);
    if hr >= 0 {
        hr = ITypeInfo_GetIDsOfNames(typeinfo, names, count, dispid as *mut MEMBERID);
        ITypeInfo_Release(typeinfo);
    }
    if hr >= 0 {
        return hr;
    }

    i = 0;
    while i < count {
        *dispid.offset(i as isize) = get_member_dispid(object, *names.offset(i as isize) as *const WCHAR);
        if *dispid.offset(i as isize) == DISPID_UNKNOWN {
            break;
        }
        i = i.wrapping_add(1);
    }
    if i != count {
        return DISP_E_UNKNOWNNAME;
    }
    return S_OK;
}

unsafe extern "C" fn get_member_name(object: *mut object, dispid: DISPID) -> BSTR {
    let mut i: UINT;
    i = 0;
    while i < (*object).nb_members {
        if (*(*object).members.offset(i as isize)).dispid == dispid {
            return (*(*object).members.offset(i as isize)).name;
        }
        i = i.wrapping_add(1);
    }
    core::ptr::null_mut()
}

unsafe extern "system" fn object_Invoke(
    iface: *mut ISWbemObject,
    member: DISPID,
    riid: REFIID,
    lcid: LCID,
    flags: WORD,
    params: *mut DISPPARAMS,
    result: *mut VARIANT,
    excep_info: *mut EXCEPINFO,
    arg_err: *mut UINT,
) -> HRESULT {
    let object: *mut object = impl_from_ISWbemObject(iface);
    let mut name: BSTR;
    let mut typeinfo: *mut ITypeInfo = core::mem::zeroed();
    let mut hr: HRESULT;

    if member <= DISPID_BASE_METHOD as DISPID {
        hr = get_typeinfo(ISWbemObject_tid, &mut typeinfo);
        if hr >= 0 as HRESULT {
            hr = ITypeInfo_Invoke(
                typeinfo,
                &mut (*object).ISWbemObject_iface as *mut _ as PVOID,
                member,
                flags,
                params,
                result,
                excep_info,
                arg_err,
            );
            ITypeInfo_Release(typeinfo);
        }
        return hr;
    }

    if flags != (DISPATCH_METHOD | DISPATCH_PROPERTYGET) as WORD {
        return E_NOTIMPL as HRESULT;
    }
    name = get_member_name(object, member);
    if name.is_null() {
        return DISP_E_MEMBERNOTFOUND as HRESULT;
    }

    memset(params as *mut core::ffi::c_void, 0 as core::ffi::c_int, core::mem::size_of::<DISPPARAMS>());
    return IWbemClassObject_Get(
        (*object).object,
        name,
        0 as LONG,
        result,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    );
}
unsafe extern "system" fn object_Put_(
    iface: *mut ISWbemObject,
    iFlags: LONG,
    objWbemNamedValueSet: *mut IDispatch,
    objWbemObjectPath: *mut *mut ISWbemObjectPath,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn object_PutAsync_(
    iface: *mut ISWbemObject,
    objWbemSink: *mut IDispatch,
    iFlags: LONG,
    objWbemNamedValueSet: *mut IDispatch,
    objWbemAsyncContext: *mut IDispatch,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn object_Delete_(
    iface: *mut ISWbemObject,
    iFlags: LONG,
    objWbemNamedValueSet: *mut IDispatch,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn object_DeleteAsync_(
    iface: *mut ISWbemObject,
    objWbemSink: *mut IDispatch,
    iFlags: LONG,
    objWbemNamedValueSet: *mut IDispatch,
    objWbemAsyncContext: *mut IDispatch,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn object_Instances_(
    iface: *mut ISWbemObject,
    iFlags: LONG,
    objWbemNamedValueSet: *mut IDispatch,
    objWbemObjectSet: *mut *mut ISWbemObjectSet,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn object_InstancesAsync_(
    iface: *mut ISWbemObject,
    objWbemSink: *mut IDispatch,
    iFlags: LONG,
    objWbemNamedValueSet: *mut IDispatch,
    objWbemAsyncContext: *mut IDispatch,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn object_Subclasses_(
    iface: *mut ISWbemObject,
    iFlags: LONG,
    objWbemNamedValueSet: *mut IDispatch,
    objWbemObjectSet: *mut *mut ISWbemObjectSet,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn object_SubclassesAsync_(
    iface: *mut ISWbemObject,
    objWbemSink: *mut IDispatch,
    iFlags: LONG,
    objWbemNamedValueSet: *mut IDispatch,
    objWbemAsyncContext: *mut IDispatch,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn object_Associators_(
    iface: *mut ISWbemObject,
    strAssocClass: BSTR,
    strResultClass: BSTR,
    strResultRole: BSTR,
    strRole: BSTR,
    bClassesOnly: VARIANT_BOOL,
    bSchemaOnly: VARIANT_BOOL,
    strRequiredAssocQualifier: BSTR,
    strRequiredQualifier: BSTR,
    iFlags: LONG,
    objWbemNamedValueSet: *mut IDispatch,
    objWbemObjectSet: *mut *mut ISWbemObjectSet,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn object_AssociatorsAsync_(
    iface: *mut ISWbemObject,
    objWbemSink: *mut IDispatch,
    strAssocClass: BSTR,
    strResultClass: BSTR,
    strResultRole: BSTR,
    strRole: BSTR,
    bClassesOnly: VARIANT_BOOL,
    bSchemaOnly: VARIANT_BOOL,
    strRequiredAssocQualifier: BSTR,
    strRequiredQualifier: BSTR,
    iFlags: LONG,
    objWbemNamedValueSet: *mut IDispatch,
    objWbemAsyncContext: *mut IDispatch,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn object_References_(
    iface: *mut ISWbemObject,
    strResultClass: BSTR,
    strRole: BSTR,
    bClassesOnly: VARIANT_BOOL,
    bSchemaOnly: VARIANT_BOOL,
    strRequiredQualifier: BSTR,
    iFlags: LONG,
    objWbemNamedValueSet: *mut IDispatch,
    objWbemObjectSet: *mut *mut ISWbemObjectSet,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn object_ReferencesAsync_(
    iface: *mut ISWbemObject,
    objWbemSink: *mut IDispatch,
    strResultClass: BSTR,
    strRole: BSTR,
    bClassesOnly: VARIANT_BOOL,
    bSchemaOnly: VARIANT_BOOL,
    strRequiredQualifier: BSTR,
    iFlags: LONG,
    objWbemNamedValueSet: *mut IDispatch,
    objWbemAsyncContext: *mut IDispatch,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn object_ExecMethod_(
    iface: *mut ISWbemObject,
    strMethodName: BSTR,
    objWbemInParameters: *mut IDispatch,
    iFlags: LONG,
    objWbemNamedValueSet: *mut IDispatch,
    objWbemOutParameters: *mut *mut ISWbemObject,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn object_ExecMethodAsync_(
    iface: *mut ISWbemObject,
    objWbemSink: *mut IDispatch,
    strMethodName: BSTR,
    objWbemInParameters: *mut IDispatch,
    iFlags: LONG,
    objWbemNamedValueSet: *mut IDispatch,
    objWbemAsyncContext: *mut IDispatch,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn object_Clone_(
    iface: *mut ISWbemObject,
    objWbemObject: *mut *mut ISWbemObject,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn object_GetObjectText_(
    iface: *mut ISWbemObject,
    iFlags: LONG,
    strObjectText: *mut BSTR,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn object_SpawnDerivedClass_(
    iface: *mut ISWbemObject,
    iFlags: LONG,
    objWbemObject: *mut *mut ISWbemObject,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn object_SpawnInstance_(
    iface: *mut ISWbemObject,
    iFlags: LONG,
    objWbemObject: *mut *mut ISWbemObject,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn object_CompareTo_(
    iface: *mut ISWbemObject,
    objWbemObject: *mut IDispatch,
    iFlags: LONG,
    bResult: *mut VARIANT_BOOL,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn object_get_Qualifiers_(
    iface: *mut ISWbemObject,
    objWbemQualifierSet: *mut *mut ISWbemQualifierSet,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}

unsafe extern "system" fn object_get_Properties_(
    iface: *mut ISWbemObject,
    prop_set: *mut *mut ISWbemPropertySet,
) -> HRESULT {
    let object: *mut object = impl_from_ISWbemObject(iface);

    return SWbemPropertySet_create((*object).object, prop_set);
}
unsafe extern "system" fn object_get_Methods_(
    iface: *mut ISWbemObject,
    objWbemMethodSet: *mut *mut ISWbemMethodSet,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn object_get_Derivation_(
    iface: *mut ISWbemObject,
    strClassNameArray: *mut VARIANT,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn object_get_Path_(
    iface: *mut ISWbemObject,
    objWbemObjectPath: *mut *mut ISWbemObjectPath,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn object_get_Security_(
    iface: *mut ISWbemObject,
    objWbemSecurity: *mut *mut ISWbemSecurity,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}

unsafe extern "C" fn SWbemObject_create(
    wbem_object: *mut IWbemClassObject,
    obj: *mut *mut ISWbemObject,
) -> HRESULT {
    TRACE!("%p, %p\n", obj, wbem_object);
    let mut object: *mut object = core::ptr::null_mut::<object>();

    object = heap_alloc((core::mem::size_of::<object>() as SIZE_T) as _) as *mut object;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }
    (*object).ISWbemObject_iface.lpVtbl = &raw const object_vtbl;
    (*object).refs = 1;
    (*object).object = wbem_object;
    IWbemClassObject_AddRef((*object).object);
    (*object).members = core::ptr::null_mut::<member>();
    (*object).nb_members = 0;
    (*object).last_dispid = (DISPID_BASE as i32);
    (*object).last_dispid_method = (DISPID_BASE_METHOD as i32);

    *obj = &raw mut (*object).ISWbemObject_iface;

    return S_OK;
}

unsafe extern "C" fn impl_from_ISWbemObjectSet(iface: *mut ISWbemObjectSet) -> *mut objectset {
    CONTAINING_RECORD!(iface, objectset, ISWbemObjectSet_iface)
}

unsafe extern "system" fn objectset_AddRef(iface: *mut ISWbemObjectSet) -> ULONG {
    let objectset: *mut objectset = impl_from_ISWbemObjectSet(iface);
    return InterlockedIncrement(&raw mut (*objectset).refs) as ULONG;
}

unsafe extern "system" fn objectset_Release(iface: *mut ISWbemObjectSet) -> ULONG {
    let objectset: *mut objectset = impl_from_ISWbemObjectSet(iface);
    let refs: LONG = InterlockedDecrement(&raw mut (*objectset).refs as *mut LONG);
    if refs == 0 {
        IEnumWbemClassObject_Release((*objectset).objectenum);
        heap_free(objectset as *mut core::ffi::c_void);
    }
    return refs as ULONG;
}

unsafe extern "system" fn objectset_QueryInterface(
    iface: *mut ISWbemObjectSet,
    riid: REFIID,
    ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let objectset: *mut objectset = impl_from_ISWbemObjectSet(iface);
    let _ = objectset;

    if IsEqualGUID!(riid, &IID_ISWbemObjectSet) != false
        || IsEqualGUID!(riid, &IID_IDispatch) != false
        || IsEqualGUID!(riid, &IID_IUnknown) != false
    {
        *ppvObject = iface as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }
    ISWbemObjectSet_AddRef(iface);
    return S_OK;
}

unsafe extern "system" fn objectset_GetTypeInfoCount(
    iface: *mut ISWbemObjectSet,
    count: *mut UINT,
) -> HRESULT {
    let objectset: *mut objectset = impl_from_ISWbemObjectSet(iface);
    *count = 1;
    return S_OK;
}

unsafe extern "system" fn objectset_GetTypeInfo(
    iface: *mut ISWbemObjectSet,
    index: UINT,
    lcid: LCID,
    info: *mut *mut ITypeInfo,
) -> HRESULT {
    let objectset: *mut objectset = impl_from_ISWbemObjectSet(iface);
    let _ = objectset;

    return get_typeinfo(ISWbemObjectSet_tid, info);
}

unsafe extern "system" fn objectset_GetIDsOfNames(
    iface: *mut ISWbemObjectSet,
    riid: REFIID,
    names: *mut LPOLESTR,
    count: UINT,
    lcid: LCID,
    dispid: *mut DISPID,
) -> HRESULT {
    let objectset: *mut objectset = impl_from_ISWbemObjectSet(iface);
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT;

    if names.is_null() || count == 0 || dispid.is_null() {
        return E_INVALIDARG;
    }

    hr = get_typeinfo(ISWbemObjectSet_tid, &mut typeinfo);
    if 0 <= hr {
        hr = ITypeInfo_GetIDsOfNames(typeinfo, names, count, dispid);
        ITypeInfo_Release(typeinfo);
    }
    return hr;
}

unsafe extern "system" fn objectset_Invoke(
    iface: *mut ISWbemObjectSet,
    member: DISPID,
    riid: REFIID,
    lcid: LCID,
    flags: WORD,
    params: *mut DISPPARAMS,
    result: *mut VARIANT,
    excep_info: *mut EXCEPINFO,
    arg_err: *mut UINT,
) -> HRESULT {
    let objectset: *mut objectset = impl_from_ISWbemObjectSet(iface);
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = get_typeinfo(ISWbemObjectSet_tid, &mut typeinfo);
    if hr >= 0 {
        hr = ITypeInfo_Invoke(
            typeinfo,
            (core::ptr::addr_of_mut!((*objectset).ISWbemObjectSet_iface)).cast(),
            member,
            flags,
            params,
            result,
            excep_info,
            arg_err,
        );
        ITypeInfo_Release(typeinfo);
    }
    hr
}

unsafe extern "system" fn objectset_get__NewEnum(
    iface: *mut ISWbemObjectSet,
    pUnk: *mut *mut IUnknown,
) -> HRESULT {
    let objectset: *mut objectset = impl_from_ISWbemObjectSet(iface);
    let mut objectenum: *mut IEnumWbemClassObject = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = IEnumWbemClassObject_Clone((*objectset).objectenum, &mut objectenum);
    if 0 > hr {
        return hr;
    }

    hr = EnumVARIANT_create(objectenum, pUnk as *mut *mut IEnumVARIANT);
    IEnumWbemClassObject_Release(objectenum);
    return hr;
}
unsafe extern "system" fn objectset_Item(
    iface: *mut ISWbemObjectSet,
    strObjectPath: BSTR,
    iFlags: LONG,
    objWbemObject: *mut *mut ISWbemObject,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}

unsafe extern "system" fn objectset_get_Count(
    iface: *mut ISWbemObjectSet,
    iCount: *mut LONG,
) -> HRESULT {
    let objectset: *mut objectset = impl_from_ISWbemObjectSet(iface);

    *iCount = (*objectset).count;
    return S_OK;
}
unsafe extern "system" fn objectset_get_Security_(
    iface: *mut ISWbemObjectSet,
    objWbemSecurity: *mut *mut ISWbemSecurity,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn objectset_ItemIndex(
    iface: *mut ISWbemObjectSet,
    lIndex: LONG,
    objWbemObject: *mut *mut ISWbemObject,
) -> HRESULT {
    let objectset: *mut objectset = impl_from_ISWbemObjectSet(iface);
    let mut count: LONG = 0;
    let mut hr: HRESULT = 0;
    let mut enum_var: *mut IEnumVARIANT = core::ptr::null_mut();
    let mut var: VARIANT = core::mem::zeroed();

    *objWbemObject = core::ptr::null_mut();
    hr = ISWbemObjectSet_get_Count(iface, &mut count);
    if hr < 0 {
        return hr;
    }

    if lIndex >= count {
        return (WBEM_E_NOT_FOUND) as HRESULT;
    }

    hr = ISWbemObjectSet_get__NewEnum(iface, &mut enum_var as *mut *mut IEnumVARIANT as *mut *mut IUnknown);
    if hr < 0 {
        return hr;
    }

    IEnumVARIANT_Reset(enum_var);
    hr = IEnumVARIANT_Skip(enum_var, (lIndex) as ULONG);
    if hr >= 0 {
        hr = IEnumVARIANT_Next(enum_var, 1, &mut var, core::ptr::null_mut());
    }
    IEnumVARIANT_Release(enum_var);

    if hr >= 0 {
        if V_VT!(&mut var) == VT_DISPATCH {
            hr = IDispatch_QueryInterface(V_DISPATCH!(&mut var), &IID_ISWbemObject, objWbemObject as *mut *mut core::ffi::c_void);
        } else {
            hr = (WBEM_E_NOT_FOUND) as HRESULT;
        }
        VariantClear(&mut var);
    }

    hr
}

unsafe extern "C" fn get_object_count(iter: *mut IEnumWbemClassObject) -> LONG {
    let mut count: LONG = 0;
    while IEnumWbemClassObject_Skip(iter, (WBEM_INFINITE) as LONG, 1) == S_OK {
        count += 1;
    }
    IEnumWbemClassObject_Reset(iter);
    return count;
}

unsafe extern "C" fn SWbemObjectSet_create(
    wbem_objectenum: *mut IEnumWbemClassObject,
    obj: *mut *mut ISWbemObjectSet,
) -> HRESULT {
    TRACE!("%p, %p\n", obj, wbem_objectenum);
    let mut objectset: *mut objectset;

    objectset = heap_alloc((core::mem::size_of::<objectset>() as SIZE_T) as _) as *mut objectset;
    if objectset.is_null() {
        return E_OUTOFMEMORY;
    }
    (*objectset).ISWbemObjectSet_iface.lpVtbl = &raw const objectset_vtbl;
    (*objectset).refs = 1;
    (*objectset).objectenum = wbem_objectenum;
    IEnumWbemClassObject_AddRef((*objectset).objectenum);
    (*objectset).count = get_object_count((*objectset).objectenum);

    *obj = &raw mut (*objectset).ISWbemObjectSet_iface;
    return S_OK;
}

unsafe extern "C" fn impl_from_IEnumVARIANT(iface: *mut IEnumVARIANT) -> *mut enumvar {
    return CONTAINING_RECORD!(iface, enumvar, IEnumVARIANT_iface);
}

unsafe extern "system" fn enumvar_AddRef(iface: *mut IEnumVARIANT) -> ULONG {
    let enumvar: *mut enumvar = impl_from_IEnumVARIANT(iface);
    return InterlockedIncrement(&raw mut (*enumvar).refs as *mut ::core::ffi::c_long) as ULONG;
}

unsafe extern "system" fn enumvar_Release(iface: *mut IEnumVARIANT) -> ULONG {
    let enumvar: *mut enumvar = impl_from_IEnumVARIANT(iface);
    let refs: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*enumvar).refs) as *mut LONG);
    if refs == 0 {
        IEnumWbemClassObject_Release((*enumvar).objectenum);
        heap_free(enumvar as *mut core::ffi::c_void);
    }
    return refs as ULONG;
}

unsafe extern "system" fn enumvar_QueryInterface(
    iface: *mut IEnumVARIANT,
    riid: REFIID,
    ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let enumvar: *mut enumvar = impl_from_IEnumVARIANT(iface);

    if IsEqualGUID!(riid, &raw const IID_IEnumVARIANT) != false
        || IsEqualGUID!(riid, &raw const IID_IUnknown) != false
    {
        *ppvObject = iface as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }
    IEnumVARIANT_AddRef(iface);
    return S_OK;
}

unsafe extern "system" fn enumvar_Next(
    iface: *mut IEnumVARIANT,
    celt: ULONG,
    var: *mut VARIANT,
    fetched: *mut ULONG,
) -> HRESULT {
    let enumvar: *mut enumvar = impl_from_IEnumVARIANT(iface);
    let mut obj: *mut IWbemClassObject = core::ptr::null_mut::<IWbemClassObject>();
    let mut count: ULONG = 0;

    if celt != 0 {
        IEnumWbemClassObject_Next(
            (*enumvar).objectenum,
            (WBEM_INFINITE) as LONG,
            1,
            &raw mut obj,
            &raw mut count,
        );
    }
    if count != 0 {
        let mut sobj: *mut ISWbemObject = core::ptr::null_mut::<ISWbemObject>();
        let mut hr: HRESULT = 0;

        hr = SWbemObject_create(obj, &raw mut sobj);
        IWbemClassObject_Release(obj);
        if hr < 0 {
            return hr;
        }

        (*var).n1.n2.vt = VT_DISPATCH;
        (*var).n1.n2.n3.pdispVal = sobj as *mut IDispatch;
    }
    if !fetched.is_null() {
        *fetched = count;
    }
    if count < celt { S_FALSE } else { S_OK }
}

unsafe extern "system" fn enumvar_Skip(iface: *mut IEnumVARIANT, celt: ULONG) -> HRESULT {
    let enumvar: *mut enumvar = impl_from_IEnumVARIANT(iface);

    return IEnumWbemClassObject_Skip((*enumvar).objectenum, (WBEM_INFINITE) as LONG, celt);
}

unsafe extern "system" fn enumvar_Reset(iface: *mut IEnumVARIANT) -> HRESULT {
    let enumvar: *mut enumvar = impl_from_IEnumVARIANT(iface);

    return IEnumWbemClassObject_Reset((*enumvar).objectenum);
}
unsafe extern "system" fn enumvar_Clone(
    iface: *mut IEnumVARIANT,
    penum: *mut *mut IEnumVARIANT,
) -> HRESULT {
    FIXME!("%p, %p\n", iface, penum);
    E_NOTIMPL
}

unsafe extern "C" fn EnumVARIANT_create(
    objectenum: *mut IEnumWbemClassObject,
    obj: *mut *mut IEnumVARIANT,
) -> HRESULT {
    let mut enumvar: *mut enumvar = core::ptr::null_mut::<enumvar>();

    enumvar = heap_alloc((core::mem::size_of::<enumvar>() as SIZE_T) as _) as *mut enumvar;
    if enumvar.is_null() {
        return E_OUTOFMEMORY;
    }
    (*enumvar).IEnumVARIANT_iface.lpVtbl = &raw const enumvar_vtbl as *const IEnumVARIANTVtbl;
    (*enumvar).refs = 1;
    (*enumvar).objectenum = objectenum;
    IEnumWbemClassObject_AddRef((*enumvar).objectenum);

    *obj = &raw mut (*enumvar).IEnumVARIANT_iface;

    return S_OK;
}

unsafe extern "C" fn impl_from_ISWbemServices(iface: *mut ISWbemServices) -> *mut services {
    CONTAINING_RECORD!(iface, services, ISWbemServices_iface)
}
unsafe extern "system" fn services_AddRef(iface: *mut ISWbemServices) -> ULONG {
    let services: *mut services = impl_from_ISWbemServices(iface);
    return InterlockedIncrement(core::ptr::addr_of_mut!((*services).refs)) as ULONG;
}

unsafe extern "system" fn services_Release(iface: *mut ISWbemServices) -> ULONG {
    let services: *mut services = impl_from_ISWbemServices(iface);
    let refs: LONG = InterlockedDecrement(&raw mut (*services).refs as *mut LONG);
    if refs == 0 {
        IWbemServices_Release((*services).services);
        heap_free(services as *mut core::ffi::c_void);
    }
    refs as ULONG
}

unsafe extern "system" fn services_QueryInterface(
    iface: *mut ISWbemServices,
    riid: REFIID,
    ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let services: *mut services = impl_from_ISWbemServices(iface);

    if IsEqualGUID!(riid, &IID_ISWbemServices)
        || IsEqualGUID!(riid, &IID_IDispatch)
        || IsEqualGUID!(riid, &IID_IUnknown)
    {
        *ppvObject = iface as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }
    ISWbemServices_AddRef(iface);
    return S_OK;
}

unsafe extern "system" fn services_GetTypeInfoCount(
    iface: *mut ISWbemServices,
    count: *mut UINT,
) -> HRESULT {
    let services: *mut services = impl_from_ISWbemServices(iface);

    *count = 1;
    return S_OK;
}

unsafe extern "system" fn services_GetTypeInfo(
    iface: *mut ISWbemServices,
    index: UINT,
    lcid: LCID,
    info: *mut *mut ITypeInfo,
) -> HRESULT {
    let services: *mut services = impl_from_ISWbemServices(iface);
    let _ = (index, lcid, services);

    return get_typeinfo(ISWbemServices_tid, info);
}

unsafe extern "system" fn services_GetIDsOfNames(
    iface: *mut ISWbemServices,
    riid: REFIID,
    names: *mut LPOLESTR,
    count: UINT,
    lcid: LCID,
    dispid: *mut DISPID,
) -> HRESULT {
    let services: *mut services = impl_from_ISWbemServices(iface);
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT;

    if names.is_null() || count == 0 || dispid.is_null() {
        return E_INVALIDARG;
    }

    hr = get_typeinfo(ISWbemServices_tid, &mut typeinfo);
    if 0 <= hr {
        hr = ITypeInfo_GetIDsOfNames(typeinfo, names, count, dispid);
        ITypeInfo_Release(typeinfo);
    }
    return hr;
}
unsafe extern "system" fn services_Invoke(
    iface: *mut ISWbemServices,
    member: DISPID,
    riid: REFIID,
    lcid: LCID,
    flags: WORD,
    params: *mut DISPPARAMS,
    result: *mut VARIANT,
    excep_info: *mut EXCEPINFO,
    arg_err: *mut UINT,
) -> HRESULT {
    let services: *mut services = impl_from_ISWbemServices(iface);
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = get_typeinfo(ISWbemServices_tid, &mut typeinfo);
    if 0 <= hr {
        hr = ITypeInfo_Invoke(
            typeinfo,
            &mut (*services).ISWbemServices_iface as *mut _ as PVOID,
            member,
            flags,
            params,
            result,
            excep_info,
            arg_err,
        );
        ITypeInfo_Release(typeinfo);
    }
    hr
}

unsafe extern "system" fn services_Get(
    iface: *mut ISWbemServices,
    strObjectPath: BSTR,
    iFlags: LONG,
    objWbemNamedValueSet: *mut IDispatch,
    objWbemObject: *mut *mut ISWbemObject,
) -> HRESULT {
    let services: *mut services = impl_from_ISWbemServices(iface);
    let mut obj: *mut IWbemClassObject = core::ptr::null_mut();
    let mut hr: HRESULT;

    if !objWbemNamedValueSet.is_null() {
        FIXME!("ignoring context\n");
    }

    hr = IWbemServices_GetObject(
        (*services).services,
        strObjectPath,
        iFlags,
        core::ptr::null_mut(),
        &mut obj,
        core::ptr::null_mut(),
    );
    if hr != S_OK {
        return hr;
    }

    hr = SWbemObject_create(obj, objWbemObject);
    IWbemClassObject_Release(obj);
    hr
}
unsafe extern "system" fn services_GetAsync(
    iface: *mut ISWbemServices,
    objWbemSink: *mut IDispatch,
    strObjectPath: BSTR,
    iFlags: LONG,
    objWbemNamedValueSet: *mut IDispatch,
    objWbemAsyncContext: *mut IDispatch,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn services_Delete(
    iface: *mut ISWbemServices,
    strObjectPath: BSTR,
    iFlags: LONG,
    objWbemNamedValueSet: *mut IDispatch,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn services_DeleteAsync(
    This: *mut ISWbemServices,
    objWbemSink: *mut IDispatch,
    strObjectPath: BSTR,
    iFlags: LONG,
    objWbemNamedValueSet: *mut IDispatch,
    objWbemAsyncContext: *mut IDispatch,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}

unsafe extern "C" fn build_query_string(class: *const WCHAR) -> BSTR {
    static selectW: [u16; 15] = [
    0x0053u16, 0x0045, 0x004C, 0x0045, 0x0043, 0x0054, 0x0020, 0x002A, 0x0020, 0x0046,
    0x0052, 0x004F, 0x004D, 0x0020, 0x0000,
];
    let mut len: UINT = (lstrlenW(class as LPCWSTR) as usize)
        .wrapping_add(
            (::core::mem::size_of::<[WCHAR; 15]>() as usize)
                .wrapping_div(::core::mem::size_of::<WCHAR>() as usize),
        ) as UINT;
    let mut ret: BSTR = ::core::ptr::null_mut::<OLECHAR>();
    ret = SysAllocStringLen(::core::ptr::null::<OLECHAR>(), len);
    if ret.is_null() {
        return ::core::ptr::null_mut::<OLECHAR>();
    }
    lstrcpyW(ret as LPWSTR, &raw const selectW as LPCWSTR);
    lstrcatW(ret as LPWSTR, class as LPCWSTR);
    return ret;
}

unsafe extern "system" fn services_InstancesOf(
    iface: *mut ISWbemServices,
    strClass: BSTR,
    iFlags: LONG,
    objWbemNamedValueSet: *mut IDispatch,
    objWbemObjectSet: *mut *mut ISWbemObjectSet,
) -> HRESULT {
    TRACE!("%p, %s, %x, %p, %p\n", iface, debugstr_w(strClass), iFlags, objWbemNamedValueSet, objWbemObjectSet);
    static wqlW: [u16; 4] = [0x0057u16, 0x0051, 0x004C, 0x0000];
    let mut query: BSTR = core::ptr::null_mut();
    let mut wql: BSTR = SysAllocString(wqlW.as_ptr());
    let mut hr: HRESULT;

    query = build_query_string(strClass);
    if query.is_null() {
        SysFreeString(wql);
        return E_OUTOFMEMORY;
    }
    hr = ISWbemServices_ExecQuery(iface, query, wql, iFlags, objWbemNamedValueSet, objWbemObjectSet);
    SysFreeString(wql);
    SysFreeString(query);
    return hr;
}
unsafe extern "system" fn services_InstancesOfAsync(
    iface: *mut ISWbemServices,
    objWbemSink: *mut IDispatch,
    strClass: BSTR,
    iFlags: LONG,
    objWbemNamedValueSet: *mut IDispatch,
    objWbemAsyncContext: *mut IDispatch,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn services_SubclassesOf(
    iface: *mut ISWbemServices,
    strSuperclass: BSTR,
    iFlags: LONG,
    objWbemNamedValueSet: *mut IDispatch,
    objWbemObjectSet: *mut *mut ISWbemObjectSet,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn services_SubclassesOfAsync(
    iface: *mut ISWbemServices,
    objWbemSink: *mut IDispatch,
    strSuperclass: BSTR,
    iFlags: LONG,
    objWbemNamedValueSet: *mut IDispatch,
    objWbemAsyncContext: *mut IDispatch,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn services_ExecQuery(
    iface: *mut ISWbemServices,
    strQuery: BSTR,
    strQueryLanguage: BSTR,
    iFlags: LONG,
    objWbemNamedValueSet: *mut IDispatch,
    objWbemObjectSet: *mut *mut ISWbemObjectSet,
) -> HRESULT {
    let services: *mut services = impl_from_ISWbemServices(iface);
    let mut iter: *mut IEnumWbemClassObject = core::ptr::null_mut::<IEnumWbemClassObject>();
    let mut hr: HRESULT;

    if !objWbemNamedValueSet.is_null() {
        FIXME!("ignoring context\n");
    }

    hr = IWbemServices_ExecQuery(
        (*services).services,
        strQueryLanguage,
        strQuery,
        iFlags,
        core::ptr::null_mut::<IWbemContext>(),
        &raw mut iter,
    );
    if hr != S_OK {
        return hr;
    }

    hr = SWbemObjectSet_create(iter, objWbemObjectSet);
    IEnumWbemClassObject_Release(iter);
    return hr;
}
unsafe extern "system" fn services_ExecQueryAsync(
    iface: *mut ISWbemServices,
    objWbemSink: *mut IDispatch,
    strQuery: BSTR,
    strQueryLanguage: BSTR,
    lFlags: LONG,
    objWbemNamedValueSet: *mut IDispatch,
    objWbemAsyncContext: *mut IDispatch,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn services_AssociatorsOf(
    iface: *mut ISWbemServices,
    strObjectPath: BSTR,
    strAssocClass: BSTR,
    strResultClass: BSTR,
    strResultRole: BSTR,
    strRole: BSTR,
    bClassesOnly: VARIANT_BOOL,
    bSchemaOnly: VARIANT_BOOL,
    strRequiredAssocQualifier: BSTR,
    strRequiredQualifier: BSTR,
    iFlags: LONG,
    objWbemNamedValueSet: *mut IDispatch,
    objWbemObjectSet: *mut *mut ISWbemObjectSet,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn services_AssociatorsOfAsync(
    iface: *mut ISWbemServices,
    objWbemSink: *mut IDispatch,
    strObjectPath: BSTR,
    strAssocClass: BSTR,
    strResultClass: BSTR,
    strResultRole: BSTR,
    strRole: BSTR,
    bClassesOnly: VARIANT_BOOL,
    bSchemaOnly: VARIANT_BOOL,
    strRequiredAssocQualifier: BSTR,
    strRequiredQualifier: BSTR,
    iFlags: LONG,
    objWbemNamedValueSet: *mut IDispatch,
    objWbemAsyncContext: *mut IDispatch,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn services_ReferencesTo(
    iface: *mut ISWbemServices,
    strObjectPath: BSTR,
    strResultClass: BSTR,
    strRole: BSTR,
    bClassesOnly: VARIANT_BOOL,
    bSchemaOnly: VARIANT_BOOL,
    strRequiredQualifier: BSTR,
    iFlags: LONG,
    objWbemNamedValueSet: *mut IDispatch,
    objWbemObjectSet: *mut *mut ISWbemObjectSet,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn services_ReferencesToAsync(
    iface: *mut ISWbemServices,
    objWbemSink: *mut IDispatch,
    strObjectPath: BSTR,
    strResultClass: BSTR,
    strRole: BSTR,
    bClassesOnly: VARIANT_BOOL,
    bSchemaOnly: VARIANT_BOOL,
    strRequiredQualifier: BSTR,
    iFlags: LONG,
    objWbemNamedValueSet: *mut IDispatch,
    objWbemAsyncContext: *mut IDispatch,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn services_ExecNotificationQuery(
    iface: *mut ISWbemServices,
    strQuery: BSTR,
    strQueryLanguage: BSTR,
    iFlags: LONG,
    objWbemNamedValueSet: *mut IDispatch,
    objWbemEventSource: *mut *mut ISWbemEventSource,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn services_ExecNotificationQueryAsync(
    iface: *mut ISWbemServices,
    objWbemSink: *mut IDispatch,
    strQuery: BSTR,
    strQueryLanguage: BSTR,
    iFlags: LONG,
    objWbemNamedValueSet: *mut IDispatch,
    objWbemAsyncContext: *mut IDispatch,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn services_ExecMethod(
    iface: *mut ISWbemServices,
    strObjectPath: BSTR,
    strMethodName: BSTR,
    objWbemInParameters: *mut IDispatch,
    iFlags: LONG,
    objWbemNamedValueSet: *mut IDispatch,
    objWbemOutParameters: *mut *mut ISWbemObject,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn services_ExecMethodAsync(
    iface: *mut ISWbemServices,
    objWbemSink: *mut IDispatch,
    strObjectPath: BSTR,
    strMethodName: BSTR,
    objWbemInParameters: *mut IDispatch,
    iFlags: LONG,
    objWbemNamedValueSet: *mut IDispatch,
    objWbemAsyncContext: *mut IDispatch,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}

unsafe extern "system" fn services_get_Security_(
    iface: *mut ISWbemServices,
    objWbemSecurity: *mut *mut ISWbemSecurity,
) -> HRESULT {
    TRACE!("%p, %p\n", iface, objWbemSecurity);
    if objWbemSecurity.is_null() {
        return E_INVALIDARG;
    }

    return ISWbemSecurity_create(objWbemSecurity);
}

unsafe extern "C" fn SWbemServices_create(
    wbem_services: *mut IWbemServices,
    obj: *mut *mut ISWbemServices,
) -> HRESULT {
    TRACE!("%p, %p\n", obj, wbem_services);
    let mut services: *mut services;

    services = heap_alloc(core::mem::size_of::<services>()) as *mut services;
    if services.is_null() {
        return E_OUTOFMEMORY;
    }
    (*services).ISWbemServices_iface.lpVtbl = core::ptr::addr_of!(services_vtbl);
    (*services).refs = 1;
    (*services).services = wbem_services;
    IWbemServices_AddRef((*services).services);

    *obj = core::ptr::addr_of_mut!((*services).ISWbemServices_iface);
    return S_OK;
}

unsafe extern "C" fn impl_from_ISWbemLocator(iface: *mut ISWbemLocator) -> *mut locator {
    return CONTAINING_RECORD!(iface, locator, ISWbemLocator_iface);
}

unsafe extern "system" fn locator_AddRef(iface: *mut ISWbemLocator) -> ULONG {
    let locator: *mut locator = impl_from_ISWbemLocator(iface);
    return InterlockedIncrement(core::ptr::addr_of_mut!((*locator).refs)) as ULONG;
}

unsafe extern "system" fn locator_Release(iface: *mut ISWbemLocator) -> ULONG {
    let locator: *mut locator = impl_from_ISWbemLocator(iface);
    let refs: LONG = InterlockedDecrement(&raw mut (*locator).refs as *mut ::core::ffi::c_long) as LONG;
    if refs == 0 {
        if !(*locator).locator.is_null() {
            IWbemLocator_Release((*locator).locator);
        }
        heap_free(locator as *mut ::core::ffi::c_void);
    }
    return refs as ULONG;
}

unsafe extern "system" fn locator_QueryInterface(
    iface: *mut ISWbemLocator,
    riid: REFIID,
    ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let locator: *mut locator = impl_from_ISWbemLocator(iface);

    if IsEqualGUID!(riid, &IID_ISWbemLocator)
        || IsEqualGUID!(riid, &IID_IDispatch)
        || IsEqualGUID!(riid, &IID_IUnknown)
    {
        *ppvObject = iface as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }
    ISWbemLocator_AddRef(iface);
    return S_OK;
}
unsafe extern "system" fn locator_GetTypeInfoCount(
    mut iface: *mut ISWbemLocator,
    mut count: *mut UINT,
) -> HRESULT {
    let mut locator: *mut locator = impl_from_ISWbemLocator(iface);

    *count = 1;
    return S_OK;
}

unsafe extern "system" fn locator_GetTypeInfo(
    iface: *mut ISWbemLocator,
    index: UINT,
    lcid: LCID,
    info: *mut *mut ITypeInfo,
) -> HRESULT {
    let locator: *mut locator = impl_from_ISWbemLocator(iface);
    return get_typeinfo(ISWbemLocator_tid, info);
}

unsafe extern "system" fn locator_GetIDsOfNames(
    iface: *mut ISWbemLocator,
    riid: REFIID,
    names: *mut LPOLESTR,
    count: UINT,
    lcid: LCID,
    dispid: *mut DISPID,
) -> HRESULT {
    let locator: *mut locator = impl_from_ISWbemLocator(iface);
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT;

    if names.is_null() || count == 0 || dispid.is_null() {
        return E_INVALIDARG;
    }

    hr = get_typeinfo(ISWbemLocator_tid, &mut typeinfo);
    if ((hr) >= 0) {
        hr = ITypeInfo_GetIDsOfNames(typeinfo, names, count, dispid);
        ITypeInfo_Release(typeinfo);
    }
    hr
}

unsafe extern "system" fn locator_Invoke(
    iface: *mut ISWbemLocator,
    member: DISPID,
    riid: REFIID,
    lcid: LCID,
    flags: WORD,
    params: *mut DISPPARAMS,
    result: *mut VARIANT,
    excep_info: *mut EXCEPINFO,
    arg_err: *mut UINT,
) -> HRESULT {
    let locator: *mut locator = impl_from_ISWbemLocator(iface);
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = get_typeinfo(ISWbemLocator_tid, &raw mut typeinfo);
    if 0 <= hr {
        hr = ITypeInfo_Invoke(
            typeinfo,
            &raw mut (*locator).ISWbemLocator_iface as PVOID,
            member as MEMBERID,
            flags,
            params,
            result,
            excep_info,
            arg_err,
        );
        ITypeInfo_Release(typeinfo);
    }
    hr
}

unsafe extern "C" fn build_resource_string(mut server: BSTR, mut namespace: BSTR) -> BSTR {
    static defaultW: [u16; 13] = [
    0x0072u16, 0x006F, 0x006F, 0x0074, 0x005C, 0x0064, 0x0065, 0x0066, 0x0061, 0x0075,
    0x006C, 0x0074, 0x0000,
];
    let mut len: ULONG;
    let mut len_server: ULONG = 0;
    let mut len_namespace: ULONG = 0;
    let mut ret: BSTR;

    if !server.is_null() && *server != 0 {
        len_server = lstrlenW(server as LPCWSTR) as ULONG;
    } else {
        len_server = 1;
    }
    if !namespace.is_null() && *namespace != 0 {
        len_namespace = lstrlenW(namespace as LPCWSTR) as ULONG;
    } else {
        len_namespace = (ARRAY_SIZE!(defaultW)) as ULONG - 1;
    }

    ret = SysAllocStringLen(
        core::ptr::null_mut(),
        (2 + len_server + 1 + len_namespace) as UINT,
    );
    if ret.is_null() {
        return core::ptr::null_mut();
    }

    *ret.offset(0) = '\\' as u16;
    *ret.offset(1) = '\\' as u16;
    if !server.is_null() && *server != 0 {
        lstrcpyW(ret.offset(2), server as LPCWSTR);
    } else {
        *ret.offset(2) = '.' as u16;
    }

    len = len_server + 2;
    let idx = len;
    len = len.wrapping_add(1);
    *ret.offset(idx as isize) = '\\' as u16;

    if !namespace.is_null() && *namespace != 0 {
        lstrcpyW(ret.offset(len as isize), namespace as LPCWSTR);
    } else {
        lstrcpyW(ret.offset(len as isize), defaultW.as_ptr());
    }
    ret
}

unsafe extern "system" fn locator_ConnectServer(
    iface: *mut ISWbemLocator,
    strServer: BSTR,
    strNamespace: BSTR,
    strUser: BSTR,
    strPassword: BSTR,
    strLocale: BSTR,
    strAuthority: BSTR,
    iSecurityFlags: LONG,
    objWbemNamedValueSet: *mut IDispatch,
    objWbemServices: *mut *mut ISWbemServices,
) -> HRESULT {
    let locator: *mut locator = impl_from_ISWbemLocator(iface);
    let mut services: *mut IWbemServices = core::ptr::null_mut();
    let mut resource: BSTR;
    let mut hr: HRESULT;

    if !objWbemNamedValueSet.is_null() {
        FIXME!("context not supported\n");
    }

    if (*locator).locator.is_null() {
        hr = CoCreateInstance(
            &CLSID_WbemLocator,
            core::ptr::null_mut(),
            CLSCTX_INPROC_SERVER,
            &IID_IWbemLocator,
            &raw mut (*locator).locator as *mut *mut core::ffi::c_void,
        );
        if hr != S_OK {
            return hr;
        }
    }

    resource = build_resource_string(strServer, strNamespace);
    if resource.is_null() {
        return E_OUTOFMEMORY;
    }
    hr = IWbemLocator_ConnectServer(
        (*locator).locator,
        resource,
        strUser,
        strPassword,
        strLocale,
        iSecurityFlags,
        strAuthority,
        core::ptr::null_mut(),
        &raw mut services,
    );
    SysFreeString(resource);
    if hr != S_OK {
        return hr;
    }

    hr = SWbemServices_create(services, objWbemServices);
    IWbemServices_Release(services);
    hr
}

unsafe extern "system" fn locator_get_Security_(
    iface: *mut ISWbemLocator,
    objWbemSecurity: *mut *mut ISWbemSecurity,
) -> HRESULT {
    TRACE!("%p, %p\n", iface, objWbemSecurity);
    if objWbemSecurity.is_null() {
        return E_INVALIDARG;
    }

    return ISWbemSecurity_create(objWbemSecurity);
}
#[no_mangle]
pub unsafe extern "C" fn SWbemLocator_create(obj: *mut LPVOID) -> HRESULT {
    TRACE!("%p\n", obj);
    let mut locator: *mut locator = core::ptr::null_mut();

    locator = heap_alloc((core::mem::size_of::<locator>() as SIZE_T) as _) as *mut locator;
    if locator.is_null() {
        return E_OUTOFMEMORY;
    }
    (*locator).ISWbemLocator_iface.lpVtbl = core::ptr::addr_of!(locator_vtbl);
    (*locator).refs = 1;
    (*locator).locator = core::ptr::null_mut();

    *obj = core::ptr::addr_of_mut!((*locator).ISWbemLocator_iface) as *mut core::ffi::c_void;

    return S_OK;
}

unsafe extern "C" fn impl_from_ISWbemSecurity(iface: *mut ISWbemSecurity) -> *mut security {
    return CONTAINING_RECORD!(iface, security, ISWbemSecurity_iface);
}

unsafe extern "system" fn security_AddRef(iface: *mut ISWbemSecurity) -> ULONG {
    let security: *mut security = impl_from_ISWbemSecurity(iface);
    return InterlockedIncrement(core::ptr::addr_of_mut!((*security).refs)) as ULONG;
}
unsafe extern "system" fn security_Release(iface: *mut ISWbemSecurity) -> ULONG {
    let security: *mut security = impl_from_ISWbemSecurity(iface);
    let refs: LONG = InterlockedDecrement(&raw mut (*security).refs as *mut LONG);
    if refs == 0 {
        heap_free(security as *mut core::ffi::c_void);
    }
    refs as ULONG
}

unsafe extern "system" fn security_QueryInterface(
    iface: *mut ISWbemSecurity,
    riid: REFIID,
    ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let security: *mut security = impl_from_ISWbemSecurity(iface);

    if IsEqualGUID!(riid, &raw const IID_ISWbemSecurity)
        || IsEqualGUID!(riid, &raw const IID_IDispatch)
        || IsEqualGUID!(riid, &raw const IID_IUnknown)
    {
        *ppvObject = iface as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }
    ISWbemSecurity_AddRef(iface);
    return S_OK;
}

unsafe extern "system" fn security_GetTypeInfoCount(
    iface: *mut ISWbemSecurity,
    count: *mut UINT,
) -> HRESULT {
    let security: *mut security = impl_from_ISWbemSecurity(iface);
    *count = 1 as UINT;
    return S_OK;
}

unsafe extern "system" fn security_GetTypeInfo(
    iface: *mut ISWbemSecurity,
    index: UINT,
    lcid: LCID,
    info: *mut *mut ITypeInfo,
) -> HRESULT {
    let security: *mut security = impl_from_ISWbemSecurity(iface);
    let _ = (security, index, lcid);

    return get_typeinfo(ISWbemSecurity_tid, info);
}
unsafe extern "system" fn security_GetIDsOfNames(
    iface: *mut ISWbemSecurity,
    riid: *const IID,
    names: *mut LPOLESTR,
    count: UINT,
    lcid: LCID,
    dispid: *mut DISPID,
) -> HRESULT {
    let security: *mut security = impl_from_ISWbemSecurity(iface);
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT;

    if names.is_null() || count == 0 || dispid.is_null() {
        return E_INVALIDARG;
    }

    hr = get_typeinfo(ISWbemSecurity_tid, &mut typeinfo);
    if hr >= 0 {
        hr = ITypeInfo_GetIDsOfNames(typeinfo, names, count, dispid);
        ITypeInfo_Release(typeinfo);
    }
    return hr;
}

unsafe extern "system" fn security_Invoke(
    iface: *mut ISWbemSecurity,
    member: DISPID,
    riid: REFIID,
    lcid: LCID,
    flags: WORD,
    params: *mut DISPPARAMS,
    result: *mut VARIANT,
    excep_info: *mut EXCEPINFO,
    arg_err: *mut UINT,
) -> HRESULT {
    let security: *mut security = impl_from_ISWbemSecurity(iface);
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = get_typeinfo(ISWbemSecurity_tid, &mut typeinfo);
    if (hr) >= 0 {
        hr = ITypeInfo_Invoke(
            typeinfo,
            (core::ptr::addr_of_mut!((*security).ISWbemSecurity_iface)).cast(),
            member,
            flags,
            params,
            result,
            excep_info,
            arg_err,
        );
        ITypeInfo_Release(typeinfo);
    }
    return hr;
}
unsafe extern "system" fn security_get_ImpersonationLevel(
    iface: *mut ISWbemSecurity,
    impersonation_level: *mut WbemImpersonationLevelEnum,
) -> HRESULT {
    let security: *mut security = impl_from_ISWbemSecurity(iface);

    if impersonation_level.is_null() {
        return E_INVALIDARG;
    }

    *impersonation_level = (*security).implevel;
    return S_OK;
}

unsafe extern "system" fn security_put_ImpersonationLevel(
    iface: *mut ISWbemSecurity,
    impersonation_level: WbemImpersonationLevelEnum,
) -> HRESULT {
    let security: *mut security = impl_from_ISWbemSecurity(iface);

    (*security).implevel = impersonation_level;
    return S_OK;
}
unsafe extern "system" fn security_get_AuthenticationLevel(
    iface: *mut ISWbemSecurity,
    authentication_level: *mut WbemAuthenticationLevelEnum,
) -> HRESULT {
    let security: *mut security = impl_from_ISWbemSecurity(iface);

    if authentication_level.is_null() {
        return E_INVALIDARG;
    }

    *authentication_level = (*security).authlevel;
    return S_OK;
}

unsafe extern "system" fn security_put_AuthenticationLevel(
    iface: *mut ISWbemSecurity,
    authentication_level: WbemAuthenticationLevelEnum,
) -> HRESULT {
    let security: *mut security = impl_from_ISWbemSecurity(iface);

    (*security).authlevel = authentication_level;
    return S_OK;
}

unsafe extern "system" fn security_get_Privileges(
    iface: *mut ISWbemSecurity,
    privilege_set: *mut *mut ISWbemPrivilegeSet,
) -> HRESULT {
    let security: *mut security = impl_from_ISWbemSecurity(iface);

    if privilege_set.is_null() {
        return E_INVALIDARG;
    }

    return E_NOTIMPL;
}

unsafe extern "C" fn ISWbemSecurity_create(obj: *mut *mut ISWbemSecurity) -> HRESULT {
    TRACE!("%p\n", obj);
    let mut security: *mut security = heap_alloc((core::mem::size_of::<security>() as SIZE_T) as _) as *mut security;
    if security.is_null() {
        return E_OUTOFMEMORY;
    }
    (*security).ISWbemSecurity_iface.lpVtbl = &raw const security_vtbl;
    (*security).refs = 1;
    (*security).implevel = wbemImpersonationLevelImpersonate;
    (*security).authlevel = wbemAuthenticationLevelPktPrivacy;

    *obj = &raw mut (*security).ISWbemSecurity_iface;
    return S_OK;
}

// COM vtable tables — generated from locator.c by vtbl_gen.py
/// locator.c:265 `static const ISWbemPropertyVtbl property_vtbl`  (slot order: rust:types_amd64.rs)
pub static property_vtbl: ISWbemPropertyVtbl = ISWbemPropertyVtbl {
    QueryInterface: Some(property_QueryInterface),
    AddRef: Some(property_AddRef),
    Release: Some(property_Release),
    GetTypeInfoCount: Some(property_GetTypeInfoCount),
    GetTypeInfo: Some(property_GetTypeInfo),
    GetIDsOfNames: Some(property_GetIDsOfNames),
    Invoke: Some(property_Invoke),
    get_Value: Some(property_get_Value),
    put_Value: Some(property_put_Value),
    get_Name: Some(property_get_Name),
    get_IsLocal: Some(property_get_IsLocal),
    get_Origin: Some(property_get_Origin),
    get_CIMType: Some(property_get_CIMType),
    get_Qualifiers_: Some(property_get_Qualifiers_),
    get_IsArray: Some(property_get_IsArray),
};

/// locator.c:467 `static const ISWbemPropertySetVtbl propertyset_vtbl`  (slot order: rust:types_amd64.rs)
pub static propertyset_vtbl: ISWbemPropertySetVtbl = ISWbemPropertySetVtbl {
    QueryInterface: Some(propertyset_QueryInterface),
    AddRef: Some(propertyset_AddRef),
    Release: Some(propertyset_Release),
    GetTypeInfoCount: Some(propertyset_GetTypeInfoCount),
    GetTypeInfo: Some(propertyset_GetTypeInfo),
    GetIDsOfNames: Some(propertyset_GetIDsOfNames),
    Invoke: Some(propertyset_Invoke),
    get__NewEnum: Some(propertyset_get__NewEnum),
    Item: Some(propertyset_Item),
    get_Count: Some(propertyset_get_Count),
    Add: Some(propertyset_Add),
    Remove: Some(propertyset_Remove),
};

/// locator.c:1057 `static const ISWbemObjectVtbl object_vtbl`  (slot order: rust:types_amd64.rs)
pub static object_vtbl: ISWbemObjectVtbl = ISWbemObjectVtbl {
    QueryInterface: Some(object_QueryInterface),
    AddRef: Some(object_AddRef),
    Release: Some(object_Release),
    GetTypeInfoCount: Some(object_GetTypeInfoCount),
    GetTypeInfo: Some(object_GetTypeInfo),
    GetIDsOfNames: Some(object_GetIDsOfNames),
    Invoke: Some(object_Invoke),
    Put_: Some(object_Put_),
    PutAsync_: Some(object_PutAsync_),
    Delete_: Some(object_Delete_),
    DeleteAsync_: Some(object_DeleteAsync_),
    Instances_: Some(object_Instances_),
    InstancesAsync_: Some(object_InstancesAsync_),
    Subclasses_: Some(object_Subclasses_),
    SubclassesAsync_: Some(object_SubclassesAsync_),
    Associators_: Some(object_Associators_),
    AssociatorsAsync_: Some(object_AssociatorsAsync_),
    References_: Some(object_References_),
    ReferencesAsync_: Some(object_ReferencesAsync_),
    ExecMethod_: Some(object_ExecMethod_),
    ExecMethodAsync_: Some(object_ExecMethodAsync_),
    Clone_: Some(object_Clone_),
    GetObjectText_: Some(object_GetObjectText_),
    SpawnDerivedClass_: Some(object_SpawnDerivedClass_),
    SpawnInstance_: Some(object_SpawnInstance_),
    CompareTo_: Some(object_CompareTo_),
    get_Qualifiers_: Some(object_get_Qualifiers_),
    get_Properties_: Some(object_get_Properties_),
    get_Methods_: Some(object_get_Methods_),
    get_Derivation_: Some(object_get_Derivation_),
    get_Path_: Some(object_get_Path_),
    get_Security_: Some(object_get_Security_),
};

/// locator.c:1336 `static const ISWbemObjectSetVtbl objectset_vtbl`  (slot order: rust:types_amd64.rs)
pub static objectset_vtbl: ISWbemObjectSetVtbl = ISWbemObjectSetVtbl {
    QueryInterface: Some(objectset_QueryInterface),
    AddRef: Some(objectset_AddRef),
    Release: Some(objectset_Release),
    GetTypeInfoCount: Some(objectset_GetTypeInfoCount),
    GetTypeInfo: Some(objectset_GetTypeInfo),
    GetIDsOfNames: Some(objectset_GetIDsOfNames),
    Invoke: Some(objectset_Invoke),
    get__NewEnum: Some(objectset_get__NewEnum),
    Item: Some(objectset_Item),
    get_Count: Some(objectset_get_Count),
    get_Security_: Some(objectset_get_Security_),
    ItemIndex: Some(objectset_ItemIndex),
};

/// locator.c:1484 `static const IEnumVARIANTVtbl enumvar_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static enumvar_vtbl: IEnumVARIANTVtbl = IEnumVARIANTVtbl {
    QueryInterface: Some(enumvar_QueryInterface),
    AddRef: Some(enumvar_AddRef),
    Release: Some(enumvar_Release),
    Next: Some(enumvar_Next),
    Skip: Some(enumvar_Skip),
    Reset: Some(enumvar_Reset),
    Clone: Some(enumvar_Clone),
};

/// locator.c:1948 `static const ISWbemServicesVtbl services_vtbl`  (slot order: rust:types_amd64.rs)
pub static services_vtbl: ISWbemServicesVtbl = ISWbemServicesVtbl {
    QueryInterface: Some(services_QueryInterface),
    AddRef: Some(services_AddRef),
    Release: Some(services_Release),
    GetTypeInfoCount: Some(services_GetTypeInfoCount),
    GetTypeInfo: Some(services_GetTypeInfo),
    GetIDsOfNames: Some(services_GetIDsOfNames),
    Invoke: Some(services_Invoke),
    Get: Some(services_Get),
    GetAsync: Some(services_GetAsync),
    Delete: Some(services_Delete),
    DeleteAsync: Some(services_DeleteAsync),
    InstancesOf: Some(services_InstancesOf),
    InstancesOfAsync: Some(services_InstancesOfAsync),
    SubclassesOf: Some(services_SubclassesOf),
    SubclassesOfAsync: Some(services_SubclassesOfAsync),
    ExecQuery: Some(services_ExecQuery),
    ExecQueryAsync: Some(services_ExecQueryAsync),
    AssociatorsOf: Some(services_AssociatorsOf),
    AssociatorsOfAsync: Some(services_AssociatorsOfAsync),
    ReferencesTo: Some(services_ReferencesTo),
    ReferencesToAsync: Some(services_ReferencesToAsync),
    ExecNotificationQuery: Some(services_ExecNotificationQuery),
    ExecNotificationQueryAsync: Some(services_ExecNotificationQueryAsync),
    ExecMethod: Some(services_ExecMethod),
    ExecMethodAsync: Some(services_ExecMethodAsync),
    get_Security_: Some(services_get_Security_),
};

/// locator.c:2207 `static const ISWbemLocatorVtbl locator_vtbl`  (slot order: rust:types_amd64.rs)
pub static locator_vtbl: ISWbemLocatorVtbl = ISWbemLocatorVtbl {
    QueryInterface: Some(locator_QueryInterface),
    AddRef: Some(locator_AddRef),
    Release: Some(locator_Release),
    GetTypeInfoCount: Some(locator_GetTypeInfoCount),
    GetTypeInfo: Some(locator_GetTypeInfo),
    GetIDsOfNames: Some(locator_GetIDsOfNames),
    Invoke: Some(locator_Invoke),
    ConnectServer: Some(locator_ConnectServer),
    get_Security_: Some(locator_get_Security_),
};

/// locator.c:2431 `static const ISWbemSecurityVtbl security_vtbl`  (slot order: rust:types_amd64.rs)
pub static security_vtbl: ISWbemSecurityVtbl = ISWbemSecurityVtbl {
    QueryInterface: Some(security_QueryInterface),
    AddRef: Some(security_AddRef),
    Release: Some(security_Release),
    GetTypeInfoCount: Some(security_GetTypeInfoCount),
    GetTypeInfo: Some(security_GetTypeInfo),
    GetIDsOfNames: Some(security_GetIDsOfNames),
    Invoke: Some(security_Invoke),
    get_ImpersonationLevel: Some(security_get_ImpersonationLevel),
    put_ImpersonationLevel: Some(security_put_ImpersonationLevel),
    get_AuthenticationLevel: Some(security_get_AuthenticationLevel),
    put_AuthenticationLevel: Some(security_put_AuthenticationLevel),
    get_Privileges: Some(security_get_Privileges),
};
