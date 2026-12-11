use crate::ddraw::ddraw::ddraw_null_wined3d_parent_ops;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
pub const WINE_DEFAULT_DEBUG_CHANNEL_NAME: &str = "ddraw";

unsafe extern "C" fn _dump_executedata(
    lpData: *const D3DEXECUTEDATA,
) {
    // TRACE("dwSize : %lu\n", lpData->dwSize);
    // TRACE("Vertex Offset : %lu Count : %lu\n", lpData->dwVertexOffset, lpData->dwVertexCount);
    // TRACE("Instruction Offset : %lu Length : %lu\n", lpData->dwInstructionOffset, lpData->dwInstructionLength);
    // TRACE("HVertex Offset : %lu\n", lpData->dwHVertexOffset);
}

unsafe extern "C" fn _dump_D3DEXECUTEBUFFERDESC(lpDesc: *const D3DEXECUTEBUFFERDESC) {
    // TRACE("dwSize : %lu\n", lpDesc->dwSize);
    // TRACE("dwFlags : %#lx\n", lpDesc->dwFlags);
    // TRACE("dwCaps : %#lx\n", lpDesc->dwCaps);
    // TRACE("dwBufferSize : %lu\n", lpDesc->dwBufferSize);
    // TRACE("lpData : %p\n", lpDesc->lpData);
}
#[no_mangle]
pub unsafe extern "C" fn d3d_execute_buffer_execute(buffer: *mut d3d_execute_buffer, device: *mut d3d_device) -> HRESULT {
    let is_: DWORD = (*buffer).data.dwInstructionOffset;
    let mut instr: *mut u8 = ((*buffer).desc.lpData as *mut u8).add(is_ as usize);
    let mut i: u32 = 0;
    let mut primitive_size: u32 = 0;
    let mut map_desc: wined3d_map_desc = core::mem::zeroed();
    let mut box_0: wined3d_box = core::mem::zeroed();
    let mut hr: HRESULT;

    if ((TRACE_ON!(__wine_dbch_ddraw)) != 0) {
        _dump_executedata(&raw mut (*buffer).data);
    }

    hr = d3d_execute_buffer_stage_vertices(buffer);
    if hr < 0 {
        return hr;
    }

    'end_of_buffer: loop {
        let current: *mut D3DINSTRUCTION = instr as *mut D3DINSTRUCTION;
        let count: WORD = (*current).wCount;
        let size: BYTE = (*current).bSize;
        instr = instr.add(core::mem::size_of::<D3DINSTRUCTION>());
        primitive_size = 0;

        match (*current).bOpcode as u32 {
            D3DOP_POINT => {
                let p: *const D3DPOINT = instr as *mut D3DPOINT;
                wined3d_device_context_set_primitive_type((*device).immediate_context, WINED3D_PT_POINTLIST, 0);
                wined3d_stateblock_set_stream_source(
                    (*device).state,
                    0,
                    (*buffer).dst_vertex_buffer,
                    0,
                    (core::mem::size_of::<D3DTLVERTEX>()) as UINT,
                );
                wined3d_stateblock_set_vertex_declaration(
                    (*device).state,
                    ddraw_find_decl((*device).ddraw, D3DFVF_TLVERTEX),
                );
                d3d_device_apply_state(device, (FALSE) as BOOL);
                i = 0;
                while i < count as u32 {
                    wined3d_device_context_draw(
                        (*device).immediate_context,
                        (*p.add(i as usize)).wFirst as u32,
                        (*p.add(i as usize)).wCount as u32,
                        0,
                        0,
                    );
                    i += 1;
                }
                instr = instr.add(core::mem::size_of::<D3DPOINT>() * count as usize);
                continue;
            }

            D3DOP_LINE => {
                primitive_size = 2;
                wined3d_device_context_set_primitive_type((*device).immediate_context, WINED3D_PT_LINELIST, 0);
            }

            D3DOP_TRIANGLE => {}

            D3DOP_MATRIXLOAD => {
                WARN!(b"MATRIXLOAD-s     (%u)\n\0".as_ptr() as PCHAR, count as u32);
                instr = instr.add(count as usize * size as usize);
                continue;
            }

            D3DOP_MATRIXMULTIPLY => {
                TRACE!(b"MATRIXMULTIPLY   (%d)\n\0".as_ptr() as PCHAR, count as i32);
                i = 0;
                while i < count as u32 {
                    let ci: *mut D3DMATRIXMULTIPLY = instr as *mut D3DMATRIXMULTIPLY;
                    let a: *mut wined3d_matrix;
                    let b: *mut wined3d_matrix;
                    let c: *mut wined3d_matrix;

                    a = ddraw_get_object(
                        core::ptr::null_mut(),
                        ((*ci).hDestMatrix as DWORD).wrapping_sub(1),
                        DDRAW_HANDLE_MATRIX,
                    ) as *mut wined3d_matrix;
                    b = ddraw_get_object(
                        core::ptr::null_mut(),
                        ((*ci).hSrcMatrix1 as DWORD).wrapping_sub(1),
                        DDRAW_HANDLE_MATRIX,
                    ) as *mut wined3d_matrix;
                    c = ddraw_get_object(
                        core::ptr::null_mut(),
                        ((*ci).hSrcMatrix2 as DWORD).wrapping_sub(1),
                        DDRAW_HANDLE_MATRIX,
                    ) as *mut wined3d_matrix;

                    if a.is_null() || b.is_null() || c.is_null() {
                        ERR!(
                            b"Invalid matrix handle (a %#lx -> %p, b %#lx -> %p, c %#lx -> %p).\n\0".as_ptr() as PCHAR,
                            (*ci).hDestMatrix,
                            a,
                            (*ci).hSrcMatrix1,
                            b,
                            (*ci).hSrcMatrix2,
                            c,
                        );
                    } else {
                        multiply_matrix(a, c, b);
                    }
                    instr = instr.add(size as usize);
                    i += 1;
                }
                continue;
            }

            D3DOP_STATETRANSFORM => {
                TRACE!(b"STATETRANSFORM   (%d)\n\0".as_ptr() as PCHAR, count as i32);
                i = 0;
                while i < count as u32 {
                    let ci: *mut D3DSTATE = instr as *mut D3DSTATE;
                    let m: *mut D3DMATRIX;

                    m = ddraw_get_object(
                        core::ptr::null_mut(),
                        ((*(*ci).__bindgen_anon_2.dwArg.as_ptr().add(0 as usize)) as DWORD)
                            .wrapping_sub(1),
                        DDRAW_HANDLE_MATRIX,
                    ) as *mut D3DMATRIX;
                    if m.is_null() {
                        ERR!(
                            b"Invalid matrix handle %#lx.\n\0".as_ptr() as PCHAR,
                            (*(*ci).__bindgen_anon_2.dwArg.as_ptr().add(0 as usize)),
                        );
                    } else {
                        if (*ci).__bindgen_anon_1.dtstTransformStateType == D3DTRANSFORMSTATE_WORLD {
                            (*device).world = (*(*ci).__bindgen_anon_2.dwArg.as_ptr().add(0 as usize));
                        }
                        if (*ci).__bindgen_anon_1.dtstTransformStateType == D3DTRANSFORMSTATE_VIEW {
                            (*device).view = (*(*ci).__bindgen_anon_2.dwArg.as_ptr().add(0 as usize));
                        }
                        if (*ci).__bindgen_anon_1.dtstTransformStateType == D3DTRANSFORMSTATE_PROJECTION {
                            (*device).proj = (*(*ci).__bindgen_anon_2.dwArg.as_ptr().add(0 as usize));
                        }
                        IDirect3DDevice3_SetTransform(
                            &raw mut (*device).IDirect3DDevice3_iface,
                            (*ci).__bindgen_anon_1.dtstTransformStateType,
                            m,
                        );
                    }
                    instr = instr.add(size as usize);
                    i += 1;
                }
                continue;
            }

            D3DOP_STATELIGHT => {
                TRACE!(b"STATELIGHT       (%d)\n\0".as_ptr() as PCHAR, count as i32);
                i = 0;
                while i < count as u32 {
                    let ci: *mut D3DSTATE = instr as *mut D3DSTATE;
                    if IDirect3DDevice3_SetLightState(
                        &raw mut (*device).IDirect3DDevice3_iface,
                        (*ci).__bindgen_anon_1.dlstLightStateType,
                        (*(*ci).__bindgen_anon_2.dwArg.as_ptr().add(0 as usize)),
                    ) < 0
                    {
                        WARN!(b"Failed to set light state.\n\0".as_ptr() as PCHAR);
                    }
                    instr = instr.add(size as usize);
                    i += 1;
                }
                continue;
            }

            D3DOP_STATERENDER => {
                TRACE!(b"STATERENDER      (%d)\n\0".as_ptr() as PCHAR, count as i32);
                i = 0;
                while i < count as u32 {
                    let ci: *mut D3DSTATE = instr as *mut D3DSTATE;
                    if IDirect3DDevice3_SetRenderState(
                        &raw mut (*device).IDirect3DDevice3_iface,
                        (*ci).__bindgen_anon_1.drstRenderStateType,
                        (*(*ci).__bindgen_anon_2.dwArg.as_ptr().add(0 as usize)),
                    ) < 0
                    {
                        WARN!(b"Failed to set render state.\n\0".as_ptr() as PCHAR);
                    }
                    instr = instr.add(size as usize);
                    i += 1;
                }
                continue;
            }

            D3DOP_PROCESSVERTICES => {
                TRACE!(b"PROCESSVERTICES  (%d)\n\0".as_ptr() as PCHAR, count as i32);
                i = 0;
                while i < count as u32 {
                    let ci: *mut D3DPROCESSVERTICES = instr as *mut D3DPROCESSVERTICES;
                    let op: DWORD = (*ci).dwFlags & D3DPROCESSVERTICES_OPMASK;

                    if ((*ci).dwFlags & D3DPROCESSVERTICES_UPDATEEXTENTS) != 0 {
                        FIXME!(b"D3DPROCESSVERTICES_UPDATEEXTENTS not implemented.\n\0".as_ptr() as PCHAR);
                    }
                    if ((*ci).dwFlags & D3DPROCESSVERTICES_NOCOLOR) != 0 {
                        FIXME!(b"D3DPROCESSVERTICES_NOCOLOR not implemented.\n\0".as_ptr() as PCHAR);
                    }

                    match op {
                        D3DPROCESSVERTICES_TRANSFORMLIGHT | D3DPROCESSVERTICES_TRANSFORM => {
                            wined3d_stateblock_set_stream_source(
                                (*device).state,
                                0,
                                (*buffer).src_vertex_buffer,
                                0,
                                (core::mem::size_of::<D3DVERTEX>()) as UINT,
                            );
                            wined3d_stateblock_set_render_state(
                                (*device).state,
                                WINED3D_RS_LIGHTING,
                                (op == D3DPROCESSVERTICES_TRANSFORMLIGHT && (*device).material != 0) as u32,
                            );
                            wined3d_stateblock_set_vertex_declaration(
                                (*device).state,
                                ddraw_find_decl(
                                    (*device).ddraw,
                                    if op == D3DPROCESSVERTICES_TRANSFORMLIGHT {
                                        D3DFVF_VERTEX
                                    } else {
                                        D3DFVF_LVERTEX
                                    },
                                ),
                            );
                            d3d_device_sync_surfaces(device);
                            wined3d_device_process_vertices(
                                (*device).wined3d_device,
                                (*device).state,
                                (*ci).wStart as u32,
                                (*ci).wDest as u32,
                                (*ci).dwCount,
                                (*buffer).dst_vertex_buffer,
                                core::ptr::null_mut(),
                                0,
                                D3DFVF_TLVERTEX,
                            );
                        }

                        D3DPROCESSVERTICES_COPY => {
                            box_0.left = (*ci).wStart as u32 * (core::mem::size_of::<D3DTLVERTEX>()) as u32;
                            box_0.right = box_0.left + (*ci).dwCount * (core::mem::size_of::<D3DTLVERTEX>()) as u32;
                            box_0.front = 0;
                            box_0.top = box_0.front;
                            box_0.back = 1;
                            box_0.bottom = box_0.back;
                            wined3d_device_context_copy_sub_resource_region(
                                (*device).immediate_context,
                                wined3d_buffer_get_resource((*buffer).dst_vertex_buffer),
                                0,
                                (*ci).wDest as u32 * (core::mem::size_of::<D3DTLVERTEX>()) as u32,
                                0,
                                0,
                                wined3d_buffer_get_resource((*buffer).src_vertex_buffer),
                                0,
                                &raw mut box_0,
                                0,
                            );
                        }

                        _ => {
                            FIXME!(b"Unhandled vertex processing op %#lx.\n\0".as_ptr() as PCHAR, op);
                        }
                    }

                    instr = instr.add(size as usize);
                    i += 1;
                }
                continue;
            }

            D3DOP_TEXTURELOAD => {
                TRACE!(b"TEXTURELOAD    (%u)\n\0".as_ptr() as PCHAR, count as u32);
                i = 0;
                while i < count as u32 {
                    'body: {
                        let ci: *mut D3DTEXTURELOAD = instr as *mut D3DTEXTURELOAD;
                        let dst: *mut ddraw_surface;
                        let src: *mut ddraw_surface;

                        instr = instr.add(size as usize);

                        dst = ddraw_get_object(
                            core::ptr::null_mut(),
                            ((*ci).hDestTexture as DWORD).wrapping_sub(1),
                            DDRAW_HANDLE_SURFACE,
                        ) as *mut ddraw_surface;
                        if dst.is_null() {
                            WARN!(b"Invalid destination texture handle %#lx.\n\0".as_ptr() as PCHAR, (*ci).hDestTexture);
                            break 'body;
                        }
                        src = ddraw_get_object(
                            core::ptr::null_mut(),
                            ((*ci).hSrcTexture as DWORD).wrapping_sub(1),
                            DDRAW_HANDLE_SURFACE,
                        ) as *mut ddraw_surface;
                        if src.is_null() {
                            WARN!(b"Invalid source texture handle %#lx.\n\0".as_ptr() as PCHAR, (*ci).hSrcTexture);
                            break 'body;
                        }

                        IDirect3DTexture2_Load(
                            &raw mut (*dst).IDirect3DTexture2_iface,
                            &raw mut (*src).IDirect3DTexture2_iface,
                        );
                    }
                    i += 1;
                }
                continue;
            }

            D3DOP_EXIT => {
                TRACE!(b"EXIT             (%u)\n\0".as_ptr() as PCHAR, count as u32);
                instr = instr.add(size as usize);
                break 'end_of_buffer;
            }

            D3DOP_BRANCHFORWARD => {
                TRACE!(b"BRANCHFORWARD    (%d)\n\0".as_ptr() as PCHAR, count as i32);
                i = 0;
                while i < count as u32 {
                    let ci: *mut D3DBRANCH = instr as *mut D3DBRANCH;

                    if ((*buffer).data.dsStatus.dwStatus & (*ci).dwMask) == (*ci).dwValue {
                        if (*ci).bNegate == 0 {
                            if (*ci).dwOffset != 0 {
                                instr = (current as *mut u8).offset((*ci).dwOffset as isize);
                                break;
                            }
                        }
                    } else {
                        if (*ci).bNegate != 0 {
                            if (*ci).dwOffset != 0 {
                                instr = (current as *mut u8).offset((*ci).dwOffset as isize);
                                break;
                            }
                        }
                    }

                    instr = instr.add(size as usize);
                    i += 1;
                }
                continue;
            }

            D3DOP_SPAN => {
                WARN!(b"SPAN-s           (%u)\n\0".as_ptr() as PCHAR, count as u32);
                instr = instr.add(count as usize * size as usize);
                continue;
            }

            D3DOP_SETSTATUS => {
                TRACE!(b"SETSTATUS        (%d)\n\0".as_ptr() as PCHAR, count as i32);
                i = 0;
                while i < count as u32 {
                    (*buffer).data.dsStatus = *(instr as *mut D3DSTATUS);
                    instr = instr.add(size as usize);
                    i += 1;
                }
                continue;
            }

            _ => {
                ERR!(b"Unhandled OpCode %#x.\n\0".as_ptr() as PCHAR, (*current).bOpcode as u32);
                instr = instr.add(count as usize * size as usize);
                continue;
            }
        }

        let indices: *mut WORD;
        let mut index_pos: u32 = (*buffer).index_pos;
        let mut index_count: u32 = 0;

        if count == 0 {
            continue;
        }

        if primitive_size == 0 {
            wined3d_device_context_set_primitive_type((*device).immediate_context, WINED3D_PT_TRIANGLELIST, 0);
            primitive_size = 3;
        }

        index_count = count as u32 * primitive_size;
        if (*buffer).index_size < index_count {
            let new_size: u32 = max!((*buffer).index_size * 2, index_count);
            let mut new_buffer: *mut wined3d_buffer = core::ptr::null_mut();
            let mut desc: wined3d_buffer_desc = core::mem::zeroed();

            desc.byte_width = new_size * core::mem::size_of::<WORD>() as u32;
            desc.usage = WINED3DUSAGE_DYNAMIC | WINED3DUSAGE_STATICDECL;
            desc.bind_flags = WINED3D_BIND_INDEX_BUFFER;
            desc.access = WINED3D_RESOURCE_ACCESS_GPU | WINED3D_RESOURCE_ACCESS_MAP_W;
            desc.misc_flags = 0;
            desc.structure_byte_stride = 0;

            hr = wined3d_buffer_create(
                (*device).wined3d_device,
                &raw mut desc,
                core::ptr::null(),
                core::ptr::null_mut(),
                &raw const ddraw_null_wined3d_parent_ops,
                &raw mut new_buffer,
            );
            if hr < 0 {
                return hr;
            }

            (*buffer).index_size = new_size;
            if !(*buffer).index_buffer.is_null() {
                wined3d_buffer_decref((*buffer).index_buffer);
            }
            (*buffer).index_buffer = new_buffer;
            index_pos = 0;
        } else if (*buffer).index_size - index_count < index_pos {
            index_pos = 0;
        }

        box_0.left = index_pos * core::mem::size_of::<WORD>() as u32;
        box_0.right = (index_pos + index_count) * core::mem::size_of::<WORD>() as u32;
        hr = wined3d_resource_map(
            wined3d_buffer_get_resource((*buffer).index_buffer),
            0,
            &raw mut map_desc,
            &raw mut box_0,
            WINED3D_MAP_WRITE | (if index_pos != 0 { WINED3D_MAP_NOOVERWRITE } else { WINED3D_MAP_DISCARD }),
        );
        if hr < 0 {
            return hr;
        }
        indices = map_desc.data as *mut WORD;

        i = 0;
        while i < count as u32 {
            let ci: *mut D3DTRIANGLE = instr as *mut D3DTRIANGLE;

            if ((TRACE_ON!(__wine_dbch_ddraw)) != 0) {
                if ((*ci).wFlags as u32 & D3DTRIFLAG_EDGEENABLE1) != 0 {
                    TRACE!(b"EDGEENABLE1 \0".as_ptr() as PCHAR);
                }
                if ((*ci).wFlags as u32 & D3DTRIFLAG_EDGEENABLE2) != 0 {
                    TRACE!(b"EDGEENABLE2 \0".as_ptr() as PCHAR);
                }
                if ((*ci).wFlags as u32 & D3DTRIFLAG_EDGEENABLE1) != 0 {
                    TRACE!(b"EDGEENABLE3 \0".as_ptr() as PCHAR);
                }
                if (*ci).wFlags as u32 == D3DTRIFLAG_EVEN {
                    TRACE!(b"EVEN \0".as_ptr() as PCHAR);
                }
                if (*ci).wFlags as u32 == D3DTRIFLAG_ODD {
                    TRACE!(b"ODD \0".as_ptr() as PCHAR);
                }
                if (*ci).wFlags as u32 == D3DTRIFLAG_START {
                    TRACE!(b"START \0".as_ptr() as PCHAR);
                }
                if ((*ci).wFlags as u32 > 0) && ((*ci).wFlags as (u32) < 30) {
                    TRACE!(b"STARTFLAT(%u) \0".as_ptr() as PCHAR, (*ci).wFlags as u32);
                }
            }

            match primitive_size {
                3 => {
                    *indices.add(((i * primitive_size) + 2) as usize) = (*ci).__bindgen_anon_3.v3;
                    *indices.add(((i * primitive_size) + 1) as usize) = (*ci).__bindgen_anon_2.v2;
                    *indices.add((i * primitive_size) as usize) = (*ci).__bindgen_anon_1.v1;
                }
                2 => {
                    *indices.add(((i * primitive_size) + 1) as usize) = (*ci).__bindgen_anon_2.v2;
                    *indices.add((i * primitive_size) as usize) = (*ci).__bindgen_anon_1.v1;
                }
                _ => {}
            }

            instr = instr.add(size as usize);
            i += 1;
        }

        wined3d_resource_unmap(wined3d_buffer_get_resource((*buffer).index_buffer), 0);

        wined3d_stateblock_set_stream_source(
            (*device).state,
            0,
            (*buffer).dst_vertex_buffer,
            0,
            (core::mem::size_of::<D3DTLVERTEX>()) as UINT,
        );
        wined3d_stateblock_set_vertex_declaration(
            (*device).state,
            ddraw_find_decl((*device).ddraw, D3DFVF_TLVERTEX),
        );
        wined3d_stateblock_set_index_buffer((*device).state, (*buffer).index_buffer, WINED3DFMT_R16_UINT);
        d3d_device_apply_state(device, (FALSE) as BOOL);
        wined3d_device_context_draw_indexed(
            (*device).immediate_context,
            0,
            index_pos,
            index_count,
            0,
            0,
        );

        (*buffer).index_pos = index_pos + index_count;
    }

    return D3D_OK;
}

unsafe extern "C" fn impl_from_IDirect3DExecuteBuffer(
    iface: *mut IDirect3DExecuteBuffer,
) -> *mut d3d_execute_buffer {
    return CONTAINING_RECORD!(iface, d3d_execute_buffer, IDirect3DExecuteBuffer_iface);
}

unsafe extern "system" fn d3d_execute_buffer_QueryInterface(iface: *mut IDirect3DExecuteBuffer, iid: *const IID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(core::ptr::addr_of!(IID_IDirect3DExecuteBuffer), iid)
            != false
            || IsEqualGUID!(core::ptr::addr_of!(IID_IUnknown), iid) != false
    {
        IDirect3DExecuteBuffer_AddRef(iface);
        *out = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!("%s not implemented, returning E_NOINTERFACE.\n", debugstr_guid(iid));

    *out = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn d3d_execute_buffer_AddRef(iface: *mut IDirect3DExecuteBuffer) -> ULONG {
    let buffer: *mut d3d_execute_buffer = impl_from_IDirect3DExecuteBuffer(iface);
    let ref_: ULONG = InterlockedIncrement(&raw mut (*buffer).ref_) as ULONG;

    return ref_;
}

unsafe extern "system" fn d3d_execute_buffer_Release(iface: *mut IDirect3DExecuteBuffer) -> ULONG {
    let buffer: *mut d3d_execute_buffer = impl_from_IDirect3DExecuteBuffer(iface);
    let ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*buffer).ref_) as *mut i32) as ULONG;

    if ref_0 == 0 {
        if (*buffer).need_free != 0 {
            free((*buffer).desc.lpData);
        }
        if !(*buffer).index_buffer.is_null() {
            wined3d_buffer_decref((*buffer).index_buffer);
        }
        if !(*buffer).dst_vertex_buffer.is_null() {
            wined3d_buffer_decref((*buffer).src_vertex_buffer);
            wined3d_buffer_decref((*buffer).dst_vertex_buffer);
        }
        free(buffer as *mut core::ffi::c_void);
    }

    return ref_0;
}
unsafe extern "system" fn d3d_execute_buffer_Initialize(
    iface: *mut IDirect3DExecuteBuffer,
    device: *mut IDirect3DDevice,
    desc: *mut D3DEXECUTEBUFFERDESC,
) -> HRESULT {
    // TRACE("iface %p, device %p, desc %p.\n", iface, device, desc);
    D3D_OK
}

unsafe extern "system" fn d3d_execute_buffer_Lock(
    iface: *mut IDirect3DExecuteBuffer,
    desc: *mut D3DEXECUTEBUFFERDESC,
) -> HRESULT {
    let buffer: *mut d3d_execute_buffer = impl_from_IDirect3DExecuteBuffer(iface);
    let mut dwSize: DWORD;

    dwSize = (*desc).dwSize;
    memcpy(
        desc as *mut core::ffi::c_void,
        core::ptr::addr_of_mut!((*buffer).desc) as *const core::ffi::c_void,
        dwSize as usize,
    );

    if ((TRACE_ON!(__wine_dbch_ddraw)) != 0) {
        _dump_D3DEXECUTEBUFFERDESC(desc);
    }
    return D3D_OK;
}
unsafe extern "system" fn d3d_execute_buffer_Unlock(
    iface: *mut IDirect3DExecuteBuffer,
) -> HRESULT {
    // TRACE("iface %p.\n", iface);
    D3D_OK
}

unsafe extern "system" fn d3d_execute_buffer_SetExecuteData(iface: *mut IDirect3DExecuteBuffer, data: *mut D3DEXECUTEDATA) -> HRESULT {
    let buffer: *mut d3d_execute_buffer = impl_from_IDirect3DExecuteBuffer(iface);

    if (*data).dwSize as usize != core::mem::size_of::<D3DEXECUTEDATA>() {
        WARN!(b"data->dwSize is %lu, returning DDERR_INVALIDPARAMS.\n\0".as_ptr() as PCHAR, (*data).dwSize);
        return DDERR_INVALIDPARAMS;
    }

    memcpy(
        core::ptr::addr_of_mut!((*buffer).data) as *mut core::ffi::c_void,
        data as *const core::ffi::c_void,
        (*data).dwSize as usize,
    );

    if ((TRACE_ON!(__wine_dbch_ddraw)) != 0) {
        _dump_executedata(data);
    }

    D3D_OK
}

unsafe extern "system" fn d3d_execute_buffer_GetExecuteData(iface: *mut IDirect3DExecuteBuffer, data: *mut D3DEXECUTEDATA) -> HRESULT {
    let mut buffer: *mut d3d_execute_buffer = impl_from_IDirect3DExecuteBuffer(iface);

    if ((TRACE_ON!(__wine_dbch_ddraw)) != 0) {
        TRACE!("iface %p, data %p.\n", iface, data);
    }

    /* Tests show that dwSize is ignored. */
    memcpy(
        data as *mut core::ffi::c_void,
        core::ptr::addr_of_mut!((*buffer).data) as *const core::ffi::c_void,
        core::mem::size_of::<D3DEXECUTEDATA>(),
    );

    if ((TRACE_ON!(__wine_dbch_ddraw)) != 0) {
        TRACE!("Returning data :\n");
        _dump_executedata(data);
    }

    return DD_OK;
}
unsafe extern "system" fn d3d_execute_buffer_Validate(
    iface: *mut IDirect3DExecuteBuffer,
    offset: *mut DWORD,
    callback: LPD3DVALIDATECALLBACK,
    context: *mut core::ffi::c_void,
    reserved: DWORD,
) -> HRESULT {
    // TRACE("iface %p, offset %p, callback %p, context %p, reserved %#lx.\n", iface, offset, callback, context, reserved);
    WARN!("Not implemented.\n");
    DDERR_UNSUPPORTED
}
unsafe extern "system" fn d3d_execute_buffer_Optimize(
    iface: *mut IDirect3DExecuteBuffer,
    reserved: DWORD,
) -> HRESULT {
    // TRACE("iface %p, reserved %#lx.\n", iface, reserved);
    WARN!("Not implemented.\n");
    DDERR_UNSUPPORTED
}
#[no_mangle]
pub unsafe extern "C" fn d3d_execute_buffer_init(
    mut execute_buffer: *mut d3d_execute_buffer,
    mut device: *mut d3d_device,
    mut desc: *mut D3DEXECUTEBUFFERDESC,
) -> HRESULT {
    (*execute_buffer).IDirect3DExecuteBuffer_iface.lpVtbl =
        core::ptr::addr_of!(d3d_execute_buffer_vtbl) as *const IDirect3DExecuteBufferVtbl;
    (*execute_buffer).ref_ = 1 as LONG;
    (*execute_buffer).d3ddev = device;

    /* Initializes memory */
    memcpy(
        core::ptr::addr_of_mut!((*execute_buffer).desc) as *mut core::ffi::c_void,
        desc as *const core::ffi::c_void,
        (*desc).dwSize as size_t,
    );

    /* No buffer given */
    if ((*execute_buffer).desc.dwFlags & (D3DDEB_LPDATA as DWORD)) == 0 {
        (*execute_buffer).desc.lpData = core::ptr::null_mut();
    }

    /* No buffer size given */
    if ((*execute_buffer).desc.dwFlags & (D3DDEB_BUFSIZE as DWORD)) == 0 {
        (*execute_buffer).desc.dwBufferSize = 0 as DWORD;
    }

    /* Create buffer if asked */
    if (*execute_buffer).desc.lpData.is_null() && (*execute_buffer).desc.dwBufferSize != 0 {
        (*execute_buffer).need_free = TRUE as BOOL;
        (*execute_buffer).desc.lpData = calloc(
            (1 as size_t) as _,
            ((*execute_buffer).desc.dwBufferSize as size_t) as _,
        );
        if (*execute_buffer).desc.lpData.is_null() {
            ERR!("Failed to allocate execute buffer data.\n");
            return DDERR_OUTOFMEMORY as HRESULT;
        }
    }

    (*execute_buffer).desc.dwFlags |= D3DDEB_LPDATA as DWORD;

    return D3D_OK as HRESULT;
}
#[no_mangle]
pub unsafe extern "C" fn unsafe_impl_from_IDirect3DExecuteBuffer(iface: *mut IDirect3DExecuteBuffer) -> *mut d3d_execute_buffer {
    if iface.is_null() {
        return core::ptr::null_mut();
    }
    assert!((*iface).lpVtbl as *const _ == core::ptr::addr_of!(d3d_execute_buffer_vtbl));

    return impl_from_IDirect3DExecuteBuffer(iface);
}

// COM vtable tables — generated from executebuffer.c by vtbl_gen.py
/// executebuffer.c:742 `static const IDirect3DExecuteBufferVtbl d3d_execute_buffer_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3d_execute_buffer_vtbl: IDirect3DExecuteBufferVtbl = IDirect3DExecuteBufferVtbl {
    QueryInterface: Some(d3d_execute_buffer_QueryInterface),
    AddRef: Some(d3d_execute_buffer_AddRef),
    Release: Some(d3d_execute_buffer_Release),
    Initialize: Some(d3d_execute_buffer_Initialize),
    Lock: Some(d3d_execute_buffer_Lock),
    Unlock: Some(d3d_execute_buffer_Unlock),
    SetExecuteData: Some(d3d_execute_buffer_SetExecuteData),
    GetExecuteData: Some(d3d_execute_buffer_GetExecuteData),
    Validate: Some(d3d_execute_buffer_Validate),
    Optimize: Some(d3d_execute_buffer_Optimize),
};

unsafe extern "C" fn d3d_execute_buffer_has_process_vertices(buffer: *const d3d_execute_buffer) -> bool {
    let instr_offset: DWORD = (*buffer).data.dwInstructionOffset;
    let buf_size: DWORD = (*buffer).desc.dwBufferSize;
    let base: *const BYTE = (*buffer).desc.lpData as *const BYTE;
    let mut p: *const BYTE = core::ptr::null::<BYTE>();
    let mut end: *const BYTE = core::ptr::null::<BYTE>();
    let mut op_found: bool = false;

    if base.is_null() || buf_size == 0 || instr_offset >= buf_size {
        return false;
    }

    end = base.offset(buf_size as isize);
    p = base.offset(instr_offset as isize);
    while end.offset_from(p) as ::core::ffi::c_longlong as usize
        >= core::mem::size_of::<D3DINSTRUCTION>() as usize
    {
        let inst: *const D3DINSTRUCTION = p as *const D3DINSTRUCTION;
        let payload: *const BYTE =
            p.offset(core::mem::size_of::<D3DINSTRUCTION>() as usize as isize);
        let payload_size: usize =
            ((*inst).bSize as usize).wrapping_mul((*inst).wCount as usize);

        if (*inst).bOpcode as ::core::ffi::c_int == D3DOP_EXIT as ::core::ffi::c_int {
            break;
        }

        if (*inst).bOpcode as ::core::ffi::c_int == D3DOP_PROCESSVERTICES as ::core::ffi::c_int {
            op_found = true;
            break;
        }

        /* Scan can't continue with bad payload_size, but assuming true only costs one copy */
        if payload_size > end.offset_from(payload) as ::core::ffi::c_longlong as usize {
            op_found = true;
            break;
        }

        /* advance is at least sizeof(core::mem::size_of::<D3DINSTRUCTION>()), so this always progresses */
        p = payload.offset(payload_size as isize);
    }

    op_found
}

unsafe extern "C" fn d3d_execute_buffer_stage_vertices(buffer: *mut d3d_execute_buffer) -> HRESULT {
    let mut buf_size: DWORD = (*buffer).desc.dwBufferSize;
    let mut vertex_offset: DWORD = (*buffer).data.dwVertexOffset;
    let mut map_desc: wined3d_map_desc = core::mem::zeroed();
    let mut box_0: wined3d_box = core::mem::zeroed();
    let mut vertex_count: ::core::ffi::c_uint = 0;
    let mut hr: HRESULT = 0;

    if buf_size == 0 || vertex_offset >= buf_size {
        return D3D_OK;
    }

    if !d3d_execute_buffer_has_process_vertices(buffer) {
        return D3D_OK;
    }

    vertex_count = ((buf_size - vertex_offset) as usize
        / ::core::mem::size_of::<D3DVERTEX>()) as ::core::ffi::c_uint;

    if (*buffer).vertex_size < vertex_count {
        let new_size: ::core::ffi::c_uint = max!(
            vertex_count,
            (*buffer).vertex_size * 2,
        );
        let mut src_buffer: *mut wined3d_buffer = core::ptr::null_mut();
        let mut dst_buffer: *mut wined3d_buffer = core::ptr::null_mut();
        let mut desc: wined3d_buffer_desc = core::mem::zeroed();

        desc.byte_width = (new_size as usize
            * ::core::mem::size_of::<D3DVERTEX>()) as ::core::ffi::c_uint;
        desc.usage = 0;
        desc.bind_flags = WINED3D_BIND_VERTEX_BUFFER;
        desc.access = WINED3D_RESOURCE_ACCESS_CPU | WINED3D_RESOURCE_ACCESS_MAP_R | WINED3D_RESOURCE_ACCESS_MAP_W;
        desc.misc_flags = 0;
        desc.structure_byte_stride = 0;

        hr = wined3d_buffer_create(
            (*(*buffer).d3ddev).wined3d_device,
            &mut desc,
            core::ptr::null(),
            core::ptr::null_mut(),
            &ddraw_null_wined3d_parent_ops,
            &mut src_buffer,
        );
        if hr < 0 {
            return hr;
        }

        desc.byte_width = (new_size as usize
            * ::core::mem::size_of::<D3DTLVERTEX>()) as ::core::ffi::c_uint;
        desc.usage = WINED3DUSAGE_STATICDECL;
        desc.access = WINED3D_RESOURCE_ACCESS_GPU | WINED3D_RESOURCE_ACCESS_MAP_W;

        hr = wined3d_buffer_create(
            (*(*buffer).d3ddev).wined3d_device,
            &mut desc,
            core::ptr::null(),
            core::ptr::null_mut(),
            &ddraw_null_wined3d_parent_ops,
            &mut dst_buffer,
        );
        if hr < 0 {
            wined3d_buffer_decref(src_buffer);
            return hr;
        }

        if !(*buffer).dst_vertex_buffer.is_null() {
            wined3d_buffer_decref((*buffer).src_vertex_buffer);
            wined3d_buffer_decref((*buffer).dst_vertex_buffer);
        }
        (*buffer).src_vertex_buffer = src_buffer;
        (*buffer).dst_vertex_buffer = dst_buffer;
        (*buffer).vertex_size = new_size;
    }

    box_0.left = 0;
    box_0.right = (vertex_count as usize
        * ::core::mem::size_of::<D3DVERTEX>()) as UINT;

    hr = wined3d_resource_map(
        wined3d_buffer_get_resource((*buffer).src_vertex_buffer),
        0,
        &mut map_desc,
        &mut box_0,
        WINED3D_MAP_WRITE,
    );
    if hr < 0 {
        return hr;
    }

    memcpy(
        map_desc.data,
        ((*buffer).desc.lpData as *mut BYTE).add(vertex_offset as usize) as *const ::core::ffi::c_void,
        vertex_count as usize * ::core::mem::size_of::<D3DVERTEX>(),
    );

    wined3d_resource_unmap(
        wined3d_buffer_get_resource((*buffer).src_vertex_buffer),
        0,
    );
    return D3D_OK;
}
