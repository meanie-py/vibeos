use crate::prelude::*;
use core::ffi::c_void;

// rtlfuncs.h defines these as the _byteswap_* intrinsics, not imports: declared
// extern "system" they linked as _RtlUlongByteSwap@4 on i386, where ntdll exports the
// fastcall @RtlUlongByteSwap@4.
#[inline(always)]
fn RtlUshortByteSwap(x: USHORT) -> USHORT {
    x.swap_bytes()
}
#[inline(always)]
fn RtlUlongByteSwap(x: ULONG) -> ULONG {
    x.swap_bytes()
}
#[inline(always)]
fn RtlUlonglongByteSwap(x: ULONGLONG) -> ULONGLONG {
    x.swap_bytes()
}

// ---- file-scope preamble (translated) ----


#[repr(C)]
pub struct MetadataHandler {
    pub IWICMetadataWriter_iface: IWICMetadataWriter,
    pub ref_: LONG,
    pub IWICPersistStream_iface: IWICPersistStream,
    pub IWICStreamProvider_iface: IWICStreamProvider,
    pub vtable: *const MetadataHandlerVtbl,
    pub items: *mut MetadataItem,
    pub item_count: DWORD,
    pub lock: CRITICAL_SECTION,
}
pub type PMetadataHandler = *mut MetadataHandler;

#[repr(C)]
pub struct MetadataHandlerEnum {
    pub IWICEnumMetadataItem_iface: IWICEnumMetadataItem,
    pub ref_: LONG,
    pub parent: *mut MetadataHandler,
    pub index: DWORD,
}
pub type PMetadataHandlerEnum = *mut MetadataHandlerEnum;

// metadatahandler.c:736: positional `{0, &CLSID_WICUnknownMetadataReader, LoadUnknownMetadata}`; C zero-fills the omitted
// fnSave / fnGetSizeMax, so they are NULL (a reader, is_writer = 0).
pub static mut UnknownMetadataReader_Vtbl: MetadataHandlerVtbl = MetadataHandlerVtbl {
    is_writer: 0,
    clsid: &raw const CLSID_WICUnknownMetadataReader,
    fnLoad: Some(LoadUnknownMetadata),
    fnSave: None,
    fnGetSizeMax: None,
};

#[repr(C)]
pub struct IFD_entry {
    pub id: SHORT,
    pub type_: SHORT,
    pub count: ULONG,
    pub value: LONG,
}

pub const IFD_BYTE: SHORT = 1;
pub const IFD_ASCII: SHORT = 2;
pub const IFD_SHORT: SHORT = 3;
pub const IFD_LONG: SHORT = 4;
pub const IFD_RATIONAL: SHORT = 5;
pub const IFD_SBYTE: SHORT = 6;
pub const IFD_UNDEFINED: SHORT = 7;
pub const IFD_SSHORT: SHORT = 8;
pub const IFD_SLONG: SHORT = 9;
pub const IFD_SRATIONAL: SHORT = 10;
pub const IFD_FLOAT: SHORT = 11;
pub const IFD_DOUBLE: SHORT = 12;
pub const IFD_IFD: SHORT = 13;

// metadatahandler.c:1171: positional `{0, &CLSID_WICIfdMetadataReader, LoadIfdMetadata}`; C zero-fills the omitted
// fnSave / fnGetSizeMax, so they are NULL (a reader, is_writer = 0).
pub static mut IfdMetadataReader_Vtbl: MetadataHandlerVtbl = MetadataHandlerVtbl {
    is_writer: 0,
    clsid: &raw const CLSID_WICIfdMetadataReader,
    fnLoad: Some(LoadIfdMetadata),
    fnSave: None,
    fnGetSizeMax: None,
};


pub const WICPersistOptionDefault: DWORD = 0;

unsafe extern "C" fn impl_from_IWICMetadataWriter(iface: *mut IWICMetadataWriter) -> *mut MetadataHandler {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(MetadataHandler, IWICMetadataWriter_iface)) as *mut MetadataHandler;
}

unsafe extern "C" fn impl_from_IWICPersistStream(iface: *mut IWICPersistStream) -> *mut MetadataHandler {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(MetadataHandler, IWICPersistStream_iface)) as *mut MetadataHandler;
}

unsafe extern "C" fn impl_from_IWICStreamProvider(
    iface: *mut IWICStreamProvider,
) -> *mut MetadataHandler {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(MetadataHandler, IWICStreamProvider_iface),
    ) as *mut MetadataHandler;
}

unsafe extern "C" fn MetadataHandler_FreeItems(This: *mut MetadataHandler) {
    let mut i: DWORD = 0;
    while i < (*This).item_count {
        PropVariantClear(core::ptr::addr_of_mut!((*(*This).items.add(i as usize)).schema));
        PropVariantClear(core::ptr::addr_of_mut!((*(*This).items.add(i as usize)).id));
        PropVariantClear(core::ptr::addr_of_mut!((*(*This).items.add(i as usize)).value));
        i = i.wrapping_add(1);
    }

    free((*This).items as *mut ::core::ffi::c_void);
    (*This).items = core::ptr::null_mut();
    (*This).item_count = 0;
}

unsafe extern "system" fn MetadataHandler_QueryInterface(iface: *mut IWICMetadataWriter, iid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut MetadataHandler = impl_from_IWICMetadataWriter(iface);

    if ppv.is_null() { return E_INVALIDARG; }

    if IsEqualIID!(core::ptr::addr_of!(IID_IUnknown), iid) != 0
        || IsEqualIID!(core::ptr::addr_of!(IID_IWICMetadataReader), iid) != 0
        || (IsEqualIID!(core::ptr::addr_of!(IID_IWICMetadataWriter), iid) != 0 && (*(*This).vtable).is_writer != 0)
    {
        *ppv = core::ptr::addr_of_mut!((*This).IWICMetadataWriter_iface) as *mut core::ffi::c_void;
    }
    else if IsEqualIID!(core::ptr::addr_of!(IID_IPersist), iid) != 0
        || IsEqualIID!(core::ptr::addr_of!(IID_IPersistStream), iid) != 0
        || IsEqualIID!(core::ptr::addr_of!(IID_IWICPersistStream), iid) != 0
    {
        *ppv = core::ptr::addr_of_mut!((*This).IWICPersistStream_iface) as *mut core::ffi::c_void;
    }
    else if IsEqualIID!(core::ptr::addr_of!(IID_IWICStreamProvider), iid) != 0
    {
        *ppv = core::ptr::addr_of_mut!((*This).IWICStreamProvider_iface) as *mut core::ffi::c_void;
    }
    else
    {
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn MetadataHandler_AddRef(iface: *mut IWICMetadataWriter) -> ULONG {
    let mut This: *mut MetadataHandler = impl_from_IWICMetadataWriter(iface);
    let mut r#ref: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as ULONG;
    WINE_TRACE!("(%p) refcount=%lu\n", iface, r#ref);
    return r#ref;
}

unsafe extern "system" fn MetadataHandler_Release(iface: *mut IWICMetadataWriter) -> ULONG {
    let This: *mut MetadataHandler = impl_from_IWICMetadataWriter(iface);
    let ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut ::core::ffi::c_long) as ULONG;

    TRACE!("(%p) refcount=%lu\n", iface, ref_0);

    if ref_0 == 0 {
        MetadataHandler_FreeItems(This);
        (*(*This).lock.DebugInfo).__bindgen_anon_1.Spare[0 as usize] = 0 as DWORD_PTR;
        DeleteCriticalSection(core::ptr::addr_of_mut!((*This).lock));
        free(This as *mut ::core::ffi::c_void);
    }

    return ref_0;
}

unsafe extern "system" fn MetadataHandler_GetMetadataHandlerInfo(iface: *mut IWICMetadataWriter, ppIHandler: *mut *mut IWICMetadataHandlerInfo) -> HRESULT {
    let mut hr: HRESULT;
    let mut component_info: *mut IWICComponentInfo = core::ptr::null_mut();
    let mut This: *mut MetadataHandler = impl_from_IWICMetadataWriter(iface);

    hr = CreateComponentInfo((*(*This).vtable).clsid, core::ptr::addr_of_mut!(component_info));
    if hr < 0 {
        return hr;
    }

    hr = IWICComponentInfo_QueryInterface(
        component_info,
        core::ptr::addr_of!(IID_IWICMetadataHandlerInfo),
        ppIHandler as *mut *mut core::ffi::c_void,
    );

    IWICComponentInfo_Release(component_info);
    return hr;
}

unsafe extern "system" fn MetadataHandler_GetMetadataFormat(
    iface: *mut IWICMetadataWriter,
    pguidMetadataFormat: *mut GUID,
) -> HRESULT {
    let mut hr: HRESULT;
    let mut metadata_info: *mut IWICMetadataHandlerInfo = core::ptr::null_mut();

    if pguidMetadataFormat.is_null() {
        return E_INVALIDARG;
    }

    hr = MetadataHandler_GetMetadataHandlerInfo(iface, core::ptr::addr_of_mut!(metadata_info));
    if hr < 0 {
        return hr;
    }

    hr = IWICMetadataHandlerInfo_GetMetadataFormat(metadata_info, pguidMetadataFormat);
    IWICMetadataHandlerInfo_Release(metadata_info);

    return hr;
}

unsafe extern "system" fn MetadataHandler_GetCount(
    mut iface: *mut IWICMetadataWriter,
    mut pcCount: *mut UINT,
) -> HRESULT {
    let mut This: *mut MetadataHandler = impl_from_IWICMetadataWriter(iface);
    WINE_TRACE!("%p,%p\n", iface, pcCount);
    if pcCount.is_null() {
        return E_INVALIDARG;
    }
    *pcCount = (*This).item_count as UINT;
    return S_OK;
}

unsafe extern "system" fn MetadataHandler_GetValueByIndex(iface: *mut IWICMetadataWriter, index: UINT, schema: *mut PROPVARIANT, id: *mut PROPVARIANT, value: *mut PROPVARIANT) -> HRESULT {
    let mut hr: HRESULT = S_OK;
    let mut This: *mut MetadataHandler = impl_from_IWICMetadataWriter(iface);

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    if index >= (*This).item_count {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));
        return E_INVALIDARG;
    }

    if !schema.is_null() {
        hr = PropVariantCopy(schema, core::ptr::addr_of_mut!((*(*This).items.offset(index as isize)).schema));
    }

    if hr >= 0 && !id.is_null() {
        hr = PropVariantCopy(id, core::ptr::addr_of_mut!((*(*This).items.offset(index as isize)).id));
    }

    if hr >= 0 && !value.is_null() {
        hr = PropVariantCopy(value, core::ptr::addr_of_mut!((*(*This).items.offset(index as isize)).value));
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));
    return hr;
}

unsafe extern "system" fn MetadataHandler_GetValue(
    iface: *mut IWICMetadataWriter,
    schema: *const PROPVARIANT,
    id: *const PROPVARIANT,
    value: *mut PROPVARIANT,
) -> HRESULT {
    let mut i: UINT = 0;
    let mut hr: HRESULT = WINCODEC_ERR_PROPERTYNOTFOUND;
    let mut This: *mut MetadataHandler = impl_from_IWICMetadataWriter(iface);

    if id.is_null() {
        return E_INVALIDARG;
    }

    EnterCriticalSection(&raw mut (*This).lock);

    i = 0;
    'items: while (i as DWORD) < (*This).item_count {
        'next: {
            if !schema.is_null()
                && ((*(*This).items.offset(i as isize)).schema.vt) as u32 != VT_EMPTY
            {
                if PropVariantCompareEx(
                    schema,
                    &raw mut (*(*This).items.offset(i as isize)).schema,
                    0,
                    (PVCF_USESTRCMPI) as i32,
                ) != 0
                {
                    break 'next;
                }
            }

            if PropVariantCompareEx(
                id,
                &raw mut (*(*This).items.offset(i as isize)).id,
                0,
                (PVCF_USESTRCMPI) as i32,
            ) != 0
            {
                break 'next;
            }

            hr = if !value.is_null() {
                PropVariantCopy(
                    value,
                    &raw mut (*(*This).items.offset(i as isize)).value,
                )
            } else {
                S_OK
            };
            break 'items;
        }
        i = i.wrapping_add(1);
    }

    LeaveCriticalSection(&raw mut (*This).lock);
    return hr;
}

unsafe extern "system" fn MetadataHandler_GetEnumerator(
    iface: *mut IWICMetadataWriter,
    ppIEnumMetadata: *mut *mut IWICEnumMetadataItem,
) -> HRESULT {
    let This: *mut MetadataHandler = impl_from_IWICMetadataWriter(iface);
    // TRACE("(%p,%p)\n", iface, ppIEnumMetadata);
    return MetadataHandlerEnum_Create(This, 0 as DWORD, ppIEnumMetadata);
}
unsafe extern "system" fn MetadataHandler_SetValue(
    iface: *mut IWICMetadataWriter,
    pvarSchema: *const PROPVARIANT,
    pvarId: *const PROPVARIANT,
    pvarValue: *const PROPVARIANT,
) -> HRESULT {
    // FIXME("(%p,%p,%p,%p): stub\n", iface, pvarSchema, pvarId, pvarValue);
    E_NOTIMPL
}
unsafe extern "system" fn MetadataHandler_SetValueByIndex(
    iface: *mut IWICMetadataWriter,
    nIndex: UINT,
    pvarSchema: *const PROPVARIANT,
    pvarId: *const PROPVARIANT,
    pvarValue: *const PROPVARIANT,
) -> HRESULT {
    // FIXME("(%p,%u,%p,%p,%p): stub\n", iface, nIndex, pvarSchema, pvarId, pvarValue);
    E_NOTIMPL
}
unsafe extern "system" fn MetadataHandler_RemoveValue(
    iface: *mut IWICMetadataWriter,
    pvarSchema: *const PROPVARIANT,
    pvarId: *const PROPVARIANT,
) -> HRESULT {
    // FIXME("(%p,%p,%p): stub\n", iface, pvarSchema, pvarId);
    E_NOTIMPL
}
unsafe extern "system" fn MetadataHandler_RemoveValueByIndex(
    iface: *mut IWICMetadataWriter,
    nIndex: UINT,
) -> HRESULT {
    // FIXME("(%p,%u): stub\n", iface, nIndex);
    E_NOTIMPL
}

unsafe extern "system" fn MetadataHandler_PersistStream_QueryInterface(iface: *mut IWICPersistStream, iid: *const GUID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut MetadataHandler = impl_from_IWICPersistStream(iface);
    return IWICMetadataWriter_QueryInterface(core::ptr::addr_of_mut!((*This).IWICMetadataWriter_iface), iid, ppv);
}

unsafe extern "system" fn MetadataHandler_PersistStream_AddRef(iface: *mut IWICPersistStream) -> ULONG {
    let mut This: *mut MetadataHandler = impl_from_IWICPersistStream(iface);
    return IWICMetadataWriter_AddRef(core::ptr::addr_of_mut!((*This).IWICMetadataWriter_iface));
}

unsafe extern "system" fn MetadataHandler_PersistStream_Release(iface: *mut IWICPersistStream) -> ULONG {
    let mut This: *mut MetadataHandler = impl_from_IWICPersistStream(iface);
    return IWICMetadataWriter_Release(core::ptr::addr_of_mut!((*This).IWICMetadataWriter_iface));
}
unsafe extern "system" fn MetadataHandler_GetClassID(
    iface: *mut IWICPersistStream,
    pClassID: *mut CLSID,
) -> HRESULT {
    // FIXME("(%p,%p): stub\n", iface, pClassID);
    E_NOTIMPL
}
unsafe extern "system" fn MetadataHandler_IsDirty(iface: *mut IWICPersistStream) -> HRESULT {
    // FIXME("(%p): stub\n", iface);
    E_NOTIMPL
}

unsafe extern "system" fn MetadataHandler_Load(
    iface: *mut IWICPersistStream,
    pStm: *mut IStream,
) -> HRESULT {
    let mut This: *mut MetadataHandler = impl_from_IWICPersistStream(iface);
    return IWICPersistStream_LoadEx(
        core::ptr::addr_of_mut!((*This).IWICPersistStream_iface),
        pStm,
        core::ptr::null::<GUID>(),
        WICPersistOptionDefault,
    );
}
unsafe extern "system" fn MetadataHandler_Save(
    iface: *mut IWICPersistStream,
    pStm: *mut IStream,
    fClearDirty: BOOL,
) -> HRESULT {
    // FIXME("(%p,%p,%i): stub\n", iface, pStm, fClearDirty);
    E_NOTIMPL
}
unsafe extern "system" fn MetadataHandler_GetSizeMax(
    iface: *mut IWICPersistStream,
    pcbSize: *mut ULARGE_INTEGER,
) -> HRESULT {
    // FIXME("(%p,%p): stub\n", iface, pcbSize);
    E_NOTIMPL
}

unsafe extern "system" fn MetadataHandler_LoadEx(
    iface: *mut IWICPersistStream,
    stream: *mut IStream,
    pguidPreferredVendor: *const GUID,
    dwPersistOptions: DWORD,
) -> HRESULT {
    let This: *mut MetadataHandler = impl_from_IWICPersistStream(iface);
    let mut hr: HRESULT = S_OK;
    let mut new_items: *mut MetadataItem = core::ptr::null_mut();
    let mut item_count: DWORD = 0;

    TRACE!(
        "(%p,%p,%s,%lx)\n",
        iface,
        stream,
        debugstr_guid(pguidPreferredVendor),
        dwPersistOptions
    );

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    if !stream.is_null() {
        hr = (*(*This).vtable).fnLoad.unwrap_unchecked()(
            stream,
            pguidPreferredVendor,
            dwPersistOptions,
            core::ptr::addr_of_mut!(new_items),
            core::ptr::addr_of_mut!(item_count),
        );
    }

    if hr >= 0 {
        MetadataHandler_FreeItems(This);
        (*This).items = new_items;
        (*This).item_count = item_count;
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    return hr;
}
unsafe extern "system" fn MetadataHandler_SaveEx(
    iface: *mut IWICPersistStream,
    pIStream: *mut IStream,
    dwPersistOptions: DWORD,
    fClearDirty: BOOL,
) -> HRESULT {
    // FIXME("(%p,%p,%lx,%i): stub\n", iface, pIStream, dwPersistOptions, fClearDirty);
    E_NOTIMPL
}

unsafe extern "system" fn metadatahandler_stream_provider_QueryInterface(iface: *mut IWICStreamProvider, iid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut handler: *mut MetadataHandler = impl_from_IWICStreamProvider(iface);
    return IWICMetadataWriter_QueryInterface(core::ptr::addr_of_mut!((*handler).IWICMetadataWriter_iface), iid, ppv);
}

unsafe extern "system" fn metadatahandler_stream_provider_AddRef(iface: *mut IWICStreamProvider) -> ULONG {
    let mut handler: *mut MetadataHandler = impl_from_IWICStreamProvider(iface);
    return IWICMetadataWriter_AddRef(core::ptr::addr_of_mut!((*handler).IWICMetadataWriter_iface));
}

unsafe extern "system" fn metadatahandler_stream_provider_Release(iface: *mut IWICStreamProvider) -> ULONG {
    let mut handler: *mut MetadataHandler = impl_from_IWICStreamProvider(iface);
    return IWICMetadataWriter_Release(core::ptr::addr_of_mut!((*handler).IWICMetadataWriter_iface));
}
unsafe extern "system" fn metadatahandler_stream_provider_GetStream(
    iface: *mut IWICStreamProvider,
    stream: *mut *mut IStream,
) -> HRESULT {
    // FIXME("%p, %p stub\n", iface, stream);
    E_NOTIMPL
}
unsafe extern "system" fn metadatahandler_stream_provider_GetPersistOptions(
    iface: *mut IWICStreamProvider,
    options: *mut DWORD,
) -> HRESULT {
    // FIXME("%p, %p stub\n", iface, options);
    E_NOTIMPL
}
unsafe extern "system" fn metadatahandler_stream_provider_GetPreferredVendorGUID(
    iface: *mut IWICStreamProvider,
    guid: *mut GUID,
) -> HRESULT {
    // FIXME("%p, %p stub\n", iface, guid);
    E_NOTIMPL
}
unsafe extern "system" fn metadatahandler_stream_provider_RefreshStream(
    iface: *mut IWICStreamProvider,
) -> HRESULT {
    // FIXME("%p stub\n", iface);
    E_NOTIMPL
}
#[no_mangle]
pub unsafe extern "C" fn MetadataReader_Create(vtable: *const MetadataHandlerVtbl, iid: *const IID, ppv: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut This: *mut MetadataHandler;
    let mut hr: HRESULT;

    *ppv = core::ptr::null_mut();

    This = malloc(core::mem::size_of::<MetadataHandler>()) as *mut MetadataHandler;
    if This.is_null() {
        return E_OUTOFMEMORY;
    }

    (*This).IWICMetadataWriter_iface.lpVtbl = core::ptr::addr_of!(MetadataHandler_Vtbl);
    (*This).IWICPersistStream_iface.lpVtbl = core::ptr::addr_of!(MetadataHandler_PersistStream_Vtbl);
    (*This).IWICStreamProvider_iface.lpVtbl = core::ptr::addr_of!(MetadataHandler_StreamProvider_Vtbl);
    (*This).ref_ = 1;
    (*This).vtable = vtable;
    (*This).items = core::ptr::null_mut();
    (*This).item_count = 0;

    if true {
        // __REACTOS__ branch
        InitializeCriticalSection(core::ptr::addr_of_mut!((*This).lock));
    } else {
        // non-__REACTOS__ branch
        InitializeCriticalSectionEx(
            core::ptr::addr_of_mut!((*This).lock),
            0,
            RTL_CRITICAL_SECTION_FLAG_FORCE_DEBUG_INFO,
        );
    }
    (*(*This).lock.DebugInfo).__bindgen_anon_1.Spare[0 as usize] =
        concat!(file!(), ": MetadataHandler.lock\0").as_ptr() as DWORD_PTR;

    hr = IWICMetadataWriter_QueryInterface(core::ptr::addr_of_mut!((*This).IWICMetadataWriter_iface), iid, ppv);

    IWICMetadataWriter_Release(core::ptr::addr_of_mut!((*This).IWICMetadataWriter_iface));

    return hr;
}

unsafe extern "C" fn impl_from_IWICEnumMetadataItem(
    iface: *mut IWICEnumMetadataItem,
) -> *mut MetadataHandlerEnum {
    return (iface as *mut u8).wrapping_sub(
        core::mem::offset_of!(MetadataHandlerEnum, IWICEnumMetadataItem_iface),
    ) as *mut MetadataHandlerEnum;
}

unsafe extern "system" fn MetadataHandlerEnum_QueryInterface(iface: *mut IWICEnumMetadataItem, iid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut MetadataHandlerEnum = impl_from_IWICEnumMetadataItem(iface);

    if ppv.is_null() { return E_INVALIDARG; }

    if IsEqualIID!(core::ptr::addr_of!(IID_IUnknown), iid) != 0 ||
        IsEqualIID!(core::ptr::addr_of!(IID_IWICEnumMetadataItem), iid) != 0
    {
        *ppv = core::ptr::addr_of_mut!((*This).IWICEnumMetadataItem_iface) as *mut core::ffi::c_void;
    }
    else
    {
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn MetadataHandlerEnum_AddRef(iface: *mut IWICEnumMetadataItem) -> ULONG {
    let This: *mut MetadataHandlerEnum = impl_from_IWICEnumMetadataItem(iface);
    let ref_0: ULONG =
        InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut ::core::ffi::c_long)
            as ULONG;
    WINE_TRACE!("(%p) refcount=%lu\n", iface, ref_0);
    return ref_0;
}

unsafe extern "system" fn MetadataHandlerEnum_Release(iface: *mut IWICEnumMetadataItem) -> ULONG {
    let This: *mut MetadataHandlerEnum = impl_from_IWICEnumMetadataItem(iface);
    let mut ref_0: ULONG = InterlockedDecrement(&raw mut (*This).ref_ as *mut ::core::ffi::c_long) as ULONG;

    if ref_0 == 0 {
        IWICMetadataWriter_Release(&raw mut (*(*This).parent).IWICMetadataWriter_iface);
        free(This as *mut ::core::ffi::c_void);
    }

    return ref_0;
}

unsafe extern "system" fn MetadataHandlerEnum_Next(
    iface: *mut IWICEnumMetadataItem,
    celt: ULONG,
    rgeltSchema: *mut PROPVARIANT,
    rgeltId: *mut PROPVARIANT,
    rgeltValue: *mut PROPVARIANT,
    mut pceltFetched: *mut ULONG,
) -> HRESULT {
    let mut This: *mut MetadataHandlerEnum = impl_from_IWICEnumMetadataItem(iface);
    let mut new_index: ULONG = 0;
    let mut hr: HRESULT = S_FALSE;
    let mut i: ULONG = 0;
    let mut fetched: ULONG = 0;

    TRACE!("(%p,%li)\n", iface, celt);

    if pceltFetched.is_null() {
        pceltFetched = core::ptr::addr_of_mut!(fetched);
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*(*This).parent).lock));

    if (*This).index >= (*(*This).parent).item_count {
        *pceltFetched = 0;
        LeaveCriticalSection(core::ptr::addr_of_mut!((*(*This).parent).lock));
        return S_FALSE;
    }

    new_index = min!((*(*This).parent).item_count, (*This).index + celt);
    *pceltFetched = new_index.wrapping_sub((*This).index);

    if !rgeltSchema.is_null() {
        i = 0;
        while hr >= 0 && i < *pceltFetched {
            hr = PropVariantCopy(
                rgeltSchema.offset(i as isize),
                core::ptr::addr_of_mut!(
                    (*(*(*This).parent).items.offset((i + (*This).index) as isize)).schema
                ),
            );
            i = i.wrapping_add(1);
        }
    }

    i = 0;
    while hr >= 0 && i < *pceltFetched {
        hr = PropVariantCopy(
            rgeltId.offset(i as isize),
            core::ptr::addr_of_mut!(
                (*(*(*This).parent).items.offset((i + (*This).index) as isize)).id
            ),
        );
        i = i.wrapping_add(1);
    }

    if !rgeltValue.is_null() {
        i = 0;
        while hr >= 0 && i < *pceltFetched {
            hr = PropVariantCopy(
                rgeltValue.offset(i as isize),
                core::ptr::addr_of_mut!(
                    (*(*(*This).parent).items.offset((i + (*This).index) as isize)).value
                ),
            );
            i = i.wrapping_add(1);
        }
    }

    if hr >= 0 {
        (*This).index = new_index;
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*(*This).parent).lock));

    return hr;
}

unsafe extern "system" fn MetadataHandlerEnum_Skip(iface: *mut IWICEnumMetadataItem, celt: ULONG) -> HRESULT {
    let mut This: *mut MetadataHandlerEnum = impl_from_IWICEnumMetadataItem(iface);

    EnterCriticalSection(core::ptr::addr_of_mut!((*(*This).parent).lock));

    (*This).index = (*This).index.wrapping_add(celt);

    LeaveCriticalSection(core::ptr::addr_of_mut!((*(*This).parent).lock));

    return S_OK;
}

unsafe extern "system" fn MetadataHandlerEnum_Reset(iface: *mut IWICEnumMetadataItem) -> HRESULT {
    let This: *mut MetadataHandlerEnum = impl_from_IWICEnumMetadataItem(iface);

    EnterCriticalSection(core::ptr::addr_of_mut!((*(*This).parent).lock));

    (*This).index = 0;

    LeaveCriticalSection(core::ptr::addr_of_mut!((*(*This).parent).lock));

    return S_OK;
}

unsafe extern "system" fn MetadataHandlerEnum_Clone(
    iface: *mut IWICEnumMetadataItem,
    ppIEnumMetadataItem: *mut *mut IWICEnumMetadataItem,
) -> HRESULT {
    let mut This: *mut MetadataHandlerEnum = impl_from_IWICEnumMetadataItem(iface);
    let mut hr: HRESULT;

    EnterCriticalSection(core::ptr::addr_of_mut!((*(*This).parent).lock));

    hr = MetadataHandlerEnum_Create((*This).parent, (*This).index, ppIEnumMetadataItem);

    LeaveCriticalSection(core::ptr::addr_of_mut!((*(*This).parent).lock));

    return hr;
}

unsafe extern "C" fn MetadataHandlerEnum_Create(
    mut parent: *mut MetadataHandler,
    mut index: DWORD,
    mut ppIEnumMetadataItem: *mut *mut IWICEnumMetadataItem,
) -> HRESULT {
    let mut This: *mut MetadataHandlerEnum = core::ptr::null_mut::<MetadataHandlerEnum>();
    if ppIEnumMetadataItem.is_null() {
        return E_INVALIDARG;
    }
    *ppIEnumMetadataItem = core::ptr::null_mut::<IWICEnumMetadataItem>();
    This = malloc(core::mem::size_of::<MetadataHandlerEnum>() as size_t)
        as *mut MetadataHandlerEnum;
    if This.is_null() {
        return E_OUTOFMEMORY;
    }
    IWICMetadataWriter_AddRef(core::ptr::addr_of_mut!((*parent).IWICMetadataWriter_iface));
    (*This).IWICEnumMetadataItem_iface.lpVtbl = core::ptr::addr_of!(MetadataHandlerEnum_Vtbl);
    (*This).ref_ = 1 as LONG;
    (*This).parent = parent;
    (*This).index = index;
    *ppIEnumMetadataItem = core::ptr::addr_of_mut!((*This).IWICEnumMetadataItem_iface);
    return S_OK;
}

unsafe extern "C" fn LoadUnknownMetadata(input: *mut IStream, preferred_vendor: *const GUID, persist_options: DWORD, items: *mut *mut MetadataItem, item_count: *mut DWORD) -> HRESULT {
    let mut hr: HRESULT;
    let mut result: *mut MetadataItem;
    let mut stat: STATSTG = core::mem::zeroed();
    let mut data: *mut BYTE;
    let mut bytesread: ULONG = core::mem::zeroed();

    hr = IStream_Stat(input, core::ptr::addr_of_mut!(stat), STATFLAG_NONAME as DWORD);
    if hr < 0 as HRESULT {
        return hr;
    }

    data = CoTaskMemAlloc(stat.cbSize.QuadPart as SIZE_T) as *mut BYTE;
    if data.is_null() {
        return E_OUTOFMEMORY as HRESULT;
    }

    hr = IStream_Read(
        input,
        data as *mut core::ffi::c_void,
        stat.cbSize.QuadPart as ULONG,
        core::ptr::addr_of_mut!(bytesread),
    );
    if bytesread as ULONGLONG != stat.cbSize.QuadPart {
        hr = E_FAIL as HRESULT;
    }
    if hr != S_OK as HRESULT {
        CoTaskMemFree(data as *mut core::ffi::c_void);
        return hr;
    }

    result = calloc((1 as size_t) as _, (core::mem::size_of::<MetadataItem>() as size_t) as _) as *mut MetadataItem;
    if result.is_null() {
        CoTaskMemFree(data as *mut core::ffi::c_void);
        return E_OUTOFMEMORY as HRESULT;
    }

    PropVariantInit!(core::ptr::addr_of_mut!((*result.offset(0 as isize)).schema));
    PropVariantInit!(core::ptr::addr_of_mut!((*result.offset(0 as isize)).id));
    PropVariantInit!(core::ptr::addr_of_mut!((*result.offset(0 as isize)).value));

    (*result.offset(0 as isize)).value.vt = VT_BLOB as VARTYPE;
    (*result.offset(0 as isize)).value.__bindgen_anon_1.blob.cbSize = bytesread;
    (*result.offset(0 as isize)).value.__bindgen_anon_1.blob.pBlobData = data;

    *items = result;
    *item_count = 1 as DWORD;

    return S_OK as HRESULT;
}
#[no_mangle]
pub unsafe extern "C" fn UnknownMetadataReader_CreateInstance(iid: *const IID, ppv: *mut *mut ::core::ffi::c_void) -> HRESULT {
    return MetadataReader_Create(core::ptr::addr_of!(UnknownMetadataReader_Vtbl), iid, ppv);
}

unsafe extern "C" fn tag_to_vt(tag: SHORT) -> ::core::ffi::c_int {
    static tag2vt: [::core::ffi::c_int; 14] = [
        VT_EMPTY as ::core::ffi::c_int,
        VT_UI1 as ::core::ffi::c_int,
        VT_LPSTR as ::core::ffi::c_int,
        VT_UI2 as ::core::ffi::c_int,
        VT_UI4 as ::core::ffi::c_int,
        VT_UI8 as ::core::ffi::c_int,
        VT_I1 as ::core::ffi::c_int,
        VT_BLOB as ::core::ffi::c_int,
        VT_I2 as ::core::ffi::c_int,
        VT_I4 as ::core::ffi::c_int,
        VT_I8 as ::core::ffi::c_int,
        VT_R4 as ::core::ffi::c_int,
        VT_R8 as ::core::ffi::c_int,
        VT_BLOB as ::core::ffi::c_int,
    ];
    return if (tag as ::core::ffi::c_int) > (0 as ::core::ffi::c_int)
        && (tag as ::core::ffi::c_int) <= (13 as ::core::ffi::c_int)
    {
        tag2vt[tag as usize]
    } else {
        VT_BLOB as ::core::ffi::c_int
    };
}

unsafe extern "C" fn load_IFD_entry(
    input: *mut IStream,
    entry: *const IFD_entry,
    item: *mut MetadataItem,
    native_byte_order: BOOL,
) -> HRESULT {
    let mut count: ULONG = 0;
    let mut value: ULONG = 0;
    let mut i: ULONG = 0;
    let mut bytesread: ULONG = 0;
    let mut type_0: SHORT = 0;
    let mut pos: LARGE_INTEGER = core::mem::zeroed();
    let mut hr: HRESULT = 0;

    (*item).schema.vt = (VT_EMPTY) as u16;
    (*item).id.vt = (VT_UI2) as u16;
    (*item).id.__bindgen_anon_1.uiVal = (*entry).id as USHORT;
    if native_byte_order == 0 {
        (*item).id.__bindgen_anon_1.uiVal = RtlUshortByteSwap((*item).id.__bindgen_anon_1.uiVal);
    }

    count = (*entry).count;
    if native_byte_order == 0 {
        count = RtlUlongByteSwap(count);
    }
    type_0 = (*entry).type_;
    if native_byte_order == 0 {
        type_0 = RtlUshortByteSwap(type_0 as USHORT) as SHORT;
    }
    (*item).value.vt = tag_to_vt(type_0) as VARTYPE;
    value = (*entry).value as ULONG;
    if native_byte_order == 0 {
        value = RtlUlongByteSwap(value);
    }

    'sw: {
        match type_0 as i32 {
            __c if __c == IFD_BYTE as _ || __c == IFD_SBYTE as _ => {
                if count == 0 {
                    count = 1;
                }

                if count <= 4 {
                    let data: *const BYTE = core::ptr::addr_of!((*entry).value) as *const BYTE;

                    if count == 1 {
                        (*item).value.__bindgen_anon_1.bVal =
                            *data.offset(0 as isize) as UCHAR;
                    } else {
                        (*item).value.vt |= VT_VECTOR as VARTYPE;
                        (*item).value.__bindgen_anon_1.caub.cElems = count;
                        (*item).value.__bindgen_anon_1.caub.pElems =
                            CoTaskMemAlloc(count as SIZE_T) as *mut UCHAR;
                        memcpy(
                            (*item).value.__bindgen_anon_1.caub.pElems as *mut core::ffi::c_void,
                            data as *const core::ffi::c_void,
                            count as usize,
                        );
                    }
                    break 'sw;
                }

                (*item).value.vt |= VT_VECTOR as VARTYPE;
                (*item).value.__bindgen_anon_1.caub.cElems = count;
                (*item).value.__bindgen_anon_1.caub.pElems =
                    CoTaskMemAlloc(count as SIZE_T) as *mut UCHAR;
                if (*item).value.__bindgen_anon_1.caub.pElems.is_null() {
                    return E_OUTOFMEMORY;
                }

                pos.QuadPart = value as LONGLONG;
                hr = IStream_Seek(
                    input,
                    pos,
                    SEEK_SET as DWORD,
                    core::ptr::null_mut::<ULARGE_INTEGER>(),
                );
                if hr < 0 {
                    CoTaskMemFree((*item).value.__bindgen_anon_1.caub.pElems as LPVOID);
                    return hr;
                }
                hr = IStream_Read(
                    input,
                    (*item).value.__bindgen_anon_1.caub.pElems as *mut core::ffi::c_void,
                    count,
                    core::ptr::addr_of_mut!(bytesread),
                );
                if bytesread != count {
                    hr = E_FAIL;
                }
                if hr != S_OK {
                    CoTaskMemFree((*item).value.__bindgen_anon_1.caub.pElems as LPVOID);
                    return hr;
                }
                break 'sw;
            }
            __c if __c == IFD_SHORT as _ || __c == IFD_SSHORT as _ => {
                if count == 0 {
                    count = 1;
                }

                if count <= 2 {
                    let data_0: *const SHORT =
                        core::ptr::addr_of!((*entry).value) as *const SHORT;

                    if count == 1 {
                        (*item).value.__bindgen_anon_1.uiVal =
                            *data_0.offset(0 as isize) as USHORT;
                        if native_byte_order == 0 {
                            (*item).value.__bindgen_anon_1.uiVal =
                                RtlUshortByteSwap((*item).value.__bindgen_anon_1.uiVal);
                        }
                    } else {
                        (*item).value.vt |= VT_VECTOR as VARTYPE;
                        (*item).value.__bindgen_anon_1.caui.cElems = count;
                        (*item).value.__bindgen_anon_1.caui.pElems =
                            CoTaskMemAlloc(count.wrapping_mul(2) as SIZE_T)
                                as *mut USHORT;
                        memcpy(
                            (*item).value.__bindgen_anon_1.caui.pElems as *mut core::ffi::c_void,
                            data_0 as *const core::ffi::c_void,
                            count.wrapping_mul(2) as usize,
                        );
                        i = 0;
                        while i < count {
                            if native_byte_order == 0 {
                                *(*item).value.__bindgen_anon_1.caui.pElems.offset(i as isize) =
                                    RtlUshortByteSwap(
                                        *(*item).value.__bindgen_anon_1.caui.pElems.offset(i as isize),
                                    );
                            }
                            i = i.wrapping_add(1);
                        }
                    }
                    break 'sw;
                }

                (*item).value.vt |= VT_VECTOR as VARTYPE;
                (*item).value.__bindgen_anon_1.caui.cElems = count;
                (*item).value.__bindgen_anon_1.caui.pElems =
                    CoTaskMemAlloc(count.wrapping_mul(2) as SIZE_T)
                        as *mut USHORT;
                if (*item).value.__bindgen_anon_1.caui.pElems.is_null() {
                    return E_OUTOFMEMORY;
                }

                pos.QuadPart = value as LONGLONG;
                hr = IStream_Seek(
                    input,
                    pos,
                    SEEK_SET as DWORD,
                    core::ptr::null_mut::<ULARGE_INTEGER>(),
                );
                if hr < 0 {
                    CoTaskMemFree((*item).value.__bindgen_anon_1.caui.pElems as LPVOID);
                    return hr;
                }
                hr = IStream_Read(
                    input,
                    (*item).value.__bindgen_anon_1.caui.pElems as *mut core::ffi::c_void,
                    count.wrapping_mul(2),
                    core::ptr::addr_of_mut!(bytesread),
                );
                if bytesread != count.wrapping_mul(2) {
                    hr = E_FAIL;
                }
                if hr != S_OK {
                    CoTaskMemFree((*item).value.__bindgen_anon_1.caui.pElems as LPVOID);
                    return hr;
                }
                i = 0;
                while i < count {
                    if native_byte_order == 0 {
                        *(*item).value.__bindgen_anon_1.caui.pElems.offset(i as isize) =
                            RtlUshortByteSwap(
                                *(*item).value.__bindgen_anon_1.caui.pElems.offset(i as isize),
                            );
                    }
                    i = i.wrapping_add(1);
                }
                break 'sw;
            }
            __c if __c == IFD_LONG as _ || __c == IFD_SLONG as _ || __c == IFD_FLOAT as _ => {
                if count == 0 {
                    count = 1;
                }

                if count == 1 {
                    (*item).value.__bindgen_anon_1.ulVal = value;
                    break 'sw;
                }

                (*item).value.vt |= VT_VECTOR as VARTYPE;
                (*item).value.__bindgen_anon_1.caul.cElems = count;
                (*item).value.__bindgen_anon_1.caul.pElems =
                    CoTaskMemAlloc(count.wrapping_mul(4) as SIZE_T)
                        as *mut ULONG;
                if (*item).value.__bindgen_anon_1.caul.pElems.is_null() {
                    return E_OUTOFMEMORY;
                }

                pos.QuadPart = value as LONGLONG;
                hr = IStream_Seek(
                    input,
                    pos,
                    SEEK_SET as DWORD,
                    core::ptr::null_mut::<ULARGE_INTEGER>(),
                );
                if hr < 0 {
                    CoTaskMemFree((*item).value.__bindgen_anon_1.caul.pElems as LPVOID);
                    return hr;
                }
                hr = IStream_Read(
                    input,
                    (*item).value.__bindgen_anon_1.caul.pElems as *mut core::ffi::c_void,
                    count.wrapping_mul(4),
                    core::ptr::addr_of_mut!(bytesread),
                );
                if bytesread != count.wrapping_mul(4) {
                    hr = E_FAIL;
                }
                if hr != S_OK {
                    CoTaskMemFree((*item).value.__bindgen_anon_1.caul.pElems as LPVOID);
                    return hr;
                }
                i = 0;
                while i < count {
                    if native_byte_order == 0 {
                        *(*item).value.__bindgen_anon_1.caul.pElems.offset(i as isize) =
                            RtlUlongByteSwap(
                                *(*item).value.__bindgen_anon_1.caul.pElems.offset(i as isize),
                            );
                    }
                    i = i.wrapping_add(1);
                }
                break 'sw;
            }
            __c if __c == IFD_RATIONAL as _ || __c == IFD_SRATIONAL as _ || __c == IFD_DOUBLE as _ => {
                if count == 0 {
                    (*item).value.vt = (VT_EMPTY) as u16;
                    break 'sw;
                }

                if count == 1 {
                    let mut ull: ULONGLONG = 0;

                    pos.QuadPart = value as LONGLONG;
                    hr = IStream_Seek(
                        input,
                        pos,
                        SEEK_SET as DWORD,
                        core::ptr::null_mut::<ULARGE_INTEGER>(),
                    );
                    if hr < 0 {
                        return hr;
                    }

                    hr = IStream_Read(
                        input,
                        core::ptr::addr_of_mut!(ull) as *mut core::ffi::c_void,
                        core::mem::size_of::<ULONGLONG>() as ULONG,
                        core::ptr::addr_of_mut!(bytesread),
                    );
                    if bytesread as usize != core::mem::size_of::<ULONGLONG>() {
                        hr = E_FAIL;
                    }
                    if hr != S_OK {
                        return hr;
                    }

                    (*item).value.__bindgen_anon_1.uhVal.QuadPart = ull;

                    if type_0 as i32 == (IFD_DOUBLE as i32) {
                        if native_byte_order == 0 {
                            (*item).value.__bindgen_anon_1.uhVal.QuadPart =
                                RtlUlonglongByteSwap((*item).value.__bindgen_anon_1.uhVal.QuadPart);
                        }
                    } else {
                        if native_byte_order == 0 {
                            (*item).value.__bindgen_anon_1.uhVal.__bindgen_anon_1.LowPart =
                                RtlUlongByteSwap(
                                    (*item).value.__bindgen_anon_1.uhVal.__bindgen_anon_1.LowPart
                                        as ULONG,
                                ) as DWORD;
                        }
                        if native_byte_order == 0 {
                            (*item).value.__bindgen_anon_1.uhVal.__bindgen_anon_1.HighPart =
                                RtlUlongByteSwap(
                                    (*item).value.__bindgen_anon_1.uhVal.__bindgen_anon_1.HighPart
                                        as ULONG,
                                ) as DWORD;
                        }
                    }
                    break 'sw;
                } else {
                    (*item).value.vt |= VT_VECTOR as VARTYPE;
                    (*item).value.__bindgen_anon_1.cauh.cElems = count;
                    (*item).value.__bindgen_anon_1.cauh.pElems =
                        CoTaskMemAlloc(count.wrapping_mul(8) as SIZE_T)
                            as *mut ULARGE_INTEGER;
                    if (*item).value.__bindgen_anon_1.cauh.pElems.is_null() {
                        return E_OUTOFMEMORY;
                    }

                    pos.QuadPart = value as LONGLONG;
                    hr = IStream_Seek(
                        input,
                        pos,
                        SEEK_SET as DWORD,
                        core::ptr::null_mut::<ULARGE_INTEGER>(),
                    );
                    if hr < 0 {
                        CoTaskMemFree((*item).value.__bindgen_anon_1.cauh.pElems as LPVOID);
                        return hr;
                    }
                    hr = IStream_Read(
                        input,
                        (*item).value.__bindgen_anon_1.cauh.pElems as *mut core::ffi::c_void,
                        count.wrapping_mul(8),
                        core::ptr::addr_of_mut!(bytesread),
                    );
                    if bytesread != count.wrapping_mul(8) {
                        hr = E_FAIL;
                    }
                    if hr != S_OK {
                        CoTaskMemFree((*item).value.__bindgen_anon_1.cauh.pElems as LPVOID);
                        return hr;
                    }
                    i = 0;
                    while i < count {
                        if type_0 as i32 == (IFD_DOUBLE as i32) {
                            if native_byte_order == 0 {
                                (*(*item).value.__bindgen_anon_1.cauh.pElems.offset(i as isize))
                                    .QuadPart = RtlUlonglongByteSwap(
                                    (*(*item).value.__bindgen_anon_1.cauh.pElems.offset(i as isize))
                                        .QuadPart,
                                );
                            }
                        } else {
                            if native_byte_order == 0 {
                                (*(*item).value.__bindgen_anon_1.cauh.pElems.offset(i as isize))

                                    .__bindgen_anon_1.LowPart = RtlUlongByteSwap(
                                    (*(*item).value.__bindgen_anon_1.cauh.pElems.offset(i as isize))

                                        .__bindgen_anon_1.LowPart as ULONG,
                                ) as DWORD;
                            }
                            if native_byte_order == 0 {
                                (*(*item).value.__bindgen_anon_1.cauh.pElems.offset(i as isize))

                                    .__bindgen_anon_1.HighPart = RtlUlongByteSwap(
                                    (*(*item).value.__bindgen_anon_1.cauh.pElems.offset(i as isize))

                                        .__bindgen_anon_1.HighPart as ULONG,
                                ) as DWORD;
                            }
                        }
                        i = i.wrapping_add(1);
                    }
                }
                break 'sw;
            }
            __c if __c == IFD_ASCII as _ => {
                (*item).value.__bindgen_anon_1.pszVal =
                    CoTaskMemAlloc(count.wrapping_add(1) as SIZE_T)
                        as LPSTR;
                if (*item).value.__bindgen_anon_1.pszVal.is_null() {
                    return E_OUTOFMEMORY;
                }

                if count <= 4 {
                    let data_1: *const core::ffi::c_char =
                        core::ptr::addr_of!((*entry).value) as *const core::ffi::c_char;
                    memcpy(
                        (*item).value.__bindgen_anon_1.pszVal as *mut core::ffi::c_void,
                        data_1 as *const core::ffi::c_void,
                        count as usize,
                    );
                    *(*item).value.__bindgen_anon_1.pszVal.offset(count as isize) =
                        0 as CHAR;
                    break 'sw;
                }

                pos.QuadPart = value as LONGLONG;
                hr = IStream_Seek(
                    input,
                    pos,
                    SEEK_SET as DWORD,
                    core::ptr::null_mut::<ULARGE_INTEGER>(),
                );
                if hr < 0 {
                    CoTaskMemFree((*item).value.__bindgen_anon_1.pszVal as LPVOID);
                    return hr;
                }
                hr = IStream_Read(
                    input,
                    (*item).value.__bindgen_anon_1.pszVal as *mut core::ffi::c_void,
                    count,
                    core::ptr::addr_of_mut!(bytesread),
                );
                if bytesread != count {
                    hr = E_FAIL;
                }
                if hr != S_OK {
                    CoTaskMemFree((*item).value.__bindgen_anon_1.pszVal as LPVOID);
                    return hr;
                }
                *(*item).value.__bindgen_anon_1.pszVal.offset(count as isize) =
                    0 as CHAR;
                break 'sw;
            }
            __c if __c == IFD_UNDEFINED as _ => {
                if count == 0 {
                    (*item).value.vt = (VT_EMPTY) as u16;
                    break 'sw;
                }

                (*item).value.__bindgen_anon_1.blob.pBlobData =
                    CoTaskMemAlloc(count as SIZE_T) as *mut BYTE;
                if (*item).value.__bindgen_anon_1.blob.pBlobData.is_null() {
                    return E_OUTOFMEMORY;
                }

                (*item).value.__bindgen_anon_1.blob.cbSize = count;

                if count <= 4 {
                    let data_2: *const core::ffi::c_char =
                        core::ptr::addr_of!((*entry).value) as *const core::ffi::c_char;
                    memcpy(
                        (*item).value.__bindgen_anon_1.blob.pBlobData as *mut core::ffi::c_void,
                        data_2 as *const core::ffi::c_void,
                        count as usize,
                    );
                    break 'sw;
                }

                pos.QuadPart = value as LONGLONG;
                hr = IStream_Seek(
                    input,
                    pos,
                    SEEK_SET as DWORD,
                    core::ptr::null_mut::<ULARGE_INTEGER>(),
                );
                if hr < 0 {
                    CoTaskMemFree((*item).value.__bindgen_anon_1.blob.pBlobData as LPVOID);
                    return hr;
                }
                hr = IStream_Read(
                    input,
                    (*item).value.__bindgen_anon_1.blob.pBlobData as *mut core::ffi::c_void,
                    count,
                    core::ptr::addr_of_mut!(bytesread),
                );
                if bytesread != count {
                    hr = E_FAIL;
                }
                if hr != S_OK {
                    CoTaskMemFree((*item).value.__bindgen_anon_1.blob.pBlobData as LPVOID);
                    return hr;
                }
                break 'sw;
            }
            _ => {
                FIXME!(
                    "loading field of type %d, count %lu is not implemented\n",
                    type_0 as i32,
                    count
                );
                break 'sw;
            }
        }
    }
    return S_OK;
}

unsafe extern "C" fn LoadIfdMetadata(
    mut input: *mut IStream,
    mut preferred_vendor: *const GUID,
    mut persist_options: DWORD,
    mut items: *mut *mut MetadataItem,
    mut item_count: *mut DWORD,
) -> HRESULT {
    let mut hr: HRESULT = 0;
    let mut result: *mut MetadataItem = core::ptr::null_mut::<MetadataItem>();
    let mut count: USHORT = 0;
    let mut i: USHORT = 0;
    let mut entry: *mut IFD_entry = core::ptr::null_mut::<IFD_entry>();
    let mut native_byte_order: BOOL = (TRUE as i32);
    let mut bytesread: ULONG = 0;

    if persist_options & WICPersistOptionBigEndian as DWORD != 0 {
        native_byte_order = (FALSE as i32);
    }

    hr = IStream_Read(
        input,
        core::ptr::addr_of_mut!(count) as *mut core::ffi::c_void,
        core::mem::size_of::<USHORT>() as ULONG,
        core::ptr::addr_of_mut!(bytesread),
    );
    if bytesread as usize != core::mem::size_of::<USHORT>() as usize {
        hr = E_FAIL;
    }
    if hr != S_OK {
        return hr;
    }

    if native_byte_order == 0 {
        count = RtlUshortByteSwap(count);
    }

    entry = malloc(
        (count as usize).wrapping_mul(core::mem::size_of::<IFD_entry>() as usize),
    ) as *mut IFD_entry;
    if entry.is_null() {
        return E_OUTOFMEMORY;
    }

    hr = IStream_Read(
        input,
        entry as *mut core::ffi::c_void,
        (count as usize).wrapping_mul(core::mem::size_of::<IFD_entry>() as usize) as ULONG,
        core::ptr::addr_of_mut!(bytesread),
    );
    if bytesread as usize
        != (count as usize).wrapping_mul(core::mem::size_of::<IFD_entry>() as usize)
    {
        hr = E_FAIL;
    }
    if hr != S_OK {
        free(entry as *mut core::ffi::c_void);
        return hr;
    }

    /* limit number of IFDs to 4096 to avoid infinite loop */
    i = 0;
    while (i as i32) < 4096 {
        let mut next_ifd_offset: ULONG = 0;
        let mut pos: LARGE_INTEGER = LARGE_INTEGER { QuadPart: 0 };
        let mut next_ifd_count: USHORT = 0;

        hr = IStream_Read(
            input,
            core::ptr::addr_of_mut!(next_ifd_offset) as *mut core::ffi::c_void,
            core::mem::size_of::<ULONG>() as ULONG,
            core::ptr::addr_of_mut!(bytesread),
        );
        if bytesread as usize != core::mem::size_of::<ULONG>() as usize {
            hr = E_FAIL;
        }
        if hr != S_OK {
            break;
        }

        if native_byte_order == 0 {
            next_ifd_offset = RtlUlongByteSwap(next_ifd_offset);
        }
        if next_ifd_offset == 0 {
            break;
        }

        pos.QuadPart = next_ifd_offset as i64;
        hr = IStream_Seek(
            input,
            pos,
            SEEK_SET as DWORD,
            core::ptr::null_mut::<ULARGE_INTEGER>(),
        );
        if hr < 0 {
            break;
        }

        hr = IStream_Read(
            input,
            core::ptr::addr_of_mut!(next_ifd_count) as *mut core::ffi::c_void,
            core::mem::size_of::<USHORT>() as ULONG,
            core::ptr::addr_of_mut!(bytesread),
        );
        if bytesread as usize != core::mem::size_of::<USHORT>() as usize {
            hr = E_FAIL;
        }
        if hr != S_OK {
            break;
        }

        if native_byte_order == 0 {
            next_ifd_count = RtlUshortByteSwap(next_ifd_count);
        }

        pos.QuadPart = (next_ifd_count as usize)
            .wrapping_mul(core::mem::size_of::<IFD_entry>() as usize) as i64;
        hr = IStream_Seek(
            input,
            pos,
            SEEK_CUR as DWORD,
            core::ptr::null_mut::<ULARGE_INTEGER>(),
        );
        if hr < 0 {
            break;
        }

        i = i.wrapping_add(1);
    }

    if hr != S_OK || i as i32 == 4096 {
        free(entry as *mut core::ffi::c_void);
        return WINCODEC_ERR_BADMETADATAHEADER;
    }

    result = calloc(
        (count as usize) as _,
        (core::mem::size_of::<MetadataItem>() as usize) as _,
    ) as *mut MetadataItem;
    if result.is_null() {
        free(entry as *mut core::ffi::c_void);
        return E_OUTOFMEMORY;
    }

    i = 0;
    while (i as i32) < count as i32 {
        hr = load_IFD_entry(
            input,
            entry.offset(i as isize) as *mut IFD_entry,
            result.offset(i as isize) as *mut MetadataItem,
            native_byte_order,
        );
        if hr < 0 {
            free(entry as *mut core::ffi::c_void);
            free(result as *mut core::ffi::c_void);
            return hr;
        }
        i = i.wrapping_add(1);
    }

    free(entry as *mut core::ffi::c_void);

    *items = result;
    *item_count = count as DWORD;

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn IfdMetadataReader_CreateInstance(iid: *const IID, ppv: *mut *mut ::core::ffi::c_void) -> HRESULT {
    return MetadataReader_Create(core::ptr::addr_of!(IfdMetadataReader_Vtbl), iid, ppv);
}

// COM vtable tables — generated from metadatahandler.c by vtbl_gen.py
/// metadatahandler.c:289 `static const IWICMetadataWriterVtbl MetadataHandler_Vtbl`  (slot order: rust:types_amd64.rs)
pub static MetadataHandler_Vtbl: IWICMetadataWriterVtbl = IWICMetadataWriterVtbl {
    QueryInterface: Some(MetadataHandler_QueryInterface),
    AddRef: Some(MetadataHandler_AddRef),
    Release: Some(MetadataHandler_Release),
    GetMetadataFormat: Some(MetadataHandler_GetMetadataFormat),
    GetMetadataHandlerInfo: Some(MetadataHandler_GetMetadataHandlerInfo),
    GetCount: Some(MetadataHandler_GetCount),
    GetValueByIndex: Some(MetadataHandler_GetValueByIndex),
    GetValue: Some(MetadataHandler_GetValue),
    GetEnumerator: Some(MetadataHandler_GetEnumerator),
    SetValue: Some(MetadataHandler_SetValue),
    SetValueByIndex: Some(MetadataHandler_SetValueByIndex),
    RemoveValue: Some(MetadataHandler_RemoveValue),
    RemoveValueByIndex: Some(MetadataHandler_RemoveValueByIndex),
};

/// metadatahandler.c:396 `static const IWICPersistStreamVtbl MetadataHandler_PersistStream_Vtbl`  (slot order: rust:types_amd64.rs)
pub static MetadataHandler_PersistStream_Vtbl: IWICPersistStreamVtbl = IWICPersistStreamVtbl {
    QueryInterface: Some(MetadataHandler_PersistStream_QueryInterface),
    AddRef: Some(MetadataHandler_PersistStream_AddRef),
    Release: Some(MetadataHandler_PersistStream_Release),
    GetClassID: Some(MetadataHandler_GetClassID),
    IsDirty: Some(MetadataHandler_IsDirty),
    Load: Some(MetadataHandler_Load),
    Save: Some(MetadataHandler_Save),
    GetSizeMax: Some(MetadataHandler_GetSizeMax),
    LoadEx: Some(MetadataHandler_LoadEx),
    SaveEx: Some(MetadataHandler_SaveEx),
};

/// metadatahandler.c:455 `static const IWICStreamProviderVtbl MetadataHandler_StreamProvider_Vtbl`  (slot order: rust:types_amd64.rs)
pub static MetadataHandler_StreamProvider_Vtbl: IWICStreamProviderVtbl = IWICStreamProviderVtbl {
    QueryInterface: Some(metadatahandler_stream_provider_QueryInterface),
    AddRef: Some(metadatahandler_stream_provider_AddRef),
    Release: Some(metadatahandler_stream_provider_Release),
    GetStream: Some(metadatahandler_stream_provider_GetStream),
    GetPersistOptions: Some(metadatahandler_stream_provider_GetPersistOptions),
    GetPreferredVendorGUID: Some(metadatahandler_stream_provider_GetPreferredVendorGUID),
    RefreshStream: Some(metadatahandler_stream_provider_RefreshStream),
};

/// metadatahandler.c:655 `static const IWICEnumMetadataItemVtbl MetadataHandlerEnum_Vtbl`  (slot order: rust:types_amd64.rs)
pub static MetadataHandlerEnum_Vtbl: IWICEnumMetadataItemVtbl = IWICEnumMetadataItemVtbl {
    QueryInterface: Some(MetadataHandlerEnum_QueryInterface),
    AddRef: Some(MetadataHandlerEnum_AddRef),
    Release: Some(MetadataHandlerEnum_Release),
    Next: Some(MetadataHandlerEnum_Next),
    Skip: Some(MetadataHandlerEnum_Skip),
    Reset: Some(MetadataHandlerEnum_Reset),
    Clone: Some(MetadataHandlerEnum_Clone),
};
