use crate::prelude::*;
use core::ffi::c_void;

/// com-sys spells the COM vtbl slots `unsafe extern "stdcall" fn` on i386 and
/// `unsafe extern "C" fn` on amd64/arm64 — i.e. exactly what STDMETHODCALLTYPE
/// compiles to per arch. `extern "system"` *lowers* to the same ABI but rustc keeps
/// it a DISTINCT fn type that will not unify with the bindgen slot type, so the vtbl
/// impls must spell the ABI the way com-sys does. (Same macro as hglobalstream.rs.)
macro_rules! stdmethod {
    ($(
        $(#[$attr:meta])*
        unsafe fn $name:ident ( $($arg:ident : $ty:ty),* $(,)? ) -> $ret:ty $body:block
    )*) => {$(
        $(#[$attr])*
        unsafe extern "system" fn $name($($arg: $ty),*) -> $ret $body
    )*};
}

// ---- file-scope preamble (translated) ----
pub const PROPSETHDR_BYTEORDER_MAGIC: u16 = 0xfffe;
pub const PROPSETHDR_OSVER_KIND_WIN16: u32 = 0;
pub const PROPSETHDR_OSVER_KIND_MAC: u32 = 1;
pub const PROPSETHDR_OSVER_KIND_WIN32: u32 = 2;
pub const CP_UNICODE: u32 = 1200;
pub const MAX_VERSION_0_PROP_NAME_LENGTH: u32 = 256;
pub const CFTAG_WINDOWS: i32 = -1;
pub const CFTAG_MACINTOSH: i32 = -2;
pub const CFTAG_FMTID: i32 = -3;
pub const CFTAG_NODATA: i32 = 0;

/// propidl.idl:67 `const PROPID PID_DICTIONARY = 0x00000000;`
/// (build-amd64/sdk/include/psdk/propidl.h:111 → `#define PID_DICTIONARY (0x0)`).
/// NOT `pub`: this belongs in `crate::win_consts` next to PID_CODEPAGE/PID_LOCALE —
/// see the report. Keeping it module-private avoids a future glob-import clash.

/// wtypes.idl:776 `VT_BYREF = 0x4000` (build-amd64/sdk/include/psdk/wtypes.h:718).
/// Missing from `crate::win_consts` (which does carry VT_VECTOR/VT_ARRAY) — see the
/// report. Module-private for the same reason as PID_DICTIONARY above.

#[repr(C)]
pub struct PROPERTYSETHEADER {
    pub wByteOrder: u16,
    pub wFormat: u16,
    pub dwOSVer: u32,
    pub clsid: CLSID,
    pub reserved: u32,
}

#[repr(C)]
pub struct FORMATIDOFFSET {
    pub fmtid: FMTID,
    pub dwOffset: u32,
}

#[repr(C)]
pub struct PROPERTYSECTIONHEADER {
    pub cbSection: u32,
    pub cProperties: u32,
}

#[repr(C)]
pub struct PROPERTYIDOFFSET {
    pub propid: u32,
    pub dwOffset: u32,
}

#[repr(C)]
pub struct PropertyStorage_impl {
    pub IPropertyStorage_iface: IPropertyStorage,
    pub ref_: i32,
    pub cs: CRITICAL_SECTION,
    pub stm: *mut IStream,
    pub dirty: u8,
    pub fmtid: FMTID,
    pub clsid: CLSID,
    pub format: u16,
    pub originatorOS: u32,
    pub grfFlags: u32,
    pub grfMode: u32,
    pub codePage: u32,
    pub locale: u32,
    pub highestProp: u32,
    pub name_to_propid: *mut dictionary,
    pub propid_to_name: *mut dictionary,
    pub propid_to_prop: *mut dictionary,
}

pub type PPropertyStorage_impl = *mut PropertyStorage_impl;

#[repr(C)]
pub struct DictionaryClosure {
    pub hr: HRESULT,
    pub bytesWritten: u32,
}

pub const SECTIONHEADER_OFFSET: usize =
    core::mem::size_of::<PROPERTYSETHEADER>() + core::mem::size_of::<FORMATIDOFFSET>();

#[repr(C)]
pub struct PropertyClosure {
    pub hr: HRESULT,
    pub propNum: u32,
    pub sectionOffset: *mut u32,
}

/// stg_prop.c:2612 — `{ 5,'S','u','m','m','a','r','y','I','n','f','o','r','m','a','t','i','o','n',0 }`
pub static szSummaryInfo: [u16; 20] = [
    5, b'S' as u16, b'u' as u16, b'm' as u16, b'm' as u16, b'a' as u16, b'r' as u16, b'y' as u16,
    b'I' as u16, b'n' as u16, b'f' as u16, b'o' as u16, b'r' as u16, b'm' as u16, b'a' as u16,
    b't' as u16, b'i' as u16, b'o' as u16, b'n' as u16, 0,
];

/// stg_prop.c:2614 — `{ 5,'D','o','c','u','m','e','n','t','S','u','m','m','a','r','y','I','n','f','o','r','m','a','t','i','o','n',0 }`
pub static szDocSummaryInfo: [u16; 28] = [
    5, b'D' as u16, b'o' as u16, b'c' as u16, b'u' as u16, b'm' as u16, b'e' as u16, b'n' as u16,
    b't' as u16, b'S' as u16, b'u' as u16, b'm' as u16, b'm' as u16, b'a' as u16, b'r' as u16,
    b'y' as u16, b'I' as u16, b'n' as u16, b'f' as u16, b'o' as u16, b'r' as u16, b'm' as u16,
    b'a' as u16, b't' as u16, b'i' as u16, b'o' as u16, b'n' as u16, 0,
];

pub const BITS_PER_BYTE: u32 = 8;
pub const CHARMASK: u32 = 0x1f;
pub const BITS_IN_CHARMASK: u32 = 5;
pub const NUM_ALPHA_CHARS: u32 = 26;

unsafe fn impl_from_IPropertySetStorage(iface: *mut IPropertySetStorage) -> *mut StorageImpl {
    (iface as *mut u8).offset(
        -(core::mem::offset_of!(StorageImpl, base) as isize
            + core::mem::offset_of!(StorageBaseImpl, IPropertySetStorage_iface) as isize),
    ) as *mut StorageImpl
}

unsafe fn impl_from_IPropertyStorage(iface: *mut IPropertyStorage) -> *mut PropertyStorage_impl {
    (iface as *mut u8)
        .offset(-(core::mem::offset_of!(PropertyStorage_impl, IPropertyStorage_iface) as isize))
        as *mut PropertyStorage_impl
}

/// `This->cs.DebugInfo->Spare[0] = x` — `crate::win32::CRITICAL_SECTION` models
/// DebugInfo as an opaque `*mut c_void`, and `ring::ifs::CRITICAL_SECTION_DEBUG`
/// models the trailing union, whose `WineDebugString` arm is
/// exactly the arm `Spare[0]` aliases (see the note on CRITICAL_SECTION_DEBUG).
#[inline]
unsafe fn set_critsec_debug_name(cs: *mut CRITICAL_SECTION, name: *const c_char) {
    let dbg = (*cs).DebugInfo as *mut CRITICAL_SECTION_DEBUG;
    if !dbg.is_null() {
        (*dbg).u.WineDebugString = name;
    }
}

stdmethod! {

unsafe fn IPropertyStorage_fnQueryInterface(
    iface: *mut IPropertyStorage,
    riid: *const IID,
    ppvObject: *mut *mut c_void,
) -> HRESULT {
    let _This = impl_from_IPropertyStorage(iface);

    TRACE!(
        b"(%p, %s, %p)\n\0".as_ptr() as LPCSTR,
        _This,
        debugstr_guid(riid),
        ppvObject,
    );

    if ppvObject.is_null() {
        return E_INVALIDARG;
    }

    *ppvObject = core::ptr::null_mut();

    if IsEqualGUID(&IID_IUnknown, riid) || IsEqualGUID(&IID_IPropertyStorage, riid) {
        IPropertyStorage_AddRef(iface);
        *ppvObject = iface as *mut c_void;
        return S_OK;
    }

    E_NOINTERFACE
}

unsafe fn IPropertyStorage_fnAddRef(iface: *mut IPropertyStorage) -> ULONG {
    let This = impl_from_IPropertyStorage(iface);
    InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_)) as ULONG
}

unsafe fn IPropertyStorage_fnRelease(iface: *mut IPropertyStorage) -> ULONG {
    let This = impl_from_IPropertyStorage(iface);
    let ref_count: ULONG;

    ref_count = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_)) as ULONG;
    if ref_count == 0 {
        TRACE!(b"Destroying %p\n\0".as_ptr() as LPCSTR, This);
        if (*This).dirty != 0 {
            IPropertyStorage_Commit(iface, STGC_DEFAULT);
        }
        IStream_Release((*This).stm);
        set_critsec_debug_name(core::ptr::addr_of_mut!((*This).cs), core::ptr::null());
        DeleteCriticalSection(core::ptr::addr_of_mut!((*This).cs));
        PropertyStorage_DestroyDictionaries(This);
        HeapFree(GetProcessHeap(), 0, This as *mut c_void);
    }
    ref_count
}

} // stdmethod!

unsafe fn PropertyStorage_FindProperty(
    This: *mut PropertyStorage_impl,
    propid: DWORD,
) -> *mut PROPVARIANT {
    let mut ret: *mut PROPVARIANT = core::ptr::null_mut();

    dictionary_find(
        (*This).propid_to_prop,
        UlongToPtr(propid),
        core::ptr::addr_of_mut!(ret) as *mut *mut c_void,
    );
    TRACE!(b"returning %p\n\0".as_ptr() as LPCSTR, ret);
    ret
}

/// Returns NULL if name is NULL.
unsafe fn PropertyStorage_FindPropertyByName(
    This: *mut PropertyStorage_impl,
    name: LPCWSTR,
) -> *mut PROPVARIANT {
    let mut ret: *mut PROPVARIANT = core::ptr::null_mut();
    let mut propid: *mut c_void = core::ptr::null_mut();

    if name.is_null() {
        return core::ptr::null_mut();
    }
    if (*This).codePage == CP_UNICODE {
        if dictionary_find(
            (*This).name_to_propid,
            name as *const c_void,
            core::ptr::addr_of_mut!(propid),
        ) != 0
        {
            ret = PropertyStorage_FindProperty(This, PtrToUlong(propid));
        }
    } else {
        let mut ansiName: LPSTR = core::ptr::null_mut();
        let hr: HRESULT = PropertyStorage_StringCopy(
            name as LPCSTR,
            CP_UNICODE,
            core::ptr::addr_of_mut!(ansiName),
            (*This).codePage,
        );

        if SUCCEEDED(hr) {
            if dictionary_find(
                (*This).name_to_propid,
                ansiName as *const c_void,
                core::ptr::addr_of_mut!(propid),
            ) != 0
            {
                ret = PropertyStorage_FindProperty(This, PtrToUlong(propid));
            }
            CoTaskMemFree(ansiName as *mut c_void);
        }
    }
    TRACE!(b"returning %p\n\0".as_ptr() as LPCSTR, ret);
    ret
}

unsafe fn PropertyStorage_FindPropertyNameById(
    This: *mut PropertyStorage_impl,
    propid: DWORD,
) -> LPWSTR {
    let mut ret: LPWSTR = core::ptr::null_mut();

    dictionary_find(
        (*This).propid_to_name,
        UlongToPtr(propid),
        core::ptr::addr_of_mut!(ret) as *mut *mut c_void,
    );
    TRACE!(b"returning %p\n\0".as_ptr() as LPCSTR, ret);
    ret
}

stdmethod! {

unsafe fn IPropertyStorage_fnReadMultiple(
    iface: *mut IPropertyStorage,
    cpspec: ULONG,
    rgpspec: *const PROPSPEC,
    rgpropvar: *mut PROPVARIANT,
) -> HRESULT {
    let This: *mut PropertyStorage_impl = impl_from_IPropertyStorage(iface);
    let mut hr: HRESULT = S_FALSE;
    let mut prop: *mut PROPVARIANT;
    let mut i: ULONG;

    if cpspec == 0 {
        return S_FALSE;
    }
    if rgpspec.is_null() || rgpropvar.is_null() {
        return E_INVALIDARG;
    }
    EnterCriticalSection(&raw mut (*This).cs);
    i = 0;
    while i < cpspec {
        PropVariantInit(rgpropvar.add(i as usize));
        if (*rgpspec.add(i as usize)).ulKind == PRSPEC_LPWSTR {
            prop = PropertyStorage_FindPropertyByName(
                This,
                (*rgpspec.add(i as usize)).__bindgen_anon_1.lpwstr as LPCWSTR,
            );
        } else {
            match (*rgpspec.add(i as usize)).__bindgen_anon_1.propid {
                PID_CODEPAGE => {
                    (*rgpropvar.add(i as usize)).vt = VT_I2 as VARTYPE;
                    (*rgpropvar.add(i as usize)).__bindgen_anon_1.iVal =
                        (*This).codePage as SHORT;
                    prop = core::ptr::null_mut();
                    hr = S_OK;
                }
                PID_LOCALE => {
                    (*rgpropvar.add(i as usize)).vt = VT_I4 as VARTYPE;
                    (*rgpropvar.add(i as usize)).__bindgen_anon_1.lVal =
                        (*This).locale as LONG;
                    prop = core::ptr::null_mut();
                    hr = S_OK;
                }
                _ => {
                    prop = PropertyStorage_FindProperty(
                        This,
                        (*rgpspec.add(i as usize)).__bindgen_anon_1.propid as DWORD,
                    );
                }
            }
        }

        if !prop.is_null() {
            PropertyStorage_PropVariantCopy(
                rgpropvar.add(i as usize),
                prop,
                GetACP(),
                (*This).codePage,
            );
            hr = S_OK;
        }
        i = i.wrapping_add(1);
    }
    LeaveCriticalSection(&raw mut (*This).cs);
    return hr;
}

} // stdmethod!

unsafe fn PropertyStorage_StringCopy(
    src: LPCSTR,
    srcCP: LCID,
    dst: *mut LPSTR,
    dstCP: LCID,
) -> HRESULT {
    let mut hr: HRESULT = S_OK;
    let mut len: i32;

    TRACE!(
        b"%s, %p, %d, %d\n\0".as_ptr() as LPCSTR,
        if srcCP == CP_UNICODE { debugstr_w(src as LPCWSTR) } else { debugstr_a(src) },
        dst,
        dstCP,
        srcCP,
    );
    assert(!src.is_null());
    assert(!dst.is_null());
    *dst = core::ptr::null_mut();

    if dstCP == srcCP {
        let len_size: usize;

        if dstCP == CP_UNICODE {
            len_size = ((lstrlenW(src as LPCWSTR) + 1) * core::mem::size_of::<WCHAR>() as i32) as usize;
        } else {
            len_size = strlen(src) + 1;
        }
        // UPSTREAM BUG (stg_prop.c:374): `CoTaskMemAlloc(len * sizeof(WCHAR))` — len is
        // already a BYTE count on both arms here, so this over-allocates 2x. Harmless
        // (the memcpy below copies only `len` bytes); preserved bug-for-bug.
        *dst = CoTaskMemAlloc((len_size * core::mem::size_of::<WCHAR>()) as SIZE_T) as LPSTR;
        if (*dst).is_null() {
            hr = STG_E_INSUFFICIENTMEMORY;
        } else {
            memcpy(*dst as *mut c_void, src as *const c_void, len_size);
        }
    } else {
        if dstCP == CP_UNICODE {
            len = MultiByteToWideChar(srcCP, 0, src, -1, core::ptr::null_mut(), 0);
            *dst = CoTaskMemAlloc((len as usize * core::mem::size_of::<WCHAR>()) as SIZE_T) as LPSTR;
            if (*dst).is_null() {
                hr = STG_E_INSUFFICIENTMEMORY;
            } else {
                MultiByteToWideChar(srcCP, 0, src, -1, *dst as LPWSTR, len);
            }
        } else {
            let mut wideStr: LPCWSTR = core::ptr::null();
            let mut wideStr_tmp: LPWSTR = core::ptr::null_mut();

            if srcCP == CP_UNICODE {
                wideStr = src as LPCWSTR;
            } else {
                len = MultiByteToWideChar(srcCP, 0, src, -1, core::ptr::null_mut(), 0);
                wideStr_tmp = HeapAlloc(
                    GetProcessHeap(),
                    0,
                    (len as usize * core::mem::size_of::<WCHAR>()) as usize,
                ) as LPWSTR;
                if !wideStr_tmp.is_null() {
                    MultiByteToWideChar(srcCP, 0, src, -1, wideStr_tmp, len);
                    wideStr = wideStr_tmp;
                } else {
                    hr = STG_E_INSUFFICIENTMEMORY;
                }
            }
            if SUCCEEDED(hr) {
                len = WideCharToMultiByte(
                    dstCP,
                    0,
                    wideStr,
                    -1,
                    core::ptr::null_mut(),
                    0,
                    core::ptr::null(),
                    core::ptr::null_mut(),
                );
                *dst = CoTaskMemAlloc(len as SIZE_T) as LPSTR;
                if (*dst).is_null() {
                    hr = STG_E_INSUFFICIENTMEMORY;
                } else {
                    let mut defCharUsed: BOOL = 0;

                    if WideCharToMultiByte(
                        dstCP,
                        0,
                        wideStr,
                        -1,
                        *dst,
                        len,
                        core::ptr::null(),
                        core::ptr::addr_of_mut!(defCharUsed),
                    ) == 0
                        || defCharUsed != 0
                    {
                        CoTaskMemFree(*dst as *mut c_void);
                        *dst = core::ptr::null_mut();
                        hr = HRESULT_FROM_WIN32(ERROR_NO_UNICODE_TRANSLATION);
                    }
                }
            }
            HeapFree(GetProcessHeap(), 0, wideStr_tmp as *mut c_void);
        }
    }
    TRACE!(
        b"returning 0x%08x (%s)\n\0".as_ptr() as LPCSTR,
        hr,
        if dstCP == CP_UNICODE { debugstr_w(*dst as LPCWSTR) } else { debugstr_a(*dst) },
    );
    hr
}

unsafe fn PropertyStorage_PropVariantCopy(
    prop: *mut PROPVARIANT,
    propvar: *const PROPVARIANT,
    targetCP: LCID,
    srcCP: LCID,
) -> HRESULT {
    let mut hr: HRESULT = S_OK;

    assert(!prop.is_null());
    assert(!propvar.is_null());
    if (*propvar).vt == VT_LPSTR as VARTYPE {
        hr = PropertyStorage_StringCopy(
            (*propvar).__bindgen_anon_1.pszVal,
            srcCP,
            core::ptr::addr_of_mut!((*prop).__bindgen_anon_1.pszVal),
            targetCP,
        );
        if SUCCEEDED(hr) {
            (*prop).vt = VT_LPSTR as VARTYPE;
        }
    } else if (*propvar).vt == VT_BSTR as VARTYPE {
        // wine-10: by length, so a BSTR with embedded NULs survives (PropVariantCopy
        // routes it through PropSysAllocString, which stops at the first NUL).
        (*prop).__bindgen_anon_1.bstrVal = SysAllocStringLen(
            (*propvar).__bindgen_anon_1.bstrVal,
            SysStringLen((*propvar).__bindgen_anon_1.bstrVal),
        );
        if !(*prop).__bindgen_anon_1.bstrVal.is_null() {
            (*prop).vt = VT_BSTR as VARTYPE;
        } else {
            hr = E_OUTOFMEMORY;
        }
    } else {
        // wine-10: the copy's own result is the result (it was discarded, and a failed
        // copy was then stored as if it had succeeded).
        hr = PropVariantCopy(prop, propvar);
    }
    hr
}

/// Stores the property with id propid and value propvar into this property storage.
/// As a side effect, may change This->format to 1 if the type of propvar is a
/// version 1-only property.
unsafe fn PropertyStorage_StorePropWithId(
    This: *mut PropertyStorage_impl,
    propid: PROPID,
    propvar: *const PROPVARIANT,
    lcid: LCID,
) -> HRESULT {
    let hr: HRESULT;
    let prop: *mut PROPVARIANT = PropertyStorage_FindProperty(This, propid);

    assert(!propvar.is_null());
    if ((*propvar).vt & VT_BYREF as VARTYPE) != 0 || ((*propvar).vt & VT_ARRAY as VARTYPE) != 0 {
        (*This).format = 1;
    }
    match (*propvar).vt as DWORD {
        // VT_DECIMAL | VT_I1 | VT_INT | VT_UINT | VT_VECTOR|VT_I1
        VT_DECIMAL | VT_I1 | VT_INT | VT_UINT | 0x1010 => {
            (*This).format = 1;
        }
        _ => {}
    }
    TRACE!(
        b"Setting 0x%08x to type %d\n\0".as_ptr() as LPCSTR,
        propid,
        (*propvar).vt,
    );
    if !prop.is_null() {
        PropVariantClear(prop);
        hr = PropertyStorage_PropVariantCopy(prop, propvar, (*This).codePage, lcid);
    } else {
        let prop = HeapAlloc(
            GetProcessHeap(),
            HEAP_ZERO_MEMORY,
            core::mem::size_of::<PROPVARIANT>() as usize,
        ) as *mut PROPVARIANT;
        if !prop.is_null() {
            hr = PropertyStorage_PropVariantCopy(prop, propvar, (*This).codePage, lcid);
            if SUCCEEDED(hr) {
                dictionary_insert(
                    (*This).propid_to_prop,
                    UlongToPtr(propid),
                    prop as *mut c_void,
                );
                if propid > (*This).highestProp {
                    (*This).highestProp = propid;
                }
            } else {
                HeapFree(GetProcessHeap(), 0, prop as *mut c_void);
            }
        } else {
            hr = STG_E_INSUFFICIENTMEMORY;
        }
    }
    hr
}

/// Adds the name srcName to the name dictionaries, mapped to property ID id.
unsafe fn PropertyStorage_StoreNameWithId(
    This: *mut PropertyStorage_impl,
    srcName: LPCSTR,
    cp: LCID,
    id: PROPID,
) -> HRESULT {
    let mut name: LPSTR = core::ptr::null_mut();
    let hr: HRESULT;

    assert(!srcName.is_null());

    hr = PropertyStorage_StringCopy(srcName, cp, core::ptr::addr_of_mut!(name), (*This).codePage);
    if SUCCEEDED(hr) {
        if (*This).codePage == CP_UNICODE {
            if lstrlenW(name as LPCWSTR) >= MAX_VERSION_0_PROP_NAME_LENGTH as i32 {
                (*This).format = 1;
            }
        } else {
            if strlen(name) >= MAX_VERSION_0_PROP_NAME_LENGTH as usize {
                (*This).format = 1;
            }
        }
        TRACE!(
            b"Adding prop name %s, propid %d\n\0".as_ptr() as LPCSTR,
            if (*This).codePage == CP_UNICODE {
                debugstr_w(name as LPCWSTR)
            } else {
                debugstr_a(name)
            },
            id,
        );
        dictionary_insert((*This).name_to_propid, name as *const c_void, UlongToPtr(id));
        dictionary_insert((*This).propid_to_name, UlongToPtr(id), name as *mut c_void);
    }
    hr
}

stdmethod! {

unsafe fn IPropertyStorage_fnWriteMultiple(
    iface: *mut IPropertyStorage,
    cpspec: ULONG,
    rgpspec: *const PROPSPEC,
    rgpropvar: *const PROPVARIANT,
    propidNameFirst: PROPID,
) -> HRESULT {
    let This = impl_from_IPropertyStorage(iface);
    let mut hr: HRESULT = S_OK;

    TRACE!(b"(%p, %d, %p, %p)\n\0".as_ptr() as LPCSTR, iface, cpspec, rgpspec, rgpropvar);

    if cpspec != 0 && (rgpspec.is_null() || rgpropvar.is_null()) {
        return E_INVALIDARG;
    }
    if ((*This).grfMode & STGM_READWRITE) == 0 {
        return STG_E_ACCESSDENIED;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));
    (*This).dirty = 1u8;
    (*This).originatorOS =
        MAKELONG!(LOWORD!(GetVersion()), PROPSETHDR_OSVER_KIND_WIN32) as DWORD;

    let mut i: ULONG = 0;
    while i < cpspec {
        if (*rgpspec.add(i as usize)).ulKind == PRSPEC_LPWSTR {
            let prop = PropertyStorage_FindPropertyByName(
                This,
                (*rgpspec.add(i as usize)).__bindgen_anon_1.lpwstr,
            );

            if !prop.is_null() {
                PropVariantCopy(prop, rgpropvar.add(i as usize));
            } else {
                // Note that I don't do the special cases here that I do below,
                // because naming the special PIDs isn't supported.
                if propidNameFirst < PID_FIRST_USABLE || propidNameFirst >= PID_MIN_READONLY {
                    hr = STG_E_INVALIDPARAMETER;
                } else {
                    let nextId: PROPID = max(propidNameFirst, (*This).highestProp + 1);

                    hr = PropertyStorage_StoreNameWithId(
                        This,
                        (*rgpspec.add(i as usize)).__bindgen_anon_1.lpwstr as LPCSTR,
                        CP_UNICODE,
                        nextId,
                    );
                    if SUCCEEDED(hr) {
                        hr = PropertyStorage_StorePropWithId(
                            This,
                            nextId,
                            rgpropvar.add(i as usize),
                            GetACP(),
                        );
                    }
                }
            }
        } else {
            match (*rgpspec.add(i as usize)).__bindgen_anon_1.propid {
                PID_DICTIONARY => {
                    // Can't set the dictionary
                    hr = STG_E_INVALIDPARAMETER;
                }
                PID_CODEPAGE => {
                    // Can only set the code page if nothing else has been set
                    if dictionary_num_entries((*This).propid_to_prop) == 0
                        && (*rgpropvar.add(i as usize)).vt == VT_I2 as VARTYPE
                    {
                        (*This).codePage =
                            (*rgpropvar.add(i as usize)).__bindgen_anon_1.iVal as u16 as UINT;
                        if (*This).codePage == CP_UNICODE {
                            (*This).grfFlags &= !PROPSETFLAG_ANSI;
                        } else {
                            (*This).grfFlags |= PROPSETFLAG_ANSI;
                        }
                    } else {
                        hr = STG_E_INVALIDPARAMETER;
                    }
                }
                PID_LOCALE => {
                    // Can only set the locale if nothing else has been set
                    if dictionary_num_entries((*This).propid_to_prop) == 0
                        && (*rgpropvar.add(i as usize)).vt == VT_I4 as VARTYPE
                    {
                        (*This).locale =
                            (*rgpropvar.add(i as usize)).__bindgen_anon_1.lVal as LCID;
                    } else {
                        hr = STG_E_INVALIDPARAMETER;
                    }
                }
                PID_ILLEGAL => {
                    // silently ignore like MSDN says
                }
                _ => {
                    if (*rgpspec.add(i as usize)).__bindgen_anon_1.propid >= PID_MIN_READONLY {
                        hr = STG_E_INVALIDPARAMETER;
                    } else {
                        hr = PropertyStorage_StorePropWithId(
                            This,
                            (*rgpspec.add(i as usize)).__bindgen_anon_1.propid,
                            rgpropvar.add(i as usize),
                            GetACP(),
                        );
                    }
                }
            }
        }
        i += 1;
    }

    if ((*This).grfFlags & PROPSETFLAG_UNBUFFERED) != 0 {
        IPropertyStorage_Commit(iface, STGC_DEFAULT);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));
    hr
}

unsafe fn IPropertyStorage_fnDeleteMultiple(
    iface: *mut IPropertyStorage,
    cpspec: ULONG,
    rgpspec: *const PROPSPEC,
) -> HRESULT {
    let This = impl_from_IPropertyStorage(iface);
    let mut hr: HRESULT;

    TRACE!(b"(%p, %d, %p)\n\0".as_ptr() as LPCSTR, iface, cpspec, rgpspec);

    if cpspec != 0 && rgpspec.is_null() {
        return E_INVALIDARG;
    }
    if ((*This).grfMode & STGM_READWRITE) == 0 {
        return STG_E_ACCESSDENIED;
    }
    hr = S_OK;
    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));
    (*This).dirty = 1u8;
    for i in 0..cpspec {
        if (*rgpspec.add(i as usize)).ulKind == PRSPEC_LPWSTR {
            let mut propid: *mut c_void = core::ptr::null_mut();

            if dictionary_find(
                (*This).name_to_propid,
                (*rgpspec.add(i as usize)).__bindgen_anon_1.lpwstr as *const c_void,
                core::ptr::addr_of_mut!(propid),
            ) != 0
            {
                dictionary_remove((*This).propid_to_prop, propid);
            }
        } else {
            if (*rgpspec.add(i as usize)).__bindgen_anon_1.propid >= PID_FIRST_USABLE
                && (*rgpspec.add(i as usize)).__bindgen_anon_1.propid < PID_MIN_READONLY
            {
                dictionary_remove(
                    (*This).propid_to_prop,
                    UlongToPtr((*rgpspec.add(i as usize)).__bindgen_anon_1.propid),
                );
            } else {
                hr = STG_E_INVALIDPARAMETER;
            }
        }
    }
    if ((*This).grfFlags & PROPSETFLAG_UNBUFFERED) != 0 {
        IPropertyStorage_Commit(iface, STGC_DEFAULT);
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));
    hr
}

unsafe fn IPropertyStorage_fnReadPropertyNames(
    iface: *mut IPropertyStorage,
    cpropid: ULONG,
    rgpropid: *const PROPID,
    rglpwstrName: *mut LPOLESTR,
) -> HRESULT {
    let This = impl_from_IPropertyStorage(iface);
    let mut hr: HRESULT = S_FALSE;

    TRACE!(
        b"(%p, %d, %p, %p)\n\0".as_ptr() as LPCSTR,
        iface,
        cpropid,
        rgpropid,
        rglpwstrName,
    );

    if cpropid != 0 && (rgpropid.is_null() || rglpwstrName.is_null()) {
        return E_INVALIDARG;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    let mut i: ULONG = 0;
    while i < cpropid && SUCCEEDED(hr) {
        let name = PropertyStorage_FindPropertyNameById(This, *rgpropid.add(i as usize));

        if !name.is_null() {
            let len = lstrlenW(name) as usize;

            hr = S_OK;
            *rglpwstrName.add(i as usize) =
                CoTaskMemAlloc(((len + 1) * core::mem::size_of::<WCHAR>()) as SIZE_T) as LPOLESTR;
            if !(*rglpwstrName.add(i as usize)).is_null() {
                memcpy(
                    *rglpwstrName.add(i as usize) as *mut c_void,
                    name as *const c_void,
                    (len + 1) * core::mem::size_of::<WCHAR>(),
                );
            } else {
                hr = STG_E_INSUFFICIENTMEMORY;
            }
        } else {
            *rglpwstrName.add(i as usize) = core::ptr::null_mut();
        }

        i += 1;
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));
    hr
}

unsafe fn IPropertyStorage_fnWritePropertyNames(
    iface: *mut IPropertyStorage,
    cpropid: ULONG,
    rgpropid: *const PROPID,
    rglpwstrName: *const LPOLESTR,
) -> HRESULT {
    let This = impl_from_IPropertyStorage(iface);
    let mut hr: HRESULT;

    TRACE!(b"(%p, %d, %p, %p)\n\0".as_ptr() as LPCSTR, iface, cpropid, rgpropid, rglpwstrName);

    if cpropid != 0 && (rgpropid.is_null() || rglpwstrName.is_null()) {
        return E_INVALIDARG;
    }
    if ((*This).grfMode & STGM_READWRITE) == 0 {
        return STG_E_ACCESSDENIED;
    }
    hr = S_OK;
    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));
    (*This).dirty = 1u8;
    let mut i: ULONG = 0;
    while SUCCEEDED(hr) && i < cpropid {
        if *rgpropid.add(i as usize) != PID_ILLEGAL {
            hr = PropertyStorage_StoreNameWithId(
                This,
                *rglpwstrName.add(i as usize) as LPCSTR,
                CP_UNICODE,
                *rgpropid.add(i as usize),
            );
        }
        i += 1;
    }
    if ((*This).grfFlags & PROPSETFLAG_UNBUFFERED) != 0 {
        IPropertyStorage_Commit(iface, STGC_DEFAULT);
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));
    hr
}

unsafe fn IPropertyStorage_fnDeletePropertyNames(
    iface: *mut IPropertyStorage,
    cpropid: ULONG,
    rgpropid: *const PROPID,
) -> HRESULT {
    let This = impl_from_IPropertyStorage(iface);
    let hr: HRESULT;

    TRACE!(b"(%p, %d, %p)\n\0".as_ptr() as LPCSTR, iface, cpropid, rgpropid);

    if cpropid != 0 && rgpropid.is_null() {
        return E_INVALIDARG;
    }
    if ((*This).grfMode & STGM_READWRITE) == 0 {
        return STG_E_ACCESSDENIED;
    }
    hr = S_OK;
    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));
    (*This).dirty = 1u8;
    for i in 0..cpropid {
        let mut name: LPWSTR = core::ptr::null_mut();

        if dictionary_find(
            (*This).propid_to_name,
            UlongToPtr(*rgpropid.add(i as usize)),
            core::ptr::addr_of_mut!(name) as *mut *mut c_void,
        ) != 0
        {
            dictionary_remove((*This).propid_to_name, UlongToPtr(*rgpropid.add(i as usize)));
            dictionary_remove((*This).name_to_propid, name as *const c_void);
        }
    }
    if ((*This).grfFlags & PROPSETFLAG_UNBUFFERED) != 0 {
        IPropertyStorage_Commit(iface, STGC_DEFAULT);
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));
    hr
}

unsafe fn IPropertyStorage_fnCommit(
    iface: *mut IPropertyStorage,
    grfCommitFlags: DWORD,
) -> HRESULT {
    let This: *mut PropertyStorage_impl = impl_from_IPropertyStorage(iface);
    let mut hr: HRESULT;

    if ((*This).grfMode & STGM_READWRITE) == 0 {
        return STG_E_ACCESSDENIED;
    }
    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));
    if (*This).dirty != 0 {
        hr = PropertyStorage_WriteToStream(This);
        if hr == S_OK {
            (*This).dirty = 0;
        }
    } else {
        hr = S_OK;
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));
    return hr;
}

unsafe fn IPropertyStorage_fnRevert(iface: *mut IPropertyStorage) -> HRESULT {
    let mut hr: HRESULT;
    let This: *mut PropertyStorage_impl = impl_from_IPropertyStorage(iface);

    TRACE!(b"%p\n\0".as_ptr() as LPCSTR, iface);

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));
    if (*This).dirty != 0 {
        PropertyStorage_DestroyDictionaries(This);
        hr = PropertyStorage_CreateDictionaries(This);
        if SUCCEEDED(hr) {
            hr = PropertyStorage_ReadFromStream(This);
        }
    } else {
        hr = S_OK;
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));
    hr
}

unsafe fn IPropertyStorage_fnEnum(
    iface: *mut IPropertyStorage,
    ppenum: *mut *mut IEnumSTATPROPSTG,
) -> HRESULT {
    let This = impl_from_IPropertyStorage(iface);
    create_EnumSTATPROPSTG(This, ppenum)
}

unsafe fn IPropertyStorage_fnSetTimes(
    _iface: *mut IPropertyStorage,
    _pctime: *const FILETIME,
    _patime: *const FILETIME,
    _pmtime: *const FILETIME,
) -> HRESULT {
    FIXME!(b"\n\0".as_ptr() as LPCSTR);
    E_NOTIMPL
}

unsafe fn IPropertyStorage_fnSetClass(
    iface: *mut IPropertyStorage,
    clsid: *const CLSID,
) -> HRESULT {
    let This = impl_from_IPropertyStorage(iface);

    TRACE!(b"%p, %s\n\0".as_ptr() as LPCSTR, iface, debugstr_guid(clsid));

    if clsid.is_null() {
        return E_INVALIDARG;
    }
    if ((*This).grfMode & STGM_READWRITE) == 0 {
        return STG_E_ACCESSDENIED;
    }
    (*This).clsid = *clsid;
    (*This).dirty = 1u8;
    if ((*This).grfFlags & PROPSETFLAG_UNBUFFERED) != 0 {
        IPropertyStorage_Commit(iface, STGC_DEFAULT);
    }
    S_OK
}

unsafe fn IPropertyStorage_fnStat(
    iface: *mut IPropertyStorage,
    statpsstg: *mut STATPROPSETSTG,
) -> HRESULT {
    let This = impl_from_IPropertyStorage(iface);
    let mut stat: STATSTG = core::mem::zeroed();
    let hr: HRESULT;

    TRACE!(b"%p, %p\n\0".as_ptr() as LPCSTR, iface, statpsstg);

    if statpsstg.is_null() {
        return E_INVALIDARG;
    }

    hr = IStream_Stat((*This).stm, core::ptr::addr_of_mut!(stat), STATFLAG_NONAME);
    if SUCCEEDED(hr) {
        (*statpsstg).fmtid = (*This).fmtid;
        (*statpsstg).clsid = (*This).clsid;
        (*statpsstg).grfFlags = (*This).grfFlags;
        (*statpsstg).mtime = stat.mtime;
        (*statpsstg).ctime = stat.ctime;
        (*statpsstg).atime = stat.atime;
        (*statpsstg).dwOSVersion = (*This).originatorOS;
    }
    hr
}

} // stdmethod!

// ---------------------------------------------------------------------------
// dictionary callbacks — `extern "C"`, the ABI of dictionary.h's comparefunc /
// destroyfunc / enumeratefunc function-pointer typedefs.
// ---------------------------------------------------------------------------

unsafe extern "C" fn PropertyStorage_PropNameCompare(
    a: *const c_void,
    b: *const c_void,
    extra: *mut c_void,
) -> c_int {
    let This = extra as *mut PropertyStorage_impl;

    if (*This).codePage == CP_UNICODE {
        TRACE!(
            b"(%s, %s)\n\0".as_ptr() as LPCSTR,
            debugstr_w(a as LPCWSTR),
            debugstr_w(b as LPCWSTR),
        );
        if (*This).grfFlags & PROPSETFLAG_CASE_SENSITIVE != 0 {
            wcscmp(a as *const u16, b as *const u16)
        } else {
            lstrcmpiW(a as *const u16, b as *const u16)
        }
    } else {
        TRACE!(
            b"(%s, %s)\n\0".as_ptr() as LPCSTR,
            debugstr_a(a as LPCSTR),
            debugstr_a(b as LPCSTR),
        );
        if (*This).grfFlags & PROPSETFLAG_CASE_SENSITIVE != 0 {
            lstrcmpA(a as *const c_char, b as *const c_char)
        } else {
            lstrcmpiA(a as *const c_char, b as *const c_char)
        }
    }
}

unsafe extern "C" fn PropertyStorage_PropNameDestroy(
    k: *mut c_void,
    _d: *mut c_void,
    _extra: *mut c_void,
) {
    CoTaskMemFree(k);
}

unsafe extern "C" fn PropertyStorage_PropCompare(
    a: *const c_void,
    b: *const c_void,
    _extra: *mut c_void,
) -> c_int {
    TRACE!(b"(%d, %d)\n\0".as_ptr() as LPCSTR, PtrToUlong(a), PtrToUlong(b));
    // C: `return PtrToUlong(a) - PtrToUlong(b);` — unsigned wraparound, then the
    // implicit ULONG->int conversion. `wrapping_sub` reproduces it exactly (a plain
    // `-` would panic in a debug build).
    PtrToUlong(a).wrapping_sub(PtrToUlong(b)) as c_int
}

unsafe extern "C" fn PropertyStorage_PropertyDestroy(
    _k: *mut c_void,
    d: *mut c_void,
    _extra: *mut c_void,
) {
    PropVariantClear(d as *mut PROPVARIANT);
    HeapFree(GetProcessHeap(), 0, d);
}

/// stg_prop.c:975 — a no-op on little-endian (`#define PropertyStorage_ByteSwapString(s,l)`);
/// `lendian16toh` is the identity on all three of our LE targets.
unsafe fn PropertyStorage_ByteSwapString(str: LPWSTR, len: usize) {
    for i in 0..len {
        *str.add(i) = lendian16toh(*str.add(i));
    }
}

// ---- wine-10.0 bounded reads (upstream 5f6b295cb90) ----
//
// The old translation read property sets through a bare pointer: the dictionary wrote
// `*ptr.add(cbEntry - 1) = 0` with no bound (a hostile or truncated stream corrupted the
// heap), and every property read could run past the section. wine-10 threads a
// `read_buffer { data, size }` through every read and fails STG_E_READFAULT instead.

/// wine-10 `struct read_buffer`.
#[repr(C)]
struct read_buffer {
    data: *mut BYTE,
    size: usize,
}

/// `((len + align) & ~align)` -- stg_prop.c's ALIGNED_LENGTH.
#[inline]
fn ALIGNED_LENGTH(len: usize, align: usize) -> usize {
    (len.wrapping_add(align)) & !align
}

unsafe fn buffer_test_offset(buffer: *const read_buffer, offset: usize, len: usize) -> HRESULT {
    if len > (*buffer).size || offset > (*buffer).size - len {
        STG_E_READFAULT
    } else {
        S_OK
    }
}

unsafe fn buffer_read_uint64(
    buffer: *const read_buffer,
    offset: usize,
    data: *mut ULARGE_INTEGER,
) -> HRESULT {
    let hr = buffer_test_offset(buffer, offset, core::mem::size_of::<ULARGE_INTEGER>());
    if SUCCEEDED(hr) {
        StorageUtl_ReadULargeInteger((*buffer).data.add(offset), 0, data);
    }
    hr
}

unsafe fn buffer_read_dword(buffer: *const read_buffer, offset: usize, data: *mut DWORD) -> HRESULT {
    let hr = buffer_test_offset(buffer, offset, core::mem::size_of::<DWORD>());
    if SUCCEEDED(hr) {
        StorageUtl_ReadDWord((*buffer).data.add(offset), 0, data);
    }
    hr
}

unsafe fn buffer_read_word(buffer: *const read_buffer, offset: usize, data: *mut WORD) -> HRESULT {
    let hr = buffer_test_offset(buffer, offset, core::mem::size_of::<WORD>());
    if SUCCEEDED(hr) {
        StorageUtl_ReadWord((*buffer).data.add(offset), 0, data);
    }
    hr
}

unsafe fn buffer_read_byte(buffer: *const read_buffer, offset: usize, data: *mut BYTE) -> HRESULT {
    let hr = buffer_test_offset(buffer, offset, core::mem::size_of::<BYTE>());
    if SUCCEEDED(hr) {
        *data = *(*buffer).data.add(offset);
    }
    hr
}

unsafe fn buffer_read_len(
    buffer: *const read_buffer,
    offset: usize,
    dest: *mut c_void,
    len: usize,
) -> HRESULT {
    let hr = buffer_test_offset(buffer, offset, len);
    if SUCCEEDED(hr) {
        core::ptr::copy_nonoverlapping((*buffer).data.add(offset), dest as *mut u8, len);
    }
    hr
}

/// Reads the dictionary from `buffer` at `offset`, interpreting the entries according to
/// This->codePage and This->locale (wine-10.0).
unsafe fn PropertyStorage_ReadDictionary(This: *mut PropertyStorage_impl, buffer: *const read_buffer, mut offset: usize) -> HRESULT {
    let mut numEntries: DWORD = 0;
    let mut i: DWORD;
    let mut hr: HRESULT;

    assert((*This).name_to_propid as usize != 0);
    assert((*This).propid_to_name as usize != 0);

    hr = buffer_read_dword(buffer, offset, &mut numEntries);
    if hr < 0 {
        return hr;
    }

    offset += core::mem::size_of::<DWORD>() as usize;

    i = 0;
    while hr >= 0 && i < numEntries {
        let mut propid: PROPID = 0;
        let mut cbEntry: DWORD = 0;
        let mut ch: WCHAR = 0;

        hr = buffer_read_dword(buffer, offset, &mut propid);
        if hr >= 0 {
            hr = buffer_read_dword(
                buffer,
                offset + core::mem::size_of::<PROPID>() as usize,
                &mut cbEntry,
            );
        }
        if hr < 0 {
            break;
        }

        offset += (core::mem::size_of::<PROPID>() + core::mem::size_of::<DWORD>()) as usize;

        hr = buffer_test_offset(
            buffer,
            offset,
            if (*This).codePage == CP_UNICODE {
                ALIGNED_LENGTH(
                    cbEntry as usize * core::mem::size_of::<WCHAR>() as usize,
                    3,
                ) as usize
            } else {
                cbEntry as usize
            },
        );
        if hr < 0 {
            WARN!(b"Broken name length for entry %ld.\n\0".as_ptr() as PCHAR, i);
            return hr;
        }

        /* Make sure the source string is NULL-terminated */
        if (*This).codePage != CP_UNICODE {
            buffer_read_byte(
                buffer,
                offset + cbEntry as usize - 1,
                core::ptr::addr_of_mut!(ch) as *mut BYTE,
            );
        } else {
            buffer_read_word(
                buffer,
                offset + (cbEntry as usize - 1) * core::mem::size_of::<WCHAR>() as usize,
                core::ptr::addr_of_mut!(ch),
            );
        }

        if ch != 0 {
            WARN!(b"Dictionary entry name %ld is not null-terminated.\n\0".as_ptr() as PCHAR, i);
            return E_FAIL;
        }

        hr = PropertyStorage_StoreNameWithId(This, (*buffer).data.add(offset) as LPCSTR, (*This).codePage, propid);
        /* Unicode entries are padded to DWORD boundaries */
        if (*This).codePage == CP_UNICODE {
            cbEntry = ALIGNED_LENGTH(
                cbEntry as usize * core::mem::size_of::<WCHAR>() as usize,
                3,
            ) as DWORD;
        }

        offset += cbEntry as usize;
        i += 1;
    }

    return hr;
}

/// wine-11.19's IMemoryAllocator calls. `pma` is a C++ object (StgConvertPropertyToVariant's
/// caller hands one in; internal reads use `memory_allocator` below), so its slots use the
/// C++ `this` convention: `__thiscall` on i386 -- `this` in ecx, callee pops -- and the plain C
/// convention everywhere else, where `__thiscall` means nothing. `extern "thiscall"` is stable
/// Rust (1.73), so the i386 slot is called directly; the old naked-asm thunk that bridged a
/// stdcall entry to it existed only because the ABI was once nightly-only.
#[cfg(target_arch = "x86")]
macro_rules! thiscall_fn {
    ($(fn $name:ident ( $($arg:ident : $ty:ty),* ) -> $ret:ty $body:block)*) => {$(
        unsafe extern "thiscall" fn $name($($arg: $ty),*) -> $ret $body
    )*};
}
#[cfg(not(target_arch = "x86"))]
macro_rules! thiscall_fn {
    ($(fn $name:ident ( $($arg:ident : $ty:ty),* ) -> $ret:ty $body:block)*) => {$(
        unsafe extern "C" fn $name($($arg: $ty),*) -> $ret $body
    )*};
}
#[cfg(target_arch = "x86")]
type AllocateSlot = unsafe extern "thiscall" fn(*mut c_void, ULONG) -> *mut c_void;
#[cfg(not(target_arch = "x86"))]
type AllocateSlot = unsafe extern "C" fn(*mut c_void, ULONG) -> *mut c_void;
#[cfg(target_arch = "x86")]
type FreeSlot = unsafe extern "thiscall" fn(*mut c_void, *mut c_void);
#[cfg(not(target_arch = "x86"))]
type FreeSlot = unsafe extern "C" fn(*mut c_void, *mut c_void);

#[repr(C)]
struct MemoryAllocatorVtbl {
    Allocate: AllocateSlot,
    Free: FreeSlot,
}

#[repr(C)]
struct MemoryAllocator {
    vtbl: *const MemoryAllocatorVtbl,
}

// Immutable after initialisation; the pointer is to another `static`.
unsafe impl Sync for MemoryAllocator {}

thiscall_fn! {
    fn memory_allocator_Allocate(_this: *mut c_void, size: ULONG) -> *mut c_void {
        CoTaskMemAlloc(size as SIZE_T)
    }
    fn memory_allocator_Free(_this: *mut c_void, v: *mut c_void) -> () {
        CoTaskMemFree(v)
    }
}

static MEMORY_ALLOCATOR_VTBL: MemoryAllocatorVtbl = MemoryAllocatorVtbl {
    Allocate: memory_allocator_Allocate,
    Free: memory_allocator_Free,
};

/// The C's file-scope `memory_allocator`: what every internal read allocates through.
static memory_allocator: MemoryAllocator = MemoryAllocator { vtbl: &MEMORY_ALLOCATOR_VTBL };

/// `call_IMemoryAllocator_Allocate(this, size)`: vtbl slot 0 of a C++ allocator object.
unsafe fn call_IMemoryAllocator_Allocate(this: *mut c_void, size: ULONG) -> *mut c_void {
    ((*(*(this as *const MemoryAllocator)).vtbl).Allocate)(this, size)
}

/// `call_IMemoryAllocator_Free(this, v)`: vtbl slot 1.
unsafe fn call_IMemoryAllocator_Free(this: *mut c_void, v: *mut c_void) {
    ((*(*(this as *const MemoryAllocator)).vtbl).Free)(this, v)
}

/// wine-10 `propertystorage_read_scalar`: one non-vector value of `(*prop).vt` at `offset`.
unsafe fn propertystorage_read_scalar(prop: *mut PROPVARIANT, buffer: *const read_buffer, offset: *mut usize, codepage: UINT, pma: *mut core::ffi::c_void) -> HRESULT {
    let mut hr: HRESULT = 0;

    assert(((*prop).vt as DWORD & (VT_ARRAY | VT_VECTOR)) == 0);

    'sw: {
        match (*prop).vt as DWORD {
            VT_EMPTY | VT_NULL => {
                hr = S_OK;
            }
            VT_I1 => {
                hr = buffer_read_byte(buffer, *offset, core::ptr::addr_of_mut!((*prop).__bindgen_anon_1.cVal) as *mut BYTE);
                *offset = (*offset).wrapping_add(core::mem::size_of::<BYTE>());
            }
            VT_UI1 => {
                hr = buffer_read_byte(buffer, *offset, core::ptr::addr_of_mut!((*prop).__bindgen_anon_1.bVal));
                *offset = (*offset).wrapping_add(core::mem::size_of::<BYTE>());
            }
            VT_BOOL => {
                hr = buffer_read_word(buffer, *offset, core::ptr::addr_of_mut!((*prop).__bindgen_anon_1.boolVal) as *mut WORD);
                *offset = (*offset).wrapping_add(core::mem::size_of::<WORD>());
            }
            VT_I2 => {
                hr = buffer_read_word(buffer, *offset, core::ptr::addr_of_mut!((*prop).__bindgen_anon_1.iVal) as *mut WORD);
                *offset = (*offset).wrapping_add(core::mem::size_of::<WORD>());
            }
            VT_UI2 => {
                hr = buffer_read_word(buffer, *offset, core::ptr::addr_of_mut!((*prop).__bindgen_anon_1.uiVal));
                *offset = (*offset).wrapping_add(core::mem::size_of::<WORD>());
            }
            VT_INT | VT_I4 => {
                hr = buffer_read_dword(buffer, *offset, core::ptr::addr_of_mut!((*prop).__bindgen_anon_1.lVal) as *mut DWORD);
                *offset = (*offset).wrapping_add(core::mem::size_of::<DWORD>());
            }
            VT_UINT | VT_UI4 => {
                hr = buffer_read_dword(buffer, *offset, core::ptr::addr_of_mut!((*prop).__bindgen_anon_1.ulVal));
                *offset = (*offset).wrapping_add(core::mem::size_of::<DWORD>());
            }
            VT_I8 => {
                hr = buffer_read_uint64(buffer, *offset, core::ptr::addr_of_mut!((*prop).__bindgen_anon_1.hVal) as *mut ULARGE_INTEGER);
                *offset = (*offset).wrapping_add(core::mem::size_of::<UINT64>());
            }
            VT_UI8 => {
                hr = buffer_read_uint64(buffer, *offset, core::ptr::addr_of_mut!((*prop).__bindgen_anon_1.uhVal));
                *offset = (*offset).wrapping_add(core::mem::size_of::<UINT64>());
            }
            VT_R4 => {
                hr = buffer_read_len(buffer, *offset, core::ptr::addr_of_mut!((*prop).__bindgen_anon_1.fltVal) as *mut core::ffi::c_void, core::mem::size_of::<f32>());
                *offset = (*offset).wrapping_add(core::mem::size_of::<f32>());
            }
            VT_R8 => {
                hr = buffer_read_len(buffer, *offset, core::ptr::addr_of_mut!((*prop).__bindgen_anon_1.dblVal) as *mut core::ffi::c_void, core::mem::size_of::<f64>());
                *offset = (*offset).wrapping_add(core::mem::size_of::<f64>());
            }
            VT_LPSTR => {
                let mut count: DWORD = 0;

                hr = buffer_read_dword(buffer, *offset, &mut count);
                if hr < 0 {
                    break 'sw;
                }

                *offset = (*offset).wrapping_add(core::mem::size_of::<DWORD>());

                if codepage == CP_UNICODE && (count as usize) % core::mem::size_of::<WCHAR>() != 0 {
                    WARN!(b"Unicode string has odd number of bytes\n\0".as_ptr() as PCHAR);
                    hr = STG_E_INVALIDHEADER;
                } else {
                    (*prop).__bindgen_anon_1.pszVal = call_IMemoryAllocator_Allocate(pma, count as ULONG) as LPSTR;
                    if !(*prop).__bindgen_anon_1.pszVal.is_null() {
                        hr = buffer_read_len(buffer, *offset, (*prop).__bindgen_anon_1.pszVal as *mut core::ffi::c_void, count as usize);
                        if hr < 0 {
                            break 'sw;
                        }
                        *offset = (*offset).wrapping_add(ALIGNED_LENGTH(count as usize, core::mem::size_of::<DWORD>() - (1 as usize)) as usize);

                        if codepage == CP_UNICODE {
                            *(*prop).__bindgen_anon_1.pszVal.offset(((count as usize) / core::mem::size_of::<WCHAR>()).wrapping_sub(1 as usize) as isize) = 0 as CHAR;
                        } else {
                            *(*prop).__bindgen_anon_1.pszVal.offset((count as usize).wrapping_sub(1 as usize) as isize) = 0 as CHAR;
                        }
                    } else {
                        hr = STG_E_INSUFFICIENTMEMORY;
                    }
                }
            }
            VT_BSTR => {
                let mut count: DWORD = 0;

                hr = buffer_read_dword(buffer, *offset, &mut count);
                if hr < 0 {
                    break 'sw;
                }

                *offset = (*offset).wrapping_add(core::mem::size_of::<DWORD>());

                (*prop).__bindgen_anon_1.bstrVal = core::ptr::null_mut();
                if codepage == CP_UNICODE && (count as usize) % core::mem::size_of::<WCHAR>() != 0 {
                    WARN!(b"Unicode string has odd number of bytes\n\0".as_ptr() as PCHAR);
                    hr = STG_E_INVALIDHEADER;
                } else if count != 0 {
                    // The count includes a terminator, which isn't part of the string's length; zeros
                    // before it are. Windows 11 refuses a string whose last character isn't zero. It
                    // is taken as the terminator here, since sets stored by earlier builds have such.
                    hr = buffer_test_offset(buffer, *offset, count as usize);
                    if hr < 0 {
                        break 'sw;
                    }
                    let stored = (*buffer).data.add(*offset);
                    let chars = if codepage == CP_UNICODE {
                        count / core::mem::size_of::<WCHAR>() as DWORD
                    } else {
                        MultiByteToWideChar(
                            codepage,
                            0,
                            stored as LPCSTR,
                            count as core::ffi::c_int,
                            core::ptr::null_mut(),
                            0,
                        ) as DWORD
                    };
                    if chars == 0 {
                        hr = STG_E_INVALIDHEADER;
                        break 'sw;
                    }

                    // SysAllocStringLen adds room for the terminator, so all of `chars` fit.
                    let string = SysAllocStringLen(core::ptr::null_mut(), chars - 1);
                    if string.is_null() {
                        hr = STG_E_INSUFFICIENTMEMORY;
                        break 'sw;
                    }
                    if codepage == CP_UNICODE {
                        memcpy(
                            string as *mut core::ffi::c_void,
                            stored as *const core::ffi::c_void,
                            count as usize,
                        );
                    } else {
                        MultiByteToWideChar(
                            codepage,
                            0,
                            stored as LPCSTR,
                            count as core::ffi::c_int,
                            string as LPWSTR,
                            chars as core::ffi::c_int,
                        );
                    }
                    *string.add(chars as usize - 1) = 0 as OLECHAR;
                    (*prop).__bindgen_anon_1.bstrVal = string;
                    *offset = (*offset).wrapping_add(ALIGNED_LENGTH(
                        count as usize,
                        core::mem::size_of::<DWORD>() - 1,
                    ));
                }
            }
            VT_BLOB => {
                let mut count: DWORD = 0;

                hr = buffer_read_dword(buffer, *offset, &mut count);
                if hr < 0 {
                    break 'sw;
                }

                *offset = (*offset).wrapping_add(core::mem::size_of::<DWORD>());

                (*prop).__bindgen_anon_1.blob.cbSize = count as ULONG;
                (*prop).__bindgen_anon_1.blob.pBlobData = call_IMemoryAllocator_Allocate(pma, count as ULONG) as *mut BYTE;
                if !(*prop).__bindgen_anon_1.blob.pBlobData.is_null() {
                    hr = buffer_read_len(buffer, *offset, (*prop).__bindgen_anon_1.blob.pBlobData as *mut core::ffi::c_void, count as usize);
                    *offset = (*offset).wrapping_add(count as usize);
                } else {
                    hr = STG_E_INSUFFICIENTMEMORY;
                }
            }
            VT_LPWSTR => {
                let mut count: DWORD = 0;

                hr = buffer_read_dword(buffer, *offset, &mut count);
                if hr < 0 {
                    break 'sw;
                }

                *offset = (*offset).wrapping_add(core::mem::size_of::<DWORD>());

                (*prop).__bindgen_anon_1.pwszVal = call_IMemoryAllocator_Allocate(pma, (count as usize).wrapping_mul(core::mem::size_of::<WCHAR>()) as ULONG) as LPWSTR;
                if !(*prop).__bindgen_anon_1.pwszVal.is_null() {
                    if {
                        hr = buffer_read_len(buffer, *offset, (*prop).__bindgen_anon_1.pwszVal as *mut core::ffi::c_void, (count as usize).wrapping_mul(core::mem::size_of::<WCHAR>()) as usize);
                        hr
                    } >= 0
                    {
                        *offset = (*offset).wrapping_add(ALIGNED_LENGTH((count as usize).wrapping_mul(core::mem::size_of::<WCHAR>()), core::mem::size_of::<DWORD>() - (1 as usize)) as usize);
                        *(*prop).__bindgen_anon_1.pwszVal.offset((count as usize).wrapping_sub(1 as usize) as isize) = 0 as WCHAR;
                        PropertyStorage_ByteSwapString((*prop).__bindgen_anon_1.pwszVal, count as usize);
                    }
                } else {
                    hr = STG_E_INSUFFICIENTMEMORY;
                }
            }
            VT_FILETIME => {
                hr = buffer_read_uint64(buffer, *offset, core::ptr::addr_of_mut!((*prop).__bindgen_anon_1.filetime) as *mut ULARGE_INTEGER);
                *offset = (*offset).wrapping_add(core::mem::size_of::<UINT64>());
            }
            VT_CF => {
                let mut len: DWORD = 0;
                let mut tag: DWORD = 0;

                hr = buffer_read_dword(buffer, *offset, &mut len);
                if hr >= 0 {
                    hr = buffer_read_dword(buffer, (*offset).wrapping_add(core::mem::size_of::<DWORD>()), &mut tag);
                }
                if hr < 0 {
                    break 'sw;
                }

                *offset = (*offset).wrapping_add((2 as usize).wrapping_mul(core::mem::size_of::<DWORD>()));

                if len > 8 {
                    len = len.wrapping_sub(8);
                    (*prop).__bindgen_anon_1.pclipdata = call_IMemoryAllocator_Allocate(pma, core::mem::size_of::<CLIPDATA>() as ULONG) as *mut CLIPDATA;
                    (*(*prop).__bindgen_anon_1.pclipdata).cbSize = len as ULONG;
                    (*(*prop).__bindgen_anon_1.pclipdata).ulClipFmt = tag as LONG;
                    (*(*prop).__bindgen_anon_1.pclipdata).pClipData = call_IMemoryAllocator_Allocate(pma, (len as usize).wrapping_sub(core::mem::size_of::<LONG>()) as ULONG) as *mut BYTE;
                    hr = buffer_read_len(buffer, *offset, (*(*prop).__bindgen_anon_1.pclipdata).pClipData as *mut core::ffi::c_void, (len as usize).wrapping_sub(core::mem::size_of::<LONG>()));
                    *offset = (*offset).wrapping_add(ALIGNED_LENGTH((len as usize).wrapping_sub(core::mem::size_of::<LONG>()), core::mem::size_of::<DWORD>() - (1 as usize)) as usize);
                } else {
                    hr = STG_E_INVALIDPARAMETER;
                }
            }
            VT_CLSID => {
                (*prop).__bindgen_anon_1.puuid = call_IMemoryAllocator_Allocate(pma, core::mem::size_of::<CLSID>() as ULONG) as *mut CLSID;
                if (*prop).__bindgen_anon_1.puuid.is_null() {
                    return STG_E_INSUFFICIENTMEMORY;
                }

                hr = buffer_test_offset(buffer, *offset, core::mem::size_of::<CLSID>());
                if hr >= 0 {
                    StorageUtl_ReadGUID((*buffer).data, *offset as ULONG, (*prop).__bindgen_anon_1.puuid as *mut GUID);
                    *offset = (*offset).wrapping_add(core::mem::size_of::<CLSID>());
                }
            }
            _ => {
                FIXME!(b"unsupported type %d\n\0".as_ptr() as PCHAR, (*prop).vt as core::ffi::c_int);
                hr = STG_E_INVALIDPARAMETER;
            }
        }
    }

    return hr;
}

/// wine-10 `propertystorage_get_elemsize`: the element size of a fixed-size VT_VECTOR.
unsafe fn propertystorage_get_elemsize(prop: *const PROPVARIANT) -> usize {
    // wtypes.idl:773. Not in win_consts; without this the `VT_BSTR_BLOB` arm below was a
    // fresh BINDING that matched every type, so LPSTR/LPWSTR/VARIANT vectors got
    // sizeof(BSTRBLOB) and unknown types never reached the ERR arm.
    const VT_BSTR_BLOB: DWORD = 0x0fff;
    match ((*prop).vt & !(VT_VECTOR as VARTYPE)) as DWORD {
        VT_I1 => return ::core::mem::size_of::<::core::ffi::c_char>() as usize,
        VT_UI1 => return ::core::mem::size_of::<::core::ffi::c_uchar>() as usize,
        VT_I2 => return ::core::mem::size_of::<::core::ffi::c_short>() as usize,
        VT_UI2 => return ::core::mem::size_of::<USHORT>() as usize,
        VT_BOOL => return ::core::mem::size_of::<VARIANT_BOOL>() as usize,
        VT_I4 => return ::core::mem::size_of::<LONG>() as usize,
        VT_UI4 => return ::core::mem::size_of::<ULONG>() as usize,
        VT_R4 => return ::core::mem::size_of::<::core::ffi::c_float>() as usize,
        VT_ERROR => return ::core::mem::size_of::<SCODE>() as usize,
        VT_I8 => return ::core::mem::size_of::<::core::ffi::c_short>() as usize,
        VT_UI8 => return ::core::mem::size_of::<USHORT>() as usize,
        VT_R8 => return ::core::mem::size_of::<::core::ffi::c_double>() as usize,
        VT_CY => return ::core::mem::size_of::<CY>() as usize,
        VT_DATE => return ::core::mem::size_of::<DATE>() as usize,
        VT_FILETIME => return ::core::mem::size_of::<FILETIME>() as usize,
        VT_CLSID => return ::core::mem::size_of::<CLSID>() as usize,
        VT_CF => return ::core::mem::size_of::<CLIPDATA>() as usize,
        VT_BSTR => return ::core::mem::size_of::<BSTR>() as usize,
        VT_BSTR_BLOB => return ::core::mem::size_of::<BSTRBLOB>() as usize,
        VT_LPSTR => return ::core::mem::size_of::<LPSTR>() as usize,
        VT_LPWSTR => return ::core::mem::size_of::<LPWSTR>() as usize,
        VT_VARIANT => return ::core::mem::size_of::<PROPVARIANT>() as usize,
        _ => {
            ERR!(b"Unexpected type %#x.\n\0".as_ptr() as LPCSTR, (*prop).vt as ::core::ffi::c_int);
            return 0 as usize;
        }
    }
}

/// wine-10 `PropertyStorage_ReadProperty`: a type DWORD at `offset`, then the value --
/// a scalar, or a VT_VECTOR of fixed-size scalars (variable-length vectors and VT_ARRAY
/// stay unsupported, as in Wine).
unsafe fn PropertyStorage_ReadProperty(
    prop: *mut PROPVARIANT,
    buffer: *const read_buffer,
    mut offset: usize,
    codepage: UINT,
    pma: *mut core::ffi::c_void,
) -> HRESULT {
    let mut hr: HRESULT = 0;
    let mut vt: DWORD = 0;

    assert(!prop.is_null() as core::ffi::c_int);
    assert(!(*buffer).data.is_null() as core::ffi::c_int);

    hr = buffer_read_dword(buffer, offset, &mut vt);
    if hr < 0 {
        return hr;
    }

    offset += core::mem::size_of::<DWORD>() as usize;
    (*prop).vt = vt as VARTYPE;

    if ((*prop).vt as u32 & VT_VECTOR) != 0 {
        let elemsize: usize = propertystorage_get_elemsize(prop);
        let mut elem: PROPVARIANT = core::mem::zeroed();
        let mut count: DWORD = 0;
        let mut i: DWORD = 0;

        if elemsize == 0 {
            const ERROR_INVALID_DATA: core::ffi::c_ulong = 13; // winerror.h
            return HRESULT_FROM_WIN32(ERROR_INVALID_DATA);
        }
        hr = buffer_read_dword(buffer, offset, &mut count);
        if hr < 0 {
            return hr;
        }
        offset += core::mem::size_of::<DWORD>() as usize;

        let pe = call_IMemoryAllocator_Allocate(
            pma,
            (elemsize * count as usize) as ULONG,
        );
        // The C goes through `prop->cac`, which com-sys's PROPVARIANT union lacks (its bindgen
        // predates propidl.h's `CAC cac`). `caub` is the same {cElems, 1-byte-element pointer}
        // at the same offset, and every use below is byte arithmetic, so it is exact.
        (*prop).__bindgen_anon_1.caub.pElems = pe as _;
        if (*prop).__bindgen_anon_1.caub.pElems.is_null() {
            return STG_E_INSUFFICIENTMEMORY;
        }

        (*prop).__bindgen_anon_1.caub.cElems = count as ULONG;
        elem.vt = ((*prop).vt as u32 & !VT_VECTOR) as VARTYPE;

        i = 0;
        while i < count {
            if (*prop).vt as u32 == (VT_VECTOR | VT_VARIANT) {
                let mut vt: DWORD = 0;
                offset = ALIGNED_LENGTH(
                    offset,
                    (core::mem::size_of::<DWORD>() - 1) as usize,
                ) as usize;
                hr = buffer_read_dword(buffer, offset, &mut vt);
                if hr >= 0 {
                    offset += core::mem::size_of::<DWORD>() as usize;
                    elem.vt = vt as VARTYPE;
                }
            }

            if hr >= 0 {
                hr = propertystorage_read_scalar(&mut elem, buffer, &mut offset, codepage, pma);
            }
            if hr < 0 {
                while i > 0 {
                    if (*prop).vt as u32 == (VT_VECTOR | VT_VARIANT) {
                        memcpy(
                            &mut elem as *mut PROPVARIANT as *mut core::ffi::c_void,
                            (*prop).__bindgen_anon_1.caub.pElems.add(
                                elemsize * ((i - 1) as usize),
                            ) as *const core::ffi::c_void,
                            elemsize,
                        );
                    } else {
                        memcpy(
                            &mut elem.__bindgen_anon_1.lVal as *mut _ as *mut core::ffi::c_void,
                            (*prop).__bindgen_anon_1.caub.pElems.add(
                                elemsize * ((i - 1) as usize),
                            ) as *const core::ffi::c_void,
                            elemsize,
                        );
                    }
                    match elem.vt as DWORD {
                        VT_LPSTR
                        | VT_LPWSTR
                        | VT_CF
                        | VT_CLSID => {
                            call_IMemoryAllocator_Free(
                                pma,
                                elem.__bindgen_anon_1.pwszVal as *mut core::ffi::c_void,
                            );
                        }
                        VT_BSTR => {
                            SysFreeString(elem.__bindgen_anon_1.bstrVal);
                        }
                        _ => {}
                    }
                    i -= 1;
                }

                call_IMemoryAllocator_Free(
                    pma,
                    (*prop).__bindgen_anon_1.caub.pElems as *mut core::ffi::c_void,
                );
                return hr;
            }

            if (*prop).vt as u32 == (VT_VECTOR | VT_VARIANT) {
                memcpy(
                    (*prop).__bindgen_anon_1.caub.pElems.add(elemsize * (i as usize))
                        as *mut core::ffi::c_void,
                    &elem as *const PROPVARIANT as *const core::ffi::c_void,
                    elemsize,
                );
            } else {
                memcpy(
                    (*prop).__bindgen_anon_1.caub.pElems.add(elemsize * (i as usize))
                        as *mut core::ffi::c_void,
                    &elem.__bindgen_anon_1.lVal as *const _ as *const core::ffi::c_void,
                    elemsize,
                );
            }
            i += 1;
        }
    } else if ((*prop).vt as u32 & VT_ARRAY) != 0 {
        hr = STG_E_INVALIDPARAMETER;
    } else {
        hr = propertystorage_read_scalar(prop, buffer, &mut offset, codepage, pma);
    }

    return hr;
}

unsafe fn PropertyStorage_ReadHeaderFromStream(
    stm: *mut IStream,
    hdr: *mut PROPERTYSETHEADER,
) -> HRESULT {
    let mut buf: [u8; core::mem::size_of::<PROPERTYSETHEADER>()] =
        [0; core::mem::size_of::<PROPERTYSETHEADER>()];
    let mut count: ULONG = 0;
    let mut hr: HRESULT;

    assert(!stm.is_null());
    assert(!hdr.is_null());

    hr = IStream_Read(
        stm,
        buf.as_mut_ptr() as *mut c_void,
        core::mem::size_of_val(&buf) as ULONG,
        core::ptr::addr_of_mut!(count),
    );

    if SUCCEEDED(hr) {
        if count != core::mem::size_of_val(&buf) as ULONG {
            WARN!(b"read only %d\n\0".as_ptr() as LPCSTR, count);
            hr = STG_E_INVALIDHEADER;
        } else {
            StorageUtl_ReadWord(
                buf.as_ptr(),
                core::mem::offset_of!(PROPERTYSETHEADER, wByteOrder) as ULONG,
                core::ptr::addr_of_mut!((*hdr).wByteOrder),
            );
            StorageUtl_ReadWord(
                buf.as_ptr(),
                core::mem::offset_of!(PROPERTYSETHEADER, wFormat) as ULONG,
                core::ptr::addr_of_mut!((*hdr).wFormat),
            );
            StorageUtl_ReadDWord(
                buf.as_ptr(),
                core::mem::offset_of!(PROPERTYSETHEADER, dwOSVer) as ULONG,
                core::ptr::addr_of_mut!((*hdr).dwOSVer),
            );
            StorageUtl_ReadGUID(
                buf.as_ptr(),
                core::mem::offset_of!(PROPERTYSETHEADER, clsid) as ULONG,
                core::ptr::addr_of_mut!((*hdr).clsid),
            );
            StorageUtl_ReadDWord(
                buf.as_ptr(),
                core::mem::offset_of!(PROPERTYSETHEADER, reserved) as ULONG,
                core::ptr::addr_of_mut!((*hdr).reserved),
            );
        }
    }

    TRACE!(b"returning 0x%08x\n\0".as_ptr() as LPCSTR, hr);
    hr
}

unsafe fn PropertyStorage_ReadFmtIdOffsetFromStream(
    stm: *mut IStream,
    fmt: *mut FORMATIDOFFSET,
) -> HRESULT {
    let mut buf: [u8; core::mem::size_of::<FORMATIDOFFSET>()] =
        [0; core::mem::size_of::<FORMATIDOFFSET>()];
    let mut count: ULONG = 0;
    let mut hr: HRESULT;

    assert(!stm.is_null());
    assert(!fmt.is_null());

    hr = IStream_Read(
        stm,
        buf.as_mut_ptr() as *mut c_void,
        core::mem::size_of_val(&buf) as ULONG,
        core::ptr::addr_of_mut!(count),
    );

    if SUCCEEDED(hr) {
        if count != core::mem::size_of_val(&buf) as ULONG {
            WARN!(b"read only %d\n\0".as_ptr() as LPCSTR, count);
            hr = STG_E_INVALIDHEADER;
        } else {
            StorageUtl_ReadGUID(
                buf.as_ptr(),
                core::mem::offset_of!(FORMATIDOFFSET, fmtid) as ULONG,
                core::ptr::addr_of_mut!((*fmt).fmtid),
            );
            StorageUtl_ReadDWord(
                buf.as_ptr(),
                core::mem::offset_of!(FORMATIDOFFSET, dwOffset) as ULONG,
                core::ptr::addr_of_mut!((*fmt).dwOffset),
            );
        }
    }

    TRACE!(b"returning 0x%08x\n\0".as_ptr() as LPCSTR, hr);
    hr
}

unsafe fn PropertyStorage_ReadSectionHeaderFromStream(
    stm: *mut IStream,
    hdr: *mut PROPERTYSECTIONHEADER,
) -> HRESULT {
    let mut buf: [u8; core::mem::size_of::<PROPERTYSECTIONHEADER>()] =
        [0; core::mem::size_of::<PROPERTYSECTIONHEADER>()];
    let mut count: ULONG = 0;
    let mut hr: HRESULT;

    assert(!stm.is_null());
    assert(!hdr.is_null());
    hr = IStream_Read(
        stm,
        buf.as_mut_ptr() as *mut c_void,
        core::mem::size_of_val(&buf) as ULONG,
        core::ptr::addr_of_mut!(count),
    );
    if SUCCEEDED(hr) {
        if count != core::mem::size_of_val(&buf) as ULONG {
            WARN!(b"read only %d\n\0".as_ptr() as LPCSTR, count);
            hr = STG_E_INVALIDHEADER;
        } else {
            StorageUtl_ReadDWord(
                buf.as_ptr(),
                core::mem::offset_of!(PROPERTYSECTIONHEADER, cbSection) as ULONG,
                core::ptr::addr_of_mut!((*hdr).cbSection),
            );
            StorageUtl_ReadDWord(
                buf.as_ptr(),
                core::mem::offset_of!(PROPERTYSECTIONHEADER, cProperties) as ULONG,
                core::ptr::addr_of_mut!((*hdr).cProperties),
            );
        }
    }
    TRACE!(b"returning 0x%08x\n\0".as_ptr() as LPCSTR, hr);
    hr
}

unsafe fn PropertyStorage_ReadFromStream(This: *mut PropertyStorage_impl) -> HRESULT {
    let mut read_buffer: read_buffer = core::mem::zeroed();
    let mut hdr: PROPERTYSETHEADER = core::mem::zeroed();
    let mut fmtOffset: FORMATIDOFFSET = core::mem::zeroed();
    let mut sectionHdr: PROPERTYSECTIONHEADER = core::mem::zeroed();
    let mut seek: LARGE_INTEGER = core::mem::zeroed();
    let mut i: ULONG = 0;
    let mut stat: STATSTG = core::mem::zeroed();
    let mut hr: HRESULT = 0;
    let mut buf: *mut BYTE = core::ptr::null_mut();
    let mut count: ULONG = 0;
    let mut dictOffset: DWORD = 0;

    'end: {
        (*This).dirty = 0;
        (*This).highestProp = 0;
        hr = IStream_Stat((*This).stm, &raw mut stat, STATFLAG_NONAME);
        if hr < 0 {
            break 'end;
        }
        if stat.cbSize.__bindgen_anon_1.HighPart != 0 {
            WARN!(b"stream too big\n\0".as_ptr() as PCHAR);
            hr = STG_E_INVALIDHEADER;
            break 'end;
        }
        if stat.cbSize.__bindgen_anon_1.LowPart == 0 {
            hr = S_OK;
            break 'end;
        } else if (stat.cbSize.__bindgen_anon_1.LowPart as usize)
            < core::mem::size_of::<PROPERTYSETHEADER>()
                + core::mem::size_of::<FORMATIDOFFSET>()
        {
            WARN!(b"stream too small\n\0".as_ptr() as PCHAR);
            hr = STG_E_INVALIDHEADER;
            break 'end;
        }
        seek.QuadPart = 0;
        hr = IStream_Seek(
            (*This).stm,
            seek,
            STREAM_SEEK_SET,
            core::ptr::null_mut(),
        );
        if hr < 0 {
            break 'end;
        }
        hr = PropertyStorage_ReadHeaderFromStream((*This).stm, &raw mut hdr);
        if hdr.wByteOrder != PROPSETHDR_BYTEORDER_MAGIC || hdr.reserved < 1 {
            WARN!(b"bad magic in prop set header\n\0".as_ptr() as PCHAR);
            hr = STG_E_INVALIDHEADER;
            break 'end;
        }
        if hdr.wFormat != 0 && hdr.wFormat != 1 {
            WARN!(
                b"bad format version %d\n\0".as_ptr() as PCHAR,
                hdr.wFormat as core::ffi::c_int,
            );
            hr = STG_E_INVALIDHEADER;
            break 'end;
        }
        (*This).format = hdr.wFormat;
        (*This).clsid = hdr.clsid;
        (*This).originatorOS = hdr.dwOSVer;
        if PROPSETHDR_OSVER_KIND(hdr.dwOSVer) == PROPSETHDR_OSVER_KIND_MAC {
            WARN!(b"File comes from a Mac, strings will probably be screwed up\n\0".as_ptr() as PCHAR);
        }
        hr = PropertyStorage_ReadFmtIdOffsetFromStream((*This).stm, &raw mut fmtOffset);
        if hr < 0 {
            break 'end;
        }
        if fmtOffset.dwOffset > stat.cbSize.__bindgen_anon_1.LowPart {
            WARN!(
                b"invalid offset %ld (stream length is %ld)\n\0".as_ptr() as PCHAR,
                fmtOffset.dwOffset,
                stat.cbSize.__bindgen_anon_1.LowPart,
            );
            hr = STG_E_INVALIDHEADER;
            break 'end;
        }
        seek.QuadPart = fmtOffset.dwOffset as i64;
        hr = IStream_Seek(
            (*This).stm,
            seek,
            STREAM_SEEK_SET,
            core::ptr::null_mut(),
        );
        if hr < 0 {
            break 'end;
        }
        /* wackiness alert: if the format ID is FMTID_DocSummaryInformation, there
         * follows not one, but two sections.  The first contains the standard properties
         * for the document summary information, and the second consists of user-defined
         * properties.  This is the only case in which multiple sections are
         * allowed.
         * Reading the second stream isn't implemented yet.
         */
        hr = PropertyStorage_ReadSectionHeaderFromStream((*This).stm, &raw mut sectionHdr);
        if hr < 0 {
            break 'end;
        }
        /* The section size includes the section header, so check it */
        if (sectionHdr.cbSection as usize) < core::mem::size_of::<PROPERTYSECTIONHEADER>() {
            WARN!(
                b"section header too small, got %ld\n\0".as_ptr() as PCHAR,
                sectionHdr.cbSection,
            );
            hr = STG_E_INVALIDHEADER;
            break 'end;
        }
        buf = HeapAlloc(
            GetProcessHeap(),
            0,
            sectionHdr.cbSection as usize - core::mem::size_of::<PROPERTYSECTIONHEADER>(),
        ) as *mut BYTE;
        if buf.is_null() {
            hr = STG_E_INSUFFICIENTMEMORY;
            break 'end;
        }
        read_buffer.data = buf;
        read_buffer.size =
            (sectionHdr.cbSection as usize - core::mem::size_of::<PROPERTYSECTIONHEADER>()) as usize;

        hr = IStream_Read(
            (*This).stm,
            read_buffer.data as *mut core::ffi::c_void,
            read_buffer.size as ULONG,
            &raw mut count,
        );
        if hr < 0 {
            break 'end;
        }

        i = 0;
        while hr >= 0 && i < sectionHdr.cProperties {
            let idOffset: *mut PROPERTYIDOFFSET = read_buffer
                .data
                .add(i as usize * core::mem::size_of::<PROPERTYIDOFFSET>())
                as *mut PROPERTYIDOFFSET;

            if ((*idOffset).dwOffset as usize) < core::mem::size_of::<PROPERTYSECTIONHEADER>()
                || ((*idOffset).dwOffset as usize)
                    > (sectionHdr.cbSection as usize).wrapping_sub(core::mem::size_of::<DWORD>())
            {
                hr = STG_E_INVALIDPOINTER;
            } else {
                if (*idOffset).propid >= PID_FIRST_USABLE
                    && (*idOffset).propid < PID_MIN_READONLY
                    && (*idOffset).propid > (*This).highestProp
                {
                    (*This).highestProp = (*idOffset).propid;
                }
                if (*idOffset).propid == PID_DICTIONARY {
                    /* Don't read the dictionary yet, its entries depend on the
                     * code page.  Just store the offset so we know to read it
                     * later.
                     */
                    dictOffset = (*idOffset).dwOffset;
                } else {
                    let mut prop: PROPVARIANT = core::mem::zeroed();

                    PropVariantInit(&raw mut prop);
                    if PropertyStorage_ReadProperty(
                        &raw mut prop,
                        &raw mut read_buffer,
                        ((*idOffset).dwOffset as usize)
                            .wrapping_sub(core::mem::size_of::<PROPERTYSECTIONHEADER>()),
                        (*This).codePage,
                        &raw const memory_allocator as *mut core::ffi::c_void,
                    ) >= 0
                    {
                        match (*idOffset).propid {
                            PID_CODEPAGE => {
                                if prop.vt as DWORD == VT_I2 {
                                    (*This).codePage = prop.__bindgen_anon_1.iVal as u16 as UINT;
                                }
                            }
                            PID_LOCALE => {
                                if prop.vt as DWORD == VT_I4 {
                                    (*This).locale = prop.__bindgen_anon_1.lVal as LCID;
                                }
                            }
                            PID_BEHAVIOR => {
                                if prop.vt as DWORD == VT_I4
                                    && prop.__bindgen_anon_1.lVal != 0
                                {
                                    (*This).grfFlags |= PROPSETFLAG_CASE_SENSITIVE;
                                }
                                /* The format should already be 1, but just in case */
                                (*This).format = 1;
                            }
                            _ => {
                                hr = PropertyStorage_StorePropWithId(
                                    This,
                                    (*idOffset).propid as PROPID,
                                    &raw mut prop,
                                    (*This).codePage,
                                );
                            }
                        }
                    }
                    PropVariantClear(&raw mut prop);
                }
            }
            i = i.wrapping_add(1);
        }
        if (*This).codePage == 0 {
            /* default to Unicode unless told not to, as specified on msdn */
            if ((*This).grfFlags & PROPSETFLAG_ANSI) != 0 {
                (*This).codePage = GetACP();
            } else {
                (*This).codePage = CP_UNICODE;
            }
        }
        if (*This).locale == 0 {
            (*This).locale = LOCALE_SYSTEM_DEFAULT;
        }
        if dictOffset != 0 {
            hr = PropertyStorage_ReadDictionary(
                This,
                &raw mut read_buffer,
                (dictOffset as usize)
                    .wrapping_sub(core::mem::size_of::<PROPERTYSECTIONHEADER>()),
            );
        }
    }

    HeapFree(
        GetProcessHeap(),
        0,
        buf as *mut core::ffi::c_void,
    );
    if hr < 0 {
        dictionary_destroy((*This).name_to_propid);
        (*This).name_to_propid = core::ptr::null_mut();
        dictionary_destroy((*This).propid_to_name);
        (*This).propid_to_name = core::ptr::null_mut();
        dictionary_destroy((*This).propid_to_prop);
        (*This).propid_to_prop = core::ptr::null_mut();
    }
    return hr;
}

unsafe fn PropertyStorage_MakeHeader(
    This: *mut PropertyStorage_impl,
    hdr: *mut PROPERTYSETHEADER,
) {
    assert(!hdr.is_null());
    StorageUtl_WriteWord(
        core::ptr::addr_of_mut!((*hdr).wByteOrder) as LPBYTE,
        0,
        PROPSETHDR_BYTEORDER_MAGIC,
    );
    StorageUtl_WriteWord(
        core::ptr::addr_of_mut!((*hdr).wFormat) as LPBYTE,
        0,
        (*This).format,
    );
    StorageUtl_WriteDWord(
        core::ptr::addr_of_mut!((*hdr).dwOSVer) as LPBYTE,
        0,
        (*This).originatorOS,
    );
    StorageUtl_WriteGUID(
        core::ptr::addr_of_mut!((*hdr).clsid) as LPBYTE,
        0,
        core::ptr::addr_of!((*This).clsid),
    );
    StorageUtl_WriteDWord(
        core::ptr::addr_of_mut!((*hdr).reserved) as LPBYTE,
        0,
        1,
    );
}

unsafe fn PropertyStorage_MakeFmtIdOffset(
    This: *mut PropertyStorage_impl,
    fmtOffset: *mut FORMATIDOFFSET,
) {
    assert(!fmtOffset.is_null());
    StorageUtl_WriteGUID(
        fmtOffset as LPBYTE,
        0,
        core::ptr::addr_of!((*This).fmtid),
    );
    StorageUtl_WriteDWord(
        fmtOffset as LPBYTE,
        core::mem::offset_of!(FORMATIDOFFSET, dwOffset) as ULONG,
        (core::mem::size_of::<PROPERTYSETHEADER>() + core::mem::size_of::<FORMATIDOFFSET>())
            as DWORD,
    );
}

unsafe fn PropertyStorage_MakeSectionHdr(
    cbSection: DWORD,
    numProps: DWORD,
    hdr: *mut PROPERTYSECTIONHEADER,
) {
    assert(!hdr.is_null());
    StorageUtl_WriteDWord(hdr as LPBYTE, 0, cbSection);
    StorageUtl_WriteDWord(
        hdr as LPBYTE,
        core::mem::offset_of!(PROPERTYSECTIONHEADER, cProperties) as ULONG,
        numProps,
    );
}

unsafe fn PropertyStorage_MakePropertyIdOffset(
    propid: DWORD,
    dwOffset: DWORD,
    propIdOffset: *mut PROPERTYIDOFFSET,
) {
    assert(!propIdOffset.is_null());
    StorageUtl_WriteDWord(propIdOffset as LPBYTE, 0, propid);
    StorageUtl_WriteDWord(
        propIdOffset as LPBYTE,
        core::mem::offset_of!(PROPERTYIDOFFSET, dwOffset) as ULONG,
        dwOffset,
    );
}

unsafe fn PropertyStorage_WriteWStringToStream(
    stm: *mut IStream,
    str: LPCWSTR,
    len: DWORD,
    written: *mut DWORD,
) -> HRESULT {
    // Little-endian only (all three targets): the C's `#else` arm.
    IStream_Write(stm, str as *const c_void, len, written)
}

unsafe extern "C" fn PropertyStorage_DictionaryWriter(
    key: *const c_void,
    value: *const c_void,
    extra: *mut c_void,
    closure: *mut c_void,
) -> BOOL {
    let This: *mut PropertyStorage_impl = extra as *mut PropertyStorage_impl;
    let c: *mut DictionaryClosure = closure as *mut DictionaryClosure;
    let mut propid: DWORD = 0;
    let mut keyLen: DWORD = 0;
    let mut count: ULONG = 0;
    assert(!key.is_null());
    assert(!closure.is_null());
    StorageUtl_WriteDWord(&mut propid as *mut DWORD as *mut u8, 0, PtrToUlong(value) as DWORD);
    (*c).hr = IStream_Write((*This).stm, &mut propid as *mut DWORD as *const core::ffi::c_void, core::mem::size_of::<DWORD>() as ULONG, &mut count);
    'end: {
        if (*c).hr < 0 {
            break 'end;
        }
        (*c).bytesWritten = (*c).bytesWritten.wrapping_add(core::mem::size_of::<DWORD>() as DWORD);
        if (*This).codePage == CP_UNICODE {
            let mut pad: DWORD = 0;
            let mut pad_len: DWORD = 0;
            StorageUtl_WriteDWord(&mut keyLen as *mut DWORD as *mut u8, 0, (lstrlenW(key as LPCWSTR) + 1) as DWORD);
            (*c).hr = IStream_Write((*This).stm, &mut keyLen as *mut DWORD as *const core::ffi::c_void, core::mem::size_of::<DWORD>() as ULONG, &mut count);
            if (*c).hr < 0 {
                break 'end;
            }
            (*c).bytesWritten = (*c).bytesWritten.wrapping_add(core::mem::size_of::<DWORD>() as DWORD);
            (*c).hr = PropertyStorage_WriteWStringToStream((*This).stm, key as LPCWSTR, keyLen, &mut count);
            if (*c).hr < 0 {
                break 'end;
            }
            keyLen = keyLen.wrapping_mul(core::mem::size_of::<WCHAR>() as DWORD);
            (*c).bytesWritten = (*c).bytesWritten.wrapping_add(keyLen);
            if keyLen & 3 != 0 {
                pad_len = (core::mem::size_of::<DWORD>() as DWORD).wrapping_sub(keyLen & 3);
                (*c).hr = IStream_Write((*This).stm, &mut pad as *mut DWORD as *const core::ffi::c_void, pad_len as ULONG, &mut count);
                if (*c).hr < 0 {
                    break 'end;
                }
                (*c).bytesWritten = (*c).bytesWritten.wrapping_add(pad_len);
            }
        } else {
            StorageUtl_WriteDWord(&mut keyLen as *mut DWORD as *mut u8, 0, (strlen(key as *const core::ffi::c_char).wrapping_add(1 as usize)) as DWORD);
            (*c).hr = IStream_Write((*This).stm, &mut keyLen as *mut DWORD as *const core::ffi::c_void, core::mem::size_of::<DWORD>() as ULONG, &mut count);
            if (*c).hr < 0 {
                break 'end;
            }
            (*c).bytesWritten = (*c).bytesWritten.wrapping_add(core::mem::size_of::<DWORD>() as DWORD);
            (*c).hr = IStream_Write((*This).stm, key, keyLen, &mut count);
            if (*c).hr < 0 {
                break 'end;
            }
            (*c).bytesWritten = (*c).bytesWritten.wrapping_add(keyLen);
        }
    }
    return ((*c).hr >= 0) as BOOL;
}

/// Writes the dictionary to the stream.  Assumes without checking that the dictionary
/// isn't empty.
unsafe fn PropertyStorage_WriteDictionaryToStream(
    This: *mut PropertyStorage_impl,
    sectionOffset: *mut DWORD,
) -> HRESULT {
    let mut hr: HRESULT;
    let mut seek: LARGE_INTEGER = core::mem::zeroed();
    let mut propIdOffset: PROPERTYIDOFFSET = core::mem::zeroed();
    let mut count: ULONG = 0;
    let mut dwTemp: DWORD = 0;
    let mut closure: DictionaryClosure = core::mem::zeroed();

    assert(!sectionOffset.is_null());

    // The dictionary's always the first property written, so seek to its spot.
    seek.QuadPart =
        (SECTIONHEADER_OFFSET + core::mem::size_of::<PROPERTYSECTIONHEADER>()) as LONGLONG;
    hr = IStream_Seek((*This).stm, seek, STREAM_SEEK_SET, core::ptr::null_mut());
    if FAILED(hr) {
        return hr;
    }

    PropertyStorage_MakePropertyIdOffset(
        PID_DICTIONARY,
        *sectionOffset,
        core::ptr::addr_of_mut!(propIdOffset),
    );
    hr = IStream_Write(
        (*This).stm,
        core::ptr::addr_of!(propIdOffset) as *const c_void,
        core::mem::size_of::<PROPERTYIDOFFSET>() as ULONG,
        core::ptr::addr_of_mut!(count),
    );
    if FAILED(hr) {
        return hr;
    }

    seek.QuadPart = (SECTIONHEADER_OFFSET as u64 + *sectionOffset as u64) as LONGLONG;
    hr = IStream_Seek((*This).stm, seek, STREAM_SEEK_SET, core::ptr::null_mut());
    if FAILED(hr) {
        return hr;
    }

    StorageUtl_WriteDWord(
        core::ptr::addr_of_mut!(dwTemp) as LPBYTE,
        0,
        dictionary_num_entries((*This).name_to_propid),
    );
    hr = IStream_Write(
        (*This).stm,
        core::ptr::addr_of!(dwTemp) as *const c_void,
        core::mem::size_of::<DWORD>() as ULONG,
        core::ptr::addr_of_mut!(count),
    );
    if FAILED(hr) {
        return hr;
    }
    *sectionOffset = (*sectionOffset).wrapping_add(core::mem::size_of::<DWORD>() as DWORD);

    closure.hr = S_OK;
    closure.bytesWritten = 0;
    dictionary_enumerate(
        (*This).name_to_propid,
        Some(PropertyStorage_DictionaryWriter),
        core::ptr::addr_of_mut!(closure) as *mut c_void,
    );
    hr = closure.hr;
    if FAILED(hr) {
        return hr;
    }
    *sectionOffset = (*sectionOffset).wrapping_add(closure.bytesWritten);
    if closure.bytesWritten % core::mem::size_of::<DWORD>() as DWORD != 0 {
        let padding: DWORD = (core::mem::size_of::<DWORD>() as DWORD)
            .wrapping_sub(closure.bytesWritten % core::mem::size_of::<DWORD>() as DWORD);
        TRACE!(b"adding %d bytes of padding\n\0".as_ptr() as LPCSTR, padding);
        hr = WritePadding((*This).stm, padding);
        *sectionOffset = (*sectionOffset).wrapping_add(padding);
    }

    hr
}

/// The up to three bytes behind a value that isn't a multiple of 4 long are zeros in the stream,
/// behind the last value too, as Windows stores them.
unsafe fn WritePadding(stm: *mut IStream, size: DWORD) -> HRESULT {
    let zeros = [0u8; 4];
    let mut count: ULONG = 0;
    IStream_Write(
        stm,
        zeros.as_ptr().cast(),
        size.min(4) as ULONG,
        &raw mut count,
    )
}

unsafe fn PropertyStorage_WritePropertyToStream(
    This: *mut PropertyStorage_impl,
    propNum: DWORD,
    propid: DWORD,
    var: *const PROPVARIANT,
    sectionOffset: *mut DWORD,
) -> HRESULT {
    let mut len: DWORD = 0;
    let mut dwType: DWORD = 0;
    let mut dwTemp: DWORD = 0;
    let mut bytesWritten: DWORD = 0;
    let mut hr: HRESULT = 0;
    let mut seek: LARGE_INTEGER = core::mem::zeroed();
    let mut propIdOffset: PROPERTYIDOFFSET = core::mem::zeroed();
    let mut ularge: ULARGE_INTEGER = core::mem::zeroed();
    let mut count: ULONG = 0;

    assert((!var.is_null()) as ::core::ffi::c_int);
    assert((!sectionOffset.is_null()) as ::core::ffi::c_int);

    TRACE!(b"%p, %ld, %#lx, %d, %ld.\n\0".as_ptr() as LPCSTR, This, propNum, propid, (*var).vt as ::core::ffi::c_int, *sectionOffset);

    'end: {
        seek.QuadPart = ((SECTIONHEADER_OFFSET as usize)
            .wrapping_add(::core::mem::size_of::<PROPERTYSECTIONHEADER>())
            .wrapping_add(
                (propNum as usize).wrapping_mul(::core::mem::size_of::<PROPERTYIDOFFSET>()),
            )) as LONGLONG;
        hr = IStream_Seek(
            (*This).stm,
            seek,
            STREAM_SEEK_SET as DWORD,
            core::ptr::null_mut::<ULARGE_INTEGER>(),
        );
        if hr < (0 as HRESULT) {
            break 'end;
        }
        PropertyStorage_MakePropertyIdOffset(propid, *sectionOffset, &raw mut propIdOffset);
        hr = IStream_Write(
            (*This).stm,
            &raw mut propIdOffset as *const ::core::ffi::c_void,
            ::core::mem::size_of::<PROPERTYIDOFFSET>() as ULONG,
            &raw mut count,
        );
        if hr < (0 as HRESULT) {
            break 'end;
        }

        seek.QuadPart = (SECTIONHEADER_OFFSET as usize).wrapping_add(*sectionOffset as usize)
            as LONGLONG;
        hr = IStream_Seek(
            (*This).stm,
            seek,
            STREAM_SEEK_SET as DWORD,
            core::ptr::null_mut::<ULARGE_INTEGER>(),
        );
        if hr < (0 as HRESULT) {
            break 'end;
        }
        StorageUtl_WriteDWord(
            &raw mut dwType as *mut u8,
            0 as ULONG,
            (*var).vt as DWORD,
        );
        hr = IStream_Write(
            (*This).stm,
            &raw mut dwType as *const ::core::ffi::c_void,
            ::core::mem::size_of::<DWORD>() as ULONG,
            &raw mut count,
        );
        if hr < (0 as HRESULT) {
            break 'end;
        }
        *sectionOffset =
            (*sectionOffset).wrapping_add(::core::mem::size_of::<DWORD>() as DWORD);

        match (*var).vt as DWORD {
            VT_EMPTY | VT_NULL => {
                bytesWritten = 0 as DWORD;
            }
            VT_I1 | VT_UI1 => {
                hr = IStream_Write(
                    (*This).stm,
                    &raw const (*var).__bindgen_anon_1.cVal as *const ::core::ffi::c_void,
                    ::core::mem::size_of::<::core::ffi::c_char>() as ULONG,
                    &raw mut count,
                );
                bytesWritten = count as DWORD;
            }
            VT_I2 | VT_UI2 => {
                let mut wTemp: WORD = 0;
                StorageUtl_WriteWord(
                    &raw mut wTemp as *mut u8,
                    0 as ULONG,
                    (*var).__bindgen_anon_1.iVal as WORD,
                );
                hr = IStream_Write(
                    (*This).stm,
                    &raw mut wTemp as *const ::core::ffi::c_void,
                    ::core::mem::size_of::<WORD>() as ULONG,
                    &raw mut count,
                );
                bytesWritten = count as DWORD;
            }
            VT_I4 | VT_UI4 => {
                StorageUtl_WriteDWord(
                    &raw mut dwTemp as *mut u8,
                    0 as ULONG,
                    (*var).__bindgen_anon_1.lVal as DWORD,
                );
                hr = IStream_Write(
                    (*This).stm,
                    &raw mut dwTemp as *const ::core::ffi::c_void,
                    ::core::mem::size_of::<DWORD>() as ULONG,
                    &raw mut count,
                );
                bytesWritten = count as DWORD;
            }
            VT_I8 | VT_UI8 => {
                StorageUtl_WriteULargeInteger(
                    &raw mut ularge as *mut u8,
                    0 as ULONG,
                    &raw const (*var).__bindgen_anon_1.uhVal,
                );
                hr = IStream_Write(
                    (*This).stm,
                    &raw mut ularge as *const ::core::ffi::c_void,
                    ::core::mem::size_of::<ULARGE_INTEGER>() as ULONG,
                    &raw mut bytesWritten,
                );
            }
            VT_R8 => {
                hr = IStream_Write(
                    (*This).stm,
                    &raw const (*var).__bindgen_anon_1.dblVal as *const ::core::ffi::c_void,
                    ::core::mem::size_of::<::core::ffi::c_double>() as ULONG,
                    &raw mut count,
                );
                bytesWritten = count as DWORD;
            }
            VT_LPSTR => {
                if (*This).codePage == CP_UNICODE as UINT {
                    len = ((lstrlenW(
                        (*var).__bindgen_anon_1.pwszVal as LPCWSTR,
                    ) + 1 as ::core::ffi::c_int)
                        as usize)
                        .wrapping_mul(::core::mem::size_of::<WCHAR>())
                        as DWORD;
                } else {
                    len = (lstrlenA((*var).__bindgen_anon_1.pszVal as LPCSTR)
                        + 1 as ::core::ffi::c_int)
                        as DWORD;
                }
                StorageUtl_WriteDWord(
                    &raw mut dwTemp as *mut u8,
                    0 as ULONG,
                    len,
                );
                hr = IStream_Write(
                    (*This).stm,
                    &raw mut dwTemp as *const ::core::ffi::c_void,
                    ::core::mem::size_of::<DWORD>() as ULONG,
                    &raw mut count,
                );
                if hr < (0 as HRESULT) {
                    break 'end;
                }
                hr = IStream_Write(
                    (*This).stm,
                    (*var).__bindgen_anon_1.pszVal as *const ::core::ffi::c_void,
                    len as ULONG,
                    &raw mut count,
                );
                bytesWritten = (count as usize).wrapping_add(::core::mem::size_of::<DWORD>())
                    as DWORD;
            }
            VT_BSTR => {
                if (*This).codePage == CP_UNICODE as UINT {
                    len = (SysStringByteLen((*var).__bindgen_anon_1.bstrVal) as usize)
                        .wrapping_add(::core::mem::size_of::<WCHAR>())
                        as DWORD;
                    StorageUtl_WriteDWord(
                        &raw mut dwTemp as *mut u8,
                        0 as ULONG,
                        len,
                    );
                    hr = IStream_Write(
                        (*This).stm,
                        &raw mut dwTemp as *const ::core::ffi::c_void,
                        ::core::mem::size_of::<DWORD>() as ULONG,
                        &raw mut count,
                    );
                    if hr >= (0 as HRESULT) {
                        hr = IStream_Write(
                            (*This).stm,
                            (*var).__bindgen_anon_1.bstrVal as *const ::core::ffi::c_void,
                            len as ULONG,
                            &raw mut count,
                        );
                    }
                } else {
                    let mut str: *mut ::core::ffi::c_char = core::ptr::null_mut();

                    len = WideCharToMultiByte(
                        (*This).codePage,
                        0 as DWORD,
                        (*var).__bindgen_anon_1.bstrVal as LPCWSTR,
                        (SysStringLen((*var).__bindgen_anon_1.bstrVal)
                            + 1 as UINT)
                            as ::core::ffi::c_int,
                        core::ptr::null_mut::<CHAR>(),
                        0 as ::core::ffi::c_int,
                        core::ptr::null::<CHAR>(),
                        core::ptr::null_mut::<BOOL>(),
                    ) as DWORD;

                    // C: malloc, freed below. Zeroed: len counts the terminator, which the
                    // conversion below, of SysStringLen characters, does not write.
                    str = HeapAlloc(GetProcessHeap(), HEAP_ZERO_MEMORY, len as usize) as *mut ::core::ffi::c_char;
                    if str.is_null() {
                        hr = E_OUTOFMEMORY as HRESULT;
                        break 'end;
                    }

                    WideCharToMultiByte(
                        (*This).codePage,
                        0 as DWORD,
                        (*var).__bindgen_anon_1.bstrVal as LPCWSTR,
                        SysStringLen((*var).__bindgen_anon_1.bstrVal) as ::core::ffi::c_int,
                        str as LPSTR,
                        len as ::core::ffi::c_int,
                        core::ptr::null::<CHAR>(),
                        core::ptr::null_mut::<BOOL>(),
                    );
                    StorageUtl_WriteDWord(
                        &raw mut dwTemp as *mut u8,
                        0 as ULONG,
                        len,
                    );
                    hr = IStream_Write(
                        (*This).stm,
                        &raw mut dwTemp as *const ::core::ffi::c_void,
                        ::core::mem::size_of::<DWORD>() as ULONG,
                        &raw mut count,
                    );
                    if hr >= (0 as HRESULT) {
                        hr = IStream_Write(
                            (*This).stm,
                            str as *const ::core::ffi::c_void,
                            len as ULONG,
                            &raw mut count,
                        );
                    }
                    HeapFree(GetProcessHeap(), 0, str as *mut ::core::ffi::c_void); // C: free
                }

                bytesWritten = (count as usize).wrapping_add(::core::mem::size_of::<DWORD>())
                    as DWORD;
            }
            VT_LPWSTR => {
                len = (lstrlenW((*var).__bindgen_anon_1.pwszVal as LPCWSTR)
                    + 1 as ::core::ffi::c_int)
                    as DWORD;

                StorageUtl_WriteDWord(
                    &raw mut dwTemp as *mut u8,
                    0 as ULONG,
                    len,
                );
                hr = IStream_Write(
                    (*This).stm,
                    &raw mut dwTemp as *const ::core::ffi::c_void,
                    ::core::mem::size_of::<DWORD>() as ULONG,
                    &raw mut count,
                );
                if hr < (0 as HRESULT) {
                    break 'end;
                }
                hr = IStream_Write(
                    (*This).stm,
                    (*var).__bindgen_anon_1.pwszVal as *const ::core::ffi::c_void,
                    (len as usize).wrapping_mul(::core::mem::size_of::<WCHAR>()) as ULONG,
                    &raw mut count,
                );
                bytesWritten = (count as usize).wrapping_add(::core::mem::size_of::<DWORD>())
                    as DWORD;
            }
            VT_BOOL => {
                hr = IStream_Write(
                    (*This).stm,
                    &raw const (*var).__bindgen_anon_1.boolVal as *const ::core::ffi::c_void,
                    ::core::mem::size_of::<VARIANT_BOOL>() as ULONG,
                    &raw mut count,
                );
                bytesWritten = count as DWORD;
            }
            VT_FILETIME => {
                let mut temp: FILETIME = core::mem::zeroed();

                StorageUtl_WriteULargeInteger(
                    &raw mut temp as *mut u8,
                    0 as ULONG,
                    &raw const (*var).__bindgen_anon_1.filetime
                        as *const ULARGE_INTEGER,
                );
                hr = IStream_Write(
                    (*This).stm,
                    &raw mut temp as *const ::core::ffi::c_void,
                    ::core::mem::size_of::<FILETIME>() as ULONG,
                    &raw mut count,
                );
                bytesWritten = count as DWORD;
            }
            VT_CF => {
                let mut cf_hdr: [DWORD; 2 as usize] =
                    [0; 2 as usize];

                len = (*(*var).__bindgen_anon_1.pclipdata).cbSize as DWORD;
                StorageUtl_WriteDWord(
                    (&raw mut cf_hdr as *mut DWORD).offset(0 as isize)
                        as *mut u8,
                    0 as ULONG,
                    len.wrapping_add(8 as DWORD),
                );
                StorageUtl_WriteDWord(
                    (&raw mut cf_hdr as *mut DWORD).offset(1 as isize)
                        as *mut u8,
                    0 as ULONG,
                    (*(*var).__bindgen_anon_1.pclipdata).ulClipFmt as DWORD,
                );
                hr = IStream_Write(
                    (*This).stm,
                    &raw mut cf_hdr as *const ::core::ffi::c_void,
                    core::mem::size_of_val(&cf_hdr) as ULONG,
                    &raw mut count,
                );
                if hr < (0 as HRESULT) {
                    break 'end;
                }
                hr = IStream_Write(
                    (*This).stm,
                    (*(*var).__bindgen_anon_1.pclipdata).pClipData as *const ::core::ffi::c_void,
                    (len as usize).wrapping_sub(::core::mem::size_of::<ULONG>()) as ULONG,
                    &raw mut count,
                );
                if hr < (0 as HRESULT) {
                    break 'end;
                }
                bytesWritten = (count as usize).wrapping_add(core::mem::size_of_val(&cf_hdr))
                    as DWORD;
            }
            VT_CLSID => {
                let mut temp: CLSID = core::mem::zeroed();

                StorageUtl_WriteGUID(
                    &raw mut temp as *mut u8,
                    0 as ULONG,
                    (*var).__bindgen_anon_1.puuid,
                );
                hr = IStream_Write(
                    (*This).stm,
                    &raw mut temp as *const ::core::ffi::c_void,
                    ::core::mem::size_of::<CLSID>() as ULONG,
                    &raw mut count,
                );
                bytesWritten = count as DWORD;
            }
            VT_BLOB => {
                StorageUtl_WriteDWord(
                    &raw mut dwTemp as *mut u8,
                    0 as ULONG,
                    (*var).__bindgen_anon_1.blob.cbSize as DWORD,
                );
                hr = IStream_Write(
                    (*This).stm,
                    &raw mut dwTemp as *const ::core::ffi::c_void,
                    ::core::mem::size_of::<DWORD>() as ULONG,
                    &raw mut count,
                );
                if hr < (0 as HRESULT) {
                    break 'end;
                }
                hr = IStream_Write(
                    (*This).stm,
                    (*var).__bindgen_anon_1.blob.pBlobData as *const ::core::ffi::c_void,
                    (*var).__bindgen_anon_1.blob.cbSize as ULONG,
                    &raw mut count,
                );
                bytesWritten = (count as usize).wrapping_add(::core::mem::size_of::<DWORD>())
                    as DWORD;
            }
            _ => {
                FIXME!(b"unsupported type: %d\n\0".as_ptr() as LPCSTR, (*var).vt as ::core::ffi::c_int);
                return STG_E_INVALIDPARAMETER as HRESULT;
            }
        }

        if hr >= (0 as HRESULT) {
            *sectionOffset = (*sectionOffset).wrapping_add(bytesWritten);
            if bytesWritten % (::core::mem::size_of::<DWORD>() as DWORD) != 0 {
                let padding: DWORD = (::core::mem::size_of::<DWORD>() as DWORD)
                    - (bytesWritten % (::core::mem::size_of::<DWORD>() as DWORD));
                TRACE!(b"adding %ld bytes of padding\n\0".as_ptr() as LPCSTR, padding);
                hr = WritePadding((*This).stm, padding);
                *sectionOffset = (*sectionOffset).wrapping_add(padding);
            }
        }
    }

    return hr;
}

unsafe extern "C" fn PropertyStorage_PropertiesWriter(
    key: *const c_void,
    value: *const c_void,
    extra: *mut c_void,
    closure: *mut c_void,
) -> BOOL {
    let This = extra as *mut PropertyStorage_impl;
    let c = closure as *mut PropertyClosure;

    assert(!key.is_null());
    assert(!value.is_null());
    assert(!extra.is_null());
    assert(!closure.is_null());

    // C: `PropertyStorage_WritePropertyToStream(This, c->propNum++, ...)` — the
    // post-increment passes the OLD value and bumps the counter unconditionally.
    (*c).hr = PropertyStorage_WritePropertyToStream(
        This,
        (*c).propNum,
        PtrToUlong(key),
        value as *const PROPVARIANT,
        (*c).sectionOffset,
    );
    (*c).propNum = (*c).propNum.wrapping_add(1);

    SUCCEEDED((*c).hr) as BOOL
}

unsafe fn PropertyStorage_WritePropertiesToStream(
    This: *mut PropertyStorage_impl,
    startingPropNum: DWORD,
    sectionOffset: *mut DWORD,
) -> HRESULT {
    let mut closure = PropertyClosure {
        hr: S_OK,
        propNum: startingPropNum,
        sectionOffset,
    };

    assert(!sectionOffset.is_null());

    dictionary_enumerate(
        (*This).propid_to_prop,
        Some(PropertyStorage_PropertiesWriter),
        core::ptr::addr_of_mut!(closure) as *mut c_void,
    );

    closure.hr
}

unsafe fn PropertyStorage_WriteHeadersToStream(This: *mut PropertyStorage_impl) -> HRESULT {
    let mut hr: HRESULT;
    let mut count: ULONG = 0;
    let seek: LARGE_INTEGER = core::mem::zeroed();
    let mut hdr: PROPERTYSETHEADER = core::mem::zeroed();
    let mut fmtOffset: FORMATIDOFFSET = core::mem::zeroed();

    hr = IStream_Seek((*This).stm, seek, STREAM_SEEK_SET, core::ptr::null_mut());
    if FAILED(hr) {
        return hr;
    }
    PropertyStorage_MakeHeader(This, core::ptr::addr_of_mut!(hdr));
    hr = IStream_Write(
        (*This).stm,
        core::ptr::addr_of!(hdr) as *const c_void,
        core::mem::size_of::<PROPERTYSETHEADER>() as ULONG,
        core::ptr::addr_of_mut!(count),
    );
    if FAILED(hr) {
        return hr;
    }
    if count != core::mem::size_of::<PROPERTYSETHEADER>() as ULONG {
        hr = STG_E_WRITEFAULT;
        return hr;
    }

    PropertyStorage_MakeFmtIdOffset(This, core::ptr::addr_of_mut!(fmtOffset));
    hr = IStream_Write(
        (*This).stm,
        core::ptr::addr_of!(fmtOffset) as *const c_void,
        core::mem::size_of::<FORMATIDOFFSET>() as ULONG,
        core::ptr::addr_of_mut!(count),
    );
    if FAILED(hr) {
        return hr;
    }
    if count != core::mem::size_of::<FORMATIDOFFSET>() as ULONG {
        hr = STG_E_WRITEFAULT;
        return hr;
    }
    hr = S_OK;

    hr
}

unsafe fn PropertyStorage_WriteToStream(This: *mut PropertyStorage_impl) -> HRESULT {
    let size: ULARGE_INTEGER = ULARGE_INTEGER {
        QuadPart: 0 as ULONGLONG,
    };
    let mut sectionHdr: PROPERTYSECTIONHEADER = core::mem::zeroed();
    let mut hr: HRESULT;
    let mut count: ULONG = 0;
    let mut seek: LARGE_INTEGER = core::mem::zeroed();
    let mut numProps: DWORD;
    let mut prop: DWORD;
    let mut sectionOffset: DWORD;
    let mut dwTemp: DWORD = 0;
    let mut var: PROPVARIANT = core::mem::zeroed();

    hr = IStream_SetSize((*This).stm, size);
    if hr < 0 {
        return hr;
    }

    PropertyStorage_WriteHeadersToStream(This);

    /* Count properties.  Always at least one property, the code page */
    numProps = 1 as DWORD;
    if dictionary_num_entries((*This).name_to_propid) != 0 {
        numProps = numProps.wrapping_add(1);
    }
    if (*This).locale != LOCALE_SYSTEM_DEFAULT {
        numProps = numProps.wrapping_add(1);
    }
    if ((*This).grfFlags & PROPSETFLAG_CASE_SENSITIVE) != 0 {
        numProps = numProps.wrapping_add(1);
    }
    numProps = numProps.wrapping_add(dictionary_num_entries((*This).propid_to_prop));

    /* Write section header with 0 bytes right now, I'll adjust it after
     * writing properties.
     */
    PropertyStorage_MakeSectionHdr(0 as DWORD, numProps, core::ptr::addr_of_mut!(sectionHdr));
    seek.QuadPart = SECTIONHEADER_OFFSET as LONGLONG;
    hr = IStream_Seek(
        (*This).stm,
        seek,
        STREAM_SEEK_SET as DWORD,
        core::ptr::null_mut(),
    );
    if hr < 0 {
        return hr;
    }
    hr = IStream_Write(
        (*This).stm,
        core::ptr::addr_of_mut!(sectionHdr) as *const core::ffi::c_void,
        core::mem::size_of::<PROPERTYSECTIONHEADER>() as ULONG,
        core::ptr::addr_of_mut!(count),
    );
    if hr < 0 {
        return hr;
    }

    prop = 0 as DWORD;
    sectionOffset = (core::mem::size_of::<PROPERTYSECTIONHEADER>() as DWORD).wrapping_add(
        numProps.wrapping_mul(core::mem::size_of::<PROPERTYIDOFFSET>() as DWORD),
    );

    if dictionary_num_entries((*This).name_to_propid) != 0 {
        prop = prop.wrapping_add(1);
        hr = PropertyStorage_WriteDictionaryToStream(This, core::ptr::addr_of_mut!(sectionOffset));
        if hr < 0 {
            return hr;
        }
    }

    PropVariantInit(core::ptr::addr_of_mut!(var));

    var.vt = VT_I2 as VARTYPE;
    var.__bindgen_anon_1.iVal = (*This).codePage as SHORT;
    let p = prop;
    prop = prop.wrapping_add(1);
    hr = PropertyStorage_WritePropertyToStream(
        This,
        p,
        PID_CODEPAGE as DWORD,
        core::ptr::addr_of_mut!(var),
        core::ptr::addr_of_mut!(sectionOffset),
    );
    if hr < 0 {
        return hr;
    }

    if (*This).locale != LOCALE_SYSTEM_DEFAULT {
        var.vt = VT_I4 as VARTYPE;
        var.__bindgen_anon_1.lVal = (*This).locale as LONG;
        let p = prop;
        prop = prop.wrapping_add(1);
        hr = PropertyStorage_WritePropertyToStream(
            This,
            p,
            PID_LOCALE as DWORD,
            core::ptr::addr_of_mut!(var),
            core::ptr::addr_of_mut!(sectionOffset),
        );
        if hr < 0 {
            return hr;
        }
    }

    if ((*This).grfFlags & PROPSETFLAG_CASE_SENSITIVE) != 0 {
        var.vt = VT_I4 as VARTYPE;
        var.__bindgen_anon_1.lVal = 1 as LONG;
        let p = prop;
        prop = prop.wrapping_add(1);
        hr = PropertyStorage_WritePropertyToStream(
            This,
            p,
            PID_BEHAVIOR as DWORD,
            core::ptr::addr_of_mut!(var),
            core::ptr::addr_of_mut!(sectionOffset),
        );
        if hr < 0 {
            return hr;
        }
    }

    hr = PropertyStorage_WritePropertiesToStream(This, prop, core::ptr::addr_of_mut!(sectionOffset));
    if hr < 0 {
        return hr;
    }

    /* Now write the byte count of the section */
    seek.QuadPart = SECTIONHEADER_OFFSET as LONGLONG;
    hr = IStream_Seek(
        (*This).stm,
        seek,
        STREAM_SEEK_SET as DWORD,
        core::ptr::null_mut(),
    );
    if hr < 0 {
        return hr;
    }
    StorageUtl_WriteDWord(
        core::ptr::addr_of_mut!(dwTemp) as *mut u8,
        0 as ULONG,
        sectionOffset,
    );
    hr = IStream_Write(
        (*This).stm,
        core::ptr::addr_of_mut!(dwTemp) as *const core::ffi::c_void,
        core::mem::size_of::<DWORD>() as ULONG,
        core::ptr::addr_of_mut!(count),
    );
    if hr >= 0 {
        (*This).dirty = 0;
    }
    return hr;
}

unsafe fn PropertyStorage_DestroyDictionaries(This: *mut PropertyStorage_impl) {
    dictionary_destroy((*This).name_to_propid);
    (*This).name_to_propid = core::ptr::null_mut();
    dictionary_destroy((*This).propid_to_name);
    (*This).propid_to_name = core::ptr::null_mut();
    dictionary_destroy((*This).propid_to_prop);
    (*This).propid_to_prop = core::ptr::null_mut();
}

unsafe fn PropertyStorage_CreateDictionaries(This: *mut PropertyStorage_impl) -> HRESULT {
    let mut hr: HRESULT = S_OK;

    'end: {
        (*This).name_to_propid = dictionary_create(
            Some(PropertyStorage_PropNameCompare),
            Some(PropertyStorage_PropNameDestroy),
            This as *mut c_void,
        );
        if (*This).name_to_propid.is_null() {
            hr = STG_E_INSUFFICIENTMEMORY;
            break 'end;
        }
        (*This).propid_to_name = dictionary_create(
            Some(PropertyStorage_PropCompare),
            None,
            This as *mut c_void,
        );
        if (*This).propid_to_name.is_null() {
            hr = STG_E_INSUFFICIENTMEMORY;
            break 'end;
        }
        (*This).propid_to_prop = dictionary_create(
            Some(PropertyStorage_PropCompare),
            Some(PropertyStorage_PropertyDestroy),
            This as *mut c_void,
        );
        if (*This).propid_to_prop.is_null() {
            hr = STG_E_INSUFFICIENTMEMORY;
            break 'end;
        }
    }

    // end:
    if FAILED(hr) {
        PropertyStorage_DestroyDictionaries(This);
    }
    hr
}

unsafe fn PropertyStorage_BaseConstruct(
    stm: *mut IStream,
    rfmtid: *const FMTID,
    grfMode: DWORD,
    pps: *mut *mut PropertyStorage_impl,
) -> HRESULT {
    let hr: HRESULT;

    assert(!pps.is_null());
    assert(!rfmtid.is_null());

    *pps = HeapAlloc(
        GetProcessHeap(),
        HEAP_ZERO_MEMORY,
        core::mem::size_of::<PropertyStorage_impl>() as usize,
    ) as *mut PropertyStorage_impl;

    if (*pps).is_null() {
        return E_OUTOFMEMORY;
    }

    (**pps).IPropertyStorage_iface.lpVtbl =
        &IPropertyStorage_Vtbl as *const IPropertyStorageVtbl as *mut IPropertyStorageVtbl;
    (**pps).ref_ = 1;
    InitializeCriticalSection(core::ptr::addr_of_mut!((**pps).cs));
    set_critsec_debug_name(
        core::ptr::addr_of_mut!((**pps).cs),
        b"stg_prop.c: PropertyStorage_impl.cs\0".as_ptr() as *const c_char,
    );
    (**pps).stm = stm;
    (**pps).fmtid = *rfmtid;
    (**pps).grfMode = grfMode;

    hr = PropertyStorage_CreateDictionaries(*pps);
    if FAILED(hr) {
        set_critsec_debug_name(core::ptr::addr_of_mut!((**pps).cs), core::ptr::null());
        DeleteCriticalSection(core::ptr::addr_of_mut!((**pps).cs));
        HeapFree(GetProcessHeap(), 0, *pps as *mut c_void);
        *pps = core::ptr::null_mut();
    } else {
        IStream_AddRef(stm);
    }

    hr
}

unsafe fn PropertyStorage_ConstructFromStream(
    stm: *mut IStream,
    rfmtid: *const FMTID,
    grfMode: DWORD,
    pps: *mut *mut IPropertyStorage,
) -> HRESULT {
    let mut ps: *mut PropertyStorage_impl = core::ptr::null_mut();
    let mut hr: HRESULT;

    assert(!pps.is_null());
    hr = PropertyStorage_BaseConstruct(stm, rfmtid, grfMode, core::ptr::addr_of_mut!(ps));
    if SUCCEEDED(hr) {
        hr = PropertyStorage_ReadFromStream(ps);
        if SUCCEEDED(hr) {
            *pps = core::ptr::addr_of_mut!((*ps).IPropertyStorage_iface);
            TRACE!(b"PropertyStorage %p constructed\n\0".as_ptr() as LPCSTR, ps);
            hr = S_OK;
        } else {
            IPropertyStorage_Release(core::ptr::addr_of_mut!((*ps).IPropertyStorage_iface));
        }
    }
    hr
}

unsafe fn PropertyStorage_ConstructEmpty(
    stm: *mut IStream,
    rfmtid: *const FMTID,
    clsid: *const CLSID,
    grfFlags: DWORD,
    grfMode: DWORD,
    pps: *mut *mut IPropertyStorage,
) -> HRESULT {
    let mut ps: *mut PropertyStorage_impl = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    assert(!pps.is_null());
    hr = PropertyStorage_BaseConstruct(stm, rfmtid, grfMode, &raw mut ps);
    if hr >= 0 as HRESULT {
        (*ps).dirty = TRUE as _;
        if !clsid.is_null() {
            (*ps).clsid = *clsid;
        }
        (*ps).format = 0 as WORD;
        (*ps).grfFlags = grfFlags;
        if (*ps).grfFlags & PROPSETFLAG_CASE_SENSITIVE as DWORD != 0 {
            (*ps).format = 1 as WORD;
        }
        if (*ps).grfFlags & PROPSETFLAG_ANSI as DWORD != 0 {
            (*ps).codePage = GetACP() as UINT;
        } else {
            (*ps).codePage = CP_UNICODE as UINT;
        }
        (*ps).locale = LOCALE_SYSTEM_DEFAULT as LCID;
        TRACE!(b"Code page is %d, locale is %ld\n\0".as_ptr() as LPCSTR, (*ps).codePage, (*ps).locale);
        *pps = &raw mut (*ps).IPropertyStorage_iface;
        TRACE!(b"PropertyStorage %p constructed\n\0".as_ptr() as LPCSTR, ps);
        hr = S_OK as HRESULT;
    }
    return hr;
}

// ---------------------------------------------------------------------------
// Implementation of IPropertySetStorage
// ---------------------------------------------------------------------------

stdmethod! {

unsafe fn IPropertySetStorage_fnQueryInterface(
    ppstg: *mut IPropertySetStorage,
    riid: *const IID,
    ppvObject: *mut *mut c_void,
) -> HRESULT {
    let This = impl_from_IPropertySetStorage(ppstg);
    IStorage_QueryInterface(
        core::ptr::addr_of_mut!((*This).base.IStorage_iface),
        riid,
        ppvObject,
    )
}

unsafe fn IPropertySetStorage_fnAddRef(ppstg: *mut IPropertySetStorage) -> ULONG {
    let This = impl_from_IPropertySetStorage(ppstg);
    IStorage_AddRef(core::ptr::addr_of_mut!((*This).base.IStorage_iface))
}

unsafe fn IPropertySetStorage_fnRelease(ppstg: *mut IPropertySetStorage) -> ULONG {
    let This = impl_from_IPropertySetStorage(ppstg);
    IStorage_Release(core::ptr::addr_of_mut!((*This).base.IStorage_iface))
}

unsafe fn IPropertySetStorage_fnCreate(
    ppstg: *mut IPropertySetStorage,
    rfmtid: *const FMTID,
    pclsid: *const CLSID,
    grfFlags: DWORD,
    grfMode: DWORD,
    ppprstg: *mut *mut IPropertyStorage,
) -> HRESULT {
    let This: *mut StorageImpl = impl_from_IPropertySetStorage(ppstg);
    let mut name: [WCHAR; CCH_MAX_PROPSTG_NAME as usize + 1] =
        [0; CCH_MAX_PROPSTG_NAME as usize + 1];
    let mut stm: *mut IStream = core::ptr::null_mut::<IStream>();
    let mut r: HRESULT = 0;
    TRACE!(b"%p, %s %#lx, %#lx, %p.\n\0".as_ptr() as LPCSTR, This, debugstr_guid(rfmtid as *const _GUID), grfFlags, grfMode, ppprstg);
    'end: {
        /* be picky */
        if grfMode != (STGM_CREATE | STGM_READWRITE | STGM_SHARE_EXCLUSIVE) as DWORD {
            r = STG_E_INVALIDFLAG;
            break 'end;
        }

        if rfmtid.is_null() {
            r = E_INVALIDARG;
            break 'end;
        }

        /* FIXME: if (grfFlags & PROPSETFLAG_NONSIMPLE), we need to create a
         * storage, not a stream.  For now, disallow it.
         */
        if grfFlags & (PROPSETFLAG_NONSIMPLE as DWORD) != 0 {
            FIXME!(b"PROPSETFLAG_NONSIMPLE not supported\n\0".as_ptr() as LPCSTR);
            r = STG_E_INVALIDFLAG;
            break 'end;
        }

        r = FmtIdToPropStgName(rfmtid, name.as_mut_ptr() as LPOLESTR);
        if r < 0 {
            break 'end;
        }

        r = IStorage_CreateStream(
            &raw mut (*This).base.IStorage_iface,
            name.as_mut_ptr() as LPCOLESTR,
            grfMode,
            0 as DWORD,
            0 as DWORD,
            &raw mut stm,
        );
        if r < 0 {
            break 'end;
        }

        r = PropertyStorage_ConstructEmpty(stm, rfmtid, pclsid, grfFlags, grfMode, ppprstg);

        IStream_Release(stm);
    }
    TRACE!(b"returning %#lx\n\0".as_ptr() as LPCSTR, r);
    return r;
}

unsafe fn IPropertySetStorage_fnOpen(
    ppstg: *mut IPropertySetStorage,
    rfmtid: *const FMTID,
    grfMode: DWORD,
    ppprstg: *mut *mut IPropertyStorage,
) -> HRESULT {
    let mut grfMode = grfMode;
    let This: *mut StorageImpl = impl_from_IPropertySetStorage(ppstg);
    let mut stm: *mut IStream = core::ptr::null_mut();
    let mut name: [WCHAR; CCH_MAX_PROPSTG_NAME as usize + 1] = [0; CCH_MAX_PROPSTG_NAME as usize + 1];
    let mut r: HRESULT;

    grfMode &= !(STGM_TRANSACTED as DWORD);

    'end: {
        if grfMode != ((STGM_READWRITE | STGM_SHARE_EXCLUSIVE) as DWORD)
            && grfMode != ((STGM_READ | STGM_SHARE_EXCLUSIVE) as DWORD)
        {
            r = STG_E_INVALIDFLAG;
            break 'end;
        }

        if rfmtid.is_null() {
            r = E_INVALIDARG;
            break 'end;
        }

        r = FmtIdToPropStgName(rfmtid, &raw mut name as LPOLESTR);
        if r < 0 {
            break 'end;
        }

        r = IStorage_OpenStream(
            &raw mut (*This).base.IStorage_iface,
            &raw mut name as *mut WCHAR as LPCOLESTR,
            core::ptr::null_mut(),
            grfMode,
            0,
            &raw mut stm,
        );
        if r < 0 {
            break 'end;
        }

        r = PropertyStorage_ConstructFromStream(stm, rfmtid, grfMode, ppprstg);

        IStream_Release(stm);
    }

    TRACE!("returning %#lx\n", r);
    r
}

unsafe fn IPropertySetStorage_fnDelete(
    ppstg: *mut IPropertySetStorage,
    rfmtid: *const FMTID,
) -> HRESULT {
    let This = impl_from_IPropertySetStorage(ppstg);
    let mut name: [WCHAR; CCH_MAX_PROPSTG_NAME as usize + 1] =
        [0; CCH_MAX_PROPSTG_NAME as usize + 1];
    let r: HRESULT;

    TRACE!(b"%p %s\n\0".as_ptr() as LPCSTR, This, debugstr_guid(rfmtid));

    if rfmtid.is_null() {
        return E_INVALIDARG;
    }

    r = FmtIdToPropStgName(rfmtid, name.as_mut_ptr());
    if FAILED(r) {
        return r;
    }

    IStorage_DestroyElement(
        core::ptr::addr_of_mut!((*This).base.IStorage_iface),
        name.as_ptr(),
    )
}

unsafe fn IPropertySetStorage_fnEnum(
    ppstg: *mut IPropertySetStorage,
    ppenum: *mut *mut IEnumSTATPROPSETSTG,
) -> HRESULT {
    let This = impl_from_IPropertySetStorage(ppstg);
    // wine-10: a NULL out-pointer is E_INVALIDARG, not a store through NULL
    // (Wine's stg_prop test calls Enum(NULL)).
    if ppenum.is_null() {
        return E_INVALIDARG;
    }
    create_EnumSTATPROPSETSTG(This, ppenum)
}

} // stdmethod!

// ---------------------------------------------------------------------------
// Implement IEnumSTATPROPSETSTG using enumx
// ---------------------------------------------------------------------------

stdmethod! {

unsafe fn IEnumSTATPROPSETSTG_fnQueryInterface(
    iface: *mut IEnumSTATPROPSETSTG,
    riid: *const IID,
    ppvObject: *mut *mut c_void,
) -> HRESULT {
    enumx_QueryInterface(iface as *mut enumx_impl, riid, ppvObject)
}

unsafe fn IEnumSTATPROPSETSTG_fnAddRef(iface: *mut IEnumSTATPROPSETSTG) -> ULONG {
    enumx_AddRef(iface as *mut enumx_impl)
}

unsafe fn IEnumSTATPROPSETSTG_fnRelease(iface: *mut IEnumSTATPROPSETSTG) -> ULONG {
    enumx_Release(iface as *mut enumx_impl)
}

unsafe fn IEnumSTATPROPSETSTG_fnNext(
    iface: *mut IEnumSTATPROPSETSTG,
    celt: ULONG,
    rgelt: *mut STATPROPSETSTG,
    pceltFetched: *mut ULONG,
) -> HRESULT {
    enumx_Next(
        iface as *mut enumx_impl,
        celt,
        rgelt as *mut c_void,
        pceltFetched,
    )
}

unsafe fn IEnumSTATPROPSETSTG_fnSkip(
    iface: *mut IEnumSTATPROPSETSTG,
    celt: ULONG,
) -> HRESULT {
    enumx_Skip(iface as *mut enumx_impl, celt)
}

unsafe fn IEnumSTATPROPSETSTG_fnReset(iface: *mut IEnumSTATPROPSETSTG) -> HRESULT {
    enumx_Reset(iface as *mut enumx_impl)
}

unsafe fn IEnumSTATPROPSETSTG_fnClone(
    iface: *mut IEnumSTATPROPSETSTG,
    ppenum: *mut *mut IEnumSTATPROPSETSTG,
) -> HRESULT {
    enumx_Clone(iface as *mut enumx_impl, ppenum as *mut *mut enumx_impl)
}

} // stdmethod!

unsafe fn create_EnumSTATPROPSETSTG(
    This: *mut StorageImpl,
    ppenum: *mut *mut IEnumSTATPROPSETSTG,
) -> HRESULT {
    let stg = core::ptr::addr_of_mut!((*This).base.IStorage_iface);
    let mut penum: *mut IEnumSTATSTG = core::ptr::null_mut();
    let mut stat: STATSTG = core::mem::zeroed();
    let mut count: ULONG;
    let mut r: HRESULT;
    let mut statpss: STATPROPSETSTG = core::mem::zeroed();
    let enumx: *mut enumx_impl;

    TRACE!(b"%p %p\n\0".as_ptr() as LPCSTR, This, ppenum);

    enumx = enumx_allocate(
        core::ptr::addr_of!(IID_IEnumSTATPROPSETSTG),
        &IEnumSTATPROPSETSTG_Vtbl as *const IEnumSTATPROPSETSTGVtbl as *const c_void,
        core::mem::size_of::<STATPROPSETSTG>() as ULONG,
        core::ptr::addr_of_mut!((*This).base.IStorage_iface) as *mut IUnknown,
        None,
    );

    // add all the property set elements into a list
    r = IStorage_EnumElements(
        stg,
        0,
        core::ptr::null_mut(),
        0,
        core::ptr::addr_of_mut!(penum),
    );
    if FAILED(r) {
        enumx_Release(enumx);
        return E_OUTOFMEMORY;
    }

    loop {
        count = 0;
        r = IEnumSTATSTG_Next(
            penum,
            1,
            core::ptr::addr_of_mut!(stat),
            core::ptr::addr_of_mut!(count),
        );
        if FAILED(r) {
            break;
        }
        if count == 0 {
            break;
        }
        if stat.pwcsName.is_null() {
            continue;
        }
        if *stat.pwcsName == 5 && stat.type_ == STGTY_STREAM {
            PropStgNameToFmtId(stat.pwcsName, core::ptr::addr_of_mut!(statpss.fmtid));
            TRACE!(
                b"adding %s (%s)\n\0".as_ptr() as LPCSTR,
                debugstr_w(stat.pwcsName),
                debugstr_guid(core::ptr::addr_of!(statpss.fmtid)),
            );
            statpss.mtime = stat.mtime;
            statpss.atime = stat.atime;
            statpss.ctime = stat.ctime;
            statpss.grfFlags = stat.grfMode;
            statpss.clsid = stat.clsid;
            enumx_add_element(enumx, core::ptr::addr_of!(statpss) as *const c_void);
        }
        CoTaskMemFree(stat.pwcsName as *mut c_void);
    }
    IEnumSTATSTG_Release(penum);

    *ppenum = enumx as *mut IEnumSTATPROPSETSTG;

    S_OK
}

// ---------------------------------------------------------------------------
// Implement IEnumSTATPROPSTG using enumx
// ---------------------------------------------------------------------------

stdmethod! {

unsafe fn IEnumSTATPROPSTG_fnQueryInterface(
    iface: *mut IEnumSTATPROPSTG,
    riid: *const IID,
    ppvObject: *mut *mut c_void,
) -> HRESULT {
    enumx_QueryInterface(iface as *mut enumx_impl, riid, ppvObject)
}

unsafe fn IEnumSTATPROPSTG_fnAddRef(iface: *mut IEnumSTATPROPSTG) -> ULONG {
    enumx_AddRef(iface as *mut enumx_impl)
}

unsafe fn IEnumSTATPROPSTG_fnRelease(iface: *mut IEnumSTATPROPSTG) -> ULONG {
    enumx_Release(iface as *mut enumx_impl)
}

unsafe fn IEnumSTATPROPSTG_fnNext(
    iface: *mut IEnumSTATPROPSTG,
    celt: ULONG,
    rgelt: *mut STATPROPSTG,
    pceltFetched: *mut ULONG,
) -> HRESULT {
    enumx_Next(
        iface as *mut enumx_impl,
        celt,
        rgelt as *mut c_void,
        pceltFetched,
    )
}

unsafe fn IEnumSTATPROPSTG_fnSkip(iface: *mut IEnumSTATPROPSTG, celt: ULONG) -> HRESULT {
    enumx_Skip(iface as *mut enumx_impl, celt)
}

unsafe fn IEnumSTATPROPSTG_fnReset(iface: *mut IEnumSTATPROPSTG) -> HRESULT {
    enumx_Reset(iface as *mut enumx_impl)
}

unsafe fn IEnumSTATPROPSTG_fnClone(
    iface: *mut IEnumSTATPROPSTG,
    ppenum: *mut *mut IEnumSTATPROPSTG,
) -> HRESULT {
    enumx_Clone(iface as *mut enumx_impl, ppenum as *mut *mut enumx_impl)
}

} // stdmethod!

unsafe extern "C" fn prop_enum_copy_cb(
    parent: *mut IUnknown,
    orig: *mut c_void,
    dest: *mut c_void,
) {
    let storage = impl_from_IPropertyStorage(parent as *mut IPropertyStorage);
    let src_prop = orig as *mut STATPROPSTG;
    let dest_prop = dest as *mut STATPROPSTG;
    let mut name: LPWSTR = core::ptr::null_mut();

    (*dest_prop).propid = (*src_prop).propid;
    (*dest_prop).vt = (*src_prop).vt;
    (*dest_prop).lpwstrName = core::ptr::null_mut();

    if dictionary_find(
        (*storage).propid_to_name,
        UlongToPtr((*src_prop).propid),
        core::ptr::addr_of_mut!(name) as *mut *mut c_void,
    ) != 0
    {
        let size: DWORD =
            ((lstrlenW(name) + 1) * core::mem::size_of::<WCHAR>() as i32) as DWORD;

        (*dest_prop).lpwstrName = CoTaskMemAlloc(size as SIZE_T) as LPOLESTR;
        if (*dest_prop).lpwstrName.is_null() {
            return;
        }
        memcpy(
            (*dest_prop).lpwstrName as *mut c_void,
            name as *const c_void,
            size as usize,
        );
    }
}

unsafe extern "C" fn prop_enum_stat(
    k: *const c_void,
    v: *const c_void,
    _extra: *mut c_void,
    arg: *mut c_void,
) -> BOOL {
    let enumx = arg as *mut enumx_impl;
    let propid: PROPID = PtrToUlong(k);
    let prop = v as *const PROPVARIANT;
    let mut stat: STATPROPSTG = core::mem::zeroed();

    stat.lpwstrName = core::ptr::null_mut();
    stat.propid = propid;
    stat.vt = (*prop).vt;

    enumx_add_element(enumx, core::ptr::addr_of!(stat) as *const c_void);

    1
}

unsafe fn create_EnumSTATPROPSTG(
    This: *mut PropertyStorage_impl,
    ppenum: *mut *mut IEnumSTATPROPSTG,
) -> HRESULT {
    TRACE!(b"%p %p\n\0".as_ptr() as LPCSTR, This, ppenum);

    let enumx = enumx_allocate(
        core::ptr::addr_of!(IID_IEnumSTATPROPSTG),
        &IEnumSTATPROPSTG_Vtbl as *const IEnumSTATPROPSTGVtbl as *const c_void,
        core::mem::size_of::<STATPROPSTG>() as ULONG,
        core::ptr::addr_of_mut!((*This).IPropertyStorage_iface) as *mut IUnknown,
        Some(prop_enum_copy_cb),
    );

    dictionary_enumerate(
        (*This).propid_to_prop,
        Some(prop_enum_stat),
        enumx as *mut c_void,
    );

    *ppenum = enumx as *mut IEnumSTATPROPSTG;

    S_OK
}

// ---------------------------------------------------------------------------
// vtables (stg_prop.c:2557-2607)
// ---------------------------------------------------------------------------

/// stg_prop.c:2557 — NOT `static` in the C: storage32.c declares it `extern` and
/// installs it into every StorageBaseImpl.
pub static IPropertySetStorage_Vtbl: IPropertySetStorageVtbl = IPropertySetStorageVtbl {
    QueryInterface: Some(IPropertySetStorage_fnQueryInterface),
    AddRef: Some(IPropertySetStorage_fnAddRef),
    Release: Some(IPropertySetStorage_fnRelease),
    Create: Some(IPropertySetStorage_fnCreate),
    Open: Some(IPropertySetStorage_fnOpen),
    Delete: Some(IPropertySetStorage_fnDelete),
    Enum: Some(IPropertySetStorage_fnEnum),
};

/// stg_prop.c:2568
static IPropertyStorage_Vtbl: IPropertyStorageVtbl = IPropertyStorageVtbl {
    QueryInterface: Some(IPropertyStorage_fnQueryInterface),
    AddRef: Some(IPropertyStorage_fnAddRef),
    Release: Some(IPropertyStorage_fnRelease),
    ReadMultiple: Some(IPropertyStorage_fnReadMultiple),
    WriteMultiple: Some(IPropertyStorage_fnWriteMultiple),
    DeleteMultiple: Some(IPropertyStorage_fnDeleteMultiple),
    ReadPropertyNames: Some(IPropertyStorage_fnReadPropertyNames),
    WritePropertyNames: Some(IPropertyStorage_fnWritePropertyNames),
    DeletePropertyNames: Some(IPropertyStorage_fnDeletePropertyNames),
    Commit: Some(IPropertyStorage_fnCommit),
    Revert: Some(IPropertyStorage_fnRevert),
    Enum: Some(IPropertyStorage_fnEnum),
    SetTimes: Some(IPropertyStorage_fnSetTimes),
    SetClass: Some(IPropertyStorage_fnSetClass),
    Stat: Some(IPropertyStorage_fnStat),
};

/// stg_prop.c:2587
static IEnumSTATPROPSETSTG_Vtbl: IEnumSTATPROPSETSTGVtbl = IEnumSTATPROPSETSTGVtbl {
    QueryInterface: Some(IEnumSTATPROPSETSTG_fnQueryInterface),
    AddRef: Some(IEnumSTATPROPSETSTG_fnAddRef),
    Release: Some(IEnumSTATPROPSETSTG_fnRelease),
    Next: Some(IEnumSTATPROPSETSTG_fnNext),
    Skip: Some(IEnumSTATPROPSETSTG_fnSkip),
    Reset: Some(IEnumSTATPROPSETSTG_fnReset),
    Clone: Some(IEnumSTATPROPSETSTG_fnClone),
};

/// stg_prop.c:2598
static IEnumSTATPROPSTG_Vtbl: IEnumSTATPROPSTGVtbl = IEnumSTATPROPSTGVtbl {
    QueryInterface: Some(IEnumSTATPROPSTG_fnQueryInterface),
    AddRef: Some(IEnumSTATPROPSTG_fnAddRef),
    Release: Some(IEnumSTATPROPSTG_fnRelease),
    Next: Some(IEnumSTATPROPSTG_fnNext),
    Skip: Some(IEnumSTATPROPSTG_fnSkip),
    Reset: Some(IEnumSTATPROPSTG_fnReset),
    Clone: Some(IEnumSTATPROPSTG_fnClone),
};

// ---------------------------------------------------------------------------
// Format ID <-> name conversion
// ---------------------------------------------------------------------------

/// FmtIdToPropStgName [ole32.@]
///
/// `str` must be at least CCH_MAX_PROPSTG_NAME characters in length.
#[no_mangle]
pub unsafe extern "system" fn FmtIdToPropStgName(rfmtid: *const FMTID, str: LPOLESTR) -> HRESULT {
    static fmtMap: &[u8; 32] = b"abcdefghijklmnopqrstuvwxyz012345";

    TRACE!(b"%s, %p\n\0".as_ptr() as LPCSTR, debugstr_guid(rfmtid), str);

    if rfmtid.is_null() {
        return E_INVALIDARG;
    }
    if str.is_null() {
        return E_INVALIDARG;
    }

    if IsEqualGUID(&FMTID_SummaryInformation, rfmtid) {
        lstrcpyW(str, szSummaryInfo.as_ptr());
    } else if IsEqualGUID(&FMTID_DocSummaryInformation, rfmtid) {
        lstrcpyW(str, szDocSummaryInfo.as_ptr());
    } else if IsEqualGUID(&FMTID_UserDefinedProperties, rfmtid) {
        lstrcpyW(str, szDocSummaryInfo.as_ptr());
    } else {
        let fmtptr_start = rfmtid as *const BYTE;
        let fmtptr_end = fmtptr_start.add(core::mem::size_of::<FMTID>());
        let mut fmtptr = fmtptr_start;
        let mut pstr = str;
        let mut bitsRemaining: ULONG = BITS_PER_BYTE;

        *pstr = 5;
        pstr = pstr.add(1);

        while fmtptr < fmtptr_end {
            let mut i: ULONG = (*fmtptr as ULONG) >> (BITS_PER_BYTE - bitsRemaining);

            if bitsRemaining >= BITS_IN_CHARMASK {
                *pstr = fmtMap[(i & CHARMASK) as usize] as WCHAR;
                if bitsRemaining == BITS_PER_BYTE
                    && *pstr >= b'a' as WCHAR
                    && *pstr <= b'z' as WCHAR
                {
                    // C: `*pstr += 'A' - 'a';` — i.e. subtract 32.
                    *pstr = (*pstr).wrapping_sub(b'a' as WCHAR - b'A' as WCHAR);
                }
                pstr = pstr.add(1);
                bitsRemaining -= BITS_IN_CHARMASK;
                if bitsRemaining == 0 {
                    fmtptr = fmtptr.add(1);
                    bitsRemaining = BITS_PER_BYTE;
                }
            } else {
                fmtptr = fmtptr.add(1);
                if fmtptr < fmtptr_end {
                    i |= (*fmtptr as ULONG) << bitsRemaining;
                }
                *pstr = fmtMap[(i & CHARMASK) as usize] as WCHAR;
                pstr = pstr.add(1);
                bitsRemaining += BITS_PER_BYTE - BITS_IN_CHARMASK;
            }
        }
        *pstr = 0;
    }
    TRACE!(b"returning %s\n\0".as_ptr() as LPCSTR, debugstr_w(str));
    S_OK
}

/// PropStgNameToFmtId [ole32.@]
#[no_mangle]
pub unsafe extern "system" fn PropStgNameToFmtId(str: LPOLESTR, rfmtid: *mut FMTID) -> HRESULT {
    let mut hr: HRESULT = STG_E_INVALIDNAME;

    TRACE!(b"%s, %p\n\0".as_ptr() as LPCSTR, debugstr_w(str), rfmtid);

    if rfmtid.is_null() {
        return E_INVALIDARG;
    }
    if str.is_null() {
        return STG_E_INVALIDNAME;
    }

    if lstrcmpiW(str, szDocSummaryInfo.as_ptr()) == 0 {
        *rfmtid = FMTID_DocSummaryInformation;
        hr = S_OK;
    } else if lstrcmpiW(str, szSummaryInfo.as_ptr()) == 0 {
        *rfmtid = FMTID_SummaryInformation;
        hr = S_OK;
    } else {
        let mut bits: ULONG;
        // C: `BYTE *fmtptr = (BYTE *)rfmtid - 1;` (pre-incremented on first use)
        let mut fmtptr: *mut BYTE = (rfmtid as *mut BYTE).offset(-1);
        let mut pstr: LPCWSTR = str;

        memset(rfmtid as *mut c_void, 0, core::mem::size_of::<FMTID>());
        bits = 0;
        'end: {
            while bits < core::mem::size_of::<FMTID>() as ULONG * BITS_PER_BYTE {
                let bitsUsed: ULONG = bits % BITS_PER_BYTE;
                let bitsStored: ULONG;
                let mut wc: WCHAR;

                if bitsUsed == 0 {
                    fmtptr = fmtptr.offset(1);
                }
                pstr = pstr.offset(1);
                wc = (*pstr).wrapping_sub(b'A' as WCHAR);
                if wc > NUM_ALPHA_CHARS as WCHAR {
                    wc = wc.wrapping_add((b'A' as WCHAR).wrapping_sub(b'a' as WCHAR));
                    if wc > NUM_ALPHA_CHARS as WCHAR {
                        wc = wc.wrapping_add(
                            (b'a' as WCHAR)
                                .wrapping_sub(b'0' as WCHAR)
                                .wrapping_add(NUM_ALPHA_CHARS as WCHAR),
                        );
                        if wc > CHARMASK as WCHAR {
                            WARN!(b"invalid character (%d)\n\0".as_ptr() as LPCSTR, *pstr);
                            break 'end;
                        }
                    }
                }
                *fmtptr |= ((wc as ULONG) << bitsUsed) as BYTE;
                bitsStored = min(BITS_PER_BYTE - bitsUsed, BITS_IN_CHARMASK);
                if bitsStored < BITS_IN_CHARMASK {
                    wc >>= BITS_PER_BYTE - bitsUsed;
                    if bits + bitsStored
                        == core::mem::size_of::<FMTID>() as ULONG * BITS_PER_BYTE
                    {
                        if wc != 0 {
                            WARN!(b"extra bits\n\0".as_ptr() as LPCSTR);
                            break 'end;
                        }
                        break;
                    }
                    fmtptr = fmtptr.offset(1);
                    *fmtptr |= wc as BYTE;
                }

                bits += BITS_IN_CHARMASK;
            }
            hr = S_OK;
        }
    }

    // end:
    hr
}

#[no_mangle]
pub unsafe extern "system" fn StgConvertPropertyToVariant(
    prop: *const SERIALIZEDPROPERTYVALUE,
    CodePage: USHORT,
    pvar: *mut PROPVARIANT,
    pma: *mut c_void,
) -> BOOLEAN {
    let mut read_buffer: read_buffer = read_buffer { data: core::ptr::null_mut(), size: 0 };
    read_buffer.data = prop as *mut BYTE;
    read_buffer.size = !(0 as usize);
    let hr: HRESULT = PropertyStorage_ReadProperty(pvar, core::ptr::addr_of_mut!(read_buffer), 0 as usize, CodePage as UINT, pma);

    if hr < 0 {
        PropVariantInit(pvar);
    }

    return 0 as BOOLEAN;
}

/// stg_prop.c:2811 — a FIXME stub in the C too (returns NULL unconditionally).
/// rustconv dropped it entirely; restored here so the Rust TU covers the whole C TU.
#[no_mangle]
pub unsafe extern "system" fn StgConvertVariantToProperty(
    pvar: *const PROPVARIANT,
    CodePage: USHORT,
    pprop: *mut SERIALIZEDPROPERTYVALUE,
    pcb: *mut ULONG,
    pid: PROPID,
    fReserved: BOOLEAN,
    pcIndirect: *mut ULONG,
) -> *mut SERIALIZEDPROPERTYVALUE {
    FIXME!(
        b"%p,%d,%p,%p,%d,%d,%p\n\0".as_ptr() as LPCSTR,
        pvar,
        CodePage as core::ffi::c_uint,
        pprop,
        pcb,
        pid,
        fReserved as core::ffi::c_uint,
        pcIndirect,
    );

    core::ptr::null_mut()
}

#[no_mangle]
pub unsafe extern "system" fn StgCreatePropStg(
    unk: *mut IUnknown,
    fmt: *const FMTID,
    clsid: *const CLSID,
    flags: DWORD,
    reserved: DWORD,
    prop_stg: *mut *mut IPropertyStorage,
) -> HRESULT {
    let mut stg: *mut IStorage = core::ptr::null_mut();
    let mut stm: *mut IStream = core::ptr::null_mut();
    let mut r: HRESULT = 0;
    TRACE!(b"%p, %s, %s, %#lx, %ld, %p.\n\0".as_ptr() as LPCSTR, unk, debugstr_guid(fmt as *const _GUID), debugstr_guid(clsid as *const _GUID), flags, reserved, prop_stg);
    'end: {
        if fmt.is_null() || reserved != 0 {
            r = E_INVALIDARG;
            break 'end;
        }

        if flags & PROPSETFLAG_NONSIMPLE != 0 {
            r = IUnknown_QueryInterface(
                unk,
                &raw const IID_IStorage,
                &raw mut stg as *mut *mut ::core::ffi::c_void,
            );
            if r < 0 {
                break 'end;
            }
            FIXME!(b"PROPSETFLAG_NONSIMPLE not supported\n\0".as_ptr() as LPCSTR);
            IStorage_Release(stg);
            r = STG_E_INVALIDFLAG;
        } else {
            r = IUnknown_QueryInterface(
                unk,
                &raw const IID_IStream,
                &raw mut stm as *mut *mut ::core::ffi::c_void,
            );
            if r < 0 {
                break 'end;
            }
            r = PropertyStorage_ConstructEmpty(
                stm,
                fmt,
                clsid,
                flags,
                STGM_CREATE | STGM_READWRITE | STGM_SHARE_EXCLUSIVE,
                prop_stg,
            );
            IStream_Release(stm);
        }
    }
    TRACE!(b"returning %#lx\n\0".as_ptr() as LPCSTR, r);
    r
}

#[no_mangle]
pub unsafe extern "system" fn StgOpenPropStg(
    unk: *mut IUnknown,
    fmt: *const FMTID,
    flags: DWORD,
    reserved: DWORD,
    prop_stg: *mut *mut IPropertyStorage,
) -> HRESULT {
    let mut r: HRESULT;

    TRACE!(
        b"%p %s %08x %d %p\n\0".as_ptr() as LPCSTR,
        unk,
        debugstr_guid(fmt),
        flags,
        reserved,
        prop_stg,
    );

    'end: {
        if fmt.is_null() || reserved != 0 {
            r = E_INVALIDARG;
            break 'end;
        }

        if (flags & PROPSETFLAG_NONSIMPLE) != 0 {
            let mut stg: *mut IStorage = core::ptr::null_mut();

            r = IUnknown_QueryInterface(
                unk,
                core::ptr::addr_of!(IID_IStorage),
                core::ptr::addr_of_mut!(stg) as *mut *mut c_void,
            );
            if FAILED(r) {
                break 'end;
            }

            // FIXME: if (flags & PROPSETFLAG_NONSIMPLE), we need to open a storage,
            // not a stream.  For now, disallow it.
            FIXME!(b"PROPSETFLAG_NONSIMPLE not supported\n\0".as_ptr() as LPCSTR);
            IStorage_Release(stg);
            r = STG_E_INVALIDFLAG;
        } else {
            let mut stm: *mut IStream = core::ptr::null_mut();

            r = IUnknown_QueryInterface(
                unk,
                core::ptr::addr_of!(IID_IStream),
                core::ptr::addr_of_mut!(stm) as *mut *mut c_void,
            );
            if FAILED(r) {
                break 'end;
            }

            r = PropertyStorage_ConstructFromStream(
                stm,
                fmt,
                STGM_READWRITE | STGM_SHARE_EXCLUSIVE,
                prop_stg,
            );

            IStream_Release(stm);
        }
    }

    // end:
    TRACE!(b"returning 0x%08x\n\0".as_ptr() as LPCSTR, r);
    r
}
