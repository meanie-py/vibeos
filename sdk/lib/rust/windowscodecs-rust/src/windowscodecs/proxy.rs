use crate::windowscodecs::imgfactory::ImagingFactory_CreateInstance;
use crate::windowscodecs::info::WICConvertBitmapSource;
use crate::windowscodecs::converter::pixelformat;
use crate::prelude::*;
use core::ffi::c_void;

#[no_mangle]
pub unsafe extern "system" fn IPropertyBag2_Write_Proxy(
    iface: *mut IPropertyBag2,
    cProperties: ULONG,
    ppropbag: *mut PROPBAG2,
    pvarValue: *mut VARIANT,
) -> HRESULT {
    IPropertyBag2_Write(iface, cProperties, ppropbag, pvarValue)
}

#[no_mangle]
pub unsafe extern "system" fn IWICBitmapClipper_Initialize_Proxy_W(
    iface: *mut IWICBitmapClipper,
    pISource: *mut IWICBitmapSource,
    prc: *const WICRect,
) -> HRESULT {
    IWICBitmapClipper_Initialize(iface, pISource, prc)
}

#[no_mangle]
pub unsafe extern "system" fn IWICBitmapCodecInfo_GetContainerFormat_Proxy_W(
    iface: *mut IWICBitmapCodecInfo,
    pguidContainerFormat: *mut GUID,
) -> HRESULT {
    IWICBitmapCodecInfo_GetContainerFormat(iface, pguidContainerFormat)
}

#[no_mangle]
pub unsafe extern "system" fn IWICBitmapCodecInfo_GetDeviceManufacturer_Proxy_W(
    iface: *mut IWICBitmapCodecInfo,
    cchDeviceManufacturer: UINT,
    wzDeviceManufacturer: *mut WCHAR,
    pcchActual: *mut UINT,
) -> HRESULT {
    IWICBitmapCodecInfo_GetDeviceManufacturer(iface, cchDeviceManufacturer, wzDeviceManufacturer, pcchActual)
}

#[no_mangle]
pub unsafe extern "system" fn IWICBitmapCodecInfo_GetDeviceModels_Proxy_W(
    iface: *mut IWICBitmapCodecInfo,
    cchDeviceModels: UINT,
    wzDeviceModels: *mut WCHAR,
    pcchActual: *mut UINT,
) -> HRESULT {
    IWICBitmapCodecInfo_GetDeviceModels(iface, cchDeviceModels, wzDeviceModels, pcchActual)
}

#[no_mangle]
pub unsafe extern "system" fn IWICBitmapCodecInfo_GetMimeTypes_Proxy_W(
    iface: *mut IWICBitmapCodecInfo,
    cchMimeTypes: UINT,
    wzMimeTypes: *mut WCHAR,
    pcchActual: *mut UINT,
) -> HRESULT {
    IWICBitmapCodecInfo_GetMimeTypes(iface, cchMimeTypes, wzMimeTypes, pcchActual)
}

#[no_mangle]
pub unsafe extern "system" fn IWICBitmapCodecInfo_GetFileExtensions_Proxy_W(
    iface: *mut IWICBitmapCodecInfo,
    cchFileExtensions: UINT,
    wzFileExtensions: *mut WCHAR,
    pcchActual: *mut UINT,
) -> HRESULT {
    IWICBitmapCodecInfo_GetFileExtensions(iface, cchFileExtensions, wzFileExtensions, pcchActual)
}

#[no_mangle]
pub unsafe extern "system" fn IWICBitmapCodecInfo_DoesSupportAnimation_Proxy_W(
    iface: *mut IWICBitmapCodecInfo,
    pfSupportAnimation: *mut BOOL,
) -> HRESULT {
    IWICBitmapCodecInfo_DoesSupportAnimation(iface, pfSupportAnimation)
}

#[no_mangle]
pub unsafe extern "system" fn IWICBitmapCodecInfo_DoesSupportLossless_Proxy_W(
    iface: *mut IWICBitmapCodecInfo,
    pfSupportLossless: *mut BOOL,
) -> HRESULT {
    IWICBitmapCodecInfo_DoesSupportLossless(iface, pfSupportLossless)
}

#[no_mangle]
pub unsafe extern "system" fn IWICBitmapCodecInfo_DoesSupportMultiframe_Proxy_W(
    iface: *mut IWICBitmapCodecInfo,
    pfSupportMultiframe: *mut BOOL,
) -> HRESULT {
    IWICBitmapCodecInfo_DoesSupportMultiframe(iface, pfSupportMultiframe)
}

#[no_mangle]
pub unsafe extern "system" fn IWICBitmapDecoder_GetDecoderInfo_Proxy_W(
    iface: *mut IWICBitmapDecoder,
    ppIDecoderInfo: *mut *mut IWICBitmapDecoderInfo,
) -> HRESULT {
    IWICBitmapDecoder_GetDecoderInfo(iface, ppIDecoderInfo)
}

#[no_mangle]
pub unsafe extern "system" fn IWICBitmapDecoder_CopyPalette_Proxy_W(
    iface: *mut IWICBitmapDecoder,
    pIPalette: *mut IWICPalette,
) -> HRESULT {
    IWICBitmapDecoder_CopyPalette(iface, pIPalette)
}

#[no_mangle]
pub unsafe extern "system" fn IWICBitmapDecoder_GetMetadataQueryReader_Proxy_W(
    iface: *mut IWICBitmapDecoder,
    ppIMetadataQueryReader: *mut *mut IWICMetadataQueryReader,
) -> HRESULT {
    IWICBitmapDecoder_GetMetadataQueryReader(iface, ppIMetadataQueryReader)
}

#[no_mangle]
pub unsafe extern "system" fn IWICBitmapDecoder_GetPreview_Proxy_W(
    iface: *mut IWICBitmapDecoder,
    ppIBitmapSource: *mut *mut IWICBitmapSource,
) -> HRESULT {
    IWICBitmapDecoder_GetPreview(iface, ppIBitmapSource)
}

#[no_mangle]
pub unsafe extern "system" fn IWICBitmapDecoder_GetColorContexts_Proxy_W(
    iface: *mut IWICBitmapDecoder,
    cCount: UINT,
    ppIColorContexts: *mut *mut IWICColorContext,
    pcActualCount: *mut UINT,
) -> HRESULT {
    IWICBitmapDecoder_GetColorContexts(iface, cCount, ppIColorContexts, pcActualCount)
}

#[no_mangle]
pub unsafe extern "system" fn IWICBitmapDecoder_GetThumbnail_Proxy_W(
    iface: *mut IWICBitmapDecoder,
    ppIThumbnail: *mut *mut IWICBitmapSource,
) -> HRESULT {
    IWICBitmapDecoder_GetThumbnail(iface, ppIThumbnail)
}

#[no_mangle]
pub unsafe extern "system" fn IWICBitmapDecoder_GetFrameCount_Proxy_W(
    iface: *mut IWICBitmapDecoder,
    pCount: *mut UINT,
) -> HRESULT {
    IWICBitmapDecoder_GetFrameCount(iface, pCount)
}

#[no_mangle]
pub unsafe extern "system" fn IWICBitmapDecoder_GetFrame_Proxy_W(
    iface: *mut IWICBitmapDecoder,
    index: UINT,
    ppIBitmapFrame: *mut *mut IWICBitmapFrameDecode,
) -> HRESULT {
    IWICBitmapDecoder_GetFrame(iface, index, ppIBitmapFrame)
}

#[no_mangle]
pub unsafe extern "system" fn IWICBitmapEncoder_Initialize_Proxy_W(
    iface: *mut IWICBitmapEncoder,
    pIStream: *mut IStream,
    cacheOption: WICBitmapEncoderCacheOption,
) -> HRESULT {
    IWICBitmapEncoder_Initialize(iface, pIStream, cacheOption)
}

#[no_mangle]
pub unsafe extern "system" fn IWICBitmapEncoder_GetEncoderInfo_Proxy_W(
    iface: *mut IWICBitmapEncoder,
    ppIEncoderInfo: *mut *mut IWICBitmapEncoderInfo,
) -> HRESULT {
    IWICBitmapEncoder_GetEncoderInfo(iface, ppIEncoderInfo)
}

#[no_mangle]
pub unsafe extern "system" fn IWICBitmapEncoder_SetPalette_Proxy_W(
    iface: *mut IWICBitmapEncoder,
    pIPalette: *mut IWICPalette,
) -> HRESULT {
    IWICBitmapEncoder_SetPalette(iface, pIPalette)
}

#[no_mangle]
pub unsafe extern "system" fn IWICBitmapEncoder_SetThumbnail_Proxy_W(
    iface: *mut IWICBitmapEncoder,
    pIThumbnail: *mut IWICBitmapSource,
) -> HRESULT {
    IWICBitmapEncoder_SetThumbnail(iface, pIThumbnail)
}

#[no_mangle]
pub unsafe extern "system" fn IWICBitmapEncoder_CreateNewFrame_Proxy_W(
    iface: *mut IWICBitmapEncoder,
    ppIFrameEncode: *mut *mut IWICBitmapFrameEncode,
    ppIEncoderOptions: *mut *mut IPropertyBag2,
) -> HRESULT {
    IWICBitmapEncoder_CreateNewFrame(iface, ppIFrameEncode, ppIEncoderOptions)
}

#[no_mangle]
pub unsafe extern "system" fn IWICBitmapEncoder_Commit_Proxy_W(
    iface: *mut IWICBitmapEncoder,
) -> HRESULT {
    IWICBitmapEncoder_Commit(iface)
}

#[no_mangle]
pub unsafe extern "system" fn IWICBitmapEncoder_GetMetadataQueryWriter_Proxy_W(
    iface: *mut IWICBitmapEncoder,
    ppIMetadataQueryWriter: *mut *mut IWICMetadataQueryWriter,
) -> HRESULT {
    IWICBitmapEncoder_GetMetadataQueryWriter(iface, ppIMetadataQueryWriter)
}

#[no_mangle]
pub unsafe extern "system" fn IWICBitmapFlipRotator_Initialize_Proxy_W(
    iface: *mut IWICBitmapFlipRotator,
    pISource: *mut IWICBitmapSource,
    options: WICBitmapTransformOptions,
) -> HRESULT {
    IWICBitmapFlipRotator_Initialize(iface, pISource, options)
}

#[no_mangle]
pub unsafe extern "system" fn IWICBitmapFrameEncode_Initialize_Proxy_W(
    iface: *mut IWICBitmapFrameEncode,
    pIEncoderOptions: *mut IPropertyBag2,
) -> HRESULT {
    IWICBitmapFrameEncode_Initialize(iface, pIEncoderOptions)
}

#[no_mangle]
pub unsafe extern "system" fn IWICBitmapFrameEncode_SetSize_Proxy_W(
    iface: *mut IWICBitmapFrameEncode,
    uiWidth: UINT,
    uiHeight: UINT,
) -> HRESULT {
    IWICBitmapFrameEncode_SetSize(iface, uiWidth, uiHeight)
}

#[no_mangle]
pub unsafe extern "system" fn IWICBitmapFrameEncode_SetResolution_Proxy_W(
    iface: *mut IWICBitmapFrameEncode,
    dpiX: f64,
    dpiY: f64,
) -> HRESULT {
    IWICBitmapFrameEncode_SetResolution(iface, dpiX, dpiY)
}

#[no_mangle]
pub unsafe extern "system" fn IWICBitmapFrameEncode_SetColorContexts_Proxy_W(
    iface: *mut IWICBitmapFrameEncode,
    cCount: UINT,
    ppIColorContext: *mut *mut IWICColorContext,
) -> HRESULT {
    IWICBitmapFrameEncode_SetColorContexts(iface, cCount, ppIColorContext)
}

#[no_mangle]
pub unsafe extern "system" fn IWICBitmapFrameEncode_SetThumbnail_Proxy_W(
    iface: *mut IWICBitmapFrameEncode,
    pIThumbnail: *mut IWICBitmapSource,
) -> HRESULT {
    IWICBitmapFrameEncode_SetThumbnail(iface, pIThumbnail)
}

#[no_mangle]
pub unsafe extern "system" fn IWICBitmapFrameEncode_WriteSource_Proxy_W(
    iface: *mut IWICBitmapFrameEncode,
    pIBitmapSource: *mut IWICBitmapSource,
    mut prc: *mut WICRect,
) -> HRESULT {
    if !prc.is_null() && ((*prc).Width <= 0 || (*prc).Height <= 0) {
        prc = core::ptr::null_mut();
    }

    return IWICBitmapFrameEncode_WriteSource(iface, pIBitmapSource, prc);
}

#[no_mangle]
pub unsafe extern "system" fn IWICBitmapFrameEncode_Commit_Proxy_W(
    iface: *mut IWICBitmapFrameEncode,
) -> HRESULT {
    IWICBitmapFrameEncode_Commit(iface)
}

#[no_mangle]
pub unsafe extern "system" fn IWICBitmapFrameEncode_GetMetadataQueryWriter_Proxy_W(
    iface: *mut IWICBitmapFrameEncode,
    ppIMetadataQueryWriter: *mut *mut IWICMetadataQueryWriter,
) -> HRESULT {
    IWICBitmapFrameEncode_GetMetadataQueryWriter(iface, ppIMetadataQueryWriter)
}

#[no_mangle]
pub unsafe extern "system" fn IWICBitmapLock_GetDataPointer_Proxy_W(
    iface: *mut IWICBitmapLock,
    pcbBufferSize: *mut UINT,
    ppbData: *mut *mut BYTE,
) -> HRESULT {
    IWICBitmapLock_GetDataPointer(iface, pcbBufferSize, ppbData)
}

#[no_mangle]
pub unsafe extern "system" fn IWICBitmapLock_GetStride_Proxy_W(
    iface: *mut IWICBitmapLock,
    pcbStride: *mut UINT,
) -> HRESULT {
    IWICBitmapLock_GetStride(iface, pcbStride)
}

#[no_mangle]
pub unsafe extern "system" fn IWICBitmapScaler_Initialize_Proxy_W(
    iface: *mut IWICBitmapScaler,
    pISource: *mut IWICBitmapSource,
    uiWidth: UINT,
    uiHeight: UINT,
    mode: WICBitmapInterpolationMode,
) -> HRESULT {
    IWICBitmapScaler_Initialize(iface, pISource, uiWidth, uiHeight, mode)
}

#[no_mangle]
pub unsafe extern "system" fn IWICBitmapSource_GetSize_Proxy_W(
    iface: *mut IWICBitmapSource,
    puiWidth: *mut UINT,
    puiHeight: *mut UINT,
) -> HRESULT {
    IWICBitmapSource_GetSize(iface, puiWidth, puiHeight)
}

#[no_mangle]
pub unsafe extern "system" fn IWICBitmapSource_GetPixelFormat_Proxy_W(
    iface: *mut IWICBitmapSource,
    pPixelFormat: *mut WICPixelFormatGUID,
) -> HRESULT {
    IWICBitmapSource_GetPixelFormat(iface, pPixelFormat)
}

#[no_mangle]
pub unsafe extern "system" fn IWICBitmapSource_GetResolution_Proxy_W(
    iface: *mut IWICBitmapSource,
    pDpiX: *mut f64,
    pDpiY: *mut f64,
) -> HRESULT {
    IWICBitmapSource_GetResolution(iface, pDpiX, pDpiY)
}

#[no_mangle]
pub unsafe extern "system" fn IWICBitmapSource_CopyPalette_Proxy_W(
    iface: *mut IWICBitmapSource,
    pIPalette: *mut IWICPalette,
) -> HRESULT {
    IWICBitmapSource_CopyPalette(iface, pIPalette)
}

#[no_mangle]
pub unsafe extern "system" fn IWICBitmapSource_CopyPixels_Proxy_W(
    iface: *mut IWICBitmapSource,
    prc: *const WICRect,
    cbStride: UINT,
    cbBufferSize: UINT,
    pbBuffer: *mut BYTE,
) -> HRESULT {
    IWICBitmapSource_CopyPixels(iface, prc, cbStride, cbBufferSize, pbBuffer)
}

#[no_mangle]
pub unsafe extern "system" fn IWICBitmap_Lock_Proxy_W(
    iface: *mut IWICBitmap,
    prcLock: *const WICRect,
    flags: DWORD,
    ppILock: *mut *mut IWICBitmapLock,
) -> HRESULT {
    IWICBitmap_Lock(iface, prcLock, flags, ppILock)
}

#[no_mangle]
pub unsafe extern "system" fn IWICBitmap_SetPalette_Proxy_W(
    iface: *mut IWICBitmap,
    pIPalette: *mut IWICPalette,
) -> HRESULT {
    IWICBitmap_SetPalette(iface, pIPalette)
}

#[no_mangle]
pub unsafe extern "system" fn IWICBitmap_SetResolution_Proxy_W(
    iface: *mut IWICBitmap,
    dpiX: f64,
    dpiY: f64,
) -> HRESULT {
    IWICBitmap_SetResolution(iface, dpiX, dpiY)
}

#[no_mangle]
pub unsafe extern "system" fn IWICColorContext_InitializeFromMemory_Proxy_W(
    iface: *mut IWICColorContext,
    pbBuffer: *const BYTE,
    cbBufferSize: UINT,
) -> HRESULT {
    IWICColorContext_InitializeFromMemory(iface, pbBuffer, cbBufferSize)
}

#[no_mangle]
pub unsafe extern "system" fn IWICComponentFactory_CreateMetadataWriterFromReader_Proxy_W(
    iface: *mut IWICComponentFactory,
    pIReader: *mut IWICMetadataReader,
    pguidVendor: *const GUID,
    ppIWriter: *mut *mut IWICMetadataWriter,
) -> HRESULT {
    IWICComponentFactory_CreateMetadataWriterFromReader(iface, pIReader, pguidVendor, ppIWriter)
}

#[no_mangle]
pub unsafe extern "system" fn IWICComponentFactory_CreateQueryWriterFromBlockWriter_Proxy_W(
    iface: *mut IWICComponentFactory,
    pIBlockWriter: *mut IWICMetadataBlockWriter,
    ppIQueryWriter: *mut *mut IWICMetadataQueryWriter,
) -> HRESULT {
    IWICComponentFactory_CreateQueryWriterFromBlockWriter(iface, pIBlockWriter, ppIQueryWriter)
}

#[no_mangle]
pub unsafe extern "system" fn IWICComponentInfo_GetCLSID_Proxy_W(
    iface: *mut IWICComponentInfo,
    pclsid: *mut CLSID,
) -> HRESULT {
    IWICComponentInfo_GetCLSID(iface, pclsid)
}

#[no_mangle]
pub unsafe extern "system" fn IWICComponentInfo_GetAuthor_Proxy_W(
    iface: *mut IWICComponentInfo,
    cchAuthor: UINT,
    wzAuthor: *mut WCHAR,
    pcchActual: *mut UINT,
) -> HRESULT {
    IWICComponentInfo_GetAuthor(iface, cchAuthor, wzAuthor, pcchActual)
}

#[no_mangle]
pub unsafe extern "system" fn IWICComponentInfo_GetVersion_Proxy_W(
    iface: *mut IWICComponentInfo,
    cchVersion: UINT,
    wzVersion: *mut WCHAR,
    pcchActual: *mut UINT,
) -> HRESULT {
    IWICComponentInfo_GetVersion(iface, cchVersion, wzVersion, pcchActual)
}

#[no_mangle]
pub unsafe extern "system" fn IWICComponentInfo_GetSpecVersion_Proxy_W(
    iface: *mut IWICComponentInfo,
    cchSpecVersion: UINT,
    wzSpecVersion: *mut WCHAR,
    pcchActual: *mut UINT,
) -> HRESULT {
    IWICComponentInfo_GetSpecVersion(iface, cchSpecVersion, wzSpecVersion, pcchActual)
}

#[no_mangle]
pub unsafe extern "system" fn IWICComponentInfo_GetFriendlyName_Proxy_W(
    iface: *mut IWICComponentInfo,
    cchFriendlyName: UINT,
    wzFriendlyName: *mut WCHAR,
    pcchActual: *mut UINT,
) -> HRESULT {
    IWICComponentInfo_GetFriendlyName(iface, cchFriendlyName, wzFriendlyName, pcchActual)
}

#[no_mangle]
pub unsafe extern "system" fn IWICFastMetadataEncoder_Commit_Proxy_W(
    iface: *mut IWICFastMetadataEncoder,
) -> HRESULT {
    IWICFastMetadataEncoder_Commit(iface)
}

#[no_mangle]
pub unsafe extern "system" fn IWICFastMetadataEncoder_GetMetadataQueryWriter_Proxy_W(
    iface: *mut IWICFastMetadataEncoder,
    ppIMetadataQueryWriter: *mut *mut IWICMetadataQueryWriter,
) -> HRESULT {
    IWICFastMetadataEncoder_GetMetadataQueryWriter(iface, ppIMetadataQueryWriter)
}

#[no_mangle]
pub unsafe extern "system" fn IWICBitmapFrameDecode_GetMetadataQueryReader_Proxy_W(
    iface: *mut IWICBitmapFrameDecode,
    ppIMetadataQueryReader: *mut *mut IWICMetadataQueryReader,
) -> HRESULT {
    IWICBitmapFrameDecode_GetMetadataQueryReader(iface, ppIMetadataQueryReader)
}

#[no_mangle]
pub unsafe extern "system" fn IWICBitmapFrameDecode_GetColorContexts_Proxy_W(
    iface: *mut IWICBitmapFrameDecode,
    cCount: UINT,
    ppIColorContexts: *mut *mut IWICColorContext,
    pcActualCount: *mut UINT,
) -> HRESULT {
    IWICBitmapFrameDecode_GetColorContexts(iface, cCount, ppIColorContexts, pcActualCount)
}

#[no_mangle]
pub unsafe extern "system" fn IWICBitmapFrameDecode_GetThumbnail_Proxy_W(
    iface: *mut IWICBitmapFrameDecode,
    ppIThumbnail: *mut *mut IWICBitmapSource,
) -> HRESULT {
    IWICBitmapFrameDecode_GetThumbnail(iface, ppIThumbnail)
}

#[no_mangle]
pub unsafe extern "system" fn IWICFormatConverter_Initialize_Proxy_W(
    iface: *mut IWICFormatConverter,
    pISource: *mut IWICBitmapSource,
    dstFormat: REFWICPixelFormatGUID,
    dither: WICBitmapDitherType,
    pIPalette: *mut IWICPalette,
    alphaThresholdPercent: f64,
    paletteTranslate: WICBitmapPaletteType,
) -> HRESULT {
    IWICFormatConverter_Initialize(iface, pISource, dstFormat, dither, pIPalette, alphaThresholdPercent, paletteTranslate)
}

#[no_mangle]
pub unsafe extern "system" fn IWICImagingFactory_CreateBitmapClipper_Proxy_W(
    pFactory: *mut IWICImagingFactory,
    ppIBitmapClipper: *mut *mut IWICBitmapClipper,
) -> HRESULT {
    IWICImagingFactory_CreateBitmapClipper(pFactory, ppIBitmapClipper)
}

#[no_mangle]
pub unsafe extern "system" fn IWICImagingFactory_CreateBitmapFlipRotator_Proxy_W(
    pFactory: *mut IWICImagingFactory,
    ppIBitmapFlipRotator: *mut *mut IWICBitmapFlipRotator,
) -> HRESULT {
    IWICImagingFactory_CreateBitmapFlipRotator(pFactory, ppIBitmapFlipRotator)
}

#[no_mangle]
pub unsafe extern "system" fn IWICImagingFactory_CreateBitmapFromHBITMAP_Proxy_W(
    pFactory: *mut IWICImagingFactory,
    hBitmap: HBITMAP,
    hPalette: HPALETTE,
    options: WICBitmapAlphaChannelOption,
    ppIBitmap: *mut *mut IWICBitmap,
) -> HRESULT {
    IWICImagingFactory_CreateBitmapFromHBITMAP(pFactory, hBitmap, hPalette, options, ppIBitmap)
}

#[no_mangle]
pub unsafe extern "system" fn IWICImagingFactory_CreateBitmapFromHICON_Proxy_W(
    pFactory: *mut IWICImagingFactory,
    hIcon: HICON,
    ppIBitmap: *mut *mut IWICBitmap,
) -> HRESULT {
    IWICImagingFactory_CreateBitmapFromHICON(pFactory, hIcon, ppIBitmap)
}

#[no_mangle]
pub unsafe extern "system" fn IWICImagingFactory_CreateBitmapFromMemory_Proxy_W(
    pFactory: *mut IWICImagingFactory,
    uiWidth: UINT,
    uiHeight: UINT,
    pixelFormat: REFWICPixelFormatGUID,
    cbStride: UINT,
    cbBufferSize: UINT,
    pbBuffer: *mut BYTE,
    ppIBitmap: *mut *mut IWICBitmap,
) -> HRESULT {
    IWICImagingFactory_CreateBitmapFromMemory(pFactory, uiWidth, uiHeight, pixelFormat, cbStride, cbBufferSize, pbBuffer, ppIBitmap)
}

#[no_mangle]
pub unsafe extern "system" fn IWICImagingFactory_CreateBitmapFromSource_Proxy_W(
    pFactory: *mut IWICImagingFactory,
    piBitmapSource: *mut IWICBitmapSource,
    option: WICBitmapCreateCacheOption,
    ppIBitmap: *mut *mut IWICBitmap,
) -> HRESULT {
    IWICImagingFactory_CreateBitmapFromSource(pFactory, piBitmapSource, option, ppIBitmap)
}

#[no_mangle]
pub unsafe extern "system" fn IWICImagingFactory_CreateBitmapScaler_Proxy_W(
    pFactory: *mut IWICImagingFactory,
    ppIBitmapScaler: *mut *mut IWICBitmapScaler,
) -> HRESULT {
    IWICImagingFactory_CreateBitmapScaler(pFactory, ppIBitmapScaler)
}

#[no_mangle]
pub unsafe extern "system" fn IWICImagingFactory_CreateBitmap_Proxy_W(
    pFactory: *mut IWICImagingFactory,
    uiWidth: UINT,
    uiHeight: UINT,
    pixelFormat: REFWICPixelFormatGUID,
    option: WICBitmapCreateCacheOption,
    ppIBitmap: *mut *mut IWICBitmap,
) -> HRESULT {
    IWICImagingFactory_CreateBitmap(pFactory, uiWidth, uiHeight, pixelFormat, option, ppIBitmap)
}

#[no_mangle]
pub unsafe extern "system" fn IWICImagingFactory_CreateComponentInfo_Proxy_W(
    pFactory: *mut IWICImagingFactory,
    clsidComponent: REFCLSID,
    ppIInfo: *mut *mut IWICComponentInfo,
) -> HRESULT {
    IWICImagingFactory_CreateComponentInfo(pFactory, clsidComponent, ppIInfo)
}

#[no_mangle]
pub unsafe extern "system" fn IWICImagingFactory_CreateDecoderFromFileHandle_Proxy_W(
    pFactory: *mut IWICImagingFactory,
    hFile: ULONG_PTR,
    pguidVendor: *const GUID,
    metadataOptions: WICDecodeOptions,
    ppIDecoder: *mut *mut IWICBitmapDecoder,
) -> HRESULT {
    IWICImagingFactory_CreateDecoderFromFileHandle(pFactory, hFile, pguidVendor, metadataOptions, ppIDecoder)
}

#[no_mangle]
pub unsafe extern "system" fn IWICImagingFactory_CreateDecoderFromFilename_Proxy_W(
    pFactory: *mut IWICImagingFactory,
    wzFilename: LPCWSTR,
    pguidVendor: *const GUID,
    dwDesiredAccess: DWORD,
    metadataOptions: WICDecodeOptions,
    ppIDecoder: *mut *mut IWICBitmapDecoder,
) -> HRESULT {
    IWICImagingFactory_CreateDecoderFromFilename(pFactory, wzFilename, pguidVendor, dwDesiredAccess, metadataOptions, ppIDecoder)
}

#[no_mangle]
pub unsafe extern "system" fn IWICImagingFactory_CreateDecoderFromStream_Proxy_W(
    pFactory: *mut IWICImagingFactory,
    pIStream: *mut IStream,
    pguidVendor: *const GUID,
    metadataOptions: WICDecodeOptions,
    ppIDecoder: *mut *mut IWICBitmapDecoder,
) -> HRESULT {
    IWICImagingFactory_CreateDecoderFromStream(pFactory, pIStream, pguidVendor, metadataOptions, ppIDecoder)
}

#[no_mangle]
pub unsafe extern "system" fn IWICImagingFactory_CreateEncoder_Proxy_W(
    pFactory: *mut IWICImagingFactory,
    guidContainerFormat: REFGUID,
    pguidVendor: *const GUID,
    ppIEncoder: *mut *mut IWICBitmapEncoder,
) -> HRESULT {
    IWICImagingFactory_CreateEncoder(pFactory, guidContainerFormat, pguidVendor, ppIEncoder)
}

#[no_mangle]
pub unsafe extern "system" fn IWICImagingFactory_CreateFastMetadataEncoderFromDecoder_Proxy_W(
    pFactory: *mut IWICImagingFactory,
    pIDecoder: *mut IWICBitmapDecoder,
    ppIFastEncoder: *mut *mut IWICFastMetadataEncoder,
) -> HRESULT {
    IWICImagingFactory_CreateFastMetadataEncoderFromDecoder(pFactory, pIDecoder, ppIFastEncoder)
}

#[no_mangle]
pub unsafe extern "system" fn IWICImagingFactory_CreateFastMetadataEncoderFromFrameDecode_Proxy_W(
    pFactory: *mut IWICImagingFactory,
    pIFrameDecoder: *mut IWICBitmapFrameDecode,
    ppIFastEncoder: *mut *mut IWICFastMetadataEncoder,
) -> HRESULT {
    IWICImagingFactory_CreateFastMetadataEncoderFromFrameDecode(pFactory, pIFrameDecoder, ppIFastEncoder)
}

#[no_mangle]
pub unsafe extern "system" fn IWICImagingFactory_CreateFormatConverter_Proxy_W(
    pFactory: *mut IWICImagingFactory,
    ppIFormatConverter: *mut *mut IWICFormatConverter,
) -> HRESULT {
    IWICImagingFactory_CreateFormatConverter(pFactory, ppIFormatConverter)
}

#[no_mangle]
pub unsafe extern "system" fn IWICImagingFactory_CreatePalette_Proxy_W(
    pFactory: *mut IWICImagingFactory,
    ppIPalette: *mut *mut IWICPalette,
) -> HRESULT {
    IWICImagingFactory_CreatePalette(pFactory, ppIPalette)
}

#[no_mangle]
pub unsafe extern "system" fn IWICImagingFactory_CreateQueryWriterFromReader_Proxy_W(
    pFactory: *mut IWICImagingFactory,
    pIQueryReader: *mut IWICMetadataQueryReader,
    pguidVendor: *const GUID,
    ppIQueryWriter: *mut *mut IWICMetadataQueryWriter,
) -> HRESULT {
    IWICImagingFactory_CreateQueryWriterFromReader(pFactory, pIQueryReader, pguidVendor, ppIQueryWriter)
}

#[no_mangle]
pub unsafe extern "system" fn IWICImagingFactory_CreateQueryWriter_Proxy_W(
    pFactory: *mut IWICImagingFactory,
    guidMetadataFormat: REFGUID,
    pguidVendor: *const GUID,
    ppIQueryWriter: *mut *mut IWICMetadataQueryWriter,
) -> HRESULT {
    IWICImagingFactory_CreateQueryWriter(pFactory, guidMetadataFormat, pguidVendor, ppIQueryWriter)
}

#[no_mangle]
pub unsafe extern "system" fn IWICImagingFactory_CreateStream_Proxy_W(
    pFactory: *mut IWICImagingFactory,
    ppIWICStream: *mut *mut IWICStream,
) -> HRESULT {
    IWICImagingFactory_CreateStream(pFactory, ppIWICStream)
}

#[no_mangle]
pub unsafe extern "system" fn IWICMetadataBlockReader_GetCount_Proxy_W(
    iface: *mut IWICMetadataBlockReader,
    pcCount: *mut UINT,
) -> HRESULT {
    IWICMetadataBlockReader_GetCount(iface, pcCount)
}

#[no_mangle]
pub unsafe extern "system" fn IWICMetadataBlockReader_GetReaderByIndex_Proxy_W(
    iface: *mut IWICMetadataBlockReader,
    nIndex: UINT,
    ppIMetadataReader: *mut *mut IWICMetadataReader,
) -> HRESULT {
    IWICMetadataBlockReader_GetReaderByIndex(iface, nIndex, ppIMetadataReader)
}

#[no_mangle]
pub unsafe extern "system" fn IWICMetadataQueryReader_GetContainerFormat_Proxy_W(
    iface: *mut IWICMetadataQueryReader,
    pguidContainerFormat: *mut GUID,
) -> HRESULT {
    IWICMetadataQueryReader_GetContainerFormat(iface, pguidContainerFormat)
}

#[no_mangle]
pub unsafe extern "system" fn IWICMetadataQueryReader_GetLocation_Proxy_W(
    iface: *mut IWICMetadataQueryReader,
    cchMaxLength: UINT,
    wzNamespace: *mut WCHAR,
    pcchActualLength: *mut UINT,
) -> HRESULT {
    IWICMetadataQueryReader_GetLocation(iface, cchMaxLength, wzNamespace, pcchActualLength)
}

#[no_mangle]
pub unsafe extern "system" fn IWICMetadataQueryReader_GetMetadataByName_Proxy_W(
    iface: *mut IWICMetadataQueryReader,
    wzName: LPCWSTR,
    pvarValue: *mut PROPVARIANT,
) -> HRESULT {
    IWICMetadataQueryReader_GetMetadataByName(iface, wzName, pvarValue)
}

#[no_mangle]
pub unsafe extern "system" fn IWICMetadataQueryReader_GetEnumerator_Proxy_W(
    iface: *mut IWICMetadataQueryReader,
    ppIEnumString: *mut *mut IEnumString,
) -> HRESULT {
    IWICMetadataQueryReader_GetEnumerator(iface, ppIEnumString)
}

#[no_mangle]
pub unsafe extern "system" fn IWICMetadataQueryWriter_SetMetadataByName_Proxy_W(
    iface: *mut IWICMetadataQueryWriter,
    wzName: LPCWSTR,
    pvarValue: *const PROPVARIANT,
) -> HRESULT {
    IWICMetadataQueryWriter_SetMetadataByName(iface, wzName, pvarValue)
}

#[no_mangle]
pub unsafe extern "system" fn IWICMetadataQueryWriter_RemoveMetadataByName_Proxy_W(
    iface: *mut IWICMetadataQueryWriter,
    wzName: LPCWSTR,
) -> HRESULT {
    IWICMetadataQueryWriter_RemoveMetadataByName(iface, wzName)
}

#[no_mangle]
pub unsafe extern "system" fn IWICPalette_InitializePredefined_Proxy_W(
    iface: *mut IWICPalette,
    ePaletteType: WICBitmapPaletteType,
    fAddTransparentColor: BOOL,
) -> HRESULT {
    IWICPalette_InitializePredefined(iface, ePaletteType, fAddTransparentColor)
}

#[no_mangle]
pub unsafe extern "system" fn IWICPalette_InitializeCustom_Proxy_W(
    iface: *mut IWICPalette,
    pColors: *mut WICColor,
    colorCount: UINT,
) -> HRESULT {
    IWICPalette_InitializeCustom(iface, pColors, colorCount)
}

#[no_mangle]
pub unsafe extern "system" fn IWICPalette_InitializeFromBitmap_Proxy_W(
    iface: *mut IWICPalette,
    pISurface: *mut IWICBitmapSource,
    colorCount: UINT,
    fAddTransparentColor: BOOL,
) -> HRESULT {
    IWICPalette_InitializeFromBitmap(iface, pISurface, colorCount, fAddTransparentColor)
}

#[no_mangle]
pub unsafe extern "system" fn IWICPalette_InitializeFromPalette_Proxy_W(
    iface: *mut IWICPalette,
    pIPalette: *mut IWICPalette,
) -> HRESULT {
    IWICPalette_InitializeFromPalette(iface, pIPalette)
}

#[no_mangle]
pub unsafe extern "system" fn IWICPalette_GetType_Proxy_W(
    iface: *mut IWICPalette,
    pePaletteType: *mut WICBitmapPaletteType,
) -> HRESULT {
    IWICPalette_GetType(iface, pePaletteType)
}

#[no_mangle]
pub unsafe extern "system" fn IWICPalette_GetColorCount_Proxy_W(
    iface: *mut IWICPalette,
    pcCount: *mut UINT,
) -> HRESULT {
    IWICPalette_GetColorCount(iface, pcCount)
}

#[no_mangle]
pub unsafe extern "system" fn IWICPalette_GetColors_Proxy_W(
    iface: *mut IWICPalette,
    colorCount: UINT,
    pColors: *mut WICColor,
    pcActualColors: *mut UINT,
) -> HRESULT {
    IWICPalette_GetColors(iface, colorCount, pColors, pcActualColors)
}

#[no_mangle]
pub unsafe extern "system" fn IWICPalette_HasAlpha_Proxy_W(
    iface: *mut IWICPalette,
    pfHasAlpha: *mut BOOL,
) -> HRESULT {
    IWICPalette_HasAlpha(iface, pfHasAlpha)
}

#[no_mangle]
pub unsafe extern "system" fn IWICStream_InitializeFromIStream_Proxy_W(
    iface: *mut IWICStream,
    pIStream: *mut IStream,
) -> HRESULT {
    IWICStream_InitializeFromIStream(iface, pIStream)
}

#[no_mangle]
pub unsafe extern "system" fn IWICStream_InitializeFromMemory_Proxy_W(
    iface: *mut IWICStream,
    pbBuffer: *mut BYTE,
    cbBufferSize: DWORD,
) -> HRESULT {
    IWICStream_InitializeFromMemory(iface, pbBuffer, cbBufferSize)
}

#[no_mangle]
pub unsafe extern "system" fn IWICPixelFormatInfo_GetBitsPerPixel_Proxy_W(
    iface: *mut IWICPixelFormatInfo,
    bpp: *mut UINT,
) -> HRESULT {
    IWICPixelFormatInfo_GetBitsPerPixel(iface, bpp)
}

#[no_mangle]
pub unsafe extern "system" fn IWICPixelFormatInfo_GetChannelCount_Proxy_W(
    iface: *mut IWICPixelFormatInfo,
    count: *mut UINT,
) -> HRESULT {
    IWICPixelFormatInfo_GetChannelCount(iface, count)
}

#[no_mangle]
pub unsafe extern "system" fn IWICPixelFormatInfo_GetChannelMask_Proxy_W(
    iface: *mut IWICPixelFormatInfo,
    channel: UINT,
    buffer_size: UINT,
    buffer: *mut BYTE,
    actual: *mut UINT,
) -> HRESULT {
    IWICPixelFormatInfo_GetChannelMask(iface, channel, buffer_size, buffer, actual)
}

#[no_mangle]
pub unsafe extern "system" fn WICCreateColorContext_Proxy(
    iface: *mut IWICImagingFactory,
    ppIWICColorContext: *mut *mut IWICColorContext,
) -> HRESULT {
    // TRACE("%p, %p\n", iface, ppIWICColorContext);
    IWICImagingFactory_CreateColorContext(iface, ppIWICColorContext)
}

#[no_mangle]
pub unsafe extern "system" fn WICCreateImagingFactory_Proxy(
    SDKVersion: UINT,
    ppIImagingFactory: *mut *mut IWICImagingFactory,
) -> HRESULT {
    WINE_TRACE!("%x, %p\n", SDKVersion, ppIImagingFactory);
    return ImagingFactory_CreateInstance(
        core::ptr::addr_of!(IID_IWICImagingFactory),
        ppIImagingFactory as *mut *mut core::ffi::c_void,
    );
}

#[no_mangle]
pub unsafe extern "system" fn WICSetEncoderFormat_Proxy(
    pSourceIn: *mut IWICBitmapSource,
    pIPalette: *mut IWICPalette,
    pIFrameEncode: *mut IWICBitmapFrameEncode,
    ppSourceOut: *mut *mut IWICBitmapSource,
) -> HRESULT {
    let mut hr: HRESULT = 0;
    let mut pixelformat: WICPixelFormatGUID = WICPixelFormatGUID {
        Data1: 0,
        Data2: 0,
        Data3: 0,
        Data4: [0; 8],
    };
    let mut framepixelformat: WICPixelFormatGUID = WICPixelFormatGUID {
        Data1: 0,
        Data2: 0,
        Data3: 0,
        Data4: [0; 8],
    };

    if !pIPalette.is_null() {
        FIXME!("ignoring palette\n");
    }

    if pSourceIn.is_null() || pIFrameEncode.is_null() || ppSourceOut.is_null() {
        return E_INVALIDARG;
    }

    *ppSourceOut = core::ptr::null_mut::<IWICBitmapSource>();

    hr = IWICBitmapSource_GetPixelFormat(pSourceIn, &raw mut pixelformat);

    if hr >= 0 {
        framepixelformat = pixelformat;
        hr = IWICBitmapFrameEncode_SetPixelFormat(pIFrameEncode, &raw mut framepixelformat);
    }

    if hr >= 0 {
        if IsEqualGUID!(&raw mut pixelformat, &raw mut framepixelformat) != false {
            *ppSourceOut = pSourceIn;
            IWICBitmapSource_AddRef(pSourceIn);
        } else {
            hr = WICConvertBitmapSource(&raw mut framepixelformat, pSourceIn, ppSourceOut);
        }
    }

    return hr;
}
