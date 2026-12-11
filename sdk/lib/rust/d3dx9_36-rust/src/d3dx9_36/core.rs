// rustconv-assembly: whole-tu
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ID3DXBufferImpl {
    pub ID3DXBuffer_iface: ID3DXBuffer,
    pub ref_: LONG,
    pub buffer: PVOID,
    pub size: DWORD,
}

pub type PID3DXBufferImpl = *mut ID3DXBufferImpl;
unsafe extern "C" fn impl_from_ID3DXBuffer(iface: *mut ID3DXBuffer) -> *mut ID3DXBufferImpl {
    (iface as *mut u8).sub(core::mem::offset_of!(ID3DXBufferImpl, ID3DXBuffer_iface)) as *mut ID3DXBufferImpl
}

unsafe extern "system" fn ID3DXBufferImpl_QueryInterface(iface: *mut ID3DXBuffer, riid: *const IID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(riid, &raw const IID_IUnknown) != false || IsEqualGUID!(riid, &raw const IID_ID3DXBuffer) != false
    {
        IUnknown_AddRef((iface).cast());
        *out = iface as *mut core::ffi::c_void;
        return D3D_OK;
    }

    WARN!(b"%s not implemented, returning E_NOINTERFACE\n\0".as_ptr() as PCHAR, debugstr_guid(riid));

    *out = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn ID3DXBufferImpl_AddRef(iface: *mut ID3DXBuffer) -> ULONG {
    let This: *mut ID3DXBufferImpl = impl_from_ID3DXBuffer(iface);
    let ref_0: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_)) as ULONG;
    return ref_0;
}
unsafe extern "system" fn ID3DXBufferImpl_Release(iface: *mut ID3DXBuffer) -> ULONG {
    let This: *mut ID3DXBufferImpl = impl_from_ID3DXBuffer(iface);
    let ref_0: ULONG = InterlockedDecrement(&raw mut (*This).ref_) as ULONG;
    if ref_0 == 0 {
        free((*This).buffer);
        free(This as *mut core::ffi::c_void);
    }
    ref_0
}
unsafe extern "system" fn ID3DXBufferImpl_GetBufferPointer(iface: *mut ID3DXBuffer) -> *mut core::ffi::c_void {
    TRACE!("iface %p\n", iface);
    let This: *mut ID3DXBufferImpl = impl_from_ID3DXBuffer(iface);

    (*This).buffer
}

unsafe extern "system" fn ID3DXBufferImpl_GetBufferSize(iface: *mut ID3DXBuffer) -> DWORD {
    TRACE!("iface %p\n", iface);
    let This: *mut ID3DXBufferImpl = impl_from_ID3DXBuffer(iface);
    (*This).size
}
unsafe extern "C" fn d3dx9_buffer_init(buffer: *mut ID3DXBufferImpl, size: DWORD) -> HRESULT {
    (*buffer).ID3DXBuffer_iface.lpVtbl = &raw const ID3DXBufferImpl_Vtbl as *const ID3DXBufferVtbl;
    (*buffer).ref_ = 1;
    (*buffer).size = size;

    (*buffer).buffer = calloc(1, size as size_t);
    if (*buffer).buffer.is_null() {
        ERR!(b"Failed to allocate buffer memory\n\0".as_ptr() as PCHAR);
        return E_OUTOFMEMORY;
    }

    D3D_OK
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCreateBuffer(size: DWORD, buffer: *mut *mut ID3DXBuffer) -> HRESULT {
    let mut object: *mut ID3DXBufferImpl;
    let mut hr: HRESULT;

    if buffer.is_null() {
        WARN!("Invalid buffer specified.\n");
        return D3DERR_INVALIDCALL;
    }

    object = calloc(1, core::mem::size_of::<ID3DXBufferImpl>()) as *mut ID3DXBufferImpl;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    hr = d3dx9_buffer_init(object, size);
    if hr < 0 {
        WARN!("Failed to initialize buffer, hr %#lx.\n", hr);
        free(object as *mut core::ffi::c_void);
        return hr;
    }

    *buffer = core::ptr::addr_of_mut!((*object).ID3DXBuffer_iface);

    return D3D_OK;
}

// COM vtable tables — generated from core.c by vtbl_gen.py
/// core.c:100 `static const ID3DXBufferVtbl ID3DXBufferImpl_Vtbl`  (slot order: rust:types_amd64.rs)
pub static ID3DXBufferImpl_Vtbl: ID3DXBufferVtbl = ID3DXBufferVtbl {
    QueryInterface: Some(ID3DXBufferImpl_QueryInterface),
    AddRef: Some(ID3DXBufferImpl_AddRef),
    Release: Some(ID3DXBufferImpl_Release),
    GetBufferPointer: Some(ID3DXBufferImpl_GetBufferPointer),
    GetBufferSize: Some(ID3DXBufferImpl_GetBufferSize),
};


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  *
//  * Copyright 2002 Raphael Junqueira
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
//  */
//
//
// #include "d3dx9_private.h"
//
// WINE_DEFAULT_DEBUG_CHANNEL(d3dx);
//
// struct ID3DXBufferImpl
// {
//     ID3DXBuffer ID3DXBuffer_iface;
//     LONG ref;
//
//     void *buffer;
//     DWORD size;
// };
//
// static inline struct ID3DXBufferImpl *impl_from_ID3DXBuffer(ID3DXBuffer *iface)
// {
//     return CONTAINING_RECORD(iface, struct ID3DXBufferImpl, ID3DXBuffer_iface);
// }
//
// static HRESULT WINAPI ID3DXBufferImpl_QueryInterface(ID3DXBuffer *iface, REFIID riid, void **out)
// {
//     TRACE("iface %p, riid %s, object %p\n", iface, debugstr_guid(riid), out);
//
//     if (IsEqualGUID(riid, &IID_IUnknown) || IsEqualGUID(riid, &IID_ID3DXBuffer))
//     {
//         IUnknown_AddRef(iface);
//         *out = iface;
//         return D3D_OK;
//     }
//
//     WARN("%s not implemented, returning E_NOINTERFACE\n", debugstr_guid(riid));
//
//     *out = NULL;
//     return E_NOINTERFACE;
// }
//
// static ULONG WINAPI ID3DXBufferImpl_AddRef(ID3DXBuffer *iface)
// {
//     struct ID3DXBufferImpl *This = impl_from_ID3DXBuffer(iface);
//     ULONG ref = InterlockedIncrement(&This->ref);
//
//     TRACE("%p increasing refcount to %lu.\n", This, ref);
//
//     return ref;
// }
//
// static ULONG WINAPI ID3DXBufferImpl_Release(ID3DXBuffer *iface)
// {
//     struct ID3DXBufferImpl *This = impl_from_ID3DXBuffer(iface);
//     ULONG ref = InterlockedDecrement(&This->ref);
//
//     TRACE("%p decreasing refcount to %lu.\n", This, ref);
//
//     if (ref == 0)
//     {
//         free(This->buffer);
//         free(This);
//     }
//
//     return ref;
// }
//
// static void *  ID3DXBufferImpl_GetBufferPointer(ID3DXBuffer *iface)
// {
//     struct ID3DXBufferImpl *This = impl_from_ID3DXBuffer(iface);
//
//     TRACE("iface %p\n", iface);
//
//     return This->buffer;
// }
//
// static DWORD WINAPI ID3DXBufferImpl_GetBufferSize(ID3DXBuffer *iface)
// {
//     struct ID3DXBufferImpl *This = impl_from_ID3DXBuffer(iface);
//
//     TRACE("iface %p\n", iface);
//
//     return This->size;
// }
//
// static const struct ID3DXBufferVtbl ID3DXBufferImpl_Vtbl =
// {
//     /* IUnknown methods */
//     ID3DXBufferImpl_QueryInterface,
//     ID3DXBufferImpl_AddRef,
//     ID3DXBufferImpl_Release,
//     /* ID3DXBuffer methods */
//     ID3DXBufferImpl_GetBufferPointer,
//     ID3DXBufferImpl_GetBufferSize
// };
//
// static HRESULT d3dx9_buffer_init(struct ID3DXBufferImpl *buffer, DWORD size)
// {
//     buffer->ID3DXBuffer_iface.lpVtbl = &ID3DXBufferImpl_Vtbl;
//     buffer->ref = 1;
//     buffer->size = size;
//
//     buffer->buffer = calloc(1, size);
//     if (!buffer->buffer)
//     {
//         ERR("Failed to allocate buffer memory\n");
//         return E_OUTOFMEMORY;
//     }
//
//     return D3D_OK;
// }
//
// HRESULT WINAPI D3DXCreateBuffer(DWORD size, ID3DXBuffer **buffer)
// {
//     struct ID3DXBufferImpl *object;
//     HRESULT hr;
//
//     TRACE("size %lu, buffer %p.\n", size, buffer);
//
//     if (!buffer)
//     {
//         WARN("Invalid buffer specified.\n");
//         return D3DERR_INVALIDCALL;
//     }
//
//     object = calloc(1, sizeof(*object));
//     if (!object)
//         return E_OUTOFMEMORY;
//
//     hr = d3dx9_buffer_init(object, size);
//     if (FAILED(hr))
//     {
//         WARN("Failed to initialize buffer, hr %#lx.\n", hr);
//         free(object);
//         return hr;
//     }
//
//     *buffer = &object->ID3DXBuffer_iface;
//
//     TRACE("Created ID3DXBuffer %p.\n", *buffer);
//
//     return D3D_OK;
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
