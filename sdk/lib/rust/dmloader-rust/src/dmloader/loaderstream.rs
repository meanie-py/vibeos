use crate::dmloader::loader::loader;
use crate::dmloader::debug::resolve_STREAM_SEEK;
use crate::prelude::*;
use core::ffi::c_void;


// ---- file-scope preamble (translated) ----
#[repr(C)]
pub struct loader_stream {
    pub IStream_iface: IStream,
    pub IDirectMusicGetLoader_iface: IDirectMusicGetLoader,
    pub ref_: LONG,
    pub stream: *mut IStream,
    pub loader: *mut IDirectMusicLoader,
}

#[repr(C)]
pub struct file_stream {
    pub IStream_iface: IStream,
    pub ref_: LONG,
    pub path: [WCHAR; (MAX_PATH) as _],
    pub file: HANDLE,
}



unsafe extern "C" fn impl_from_IStream(iface: *mut IStream) -> *mut loader_stream {
    return (iface as *mut u8).sub(core::mem::offset_of!(loader_stream, IStream_iface)) as *mut loader_stream;
}

unsafe extern "system" fn loader_stream_QueryInterface(iface: *mut IStream, riid: REFIID, ret_iface: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut loader_stream = impl_from_IStream(iface);

    if IsEqualGUID!(riid, &raw const IID_IUnknown) != false
        || IsEqualGUID!(riid, &raw const IID_IStream) != false
    {
        IStream_AddRef(&raw mut (*This).IStream_iface);
        *ret_iface = &raw mut (*This).IStream_iface as *mut core::ffi::c_void;
        return S_OK;
    }

    if IsEqualGUID!(riid, &raw const IID_IDirectMusicGetLoader) != false
    {
        IDirectMusicGetLoader_AddRef(&raw mut (*This).IDirectMusicGetLoader_iface);
        *ret_iface = &raw mut (*This).IDirectMusicGetLoader_iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!("(%p, %s, %p): not found\n", iface, debugstr_dmguid(riid), ret_iface);
    *ret_iface = core::ptr::null_mut();
    return E_NOINTERFACE;
}
unsafe extern "system" fn loader_stream_AddRef(iface: *mut IStream) -> ULONG {
    let mut This: *mut loader_stream = impl_from_IStream(iface);
    let mut ref_0: ULONG = InterlockedIncrement(
        &raw mut (*This).ref_ as *mut ::core::ffi::c_long as *mut ::core::ffi::c_long,
    ) as ULONG;
    WINE_TRACE!("(%p): new ref = %lu\n", This, ref_0);
    return ref_0;
}

unsafe extern "system" fn loader_stream_Release(iface: *mut IStream) -> ULONG {
    let This: *mut loader_stream = impl_from_IStream(iface);
    let mut ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_)) as ULONG;
    TRACE!("(%p): new ref = %lu\n", This, ref_0);
    if ref_0 == 0 {
        IDirectMusicLoader_Release((*This).loader);
        IStream_Release((*This).stream);
        free((This).cast());
    }
    return ref_0;
}

unsafe extern "system" fn loader_stream_Read(iface: *mut IStream, data: LPVOID, size: ULONG, ret_size: *mut ULONG) -> HRESULT {
    let mut This: *mut loader_stream = impl_from_IStream(iface);
    WINE_TRACE!("(%p, %p, %#lx, %p)\n", This, data, size, ret_size);
    return IStream_Read((*This).stream, data, size, ret_size);
}
unsafe extern "system" fn loader_stream_Write(iface: *mut IStream, data: *const core::ffi::c_void, size: ULONG, ret_size: *mut ULONG) -> HRESULT {
    let This: *mut loader_stream = impl_from_IStream(iface);
    WINE_FIXME!("(%p): stub\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn loader_stream_Seek(
    iface: *mut IStream,
    offset: LARGE_INTEGER,
    method: DWORD,
    ret_offset: *mut ULARGE_INTEGER,
) -> HRESULT {
    let mut This: *mut loader_stream = impl_from_IStream(iface);
    WINE_TRACE!("(%p, %I64d, %#lx, %p)\n", This, offset.QuadPart, method, ret_offset);
    return IStream_Seek((*This).stream, offset, method, ret_offset);
}

unsafe extern "system" fn loader_stream_SetSize(iface: *mut IStream, size: ULARGE_INTEGER) -> HRESULT {
    let mut This: *mut loader_stream = impl_from_IStream(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn loader_stream_CopyTo(iface: *mut IStream, dest: *mut IStream, size: ULARGE_INTEGER, read_size: *mut ULARGE_INTEGER, write_size: *mut ULARGE_INTEGER) -> HRESULT {
    let This: *mut loader_stream = impl_from_IStream(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn loader_stream_Commit(iface: *mut IStream, flags: DWORD) -> HRESULT {
    let mut This: *mut loader_stream = impl_from_IStream(iface);
    let _ = flags;
    if !This.is_null() {
        FIXME!("(%p): stub\n", This);
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn loader_stream_Revert(iface: *mut IStream) -> HRESULT {
    let This: *mut loader_stream = impl_from_IStream(iface);
    let _ = This;
    return E_NOTIMPL;
}
unsafe extern "system" fn loader_stream_LockRegion(iface: *mut IStream, offset: ULARGE_INTEGER, size: ULARGE_INTEGER, type_0: DWORD) -> HRESULT {
    let mut This: *mut loader_stream = impl_from_IStream(iface);
    WINE_FIXME!("(%p): stub\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn loader_stream_UnlockRegion(
    iface: *mut IStream,
    offset: ULARGE_INTEGER,
    size: ULARGE_INTEGER,
    type_0: DWORD,
) -> HRESULT {
    let mut This: *mut loader_stream = impl_from_IStream(iface);
    FIXME!("(%p): stub\n", This);
    return E_NOTIMPL;
}
unsafe extern "system" fn loader_stream_Stat(iface: *mut IStream, stat: *mut STATSTG, flags: DWORD) -> HRESULT {
    let mut This: *mut loader_stream = impl_from_IStream(iface);
    WINE_FIXME!("(%p): stub\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn loader_stream_Clone(iface: *mut IStream, ret_iface: *mut *mut IStream) -> HRESULT {
    let This: *mut loader_stream = impl_from_IStream(iface);
    let mut stream: *mut IStream = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    TRACE!("(%p, %p)\n", This, ret_iface);

    hr = IStream_Clone((*This).stream, core::ptr::addr_of_mut!(stream));
    if hr >= 0 {
        hr = loader_stream_create((*This).loader, stream, ret_iface);
        IStream_Release(stream);
    }

    return hr;
}

unsafe extern "C" fn impl_from_IDirectMusicGetLoader(
    mut iface: *mut IDirectMusicGetLoader,
) -> *mut loader_stream {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(loader_stream, IDirectMusicGetLoader_iface),
    ) as *mut loader_stream;
}

unsafe extern "system" fn loader_stream_getter_QueryInterface(iface: *mut IDirectMusicGetLoader, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut loader_stream = impl_from_IDirectMusicGetLoader(iface);
    return IStream_QueryInterface(core::ptr::addr_of_mut!((*This).IStream_iface), iid, out);
}

unsafe extern "system" fn loader_stream_getter_AddRef(iface: *mut IDirectMusicGetLoader) -> ULONG {
    let mut This: *mut loader_stream = impl_from_IDirectMusicGetLoader(iface);
    return IStream_AddRef(core::ptr::addr_of_mut!((*This).IStream_iface));
}
unsafe extern "system" fn loader_stream_getter_Release(iface: *mut IDirectMusicGetLoader) -> ULONG {
    let mut This: *mut loader_stream = impl_from_IDirectMusicGetLoader(iface);
    return IStream_Release(core::ptr::addr_of_mut!((*This).IStream_iface));
}

unsafe extern "system" fn loader_stream_getter_GetLoader(iface: *mut IDirectMusicGetLoader, ret_loader: *mut *mut IDirectMusicLoader) -> HRESULT {
    let This: *mut loader_stream = impl_from_IDirectMusicGetLoader(iface);

    *ret_loader = (*This).loader;
    IDirectMusicLoader_AddRef((*This).loader);
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn loader_stream_create(
    loader: *mut IDirectMusicLoader,
    stream: *mut IStream,
    ret_iface: *mut *mut IStream,
) -> HRESULT {
    let mut obj: *mut loader_stream = core::ptr::null_mut();

    *ret_iface = core::ptr::null_mut();
    obj = calloc(
        1,
        core::mem::size_of::<loader_stream>(),
    ) as *mut loader_stream;
    if obj.is_null() {
        return E_OUTOFMEMORY;
    }
    (*obj).IStream_iface.lpVtbl = &raw const loader_stream_vtbl;
    (*obj).IDirectMusicGetLoader_iface.lpVtbl =
        &raw const loader_stream_getter_vtbl as *const IDirectMusicGetLoaderVtbl;
    (*obj).ref_ = 1;

    (*obj).stream = stream;
    IStream_AddRef(stream);
    (*obj).loader = loader;
    IDirectMusicLoader_AddRef(loader);

    *ret_iface = &raw mut (*obj).IStream_iface;
    return S_OK;
}

unsafe extern "C" fn file_stream_from_IStream(iface: *mut IStream) -> *mut file_stream {
    return (iface as *mut u8).sub(core::mem::offset_of!(file_stream, IStream_iface)) as *mut file_stream;
}

unsafe extern "system" fn file_stream_QueryInterface(iface: *mut IStream, riid: REFIID, ret_iface: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut file_stream = file_stream_from_IStream(iface);

    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown)) != false
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IStream)) != false
    {
        IStream_AddRef(core::ptr::addr_of_mut!((*This).IStream_iface));
        *ret_iface = core::ptr::addr_of_mut!((*This).IStream_iface) as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!("(%p, %s, %p): not found\n", iface, debugstr_dmguid(riid), ret_iface);
    *ret_iface = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn file_stream_AddRef(iface: *mut IStream) -> ULONG {
    let This: *mut file_stream = file_stream_from_IStream(iface);
    let ref_0: ULONG = InterlockedIncrement(
        core::ptr::addr_of_mut!((*This).ref_) as *mut i32,
    ) as ULONG;
    return ref_0;
}

unsafe extern "system" fn file_stream_Release(iface: *mut IStream) -> ULONG {
    let This: *mut file_stream = file_stream_from_IStream(iface);
    let mut ref_0: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*This).ref_) as *mut core::ffi::c_long,
    ) as ULONG;
    WINE_TRACE!("(%p): new ref = %lu\n", This, ref_0);
    if ref_0 == 0 {
        CloseHandle((*This).file);
        free(This as *mut core::ffi::c_void);
    }
    return ref_0;
}

unsafe extern "system" fn file_stream_Read(iface: *mut IStream, data: LPVOID, size: ULONG, mut ret_size: *mut ULONG) -> HRESULT {
    let mut This: *mut file_stream = file_stream_from_IStream(iface);
    let mut dummy: DWORD = 0;

    if ret_size.is_null() {
        ret_size = core::ptr::addr_of_mut!(dummy);
    }
    if ReadFile(
        (*This).file,
        data as LPVOID,
        size as DWORD,
        ret_size as LPDWORD,
        core::ptr::null_mut(),
    ) == 0
    {
        return HRESULT_FROM_WIN32!(GetLastError());
    }
    return if *ret_size == size { S_OK } else { S_FALSE };
}
unsafe extern "system" fn file_stream_Write(
    iface: *mut IStream,
    data: *const ::core::ffi::c_void,
    size: ULONG,
    ret_size: *mut ULONG,
) -> HRESULT {
    let mut This: *mut file_stream = file_stream_from_IStream(iface);
    WINE_FIXME!("(%p): stub\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn file_stream_Seek(
    iface: *mut IStream,
    offset: LARGE_INTEGER,
    method: DWORD,
    ret_offset: *mut ULARGE_INTEGER,
) -> HRESULT {
    let mut This: *mut file_stream = file_stream_from_IStream(iface);
    let mut position: DWORD = 0;
    WINE_TRACE!("(%p, %I64d, %#lx, %p)\n", This, offset.QuadPart, method, ret_offset);
    position = SetFilePointer(
        (*This).file,
        offset.u.LowPart as LONG,
        ::core::ptr::null_mut::<LONG>(),
        method,
    );
    if position == INVALID_SET_FILE_POINTER {
        return HRESULT_FROM_WIN32!(GetLastError());
    }
    if !ret_offset.is_null() {
        (*ret_offset).QuadPart = position as ULONGLONG;
    }
    return S_OK;
}
unsafe extern "system" fn file_stream_SetSize(iface: *mut IStream, size: ULARGE_INTEGER) -> HRESULT {
    let mut This: *mut file_stream = file_stream_from_IStream(iface);
    FIXME!("(%p): stub\n", This);
    return E_NOTIMPL;
}
unsafe extern "system" fn file_stream_CopyTo(
    iface: *mut IStream,
    dest: *mut IStream,
    size: ULARGE_INTEGER,
    read_size: *mut ULARGE_INTEGER,
    write_size: *mut ULARGE_INTEGER,
) -> HRESULT {
    let mut This: *mut file_stream = file_stream_from_IStream(iface);
    FIXME!("(%p): stub\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn file_stream_Commit(iface: *mut IStream, flags: DWORD) -> HRESULT {
    let This: *mut file_stream = file_stream_from_IStream(iface);
    FIXME!("(%p): stub\n", This);
    return E_NOTIMPL;
}
unsafe extern "system" fn file_stream_Revert(iface: *mut IStream) -> HRESULT {
    let This: *mut file_stream = file_stream_from_IStream(iface);
    WINE_FIXME!("(%p): stub\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn file_stream_LockRegion(iface: *mut IStream, offset: ULARGE_INTEGER, size: ULARGE_INTEGER, type_: DWORD) -> HRESULT {
    let This: *mut file_stream = file_stream_from_IStream(iface);
    FIXME!("(%p): stub\n", This);
    return E_NOTIMPL;
}
unsafe extern "system" fn file_stream_UnlockRegion(
    iface: *mut IStream,
    offset: ULARGE_INTEGER,
    size: ULARGE_INTEGER,
    type_0: DWORD,
) -> HRESULT {
    let This: *mut file_stream = file_stream_from_IStream(iface);
    WINE_FIXME!("(%p): stub\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn file_stream_Stat(
    mut iface: *mut IStream,
    mut stat: *mut STATSTG,
    mut flags: DWORD,
) -> HRESULT {
    let mut This: *mut file_stream = file_stream_from_IStream(iface);
    WINE_FIXME!("(%p): stub\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn file_stream_Clone(iface: *mut IStream, ret_iface: *mut *mut IStream) -> HRESULT {
    let This: *mut file_stream = file_stream_from_IStream(iface);
    let mut hr: HRESULT = 0;

    hr = file_stream_create((*This).path.as_ptr(), ret_iface);
    if hr >= 0 {
        let mut position: LARGE_INTEGER = core::mem::zeroed();
        position.__bindgen_anon_1.LowPart = SetFilePointer(
            (*This).file,
            0,
            core::ptr::null_mut(),
            FILE_CURRENT,
        );
        hr = IStream_Seek(
            *ret_iface,
            position,
            STREAM_SEEK_SET,
            core::ptr::null_mut(),
        );
    }

    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn file_stream_create(path: *const WCHAR, ret_iface: *mut *mut IStream) -> HRESULT {
    let mut stream: *mut file_stream = core::ptr::null_mut::<file_stream>();
    *ret_iface = core::ptr::null_mut::<IStream>();
    stream = calloc(1 as size_t, core::mem::size_of::<file_stream>() as size_t) as *mut file_stream;
    if stream.is_null() {
        return E_OUTOFMEMORY;
    }
    (*stream).IStream_iface.lpVtbl = &raw const file_stream_vtbl;
    (*stream).ref_ = 1 as LONG;

    wcscpy(core::ptr::addr_of_mut!((*stream).path) as *mut WCHAR, path);
    (*stream).file = CreateFileW(
        path as LPCWSTR,
        GENERIC_READ as DWORD,
        (FILE_SHARE_READ | FILE_SHARE_WRITE) as DWORD,
        core::ptr::null_mut::<_SECURITY_ATTRIBUTES>(),
        OPEN_EXISTING as DWORD,
        FILE_ATTRIBUTE_NORMAL as DWORD,
        core::ptr::null_mut(),
    );
    if (*stream).file == INVALID_HANDLE_VALUE {
        free(stream as *mut core::ffi::c_void);
        return DMUS_E_LOADER_FAILEDOPEN;
    }

    *ret_iface = core::ptr::addr_of_mut!((*stream).IStream_iface);
    return S_OK;
}

unsafe extern "C" fn IDirectMusicLoaderResourceStream_Detach(mut iface: LPSTREAM) {
    let This: *mut IDirectMusicLoaderResourceStream = (iface as *mut ::core::ffi::c_char)
        .offset(-(0 as ::core::ffi::c_ulonglong as isize))
        as *mut IDirectMusicLoaderResourceStream;
    WINE_TRACE!("(%p)\n", This);
    (*This).pbMemData = ::core::ptr::null_mut::<BYTE>();
    (*This).llMemLength = 0;
}
#[no_mangle]
pub unsafe extern "system" fn IDirectMusicLoaderResourceStream_Attach(iface: LPSTREAM, pbMemData: LPBYTE, llMemLength: LONGLONG, llPos: LONGLONG) -> HRESULT {
    let This: *mut IDirectMusicLoaderResourceStream = ICOM_THIS_MULTI!(IDirectMusicLoaderResourceStream, StreamVtbl, iface);
    if pbMemData.is_null() || llMemLength == 0 {
        WARN!(": invalid pbMemData or llMemLength\n");
        return E_FAIL;
    }
    IDirectMusicLoaderResourceStream_Detach(iface);
    (*This).pbMemData = pbMemData;
    (*This).llMemLength = llMemLength;
    (*This).llPos = llPos;
    return S_OK;
}

unsafe extern "system" fn IDirectMusicLoaderResourceStream_IStream_QueryInterface(
    iface: LPSTREAM,
    riid: REFIID,
    ppobj: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut IDirectMusicLoaderResourceStream = ICOM_THIS_MULTI!(IDirectMusicLoaderResourceStream, StreamVtbl, iface);

    if IsEqualIID!(riid, &raw const IID_IUnknown) != 0
        || IsEqualIID!(riid, &raw const IID_IStream) != 0
    {
        *ppobj = &raw mut (*This).StreamVtbl as *mut core::ffi::c_void;
        IDirectMusicLoaderResourceStream_IStream_AddRef(&raw mut (*This).StreamVtbl as LPSTREAM);
        return S_OK;
    }

    WARN!(": not found\n");
    return E_NOINTERFACE;
}
unsafe extern "system" fn IDirectMusicLoaderResourceStream_IStream_AddRef(iface: LPSTREAM) -> ULONG {
    let This: *mut IDirectMusicLoaderResourceStream = (iface as *mut u8)
        .offset(-(0 as isize))
        as *mut IDirectMusicLoaderResourceStream;
    TRACE!(
        "(%p): AddRef from %ld\n",
        This,
        (*This).dwRef
    );
    return InterlockedIncrement(core::ptr::addr_of_mut!((*This).dwRef)) as ULONG;
}
unsafe extern "system" fn IDirectMusicLoaderResourceStream_IStream_Release(mut iface: LPSTREAM) -> ULONG {
    let This: *mut IDirectMusicLoaderResourceStream = (iface as *mut u8)
        .sub(core::mem::offset_of!(IDirectMusicLoaderResourceStream, StreamVtbl))
        as *mut IDirectMusicLoaderResourceStream;
    let mut dwRef: DWORD = InterlockedDecrement(core::ptr::addr_of_mut!((*This).dwRef) as *mut i32) as DWORD;
    if dwRef == 0 {
        IDirectMusicLoaderResourceStream_Detach(iface);
        free(This as *mut core::ffi::c_void);
    }
    return dwRef;
}

unsafe extern "system" fn IDirectMusicLoaderResourceStream_IStream_Read(iface: LPSTREAM, pv: LPVOID, cb: ULONG, pcbRead: *mut ULONG) -> HRESULT {
    let mut pByte: LPBYTE;
    let This: *mut IDirectMusicLoaderResourceStream = ICOM_THIS_MULTI!(IDirectMusicLoaderResourceStream, StreamVtbl, iface);

    WINE_TRACE_!(__wine_dbch_dmfileraw,b"(%p, %p, %#lx, %p)\n\0".as_ptr() as *const i8, This, pv, cb, pcbRead);
    if ((*This).llPos + cb as LONGLONG) > (*This).llMemLength {
        WINE_WARN_!(__wine_dbch_dmfileraw,b": requested size out of range\n\0".as_ptr() as *const i8);
        return E_FAIL;
    }

    pByte = (*This).pbMemData.offset((*This).llPos as isize) as *mut BYTE as LPBYTE;
    memcpy(pv, pByte as *const core::ffi::c_void, cb as usize);
    (*This).llPos += cb as LONGLONG;
    if !pcbRead.is_null() {
        *pcbRead = cb;
    }

    WINE_TRACE_!(__wine_dbch_dmfileraw,b": data (size = %#lx): %s\n\0".as_ptr() as *const i8, cb, debugstr_an(pv as *const i8, cb as i32));
    return S_OK;
}

unsafe extern "system" fn IDirectMusicLoaderResourceStream_IStream_Seek(
    iface: LPSTREAM,
    dlibMove: LARGE_INTEGER,
    dwOrigin: DWORD,
    plibNewPosition: *mut ULARGE_INTEGER,
) -> HRESULT {
    let This: *mut IDirectMusicLoaderResourceStream = ICOM_THIS_MULTI!(IDirectMusicLoaderResourceStream, StreamVtbl, iface);
    WINE_TRACE_!(__wine_dbch_dmfileraw,
        b"(%p, %s, %s, %p)\n\0".as_ptr() as *const ::core::ffi::c_char,
        This,
        wine_dbgstr_longlong(dlibMove.QuadPart as ULONGLONG),
        resolve_STREAM_SEEK(dwOrigin),
        plibNewPosition,
    );

    match dwOrigin {
        STREAM_SEEK_CUR => {
            // Diverges from the C, which lets the position go negative; the next Read then
            // copies from before the data.
            if ((*This).llPos + dlibMove.QuadPart) > (*This).llMemLength
                || (*This).llPos + dlibMove.QuadPart < 0
            {
                WINE_WARN_!(__wine_dbch_dmfileraw,b": requested offset out of range\n\0".as_ptr() as *const ::core::ffi::c_char);
                return E_FAIL;
            }
        }
        STREAM_SEEK_SET => {
            // Diverges from the C, which accepts a negative absolute position.
            if dlibMove.QuadPart > (*This).llMemLength || dlibMove.QuadPart < 0 {
                WINE_WARN_!(__wine_dbch_dmfileraw,b": requested offset out of range\n\0".as_ptr() as *const ::core::ffi::c_char);
                return E_FAIL;
            }
            /* set to the beginning of the stream */
            (*This).llPos = 0;
        }
        STREAM_SEEK_END => {
            /* TODO: check if this is true... I do think offset should be negative in this case */
            // Diverges from the C, which accepts a move to before the start.
            if dlibMove.QuadPart > 0 || (*This).llMemLength + dlibMove.QuadPart < 0 {
                WINE_WARN_!(__wine_dbch_dmfileraw,b": requested offset out of range\n\0".as_ptr() as *const ::core::ffi::c_char);
                return E_FAIL;
            }
            /* set to the end of the stream */
            (*This).llPos = (*This).llMemLength;
        }
        _ => {
            WINE_ERR_!(__wine_dbch_dmfileraw,b": invalid dwOrigin\n\0".as_ptr() as *const ::core::ffi::c_char);
            return E_FAIL;
        }
    }
    /* now simply add */
    (*This).llPos += dlibMove.QuadPart;

    if !plibNewPosition.is_null() {
        (*plibNewPosition).QuadPart = (*This).llPos as ULONGLONG;
    }

    return S_OK;
}

unsafe extern "system" fn IDirectMusicLoaderResourceStream_IStream_Clone(
    iface: LPSTREAM,
    ppstm: *mut *mut IStream,
) -> HRESULT {
    let This: *mut IDirectMusicLoaderResourceStream = ICOM_THIS_MULTI!(IDirectMusicLoaderResourceStream, StreamVtbl, iface);
    let mut pOther: LPSTREAM = core::ptr::null_mut();
    let mut result: HRESULT;

    TRACE!("(%p, %p)\n", iface, ppstm);
    result = DMUSIC_CreateDirectMusicLoaderResourceStream(core::ptr::addr_of_mut!(pOther) as *mut LPVOID);
    if result < 0 {
        return result;
    }

    IDirectMusicLoaderResourceStream_Attach(
        pOther,
        (*This).pbMemData,
        (*This).llMemLength,
        (*This).llPos,
    );

    TRACE!(": succeeded\n");
    *ppstm = pOther;
    return S_OK;
}
unsafe extern "system" fn IDirectMusicLoaderResourceStream_IStream_Write(
    iface: LPSTREAM,
    pv: *const core::ffi::c_void,
    cb: ULONG,
    pcbWritten: *mut ULONG,
) -> HRESULT {
    ERR!(": should not be needed\n");
    E_NOTIMPL
}
unsafe extern "system" fn IDirectMusicLoaderResourceStream_IStream_SetSize(
    iface: LPSTREAM,
    libNewSize: ULARGE_INTEGER,
) -> HRESULT {
    ERR!(": should not be needed\n");
    E_NOTIMPL
}
unsafe extern "system" fn IDirectMusicLoaderResourceStream_IStream_CopyTo(
    iface: LPSTREAM,
    pstm: *mut IStream,
    cb: ULARGE_INTEGER,
    pcbRead: *mut ULARGE_INTEGER,
    pcbWritten: *mut ULARGE_INTEGER,
) -> HRESULT {
    ERR!(": should not be needed\n");
    E_NOTIMPL
}
unsafe extern "system" fn IDirectMusicLoaderResourceStream_IStream_Commit(
    iface: LPSTREAM,
    grfCommitFlags: DWORD,
) -> HRESULT {
    ERR!(": should not be needed\n");
    E_NOTIMPL
}
unsafe extern "system" fn IDirectMusicLoaderResourceStream_IStream_Revert(
    iface: LPSTREAM,
) -> HRESULT {
    ERR!(": should not be needed\n");
    E_NOTIMPL
}
unsafe extern "system" fn IDirectMusicLoaderResourceStream_IStream_LockRegion(
    iface: LPSTREAM,
    libOffset: ULARGE_INTEGER,
    cb: ULARGE_INTEGER,
    dwLockType: DWORD,
) -> HRESULT {
    ERR!(": should not be needed\n");
    E_NOTIMPL
}
unsafe extern "system" fn IDirectMusicLoaderResourceStream_IStream_UnlockRegion(
    iface: LPSTREAM,
    libOffset: ULARGE_INTEGER,
    cb: ULARGE_INTEGER,
    dwLockType: DWORD,
) -> HRESULT {
    ERR!(": should not be needed\n");
    E_NOTIMPL
}
unsafe extern "system" fn IDirectMusicLoaderResourceStream_IStream_Stat(
    iface: LPSTREAM,
    pstatstg: *mut STATSTG,
    grfStatFlag: DWORD,
) -> HRESULT {
    ERR!(": should not be needed\n");
    E_NOTIMPL
}
#[no_mangle]
pub unsafe extern "C" fn DMUSIC_CreateDirectMusicLoaderResourceStream(
    ppobj: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let mut obj: *mut IDirectMusicLoaderResourceStream = core::ptr::null_mut();
    WINE_TRACE!("(%p)\n", ppobj);
    *ppobj = core::ptr::null_mut();
    obj = calloc(
        1 as size_t,
        core::mem::size_of::<IDirectMusicLoaderResourceStream>() as size_t,
    ) as *mut IDirectMusicLoaderResourceStream;
    if obj.is_null() {
        return E_OUTOFMEMORY;
    }
    (*obj).StreamVtbl = &raw const DirectMusicLoaderResourceStream_Stream_Vtbl;
    (*obj).dwRef = 0 as LONG; /* will be inited with QueryInterface */

    return IDirectMusicLoaderResourceStream_IStream_QueryInterface(
        &raw mut (*obj).StreamVtbl as LPSTREAM,
        &raw const IID_IStream,
        ppobj,
    );
}

// COM vtable tables — generated from loaderstream.c by vtbl_gen.py
/// loaderstream.c:180 `static const IStreamVtbl loader_stream_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static loader_stream_vtbl: IStreamVtbl = IStreamVtbl {
    QueryInterface: Some(loader_stream_QueryInterface),
    AddRef: Some(loader_stream_AddRef),
    Release: Some(loader_stream_Release),
    Read: Some(loader_stream_Read),
    Write: Some(loader_stream_Write),
    Seek: Some(loader_stream_Seek),
    SetSize: Some(loader_stream_SetSize),
    CopyTo: Some(loader_stream_CopyTo),
    Commit: Some(loader_stream_Commit),
    Revert: Some(loader_stream_Revert),
    LockRegion: Some(loader_stream_LockRegion),
    UnlockRegion: Some(loader_stream_UnlockRegion),
    Stat: Some(loader_stream_Stat),
    Clone: Some(loader_stream_Clone),
};

/// loaderstream.c:232 `static const IDirectMusicGetLoaderVtbl loader_stream_getter_vtbl`  (slot order: rust:types_amd64.rs)
pub static loader_stream_getter_vtbl: IDirectMusicGetLoaderVtbl = IDirectMusicGetLoaderVtbl {
    QueryInterface: Some(loader_stream_getter_QueryInterface),
    AddRef: Some(loader_stream_getter_AddRef),
    Release: Some(loader_stream_getter_Release),
    GetLoader: Some(loader_stream_getter_GetLoader),
};

/// loaderstream.c:417 `static const IStreamVtbl file_stream_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static file_stream_vtbl: IStreamVtbl = IStreamVtbl {
    QueryInterface: Some(file_stream_QueryInterface),
    AddRef: Some(file_stream_AddRef),
    Release: Some(file_stream_Release),
    Read: Some(file_stream_Read),
    Write: Some(file_stream_Write),
    Seek: Some(file_stream_Seek),
    SetSize: Some(file_stream_SetSize),
    CopyTo: Some(file_stream_CopyTo),
    Commit: Some(file_stream_Commit),
    Revert: Some(file_stream_Revert),
    LockRegion: Some(file_stream_LockRegion),
    UnlockRegion: Some(file_stream_UnlockRegion),
    Stat: Some(file_stream_Stat),
    Clone: Some(file_stream_Clone),
};

/// loaderstream.c:644 `static const IStreamVtbl DirectMusicLoaderResourceStream_Stream_Vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static DirectMusicLoaderResourceStream_Stream_Vtbl: IStreamVtbl = IStreamVtbl {
    QueryInterface: Some(IDirectMusicLoaderResourceStream_IStream_QueryInterface),
    AddRef: Some(IDirectMusicLoaderResourceStream_IStream_AddRef),
    Release: Some(IDirectMusicLoaderResourceStream_IStream_Release),
    Read: Some(IDirectMusicLoaderResourceStream_IStream_Read),
    Write: Some(IDirectMusicLoaderResourceStream_IStream_Write),
    Seek: Some(IDirectMusicLoaderResourceStream_IStream_Seek),
    SetSize: Some(IDirectMusicLoaderResourceStream_IStream_SetSize),
    CopyTo: Some(IDirectMusicLoaderResourceStream_IStream_CopyTo),
    Commit: Some(IDirectMusicLoaderResourceStream_IStream_Commit),
    Revert: Some(IDirectMusicLoaderResourceStream_IStream_Revert),
    LockRegion: Some(IDirectMusicLoaderResourceStream_IStream_LockRegion),
    UnlockRegion: Some(IDirectMusicLoaderResourceStream_IStream_UnlockRegion),
    Stat: Some(IDirectMusicLoaderResourceStream_IStream_Stat),
    Clone: Some(IDirectMusicLoaderResourceStream_IStream_Clone),
};
