// rustconv-assembly: whole-tu
use crate::prelude::*;
use crate::d3dx9_36::math::D3DXMatrixOrthoOffCenterLH;
use crate::d3dx9_36::math::D3DXVec3TransformCoordArray;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
#[repr(C)]
pub struct sprite_vertex {
    pub pos: D3DXVECTOR3,
    pub col: DWORD,
    pub tex: D3DXVECTOR2,
}
pub type Psprite_vertex = *mut sprite_vertex;

#[repr(C)]
pub struct sprite {
    pub texture: *mut IDirect3DTexture9,
    pub texw: UINT,
    pub texh: UINT,
    pub rect: RECT,
    pub center: D3DXVECTOR3,
    pub pos: D3DXVECTOR3,
    pub color: D3DCOLOR,
    pub transform: D3DXMATRIX,
}
pub type Psprite = *mut sprite;

#[repr(C)]
pub struct d3dx9_sprite {
    pub ID3DXSprite_iface: ID3DXSprite,
    pub ref_: LONG,
    pub device: *mut IDirect3DDevice9,
    pub vdecl: *mut IDirect3DVertexDeclaration9,
    pub stateblock: *mut IDirect3DStateBlock9,
    pub transform: D3DXMATRIX,
    pub view: D3DXMATRIX,
    pub flags: DWORD,
    pub ready: BOOL,
    pub texfilter_caps: DWORD,
    pub maxanisotropy: DWORD,
    pub alphacmp_caps: DWORD,
    pub sprites: *mut sprite,
    pub sprite_count: i32,
    pub allocated_sprites: i32,
}
pub type Pd3dx9_sprite = *mut d3dx9_sprite;

pub const D3DXSPRITE_FLAGLIMIT: i32 = 511;
unsafe extern "C" fn impl_from_ID3DXSprite(iface: *mut ID3DXSprite) -> *mut d3dx9_sprite {
    CONTAINING_RECORD!(iface, d3dx9_sprite, ID3DXSprite_iface)
}

unsafe extern "system" fn d3dx9_sprite_QueryInterface(
    iface: *mut ID3DXSprite,
    riid: REFIID,
    out: *mut *mut core::ffi::c_void,
) -> HRESULT {
    if IsEqualGUID!(riid, &IID_ID3DXSprite) != false
        || IsEqualGUID!(riid, &IID_IUnknown) != false
    {
        IUnknown_AddRef(iface as *mut _);
        *out = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!(
        b"%s not implemented, returning E_NOINTERFACE.\n\0".as_ptr() as *const core::ffi::c_char,
        debugstr_guid(riid as *const _GUID),
    );

    *out = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn d3dx9_sprite_AddRef(iface: *mut ID3DXSprite) -> ULONG {
    let sprite: *mut d3dx9_sprite = impl_from_ID3DXSprite(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*sprite).ref_)) as ULONG;

    refcount
}
unsafe extern "system" fn d3dx9_sprite_Release(iface: *mut ID3DXSprite) -> ULONG {
    let sprite: *mut d3dx9_sprite = impl_from_ID3DXSprite(iface);
    let refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*sprite).ref_)) as ULONG;

    if refcount == 0 {
        if !(*sprite).sprites.is_null() {
            let mut i: core::ffi::c_int;

            if ((*sprite).flags & D3DXSPRITE_DO_NOT_ADDREF_TEXTURE) == 0 {
                i = 0;
                while i < (*sprite).sprite_count {
                    if !(*(*sprite).sprites.offset(i as isize)).texture.is_null() {
                        IDirect3DTexture9_Release((*(*sprite).sprites.offset(i as isize)).texture);
                    }
                    i += 1;
                }
            }

            free((*sprite).sprites as *mut core::ffi::c_void);
        }

        if !(*sprite).stateblock.is_null() {
            IDirect3DStateBlock9_Release((*sprite).stateblock);
        }
        if !(*sprite).vdecl.is_null() {
            IDirect3DVertexDeclaration9_Release((*sprite).vdecl);
        }
        if !(*sprite).device.is_null() {
            IDirect3DDevice9_Release((*sprite).device);
        }
        free(sprite as *mut core::ffi::c_void);
    }

    refcount
}

unsafe extern "system" fn d3dx9_sprite_GetDevice(iface: *mut ID3DXSprite, device: *mut *mut IDirect3DDevice9) -> HRESULT {
    let sprite: *mut d3dx9_sprite = impl_from_ID3DXSprite(iface);
    if device.is_null() {
        return D3DERR_INVALIDCALL;
    }
    *device = (*sprite).device;
    IDirect3DDevice9_AddRef((*sprite).device);
    D3D_OK
}

unsafe extern "system" fn d3dx9_sprite_GetTransform(iface: *mut ID3DXSprite, transform: *mut D3DXMATRIX) -> HRESULT {
    let sprite: *mut d3dx9_sprite = impl_from_ID3DXSprite(iface);

    if transform.is_null() {
        return D3DERR_INVALIDCALL;
    }
    *transform = (*sprite).transform;

    D3D_OK
}

unsafe extern "system" fn d3dx9_sprite_SetTransform(iface: *mut ID3DXSprite, transform: *const D3DXMATRIX) -> HRESULT {
    let sprite: *mut d3dx9_sprite = impl_from_ID3DXSprite(iface);

    if transform.is_null() {
        return D3DERR_INVALIDCALL;
    }
    (*sprite).transform = *transform;

    return D3D_OK;
}
unsafe extern "system" fn d3dx9_sprite_SetWorldViewRH(
    iface: *mut ID3DXSprite,
    world: *const D3DXMATRIX,
    view: *const D3DXMATRIX,
) -> HRESULT {
    FIXME!("iface %p, world %p, view %p stub!\n", iface, world, view);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx9_sprite_SetWorldViewLH(
    iface: *mut ID3DXSprite,
    world: *const D3DXMATRIX,
    view: *const D3DXMATRIX,
) -> HRESULT {
    FIXME!("iface %p, world %p, view %p stub!\n", iface, world, view);
    E_NOTIMPL
}
unsafe extern "C" fn set_states(object: *mut d3dx9_sprite) {
    let mut mat: D3DXMATRIX = core::mem::zeroed();
    let mut vp: D3DVIEWPORT9 = core::mem::zeroed();

    /* Miscellaneous stuff */
    IDirect3DDevice9_SetVertexShader((*object).device, core::ptr::null_mut());
    IDirect3DDevice9_SetPixelShader((*object).device, core::ptr::null_mut());
    IDirect3DDevice9_SetNPatchMode((*object).device, 0.0f32);

    /* Render states */
    IDirect3DDevice9_SetRenderState((*object).device, D3DRS_ALPHABLENDENABLE, TRUE);
    IDirect3DDevice9_SetRenderState((*object).device, D3DRS_ALPHAFUNC, D3DCMP_GREATER);
    IDirect3DDevice9_SetRenderState((*object).device, D3DRS_ALPHAREF, 0x00);
    IDirect3DDevice9_SetRenderState((*object).device, D3DRS_ALPHATESTENABLE, (*object).alphacmp_caps);
    IDirect3DDevice9_SetRenderState((*object).device, D3DRS_BLENDOP, D3DBLENDOP_ADD);
    IDirect3DDevice9_SetRenderState((*object).device, D3DRS_CLIPPING, TRUE);
    IDirect3DDevice9_SetRenderState((*object).device, D3DRS_CLIPPLANEENABLE, 0);
    IDirect3DDevice9_SetRenderState((*object).device, D3DRS_COLORWRITEENABLE, (D3DCOLORWRITEENABLE_ALPHA | D3DCOLORWRITEENABLE_BLUE |
                                    D3DCOLORWRITEENABLE_GREEN | D3DCOLORWRITEENABLE_RED));
    IDirect3DDevice9_SetRenderState((*object).device, D3DRS_CULLMODE, D3DCULL_NONE);
    IDirect3DDevice9_SetRenderState((*object).device, D3DRS_DESTBLEND, D3DBLEND_INVSRCALPHA);
    IDirect3DDevice9_SetRenderState((*object).device, D3DRS_DIFFUSEMATERIALSOURCE, D3DMCS_COLOR1);
    IDirect3DDevice9_SetRenderState((*object).device, D3DRS_ENABLEADAPTIVETESSELLATION, FALSE);
    IDirect3DDevice9_SetRenderState((*object).device, D3DRS_FILLMODE, D3DFILL_SOLID);
    IDirect3DDevice9_SetRenderState((*object).device, D3DRS_FOGENABLE, FALSE);
    IDirect3DDevice9_SetRenderState((*object).device, D3DRS_INDEXEDVERTEXBLENDENABLE, FALSE);
    IDirect3DDevice9_SetRenderState((*object).device, D3DRS_LIGHTING, FALSE);
    IDirect3DDevice9_SetRenderState((*object).device, D3DRS_RANGEFOGENABLE, FALSE);
    IDirect3DDevice9_SetRenderState((*object).device, D3DRS_SEPARATEALPHABLENDENABLE, FALSE);
    IDirect3DDevice9_SetRenderState((*object).device, D3DRS_SHADEMODE, D3DSHADE_GOURAUD);
    IDirect3DDevice9_SetRenderState((*object).device, D3DRS_SPECULARENABLE, FALSE);
    IDirect3DDevice9_SetRenderState((*object).device, D3DRS_SRCBLEND, D3DBLEND_SRCALPHA);
    IDirect3DDevice9_SetRenderState((*object).device, D3DRS_SRGBWRITEENABLE, FALSE);
    IDirect3DDevice9_SetRenderState((*object).device, D3DRS_STENCILENABLE, FALSE);
    IDirect3DDevice9_SetRenderState((*object).device, D3DRS_VERTEXBLEND, FALSE);
    IDirect3DDevice9_SetRenderState((*object).device, D3DRS_WRAP0, 0);

    /* Texture stage states */
    IDirect3DDevice9_SetTextureStageState((*object).device, 0, D3DTSS_ALPHAARG1, D3DTA_TEXTURE);
    IDirect3DDevice9_SetTextureStageState((*object).device, 0, D3DTSS_ALPHAARG2, D3DTA_DIFFUSE);
    IDirect3DDevice9_SetTextureStageState((*object).device, 0, D3DTSS_ALPHAOP, D3DTOP_MODULATE);
    IDirect3DDevice9_SetTextureStageState((*object).device, 0, D3DTSS_COLORARG1, D3DTA_TEXTURE);
    IDirect3DDevice9_SetTextureStageState((*object).device, 0, D3DTSS_COLORARG2, D3DTA_DIFFUSE);
    IDirect3DDevice9_SetTextureStageState((*object).device, 0, D3DTSS_COLOROP, D3DTOP_MODULATE);
    IDirect3DDevice9_SetTextureStageState((*object).device, 0, D3DTSS_TEXCOORDINDEX, 0);
    IDirect3DDevice9_SetTextureStageState((*object).device, 0, D3DTSS_TEXTURETRANSFORMFLAGS, D3DTTFF_DISABLE);
    IDirect3DDevice9_SetTextureStageState((*object).device, 1, D3DTSS_ALPHAOP, D3DTOP_DISABLE);
    IDirect3DDevice9_SetTextureStageState((*object).device, 1, D3DTSS_COLOROP, D3DTOP_DISABLE);

    /* Sampler states */
    IDirect3DDevice9_SetSamplerState((*object).device, 0, D3DSAMP_ADDRESSU, D3DTADDRESS_CLAMP);
    IDirect3DDevice9_SetSamplerState((*object).device, 0, D3DSAMP_ADDRESSV, D3DTADDRESS_CLAMP);

    if ((*object).texfilter_caps & D3DPTFILTERCAPS_MAGFANISOTROPIC) != 0 {
        IDirect3DDevice9_SetSamplerState((*object).device, 0, D3DSAMP_MAGFILTER, D3DTEXF_ANISOTROPIC);
    } else {
        IDirect3DDevice9_SetSamplerState((*object).device, 0, D3DSAMP_MAGFILTER, D3DTEXF_LINEAR);
    }

    IDirect3DDevice9_SetSamplerState((*object).device, 0, D3DSAMP_MAXMIPLEVEL, 0);
    IDirect3DDevice9_SetSamplerState((*object).device, 0, D3DSAMP_MAXANISOTROPY, (*object).maxanisotropy);

    if ((*object).texfilter_caps & D3DPTFILTERCAPS_MINFANISOTROPIC) != 0 {
        IDirect3DDevice9_SetSamplerState((*object).device, 0, D3DSAMP_MINFILTER, D3DTEXF_ANISOTROPIC);
    } else {
        IDirect3DDevice9_SetSamplerState((*object).device, 0, D3DSAMP_MINFILTER, D3DTEXF_LINEAR);
    }

    if ((*object).texfilter_caps & D3DPTFILTERCAPS_MIPFLINEAR) != 0 {
        IDirect3DDevice9_SetSamplerState((*object).device, 0, D3DSAMP_MIPFILTER, D3DTEXF_LINEAR);
    } else {
        IDirect3DDevice9_SetSamplerState((*object).device, 0, D3DSAMP_MIPFILTER, D3DTEXF_POINT);
    }

    IDirect3DDevice9_SetSamplerState((*object).device, 0, D3DSAMP_MIPMAPLODBIAS, 0);
    IDirect3DDevice9_SetSamplerState((*object).device, 0, D3DSAMP_SRGBTEXTURE, 0);

    /* Matrices */
    D3DXMatrixIdentity(&raw mut mat);
    IDirect3DDevice9_SetTransform((*object).device, D3DTS_WORLD, &raw mut mat);
    IDirect3DDevice9_SetTransform((*object).device, D3DTS_VIEW, &raw mut (*object).view);
    IDirect3DDevice9_GetViewport((*object).device, &raw mut vp);
    D3DXMatrixOrthoOffCenterLH(
        &raw mut mat,
        vp.X as f32 + 0.5f32,
        vp.Width as f32 + vp.X as f32 + 0.5f32,
        vp.Height as f32 + vp.Y as f32 + 0.5f32,
        vp.Y as f32 + 0.5f32,
        vp.MinZ as f32,
        vp.MaxZ as f32,
    );
    IDirect3DDevice9_SetTransform((*object).device, D3DTS_PROJECTION, &raw mut mat);
}
unsafe extern "system" fn d3dx9_sprite_Begin(iface: *mut ID3DXSprite, flags: DWORD) -> HRESULT {
    let This: *mut d3dx9_sprite = impl_from_ID3DXSprite(iface);
    let mut hr: HRESULT;

    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/directx/wine/d3dx9_36/sprite.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"d3dx9_sprite_Begin\0" as *const u8 as *const ::core::ffi::c_char,
            282 as ::core::ffi::c_int,
            b"iface %p, flags %#lx.\n\0" as *const u8 as *const ::core::ffi::c_char,
            iface,
            flags,
        );
    }

    if flags > (D3DXSPRITE_FLAGLIMIT as DWORD) || (*This).ready != 0 {
        return D3DERR_INVALIDCALL;
    }

    if (flags
        & ((D3DXSPRITE_BILLBOARD as DWORD)
            | (D3DXSPRITE_DONOTMODIFY_RENDERSTATE as DWORD)
            | (D3DXSPRITE_OBJECTSPACE as DWORD)
            | (D3DXSPRITE_SORT_DEPTH_BACKTOFRONT as DWORD)))
        != 0
    {
        if (*__wine_dbch___default).flags as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
            != 0
        {
            let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl_0: __wine_debug_class = __WINE_DBCL_FIXME;
            ros_dbg_log(
                __dbcl_0,
                __dbch_0,
                b"dll/directx/wine/d3dx9_36/sprite.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"d3dx9_sprite_Begin\0" as *const u8 as *const ::core::ffi::c_char,
                298 as ::core::ffi::c_int,
                b"Flags unsupported: %#lx.\n\0" as *const u8 as *const ::core::ffi::c_char,
                flags,
            );
        }
    } else if (flags
        & ((D3DXSPRITE_SORT_DEPTH_FRONTTOBACK as DWORD) | (D3DXSPRITE_SORT_TEXTURE as DWORD)))
        != 0
    {
        if (*__wine_dbch___default).flags as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
            != 0
        {
            let __dbch_1: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl_1: __wine_debug_class = __WINE_DBCL_TRACE;
            ros_dbg_log(
                __dbcl_1,
                __dbch_1,
                b"dll/directx/wine/d3dx9_36/sprite.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"d3dx9_sprite_Begin\0" as *const u8 as *const ::core::ffi::c_char,
                301 as ::core::ffi::c_int,
                b"Flags unsupported: %#lx.\n\0" as *const u8 as *const ::core::ffi::c_char,
                flags,
            );
        }
    }

    if (*This).vdecl.is_null() {
        let elements: [D3DVERTEXELEMENT9; 4] = [
            D3DVERTEXELEMENT9 {
                Stream: (0) as WORD,
                Offset: (0) as WORD,
                Type: (D3DDECLTYPE_FLOAT3) as BYTE,
                Method: (D3DDECLMETHOD_DEFAULT) as BYTE,
                Usage: (D3DDECLUSAGE_POSITION) as BYTE,
                UsageIndex: (0) as BYTE,
            },
            D3DVERTEXELEMENT9 {
                Stream: (0) as WORD,
                Offset: (12) as WORD,
                Type: (D3DDECLTYPE_D3DCOLOR) as BYTE,
                Method: (D3DDECLMETHOD_DEFAULT) as BYTE,
                Usage: (D3DDECLUSAGE_COLOR) as BYTE,
                UsageIndex: (0) as BYTE,
            },
            D3DVERTEXELEMENT9 {
                Stream: (0) as WORD,
                Offset: (16) as WORD,
                Type: (D3DDECLTYPE_FLOAT2) as BYTE,
                Method: (D3DDECLMETHOD_DEFAULT) as BYTE,
                Usage: (D3DDECLUSAGE_TEXCOORD) as BYTE,
                UsageIndex: (0) as BYTE,
            },
            D3DDECL_END(),
        ];
        IDirect3DDevice9_CreateVertexDeclaration(
            (*This).device,
            elements.as_ptr(),
            &raw mut (*This).vdecl,
        );
    }

    if (flags & (D3DXSPRITE_DONOTSAVESTATE as DWORD)) == 0 {
        if (*This).stateblock.is_null() {
            hr = IDirect3DDevice9_BeginStateBlock((*This).device);
            if hr != (D3D_OK as HRESULT) {
                return hr;
            }

            set_states(This);

            IDirect3DDevice9_SetVertexDeclaration((*This).device, (*This).vdecl);
            IDirect3DDevice9_SetStreamSource(
                (*This).device,
                (0) as UINT,
                core::ptr::null_mut(),
                (0) as UINT,
                core::mem::size_of::<sprite_vertex>() as UINT,
            );
            IDirect3DDevice9_SetIndices((*This).device, core::ptr::null_mut());
            IDirect3DDevice9_SetTexture(
                (*This).device,
                (0) as DWORD,
                core::ptr::null_mut(),
            );

            IDirect3DDevice9_EndStateBlock((*This).device, &raw mut (*This).stateblock);
        }
        IDirect3DStateBlock9_Capture((*This).stateblock);
    }

    set_states(This);

    (*This).flags = flags;
    (*This).ready = (TRUE) as BOOL;

    return D3D_OK as HRESULT;
}
unsafe extern "system" fn d3dx9_sprite_Draw(iface: *mut ID3DXSprite, texture: *mut IDirect3DTexture9, rect: *const RECT, center: *const D3DXVECTOR3, position: *const D3DXVECTOR3, color: D3DCOLOR) -> HRESULT {
    let This: *mut d3dx9_sprite = impl_from_ID3DXSprite(iface);
    let mut new_sprites: *mut sprite;
    let mut texdesc: D3DSURFACE_DESC = core::mem::zeroed();
    let mut new_size: core::ffi::c_int;
    let idx: isize = (*This).sprite_count as isize;

    if texture.is_null() {
        return D3DERR_INVALIDCALL;
    }
    if (*This).ready == 0 {
        return D3DERR_INVALIDCALL;
    }

    if (*This).allocated_sprites <= (*This).sprite_count {
        new_size = if (*This).allocated_sprites != 0 {
            (*This).allocated_sprites * 2
        } else {
            32
        };
        new_sprites = realloc(
            (*This).sprites as *mut core::ffi::c_void,
            (new_size as usize) * core::mem::size_of::<sprite>(),
        ) as *mut sprite;
        if new_sprites.is_null() {
            return E_OUTOFMEMORY;
        }
        (*This).sprites = new_sprites;
        (*This).allocated_sprites = new_size;
    }
    (*(*This).sprites.offset(idx)).texture = texture;
    if ((*This).flags & (D3DXSPRITE_DO_NOT_ADDREF_TEXTURE as DWORD)) == 0 {
        IDirect3DTexture9_AddRef(texture);
    }

    /* Reuse the texture desc if possible */
    if (*This).sprite_count != 0 {
        if (*(*This).sprites.offset(idx - 1)).texture != texture {
            IDirect3DTexture9_GetLevelDesc(texture, 0, &mut texdesc);
        } else {
            texdesc.Width = (*(*This).sprites.offset(idx - 1)).texw;
            texdesc.Height = (*(*This).sprites.offset(idx - 1)).texh;
        }
    } else {
        IDirect3DTexture9_GetLevelDesc(texture, 0, &mut texdesc);
    }

    (*(*This).sprites.offset(idx)).texw = texdesc.Width;
    (*(*This).sprites.offset(idx)).texh = texdesc.Height;

    if !rect.is_null() {
        (*(*This).sprites.offset(idx)).rect = *rect;
    } else {
        SetRect(
            core::ptr::addr_of_mut!((*(*This).sprites.offset(idx)).rect),
            0 as core::ffi::c_int,
            0 as core::ffi::c_int,
            texdesc.Width as core::ffi::c_int,
            texdesc.Height as core::ffi::c_int,
        );
    }

    if center.is_null() {
        (*(*This).sprites.offset(idx)).center.x = 0.0f32;
        (*(*This).sprites.offset(idx)).center.y = 0.0f32;
        (*(*This).sprites.offset(idx)).center.z = 0.0f32;
    } else {
        (*(*This).sprites.offset(idx)).center = *center;
    }

    if position.is_null() {
        (*(*This).sprites.offset(idx)).pos.x = 0.0f32;
        (*(*This).sprites.offset(idx)).pos.y = 0.0f32;
        (*(*This).sprites.offset(idx)).pos.z = 0.0f32;
    } else {
        (*(*This).sprites.offset(idx)).pos = *position;
    }

    (*(*This).sprites.offset(idx)).color = color;
    (*(*This).sprites.offset(idx)).transform = (*This).transform;
    (*This).sprite_count += 1;

    return D3D_OK;
}
unsafe extern "system" fn d3dx9_sprite_Flush(iface: *mut ID3DXSprite) -> HRESULT {
    let This: *mut d3dx9_sprite = impl_from_ID3DXSprite(iface);
    let mut vertices: *mut sprite_vertex = core::ptr::null_mut();
    let mut i: ::core::ffi::c_int;
    let mut count: ::core::ffi::c_int = 0;
    let mut start: ::core::ffi::c_int;

    if (*This).ready == 0 {
        return D3DERR_INVALIDCALL;
    }
    if (*This).sprite_count == 0 {
        return D3D_OK;
    }

    vertices = malloc(
        core::mem::size_of::<sprite_vertex>() * (6 as usize) * ((*This).sprite_count as usize),
    ) as *mut sprite_vertex;
    if vertices.is_null() {
        return E_OUTOFMEMORY;
    }

    start = 0;
    while start < (*This).sprite_count {
        i = start;
        while i < (*This).sprite_count
            && (count == 0
                || (*(*This).sprites.offset(i as isize)).texture
                    == (*(*This).sprites.offset((i - 1) as isize)).texture)
        {
            let spr = (*This).sprites.offset(i as isize);
            let spritewidth: ::core::ffi::c_float =
                (*spr).rect.right as ::core::ffi::c_float - (*spr).rect.left as ::core::ffi::c_float;
            let spriteheight: ::core::ffi::c_float =
                (*spr).rect.bottom as ::core::ffi::c_float - (*spr).rect.top as ::core::ffi::c_float;

            (*vertices.offset((6 * i) as isize)).pos.x = (*spr).pos.x - (*spr).center.x;
            (*vertices.offset((6 * i) as isize)).pos.y = (*spr).pos.y - (*spr).center.y;
            (*vertices.offset((6 * i) as isize)).pos.z = (*spr).pos.z - (*spr).center.z;
            (*vertices.offset((6 * i + 1) as isize)).pos.x =
                spritewidth + (*spr).pos.x - (*spr).center.x;
            (*vertices.offset((6 * i + 1) as isize)).pos.y =
                (*spr).pos.y - (*spr).center.y;
            (*vertices.offset((6 * i + 1) as isize)).pos.z =
                (*spr).pos.z - (*spr).center.z;
            (*vertices.offset((6 * i + 2) as isize)).pos.x =
                spritewidth + (*spr).pos.x - (*spr).center.x;
            (*vertices.offset((6 * i + 2) as isize)).pos.y =
                spriteheight + (*spr).pos.y - (*spr).center.y;
            (*vertices.offset((6 * i + 2) as isize)).pos.z =
                (*spr).pos.z - (*spr).center.z;
            (*vertices.offset((6 * i + 3) as isize)).pos.x =
                (*spr).pos.x - (*spr).center.x;
            (*vertices.offset((6 * i + 3) as isize)).pos.y =
                spriteheight + (*spr).pos.y - (*spr).center.y;
            (*vertices.offset((6 * i + 3) as isize)).pos.z =
                (*spr).pos.z - (*spr).center.z;

            (*vertices.offset((6 * i) as isize)).col = (*spr).color as DWORD;
            (*vertices.offset((6 * i + 1) as isize)).col =
                (*spr).color as DWORD;
            (*vertices.offset((6 * i + 2) as isize)).col =
                (*spr).color as DWORD;
            (*vertices.offset((6 * i + 3) as isize)).col =
                (*spr).color as DWORD;

            (*vertices.offset((6 * i) as isize)).tex.x =
                ((*spr).rect.left as ::core::ffi::c_float / (*spr).texw as ::core::ffi::c_float) as FLOAT;
            (*vertices.offset((6 * i) as isize)).tex.y =
                ((*spr).rect.top as ::core::ffi::c_float / (*spr).texh as ::core::ffi::c_float) as FLOAT;
            (*vertices.offset((6 * i + 1) as isize)).tex.x =
                ((*spr).rect.right as ::core::ffi::c_float / (*spr).texw as ::core::ffi::c_float) as FLOAT;
            (*vertices.offset((6 * i + 1) as isize)).tex.y =
                ((*spr).rect.top as ::core::ffi::c_float / (*spr).texh as ::core::ffi::c_float) as FLOAT;
            (*vertices.offset((6 * i + 2) as isize)).tex.x =
                ((*spr).rect.right as ::core::ffi::c_float / (*spr).texw as ::core::ffi::c_float) as FLOAT;
            (*vertices.offset((6 * i + 2) as isize)).tex.y =
                ((*spr).rect.bottom as ::core::ffi::c_float / (*spr).texh as ::core::ffi::c_float) as FLOAT;
            (*vertices.offset((6 * i + 3) as isize)).tex.x =
                ((*spr).rect.left as ::core::ffi::c_float / (*spr).texw as ::core::ffi::c_float) as FLOAT;
            (*vertices.offset((6 * i + 3) as isize)).tex.y =
                ((*spr).rect.bottom as ::core::ffi::c_float / (*spr).texh as ::core::ffi::c_float) as FLOAT;

            *vertices.offset((6 * i + 4) as isize) =
                *vertices.offset((6 * i) as isize);
            *vertices.offset((6 * i + 5) as isize) =
                *vertices.offset((6 * i + 2) as isize);

            D3DXVec3TransformCoordArray(
                &raw mut (*vertices.offset((6 * i) as isize)).pos,
                core::mem::size_of::<sprite_vertex>() as UINT,
                &raw mut (*vertices.offset((6 * i) as isize)).pos,
                core::mem::size_of::<sprite_vertex>() as UINT,
                &raw mut (*spr).transform,
                6 as UINT,
            );
            count += 1;
            i += 1;
        }

        IDirect3DDevice9_SetTexture(
            (*This).device,
            0 as DWORD,
            (*(*This).sprites.offset(start as isize)).texture as *mut IDirect3DBaseTexture9,
        );
        IDirect3DDevice9_SetVertexDeclaration((*This).device, (*This).vdecl);

        IDirect3DDevice9_DrawPrimitiveUP(
            (*This).device,
            D3DPT_TRIANGLELIST,
            (2 * count) as UINT,
            vertices.offset((6 * start) as isize) as *const ::core::ffi::c_void,
            core::mem::size_of::<sprite_vertex>() as UINT,
        );

        start += count;
        count = 0;
    }
    free(vertices as *mut ::core::ffi::c_void);

    if ((*This).flags & (D3DXSPRITE_DO_NOT_ADDREF_TEXTURE as DWORD)) == 0 {
        i = 0;
        while i < (*This).sprite_count {
            IDirect3DTexture9_Release((*(*This).sprites.offset(i as isize)).texture);
            i += 1;
        }
    }

    (*This).sprite_count = 0;

    return D3D_OK;
}
unsafe extern "system" fn d3dx9_sprite_End(iface: *mut ID3DXSprite) -> HRESULT {
    let sprite: *mut d3dx9_sprite = impl_from_ID3DXSprite(iface);

    if (*sprite).ready == 0 {
        return D3DERR_INVALIDCALL;
    }

    ID3DXSprite_Flush(iface);

    if !(*sprite).stateblock.is_null() && ((*sprite).flags & D3DXSPRITE_DONOTSAVESTATE) == 0 {
        IDirect3DStateBlock9_Apply((*sprite).stateblock);
    }

    (*sprite).ready = (FALSE as i32);

    return D3D_OK;
}

unsafe extern "system" fn d3dx9_sprite_OnLostDevice(iface: *mut ID3DXSprite) -> HRESULT {
    let sprite: *mut d3dx9_sprite = impl_from_ID3DXSprite(iface);

    if !(*sprite).stateblock.is_null() {
        IDirect3DStateBlock9_Release((*sprite).stateblock);
    }
    if !(*sprite).vdecl.is_null() {
        IDirect3DVertexDeclaration9_Release((*sprite).vdecl);
    }
    (*sprite).vdecl = core::ptr::null_mut();
    (*sprite).stateblock = core::ptr::null_mut();

    ID3DXSprite_OnResetDevice(iface);

    D3D_OK
}

unsafe extern "system" fn d3dx9_sprite_OnResetDevice(iface: *mut ID3DXSprite) -> HRESULT {
    let sprite: *mut d3dx9_sprite = impl_from_ID3DXSprite(iface);
    let mut i: core::ffi::c_int;

    if (*sprite).flags & D3DXSPRITE_DO_NOT_ADDREF_TEXTURE == 0 {
        i = 0;
        while i < (*sprite).sprite_count {
            if !(*(*sprite).sprites.offset(i as isize)).texture.is_null() {
                IDirect3DTexture9_Release((*(*sprite).sprites.offset(i as isize)).texture);
            }
            i += 1;
        }
    }

    (*sprite).sprite_count = 0;
    (*sprite).flags = 0;
    (*sprite).ready = (FALSE as i32);

    return D3D_OK;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCreateSprite(
    device: *mut IDirect3DDevice9,
    sprite: *mut *mut ID3DXSprite,
) -> HRESULT {
    let mut object: *mut d3dx9_sprite = core::ptr::null_mut();
    let mut caps: D3DCAPS9 = core::mem::zeroed();

    if device.is_null() || sprite.is_null() {
        return D3DERR_INVALIDCALL;
    }

    object = calloc(
        1,
        core::mem::size_of::<d3dx9_sprite>() as size_t,
    ) as *mut d3dx9_sprite;
    if object.is_null() {
        *sprite = core::ptr::null_mut();
        return E_OUTOFMEMORY;
    }
    (*object).ID3DXSprite_iface.lpVtbl = &raw const d3dx9_sprite_vtbl as *const ID3DXSpriteVtbl;
    (*object).ref_ = 1;
    (*object).device = device;
    IUnknown_AddRef(device);

    (*object).vdecl = core::ptr::null_mut();
    (*object).stateblock = core::ptr::null_mut();

    D3DXMatrixIdentity(&raw mut (*object).transform);
    D3DXMatrixIdentity(&raw mut (*object).view);

    IDirect3DDevice9_GetDeviceCaps(device, &raw mut caps);
    (*object).texfilter_caps = caps.TextureFilterCaps;
    (*object).maxanisotropy = caps.MaxAnisotropy;
    (*object).alphacmp_caps = caps.AlphaCmpCaps;

    ID3DXSprite_OnResetDevice(&raw mut (*object).ID3DXSprite_iface);

    (*object).sprites = core::ptr::null_mut();
    (*object).allocated_sprites = 0;
    *sprite = &raw mut (*object).ID3DXSprite_iface as *mut ID3DXSprite;

    return D3D_OK;
}

// COM vtable tables — generated from sprite.c by vtbl_gen.py
/// sprite.c:544 `static const ID3DXSpriteVtbl d3dx9_sprite_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3dx9_sprite_vtbl: ID3DXSpriteVtbl = ID3DXSpriteVtbl {
    QueryInterface: Some(d3dx9_sprite_QueryInterface),
    AddRef: Some(d3dx9_sprite_AddRef),
    Release: Some(d3dx9_sprite_Release),
    GetDevice: Some(d3dx9_sprite_GetDevice),
    GetTransform: Some(d3dx9_sprite_GetTransform),
    SetTransform: Some(d3dx9_sprite_SetTransform),
    SetWorldViewRH: Some(d3dx9_sprite_SetWorldViewRH),
    SetWorldViewLH: Some(d3dx9_sprite_SetWorldViewLH),
    Begin: Some(d3dx9_sprite_Begin),
    Draw: Some(d3dx9_sprite_Draw),
    Flush: Some(d3dx9_sprite_Flush),
    End: Some(d3dx9_sprite_End),
    OnLostDevice: Some(d3dx9_sprite_OnLostDevice),
    OnResetDevice: Some(d3dx9_sprite_OnResetDevice),
};


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * Copyright (C) 2008 Tony Wasserka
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
// /* the combination of all possible D3DXSPRITE flags */
// #define D3DXSPRITE_FLAGLIMIT 511
//
// struct sprite_vertex
// {
//     D3DXVECTOR3 pos;
//     DWORD col;
//     D3DXVECTOR2 tex;
// };
//
// struct sprite
// {
//     IDirect3DTexture9 *texture;
//     UINT texw, texh;
//     RECT rect;
//     D3DXVECTOR3 center;
//     D3DXVECTOR3 pos;
//     D3DCOLOR color;
//     D3DXMATRIX transform;
// };
//
// struct d3dx9_sprite
// {
//     ID3DXSprite ID3DXSprite_iface;
//     LONG ref;
//
//     IDirect3DDevice9 *device;
//     IDirect3DVertexDeclaration9 *vdecl;
//     IDirect3DStateBlock9 *stateblock;
//     D3DXMATRIX transform;
//     D3DXMATRIX view;
//     DWORD flags;
//     BOOL ready;
//
//     /* Store the relevant caps to prevent multiple GetDeviceCaps calls */
//     DWORD texfilter_caps;
//     DWORD maxanisotropy;
//     DWORD alphacmp_caps;
//
//     struct sprite *sprites;
//     int sprite_count;      /* number of sprites to be drawn */
//     int allocated_sprites; /* number of (pre-)allocated sprites */
// };
//
// static inline struct d3dx9_sprite *impl_from_ID3DXSprite(ID3DXSprite *iface)
// {
//     return CONTAINING_RECORD(iface, struct d3dx9_sprite, ID3DXSprite_iface);
// }
//
// static HRESULT WINAPI d3dx9_sprite_QueryInterface(ID3DXSprite *iface, REFIID riid, void **out)
// {
//     TRACE("iface %p, riid %s, out %p.\n", iface, debugstr_guid(riid), out);
//
//     if (IsEqualGUID(riid, &IID_ID3DXSprite)
//             || IsEqualGUID(riid, &IID_IUnknown))
//     {
//         IUnknown_AddRef(iface);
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
// static ULONG WINAPI d3dx9_sprite_AddRef(ID3DXSprite *iface)
// {
//     struct d3dx9_sprite *sprite = impl_from_ID3DXSprite(iface);
//     ULONG refcount = InterlockedIncrement(&sprite->ref);
//
//     TRACE("%p increasing refcount to %lu.\n", sprite, refcount);
//
//     return refcount;
// }
//
// static ULONG WINAPI d3dx9_sprite_Release(ID3DXSprite *iface)
// {
//     struct d3dx9_sprite *sprite = impl_from_ID3DXSprite(iface);
//     ULONG refcount = InterlockedDecrement(&sprite->ref);
//
//     TRACE("%p decreasing refcount to %lu.\n", sprite, refcount);
//
//     if (!refcount)
//     {
//         if (sprite->sprites)
//         {
//             int i;
//
//             if (!(sprite->flags & D3DXSPRITE_DO_NOT_ADDREF_TEXTURE))
//             {
//                 for (i = 0; i < sprite->sprite_count; ++i)
//                 {
//                     if (sprite->sprites[i].texture)
//                         IDirect3DTexture9_Release(sprite->sprites[i].texture);
//                 }
//             }
//
//             free(sprite->sprites);
//         }
//
//         if (sprite->stateblock)
//             IDirect3DStateBlock9_Release(sprite->stateblock);
//         if (sprite->vdecl)
//             IDirect3DVertexDeclaration9_Release(sprite->vdecl);
//         if (sprite->device)
//             IDirect3DDevice9_Release(sprite->device);
//         free(sprite);
//     }
//
//     return refcount;
// }
//
// static HRESULT WINAPI d3dx9_sprite_GetDevice(struct ID3DXSprite *iface, struct IDirect3DDevice9 **device)
// {
//     struct d3dx9_sprite *sprite = impl_from_ID3DXSprite(iface);
//
//     TRACE("iface %p, device %p.\n", iface, device);
//
//     if (!device)
//         return D3DERR_INVALIDCALL;
//     *device = sprite->device;
//     IDirect3DDevice9_AddRef(sprite->device);
//
//     return D3D_OK;
// }
//
// static HRESULT WINAPI d3dx9_sprite_GetTransform(ID3DXSprite *iface, D3DXMATRIX *transform)
// {
//     struct d3dx9_sprite *sprite = impl_from_ID3DXSprite(iface);
//
//     TRACE("iface %p, transform %p.\n", iface, transform);
//
//     if (!transform)
//         return D3DERR_INVALIDCALL;
//     *transform = sprite->transform;
//
//     return D3D_OK;
// }
//
// static HRESULT WINAPI d3dx9_sprite_SetTransform(ID3DXSprite *iface, const D3DXMATRIX *transform)
// {
//     struct d3dx9_sprite *sprite = impl_from_ID3DXSprite(iface);
//
//     TRACE("iface %p, transform %p.\n", iface, transform);
//
//     if (!transform)
//         return D3DERR_INVALIDCALL;
//     sprite->transform = *transform;
//
//     return D3D_OK;
// }
//
// static HRESULT WINAPI d3dx9_sprite_SetWorldViewRH(ID3DXSprite *iface,
//         const D3DXMATRIX *world, const D3DXMATRIX *view)
// {
//     FIXME("iface %p, world %p, view %p stub!\n", iface, world, view);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI d3dx9_sprite_SetWorldViewLH(ID3DXSprite *iface,
//         const D3DXMATRIX *world, const D3DXMATRIX *view)
// {
//     FIXME("iface %p, world %p, view %p stub!\n", iface, world, view);
//
//     return E_NOTIMPL;
// }
//
// /* Helper function */
// static void set_states(struct d3dx9_sprite *object)
// {
//     D3DXMATRIX mat;
//     D3DVIEWPORT9 vp;
//
//     /* Miscellaneous stuff */
//     IDirect3DDevice9_SetVertexShader(object->device, NULL);
//     IDirect3DDevice9_SetPixelShader(object->device, NULL);
//     IDirect3DDevice9_SetNPatchMode(object->device, 0.0f);
//
//     /* Render states */
//     IDirect3DDevice9_SetRenderState(object->device, D3DRS_ALPHABLENDENABLE, TRUE);
//     IDirect3DDevice9_SetRenderState(object->device, D3DRS_ALPHAFUNC, D3DCMP_GREATER);
//     IDirect3DDevice9_SetRenderState(object->device, D3DRS_ALPHAREF, 0x00);
//     IDirect3DDevice9_SetRenderState(object->device, D3DRS_ALPHATESTENABLE, object->alphacmp_caps);
//     IDirect3DDevice9_SetRenderState(object->device, D3DRS_BLENDOP, D3DBLENDOP_ADD);
//     IDirect3DDevice9_SetRenderState(object->device, D3DRS_CLIPPING, TRUE);
//     IDirect3DDevice9_SetRenderState(object->device, D3DRS_CLIPPLANEENABLE, 0);
//     IDirect3DDevice9_SetRenderState(object->device, D3DRS_COLORWRITEENABLE, D3DCOLORWRITEENABLE_ALPHA | D3DCOLORWRITEENABLE_BLUE |
//                                     D3DCOLORWRITEENABLE_GREEN | D3DCOLORWRITEENABLE_RED);
//     IDirect3DDevice9_SetRenderState(object->device, D3DRS_CULLMODE, D3DCULL_NONE);
//     IDirect3DDevice9_SetRenderState(object->device, D3DRS_DESTBLEND, D3DBLEND_INVSRCALPHA);
//     IDirect3DDevice9_SetRenderState(object->device, D3DRS_DIFFUSEMATERIALSOURCE, D3DMCS_COLOR1);
//     IDirect3DDevice9_SetRenderState(object->device, D3DRS_ENABLEADAPTIVETESSELLATION, FALSE);
//     IDirect3DDevice9_SetRenderState(object->device, D3DRS_FILLMODE, D3DFILL_SOLID);
//     IDirect3DDevice9_SetRenderState(object->device, D3DRS_FOGENABLE, FALSE);
//     IDirect3DDevice9_SetRenderState(object->device, D3DRS_INDEXEDVERTEXBLENDENABLE, FALSE);
//     IDirect3DDevice9_SetRenderState(object->device, D3DRS_LIGHTING, FALSE);
//     IDirect3DDevice9_SetRenderState(object->device, D3DRS_RANGEFOGENABLE, FALSE);
//     IDirect3DDevice9_SetRenderState(object->device, D3DRS_SEPARATEALPHABLENDENABLE, FALSE);
//     IDirect3DDevice9_SetRenderState(object->device, D3DRS_SHADEMODE, D3DSHADE_GOURAUD);
//     IDirect3DDevice9_SetRenderState(object->device, D3DRS_SPECULARENABLE, FALSE);
//     IDirect3DDevice9_SetRenderState(object->device, D3DRS_SRCBLEND, D3DBLEND_SRCALPHA);
//     IDirect3DDevice9_SetRenderState(object->device, D3DRS_SRGBWRITEENABLE, FALSE);
//     IDirect3DDevice9_SetRenderState(object->device, D3DRS_STENCILENABLE, FALSE);
//     IDirect3DDevice9_SetRenderState(object->device, D3DRS_VERTEXBLEND, FALSE);
//     IDirect3DDevice9_SetRenderState(object->device, D3DRS_WRAP0, 0);
//
//     /* Texture stage states */
//     IDirect3DDevice9_SetTextureStageState(object->device, 0, D3DTSS_ALPHAARG1, D3DTA_TEXTURE);
//     IDirect3DDevice9_SetTextureStageState(object->device, 0, D3DTSS_ALPHAARG2, D3DTA_DIFFUSE);
//     IDirect3DDevice9_SetTextureStageState(object->device, 0, D3DTSS_ALPHAOP, D3DTOP_MODULATE);
//     IDirect3DDevice9_SetTextureStageState(object->device, 0, D3DTSS_COLORARG1, D3DTA_TEXTURE);
//     IDirect3DDevice9_SetTextureStageState(object->device, 0, D3DTSS_COLORARG2, D3DTA_DIFFUSE);
//     IDirect3DDevice9_SetTextureStageState(object->device, 0, D3DTSS_COLOROP, D3DTOP_MODULATE);
//     IDirect3DDevice9_SetTextureStageState(object->device, 0, D3DTSS_TEXCOORDINDEX, 0);
//     IDirect3DDevice9_SetTextureStageState(object->device, 0, D3DTSS_TEXTURETRANSFORMFLAGS, D3DTTFF_DISABLE);
//     IDirect3DDevice9_SetTextureStageState(object->device, 1, D3DTSS_ALPHAOP, D3DTOP_DISABLE);
//     IDirect3DDevice9_SetTextureStageState(object->device, 1, D3DTSS_COLOROP, D3DTOP_DISABLE);
//
//     /* Sampler states */
//     IDirect3DDevice9_SetSamplerState(object->device, 0, D3DSAMP_ADDRESSU, D3DTADDRESS_CLAMP);
//     IDirect3DDevice9_SetSamplerState(object->device, 0, D3DSAMP_ADDRESSV, D3DTADDRESS_CLAMP);
//
//     if(object->texfilter_caps & D3DPTFILTERCAPS_MAGFANISOTROPIC)
//         IDirect3DDevice9_SetSamplerState(object->device, 0, D3DSAMP_MAGFILTER, D3DTEXF_ANISOTROPIC);
//     else IDirect3DDevice9_SetSamplerState(object->device, 0, D3DSAMP_MAGFILTER, D3DTEXF_LINEAR);
//
//     IDirect3DDevice9_SetSamplerState(object->device, 0, D3DSAMP_MAXMIPLEVEL, 0);
//     IDirect3DDevice9_SetSamplerState(object->device, 0, D3DSAMP_MAXANISOTROPY, object->maxanisotropy);
//
//     if(object->texfilter_caps & D3DPTFILTERCAPS_MINFANISOTROPIC)
//         IDirect3DDevice9_SetSamplerState(object->device, 0, D3DSAMP_MINFILTER, D3DTEXF_ANISOTROPIC);
//     else IDirect3DDevice9_SetSamplerState(object->device, 0, D3DSAMP_MINFILTER, D3DTEXF_LINEAR);
//
//     if(object->texfilter_caps & D3DPTFILTERCAPS_MIPFLINEAR)
//         IDirect3DDevice9_SetSamplerState(object->device, 0, D3DSAMP_MIPFILTER, D3DTEXF_LINEAR);
//     else IDirect3DDevice9_SetSamplerState(object->device, 0, D3DSAMP_MIPFILTER, D3DTEXF_POINT);
//
//     IDirect3DDevice9_SetSamplerState(object->device, 0, D3DSAMP_MIPMAPLODBIAS, 0);
//     IDirect3DDevice9_SetSamplerState(object->device, 0, D3DSAMP_SRGBTEXTURE, 0);
//
//     /* Matrices */
//     D3DXMatrixIdentity(&mat);
//     IDirect3DDevice9_SetTransform(object->device, D3DTS_WORLD, &mat);
//     IDirect3DDevice9_SetTransform(object->device, D3DTS_VIEW, &object->view);
//     IDirect3DDevice9_GetViewport(object->device, &vp);
//     D3DXMatrixOrthoOffCenterLH(&mat, vp.X+0.5f, (float)vp.Width+vp.X+0.5f, (float)vp.Height+vp.Y+0.5f, vp.Y+0.5f, vp.MinZ, vp.MaxZ);
//     IDirect3DDevice9_SetTransform(object->device, D3DTS_PROJECTION, &mat);
// }
//
// static HRESULT WINAPI d3dx9_sprite_Begin(ID3DXSprite *iface, DWORD flags)
// {
//     struct d3dx9_sprite *This = impl_from_ID3DXSprite(iface);
//     HRESULT hr;
//
//     TRACE("iface %p, flags %#lx.\n", iface, flags);
//
//     if(flags>D3DXSPRITE_FLAGLIMIT || This->ready) return D3DERR_INVALIDCALL;
//
// /* TODO: Implement flags:
// D3DXSPRITE_BILLBOARD: makes the sprite always face the camera
// D3DXSPRITE_DONOTMODIFY_RENDERSTATE: name says it all
// D3DXSPRITE_OBJECTSPACE: do not change device transforms
// D3DXSPRITE_SORT_DEPTH_BACKTOFRONT: sort by position
// D3DXSPRITE_SORT_DEPTH_FRONTTOBACK: sort by position
// D3DXSPRITE_SORT_TEXTURE: sort by texture (so that it doesn't change too often)
// */
// /* Seems like alpha blending is always enabled, regardless of D3DXSPRITE_ALPHABLEND flag */
//     if(flags & (D3DXSPRITE_BILLBOARD |
//                 D3DXSPRITE_DONOTMODIFY_RENDERSTATE | D3DXSPRITE_OBJECTSPACE |
//                 D3DXSPRITE_SORT_DEPTH_BACKTOFRONT))
//         FIXME("Flags unsupported: %#lx.\n", flags);
//     /* These flags should only matter to performance */
//     else if(flags & (D3DXSPRITE_SORT_DEPTH_FRONTTOBACK | D3DXSPRITE_SORT_TEXTURE))
//         TRACE("Flags unsupported: %#lx.\n", flags);
//
//     if(This->vdecl==NULL) {
//         static const D3DVERTEXELEMENT9 elements[] =
//         {
//             { 0, 0, D3DDECLTYPE_FLOAT3, D3DDECLMETHOD_DEFAULT, D3DDECLUSAGE_POSITION, 0 },
//             { 0, 12, D3DDECLTYPE_D3DCOLOR, D3DDECLMETHOD_DEFAULT, D3DDECLUSAGE_COLOR, 0 },
//             { 0, 16, D3DDECLTYPE_FLOAT2, D3DDECLMETHOD_DEFAULT, D3DDECLUSAGE_TEXCOORD, 0 },
//             D3DDECL_END()
//         };
//         IDirect3DDevice9_CreateVertexDeclaration(This->device, elements, &This->vdecl);
//     }
//
//     if(!(flags & D3DXSPRITE_DONOTSAVESTATE)) {
//         if(This->stateblock==NULL) {
//             /* Tell our state block what it must store */
//             hr=IDirect3DDevice9_BeginStateBlock(This->device);
//             if(hr!=D3D_OK) return hr;
//
//             set_states(This);
//
//             IDirect3DDevice9_SetVertexDeclaration(This->device, This->vdecl);
//             IDirect3DDevice9_SetStreamSource(This->device, 0, NULL, 0, sizeof(struct sprite_vertex));
//             IDirect3DDevice9_SetIndices(This->device, NULL);
//             IDirect3DDevice9_SetTexture(This->device, 0, NULL);
//
//             IDirect3DDevice9_EndStateBlock(This->device, &This->stateblock);
//         }
//         IDirect3DStateBlock9_Capture(This->stateblock); /* Save current state */
//     }
//
//     /* Apply device state */
//     set_states(This);
//
//     This->flags=flags;
//     This->ready=TRUE;
//
//     return D3D_OK;
// }
//
// static HRESULT WINAPI d3dx9_sprite_Draw(ID3DXSprite *iface, IDirect3DTexture9 *texture,
//         const RECT *rect, const D3DXVECTOR3 *center, const D3DXVECTOR3 *position, D3DCOLOR color)
// {
//     struct d3dx9_sprite *This = impl_from_ID3DXSprite(iface);
//     struct sprite *new_sprites;
//     D3DSURFACE_DESC texdesc;
//     int new_size;
//
//     TRACE("iface %p, texture %p, rect %s, center %p, position %p, color 0x%08lx.\n",
//             iface, texture, wine_dbgstr_rect(rect), center, position, color);
//
//     if(texture==NULL) return D3DERR_INVALIDCALL;
//     if(!This->ready) return D3DERR_INVALIDCALL;
//
//     if (This->allocated_sprites <= This->sprite_count)
//     {
//         new_size = This->allocated_sprites ? This->allocated_sprites * 2 : 32;
//         new_sprites = realloc(This->sprites, new_size * sizeof(*This->sprites));
//         if (!new_sprites)
//             return E_OUTOFMEMORY;
//         This->sprites = new_sprites;
//         This->allocated_sprites = new_size;
//     }
//     This->sprites[This->sprite_count].texture=texture;
//     if(!(This->flags & D3DXSPRITE_DO_NOT_ADDREF_TEXTURE))
//         IDirect3DTexture9_AddRef(texture);
//
//     /* Reuse the texture desc if possible */
//     if(This->sprite_count) {
//         if(This->sprites[This->sprite_count-1].texture!=texture) {
//             IDirect3DTexture9_GetLevelDesc(texture, 0, &texdesc);
//         } else {
//             texdesc.Width=This->sprites[This->sprite_count-1].texw;
//             texdesc.Height=This->sprites[This->sprite_count-1].texh;
//         }
//     } else IDirect3DTexture9_GetLevelDesc(texture, 0, &texdesc);
//
//     This->sprites[This->sprite_count].texw=texdesc.Width;
//     This->sprites[This->sprite_count].texh=texdesc.Height;
//
//     if (rect)
//         This->sprites[This->sprite_count].rect = *rect;
//     else
//         SetRect(&This->sprites[This->sprite_count].rect, 0, 0, texdesc.Width, texdesc.Height);
//
//     if(center==NULL) {
//         This->sprites[This->sprite_count].center.x=0.0f;
//         This->sprites[This->sprite_count].center.y=0.0f;
//         This->sprites[This->sprite_count].center.z=0.0f;
//     } else This->sprites[This->sprite_count].center=*center;
//
//     if(position==NULL) {
//         This->sprites[This->sprite_count].pos.x=0.0f;
//         This->sprites[This->sprite_count].pos.y=0.0f;
//         This->sprites[This->sprite_count].pos.z=0.0f;
//     } else This->sprites[This->sprite_count].pos=*position;
//
//     This->sprites[This->sprite_count].color=color;
//     This->sprites[This->sprite_count].transform=This->transform;
//     This->sprite_count++;
//
//     return D3D_OK;
// }
//
// static HRESULT WINAPI d3dx9_sprite_Flush(ID3DXSprite *iface)
// {
//     struct d3dx9_sprite *This = impl_from_ID3DXSprite(iface);
//     struct sprite_vertex *vertices;
//     int i, count=0, start;
//
//     TRACE("iface %p.\n", iface);
//
//     if(!This->ready) return D3DERR_INVALIDCALL;
//     if(!This->sprite_count) return D3D_OK;
//
//     /* TODO: use a vertex buffer */
//     if (!(vertices = malloc(sizeof(*vertices) * 6 * This->sprite_count)))
//         return E_OUTOFMEMORY;
//
//     for(start=0;start<This->sprite_count;start+=count,count=0) {
//         i=start;
//         while(i<This->sprite_count &&
//               (count==0 || This->sprites[i].texture==This->sprites[i-1].texture)) {
//             float spritewidth=(float)This->sprites[i].rect.right-(float)This->sprites[i].rect.left;
//             float spriteheight=(float)This->sprites[i].rect.bottom-(float)This->sprites[i].rect.top;
//
//             vertices[6*i  ].pos.x = This->sprites[i].pos.x - This->sprites[i].center.x;
//             vertices[6*i  ].pos.y = This->sprites[i].pos.y - This->sprites[i].center.y;
//             vertices[6*i  ].pos.z = This->sprites[i].pos.z - This->sprites[i].center.z;
//             vertices[6*i+1].pos.x = spritewidth + This->sprites[i].pos.x - This->sprites[i].center.x;
//             vertices[6*i+1].pos.y = This->sprites[i].pos.y - This->sprites[i].center.y;
//             vertices[6*i+1].pos.z = This->sprites[i].pos.z - This->sprites[i].center.z;
//             vertices[6*i+2].pos.x = spritewidth + This->sprites[i].pos.x - This->sprites[i].center.x;
//             vertices[6*i+2].pos.y = spriteheight + This->sprites[i].pos.y - This->sprites[i].center.y;
//             vertices[6*i+2].pos.z = This->sprites[i].pos.z - This->sprites[i].center.z;
//             vertices[6*i+3].pos.x = This->sprites[i].pos.x - This->sprites[i].center.x;
//             vertices[6*i+3].pos.y = spriteheight + This->sprites[i].pos.y - This->sprites[i].center.y;
//             vertices[6*i+3].pos.z = This->sprites[i].pos.z - This->sprites[i].center.z;
//             vertices[6*i  ].col   = This->sprites[i].color;
//             vertices[6*i+1].col   = This->sprites[i].color;
//             vertices[6*i+2].col   = This->sprites[i].color;
//             vertices[6*i+3].col   = This->sprites[i].color;
//             vertices[6*i  ].tex.x = (float)This->sprites[i].rect.left / (float)This->sprites[i].texw;
//             vertices[6*i  ].tex.y = (float)This->sprites[i].rect.top / (float)This->sprites[i].texh;
//             vertices[6*i+1].tex.x = (float)This->sprites[i].rect.right / (float)This->sprites[i].texw;
//             vertices[6*i+1].tex.y = (float)This->sprites[i].rect.top / (float)This->sprites[i].texh;
//             vertices[6*i+2].tex.x = (float)This->sprites[i].rect.right / (float)This->sprites[i].texw;
//             vertices[6*i+2].tex.y = (float)This->sprites[i].rect.bottom / (float)This->sprites[i].texh;
//             vertices[6*i+3].tex.x = (float)This->sprites[i].rect.left / (float)This->sprites[i].texw;
//             vertices[6*i+3].tex.y = (float)This->sprites[i].rect.bottom / (float)This->sprites[i].texh;
//
//             vertices[6*i+4]=vertices[6*i];
//             vertices[6*i+5]=vertices[6*i+2];
//
//             D3DXVec3TransformCoordArray(&vertices[6 * i].pos, sizeof(*vertices),
//                     &vertices[6 * i].pos, sizeof(*vertices), &This->sprites[i].transform, 6);
//             count++;
//             i++;
//         }
//
//         IDirect3DDevice9_SetTexture(This->device, 0, (struct IDirect3DBaseTexture9 *)This->sprites[start].texture);
//         IDirect3DDevice9_SetVertexDeclaration(This->device, This->vdecl);
//
//         IDirect3DDevice9_DrawPrimitiveUP(This->device, D3DPT_TRIANGLELIST,
//                 2 * count, vertices + 6 * start, sizeof(*vertices));
//     }
//     free(vertices);
//
//     if(!(This->flags & D3DXSPRITE_DO_NOT_ADDREF_TEXTURE))
//         for(i=0;i<This->sprite_count;i++)
//             IDirect3DTexture9_Release(This->sprites[i].texture);
//
//     This->sprite_count=0;
//
//     /* Flush may be called more than once, so we don't reset This->ready here */
//
//     return D3D_OK;
// }
//
// static HRESULT WINAPI d3dx9_sprite_End(ID3DXSprite *iface)
// {
//     struct d3dx9_sprite *sprite = impl_from_ID3DXSprite(iface);
//
//     TRACE("iface %p.\n", iface);
//
//     if (!sprite->ready)
//         return D3DERR_INVALIDCALL;
//
//     ID3DXSprite_Flush(iface);
//
//     if (sprite->stateblock && !(sprite->flags & D3DXSPRITE_DONOTSAVESTATE))
//         IDirect3DStateBlock9_Apply(sprite->stateblock); /* Restore old state */
//
//     sprite->ready = FALSE;
//
//     return D3D_OK;
// }
//
// static HRESULT WINAPI d3dx9_sprite_OnLostDevice(ID3DXSprite *iface)
// {
//     struct d3dx9_sprite *sprite = impl_from_ID3DXSprite(iface);
//
//     TRACE("iface %p.\n", iface);
//
//     if (sprite->stateblock)
//         IDirect3DStateBlock9_Release(sprite->stateblock);
//     if (sprite->vdecl)
//         IDirect3DVertexDeclaration9_Release(sprite->vdecl);
//     sprite->vdecl = NULL;
//     sprite->stateblock = NULL;
//
//     /* Reset some variables */
//     ID3DXSprite_OnResetDevice(iface);
//
//     return D3D_OK;
// }
//
// static HRESULT WINAPI d3dx9_sprite_OnResetDevice(ID3DXSprite *iface)
// {
//     struct d3dx9_sprite *sprite = impl_from_ID3DXSprite(iface);
//     int i;
//
//     TRACE("iface %p.\n", iface);
//
//     if (!(sprite->flags & D3DXSPRITE_DO_NOT_ADDREF_TEXTURE))
//     {
//         for (i = 0; i < sprite->sprite_count; ++i)
//         {
//             if (sprite->sprites[i].texture)
//                 IDirect3DTexture9_Release(sprite->sprites[i].texture);
//         }
//     }
//
//     sprite->sprite_count = 0;
//     sprite->flags = 0;
//     sprite->ready = FALSE;
//
//     /* keep matrices */
//     /* device objects get restored on Begin */
//
//     return D3D_OK;
// }
//
// static const ID3DXSpriteVtbl d3dx9_sprite_vtbl =
// {
//     d3dx9_sprite_QueryInterface,
//     d3dx9_sprite_AddRef,
//     d3dx9_sprite_Release,
//     d3dx9_sprite_GetDevice,
//     d3dx9_sprite_GetTransform,
//     d3dx9_sprite_SetTransform,
//     d3dx9_sprite_SetWorldViewRH,
//     d3dx9_sprite_SetWorldViewLH,
//     d3dx9_sprite_Begin,
//     d3dx9_sprite_Draw,
//     d3dx9_sprite_Flush,
//     d3dx9_sprite_End,
//     d3dx9_sprite_OnLostDevice,
//     d3dx9_sprite_OnResetDevice,
// };
//
// HRESULT WINAPI D3DXCreateSprite(struct IDirect3DDevice9 *device, struct ID3DXSprite **sprite)
// {
//     struct d3dx9_sprite *object;
//     D3DCAPS9 caps;
//
//     TRACE("device %p, sprite %p.\n", device, sprite);
//
//     if(device==NULL || sprite==NULL) return D3DERR_INVALIDCALL;
//
//     if (!(object = calloc(1, sizeof(*object))))
//     {
//         *sprite = NULL;
//         return E_OUTOFMEMORY;
//     }
//     object->ID3DXSprite_iface.lpVtbl = &d3dx9_sprite_vtbl;
//     object->ref=1;
//     object->device=device;
//     IUnknown_AddRef(device);
//
//     object->vdecl=NULL;
//     object->stateblock=NULL;
//
//     D3DXMatrixIdentity(&object->transform);
//     D3DXMatrixIdentity(&object->view);
//
//     IDirect3DDevice9_GetDeviceCaps(device, &caps);
//     object->texfilter_caps=caps.TextureFilterCaps;
//     object->maxanisotropy=caps.MaxAnisotropy;
//     object->alphacmp_caps=caps.AlphaCmpCaps;
//
//     ID3DXSprite_OnResetDevice(&object->ID3DXSprite_iface);
//
//     object->sprites=NULL;
//     object->allocated_sprites=0;
//     *sprite=&object->ID3DXSprite_iface;
//
//     return D3D_OK;
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
