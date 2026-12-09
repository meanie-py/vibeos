use crate::mapi32::mapi32_main::MAPI_ObjectCount;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut MAPI_IMalloc: MAPI_IMALLOC = unsafe {
    MAPI_IMALLOC {
        IMalloc_iface: IMalloc {
            lpVtbl: &raw const MAPI_IMalloc_vt,
        },
        lRef: 0 as LONG,
    }
};

#[repr(C)]
#[derive(Copy, Clone)]
pub struct MAPI_IMALLOC {
    pub IMalloc_iface: IMalloc,
    pub lRef: LONG,
}

pub type PMAPI_IMALLOC = *mut MAPI_IMALLOC;
#[no_mangle]
pub unsafe extern "system" fn MAPIGetDefaultMalloc() -> LPMALLOC {
    TRACE!("()\n");
    if let Some(f) = mapiFunctions.MAPIGetDefaultMalloc {
        return f();
    }

    IMalloc_AddRef(core::ptr::addr_of_mut!(MAPI_IMalloc.IMalloc_iface));
    core::ptr::addr_of_mut!(MAPI_IMalloc.IMalloc_iface)
}
unsafe extern "system" fn IMAPIMalloc_fnQueryInterface(
    iface: LPMALLOC,
    refiid: REFIID,
    ppvObj: *mut LPVOID,
) -> HRESULT {
    TRACE!("(%s,%p)\n", debugstr_guid(refiid), ppvObj);

    if IsEqualIID!(refiid, &raw const IID_IUnknown) != 0
        || IsEqualIID!(refiid, &raw const IID_IMalloc) != 0
    {
        *ppvObj = &raw mut MAPI_IMalloc as LPVOID;
        TRACE!("Returning IMalloc (%p)\n", *ppvObj);
        return S_OK;
    }
    TRACE!("Returning E_NOINTERFACE\n");
    return E_NOINTERFACE;
}
unsafe extern "system" fn IMAPIMalloc_fnAddRef(iface: LPMALLOC) -> ULONG {
    TRACE!("(%p)\n", iface);
    InterlockedIncrement(core::ptr::addr_of_mut!(MAPI_ObjectCount));
    return 1;
}

unsafe extern "system" fn IMAPIMalloc_fnRelease(iface: LPMALLOC) -> ULONG {
    TRACE!("(%p)\n", iface);
    InterlockedDecrement(core::ptr::addr_of_mut!(MAPI_ObjectCount) as *mut LONG);
    return 1;
}

unsafe extern "system" fn IMAPIMalloc_fnAlloc(iface: LPMALLOC, cb: SIZE_T) -> LPVOID {
    TRACE!("(%p)->(%Id)\n", iface, cb);
    return LocalAlloc(LMEM_FIXED, cb);
}

unsafe extern "system" fn IMAPIMalloc_fnRealloc(iface: LPMALLOC, pv: LPVOID, cb: SIZE_T) -> LPVOID {
    TRACE!("(%p)->(%p, %Id)\n", iface, pv, cb);
    if pv.is_null() {
        return LocalAlloc(LMEM_FIXED, cb);
    }
    if cb != 0 {
        return LocalReAlloc(pv, cb, LMEM_MOVEABLE);
    }
    LocalFree(pv);
    core::ptr::null_mut()
}
unsafe extern "system" fn IMAPIMalloc_fnFree(iface: LPMALLOC, pv: LPVOID) {
    TRACE!("(%p)->(%p)\n", iface, pv);
    let _ = iface;
    LocalFree(pv as HLOCAL);
}
unsafe extern "system" fn IMAPIMalloc_fnGetSize(iface: LPMALLOC, pv: LPVOID) -> SIZE_T {
    WINE_TRACE!("(%p)->(%p)\n", iface, pv);
    return LocalSize(pv as HLOCAL);
}
unsafe extern "system" fn IMAPIMalloc_fnDidAlloc(iface: LPMALLOC, pv: LPVOID) -> INT {
    WINE_TRACE!("(%p)->(%p)\n", iface, pv);
    return -(1 as INT);
}
unsafe extern "system" fn IMAPIMalloc_fnHeapMinimize(iface: LPMALLOC) {
    TRACE!("(%p)\n", iface);
}

// COM vtable tables — generated from imalloc.c by vtbl_gen.py
/// imalloc.c:174 `static const IMallocVtbl MAPI_IMalloc_vt`  (slot order: com-sys/bindgen_i386.rs)
pub static MAPI_IMalloc_vt: IMallocVtbl = IMallocVtbl {
    QueryInterface: Some(IMAPIMalloc_fnQueryInterface),
    AddRef: Some(IMAPIMalloc_fnAddRef),
    Release: Some(IMAPIMalloc_fnRelease),
    Alloc: Some(IMAPIMalloc_fnAlloc),
    Realloc: Some(IMAPIMalloc_fnRealloc),
    Free: Some(IMAPIMalloc_fnFree),
    GetSize: Some(IMAPIMalloc_fnGetSize),
    DidAlloc: Some(IMAPIMalloc_fnDidAlloc),
    HeapMinimize: Some(IMAPIMalloc_fnHeapMinimize),
};
