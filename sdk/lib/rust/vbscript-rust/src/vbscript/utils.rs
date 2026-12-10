use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(vbscript): debug channel registration macro, expanded here as the channel name.
pub const WINE_DEFAULT_DEBUG_CHANNEL_NAME: &[u8] = b"vbscript\0";

#[repr(C)]
#[derive(Copy, Clone)]
pub struct safearray_iter {
    pub IEnumVARIANT_iface: IEnumVARIANT,
    pub ref_: LONG, // C field `ref`, renamed because `ref` is a Rust keyword
    pub sa: *mut SAFEARRAY,
    pub i: ULONG,
    pub size: ULONG,
}

pub type Psafearray_iter = *mut safearray_iter;

unsafe extern "C" fn impl_from_IEnumVARIANT(mut iface: *mut IEnumVARIANT) -> *mut safearray_iter {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(safearray_iter, IEnumVARIANT_iface),
    ) as *mut safearray_iter;
}

unsafe extern "system" fn safearray_iter_IEnumVARIANT_QueryInterface(
    iface: *mut IEnumVARIANT,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut safearray_iter = impl_from_IEnumVARIANT(iface);

    if IsEqualGUID!(riid, &raw const IID_IUnknown) != false {
        WINE_TRACE!("(%p)->(IID_IUnknown %p)\n", This, ppv);
        *ppv = &raw mut (*This).IEnumVARIANT_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(riid, &raw const IID_IEnumVARIANT) != false {
        WINE_TRACE!("(%p)->(IID_IEnumVARIANT %p)\n", This, ppv);
        *ppv = &raw mut (*This).IEnumVARIANT_iface as *mut core::ffi::c_void;
    } else {
        WINE_FIXME!("(%p)->(%s %p)\n", This, debugstr_guid(riid as *const _GUID), ppv);
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn safearray_iter_IEnumVARIANT_AddRef(iface: *mut IEnumVARIANT) -> ULONG {
    let mut This: *mut safearray_iter = impl_from_IEnumVARIANT(iface);
    let mut ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_)) as LONG;
    WINE_TRACE!("(%p) ref=%d\n", This, ref_0);
    return ref_0 as ULONG;
}

unsafe extern "system" fn safearray_iter_IEnumVARIANT_Release(iface: *mut IEnumVARIANT) -> ULONG {
    let mut This: *mut safearray_iter = impl_from_IEnumVARIANT(iface);
    let mut ref_0: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_)) as LONG;
    WINE_TRACE!("(%p) ref=%d\n", iface, ref_0);
    if ref_0 == 0 {
        if !(*This).sa.is_null() {
            SafeArrayUnlock((*This).sa);
        }
        heap_free(This as *mut ::core::ffi::c_void);
    }
    return ref_0 as ULONG;
}

unsafe extern "system" fn safearray_iter_IEnumVARIANT_Next(
    iface: *mut IEnumVARIANT,
    celt: ULONG,
    rgVar: *mut VARIANT,
    pCeltFetched: *mut ULONG,
) -> HRESULT {
    let This: *mut safearray_iter = impl_from_IEnumVARIANT(iface);
    let mut hres: HRESULT = 0;
    let mut v: *mut VARIANT = core::ptr::null_mut();

    TRACE!("(%p)->(%u %p %p)\n", This, celt, rgVar, pCeltFetched);

    if celt != 1 {
        FIXME!("celt != 1\n");
        return E_NOTIMPL;
    }

    if (*This).i >= (*This).size {
        if !pCeltFetched.is_null() {
            *pCeltFetched = 0;
        }
        return S_FALSE;
    }

    if (*(*This).sa).cLocks == 0 {
        ERR!("SAFEARRAY not locked\n");
    }

    v = ((*(*This).sa).pvData as *mut BYTE)
        .offset(((*This).i.wrapping_mul((*(*This).sa).cbElements)) as isize) as *mut VARIANT;
    V_VT!(rgVar) = VT_EMPTY as VARTYPE;
    hres = VariantCopy(rgVar as *mut VARIANTARG, v);
    if hres < 0 {
        return hres;
    }

    (*This).i = (*This).i.wrapping_add(1);
    if !pCeltFetched.is_null() {
        *pCeltFetched = 1;
    }
    return S_OK;
}
unsafe extern "system" fn safearray_iter_IEnumVARIANT_Skip(
    iface: *mut IEnumVARIANT,
    celt: ULONG,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}
unsafe extern "system" fn safearray_iter_IEnumVARIANT_Reset(
    iface: *mut IEnumVARIANT,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}
unsafe extern "system" fn safearray_iter_IEnumVARIANT_Clone(
    iface: *mut IEnumVARIANT,
    ppEnum: *mut *mut IEnumVARIANT,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}

unsafe extern "C" fn get_safearray_size(mut sa: *mut SAFEARRAY) -> ULONG {
    let mut ret: ULONG = 1;
    let mut i: USHORT;
    if sa.is_null() {
        return 0;
    }
    i = 0;
    while (i as ::core::ffi::c_int) < (*sa).cDims as ::core::ffi::c_int && ret != 0 {
        ret = ret.wrapping_mul(
            (*(core::ptr::addr_of_mut!((*sa).rgsabound) as *mut SAFEARRAYBOUND).offset(i as isize)).cElements,
        );
        i = i.wrapping_add(1);
    }
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn create_safearray_iter(mut sa: *mut SAFEARRAY, mut ev: *mut *mut IEnumVARIANT) -> HRESULT {
    let mut iter: *mut safearray_iter = core::ptr::null_mut::<safearray_iter>();
    let mut hres: HRESULT = 0;
    if !sa.is_null() && ((*sa).fFeatures as ::core::ffi::c_int & (FADF_VARIANT as i32)) == 0 {
        WINE_FIXME!("enumeration not supported: %x\n", (*sa).fFeatures as ::core::ffi::c_int);
        return E_NOTIMPL;
    }
    iter = heap_alloc((core::mem::size_of::<safearray_iter>() as SIZE_T) as _) as *mut safearray_iter;
    if iter.is_null() {
        return E_OUTOFMEMORY;
    }
    if !sa.is_null() {
        hres = SafeArrayLock(sa);
        if hres < 0 {
            heap_free(iter as *mut core::ffi::c_void);
            return hres;
        }
    }
    (*iter).IEnumVARIANT_iface.lpVtbl = core::ptr::addr_of!(safearray_iter_EnumVARIANTVtbl);
    (*iter).ref_ = 1 as LONG;
    (*iter).sa = sa;
    (*iter).i = 0 as ULONG;
    (*iter).size = get_safearray_size(sa);

    *ev = core::ptr::addr_of_mut!((*iter).IEnumVARIANT_iface);
    return S_OK;
}

// COM vtable tables — generated from utils.c by vtbl_gen.py
/// utils.c:140 `static const IEnumVARIANTVtbl safearray_iter_EnumVARIANTVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static safearray_iter_EnumVARIANTVtbl: IEnumVARIANTVtbl = IEnumVARIANTVtbl {
    QueryInterface: Some(safearray_iter_IEnumVARIANT_QueryInterface),
    AddRef: Some(safearray_iter_IEnumVARIANT_AddRef),
    Release: Some(safearray_iter_IEnumVARIANT_Release),
    Next: Some(safearray_iter_IEnumVARIANT_Next),
    Skip: Some(safearray_iter_IEnumVARIANT_Skip),
    Reset: Some(safearray_iter_IEnumVARIANT_Reset),
    Clone: Some(safearray_iter_IEnumVARIANT_Clone),
};
