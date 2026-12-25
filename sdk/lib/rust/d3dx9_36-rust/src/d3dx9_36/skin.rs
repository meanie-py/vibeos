// rustconv-assembly: whole-tu
use crate::prelude::*;
use crate::d3dx9_36::mesh::D3DXDeclaratorFromFVF;
use crate::d3dx9_36::mesh::D3DXFVFFromDeclarator;
use crate::d3dx9_36::mesh::D3DXGetDeclVertexSize;
use crate::d3dx9_36::math::D3DXVec3TransformCoord;
use crate::d3dx9_36::math::D3DXVec3TransformNormal;
use crate::d3dx9_36::mesh::vertex;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
#[repr(C)]
#[derive(Copy, Clone)]
pub struct bone {
    pub name: PCHAR,
    pub transform: D3DXMATRIX,
    pub num_influences: DWORD,
    pub vertices: *mut DWORD,
    pub weights: *mut FLOAT,
}

pub type Pbone = *mut bone;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct d3dx9_skin_info {
    pub ID3DXSkinInfo_iface: ID3DXSkinInfo,
    pub ref_: LONG,
    pub fvf: DWORD,
    pub vertex_declaration: [D3DVERTEXELEMENT9; MAX_FVF_DECL_SIZE as usize],
    pub vertex_count: DWORD,
    pub num_bones: DWORD,
    pub bones: *mut bone,
}

pub type Pd3dx9_skin_info = *mut d3dx9_skin_info;
unsafe extern "C" fn impl_from_ID3DXSkinInfo(iface: *mut ID3DXSkinInfo) -> *mut d3dx9_skin_info {
    (iface as usize).wrapping_sub(
        core::mem::offset_of!(d3dx9_skin_info, ID3DXSkinInfo_iface) as usize,
    ) as *mut d3dx9_skin_info
}

unsafe extern "system" fn d3dx9_skin_info_QueryInterface(iface: *mut ID3DXSkinInfo, riid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(riid, &IID_IUnknown) != false || IsEqualGUID!(riid, &IID_ID3DXSkinInfo) != false
    {
        IUnknown_AddRef(iface as _);
        *out = iface as *mut core::ffi::c_void;
        return D3D_OK;
    }

    WARN!(b"%s not implemented, returning E_NOINTERFACE\n\0".as_ptr() as PCHAR, debugstr_guid(riid));

    return E_NOINTERFACE;
}
unsafe extern "system" fn d3dx9_skin_info_AddRef(iface: *mut ID3DXSkinInfo) -> ULONG {
    let skin: *mut d3dx9_skin_info = impl_from_ID3DXSkinInfo(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*skin).ref_)) as ULONG;
    TRACE!("%p increasing refcount to %lu.\n", skin, refcount);

    refcount
}

unsafe extern "system" fn d3dx9_skin_info_Release(iface: *mut ID3DXSkinInfo) -> ULONG {
    let skin: *mut d3dx9_skin_info = impl_from_ID3DXSkinInfo(iface);
    let refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*skin).ref_) as *mut LONG) as ULONG;
    TRACE!("%p decreasing refcount to %lu.\n", skin, refcount);

    if refcount == 0 {
        let mut i: DWORD = 0;
        while i < (*skin).num_bones {
            free((*(*skin).bones.add(i as usize)).name as *mut core::ffi::c_void);
            free((*(*skin).bones.add(i as usize)).vertices as *mut core::ffi::c_void);
            free((*(*skin).bones.add(i as usize)).weights as *mut core::ffi::c_void);
            i += 1;
        }
        free((*skin).bones as *mut core::ffi::c_void);
        free(skin as *mut core::ffi::c_void);
    }

    refcount
}

unsafe extern "system" fn d3dx9_skin_info_SetBoneInfluence(
    iface: *mut ID3DXSkinInfo,
    bone_num: DWORD,
    num_influences: DWORD,
    vertices: *const DWORD,
    weights: *const FLOAT,
) -> HRESULT {
    TRACE!("iface %p, bone_num %lu, num_influences %lu, vertices %p, weights %p.\n",
            iface, bone_num, num_influences, vertices, weights);
    let skin: *mut d3dx9_skin_info = impl_from_ID3DXSkinInfo(iface);
    let mut bone: *mut bone = core::ptr::null_mut();
    let mut new_vertices: *mut DWORD = core::ptr::null_mut();
    let mut new_weights: *mut FLOAT = core::ptr::null_mut();

    if bone_num >= (*skin).num_bones || vertices.is_null() || weights.is_null() {
        return D3DERR_INVALIDCALL;
    }

    if num_influences != 0 {
        new_vertices = malloc(
            (num_influences as usize).wrapping_mul(core::mem::size_of::<DWORD>()),
        ) as *mut DWORD;
        if new_vertices.is_null() {
            return E_OUTOFMEMORY;
        }
        new_weights = malloc(
            (num_influences as usize).wrapping_mul(core::mem::size_of::<FLOAT>()),
        ) as *mut FLOAT;
        if new_weights.is_null() {
            free(new_vertices as *mut core::ffi::c_void);
            return E_OUTOFMEMORY;
        }
        memcpy(
            new_vertices as *mut core::ffi::c_void,
            vertices as *const core::ffi::c_void,
            (num_influences as usize).wrapping_mul(core::mem::size_of::<DWORD>()),
        );
        memcpy(
            new_weights as *mut core::ffi::c_void,
            weights as *const core::ffi::c_void,
            (num_influences as usize).wrapping_mul(core::mem::size_of::<FLOAT>()),
        );
    }
    bone = (*skin).bones.add(bone_num as usize);
    (*bone).num_influences = num_influences;
    free((*bone).vertices as *mut core::ffi::c_void);
    free((*bone).weights as *mut core::ffi::c_void);
    (*bone).vertices = new_vertices;
    (*bone).weights = new_weights;

    D3D_OK
}
unsafe extern "system" fn d3dx9_skin_info_SetBoneVertexInfluence(
    iface: *mut ID3DXSkinInfo,
    bone_idx: DWORD,
    influence_idx: DWORD,
    weight: f32,
) -> HRESULT {
    FIXME!("iface %p, bone_idx %lu, influence_idx %lu, weight %.8e stub!\n", iface, bone_idx, influence_idx, weight as core::ffi::c_double);
    E_NOTIMPL
}

unsafe extern "system" fn d3dx9_skin_info_GetNumBoneInfluences(iface: *mut ID3DXSkinInfo, bone_idx: DWORD) -> DWORD {
    TRACE!("iface %p, bone_idx %lu.\n", iface, bone_idx);
    let skin: *mut d3dx9_skin_info = impl_from_ID3DXSkinInfo(iface);
    if bone_idx >= (*skin).num_bones {
        return 0;
    }
    (*(*skin).bones.offset(bone_idx as isize)).num_influences
}

unsafe extern "system" fn d3dx9_skin_info_GetBoneInfluence(
    iface: *mut ID3DXSkinInfo,
    bone_idx: DWORD,
    vertices: *mut DWORD,
    weights: *mut FLOAT,
) -> HRESULT {
    TRACE!("iface %p, bone_idx %lu, vertices %p, weights %p.\n",
            iface, bone_idx, vertices, weights);
    let skin: *mut d3dx9_skin_info = impl_from_ID3DXSkinInfo(iface);
    let mut bone: *mut bone;

    if bone_idx >= (*skin).num_bones || vertices.is_null() {
        return D3DERR_INVALIDCALL;
    }

    bone = (*skin).bones.add(bone_idx as usize);
    if (*bone).num_influences == 0 {
        return D3D_OK;
    }

    memcpy(
        vertices as *mut core::ffi::c_void,
        (*bone).vertices as *const core::ffi::c_void,
        (*bone).num_influences as usize * core::mem::size_of::<DWORD>(),
    );
    if !weights.is_null() {
        memcpy(
            weights as *mut core::ffi::c_void,
            (*bone).weights as *const core::ffi::c_void,
            (*bone).num_influences as usize * core::mem::size_of::<FLOAT>(),
        );
    }

    D3D_OK
}
unsafe extern "system" fn d3dx9_skin_info_GetBoneVertexInfluence(
    iface: *mut ID3DXSkinInfo,
    bone_idx: DWORD,
    influence_idx: DWORD,
    weight: *mut f32,
    vertex_idx: *mut DWORD,
) -> HRESULT {
    FIXME!("iface %p, bone_idx %lu, influence_idx %lu, weight %p, vertex_idx %p stub!\n", iface, bone_idx, influence_idx, weight, vertex_idx);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx9_skin_info_GetMaxVertexInfluences(
    iface: *mut ID3DXSkinInfo,
    max_vertex_influences: *mut DWORD,
) -> HRESULT {
    FIXME!("iface %p, max_vertex_influences %p stub!\n", iface, max_vertex_influences);
    E_NOTIMPL
}

unsafe extern "system" fn d3dx9_skin_info_GetNumBones(iface: *mut ID3DXSkinInfo) -> DWORD {
    TRACE!("iface %p.\n", iface);
    let skin: *mut d3dx9_skin_info = impl_from_ID3DXSkinInfo(iface);

    return (*skin).num_bones;
}
unsafe extern "system" fn d3dx9_skin_info_FindBoneVertexInfluenceIndex(
    iface: *mut ID3DXSkinInfo,
    bone_idx: DWORD,
    vertex_idx: DWORD,
    influence_idx: *mut DWORD,
) -> HRESULT {
    FIXME!("iface %p, bone_idx %lu, vertex_idx %lu, influence_idx %p stub!\n", iface, bone_idx, vertex_idx, influence_idx);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx9_skin_info_GetMaxFaceInfluences(
    iface: *mut ID3DXSkinInfo,
    index_buffer: *mut IDirect3DIndexBuffer9,
    face_count: DWORD,
    max_face_influences: *mut DWORD,
) -> HRESULT {
    FIXME!("iface %p, index_buffer %p, face_count %lu, max_face_influences %p stub!\n", iface, index_buffer, face_count, max_face_influences);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx9_skin_info_SetMinBoneInfluence(
    iface: *mut ID3DXSkinInfo,
    min_influence: f32,
) -> HRESULT {
    FIXME!("iface %p, min_influence %.8e stub!\n", iface, min_influence as core::ffi::c_double);
    E_NOTIMPL
}

unsafe extern "system" fn d3dx9_skin_info_GetMinBoneInfluence(mut iface: *mut ID3DXSkinInfo) -> FLOAT {
    WINE_FIXME!("iface %p stub!\n", iface);
    return 0.0f32;
}

unsafe extern "system" fn d3dx9_skin_info_SetBoneName(iface: *mut ID3DXSkinInfo, bone_idx: DWORD, name: *const core::ffi::c_char) -> HRESULT {
    TRACE!("iface %p, bone_idx %lu, name %s.\n", iface, bone_idx, debugstr_a(name));
    let skin: *mut d3dx9_skin_info = impl_from_ID3DXSkinInfo(iface);
    let mut new_name: *mut core::ffi::c_char;

    if bone_idx >= (*skin).num_bones || name.is_null() {
        return D3DERR_INVALIDCALL;
    }

    new_name = strdup(name);
    if new_name.is_null() {
        return E_OUTOFMEMORY;
    }
    free((*(*skin).bones.offset(bone_idx as isize)).name as *mut core::ffi::c_void);
    (*(*skin).bones.offset(bone_idx as isize)).name = new_name;

    return D3D_OK;
}
unsafe extern "system" fn d3dx9_skin_info_GetBoneName(iface: *mut ID3DXSkinInfo, bone_idx: DWORD) -> *const core::ffi::c_char {
    TRACE!("iface %p, bone_idx %lu.\n", iface, bone_idx);
    let skin: *mut d3dx9_skin_info = impl_from_ID3DXSkinInfo(iface);

    if bone_idx >= (*skin).num_bones {
        return core::ptr::null();
    }

    (*(*skin).bones.add(bone_idx as usize)).name as *const core::ffi::c_char
}
unsafe extern "system" fn d3dx9_skin_info_SetBoneOffsetMatrix(iface: *mut ID3DXSkinInfo, bone_idx: DWORD, bone_transform: *const D3DXMATRIX) -> HRESULT {
    TRACE!("iface %p, bone_idx %lu, bone_transform %p.\n", iface, bone_idx, bone_transform);
    let skin: *mut d3dx9_skin_info = impl_from_ID3DXSkinInfo(iface);
    if bone_idx >= (*skin).num_bones || bone_transform.is_null() {
        return D3DERR_INVALIDCALL;
    }
    (*(*skin).bones.add(bone_idx as usize)).transform = *bone_transform;
    return D3D_OK;
}
unsafe extern "system" fn d3dx9_skin_info_GetBoneOffsetMatrix(iface: *mut ID3DXSkinInfo, bone_idx: DWORD) -> *mut D3DXMATRIX {
    TRACE!("iface %p, bone_idx %lu.\n", iface, bone_idx);
    let mut skin: *mut d3dx9_skin_info = impl_from_ID3DXSkinInfo(iface);

    if bone_idx >= (*skin).num_bones {
        return core::ptr::null_mut();
    }

    core::ptr::addr_of_mut!((*(*skin).bones.add(bone_idx as usize)).transform)
}

unsafe extern "system" fn d3dx9_skin_info_Clone(iface: *mut ID3DXSkinInfo, skin_info: *mut *mut ID3DXSkinInfo) -> HRESULT {
    TRACE!("iface %p, skin_info %p.\n", iface, skin_info);
    let skin: *mut d3dx9_skin_info = impl_from_ID3DXSkinInfo(iface);
    let mut i: DWORD;
    let mut hr: HRESULT;

    hr = D3DXCreateSkinInfo(
        (*skin).vertex_count,
        core::ptr::addr_of_mut!((*skin).vertex_declaration) as *const D3DVERTEXELEMENT9,
        (*skin).num_bones,
        skin_info,
    );
    if hr < 0 {
        return hr;
    }

    i = 0;
    while i < (*skin).num_bones {
        let current_bone: *mut bone = (*skin).bones.add(i as usize);

        if !(*current_bone).name.is_null() {
            hr = (*(**skin_info).lpVtbl)
                .SetBoneName
                .unwrap_unchecked()(*skin_info, i, (*current_bone).name);
            if hr < 0 {
                break;
            }
        }
        hr = (*(**skin_info).lpVtbl)
            .SetBoneOffsetMatrix
            .unwrap_unchecked()(*skin_info, i, core::ptr::addr_of_mut!((*current_bone).transform));
        if hr < 0 {
            break;
        }
        if !(*current_bone).vertices.is_null() && !(*current_bone).weights.is_null() {
            hr = (*(**skin_info).lpVtbl)
                .SetBoneInfluence
                .unwrap_unchecked()(
                *skin_info,
                i,
                (*current_bone).num_influences,
                (*current_bone).vertices,
                (*current_bone).weights,
            );
            if hr < 0 {
                break;
            }
        }
        i = i.wrapping_add(1);
    }

    if hr < 0 {
        (*(**skin_info).lpVtbl)
            .Release
            .unwrap_unchecked()(*skin_info);
    }

    hr
}
unsafe extern "system" fn d3dx9_skin_info_Remap(
    iface: *mut ID3DXSkinInfo,
    vertex_count: DWORD,
    vertex_remap: *mut DWORD,
) -> HRESULT {
    FIXME!("iface %p, vertex_count %lu, vertex_remap %p stub!\n", iface, vertex_count, vertex_remap);
    E_NOTIMPL
}

unsafe extern "system" fn d3dx9_skin_info_SetFVF(iface: *mut ID3DXSkinInfo, fvf: DWORD) -> HRESULT {
    TRACE!("iface %p, fvf %#lx.\n", iface, fvf);
    let mut hr: HRESULT;
    let mut declaration: [D3DVERTEXELEMENT9; (MAX_FVF_DECL_SIZE) as _] = core::mem::zeroed();

    hr = D3DXDeclaratorFromFVF(fvf, declaration.as_mut_ptr());
    if hr < 0 {
        return hr;
    }

    (*(*iface).lpVtbl).SetDeclaration.unwrap_unchecked()(iface, declaration.as_mut_ptr())
}

unsafe extern "system" fn d3dx9_skin_info_SetDeclaration(iface: *mut ID3DXSkinInfo, declaration: *const D3DVERTEXELEMENT9) -> HRESULT {
    let skin: *mut d3dx9_skin_info = impl_from_ID3DXSkinInfo(iface);
    let mut hr: HRESULT;
    let mut count: core::ffi::c_int;

    if declaration.is_null() {
        return D3DERR_INVALIDCALL;
    }
    count = 0;
    while ((count) as u32) < MAX_FVF_DECL_SIZE - 1 && (*declaration.offset(count as isize)).Stream as core::ffi::c_int != 0xff {
        if (*declaration.offset(count as isize)).Stream as core::ffi::c_int != 0 {
            WARN!(
                b"Invalid vertex element %u; contains non-zero stream %u\n\0".as_ptr() as PCHAR,
                count,
                (*declaration.offset(count as isize)).Stream as core::ffi::c_int,
            );
            return D3DERR_INVALIDCALL;
        }
        count += 1;
    }
    count += 1;
    if (count) as u32 >= MAX_FVF_DECL_SIZE {
        WARN!(b"Declaration is too long, ignoring.\n\0".as_ptr() as PCHAR);
        return D3D_OK;
    }

    memcpy(
        core::ptr::addr_of_mut!((*skin).vertex_declaration) as *mut core::ffi::c_void,
        declaration as *const core::ffi::c_void,
        count as usize * core::mem::size_of::<D3DVERTEXELEMENT9>(),
    );

    hr = D3DXFVFFromDeclarator(
        core::ptr::addr_of_mut!((*skin).vertex_declaration) as *mut D3DVERTEXELEMENT9,
        core::ptr::addr_of_mut!((*skin).fvf),
    );
    if hr < 0 {
        (*skin).fvf = 0;
    }

    return D3D_OK;
}

unsafe extern "system" fn d3dx9_skin_info_GetFVF(iface: *mut ID3DXSkinInfo) -> DWORD {
    TRACE!("iface %p.\n", iface);
    let skin: *mut d3dx9_skin_info = impl_from_ID3DXSkinInfo(iface);

    (*skin).fvf
}

unsafe extern "system" fn d3dx9_skin_info_GetDeclaration(
    iface: *mut ID3DXSkinInfo,
    declaration: *mut D3DVERTEXELEMENT9,
) -> HRESULT {
    TRACE!("iface %p, declaration %p.\n", iface, declaration);
    let skin: *mut d3dx9_skin_info = impl_from_ID3DXSkinInfo(iface);
    let mut count: UINT = 0 as UINT;
    loop {
        let fresh = count;
        count = count.wrapping_add(1);
        if !((*skin).vertex_declaration[fresh as usize].Stream as UINT != 0xff) {
            break;
        }
    }
    memcpy(
        declaration as *mut ::core::ffi::c_void,
        &raw mut (*skin).vertex_declaration as *mut D3DVERTEXELEMENT9 as *const ::core::ffi::c_void,
        (count as usize).wrapping_mul(core::mem::size_of::<D3DVERTEXELEMENT9>()),
    );
    return D3D_OK as HRESULT;
}

unsafe extern "system" fn d3dx9_skin_info_UpdateSkinnedMesh(iface: *mut ID3DXSkinInfo, bone_transforms: *const D3DXMATRIX, bone_inv_transpose_transforms: *const D3DXMATRIX, src_vertices: *const core::ffi::c_void, dst_vertices: *mut core::ffi::c_void) -> HRESULT {
    let skin: *mut d3dx9_skin_info = impl_from_ID3DXSkinInfo(iface);
    let vertex_size: DWORD = D3DXGetDeclVertexSize(core::ptr::addr_of_mut!((*skin).vertex_declaration) as *mut D3DVERTEXELEMENT9, 0 as DWORD) as DWORD;

    TRACE!("iface %p, bone_transforms %p, bone_inv_transpose_transforms %p, src_vertices %p, dst_vertices %p.\n",
            skin, bone_transforms, bone_inv_transpose_transforms, src_vertices, dst_vertices);

    let mut i: DWORD = 0 as DWORD;
    while i < (*skin).vertex_count {
        let mut element: *const D3DVERTEXELEMENT9 = core::ptr::addr_of_mut!((*skin).vertex_declaration) as *const D3DVERTEXELEMENT9;
        while (*element).Stream as u32 != 0xff as u32 {
            let src_element: *const core::ffi::c_void = (src_vertices as *const u8).add(i.wrapping_mul(vertex_size).wrapping_add((*element).Offset as DWORD) as usize) as *const core::ffi::c_void;
            let dst_element: *mut core::ffi::c_void = (dst_vertices as *mut u8).add(i.wrapping_mul(vertex_size).wrapping_add((*element).Offset as DWORD) as usize) as *mut core::ffi::c_void;
            let element_size: DWORD = d3dx_decltype_size[(*element).Type as usize];
            let mut do_copy = false;
            match (*element).Usage as u32 {
                D3DDECLUSAGE_POSITION | D3DDECLUSAGE_NORMAL => {
                    memset(dst_element, 0 as core::ffi::c_int, element_size as usize);
                }
                D3DDECLUSAGE_TEXCOORD => {
                    do_copy = true;
                }
                _ => {
                    FIXME!(b"Unhandled usage %#x.\n\0".as_ptr() as PCHAR, (*element).Usage as u32);
                    do_copy = true;
                }
            }
            if do_copy {
                memcpy(dst_element, src_element, element_size as usize);
            }
            element = element.add(1);
        }
        i = i.wrapping_add(1);
    }

    let mut element_0: *const D3DVERTEXELEMENT9 = core::ptr::addr_of_mut!((*skin).vertex_declaration) as *const D3DVERTEXELEMENT9;
    while (*element_0).Stream as u32 != 0xff as u32 {
        if !((*element_0).Usage as u32 != D3DDECLUSAGE_POSITION as u32 && (*element_0).Usage as u32 != D3DDECLUSAGE_NORMAL as u32) {
            let mut i_0: DWORD = 0 as DWORD;
            while i_0 < (*skin).num_bones {
                let bone_ptr: *const bone = (*skin).bones.add(i_0 as usize);
                let mut j: DWORD = 0 as DWORD;
                while j < (*bone_ptr).num_influences {
                    let vertex_idx: DWORD = *(*bone_ptr).vertices.add(j as usize);
                    let weight: FLOAT = *(*bone_ptr).weights.add(j as usize);
                    let src_element_0: *const core::ffi::c_void = (src_vertices as *const u8).add(vertex_idx.wrapping_mul(vertex_size).wrapping_add((*element_0).Offset as DWORD) as usize) as *const core::ffi::c_void;
                    let dst_element_0: *mut core::ffi::c_void = (dst_vertices as *mut u8).add(vertex_idx.wrapping_mul(vertex_size).wrapping_add((*element_0).Offset as DWORD) as usize) as *mut core::ffi::c_void;
                    let dst_vec3: *mut D3DXVECTOR3 = dst_element_0 as *mut D3DXVECTOR3;
                    match (*element_0).Usage as u32 {
                        D3DDECLUSAGE_POSITION => {
                            if (*element_0).Type as u32 == D3DDECLTYPE_FLOAT3 as u32 {
                                let mut position: D3DXVECTOR3 = _D3DVECTOR { x: 0., y: 0., z: 0. };
                                D3DXVec3TransformCoord(&mut position, src_element_0 as *const D3DXVECTOR3, bone_transforms.add(i_0 as usize) as *const D3DXMATRIX);
                                (*dst_vec3).x += weight * position.x;
                                (*dst_vec3).y += weight * position.y;
                                (*dst_vec3).z += weight * position.z;
                            } else {
                                FIXME!("Unhandled position type %#x.\n", (*element_0).Type as u32);
                                return E_NOTIMPL;
                            }
                        }
                        D3DDECLUSAGE_NORMAL => {
                            let mut normal: D3DXVECTOR3 = _D3DVECTOR { x: 0., y: 0., z: 0. };
                            if (*element_0).Type as u32 != D3DDECLTYPE_FLOAT3 as u32 {
                                FIXME!("Unhandled normal type %#x.\n", (*element_0).Type as u32);
                                return E_NOTIMPL;
                            }
                            D3DXVec3TransformNormal(&mut normal, src_element_0 as *const D3DXVECTOR3, if !bone_inv_transpose_transforms.is_null() {
                                bone_inv_transpose_transforms.add(i_0 as usize) as *const D3DXMATRIX
                            } else {
                                bone_transforms.add(i_0 as usize) as *const D3DXMATRIX
                            });
                            (*dst_vec3).x += weight * normal.x;
                            (*dst_vec3).y += weight * normal.y;
                            (*dst_vec3).z += weight * normal.z;
                        }
                        _ => {}
                    }
                    j = j.wrapping_add(1);
                }
                i_0 = i_0.wrapping_add(1);
            }
        }
        element_0 = element_0.add(1);
    }
    return D3D_OK;
}
unsafe extern "system" fn d3dx9_skin_info_ConvertToBlendedMesh(
    iface: *mut ID3DXSkinInfo,
    mesh_in: *mut ID3DXMesh,
    options: DWORD,
    adjacency_in: *const DWORD,
    adjacency_out: *mut DWORD,
    face_remap: *mut DWORD,
    vertex_remap: *mut *mut ID3DXBuffer,
    max_face_influences: *mut DWORD,
    bone_combination_count: *mut DWORD,
    bone_combination_table: *mut *mut ID3DXBuffer,
    mesh_out: *mut *mut ID3DXMesh,
) -> HRESULT {
    FIXME!("iface %p, mesh_in %p, options %#lx, adjacency_in %p, adjacency_out %p, face_remap %p, vertex_remap %p, max_face_influences %p, bone_combination_count %p, bone_combination_table %p, mesh_out %p stub!\n", iface, mesh_in, options, adjacency_in, adjacency_out, face_remap, vertex_remap, max_face_influences, bone_combination_count, bone_combination_table, mesh_out);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx9_skin_info_ConvertToIndexedBlendedMesh(
    iface: *mut ID3DXSkinInfo,
    mesh_in: *mut ID3DXMesh,
    options: DWORD,
    palette_size: DWORD,
    adjacency_in: *const DWORD,
    adjacency_out: *mut DWORD,
    face_remap: *mut DWORD,
    vertex_remap: *mut *mut ID3DXBuffer,
    max_vertex_influences: *mut DWORD,
    bone_combination_count: *mut DWORD,
    bone_combination_table: *mut *mut ID3DXBuffer,
    mesh_out: *mut *mut ID3DXMesh,
) -> HRESULT {
    FIXME!("iface %p, mesh_in %p, options %#lx, palette_size %lu, adjacency_in %p, adjacency_out %p, face_remap %p, vertex_remap %p, max_vertex_influences %p, bone_combination_count %p, bone_combination_table %p, mesh_out %p stub!\n", iface, mesh_in, options, palette_size, adjacency_in, adjacency_out, face_remap, vertex_remap, max_vertex_influences, bone_combination_count, bone_combination_table, mesh_out);
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCreateSkinInfo(
    vertex_count: DWORD,
    declaration: *const D3DVERTEXELEMENT9,
    bone_count: DWORD,
    skin_info: *mut *mut ID3DXSkinInfo,
) -> HRESULT {
    TRACE!("vertex_count %lu, declaration %p, bone_count %lu, skin_info %p.\n",
            vertex_count, declaration, bone_count, skin_info);
    let mut hr: HRESULT;
    static empty_declaration: D3DVERTEXELEMENT9 = D3DDECL_END();
    let mut object: *mut d3dx9_skin_info = core::ptr::null_mut();

    if skin_info.is_null() || declaration.is_null() {
        return D3DERR_INVALIDCALL;
    }

    object = calloc(
        1 as size_t,
        core::mem::size_of::<d3dx9_skin_info>() as size_t,
    ) as *mut d3dx9_skin_info;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).ID3DXSkinInfo_iface.lpVtbl =
        core::ptr::addr_of!(d3dx9_skin_info_vtbl) as *const ID3DXSkinInfoVtbl;
    (*object).ref_ = 1 as LONG;
    (*object).vertex_count = vertex_count;
    (*object).num_bones = bone_count;
    (*object).vertex_declaration[0 as usize] = empty_declaration;
    (*object).fvf = 0 as DWORD;

    (*object).bones = calloc(
        bone_count as size_t,
        core::mem::size_of::<bone>() as size_t,
    ) as *mut bone;

    'error: {
        if (*object).bones.is_null() {
            hr = E_OUTOFMEMORY;
            break 'error;
        }

        hr = d3dx9_skin_info_SetDeclaration(
            core::ptr::addr_of_mut!((*object).ID3DXSkinInfo_iface),
            declaration,
        );
        if hr < 0 {
            break 'error;
        }

        *skin_info = core::ptr::addr_of_mut!((*object).ID3DXSkinInfo_iface);

        return D3D_OK;
    }

    free((*object).bones as *mut core::ffi::c_void);
    free(object as *mut core::ffi::c_void);
    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCreateSkinInfoFVF(
    vertex_count: DWORD,
    fvf: DWORD,
    bone_count: DWORD,
    skin_info: *mut *mut ID3DXSkinInfo,
) -> HRESULT {
    TRACE!("vertex_count %lu, fvf %#lx, bone_count %lu, skin_info %p.\n",
            vertex_count, fvf, bone_count, skin_info);
    let mut hr: HRESULT;
    let mut declaration: [D3DVERTEXELEMENT9; (MAX_FVF_DECL_SIZE) as _] = core::mem::zeroed();

    hr = D3DXDeclaratorFromFVF(fvf, declaration.as_mut_ptr());
    if hr < 0 {
        return hr;
    }

    return D3DXCreateSkinInfo(vertex_count, declaration.as_ptr(), bone_count, skin_info);
}

// COM vtable tables — generated from skin.c by vtbl_gen.py
/// skin.c:525 `static const ID3DXSkinInfoVtbl d3dx9_skin_info_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3dx9_skin_info_vtbl: ID3DXSkinInfoVtbl = ID3DXSkinInfoVtbl {
    QueryInterface: Some(d3dx9_skin_info_QueryInterface),
    AddRef: Some(d3dx9_skin_info_AddRef),
    Release: Some(d3dx9_skin_info_Release),
    SetBoneInfluence: Some(d3dx9_skin_info_SetBoneInfluence),
    SetBoneVertexInfluence: Some(d3dx9_skin_info_SetBoneVertexInfluence),
    GetNumBoneInfluences: Some(d3dx9_skin_info_GetNumBoneInfluences),
    GetBoneInfluence: Some(d3dx9_skin_info_GetBoneInfluence),
    GetBoneVertexInfluence: Some(d3dx9_skin_info_GetBoneVertexInfluence),
    GetMaxVertexInfluences: Some(d3dx9_skin_info_GetMaxVertexInfluences),
    GetNumBones: Some(d3dx9_skin_info_GetNumBones),
    FindBoneVertexInfluenceIndex: Some(d3dx9_skin_info_FindBoneVertexInfluenceIndex),
    GetMaxFaceInfluences: Some(d3dx9_skin_info_GetMaxFaceInfluences),
    SetMinBoneInfluence: Some(d3dx9_skin_info_SetMinBoneInfluence),
    GetMinBoneInfluence: Some(d3dx9_skin_info_GetMinBoneInfluence),
    SetBoneName: Some(d3dx9_skin_info_SetBoneName),
    GetBoneName: Some(d3dx9_skin_info_GetBoneName),
    SetBoneOffsetMatrix: Some(d3dx9_skin_info_SetBoneOffsetMatrix),
    GetBoneOffsetMatrix: Some(d3dx9_skin_info_GetBoneOffsetMatrix),
    Clone: Some(d3dx9_skin_info_Clone),
    Remap: Some(d3dx9_skin_info_Remap),
    SetFVF: Some(d3dx9_skin_info_SetFVF),
    SetDeclaration: Some(d3dx9_skin_info_SetDeclaration),
    GetFVF: Some(d3dx9_skin_info_GetFVF),
    GetDeclaration: Some(d3dx9_skin_info_GetDeclaration),
    UpdateSkinnedMesh: Some(d3dx9_skin_info_UpdateSkinnedMesh),
    ConvertToBlendedMesh: Some(d3dx9_skin_info_ConvertToBlendedMesh),
    ConvertToIndexedBlendedMesh: Some(d3dx9_skin_info_ConvertToIndexedBlendedMesh),
};


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * Skin Info operations specific to D3DX9.
//  *
//  * Copyright (C) 2011 Dylan Smith
//  * Copyright (C) 2013 Christian Costa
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
// struct bone
// {
//     char *name;
//     D3DXMATRIX transform;
//     DWORD num_influences;
//     DWORD *vertices;
//     FLOAT *weights;
// };
//
// struct d3dx9_skin_info
// {
//     ID3DXSkinInfo ID3DXSkinInfo_iface;
//     LONG ref;
//
//     DWORD fvf;
//     D3DVERTEXELEMENT9 vertex_declaration[MAX_FVF_DECL_SIZE];
//     DWORD vertex_count;
//     DWORD num_bones;
//     struct bone *bones;
// };
//
// static inline struct d3dx9_skin_info *impl_from_ID3DXSkinInfo(ID3DXSkinInfo *iface)
// {
//     return CONTAINING_RECORD(iface, struct d3dx9_skin_info, ID3DXSkinInfo_iface);
// }
//
// static HRESULT WINAPI d3dx9_skin_info_QueryInterface(ID3DXSkinInfo *iface, REFIID riid, void **out)
// {
//     TRACE("iface %p, riid %s, out %p.\n", iface, debugstr_guid(riid), out);
//
//     if (IsEqualGUID(riid, &IID_IUnknown) || IsEqualGUID(riid, &IID_ID3DXSkinInfo))
//     {
//         IUnknown_AddRef(iface);
//         *out = iface;
//         return D3D_OK;
//     }
//
//     WARN("%s not implemented, returning E_NOINTERFACE\n", debugstr_guid(riid));
//
//     return E_NOINTERFACE;
// }
//
// static ULONG WINAPI d3dx9_skin_info_AddRef(ID3DXSkinInfo *iface)
// {
//     struct d3dx9_skin_info *skin = impl_from_ID3DXSkinInfo(iface);
//     ULONG refcount = InterlockedIncrement(&skin->ref);
//
//     TRACE("%p increasing refcount to %lu.\n", skin, refcount);
//
//     return refcount;
// }
//
// static ULONG WINAPI d3dx9_skin_info_Release(ID3DXSkinInfo *iface)
// {
//     struct d3dx9_skin_info *skin = impl_from_ID3DXSkinInfo(iface);
//     ULONG refcount = InterlockedDecrement(&skin->ref);
//
//     TRACE("%p decreasing refcount to %lu.\n", skin, refcount);
//
//     if (!refcount)
//     {
//         DWORD i;
//
//         for (i = 0; i < skin->num_bones; ++i)
//         {
//             free(skin->bones[i].name);
//             free(skin->bones[i].vertices);
//             free(skin->bones[i].weights);
//         }
//         free(skin->bones);
//         free(skin);
//     }
//
//     return refcount;
// }
//
// static HRESULT WINAPI d3dx9_skin_info_SetBoneInfluence(ID3DXSkinInfo *iface,
//         DWORD bone_num, DWORD num_influences, const DWORD *vertices, const float *weights)
// {
//     struct d3dx9_skin_info *skin = impl_from_ID3DXSkinInfo(iface);
//     struct bone *bone;
//     DWORD *new_vertices = NULL;
//     FLOAT *new_weights = NULL;
//
//     TRACE("iface %p, bone_num %lu, num_influences %lu, vertices %p, weights %p.\n",
//             iface, bone_num, num_influences, vertices, weights);
//
//     if (bone_num >= skin->num_bones || !vertices || !weights)
//         return D3DERR_INVALIDCALL;
//
//     if (num_influences) {
//         new_vertices = malloc(num_influences * sizeof(*vertices));
//         if (!new_vertices)
//             return E_OUTOFMEMORY;
//         new_weights = malloc(num_influences * sizeof(*weights));
//         if (!new_weights) {
//             free(new_vertices);
//             return E_OUTOFMEMORY;
//         }
//         memcpy(new_vertices, vertices, num_influences * sizeof(*vertices));
//         memcpy(new_weights, weights, num_influences * sizeof(*weights));
//     }
//     bone = &skin->bones[bone_num];
//     bone->num_influences = num_influences;
//     free(bone->vertices);
//     free(bone->weights);
//     bone->vertices = new_vertices;
//     bone->weights = new_weights;
//
//     return D3D_OK;
// }
//
// static HRESULT WINAPI d3dx9_skin_info_SetBoneVertexInfluence(ID3DXSkinInfo *iface,
//         DWORD bone_idx, DWORD influence_idx, float weight)
// {
//     FIXME("iface %p, bone_idx %lu, influence_idx %lu, weight %.8e stub!\n",
//             iface, bone_idx, influence_idx, weight);
//
//     return E_NOTIMPL;
// }
//
// static DWORD WINAPI d3dx9_skin_info_GetNumBoneInfluences(ID3DXSkinInfo *iface, DWORD bone_idx)
// {
//     struct d3dx9_skin_info *skin = impl_from_ID3DXSkinInfo(iface);
//
//     TRACE("iface %p, bone_idx %lu.\n", iface, bone_idx);
//
//     if (bone_idx >= skin->num_bones)
//         return 0;
//
//     return skin->bones[bone_idx].num_influences;
// }
//
// static HRESULT WINAPI d3dx9_skin_info_GetBoneInfluence(ID3DXSkinInfo *iface,
//         DWORD bone_idx, DWORD *vertices, float *weights)
// {
//     struct d3dx9_skin_info *skin = impl_from_ID3DXSkinInfo(iface);
//     struct bone *bone;
//
//     TRACE("iface %p, bone_idx %lu, vertices %p, weights %p.\n",
//             iface, bone_idx, vertices, weights);
//
//     if (bone_idx >= skin->num_bones || !vertices)
//         return D3DERR_INVALIDCALL;
//
//     bone = &skin->bones[bone_idx];
//     if (!bone->num_influences)
//         return D3D_OK;
//
//     memcpy(vertices, bone->vertices, bone->num_influences * sizeof(*vertices));
//     if (weights)
//         memcpy(weights, bone->weights, bone->num_influences * sizeof(*weights));
//
//     return D3D_OK;
// }
//
// static HRESULT WINAPI d3dx9_skin_info_GetBoneVertexInfluence(ID3DXSkinInfo *iface,
//         DWORD bone_idx, DWORD influence_idx, float *weight, DWORD *vertex_idx)
// {
//     FIXME("iface %p, bone_idx %lu, influence_idx %lu, weight %p, vertex_idx %p stub!\n",
//             iface, bone_idx, influence_idx, weight, vertex_idx);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI d3dx9_skin_info_GetMaxVertexInfluences(ID3DXSkinInfo *iface, DWORD *max_vertex_influences)
// {
//     FIXME("iface %p, max_vertex_influences %p stub!\n", iface, max_vertex_influences);
//
//     return E_NOTIMPL;
// }
//
// static DWORD WINAPI d3dx9_skin_info_GetNumBones(ID3DXSkinInfo *iface)
// {
//     struct d3dx9_skin_info *skin = impl_from_ID3DXSkinInfo(iface);
//
//     TRACE("iface %p.\n", iface);
//
//     return skin->num_bones;
// }
//
// static HRESULT WINAPI d3dx9_skin_info_FindBoneVertexInfluenceIndex(ID3DXSkinInfo *iface,
//         DWORD bone_idx, DWORD vertex_idx, DWORD *influence_idx)
// {
//     FIXME("iface %p, bone_idx %lu, vertex_idx %lu, influence_idx %p stub!\n",
//             iface, bone_idx, vertex_idx, influence_idx);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI d3dx9_skin_info_GetMaxFaceInfluences(struct ID3DXSkinInfo *iface,
//         struct IDirect3DIndexBuffer9 *index_buffer, DWORD face_count, DWORD *max_face_influences)
// {
//     FIXME("iface %p, index_buffer %p, face_count %lu, max_face_influences %p stub!\n",
//             iface, index_buffer, face_count, max_face_influences);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI d3dx9_skin_info_SetMinBoneInfluence(ID3DXSkinInfo *iface, float min_influence)
// {
//     FIXME("iface %p, min_influence %.8e stub!\n", iface, min_influence);
//
//     return E_NOTIMPL;
// }
//
// static float WINAPI d3dx9_skin_info_GetMinBoneInfluence(ID3DXSkinInfo *iface)
// {
//     FIXME("iface %p stub!\n", iface);
//
//     return 0.0f;
// }
//
// static HRESULT WINAPI d3dx9_skin_info_SetBoneName(ID3DXSkinInfo *iface, DWORD bone_idx, const char *name)
// {
//     struct d3dx9_skin_info *skin = impl_from_ID3DXSkinInfo(iface);
//     char *new_name;
//
//     TRACE("iface %p, bone_idx %lu, name %s.\n", iface, bone_idx, debugstr_a(name));
//
//     if (bone_idx >= skin->num_bones || !name)
//         return D3DERR_INVALIDCALL;
//
//     new_name = strdup(name);
//     if (!new_name)
//         return E_OUTOFMEMORY;
//     free(skin->bones[bone_idx].name);
//     skin->bones[bone_idx].name = new_name;
//
//     return D3D_OK;
// }
//
// static const char *  d3dx9_skin_info_GetBoneName(ID3DXSkinInfo *iface, DWORD bone_idx)
// {
//     struct d3dx9_skin_info *skin = impl_from_ID3DXSkinInfo(iface);
//
//     TRACE("iface %p, bone_idx %lu.\n", iface, bone_idx);
//
//     if (bone_idx >= skin->num_bones)
//         return NULL;
//
//     return skin->bones[bone_idx].name;
// }
//
// static HRESULT WINAPI d3dx9_skin_info_SetBoneOffsetMatrix(ID3DXSkinInfo *iface,
//         DWORD bone_idx, const D3DXMATRIX *bone_transform)
// {
//     struct d3dx9_skin_info *skin = impl_from_ID3DXSkinInfo(iface);
//
//     TRACE("iface %p, bone_idx %lu, bone_transform %p.\n", iface, bone_idx, bone_transform);
//
//     if (bone_idx >= skin->num_bones || !bone_transform)
//         return D3DERR_INVALIDCALL;
//
//     skin->bones[bone_idx].transform = *bone_transform;
//     return D3D_OK;
// }
//
// static D3DXMATRIX *  d3dx9_skin_info_GetBoneOffsetMatrix(ID3DXSkinInfo *iface, DWORD bone_idx)
// {
//     struct d3dx9_skin_info *skin = impl_from_ID3DXSkinInfo(iface);
//
//     TRACE("iface %p, bone_idx %lu.\n", iface, bone_idx);
//
//     if (bone_idx >= skin->num_bones)
//         return NULL;
//
//     return &skin->bones[bone_idx].transform;
// }
//
// static HRESULT WINAPI d3dx9_skin_info_Clone(ID3DXSkinInfo *iface, ID3DXSkinInfo **skin_info)
// {
//     struct d3dx9_skin_info *skin = impl_from_ID3DXSkinInfo(iface);
//     unsigned int i;
//     HRESULT hr;
//
//     TRACE("iface %p, skin_info %p.\n", iface, skin_info);
//
//     if (FAILED(hr = D3DXCreateSkinInfo(skin->vertex_count, skin->vertex_declaration, skin->num_bones, skin_info)))
//         return hr;
//
//     for (i = 0; i < skin->num_bones; ++i)
//     {
//         struct bone *current_bone = &skin->bones[i];
//
//         if (current_bone->name && FAILED(hr = (*skin_info)->lpVtbl->SetBoneName(*skin_info, i, current_bone->name)))
//             break;
//         if (FAILED(hr = (*skin_info)->lpVtbl->SetBoneOffsetMatrix(*skin_info, i, &current_bone->transform)))
//             break;
//         if (current_bone->vertices && current_bone->weights
//                 && FAILED(hr = (*skin_info)->lpVtbl->SetBoneInfluence(*skin_info, i, current_bone->num_influences,
//                 current_bone->vertices, current_bone->weights)))
//             break;
//     }
//
//     if (FAILED(hr))
//         (*skin_info)->lpVtbl->Release(*skin_info);
//
//     return hr;
// }
//
// static HRESULT WINAPI d3dx9_skin_info_Remap(ID3DXSkinInfo *iface, DWORD vertex_count, DWORD *vertex_remap)
// {
//     FIXME("iface %p, vertex_count %lu, vertex_remap %p stub!\n", iface, vertex_count, vertex_remap);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI d3dx9_skin_info_SetFVF(ID3DXSkinInfo *iface, DWORD fvf)
// {
//     HRESULT hr;
//     D3DVERTEXELEMENT9 declaration[MAX_FVF_DECL_SIZE];
//
//     TRACE("iface %p, fvf %#lx.\n", iface, fvf);
//
//     hr = D3DXDeclaratorFromFVF(fvf, declaration);
//     if (FAILED(hr)) return hr;
//
//     return iface->lpVtbl->SetDeclaration(iface, declaration);
// }
//
// static HRESULT WINAPI d3dx9_skin_info_SetDeclaration(ID3DXSkinInfo *iface, const D3DVERTEXELEMENT9 *declaration)
// {
//     struct d3dx9_skin_info *skin = impl_from_ID3DXSkinInfo(iface);
//     HRESULT hr;
//     int count;
//
//     TRACE("iface %p, declaration %p.\n", iface, declaration);
//
//     if (!declaration)
//         return D3DERR_INVALIDCALL;
//     for (count = 0; count < MAX_FVF_DECL_SIZE - 1 && declaration[count].Stream != 0xff; count++) {
//         if (declaration[count].Stream != 0) {
//             WARN("Invalid vertex element %u; contains non-zero stream %u\n",
//                  count, declaration[count].Stream);
//             return D3DERR_INVALIDCALL;
//         }
//     }
//     count++;
//     if (count >= MAX_FVF_DECL_SIZE)
//     {
//         WARN("Declaration is too long, ignoring.\n");
//         return D3D_OK;
//     }
//
//     memcpy(skin->vertex_declaration, declaration, count * sizeof(*declaration));
//
//     if (FAILED(hr = D3DXFVFFromDeclarator(skin->vertex_declaration, &skin->fvf)))
//         skin->fvf = 0;
//
//     return D3D_OK;
// }
//
// static DWORD WINAPI d3dx9_skin_info_GetFVF(ID3DXSkinInfo *iface)
// {
//     struct d3dx9_skin_info *skin = impl_from_ID3DXSkinInfo(iface);
//
//     TRACE("iface %p.\n", iface);
//
//     return skin->fvf;
// }
//
// static HRESULT WINAPI d3dx9_skin_info_GetDeclaration(ID3DXSkinInfo *iface,
//         D3DVERTEXELEMENT9 declaration[MAX_FVF_DECL_SIZE])
// {
//     struct d3dx9_skin_info *skin = impl_from_ID3DXSkinInfo(iface);
//     UINT count = 0;
//
//     TRACE("iface %p, declaration %p.\n", iface, declaration);
//
//     while (skin->vertex_declaration[count++].Stream != 0xff);
//     memcpy(declaration, skin->vertex_declaration, count * sizeof(declaration[0]));
//     return D3D_OK;
// }
//
// static HRESULT WINAPI d3dx9_skin_info_UpdateSkinnedMesh(ID3DXSkinInfo *iface, const D3DXMATRIX *bone_transforms,
//         const D3DXMATRIX *bone_inv_transpose_transforms, const void *src_vertices, void *dst_vertices)
// {
//     struct d3dx9_skin_info *skin = impl_from_ID3DXSkinInfo(iface);
//     DWORD vertex_size = D3DXGetDeclVertexSize(skin->vertex_declaration, 0);
//
//     TRACE("iface %p, bone_transforms %p, bone_inv_transpose_transforms %p, src_vertices %p, dst_vertices %p.\n",
//             skin, bone_transforms, bone_inv_transpose_transforms, src_vertices, dst_vertices);
//
//     for (unsigned int i = 0; i < skin->vertex_count; ++i)
//     {
//         for (const D3DVERTEXELEMENT9 *element = skin->vertex_declaration; element->Stream != 0xff; ++element)
//         {
//             const void *src_element = (uint8_t *)src_vertices + (i * vertex_size) + element->Offset;
//             void *dst_element = (uint8_t *)dst_vertices + (i * vertex_size) + element->Offset;
//             unsigned int element_size = d3dx_decltype_size[element->Type];
//
//             switch (element->Usage)
//             {
//                 case D3DDECLUSAGE_POSITION:
//                 case D3DDECLUSAGE_NORMAL:
//                     memset(dst_element, 0, element_size);
//                     break;
//
//                 default:
//                     FIXME("Unhandled usage %#x.\n", element->Usage);
//                     /* fall through */
//                 case D3DDECLUSAGE_TEXCOORD:
//                     memcpy(dst_element, src_element, element_size);
//                     break;
//             }
//         }
//     }
//
//     for (const D3DVERTEXELEMENT9 *element = skin->vertex_declaration; element->Stream != 0xff; ++element)
//     {
//         if (element->Usage != D3DDECLUSAGE_POSITION && element->Usage != D3DDECLUSAGE_NORMAL)
//             continue;
//
//         for (unsigned int i = 0; i < skin->num_bones; ++i)
//         {
//             const struct bone *bone = &skin->bones[i];
//
//             for (unsigned int j = 0; j < bone->num_influences; ++j)
//             {
//                 unsigned int vertex_idx = bone->vertices[j];
//                 float weight = bone->weights[j];
//
//                 const void *src_element = (uint8_t *)src_vertices + (vertex_idx * vertex_size) + element->Offset;
//                 void *dst_element = (uint8_t *)dst_vertices + (vertex_idx * vertex_size) + element->Offset;
//                 D3DXVECTOR3 *dst_vec3 = dst_element;
//
//                 switch (element->Usage)
//                 {
//                     case D3DDECLUSAGE_POSITION:
//                         if (element->Type == D3DDECLTYPE_FLOAT3)
//                         {
//                             D3DXVECTOR3 position;
//
//                             D3DXVec3TransformCoord(&position, src_element, &bone_transforms[i]);
//                             dst_vec3->x += weight * position.x;
//                             dst_vec3->y += weight * position.y;
//                             dst_vec3->z += weight * position.z;
//                         }
//                         else
//                         {
//                             FIXME("Unhandled position type %#x.\n", element->Type);
//                             return E_NOTIMPL;
//                         }
//                         break;
//
//                     case D3DDECLUSAGE_NORMAL:
//                     {
//                         D3DXVECTOR3 normal;
//
//                         if (element->Type != D3DDECLTYPE_FLOAT3)
//                         {
//                             FIXME("Unhandled normal type %#x.\n", element->Type);
//                             return E_NOTIMPL;
//                         }
//
//                         D3DXVec3TransformNormal(&normal, src_element, bone_inv_transpose_transforms
//                                 ? &bone_inv_transpose_transforms[i] : &bone_transforms[i]);
//                         dst_vec3->x += weight * normal.x;
//                         dst_vec3->y += weight * normal.y;
//                         dst_vec3->z += weight * normal.z;
//                         break;
//                     }
//                 }
//             }
//         }
//     }
//
//     return D3D_OK;
// }
//
// static HRESULT WINAPI d3dx9_skin_info_ConvertToBlendedMesh(ID3DXSkinInfo *iface, ID3DXMesh *mesh_in,
//         DWORD options, const DWORD *adjacency_in, DWORD *adjacency_out, DWORD *face_remap,
//         ID3DXBuffer **vertex_remap, DWORD *max_face_influences, DWORD *bone_combination_count,
//         ID3DXBuffer **bone_combination_table, ID3DXMesh **mesh_out)
// {
//     FIXME("iface %p, mesh_in %p, options %#lx, adjacency_in %p, adjacency_out %p, face_remap %p, vertex_remap %p, "
//             "max_face_influences %p, bone_combination_count %p, bone_combination_table %p, mesh_out %p stub!\n",
//             iface, mesh_in, options, adjacency_in, adjacency_out, face_remap, vertex_remap,
//             max_face_influences, bone_combination_count, bone_combination_table, mesh_out);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI d3dx9_skin_info_ConvertToIndexedBlendedMesh(ID3DXSkinInfo *iface, ID3DXMesh *mesh_in,
//         DWORD options, DWORD palette_size, const DWORD *adjacency_in, DWORD *adjacency_out, DWORD *face_remap,
//         ID3DXBuffer **vertex_remap, DWORD *max_vertex_influences, DWORD *bone_combination_count,
//         ID3DXBuffer **bone_combination_table, ID3DXMesh **mesh_out)
// {
//     FIXME("iface %p, mesh_in %p, options %#lx, palette_size %lu, adjacency_in %p, adjacency_out %p, "
//             "face_remap %p, vertex_remap %p, max_vertex_influences %p, bone_combination_count %p, "
//             "bone_combination_table %p, mesh_out %p stub!\n",
//             iface, mesh_in, options, palette_size, adjacency_in, adjacency_out, face_remap, vertex_remap,
//             max_vertex_influences, bone_combination_count, bone_combination_table, mesh_out);
//
//     return E_NOTIMPL;
// }
//
// static const struct ID3DXSkinInfoVtbl d3dx9_skin_info_vtbl =
// {
//     d3dx9_skin_info_QueryInterface,
//     d3dx9_skin_info_AddRef,
//     d3dx9_skin_info_Release,
//     d3dx9_skin_info_SetBoneInfluence,
//     d3dx9_skin_info_SetBoneVertexInfluence,
//     d3dx9_skin_info_GetNumBoneInfluences,
//     d3dx9_skin_info_GetBoneInfluence,
//     d3dx9_skin_info_GetBoneVertexInfluence,
//     d3dx9_skin_info_GetMaxVertexInfluences,
//     d3dx9_skin_info_GetNumBones,
//     d3dx9_skin_info_FindBoneVertexInfluenceIndex,
//     d3dx9_skin_info_GetMaxFaceInfluences,
//     d3dx9_skin_info_SetMinBoneInfluence,
//     d3dx9_skin_info_GetMinBoneInfluence,
//     d3dx9_skin_info_SetBoneName,
//     d3dx9_skin_info_GetBoneName,
//     d3dx9_skin_info_SetBoneOffsetMatrix,
//     d3dx9_skin_info_GetBoneOffsetMatrix,
//     d3dx9_skin_info_Clone,
//     d3dx9_skin_info_Remap,
//     d3dx9_skin_info_SetFVF,
//     d3dx9_skin_info_SetDeclaration,
//     d3dx9_skin_info_GetFVF,
//     d3dx9_skin_info_GetDeclaration,
//     d3dx9_skin_info_UpdateSkinnedMesh,
//     d3dx9_skin_info_ConvertToBlendedMesh,
//     d3dx9_skin_info_ConvertToIndexedBlendedMesh,
// };
//
// HRESULT WINAPI D3DXCreateSkinInfo(DWORD vertex_count, const D3DVERTEXELEMENT9 *declaration,
//         DWORD bone_count, ID3DXSkinInfo **skin_info)
// {
//     HRESULT hr;
//     static const D3DVERTEXELEMENT9 empty_declaration = D3DDECL_END();
//     struct d3dx9_skin_info *object = NULL;
//
//     TRACE("vertex_count %lu, declaration %p, bone_count %lu, skin_info %p.\n",
//             vertex_count, declaration, bone_count, skin_info);
//
//     if (!skin_info || !declaration)
//         return D3DERR_INVALIDCALL;
//
//     object = calloc(1, sizeof(*object));
//     if (!object)
//         return E_OUTOFMEMORY;
//
//     object->ID3DXSkinInfo_iface.lpVtbl = &d3dx9_skin_info_vtbl;
//     object->ref = 1;
//     object->vertex_count = vertex_count;
//     object->num_bones = bone_count;
//     object->vertex_declaration[0] = empty_declaration;
//     object->fvf = 0;
//
//     object->bones = calloc(bone_count, sizeof(*object->bones));
//     if (!object->bones) {
//         hr = E_OUTOFMEMORY;
//         goto error;
//     }
//
//     if (FAILED(hr = d3dx9_skin_info_SetDeclaration(&object->ID3DXSkinInfo_iface, declaration)))
//         goto error;
//
//     *skin_info = &object->ID3DXSkinInfo_iface;
//
//     return D3D_OK;
// error:
//     free(object->bones);
//     free(object);
//     return hr;
// }
//
// HRESULT WINAPI D3DXCreateSkinInfoFVF(DWORD vertex_count, DWORD fvf, DWORD bone_count, ID3DXSkinInfo **skin_info)
// {
//     HRESULT hr;
//     D3DVERTEXELEMENT9 declaration[MAX_FVF_DECL_SIZE];
//
//     TRACE("vertex_count %lu, fvf %#lx, bone_count %lu, skin_info %p.\n",
//             vertex_count, fvf, bone_count, skin_info);
//
//     hr = D3DXDeclaratorFromFVF(fvf, declaration);
//     if (FAILED(hr))
//         return hr;
//
//     return D3DXCreateSkinInfo(vertex_count, declaration, bone_count, skin_info);
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
