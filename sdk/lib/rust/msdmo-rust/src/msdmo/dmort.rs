use crate::prelude::*;
use core::ffi::c_void;

#[no_mangle]
pub unsafe extern "system" fn MoCreateMediaType(ppmedia: *mut *mut DMO_MEDIA_TYPE, cbFormat: DWORD) -> HRESULT {
    let mut r: HRESULT = E_POINTER;

    if ppmedia.is_null() {
        return E_POINTER;
    }

    *ppmedia = CoTaskMemAlloc(core::mem::size_of::<DMO_MEDIA_TYPE>() as SIZE_T) as *mut DMO_MEDIA_TYPE;
    if (*ppmedia).is_null() {
        return E_OUTOFMEMORY;
    }

    r = MoInitMediaType(*ppmedia, cbFormat);
    if r < 0 {
        CoTaskMemFree(*ppmedia as LPVOID);
        *ppmedia = core::ptr::null_mut::<DMO_MEDIA_TYPE>();
    }

    return r;
}

#[no_mangle]
pub unsafe extern "system" fn MoInitMediaType(pmedia: *mut DMO_MEDIA_TYPE, cbFormat: DWORD) -> HRESULT {
    if pmedia.is_null() {
        return E_POINTER;
    }

    memset(pmedia as *mut core::ffi::c_void, 0, core::mem::size_of::<DMO_MEDIA_TYPE>());

    if cbFormat > 0 {
        (*pmedia).pbFormat = CoTaskMemAlloc(cbFormat as SIZE_T) as *mut BYTE;
        if (*pmedia).pbFormat.is_null() {
            return E_OUTOFMEMORY;
        }

        (*pmedia).cbFormat = cbFormat as ULONG;
    }

    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn MoDeleteMediaType(pmedia: *mut DMO_MEDIA_TYPE) -> HRESULT {
    if pmedia.is_null() {
        return E_POINTER;
    }

    MoFreeMediaType(pmedia);
    CoTaskMemFree((pmedia).cast());

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn MoFreeMediaType(pmedia: *mut DMO_MEDIA_TYPE) -> HRESULT {
    if pmedia.is_null() {
        return E_POINTER;
    }

    if !(*pmedia).pUnk.is_null() {
        IUnknown_Release((*pmedia).pUnk);
        (*pmedia).pUnk = core::ptr::null_mut();
    }

    CoTaskMemFree((*pmedia).pbFormat as LPVOID);
    (*pmedia).pbFormat = core::ptr::null_mut();

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn MoDuplicateMediaType(
    ppdst: *mut *mut DMO_MEDIA_TYPE,
    psrc: *const DMO_MEDIA_TYPE,
) -> HRESULT {
    let mut r: HRESULT;

    if ppdst.is_null() || psrc.is_null() {
        return E_POINTER;
    }

    *ppdst = CoTaskMemAlloc(core::mem::size_of::<DMO_MEDIA_TYPE>() as SIZE_T) as *mut DMO_MEDIA_TYPE;
    if (*ppdst).is_null() {
        return E_OUTOFMEMORY;
    }

    r = MoCopyMediaType(*ppdst, psrc);
    if r < 0 {
        MoFreeMediaType(*ppdst);
        *ppdst = core::ptr::null_mut();
    }

    r
}

#[no_mangle]
pub unsafe extern "system" fn MoCopyMediaType(pdst: *mut DMO_MEDIA_TYPE, psrc: *const DMO_MEDIA_TYPE) -> HRESULT {
    if pdst.is_null() || psrc.is_null() {
        return E_POINTER;
    }

    (*pdst).majortype = (*psrc).majortype;
    (*pdst).subtype = (*psrc).subtype;
    (*pdst).formattype = (*psrc).formattype;

    (*pdst).bFixedSizeSamples = (*psrc).bFixedSizeSamples;
    (*pdst).bTemporalCompression = (*psrc).bTemporalCompression;
    (*pdst).lSampleSize = (*psrc).lSampleSize;
    (*pdst).cbFormat = (*psrc).cbFormat;

    if !(*psrc).pbFormat.is_null() && (*psrc).cbFormat > 0 {
        (*pdst).pbFormat = CoTaskMemAlloc((*psrc).cbFormat as SIZE_T) as *mut BYTE;
        if (*pdst).pbFormat.is_null() {
            return E_OUTOFMEMORY;
        }

        memcpy(
            (*pdst).pbFormat as *mut core::ffi::c_void,
            (*psrc).pbFormat as *const core::ffi::c_void,
            (*psrc).cbFormat as usize,
        );
    } else {
        (*pdst).pbFormat = core::ptr::null_mut();
    }

    if !(*psrc).pUnk.is_null() {
        (*pdst).pUnk = (*psrc).pUnk;
        IUnknown_AddRef((*pdst).pUnk);
    } else {
        (*pdst).pUnk = core::ptr::null_mut();
    }

    S_OK
}
