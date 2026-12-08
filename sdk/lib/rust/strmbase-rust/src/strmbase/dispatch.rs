use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut control_typelib: *mut ITypeLib = ::core::ptr::null::<ITypeLib>() as *mut ITypeLib;

static mut control_typeinfo: [*mut ITypeInfo; 6] =
    [::core::ptr::null::<ITypeInfo>() as *mut ITypeInfo; 6];

static mut control_tid_id: [*const IID; 6] = unsafe {
    [
        &raw const IID_IBasicAudio,
        &raw const IID_IBasicVideo,
        &raw const IID_IMediaControl,
        &raw const IID_IMediaEvent,
        &raw const IID_IMediaPosition,
        &raw const IID_IVideoWindow,
    ]
};

// WINE_DEFAULT_DEBUG_CHANNEL(quartz): token-paste macro that defines the
// debug channel `__wine_dbch_quartz`; the crate's debug infrastructure supplies it.
#[no_mangle]
pub unsafe extern "C" fn strmbase_get_typeinfo(tid: strmbase_type_id, ret: *mut *mut ITypeInfo) -> HRESULT {
    let mut hr: HRESULT;

    if control_typelib.is_null() {
        let mut typelib: *mut ITypeLib = core::ptr::null_mut();

        hr = LoadRegTypeLib(
            core::ptr::addr_of!(LIBID_QuartzTypeLib),
            1,
            0,
            LOCALE_SYSTEM_DEFAULT,
            core::ptr::addr_of_mut!(typelib),
        );
        if hr < 0 {
            ERR!("Failed to load typelib, hr %#lx.\n", hr);
            return hr;
        }
        if !InterlockedCompareExchangePointer(
            core::ptr::addr_of_mut!(control_typelib) as *mut *mut core::ffi::c_void,
            typelib as *mut core::ffi::c_void,
            core::ptr::null_mut(),
        )
        .is_null()
        {
            ITypeLib_Release(typelib);
        }
    }
    if control_typeinfo[tid as usize].is_null() {
        let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();

        hr = ITypeLib_GetTypeInfoOfGuid(
            control_typelib,
            control_tid_id[tid as usize],
            core::ptr::addr_of_mut!(typeinfo),
        );
        if hr < 0 {
            ERR!(
                "Failed to get type info for %s, hr %#lx.\n",
                debugstr_guid(control_tid_id[tid as usize]),
                hr
            );
            return hr;
        }
        if !InterlockedCompareExchangePointer(
            (core::ptr::addr_of_mut!(control_typeinfo) as *mut *mut ITypeInfo)
                .offset(tid as usize as isize) as *mut *mut core::ffi::c_void,
            typeinfo as *mut core::ffi::c_void,
            core::ptr::null_mut(),
        )
        .is_null()
        {
            ITypeInfo_Release(typeinfo);
        }
    }
    *ret = control_typeinfo[tid as usize];
    ITypeInfo_AddRef(*ret);
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn strmbase_release_typelibs() {
    let mut i: ::core::ffi::c_uint = 0;
    while (i as usize) < ARRAY_SIZE!(control_typeinfo) as usize {
        if !control_typeinfo[i as usize].is_null() {
            ITypeInfo_Release(control_typeinfo[i as usize]);
        }
        i = i.wrapping_add(1);
    }
    if !control_typelib.is_null() {
        ITypeLib_Release(control_typelib);
    }
}
