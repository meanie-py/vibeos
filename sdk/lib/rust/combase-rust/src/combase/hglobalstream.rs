use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
pub const COBJMACROS: () = ();

#[repr(C)]
#[derive(Copy, Clone)]
pub struct handle_wrapper {
    pub ref_: LONG,
    pub hglobal: HGLOBAL,
    pub size: ULONG,
    pub delete_on_release: BOOL,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct hglobal_stream {
    pub IStream_iface: IStream,
    pub ref_: LONG,

    pub handle: *mut handle_wrapper,
    pub position: ULARGE_INTEGER,
}

unsafe extern "C" fn handle_addref(handle: *mut handle_wrapper) {
    InterlockedIncrement(core::ptr::addr_of_mut!((*handle).ref_) as *mut LONG);
}

unsafe extern "C" fn handle_release(handle: *mut handle_wrapper) {
    let ref_0: ULONG = InterlockedDecrement(&raw mut (*handle).ref_ as *mut LONG) as ULONG;

    if ref_0 == 0 {
        if (*handle).delete_on_release != 0 {
            GlobalFree((*handle).hglobal);
        }
        free(handle as *mut core::ffi::c_void);
    }
}

unsafe extern "C" fn handle_create(mut hglobal: HGLOBAL, delete_on_release: BOOL) -> *mut handle_wrapper {
    let mut handle: *mut handle_wrapper = malloc(core::mem::size_of::<handle_wrapper>()) as *mut handle_wrapper;
    if handle.is_null() {
        return core::ptr::null_mut();
    }

    /* allocate a handle if one is not supplied */
    if hglobal.is_null() {
        hglobal = GlobalAlloc((GMEM_MOVEABLE | GMEM_NODISCARD | GMEM_SHARE) as u32, 0);
    }
    if hglobal.is_null() {
        free(handle as *mut core::ffi::c_void);
        return core::ptr::null_mut();
    }
    (*handle).ref_ = 1;
    (*handle).hglobal = hglobal;
    (*handle).size = GlobalSize(hglobal) as u32;
    (*handle).delete_on_release = delete_on_release;

    handle
}

unsafe extern "C" fn impl_from_IStream(iface: *mut IStream) -> *mut hglobal_stream {
    return CONTAINING_RECORD!(iface, hglobal_stream, IStream_iface);
}

unsafe extern "C" fn hglobalstream_construct() -> *mut hglobal_stream {
    let object: *mut hglobal_stream = calloc(
        1,
        core::mem::size_of::<hglobal_stream>(),
    ) as *mut hglobal_stream;

    if !object.is_null() {
        (*object).IStream_iface.lpVtbl = &raw const hglobalstreamvtbl;
        (*object).ref_ = 1;
    }
    return object;
}
unsafe extern "system" fn stream_QueryInterface(
    iface: *mut IStream,
    riid: *const IID,
    obj: *mut *mut core::ffi::c_void,
) -> HRESULT {
    if obj.is_null() {
        return E_INVALIDARG;
    }

    if ((IsEqualIID!(&raw const IID_IUnknown, riid)) != 0)
        || ((IsEqualIID!(&raw const IID_ISequentialStream, riid)) != 0)
        || ((IsEqualIID!(&raw const IID_IStream, riid)) != 0)
    {
        *obj = iface as *mut core::ffi::c_void;
        IStream_AddRef(iface);
        return S_OK;
    }

    *obj = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn stream_AddRef(iface: *mut IStream) -> ULONG {
    let stream: *mut hglobal_stream = impl_from_IStream(iface);
    return InterlockedIncrement(core::ptr::addr_of_mut!((*stream).ref_)) as ULONG;
}

unsafe extern "system" fn stream_Release(iface: *mut IStream) -> ULONG {
    let stream: *mut hglobal_stream = impl_from_IStream(iface);
    let ref_: ULONG = InterlockedDecrement(&raw mut (*stream).ref_) as ULONG;

    if ref_ == 0 {
        handle_release((*stream).handle);
        free(stream as *mut ::core::ffi::c_void);
    }

    return ref_;
}

unsafe extern "system" fn stream_Read(iface: *mut IStream, pv: *mut core::ffi::c_void, cb: ULONG, read_len: *mut ULONG) -> HRESULT {
    let stream: *mut hglobal_stream = impl_from_IStream(iface);
    let mut dummy: ULONG = 0;
    let mut len: ULONG;
    let mut buffer: *mut i8;
    let mut read_len = read_len;

    if read_len.is_null() {
        read_len = core::ptr::addr_of_mut!(dummy);
    }

    if (*(*stream).handle).size >= (*stream).position.__bindgen_anon_1.LowPart {
        len = core::cmp::min((*(*stream).handle).size - (*stream).position.__bindgen_anon_1.LowPart, cb);
    } else {
        len = 0;
    }

    buffer = GlobalLock((*(*stream).handle).hglobal) as *mut i8;
    if buffer.is_null() {
        WARN!("Failed to lock hglobal %p\n", (*(*stream).handle).hglobal);
        *read_len = 0;
        return S_OK;
    }

    memcpy(pv, buffer.add((*stream).position.__bindgen_anon_1.LowPart as usize) as *const core::ffi::c_void, len as usize);
    (*stream).position.__bindgen_anon_1.LowPart += len;

    *read_len = len;

    GlobalUnlock((*(*stream).handle).hglobal);

    S_OK
}

unsafe extern "system" fn stream_Write(iface: *mut IStream, pv: *const core::ffi::c_void, cb: ULONG, written: *mut ULONG) -> HRESULT {
    let stream: *mut hglobal_stream = impl_from_IStream(iface);
    let mut size: ULARGE_INTEGER = core::mem::zeroed();
    let mut dummy: ULONG = 0;
    let mut buffer: *mut i8;
    let mut written = written;

    if written.is_null() {
        written = core::ptr::addr_of_mut!(dummy);
    }

    'out: {
        if cb == 0 {
            break 'out;
        }

        *written = 0;

        size.u.HighPart = 0;
        size.u.LowPart = (*stream).position.u.LowPart + cb;

        if size.u.LowPart > (*(*stream).handle).size {
            /* grow stream */
            let hr: HRESULT = IStream_SetSize(iface, size);
            if hr < 0 {
                ERR!("IStream_SetSize failed with error {:#x}\n", hr);
                return hr;
            }
        }

        buffer = GlobalLock((*(*stream).handle).hglobal) as *mut i8;
        if buffer.is_null() {
            WARN!("write to invalid hglobal {:p}\n", (*(*stream).handle).hglobal);
            return S_OK;
        }

        memcpy(buffer.add((*stream).position.u.LowPart as usize) as *mut core::ffi::c_void, pv, cb as usize);
        (*stream).position.u.LowPart += cb;

        GlobalUnlock((*(*stream).handle).hglobal);
    }

    *written = cb;

    S_OK
}

unsafe extern "system" fn stream_Seek(iface: *mut IStream, move_: LARGE_INTEGER, origin: DWORD, pos: *mut ULARGE_INTEGER) -> HRESULT {
    let stream: *mut hglobal_stream = impl_from_IStream(iface);
    let mut position: ULARGE_INTEGER = (*stream).position;
    let mut hr: HRESULT = S_OK;

    'end: {
        match ((origin) as i32) as u32 {
            STREAM_SEEK_SET => {
                position.QuadPart = 0;
            }
            __c if __c == STREAM_SEEK_CUR as u32 => {}
            __c if __c == STREAM_SEEK_END as u32 => {
                position.QuadPart = (*(*stream).handle).size as ULONGLONG;
            }
            _ => {
                hr = STG_E_SEEKERROR;
                break 'end;
            }
        }

        position.__bindgen_anon_1.HighPart = 0;
        position.__bindgen_anon_1.LowPart = position.__bindgen_anon_1.LowPart.wrapping_add(move_.QuadPart as DWORD);

        if move_.__bindgen_anon_1.LowPart >= 0x80000000 && position.__bindgen_anon_1.LowPart >= move_.__bindgen_anon_1.LowPart {
            hr = STG_E_SEEKERROR;
            break 'end;
        }

        (*stream).position = position;
    }

    if !pos.is_null() {
        *pos = (*stream).position;
    }

    hr
}
unsafe extern "system" fn stream_SetSize(mut iface: *mut IStream, mut size: ULARGE_INTEGER) -> HRESULT {
    let mut stream: *mut hglobal_stream = impl_from_IStream(iface);
    let mut hglobal: HGLOBAL = core::ptr::null_mut();

    if (*(*stream).handle).size == size.__bindgen_anon_1.LowPart {
        return S_OK;
    }

    hglobal = GlobalReAlloc((*(*stream).handle).hglobal, size.__bindgen_anon_1.LowPart as SIZE_T, GMEM_MOVEABLE as UINT);
    if hglobal.is_null() {
        return E_OUTOFMEMORY;
    }

    (*(*stream).handle).hglobal = hglobal;
    (*(*stream).handle).size = size.__bindgen_anon_1.LowPart as ULONG;

    return S_OK;
}

unsafe extern "system" fn stream_CopyTo(
    iface: *mut IStream,
    dest: *mut IStream,
    mut cb: ULARGE_INTEGER,
    read_len: *mut ULARGE_INTEGER,
    written: *mut ULARGE_INTEGER,
) -> HRESULT {
    let mut total_read: ULARGE_INTEGER = core::mem::zeroed();
    let mut total_written: ULARGE_INTEGER = core::mem::zeroed();
    let mut hr: HRESULT = S_OK;
    let mut buffer: [BYTE; 128] = [0; 128];

    if dest.is_null() {
        return STG_E_INVALIDPOINTER;
    }

    total_read.QuadPart = 0;
    total_written.QuadPart = 0;

    while cb.QuadPart > 0 {
        let chunk_size: ULONG = if cb.QuadPart >= core::mem::size_of::<[BYTE; 128]>() as u64 {
            core::mem::size_of::<[BYTE; 128]>() as ULONG
        } else {
            cb.u.LowPart
        };
        let mut chunk_read: ULONG = 0;
        let mut chunk_written: ULONG = 0;

        hr = IStream_Read(
            iface,
            buffer.as_mut_ptr() as *mut core::ffi::c_void,
            chunk_size,
            &mut chunk_read,
        );
        if hr < 0 {
            break;
        }

        total_read.QuadPart = total_read.QuadPart.wrapping_add(chunk_read as u64);

        if chunk_read != 0 {
            hr = IStream_Write(
                dest,
                buffer.as_ptr() as *const core::ffi::c_void,
                chunk_read,
                &mut chunk_written,
            );
            if hr < 0 {
                break;
            }

            total_written.QuadPart = total_written.QuadPart.wrapping_add(chunk_written as u64);
        }

        if chunk_read != chunk_size {
            cb.QuadPart = 0;
        } else {
            cb.QuadPart = cb.QuadPart.wrapping_sub(chunk_read as u64);
        }
    }

    if !read_len.is_null() {
        (*read_len).QuadPart = total_read.QuadPart;
    }
    if !written.is_null() {
        (*written).QuadPart = total_written.QuadPart;
    }

    hr
}
unsafe extern "system" fn stream_Commit(iface: *mut IStream, flags: DWORD) -> HRESULT {
    S_OK
}
unsafe extern "system" fn stream_Revert(iface: *mut IStream) -> HRESULT {
    S_OK
}
unsafe extern "system" fn stream_LockRegion(
    iface: *mut IStream,
    offset: ULARGE_INTEGER,
    len: ULARGE_INTEGER,
    lock_type: DWORD,
) -> HRESULT {
    STG_E_INVALIDFUNCTION
}
unsafe extern "system" fn stream_UnlockRegion(
    iface: *mut IStream,
    offset: ULARGE_INTEGER,
    len: ULARGE_INTEGER,
    lock_type: DWORD,
) -> HRESULT {
    S_OK
}
unsafe extern "system" fn stream_Stat(iface: *mut IStream, pstatstg: *mut STATSTG, flags: DWORD) -> HRESULT {
    let stream: *mut hglobal_stream = impl_from_IStream(iface);

    memset(pstatstg as *mut core::ffi::c_void, 0, core::mem::size_of::<STATSTG>());

    (*pstatstg).pwcsName = core::ptr::null_mut();
    (*pstatstg).type_ = STGTY_STREAM;
    (*pstatstg).cbSize.QuadPart = (*(*stream).handle).size as u64;

    S_OK
}

unsafe extern "system" fn stream_Clone(iface: *mut IStream, ppstm: *mut *mut IStream) -> HRESULT {
    let stream: *mut hglobal_stream = impl_from_IStream(iface);
    let mut clone: *mut hglobal_stream;
    let mut dummy: ULARGE_INTEGER = core::mem::zeroed();
    let mut offset: LARGE_INTEGER = core::mem::zeroed();

    *ppstm = core::ptr::null_mut();

    clone = hglobalstream_construct();
    if clone.is_null() {
        return E_OUTOFMEMORY;
    }

    *ppstm = core::ptr::addr_of_mut!((*clone).IStream_iface);
    handle_addref((*stream).handle);
    (*clone).handle = (*stream).handle;

    offset.QuadPart = (*stream).position.QuadPart as LONGLONG;
    IStream_Seek(*ppstm, offset, STREAM_SEEK_SET, core::ptr::addr_of_mut!(dummy));
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn CreateStreamOnHGlobal(
    hGlobal: HGLOBAL,
    delete_on_release: BOOL,
    stream: *mut *mut IStream,
) -> HRESULT {
    let mut object: *mut hglobal_stream = core::ptr::null_mut::<hglobal_stream>();

    if stream.is_null() {
        return E_INVALIDARG;
    }

    object = hglobalstream_construct();
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).handle = handle_create(hGlobal, delete_on_release);
    if (*object).handle.is_null() {
        free(object as *mut core::ffi::c_void);
        return E_OUTOFMEMORY;
    }

    *stream = core::ptr::addr_of_mut!((*object).IStream_iface);

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn GetHGlobalFromStream(
    stream: *mut IStream,
    phglobal: *mut HGLOBAL,
) -> HRESULT {
    let mut object: *mut hglobal_stream;

    if stream.is_null() || phglobal.is_null() {
        return E_INVALIDARG;
    }

    object = impl_from_IStream(stream);

    if (*object).IStream_iface.lpVtbl == &raw const hglobalstreamvtbl {
        *phglobal = (*(*object).handle).hglobal;
    } else {
        *phglobal = core::ptr::null_mut();
        return E_INVALIDARG;
    }

    return S_OK;
}

// COM vtable tables — generated from hglobalstream.c by vtbl_gen.py
/// hglobalstream.c:392 `static const IStreamVtbl hglobalstreamvtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static hglobalstreamvtbl: IStreamVtbl = IStreamVtbl {
    QueryInterface: Some(stream_QueryInterface),
    AddRef: Some(stream_AddRef),
    Release: Some(stream_Release),
    Read: Some(stream_Read),
    Write: Some(stream_Write),
    Seek: Some(stream_Seek),
    SetSize: Some(stream_SetSize),
    CopyTo: Some(stream_CopyTo),
    Commit: Some(stream_Commit),
    Revert: Some(stream_Revert),
    LockRegion: Some(stream_LockRegion),
    UnlockRegion: Some(stream_UnlockRegion),
    Stat: Some(stream_Stat),
    Clone: Some(stream_Clone),
};
