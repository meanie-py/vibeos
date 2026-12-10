use crate::prelude::*;
use core::ffi::c_void;

unsafe extern "C" fn impl_from_IDxDiagContainer(iface: *mut IDxDiagContainer) -> *mut IDxDiagContainerImpl {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(IDxDiagContainerImpl, IDxDiagContainer_iface)) as *mut IDxDiagContainerImpl;
}
unsafe extern "system" fn IDxDiagContainerImpl_QueryInterface(iface: *mut IDxDiagContainer, riid: *const IID, ppobj: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut IDxDiagContainerImpl = impl_from_IDxDiagContainer(iface);

    if ppobj.is_null() {
        return E_INVALIDARG;
    }

    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown))
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDxDiagContainer))
    {
        IUnknown_AddRef((iface).cast());
        *ppobj = core::ptr::addr_of_mut!((*This).IDxDiagContainer_iface) as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!("(%p)->(%s,%p),not found\n", This, debugstr_guid(riid), ppobj);
    *ppobj = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn IDxDiagContainerImpl_AddRef(iface: *mut IDxDiagContainer) -> ULONG {
    let mut This: *mut IDxDiagContainerImpl = impl_from_IDxDiagContainer(iface);
    let mut refCount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as ULONG;
    if (*__wine_dbch___default).flags as i32 & (1i32 << __WINE_DBCL_TRACE as i32) != 0 {
        TRACE!("(%p)->(ref before=%lu)\n", This, refCount.wrapping_sub(1 as ULONG));
    }
    DXDIAGN_LockModule();
    return refCount;
}

unsafe extern "system" fn IDxDiagContainerImpl_Release(mut iface: *mut IDxDiagContainer) -> ULONG {
    let mut This: *mut IDxDiagContainerImpl = impl_from_IDxDiagContainer(iface);
    let mut refCount: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*This).ref_) as *mut LONG,
    ) as ULONG;
    WINE_TRACE!("(%p)->(ref before=%lu)\n", This, refCount.wrapping_add(1 as ULONG));
    if refCount == 0 {
        IDxDiagProvider_Release((*This).pProv);
        HeapFree(GetProcessHeap(), 0, This as PVOID);
    }
    DXDIAGN_UnlockModule();
    return refCount;
}

unsafe extern "system" fn IDxDiagContainerImpl_GetNumberOfChildContainers(
    mut iface: *mut IDxDiagContainer,
    mut pdwCount: *mut DWORD,
) -> HRESULT {
    let mut This: *mut IDxDiagContainerImpl = impl_from_IDxDiagContainer(iface);
    if pdwCount.is_null() {
        return E_INVALIDARG;
    }
    *pdwCount = (*(*This).cont).nSubContainers;
    return S_OK;
}

unsafe extern "system" fn IDxDiagContainerImpl_EnumChildContainerNames(
    iface: *mut IDxDiagContainer,
    dwIndex: DWORD,
    pwszContainer: LPWSTR,
    cchContainer: DWORD,
) -> HRESULT {
    let This: *mut IDxDiagContainerImpl = impl_from_IDxDiagContainer(iface);
    let mut p: *mut IDxDiagContainerImpl_Container = core::ptr::null_mut();
    let mut i: DWORD = 0;

    if pwszContainer.is_null() || 0 == cchContainer {
        return E_INVALIDARG;
    }

    p = ((*(*This).cont).subContainers.next as *mut u8).offset(
        -(core::mem::offset_of!(IDxDiagContainerImpl_Container, entry) as isize),
    ) as *mut IDxDiagContainerImpl_Container;
    while core::ptr::addr_of_mut!((*p).entry)
        != core::ptr::addr_of_mut!((*(*This).cont).subContainers)
    {
        if dwIndex == i {
            lstrcpynW(pwszContainer, (*p).contName as LPCWSTR, cchContainer as i32);
            return if cchContainer <= lstrlenW((*p).contName as LPCWSTR) as DWORD {
                DXDIAG_E_INSUFFICIENT_BUFFER
            } else {
                S_OK
            };
        }
        i = i.wrapping_add(1);
        p = ((*p).entry.next as *mut u8).offset(
            -(core::mem::offset_of!(IDxDiagContainerImpl_Container, entry) as isize),
        ) as *mut IDxDiagContainerImpl_Container;
    }

    *pwszContainer = '\0' as i32 as WCHAR;
    return E_INVALIDARG;
}

unsafe extern "C" fn IDxDiagContainerImpl_GetChildContainerInternal(
    mut cont: *mut IDxDiagContainerImpl_Container,
    mut pwszContainer: LPCWSTR,
    mut subcont: *mut *mut IDxDiagContainerImpl_Container,
) -> HRESULT {
    let mut p: *mut IDxDiagContainerImpl_Container =
        ::core::ptr::null_mut::<IDxDiagContainerImpl_Container>();
    p = ((*cont).subContainers.next as *mut u8).sub(
        core::mem::offset_of!(IDxDiagContainerImpl_Container, entry),
    ) as *mut IDxDiagContainerImpl_Container;
    while &raw mut (*p).entry != &raw mut (*cont).subContainers {
        if 0 == lstrcmpW((*p).contName as LPCWSTR, pwszContainer) {
            *subcont = p;
            return S_OK;
        }
        p = ((*p).entry.next as *mut u8).sub(
            core::mem::offset_of!(IDxDiagContainerImpl_Container, entry),
        ) as *mut IDxDiagContainerImpl_Container;
    }
    return E_INVALIDARG;
}

unsafe extern "system" fn IDxDiagContainerImpl_GetChildContainer(
    iface: *mut IDxDiagContainer,
    pwszContainer: LPCWSTR,
    ppInstance: *mut *mut IDxDiagContainer,
) -> HRESULT {
    let mut This: *mut IDxDiagContainerImpl = impl_from_IDxDiagContainer(iface);
    let mut pContainer: *mut IDxDiagContainerImpl_Container = (*This).cont;
    let mut tmp: LPWSTR = core::ptr::null_mut();
    let mut orig_tmp: LPWSTR = core::ptr::null_mut();
    let mut tmp_len: INT = 0;
    let mut cur: *mut WCHAR = core::ptr::null_mut();
    let mut hr: HRESULT = E_INVALIDARG;

    TRACE!("(%p, %s, %p)\n", iface, debugstr_w(pwszContainer as *const WCHAR), ppInstance);

    if core::ptr::null_mut::<*mut IDxDiagContainer>() == ppInstance || core::ptr::null::<WCHAR>() == pwszContainer as *const WCHAR {
        return E_INVALIDARG;
    }

    *ppInstance = core::ptr::null_mut();

    tmp_len = lstrlenW(pwszContainer) + 1;
    orig_tmp = HeapAlloc(
        GetProcessHeap(),
        0 as DWORD,
        (tmp_len as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T),
    ) as LPWSTR;
    tmp = orig_tmp;
    if tmp.is_null() {
        return E_FAIL;
    }
    lstrcpynW(tmp, pwszContainer, tmp_len);

    'out: {
        /* special handling for an empty string and leaf container */
        if *tmp.offset(0 as isize) == 0
            && list_empty(core::ptr::addr_of_mut!((*pContainer).subContainers)) != 0
        {
            hr = DXDiag_CreateDXDiagContainer(
                core::ptr::addr_of!(IID_IDxDiagContainer),
                pContainer,
                (*This).pProv,
                ppInstance as *mut LPVOID,
            );
            if hr >= 0 {
                TRACE!("Succeeded in getting the container instance\n");
            }
            break 'out;
        }

        cur = wcschr(tmp as *const wchar_t, '.' as i32 as wchar_t) as *mut WCHAR;
        while !cur.is_null() {
            *cur = 0; /* cut tmp string to '.' */
            if *cur.offset(1 as isize) == 0 {
                break; /* Account for a lone terminating period, as in "cont1.cont2.". */
            }

            hr = IDxDiagContainerImpl_GetChildContainerInternal(pContainer, tmp, core::ptr::addr_of_mut!(pContainer));
            if hr < 0 {
                break 'out;
            }
            cur = cur.offset(1); /* go after '.' (just replaced by \0) */
            tmp = cur;
            cur = wcschr(tmp as *const wchar_t, '.' as i32 as wchar_t) as *mut WCHAR;
        }

        hr = IDxDiagContainerImpl_GetChildContainerInternal(pContainer, tmp, core::ptr::addr_of_mut!(pContainer));
        if hr >= 0 {
            hr = DXDiag_CreateDXDiagContainer(
                core::ptr::addr_of!(IID_IDxDiagContainer),
                pContainer,
                (*This).pProv,
                ppInstance as *mut LPVOID,
            );
            if hr >= 0 {
                TRACE!("Succeeded in getting the container instance\n");
            }
        }
    }

    HeapFree(GetProcessHeap(), 0 as DWORD, orig_tmp as PVOID);
    return hr;
}

unsafe extern "system" fn IDxDiagContainerImpl_GetNumberOfProps(
    iface: *mut IDxDiagContainer,
    pdwCount: *mut DWORD,
) -> HRESULT {
    let mut This: *mut IDxDiagContainerImpl = impl_from_IDxDiagContainer(iface);
    WINE_TRACE!("(%p)\n", iface);
    if pdwCount.is_null() {
        return E_INVALIDARG;
    }
    *pdwCount = (*(*This).cont).nProperties;
    return S_OK;
}
unsafe extern "system" fn IDxDiagContainerImpl_EnumPropNames(
    mut iface: *mut IDxDiagContainer,
    mut dwIndex: DWORD,
    mut pwszPropName: LPWSTR,
    mut cchPropName: DWORD,
) -> HRESULT {
    let mut This: *mut IDxDiagContainerImpl = impl_from_IDxDiagContainer(iface);
    let mut p: *mut IDxDiagContainerImpl_Property = core::ptr::null_mut::<IDxDiagContainerImpl_Property>();
    let mut i: DWORD = 0;

    TRACE!(
        "(%p, %lu, %p, %lu)\n",
        iface,
        dwIndex,
        pwszPropName,
        cchPropName
    );

    if pwszPropName.is_null() || 0 == cchPropName {
        return E_INVALIDARG;
    }

    p = ((*(*This).cont).properties.next as *mut u8)
        .offset(-(core::mem::offset_of!(IDxDiagContainerImpl_Property, entry) as isize))
        as *mut IDxDiagContainerImpl_Property;
    while core::ptr::addr_of_mut!((*p).entry) != core::ptr::addr_of_mut!((*(*This).cont).properties) {
        if dwIndex == i {
            TRACE!(
                "Found property name %s, copying string\n",
                debugstr_w((*p).propName)
            );
            lstrcpynW(
                pwszPropName,
                (*p).propName as LPCWSTR,
                cchPropName as i32,
            );
            return if cchPropName <= lstrlenW((*p).propName as LPCWSTR) as DWORD {
                DXDIAG_E_INSUFFICIENT_BUFFER
            } else {
                S_OK
            };
        }
        i = i.wrapping_add(1);
        p = ((*p).entry.next as *mut u8)
            .offset(-(core::mem::offset_of!(IDxDiagContainerImpl_Property, entry) as isize))
            as *mut IDxDiagContainerImpl_Property;
    }

    TRACE!("Failed to find property name at specified index\n");
    return E_INVALIDARG;
}

unsafe extern "system" fn IDxDiagContainerImpl_GetProp(
    mut iface: *mut IDxDiagContainer,
    mut pwszPropName: LPCWSTR,
    mut pvarProp: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut IDxDiagContainerImpl = impl_from_IDxDiagContainer(iface);
    let mut p: *mut IDxDiagContainerImpl_Property =
        ::core::ptr::null_mut::<IDxDiagContainerImpl_Property>();
    WINE_TRACE!("(%p, %s, %p)\n", iface, debugstr_w(pwszPropName as *const WCHAR), pvarProp);
    if pvarProp.is_null() || pwszPropName.is_null() {
        return E_INVALIDARG;
    }
    p = ((*(*This).cont).properties.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(IDxDiagContainerImpl_Property, entry)
            as ::core::ffi::c_ulonglong as isize),
    ) as *mut IDxDiagContainerImpl_Property;
    while &raw mut (*p).entry != &raw mut (*(*This).cont).properties {
        if 0 == lstrcmpW((*p).propName as LPCWSTR, pwszPropName) {
            VariantInit(pvarProp);
            return VariantCopy(pvarProp as *mut VARIANTARG, &raw mut (*p).vProp);
        }
        p = ((*p).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(IDxDiagContainerImpl_Property, entry)
                as ::core::ffi::c_ulonglong as isize),
        ) as *mut IDxDiagContainerImpl_Property;
    }
    return E_INVALIDARG;
}
#[no_mangle]
pub unsafe extern "C" fn DXDiag_CreateDXDiagContainer(riid: *const IID, cont: *mut IDxDiagContainerImpl_Container, pProv: *mut IDxDiagProvider, ppobj: *mut LPVOID) -> HRESULT {
    let mut container: *mut IDxDiagContainerImpl = core::ptr::null_mut();

    container = HeapAlloc(GetProcessHeap(), 0, core::mem::size_of::<IDxDiagContainerImpl>() as SIZE_T) as *mut IDxDiagContainerImpl;
    if container.is_null() {
        *ppobj = core::ptr::null_mut();
        return E_OUTOFMEMORY;
    }
    (*container).IDxDiagContainer_iface.lpVtbl = core::ptr::addr_of!(DxDiagContainer_Vtbl) as *const IDxDiagContainerVtbl;
    (*container).ref_ = 0;
    (*container).cont = cont;
    (*container).pProv = pProv;
    IDxDiagProvider_AddRef(pProv);
    return IDxDiagContainerImpl_QueryInterface(core::ptr::addr_of_mut!((*container).IDxDiagContainer_iface), riid, ppobj as *mut *mut core::ffi::c_void);
}

// COM vtable tables — generated from container.c by vtbl_gen.py
/// container.c:261 `static const IDxDiagContainerVtbl DxDiagContainer_Vtbl`  (slot order: rust:types_amd64.rs)
pub static DxDiagContainer_Vtbl: IDxDiagContainerVtbl = IDxDiagContainerVtbl {
    QueryInterface: Some(IDxDiagContainerImpl_QueryInterface),
    AddRef: Some(IDxDiagContainerImpl_AddRef),
    Release: Some(IDxDiagContainerImpl_Release),
    GetNumberOfChildContainers: Some(IDxDiagContainerImpl_GetNumberOfChildContainers),
    EnumChildContainerNames: Some(IDxDiagContainerImpl_EnumChildContainerNames),
    GetChildContainer: Some(IDxDiagContainerImpl_GetChildContainer),
    GetNumberOfProps: Some(IDxDiagContainerImpl_GetNumberOfProps),
    EnumPropNames: Some(IDxDiagContainerImpl_EnumPropNames),
    GetProp: Some(IDxDiagContainerImpl_GetProp),
};
