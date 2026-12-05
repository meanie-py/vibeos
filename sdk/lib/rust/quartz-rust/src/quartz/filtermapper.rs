use crate::quartz::filtergraph::filter;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_42EDED1FBB03: [u16; 7] = [0x005Cu16, 0x0054, 0x0079, 0x0070, 0x0065, 0x0073, 0x0000];
pub static RUSTCONV_WSTR_5967DE2118E9: [u16; 10] = [0x0044u16, 0x0069, 0x0072, 0x0065, 0x0063, 0x0074, 0x0069, 0x006F, 0x006E, 0x0000];
pub static RUSTCONV_WSTR_609DD19583A5: [u16; 11] = [
    0x0046u16, 0x0069, 0x006C, 0x0074, 0x0065, 0x0072, 0x0044, 0x0061, 0x0074, 0x0061,
    0x0000,
];
pub static RUSTCONV_WSTR_6D39E4AD5982: [u16; 12] = [
    0x0041u16, 0x006C, 0x006C, 0x006F, 0x0077, 0x0065, 0x0064, 0x005A, 0x0065, 0x0072,
    0x006F, 0x0000,
];
pub static RUSTCONV_WSTR_6E342AB1A0F1: [u16; 7] = [0x0043u16, 0x004C, 0x0053, 0x0049, 0x0044, 0x005C, 0x0000];
pub static RUSTCONV_WSTR_77D66855A669: [u16; 7] = [0x005Cu16, 0x0050, 0x0069, 0x006E, 0x0073, 0x005C, 0x0000];
pub static RUSTCONV_WSTR_91A09FAFC531: [u16; 12] = [
    0x0040u16, 0x0064, 0x0065, 0x0076, 0x0069, 0x0063, 0x0065, 0x003A, 0x0073, 0x0077,
    0x003A, 0x0000,
];
pub static RUSTCONV_WSTR_9BFFAEDA87B1: [u16; 6] = [0x005Cu16, 0x0050, 0x0069, 0x006E, 0x0073, 0x0000];
pub static RUSTCONV_WSTR_9F87A1EA383E: [u16; 5] = [0x0050u16, 0x0069, 0x006E, 0x0073, 0x0000];
pub static RUSTCONV_WSTR_A04F43DD4A90: [u16; 6] = [0x0050u16, 0x0069, 0x006E, 0x0073, 0x005C, 0x0000];
pub static RUSTCONV_WSTR_AD7235B8BD69: [u16; 12] = [
    0x0041u16, 0x006C, 0x006C, 0x006F, 0x0077, 0x0065, 0x0064, 0x004D, 0x0061, 0x006E,
    0x0079, 0x0000,
];
pub static RUSTCONV_WSTR_AE81CC48CE04: [u16; 8] = [0x0046u16, 0x0069, 0x006C, 0x0074, 0x0065, 0x0072, 0x005C, 0x0000];
pub static RUSTCONV_WSTR_AF01F43401C8: [u16; 11] = [
    0x005Cu16, 0x0049, 0x006E, 0x0073, 0x0074, 0x0061, 0x006E, 0x0063, 0x0065, 0x005C,
    0x0000,
];
pub static RUSTCONV_WSTR_AFF3436D7481: [u16; 6] = [0x0043u16, 0x004C, 0x0053, 0x0049, 0x0044, 0x0000];
pub static RUSTCONV_WSTR_B5B0A80B585D: [u16; 13] = [
    0x0046u16, 0x0072, 0x0069, 0x0065, 0x006E, 0x0064, 0x006C, 0x0079, 0x004E, 0x0061,
    0x006D, 0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_B7FC02907B1F: [u16; 2] = [0x005Cu16, 0x0000];
pub static RUSTCONV_WSTR_CC4E36626293: [u16; 55] = [
    0x0043u16, 0x004C, 0x0053, 0x0049, 0x0044, 0x005C, 0x007B, 0x0064, 0x0061, 0x0034,
    0x0065, 0x0033, 0x0064, 0x0061, 0x0030, 0x002D, 0x0064, 0x0030, 0x0037, 0x0064,
    0x002D, 0x0031, 0x0031, 0x0064, 0x0030, 0x002D, 0x0062, 0x0064, 0x0035, 0x0030,
    0x002D, 0x0030, 0x0030, 0x0061, 0x0030, 0x0063, 0x0039, 0x0031, 0x0031, 0x0063,
    0x0065, 0x0038, 0x0036, 0x007D, 0x005C, 0x0049, 0x006E, 0x0073, 0x0074, 0x0061,
    0x006E, 0x0063, 0x0065, 0x005C, 0x0000,
];
pub static RUSTCONV_WSTR_D0A2462F1131: [u16; 11] = [
    0x0049u16, 0x0073, 0x0052, 0x0065, 0x006E, 0x0064, 0x0065, 0x0072, 0x0065, 0x0064,
    0x0000,
];
pub static RUSTCONV_WSTR_DB4464ADBC5C: [u16; 7] = [0x0046u16, 0x0069, 0x006C, 0x0074, 0x0065, 0x0072, 0x0000];
pub static RUSTCONV_WSTR_EBF9151BE6F2: [u16; 6] = [0x0054u16, 0x0079, 0x0070, 0x0065, 0x0073, 0x0000];
pub static RUSTCONV_WSTR_FE4FDE57B088: [u16; 6] = [0x004Du16, 0x0065, 0x0072, 0x0069, 0x0074, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]
pub static mut IID_IAMFilterData: GUID = _GUID {
    Data1: 0x97f7c4d4 as ::core::ffi::c_uint,
    Data2: 0x547b as ::core::ffi::c_ushort,
    Data3: 0x4a5f as ::core::ffi::c_ushort,
    Data4: [
        0x83 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x32 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x53 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x30 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xad as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x2e as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x4d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

// WINE_DEFAULT_DEBUG_CHANNEL(quartz)
pub const __WINE_DBCH_DEFAULT: &str = "quartz";

#[repr(C)]
pub struct enum_reg_filters {
    pub IEnumRegFilters_iface: IEnumRegFilters,
    pub refcount: LONG,
    pub index: u32,
    pub count: u32,
    pub filters: *mut REGFILTER,
}

#[repr(C)]
pub struct enum_moniker {
    pub IEnumMoniker_iface: IEnumMoniker,
    pub refcount: LONG,
    pub index: u32,
    pub count: u32,
    pub filters: *mut *mut IMoniker,
}

#[repr(C)]
pub struct FilterMapper3Impl {
    pub IUnknown_inner: IUnknown,
    pub IFilterMapper3_iface: IFilterMapper3,
    pub IFilterMapper_iface: IFilterMapper,
    pub IAMFilterData_iface: IAMFilterData,
    pub outer_unk: *mut IUnknown,
    pub ref_: LONG,
}

#[repr(C)]
pub struct REG_RF {
    pub dwVersion: DWORD,
    pub dwMerit: DWORD,
    pub dwPins: DWORD,
    pub dwUnused: DWORD,
}

#[repr(C)]
pub struct REG_RFP {
    pub signature: DWORD, // e.g. '0pi3'
    pub dwFlags: DWORD,
    pub dwInstances: DWORD,
    pub dwMediaTypes: DWORD,
    pub dwMediums: DWORD,
    pub bCategory: DWORD, // is there a category clsid?
    // optional: dwOffsetCategoryClsid
}

#[repr(C)]
pub struct REG_TYPE {
    pub signature: DWORD, // e.g. '0ty3'
    pub dwUnused: DWORD,
    pub dwOffsetMajor: DWORD,
    pub dwOffsetMinor: DWORD,
}

#[repr(C)]
pub struct MONIKER_MERIT {
    pub pMoniker: *mut IMoniker,
    pub dwMerit: DWORD,
}

#[repr(C)]
pub struct Vector {
    pub pData: LPBYTE,
    pub capacity: i32, // in bytes
    pub current: i32,  // pointer to next free byte
}
unsafe extern "C" fn impl_from_IEnumRegFilters(iface: *mut IEnumRegFilters) -> *mut enum_reg_filters {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(enum_reg_filters, IEnumRegFilters_iface)) as *mut enum_reg_filters;
}

unsafe extern "system" fn enum_reg_filters_QueryInterface(iface: *mut IEnumRegFilters, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IUnknown)) != false || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IEnumRegFilters)) != false
    {
        IEnumRegFilters_AddRef(iface);
        *out = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!("%s not implemented, returning E_NOINTERFACE.\n", debugstr_guid(iid));
    *out = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn enum_reg_filters_AddRef(iface: *mut IEnumRegFilters) -> ULONG {
    let enumerator: *mut enum_reg_filters = impl_from_IEnumRegFilters(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*enumerator).refcount)) as ULONG;
    return refcount;
}

unsafe extern "system" fn enum_reg_filters_Release(iface: *mut IEnumRegFilters) -> ULONG {
    let enumerator: *mut enum_reg_filters = impl_from_IEnumRegFilters(iface);
    let refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*enumerator).refcount)) as ULONG;
    let mut i: ::core::ffi::c_uint;
    WINE_TRACE!("%p decreasing refcount to %lu.\n", enumerator, refcount);
    if refcount == 0 {
        i = 0;
        while i < (*enumerator).count {
            free((*(*enumerator).filters.offset(i as isize)).Name as *mut ::core::ffi::c_void);
            i = i.wrapping_add(1);
        }
        free((*enumerator).filters as *mut ::core::ffi::c_void);
        free(enumerator as *mut ::core::ffi::c_void);
    }
    return refcount;
}

unsafe extern "system" fn enum_reg_filters_Next(iface: *mut IEnumRegFilters, count: ULONG, filters: *mut *mut REGFILTER, ret_count: *mut ULONG) -> HRESULT {
    let enumerator: *mut enum_reg_filters = impl_from_IEnumRegFilters(iface);
    let mut i: ULONG = 0;

    while i < count && (*enumerator).index.wrapping_add(i) < (*enumerator).count {
        let filter: *mut REGFILTER = (*enumerator).filters.offset((*enumerator).index.wrapping_add(i) as isize);

        *filters.offset(i as isize) = CoTaskMemAlloc(
            (core::mem::size_of::<REGFILTER>()
                + (wcslen((*filter).Name) + 1) * core::mem::size_of::<WCHAR>()) as SIZE_T
        ) as *mut REGFILTER;
        if (*filters.offset(i as isize)).is_null() {
            loop {
                let fresh30 = i;
                i = i.wrapping_sub(1);
                if !(fresh30 != 0) {
                    break;
                }
                CoTaskMemFree(*filters.offset(i as isize) as LPVOID);
            }
            memset(
                filters as *mut core::ffi::c_void,
                0 as core::ffi::c_int,
                (count as usize) * core::mem::size_of::<*mut REGFILTER>(),
            );
            *ret_count = 0;
            return E_OUTOFMEMORY;
        }

        (*(*filters.offset(i as isize))).Clsid = (*filter).Clsid;
        (*(*filters.offset(i as isize))).Name = (*filters.offset(i as isize)).offset(1 as isize) as *mut WCHAR;
        wcscpy((*(*filters.offset(i as isize))).Name, (*filter).Name);

        i = i.wrapping_add(1);
    }

    (*enumerator).index = (*enumerator).index.wrapping_add(i);
    if !ret_count.is_null() {
        *ret_count = i as ULONG;
    }
    return if i != 0 { S_OK } else { S_FALSE };
}
unsafe extern "system" fn enum_reg_filters_Skip(
    iface: *mut IEnumRegFilters,
    count: ULONG,
) -> HRESULT {
    // TRACE("iface %p, count %lu, unimplemented.\n", iface, count);
    E_NOTIMPL
}

unsafe extern "system" fn enum_reg_filters_Reset(iface: *mut IEnumRegFilters) -> HRESULT {
    let enumerator: *mut enum_reg_filters = impl_from_IEnumRegFilters(iface);

    (*enumerator).index = 0;
    return S_OK;
}
unsafe extern "system" fn enum_reg_filters_Clone(
    iface: *mut IEnumRegFilters,
    out: *mut *mut IEnumRegFilters,
) -> HRESULT {
    // TRACE("iface %p, out %p, unimplemented.\n", iface, out);
    E_NOTIMPL
}

unsafe extern "C" fn enum_reg_filters_create(
    filters: *mut REGFILTER,
    count: ::core::ffi::c_uint,
    out: *mut *mut IEnumRegFilters,
) -> HRESULT {
    let mut object: *mut enum_reg_filters = ::core::ptr::null_mut::<enum_reg_filters>();
    let mut i: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    *out = ::core::ptr::null_mut::<IEnumRegFilters>();
    object = calloc(
        (1 as size_t) as _,
        (::core::mem::size_of::<enum_reg_filters>() as size_t) as _,
    ) as *mut enum_reg_filters;
    if object.is_null() {
        return E_OUTOFMEMORY as HRESULT;
    }
    (*object).filters = malloc(
        (count as size_t).wrapping_mul(::core::mem::size_of::<REGFILTER>() as size_t),
    ) as *mut REGFILTER;
    if (*object).filters.is_null() {
        free(object as *mut ::core::ffi::c_void);
        return E_OUTOFMEMORY as HRESULT;
    }
    while i < count {
        (*(*object).filters.offset(i as isize)).Clsid = (*filters.offset(i as isize)).Clsid;
        let ref mut fresh27 = (*(*object).filters.offset(i as isize)).Name;
        *fresh27 = wcsdup((*filters.offset(i as isize)).Name as *const wchar_t)
            as LPWSTR;
        if (*fresh27).is_null() {
            loop {
                let fresh28 = i;
                i = i.wrapping_sub(1);
                if !(fresh28 != 0) {
                    break;
                }
                free(
                    (*(*object).filters.offset(i as isize)).Name as *mut ::core::ffi::c_void,
                );
            }
            free((*object).filters as *mut ::core::ffi::c_void);
            free(object as *mut ::core::ffi::c_void);
            return E_OUTOFMEMORY as HRESULT;
        }
        i = i.wrapping_add(1);
    }
    (*object).IEnumRegFilters_iface.lpVtbl = &raw const enum_reg_filters_vtbl;
    (*object).refcount = 1 as LONG;
    (*object).count = count;
    WINE_TRACE!("Created enumerator %p.\n", object);
    *out = &raw mut (*object).IEnumRegFilters_iface;
    return S_OK as HRESULT;
}

unsafe extern "C" fn impl_from_IEnumMoniker(iface: *mut IEnumMoniker) -> *mut enum_moniker {
    return CONTAINING_RECORD!(iface, enum_moniker, IEnumMoniker_iface);
}
unsafe extern "system" fn enum_moniker_QueryInterface(iface: *mut IEnumMoniker, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {

    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IUnknown)) || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IEnumMoniker))
    {
        IEnumMoniker_AddRef(iface);
        *out = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!("%s not implemented, returning E_NOINTERFACE.\n", debugstr_guid(iid));
    *out = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn enum_moniker_AddRef(iface: *mut IEnumMoniker) -> ULONG {
    let enumerator: *mut enum_moniker = impl_from_IEnumMoniker(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*enumerator).refcount) as *mut core::ffi::c_long) as ULONG;
    return refcount;
}

unsafe extern "system" fn enum_moniker_Release(iface: *mut IEnumMoniker) -> ULONG {
    let mut enumerator: *mut enum_moniker = impl_from_IEnumMoniker(iface);
    let mut refcount: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*enumerator).refcount) as *mut ::core::ffi::c_long,
    ) as ULONG;
    let mut i: ::core::ffi::c_uint = 0;
    WINE_TRACE!("%p decreasing refcount to %lu.\n", enumerator, refcount);
    if refcount == 0 {
        i = 0 as ::core::ffi::c_uint;
        while i < (*enumerator).count {
            IMoniker_Release(*(*enumerator).filters.offset(i as isize));
            i = i.wrapping_add(1);
        }
        free((*enumerator).filters as *mut ::core::ffi::c_void);
        free(enumerator as *mut ::core::ffi::c_void);
    }
    return refcount;
}

unsafe extern "system" fn enum_moniker_Next(
    iface: *mut IEnumMoniker,
    count: ULONG,
    filters: *mut *mut IMoniker,
    ret_count: *mut ULONG,
) -> HRESULT {
    let enumerator: *mut enum_moniker = impl_from_IEnumMoniker(iface);
    let mut i: ::core::ffi::c_uint = 0;
    WINE_TRACE!("iface %p, count %lu, filters %p, ret_count %p.\n", iface, count, filters, ret_count);
    while i < count && (*enumerator).index.wrapping_add(i) < (*enumerator).count {
        *filters.offset(i as isize) =
            *(*enumerator).filters.offset((*enumerator).index.wrapping_add(i) as isize);
        IMoniker_AddRef(*filters.offset(i as isize));
        i = i.wrapping_add(1);
    }
    (*enumerator).index = (*enumerator).index.wrapping_add(i);
    if !ret_count.is_null() {
        *ret_count = i as ULONG;
    }
    return if i != 0 {
        S_OK
    } else {
        S_FALSE
    };
}

unsafe extern "system" fn enum_moniker_Skip(iface: *mut IEnumMoniker, count: ULONG) -> HRESULT {
    let enumerator: *mut enum_moniker = impl_from_IEnumMoniker(iface);

    (*enumerator).index = (*enumerator).index.wrapping_add(count as u32);
    return S_OK;
}

unsafe extern "system" fn enum_moniker_Reset(iface: *mut IEnumMoniker) -> HRESULT {
    let enumerator: *mut enum_moniker = impl_from_IEnumMoniker(iface);

    (*enumerator).index = 0;
    return S_OK;
}
unsafe extern "system" fn enum_moniker_Clone(
    iface: *mut IEnumMoniker,
    out: *mut *mut IEnumMoniker,
) -> HRESULT {
    // TRACE("iface %p, out %p, unimplemented.\n", iface, out);
    E_NOTIMPL
}

unsafe extern "C" fn enum_moniker_create(
    filters: *mut *mut IMoniker,
    count: ::core::ffi::c_uint,
    out: *mut *mut IEnumMoniker,
) -> HRESULT {
    let mut object: *mut enum_moniker = core::ptr::null_mut::<enum_moniker>();

    *out = core::ptr::null_mut::<IEnumMoniker>();

    object = calloc((1 as size_t) as _, (core::mem::size_of::<enum_moniker>() as size_t) as _) as *mut enum_moniker;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).filters = malloc((count as size_t).wrapping_mul(core::mem::size_of::<*mut IMoniker>() as size_t)) as *mut *mut IMoniker;
    if (*object).filters.is_null() {
        free(object as *mut ::core::ffi::c_void);
        return E_OUTOFMEMORY;
    }
    memcpy(
        (*object).filters as *mut ::core::ffi::c_void,
        filters as *const ::core::ffi::c_void,
        (count as size_t).wrapping_mul(core::mem::size_of::<*mut IMoniker>() as size_t),
    );

    (*object).IEnumMoniker_iface.lpVtbl = core::ptr::addr_of!(enum_moniker_vtbl);
    (*object).refcount = 1 as LONG;
    (*object).count = count;

    WINE_TRACE!("Created enumerator %p.\n", object);

    *out = core::ptr::addr_of_mut!((*object).IEnumMoniker_iface) as *mut IEnumMoniker;
    return S_OK;
}

unsafe extern "C" fn impl_from_IFilterMapper3(iface: *mut IFilterMapper3) -> *mut FilterMapper3Impl {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(FilterMapper3Impl, IFilterMapper3_iface),
    ) as *mut FilterMapper3Impl;
}

unsafe extern "C" fn impl_from_IFilterMapper(iface: *mut IFilterMapper) -> *mut FilterMapper3Impl {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(FilterMapper3Impl, IFilterMapper_iface)) as *mut FilterMapper3Impl;
}

unsafe extern "C" fn impl_from_IAMFilterData(iface: *mut IAMFilterData) -> *mut FilterMapper3Impl {
    return (iface as *mut u8).sub(core::mem::offset_of!(FilterMapper3Impl, IAMFilterData_iface))
        as *mut FilterMapper3Impl;
}

unsafe extern "C" fn impl_from_IUnknown(mut iface: *mut IUnknown) -> *mut FilterMapper3Impl {
    return (iface as *mut u8).sub(core::mem::offset_of!(FilterMapper3Impl, IUnknown_inner))
        as *mut FilterMapper3Impl;
}

unsafe extern "C" fn add_data(v: *mut Vector, pData: *const ::core::ffi::c_void, size: ::core::ffi::c_int) -> ::core::ffi::c_int {
    let mut index: ::core::ffi::c_int = (*v).current;
    if (*v).current + size > (*v).capacity {
        let mut new_capacity: ::core::ffi::c_int = ((*v).capacity + size) * 2;
        let mut new_data: *mut BYTE = CoTaskMemRealloc((*v).pData as LPVOID, new_capacity as SIZE_T) as *mut BYTE;
        if new_data.is_null() {
            return -(1);
        }
        (*v).capacity = new_capacity;
        (*v).pData = new_data as LPBYTE;
    }
    memcpy((*v).pData.offset((*v).current as isize) as *mut ::core::ffi::c_void, pData, size as usize);
    (*v).current += size;
    return index;
}

unsafe extern "C" fn find_data(v: *const Vector, pData: *const core::ffi::c_void, size: core::ffi::c_int) -> core::ffi::c_int {
    let mut index: core::ffi::c_int;
    index = 0 as core::ffi::c_int;
    while index + size <= (*v).current {
        if memcmp((*v).pData.offset(index as isize) as *const core::ffi::c_void, pData, size as usize) == 0 {
            return index;
        }
        index += 1;
    }
    return -(1 as core::ffi::c_int);
}

unsafe extern "C" fn delete_vector(v: *mut Vector) {
    CoTaskMemFree((*v).pData as LPVOID);
    (*v).current = 0;
    (*v).capacity = 0;
}

unsafe extern "system" fn Inner_QueryInterface(iface: *mut IUnknown, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut FilterMapper3Impl = impl_from_IUnknown(iface);

    *ppv = core::ptr::null_mut();
    if IsEqualIID!(riid, core::ptr::addr_of!(IID_IUnknown)) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IUnknown_inner) as *mut core::ffi::c_void;
    } else if IsEqualIID!(riid, core::ptr::addr_of!(IID_IFilterMapper2)) != 0 || IsEqualIID!(riid, core::ptr::addr_of!(IID_IFilterMapper3)) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IFilterMapper3_iface) as *mut core::ffi::c_void;
    } else if IsEqualIID!(riid, core::ptr::addr_of!(IID_IFilterMapper)) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IFilterMapper_iface) as *mut core::ffi::c_void;
    } else if IsEqualIID!(riid, core::ptr::addr_of!(IID_IAMFilterData)) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IAMFilterData_iface) as *mut core::ffi::c_void;
    }

    if !(*ppv).is_null() {
        IUnknown_AddRef(*ppv as *mut IUnknown);
        return S_OK;
    }

    return E_NOINTERFACE;
}
unsafe extern "system" fn Inner_AddRef(iface: *mut IUnknown) -> ULONG {
    let mapper: *mut FilterMapper3Impl = impl_from_IUnknown(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*mapper).ref_) as *mut core::ffi::c_long) as ULONG;

    return refcount;
}

unsafe extern "system" fn Inner_Release(iface: *mut IUnknown) -> ULONG {
    let mapper: *mut FilterMapper3Impl = impl_from_IUnknown(iface);
    let refcount: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*mapper).ref_) as *mut core::ffi::c_long,
    ) as ULONG;

    if refcount == 0 {
        CoTaskMemFree(mapper as LPVOID);
    }

    return refcount;
}

unsafe extern "system" fn FilterMapper3_QueryInterface(iface: *mut IFilterMapper3, riid: *const IID, ppv: *mut LPVOID) -> HRESULT {
    let This: *mut FilterMapper3Impl = impl_from_IFilterMapper3(iface);

    return IUnknown_QueryInterface((*This).outer_unk, riid, ppv);
}

unsafe extern "system" fn FilterMapper3_AddRef(iface: *mut IFilterMapper3) -> ULONG {
    let This: *mut FilterMapper3Impl = impl_from_IFilterMapper3(iface);

    return IUnknown_AddRef((*This).outer_unk);
}

unsafe extern "system" fn FilterMapper3_Release(iface: *mut IFilterMapper3) -> ULONG {
    let mut This: *mut FilterMapper3Impl = impl_from_IFilterMapper3(iface);

    return IUnknown_Release((*This).outer_unk);
}

unsafe extern "system" fn FilterMapper3_CreateCategory(iface: *mut IFilterMapper3, category: *const CLSID, merit: DWORD, description: *const WCHAR) -> HRESULT {
    let mut guidstr: [WCHAR; 39] = [0; 39];
    let mut keypath: [WCHAR; 93] = [0; 93];
    let mut key: HKEY = core::ptr::null_mut();
    let mut ret: LONG;

    StringFromGUID2(category as *const GUID, guidstr.as_mut_ptr(), ARRAY_SIZE!(guidstr) as INT);
    wcscpy(keypath.as_mut_ptr() as *mut wchar_t, RUSTCONV_WSTR_CC4E36626293.as_ptr() as *const wchar_t);
    wcscat(keypath.as_mut_ptr() as *mut wchar_t, guidstr.as_mut_ptr() as *mut wchar_t);

    ret = RegCreateKeyExW(HKEY_CLASSES_ROOT, keypath.as_mut_ptr() as LPCWSTR, 0, core::ptr::null_mut(), 0, KEY_WRITE, core::ptr::null_mut(), core::ptr::addr_of_mut!(key), core::ptr::null_mut()) as LONG;
    if ret != 0 {
        return HRESULT_FROM_WIN32!(ret);
    }

    ret = RegSetValueExW(key, RUSTCONV_WSTR_B5B0A80B585D.as_ptr() as LPCWSTR, 0, REG_SZ,
        description as *const BYTE,
        (((wcslen(description as *const wchar_t) as usize) + (1 as usize)) * core::mem::size_of::<WCHAR>()) as DWORD) as LONG;
    if ret != 0 {
        RegCloseKey(key);
        return HRESULT_FROM_WIN32!(ret);
    }

    ret = RegSetValueExW(key, RUSTCONV_WSTR_AFF3436D7481.as_ptr() as LPCWSTR, 0, REG_SZ, guidstr.as_mut_ptr() as *const BYTE, core::mem::size_of::<[WCHAR; 39]>() as DWORD) as LONG;
    if ret != 0 {
        RegCloseKey(key);
        return HRESULT_FROM_WIN32!(ret);
    }

    ret = RegSetValueExW(key, RUSTCONV_WSTR_FE4FDE57B088.as_ptr() as LPCWSTR, 0, REG_DWORD, core::ptr::addr_of!(merit) as *const BYTE, core::mem::size_of::<DWORD>() as DWORD) as LONG;
    if ret != 0 {
        RegCloseKey(key);
        return HRESULT_FROM_WIN32!(ret);
    }

    RegCloseKey(key);
    return S_OK;
}
unsafe extern "system" fn FilterMapper3_UnregisterFilter(
    iface: *mut IFilterMapper3,
    category: *const CLSID,
    instance: *const WCHAR,
    clsid: REFCLSID,
) -> HRESULT {
    let mut keypath: [WCHAR; 93] = [0; 93];
    let mut category = category;

    if category.is_null() {
        category = core::ptr::addr_of!(CLSID_LegacyAmFilterCategory) as *const CLSID;
    }

    wcscpy(
        core::ptr::addr_of_mut!(keypath) as *mut WCHAR,
        RUSTCONV_WSTR_6E342AB1A0F1.as_ptr(),
    );
    StringFromGUID2(
        category as *const GUID,
        (core::ptr::addr_of_mut!(keypath) as *mut WCHAR)
            .offset(wcslen(core::ptr::addr_of_mut!(keypath) as *mut WCHAR) as isize),
        (ARRAY_SIZE!(keypath) as usize)
            .wrapping_sub(wcslen(core::ptr::addr_of_mut!(keypath) as *mut WCHAR) as usize)
            as INT,
    );
    wcscat(
        core::ptr::addr_of_mut!(keypath) as *mut WCHAR,
        RUSTCONV_WSTR_AF01F43401C8.as_ptr(),
    );
    if !instance.is_null() {
        wcscat(
            core::ptr::addr_of_mut!(keypath) as *mut WCHAR,
            instance,
        );
    } else {
        StringFromGUID2(
            clsid as *const GUID,
            (core::ptr::addr_of_mut!(keypath) as *mut WCHAR)
                .offset(wcslen(core::ptr::addr_of_mut!(keypath) as *mut WCHAR) as isize),
            (ARRAY_SIZE!(keypath) as usize)
                .wrapping_sub(wcslen(core::ptr::addr_of_mut!(keypath) as *mut WCHAR) as usize)
                as INT,
        );
    }

    // Diverges from the C AS BUILT, on purpose. ReactOS's winerror.h makes HRESULT_FROM_WIN32
    // a macro that evaluates its argument up to three times (Wine's is an inline function):
    // the C deletes the key, sees 0, then calls RegDeleteKeyW AGAIN for the `: (HRESULT)(x)`
    // arm and returns the raw ERROR_FILE_NOT_FOUND, 2 -- the winetests' filtermapper.c:424/446
    // `Got hr 0x2`. This macro binds its argument once, so a successful delete is S_OK.
    return HRESULT_FROM_WIN32!(RegDeleteKeyW(
        HKEY_CLASSES_ROOT as HKEY,
        core::ptr::addr_of_mut!(keypath) as *mut WCHAR as LPCWSTR,
    ));
}

unsafe extern "C" fn FM2_WriteFilterData(prf2: *const REGFILTER2, ppData: *mut *mut BYTE, pcbData: *mut ULONG) -> HRESULT {
    let mut size: ::core::ffi::c_int = ::core::mem::size_of::<REG_RF>() as ::core::ffi::c_int;
    let mut i: ::core::ffi::c_uint = 0;
    let mut mainStore: Vector = Vector {
        pData: ::core::ptr::null_mut::<BYTE>(),
        capacity: 0 as ::core::ffi::c_int,
        current: 0 as ::core::ffi::c_int,
    };
    let mut clsidStore: Vector = Vector {
        pData: ::core::ptr::null_mut::<BYTE>(),
        capacity: 0 as ::core::ffi::c_int,
        current: 0 as ::core::ffi::c_int,
    };
    let mut rrf: REG_RF = REG_RF {
        dwVersion: 0,
        dwMerit: 0,
        dwPins: 0,
        dwUnused: 0,
    };
    let mut hr: HRESULT = S_OK;

    rrf.dwVersion = (*prf2).dwVersion;
    rrf.dwMerit = (*prf2).dwMerit;
    rrf.dwPins = (*prf2).__bindgen_anon_1.__bindgen_anon_2.cPins2 as DWORD;
    rrf.dwUnused = 0 as DWORD;

    add_data(
        &raw mut mainStore,
        &raw mut rrf as *const ::core::ffi::c_void,
        ::core::mem::size_of::<REG_RF>() as ::core::ffi::c_int,
    );

    i = 0 as ::core::ffi::c_uint;
    while i < (*prf2).__bindgen_anon_1.__bindgen_anon_2.cPins2 {
        size = size.wrapping_add(
            ::core::mem::size_of::<REG_RFP>() as ::core::ffi::c_int,
        );
        if !(*(*prf2).__bindgen_anon_1.__bindgen_anon_2.rgPins2.offset(i as isize)).clsPinCategory.is_null() {
            size = size.wrapping_add(::core::mem::size_of::<DWORD>() as ::core::ffi::c_int);
        }
        size = size.wrapping_add(
            ((*(*prf2).__bindgen_anon_1.__bindgen_anon_2.rgPins2.offset(i as isize)).nMediaTypes as usize
                * ::core::mem::size_of::<REG_TYPE>())
                as ::core::ffi::c_int,
        );
        size = size.wrapping_add(
            ((*(*prf2).__bindgen_anon_1.__bindgen_anon_2.rgPins2.offset(i as isize)).nMediums as usize
                * ::core::mem::size_of::<DWORD>()) as ::core::ffi::c_int,
        );
        i = i.wrapping_add(1);
    }

    i = 0 as ::core::ffi::c_uint;
    while i < (*prf2).__bindgen_anon_1.__bindgen_anon_2.cPins2 {
        let mut rrfp: REG_RFP = REG_RFP {
            signature: 0,
            dwFlags: 0,
            dwInstances: 0,
            dwMediaTypes: 0,
            dwMediums: 0,
            bCategory: 0,
        };
        let mut rgPin2: REGFILTERPINS2 = *(*prf2).__bindgen_anon_1.__bindgen_anon_2.rgPins2.offset(i as isize);
        let mut j: ::core::ffi::c_uint = 0;

        rrfp.signature = MAKEFOURCC!(
            ('0' as ::core::ffi::c_uint + i) as BYTE,
            'p' as BYTE,
            'i' as BYTE,
            '3' as BYTE,
        );
        rrfp.dwFlags = rgPin2.dwFlags;
        rrfp.dwInstances = rgPin2.cInstances as DWORD;
        rrfp.dwMediaTypes = rgPin2.nMediaTypes as DWORD;
        rrfp.dwMediums = rgPin2.nMediums as DWORD;
        rrfp.bCategory = (if !rgPin2.clsPinCategory.is_null() {
            1
        } else {
            0
        }) as DWORD;

        add_data(
            &raw mut mainStore,
            &raw mut rrfp as *const ::core::ffi::c_void,
            ::core::mem::size_of::<REG_RFP>() as ::core::ffi::c_int,
        );
        if rrfp.bCategory != 0 {
            let mut index: DWORD = find_data(
                &raw mut clsidStore,
                rgPin2.clsPinCategory as *const ::core::ffi::c_void,
                ::core::mem::size_of::<CLSID>() as ::core::ffi::c_int,
            ) as DWORD;
            if index == (-(1 as ::core::ffi::c_int)) as DWORD {
                index = add_data(
                    &raw mut clsidStore,
                    rgPin2.clsPinCategory as *const ::core::ffi::c_void,
                    ::core::mem::size_of::<CLSID>() as ::core::ffi::c_int,
                ) as DWORD;
            }
            index = index.wrapping_add(size as DWORD);

            add_data(
                &raw mut mainStore,
                &raw mut index as *const ::core::ffi::c_void,
                ::core::mem::size_of::<DWORD>() as ::core::ffi::c_int,
            );
        }

        j = 0 as ::core::ffi::c_uint;
        while j < rgPin2.nMediaTypes {
            let mut rt: REG_TYPE = REG_TYPE {
                signature: 0,
                dwUnused: 0,
                dwOffsetMajor: 0,
                dwOffsetMinor: 0,
            };
            let mut clsMinorType: *const CLSID = if !(*rgPin2.lpMediaType.offset(j as isize))
                .clsMinorType
                .is_null()
            {
                (*rgPin2.lpMediaType.offset(j as isize)).clsMinorType
            } else {
                &raw const GUID_NULL
            };
            rt.signature = MAKEFOURCC!(
                ('0' as ::core::ffi::c_uint + j) as BYTE,
                't' as BYTE,
                'y' as BYTE,
                '3' as BYTE,
            );
            rt.dwUnused = 0 as DWORD;
            rt.dwOffsetMajor = find_data(
                &raw mut clsidStore,
                (*rgPin2.lpMediaType.offset(j as isize)).clsMajorType as *const ::core::ffi::c_void,
                ::core::mem::size_of::<CLSID>() as ::core::ffi::c_int,
            ) as DWORD;
            if rt.dwOffsetMajor == (-(1 as ::core::ffi::c_int)) as DWORD {
                rt.dwOffsetMajor = add_data(
                    &raw mut clsidStore,
                    (*rgPin2.lpMediaType.offset(j as isize)).clsMajorType
                        as *const ::core::ffi::c_void,
                    ::core::mem::size_of::<CLSID>() as ::core::ffi::c_int,
                ) as DWORD;
            }
            rt.dwOffsetMajor = rt.dwOffsetMajor.wrapping_add(size as DWORD);
            rt.dwOffsetMinor = find_data(
                &raw mut clsidStore,
                clsMinorType as *const ::core::ffi::c_void,
                ::core::mem::size_of::<CLSID>() as ::core::ffi::c_int,
            ) as DWORD;
            if rt.dwOffsetMinor == (-(1 as ::core::ffi::c_int)) as DWORD {
                rt.dwOffsetMinor = add_data(
                    &raw mut clsidStore,
                    clsMinorType as *const ::core::ffi::c_void,
                    ::core::mem::size_of::<CLSID>() as ::core::ffi::c_int,
                ) as DWORD;
            }
            rt.dwOffsetMinor = rt.dwOffsetMinor.wrapping_add(size as DWORD);

            add_data(
                &raw mut mainStore,
                &raw mut rt as *const ::core::ffi::c_void,
                ::core::mem::size_of::<REG_TYPE>() as ::core::ffi::c_int,
            );
            j = j.wrapping_add(1);
        }

        j = 0 as ::core::ffi::c_uint;
        while j < rgPin2.nMediums {
            let mut index_0: DWORD = find_data(
                &raw mut clsidStore,
                rgPin2.lpMedium.offset(j as isize) as *const ::core::ffi::c_void,
                ::core::mem::size_of::<REGPINMEDIUM>() as ::core::ffi::c_int,
            ) as DWORD;
            if index_0 == (-(1 as ::core::ffi::c_int)) as DWORD {
                index_0 = add_data(
                    &raw mut clsidStore,
                    rgPin2.lpMedium.offset(j as isize) as *const ::core::ffi::c_void,
                    ::core::mem::size_of::<REGPINMEDIUM>() as ::core::ffi::c_int,
                ) as DWORD;
            }
            index_0 = index_0.wrapping_add(size as DWORD);

            add_data(
                &raw mut mainStore,
                &raw mut index_0 as *const ::core::ffi::c_void,
                ::core::mem::size_of::<DWORD>() as ::core::ffi::c_int,
            );
            j = j.wrapping_add(1);
        }

        i = i.wrapping_add(1);
    }

    if hr >= 0 {
        *pcbData = (mainStore.current + clsidStore.current) as ULONG;
        *ppData = CoTaskMemAlloc(*pcbData as SIZE_T) as *mut BYTE;
        if (*ppData).is_null() {
            hr = E_OUTOFMEMORY;
        }
    }

    if hr >= 0 {
        memcpy(
            *ppData as *mut ::core::ffi::c_void,
            mainStore.pData as *const ::core::ffi::c_void,
            mainStore.current as size_t,
        );
        memcpy(
            (*ppData).offset(mainStore.current as isize) as *mut ::core::ffi::c_void,
            clsidStore.pData as *const ::core::ffi::c_void,
            clsidStore.current as size_t,
        );
    }

    delete_vector(&raw mut mainStore);
    delete_vector(&raw mut clsidStore);
    return hr;
}

unsafe extern "C" fn FM2_ReadFilterData(pData: *mut BYTE, prf2: *mut REGFILTER2) -> HRESULT {
    let mut hr: HRESULT = S_OK;
    let mut prrf: *mut REG_RF = core::ptr::null_mut();
    let mut pCurrent: LPBYTE = core::ptr::null_mut();
    let mut i: DWORD;
    let mut rgPins2: *mut REGFILTERPINS2;

    prrf = pData as *mut REG_RF;
    pCurrent = pData;

    if (*prrf).dwVersion != 2 {
        ZeroMemory!(prf2 as *mut core::ffi::c_void, core::mem::size_of::<REGFILTER2>() as SIZE_T);
        hr = E_FAIL;
    }

    if hr >= 0 {
        (*prf2).dwVersion = (*prrf).dwVersion;
        (*prf2).dwMerit = (*prrf).dwMerit;
        (*prf2).__bindgen_anon_1.__bindgen_anon_2.cPins2 = (*prrf).dwPins;
        rgPins2 = CoTaskMemAlloc(
            ((*prrf).dwPins as SIZE_T).wrapping_mul(core::mem::size_of::<REGFILTERPINS2>() as SIZE_T),
        ) as *mut REGFILTERPINS2;
        (*prf2).__bindgen_anon_1.__bindgen_anon_2.rgPins2 = rgPins2;
        pCurrent = pCurrent.offset(core::mem::size_of::<REG_RF>() as isize);

        i = 0;
        while i < (*prrf).dwPins {
            let prrfp: *mut REG_RFP = pCurrent as *mut REG_RFP;
            let mut lpMediaType: *mut REGPINTYPES = core::ptr::null_mut();
            let mut lpMedium: *mut REGPINMEDIUM = core::ptr::null_mut();
            let mut j: UINT;

            (*rgPins2.offset(i as isize)).dwFlags = (*prrfp).dwFlags;
            (*rgPins2.offset(i as isize)).cInstances = (*prrfp).dwInstances;
            (*rgPins2.offset(i as isize)).nMediaTypes = (*prrfp).dwMediaTypes;
            (*rgPins2.offset(i as isize)).nMediums = (*prrfp).dwMediums;
            pCurrent = pCurrent.offset(core::mem::size_of::<REG_RFP>() as isize);
            if (*prrfp).bCategory != 0 {
                let clsCat: *mut CLSID =
                    CoTaskMemAlloc(core::mem::size_of::<CLSID>() as SIZE_T) as *mut CLSID;
                memcpy(
                    clsCat as *mut core::ffi::c_void,
                    pData.offset(*(pCurrent as *mut DWORD) as isize) as *const core::ffi::c_void,
                    (core::mem::size_of::<CLSID>() as SIZE_T) as _,
                );
                pCurrent = pCurrent.offset(core::mem::size_of::<DWORD>() as isize);
                (*rgPins2.offset(i as isize)).clsPinCategory = clsCat;
            } else {
                (*rgPins2.offset(i as isize)).clsPinCategory = core::ptr::null_mut();
            }

            if (*rgPins2.offset(i as isize)).nMediaTypes > 0 {
                lpMediaType = CoTaskMemAlloc(
                    ((*rgPins2.offset(i as isize)).nMediaTypes as SIZE_T)
                        .wrapping_mul(core::mem::size_of::<REGPINTYPES>() as SIZE_T),
                ) as *mut REGPINTYPES;
            } else {
                lpMediaType = core::ptr::null_mut();
            }

            (*rgPins2.offset(i as isize)).lpMediaType = lpMediaType;

            j = 0;
            while j < (*rgPins2.offset(i as isize)).nMediaTypes {
                let prt: *mut REG_TYPE = pCurrent as *mut REG_TYPE;
                let clsMajor: *mut CLSID =
                    CoTaskMemAlloc(core::mem::size_of::<CLSID>() as SIZE_T) as *mut CLSID;
                let clsMinor: *mut CLSID =
                    CoTaskMemAlloc(core::mem::size_of::<CLSID>() as SIZE_T) as *mut CLSID;

                memcpy(
                    clsMajor as *mut core::ffi::c_void,
                    pData.offset((*prt).dwOffsetMajor as isize) as *const core::ffi::c_void,
                    (core::mem::size_of::<CLSID>() as SIZE_T) as _,
                );
                memcpy(
                    clsMinor as *mut core::ffi::c_void,
                    pData.offset((*prt).dwOffsetMinor as isize) as *const core::ffi::c_void,
                    (core::mem::size_of::<CLSID>() as SIZE_T) as _,
                );

                (*lpMediaType.offset(j as isize)).clsMajorType = clsMajor;
                (*lpMediaType.offset(j as isize)).clsMinorType = clsMinor;

                pCurrent = pCurrent.offset(core::mem::size_of::<REG_TYPE>() as isize);
                j = j.wrapping_add(1);
            }

            if (*rgPins2.offset(i as isize)).nMediums > 0 {
                lpMedium = CoTaskMemAlloc(
                    ((*rgPins2.offset(i as isize)).nMediums as SIZE_T)
                        .wrapping_mul(core::mem::size_of::<REGPINMEDIUM>() as SIZE_T),
                ) as *mut REGPINMEDIUM;
            } else {
                lpMedium = core::ptr::null_mut();
            }

            (*rgPins2.offset(i as isize)).lpMedium = lpMedium;

            j = 0;
            while j < (*rgPins2.offset(i as isize)).nMediums {
                let dwOffset: DWORD = *(pCurrent as *mut DWORD);

                memcpy(
                    lpMedium.offset(j as isize) as *mut core::ffi::c_void,
                    pData.offset(dwOffset as isize) as *const core::ffi::c_void,
                    (core::mem::size_of::<REGPINMEDIUM>() as SIZE_T) as _,
                );

                pCurrent = pCurrent.offset(core::mem::size_of::<DWORD>() as isize);
                j = j.wrapping_add(1);
            }

            i = i.wrapping_add(1);
        }
    }

    return hr;
}

unsafe extern "C" fn FM2_DeleteRegFilter(prf2: *mut REGFILTER2) {
    let mut i: UINT = 0;
    while i < (*prf2).__bindgen_anon_1.__bindgen_anon_2.cPins2 {
        let mut j: UINT;
        CoTaskMemFree((*(*prf2).__bindgen_anon_1.__bindgen_anon_2.rgPins2.offset(i as isize)).clsPinCategory as LPVOID);

        j = 0;
        while j < (*(*prf2).__bindgen_anon_1.__bindgen_anon_2.rgPins2.offset(i as isize)).nMediaTypes {
            CoTaskMemFree(
                (*(*(*prf2).__bindgen_anon_1.__bindgen_anon_2.rgPins2.offset(i as isize)).lpMediaType.offset(j as isize)).clsMajorType as LPVOID,
            );
            CoTaskMemFree(
                (*(*(*prf2).__bindgen_anon_1.__bindgen_anon_2.rgPins2.offset(i as isize)).lpMediaType.offset(j as isize)).clsMinorType as LPVOID,
            );
            j = j.wrapping_add(1);
        }
        CoTaskMemFree((*(*prf2).__bindgen_anon_1.__bindgen_anon_2.rgPins2.offset(i as isize)).lpMediaType as LPVOID);
        CoTaskMemFree((*(*prf2).__bindgen_anon_1.__bindgen_anon_2.rgPins2.offset(i as isize)).lpMedium as LPVOID);
        i = i.wrapping_add(1);
    }
    CoTaskMemFree((*prf2).__bindgen_anon_1.__bindgen_anon_2.rgPins2 as LPVOID);
}

unsafe extern "system" fn FilterMapper3_RegisterFilter(
    iface: *mut IFilterMapper3,
    clsid: *const CLSID,
    name: *const WCHAR,
    ret_moniker: *mut *mut IMoniker,
    mut category: *const CLSID,
    instance: *const WCHAR,
    prf2: *const REGFILTER2,
) -> HRESULT {
    let mut display_name: *mut WCHAR = core::ptr::null_mut();
    let mut clsid_string: [WCHAR; 39] = [0; 39];
    let mut parser: *mut IParseDisplayName = core::ptr::null_mut();
    let mut prop_bag: *mut IPropertyBag = core::ptr::null_mut();
    let mut filter_data_len: ULONG = 0;
    let mut moniker: *mut IMoniker = core::ptr::null_mut();
    let mut filter_data: *mut BYTE = core::ptr::null_mut();
    let mut var: VARIANT = core::mem::zeroed();
    let mut eaten: ULONG = 0;
    let mut hr: HRESULT = 0;
    let mut len: size_t = 0;
    let mut regfilter2: REGFILTER2 = core::mem::zeroed();
    let mut pregfp2: *mut REGFILTERPINS2 = core::ptr::null_mut();

    TRACE!(
        "iface %p, clsid %s, name %s, ret_moniker %p, category %s, instance %s, prf2 %p.\n",
        iface,
        debugstr_guid(clsid as *const _GUID),
        debugstr_w(name),
        ret_moniker,
        debugstr_guid(category as *const _GUID),
        debugstr_w(instance),
        prf2
    );

    if (*prf2).dwVersion == 2 {
        regfilter2 = *prf2;
    } else if (*prf2).dwVersion == 1 {
        let mut i: ULONG = 0;
        let mut flags: DWORD = 0;
        regfilter2.dwVersion = 2;
        regfilter2.dwMerit = (*prf2).dwMerit;
        regfilter2.__bindgen_anon_1.__bindgen_anon_2.cPins2 =
            (*prf2).__bindgen_anon_1.__bindgen_anon_1.cPins;
        pregfp2 = CoTaskMemAlloc(
            ((*prf2).__bindgen_anon_1.__bindgen_anon_1.cPins as SIZE_T)
                * (core::mem::size_of::<REGFILTERPINS2>() as SIZE_T),
        ) as *mut REGFILTERPINS2;
        regfilter2.__bindgen_anon_1.__bindgen_anon_2.rgPins2 = pregfp2;
        i = 0;
        while i < (*prf2).__bindgen_anon_1.__bindgen_anon_1.cPins {
            flags = 0;
            if (*(*prf2).__bindgen_anon_1.__bindgen_anon_1.rgPins.offset(i as isize)).bRendered != 0 {
                flags |= REG_PINFLAG_B_RENDERER;
            }
            if (*(*prf2).__bindgen_anon_1.__bindgen_anon_1.rgPins.offset(i as isize)).bOutput != 0 {
                flags |= REG_PINFLAG_B_OUTPUT;
            }
            if (*(*prf2).__bindgen_anon_1.__bindgen_anon_1.rgPins.offset(i as isize)).bZero != 0 {
                flags |= REG_PINFLAG_B_ZERO;
            }
            if (*(*prf2).__bindgen_anon_1.__bindgen_anon_1.rgPins.offset(i as isize)).bMany != 0 {
                flags |= REG_PINFLAG_B_MANY;
            }
            (*pregfp2.offset(i as isize)).dwFlags = flags;
            (*pregfp2.offset(i as isize)).cInstances = 1;
            (*pregfp2.offset(i as isize)).nMediaTypes =
                (*(*prf2).__bindgen_anon_1.__bindgen_anon_1.rgPins.offset(i as isize)).nMediaTypes;
            (*pregfp2.offset(i as isize)).lpMediaType =
                (*(*prf2).__bindgen_anon_1.__bindgen_anon_1.rgPins.offset(i as isize)).lpMediaType;
            (*pregfp2.offset(i as isize)).nMediums = 0;
            (*pregfp2.offset(i as isize)).lpMedium = core::ptr::null();
            (*pregfp2.offset(i as isize)).clsPinCategory = core::ptr::null();
            i += 1;
        }
    } else {
        FIXME!("dwVersion other that 1 or 2 not supported at the moment\n");
        return E_NOTIMPL;
    }

    if !ret_moniker.is_null() {
        *ret_moniker = core::ptr::null_mut();
    }

    if category.is_null() {
        category = core::ptr::addr_of!(CLSID_LegacyAmFilterCategory) as *const CLSID;
    }

    StringFromGUID2(
        clsid as *const GUID,
        core::ptr::addr_of_mut!(clsid_string) as LPOLESTR,
        ARRAY_SIZE!(clsid_string) as INT,
    );

    len = (50
        + (if !instance.is_null() {
            wcslen(instance)
        } else {
            38
        })
        + 1) as size_t;
    display_name = malloc(len * core::mem::size_of::<WCHAR>() as size_t) as *mut WCHAR;
    if display_name.is_null() {
        return E_OUTOFMEMORY;
    }

    wcscpy(display_name, RUSTCONV_WSTR_91A09FAFC531.as_ptr());
    StringFromGUID2(
        category as *const GUID,
        display_name.offset(wcslen(display_name) as isize),
        (len - wcslen(display_name)) as INT,
    );
    wcscat(display_name, RUSTCONV_WSTR_B7FC02907B1F.as_ptr());
    wcscat(
        display_name,
        if !instance.is_null() {
            instance
        } else {
            core::ptr::addr_of!(clsid_string) as *const WCHAR
        },
    );

    hr = CoCreateInstance(
        core::ptr::addr_of!(CLSID_CDeviceMoniker),
        core::ptr::null_mut(),
        (CLSCTX_INPROC as DWORD),
        core::ptr::addr_of!(IID_IParseDisplayName),
        core::ptr::addr_of_mut!(parser) as *mut LPVOID,
    );
    if hr < 0 {
        free(display_name as *mut core::ffi::c_void);
        return hr;
    }

    hr = IParseDisplayName_ParseDisplayName(
        parser,
        core::ptr::null_mut(),
        display_name as LPOLESTR,
        core::ptr::addr_of_mut!(eaten),
        core::ptr::addr_of_mut!(moniker),
    );
    if hr < 0 {
        ERR!("Failed to parse display name, hr %#lx.\n", hr);
        IParseDisplayName_Release(parser);
        free(display_name as *mut core::ffi::c_void);
        return hr;
    }

    IParseDisplayName_Release(parser);

    hr = IMoniker_BindToStorage(
        moniker,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::addr_of!(IID_IPropertyBag),
        core::ptr::addr_of_mut!(prop_bag) as *mut *mut core::ffi::c_void,
    );
    if hr < 0 {
        ERR!("Failed to get property bag, hr %#lx.\n", hr);
        IMoniker_Release(moniker);
        free(display_name as *mut core::ffi::c_void);
        return hr;
    }

    var.n1.n2.vt = VT_BSTR as VARTYPE;
    var.n1.n2.n3.bstrVal = SysAllocString(name as *const OLECHAR);
    hr = IPropertyBag_Write(
        prop_bag,
        RUSTCONV_WSTR_B5B0A80B585D.as_ptr(),
        core::ptr::addr_of_mut!(var),
    );
    if hr < 0 {
        ERR!("Failed to write friendly name, hr %#lx.\n", hr);
    }
    VariantClear(core::ptr::addr_of_mut!(var));

    var.n1.n2.vt = VT_BSTR as VARTYPE;
    var.n1.n2.n3.bstrVal =
        SysAllocString(core::ptr::addr_of_mut!(clsid_string) as *const OLECHAR);
    hr = IPropertyBag_Write(
        prop_bag,
        RUSTCONV_WSTR_AFF3436D7481.as_ptr(),
        core::ptr::addr_of_mut!(var),
    );
    if hr < 0 {
        ERR!("Failed to write class ID, hr %#lx.\n", hr);
    }
    VariantClear(core::ptr::addr_of_mut!(var));

    if FM2_WriteFilterData(
        core::ptr::addr_of_mut!(regfilter2) as *const REGFILTER2,
        core::ptr::addr_of_mut!(filter_data),
        core::ptr::addr_of_mut!(filter_data_len),
    ) >= 0
    {
        var.n1.n2.vt = (VT_ARRAY | VT_UI1) as VARTYPE;
        var.n1.n2.n3.parray = SafeArrayCreateVector(
            VT_UI1 as VARTYPE,
            0 as LONG,
            filter_data_len,
        );
        if !var.n1.n2.n3.parray.is_null() {
            memcpy(
                (*var.n1.n2.n3.parray).pvData as *mut core::ffi::c_void,
                filter_data as *const core::ffi::c_void,
                filter_data_len as size_t,
            );
            hr = IPropertyBag_Write(
                prop_bag,
                RUSTCONV_WSTR_609DD19583A5.as_ptr(),
                core::ptr::addr_of_mut!(var),
            );
            if hr < 0 {
                ERR!("Failed to write filter data, hr %#lx.\n", hr);
            }
            VariantClear(core::ptr::addr_of_mut!(var));
        }

        CoTaskMemFree(filter_data as LPVOID);
    }

    IPropertyBag_Release(prop_bag);
    free(display_name as *mut core::ffi::c_void);

    if !ret_moniker.is_null() {
        *ret_moniker = moniker;
    } else {
        IMoniker_Release(moniker);
    }

    CoTaskMemFree(pregfp2 as LPVOID);

    return S_OK;
}

unsafe extern "C" fn MatchTypes(
    bExactMatch: BOOL,
    nPinTypes: DWORD,
    pPinTypes: *const REGPINTYPES,
    nMatchTypes: DWORD,
    pMatchTypes: *const GUID,
) -> BOOL {
    let mut bMatch: BOOL = (FALSE as i32);
    let mut j: DWORD;

    if (nMatchTypes == 0) && (nPinTypes > 0) {
        bMatch = (TRUE as i32);
    }

    j = 0;
    while j < nPinTypes {
        let mut i: DWORD;
        i = 0;
        while i < nMatchTypes.wrapping_mul(2) {
            if ((bExactMatch == 0
                && IsEqualGUID!(
                    (*pPinTypes.offset(j as isize)).clsMajorType as *const GUID,
                    &raw const GUID_NULL as *const GUID,
                ) != false)
                || IsEqualGUID!(
                    pMatchTypes.offset(i as isize) as *const GUID,
                    &raw const GUID_NULL as *const GUID,
                ) != false
                || IsEqualGUID!(
                    (*pPinTypes.offset(j as isize)).clsMajorType as *const GUID,
                    pMatchTypes.offset(i as isize) as *const GUID,
                ) != false)
                && ((bExactMatch == 0
                    && IsEqualGUID!(
                        (*pPinTypes.offset(j as isize)).clsMinorType as *const GUID,
                        &raw const GUID_NULL as *const GUID,
                    ) != false)
                    || IsEqualGUID!(
                        pMatchTypes.offset(i.wrapping_add(1) as isize) as *const GUID,
                        &raw const GUID_NULL as *const GUID,
                    ) != false
                    || IsEqualGUID!(
                        (*pPinTypes.offset(j as isize)).clsMinorType as *const GUID,
                        pMatchTypes.offset(i.wrapping_add(1) as isize) as *const GUID,
                    ) != false)
            {
                bMatch = (TRUE as i32);
                break;
            }
            i = i.wrapping_add(2);
        }
        j = j.wrapping_add(1);
    }

    return bMatch;
}

unsafe extern "C" fn mm_compare(left: *const core::ffi::c_void, right: *const core::ffi::c_void) -> core::ffi::c_int {
    let mmLeft: *const MONIKER_MERIT = left as *const MONIKER_MERIT;
    let mmRight: *const MONIKER_MERIT = right as *const MONIKER_MERIT;

    if (*mmLeft).dwMerit == (*mmRight).dwMerit {
        return 0;
    }
    if (*mmLeft).dwMerit > (*mmRight).dwMerit {
        return -1;
    }
    return 1;
}

unsafe extern "system" fn FilterMapper3_EnumMatchingFilters(
    iface: *mut IFilterMapper3,
    ppEnum: *mut *mut IEnumMoniker,
    dwFlags: DWORD,
    bExactMatch: BOOL,
    dwMerit: DWORD,
    bInputNeeded: BOOL,
    cInputTypes: DWORD,
    pInputTypes: *const GUID,
    pMedIn: *const REGPINMEDIUM,
    pPinCategoryIn: *const CLSID,
    bRender: BOOL,
    bOutputNeeded: BOOL,
    cOutputTypes: DWORD,
    pOutputTypes: *const GUID,
    pMedOut: *const REGPINMEDIUM,
    pPinCategoryOut: *const CLSID,
) -> HRESULT {
    let mut pCreateDevEnum: *mut ICreateDevEnum = core::ptr::null_mut();
    let mut pMonikerCat: *mut IMoniker = core::ptr::null_mut();
    let mut pEnumCat: *mut IEnumMoniker = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    let mut monikers: Vector = Vector {
        pData: core::ptr::null_mut(),
        capacity: 0,
        current: 0,
    };

    if dwFlags != 0 {
        FIXME!("Ignoring flags %#lx.\n", dwFlags);
    }

    *ppEnum = core::ptr::null_mut();

    hr = CoCreateInstance(
        &raw const CLSID_SystemDeviceEnum,
        core::ptr::null_mut(),
        CLSCTX_INPROC,
        &raw const IID_ICreateDevEnum,
        &raw mut pCreateDevEnum as *mut LPVOID,
    );
    if hr < 0 {
        return hr;
    }

    hr = ICreateDevEnum_CreateClassEnumerator(
        pCreateDevEnum,
        &raw const CLSID_ActiveMovieCategories,
        &raw mut pEnumCat,
        0,
    );
    if hr < 0 {
        ICreateDevEnum_Release(pCreateDevEnum);
        return hr;
    }

    while IEnumMoniker_Next(
        pEnumCat,
        1,
        &raw mut pMonikerCat,
        core::ptr::null_mut(),
    ) == S_OK
    {
        let mut pPropBagCat: *mut IPropertyBag = core::ptr::null_mut();
        let mut var: VARIANT = core::mem::zeroed();
        let mut hrSub: HRESULT;

        VariantInit(&raw mut var);

        hrSub = IMoniker_BindToStorage(
            pMonikerCat,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            &raw const IID_IPropertyBag,
            &raw mut pPropBagCat as *mut LPVOID,
        );

        if hrSub >= 0 {
            hrSub = IPropertyBag_Read(
                pPropBagCat,
                RUSTCONV_WSTR_FE4FDE57B088.as_ptr(),
                &raw mut var,
                core::ptr::null_mut(),
            );
        }

        if hrSub >= 0 && V_UI4!(&raw mut var) >= dwMerit {
            let mut clsidCat: CLSID = core::mem::zeroed();
            let mut pEnum: *mut IEnumMoniker = core::ptr::null_mut();
            let mut pMoniker: *mut IMoniker = core::ptr::null_mut();

            VariantClear(&raw mut var);

            if TRACE_ON!(__wine_dbch_quartz) != 0 {
                let mut temp: VARIANT = core::mem::zeroed();
                temp.n1.n2.vt = VT_EMPTY as VARTYPE;
                IPropertyBag_Read(
                    pPropBagCat,
                    RUSTCONV_WSTR_B5B0A80B585D.as_ptr(),
                    &raw mut temp,
                    core::ptr::null_mut(),
                );
                VariantClear(&raw mut temp);
            }

            hrSub = IPropertyBag_Read(
                pPropBagCat,
                RUSTCONV_WSTR_AFF3436D7481.as_ptr(),
                &raw mut var,
                core::ptr::null_mut(),
            );

            if hrSub >= 0 {
                hrSub = CLSIDFromString(V_BSTR!(&raw mut var), &raw mut clsidCat);
            }

            if hrSub >= 0 {
                hrSub = ICreateDevEnum_CreateClassEnumerator(
                    pCreateDevEnum,
                    &raw mut clsidCat,
                    &raw mut pEnum,
                    0,
                );
            }

            if hrSub == S_OK {
                while IEnumMoniker_Next(
                    pEnum,
                    1,
                    &raw mut pMoniker,
                    core::ptr::null_mut(),
                ) == S_OK
                {
                    let mut pPropBag: *mut IPropertyBag = core::ptr::null_mut();
                    let mut var: VARIANT = core::mem::zeroed();
                    let mut pData: *mut BYTE = core::ptr::null_mut();
                    let mut rf2: REGFILTER2 = core::mem::zeroed();
                    let mut i: DWORD;
                    let mut bInputMatch: BOOL = (bInputNeeded == 0) as BOOL;
                    let mut bOutputMatch: BOOL = (bOutputNeeded == 0) as BOOL;

                    ZeroMemory!(&raw mut rf2 as *mut c_void, core::mem::size_of::<REGFILTER2>());
                    VariantInit(&raw mut var);

                    hrSub = IMoniker_BindToStorage(
                        pMoniker,
                        core::ptr::null_mut(),
                        core::ptr::null_mut(),
                        &raw const IID_IPropertyBag,
                        &raw mut pPropBag as *mut LPVOID,
                    );

                    if TRACE_ON!(__wine_dbch_quartz) != 0 {
                        let mut temp: VARIANT = core::mem::zeroed();
                        temp.n1.n2.vt = VT_EMPTY as VARTYPE;
                        IPropertyBag_Read(
                            pPropBag,
                            RUSTCONV_WSTR_B5B0A80B585D.as_ptr(),
                            &raw mut temp,
                            core::ptr::null_mut(),
                        );
                        VariantClear(&raw mut temp);
                    }

                    if hrSub >= 0 {
                        hrSub = IPropertyBag_Read(
                            pPropBag,
                            RUSTCONV_WSTR_609DD19583A5.as_ptr(),
                            &raw mut var,
                            core::ptr::null_mut(),
                        );
                    }

                    if hrSub >= 0 {
                        hrSub = SafeArrayAccessData(
                            V_ARRAY!(&raw mut var),
                            &raw mut pData as *mut LPVOID,
                        );
                    }

                    if hrSub >= 0 {
                        hrSub = FM2_ReadFilterData(pData, &raw mut rf2);
                    }

                    if !pData.is_null() {
                        SafeArrayUnaccessData(V_ARRAY!(&raw mut var));
                    }

                    VariantClear(&raw mut var);

                    /* Logic used for bInputMatch expression:
                     * There exists some pin such that bInputNeeded implies (pin is an input and
                     * (bRender implies pin has render flag) and major/minor types members of
                     * pInputTypes )
                     * bOutputMatch is similar, but without the "bRender implies ..." part
                     * and substituting variables names containing input for output
                     */

                    /* determine whether filter meets requirements */
                    if hrSub >= 0 && rf2.dwMerit >= dwMerit {
                        i = 0;
                        while i < rf2.__bindgen_anon_1.__bindgen_anon_2.cPins2
                            && (bInputMatch == 0 || bOutputMatch == 0)
                        {
                            let rfp2: *const REGFILTERPINS2 = rf2


                                .__bindgen_anon_1.__bindgen_anon_2.rgPins2
                                .add(i as usize);

                            bInputMatch = (bInputMatch != 0
                                || ((((*rfp2).dwFlags & REG_PINFLAG_B_OUTPUT) == 0)
                                    && (bRender == 0
                                        || ((*rfp2).dwFlags & REG_PINFLAG_B_RENDERER) != 0)
                                    && MatchTypes(
                                        bExactMatch,
                                        (*rfp2).nMediaTypes,
                                        (*rfp2).lpMediaType,
                                        cInputTypes,
                                        pInputTypes,
                                    ) != 0)) as BOOL;

                            bOutputMatch = (bOutputMatch != 0
                                || (((*rfp2).dwFlags & REG_PINFLAG_B_OUTPUT) != 0
                                    && MatchTypes(
                                        bExactMatch,
                                        (*rfp2).nMediaTypes,
                                        (*rfp2).lpMediaType,
                                        cOutputTypes,
                                        pOutputTypes,
                                    ) != 0)) as BOOL;

                            i = i.wrapping_add(1);
                        }

                        if bInputMatch != 0 && bOutputMatch != 0 {
                            let mut mm: MONIKER_MERIT = MONIKER_MERIT {
                                pMoniker: pMoniker,
                                dwMerit: rf2.dwMerit,
                            };
                            IMoniker_AddRef(pMoniker);
                            add_data(
                                &raw mut monikers,
                                &raw mut mm as *const c_void,
                                core::mem::size_of::<MONIKER_MERIT>() as c_int,
                            );
                        }
                    }

                    FM2_DeleteRegFilter(&raw mut rf2);
                    if !pPropBag.is_null() {
                        IPropertyBag_Release(pPropBag);
                    }
                    IMoniker_Release(pMoniker);
                }
                IEnumMoniker_Release(pEnum);
            }
        }

        VariantClear(&raw mut var);
        if !pPropBagCat.is_null() {
            IPropertyBag_Release(pPropBagCat);
        }
        IMoniker_Release(pMonikerCat);
    }

    if hr >= 0 {
        let mut ppMoniker: *mut *mut IMoniker;
        let mut i: u32;
        let mut nMonikerCount: ULONG = (monikers.current as usize
            / core::mem::size_of::<MONIKER_MERIT>()) as ULONG;

        /* sort the monikers in descending merit order */
        qsort(
            monikers.pData as *mut c_void,
            nMonikerCount as usize,
            core::mem::size_of::<MONIKER_MERIT>() as usize,
            Some(mm_compare as unsafe extern "C" fn(*const c_void, *const c_void) -> c_int),
        );

        /* construct an IEnumMoniker interface */
        ppMoniker = CoTaskMemAlloc(
            (nMonikerCount as SIZE_T)
                .wrapping_mul(core::mem::size_of::<*mut IMoniker>() as SIZE_T),
        ) as *mut *mut IMoniker;
        i = 0;
        while i < nMonikerCount {
            /* no need to AddRef here as already AddRef'd above */
            *ppMoniker.add(i as usize) =
                (*(monikers.pData as *mut MONIKER_MERIT).add(i as usize)).pMoniker;
            i = i.wrapping_add(1);
        }
        hr = enum_moniker_create(ppMoniker, nMonikerCount, ppEnum);
        CoTaskMemFree(ppMoniker as LPVOID);
    }

    delete_vector(&raw mut monikers);
    IEnumMoniker_Release(pEnumCat);
    ICreateDevEnum_Release(pCreateDevEnum);

    return hr;
}

unsafe extern "system" fn FilterMapper3_GetICreateDevEnum(iface: *mut IFilterMapper3, ppEnum: *mut *mut ICreateDevEnum) -> HRESULT {
    if ppEnum.is_null() {
        return E_POINTER;
    }
    return CoCreateInstance(core::ptr::addr_of!(CLSID_SystemDeviceEnum), core::ptr::null_mut(), (CLSCTX_INPROC) as DWORD, core::ptr::addr_of!(IID_ICreateDevEnum), ppEnum as *mut LPVOID);
}
unsafe extern "system" fn FilterMapper_QueryInterface(iface: *mut IFilterMapper, riid: REFIID, ppv: *mut LPVOID) -> HRESULT {
    let mut This: *mut FilterMapper3Impl = impl_from_IFilterMapper(iface);

    return FilterMapper3_QueryInterface(core::ptr::addr_of_mut!((*This).IFilterMapper3_iface), riid, ppv);
}

unsafe extern "system" fn FilterMapper_AddRef(iface: *mut IFilterMapper) -> ULONG {
    let mut This: *mut FilterMapper3Impl = impl_from_IFilterMapper(iface);

    return IUnknown_AddRef((*This).outer_unk);
}

unsafe extern "system" fn FilterMapper_Release(iface: *mut IFilterMapper) -> ULONG {
    let mut This: *mut FilterMapper3Impl = impl_from_IFilterMapper(iface);

    return IUnknown_Release((*This).outer_unk);
}

unsafe extern "system" fn FilterMapper_EnumMatchingFilters(
    iface: *mut IFilterMapper,
    ppEnum: *mut *mut IEnumRegFilters,
    dwMerit: DWORD,
    bInputNeeded: BOOL,
    mut clsInMaj: CLSID,
    mut clsInSub: CLSID,
    bRender: BOOL,
    bOutputNeeded: BOOL,
    mut clsOutMaj: CLSID,
    mut clsOutSub: CLSID,
) -> HRESULT {
    let mut This: *mut FilterMapper3Impl = impl_from_IFilterMapper(iface);
    let mut InputType: [GUID; 2] = core::mem::zeroed();
    let mut OutputType: [GUID; 2] = core::mem::zeroed();
    let mut ppEnumMoniker: *mut IEnumMoniker = core::ptr::null_mut();
    let mut IMon: *mut IMoniker = core::ptr::null_mut();
    let mut nb: ULONG = 0;
    let mut idx: ULONG = 0;
    let mut nb_mon: ULONG = 0;
    let mut regfilters: *mut REGFILTER;
    let mut hr: HRESULT;

    WINE_TRACE!("(%p/%p)->(%p, %#lx, %s, %s, %s, %s, %s, %s, %s)\n", This, iface, ppEnum, dwMerit, if bInputNeeded != 0 { b"true\0" as *const u8 as *const ::core::ffi::c_char } else { b"false\0" as *const u8 as *const ::core::ffi::c_char }, debugstr_guid(&raw mut clsInMaj), debugstr_guid(&raw mut clsInSub), if bRender != 0 { b"true\0" as *const u8 as *const ::core::ffi::c_char } else { b"false\0" as *const u8 as *const ::core::ffi::c_char }, if bOutputNeeded != 0 { b"true\0" as *const u8 as *const ::core::ffi::c_char } else { b"false\0" as *const u8 as *const ::core::ffi::c_char }, debugstr_guid(&raw mut clsOutMaj), debugstr_guid(&raw mut clsOutSub));

    InputType[0] = clsInMaj;
    InputType[1] = clsInSub;
    OutputType[0] = clsOutMaj;
    OutputType[1] = clsOutSub;

    *ppEnum = core::ptr::null_mut();

    hr = IFilterMapper3_EnumMatchingFilters(
        &raw mut (*This).IFilterMapper3_iface,
        &raw mut ppEnumMoniker,
        0,
        (TRUE) as BOOL,
        dwMerit,
        bInputNeeded,
        1,
        &raw mut InputType as *mut GUID,
        core::ptr::null::<REGPINMEDIUM>(),
        &raw const GUID_NULL,
        bRender,
        bOutputNeeded,
        1,
        &raw mut OutputType as *mut GUID,
        core::ptr::null::<REGPINMEDIUM>(),
        &raw const GUID_NULL,
    );

    if hr < 0 {
        return hr;
    }

    while IEnumMoniker_Next(
        ppEnumMoniker,
        1,
        &raw mut IMon,
        &raw mut nb,
    ) == S_OK
    {
        IMoniker_Release(IMon);
        nb_mon = nb_mon.wrapping_add(1);
    }

    if nb_mon == 0 {
        IEnumMoniker_Release(ppEnumMoniker);
        return enum_reg_filters_create(
            core::ptr::null_mut::<REGFILTER>(),
            0,
            ppEnum,
        );
    }

    regfilters = CoTaskMemAlloc(
        (nb_mon as SIZE_T).wrapping_mul(core::mem::size_of::<REGFILTER>() as SIZE_T),
    ) as *mut REGFILTER;
    if regfilters.is_null() {
        IEnumMoniker_Release(ppEnumMoniker);
        return E_OUTOFMEMORY;
    }
    ZeroMemory!(
        regfilters as *mut ::core::ffi::c_void,
        (nb_mon as SIZE_T).wrapping_mul(core::mem::size_of::<REGFILTER>() as SIZE_T),
    ); /* will prevent bad free of Name in case of error. */

    IEnumMoniker_Reset(ppEnumMoniker);
    while IEnumMoniker_Next(
        ppEnumMoniker,
        1,
        &raw mut IMon,
        &raw mut nb,
    ) == S_OK
    {
        let mut pPropBagCat: *mut IPropertyBag = core::ptr::null_mut();
        let mut var: VARIANT = core::mem::zeroed();
        let mut hrSub: HRESULT;
        let mut clsid: GUID = core::mem::zeroed();
        let mut len: ::core::ffi::c_int = 0;

        VariantInit(&raw mut var);

        hrSub = IMoniker_BindToStorage(
            IMon,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            &raw const IID_IPropertyBag,
            &raw mut pPropBagCat as *mut *mut ::core::ffi::c_void,
        );

        if hrSub >= 0 {
            hrSub = IPropertyBag_Read(
                pPropBagCat,
                RUSTCONV_WSTR_AFF3436D7481.as_ptr(),
                &raw mut var,
                core::ptr::null_mut(),
            );
        }

        if hrSub >= 0 {
            hrSub = CLSIDFromString(V_BSTR!(&raw mut var) as LPCOLESTR, &raw mut clsid);
        }

        VariantClear(&raw mut var);

        if hrSub >= 0 {
            hrSub = IPropertyBag_Read(
                pPropBagCat,
                RUSTCONV_WSTR_B5B0A80B585D.as_ptr(),
                &raw mut var,
                core::ptr::null_mut(),
            );
        }

        if hrSub >= 0 {
            len = ((wcslen(V_BSTR!(&raw mut var) as *const wchar_t) as usize)
                .wrapping_add(1 as usize))
                .wrapping_mul(core::mem::size_of::<WCHAR>() as usize)
                as ::core::ffi::c_int;
            (*regfilters.offset(idx as isize)).Name =
                CoTaskMemAlloc(len as SIZE_T) as LPWSTR;
            if (*regfilters.offset(idx as isize)).Name.is_null() {
                hr = E_OUTOFMEMORY;
            }
        }

        if hrSub >= 0 && !(*regfilters.offset(idx as isize)).Name.is_null() {
            memcpy(
                (*regfilters.offset(idx as isize)).Name as *mut ::core::ffi::c_void,
                V_BSTR!(&raw mut var) as *const ::core::ffi::c_void,
                len as size_t,
            );
            (*regfilters.offset(idx as isize)).Clsid = clsid;
            idx = idx.wrapping_add(1);
        }

        if !pPropBagCat.is_null() {
            IPropertyBag_Release(pPropBagCat);
        }
        IMoniker_Release(IMon);
        VariantClear(&raw mut var);
    }

    if hr >= 0 {
        hr = enum_reg_filters_create(regfilters, idx as ::core::ffi::c_uint, ppEnum);
    }

    idx = 0;
    while idx < nb_mon {
        CoTaskMemFree((*regfilters.offset(idx as isize)).Name as LPVOID);
        idx = idx.wrapping_add(1);
    }
    CoTaskMemFree(regfilters as LPVOID);
    IEnumMoniker_Release(ppEnumMoniker);

    return hr;
}

unsafe extern "system" fn FilterMapper_RegisterFilter(
    iface: *mut IFilterMapper,
    mut clsid: CLSID,
    name: *const WCHAR,
    mut merit: DWORD,
) -> HRESULT {
    let mut keypath: [WCHAR; 46] = [0; 46];
    let mut guidstr: [WCHAR; 39] = [0; 39];
    let mut key: HKEY = core::ptr::null_mut();
    let mut ret: LONG;

    StringFromGUID2(&raw mut clsid, &raw mut guidstr as *mut WCHAR, ARRAY_SIZE!(guidstr) as INT);

    wcscpy(&raw mut keypath as *mut WCHAR, RUSTCONV_WSTR_AE81CC48CE04.as_ptr());
    wcscat(&raw mut keypath as *mut WCHAR, &raw mut guidstr as *mut WCHAR);
    ret = RegCreateKeyExW(
        HKEY_CLASSES_ROOT,
        &raw mut keypath as *mut WCHAR as LPCWSTR,
        0,
        core::ptr::null_mut(),
        0,
        KEY_WRITE,
        core::ptr::null_mut(),
        &raw mut key,
        core::ptr::null_mut(),
    ) as LONG;
    if ret != 0 {
        return HRESULT_FROM_WIN32!(ret as u32);
    }

    ret = RegSetValueExW(
        key,
        core::ptr::null(),
        0,
        REG_SZ,
        name as *const BYTE,
        ((wcslen(name as *const wchar_t) as usize + 1 as usize)
            * core::mem::size_of::<WCHAR>()) as DWORD,
    ) as LONG;
    if ret != 0 {
        ERR!("Failed to set filter name, error %lu.\n", ret);
    }
    RegCloseKey(key);

    wcscpy(&raw mut keypath as *mut WCHAR, RUSTCONV_WSTR_6E342AB1A0F1.as_ptr());
    wcscat(&raw mut keypath as *mut WCHAR, &raw mut guidstr as *mut WCHAR);
    ret = RegCreateKeyExW(
        HKEY_CLASSES_ROOT,
        &raw mut keypath as *mut WCHAR as LPCWSTR,
        0,
        core::ptr::null_mut(),
        0,
        KEY_WRITE,
        core::ptr::null_mut(),
        &raw mut key,
        core::ptr::null_mut(),
    ) as LONG;
    if ret == 0 {
        ret = RegSetValueExW(
            key,
            RUSTCONV_WSTR_FE4FDE57B088.as_ptr(),
            0,
            REG_DWORD,
            &raw mut merit as *const BYTE,
            core::mem::size_of::<DWORD>() as DWORD,
        ) as LONG;
        if ret != 0 {
            ERR!("Failed to set merit, error %lu.\n", ret);
        }
        RegCloseKey(key);
    } else {
        ERR!("Failed to create CLSID key, error %lu.\n", ret);
    }

    return S_OK;
}
unsafe extern "system" fn FilterMapper_RegisterFilterInstance(
    iface: *mut IFilterMapper,
    clsid: CLSID,
    szName: LPCWSTR,
    MRId: *mut CLSID,
) -> HRESULT {
    // TRACE("(%p)->(%s, %s, %p)\n", iface, debugstr_guid(&clsid), debugstr_w(szName), MRId);
    E_NOTIMPL
}

unsafe extern "system" fn FilterMapper_RegisterPin(iface: *mut IFilterMapper, mut clsid: CLSID, name: *const WCHAR, mut rendered: BOOL, mut output: BOOL, mut zero: BOOL, mut many: BOOL, external_filter: CLSID, external_pin: *const WCHAR) -> HRESULT {
    let mut keypath: [WCHAR; 6 + 38 + 1] = [0; 6 + 38 + 1];
    let mut pin_keypath: *mut WCHAR;
    let mut key: HKEY = core::ptr::null_mut();
    let mut pin_key: HKEY = core::ptr::null_mut();
    let mut type_key: HKEY = core::ptr::null_mut();
    let mut ret: LONG;

    wcscpy(keypath.as_mut_ptr(), RUSTCONV_WSTR_6E342AB1A0F1.as_ptr());
    StringFromGUID2(core::ptr::addr_of_mut!(clsid), keypath.as_mut_ptr().add(wcslen(keypath.as_ptr())), (ARRAY_SIZE!(keypath) - (wcslen(keypath.as_ptr())) as u32) as INT);
    ret = RegOpenKeyExW(HKEY_CLASSES_ROOT, keypath.as_ptr(), 0, KEY_WRITE, core::ptr::addr_of_mut!(key));
    if ret != 0 {
        return HRESULT_FROM_WIN32!(ret);
    }

    pin_keypath = malloc((5 + wcslen(name) + 1) * core::mem::size_of::<WCHAR>()) as *mut WCHAR;
    if pin_keypath.is_null() {
        RegCloseKey(key);
        return E_OUTOFMEMORY;
    }
    wcscpy(pin_keypath, RUSTCONV_WSTR_A04F43DD4A90.as_ptr());
    wcscat(pin_keypath, name);

    ret = RegCreateKeyExW(key, pin_keypath, 0, core::ptr::null_mut(), 0, KEY_WRITE, core::ptr::null_mut(), core::ptr::addr_of_mut!(pin_key), core::ptr::null_mut());
    if ret != 0 {
        ERR!("Failed to open pin key, error %lu.\n", ret);
        free((pin_keypath).cast());
        RegCloseKey(key);
        return HRESULT_FROM_WIN32!(ret);
    }
    free((pin_keypath).cast());

    ret = RegSetValueExW(pin_key, RUSTCONV_WSTR_AD7235B8BD69.as_ptr(), 0, REG_DWORD, core::ptr::addr_of_mut!(many) as *const BYTE, core::mem::size_of::<DWORD>() as DWORD);
    if ret != 0 {
        ERR!("Failed to set AllowedMany value, error %lu.\n", ret);
    }
    ret = RegSetValueExW(pin_key, RUSTCONV_WSTR_6D39E4AD5982.as_ptr(), 0, REG_DWORD, core::ptr::addr_of_mut!(zero) as *const BYTE, core::mem::size_of::<DWORD>() as DWORD);
    if ret != 0 {
        ERR!("Failed to set AllowedZero value, error %lu.\n", ret);
    }
    ret = RegSetValueExW(pin_key, RUSTCONV_WSTR_5967DE2118E9.as_ptr(), 0, REG_DWORD, core::ptr::addr_of_mut!(output) as *const BYTE, core::mem::size_of::<DWORD>() as DWORD);
    if ret != 0 {
        ERR!("Failed to set Direction value, error %lu.\n", ret);
    }
    ret = RegSetValueExW(pin_key, RUSTCONV_WSTR_D0A2462F1131.as_ptr(), 0, REG_DWORD, core::ptr::addr_of_mut!(rendered) as *const BYTE, core::mem::size_of::<DWORD>() as DWORD);
    if ret != 0 {
        ERR!("Failed to set IsRendered value, error %lu.\n", ret);
    }

    ret = RegCreateKeyExW(pin_key, RUSTCONV_WSTR_EBF9151BE6F2.as_ptr(), 0, core::ptr::null_mut(), 0, KEY_ENUMERATE_SUB_KEYS, core::ptr::null_mut(), core::ptr::addr_of_mut!(type_key), core::ptr::null_mut());
    if ret == 0 {
        RegCloseKey(type_key);
    } else {
        ERR!("Failed to create Types subkey, error %lu.\n", ret);
    }

    RegCloseKey(pin_key);
    RegCloseKey(key);

    return S_OK;
}

unsafe extern "system" fn FilterMapper_RegisterPinType(
    iface: *mut IFilterMapper,
    mut clsid: CLSID,
    pin: *const WCHAR,
    mut majortype: CLSID,
    mut subtype: CLSID,
) -> HRESULT {
    let mut keypath: *mut WCHAR;
    let mut type_keypath: [WCHAR; 38 + 1 + 38 + 1] =
        [0; 38 + 1 + 38 + 1];
    let mut key: HKEY = core::ptr::null_mut();
    let mut type_key: HKEY = core::ptr::null_mut();
    let mut len: size_t = 0;
    let mut ret: LONG = 0;

    len = 6 + 38 + 6 + wcslen(pin) + 6 + 1;
    keypath = malloc(len * core::mem::size_of::<WCHAR>()) as *mut WCHAR;
    if keypath.is_null() {
        return E_OUTOFMEMORY;
    }

    wcscpy(keypath, RUSTCONV_WSTR_6E342AB1A0F1.as_ptr());
    StringFromGUID2(
        core::ptr::addr_of_mut!(clsid),
        keypath.offset(wcslen(keypath) as isize),
        (len - wcslen(keypath)) as INT,
    );
    wcscat(keypath, RUSTCONV_WSTR_77D66855A669.as_ptr());
    wcscat(keypath, pin);
    wcscat(keypath, RUSTCONV_WSTR_42EDED1FBB03.as_ptr());
    ret = RegOpenKeyExW(
        HKEY_CLASSES_ROOT,
        keypath,
        0,
        KEY_CREATE_SUB_KEY,
        core::ptr::addr_of_mut!(key),
    ) as LONG;
    if ret != 0 {
        free(keypath as *mut core::ffi::c_void);
        return HRESULT_FROM_WIN32!(ret);
    }
    free(keypath as *mut core::ffi::c_void);

    StringFromGUID2(
        core::ptr::addr_of_mut!(majortype),
        core::ptr::addr_of_mut!(type_keypath) as *mut WCHAR,
        ARRAY_SIZE!(type_keypath) as INT,
    );
    wcscat(core::ptr::addr_of_mut!(type_keypath) as *mut WCHAR, RUSTCONV_WSTR_B7FC02907B1F.as_ptr());
    StringFromGUID2(
        core::ptr::addr_of_mut!(subtype),
        (core::ptr::addr_of_mut!(type_keypath) as *mut WCHAR)
            .offset(wcslen(core::ptr::addr_of_mut!(type_keypath) as *mut WCHAR) as isize),
        (ARRAY_SIZE!(type_keypath) - (wcslen(core::ptr::addr_of_mut!(type_keypath) as *mut WCHAR)) as u32) as INT,
    );
    ret = RegCreateKeyExW(
        key,
        core::ptr::addr_of_mut!(type_keypath) as *mut WCHAR,
        0,
        core::ptr::null_mut(),
        0,
        KEY_ENUMERATE_SUB_KEYS,
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(type_key),
        core::ptr::null_mut(),
    ) as LONG;
    if ret == 0 {
        RegCloseKey(type_key);
    } else {
        ERR!("Failed to create type key, error %lu.\n", ret);
    }

    RegCloseKey(key);
    return HRESULT_FROM_WIN32!(ret);
}

unsafe extern "system" fn FilterMapper_UnregisterFilter(iface: *mut IFilterMapper, mut clsid: CLSID) -> HRESULT {
    let mut guidstr: [WCHAR; 39] = [0; 39];
    let mut keypath: [WCHAR; 6 + 38 + 1] =
        [0; 6 + 38 + 1];
    let mut ret: LONG;
    let mut key: HKEY = core::ptr::null_mut();

    StringFromGUID2(core::ptr::addr_of_mut!(clsid), guidstr.as_mut_ptr(), ARRAY_SIZE!(guidstr) as INT);

    ret = RegOpenKeyExW(
        HKEY_CLASSES_ROOT,
        RUSTCONV_WSTR_DB4464ADBC5C.as_ptr(),
        0,
        KEY_ENUMERATE_SUB_KEYS,
        core::ptr::addr_of_mut!(key),
    ) as LONG;
    if ret != 0 {
        return HRESULT_FROM_WIN32!(ret);
    }
    ret = RegDeleteKeyW(key, guidstr.as_mut_ptr()) as LONG;
    if ret != 0 {
        ERR!("Failed to delete filter key, error %lu.\n", ret);
    }
    RegCloseKey(key);

    wcscpy(keypath.as_mut_ptr(), RUSTCONV_WSTR_6E342AB1A0F1.as_ptr());
    wcscat(keypath.as_mut_ptr(), guidstr.as_mut_ptr());
    ret = RegOpenKeyExW(
        HKEY_CLASSES_ROOT,
        keypath.as_mut_ptr(),
        0,
        KEY_WRITE,
        core::ptr::addr_of_mut!(key),
    ) as LONG;
    if ret == 0 {
        ret = RegDeleteValueW(key, RUSTCONV_WSTR_FE4FDE57B088.as_ptr()) as LONG;
        if ret != 0 {
            ERR!("Failed to delete Merit value, error %lu.\n", ret);
        }
        ret = RegDeleteTreeW(key, RUSTCONV_WSTR_9F87A1EA383E.as_ptr()) as LONG;
        if ret != 0 {
            ERR!("Failed to delete Pins key, error %lu.\n", ret);
        }
        RegCloseKey(key);
    } else {
        ERR!("Failed to open CLSID key, error %lu.\n", ret);
    }

    return S_OK;
}
unsafe extern "system" fn FilterMapper_UnregisterFilterInstance(
    iface: *mut IFilterMapper,
    MRId: CLSID,
) -> HRESULT {
    // TRACE("(%p)->(%s)\n", iface, debugstr_guid(&MRId));
    E_NOTIMPL
}

unsafe extern "system" fn FilterMapper_UnregisterPin(mut iface: *mut IFilterMapper, mut clsid: CLSID, name: *const WCHAR) -> HRESULT {
    let mut keypath: [WCHAR; 6 + 38 + 5 + 1] = [0; 6 + 38 + 5 + 1];
    let mut ret: LONG = 0;
    let mut key: HKEY = core::ptr::null_mut();

    if name.is_null() {
        return E_INVALIDARG;
    }

    wcscpy(&raw mut keypath as *mut WCHAR, RUSTCONV_WSTR_6E342AB1A0F1.as_ptr());
    StringFromGUID2(
        &raw mut clsid,
        (&raw mut keypath as *mut WCHAR).offset(wcslen(&raw mut keypath as *mut WCHAR) as isize),
        (ARRAY_SIZE!(keypath) - (wcslen(&raw mut keypath as *mut WCHAR) as usize) as u32) as INT,
    );
    wcscat(&raw mut keypath as *mut WCHAR, RUSTCONV_WSTR_9BFFAEDA87B1.as_ptr());
    ret = RegOpenKeyExW(
        HKEY_CLASSES_ROOT as HKEY,
        &raw mut keypath as *mut WCHAR as LPCWSTR,
        0 as DWORD,
        KEY_ENUMERATE_SUB_KEYS as REGSAM,
        &raw mut key,
    ) as LONG;
    if ret != 0 {
        return HRESULT_FROM_WIN32!(ret);
    }

    ret = RegDeleteTreeW(key, name as LPCWSTR) as LONG;
    if ret != 0 {
        ERR!("Failed to delete subkey, error %lu.\n", ret);
    }

    RegCloseKey(key);

    return S_OK;
}

unsafe extern "system" fn AMFilterData_QueryInterface(iface: *mut IAMFilterData, riid: *const IID, ppv: *mut LPVOID) -> HRESULT {
    let This: *mut FilterMapper3Impl = impl_from_IAMFilterData(iface);

    return IUnknown_QueryInterface((*This).outer_unk, riid, ppv);
}

unsafe extern "system" fn AMFilterData_AddRef(iface: *mut IAMFilterData) -> ULONG {
    let This: *mut FilterMapper3Impl = impl_from_IAMFilterData(iface);

    return IUnknown_AddRef((*This).outer_unk);
}

unsafe extern "system" fn AMFilterData_Release(iface: *mut IAMFilterData) -> ULONG {
    let This: *mut FilterMapper3Impl = impl_from_IAMFilterData(iface);

    return IUnknown_Release((*This).outer_unk);
}

unsafe extern "system" fn AMFilterData_ParseFilterData(
    iface: *mut IAMFilterData,
    pData: *mut BYTE,
    cb: ULONG,
    ppRegFilter2: *mut *mut BYTE,
) -> HRESULT {
    let This: *mut FilterMapper3Impl = impl_from_IAMFilterData(iface);
    let mut hr: HRESULT = S_OK;
    static mut prf2: *mut REGFILTER2 = core::ptr::null_mut::<REGFILTER2>();

    WINE_TRACE!("mapper %p, data %p, size %lu, parsed_data %p.\n", This, pData, cb, ppRegFilter2);

    prf2 = CoTaskMemAlloc(core::mem::size_of::<REGFILTER2>() as SIZE_T) as *mut REGFILTER2;
    if prf2.is_null() {
        return E_OUTOFMEMORY;
    }
    *ppRegFilter2 = core::ptr::addr_of_mut!(prf2) as *mut BYTE;

    hr = FM2_ReadFilterData(pData, prf2);
    if hr < 0 {
        CoTaskMemFree(prf2 as LPVOID);
        *ppRegFilter2 = core::ptr::null_mut::<BYTE>();
    }

    return hr;
}

unsafe extern "system" fn AMFilterData_CreateFilterData(iface: *mut IAMFilterData, prf2: *mut REGFILTER2, pRegFilterData: *mut *mut BYTE, pcb: *mut ULONG) -> HRESULT {
    let This: *mut FilterMapper3Impl = impl_from_IAMFilterData(iface);

    return FM2_WriteFilterData(prf2, pRegFilterData, pcb);
}
#[no_mangle]
pub unsafe extern "C" fn filter_mapper_create(mut pUnkOuter: *mut IUnknown, mut out: *mut *mut IUnknown) -> HRESULT {
    let mut pFM2impl: *mut FilterMapper3Impl;

    pFM2impl = CoTaskMemAlloc((core::mem::size_of::<FilterMapper3Impl>()) as SIZE_T) as *mut FilterMapper3Impl;
    if pFM2impl.is_null() {
        return E_OUTOFMEMORY;
    }

    (*pFM2impl).IUnknown_inner.lpVtbl = core::ptr::addr_of!(IInner_VTable);
    (*pFM2impl).IFilterMapper3_iface.lpVtbl = core::ptr::addr_of!(fm3vtbl);
    (*pFM2impl).IFilterMapper_iface.lpVtbl = core::ptr::addr_of!(fmvtbl);
    (*pFM2impl).IAMFilterData_iface.lpVtbl = core::ptr::addr_of!(AMFilterDataVtbl);
    (*pFM2impl).ref_ = 1;

    if !pUnkOuter.is_null() {
        (*pFM2impl).outer_unk = pUnkOuter;
    } else {
        (*pFM2impl).outer_unk = core::ptr::addr_of_mut!((*pFM2impl).IUnknown_inner);
    }

    *out = core::ptr::addr_of_mut!((*pFM2impl).IUnknown_inner);
    return S_OK;
}

// COM vtable tables — generated from filtermapper.c by vtbl_gen.py
/// filtermapper.c:152 `static const IEnumRegFiltersVtbl enum_reg_filters_vtbl`  (slot order: rust:types_amd64.rs)
pub static enum_reg_filters_vtbl: IEnumRegFiltersVtbl = IEnumRegFiltersVtbl {
    QueryInterface: Some(enum_reg_filters_QueryInterface),
    AddRef: Some(enum_reg_filters_AddRef),
    Release: Some(enum_reg_filters_Release),
    Next: Some(enum_reg_filters_Next),
    Skip: Some(enum_reg_filters_Skip),
    Reset: Some(enum_reg_filters_Reset),
    Clone: Some(enum_reg_filters_Clone),
};

/// filtermapper.c:299 `static const IEnumMonikerVtbl enum_moniker_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static enum_moniker_vtbl: IEnumMonikerVtbl = IEnumMonikerVtbl {
    QueryInterface: Some(enum_moniker_QueryInterface),
    AddRef: Some(enum_moniker_AddRef),
    Release: Some(enum_moniker_Release),
    Next: Some(enum_moniker_Next),
    Skip: Some(enum_moniker_Skip),
    Reset: Some(enum_moniker_Reset),
    Clone: Some(enum_moniker_Clone),
};

/// filtermapper.c:493 `static const IUnknownVtbl IInner_VTable`  (slot order: com-sys/bindgen_i386.rs)
pub static IInner_VTable: IUnknownVtbl = IUnknownVtbl {
    QueryInterface: Some(Inner_QueryInterface),
    AddRef: Some(Inner_AddRef),
    Release: Some(Inner_Release),
};

/// filtermapper.c:1217 `static const IFilterMapper3Vtbl fm3vtbl`  (slot order: rust:types_amd64.rs)
pub static fm3vtbl: IFilterMapper3Vtbl = IFilterMapper3Vtbl {
    QueryInterface: Some(FilterMapper3_QueryInterface),
    AddRef: Some(FilterMapper3_AddRef),
    Release: Some(FilterMapper3_Release),
    CreateCategory: Some(FilterMapper3_CreateCategory),
    UnregisterFilter: Some(FilterMapper3_UnregisterFilter),
    RegisterFilter: Some(FilterMapper3_RegisterFilter),
    EnumMatchingFilters: Some(FilterMapper3_EnumMatchingFilters),
    GetICreateDevEnum: Some(FilterMapper3_GetICreateDevEnum),
};

/// filtermapper.c:1590 `static const IFilterMapperVtbl fmvtbl`  (slot order: rust:types_amd64.rs)
pub static fmvtbl: IFilterMapperVtbl = IFilterMapperVtbl {
    QueryInterface: Some(FilterMapper_QueryInterface),
    AddRef: Some(FilterMapper_AddRef),
    Release: Some(FilterMapper_Release),
    RegisterFilter: Some(FilterMapper_RegisterFilter),
    RegisterFilterInstance: Some(FilterMapper_RegisterFilterInstance),
    RegisterPin: Some(FilterMapper_RegisterPin),
    RegisterPinType: Some(FilterMapper_RegisterPinType),
    UnregisterFilter: Some(FilterMapper_UnregisterFilter),
    UnregisterFilterInstance: Some(FilterMapper_UnregisterFilterInstance),
    UnregisterPin: Some(FilterMapper_UnregisterPin),
    EnumMatchingFilters: Some(FilterMapper_EnumMatchingFilters),
};

/// filtermapper.c:1668 `static const IAMFilterDataVtbl AMFilterDataVtbl`  (slot order: rust:types_amd64.rs)
pub static AMFilterDataVtbl: IAMFilterDataVtbl = IAMFilterDataVtbl {
    QueryInterface: Some(AMFilterData_QueryInterface),
    AddRef: Some(AMFilterData_AddRef),
    Release: Some(AMFilterData_Release),
    ParseFilterData: Some(AMFilterData_ParseFilterData),
    CreateFilterData: Some(AMFilterData_CreateFilterData),
};
