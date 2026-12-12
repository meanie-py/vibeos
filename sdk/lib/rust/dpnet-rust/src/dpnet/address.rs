// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_50C513698848: [u16; 6] = [0x0025u16, 0x0073, 0x003D, 0x0025, 0x0073, 0x0000];
pub static RUSTCONV_WSTR_B453654C4149: [u16; 7] = [0x0025u16, 0x0073, 0x003D, 0x0025, 0x006C, 0x0064, 0x0000];
pub static RUSTCONV_WSTR_E593ADA8BBDB: [u16; 60] = [
    0x0025u16, 0x0073, 0x003D, 0x0025, 0x0025, 0x0037, 0x0042, 0x0025, 0x0030, 0x0038,
    0x0058, 0x002D, 0x0025, 0x0030, 0x0034, 0x0058, 0x002D, 0x0025, 0x0030, 0x0034,
    0x0058, 0x002D, 0x0025, 0x0030, 0x0032, 0x0058, 0x0025, 0x0030, 0x0032, 0x0058,
    0x002D, 0x0025, 0x0030, 0x0032, 0x0058, 0x0025, 0x0030, 0x0032, 0x0058, 0x0025,
    0x0030, 0x0032, 0x0058, 0x0025, 0x0030, 0x0032, 0x0058, 0x0025, 0x0030, 0x0032,
    0x0058, 0x0025, 0x0030, 0x0032, 0x0058, 0x0025, 0x0025, 0x0037, 0x0044, 0x0000,
];
pub static RUSTCONV_WSTR_E7DBA712ADCF: [u16; 7] = [0x0025u16, 0x0073, 0x003D, 0x0025, 0x0068, 0x0073, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub static DPNA_HEADER: [::core::ffi::c_ushort; 15] = unsafe {
    ::core::mem::transmute::<[u8; 30], [::core::ffi::c_ushort; 15]>(
        *b"x\0-\0d\0i\0r\0e\0c\0t\0p\0l\0a\0y\0:\0/\0\0\0",
    )
};

unsafe extern "C" fn add_component(This: *mut IDirectPlay8AddressImpl, item: *mut component) -> BOOL {
    if (*This).comp_count == (*This).comp_array_size {
        let mut temp: *mut *mut component = core::ptr::null_mut::<*mut component>();

        temp = realloc(
            (*This).components as *mut core::ffi::c_void,
            (core::mem::size_of::<*mut component>() as usize)
                .wrapping_mul((*This).comp_array_size as usize)
                .wrapping_mul(2 as usize),
        ) as *mut *mut component;
        if temp.is_null() {
            return (FALSE) as BOOL;
        }

        (*This).comp_array_size = (*This).comp_array_size.wrapping_mul(2);
        (*This).components = temp;
    }

    *(*This).components.offset((*This).comp_count as isize) = item;
    (*This).comp_count = (*This).comp_count.wrapping_add(1);

    return (TRUE) as BOOL;
}

unsafe extern "C" fn impl_from_IDirectPlay8Address(
    iface: *mut IDirectPlay8Address,
) -> *mut IDirectPlay8AddressImpl {
    return CONTAINING_RECORD!(iface, IDirectPlay8AddressImpl, IDirectPlay8Address_iface);
}
unsafe extern "system" fn IDirectPlay8AddressImpl_QueryInterface(iface: *mut IDirectPlay8Address, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown)) != false || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDirectPlay8Address)) != false {
        IUnknown_AddRef((iface).cast());
        *ppv = iface as *mut core::ffi::c_void;
        return DPN_OK;
    }

    WARN!("(%p)->(%s,%p),not found\n", iface, debugstr_guid(riid), ppv);
    return E_NOINTERFACE;
}

unsafe extern "system" fn IDirectPlay8AddressImpl_AddRef(iface: *mut IDirectPlay8Address) -> ULONG {
    let This: *mut IDirectPlay8AddressImpl = impl_from_IDirectPlay8Address(iface);
    let ref_0: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut i32) as ULONG;

    return ref_0;
}

unsafe extern "system" fn IDirectPlay8AddressImpl_Release(iface: *mut IDirectPlay8Address) -> ULONG {
    let mut This: *mut IDirectPlay8AddressImpl = impl_from_IDirectPlay8Address(iface);
    let mut ref_0: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*This).ref_) as *mut core::ffi::c_long,
    ) as ULONG;
    TRACE!("(%p) ref=%lu\n", This, ref_0);
    if ref_0 == 0 {
        let mut entry: *mut component = core::ptr::null_mut();
        let mut i: DWORD = 0;
        i = 0;
        while i < (*This).comp_count {
            entry = *(*This).components.offset(i as isize);
            match (*entry).type_ {
                DPNA_DATATYPE_STRING => {
                    free((*entry).data.string as *mut core::ffi::c_void);
                }
                DPNA_DATATYPE_STRING_ANSI => {
                    free((*entry).data.ansi as *mut core::ffi::c_void);
                }
                DPNA_DATATYPE_BINARY => {
                    free((*entry).data.binary as *mut core::ffi::c_void);
                }
                _ => {}
            }
            free((*entry).name as *mut core::ffi::c_void);
            free(entry as *mut core::ffi::c_void);
            i = i.wrapping_add(1);
        }
        free((*This).components as *mut core::ffi::c_void);
        free(This as *mut core::ffi::c_void);
    }
    return ref_0;
}

unsafe extern "C" fn debugstr_SP(id: *const GUID) -> *const ::core::ffi::c_char {
    static mut guids: [guid_info; 4] = [
        GE!(CLSID_DP8SP_IPX),
        GE!(CLSID_DP8SP_TCPIP),
        GE!(CLSID_DP8SP_SERIAL),
        GE!(CLSID_DP8SP_MODEM)
    ];
    let mut i: ::core::ffi::c_uint;

    if id.is_null() {
        return b"(null)\0" as *const u8 as *const ::core::ffi::c_char;
    }

    i = 0 as ::core::ffi::c_uint;
    while (i as usize) < ARRAY_SIZE!(guids) as usize {
        if IsEqualGUID!(id, guids[i as usize].guid) != false {
            return guids[i as usize].name;
        }
        i = i.wrapping_add(1);
    }
    /* if we didn't find it, act like standard debugstr_guid */
    return debugstr_guid(id);
}
unsafe extern "system" fn IDirectPlay8AddressImpl_BuildFromURLW(
    iface: *mut IDirectPlay8Address,
    pwszSourceURL: *mut WCHAR,
) -> HRESULT {
    let mut This: *mut IDirectPlay8AddressImpl = impl_from_IDirectPlay8Address(iface);
    TRACE!("(%p, %s): stub\n", This, debugstr_w(pwszSourceURL));
    return DPN_OK;
}
unsafe extern "system" fn IDirectPlay8AddressImpl_BuildFromURLA(
    mut iface: *mut IDirectPlay8Address,
    mut pszSourceURL: *mut CHAR,
) -> HRESULT {
    let mut This: *mut IDirectPlay8AddressImpl = impl_from_IDirectPlay8Address(iface);
    WINE_TRACE!("(%p, %s): stub\n", This, pszSourceURL);
    return DPN_OK;
}

unsafe extern "system" fn IDirectPlay8AddressImpl_Duplicate(
    iface: *mut IDirectPlay8Address,
    ppdpaNewAddress: *mut *mut IDirectPlay8Address,
) -> HRESULT {
    let mut This: *mut IDirectPlay8AddressImpl = impl_from_IDirectPlay8Address(iface);
    let mut dup: *mut IDirectPlay8Address = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    if ppdpaNewAddress.is_null() {
        return E_POINTER;
    }

    hr = DPNET_CreateDirectPlay8Address(
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        &raw const IID_IDirectPlay8Address,
        &raw mut dup as *mut LPVOID,
    );
    if hr == S_OK {
        let mut DupThis: *mut IDirectPlay8AddressImpl = impl_from_IDirectPlay8Address(dup);
        let mut i: DWORD;

        (*DupThis).SP_guid = (*This).SP_guid;
        (*DupThis).init = (*This).init;

        i = 0;
        while i < (*This).comp_count {
            let mut entry: *mut component = *(*This).components.offset(i as isize);

            match (*entry).type_ {
                DPNA_DATATYPE_DWORD => {
                    hr = IDirectPlay8Address_AddComponent(
                        dup,
                        (*entry).name,
                        &raw const (*entry).data.value as *const core::ffi::c_void,
                        (*entry).size,
                        (*entry).type_,
                    );
                }
                DPNA_DATATYPE_GUID => {
                    hr = IDirectPlay8Address_AddComponent(
                        dup,
                        (*entry).name,
                        &raw const (*entry).data.guid as *const core::ffi::c_void,
                        (*entry).size,
                        (*entry).type_,
                    );
                }
                DPNA_DATATYPE_STRING => {
                    hr = IDirectPlay8Address_AddComponent(
                        dup,
                        (*entry).name,
                        (*entry).data.string as *const core::ffi::c_void,
                        (*entry).size,
                        (*entry).type_,
                    );
                }
                DPNA_DATATYPE_STRING_ANSI => {
                    hr = IDirectPlay8Address_AddComponent(
                        dup,
                        (*entry).name,
                        (*entry).data.ansi as *const core::ffi::c_void,
                        (*entry).size,
                        (*entry).type_,
                    );
                }
                DPNA_DATATYPE_BINARY => {
                    hr = IDirectPlay8Address_AddComponent(
                        dup,
                        (*entry).name,
                        (*entry).data.binary,
                        (*entry).size,
                        (*entry).type_,
                    );
                }
                _ => {}
            }

            if hr != S_OK {
                IDirectPlay8Address_Release(dup);
                dup = core::ptr::null_mut();
                ERR!(
                    "Failed to copy component: %s - 0x%08lx\n",
                    debugstr_w((*entry).name),
                    hr
                );
                break;
            }
            i = i.wrapping_add(1);
        }

        *ppdpaNewAddress = dup;
    }

    return hr;
}

unsafe extern "system" fn IDirectPlay8AddressImpl_SetEqual(
    mut iface: *mut IDirectPlay8Address,
    mut pdpaAddress: *mut IDirectPlay8Address,
) -> HRESULT {
    let mut This: *mut IDirectPlay8AddressImpl = impl_from_IDirectPlay8Address(iface);
    TRACE!("(%p, %p): stub\n", This, pdpaAddress);
    return DPN_OK;
}
unsafe extern "system" fn IDirectPlay8AddressImpl_IsEqual(
    mut iface: *mut IDirectPlay8Address,
    mut pdpaAddress: *mut IDirectPlay8Address,
) -> HRESULT {
    let mut This: *mut IDirectPlay8AddressImpl = impl_from_IDirectPlay8Address(iface);
    WINE_TRACE!("(%p, %p): stub\n", This, pdpaAddress);
    return DPN_OK;
}

unsafe extern "system" fn IDirectPlay8AddressImpl_Clear(mut iface: *mut IDirectPlay8Address) -> HRESULT {
    let mut This: *mut IDirectPlay8AddressImpl = impl_from_IDirectPlay8Address(iface);
    WINE_TRACE!("(%p): stub\n", This);
    return DPN_OK;
}

unsafe extern "system" fn IDirectPlay8AddressImpl_GetURLW(iface: *mut IDirectPlay8Address, url: *mut WCHAR, length: *mut DWORD) -> HRESULT {
    let mut This: *mut IDirectPlay8AddressImpl = impl_from_IDirectPlay8Address(iface);
    let mut hr: HRESULT = DPNERR_BUFFERTOOSMALL;
    let mut i: i32;
    let mut buffer: [WCHAR; 1024] = [0; 1024];
    let mut position: i32 = 0;

    TRACE!("(%p, %p, %p)\n", This, url, length);

    if length.is_null() || (url.is_null() && *length != 0) {
        return DPNERR_INVALIDPOINTER;
    }

    i = 0;
    while (i as DWORD) < (*This).comp_count {
        let mut entry: *mut component = *(*This).components.offset(i as isize);

        if position != 0 {
            let fresh = position;
            position += 1;
            buffer[fresh as usize] = ';' as WCHAR;
        }

        match (*entry).type_ {
            DPNA_DATATYPE_GUID => {
                position += swprintf(
                    (core::ptr::addr_of_mut!(buffer) as *mut WCHAR).offset(position as isize),
                    ((ARRAY_SIZE!(buffer) as i32) - position) as usize,
                    RUSTCONV_WSTR_E593ADA8BBDB.as_ptr(),
                    (*entry).name,
                    (*entry).data.guid.Data1,
                    (*entry).data.guid.Data2 as i32,
                    (*entry).data.guid.Data3 as i32,
                    (*entry).data.guid.Data4[0 as usize] as i32,
                    (*entry).data.guid.Data4[1 as usize] as i32,
                    (*entry).data.guid.Data4[2 as usize] as i32,
                    (*entry).data.guid.Data4[3 as usize] as i32,
                    (*entry).data.guid.Data4[4 as usize] as i32,
                    (*entry).data.guid.Data4[5 as usize] as i32,
                    (*entry).data.guid.Data4[6 as usize] as i32,
                    (*entry).data.guid.Data4[7 as usize] as i32,
                );
            }
            DPNA_DATATYPE_STRING => {
                position += swprintf(
                    (core::ptr::addr_of_mut!(buffer) as *mut WCHAR).offset(position as isize),
                    ((ARRAY_SIZE!(buffer) as i32) - position) as usize,
                    RUSTCONV_WSTR_50C513698848.as_ptr(),
                    (*entry).name,
                    (*entry).data.string,
                );
            }
            DPNA_DATATYPE_DWORD => {
                position += swprintf(
                    (core::ptr::addr_of_mut!(buffer) as *mut WCHAR).offset(position as isize),
                    ((ARRAY_SIZE!(buffer) as i32) - position) as usize,
                    RUSTCONV_WSTR_B453654C4149.as_ptr(),
                    (*entry).name,
                    (*entry).data.value,
                );
            }
            DPNA_DATATYPE_STRING_ANSI => {
                position += swprintf(
                    (core::ptr::addr_of_mut!(buffer) as *mut WCHAR).offset(position as isize),
                    ((ARRAY_SIZE!(buffer) as i32) - position) as usize,
                    RUSTCONV_WSTR_E7DBA712ADCF.as_ptr(),
                    (*entry).name,
                    (*entry).data.ansi,
                );
            }
            DPNA_DATATYPE_BINARY | _ => {
                FIXME!("Unsupported type %ld\n", (*entry).type_);
            }
        }
        i += 1;
    }
    buffer[position as usize] = 0 as WCHAR;

    if !url.is_null()
        && *length >= (lstrlenW(core::ptr::addr_of_mut!(buffer) as *mut WCHAR as LPCWSTR)
            + lstrlenW(DPNA_HEADER.as_ptr() as LPCWSTR)
            + 1) as DWORD
    {
        lstrcpyW(url as LPWSTR, (DPNA_HEADER).as_ptr() as LPCWSTR);
        lstrcatW(url as LPWSTR, core::ptr::addr_of_mut!(buffer) as *mut WCHAR as LPCWSTR);
        hr = DPN_OK;
    }

    *length = (lstrlenW(core::ptr::addr_of_mut!(buffer) as *mut WCHAR as LPCWSTR)
        + lstrlenW(DPNA_HEADER.as_ptr() as LPCWSTR)
        + 1) as DWORD;

    return hr;
}

unsafe extern "system" fn IDirectPlay8AddressImpl_GetURLA(iface: *mut IDirectPlay8Address, url: *mut ::core::ffi::c_char, length: *mut DWORD) -> HRESULT {
    let mut This: *mut IDirectPlay8AddressImpl = impl_from_IDirectPlay8Address(iface);
    let mut hr: HRESULT = 0;
    let mut buffer: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    if length.is_null() || (url.is_null() && *length != 0 as DWORD) {
        return DPNERR_INVALIDPOINTER as HRESULT;
    }
    if !url.is_null() && *length != 0 {
        buffer = malloc((*length as usize).wrapping_mul(::core::mem::size_of::<WCHAR>())) as *mut WCHAR;
    }
    hr = IDirectPlay8Address_GetURLW(iface, buffer, length);
    if hr == DPN_OK as HRESULT {
        let mut size: DWORD = 0;
        size = WideCharToMultiByte(
            CP_ACP as UINT,
            0 as DWORD,
            buffer as LPCWSTR,
            -(1 as ::core::ffi::c_int),
            ::core::ptr::null_mut::<CHAR>(),
            0 as ::core::ffi::c_int,
            ::core::ptr::null::<CHAR>(),
            ::core::ptr::null_mut::<BOOL>(),
        ) as DWORD;
        if size <= *length {
            WideCharToMultiByte(
                CP_ACP as UINT,
                0 as DWORD,
                buffer as LPCWSTR,
                -(1 as ::core::ffi::c_int),
                url as LPSTR,
                *length as ::core::ffi::c_int,
                ::core::ptr::null::<CHAR>(),
                ::core::ptr::null_mut::<BOOL>(),
            );
        } else {
            *length = size;
            hr = DPNERR_BUFFERTOOSMALL as HRESULT;
        }
    }
    free(buffer as *mut ::core::ffi::c_void);
    return hr;
}

unsafe extern "system" fn IDirectPlay8AddressImpl_GetSP(iface: *mut IDirectPlay8Address, pguidSP: *mut GUID) -> HRESULT {
    let mut This: *mut IDirectPlay8AddressImpl = impl_from_IDirectPlay8Address(iface);

    if pguidSP.is_null() {
        return DPNERR_INVALIDPOINTER;
    }
    if (*This).init == 0 {
        return DPNERR_DOESNOTEXIST;
    }
    *pguidSP = (*This).SP_guid;
    return DPN_OK;
}

unsafe extern "system" fn IDirectPlay8AddressImpl_GetUserData(iface: *mut IDirectPlay8Address, pvUserData: LPVOID, pdwBufferSize: *mut DWORD) -> HRESULT {
    let mut This: *mut IDirectPlay8AddressImpl = impl_from_IDirectPlay8Address(iface);
    TRACE!("(%p): stub\n", This);
    return DPN_OK;
}
unsafe extern "system" fn IDirectPlay8AddressImpl_SetSP(
    mut iface: *mut IDirectPlay8Address,
    pguidSP: *const GUID,
) -> HRESULT {
    let mut This: *mut IDirectPlay8AddressImpl = impl_from_IDirectPlay8Address(iface);
    WINE_TRACE!("(%p, %s)\n", iface, debugstr_SP(pguidSP));
    if pguidSP.is_null() {
        return DPNERR_INVALIDPOINTER;
    }
    (*This).init = (TRUE as i32);
    (*This).SP_guid = *pguidSP;

    IDirectPlay8Address_AddComponent(
        iface,
        DPNA_KEY_PROVIDER.as_ptr(),
        core::ptr::addr_of_mut!((*This).SP_guid) as *const core::ffi::c_void,
        core::mem::size_of::<GUID>() as DWORD,
        DPNA_DATATYPE_GUID,
    );

    return DPN_OK;
}
unsafe extern "system" fn IDirectPlay8AddressImpl_SetUserData(
    mut iface: *mut IDirectPlay8Address,
    pvUserData: *const ::core::ffi::c_void,
    dwDataSize: DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlay8AddressImpl = impl_from_IDirectPlay8Address(iface);
    WINE_TRACE!("(%p): stub\n", This);
    return DPN_OK;
}

unsafe extern "system" fn IDirectPlay8AddressImpl_GetNumComponents(
    iface: *mut IDirectPlay8Address,
    pdwNumComponents: *mut DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlay8AddressImpl = impl_from_IDirectPlay8Address(iface);

    if pdwNumComponents.is_null() {
        return DPNERR_INVALIDPOINTER;
    }

    *pdwNumComponents = (*This).comp_count;

    return DPN_OK;
}
unsafe extern "system" fn IDirectPlay8AddressImpl_GetComponentByName(
    mut iface: *mut IDirectPlay8Address,
    pwszName: *const WCHAR,
    mut pvBuffer: *mut ::core::ffi::c_void,
    mut pdwBufferSize: *mut DWORD,
    mut pdwDataType: *mut DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlay8AddressImpl = impl_from_IDirectPlay8Address(iface);
    let mut entry: *mut component = ::core::ptr::null_mut::<component>();
    let mut i: DWORD = 0;
    WINE_TRACE!("(%p)->(%s %p %p %p)\n", This, debugstr_w(pwszName), pvBuffer, pdwBufferSize, pdwDataType);
    if pwszName.is_null()
        || pdwBufferSize.is_null()
        || pdwDataType.is_null()
        || pvBuffer.is_null() && *pdwBufferSize != 0
    {
        return E_POINTER;
    }
    i = 0 as DWORD;
    while i < (*This).comp_count {
        entry = *(*This).components.offset(i as isize);
        if lstrcmpW(pwszName as LPCWSTR, (*entry).name as LPCWSTR)
            == 0
        {
            WINE_TRACE!("Found %s\n", debugstr_w(pwszName));
            if *pdwBufferSize < (*entry).size {
                *pdwBufferSize = (*entry).size;
                return DPNERR_BUFFERTOOSMALL;
            }
            *pdwBufferSize = (*entry).size;
            *pdwDataType = (*entry).type_;
            match (*entry).type_ {
                DPNA_DATATYPE_DWORD => {
                    memcpy(
                        pvBuffer,
                        &raw mut (*entry).data.value as *const ::core::ffi::c_void,
                        ::core::mem::size_of::<DWORD>() as size_t,
                    );
                }
                DPNA_DATATYPE_GUID => {
                    memcpy(
                        pvBuffer,
                        &raw mut (*entry).data.guid as *const ::core::ffi::c_void,
                        ::core::mem::size_of::<GUID>() as size_t,
                    );
                }
                DPNA_DATATYPE_STRING => {
                    memcpy(
                        pvBuffer,
                        (*entry).data.string as *const ::core::ffi::c_void,
                        (*entry).size as size_t,
                    );
                }
                DPNA_DATATYPE_STRING_ANSI => {
                    memcpy(
                        pvBuffer,
                        (*entry).data.ansi as *const ::core::ffi::c_void,
                        (*entry).size as size_t,
                    );
                }
                DPNA_DATATYPE_BINARY => {
                    memcpy(pvBuffer, (*entry).data.binary, (*entry).size as size_t);
                }
                _ => {}
            }
            return S_OK;
        }
        i = i.wrapping_add(1);
    }
    return DPNERR_DOESNOTEXIST;
}

unsafe extern "system" fn IDirectPlay8AddressImpl_GetComponentByIndex(
    iface: *mut IDirectPlay8Address,
    dwComponentID: DWORD,
    pwszName: *mut WCHAR,
    pdwNameLen: *mut DWORD,
    pvBuffer: *mut ::core::ffi::c_void,
    pdwBufferSize: *mut DWORD,
    pdwDataType: *mut DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlay8AddressImpl = impl_from_IDirectPlay8Address(iface);
    let mut entry: *mut component;
    let mut namesize: ::core::ffi::c_int;

    if pdwNameLen.is_null() || pdwBufferSize.is_null() || pdwDataType.is_null() {
        WARN!("Invalid buffer (%p, %p, %p)\n", pdwNameLen, pdwBufferSize, pdwDataType);
        return DPNERR_INVALIDPOINTER;
    }

    // Diverges from the C: its `dwComponentID > comp_count` lets index == comp_count
    // through and reads one past the component array.
    if dwComponentID >= (*This).comp_count {
        WARN!("dwComponentID out of range\n");
        return DPNERR_DOESNOTEXIST;
    }

    entry = *(*This).components.offset(dwComponentID as isize);

    namesize = lstrlenW((*entry).name as LPCWSTR) as ::core::ffi::c_int;
    if *pdwBufferSize < (*entry).size || *pdwNameLen < namesize as DWORD {
        WARN!("Buffer too small\n");

        *pdwNameLen = (namesize + 1) as DWORD;
        *pdwBufferSize = (*entry).size;
        *pdwDataType = (*entry).type_;
        return DPNERR_BUFFERTOOSMALL;
    }

    if pwszName.is_null() || pvBuffer.is_null() {
        WARN!("Invalid buffer (%p, %p)\n", pwszName, pvBuffer);
        return DPNERR_INVALIDPOINTER;
    }

    lstrcpyW(pwszName as LPWSTR, (*entry).name as LPCWSTR);

    *pdwNameLen = (namesize + 1) as DWORD;
    *pdwBufferSize = (*entry).size;
    *pdwDataType = (*entry).type_;

    match (*entry).type_ {
        DPNA_DATATYPE_DWORD => {
            *(pvBuffer as *mut DWORD) = (*entry).data.value;
        }
        DPNA_DATATYPE_GUID => {
            *(pvBuffer as *mut GUID) = (*entry).data.guid;
        }
        DPNA_DATATYPE_STRING => {
            memcpy(
                pvBuffer,
                (*entry).data.string as *const ::core::ffi::c_void,
                (*entry).size as size_t,
            );
        }
        DPNA_DATATYPE_STRING_ANSI => {
            memcpy(
                pvBuffer,
                (*entry).data.ansi as *const ::core::ffi::c_void,
                (*entry).size as size_t,
            );
        }
        DPNA_DATATYPE_BINARY => {
            memcpy(pvBuffer, (*entry).data.binary, (*entry).size as size_t);
        }
        _ => {}
    }

    return S_OK;
}

unsafe extern "system" fn IDirectPlay8AddressImpl_AddComponent(
    iface: *mut IDirectPlay8Address,
    pwszName: *const WCHAR,
    lpvData: *const ::core::ffi::c_void,
    dwDataSize: DWORD,
    dwDataType: DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlay8AddressImpl = impl_from_IDirectPlay8Address(iface);
    let mut entry: *mut component = ::core::ptr::null_mut::<component>();
    let mut found: BOOL = (FALSE) as BOOL;
    let mut i: DWORD = 0;

    // Diverges from the C: a NULL name is lstrcmpW'd and wcsdup'd there (a crash);
    // it is the same DPNERR_INVALIDPOINTER as NULL data here.
    if lpvData.is_null() || pwszName.is_null() {
        return DPNERR_INVALIDPOINTER;
    }

    match dwDataType {
        DPNA_DATATYPE_DWORD => {
            if ::core::mem::size_of::<DWORD>() as usize != dwDataSize as usize {
                WARN!("Invalid DWORD size, returning DPNERR_INVALIDPARAM\n");
                return DPNERR_INVALIDPARAM;
            }
        }
        DPNA_DATATYPE_GUID => {
            if ::core::mem::size_of::<GUID>() as usize != dwDataSize as usize {
                WARN!("Invalid GUID size, returning DPNERR_INVALIDPARAM\n");
                return DPNERR_INVALIDPARAM;
            }
        }
        DPNA_DATATYPE_STRING => {
            if ((lstrlenW(lpvData as *mut WCHAR as LPCWSTR) + 1) as usize)
                .wrapping_mul(::core::mem::size_of::<WCHAR>() as usize)
                != dwDataSize as usize
            {
                WARN!("Invalid STRING size, returning DPNERR_INVALIDPARAM\n");
                return DPNERR_INVALIDPARAM;
            }
        }
        DPNA_DATATYPE_STRING_ANSI => {
            if strlen(lpvData as *const CHAR).wrapping_add(1 as usize)
                != dwDataSize as usize
            {
                WARN!("Invalid ANSI size, returning DPNERR_INVALIDPARAM\n");
                return DPNERR_INVALIDPARAM;
            }
        }
        _ => {}
    }

    i = 0 as DWORD;
    while i < (*This).comp_count {
        entry = *(*This).components.offset(i as isize);
        if lstrcmpW(pwszName as LPCWSTR, (*entry).name as LPCWSTR) == 0 {
            found = TRUE as BOOL;
            if (*entry).type_ == DPNA_DATATYPE_STRING_ANSI as DWORD {
                free((*entry).data.ansi as *mut ::core::ffi::c_void);
            } else if (*entry).type_ == DPNA_DATATYPE_STRING as DWORD {
                free((*entry).data.string as *mut ::core::ffi::c_void);
            } else if (*entry).type_ == DPNA_DATATYPE_BINARY as DWORD {
                free((*entry).data.binary);
            }
            break;
        } else {
            i = i.wrapping_add(1);
        }
    }

    if found == 0 {
        /* Create a new one */
        entry = malloc(::core::mem::size_of::<component>() as usize) as *mut component;
        if entry.is_null() {
            return E_OUTOFMEMORY;
        }

        (*entry).name = wcsdup(pwszName as *const WCHAR) as *mut WCHAR;
        if (*entry).name.is_null() {
            free(entry as *mut ::core::ffi::c_void);
            return E_OUTOFMEMORY;
        }

        if add_component(This, entry) == 0 {
            free((*entry).name as *mut ::core::ffi::c_void);
            free(entry as *mut ::core::ffi::c_void);
            return E_OUTOFMEMORY;
        }
    }

    match dwDataType {
        DPNA_DATATYPE_DWORD => {
            (*entry).data.value = *(lpvData as *const DWORD);
        }
        DPNA_DATATYPE_GUID => {
            (*entry).data.guid = *(lpvData as *const GUID);
        }
        DPNA_DATATYPE_STRING => {
            (*entry).data.string = wcsdup(lpvData as *mut WCHAR) as *mut WCHAR;
        }
        DPNA_DATATYPE_STRING_ANSI => {
            (*entry).data.ansi = strdup(lpvData as *mut ::core::ffi::c_char) as *mut ::core::ffi::c_char;
        }
        DPNA_DATATYPE_BINARY => {
            (*entry).data.binary = malloc(dwDataSize as usize);
            memcpy((*entry).data.binary, lpvData, dwDataSize as usize);
        }
        _ => {}
    }

    (*entry).type_ = dwDataType;
    (*entry).size = dwDataSize;

    return DPN_OK;
}

unsafe extern "system" fn IDirectPlay8AddressImpl_GetDevice(iface: *mut IDirectPlay8Address, pDevGuid: *mut GUID) -> HRESULT {
    let mut This: *mut IDirectPlay8AddressImpl = impl_from_IDirectPlay8Address(iface);
    return DPN_OK;
}

unsafe extern "system" fn IDirectPlay8AddressImpl_SetDevice(
    mut iface: *mut IDirectPlay8Address,
    devGuid: *const GUID,
) -> HRESULT {
    let mut This: *mut IDirectPlay8AddressImpl = impl_from_IDirectPlay8Address(iface);
    WINE_TRACE!("(%p, %s): stub\n", This, debugstr_guid(devGuid as *const _GUID));
    return DPN_OK;
}

unsafe extern "system" fn IDirectPlay8AddressImpl_BuildFromDirectPlay4Address(iface: *mut IDirectPlay8Address, pvAddress: *mut core::ffi::c_void, dwDataSize: DWORD) -> HRESULT {
    let This: *mut IDirectPlay8AddressImpl = impl_from_IDirectPlay8Address(iface);
    TRACE!("(%p): stub\n", This);
    return DPN_OK;
}
#[no_mangle]
pub unsafe extern "C" fn DPNET_CreateDirectPlay8Address(mut iface: LPCLASSFACTORY, mut pUnkOuter: LPUNKNOWN, riid: *const IID, mut ppobj: *mut LPVOID) -> HRESULT {
    let mut client: *mut IDirectPlay8AddressImpl = core::ptr::null_mut::<IDirectPlay8AddressImpl>();
    let mut ret: HRESULT = 0;
    WINE_TRACE!("(%p, %s, %p)\n", pUnkOuter, debugstr_guid(riid as *const _GUID), ppobj);
    *ppobj = core::ptr::null_mut();
    client = calloc(
        1,
        core::mem::size_of::<IDirectPlay8AddressImpl>() as size_t,
    ) as *mut IDirectPlay8AddressImpl;
    if client.is_null() {
        return E_OUTOFMEMORY;
    }
    (*client).IDirectPlay8Address_iface.lpVtbl =
        &raw const DirectPlay8Address_Vtbl as *const IDirectPlay8AddressVtbl;
    (*client).ref_ = 1 as LONG;
    (*client).comp_array_size = 4 as DWORD;
    (*client).components = malloc(
        (core::mem::size_of::<*mut component>() as size_t)
            .wrapping_mul((*client).comp_array_size as size_t),
    ) as *mut *mut component;
    if (*client).components.is_null() {
        free(client as *mut ::core::ffi::c_void);
        return E_OUTOFMEMORY;
    }
    ret = IDirectPlay8AddressImpl_QueryInterface(
        &raw mut (*client).IDirectPlay8Address_iface,
        riid,
        ppobj as *mut *mut ::core::ffi::c_void,
    );
    IDirectPlay8AddressImpl_Release(&raw mut (*client).IDirectPlay8Address_iface);
    return ret;
}

// COM vtable tables — generated from address.c by vtbl_gen.py
/// address.c:668 `static const IDirectPlay8AddressVtbl DirectPlay8Address_Vtbl`  (slot order: rust:types_amd64.rs)
pub static DirectPlay8Address_Vtbl: IDirectPlay8AddressVtbl = IDirectPlay8AddressVtbl {
    QueryInterface: Some(IDirectPlay8AddressImpl_QueryInterface),
    AddRef: Some(IDirectPlay8AddressImpl_AddRef),
    Release: Some(IDirectPlay8AddressImpl_Release),
    BuildFromURLW: Some(IDirectPlay8AddressImpl_BuildFromURLW),
    BuildFromURLA: Some(IDirectPlay8AddressImpl_BuildFromURLA),
    Duplicate: Some(IDirectPlay8AddressImpl_Duplicate),
    SetEqual: Some(IDirectPlay8AddressImpl_SetEqual),
    IsEqual: Some(IDirectPlay8AddressImpl_IsEqual),
    Clear: Some(IDirectPlay8AddressImpl_Clear),
    GetURLW: Some(IDirectPlay8AddressImpl_GetURLW),
    GetURLA: Some(IDirectPlay8AddressImpl_GetURLA),
    GetSP: Some(IDirectPlay8AddressImpl_GetSP),
    GetUserData: Some(IDirectPlay8AddressImpl_GetUserData),
    SetSP: Some(IDirectPlay8AddressImpl_SetSP),
    SetUserData: Some(IDirectPlay8AddressImpl_SetUserData),
    GetNumComponents: Some(IDirectPlay8AddressImpl_GetNumComponents),
    GetComponentByName: Some(IDirectPlay8AddressImpl_GetComponentByName),
    GetComponentByIndex: Some(IDirectPlay8AddressImpl_GetComponentByIndex),
    AddComponent: Some(IDirectPlay8AddressImpl_AddComponent),
    GetDevice: Some(IDirectPlay8AddressImpl_GetDevice),
    SetDevice: Some(IDirectPlay8AddressImpl_SetDevice),
    BuildFromDirectPlay4Address: Some(IDirectPlay8AddressImpl_BuildFromDirectPlay4Address),
};
