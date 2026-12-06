use crate::dmusic::dmobject::debugstr_dmguid;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(dmusic): debug channel is provided by the crate's DPRINT macros.

#[repr(C)]
pub struct download {
    pub IDirectMusicDownload_iface: IDirectMusicDownload,
    pub ref_: LONG,
    pub size: DWORD,
    pub data: [BYTE; 0],
}

pub type Pdownload = *mut download;

const _: () = assert!(core::mem::size_of::<download>() == core::mem::offset_of!(download, data));

unsafe extern "C" fn impl_from_IDirectMusicDownload(iface: *mut IDirectMusicDownload) -> *mut download {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(download, IDirectMusicDownload_iface)) as *mut download;
}

unsafe extern "system" fn download_QueryInterface(iface: *mut IDirectMusicDownload, riid: REFIID, ret_iface: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualIID!(riid, core::ptr::addr_of!(IID_IUnknown)) != 0
        || IsEqualIID!(riid, core::ptr::addr_of!(IID_IDirectMusicDownload)) != 0
    {
        IDirectMusicDownload_AddRef(iface);
        *ret_iface = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    *ret_iface = core::ptr::null_mut();
    WARN!("(%p, %s, %p): not found\n", iface, debugstr_dmguid(riid), ret_iface);
    return E_NOINTERFACE;
}

unsafe extern "system" fn download_AddRef(iface: *mut IDirectMusicDownload) -> ULONG {
    let This: *mut download = impl_from_IDirectMusicDownload(iface);
    let mut ref_0: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_)) as ULONG;

    WINE_TRACE!("(%p): new ref = %lu\n", iface, ref_0);

    return ref_0;
}

unsafe extern "system" fn download_Release(iface: *mut IDirectMusicDownload) -> ULONG {
    let mut This: *mut download = impl_from_IDirectMusicDownload(iface);
    let mut ref_0: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*This).ref_) as *mut core::ffi::c_long,
    ) as ULONG;
    WINE_TRACE!("(%p): new ref = %lu\n", iface, ref_0);
    if ref_0 == 0 {
        free(This as *mut core::ffi::c_void);
    }
    return ref_0;
}

unsafe extern "system" fn download_GetBuffer(iface: *mut IDirectMusicDownload, buffer: *mut *mut core::ffi::c_void, size: *mut DWORD) -> HRESULT {
    let This: *mut download = impl_from_IDirectMusicDownload(iface);

    *buffer = core::ptr::addr_of_mut!((*This).data) as *mut BYTE as *mut core::ffi::c_void;
    *size = (*This).size;

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn download_create(mut size: DWORD, mut ret_iface: *mut *mut IDirectMusicDownload) -> HRESULT {
    let mut download: *mut download = core::ptr::null_mut::<download>();
    *ret_iface = core::ptr::null_mut::<IDirectMusicDownload>();
    download = malloc(
        (core::mem::offset_of!(download, data) + (size as usize) * core::mem::size_of::<u8>()) as usize,
    ) as *mut download;
    if download.is_null() {
        return E_OUTOFMEMORY;
    }
    (*download).IDirectMusicDownload_iface.lpVtbl =
        &raw const download_vtbl as *const IDirectMusicDownloadVtbl;
    (*download).ref_ = 1 as LONG;
    (*download).size = size;
    WINE_TRACE!("Created DirectMusicDownload %p\n", download);
    *ret_iface = &raw mut (*download).IDirectMusicDownload_iface;
    return S_OK;
}

// COM vtable tables — generated from download.c by vtbl_gen.py
/// download.c:98 `static const IDirectMusicDownloadVtbl download_vtbl`  (slot order: rust:types_amd64.rs)
pub static download_vtbl: IDirectMusicDownloadVtbl = IDirectMusicDownloadVtbl {
    QueryInterface: Some(download_QueryInterface),
    AddRef: Some(download_AddRef),
    Release: Some(download_Release),
    GetBuffer: Some(download_GetBuffer),
};
