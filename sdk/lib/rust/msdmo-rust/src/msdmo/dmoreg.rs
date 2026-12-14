// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_0F50937E4639: [u16; 24] = [
    0x0044u16, 0x0069, 0x0072, 0x0065, 0x0063, 0x0074, 0x0053, 0x0068, 0x006F, 0x0077,
    0x005C, 0x004D, 0x0065, 0x0064, 0x0069, 0x0061, 0x004F, 0x0062, 0x006A, 0x0065,
    0x0063, 0x0074, 0x0073, 0x0000,
];
pub static RUSTCONV_WSTR_29D77DF1A1BE: [u16; 6] = [0x004Bu16, 0x0065, 0x0079, 0x0065, 0x0064, 0x0000];
pub static RUSTCONV_WSTR_33DB144E6713: [u16; 38] = [
    0x0044u16, 0x0069, 0x0072, 0x0065, 0x0063, 0x0074, 0x0053, 0x0068, 0x006F, 0x0077,
    0x005C, 0x004D, 0x0065, 0x0064, 0x0069, 0x0061, 0x004F, 0x0062, 0x006A, 0x0065,
    0x0063, 0x0074, 0x0073, 0x005C, 0x0043, 0x0061, 0x0074, 0x0065, 0x0067, 0x006F,
    0x0072, 0x0069, 0x0065, 0x0073, 0x005C, 0x0025, 0x0073, 0x0000,
];
pub static RUSTCONV_WSTR_5D5100CABDC1: [u16; 11] = [
    0x0049u16, 0x006E, 0x0070, 0x0075, 0x0074, 0x0054, 0x0079, 0x0070, 0x0065, 0x0073,
    0x0000,
];
pub static RUSTCONV_WSTR_B17B36FA88F7: [u16; 12] = [
    0x004Fu16, 0x0075, 0x0074, 0x0070, 0x0075, 0x0074, 0x0054, 0x0079, 0x0070, 0x0065,
    0x0073, 0x0000,
];
pub static RUSTCONV_WSTR_BF7B3C9ED787: [u16; 33] = [
    0x0044u16, 0x0069, 0x0072, 0x0065, 0x0063, 0x0074, 0x0053, 0x0068, 0x006F, 0x0077,
    0x005C, 0x004D, 0x0065, 0x0064, 0x0069, 0x0061, 0x004F, 0x0062, 0x006A, 0x0065,
    0x0063, 0x0074, 0x0073, 0x005C, 0x0025, 0x0073, 0x005C, 0x004B, 0x0065, 0x0079,
    0x0065, 0x0064, 0x0000,
];
pub static RUSTCONV_WSTR_C2D084E26399: [u16; 27] = [
    0x0044u16, 0x0069, 0x0072, 0x0065, 0x0063, 0x0074, 0x0053, 0x0068, 0x006F, 0x0077,
    0x005C, 0x004D, 0x0065, 0x0064, 0x0069, 0x0061, 0x004F, 0x0062, 0x006A, 0x0065,
    0x0063, 0x0074, 0x0073, 0x005C, 0x0025, 0x0073, 0x0000,
];
pub static RUSTCONV_WSTR_CF8FBA21B2C8: [u16; 11] = [
    0x0043u16, 0x0061, 0x0074, 0x0065, 0x0067, 0x006F, 0x0072, 0x0069, 0x0065, 0x0073,
    0x0000,
];
pub static RUSTCONV_WSTR_D0F8D019DBC0: [u16; 49] = [
    0x0025u16, 0x0030, 0x0038, 0x0058, 0x002D, 0x0025, 0x0030, 0x0034, 0x0058, 0x002D,
    0x0025, 0x0030, 0x0034, 0x0058, 0x002D, 0x0025, 0x0030, 0x0032, 0x0058, 0x0025,
    0x0030, 0x0032, 0x0058, 0x002D, 0x0025, 0x0030, 0x0032, 0x0058, 0x0025, 0x0030,
    0x0032, 0x0058, 0x0025, 0x0030, 0x0032, 0x0058, 0x0025, 0x0030, 0x0032, 0x0058,
    0x0025, 0x0030, 0x0032, 0x0058, 0x0025, 0x0030, 0x0032, 0x0058, 0x0000,
];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
#[repr(C)]
#[derive(Copy, Clone)]
pub struct IEnumDMOImpl {
    pub IEnumDMO_iface: IEnumDMO,
    pub ref_: LONG,
    pub index: DWORD,
    pub category: GUID,
    pub dwFlags: DWORD,
    pub cInTypes: DWORD,
    pub pInTypes: *mut DMO_PARTIAL_MEDIATYPE,
    pub cOutTypes: DWORD,
    pub pOutTypes: *mut DMO_PARTIAL_MEDIATYPE,
    pub hkey: HKEY,
}
pub type PIEnumDMOImpl = *mut IEnumDMOImpl;
#[no_mangle]
pub unsafe extern "C" fn array_reserve(
    elements: *mut *mut core::ffi::c_void,
    capacity: *mut core::ffi::c_uint,
    count: core::ffi::c_uint,
    size: core::ffi::c_uint,
) -> BOOL {
    let mut max_capacity: core::ffi::c_uint;
    let mut new_capacity: core::ffi::c_uint;
    let mut new_elements: *mut core::ffi::c_void;

    if count <= *capacity {
        return (TRUE) as BOOL;
    }

    max_capacity = (!0) / size;
    if count > max_capacity {
        return (FALSE) as BOOL;
    }

    new_capacity = core::cmp::max(8, *capacity);
    while new_capacity < count && new_capacity <= max_capacity / 2 {
        new_capacity *= 2;
    }
    if new_capacity < count {
        new_capacity = count;
    }

    new_elements = realloc(*elements, (new_capacity * size) as usize);
    if new_elements.is_null() {
        ERR!("Failed to allocate memory.\n");
        return (FALSE) as BOOL;
    }

    *elements = new_elements;
    *capacity = new_capacity;
    return (TRUE) as BOOL;
}
unsafe extern "C" fn impl_from_IEnumDMO(iface: *mut IEnumDMO) -> *mut IEnumDMOImpl {
    return CONTAINING_RECORD!(iface, IEnumDMOImpl, IEnumDMO_iface);
}

unsafe extern "C" fn GUIDToString(string: *mut WCHAR, guid: *const GUID) -> *const WCHAR {
    swprintf(
        string,
        37,
        RUSTCONV_WSTR_D0F8D019DBC0.as_ptr(),
        (*guid).Data1,
        (*guid).Data2 as core::ffi::c_uint,
        (*guid).Data3 as core::ffi::c_uint,
        (*guid).Data4[0] as core::ffi::c_uint,
        (*guid).Data4[1] as core::ffi::c_uint,
        (*guid).Data4[2] as core::ffi::c_uint,
        (*guid).Data4[3] as core::ffi::c_uint,
        (*guid).Data4[4] as core::ffi::c_uint,
        (*guid).Data4[5] as core::ffi::c_uint,
        (*guid).Data4[6] as core::ffi::c_uint,
        (*guid).Data4[7] as core::ffi::c_uint,
    );
    return string;
}

unsafe extern "C" fn string_to_guid(string: *const WCHAR, guid: *mut GUID) -> HRESULT {
    let mut buffer: [WCHAR; 39] = [0; 39];
    buffer[0 as usize] = '{' as i32 as WCHAR;
    wcscpy(
        (&raw mut buffer as *mut WCHAR).offset(1 as isize),
        string as *const wchar_t,
    );
    buffer[37 as usize] = '}' as i32 as WCHAR;
    buffer[38 as usize] = 0 as WCHAR;
    return CLSIDFromString(&raw mut buffer as *mut WCHAR as LPCOLESTR, guid as LPCLSID);
}

unsafe extern "C" fn IsMediaTypeEqual(
    mt1: *const DMO_PARTIAL_MEDIATYPE,
    mt2: *const DMO_PARTIAL_MEDIATYPE,
) -> BOOL {
    return ((IsEqualCLSID!(&raw const (*mt1).type_, &raw const (*mt2).type_) != 0
        || IsEqualCLSID!(&raw const (*mt2).type_, &raw const GUID_NULL) != 0
        || IsEqualCLSID!(&raw const (*mt1).type_, &raw const GUID_NULL) != 0)
        && (IsEqualCLSID!(&raw const (*mt1).subtype, &raw const (*mt2).subtype) != 0
            || IsEqualCLSID!(&raw const (*mt2).subtype, &raw const GUID_NULL) != 0
            || IsEqualCLSID!(&raw const (*mt1).subtype, &raw const GUID_NULL) != 0))
        as BOOL;
}

unsafe extern "C" fn write_types(hkey: HKEY, name: LPCWSTR, types: *const DMO_PARTIAL_MEDIATYPE, count: DWORD) -> HRESULT {
    return HRESULT_FROM_WIN32!(RegSetValueExW(hkey, name, 0, REG_BINARY,
            types as *const BYTE, count.wrapping_mul(core::mem::size_of::<DMO_PARTIAL_MEDIATYPE>() as DWORD)));
}

#[no_mangle]
pub unsafe extern "system" fn DMORegister(
    szName: LPCWSTR,
    clsidDMO: REFCLSID,
    guidCategory: REFGUID,
    dwFlags: DWORD,
    cInTypes: DWORD,
    pInTypes: *const DMO_PARTIAL_MEDIATYPE,
    cOutTypes: DWORD,
    pOutTypes: *const DMO_PARTIAL_MEDIATYPE,
) -> HRESULT {
    let mut szguid: [WCHAR; 64] = [0; 64];
    let mut hres: HRESULT;
    let mut hrkey: HKEY = 0 as HKEY;
    let mut hkey: HKEY = 0 as HKEY;
    let mut hckey: HKEY = 0 as HKEY;
    let mut hclskey: HKEY = 0 as HKEY;
    let mut ret: LONG;

    if IsEqualGUID!(guidCategory, &GUID_NULL) {
        return E_INVALIDARG;
    }

    ret = RegCreateKeyExW(
        HKEY_CLASSES_ROOT,
        RUSTCONV_WSTR_0F50937E4639.as_ptr(),
        0,
        core::ptr::null_mut(),
        0,
        KEY_WRITE,
        core::ptr::null_mut(),
        &mut hrkey,
        core::ptr::null_mut(),
    );
    if ret != 0 {
        return E_FAIL;
    }

    /* Create clsidDMO key under MediaObjects */
    ret = RegCreateKeyExW(
        hrkey,
        GUIDToString(szguid.as_mut_ptr(), clsidDMO),
        0,
        core::ptr::null_mut(),
        REG_OPTION_NON_VOLATILE,
        KEY_WRITE,
        core::ptr::null_mut(),
        &mut hkey,
        core::ptr::null_mut(),
    );
    if ret != 0 {
        // goto lend
        return finish_dmoregister(hkey, hckey, hclskey, hrkey, ret);
    }

    /* Set default Name value */
    ret = RegSetValueExW(
        hkey,
        core::ptr::null(),
        0,
        REG_SZ,
        szName as *const BYTE,
        ((wcslen(szName) + 1) * ((core::mem::size_of::<WCHAR>() as DWORD)) as usize) as DWORD,
    );

    /* Set InputTypes */
    hres = write_types(hkey, RUSTCONV_WSTR_5D5100CABDC1.as_ptr(), pInTypes, cInTypes);

    /* Set OutputTypes */
    hres = write_types(hkey, RUSTCONV_WSTR_B17B36FA88F7.as_ptr(), pOutTypes, cOutTypes);

    if dwFlags & DMO_REGISTERF_IS_KEYED != 0 {
        /* Create Keyed key */
        ret = RegCreateKeyExW(
            hkey,
            RUSTCONV_WSTR_29D77DF1A1BE.as_ptr(),
            0,
            core::ptr::null_mut(),
            0,
            KEY_WRITE,
            core::ptr::null_mut(),
            &mut hckey,
            core::ptr::null_mut(),
        );
        if ret != 0 {
            return finish_dmoregister(hkey, hckey, hclskey, hrkey, ret);
        }
        RegCloseKey(hckey);
    }

    /* Register the category */
    ret = RegCreateKeyExW(
        hrkey,
        RUSTCONV_WSTR_CF8FBA21B2C8.as_ptr(),
        0,
        core::ptr::null_mut(),
        0,
        KEY_WRITE,
        core::ptr::null_mut(),
        &mut hckey,
        core::ptr::null_mut(),
    );
    if ret != 0 {
        return finish_dmoregister(hkey, hckey, hclskey, hrkey, ret);
    }

    RegCloseKey(hkey);

    ret = RegCreateKeyExW(
        hckey,
        GUIDToString(szguid.as_mut_ptr(), guidCategory),
        0,
        core::ptr::null_mut(),
        REG_OPTION_NON_VOLATILE,
        KEY_WRITE,
        core::ptr::null_mut(),
        &mut hkey,
        core::ptr::null_mut(),
    );
    if ret != 0 {
        return finish_dmoregister(hkey, hckey, hclskey, hrkey, ret);
    }
    ret = RegCreateKeyExW(
        hkey,
        GUIDToString(szguid.as_mut_ptr(), clsidDMO),
        0,
        core::ptr::null_mut(),
        REG_OPTION_NON_VOLATILE,
        KEY_WRITE,
        core::ptr::null_mut(),
        &mut hclskey,
        core::ptr::null_mut(),
    );
    if ret != 0 {
        return finish_dmoregister(hkey, hckey, hclskey, hrkey, ret);
    }

    finish_dmoregister(hkey, hckey, hclskey, hrkey, ret)
}

/// Shared `lend:` tail: close any open keys, then map `ret` to an HRESULT.
unsafe fn finish_dmoregister(
    hkey: HKEY,
    hckey: HKEY,
    hclskey: HKEY,
    hrkey: HKEY,
    ret: LONG,
) -> HRESULT {
    if !hkey.is_null() {
        RegCloseKey(hkey);
    }
    if !hckey.is_null() {
        RegCloseKey(hckey);
    }
    if !hclskey.is_null() {
        RegCloseKey(hclskey);
    }
    if !hrkey.is_null() {
        RegCloseKey(hrkey);
    }

    let hres: HRESULT = HRESULT_FROM_WIN32!(ret as u32);
    hres
}

unsafe extern "C" fn unregister_dmo_from_category(
    dmoW: *const WCHAR,
    catW: *const WCHAR,
    categories: HKEY,
) -> HRESULT {
    let mut catkey: HKEY = core::ptr::null_mut();
    let mut ret: LONG;
    ret = RegOpenKeyExW(
        categories,
        catW as LPCWSTR,
        0 as DWORD,
        KEY_WRITE as REGSAM,
        &raw mut catkey,
    ) as LONG;
    if ret == 0 {
        ret = RegDeleteKeyW(catkey, dmoW as LPCWSTR) as LONG;
        RegCloseKey(catkey);
    }
    if ret == 0 { S_OK } else { S_FALSE }
}

#[no_mangle]
pub unsafe extern "system" fn DMOUnregister(dmo: *const CLSID, category: *const GUID) -> HRESULT {
    let mut rootkey: HKEY = core::ptr::null_mut();
    let mut categorieskey: HKEY = core::ptr::null_mut();
    let mut dmoW: [WCHAR; 64] = [0; 64];
    let mut catW: [WCHAR; 64] = [0; 64];
    let mut hr: HRESULT = S_FALSE;
    let mut ret: LONG;

    if RegOpenKeyExW(HKEY_CLASSES_ROOT, RUSTCONV_WSTR_0F50937E4639.as_ptr(), 0, KEY_WRITE, &mut rootkey) != 0 {
        return S_FALSE;
    }

    GUIDToString(dmoW.as_mut_ptr(), dmo as *const GUID);
    RegDeleteKeyW(rootkey, dmoW.as_ptr());

    /* open 'Categories' */
    ret = RegOpenKeyExW(rootkey, RUSTCONV_WSTR_CF8FBA21B2C8.as_ptr(), 0, KEY_WRITE | KEY_ENUMERATE_SUB_KEYS, &mut categorieskey);
    RegCloseKey(rootkey);
    'lend: {
        if ret != 0 {
            hr = HRESULT_FROM_WIN32!(ret as u32);
            break 'lend;
        }

        /* remove from all categories */
        if IsEqualGUID!(category, &GUID_NULL) {
            let mut index: DWORD = 0;
            let mut len: DWORD = ARRAY_SIZE!(catW) as DWORD;

            while RegEnumKeyExW(categorieskey, { let i = index; index += 1; i }, catW.as_mut_ptr(), &mut len, core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut()) == 0 {
                hr = unregister_dmo_from_category(dmoW.as_ptr(), catW.as_ptr(), categorieskey);
            }
        } else {
            GUIDToString(catW.as_mut_ptr(), category);
            hr = unregister_dmo_from_category(dmoW.as_ptr(), catW.as_ptr(), categorieskey);
        }
    }

    if !categorieskey.is_null() {
        RegCloseKey(categorieskey);
    }

    hr
}

#[no_mangle]
pub unsafe extern "system" fn DMOGetName(clsidDMO: REFCLSID, name: *mut WCHAR) -> HRESULT {
    static max_name_len: INT = 80 * core::mem::size_of::<WCHAR>() as INT;
    let mut count: DWORD = max_name_len as DWORD;
    let mut szguid: [WCHAR; 64] = [0; 64];
    let mut hrkey: HKEY = core::ptr::null_mut();
    let mut hkey: HKEY = core::ptr::null_mut();
    let mut ret: LONG;

    if RegOpenKeyExW(HKEY_CLASSES_ROOT, RUSTCONV_WSTR_0F50937E4639.as_ptr(), 0, KEY_READ, &mut hrkey) != 0 {
        return E_FAIL;
    }

    ret = RegOpenKeyExW(hrkey, GUIDToString(szguid.as_mut_ptr(), clsidDMO), 0, KEY_READ, &mut hkey);
    RegCloseKey(hrkey);
    if ret != 0 {
        return E_FAIL;
    }

    ret = RegQueryValueExW(hkey, core::ptr::null(), core::ptr::null_mut(), core::ptr::null_mut(), name as LPBYTE, &mut count);
    RegCloseKey(hkey);

    if ret == 0 && count > 1 {
        return S_OK;
    }

    *name.offset(0 as isize) = 0;
    return S_FALSE;
}

unsafe extern "C" fn dup_partial_mediatype(
    types: *const DMO_PARTIAL_MEDIATYPE,
    count: DWORD,
    ret: *mut *mut DMO_PARTIAL_MEDIATYPE,
) -> HRESULT {
    *ret = core::ptr::null_mut::<DMO_PARTIAL_MEDIATYPE>();

    if count == 0 {
        return S_OK;
    }

    *ret = HeapAlloc(
        GetProcessHeap(),
        0,
        (count as SIZE_T).wrapping_mul(core::mem::size_of::<DMO_PARTIAL_MEDIATYPE>() as SIZE_T),
    ) as *mut DMO_PARTIAL_MEDIATYPE;
    if (*ret).is_null() {
        return E_OUTOFMEMORY;
    }

    memcpy(
        *ret as *mut core::ffi::c_void,
        types as *const core::ffi::c_void,
        (count as usize).wrapping_mul(core::mem::size_of::<DMO_PARTIAL_MEDIATYPE>()),
    );
    S_OK
}

unsafe extern "C" fn IEnumDMO_Constructor(
    guidCategory: REFGUID,
    dwFlags: DWORD,
    cInTypes: DWORD,
    pInTypes: *const DMO_PARTIAL_MEDIATYPE,
    cOutTypes: DWORD,
    pOutTypes: *const DMO_PARTIAL_MEDIATYPE,
    obj: *mut *mut IEnumDMO,
) -> HRESULT {
    let mut lpedmo: *mut IEnumDMOImpl;
    let mut hr: HRESULT;

    *obj = core::ptr::null_mut();

    lpedmo = HeapAlloc(GetProcessHeap(), HEAP_ZERO_MEMORY, (core::mem::size_of::<IEnumDMOImpl>()) as SIZE_T) as *mut IEnumDMOImpl;
    if lpedmo.is_null() {
        return E_OUTOFMEMORY;
    }

    (*lpedmo).IEnumDMO_iface.lpVtbl = core::ptr::addr_of!(edmovt);
    (*lpedmo).ref_ = 1;
    (*lpedmo).index = (1 as DWORD).wrapping_neg();
    (*lpedmo).category = *guidCategory;
    (*lpedmo).dwFlags = dwFlags;
    (*lpedmo).cInTypes = cInTypes;
    (*lpedmo).cOutTypes = cOutTypes;
    (*lpedmo).hkey = core::ptr::null_mut();

    hr = dup_partial_mediatype(pInTypes, cInTypes, core::ptr::addr_of_mut!((*lpedmo).pInTypes));
    if hr < 0 {
        'lerr: {
            if hr < 0 {
                IEnumDMO_Release(core::ptr::addr_of_mut!((*lpedmo).IEnumDMO_iface));
            } else {
                *obj = core::ptr::addr_of_mut!((*lpedmo).IEnumDMO_iface);
            }
            return hr;
        }
    }

    hr = dup_partial_mediatype(pOutTypes, cOutTypes, core::ptr::addr_of_mut!((*lpedmo).pOutTypes));
    if hr < 0 {
        if hr < 0 {
            IEnumDMO_Release(core::ptr::addr_of_mut!((*lpedmo).IEnumDMO_iface));
        } else {
            *obj = core::ptr::addr_of_mut!((*lpedmo).IEnumDMO_iface);
        }
        return hr;
    }

    /* If not filtering by category enum from media objects root */
    if IsEqualGUID!(guidCategory, core::ptr::addr_of!(GUID_NULL)) != false {
        RegOpenKeyExW(HKEY_CLASSES_ROOT, RUSTCONV_WSTR_0F50937E4639.as_ptr(), 0, KEY_READ, core::ptr::addr_of_mut!((*lpedmo).hkey));
    } else {
        let mut szguid: [u16; 64] = [0; 64];
        let mut szKey: [u16; (MAX_PATH) as _] = [0; (MAX_PATH) as _];

        swprintf(szKey.as_mut_ptr(), (ARRAY_SIZE!(szKey)) as _, RUSTCONV_WSTR_33DB144E6713.as_ptr(),
                GUIDToString(szguid.as_mut_ptr(), guidCategory));
        RegOpenKeyExW(HKEY_CLASSES_ROOT, szKey.as_ptr(), 0, KEY_READ, core::ptr::addr_of_mut!((*lpedmo).hkey));
    }

    if hr < 0 {
        IEnumDMO_Release(core::ptr::addr_of_mut!((*lpedmo).IEnumDMO_iface));
    } else {
        *obj = core::ptr::addr_of_mut!((*lpedmo).IEnumDMO_iface);
    }

    hr
}
unsafe extern "system" fn IEnumDMO_fnAddRef(iface: *mut IEnumDMO) -> ULONG {
    let This: *mut IEnumDMOImpl = impl_from_IEnumDMO(iface);
    let refCount: ULONG = InterlockedIncrement(&raw mut (*This).ref_ as *mut ::core::ffi::c_long) as ULONG;
    return refCount;
}
unsafe extern "system" fn IEnumDMO_fnQueryInterface(iface: *mut IEnumDMO, riid: *const IID, ppvObj: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut IEnumDMOImpl = impl_from_IEnumDMO(iface);

    *ppvObj = core::ptr::null_mut();

    if IsEqualIID!(riid, core::ptr::addr_of!(IID_IEnumDMO)) != 0 ||
        IsEqualIID!(riid, core::ptr::addr_of!(IID_IUnknown)) != 0
    {
        *ppvObj = iface as *mut core::ffi::c_void;
        IEnumDMO_AddRef(iface);
    }

    return if !(*ppvObj).is_null() { S_OK } else { E_NOINTERFACE };
}
unsafe extern "system" fn IEnumDMO_fnRelease(iface: *mut IEnumDMO) -> ULONG {
    let This: *mut IEnumDMOImpl = impl_from_IEnumDMO(iface);
    let refCount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut core::ffi::c_long) as ULONG;

    if refCount == 0 {
        if !(*This).hkey.is_null() {
            RegCloseKey((*This).hkey);
        }
        HeapFree(GetProcessHeap(), 0 as DWORD, (*This).pInTypes as PVOID);
        HeapFree(GetProcessHeap(), 0 as DWORD, (*This).pOutTypes as PVOID);
        HeapFree(GetProcessHeap(), 0 as DWORD, This as PVOID);
    }
    return refCount;
}

unsafe extern "C" fn any_types_match(
    a: *const DMO_PARTIAL_MEDIATYPE,
    a_count: ::core::ffi::c_uint,
    b: *const DMO_PARTIAL_MEDIATYPE,
    b_count: ::core::ffi::c_uint,
) -> BOOL {
    let mut i: ::core::ffi::c_uint;
    let mut j: ::core::ffi::c_uint;
    i = 0 as ::core::ffi::c_uint;
    while i < a_count {
        j = 0 as ::core::ffi::c_uint;
        while j < b_count {
            if IsMediaTypeEqual(
                a.offset(i as isize) as *const DMO_PARTIAL_MEDIATYPE,
                b.offset(j as isize) as *const DMO_PARTIAL_MEDIATYPE,
            ) != 0
            {
                return TRUE as BOOL;
            }
            j = j.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    return FALSE as BOOL;
}

unsafe extern "system" fn IEnumDMO_fnNext(
    iface: *mut IEnumDMO,
    cItemsToFetch: DWORD,
    pCLSID: *mut CLSID,
    Names: *mut *mut WCHAR,
    pcItemsFetched: *mut DWORD,
) -> HRESULT {
    let mut types: *mut DMO_PARTIAL_MEDIATYPE = core::ptr::null_mut();
    let mut types_size: core::ffi::c_uint = 0;
    let mut hkey: HKEY = core::mem::zeroed();
    let mut szNextKey: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut path: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut szValue: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut len: DWORD;
    let mut count: UINT = 0;
    let mut hres: HRESULT = S_OK;
    let mut ret: LONG;

    let This: *mut IEnumDMOImpl = impl_from_IEnumDMO(iface);

    if pCLSID.is_null() {
        return E_POINTER;
    }

    if pcItemsFetched.is_null() && cItemsToFetch > 1 {
        return E_INVALIDARG;
    }

    while count < cItemsToFetch { // nolint: dowhile-continue (C is this while; `count` advances only on a match, `index` every pass)
        (*This).index += 1;

        len = MAX_PATH;
        ret = RegEnumKeyExW(
            (*This).hkey,
            (*This).index,
            szNextKey.as_mut_ptr(),
            &mut len,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
        ) as LONG;
        if ret != ERROR_SUCCESS as LONG {
            hres = HRESULT_FROM_WIN32!(ret as u32);
            break;
        }

        if string_to_guid(szNextKey.as_ptr(), pCLSID.add(count as usize)) != S_OK {
            continue;
        }

        if (*This).dwFlags & DMO_ENUMF_INCLUDE_KEYED == 0 {
            swprintf(
                path.as_mut_ptr(),
                (ARRAY_SIZE!(path)) as _,
                RUSTCONV_WSTR_BF7B3C9ED787.as_ptr(),
                szNextKey.as_ptr(),
            );
            ret = RegOpenKeyExW(
                HKEY_CLASSES_ROOT,
                path.as_ptr(),
                0,
                KEY_READ,
                &mut hkey,
            ) as LONG;
            if ERROR_SUCCESS == (ret) as u32 {
                RegCloseKey(hkey);
                // Skip Keyed entries
                continue;
            }
        }

        swprintf(
            path.as_mut_ptr(),
            (ARRAY_SIZE!(path)) as _,
            RUSTCONV_WSTR_C2D084E26399.as_ptr(),
            szNextKey.as_ptr(),
        );
        ret = RegOpenKeyExW(
            HKEY_CLASSES_ROOT,
            path.as_ptr(),
            0,
            KEY_READ,
            &mut hkey,
        ) as LONG;

        if !(*This).pInTypes.is_null() {
            let mut size: DWORD;
            let mut i: DWORD;

            loop {
                size = types_size as DWORD;
                ret = RegQueryValueExW(
                    hkey,
                    RUSTCONV_WSTR_5D5100CABDC1.as_ptr(),
                    core::ptr::null_mut(),
                    core::ptr::null_mut(),
                    types as LPBYTE,
                    &mut size,
                ) as LONG;
                if ret != ERROR_SUCCESS as LONG && ret != ERROR_MORE_DATA as LONG {
                    break;
                }
                if size <= types_size {
                    break;
                }
                if array_reserve(
                    &mut types as *mut *mut DMO_PARTIAL_MEDIATYPE as *mut *mut core::ffi::c_void,
                    &mut types_size,
                    size,
                    1,
                ) == 0
                {
                    RegCloseKey(hkey);
                    free(types as *mut core::ffi::c_void);
                    return E_OUTOFMEMORY;
                }
            }
            if ret != 0 {
                RegCloseKey(hkey);
                continue;
            }

            i = 0;
            while (i as usize) < (size as usize) / core::mem::size_of::<DMO_PARTIAL_MEDIATYPE>() {
                TRACE!(
                    "intype %ld: type %s, subtype %s\n",
                    i,
                    debugstr_guid(&mut (*types.add(i as usize)).type_),
                    debugstr_guid(&mut (*types.add(i as usize)).subtype),
                );
                i += 1;
            }

            if any_types_match(
                types,
                (size as usize / core::mem::size_of::<DMO_PARTIAL_MEDIATYPE>()) as core::ffi::c_uint,
                (*This).pInTypes,
                (*This).cInTypes,
            ) == 0
            {
                RegCloseKey(hkey);
                continue;
            }
        }

        if !(*This).pOutTypes.is_null() {
            let mut size: DWORD = types_size as DWORD;
            let mut i: DWORD;

            loop {
                size = types_size as DWORD;
                ret = RegQueryValueExW(
                    hkey,
                    RUSTCONV_WSTR_B17B36FA88F7.as_ptr(),
                    core::ptr::null_mut(),
                    core::ptr::null_mut(),
                    types as LPBYTE,
                    &mut size,
                ) as LONG;
                if ret != ERROR_SUCCESS as LONG && ret != ERROR_MORE_DATA as LONG {
                    break;
                }
                if size <= types_size {
                    break;
                }
                if array_reserve(
                    &mut types as *mut *mut DMO_PARTIAL_MEDIATYPE as *mut *mut core::ffi::c_void,
                    &mut types_size,
                    size,
                    1,
                ) == 0
                {
                    RegCloseKey(hkey);
                    free(types as *mut core::ffi::c_void);
                    return E_OUTOFMEMORY;
                }
            }
            if ret != 0 {
                RegCloseKey(hkey);
                continue;
            }

            i = 0;
            while (i as usize) < (size as usize) / core::mem::size_of::<DMO_PARTIAL_MEDIATYPE>() {
                TRACE!(
                    "outtype %ld: type %s, subtype %s\n",
                    i,
                    debugstr_guid(&mut (*types.add(i as usize)).type_),
                    debugstr_guid(&mut (*types.add(i as usize)).subtype),
                );
                i += 1;
            }

            if any_types_match(
                types,
                (size as usize / core::mem::size_of::<DMO_PARTIAL_MEDIATYPE>()) as core::ffi::c_uint,
                (*This).pOutTypes,
                (*This).cOutTypes,
            ) == 0
            {
                RegCloseKey(hkey);
                continue;
            }
        }

        /* Media object wasn't filtered so add it to return list */
        len = (MAX_PATH as usize * core::mem::size_of::<WCHAR>()) as DWORD;
        ret = RegQueryValueExW(
            hkey,
            core::ptr::null(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            szValue.as_mut_ptr() as LPBYTE,
            &mut len,
        ) as LONG;
        if !Names.is_null() {
            *Names.add(count as usize) = core::ptr::null_mut();
            if ret == ERROR_SUCCESS as LONG {
                *Names.add(count as usize) = CoTaskMemAlloc(
                    ((wcslen(szValue.as_ptr()) + 1) * core::mem::size_of::<WCHAR>()) as SIZE_T,
                ) as *mut WCHAR;
                if !(*Names.add(count as usize)).is_null() {
                    wcscpy(*Names.add(count as usize), szValue.as_ptr());
                }
            }
        }

        TRACE!(
            "found match %s %s\n",
            debugstr_w(szValue.as_ptr()),
            debugstr_w(szNextKey.as_ptr()),
        );
        RegCloseKey(hkey);
        count += 1;
    }

    free(types as *mut core::ffi::c_void);

    if !pcItemsFetched.is_null() {
        *pcItemsFetched = count;
    }
    if count < cItemsToFetch {
        hres = S_FALSE;
    }

    hres
}

unsafe extern "system" fn IEnumDMO_fnSkip(iface: *mut IEnumDMO, cItemsToSkip: DWORD) -> HRESULT {
    let This: *mut IEnumDMOImpl = impl_from_IEnumDMO(iface);
    (*This).index = (*This).index.wrapping_add(cItemsToSkip);
    return S_OK;
}

unsafe extern "system" fn IEnumDMO_fnReset(iface: *mut IEnumDMO) -> HRESULT {
    let This: *mut IEnumDMOImpl = impl_from_IEnumDMO(iface);

    (*This).index = -(1 as i32) as DWORD;

    return S_OK;
}
unsafe extern "system" fn IEnumDMO_fnClone(iface: *mut IEnumDMO, ppEnum: *mut *mut IEnumDMO) -> HRESULT {
    let This: *mut IEnumDMOImpl = impl_from_IEnumDMO(iface);
    TRACE!("(%p)->(%p)\n", This, ppEnum);
    return IEnumDMO_Constructor(
        &raw mut (*This).category,
        (*This).dwFlags,
        (*This).cInTypes,
        (*This).pInTypes,
        (*This).cOutTypes,
        (*This).pOutTypes,
        ppEnum,
    );
}

#[no_mangle]
pub unsafe extern "system" fn DMOEnum(
    category: REFGUID,
    flags: DWORD,
    cInTypes: DWORD,
    pInTypes: *const DMO_PARTIAL_MEDIATYPE,
    cOutTypes: DWORD,
    pOutTypes: *const DMO_PARTIAL_MEDIATYPE,
    ppEnum: *mut *mut IEnumDMO,
) -> HRESULT {
    if ((TRACE_ON!(__wine_dbch_msdmo)) != 0) {
        let mut i: DWORD;
        if cInTypes != 0 {
            i = 0;
            while i < cInTypes {
                TRACE!(
                    "intype %ld - type %s, subtype %s\n",
                    i,
                    debugstr_guid(&raw const (*pInTypes.add(i as usize)).type_),
                    debugstr_guid(&raw const (*pInTypes.add(i as usize)).subtype)
                );
                i += 1;
            }
        }

        if cOutTypes != 0 {
            i = 0;
            while i < cOutTypes {
                TRACE!(
                    "outtype %ld - type %s, subtype %s\n",
                    i,
                    debugstr_guid(&raw const (*pOutTypes.add(i as usize)).type_),
                    debugstr_guid(&raw const (*pOutTypes.add(i as usize)).subtype)
                );
                i += 1;
            }
        }
    }

    IEnumDMO_Constructor(
        category,
        flags,
        cInTypes,
        pInTypes,
        cOutTypes,
        pOutTypes,
        ppEnum,
    )
}

#[no_mangle]
pub unsafe extern "system" fn DMOGetTypes(
    clsid: REFCLSID,
    input_count: ULONG,
    ret_input_count: *mut ULONG,
    input: *mut DMO_PARTIAL_MEDIATYPE,
    output_count: ULONG,
    ret_output_count: *mut ULONG,
    output: *mut DMO_PARTIAL_MEDIATYPE,
) -> HRESULT {
    let mut guidstr: [WCHAR; 64] = [0; 64];
    let mut root: HKEY = core::ptr::null_mut();
    let mut key: HKEY = core::ptr::null_mut();
    let mut ret: LSTATUS;
    let mut size: DWORD;

    if RegOpenKeyExW(HKEY_CLASSES_ROOT, RUSTCONV_WSTR_0F50937E4639.as_ptr(), 0, KEY_READ, &mut root) != 0 {
        return E_FAIL;
    }

    if RegOpenKeyExW(root, GUIDToString(guidstr.as_mut_ptr(), clsid), 0, KEY_READ, &mut key) != 0 {
        RegCloseKey(root);
        return E_FAIL;
    }

    *ret_input_count = 0;
    size = (input_count as usize).wrapping_mul(core::mem::size_of::<DMO_PARTIAL_MEDIATYPE>()) as DWORD;
    ret = RegQueryValueExW(key, RUSTCONV_WSTR_5D5100CABDC1.as_ptr(), core::ptr::null_mut(), core::ptr::null_mut(), input as LPBYTE, &mut size);
    if ret == 0 || ret == (ERROR_MORE_DATA as LSTATUS) {
        *ret_input_count = min!(input_count as usize, (size as usize).wrapping_div(core::mem::size_of::<DMO_PARTIAL_MEDIATYPE>())) as ULONG;
    }

    *ret_output_count = 0;
    size = (output_count as usize).wrapping_mul(core::mem::size_of::<DMO_PARTIAL_MEDIATYPE>()) as DWORD;
    ret = RegQueryValueExW(key, RUSTCONV_WSTR_B17B36FA88F7.as_ptr(), core::ptr::null_mut(), core::ptr::null_mut(), output as LPBYTE, &mut size);
    if ret == 0 || ret == (ERROR_MORE_DATA as LSTATUS) {
        *ret_output_count = min!(output_count as usize, (size as usize).wrapping_div(core::mem::size_of::<DMO_PARTIAL_MEDIATYPE>())) as ULONG;
    }

    RegCloseKey(key);
    RegCloseKey(root);
    return S_OK;
}

// COM vtable tables — generated from dmoreg.c by vtbl_gen.py
/// dmoreg.c:708 `static const IEnumDMOVtbl edmovt`  (slot order: rust:types_amd64.rs)
pub static edmovt: IEnumDMOVtbl = IEnumDMOVtbl {
    QueryInterface: Some(IEnumDMO_fnQueryInterface),
    AddRef: Some(IEnumDMO_fnAddRef),
    Release: Some(IEnumDMO_fnRelease),
    Next: Some(IEnumDMO_fnNext),
    Skip: Some(IEnumDMO_fnSkip),
    Reset: Some(IEnumDMO_fnReset),
    Clone: Some(IEnumDMO_fnClone),
};
