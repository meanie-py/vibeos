// rustconv-assembly: whole-tu
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
#[repr(C)]
#[derive(Copy, Clone)]
pub struct d3dx9_line {
    pub ID3DXLine_iface: ID3DXLine,
    pub ref_: LONG,
    pub device: *mut IDirect3DDevice9,
    pub state: *mut IDirect3DStateBlock9,
    pub width: FLOAT,
}
unsafe extern "C" fn impl_from_ID3DXLine(iface: *mut ID3DXLine) -> *mut d3dx9_line {
    (iface as *mut u8).wrapping_sub(core::mem::offset_of!(d3dx9_line, ID3DXLine_iface)) as *mut d3dx9_line
}

unsafe extern "system" fn d3dx9_line_QueryInterface(iface: *mut ID3DXLine, riid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(riid, &IID_ID3DXLine) != false
        || IsEqualGUID!(riid, &IID_IUnknown) != false
    {
        ID3DXLine_AddRef(iface);
        *out = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!(b"%s not implemented, returning E_NOINTERFACE.\n\0".as_ptr() as PCHAR, debugstr_guid(riid));

    *out = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn d3dx9_line_AddRef(iface: *mut ID3DXLine) -> ULONG {
    let line: *mut d3dx9_line = impl_from_ID3DXLine(iface);
    let refcount: ULONG = InterlockedIncrement(&raw mut (*line).ref_) as ULONG;
    TRACE!("%p increasing refcount to %lu.\n", line, refcount);

    refcount
}

unsafe extern "system" fn d3dx9_line_Release(iface: *mut ID3DXLine) -> ULONG {
    let line: *mut d3dx9_line = impl_from_ID3DXLine(iface);
    let refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*line).ref_)) as ULONG;
    TRACE!("%p decreasing refcount to %lu.\n", line, refcount);

    if refcount == 0 {
        IDirect3DDevice9_Release((*line).device);
        free(line as *mut core::ffi::c_void);
    }

    refcount
}

unsafe extern "system" fn d3dx9_line_GetDevice(iface: *mut ID3DXLine, device: *mut *mut IDirect3DDevice9) -> HRESULT {
    TRACE!("iface %p, device %p.\n", iface, device);
    let line: *mut d3dx9_line = impl_from_ID3DXLine(iface);
    if device.is_null() {
        return D3DERR_INVALIDCALL;
    }
    *device = (*line).device;
    IDirect3DDevice9_AddRef((*line).device);
    return D3D_OK;
}
unsafe extern "system" fn d3dx9_line_Begin(iface: *mut ID3DXLine) -> HRESULT {
    TRACE!("iface %p.\n", iface);
    let line: *mut d3dx9_line = impl_from_ID3DXLine(iface);
    let mut identity: D3DXMATRIX = core::mem::zeroed();
    let mut projection: D3DXMATRIX = core::mem::zeroed();
    let mut vp: D3DVIEWPORT9 = core::mem::zeroed();

    if !(*line).state.is_null() {
        return D3DERR_INVALIDCALL;
    }

    if IDirect3DDevice9_CreateStateBlock((*line).device, D3DSBT_ALL, &raw mut (*line).state) < 0 {
        return D3DXERR_INVALIDDATA;
    }

    let failed: bool = 'body: {
        if IDirect3DDevice9_GetViewport((*line).device, &raw mut vp) < 0 {
            break 'body true;
        }

        D3DXMatrixIdentity(&raw mut identity);
        D3DXMatrixOrthoOffCenterLH(&raw mut projection, 0.0f32, vp.Width as FLOAT, vp.Height as FLOAT, 0.0f32, 0.0f32, 1.0f32);

        if IDirect3DDevice9_SetTransform((*line).device, D3DTS_WORLD, &raw mut identity) < 0 {
            break 'body true;
        }
        if IDirect3DDevice9_SetTransform((*line).device, D3DTS_VIEW, &raw mut identity) < 0 {
            break 'body true;
        }
        if IDirect3DDevice9_SetTransform((*line).device, D3DTS_PROJECTION, &raw mut projection) < 0 {
            break 'body true;
        }

        if IDirect3DDevice9_SetRenderState((*line).device, D3DRS_LIGHTING, FALSE) < 0 {
            break 'body true;
        }
        if IDirect3DDevice9_SetRenderState((*line).device, D3DRS_FOGENABLE, FALSE) < 0 {
            break 'body true;
        }
        if IDirect3DDevice9_SetRenderState((*line).device, D3DRS_SHADEMODE, D3DSHADE_FLAT) < 0 {
            break 'body true;
        }
        if IDirect3DDevice9_SetRenderState((*line).device, D3DRS_ALPHABLENDENABLE, TRUE) < 0 {
            break 'body true;
        }
        if IDirect3DDevice9_SetRenderState((*line).device, D3DRS_SRCBLEND, D3DBLEND_SRCALPHA) < 0 {
            break 'body true;
        }
        if IDirect3DDevice9_SetRenderState((*line).device, D3DRS_DESTBLEND, D3DBLEND_INVSRCALPHA) < 0 {
            break 'body true;
        }

        false
    };

    if !failed {
        return D3D_OK;
    }

    IDirect3DStateBlock9_Apply((*line).state);
    IDirect3DStateBlock9_Release((*line).state);
    (*line).state = core::ptr::null_mut();
    return D3DXERR_INVALIDDATA;
}
unsafe extern "system" fn d3dx9_line_Draw(
    iface: *mut ID3DXLine,
    vertex_list: *const D3DXVECTOR2,
    vertex_list_count: DWORD,
    color: D3DCOLOR,
) -> HRESULT {
    FIXME!("iface %p, vertex_list %p, vertex_list_count %lu, color 0x%08lx stub!\n", iface, vertex_list, vertex_list_count, color);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx9_line_DrawTransform(
    iface: *mut ID3DXLine,
    vertex_list: *const D3DXVECTOR3,
    vertex_list_count: DWORD,
    transform: *const D3DXMATRIX,
    color: D3DCOLOR,
) -> HRESULT {
    FIXME!("iface %p, vertex_list %p, vertex_list_count %lu, transform %p, color 0x%08lx stub!\n", iface, vertex_list, vertex_list_count, transform, color);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx9_line_SetPattern(
    iface: *mut ID3DXLine,
    pattern: DWORD,
) -> HRESULT {
    FIXME!("iface %p, pattern 0x%08lx stub!\n", iface, pattern);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx9_line_GetPattern(iface: *mut ID3DXLine) -> DWORD {
    FIXME!("iface %p stub!\n", iface);
    0xffffffff
}
unsafe extern "system" fn d3dx9_line_SetPatternScale(
    iface: *mut ID3DXLine,
    scale: f32,
) -> HRESULT {
    FIXME!("iface %p, scale %.8e stub!\n", iface, scale as core::ffi::c_double);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx9_line_GetPatternScale(iface: *mut ID3DXLine) -> FLOAT {
    FIXME!("iface %p stub!\n", iface);
    return 1.0f32;
}

unsafe extern "system" fn d3dx9_line_SetWidth(iface: *mut ID3DXLine, width: FLOAT) -> HRESULT {
    TRACE!("iface %p, width %.8e.\n", iface, width);
    let line: *mut d3dx9_line = impl_from_ID3DXLine(iface);
    if width <= 0.0f32 {
        return D3DERR_INVALIDCALL;
    }
    (*line).width = width;
    return D3D_OK;
}

unsafe extern "system" fn d3dx9_line_GetWidth(iface: *mut ID3DXLine) -> FLOAT {
    TRACE!("iface %p.\n", iface);
    let line: *mut d3dx9_line = impl_from_ID3DXLine(iface);

    (*line).width
}
unsafe extern "system" fn d3dx9_line_SetAntialias(
    iface: *mut ID3DXLine,
    antialias: BOOL,
) -> HRESULT {
    FIXME!("iface %p, antialias %#x stub!\n", iface, antialias);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx9_line_GetAntialias(iface: *mut ID3DXLine) -> BOOL {
    FIXME!("iface %p stub!\n", iface);
    (FALSE as i32)
}
unsafe extern "system" fn d3dx9_line_SetGLLines(
    iface: *mut ID3DXLine,
    gl_lines: BOOL,
) -> HRESULT {
    FIXME!("iface %p, gl_lines %#x stub!\n", iface, gl_lines);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx9_line_GetGLLines(iface: *mut ID3DXLine) -> BOOL {
    FIXME!("iface %p stub!\n", iface);
    (FALSE as i32)
}

unsafe extern "system" fn d3dx9_line_End(iface: *mut ID3DXLine) -> HRESULT {
    TRACE!("iface %p.\n", iface);
    let line: *mut d3dx9_line = impl_from_ID3DXLine(iface);
    if (*line).state.is_null() {
        return D3DERR_INVALIDCALL;
    }
    let hr: HRESULT = IDirect3DStateBlock9_Apply((*line).state);
    IDirect3DStateBlock9_Release((*line).state);
    (*line).state = core::ptr::null_mut();
    if hr < 0 {
        return D3DXERR_INVALIDDATA;
    }
    return D3D_OK;
}
unsafe extern "system" fn d3dx9_line_OnLostDevice(iface: *mut ID3DXLine) -> HRESULT {
    FIXME!("iface %p stub!\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx9_line_OnResetDevice(iface: *mut ID3DXLine) -> HRESULT {
    FIXME!("iface %p stub!\n", iface);
    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCreateLine(
    device: *mut IDirect3DDevice9,
    line: *mut *mut ID3DXLine,
) -> HRESULT {
    TRACE!("device %p, line %p.\n", device, line);
    let mut object: *mut d3dx9_line = core::ptr::null_mut();
    if device.is_null() || line.is_null() {
        return D3DERR_INVALIDCALL;
    }
    object = calloc(1 as size_t, core::mem::size_of::<d3dx9_line>() as size_t) as *mut d3dx9_line;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }
    (*object).ID3DXLine_iface.lpVtbl = core::ptr::addr_of!(d3dx9_line_vtbl) as *const ID3DXLineVtbl;
    (*object).ref_ = 1 as LONG;
    (*object).device = device;
    IDirect3DDevice9_AddRef(device);
    (*object).width = 1.0f32;
    *line = core::ptr::addr_of_mut!((*object).ID3DXLine_iface) as *mut ID3DXLine;
    return D3D_OK;
}

// COM vtable tables — generated from line.c by vtbl_gen.py
/// line.c:279 `static const ID3DXLineVtbl d3dx9_line_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3dx9_line_vtbl: ID3DXLineVtbl = ID3DXLineVtbl {
    QueryInterface: Some(d3dx9_line_QueryInterface),
    AddRef: Some(d3dx9_line_AddRef),
    Release: Some(d3dx9_line_Release),
    GetDevice: Some(d3dx9_line_GetDevice),
    Begin: Some(d3dx9_line_Begin),
    Draw: Some(d3dx9_line_Draw),
    DrawTransform: Some(d3dx9_line_DrawTransform),
    SetPattern: Some(d3dx9_line_SetPattern),
    GetPattern: Some(d3dx9_line_GetPattern),
    SetPatternScale: Some(d3dx9_line_SetPatternScale),
    GetPatternScale: Some(d3dx9_line_GetPatternScale),
    SetWidth: Some(d3dx9_line_SetWidth),
    GetWidth: Some(d3dx9_line_GetWidth),
    SetAntialias: Some(d3dx9_line_SetAntialias),
    GetAntialias: Some(d3dx9_line_GetAntialias),
    SetGLLines: Some(d3dx9_line_SetGLLines),
    GetGLLines: Some(d3dx9_line_GetGLLines),
    End: Some(d3dx9_line_End),
    OnLostDevice: Some(d3dx9_line_OnLostDevice),
    OnResetDevice: Some(d3dx9_line_OnResetDevice),
};


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * Copyright 2010 Christian Costa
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
//
// #include "d3dx9_private.h"
//
// WINE_DEFAULT_DEBUG_CHANNEL(d3dx);
//
// struct d3dx9_line
// {
//     ID3DXLine ID3DXLine_iface;
//     LONG ref;
//
//     IDirect3DDevice9 *device;
//     IDirect3DStateBlock9 *state;
//     float width;
// };
//
// static inline struct d3dx9_line *impl_from_ID3DXLine(ID3DXLine *iface)
// {
//     return CONTAINING_RECORD(iface, struct d3dx9_line, ID3DXLine_iface);
// }
//
// static HRESULT WINAPI d3dx9_line_QueryInterface(ID3DXLine *iface, REFIID riid, void **out)
// {
//     TRACE("iface %p, riid %s, out %p.\n", iface, debugstr_guid(riid), out);
//
//     if (IsEqualGUID(riid, &IID_ID3DXLine)
//             || IsEqualGUID(riid, &IID_IUnknown))
//     {
//         ID3DXLine_AddRef(iface);
//         *out = iface;
//         return S_OK;
//     }
//
//     WARN("%s not implemented, returning E_NOINTERFACE.\n", debugstr_guid(riid));
//
//     *out = NULL;
//     return E_NOINTERFACE;
// }
//
// static ULONG WINAPI d3dx9_line_AddRef(ID3DXLine *iface)
// {
//     struct d3dx9_line *line = impl_from_ID3DXLine(iface);
//     ULONG refcount = InterlockedIncrement(&line->ref);
//
//     TRACE("%p increasing refcount to %lu.\n", line, refcount);
//
//     return refcount;
// }
//
// static ULONG WINAPI d3dx9_line_Release(ID3DXLine *iface)
// {
//     struct d3dx9_line *line = impl_from_ID3DXLine(iface);
//     ULONG refcount = InterlockedDecrement(&line->ref);
//
//     TRACE("%p decreasing refcount to %lu.\n", line, refcount);
//
//     if (!refcount)
//     {
//         IDirect3DDevice9_Release(line->device);
//         free(line);
//     }
//
//     return refcount;
// }
//
// static HRESULT WINAPI d3dx9_line_GetDevice(struct ID3DXLine *iface, struct IDirect3DDevice9 **device)
// {
//     struct d3dx9_line *line = impl_from_ID3DXLine(iface);
//
//     TRACE("iface %p, device %p.\n", iface, device);
//
//     if (!device)
//         return D3DERR_INVALIDCALL;
//
//     *device = line->device;
//     IDirect3DDevice9_AddRef(line->device);
//
//     return D3D_OK;
// }
//
// static HRESULT WINAPI d3dx9_line_Begin(ID3DXLine *iface)
// {
//     struct d3dx9_line *line = impl_from_ID3DXLine(iface);
//     D3DXMATRIX identity, projection;
//     D3DVIEWPORT9 vp;
//
//     TRACE("iface %p.\n", iface);
//
//     if (line->state)
//         return D3DERR_INVALIDCALL;
//
//     if (FAILED(IDirect3DDevice9_CreateStateBlock(line->device, D3DSBT_ALL, &line->state)))
//         return D3DXERR_INVALIDDATA;
//
//     if (FAILED(IDirect3DDevice9_GetViewport(line->device, &vp)))
//         goto failed;
//
//     D3DXMatrixIdentity(&identity);
//     D3DXMatrixOrthoOffCenterLH(&projection, 0.0, (FLOAT)vp.Width, (FLOAT)vp.Height, 0.0, 0.0, 1.0);
//
//     if (FAILED(IDirect3DDevice9_SetTransform(line->device, D3DTS_WORLD, &identity)))
//         goto failed;
//     if (FAILED(IDirect3DDevice9_SetTransform(line->device, D3DTS_VIEW, &identity)))
//         goto failed;
//     if (FAILED(IDirect3DDevice9_SetTransform(line->device, D3DTS_PROJECTION, &projection)))
//         goto failed;
//
//     if (FAILED(IDirect3DDevice9_SetRenderState(line->device, D3DRS_LIGHTING, FALSE)))
//         goto failed;
//     if (FAILED(IDirect3DDevice9_SetRenderState(line->device, D3DRS_FOGENABLE, FALSE)))
//         goto failed;
//     if (FAILED(IDirect3DDevice9_SetRenderState(line->device, D3DRS_SHADEMODE, D3DSHADE_FLAT)))
//         goto failed;
//     if (FAILED(IDirect3DDevice9_SetRenderState(line->device, D3DRS_ALPHABLENDENABLE, TRUE)))
//         goto failed;
//     if (FAILED(IDirect3DDevice9_SetRenderState(line->device, D3DRS_SRCBLEND, D3DBLEND_SRCALPHA)))
//         goto failed;
//     if (FAILED(IDirect3DDevice9_SetRenderState(line->device, D3DRS_DESTBLEND, D3DBLEND_INVSRCALPHA)))
//         goto failed;
//
//     return D3D_OK;
//
// failed:
//     IDirect3DStateBlock9_Apply(line->state);
//     IDirect3DStateBlock9_Release(line->state);
//     line->state = NULL;
//     return D3DXERR_INVALIDDATA;
// }
//
// static HRESULT WINAPI d3dx9_line_Draw(ID3DXLine *iface, const D3DXVECTOR2 *vertex_list,
//         DWORD vertex_list_count, D3DCOLOR color)
// {
//     FIXME("iface %p, vertex_list %p, vertex_list_count %lu, color 0x%08lx stub!\n",
//             iface, vertex_list, vertex_list_count, color);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI d3dx9_line_DrawTransform(ID3DXLine *iface, const D3DXVECTOR3 *vertex_list,
//         DWORD vertex_list_count, const D3DXMATRIX *transform, D3DCOLOR color)
// {
//     FIXME("iface %p, vertex_list %p, vertex_list_count %lu, transform %p, color 0x%08lx stub!\n",
//             iface, vertex_list, vertex_list_count, transform, color);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI d3dx9_line_SetPattern(ID3DXLine *iface, DWORD pattern)
// {
//     FIXME("iface %p, pattern 0x%08lx stub!\n", iface, pattern);
//
//     return E_NOTIMPL;
// }
//
// static DWORD WINAPI d3dx9_line_GetPattern(ID3DXLine *iface)
// {
//     FIXME("iface %p stub!\n", iface);
//
//     return 0xffffffff;
// }
//
// static HRESULT WINAPI d3dx9_line_SetPatternScale(ID3DXLine *iface, float scale)
// {
//     FIXME("iface %p, scale %.8e stub!\n", iface, scale);
//
//     return E_NOTIMPL;
// }
//
// static float WINAPI d3dx9_line_GetPatternScale(ID3DXLine *iface)
// {
//     FIXME("iface %p stub!\n", iface);
//
//     return 1.0f;
// }
//
// static HRESULT WINAPI d3dx9_line_SetWidth(ID3DXLine *iface, float width)
// {
//     struct d3dx9_line *line = impl_from_ID3DXLine(iface);
//
//     TRACE("iface %p, width %.8e.\n", iface, width);
//
//     if (width <= 0.0f)
//         return D3DERR_INVALIDCALL;
//
//     line->width = width;
//
//     return D3D_OK;
// }
//
// static float WINAPI d3dx9_line_GetWidth(ID3DXLine *iface)
// {
//     struct d3dx9_line *line = impl_from_ID3DXLine(iface);
//
//     TRACE("iface %p.\n", iface);
//
//     return line->width;
// }
//
// static HRESULT WINAPI d3dx9_line_SetAntialias(ID3DXLine *iface, BOOL antialias)
// {
//     FIXME("iface %p, antialias %#x stub!\n", iface, antialias);
//
//     return E_NOTIMPL;
// }
//
// static BOOL WINAPI d3dx9_line_GetAntialias(ID3DXLine *iface)
// {
//     FIXME("iface %p stub!\n", iface);
//
//     return FALSE;
// }
//
// static HRESULT WINAPI d3dx9_line_SetGLLines(ID3DXLine *iface, BOOL gl_lines)
// {
//     FIXME("iface %p, gl_lines %#x stub!\n", iface, gl_lines);
//
//     return E_NOTIMPL;
// }
//
// static BOOL WINAPI d3dx9_line_GetGLLines(ID3DXLine *iface)
// {
//     FIXME("iface %p stub!\n", iface);
//
//     return FALSE;
// }
//
// static HRESULT WINAPI d3dx9_line_End(ID3DXLine *iface)
// {
//     struct d3dx9_line *line = impl_from_ID3DXLine(iface);
//
//     HRESULT hr;
//
//     TRACE("iface %p.\n", iface);
//
//     if (!line->state)
//         return D3DERR_INVALIDCALL;
//
//     hr = IDirect3DStateBlock9_Apply(line->state);
//     IDirect3DStateBlock9_Release(line->state);
//     line->state = NULL;
//
//     if (FAILED(hr))
//         return D3DXERR_INVALIDDATA;
//
//     return D3D_OK;
// }
//
// static HRESULT WINAPI d3dx9_line_OnLostDevice(ID3DXLine *iface)
// {
//     FIXME("iface %p stub!\n", iface);
//
//     return E_NOTIMPL;
// }
// static HRESULT WINAPI d3dx9_line_OnResetDevice(ID3DXLine *iface)
// {
//     FIXME("iface %p stub!\n", iface);
//
//     return S_OK;
// }
//
// static const struct ID3DXLineVtbl d3dx9_line_vtbl =
// {
//     d3dx9_line_QueryInterface,
//     d3dx9_line_AddRef,
//     d3dx9_line_Release,
//     d3dx9_line_GetDevice,
//     d3dx9_line_Begin,
//     d3dx9_line_Draw,
//     d3dx9_line_DrawTransform,
//     d3dx9_line_SetPattern,
//     d3dx9_line_GetPattern,
//     d3dx9_line_SetPatternScale,
//     d3dx9_line_GetPatternScale,
//     d3dx9_line_SetWidth,
//     d3dx9_line_GetWidth,
//     d3dx9_line_SetAntialias,
//     d3dx9_line_GetAntialias,
//     d3dx9_line_SetGLLines,
//     d3dx9_line_GetGLLines,
//     d3dx9_line_End,
//     d3dx9_line_OnLostDevice,
//     d3dx9_line_OnResetDevice,
// };
//
// HRESULT WINAPI D3DXCreateLine(struct IDirect3DDevice9 *device, struct ID3DXLine **line)
// {
//     struct d3dx9_line *object;
//
//     TRACE("device %p, line %p.\n", device, line);
//
//     if (!device || !line)
//         return D3DERR_INVALIDCALL;
//
//     if (!(object = calloc(1, sizeof(*object))))
//         return E_OUTOFMEMORY;
//
//     object->ID3DXLine_iface.lpVtbl = &d3dx9_line_vtbl;
//     object->ref = 1;
//     object->device = device;
//     IDirect3DDevice9_AddRef(device);
//     object->width = 1.0f;
//
//     *line = &object->ID3DXLine_iface;
//
//     return D3D_OK;
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
