use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(wincodecs);

#[repr(C)]
pub struct StreamOnMemory {
    pub IStream_iface: IStream,
    pub ref_: LONG,

    pub pbMemory: *mut BYTE,
    pub dwMemsize: DWORD,
    pub dwCurPos: DWORD,

    pub lock: CRITICAL_SECTION, // must be held when pbMemory or dwCurPos is accessed
}

#[repr(C)]
pub struct StreamOnFileHandle {
    pub IStream_iface: IStream,
    pub ref_: LONG,

    pub map: HANDLE,
    pub mem: *mut core::ffi::c_void,
    pub stream: *mut IWICStream,
}

#[repr(C)]
pub struct StreamOnStreamRange {
    pub IStream_iface: IStream,
    pub ref_: LONG,

    pub stream: *mut IStream,
    pub pos: ULARGE_INTEGER,
    pub offset: ULARGE_INTEGER,
    pub max_size: ULARGE_INTEGER,

    pub lock: CRITICAL_SECTION,
}

#[repr(C)]
pub struct IWICStreamImpl {
    pub IWICStream_iface: IWICStream,
    pub ref_: LONG,

    pub pStream: *mut IStream,
}

unsafe extern "C" fn StreamOnMemory_from_IStream(iface: *mut IStream) -> *mut StreamOnMemory {
    return CONTAINING_RECORD!(iface, StreamOnMemory, IStream_iface);
}

unsafe extern "system" fn StreamOnMemory_QueryInterface(iface: *mut IStream, iid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    if ppv.is_null() { return E_INVALIDARG; }

    if IsEqualIID!(core::ptr::addr_of!(IID_IUnknown), iid) != 0 || IsEqualIID!(core::ptr::addr_of!(IID_IStream), iid) != 0 ||
        IsEqualIID!(core::ptr::addr_of!(IID_ISequentialStream), iid) != 0
    {
        *ppv = iface as *mut core::ffi::c_void;
        IUnknown_AddRef(*ppv as *mut IUnknown);
        return S_OK;
    } else {
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }
}

unsafe extern "system" fn StreamOnMemory_AddRef(iface: *mut IStream) -> ULONG {
    let This: *mut StreamOnMemory = StreamOnMemory_from_IStream(iface);
    let ref_: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut ::core::ffi::c_long) as ULONG;

    WINE_TRACE!("(%p) refcount=%lu\n", iface, ref_);

    return ref_;
}

unsafe extern "system" fn StreamOnMemory_Release(iface: *mut IStream) -> ULONG {
    let This: *mut StreamOnMemory = StreamOnMemory_from_IStream(iface);
    let ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as ULONG;

    if ref_0 == 0 as ULONG {
        (*(*This).lock.DebugInfo).__bindgen_anon_1.Spare[0 as usize] = 0 as DWORD_PTR;
        DeleteCriticalSection(core::ptr::addr_of_mut!((*This).lock));
        free(This as *mut core::ffi::c_void);
    }
    ref_0
}

unsafe extern "system" fn StreamOnMemory_Read(iface: *mut IStream, pv: *mut core::ffi::c_void, cb: ULONG, pcbRead: *mut ULONG) -> HRESULT {
    let mut This: *mut StreamOnMemory = StreamOnMemory_from_IStream(iface);
    let mut uBytesRead: ULONG;

    if pv.is_null() { return E_INVALIDARG; }

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).lock));
    uBytesRead = min!(cb, (*This).dwMemsize.wrapping_sub((*This).dwCurPos));
    memmove(pv, (*This).pbMemory.offset((*This).dwCurPos as isize) as *const core::ffi::c_void, uBytesRead as usize);
    (*This).dwCurPos = (*This).dwCurPos.wrapping_add(uBytesRead);
    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    if !pcbRead.is_null() { *pcbRead = uBytesRead; }

    return S_OK;
}

unsafe extern "system" fn StreamOnMemory_Write(iface: *mut IStream, pv: *const core::ffi::c_void, cb: ULONG, pcbWritten: *mut ULONG) -> HRESULT {
    let This: *mut StreamOnMemory = StreamOnMemory_from_IStream(iface);
    let mut hr: HRESULT;

    WINE_TRACE!("(%p, %p, %lu, %p)\n", This, pv, cb, pcbWritten);

    if pv.is_null() {
        return E_INVALIDARG;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).lock));
    if cb > (*This).dwMemsize.wrapping_sub((*This).dwCurPos) {
        hr = STG_E_MEDIUMFULL;
    } else {
        memmove(
            (*This).pbMemory.add((*This).dwCurPos as usize) as *mut core::ffi::c_void,
            pv,
            cb as usize,
        );
        (*This).dwCurPos = (*This).dwCurPos.wrapping_add(cb);
        hr = S_OK;
        if !pcbWritten.is_null() {
            *pcbWritten = cb;
        }
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    return hr;
}

unsafe extern "system" fn StreamOnMemory_Seek(
    iface: *mut IStream,
    dlibMove: LARGE_INTEGER,
    dwOrigin: DWORD,
    plibNewPosition: *mut ULARGE_INTEGER,
) -> HRESULT {
    let mut This: *mut StreamOnMemory = StreamOnMemory_from_IStream(iface);
    let mut NewPosition: LARGE_INTEGER = core::mem::zeroed();
    let mut hr: HRESULT = S_OK;

    TRACE!(
        "(%p, %s, %ld, %p)\n",
        This,
        wine_dbgstr_longlong(dlibMove.QuadPart as ULONGLONG),
        dwOrigin,
        plibNewPosition
    );

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).lock));
    if dwOrigin == STREAM_SEEK_SET {
        NewPosition.QuadPart = dlibMove.QuadPart;
    } else if dwOrigin == STREAM_SEEK_CUR {
        NewPosition.QuadPart = (*This).dwCurPos as LONGLONG + dlibMove.QuadPart;
    } else if dwOrigin == STREAM_SEEK_END {
        NewPosition.QuadPart = (*This).dwMemsize as LONGLONG + dlibMove.QuadPart;
    } else {
        hr = E_INVALIDARG;
    }

    if hr >= 0 {
        if NewPosition.u.HighPart != 0 {
            hr = HRESULT_FROM_WIN32!(ERROR_ARITHMETIC_OVERFLOW);
        } else if NewPosition.QuadPart > (*This).dwMemsize as LONGLONG {
            hr = E_INVALIDARG;
        } else if NewPosition.QuadPart < 0 {
            hr = E_INVALIDARG;
        }
    }

    if hr >= 0 {
        (*This).dwCurPos = NewPosition.u.LowPart;

        if !plibNewPosition.is_null() {
            (*plibNewPosition).QuadPart = (*This).dwCurPos as ULONGLONG;
        }
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    return hr;
}
unsafe extern "system" fn StreamOnMemory_SetSize(
    iface: *mut IStream,
    libNewSize: ULARGE_INTEGER,
) -> HRESULT {
    // TRACE("(%p, %s)\n", iface, wine_dbgstr_longlong(libNewSize.QuadPart));
    E_NOTIMPL
}
unsafe extern "system" fn StreamOnMemory_CopyTo(
    iface: *mut IStream,
    pstm: *mut IStream,
    cb: ULARGE_INTEGER,
    pcbRead: *mut ULARGE_INTEGER,
    pcbWritten: *mut ULARGE_INTEGER,
) -> HRESULT {
    // TRACE("(%p, %p, %s, %p, %p)\n", iface, pstm, wine_dbgstr_longlong(cb.QuadPart), pcbRead, pcbWritten);
    E_NOTIMPL
}
unsafe extern "system" fn StreamOnMemory_Commit(
    iface: *mut IStream,
    grfCommitFlags: DWORD,
) -> HRESULT {
    // TRACE("(%p, %#lx)\n", iface, grfCommitFlags);
    S_OK
}
unsafe extern "system" fn StreamOnMemory_Revert(iface: *mut IStream) -> HRESULT {
    // TRACE("(%p)\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn StreamOnMemory_LockRegion(
    iface: *mut IStream,
    libOffset: ULARGE_INTEGER,
    cb: ULARGE_INTEGER,
    dwLockType: DWORD,
) -> HRESULT {
    // TRACE("(%p, %s, %s, %ld)\n", iface, wine_dbgstr_longlong(libOffset.QuadPart), wine_dbgstr_longlong(cb.QuadPart), dwLockType);
    E_NOTIMPL
}
unsafe extern "system" fn StreamOnMemory_UnlockRegion(
    iface: *mut IStream,
    libOffset: ULARGE_INTEGER,
    cb: ULARGE_INTEGER,
    dwLockType: DWORD,
) -> HRESULT {
    // TRACE("(%p, %s, %s, %ld)\n", iface, wine_dbgstr_longlong(libOffset.QuadPart), wine_dbgstr_longlong(cb.QuadPart), dwLockType);
    E_NOTIMPL
}

unsafe extern "system" fn StreamOnMemory_Stat(iface: *mut IStream, pstatstg: *mut STATSTG, grfStatFlag: DWORD) -> HRESULT {
    let This: *mut StreamOnMemory = StreamOnMemory_from_IStream(iface);

    if pstatstg.is_null() { return E_INVALIDARG; }

    ZeroMemory!(pstatstg as *mut core::ffi::c_void, core::mem::size_of::<STATSTG>());
    (*pstatstg).type_ = STGTY_STREAM as DWORD;
    (*pstatstg).cbSize.QuadPart = (*This).dwMemsize as u64;

    return S_OK;
}
unsafe extern "system" fn StreamOnMemory_Clone(
    iface: *mut IStream,
    ppstm: *mut *mut IStream,
) -> HRESULT {
    // TRACE("(%p, %p)\n", iface, ppstm);
    E_NOTIMPL
}

unsafe extern "C" fn StreamOnFileHandle_from_IStream(iface: *mut IStream) -> *mut StreamOnFileHandle {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(StreamOnFileHandle, IStream_iface)) as *mut StreamOnFileHandle;
}

unsafe extern "system" fn StreamOnFileHandle_QueryInterface(
    iface: *mut IStream,
    iid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    if ppv.is_null() {
        return E_INVALIDARG;
    }

    if IsEqualIID!(core::ptr::addr_of!(IID_IUnknown), iid) != 0
        || IsEqualIID!(core::ptr::addr_of!(IID_IStream), iid) != 0
        || IsEqualIID!(core::ptr::addr_of!(IID_ISequentialStream), iid) != 0
    {
        *ppv = iface as *mut core::ffi::c_void;
        IUnknown_AddRef(*ppv as *mut IUnknown);
        return S_OK;
    } else {
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }
}
unsafe extern "system" fn StreamOnFileHandle_AddRef(iface: *mut IStream) -> ULONG {
    let This: *mut StreamOnFileHandle = StreamOnFileHandle_from_IStream(iface);
    let mut ref_: ULONG =
        InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut i32) as ULONG;

    if ((*__wine_dbch___default).flags as i32) & ((1i32) << (__WINE_DBCL_TRACE as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = (__WINE_DBCL_TRACE as i32);
        ros_dbg_log(
            __dbcl as i32,
            (__dbch as *mut core::ffi::c_void).cast(),
            b"dll/win32/windowscodecs/stream.c\0"
                .as_ptr() as *const i8,
            b"StreamOnFileHandle_AddRef\0".as_ptr() as *const i8,
            313i32,
            b"(%p) refcount=%lu\n\0".as_ptr() as *const i8,
            iface,
            ref_,
        );
    }

    return ref_;
}

unsafe extern "system" fn StreamOnFileHandle_Release(iface: *mut IStream) -> ULONG {
    let This: *mut StreamOnFileHandle = StreamOnFileHandle_from_IStream(iface);
    let mut ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_)) as ULONG;

    if ref_0 == 0 as ULONG {
        IWICStream_Release((*This).stream);
        UnmapViewOfFile((*This).mem as *const core::ffi::c_void);
        CloseHandle((*This).map);
        free(This as *mut core::ffi::c_void);
    }
    return ref_0;
}

unsafe extern "system" fn StreamOnFileHandle_Read(
    iface: *mut IStream,
    pv: *mut ::core::ffi::c_void,
    cb: ULONG,
    pcbRead: *mut ULONG,
) -> HRESULT {
    let mut This: *mut StreamOnFileHandle = StreamOnFileHandle_from_IStream(iface);
    WINE_TRACE!("(%p, %p, %lu, %p)\n", This, pv, cb, pcbRead);
    return IWICStream_Read((*This).stream, pv, cb, pcbRead);
}

unsafe extern "system" fn StreamOnFileHandle_Write(
    iface: *mut IStream,
    pv: *const core::ffi::c_void,
    cb: ULONG,
    pcbWritten: *mut ULONG,
) -> HRESULT {
    ERR!("(%p, %p, %lu, %p)\n", iface, pv, cb, pcbWritten);
    return HRESULT_FROM_WIN32!(ERROR_ACCESS_DENIED);
}

unsafe extern "system" fn StreamOnFileHandle_Seek(
    iface: *mut IStream,
    dlibMove: LARGE_INTEGER,
    dwOrigin: DWORD,
    plibNewPosition: *mut ULARGE_INTEGER,
) -> HRESULT {
    let This: *mut StreamOnFileHandle = StreamOnFileHandle_from_IStream(iface);

    return IWICStream_Seek((*This).stream, dlibMove, dwOrigin, plibNewPosition);
}
unsafe extern "system" fn StreamOnFileHandle_SetSize(
    iface: *mut IStream,
    libNewSize: ULARGE_INTEGER,
) -> HRESULT {
    // TRACE("(%p, %s)\n", iface, wine_dbgstr_longlong(libNewSize.QuadPart));
    E_NOTIMPL
}
unsafe extern "system" fn StreamOnFileHandle_CopyTo(
    iface: *mut IStream,
    pstm: *mut IStream,
    cb: ULARGE_INTEGER,
    pcbRead: *mut ULARGE_INTEGER,
    pcbWritten: *mut ULARGE_INTEGER,
) -> HRESULT {
    // TRACE("(%p, %p, %s, %p, %p)\n", iface, pstm, wine_dbgstr_longlong(cb.QuadPart), pcbRead, pcbWritten);
    E_NOTIMPL
}
unsafe extern "system" fn StreamOnFileHandle_Commit(
    iface: *mut IStream,
    grfCommitFlags: DWORD,
) -> HRESULT {
    // TRACE("(%p, %#lx)\n", iface, grfCommitFlags);
    S_OK
}
unsafe extern "system" fn StreamOnFileHandle_Revert(iface: *mut IStream) -> HRESULT {
    // TRACE("(%p)\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn StreamOnFileHandle_LockRegion(
    iface: *mut IStream,
    libOffset: ULARGE_INTEGER,
    cb: ULARGE_INTEGER,
    dwLockType: DWORD,
) -> HRESULT {
    // TRACE("(%p, %s, %s, %ld)\n", iface, wine_dbgstr_longlong(libOffset.QuadPart), wine_dbgstr_longlong(cb.QuadPart), dwLockType);
    E_NOTIMPL
}
unsafe extern "system" fn StreamOnFileHandle_UnlockRegion(
    iface: *mut IStream,
    libOffset: ULARGE_INTEGER,
    cb: ULARGE_INTEGER,
    dwLockType: DWORD,
) -> HRESULT {
    // TRACE("(%p, %s, %s, %ld)\n", iface, wine_dbgstr_longlong(libOffset.QuadPart), wine_dbgstr_longlong(cb.QuadPart), dwLockType);
    E_NOTIMPL
}

unsafe extern "system" fn StreamOnFileHandle_Stat(
    iface: *mut IStream,
    pstatstg: *mut STATSTG,
    grfStatFlag: DWORD,
) -> HRESULT {
    let mut This: *mut StreamOnFileHandle = StreamOnFileHandle_from_IStream(iface);
    WINE_TRACE!("(%p, %p, %#lx)\n", This, pstatstg, grfStatFlag);
    return IWICStream_Stat((*This).stream, pstatstg, grfStatFlag);
}
unsafe extern "system" fn StreamOnFileHandle_Clone(
    iface: *mut IStream,
    ppstm: *mut *mut IStream,
) -> HRESULT {
    // TRACE("(%p, %p)\n", iface, ppstm);
    E_NOTIMPL
}

unsafe extern "C" fn StreamOnStreamRange_from_IStream(iface: *mut IStream) -> *mut StreamOnStreamRange {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(StreamOnStreamRange, IStream_iface)) as *mut StreamOnStreamRange;
}

unsafe extern "system" fn StreamOnStreamRange_QueryInterface(iface: *mut IStream, iid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    if ppv.is_null() { return E_INVALIDARG; }

    if IsEqualIID!(core::ptr::addr_of!(IID_IUnknown), iid) != 0 || IsEqualIID!(core::ptr::addr_of!(IID_IStream), iid) != 0 ||
        IsEqualIID!(core::ptr::addr_of!(IID_ISequentialStream), iid) != 0
    {
        *ppv = iface as *mut core::ffi::c_void;
        IUnknown_AddRef(*ppv as *mut IUnknown);
        return S_OK;
    }
    else
    {
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }
}

unsafe extern "system" fn StreamOnStreamRange_AddRef(iface: *mut IStream) -> ULONG {
    let mut This: *mut StreamOnStreamRange = StreamOnStreamRange_from_IStream(iface);
    let mut ref_0: ULONG =
        InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as ULONG;

    WINE_TRACE!("(%p) refcount=%lu\n", iface, ref_0);
    return ref_0;
}

unsafe extern "system" fn StreamOnStreamRange_Release(iface: *mut IStream) -> ULONG {
    let This: *mut StreamOnStreamRange = StreamOnStreamRange_from_IStream(iface);
    let ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as ULONG;

    if ref_0 == 0 {
        (*(*This).lock.DebugInfo).__bindgen_anon_1.Spare[0] = 0;
        DeleteCriticalSection(core::ptr::addr_of_mut!((*This).lock));
        IStream_Release((*This).stream);
        free(This as *mut core::ffi::c_void);
    }
    return ref_0;
}

unsafe extern "system" fn StreamOnStreamRange_Read(iface: *mut IStream, pv: *mut core::ffi::c_void, mut cb: ULONG, pcbRead: *mut ULONG) -> HRESULT {
    let mut This: *mut StreamOnStreamRange = StreamOnStreamRange_from_IStream(iface);
    let mut uBytesRead: ULONG = 0 as ULONG;
    let mut hr: HRESULT = 0;
    let mut OldPosition: ULARGE_INTEGER = core::mem::zeroed();
    let mut SetPosition: LARGE_INTEGER = core::mem::zeroed();

    TRACE!("(%p, %p, %lu, %p)\n", This, pv, cb, pcbRead);

    if pv.is_null() {
        return E_INVALIDARG;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).lock));
    SetPosition.QuadPart = 0 as LONGLONG;
    hr = IStream_Seek((*This).stream, SetPosition, STREAM_SEEK_CUR as DWORD, core::ptr::addr_of_mut!(OldPosition));
    if hr >= 0 as HRESULT {
        SetPosition.QuadPart = (*This).pos.QuadPart.wrapping_add((*This).offset.QuadPart) as LONGLONG;
        hr = IStream_Seek((*This).stream, SetPosition, STREAM_SEEK_SET as DWORD, core::ptr::null_mut::<ULARGE_INTEGER>());
    }
    if hr >= 0 as HRESULT {
        if (*This).pos.QuadPart.wrapping_add(cb as ULONGLONG) > (*This).max_size.QuadPart {
            /* This would read past the end of the stream. */
            if (*This).pos.QuadPart > (*This).max_size.QuadPart {
                cb = 0 as ULONG;
            } else {
                cb = (*This).max_size.QuadPart.wrapping_sub((*This).pos.QuadPart) as ULONG;
            }
        }
        hr = IStream_Read((*This).stream, pv, cb, core::ptr::addr_of_mut!(uBytesRead));
        SetPosition.QuadPart = OldPosition.QuadPart as LONGLONG;
        IStream_Seek((*This).stream, SetPosition, STREAM_SEEK_SET as DWORD, core::ptr::null_mut::<ULARGE_INTEGER>());
    }
    if hr >= 0 as HRESULT {
        (*This).pos.QuadPart = (*This).pos.QuadPart.wrapping_add(uBytesRead as ULONGLONG);
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    if hr >= 0 as HRESULT && !pcbRead.is_null() {
        *pcbRead = uBytesRead;
    }

    return hr;
}
unsafe extern "system" fn StreamOnStreamRange_Write(
    iface: *mut IStream,
    pv: *const ::core::ffi::c_void,
    mut cb: ULONG,
    pcbWritten: *mut ULONG,
) -> HRESULT {
    let mut This: *mut StreamOnStreamRange = StreamOnStreamRange_from_IStream(iface);
    let mut hr: HRESULT = 0;
    let mut OldPosition: ULARGE_INTEGER = core::mem::zeroed();
    let mut SetPosition: LARGE_INTEGER = core::mem::zeroed();
    let mut uBytesWritten: ULONG = 0;

    if pv.is_null() {
        return E_INVALIDARG;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).lock));
    SetPosition.QuadPart = 0;
    hr = IStream_Seek(
        (*This).stream,
        SetPosition,
        STREAM_SEEK_CUR as DWORD,
        core::ptr::addr_of_mut!(OldPosition),
    );
    if hr >= 0 {
        SetPosition.QuadPart =
            (*This).pos.QuadPart.wrapping_add((*This).offset.QuadPart) as LONGLONG;
        hr = IStream_Seek(
            (*This).stream,
            SetPosition,
            STREAM_SEEK_SET as DWORD,
            core::ptr::null_mut::<ULARGE_INTEGER>(),
        );
    }
    if hr >= 0 {
        if (*This).pos.QuadPart.wrapping_add(cb as ULONGLONG) > (*This).max_size.QuadPart {
            /* This would read past the end of the stream. */
            if (*This).pos.QuadPart > (*This).max_size.QuadPart {
                cb = 0;
            } else {
                cb = (*This).max_size.QuadPart.wrapping_sub((*This).pos.QuadPart) as ULONG;
            }
        }
        hr = IStream_Write(
            (*This).stream,
            pv,
            cb,
            core::ptr::addr_of_mut!(uBytesWritten),
        );
        SetPosition.QuadPart = OldPosition.QuadPart as LONGLONG;
        IStream_Seek(
            (*This).stream,
            SetPosition,
            STREAM_SEEK_SET as DWORD,
            core::ptr::null_mut::<ULARGE_INTEGER>(),
        );
    }
    if hr >= 0 {
        (*This).pos.QuadPart = (*This)
            .pos
            .QuadPart
            .wrapping_add(uBytesWritten as ULONGLONG);
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    if hr >= 0 && !pcbWritten.is_null() {
        *pcbWritten = uBytesWritten;
    }

    return hr;
}

unsafe extern "system" fn StreamOnStreamRange_Seek(
    iface: *mut IStream,
    dlibMove: LARGE_INTEGER,
    dwOrigin: DWORD,
    plibNewPosition: *mut ULARGE_INTEGER,
) -> HRESULT {
    let This: *mut StreamOnStreamRange = StreamOnStreamRange_from_IStream(iface);
    let mut NewPosition: ULARGE_INTEGER = core::mem::zeroed();
    let mut actual_size: ULARGE_INTEGER = core::mem::zeroed();
    let mut hr: HRESULT = S_OK as HRESULT;
    let mut statstg: STATSTG = core::mem::zeroed();

    WINE_TRACE!("(%p, %s, %ld, %p)\n", This, wine_dbgstr_longlong(dlibMove.QuadPart as ULONGLONG), dwOrigin, plibNewPosition);

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).lock));
    actual_size = (*This).max_size;
    if dwOrigin == STREAM_SEEK_SET as DWORD {
        NewPosition.QuadPart = dlibMove.QuadPart as ULONGLONG;
    } else if dwOrigin == STREAM_SEEK_CUR as DWORD {
        NewPosition.QuadPart = (*This)
            .pos
            .QuadPart
            .wrapping_add(dlibMove.QuadPart as ULONGLONG);
    } else if dwOrigin == STREAM_SEEK_END as DWORD {
        hr = IStream_Stat(
            (*This).stream,
            core::ptr::addr_of_mut!(statstg),
            STATFLAG_NONAME as DWORD,
        );
        if hr >= 0 as HRESULT {
            if (*This)
                .max_size
                .QuadPart
                .wrapping_add((*This).offset.QuadPart)
                > statstg.cbSize.QuadPart
            {
                actual_size.QuadPart = statstg
                    .cbSize
                    .QuadPart
                    .wrapping_sub((*This).offset.QuadPart);
            }
            NewPosition.QuadPart =
                (dlibMove.QuadPart as ULONGLONG).wrapping_add(actual_size.QuadPart);
        }
    } else {
        hr = E_INVALIDARG as HRESULT;
    }

    if hr >= 0 as HRESULT
        && (NewPosition.u.HighPart != 0 as DWORD
            || NewPosition.QuadPart > actual_size.QuadPart)
    {
        hr = WINCODEC_ERR_VALUEOUTOFRANGE as HRESULT;
    }

    if hr >= 0 as HRESULT {
        (*This).pos.QuadPart = NewPosition.QuadPart;
        if !plibNewPosition.is_null() {
            (*plibNewPosition).QuadPart = (*This).pos.QuadPart;
        }
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    return hr;
}
unsafe extern "system" fn StreamOnStreamRange_SetSize(
    iface: *mut IStream,
    libNewSize: ULARGE_INTEGER,
) -> HRESULT {
    // TRACE("(%p, %s)\n", iface, wine_dbgstr_longlong(libNewSize.QuadPart));
    E_NOTIMPL
}
unsafe extern "system" fn StreamOnStreamRange_CopyTo(
    iface: *mut IStream,
    pstm: *mut IStream,
    cb: ULARGE_INTEGER,
    pcbRead: *mut ULARGE_INTEGER,
    pcbWritten: *mut ULARGE_INTEGER,
) -> HRESULT {
    // TRACE("(%p, %p, %s, %p, %p)\n", iface, pstm, wine_dbgstr_longlong(cb.QuadPart), pcbRead, pcbWritten);
    E_NOTIMPL
}

unsafe extern "system" fn StreamOnStreamRange_Commit(iface: *mut IStream, grfCommitFlags: DWORD) -> HRESULT {
    let This: *mut StreamOnStreamRange = StreamOnStreamRange_from_IStream(iface);
    return IStream_Commit((*This).stream, grfCommitFlags);
}
unsafe extern "system" fn StreamOnStreamRange_Revert(iface: *mut IStream) -> HRESULT {
    // TRACE("(%p)\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn StreamOnStreamRange_LockRegion(
    iface: *mut IStream,
    libOffset: ULARGE_INTEGER,
    cb: ULARGE_INTEGER,
    dwLockType: DWORD,
) -> HRESULT {
    // TRACE("(%p, %s, %s, %ld)\n", iface, wine_dbgstr_longlong(libOffset.QuadPart), wine_dbgstr_longlong(cb.QuadPart), dwLockType);
    E_NOTIMPL
}
unsafe extern "system" fn StreamOnStreamRange_UnlockRegion(
    iface: *mut IStream,
    libOffset: ULARGE_INTEGER,
    cb: ULARGE_INTEGER,
    dwLockType: DWORD,
) -> HRESULT {
    // TRACE("(%p, %s, %s, %ld)\n", iface, wine_dbgstr_longlong(libOffset.QuadPart), wine_dbgstr_longlong(cb.QuadPart), dwLockType);
    E_NOTIMPL
}

unsafe extern "system" fn StreamOnStreamRange_Stat(
    iface: *mut IStream,
    pstatstg: *mut STATSTG,
    grfStatFlag: DWORD,
) -> HRESULT {
    let This: *mut StreamOnStreamRange = StreamOnStreamRange_from_IStream(iface);
    let mut hr: HRESULT;

    if pstatstg.is_null() {
        return E_INVALIDARG;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).lock));
    hr = IStream_Stat((*This).stream, pstatstg, grfStatFlag);
    if hr >= 0 {
        (*pstatstg).cbSize.QuadPart = (*pstatstg)
            .cbSize
            .QuadPart
            .wrapping_sub((*This).offset.QuadPart);
        if (*This).max_size.QuadPart < (*pstatstg).cbSize.QuadPart {
            (*pstatstg).cbSize.QuadPart = (*This).max_size.QuadPart;
        }
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    return hr;
}
unsafe extern "system" fn StreamOnStreamRange_Clone(
    iface: *mut IStream,
    ppstm: *mut *mut IStream,
) -> HRESULT {
    // TRACE("(%p, %p)\n", iface, ppstm);
    E_NOTIMPL
}

unsafe extern "C" fn impl_from_IWICStream(iface: *mut IWICStream) -> *mut IWICStreamImpl {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(IWICStreamImpl, IWICStream_iface)) as *mut IWICStreamImpl;
}

unsafe extern "system" fn IWICStreamImpl_QueryInterface(iface: *mut IWICStream, iid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut IWICStreamImpl = impl_from_IWICStream(iface);

    if ppv.is_null() {
        return E_INVALIDARG;
    }

    if IsEqualIID!(&raw const IID_IUnknown, iid) != 0
        || IsEqualIID!(&raw const IID_IStream, iid) != 0
        || IsEqualIID!(&raw const IID_ISequentialStream, iid) != 0
        || IsEqualIID!(&raw const IID_IWICStream, iid) != 0
    {
        *ppv = &raw mut (*This).IWICStream_iface as *mut core::ffi::c_void;
        IUnknown_AddRef(*ppv as *mut IUnknown);
        return S_OK;
    } else {
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }
}

unsafe extern "system" fn IWICStreamImpl_AddRef(iface: *mut IWICStream) -> ULONG {
    let mut This: *mut IWICStreamImpl = impl_from_IWICStream(iface);
    let mut ref_0: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as ULONG;

    return ref_0;
}

unsafe extern "system" fn IWICStreamImpl_Release(iface: *mut IWICStream) -> ULONG {
    let This: *mut IWICStreamImpl = impl_from_IWICStream(iface);
    let ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut core::ffi::c_long) as ULONG;
    WINE_TRACE!("(%p) refcount=%lu\n", iface, ref_0);
    if ref_0 == 0 as ULONG {
        if !(*This).pStream.is_null() {
            IStream_Release((*This).pStream);
        }
        free(This as *mut core::ffi::c_void);
    }
    return ref_0;
}

unsafe extern "system" fn IWICStreamImpl_Read(
    iface: *mut IWICStream,
    pv: *mut core::ffi::c_void,
    cb: ULONG,
    pcbRead: *mut ULONG,
) -> HRESULT {
    let This: *mut IWICStreamImpl = impl_from_IWICStream(iface);

    if (*This).pStream.is_null() {
        return WINCODEC_ERR_NOTINITIALIZED;
    }
    return IStream_Read((*This).pStream, pv, cb, pcbRead);
}

unsafe extern "system" fn IWICStreamImpl_Write(iface: *mut IWICStream, pv: *const core::ffi::c_void, cb: ULONG, pcbWritten: *mut ULONG) -> HRESULT {
    let mut This: *mut IWICStreamImpl = impl_from_IWICStream(iface);

    if (*This).pStream.is_null() { return WINCODEC_ERR_NOTINITIALIZED; }
    return IStream_Write((*This).pStream, pv, cb, pcbWritten);
}

unsafe extern "system" fn IWICStreamImpl_Seek(
    iface: *mut IWICStream,
    dlibMove: LARGE_INTEGER,
    dwOrigin: DWORD,
    plibNewPosition: *mut ULARGE_INTEGER,
) -> HRESULT {
    let mut This: *mut IWICStreamImpl = impl_from_IWICStream(iface);
    WINE_TRACE!("(%p, %s, %ld, %p)\n", This, wine_dbgstr_longlong(dlibMove.QuadPart as ULONGLONG), dwOrigin, plibNewPosition);
    if (*This).pStream.is_null() {
        return WINCODEC_ERR_NOTINITIALIZED;
    }
    return IStream_Seek((*This).pStream, dlibMove, dwOrigin, plibNewPosition);
}

unsafe extern "system" fn IWICStreamImpl_SetSize(
    iface: *mut IWICStream,
    libNewSize: ULARGE_INTEGER,
) -> HRESULT {
    let This: *mut IWICStreamImpl = impl_from_IWICStream(iface);

    if (*This).pStream.is_null() {
        return WINCODEC_ERR_NOTINITIALIZED;
    }
    return IStream_SetSize((*This).pStream, libNewSize);
}

unsafe extern "system" fn IWICStreamImpl_CopyTo(
    iface: *mut IWICStream,
    pstm: *mut IStream,
    cb: ULARGE_INTEGER,
    pcbRead: *mut ULARGE_INTEGER,
    pcbWritten: *mut ULARGE_INTEGER,
) -> HRESULT {
    let mut This: *mut IWICStreamImpl = impl_from_IWICStream(iface);

    if (*This).pStream.is_null() {
        return WINCODEC_ERR_NOTINITIALIZED;
    }
    return IStream_CopyTo((*This).pStream, pstm, cb, pcbRead, pcbWritten);
}

unsafe extern "system" fn IWICStreamImpl_Commit(iface: *mut IWICStream, grfCommitFlags: DWORD) -> HRESULT {
    let mut This: *mut IWICStreamImpl = impl_from_IWICStream(iface);

    if (*This).pStream.is_null() {
        return WINCODEC_ERR_NOTINITIALIZED;
    }
    return IStream_Commit((*This).pStream, grfCommitFlags);
}

unsafe extern "system" fn IWICStreamImpl_Revert(iface: *mut IWICStream) -> HRESULT {
    let This: *mut IWICStreamImpl = impl_from_IWICStream(iface);

    if (*This).pStream.is_null() {
        return WINCODEC_ERR_NOTINITIALIZED;
    }
    return IStream_Revert((*This).pStream);
}

unsafe extern "system" fn IWICStreamImpl_LockRegion(
    mut iface: *mut IWICStream,
    mut libOffset: ULARGE_INTEGER,
    mut cb: ULARGE_INTEGER,
    mut dwLockType: DWORD,
) -> HRESULT {
    let mut This: *mut IWICStreamImpl = impl_from_IWICStream(iface);
    WINE_TRACE!("(%p, %s, %s, %ld)\n", This, wine_dbgstr_longlong(libOffset.QuadPart), wine_dbgstr_longlong(cb.QuadPart), dwLockType);
    if (*This).pStream.is_null() {
        return WINCODEC_ERR_NOTINITIALIZED;
    }
    return IStream_LockRegion((*This).pStream, libOffset, cb, dwLockType);
}

unsafe extern "system" fn IWICStreamImpl_UnlockRegion(
    iface: *mut IWICStream,
    libOffset: ULARGE_INTEGER,
    cb: ULARGE_INTEGER,
    dwLockType: DWORD,
) -> HRESULT {
    let This: *mut IWICStreamImpl = impl_from_IWICStream(iface);

    if (*This).pStream.is_null() {
        return WINCODEC_ERR_NOTINITIALIZED;
    }
    return IStream_UnlockRegion((*This).pStream, libOffset, cb, dwLockType);
}

unsafe extern "system" fn IWICStreamImpl_Stat(iface: *mut IWICStream, pstatstg: *mut STATSTG, grfStatFlag: DWORD) -> HRESULT {
    let This: *mut IWICStreamImpl = impl_from_IWICStream(iface);

    if (*This).pStream.is_null() { return WINCODEC_ERR_NOTINITIALIZED; }
    return IStream_Stat((*This).pStream, pstatstg, grfStatFlag);
}
unsafe extern "system" fn IWICStreamImpl_Clone(iface: *mut IWICStream, ppstm: *mut *mut IStream) -> HRESULT {
    let mut This: *mut IWICStreamImpl = impl_from_IWICStream(iface);

    if (*This).pStream.is_null() {
        return WINCODEC_ERR_NOTINITIALIZED;
    }
    return IStream_Clone((*This).pStream, ppstm);
}

unsafe extern "system" fn IWICStreamImpl_InitializeFromIStream(iface: *mut IWICStream, stream: *mut IStream) -> HRESULT {
    let This: *mut IWICStreamImpl = impl_from_IWICStream(iface);
    let mut hr: HRESULT = S_OK;

    if stream.is_null() {
        return E_INVALIDARG;
    }
    if !(*This).pStream.is_null() {
        return WINCODEC_ERR_WRONGSTATE;
    }

    IStream_AddRef(stream);

    if !InterlockedCompareExchangePointer(
        core::ptr::addr_of_mut!((*This).pStream) as *mut *mut core::ffi::c_void,
        stream as *mut core::ffi::c_void,
        core::ptr::null_mut(),
    )
    .is_null()
    {
        /* Some other thread set the stream first. */
        IStream_Release(stream);
        hr = WINCODEC_ERR_WRONGSTATE;
    }

    return hr;
}

unsafe extern "system" fn IWICStreamImpl_InitializeFromFilename(
    iface: *mut IWICStream,
    wzFileName: LPCWSTR,
    dwDesiredAccess: DWORD,
) -> HRESULT {
    let mut This: *mut IWICStreamImpl = impl_from_IWICStream(iface);
    let mut hr: HRESULT = 0;
    let mut dwMode: DWORD = 0;
    let mut stream: *mut IStream = core::ptr::null_mut::<IStream>();
    WINE_TRACE!("(%p, %s, %lu)\n", iface, debugstr_w(wzFileName as *const WCHAR), dwDesiredAccess);

    if !(*This).pStream.is_null() {
        return WINCODEC_ERR_WRONGSTATE;
    }

    if dwDesiredAccess & (GENERIC_WRITE as DWORD) != 0 {
        dwMode = (STGM_SHARE_DENY_WRITE | STGM_WRITE | STGM_CREATE) as DWORD;
    } else if dwDesiredAccess & (GENERIC_READ as DWORD) != 0 {
        dwMode = (STGM_SHARE_DENY_WRITE | STGM_READ | STGM_FAILIFTHERE) as DWORD;
    } else {
        return E_INVALIDARG;
    }

    hr = SHCreateStreamOnFileW(wzFileName, dwMode, core::ptr::addr_of_mut!(stream));

    if hr >= (0 as HRESULT) {
        if !InterlockedCompareExchangePointer(
            core::ptr::addr_of_mut!((*This).pStream) as *mut *mut core::ffi::c_void,
            stream as *mut core::ffi::c_void,
            core::ptr::null_mut(),
        )
        .is_null()
        {
            /* Some other thread set the stream first. */
            IStream_Release(stream);
            hr = WINCODEC_ERR_WRONGSTATE;
        }
    }

    return hr;
}

unsafe extern "system" fn IWICStreamImpl_InitializeFromMemory(iface: *mut IWICStream, pbBuffer: *mut BYTE, cbBufferSize: DWORD) -> HRESULT {
    let mut This: *mut IWICStreamImpl = impl_from_IWICStream(iface);
    let mut pObject: *mut StreamOnMemory = core::ptr::null_mut();

    if pbBuffer.is_null() {
        return E_INVALIDARG;
    }
    if !(*This).pStream.is_null() {
        return WINCODEC_ERR_WRONGSTATE;
    }

    pObject = malloc(core::mem::size_of::<StreamOnMemory>() as usize) as *mut StreamOnMemory;
    if pObject.is_null() {
        return E_OUTOFMEMORY;
    }

    (*pObject).IStream_iface.lpVtbl = &raw const StreamOnMemory_Vtbl;
    (*pObject).ref_ = 1 as LONG;
    (*pObject).pbMemory = pbBuffer;
    (*pObject).dwMemsize = cbBufferSize;
    (*pObject).dwCurPos = 0 as DWORD;
    if true /* `#ifdef __REACTOS__`: always defined in this build */ {
        InitializeCriticalSection(&raw mut (*pObject).lock);
    } else {
        InitializeCriticalSectionEx(&raw mut (*pObject).lock, 0, RTL_CRITICAL_SECTION_FLAG_FORCE_DEBUG_INFO);
    }
    (*(*pObject).lock.DebugInfo).__bindgen_anon_1.Spare[0 as usize] =
        concat!(file!(), ": StreamOnMemory.lock\0").as_ptr() as DWORD_PTR;

    if !InterlockedCompareExchangePointer(
        &raw mut (*This).pStream as *mut *mut core::ffi::c_void as *mut *mut core::ffi::c_void,
        pObject as *mut core::ffi::c_void,
        core::ptr::null_mut(),
    )
    .is_null()
    {
        /* Some other thread set the stream first. */
        IStream_Release(&raw mut (*pObject).IStream_iface);
        return WINCODEC_ERR_WRONGSTATE;
    }

    return S_OK;
}

unsafe extern "C" fn map_file(file: HANDLE, map: *mut HANDLE, mem: *mut *mut core::ffi::c_void, size: *mut LARGE_INTEGER) -> HRESULT {
    *map = core::ptr::null_mut();
    if GetFileSizeEx(file, size) == 0 {
        return HRESULT_FROM_WIN32!(GetLastError());
    }
    if (*size).u.HighPart != 0 {
        WARN!("file too large\n");
        return E_FAIL;
    }
    *map = CreateFileMappingW(
        file,
        core::ptr::null_mut(),
        PAGE_READONLY,
        0,
        (*size).u.LowPart,
        core::ptr::null(),
    );
    if (*map).is_null() {
        return HRESULT_FROM_WIN32!(GetLastError());
    }
    *mem = MapViewOfFile(
        *map,
        FILE_MAP_READ,
        0,
        0,
        ((*size).u.LowPart) as SIZE_T,
    ) as *mut core::ffi::c_void;
    if (*mem).is_null() {
        CloseHandle(*map);
        return HRESULT_FROM_WIN32!(GetLastError());
    }
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn stream_initialize_from_filehandle(iface: *mut IWICStream, file: HANDLE) -> HRESULT {
    let mut This: *mut IWICStreamImpl = impl_from_IWICStream(iface);
    let mut pObject: *mut StreamOnFileHandle = core::ptr::null_mut();
    let mut stream: *mut IWICStream = core::ptr::null_mut();
    let mut map: HANDLE = core::ptr::null_mut();
    let mut mem: *mut core::ffi::c_void = core::ptr::null_mut();
    let mut size: LARGE_INTEGER = core::mem::zeroed();
    let mut hr: HRESULT = 0;

    WINE_TRACE!("(%p,%p)\n", iface, file);

    if !(*This).pStream.is_null() {
        return WINCODEC_ERR_WRONGSTATE;
    }

    hr = map_file(
        file,
        core::ptr::addr_of_mut!(map),
        core::ptr::addr_of_mut!(mem),
        core::ptr::addr_of_mut!(size),
    );
    if hr < 0 {
        return hr;
    }

    'error: {
        hr = StreamImpl_Create(core::ptr::addr_of_mut!(stream));
        if hr < 0 {
            break 'error;
        }

        hr = IWICStreamImpl_InitializeFromMemory(stream, mem as *mut BYTE, size.u.LowPart);
        if hr < 0 {
            break 'error;
        }

        pObject = malloc(core::mem::size_of::<StreamOnFileHandle>() as usize)
            as *mut StreamOnFileHandle;
        if pObject.is_null() {
            hr = E_OUTOFMEMORY;
            break 'error;
        }
        (*pObject).IStream_iface.lpVtbl = core::ptr::addr_of!(StreamOnFileHandle_Vtbl);
        (*pObject).ref_ = 1;
        (*pObject).map = map;
        (*pObject).mem = mem;
        (*pObject).stream = stream;

        if !InterlockedCompareExchangePointer(
            core::ptr::addr_of_mut!((*This).pStream) as *mut *mut core::ffi::c_void
                as *mut *mut core::ffi::c_void,
            pObject as *mut core::ffi::c_void,
            core::ptr::null_mut(),
        )
        .is_null()
        {
            /* Some other thread set the stream first. */
            IStream_Release(core::ptr::addr_of_mut!((*pObject).IStream_iface));
            return WINCODEC_ERR_WRONGSTATE;
        }
        return S_OK;
    }

    if !stream.is_null() {
        IWICStream_Release(stream);
    }
    UnmapViewOfFile(mem as LPCVOID);
    CloseHandle(map);
    return hr;
}

unsafe extern "system" fn IWICStreamImpl_InitializeFromIStreamRegion(
    mut iface: *mut IWICStream,
    mut pIStream: *mut IStream,
    mut ulOffset: ULARGE_INTEGER,
    mut ulMaxSize: ULARGE_INTEGER,
) -> HRESULT {
    let mut This: *mut IWICStreamImpl = impl_from_IWICStream(iface);
    let mut pObject: *mut StreamOnStreamRange = core::ptr::null_mut::<StreamOnStreamRange>();

    if pIStream.is_null() {
        return E_INVALIDARG;
    }
    if !(*This).pStream.is_null() {
        return WINCODEC_ERR_WRONGSTATE;
    }

    pObject = malloc(core::mem::size_of::<StreamOnStreamRange>() as size_t)
        as *mut StreamOnStreamRange;
    if pObject.is_null() {
        return E_OUTOFMEMORY;
    }

    (*pObject).IStream_iface.lpVtbl = core::ptr::addr_of!(StreamOnStreamRange_Vtbl);
    (*pObject).ref_ = 1;
    IStream_AddRef(pIStream);
    (*pObject).stream = pIStream;
    (*pObject).pos.QuadPart = 0;
    (*pObject).offset = ulOffset;
    (*pObject).max_size = ulMaxSize;
    if true {
        InitializeCriticalSection(core::ptr::addr_of_mut!((*pObject).lock));
    } else {
        InitializeCriticalSectionEx(
            core::ptr::addr_of_mut!((*pObject).lock),
            0,
            RTL_CRITICAL_SECTION_FLAG_FORCE_DEBUG_INFO,
        );
    }
    (*(*pObject).lock.DebugInfo).__bindgen_anon_1.Spare[0 as usize] =
        concat!(file!(), ": StreamOnStreamRange.lock\0").as_ptr() as DWORD_PTR;

    if !InterlockedCompareExchangePointer(
        core::ptr::addr_of_mut!((*This).pStream) as *mut *mut core::ffi::c_void
            as *mut *mut core::ffi::c_void,
        pObject as *mut core::ffi::c_void,
        core::ptr::null_mut(),
    )
    .is_null()
    {
        /* Some other thread set the stream first. */
        IStream_Release(core::ptr::addr_of_mut!((*pObject).IStream_iface));
        return WINCODEC_ERR_WRONGSTATE;
    }

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn StreamImpl_Create(stream: *mut *mut IWICStream) -> HRESULT {
    let mut pObject: *mut IWICStreamImpl = core::ptr::null_mut::<IWICStreamImpl>();

    if stream.is_null() {
        return E_INVALIDARG;
    }

    pObject = malloc(core::mem::size_of::<IWICStreamImpl>() as size_t) as *mut IWICStreamImpl;
    if pObject.is_null() {
        *stream = core::ptr::null_mut::<IWICStream>();
        return E_OUTOFMEMORY;
    }

    (*pObject).IWICStream_iface.lpVtbl = core::ptr::addr_of!(WICStream_Vtbl);
    (*pObject).ref_ = 1 as LONG;
    (*pObject).pStream = core::ptr::null_mut::<IStream>();

    *stream = core::ptr::addr_of_mut!((*pObject).IWICStream_iface);

    return S_OK;
}

// COM vtable tables — generated from stream.c by vtbl_gen.py
/// stream.c:248 `static const IStreamVtbl StreamOnMemory_Vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static StreamOnMemory_Vtbl: IStreamVtbl = IStreamVtbl {
    QueryInterface: Some(StreamOnMemory_QueryInterface),
    AddRef: Some(StreamOnMemory_AddRef),
    Release: Some(StreamOnMemory_Release),
    Read: Some(StreamOnMemory_Read),
    Write: Some(StreamOnMemory_Write),
    Seek: Some(StreamOnMemory_Seek),
    SetSize: Some(StreamOnMemory_SetSize),
    CopyTo: Some(StreamOnMemory_CopyTo),
    Commit: Some(StreamOnMemory_Commit),
    Revert: Some(StreamOnMemory_Revert),
    LockRegion: Some(StreamOnMemory_LockRegion),
    UnlockRegion: Some(StreamOnMemory_UnlockRegion),
    Stat: Some(StreamOnMemory_Stat),
    Clone: Some(StreamOnMemory_Clone),
};

/// stream.c:418 `static const IStreamVtbl StreamOnFileHandle_Vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static StreamOnFileHandle_Vtbl: IStreamVtbl = IStreamVtbl {
    QueryInterface: Some(StreamOnFileHandle_QueryInterface),
    AddRef: Some(StreamOnFileHandle_AddRef),
    Release: Some(StreamOnFileHandle_Release),
    Read: Some(StreamOnFileHandle_Read),
    Write: Some(StreamOnFileHandle_Write),
    Seek: Some(StreamOnFileHandle_Seek),
    SetSize: Some(StreamOnFileHandle_SetSize),
    CopyTo: Some(StreamOnFileHandle_CopyTo),
    Commit: Some(StreamOnFileHandle_Commit),
    Revert: Some(StreamOnFileHandle_Revert),
    LockRegion: Some(StreamOnFileHandle_LockRegion),
    UnlockRegion: Some(StreamOnFileHandle_UnlockRegion),
    Stat: Some(StreamOnFileHandle_Stat),
    Clone: Some(StreamOnFileHandle_Clone),
};

/// stream.c:718 `static const IStreamVtbl StreamOnStreamRange_Vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static StreamOnStreamRange_Vtbl: IStreamVtbl = IStreamVtbl {
    QueryInterface: Some(StreamOnStreamRange_QueryInterface),
    AddRef: Some(StreamOnStreamRange_AddRef),
    Release: Some(StreamOnStreamRange_Release),
    Read: Some(StreamOnStreamRange_Read),
    Write: Some(StreamOnStreamRange_Write),
    Seek: Some(StreamOnStreamRange_Seek),
    SetSize: Some(StreamOnStreamRange_SetSize),
    CopyTo: Some(StreamOnStreamRange_CopyTo),
    Commit: Some(StreamOnStreamRange_Commit),
    Revert: Some(StreamOnStreamRange_Revert),
    LockRegion: Some(StreamOnStreamRange_LockRegion),
    UnlockRegion: Some(StreamOnStreamRange_UnlockRegion),
    Stat: Some(StreamOnStreamRange_Stat),
    Clone: Some(StreamOnStreamRange_Clone),
};

/// stream.c:1132 `static const IWICStreamVtbl WICStream_Vtbl`  (slot order: rust:types_amd64.rs)
pub static WICStream_Vtbl: IWICStreamVtbl = IWICStreamVtbl {
    QueryInterface: Some(IWICStreamImpl_QueryInterface),
    AddRef: Some(IWICStreamImpl_AddRef),
    Release: Some(IWICStreamImpl_Release),
    Read: Some(IWICStreamImpl_Read),
    Write: Some(IWICStreamImpl_Write),
    Seek: Some(IWICStreamImpl_Seek),
    SetSize: Some(IWICStreamImpl_SetSize),
    CopyTo: Some(IWICStreamImpl_CopyTo),
    Commit: Some(IWICStreamImpl_Commit),
    Revert: Some(IWICStreamImpl_Revert),
    LockRegion: Some(IWICStreamImpl_LockRegion),
    UnlockRegion: Some(IWICStreamImpl_UnlockRegion),
    Stat: Some(IWICStreamImpl_Stat),
    Clone: Some(IWICStreamImpl_Clone),
    InitializeFromIStream: Some(IWICStreamImpl_InitializeFromIStream),
    InitializeFromFilename: Some(IWICStreamImpl_InitializeFromFilename),
    InitializeFromMemory: Some(IWICStreamImpl_InitializeFromMemory),
    InitializeFromIStreamRegion: Some(IWICStreamImpl_InitializeFromIStreamRegion),
};
