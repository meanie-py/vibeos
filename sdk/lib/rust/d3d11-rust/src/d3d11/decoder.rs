// rustconv-assembly: whole-tu
use crate::prelude::*;
use core::ffi::c_void;
unsafe extern "C" fn impl_from_ID3D11VideoDecoder(iface: *mut ID3D11VideoDecoder) -> *mut d3d_video_decoder {
    (iface as *mut u8).wrapping_sub(core::mem::offset_of!(d3d_video_decoder, ID3D11VideoDecoder_iface)) as *mut d3d_video_decoder
}

unsafe extern "system" fn d3d11_video_decoder_QueryInterface(iface: *mut ID3D11VideoDecoder, riid: *const IID, object: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(riid, &raw const IID_ID3D11VideoDecoder) != false
        || IsEqualGUID!(riid, &raw const IID_ID3D11DeviceChild) != false
        || IsEqualGUID!(riid, &raw const IID_IUnknown) != false
    {
        ID3D11VideoDecoder_AddRef(iface);
        *object = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!(b"%s not implemented, returning E_NOINTERFACE.\n\0".as_ptr() as PCHAR, debugstr_guid(riid));

    *object = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn d3d11_video_decoder_AddRef(iface: *mut ID3D11VideoDecoder) -> ULONG {
    let decoder: *mut d3d_video_decoder = impl_from_ID3D11VideoDecoder(iface);
    let refcount: ULONG = InterlockedIncrement(
        core::ptr::addr_of_mut!((*decoder).refcount) as *mut core::ffi::c_long,
    ) as ULONG;

    return refcount;
}

unsafe extern "system" fn d3d11_video_decoder_Release(iface: *mut ID3D11VideoDecoder) -> ULONG {
    let decoder: *mut d3d_video_decoder = impl_from_ID3D11VideoDecoder(iface);
    let refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*decoder).refcount) as *mut _) as ULONG;

    if refcount == 0 {
        wined3d_decoder_decref((*decoder).wined3d_decoder);
        ID3D11Device5_Release(core::ptr::addr_of_mut!((*(*decoder).device).ID3D11Device5_iface));
        wined3d_private_store_cleanup(core::ptr::addr_of_mut!((*decoder).private_store));
        free(decoder as *mut core::ffi::c_void);
    }

    refcount
}
unsafe extern "system" fn d3d11_video_decoder_GetDevice(iface: *mut ID3D11VideoDecoder, device: *mut *mut ID3D11Device) {
    let decoder: *mut d3d_video_decoder = impl_from_ID3D11VideoDecoder(iface);
    *device = (*decoder).device as *mut ID3D11Device;
    ID3D11Device_AddRef(*device);
}

unsafe extern "system" fn d3d11_video_decoder_GetPrivateData(iface: *mut ID3D11VideoDecoder, guid: *const GUID, data_size: *mut UINT, data: *mut core::ffi::c_void) -> HRESULT {
    let decoder: *mut d3d_video_decoder = impl_from_ID3D11VideoDecoder(iface);

    return d3d_get_private_data(&raw mut (*decoder).private_store, guid, data_size, data);
}

unsafe extern "system" fn d3d11_video_decoder_SetPrivateData(iface: *mut ID3D11VideoDecoder, guid: REFGUID, data_size: UINT, data: *const core::ffi::c_void) -> HRESULT {
    let decoder: *mut d3d_video_decoder = impl_from_ID3D11VideoDecoder(iface);
    return d3d_set_private_data(core::ptr::addr_of_mut!((*decoder).private_store), guid, data_size, data);
}

unsafe extern "system" fn d3d11_video_decoder_SetPrivateDataInterface(iface: *mut ID3D11VideoDecoder, guid: REFGUID, data: *const IUnknown) -> HRESULT {
    let decoder: *mut d3d_video_decoder = impl_from_ID3D11VideoDecoder(iface);

    return d3d_set_private_data_interface(core::ptr::addr_of_mut!((*decoder).private_store), guid, data);
}
unsafe extern "system" fn d3d11_video_decoder_GetCreationParameters(
    iface: *mut ID3D11VideoDecoder,
    desc: *mut D3D11_VIDEO_DECODER_DESC,
    config: *mut D3D11_VIDEO_DECODER_CONFIG,
) -> HRESULT {
    FIXME!("iface %p, desc %p, config %p, stub!\n", iface, desc, config);
    E_NOTIMPL
}
unsafe extern "system" fn d3d11_video_decoder_GetDriverHandle(
    iface: *mut ID3D11VideoDecoder,
    handle: *mut HANDLE,
) -> HRESULT {
    FIXME!("iface %p, handle %p, stub!\n", iface, handle);
    E_NOTIMPL
}
#[no_mangle]
pub unsafe extern "C" fn d3d_video_decoder_create(device: *mut d3d_device, desc: *const D3D11_VIDEO_DECODER_DESC, config: *const D3D11_VIDEO_DECODER_CONFIG, decoder: *mut *mut d3d_video_decoder) -> HRESULT {
    let mut wined3d_desc: wined3d_decoder_desc = core::mem::zeroed();
    let mut object: *mut d3d_video_decoder = core::ptr::null_mut();
    let mut hr: HRESULT;

    object = calloc(1, (core::mem::size_of::<d3d_video_decoder>()) as _) as *mut d3d_video_decoder;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).ID3D11VideoDecoder_iface.lpVtbl =
        core::ptr::addr_of!(d3d11_video_decoder_vtbl) as *const ID3D11VideoDecoderVtbl;
    (*object).refcount = 1;

    wined3d_desc.codec = (*desc).Guid;
    wined3d_desc.width = (*desc).SampleWidth as core::ffi::c_uint;
    wined3d_desc.height = (*desc).SampleHeight as core::ffi::c_uint;
    wined3d_desc.output_format = wined3dformat_from_dxgi_format((*desc).OutputFormat);
    wined3d_desc.long_slice_info = false;

    if IsEqualGUID!(&wined3d_desc.codec, &DXVA_ModeH264_VLD_NoFGT) != false {
        if (*config).ConfigBitstreamRaw == 1 {
            wined3d_desc.long_slice_info = true;
        } else if (*config).ConfigBitstreamRaw != 2 {
            free(object as *mut core::ffi::c_void);
            return E_NOTIMPL;
        }
    }

    hr = wined3d_decoder_create(
        (*device).wined3d_device,
        &mut wined3d_desc,
        &mut (*object).wined3d_decoder,
    );
    if hr < 0 {
        free(object as *mut core::ffi::c_void);
        return hr;
    }

    wined3d_private_store_init(&mut (*object).private_store);
    (*object).device = device;
    ID3D11Device5_AddRef(&mut (*device).ID3D11Device5_iface);

    *decoder = object;
    return S_OK;
}

// COM vtable tables — generated from decoder.c by vtbl_gen.py
/// decoder.c:129 `static const ID3D11VideoDecoderVtbl d3d11_video_decoder_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3d11_video_decoder_vtbl: ID3D11VideoDecoderVtbl = ID3D11VideoDecoderVtbl {
    QueryInterface: Some(d3d11_video_decoder_QueryInterface),
    AddRef: Some(d3d11_video_decoder_AddRef),
    Release: Some(d3d11_video_decoder_Release),
    GetDevice: Some(d3d11_video_decoder_GetDevice),
    GetPrivateData: Some(d3d11_video_decoder_GetPrivateData),
    SetPrivateData: Some(d3d11_video_decoder_SetPrivateData),
    SetPrivateDataInterface: Some(d3d11_video_decoder_SetPrivateDataInterface),
    GetCreationParameters: Some(d3d11_video_decoder_GetCreationParameters),
    GetDriverHandle: Some(d3d11_video_decoder_GetDriverHandle),
};


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * Copyright 2024 Elizabeth Figura for CodeWeavers
//  *
//  * This library is free software; you can redistribute it and/or
//  * modify it under the terms of the GNU Lesser General Public
//  * License as published by the Free Software Foundation; either
//  * version 2.1 of the License, or (at your option) any later version.
//  *
//  * This library is distributed in the hope that it will be useful,
//  * but WITHOUT ANY WARRANTY; without even the implied warranty of
//  * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the GNU
//  * Lesser General Public License for more details.
//  *
//  * You should have received a copy of the GNU Lesser General Public
//  * License along with this library; if not, write to the Free Software
//  * Foundation, Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301, USA
//  *
//  */
//
// #include "d3d11_private.h"
//
// WINE_DEFAULT_DEBUG_CHANNEL(d3d11);
//
// static struct d3d_video_decoder *impl_from_ID3D11VideoDecoder(ID3D11VideoDecoder *iface)
// {
//     return CONTAINING_RECORD(iface, struct d3d_video_decoder, ID3D11VideoDecoder_iface);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_video_decoder_QueryInterface(ID3D11VideoDecoder *iface,
//         REFIID riid, void **object)
// {
//     TRACE("iface %p, riid %s, object %p.\n", iface, debugstr_guid(riid), object);
//
//     if (IsEqualGUID(riid, &IID_ID3D11VideoDecoder)
//             || IsEqualGUID(riid, &IID_ID3D11DeviceChild)
//             || IsEqualGUID(riid, &IID_IUnknown))
//     {
//         ID3D11VideoDecoder_AddRef(iface);
//         *object = iface;
//         return S_OK;
//     }
//
//     WARN("%s not implemented, returning E_NOINTERFACE.\n", debugstr_guid(riid));
//
//     *object = NULL;
//     return E_NOINTERFACE;
// }
//
// static ULONG STDMETHODCALLTYPE d3d11_video_decoder_AddRef(ID3D11VideoDecoder *iface)
// {
//     struct d3d_video_decoder *decoder = impl_from_ID3D11VideoDecoder(iface);
//     ULONG refcount = InterlockedIncrement(&decoder->refcount);
//
//     TRACE("%p increasing refcount to %lu.\n", decoder, refcount);
//
//     return refcount;
// }
//
// static ULONG STDMETHODCALLTYPE d3d11_video_decoder_Release(ID3D11VideoDecoder *iface)
// {
//     struct d3d_video_decoder *decoder = impl_from_ID3D11VideoDecoder(iface);
//     ULONG refcount = InterlockedDecrement(&decoder->refcount);
//
//     TRACE("%p decreasing refcount to %lu.\n", decoder, refcount);
//
//     if (!refcount)
//     {
//         ID3D11Device2_Release(&decoder->device->ID3D11Device2_iface);
//         wined3d_private_store_cleanup(&decoder->private_store);
//         free(decoder);
//     }
//
//     return refcount;
// }
//
// static void STDMETHODCALLTYPE d3d11_video_decoder_GetDevice(ID3D11VideoDecoder *iface, ID3D11Device **device)
// {
//     struct d3d_video_decoder *decoder = impl_from_ID3D11VideoDecoder(iface);
//
//     TRACE("iface %p, device %p.\n", iface, device);
//
//     *device = (ID3D11Device *)decoder->device;
//     ID3D11Device_AddRef(*device);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_video_decoder_GetPrivateData(ID3D11VideoDecoder *iface,
//         REFGUID guid, UINT *data_size, void *data)
// {
//     struct d3d_video_decoder *decoder = impl_from_ID3D11VideoDecoder(iface);
//
//     TRACE("iface %p, guid %s, data_size %p, data %p.\n", iface, debugstr_guid(guid), data_size, data);
//
//     return d3d_get_private_data(&decoder->private_store, guid, data_size, data);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_video_decoder_SetPrivateData(ID3D11VideoDecoder *iface,
//         REFGUID guid, UINT data_size, const void *data)
// {
//     struct d3d_video_decoder *decoder = impl_from_ID3D11VideoDecoder(iface);
//
//     TRACE("iface %p, guid %s, data_size %u, data %p.\n", iface, debugstr_guid(guid), data_size, data);
//
//     return d3d_set_private_data(&decoder->private_store, guid, data_size, data);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_video_decoder_SetPrivateDataInterface(ID3D11VideoDecoder *iface,
//         REFGUID guid, const IUnknown *data)
// {
//     struct d3d_video_decoder *decoder = impl_from_ID3D11VideoDecoder(iface);
//
//     TRACE("iface %p, guid %s, data %p.\n", iface, debugstr_guid(guid), data);
//
//     return d3d_set_private_data_interface(&decoder->private_store, guid, data);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_video_decoder_GetCreationParameters(ID3D11VideoDecoder *iface,
//         D3D11_VIDEO_DECODER_DESC *desc, D3D11_VIDEO_DECODER_CONFIG *config)
// {
//     FIXME("iface %p, desc %p, config %p, stub!\n", iface, desc, config);
//     return E_NOTIMPL;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_video_decoder_GetDriverHandle(ID3D11VideoDecoder *iface, HANDLE *handle)
// {
//     FIXME("iface %p, handle %p, stub!\n", iface, handle);
//     return E_NOTIMPL;
// }
//
// static const struct ID3D11VideoDecoderVtbl d3d11_video_decoder_vtbl =
// {
//     d3d11_video_decoder_QueryInterface,
//     d3d11_video_decoder_AddRef,
//     d3d11_video_decoder_Release,
//     d3d11_video_decoder_GetDevice,
//     d3d11_video_decoder_GetPrivateData,
//     d3d11_video_decoder_SetPrivateData,
//     d3d11_video_decoder_SetPrivateDataInterface,
//     d3d11_video_decoder_GetCreationParameters,
//     d3d11_video_decoder_GetDriverHandle,
// };
//
// HRESULT d3d_video_decoder_create(struct d3d_device *device, const D3D11_VIDEO_DECODER_DESC *desc,
//         const D3D11_VIDEO_DECODER_CONFIG *config, struct d3d_video_decoder **decoder)
// {
//     struct d3d_video_decoder *object;
//
//     if (!(object = calloc(1, sizeof(*object))))
//         return E_OUTOFMEMORY;
//
//     object->ID3D11VideoDecoder_iface.lpVtbl = &d3d11_video_decoder_vtbl;
//     object->refcount = 1;
//
//     wined3d_private_store_init(&object->private_store);
//     object->device = device;
//     ID3D11Device2_AddRef(&device->ID3D11Device2_iface);
//
//     TRACE("Created video decoder %p.\n", object);
//     *decoder = object;
//     return S_OK;
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================

#[no_mangle]
pub unsafe extern "C" fn unsafe_impl_from_ID3D11VideoDecoder(iface: *mut ID3D11VideoDecoder) -> *mut d3d_video_decoder {
    assert!((*iface).lpVtbl == core::ptr::addr_of!(d3d11_video_decoder_vtbl));
    return impl_from_ID3D11VideoDecoder(iface);
}
