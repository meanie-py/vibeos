use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
#[repr(C)]
#[derive(Copy, Clone)]
pub struct d3dx10_mesh {
    pub ID3DX10Mesh_iface: ID3DX10Mesh,
    pub refcount: LONG,
}

unsafe extern "C" fn impl_from_ID3DX10Mesh(iface: *mut ID3DX10Mesh) -> *mut d3dx10_mesh {
    return CONTAINING_RECORD!(iface, d3dx10_mesh, ID3DX10Mesh_iface);
}
unsafe extern "system" fn d3dx10_mesh_QueryInterface(iface: *mut ID3DX10Mesh, riid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_ID3DX10Mesh))
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown))
    {
        IUnknown_AddRef((iface).cast());
        *out = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!("%s not implemented, returning E_NOINTERFACE.\n", debugstr_guid(riid));

    *out = core::ptr::null_mut();
    E_NOINTERFACE
}

unsafe extern "system" fn d3dx10_mesh_AddRef(iface: *mut ID3DX10Mesh) -> ULONG {
    let mesh: *mut d3dx10_mesh = impl_from_ID3DX10Mesh(iface);
    let mut refcount: ULONG = InterlockedIncrement(
        core::ptr::addr_of_mut!((*mesh).refcount) as *mut core::ffi::c_long,
    ) as ULONG;

    return refcount;
}
unsafe extern "system" fn d3dx10_mesh_Release(iface: *mut ID3DX10Mesh) -> ULONG {
    let mesh: *mut d3dx10_mesh = impl_from_ID3DX10Mesh(iface);
    let refcount: ULONG = InterlockedDecrement(&raw mut (*mesh).refcount as *mut ::core::ffi::c_long) as ULONG;

    if refcount == 0 {
        free((mesh).cast());
    }

    return refcount;
}
unsafe extern "system" fn d3dx10_mesh_GetFaceCount(iface: *mut ID3DX10Mesh) -> UINT {
    FIXME!("iface %p stub!\n", iface);
    0
}
unsafe extern "system" fn d3dx10_mesh_GetVertexCount(iface: *mut ID3DX10Mesh) -> UINT {
    FIXME!("iface %p stub!\n", iface);
    0
}
unsafe extern "system" fn d3dx10_mesh_GetVertexBufferCount(iface: *mut ID3DX10Mesh) -> UINT {
    FIXME!("iface %p stub!\n", iface);
    0
}
unsafe extern "system" fn d3dx10_mesh_GetFlags(iface: *mut ID3DX10Mesh) -> UINT {
    FIXME!("iface %p stub!\n", iface);
    0
}
unsafe extern "system" fn d3dx10_mesh_GetVertexDescription(
    iface: *mut ID3DX10Mesh,
    desc: *mut *const D3D10_INPUT_ELEMENT_DESC,
    count: *mut UINT,
) -> HRESULT {
    FIXME!("iface %p, desc %p, count %p stub!\n", iface, desc, count);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx10_mesh_SetVertexData(
    iface: *mut ID3DX10Mesh,
    index: UINT,
    data: *const core::ffi::c_void,
) -> HRESULT {
    FIXME!("iface %p, index %u, data %p stub!\n", iface, index, data);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx10_mesh_GetVertexBuffer(
    iface: *mut ID3DX10Mesh,
    index: UINT,
    buffer: *mut *mut ID3DX10MeshBuffer,
) -> HRESULT {
    FIXME!("iface %p, index %u, buffer %p stub!\n", iface, index, buffer);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx10_mesh_SetIndexData(
    iface: *mut ID3DX10Mesh,
    data: *const core::ffi::c_void,
    count: UINT,
) -> HRESULT {
    FIXME!("iface %p, data %p, count %u stub!\n", iface, data, count);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx10_mesh_GetIndexBuffer(
    iface: *mut ID3DX10Mesh,
    buffer: *mut *mut ID3DX10MeshBuffer,
) -> HRESULT {
    FIXME!("iface %p, buffer %p stub!\n", iface, buffer);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx10_mesh_SetAttributeData(
    iface: *mut ID3DX10Mesh,
    data: *const UINT,
) -> HRESULT {
    FIXME!("iface %p, data %p stub!\n", iface, data);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx10_mesh_GetAttributeBuffer(
    iface: *mut ID3DX10Mesh,
    buffer: *mut *mut ID3DX10MeshBuffer,
) -> HRESULT {
    FIXME!("iface %p, buffer %p stub!\n", iface, buffer);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx10_mesh_SetAttributeTable(
    iface: *mut ID3DX10Mesh,
    table: *const D3DX10_ATTRIBUTE_RANGE,
    count: UINT,
) -> HRESULT {
    FIXME!("iface %p, table %p, count %u stub!\n", iface, table, count);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx10_mesh_GetAttributeTable(
    iface: *mut ID3DX10Mesh,
    table: *mut D3DX10_ATTRIBUTE_RANGE,
    count: *mut UINT,
) -> HRESULT {
    FIXME!("iface %p, table %p, count %p stub!\n", iface, table, count);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx10_mesh_GenerateAdjacencyAndPointReps(
    iface: *mut ID3DX10Mesh,
    epsilon: f32,
) -> HRESULT {
    FIXME!("iface %p, epsilon %.8e stub!\n", iface, epsilon);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx10_mesh_GenerateGSAdjacency(iface: *mut ID3DX10Mesh) -> HRESULT {
    FIXME!("iface %p stub!\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx10_mesh_SetAdjacencyData(
    iface: *mut ID3DX10Mesh,
    adjacency: *const UINT,
) -> HRESULT {
    FIXME!("iface %p, adjacency %p stub!\n", iface, adjacency);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx10_mesh_GetAdjacencyBuffer(
    iface: *mut ID3DX10Mesh,
    buffer: *mut *mut ID3DX10MeshBuffer,
) -> HRESULT {
    FIXME!("iface %p, buffer %p stub!\n", iface, buffer);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx10_mesh_SetPointRepData(
    iface: *mut ID3DX10Mesh,
    pointreps: *const UINT,
) -> HRESULT {
    FIXME!("iface %p, pointreps %p stub!\n", iface, pointreps);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx10_mesh_GetPointRepBuffer(
    iface: *mut ID3DX10Mesh,
    buffer: *mut *mut ID3DX10MeshBuffer,
) -> HRESULT {
    FIXME!("iface %p, buffer %p stub!\n", iface, buffer);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx10_mesh_Discard(
    iface: *mut ID3DX10Mesh,
    flags: D3DX10_MESH_DISCARD_FLAGS,
) -> HRESULT {
    FIXME!("iface %p, flags %#x stub!\n", iface, flags);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx10_mesh_CloneMesh(
    iface: *mut ID3DX10Mesh,
    flags: UINT,
    pos_semantic: *const i8,
    desc: *const D3D10_INPUT_ELEMENT_DESC,
    decl_count: UINT,
    cloned_mesh: *mut *mut ID3DX10Mesh,
) -> HRESULT {
    FIXME!("iface %p, flags %#x, pos_semantic %s, desc %p, decl_count %u, cloned_mesh %p stub!\n", iface, flags, debugstr_a(pos_semantic), desc, decl_count, cloned_mesh);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx10_mesh_Optimize(
    iface: *mut ID3DX10Mesh,
    flags: UINT,
    face_remap: *mut UINT,
    vertex_remap: *mut *mut ID3D10Blob,
) -> HRESULT {
    FIXME!("iface %p, flags %#x, face_remap %p, vertex_remap %p stub!\n", iface, flags, face_remap, vertex_remap);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx10_mesh_GenerateAttributeBufferFromTable(
    iface: *mut ID3DX10Mesh,
) -> HRESULT {
    FIXME!("iface %p stub!\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx10_mesh_Intersect(
    iface: *mut ID3DX10Mesh,
    ray_pos: *mut D3DXVECTOR3,
    ray_dir: *mut D3DXVECTOR3,
    hit_count: *mut UINT,
    face_index: *mut UINT,
    u: *mut f32,
    v: *mut f32,
    dist: *mut f32,
    all_hits: *mut *mut ID3D10Blob,
) -> HRESULT {
    FIXME!("iface %p, ray_pos %p, ray_dir %p, hit_count %p, u %p, v %p, dist %p, all_hits %p stub!\n", iface, ray_pos, ray_dir, hit_count, u, v, dist, all_hits);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx10_mesh_IntersectSubset(
    iface: *mut ID3DX10Mesh,
    attr_id: UINT,
    ray_pos: *mut D3DXVECTOR3,
    ray_dir: *mut D3DXVECTOR3,
    hit_count: *mut UINT,
    u: *mut f32,
    v: *mut f32,
    dist: *mut f32,
    all_hits: *mut *mut ID3D10Blob,
) -> HRESULT {
    FIXME!("iface %p, attr_id %u, ray_pos %p, ray_dir %p, hit_count %p, u %p, v %p, dist %p, all_hits %p stub!\n", iface, attr_id, ray_pos, ray_dir, hit_count, u, v, dist, all_hits);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx10_mesh_CommitToDevice(iface: *mut ID3DX10Mesh) -> HRESULT {
    FIXME!("iface %p stub!\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx10_mesh_DrawSubset(
    iface: *mut ID3DX10Mesh,
    attr_id: UINT,
) -> HRESULT {
    FIXME!("iface %p, attr_id %u stub!\n", iface, attr_id);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx10_mesh_DrawSubsetInstanced(
    iface: *mut ID3DX10Mesh,
    attr_id: UINT,
    instance_count: UINT,
    start_instance: UINT,
) -> HRESULT {
    FIXME!("iface %p, attr_id %u, instance_count %u, start_instance %u stub!\n", iface, attr_id, instance_count, start_instance);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx10_mesh_GetDeviceVertexBuffer(
    iface: *mut ID3DX10Mesh,
    index: UINT,
    buffer: *mut *mut ID3D10Buffer,
) -> HRESULT {
    FIXME!("iface %p, index %u, buffer %p stub!\n", iface, index, buffer);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx10_mesh_GetDeviceIndexBuffer(
    iface: *mut ID3DX10Mesh,
    buffer: *mut *mut ID3D10Buffer,
) -> HRESULT {
    FIXME!("iface %p, buffer %p stub!\n", iface, buffer);
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn D3DX10CreateMesh(
    device: *mut ID3D10Device,
    decl: *const D3D10_INPUT_ELEMENT_DESC,
    decl_count: UINT,
    position_semantic: *const i8,
    vertex_count: UINT,
    face_count: UINT,
    options: UINT,
    mesh: *mut *mut ID3DX10Mesh,
) -> HRESULT {
    let mut object: *mut d3dx10_mesh;

    *mesh = core::ptr::null_mut();

    object = calloc(
        1,
        (core::mem::size_of::<d3dx10_mesh>()) as _,
    ) as *mut d3dx10_mesh;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).ID3DX10Mesh_iface.lpVtbl = &d3dx10_mesh_vtbl;
    (*object).refcount = 1;

    *mesh = &mut (*object).ID3DX10Mesh_iface;

    return S_OK;
}

// COM vtable tables — generated from mesh.c by vtbl_gen.py
/// mesh.c:319 `static const ID3DX10MeshVtbl d3dx10_mesh_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3dx10_mesh_vtbl: ID3DX10MeshVtbl = ID3DX10MeshVtbl {
    QueryInterface: Some(d3dx10_mesh_QueryInterface),
    AddRef: Some(d3dx10_mesh_AddRef),
    Release: Some(d3dx10_mesh_Release),
    GetFaceCount: Some(d3dx10_mesh_GetFaceCount),
    GetVertexCount: Some(d3dx10_mesh_GetVertexCount),
    GetVertexBufferCount: Some(d3dx10_mesh_GetVertexBufferCount),
    GetFlags: Some(d3dx10_mesh_GetFlags),
    GetVertexDescription: Some(d3dx10_mesh_GetVertexDescription),
    SetVertexData: Some(d3dx10_mesh_SetVertexData),
    GetVertexBuffer: Some(d3dx10_mesh_GetVertexBuffer),
    SetIndexData: Some(d3dx10_mesh_SetIndexData),
    GetIndexBuffer: Some(d3dx10_mesh_GetIndexBuffer),
    SetAttributeData: Some(d3dx10_mesh_SetAttributeData),
    GetAttributeBuffer: Some(d3dx10_mesh_GetAttributeBuffer),
    SetAttributeTable: Some(d3dx10_mesh_SetAttributeTable),
    GetAttributeTable: Some(d3dx10_mesh_GetAttributeTable),
    GenerateAdjacencyAndPointReps: Some(d3dx10_mesh_GenerateAdjacencyAndPointReps),
    GenerateGSAdjacency: Some(d3dx10_mesh_GenerateGSAdjacency),
    SetAdjacencyData: Some(d3dx10_mesh_SetAdjacencyData),
    GetAdjacenctBuffer: Some(d3dx10_mesh_GetAdjacencyBuffer),
    SetPointRepData: Some(d3dx10_mesh_SetPointRepData),
    GetPointRepBuffer: Some(d3dx10_mesh_GetPointRepBuffer),
    Discard: Some(d3dx10_mesh_Discard),
    CloneMesh: Some(d3dx10_mesh_CloneMesh),
    Optimize: Some(d3dx10_mesh_Optimize),
    GenerateAttributeBufferFromTable: Some(d3dx10_mesh_GenerateAttributeBufferFromTable),
    Intersect: Some(d3dx10_mesh_Intersect),
    IntersectSubset: Some(d3dx10_mesh_IntersectSubset),
    CommitToDevice: Some(d3dx10_mesh_CommitToDevice),
    DrawSubset: Some(d3dx10_mesh_DrawSubset),
    DrawSubsetInstanced: Some(d3dx10_mesh_DrawSubsetInstanced),
    GetDeviceVertexBuffer: Some(d3dx10_mesh_GetDeviceVertexBuffer),
    GetDeviceIndexBuffer: Some(d3dx10_mesh_GetDeviceIndexBuffer),
};
