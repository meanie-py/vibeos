use crate::windowscodecs::clipper::BitmapClipper_Create;
use crate::windowscodecs::colorcontext::ColorContext_Create;
use crate::windowscodecs::colortransform::ColorTransform_Create;
use crate::windowscodecs::fliprotate::FlipRotator_Create;
use crate::windowscodecs::converter::FormatConverter_CreateInstance;
use crate::windowscodecs::converter::pixelformat;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(wincodecs): debug channel declaration.
// Not emitted as a static; trace output is produced by the DPRINT1!/WARN!/ERR! macros.

#[repr(C)]
pub struct ImagingFactory {
    pub IWICImagingFactory2_iface: IWICImagingFactory2,
    pub IWICComponentFactory_iface: IWICComponentFactory,
    pub ref_: i32,
}
pub type PImagingFactory = *mut ImagingFactory;

pub const ITER_SKIP: i32 = 0;
pub const ITER_DONE: i32 = 1;
pub type iterator_result = i32;

#[repr(C)]
pub struct iterator_context {
    pub format: *const GUID,
    pub vendor: *const GUID,
    pub options: u32,
    pub stream: *mut IStream,
    pub result: *mut *mut core::ffi::c_void,
}

pub type iterator_func =
    Option<unsafe extern "C" fn(item: *mut IUnknown, context: *mut iterator_context) -> iterator_result>;


#[allow(unused_variables)]

pub const __WINE_DBCL_TRACE: u32 = 3; // enum __wine_debug_class value for TRACE

unsafe extern "C" fn impl_from_IWICComponentFactory(iface: *mut IWICComponentFactory) -> *mut ImagingFactory {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(ImagingFactory, IWICComponentFactory_iface)) as *mut ImagingFactory;
}

unsafe extern "C" fn impl_from_IWICImagingFactory2(iface: *mut IWICImagingFactory2) -> *mut ImagingFactory {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(ImagingFactory, IWICImagingFactory2_iface)) as *mut ImagingFactory;
}

unsafe extern "system" fn ImagingFactory_QueryInterface(iface: *mut IWICImagingFactory2, iid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut ImagingFactory = impl_from_IWICImagingFactory2(iface);

    if ppv.is_null() {
        return E_INVALIDARG;
    }

    if IsEqualIID!(&raw const IID_IUnknown, iid) != 0
        || IsEqualIID!(&raw const IID_IWICImagingFactory, iid) != 0
        || IsEqualIID!(&raw const IID_IWICComponentFactory, iid) != 0
    {
        *ppv = &raw mut (*This).IWICComponentFactory_iface as *mut core::ffi::c_void;
    } else if IsEqualIID!(&raw const IID_IWICImagingFactory2, iid) != 0 {
        *ppv = &raw mut (*This).IWICImagingFactory2_iface as *mut core::ffi::c_void;
    } else {
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn ImagingFactory_AddRef(iface: *mut IWICImagingFactory2) -> ULONG {
    let This: *mut ImagingFactory = impl_from_IWICImagingFactory2(iface);
    let mut ref_: ULONG =
        InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as ULONG;
    WINE_TRACE!("(%p) refcount=%lu\n", iface, ref_);
    return ref_;
}

unsafe extern "system" fn ImagingFactory_Release(iface: *mut IWICImagingFactory2) -> ULONG {
    let This: *mut ImagingFactory = impl_from_IWICImagingFactory2(iface);
    let mut ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut core::ffi::c_long) as ULONG;

    if ref_0 == 0 {
        free(This as *mut core::ffi::c_void);
    }

    return ref_0;
}

unsafe extern "system" fn ImagingFactory_CreateDecoderFromFilename(
    mut iface: *mut IWICImagingFactory2,
    mut wzFilename: LPCWSTR,
    mut pguidVendor: *const GUID,
    mut dwDesiredAccess: DWORD,
    mut metadataOptions: WICDecodeOptions,
    mut ppIDecoder: *mut *mut IWICBitmapDecoder,
) -> HRESULT {
    let mut stream: *mut IWICStream = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("(%p,%s,%s,%lu,%u,%p)\n", iface, debugstr_w(wzFilename as *const WCHAR), debugstr_guid(pguidVendor as *const _GUID), dwDesiredAccess, metadataOptions as ::core::ffi::c_uint, ppIDecoder);
    hr = StreamImpl_Create(core::ptr::addr_of_mut!(stream));
    if hr >= 0 {
        hr = IWICStream_InitializeFromFilename(stream, wzFilename, dwDesiredAccess);
        if hr >= 0 {
            hr = IWICImagingFactory2_CreateDecoderFromStream(
                iface,
                stream as *mut IStream,
                pguidVendor,
                metadataOptions,
                ppIDecoder,
            );
        }
        IWICStream_Release(stream);
    }
    return hr;
}

unsafe extern "C" fn find_decoder(
    mut pIStream: *mut IStream,
    mut pguidVendor: *const GUID,
    mut metadataOptions: WICDecodeOptions,
    mut decoder: *mut *mut IWICBitmapDecoder,
) -> HRESULT {
    let mut enumdecoders: *mut IEnumUnknown = core::ptr::null_mut();
    let mut unkdecoderinfo: *mut IUnknown = core::ptr::null_mut();
    let mut vendor: GUID = core::mem::zeroed::<GUID>();
    let mut res: HRESULT = 0;
    let mut res_wine: HRESULT = 0;
    let mut num_fetched: ULONG = 0;
    let mut matches: BOOL = 0;
    let mut found: BOOL = 0;

    *decoder = core::ptr::null_mut();

    res = CreateComponentEnumerator(
        WICDecoder as DWORD,
        WICComponentEnumerateDefault as DWORD,
        core::ptr::addr_of_mut!(enumdecoders),
    );
    if res < 0 {
        return res;
    }

    found = (FALSE as i32);
    while IEnumUnknown_Next(
        enumdecoders,
        1,
        core::ptr::addr_of_mut!(unkdecoderinfo),
        core::ptr::addr_of_mut!(num_fetched),
    ) == S_OK
    {
        let mut decoderinfo: *mut IWICBitmapDecoderInfo = core::ptr::null_mut();
        let mut wine_decoder: *mut IWICWineDecoder = core::ptr::null_mut();

        'next: {
            res = IUnknown_QueryInterface(
                unkdecoderinfo,
                core::ptr::addr_of!(IID_IWICBitmapDecoderInfo),
                core::ptr::addr_of_mut!(decoderinfo) as *mut *mut ::core::ffi::c_void,
            );
            if res < 0 {
                break 'next;
            }

            if !pguidVendor.is_null() {
                res = IWICBitmapDecoderInfo_GetVendorGUID(decoderinfo, core::ptr::addr_of_mut!(vendor));
                if res < 0
                    || IsEqualIID!(core::ptr::addr_of_mut!(vendor), pguidVendor) == 0
                {
                    break 'next;
                }
            }

            res = IWICBitmapDecoderInfo_MatchesPattern(
                decoderinfo,
                pIStream,
                core::ptr::addr_of_mut!(matches),
            );
            if res < 0 || matches == 0 {
                break 'next;
            }

            res = IWICBitmapDecoderInfo_CreateInstance(decoderinfo, decoder);
            if res < 0 {
                break 'next;
            }

            /* FIXME: should use QueryCapability to choose a decoder */

            found = (TRUE as i32);
            res = IWICBitmapDecoder_Initialize(*decoder, pIStream, metadataOptions);
            if res < 0 {
                res_wine = IWICBitmapDecoder_QueryInterface(
                    *decoder,
                    core::ptr::addr_of!(IID_IWICWineDecoder),
                    core::ptr::addr_of_mut!(wine_decoder) as *mut *mut ::core::ffi::c_void,
                );
                if res_wine < 0 {
                    IWICBitmapDecoder_Release(*decoder);
                    *decoder = core::ptr::null_mut();
                    break 'next;
                }

                res_wine = IWICWineDecoder_Initialize(wine_decoder, pIStream, metadataOptions);
                if res_wine < 0 {
                    IWICBitmapDecoder_Release(*decoder);
                    *decoder = core::ptr::null_mut();
                    break 'next;
                }

                res = res_wine;
            }
        }

        if !wine_decoder.is_null() {
            IWICWineDecoder_Release(wine_decoder);
        }
        if !decoderinfo.is_null() {
            IWICBitmapDecoderInfo_Release(decoderinfo);
        }
        IUnknown_Release(unkdecoderinfo);
        if found != 0 {
            break;
        }
    }

    IEnumUnknown_Release(enumdecoders);
    if found == 0 {
        res = WINCODEC_ERR_COMPONENTNOTFOUND;
    }
    return res;
}

unsafe extern "system" fn ImagingFactory_CreateDecoderFromStream(
    iface: *mut IWICImagingFactory2,
    pIStream: *mut IStream,
    pguidVendor: *const GUID,
    metadataOptions: WICDecodeOptions,
    ppIDecoder: *mut *mut IWICBitmapDecoder,
) -> HRESULT {
    let mut res: HRESULT = 0;
    let mut decoder: *mut IWICBitmapDecoder = core::ptr::null_mut();

    if !pguidVendor.is_null() {
        res = find_decoder(pIStream, pguidVendor, metadataOptions, core::ptr::addr_of_mut!(decoder));
    }
    if decoder.is_null() {
        res = find_decoder(pIStream, core::ptr::null(), metadataOptions, core::ptr::addr_of_mut!(decoder));
    }

    if !decoder.is_null() {
        *ppIDecoder = decoder;
        return S_OK as HRESULT;
    } else {
        if ((WARN_ON!(__wine_dbch_wincodecs)) != 0) {
            let mut seek: LARGE_INTEGER = core::mem::zeroed();
            let mut data: [BYTE; 4 as usize] = [0; 4 as usize];
            let mut bytesread: ULONG = 0;

            WARN!("failed to load from a stream %#lx\n", res);

            seek.QuadPart = 0 as LONGLONG;
            if IStream_Seek(pIStream, seek, STREAM_SEEK_SET as DWORD, core::ptr::null_mut()) == S_OK as HRESULT {
                if IStream_Read(
                    pIStream,
                    data.as_mut_ptr() as *mut core::ffi::c_void,
                    4 as ULONG,
                    core::ptr::addr_of_mut!(bytesread),
                ) == S_OK as HRESULT {
                    WARN!(
                        "first %li bytes of stream=%x %x %x %x\n",
                        bytesread,
                        data[0 as usize] as core::ffi::c_uint,
                        data[1 as usize] as core::ffi::c_uint,
                        data[2 as usize] as core::ffi::c_uint,
                        data[3 as usize] as core::ffi::c_uint
                    );
                }
            }
        }
        *ppIDecoder = core::ptr::null_mut();
        return res;
    }
}
unsafe extern "system" fn ImagingFactory_CreateDecoderFromFileHandle(
    mut iface: *mut IWICImagingFactory2,
    mut hFile: ULONG_PTR,
    mut pguidVendor: *const GUID,
    mut metadataOptions: WICDecodeOptions,
    mut ppIDecoder: *mut *mut IWICBitmapDecoder,
) -> HRESULT {
    let mut stream: *mut IWICStream = core::ptr::null_mut::<IWICStream>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("(%p,%Ix,%s,%u,%p)\n", iface, hFile, debugstr_guid(pguidVendor as *const _GUID), metadataOptions as u32, ppIDecoder);
    hr = StreamImpl_Create(core::ptr::addr_of_mut!(stream));
    if hr >= 0 {
        hr = stream_initialize_from_filehandle(stream, hFile as HANDLE);
        if hr >= 0 {
            hr = IWICImagingFactory2_CreateDecoderFromStream(
                iface,
                stream as *mut IStream,
                pguidVendor,
                metadataOptions,
                ppIDecoder,
            );
        }
        IWICStream_Release(stream);
    }
    return hr;
}
unsafe extern "system" fn ImagingFactory_CreateComponentInfo(
    mut iface: *mut IWICImagingFactory2,
    clsidComponent: *const CLSID,
    mut ppIInfo: *mut *mut IWICComponentInfo,
) -> HRESULT {
    WINE_TRACE!("(%p,%s,%p)\n", iface, debugstr_guid(clsidComponent as *const _GUID), ppIInfo);
    return CreateComponentInfo(clsidComponent, ppIInfo);
}

unsafe extern "system" fn ImagingFactory_CreateDecoder(
    iface: *mut IWICImagingFactory2,
    guidContainerFormat: *const GUID,
    pguidVendor: *const GUID,
    ppIDecoder: *mut *mut IWICBitmapDecoder,
) -> HRESULT {
    let mut enumdecoders: *mut IEnumUnknown = core::ptr::null_mut();
    let mut unkdecoderinfo: *mut IUnknown = core::ptr::null_mut();
    let mut decoderinfo: *mut IWICBitmapDecoderInfo = core::ptr::null_mut();
    let mut decoder: *mut IWICBitmapDecoder = core::ptr::null_mut();
    let mut preferred_decoder: *mut IWICBitmapDecoder = core::ptr::null_mut();
    let mut vendor: GUID = core::mem::zeroed();
    let mut res: HRESULT = 0;
    let mut num_fetched: u32 = 0;

    WINE_TRACE!("(%p,%s,%s,%p)\n", iface, debugstr_guid(guidContainerFormat as *const _GUID), debugstr_guid(pguidVendor as *const _GUID), ppIDecoder);

    if guidContainerFormat.is_null() || ppIDecoder.is_null() {
        return E_INVALIDARG;
    }

    res = CreateComponentEnumerator(
        WICDecoder as DWORD,
        WICComponentEnumerateDefault as DWORD,
        core::ptr::addr_of_mut!(enumdecoders),
    );
    if res < 0 {
        return res;
    }

    while preferred_decoder.is_null() {
        res = IEnumUnknown_Next(
            enumdecoders,
            1 as u32,
            core::ptr::addr_of_mut!(unkdecoderinfo),
            core::ptr::addr_of_mut!(num_fetched),
        );
        if res != S_OK {
            break;
        }

        res = IUnknown_QueryInterface(
            unkdecoderinfo,
            core::ptr::addr_of!(IID_IWICBitmapDecoderInfo),
            core::ptr::addr_of_mut!(decoderinfo) as *mut *mut core::ffi::c_void,
        );
        if res >= 0 {
            let mut container_guid: GUID = core::mem::zeroed();

            res = IWICBitmapDecoderInfo_GetContainerFormat(decoderinfo, core::ptr::addr_of_mut!(container_guid));
            if res >= 0
                && IsEqualIID!(core::ptr::addr_of_mut!(container_guid), guidContainerFormat) != 0
            {
                let mut new_decoder: *mut IWICBitmapDecoder = core::ptr::null_mut();

                res = IWICBitmapDecoderInfo_CreateInstance(decoderinfo, core::ptr::addr_of_mut!(new_decoder));
                if res >= 0 {
                    if !pguidVendor.is_null() {
                        res = IWICBitmapDecoderInfo_GetVendorGUID(decoderinfo, core::ptr::addr_of_mut!(vendor));
                        if res >= 0
                            && IsEqualIID!(core::ptr::addr_of_mut!(vendor), pguidVendor) != 0
                        {
                            preferred_decoder = new_decoder;
                            new_decoder = core::ptr::null_mut();
                        }
                    }

                    if !new_decoder.is_null() && decoder.is_null() {
                        decoder = new_decoder;
                        new_decoder = core::ptr::null_mut();
                    }

                    if !new_decoder.is_null() {
                        IWICBitmapDecoder_Release(new_decoder);
                    }
                }
            }

            IWICBitmapDecoderInfo_Release(decoderinfo);
        }

        IUnknown_Release(unkdecoderinfo);
    }

    IEnumUnknown_Release(enumdecoders);

    if !preferred_decoder.is_null() {
        *ppIDecoder = preferred_decoder;
        if !decoder.is_null() {
            IWICBitmapDecoder_Release(decoder);
        }
        return S_OK;
    }

    if !decoder.is_null() {
        *ppIDecoder = decoder;
        return S_OK;
    }

    *ppIDecoder = core::ptr::null_mut();
    return WINCODEC_ERR_COMPONENTNOTFOUND;
}

unsafe extern "system" fn ImagingFactory_CreateEncoder(
    iface: *mut IWICImagingFactory2,
    guidContainerFormat: *const GUID,
    pguidVendor: *const GUID,
    ppIEncoder: *mut *mut IWICBitmapEncoder,
) -> HRESULT {
    static mut fixme: ::core::ffi::c_int = 0;
    let mut enumencoders: *mut IEnumUnknown = core::ptr::null_mut();
    let mut unkencoderinfo: *mut IUnknown = core::ptr::null_mut();
    let mut encoderinfo: *mut IWICBitmapEncoderInfo = core::ptr::null_mut();
    let mut encoder: *mut IWICBitmapEncoder = core::ptr::null_mut();
    let mut res: HRESULT = S_OK;
    let mut num_fetched: ULONG = 0;
    let mut actual_containerformat: GUID = GUID {
        Data1: 0,
        Data2: 0,
        Data3: 0,
        Data4: [0; 8],
    };

    if !pguidVendor.is_null() && {
        let fresh16 = fixme;
        fixme = fixme + 1;
        fresh16 == 0
    } {
        FIXME!("ignoring vendor GUID\n");
    }

    res = CreateComponentEnumerator(
        WICEncoder as DWORD,
        WICComponentEnumerateDefault as DWORD,
        core::ptr::addr_of_mut!(enumencoders),
    );
    if res < 0 {
        return res;
    }

    while encoder.is_null() {
        res = IEnumUnknown_Next(
            enumencoders,
            1,
            core::ptr::addr_of_mut!(unkencoderinfo),
            core::ptr::addr_of_mut!(num_fetched),
        );

        if res == S_OK {
            res = IUnknown_QueryInterface(
                unkencoderinfo,
                core::ptr::addr_of!(IID_IWICBitmapEncoderInfo),
                core::ptr::addr_of_mut!(encoderinfo) as *mut *mut ::core::ffi::c_void,
            );

            if res >= 0 {
                res = IWICBitmapEncoderInfo_GetContainerFormat(
                    encoderinfo,
                    core::ptr::addr_of_mut!(actual_containerformat),
                );

                if res >= 0
                    && IsEqualGUID!(
                        guidContainerFormat,
                        core::ptr::addr_of!(actual_containerformat),
                    ) != false
                {
                    res = IWICBitmapEncoderInfo_CreateInstance(
                        encoderinfo,
                        core::ptr::addr_of_mut!(encoder),
                    );
                    if res < 0 {
                        encoder = core::ptr::null_mut();
                    }
                }

                IWICBitmapEncoderInfo_Release(encoderinfo);
            }

            IUnknown_Release(unkencoderinfo);
        } else {
            break;
        }
    }

    IEnumUnknown_Release(enumencoders);

    if !encoder.is_null() {
        *ppIEncoder = encoder;
        return S_OK;
    } else {
        WARN!("failed to create encoder\n");
        *ppIEncoder = core::ptr::null_mut();
        return WINCODEC_ERR_COMPONENTNOTFOUND;
    }
}
unsafe extern "system" fn ImagingFactory_CreatePalette(
    iface: *mut IWICImagingFactory2,
    ppIPalette: *mut *mut IWICPalette,
) -> HRESULT {
    return PaletteImpl_Create(ppIPalette);
}

unsafe extern "system" fn ImagingFactory_CreateFormatConverter(
    iface: *mut IWICImagingFactory2,
    ppIFormatConverter: *mut *mut IWICFormatConverter,
) -> HRESULT {
    return FormatConverter_CreateInstance(
        core::ptr::addr_of!(IID_IWICFormatConverter),
        ppIFormatConverter as *mut *mut core::ffi::c_void,
    );
}
unsafe extern "system" fn ImagingFactory_CreateBitmapScaler(
    mut iface: *mut IWICImagingFactory2,
    mut ppIBitmapScaler: *mut *mut IWICBitmapScaler,
) -> HRESULT {
    WINE_TRACE!("(%p,%p)\n", iface, ppIBitmapScaler);
    return BitmapScaler_Create(ppIBitmapScaler);
}
unsafe extern "system" fn ImagingFactory_CreateBitmapClipper(
    iface: *mut IWICImagingFactory2,
    ppIBitmapClipper: *mut *mut IWICBitmapClipper,
) -> HRESULT {
    return BitmapClipper_Create(ppIBitmapClipper);
}

unsafe extern "system" fn ImagingFactory_CreateBitmapFlipRotator(
    mut iface: *mut IWICImagingFactory2,
    mut ppIBitmapFlipRotator: *mut *mut IWICBitmapFlipRotator,
) -> HRESULT {
    WINE_TRACE!("(%p,%p)\n", iface, ppIBitmapFlipRotator);
    return FlipRotator_Create(ppIBitmapFlipRotator);
}
unsafe extern "system" fn ImagingFactory_CreateStream(iface: *mut IWICImagingFactory2, ppIWICStream: *mut *mut IWICStream) -> HRESULT {
    return StreamImpl_Create(ppIWICStream);
}

unsafe extern "system" fn ImagingFactory_CreateColorContext(
    iface: *mut IWICImagingFactory2,
    ppIColorContext: *mut *mut IWICColorContext,
) -> HRESULT {
    return ColorContext_Create(ppIColorContext);
}
unsafe extern "system" fn ImagingFactory_CreateColorTransformer(
    mut iface: *mut IWICImagingFactory2,
    mut ppIColorTransform: *mut *mut IWICColorTransform,
) -> HRESULT {
    WINE_TRACE!("(%p,%p)\n", iface, ppIColorTransform);
    return ColorTransform_Create(ppIColorTransform);
}
unsafe extern "system" fn ImagingFactory_CreateBitmap(
    mut iface: *mut IWICImagingFactory2,
    mut uiWidth: UINT,
    mut uiHeight: UINT,
    pixelFormat: REFWICPixelFormatGUID,
    mut option: WICBitmapCreateCacheOption,
    mut ppIBitmap: *mut *mut IWICBitmap,
) -> HRESULT {
    WINE_TRACE!("(%p,%u,%u,%s,%u,%p)\n", iface, uiWidth, uiHeight, debugstr_guid(pixelFormat as *const _GUID), option as ::core::ffi::c_uint, ppIBitmap);
    return BitmapImpl_Create(
        uiWidth,
        uiHeight,
        0 as UINT,
        0 as UINT,
        NULL,
        0 as UINT,
        pixelFormat,
        option,
        ppIBitmap,
    );
}

unsafe extern "C" fn create_bitmap_from_source_rect(mut piBitmapSource: *mut IWICBitmapSource, mut rect: *const WICRect, mut option: WICBitmapCreateCacheOption, mut ppIBitmap: *mut *mut IWICBitmap) -> HRESULT {
    let mut result: *mut IWICBitmap = core::ptr::null_mut();
    let mut lock: *mut IWICBitmapLock = core::ptr::null_mut();
    let mut palette: *mut IWICPalette = core::ptr::null_mut();
    let mut width: UINT = 0;
    let mut height: UINT = 0;
    let mut pixelformat: WICPixelFormatGUID = GUID { Data1: 0, Data2: 0, Data3: 0, Data4: [0; 8] };
    let mut hr: HRESULT = 0;
    let mut rc: WICRect = WICRect { X: 0, Y: 0, Width: 0, Height: 0 };
    let mut dpix: f64 = 0.0;
    let mut dpiy: f64 = 0.0;
    let mut info: *mut IWICComponentInfo = core::ptr::null_mut();
    let mut formatinfo: *mut IWICPixelFormatInfo2 = core::ptr::null_mut();
    let mut format_type: WICPixelFormatNumericRepresentation = WICPixelFormatNumericRepresentationUnspecified;

    assert!(rect.is_null() || option == WICBitmapCacheOnLoad);

    if piBitmapSource.is_null() || ppIBitmap.is_null() {
        return E_INVALIDARG;
    }

    if option == WICBitmapNoCache && (IWICBitmapSource_QueryInterface(piBitmapSource, core::ptr::addr_of!(IID_IWICBitmap), core::ptr::addr_of_mut!(result) as *mut *mut core::ffi::c_void) >= 0) {
        *ppIBitmap = result;
        return S_OK;
    }

    hr = IWICBitmapSource_GetSize(piBitmapSource, core::ptr::addr_of_mut!(width), core::ptr::addr_of_mut!(height));

    if (hr >= 0) && !rect.is_null() {
        if (*rect).X as UINT >= width || (*rect).Y as UINT >= height || (*rect).Width == 0 || (*rect).Height == 0 {
            return E_INVALIDARG;
        }

        width = min!(width.wrapping_sub((*rect).X as UINT), (*rect).Width as UINT);
        height = min!(height.wrapping_sub((*rect).Y as UINT), (*rect).Height as UINT);
    }

    if hr >= 0 {
        hr = IWICBitmapSource_GetPixelFormat(piBitmapSource, core::ptr::addr_of_mut!(pixelformat));
    }

    if hr >= 0 {
        hr = CreateComponentInfo(core::ptr::addr_of_mut!(pixelformat), core::ptr::addr_of_mut!(info));
    }

    if hr >= 0 {
        hr = IWICComponentInfo_QueryInterface(info, core::ptr::addr_of!(IID_IWICPixelFormatInfo2), core::ptr::addr_of_mut!(formatinfo) as *mut *mut core::ffi::c_void);

        if hr >= 0 {
            hr = IWICPixelFormatInfo2_GetNumericRepresentation(formatinfo, core::ptr::addr_of_mut!(format_type));

            IWICPixelFormatInfo2_Release(formatinfo);
        }

        IWICComponentInfo_Release(info);
    }

    if hr >= 0 {
        hr = BitmapImpl_Create(width, height, 0, 0, core::ptr::null_mut(), 0, core::ptr::addr_of_mut!(pixelformat), option, core::ptr::addr_of_mut!(result));
    }

    if hr >= 0 {
        hr = IWICBitmap_Lock(result, core::ptr::null(), WICBitmapLockWrite as DWORD, core::ptr::addr_of_mut!(lock));
        if hr >= 0 {
            let mut stride: UINT = 0;
            let mut buffersize: UINT = 0;
            let mut buffer: *mut BYTE = core::ptr::null_mut();

            if !rect.is_null() {
                rc.X = (*rect).X;
                rc.Y = (*rect).Y;
            } else {
                rc.Y = 0;
                rc.X = rc.Y;
            }
            rc.Width = width as INT;
            rc.Height = height as INT;

            hr = IWICBitmapLock_GetStride(lock, core::ptr::addr_of_mut!(stride));

            if hr >= 0 {
                hr = IWICBitmapLock_GetDataPointer(lock, core::ptr::addr_of_mut!(buffersize), core::ptr::addr_of_mut!(buffer));
            }

            if hr >= 0 {
                hr = IWICBitmapSource_CopyPixels(piBitmapSource, core::ptr::addr_of_mut!(rc), stride, buffersize, buffer);
            }

            IWICBitmapLock_Release(lock);
        }

        if hr >= 0 && (format_type == WICPixelFormatNumericRepresentationUnspecified || format_type == WICPixelFormatNumericRepresentationIndexed) {
            hr = PaletteImpl_Create(core::ptr::addr_of_mut!(palette));

            if hr >= 0 {
                hr = IWICBitmapSource_CopyPalette(piBitmapSource, palette);

                if hr >= 0 {
                    hr = IWICBitmap_SetPalette(result, palette);
                } else {
                    hr = S_OK;
                }

                IWICPalette_Release(palette);
            }
        }

        if hr >= 0 {
            hr = IWICBitmapSource_GetResolution(piBitmapSource, core::ptr::addr_of_mut!(dpix), core::ptr::addr_of_mut!(dpiy));

            if hr >= 0 {
                hr = IWICBitmap_SetResolution(result, dpix, dpiy);
            } else {
                hr = S_OK;
            }
        }

        if hr >= 0 {
            *ppIBitmap = result;
        } else {
            IWICBitmap_Release(result);
        }
    }

    return hr;
}
unsafe extern "system" fn ImagingFactory_CreateBitmapFromSource(
    iface: *mut IWICImagingFactory2,
    piBitmapSource: *mut IWICBitmapSource,
    option: WICBitmapCreateCacheOption,
    ppIBitmap: *mut *mut IWICBitmap,
) -> HRESULT {
    WINE_TRACE!("(%p,%p,%u,%p)\n", iface, piBitmapSource, option as u32, ppIBitmap);
    return create_bitmap_from_source_rect(
        piBitmapSource,
        core::ptr::null::<WICRect>(),
        option,
        ppIBitmap,
    );
}

unsafe extern "system" fn ImagingFactory_CreateBitmapFromSourceRect(iface: *mut IWICImagingFactory2, piBitmapSource: *mut IWICBitmapSource, x: UINT, y: UINT, width: UINT, height: UINT, ppIBitmap: *mut *mut IWICBitmap) -> HRESULT {
    let mut rect: WICRect = core::mem::zeroed();

    rect.X = x as INT;
    rect.Y = y as INT;
    rect.Width = width as INT;
    rect.Height = height as INT;

    return create_bitmap_from_source_rect(piBitmapSource, core::ptr::addr_of_mut!(rect), WICBitmapCacheOnLoad, ppIBitmap);
}
unsafe extern "system" fn ImagingFactory_CreateBitmapFromMemory(
    mut iface: *mut IWICImagingFactory2,
    mut width: UINT,
    mut height: UINT,
    format: REFWICPixelFormatGUID,
    mut stride: UINT,
    mut size: UINT,
    mut buffer: *mut BYTE,
    mut bitmap: *mut *mut IWICBitmap,
) -> HRESULT {
    let mut hr: HRESULT = 0;
    WINE_TRACE!("(%p,%u,%u,%s,%u,%u,%p,%p\n", iface, width, height, debugstr_guid(format as *const _GUID), stride, size, buffer, bitmap);
    if stride == 0 || size == 0 || buffer.is_null() || bitmap.is_null() {
        return E_INVALIDARG;
    }
    hr = BitmapImpl_Create(
        width,
        height,
        stride,
        size,
        core::ptr::null_mut(),
        0 as UINT,
        format,
        WICBitmapCacheOnLoad,
        bitmap,
    );
    if hr >= 0 {
        let mut lock: *mut IWICBitmapLock = ::core::ptr::null_mut::<IWICBitmapLock>();
        hr = IWICBitmap_Lock(
            *bitmap,
            core::ptr::null::<WICRect>(),
            WICBitmapLockWrite as ::core::ffi::c_int as DWORD,
            &raw mut lock,
        );
        if hr >= 0 {
            let mut buffersize: UINT = 0;
            let mut data: *mut BYTE = ::core::ptr::null_mut::<BYTE>();
            IWICBitmapLock_GetDataPointer(lock, &raw mut buffersize, &raw mut data);
            memcpy(
                data as *mut ::core::ffi::c_void,
                buffer as *const ::core::ffi::c_void,
                buffersize as usize,
            );
            IWICBitmapLock_Release(lock);
        } else {
            IWICBitmap_Release(*bitmap);
            *bitmap = ::core::ptr::null_mut::<IWICBitmap>();
        }
    }
    return hr;
}

unsafe extern "C" fn get_16bpp_format(
    mut hbm: HBITMAP,
    mut format: *mut WICPixelFormatGUID,
) -> BOOL {
    let mut ret: BOOL = (TRUE as i32);
    let mut bmh: BITMAPV4HEADER = core::mem::zeroed();
    let mut hdc: HDC = core::ptr::null_mut();

    hdc = CreateCompatibleDC(core::ptr::null_mut());

    memset(
        core::ptr::addr_of_mut!(bmh) as *mut ::core::ffi::c_void,
        0,
        core::mem::size_of::<BITMAPV4HEADER>() as size_t,
    );
    bmh.bV4Size = core::mem::size_of::<BITMAPV4HEADER>() as DWORD;
    bmh.bV4Width = 1;
    bmh.bV4Height = 1;
    bmh.bV4V4Compression = BI_BITFIELDS;
    bmh.bV4BitCount = 16;

    GetDIBits(
        hdc,
        hbm,
        0,
        0,
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(bmh) as LPBITMAPINFO,
        DIB_RGB_COLORS,
    );

    if bmh.bV4RedMask == 0x7c00
        && bmh.bV4GreenMask == 0x3e0
        && bmh.bV4BlueMask == 0x1f
    {
        *format = GUID_WICPixelFormat16bppBGR555 as WICPixelFormatGUID;
    } else if bmh.bV4RedMask == 0xf800
        && bmh.bV4GreenMask == 0x7e0
        && bmh.bV4BlueMask == 0x1f
    {
        *format = GUID_WICPixelFormat16bppBGR565 as WICPixelFormatGUID;
    } else {
        WINE_FIXME!("unrecognized bitfields %lx,%lx,%lx\n", bmh.bV4RedMask, bmh.bV4GreenMask, bmh.bV4BlueMask);
        ret = (FALSE as i32);
    }

    DeleteDC(hdc);
    return ret;
}

unsafe extern "system" fn ImagingFactory_CreateBitmapFromHBITMAP(
    iface: *mut IWICImagingFactory2,
    hbm: HBITMAP,
    hpal: HPALETTE,
    option: WICBitmapAlphaChannelOption,
    bitmap: *mut *mut IWICBitmap,
) -> HRESULT {
    let mut bm: BITMAP = core::mem::zeroed();
    let mut hr: HRESULT;
    let mut format: WICPixelFormatGUID = core::mem::zeroed();
    let mut lock: *mut IWICBitmapLock = core::mem::zeroed();
    let mut size: UINT = 0;
    let mut num_palette_entries: UINT = 0;
    let mut entry: [PALETTEENTRY; 256] = core::mem::zeroed();

    TRACE!(
        "(%p,%p,%p,%u,%p)\n",
        iface,
        hbm,
        hpal,
        option,
        bitmap
    );

    if bitmap.is_null() {
        return E_INVALIDARG;
    }

    if GetObjectW(
        hbm as HANDLE,
        core::mem::size_of::<BITMAP>() as ::core::ffi::c_int,
        core::ptr::addr_of_mut!(bm) as LPVOID,
    ) as usize
        != core::mem::size_of::<BITMAP>() as usize
    {
        return WINCODEC_ERR_WIN32ERROR;
    }

    if !hpal.is_null() {
        num_palette_entries = GetPaletteEntries(
            hpal,
            0,
            256,
            core::ptr::addr_of_mut!(entry) as LPPALETTEENTRY,
        );
        if num_palette_entries == 0 {
            return WINCODEC_ERR_WIN32ERROR;
        }
    }

    /* TODO: Figure out the correct format for 16, 32, 64 bpp */
    let __bpp = bm.bmBitsPixel as ::core::ffi::c_int;
    if __bpp == 1 {
        format = GUID_WICPixelFormat1bppIndexed as WICPixelFormatGUID;
    } else if __bpp == 4 {
        format = GUID_WICPixelFormat4bppIndexed as WICPixelFormatGUID;
    } else if __bpp == 8 {
        format = GUID_WICPixelFormat8bppIndexed as WICPixelFormatGUID;
    } else if __bpp == 16 {
        if get_16bpp_format(hbm, core::ptr::addr_of_mut!(format)) == 0 {
            return E_INVALIDARG;
        }
    } else if __bpp == 24 {
        format = GUID_WICPixelFormat24bppBGR as WICPixelFormatGUID;
    } else if __bpp == 32 {
        match option as ::core::ffi::c_uint {
            0 => {
                format = GUID_WICPixelFormat32bppBGRA as WICPixelFormatGUID;
            }
            1 => {
                format = GUID_WICPixelFormat32bppPBGRA as WICPixelFormatGUID;
            }
            2 => {
                format = GUID_WICPixelFormat32bppBGR as WICPixelFormatGUID;
            }
            _ => {
                return E_INVALIDARG;
            }
        }
    } else if __bpp == 48 {
        format = GUID_WICPixelFormat48bppRGB as WICPixelFormatGUID;
    } else {
        FIXME!("unsupported %d bpp\n", bm.bmBitsPixel as core::ffi::c_uint);
        return E_INVALIDARG;
    }

    hr = BitmapImpl_Create(
        bm.bmWidth as UINT,
        bm.bmHeight as UINT,
        bm.bmWidthBytes as UINT,
        0,
        core::ptr::null_mut(),
        0,
        core::ptr::addr_of_mut!(format),
        WICBitmapCacheOnLoad,
        bitmap,
    );
    if hr != S_OK {
        return hr;
    }

    hr = IWICBitmap_Lock(
        *bitmap,
        core::ptr::null(),
        WICBitmapLockWrite as DWORD,
        core::ptr::addr_of_mut!(lock),
    );
    if hr == S_OK {
        let mut buffer: *mut BYTE = core::ptr::null_mut();
        let mut hdc: HDC = core::ptr::null_mut();
        let mut bmibuf: [::core::ffi::c_char;
            core::mem::offset_of!(BITMAPINFO, bmiColors)
                + 256 * core::mem::size_of::<RGBQUAD>()] =
            core::mem::zeroed();
        let bmi: *mut BITMAPINFO =
            core::ptr::addr_of_mut!(bmibuf) as *mut ::core::ffi::c_char as *mut BITMAPINFO;

        IWICBitmapLock_GetDataPointer(
            lock,
            core::ptr::addr_of_mut!(size),
            core::ptr::addr_of_mut!(buffer),
        );

        hdc = CreateCompatibleDC(0 as usize as HDC);

        (*bmi).bmiHeader.biSize = core::mem::size_of::<BITMAPINFOHEADER>() as DWORD;
        (*bmi).bmiHeader.biBitCount = 0;
        GetDIBits(
            hdc,
            hbm,
            0,
            0,
            core::ptr::null_mut(),
            bmi as LPBITMAPINFO,
            DIB_RGB_COLORS,
        );
        (*bmi).bmiHeader.biHeight = -bm.bmHeight;
        GetDIBits(
            hdc,
            hbm,
            0,
            bm.bmHeight as UINT,
            buffer as LPVOID,
            bmi as LPBITMAPINFO,
            DIB_RGB_COLORS,
        );

        DeleteDC(hdc);
        IWICBitmapLock_Release(lock);

        if num_palette_entries != 0 {
            let mut palette: *mut IWICPalette = core::ptr::null_mut();
            let mut colors: [WICColor; 256] = core::mem::zeroed();
            let mut i: UINT;

            hr = PaletteImpl_Create(core::ptr::addr_of_mut!(palette));
            if hr == S_OK {
                i = 0;
                while i < num_palette_entries {
                    colors[i as usize] = (0xff000000
                        | ((entry[i as usize].peRed as UINT) << 16)
                        | ((entry[i as usize].peGreen as UINT) << 8)
                        | (entry[i as usize].peBlue as UINT))
                        as WICColor;
                    i = i.wrapping_add(1);
                }

                hr = IWICPalette_InitializeCustom(
                    palette,
                    core::ptr::addr_of_mut!(colors) as *mut WICColor,
                    num_palette_entries,
                );
                if hr == S_OK {
                    hr = IWICBitmap_SetPalette(*bitmap, palette);
                }

                IWICPalette_Release(palette);
            }
        }
    }

    if hr != S_OK {
        IWICBitmap_Release(*bitmap);
        *bitmap = core::ptr::null_mut();
    }

    return hr;
}

unsafe extern "system" fn ImagingFactory_CreateBitmapFromHICON(
    iface: *mut IWICImagingFactory2,
    hicon: HICON,
    bitmap: *mut *mut IWICBitmap,
) -> HRESULT {
    let mut lock: *mut IWICBitmapLock = ::core::ptr::null_mut::<IWICBitmapLock>();
    let mut info: ICONINFO = ::core::mem::zeroed();
    let mut bm: BITMAP = ::core::mem::zeroed();
    let mut width: ::core::ffi::c_int = 0;
    let mut height: ::core::ffi::c_int = 0;
    let mut x: ::core::ffi::c_int = 0;
    let mut y: ::core::ffi::c_int = 0;
    let mut stride: UINT = 0;
    let mut size: UINT = 0;
    let mut buffer: *mut BYTE = ::core::ptr::null_mut::<BYTE>();
    let mut bits: *mut DWORD = ::core::ptr::null_mut::<DWORD>();
    let mut bi: BITMAPINFO = ::core::mem::zeroed();
    let mut hdc: HDC = ::core::ptr::null_mut::<HDC__>();
    let mut has_alpha: BOOL = 0;
    let mut hr: HRESULT = 0;

    if bitmap.is_null() {
        return E_INVALIDARG;
    }

    if GetIconInfo(hicon, ::core::ptr::addr_of_mut!(info)) == 0 {
        return HRESULT_FROM_WIN32!(GetLastError());
    }

    GetObjectW(
        (if !info.hbmColor.is_null() {
            info.hbmColor
        } else {
            info.hbmMask
        }) as HANDLE,
        ::core::mem::size_of::<BITMAP>() as ::core::ffi::c_int,
        ::core::ptr::addr_of_mut!(bm) as LPVOID,
    );

    width = bm.bmWidth as ::core::ffi::c_int;
    height = if !info.hbmColor.is_null() {
        abs(bm.bmHeight as ::core::ffi::c_int)
    } else {
        abs(bm.bmHeight as ::core::ffi::c_int) / 2
    };
    stride = (width * 4) as UINT;
    size = stride.wrapping_mul(height as UINT);

    hr = BitmapImpl_Create(
        width as UINT,
        height as UINT,
        stride,
        size,
        ::core::ptr::null_mut(),
        0,
        ::core::ptr::addr_of!(GUID_WICPixelFormat32bppBGRA),
        WICBitmapCacheOnLoad,
        bitmap,
    );
    'failed: {
        if hr != S_OK {
            break 'failed;
        }

        hr = IWICBitmap_Lock(
            *bitmap,
            ::core::ptr::null(),
            WICBitmapLockWrite as ::core::ffi::c_int as DWORD,
            ::core::ptr::addr_of_mut!(lock),
        );
        if hr != S_OK {
            IWICBitmap_Release(*bitmap);
            break 'failed;
        }
        IWICBitmapLock_GetDataPointer(
            lock,
            ::core::ptr::addr_of_mut!(size),
            ::core::ptr::addr_of_mut!(buffer),
        );

        hdc = CreateCompatibleDC(core::ptr::null_mut());

        memset(
            ::core::ptr::addr_of_mut!(bi) as *mut ::core::ffi::c_void,
            0,
            ::core::mem::size_of::<BITMAPINFO>() as size_t,
        );
        bi.bmiHeader.biSize = ::core::mem::size_of::<BITMAPINFOHEADER>() as DWORD;
        bi.bmiHeader.biWidth = width as LONG;
        bi.bmiHeader.biHeight = (if !info.hbmColor.is_null() {
            -height
        } else {
            -height * 2
        }) as LONG;
        bi.bmiHeader.biPlanes = 1;
        bi.bmiHeader.biBitCount = 32;
        bi.bmiHeader.biCompression = BI_RGB;

        has_alpha = (FALSE as i32);

        if !info.hbmColor.is_null() {
            GetDIBits(
                hdc,
                info.hbmColor,
                0,
                height as UINT,
                buffer as LPVOID,
                ::core::ptr::addr_of_mut!(bi),
                DIB_RGB_COLORS,
            );

            if bm.bmBitsPixel as ::core::ffi::c_int == 32 {
                /* If any pixel has a non-zero alpha, ignore hbmMask */
                let mut ptr: *mut DWORD = buffer as *mut DWORD;
                let mut end: *mut DWORD = ptr.offset((width * height) as isize);
                while ptr != end {
                    let fresh = ptr;
                    ptr = ptr.offset(1);
                    if (*fresh & 0xff000000) != 0 {
                        has_alpha = (TRUE as i32);
                        break;
                    }
                }
            }
        } else {
            GetDIBits(
                hdc,
                info.hbmMask,
                0,
                height as UINT,
                buffer as LPVOID,
                ::core::ptr::addr_of_mut!(bi),
                DIB_RGB_COLORS,
            );
        }

        if has_alpha == 0 {
            let mut rgba: *mut DWORD = ::core::ptr::null_mut::<DWORD>();

            if !info.hbmMask.is_null() {
                let mut mask: *mut BYTE = ::core::ptr::null_mut::<BYTE>();

                mask = malloc(size as size_t) as *mut BYTE;
                if mask.is_null() {
                    IWICBitmapLock_Release(lock);
                    IWICBitmap_Release(*bitmap);
                    DeleteDC(hdc);
                    hr = E_OUTOFMEMORY;
                    break 'failed;
                }

                /* read alpha data from the mask */
                GetDIBits(
                    hdc,
                    info.hbmMask,
                    (if !info.hbmColor.is_null() {
                        0
                    } else {
                        height
                    }) as UINT,
                    height as UINT,
                    mask as LPVOID,
                    ::core::ptr::addr_of_mut!(bi),
                    DIB_RGB_COLORS,
                );

                y = 0;
                while y < height {
                    rgba = buffer.offset((y as UINT).wrapping_mul(stride) as isize) as *mut DWORD;
                    bits = mask.offset((y as UINT).wrapping_mul(stride) as isize) as *mut DWORD;

                    x = 0;
                    while x < width {
                        if *bits != 0 {
                            *rgba = 0;
                        } else {
                            *rgba |= 0xff000000;
                        }
                        x += 1;
                        rgba = rgba.offset(1);
                        bits = bits.offset(1);
                    }
                    y += 1;
                }

                free(mask as *mut ::core::ffi::c_void);
            } else {
                /* set constant alpha of 255 */
                y = 0;
                while y < height {
                    rgba = buffer.offset((y as UINT).wrapping_mul(stride) as isize) as *mut DWORD;
                    x = 0;
                    while x < width {
                        *rgba |= 0xff000000;
                        x += 1;
                        rgba = rgba.offset(1);
                    }
                    y += 1;
                }
            }
        }

        IWICBitmapLock_Release(lock);
        DeleteDC(hdc);
    }

    DeleteObject(info.hbmColor as HGDIOBJ);
    DeleteObject(info.hbmMask as HGDIOBJ);

    return hr;
}

unsafe extern "system" fn ImagingFactory_CreateComponentEnumerator(
    iface: *mut IWICImagingFactory2,
    componentTypes: DWORD,
    options: DWORD,
    ppIEnumUnknown: *mut *mut IEnumUnknown,
) -> HRESULT {
    return CreateComponentEnumerator(componentTypes, options, ppIEnumUnknown);
}
unsafe extern "system" fn ImagingFactory_CreateFastMetadataEncoderFromDecoder(
    iface: *mut IWICImagingFactory2,
    pIDecoder: *mut IWICBitmapDecoder,
    ppIFastEncoder: *mut *mut IWICFastMetadataEncoder,
) -> HRESULT {
    // FIXME("(%p,%p,%p): stub\n", iface, pIDecoder, ppIFastEncoder);
    E_NOTIMPL
}
unsafe extern "system" fn ImagingFactory_CreateFastMetadataEncoderFromFrameDecode(
    iface: *mut IWICImagingFactory2,
    pIFrameDecoder: *mut IWICBitmapFrameDecode,
    ppIFastEncoder: *mut *mut IWICFastMetadataEncoder,
) -> HRESULT {
    // FIXME("(%p,%p,%p): stub\n", iface, pIFrameDecoder, ppIFastEncoder);
    E_NOTIMPL
}
unsafe extern "system" fn ImagingFactory_CreateQueryWriter(
    iface: *mut IWICImagingFactory2,
    guidMetadataFormat: REFGUID,
    pguidVendor: *const GUID,
    ppIQueryWriter: *mut *mut IWICMetadataQueryWriter,
) -> HRESULT {
    // FIXME("(%p,%s,%s,%p): stub\n", iface, debugstr_guid(guidMetadataFormat), debugstr_guid(pguidVendor), ppIQueryWriter);
    E_NOTIMPL
}
unsafe extern "system" fn ImagingFactory_CreateQueryWriterFromReader(
    iface: *mut IWICImagingFactory2,
    pIQueryReader: *mut IWICMetadataQueryReader,
    pguidVendor: *const GUID,
    ppIQueryWriter: *mut *mut IWICMetadataQueryWriter,
) -> HRESULT {
    // FIXME("(%p,%p,%s,%p): stub\n", iface, pIQueryReader, debugstr_guid(pguidVendor), ppIQueryWriter);
    E_NOTIMPL
}

unsafe extern "system" fn ComponentFactory_QueryInterface(iface: *mut IWICComponentFactory, iid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut ImagingFactory = impl_from_IWICComponentFactory(iface);
    return IWICImagingFactory2_QueryInterface(core::ptr::addr_of_mut!((*This).IWICImagingFactory2_iface), iid, ppv);
}

unsafe extern "system" fn ComponentFactory_AddRef(iface: *mut IWICComponentFactory) -> ULONG {
    let This: *mut ImagingFactory = impl_from_IWICComponentFactory(iface);
    return IWICImagingFactory2_AddRef(core::ptr::addr_of_mut!((*This).IWICImagingFactory2_iface));
}

unsafe extern "system" fn ComponentFactory_Release(iface: *mut IWICComponentFactory) -> ULONG {
    let mut This: *mut ImagingFactory = impl_from_IWICComponentFactory(iface);
    return IWICImagingFactory2_Release(core::ptr::addr_of_mut!((*This).IWICImagingFactory2_iface));
}

unsafe extern "system" fn ComponentFactory_CreateDecoderFromFilename(iface: *mut IWICComponentFactory, filename: LPCWSTR, vendor: *const GUID, desired_access: DWORD, options: WICDecodeOptions, decoder: *mut *mut IWICBitmapDecoder) -> HRESULT {
    let mut This: *mut ImagingFactory = impl_from_IWICComponentFactory(iface);
    return IWICImagingFactory2_CreateDecoderFromFilename(core::ptr::addr_of_mut!((*This).IWICImagingFactory2_iface), filename, vendor, desired_access, options, decoder);
}

unsafe extern "system" fn ComponentFactory_CreateDecoderFromStream(
    iface: *mut IWICComponentFactory,
    stream: *mut IStream,
    vendor: *const GUID,
    options: WICDecodeOptions,
    decoder: *mut *mut IWICBitmapDecoder,
) -> HRESULT {
    let This: *mut ImagingFactory = impl_from_IWICComponentFactory(iface);
    return IWICImagingFactory2_CreateDecoderFromStream(
        core::ptr::addr_of_mut!((*This).IWICImagingFactory2_iface),
        stream,
        vendor,
        options,
        decoder,
    );
}

unsafe extern "system" fn ComponentFactory_CreateDecoderFromFileHandle(
    iface: *mut IWICComponentFactory,
    hFile: ULONG_PTR,
    vendor: *const GUID,
    options: WICDecodeOptions,
    decoder: *mut *mut IWICBitmapDecoder,
) -> HRESULT {
    let mut This: *mut ImagingFactory = impl_from_IWICComponentFactory(iface);
    return IWICImagingFactory2_CreateDecoderFromFileHandle(
        core::ptr::addr_of_mut!((*This).IWICImagingFactory2_iface),
        hFile,
        vendor,
        options,
        decoder,
    );
}
unsafe extern "system" fn ComponentFactory_CreateComponentInfo(
    mut iface: *mut IWICComponentFactory,
    component: *const CLSID,
    mut info: *mut *mut IWICComponentInfo,
) -> HRESULT {
    let mut This: *mut ImagingFactory = impl_from_IWICComponentFactory(iface);
    return IWICImagingFactory2_CreateComponentInfo(
        &raw mut (*This).IWICImagingFactory2_iface,
        component,
        info,
    );
}
unsafe extern "system" fn ComponentFactory_CreateDecoder(
    iface: *mut IWICComponentFactory,
    format: *const GUID,
    vendor: *const GUID,
    decoder: *mut *mut IWICBitmapDecoder,
) -> HRESULT {
    let This: *mut ImagingFactory = impl_from_IWICComponentFactory(iface);
    return IWICImagingFactory2_CreateDecoder(core::ptr::addr_of_mut!((*This).IWICImagingFactory2_iface), format, vendor, decoder);
}
unsafe extern "system" fn ComponentFactory_CreateEncoder(
    iface: *mut IWICComponentFactory,
    format: *const GUID,
    vendor: *const GUID,
    encoder: *mut *mut IWICBitmapEncoder,
) -> HRESULT {
    let This: *mut ImagingFactory = impl_from_IWICComponentFactory(iface);
    return IWICImagingFactory2_CreateEncoder(core::ptr::addr_of_mut!((*This).IWICImagingFactory2_iface), format, vendor, encoder);
}

unsafe extern "system" fn ComponentFactory_CreatePalette(iface: *mut IWICComponentFactory, palette: *mut *mut IWICPalette) -> HRESULT {
    let mut This: *mut ImagingFactory = impl_from_IWICComponentFactory(iface);
    return IWICImagingFactory2_CreatePalette(core::ptr::addr_of_mut!((*This).IWICImagingFactory2_iface), palette);
}

unsafe extern "system" fn ComponentFactory_CreateFormatConverter(iface: *mut IWICComponentFactory, converter: *mut *mut IWICFormatConverter) -> HRESULT {
    let mut This: *mut ImagingFactory = impl_from_IWICComponentFactory(iface);
    return IWICImagingFactory2_CreateFormatConverter(core::ptr::addr_of_mut!((*This).IWICImagingFactory2_iface), converter);
}

unsafe extern "system" fn ComponentFactory_CreateBitmapScaler(iface: *mut IWICComponentFactory, scaler: *mut *mut IWICBitmapScaler) -> HRESULT {
    let mut This: *mut ImagingFactory = impl_from_IWICComponentFactory(iface);
    return IWICImagingFactory2_CreateBitmapScaler(core::ptr::addr_of_mut!((*This).IWICImagingFactory2_iface), scaler);
}

unsafe extern "system" fn ComponentFactory_CreateBitmapClipper(iface: *mut IWICComponentFactory, clipper: *mut *mut IWICBitmapClipper) -> HRESULT {
    let mut This: *mut ImagingFactory = impl_from_IWICComponentFactory(iface);
    return IWICImagingFactory2_CreateBitmapClipper(core::ptr::addr_of_mut!((*This).IWICImagingFactory2_iface), clipper);
}

unsafe extern "system" fn ComponentFactory_CreateBitmapFlipRotator(iface: *mut IWICComponentFactory, fliprotator: *mut *mut IWICBitmapFlipRotator) -> HRESULT {
    let mut This: *mut ImagingFactory = impl_from_IWICComponentFactory(iface);
    return IWICImagingFactory2_CreateBitmapFlipRotator(core::ptr::addr_of_mut!((*This).IWICImagingFactory2_iface), fliprotator);
}

unsafe extern "system" fn ComponentFactory_CreateStream(iface: *mut IWICComponentFactory, stream: *mut *mut IWICStream) -> HRESULT {
    let mut This: *mut ImagingFactory = impl_from_IWICComponentFactory(iface);
    return IWICImagingFactory2_CreateStream(&raw mut (*This).IWICImagingFactory2_iface, stream);
}

unsafe extern "system" fn ComponentFactory_CreateColorContext(iface: *mut IWICComponentFactory, context: *mut *mut IWICColorContext) -> HRESULT {
    let mut This: *mut ImagingFactory = impl_from_IWICComponentFactory(iface);
    return IWICImagingFactory2_CreateColorContext(core::ptr::addr_of_mut!((*This).IWICImagingFactory2_iface), context);
}

unsafe extern "system" fn ComponentFactory_CreateColorTransformer(
    iface: *mut IWICComponentFactory,
    transformer: *mut *mut IWICColorTransform,
) -> HRESULT {
    let mut This: *mut ImagingFactory = impl_from_IWICComponentFactory(iface);
    return IWICImagingFactory2_CreateColorTransformer(core::ptr::addr_of_mut!((*This).IWICImagingFactory2_iface), transformer);
}

unsafe extern "system" fn ComponentFactory_CreateBitmap(
    mut iface: *mut IWICComponentFactory,
    mut width: UINT,
    mut height: UINT,
    mut pixel_format: REFWICPixelFormatGUID,
    mut option: WICBitmapCreateCacheOption,
    mut bitmap: *mut *mut IWICBitmap,
) -> HRESULT {
    let mut This: *mut ImagingFactory = impl_from_IWICComponentFactory(iface);
    return IWICImagingFactory2_CreateBitmap(
        core::ptr::addr_of_mut!((*This).IWICImagingFactory2_iface),
        width,
        height,
        pixel_format,
        option,
        bitmap,
    );
}

unsafe extern "system" fn ComponentFactory_CreateBitmapFromSource(iface: *mut IWICComponentFactory, source: *mut IWICBitmapSource, option: WICBitmapCreateCacheOption, bitmap: *mut *mut IWICBitmap) -> HRESULT {
    let mut This: *mut ImagingFactory = impl_from_IWICComponentFactory(iface);
    return IWICImagingFactory2_CreateBitmapFromSource(core::ptr::addr_of_mut!((*This).IWICImagingFactory2_iface), source, option, bitmap);
}
unsafe extern "system" fn ComponentFactory_CreateBitmapFromSourceRect(
    iface: *mut IWICComponentFactory,
    source: *mut IWICBitmapSource,
    x: UINT,
    y: UINT,
    width: UINT,
    height: UINT,
    bitmap: *mut *mut IWICBitmap,
) -> HRESULT {
    let mut This: *mut ImagingFactory = impl_from_IWICComponentFactory(iface);
    return IWICImagingFactory2_CreateBitmapFromSourceRect(
        core::ptr::addr_of_mut!((*This).IWICImagingFactory2_iface),
        source,
        x,
        y,
        width,
        height,
        bitmap,
    );
}

unsafe extern "system" fn ComponentFactory_CreateBitmapFromMemory(iface: *mut IWICComponentFactory, width: UINT, height: UINT, format: REFWICPixelFormatGUID, stride: UINT, size: UINT, buffer: *mut BYTE, bitmap: *mut *mut IWICBitmap) -> HRESULT {
    let mut This: *mut ImagingFactory = impl_from_IWICComponentFactory(iface);
    return IWICImagingFactory2_CreateBitmapFromMemory(core::ptr::addr_of_mut!((*This).IWICImagingFactory2_iface), width, height, format, stride, size, buffer, bitmap);
}
unsafe extern "system" fn ComponentFactory_CreateBitmapFromHBITMAP(
    iface: *mut IWICComponentFactory,
    hbm: HBITMAP,
    hpal: HPALETTE,
    option: WICBitmapAlphaChannelOption,
    bitmap: *mut *mut IWICBitmap,
) -> HRESULT {
    let This: *mut ImagingFactory = impl_from_IWICComponentFactory(iface);
    return IWICImagingFactory2_CreateBitmapFromHBITMAP(
        core::ptr::addr_of_mut!((*This).IWICImagingFactory2_iface),
        hbm,
        hpal,
        option,
        bitmap,
    );
}

unsafe extern "system" fn ComponentFactory_CreateBitmapFromHICON(iface: *mut IWICComponentFactory, hicon: HICON, bitmap: *mut *mut IWICBitmap) -> HRESULT {
    let mut This: *mut ImagingFactory = impl_from_IWICComponentFactory(iface);
    return IWICImagingFactory2_CreateBitmapFromHICON(core::ptr::addr_of_mut!((*This).IWICImagingFactory2_iface), hicon, bitmap);
}

unsafe extern "system" fn ComponentFactory_CreateComponentEnumerator(iface: *mut IWICComponentFactory, component_types: DWORD, options: DWORD, enumerator: *mut *mut IEnumUnknown) -> HRESULT {
    let mut This: *mut ImagingFactory = impl_from_IWICComponentFactory(iface);
    return IWICImagingFactory2_CreateComponentEnumerator(core::ptr::addr_of_mut!((*This).IWICImagingFactory2_iface), component_types, options, enumerator);
}

unsafe extern "system" fn ComponentFactory_CreateFastMetadataEncoderFromDecoder(iface: *mut IWICComponentFactory, decoder: *mut IWICBitmapDecoder, encoder: *mut *mut IWICFastMetadataEncoder) -> HRESULT {
    let This: *mut ImagingFactory = impl_from_IWICComponentFactory(iface);
    return IWICImagingFactory2_CreateFastMetadataEncoderFromDecoder(core::ptr::addr_of_mut!((*This).IWICImagingFactory2_iface), decoder, encoder);
}
unsafe extern "system" fn ComponentFactory_CreateFastMetadataEncoderFromFrameDecode(
    iface: *mut IWICComponentFactory,
    frame_decode: *mut IWICBitmapFrameDecode,
    encoder: *mut *mut IWICFastMetadataEncoder,
) -> HRESULT {
    let mut This: *mut ImagingFactory = impl_from_IWICComponentFactory(iface);
    return IWICImagingFactory2_CreateFastMetadataEncoderFromFrameDecode(
        core::ptr::addr_of_mut!((*This).IWICImagingFactory2_iface),
        frame_decode,
        encoder,
    );
}

unsafe extern "system" fn ComponentFactory_CreateQueryWriter(iface: *mut IWICComponentFactory, format: *const GUID, vendor: *const GUID, writer: *mut *mut IWICMetadataQueryWriter) -> HRESULT {
    let This: *mut ImagingFactory = impl_from_IWICComponentFactory(iface);
    return IWICImagingFactory2_CreateQueryWriter(core::ptr::addr_of_mut!((*This).IWICImagingFactory2_iface), format, vendor, writer);
}

unsafe extern "system" fn ComponentFactory_CreateQueryWriterFromReader(iface: *mut IWICComponentFactory, reader: *mut IWICMetadataQueryReader, vendor: *const GUID, writer: *mut *mut IWICMetadataQueryWriter) -> HRESULT {
    let mut This: *mut ImagingFactory = impl_from_IWICComponentFactory(iface);
    return IWICImagingFactory2_CreateQueryWriterFromReader(core::ptr::addr_of_mut!((*This).IWICImagingFactory2_iface), reader, vendor, writer);
}

unsafe extern "C" fn create_metadata_reader_from_container_iterator(
    mut item: *mut IUnknown,
    mut context: *mut iterator_context,
) -> iterator_result {
    let mut persist_stream: *mut IWICPersistStream = core::ptr::null_mut::<IWICPersistStream>();
    let mut readerinfo: *mut IWICMetadataReaderInfo = core::ptr::null_mut::<IWICMetadataReaderInfo>();
    let mut reader: *mut IWICMetadataReader = core::ptr::null_mut::<IWICMetadataReader>();
    let mut zero: LARGE_INTEGER = _LARGE_INTEGER {
        __bindgen_anon_1: _LARGE_INTEGER__bindgen_ty_1 { LowPart: 0 as DWORD,
            HighPart: 0,
        },
    };
    let mut matches: BOOL = 0;
    let mut hr: HRESULT = 0;
    let mut guid: GUID = _GUID {
        Data1: 0,
        Data2: 0,
        Data3: 0,
        Data4: [0; 8],
    };

    if IUnknown_QueryInterface(
        item,
        &raw const IID_IWICMetadataReaderInfo,
        &raw mut readerinfo as *mut *mut core::ffi::c_void,
    ) < 0 as HRESULT
    {
        return ITER_SKIP;
    }

    if !(*context).vendor.is_null() {
        hr = IWICMetadataReaderInfo_GetVendorGUID(readerinfo, &raw mut guid);

        if hr < 0 as HRESULT
            || IsEqualIID!((*context).vendor, &raw const guid) == 0
        {
            IWICMetadataReaderInfo_Release(readerinfo);
            return ITER_SKIP;
        }
    }

    hr = IWICMetadataReaderInfo_MatchesPattern(
        readerinfo,
        (*context).format,
        (*context).stream,
        &raw mut matches,
    );

    if hr >= 0 as HRESULT && matches != 0 {
        hr = IStream_Seek(
            (*context).stream,
            zero,
            STREAM_SEEK_SET as DWORD,
            core::ptr::null_mut(),
        );

        if hr >= 0 as HRESULT {
            hr = IWICMetadataReaderInfo_CreateInstance(readerinfo, &raw mut reader);
        }

        if hr >= 0 as HRESULT {
            hr = IWICMetadataReader_QueryInterface(
                reader,
                &raw const IID_IWICPersistStream,
                &raw mut persist_stream as *mut *mut core::ffi::c_void,
            );
        }

        if hr >= 0 as HRESULT {
            hr = IWICPersistStream_LoadEx(
                persist_stream,
                (*context).stream,
                (*context).vendor,
                (*context).options & WICPersistOptionMask as DWORD,
            );
        }

        if !persist_stream.is_null() {
            IWICPersistStream_Release(persist_stream);
        }

        if hr >= 0 as HRESULT {
            *(*context).result = reader as *mut core::ffi::c_void;
            IWICMetadataReaderInfo_Release(readerinfo);
            return ITER_DONE;
        }

        if !reader.is_null() {
            IWICMetadataReader_Release(reader);
        }
    }

    IWICMetadataReaderInfo_Release(readerinfo);

    return ITER_SKIP;
}

unsafe extern "C" fn create_metadata_reader_iterator(
    item: *mut IUnknown,
    context: *mut iterator_context,
) -> iterator_result {
    let mut persist_stream: *mut IWICPersistStream = core::ptr::null_mut::<IWICPersistStream>();
    let mut readerinfo: *mut IWICMetadataReaderInfo = core::ptr::null_mut::<IWICMetadataReaderInfo>();
    let mut reader: *mut IWICMetadataReader = core::ptr::null_mut::<IWICMetadataReader>();
    let mut zero: LARGE_INTEGER = _LARGE_INTEGER {
        __bindgen_anon_1: _LARGE_INTEGER__bindgen_ty_1 { LowPart: 0 as DWORD,
            HighPart: 0,
        },
    };
    let mut hr: HRESULT = 0;
    let mut guid: GUID = _GUID {
        Data1: 0,
        Data2: 0,
        Data3: 0,
        Data4: [0; 8],
    };

    if IUnknown_QueryInterface(
        item,
        &raw const IID_IWICMetadataReaderInfo,
        &raw mut readerinfo as *mut *mut core::ffi::c_void,
    ) < 0
    {
        return ITER_SKIP;
    }

    if !(*context).vendor.is_null() {
        hr = IWICMetadataReaderInfo_GetVendorGUID(readerinfo, &raw mut guid);

        if hr < 0
            || IsEqualIID!((*context).vendor, &raw mut guid) == 0
        {
            IWICMetadataReaderInfo_Release(readerinfo);
            return ITER_SKIP;
        }
    }

    hr = IWICMetadataReaderInfo_GetMetadataFormat(readerinfo, &raw mut guid);

    if hr < 0
        || IsEqualIID!((*context).format, &raw mut guid) == 0
    {
        IWICMetadataReaderInfo_Release(readerinfo);
        return ITER_SKIP;
    }

    if hr >= 0 {
        hr = IWICMetadataReaderInfo_CreateInstance(readerinfo, &raw mut reader);
    }

    IWICMetadataReaderInfo_Release(readerinfo);

    if !(*context).stream.is_null() {
        if hr >= 0 {
            hr = IStream_Seek(
                (*context).stream,
                zero,
                STREAM_SEEK_SET,
                core::ptr::null_mut::<ULARGE_INTEGER>(),
            );
        }

        if hr >= 0 {
            hr = IWICMetadataReader_QueryInterface(
                reader,
                &raw const IID_IWICPersistStream,
                &raw mut persist_stream as *mut *mut core::ffi::c_void,
            );
        }

        if hr >= 0 {
            hr = IWICPersistStream_LoadEx(
                persist_stream,
                (*context).stream,
                (*context).vendor,
                (*context).options & WICPersistOptionMask,
            );
        }

        if !persist_stream.is_null() {
            IWICPersistStream_Release(persist_stream);
        }
    }

    if hr >= 0 {
        *(*context).result = reader as *mut core::ffi::c_void;
        return ITER_DONE;
    }

    if !reader.is_null() {
        IWICMetadataReader_Release(reader);
    }

    return ITER_SKIP;
}

unsafe extern "C" fn foreach_component(mask: DWORD, func: iterator_func, context: *mut iterator_context) -> HRESULT {
    let mut ret: iterator_result = ITER_SKIP;
    let mut enumerator: *mut IEnumUnknown = core::ptr::null_mut();
    let mut item: *mut IUnknown = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = CreateComponentEnumerator(mask, 0 /* WICComponentEnumerateDefault */ as DWORD, core::ptr::addr_of_mut!(enumerator));
    if hr < 0 {
        return hr;
    }

    while IEnumUnknown_Next(enumerator, 1 as ULONG, core::ptr::addr_of_mut!(item), core::ptr::null_mut()) == S_OK {
        *(*context).result = core::ptr::null_mut();

        ret = (func.unwrap_unchecked())(item, context);
        IUnknown_Release(item);

        if ret as ::core::ffi::c_uint == (ITER_SKIP as ::core::ffi::c_uint) {
            continue;
        }

        break;
    }

    IEnumUnknown_Release(enumerator);

    return if !(*(*context).result).is_null() {
        S_OK
    } else {
        WINCODEC_ERR_COMPONENTNOTFOUND
    };
}

unsafe extern "C" fn create_unknown_metadata_reader(
    mut stream: *mut IStream,
    mut options: DWORD,
    mut reader: *mut *mut IWICMetadataReader,
) -> HRESULT {
    let mut persist_stream: *mut IWICPersistStream = core::ptr::null_mut::<IWICPersistStream>();
    let mut zero: LARGE_INTEGER = _LARGE_INTEGER {
        __bindgen_anon_1: _LARGE_INTEGER__bindgen_ty_1 { LowPart: 0 as DWORD,
            HighPart: 0,
        },
    };
    let mut hr: HRESULT = 0;
    hr = IStream_Seek(
        stream,
        zero,
        STREAM_SEEK_SET as DWORD,
        core::ptr::null_mut::<ULARGE_INTEGER>(),
    );
    if hr >= 0 as HRESULT {
        hr = UnknownMetadataReader_CreateInstance(
            &raw const IID_IWICMetadataReader,
            reader as *mut *mut core::ffi::c_void,
        );
    }
    if hr >= 0 as HRESULT {
        hr = IWICMetadataReader_QueryInterface(
            *reader,
            &raw const IID_IWICPersistStream,
            &raw mut persist_stream as *mut *mut core::ffi::c_void,
        );
    }
    if hr >= 0 as HRESULT {
        hr = IWICPersistStream_LoadEx(
            persist_stream,
            stream,
            core::ptr::null::<GUID>(),
            options & WICPersistOptionMask as DWORD,
        );
    }
    if !persist_stream.is_null() {
        IWICPersistStream_Release(persist_stream);
    }
    if hr < 0 as HRESULT {
        IWICMetadataReader_Release(*reader);
        *reader = core::ptr::null_mut::<IWICMetadataReader>();
    }
    return hr;
}
unsafe extern "system" fn ComponentFactory_CreateMetadataReader(
    mut iface: *mut IWICComponentFactory,
    format: *const GUID,
    mut vendor: *const GUID,
    mut options: DWORD,
    mut stream: *mut IStream,
    mut reader: *mut *mut IWICMetadataReader,
) -> HRESULT {
    let mut context: iterator_context = iterator_context {
        format: ::core::ptr::null::<GUID>(),
        vendor: ::core::ptr::null::<GUID>(),
        options: 0,
        stream: ::core::ptr::null_mut::<IStream>(),
        result: ::core::ptr::null_mut::<*mut ::core::ffi::c_void>(),
    };
    let mut hr: HRESULT = 0;

    TRACE!(
        "%p,%s,%s,%lx,%p,%p\n",
        iface,
        debugstr_guid(format as *const _GUID),
        debugstr_guid(vendor as *const _GUID),
        options,
        stream,
        reader
    );

    if format.is_null() || reader.is_null() {
        return E_INVALIDARG;
    }

    context.format = format;
    context.vendor = vendor;
    context.options = options;
    context.stream = stream;
    context.result = reader as *mut *mut ::core::ffi::c_void;

    hr = foreach_component(
        WICMetadataReader as ::core::ffi::c_int as DWORD,
        Some(
            create_metadata_reader_iterator
                as unsafe extern "C" fn(*mut IUnknown, *mut iterator_context) -> iterator_result,
        ),
        core::ptr::addr_of_mut!(context),
    );

    if (hr < 0 as HRESULT) && !vendor.is_null() {
        context.vendor = ::core::ptr::null::<GUID>();
        hr = foreach_component(
            WICMetadataReader as ::core::ffi::c_int as DWORD,
            Some(
                create_metadata_reader_iterator
                    as unsafe extern "C" fn(*mut IUnknown, *mut iterator_context) -> iterator_result,
            ),
            core::ptr::addr_of_mut!(context),
        );
    }

    if hr < 0 as HRESULT {
        WARN!(
            "Failed to create a metadata reader instance, hr %#lx.\n",
            hr
        );
    }

    if (*reader).is_null()
        && options & WICMetadataCreationFailUnknown as ::core::ffi::c_int as DWORD == 0
    {
        hr = create_unknown_metadata_reader(stream, options, reader);
    }

    return if !(*reader).is_null() {
        S_OK
    } else {
        WINCODEC_ERR_COMPONENTNOTFOUND
    };
}

unsafe extern "system" fn ComponentFactory_CreateMetadataReaderFromContainer(
    iface: *mut IWICComponentFactory,
    format: *const GUID,
    vendor: *const GUID,
    options: DWORD,
    stream: *mut IStream,
    reader: *mut *mut IWICMetadataReader,
) -> HRESULT {
    let mut context: iterator_context = iterator_context {
        format: core::ptr::null::<GUID>(),
        vendor: core::ptr::null::<GUID>(),
        options: 0,
        stream: core::ptr::null_mut::<IStream>(),
        result: core::ptr::null_mut::<*mut core::ffi::c_void>(),
    };
    let mut hr: HRESULT = 0;

    TRACE!(
        "%p,%s,%s,%lx,%p,%p\n",
        iface,
        debugstr_guid(format),
        debugstr_guid(vendor),
        options,
        stream,
        reader
    );

    if format.is_null() || stream.is_null() || reader.is_null() {
        return E_INVALIDARG;
    }

    context.format = format;
    context.vendor = vendor;
    context.options = options;
    context.stream = stream;
    context.result = reader as *mut *mut core::ffi::c_void;

    hr = foreach_component(
        WICMetadataReader as core::ffi::c_int as DWORD,
        Some(
            create_metadata_reader_from_container_iterator
                as unsafe extern "C" fn(*mut IUnknown, *mut iterator_context) -> iterator_result,
        ),
        &raw mut context,
    );

    if hr < 0 && !vendor.is_null() {
        context.vendor = core::ptr::null::<GUID>();
        hr = foreach_component(
            WICMetadataReader as core::ffi::c_int as DWORD,
            Some(
                create_metadata_reader_from_container_iterator
                    as unsafe extern "C" fn(*mut IUnknown, *mut iterator_context) -> iterator_result,
            ),
            &raw mut context,
        );
    }

    if hr < 0 {
        WARN!(
            "Failed to create a metadata reader instance, hr %#lx.\n",
            hr
        );
    }

    if (*reader).is_null() && options & WICMetadataCreationFailUnknown as core::ffi::c_int as DWORD == 0 {
        hr = create_unknown_metadata_reader(stream, options, reader);
    }

    return if !(*reader).is_null() {
        S_OK
    } else {
        WINCODEC_ERR_COMPONENTNOTFOUND
    };
}
unsafe extern "system" fn ComponentFactory_CreateMetadataWriter(
    iface: *mut IWICComponentFactory,
    format: REFGUID,
    vendor: *const GUID,
    options: DWORD,
    writer: *mut *mut IWICMetadataWriter,
) -> HRESULT {
    // FIXME("%p,%s,%s,%lx,%p: stub\n", iface, debugstr_guid(format), debugstr_guid(vendor), options, writer);
    E_NOTIMPL
}
unsafe extern "system" fn ComponentFactory_CreateMetadataWriterFromReader(
    iface: *mut IWICComponentFactory,
    reader: *mut IWICMetadataReader,
    vendor: *const GUID,
    writer: *mut *mut IWICMetadataWriter,
) -> HRESULT {
    // FIXME("%p,%p,%s,%p: stub\n", iface, reader, debugstr_guid(vendor), writer);
    E_NOTIMPL
}

unsafe extern "system" fn ComponentFactory_CreateQueryReaderFromBlockReader(
    iface: *mut IWICComponentFactory,
    block_reader: *mut IWICMetadataBlockReader,
    query_reader: *mut *mut IWICMetadataQueryReader,
) -> HRESULT {
    if block_reader.is_null() || query_reader.is_null() {
        return E_INVALIDARG;
    }

    return MetadataQueryReader_CreateInstance(block_reader, core::ptr::null_mut(), query_reader);
}

unsafe extern "system" fn ComponentFactory_CreateQueryWriterFromBlockWriter(
    iface: *mut IWICComponentFactory,
    block_writer: *mut IWICMetadataBlockWriter,
    query_writer: *mut *mut IWICMetadataQueryWriter,
) -> HRESULT {
    if block_writer.is_null() || query_writer.is_null() {
        return E_INVALIDARG;
    }

    return MetadataQueryWriter_CreateInstance(block_writer, core::ptr::null::<WCHAR>(), query_writer);
}
unsafe extern "system" fn ComponentFactory_CreateEncoderPropertyBag(
    iface: *mut IWICComponentFactory,
    options: *mut PROPBAG2,
    count: UINT,
    property: *mut *mut IPropertyBag2,
) -> HRESULT {
    if ((*__wine_dbch___default).flags as i32 & ((1i32) << __WINE_DBCL_TRACE as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: u32 = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl as i32,
            __dbch,
            b"dll/win32/windowscodecs/imgfactory.c\0"
                as *const u8 as *const i8,
            b"ComponentFactory_CreateEncoderPropertyBag\0" as *const u8 as *const i8,
            1564i32,
            b"(%p,%p,%u,%p)\n\0" as *const u8 as *const i8,
            iface,
            options,
            count,
            property,
        );
    }
    return CreatePropertyBag2(options, count, property);
}
#[no_mangle]
pub unsafe extern "C" fn ImagingFactory_CreateInstance(iid: *const IID, ppv: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut This: *mut ImagingFactory = core::ptr::null_mut();
    let mut ret: HRESULT;

    *ppv = core::ptr::null_mut();

    This = malloc(core::mem::size_of::<ImagingFactory>() as usize) as *mut ImagingFactory;
    if This.is_null() {
        return E_OUTOFMEMORY;
    }

    (*This).IWICImagingFactory2_iface.lpVtbl = core::ptr::addr_of!(ImagingFactory_Vtbl);
    (*This).IWICComponentFactory_iface.lpVtbl = core::ptr::addr_of!(ComponentFactory_Vtbl);
    (*This).ref_ = 1 as LONG;

    ret = IWICImagingFactory2_QueryInterface(core::ptr::addr_of_mut!((*This).IWICImagingFactory2_iface), iid, ppv);
    IWICImagingFactory2_Release(core::ptr::addr_of_mut!((*This).IWICImagingFactory2_iface));

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn WICCreateBitmapFromSectionEx(
    mut width: UINT,
    mut height: UINT,
    format: REFWICPixelFormatGUID,
    mut section: HANDLE,
    mut stride: UINT,
    mut offset: UINT,
    mut wicaccess: WICSectionAccessLevel,
    mut bitmap: *mut *mut IWICBitmap,
) -> HRESULT {
    let mut sysinfo: SYSTEM_INFO = core::mem::zeroed();
    let mut bpp: UINT = 0;
    let mut access: UINT = 0;
    let mut size: UINT = 0;
    let mut view_offset: UINT = 0;
    let mut view_size: UINT = 0;
    let mut view: *mut core::ffi::c_void = core::ptr::null_mut::<core::ffi::c_void>();
    let mut hr: HRESULT = 0;

    TRACE!(
        "%u,%u,%s,%p,%u,%u,%#x,%p\n",
        width,
        height,
        debugstr_guid(format as *const GUID),
        section,
        stride,
        offset,
        wicaccess as u32,
        bitmap
    );

    if width == 0 || height == 0 || section.is_null() || bitmap.is_null() {
        return E_INVALIDARG;
    }

    hr = get_pixelformat_bpp(format as *const GUID, &mut bpp as *mut UINT);
    if hr < 0 {
        return hr;
    }

    match wicaccess {
        WICSectionAccessLevelReadWrite => {
            access = FILE_MAP_READ | FILE_MAP_WRITE;
        }
        WICSectionAccessLevelRead => {
            access = FILE_MAP_READ;
        }
        _ => {
            FIXME!("unsupported access %#x\n", wicaccess as u32);
            return E_INVALIDARG;
        }
    }

    if stride == 0 {
        stride = bpp
            .wrapping_mul(width)
            .wrapping_add(31)
            .wrapping_div(32)
            .wrapping_mul(4);
    }
    size = stride.wrapping_mul(height);
    if size.wrapping_div(height) != stride {
        return E_INVALIDARG;
    }

    GetSystemInfo(&mut sysinfo as *mut SYSTEM_INFO);
    view_offset = offset.wrapping_sub(offset.wrapping_rem(sysinfo.dwAllocationGranularity));
    view_size = size.wrapping_add(offset.wrapping_sub(view_offset));

    view = MapViewOfFile(
        section,
        access as DWORD,
        0 as DWORD,
        view_offset as DWORD,
        view_size as SIZE_T,
    ) as *mut core::ffi::c_void;
    if view.is_null() {
        return HRESULT_FROM_WIN32!(GetLastError());
    }

    offset = offset.wrapping_sub(view_offset);
    hr = BitmapImpl_Create(
        width,
        height,
        stride,
        0,
        view,
        offset,
        format,
        WICBitmapCacheOnLoad,
        bitmap,
    );
    if hr < 0 {
        UnmapViewOfFile(view as LPCVOID);
    }
    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn WICCreateBitmapFromSection(
    width: UINT,
    height: UINT,
    format: REFWICPixelFormatGUID,
    section: HANDLE,
    stride: UINT,
    offset: UINT,
    bitmap: *mut *mut IWICBitmap,
) -> HRESULT {
    WINE_TRACE!("%u,%u,%s,%p,%u,%u,%p\n", width, height, debugstr_guid(format as *const GUID), section, stride, offset, bitmap);
    return WICCreateBitmapFromSectionEx(
        width,
        height,
        format,
        section,
        stride,
        offset,
        WICSectionAccessLevelRead,
        bitmap,
    );
}

// COM vtable tables — generated from imgfactory.c by vtbl_gen.py
/// imgfactory.c:1032 `static const IWICImagingFactory2Vtbl ImagingFactory_Vtbl`  (slot order: rust:types_amd64.rs)
pub static ImagingFactory_Vtbl: IWICImagingFactory2Vtbl = IWICImagingFactory2Vtbl {
    QueryInterface: Some(ImagingFactory_QueryInterface),
    AddRef: Some(ImagingFactory_AddRef),
    Release: Some(ImagingFactory_Release),
    CreateDecoderFromFilename: Some(ImagingFactory_CreateDecoderFromFilename),
    CreateDecoderFromStream: Some(ImagingFactory_CreateDecoderFromStream),
    CreateDecoderFromFileHandle: Some(ImagingFactory_CreateDecoderFromFileHandle),
    CreateComponentInfo: Some(ImagingFactory_CreateComponentInfo),
    CreateDecoder: Some(ImagingFactory_CreateDecoder),
    CreateEncoder: Some(ImagingFactory_CreateEncoder),
    CreatePalette: Some(ImagingFactory_CreatePalette),
    CreateFormatConverter: Some(ImagingFactory_CreateFormatConverter),
    CreateBitmapScaler: Some(ImagingFactory_CreateBitmapScaler),
    CreateBitmapClipper: Some(ImagingFactory_CreateBitmapClipper),
    CreateBitmapFlipRotator: Some(ImagingFactory_CreateBitmapFlipRotator),
    CreateStream: Some(ImagingFactory_CreateStream),
    CreateColorContext: Some(ImagingFactory_CreateColorContext),
    CreateColorTransformer: Some(ImagingFactory_CreateColorTransformer),
    CreateBitmap: Some(ImagingFactory_CreateBitmap),
    CreateBitmapFromSource: Some(ImagingFactory_CreateBitmapFromSource),
    CreateBitmapFromSourceRect: Some(ImagingFactory_CreateBitmapFromSourceRect),
    CreateBitmapFromMemory: Some(ImagingFactory_CreateBitmapFromMemory),
    CreateBitmapFromHBITMAP: Some(ImagingFactory_CreateBitmapFromHBITMAP),
    CreateBitmapFromHICON: Some(ImagingFactory_CreateBitmapFromHICON),
    CreateComponentEnumerator: Some(ImagingFactory_CreateComponentEnumerator),
    CreateFastMetadataEncoderFromDecoder: Some(ImagingFactory_CreateFastMetadataEncoderFromDecoder),
    CreateFastMetadataEncoderFromFrameDecode: Some(ImagingFactory_CreateFastMetadataEncoderFromFrameDecode),
    CreateQueryWriter: Some(ImagingFactory_CreateQueryWriter),
    CreateQueryWriterFromReader: Some(ImagingFactory_CreateQueryWriterFromReader),
};

/// imgfactory.c:1568 `static const IWICComponentFactoryVtbl ComponentFactory_Vtbl`  (slot order: rust:types_amd64.rs)
pub static ComponentFactory_Vtbl: IWICComponentFactoryVtbl = IWICComponentFactoryVtbl {
    QueryInterface: Some(ComponentFactory_QueryInterface),
    AddRef: Some(ComponentFactory_AddRef),
    Release: Some(ComponentFactory_Release),
    CreateDecoderFromFilename: Some(ComponentFactory_CreateDecoderFromFilename),
    CreateDecoderFromStream: Some(ComponentFactory_CreateDecoderFromStream),
    CreateDecoderFromFileHandle: Some(ComponentFactory_CreateDecoderFromFileHandle),
    CreateComponentInfo: Some(ComponentFactory_CreateComponentInfo),
    CreateDecoder: Some(ComponentFactory_CreateDecoder),
    CreateEncoder: Some(ComponentFactory_CreateEncoder),
    CreatePalette: Some(ComponentFactory_CreatePalette),
    CreateFormatConverter: Some(ComponentFactory_CreateFormatConverter),
    CreateBitmapScaler: Some(ComponentFactory_CreateBitmapScaler),
    CreateBitmapClipper: Some(ComponentFactory_CreateBitmapClipper),
    CreateBitmapFlipRotator: Some(ComponentFactory_CreateBitmapFlipRotator),
    CreateStream: Some(ComponentFactory_CreateStream),
    CreateColorContext: Some(ComponentFactory_CreateColorContext),
    CreateColorTransformer: Some(ComponentFactory_CreateColorTransformer),
    CreateBitmap: Some(ComponentFactory_CreateBitmap),
    CreateBitmapFromSource: Some(ComponentFactory_CreateBitmapFromSource),
    CreateBitmapFromSourceRect: Some(ComponentFactory_CreateBitmapFromSourceRect),
    CreateBitmapFromMemory: Some(ComponentFactory_CreateBitmapFromMemory),
    CreateBitmapFromHBITMAP: Some(ComponentFactory_CreateBitmapFromHBITMAP),
    CreateBitmapFromHICON: Some(ComponentFactory_CreateBitmapFromHICON),
    CreateComponentEnumerator: Some(ComponentFactory_CreateComponentEnumerator),
    CreateFastMetadataEncoderFromDecoder: Some(ComponentFactory_CreateFastMetadataEncoderFromDecoder),
    CreateFastMetadataEncoderFromFrameDecode: Some(ComponentFactory_CreateFastMetadataEncoderFromFrameDecode),
    CreateQueryWriter: Some(ComponentFactory_CreateQueryWriter),
    CreateQueryWriterFromReader: Some(ComponentFactory_CreateQueryWriterFromReader),
    CreateMetadataReader: Some(ComponentFactory_CreateMetadataReader),
    CreateMetadataReaderFromContainer: Some(ComponentFactory_CreateMetadataReaderFromContainer),
    CreateMetadataWriter: Some(ComponentFactory_CreateMetadataWriter),
    CreateMetadataWriterFromReader: Some(ComponentFactory_CreateMetadataWriterFromReader),
    CreateQueryReaderFromBlockReader: Some(ComponentFactory_CreateQueryReaderFromBlockReader),
    CreateQueryWriterFromBlockWriter: Some(ComponentFactory_CreateQueryWriterFromBlockWriter),
    CreateEncoderPropertyBag: Some(ComponentFactory_CreateEncoderPropertyBag),
};
