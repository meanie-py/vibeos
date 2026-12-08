use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(ole): debug channel declaration, provided by the crate's DPRINT macros.
// #define COBJMACROS: preprocessor-only, no Rust equivalent.

#[repr(C)]
pub struct RpcStreamImpl {
    pub IStream_iface: IStream,
    pub RefCount: LONG,
    pub pMsg: PMIDL_STUB_MESSAGE,
    pub size: LPDWORD,
    pub data: *mut u8,
    pub pos: DWORD,
}

unsafe extern "C" fn impl_from_IStream(mut iface: *mut IStream) -> *mut RpcStreamImpl {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(RpcStreamImpl, IStream_iface)) as *mut RpcStreamImpl;
}
unsafe extern "system" fn RpcStream_QueryInterface(
    iface: LPSTREAM,
    riid: REFIID,
    obj: *mut LPVOID,
) -> HRESULT {
    if IsEqualGUID!(core::ptr::addr_of!(IID_IUnknown), riid)
        || IsEqualGUID!(core::ptr::addr_of!(IID_ISequentialStream), riid)
        || IsEqualGUID!(core::ptr::addr_of!(IID_IStream), riid)
    {
        *obj = iface as LPVOID;
        IStream_AddRef(iface);
        return S_OK;
    }

    *obj = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn RpcStream_AddRef(iface: LPSTREAM) -> ULONG {
    let This: *mut RpcStreamImpl = impl_from_IStream(iface as *mut IStream);
    return InterlockedIncrement(core::ptr::addr_of_mut!((*This).RefCount)) as ULONG;
}

unsafe extern "system" fn RpcStream_Release(iface: LPSTREAM) -> ULONG {
    let This: *mut RpcStreamImpl = impl_from_IStream(iface);
    let ref_: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).RefCount)) as ULONG;
    if ref_ == 0 {
        (*(*This).pMsg).Buffer = (*This).data.add(*(*This).size as usize);
        free(This as *mut core::ffi::c_void);
    }
    return ref_;
}

unsafe extern "system" fn RpcStream_Read(iface: LPSTREAM, pv: *mut ::core::ffi::c_void, mut cb: ULONG, pcbRead: *mut ULONG) -> HRESULT {
    let mut This: *mut RpcStreamImpl = impl_from_IStream(iface as *mut IStream);
    let mut hr: HRESULT = S_OK;
    if ((*This).pos as ULONG).wrapping_add(cb) > *(*This).size {
        cb = (*(*This).size).wrapping_sub((*This).pos) as ULONG;
        hr = S_FALSE;
    }
    if cb != 0 {
        memcpy(
            pv,
            (*This).data.offset((*This).pos as isize) as *const ::core::ffi::c_void,
            cb as usize,
        );
        (*This).pos = (*This).pos.wrapping_add(cb) as DWORD;
    }
    if !pcbRead.is_null() {
        *pcbRead = cb;
    }
    return hr;
}

unsafe extern "system" fn RpcStream_Write(
    iface: LPSTREAM,
    pv: *const core::ffi::c_void,
    cb: ULONG,
    pcbWritten: *mut ULONG,
) -> HRESULT {
    let This: *mut RpcStreamImpl = impl_from_IStream(iface as *mut IStream);
    if (*This).data.offset(cb as isize)
        > ((*(*(*This).pMsg).RpcMsg).Buffer as *mut core::ffi::c_uchar)
            .offset((*(*This).pMsg).BufferLength as isize)
    {
        return STG_E_MEDIUMFULL;
    }
    memcpy(
        (*This).data.offset((*This).pos as isize) as *mut core::ffi::c_void,
        pv,
        cb as usize,
    );
    (*This).pos = (*This).pos.wrapping_add(cb);
    if (*This).pos > *(*This).size {
        *(*This).size = (*This).pos;
    }
    if !pcbWritten.is_null() {
        *pcbWritten = cb;
    }
    return S_OK;
}

unsafe extern "system" fn RpcStream_Seek(
    iface: *mut IStream,
    move_0: LARGE_INTEGER,
    origin: DWORD,
    newPos: *mut ULARGE_INTEGER,
) -> HRESULT {
    let mut This: *mut RpcStreamImpl = impl_from_IStream(iface);
    match (origin) as i32 {
        STREAM_SEEK_SET => {
            (*This).pos = move_0.__bindgen_anon_1.LowPart;
        }
        STREAM_SEEK_CUR => {
            (*This).pos = (*This).pos.wrapping_add(move_0.__bindgen_anon_1.LowPart);
        }
        STREAM_SEEK_END => {
            (*This).pos = (*(*This).size).wrapping_add(move_0.__bindgen_anon_1.LowPart);
        }
        _ => return STG_E_INVALIDFUNCTION,
    }
    if !newPos.is_null() {
        (*newPos).u.LowPart = (*This).pos;
        (*newPos).u.HighPart = 0;
    }
    return S_OK;
}

unsafe extern "system" fn RpcStream_SetSize(iface: LPSTREAM, newSize: ULARGE_INTEGER) -> HRESULT {
    let mut This: *mut RpcStreamImpl = impl_from_IStream(iface as *mut IStream);
    *(*This).size = newSize.__bindgen_anon_1.LowPart;
    return S_OK;
}
unsafe extern "system" fn RpcStream_CopyTo(
    iface: *mut IStream,
    dest: *mut IStream,
    len: ULARGE_INTEGER,
    read: *mut ULARGE_INTEGER,
    written: *mut ULARGE_INTEGER,
) -> HRESULT {
    let mut This: *mut RpcStreamImpl = impl_from_IStream(iface);
    WINE_FIXME!("(%p): stub\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn RpcStream_Commit(iface: *mut IStream, flags: DWORD) -> HRESULT {
    let This: *mut RpcStreamImpl = impl_from_IStream(iface);
    let _ = (This, flags);
    return E_NOTIMPL;
}

unsafe extern "system" fn RpcStream_Revert(iface: *mut IStream) -> HRESULT {
    let This: *mut RpcStreamImpl = impl_from_IStream(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn RpcStream_LockRegion(
    iface: *mut IStream,
    offset: ULARGE_INTEGER,
    len: ULARGE_INTEGER,
    locktype: DWORD,
) -> HRESULT {
    let This: *mut RpcStreamImpl = impl_from_IStream(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn RpcStream_UnlockRegion(iface: *mut IStream, offset: ULARGE_INTEGER, len: ULARGE_INTEGER, locktype: DWORD) -> HRESULT {
    let This: *mut RpcStreamImpl = impl_from_IStream(iface);
    FIXME!("(%p): stub\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn RpcStream_Stat(iface: *mut IStream, stat: *mut STATSTG, flag: DWORD) -> HRESULT {
    let mut This: *mut RpcStreamImpl = impl_from_IStream(iface);
    WINE_FIXME!("(%p): stub\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn RpcStream_Clone(iface: *mut IStream, cloned: *mut *mut IStream) -> HRESULT {
    let mut This: *mut RpcStreamImpl = impl_from_IStream(iface);
    let _ = This;
    let _ = cloned;
    return E_NOTIMPL;
}

unsafe extern "C" fn RpcStream_Create(
    mut pStubMsg: PMIDL_STUB_MESSAGE,
    mut init: BOOL,
    mut size: *mut ULONG,
    mut stream: *mut *mut IStream,
) -> HRESULT {
    let mut This: *mut RpcStreamImpl = ::core::ptr::null_mut::<RpcStreamImpl>();
    *stream = ::core::ptr::null_mut::<IStream>();
    This = malloc(::core::mem::size_of::<RpcStreamImpl>() as size_t) as *mut RpcStreamImpl;
    if This.is_null() {
        return E_OUTOFMEMORY;
    }
    (*This).IStream_iface.lpVtbl = &raw const RpcStream_Vtbl;
    (*This).RefCount = 1 as LONG;
    (*This).pMsg = pStubMsg;
    (*This).size = (*pStubMsg).Buffer as LPDWORD;
    (*This).data = (*pStubMsg)
        .Buffer
        .offset(::core::mem::size_of::<DWORD>() as usize as isize);
    (*This).pos = 0 as DWORD;
    if init != 0 {
        *(*This).size = 0 as DWORD;
    }
    WINE_TRACE!("init size=%ld\n", *(*This).size);
    if !size.is_null() {
        *size = *(*This).size as ULONG;
    }
    *stream = &raw mut (*This).IStream_iface;
    return S_OK;
}

unsafe extern "C" fn get_ip_iid(
    mut pStubMsg: PMIDL_STUB_MESSAGE,
    mut pMemory: *mut ::core::ffi::c_uchar,
    mut pFormat: PFORMAT_STRING,
) -> *const IID {
    let mut riid: *const IID = ::core::ptr::null::<IID>();
    if pFormat.is_null() {
        return ::core::ptr::addr_of!(IID_IUnknown);
    }
    if *pFormat.offset(0 as isize) as ::core::ffi::c_int
        != FC_IP as ::core::ffi::c_int
    {
        FIXME!("format=%d\n", *pFormat.offset(0 as isize) as ::core::ffi::c_int);
    }
    if *pFormat.offset(1 as isize) as ::core::ffi::c_int
        == FC_CONSTANT_IID as ::core::ffi::c_int
    {
        riid = pFormat.offset(2 as isize) as *const ::core::ffi::c_uchar
            as *const IID;
    } else {
        ComputeConformance(
            pStubMsg,
            pMemory,
            pFormat.offset(2 as isize),
            0 as ULONG,
        );
        riid = (*pStubMsg).MaxCount as *const IID;
    }
    if riid.is_null() {
        riid = ::core::ptr::addr_of!(IID_IUnknown);
    }
    TRACE!("got %s\n", debugstr_guid(riid as *const _GUID));
    return riid;
}

#[no_mangle]
pub unsafe extern "system" fn NdrInterfacePointerMarshall(
    pStubMsg: PMIDL_STUB_MESSAGE,
    pMemory: *mut ::core::ffi::c_uchar,
    pFormat: PFORMAT_STRING,
) -> *mut ::core::ffi::c_uchar {
    let riid: *const IID = get_ip_iid(pStubMsg, pMemory, pFormat);
    let mut stream: LPSTREAM = core::ptr::null_mut::<IStream>();
    let mut hr: HRESULT;

    (*pStubMsg).MaxCount = 0;
    if (*pStubMsg).Buffer.offset(core::mem::size_of::<DWORD>() as isize)
        <= ((*(*pStubMsg).RpcMsg).Buffer as *mut ::core::ffi::c_uchar)
            .offset((*pStubMsg).BufferLength as isize)
    {
        hr = RpcStream_Create(
            pStubMsg,
            (TRUE) as BOOL,
            core::ptr::null_mut::<ULONG>(),
            core::ptr::addr_of_mut!(stream),
        );
        if hr == S_OK {
            if !pMemory.is_null() {
                hr = CoMarshalInterface(
                    stream,
                    riid,
                    pMemory as LPUNKNOWN,
                    (*pStubMsg).dwDestContext,
                    (*pStubMsg).pvDestContext as LPVOID,
                    MSHLFLAGS_NORMAL,
                );
            }
            IStream_Release(stream);
        }

        if hr < 0 {
            RpcRaiseException(hr as RPC_STATUS);
        }
    }
    return core::ptr::null_mut::<::core::ffi::c_uchar>();
}

#[no_mangle]
pub unsafe extern "system" fn NdrInterfacePointerUnmarshall(
    pStubMsg: PMIDL_STUB_MESSAGE,
    ppMemory: *mut *mut core::ffi::c_uchar,
    pFormat: PFORMAT_STRING,
    fMustAlloc: core::ffi::c_uchar,
) -> *mut core::ffi::c_uchar {
    let unk: *mut *mut IUnknown = ppMemory as *mut *mut IUnknown;
    let mut stream: *mut IStream = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    /* Avoid reference leaks for [in, out] pointers. */
    if (*pStubMsg).IsClient as core::ffi::c_int != 0 && !(*unk).is_null() {
        IUnknown_Release(*unk);
    }

    *unk = core::ptr::null_mut();
    if (*pStubMsg)
        .Buffer
        .offset(core::mem::size_of::<DWORD>() as usize as isize)
        < ((*(*pStubMsg).RpcMsg).Buffer as *mut core::ffi::c_uchar)
            .offset((*pStubMsg).BufferLength as isize)
    {
        let mut size: ULONG = 0;

        hr = RpcStream_Create(
            pStubMsg,
            (FALSE) as BOOL,
            &raw mut size,
            &raw mut stream,
        );
        if hr == S_OK {
            if size != 0 {
                hr = CoUnmarshalInterface(
                    stream,
                    &raw const IID_NULL,
                    unk as *mut LPVOID,
                );
            }

            IStream_Release(stream);
        }

        if hr < 0 {
            RpcRaiseException(hr as RPC_STATUS);
        }
    }
    return core::ptr::null_mut::<core::ffi::c_uchar>();
}

#[no_mangle]
pub unsafe extern "system" fn NdrInterfacePointerBufferSize(
    pStubMsg: PMIDL_STUB_MESSAGE,
    pMemory: *mut u8,
    pFormat: PFORMAT_STRING,
) {
    let riid: *const IID = get_ip_iid(pStubMsg, pMemory, pFormat);
    let mut size: ULONG = 0;

    TRACE!("(%p,%p,%p)\n", pStubMsg, pMemory, pFormat);
    CoGetMarshalSizeMax(
        core::ptr::addr_of_mut!(size),
        riid,
        pMemory as LPUNKNOWN,
        (*pStubMsg).dwDestContext,
        (*pStubMsg).pvDestContext as LPVOID,
        MSHLFLAGS_NORMAL,
    );
    TRACE!("size=%ld\n", size);
    (*pStubMsg).BufferLength = (*pStubMsg).BufferLength.wrapping_add(
        (core::mem::size_of::<DWORD>() + size as usize) as ULONG,
    );
}

#[no_mangle]
pub unsafe extern "system" fn NdrInterfacePointerMemorySize(pStubMsg: PMIDL_STUB_MESSAGE, pFormat: PFORMAT_STRING) -> ULONG {
    let mut size: ULONG;

    size = *((*pStubMsg).Buffer as *mut ULONG);
    (*pStubMsg).Buffer = (*pStubMsg).Buffer.offset(4 as isize);
    (*pStubMsg).MemorySize = (*pStubMsg).MemorySize.wrapping_add(4 as ULONG);

    (*pStubMsg).Buffer = (*pStubMsg).Buffer.offset(size as isize);

    return (*pStubMsg).MemorySize;
}

#[no_mangle]
pub unsafe extern "system" fn NdrInterfacePointerFree(
    pStubMsg: PMIDL_STUB_MESSAGE,
    pMemory: *mut ::core::ffi::c_uchar,
    pFormat: PFORMAT_STRING,
) {
    let mut pUnk: LPUNKNOWN = pMemory as LPUNKNOWN;
    WINE_TRACE!("(%p,%p,%p)\n", pStubMsg, pMemory, pFormat);
    if !pUnk.is_null() {
        IUnknown_Release(pUnk);
    }
}
#[no_mangle]
pub unsafe extern "system" fn NdrOleAllocate(Size: SIZE_T) -> *mut core::ffi::c_void {
    CoTaskMemAlloc(Size)
}

#[no_mangle]
pub unsafe extern "system" fn NdrOleFree(NodeToFree: *mut core::ffi::c_void) {
    CoTaskMemFree(NodeToFree);
}
#[no_mangle]
pub unsafe extern "C" fn create_proxy(iid: *const IID, pUnkOuter: *mut IUnknown, pproxy: *mut *mut IRpcProxyBuffer, ppv: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut clsid: CLSID = core::mem::zeroed();
    let mut psfac: *mut IPSFactoryBuffer = core::ptr::null_mut();
    let mut r: HRESULT;

    r = CoGetPSClsid(iid, core::ptr::addr_of_mut!(clsid));
    if r < 0 {
        return r;
    }

    r = CoGetClassObject(
        core::ptr::addr_of_mut!(clsid),
        CLSCTX_INPROC_SERVER,
        core::ptr::null_mut(),
        core::ptr::addr_of!(IID_IPSFactoryBuffer),
        core::ptr::addr_of_mut!(psfac) as *mut LPVOID,
    );
    if r < 0 {
        return r;
    }

    r = IPSFactoryBuffer_CreateProxy(psfac, pUnkOuter, iid, pproxy, ppv);

    IPSFactoryBuffer_Release(psfac);
    return r;
}
#[no_mangle]
pub unsafe extern "C" fn create_stub(iid: *const IID, pUnk: *mut IUnknown, ppstub: *mut *mut IRpcStubBuffer) -> HRESULT {
    let mut clsid: CLSID = core::mem::zeroed();
    let mut psfac: *mut IPSFactoryBuffer = core::ptr::null_mut();
    let mut r: HRESULT;

    r = CoGetPSClsid(iid, core::ptr::addr_of_mut!(clsid));
    if r < 0 as HRESULT {
        return r;
    }

    r = CoGetClassObject(
        core::ptr::addr_of_mut!(clsid),
        CLSCTX_INPROC_SERVER as DWORD,
        core::ptr::null_mut::<COSERVERINFO>(),
        core::ptr::addr_of!(IID_IPSFactoryBuffer),
        core::ptr::addr_of_mut!(psfac) as *mut LPVOID,
    );
    if r < 0 as HRESULT {
        return r;
    }

    r = IPSFactoryBuffer_CreateStub(psfac, iid, pUnk, ppstub);

    IPSFactoryBuffer_Release(psfac);
    return r;
}

// COM vtable tables — generated from ndr_ole.c by vtbl_gen.py
/// ndr_ole.c:218 `static const IStreamVtbl RpcStream_Vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static RpcStream_Vtbl: IStreamVtbl = IStreamVtbl {
    QueryInterface: Some(RpcStream_QueryInterface),
    AddRef: Some(RpcStream_AddRef),
    Release: Some(RpcStream_Release),
    Read: Some(RpcStream_Read),
    Write: Some(RpcStream_Write),
    Seek: Some(RpcStream_Seek),
    SetSize: Some(RpcStream_SetSize),
    CopyTo: Some(RpcStream_CopyTo),
    Commit: Some(RpcStream_Commit),
    Revert: Some(RpcStream_Revert),
    LockRegion: Some(RpcStream_LockRegion),
    UnlockRegion: Some(RpcStream_UnlockRegion),
    Stat: Some(RpcStream_Stat),
    Clone: Some(RpcStream_Clone),
};
