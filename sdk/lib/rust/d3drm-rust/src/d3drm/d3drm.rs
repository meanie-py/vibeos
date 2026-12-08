use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
#[allow(non_upper_case_globals)]


#[repr(C)]
#[allow(non_camel_case_types)]
pub struct d3drm {
    pub IDirect3DRM_iface: IDirect3DRM,
    pub IDirect3DRM2_iface: IDirect3DRM2,
    pub IDirect3DRM3_iface: IDirect3DRM3,
    pub ref1: LONG,
    pub ref2: LONG,
    pub ref3: LONG,
    pub iface_count: LONG,
}

unsafe extern "C" fn get_IID_string(guid: *const GUID) -> *const i8 {
    if IsEqualGUID!(guid, core::ptr::addr_of!(IID_IDirect3DRMFrame)) != false {
        return b"IID_IDirect3DRMFrame\0".as_ptr() as *const i8;
    } else if IsEqualGUID!(guid, core::ptr::addr_of!(IID_IDirect3DRMFrame2)) != false {
        return b"IID_IDirect3DRMFrame2\0".as_ptr() as *const i8;
    } else if IsEqualGUID!(guid, core::ptr::addr_of!(IID_IDirect3DRMFrame3)) != false {
        return b"IID_IDirect3DRMFrame3\0".as_ptr() as *const i8;
    } else if IsEqualGUID!(guid, core::ptr::addr_of!(IID_IDirect3DRMMeshBuilder)) != false {
        return b"IID_IDirect3DRMMeshBuilder\0".as_ptr() as *const i8;
    } else if IsEqualGUID!(guid, core::ptr::addr_of!(IID_IDirect3DRMMeshBuilder2)) != false {
        return b"IID_IDirect3DRMMeshBuilder2\0".as_ptr() as *const i8;
    } else if IsEqualGUID!(guid, core::ptr::addr_of!(IID_IDirect3DRMMeshBuilder3)) != false {
        return b"IID_IDirect3DRMMeshBuilder3\0".as_ptr() as *const i8;
    }

    return b"?\0".as_ptr() as *const i8;
}

unsafe extern "C" fn d3drm_create_texture_object(object: *mut *mut core::ffi::c_void, d3drm: *mut IDirect3DRM) -> HRESULT {
    let mut texture: *mut d3drm_texture = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    if {
        hr = d3drm_texture_create(core::ptr::addr_of_mut!(texture), d3drm);
        hr < 0
    } {
        return hr;
    }
    *object = core::ptr::addr_of_mut!((*texture).IDirect3DRMTexture_iface) as *mut core::ffi::c_void;

    return hr;
}

unsafe extern "C" fn d3drm_create_device_object(
    object: *mut *mut core::ffi::c_void,
    d3drm: *mut IDirect3DRM,
) -> HRESULT {
    let mut device: *mut d3drm_device = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = d3drm_device_create(core::ptr::addr_of_mut!(device), d3drm);
    if hr < 0 {
        return hr;
    }

    *object = core::ptr::addr_of_mut!((*device).IDirect3DRMDevice_iface) as *mut core::ffi::c_void;

    return hr;
}

unsafe extern "C" fn d3drm_create_viewport_object(object: *mut *mut core::ffi::c_void, d3drm: *mut IDirect3DRM) -> HRESULT {
    let mut viewport: *mut d3drm_viewport = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = d3drm_viewport_create(core::ptr::addr_of_mut!(viewport), d3drm);
    if hr < 0 {
        return hr;
    }

    *object = core::ptr::addr_of_mut!((*viewport).IDirect3DRMViewport_iface) as *mut core::ffi::c_void;

    return hr;
}

unsafe extern "C" fn d3drm_create_face_object(object: *mut *mut core::ffi::c_void, d3drm: *mut IDirect3DRM) -> HRESULT {
    let mut face: *mut d3drm_face = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    hr = d3drm_face_create(core::ptr::addr_of_mut!(face));
    if hr < 0 {
        return hr;
    }
    *object = core::ptr::addr_of_mut!((*face).IDirect3DRMFace_iface) as *mut core::ffi::c_void;
    return hr;
}

unsafe extern "C" fn d3drm_create_mesh_builder_object(object: *mut *mut core::ffi::c_void, d3drm: *mut IDirect3DRM) -> HRESULT {
    let mut mesh_builder: *mut d3drm_mesh_builder = core::ptr::null_mut();
    let mut hr: HRESULT;
    hr = d3drm_mesh_builder_create(core::ptr::addr_of_mut!(mesh_builder), d3drm);
    if hr < 0 {
        return hr;
    }

    *object = core::ptr::addr_of_mut!((*mesh_builder).IDirect3DRMMeshBuilder2_iface) as *mut core::ffi::c_void;

    return hr;
}

unsafe extern "C" fn d3drm_create_frame_object(object: *mut *mut core::ffi::c_void, d3drm: *mut IDirect3DRM) -> HRESULT {
    let mut frame: *mut d3drm_frame = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = d3drm_frame_create(&mut frame, core::ptr::null_mut(), d3drm);
    if hr < 0 {
        return hr;
    }

    *object = core::ptr::addr_of_mut!((*frame).IDirect3DRMFrame_iface) as *mut core::ffi::c_void;

    return hr;
}

unsafe extern "C" fn d3drm_create_light_object(object: *mut *mut core::ffi::c_void, d3drm: *mut IDirect3DRM) -> HRESULT {
    let mut light: *mut d3drm_light = core::ptr::null_mut();
    let mut hr: HRESULT;
    if ({ hr = d3drm_light_create(core::ptr::addr_of_mut!(light), d3drm); hr } < 0) {
        return hr;
    }

    *object = core::ptr::addr_of_mut!((*light).IDirect3DRMLight_iface) as *mut core::ffi::c_void;

    return hr;
}

unsafe extern "C" fn d3drm_create_material_object(object: *mut *mut core::ffi::c_void, d3drm: *mut IDirect3DRM) -> HRESULT {
    let mut material: *mut d3drm_material = core::ptr::null_mut();
    let mut hr: HRESULT;
    hr = d3drm_material_create(&raw mut material, d3drm);
    if hr < 0 {
        return hr;
    }
    *object = core::ptr::addr_of_mut!((*material).IDirect3DRMMaterial2_iface) as *mut core::ffi::c_void;
    return hr;
}

unsafe extern "C" fn d3drm_create_mesh_object(object: *mut *mut core::ffi::c_void, d3drm: *mut IDirect3DRM) -> HRESULT {
    let mut mesh: *mut d3drm_mesh = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    if {
        hr = d3drm_mesh_create(core::ptr::addr_of_mut!(mesh), d3drm);
        hr
    } < 0
    {
        return hr;
    }

    *object = core::ptr::addr_of_mut!((*mesh).IDirect3DRMMesh_iface) as *mut core::ffi::c_void;

    return hr;
}

unsafe extern "C" fn d3drm_create_animation_object(object: *mut *mut core::ffi::c_void, d3drm: *mut IDirect3DRM) -> HRESULT {
    let mut animation: *mut d3drm_animation = core::ptr::null_mut();
    let mut hr: HRESULT;
    hr = d3drm_animation_create(core::ptr::addr_of_mut!(animation), d3drm);
    if hr < 0 {
        return hr;
    }
    *object = core::ptr::addr_of_mut!((*animation).IDirect3DRMAnimation_iface) as *mut core::ffi::c_void;
    return hr;
}

unsafe extern "C" fn d3drm_create_wrap_object(
    object: *mut *mut core::ffi::c_void,
    d3drm: *mut IDirect3DRM,
) -> HRESULT {
    let mut wrap: *mut d3drm_wrap = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = d3drm_wrap_create(core::ptr::addr_of_mut!(wrap), d3drm);
    if hr < 0 {
        return hr;
    }

    *object = core::ptr::addr_of_mut!((*wrap).IDirect3DRMWrap_iface) as *mut core::ffi::c_void;

    return hr;
}

unsafe extern "C" fn impl_from_IDirect3DRM(mut iface: *mut IDirect3DRM) -> *mut d3drm {
    return (iface as *mut u8).sub(core::mem::offset_of!(d3drm, IDirect3DRM_iface)) as *mut d3drm;
}

unsafe extern "C" fn impl_from_IDirect3DRM2(iface: *mut IDirect3DRM2) -> *mut d3drm {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(d3drm, IDirect3DRM2_iface)) as *mut d3drm;
}

unsafe extern "C" fn impl_from_IDirect3DRM3(iface: *mut IDirect3DRM3) -> *mut d3drm {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(d3drm, IDirect3DRM3_iface)) as *mut d3drm;
}

unsafe extern "C" fn d3drm_destroy(d3drm: *mut d3drm) {
    // TRACE("d3drm object %p is being destroyed.\n", d3drm);
    free((d3drm).cast());
}

unsafe extern "system" fn d3drm1_QueryInterface(iface: *mut IDirect3DRM, riid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let d3drm: *mut d3drm = impl_from_IDirect3DRM(iface);

    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDirect3DRM)) != false
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown)) != false
    {
        *out = core::ptr::addr_of_mut!((*d3drm).IDirect3DRM_iface) as *mut core::ffi::c_void;
    }
    else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDirect3DRM2)) != false
    {
        *out = core::ptr::addr_of_mut!((*d3drm).IDirect3DRM2_iface) as *mut core::ffi::c_void;
    }
    else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDirect3DRM3)) != false
    {
        *out = core::ptr::addr_of_mut!((*d3drm).IDirect3DRM3_iface) as *mut core::ffi::c_void;
    }
    else
    {
        *out = core::ptr::null_mut();
        WARN!("%s not implemented, returning CLASS_E_CLASSNOTAVAILABLE.\n", debugstr_guid(riid));
        return CLASS_E_CLASSNOTAVAILABLE;
    }

    IUnknown_AddRef(*out as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn d3drm1_AddRef(iface: *mut IDirect3DRM) -> ULONG {
    let d3drm: *mut d3drm = impl_from_IDirect3DRM(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*d3drm).ref1)) as ULONG;

    if refcount == 1 {
        InterlockedIncrement(core::ptr::addr_of_mut!((*d3drm).iface_count));
    }

    return refcount;
}

unsafe extern "system" fn d3drm1_Release(iface: *mut IDirect3DRM) -> ULONG {
    let mut d3drm: *mut d3drm = impl_from_IDirect3DRM(iface);
    let mut refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*d3drm).ref1)) as ULONG;
    WINE_TRACE!("%p decreasing refcount to %lu.\n", iface, refcount);
    if refcount == 0
        && InterlockedDecrement(core::ptr::addr_of_mut!((*d3drm).iface_count)) == 0
    {
        d3drm_destroy(d3drm);
    }
    return refcount;
}

unsafe extern "system" fn d3drm1_CreateObject(
    iface: *mut IDirect3DRM,
    clsid: REFCLSID,
    outer: *mut IUnknown,
    iid: REFIID,
    out: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let d3drm: *mut d3drm = impl_from_IDirect3DRM(iface);

    return IDirect3DRM3_CreateObject(&raw mut (*d3drm).IDirect3DRM3_iface, clsid, outer, iid, out);
}

unsafe extern "system" fn d3drm1_CreateFrame(
    iface: *mut IDirect3DRM,
    parent_frame: *mut IDirect3DRMFrame,
    frame: *mut *mut IDirect3DRMFrame,
) -> HRESULT {
    let mut object: *mut d3drm_frame = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = d3drm_frame_create(
        core::ptr::addr_of_mut!(object),
        parent_frame as *mut IUnknown,
        iface,
    );
    if hr < 0 {
        return hr;
    }

    *frame = core::ptr::addr_of_mut!((*object).IDirect3DRMFrame_iface);

    return D3DRM_OK;
}

unsafe extern "system" fn d3drm1_CreateMesh(iface: *mut IDirect3DRM, mesh: *mut *mut IDirect3DRMMesh) -> HRESULT {
    let d3drm: *mut d3drm = impl_from_IDirect3DRM(iface);

    return IDirect3DRM3_CreateMesh(core::ptr::addr_of_mut!((*d3drm).IDirect3DRM3_iface), mesh);
}

unsafe extern "system" fn d3drm1_CreateMeshBuilder(iface: *mut IDirect3DRM, mesh_builder: *mut *mut IDirect3DRMMeshBuilder) -> HRESULT {
    let d3drm: *mut d3drm = impl_from_IDirect3DRM(iface);
    WINE_TRACE!("iface %p, mesh_builder %p.\n", iface, mesh_builder);
    return IDirect3DRM2_CreateMeshBuilder(
        core::ptr::addr_of_mut!((*d3drm).IDirect3DRM2_iface),
        mesh_builder as *mut *mut IDirect3DRMMeshBuilder2,
    );
}

unsafe extern "system" fn d3drm1_CreateFace(iface: *mut IDirect3DRM, face: *mut *mut IDirect3DRMFace) -> HRESULT {
    let mut object: *mut d3drm_face = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    hr = d3drm_face_create(core::ptr::addr_of_mut!(object));
    if hr < 0 {
        return hr;
    }

    *face = core::ptr::addr_of_mut!((*object).IDirect3DRMFace_iface);

    return S_OK;
}

unsafe extern "system" fn d3drm1_CreateAnimation(iface: *mut IDirect3DRM, animation: *mut *mut IDirect3DRMAnimation) -> HRESULT {
    let mut object: *mut d3drm_animation = core::ptr::null_mut();
    let mut hr: HRESULT;

    if animation.is_null() {
        return D3DRMERR_BADVALUE;
    }

    hr = d3drm_animation_create(core::ptr::addr_of_mut!(object), iface);
    if hr < 0 {
        return hr;
    }

    *animation = core::ptr::addr_of_mut!((*object).IDirect3DRMAnimation_iface);

    return S_OK;
}
unsafe extern "system" fn d3drm1_CreateAnimationSet(
    iface: *mut IDirect3DRM,
    set: *mut *mut IDirect3DRMAnimationSet,
) -> HRESULT {
    // FIXME("iface %p, set %p stub!\n", iface, set);
    E_NOTIMPL
}

unsafe extern "system" fn d3drm1_CreateTexture(
    iface: *mut IDirect3DRM,
    image: *mut D3DRMIMAGE,
    texture: *mut *mut IDirect3DRMTexture,
) -> HRESULT {
    let d3drm: *mut d3drm = impl_from_IDirect3DRM(iface);
    let mut texture3: *mut IDirect3DRMTexture3 = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    if texture.is_null() {
        return D3DRMERR_BADVALUE;
    }

    hr = IDirect3DRM3_CreateTexture(
        core::ptr::addr_of_mut!((*d3drm).IDirect3DRM3_iface),
        image,
        core::ptr::addr_of_mut!(texture3),
    );
    if hr < 0 {
        *texture = core::ptr::null_mut();
        return hr;
    }

    hr = IDirect3DRMTexture3_QueryInterface(
        texture3,
        core::ptr::addr_of!(IID_IDirect3DRMTexture),
        texture as *mut *mut core::ffi::c_void,
    );
    IDirect3DRMTexture3_Release(texture3);

    return hr;
}

unsafe extern "system" fn d3drm1_CreateLight(
    iface: *mut IDirect3DRM,
    type_0: D3DRMLIGHTTYPE,
    color: D3DCOLOR,
    light: *mut *mut IDirect3DRMLight,
) -> HRESULT {
    let d3drm: *mut d3drm = impl_from_IDirect3DRM(iface);
    WINE_TRACE!("iface %p, type %#x, color 0x%08lx, light %p.\n", iface, type_0 as u32, color, light);
    return IDirect3DRM3_CreateLight(
        core::ptr::addr_of_mut!((*d3drm).IDirect3DRM3_iface),
        type_0,
        color,
        light,
    );
}

unsafe extern "system" fn d3drm1_CreateLightRGB(iface: *mut IDirect3DRM, type_: D3DRMLIGHTTYPE, red: D3DVALUE, green: D3DVALUE, blue: D3DVALUE, light: *mut *mut IDirect3DRMLight) -> HRESULT {
    let d3drm: *mut d3drm = impl_from_IDirect3DRM(iface);

    return IDirect3DRM3_CreateLightRGB(core::ptr::addr_of_mut!((*d3drm).IDirect3DRM3_iface), type_, red, green, blue, light);
}

unsafe extern "system" fn d3drm1_CreateMaterial(iface: *mut IDirect3DRM, power: D3DVALUE, material: *mut *mut IDirect3DRMMaterial) -> HRESULT {
    let d3drm: *mut d3drm = impl_from_IDirect3DRM(iface);

    return IDirect3DRM3_CreateMaterial(core::ptr::addr_of_mut!((*d3drm).IDirect3DRM3_iface), power, material as *mut *mut IDirect3DRMMaterial2);
}

unsafe extern "system" fn d3drm1_CreateDevice(
    mut iface: *mut IDirect3DRM,
    mut width: DWORD,
    mut height: DWORD,
    mut device: *mut *mut IDirect3DRMDevice,
) -> HRESULT {
    WINE_TRACE!("iface %p, width %lu, height %lu, device %p.\n", iface, width, height, device);
    if device.is_null() {
        return D3DRMERR_BADVALUE;
    }
    *device = ::core::ptr::null_mut::<IDirect3DRMDevice>();
    return D3DRMERR_BADDEVICE;
}

unsafe extern "system" fn d3drm1_CreateDeviceFromSurface(iface: *mut IDirect3DRM, guid: *mut GUID, ddraw: *mut IDirectDraw, backbuffer: *mut IDirectDrawSurface, device: *mut *mut IDirect3DRMDevice) -> HRESULT {
    let mut object: *mut d3drm_device = core::ptr::null_mut();
    let mut hr: HRESULT;

    if device.is_null() {
        return D3DRMERR_BADVALUE;
    }
    *device = core::ptr::null_mut();

    if backbuffer.is_null() || ddraw.is_null() {
        return D3DRMERR_BADDEVICE;
    }

    hr = d3drm_device_create(core::ptr::addr_of_mut!(object), iface);
    if hr < 0 {
        return hr;
    }

    hr = d3drm_device_init(object, 1, ddraw, backbuffer, (TRUE) as BOOL);
    if hr >= 0 {
        *device = core::ptr::addr_of_mut!((*object).IDirect3DRMDevice_iface) as *mut IDirect3DRMDevice;
    } else {
        d3drm_device_destroy(object);
    }

    return hr;
}

unsafe extern "system" fn d3drm1_CreateDeviceFromD3D(
    iface: *mut IDirect3DRM,
    d3d: *mut IDirect3D,
    d3d_device: *mut IDirect3DDevice,
    device: *mut *mut IDirect3DRMDevice,
) -> HRESULT {
    let mut object: *mut d3drm_device = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    if device.is_null() {
        return D3DRMERR_BADVALUE;
    }
    *device = core::ptr::null_mut();

    hr = d3drm_device_create(core::ptr::addr_of_mut!(object), iface);
    if hr < 0 {
        return hr;
    }

    hr = IDirect3DRMDevice_InitFromD3D(
        core::ptr::addr_of_mut!((*object).IDirect3DRMDevice_iface),
        d3d,
        d3d_device,
    );
    if hr < 0 {
        d3drm_device_destroy(object);
        return hr;
    }
    *device = core::ptr::addr_of_mut!((*object).IDirect3DRMDevice_iface);

    return D3DRM_OK;
}

unsafe extern "system" fn d3drm1_CreateDeviceFromClipper(
    iface: *mut IDirect3DRM,
    clipper: *mut IDirectDrawClipper,
    guid: *mut GUID,
    width: i32,
    height: i32,
    device: *mut *mut IDirect3DRMDevice,
) -> HRESULT {
    let mut object: *mut d3drm_device = core::ptr::null_mut();
    let mut ddraw: *mut IDirectDraw = core::ptr::null_mut();
    let mut render_target: *mut IDirectDrawSurface = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    WINE_TRACE!("iface %p, clipper %p, guid %s, width %d, height %d, device %p.\n", iface, clipper, debugstr_guid(guid), width, height, device);

    if device.is_null() {
        return D3DRMERR_BADVALUE;
    }
    *device = core::ptr::null_mut();

    if clipper.is_null() || width == 0 || height == 0 {
        return D3DRMERR_BADVALUE;
    }

    hr = DirectDrawCreate(core::ptr::null_mut(), core::ptr::addr_of_mut!(ddraw), core::ptr::null_mut());
    if hr < 0 {
        return hr;
    }

    hr = d3drm_device_create(core::ptr::addr_of_mut!(object), iface);
    if hr < 0 {
        IDirectDraw_Release(ddraw);
        return hr;
    }

    hr = d3drm_device_create_surfaces_from_clipper(
        object,
        ddraw,
        clipper,
        width,
        height,
        core::ptr::addr_of_mut!(render_target),
    );
    if hr < 0 {
        IDirectDraw_Release(ddraw);
        d3drm_device_destroy(object);
        return hr;
    }

    hr = d3drm_device_init(object, 1, ddraw, render_target, (TRUE) as BOOL);
    IDirectDraw_Release(ddraw);
    IDirectDrawSurface_Release(render_target);
    if hr < 0 {
        d3drm_device_destroy(object);
    } else {
        *device = core::ptr::addr_of_mut!((*object).IDirect3DRMDevice_iface);
    }

    return hr;
}

unsafe extern "system" fn d3drm1_CreateTextureFromSurface(
    iface: *mut IDirect3DRM,
    surface: *mut IDirectDrawSurface,
    texture: *mut *mut IDirect3DRMTexture,
) -> HRESULT {
    let d3drm: *mut d3drm = impl_from_IDirect3DRM(iface);
    let mut texture3: *mut IDirect3DRMTexture3 = core::ptr::null_mut::<IDirect3DRMTexture3>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("iface %p, surface %p, texture %p.\n", iface, surface, texture);
    if texture.is_null() {
        return D3DRMERR_BADVALUE;
    }
    hr = IDirect3DRM3_CreateTextureFromSurface(
        &raw mut (*d3drm).IDirect3DRM3_iface,
        surface,
        &raw mut texture3,
    );
    if hr < 0 {
        *texture = core::ptr::null_mut::<IDirect3DRMTexture>();
        return hr;
    }
    hr = IDirect3DRMTexture3_QueryInterface(
        texture3,
        &raw const IID_IDirect3DRMTexture,
        texture as *mut *mut core::ffi::c_void,
    );
    IDirect3DRMTexture3_Release(texture3);

    return hr;
}
unsafe extern "system" fn d3drm1_CreateShadow(
    iface: *mut IDirect3DRM,
    visual: *mut IDirect3DRMVisual,
    light: *mut IDirect3DRMLight,
    px: D3DVALUE,
    py: D3DVALUE,
    pz: D3DVALUE,
    nx: D3DVALUE,
    ny: D3DVALUE,
    nz: D3DVALUE,
    shadow: *mut *mut IDirect3DRMVisual,
) -> HRESULT {
    // FIXME("iface %p, visual %p, light %p, px %.8e, py %.8e, pz %.8e, nx %.8e, ny %.8e, nz %.8e, shadow %p stub!\n", iface, visual, light, px, py, pz, nx, ny, nz, shadow);
    E_NOTIMPL
}

unsafe extern "system" fn d3drm1_CreateViewport(
    iface: *mut IDirect3DRM,
    device: *mut IDirect3DRMDevice,
    camera: *mut IDirect3DRMFrame,
    x: DWORD,
    y: DWORD,
    width: DWORD,
    height: DWORD,
    viewport: *mut *mut IDirect3DRMViewport,
) -> HRESULT {
    let d3drm: *mut d3drm = impl_from_IDirect3DRM(iface);
    let mut device3: *mut IDirect3DRMDevice3 = core::ptr::null_mut::<IDirect3DRMDevice3>();
    let mut camera3: *mut IDirect3DRMFrame3 = core::ptr::null_mut::<IDirect3DRMFrame3>();
    let mut viewport2: *mut IDirect3DRMViewport2 = core::ptr::null_mut::<IDirect3DRMViewport2>();
    let mut hr: HRESULT = 0;

    WINE_TRACE!("iface %p, device %p, camera %p, x %lu, y %lu, width %lu, height %lu, viewport %p.\n", iface, device, camera, x, y, width, height, viewport);

    if viewport.is_null() {
        return D3DRMERR_BADVALUE;
    }
    *viewport = core::ptr::null_mut::<IDirect3DRMViewport>();

    if device.is_null() || camera.is_null() {
        return D3DRMERR_BADOBJECT;
    }

    hr = IDirect3DRMDevice_QueryInterface(
        device,
        &raw const IID_IDirect3DRMDevice3,
        core::ptr::addr_of_mut!(device3) as *mut *mut core::ffi::c_void,
    );
    if hr < 0 {
        return hr;
    }

    hr = IDirect3DRMFrame_QueryInterface(
        camera,
        &raw const IID_IDirect3DRMFrame3,
        core::ptr::addr_of_mut!(camera3) as *mut *mut core::ffi::c_void,
    );
    if hr < 0 {
        IDirect3DRMDevice3_Release(device3);
        return hr;
    }

    hr = IDirect3DRM3_CreateViewport(
        &raw mut (*d3drm).IDirect3DRM3_iface,
        device3,
        camera3,
        x,
        y,
        width,
        height,
        core::ptr::addr_of_mut!(viewport2),
    );
    IDirect3DRMDevice3_Release(device3);
    IDirect3DRMFrame3_Release(camera3);
    if hr < 0 {
        return hr;
    }

    hr = IDirect3DRMViewport2_QueryInterface(
        viewport2,
        &raw const IID_IDirect3DRMViewport,
        viewport as *mut *mut core::ffi::c_void,
    );
    IDirect3DRMViewport2_Release(viewport2);

    return hr;
}

unsafe extern "system" fn d3drm1_CreateWrap(
    iface: *mut IDirect3DRM,
    type_0: D3DRMWRAPTYPE,
    frame: *mut IDirect3DRMFrame,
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
    wrap: *mut *mut IDirect3DRMWrap,
) -> HRESULT {
    let mut object: *mut d3drm_wrap = core::ptr::null_mut::<d3drm_wrap>();
    let mut hr: HRESULT = 0;
    WINE_FIXME!("iface %p, type %#x, frame %p, ox %.8e, oy %.8e, oz %.8e, dx %.8e, dy %.8e, dz %.8e, ux %.8e, uy %.8e, uz %.8e, ou %.8e, ov %.8e, su %.8e, sv %.8e, wrap %p, semi-stub.\n", iface, type_0 as core::ffi::c_uint, frame, ox as core::ffi::c_double, oy as core::ffi::c_double, oz as core::ffi::c_double, dx as core::ffi::c_double, dy as core::ffi::c_double, dz as core::ffi::c_double, ux as core::ffi::c_double, uy as core::ffi::c_double, uz as core::ffi::c_double, ou as core::ffi::c_double, ov as core::ffi::c_double, su as core::ffi::c_double, sv as core::ffi::c_double, wrap);
    if wrap.is_null() {
        return D3DRMERR_BADVALUE;
    }
    hr = d3drm_wrap_create(core::ptr::addr_of_mut!(object), iface);
    if hr < 0 {
        return hr;
    }
    *wrap = core::ptr::addr_of_mut!((*object).IDirect3DRMWrap_iface);
    return S_OK;
}
unsafe extern "system" fn d3drm1_CreateUserVisual(
    iface: *mut IDirect3DRM,
    cb: D3DRMUSERVISUALCALLBACK,
    ctx: *mut core::ffi::c_void,
    visual: *mut *mut IDirect3DRMUserVisual,
) -> HRESULT {
    // FIXME("iface %p, cb %p, ctx %p visual %p stub!\n", iface, cb, ctx, visual);
    E_NOTIMPL
}

unsafe extern "system" fn d3drm1_LoadTexture(iface: *mut IDirect3DRM, filename: *const i8, texture: *mut *mut IDirect3DRMTexture) -> HRESULT {
    let mut object: *mut d3drm_texture = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    if texture.is_null() {
        return D3DRMERR_BADVALUE;
    }

    if {
        hr = d3drm_texture_create(core::ptr::addr_of_mut!(object), iface);
        hr
    } < 0
    {
        return hr;
    }

    *texture = core::ptr::addr_of_mut!((*object).IDirect3DRMTexture_iface);
    if {
        hr = IDirect3DRMTexture_InitFromFile(*texture, filename);
        hr
    } < 0
    {
        IDirect3DRMTexture_Release(*texture);
        *texture = core::ptr::null_mut();
        if filename.is_null() {
            return D3DRMERR_BADVALUE;
        }

        return if hr == D3DRMERR_BADOBJECT {
            D3DRMERR_FILENOTFOUND
        } else {
            hr
        };
    }

    return D3DRM_OK;
}

unsafe extern "system" fn d3drm1_LoadTextureFromResource(
    iface: *mut IDirect3DRM,
    resource: HRSRC,
    texture: *mut *mut IDirect3DRMTexture,
) -> HRESULT {
    let mut object: *mut d3drm_texture = core::ptr::null_mut();
    let mut hr: HRESULT;

    FIXME!(
        "iface %p, resource %p, texture %p stub!\n",
        iface,
        resource,
        texture
    );

    hr = d3drm_texture_create(core::ptr::addr_of_mut!(object), iface);
    if hr < 0 {
        return hr;
    }

    *texture = core::ptr::addr_of_mut!((*object).IDirect3DRMTexture_iface);

    return D3DRM_OK;
}
unsafe extern "system" fn d3drm1_SetSearchPath(
    iface: *mut IDirect3DRM,
    path: *const i8,
) -> HRESULT {
    // FIXME("iface %p, path %s stub!\n", iface, debugstr_a(path));
    E_NOTIMPL
}
unsafe extern "system" fn d3drm1_AddSearchPath(
    iface: *mut IDirect3DRM,
    path: *const i8,
) -> HRESULT {
    // FIXME("iface %p, path %s stub!\n", iface, debugstr_a(path));
    E_NOTIMPL
}
unsafe extern "system" fn d3drm1_GetSearchPath(
    iface: *mut IDirect3DRM,
    size: *mut DWORD,
    path: *mut i8,
) -> HRESULT {
    // FIXME("iface %p, size %p, path %p stub!\n", iface, size, path);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm1_SetDefaultTextureColors(
    iface: *mut IDirect3DRM,
    color_count: DWORD,
) -> HRESULT {
    // FIXME("iface %p, color_count %lu stub!\n", iface, color_count);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm1_SetDefaultTextureShades(
    iface: *mut IDirect3DRM,
    shade_count: DWORD,
) -> HRESULT {
    // FIXME("iface %p, shade_count %lu stub!\n", iface, shade_count);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm1_GetDevices(
    iface: *mut IDirect3DRM,
    array: *mut *mut IDirect3DRMDeviceArray,
) -> HRESULT {
    // FIXME("iface %p, array %p stub!\n", iface, array);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm1_GetNamedObject(
    iface: *mut IDirect3DRM,
    name: *const i8,
    object: *mut *mut IDirect3DRMObject,
) -> HRESULT {
    // FIXME("iface %p, name %s, object %p stub!\n", iface, debugstr_a(name), object);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm1_EnumerateObjects(
    iface: *mut IDirect3DRM,
    cb: D3DRMOBJECTCALLBACK,
    ctx: *mut core::ffi::c_void,
) -> HRESULT {
    // FIXME("iface %p, cb %p, ctx %p stub!\n", iface, cb, ctx);
    E_NOTIMPL
}

unsafe extern "system" fn d3drm1_Load(
    iface: *mut IDirect3DRM,
    source: *mut ::core::ffi::c_void,
    object_id: *mut ::core::ffi::c_void,
    iids: *mut *mut IID,
    iid_count: DWORD,
    flags: D3DRMLOADOPTIONS,
    load_cb: D3DRMLOADCALLBACK,
    load_ctx: *mut ::core::ffi::c_void,
    load_tex_cb: D3DRMLOADTEXTURECALLBACK,
    load_tex_ctx: *mut ::core::ffi::c_void,
    parent_frame: *mut IDirect3DRMFrame,
) -> HRESULT {
    let d3drm: *mut d3drm = impl_from_IDirect3DRM(iface);
    let mut parent_frame3: *mut IDirect3DRMFrame3 = core::ptr::null_mut();
    let mut hr: HRESULT = D3DRM_OK;

    if !parent_frame.is_null() {
        hr = IDirect3DRMFrame_QueryInterface(
            parent_frame,
            &raw const IID_IDirect3DRMFrame3,
            &raw mut parent_frame3 as *mut *mut ::core::ffi::c_void,
        );
    }
    if hr >= 0 {
        hr = IDirect3DRM3_Load(
            &raw mut (*d3drm).IDirect3DRM3_iface,
            source,
            object_id,
            iids,
            iid_count,
            flags,
            load_cb,
            load_ctx,
            load_tex_cb,
            load_tex_ctx,
            parent_frame3,
        );
    }
    if !parent_frame3.is_null() {
        IDirect3DRMFrame3_Release(parent_frame3);
    }

    return hr;
}
unsafe extern "system" fn d3drm1_Tick(iface: *mut IDirect3DRM, tick: D3DVALUE) -> HRESULT {
    // FIXME("iface %p, tick %.8e stub!\n", iface, tick);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm2_QueryInterface(iface: *mut IDirect3DRM2, riid: *const IID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let d3drm: *mut d3drm = impl_from_IDirect3DRM2(iface);

    return d3drm1_QueryInterface(core::ptr::addr_of_mut!((*d3drm).IDirect3DRM_iface), riid, out);
}

unsafe extern "system" fn d3drm2_AddRef(iface: *mut IDirect3DRM2) -> ULONG {
    let d3drm: *mut d3drm = impl_from_IDirect3DRM2(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*d3drm).ref2)) as ULONG;

    if refcount == 1 {
        InterlockedIncrement(core::ptr::addr_of_mut!((*d3drm).iface_count));
    }

    return refcount;
}

unsafe extern "system" fn d3drm2_Release(iface: *mut IDirect3DRM2) -> ULONG {
    let d3drm: *mut d3drm = impl_from_IDirect3DRM2(iface);
    let mut refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*d3drm).ref2)) as ULONG;

    if refcount == 0 && InterlockedDecrement(core::ptr::addr_of_mut!((*d3drm).iface_count)) == 0 {
        d3drm_destroy(d3drm);
    }

    return refcount;
}
unsafe extern "system" fn d3drm2_CreateObject(
    iface: *mut IDirect3DRM2,
    clsid: *const CLSID,
    outer: *mut IUnknown,
    iid: *const IID,
    out: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let d3drm: *mut d3drm = impl_from_IDirect3DRM2(iface);

    return IDirect3DRM3_CreateObject(
        core::ptr::addr_of_mut!((*d3drm).IDirect3DRM3_iface),
        clsid,
        outer,
        iid,
        out,
    );
}
unsafe extern "system" fn d3drm2_CreateFrame(
    iface: *mut IDirect3DRM2,
    parent_frame: *mut IDirect3DRMFrame,
    frame: *mut *mut IDirect3DRMFrame2,
) -> HRESULT {
    let d3drm: *mut d3drm = impl_from_IDirect3DRM2(iface);
    let mut object: *mut d3drm_frame = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = d3drm_frame_create(
        core::ptr::addr_of_mut!(object),
        parent_frame as *mut IUnknown,
        core::ptr::addr_of_mut!((*d3drm).IDirect3DRM_iface),
    );
    if hr < 0 {
        return hr;
    }

    *frame = core::ptr::addr_of_mut!((*object).IDirect3DRMFrame2_iface);

    return D3DRM_OK;
}

unsafe extern "system" fn d3drm2_CreateMesh(iface: *mut IDirect3DRM2, mesh: *mut *mut IDirect3DRMMesh) -> HRESULT {
    let d3drm: *mut d3drm = impl_from_IDirect3DRM2(iface);

    return IDirect3DRM3_CreateMesh(core::ptr::addr_of_mut!((*d3drm).IDirect3DRM3_iface), mesh);
}

unsafe extern "system" fn d3drm2_CreateMeshBuilder(iface: *mut IDirect3DRM2, mesh_builder: *mut *mut IDirect3DRMMeshBuilder2) -> HRESULT {
    let d3drm: *mut d3drm = impl_from_IDirect3DRM2(iface);
    let mut object: *mut d3drm_mesh_builder = core::ptr::null_mut();
    let mut hr: HRESULT;

    TRACE!("iface %p, mesh_builder %p.\n", iface, mesh_builder);

    hr = d3drm_mesh_builder_create(core::ptr::addr_of_mut!(object), core::ptr::addr_of_mut!((*d3drm).IDirect3DRM_iface));
    if hr < 0 {
        return hr;
    }

    *mesh_builder = core::ptr::addr_of_mut!((*object).IDirect3DRMMeshBuilder2_iface);

    return S_OK;
}

unsafe extern "system" fn d3drm2_CreateFace(iface: *mut IDirect3DRM2, face: *mut *mut IDirect3DRMFace) -> HRESULT {
    let d3drm: *mut d3drm = impl_from_IDirect3DRM2(iface);
    TRACE!("iface %p, face %p.\n", iface, face);
    return IDirect3DRM_CreateFace(core::ptr::addr_of_mut!((*d3drm).IDirect3DRM_iface), face);
}
unsafe extern "system" fn d3drm2_CreateAnimation(
    mut iface: *mut IDirect3DRM2,
    mut animation: *mut *mut IDirect3DRMAnimation,
) -> HRESULT {
    let mut d3drm: *mut d3drm = impl_from_IDirect3DRM2(iface);
    WINE_TRACE!("iface %p, animation %p.\n", iface, animation);
    return IDirect3DRM_CreateAnimation(
        core::ptr::addr_of_mut!((*d3drm).IDirect3DRM_iface),
        animation,
    );
}
unsafe extern "system" fn d3drm2_CreateAnimationSet(
    iface: *mut IDirect3DRM2,
    set: *mut *mut IDirect3DRMAnimationSet,
) -> HRESULT {
    // FIXME("iface %p, set %p stub!\n", iface, set);
    E_NOTIMPL
}

unsafe extern "system" fn d3drm2_CreateTexture(
    iface: *mut IDirect3DRM2,
    image: *mut D3DRMIMAGE,
    texture: *mut *mut IDirect3DRMTexture2,
) -> HRESULT {
    let mut d3drm: *mut d3drm = impl_from_IDirect3DRM2(iface);
    let mut texture3: *mut IDirect3DRMTexture3 = core::ptr::null_mut();
    let mut hr: HRESULT;

    if texture.is_null() {
        return D3DRMERR_BADVALUE;
    }

    if {
        hr = IDirect3DRM3_CreateTexture(
            core::ptr::addr_of_mut!((*d3drm).IDirect3DRM3_iface),
            image,
            core::ptr::addr_of_mut!(texture3),
        );
        hr
    } < 0
    {
        *texture = core::ptr::null_mut();
        return hr;
    }

    hr = IDirect3DRMTexture3_QueryInterface(
        texture3,
        core::ptr::addr_of!(IID_IDirect3DRMTexture2),
        texture as *mut *mut core::ffi::c_void,
    );
    IDirect3DRMTexture3_Release(texture3);

    return hr;
}

unsafe extern "system" fn d3drm2_CreateLight(
    iface: *mut IDirect3DRM2,
    type_: D3DRMLIGHTTYPE,
    color: D3DCOLOR,
    light: *mut *mut IDirect3DRMLight,
) -> HRESULT {
    let mut d3drm: *mut d3drm = impl_from_IDirect3DRM2(iface);

    TRACE!(
        "iface %p, type %#x, color 0x%08lx, light %p.\n",
        iface,
        type_ as u32,
        color,
        light
    );

    return IDirect3DRM3_CreateLight(
        core::ptr::addr_of_mut!((*d3drm).IDirect3DRM3_iface),
        type_,
        color,
        light,
    );
}

unsafe extern "system" fn d3drm2_CreateLightRGB(iface: *mut IDirect3DRM2, type_0: D3DRMLIGHTTYPE, red: D3DVALUE, green: D3DVALUE, blue: D3DVALUE, light: *mut *mut IDirect3DRMLight) -> HRESULT {
    let mut d3drm: *mut d3drm = impl_from_IDirect3DRM2(iface);

    return IDirect3DRM3_CreateLightRGB(core::ptr::addr_of_mut!((*d3drm).IDirect3DRM3_iface), type_0, red, green, blue, light);
}

unsafe extern "system" fn d3drm2_CreateMaterial(
    iface: *mut IDirect3DRM2,
    power: D3DVALUE,
    material: *mut *mut IDirect3DRMMaterial,
) -> HRESULT {
    let d3drm: *mut d3drm = impl_from_IDirect3DRM2(iface);

    return IDirect3DRM3_CreateMaterial(
        core::ptr::addr_of_mut!((*d3drm).IDirect3DRM3_iface),
        power,
        material as *mut *mut IDirect3DRMMaterial2,
    );
}
unsafe extern "system" fn d3drm2_CreateDevice(
    iface: *mut IDirect3DRM2,
    width: DWORD,
    height: DWORD,
    device: *mut *mut IDirect3DRMDevice2,
) -> HRESULT {
    if device.is_null() {
        return D3DRMERR_BADVALUE;
    }
    *device = core::ptr::null_mut();

    return D3DRMERR_BADDEVICE;
}
unsafe extern "system" fn d3drm2_CreateDeviceFromSurface(iface: *mut IDirect3DRM2, guid: *mut GUID, ddraw: *mut IDirectDraw, backbuffer: *mut IDirectDrawSurface, device: *mut *mut IDirect3DRMDevice2) -> HRESULT {
    let mut d3drm: *mut d3drm = impl_from_IDirect3DRM2(iface);
    let mut device3: *mut IDirect3DRMDevice3 = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    if device.is_null() {
        return D3DRMERR_BADVALUE;
    }
    *device = core::ptr::null_mut();
    hr = IDirect3DRM3_CreateDeviceFromSurface(&raw mut (*d3drm).IDirect3DRM3_iface, guid, ddraw, backbuffer, 0, &raw mut device3);
    if hr < 0 {
        return hr;
    }

    hr = IDirect3DRMDevice3_QueryInterface(device3, &raw const IID_IDirect3DRMDevice2, device as *mut *mut core::ffi::c_void);
    IDirect3DRMDevice3_Release(device3);

    return hr;
}

unsafe extern "system" fn d3drm2_CreateDeviceFromD3D(
    iface: *mut IDirect3DRM2,
    d3d: *mut IDirect3D2,
    d3d_device: *mut IDirect3DDevice2,
    device: *mut *mut IDirect3DRMDevice2,
) -> HRESULT {
    let d3drm: *mut d3drm = impl_from_IDirect3DRM2(iface);
    let mut device3: *mut IDirect3DRMDevice3 = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    if device.is_null() {
        return D3DRMERR_BADVALUE;
    }
    *device = core::ptr::null_mut();

    hr = IDirect3DRM3_CreateDeviceFromD3D(
        core::ptr::addr_of_mut!((*d3drm).IDirect3DRM3_iface),
        d3d,
        d3d_device,
        core::ptr::addr_of_mut!(device3),
    );
    if hr < 0 {
        return hr;
    }

    hr = IDirect3DRMDevice3_QueryInterface(
        device3,
        core::ptr::addr_of!(IID_IDirect3DRMDevice2),
        device as *mut *mut core::ffi::c_void,
    );
    IDirect3DRMDevice3_Release(device3);

    return hr;
}
unsafe extern "system" fn d3drm2_CreateDeviceFromClipper(
    mut iface: *mut IDirect3DRM2,
    mut clipper: *mut IDirectDrawClipper,
    mut guid: *mut GUID,
    mut width: i32,
    mut height: i32,
    mut device: *mut *mut IDirect3DRMDevice2,
) -> HRESULT {
    let mut d3drm: *mut d3drm = impl_from_IDirect3DRM2(iface);
    let mut device3: *mut IDirect3DRMDevice3 = core::ptr::null_mut::<IDirect3DRMDevice3>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("iface %p, clipper %p, guid %s, width %d, height %d, device %p.\n", iface, clipper, debugstr_guid(guid), width, height, device);
    if device.is_null() {
        return D3DRMERR_BADVALUE;
    }
    *device = core::ptr::null_mut::<IDirect3DRMDevice2>();
    hr = IDirect3DRM3_CreateDeviceFromClipper(
        core::ptr::addr_of_mut!((*d3drm).IDirect3DRM3_iface),
        clipper,
        guid,
        width,
        height,
        core::ptr::addr_of_mut!(device3),
    );
    if hr < 0 {
        return hr;
    }

    hr = IDirect3DRMDevice3_QueryInterface(
        device3,
        core::ptr::addr_of!(IID_IDirect3DRMDevice2),
        device as *mut *mut core::ffi::c_void,
    );
    IDirect3DRMDevice3_Release(device3);

    return hr;
}

unsafe extern "system" fn d3drm2_CreateTextureFromSurface(iface: *mut IDirect3DRM2, surface: *mut IDirectDrawSurface, texture: *mut *mut IDirect3DRMTexture2) -> HRESULT {
    let d3drm: *mut d3drm = impl_from_IDirect3DRM2(iface);
    let mut texture3: *mut IDirect3DRMTexture3 = core::ptr::null_mut();
    let mut hr: HRESULT;

    if texture.is_null() {
        return D3DRMERR_BADVALUE;
    }

    hr = IDirect3DRM3_CreateTextureFromSurface(core::ptr::addr_of_mut!((*d3drm).IDirect3DRM3_iface), surface, core::ptr::addr_of_mut!(texture3));
    if hr < 0 {
        *texture = core::ptr::null_mut();
        return hr;
    }

    hr = IDirect3DRMTexture3_QueryInterface(texture3, core::ptr::addr_of!(IID_IDirect3DRMTexture2), texture as *mut *mut core::ffi::c_void);
    IDirect3DRMTexture3_Release(texture3);

    return hr;
}
unsafe extern "system" fn d3drm2_CreateShadow(
    iface: *mut IDirect3DRM2,
    visual: *mut IDirect3DRMVisual,
    light: *mut IDirect3DRMLight,
    px: D3DVALUE,
    py: D3DVALUE,
    pz: D3DVALUE,
    nx: D3DVALUE,
    ny: D3DVALUE,
    nz: D3DVALUE,
    shadow: *mut *mut IDirect3DRMVisual,
) -> HRESULT {
    // FIXME("iface %p, visual %p, light %p, px %.8e, py %.8e, pz %.8e, nx %.8e, ny %.8e, nz %.8e, shadow %p stub!\n", iface, visual, light, px, py, pz, nx, ny, nz, shadow);
    E_NOTIMPL
}

unsafe extern "system" fn d3drm2_CreateViewport(iface: *mut IDirect3DRM2, device: *mut IDirect3DRMDevice, camera: *mut IDirect3DRMFrame, x: DWORD, y: DWORD, width: DWORD, height: DWORD, viewport: *mut *mut IDirect3DRMViewport) -> HRESULT {
    let d3drm: *mut d3drm = impl_from_IDirect3DRM2(iface);
    let mut device3: *mut IDirect3DRMDevice3 = core::ptr::null_mut();
    let mut camera3: *mut IDirect3DRMFrame3 = core::ptr::null_mut();
    let mut viewport2: *mut IDirect3DRMViewport2 = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("iface %p, device %p, camera %p, x %lu, y %lu, width %lu, height %lu, viewport %p.\n", iface, device, camera, x, y, width, height, viewport);

    if viewport.is_null() {
        return D3DRMERR_BADVALUE;
    }
    *viewport = core::ptr::null_mut();

    if device.is_null() || camera.is_null() {
        return D3DRMERR_BADOBJECT;
    }

    hr = IDirect3DRMDevice_QueryInterface(
        device,
        &raw const IID_IDirect3DRMDevice3,
        &raw mut device3 as *mut *mut core::ffi::c_void,
    );
    if hr < 0 {
        return hr;
    }

    hr = IDirect3DRMFrame_QueryInterface(
        camera,
        &raw const IID_IDirect3DRMFrame3,
        &raw mut camera3 as *mut *mut core::ffi::c_void,
    );
    if hr < 0 {
        IDirect3DRMDevice3_Release(device3);
        return hr;
    }

    hr = IDirect3DRM3_CreateViewport(
        core::ptr::addr_of_mut!((*d3drm).IDirect3DRM3_iface),
        device3,
        camera3,
        x,
        y,
        width,
        height,
        &raw mut viewport2,
    );
    IDirect3DRMDevice3_Release(device3);
    IDirect3DRMFrame3_Release(camera3);
    if hr < 0 {
        return hr;
    }

    hr = IDirect3DRMViewport2_QueryInterface(
        viewport2,
        &raw const IID_IDirect3DRMViewport,
        viewport as *mut *mut core::ffi::c_void,
    );
    IDirect3DRMViewport2_Release(viewport2);

    return hr;
}
unsafe extern "system" fn d3drm2_CreateWrap(
    iface: *mut IDirect3DRM2,
    type_: D3DRMWRAPTYPE,
    frame: *mut IDirect3DRMFrame,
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
    wrap: *mut *mut IDirect3DRMWrap,
) -> HRESULT {
    let d3drm: *mut d3drm = impl_from_IDirect3DRM2(iface);

    return IDirect3DRM_CreateWrap(
        &raw mut (*d3drm).IDirect3DRM_iface,
        type_,
        frame,
        ox,
        oy,
        oz,
        dx,
        dy,
        dz,
        ux,
        uy,
        uz,
        ou,
        ov,
        su,
        sv,
        wrap,
    );
}
unsafe extern "system" fn d3drm2_CreateUserVisual(
    iface: *mut IDirect3DRM2,
    cb: D3DRMUSERVISUALCALLBACK,
    ctx: *mut core::ffi::c_void,
    visual: *mut *mut IDirect3DRMUserVisual,
) -> HRESULT {
    // FIXME("iface %p, cb %p, ctx %p, visual %p stub!\n", iface, cb, ctx, visual);
    E_NOTIMPL
}

unsafe extern "system" fn d3drm2_LoadTexture(
    iface: *mut IDirect3DRM2,
    filename: *const core::ffi::c_char,
    texture: *mut *mut IDirect3DRMTexture2,
) -> HRESULT {
    let d3drm: *mut d3drm = impl_from_IDirect3DRM2(iface);
    let mut texture3: *mut IDirect3DRMTexture3 = core::ptr::null_mut();
    let mut hr: HRESULT;

    TRACE!(
        "iface %p, filename %s, texture %p.\n",
        iface,
        debugstr_a(filename),
        texture
    );

    if texture.is_null() {
        return D3DRMERR_BADVALUE;
    }

    hr = IDirect3DRM3_LoadTexture(
        core::ptr::addr_of_mut!((*d3drm).IDirect3DRM3_iface),
        filename,
        core::ptr::addr_of_mut!(texture3),
    );
    if hr < 0 {
        *texture = core::ptr::null_mut();
        return hr;
    }

    hr = IDirect3DRMTexture3_QueryInterface(
        texture3,
        core::ptr::addr_of!(IID_IDirect3DRMTexture2),
        texture as *mut *mut core::ffi::c_void,
    );
    IDirect3DRMTexture3_Release(texture3);

    return hr;
}

unsafe extern "system" fn d3drm2_LoadTextureFromResource(iface: *mut IDirect3DRM2, module: HMODULE, resource_name: *const i8, resource_type: *const i8, texture: *mut *mut IDirect3DRMTexture2) -> HRESULT {
    let d3drm: *mut d3drm = impl_from_IDirect3DRM2(iface);
    let mut object: *mut d3drm_texture = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = d3drm_texture_create(core::ptr::addr_of_mut!(object), core::ptr::addr_of_mut!((*d3drm).IDirect3DRM_iface));
    if hr < 0 {
        return hr;
    }

    *texture = core::ptr::addr_of_mut!((*object).IDirect3DRMTexture2_iface);

    return D3DRM_OK;
}
unsafe extern "system" fn d3drm2_SetSearchPath(
    iface: *mut IDirect3DRM2,
    path: *const i8,
) -> HRESULT {
    // FIXME("iface %p, path %s stub!\n", iface, debugstr_a(path));
    E_NOTIMPL
}
unsafe extern "system" fn d3drm2_AddSearchPath(
    iface: *mut IDirect3DRM2,
    path: *const i8,
) -> HRESULT {
    // FIXME("iface %p, path %s stub!\n", iface, debugstr_a(path));
    E_NOTIMPL
}
unsafe extern "system" fn d3drm2_GetSearchPath(
    iface: *mut IDirect3DRM2,
    size: *mut DWORD,
    path: *mut i8,
) -> HRESULT {
    // FIXME("iface %p, size %p, path %p stub!\n", iface, size, path);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm2_SetDefaultTextureColors(
    iface: *mut IDirect3DRM2,
    color_count: DWORD,
) -> HRESULT {
    // FIXME("iface %p, color_count %lu stub!\n", iface, color_count);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm2_SetDefaultTextureShades(
    iface: *mut IDirect3DRM2,
    shade_count: DWORD,
) -> HRESULT {
    // FIXME("iface %p, shade_count %lu stub!\n", iface, shade_count);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm2_GetDevices(
    iface: *mut IDirect3DRM2,
    array: *mut *mut IDirect3DRMDeviceArray,
) -> HRESULT {
    // FIXME("iface %p, array %p stub!\n", iface, array);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm2_GetNamedObject(
    iface: *mut IDirect3DRM2,
    name: *const i8,
    object: *mut *mut IDirect3DRMObject,
) -> HRESULT {
    // FIXME("iface %p, name %s, object %p stub!\n", iface, debugstr_a(name), object);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm2_EnumerateObjects(
    iface: *mut IDirect3DRM2,
    cb: D3DRMOBJECTCALLBACK,
    ctx: *mut core::ffi::c_void,
) -> HRESULT {
    // FIXME("iface %p, cb %p, ctx %p stub!\n", iface, cb, ctx);
    E_NOTIMPL
}

unsafe extern "system" fn d3drm2_Load(
    iface: *mut IDirect3DRM2,
    source: *mut core::ffi::c_void,
    object_id: *mut core::ffi::c_void,
    iids: *mut *mut IID,
    iid_count: DWORD,
    flags: D3DRMLOADOPTIONS,
    load_cb: D3DRMLOADCALLBACK,
    load_ctx: *mut core::ffi::c_void,
    load_tex_cb: D3DRMLOADTEXTURECALLBACK,
    load_tex_ctx: *mut core::ffi::c_void,
    parent_frame: *mut IDirect3DRMFrame,
) -> HRESULT {
    let d3drm: *mut d3drm = impl_from_IDirect3DRM2(iface);
    let mut parent_frame3: *mut IDirect3DRMFrame3 = core::ptr::null_mut();
    let mut hr: HRESULT = D3DRM_OK;

    TRACE!(
        "iface %p, source %p, object_id %p, iids %p, iid_count %lu, flags %#lx, load_cb %p, load_ctx %p, load_tex_cb %p, load_tex_ctx %p, parent_frame %p.\n",
        iface,
        source,
        object_id,
        iids,
        iid_count,
        flags,
        load_cb,
        load_ctx,
        load_tex_cb,
        load_tex_ctx,
        parent_frame
    );

    if !parent_frame.is_null() {
        hr = IDirect3DRMFrame_QueryInterface(
            parent_frame,
            &raw const IID_IDirect3DRMFrame3,
            &raw mut parent_frame3 as *mut *mut core::ffi::c_void,
        );
    }
    if hr >= 0 {
        hr = IDirect3DRM3_Load(
            &raw mut (*d3drm).IDirect3DRM3_iface,
            source,
            object_id,
            iids,
            iid_count,
            flags,
            load_cb,
            load_ctx,
            load_tex_cb,
            load_tex_ctx,
            parent_frame3,
        );
    }
    if !parent_frame3.is_null() {
        IDirect3DRMFrame3_Release(parent_frame3);
    }

    return hr;
}
unsafe extern "system" fn d3drm2_Tick(iface: *mut IDirect3DRM2, tick: D3DVALUE) -> HRESULT {
    // FIXME("iface %p, tick %.8e stub!\n", iface, tick);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm2_CreateProgressiveMesh(
    iface: *mut IDirect3DRM2,
    mesh: *mut *mut IDirect3DRMProgressiveMesh,
) -> HRESULT {
    // FIXME("iface %p, mesh %p stub!\n", iface, mesh);
    E_NOTIMPL
}

unsafe extern "system" fn d3drm3_QueryInterface(iface: *mut IDirect3DRM3, riid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let d3drm: *mut d3drm = impl_from_IDirect3DRM3(iface);

    return d3drm1_QueryInterface(core::ptr::addr_of_mut!((*d3drm).IDirect3DRM_iface), riid, out);
}

unsafe extern "system" fn d3drm3_AddRef(iface: *mut IDirect3DRM3) -> ULONG {
    let d3drm: *mut d3drm = impl_from_IDirect3DRM3(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*d3drm).ref3) as *mut LONG) as ULONG;

    if refcount == 1 {
        InterlockedIncrement(core::ptr::addr_of_mut!((*d3drm).iface_count) as *mut LONG);
    }

    return refcount;
}

unsafe extern "system" fn d3drm3_Release(iface: *mut IDirect3DRM3) -> ULONG {
    let d3drm: *mut d3drm = impl_from_IDirect3DRM3(iface);
    let refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*d3drm).ref3)) as ULONG;

    if refcount == 0 && InterlockedDecrement(core::ptr::addr_of_mut!((*d3drm).iface_count)) == 0 {
        d3drm_destroy(d3drm);
    }

    return refcount;
}
unsafe extern "system" fn d3drm3_CreateObject(
    mut iface: *mut IDirect3DRM3,
    clsid: *const CLSID,
    mut outer: *mut IUnknown,
    iid: *const IID,
    mut out: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    #[allow(non_camel_case_types)]
    struct C2RustUnnamed_62 {
        clsid: *const CLSID,
        create_object: unsafe extern "C" fn(*mut *mut ::core::ffi::c_void, *mut IDirect3DRM) -> HRESULT,
    }
    let mut d3drm: *mut d3drm = impl_from_IDirect3DRM3(iface);
    let mut object: *mut IUnknown = core::ptr::null_mut::<IUnknown>();
    let mut i: ::core::ffi::c_uint = 0;
    let mut hr: HRESULT = 0;
    static mut object_table: [C2RustUnnamed_62; 11] = [
        C2RustUnnamed_62 {
            clsid: &raw const CLSID_CDirect3DRMTexture,
            create_object: d3drm_create_texture_object,
        },
        C2RustUnnamed_62 {
            clsid: &raw const CLSID_CDirect3DRMDevice,
            create_object: d3drm_create_device_object,
        },
        C2RustUnnamed_62 {
            clsid: &raw const CLSID_CDirect3DRMViewport,
            create_object: d3drm_create_viewport_object,
        },
        C2RustUnnamed_62 {
            clsid: &raw const CLSID_CDirect3DRMFace,
            create_object: d3drm_create_face_object,
        },
        C2RustUnnamed_62 {
            clsid: &raw const CLSID_CDirect3DRMMeshBuilder,
            create_object: d3drm_create_mesh_builder_object,
        },
        C2RustUnnamed_62 {
            clsid: &raw const CLSID_CDirect3DRMFrame,
            create_object: d3drm_create_frame_object,
        },
        C2RustUnnamed_62 {
            clsid: &raw const CLSID_CDirect3DRMLight,
            create_object: d3drm_create_light_object,
        },
        C2RustUnnamed_62 {
            clsid: &raw const CLSID_CDirect3DRMMaterial,
            create_object: d3drm_create_material_object,
        },
        C2RustUnnamed_62 {
            clsid: &raw const CLSID_CDirect3DRMMesh,
            create_object: d3drm_create_mesh_object,
        },
        C2RustUnnamed_62 {
            clsid: &raw const CLSID_CDirect3DRMAnimation,
            create_object: d3drm_create_animation_object,
        },
        C2RustUnnamed_62 {
            clsid: &raw const CLSID_CDirect3DRMWrap,
            create_object: d3drm_create_wrap_object,
        },
    ];
    WINE_TRACE!("iface %p, clsid %s, outer %p, iid %s, out %p.\n", iface, debugstr_guid(clsid as *const _GUID), outer, debugstr_guid(iid as *const _GUID), out);
    if out.is_null() {
        return D3DRMERR_BADVALUE;
    }
    if clsid.is_null() || iid.is_null() {
        *out = core::ptr::null_mut();
        return D3DRMERR_BADVALUE;
    }
    if !outer.is_null() {
        WINE_FIXME!("COM aggregation for outer IUnknown (%p) not implemented. Returning E_NOTIMPL.\n", outer);
        *out = core::ptr::null_mut();
        return E_NOTIMPL;
    }
    i = 0;
    while (i as usize) < ARRAY_SIZE!(object_table) as usize {
        if IsEqualGUID!(clsid, object_table[i as usize].clsid) != false {
            hr = (object_table[i as usize].create_object)(
                &raw mut object as *mut *mut ::core::ffi::c_void,
                &raw mut (*d3drm).IDirect3DRM_iface,
            );
            if hr < 0 {
                *out = core::ptr::null_mut();
                return hr;
            }
            break;
        } else {
            i = i.wrapping_add(1);
        }
    }
    if i as usize == ARRAY_SIZE!(object_table) as usize {
        WINE_FIXME!("%s not implemented. Returning CLASSFACTORY_E_FIRST.\n", debugstr_guid(clsid as *const _GUID));
        *out = core::ptr::null_mut();
        return (CLASSFACTORY_E_FIRST) as HRESULT;
    }
    hr = ((*(*object).lpVtbl).QueryInterface)
        .unwrap_unchecked()(object, iid, out);
    if hr < 0 {
        *out = core::ptr::null_mut();
    }
    IUnknown_Release(object);
    return hr;
}

unsafe extern "system" fn d3drm3_CreateFrame(
    iface: *mut IDirect3DRM3,
    parent: *mut IDirect3DRMFrame3,
    frame: *mut *mut IDirect3DRMFrame3,
) -> HRESULT {
    let d3drm: *mut d3drm = impl_from_IDirect3DRM3(iface);
    let mut object: *mut d3drm_frame = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    hr = d3drm_frame_create(
        core::ptr::addr_of_mut!(object),
        parent as *mut IUnknown,
        core::ptr::addr_of_mut!((*d3drm).IDirect3DRM_iface),
    );
    if hr < 0 {
        return hr;
    }

    *frame = core::ptr::addr_of_mut!((*object).IDirect3DRMFrame3_iface);

    return D3DRM_OK;
}

unsafe extern "system" fn d3drm3_CreateMesh(iface: *mut IDirect3DRM3, mesh: *mut *mut IDirect3DRMMesh) -> HRESULT {
    let d3drm: *mut d3drm = impl_from_IDirect3DRM3(iface);
    let mut object: *mut d3drm_mesh = core::ptr::null_mut();
    let mut hr: HRESULT;

    WINE_TRACE!("iface %p, mesh %p.\n", iface, mesh);

    hr = d3drm_mesh_create(
        core::ptr::addr_of_mut!(object),
        core::ptr::addr_of_mut!((*d3drm).IDirect3DRM_iface),
    );
    if hr < 0 {
        return hr;
    }

    *mesh = core::ptr::addr_of_mut!((*object).IDirect3DRMMesh_iface);

    return S_OK;
}

unsafe extern "system" fn d3drm3_CreateMeshBuilder(iface: *mut IDirect3DRM3, mesh_builder: *mut *mut IDirect3DRMMeshBuilder3) -> HRESULT {
    let d3drm: *mut d3drm = impl_from_IDirect3DRM3(iface);
    let mut object: *mut d3drm_mesh_builder = core::mem::zeroed();
    let mut hr: HRESULT;

    hr = d3drm_mesh_builder_create(core::ptr::addr_of_mut!(object), core::ptr::addr_of_mut!((*d3drm).IDirect3DRM_iface));
    if hr < 0 {
        return hr;
    }

    *mesh_builder = core::ptr::addr_of_mut!((*object).IDirect3DRMMeshBuilder3_iface);

    return S_OK;
}
unsafe extern "system" fn d3drm3_CreateFace(iface: *mut IDirect3DRM3, face: *mut *mut IDirect3DRMFace2) -> HRESULT {
    let d3drm: *mut d3drm = impl_from_IDirect3DRM3(iface);
    let mut face1: *mut IDirect3DRMFace = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    hr = IDirect3DRM_CreateFace(core::ptr::addr_of_mut!((*d3drm).IDirect3DRM_iface), core::ptr::addr_of_mut!(face1));
    if hr < 0 {
        return hr;
    }

    hr = IDirect3DRMFace_QueryInterface(face1, core::ptr::addr_of!(IID_IDirect3DRMFace2), face as *mut *mut core::ffi::c_void);
    IDirect3DRMFace_Release(face1);

    return hr;
}

unsafe extern "system" fn d3drm3_CreateAnimation(iface: *mut IDirect3DRM3, animation: *mut *mut IDirect3DRMAnimation2) -> HRESULT {
    let d3drm: *mut d3drm = impl_from_IDirect3DRM3(iface);
    let mut object: *mut d3drm_animation = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    hr = d3drm_animation_create(core::ptr::addr_of_mut!(object), core::ptr::addr_of_mut!((*d3drm).IDirect3DRM_iface));
    if (hr < 0) {
        return hr;
    }

    *animation = core::ptr::addr_of_mut!((*object).IDirect3DRMAnimation2_iface);

    return hr;
}
unsafe extern "system" fn d3drm3_CreateAnimationSet(
    iface: *mut IDirect3DRM3,
    set: *mut *mut IDirect3DRMAnimationSet2,
) -> HRESULT {
    // FIXME("iface %p, set %p stub!\n", iface, set);
    E_NOTIMPL
}

unsafe extern "system" fn d3drm3_CreateTexture(
    iface: *mut IDirect3DRM3,
    image: *mut D3DRMIMAGE,
    texture: *mut *mut IDirect3DRMTexture3,
) -> HRESULT {
    let d3drm: *mut d3drm = impl_from_IDirect3DRM3(iface);
    let mut object: *mut d3drm_texture = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    if texture.is_null() {
        return D3DRMERR_BADVALUE;
    }

    hr = d3drm_texture_create(core::ptr::addr_of_mut!(object), core::ptr::addr_of_mut!((*d3drm).IDirect3DRM_iface));
    if hr < 0 {
        return hr;
    }

    *texture = core::ptr::addr_of_mut!((*object).IDirect3DRMTexture3_iface);

    if IDirect3DRMTexture3_InitFromImage(*texture, image) < 0 {
        IDirect3DRMTexture3_Release(*texture);
        *texture = core::ptr::null_mut();
        return D3DRMERR_BADVALUE;
    }

    return D3DRM_OK;
}
unsafe extern "system" fn d3drm3_CreateLight(
    iface: *mut IDirect3DRM3,
    type_: D3DRMLIGHTTYPE,
    color: D3DCOLOR,
    light: *mut *mut IDirect3DRMLight,
) -> HRESULT {
    let d3drm: *mut d3drm = impl_from_IDirect3DRM3(iface);
    let mut object: *mut d3drm_light = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = d3drm_light_create(
        core::ptr::addr_of_mut!(object),
        core::ptr::addr_of_mut!((*d3drm).IDirect3DRM_iface),
    );
    if hr >= 0 {
        IDirect3DRMLight_SetType(core::ptr::addr_of_mut!((*object).IDirect3DRMLight_iface), type_);
        IDirect3DRMLight_SetColor(core::ptr::addr_of_mut!((*object).IDirect3DRMLight_iface), color);
    }

    *light = core::ptr::addr_of_mut!((*object).IDirect3DRMLight_iface);

    return hr;
}

unsafe extern "system" fn d3drm3_CreateLightRGB(iface: *mut IDirect3DRM3, type_: D3DRMLIGHTTYPE, red: D3DVALUE, green: D3DVALUE, blue: D3DVALUE, light: *mut *mut IDirect3DRMLight) -> HRESULT {
    let d3drm: *mut d3drm = impl_from_IDirect3DRM3(iface);
    let mut object: *mut d3drm_light = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = d3drm_light_create(core::ptr::addr_of_mut!(object), core::ptr::addr_of_mut!((*d3drm).IDirect3DRM_iface));
    if hr >= 0 {
        IDirect3DRMLight_SetType(core::ptr::addr_of_mut!((*object).IDirect3DRMLight_iface), type_);
        IDirect3DRMLight_SetColorRGB(core::ptr::addr_of_mut!((*object).IDirect3DRMLight_iface), red, green, blue);
    }

    *light = core::ptr::addr_of_mut!((*object).IDirect3DRMLight_iface);

    return hr;
}

unsafe extern "system" fn d3drm3_CreateMaterial(
    iface: *mut IDirect3DRM3,
    power: D3DVALUE,
    material: *mut *mut IDirect3DRMMaterial2,
) -> HRESULT {
    let d3drm: *mut d3drm = impl_from_IDirect3DRM3(iface);
    let mut object: *mut d3drm_material = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = d3drm_material_create(
        core::ptr::addr_of_mut!(object),
        core::ptr::addr_of_mut!((*d3drm).IDirect3DRM_iface),
    );
    if hr >= 0 {
        IDirect3DRMMaterial2_SetPower(
            core::ptr::addr_of_mut!((*object).IDirect3DRMMaterial2_iface),
            power,
        );
    }

    *material = core::ptr::addr_of_mut!((*object).IDirect3DRMMaterial2_iface);

    return hr;
}
unsafe extern "system" fn d3drm3_CreateDevice(
    mut iface: *mut IDirect3DRM3,
    mut width: DWORD,
    mut height: DWORD,
    mut device: *mut *mut IDirect3DRMDevice3,
) -> HRESULT {
    TRACE!(
        "iface %p, width %lu, height %lu, device %p.\n",
        iface,
        width,
        height,
        device
    );
    if device.is_null() {
        return D3DRMERR_BADVALUE;
    }
    *device = core::ptr::null_mut::<IDirect3DRMDevice3>();
    return D3DRMERR_BADDEVICE;
}

unsafe extern "system" fn d3drm3_CreateDeviceFromSurface(iface: *mut IDirect3DRM3, guid: *mut GUID, ddraw: *mut IDirectDraw, backbuffer: *mut IDirectDrawSurface, flags: DWORD, device: *mut *mut IDirect3DRMDevice3) -> HRESULT {
    let mut d3drm: *mut d3drm = impl_from_IDirect3DRM3(iface);
    let mut object: *mut d3drm_device = core::ptr::null_mut();
    let mut use_z_surface: BOOL = 0;
    let mut hr: HRESULT = 0;

    if device.is_null() {
        return D3DRMERR_BADVALUE;
    }
    *device = core::ptr::null_mut();

    if backbuffer.is_null() || ddraw.is_null() {
        return D3DRMERR_BADDEVICE;
    }

    hr = d3drm_device_create(&raw mut object, &raw mut (*d3drm).IDirect3DRM_iface);
    if hr < 0 {
        return hr;
    }

    use_z_surface = ((flags & (D3DRMDEVICE_NOZBUFFER as DWORD)) == 0) as BOOL;

    hr = d3drm_device_init(object, 3 as UINT, ddraw, backbuffer, use_z_surface);
    if hr >= 0 {
        *device = &raw mut (*object).IDirect3DRMDevice3_iface;
    } else {
        d3drm_device_destroy(object);
    }

    return hr;
}
unsafe extern "system" fn d3drm3_CreateDeviceFromD3D(
    iface: *mut IDirect3DRM3,
    d3d: *mut IDirect3D2,
    d3d_device: *mut IDirect3DDevice2,
    device: *mut *mut IDirect3DRMDevice3,
) -> HRESULT {
    let mut d3drm: *mut d3drm = impl_from_IDirect3DRM3(iface);
    let mut object: *mut d3drm_device = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("iface %p, d3d %p, d3d_device %p, device %p.\n", iface, d3d, d3d_device, device);

    if device.is_null() {
        return D3DRMERR_BADVALUE;
    }
    *device = core::ptr::null_mut();

    hr = d3drm_device_create(
        core::ptr::addr_of_mut!(object),
        core::ptr::addr_of_mut!((*d3drm).IDirect3DRM_iface),
    );
    if hr < 0 {
        return hr;
    }

    hr = IDirect3DRMDevice3_InitFromD3D2(
        core::ptr::addr_of_mut!((*object).IDirect3DRMDevice3_iface),
        d3d,
        d3d_device,
    );
    if hr < 0 {
        d3drm_device_destroy(object);
        return hr;
    }
    *device = core::ptr::addr_of_mut!((*object).IDirect3DRMDevice3_iface);

    return D3DRM_OK;
}
unsafe extern "system" fn d3drm3_CreateDeviceFromClipper(
    iface: *mut IDirect3DRM3,
    clipper: *mut IDirectDrawClipper,
    guid: *mut GUID,
    width: i32,
    height: i32,
    device: *mut *mut IDirect3DRMDevice3,
) -> HRESULT {
    let d3drm: *mut d3drm = impl_from_IDirect3DRM3(iface);
    let mut object: *mut d3drm_device = core::ptr::null_mut();
    let mut ddraw: *mut IDirectDraw = core::ptr::null_mut();
    let mut render_target: *mut IDirectDrawSurface = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    WINE_TRACE!("iface %p, clipper %p, guid %s, width %d, height %d, device %p.\n", iface, clipper, debugstr_guid(guid), width, height, device);

    if device.is_null() {
        return D3DRMERR_BADVALUE;
    }
    *device = core::ptr::null_mut();

    if clipper.is_null() || width == 0 || height == 0 {
        return D3DRMERR_BADVALUE;
    }

    hr = DirectDrawCreate(
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(ddraw),
        core::ptr::null_mut(),
    );
    if hr < 0 {
        return hr;
    }

    hr = d3drm_device_create(
        core::ptr::addr_of_mut!(object),
        core::ptr::addr_of_mut!((*d3drm).IDirect3DRM_iface),
    );
    if hr < 0 {
        IDirectDraw_Release(ddraw);
        return hr;
    }

    hr = d3drm_device_create_surfaces_from_clipper(
        object,
        ddraw,
        clipper,
        width,
        height,
        core::ptr::addr_of_mut!(render_target),
    );
    if hr < 0 {
        IDirectDraw_Release(ddraw);
        d3drm_device_destroy(object);
        return hr;
    }

    hr = d3drm_device_init(
        object,
        3,
        ddraw,
        render_target,
        (TRUE) as BOOL,
    );
    IDirectDraw_Release(ddraw);
    IDirectDrawSurface_Release(render_target);
    if hr < 0 {
        d3drm_device_destroy(object);
    } else {
        *device = core::ptr::addr_of_mut!((*object).IDirect3DRMDevice3_iface);
    }

    return hr;
}
unsafe extern "system" fn d3drm3_CreateShadow(
    iface: *mut IDirect3DRM3,
    object: *mut IUnknown,
    light: *mut IDirect3DRMLight,
    px: D3DVALUE,
    py: D3DVALUE,
    pz: D3DVALUE,
    nx: D3DVALUE,
    ny: D3DVALUE,
    nz: D3DVALUE,
    shadow: *mut *mut IDirect3DRMShadow2,
) -> HRESULT {
    // FIXME("iface %p, object %p, light %p, px %.8e, py %.8e, pz %.8e, nx %.8e, ny %.8e, nz %.8e, shadow %p stub!\n", iface, object, light, px, py, pz, nx, ny, nz, shadow);
    E_NOTIMPL
}

unsafe extern "system" fn d3drm3_CreateTextureFromSurface(iface: *mut IDirect3DRM3, surface: *mut IDirectDrawSurface, texture: *mut *mut IDirect3DRMTexture3) -> HRESULT {
    let d3drm: *mut d3drm = impl_from_IDirect3DRM3(iface);
    let mut object: *mut d3drm_texture = core::ptr::null_mut();
    let mut hr: HRESULT;

    if texture.is_null() {
        return D3DRMERR_BADVALUE;
    }

    hr = d3drm_texture_create(&raw mut object, &raw mut (*d3drm).IDirect3DRM_iface);
    if hr < 0 {
        return hr;
    }

    *texture = &raw mut (*object).IDirect3DRMTexture3_iface;

    if IDirect3DRMTexture3_InitFromSurface(*texture, surface) < 0 {
        IDirect3DRMTexture3_Release(*texture);
        *texture = core::ptr::null_mut();
        return D3DRMERR_BADVALUE;
    }

    return D3DRM_OK;
}

unsafe extern "system" fn d3drm3_CreateViewport(
    iface: *mut IDirect3DRM3,
    device: *mut IDirect3DRMDevice3,
    camera: *mut IDirect3DRMFrame3,
    x: DWORD,
    y: DWORD,
    width: DWORD,
    height: DWORD,
    viewport: *mut *mut IDirect3DRMViewport2,
) -> HRESULT {
    let d3drm: *mut d3drm = impl_from_IDirect3DRM3(iface);
    let mut object: *mut d3drm_viewport = core::ptr::null_mut();
    let mut hr: HRESULT;

    if viewport.is_null() {
        return D3DRMERR_BADVALUE;
    }
    *viewport = core::ptr::null_mut();

    if device.is_null() || camera.is_null() {
        return D3DRMERR_BADOBJECT;
    }

    hr = d3drm_viewport_create(
        core::ptr::addr_of_mut!(object),
        core::ptr::addr_of_mut!((*d3drm).IDirect3DRM_iface),
    );
    if hr < 0 {
        return hr;
    }

    *viewport = core::ptr::addr_of_mut!((*object).IDirect3DRMViewport2_iface);

    hr = IDirect3DRMViewport2_Init(
        *viewport,
        device,
        camera as *mut IDirect3DRMFrame3,
        x,
        y,
        width,
        height,
    );
    if hr < 0 {
        IDirect3DRMViewport2_Release(*viewport);
        *viewport = core::ptr::null_mut();
        return D3DRMERR_BADVALUE;
    }

    return D3DRM_OK;
}

unsafe extern "system" fn d3drm3_CreateWrap(
    iface: *mut IDirect3DRM3,
    type_0: D3DRMWRAPTYPE,
    frame: *mut IDirect3DRMFrame3,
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
    wrap: *mut *mut IDirect3DRMWrap,
) -> HRESULT {
    let mut d3drm: *mut d3drm = impl_from_IDirect3DRM3(iface);
    let mut object: *mut d3drm_wrap = core::ptr::null_mut::<d3drm_wrap>();
    let mut hr: HRESULT = 0;

    if wrap.is_null() {
        return D3DRMERR_BADVALUE;
    }
    hr = d3drm_wrap_create(
        core::ptr::addr_of_mut!(object),
        core::ptr::addr_of_mut!((*d3drm).IDirect3DRM_iface),
    );
    if hr < 0 {
        return hr;
    }

    *wrap = core::ptr::addr_of_mut!((*object).IDirect3DRMWrap_iface);

    return S_OK;
}
unsafe extern "system" fn d3drm3_CreateUserVisual(
    iface: *mut IDirect3DRM3,
    cb: D3DRMUSERVISUALCALLBACK,
    ctx: *mut core::ffi::c_void,
    visual: *mut *mut IDirect3DRMUserVisual,
) -> HRESULT {
    // FIXME("iface %p, cb %p, ctx %p, visual %p stub!\n", iface, cb, ctx, visual);
    E_NOTIMPL
}

unsafe extern "system" fn d3drm3_LoadTexture(iface: *mut IDirect3DRM3, filename: *const ::core::ffi::c_char, texture: *mut *mut IDirect3DRMTexture3) -> HRESULT {
    let mut d3drm: *mut d3drm = impl_from_IDirect3DRM3(iface);
    let mut object: *mut d3drm_texture = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    TRACE!(
        "iface %p, filename %s, texture %p.\n",
        iface,
        debugstr_a(filename),
        texture
    );

    if texture.is_null() {
        return D3DRMERR_BADVALUE;
    }

    hr = d3drm_texture_create(
        core::ptr::addr_of_mut!(object),
        core::ptr::addr_of_mut!((*d3drm).IDirect3DRM_iface),
    );
    if hr < 0 {
        return hr;
    }

    *texture = core::ptr::addr_of_mut!((*object).IDirect3DRMTexture3_iface) as *mut IDirect3DRMTexture3;
    hr = IDirect3DRMTexture3_InitFromFile(*texture, filename);
    if hr < 0 {
        IDirect3DRMTexture3_Release(*texture);
        *texture = core::ptr::null_mut();
        return if hr == D3DRMERR_BADOBJECT {
            D3DRMERR_FILENOTFOUND
        } else {
            hr
        };
    }

    return D3DRM_OK;
}

unsafe extern "system" fn d3drm3_LoadTextureFromResource(iface: *mut IDirect3DRM3, module: HMODULE, resource_name: *const i8, resource_type: *const i8, texture: *mut *mut IDirect3DRMTexture3) -> HRESULT {
    let d3drm: *mut d3drm = impl_from_IDirect3DRM3(iface);
    let mut object: *mut d3drm_texture = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = d3drm_texture_create(core::ptr::addr_of_mut!(object), core::ptr::addr_of_mut!((*d3drm).IDirect3DRM_iface));
    if hr < 0 {
        return hr;
    }

    *texture = core::ptr::addr_of_mut!((*object).IDirect3DRMTexture3_iface);

    return D3DRM_OK;
}
unsafe extern "system" fn d3drm3_SetSearchPath(
    iface: *mut IDirect3DRM3,
    path: *const i8,
) -> HRESULT {
    // FIXME("iface %p, path %s stub!\n", iface, debugstr_a(path));
    E_NOTIMPL
}
unsafe extern "system" fn d3drm3_AddSearchPath(
    iface: *mut IDirect3DRM3,
    path: *const i8,
) -> HRESULT {
    // FIXME("iface %p, path %s stub!\n", iface, debugstr_a(path));
    E_NOTIMPL
}
unsafe extern "system" fn d3drm3_GetSearchPath(
    iface: *mut IDirect3DRM3,
    size: *mut DWORD,
    path: *mut i8,
) -> HRESULT {
    // FIXME("iface %p, size %p, path %p stub!\n", iface, size, path);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm3_SetDefaultTextureColors(
    iface: *mut IDirect3DRM3,
    color_count: DWORD,
) -> HRESULT {
    // FIXME("iface %p, color_count %lu stub!\n", iface, color_count);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm3_SetDefaultTextureShades(
    iface: *mut IDirect3DRM3,
    shade_count: DWORD,
) -> HRESULT {
    // FIXME("iface %p, shade_count %lu stub!\n", iface, shade_count);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm3_GetDevices(
    iface: *mut IDirect3DRM3,
    array: *mut *mut IDirect3DRMDeviceArray,
) -> HRESULT {
    // FIXME("iface %p, array %p stub!\n", iface, array);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm3_GetNamedObject(
    iface: *mut IDirect3DRM3,
    name: *const i8,
    object: *mut *mut IDirect3DRMObject,
) -> HRESULT {
    // FIXME("iface %p, name %s, object %p stub!\n", iface, debugstr_a(name), object);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm3_EnumerateObjects(
    iface: *mut IDirect3DRM3,
    cb: D3DRMOBJECTCALLBACK,
    ctx: *mut core::ffi::c_void,
) -> HRESULT {
    // FIXME("iface %p, cb %p, ctx %p stub!\n", iface, cb, ctx);
    E_NOTIMPL
}

unsafe extern "C" fn load_data(iface: *mut IDirect3DRM3, data_object: *mut IDirectXFileData, GUIDs: *mut *mut IID, nb_GUIDs: DWORD, LoadProc: D3DRMLOADCALLBACK, ArgLP: *mut core::ffi::c_void, LoadTextureProc: D3DRMLOADTEXTURECALLBACK, ArgLTP: *mut core::ffi::c_void, parent_frame: *mut IDirect3DRMFrame3) -> HRESULT {
    let mut ret: HRESULT = D3DRMERR_BADOBJECT;
    let mut hr: HRESULT = 0;
    let mut guid: *const GUID = core::ptr::null();
    let mut i: DWORD = 0;
    let mut requested: BOOL = (FALSE) as BOOL;

    'end: {
        hr = IDirectXFileData_GetType(data_object, core::ptr::addr_of_mut!(guid));
        if hr != (DXFILE_OK as HRESULT) {
            break 'end;
        }

        TRACE!("Found object type whose GUID = %s\n", debugstr_guid(guid));

        /* Load object only if it is top level and requested or if it is part of another object */

        if IsEqualGUID!(guid, core::ptr::addr_of!(TID_D3DRMMesh)) != false {
            TRACE!("Found TID_D3DRMMesh\n");

            i = 0;
            while i < nb_GUIDs {
                if IsEqualGUID!(*GUIDs.offset(i as isize), core::ptr::addr_of!(IID_IDirect3DRMMeshBuilder)) != false
                    || IsEqualGUID!(*GUIDs.offset(i as isize), core::ptr::addr_of!(IID_IDirect3DRMMeshBuilder2)) != false
                    || IsEqualGUID!(*GUIDs.offset(i as isize), core::ptr::addr_of!(IID_IDirect3DRMMeshBuilder3)) != false
                {
                    requested = (TRUE) as BOOL;
                    break;
                }
                i = i.wrapping_add(1);
            }

            if requested != 0 || !parent_frame.is_null() {
                let mut meshbuilder: *mut IDirect3DRMMeshBuilder3 = core::ptr::null_mut();

                TRACE!("Load mesh data\n");

                hr = IDirect3DRM3_CreateMeshBuilder(iface, core::ptr::addr_of_mut!(meshbuilder));
                if hr >= 0 {
                    hr = load_mesh_data(meshbuilder, data_object, LoadTextureProc, ArgLTP);
                    if hr >= 0 {
                        /* Only top level objects are notified */
                        if parent_frame.is_null() {
                            let mut object: *mut IDirect3DRMObject = core::ptr::null_mut();

                            hr = IDirect3DRMMeshBuilder3_QueryInterface(meshbuilder, *GUIDs.offset(i as isize), core::ptr::addr_of_mut!(object) as *mut *mut core::ffi::c_void);
                            if hr >= 0 {
                                (LoadProc.unwrap_unchecked())(object, *GUIDs.offset(i as isize), ArgLP);
                                IDirect3DRMObject_Release(object);
                            }
                        } else {
                            IDirect3DRMFrame3_AddVisual(parent_frame, meshbuilder as *mut IUnknown);
                        }
                    }
                    IDirect3DRMMeshBuilder3_Release(meshbuilder);
                }

                if hr < 0 {
                    ERR!("Cannot process mesh\n");
                }
            }
        } else if IsEqualGUID!(guid, core::ptr::addr_of!(TID_D3DRMFrame)) != false {
            TRACE!("Found TID_D3DRMFrame\n");

            i = 0;
            while i < nb_GUIDs {
                if IsEqualGUID!(*GUIDs.offset(i as isize), core::ptr::addr_of!(IID_IDirect3DRMFrame)) != false
                    || IsEqualGUID!(*GUIDs.offset(i as isize), core::ptr::addr_of!(IID_IDirect3DRMFrame2)) != false
                    || IsEqualGUID!(*GUIDs.offset(i as isize), core::ptr::addr_of!(IID_IDirect3DRMFrame3)) != false
                {
                    requested = (TRUE) as BOOL;
                    break;
                }
                i = i.wrapping_add(1);
            }

            if requested != 0 || !parent_frame.is_null() {
                let mut frame: *mut IDirect3DRMFrame3 = core::ptr::null_mut();

                TRACE!("Load frame data\n");

                hr = IDirect3DRM3_CreateFrame(iface, parent_frame, core::ptr::addr_of_mut!(frame));
                if hr >= 0 {
                    let mut child: *mut IDirectXFileObject = core::ptr::null_mut();

                    loop {
                        hr = IDirectXFileData_GetNextObject(data_object, core::ptr::addr_of_mut!(child));
                        if !(hr >= 0) {
                            break;
                        }

                        let mut data: *mut IDirectXFileData = core::ptr::null_mut();
                        let mut reference: *mut IDirectXFileDataReference = core::ptr::null_mut();
                        let mut binary: *mut IDirectXFileBinary = core::ptr::null_mut();

                        if IDirectXFileObject_QueryInterface(child, core::ptr::addr_of!(IID_IDirectXFileBinary), core::ptr::addr_of_mut!(binary) as *mut *mut core::ffi::c_void) >= 0 {
                            FIXME!("Binary Object not supported yet\n");
                            IDirectXFileBinary_Release(binary);
                        } else if IDirectXFileObject_QueryInterface(child, core::ptr::addr_of!(IID_IDirectXFileData), core::ptr::addr_of_mut!(data) as *mut *mut core::ffi::c_void) >= 0 {
                            TRACE!("Found Data Object\n");
                            hr = load_data(iface, data, GUIDs, nb_GUIDs, LoadProc, ArgLP, LoadTextureProc, ArgLTP, frame);
                            IDirectXFileData_Release(data);
                        } else if IDirectXFileObject_QueryInterface(child, core::ptr::addr_of!(IID_IDirectXFileDataReference), core::ptr::addr_of_mut!(reference) as *mut *mut core::ffi::c_void) >= 0 {
                            TRACE!("Found Data Object Reference\n");
                            IDirectXFileDataReference_Resolve(reference, core::ptr::addr_of_mut!(data));
                            hr = load_data(iface, data, GUIDs, nb_GUIDs, LoadProc, ArgLP, LoadTextureProc, ArgLTP, frame);
                            IDirectXFileData_Release(data);
                            IDirectXFileDataReference_Release(reference);
                        }
                        IDirectXFileObject_Release(child);
                    }

                    if hr != DXFILEERR_NOMOREOBJECTS {
                        IDirect3DRMFrame3_Release(frame);
                        break 'end;
                    }
                    hr = S_OK;

                    /* Only top level objects are notified */
                    if parent_frame.is_null() {
                        let mut object: *mut IDirect3DRMObject = core::ptr::null_mut();

                        hr = IDirect3DRMFrame3_QueryInterface(frame, *GUIDs.offset(i as isize), core::ptr::addr_of_mut!(object) as *mut *mut core::ffi::c_void);
                        if hr >= 0 {
                            (LoadProc.unwrap_unchecked())(object, *GUIDs.offset(i as isize), ArgLP);
                            IDirect3DRMObject_Release(object);
                        }
                    }
                    IDirect3DRMFrame3_Release(frame);
                }

                if hr < 0 {
                    ERR!("Cannot process frame\n");
                }
            }
        } else if IsEqualGUID!(guid, core::ptr::addr_of!(TID_D3DRMMaterial)) != false {
            TRACE!("Found TID_D3DRMMaterial\n");
            /* Cannot be requested so nothing to do */
        } else if IsEqualGUID!(guid, core::ptr::addr_of!(TID_D3DRMFrameTransformMatrix)) != false {
            TRACE!("Found TID_D3DRMFrameTransformMatrix\n");

            /* Cannot be requested */
            if !parent_frame.is_null() {
                let mut matrix: *mut D3DRMMATRIX4D = core::ptr::null_mut();
                let mut size: DWORD = 0;

                TRACE!("Load Frame Transform Matrix data\n");

                hr = IDirectXFileData_GetData(data_object, core::ptr::null_mut(), core::ptr::addr_of_mut!(size), core::ptr::addr_of_mut!(matrix) as *mut *mut core::ffi::c_void);
                if (hr != (DXFILE_OK as HRESULT)) || ((size as usize) != core::mem::size_of::<*mut D3DRMMATRIX4D>()) {
                    break 'end;
                }

                hr = IDirect3DRMFrame3_AddTransform(parent_frame, D3DRMCOMBINE_REPLACE, (*matrix).as_mut_ptr());
                if hr < 0 {
                    break 'end;
                }
            }
        } else {
            FIXME!("Found unknown TID %s\n", debugstr_guid(guid));
        }

        ret = D3DRM_OK;
    }

    return ret;
}

unsafe extern "system" fn d3drm3_Load(
    iface: *mut IDirect3DRM3,
    source: *mut ::core::ffi::c_void,
    object_id: *mut ::core::ffi::c_void,
    iids: *mut *mut IID,
    iid_count: DWORD,
    flags: D3DRMLOADOPTIONS,
    load_cb: D3DRMLOADCALLBACK,
    load_ctx: *mut ::core::ffi::c_void,
    load_tex_cb: D3DRMLOADTEXTURECALLBACK,
    load_tex_ctx: *mut ::core::ffi::c_void,
    parent_frame: *mut IDirect3DRMFrame3,
) -> HRESULT {
    let mut load_options: DXFILELOADOPTIONS = 0;
    let mut file: *mut IDirectXFile = core::ptr::null_mut::<IDirectXFile>();
    let mut enum_object: *mut IDirectXFileEnumObject = core::ptr::null_mut::<IDirectXFileEnumObject>();
    let mut data: *mut IDirectXFileData = core::ptr::null_mut::<IDirectXFileData>();
    let mut hr: HRESULT;
    let mut pGuid: *const GUID = core::mem::zeroed();
    let mut size: DWORD = core::mem::zeroed();
    let mut header: *mut d3drm_file_header = core::mem::zeroed();
    let mut ret: HRESULT = D3DRMERR_BADOBJECT;
    let mut i: DWORD;

    TRACE!(
        "iface %p, source %p, object_id %p, iids %p, iid_count %lu, flags %#lx, load_cb %p, load_ctx %p, load_tex_cb %p, load_tex_ctx %p, parent_frame %p.\n",
        iface,
        source,
        object_id,
        iids,
        iid_count,
        flags,
        load_cb,
        load_ctx,
        load_tex_cb,
        load_tex_ctx,
        parent_frame
    );
    TRACE!("Looking for GUIDs:\n");
    i = 0;
    while i < iid_count {
        TRACE!(
            "- %s (%s)\n",
            debugstr_guid(*iids.offset(i as isize)),
            get_IID_string(*iids.offset(i as isize))
        );
        i = i.wrapping_add(1);
    }

    if flags == (D3DRMLOAD_FROMMEMORY as D3DRMLOADOPTIONS) {
        load_options = (DXFILELOAD_FROMMEMORY) as DXFILELOADOPTIONS;
    } else if flags == (D3DRMLOAD_FROMFILE as D3DRMLOADOPTIONS) {
        load_options = (DXFILELOAD_FROMFILE) as DXFILELOADOPTIONS;
        TRACE!("Loading from file %s\n", debugstr_a(source as *const ::core::ffi::c_char));
    } else {
        FIXME!("Load options %#lx not supported yet.\n", flags);
        return E_NOTIMPL;
    }

    'end: {
        hr = DirectXFileCreate(&raw mut file);
        if hr != (DXFILE_OK as HRESULT) {
            break 'end;
        }

        hr = IDirectXFile_RegisterTemplates(
            file,
            &raw mut templates as *mut ::core::ffi::c_char as LPVOID,
            strlen(&raw mut templates as *mut ::core::ffi::c_char) as DWORD,
        );
        if hr != (DXFILE_OK as HRESULT) {
            break 'end;
        }

        hr = IDirectXFile_CreateEnumObject(
            file,
            source as LPVOID,
            load_options,
            &raw mut enum_object,
        );
        if hr != (DXFILE_OK as HRESULT) {
            break 'end;
        }

        hr = IDirectXFileEnumObject_GetNextDataObject(enum_object, &raw mut data);
        if hr != (DXFILE_OK as HRESULT) {
            break 'end;
        }

        hr = IDirectXFileData_GetType(data, &raw mut pGuid);
        if hr != (DXFILE_OK as HRESULT) {
            break 'end;
        }

        if IsEqualGUID!(pGuid as *const GUID, &raw const TID_DXFILEHeader) == false {
            ret = D3DRMERR_BADFILE;
            break 'end;
        }

        hr = IDirectXFileData_GetData(
            data,
            core::ptr::null::<CHAR>(),
            &raw mut size,
            &raw mut header as *mut *mut ::core::ffi::c_void,
        );
        if hr != (DXFILE_OK as HRESULT) || size != core::mem::size_of::<d3drm_file_header>() as DWORD {
            break 'end;
        }

        /* Version must be 1.0.x */
        if (*header).major != 1 || (*header).minor != 0 {
            ret = D3DRMERR_BADFILE;
            break 'end;
        }

        IDirectXFileData_Release(data);
        data = core::ptr::null_mut::<IDirectXFileData>();

        while 1 != 0 {
            hr = IDirectXFileEnumObject_GetNextDataObject(enum_object, &raw mut data);
            if hr == DXFILEERR_NOMOREOBJECTS {
                TRACE!("No more object\n");
                break;
            } else if hr != (DXFILE_OK as HRESULT) {
                ret = D3DRMERR_BADFILE;
                break 'end;
            }

            ret = load_data(
                iface,
                data,
                iids,
                iid_count,
                load_cb,
                load_ctx,
                load_tex_cb,
                load_tex_ctx,
                parent_frame,
            );
            if ret != D3DRM_OK {
                break 'end;
            }

            IDirectXFileData_Release(data);
            data = core::ptr::null_mut::<IDirectXFileData>();
        }

        ret = D3DRM_OK;
    }

    if !data.is_null() {
        IDirectXFileData_Release(data);
    }
    if !enum_object.is_null() {
        IDirectXFileEnumObject_Release(enum_object);
    }
    if !file.is_null() {
        IDirectXFile_Release(file);
    }

    return ret;
}
unsafe extern "system" fn d3drm3_Tick(iface: *mut IDirect3DRM3, tick: D3DVALUE) -> HRESULT {
    // FIXME("iface %p, tick %.8e stub!\n", iface, tick);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm3_CreateProgressiveMesh(
    iface: *mut IDirect3DRM3,
    mesh: *mut *mut IDirect3DRMProgressiveMesh,
) -> HRESULT {
    // FIXME("iface %p, mesh %p stub!\n", iface, mesh);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm3_RegisterClient(
    iface: *mut IDirect3DRM3,
    guid: REFGUID,
    id: *mut DWORD,
) -> HRESULT {
    // FIXME("iface %p, guid %s, id %p stub!\n", iface, debugstr_guid(guid), id);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm3_UnregisterClient(
    iface: *mut IDirect3DRM3,
    guid: REFGUID,
) -> HRESULT {
    // FIXME("iface %p, guid %s stub!\n", iface, debugstr_guid(guid));
    E_NOTIMPL
}
unsafe extern "system" fn d3drm3_CreateClippedVisual(
    iface: *mut IDirect3DRM3,
    visual: *mut IDirect3DRMVisual,
    clipped_visual: *mut *mut IDirect3DRMClippedVisual,
) -> HRESULT {
    // FIXME("iface %p, visual %p, clipped_visual %p stub!\n", iface, visual, clipped_visual);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm3_SetOptions(
    iface: *mut IDirect3DRM3,
    flags: DWORD,
) -> HRESULT {
    // FIXME("iface %p, flags %#lx stub!\n", iface, flags);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm3_GetOptions(
    iface: *mut IDirect3DRM3,
    flags: *mut DWORD,
) -> HRESULT {
    // FIXME("iface %p, flags %p stub!\n", iface, flags);
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn Direct3DRMCreate(d3drm: *mut *mut IDirect3DRM) -> HRESULT {
    let mut object: *mut d3drm = core::ptr::null_mut();

    // Diverges from the C, which stores the new object through `d3drm` unchecked.
    if d3drm.is_null() {
        return D3DRMERR_BADVALUE;
    }

    object = calloc(1 as usize, core::mem::size_of::<d3drm>()) as *mut d3drm;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).IDirect3DRM_iface.lpVtbl = core::ptr::addr_of!(d3drm1_vtbl) as *const IDirect3DRMVtbl;
    (*object).IDirect3DRM2_iface.lpVtbl = core::ptr::addr_of!(d3drm2_vtbl) as *const IDirect3DRM2Vtbl;
    (*object).IDirect3DRM3_iface.lpVtbl = core::ptr::addr_of!(d3drm3_vtbl) as *const IDirect3DRM3Vtbl;
    (*object).ref1 = 1;
    (*object).iface_count = 1;

    *d3drm = core::ptr::addr_of_mut!((*object).IDirect3DRM_iface);

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn DllGetClassObject(
    rclsid: *const CLSID,
    riid: *const IID,
    mut ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    WINE_TRACE!("(%s, %s, %p): stub\n", debugstr_guid(rclsid as *const _GUID), debugstr_guid(riid as *const _GUID), ppv);

    if ppv.is_null() {
        return E_INVALIDARG;
    }

    return CLASS_E_CLASSNOTAVAILABLE;
}

// COM vtable tables — generated from d3drm.c by vtbl_gen.py
/// d3drm.c:762 `static const IDirect3DRMVtbl d3drm1_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3drm1_vtbl: IDirect3DRMVtbl = IDirect3DRMVtbl {
    QueryInterface: Some(d3drm1_QueryInterface),
    AddRef: Some(d3drm1_AddRef),
    Release: Some(d3drm1_Release),
    CreateObject: Some(d3drm1_CreateObject),
    CreateFrame: Some(d3drm1_CreateFrame),
    CreateMesh: Some(d3drm1_CreateMesh),
    CreateMeshBuilder: Some(d3drm1_CreateMeshBuilder),
    CreateFace: Some(d3drm1_CreateFace),
    CreateAnimation: Some(d3drm1_CreateAnimation),
    CreateAnimationSet: Some(d3drm1_CreateAnimationSet),
    CreateTexture: Some(d3drm1_CreateTexture),
    CreateLight: Some(d3drm1_CreateLight),
    CreateLightRGB: Some(d3drm1_CreateLightRGB),
    CreateMaterial: Some(d3drm1_CreateMaterial),
    CreateDevice: Some(d3drm1_CreateDevice),
    CreateDeviceFromSurface: Some(d3drm1_CreateDeviceFromSurface),
    CreateDeviceFromD3D: Some(d3drm1_CreateDeviceFromD3D),
    CreateDeviceFromClipper: Some(d3drm1_CreateDeviceFromClipper),
    CreateTextureFromSurface: Some(d3drm1_CreateTextureFromSurface),
    CreateShadow: Some(d3drm1_CreateShadow),
    CreateViewport: Some(d3drm1_CreateViewport),
    CreateWrap: Some(d3drm1_CreateWrap),
    CreateUserVisual: Some(d3drm1_CreateUserVisual),
    LoadTexture: Some(d3drm1_LoadTexture),
    LoadTextureFromResource: Some(d3drm1_LoadTextureFromResource),
    SetSearchPath: Some(d3drm1_SetSearchPath),
    AddSearchPath: Some(d3drm1_AddSearchPath),
    GetSearchPath: Some(d3drm1_GetSearchPath),
    SetDefaultTextureColors: Some(d3drm1_SetDefaultTextureColors),
    SetDefaultTextureShades: Some(d3drm1_SetDefaultTextureShades),
    GetDevices: Some(d3drm1_GetDevices),
    GetNamedObject: Some(d3drm1_GetNamedObject),
    EnumerateObjects: Some(d3drm1_EnumerateObjects),
    Load: Some(d3drm1_Load),
    Tick: Some(d3drm1_Tick),
};

/// d3drm.c:1283 `static const IDirect3DRM2Vtbl d3drm2_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3drm2_vtbl: IDirect3DRM2Vtbl = IDirect3DRM2Vtbl {
    QueryInterface: Some(d3drm2_QueryInterface),
    AddRef: Some(d3drm2_AddRef),
    Release: Some(d3drm2_Release),
    CreateObject: Some(d3drm2_CreateObject),
    CreateFrame: Some(d3drm2_CreateFrame),
    CreateMesh: Some(d3drm2_CreateMesh),
    CreateMeshBuilder: Some(d3drm2_CreateMeshBuilder),
    CreateFace: Some(d3drm2_CreateFace),
    CreateAnimation: Some(d3drm2_CreateAnimation),
    CreateAnimationSet: Some(d3drm2_CreateAnimationSet),
    CreateTexture: Some(d3drm2_CreateTexture),
    CreateLight: Some(d3drm2_CreateLight),
    CreateLightRGB: Some(d3drm2_CreateLightRGB),
    CreateMaterial: Some(d3drm2_CreateMaterial),
    CreateDevice: Some(d3drm2_CreateDevice),
    CreateDeviceFromSurface: Some(d3drm2_CreateDeviceFromSurface),
    CreateDeviceFromD3D: Some(d3drm2_CreateDeviceFromD3D),
    CreateDeviceFromClipper: Some(d3drm2_CreateDeviceFromClipper),
    CreateTextureFromSurface: Some(d3drm2_CreateTextureFromSurface),
    CreateShadow: Some(d3drm2_CreateShadow),
    CreateViewport: Some(d3drm2_CreateViewport),
    CreateWrap: Some(d3drm2_CreateWrap),
    CreateUserVisual: Some(d3drm2_CreateUserVisual),
    LoadTexture: Some(d3drm2_LoadTexture),
    LoadTextureFromResource: Some(d3drm2_LoadTextureFromResource),
    SetSearchPath: Some(d3drm2_SetSearchPath),
    AddSearchPath: Some(d3drm2_AddSearchPath),
    GetSearchPath: Some(d3drm2_GetSearchPath),
    SetDefaultTextureColors: Some(d3drm2_SetDefaultTextureColors),
    SetDefaultTextureShades: Some(d3drm2_SetDefaultTextureShades),
    GetDevices: Some(d3drm2_GetDevices),
    GetNamedObject: Some(d3drm2_GetNamedObject),
    EnumerateObjects: Some(d3drm2_EnumerateObjects),
    Load: Some(d3drm2_Load),
    Tick: Some(d3drm2_Tick),
    CreateProgressiveMesh: Some(d3drm2_CreateProgressiveMesh),
};

/// d3drm.c:2277 `static const IDirect3DRM3Vtbl d3drm3_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3drm3_vtbl: IDirect3DRM3Vtbl = IDirect3DRM3Vtbl {
    QueryInterface: Some(d3drm3_QueryInterface),
    AddRef: Some(d3drm3_AddRef),
    Release: Some(d3drm3_Release),
    CreateObject: Some(d3drm3_CreateObject),
    CreateFrame: Some(d3drm3_CreateFrame),
    CreateMesh: Some(d3drm3_CreateMesh),
    CreateMeshBuilder: Some(d3drm3_CreateMeshBuilder),
    CreateFace: Some(d3drm3_CreateFace),
    CreateAnimation: Some(d3drm3_CreateAnimation),
    CreateAnimationSet: Some(d3drm3_CreateAnimationSet),
    CreateTexture: Some(d3drm3_CreateTexture),
    CreateLight: Some(d3drm3_CreateLight),
    CreateLightRGB: Some(d3drm3_CreateLightRGB),
    CreateMaterial: Some(d3drm3_CreateMaterial),
    CreateDevice: Some(d3drm3_CreateDevice),
    CreateDeviceFromSurface: Some(d3drm3_CreateDeviceFromSurface),
    CreateDeviceFromD3D: Some(d3drm3_CreateDeviceFromD3D),
    CreateDeviceFromClipper: Some(d3drm3_CreateDeviceFromClipper),
    CreateTextureFromSurface: Some(d3drm3_CreateTextureFromSurface),
    CreateShadow: Some(d3drm3_CreateShadow),
    CreateViewport: Some(d3drm3_CreateViewport),
    CreateWrap: Some(d3drm3_CreateWrap),
    CreateUserVisual: Some(d3drm3_CreateUserVisual),
    LoadTexture: Some(d3drm3_LoadTexture),
    LoadTextureFromResource: Some(d3drm3_LoadTextureFromResource),
    SetSearchPath: Some(d3drm3_SetSearchPath),
    AddSearchPath: Some(d3drm3_AddSearchPath),
    GetSearchPath: Some(d3drm3_GetSearchPath),
    SetDefaultTextureColors: Some(d3drm3_SetDefaultTextureColors),
    SetDefaultTextureShades: Some(d3drm3_SetDefaultTextureShades),
    GetDevices: Some(d3drm3_GetDevices),
    GetNamedObject: Some(d3drm3_GetNamedObject),
    EnumerateObjects: Some(d3drm3_EnumerateObjects),
    Load: Some(d3drm3_Load),
    Tick: Some(d3drm3_Tick),
    CreateProgressiveMesh: Some(d3drm3_CreateProgressiveMesh),
    RegisterClient: Some(d3drm3_RegisterClient),
    UnregisterClient: Some(d3drm3_UnregisterClient),
    CreateClippedVisual: Some(d3drm3_CreateClippedVisual),
    SetOptions: Some(d3drm3_SetOptions),
    GetOptions: Some(d3drm3_GetOptions),
};
