use crate::d3dx10_43::r#async::D3DX10CreateAsyncFileLoaderW;
use crate::d3dx10_43::r#async::D3DX10CreateAsyncMemoryLoader;
use crate::d3dx10_43::r#async::D3DX10CreateAsyncResourceLoaderA;
use crate::d3dx10_43::r#async::D3DX10CreateAsyncResourceLoaderW;
use crate::d3dx10_43::r#async::D3DX10CreateAsyncTextureInfoProcessor;
use crate::d3dx10_43::r#async::D3DX10CreateAsyncTextureProcessor;
use crate::d3dx10_43::r#async::load_file;
use crate::d3dx10_43::r#async::load_resourceA;
use crate::d3dx10_43::r#async::load_resourceW;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_24 {
    pub wic_guid: *const GUID,
    pub dxgi_format: DXGI_FORMAT,
}

#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_26 {
    pub wic_container_guid: *const GUID,
    pub d3dx_file_format: D3DX10_IMAGE_FILE_FORMAT,
}

static mut file_formats: [C2RustUnnamed_26; 7] = unsafe {
    [
        C2RustUnnamed_26 {
            wic_container_guid: &raw const GUID_ContainerFormatBmp,
            d3dx_file_format: D3DX10_IFF_BMP,
        },
        C2RustUnnamed_26 {
            wic_container_guid: &raw const GUID_ContainerFormatJpeg,
            d3dx_file_format: D3DX10_IFF_JPG,
        },
        C2RustUnnamed_26 {
            wic_container_guid: &raw const GUID_ContainerFormatPng,
            d3dx_file_format: D3DX10_IFF_PNG,
        },
        C2RustUnnamed_26 {
            wic_container_guid: &raw const GUID_ContainerFormatDds,
            d3dx_file_format: D3DX10_IFF_DDS,
        },
        C2RustUnnamed_26 {
            wic_container_guid: &raw const GUID_ContainerFormatTiff,
            d3dx_file_format: D3DX10_IFF_TIFF,
        },
        C2RustUnnamed_26 {
            wic_container_guid: &raw const GUID_ContainerFormatGif,
            d3dx_file_format: D3DX10_IFF_GIF,
        },
        C2RustUnnamed_26 {
            wic_container_guid: &raw const GUID_ContainerFormatWmp,
            d3dx_file_format: D3DX10_IFF_WMP,
        },
    ]
};

static mut wic_pixel_formats: [C2RustUnnamed_24; 17] = unsafe {
    [
        C2RustUnnamed_24 {
            wic_guid: &raw const GUID_WICPixelFormatBlackWhite,
            dxgi_format: DXGI_FORMAT_R1_UNORM,
        },
        C2RustUnnamed_24 {
            wic_guid: &raw const GUID_WICPixelFormat8bppAlpha,
            dxgi_format: DXGI_FORMAT_A8_UNORM,
        },
        C2RustUnnamed_24 {
            wic_guid: &raw const GUID_WICPixelFormat8bppGray,
            dxgi_format: DXGI_FORMAT_R8_UNORM,
        },
        C2RustUnnamed_24 {
            wic_guid: &raw const GUID_WICPixelFormat16bppGray,
            dxgi_format: DXGI_FORMAT_R16_UNORM,
        },
        C2RustUnnamed_24 {
            wic_guid: &raw const GUID_WICPixelFormat16bppGrayHalf,
            dxgi_format: DXGI_FORMAT_R16_FLOAT,
        },
        C2RustUnnamed_24 {
            wic_guid: &raw const GUID_WICPixelFormat32bppGrayFloat,
            dxgi_format: DXGI_FORMAT_R32_FLOAT,
        },
        C2RustUnnamed_24 {
            wic_guid: &raw const GUID_WICPixelFormat16bppBGR565,
            dxgi_format: DXGI_FORMAT_B5G6R5_UNORM,
        },
        C2RustUnnamed_24 {
            wic_guid: &raw const GUID_WICPixelFormat16bppBGRA5551,
            dxgi_format: DXGI_FORMAT_B5G5R5A1_UNORM,
        },
        C2RustUnnamed_24 {
            wic_guid: &raw const GUID_WICPixelFormat32bppBGR,
            dxgi_format: DXGI_FORMAT_B8G8R8X8_UNORM,
        },
        C2RustUnnamed_24 {
            wic_guid: &raw const GUID_WICPixelFormat32bppBGRA,
            dxgi_format: DXGI_FORMAT_B8G8R8A8_UNORM,
        },
        C2RustUnnamed_24 {
            wic_guid: &raw const GUID_WICPixelFormat32bppRGBA,
            dxgi_format: DXGI_FORMAT_R8G8B8A8_UNORM,
        },
        C2RustUnnamed_24 {
            wic_guid: &raw const GUID_WICPixelFormat32bppRGBA1010102,
            dxgi_format: DXGI_FORMAT_R10G10B10A2_UNORM,
        },
        C2RustUnnamed_24 {
            wic_guid: &raw const GUID_WICPixelFormat32bppRGBA1010102XR,
            dxgi_format: DXGI_FORMAT_R10G10B10_XR_BIAS_A2_UNORM,
        },
        C2RustUnnamed_24 {
            wic_guid: &raw const GUID_WICPixelFormat64bppRGBA,
            dxgi_format: DXGI_FORMAT_R16G16B16A16_UNORM,
        },
        C2RustUnnamed_24 {
            wic_guid: &raw const GUID_WICPixelFormat64bppRGBAHalf,
            dxgi_format: DXGI_FORMAT_R16G16B16A16_FLOAT,
        },
        C2RustUnnamed_24 {
            wic_guid: &raw const GUID_WICPixelFormat96bppRGBFloat,
            dxgi_format: DXGI_FORMAT_R32G32B32_FLOAT,
        },
        C2RustUnnamed_24 {
            wic_guid: &raw const GUID_WICPixelFormat128bppRGBAFloat,
            dxgi_format: DXGI_FORMAT_R32G32B32A32_FLOAT,
        },
    ]
};

// texture.c file-scope preamble: no declarations emitted.
// - `#define COBJMACROS`: flag-only macro with no value, nothing to emit.
// - `WINE_DEFAULT_DEBUG_CHANNEL(d3dx);`: debug-channel macro invocation, not a Rust declaration.
// - `WICCreateImagingFactory_Proxy` prototype: a function declaration, not emitted per the preamble rules.
// - `file_formats` and `wic_pixel_formats`: the C source is truncated (no variable name, no initializer). Per the preamble note, their data comes from c2rust's file-scope output, so they are not emitted here.

unsafe extern "C" fn wic_container_guid_to_file_format(
    container_format: *mut GUID,
) -> D3DX10_IMAGE_FILE_FORMAT {
    let mut i: ::core::ffi::c_uint = 0;
    while (i as usize) < ARRAY_SIZE!(file_formats) as usize {
        if IsEqualGUID!(file_formats[i as usize].wic_container_guid, container_format) {
            return file_formats[i as usize].d3dx_file_format;
        }
        i = i.wrapping_add(1);
    }
    return D3DX10_IFF_FORCE_DWORD;
}

unsafe extern "C" fn dxgi_format_to_wic_guid(format: DXGI_FORMAT) -> *const GUID {
    let mut i: ::core::ffi::c_uint;
    i = 0 as ::core::ffi::c_uint;
    while (i as usize)
        < (ARRAY_SIZE!(wic_pixel_formats) as usize)
    {
        if wic_pixel_formats[i as usize].dxgi_format as ::core::ffi::c_uint
            == format as ::core::ffi::c_uint
        {
            return wic_pixel_formats[i as usize].wic_guid;
        }
        i = i.wrapping_add(1);
    }
    return core::ptr::null::<GUID>();
}

unsafe extern "C" fn wic_dimension_to_d3dx10_dimension(
    wic_dimension: WICDdsDimension,
) -> D3D10_RESOURCE_DIMENSION {
    match wic_dimension as u32 {
        0 => return D3D10_RESOURCE_DIMENSION_TEXTURE1D,
        1 | 3 => return D3D10_RESOURCE_DIMENSION_TEXTURE2D,
        2 => return D3D10_RESOURCE_DIMENSION_TEXTURE3D,
        _ => return D3D10_RESOURCE_DIMENSION_UNKNOWN,
    }
}
unsafe extern "C" fn get_bpp_from_format(format: DXGI_FORMAT) -> ::core::ffi::c_uint {
    match format as ::core::ffi::c_uint {
        DXGI_FORMAT_R32G32B32A32_TYPELESS | DXGI_FORMAT_R32G32B32A32_FLOAT | DXGI_FORMAT_R32G32B32A32_UINT | DXGI_FORMAT_R32G32B32A32_SINT => {
            return 128;
        }
        DXGI_FORMAT_R32G32B32_TYPELESS | DXGI_FORMAT_R32G32B32_FLOAT | DXGI_FORMAT_R32G32B32_UINT | DXGI_FORMAT_R32G32B32_SINT => {
            return 96;
        }
        DXGI_FORMAT_R16G16B16A16_TYPELESS | DXGI_FORMAT_R16G16B16A16_FLOAT | DXGI_FORMAT_R16G16B16A16_UNORM | DXGI_FORMAT_R16G16B16A16_UINT
        | DXGI_FORMAT_R16G16B16A16_SNORM | DXGI_FORMAT_R16G16B16A16_SINT | DXGI_FORMAT_R32G32_TYPELESS | DXGI_FORMAT_R32G32_FLOAT
        | DXGI_FORMAT_R32G32_UINT | DXGI_FORMAT_R32G32_SINT | DXGI_FORMAT_R32G8X24_TYPELESS | DXGI_FORMAT_D32_FLOAT_S8X24_UINT
        | DXGI_FORMAT_R32_FLOAT_X8X24_TYPELESS | DXGI_FORMAT_X32_TYPELESS_G8X24_UINT | DXGI_FORMAT_Y416 | DXGI_FORMAT_Y210
        | DXGI_FORMAT_Y216 => {
            return 64;
        }
        DXGI_FORMAT_R10G10B10A2_TYPELESS | DXGI_FORMAT_R10G10B10A2_UNORM | DXGI_FORMAT_R10G10B10A2_UINT | DXGI_FORMAT_R11G11B10_FLOAT
        | DXGI_FORMAT_R8G8B8A8_TYPELESS | DXGI_FORMAT_R8G8B8A8_UNORM | DXGI_FORMAT_R8G8B8A8_UNORM_SRGB | DXGI_FORMAT_R8G8B8A8_UINT
        | DXGI_FORMAT_R8G8B8A8_SNORM | DXGI_FORMAT_R8G8B8A8_SINT | DXGI_FORMAT_R16G16_TYPELESS | DXGI_FORMAT_R16G16_FLOAT
        | DXGI_FORMAT_R16G16_UNORM | DXGI_FORMAT_R16G16_UINT | DXGI_FORMAT_R16G16_SNORM | DXGI_FORMAT_R16G16_SINT
        | DXGI_FORMAT_R32_TYPELESS | DXGI_FORMAT_D32_FLOAT | DXGI_FORMAT_R32_FLOAT | DXGI_FORMAT_R32_UINT
        | DXGI_FORMAT_R32_SINT | DXGI_FORMAT_R24G8_TYPELESS | DXGI_FORMAT_D24_UNORM_S8_UINT | DXGI_FORMAT_R24_UNORM_X8_TYPELESS
        | DXGI_FORMAT_X24_TYPELESS_G8_UINT | DXGI_FORMAT_R9G9B9E5_SHAREDEXP | DXGI_FORMAT_R8G8_B8G8_UNORM | DXGI_FORMAT_G8R8_G8B8_UNORM
        | DXGI_FORMAT_B8G8R8A8_UNORM | DXGI_FORMAT_B8G8R8X8_UNORM | DXGI_FORMAT_R10G10B10_XR_BIAS_A2_UNORM | DXGI_FORMAT_B8G8R8A8_TYPELESS
        | DXGI_FORMAT_B8G8R8A8_UNORM_SRGB | DXGI_FORMAT_B8G8R8X8_TYPELESS | DXGI_FORMAT_B8G8R8X8_UNORM_SRGB | DXGI_FORMAT_AYUV
        | DXGI_FORMAT_Y410 | DXGI_FORMAT_YUY2 => {
            return 32;
        }
        DXGI_FORMAT_P010 | DXGI_FORMAT_P016 => {
            return 24;
        }
        DXGI_FORMAT_R8G8_TYPELESS | DXGI_FORMAT_R8G8_UNORM | DXGI_FORMAT_R8G8_UINT | DXGI_FORMAT_R8G8_SNORM
        | DXGI_FORMAT_R8G8_SINT | DXGI_FORMAT_R16_TYPELESS | DXGI_FORMAT_R16_FLOAT | DXGI_FORMAT_D16_UNORM
        | DXGI_FORMAT_R16_UNORM | DXGI_FORMAT_R16_UINT | DXGI_FORMAT_R16_SNORM | DXGI_FORMAT_R16_SINT
        | DXGI_FORMAT_B5G6R5_UNORM | DXGI_FORMAT_B5G5R5A1_UNORM | DXGI_FORMAT_A8P8 | DXGI_FORMAT_B4G4R4A4_UNORM => {
            return 16;
        }
        DXGI_FORMAT_NV12 | DXGI_FORMAT_420_OPAQUE | DXGI_FORMAT_NV11 => {
            return 12;
        }
        DXGI_FORMAT_R8_TYPELESS | DXGI_FORMAT_R8_UNORM | DXGI_FORMAT_R8_UINT | DXGI_FORMAT_R8_SNORM
        | DXGI_FORMAT_R8_SINT | DXGI_FORMAT_A8_UNORM | DXGI_FORMAT_AI44 | DXGI_FORMAT_IA44
        | DXGI_FORMAT_P8 | DXGI_FORMAT_BC2_TYPELESS | DXGI_FORMAT_BC2_UNORM | DXGI_FORMAT_BC2_UNORM_SRGB
        | DXGI_FORMAT_BC3_TYPELESS | DXGI_FORMAT_BC3_UNORM | DXGI_FORMAT_BC3_UNORM_SRGB | DXGI_FORMAT_BC5_TYPELESS
        | DXGI_FORMAT_BC5_UNORM | DXGI_FORMAT_BC5_SNORM | DXGI_FORMAT_BC6H_TYPELESS | DXGI_FORMAT_BC6H_UF16
        | DXGI_FORMAT_BC6H_SF16 | DXGI_FORMAT_BC7_TYPELESS | DXGI_FORMAT_BC7_UNORM | DXGI_FORMAT_BC7_UNORM_SRGB => {
            return 8;
        }
        DXGI_FORMAT_BC1_TYPELESS | DXGI_FORMAT_BC1_UNORM | DXGI_FORMAT_BC1_UNORM_SRGB | DXGI_FORMAT_BC4_TYPELESS
        | DXGI_FORMAT_BC4_UNORM | DXGI_FORMAT_BC4_SNORM => {
            return 4;
        }
        DXGI_FORMAT_R1_UNORM => {
            return 1;
        }
        _ => {
            return 0;
        }
    }
}
unsafe extern "C" fn get_d3dx10_dds_format(format: DXGI_FORMAT) -> DXGI_FORMAT {
    static format_map: [(DXGI_FORMAT, DXGI_FORMAT); 9] = [
        (DXGI_FORMAT_UNKNOWN, DXGI_FORMAT_R8G8B8A8_UNORM),
        (DXGI_FORMAT_R8_UNORM, DXGI_FORMAT_R8G8B8A8_UNORM),
        (DXGI_FORMAT_R8G8_UNORM, DXGI_FORMAT_R8G8B8A8_UNORM),
        (DXGI_FORMAT_B5G6R5_UNORM, DXGI_FORMAT_R8G8B8A8_UNORM),
        (DXGI_FORMAT_B4G4R4A4_UNORM, DXGI_FORMAT_R8G8B8A8_UNORM),
        (DXGI_FORMAT_B5G5R5A1_UNORM, DXGI_FORMAT_R8G8B8A8_UNORM),
        (DXGI_FORMAT_B8G8R8X8_UNORM, DXGI_FORMAT_R8G8B8A8_UNORM),
        (DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_FORMAT_R8G8B8A8_UNORM),
        (DXGI_FORMAT_R16_UNORM, DXGI_FORMAT_R16G16B16A16_UNORM),
    ];

    let mut i: ::core::ffi::c_uint = 0;
    i = 0 as ::core::ffi::c_uint;
    while (i as usize) < ARRAY_SIZE!(format_map) as usize {
        if format == format_map[i as usize].0 {
            return format_map[i as usize].1;
        }
        i = i.wrapping_add(1);
    }
    return format;
}

#[no_mangle]
pub unsafe extern "system" fn D3DX10GetImageInfoFromFileA(
    src_file: *const i8,
    pump: *mut ID3DX10ThreadPump,
    info: *mut D3DX10_IMAGE_INFO,
    result: *mut HRESULT,
) -> HRESULT {
    let mut buffer: *mut WCHAR;
    let mut str_len: i32;
    let mut hr: HRESULT;

    if src_file.is_null() {
        return E_FAIL;
    }

    str_len = MultiByteToWideChar(
        CP_ACP,
        0,
        (src_file as *const u8).cast(),
        -(1 as i32),
        core::ptr::null_mut(),
        0,
    );
    if str_len == 0 {
        return HRESULT_FROM_WIN32!(GetLastError());
    }

    buffer = malloc((str_len as usize) * core::mem::size_of::<WCHAR>()) as *mut WCHAR;
    if buffer.is_null() {
        return E_OUTOFMEMORY;
    }

    MultiByteToWideChar(
        CP_ACP,
        0,
        (src_file as *const u8).cast(),
        -(1 as i32),
        buffer,
        str_len,
    );
    hr = D3DX10GetImageInfoFromFileW(buffer, pump, info, result);

    free(buffer as *mut core::ffi::c_void);

    hr
}

#[no_mangle]
pub unsafe extern "system" fn D3DX10GetImageInfoFromFileW(
    src_file: *const WCHAR,
    pump: *mut ID3DX10ThreadPump,
    info: *mut D3DX10_IMAGE_INFO,
    result: *mut HRESULT,
) -> HRESULT {
    let mut buffer: *mut core::ffi::c_void = core::ptr::null_mut();
    let mut size: DWORD = 0;
    let mut hr: HRESULT;

    if src_file.is_null() {
        return E_FAIL;
    }

    if !pump.is_null() {
        let mut processor: *mut ID3DX10DataProcessor = core::ptr::null_mut();
        let mut loader: *mut ID3DX10DataLoader = core::ptr::null_mut();

        hr = D3DX10CreateAsyncFileLoaderW(src_file, &mut loader);
        if hr < 0 {
            return hr;
        }
        hr = D3DX10CreateAsyncTextureInfoProcessor(info, &mut processor);
        if hr < 0 {
            ID3DX10DataLoader_Destroy(loader);
            return hr;
        }
        hr = ID3DX10ThreadPump_AddWorkItem(pump, loader, processor, result, core::ptr::null_mut());
        if hr < 0 {
            ID3DX10DataLoader_Destroy(loader);
            ID3DX10DataProcessor_Destroy(processor);
        }
        return hr;
    }

    hr = load_file(src_file, &mut buffer, &mut size);
    if hr >= 0 {
        hr = get_image_info(buffer, (size) as SIZE_T, info);
        free(buffer);
    }
    if !result.is_null() {
        *result = hr;
    }
    hr
}

#[no_mangle]
pub unsafe extern "system" fn D3DX10GetImageInfoFromResourceA(
    module: HMODULE,
    resource: *const i8,
    pump: *mut ID3DX10ThreadPump,
    info: *mut D3DX10_IMAGE_INFO,
    result: *mut HRESULT,
) -> HRESULT {
    let mut buffer: *mut core::ffi::c_void = core::ptr::null_mut();
    let mut hr: HRESULT;
    let mut size: DWORD = core::mem::zeroed();

    ERR!("module %p, resource %s, pump %p, info %p, result %p.\n", module, debugstr_a(resource), pump, info, result);

    if !pump.is_null() {
        let mut processor: *mut ID3DX10DataProcessor = core::ptr::null_mut();
        let mut loader: *mut ID3DX10DataLoader = core::ptr::null_mut();

        hr = D3DX10CreateAsyncResourceLoaderA(module, resource, &mut loader);
        if hr < 0 {
            return hr;
        }
        hr = D3DX10CreateAsyncTextureInfoProcessor(info, &mut processor);
        if hr < 0 {
            ID3DX10DataLoader_Destroy(loader);
            return hr;
        }
        hr = ID3DX10ThreadPump_AddWorkItem(pump, loader, processor, result, core::ptr::null_mut());
        if hr < 0 {
            ID3DX10DataLoader_Destroy(loader);
            ID3DX10DataProcessor_Destroy(processor);
        }
        return hr;
    }

    hr = load_resourceA(module, resource, &mut buffer, &mut size);
    if hr < 0 {
        return hr;
    }
    hr = get_image_info(buffer, size as SIZE_T, info);
    if !result.is_null() {
        *result = hr;
    }
    hr
}

#[no_mangle]
pub unsafe extern "system" fn D3DX10GetImageInfoFromResourceW(
    module: HMODULE,
    resource: *const WCHAR,
    pump: *mut ID3DX10ThreadPump,
    info: *mut D3DX10_IMAGE_INFO,
    result: *mut HRESULT,
) -> HRESULT {
    let mut buffer: *mut core::ffi::c_void = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    let mut size: DWORD = 0;

    if !pump.is_null() {
        let mut processor: *mut ID3DX10DataProcessor = core::ptr::null_mut();
        let mut loader: *mut ID3DX10DataLoader = core::ptr::null_mut();

        hr = D3DX10CreateAsyncResourceLoaderW(module, resource, &mut loader);
        if hr < 0 {
            return hr;
        }
        hr = D3DX10CreateAsyncTextureInfoProcessor(info, &mut processor);
        if hr < 0 {
            ID3DX10DataLoader_Destroy(loader);
            return hr;
        }
        hr = ID3DX10ThreadPump_AddWorkItem(pump, loader, processor, result, core::ptr::null_mut());
        if hr < 0 {
            ID3DX10DataLoader_Destroy(loader);
            ID3DX10DataProcessor_Destroy(processor);
        }
        return hr;
    }

    hr = load_resourceW(module, resource, &mut buffer, &mut size);
    if hr < 0 {
        return hr;
    }
    hr = get_image_info(buffer, size as SIZE_T, info);
    if !result.is_null() {
        *result = hr;
    }
    hr
}
#[no_mangle]
pub unsafe extern "C" fn get_image_info(
    data: *const core::ffi::c_void,
    size: SIZE_T,
    img_info: *mut D3DX10_IMAGE_INFO,
) -> HRESULT {
    let mut frame: *mut IWICBitmapFrameDecode = core::ptr::null_mut();
    let mut factory: *mut IWICImagingFactory = core::ptr::null_mut();
    let mut dds_decoder: *mut IWICDdsDecoder = core::ptr::null_mut();
    let mut decoder: *mut IWICBitmapDecoder = core::ptr::null_mut();
    let mut dds_params: WICDdsParameters = core::mem::zeroed();
    let mut stream: *mut IWICStream = core::ptr::null_mut();
    let mut frame_count: u32 = 0;
    let mut container_format: GUID = core::mem::zeroed();
    let mut hr: HRESULT;

    WICCreateImagingFactory_Proxy(WINCODEC_SDK_VERSION, &mut factory);
    IWICImagingFactory_CreateStream(factory, &mut stream);
    hr = IWICStream_InitializeFromMemory(stream, data as *mut BYTE, (size) as DWORD);
    if hr < 0 {
        WARN!("Failed to initialize stream.\n"); // goto end
    } else {
    hr = IWICImagingFactory_CreateDecoderFromStream(factory, stream as *mut IStream, core::ptr::null(), 0, &mut decoder);
    if hr < 0 {
        // goto end
    } else {
        hr = IWICBitmapDecoder_GetContainerFormat(decoder, &mut container_format);
        if hr >= 0 {
            (*img_info).ImageFileFormat = wic_container_guid_to_file_format(&mut container_format);
            if (*img_info).ImageFileFormat == D3DX10_IFF_FORCE_DWORD {
                hr = E_FAIL;
                WARN!("Unsupported image file format %s.\n", debugstr_guid(&mut container_format));
            } else {
                hr = IWICBitmapDecoder_GetFrameCount(decoder, &mut frame_count);
                if !(hr < 0 || frame_count == 0) {
                    hr = IWICBitmapDecoder_GetFrame(decoder, 0, &mut frame);
                    if !(hr < 0) {
                        hr = IWICBitmapFrameDecode_GetSize(frame, &mut (*img_info).Width, &mut (*img_info).Height);
                        if !(hr < 0) {
                            if (*img_info).ImageFileFormat == D3DX10_IFF_DDS {
                                hr = IWICBitmapDecoder_QueryInterface(decoder, &IID_IWICDdsDecoder, &mut dds_decoder as *mut _ as *mut *mut core::ffi::c_void);
                                if !(hr < 0) {
                                    hr = IWICDdsDecoder_GetParameters(dds_decoder, &mut dds_params);
                                    if !(hr < 0) {
                                        (*img_info).ArraySize = dds_params.ArraySize;
                                        (*img_info).Depth = dds_params.Depth;
                                        (*img_info).MipLevels = dds_params.MipLevels;
                                        (*img_info).ResourceDimension = wic_dimension_to_d3dx10_dimension(dds_params.Dimension);
                                        (*img_info).Format = get_d3dx10_dds_format(dds_params.DxgiFormat);
                                        (*img_info).MiscFlags = 0;
                                        if dds_params.Dimension == WICDdsTextureCube {
                                            (*img_info).MiscFlags = D3D10_RESOURCE_MISC_TEXTURECUBE;
                                            (*img_info).ArraySize *= 6;
                                        }
                                    }
                                }
                            } else {
                                (*img_info).ArraySize = 1;
                                (*img_info).Depth = 1;
                                (*img_info).MipLevels = 1;
                                (*img_info).ResourceDimension = D3D10_RESOURCE_DIMENSION_TEXTURE2D;
                                (*img_info).Format = DXGI_FORMAT_R8G8B8A8_UNORM;
                                (*img_info).MiscFlags = 0;
                            }
                        }
                    }
                }
            }
        }
    }
    }

    // end:
    if !dds_decoder.is_null() {
        IWICDdsDecoder_Release(dds_decoder);
    }
    if !frame.is_null() {
        IWICBitmapFrameDecode_Release(frame);
    }
    if !decoder.is_null() {
        IWICBitmapDecoder_Release(decoder);
    }
    if !stream.is_null() {
        IWICStream_Release(stream);
    }
    if !factory.is_null() {
        IWICImagingFactory_Release(factory);
    }

    if hr != S_OK {
        WARN!("Invalid or unsupported image file.\n");
        return E_FAIL;
    }
    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn D3DX10GetImageInfoFromMemory(
    src_data: *const core::ffi::c_void,
    src_data_size: SIZE_T,
    pump: *mut ID3DX10ThreadPump,
    img_info: *mut D3DX10_IMAGE_INFO,
    result: *mut HRESULT,
) -> HRESULT {
    let mut hr: HRESULT;

    if src_data.is_null() {
        return E_FAIL;
    }

    if !pump.is_null() {
        let mut processor: *mut ID3DX10DataProcessor = core::ptr::null_mut();
        let mut loader: *mut ID3DX10DataLoader = core::ptr::null_mut();

        hr = D3DX10CreateAsyncMemoryLoader(src_data, src_data_size, &mut loader);
        if hr < 0 {
            return hr;
        }
        hr = D3DX10CreateAsyncTextureInfoProcessor(img_info, &mut processor);
        if hr < 0 {
            ID3DX10DataLoader_Destroy(loader);
            return hr;
        }
        hr = ID3DX10ThreadPump_AddWorkItem(pump, loader, processor, result, core::ptr::null_mut());
        if hr < 0 {
            ID3DX10DataLoader_Destroy(loader);
            ID3DX10DataProcessor_Destroy(processor);
        }
        return hr;
    }

    hr = get_image_info(src_data, src_data_size, img_info);
    if !result.is_null() {
        *result = hr;
    }
    return hr;
}

unsafe extern "C" fn create_texture(
    device: *mut ID3D10Device,
    data: *const core::ffi::c_void,
    size: SIZE_T,
    load_info: *mut D3DX10_IMAGE_LOAD_INFO,
    texture: *mut *mut ID3D10Resource,
) -> HRESULT {
    let mut resource_data: *mut D3D10_SUBRESOURCE_DATA = core::ptr::null_mut();
    let mut load_info_copy: D3DX10_IMAGE_LOAD_INFO = D3DX10_IMAGE_LOAD_INFO {
        Width: 0,
        Height: 0,
        Depth: 0,
        FirstMipLevel: 0,
        MipLevels: 0,
        Usage: D3D10_USAGE_DEFAULT,
        BindFlags: 0,
        CpuAccessFlags: 0,
        MiscFlags: 0,
        Format: DXGI_FORMAT_UNKNOWN,
        Filter: 0,
        MipFilter: 0,
        pSrcInfo: core::ptr::null_mut(),
    };
    let mut hr: HRESULT;

    init_load_info(load_info, core::ptr::addr_of_mut!(load_info_copy));

    hr = load_texture_data(
        data,
        size,
        core::ptr::addr_of_mut!(load_info_copy),
        core::ptr::addr_of_mut!(resource_data),
    );
    if 0 > hr {
        return hr;
    }
    hr = create_d3d_texture(device, core::ptr::addr_of_mut!(load_info_copy), resource_data, texture);
    free(resource_data as *mut core::ffi::c_void);
    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn D3DX10CreateTextureFromFileA(
    device: *mut ID3D10Device,
    src_file: *const i8,
    load_info: *mut D3DX10_IMAGE_LOAD_INFO,
    pump: *mut ID3DX10ThreadPump,
    texture: *mut *mut ID3D10Resource,
    hresult: *mut HRESULT,
) -> HRESULT {
    let mut buffer: *mut u16;
    let mut str_len: i32;
    let mut hr: HRESULT;

    if device.is_null() {
        return E_INVALIDARG;
    }
    if src_file.is_null() {
        return E_FAIL;
    }

    str_len = MultiByteToWideChar(
        CP_ACP,
        0,
        (src_file as *const u8).cast(),
        -(1),
        core::ptr::null_mut(),
        0,
    );
    if str_len == 0 {
        return HRESULT_FROM_WIN32!(GetLastError());
    }

    buffer = malloc(
        (str_len as usize).wrapping_mul(core::mem::size_of::<u16>()),
    ) as *mut u16;
    if buffer.is_null() {
        return E_OUTOFMEMORY;
    }

    MultiByteToWideChar(
        CP_ACP,
        0,
        (src_file as *const u8).cast(),
        -(1),
        buffer,
        str_len,
    );
    hr = D3DX10CreateTextureFromFileW(device, buffer, load_info, pump, texture, hresult);

    free(buffer as *mut core::ffi::c_void);

    hr
}

#[no_mangle]
pub unsafe extern "system" fn D3DX10CreateTextureFromFileW(
    device: *mut ID3D10Device,
    src_file: *const WCHAR,
    load_info: *mut D3DX10_IMAGE_LOAD_INFO,
    pump: *mut ID3DX10ThreadPump,
    texture: *mut *mut ID3D10Resource,
    hresult: *mut HRESULT,
) -> HRESULT {
    let mut buffer: *mut core::ffi::c_void = core::ptr::null_mut();
    let mut size: DWORD = 0;
    let mut hr: HRESULT;

    if device.is_null() {
        return E_INVALIDARG;
    }
    if src_file.is_null() {
        return E_FAIL;
    }

    if !pump.is_null() {
        let mut processor: *mut ID3DX10DataProcessor = core::ptr::null_mut();
        let mut loader: *mut ID3DX10DataLoader = core::ptr::null_mut();

        hr = D3DX10CreateAsyncFileLoaderW(src_file, &raw mut loader);
        if hr < 0 {
            return hr;
        }
        hr = D3DX10CreateAsyncTextureProcessor(device, load_info, &raw mut processor);
        if hr < 0 {
            ID3DX10DataLoader_Destroy(loader);
            return hr;
        }
        hr = ID3DX10ThreadPump_AddWorkItem(
            pump,
            loader,
            processor,
            hresult,
            texture as *mut *mut core::ffi::c_void,
        );
        if hr < 0 {
            ID3DX10DataLoader_Destroy(loader);
            ID3DX10DataProcessor_Destroy(processor);
        }
        return hr;
    }

    hr = load_file(src_file, &raw mut buffer, &raw mut size);
    if hr >= 0 {
        hr = create_texture(device, buffer, size as SIZE_T, load_info, texture);
        free(buffer);
    }
    if !hresult.is_null() {
        *hresult = hr;
    }
    hr
}

#[no_mangle]
pub unsafe extern "system" fn D3DX10CreateTextureFromResourceA(
    device: *mut ID3D10Device,
    module: HMODULE,
    resource: *const i8,
    load_info: *mut D3DX10_IMAGE_LOAD_INFO,
    pump: *mut ID3DX10ThreadPump,
    texture: *mut *mut ID3D10Resource,
    hresult: *mut HRESULT,
) -> HRESULT {
    let mut buffer: *mut core::ffi::c_void = core::ptr::null_mut();
    let mut size: DWORD = 0;
    let mut hr: HRESULT;

    if device.is_null() {
        return E_INVALIDARG;
    }

    if !pump.is_null() {
        let mut processor: *mut ID3DX10DataProcessor = core::ptr::null_mut();
        let mut loader: *mut ID3DX10DataLoader = core::ptr::null_mut();

        hr = D3DX10CreateAsyncResourceLoaderA(module, resource, &mut loader);
        if hr < 0 {
            return hr;
        }
        hr = D3DX10CreateAsyncTextureProcessor(device, load_info, &mut processor);
        if hr < 0 {
            ID3DX10DataLoader_Destroy(loader);
            return hr;
        }
        hr = ID3DX10ThreadPump_AddWorkItem(
            pump,
            loader,
            processor,
            hresult,
            texture as *mut *mut core::ffi::c_void,
        );
        if hr < 0 {
            ID3DX10DataLoader_Destroy(loader);
            ID3DX10DataProcessor_Destroy(processor);
        }
        return hr;
    }

    hr = load_resourceA(module, resource, &mut buffer, &mut size);
    if hr < 0 {
        return hr;
    }
    hr = create_texture(device, buffer, size as SIZE_T, load_info, texture);
    if !hresult.is_null() {
        *hresult = hr;
    }
    hr
}

#[no_mangle]
pub unsafe extern "system" fn D3DX10CreateTextureFromResourceW(
    device: *mut ID3D10Device,
    module: HMODULE,
    resource: *const WCHAR,
    load_info: *mut D3DX10_IMAGE_LOAD_INFO,
    pump: *mut ID3DX10ThreadPump,
    texture: *mut *mut ID3D10Resource,
    hresult: *mut HRESULT,
) -> HRESULT {
    let mut buffer: *mut core::ffi::c_void = core::ptr::null_mut();
    let mut size: DWORD = 0;
    let mut hr: HRESULT;

    if device.is_null() {
        return E_INVALIDARG;
    }

    if !pump.is_null() {
        let mut processor: *mut ID3DX10DataProcessor = core::ptr::null_mut();
        let mut loader: *mut ID3DX10DataLoader = core::ptr::null_mut();

        hr = D3DX10CreateAsyncResourceLoaderW(module, resource, &mut loader);
        if hr < 0 {
            return hr;
        }
        hr = D3DX10CreateAsyncTextureProcessor(device, load_info, &mut processor);
        if hr < 0 {
            ID3DX10DataLoader_Destroy(loader);
            return hr;
        }
        hr = ID3DX10ThreadPump_AddWorkItem(
            pump,
            loader,
            processor,
            hresult,
            texture as *mut *mut core::ffi::c_void,
        );
        if hr < 0 {
            ID3DX10DataLoader_Destroy(loader);
            ID3DX10DataProcessor_Destroy(processor);
        }
        return hr;
    }

    hr = load_resourceW(module, resource, &mut buffer, &mut size);
    if hr < 0 {
        return hr;
    }
    hr = create_texture(device, buffer, size as SIZE_T, load_info, texture);
    if !hresult.is_null() {
        *hresult = hr;
    }
    hr
}
#[no_mangle]
pub unsafe extern "C" fn init_load_info(
    load_info: *const D3DX10_IMAGE_LOAD_INFO,
    out: *mut D3DX10_IMAGE_LOAD_INFO,
) {
    if !load_info.is_null() {
        *out = *load_info;
        return;
    }

    (*out).Width = D3DX10_DEFAULT;
    (*out).Height = D3DX10_DEFAULT;
    (*out).Depth = D3DX10_DEFAULT;
    (*out).FirstMipLevel = D3DX10_DEFAULT;
    (*out).MipLevels = D3DX10_DEFAULT;
    (*out).Usage = D3DX10_DEFAULT;
    (*out).BindFlags = D3DX10_DEFAULT;
    (*out).CpuAccessFlags = D3DX10_DEFAULT;
    (*out).MiscFlags = D3DX10_DEFAULT;
    (*out).Format = D3DX10_DEFAULT;
    (*out).Filter = D3DX10_DEFAULT;
    (*out).MipFilter = D3DX10_DEFAULT;
    (*out).pSrcInfo = ::core::ptr::null_mut::<D3DX10_IMAGE_INFO>();
}

unsafe extern "C" fn dds_get_frame_info(
    frame: *mut IWICDdsFrameDecode,
    img_info: *const D3DX10_IMAGE_INFO,
    format_info: *mut WICDdsFormatInfo,
    stride: *mut ::core::ffi::c_uint,
    frame_size: *mut ::core::ffi::c_uint,
) -> HRESULT {
    let mut width: ::core::ffi::c_uint = 0;
    let mut height: ::core::ffi::c_uint = 0;
    let mut hr: HRESULT;

    hr = IWICDdsFrameDecode_GetFormatInfo(frame, format_info);
    if hr < 0 {
        return hr;
    }
    hr = IWICDdsFrameDecode_GetSizeInBlocks(frame, &raw mut width, &raw mut height);
    if hr < 0 {
        return hr;
    }

    if (*img_info).Format as ::core::ffi::c_uint == (*format_info).DxgiFormat as ::core::ffi::c_uint {
        *stride = (width as UINT).wrapping_mul((*format_info).BytesPerBlock) as ::core::ffi::c_uint;
        *frame_size = (*stride).wrapping_mul(height);
    } else {
        width = width.wrapping_mul((*format_info).BlockWidth as ::core::ffi::c_uint);
        height = height.wrapping_mul((*format_info).BlockHeight as ::core::ffi::c_uint);
        *stride = width
            .wrapping_mul(get_bpp_from_format((*img_info).Format))
            .wrapping_add(7)
            .wrapping_div(8);
        *frame_size = (*stride).wrapping_mul(height);
    }
    return S_OK;
}

unsafe extern "C" fn convert_image(
    factory: *mut IWICImagingFactory,
    frame: *mut IWICBitmapFrameDecode,
    dst_format: *const GUID,
    stride: ::core::ffi::c_uint,
    frame_size: ::core::ffi::c_uint,
    buffer: *mut BYTE,
) -> HRESULT {
    let mut converter: *mut IWICFormatConverter = core::ptr::null_mut();
    let mut can_convert: BOOL = 0;
    let mut src_format: GUID = GUID { Data1: 0, Data2: 0, Data3: 0, Data4: [0; 8] };
    let mut hr: HRESULT;

    hr = IWICBitmapFrameDecode_GetPixelFormat(frame, &mut src_format);
    if hr < 0 {
        return hr;
    }

    if IsEqualGUID!(&mut src_format, dst_format) != false {
        hr = IWICBitmapFrameDecode_CopyPixels(frame, core::ptr::null(), stride as UINT, frame_size as UINT, buffer);
        if hr < 0 {
            return hr;
        }
        return S_OK;
    }

    hr = IWICImagingFactory_CreateFormatConverter(factory, &mut converter);
    if hr < 0 {
        return hr;
    }
    hr = IWICFormatConverter_CanConvert(converter, &mut src_format, dst_format, &mut can_convert);
    if hr < 0 {
        IWICFormatConverter_Release(converter);
        return hr;
    }
    if can_convert == 0 {
        WARN!(
            "Format converting %s to %s is not supported by WIC.\n",
            debugstr_guid(&mut src_format),
            debugstr_guid(dst_format)
        );
        IWICFormatConverter_Release(converter);
        return E_NOTIMPL;
    }
    hr = IWICFormatConverter_Initialize(
        converter,
        frame as *mut IWICBitmapSource,
        dst_format,
        WICBitmapDitherTypeErrorDiffusion,
        core::ptr::null_mut(),
        0 as core::ffi::c_double,
        WICBitmapPaletteTypeCustom,
    );
    if hr < 0 {
        IWICFormatConverter_Release(converter);
        return hr;
    }
    hr = IWICFormatConverter_CopyPixels(converter, core::ptr::null(), stride as UINT, frame_size as UINT, buffer);
    IWICFormatConverter_Release(converter);
    hr
}
#[no_mangle]
pub unsafe extern "C" fn load_texture_data(
    data: *const core::ffi::c_void,
    size: SIZE_T,
    load_info: *mut D3DX10_IMAGE_LOAD_INFO,
    resource_data: *mut *mut D3D10_SUBRESOURCE_DATA,
) -> HRESULT {
    let mut stride: u32 = 0;
    let mut frame_size: u32 = 0;
    let mut i: u32 = 0;
    let mut j: u32 = 0;
    let mut dds_frame: *mut IWICDdsFrameDecode = core::ptr::null_mut();
    let mut frame: *mut IWICBitmapFrameDecode = core::ptr::null_mut();
    let mut factory: *mut IWICImagingFactory = core::ptr::null_mut();
    let mut dds_decoder: *mut IWICDdsDecoder = core::ptr::null_mut();
    let mut decoder: *mut IWICBitmapDecoder = core::ptr::null_mut();
    let mut res_data: *mut BYTE = core::ptr::null_mut();
    let mut buffer: *mut BYTE;
    let mut img_info: D3DX10_IMAGE_INFO = core::mem::zeroed();
    let mut stream: *mut IWICStream = core::ptr::null_mut();
    let mut dst_format: *const GUID;
    let mut hr: HRESULT;

    if (*load_info).Width != D3DX10_DEFAULT {
        FIXME!("load_info->Width is ignored.\n");
    }
    if (*load_info).Height != D3DX10_DEFAULT {
        FIXME!("load_info->Height is ignored.\n");
    }
    if (*load_info).Depth != D3DX10_DEFAULT {
        FIXME!("load_info->Depth is ignored.\n");
    }
    if (*load_info).FirstMipLevel != D3DX10_DEFAULT {
        FIXME!("load_info->FirstMipLevel is ignored.\n");
    }
    if (*load_info).MipLevels != D3DX10_DEFAULT {
        FIXME!("load_info->MipLevels is ignored.\n");
    }
    if (*load_info).Usage != D3DX10_DEFAULT {
        FIXME!("load_info->Usage is ignored.\n");
    }
    if (*load_info).BindFlags != D3DX10_DEFAULT {
        FIXME!("load_info->BindFlags is ignored.\n");
    }
    if (*load_info).CpuAccessFlags != D3DX10_DEFAULT {
        FIXME!("load_info->CpuAccessFlags is ignored.\n");
    }
    if (*load_info).MiscFlags != D3DX10_DEFAULT {
        FIXME!("load_info->MiscFlags is ignored.\n");
    }
    if (*load_info).Format != D3DX10_DEFAULT {
        FIXME!("load_info->Format is ignored.\n");
    }
    if (*load_info).Filter != D3DX10_DEFAULT {
        FIXME!("load_info->Filter is ignored.\n");
    }
    if (*load_info).MipFilter != D3DX10_DEFAULT {
        FIXME!("load_info->MipFilter is ignored.\n");
    }
    if !(*load_info).pSrcInfo.is_null() {
        FIXME!("load_info->pSrcInfo is ignored.\n");
    }

    if D3DX10GetImageInfoFromMemory(data, size, core::ptr::null_mut(), &mut img_info, core::ptr::null_mut()) < 0 {
        return E_FAIL;
    }
    if (!(img_info.MiscFlags & D3D10_RESOURCE_MISC_TEXTURECUBE != 0) || img_info.ArraySize != 6)
        && img_info.ArraySize != 1
    {
        return E_NOTIMPL;
    }

    'end: {
        hr = WICCreateImagingFactory_Proxy(WINCODEC_SDK_VERSION, &mut factory);
        if hr < 0 {
            break 'end;
        }
        hr = IWICImagingFactory_CreateStream(factory, &mut stream);
        if hr < 0 {
            break 'end;
        }
        hr = IWICStream_InitializeFromMemory(stream, data as *mut BYTE, (size) as DWORD);
        if hr < 0 {
            break 'end;
        }
        hr = IWICImagingFactory_CreateDecoderFromStream(factory, stream as *mut IStream, core::ptr::null(), 0, &mut decoder);
        if hr < 0 {
            break 'end;
        }

        if img_info.ImageFileFormat == D3DX10_IFF_DDS {
            let mut format_info: WICDdsFormatInfo = core::mem::zeroed();
            let mut size: size_t = 0;

            hr = IWICBitmapDecoder_QueryInterface(decoder, &IID_IWICDdsDecoder, &mut dds_decoder as *mut _ as *mut *mut core::ffi::c_void);
            if hr < 0 {
                break 'end;
            }

            i = 0;
            while i < img_info.ArraySize {
                j = 0;
                while j < img_info.MipLevels {
                    hr = IWICDdsDecoder_GetFrame(dds_decoder, i, j, 0, &mut frame);
                    if hr < 0 {
                        break 'end;
                    }
                    hr = IWICBitmapFrameDecode_QueryInterface(frame, &IID_IWICDdsFrameDecode, &mut dds_frame as *mut _ as *mut *mut core::ffi::c_void);
                    if hr < 0 {
                        break 'end;
                    }
                    hr = dds_get_frame_info(dds_frame, &img_info, &mut format_info, &mut stride, &mut frame_size);
                    if hr < 0 {
                        break 'end;
                    }

                    if i == 0 && j == 0 {
                        img_info.Width = (img_info.Width + format_info.BlockWidth - 1) & !(format_info.BlockWidth - 1);
                        img_info.Height = (img_info.Height + format_info.BlockHeight - 1) & !(format_info.BlockHeight - 1);
                    }

                    size += core::mem::size_of::<D3D10_SUBRESOURCE_DATA>() + frame_size as size_t;

                    IWICDdsFrameDecode_Release(dds_frame);
                    dds_frame = core::ptr::null_mut();
                    IWICBitmapFrameDecode_Release(frame);
                    frame = core::ptr::null_mut();
                    j += 1;
                }
                i += 1;
            }

            res_data = malloc(size) as *mut BYTE;
            if res_data.is_null() {
                hr = E_FAIL;
                break 'end;
            }
            *resource_data = res_data as *mut D3D10_SUBRESOURCE_DATA;

            size = 0;
            i = 0;
            while i < img_info.ArraySize {
                j = 0;
                while j < img_info.MipLevels {
                    hr = IWICDdsDecoder_GetFrame(dds_decoder, i, j, 0, &mut frame);
                    if hr < 0 {
                        break 'end;
                    }
                    hr = IWICBitmapFrameDecode_QueryInterface(frame, &IID_IWICDdsFrameDecode, &mut dds_frame as *mut _ as *mut *mut core::ffi::c_void);
                    if hr < 0 {
                        break 'end;
                    }
                    hr = dds_get_frame_info(dds_frame, &img_info, &mut format_info, &mut stride, &mut frame_size);
                    if hr < 0 {
                        break 'end;
                    }

                    buffer = res_data.add(core::mem::size_of::<D3D10_SUBRESOURCE_DATA>() * img_info.ArraySize as usize * img_info.MipLevels as usize + size);
                    size += frame_size as size_t;

                    if img_info.Format == format_info.DxgiFormat {
                        hr = IWICDdsFrameDecode_CopyBlocks(dds_frame, core::ptr::null(), stride, frame_size, buffer);
                        if hr < 0 {
                            break 'end;
                        }
                    } else {
                        dst_format = dxgi_format_to_wic_guid(img_info.Format);
                        if dst_format.is_null() {
                            hr = E_FAIL;
                            break 'end;
                        }
                        hr = convert_image(factory, frame, dst_format, stride, frame_size, buffer);
                        if hr < 0 {
                            break 'end;
                        }
                    }

                    IWICDdsFrameDecode_Release(dds_frame);
                    dds_frame = core::ptr::null_mut();
                    IWICBitmapFrameDecode_Release(frame);
                    frame = core::ptr::null_mut();

                    let idx = (i * img_info.MipLevels + j) as isize;
                    (*(*resource_data).offset(idx)).pSysMem = buffer as *const core::ffi::c_void;
                    (*(*resource_data).offset(idx)).SysMemPitch = stride;
                    (*(*resource_data).offset(idx)).SysMemSlicePitch = frame_size;
                    j += 1;
                }
                i += 1;
            }
        } else {
            hr = IWICBitmapDecoder_GetFrame(decoder, 0, &mut frame);
            if hr < 0 {
                break 'end;
            }

            stride = (img_info.Width * get_bpp_from_format(img_info.Format) + 7) / 8;
            frame_size = stride * img_info.Height;

            res_data = malloc(core::mem::size_of::<D3D10_SUBRESOURCE_DATA>() + frame_size as size_t) as *mut BYTE;
            if res_data.is_null() {
                hr = E_FAIL;
                break 'end;
            }
            buffer = res_data.add(core::mem::size_of::<D3D10_SUBRESOURCE_DATA>());

            dst_format = dxgi_format_to_wic_guid(img_info.Format);
            if dst_format.is_null() {
                hr = E_FAIL;
                break 'end;
            }
            hr = convert_image(factory, frame, dst_format, stride, frame_size, buffer);
            if hr < 0 {
                break 'end;
            }

            *resource_data = res_data as *mut D3D10_SUBRESOURCE_DATA;
            (**resource_data).pSysMem = buffer as *const core::ffi::c_void;
            (**resource_data).SysMemPitch = stride;
            (**resource_data).SysMemSlicePitch = frame_size;
        }

        (*load_info).Width = img_info.Width;
        (*load_info).Height = img_info.Height;
        (*load_info).MipLevels = img_info.MipLevels;
        (*load_info).Format = img_info.Format;
        (*load_info).Usage = D3D10_USAGE_DEFAULT;
        (*load_info).BindFlags = D3D10_BIND_SHADER_RESOURCE;
        (*load_info).MiscFlags = img_info.MiscFlags;

        res_data = core::ptr::null_mut();
        hr = S_OK;
    }

    // `end:` cleanup
    if !dds_decoder.is_null() {
        IWICDdsDecoder_Release(dds_decoder);
    }
    if !dds_frame.is_null() {
        IWICDdsFrameDecode_Release(dds_frame);
    }
    free(res_data as *mut core::ffi::c_void);
    if !frame.is_null() {
        IWICBitmapFrameDecode_Release(frame);
    }
    if !decoder.is_null() {
        IWICBitmapDecoder_Release(decoder);
    }
    if !stream.is_null() {
        IWICStream_Release(stream);
    }
    if !factory.is_null() {
        IWICImagingFactory_Release(factory);
    }
    hr
}
#[no_mangle]
pub unsafe extern "C" fn create_d3d_texture(
    device: *mut ID3D10Device,
    load_info: *mut D3DX10_IMAGE_LOAD_INFO,
    resource_data: *mut D3D10_SUBRESOURCE_DATA,
    texture: *mut *mut ID3D10Resource,
) -> HRESULT {
    let mut texture_2d_desc: D3D10_TEXTURE2D_DESC = core::mem::zeroed();
    let mut texture_2d: *mut ID3D10Texture2D = core::ptr::null_mut();
    let mut hr: HRESULT;

    memset(
        &mut texture_2d_desc as *mut D3D10_TEXTURE2D_DESC as *mut core::ffi::c_void,
        0,
        core::mem::size_of::<D3D10_TEXTURE2D_DESC>(),
    );
    texture_2d_desc.Width = (*load_info).Width;
    texture_2d_desc.Height = (*load_info).Height;
    texture_2d_desc.MipLevels = (*load_info).MipLevels;
    texture_2d_desc.ArraySize = if (*load_info).MiscFlags & D3D10_RESOURCE_MISC_TEXTURECUBE != 0 {
        6
    } else {
        1
    };
    texture_2d_desc.Format = (*load_info).Format;
    texture_2d_desc.SampleDesc.Count = 1;
    texture_2d_desc.Usage = (*load_info).Usage;
    texture_2d_desc.BindFlags = (*load_info).BindFlags;
    texture_2d_desc.MiscFlags = (*load_info).MiscFlags;

    hr = ID3D10Device_CreateTexture2D(
        device,
        &mut texture_2d_desc,
        resource_data,
        &mut texture_2d,
    );
    if hr < 0 {
        return hr;
    }

    *texture = texture_2d as *mut ID3D10Resource;
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn D3DX10CreateTextureFromMemory(
    device: *mut ID3D10Device,
    src_data: *const core::ffi::c_void,
    src_data_size: SIZE_T,
    load_info: *mut D3DX10_IMAGE_LOAD_INFO,
    pump: *mut ID3DX10ThreadPump,
    texture: *mut *mut ID3D10Resource,
    hresult: *mut HRESULT,
) -> HRESULT {
    let mut hr: HRESULT;

    if device.is_null() {
        return E_INVALIDARG;
    }
    if src_data.is_null() {
        return E_FAIL;
    }

    if !pump.is_null() {
        let mut processor: *mut ID3DX10DataProcessor = core::ptr::null_mut();
        let mut loader: *mut ID3DX10DataLoader = core::ptr::null_mut();

        hr = D3DX10CreateAsyncMemoryLoader(src_data, src_data_size, &mut loader);
        if hr < 0 {
            return hr;
        }
        hr = D3DX10CreateAsyncTextureProcessor(device, load_info, &mut processor);
        if hr < 0 {
            ID3DX10DataLoader_Destroy(loader);
            return hr;
        }
        hr = ID3DX10ThreadPump_AddWorkItem(
            pump,
            loader,
            processor,
            hresult,
            texture as *mut *mut core::ffi::c_void,
        );
        if hr < 0 {
            ID3DX10DataLoader_Destroy(loader);
            ID3DX10DataProcessor_Destroy(processor);
        }
        return hr;
    }

    hr = create_texture(device, src_data, src_data_size, load_info, texture);
    if !hresult.is_null() {
        *hresult = hr;
    }
    hr
}
