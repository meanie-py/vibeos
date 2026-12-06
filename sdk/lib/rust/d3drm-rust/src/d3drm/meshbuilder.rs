use crate::d3drm::math::D3DRMVectorAdd;
use crate::d3drm::math::D3DRMVectorCrossProduct;
use crate::d3drm::math::D3DRMVectorNormalize;
use crate::d3drm::math::D3DRMVectorSubtract;
use crate::d3drm::d3drm::d3drm;
use crate::d3drm::d3drm_main::d3drm_object_add_destroy_callback;
use crate::d3drm::d3drm_main::d3drm_object_cleanup;
use crate::d3drm::d3drm_main::d3drm_object_delete_destroy_callback;
use crate::d3drm::d3drm_main::d3drm_object_get_class_name;
use crate::d3drm::d3drm_main::d3drm_object_get_name;
use crate::d3drm::d3drm_main::d3drm_object_init;
use crate::d3drm::d3drm_main::d3drm_object_set_name;
use crate::prelude::*;

// meshbuilder.c's own file-scope structs. d3drm_private.h only forward-declares them, so the
// island has an opaque `{ _address: u8 }` for each, which these shadow.
#[repr(C)]
#[derive(Copy, Clone)]
pub struct coords_2d {
    pub u: D3DVALUE,
    pub v: D3DVALUE,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct mesh_material {
    pub color: D3DCOLOR,
    pub material: *mut IDirect3DRMMaterial2,
    pub texture: *mut IDirect3DRMTexture3,
}
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]
pub static mut templates: [::core::ffi::c_char; 3447] = unsafe {
    ::core::mem::transmute::<
        [u8; 3447],
        [::core::ffi::c_char; 3447],
    >(
        *b"xof 0302txt 0064template Header{<3D82AB43-62DA-11CF-AB39-0020AF71E433>WORD major;WORD minor;DWORD flags;}template Vector{<3D82AB5E-62DA-11CF-AB39-0020AF71E433>FLOAT x;FLOAT y;FLOAT z;}template Coords2d{<F6F23F44-7686-11CF-8F52-0040333594A3>FLOAT u;FLOAT v;}template Matrix4x4{<F6F23F45-7686-11CF-8F52-0040333594A3>array FLOAT matrix[16];}template ColorRGBA{<35FF44E0-6C7C-11CF-8F52-0040333594A3>FLOAT red;FLOAT green;FLOAT blue;FLOAT alpha;}template ColorRGB{<D3E16E81-7835-11CF-8F52-0040333594A3>FLOAT red;FLOAT green;FLOAT blue;}template IndexedColor{<1630B820-7842-11CF-8F52-0040333594A3>DWORD index;ColorRGBA indexColor;}template Boolean{<537DA6A0-CA37-11D0-941C-0080C80CFA7B>DWORD truefalse;}template Boolean2d{<4885AE63-78E8-11CF-8F52-0040333594A3>Boolean u;Boolean v;}template MaterialWrap{<4885AE60-78E8-11CF-8F52-0040333594A3>Boolean u;Boolean v;}template TextureFilename{<A42790E1-7810-11CF-8F52-0040333594A3>STRING filename;}template Material{<3D82AB4D-62DA-11CF-AB39-0020AF71E433>ColorRGBA faceColor;FLOAT power;ColorRGB specularColor;ColorRGB emissiveColor;[...]}template MeshFace{<3D82AB5F-62DA-11CF-AB39-0020AF71E433>DWORD nFaceVertexIndices;array DWORD faceVertexIndices[nFaceVertexIndices];}template MeshFaceWraps{<ED1EC5C0-C0A8-11D0-941C-0080C80CFA7B>DWORD nFaceWrapValues;array Boolean2d faceWrapValues[nFaceWrapValues];}template MeshTextureCoords{<F6F23F40-7686-11CF-8F52-0040333594A3>DWORD nTextureCoords;array Coords2d textureCoords[nTextureCoords];}template MeshMaterialList{<F6F23F42-7686-11CF-8F52-0040333594A3>DWORD nMaterials;DWORD nFaceIndexes;array DWORD faceIndexes[nFaceIndexes];[Material]}template MeshNormals{<F6F23F43-7686-11CF-8F52-0040333594A3>DWORD nNormals;array Vector normals[nNormals];DWORD nFaceNormals;array MeshFace faceNormals[nFaceNormals];}template MeshVertexColors{<1630B821-7842-11CF-8F52-0040333594A3>DWORD nVertexColors;array IndexedColor vertexColors[nVertexColors];}template Mesh{<3D82AB44-62DA-11CF-AB39-0020AF71E433>DWORD nVertices;array Vector vertices[nVertices];DWORD nFaces;array MeshFace faces[nFaces];[...]}template FrameTransformMatrix{<F6F23F41-7686-11CF-8F52-0040333594A3>Matrix4x4 frameMatrix;}template Frame{<3D82AB46-62DA-11CF-AB39-0020AF71E433>[...]}template FloatKeys{<10DD46A9-775B-11CF-8F52-0040333594A3>DWORD nValues;array FLOAT values[nValues];}template TimedFloatKeys{<F406B180-7B3B-11CF-8F52-0040333594A3>DWORD time;FloatKeys tfkeys;}template AnimationKey{<10DD46A8-775B-11CF-8F52-0040333594A3>DWORD keyType;DWORD nKeys;array TimedFloatKeys keys[nKeys];}template AnimationOptions{<E2BF56C0-840F-11CF-8F52-0040333594A3>DWORD openclosed;DWORD positionquality;}template Animation{<3D82AB4F-62DA-11CF-AB39-0020AF71E433>[...]}template AnimationSet{<3D82AB50-62DA-11CF-AB39-0020AF71E433>[Animation]}template InlineData{<3A23EEA0-94B1-11D0-AB39-0020AF71E433>[BINARY]}template Url{<3A23EEA1-94B1-11D0-AB39-0020AF71E433>DWORD nUrls;array STRING urls[nUrls];}template ProgressiveMesh{<8A63C360-997D-11D0-941C-0080C80CFA7B>[Url,InlineData]}template Guid{<A42790E0-7810-11CF-8F52-0040333594A3>DWORD data1;WORD data2;WORD data3;array UCHAR data4[8];}template StringProperty{<7F0F21E0-BFE1-11D1-82C0-00A0C9697271>STRING key;STRING value;}template PropertyBag{<7F0F21E1-BFE1-11D1-82C0-00A0C9697271>[StringProperty]}template ExternalVisual{<98116AA0-BDBA-11D1-82C0-00A0C9697271>Guid guidExternalVisual;[...]}template RightHanded{<7F5D5EA0-D53A-11D1-82C0-00A0C9697271>DWORD bRightHanded;}\0",
    )
};

// WINE_DEFAULT_DEBUG_CHANNEL(d3drm)

#[no_mangle]
pub unsafe extern "C" fn d3drm_array_reserve(elements: *mut *mut ::core::ffi::c_void, capacity: *mut SIZE_T, element_count: SIZE_T, element_size: SIZE_T) -> BOOL {
    let mut new_capacity: SIZE_T;
    let mut max_capacity: SIZE_T;
    let mut new_elements: *mut core::ffi::c_void;

    if element_count <= *capacity {
        return (TRUE) as BOOL;
    }

    max_capacity = (!(0 as SIZE_T)).wrapping_div(element_size);
    if max_capacity < element_count {
        return (FALSE) as BOOL;
    }

    new_capacity = max!(*capacity, 4 as SIZE_T);
    while new_capacity < element_count && new_capacity <= max_capacity.wrapping_div(2 as SIZE_T) {
        new_capacity = new_capacity.wrapping_mul(2 as SIZE_T);
    }

    if new_capacity < element_count {
        new_capacity = max_capacity;
    }

    new_elements = realloc(*elements, (new_capacity.wrapping_mul(element_size)) as _);
    if new_elements.is_null() {
        return (FALSE) as BOOL;
    }

    *elements = new_elements;
    *capacity = new_capacity;
    return (TRUE) as BOOL;
}

unsafe extern "C" fn impl_from_IDirect3DRMMesh(mut iface: *mut IDirect3DRMMesh) -> *mut d3drm_mesh {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(d3drm_mesh, IDirect3DRMMesh_iface),
    ) as *mut d3drm_mesh;
}

unsafe extern "C" fn impl_from_IDirect3DRMMeshBuilder2(
    iface: *mut IDirect3DRMMeshBuilder2,
) -> *mut d3drm_mesh_builder {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(
        d3drm_mesh_builder,
        IDirect3DRMMeshBuilder2_iface
    )) as *mut d3drm_mesh_builder;
}

unsafe extern "C" fn impl_from_IDirect3DRMMeshBuilder3(iface: *mut IDirect3DRMMeshBuilder3) -> *mut d3drm_mesh_builder {
    return CONTAINING_RECORD!(iface, d3drm_mesh_builder, IDirect3DRMMeshBuilder3_iface);
}

unsafe extern "C" fn impl_from_IDirect3DRMWrap(iface: *mut IDirect3DRMWrap) -> *mut d3drm_wrap {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(d3drm_wrap, IDirect3DRMWrap_iface)) as *mut d3drm_wrap;
}

unsafe extern "C" fn clean_mesh_builder_data(mesh_builder: *mut d3drm_mesh_builder) {
    let mut i: DWORD;

    IDirect3DRMMeshBuilder3_SetName(core::ptr::addr_of_mut!((*mesh_builder).IDirect3DRMMeshBuilder3_iface), core::ptr::null_mut());
    free((*mesh_builder).vertices as *mut core::ffi::c_void);
    (*mesh_builder).vertices = core::ptr::null_mut();
    (*mesh_builder).nb_vertices = 0;
    (*mesh_builder).vertices_size = 0;
    free((*mesh_builder).normals as *mut core::ffi::c_void);
    (*mesh_builder).normals = core::ptr::null_mut();
    (*mesh_builder).nb_normals = 0;
    (*mesh_builder).normals_size = 0;
    free((*mesh_builder).pFaceData as *mut core::ffi::c_void);
    (*mesh_builder).pFaceData = core::ptr::null_mut();
    (*mesh_builder).face_data_size = 0;
    (*mesh_builder).nb_faces = 0;
    free((*mesh_builder).pCoords2d as *mut core::ffi::c_void);
    (*mesh_builder).pCoords2d = core::ptr::null_mut();
    (*mesh_builder).nb_coords2d = 0;
    i = 0;
    while i < (*mesh_builder).nb_materials {
        if !(*((*mesh_builder).materials as *mut mesh_material).offset(i as isize)).material.is_null() {
            IDirect3DRMMaterial2_Release((*((*mesh_builder).materials as *mut mesh_material).offset(i as isize)).material);
        }
        if !(*((*mesh_builder).materials as *mut mesh_material).offset(i as isize)).texture.is_null() {
            IDirect3DRMTexture3_Release((*((*mesh_builder).materials as *mut mesh_material).offset(i as isize)).texture);
        }
        i = i.wrapping_add(1);
    }
    (*mesh_builder).nb_materials = 0;
    free((*mesh_builder).materials as *mut core::ffi::c_void);
    (*mesh_builder).materials = core::ptr::null_mut();
    free((*mesh_builder).material_indices as *mut core::ffi::c_void);
    (*mesh_builder).material_indices = core::ptr::null_mut();
}

unsafe extern "system" fn d3drm_mesh_builder2_QueryInterface(
    iface: *mut IDirect3DRMMeshBuilder2,
    riid: REFIID,
    out: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mesh_builder: *mut d3drm_mesh_builder = impl_from_IDirect3DRMMeshBuilder2(iface);

    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDirect3DRMMeshBuilder2))
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDirect3DRMMeshBuilder))
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDirect3DRMVisual))
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDirect3DRMObject))
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown))
    {
        *out = core::ptr::addr_of_mut!((*mesh_builder).IDirect3DRMMeshBuilder2_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDirect3DRMMeshBuilder3)) {
        *out = core::ptr::addr_of_mut!((*mesh_builder).IDirect3DRMMeshBuilder3_iface) as *mut core::ffi::c_void;
    } else {
        *out = core::ptr::null_mut();
        WARN!(
            "%s not implemented, returning E_NOINTERFACE.\n",
            debugstr_guid(riid)
        );
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*out as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn d3drm_mesh_builder2_AddRef(iface: *mut IDirect3DRMMeshBuilder2) -> ULONG {
    let mesh_builder: *mut d3drm_mesh_builder = impl_from_IDirect3DRMMeshBuilder2(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*mesh_builder).ref_)) as ULONG;

    return refcount;
}

unsafe extern "system" fn d3drm_mesh_builder2_Release(iface: *mut IDirect3DRMMeshBuilder2) -> ULONG {
    let mesh_builder: *mut d3drm_mesh_builder = impl_from_IDirect3DRMMeshBuilder2(iface);
    let refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*mesh_builder).ref_) as *mut i32) as ULONG;

    if refcount == 0 {
        d3drm_object_cleanup(iface as *mut IDirect3DRMObject, core::ptr::addr_of_mut!((*mesh_builder).obj));
        clean_mesh_builder_data(mesh_builder);
        if !(*mesh_builder).material.is_null() {
            (*(*(*mesh_builder).material).lpVtbl)
                .Release
                .unwrap_unchecked()((*mesh_builder).material);
        }
        if !(*mesh_builder).texture.is_null() {
            (*(*(*mesh_builder).texture).lpVtbl)
                .Release
                .unwrap_unchecked()((*mesh_builder).texture);
        }
        (*(*(*mesh_builder).d3drm).lpVtbl)
            .Release
            .unwrap_unchecked()((*mesh_builder).d3drm);
        free(mesh_builder as *mut core::ffi::c_void);
    }

    return refcount;
}
unsafe extern "system" fn d3drm_mesh_builder2_Clone(
    iface: *mut IDirect3DRMMeshBuilder2,
    outer: *mut IUnknown,
    iid: REFIID,
    out: *mut *mut core::ffi::c_void,
) -> HRESULT {
    // FIXME("iface %p, outer %p, iid %s, out %p stub!\n", iface, outer, debugstr_guid(iid), out);
    E_NOTIMPL
}

unsafe extern "system" fn d3drm_mesh_builder2_AddDestroyCallback(
    iface: *mut IDirect3DRMMeshBuilder2,
    cb: D3DRMOBJECTCALLBACK,
    ctx: *mut core::ffi::c_void,
) -> HRESULT {
    let mesh_builder: *mut d3drm_mesh_builder = impl_from_IDirect3DRMMeshBuilder2(iface);

    return IDirect3DRMMeshBuilder3_AddDestroyCallback(
        core::ptr::addr_of_mut!((*mesh_builder).IDirect3DRMMeshBuilder3_iface),
        cb,
        ctx,
    );
}

unsafe extern "system" fn d3drm_mesh_builder2_DeleteDestroyCallback(
    iface: *mut IDirect3DRMMeshBuilder2,
    cb: D3DRMOBJECTCALLBACK,
    ctx: *mut core::ffi::c_void,
) -> HRESULT {
    let mesh_builder: *mut d3drm_mesh_builder = impl_from_IDirect3DRMMeshBuilder2(iface);

    TRACE!("iface %p, cb %p, ctx %p.\n", iface, cb, ctx);

    return IDirect3DRMMeshBuilder3_DeleteDestroyCallback(
        &raw mut (*mesh_builder).IDirect3DRMMeshBuilder3_iface,
        cb,
        ctx,
    );
}

unsafe extern "system" fn d3drm_mesh_builder3_SetAppData(iface: *mut IDirect3DRMMeshBuilder3, data: DWORD) -> HRESULT {
    let mut mesh_builder: *mut d3drm_mesh_builder = impl_from_IDirect3DRMMeshBuilder3(iface);

    TRACE!("iface %p, data %#lx.\n", iface, data);

    (*mesh_builder).obj.appdata = data;

    return D3DRM_OK;
}

unsafe extern "system" fn d3drm_mesh_builder2_SetAppData(iface: *mut IDirect3DRMMeshBuilder2, data: DWORD) -> HRESULT {
    let mut mesh_builder: *mut d3drm_mesh_builder = impl_from_IDirect3DRMMeshBuilder2(iface);

    return d3drm_mesh_builder3_SetAppData(core::ptr::addr_of_mut!((*mesh_builder).IDirect3DRMMeshBuilder3_iface), data);
}

unsafe extern "system" fn d3drm_mesh_builder3_GetAppData(iface: *mut IDirect3DRMMeshBuilder3) -> DWORD {
    let mut mesh_builder: *mut d3drm_mesh_builder = impl_from_IDirect3DRMMeshBuilder3(iface);

    return (*mesh_builder).obj.appdata;
}
unsafe extern "system" fn d3drm_mesh_builder2_GetAppData(iface: *mut IDirect3DRMMeshBuilder2) -> DWORD {
    let mesh_builder: *mut d3drm_mesh_builder = impl_from_IDirect3DRMMeshBuilder2(iface);
    WINE_TRACE!("iface %p.\n", iface);
    return d3drm_mesh_builder3_GetAppData(core::ptr::addr_of_mut!((*mesh_builder).IDirect3DRMMeshBuilder3_iface));
}

unsafe extern "system" fn d3drm_mesh_builder2_SetName(
    iface: *mut IDirect3DRMMeshBuilder2,
    name: *const core::ffi::c_char,
) -> HRESULT {
    let mesh_builder: *mut d3drm_mesh_builder = impl_from_IDirect3DRMMeshBuilder2(iface);
    WINE_TRACE!("iface %p, name %s.\n", iface, debugstr_a(name));
    return IDirect3DRMMeshBuilder3_SetName(
        core::ptr::addr_of_mut!((*mesh_builder).IDirect3DRMMeshBuilder3_iface),
        name,
    );
}
unsafe extern "system" fn d3drm_mesh_builder2_GetName(iface: *mut IDirect3DRMMeshBuilder2, size: *mut DWORD, name: *mut core::ffi::c_char) -> HRESULT {
    let mut mesh_builder: *mut d3drm_mesh_builder = impl_from_IDirect3DRMMeshBuilder2(iface);

    return IDirect3DRMMeshBuilder3_GetName(core::ptr::addr_of_mut!((*mesh_builder).IDirect3DRMMeshBuilder3_iface), size, name);
}

unsafe extern "system" fn d3drm_mesh_builder2_GetClassName(iface: *mut IDirect3DRMMeshBuilder2, size: *mut DWORD, name: *mut ::core::ffi::c_char) -> HRESULT {
    let mut mesh_builder: *mut d3drm_mesh_builder = impl_from_IDirect3DRMMeshBuilder2(iface);

    return IDirect3DRMMeshBuilder3_GetClassName(core::ptr::addr_of_mut!((*mesh_builder).IDirect3DRMMeshBuilder3_iface), size, name);
}

unsafe extern "system" fn d3drm_mesh_builder2_Load(
    iface: *mut IDirect3DRMMeshBuilder2,
    filename: *mut core::ffi::c_void,
    name: *mut core::ffi::c_void,
    flags: D3DRMLOADOPTIONS,
    cb: D3DRMLOADTEXTURECALLBACK,
    ctx: *mut core::ffi::c_void,
) -> HRESULT {
    let mesh_builder: *mut d3drm_mesh_builder = impl_from_IDirect3DRMMeshBuilder2(iface);

    if cb.is_some() {
        FIXME!("Texture callback is not yet supported\n");
    }

    return IDirect3DRMMeshBuilder3_Load(
        core::ptr::addr_of_mut!((*mesh_builder).IDirect3DRMMeshBuilder3_iface),
        filename,
        name,
        flags,
        None,
        ctx,
    );
}
unsafe extern "system" fn d3drm_mesh_builder2_Save(
    iface: *mut IDirect3DRMMeshBuilder2,
    filename: *const i8,
    format: D3DRMXOFFORMAT,
    flags: D3DRMSAVEOPTIONS,
) -> HRESULT {
    // FIXME("iface %p, filename %s, format %#x, flags %#lx stub!\n", iface, debugstr_a(filename), format, flags);
    E_NOTIMPL
}

unsafe extern "system" fn d3drm_mesh_builder2_Scale(
    iface: *mut IDirect3DRMMeshBuilder2,
    sx: D3DVALUE,
    sy: D3DVALUE,
    sz: D3DVALUE,
) -> HRESULT {
    let mesh_builder: *mut d3drm_mesh_builder = impl_from_IDirect3DRMMeshBuilder2(iface);

    return IDirect3DRMMeshBuilder3_Scale(
        core::ptr::addr_of_mut!((*mesh_builder).IDirect3DRMMeshBuilder3_iface),
        sx,
        sy,
        sz,
    );
}
unsafe extern "system" fn d3drm_mesh_builder2_Translate(
    iface: *mut IDirect3DRMMeshBuilder2,
    tx: D3DVALUE,
    ty: D3DVALUE,
    tz: D3DVALUE,
) -> HRESULT {
    // FIXME("iface %p, tx %.8e, ty %.8e, tz %.8e stub!\n", iface, tx, ty, tz);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_mesh_builder2_SetColorSource(
    iface: *mut IDirect3DRMMeshBuilder2,
    source: D3DRMCOLORSOURCE,
) -> HRESULT {
    // FIXME("iface %p, source %#x stub!\n", iface, source);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_mesh_builder2_GetBox(
    iface: *mut IDirect3DRMMeshBuilder2,
    r#box: *mut D3DRMBOX,
) -> HRESULT {
    // FIXME("iface %p, box %p stub!\n", iface, box);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_mesh_builder2_GenerateNormals(
    iface: *mut IDirect3DRMMeshBuilder2,
) -> HRESULT {
    // FIXME("iface %p stub!\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_mesh_builder2_GetColorSource(
    iface: *mut IDirect3DRMMeshBuilder2,
) -> D3DRMCOLORSOURCE {
    // FIXME("iface %p stub!\n", iface);
    (E_NOTIMPL) as u32
}
unsafe extern "system" fn d3drm_mesh_builder2_AddMesh(
    iface: *mut IDirect3DRMMeshBuilder2,
    mesh: *mut IDirect3DRMMesh,
) -> HRESULT {
    // FIXME("iface %p, mesh %p stub!\n", iface, mesh);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_mesh_builder2_AddMeshBuilder(
    iface: *mut IDirect3DRMMeshBuilder2,
    mesh_builder: *mut IDirect3DRMMeshBuilder,
) -> HRESULT {
    // FIXME("iface %p, mesh_builder %p stub!\n", iface, mesh_builder);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_mesh_builder2_AddFrame(
    iface: *mut IDirect3DRMMeshBuilder2,
    frame: *mut IDirect3DRMFrame,
) -> HRESULT {
    // FIXME("iface %p, frame %p stub!\n", iface, frame);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_mesh_builder2_AddFace(
    iface: *mut IDirect3DRMMeshBuilder2,
    face: *mut IDirect3DRMFace,
) -> HRESULT {
    // FIXME("iface %p, face %p stub!\n", iface, face);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_mesh_builder2_AddFaces(
    iface: *mut IDirect3DRMMeshBuilder2,
    vertex_count: DWORD,
    vertices: *mut D3DVECTOR,
    normal_count: DWORD,
    normals: *mut D3DVECTOR,
    face_data: *mut DWORD,
    array: *mut *mut IDirect3DRMFaceArray,
) -> HRESULT {
    // FIXME("iface %p, vertex_count %lu, vertices %p, normal_count %lu, normals %p, face_data %p, array %p stub!\n", iface, vertex_count, vertices, normal_count, normals, face_data, array);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_mesh_builder2_ReserveSpace(
    iface: *mut IDirect3DRMMeshBuilder2,
    vertex_count: DWORD,
    normal_count: DWORD,
    face_count: DWORD,
) -> HRESULT {
    // FIXME("iface %p, vertex_count %lu, normal_count %lu, face_count %lu stub!\n", iface, vertex_count, normal_count, face_count);
    E_NOTIMPL
}

unsafe extern "system" fn d3drm_mesh_builder2_SetColorRGB(iface: *mut IDirect3DRMMeshBuilder2, red: D3DVALUE, green: D3DVALUE, blue: D3DVALUE) -> HRESULT {
    let mut mesh_builder: *mut d3drm_mesh_builder = impl_from_IDirect3DRMMeshBuilder2(iface);

    return IDirect3DRMMeshBuilder3_SetColorRGB(&raw mut (*mesh_builder).IDirect3DRMMeshBuilder3_iface, red, green, blue);
}

unsafe extern "system" fn d3drm_mesh_builder2_SetColor(iface: *mut IDirect3DRMMeshBuilder2, color: D3DCOLOR) -> HRESULT {
    let mesh_builder: *mut d3drm_mesh_builder = impl_from_IDirect3DRMMeshBuilder2(iface);

    return IDirect3DRMMeshBuilder3_SetColor(core::ptr::addr_of_mut!((*mesh_builder).IDirect3DRMMeshBuilder3_iface), color);
}

unsafe extern "system" fn d3drm_mesh_builder2_SetTexture(
    iface: *mut IDirect3DRMMeshBuilder2,
    texture: *mut IDirect3DRMTexture,
) -> HRESULT {
    let mesh_builder: *mut d3drm_mesh_builder = impl_from_IDirect3DRMMeshBuilder2(iface);
    let mut texture3: *mut IDirect3DRMTexture3 = core::ptr::null_mut();
    let mut hr: HRESULT = D3DRM_OK;

    TRACE!("iface %p, texture %p.\n", iface, texture);

    if !texture.is_null() {
        hr = IDirect3DRMTexture_QueryInterface(
            texture,
            core::ptr::addr_of!(IID_IDirect3DRMTexture3),
            core::ptr::addr_of_mut!(texture3) as *mut *mut core::ffi::c_void,
        );
    }
    if hr >= 0 {
        hr = IDirect3DRMMeshBuilder3_SetTexture(
            core::ptr::addr_of_mut!((*mesh_builder).IDirect3DRMMeshBuilder3_iface),
            texture3,
        );
    }
    if !texture3.is_null() {
        IDirect3DRMTexture3_Release(texture3);
    }

    return hr;
}

unsafe extern "system" fn d3drm_mesh_builder2_SetMaterial(
    mut iface: *mut IDirect3DRMMeshBuilder2,
    mut material: *mut IDirect3DRMMaterial,
) -> HRESULT {
    let mut mesh_builder: *mut d3drm_mesh_builder = impl_from_IDirect3DRMMeshBuilder2(iface);
    WINE_TRACE!("iface %p, material %p.\n", iface, material);
    return IDirect3DRMMeshBuilder3_SetMaterial(
        &raw mut (*mesh_builder).IDirect3DRMMeshBuilder3_iface,
        material as *mut IDirect3DRMMaterial2,
    );
}
unsafe extern "system" fn d3drm_mesh_builder2_SetTextureTopology(
    iface: *mut IDirect3DRMMeshBuilder2,
    wrap_u: BOOL,
    wrap_v: BOOL,
) -> HRESULT {
    // FIXME("iface %p, wrap_u %#x, wrap_v %#x stub!\n", iface, wrap_u, wrap_v);
    E_NOTIMPL
}

unsafe extern "system" fn d3drm_mesh_builder2_SetQuality(iface: *mut IDirect3DRMMeshBuilder2, quality: D3DRMRENDERQUALITY) -> HRESULT {
    let mesh_builder: *mut d3drm_mesh_builder = impl_from_IDirect3DRMMeshBuilder2(iface);
    return IDirect3DRMMeshBuilder3_SetQuality(core::ptr::addr_of_mut!((*mesh_builder).IDirect3DRMMeshBuilder3_iface), quality);
}
unsafe extern "system" fn d3drm_mesh_builder2_SetPerspective(
    iface: *mut IDirect3DRMMeshBuilder2,
    enable: BOOL,
) -> HRESULT {
    // FIXME("iface %p, enable %#x stub!\n", iface, enable);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_mesh_builder2_SetVertex(
    iface: *mut IDirect3DRMMeshBuilder2,
    index: DWORD,
    x: D3DVALUE,
    y: D3DVALUE,
    z: D3DVALUE,
) -> HRESULT {
    // FIXME("iface %p, index %lu, x %.8e, y %.8e, z %.8e stub!\n", iface, index, x, y, z);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_mesh_builder2_SetNormal(
    iface: *mut IDirect3DRMMeshBuilder2,
    index: DWORD,
    x: D3DVALUE,
    y: D3DVALUE,
    z: D3DVALUE,
) -> HRESULT {
    // FIXME("iface %p, index %lu, x %.8e, y %.8e, z %.8e stub!\n", iface, index, x, y, z);
    E_NOTIMPL
}

unsafe extern "system" fn d3drm_mesh_builder2_SetTextureCoordinates(iface: *mut IDirect3DRMMeshBuilder2, index: DWORD, u: D3DVALUE, v: D3DVALUE) -> HRESULT {
    let mesh_builder: *mut d3drm_mesh_builder = impl_from_IDirect3DRMMeshBuilder2(iface);

    return IDirect3DRMMeshBuilder3_SetTextureCoordinates(&mut (*mesh_builder).IDirect3DRMMeshBuilder3_iface as *mut _, index, u, v);
}
unsafe extern "system" fn d3drm_mesh_builder2_SetVertexColor(
    iface: *mut IDirect3DRMMeshBuilder2,
    index: DWORD,
    color: D3DCOLOR,
) -> HRESULT {
    // FIXME("iface %p, index %lu, color 0x%08lx stub!\n", iface, index, color);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_mesh_builder2_SetVertexColorRGB(
    iface: *mut IDirect3DRMMeshBuilder2,
    index: DWORD,
    red: D3DVALUE,
    green: D3DVALUE,
    blue: D3DVALUE,
) -> HRESULT {
    // FIXME("iface %p, index %lu, red %.8e, green %.8e, blue %.8e stub!\n", iface, index, red, green, blue);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_mesh_builder2_GetFaces(
    iface: *mut IDirect3DRMMeshBuilder2,
    array: *mut *mut IDirect3DRMFaceArray,
) -> HRESULT {
    // FIXME("iface %p, array %p stub!\n", iface, array);
    E_NOTIMPL
}

unsafe extern "system" fn d3drm_mesh_builder2_GetVertices(
    mut iface: *mut IDirect3DRMMeshBuilder2,
    mut vertex_count: *mut DWORD,
    mut vertices: *mut D3DVECTOR,
    mut normal_count: *mut DWORD,
    mut normals: *mut D3DVECTOR,
    mut face_data_size: *mut DWORD,
    mut face_data: *mut DWORD,
) -> HRESULT {
    let mut mesh_builder: *mut d3drm_mesh_builder = impl_from_IDirect3DRMMeshBuilder2(iface);
    WINE_TRACE!("iface %p, vertex_count %p, vertices %p, normal_count %p, normals %p, face_data_size %p, face_data %p.\n", iface, vertex_count, vertices, normal_count, normals, face_data_size, face_data);
    if !vertices.is_null()
        && (vertex_count.is_null() || (*vertex_count as SIZE_T) < (*mesh_builder).nb_vertices)
    {
        return D3DRMERR_BADVALUE;
    }
    if !vertex_count.is_null() {
        *vertex_count = (*mesh_builder).nb_vertices as DWORD;
    }
    if !vertices.is_null() && (*mesh_builder).nb_vertices != 0 {
        memcpy(
            vertices as *mut ::core::ffi::c_void,
            (*mesh_builder).vertices as *const ::core::ffi::c_void,
            ((*mesh_builder).nb_vertices as size_t)
                .wrapping_mul(::core::mem::size_of::<D3DVECTOR>() as size_t),
        );
    }
    if !normals.is_null()
        && (normal_count.is_null() || (*normal_count as SIZE_T) < (*mesh_builder).nb_normals)
    {
        return D3DRMERR_BADVALUE;
    }
    if !normal_count.is_null() {
        *normal_count = (*mesh_builder).nb_normals as DWORD;
    }
    if !normals.is_null() && (*mesh_builder).nb_normals != 0 {
        memcpy(
            normals as *mut ::core::ffi::c_void,
            (*mesh_builder).normals as *const ::core::ffi::c_void,
            ((*mesh_builder).nb_normals as size_t)
                .wrapping_mul(::core::mem::size_of::<D3DVECTOR>() as size_t),
        );
    }
    if !face_data.is_null()
        && (face_data_size.is_null() || *face_data_size < (*mesh_builder).face_data_size)
    {
        return D3DRMERR_BADVALUE;
    }
    if !face_data_size.is_null() {
        *face_data_size = (*mesh_builder).face_data_size;
    }
    if !face_data.is_null() && (*mesh_builder).face_data_size != 0 {
        memcpy(
            face_data as *mut ::core::ffi::c_void,
            (*mesh_builder).pFaceData,
            ((*mesh_builder).face_data_size as size_t)
                .wrapping_mul(::core::mem::size_of::<DWORD>() as size_t),
        );
    }
    return D3DRM_OK;
}

unsafe extern "system" fn d3drm_mesh_builder2_GetTextureCoordinates(iface: *mut IDirect3DRMMeshBuilder2, index: DWORD, u: *mut D3DVALUE, v: *mut D3DVALUE) -> HRESULT {
    let mesh_builder: *mut d3drm_mesh_builder = impl_from_IDirect3DRMMeshBuilder2(iface);

    return IDirect3DRMMeshBuilder3_GetTextureCoordinates(core::ptr::addr_of_mut!((*mesh_builder).IDirect3DRMMeshBuilder3_iface), index, u, v);
}

unsafe extern "system" fn d3drm_mesh_builder2_AddVertex(
    iface: *mut IDirect3DRMMeshBuilder2,
    x: D3DVALUE,
    y: D3DVALUE,
    z: D3DVALUE,
) -> i32 {
    let mesh_builder: *mut d3drm_mesh_builder = impl_from_IDirect3DRMMeshBuilder2(iface);

    return IDirect3DRMMeshBuilder3_AddVertex(core::ptr::addr_of_mut!((*mesh_builder).IDirect3DRMMeshBuilder3_iface), x, y, z);
}

unsafe extern "system" fn d3drm_mesh_builder2_AddNormal(
    iface: *mut IDirect3DRMMeshBuilder2,
    x: D3DVALUE,
    y: D3DVALUE,
    z: D3DVALUE,
) -> i32 {
    let mut mesh_builder: *mut d3drm_mesh_builder = impl_from_IDirect3DRMMeshBuilder2(iface);

    TRACE!(
        "iface %p, x %.8e, y %.8e, z %.8e.\n",
        iface,
        x as f64,
        y as f64,
        z as f64
    );

    return IDirect3DRMMeshBuilder3_AddNormal(
        core::ptr::addr_of_mut!((*mesh_builder).IDirect3DRMMeshBuilder3_iface),
        x,
        y,
        z,
    );
}

unsafe extern "system" fn d3drm_mesh_builder2_CreateFace(iface: *mut IDirect3DRMMeshBuilder2, face: *mut *mut IDirect3DRMFace) -> HRESULT {
    let mut object: *mut d3drm_face = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = d3drm_face_create(core::ptr::addr_of_mut!(object));
    if hr < 0 {
        return hr;
    }

    *face = core::ptr::addr_of_mut!((*object).IDirect3DRMFace_iface);

    return S_OK;
}

unsafe extern "system" fn d3drm_mesh_builder2_GetQuality(
    mut iface: *mut IDirect3DRMMeshBuilder2,
) -> D3DRMRENDERQUALITY {
    let mut mesh_builder: *mut d3drm_mesh_builder = impl_from_IDirect3DRMMeshBuilder2(iface);
    WINE_TRACE!("iface %p\n", iface);
    return (*mesh_builder).quality;
}
unsafe extern "system" fn d3drm_mesh_builder2_GetPerspective(
    iface: *mut IDirect3DRMMeshBuilder2,
) -> BOOL {
    // FIXME("iface %p stub!\n", iface);
    (FALSE as i32)
}

unsafe extern "system" fn d3drm_mesh_builder2_GetFaceCount(
    mut iface: *mut IDirect3DRMMeshBuilder2,
) -> ::core::ffi::c_int {
    let mut mesh_builder: *mut d3drm_mesh_builder = impl_from_IDirect3DRMMeshBuilder2(iface);
    WINE_TRACE!("iface %p.\n", iface);
    return (*mesh_builder).nb_faces as ::core::ffi::c_int;
}

unsafe extern "system" fn d3drm_mesh_builder2_GetVertexCount(iface: *mut IDirect3DRMMeshBuilder2) -> i32 {
    let mut mesh_builder: *mut d3drm_mesh_builder = impl_from_IDirect3DRMMeshBuilder2(iface);

    return (*mesh_builder).nb_vertices as i32;
}
unsafe extern "system" fn d3drm_mesh_builder2_GetVertexColor(
    iface: *mut IDirect3DRMMeshBuilder2,
    index: DWORD,
) -> D3DCOLOR {
    // FIXME("iface %p, index %lu stub!\n", iface, index);
    0
}

unsafe extern "system" fn d3drm_mesh_builder2_CreateMesh(iface: *mut IDirect3DRMMeshBuilder2, mesh: *mut *mut IDirect3DRMMesh) -> HRESULT {
    let mut mesh_builder: *mut d3drm_mesh_builder = impl_from_IDirect3DRMMeshBuilder2(iface);

    return IDirect3DRMMeshBuilder3_CreateMesh(core::ptr::addr_of_mut!((*mesh_builder).IDirect3DRMMeshBuilder3_iface), mesh);
}
unsafe extern "system" fn d3drm_mesh_builder2_GenerateNormals2(
    iface: *mut IDirect3DRMMeshBuilder2,
    crease: D3DVALUE,
    flags: DWORD,
) -> HRESULT {
    // FIXME("iface %p, crease %.8e, flags %#lx stub!\n", iface, crease, flags);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_mesh_builder2_GetFace(
    iface: *mut IDirect3DRMMeshBuilder2,
    index: DWORD,
    face: *mut *mut IDirect3DRMFace,
) -> HRESULT {
    // FIXME("iface %p, index %lu, face %p stub!\n", iface, index, face);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_mesh_builder3_QueryInterface(
    mut iface: *mut IDirect3DRMMeshBuilder3,
    riid: *const GUID,
    mut out: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut mesh_builder: *mut d3drm_mesh_builder = impl_from_IDirect3DRMMeshBuilder3(iface);
    WINE_TRACE!("iface %p, riid %s, out %p.\n", iface, debugstr_guid(riid as *const _GUID), out);
    return d3drm_mesh_builder2_QueryInterface(
        core::ptr::addr_of_mut!((*mesh_builder).IDirect3DRMMeshBuilder2_iface),
        riid,
        out,
    );
}
unsafe extern "system" fn d3drm_mesh_builder3_AddRef(iface: *mut IDirect3DRMMeshBuilder3) -> ULONG {
    let mut mesh_builder: *mut d3drm_mesh_builder = impl_from_IDirect3DRMMeshBuilder3(iface);
    WINE_TRACE!("iface %p.\n", iface);
    return d3drm_mesh_builder2_AddRef(core::ptr::addr_of_mut!((*mesh_builder).IDirect3DRMMeshBuilder2_iface));
}
unsafe extern "system" fn d3drm_mesh_builder3_Release(mut iface: *mut IDirect3DRMMeshBuilder3) -> ULONG {
    let mut mesh_builder: *mut d3drm_mesh_builder = impl_from_IDirect3DRMMeshBuilder3(iface);
    WINE_TRACE!("iface %p.\n", iface);
    return d3drm_mesh_builder2_Release(core::ptr::addr_of_mut!((*mesh_builder).IDirect3DRMMeshBuilder2_iface));
}
unsafe extern "system" fn d3drm_mesh_builder3_Clone(
    iface: *mut IDirect3DRMMeshBuilder3,
    outer: *mut IUnknown,
    iid: REFIID,
    out: *mut *mut core::ffi::c_void,
) -> HRESULT {
    // FIXME("iface %p, outer %p, iid %s, out %p stub!\n", iface, outer, debugstr_guid(iid), out);
    E_NOTIMPL
}

unsafe extern "system" fn d3drm_mesh_builder3_AddDestroyCallback(
    iface: *mut IDirect3DRMMeshBuilder3,
    cb: D3DRMOBJECTCALLBACK,
    ctx: *mut core::ffi::c_void,
) -> HRESULT {
    let mesh_builder: *mut d3drm_mesh_builder = impl_from_IDirect3DRMMeshBuilder3(iface);
    WINE_TRACE!("iface %p, cb %p, ctx %p.\n", iface, cb, ctx);
    return d3drm_object_add_destroy_callback(core::ptr::addr_of_mut!((*mesh_builder).obj), cb, ctx);
}
unsafe extern "system" fn d3drm_mesh_builder3_DeleteDestroyCallback(
    iface: *mut IDirect3DRMMeshBuilder3,
    cb: D3DRMOBJECTCALLBACK,
    ctx: *mut core::ffi::c_void,
) -> HRESULT {
    let mesh_builder: *mut d3drm_mesh_builder = impl_from_IDirect3DRMMeshBuilder3(iface);
    WINE_TRACE!("iface %p, cb %p, ctx %p.\n", iface, cb, ctx);
    return d3drm_object_delete_destroy_callback(
        core::ptr::addr_of_mut!((*mesh_builder).obj),
        cb,
        ctx,
    );
}

unsafe extern "system" fn d3drm_mesh_builder3_SetName(iface: *mut IDirect3DRMMeshBuilder3, name: *const i8) -> HRESULT {
    let mut mesh_builder: *mut d3drm_mesh_builder = impl_from_IDirect3DRMMeshBuilder3(iface);

    return d3drm_object_set_name(core::ptr::addr_of_mut!((*mesh_builder).obj), name);
}

unsafe extern "system" fn d3drm_mesh_builder3_GetName(
    iface: *mut IDirect3DRMMeshBuilder3,
    size: *mut DWORD,
    name: *mut core::ffi::c_char,
) -> HRESULT {
    let mut mesh_builder: *mut d3drm_mesh_builder = impl_from_IDirect3DRMMeshBuilder3(iface);
    WINE_TRACE!("iface %p, size %p, name %p.\n", iface, size, name);
    return d3drm_object_get_name(
        core::ptr::addr_of_mut!((*mesh_builder).obj),
        size,
        name,
    );
}

unsafe extern "system" fn d3drm_mesh_builder3_GetClassName(iface: *mut IDirect3DRMMeshBuilder3, size: *mut DWORD, name: *mut ::core::ffi::c_char) -> HRESULT {
    let mut meshbuilder: *mut d3drm_mesh_builder = impl_from_IDirect3DRMMeshBuilder3(iface);

    TRACE!("iface %p, size %p, name %p.\n", iface, size, name);

    return d3drm_object_get_class_name(core::ptr::addr_of_mut!((*meshbuilder).obj), size, name);
}
#[no_mangle]
pub unsafe extern "C" fn load_mesh_data(iface: *mut IDirect3DRMMeshBuilder3, pData: *mut IDirectXFileData, load_texture_proc: D3DRMLOADTEXTURECALLBACK, arg: *mut core::ffi::c_void) -> HRESULT {
    let mesh_builder: *mut d3drm_mesh_builder = impl_from_IDirect3DRMMeshBuilder3(iface);
    let mut pData2: *mut IDirectXFileData = core::ptr::null_mut();
    let mut guid: *const GUID = core::ptr::null();
    let mut size: DWORD = 0;
    let mut ptr: *mut BYTE = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    let mut ret: HRESULT = D3DRMERR_BADOBJECT;
    let mut faces_vertex_idx_data: *mut DWORD = core::ptr::null_mut();
    let mut faces_vertex_idx_ptr: *mut DWORD = core::ptr::null_mut();
    let mut faces_vertex_idx_size: DWORD = 0;
    let mut faces_normal_idx_data: *mut DWORD = core::ptr::null_mut();
    let mut faces_normal_idx_ptr: *mut DWORD = core::ptr::null_mut();
    let mut faces_data_ptr: *mut DWORD = core::ptr::null_mut();
    let mut faces_data_size: DWORD = 0;
    let mut i: DWORD = 0;

    'end: {
        hr = IDirectXFileData_GetName(pData, core::ptr::null_mut(), core::ptr::addr_of_mut!(size));
        if hr != (DXFILE_OK as HRESULT) {
            return hr;
        }
        if size != 0 {
            let mut name: *mut core::ffi::c_char = core::ptr::null_mut();

            name = malloc(size as usize) as *mut core::ffi::c_char;
            if name.is_null() {
                return E_OUTOFMEMORY;
            }

            hr = IDirectXFileData_GetName(pData, name, core::ptr::addr_of_mut!(size));
            if hr >= 0 {
                IDirect3DRMMeshBuilder3_SetName(iface, name);
            }
            free(name as *mut core::ffi::c_void);
            if hr != (DXFILE_OK as HRESULT) {
                return hr;
            }
        }

        (*mesh_builder).nb_normals = 0;

        hr = IDirectXFileData_GetData(pData, core::ptr::null_mut(), core::ptr::addr_of_mut!(size), core::ptr::addr_of_mut!(ptr) as *mut *mut core::ffi::c_void);
        if hr != (DXFILE_OK as HRESULT) {
            break 'end;
        }

        (*mesh_builder).nb_vertices = *(ptr as *mut DWORD) as SIZE_T;
        (*mesh_builder).nb_faces = *(ptr
            .offset(core::mem::size_of::<DWORD>() as isize)
            .offset(
                ((*mesh_builder).nb_vertices as usize)
                    .wrapping_mul(core::mem::size_of::<D3DVECTOR>()) as isize,
            ) as *mut DWORD);
        faces_vertex_idx_size = (size as usize)
            .wrapping_sub(core::mem::size_of::<DWORD>())
            .wrapping_sub(((*mesh_builder).nb_vertices as usize).wrapping_mul(core::mem::size_of::<D3DVECTOR>()))
            .wrapping_sub(core::mem::size_of::<DWORD>()) as DWORD;

        if d3drm_array_reserve(
            core::ptr::addr_of_mut!((*mesh_builder).vertices) as *mut *mut core::ffi::c_void,
            core::ptr::addr_of_mut!((*mesh_builder).vertices_size),
            (*mesh_builder).nb_vertices,
            core::mem::size_of::<D3DVECTOR>() as SIZE_T,
        ) == 0
        {
            hr = E_OUTOFMEMORY;
            break 'end;
        }
        memcpy(
            (*mesh_builder).vertices as *mut core::ffi::c_void,
            ptr.offset(core::mem::size_of::<DWORD>() as isize) as *const core::ffi::c_void,
            ((*mesh_builder).nb_vertices as usize).wrapping_mul(core::mem::size_of::<D3DVECTOR>()),
        );

        faces_vertex_idx_data = malloc(faces_vertex_idx_size as usize) as *mut DWORD;
        faces_vertex_idx_ptr = faces_vertex_idx_data;
        memcpy(
            faces_vertex_idx_data as *mut core::ffi::c_void,
            ptr
                .offset(core::mem::size_of::<DWORD>() as isize)
                .offset(((*mesh_builder).nb_vertices as usize).wrapping_mul(core::mem::size_of::<D3DVECTOR>()) as isize)
                .offset(core::mem::size_of::<DWORD>() as isize) as *const core::ffi::c_void,
            faces_vertex_idx_size as usize,
        );

        /* Each vertex index will have its normal index counterpart so just allocate twice the size */
        (*mesh_builder).pFaceData = malloc(
            (faces_vertex_idx_size).wrapping_mul(2 as DWORD) as usize,
        );
        faces_data_ptr = (*mesh_builder).pFaceData as *mut DWORD;

        while 1 != 0 {
            let mut object: *mut IDirectXFileObject = core::ptr::null_mut();

            hr = IDirectXFileData_GetNextObject(pData, core::ptr::addr_of_mut!(object));
            if hr == DXFILEERR_NOMOREOBJECTS {
                break;
            }
            if hr != (DXFILE_OK as HRESULT) {
                break 'end;
            }

            hr = IDirectXFileObject_QueryInterface(object, core::ptr::addr_of!(IID_IDirectXFileData), core::ptr::addr_of_mut!(pData2) as *mut *mut core::ffi::c_void);
            IDirectXFileObject_Release(object);
            if hr != (DXFILE_OK as HRESULT) {
                break 'end;
            }

            hr = IDirectXFileData_GetType(pData2, core::ptr::addr_of_mut!(guid));
            if hr != (DXFILE_OK as HRESULT) {
                break 'end;
            }

            if IsEqualGUID!(guid, core::ptr::addr_of!(TID_D3DRMMeshNormals)) != false {
                let mut nb_faces_normals: DWORD = 0;
                let mut faces_normal_idx_size: DWORD = 0;

                hr = IDirectXFileData_GetData(pData2, core::ptr::null_mut(), core::ptr::addr_of_mut!(size), core::ptr::addr_of_mut!(ptr) as *mut *mut core::ffi::c_void);
                if hr != (DXFILE_OK as HRESULT) {
                    break 'end;
                }

                (*mesh_builder).nb_normals = *(ptr as *mut DWORD) as SIZE_T;
                nb_faces_normals = *(ptr
                    .offset(core::mem::size_of::<DWORD>() as isize)
                    .offset(((*mesh_builder).nb_normals as usize).wrapping_mul(core::mem::size_of::<D3DVECTOR>()) as isize)
                    as *mut DWORD);

                if nb_faces_normals != (*mesh_builder).nb_faces {
                    WARN!("nb_face_normals (%ld) != nb_faces (%ld)\n", nb_faces_normals, (*mesh_builder).nb_faces);
                }

                if d3drm_array_reserve(
                    core::ptr::addr_of_mut!((*mesh_builder).normals) as *mut *mut core::ffi::c_void,
                    core::ptr::addr_of_mut!((*mesh_builder).normals_size),
                    (*mesh_builder).nb_normals,
                    core::mem::size_of::<D3DVECTOR>() as SIZE_T,
                ) == 0
                {
                    hr = E_OUTOFMEMORY;
                    break 'end;
                }
                memcpy(
                    (*mesh_builder).normals as *mut core::ffi::c_void,
                    ptr.offset(core::mem::size_of::<DWORD>() as isize) as *const core::ffi::c_void,
                    ((*mesh_builder).nb_normals as usize).wrapping_mul(core::mem::size_of::<D3DVECTOR>()),
                );

                faces_normal_idx_size = (size as usize).wrapping_sub(
                    (2 as usize)
                        .wrapping_mul(core::mem::size_of::<DWORD>())
                        .wrapping_add(((*mesh_builder).nb_normals as usize).wrapping_mul(core::mem::size_of::<D3DVECTOR>())),
                ) as DWORD;
                faces_normal_idx_data = malloc(faces_normal_idx_size as usize) as *mut DWORD;
                faces_normal_idx_ptr = faces_normal_idx_data;
                memcpy(
                    faces_normal_idx_data as *mut core::ffi::c_void,
                    ptr
                        .offset(core::mem::size_of::<DWORD>() as isize)
                        .offset(((*mesh_builder).nb_normals as usize).wrapping_mul(core::mem::size_of::<D3DVECTOR>()) as isize)
                        .offset(core::mem::size_of::<DWORD>() as isize) as *const core::ffi::c_void,
                    faces_normal_idx_size as usize,
                );
            } else if IsEqualGUID!(guid, core::ptr::addr_of!(TID_D3DRMMeshTextureCoords)) != false {
                hr = IDirectXFileData_GetData(pData2, core::ptr::null_mut(), core::ptr::addr_of_mut!(size), core::ptr::addr_of_mut!(ptr) as *mut *mut core::ffi::c_void);
                if hr != (DXFILE_OK as HRESULT) {
                    break 'end;
                }

                (*mesh_builder).nb_coords2d = *(ptr as *mut DWORD);

                (*mesh_builder).pCoords2d = calloc(
                    (*mesh_builder).nb_coords2d as usize,
                    core::mem::size_of::<coords_2d>(),
                ) as _;
                memcpy(
                    (*mesh_builder).pCoords2d as *mut core::ffi::c_void,
                    ptr.offset(core::mem::size_of::<DWORD>() as isize) as *const core::ffi::c_void,
                    ((*mesh_builder).nb_coords2d as usize).wrapping_mul(core::mem::size_of::<coords_2d>()),
                );
            } else if IsEqualGUID!(guid, core::ptr::addr_of!(TID_D3DRMMeshMaterialList)) != false {
                let mut nb_materials: DWORD = 0;
                let mut nb_face_indices: DWORD = 0;
                let mut data_size: DWORD = 0;
                let mut child: *mut IDirectXFileObject = core::ptr::null_mut();
                let mut i: DWORD = 0;
                let mut values: *mut f32 = core::ptr::null_mut();
                let mut texture_object: *mut d3drm_texture = core::ptr::null_mut();

                hr = IDirectXFileData_GetData(pData2, core::ptr::null_mut(), core::ptr::addr_of_mut!(size), core::ptr::addr_of_mut!(ptr) as *mut *mut core::ffi::c_void);
                if hr != (DXFILE_OK as HRESULT) {
                    break 'end;
                }

                nb_materials = *(ptr as *mut DWORD);
                nb_face_indices = *(ptr.offset(core::mem::size_of::<DWORD>() as isize) as *mut DWORD);
                data_size = (2 as usize)
                    .wrapping_mul(core::mem::size_of::<DWORD>())
                    .wrapping_add((nb_face_indices as usize).wrapping_mul(core::mem::size_of::<DWORD>())) as DWORD;

                if size != data_size {
                    WARN!("Returned size %lu does not match expected one %lu\n", size, data_size);
                }

                (*mesh_builder).material_indices = calloc(
                    nb_face_indices as usize,
                    core::mem::size_of::<DWORD>(),
                ) as *mut DWORD;
                if (*mesh_builder).material_indices.is_null() {
                    break 'end;
                }
                memcpy(
                    (*mesh_builder).material_indices as *mut core::ffi::c_void,
                    ptr.offset((2 as usize).wrapping_mul(core::mem::size_of::<DWORD>()) as isize) as *const core::ffi::c_void,
                    (nb_face_indices as usize).wrapping_mul(core::mem::size_of::<DWORD>()),
                );

                (*mesh_builder).materials = calloc(
                    nb_materials as usize,
                    core::mem::size_of::<mesh_material>(),
                ) as _;
                if (*mesh_builder).materials.is_null() {
                    free((*mesh_builder).material_indices as *mut core::ffi::c_void);
                    break 'end;
                }
                (*mesh_builder).nb_materials = nb_materials;

                loop {
                    hr = IDirectXFileData_GetNextObject(pData2, core::ptr::addr_of_mut!(child));
                    if !(hr >= 0 && i < nb_materials) {
                        break;
                    }

                    let mut data: *mut IDirectXFileData = core::ptr::null_mut();
                    let mut reference: *mut IDirectXFileDataReference = core::ptr::null_mut();
                    let mut material_child: *mut IDirectXFileObject = core::ptr::null_mut();
                    let mut object: *mut d3drm_material = core::ptr::null_mut();

                    hr = IDirectXFileObject_QueryInterface(child, core::ptr::addr_of!(IID_IDirectXFileData), core::ptr::addr_of_mut!(data) as *mut *mut core::ffi::c_void);
                    if hr < 0 {
                        hr = IDirectXFileObject_QueryInterface(child, core::ptr::addr_of!(IID_IDirectXFileDataReference), core::ptr::addr_of_mut!(reference) as *mut *mut core::ffi::c_void);
                        IDirectXFileObject_Release(child);
                        if hr < 0 {
                            break 'end;
                        }

                        hr = IDirectXFileDataReference_Resolve(reference, core::ptr::addr_of_mut!(data));
                        IDirectXFileDataReference_Release(reference);
                        if hr < 0 {
                            break 'end;
                        }
                    } else {
                        IDirectXFileObject_Release(child);
                    }

                    hr = d3drm_material_create(core::ptr::addr_of_mut!(object), (*mesh_builder).d3drm);
                    if hr < 0 {
                        IDirectXFileData_Release(data);
                        break 'end;
                    }
                    (*((*mesh_builder).materials as *mut mesh_material).offset(i as isize)).material = core::ptr::addr_of_mut!((*object).IDirect3DRMMaterial2_iface);

                    hr = IDirectXFileData_GetData(data, core::ptr::null_mut(), core::ptr::addr_of_mut!(size), core::ptr::addr_of_mut!(ptr) as *mut *mut core::ffi::c_void);
                    if hr != (DXFILE_OK as HRESULT) {
                        IDirectXFileData_Release(data);
                        break 'end;
                    }

                    if size != 44 {
                        WARN!("Material size %lu does not match expected one %u\n", size, 44);
                    }

                    values = ptr as *mut f32;

                    d3drm_set_color(
                        core::ptr::addr_of_mut!((*((*mesh_builder).materials as *mut mesh_material).offset(i as isize)).color),
                        *values.offset(0 as isize),
                        *values.offset(1 as isize),
                        *values.offset(2 as isize),
                        *values.offset(3 as isize),
                    );

                    IDirect3DRMMaterial2_SetAmbient((*((*mesh_builder).materials as *mut mesh_material).offset(i as isize)).material, *values.offset(0 as isize), *values.offset(1 as isize), *values.offset(2 as isize)); /* Alpha ignored */
                    IDirect3DRMMaterial2_SetPower((*((*mesh_builder).materials as *mut mesh_material).offset(i as isize)).material, *values.offset(4 as isize));
                    IDirect3DRMMaterial2_SetSpecular((*((*mesh_builder).materials as *mut mesh_material).offset(i as isize)).material, *values.offset(5 as isize), *values.offset(6 as isize), *values.offset(7 as isize));
                    IDirect3DRMMaterial2_SetEmissive((*((*mesh_builder).materials as *mut mesh_material).offset(i as isize)).material, *values.offset(8 as isize), *values.offset(9 as isize), *values.offset(10 as isize));

                    (*((*mesh_builder).materials as *mut mesh_material).offset(i as isize)).texture = core::ptr::null_mut();

                    hr = IDirectXFileData_GetNextObject(data, core::ptr::addr_of_mut!(material_child));
                    if hr == S_OK {
                        let mut data: *mut IDirectXFileData = core::ptr::null_mut();
                        let mut filename: *mut *mut core::ffi::c_char = core::ptr::null_mut();

                        if (IDirectXFileObject_QueryInterface(material_child, core::ptr::addr_of!(IID_IDirectXFileData), core::ptr::addr_of_mut!(data) as *mut *mut core::ffi::c_void), { hr = IDirectXFileObject_QueryInterface(material_child, core::ptr::addr_of!(IID_IDirectXFileData), core::ptr::addr_of_mut!(data) as *mut *mut core::ffi::c_void); hr }).1 < 0 {
                            let mut reference: *mut IDirectXFileDataReference = core::ptr::null_mut();

                            if IDirectXFileObject_QueryInterface(material_child, core::ptr::addr_of!(IID_IDirectXFileDataReference), core::ptr::addr_of_mut!(reference) as *mut *mut core::ffi::c_void) >= 0 {
                                hr = IDirectXFileDataReference_Resolve(reference, core::ptr::addr_of_mut!(data));
                                IDirectXFileDataReference_Release(reference);
                            }
                        }
                        IDirectXFileObject_Release(material_child);
                        if hr < 0 {
                            break 'end;
                        }

                        hr = IDirectXFileData_GetType(data, core::ptr::addr_of_mut!(guid));
                        if hr != (DXFILE_OK as HRESULT) {
                            break 'end;
                        }
                        if IsEqualGUID!(guid, core::ptr::addr_of!(TID_D3DRMTextureFilename)) == false {
                            WARN!("Not a texture filename\n");
                            break 'end;
                        }

                        size = 4;
                        hr = IDirectXFileData_GetData(data, core::ptr::null_mut(), core::ptr::addr_of_mut!(size), core::ptr::addr_of_mut!(filename) as *mut *mut core::ffi::c_void);
                        if hr >= 0 {
                            if load_texture_proc.is_some() {
                                let mut texture: *mut IDirect3DRMTexture = core::ptr::null_mut();

                                hr = load_texture_proc.unwrap_unchecked()(*filename, arg, core::ptr::addr_of_mut!(texture));
                                if hr >= 0 {
                                    hr = IDirect3DTexture_QueryInterface((texture).cast(), core::ptr::addr_of!(IID_IDirect3DRMTexture3), core::ptr::addr_of_mut!((*((*mesh_builder).materials as *mut mesh_material).offset(i as isize)).texture) as *mut *mut core::ffi::c_void);
                                    IDirect3DTexture_Release((texture).cast());
                                }
                            } else {
                                let mut file: HANDLE = core::ptr::null_mut();

                                /* If the texture file is not found, no texture is associated with the material */
                                file = CreateFileA(*filename, GENERIC_READ, FILE_SHARE_READ, core::ptr::null_mut(), OPEN_EXISTING, 0, core::ptr::null_mut());
                                if file != INVALID_HANDLE_VALUE {
                                    CloseHandle(file);
                                    hr = d3drm_texture_create(core::ptr::addr_of_mut!(texture_object), core::ptr::null_mut());
                                    if hr < 0 {
                                        IDirectXFileData_Release(data);
                                        break 'end;
                                    }
                                    (*((*mesh_builder).materials as *mut mesh_material).offset(i as isize)).texture = core::ptr::addr_of_mut!((*texture_object).IDirect3DRMTexture3_iface);
                                }
                            }
                        }
                        IDirectXFileData_Release(data);
                    } else if hr != DXFILEERR_NOMOREOBJECTS {
                        break 'end;
                    }
                    hr = S_OK;

                    IDirectXFileData_Release(data);
                    i = i.wrapping_add(1);
                }
                if hr == S_OK {
                    IDirectXFileObject_Release(child);
                    WARN!("Found more sub-objects than expected\n");
                } else if hr != DXFILEERR_NOMOREOBJECTS {
                    break 'end;
                }
                hr = S_OK;
            } else {
                /* Unknown GUID, ignoring... */
            }

            IDirectXFileData_Release(pData2);
            pData2 = core::ptr::null_mut();
        }

        if (*mesh_builder).nb_normals == 0 {
            /* Allocate normals, one per vertex */
            if d3drm_array_reserve(
                core::ptr::addr_of_mut!((*mesh_builder).normals) as *mut *mut core::ffi::c_void,
                core::ptr::addr_of_mut!((*mesh_builder).normals_size),
                (*mesh_builder).nb_vertices,
                core::mem::size_of::<D3DVECTOR>() as SIZE_T,
            ) == 0
            {
                break 'end;
            }
            memset(
                (*mesh_builder).normals as *mut core::ffi::c_void,
                0 as core::ffi::c_int,
                ((*mesh_builder).nb_vertices as usize).wrapping_mul(core::mem::size_of::<D3DVECTOR>()),
            );
        }

        i = 0;
        while i < (*mesh_builder).nb_faces {
            let mut j: DWORD = 0;
            let mut nb_face_indexes: DWORD = 0;
            let mut face_normal: D3DVECTOR = core::mem::zeroed();

            if (faces_vertex_idx_size as usize) < core::mem::size_of::<DWORD>() {
                WARN!("Not enough data to read number of indices of face %ld\n", i);
            }

            let fresh24 = faces_vertex_idx_ptr;
            faces_vertex_idx_ptr = faces_vertex_idx_ptr.offset(1);
            let fresh25 = faces_data_size;
            faces_data_size = faces_data_size.wrapping_add(1);
            *faces_data_ptr.offset(fresh25 as isize) = *fresh24;
            nb_face_indexes = *faces_data_ptr.offset(fresh25 as isize);
            faces_vertex_idx_size = faces_vertex_idx_size.wrapping_sub(1);

            if !faces_normal_idx_data.is_null() {
                let fresh27 = faces_normal_idx_ptr;
                faces_normal_idx_ptr = faces_normal_idx_ptr.offset(1);
                if *fresh27 != nb_face_indexes {
                    WARN!("Faces indices number mismatch\n");
                }
            }

            if (faces_vertex_idx_size as usize) < (nb_face_indexes as usize).wrapping_mul(core::mem::size_of::<DWORD>()) {
                WARN!("Not enough data to read all indices of face %ld\n", i);
            }

            if (*mesh_builder).nb_normals == 0 {
                /* Compute face normal */
                if nb_face_indexes > 2
                    && ((*faces_vertex_idx_ptr.offset(0 as isize)) as SIZE_T) < (*mesh_builder).nb_vertices
                    && ((*faces_vertex_idx_ptr.offset(1 as isize)) as SIZE_T) < (*mesh_builder).nb_vertices
                    && ((*faces_vertex_idx_ptr.offset(2 as isize)) as SIZE_T) < (*mesh_builder).nb_vertices
                {
                    let mut a: D3DVECTOR = core::mem::zeroed();
                    let mut b: D3DVECTOR = core::mem::zeroed();

                    D3DRMVectorSubtract(
                        core::ptr::addr_of_mut!(a),
                        (*mesh_builder).vertices.offset(*faces_vertex_idx_ptr.offset(2 as isize) as isize),
                        (*mesh_builder).vertices.offset(*faces_vertex_idx_ptr.offset(1 as isize) as isize),
                    );
                    D3DRMVectorSubtract(
                        core::ptr::addr_of_mut!(b),
                        (*mesh_builder).vertices.offset(*faces_vertex_idx_ptr.offset(0 as isize) as isize),
                        (*mesh_builder).vertices.offset(*faces_vertex_idx_ptr.offset(1 as isize) as isize),
                    );
                    D3DRMVectorCrossProduct(core::ptr::addr_of_mut!(face_normal), core::ptr::addr_of_mut!(a), core::ptr::addr_of_mut!(b));
                    D3DRMVectorNormalize(core::ptr::addr_of_mut!(face_normal));
                } else {
                    face_normal.__bindgen_anon_1.x = 0.0 as D3DVALUE;
                    face_normal.__bindgen_anon_2.y = 0.0 as D3DVALUE;
                    face_normal.__bindgen_anon_3.z = 0.0 as D3DVALUE;
                }
            }

            j = 0;
            while j < nb_face_indexes {
                /* Copy vertex index */
                let fresh28 = faces_data_size;
                faces_data_size = faces_data_size.wrapping_add(1);
                *faces_data_ptr.offset(fresh28 as isize) = *faces_vertex_idx_ptr;
                /* Copy normal index */
                if (*mesh_builder).nb_normals != 0 {
                    /* Read from x file */
                    let fresh29 = faces_normal_idx_ptr;
                    faces_normal_idx_ptr = faces_normal_idx_ptr.offset(1);
                    let fresh30 = faces_data_size;
                    faces_data_size = faces_data_size.wrapping_add(1);
                    *faces_data_ptr.offset(fresh30 as isize) = *fresh29;
                } else {
                    let mut vertex_idx: DWORD = *faces_vertex_idx_ptr;
                    if vertex_idx as SIZE_T >= (*mesh_builder).nb_vertices {
                        WARN!("Found vertex index %lu but only %Iu vertices available => use index 0\n", vertex_idx, (*mesh_builder).nb_vertices);
                        vertex_idx = 0;
                    }
                    let fresh31 = faces_data_size;
                    faces_data_size = faces_data_size.wrapping_add(1);
                    *faces_data_ptr.offset(fresh31 as isize) = vertex_idx;
                    /* Add face normal to vertex normal */
                    D3DRMVectorAdd(
                        (*mesh_builder).normals.offset(vertex_idx as isize),
                        (*mesh_builder).normals.offset(vertex_idx as isize),
                        core::ptr::addr_of_mut!(face_normal),
                    );
                }
                faces_vertex_idx_ptr = faces_vertex_idx_ptr.offset(1);
                j = j.wrapping_add(1);
            }
            faces_vertex_idx_size = faces_vertex_idx_size.wrapping_sub(nb_face_indexes);
            i = i.wrapping_add(1);
        }

        /* Last DWORD must be 0 */
        let fresh32 = faces_data_size;
        faces_data_size = faces_data_size.wrapping_add(1);
        *faces_data_ptr.offset(fresh32 as isize) = 0;

        /* Set size (in number of DWORD) of all faces data */
        (*mesh_builder).face_data_size = faces_data_size;

        if (*mesh_builder).nb_normals == 0 {
            /* Normalize all normals */
            i = 0;
            while (i as SIZE_T) < (*mesh_builder).nb_vertices {
                D3DRMVectorNormalize((*mesh_builder).normals.offset(i as isize));
                i = i.wrapping_add(1);
            }
            (*mesh_builder).nb_normals = (*mesh_builder).nb_vertices;
        }

        /* If there is no texture coordinates, generate default texture coordinates (0.0f, 0.0f) for each vertex */
        if (*mesh_builder).pCoords2d.is_null() {
            (*mesh_builder).nb_coords2d = (*mesh_builder).nb_vertices as DWORD;
            (*mesh_builder).pCoords2d = calloc(
                (*mesh_builder).nb_coords2d as usize,
                core::mem::size_of::<coords_2d>(),
            ) as _;
            i = 0;
            while i < (*mesh_builder).nb_coords2d {
                (*((*mesh_builder).pCoords2d as *mut coords_2d).offset(i as isize)).u = 0.0 as D3DVALUE;
                (*((*mesh_builder).pCoords2d as *mut coords_2d).offset(i as isize)).v = 0.0 as D3DVALUE;
                i = i.wrapping_add(1);
            }
        }

        ret = D3DRM_OK;
    }

    /* end: */
    free(faces_normal_idx_data as *mut core::ffi::c_void);
    free(faces_vertex_idx_data as *mut core::ffi::c_void);

    return ret;
}

unsafe extern "system" fn d3drm_mesh_builder3_Load(
    iface: *mut IDirect3DRMMeshBuilder3,
    filename: *mut ::core::ffi::c_void,
    name: *mut ::core::ffi::c_void,
    loadflags: D3DRMLOADOPTIONS,
    cb: D3DRMLOADTEXTURE3CALLBACK,
    arg: *mut ::core::ffi::c_void,
) -> HRESULT {
    let supported_flags: DWORD = (D3DRMLOAD_FROMFILE | D3DRMLOAD_FROMRESOURCE
        | D3DRMLOAD_FROMMEMORY | D3DRMLOAD_FROMSTREAM | D3DRMLOAD_FROMURL) as DWORD;
    let mesh_builder: *mut d3drm_mesh_builder = impl_from_IDirect3DRMMeshBuilder3(iface);
    let mut load_options: DXFILELOADOPTIONS =
        ((loadflags as DWORD) & supported_flags) as DXFILELOADOPTIONS;
    let mut dxfile: *mut IDirectXFile = core::ptr::null_mut();
    let mut enum_object: *mut IDirectXFileEnumObject = core::ptr::null_mut();
    let mut data: *mut IDirectXFileData = core::ptr::null_mut();
    let mut guid: *const GUID = core::ptr::null();
    let mut size: DWORD = 0;
    let mut header: *mut d3drm_file_header = core::ptr::null_mut();
    let mut hr: HRESULT;
    let mut ret: HRESULT = D3DRMERR_BADOBJECT;

    if (loadflags as DWORD) & !supported_flags != 0 {
        FIXME!(
            "Ignoring flags %#lx.\n",
            (loadflags as DWORD) & !supported_flags
        );
    }

    // Diverges from the C, which hands a NULL source to d3dxof, whose FROMMEMORY/FROMSTREAM
    // paths dereference it. Refused before the old mesh is discarded.
    if filename.is_null() {
        return D3DRMERR_BADVALUE;
    }

    clean_mesh_builder_data(mesh_builder);

    'end: {
        hr = DirectXFileCreate(addr_of_mut!(dxfile));
        if hr != (DXFILE_OK as HRESULT) {
            break 'end;
        }

        hr = IDirectXFile_RegisterTemplates(
            dxfile,
            addr_of_mut!(templates) as *mut ::core::ffi::c_char as LPVOID,
            strlen(addr_of_mut!(templates) as *mut ::core::ffi::c_char) as DWORD,
        );
        if hr != (DXFILE_OK as HRESULT) {
            break 'end;
        }

        hr = IDirectXFile_CreateEnumObject(
            dxfile,
            filename,
            load_options,
            addr_of_mut!(enum_object),
        );
        if hr != (DXFILE_OK as HRESULT) {
            WARN!("Failed to create object, load flags %#lx.\n", loadflags);
            break 'end;
        }

        hr = IDirectXFileEnumObject_GetNextDataObject(enum_object, addr_of_mut!(data));
        if hr != (DXFILE_OK as HRESULT) {
            break 'end;
        }

        hr = IDirectXFileData_GetType(data, addr_of_mut!(guid));
        if hr != (DXFILE_OK as HRESULT) {
            break 'end;
        }

        if IsEqualGUID!(guid, addr_of!(TID_DXFILEHeader)) == false {
            ret = D3DRMERR_BADFILE;
            break 'end;
        }

        hr = IDirectXFileData_GetData(
            data,
            core::ptr::null_mut(),
            addr_of_mut!(size),
            addr_of_mut!(header) as *mut *mut ::core::ffi::c_void,
        );
        if (hr != (DXFILE_OK as HRESULT))
            || (size as usize != core::mem::size_of::<d3drm_file_header>() as usize)
        {
            break 'end;
        }

        /* Version must be 1.0.x */
        if ((*header).major as ::core::ffi::c_int != 1)
            || ((*header).minor as ::core::ffi::c_int != 0)
        {
            ret = D3DRMERR_BADFILE;
            break 'end;
        }

        IDirectXFileData_Release(data);
        data = core::ptr::null_mut();

        hr = IDirectXFileEnumObject_GetNextDataObject(enum_object, addr_of_mut!(data));
        if hr != (DXFILE_OK as HRESULT) {
            ret = D3DRMERR_NOTFOUND;
            break 'end;
        }

        hr = IDirectXFileData_GetType(data, addr_of_mut!(guid));
        if hr != (DXFILE_OK as HRESULT) {
            break 'end;
        }

        if IsEqualGUID!(guid, addr_of!(TID_D3DRMMesh)) == false {
            ret = D3DRMERR_NOTFOUND;
            break 'end;
        }

        /* We don't care about the texture interface version since we rely on QueryInterface */
        hr = load_mesh_data(
            iface,
            data,
            core::mem::transmute::<D3DRMLOADTEXTURE3CALLBACK, D3DRMLOADTEXTURECALLBACK>(cb),
            arg,
        );
        if hr == S_OK {
            ret = D3DRM_OK;
        }
    }

    if !data.is_null() {
        IDirectXFileData_Release(data);
    }
    if !enum_object.is_null() {
        IDirectXFileEnumObject_Release(enum_object);
    }
    if !dxfile.is_null() {
        IDirectXFile_Release(dxfile);
    }

    if ret != D3DRM_OK {
        clean_mesh_builder_data(mesh_builder);
    }

    return ret;
}
unsafe extern "system" fn d3drm_mesh_builder3_Save(
    iface: *mut IDirect3DRMMeshBuilder3,
    filename: *const i8,
    format: D3DRMXOFFORMAT,
    flags: D3DRMSAVEOPTIONS,
) -> HRESULT {
    // FIXME("iface %p, filename %s, format %#x, flags %#lx stub!\n", iface, debugstr_a(filename), format, flags);
    E_NOTIMPL
}

unsafe extern "system" fn d3drm_mesh_builder3_Scale(
    iface: *mut IDirect3DRMMeshBuilder3,
    sx: D3DVALUE,
    sy: D3DVALUE,
    sz: D3DVALUE,
) -> HRESULT {
    let mut mesh_builder: *mut d3drm_mesh_builder = impl_from_IDirect3DRMMeshBuilder3(iface);
    let mut i: DWORD;

    i = 0;
    while (i as SIZE_T) < (*mesh_builder).nb_vertices {
        (*(*mesh_builder).vertices.add(i as usize)).__bindgen_anon_1.x *= sx;
        (*(*mesh_builder).vertices.add(i as usize)).__bindgen_anon_2.y *= sy;
        (*(*mesh_builder).vertices.add(i as usize)).__bindgen_anon_3.z *= sz;
        i = i.wrapping_add(1);
    }

    /* Normals are not affected by Scale */

    return D3DRM_OK;
}
unsafe extern "system" fn d3drm_mesh_builder3_Translate(
    iface: *mut IDirect3DRMMeshBuilder3,
    tx: D3DVALUE,
    ty: D3DVALUE,
    tz: D3DVALUE,
) -> HRESULT {
    // FIXME("iface %p, tx %.8e, ty %.8e, tz %.8e stub!\n", iface, tx, ty, tz);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_mesh_builder3_SetColorSource(
    iface: *mut IDirect3DRMMeshBuilder3,
    source: D3DRMCOLORSOURCE,
) -> HRESULT {
    // FIXME("iface %p, source %#x stub!\n", iface, source);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_mesh_builder3_GetBox(
    iface: *mut IDirect3DRMMeshBuilder3,
    r#box: *mut D3DRMBOX,
) -> HRESULT {
    // FIXME("iface %p, box %p stub!\n", iface, box);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_mesh_builder3_GenerateNormals(
    iface: *mut IDirect3DRMMeshBuilder3,
    crease: D3DVALUE,
    flags: DWORD,
) -> HRESULT {
    // FIXME("iface %p, crease %.8e, flags %#lx stub!\n", iface, crease, flags);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_mesh_builder3_GetColorSource(
    iface: *mut IDirect3DRMMeshBuilder3,
) -> D3DRMCOLORSOURCE {
    // FIXME("iface %p stub!\n", iface);
    (E_NOTIMPL) as u32
}
unsafe extern "system" fn d3drm_mesh_builder3_AddMesh(
    iface: *mut IDirect3DRMMeshBuilder3,
    mesh: *mut IDirect3DRMMesh,
) -> HRESULT {
    // FIXME("iface %p, mesh %p stub!\n", iface, mesh);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_mesh_builder3_AddMeshBuilder(
    iface: *mut IDirect3DRMMeshBuilder3,
    mesh_builder: *mut IDirect3DRMMeshBuilder3,
    flags: DWORD,
) -> HRESULT {
    // FIXME("iface %p, mesh_builder %p, flags %#lx stub!\n", iface, mesh_builder, flags);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_mesh_builder3_AddFrame(
    iface: *mut IDirect3DRMMeshBuilder3,
    frame: *mut IDirect3DRMFrame3,
) -> HRESULT {
    // FIXME("iface %p, frame %p stub!\n", iface, frame);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_mesh_builder3_AddFace(
    iface: *mut IDirect3DRMMeshBuilder3,
    face: *mut IDirect3DRMFace2,
) -> HRESULT {
    // FIXME("iface %p, face %p stub!\n", iface, face);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_mesh_builder3_AddFaces(
    iface: *mut IDirect3DRMMeshBuilder3,
    vertex_count: DWORD,
    vertices: *mut D3DVECTOR,
    normal_count: DWORD,
    normals: *mut D3DVECTOR,
    face_data: *mut DWORD,
    array: *mut *mut IDirect3DRMFaceArray,
) -> HRESULT {
    // FIXME("iface %p, vertex_count %lu, vertices %p, normal_count %lu, normals %p, face_data %p array %p stub!\n", iface, vertex_count, vertices, normal_count, normals, face_data, array);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_mesh_builder3_ReserveSpace(
    iface: *mut IDirect3DRMMeshBuilder3,
    vertex_count: DWORD,
    normal_count: DWORD,
    face_count: DWORD,
) -> HRESULT {
    // FIXME("iface %p, vertex_count %lu, normal_count %lu, face_count %lu stub!\n", iface, vertex_count, normal_count, face_count);
    E_NOTIMPL
}

unsafe extern "system" fn d3drm_mesh_builder3_SetColorRGB(
    iface: *mut IDirect3DRMMeshBuilder3,
    red: D3DVALUE,
    green: D3DVALUE,
    blue: D3DVALUE,
) -> HRESULT {
    let mesh_builder: *mut d3drm_mesh_builder = impl_from_IDirect3DRMMeshBuilder3(iface);

    d3drm_set_color(core::ptr::addr_of_mut!((*mesh_builder).color), red, green, blue, 1.0f32);

    return D3DRM_OK;
}

unsafe extern "system" fn d3drm_mesh_builder3_SetColor(iface: *mut IDirect3DRMMeshBuilder3, color: D3DCOLOR) -> HRESULT {
    let mesh_builder: *mut d3drm_mesh_builder = impl_from_IDirect3DRMMeshBuilder3(iface);

    (*mesh_builder).color = color;

    return D3DRM_OK;
}

unsafe extern "system" fn d3drm_mesh_builder3_SetTexture(iface: *mut IDirect3DRMMeshBuilder3, texture: *mut IDirect3DRMTexture3) -> HRESULT {
    let mut mesh_builder: *mut d3drm_mesh_builder = impl_from_IDirect3DRMMeshBuilder3(iface);

    if !texture.is_null() {
        IDirect3DRMTexture3_AddRef(texture);
    }
    if !(*mesh_builder).texture.is_null() {
        IDirect3DRMTexture3_Release((*mesh_builder).texture);
    }
    (*mesh_builder).texture = texture;

    return D3DRM_OK;
}
unsafe extern "system" fn d3drm_mesh_builder3_SetMaterial(
    iface: *mut IDirect3DRMMeshBuilder3,
    material: *mut IDirect3DRMMaterial2,
) -> HRESULT {
    let mesh_builder: *mut d3drm_mesh_builder = impl_from_IDirect3DRMMeshBuilder3(iface);

    WINE_TRACE!("iface %p, material %p.\n", iface, material);
    if !material.is_null() {
        IDirect3DRMTexture2_AddRef((material).cast());
    }
    if !(*mesh_builder).material.is_null() {
        IDirect3DRMTexture2_Release(((*mesh_builder).material).cast());
    }
    (*mesh_builder).material = material;

    return D3DRM_OK;
}
unsafe extern "system" fn d3drm_mesh_builder3_SetTextureTopology(
    iface: *mut IDirect3DRMMeshBuilder3,
    wrap_u: BOOL,
    wrap_v: BOOL,
) -> HRESULT {
    // FIXME("iface %p, wrap_u %#x, wrap_v %#x stub!\n", iface, wrap_u, wrap_v);
    E_NOTIMPL
}

unsafe extern "system" fn d3drm_mesh_builder3_SetQuality(
    iface: *mut IDirect3DRMMeshBuilder3,
    quality: D3DRMRENDERQUALITY,
) -> HRESULT {
    let mut mesh_builder: *mut d3drm_mesh_builder = impl_from_IDirect3DRMMeshBuilder3(iface);
    WINE_TRACE!("iface %p, quality %#lx\n", iface, quality);
    (*mesh_builder).quality = quality;
    return S_OK;
}
unsafe extern "system" fn d3drm_mesh_builder3_SetPerspective(
    iface: *mut IDirect3DRMMeshBuilder3,
    enable: BOOL,
) -> HRESULT {
    // FIXME("iface %p, enable %#x stub!\n", iface, enable);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_mesh_builder3_SetVertex(
    iface: *mut IDirect3DRMMeshBuilder3,
    index: DWORD,
    x: D3DVALUE,
    y: D3DVALUE,
    z: D3DVALUE,
) -> HRESULT {
    // FIXME("iface %p, index %lu, x %.8e, y %.8e, z %.8e stub!\n", iface, index, x, y, z);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_mesh_builder3_SetNormal(
    iface: *mut IDirect3DRMMeshBuilder3,
    index: DWORD,
    x: D3DVALUE,
    y: D3DVALUE,
    z: D3DVALUE,
) -> HRESULT {
    // FIXME("iface %p, index %lu, x %.8e, y %.8e, z %.8e stub!\n", iface, index, x, y, z);
    E_NOTIMPL
}

unsafe extern "system" fn d3drm_mesh_builder3_SetTextureCoordinates(
    iface: *mut IDirect3DRMMeshBuilder3,
    index: DWORD,
    u: D3DVALUE,
    v: D3DVALUE,
) -> HRESULT {
    let mesh_builder: *mut d3drm_mesh_builder = impl_from_IDirect3DRMMeshBuilder3(iface);

    TRACE!("iface %p, index %lu, u %.8e, v %.8e.\n", iface, index, u as core::ffi::c_double, v as core::ffi::c_double);

    if index >= (*mesh_builder).nb_coords2d {
        return D3DRMERR_BADVALUE;
    }
    (*((*mesh_builder).pCoords2d as *mut coords_2d).offset(index as isize)).u = u;
    (*((*mesh_builder).pCoords2d as *mut coords_2d).offset(index as isize)).v = v;

    return D3DRM_OK;
}
unsafe extern "system" fn d3drm_mesh_builder3_SetVertexColor(
    iface: *mut IDirect3DRMMeshBuilder3,
    index: DWORD,
    color: D3DCOLOR,
) -> HRESULT {
    // FIXME("iface %p, index %lu, color 0x%08lx stub!\n", iface, index, color);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_mesh_builder3_SetVertexColorRGB(
    iface: *mut IDirect3DRMMeshBuilder3,
    index: DWORD,
    red: D3DVALUE,
    green: D3DVALUE,
    blue: D3DVALUE,
) -> HRESULT {
    // FIXME("iface %p, index %lu, red %.8e, green %.8e, blue %.8e stub!\n", iface, index, red, green, blue);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_mesh_builder3_GetFaces(
    iface: *mut IDirect3DRMMeshBuilder3,
    array: *mut *mut IDirect3DRMFaceArray,
) -> HRESULT {
    // FIXME("iface %p, array %p stub!\n", iface, array);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_mesh_builder3_GetGeometry(
    iface: *mut IDirect3DRMMeshBuilder3,
    vertex_count: *mut DWORD,
    vertices: *mut D3DVECTOR,
    normal_count: *mut DWORD,
    normals: *mut D3DVECTOR,
    face_data_size: *mut DWORD,
    face_data: *mut DWORD,
) -> HRESULT {
    // FIXME("iface %p, vertex_count %p, vertices %p, normal_count %p, normals %p, face_data_size %p, face_data %p stub!\n", iface, vertex_count, vertices, normal_count, normals, face_data_size, face_data);
    E_NOTIMPL
}

unsafe extern "system" fn d3drm_mesh_builder3_GetTextureCoordinates(
    iface: *mut IDirect3DRMMeshBuilder3,
    index: DWORD,
    u: *mut D3DVALUE,
    v: *mut D3DVALUE,
) -> HRESULT {
    let mesh_builder: *mut d3drm_mesh_builder = impl_from_IDirect3DRMMeshBuilder3(iface);

    TRACE!("iface %p, index %lu, u %p, v %p.\n", iface, index, u, v);

    // Diverges from the C, which stores through `u` and `v` unchecked.
    if index >= (*mesh_builder).nb_coords2d || u.is_null() || v.is_null() {
        return D3DRMERR_BADVALUE;
    }
    *u = (*((*mesh_builder).pCoords2d as *mut coords_2d).add(index as usize)).u;
    *v = (*((*mesh_builder).pCoords2d as *mut coords_2d).add(index as usize)).v;

    return D3DRM_OK;
}

unsafe extern "system" fn d3drm_mesh_builder3_AddVertex(
    iface: *mut IDirect3DRMMeshBuilder3,
    x: D3DVALUE,
    y: D3DVALUE,
    z: D3DVALUE,
) -> i32 {
    let mut mesh_builder: *mut d3drm_mesh_builder = impl_from_IDirect3DRMMeshBuilder3(iface);

    TRACE!(
        "iface %p, x %.8e, y %.8e, z %.8e.\n",
        iface,
        x as f64,
        y as f64,
        z as f64
    );

    if d3drm_array_reserve(
        core::ptr::addr_of_mut!((*mesh_builder).vertices) as *mut *mut core::ffi::c_void,
        core::ptr::addr_of_mut!((*mesh_builder).vertices_size),
        (*mesh_builder).nb_vertices + 1,
        core::mem::size_of::<D3DVECTOR>() as SIZE_T,
    ) == 0
    {
        return 0;
    }

    (*(*mesh_builder).vertices.offset((*mesh_builder).nb_vertices as isize)).__bindgen_anon_1.x = x;
    (*(*mesh_builder).vertices.offset((*mesh_builder).nb_vertices as isize)).__bindgen_anon_2.y = y;
    (*(*mesh_builder).vertices.offset((*mesh_builder).nb_vertices as isize)).__bindgen_anon_3.z = z;

    let fresh20 = (*mesh_builder).nb_vertices;
    (*mesh_builder).nb_vertices = (*mesh_builder).nb_vertices.wrapping_add(1);
    return fresh20 as i32;
}

unsafe extern "system" fn d3drm_mesh_builder3_AddNormal(
    mut iface: *mut IDirect3DRMMeshBuilder3,
    mut x: D3DVALUE,
    mut y: D3DVALUE,
    mut z: D3DVALUE,
) -> ::core::ffi::c_int {
    let mut mesh_builder: *mut d3drm_mesh_builder = impl_from_IDirect3DRMMeshBuilder3(iface);

    TRACE!(
        "iface %p, x %.8e, y %.8e, z %.8e.\n",
        iface,
        x as core::ffi::c_double,
        y as core::ffi::c_double,
        z as core::ffi::c_double
    );

    if d3drm_array_reserve(
        &raw mut (*mesh_builder).normals as *mut *mut ::core::ffi::c_void,
        &raw mut (*mesh_builder).normals_size,
        (*mesh_builder)
            .nb_normals
            .wrapping_add(1 as SIZE_T),
        ::core::mem::size_of::<D3DVECTOR>() as SIZE_T,
    ) == 0
    {
        return 0;
    }

    (*(*mesh_builder)
        .normals
        .offset((*mesh_builder).nb_normals as isize))

    .__bindgen_anon_1.x = x;
    (*(*mesh_builder)
        .normals
        .offset((*mesh_builder).nb_normals as isize))

    .__bindgen_anon_2.y = y;
    (*(*mesh_builder)
        .normals
        .offset((*mesh_builder).nb_normals as isize))

    .__bindgen_anon_3.z = z;

    let fresh19 = (*mesh_builder).nb_normals;
    (*mesh_builder).nb_normals = (*mesh_builder).nb_normals.wrapping_add(1);
    return fresh19 as ::core::ffi::c_int;
}

unsafe extern "system" fn d3drm_mesh_builder3_CreateFace(iface: *mut IDirect3DRMMeshBuilder3, face: *mut *mut IDirect3DRMFace2) -> HRESULT {
    let mut object: *mut d3drm_face = core::ptr::null_mut();
    let mut hr: HRESULT;

    if {
        hr = d3drm_face_create(core::ptr::addr_of_mut!(object));
        hr
    } < 0
    {
        return hr;
    }

    *face = core::ptr::addr_of_mut!((*object).IDirect3DRMFace2_iface);

    return S_OK;
}

unsafe extern "system" fn d3drm_mesh_builder3_GetQuality(
    mut iface: *mut IDirect3DRMMeshBuilder3,
) -> D3DRMRENDERQUALITY {
    let mut mesh_builder: *mut d3drm_mesh_builder = impl_from_IDirect3DRMMeshBuilder3(iface);
    WINE_TRACE!("iface %p\n", iface);
    return (*mesh_builder).quality;
}
unsafe extern "system" fn d3drm_mesh_builder3_GetPerspective(
    iface: *mut IDirect3DRMMeshBuilder3,
) -> BOOL {
    // FIXME("iface %p stub!\n", iface);
    (FALSE as i32)
}
unsafe extern "system" fn d3drm_mesh_builder3_GetFaceCount(
    mut iface: *mut IDirect3DRMMeshBuilder3,
) -> core::ffi::c_int {
    let mut mesh_builder: *mut d3drm_mesh_builder = impl_from_IDirect3DRMMeshBuilder3(iface);
    WINE_TRACE!("iface %p.\n", iface);
    return (*mesh_builder).nb_faces as core::ffi::c_int;
}

unsafe extern "system" fn d3drm_mesh_builder3_GetVertexCount(iface: *mut IDirect3DRMMeshBuilder3) -> core::ffi::c_int {
    let mut mesh_builder: *mut d3drm_mesh_builder = impl_from_IDirect3DRMMeshBuilder3(iface);

    return (*mesh_builder).nb_vertices as core::ffi::c_int;
}
unsafe extern "system" fn d3drm_mesh_builder3_GetVertexColor(
    iface: *mut IDirect3DRMMeshBuilder3,
    index: DWORD,
) -> D3DCOLOR {
    // FIXME("iface %p, index %lu stub!\n", iface, index);
    0
}

unsafe extern "system" fn d3drm_mesh_builder3_CreateMesh(iface: *mut IDirect3DRMMeshBuilder3, mesh: *mut *mut IDirect3DRMMesh) -> HRESULT {
    let mesh_builder: *mut d3drm_mesh_builder = impl_from_IDirect3DRMMeshBuilder3(iface);
    let mut hr: HRESULT = 0;
    let mut group: D3DRMGROUPINDEX = 0;

    if mesh.is_null() {
        return E_POINTER;
    }

    hr = IDirect3DRM_CreateMesh((*mesh_builder).d3drm, mesh);
    if hr < 0 {
        return hr;
    }

    /* If there is mesh data, create a group and put data inside */
    if (*mesh_builder).nb_vertices != 0 {
        let mut i: DWORD = 0;
        let mut j: DWORD = 0;
        let mut k: ::core::ffi::c_int = 0;
        let mut vertices: *mut D3DRMVERTEX = ::core::ptr::null_mut();

        vertices = calloc(
            (*mesh_builder).nb_vertices as usize,
            ::core::mem::size_of::<D3DRMVERTEX>(),
        ) as *mut D3DRMVERTEX;
        if vertices.is_null() {
            IDirect3DRMMesh_Release(*mesh);
            return E_OUTOFMEMORY;
        }
        i = 0 as DWORD;
        while (i as SIZE_T) < (*mesh_builder).nb_vertices {
            (*vertices.offset(i as isize)).position = *(*mesh_builder).vertices.offset(i as isize);
            i = i.wrapping_add(1);
        }
        hr = IDirect3DRMMesh_SetVertices(
            *mesh,
            0,
            0,
            ((*mesh_builder).nb_vertices) as u32,
            vertices,
        );
        free(vertices as *mut ::core::ffi::c_void);

        /* Groups are in reverse order compared to materials list in X file */
        k = (*mesh_builder).nb_materials.wrapping_sub(1 as DWORD) as ::core::ffi::c_int;
        while k >= 0 {
            let mut face_data: *mut ::core::ffi::c_uint = ::core::ptr::null_mut();
            let mut out_ptr: *mut ::core::ffi::c_uint = ::core::ptr::null_mut();
            let mut in_ptr: *mut DWORD = (*mesh_builder).pFaceData as *mut DWORD;
            let mut vertex_per_face: ULONG = 0;
            let mut used_vertices: *mut BOOL = ::core::ptr::null_mut();
            let mut nb_vertices: ::core::ffi::c_uint = 0;
            let mut nb_faces: ::core::ffi::c_uint = 0;

            used_vertices = calloc(
                (*mesh_builder).face_data_size as usize,
                ::core::mem::size_of::<BOOL>(),
            ) as *mut BOOL;
            if used_vertices.is_null() {
                IDirect3DRMMesh_Release(*mesh);
                return E_OUTOFMEMORY;
            }

            face_data = calloc(
                (*mesh_builder).face_data_size as usize,
                ::core::mem::size_of::<::core::ffi::c_uint>(),
            ) as *mut ::core::ffi::c_uint;
            if face_data.is_null() {
                free(used_vertices as *mut ::core::ffi::c_void);
                IDirect3DRMMesh_Release(*mesh);
                return E_OUTOFMEMORY;
            }
            out_ptr = face_data;

            /* If all faces have the same number of vertex, set vertex_per_face */
            i = 0 as DWORD;
            while i < (*mesh_builder).nb_faces {
                /* Process only faces belonging to the group */
                if *(*mesh_builder).material_indices.offset(i as isize) == k as DWORD {
                    if vertex_per_face != 0 && vertex_per_face != *in_ptr as ULONG {
                        break;
                    }
                    vertex_per_face = *in_ptr as ULONG;
                }
                in_ptr = in_ptr.offset(
                    (1 as DWORD)
                        .wrapping_add((*in_ptr).wrapping_mul(2 as DWORD))
                        as isize,
                );
                i = i.wrapping_add(1);
            }
            if i != (*mesh_builder).nb_faces {
                vertex_per_face = 0;
            }

            /* Put only vertex indices */
            in_ptr = (*mesh_builder).pFaceData as *mut DWORD;
            i = 0 as DWORD;
            while i < (*mesh_builder).nb_faces {
                let nb_indices: DWORD = *in_ptr;
                in_ptr = in_ptr.offset(1);

                /* Skip faces not belonging to the group */
                if *(*mesh_builder).material_indices.offset(i as isize) != k as DWORD {
                    in_ptr = in_ptr.offset((2 as DWORD).wrapping_mul(nb_indices) as isize);
                } else {
                    /* Don't put nb indices when vertex_per_face is set */
                    if vertex_per_face != 0 {
                        *out_ptr = nb_indices as ::core::ffi::c_uint;
                        out_ptr = out_ptr.offset(1);
                    }

                    j = 0 as DWORD;
                    while j < nb_indices {
                        *out_ptr = *in_ptr as ::core::ffi::c_uint;
                        in_ptr = in_ptr.offset(1);
                        *used_vertices.offset(*out_ptr as isize) = TRUE as BOOL;
                        out_ptr = out_ptr.offset(1);
                        /* Skip normal index */
                        in_ptr = in_ptr.offset(1);
                        j = j.wrapping_add(1);
                    }

                    nb_faces = nb_faces.wrapping_add(1);
                }
                i = i.wrapping_add(1);
            }

            i = 0 as DWORD;
            while (i as SIZE_T) < (*mesh_builder).nb_vertices {
                if *used_vertices.offset(i as isize) != 0 {
                    nb_vertices = nb_vertices.wrapping_add(1);
                }
                i = i.wrapping_add(1);
            }

            hr = IDirect3DRMMesh_AddGroup(
                *mesh,
                nb_vertices,
                nb_faces,
                vertex_per_face as ::core::ffi::c_uint,
                face_data,
                ::core::ptr::addr_of_mut!(group),
            );
            free(used_vertices as *mut ::core::ffi::c_void);
            free(face_data as *mut ::core::ffi::c_void);
            if hr >= 0 {
                hr = IDirect3DRMMesh_SetGroupColor(
                    *mesh,
                    group,
                    (*((*mesh_builder).materials as *mut mesh_material).offset(k as isize)).color,
                );
            }
            if hr >= 0 {
                hr = IDirect3DRMMesh_SetGroupMaterial(
                    *mesh,
                    group,
                    (*((*mesh_builder).materials as *mut mesh_material).offset(k as isize)).material as *mut IDirect3DRMMaterial,
                );
            }
            if hr >= 0 && !(*((*mesh_builder).materials as *mut mesh_material).offset(k as isize)).texture.is_null() {
                let mut texture: *mut IDirect3DRMTexture = ::core::ptr::null_mut();

                IDirect3DRMTexture3_QueryInterface(
                    (*((*mesh_builder).materials as *mut mesh_material).offset(k as isize)).texture,
                    ::core::ptr::addr_of!(IID_IDirect3DRMTexture),
                    ::core::ptr::addr_of_mut!(texture) as *mut *mut ::core::ffi::c_void,
                );
                hr = IDirect3DRMMesh_SetGroupTexture(*mesh, group, texture);
                IDirect3DRMTexture_Release(texture);
            }
            if hr < 0 {
                IDirect3DRMMesh_Release(*mesh);
                return hr;
            }
            k -= 1;
        }
    }

    return D3DRM_OK;
}
unsafe extern "system" fn d3drm_mesh_builder3_GetFace(
    iface: *mut IDirect3DRMMeshBuilder3,
    index: DWORD,
    face: *mut *mut IDirect3DRMFace2,
) -> HRESULT {
    // FIXME("iface %p, index %lu, face %p stub!\n", iface, index, face);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_mesh_builder3_GetVertex(
    iface: *mut IDirect3DRMMeshBuilder3,
    index: DWORD,
    vector: *mut D3DVECTOR,
) -> HRESULT {
    // FIXME("iface %p, index %lu, vector %p stub!\n", iface, index, vector);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_mesh_builder3_GetNormal(
    iface: *mut IDirect3DRMMeshBuilder3,
    index: DWORD,
    vector: *mut D3DVECTOR,
) -> HRESULT {
    // FIXME("iface %p, index %lu, vector %p stub!\n", iface, index, vector);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_mesh_builder3_DeleteVertices(
    iface: *mut IDirect3DRMMeshBuilder3,
    start_idx: DWORD,
    count: DWORD,
) -> HRESULT {
    // FIXME("iface %p, start_idx %lu, count %lu stub!\n", iface, start_idx, count);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_mesh_builder3_DeleteNormals(
    iface: *mut IDirect3DRMMeshBuilder3,
    start_idx: DWORD,
    count: DWORD,
) -> HRESULT {
    // FIXME("iface %p, start_idx %lu, count %lu stub!\n", iface, start_idx, count);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_mesh_builder3_DeleteFace(
    iface: *mut IDirect3DRMMeshBuilder3,
    face: *mut IDirect3DRMFace2,
) -> HRESULT {
    // FIXME("iface %p, face %p stub!\n", iface, face);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_mesh_builder3_Empty(
    iface: *mut IDirect3DRMMeshBuilder3,
    flags: DWORD,
) -> HRESULT {
    // FIXME("iface %p, flags %#lx stub!\n", iface, flags);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_mesh_builder3_Optimize(
    iface: *mut IDirect3DRMMeshBuilder3,
    flags: DWORD,
) -> HRESULT {
    // FIXME("iface %p, flags %#lx stub!\n", iface, flags);
    S_OK
}
unsafe extern "system" fn d3drm_mesh_builder3_AddFacesIndexed(
    iface: *mut IDirect3DRMMeshBuilder3,
    flags: DWORD,
    indices: *mut DWORD,
    start_idx: *mut DWORD,
    count: *mut DWORD,
) -> HRESULT {
    // FIXME("iface %p, flags %#lx, indices %p, start_idx %p, count %p stub!\n", iface, flags, indices, start_idx, count);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_mesh_builder3_CreateSubMesh(
    iface: *mut IDirect3DRMMeshBuilder3,
    mesh: *mut *mut IUnknown,
) -> HRESULT {
    // FIXME("iface %p, mesh %p stub!\n", iface, mesh);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_mesh_builder3_GetParentMesh(
    iface: *mut IDirect3DRMMeshBuilder3,
    flags: DWORD,
    parent: *mut *mut IUnknown,
) -> HRESULT {
    // FIXME("iface %p, flags %#lx, parent %p stub!\n", iface, flags, parent);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_mesh_builder3_GetSubMeshes(
    iface: *mut IDirect3DRMMeshBuilder3,
    count: *mut DWORD,
    meshes: *mut *mut IUnknown,
) -> HRESULT {
    // FIXME("iface %p, count %p, meshes %p stub!\n", iface, count, meshes);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_mesh_builder3_DeleteSubMesh(
    iface: *mut IDirect3DRMMeshBuilder3,
    mesh: *mut IUnknown,
) -> HRESULT {
    // FIXME("iface %p, mesh %p stub!\n", iface, mesh);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_mesh_builder3_Enable(
    iface: *mut IDirect3DRMMeshBuilder3,
    index: DWORD,
) -> HRESULT {
    // FIXME("iface %p, index %lu stub!\n", iface, index);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_mesh_builder3_GetEnable(
    iface: *mut IDirect3DRMMeshBuilder3,
    indices: *mut DWORD,
) -> HRESULT {
    // FIXME("iface %p, indices %p stub!\n", iface, indices);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_mesh_builder3_AddTriangles(
    iface: *mut IDirect3DRMMeshBuilder3,
    flags: DWORD,
    format: DWORD,
    vertex_count: DWORD,
    data: *mut core::ffi::c_void,
) -> HRESULT {
    // FIXME("iface %p, flags %#lx, format %#lx, vertex_count %lu, data %p stub!\n", iface, flags, format, vertex_count, data);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_mesh_builder3_SetVertices(
    iface: *mut IDirect3DRMMeshBuilder3,
    start_idx: DWORD,
    count: DWORD,
    vector: *mut D3DVECTOR,
) -> HRESULT {
    // FIXME("iface %p, start_idx %lu, count %lu, vector %p stub!\n", iface, start_idx, count, vector);
    E_NOTIMPL
}

unsafe extern "system" fn d3drm_mesh_builder3_GetVertices(
    iface: *mut IDirect3DRMMeshBuilder3,
    start_idx: DWORD,
    vertex_count: *mut DWORD,
    vertices: *mut D3DVECTOR,
) -> HRESULT {
    let mesh_builder: *mut d3drm_mesh_builder = impl_from_IDirect3DRMMeshBuilder3(iface);
    let count: DWORD = ((*mesh_builder).nb_vertices.wrapping_sub((start_idx) as _)) as DWORD;
    WINE_TRACE!("iface %p, start_idx %lu, vertex_count %p, vertices %p.\n", iface, start_idx, vertex_count, vertices);
    if !vertex_count.is_null() {
        *vertex_count = count;
    }
    if !vertices.is_null() && (*mesh_builder).nb_vertices != 0 {
        memcpy(
            vertices as *mut ::core::ffi::c_void,
            (*mesh_builder).vertices.offset(start_idx as isize) as *const ::core::ffi::c_void,
            (count as usize).wrapping_mul(::core::mem::size_of::<D3DVECTOR>()),
        );
    }
    return D3DRM_OK;
}
unsafe extern "system" fn d3drm_mesh_builder3_SetNormals(
    iface: *mut IDirect3DRMMeshBuilder3,
    start_idx: DWORD,
    count: DWORD,
    vector: *mut D3DVECTOR,
) -> HRESULT {
    // FIXME("iface %p, start_idx %lu, count %lu, vector %p stub!\n", iface, start_idx, count, vector);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_mesh_builder3_GetNormals(
    iface: *mut IDirect3DRMMeshBuilder3,
    start_idx: DWORD,
    normal_count: *mut DWORD,
    normals: *mut D3DVECTOR,
) -> HRESULT {
    let mesh_builder: *mut d3drm_mesh_builder = impl_from_IDirect3DRMMeshBuilder3(iface);
    let count: DWORD = ((*mesh_builder).nb_normals.wrapping_sub((start_idx) as _)) as DWORD;

    if !normal_count.is_null() {
        *normal_count = count;
    }
    if !normals.is_null() && (*mesh_builder).nb_normals != 0 {
        memcpy(
            normals as *mut core::ffi::c_void,
            (*mesh_builder).normals.offset(start_idx as isize) as *const core::ffi::c_void,
            (count as usize).wrapping_mul(core::mem::size_of::<D3DVECTOR>()),
        );
    }

    return D3DRM_OK;
}
unsafe extern "system" fn d3drm_mesh_builder3_GetNormalCount(iface: *mut IDirect3DRMMeshBuilder3) -> core::ffi::c_int {
    let mut mesh_builder: *mut d3drm_mesh_builder = impl_from_IDirect3DRMMeshBuilder3(iface);

    return (*mesh_builder).nb_normals as core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn d3drm_mesh_builder_create(
    mesh_builder: *mut *mut d3drm_mesh_builder,
    d3drm: *mut IDirect3DRM,
) -> HRESULT {
    static CLASSNAME: [u8; 8] = *b"Builder\0";
    let mut object: *mut d3drm_mesh_builder = core::ptr::null_mut();

    object = calloc(1 as size_t, core::mem::size_of::<d3drm_mesh_builder>() as size_t) as *mut d3drm_mesh_builder;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).IDirect3DRMMeshBuilder2_iface.lpVtbl =
        core::ptr::addr_of!(d3drm_mesh_builder2_vtbl) as *const IDirect3DRMMeshBuilder2Vtbl;
    (*object).IDirect3DRMMeshBuilder3_iface.lpVtbl =
        core::ptr::addr_of!(d3drm_mesh_builder3_vtbl) as *const IDirect3DRMMeshBuilder3Vtbl;
    (*object).ref_ = 1 as LONG;
    (*object).d3drm = d3drm;
    (*object).quality = D3DRMRENDER_GOURAUD as D3DRMRENDERQUALITY;
    IDirect3DRM_AddRef((*object).d3drm);

    d3drm_object_init(
        core::ptr::addr_of_mut!((*object).obj),
        CLASSNAME.as_ptr() as *const core::ffi::c_char,
    );

    *mesh_builder = object;

    return S_OK;
}

unsafe extern "system" fn d3drm_mesh_QueryInterface(iface: *mut IDirect3DRMMesh, riid: *const GUID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDirect3DRMMesh)) != false
            || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDirect3DRMVisual)) != false
            || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDirect3DRMObject)) != false
            || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown)) != false
    {
        IDirect3DRMMesh_AddRef(iface);
        *out = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!("%s not implemented, returning E_NOINTERFACE.\n", debugstr_guid(riid));

    *out = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn d3drm_mesh_AddRef(iface: *mut IDirect3DRMMesh) -> ULONG {
    let mesh: *mut d3drm_mesh = impl_from_IDirect3DRMMesh(iface);
    let refcount: ULONG = InterlockedIncrement(
        core::ptr::addr_of_mut!((*mesh).ref_) as *mut ::core::ffi::c_long,
    ) as ULONG;
    WINE_TRACE!("%p increasing refcount to %lu.\n", iface, refcount);
    return refcount;
}

unsafe extern "system" fn d3drm_mesh_Release(iface: *mut IDirect3DRMMesh) -> ULONG {
    let mesh: *mut d3drm_mesh = impl_from_IDirect3DRMMesh(iface);
    let refcount: ULONG = InterlockedDecrement(&raw mut (*mesh).ref_ as *mut c_long) as ULONG;

    if refcount == 0 {
        let mut i: DWORD;

        d3drm_object_cleanup(iface as *mut IDirect3DRMObject, &raw mut (*mesh).obj);
        IDirect3DRM_Release((*mesh).d3drm);
        i = 0;
        while (i as SIZE_T) < (*mesh).nb_groups {
            free((*(*mesh).groups.offset(i as isize)).vertices as *mut c_void);
            free((*(*mesh).groups.offset(i as isize)).face_data as *mut c_void);
            if !(*(*mesh).groups.offset(i as isize)).material.is_null() {
                IDirect3DRMMaterial2_Release((*(*mesh).groups.offset(i as isize)).material);
            }
            if !(*(*mesh).groups.offset(i as isize)).texture.is_null() {
                IDirect3DRMTexture3_Release((*(*mesh).groups.offset(i as isize)).texture);
            }
            i = i.wrapping_add(1);
        }
        free((*mesh).groups as *mut c_void);
        free(mesh as *mut c_void);
    }

    return refcount;
}
unsafe extern "system" fn d3drm_mesh_Clone(
    iface: *mut IDirect3DRMMesh,
    outer: *mut IUnknown,
    iid: REFIID,
    out: *mut *mut core::ffi::c_void,
) -> HRESULT {
    // FIXME("iface %p, outer %p, iid %s, out %p stub!\n", iface, outer, debugstr_guid(iid), out);
    E_NOTIMPL
}

unsafe extern "system" fn d3drm_mesh_AddDestroyCallback(iface: *mut IDirect3DRMMesh, cb: D3DRMOBJECTCALLBACK, ctx: *mut core::ffi::c_void) -> HRESULT {
    let mesh: *mut d3drm_mesh = impl_from_IDirect3DRMMesh(iface);
    TRACE!("iface %p, cb %p, ctx %p.\n", iface, cb, ctx);
    return d3drm_object_add_destroy_callback(core::ptr::addr_of_mut!((*mesh).obj), cb, ctx);
}

unsafe extern "system" fn d3drm_mesh_DeleteDestroyCallback(
    iface: *mut IDirect3DRMMesh,
    cb: D3DRMOBJECTCALLBACK,
    ctx: *mut core::ffi::c_void,
) -> HRESULT {
    let mesh: *mut d3drm_mesh = impl_from_IDirect3DRMMesh(iface);

    return d3drm_object_delete_destroy_callback(core::ptr::addr_of_mut!((*mesh).obj), cb, ctx);
}

unsafe extern "system" fn d3drm_mesh_SetAppData(iface: *mut IDirect3DRMMesh, data: DWORD) -> HRESULT {
    let mesh: *mut d3drm_mesh = impl_from_IDirect3DRMMesh(iface);
    TRACE!("iface %p, data %#lx.\n", iface, data);
    (*mesh).obj.appdata = data;
    return D3DRM_OK;
}

unsafe extern "system" fn d3drm_mesh_GetAppData(iface: *mut IDirect3DRMMesh) -> DWORD {
    let mesh: *mut d3drm_mesh = impl_from_IDirect3DRMMesh(iface);
    WINE_TRACE!("iface %p.\n", iface);
    return (*mesh).obj.appdata;
}

unsafe extern "system" fn d3drm_mesh_SetName(iface: *mut IDirect3DRMMesh, name: *const i8) -> HRESULT {
    let mut mesh: *mut d3drm_mesh = impl_from_IDirect3DRMMesh(iface);

    return d3drm_object_set_name(core::ptr::addr_of_mut!((*mesh).obj), name);
}
unsafe extern "system" fn d3drm_mesh_GetName(iface: *mut IDirect3DRMMesh, size: *mut DWORD, name: *mut ::core::ffi::c_char) -> HRESULT {
    let mut mesh: *mut d3drm_mesh = impl_from_IDirect3DRMMesh(iface);

    return d3drm_object_get_name(core::ptr::addr_of_mut!((*mesh).obj), size, name);
}

unsafe extern "system" fn d3drm_mesh_GetClassName(iface: *mut IDirect3DRMMesh, size: *mut DWORD, name: *mut ::core::ffi::c_char) -> HRESULT {
    let mut mesh: *mut d3drm_mesh = impl_from_IDirect3DRMMesh(iface);
    WINE_TRACE!("iface %p, size %p, name %p.\n", iface, size, name);
    return d3drm_object_get_class_name(core::ptr::addr_of_mut!((*mesh).obj), size, name);
}
unsafe extern "system" fn d3drm_mesh_Scale(
    iface: *mut IDirect3DRMMesh,
    sx: D3DVALUE,
    sy: D3DVALUE,
    sz: D3DVALUE,
) -> HRESULT {
    // FIXME("iface %p, sx %.8e, sy %.8e, sz %.8e stub!\n", iface, sx, sy, sz);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_mesh_Translate(
    iface: *mut IDirect3DRMMesh,
    tx: D3DVALUE,
    ty: D3DVALUE,
    tz: D3DVALUE,
) -> HRESULT {
    // FIXME("iface %p, tx %.8e, ty %.8e, tz %.8e stub!\n", iface, tx, ty, tz);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_mesh_GetBox(
    iface: *mut IDirect3DRMMesh,
    r#box: *mut D3DRMBOX,
) -> HRESULT {
    // FIXME("iface %p, box %p stub!\n", iface, box);
    E_NOTIMPL
}

unsafe extern "system" fn d3drm_mesh_AddGroup(
    mut iface: *mut IDirect3DRMMesh,
    mut vertex_count: ::core::ffi::c_uint,
    mut face_count: ::core::ffi::c_uint,
    mut vertex_per_face: ::core::ffi::c_uint,
    mut face_data: *mut ::core::ffi::c_uint,
    mut id: *mut D3DRMGROUPINDEX,
) -> HRESULT {
    let mut mesh: *mut d3drm_mesh = impl_from_IDirect3DRMMesh(iface);
    let mut group: *mut mesh_group = ::core::ptr::null_mut::<mesh_group>();
    WINE_TRACE!("iface %p, vertex_count %u, face_count %u, vertex_per_face %u, face_data %p, id %p.\n", iface, vertex_count, face_count, vertex_per_face, face_data, id);
    if face_data.is_null() || id.is_null() {
        return E_POINTER;
    }
    if d3drm_array_reserve(
        core::ptr::addr_of_mut!((*mesh).groups) as *mut *mut ::core::ffi::c_void,
        core::ptr::addr_of_mut!((*mesh).groups_size),
        (*mesh).nb_groups.wrapping_add(1 as SIZE_T),
        ::core::mem::size_of::<mesh_group>() as SIZE_T,
    ) == 0
    {
        return E_OUTOFMEMORY;
    }
    group = (*mesh).groups.offset((*mesh).nb_groups as isize);
    (*group).vertices = calloc(
        vertex_count as size_t,
        ::core::mem::size_of::<D3DRMVERTEX>() as size_t,
    ) as *mut D3DRMVERTEX;
    if (*group).vertices.is_null() {
        return E_OUTOFMEMORY;
    }
    (*group).nb_vertices = vertex_count;
    (*group).nb_faces = face_count;
    (*group).vertex_per_face = vertex_per_face;
    if vertex_per_face != 0 {
        (*group).face_data_size = face_count.wrapping_mul(vertex_per_face) as DWORD;
    } else {
        let mut i: ::core::ffi::c_uint = 0;
        let mut nb_indices: ::core::ffi::c_uint = 0;
        let mut face_data_ptr: *mut ::core::ffi::c_uint = face_data;
        (*group).face_data_size = 0 as DWORD;
        i = 0 as ::core::ffi::c_uint;
        while i < face_count {
            nb_indices = *face_data_ptr;
            (*group).face_data_size = ((*group).face_data_size as ::core::ffi::c_uint)
                .wrapping_add(
                    nb_indices.wrapping_add(1 as ::core::ffi::c_uint),
                ) as DWORD;
            face_data_ptr = face_data_ptr.offset(nb_indices as isize);
            i = i.wrapping_add(1);
        }
    }
    (*group).face_data = calloc(
        (*group).face_data_size as size_t,
        ::core::mem::size_of::<::core::ffi::c_uint>() as size_t,
    ) as *mut ::core::ffi::c_uint;
    if (*group).face_data.is_null() {
        free((*group).vertices as *mut ::core::ffi::c_void);
        return E_OUTOFMEMORY;
    }
    memcpy(
        (*group).face_data as *mut ::core::ffi::c_void,
        face_data as *const ::core::ffi::c_void,
        ((*group).face_data_size as size_t)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as size_t),
    );
    (*group).material = ::core::ptr::null_mut::<IDirect3DRMMaterial2>();
    (*group).texture = ::core::ptr::null_mut::<IDirect3DRMTexture3>();
    let fresh35 = (*mesh).nb_groups;
    (*mesh).nb_groups = (*mesh).nb_groups.wrapping_add(1);
    *id = fresh35 as D3DRMGROUPINDEX;
    return D3DRM_OK;
}

unsafe extern "system" fn d3drm_mesh_SetVertices(
    iface: *mut IDirect3DRMMesh,
    group_id: D3DRMGROUPINDEX,
    start_idx: ::core::ffi::c_uint,
    count: ::core::ffi::c_uint,
    values: *mut D3DRMVERTEX,
) -> HRESULT {
    let mesh: *mut d3drm_mesh = impl_from_IDirect3DRMMesh(iface);
    WINE_TRACE!("iface %p, group_id %#lx, start_idx %u, count %u, values %p.\n", iface, group_id, start_idx, count, values);
    if group_id as SIZE_T >= (*mesh).nb_groups {
        return D3DRMERR_BADVALUE;
    }
    if start_idx
        .wrapping_add(count)
        .wrapping_sub(1 as ::core::ffi::c_uint)
        >= (*(*mesh).groups.offset(group_id as isize)).nb_vertices
    {
        return D3DRMERR_BADVALUE;
    }
    if values.is_null() {
        return E_POINTER;
    }
    memcpy(
        (*(*mesh).groups.offset(group_id as isize))
            .vertices
            .offset(start_idx as isize) as *mut ::core::ffi::c_void,
        values as *const ::core::ffi::c_void,
        (count as size_t).wrapping_mul(::core::mem::size_of::<D3DRMVERTEX>() as size_t),
    );
    return D3DRM_OK;
}

unsafe extern "system" fn d3drm_mesh_SetGroupColor(iface: *mut IDirect3DRMMesh, id: D3DRMGROUPINDEX, color: D3DCOLOR) -> HRESULT {
    let mut mesh: *mut d3drm_mesh = impl_from_IDirect3DRMMesh(iface);

    TRACE!("iface %p, id %#lx, color 0x%08lx.\n", iface, id, color);

    if id as SIZE_T >= (*mesh).nb_groups {
        return D3DRMERR_BADVALUE;
    }
    (*(*mesh).groups.offset(id as isize)).color = color;
    return D3DRM_OK;
}
unsafe extern "system" fn d3drm_mesh_SetGroupColorRGB(
    mut iface: *mut IDirect3DRMMesh,
    mut id: D3DRMGROUPINDEX,
    mut red: D3DVALUE,
    mut green: D3DVALUE,
    mut blue: D3DVALUE,
) -> HRESULT {
    let mut mesh: *mut d3drm_mesh = impl_from_IDirect3DRMMesh(iface);
    WINE_TRACE!("iface %p, id %#lx, red %.8e, green %.8e, blue %.8e.\n", iface, id, red as ::core::ffi::c_double, green as ::core::ffi::c_double, blue as ::core::ffi::c_double);
    if id as SIZE_T >= (*mesh).nb_groups {
        return D3DRMERR_BADVALUE;
    }
    d3drm_set_color(
        core::ptr::addr_of_mut!((*(*mesh).groups.offset(id as isize)).color),
        red as ::core::ffi::c_float,
        green as ::core::ffi::c_float,
        blue as ::core::ffi::c_float,
        1.0f32,
    );
    return D3DRM_OK;
}
unsafe extern "system" fn d3drm_mesh_SetGroupMapping(
    iface: *mut IDirect3DRMMesh,
    id: D3DRMGROUPINDEX,
    value: D3DRMMAPPING,
) -> HRESULT {
    // FIXME("iface %p, id %#lx, value %#lx stub!\n", iface, id, value);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_mesh_SetGroupQuality(
    iface: *mut IDirect3DRMMesh,
    id: D3DRMGROUPINDEX,
    value: D3DRMRENDERQUALITY,
) -> HRESULT {
    // FIXME("iface %p, id %#lx, value %#lx stub!\n", iface, id, value);
    E_NOTIMPL
}

unsafe extern "system" fn d3drm_mesh_SetGroupMaterial(iface: *mut IDirect3DRMMesh, id: D3DRMGROUPINDEX, material: *mut IDirect3DRMMaterial) -> HRESULT {
    let mesh: *mut d3drm_mesh = impl_from_IDirect3DRMMesh(iface);

    if id as SIZE_T >= (*mesh).nb_groups {
        return D3DRMERR_BADVALUE;
    }

    if !(*(*mesh).groups.offset(id as isize)).material.is_null() {
        IDirect3DRMMaterial2_Release((*(*mesh).groups.offset(id as isize)).material);
    }

    (*(*mesh).groups.offset(id as isize)).material = material as *mut IDirect3DRMMaterial2;

    if !material.is_null() {
        IDirect3DRMMaterial2_AddRef((*(*mesh).groups.offset(id as isize)).material);
    }

    return D3DRM_OK;
}

unsafe extern "system" fn d3drm_mesh_SetGroupTexture(
    iface: *mut IDirect3DRMMesh,
    id: D3DRMGROUPINDEX,
    texture: *mut IDirect3DRMTexture,
) -> HRESULT {
    let mesh: *mut d3drm_mesh = impl_from_IDirect3DRMMesh(iface);

    if (id as SIZE_T) >= (*mesh).nb_groups {
        return D3DRMERR_BADVALUE;
    }

    if !(*(*mesh).groups.add(id as usize)).texture.is_null() {
        IDirect3DRMTexture3_Release((*(*mesh).groups.add(id as usize)).texture);
    }

    if texture.is_null() {
        (*(*mesh).groups.add(id as usize)).texture = core::ptr::null_mut();
        return D3DRM_OK;
    }

    return IDirect3DRMTexture3_QueryInterface(
        (texture).cast(),
        core::ptr::addr_of!(IID_IDirect3DRMTexture),
        core::ptr::addr_of_mut!((*(*mesh).groups.add(id as usize)).texture) as *mut *mut core::ffi::c_void,
    );
}
unsafe extern "system" fn d3drm_mesh_GetGroupCount(iface: *mut IDirect3DRMMesh) -> UINT {
    let mesh: *mut d3drm_mesh = impl_from_IDirect3DRMMesh(iface);
    WINE_TRACE!("iface %p.\n", iface);
    return (*mesh).nb_groups as UINT;
}

unsafe extern "system" fn d3drm_mesh_GetGroup(
    iface: *mut IDirect3DRMMesh,
    id: D3DRMGROUPINDEX,
    vertex_count: *mut ::core::ffi::c_uint,
    face_count: *mut ::core::ffi::c_uint,
    vertex_per_face: *mut ::core::ffi::c_uint,
    face_data_size: *mut DWORD,
    face_data: *mut ::core::ffi::c_uint,
) -> HRESULT {
    let mesh: *mut d3drm_mesh = impl_from_IDirect3DRMMesh(iface);

    TRACE!(
        "iface %p, id %#lx, vertex_count %p, face_count %p, vertex_per_face %p, face_data_size %p, face_data %p.\n",
        iface,
        id,
        vertex_count,
        face_count,
        vertex_per_face,
        face_data_size,
        face_data
    );

    if id as usize >= (*mesh).nb_groups as usize {
        return D3DRMERR_BADVALUE;
    }
    if !vertex_count.is_null() {
        *vertex_count = (*(*mesh).groups.offset(id as isize)).nb_vertices;
    }
    if !face_count.is_null() {
        *face_count = (*(*mesh).groups.offset(id as isize)).nb_faces;
    }
    if !vertex_per_face.is_null() {
        *vertex_per_face = (*(*mesh).groups.offset(id as isize)).vertex_per_face;
    }
    if !face_data_size.is_null() {
        *face_data_size = (*(*mesh).groups.offset(id as isize)).face_data_size;
    }
    if !face_data.is_null() {
        memcpy(
            face_data as *mut ::core::ffi::c_void,
            (*(*mesh).groups.offset(id as isize)).face_data as *const ::core::ffi::c_void,
            ((*(*mesh).groups.offset(id as isize)).face_data_size as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>()),
        );
    }

    return D3DRM_OK;
}
unsafe extern "system" fn d3drm_mesh_GetVertices(
    mut iface: *mut IDirect3DRMMesh,
    mut group_id: D3DRMGROUPINDEX,
    mut start_idx: DWORD,
    mut count: DWORD,
    mut vertices: *mut D3DRMVERTEX,
) -> HRESULT {
    let mut mesh: *mut d3drm_mesh = impl_from_IDirect3DRMMesh(iface);
    TRACE!(
        "iface %p, group_id %#lx, start_idx %lu, count %lu, vertices %p.\n",
        iface,
        group_id,
        start_idx,
        count,
        vertices
    );
    if group_id as SIZE_T >= (*mesh).nb_groups {
        return D3DRMERR_BADVALUE;
    }
    if start_idx.wrapping_add(count).wrapping_sub(1 as DWORD)
        >= (*(*mesh).groups.offset(group_id as isize)).nb_vertices
    {
        return D3DRMERR_BADVALUE;
    }
    if vertices.is_null() {
        return E_POINTER;
    }
    memcpy(
        vertices as *mut ::core::ffi::c_void,
        (*(*mesh).groups.offset(group_id as isize))
            .vertices
            .offset(start_idx as isize) as *const ::core::ffi::c_void,
        (count as size_t).wrapping_mul(::core::mem::size_of::<D3DRMVERTEX>() as size_t),
    );
    return D3DRM_OK;
}

unsafe extern "system" fn d3drm_mesh_GetGroupColor(iface: *mut IDirect3DRMMesh, id: D3DRMGROUPINDEX) -> D3DCOLOR {
    let mesh: *mut d3drm_mesh = impl_from_IDirect3DRMMesh(iface);

    return (*(*mesh).groups.offset(id as isize)).color;
}
unsafe extern "system" fn d3drm_mesh_GetGroupMapping(
    iface: *mut IDirect3DRMMesh,
    id: D3DRMGROUPINDEX,
) -> D3DRMMAPPING {
    // FIXME("iface %p, id %#lx stub!\n", iface, id);
    0
}
unsafe extern "system" fn d3drm_mesh_GetGroupQuality(
    iface: *mut IDirect3DRMMesh,
    id: D3DRMGROUPINDEX,
) -> D3DRMRENDERQUALITY {
    // FIXME("iface %p, id %#lx stub!\n", iface, id);
    0
}

unsafe extern "system" fn d3drm_mesh_GetGroupMaterial(
    iface: *mut IDirect3DRMMesh,
    id: D3DRMGROUPINDEX,
    material: *mut *mut IDirect3DRMMaterial,
) -> HRESULT {
    let mesh: *mut d3drm_mesh = impl_from_IDirect3DRMMesh(iface);

    if id as SIZE_T >= (*mesh).nb_groups {
        return D3DRMERR_BADVALUE;
    }

    if material.is_null() {
        return E_POINTER;
    }

    if !(*(*mesh).groups.offset(id as isize)).material.is_null() {
        IDirect3DRMTexture_QueryInterface(
            ((*(*mesh).groups.offset(id as isize)).material).cast(),
            core::ptr::addr_of!(IID_IDirect3DRMMaterial),
            material as *mut *mut core::ffi::c_void,
        );
    } else {
        *material = core::ptr::null_mut::<IDirect3DRMMaterial>();
    }

    return D3DRM_OK;
}

unsafe extern "system" fn d3drm_mesh_GetGroupTexture(
    iface: *mut IDirect3DRMMesh,
    id: D3DRMGROUPINDEX,
    texture: *mut *mut IDirect3DRMTexture,
) -> HRESULT {
    let mesh: *mut d3drm_mesh = impl_from_IDirect3DRMMesh(iface);
    if id as SIZE_T >= (*mesh).nb_groups {
        return D3DRMERR_BADVALUE;
    }
    if texture.is_null() {
        return E_POINTER;
    }
    if !(*(*mesh).groups.offset(id as isize)).texture.is_null() {
        IDirect3DRMTexture_QueryInterface(
            ((*(*mesh).groups.offset(id as isize)).texture).cast(),
            core::ptr::addr_of!(IID_IDirect3DRMTexture),
            texture as *mut *mut core::ffi::c_void,
        );
    } else {
        *texture = core::ptr::null_mut::<IDirect3DRMTexture>();
    }
    return D3DRM_OK;
}
#[no_mangle]
pub unsafe extern "C" fn d3drm_mesh_create(mesh: *mut *mut d3drm_mesh, d3drm: *mut IDirect3DRM) -> HRESULT {
    static classname: [u8; 5] = *b"Mesh\0";
    let mut object: *mut d3drm_mesh = core::ptr::null_mut();

    object = calloc(1, core::mem::size_of::<d3drm_mesh>() as usize) as *mut d3drm_mesh;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).IDirect3DRMMesh_iface.lpVtbl = &raw const d3drm_mesh_vtbl as *const IDirect3DRMMeshVtbl;
    (*object).ref_ = 1;
    (*object).d3drm = d3drm;
    IDirect3DRM_AddRef((*object).d3drm);

    d3drm_object_init(&raw mut (*object).obj, classname.as_ptr() as *const i8);

    *mesh = object;

    return S_OK;
}

unsafe extern "system" fn d3drm_wrap_QueryInterface(iface: *mut IDirect3DRMWrap, riid: *const GUID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDirect3DRMWrap)) != false
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDirect3DRMObject)) != false
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown)) != false
    {
        IDirect3DRMWrap_AddRef(iface);
        *out = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!("%s not implemented.\n", debugstr_guid(riid));

    *out = core::ptr::null_mut();
    return CLASS_E_CLASSNOTAVAILABLE;
}

unsafe extern "system" fn d3drm_wrap_AddRef(iface: *mut IDirect3DRMWrap) -> ULONG {
    let wrap: *mut d3drm_wrap = impl_from_IDirect3DRMWrap(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*wrap).ref_) as *mut i32) as ULONG;

    return refcount;
}
unsafe extern "system" fn d3drm_wrap_Release(iface: *mut IDirect3DRMWrap) -> ULONG {
    let wrap: *mut d3drm_wrap = impl_from_IDirect3DRMWrap(iface);
    let refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*wrap).ref_) as *mut core::ffi::c_long) as ULONG;

    TRACE!("%p decreasing refcount to %lu.\n", iface, refcount);

    if refcount == 0 {
        d3drm_object_cleanup(iface as *mut IDirect3DRMObject, core::ptr::addr_of_mut!((*wrap).obj));
        free(wrap as *mut core::ffi::c_void);
    }

    return refcount;
}
unsafe extern "system" fn d3drm_wrap_Clone(
    iface: *mut IDirect3DRMWrap,
    outer: *mut IUnknown,
    iid: REFIID,
    out: *mut *mut core::ffi::c_void,
) -> HRESULT {
    // FIXME("iface %p, outer %p, iid %s, out %p stub!\n", iface, outer, debugstr_guid(iid), out);
    E_NOTIMPL
}

unsafe extern "system" fn d3drm_wrap_AddDestroyCallback(
    iface: *mut IDirect3DRMWrap,
    cb: D3DRMOBJECTCALLBACK,
    ctx: *mut core::ffi::c_void,
) -> HRESULT {
    let wrap: *mut d3drm_wrap = impl_from_IDirect3DRMWrap(iface);
    WINE_TRACE!("iface %p, cb %p, ctx %p.\n", iface, cb, ctx);
    return d3drm_object_add_destroy_callback(core::ptr::addr_of_mut!((*wrap).obj), cb, ctx);
}

unsafe extern "system" fn d3drm_wrap_DeleteDestroyCallback(
    iface: *mut IDirect3DRMWrap,
    cb: D3DRMOBJECTCALLBACK,
    ctx: *mut core::ffi::c_void,
) -> HRESULT {
    let wrap: *mut d3drm_wrap = impl_from_IDirect3DRMWrap(iface);

    TRACE!("iface %p, cb %p, ctx %p.\n", iface, cb, ctx);

    return d3drm_object_delete_destroy_callback(core::ptr::addr_of_mut!((*wrap).obj), cb, ctx);
}

unsafe extern "system" fn d3drm_wrap_SetAppData(iface: *mut IDirect3DRMWrap, data: DWORD) -> HRESULT {
    let mut wrap: *mut d3drm_wrap = impl_from_IDirect3DRMWrap(iface);
    TRACE!("iface %p, data %#lx.\n", iface, data);
    (*wrap).obj.appdata = data;
    return D3DRM_OK;
}
unsafe extern "system" fn d3drm_wrap_GetAppData(iface: *mut IDirect3DRMWrap) -> DWORD {
    let wrap: *mut d3drm_wrap = impl_from_IDirect3DRMWrap(iface);

    return (*wrap).obj.appdata;
}
unsafe extern "system" fn d3drm_wrap_SetName(iface: *mut IDirect3DRMWrap, name: *const core::ffi::c_char) -> HRESULT {
    let mut wrap: *mut d3drm_wrap = impl_from_IDirect3DRMWrap(iface);
    WINE_TRACE!("iface %p, name %s.\n", iface, debugstr_a(name));
    return d3drm_object_set_name(core::ptr::addr_of_mut!((*wrap).obj), name);
}
unsafe extern "system" fn d3drm_wrap_GetName(
    iface: *mut IDirect3DRMWrap,
    size: *mut DWORD,
    name: *mut ::core::ffi::c_char,
) -> HRESULT {
    let wrap: *mut d3drm_wrap = impl_from_IDirect3DRMWrap(iface);

    return d3drm_object_get_name(core::ptr::addr_of_mut!((*wrap).obj), size, name);
}
unsafe extern "system" fn d3drm_wrap_GetClassName(iface: *mut IDirect3DRMWrap, size: *mut DWORD, name: *mut ::core::ffi::c_char) -> HRESULT {
    let mut wrap: *mut d3drm_wrap = impl_from_IDirect3DRMWrap(iface);

    return d3drm_object_get_class_name(&raw mut (*wrap).obj, size, name);
}
unsafe extern "system" fn d3drm_wrap_Init(
    iface: *mut IDirect3DRMWrap,
    r#type: D3DRMWRAPTYPE,
    reference: *mut IDirect3DRMFrame,
    ox: D3DVALUE,
    oy: D3DVALUE,
    oz: D3DVALUE,
    dx: D3DVALUE,
    dy: D3DVALUE,
    dz: D3DVALUE,
    ux: D3DVALUE,
    uy: D3DVALUE,
    uz: D3DVALUE,
    ou: D3DVALUE,
    ov: D3DVALUE,
    su: D3DVALUE,
    sv: D3DVALUE,
) -> HRESULT {
    // FIXME("iface %p, type %d, reference frame %p, ox %.8e, oy %.8e, oz %.8e, dx %.8e, dy %.8e, dz %.8e, ux %.8e, uy %.8e, uz %.8e, ou %.8e, ov %.8e, su %.8e, sv %.8e.\n", iface, type, reference, ox, oy, oz, dx, dy, dz, ux, uy, uz, ou, ov, su, sv);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_wrap_Apply(
    iface: *mut IDirect3DRMWrap,
    object: *mut IDirect3DRMObject,
) -> HRESULT {
    // FIXME("iface %p, object %p.\n", iface, object);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_wrap_ApplyRelative(
    iface: *mut IDirect3DRMWrap,
    frame: *mut IDirect3DRMFrame,
    object: *mut IDirect3DRMObject,
) -> HRESULT {
    // FIXME("iface %p, frame %p, object %p.\n", iface, frame, object);
    E_NOTIMPL
}
#[no_mangle]
pub unsafe extern "C" fn d3drm_wrap_create(wrap: *mut *mut d3drm_wrap, d3drm: *mut IDirect3DRM) -> HRESULT {
    static classname: [core::ffi::c_char; 1] = [0];
    let mut object: *mut d3drm_wrap;

    object = calloc(1, core::mem::size_of::<d3drm_wrap>()) as *mut d3drm_wrap;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).IDirect3DRMWrap_iface.lpVtbl = core::ptr::addr_of!(d3drm_wrap_vtbl) as *const IDirect3DRMWrapVtbl;
    (*object).ref_ = 1;

    d3drm_object_init(core::ptr::addr_of_mut!((*object).obj), core::ptr::addr_of!(classname) as *const core::ffi::c_char);

    *wrap = object;

    return S_OK;
}

// COM vtable tables — generated from meshbuilder.c by vtbl_gen.py
/// meshbuilder.c:883 `static const IDirect3DRMMeshBuilder2Vtbl d3drm_mesh_builder2_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3drm_mesh_builder2_vtbl: IDirect3DRMMeshBuilder2Vtbl = IDirect3DRMMeshBuilder2Vtbl {
    QueryInterface: Some(d3drm_mesh_builder2_QueryInterface),
    AddRef: Some(d3drm_mesh_builder2_AddRef),
    Release: Some(d3drm_mesh_builder2_Release),
    Clone: Some(d3drm_mesh_builder2_Clone),
    AddDestroyCallback: Some(d3drm_mesh_builder2_AddDestroyCallback),
    DeleteDestroyCallback: Some(d3drm_mesh_builder2_DeleteDestroyCallback),
    SetAppData: Some(d3drm_mesh_builder2_SetAppData),
    GetAppData: Some(d3drm_mesh_builder2_GetAppData),
    SetName: Some(d3drm_mesh_builder2_SetName),
    GetName: Some(d3drm_mesh_builder2_GetName),
    GetClassName: Some(d3drm_mesh_builder2_GetClassName),
    Load: Some(d3drm_mesh_builder2_Load),
    Save: Some(d3drm_mesh_builder2_Save),
    Scale: Some(d3drm_mesh_builder2_Scale),
    Translate: Some(d3drm_mesh_builder2_Translate),
    SetColorSource: Some(d3drm_mesh_builder2_SetColorSource),
    GetBox: Some(d3drm_mesh_builder2_GetBox),
    GenerateNormals: Some(d3drm_mesh_builder2_GenerateNormals),
    GetColorSource: Some(d3drm_mesh_builder2_GetColorSource),
    AddMesh: Some(d3drm_mesh_builder2_AddMesh),
    AddMeshBuilder: Some(d3drm_mesh_builder2_AddMeshBuilder),
    AddFrame: Some(d3drm_mesh_builder2_AddFrame),
    AddFace: Some(d3drm_mesh_builder2_AddFace),
    AddFaces: Some(d3drm_mesh_builder2_AddFaces),
    ReserveSpace: Some(d3drm_mesh_builder2_ReserveSpace),
    SetColorRGB: Some(d3drm_mesh_builder2_SetColorRGB),
    SetColor: Some(d3drm_mesh_builder2_SetColor),
    SetTexture: Some(d3drm_mesh_builder2_SetTexture),
    SetMaterial: Some(d3drm_mesh_builder2_SetMaterial),
    SetTextureTopology: Some(d3drm_mesh_builder2_SetTextureTopology),
    SetQuality: Some(d3drm_mesh_builder2_SetQuality),
    SetPerspective: Some(d3drm_mesh_builder2_SetPerspective),
    SetVertex: Some(d3drm_mesh_builder2_SetVertex),
    SetNormal: Some(d3drm_mesh_builder2_SetNormal),
    SetTextureCoordinates: Some(d3drm_mesh_builder2_SetTextureCoordinates),
    SetVertexColor: Some(d3drm_mesh_builder2_SetVertexColor),
    SetVertexColorRGB: Some(d3drm_mesh_builder2_SetVertexColorRGB),
    GetFaces: Some(d3drm_mesh_builder2_GetFaces),
    GetVertices: Some(d3drm_mesh_builder2_GetVertices),
    GetTextureCoordinates: Some(d3drm_mesh_builder2_GetTextureCoordinates),
    AddVertex: Some(d3drm_mesh_builder2_AddVertex),
    AddNormal: Some(d3drm_mesh_builder2_AddNormal),
    CreateFace: Some(d3drm_mesh_builder2_CreateFace),
    GetQuality: Some(d3drm_mesh_builder2_GetQuality),
    GetPerspective: Some(d3drm_mesh_builder2_GetPerspective),
    GetFaceCount: Some(d3drm_mesh_builder2_GetFaceCount),
    GetVertexCount: Some(d3drm_mesh_builder2_GetVertexCount),
    GetVertexColor: Some(d3drm_mesh_builder2_GetVertexColor),
    CreateMesh: Some(d3drm_mesh_builder2_CreateMesh),
    GenerateNormals2: Some(d3drm_mesh_builder2_GenerateNormals2),
    GetFace: Some(d3drm_mesh_builder2_GetFace),
};

/// meshbuilder.c:2262 `static const IDirect3DRMMeshBuilder3Vtbl d3drm_mesh_builder3_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3drm_mesh_builder3_vtbl: IDirect3DRMMeshBuilder3Vtbl = IDirect3DRMMeshBuilder3Vtbl {
    QueryInterface: Some(d3drm_mesh_builder3_QueryInterface),
    AddRef: Some(d3drm_mesh_builder3_AddRef),
    Release: Some(d3drm_mesh_builder3_Release),
    Clone: Some(d3drm_mesh_builder3_Clone),
    AddDestroyCallback: Some(d3drm_mesh_builder3_AddDestroyCallback),
    DeleteDestroyCallback: Some(d3drm_mesh_builder3_DeleteDestroyCallback),
    SetAppData: Some(d3drm_mesh_builder3_SetAppData),
    GetAppData: Some(d3drm_mesh_builder3_GetAppData),
    SetName: Some(d3drm_mesh_builder3_SetName),
    GetName: Some(d3drm_mesh_builder3_GetName),
    GetClassName: Some(d3drm_mesh_builder3_GetClassName),
    Load: Some(d3drm_mesh_builder3_Load),
    Save: Some(d3drm_mesh_builder3_Save),
    Scale: Some(d3drm_mesh_builder3_Scale),
    Translate: Some(d3drm_mesh_builder3_Translate),
    SetColorSource: Some(d3drm_mesh_builder3_SetColorSource),
    GetBox: Some(d3drm_mesh_builder3_GetBox),
    GenerateNormals: Some(d3drm_mesh_builder3_GenerateNormals),
    GetColorSource: Some(d3drm_mesh_builder3_GetColorSource),
    AddMesh: Some(d3drm_mesh_builder3_AddMesh),
    AddMeshBuilder: Some(d3drm_mesh_builder3_AddMeshBuilder),
    AddFrame: Some(d3drm_mesh_builder3_AddFrame),
    AddFace: Some(d3drm_mesh_builder3_AddFace),
    AddFaces: Some(d3drm_mesh_builder3_AddFaces),
    ReserveSpace: Some(d3drm_mesh_builder3_ReserveSpace),
    SetColorRGB: Some(d3drm_mesh_builder3_SetColorRGB),
    SetColor: Some(d3drm_mesh_builder3_SetColor),
    SetTexture: Some(d3drm_mesh_builder3_SetTexture),
    SetMaterial: Some(d3drm_mesh_builder3_SetMaterial),
    SetTextureTopology: Some(d3drm_mesh_builder3_SetTextureTopology),
    SetQuality: Some(d3drm_mesh_builder3_SetQuality),
    SetPerspective: Some(d3drm_mesh_builder3_SetPerspective),
    SetVertex: Some(d3drm_mesh_builder3_SetVertex),
    SetNormal: Some(d3drm_mesh_builder3_SetNormal),
    SetTextureCoordinates: Some(d3drm_mesh_builder3_SetTextureCoordinates),
    SetVertexColor: Some(d3drm_mesh_builder3_SetVertexColor),
    SetVertexColorRGB: Some(d3drm_mesh_builder3_SetVertexColorRGB),
    GetFaces: Some(d3drm_mesh_builder3_GetFaces),
    GetGeometry: Some(d3drm_mesh_builder3_GetGeometry),
    GetTextureCoordinates: Some(d3drm_mesh_builder3_GetTextureCoordinates),
    AddVertex: Some(d3drm_mesh_builder3_AddVertex),
    AddNormal: Some(d3drm_mesh_builder3_AddNormal),
    CreateFace: Some(d3drm_mesh_builder3_CreateFace),
    GetQuality: Some(d3drm_mesh_builder3_GetQuality),
    GetPerspective: Some(d3drm_mesh_builder3_GetPerspective),
    GetFaceCount: Some(d3drm_mesh_builder3_GetFaceCount),
    GetVertexCount: Some(d3drm_mesh_builder3_GetVertexCount),
    GetVertexColor: Some(d3drm_mesh_builder3_GetVertexColor),
    CreateMesh: Some(d3drm_mesh_builder3_CreateMesh),
    GetFace: Some(d3drm_mesh_builder3_GetFace),
    GetVertex: Some(d3drm_mesh_builder3_GetVertex),
    GetNormal: Some(d3drm_mesh_builder3_GetNormal),
    DeleteVertices: Some(d3drm_mesh_builder3_DeleteVertices),
    DeleteNormals: Some(d3drm_mesh_builder3_DeleteNormals),
    DeleteFace: Some(d3drm_mesh_builder3_DeleteFace),
    Empty: Some(d3drm_mesh_builder3_Empty),
    Optimize: Some(d3drm_mesh_builder3_Optimize),
    AddFacesIndexed: Some(d3drm_mesh_builder3_AddFacesIndexed),
    CreateSubMesh: Some(d3drm_mesh_builder3_CreateSubMesh),
    GetParentMesh: Some(d3drm_mesh_builder3_GetParentMesh),
    GetSubMeshes: Some(d3drm_mesh_builder3_GetSubMeshes),
    DeleteSubMesh: Some(d3drm_mesh_builder3_DeleteSubMesh),
    Enable: Some(d3drm_mesh_builder3_Enable),
    GetEnable: Some(d3drm_mesh_builder3_GetEnable),
    AddTriangles: Some(d3drm_mesh_builder3_AddTriangles),
    SetVertices: Some(d3drm_mesh_builder3_SetVertices),
    GetVertices: Some(d3drm_mesh_builder3_GetVertices),
    SetNormals: Some(d3drm_mesh_builder3_SetNormals),
    GetNormals: Some(d3drm_mesh_builder3_GetNormals),
    GetNormalCount: Some(d3drm_mesh_builder3_GetNormalCount),
};

/// meshbuilder.c:2802 `static const IDirect3DRMMeshVtbl d3drm_mesh_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3drm_mesh_vtbl: IDirect3DRMMeshVtbl = IDirect3DRMMeshVtbl {
    QueryInterface: Some(d3drm_mesh_QueryInterface),
    AddRef: Some(d3drm_mesh_AddRef),
    Release: Some(d3drm_mesh_Release),
    Clone: Some(d3drm_mesh_Clone),
    AddDestroyCallback: Some(d3drm_mesh_AddDestroyCallback),
    DeleteDestroyCallback: Some(d3drm_mesh_DeleteDestroyCallback),
    SetAppData: Some(d3drm_mesh_SetAppData),
    GetAppData: Some(d3drm_mesh_GetAppData),
    SetName: Some(d3drm_mesh_SetName),
    GetName: Some(d3drm_mesh_GetName),
    GetClassName: Some(d3drm_mesh_GetClassName),
    Scale: Some(d3drm_mesh_Scale),
    Translate: Some(d3drm_mesh_Translate),
    GetBox: Some(d3drm_mesh_GetBox),
    AddGroup: Some(d3drm_mesh_AddGroup),
    SetVertices: Some(d3drm_mesh_SetVertices),
    SetGroupColor: Some(d3drm_mesh_SetGroupColor),
    SetGroupColorRGB: Some(d3drm_mesh_SetGroupColorRGB),
    SetGroupMapping: Some(d3drm_mesh_SetGroupMapping),
    SetGroupQuality: Some(d3drm_mesh_SetGroupQuality),
    SetGroupMaterial: Some(d3drm_mesh_SetGroupMaterial),
    SetGroupTexture: Some(d3drm_mesh_SetGroupTexture),
    GetGroupCount: Some(d3drm_mesh_GetGroupCount),
    GetGroup: Some(d3drm_mesh_GetGroup),
    GetVertices: Some(d3drm_mesh_GetVertices),
    GetGroupColor: Some(d3drm_mesh_GetGroupColor),
    GetGroupMapping: Some(d3drm_mesh_GetGroupMapping),
    GetGroupQuality: Some(d3drm_mesh_GetGroupQuality),
    GetGroupMaterial: Some(d3drm_mesh_GetGroupMaterial),
    GetGroupTexture: Some(d3drm_mesh_GetGroupTexture),
};

/// meshbuilder.c:3004 `static const IDirect3DRMWrapVtbl d3drm_wrap_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3drm_wrap_vtbl: IDirect3DRMWrapVtbl = IDirect3DRMWrapVtbl {
    QueryInterface: Some(d3drm_wrap_QueryInterface),
    AddRef: Some(d3drm_wrap_AddRef),
    Release: Some(d3drm_wrap_Release),
    Clone: Some(d3drm_wrap_Clone),
    AddDestroyCallback: Some(d3drm_wrap_AddDestroyCallback),
    DeleteDestroyCallback: Some(d3drm_wrap_DeleteDestroyCallback),
    SetAppData: Some(d3drm_wrap_SetAppData),
    GetAppData: Some(d3drm_wrap_GetAppData),
    SetName: Some(d3drm_wrap_SetName),
    GetName: Some(d3drm_wrap_GetName),
    GetClassName: Some(d3drm_wrap_GetClassName),
    Init: Some(d3drm_wrap_Init),
    Apply: Some(d3drm_wrap_Apply),
    ApplyRelative: Some(d3drm_wrap_ApplyRelative),
};
