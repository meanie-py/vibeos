use crate::windowscodecs::clsfactory::create_instance;
use crate::windowscodecs::converter::pixelformat;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(wincodecs): debug channel handled by the crate's DPRINT macros.

#[repr(C)]
pub struct CommonDecoder {
    pub IWICBitmapDecoder_iface: IWICBitmapDecoder,
    pub ref_: LONG,
    pub lock: CRITICAL_SECTION, // must be held when stream or decoder is accessed
    pub stream: *mut IStream,
    pub decoder: *mut decoder,
    pub decoder_info: decoder_info,
    pub file_info: decoder_stat,
    pub cache_options: WICDecodeOptions,
}
pub type PCommonDecoder = *mut CommonDecoder;

#[repr(C)]
pub struct CommonDecoderFrame {
    pub IWICBitmapFrameDecode_iface: IWICBitmapFrameDecode,
    pub IWICMetadataBlockReader_iface: IWICMetadataBlockReader,
    pub ref_: LONG,
    pub parent: *mut CommonDecoder,
    pub frame: DWORD,
    pub decoder_frame: decoder_frame,
    pub metadata_initialized: BOOL,
    pub metadata_count: UINT,
    pub metadata_blocks: *mut decoder_block,
}
pub type PCommonDecoderFrame = *mut CommonDecoderFrame;

unsafe extern "C" fn impl_from_IWICBitmapDecoder(iface: *mut IWICBitmapDecoder) -> *mut CommonDecoder {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(CommonDecoder, IWICBitmapDecoder_iface)) as *mut CommonDecoder;
}

unsafe extern "system" fn CommonDecoder_QueryInterface(iface: *mut IWICBitmapDecoder, iid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut CommonDecoder = impl_from_IWICBitmapDecoder(iface);

    if ppv.is_null() { return E_INVALIDARG; }

    if IsEqualIID!(core::ptr::addr_of!(IID_IUnknown), iid) != 0 || IsEqualIID!(core::ptr::addr_of!(IID_IWICBitmapDecoder), iid) != 0
    {
        *ppv = core::ptr::addr_of_mut!((*This).IWICBitmapDecoder_iface) as *mut core::ffi::c_void;
    }
    else
    {
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}
unsafe extern "system" fn CommonDecoder_AddRef(mut iface: *mut IWICBitmapDecoder) -> ULONG {
    let mut This: *mut CommonDecoder = impl_from_IWICBitmapDecoder(iface);
    let mut ref_0: ULONG =
        InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut core::ffi::c_long)
            as ULONG;

    TRACE!("(%p) refcount=%lu\n", iface, ref_0);

    return ref_0;
}

unsafe extern "system" fn CommonDecoder_Release(iface: *mut IWICBitmapDecoder) -> ULONG {
    let This: *mut CommonDecoder = impl_from_IWICBitmapDecoder(iface);
    let ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as ULONG;

    if ref_0 == 0 {
        if !(*This).stream.is_null() {
            IStream_Release((*This).stream);
        }
        (*(*This).lock.DebugInfo).__bindgen_anon_1.Spare[0 as usize] = 0 as DWORD_PTR;
        DeleteCriticalSection(core::ptr::addr_of_mut!((*This).lock));
        decoder_destroy((*This).decoder);
        free(This as *mut core::ffi::c_void);
    }

    return ref_0;
}
unsafe extern "system" fn CommonDecoder_QueryCapability(iface: *mut IWICBitmapDecoder, stream: *mut IStream, capability: *mut DWORD) -> HRESULT {
    let mut This: *mut CommonDecoder = impl_from_IWICBitmapDecoder(iface);
    let mut hr: HRESULT;

    if stream.is_null() || capability.is_null() {
        return E_INVALIDARG;
    }

    hr = IWICBitmapDecoder_Initialize(iface, stream, 0 /* WICDecodeMetadataCacheOnDemand */);
    if hr != S_OK {
        return hr;
    }

    *capability = (*This).file_info.flags & DECODER_FLAGS_CAPABILITY_MASK as DWORD;
    return S_OK;
}
unsafe extern "system" fn CommonDecoder_Initialize(
    iface: *mut IWICBitmapDecoder,
    pIStream: *mut IStream,
    cacheOptions: WICDecodeOptions,
) -> HRESULT {
    let This: *mut CommonDecoder = impl_from_IWICBitmapDecoder(iface);
    let mut hr: HRESULT = S_OK;

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    if !(*This).stream.is_null() {
        hr = WINCODEC_ERR_WRONGSTATE;
    }

    if hr >= 0 {
        hr = decoder_initialize(
            (*This).decoder,
            pIStream,
            core::ptr::addr_of_mut!((*This).file_info),
        );
    }

    if hr >= 0 {
        (*This).cache_options = cacheOptions;
        (*This).stream = pIStream;
        IStream_AddRef((*This).stream);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    return hr;
}
unsafe extern "system" fn CommonDecoder_GetContainerFormat(iface: *mut IWICBitmapDecoder, pguidContainerFormat: *mut GUID) -> HRESULT {
    let mut This: *mut CommonDecoder = impl_from_IWICBitmapDecoder(iface);
    memcpy(
        pguidContainerFormat as *mut core::ffi::c_void,
        core::ptr::addr_of_mut!((*This).decoder_info.container_format) as *const core::ffi::c_void,
        core::mem::size_of::<GUID>(),
    );
    return S_OK;
}

unsafe extern "system" fn CommonDecoder_GetDecoderInfo(iface: *mut IWICBitmapDecoder, ppIDecoderInfo: *mut *mut IWICBitmapDecoderInfo) -> HRESULT {
    let mut This: *mut CommonDecoder = impl_from_IWICBitmapDecoder(iface);
    TRACE!("(%p,%p)\n", iface, ppIDecoderInfo);

    return get_decoder_info(core::ptr::addr_of_mut!((*This).decoder_info.clsid), ppIDecoderInfo);
}
unsafe extern "system" fn CommonDecoder_CopyPalette(
    iface: *mut IWICBitmapDecoder,
    palette: *mut IWICPalette,
) -> HRESULT {
    // TRACE("(%p,%p)\n", iface, palette);
    WINCODEC_ERR_PALETTEUNAVAILABLE
}

unsafe extern "system" fn CommonDecoder_GetMetadataQueryReader(
    iface: *mut IWICBitmapDecoder,
    reader: *mut *mut IWICMetadataQueryReader,
) -> HRESULT {
    if reader.is_null() {
        return E_INVALIDARG;
    }

    *reader = core::ptr::null_mut();
    return WINCODEC_ERR_UNSUPPORTEDOPERATION;
}
unsafe extern "system" fn CommonDecoder_GetPreview(
    mut iface: *mut IWICBitmapDecoder,
    mut ppIBitmapSource: *mut *mut IWICBitmapSource,
) -> HRESULT {
    WINE_TRACE!("(%p,%p)\n", iface, ppIBitmapSource);
    if ppIBitmapSource.is_null() {
        return E_INVALIDARG;
    }
    *ppIBitmapSource = ::core::ptr::null_mut::<IWICBitmapSource>();
    return WINCODEC_ERR_UNSUPPORTEDOPERATION;
}
unsafe extern "system" fn CommonDecoder_GetColorContexts(
    iface: *mut IWICBitmapDecoder,
    cCount: UINT,
    ppIColorContexts: *mut *mut IWICColorContext,
    pcActualCount: *mut UINT,
) -> HRESULT {
    // TRACE("(%p,%u,%p,%p)\n", iface, cCount, ppIColorContexts, pcActualCount);
    WINCODEC_ERR_UNSUPPORTEDOPERATION
}
unsafe extern "system" fn CommonDecoder_GetThumbnail(
    iface: *mut IWICBitmapDecoder,
    ppIThumbnail: *mut *mut IWICBitmapSource,
) -> HRESULT {
    if ppIThumbnail.is_null() {
        return E_INVALIDARG;
    }

    *ppIThumbnail = core::ptr::null_mut();
    return WINCODEC_ERR_CODECNOTHUMBNAIL;
}

unsafe extern "system" fn CommonDecoder_GetFrameCount(iface: *mut IWICBitmapDecoder, pCount: *mut UINT) -> HRESULT {
    let mut This: *mut CommonDecoder = impl_from_IWICBitmapDecoder(iface);
    if pCount.is_null() {
        return E_INVALIDARG;
    }

    let result_count: UINT = if !(*This).stream.is_null() { (*This).file_info.frame_count } else { 0 };
    unsafe { pCount.write(result_count) };

    return S_OK;
}

unsafe extern "C" fn impl_from_IWICBitmapFrameDecode(
    mut iface: *mut IWICBitmapFrameDecode,
) -> *mut CommonDecoderFrame {
    return (iface as *mut u8).sub(core::mem::offset_of!(CommonDecoderFrame, IWICBitmapFrameDecode_iface))
        as *mut CommonDecoderFrame;
}

unsafe extern "C" fn impl_from_IWICMetadataBlockReader(
    iface: *mut IWICMetadataBlockReader,
) -> *mut CommonDecoderFrame {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(CommonDecoderFrame, IWICMetadataBlockReader_iface),
    ) as *mut CommonDecoderFrame;
}

unsafe extern "system" fn CommonDecoderFrame_QueryInterface(iface: *mut IWICBitmapFrameDecode, iid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut CommonDecoderFrame = impl_from_IWICBitmapFrameDecode(iface);
    if ppv.is_null() { return E_INVALIDARG; }

    if ((IsEqualIID!(core::ptr::addr_of!(IID_IUnknown), iid)) != 0) ||
        ((IsEqualIID!(core::ptr::addr_of!(IID_IWICBitmapSource), iid)) != 0) ||
        ((IsEqualIID!(core::ptr::addr_of!(IID_IWICBitmapFrameDecode), iid)) != 0)
    {
        *ppv = core::ptr::addr_of_mut!((*This).IWICBitmapFrameDecode_iface) as *mut core::ffi::c_void;
    }
    else if ((IsEqualIID!(core::ptr::addr_of!(IID_IWICMetadataBlockReader), iid)) != 0) &&
             ((*(*This).parent).file_info.flags & (WICBitmapDecoderCapabilityCanEnumerateMetadata as DWORD)) != 0
    {
        *ppv = core::ptr::addr_of_mut!((*This).IWICMetadataBlockReader_iface) as *mut core::ffi::c_void;
    }
    else
    {
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn CommonDecoderFrame_AddRef(iface: *mut IWICBitmapFrameDecode) -> ULONG {
    let This: *mut CommonDecoderFrame = impl_from_IWICBitmapFrameDecode(iface);
    let ref_0: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut core::ffi::c_long) as ULONG;

    return ref_0;
}
unsafe extern "system" fn CommonDecoderFrame_Release(iface: *mut IWICBitmapFrameDecode) -> ULONG {
    let This: *mut CommonDecoderFrame = impl_from_IWICBitmapFrameDecode(iface);
    let ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut ::core::ffi::c_long) as ULONG;

    TRACE!("(%p) refcount=%lu\n", iface, ref_0);

    if ref_0 == 0 {
        IWICBitmapDecoder_Release(core::ptr::addr_of_mut!((*(*This).parent).IWICBitmapDecoder_iface));
        free((*This).metadata_blocks as *mut ::core::ffi::c_void);
        free(This as *mut ::core::ffi::c_void);
    }

    return ref_0;
}

unsafe extern "system" fn CommonDecoderFrame_GetSize(iface: *mut IWICBitmapFrameDecode, puiWidth: *mut UINT, puiHeight: *mut UINT) -> HRESULT {
    let mut This: *mut CommonDecoderFrame = impl_from_IWICBitmapFrameDecode(iface);

    if puiWidth.is_null() || puiHeight.is_null() {
        return E_POINTER;
    }

    *puiWidth = (*This).decoder_frame.width;
    *puiHeight = (*This).decoder_frame.height;
    return S_OK;
}
unsafe extern "system" fn CommonDecoderFrame_GetPixelFormat(
    mut iface: *mut IWICBitmapFrameDecode,
    mut pPixelFormat: *mut WICPixelFormatGUID,
) -> HRESULT {
    let mut This: *mut CommonDecoderFrame = impl_from_IWICBitmapFrameDecode(iface);

    if pPixelFormat.is_null() {
        return E_POINTER;
    }
    *pPixelFormat = (*This).decoder_frame.pixel_format as WICPixelFormatGUID;
    return S_OK;
}
unsafe extern "system" fn CommonDecoderFrame_GetResolution(
    iface: *mut IWICBitmapFrameDecode,
    pDpiX: *mut f64,
    pDpiY: *mut f64,
) -> HRESULT {
    let This: *mut CommonDecoderFrame = impl_from_IWICBitmapFrameDecode(iface);
    WINE_TRACE!("(%p,%p,%p)\n", This, pDpiX, pDpiY);
    if pDpiX.is_null() || pDpiY.is_null() {
        return E_POINTER;
    }
    *pDpiX = (*This).decoder_frame.dpix as f64;
    *pDpiY = (*This).decoder_frame.dpiy as f64;
    return S_OK;
}

unsafe extern "system" fn CommonDecoderFrame_CopyPalette(iface: *mut IWICBitmapFrameDecode, pIPalette: *mut IWICPalette) -> HRESULT {
    let This: *mut CommonDecoderFrame = impl_from_IWICBitmapFrameDecode(iface);
    let mut hr: HRESULT = S_OK;
    if (*This).decoder_frame.num_colors != 0 {
        hr = IWICPalette_InitializeCustom(
            pIPalette,
            core::ptr::addr_of_mut!((*This).decoder_frame.palette) as *mut WICColor,
            (*This).decoder_frame.num_colors as UINT,
        );
    } else {
        hr = WINCODEC_ERR_PALETTEUNAVAILABLE;
    }
    return hr;
}
unsafe extern "system" fn CommonDecoderFrame_CopyPixels(
    iface: *mut IWICBitmapFrameDecode,
    mut prc: *const WICRect,
    cbStride: UINT,
    cbBufferSize: UINT,
    pbBuffer: *mut BYTE,
) -> HRESULT {
    let This: *mut CommonDecoderFrame = impl_from_IWICBitmapFrameDecode(iface);
    let mut hr: HRESULT;
    let mut bytesperrow: UINT;
    let mut rect: WICRect = WICRect {
        X: 0,
        Y: 0,
        Width: 0,
        Height: 0,
    };

    WINE_TRACE!("(%p,%s,%u,%u,%p)\n", iface, debug_wic_rect(prc), cbStride, cbBufferSize, pbBuffer);

    if pbBuffer.is_null() {
        return E_POINTER;
    }

    if prc.is_null() {
        rect.X = 0 as INT;
        rect.Y = 0 as INT;
        rect.Width = (*This).decoder_frame.width as INT;
        rect.Height = (*This).decoder_frame.height as INT;
        prc = core::ptr::addr_of!(rect);
    } else {
        if (*prc).X < 0 as INT
            || (*prc).Y < 0 as INT
            || (((*prc).X + (*prc).Width) as UINT) > (*This).decoder_frame.width
            || (((*prc).Y + (*prc).Height) as UINT) > (*This).decoder_frame.height
        {
            return E_INVALIDARG;
        }
    }

    bytesperrow = (*This)
        .decoder_frame
        .bpp
        .wrapping_mul((*prc).Width as UINT)
        .wrapping_add(7 as UINT)
        .wrapping_div(8 as UINT);

    if cbStride < bytesperrow {
        return E_INVALIDARG;
    }

    if cbStride
        .wrapping_mul(((*prc).Height - 1 as INT) as UINT)
        .wrapping_add(bytesperrow)
        > cbBufferSize
    {
        return E_INVALIDARG;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*(*This).parent).lock));

    hr = decoder_copy_pixels(
        (*(*This).parent).decoder,
        (*This).frame as UINT,
        prc,
        cbStride,
        cbBufferSize,
        pbBuffer,
    );

    LeaveCriticalSection(core::ptr::addr_of_mut!((*(*This).parent).lock));

    return hr;
}
unsafe extern "system" fn CommonDecoderFrame_GetMetadataQueryReader(
    iface: *mut IWICBitmapFrameDecode,
    ppIMetadataQueryReader: *mut *mut IWICMetadataQueryReader,
) -> HRESULT {
    let This: *mut CommonDecoderFrame = impl_from_IWICBitmapFrameDecode(iface);
    let mut factory: *mut IWICComponentFactory = core::ptr::null_mut::<IWICComponentFactory>();
    let mut hr: HRESULT;

    WINE_TRACE!("(%p,%p)\n", iface, ppIMetadataQueryReader);

    if ppIMetadataQueryReader.is_null() {
        return E_INVALIDARG;
    }

    if ((*(*This).parent).file_info.flags
        & (WICBitmapDecoderCapabilityCanEnumerateMetadata as i32 as DWORD))
        == 0
    {
        return WINCODEC_ERR_UNSUPPORTEDOPERATION;
    }

    hr = create_instance(
        &raw const CLSID_WICImagingFactory,
        &raw const IID_IWICComponentFactory,
        &raw mut factory as *mut *mut core::ffi::c_void,
    );

    if hr >= 0 {
        hr = IWICComponentFactory_CreateQueryReaderFromBlockReader(
            factory,
            &raw mut (*This).IWICMetadataBlockReader_iface,
            ppIMetadataQueryReader,
        );
        IWICComponentFactory_Release(factory);
    }

    if hr < 0 {
        *ppIMetadataQueryReader = core::ptr::null_mut::<IWICMetadataQueryReader>();
    }

    return hr;
}

unsafe extern "system" fn CommonDecoderFrame_GetColorContexts(
    iface: *mut IWICBitmapFrameDecode,
    cCount: UINT,
    ppIColorContexts: *mut *mut IWICColorContext,
    pcActualCount: *mut UINT,
) -> HRESULT {
    let This: *mut CommonDecoderFrame = impl_from_IWICBitmapFrameDecode(iface);
    let mut hr: HRESULT = S_OK;
    let mut i: UINT;
    let mut profile: *mut BYTE = core::ptr::null_mut();
    let mut profile_len: DWORD = core::mem::zeroed();

    // TRACE("(%p,%u,%p,%p)\n", iface, cCount, ppIColorContexts, pcActualCount);

    if pcActualCount.is_null() {
        return E_INVALIDARG;
    }

    if ((*(*This).parent).file_info.flags & DECODER_FLAGS_UNSUPPORTED_COLOR_CONTEXT) != 0 {
        // FIXME("not supported for %s\n", debugstr_guid(&This->parent->decoder_info.clsid));
        *pcActualCount = 0;
        return WINCODEC_ERR_UNSUPPORTEDOPERATION;
    }

    *pcActualCount = (*This).decoder_frame.num_color_contexts as UINT;

    if (*This).decoder_frame.num_color_contexts != 0 && cCount != 0 && !ppIColorContexts.is_null() {
        if cCount as DWORD >= (*This).decoder_frame.num_color_contexts {
            EnterCriticalSection(core::ptr::addr_of_mut!((*(*This).parent).lock));

            i = 0;
            while (i as DWORD) < (*This).decoder_frame.num_color_contexts {
                hr = decoder_get_color_context(
                    (*(*This).parent).decoder,
                    (*This).frame as UINT,
                    i,
                    core::ptr::addr_of_mut!(profile),
                    core::ptr::addr_of_mut!(profile_len),
                );
                if hr >= 0 {
                    hr = IWICColorContext_InitializeFromMemory(
                        *ppIColorContexts.offset(i as isize),
                        profile,
                        profile_len as UINT,
                    );

                    free(profile as *mut core::ffi::c_void);
                }

                if hr < 0 {
                    break;
                }
                i = i.wrapping_add(1);
            }

            LeaveCriticalSection(core::ptr::addr_of_mut!((*(*This).parent).lock));
        } else {
            hr = E_INVALIDARG;
        }
    }

    return hr;
}

unsafe extern "system" fn CommonDecoderFrame_GetThumbnail(
    iface: *mut IWICBitmapFrameDecode,
    ppIThumbnail: *mut *mut IWICBitmapSource,
) -> HRESULT {
    if ppIThumbnail.is_null() {
        return E_INVALIDARG;
    }

    *ppIThumbnail = core::ptr::null_mut();
    return WINCODEC_ERR_CODECNOTHUMBNAIL;
}

unsafe extern "system" fn CommonDecoderFrame_Block_QueryInterface(iface: *mut IWICMetadataBlockReader, iid: *const GUID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut CommonDecoderFrame = impl_from_IWICMetadataBlockReader(iface);
    return IWICBitmapFrameDecode_QueryInterface(core::ptr::addr_of_mut!((*This).IWICBitmapFrameDecode_iface), iid, ppv);
}

unsafe extern "system" fn CommonDecoderFrame_Block_AddRef(iface: *mut IWICMetadataBlockReader) -> ULONG {
    let mut This: *mut CommonDecoderFrame = impl_from_IWICMetadataBlockReader(iface);
    return IWICBitmapFrameDecode_AddRef(core::ptr::addr_of_mut!((*This).IWICBitmapFrameDecode_iface));
}

unsafe extern "system" fn CommonDecoderFrame_Block_Release(iface: *mut IWICMetadataBlockReader) -> ULONG {
    let mut This: *mut CommonDecoderFrame = impl_from_IWICMetadataBlockReader(iface);
    return IWICBitmapFrameDecode_Release(core::ptr::addr_of_mut!((*This).IWICBitmapFrameDecode_iface));
}
unsafe extern "system" fn CommonDecoderFrame_Block_GetContainerFormat(
    iface: *mut IWICMetadataBlockReader,
    pguidContainerFormat: *mut GUID,
) -> HRESULT {
    let This: *mut CommonDecoderFrame = impl_from_IWICMetadataBlockReader(iface);
    if pguidContainerFormat.is_null() {
        return E_INVALIDARG;
    }
    *pguidContainerFormat = (*(*This).parent).decoder_info.block_format;
    return S_OK;
}

unsafe extern "C" fn CommonDecoderFrame_InitializeMetadata(This: *mut CommonDecoderFrame) -> HRESULT {
    let mut hr: HRESULT = S_OK;

    if (*This).metadata_initialized != 0 {
        return S_OK;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*(*This).parent).lock));

    if (*This).metadata_initialized == 0 {
        hr = decoder_get_metadata_blocks(
            (*(*This).parent).decoder,
            (*This).frame as UINT,
            core::ptr::addr_of_mut!((*This).metadata_count),
            core::ptr::addr_of_mut!((*This).metadata_blocks),
        );
        if hr >= 0 {
            (*This).metadata_initialized = (TRUE as i32);
        }
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*(*This).parent).lock));

    return hr;
}

unsafe extern "system" fn CommonDecoderFrame_Block_GetCount(iface: *mut IWICMetadataBlockReader, pcCount: *mut UINT) -> HRESULT {
    let This: *mut CommonDecoderFrame = impl_from_IWICMetadataBlockReader(iface);
    let mut hr: HRESULT;
    TRACE!("%p,%p\n", iface, pcCount);
    if pcCount.is_null() {
        return E_INVALIDARG;
    }
    hr = CommonDecoderFrame_InitializeMetadata(This);
    if hr >= 0 {
        *pcCount = (*This).metadata_count;
    }
    return hr;
}
unsafe extern "system" fn CommonDecoderFrame_Block_GetReaderByIndex(iface: *mut IWICMetadataBlockReader, nIndex: UINT, ppIMetadataReader: *mut *mut IWICMetadataReader) -> HRESULT {
    let mut This: *mut CommonDecoderFrame = impl_from_IWICMetadataBlockReader(iface);
    let mut hr: HRESULT;
    let mut factory: *mut IWICComponentFactory = core::ptr::null_mut::<IWICComponentFactory>();
    let mut stream: *mut IWICStream = core::mem::zeroed();
    WINE_TRACE!("%p,%d,%p\n", iface, nIndex, ppIMetadataReader);

    if ppIMetadataReader.is_null() {
        return E_INVALIDARG;
    }

    hr = CommonDecoderFrame_InitializeMetadata(This);

    if hr >= 0 && nIndex >= (*This).metadata_count {
        hr = E_INVALIDARG;
    }

    if hr >= 0 {
        hr = create_instance(
            core::ptr::addr_of!(CLSID_WICImagingFactory),
            core::ptr::addr_of!(IID_IWICComponentFactory),
            core::ptr::addr_of_mut!(factory) as *mut *mut core::ffi::c_void,
        );
    }

    if hr >= 0 {
        hr = IWICComponentFactory_CreateStream(factory, core::ptr::addr_of_mut!(stream));
    }

    if hr >= 0 {
        if (*(*This).metadata_blocks.add(nIndex as usize)).options & DECODER_BLOCK_FULL_STREAM as DWORD != 0 {
            let mut offset: LARGE_INTEGER = core::mem::zeroed();
            offset.QuadPart = (*(*This).metadata_blocks.add(nIndex as usize)).offset as LONGLONG;

            hr = IWICStream_InitializeFromIStream(stream, (*(*This).parent).stream);

            if hr >= 0 {
                hr = IWICStream_Seek(
                    stream,
                    offset,
                    STREAM_SEEK_SET as DWORD,
                    core::ptr::null_mut::<ULARGE_INTEGER>(),
                );
            }
        } else {
            let mut offset: ULARGE_INTEGER = core::mem::zeroed();
            let mut length: ULARGE_INTEGER = core::mem::zeroed();

            offset.QuadPart = (*(*This).metadata_blocks.add(nIndex as usize)).offset;
            length.QuadPart = (*(*This).metadata_blocks.add(nIndex as usize)).length;

            hr = IWICStream_InitializeFromIStreamRegion(
                stream,
                (*(*This).parent).stream,
                offset,
                length,
            );
        }

        if (*(*This).metadata_blocks.add(nIndex as usize)).options & DECODER_BLOCK_READER_CLSID as DWORD != 0 {
            let mut reader: *mut IWICMetadataReader = core::mem::zeroed();
            let mut persist: *mut IWICPersistStream = core::mem::zeroed();
            if hr >= 0 {
                hr = create_instance(
                    core::ptr::addr_of_mut!((*(*This).metadata_blocks.add(nIndex as usize)).reader_clsid),
                    core::ptr::addr_of!(IID_IWICMetadataReader),
                    core::ptr::addr_of_mut!(reader) as *mut *mut core::ffi::c_void,
                );
            }

            if hr >= 0 {
                hr = IWICMetadataReader_QueryInterface(
                    reader,
                    core::ptr::addr_of!(IID_IWICPersistStream),
                    core::ptr::addr_of_mut!(persist) as *mut *mut core::ffi::c_void,
                );

                if hr >= 0 {
                    hr = IWICPersistStream_LoadEx(
                        persist,
                        stream as *mut IStream,
                        core::ptr::null::<GUID>(),
                        (*(*This).metadata_blocks.add(nIndex as usize)).options & DECODER_BLOCK_OPTION_MASK as DWORD,
                    );

                    IWICPersistStream_Release(persist);
                }

                if hr >= 0 {
                    *ppIMetadataReader = reader;
                } else {
                    IWICMetadataReader_Release(reader);
                }
            }
        } else {
            hr = IWICComponentFactory_CreateMetadataReaderFromContainer(
                factory,
                core::ptr::addr_of_mut!((*(*This).parent).decoder_info.block_format),
                core::ptr::null::<GUID>(),
                (*(*This).metadata_blocks.add(nIndex as usize)).options & DECODER_BLOCK_OPTION_MASK as DWORD,
                stream as *mut IStream,
                ppIMetadataReader,
            );
        }

        IWICStream_Release(stream);
    }

    if !factory.is_null() {
        IWICComponentFactory_Release(factory);
    }

    if hr < 0 {
        *ppIMetadataReader = core::ptr::null_mut::<IWICMetadataReader>();
    }

    return S_OK;
}
unsafe extern "system" fn CommonDecoderFrame_Block_GetEnumerator(
    iface: *mut IWICMetadataBlockReader,
    ppIEnumMetadata: *mut *mut IEnumUnknown,
) -> HRESULT {
    // FIXME("%p,%p\n", iface, ppIEnumMetadata);
    E_NOTIMPL
}

unsafe extern "system" fn CommonDecoder_GetFrame(
    iface: *mut IWICBitmapDecoder,
    index: UINT,
    ppIBitmapFrame: *mut *mut IWICBitmapFrameDecode,
) -> HRESULT {
    let mut This: *mut CommonDecoder = impl_from_IWICBitmapDecoder(iface);
    let mut hr: HRESULT = S_OK;
    let mut result: *mut CommonDecoderFrame = core::ptr::null_mut::<CommonDecoderFrame>();
    WINE_TRACE!("(%p,%u,%p)\n", iface, index, ppIBitmapFrame);
    if ppIBitmapFrame.is_null() {
        return E_INVALIDARG;
    }
    EnterCriticalSection(core::ptr::addr_of_mut!((*This).lock));
    if (*This).stream.is_null() || index >= (*This).file_info.frame_count {
        hr = WINCODEC_ERR_FRAMEMISSING;
    }
    if hr >= 0 {
        result = malloc(core::mem::size_of::<CommonDecoderFrame>() as size_t)
            as *mut CommonDecoderFrame;
        if result.is_null() {
            hr = E_OUTOFMEMORY;
        }
    }
    if hr >= 0 {
        (*result).IWICBitmapFrameDecode_iface.lpVtbl = core::ptr::addr_of!(CommonDecoderFrameVtbl);
        (*result).IWICMetadataBlockReader_iface.lpVtbl =
            core::ptr::addr_of!(CommonDecoderFrame_BlockVtbl);
        (*result).ref_ = 1 as LONG;
        (*result).parent = This;
        (*result).frame = index as DWORD;
        (*result).metadata_initialized = FALSE as BOOL;
        (*result).metadata_count = 0 as UINT;
        (*result).metadata_blocks = core::ptr::null_mut::<decoder_block>();
        hr = decoder_get_frame_info(
            (*This).decoder,
            index,
            core::ptr::addr_of_mut!((*result).decoder_frame),
        );
        if hr >= 0
            && (*This).cache_options as ::core::ffi::c_uint
                == WICDecodeMetadataCacheOnLoad as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            hr = CommonDecoderFrame_InitializeMetadata(result);
        }
        if hr < 0 {
            free(result as *mut ::core::ffi::c_void);
        }
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));
    if hr >= 0 {
        WINE_TRACE!("-> %ux%u, %u-bit pixelformat=%s res=%f,%f colors=%lu contexts=%lu\n", (*result).decoder_frame.width, (*result).decoder_frame.height, (*result).decoder_frame.bpp, wine_dbgstr_guid(core::ptr::addr_of_mut!((*result).decoder_frame.pixel_format)), (*result).decoder_frame.dpix, (*result).decoder_frame.dpiy, (*result).decoder_frame.num_colors, (*result).decoder_frame.num_color_contexts);
        IWICBitmapDecoder_AddRef(core::ptr::addr_of_mut!((*This).IWICBitmapDecoder_iface));
        *ppIBitmapFrame = core::ptr::addr_of_mut!((*result).IWICBitmapFrameDecode_iface);
    } else {
        *ppIBitmapFrame = core::ptr::null_mut::<IWICBitmapFrameDecode>();
    }
    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn CommonDecoder_CreateInstance(decoder: *mut decoder, decoder_info: *const decoder_info, iid: *const IID, ppv: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut This: *mut CommonDecoder;
    let mut hr: HRESULT;

    This = malloc(core::mem::size_of::<CommonDecoder>()) as *mut CommonDecoder;
    if This.is_null() {
        decoder_destroy(decoder);
        return E_OUTOFMEMORY;
    }

    (*This).IWICBitmapDecoder_iface.lpVtbl = &raw const CommonDecoder_Vtbl;
    (*This).ref_ = 1;
    (*This).stream = core::ptr::null_mut();
    (*This).decoder = decoder;
    (*This).decoder_info = *decoder_info;
    InitializeCriticalSection(&raw mut (*This).lock);
    if false {
        InitializeCriticalSectionEx(
            &raw mut (*This).lock,
            0,
            RTL_CRITICAL_SECTION_FLAG_FORCE_DEBUG_INFO,
        );
    }
    (*(*This).lock.DebugInfo).__bindgen_anon_1.Spare[0] =
        concat!(file!(), ": CommonDecoder.lock\0").as_ptr() as DWORD_PTR;

    hr = IWICBitmapDecoder_QueryInterface(&raw mut (*This).IWICBitmapDecoder_iface, iid, ppv);
    IWICBitmapDecoder_Release(&raw mut (*This).IWICBitmapDecoder_iface);

    return hr;
}

// COM vtable tables — generated from decoder.c by vtbl_gen.py
/// decoder.c:227 `static const IWICBitmapDecoderVtbl CommonDecoder_Vtbl`  (slot order: rust:types_amd64.rs)
pub static CommonDecoder_Vtbl: IWICBitmapDecoderVtbl = IWICBitmapDecoderVtbl {
    QueryInterface: Some(CommonDecoder_QueryInterface),
    AddRef: Some(CommonDecoder_AddRef),
    Release: Some(CommonDecoder_Release),
    QueryCapability: Some(CommonDecoder_QueryCapability),
    Initialize: Some(CommonDecoder_Initialize),
    GetContainerFormat: Some(CommonDecoder_GetContainerFormat),
    GetDecoderInfo: Some(CommonDecoder_GetDecoderInfo),
    CopyPalette: Some(CommonDecoder_CopyPalette),
    GetMetadataQueryReader: Some(CommonDecoder_GetMetadataQueryReader),
    GetPreview: Some(CommonDecoder_GetPreview),
    GetColorContexts: Some(CommonDecoder_GetColorContexts),
    GetThumbnail: Some(CommonDecoder_GetThumbnail),
    GetFrameCount: Some(CommonDecoder_GetFrameCount),
    GetFrame: Some(CommonDecoder_GetFrame),
};

/// decoder.c:525 `static const IWICBitmapFrameDecodeVtbl CommonDecoderFrameVtbl`  (slot order: rust:types_amd64.rs)
pub static CommonDecoderFrameVtbl: IWICBitmapFrameDecodeVtbl = IWICBitmapFrameDecodeVtbl {
    QueryInterface: Some(CommonDecoderFrame_QueryInterface),
    AddRef: Some(CommonDecoderFrame_AddRef),
    Release: Some(CommonDecoderFrame_Release),
    GetSize: Some(CommonDecoderFrame_GetSize),
    GetPixelFormat: Some(CommonDecoderFrame_GetPixelFormat),
    GetResolution: Some(CommonDecoderFrame_GetResolution),
    CopyPalette: Some(CommonDecoderFrame_CopyPalette),
    CopyPixels: Some(CommonDecoderFrame_CopyPixels),
    GetMetadataQueryReader: Some(CommonDecoderFrame_GetMetadataQueryReader),
    GetColorContexts: Some(CommonDecoderFrame_GetColorContexts),
    GetThumbnail: Some(CommonDecoderFrame_GetThumbnail),
};

/// decoder.c:706 `static const IWICMetadataBlockReaderVtbl CommonDecoderFrame_BlockVtbl`  (slot order: rust:types_amd64.rs)
pub static CommonDecoderFrame_BlockVtbl: IWICMetadataBlockReaderVtbl = IWICMetadataBlockReaderVtbl {
    QueryInterface: Some(CommonDecoderFrame_Block_QueryInterface),
    AddRef: Some(CommonDecoderFrame_Block_AddRef),
    Release: Some(CommonDecoderFrame_Block_Release),
    GetContainerFormat: Some(CommonDecoderFrame_Block_GetContainerFormat),
    GetCount: Some(CommonDecoderFrame_Block_GetCount),
    GetReaderByIndex: Some(CommonDecoderFrame_Block_GetReaderByIndex),
    GetEnumerator: Some(CommonDecoderFrame_Block_GetEnumerator),
};
