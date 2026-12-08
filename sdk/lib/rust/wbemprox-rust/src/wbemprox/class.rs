// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_1FC6FEF6F841: [u16; 4] = [0x003Cu16, 0x003D, 0x0030, 0x0000];
pub static RUSTCONV_WSTR_3B45AD332276: [u16; 4] = [0x004Fu16, 0x0055, 0x0054, 0x0000];
pub static RUSTCONV_WSTR_552CEDEDEFA1: [u16; 13] = [
    0x0044u16, 0x0065, 0x0066, 0x0061, 0x0075, 0x006C, 0x0074, 0x0056, 0x0061, 0x006C,
    0x0075, 0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_853265B7E417: [u16; 23] = [
    0x000Au16, 0x0069, 0x006E, 0x0073, 0x0074, 0x0061, 0x006E, 0x0063, 0x0065, 0x0020,
    0x006F, 0x0066, 0x0020, 0x0025, 0x0073, 0x000A, 0x007B, 0x0025, 0x0073, 0x000A,
    0x007D, 0x003B, 0x0000,
];
pub static RUSTCONV_WSTR_9CF50532822D: [u16; 11] = [
    0x005Fu16, 0x005F, 0x0025, 0x0073, 0x005F, 0x0025, 0x0073, 0x005F, 0x0025, 0x0073,
    0x0000,
];
pub static RUSTCONV_WSTR_B8E17DB9B052: [u16; 11] = [
    0x000Au16, 0x0009, 0x0025, 0x0073, 0x0020, 0x003D, 0x0020, 0x0025, 0x0073, 0x003B,
    0x0000,
];
pub static RUSTCONV_WSTR_CE1577E06A51: [u16; 4] = [0x003Eu16, 0x003D, 0x0030, 0x0000];
pub static RUSTCONV_WSTR_D47D43486FD2: [u16; 5] = [0x0054u16, 0x0079, 0x0070, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_E2CBF74A64E1: [u16; 3] = [0x0049u16, 0x004E, 0x0000];
pub static RUSTCONV_WSTR_FF2590E08838: [u16; 10] = [0x0050u16, 0x0061, 0x0072, 0x0061, 0x006D, 0x0065, 0x0074, 0x0065, 0x0072, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(wbemprox): debug channel declaration, handled by the DPRINT1!/ERR!/WARN!/FIXME! macros.

#[repr(C)]
pub struct enum_class_object {
    pub IEnumWbemClassObject_iface: IEnumWbemClassObject,
    pub refs: LONG,
    pub query: *mut query,
    pub index: UINT,
    pub ns: wbm_namespace,
}
pub type Penum_class_object = *mut enum_class_object;

#[repr(C)]
pub struct class_object {
    pub IWbemClassObject_iface: IWbemClassObject,
    pub refs: LONG,
    pub name: *mut WCHAR,
    pub iter: *mut IEnumWbemClassObject,
    pub flags: LONG,
    pub index: UINT,
    pub index_method: UINT,
    pub index_property: UINT,
    pub ns: wbm_namespace,
    pub record: *mut record, // uncommitted instance
}
pub type Pclass_object = *mut class_object;

unsafe extern "C" fn impl_from_IEnumWbemClassObject(
    mut iface: *mut IEnumWbemClassObject,
) -> *mut enum_class_object {
    return (iface as ULONG_PTR).wrapping_sub(
        core::mem::offset_of!(enum_class_object, IEnumWbemClassObject_iface) as ULONG_PTR,
    ) as *mut enum_class_object;
}

unsafe extern "system" fn enum_class_object_AddRef(iface: *mut IEnumWbemClassObject) -> ULONG {
    let ec: *mut enum_class_object = impl_from_IEnumWbemClassObject(iface);
    return InterlockedIncrement(core::ptr::addr_of_mut!((*ec).refs)) as ULONG;
}
unsafe extern "system" fn enum_class_object_Release(iface: *mut IEnumWbemClassObject) -> ULONG {
    let ec: *mut enum_class_object = impl_from_IEnumWbemClassObject(iface);
    let refs: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*ec).refs));
    if refs == 0 {
        release_query((*ec).query);
        free(ec as *mut core::ffi::c_void);
    }
    return refs as ULONG;
}

unsafe extern "system" fn enum_class_object_QueryInterface(
    iface: *mut IEnumWbemClassObject,
    riid: *const IID,
    ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let ec: *mut enum_class_object = impl_from_IEnumWbemClassObject(iface);

    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IEnumWbemClassObject)) != false
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown)) != false
    {
        *ppvObject = core::ptr::addr_of_mut!((*ec).IEnumWbemClassObject_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IClientSecurity)) != false {
        *ppvObject = core::ptr::addr_of_mut!(client_security) as *mut core::ffi::c_void;
        return S_OK;
    } else {
        return E_NOINTERFACE;
    }
    IEnumWbemClassObject_AddRef(iface);
    return S_OK;
}

unsafe extern "system" fn enum_class_object_Reset(iface: *mut IEnumWbemClassObject) -> HRESULT {
    let ec: *mut enum_class_object = impl_from_IEnumWbemClassObject(iface);

    (*ec).index = 0 as UINT;
    return WBEM_S_NO_ERROR as HRESULT;
}

unsafe extern "system" fn enum_class_object_Next(
    iface: *mut IEnumWbemClassObject,
    lTimeout: LONG,
    uCount: ULONG,
    apObjects: *mut *mut IWbemClassObject,
    puReturned: *mut ULONG,
) -> HRESULT {
    let ec: *mut enum_class_object = impl_from_IEnumWbemClassObject(iface);
    let view: *mut view = (*(*ec).query).view;
    let mut table: *mut table = core::ptr::null_mut();
    static mut once: i32 = 0;
    let mut hr: HRESULT = 0;
    let mut i: ULONG = 0;
    let mut j: ULONG = 0;

    TRACE!(
        "%p, %ld, %lu, %p, %p\n",
        iface,
        lTimeout,
        uCount,
        apObjects,
        puReturned
    );

    if apObjects.is_null() || puReturned.is_null() {
        return WBEM_E_INVALID_PARAMETER as HRESULT;
    }
    if lTimeout as u32 != WBEM_INFINITE as u32 && {
        let fresh = once;
        once = once + 1;
        fresh == 0
    } {
        FIXME!("timeout not supported\n");
    }

    *puReturned = 0 as ULONG;
    if (*view).status != S_OK as HRESULT {
        return (*view).status;
    }

    i = 0 as ULONG;
    while i < uCount {
        if (*ec).index >= (*view).result_count {
            return WBEM_S_FALSE as HRESULT;
        }
        table = get_view_table(view, (*ec).index);
        hr = create_class_object(
            (*ec).ns,
            (*table).name,
            iface,
            (*ec).index,
            core::ptr::null_mut(),
            apObjects.add(i as usize) as *mut *mut IWbemClassObject,
        );
        if hr != S_OK as HRESULT {
            j = 0 as ULONG;
            while j < i {
                IWbemClassObject_Release(*apObjects.add(j as usize));
                j = j.wrapping_add(1);
            }
            return hr;
        }
        (*ec).index = (*ec).index.wrapping_add(1);
        *puReturned = (*puReturned).wrapping_add(1);
        i = i.wrapping_add(1);
    }

    return WBEM_S_NO_ERROR as HRESULT;
}
unsafe extern "system" fn enum_class_object_NextAsync(
    iface: *mut IEnumWbemClassObject,
    uCount: ULONG,
    pSink: *mut IWbemObjectSink,
) -> HRESULT {
    // FIXME( "%p, %lu, %p\n", iface, uCount, pSink );
    E_NOTIMPL
}

unsafe extern "system" fn enum_class_object_Clone(
    iface: *mut IEnumWbemClassObject,
    ppEnum: *mut *mut IEnumWbemClassObject,
) -> HRESULT {
    let mut ec: *mut enum_class_object = impl_from_IEnumWbemClassObject(iface);
    WINE_TRACE!("%p, %p\n", iface, ppEnum);
    return EnumWbemClassObject_create((*ec).query, ppEnum as *mut LPVOID);
}

unsafe extern "system" fn enum_class_object_Skip(
    iface: *mut IEnumWbemClassObject,
    lTimeout: LONG,
    nCount: ULONG,
) -> HRESULT {
    let ec: *mut enum_class_object = impl_from_IEnumWbemClassObject(iface);
    let view: *mut view = (*(*ec).query).view;
    static mut once: i32 = 0;

    if (lTimeout) as u32 != WBEM_INFINITE && {
        let fresh = once;
        once = once + 1;
        fresh == 0
    } {
        FIXME!("timeout not supported\n");
    }

    if (*view).result_count == 0 {
        return (WBEM_S_FALSE) as HRESULT;
    }

    if nCount > (*view).result_count.wrapping_sub((*ec).index) {
        (*ec).index = (*view).result_count;
        return (WBEM_S_FALSE) as HRESULT;
    }
    (*ec).index = (*ec).index.wrapping_add(nCount);
    return (WBEM_S_NO_ERROR) as HRESULT;
}
#[no_mangle]
pub unsafe extern "C" fn EnumWbemClassObject_create(query: *mut query, ppObj: *mut LPVOID) -> HRESULT {
    let mut ec: *mut enum_class_object;

    ec = malloc(core::mem::size_of::<enum_class_object>() as size_t) as *mut enum_class_object;
    if ec.is_null() {
        return E_OUTOFMEMORY;
    }

    (*ec).IEnumWbemClassObject_iface.lpVtbl = core::ptr::addr_of!(enum_class_object_vtbl);
    (*ec).refs = 1;
    (*ec).query = addref_query(query);
    (*ec).index = 0;
    (*ec).ns = (*query).ns;

    *ppObj = core::ptr::addr_of_mut!((*ec).IEnumWbemClassObject_iface) as LPVOID;

    return S_OK;
}

unsafe extern "C" fn create_record(table: *mut table) -> *mut record {
    let mut i: UINT = 0;
    let mut record: *mut record = core::ptr::null_mut::<record>();
    record = malloc(core::mem::size_of::<record>() as size_t) as *mut record;
    if record.is_null() {
        return core::ptr::null_mut::<record>();
    }
    (*record).fields = malloc(
        ((*table).num_cols as size_t).wrapping_mul(core::mem::size_of::<field>() as size_t),
    ) as *mut field;
    if (*record).fields.is_null() {
        free(record as *mut core::ffi::c_void);
        return core::ptr::null_mut::<record>();
    }
    i = 0 as UINT;
    while i < (*table).num_cols {
        (*(*record).fields.offset(i as isize)).type_ =
            (*(*table).columns.offset(i as isize)).type_;
        (*(*record).fields.offset(i as isize)).u.ival = 0 as LONGLONG;
        i = i.wrapping_add(1);
    }
    (*record).count = (*table).num_cols;
    (*record).table = grab_table(table);
    return record;
}
#[no_mangle]
pub unsafe extern "C" fn destroy_array(array: *mut array, type_: CIMTYPE) {
    let mut i: UINT = 0;
    if array.is_null() {
        return;
    }
    if (type_) as u32 == CIM_STRING || (type_) as u32 == CIM_DATETIME || (type_) as u32 == CIM_REFERENCE {
        i = 0 as UINT;
        while i < (*array).count {
            free(
                *(((*array).ptr as *mut u8)
                    .offset(i.wrapping_mul((*array).elem_size) as isize)
                    as *mut *mut WCHAR) as *mut core::ffi::c_void,
            );
            i = i.wrapping_add(1);
        }
    }
    free((*array).ptr);
    free(array as *mut core::ffi::c_void);
}

unsafe extern "C" fn destroy_record(mut record: *mut record) {
    let mut i: UINT = 0;
    if record.is_null() {
        return;
    }
    release_table((*record).table);
    i = (0) as UINT;
    while i < (*record).count {
        if (*(*record).fields.offset(i as isize)).type_ == (CIM_STRING) as UINT
            || (*(*record).fields.offset(i as isize)).type_ == (CIM_DATETIME) as UINT
            || (*(*record).fields.offset(i as isize)).type_ == (CIM_REFERENCE) as UINT
        {
            free((*(*record).fields.offset(i as isize)).u.sval as *mut ::core::ffi::c_void);
        } else if (*(*record).fields.offset(i as isize)).type_ & (CIM_FLAG_ARRAY) as UINT != 0 {
            destroy_array(
                (*(*record).fields.offset(i as isize)).u.aval,
                ((*(*record).fields.offset(i as isize)).type_ & (CIM_TYPE_MASK) as UINT) as CIMTYPE,
            );
        }
        i += 1;
    }
    free((*record).fields as *mut ::core::ffi::c_void);
    free(record as *mut ::core::ffi::c_void);
}

unsafe extern "C" fn impl_from_IWbemClassObject(
    iface: *mut IWbemClassObject,
) -> *mut class_object {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(class_object, IWbemClassObject_iface),
    ) as *mut class_object;
}

unsafe extern "system" fn class_object_AddRef(iface: *mut IWbemClassObject) -> ULONG {
    let co: *mut class_object = impl_from_IWbemClassObject(iface);
    return InterlockedIncrement(core::ptr::addr_of_mut!((*co).refs)) as ULONG;
}

unsafe extern "system" fn class_object_Release(iface: *mut IWbemClassObject) -> ULONG {
    let co: *mut class_object = impl_from_IWbemClassObject(iface);
    let refs: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*co).refs));
    if refs == 0 {
        TRACE!("destroying %p\n", co);
        if !(*co).iter.is_null() {
            IEnumWbemClassObject_Release((*co).iter);
        }
        destroy_record((*co).record);
        free((*co).name as *mut core::ffi::c_void);
        free(co as *mut core::ffi::c_void);
    }
    return refs as ULONG;
}

unsafe extern "system" fn class_object_QueryInterface(
    iface: *mut IWbemClassObject,
    riid: REFIID,
    ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let co: *mut class_object = impl_from_IWbemClassObject(iface);
    TRACE!(
        "%p, %s, %p\n",
        co,
        debugstr_guid(riid),
        ppvObject
    );
    if IsEqualGUID!(riid, &raw const IID_IWbemClassObject) != false
        || IsEqualGUID!(riid, &raw const IID_IUnknown) != false
    {
        *ppvObject = &raw mut (*co).IWbemClassObject_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(riid, &raw const IID_IClientSecurity) != false {
        *ppvObject = &raw mut client_security as *mut core::ffi::c_void;
        return S_OK;
    } else {
        FIXME!(
            "interface %s not implemented\n",
            debugstr_guid(riid)
        );
        return E_NOINTERFACE;
    }
    IWbemClassObject_AddRef(iface);
    return S_OK;
}

unsafe extern "system" fn class_object_GetQualifierSet(
    iface: *mut IWbemClassObject,
    ppQualSet: *mut *mut IWbemQualifierSet,
) -> HRESULT {
    let co: *mut class_object = impl_from_IWbemClassObject(iface);

    return WbemQualifierSet_create(
        (*co).ns,
        (*co).name,
        core::ptr::null_mut(),
        ppQualSet as *mut LPVOID,
    );
}

unsafe extern "C" fn record_get_value(
    record: *const record,
    index: UINT,
    var: *mut VARIANT,
    type_0: *mut CIMTYPE,
) -> HRESULT {
    let vartype: VARTYPE = to_vartype(
        ((*(*record).fields.offset(index as isize)).type_ & CIM_TYPE_MASK as UINT) as CIMTYPE,
    );
    if !type_0.is_null() {
        *type_0 = (*(*record).fields.offset(index as isize)).type_ as CIMTYPE;
    }
    if var.is_null() {
        return S_OK;
    }
    if (*(*record).fields.offset(index as isize)).type_ & CIM_FLAG_ARRAY as UINT != 0 {
        (*var).n1.n2.vt = (vartype as i32 | VT_ARRAY as i32) as VARTYPE;
        (*var).n1.n2.n3.parray = to_safearray(
            (*(*record).fields.offset(index as isize)).u.aval,
            ((*(*record).fields.offset(index as isize)).type_ & CIM_TYPE_MASK as UINT) as CIMTYPE,
        );
        return S_OK;
    }
    match (*(*record).fields.offset(index as isize)).type_ {
        CIM_STRING | CIM_DATETIME | CIM_REFERENCE => {
            (*var).n1.n2.n3.bstrVal =
                SysAllocString((*(*record).fields.offset(index as isize)).u.sval);
        }
        CIM_SINT32 => {
            (*var).n1.n2.n3.lVal = (*(*record).fields.offset(index as isize)).u.ival as LONG;
        }
        CIM_UINT32 => {
            (*var).n1.n2.n3.ulVal = (*(*record).fields.offset(index as isize)).u.ival as ULONG;
        }
        _ => {
            FIXME!(
                "unhandled type %u\n",
                (*(*record).fields.offset(index as isize)).type_
            );
            return (WBEM_E_INVALID_PARAMETER) as HRESULT;
        }
    }
    (*var).n1.n2.vt = vartype;
    return S_OK;
}

unsafe extern "system" fn class_object_Get(
    iface: *mut IWbemClassObject,
    wszName: LPCWSTR,
    lFlags: LONG,
    pVal: *mut VARIANT,
    pType: *mut CIMTYPE,
    plFlavor: *mut LONG,
) -> HRESULT {
    let co: *mut class_object = impl_from_IWbemClassObject(iface);
    let ec: *mut enum_class_object = impl_from_IEnumWbemClassObject((*co).iter);

    if !(*co).record.is_null() {
        let mut index: UINT = 0;
        let mut hr: HRESULT = 0;

        hr = get_column_index(
            (*(*co).record).table,
            wszName,
            core::ptr::addr_of_mut!(index),
        );
        if hr != S_OK {
            return hr;
        }
        return record_get_value((*co).record, index, pVal, pType);
    }
    return get_propval(
        (*(*ec).query).view,
        (*co).index,
        wszName,
        pVal,
        pType,
        plFlavor,
    );
}

unsafe extern "C" fn record_set_value(
    record: *mut record,
    index: UINT,
    var: *mut VARIANT,
) -> HRESULT {
    let mut val: LONGLONG = 0;
    let mut type_: CIMTYPE = 0;
    let mut hr: HRESULT = 0;

    hr = to_longlong(var, core::ptr::addr_of_mut!(val), core::ptr::addr_of_mut!(type_));
    if hr != S_OK {
        return hr;
    }
    if type_ as UINT != (*(*record).fields.offset(index as isize)).type_ {
        return (WBEM_E_TYPE_MISMATCH) as HRESULT;
    }

    if (type_ as UINT & CIM_FLAG_ARRAY) != 0 {
        (*(*record).fields.offset(index as isize)).u.aval = (val as INT_PTR) as *mut array;
        return S_OK;
    }
    match (type_) as u32 {
        CIM_STRING | CIM_DATETIME | CIM_REFERENCE => {
            (*(*record).fields.offset(index as isize)).u.sval = (val as INT_PTR) as *mut WCHAR;
            return S_OK;
        }
        CIM_SINT16 | CIM_UINT16 | CIM_SINT32 | CIM_UINT32 => {
            (*(*record).fields.offset(index as isize)).u.ival = val;
            return S_OK;
        }
        _ => {
            FIXME!("unhandled type %lu\n", type_);
        }
    }
    return (WBEM_E_INVALID_PARAMETER) as HRESULT;
}

unsafe extern "system" fn class_object_Put(
    iface: *mut IWbemClassObject,
    wszName: LPCWSTR,
    lFlags: LONG,
    pVal: *mut VARIANT,
    Type: CIMTYPE,
) -> HRESULT {
    let co: *mut class_object = impl_from_IWbemClassObject(iface);
    let ec: *mut enum_class_object = impl_from_IEnumWbemClassObject((*co).iter);

    WINE_TRACE!("%p, %s, %#lx, %p, %lu\n", iface, debugstr_w(wszName as *const WCHAR), lFlags, pVal, Type);
    if !(*co).record.is_null() {
        let mut index: UINT = 0;
        let mut hr: HRESULT = 0;
        hr = get_column_index(
            (*(*co).record).table,
            wszName as *const WCHAR,
            &raw mut index,
        );
        if hr != S_OK {
            return hr;
        }
        return record_set_value((*co).record, index, pVal);
    }
    if ec.is_null() {
        return S_OK;
    }
    return put_propval(
        (*(*ec).query).view,
        (*co).index,
        wszName as *const WCHAR,
        pVal,
        Type,
    );
}
unsafe extern "system" fn class_object_Delete(
    iface: *mut IWbemClassObject,
    wszName: LPCWSTR,
) -> HRESULT {
    // FIXME("%p, %s\n", iface, debugstr_w(wszName));
    E_NOTIMPL
}

unsafe extern "system" fn class_object_GetNames(
    iface: *mut IWbemClassObject,
    wszQualifierName: LPCWSTR,
    mut lFlags: LONG,
    pQualifierVal: *mut VARIANT,
    pNames: *mut *mut SAFEARRAY,
) -> HRESULT {
    let co: *mut class_object = impl_from_IWbemClassObject(iface);
    let ec: *mut enum_class_object = impl_from_IEnumWbemClassObject((*co).iter);

    TRACE!(
        "%p, %s, %#lx, %s, %p\n",
        iface,
        debugstr_w(wszQualifierName),
        lFlags,
        debugstr_variant(pQualifierVal),
        pNames
    );

    if pNames.is_null() {
        return (WBEM_E_INVALID_PARAMETER) as HRESULT;
    }

    /* Combination used in a handful of broken apps */
    if (lFlags) as u32 == (WBEM_FLAG_ALWAYS | WBEM_MASK_CONDITION_ORIGIN) {
        lFlags = (WBEM_FLAG_ALWAYS) as i32;
    }

    if lFlags != 0
        && ((lFlags) as u32 != WBEM_FLAG_ALWAYS
            && (lFlags) as u32 != WBEM_FLAG_NONSYSTEM_ONLY
            && (lFlags) as u32 != WBEM_FLAG_SYSTEM_ONLY)
    {
        FIXME!("flags %#lx not supported\n", lFlags);
        return E_NOTIMPL;
    }

    if !wszQualifierName.is_null() || !pQualifierVal.is_null() {
        FIXME!("qualifier not supported\n");
    }

    return get_properties((*(*ec).query).view, (*co).index, lFlags, pNames);
}

unsafe extern "system" fn class_object_BeginEnumeration(
    iface: *mut IWbemClassObject,
    lEnumFlags: LONG,
) -> HRESULT {
    let co: *mut class_object = impl_from_IWbemClassObject(iface);

    if lEnumFlags & !(WBEM_FLAG_NONSYSTEM_ONLY as LONG) != 0 {
        FIXME!("flags %#lx not supported\n", lEnumFlags);
    }

    (*co).index_property = 0;
    (*co).flags = lEnumFlags;
    return S_OK;
}

unsafe extern "system" fn class_object_Next(
    iface: *mut IWbemClassObject,
    lFlags: LONG,
    strName: *mut BSTR,
    pVal: *mut VARIANT,
    pType: *mut CIMTYPE,
    plFlavor: *mut LONG,
) -> HRESULT {
    let obj: *mut class_object = impl_from_IWbemClassObject(iface);
    let iter: *mut enum_class_object = impl_from_IEnumWbemClassObject((*obj).iter);
    let view: *mut view = (*(*iter).query).view;
    let table: *mut table = get_view_table(view, (*obj).index);
    let mut prop: BSTR = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    let mut i: UINT = 0;
    let mut view_idx_start: UINT = 0;

    if lFlags != 0 {
        WARN!("lFlags %#lx.\n", lFlags);
        return (WBEM_E_INVALID_PARAMETER) as HRESULT;
    }

    if !(*obj).record.is_null() || ((*obj).flags & (WBEM_FLAG_NONSYSTEM_ONLY as LONG)) != 0 {
        view_idx_start = 0 as UINT;
    } else {
        view_idx_start = system_prop_count as UINT;
    }

    i = (*obj).index_property;
    while i < (*table).num_cols.wrapping_add(view_idx_start) {
        if i < view_idx_start {
            prop = SysAllocString(
                *(&raw const system_props as *const *const WCHAR).offset(i as isize)
                    as *const OLECHAR,
            );
            if prop.is_null() {
                return E_OUTOFMEMORY;
            }
        } else {
            if is_method(table, i.wrapping_sub(view_idx_start)) != 0 {
                i = i.wrapping_add(1);
                continue;
            }
            if is_result_prop(
                view,
                (*(*table).columns.offset(i.wrapping_sub(view_idx_start) as isize)).name,
            ) == 0
            {
                i = i.wrapping_add(1);
                continue;
            }
            prop = SysAllocString(
                (*(*table).columns.offset(i.wrapping_sub(view_idx_start) as isize)).name
                    as *const OLECHAR,
            );
            if prop.is_null() {
                return E_OUTOFMEMORY;
            }
        }
        if !(*obj).record.is_null() {
            let mut index: UINT = 0;
            hr = get_column_index(
                table,
                (*(*table).columns.offset(i as isize)).name,
                &raw mut index,
            );
            if hr == S_OK {
                hr = record_get_value((*obj).record, index, pVal, pType);
            }
        } else {
            hr = get_propval(
                view,
                (*obj).index,
                prop as *const WCHAR,
                pVal,
                pType,
                plFlavor,
            );
        }

        if hr < 0 {
            SysFreeString(prop);
            return hr;
        }

        (*obj).index_property = i.wrapping_add(1 as UINT);
        if !strName.is_null() {
            *strName = prop;
        } else {
            SysFreeString(prop);
        }

        return S_OK;
    }
    return (WBEM_S_NO_MORE_DATA) as HRESULT;
}

unsafe extern "system" fn class_object_EndEnumeration(iface: *mut IWbemClassObject) -> HRESULT {
    let co: *mut class_object = impl_from_IWbemClassObject(iface);

    (*co).index_property = 0;
    return S_OK;
}
unsafe extern "system" fn class_object_GetPropertyQualifierSet(
    iface: *mut IWbemClassObject,
    wszProperty: LPCWSTR,
    ppQualSet: *mut *mut IWbemQualifierSet,
) -> HRESULT {
    let co: *mut class_object = impl_from_IWbemClassObject(iface);

    return WbemQualifierSet_create(
        (*co).ns,
        (*co).name,
        wszProperty,
        ppQualSet as *mut LPVOID,
    );
}
unsafe extern "system" fn class_object_Clone(
    iface: *mut IWbemClassObject,
    ppCopy: *mut *mut IWbemClassObject,
) -> HRESULT {
    // FIXME("%p, %p\n", iface, ppCopy);
    E_NOTIMPL
}

unsafe extern "C" fn get_body_text(
    table: *const table,
    row: UINT,
    len: *mut UINT,
) -> BSTR {
    let mut value: BSTR = core::ptr::null_mut();
    let mut ret: BSTR = core::ptr::null_mut();
    let mut p: *mut WCHAR = core::ptr::null_mut();
    let mut i: UINT = 0;

    *len = 0;
    i = 0;
    while i < (*table).num_cols {
        value = get_value_bstr(table, row, i);
        if !value.is_null() {
            *len = (*len).wrapping_add(ARRAY_SIZE!(RUSTCONV_WSTR_B8E17DB9B052) as UINT);
            *len = (*len).wrapping_add(lstrlenW(
                (*(*table).columns.offset(i as isize)).name as LPCWSTR,
            ) as UINT);
            *len = (*len).wrapping_add(SysStringLen(value) as UINT);
            SysFreeString(value);
        }
        i = i.wrapping_add(1);
    }
    ret = SysAllocStringLen(core::ptr::null::<OLECHAR>(), *len);
    if ret.is_null() {
        return core::ptr::null_mut();
    }
    p = ret as *mut WCHAR;
    i = 0;
    while i < (*table).num_cols {
        value = get_value_bstr(table, row, i);
        if !value.is_null() {
            p = p.offset(swprintf(
                p,
                (*len as isize - p.offset_from(ret)) as size_t,
                RUSTCONV_WSTR_B8E17DB9B052.as_ptr(),
                (*(*table).columns.offset(i as isize)).name,
                value,
            ) as isize);
            SysFreeString(value);
        }
        i = i.wrapping_add(1);
    }
    return ret;
}

unsafe extern "C" fn get_object_text(view: *const view, index: UINT) -> BSTR {
    let mut len: UINT;
    let mut len_body: UINT = 0;
    let row: UINT = *(*view).result.offset(index as isize);
    let table: *mut table = get_view_table(view, index);
    let mut ret: BSTR;
    let mut body: BSTR;

    len = ARRAY_SIZE!(RUSTCONV_WSTR_853265B7E417) as UINT;
    len = len.wrapping_add(lstrlenW((*table).name as LPCWSTR) as UINT);
    body = get_body_text(table, row, core::ptr::addr_of_mut!(len_body));
    if body.is_null() {
        return ::core::ptr::null_mut::<OLECHAR>();
    }
    len = len.wrapping_add(len_body);

    ret = SysAllocStringLen(::core::ptr::null::<OLECHAR>(), len);
    if ret.is_null() {
        return ::core::ptr::null_mut::<OLECHAR>();
    }
    swprintf(
        ret,
        (len) as _,
        RUSTCONV_WSTR_853265B7E417.as_ptr(),
        (*table).name,
        body,
    );
    SysFreeString(body);
    return ret;
}

unsafe extern "system" fn class_object_GetObjectText(
    iface: *mut IWbemClassObject,
    lFlags: LONG,
    pstrObjectText: *mut BSTR,
) -> HRESULT {
    let co: *mut class_object = impl_from_IWbemClassObject(iface);
    let ec: *mut enum_class_object = impl_from_IEnumWbemClassObject((*co).iter);
    let view: *mut view = (*(*ec).query).view;
    let mut text: BSTR = core::ptr::null_mut();

    if lFlags != 0 {
        FIXME!("flags %#lx not implemented\n", lFlags);
    }

    text = get_object_text(view, (*co).index);
    if text.is_null() {
        return E_OUTOFMEMORY;
    }
    *pstrObjectText = text;
    return S_OK;
}
unsafe extern "system" fn class_object_SpawnDerivedClass(
    iface: *mut IWbemClassObject,
    lFlags: LONG,
    ppNewClass: *mut *mut IWbemClassObject,
) -> HRESULT {
    // FIXME( "%p, %#lx, %p\n", iface, lFlags, ppNewClass );
    E_NOTIMPL
}

unsafe extern "system" fn class_object_SpawnInstance(
    iface: *mut IWbemClassObject,
    lFlags: LONG,
    ppNewInstance: *mut *mut IWbemClassObject,
) -> HRESULT {
    let co: *mut class_object = impl_from_IWbemClassObject(iface);
    let ec: *mut enum_class_object = impl_from_IEnumWbemClassObject((*co).iter);
    let table: *mut table = get_view_table((*(*ec).query).view, (*co).index);
    let mut iter: *mut IEnumWbemClassObject = core::ptr::null_mut();
    let mut record: *mut record;
    let mut hr: HRESULT;

    record = create_record(table);
    if record.is_null() {
        return E_OUTOFMEMORY;
    }
    hr = IEnumWbemClassObject_Clone((*co).iter, core::ptr::addr_of_mut!(iter));
    if hr < 0 {
        destroy_record(record);
        return hr;
    }
    hr = create_class_object(
        (*co).ns,
        (*co).name,
        iter,
        0,
        record,
        ppNewInstance,
    );
    if hr < 0 {
        destroy_record(record);
    }
    IEnumWbemClassObject_Release(iter);
    return hr;
}
unsafe extern "system" fn class_object_CompareTo(
    iface: *mut IWbemClassObject,
    lFlags: LONG,
    pCompareTo: *mut IWbemClassObject,
) -> HRESULT {
    // FIXME( "%p, %#lx, %p\n", iface, lFlags, pCompareTo );
    E_NOTIMPL
}
unsafe extern "system" fn class_object_GetPropertyOrigin(
    iface: *mut IWbemClassObject,
    wszName: LPCWSTR,
    pstrClassName: *mut BSTR,
) -> HRESULT {
    // FIXME("%p, %s, %p\n", iface, debugstr_w(wszName), pstrClassName);
    E_NOTIMPL
}
unsafe extern "system" fn class_object_InheritsFrom(
    iface: *mut IWbemClassObject,
    strAncestor: LPCWSTR,
) -> HRESULT {
    // FIXME("%p, %s\n", iface, debugstr_w(strAncestor));
    E_NOTIMPL
}

unsafe extern "C" fn count_instances(iter: *mut IEnumWbemClassObject) -> UINT {
    let mut count: UINT = 0;
    while IEnumWbemClassObject_Skip(iter, (WBEM_INFINITE) as LONG, 1) == 0 {
        count = count.wrapping_add(1);
    }
    IEnumWbemClassObject_Reset(iter);
    return count;
}

unsafe extern "C" fn set_default_value(type_: CIMTYPE, val: UINT, ptr: *mut BYTE) {
    match (type_) as u32 {
        CIM_SINT16 => {
            *(ptr as *mut INT16) = val as INT16;
        }
        CIM_UINT16 => {
            *(ptr as *mut UINT16) = val as UINT16;
        }
        CIM_SINT32 => {
            *(ptr as *mut INT32) = val as INT32;
        }
        CIM_UINT32 => {
            *(ptr as *mut UINT32) = val as UINT32;
        }
        _ => {
            FIXME!("unhandled type %lu\n", type_);
        }
    }
}

unsafe extern "C" fn create_signature_columns_and_data(iter: *mut IEnumWbemClassObject, num_cols: *mut UINT, cols: *mut *mut column, data: *mut *mut BYTE) -> HRESULT {
    let mut columns: *mut column = core::ptr::null_mut();
    let mut row: *mut BYTE = core::ptr::null_mut();
    let mut param: *mut IWbemClassObject = core::ptr::null_mut();
    let mut val: VARIANT = core::mem::zeroed();
    let mut hr: HRESULT = E_OUTOFMEMORY;
    let mut offset: UINT = 0;
    let mut count: ULONG;
    let mut i: ::core::ffi::c_int = 0;

    count = count_instances(iter) as ULONG;
    columns = calloc((count as size_t) as _, (core::mem::size_of::<column>() as size_t) as _) as *mut column;
    if columns.is_null() {
        return E_OUTOFMEMORY;
    }
    row = calloc((count as size_t) as _, (core::mem::size_of::<LONGLONG>() as size_t) as _) as *mut BYTE;

    'error: {
        if row.is_null() {
            break 'error;
        }

        loop {
            IEnumWbemClassObject_Next(iter, (WBEM_INFINITE) as LONG, 1, &raw mut param, &raw mut count);
            if count == 0 {
                break;
            }

            hr = IWbemClassObject_Get(param, RUSTCONV_WSTR_FF2590E08838.as_ptr(), 0, &raw mut val, core::ptr::null_mut(), core::ptr::null_mut());
            if hr != S_OK {
                break 'error;
            }
            (*columns.offset(i as isize)).name = wcsdup(V_BSTR!(&raw mut val));
            VariantClear(&raw mut val);

            hr = IWbemClassObject_Get(param, RUSTCONV_WSTR_D47D43486FD2.as_ptr(), 0, &raw mut val, core::ptr::null_mut(), core::ptr::null_mut());
            if hr != S_OK {
                break 'error;
            }
            (*columns.offset(i as isize)).type_ = V_UI4!(&raw mut val);

            hr = IWbemClassObject_Get(param, RUSTCONV_WSTR_552CEDEDEFA1.as_ptr(), 0, &raw mut val, core::ptr::null_mut(), core::ptr::null_mut());
            if hr != S_OK {
                break 'error;
            }
            if V_UI4!(&raw mut val) != 0 {
                set_default_value((*columns.offset(i as isize)).type_ as CIMTYPE, V_UI4!(&raw mut val) as UINT, row.offset(offset as isize));
            }
            offset = offset.wrapping_add(get_type_size((*columns.offset(i as isize)).type_ as CIMTYPE));

            IWbemClassObject_Release(param);
            i += 1;
        }
        *num_cols = i as UINT;
        *cols = columns;
        *data = row;
        return S_OK;
    }

    // error:
    if !param.is_null() {
        IWbemClassObject_Release(param);
    }
    while i >= 0 {
        free(((*columns.offset(i as isize)).name as *mut WCHAR).cast());
        i -= 1;
    }
    free(columns as *mut ::core::ffi::c_void);
    free(row as *mut ::core::ffi::c_void);
    return hr;
}

unsafe extern "C" fn create_signature_table(
    mut iter: *mut IEnumWbemClassObject,
    mut ns: wbm_namespace,
    mut name: *mut WCHAR,
) -> HRESULT {
    let mut hr: HRESULT = 0;
    let mut table: *mut table = core::ptr::null_mut::<table>();
    let mut columns: *mut column = core::ptr::null_mut::<column>();
    let mut num_cols: UINT = 0;
    let mut row: *mut BYTE = core::ptr::null_mut::<BYTE>();
    hr = create_signature_columns_and_data(iter, core::ptr::addr_of_mut!(num_cols), core::ptr::addr_of_mut!(columns), core::ptr::addr_of_mut!(row));
    if hr != S_OK {
        return hr;
    }
    table = alloc_table();
    if table.is_null() {
        free_columns(columns, num_cols);
        free(row as *mut core::ffi::c_void);
        return E_OUTOFMEMORY;
    }
    (*table).name = wcsdup(name);
    (*table).num_cols = num_cols;
    (*table).columns = columns;
    (*table).num_rows = 1;
    (*table).num_rows_allocated = 1;
    (*table).data = row;
    (*table).flags = TABLE_FLAG_DYNAMIC;
    if add_table(ns, table) == 0 {
        release_table(table);
    }
    return S_OK;
}

unsafe extern "C" fn build_signature_table_name(
    mut class: *const WCHAR,
    mut method: *const WCHAR,
    mut dir: param_direction,
) -> *mut WCHAR {
    let mut len: UINT = (ARRAY_SIZE!(RUSTCONV_WSTR_9CF50532822D) as usize)
        .wrapping_add(ARRAY_SIZE!(RUSTCONV_WSTR_3B45AD332276) as usize)
        .wrapping_add(lstrlenW(class as LPCWSTR) as usize)
        .wrapping_add(lstrlenW(method as LPCWSTR) as usize) as UINT;
    let mut ret: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();

    ret = malloc((len as size_t).wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t))
        as *mut WCHAR;
    if ret.is_null() {
        return ::core::ptr::null_mut::<WCHAR>();
    }

    swprintf(
        ret as *mut wchar_t,
        len as size_t,
        RUSTCONV_WSTR_9CF50532822D.as_ptr(),
        class,
        method,
        if dir as ::core::ffi::c_int == PARAM_IN as ::core::ffi::c_int {
            RUSTCONV_WSTR_E2CBF74A64E1.as_ptr()
        } else {
            RUSTCONV_WSTR_3B45AD332276.as_ptr()
        },
    );

    return wcsupr(ret as *mut wchar_t) as *mut WCHAR;
}
#[no_mangle]
pub unsafe extern "C" fn create_signature(ns: wbm_namespace, class: *const WCHAR, method: *const WCHAR, dir: param_direction, sig: *mut *mut IWbemClassObject) -> HRESULT {
    static selectW: [WCHAR; 76] = [
    0x0053u16, 0x0045, 0x004C, 0x0045, 0x0043, 0x0054, 0x0020, 0x002A, 0x0020, 0x0046,
    0x0052, 0x004F, 0x004D, 0x0020, 0x005F, 0x005F, 0x0050, 0x0041, 0x0052, 0x0041,
    0x004D, 0x0045, 0x0054, 0x0045, 0x0052, 0x0053, 0x0020, 0x0057, 0x0048, 0x0045,
    0x0052, 0x0045, 0x0020, 0x0043, 0x006C, 0x0061, 0x0073, 0x0073, 0x003D, 0x0027,
    0x0025, 0x0073, 0x0027, 0x0020, 0x0041, 0x004E, 0x0044, 0x0020, 0x004D, 0x0065,
    0x0074, 0x0068, 0x006F, 0x0064, 0x003D, 0x0027, 0x0025, 0x0073, 0x0027, 0x0020,
    0x0041, 0x004E, 0x0044, 0x0020, 0x0044, 0x0069, 0x0072, 0x0065, 0x0063, 0x0074,
    0x0069, 0x006F, 0x006E, 0x0025, 0x0073, 0x0000,
];
    let mut len: UINT = ARRAY_SIZE!(selectW) + ARRAY_SIZE!(RUSTCONV_WSTR_CE1577E06A51);
    let mut iter: *mut IEnumWbemClassObject = ::core::ptr::null_mut::<IEnumWbemClassObject>();
    let mut query: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut name: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut hr: HRESULT = 0;

    len = len.wrapping_add(
        (lstrlenW(class as LPCWSTR) + lstrlenW(method as LPCWSTR))
            as UINT,
    );
    query = malloc((len as usize).wrapping_mul(::core::mem::size_of::<WCHAR>()))
        as *mut WCHAR;
    if query.is_null() {
        return E_OUTOFMEMORY;
    }
    swprintf(
        query as *mut wchar_t,
        len as usize,
        &raw const selectW as *const wchar_t,
        class,
        method,
        if dir as ::core::ffi::c_int >= 0 {
            RUSTCONV_WSTR_CE1577E06A51.as_ptr()
        } else {
            RUSTCONV_WSTR_1FC6FEF6F841.as_ptr()
        },
    );

    hr = exec_query(ns, query, &raw mut iter);
    free(query as *mut ::core::ffi::c_void);
    if hr != S_OK {
        return hr;
    }

    if count_instances(iter) == 0 {
        *sig = ::core::ptr::null_mut::<IWbemClassObject>();
        IEnumWbemClassObject_Release(iter);
        return S_OK;
    }

    name = build_signature_table_name(class, method, dir);
    if name.is_null() {
        IEnumWbemClassObject_Release(iter);
        return E_OUTOFMEMORY;
    }
    hr = create_signature_table(iter, ns, name);
    IEnumWbemClassObject_Release(iter);
    if hr == S_OK {
        hr = get_object(ns, name, sig);
    }

    free(name as *mut ::core::ffi::c_void);
    return hr;
}
unsafe extern "system" fn class_object_GetMethod(
    mut iface: *mut IWbemClassObject,
    mut wszName: LPCWSTR,
    mut lFlags: LONG,
    mut ppInSignature: *mut *mut IWbemClassObject,
    mut ppOutSignature: *mut *mut IWbemClassObject,
) -> HRESULT {
    let mut co: *mut class_object = impl_from_IWbemClassObject(iface);
    let mut in_0: *mut IWbemClassObject = ::core::ptr::null_mut::<IWbemClassObject>();
    let mut out: *mut IWbemClassObject = ::core::ptr::null_mut::<IWbemClassObject>();
    let mut table: *mut table = ::core::ptr::null_mut::<table>();
    let mut i: ::core::ffi::c_uint = 0;
    let mut hr: HRESULT = 0;
    WINE_TRACE!("%p, %s, %#lx, %p, %p\n", iface, debugstr_w(wszName as *const WCHAR), lFlags, ppInSignature, ppOutSignature);
    if !ppInSignature.is_null() {
        *ppInSignature = ::core::ptr::null_mut::<IWbemClassObject>();
    }
    if !ppOutSignature.is_null() {
        *ppOutSignature = ::core::ptr::null_mut::<IWbemClassObject>();
    }
    table = get_view_table(
        (*(*impl_from_IEnumWbemClassObject((*co).iter)).query).view,
        (*co).index,
    );
    i = 0 as ::core::ffi::c_uint;
    while i < (*table).num_cols {
        if is_method(table, i as UINT) != 0
            && lstrcmpiW(
                (*(*table).columns.offset(i as isize)).name as LPCWSTR,
                wszName,
            ) == 0
        {
            break;
        }
        i = i.wrapping_add(1);
    }
    if i == (*table).num_cols {
        WINE_FIXME!("Method %s not found in class %s.\n", debugstr_w(wszName as *const WCHAR), debugstr_w((*co).name));
        return WBEM_E_NOT_FOUND as ::core::ffi::c_uint as HRESULT;
    }
    hr = create_signature(
        (*co).ns,
        (*co).name,
        wszName as *const WCHAR,
        PARAM_IN,
        &raw mut in_0,
    );
    if hr != S_OK {
        return hr;
    }
    hr = create_signature(
        (*co).ns,
        (*co).name,
        wszName as *const WCHAR,
        PARAM_OUT,
        &raw mut out,
    );
    if hr == S_OK {
        if !ppInSignature.is_null() {
            *ppInSignature = in_0;
        } else if !in_0.is_null() {
            IWbemClassObject_Release(in_0);
        }
        if !ppOutSignature.is_null() {
            *ppOutSignature = out;
        } else if !out.is_null() {
            IWbemClassObject_Release(out);
        }
    } else if !in_0.is_null() {
        IWbemClassObject_Release(in_0);
    }
    return hr;
}
unsafe extern "system" fn class_object_PutMethod(
    iface: *mut IWbemClassObject,
    wszName: LPCWSTR,
    lFlags: LONG,
    pInSignature: *mut IWbemClassObject,
    pOutSignature: *mut IWbemClassObject,
) -> HRESULT {
    // FIXME( "%p, %s, %#lx, %p, %p\n", iface, debugstr_w(wszName), lFlags, pInSignature, pOutSignature );
    E_NOTIMPL
}
unsafe extern "system" fn class_object_DeleteMethod(
    iface: *mut IWbemClassObject,
    wszName: LPCWSTR,
) -> HRESULT {
    // FIXME("%p, %s\n", iface, debugstr_w(wszName));
    E_NOTIMPL
}
unsafe extern "system" fn class_object_BeginMethodEnumeration(
    iface: *mut IWbemClassObject,
    lEnumFlags: LONG,
) -> HRESULT {
    let co: *mut class_object = impl_from_IWbemClassObject(iface);

    if lEnumFlags != 0 {
        FIXME!("flags %#lx not supported\n", lEnumFlags);
    }

    (*co).index_method = 0 as UINT;
    return S_OK;
}
unsafe extern "system" fn class_object_NextMethod(
    iface: *mut IWbemClassObject,
    lFlags: LONG,
    pstrName: *mut BSTR,
    ppInSignature: *mut *mut IWbemClassObject,
    ppOutSignature: *mut *mut IWbemClassObject,
) -> HRESULT {
    let co: *mut class_object = impl_from_IWbemClassObject(iface);
    let mut method: BSTR = core::ptr::null_mut::<OLECHAR>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("%p, %#lx, %p, %p, %p\n", iface, lFlags, pstrName, ppInSignature, ppOutSignature);
    method = get_method_name((*co).ns, (*co).name, (*co).index_method);
    if method.is_null() {
        return WBEM_S_NO_MORE_DATA as HRESULT;
    }
    hr = create_signature(
        (*co).ns,
        (*co).name,
        method as *const WCHAR,
        PARAM_IN,
        ppInSignature,
    );
    if hr != S_OK {
        SysFreeString(method);
        return hr;
    }
    hr = create_signature(
        (*co).ns,
        (*co).name,
        method as *const WCHAR,
        PARAM_OUT,
        ppOutSignature,
    );
    if hr != S_OK {
        SysFreeString(method);
        if !(*ppInSignature).is_null() {
            IWbemClassObject_Release(*ppInSignature);
        }
    } else {
        *pstrName = method;
        (*co).index_method = (*co).index_method.wrapping_add(1);
    }
    return hr;
}

unsafe extern "system" fn class_object_EndMethodEnumeration(
    iface: *mut IWbemClassObject,
) -> HRESULT {
    let mut co: *mut class_object = impl_from_IWbemClassObject(iface);

    (*co).index_method = 0;
    return S_OK;
}

unsafe extern "system" fn class_object_GetMethodQualifierSet(
    iface: *mut IWbemClassObject,
    wszMethod: LPCWSTR,
    ppQualSet: *mut *mut IWbemQualifierSet,
) -> HRESULT {
    let co: *mut class_object = impl_from_IWbemClassObject(iface);

    return WbemQualifierSet_create(
        (*co).ns,
        (*co).name,
        wszMethod,
        ppQualSet as *mut LPVOID,
    );
}
unsafe extern "system" fn class_object_GetMethodOrigin(
    iface: *mut IWbemClassObject,
    wszMethodName: LPCWSTR,
    pstrClassName: *mut BSTR,
) -> HRESULT {
    // FIXME("%p, %s, %p\n", iface, debugstr_w(wszMethodName), pstrClassName);
    E_NOTIMPL
}
#[no_mangle]
pub unsafe extern "C" fn create_class_object(ns: wbm_namespace, name: *const WCHAR, iter: *mut IEnumWbemClassObject, index: UINT, record: *mut record, obj: *mut *mut IWbemClassObject) -> HRESULT {
    let mut co: *mut class_object = core::ptr::null_mut();

    co = malloc(core::mem::size_of::<class_object>() as usize) as *mut class_object;
    if co.is_null() {
        return E_OUTOFMEMORY;
    }

    (*co).IWbemClassObject_iface.lpVtbl = &raw const class_object_vtbl;
    (*co).refs = 1;
    if name.is_null() {
        (*co).name = core::ptr::null_mut::<WCHAR>();
    } else {
        (*co).name = wcsdup(name as *const wchar_t) as *mut WCHAR;
        if (*co).name.is_null() {
            free(co as *mut core::ffi::c_void);
            return E_OUTOFMEMORY;
        }
    }
    (*co).iter = iter;
    (*co).index = index;
    (*co).index_method = 0;
    (*co).index_property = 0;
    (*co).record = record;
    (*co).ns = ns;
    if !iter.is_null() {
        IEnumWbemClassObject_AddRef(iter);
    }

    *obj = &raw mut (*co).IWbemClassObject_iface;

    return S_OK;
}

// COM vtable tables — generated from class.c by vtbl_gen.py
/// class.c:193 `static const IEnumWbemClassObjectVtbl enum_class_object_vtbl`  (slot order: rust:types_amd64.rs)
pub static enum_class_object_vtbl: IEnumWbemClassObjectVtbl = IEnumWbemClassObjectVtbl {
    QueryInterface: Some(enum_class_object_QueryInterface),
    AddRef: Some(enum_class_object_AddRef),
    Release: Some(enum_class_object_Release),
    Reset: Some(enum_class_object_Reset),
    Next: Some(enum_class_object_Next),
    NextAsync: Some(enum_class_object_NextAsync),
    Clone: Some(enum_class_object_Clone),
    Skip: Some(enum_class_object_Skip),
};

/// class.c:1059 `static const IWbemClassObjectVtbl class_object_vtbl`  (slot order: rust:types_amd64.rs)
pub static class_object_vtbl: IWbemClassObjectVtbl = IWbemClassObjectVtbl {
    QueryInterface: Some(class_object_QueryInterface),
    AddRef: Some(class_object_AddRef),
    Release: Some(class_object_Release),
    GetQualifierSet: Some(class_object_GetQualifierSet),
    Get: Some(class_object_Get),
    Put: Some(class_object_Put),
    Delete: Some(class_object_Delete),
    GetNames: Some(class_object_GetNames),
    BeginEnumeration: Some(class_object_BeginEnumeration),
    Next: Some(class_object_Next),
    EndEnumeration: Some(class_object_EndEnumeration),
    GetPropertyQualifierSet: Some(class_object_GetPropertyQualifierSet),
    Clone: Some(class_object_Clone),
    GetObjectText: Some(class_object_GetObjectText),
    SpawnDerivedClass: Some(class_object_SpawnDerivedClass),
    SpawnInstance: Some(class_object_SpawnInstance),
    CompareTo: Some(class_object_CompareTo),
    GetPropertyOrigin: Some(class_object_GetPropertyOrigin),
    InheritsFrom: Some(class_object_InheritsFrom),
    GetMethod: Some(class_object_GetMethod),
    PutMethod: Some(class_object_PutMethod),
    DeleteMethod: Some(class_object_DeleteMethod),
    BeginMethodEnumeration: Some(class_object_BeginMethodEnumeration),
    NextMethod: Some(class_object_NextMethod),
    EndMethodEnumeration: Some(class_object_EndMethodEnumeration),
    GetMethodQualifierSet: Some(class_object_GetMethodQualifierSet),
    GetMethodOrigin: Some(class_object_GetMethodOrigin),
};
