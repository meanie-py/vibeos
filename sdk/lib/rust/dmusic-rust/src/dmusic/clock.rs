use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
/// `WINE_DEFAULT_DEBUG_CHANNEL(dmusic);` -- default debug channel name.
pub const __wine_dbch___default_name: &str = "dmusic";
unsafe extern "C" fn impl_from_IReferenceClock(iface: *mut IReferenceClock) -> *mut IReferenceClockImpl {
    return ((iface as usize).wrapping_sub(core::mem::offset_of!(IReferenceClockImpl, IReferenceClock_iface))) as *mut IReferenceClockImpl;
}

unsafe extern "system" fn IReferenceClockImpl_QueryInterface(iface: *mut IReferenceClock, riid: REFIID, ppobj: *mut LPVOID) -> HRESULT {
    let This: *mut IReferenceClockImpl = impl_from_IReferenceClock(iface);

    if IsEqualIID!(riid, core::ptr::addr_of!(IID_IUnknown)) != 0 ||
        IsEqualIID!(riid, core::ptr::addr_of!(IID_IReferenceClock)) != 0 {
        IUnknown_AddRef((iface).cast());
        *ppobj = This as LPVOID;
        return S_OK;
    }
    WARN!("(%p, %s, %p): not found\n", This, debugstr_dmguid(riid), ppobj);
    return E_NOINTERFACE;
}

unsafe extern "system" fn IReferenceClockImpl_AddRef(iface: *mut IReferenceClock) -> ULONG {
    let mut This: *mut IReferenceClockImpl = impl_from_IReferenceClock(iface);
    let mut ref_0: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_)) as ULONG;

    return ref_0;
}

unsafe extern "system" fn IReferenceClockImpl_Release(iface: *mut IReferenceClock) -> ULONG {
    let This: *mut IReferenceClockImpl = impl_from_IReferenceClock(iface);
    let ref_0: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*This).ref_) as *mut ::core::ffi::c_long,
    ) as ULONG;
    WINE_TRACE!("(%p): new ref = %lu\n", This, ref_0);
    if ref_0 == 0 {
        free(This as *mut ::core::ffi::c_void);
    }
    return ref_0;
}

unsafe extern "system" fn IReferenceClockImpl_GetTime(iface: *mut IReferenceClock, pTime: *mut REFERENCE_TIME) -> HRESULT {
    let This: *mut IReferenceClockImpl = impl_from_IReferenceClock(iface);
    // Diverges from the C, which stores through a NULL `pTime` and faults (modrun dmusic's
    // `invalid` case); IReferenceClock::GetTime's contract is E_POINTER for it.
    if pTime.is_null() {
        return E_POINTER;
    }
    *pTime = (*This).rtTime;
    return S_OK;
}

unsafe extern "system" fn IReferenceClockImpl_AdviseTime(
    iface: *mut IReferenceClock,
    base: REFERENCE_TIME,
    offset: REFERENCE_TIME,
    event: HEVENT,
    cookie: *mut DWORD_PTR,
) -> HRESULT {
    let mut This: *mut IReferenceClockImpl = impl_from_IReferenceClock(iface);
    WINE_FIXME!("(%p)->(%I64d, %I64d, %#Ix, %p): stub\n", This, base, offset, event, cookie);
    return S_OK;
}

unsafe extern "system" fn IReferenceClockImpl_AdvisePeriodic(
    iface: *mut IReferenceClock,
    start: REFERENCE_TIME,
    period: REFERENCE_TIME,
    semaphore: HSEMAPHORE,
    cookie: *mut DWORD_PTR,
) -> HRESULT {
    let mut This: *mut IReferenceClockImpl = impl_from_IReferenceClock(iface);
    WINE_FIXME!("(%p)->(%I64d, %I64d, %#Ix, %p): stub\n", This, start, period, semaphore, cookie);
    return S_OK;
}
unsafe extern "system" fn IReferenceClockImpl_Unadvise(iface: *mut IReferenceClock, cookie: DWORD_PTR) -> HRESULT {
    let This: *mut IReferenceClockImpl = impl_from_IReferenceClock(iface);
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn DMUSIC_CreateReferenceClockImpl(riid: LPCGUID, ret_iface: *mut LPVOID, unkouter: LPUNKNOWN) -> HRESULT {
    let mut clock: *mut IReferenceClockImpl;
    let mut hr: HRESULT = 0;

    clock = calloc((1 as size_t) as _, (::core::mem::size_of::<IReferenceClockImpl>() as size_t) as _) as *mut IReferenceClockImpl;
    if clock.is_null() {
        *ret_iface = core::ptr::null_mut();
        return E_OUTOFMEMORY;
    }

    (*clock).IReferenceClock_iface.lpVtbl = core::ptr::addr_of!(ReferenceClock_Vtbl);
    (*clock).ref_ = 1 as LONG;
    (*clock).rtTime = 0 as REFERENCE_TIME;
    (*clock).pClockInfo.dwSize = ::core::mem::size_of::<DMUS_CLOCKINFO>() as DWORD;

    hr = IReferenceClockImpl_QueryInterface(core::ptr::addr_of_mut!((*clock).IReferenceClock_iface), riid as *const IID, ret_iface);
    IReferenceClock_Release(core::ptr::addr_of_mut!((*clock).IReferenceClock_iface));

    return hr;
}

// COM vtable tables — generated from clock.c by vtbl_gen.py
/// clock.c:105 `static const IReferenceClockVtbl ReferenceClock_Vtbl`  (slot order: rust:types_amd64.rs)
pub static ReferenceClock_Vtbl: IReferenceClockVtbl = IReferenceClockVtbl {
    QueryInterface: Some(IReferenceClockImpl_QueryInterface),
    AddRef: Some(IReferenceClockImpl_AddRef),
    Release: Some(IReferenceClockImpl_Release),
    GetTime: Some(IReferenceClockImpl_GetTime),
    AdviseTime: Some(IReferenceClockImpl_AdviseTime),
    AdvisePeriodic: Some(IReferenceClockImpl_AdvisePeriodic),
    Unadvise: Some(IReferenceClockImpl_Unadvise),
};
