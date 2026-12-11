use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
#[repr(C)]
pub struct d3d10_stateblock {
    pub ID3D10StateBlock_iface: ID3D10StateBlock,
    pub refcount: LONG,

    pub device: *mut ID3D10Device,
    pub mask: D3D10_STATE_BLOCK_MASK,

    pub vs: *mut ID3D10VertexShader,
    pub vs_samplers: [*mut ID3D10SamplerState; D3D10_COMMONSHADER_SAMPLER_SLOT_COUNT as usize],
    pub vs_resources: [*mut ID3D10ShaderResourceView; D3D10_COMMONSHADER_INPUT_RESOURCE_SLOT_COUNT as usize],
    pub vs_cbs: [*mut ID3D10Buffer; D3D10_COMMONSHADER_CONSTANT_BUFFER_API_SLOT_COUNT as usize],
    pub gs: *mut ID3D10GeometryShader,
    pub gs_samplers: [*mut ID3D10SamplerState; D3D10_COMMONSHADER_SAMPLER_SLOT_COUNT as usize],
    pub gs_resources: [*mut ID3D10ShaderResourceView; D3D10_COMMONSHADER_INPUT_RESOURCE_SLOT_COUNT as usize],
    pub gs_cbs: [*mut ID3D10Buffer; D3D10_COMMONSHADER_CONSTANT_BUFFER_API_SLOT_COUNT as usize],
    pub ps: *mut ID3D10PixelShader,
    pub ps_samplers: [*mut ID3D10SamplerState; D3D10_COMMONSHADER_SAMPLER_SLOT_COUNT as usize],
    pub ps_resources: [*mut ID3D10ShaderResourceView; D3D10_COMMONSHADER_INPUT_RESOURCE_SLOT_COUNT as usize],
    pub ps_cbs: [*mut ID3D10Buffer; D3D10_COMMONSHADER_CONSTANT_BUFFER_API_SLOT_COUNT as usize],
    pub vbs: [*mut ID3D10Buffer; D3D10_IA_VERTEX_INPUT_RESOURCE_SLOT_COUNT as usize],
    pub vb_strides: [UINT; D3D10_IA_VERTEX_INPUT_RESOURCE_SLOT_COUNT as usize],
    pub vb_offsets: [UINT; D3D10_IA_VERTEX_INPUT_RESOURCE_SLOT_COUNT as usize],
    pub ib: *mut ID3D10Buffer,
    pub ib_format: DXGI_FORMAT,
    pub ib_offset: UINT,
    pub il: *mut ID3D10InputLayout,
    pub topology: D3D10_PRIMITIVE_TOPOLOGY,
    pub rtvs: [*mut ID3D10RenderTargetView; D3D10_SIMULTANEOUS_RENDER_TARGET_COUNT as usize],
    pub dsv: *mut ID3D10DepthStencilView,
    pub dss: *mut ID3D10DepthStencilState,
    pub stencil_ref: UINT,
    pub bs: *mut ID3D10BlendState,
    pub blend_factor: [f32; 4],
    pub sample_mask: UINT,
    pub vps: [D3D10_VIEWPORT; D3D10_VIEWPORT_AND_SCISSORRECT_OBJECT_COUNT_PER_PIPELINE as usize],
    pub scissor_rects: [D3D10_RECT; D3D10_VIEWPORT_AND_SCISSORRECT_OBJECT_COUNT_PER_PIPELINE as usize],
    pub rs: *mut ID3D10RasterizerState,
    pub so_buffers: [*mut ID3D10Buffer; D3D10_SO_BUFFER_SLOT_COUNT as usize],
    pub so_offsets: [UINT; D3D10_SO_BUFFER_SLOT_COUNT as usize],
    pub predicate: *mut ID3D10Predicate,
    pub predicate_value: BOOL,
}
unsafe extern "C" fn debug_d3d10_device_state_types(t: D3D10_DEVICE_STATE_TYPES) -> *const ::core::ffi::c_char {
    match t {
        D3D10_DST_SO_BUFFERS => return concat!(stringify!(D3D10_DST_SO_BUFFERS), "\0").as_ptr() as *const ::core::ffi::c_char,
        D3D10_DST_OM_RENDER_TARGETS => return concat!(stringify!(D3D10_DST_OM_RENDER_TARGETS), "\0").as_ptr() as *const ::core::ffi::c_char,
        D3D10_DST_OM_DEPTH_STENCIL_STATE => return concat!(stringify!(D3D10_DST_OM_DEPTH_STENCIL_STATE), "\0").as_ptr() as *const ::core::ffi::c_char,
        D3D10_DST_OM_BLEND_STATE => return concat!(stringify!(D3D10_DST_OM_BLEND_STATE), "\0").as_ptr() as *const ::core::ffi::c_char,
        D3D10_DST_VS => return concat!(stringify!(D3D10_DST_VS), "\0").as_ptr() as *const ::core::ffi::c_char,
        D3D10_DST_VS_SAMPLERS => return concat!(stringify!(D3D10_DST_VS_SAMPLERS), "\0").as_ptr() as *const ::core::ffi::c_char,
        D3D10_DST_VS_SHADER_RESOURCES => return concat!(stringify!(D3D10_DST_VS_SHADER_RESOURCES), "\0").as_ptr() as *const ::core::ffi::c_char,
        D3D10_DST_VS_CONSTANT_BUFFERS => return concat!(stringify!(D3D10_DST_VS_CONSTANT_BUFFERS), "\0").as_ptr() as *const ::core::ffi::c_char,
        D3D10_DST_GS => return concat!(stringify!(D3D10_DST_GS), "\0").as_ptr() as *const ::core::ffi::c_char,
        D3D10_DST_GS_SAMPLERS => return concat!(stringify!(D3D10_DST_GS_SAMPLERS), "\0").as_ptr() as *const ::core::ffi::c_char,
        D3D10_DST_GS_SHADER_RESOURCES => return concat!(stringify!(D3D10_DST_GS_SHADER_RESOURCES), "\0").as_ptr() as *const ::core::ffi::c_char,
        D3D10_DST_GS_CONSTANT_BUFFERS => return concat!(stringify!(D3D10_DST_GS_CONSTANT_BUFFERS), "\0").as_ptr() as *const ::core::ffi::c_char,
        D3D10_DST_PS => return concat!(stringify!(D3D10_DST_PS), "\0").as_ptr() as *const ::core::ffi::c_char,
        D3D10_DST_PS_SAMPLERS => return concat!(stringify!(D3D10_DST_PS_SAMPLERS), "\0").as_ptr() as *const ::core::ffi::c_char,
        D3D10_DST_PS_SHADER_RESOURCES => return concat!(stringify!(D3D10_DST_PS_SHADER_RESOURCES), "\0").as_ptr() as *const ::core::ffi::c_char,
        D3D10_DST_PS_CONSTANT_BUFFERS => return concat!(stringify!(D3D10_DST_PS_CONSTANT_BUFFERS), "\0").as_ptr() as *const ::core::ffi::c_char,
        D3D10_DST_IA_VERTEX_BUFFERS => return concat!(stringify!(D3D10_DST_IA_VERTEX_BUFFERS), "\0").as_ptr() as *const ::core::ffi::c_char,
        D3D10_DST_IA_INDEX_BUFFER => return concat!(stringify!(D3D10_DST_IA_INDEX_BUFFER), "\0").as_ptr() as *const ::core::ffi::c_char,
        D3D10_DST_IA_INPUT_LAYOUT => return concat!(stringify!(D3D10_DST_IA_INPUT_LAYOUT), "\0").as_ptr() as *const ::core::ffi::c_char,
        D3D10_DST_IA_PRIMITIVE_TOPOLOGY => return concat!(stringify!(D3D10_DST_IA_PRIMITIVE_TOPOLOGY), "\0").as_ptr() as *const ::core::ffi::c_char,
        D3D10_DST_RS_VIEWPORTS => return concat!(stringify!(D3D10_DST_RS_VIEWPORTS), "\0").as_ptr() as *const ::core::ffi::c_char,
        D3D10_DST_RS_SCISSOR_RECTS => return concat!(stringify!(D3D10_DST_RS_SCISSOR_RECTS), "\0").as_ptr() as *const ::core::ffi::c_char,
        D3D10_DST_RS_RASTERIZER_STATE => return concat!(stringify!(D3D10_DST_RS_RASTERIZER_STATE), "\0").as_ptr() as *const ::core::ffi::c_char,
        D3D10_DST_PREDICATION => return concat!(stringify!(D3D10_DST_PREDICATION), "\0").as_ptr() as *const ::core::ffi::c_char,
        _ => {
            WINE_FIXME!("Unrecognised D3D10_DEVICE_STATE_TYPES %#x.\n", t as ::core::ffi::c_uint);
            return b"unrecognised\0" as *const u8 as *const ::core::ffi::c_char;
        }
    }
}
unsafe extern "C" fn impl_from_ID3D10StateBlock(iface: *mut ID3D10StateBlock) -> *mut d3d10_stateblock {
    (iface as *mut u8).wrapping_sub(core::mem::offset_of!(d3d10_stateblock, ID3D10StateBlock_iface))
        as *mut d3d10_stateblock
}
unsafe extern "C" fn stateblock_cleanup(stateblock: *mut d3d10_stateblock) {
    let mut i: ::core::ffi::c_uint;
    if !(*stateblock).vs.is_null() {
        ID3D10VertexShader_Release((*stateblock).vs);
        (*stateblock).vs = core::ptr::null_mut();
    }
    i = 0 as ::core::ffi::c_uint;
    while i < D3D10_COMMONSHADER_SAMPLER_SLOT_COUNT as ::core::ffi::c_uint {
        if !(*stateblock).vs_samplers[i as usize].is_null() {
            ID3D10SamplerState_Release((*stateblock).vs_samplers[i as usize]);
            (*stateblock).vs_samplers[i as usize] = core::ptr::null_mut();
        }
        i = i.wrapping_add(1);
    }
    i = 0 as ::core::ffi::c_uint;
    while i < D3D10_COMMONSHADER_INPUT_RESOURCE_SLOT_COUNT as ::core::ffi::c_uint {
        if !(*stateblock).vs_resources[i as usize].is_null() {
            ID3D10ShaderResourceView_Release((*stateblock).vs_resources[i as usize]);
            (*stateblock).vs_resources[i as usize] = core::ptr::null_mut();
        }
        i = i.wrapping_add(1);
    }
    i = 0 as ::core::ffi::c_uint;
    while i < D3D10_COMMONSHADER_CONSTANT_BUFFER_API_SLOT_COUNT as ::core::ffi::c_uint {
        if !(*stateblock).vs_cbs[i as usize].is_null() {
            ID3D10Buffer_Release((*stateblock).vs_cbs[i as usize]);
            (*stateblock).vs_cbs[i as usize] = core::ptr::null_mut();
        }
        i = i.wrapping_add(1);
    }

    if !(*stateblock).gs.is_null() {
        ID3D10GeometryShader_Release((*stateblock).gs);
        (*stateblock).gs = core::ptr::null_mut();
    }
    i = 0 as ::core::ffi::c_uint;
    while i < D3D10_COMMONSHADER_SAMPLER_SLOT_COUNT as ::core::ffi::c_uint {
        if !(*stateblock).gs_samplers[i as usize].is_null() {
            ID3D10SamplerState_Release((*stateblock).gs_samplers[i as usize]);
            (*stateblock).gs_samplers[i as usize] = core::ptr::null_mut();
        }
        i = i.wrapping_add(1);
    }
    i = 0 as ::core::ffi::c_uint;
    while i < D3D10_COMMONSHADER_INPUT_RESOURCE_SLOT_COUNT as ::core::ffi::c_uint {
        if !(*stateblock).gs_resources[i as usize].is_null() {
            ID3D10ShaderResourceView_Release((*stateblock).gs_resources[i as usize]);
            (*stateblock).gs_resources[i as usize] = core::ptr::null_mut();
        }
        i = i.wrapping_add(1);
    }
    i = 0 as ::core::ffi::c_uint;
    while i < D3D10_COMMONSHADER_CONSTANT_BUFFER_API_SLOT_COUNT as ::core::ffi::c_uint {
        if !(*stateblock).gs_cbs[i as usize].is_null() {
            ID3D10Buffer_Release((*stateblock).gs_cbs[i as usize]);
            (*stateblock).gs_cbs[i as usize] = core::ptr::null_mut();
        }
        i = i.wrapping_add(1);
    }

    if !(*stateblock).ps.is_null() {
        ID3D10PixelShader_Release((*stateblock).ps);
        (*stateblock).ps = core::ptr::null_mut();
    }
    i = 0 as ::core::ffi::c_uint;
    while i < D3D10_COMMONSHADER_SAMPLER_SLOT_COUNT as ::core::ffi::c_uint {
        if !(*stateblock).ps_samplers[i as usize].is_null() {
            ID3D10SamplerState_Release((*stateblock).ps_samplers[i as usize]);
            (*stateblock).ps_samplers[i as usize] = core::ptr::null_mut();
        }
        i = i.wrapping_add(1);
    }
    i = 0 as ::core::ffi::c_uint;
    while i < D3D10_COMMONSHADER_INPUT_RESOURCE_SLOT_COUNT as ::core::ffi::c_uint {
        if !(*stateblock).ps_resources[i as usize].is_null() {
            ID3D10ShaderResourceView_Release((*stateblock).ps_resources[i as usize]);
            (*stateblock).ps_resources[i as usize] = core::ptr::null_mut();
        }
        i = i.wrapping_add(1);
    }
    i = 0 as ::core::ffi::c_uint;
    while i < D3D10_COMMONSHADER_CONSTANT_BUFFER_API_SLOT_COUNT as ::core::ffi::c_uint {
        if !(*stateblock).ps_cbs[i as usize].is_null() {
            ID3D10Buffer_Release((*stateblock).ps_cbs[i as usize]);
            (*stateblock).ps_cbs[i as usize] = core::ptr::null_mut();
        }
        i = i.wrapping_add(1);
    }

    i = 0 as ::core::ffi::c_uint;
    while i < D3D10_IA_VERTEX_INPUT_RESOURCE_SLOT_COUNT as ::core::ffi::c_uint {
        if !(*stateblock).vbs[i as usize].is_null() {
            ID3D10Buffer_Release((*stateblock).vbs[i as usize]);
            (*stateblock).vbs[i as usize] = core::ptr::null_mut();
        }
        i = i.wrapping_add(1);
    }
    if !(*stateblock).ib.is_null() {
        ID3D10Buffer_Release((*stateblock).ib);
        (*stateblock).ib = core::ptr::null_mut();
    }
    if !(*stateblock).il.is_null() {
        ID3D10InputLayout_Release((*stateblock).il);
        (*stateblock).il = core::ptr::null_mut();
    }

    i = 0 as ::core::ffi::c_uint;
    while i < D3D10_SIMULTANEOUS_RENDER_TARGET_COUNT as ::core::ffi::c_uint {
        if !(*stateblock).rtvs[i as usize].is_null() {
            ID3D10RenderTargetView_Release((*stateblock).rtvs[i as usize]);
            (*stateblock).rtvs[i as usize] = core::ptr::null_mut();
        }
        i = i.wrapping_add(1);
    }
    if !(*stateblock).dsv.is_null() {
        ID3D10DepthStencilView_Release((*stateblock).dsv);
        (*stateblock).dsv = core::ptr::null_mut();
    }
    if !(*stateblock).dss.is_null() {
        ID3D10DepthStencilState_Release((*stateblock).dss);
        (*stateblock).dss = core::ptr::null_mut();
    }
    if !(*stateblock).bs.is_null() {
        ID3D10BlendState_Release((*stateblock).bs);
        (*stateblock).bs = core::ptr::null_mut();
    }

    if !(*stateblock).rs.is_null() {
        ID3D10RasterizerState_Release((*stateblock).rs);
        (*stateblock).rs = core::ptr::null_mut();
    }

    i = 0 as ::core::ffi::c_uint;
    while i < D3D10_SO_BUFFER_SLOT_COUNT as ::core::ffi::c_uint {
        if !(*stateblock).so_buffers[i as usize].is_null() {
            ID3D10Buffer_Release((*stateblock).so_buffers[i as usize]);
            (*stateblock).so_buffers[i as usize] = core::ptr::null_mut();
        }
        i = i.wrapping_add(1);
    }

    if !(*stateblock).predicate.is_null() {
        ID3D10Predicate_Release((*stateblock).predicate);
        (*stateblock).predicate = core::ptr::null_mut();
    }
}

unsafe extern "system" fn d3d10_stateblock_QueryInterface(iface: *mut ID3D10StateBlock, iid: REFIID, object: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut stateblock: *mut d3d10_stateblock = core::ptr::null_mut();

    stateblock = impl_from_ID3D10StateBlock(iface);

    if IsEqualGUID!(iid, &IID_ID3D10StateBlock)
        || IsEqualGUID!(iid, &IID_IUnknown)
    {
        IUnknown_AddRef(core::ptr::addr_of_mut!((*stateblock).ID3D10StateBlock_iface) as *mut _);
        *object = core::ptr::addr_of_mut!((*stateblock).ID3D10StateBlock_iface) as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!(b"%s not implemented, returning E_NOINTERFACE.\n\0".as_ptr() as PCHAR, debugstr_guid(iid));
    *object = core::ptr::null_mut();

    E_NOINTERFACE
}

unsafe extern "system" fn d3d10_stateblock_AddRef(iface: *mut ID3D10StateBlock) -> ULONG {
    let stateblock: *mut d3d10_stateblock = impl_from_ID3D10StateBlock(iface);
    let refcount: ULONG = InterlockedIncrement(&raw mut (*stateblock).refcount as *mut LONG) as ULONG;

    refcount
}

unsafe extern "system" fn d3d10_stateblock_Release(iface: *mut ID3D10StateBlock) -> ULONG {
    let stateblock: *mut d3d10_stateblock = impl_from_ID3D10StateBlock(iface);
    let refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*stateblock).refcount)) as ULONG;

    if refcount == 0 {
        stateblock_cleanup(stateblock);
        ID3D10Device_Release((*stateblock).device);
        free(stateblock as *mut core::ffi::c_void);
    }

    refcount
}

unsafe extern "system" fn d3d10_stateblock_Capture(iface: *mut ID3D10StateBlock) -> HRESULT {
    let mut vp_count: UINT = D3D10_VIEWPORT_AND_SCISSORRECT_OBJECT_COUNT_PER_PIPELINE as UINT;
    let stateblock: *mut d3d10_stateblock = impl_from_ID3D10StateBlock(iface);
    let mut i: UINT;

    stateblock_cleanup(stateblock);

    if stateblock_mask_get_bit(core::ptr::addr_of_mut!((*stateblock).mask.VS) as *mut BYTE, 1 as UINT, 0 as UINT) != 0 {
        ID3D10Device_VSGetShader((*stateblock).device, core::ptr::addr_of_mut!((*stateblock).vs));
    }
    i = 0 as UINT;
    while i < D3D10_COMMONSHADER_SAMPLER_SLOT_COUNT as UINT {
        if ((*stateblock).mask.VSSamplers[(i >> 3 as UINT) as usize] as UINT & ((1 as UINT) << (i & 7 as UINT))) != 0 {
            ID3D10Device_VSGetSamplers((*stateblock).device, i, 1 as UINT, core::ptr::addr_of_mut!((*stateblock).vs_samplers[i as usize]));
        }
        i = i.wrapping_add(1);
    }
    i = 0 as UINT;
    while i < D3D10_COMMONSHADER_INPUT_RESOURCE_SLOT_COUNT as UINT {
        if ((*stateblock).mask.VSShaderResources[(i >> 3 as UINT) as usize] as UINT & ((1 as UINT) << (i & 7 as UINT))) != 0 {
            ID3D10Device_VSGetShaderResources((*stateblock).device, i, 1 as UINT, core::ptr::addr_of_mut!((*stateblock).vs_resources[i as usize]));
        }
        i = i.wrapping_add(1);
    }
    i = 0 as UINT;
    while i < D3D10_COMMONSHADER_CONSTANT_BUFFER_API_SLOT_COUNT as UINT {
        if ((*stateblock).mask.VSConstantBuffers[(i >> 3 as UINT) as usize] as UINT & ((1 as UINT) << (i & 7 as UINT))) != 0 {
            ID3D10Device_VSGetConstantBuffers((*stateblock).device, i, 1 as UINT, core::ptr::addr_of_mut!((*stateblock).vs_cbs[i as usize]));
        }
        i = i.wrapping_add(1);
    }

    if stateblock_mask_get_bit(core::ptr::addr_of_mut!((*stateblock).mask.GS) as *mut BYTE, 1 as UINT, 0 as UINT) != 0 {
        ID3D10Device_GSGetShader((*stateblock).device, core::ptr::addr_of_mut!((*stateblock).gs));
    }
    i = 0 as UINT;
    while i < D3D10_COMMONSHADER_SAMPLER_SLOT_COUNT as UINT {
        if ((*stateblock).mask.GSSamplers[(i >> 3 as UINT) as usize] as UINT & ((1 as UINT) << (i & 7 as UINT))) != 0 {
            ID3D10Device_GSGetSamplers((*stateblock).device, i, 1 as UINT, core::ptr::addr_of_mut!((*stateblock).gs_samplers[i as usize]));
        }
        i = i.wrapping_add(1);
    }
    i = 0 as UINT;
    while i < D3D10_COMMONSHADER_INPUT_RESOURCE_SLOT_COUNT as UINT {
        if ((*stateblock).mask.GSShaderResources[(i >> 3 as UINT) as usize] as UINT & ((1 as UINT) << (i & 7 as UINT))) != 0 {
            ID3D10Device_GSGetShaderResources((*stateblock).device, i, 1 as UINT, core::ptr::addr_of_mut!((*stateblock).gs_resources[i as usize]));
        }
        i = i.wrapping_add(1);
    }
    i = 0 as UINT;
    while i < D3D10_COMMONSHADER_CONSTANT_BUFFER_API_SLOT_COUNT as UINT {
        if ((*stateblock).mask.GSConstantBuffers[(i >> 3 as UINT) as usize] as UINT & ((1 as UINT) << (i & 7 as UINT))) != 0 {
            ID3D10Device_GSGetConstantBuffers((*stateblock).device, i, 1 as UINT, core::ptr::addr_of_mut!((*stateblock).gs_cbs[i as usize]));
        }
        i = i.wrapping_add(1);
    }

    if stateblock_mask_get_bit(core::ptr::addr_of_mut!((*stateblock).mask.PS) as *mut BYTE, 1 as UINT, 0 as UINT) != 0 {
        ID3D10Device_PSGetShader((*stateblock).device, core::ptr::addr_of_mut!((*stateblock).ps));
    }
    i = 0 as UINT;
    while i < D3D10_COMMONSHADER_SAMPLER_SLOT_COUNT as UINT {
        if ((*stateblock).mask.PSSamplers[(i >> 3 as UINT) as usize] as UINT & ((1 as UINT) << (i & 7 as UINT))) != 0 {
            ID3D10Device_PSGetSamplers((*stateblock).device, i, 1 as UINT, core::ptr::addr_of_mut!((*stateblock).ps_samplers[i as usize]));
        }
        i = i.wrapping_add(1);
    }
    i = 0 as UINT;
    while i < D3D10_COMMONSHADER_INPUT_RESOURCE_SLOT_COUNT as UINT {
        if ((*stateblock).mask.PSShaderResources[(i >> 3 as UINT) as usize] as UINT & ((1 as UINT) << (i & 7 as UINT))) != 0 {
            ID3D10Device_PSGetShaderResources((*stateblock).device, i, 1 as UINT, core::ptr::addr_of_mut!((*stateblock).ps_resources[i as usize]));
        }
        i = i.wrapping_add(1);
    }
    i = 0 as UINT;
    while i < D3D10_COMMONSHADER_CONSTANT_BUFFER_API_SLOT_COUNT as UINT {
        if ((*stateblock).mask.PSConstantBuffers[(i >> 3 as UINT) as usize] as UINT & ((1 as UINT) << (i & 7 as UINT))) != 0 {
            ID3D10Device_PSGetConstantBuffers((*stateblock).device, i, 1 as UINT, core::ptr::addr_of_mut!((*stateblock).ps_cbs[i as usize]));
        }
        i = i.wrapping_add(1);
    }

    i = 0 as UINT;
    while i < D3D10_IA_VERTEX_INPUT_RESOURCE_SLOT_COUNT as UINT {
        if ((*stateblock).mask.IAVertexBuffers[(i >> 3 as UINT) as usize] as UINT & ((1 as UINT) << (i & 7 as UINT))) != 0 {
            ID3D10Device_IAGetVertexBuffers((*stateblock).device, i, 1 as UINT, core::ptr::addr_of_mut!((*stateblock).vbs[i as usize]),
                    core::ptr::addr_of_mut!((*stateblock).vb_strides[i as usize]), core::ptr::addr_of_mut!((*stateblock).vb_offsets[i as usize]));
        }
        i = i.wrapping_add(1);
    }
    if stateblock_mask_get_bit(core::ptr::addr_of_mut!((*stateblock).mask.IAIndexBuffer) as *mut BYTE, 1 as UINT, 0 as UINT) != 0 {
        ID3D10Device_IAGetIndexBuffer((*stateblock).device, core::ptr::addr_of_mut!((*stateblock).ib),
                core::ptr::addr_of_mut!((*stateblock).ib_format), core::ptr::addr_of_mut!((*stateblock).ib_offset));
    }
    if stateblock_mask_get_bit(core::ptr::addr_of_mut!((*stateblock).mask.IAInputLayout) as *mut BYTE, 1 as UINT, 0 as UINT) != 0 {
        ID3D10Device_IAGetInputLayout((*stateblock).device, core::ptr::addr_of_mut!((*stateblock).il));
    }
    if stateblock_mask_get_bit(core::ptr::addr_of_mut!((*stateblock).mask.IAPrimitiveTopology) as *mut BYTE, 1 as UINT, 0 as UINT) != 0 {
        ID3D10Device_IAGetPrimitiveTopology((*stateblock).device, core::ptr::addr_of_mut!((*stateblock).topology));
    }

    if stateblock_mask_get_bit(core::ptr::addr_of_mut!((*stateblock).mask.OMRenderTargets) as *mut BYTE, 1 as UINT, 0 as UINT) != 0 {
        ID3D10Device_OMGetRenderTargets((*stateblock).device, D3D10_SIMULTANEOUS_RENDER_TARGET_COUNT as UINT,
                (*stateblock).rtvs.as_mut_ptr(), core::ptr::addr_of_mut!((*stateblock).dsv));
    }
    if stateblock_mask_get_bit(core::ptr::addr_of_mut!((*stateblock).mask.OMDepthStencilState) as *mut BYTE, 1 as UINT, 0 as UINT) != 0 {
        ID3D10Device_OMGetDepthStencilState((*stateblock).device, core::ptr::addr_of_mut!((*stateblock).dss), core::ptr::addr_of_mut!((*stateblock).stencil_ref));
    }
    if stateblock_mask_get_bit(core::ptr::addr_of_mut!((*stateblock).mask.OMBlendState) as *mut BYTE, 1 as UINT, 0 as UINT) != 0 {
        ID3D10Device_OMGetBlendState((*stateblock).device, core::ptr::addr_of_mut!((*stateblock).bs),
                (*stateblock).blend_factor.as_mut_ptr(), core::ptr::addr_of_mut!((*stateblock).sample_mask));
    }

    if stateblock_mask_get_bit(core::ptr::addr_of_mut!((*stateblock).mask.RSViewports) as *mut BYTE, 1 as UINT, 0 as UINT) != 0 {
        ID3D10Device_RSGetViewports((*stateblock).device, core::ptr::addr_of_mut!(vp_count), (*stateblock).vps.as_mut_ptr());
    }
    if stateblock_mask_get_bit(core::ptr::addr_of_mut!((*stateblock).mask.RSScissorRects) as *mut BYTE, 1 as UINT, 0 as UINT) != 0 {
        ID3D10Device_RSGetScissorRects((*stateblock).device, core::ptr::addr_of_mut!(vp_count), (*stateblock).scissor_rects.as_mut_ptr());
    }
    if stateblock_mask_get_bit(core::ptr::addr_of_mut!((*stateblock).mask.RSRasterizerState) as *mut BYTE, 1 as UINT, 0 as UINT) != 0 {
        ID3D10Device_RSGetState((*stateblock).device, core::ptr::addr_of_mut!((*stateblock).rs));
    }

    if stateblock_mask_get_bit(core::ptr::addr_of_mut!((*stateblock).mask.SOBuffers) as *mut BYTE, 1 as UINT, 0 as UINT) != 0 {
        ID3D10Device_SOGetTargets((*stateblock).device, D3D10_SO_BUFFER_SLOT_COUNT as UINT,
                (*stateblock).so_buffers.as_mut_ptr(), (*stateblock).so_offsets.as_mut_ptr());
    }

    if stateblock_mask_get_bit(core::ptr::addr_of_mut!((*stateblock).mask.Predication) as *mut BYTE, 1 as UINT, 0 as UINT) != 0 {
        ID3D10Device_GetPredication((*stateblock).device, core::ptr::addr_of_mut!((*stateblock).predicate), core::ptr::addr_of_mut!((*stateblock).predicate_value));
    }

    return S_OK;
}

unsafe extern "system" fn d3d10_stateblock_Apply(iface: *mut ID3D10StateBlock) -> HRESULT {
    let stateblock: *mut d3d10_stateblock = impl_from_ID3D10StateBlock(iface);
    let mut i: UINT;

    if stateblock_mask_get_bit(&raw mut (*stateblock).mask.VS, 1, 0) != 0 {
        ID3D10Device_VSSetShader((*stateblock).device, (*stateblock).vs);
    }
    i = 0;
    while i < D3D10_COMMONSHADER_SAMPLER_SLOT_COUNT {
        if (*stateblock).mask.VSSamplers[(i >> 3) as usize] as UINT & (1 << (i & 7)) != 0 {
            ID3D10Device_VSSetSamplers((*stateblock).device, i, 1, &raw mut (*stateblock).vs_samplers[i as usize]);
        }
        i = i.wrapping_add(1);
    }
    i = 0;
    while i < D3D10_COMMONSHADER_INPUT_RESOURCE_SLOT_COUNT {
        if (*stateblock).mask.VSShaderResources[(i >> 3) as usize] as UINT & (1 << (i & 7)) != 0 {
            ID3D10Device_VSSetShaderResources((*stateblock).device, i, 1, &raw mut (*stateblock).vs_resources[i as usize]);
        }
        i = i.wrapping_add(1);
    }
    i = 0;
    while i < D3D10_COMMONSHADER_CONSTANT_BUFFER_API_SLOT_COUNT {
        if (*stateblock).mask.VSConstantBuffers[(i >> 3) as usize] as UINT & (1 << (i & 7)) != 0 {
            ID3D10Device_VSSetConstantBuffers((*stateblock).device, i, 1, &raw mut (*stateblock).vs_cbs[i as usize]);
        }
        i = i.wrapping_add(1);
    }

    if stateblock_mask_get_bit(&raw mut (*stateblock).mask.GS, 1, 0) != 0 {
        ID3D10Device_GSSetShader((*stateblock).device, (*stateblock).gs);
    }
    i = 0;
    while i < D3D10_COMMONSHADER_SAMPLER_SLOT_COUNT {
        if (*stateblock).mask.GSSamplers[(i >> 3) as usize] as UINT & (1 << (i & 7)) != 0 {
            ID3D10Device_GSSetSamplers((*stateblock).device, i, 1, &raw mut (*stateblock).gs_samplers[i as usize]);
        }
        i = i.wrapping_add(1);
    }
    i = 0;
    while i < D3D10_COMMONSHADER_INPUT_RESOURCE_SLOT_COUNT {
        if (*stateblock).mask.GSShaderResources[(i >> 3) as usize] as UINT & (1 << (i & 7)) != 0 {
            ID3D10Device_GSSetShaderResources((*stateblock).device, i, 1, &raw mut (*stateblock).gs_resources[i as usize]);
        }
        i = i.wrapping_add(1);
    }
    i = 0;
    while i < D3D10_COMMONSHADER_CONSTANT_BUFFER_API_SLOT_COUNT {
        if (*stateblock).mask.GSConstantBuffers[(i >> 3) as usize] as UINT & (1 << (i & 7)) != 0 {
            ID3D10Device_GSSetConstantBuffers((*stateblock).device, i, 1, &raw mut (*stateblock).gs_cbs[i as usize]);
        }
        i = i.wrapping_add(1);
    }

    if stateblock_mask_get_bit(&raw mut (*stateblock).mask.PS, 1, 0) != 0 {
        ID3D10Device_PSSetShader((*stateblock).device, (*stateblock).ps);
    }
    i = 0;
    while i < D3D10_COMMONSHADER_SAMPLER_SLOT_COUNT {
        if (*stateblock).mask.PSSamplers[(i >> 3) as usize] as UINT & (1 << (i & 7)) != 0 {
            ID3D10Device_PSSetSamplers((*stateblock).device, i, 1, &raw mut (*stateblock).ps_samplers[i as usize]);
        }
        i = i.wrapping_add(1);
    }
    i = 0;
    while i < D3D10_COMMONSHADER_INPUT_RESOURCE_SLOT_COUNT {
        if (*stateblock).mask.PSShaderResources[(i >> 3) as usize] as UINT & (1 << (i & 7)) != 0 {
            ID3D10Device_PSSetShaderResources((*stateblock).device, i, 1, &raw mut (*stateblock).ps_resources[i as usize]);
        }
        i = i.wrapping_add(1);
    }
    i = 0;
    while i < D3D10_COMMONSHADER_CONSTANT_BUFFER_API_SLOT_COUNT {
        if (*stateblock).mask.PSConstantBuffers[(i >> 3) as usize] as UINT & (1 << (i & 7)) != 0 {
            ID3D10Device_PSSetConstantBuffers((*stateblock).device, i, 1, &raw mut (*stateblock).ps_cbs[i as usize]);
        }
        i = i.wrapping_add(1);
    }

    i = 0;
    while i < D3D10_IA_VERTEX_INPUT_RESOURCE_SLOT_COUNT {
        if (*stateblock).mask.IAVertexBuffers[(i >> 3) as usize] as UINT & (1 << (i & 7)) != 0 {
            ID3D10Device_IASetVertexBuffers((*stateblock).device, i, 1, &raw mut (*stateblock).vbs[i as usize],
                    &raw mut (*stateblock).vb_strides[i as usize], &raw mut (*stateblock).vb_offsets[i as usize]);
        }
        i = i.wrapping_add(1);
    }
    if stateblock_mask_get_bit(&raw mut (*stateblock).mask.IAIndexBuffer, 1, 0) != 0 {
        ID3D10Device_IASetIndexBuffer((*stateblock).device, (*stateblock).ib,
                (*stateblock).ib_format, (*stateblock).ib_offset);
    }
    if stateblock_mask_get_bit(&raw mut (*stateblock).mask.IAInputLayout, 1, 0) != 0 {
        ID3D10Device_IASetInputLayout((*stateblock).device, (*stateblock).il);
    }
    if stateblock_mask_get_bit(&raw mut (*stateblock).mask.IAPrimitiveTopology, 1, 0) != 0 {
        ID3D10Device_IASetPrimitiveTopology((*stateblock).device, (*stateblock).topology);
    }

    if stateblock_mask_get_bit(&raw mut (*stateblock).mask.OMRenderTargets, 1, 0) != 0 {
        ID3D10Device_OMSetRenderTargets((*stateblock).device, D3D10_SIMULTANEOUS_RENDER_TARGET_COUNT,
                &raw mut (*stateblock).rtvs as *mut *mut ID3D10RenderTargetView, (*stateblock).dsv);
    }
    if stateblock_mask_get_bit(&raw mut (*stateblock).mask.OMDepthStencilState, 1, 0) != 0 {
        ID3D10Device_OMSetDepthStencilState((*stateblock).device, (*stateblock).dss, (*stateblock).stencil_ref);
    }
    if stateblock_mask_get_bit(&raw mut (*stateblock).mask.OMBlendState, 1, 0) != 0 {
        ID3D10Device_OMSetBlendState((*stateblock).device, (*stateblock).bs,
                &raw const (*stateblock).blend_factor as *const FLOAT, (*stateblock).sample_mask);
    }

    if stateblock_mask_get_bit(&raw mut (*stateblock).mask.RSViewports, 1, 0) != 0 {
        ID3D10Device_RSSetViewports((*stateblock).device, D3D10_VIEWPORT_AND_SCISSORRECT_OBJECT_COUNT_PER_PIPELINE,
                &raw mut (*stateblock).vps as *mut D3D10_VIEWPORT);
    }
    if stateblock_mask_get_bit(&raw mut (*stateblock).mask.RSScissorRects, 1, 0) != 0 {
        ID3D10Device_RSSetScissorRects((*stateblock).device, D3D10_VIEWPORT_AND_SCISSORRECT_OBJECT_COUNT_PER_PIPELINE,
                &raw mut (*stateblock).scissor_rects as *mut D3D10_RECT);
    }
    if stateblock_mask_get_bit(&raw mut (*stateblock).mask.RSRasterizerState, 1, 0) != 0 {
        ID3D10Device_RSSetState((*stateblock).device, (*stateblock).rs);
    }

    if stateblock_mask_get_bit(&raw mut (*stateblock).mask.SOBuffers, 1, 0) != 0 {
        ID3D10Device_SOSetTargets((*stateblock).device, D3D10_SO_BUFFER_SLOT_COUNT,
                &raw mut (*stateblock).so_buffers as *mut *mut ID3D10Buffer,
                &raw mut (*stateblock).so_offsets as *mut UINT);
    }

    if stateblock_mask_get_bit(&raw mut (*stateblock).mask.Predication, 1, 0) != 0 {
        ID3D10Device_SetPredication((*stateblock).device, (*stateblock).predicate, (*stateblock).predicate_value);
    }

    return S_OK;
}
unsafe extern "system" fn d3d10_stateblock_ReleaseAllDeviceObjects(
    iface: *mut ID3D10StateBlock,
) -> HRESULT {
    // FIXME("iface %p stub!\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn d3d10_stateblock_GetDevice(
    iface: *mut ID3D10StateBlock,
    device: *mut *mut ID3D10Device,
) -> HRESULT {
    // FIXME("iface %p, device %p stub!\n", iface, device);
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn D3D10CreateStateBlock(
    device: *mut ID3D10Device,
    mask: *mut D3D10_STATE_BLOCK_MASK,
    stateblock: *mut *mut ID3D10StateBlock,
) -> HRESULT {
    let mut object: *mut d3d10_stateblock;

    object = calloc(1, (core::mem::size_of::<d3d10_stateblock>() as usize) as _) as *mut d3d10_stateblock;
    if object.is_null() {
        ERR!(b"Failed to allocate D3D10 stateblock object memory.\n\0".as_ptr() as PCHAR);
        return E_OUTOFMEMORY;
    }

    (*object).ID3D10StateBlock_iface.lpVtbl = core::ptr::addr_of!(d3d10_stateblock_vtbl) as *const ID3D10StateBlockVtbl;
    (*object).refcount = 1;

    (*object).device = device;
    ID3D10Device_AddRef((*object).device);
    (*object).mask = *mask;

    *stateblock = core::ptr::addr_of_mut!((*object).ID3D10StateBlock_iface);

    return S_OK;
}
unsafe extern "C" fn stateblock_mask_get_bit(field: *mut BYTE, field_size: UINT, idx: UINT) -> BOOL {
    if idx >= field_size {
        return (FALSE) as BOOL;
    }

    return (*field.offset((idx >> 3) as isize) as BOOL)
        & (1 << (idx & 7));
}
unsafe extern "C" fn stateblock_mask_set_bits(field: *mut BYTE, field_size: UINT, start_bit: UINT, count: UINT) -> HRESULT {
    let end_bit: UINT = start_bit.wrapping_add(count);
    let start_mask: BYTE = ((0xff as ::core::ffi::c_int) << (start_bit & 7 as UINT)) as BYTE;
    let end_mask: BYTE = ((0x7f as ::core::ffi::c_int) >> (!end_bit & 7 as UINT)) as BYTE;
    let mut start_idx: UINT = start_bit >> 3 as UINT;
    let end_idx: UINT = end_bit >> 3 as UINT;

    if start_bit >= field_size || field_size.wrapping_sub(start_bit) < count {
        return E_INVALIDARG;
    }

    if start_idx == end_idx {
        *field.add(start_idx as usize) |= start_mask & end_mask;
        return S_OK;
    }

    if (start_bit & 7 as UINT) != 0 {
        *field.add(start_idx as usize) |= start_mask;
        start_idx = start_idx.wrapping_add(1);
    }

    memset(
        field.add(start_idx as usize) as *mut ::core::ffi::c_void,
        0xff as ::core::ffi::c_int,
        end_idx.wrapping_sub(start_idx) as size_t,
    );

    if (end_bit & 7 as UINT) != 0 {
        *field.add(end_idx as usize) |= end_mask;
    }

    return S_OK;
}
unsafe extern "C" fn stateblock_mask_clear_bits(field: *mut BYTE, field_size: UINT, start_bit: UINT, count: UINT) -> HRESULT {
    let mut end_bit: UINT = start_bit.wrapping_add(count);
    let start_mask: BYTE = ((0x7f as core::ffi::c_int) >> (!start_bit & (7 as UINT))) as BYTE;
    let end_mask: BYTE = ((0xff as core::ffi::c_int) << (end_bit & (7 as UINT))) as BYTE;
    let mut start_idx: UINT = start_bit >> (3 as UINT);
    let end_idx: UINT = end_bit >> (3 as UINT);

    if start_bit >= field_size || field_size.wrapping_sub(start_bit) < count {
        return E_INVALIDARG;
    }

    if start_idx == end_idx {
        let p = field.add(start_idx as usize);
        *p = ((*p as core::ffi::c_int) & ((start_mask as core::ffi::c_int) | (end_mask as core::ffi::c_int))) as BYTE;
        return S_OK;
    }

    if (start_bit & (7 as UINT)) != 0 {
        let p = field.add(start_idx as usize);
        *p = ((*p as core::ffi::c_int) & (start_mask as core::ffi::c_int)) as BYTE;
        start_idx = start_idx.wrapping_add(1);
    }

    memset(
        field.add(start_idx as usize) as *mut core::ffi::c_void,
        0 as core::ffi::c_int,
        (end_idx.wrapping_sub(start_idx)) as size_t,
    );

    if (end_bit & (7 as UINT)) != 0 {
        let p = field.add(end_idx as usize);
        *p = ((*p as core::ffi::c_int) & (end_mask as core::ffi::c_int)) as BYTE;
    }

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn D3D10StateBlockMaskDifference(
    mask_x: *mut D3D10_STATE_BLOCK_MASK,
    mask_y: *mut D3D10_STATE_BLOCK_MASK,
    result: *mut D3D10_STATE_BLOCK_MASK,
) -> HRESULT {
    let count: UINT = (core::mem::size_of::<D3D10_STATE_BLOCK_MASK>() / core::mem::size_of::<DWORD>()) as UINT;
    let mut i: UINT = 0;

    if mask_x.is_null() || mask_y.is_null() || result.is_null() {
        return E_INVALIDARG;
    }

    i = 0;
    while i < count {
        *(result as *mut DWORD).add(i as usize) =
            *(mask_x as *mut DWORD).add(i as usize) ^ *(mask_y as *mut DWORD).add(i as usize);
        i = i.wrapping_add(1);
    }
    i = (count as usize).wrapping_mul(core::mem::size_of::<DWORD>()) as UINT;
    while (i as usize) < core::mem::size_of::<D3D10_STATE_BLOCK_MASK>() {
        *(result as *mut BYTE).add(i as usize) =
            *(mask_x as *mut BYTE).add(i as usize) ^ *(mask_y as *mut BYTE).add(i as usize);
        i = i.wrapping_add(1);
    }

    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn D3D10StateBlockMaskDisableAll(mask: *mut D3D10_STATE_BLOCK_MASK) -> HRESULT {
    if mask.is_null() {
        return E_INVALIDARG;
    }
    memset(
        mask as *mut core::ffi::c_void,
        0,
        core::mem::size_of::<D3D10_STATE_BLOCK_MASK>(),
    );
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn D3D10StateBlockMaskDisableCapture(
    mask: *mut D3D10_STATE_BLOCK_MASK,
    state_type: D3D10_DEVICE_STATE_TYPES,
    start_idx: UINT,
    count: UINT,
) -> HRESULT {
    if mask.is_null() {
        return E_INVALIDARG;
    }

    match state_type {
        D3D10_DST_SO_BUFFERS => {
            return stateblock_mask_clear_bits(&raw mut (*mask).SOBuffers, 1 as UINT, start_idx, count);
        }
        D3D10_DST_OM_RENDER_TARGETS => {
            return stateblock_mask_clear_bits(&raw mut (*mask).OMRenderTargets, 1 as UINT, start_idx, count);
        }
        D3D10_DST_OM_DEPTH_STENCIL_STATE => {
            return stateblock_mask_clear_bits(&raw mut (*mask).OMDepthStencilState, 1 as UINT, start_idx, count);
        }
        D3D10_DST_OM_BLEND_STATE => {
            return stateblock_mask_clear_bits(&raw mut (*mask).OMBlendState, 1 as UINT, start_idx, count);
        }
        D3D10_DST_VS => {
            return stateblock_mask_clear_bits(&raw mut (*mask).VS, 1 as UINT, start_idx, count);
        }
        D3D10_DST_VS_SAMPLERS => {
            return stateblock_mask_clear_bits(
                &raw mut (*mask).VSSamplers as *mut BYTE,
                D3D10_COMMONSHADER_SAMPLER_SLOT_COUNT as UINT,
                start_idx,
                count,
            );
        }
        D3D10_DST_VS_SHADER_RESOURCES => {
            return stateblock_mask_clear_bits(
                &raw mut (*mask).VSShaderResources as *mut BYTE,
                D3D10_COMMONSHADER_INPUT_RESOURCE_SLOT_COUNT as UINT,
                start_idx,
                count,
            );
        }
        D3D10_DST_VS_CONSTANT_BUFFERS => {
            return stateblock_mask_clear_bits(
                &raw mut (*mask).VSConstantBuffers as *mut BYTE,
                D3D10_COMMONSHADER_CONSTANT_BUFFER_API_SLOT_COUNT as UINT,
                start_idx,
                count,
            );
        }
        D3D10_DST_GS => {
            return stateblock_mask_clear_bits(&raw mut (*mask).GS, 1 as UINT, start_idx, count);
        }
        D3D10_DST_GS_SAMPLERS => {
            return stateblock_mask_clear_bits(
                &raw mut (*mask).GSSamplers as *mut BYTE,
                D3D10_COMMONSHADER_SAMPLER_SLOT_COUNT as UINT,
                start_idx,
                count,
            );
        }
        D3D10_DST_GS_SHADER_RESOURCES => {
            return stateblock_mask_clear_bits(
                &raw mut (*mask).GSShaderResources as *mut BYTE,
                D3D10_COMMONSHADER_INPUT_RESOURCE_SLOT_COUNT as UINT,
                start_idx,
                count,
            );
        }
        D3D10_DST_GS_CONSTANT_BUFFERS => {
            return stateblock_mask_clear_bits(
                &raw mut (*mask).GSConstantBuffers as *mut BYTE,
                D3D10_COMMONSHADER_CONSTANT_BUFFER_API_SLOT_COUNT as UINT,
                start_idx,
                count,
            );
        }
        D3D10_DST_PS => {
            return stateblock_mask_clear_bits(&raw mut (*mask).PS, 1 as UINT, start_idx, count);
        }
        D3D10_DST_PS_SAMPLERS => {
            return stateblock_mask_clear_bits(
                &raw mut (*mask).PSSamplers as *mut BYTE,
                D3D10_COMMONSHADER_SAMPLER_SLOT_COUNT as UINT,
                start_idx,
                count,
            );
        }
        D3D10_DST_PS_SHADER_RESOURCES => {
            return stateblock_mask_clear_bits(
                &raw mut (*mask).PSShaderResources as *mut BYTE,
                D3D10_COMMONSHADER_INPUT_RESOURCE_SLOT_COUNT as UINT,
                start_idx,
                count,
            );
        }
        D3D10_DST_PS_CONSTANT_BUFFERS => {
            return stateblock_mask_clear_bits(
                &raw mut (*mask).PSConstantBuffers as *mut BYTE,
                D3D10_COMMONSHADER_CONSTANT_BUFFER_API_SLOT_COUNT as UINT,
                start_idx,
                count,
            );
        }
        D3D10_DST_IA_VERTEX_BUFFERS => {
            return stateblock_mask_clear_bits(
                &raw mut (*mask).IAVertexBuffers as *mut BYTE,
                D3D10_IA_VERTEX_INPUT_RESOURCE_SLOT_COUNT as UINT,
                start_idx,
                count,
            );
        }
        D3D10_DST_IA_INDEX_BUFFER => {
            return stateblock_mask_clear_bits(&raw mut (*mask).IAIndexBuffer, 1 as UINT, start_idx, count);
        }
        D3D10_DST_IA_INPUT_LAYOUT => {
            return stateblock_mask_clear_bits(&raw mut (*mask).IAInputLayout, 1 as UINT, start_idx, count);
        }
        D3D10_DST_IA_PRIMITIVE_TOPOLOGY => {
            return stateblock_mask_clear_bits(&raw mut (*mask).IAPrimitiveTopology, 1 as UINT, start_idx, count);
        }
        D3D10_DST_RS_VIEWPORTS => {
            return stateblock_mask_clear_bits(&raw mut (*mask).RSViewports, 1 as UINT, start_idx, count);
        }
        D3D10_DST_RS_SCISSOR_RECTS => {
            return stateblock_mask_clear_bits(&raw mut (*mask).RSScissorRects, 1 as UINT, start_idx, count);
        }
        D3D10_DST_RS_RASTERIZER_STATE => {
            return stateblock_mask_clear_bits(&raw mut (*mask).RSRasterizerState, 1 as UINT, start_idx, count);
        }
        D3D10_DST_PREDICATION => {
            return stateblock_mask_clear_bits(&raw mut (*mask).Predication, 1 as UINT, start_idx, count);
        }
        _ => {
            FIXME!(
                b"Unhandled state_type %#x.\n\0".as_ptr() as *const ::core::ffi::c_char,
                state_type as ::core::ffi::c_uint,
            );
            return E_INVALIDARG;
        }
    }
}

#[no_mangle]
pub unsafe extern "system" fn D3D10StateBlockMaskEnableAll(mask: *mut D3D10_STATE_BLOCK_MASK) -> HRESULT {
    if mask.is_null() {
        return E_INVALIDARG;
    }

    memset(mask as *mut core::ffi::c_void, 0xff, core::mem::size_of::<D3D10_STATE_BLOCK_MASK>());

    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn D3D10StateBlockMaskEnableCapture(
    mask: *mut D3D10_STATE_BLOCK_MASK,
    state_type: D3D10_DEVICE_STATE_TYPES,
    start_idx: UINT,
    count: UINT,
) -> HRESULT {
    WINE_TRACE!("mask %p state_type %s, start_idx %u, count %u.\n", mask, debug_d3d10_device_state_types(state_type), start_idx, count);

    if mask.is_null() {
        return E_INVALIDARG;
    }

    match state_type {
        D3D10_DST_SO_BUFFERS => {
            return stateblock_mask_set_bits(
                core::ptr::addr_of_mut!((*mask).SOBuffers) as *mut BYTE,
                1,
                start_idx,
                count,
            );
        }
        D3D10_DST_OM_RENDER_TARGETS => {
            return stateblock_mask_set_bits(
                core::ptr::addr_of_mut!((*mask).OMRenderTargets) as *mut BYTE,
                1,
                start_idx,
                count,
            );
        }
        D3D10_DST_OM_DEPTH_STENCIL_STATE => {
            return stateblock_mask_set_bits(
                core::ptr::addr_of_mut!((*mask).OMDepthStencilState) as *mut BYTE,
                1,
                start_idx,
                count,
            );
        }
        D3D10_DST_OM_BLEND_STATE => {
            return stateblock_mask_set_bits(
                core::ptr::addr_of_mut!((*mask).OMBlendState) as *mut BYTE,
                1,
                start_idx,
                count,
            );
        }
        D3D10_DST_VS => {
            return stateblock_mask_set_bits(
                core::ptr::addr_of_mut!((*mask).VS) as *mut BYTE,
                1,
                start_idx,
                count,
            );
        }
        D3D10_DST_VS_SAMPLERS => {
            return stateblock_mask_set_bits(
                core::ptr::addr_of_mut!((*mask).VSSamplers) as *mut BYTE,
                D3D10_COMMONSHADER_SAMPLER_SLOT_COUNT,
                start_idx,
                count,
            );
        }
        D3D10_DST_VS_SHADER_RESOURCES => {
            return stateblock_mask_set_bits(
                core::ptr::addr_of_mut!((*mask).VSShaderResources) as *mut BYTE,
                D3D10_COMMONSHADER_INPUT_RESOURCE_SLOT_COUNT,
                start_idx,
                count,
            );
        }
        D3D10_DST_VS_CONSTANT_BUFFERS => {
            return stateblock_mask_set_bits(
                core::ptr::addr_of_mut!((*mask).VSConstantBuffers) as *mut BYTE,
                D3D10_COMMONSHADER_CONSTANT_BUFFER_API_SLOT_COUNT,
                start_idx,
                count,
            );
        }
        D3D10_DST_GS => {
            return stateblock_mask_set_bits(
                core::ptr::addr_of_mut!((*mask).GS) as *mut BYTE,
                1,
                start_idx,
                count,
            );
        }
        D3D10_DST_GS_SAMPLERS => {
            return stateblock_mask_set_bits(
                core::ptr::addr_of_mut!((*mask).GSSamplers) as *mut BYTE,
                D3D10_COMMONSHADER_SAMPLER_SLOT_COUNT,
                start_idx,
                count,
            );
        }
        D3D10_DST_GS_SHADER_RESOURCES => {
            return stateblock_mask_set_bits(
                core::ptr::addr_of_mut!((*mask).GSShaderResources) as *mut BYTE,
                D3D10_COMMONSHADER_INPUT_RESOURCE_SLOT_COUNT,
                start_idx,
                count,
            );
        }
        D3D10_DST_GS_CONSTANT_BUFFERS => {
            return stateblock_mask_set_bits(
                core::ptr::addr_of_mut!((*mask).GSConstantBuffers) as *mut BYTE,
                D3D10_COMMONSHADER_CONSTANT_BUFFER_API_SLOT_COUNT,
                start_idx,
                count,
            );
        }
        D3D10_DST_PS => {
            return stateblock_mask_set_bits(
                core::ptr::addr_of_mut!((*mask).PS) as *mut BYTE,
                1,
                start_idx,
                count,
            );
        }
        D3D10_DST_PS_SAMPLERS => {
            return stateblock_mask_set_bits(
                core::ptr::addr_of_mut!((*mask).PSSamplers) as *mut BYTE,
                D3D10_COMMONSHADER_SAMPLER_SLOT_COUNT,
                start_idx,
                count,
            );
        }
        D3D10_DST_PS_SHADER_RESOURCES => {
            return stateblock_mask_set_bits(
                core::ptr::addr_of_mut!((*mask).PSShaderResources) as *mut BYTE,
                D3D10_COMMONSHADER_INPUT_RESOURCE_SLOT_COUNT,
                start_idx,
                count,
            );
        }
        D3D10_DST_PS_CONSTANT_BUFFERS => {
            return stateblock_mask_set_bits(
                core::ptr::addr_of_mut!((*mask).PSConstantBuffers) as *mut BYTE,
                D3D10_COMMONSHADER_CONSTANT_BUFFER_API_SLOT_COUNT,
                start_idx,
                count,
            );
        }
        D3D10_DST_IA_VERTEX_BUFFERS => {
            return stateblock_mask_set_bits(
                core::ptr::addr_of_mut!((*mask).IAVertexBuffers) as *mut BYTE,
                D3D10_IA_VERTEX_INPUT_RESOURCE_SLOT_COUNT,
                start_idx,
                count,
            );
        }
        D3D10_DST_IA_INDEX_BUFFER => {
            return stateblock_mask_set_bits(
                core::ptr::addr_of_mut!((*mask).IAIndexBuffer) as *mut BYTE,
                1,
                start_idx,
                count,
            );
        }
        D3D10_DST_IA_INPUT_LAYOUT => {
            return stateblock_mask_set_bits(
                core::ptr::addr_of_mut!((*mask).IAInputLayout) as *mut BYTE,
                1,
                start_idx,
                count,
            );
        }
        D3D10_DST_IA_PRIMITIVE_TOPOLOGY => {
            return stateblock_mask_set_bits(
                core::ptr::addr_of_mut!((*mask).IAPrimitiveTopology) as *mut BYTE,
                1,
                start_idx,
                count,
            );
        }
        D3D10_DST_RS_VIEWPORTS => {
            return stateblock_mask_set_bits(
                core::ptr::addr_of_mut!((*mask).RSViewports) as *mut BYTE,
                1,
                start_idx,
                count,
            );
        }
        D3D10_DST_RS_SCISSOR_RECTS => {
            return stateblock_mask_set_bits(
                core::ptr::addr_of_mut!((*mask).RSScissorRects) as *mut BYTE,
                1,
                start_idx,
                count,
            );
        }
        D3D10_DST_RS_RASTERIZER_STATE => {
            return stateblock_mask_set_bits(
                core::ptr::addr_of_mut!((*mask).RSRasterizerState) as *mut BYTE,
                1,
                start_idx,
                count,
            );
        }
        D3D10_DST_PREDICATION => {
            return stateblock_mask_set_bits(
                core::ptr::addr_of_mut!((*mask).Predication) as *mut BYTE,
                1,
                start_idx,
                count,
            );
        }
        _ => {
            WINE_FIXME!("Unhandled state_type %#x.\n", state_type as ::core::ffi::c_uint);
            return E_INVALIDARG;
        }
    }
}
#[no_mangle]
pub unsafe extern "system" fn D3D10StateBlockMaskGetSetting(mask: *mut D3D10_STATE_BLOCK_MASK, state_type: D3D10_DEVICE_STATE_TYPES, idx: UINT) -> BOOL {
    WINE_TRACE!("mask %p state_type %s, idx %u.\n", mask, debug_d3d10_device_state_types(state_type), idx);

    if mask.is_null() {
        return (FALSE) as BOOL;
    }

    match state_type {
        D3D10_DST_SO_BUFFERS => return stateblock_mask_get_bit(&raw mut (*mask).SOBuffers as *mut BYTE, 1, idx),
        D3D10_DST_OM_RENDER_TARGETS => return stateblock_mask_get_bit(&raw mut (*mask).OMRenderTargets as *mut BYTE, 1, idx),
        D3D10_DST_OM_DEPTH_STENCIL_STATE => return stateblock_mask_get_bit(&raw mut (*mask).OMDepthStencilState as *mut BYTE, 1, idx),
        D3D10_DST_OM_BLEND_STATE => return stateblock_mask_get_bit(&raw mut (*mask).OMBlendState as *mut BYTE, 1, idx),
        D3D10_DST_VS => return stateblock_mask_get_bit(&raw mut (*mask).VS as *mut BYTE, 1, idx),
        D3D10_DST_VS_SAMPLERS => return stateblock_mask_get_bit(&raw mut (*mask).VSSamplers as *mut BYTE, D3D10_COMMONSHADER_SAMPLER_SLOT_COUNT, idx),
        D3D10_DST_VS_SHADER_RESOURCES => return stateblock_mask_get_bit(&raw mut (*mask).VSShaderResources as *mut BYTE, D3D10_COMMONSHADER_INPUT_RESOURCE_SLOT_COUNT, idx),
        D3D10_DST_VS_CONSTANT_BUFFERS => return stateblock_mask_get_bit(&raw mut (*mask).VSConstantBuffers as *mut BYTE, D3D10_COMMONSHADER_CONSTANT_BUFFER_API_SLOT_COUNT, idx),
        D3D10_DST_GS => return stateblock_mask_get_bit(&raw mut (*mask).GS as *mut BYTE, 1, idx),
        D3D10_DST_GS_SAMPLERS => return stateblock_mask_get_bit(&raw mut (*mask).GSSamplers as *mut BYTE, D3D10_COMMONSHADER_SAMPLER_SLOT_COUNT, idx),
        D3D10_DST_GS_SHADER_RESOURCES => return stateblock_mask_get_bit(&raw mut (*mask).GSShaderResources as *mut BYTE, D3D10_COMMONSHADER_INPUT_RESOURCE_SLOT_COUNT, idx),
        D3D10_DST_GS_CONSTANT_BUFFERS => return stateblock_mask_get_bit(&raw mut (*mask).GSConstantBuffers as *mut BYTE, D3D10_COMMONSHADER_CONSTANT_BUFFER_API_SLOT_COUNT, idx),
        D3D10_DST_PS => return stateblock_mask_get_bit(&raw mut (*mask).PS as *mut BYTE, 1, idx),
        D3D10_DST_PS_SAMPLERS => return stateblock_mask_get_bit(&raw mut (*mask).PSSamplers as *mut BYTE, D3D10_COMMONSHADER_SAMPLER_SLOT_COUNT, idx),
        D3D10_DST_PS_SHADER_RESOURCES => return stateblock_mask_get_bit(&raw mut (*mask).PSShaderResources as *mut BYTE, D3D10_COMMONSHADER_INPUT_RESOURCE_SLOT_COUNT, idx),
        D3D10_DST_PS_CONSTANT_BUFFERS => return stateblock_mask_get_bit(&raw mut (*mask).PSConstantBuffers as *mut BYTE, D3D10_COMMONSHADER_CONSTANT_BUFFER_API_SLOT_COUNT, idx),
        D3D10_DST_IA_VERTEX_BUFFERS => return stateblock_mask_get_bit(&raw mut (*mask).IAVertexBuffers as *mut BYTE, D3D10_IA_VERTEX_INPUT_RESOURCE_SLOT_COUNT, idx),
        D3D10_DST_IA_INDEX_BUFFER => return stateblock_mask_get_bit(&raw mut (*mask).IAIndexBuffer as *mut BYTE, 1, idx),
        D3D10_DST_IA_INPUT_LAYOUT => return stateblock_mask_get_bit(&raw mut (*mask).IAInputLayout as *mut BYTE, 1, idx),
        D3D10_DST_IA_PRIMITIVE_TOPOLOGY => return stateblock_mask_get_bit(&raw mut (*mask).IAPrimitiveTopology as *mut BYTE, 1, idx),
        D3D10_DST_RS_VIEWPORTS => return stateblock_mask_get_bit(&raw mut (*mask).RSViewports as *mut BYTE, 1, idx),
        D3D10_DST_RS_SCISSOR_RECTS => return stateblock_mask_get_bit(&raw mut (*mask).RSScissorRects as *mut BYTE, 1, idx),
        D3D10_DST_RS_RASTERIZER_STATE => return stateblock_mask_get_bit(&raw mut (*mask).RSRasterizerState as *mut BYTE, 1, idx),
        D3D10_DST_PREDICATION => return stateblock_mask_get_bit(&raw mut (*mask).Predication as *mut BYTE, 1, idx),
        _ => {
            WINE_FIXME!("Unhandled state_type %#x.\n", state_type as ::core::ffi::c_uint);
            return (FALSE) as BOOL;
        }
    }
}

#[no_mangle]
pub unsafe extern "system" fn D3D10StateBlockMaskIntersect(
    mask_x: *mut D3D10_STATE_BLOCK_MASK,
    mask_y: *mut D3D10_STATE_BLOCK_MASK,
    result: *mut D3D10_STATE_BLOCK_MASK,
) -> HRESULT {
    let count: UINT = (core::mem::size_of::<D3D10_STATE_BLOCK_MASK>() / core::mem::size_of::<DWORD>()) as UINT;
    let mut i: UINT;

    if mask_x.is_null() || mask_y.is_null() || result.is_null() {
        return E_INVALIDARG;
    }

    i = 0;
    while i < count {
        *(result as *mut DWORD).add(i as usize) =
            *(mask_x as *mut DWORD).add(i as usize) & *(mask_y as *mut DWORD).add(i as usize);
        i += 1;
    }
    i = (count as usize * core::mem::size_of::<DWORD>()) as UINT;
    while (i as usize) < core::mem::size_of::<D3D10_STATE_BLOCK_MASK>() {
        *(result as *mut BYTE).add(i as usize) =
            *(mask_x as *mut BYTE).add(i as usize) & *(mask_y as *mut BYTE).add(i as usize);
        i += 1;
    }

    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn D3D10StateBlockMaskUnion(
    mask_x: *mut D3D10_STATE_BLOCK_MASK,
    mask_y: *mut D3D10_STATE_BLOCK_MASK,
    result: *mut D3D10_STATE_BLOCK_MASK,
) -> HRESULT {
    let count: UINT = (core::mem::size_of::<D3D10_STATE_BLOCK_MASK>() / core::mem::size_of::<DWORD>()) as UINT;
    let mut i: UINT = 0;

    if mask_x.is_null() || mask_y.is_null() || result.is_null() {
        return E_INVALIDARG;
    }

    while i < count {
        *(result as *mut DWORD).add(i as usize) =
            *(mask_x as *mut DWORD).add(i as usize) | *(mask_y as *mut DWORD).add(i as usize);
        i = i.wrapping_add(1);
    }
    i = (count as usize).wrapping_mul(core::mem::size_of::<DWORD>()) as UINT;
    while (i as usize) < core::mem::size_of::<D3D10_STATE_BLOCK_MASK>() {
        *(result as *mut BYTE).add(i as usize) =
            *(mask_x as *mut BYTE).add(i as usize) | *(mask_y as *mut BYTE).add(i as usize);
        i = i.wrapping_add(1);
    }

    S_OK
}

// COM vtable tables — generated from stateblock.c by vtbl_gen.py
/// stateblock.c:540 `static const ID3D10StateBlockVtbl d3d10_stateblock_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3d10_stateblock_vtbl: ID3D10StateBlockVtbl = ID3D10StateBlockVtbl {
    QueryInterface: Some(d3d10_stateblock_QueryInterface),
    AddRef: Some(d3d10_stateblock_AddRef),
    Release: Some(d3d10_stateblock_Release),
    Capture: Some(d3d10_stateblock_Capture),
    Apply: Some(d3d10_stateblock_Apply),
    ReleaseAllDeviceObjects: Some(d3d10_stateblock_ReleaseAllDeviceObjects),
    GetDevice: Some(d3d10_stateblock_GetDevice),
};
