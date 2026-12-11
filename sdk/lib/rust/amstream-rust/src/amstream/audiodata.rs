use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
#[repr(C)]
pub struct AMAudioDataImpl {
    pub IAudioData_iface: IAudioData,
    pub ref_: LONG,
    pub size: DWORD,
    pub data: *mut BYTE,
    pub data_owned: BOOL,
    pub actual_data: DWORD,
    pub wave_format: WAVEFORMATEX,
}
pub type PAMAudioDataImpl = *mut AMAudioDataImpl;

pub const WINE_DEFAULT_DEBUG_CHANNEL_NAME: &str = "quartz";

unsafe extern "C" fn impl_from_IAudioData(iface: *mut IAudioData) -> *mut AMAudioDataImpl {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(AMAudioDataImpl, IAudioData_iface)) as *mut AMAudioDataImpl;
}

unsafe extern "system" fn IAudioDataImpl_QueryInterface(iface: *mut IAudioData, riid: *const IID, ret_iface: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown)) != false ||
        IsEqualGUID!(riid, core::ptr::addr_of!(IID_IAudioData)) != false
    {
        IAudioData_AddRef(iface);
        *ret_iface = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    ERR!("(%p)->(%s,%p),not found\n", iface, debugstr_guid(riid), ret_iface);
    return E_NOINTERFACE;
}

unsafe extern "system" fn IAudioDataImpl_AddRef(iface: *mut IAudioData) -> ULONG {
    let This: *mut AMAudioDataImpl = impl_from_IAudioData(iface);
    let ref_0: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut i32) as ULONG;

    WINE_TRACE!("(%p)->(): new ref = %lu\n", iface, (*This).ref_);
    return ref_0;
}

unsafe extern "system" fn IAudioDataImpl_Release(iface: *mut IAudioData) -> ULONG {
    let audiodata: *mut AMAudioDataImpl = impl_from_IAudioData(iface);
    let ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*audiodata).ref_) as *mut LONG) as ULONG;

    if ref_0 == 0 {
        if (*audiodata).data_owned != 0 {
            free((*audiodata).data as *mut core::ffi::c_void);
        }
        free(audiodata as *mut core::ffi::c_void);
    }

    return ref_0;
}
unsafe extern "system" fn IAudioDataImpl_SetBuffer(iface: *mut IAudioData, size: DWORD, data: *mut BYTE, flags: DWORD) -> HRESULT {
    let mut This: *mut AMAudioDataImpl = impl_from_IAudioData(iface);
    WINE_TRACE!("(%p)->(%lu,%p,%lx)\n", iface, size, data, flags);
    if size == 0 {
        return E_INVALIDARG;
    }
    if (*This).data_owned != 0 {
        free((*This).data as *mut core::ffi::c_void);
        (*This).data_owned = (FALSE as i32);
    }
    (*This).size = size;
    (*This).data = data;
    if (*This).data.is_null() {
        (*This).data = malloc((*This).size as usize) as *mut BYTE;
        (*This).data_owned = (TRUE as i32);
        if (*This).data.is_null() {
            return E_OUTOFMEMORY;
        }
    }
    return S_OK;
}

unsafe extern "system" fn IAudioDataImpl_GetInfo(iface: *mut IAudioData, length: *mut DWORD, data: *mut *mut BYTE, actual_data: *mut DWORD) -> HRESULT {
    let mut This: *mut AMAudioDataImpl = impl_from_IAudioData(iface);

    if (*This).data.is_null() {
        return MS_E_NOTINIT;
    }

    if !length.is_null() {
        *length = (*This).size;
    }
    if !data.is_null() {
        *data = (*This).data;
    }
    if !actual_data.is_null() {
        *actual_data = (*This).actual_data;
    }

    return S_OK;
}

unsafe extern "system" fn IAudioDataImpl_SetActual(iface: *mut IAudioData, data_valid: DWORD) -> HRESULT {
    let This: *mut AMAudioDataImpl = impl_from_IAudioData(iface);
    WINE_TRACE!("(%p)->(%lu)\n", iface, data_valid);

    if data_valid > (*This).size {
        return E_INVALIDARG;
    }

    (*This).actual_data = data_valid;

    return S_OK;
}

unsafe extern "system" fn IAudioDataImpl_GetFormat(iface: *mut IAudioData, wave_format_current: *mut WAVEFORMATEX) -> HRESULT {
    let This: *mut AMAudioDataImpl = impl_from_IAudioData(iface);

    if wave_format_current.is_null() {
        return E_POINTER;
    }

    *wave_format_current = (*This).wave_format;

    return S_OK;
}
unsafe extern "system" fn IAudioDataImpl_SetFormat(iface: *mut IAudioData, wave_format: *const WAVEFORMATEX) -> HRESULT {
    let mut This: *mut AMAudioDataImpl = impl_from_IAudioData(iface);

    if wave_format.is_null() {
        return E_POINTER;
    }

    if ((WAVE_FORMAT_PCM) as WORD) != (*wave_format).wFormatTag {
        return E_INVALIDARG;
    }

    (*This).wave_format = *wave_format;

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn AMAudioData_create(mut pUnkOuter: *mut IUnknown, mut ppObj: *mut LPVOID) -> HRESULT {
    let mut object: *mut AMAudioDataImpl = ::core::ptr::null_mut::<AMAudioDataImpl>();
    WINE_TRACE!("(%p,%p)\n", pUnkOuter, ppObj);
    if !pUnkOuter.is_null() {
        return CLASS_E_NOAGGREGATION;
    }
    object = calloc(
        1 as size_t,
        ::core::mem::size_of::<AMAudioDataImpl>() as size_t,
    ) as *mut AMAudioDataImpl;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }
    (*object).IAudioData_iface.lpVtbl = &raw const AudioData_Vtbl as *const IAudioDataVtbl;
    (*object).ref_ = 1 as LONG;
    (*object).wave_format.wFormatTag = WAVE_FORMAT_PCM as WORD;
    (*object).wave_format.nChannels = 1 as WORD;
    (*object).wave_format.nSamplesPerSec = 11025 as DWORD;
    (*object).wave_format.wBitsPerSample = 16 as WORD;
    (*object).wave_format.nBlockAlign = ((*object).wave_format.wBitsPerSample as ::core::ffi::c_int
        * (*object).wave_format.nChannels as ::core::ffi::c_int
        / 8 as ::core::ffi::c_int) as WORD;
    (*object).wave_format.nAvgBytesPerSec = ((*object).wave_format.nBlockAlign as DWORD)
        .wrapping_mul((*object).wave_format.nSamplesPerSec);
    *ppObj = &raw mut (*object).IAudioData_iface as LPVOID;
    return S_OK;
}

// COM vtable tables — generated from audiodata.c by vtbl_gen.py
/// audiodata.c:204 `static const IAudioDataVtbl AudioData_Vtbl`  (slot order: rust:types_amd64.rs)
pub static AudioData_Vtbl: IAudioDataVtbl = IAudioDataVtbl {
    QueryInterface: Some(IAudioDataImpl_QueryInterface),
    AddRef: Some(IAudioDataImpl_AddRef),
    Release: Some(IAudioDataImpl_Release),
    SetBuffer: Some(IAudioDataImpl_SetBuffer),
    GetInfo: Some(IAudioDataImpl_GetInfo),
    SetActual: Some(IAudioDataImpl_SetActual),
    GetFormat: Some(IAudioDataImpl_GetFormat),
    SetFormat: Some(IAudioDataImpl_SetFormat),
};
