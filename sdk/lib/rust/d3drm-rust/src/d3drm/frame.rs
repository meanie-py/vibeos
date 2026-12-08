use crate::d3drm::math::D3DRMVectorNormalize;
use crate::d3drm::d3drm::d3drm;
use crate::d3drm::meshbuilder::d3drm_array_reserve;
use crate::d3drm::d3drm_main::d3drm_object_add_destroy_callback;
use crate::d3drm::d3drm_main::d3drm_object_cleanup;
use crate::d3drm::d3drm_main::d3drm_object_delete_destroy_callback;
use crate::d3drm::d3drm_main::d3drm_object_get_class_name;
use crate::d3drm::d3drm_main::d3drm_object_get_name;
use crate::d3drm::d3drm_main::d3drm_object_init;
use crate::d3drm::d3drm_main::d3drm_object_set_name;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut identity: d3drm_matrix = d3drm_matrix {
    _11: 1.0f32,
    _12: 0.0f32,
    _13: 0.0f32,
    _14: 0.0f32,
    _21: 0.0f32,
    _22: 1.0f32,
    _23: 0.0f32,
    _24: 0.0f32,
    _31: 0.0f32,
    _32: 0.0f32,
    _33: 1.0f32,
    _34: 0.0f32,
    _41: 0.0f32,
    _42: 0.0f32,
    _43: 0.0f32,
    _44: 1.0f32,
};

#[repr(C)]
pub struct d3drm_frame_array {
    pub IDirect3DRMFrameArray_iface: IDirect3DRMFrameArray,
    pub ref_: LONG,
    pub size: ULONG,
    pub frames: *mut *mut IDirect3DRMFrame,
}

#[repr(C)]
pub struct d3drm_visual_array {
    pub IDirect3DRMVisualArray_iface: IDirect3DRMVisualArray,
    pub ref_: LONG,
    pub size: ULONG,
    pub visuals: *mut *mut IDirect3DRMVisual,
}

#[repr(C)]
pub struct d3drm_light_array {
    pub IDirect3DRMLightArray_iface: IDirect3DRMLightArray,
    pub ref_: LONG,
    pub size: ULONG,
    pub lights: *mut *mut IDirect3DRMLight,
}

static mut d3drm_light_array_Release_dummy: u8 = 0;

static DIRECT3D_RM_FRAME2_DELETELIGHT_FILE: &[u8] =
    b"dll/directx/wine/d3drm/frame.c\0";

unsafe extern "C" fn impl_from_IDirect3DRMFrame(mut iface: *mut IDirect3DRMFrame) -> *mut d3drm_frame {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(d3drm_frame, IDirect3DRMFrame_iface))
        as *mut d3drm_frame;
}

unsafe extern "C" fn impl_from_IDirect3DRMFrame2(iface: *mut IDirect3DRMFrame2) -> *mut d3drm_frame {
    return ((iface as usize).wrapping_sub(core::mem::offset_of!(d3drm_frame, IDirect3DRMFrame2_iface))) as *mut d3drm_frame;
}

unsafe extern "C" fn impl_from_IDirect3DRMFrame3(iface: *mut IDirect3DRMFrame3) -> *mut d3drm_frame {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(d3drm_frame, IDirect3DRMFrame3_iface))
        as *mut d3drm_frame;
}

unsafe extern "C" fn impl_from_IDirect3DRMFrameArray(
    mut iface: *mut IDirect3DRMFrameArray,
) -> *mut d3drm_frame_array {
    return (iface as *mut u8)
        .sub(core::mem::offset_of!(d3drm_frame_array, IDirect3DRMFrameArray_iface))
        as *mut d3drm_frame_array;
}

unsafe extern "C" fn impl_from_IDirect3DRMVisualArray(
    iface: *mut IDirect3DRMVisualArray,
) -> *mut d3drm_visual_array {
    return (iface as *mut u8).wrapping_sub(
        core::mem::offset_of!(d3drm_visual_array, IDirect3DRMVisualArray_iface),
    ) as *mut d3drm_visual_array;
}

unsafe extern "C" fn impl_from_IDirect3DRMLightArray(
    iface: *mut IDirect3DRMLightArray,
) -> *mut d3drm_light_array {
    return (iface as *mut u8).wrapping_sub(
        core::mem::offset_of!(d3drm_light_array, IDirect3DRMLightArray_iface),
    ) as *mut d3drm_light_array;
}

unsafe extern "C" fn impl_from_IDirect3DRMAnimation(mut iface: *mut IDirect3DRMAnimation) -> *mut d3drm_animation {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(d3drm_animation, IDirect3DRMAnimation_iface)) as *mut d3drm_animation;
}

unsafe extern "C" fn impl_from_IDirect3DRMAnimation2(
    mut iface: *mut IDirect3DRMAnimation2,
) -> *mut d3drm_animation {
    return (iface as *mut u8).wrapping_sub(
        core::mem::offset_of!(d3drm_animation, IDirect3DRMAnimation2_iface),
    ) as *mut d3drm_animation;
}

unsafe extern "C" fn d3drm_matrix_multiply_affine(
    dst: *mut d3drm_matrix,
    src1: *const d3drm_matrix,
    src2: *const d3drm_matrix,
) {
    let mut tmp: d3drm_matrix = d3drm_matrix {
        _11: 0.0,
        _12: 0.0,
        _13: 0.0,
        _14: 0.0,
        _21: 0.0,
        _22: 0.0,
        _23: 0.0,
        _24: 0.0,
        _31: 0.0,
        _32: 0.0,
        _33: 0.0,
        _34: 0.0,
        _41: 0.0,
        _42: 0.0,
        _43: 0.0,
        _44: 0.0,
    };
    tmp._11 = (*src1)._11 * (*src2)._11 + (*src1)._12 * (*src2)._21 + (*src1)._13 * (*src2)._31;
    tmp._12 = (*src1)._11 * (*src2)._12 + (*src1)._12 * (*src2)._22 + (*src1)._13 * (*src2)._32;
    tmp._13 = (*src1)._11 * (*src2)._13 + (*src1)._12 * (*src2)._23 + (*src1)._13 * (*src2)._33;
    tmp._14 = 0.0f32;

    tmp._21 = (*src1)._21 * (*src2)._11 + (*src1)._22 * (*src2)._21 + (*src1)._23 * (*src2)._31;
    tmp._22 = (*src1)._21 * (*src2)._12 + (*src1)._22 * (*src2)._22 + (*src1)._23 * (*src2)._32;
    tmp._23 = (*src1)._21 * (*src2)._13 + (*src1)._22 * (*src2)._23 + (*src1)._23 * (*src2)._33;
    tmp._24 = 0.0f32;

    tmp._31 = (*src1)._31 * (*src2)._11 + (*src1)._32 * (*src2)._21 + (*src1)._33 * (*src2)._31;
    tmp._32 = (*src1)._31 * (*src2)._12 + (*src1)._32 * (*src2)._22 + (*src1)._33 * (*src2)._32;
    tmp._33 = (*src1)._31 * (*src2)._13 + (*src1)._32 * (*src2)._23 + (*src1)._33 * (*src2)._33;
    tmp._34 = 0.0f32;

    tmp._41 = (*src1)._41 * (*src2)._11
        + (*src1)._42 * (*src2)._21
        + (*src1)._43 * (*src2)._31
        + (*src2)._41;
    tmp._42 = (*src1)._41 * (*src2)._12
        + (*src1)._42 * (*src2)._22
        + (*src1)._43 * (*src2)._32
        + (*src2)._42;
    tmp._43 = (*src1)._41 * (*src2)._13
        + (*src1)._42 * (*src2)._23
        + (*src1)._43 * (*src2)._33
        + (*src2)._43;
    tmp._44 = 1.0f32;

    *dst = tmp;
}

unsafe extern "C" fn d3drm_matrix_set_rotation(matrix: *mut d3drm_matrix, axis: *mut D3DVECTOR, theta: f32) {
    let mut sin_theta: f32 = 0.0;
    let mut cos_theta: f32 = 0.0;
    let mut vers_theta: f32 = 0.0;

    D3DRMVectorNormalize(axis);
    // math.h: sinf/cosf are (float)sin/cos((double)x) outside the CRT.
    sin_theta = sin(theta as f64) as f32;
    cos_theta = cos(theta as f64) as f32;
    vers_theta = 1.0f32 - cos_theta;

    (*matrix)._11 = vers_theta * (*axis).__bindgen_anon_1.x * (*axis).__bindgen_anon_1.x + cos_theta;
    (*matrix)._21 = vers_theta * (*axis).__bindgen_anon_1.x * (*axis).__bindgen_anon_2.y - sin_theta * (*axis).__bindgen_anon_3.z;
    (*matrix)._31 = vers_theta * (*axis).__bindgen_anon_1.x * (*axis).__bindgen_anon_3.z + sin_theta * (*axis).__bindgen_anon_2.y;
    (*matrix)._41 = 0.0f32;

    (*matrix)._12 = vers_theta * (*axis).__bindgen_anon_2.y * (*axis).__bindgen_anon_1.x + sin_theta * (*axis).__bindgen_anon_3.z;
    (*matrix)._22 = vers_theta * (*axis).__bindgen_anon_2.y * (*axis).__bindgen_anon_2.y + cos_theta;
    (*matrix)._32 = vers_theta * (*axis).__bindgen_anon_2.y * (*axis).__bindgen_anon_3.z - sin_theta * (*axis).__bindgen_anon_1.x;
    (*matrix)._42 = 0.0f32;

    (*matrix)._13 = vers_theta * (*axis).__bindgen_anon_3.z * (*axis).__bindgen_anon_1.x - sin_theta * (*axis).__bindgen_anon_2.y;
    (*matrix)._23 = vers_theta * (*axis).__bindgen_anon_3.z * (*axis).__bindgen_anon_2.y + sin_theta * (*axis).__bindgen_anon_1.x;
    (*matrix)._33 = vers_theta * (*axis).__bindgen_anon_3.z * (*axis).__bindgen_anon_3.z + cos_theta;
    (*matrix)._43 = 0.0f32;

    (*matrix)._14 = 0.0f32;
    (*matrix)._24 = 0.0f32;
    (*matrix)._34 = 0.0f32;
    (*matrix)._44 = 1.0f32;
}

unsafe extern "C" fn d3drm_vector_transform_affine(dst: *mut D3DVECTOR, v: *const D3DVECTOR, m: *const d3drm_matrix) {
    let mut tmp: D3DVECTOR = core::mem::zeroed();
    tmp.__bindgen_anon_1.x = (*v).__bindgen_anon_1.x * (*m)._11 + (*v).__bindgen_anon_2.y * (*m)._21 + (*v).__bindgen_anon_3.z * (*m)._31 + (*m)._41;
    tmp.__bindgen_anon_2.y = (*v).__bindgen_anon_1.x * (*m)._12 + (*v).__bindgen_anon_2.y * (*m)._22 + (*v).__bindgen_anon_3.z * (*m)._32 + (*m)._42;
    tmp.__bindgen_anon_3.z = (*v).__bindgen_anon_1.x * (*m)._13 + (*v).__bindgen_anon_2.y * (*m)._23 + (*v).__bindgen_anon_3.z * (*m)._33 + (*m)._43;

    *dst = tmp;
}

unsafe extern "system" fn d3drm_frame_array_QueryInterface(iface: *mut IDirect3DRMFrameArray, riid: *const IID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDirect3DRMFrameArray))
        != false
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown)) != false
    {
        IDirect3DRMFrameArray_AddRef(iface);
        *out = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!("%s not implemented, returning E_NOINTERFACE.\n", debugstr_guid(riid));

    *out = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn d3drm_frame_array_AddRef(iface: *mut IDirect3DRMFrameArray) -> ULONG {
    let array: *mut d3drm_frame_array = impl_from_IDirect3DRMFrameArray(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*array).ref_)) as ULONG;

    return refcount;
}
unsafe extern "system" fn d3drm_frame_array_Release(iface: *mut IDirect3DRMFrameArray) -> ULONG {
    let array: *mut d3drm_frame_array = impl_from_IDirect3DRMFrameArray(iface);
    let refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*array).ref_)) as ULONG;
    let mut i: ULONG;

    if refcount == 0 {
        i = 0;
        while i < (*array).size {
            IDirect3DRMFrame_Release(*(*array).frames.offset(i as isize));
            i = i.wrapping_add(1);
        }
        free((*array).frames as *mut core::ffi::c_void);
        free(array as *mut core::ffi::c_void);
    }

    return refcount;
}

unsafe extern "system" fn d3drm_frame_array_GetSize(iface: *mut IDirect3DRMFrameArray) -> DWORD {
    let array: *mut d3drm_frame_array = impl_from_IDirect3DRMFrameArray(iface);

    return (*array).size;
}

unsafe extern "system" fn d3drm_frame_array_GetElement(
    iface: *mut IDirect3DRMFrameArray,
    index: DWORD,
    frame: *mut *mut IDirect3DRMFrame,
) -> HRESULT {
    let array: *mut d3drm_frame_array = impl_from_IDirect3DRMFrameArray(iface);
    TRACE!(
        "iface {:p}, index {}, frame {:p}.\n",
        iface,
        index,
        frame
    );
    if frame.is_null() {
        return D3DRMERR_BADVALUE;
    }
    if index >= (*array).size {
        *frame = core::ptr::null_mut();
        return D3DRMERR_BADVALUE;
    }
    IDirect3DRMFrame_AddRef(*(*array).frames.offset(index as isize));
    *frame = *(*array).frames.offset(index as isize);
    return D3DRM_OK;
}

unsafe extern "C" fn d3drm_frame_array_create(
    frame_count: ::core::ffi::c_uint,
    frames: *mut *mut IDirect3DRMFrame3,
) -> *mut d3drm_frame_array {
    let mut array: *mut d3drm_frame_array = ::core::ptr::null_mut::<d3drm_frame_array>();
    let mut i: ::core::ffi::c_uint = 0;

    array = calloc(
        1 as size_t,
        ::core::mem::size_of::<d3drm_frame_array>() as size_t,
    ) as *mut d3drm_frame_array;
    if array.is_null() {
        return ::core::ptr::null_mut::<d3drm_frame_array>();
    }

    (*array).IDirect3DRMFrameArray_iface.lpVtbl =
        ::core::ptr::addr_of!(d3drm_frame_array_vtbl) as *const IDirect3DRMFrameArrayVtbl;
    (*array).ref_ = 1 as LONG;
    (*array).size = frame_count as ULONG;

    if frame_count != 0 {
        (*array).frames = calloc(
            frame_count as size_t,
            ::core::mem::size_of::<*mut IDirect3DRMFrame>() as size_t,
        ) as *mut *mut IDirect3DRMFrame;
        if (*array).frames.is_null() {
            free(array as *mut ::core::ffi::c_void);
            return ::core::ptr::null_mut::<d3drm_frame_array>();
        }

        i = 0 as ::core::ffi::c_uint;
        while i < frame_count {
            IDirect3DRMFrame3_QueryInterface(
                *frames.offset(i as isize),
                ::core::ptr::addr_of!(IID_IDirect3DRMFrame),
                (*array).frames.offset(i as isize) as *mut *mut IDirect3DRMFrame
                    as *mut *mut ::core::ffi::c_void,
            );
            i = i.wrapping_add(1);
        }
    }

    return array;
}

unsafe extern "system" fn d3drm_visual_array_QueryInterface(iface: *mut IDirect3DRMVisualArray, riid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDirect3DRMVisualArray)) != false
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown)) != false
    {
        IDirect3DRMVisualArray_AddRef(iface);
        *out = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!("%s not implemented, returning E_NOINTERFACE.\n", debugstr_guid(riid));

    *out = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn d3drm_visual_array_AddRef(iface: *mut IDirect3DRMVisualArray) -> ULONG {
    let array: *mut d3drm_visual_array = impl_from_IDirect3DRMVisualArray(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*array).ref_)) as ULONG;

    return refcount;
}

unsafe extern "system" fn d3drm_visual_array_Release(iface: *mut IDirect3DRMVisualArray) -> ULONG {
    let mut array: *mut d3drm_visual_array = impl_from_IDirect3DRMVisualArray(iface);
    let mut refcount: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*array).ref_) as *mut core::ffi::c_long,
    ) as ULONG;
    let mut i: ULONG;

    if refcount == 0 {
        i = 0;
        while i < (*array).size {
            IDirect3DRMVisual_Release(*(*array).visuals.offset(i as isize));
            i = i.wrapping_add(1);
        }
        free((*array).visuals as *mut core::ffi::c_void);
        free(array as *mut core::ffi::c_void);
    }

    return refcount;
}
unsafe extern "system" fn d3drm_visual_array_GetSize(mut iface: *mut IDirect3DRMVisualArray) -> DWORD {
    let mut array: *mut d3drm_visual_array = impl_from_IDirect3DRMVisualArray(iface);
    WINE_TRACE!("iface %p.\n", iface);
    return (*array).size as DWORD;
}

unsafe extern "system" fn d3drm_visual_array_GetElement(
    iface: *mut IDirect3DRMVisualArray,
    index: DWORD,
    visual: *mut *mut IDirect3DRMVisual,
) -> HRESULT {
    let array: *mut d3drm_visual_array = impl_from_IDirect3DRMVisualArray(iface);

    if visual.is_null() {
        return D3DRMERR_BADVALUE;
    }

    if index >= (*array).size {
        *visual = core::ptr::null_mut();
        return D3DRMERR_BADVALUE;
    }

    IDirect3DRMVisual_AddRef(*(*array).visuals.offset(index as isize));
    *visual = *(*array).visuals.offset(index as isize);

    D3DRM_OK
}

unsafe extern "C" fn d3drm_visual_array_create(visual_count: ::core::ffi::c_uint, visuals: *mut *mut IDirect3DRMVisual) -> *mut d3drm_visual_array {
    let mut array: *mut d3drm_visual_array = ::core::ptr::null_mut::<d3drm_visual_array>();
    let mut i: ::core::ffi::c_uint = 0;
    array = calloc(1 as size_t, ::core::mem::size_of::<d3drm_visual_array>() as size_t) as *mut d3drm_visual_array;
    if array.is_null() {
        return ::core::ptr::null_mut::<d3drm_visual_array>();
    }
    (*array).IDirect3DRMVisualArray_iface.lpVtbl = &raw const d3drm_visual_array_vtbl as *const IDirect3DRMVisualArrayVtbl;
    (*array).ref_ = 1 as LONG;
    (*array).size = visual_count as ULONG;
    if visual_count != 0 {
        (*array).visuals = calloc(visual_count as size_t, ::core::mem::size_of::<*mut IDirect3DRMVisual>() as size_t) as *mut *mut IDirect3DRMVisual;
        if (*array).visuals.is_null() {
            free(array as *mut ::core::ffi::c_void);
            return ::core::ptr::null_mut::<d3drm_visual_array>();
        }
        i = 0 as ::core::ffi::c_uint;
        while i < visual_count {
            *(*array).visuals.offset(i as isize) = *visuals.offset(i as isize);
            IDirect3DRMVisual_AddRef(*(*array).visuals.offset(i as isize));
            i = i.wrapping_add(1);
        }
    }
    return array;
}

unsafe extern "system" fn d3drm_light_array_QueryInterface(iface: *mut IDirect3DRMLightArray, riid: *const IID, out: *mut *mut core::ffi::c_void) -> HRESULT {



    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDirect3DRMLightArray))
            || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown))
    {
        IDirect3DRMLightArray_AddRef(iface);
        *out = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!("%s not implemented, returning E_NOINTERFACE.\n", debugstr_guid(riid));

    *out = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn d3drm_light_array_AddRef(iface: *mut IDirect3DRMLightArray) -> ULONG {
    let array: *mut d3drm_light_array = impl_from_IDirect3DRMLightArray(iface);
    let refcount: ULONG = InterlockedIncrement(
        &raw mut (*array).ref_ as *mut ::core::ffi::c_long,
    ) as ULONG;
    WINE_TRACE!("%p increasing refcount to %lu.\n", iface, refcount);
    return refcount;
}

unsafe extern "system" fn d3drm_light_array_Release(iface: *mut IDirect3DRMLightArray) -> ULONG {
    let array: *mut d3drm_light_array = impl_from_IDirect3DRMLightArray(iface);
    let refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*array).ref_) as *mut LONG) as ULONG;
    let mut i: ULONG;

    if refcount == 0 {
        i = 0;
        while i < (*array).size {
            IDirect3DRMLight_Release(*(*array).lights.offset(i as isize));
            i = i.wrapping_add(1);
        }
        free((*array).lights as *mut core::ffi::c_void);
        free(array as *mut core::ffi::c_void);
    }

    return refcount;
}

unsafe extern "system" fn d3drm_light_array_GetSize(iface: *mut IDirect3DRMLightArray) -> DWORD {
    let array: *mut d3drm_light_array = impl_from_IDirect3DRMLightArray(iface);

    return (*array).size;
}

unsafe extern "system" fn d3drm_light_array_GetElement(
    iface: *mut IDirect3DRMLightArray,
    index: DWORD,
    light: *mut *mut IDirect3DRMLight,
) -> HRESULT {
    let array: *mut d3drm_light_array = impl_from_IDirect3DRMLightArray(iface);

    if light.is_null() {
        return D3DRMERR_BADVALUE;
    }

    if index >= (*array).size {
        *light = core::ptr::null_mut();
        return D3DRMERR_BADVALUE;
    }

    IDirect3DRMLight_AddRef(*(*array).lights.add(index as usize));
    *light = *(*array).lights.add(index as usize);

    return D3DRM_OK;
}

unsafe extern "C" fn d3drm_light_array_create(
    light_count: ::core::ffi::c_uint,
    lights: *mut *mut IDirect3DRMLight,
) -> *mut d3drm_light_array {
    let mut array: *mut d3drm_light_array = ::core::ptr::null_mut::<d3drm_light_array>();
    let mut i: ::core::ffi::c_uint;

    array = calloc(
        1 as size_t,
        ::core::mem::size_of::<d3drm_light_array>() as size_t,
    ) as *mut d3drm_light_array;
    if array.is_null() {
        return ::core::ptr::null_mut::<d3drm_light_array>();
    }

    (*array).IDirect3DRMLightArray_iface.lpVtbl =
        ::core::ptr::addr_of!(d3drm_light_array_vtbl) as *const IDirect3DRMLightArrayVtbl;
    (*array).ref_ = 1 as LONG;
    (*array).size = light_count as ULONG;

    if light_count != 0 {
        (*array).lights = calloc(
            light_count as size_t,
            ::core::mem::size_of::<*mut IDirect3DRMLight>() as size_t,
        ) as *mut *mut IDirect3DRMLight;
        if (*array).lights.is_null() {
            free(array as *mut ::core::ffi::c_void);
            return ::core::ptr::null_mut::<d3drm_light_array>();
        }

        i = 0 as ::core::ffi::c_uint;
        while i < light_count {
            let ref mut fresh15 = *(*array).lights.offset(i as isize);
            *fresh15 = *lights.offset(i as isize);
            IDirect3DRMLight_AddRef(*(*array).lights.offset(i as isize));
            i = i.wrapping_add(1);
        }
    }

    return array;
}

unsafe extern "system" fn d3drm_frame3_QueryInterface(iface: *mut IDirect3DRMFrame3, riid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame3(iface);

    if IsEqualGUID!(riid, &raw const IID_IDirect3DRMFrame) != false
        || IsEqualGUID!(riid, &raw const IID_IDirect3DRMObject) != false
        || IsEqualGUID!(riid, &raw const IID_IDirect3DRMVisual) != false
        || IsEqualGUID!(riid, &raw const IID_IUnknown) != false
    {
        *out = &raw mut (*frame).IDirect3DRMFrame_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(riid, &raw const IID_IDirect3DRMFrame2) != false {
        *out = &raw mut (*frame).IDirect3DRMFrame2_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(riid, &raw const IID_IDirect3DRMFrame3) != false {
        *out = &raw mut (*frame).IDirect3DRMFrame3_iface as *mut core::ffi::c_void;
    } else {
        *out = core::ptr::null_mut();
        WARN!("%s not implemented, returning CLASS_E_CLASSNOTAVAILABLE.\n", debugstr_guid(riid));
        return CLASS_E_CLASSNOTAVAILABLE;
    }

    IUnknown_AddRef(*out as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn d3drm_frame2_QueryInterface(
    iface: *mut IDirect3DRMFrame2,
    riid: *const IID,
    out: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame2(iface);
    WINE_TRACE!("iface %p, riid %s, out %p.\n", iface, debugstr_guid(riid as *const _GUID), out);
    return d3drm_frame3_QueryInterface(core::ptr::addr_of_mut!((*frame).IDirect3DRMFrame3_iface), riid, out);
}

unsafe extern "system" fn d3drm_frame1_QueryInterface(iface: *mut IDirect3DRMFrame, riid: *const IID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame(iface);
    WINE_TRACE!("iface %p, riid %s, out %p.\n", iface, debugstr_guid(riid as *const _GUID), out);
    return d3drm_frame3_QueryInterface(&raw mut (*frame).IDirect3DRMFrame3_iface, riid, out);
}

unsafe extern "system" fn d3drm_frame3_AddRef(iface: *mut IDirect3DRMFrame3) -> ULONG {
    let frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame3(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*frame).ref_)) as ULONG;

    return refcount;
}

unsafe extern "system" fn d3drm_frame2_AddRef(iface: *mut IDirect3DRMFrame2) -> ULONG {
    let mut frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame2(iface);
    WINE_TRACE!("iface %p.\n", iface);
    return d3drm_frame3_AddRef(&raw mut (*frame).IDirect3DRMFrame3_iface);
}
unsafe extern "system" fn d3drm_frame1_AddRef(mut iface: *mut IDirect3DRMFrame) -> ULONG {
    let mut frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame(iface);
    WINE_TRACE!("iface %p.\n", iface);
    return d3drm_frame3_AddRef(core::ptr::addr_of_mut!((*frame).IDirect3DRMFrame3_iface));
}
unsafe extern "system" fn d3drm_frame3_Release(iface: *mut IDirect3DRMFrame3) -> ULONG {
    let frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame3(iface);
    let refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*frame).ref_)) as ULONG;
    let mut i: ULONG;

    if refcount == 0 {
        d3drm_object_cleanup(
            core::ptr::addr_of_mut!((*frame).IDirect3DRMFrame_iface) as *mut IDirect3DRMObject,
            core::ptr::addr_of_mut!((*frame).obj),
        );
        i = 0;
        while (i as SIZE_T) < (*frame).nb_children {
            IDirect3DRMFrame3_Release(*(*frame).children.offset(i as isize));
            i = i.wrapping_add(1);
        }
        free((*frame).children as *mut core::ffi::c_void);
        i = 0;
        while (i as SIZE_T) < (*frame).nb_visuals {
            IDirect3DRMVisual_Release(*(*frame).visuals.offset(i as isize));
            i = i.wrapping_add(1);
        }
        free((*frame).visuals as *mut core::ffi::c_void);
        i = 0;
        while (i as SIZE_T) < (*frame).nb_lights {
            IDirect3DRMLight_Release(*(*frame).lights.offset(i as isize));
            i = i.wrapping_add(1);
        }
        free((*frame).lights as *mut core::ffi::c_void);
        IDirect3DRM_Release((*frame).d3drm);
        free(frame as *mut core::ffi::c_void);
    }

    return refcount;
}
unsafe extern "system" fn d3drm_frame2_Release(mut iface: *mut IDirect3DRMFrame2) -> ULONG {
    let mut frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame2(iface);
    TRACE!("iface %p.\n", iface);
    return d3drm_frame3_Release(core::ptr::addr_of_mut!((*frame).IDirect3DRMFrame3_iface));
}
unsafe extern "system" fn d3drm_frame1_Release(mut iface: *mut IDirect3DRMFrame) -> ULONG {
    let mut frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame(iface);
    WINE_TRACE!("iface %p.\n", iface);
    return d3drm_frame3_Release(&raw mut (*frame).IDirect3DRMFrame3_iface);
}
unsafe extern "system" fn d3drm_frame3_Clone(
    iface: *mut IDirect3DRMFrame3,
    outer: *mut IUnknown,
    iid: REFIID,
    out: *mut *mut core::ffi::c_void,
) -> HRESULT {
    // FIXME("iface %p, outer %p, iid %s, out %p stub!\n", iface, outer, debugstr_guid(iid), out);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame2_Clone(
    iface: *mut IDirect3DRMFrame2,
    outer: *mut IUnknown,
    iid: REFIID,
    out: *mut *mut core::ffi::c_void,
) -> HRESULT {
    // FIXME("iface %p, outer %p, iid %s, out %p stub!\n", iface, outer, debugstr_guid(iid), out);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame1_Clone(
    iface: *mut IDirect3DRMFrame,
    outer: *mut IUnknown,
    iid: REFIID,
    out: *mut *mut core::ffi::c_void,
) -> HRESULT {
    // FIXME("iface %p, outer %p, iid %s, out %p stub!\n", iface, outer, debugstr_guid(iid), out);
    E_NOTIMPL
}

unsafe extern "system" fn d3drm_frame3_AddDestroyCallback(
    iface: *mut IDirect3DRMFrame3,
    cb: D3DRMOBJECTCALLBACK,
    ctx: *mut core::ffi::c_void,
) -> HRESULT {
    let frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame3(iface);
    WINE_TRACE!("iface %p, cb %p, ctx %p.\n", iface, cb, ctx);
    return d3drm_object_add_destroy_callback(core::ptr::addr_of_mut!((*frame).obj), cb, ctx);
}

unsafe extern "system" fn d3drm_frame2_AddDestroyCallback(
    iface: *mut IDirect3DRMFrame2,
    cb: D3DRMOBJECTCALLBACK,
    ctx: *mut core::ffi::c_void,
) -> HRESULT {
    let frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame2(iface);

    return IDirect3DRMFrame3_AddDestroyCallback(
        core::ptr::addr_of_mut!((*frame).IDirect3DRMFrame3_iface),
        cb,
        ctx,
    );
}
unsafe extern "system" fn d3drm_frame1_AddDestroyCallback(
    iface: *mut IDirect3DRMFrame,
    cb: D3DRMOBJECTCALLBACK,
    ctx: *mut core::ffi::c_void,
) -> HRESULT {
    let frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame(iface);

    return IDirect3DRMFrame3_AddDestroyCallback(
        core::ptr::addr_of_mut!((*frame).IDirect3DRMFrame3_iface),
        cb,
        ctx,
    );
}

unsafe extern "system" fn d3drm_frame3_DeleteDestroyCallback(
    iface: *mut IDirect3DRMFrame3,
    cb: D3DRMOBJECTCALLBACK,
    ctx: *mut core::ffi::c_void,
) -> HRESULT {
    let frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame3(iface);
    WINE_TRACE!("iface %p, cb %p, ctx %p.\n", iface, cb, ctx);
    return d3drm_object_delete_destroy_callback(core::ptr::addr_of_mut!((*frame).obj), cb, ctx);
}

unsafe extern "system" fn d3drm_frame2_DeleteDestroyCallback(
    iface: *mut IDirect3DRMFrame2,
    cb: D3DRMOBJECTCALLBACK,
    ctx: *mut core::ffi::c_void,
) -> HRESULT {
    let frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame2(iface);

    return IDirect3DRMFrame3_DeleteDestroyCallback(
        core::ptr::addr_of_mut!((*frame).IDirect3DRMFrame3_iface),
        cb,
        ctx,
    );
}
unsafe extern "system" fn d3drm_frame1_DeleteDestroyCallback(
    iface: *mut IDirect3DRMFrame,
    cb: D3DRMOBJECTCALLBACK,
    ctx: *mut core::ffi::c_void,
) -> HRESULT {
    let frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame(iface);
    WINE_TRACE!("iface %p, cb %p, ctx %p.\n", iface, cb, ctx);
    return IDirect3DRMFrame3_DeleteDestroyCallback(
        core::ptr::addr_of_mut!((*frame).IDirect3DRMFrame3_iface),
        cb,
        ctx,
    );
}

unsafe extern "system" fn d3drm_frame3_SetAppData(iface: *mut IDirect3DRMFrame3, data: DWORD) -> HRESULT {
    let frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame3(iface);
    TRACE!("iface %p, data %#lx.\n", iface, data);
    (*frame).obj.appdata = data;
    return D3DRM_OK;
}
unsafe extern "system" fn d3drm_frame2_SetAppData(
    mut iface: *mut IDirect3DRMFrame2,
    mut data: DWORD,
) -> HRESULT {
    let mut frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame2(iface);
    WINE_TRACE!("iface %p, data %#lx.\n", iface, data);
    return d3drm_frame3_SetAppData(&raw mut (*frame).IDirect3DRMFrame3_iface, data);
}

unsafe extern "system" fn d3drm_frame1_SetAppData(iface: *mut IDirect3DRMFrame, data: DWORD) -> HRESULT {
    let mut frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame(iface);

    return d3drm_frame3_SetAppData(core::ptr::addr_of_mut!((*frame).IDirect3DRMFrame3_iface), data);
}

unsafe extern "system" fn d3drm_frame3_GetAppData(iface: *mut IDirect3DRMFrame3) -> DWORD {
    let frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame3(iface);

    TRACE!("iface %p.\n", iface);

    return (*frame).obj.appdata;
}

unsafe extern "system" fn d3drm_frame2_GetAppData(iface: *mut IDirect3DRMFrame2) -> DWORD {
    let mut frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame2(iface);
    WINE_TRACE!("iface %p.\n", iface);
    return d3drm_frame3_GetAppData(core::ptr::addr_of_mut!((*frame).IDirect3DRMFrame3_iface));
}

unsafe extern "system" fn d3drm_frame1_GetAppData(iface: *mut IDirect3DRMFrame) -> DWORD {
    let mut frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame(iface);
    WINE_TRACE!("iface %p.\n", iface);
    return d3drm_frame3_GetAppData(core::ptr::addr_of_mut!((*frame).IDirect3DRMFrame3_iface));
}

unsafe extern "system" fn d3drm_frame3_SetName(
    iface: *mut IDirect3DRMFrame3,
    name: *const core::ffi::c_char,
) -> HRESULT {
    let frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame3(iface);
    WINE_TRACE!("iface %p, name %s.\n", iface, debugstr_a(name));
    return d3drm_object_set_name(core::ptr::addr_of_mut!((*frame).obj), name);
}
unsafe extern "system" fn d3drm_frame2_SetName(
    mut iface: *mut IDirect3DRMFrame2,
    mut name: *const ::core::ffi::c_char,
) -> HRESULT {
    let mut frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame2(iface);
    WINE_TRACE!("iface %p, name %s.\n", iface, debugstr_a(name));
    return d3drm_frame3_SetName(core::ptr::addr_of_mut!((*frame).IDirect3DRMFrame3_iface), name);
}

unsafe extern "system" fn d3drm_frame1_SetName(iface: *mut IDirect3DRMFrame, name: *const i8) -> HRESULT {
    let frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame(iface);

    return d3drm_frame3_SetName(core::ptr::addr_of_mut!((*frame).IDirect3DRMFrame3_iface), name);
}

unsafe extern "system" fn d3drm_frame3_GetName(iface: *mut IDirect3DRMFrame3, size: *mut DWORD, name: *mut ::core::ffi::c_char) -> HRESULT {
    let mut frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame3(iface);
    return d3drm_object_get_name(&raw mut (*frame).obj, size, name);
}

unsafe extern "system" fn d3drm_frame2_GetName(iface: *mut IDirect3DRMFrame2, size: *mut DWORD, name: *mut core::ffi::c_char) -> HRESULT {
    let mut frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame2(iface);

    return d3drm_frame3_GetName(core::ptr::addr_of_mut!((*frame).IDirect3DRMFrame3_iface), size, name);
}

unsafe extern "system" fn d3drm_frame1_GetName(
    iface: *mut IDirect3DRMFrame,
    size: *mut DWORD,
    name: *mut ::core::ffi::c_char,
) -> HRESULT {
    let frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame(iface);
    WINE_TRACE!("iface %p, size %p, name %p.\n", iface, size, name);
    return d3drm_frame3_GetName(&raw mut (*frame).IDirect3DRMFrame3_iface, size, name);
}

unsafe extern "system" fn d3drm_frame3_GetClassName(iface: *mut IDirect3DRMFrame3, size: *mut DWORD, name: *mut c_char) -> HRESULT {
    let frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame3(iface);
    TRACE!("iface %p, size %p, name %p.\n", iface, size, name);
    return d3drm_object_get_class_name(core::ptr::addr_of_mut!((*frame).obj), size, name);
}

unsafe extern "system" fn d3drm_frame2_GetClassName(
    iface: *mut IDirect3DRMFrame2,
    size: *mut DWORD,
    name: *mut ::core::ffi::c_char,
) -> HRESULT {
    let frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame2(iface);
    WINE_TRACE!("iface %p, size %p, name %p.\n", iface, size, name);
    return d3drm_frame3_GetClassName(&raw mut (*frame).IDirect3DRMFrame3_iface, size, name);
}
unsafe extern "system" fn d3drm_frame1_GetClassName(
    mut iface: *mut IDirect3DRMFrame,
    mut size: *mut DWORD,
    mut name: *mut ::core::ffi::c_char,
) -> HRESULT {
    let mut frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame(iface);
    WINE_TRACE!("iface %p, size %p, name %p.\n", iface, size, name);
    return d3drm_frame3_GetClassName(
        core::ptr::addr_of_mut!((*frame).IDirect3DRMFrame3_iface),
        size,
        name,
    );
}

unsafe extern "system" fn d3drm_frame3_AddChild(iface: *mut IDirect3DRMFrame3, child: *mut IDirect3DRMFrame3) -> HRESULT {
    let frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame3(iface);
    let child_obj: *mut d3drm_frame = unsafe_impl_from_IDirect3DRMFrame3(child);

    if child_obj.is_null() {
        return D3DRMERR_BADOBJECT;
    }

    if !(*child_obj).parent.is_null() {
        let parent: *mut IDirect3DRMFrame3 = &raw mut (*(*child_obj).parent).IDirect3DRMFrame3_iface;

        if parent == iface {
            return D3DRM_OK;
        } else {
            IDirect3DRMFrame3_DeleteChild(parent, child);
        }
    }

    if d3drm_array_reserve(
        &raw mut (*frame).children as *mut *mut ::core::ffi::c_void,
        &raw mut (*frame).children_size,
        (*frame).nb_children.wrapping_add(1),
        ::core::mem::size_of::<*mut IDirect3DRMFrame3>() as SIZE_T,
    ) == 0
    {
        return E_OUTOFMEMORY;
    }

    let fresh20 = (*frame).nb_children;
    (*frame).nb_children = (*frame).nb_children.wrapping_add(1);
    *(*frame).children.offset(fresh20 as isize) = child;
    IDirect3DRMFrame3_AddRef(child);
    (*child_obj).parent = frame;

    return D3DRM_OK;
}

unsafe extern "system" fn d3drm_frame2_AddChild(
    iface: *mut IDirect3DRMFrame2,
    child: *mut IDirect3DRMFrame,
) -> HRESULT {
    let frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame2(iface);
    let mut child3: *mut IDirect3DRMFrame3 = core::ptr::null_mut::<IDirect3DRMFrame3>();
    let mut hr: HRESULT = 0;

    WINE_TRACE!("iface %p, child %p.\n", iface, child);

    if child.is_null() {
        return D3DRMERR_BADOBJECT;
    }
    hr = IDirect3DRMFrame_QueryInterface(
        child,
        &raw const IID_IDirect3DRMFrame3,
        &raw mut child3 as *mut *mut core::ffi::c_void,
    );
    if hr != S_OK {
        return D3DRMERR_BADOBJECT;
    }
    IDirect3DRMFrame_Release(child);

    return d3drm_frame3_AddChild(&raw mut (*frame).IDirect3DRMFrame3_iface, child3);
}
unsafe extern "system" fn d3drm_frame1_AddChild(iface: *mut IDirect3DRMFrame, child: *mut IDirect3DRMFrame) -> HRESULT {
    let frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame(iface);
    let child_frame: *mut d3drm_frame = unsafe_impl_from_IDirect3DRMFrame(child);

    if child_frame.is_null() {
        return D3DRMERR_BADOBJECT;
    }

    return d3drm_frame3_AddChild(
        &raw mut (*frame).IDirect3DRMFrame3_iface,
        &raw mut (*child_frame).IDirect3DRMFrame3_iface,
    );
}

unsafe extern "system" fn d3drm_frame3_AddLight(iface: *mut IDirect3DRMFrame3, light: *mut IDirect3DRMLight) -> HRESULT {
    let frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame3(iface);
    let mut i: ULONG;

    if light.is_null() {
        return D3DRMERR_BADOBJECT;
    }

    i = 0;
    while (i as SIZE_T) < (*frame).nb_lights {
        if *(*frame).lights.offset(i as isize) == light {
            return D3DRM_OK;
        }
        i = i.wrapping_add(1);
    }

    if d3drm_array_reserve(
        core::ptr::addr_of_mut!((*frame).lights) as *mut *mut core::ffi::c_void,
        core::ptr::addr_of_mut!((*frame).lights_size),
        (*frame).nb_lights.wrapping_add(1 as SIZE_T),
        core::mem::size_of::<*mut IDirect3DRMLight>() as SIZE_T,
    ) == 0
    {
        return E_OUTOFMEMORY;
    }

    let fresh18 = (*frame).nb_lights;
    (*frame).nb_lights = (*frame).nb_lights.wrapping_add(1);
    *(*frame).lights.offset(fresh18 as isize) = light;
    IDirect3DRMLight_AddRef(light);

    return D3DRM_OK;
}

unsafe extern "system" fn d3drm_frame2_AddLight(iface: *mut IDirect3DRMFrame2, light: *mut IDirect3DRMLight) -> HRESULT {
    let mut frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame2(iface);
    WINE_TRACE!("iface %p, light %p.\n", iface, light);
    return d3drm_frame3_AddLight(core::ptr::addr_of_mut!((*frame).IDirect3DRMFrame3_iface), light);
}
unsafe extern "system" fn d3drm_frame1_AddLight(
    mut iface: *mut IDirect3DRMFrame,
    mut light: *mut IDirect3DRMLight,
) -> HRESULT {
    let mut frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame(iface);
    WINE_TRACE!("iface %p, light %p.\n", iface, light);
    return d3drm_frame3_AddLight(&raw mut (*frame).IDirect3DRMFrame3_iface, light);
}
unsafe extern "system" fn d3drm_frame3_AddMoveCallback(
    iface: *mut IDirect3DRMFrame3,
    cb: D3DRMFRAME3MOVECALLBACK,
    ctx: *mut core::ffi::c_void,
    flags: DWORD,
) -> HRESULT {
    // FIXME("iface %p, cb %p, ctx %p flags %#lx stub!\n", iface, cb, ctx, flags);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame2_AddMoveCallback(
    iface: *mut IDirect3DRMFrame2,
    cb: D3DRMFRAMEMOVECALLBACK,
    ctx: *mut core::ffi::c_void,
) -> HRESULT {
    // FIXME("iface %p, cb %p, ctx %p stub!\n", iface, cb, ctx);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame1_AddMoveCallback(
    iface: *mut IDirect3DRMFrame,
    cb: D3DRMFRAMEMOVECALLBACK,
    ctx: *mut core::ffi::c_void,
) -> HRESULT {
    // FIXME("iface %p, cb %p, ctx %p stub!\n", iface, cb, ctx);
    E_NOTIMPL
}

unsafe extern "system" fn d3drm_frame3_AddTransform(
    iface: *mut IDirect3DRMFrame3,
    type_0: D3DRMCOMBINETYPE,
    matrix: *mut [D3DVALUE; 4],
) -> HRESULT {
    let frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame3(iface);
    let m: *const d3drm_matrix = d3drm_matrix(matrix);

    if (*m)._14 != 0.0 || (*m)._24 != 0.0 || (*m)._34 != 0.0 || (*m)._44 != 1.0 {
        return D3DRMERR_BADVALUE;
    }

    match type_0 {
        D3DRMCOMBINE_REPLACE => {
            (*frame).transform = *m;
        }
        D3DRMCOMBINE_BEFORE => {
            d3drm_matrix_multiply_affine(
                core::ptr::addr_of_mut!((*frame).transform),
                m,
                core::ptr::addr_of_mut!((*frame).transform),
            );
        }
        D3DRMCOMBINE_AFTER => {
            d3drm_matrix_multiply_affine(
                core::ptr::addr_of_mut!((*frame).transform),
                core::ptr::addr_of_mut!((*frame).transform),
                m,
            );
        }
        _ => {
            FIXME!("Unhandled type %#x.\n", type_0);
            return D3DRMERR_BADVALUE;
        }
    }

    return S_OK;
}
unsafe extern "system" fn d3drm_frame2_AddTransform(
    iface: *mut IDirect3DRMFrame2,
    type_0: D3DRMCOMBINETYPE,
    matrix: *mut [D3DVALUE; 4],
) -> HRESULT {
    let frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame2(iface);

    return d3drm_frame3_AddTransform(core::ptr::addr_of_mut!((*frame).IDirect3DRMFrame3_iface), type_0, matrix);
}
unsafe extern "system" fn d3drm_frame1_AddTransform(
    mut iface: *mut IDirect3DRMFrame,
    mut type_0: D3DRMCOMBINETYPE,
    mut matrix: *mut [D3DVALUE; 4],
) -> HRESULT {
    let mut frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame(iface);
    return d3drm_frame3_AddTransform(&raw mut (*frame).IDirect3DRMFrame3_iface, type_0, matrix);
}

unsafe extern "system" fn d3drm_frame3_AddTranslation(
    iface: *mut IDirect3DRMFrame3,
    type_: D3DRMCOMBINETYPE,
    x: D3DVALUE,
    y: D3DVALUE,
    z: D3DVALUE,
) -> HRESULT {
    let frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame3(iface);

    TRACE!("iface %p, type %#x, x %.8e, y %.8e, z %.8e.\n", iface, type_, x as core::ffi::c_double, y as core::ffi::c_double, z as core::ffi::c_double);

    match type_ {
        D3DRMCOMBINE_REPLACE => {
            (*frame).transform = identity;
            (*frame).transform._41 = x;
            (*frame).transform._42 = y;
            (*frame).transform._43 = z;
        }

        D3DRMCOMBINE_BEFORE => {
            (*frame).transform._41 += x * (*frame).transform._11
                + y * (*frame).transform._21
                + z * (*frame).transform._31;
            (*frame).transform._42 += x * (*frame).transform._12
                + y * (*frame).transform._22
                + z * (*frame).transform._32;
            (*frame).transform._43 += x * (*frame).transform._13
                + y * (*frame).transform._23
                + z * (*frame).transform._33;
        }

        D3DRMCOMBINE_AFTER => {
            (*frame).transform._41 += x;
            (*frame).transform._42 += y;
            (*frame).transform._43 += z;
        }

        _ => {
            FIXME!("Unhandled type %#x.\n", type_);
            return D3DRMERR_BADVALUE;
        }
    }

    return D3DRM_OK;
}

unsafe extern "system" fn d3drm_frame2_AddTranslation(
    iface: *mut IDirect3DRMFrame2,
    type_0: D3DRMCOMBINETYPE,
    x: D3DVALUE,
    y: D3DVALUE,
    z: D3DVALUE,
) -> HRESULT {
    let frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame2(iface);
    WINE_TRACE!("iface %p, type %#x, x %.8e, y %.8e, z %.8e.\n", iface, type_0 as u32, x as f64, y as f64, z as f64);
    return d3drm_frame3_AddTranslation(core::ptr::addr_of_mut!((*frame).IDirect3DRMFrame3_iface), type_0, x, y, z);
}
unsafe extern "system" fn d3drm_frame1_AddTranslation(iface: *mut IDirect3DRMFrame, type_0: D3DRMCOMBINETYPE, x: D3DVALUE, y: D3DVALUE, z: D3DVALUE) -> HRESULT {
    let mut frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame(iface);
    return d3drm_frame3_AddTranslation(core::ptr::addr_of_mut!((*frame).IDirect3DRMFrame3_iface), type_0, x, y, z);
}

unsafe extern "system" fn d3drm_frame3_AddScale(
    mut iface: *mut IDirect3DRMFrame3,
    mut type_0: D3DRMCOMBINETYPE,
    mut sx: D3DVALUE,
    mut sy: D3DVALUE,
    mut sz: D3DVALUE,
) -> HRESULT {
    let mut frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame3(iface);
    TRACE!(
        "iface %p, type %#x, sx %.8e, sy %.8e, sz %.8e.\n",
        iface,
        type_0 as c_uint,
        sx as c_double,
        sy as c_double,
        sz as c_double
    );
    match type_0 as c_uint {
        D3DRMCOMBINE_REPLACE => {
            (*frame).transform = identity;
            (*frame).transform._11 = sx as c_float;
            (*frame).transform._22 = sy as c_float;
            (*frame).transform._33 = sz as c_float;
        }
        D3DRMCOMBINE_BEFORE => {
            (*frame).transform._11 *= sx as c_float;
            (*frame).transform._12 *= sx as c_float;
            (*frame).transform._13 *= sx as c_float;
            (*frame).transform._21 *= sy as c_float;
            (*frame).transform._22 *= sy as c_float;
            (*frame).transform._23 *= sy as c_float;
            (*frame).transform._31 *= sz as c_float;
            (*frame).transform._32 *= sz as c_float;
            (*frame).transform._33 *= sz as c_float;
        }
        D3DRMCOMBINE_AFTER => {
            (*frame).transform._11 *= sx as c_float;
            (*frame).transform._12 *= sy as c_float;
            (*frame).transform._13 *= sz as c_float;
            (*frame).transform._21 *= sx as c_float;
            (*frame).transform._22 *= sy as c_float;
            (*frame).transform._23 *= sz as c_float;
            (*frame).transform._31 *= sx as c_float;
            (*frame).transform._32 *= sy as c_float;
            (*frame).transform._33 *= sz as c_float;
            (*frame).transform._41 *= sx as c_float;
            (*frame).transform._42 *= sy as c_float;
            (*frame).transform._43 *= sz as c_float;
        }
        _ => {
            FIXME!("Unhandled type %#x.\n", type_0 as c_uint);
            return D3DRMERR_BADVALUE;
        }
    }
    return D3DRM_OK;
}
unsafe extern "system" fn d3drm_frame2_AddScale(iface: *mut IDirect3DRMFrame2, type_: D3DRMCOMBINETYPE, sx: D3DVALUE, sy: D3DVALUE, sz: D3DVALUE) -> HRESULT {
    let frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame2(iface);

    return d3drm_frame3_AddScale(core::ptr::addr_of_mut!((*frame).IDirect3DRMFrame3_iface), type_, sx, sy, sz);
}
unsafe extern "system" fn d3drm_frame1_AddScale(iface: *mut IDirect3DRMFrame, type_: D3DRMCOMBINETYPE, sx: D3DVALUE, sy: D3DVALUE, sz: D3DVALUE) -> HRESULT {
    let frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame(iface);

    return d3drm_frame3_AddScale(core::ptr::addr_of_mut!((*frame).IDirect3DRMFrame3_iface), type_, sx, sy, sz);
}

unsafe extern "system" fn d3drm_frame3_AddRotation(
    iface: *mut IDirect3DRMFrame3,
    type_: D3DRMCOMBINETYPE,
    x: D3DVALUE,
    y: D3DVALUE,
    z: D3DVALUE,
    theta: D3DVALUE,
) -> HRESULT {
    let frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame3(iface);
    let mut m: d3drm_matrix = core::mem::zeroed();
    let mut axis: D3DVECTOR = core::mem::zeroed();

    TRACE!(
        "iface %p, type %#x, x %.8e, y %.8e, z %.8e, theta %.8e.\n",
        iface,
        type_ as u32,
        x as f64,
        y as f64,
        z as f64,
        theta as f64
    );

    axis.__bindgen_anon_1.x = x;
    axis.__bindgen_anon_2.y = y;
    axis.__bindgen_anon_3.z = z;

    match type_ {
        D3DRMCOMBINE_REPLACE => {
            d3drm_matrix_set_rotation(
                core::ptr::addr_of_mut!((*frame).transform),
                core::ptr::addr_of_mut!(axis),
                theta,
            );
        }
        D3DRMCOMBINE_BEFORE => {
            d3drm_matrix_set_rotation(core::ptr::addr_of_mut!(m), core::ptr::addr_of_mut!(axis), theta);
            d3drm_matrix_multiply_affine(
                core::ptr::addr_of_mut!((*frame).transform),
                core::ptr::addr_of_mut!(m),
                core::ptr::addr_of_mut!((*frame).transform),
            );
        }
        D3DRMCOMBINE_AFTER => {
            d3drm_matrix_set_rotation(core::ptr::addr_of_mut!(m), core::ptr::addr_of_mut!(axis), theta);
            d3drm_matrix_multiply_affine(
                core::ptr::addr_of_mut!((*frame).transform),
                core::ptr::addr_of_mut!((*frame).transform),
                core::ptr::addr_of_mut!(m),
            );
        }
        _ => {
            FIXME!("Unhandled type %#x.\n", type_ as u32);
            return D3DRMERR_BADVALUE;
        }
    }

    return D3DRM_OK;
}
unsafe extern "system" fn d3drm_frame2_AddRotation(
    mut iface: *mut IDirect3DRMFrame2,
    mut type_0: D3DRMCOMBINETYPE,
    mut x: D3DVALUE,
    mut y: D3DVALUE,
    mut z: D3DVALUE,
    mut theta: D3DVALUE,
) -> HRESULT {
    let mut frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame2(iface);
    WINE_TRACE!("iface %p, type %#x, x %.8e, y %.8e, z %.8e, theta %.8e.\n", iface, type_0 as ::core::ffi::c_uint, x as ::core::ffi::c_double, y as ::core::ffi::c_double, z as ::core::ffi::c_double, theta as ::core::ffi::c_double);
    return d3drm_frame3_AddRotation(
        &raw mut (*frame).IDirect3DRMFrame3_iface,
        type_0,
        x,
        y,
        z,
        theta,
    );
}

unsafe extern "system" fn d3drm_frame1_AddRotation(
    iface: *mut IDirect3DRMFrame,
    type_0: D3DRMCOMBINETYPE,
    x: D3DVALUE,
    y: D3DVALUE,
    z: D3DVALUE,
    theta: D3DVALUE,
) -> HRESULT {
    let frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame(iface);
    WINE_TRACE!("iface %p, type %#x, x %.8e, y %.8e, z %.8e, theta %.8e.\n", iface, type_0 as u32, x as f64, y as f64, z as f64, theta as f64);
    return d3drm_frame3_AddRotation(
        &raw mut (*frame).IDirect3DRMFrame3_iface,
        type_0,
        x,
        y,
        z,
        theta,
    );
}

unsafe extern "system" fn d3drm_frame3_AddVisual(
    mut iface: *mut IDirect3DRMFrame3,
    mut visual: *mut IUnknown,
) -> HRESULT {
    let mut frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame3(iface);
    let mut i: ULONG = 0;
    WINE_TRACE!("iface %p, visual %p.\n", iface, visual);
    if visual.is_null() {
        return D3DRMERR_BADOBJECT;
    }
    i = 0;
    while (i as SIZE_T) < (*frame).nb_visuals {
        if *(*frame).visuals.offset(i as isize) == visual as *mut IDirect3DRMVisual {
            return D3DRM_OK;
        }
        i = i.wrapping_add(1);
    }
    if d3drm_array_reserve(
        &raw mut (*frame).visuals as *mut *mut ::core::ffi::c_void,
        &raw mut (*frame).visuals_size,
        (*frame).nb_visuals.wrapping_add(1 as SIZE_T),
        ::core::mem::size_of::<*mut IDirect3DRMVisual>() as SIZE_T,
    ) == 0
    {
        return E_OUTOFMEMORY;
    }
    let fresh16 = (*frame).nb_visuals;
    (*frame).nb_visuals = (*frame).nb_visuals.wrapping_add(1);
    let ref mut fresh17 = *(*frame).visuals.offset(fresh16 as isize);
    *fresh17 = visual as *mut IDirect3DRMVisual;
    IDirect3DRMVisual_AddRef((visual).cast());
    return D3DRM_OK;
}
unsafe extern "system" fn d3drm_frame2_AddVisual(
    mut iface: *mut IDirect3DRMFrame2,
    mut visual: *mut IDirect3DRMVisual,
) -> HRESULT {
    let mut frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame2(iface);
    WINE_TRACE!("iface %p, visual %p.\n", iface, visual);
    return d3drm_frame3_AddVisual(
        core::ptr::addr_of_mut!((*frame).IDirect3DRMFrame3_iface),
        visual as *mut IUnknown,
    );
}
unsafe extern "system" fn d3drm_frame1_AddVisual(
    mut iface: *mut IDirect3DRMFrame,
    mut visual: *mut IDirect3DRMVisual,
) -> HRESULT {
    let mut frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame(iface);
    WINE_TRACE!("iface %p, visual %p.\n", iface, visual);
    return d3drm_frame3_AddVisual(
        core::ptr::addr_of_mut!((*frame).IDirect3DRMFrame3_iface),
        visual as *mut IUnknown,
    );
}

unsafe extern "system" fn d3drm_frame3_GetChildren(iface: *mut IDirect3DRMFrame3, children: *mut *mut IDirect3DRMFrameArray) -> HRESULT {
    let mut frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame3(iface);
    let mut array: *mut d3drm_frame_array = core::ptr::null_mut();

    if children.is_null() {
        return D3DRMERR_BADVALUE;
    }

    array = d3drm_frame_array_create((*frame).nb_children as ::core::ffi::c_uint, (*frame).children);
    if array.is_null() {
        return E_OUTOFMEMORY;
    }

    *children = core::ptr::addr_of_mut!((*array).IDirect3DRMFrameArray_iface);

    return D3DRM_OK;
}

unsafe extern "system" fn d3drm_frame2_GetChildren(iface: *mut IDirect3DRMFrame2, children: *mut *mut IDirect3DRMFrameArray) -> HRESULT {
    let mut frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame2(iface);
    WINE_TRACE!("iface %p, children %p.\n", iface, children);
    return d3drm_frame3_GetChildren(&raw mut (*frame).IDirect3DRMFrame3_iface, children);
}
unsafe extern "system" fn d3drm_frame1_GetChildren(
    mut iface: *mut IDirect3DRMFrame,
    mut children: *mut *mut IDirect3DRMFrameArray,
) -> HRESULT {
    let mut frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame(iface);
    WINE_TRACE!("iface %p, children %p.\n", iface, children);
    return d3drm_frame3_GetChildren(&raw mut (*frame).IDirect3DRMFrame3_iface, children);
}
unsafe extern "system" fn d3drm_frame3_GetColor(iface: *mut IDirect3DRMFrame3) -> D3DCOLOR {
    // FIXME("iface %p stub!\n", iface);
    0
}
unsafe extern "system" fn d3drm_frame2_GetColor(iface: *mut IDirect3DRMFrame2) -> D3DCOLOR {
    // FIXME("iface %p stub!\n", iface);
    0
}
unsafe extern "system" fn d3drm_frame1_GetColor(iface: *mut IDirect3DRMFrame) -> D3DCOLOR {
    // FIXME("iface %p stub!\n", iface);
    0
}

unsafe extern "system" fn d3drm_frame3_GetLights(
    iface: *mut IDirect3DRMFrame3,
    lights: *mut *mut IDirect3DRMLightArray,
) -> HRESULT {
    let mut frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame3(iface);
    let mut array: *mut d3drm_light_array = core::ptr::null_mut::<d3drm_light_array>();
    WINE_TRACE!("iface %p, lights %p.\n", iface, lights);
    if lights.is_null() {
        return D3DRMERR_BADVALUE;
    }
    array = d3drm_light_array_create((*frame).nb_lights as u32, (*frame).lights);
    if array.is_null() {
        return E_OUTOFMEMORY;
    }
    *lights = core::ptr::addr_of_mut!((*array).IDirect3DRMLightArray_iface);
    return D3DRM_OK;
}
unsafe extern "system" fn d3drm_frame2_GetLights(
    iface: *mut IDirect3DRMFrame2,
    lights: *mut *mut IDirect3DRMLightArray,
) -> HRESULT {
    let frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame2(iface);
    WINE_TRACE!("iface %p, lights %p.\n", iface, lights);
    return d3drm_frame3_GetLights(core::ptr::addr_of_mut!((*frame).IDirect3DRMFrame3_iface), lights);
}

unsafe extern "system" fn d3drm_frame1_GetLights(iface: *mut IDirect3DRMFrame, lights: *mut *mut IDirect3DRMLightArray) -> HRESULT {
    let frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame(iface);

    return d3drm_frame3_GetLights(core::ptr::addr_of_mut!((*frame).IDirect3DRMFrame3_iface), lights);
}
unsafe extern "system" fn d3drm_frame3_GetMaterialMode(
    iface: *mut IDirect3DRMFrame3,
) -> D3DRMMATERIALMODE {
    // FIXME("iface %p stub!\n", iface);
    D3DRMMATERIAL_FROMPARENT
}
unsafe extern "system" fn d3drm_frame2_GetMaterialMode(
    iface: *mut IDirect3DRMFrame2,
) -> D3DRMMATERIALMODE {
    // FIXME("iface %p stub!\n", iface);
    D3DRMMATERIAL_FROMPARENT
}
unsafe extern "system" fn d3drm_frame1_GetMaterialMode(
    iface: *mut IDirect3DRMFrame,
) -> D3DRMMATERIALMODE {
    // FIXME("iface %p stub!\n", iface);
    D3DRMMATERIAL_FROMPARENT
}

unsafe extern "system" fn d3drm_frame3_GetParent(iface: *mut IDirect3DRMFrame3, parent: *mut *mut IDirect3DRMFrame3) -> HRESULT {
    let frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame3(iface);

    if parent.is_null() {
        return D3DRMERR_BADVALUE;
    }

    if !(*frame).parent.is_null() {
        *parent = core::ptr::addr_of_mut!((*(*frame).parent).IDirect3DRMFrame3_iface);
        IDirect3DRMFrame_AddRef((*parent).cast());
    } else {
        *parent = core::ptr::null_mut();
    }

    return D3DRM_OK;
}

unsafe extern "system" fn d3drm_frame2_GetParent(iface: *mut IDirect3DRMFrame2, parent: *mut *mut IDirect3DRMFrame) -> HRESULT {
    let frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame2(iface);

    if parent.is_null() {
        return D3DRMERR_BADVALUE;
    }

    if !(*frame).parent.is_null() {
        *parent = &raw mut (*(*frame).parent).IDirect3DRMFrame_iface;
        IDirect3DRMFrame_AddRef(*parent);
    } else {
        *parent = core::ptr::null_mut();
    }

    return D3DRM_OK;
}
unsafe extern "system" fn d3drm_frame1_GetParent(iface: *mut IDirect3DRMFrame, parent: *mut *mut IDirect3DRMFrame) -> HRESULT {
    let frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame(iface);
    WINE_TRACE!("iface %p, parent %p.\n", iface, parent);
    return d3drm_frame2_GetParent(core::ptr::addr_of_mut!((*frame).IDirect3DRMFrame2_iface), parent);
}
unsafe extern "system" fn d3drm_frame3_GetPosition(
    iface: *mut IDirect3DRMFrame3,
    reference: *mut IDirect3DRMFrame3,
    position: *mut D3DVECTOR,
) -> HRESULT {
    // FIXME("iface %p, reference %p, position %p stub!\n", iface, reference, position);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame2_GetPosition(
    iface: *mut IDirect3DRMFrame2,
    reference: *mut IDirect3DRMFrame,
    position: *mut D3DVECTOR,
) -> HRESULT {
    // FIXME("iface %p, reference %p, position %p stub!\n", iface, reference, position);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame1_GetPosition(
    iface: *mut IDirect3DRMFrame,
    reference: *mut IDirect3DRMFrame,
    position: *mut D3DVECTOR,
) -> HRESULT {
    // FIXME("iface %p, reference %p, position %p stub!\n", iface, reference, position);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame3_GetRotation(
    iface: *mut IDirect3DRMFrame3,
    reference: *mut IDirect3DRMFrame3,
    axis: *mut D3DVECTOR,
    theta: *mut D3DVALUE,
) -> HRESULT {
    // FIXME("iface %p, reference %p, axis %p, theta %p stub!\n", iface, reference, axis, theta);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame2_GetRotation(
    iface: *mut IDirect3DRMFrame2,
    reference: *mut IDirect3DRMFrame,
    axis: *mut D3DVECTOR,
    theta: *mut D3DVALUE,
) -> HRESULT {
    // FIXME("iface %p, reference %p, axis %p, theta %p stub!\n", iface, reference, axis, theta);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame1_GetRotation(
    iface: *mut IDirect3DRMFrame,
    reference: *mut IDirect3DRMFrame,
    axis: *mut D3DVECTOR,
    theta: *mut D3DVALUE,
) -> HRESULT {
    // FIXME("iface %p, reference %p, axis %p, theta %p stub!\n", iface, reference, axis, theta);
    E_NOTIMPL
}

unsafe extern "system" fn d3drm_frame3_GetScene(iface: *mut IDirect3DRMFrame3, scene: *mut *mut IDirect3DRMFrame3) -> HRESULT {
    let mut frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame3(iface);
    if scene.is_null() {
        return D3DRMERR_BADVALUE;
    }
    while !(*frame).parent.is_null() {
        frame = (*frame).parent;
    }
    *scene = core::ptr::addr_of_mut!((*frame).IDirect3DRMFrame3_iface);
    IDirect3DRMFrame3_AddRef(*scene);
    return D3DRM_OK;
}

unsafe extern "system" fn d3drm_frame2_GetScene(iface: *mut IDirect3DRMFrame2, scene: *mut *mut IDirect3DRMFrame) -> HRESULT {
    let frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame2(iface);
    let mut frame3: *mut IDirect3DRMFrame3 = core::ptr::null_mut();
    let mut hr: HRESULT;

    if scene.is_null() {
        return D3DRMERR_BADVALUE;
    }

    hr = IDirect3DRMFrame3_GetScene(&raw mut (*frame).IDirect3DRMFrame3_iface, &raw mut frame3);
    if (hr < 0) || frame3.is_null() {
        *scene = core::ptr::null_mut();
        return hr;
    }

    hr = IDirect3DRMFrame3_QueryInterface(frame3, &raw const IID_IDirect3DRMFrame, scene as *mut *mut core::ffi::c_void);
    IDirect3DRMFrame3_Release(frame3);

    return hr;
}

unsafe extern "system" fn d3drm_frame1_GetScene(iface: *mut IDirect3DRMFrame, scene: *mut *mut IDirect3DRMFrame) -> HRESULT {
    let mut frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame(iface);

    return d3drm_frame2_GetScene(core::ptr::addr_of_mut!((*frame).IDirect3DRMFrame2_iface), scene);
}
unsafe extern "system" fn d3drm_frame3_GetSortMode(
    iface: *mut IDirect3DRMFrame3,
) -> D3DRMSORTMODE {
    // FIXME("iface %p stub!\n", iface);
    D3DRMSORT_FROMPARENT
}
unsafe extern "system" fn d3drm_frame2_GetSortMode(
    iface: *mut IDirect3DRMFrame2,
) -> D3DRMSORTMODE {
    // FIXME("iface %p stub!\n", iface);
    D3DRMSORT_FROMPARENT
}
unsafe extern "system" fn d3drm_frame1_GetSortMode(
    iface: *mut IDirect3DRMFrame,
) -> D3DRMSORTMODE {
    // FIXME("iface %p stub!\n", iface);
    D3DRMSORT_FROMPARENT
}
unsafe extern "system" fn d3drm_frame3_GetTexture(
    iface: *mut IDirect3DRMFrame3,
    texture: *mut *mut IDirect3DRMTexture3,
) -> HRESULT {
    // FIXME("iface %p, texture %p stub!\n", iface, texture);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame2_GetTexture(
    iface: *mut IDirect3DRMFrame2,
    texture: *mut *mut IDirect3DRMTexture,
) -> HRESULT {
    // FIXME("iface %p, texture %p stub!\n", iface, texture);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame1_GetTexture(
    iface: *mut IDirect3DRMFrame,
    texture: *mut *mut IDirect3DRMTexture,
) -> HRESULT {
    // FIXME("iface %p, texture %p stub!\n", iface, texture);
    E_NOTIMPL
}

unsafe extern "system" fn d3drm_frame3_GetTransform(
    iface: *mut IDirect3DRMFrame3,
    reference: *mut IDirect3DRMFrame3,
    matrix: *mut [D3DVALUE; 4],
) -> HRESULT {
    let frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame3(iface);
    let m: *mut d3drm_matrix = d3drm_matrix(matrix) as *mut d3drm_matrix;

    if !reference.is_null() {
        FIXME!("Ignoring reference frame %p.\n", reference);
    }

    *m = (*frame).transform;

    return D3DRM_OK;
}

unsafe extern "system" fn d3drm_frame2_GetTransform(
    iface: *mut IDirect3DRMFrame2,
    matrix: *mut [D3DVALUE; 4],
) -> HRESULT {
    let frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame2(iface);
    let m: *mut d3drm_matrix = d3drm_matrix(matrix);

    TRACE!("iface %p, matrix %p.\n", iface, matrix);

    *m = (*frame).transform;

    return D3DRM_OK;
}
unsafe extern "system" fn d3drm_frame1_GetTransform(iface: *mut IDirect3DRMFrame, matrix: *mut [D3DVALUE; 4]) -> HRESULT {
    let frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame(iface);

    return d3drm_frame2_GetTransform(core::ptr::addr_of_mut!((*frame).IDirect3DRMFrame2_iface), matrix);
}
unsafe extern "system" fn d3drm_frame3_GetVelocity(
    iface: *mut IDirect3DRMFrame3,
    reference: *mut IDirect3DRMFrame3,
    velocity: *mut D3DVECTOR,
    with_rotation: BOOL,
) -> HRESULT {
    // FIXME("iface %p, reference %p, velocity %p, with_rotation %#x stub!\n", iface, reference, velocity, with_rotation);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame2_GetVelocity(
    iface: *mut IDirect3DRMFrame2,
    reference: *mut IDirect3DRMFrame,
    velocity: *mut D3DVECTOR,
    with_rotation: BOOL,
) -> HRESULT {
    // FIXME("iface %p, reference %p, velocity %p, with_rotation %#x stub!\n", iface, reference, velocity, with_rotation);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame1_GetVelocity(
    iface: *mut IDirect3DRMFrame,
    reference: *mut IDirect3DRMFrame,
    velocity: *mut D3DVECTOR,
    with_rotation: BOOL,
) -> HRESULT {
    // FIXME("iface %p, reference %p, velocity %p, with_rotation %#x stub!\n", iface, reference, velocity, with_rotation);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame3_GetOrientation(
    iface: *mut IDirect3DRMFrame3,
    reference: *mut IDirect3DRMFrame3,
    dir: *mut D3DVECTOR,
    up: *mut D3DVECTOR,
) -> HRESULT {
    // FIXME("iface %p, reference %p, dir %p, up %p stub!\n", iface, reference, dir, up);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame2_GetOrientation(
    iface: *mut IDirect3DRMFrame2,
    reference: *mut IDirect3DRMFrame,
    dir: *mut D3DVECTOR,
    up: *mut D3DVECTOR,
) -> HRESULT {
    // FIXME("iface %p, reference %p, dir %p, up %p stub!\n", iface, reference, dir, up);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame1_GetOrientation(
    iface: *mut IDirect3DRMFrame,
    reference: *mut IDirect3DRMFrame,
    dir: *mut D3DVECTOR,
    up: *mut D3DVECTOR,
) -> HRESULT {
    // FIXME("iface %p, reference %p, dir %p, up %p stub!\n", iface, reference, dir, up);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame3_GetVisuals(
    iface: *mut IDirect3DRMFrame3,
    count: *mut DWORD,
    visuals: *mut *mut IUnknown,
) -> HRESULT {
    // FIXME("iface %p, count %p, visuals %p stub!\n", iface, count, visuals);
    E_NOTIMPL
}

unsafe extern "system" fn d3drm_frame2_GetVisuals(
    iface: *mut IDirect3DRMFrame2,
    visuals: *mut *mut IDirect3DRMVisualArray,
) -> HRESULT {
    let mut frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame2(iface);
    let mut array: *mut d3drm_visual_array = core::ptr::null_mut();
    WINE_TRACE!("iface %p, visuals %p.\n", iface, visuals);
    if visuals.is_null() {
        return D3DRMERR_BADVALUE;
    }
    array = d3drm_visual_array_create((*frame).nb_visuals as u32, (*frame).visuals);
    if array.is_null() {
        return E_OUTOFMEMORY;
    }
    *visuals = &raw mut (*array).IDirect3DRMVisualArray_iface;
    return D3DRM_OK;
}

unsafe extern "system" fn d3drm_frame1_GetVisuals(iface: *mut IDirect3DRMFrame, visuals: *mut *mut IDirect3DRMVisualArray) -> HRESULT {
    let mut frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame(iface);
    WINE_TRACE!("iface %p, visuals %p.\n", iface, visuals);
    return d3drm_frame2_GetVisuals(&raw mut (*frame).IDirect3DRMFrame2_iface, visuals);
}
unsafe extern "system" fn d3drm_frame2_GetTextureTopology(
    iface: *mut IDirect3DRMFrame2,
    wrap_u: *mut BOOL,
    wrap_v: *mut BOOL,
) -> HRESULT {
    // FIXME("iface %p, wrap_u %p, wrap_v %p stub!\n", iface, wrap_u, wrap_v);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame1_GetTextureTopology(
    iface: *mut IDirect3DRMFrame,
    wrap_u: *mut BOOL,
    wrap_v: *mut BOOL,
) -> HRESULT {
    // FIXME("iface %p, wrap_u %p, wrap_v %p stub!\n", iface, wrap_u, wrap_v);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame3_InverseTransform(
    iface: *mut IDirect3DRMFrame3,
    d: *mut D3DVECTOR,
    s: *mut D3DVECTOR,
) -> HRESULT {
    // FIXME("iface %p, d %p, s %p stub!\n", iface, d, s);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame2_InverseTransform(
    iface: *mut IDirect3DRMFrame2,
    d: *mut D3DVECTOR,
    s: *mut D3DVECTOR,
) -> HRESULT {
    // FIXME("iface %p, d %p, s %p stub!\n", iface, d, s);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame1_InverseTransform(
    iface: *mut IDirect3DRMFrame,
    d: *mut D3DVECTOR,
    s: *mut D3DVECTOR,
) -> HRESULT {
    // FIXME("iface %p, d %p, s %p stub!\n", iface, d, s);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame3_Load(
    iface: *mut IDirect3DRMFrame3,
    filename: *mut core::ffi::c_void,
    name: *mut core::ffi::c_void,
    flags: D3DRMLOADOPTIONS,
    cb: D3DRMLOADTEXTURE3CALLBACK,
    ctx: *mut core::ffi::c_void,
) -> HRESULT {
    // FIXME("iface %p, filename %p, name %p, flags %#lx, cb %p, ctx %p stub!\n", iface, filename, name, flags, cb, ctx);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame2_Load(
    iface: *mut IDirect3DRMFrame2,
    filename: *mut core::ffi::c_void,
    name: *mut core::ffi::c_void,
    flags: D3DRMLOADOPTIONS,
    cb: D3DRMLOADTEXTURECALLBACK,
    ctx: *mut core::ffi::c_void,
) -> HRESULT {
    // FIXME("iface %p, filename %p, name %p, flags %#lx, cb %p, ctx %p stub!\n", iface, filename, name, flags, cb, ctx);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame1_Load(
    iface: *mut IDirect3DRMFrame,
    filename: *mut core::ffi::c_void,
    name: *mut core::ffi::c_void,
    flags: D3DRMLOADOPTIONS,
    cb: D3DRMLOADTEXTURECALLBACK,
    ctx: *mut core::ffi::c_void,
) -> HRESULT {
    // FIXME("iface %p, filename %p, name %p, flags %#lx, cb %p, ctx %p stub!\n", iface, filename, name, flags, cb, ctx);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame3_LookAt(
    iface: *mut IDirect3DRMFrame3,
    target: *mut IDirect3DRMFrame3,
    reference: *mut IDirect3DRMFrame3,
    constraint: D3DRMFRAMECONSTRAINT,
) -> HRESULT {
    // FIXME("iface %p, target %p, reference %p, constraint %#x stub!\n", iface, target, reference, constraint);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame2_LookAt(
    iface: *mut IDirect3DRMFrame2,
    target: *mut IDirect3DRMFrame,
    reference: *mut IDirect3DRMFrame,
    constraint: D3DRMFRAMECONSTRAINT,
) -> HRESULT {
    // FIXME("iface %p, target %p, reference %p, constraint %#x stub!\n", iface, target, reference, constraint);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame1_LookAt(
    iface: *mut IDirect3DRMFrame,
    target: *mut IDirect3DRMFrame,
    reference: *mut IDirect3DRMFrame,
    constraint: D3DRMFRAMECONSTRAINT,
) -> HRESULT {
    // FIXME("iface %p, target %p, reference %p, constraint %#x stub!\n", iface, target, reference, constraint);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame3_Move(
    iface: *mut IDirect3DRMFrame3,
    delta: D3DVALUE,
) -> HRESULT {
    // FIXME("iface %p, delta %.8e stub!\n", iface, delta);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame2_Move(
    iface: *mut IDirect3DRMFrame2,
    delta: D3DVALUE,
) -> HRESULT {
    // FIXME("iface %p, delta %.8e stub!\n", iface, delta);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame1_Move(
    iface: *mut IDirect3DRMFrame,
    delta: D3DVALUE,
) -> HRESULT {
    // FIXME("iface %p, delta %.8e stub!\n", iface, delta);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame3_DeleteChild(iface: *mut IDirect3DRMFrame3, child: *mut IDirect3DRMFrame3) -> HRESULT {
    let frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame3(iface);
    let child_impl: *mut d3drm_frame = unsafe_impl_from_IDirect3DRMFrame3(child);
    let mut i: ULONG;

    if child_impl.is_null() {
        return D3DRMERR_BADOBJECT;
    }

    i = 0;
    while (i as SIZE_T) < (*frame).nb_children {
        if *(*frame).children.offset(i as isize) == child {
            break;
        }
        i = i.wrapping_add(1);
    }

    if (i as SIZE_T) == (*frame).nb_children {
        return D3DRMERR_BADVALUE;
    }

    memmove(
        (*frame).children.offset(i as isize) as *mut ::core::ffi::c_void,
        (*frame).children.offset(i as isize).offset(1 as isize) as *const ::core::ffi::c_void,
        ((::core::mem::size_of::<*mut IDirect3DRMFrame3>() as SIZE_T).wrapping_mul(
            ((*frame).nb_children as SIZE_T)
                .wrapping_sub(1 as SIZE_T)
                .wrapping_sub(i as SIZE_T),
        )) as _,
    );
    IDirect3DRMFrame3_Release(child);
    (*child_impl).parent = ::core::ptr::null_mut();
    (*frame).nb_children = (*frame).nb_children.wrapping_sub(1);

    return D3DRM_OK;
}
unsafe extern "system" fn d3drm_frame2_DeleteChild(
    mut iface: *mut IDirect3DRMFrame2,
    mut child: *mut IDirect3DRMFrame,
) -> HRESULT {
    let mut frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame2(iface);
    let mut child3: *mut IDirect3DRMFrame3 = core::ptr::null_mut::<IDirect3DRMFrame3>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("iface %p, child %p.\n", iface, child);
    if child.is_null() {
        return D3DRMERR_BADOBJECT;
    }
    hr = IDirect3DRMFrame_QueryInterface(
        child,
        &raw const IID_IDirect3DRMFrame3,
        &raw mut child3 as *mut *mut core::ffi::c_void,
    );
    if hr < 0 {
        return D3DRMERR_BADOBJECT;
    }
    IDirect3DRMFrame_Release(child);

    return d3drm_frame3_DeleteChild(&raw mut (*frame).IDirect3DRMFrame3_iface, child3);
}

unsafe extern "system" fn d3drm_frame1_DeleteChild(
    mut iface: *mut IDirect3DRMFrame,
    mut child: *mut IDirect3DRMFrame,
) -> HRESULT {
    let mut frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame(iface);
    let mut child_frame: *mut d3drm_frame = unsafe_impl_from_IDirect3DRMFrame(child);
    WINE_TRACE!("iface %p, child %p.\n", iface, child);
    if child_frame.is_null() {
        return D3DRMERR_BADOBJECT;
    }
    return d3drm_frame3_DeleteChild(
        &raw mut (*frame).IDirect3DRMFrame3_iface,
        &raw mut (*child_frame).IDirect3DRMFrame3_iface,
    );
}

unsafe extern "system" fn d3drm_frame3_DeleteLight(iface: *mut IDirect3DRMFrame3, light: *mut IDirect3DRMLight) -> HRESULT {
    let mut frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame3(iface);
    let mut i: ULONG;

    if light.is_null() {
        return D3DRMERR_BADOBJECT;
    }

    /* Check if visual exists */
    i = 0;
    while (i as SIZE_T) < (*frame).nb_lights {
        if *(*frame).lights.offset(i as isize) == light {
            break;
        }
        i = i.wrapping_add(1);
    }

    if i as SIZE_T == (*frame).nb_lights {
        return D3DRMERR_BADVALUE;
    }

    memmove(
        (*frame).lights.offset(i as isize) as *mut core::ffi::c_void,
        (*frame).lights.offset(i as isize).offset(1 as isize) as *const core::ffi::c_void,
        ((core::mem::size_of::<*mut IDirect3DRMLight>() as SIZE_T).wrapping_mul(
            ((*frame).nb_lights as SIZE_T)
                .wrapping_sub(1)
                .wrapping_sub(i as SIZE_T),
        )) as _,
    );
    IDirect3DRMLight_Release(light);
    (*frame).nb_lights = (*frame).nb_lights.wrapping_sub(1);

    return D3DRM_OK;
}
unsafe extern "system" fn d3drm_frame2_DeleteLight(
    iface: *mut IDirect3DRMFrame2,
    light: *mut IDirect3DRMLight,
) -> HRESULT {
    let frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame2(iface);

    WINE_TRACE!("iface %p, light %p.\n", iface, light);

    return d3drm_frame3_DeleteLight(core::ptr::addr_of_mut!((*frame).IDirect3DRMFrame3_iface), light);
}

unsafe extern "system" fn d3drm_frame1_DeleteLight(iface: *mut IDirect3DRMFrame, light: *mut IDirect3DRMLight) -> HRESULT {
    let mut frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame(iface);

    TRACE!("iface %p, light %p.\n", iface, light);

    return d3drm_frame3_DeleteLight(core::ptr::addr_of_mut!((*frame).IDirect3DRMFrame3_iface), light);
}
unsafe extern "system" fn d3drm_frame3_DeleteMoveCallback(
    iface: *mut IDirect3DRMFrame3,
    cb: D3DRMFRAME3MOVECALLBACK,
    ctx: *mut core::ffi::c_void,
) -> HRESULT {
    // FIXME("iface %p, cb %p, ctx %p stub!\n", iface, cb, ctx);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame2_DeleteMoveCallback(
    iface: *mut IDirect3DRMFrame2,
    cb: D3DRMFRAMEMOVECALLBACK,
    ctx: *mut core::ffi::c_void,
) -> HRESULT {
    // FIXME("iface %p, cb %p, ctx %p stub!\n", iface, cb, ctx);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame1_DeleteMoveCallback(
    iface: *mut IDirect3DRMFrame,
    cb: D3DRMFRAMEMOVECALLBACK,
    ctx: *mut core::ffi::c_void,
) -> HRESULT {
    // FIXME("iface %p, cb %p, ctx %p stub!\n", iface, cb, ctx);
    E_NOTIMPL
}

unsafe extern "system" fn d3drm_frame3_DeleteVisual(iface: *mut IDirect3DRMFrame3, visual: *mut IUnknown) -> HRESULT {
    let mut frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame3(iface);
    let mut i: ULONG = 0;
    if visual.is_null() {
        return D3DRMERR_BADOBJECT;
    }
    i = 0 as ULONG;
    while (i as usize) < (*frame).nb_visuals as usize {
        if *(*frame).visuals.offset(i as isize) == visual as *mut IDirect3DRMVisual {
            break;
        }
        i = i.wrapping_add(1);
    }
    if i as usize == (*frame).nb_visuals as usize {
        return D3DRMERR_BADVALUE;
    }
    memmove(
        (*frame).visuals.offset(i as isize) as *mut core::ffi::c_void,
        (*frame).visuals.offset(i as isize).offset(1 as isize) as *const core::ffi::c_void,
        (core::mem::size_of::<*mut IDirect3DRMVisual>() as usize).wrapping_mul(
            ((*frame).nb_visuals as usize)
                .wrapping_sub(1 as usize)
                .wrapping_sub(i as usize),
        ),
    );
    IDirect3DRMVisual_Release(visual as *mut IDirect3DRMVisual);
    (*frame).nb_visuals = (*frame).nb_visuals.wrapping_sub(1);
    return D3DRM_OK;
}
unsafe extern "system" fn d3drm_frame2_DeleteVisual(iface: *mut IDirect3DRMFrame2, visual: *mut IDirect3DRMVisual) -> HRESULT {
    let mut frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame2(iface);
    return d3drm_frame3_DeleteVisual(core::ptr::addr_of_mut!((*frame).IDirect3DRMFrame3_iface), visual as *mut IUnknown);
}

unsafe extern "system" fn d3drm_frame1_DeleteVisual(iface: *mut IDirect3DRMFrame, visual: *mut IDirect3DRMVisual) -> HRESULT {
    let frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame(iface);

    return d3drm_frame3_DeleteVisual(core::ptr::addr_of_mut!((*frame).IDirect3DRMFrame3_iface), visual as *mut IUnknown);
}

unsafe extern "system" fn d3drm_frame3_GetSceneBackground(iface: *mut IDirect3DRMFrame3) -> D3DCOLOR {
    let frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame3(iface);

    return (*frame).scenebackground;
}

unsafe extern "system" fn d3drm_frame2_GetSceneBackground(
    mut iface: *mut IDirect3DRMFrame2,
) -> D3DCOLOR {
    let mut frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame2(iface);
    WINE_TRACE!("iface %p.\n", iface);
    return d3drm_frame3_GetSceneBackground(&raw mut (*frame).IDirect3DRMFrame3_iface);
}

unsafe extern "system" fn d3drm_frame1_GetSceneBackground(iface: *mut IDirect3DRMFrame) -> D3DCOLOR {
    let frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame(iface);

    TRACE!("iface %p.\n", iface);

    return d3drm_frame3_GetSceneBackground(core::ptr::addr_of_mut!((*frame).IDirect3DRMFrame3_iface));
}
unsafe extern "system" fn d3drm_frame3_GetSceneBackgroundDepth(
    iface: *mut IDirect3DRMFrame3,
    surface: *mut *mut IDirectDrawSurface,
) -> HRESULT {
    // FIXME("iface %p, surface %p stub!\n", iface, surface);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame2_GetSceneBackgroundDepth(
    iface: *mut IDirect3DRMFrame2,
    surface: *mut *mut IDirectDrawSurface,
) -> HRESULT {
    // FIXME("iface %p, surface %p stub!\n", iface, surface);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame1_GetSceneBackgroundDepth(
    iface: *mut IDirect3DRMFrame,
    surface: *mut *mut IDirectDrawSurface,
) -> HRESULT {
    // FIXME("iface %p, surface %p stub!\n", iface, surface);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame3_GetSceneFogColor(
    iface: *mut IDirect3DRMFrame3,
) -> D3DCOLOR {
    // FIXME("iface %p stub!\n", iface);
    0
}
unsafe extern "system" fn d3drm_frame2_GetSceneFogColor(
    iface: *mut IDirect3DRMFrame2,
) -> D3DCOLOR {
    // FIXME("iface %p stub!\n", iface);
    0
}
unsafe extern "system" fn d3drm_frame1_GetSceneFogColor(
    iface: *mut IDirect3DRMFrame,
) -> D3DCOLOR {
    // FIXME("iface %p stub!\n", iface);
    0
}
unsafe extern "system" fn d3drm_frame3_GetSceneFogEnable(
    iface: *mut IDirect3DRMFrame3,
) -> BOOL {
    // FIXME("iface %p stub!\n", iface);
    (FALSE as i32)
}
unsafe extern "system" fn d3drm_frame2_GetSceneFogEnable(
    iface: *mut IDirect3DRMFrame2,
) -> BOOL {
    // FIXME("iface %p stub!\n", iface);
    (FALSE as i32)
}
unsafe extern "system" fn d3drm_frame1_GetSceneFogEnable(
    iface: *mut IDirect3DRMFrame,
) -> BOOL {
    // FIXME("iface %p stub!\n", iface);
    (FALSE as i32)
}
unsafe extern "system" fn d3drm_frame3_GetSceneFogMode(
    iface: *mut IDirect3DRMFrame3,
) -> D3DRMFOGMODE {
    // FIXME("iface %p stub!\n", iface);
    D3DRMFOG_LINEAR
}
unsafe extern "system" fn d3drm_frame2_GetSceneFogMode(
    iface: *mut IDirect3DRMFrame2,
) -> D3DRMFOGMODE {
    // FIXME("iface %p stub!\n", iface);
    D3DRMFOG_LINEAR
}
unsafe extern "system" fn d3drm_frame1_GetSceneFogMode(
    iface: *mut IDirect3DRMFrame,
) -> D3DRMFOGMODE {
    // FIXME("iface %p stub!\n", iface);
    D3DRMFOG_LINEAR
}
unsafe extern "system" fn d3drm_frame3_GetSceneFogParams(
    iface: *mut IDirect3DRMFrame3,
    start: *mut D3DVALUE,
    end: *mut D3DVALUE,
    density: *mut D3DVALUE,
) -> HRESULT {
    // FIXME("iface %p, start %p, end %p, density %p stub!\n", iface, start, end, density);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame2_GetSceneFogParams(
    iface: *mut IDirect3DRMFrame2,
    start: *mut D3DVALUE,
    end: *mut D3DVALUE,
    density: *mut D3DVALUE,
) -> HRESULT {
    // FIXME("iface %p, start %p, end %p, density %p stub!\n", iface, start, end, density);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame1_GetSceneFogParams(
    iface: *mut IDirect3DRMFrame,
    start: *mut D3DVALUE,
    end: *mut D3DVALUE,
    density: *mut D3DVALUE,
) -> HRESULT {
    // FIXME("iface %p, start %p, end %p, density %p stub!\n", iface, start, end, density);
    E_NOTIMPL
}

unsafe extern "system" fn d3drm_frame3_SetSceneBackground(
    iface: *mut IDirect3DRMFrame3,
    color: D3DCOLOR,
) -> HRESULT {
    let frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame3(iface);
    WINE_TRACE!("iface %p, color 0x%08lx.\n", iface, color);
    (*frame).scenebackground = color;
    return D3DRM_OK;
}

unsafe extern "system" fn d3drm_frame2_SetSceneBackground(iface: *mut IDirect3DRMFrame2, color: D3DCOLOR) -> HRESULT {
    let frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame2(iface);

    return d3drm_frame3_SetSceneBackground(core::ptr::addr_of_mut!((*frame).IDirect3DRMFrame3_iface), color);
}

unsafe extern "system" fn d3drm_frame1_SetSceneBackground(iface: *mut IDirect3DRMFrame, color: D3DCOLOR) -> HRESULT {
    let mut frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame(iface);
    WINE_TRACE!("iface %p, color 0x%08lx.\n", iface, color);
    return d3drm_frame3_SetSceneBackground(core::ptr::addr_of_mut!((*frame).IDirect3DRMFrame3_iface), color);
}
unsafe extern "system" fn d3drm_frame3_SetSceneBackgroundRGB(iface: *mut IDirect3DRMFrame3, red: D3DVALUE, green: D3DVALUE, blue: D3DVALUE) -> HRESULT {
    let frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame3(iface);

    d3drm_set_color(core::ptr::addr_of_mut!((*frame).scenebackground), red, green, blue, 1.0f32);

    return D3DRM_OK;
}
unsafe extern "system" fn d3drm_frame2_SetSceneBackgroundRGB(iface: *mut IDirect3DRMFrame2, red: D3DVALUE, green: D3DVALUE, blue: D3DVALUE) -> HRESULT {
    let frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame2(iface);

    return d3drm_frame3_SetSceneBackgroundRGB(core::ptr::addr_of_mut!((*frame).IDirect3DRMFrame3_iface), red, green, blue);
}

unsafe extern "system" fn d3drm_frame1_SetSceneBackgroundRGB(
    iface: *mut IDirect3DRMFrame,
    red: D3DVALUE,
    green: D3DVALUE,
    blue: D3DVALUE,
) -> HRESULT {
    let mut frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame(iface);

    WINE_TRACE!("iface %p, red %.8e, green %.8e, blue %.8e.\n", iface, red as ::core::ffi::c_double, green as ::core::ffi::c_double, blue as ::core::ffi::c_double);

    return d3drm_frame3_SetSceneBackgroundRGB(
        core::ptr::addr_of_mut!((*frame).IDirect3DRMFrame3_iface),
        red,
        green,
        blue,
    );
}
unsafe extern "system" fn d3drm_frame3_SetSceneBackgroundDepth(
    iface: *mut IDirect3DRMFrame3,
    surface: *mut IDirectDrawSurface,
) -> HRESULT {
    // FIXME("iface %p, surface %p stub!\n", iface, surface);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame2_SetSceneBackgroundDepth(
    iface: *mut IDirect3DRMFrame2,
    surface: *mut IDirectDrawSurface,
) -> HRESULT {
    // FIXME("iface %p, surface %p stub!\n", iface, surface);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame1_SetSceneBackgroundDepth(
    iface: *mut IDirect3DRMFrame,
    surface: *mut IDirectDrawSurface,
) -> HRESULT {
    // FIXME("iface %p, surface %p stub!\n", iface, surface);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame3_SetSceneBackgroundImage(
    iface: *mut IDirect3DRMFrame3,
    texture: *mut IDirect3DRMTexture3,
) -> HRESULT {
    // FIXME("iface %p, texture %p stub!\n", iface, texture);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame2_SetSceneBackgroundImage(
    iface: *mut IDirect3DRMFrame2,
    texture: *mut IDirect3DRMTexture,
) -> HRESULT {
    // FIXME("iface %p, texture %p stub!\n", iface, texture);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame1_SetSceneBackgroundImage(
    iface: *mut IDirect3DRMFrame,
    texture: *mut IDirect3DRMTexture,
) -> HRESULT {
    // FIXME("iface %p, texture %p stub!\n", iface, texture);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame3_SetSceneFogEnable(
    iface: *mut IDirect3DRMFrame3,
    enable: BOOL,
) -> HRESULT {
    // FIXME("iface %p, enable %#x stub!\n", iface, enable);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame2_SetSceneFogEnable(
    iface: *mut IDirect3DRMFrame2,
    enable: BOOL,
) -> HRESULT {
    // FIXME("iface %p, enable %#x stub!\n", iface, enable);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame1_SetSceneFogEnable(
    iface: *mut IDirect3DRMFrame,
    enable: BOOL,
) -> HRESULT {
    // FIXME("iface %p, enable %#x stub!\n", iface, enable);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame3_SetSceneFogColor(
    iface: *mut IDirect3DRMFrame3,
    color: D3DCOLOR,
) -> HRESULT {
    // FIXME("iface %p, color 0x%08lx stub!\n", iface, color);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame2_SetSceneFogColor(
    iface: *mut IDirect3DRMFrame2,
    color: D3DCOLOR,
) -> HRESULT {
    // FIXME("iface %p, color 0x%08lx stub!\n", iface, color);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame1_SetSceneFogColor(
    iface: *mut IDirect3DRMFrame,
    color: D3DCOLOR,
) -> HRESULT {
    // FIXME("iface %p, color 0x%08lx stub!\n", iface, color);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame3_SetSceneFogMode(
    iface: *mut IDirect3DRMFrame3,
    mode: D3DRMFOGMODE,
) -> HRESULT {
    // FIXME("iface %p, mode %#x stub!\n", iface, mode);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame2_SetSceneFogMode(
    iface: *mut IDirect3DRMFrame2,
    mode: D3DRMFOGMODE,
) -> HRESULT {
    // FIXME("iface %p, mode %#x stub!\n", iface, mode);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame1_SetSceneFogMode(
    iface: *mut IDirect3DRMFrame,
    mode: D3DRMFOGMODE,
) -> HRESULT {
    // FIXME("iface %p, mode %#x stub!\n", iface, mode);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame3_SetSceneFogParams(
    iface: *mut IDirect3DRMFrame3,
    start: D3DVALUE,
    end: D3DVALUE,
    density: D3DVALUE,
) -> HRESULT {
    // FIXME("iface %p, start %.8e, end %.8e, density %.8e stub!\n", iface, start, end, density);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame2_SetSceneFogParams(
    iface: *mut IDirect3DRMFrame2,
    start: D3DVALUE,
    end: D3DVALUE,
    density: D3DVALUE,
) -> HRESULT {
    // FIXME("iface %p, start %.8e, end %.8e, density %.8e stub!\n", iface, start, end, density);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame1_SetSceneFogParams(
    iface: *mut IDirect3DRMFrame,
    start: D3DVALUE,
    end: D3DVALUE,
    density: D3DVALUE,
) -> HRESULT {
    // FIXME("iface %p, start %.8e, end %.8e, density %.8e stub!\n", iface, start, end, density);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame3_SetColor(
    iface: *mut IDirect3DRMFrame3,
    color: D3DCOLOR,
) -> HRESULT {
    // FIXME("iface %p, color 0x%08lx stub!\n", iface, color);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame2_SetColor(
    iface: *mut IDirect3DRMFrame2,
    color: D3DCOLOR,
) -> HRESULT {
    // FIXME("iface %p, color 0x%08lx stub!\n", iface, color);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame1_SetColor(
    iface: *mut IDirect3DRMFrame,
    color: D3DCOLOR,
) -> HRESULT {
    // FIXME("iface %p, color 0x%08lx stub!\n", iface, color);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame3_SetColorRGB(
    iface: *mut IDirect3DRMFrame3,
    red: D3DVALUE,
    green: D3DVALUE,
    blue: D3DVALUE,
) -> HRESULT {
    // FIXME("iface %p, red %.8e, green %.8e, blue %.8e stub!\n", iface, red, green, blue);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame2_SetColorRGB(
    iface: *mut IDirect3DRMFrame2,
    red: D3DVALUE,
    green: D3DVALUE,
    blue: D3DVALUE,
) -> HRESULT {
    // FIXME("iface %p, red %.8e, green %.8e, blue %.8e stub!\n", iface, red, green, blue);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame1_SetColorRGB(
    iface: *mut IDirect3DRMFrame,
    red: D3DVALUE,
    green: D3DVALUE,
    blue: D3DVALUE,
) -> HRESULT {
    // FIXME("iface %p, red %.8e, green %.8e, blue %.8e stub!\n", iface, red, green, blue);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame3_GetZbufferMode(
    iface: *mut IDirect3DRMFrame3,
) -> D3DRMZBUFFERMODE {
    // FIXME("iface %p stub!\n", iface);
    D3DRMZBUFFER_FROMPARENT
}
unsafe extern "system" fn d3drm_frame2_GetZbufferMode(
    iface: *mut IDirect3DRMFrame2,
) -> D3DRMZBUFFERMODE {
    // FIXME("iface %p stub!\n", iface);
    D3DRMZBUFFER_FROMPARENT
}
unsafe extern "system" fn d3drm_frame1_GetZbufferMode(
    iface: *mut IDirect3DRMFrame,
) -> D3DRMZBUFFERMODE {
    // FIXME("iface %p stub!\n", iface);
    D3DRMZBUFFER_FROMPARENT
}
unsafe extern "system" fn d3drm_frame3_SetMaterialMode(
    iface: *mut IDirect3DRMFrame3,
    mode: D3DRMMATERIALMODE,
) -> HRESULT {
    // FIXME("iface %p, mode %#x stub!\n", iface, mode);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame2_SetMaterialMode(
    iface: *mut IDirect3DRMFrame2,
    mode: D3DRMMATERIALMODE,
) -> HRESULT {
    // FIXME("iface %p, mode %#x stub!\n", iface, mode);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame1_SetMaterialMode(
    iface: *mut IDirect3DRMFrame,
    mode: D3DRMMATERIALMODE,
) -> HRESULT {
    // FIXME("iface %p, mode %#x stub!\n", iface, mode);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame3_SetOrientation(
    iface: *mut IDirect3DRMFrame3,
    reference: *mut IDirect3DRMFrame3,
    dx: D3DVALUE,
    dy: D3DVALUE,
    dz: D3DVALUE,
    ux: D3DVALUE,
    uy: D3DVALUE,
    uz: D3DVALUE,
) -> HRESULT {
    // FIXME("iface %p, reference %p, dx %.8e, dy %.8e, dz %.8e, ux %.8e, uy %.8e, uz %.8e stub!\n", iface, reference, dx, dy, dz, ux, uy, uz);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame2_SetOrientation(
    iface: *mut IDirect3DRMFrame2,
    reference: *mut IDirect3DRMFrame,
    dx: D3DVALUE,
    dy: D3DVALUE,
    dz: D3DVALUE,
    ux: D3DVALUE,
    uy: D3DVALUE,
    uz: D3DVALUE,
) -> HRESULT {
    // FIXME("iface %p, reference %p, dx %.8e, dy %.8e, dz %.8e, ux %.8e, uy %.8e, uz %.8e stub!\n", iface, reference, dx, dy, dz, ux, uy, uz);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame1_SetOrientation(
    iface: *mut IDirect3DRMFrame,
    reference: *mut IDirect3DRMFrame,
    dx: D3DVALUE,
    dy: D3DVALUE,
    dz: D3DVALUE,
    ux: D3DVALUE,
    uy: D3DVALUE,
    uz: D3DVALUE,
) -> HRESULT {
    // FIXME("iface %p, reference %p, dx %.8e, dy %.8e, dz %.8e, ux %.8e, uy %.8e, uz %.8e stub!\n", iface, reference, dx, dy, dz, ux, uy, uz);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame3_SetPosition(
    iface: *mut IDirect3DRMFrame3,
    reference: *mut IDirect3DRMFrame3,
    x: D3DVALUE,
    y: D3DVALUE,
    z: D3DVALUE,
) -> HRESULT {
    // FIXME("iface %p, reference %p, x %.8e, y %.8e, z %.8e stub!\n", iface, reference, x, y, z);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame2_SetPosition(
    iface: *mut IDirect3DRMFrame2,
    reference: *mut IDirect3DRMFrame,
    x: D3DVALUE,
    y: D3DVALUE,
    z: D3DVALUE,
) -> HRESULT {
    // FIXME("iface %p, reference %p, x %.8e, y %.8e, z %.8e stub!\n", iface, reference, x, y, z);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame1_SetPosition(
    iface: *mut IDirect3DRMFrame,
    reference: *mut IDirect3DRMFrame,
    x: D3DVALUE,
    y: D3DVALUE,
    z: D3DVALUE,
) -> HRESULT {
    // FIXME("iface %p, reference %p, x %.8e, y %.8e, z %.8e stub!\n", iface, reference, x, y, z);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame3_SetRotation(
    iface: *mut IDirect3DRMFrame3,
    reference: *mut IDirect3DRMFrame3,
    x: D3DVALUE,
    y: D3DVALUE,
    z: D3DVALUE,
    theta: D3DVALUE,
) -> HRESULT {
    // FIXME("iface %p, reference %p, x %.8e, y %.8e, z %.8e, theta %.8e stub!\n", iface, reference, x, y, z, theta);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame2_SetRotation(
    iface: *mut IDirect3DRMFrame2,
    reference: *mut IDirect3DRMFrame,
    x: D3DVALUE,
    y: D3DVALUE,
    z: D3DVALUE,
    theta: D3DVALUE,
) -> HRESULT {
    // FIXME("iface %p, reference %p, x %.8e, y %.8e, z %.8e, theta %.8e stub!\n", iface, reference, x, y, z, theta);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame1_SetRotation(
    iface: *mut IDirect3DRMFrame,
    reference: *mut IDirect3DRMFrame,
    x: D3DVALUE,
    y: D3DVALUE,
    z: D3DVALUE,
    theta: D3DVALUE,
) -> HRESULT {
    // FIXME("iface %p, reference %p, x %.8e, y %.8e, z %.8e, theta %.8e stub!\n", iface, reference, x, y, z, theta);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame3_SetSortMode(
    iface: *mut IDirect3DRMFrame3,
    mode: D3DRMSORTMODE,
) -> HRESULT {
    // FIXME("iface %p, mode %#x stub!\n", iface, mode);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame2_SetSortMode(
    iface: *mut IDirect3DRMFrame2,
    mode: D3DRMSORTMODE,
) -> HRESULT {
    // FIXME("iface %p, mode %#x stub!\n", iface, mode);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame1_SetSortMode(
    iface: *mut IDirect3DRMFrame,
    mode: D3DRMSORTMODE,
) -> HRESULT {
    // FIXME("iface %p, mode %#x stub!\n", iface, mode);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame3_SetTexture(
    iface: *mut IDirect3DRMFrame3,
    texture: *mut IDirect3DRMTexture3,
) -> HRESULT {
    // FIXME("iface %p, texture %p stub!\n", iface, texture);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame2_SetTexture(
    iface: *mut IDirect3DRMFrame2,
    texture: *mut IDirect3DRMTexture,
) -> HRESULT {
    // FIXME("iface %p, texture %p stub!\n", iface, texture);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame1_SetTexture(
    iface: *mut IDirect3DRMFrame,
    texture: *mut IDirect3DRMTexture,
) -> HRESULT {
    // FIXME("iface %p, texture %p stub!\n", iface, texture);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame2_SetTextureTopology(
    iface: *mut IDirect3DRMFrame2,
    wrap_u: BOOL,
    wrap_v: BOOL,
) -> HRESULT {
    // FIXME("iface %p, wrap_u %#x, wrap_v %#x stub!\n", iface, wrap_u, wrap_v);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame1_SetTextureTopology(
    iface: *mut IDirect3DRMFrame,
    wrap_u: BOOL,
    wrap_v: BOOL,
) -> HRESULT {
    // FIXME("iface %p, wrap_u %#x, wrap_v %#x stub!\n", iface, wrap_u, wrap_v);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame3_SetVelocity(
    iface: *mut IDirect3DRMFrame3,
    reference: *mut IDirect3DRMFrame3,
    x: D3DVALUE,
    y: D3DVALUE,
    z: D3DVALUE,
    with_rotation: BOOL,
) -> HRESULT {
    // FIXME("iface %p, reference %p, x %.8e, y %.8e, z %.8e, with_rotation %#x.\n", iface, reference, x, y, z, with_rotation);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame2_SetVelocity(
    iface: *mut IDirect3DRMFrame2,
    reference: *mut IDirect3DRMFrame,
    x: D3DVALUE,
    y: D3DVALUE,
    z: D3DVALUE,
    with_rotation: BOOL,
) -> HRESULT {
    // FIXME("iface %p, reference %p, x %.8e, y %.8e, z %.8e, with_rotation %#x stub!\n", iface, reference, x, y, z, with_rotation);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame1_SetVelocity(
    iface: *mut IDirect3DRMFrame,
    reference: *mut IDirect3DRMFrame,
    x: D3DVALUE,
    y: D3DVALUE,
    z: D3DVALUE,
    with_rotation: BOOL,
) -> HRESULT {
    // FIXME("iface %p, reference %p, x %.8e, y %.8e, z %.8e, with_rotation %#x stub!\n", iface, reference, x, y, z, with_rotation);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame3_SetZbufferMode(
    iface: *mut IDirect3DRMFrame3,
    mode: D3DRMZBUFFERMODE,
) -> HRESULT {
    // FIXME("iface %p, mode %#x stub!\n", iface, mode);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame2_SetZbufferMode(
    iface: *mut IDirect3DRMFrame2,
    mode: D3DRMZBUFFERMODE,
) -> HRESULT {
    // FIXME("iface %p, mode %#x stub!\n", iface, mode);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame1_SetZbufferMode(
    iface: *mut IDirect3DRMFrame,
    mode: D3DRMZBUFFERMODE,
) -> HRESULT {
    // FIXME("iface %p, mode %#x stub!\n", iface, mode);
    E_NOTIMPL
}

unsafe extern "system" fn d3drm_frame3_Transform(iface: *mut IDirect3DRMFrame3, d: *mut D3DVECTOR, s: *mut D3DVECTOR) -> HRESULT {
    let mut frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame3(iface);
    WINE_TRACE!("iface %p, d %p, s %p.\n", iface, d, s);
    // Diverges from the C, which transforms through either pointer unchecked.
    if d.is_null() || s.is_null() {
        return D3DRMERR_BADVALUE;
    }
    d3drm_vector_transform_affine(d, s, core::ptr::addr_of_mut!((*frame).transform));
    loop {
        frame = (*frame).parent;
        if frame.is_null() {
            break;
        }
        d3drm_vector_transform_affine(d, d, core::ptr::addr_of_mut!((*frame).transform));
    }
    return D3DRM_OK;
}

unsafe extern "system" fn d3drm_frame2_Transform(iface: *mut IDirect3DRMFrame2, d: *mut D3DVECTOR, s: *mut D3DVECTOR) -> HRESULT {
    let frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame2(iface);

    return d3drm_frame3_Transform(&raw mut (*frame).IDirect3DRMFrame3_iface, d, s);
}

unsafe extern "system" fn d3drm_frame1_Transform(
    mut iface: *mut IDirect3DRMFrame,
    mut d: *mut D3DVECTOR,
    mut s: *mut D3DVECTOR,
) -> HRESULT {
    let mut frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame(iface);
    WINE_TRACE!("iface %p, d %p, s %p.\n", iface, d, s);
    return d3drm_frame3_Transform(
        core::ptr::addr_of_mut!((*frame).IDirect3DRMFrame3_iface),
        d,
        s,
    );
}
unsafe extern "system" fn d3drm_frame2_AddMoveCallback2(
    iface: *mut IDirect3DRMFrame2,
    cb: D3DRMFRAMEMOVECALLBACK,
    ctx: *mut core::ffi::c_void,
    flags: DWORD,
) -> HRESULT {
    // FIXME("iface %p, cb %p, ctx %p, flags %#lx stub!\n", iface, cb, ctx, flags);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame3_GetBox(
    iface: *mut IDirect3DRMFrame3,
    r#box: *mut D3DRMBOX,
) -> HRESULT {
    // FIXME("iface %p, box %p stub!\n", iface, box);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame2_GetBox(
    iface: *mut IDirect3DRMFrame2,
    r#box: *mut D3DRMBOX,
) -> HRESULT {
    // FIXME("iface %p, box %p stub!\n", iface, box);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame3_GetBoxEnable(iface: *mut IDirect3DRMFrame3) -> BOOL {
    // FIXME("iface %p stub!\n", iface);
    (FALSE as i32)
}
unsafe extern "system" fn d3drm_frame2_GetBoxEnable(iface: *mut IDirect3DRMFrame2) -> BOOL {
    // FIXME("iface %p stub!\n", iface);
    (FALSE as i32)
}
unsafe extern "system" fn d3drm_frame3_GetAxes(
    iface: *mut IDirect3DRMFrame3,
    dir: *mut D3DVECTOR,
    up: *mut D3DVECTOR,
) -> HRESULT {
    // FIXME("iface %p, dir %p, up %p stub!\n", iface, dir, up);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame2_GetAxes(
    iface: *mut IDirect3DRMFrame2,
    dir: *mut D3DVECTOR,
    up: *mut D3DVECTOR,
) -> HRESULT {
    // FIXME("iface %p, dir %p, up %p stub!\n", iface, dir, up);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame3_GetMaterial(
    iface: *mut IDirect3DRMFrame3,
    material: *mut *mut IDirect3DRMMaterial2,
) -> HRESULT {
    // FIXME("iface %p, material %p stub!\n", iface, material);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame2_GetMaterial(
    iface: *mut IDirect3DRMFrame2,
    material: *mut *mut IDirect3DRMMaterial,
) -> HRESULT {
    // FIXME("iface %p, material %p stub!\n", iface, material);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame3_GetInheritAxes(iface: *mut IDirect3DRMFrame3) -> BOOL {
    // FIXME("iface %p stub!\n", iface);
    (FALSE as i32)
}
unsafe extern "system" fn d3drm_frame2_GetInheritAxes(iface: *mut IDirect3DRMFrame2) -> BOOL {
    // FIXME("iface %p stub!\n", iface);
    (FALSE as i32)
}
unsafe extern "system" fn d3drm_frame3_GetHierarchyBox(
    iface: *mut IDirect3DRMFrame3,
    r#box: *mut D3DRMBOX,
) -> HRESULT {
    // FIXME("iface %p, box %p stub!\n", iface, box);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame2_GetHierarchyBox(
    iface: *mut IDirect3DRMFrame2,
    r#box: *mut D3DRMBOX,
) -> HRESULT {
    // FIXME("iface %p, box %p stub!\n", iface, box);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame3_SetBox(
    iface: *mut IDirect3DRMFrame3,
    r#box: *mut D3DRMBOX,
) -> HRESULT {
    // FIXME("iface %p, box %p stub!\n", iface, box);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame3_SetBoxEnable(
    iface: *mut IDirect3DRMFrame3,
    enable: BOOL,
) -> HRESULT {
    // FIXME("iface %p, enable %#x stub!\n", iface, enable);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame3_SetAxes(
    iface: *mut IDirect3DRMFrame3,
    dx: D3DVALUE,
    dy: D3DVALUE,
    dz: D3DVALUE,
    ux: D3DVALUE,
    uy: D3DVALUE,
    uz: D3DVALUE,
) -> HRESULT {
    // FIXME("iface %p, dx %.8e, dy %.8e, dz %.8e, ux %.8e, uy %.8e, uz %.8e stub!\n", iface, dx, dy, dz, ux, uy, uz);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame3_SetInheritAxes(
    iface: *mut IDirect3DRMFrame3,
    inherit: BOOL,
) -> HRESULT {
    // FIXME("iface %p, inherit %#x stub!\n", iface, inherit);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame3_SetMaterial(
    iface: *mut IDirect3DRMFrame3,
    material: *mut IDirect3DRMMaterial2,
) -> HRESULT {
    // FIXME("iface %p, material %p stub!\n", iface, material);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame3_SetQuaternion(
    iface: *mut IDirect3DRMFrame3,
    reference: *mut IDirect3DRMFrame3,
    q: *mut D3DRMQUATERNION,
) -> HRESULT {
    // FIXME("iface %p, reference %p, q %p stub!\n", iface, reference, q);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame3_RayPick(
    iface: *mut IDirect3DRMFrame3,
    reference: *mut IDirect3DRMFrame3,
    ray: *mut D3DRMRAY,
    flags: DWORD,
    visuals: *mut *mut IDirect3DRMPicked2Array,
) -> HRESULT {
    // FIXME("iface %p, reference %p, ray %p, flags %#lx, visuals %p stub!\n", iface, reference, ray, flags, visuals);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame3_Save(
    iface: *mut IDirect3DRMFrame3,
    filename: *const i8,
    format: D3DRMXOFFORMAT,
    flags: D3DRMSAVEOPTIONS,
) -> HRESULT {
    // FIXME("iface %p, filename %s, format %#x, flags %#lx stub!\n", iface, debugstr_a(filename), format, flags);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame3_TransformVectors(
    iface: *mut IDirect3DRMFrame3,
    reference: *mut IDirect3DRMFrame3,
    num: DWORD,
    dst: *mut D3DVECTOR,
    src: *mut D3DVECTOR,
) -> HRESULT {
    // FIXME("iface %p, reference %p, num %lu, dst %p, src %p stub!\n", iface, reference, num, dst, src);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame3_InverseTransformVectors(
    iface: *mut IDirect3DRMFrame3,
    reference: *mut IDirect3DRMFrame3,
    num: DWORD,
    dst: *mut D3DVECTOR,
    src: *mut D3DVECTOR,
) -> HRESULT {
    // FIXME("iface %p, reference %p, num %lu, dst %p, src %p stub!\n", iface, reference, num, dst, src);
    E_NOTIMPL
}

unsafe extern "system" fn d3drm_frame3_SetTraversalOptions(iface: *mut IDirect3DRMFrame3, options: DWORD) -> HRESULT {
    static mut supported_options: DWORD = D3DRMFRAME_RENDERENABLE | D3DRMFRAME_PICKENABLE;
    let mut frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame3(iface);

    if (options & !supported_options) != 0 {
        return D3DRMERR_BADVALUE;
    }

    (*frame).traversal_options = options;

    return D3DRM_OK;
}

unsafe extern "system" fn d3drm_frame3_GetTraversalOptions(iface: *mut IDirect3DRMFrame3, options: *mut DWORD) -> HRESULT {
    let mut frame: *mut d3drm_frame = impl_from_IDirect3DRMFrame3(iface);

    if options.is_null() {
        return D3DRMERR_BADVALUE;
    }

    *options = (*frame).traversal_options;

    return D3DRM_OK;
}
unsafe extern "system" fn d3drm_frame3_SetSceneFogMethod(
    iface: *mut IDirect3DRMFrame3,
    flags: DWORD,
) -> HRESULT {
    // FIXME("iface %p, flags %#lx stub!\n", iface, flags);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame3_GetSceneFogMethod(
    iface: *mut IDirect3DRMFrame3,
    fog_mode: *mut DWORD,
) -> HRESULT {
    // FIXME("iface %p, fog_mode %p stub!\n", iface, fog_mode);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame3_SetMaterialOverride(
    iface: *mut IDirect3DRMFrame3,
    r#override: *mut D3DRMMATERIALOVERRIDE,
) -> HRESULT {
    // FIXME("iface %p, override %p stub!\n", iface, override);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_frame3_GetMaterialOverride(
    iface: *mut IDirect3DRMFrame3,
    r#override: *mut D3DRMMATERIALOVERRIDE,
) -> HRESULT {
    // FIXME("iface %p, override %p stub!\n", iface, override);
    E_NOTIMPL
}
#[no_mangle]
pub unsafe extern "C" fn unsafe_impl_from_IDirect3DRMFrame3(iface: *mut IDirect3DRMFrame3) -> *mut d3drm_frame {
    if iface.is_null() {
        return core::ptr::null_mut();
    }
    assert!((*iface).lpVtbl == &raw const d3drm_frame3_vtbl);

    return impl_from_IDirect3DRMFrame3(iface);
}
#[no_mangle]
pub unsafe extern "C" fn unsafe_impl_from_IDirect3DRMFrame(iface: *mut IDirect3DRMFrame) -> *mut d3drm_frame {
    if iface.is_null() {
        return core::ptr::null_mut();
    }
    assert!(((*iface).lpVtbl as *const ()) == (&raw const d3drm_frame1_vtbl as *const ()));

    return impl_from_IDirect3DRMFrame(iface);
}
#[no_mangle]
pub unsafe extern "C" fn d3drm_frame_create(
    frame: *mut *mut d3drm_frame,
    parent_frame: *mut IUnknown,
    d3drm: *mut IDirect3DRM,
) -> HRESULT {
    static classname: [c_char; 6] = [
        b'F' as c_char,
        b'r' as c_char,
        b'a' as c_char,
        b'm' as c_char,
        b'e' as c_char,
        0,
    ];
    let mut object: *mut d3drm_frame = core::ptr::null_mut();
    let mut hr: HRESULT = D3DRM_OK;

    object = calloc(1 as usize, core::mem::size_of::<d3drm_frame>() as usize) as *mut d3drm_frame;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).IDirect3DRMFrame_iface.lpVtbl = &raw const d3drm_frame1_vtbl as *const IDirect3DRMFrameVtbl;
    (*object).IDirect3DRMFrame2_iface.lpVtbl = &raw const d3drm_frame2_vtbl as *const IDirect3DRMFrame2Vtbl;
    (*object).IDirect3DRMFrame3_iface.lpVtbl = &raw const d3drm_frame3_vtbl as *const IDirect3DRMFrame3Vtbl;
    (*object).d3drm = d3drm;
    (*object).ref_ = 1 as LONG;
    d3drm_set_color(&raw mut (*object).scenebackground, 0.0f32, 0.0f32, 0.0f32, 1.0f32);
    (*object).traversal_options = (D3DRMFRAME_RENDERENABLE | D3DRMFRAME_PICKENABLE) as DWORD;

    d3drm_object_init(&raw mut (*object).obj, &raw const classname as *const c_char);

    (*object).transform = identity;

    if !parent_frame.is_null() {
        let mut p: *mut IDirect3DRMFrame3 = core::ptr::null_mut();

        hr = IDirect3DRMFrame_QueryInterface((parent_frame).cast(), &raw const IID_IDirect3DRMFrame3, &raw mut p as *mut *mut c_void);
        if hr < 0 {
            free(object as *mut c_void);
            return hr;
        }
        IDirect3DRMFrame_Release((parent_frame).cast());
        IDirect3DRMFrame3_AddChild(p, &raw mut (*object).IDirect3DRMFrame3_iface);
    }

    IDirect3DRM_AddRef((*object).d3drm);

    *frame = object;

    return hr;
}

unsafe extern "system" fn d3drm_animation2_QueryInterface(iface: *mut IDirect3DRMAnimation2, riid: REFIID, out: *mut *mut c_void) -> HRESULT {
    let animation: *mut d3drm_animation = impl_from_IDirect3DRMAnimation2(iface);

    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDirect3DRMAnimation))
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDirect3DRMObject))
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown))
    {
        *out = core::ptr::addr_of_mut!((*animation).IDirect3DRMAnimation_iface) as *mut c_void;
    }
    else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDirect3DRMAnimation2))
    {
        *out = core::ptr::addr_of_mut!((*animation).IDirect3DRMAnimation2_iface) as *mut c_void;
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

unsafe extern "system" fn d3drm_animation1_QueryInterface(iface: *mut IDirect3DRMAnimation, riid: *const IID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let animation: *mut d3drm_animation = impl_from_IDirect3DRMAnimation(iface);

    return IDirect3DRMAnimation2_QueryInterface(core::ptr::addr_of_mut!((*animation).IDirect3DRMAnimation2_iface), riid, out);
}

unsafe extern "system" fn d3drm_animation2_AddRef(iface: *mut IDirect3DRMAnimation2) -> ULONG {
    let animation: *mut d3drm_animation = impl_from_IDirect3DRMAnimation2(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*animation).ref_)) as ULONG;

    return refcount;
}

unsafe extern "system" fn d3drm_animation1_AddRef(iface: *mut IDirect3DRMAnimation) -> ULONG {
    let animation: *mut d3drm_animation = impl_from_IDirect3DRMAnimation(iface);
    return IDirect3DRMAnimation2_AddRef(core::ptr::addr_of_mut!((*animation).IDirect3DRMAnimation2_iface));
}
unsafe extern "system" fn d3drm_animation2_Release(iface: *mut IDirect3DRMAnimation2) -> ULONG {
    let animation: *mut d3drm_animation = impl_from_IDirect3DRMAnimation2(iface);
    let refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*animation).ref_)) as ULONG;

    if refcount == 0 {
        d3drm_object_cleanup(
            core::ptr::addr_of_mut!((*animation).IDirect3DRMAnimation_iface) as *mut IDirect3DRMObject,
            core::ptr::addr_of_mut!((*animation).obj),
        );
        IDirect3DRM_Release((*animation).d3drm);
        free((*animation).rotate.keys as *mut core::ffi::c_void);
        free((*animation).scale.keys as *mut core::ffi::c_void);
        free((*animation).position.keys as *mut core::ffi::c_void);
        free(animation as *mut core::ffi::c_void);
    }

    return refcount;
}

unsafe extern "system" fn d3drm_animation1_Release(iface: *mut IDirect3DRMAnimation) -> ULONG {
    let mut animation: *mut d3drm_animation = impl_from_IDirect3DRMAnimation(iface);

    return IDirect3DRMAnimation2_Release(core::ptr::addr_of_mut!((*animation).IDirect3DRMAnimation2_iface));
}
unsafe extern "system" fn d3drm_animation2_Clone(
    iface: *mut IDirect3DRMAnimation2,
    outer: *mut IUnknown,
    iid: REFIID,
    out: *mut *mut core::ffi::c_void,
) -> HRESULT {
    // FIXME("iface %p, outer %p, iid %s, out %p stub!\n", iface, outer, debugstr_guid(iid), out);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_animation1_Clone(
    iface: *mut IDirect3DRMAnimation,
    outer: *mut IUnknown,
    iid: REFIID,
    out: *mut *mut core::ffi::c_void,
) -> HRESULT {
    // FIXME("iface %p, outer %p, iid %s, out %p stub!\n", iface, outer, debugstr_guid(iid), out);
    E_NOTIMPL
}

unsafe extern "system" fn d3drm_animation2_AddDestroyCallback(iface: *mut IDirect3DRMAnimation2, cb: D3DRMOBJECTCALLBACK, ctx: *mut core::ffi::c_void) -> HRESULT {
    let mut animation: *mut d3drm_animation = impl_from_IDirect3DRMAnimation2(iface);

    return d3drm_object_add_destroy_callback(core::ptr::addr_of_mut!((*animation).obj), cb, ctx);
}

unsafe extern "system" fn d3drm_animation1_AddDestroyCallback(
    iface: *mut IDirect3DRMAnimation,
    cb: D3DRMOBJECTCALLBACK,
    ctx: *mut core::ffi::c_void,
) -> HRESULT {
    let animation: *mut d3drm_animation = impl_from_IDirect3DRMAnimation(iface);

    return IDirect3DRMAnimation2_AddDestroyCallback(
        core::ptr::addr_of_mut!((*animation).IDirect3DRMAnimation2_iface),
        cb,
        ctx,
    );
}

unsafe extern "system" fn d3drm_animation2_DeleteDestroyCallback(
    iface: *mut IDirect3DRMAnimation2,
    cb: D3DRMOBJECTCALLBACK,
    ctx: *mut core::ffi::c_void,
) -> HRESULT {
    let animation: *mut d3drm_animation = impl_from_IDirect3DRMAnimation2(iface);

    WINE_TRACE!("iface %p, cb %p, ctx %p.\n", iface, cb, ctx);

    return d3drm_object_delete_destroy_callback(core::ptr::addr_of_mut!((*animation).obj), cb, ctx);
}

unsafe extern "system" fn d3drm_animation1_DeleteDestroyCallback(
    mut iface: *mut IDirect3DRMAnimation,
    mut cb: D3DRMOBJECTCALLBACK,
    mut ctx: *mut core::ffi::c_void,
) -> HRESULT {
    let mut animation: *mut d3drm_animation = impl_from_IDirect3DRMAnimation(iface);

    return IDirect3DRMAnimation2_DeleteDestroyCallback(
        core::ptr::addr_of_mut!((*animation).IDirect3DRMAnimation2_iface),
        cb,
        ctx,
    );
}

unsafe extern "system" fn d3drm_animation2_SetAppData(iface: *mut IDirect3DRMAnimation2, data: DWORD) -> HRESULT {
    let mut animation: *mut d3drm_animation = impl_from_IDirect3DRMAnimation2(iface);

    (*animation).obj.appdata = data;

    return D3DRM_OK;
}
unsafe extern "system" fn d3drm_animation1_SetAppData(mut iface: *mut IDirect3DRMAnimation, mut data: DWORD) -> HRESULT {
    let mut animation: *mut d3drm_animation = impl_from_IDirect3DRMAnimation(iface);
    WINE_TRACE!("iface %p, data %#lx.\n", iface, data);
    return d3drm_animation2_SetAppData(&raw mut (*animation).IDirect3DRMAnimation2_iface, data);
}

unsafe extern "system" fn d3drm_animation2_GetAppData(iface: *mut IDirect3DRMAnimation2) -> DWORD {
    let mut animation: *mut d3drm_animation = impl_from_IDirect3DRMAnimation2(iface);

    return (*animation).obj.appdata;
}
unsafe extern "system" fn d3drm_animation1_GetAppData(iface: *mut IDirect3DRMAnimation) -> DWORD {
    let animation: *mut d3drm_animation = impl_from_IDirect3DRMAnimation(iface);

    return d3drm_animation2_GetAppData(core::ptr::addr_of_mut!((*animation).IDirect3DRMAnimation2_iface));
}
unsafe extern "system" fn d3drm_animation2_SetName(
    iface: *mut IDirect3DRMAnimation2,
    name: *const core::ffi::c_char,
) -> HRESULT {
    let animation: *mut d3drm_animation = impl_from_IDirect3DRMAnimation2(iface);
    WINE_TRACE!("iface %p, name %s.\n", iface, debugstr_a(name));
    return d3drm_object_set_name(core::ptr::addr_of_mut!((*animation).obj), name);
}

unsafe extern "system" fn d3drm_animation1_SetName(
    iface: *mut IDirect3DRMAnimation,
    name: *const core::ffi::c_char,
) -> HRESULT {
    let animation: *mut d3drm_animation = impl_from_IDirect3DRMAnimation(iface);
    WINE_TRACE!("iface %p, name %s.\n", iface, debugstr_a(name));
    return d3drm_animation2_SetName(&raw mut (*animation).IDirect3DRMAnimation2_iface, name);
}

unsafe extern "system" fn d3drm_animation2_GetName(iface: *mut IDirect3DRMAnimation2, size: *mut DWORD, name: *mut core::ffi::c_char) -> HRESULT {
    let mut animation: *mut d3drm_animation = impl_from_IDirect3DRMAnimation2(iface);

    TRACE!("iface %p, size %p, name %p.\n", iface, size, name);

    return d3drm_object_get_name(core::ptr::addr_of_mut!((*animation).obj), size, name);
}
unsafe extern "system" fn d3drm_animation1_GetName(
    iface: *mut IDirect3DRMAnimation,
    size: *mut DWORD,
    name: *mut ::core::ffi::c_char,
) -> HRESULT {
    let animation: *mut d3drm_animation = impl_from_IDirect3DRMAnimation(iface);
    WINE_TRACE!("iface %p, size %p, name %p.\n", iface, size, name);
    return d3drm_animation2_GetName(
        core::ptr::addr_of_mut!((*animation).IDirect3DRMAnimation2_iface),
        size,
        name,
    );
}

unsafe extern "system" fn d3drm_animation2_GetClassName(iface: *mut IDirect3DRMAnimation2, size: *mut DWORD, name: *mut core::ffi::c_char) -> HRESULT {
    let mut animation: *mut d3drm_animation = impl_from_IDirect3DRMAnimation2(iface);
    TRACE!("iface %p, size %p, name %p.\n", iface, size, name);
    return d3drm_object_get_class_name(core::ptr::addr_of_mut!((*animation).obj), size, name);
}

unsafe extern "system" fn d3drm_animation1_GetClassName(iface: *mut IDirect3DRMAnimation, size: *mut DWORD, name: *mut core::ffi::c_char) -> HRESULT {
    let animation: *mut d3drm_animation = impl_from_IDirect3DRMAnimation(iface);
    TRACE!("iface %p, size %p, name %p.\n", iface, size, name);
    return d3drm_animation2_GetClassName(core::ptr::addr_of_mut!((*animation).IDirect3DRMAnimation2_iface), size, name);
}

unsafe extern "system" fn d3drm_animation2_SetOptions(iface: *mut IDirect3DRMAnimation2, options: D3DRMANIMATIONOPTIONS) -> HRESULT {
    let animation: *mut d3drm_animation = impl_from_IDirect3DRMAnimation2(iface);
    let supported_options: DWORD = (D3DRMANIMATION_OPEN | D3DRMANIMATION_CLOSED | D3DRMANIMATION_LINEARPOSITION
        | D3DRMANIMATION_SPLINEPOSITION | D3DRMANIMATION_SCALEANDROTATION | D3DRMANIMATION_POSITION) as DWORD;

    if (options as DWORD & supported_options) == 0 {
        return D3DRMERR_BADVALUE;
    }

    if ((options & ((D3DRMANIMATION_OPEN | D3DRMANIMATION_CLOSED) as D3DRMANIMATIONOPTIONS))
        == ((D3DRMANIMATION_OPEN | D3DRMANIMATION_CLOSED) as D3DRMANIMATIONOPTIONS))
        || ((options & ((D3DRMANIMATION_LINEARPOSITION | D3DRMANIMATION_SPLINEPOSITION) as D3DRMANIMATIONOPTIONS))
            == ((D3DRMANIMATION_LINEARPOSITION | D3DRMANIMATION_SPLINEPOSITION) as D3DRMANIMATIONOPTIONS))
        || ((options & ((D3DRMANIMATION_SCALEANDROTATION | D3DRMANIMATION_POSITION) as D3DRMANIMATIONOPTIONS))
            == ((D3DRMANIMATION_SCALEANDROTATION | D3DRMANIMATION_POSITION) as D3DRMANIMATIONOPTIONS))
    {
        return D3DRMERR_BADVALUE;
    }

    (*animation).options = options;

    return D3DRM_OK;
}
unsafe extern "system" fn d3drm_animation1_SetOptions(
    mut iface: *mut IDirect3DRMAnimation,
    mut options: D3DRMANIMATIONOPTIONS,
) -> HRESULT {
    let mut animation: *mut d3drm_animation = impl_from_IDirect3DRMAnimation(iface);
    WINE_TRACE!("iface %p, %#lx.\n", iface, options);
    return d3drm_animation2_SetOptions(&raw mut (*animation).IDirect3DRMAnimation2_iface, options);
}

unsafe extern "C" fn d3drm_animation_lookup_key(
    keys: *const d3drm_animation_key,
    count: SIZE_T,
    time: D3DVALUE,
) -> SIZE_T {
    let mut start: SIZE_T = 0;
    let mut cur: SIZE_T = 0;
    let mut end: SIZE_T = count;

    while start < end {
        cur = start + (end - start) / 2;

        if time == (*keys.add((cur) as _)).time {
            return cur;
        }

        if time < (*keys.add((cur) as _)).time {
            end = cur;
        } else {
            start = cur + 1;
        }
    }

    return cur;
}

unsafe extern "C" fn d3drm_animation_get_index_min(keys: *const d3drm_animation_key, count: SIZE_T, time: D3DVALUE) -> SIZE_T {
    let mut i: SIZE_T;

    i = d3drm_animation_lookup_key(keys, count, time);
    while i > 0 && (*keys.offset(i.wrapping_sub(1) as isize)).time == time {
        i = i.wrapping_sub(1);
    }

    return i;
}

unsafe extern "C" fn d3drm_animation_get_index_max(keys: *const d3drm_animation_key, count: SIZE_T, time: D3DVALUE) -> SIZE_T {
    let mut i: SIZE_T;

    i = d3drm_animation_lookup_key(keys, count, time);
    while i < count.wrapping_sub(1) && (*keys.add((i.wrapping_add(1)) as _)).time == time {
        i += 1;
    }

    return i;
}

unsafe extern "C" fn d3drm_animation_get_insert_position(keys: *const d3drm_animation_keys, time: D3DVALUE) -> SIZE_T {
    if (*keys).count == 0 || time < (*(*keys).keys.offset(0 as isize)).time {
        return 0;
    }

    if time >= (*(*keys).keys.offset((*keys).count.wrapping_sub(1 as SIZE_T) as isize)).time {
        return (*keys).count;
    }

    return d3drm_animation_get_index_max((*keys).keys, (*keys).count, time);
}

unsafe extern "C" fn d3drm_animation_get_range(
    keys: *const d3drm_animation_keys,
    time_min: D3DVALUE,
    time_max: D3DVALUE,
    count: *mut SIZE_T,
) -> *const d3drm_animation_key {
    let mut min: SIZE_T;
    if (*keys).count == 0
        || time_max < (*(*keys).keys.offset(0 as isize)).time
        || time_min
            > (*(*keys)
                .keys
                .offset((*keys).count.wrapping_sub(1 as SIZE_T) as isize))
            .time
    {
        return core::ptr::null::<d3drm_animation_key>();
    }
    min = d3drm_animation_get_index_min((*keys).keys, (*keys).count, time_min);
    if !count.is_null() {
        *count = d3drm_animation_get_index_max(
            (*keys).keys.offset(min as isize) as *mut d3drm_animation_key,
            (*keys).count.wrapping_sub(min),
            time_max,
        )
        .wrapping_sub(min)
        .wrapping_add(1 as SIZE_T);
    }
    return (*keys).keys.offset(min as isize) as *const d3drm_animation_key;
}

unsafe extern "system" fn d3drm_animation2_AddKey(
    iface: *mut IDirect3DRMAnimation2,
    key: *mut D3DRMANIMATIONKEY,
) -> HRESULT {
    let animation: *mut d3drm_animation = impl_from_IDirect3DRMAnimation2(iface);
    let mut keys: *mut d3drm_animation_keys = core::ptr::null_mut();
    let mut index: SIZE_T;

    WINE_TRACE!("iface %p, key %p.\n", iface, key);

    if key.is_null() || (*key).dwSize as usize != core::mem::size_of::<D3DRMANIMATIONKEY>() as usize {
        return E_INVALIDARG;
    }

    let dwKeyType = (*key).dwKeyType;
    if dwKeyType == D3DRMANIMATION_POSITIONKEY {
        keys = &raw mut (*animation).position;
    } else if dwKeyType == D3DRMANIMATION_SCALEKEY {
        keys = &raw mut (*animation).scale;
    } else if dwKeyType == D3DRMANIMATION_ROTATEKEY {
        keys = &raw mut (*animation).rotate;
    } else {
        return E_INVALIDARG;
    }

    index = d3drm_animation_get_insert_position(keys, (*key).dvTime);

    if d3drm_array_reserve(
        &raw mut (*keys).keys as *mut *mut core::ffi::c_void,
        &raw mut (*keys).size,
        (*keys).count.wrapping_add(1),
        core::mem::size_of::<d3drm_animation_key>() as SIZE_T,
    ) == 0
    {
        return E_OUTOFMEMORY;
    }

    if index < (*keys).count {
        memmove(
            (*keys).keys.offset(index.wrapping_add(1) as isize) as *mut core::ffi::c_void,
            (*keys).keys.offset(index as isize) as *const core::ffi::c_void,
            (core::mem::size_of::<d3drm_animation_key>() as size_t)
                .wrapping_mul(((*keys).count as size_t).wrapping_sub(index as size_t)),
        );
    }
    (*(*keys).keys.offset(index as isize)).time = (*key).dvTime;

    let dwKeyType2 = (*key).dwKeyType;
    if dwKeyType2 == D3DRMANIMATION_POSITIONKEY {
        (*(*keys).keys.offset(index as isize)).u.position = (*key).__bindgen_anon_1.dvPositionKey;
    } else if dwKeyType2 == D3DRMANIMATION_SCALEKEY {
        (*(*keys).keys.offset(index as isize)).u.scale = (*key).__bindgen_anon_1.dvScaleKey;
    } else if dwKeyType2 == D3DRMANIMATION_ROTATEKEY {
        (*(*keys).keys.offset(index as isize)).u.rotate = (*key).__bindgen_anon_1.dqRotateKey;
    }

    (*keys).count = (*keys).count.wrapping_add(1);

    return D3DRM_OK;
}

unsafe extern "system" fn d3drm_animation2_AddRotateKey(iface: *mut IDirect3DRMAnimation2, time: D3DVALUE, q: *mut D3DRMQUATERNION) -> HRESULT {
    let mut key: D3DRMANIMATIONKEY = core::mem::zeroed();

    key.dwSize = core::mem::size_of::<D3DRMANIMATIONKEY>() as DWORD;
    key.dwKeyType = D3DRMANIMATION_ROTATEKEY;
    key.dvTime = time;
    key.dwID = 0;
    key.__bindgen_anon_1.dqRotateKey = *q;

    return d3drm_animation2_AddKey(iface, core::ptr::addr_of_mut!(key));
}

unsafe extern "system" fn d3drm_animation1_AddRotateKey(iface: *mut IDirect3DRMAnimation, time: D3DVALUE, q: *mut D3DRMQUATERNION) -> HRESULT {
    let animation: *mut d3drm_animation = impl_from_IDirect3DRMAnimation(iface);

    return d3drm_animation2_AddRotateKey(core::ptr::addr_of_mut!((*animation).IDirect3DRMAnimation2_iface), time, q);
}

unsafe extern "system" fn d3drm_animation2_AddPositionKey(
    iface: *mut IDirect3DRMAnimation2,
    time: D3DVALUE,
    x: D3DVALUE,
    y: D3DVALUE,
    z: D3DVALUE,
) -> HRESULT {
    let mut key: D3DRMANIMATIONKEY = core::mem::zeroed();
    WINE_TRACE!("iface %p, time %.8e, x %.8e, y %.8e, z %.8e.\n", iface, time as f64, x as f64, y as f64, z as f64);
    key.dwSize = core::mem::size_of::<D3DRMANIMATIONKEY>() as DWORD;
    key.dwKeyType = D3DRMANIMATION_POSITIONKEY as DWORD;
    key.dvTime = time;
    key.dwID = 0 as DWORD;
    key.__bindgen_anon_1.dvPositionKey.__bindgen_anon_1.x = x;
    key.__bindgen_anon_1.dvPositionKey.__bindgen_anon_2.y = y;
    key.__bindgen_anon_1.dvPositionKey.__bindgen_anon_3.z = z;

    return d3drm_animation2_AddKey(iface, &raw mut key);
}
unsafe extern "system" fn d3drm_animation1_AddPositionKey(iface: *mut IDirect3DRMAnimation, time: D3DVALUE, x: D3DVALUE, y: D3DVALUE, z: D3DVALUE) -> HRESULT {
    let mut animation: *mut d3drm_animation = impl_from_IDirect3DRMAnimation(iface);

    return d3drm_animation2_AddPositionKey(core::ptr::addr_of_mut!((*animation).IDirect3DRMAnimation2_iface), time, x, y, z);
}
unsafe extern "system" fn d3drm_animation2_AddScaleKey(
    mut iface: *mut IDirect3DRMAnimation2,
    mut time: D3DVALUE,
    mut x: D3DVALUE,
    mut y: D3DVALUE,
    mut z: D3DVALUE,
) -> HRESULT {
    let mut key: D3DRMANIMATIONKEY = core::mem::zeroed();
    WINE_TRACE!("iface %p, time %.8e, x %.8e, y %.8e, z %.8e.\n", iface, time as ::core::ffi::c_double, x as ::core::ffi::c_double, y as ::core::ffi::c_double, z as ::core::ffi::c_double);
    key.dwSize = ::core::mem::size_of::<D3DRMANIMATIONKEY>() as DWORD;
    key.dwKeyType = D3DRMANIMATION_SCALEKEY as DWORD;
    key.dvTime = time;
    key.dwID = 0 as DWORD;
    key.__bindgen_anon_1.dvScaleKey.__bindgen_anon_1.x = x;
    key.__bindgen_anon_1.dvScaleKey.__bindgen_anon_2.y = y;
    key.__bindgen_anon_1.dvScaleKey.__bindgen_anon_3.z = z;
    return d3drm_animation2_AddKey(iface, &raw mut key);
}
unsafe extern "system" fn d3drm_animation1_AddScaleKey(iface: *mut IDirect3DRMAnimation, time: D3DVALUE, x: D3DVALUE, y: D3DVALUE, z: D3DVALUE) -> HRESULT {
    let animation: *mut d3drm_animation = impl_from_IDirect3DRMAnimation(iface);

    return d3drm_animation2_AddScaleKey(core::ptr::addr_of_mut!((*animation).IDirect3DRMAnimation2_iface), time, x, y, z);
}

unsafe extern "C" fn d3drm_animation_delete_key(
    keys: *mut d3drm_animation_keys,
    key: *const d3drm_animation_key,
) {
    let mut index: SIZE_T = key.offset_from((*keys).keys) as ::core::ffi::c_longlong as SIZE_T;

    if index < (*keys).count.wrapping_sub(1) {
        memmove(
            (*keys).keys.offset(index as isize) as *mut ::core::ffi::c_void,
            (*keys).keys.offset(index.wrapping_add(1) as isize) as *const ::core::ffi::c_void,
            core::mem::size_of::<d3drm_animation_key>().wrapping_mul(
                ((*keys).count as usize)
                    .wrapping_sub(index as usize)
                    .wrapping_sub(1),
            ),
        );
    }
    (*keys).count = (*keys).count.wrapping_sub(1);
}

unsafe extern "system" fn d3drm_animation2_DeleteKey(iface: *mut IDirect3DRMAnimation2, time: D3DVALUE) -> HRESULT {
    let animation: *mut d3drm_animation = impl_from_IDirect3DRMAnimation2(iface);
    let mut key: *const d3drm_animation_key;

    key = d3drm_animation_get_range(core::ptr::addr_of_mut!((*animation).rotate), time, time, core::ptr::null_mut());
    if !key.is_null() {
        d3drm_animation_delete_key(core::ptr::addr_of_mut!((*animation).rotate), key);
    }

    key = d3drm_animation_get_range(core::ptr::addr_of_mut!((*animation).position), time, time, core::ptr::null_mut());
    if !key.is_null() {
        d3drm_animation_delete_key(core::ptr::addr_of_mut!((*animation).position), key);
    }

    key = d3drm_animation_get_range(core::ptr::addr_of_mut!((*animation).scale), time, time, core::ptr::null_mut());
    if !key.is_null() {
        d3drm_animation_delete_key(core::ptr::addr_of_mut!((*animation).scale), key);
    }

    return D3DRM_OK;
}

unsafe extern "system" fn d3drm_animation1_DeleteKey(iface: *mut IDirect3DRMAnimation, time: D3DVALUE) -> HRESULT {
    let animation: *mut d3drm_animation = impl_from_IDirect3DRMAnimation(iface);

    return d3drm_animation2_DeleteKey(core::ptr::addr_of_mut!((*animation).IDirect3DRMAnimation2_iface), time);
}

unsafe extern "system" fn d3drm_animation1_SetFrame(iface: *mut IDirect3DRMAnimation, frame: *mut IDirect3DRMFrame) -> HRESULT {
    let animation: *mut d3drm_animation = impl_from_IDirect3DRMAnimation(iface);
    let mut hr: HRESULT = D3DRM_OK;

    if !frame.is_null() {
        hr = IDirect3DRMFrame_QueryInterface(
            frame,
            core::ptr::addr_of!(IID_IDirect3DRMFrame3),
            core::ptr::addr_of_mut!((*animation).frame) as *mut *mut core::ffi::c_void,
        );
        if hr >= 0 {
            IDirect3DRMFrame3_Release((*animation).frame);
        }
    } else {
        (*animation).frame = core::ptr::null_mut();
    }

    return hr;
}
unsafe extern "system" fn d3drm_animation1_SetTime(
    iface: *mut IDirect3DRMAnimation,
    time: D3DVALUE,
) -> HRESULT {
    // FIXME("iface %p, time %.8e.\n", iface, time);
    E_NOTIMPL
}

unsafe extern "system" fn d3drm_animation2_GetOptions(iface: *mut IDirect3DRMAnimation2) -> D3DRMANIMATIONOPTIONS {
    let mut animation: *mut d3drm_animation = impl_from_IDirect3DRMAnimation2(iface);

    return (*animation).options;
}

unsafe extern "system" fn d3drm_animation1_GetOptions(iface: *mut IDirect3DRMAnimation) -> D3DRMANIMATIONOPTIONS {
    let animation: *mut d3drm_animation = impl_from_IDirect3DRMAnimation(iface);

    return d3drm_animation2_GetOptions(core::ptr::addr_of_mut!((*animation).IDirect3DRMAnimation2_iface));
}
unsafe extern "system" fn d3drm_animation2_SetFrame(iface: *mut IDirect3DRMAnimation2, frame: *mut IDirect3DRMFrame3) -> HRESULT {
    let animation: *mut d3drm_animation = impl_from_IDirect3DRMAnimation2(iface);

    (*animation).frame = frame;

    return D3DRM_OK;
}
unsafe extern "system" fn d3drm_animation2_SetTime(
    iface: *mut IDirect3DRMAnimation2,
    time: D3DVALUE,
) -> HRESULT {
    // FIXME("iface %p, time %.8e.\n", iface, time);
    E_NOTIMPL
}

unsafe extern "system" fn d3drm_animation2_GetFrame(
    iface: *mut IDirect3DRMAnimation2,
    frame: *mut *mut IDirect3DRMFrame3,
) -> HRESULT {
    let mut animation: *mut d3drm_animation = impl_from_IDirect3DRMAnimation2(iface);

    if frame.is_null() {
        return D3DRMERR_BADVALUE;
    }

    *frame = (*animation).frame;
    if !(*frame).is_null() {
        IDirect3DRMFrame3_AddRef(*frame);
    }

    return D3DRM_OK;
}
unsafe extern "system" fn d3drm_animation2_DeleteKeyByID(
    iface: *mut IDirect3DRMAnimation2,
    id: DWORD,
) -> HRESULT {
    // FIXME("iface %p, id %#lx.\n", iface, id);
    E_NOTIMPL
}
unsafe extern "system" fn d3drm_animation2_ModifyKey(
    iface: *mut IDirect3DRMAnimation2,
    key: *mut D3DRMANIMATIONKEY,
) -> HRESULT {
    // FIXME("iface %p, key %p.\n", iface, key);
    E_NOTIMPL
}

unsafe extern "system" fn d3drm_animation2_GetKeys(iface: *mut IDirect3DRMAnimation2, time_min: D3DVALUE, time_max: D3DVALUE, key_count: *mut DWORD, keys: *mut D3DRMANIMATIONKEY) -> HRESULT {
    let mut animation: *mut d3drm_animation = impl_from_IDirect3DRMAnimation2(iface);
    let mut key: *const d3drm_animation_key = core::ptr::null();
    let mut count: SIZE_T = 0;
    let mut i: SIZE_T = 0;
    let mut keys = keys;

    if key_count.is_null() {
        return D3DRMERR_BADVALUE;
    }

    *key_count = 0;

    key = d3drm_animation_get_range(&raw mut (*animation).rotate, time_min, time_max, &raw mut count);
    if !key.is_null() {
        if !keys.is_null() {
            i = 0;
            while i < count {
                (*keys.offset(i as isize)).dwSize = core::mem::size_of::<D3DRMANIMATIONKEY>() as DWORD;
                (*keys.offset(i as isize)).dwKeyType = D3DRMANIMATION_ROTATEKEY as DWORD;
                (*keys.offset(i as isize)).dvTime = (*key.offset(i as isize)).time;
                (*keys.offset(i as isize)).dwID = 0 as DWORD;
                (*keys.offset(i as isize)).__bindgen_anon_1.dqRotateKey = (*key.offset(i as isize)).u.rotate;
                i = i.wrapping_add(1);
            }
            keys = keys.offset(count as isize);
        }
        *key_count = (*key_count as SIZE_T).wrapping_add(count) as DWORD;
    }

    key = d3drm_animation_get_range(&raw mut (*animation).position, time_min, time_max, &raw mut count);
    if !key.is_null() {
        if !keys.is_null() {
            i = 0;
            while i < count {
                (*keys.offset(i as isize)).dwSize = core::mem::size_of::<D3DRMANIMATIONKEY>() as DWORD;
                (*keys.offset(i as isize)).dwKeyType = D3DRMANIMATION_POSITIONKEY as DWORD;
                (*keys.offset(i as isize)).dvTime = (*key.offset(i as isize)).time;
                (*keys.offset(i as isize)).dwID = 0 as DWORD;
                (*keys.offset(i as isize)).__bindgen_anon_1.dvPositionKey = (*key.offset(i as isize)).u.position;
                i = i.wrapping_add(1);
            }
            keys = keys.offset(count as isize);
        }
        *key_count = (*key_count as SIZE_T).wrapping_add(count) as DWORD;
    }

    key = d3drm_animation_get_range(&raw mut (*animation).scale, time_min, time_max, &raw mut count);
    if !key.is_null() {
        if !keys.is_null() {
            i = 0;
            while !keys.is_null() && i < count {
                (*keys.offset(i as isize)).dwSize = core::mem::size_of::<D3DRMANIMATIONKEY>() as DWORD;
                (*keys.offset(i as isize)).dwKeyType = D3DRMANIMATION_SCALEKEY as DWORD;
                (*keys.offset(i as isize)).dvTime = (*key.offset(i as isize)).time;
                (*keys.offset(i as isize)).dwID = 0 as DWORD;
                (*keys.offset(i as isize)).__bindgen_anon_1.dvScaleKey = (*key.offset(i as isize)).u.scale;
                i = i.wrapping_add(1);
            }
            keys = keys.offset(count as isize);
        }
        *key_count = (*key_count as SIZE_T).wrapping_add(count) as DWORD;
    }

    return if *key_count != 0 {
        D3DRM_OK
    } else {
        D3DRMERR_NOSUCHKEY
    };
}
#[no_mangle]
pub unsafe extern "C" fn d3drm_animation_create(animation: *mut *mut d3drm_animation, d3drm: *mut IDirect3DRM) -> HRESULT {
    static mut classname: [core::ffi::c_char; 10] = [
        b'A' as core::ffi::c_char,
        b'n' as core::ffi::c_char,
        b'i' as core::ffi::c_char,
        b'm' as core::ffi::c_char,
        b'a' as core::ffi::c_char,
        b't' as core::ffi::c_char,
        b'i' as core::ffi::c_char,
        b'o' as core::ffi::c_char,
        b'n' as core::ffi::c_char,
        b'\0' as core::ffi::c_char,
    ];
    let mut object: *mut d3drm_animation = core::ptr::null_mut();
    let mut hr: HRESULT = D3DRM_OK;

    object = calloc(
        1 as size_t,
        core::mem::size_of::<d3drm_animation>() as size_t,
    ) as *mut d3drm_animation;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).IDirect3DRMAnimation_iface.lpVtbl =
        core::ptr::addr_of!(d3drm_animation1_vtbl) as *const IDirect3DRMAnimationVtbl;
    (*object).IDirect3DRMAnimation2_iface.lpVtbl =
        core::ptr::addr_of!(d3drm_animation2_vtbl) as *const IDirect3DRMAnimation2Vtbl;
    (*object).d3drm = d3drm;
    (*object).ref_ = 1 as LONG;
    (*object).options = (D3DRMANIMATION_CLOSED | D3DRMANIMATION_LINEARPOSITION) as D3DRMANIMATIONOPTIONS;

    d3drm_object_init(
        core::ptr::addr_of_mut!((*object).obj),
        core::ptr::addr_of!(classname) as *const core::ffi::c_char,
    );

    IDirect3DRM_AddRef((*object).d3drm);

    *animation = object;

    return hr;
}

// COM vtable tables — generated from frame.c by vtbl_gen.py
/// frame.c:247 `static const IDirect3DRMFrameArrayVtbl d3drm_frame_array_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3drm_frame_array_vtbl: IDirect3DRMFrameArrayVtbl = IDirect3DRMFrameArrayVtbl {
    QueryInterface: Some(d3drm_frame_array_QueryInterface),
    AddRef: Some(d3drm_frame_array_AddRef),
    Release: Some(d3drm_frame_array_Release),
    GetSize: Some(d3drm_frame_array_GetSize),
    GetElement: Some(d3drm_frame_array_GetElement),
};

/// frame.c:365 `static const IDirect3DRMVisualArrayVtbl d3drm_visual_array_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3drm_visual_array_vtbl: IDirect3DRMVisualArrayVtbl = IDirect3DRMVisualArrayVtbl {
    QueryInterface: Some(d3drm_visual_array_QueryInterface),
    AddRef: Some(d3drm_visual_array_AddRef),
    Release: Some(d3drm_visual_array_Release),
    GetSize: Some(d3drm_visual_array_GetSize),
    GetElement: Some(d3drm_visual_array_GetElement),
};

/// frame.c:484 `static const IDirect3DRMLightArrayVtbl d3drm_light_array_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3drm_light_array_vtbl: IDirect3DRMLightArrayVtbl = IDirect3DRMLightArrayVtbl {
    QueryInterface: Some(d3drm_light_array_QueryInterface),
    AddRef: Some(d3drm_light_array_AddRef),
    Release: Some(d3drm_light_array_Release),
    GetSize: Some(d3drm_light_array_GetSize),
    GetElement: Some(d3drm_light_array_GetElement),
};

/// frame.c:2865 `static const IDirect3DRMFrame3Vtbl d3drm_frame3_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3drm_frame3_vtbl: IDirect3DRMFrame3Vtbl = IDirect3DRMFrame3Vtbl {
    QueryInterface: Some(d3drm_frame3_QueryInterface),
    AddRef: Some(d3drm_frame3_AddRef),
    Release: Some(d3drm_frame3_Release),
    Clone: Some(d3drm_frame3_Clone),
    AddDestroyCallback: Some(d3drm_frame3_AddDestroyCallback),
    DeleteDestroyCallback: Some(d3drm_frame3_DeleteDestroyCallback),
    SetAppData: Some(d3drm_frame3_SetAppData),
    GetAppData: Some(d3drm_frame3_GetAppData),
    SetName: Some(d3drm_frame3_SetName),
    GetName: Some(d3drm_frame3_GetName),
    GetClassName: Some(d3drm_frame3_GetClassName),
    AddChild: Some(d3drm_frame3_AddChild),
    AddLight: Some(d3drm_frame3_AddLight),
    AddMoveCallback: Some(d3drm_frame3_AddMoveCallback),
    AddTransform: Some(d3drm_frame3_AddTransform),
    AddTranslation: Some(d3drm_frame3_AddTranslation),
    AddScale: Some(d3drm_frame3_AddScale),
    AddRotation: Some(d3drm_frame3_AddRotation),
    AddVisual: Some(d3drm_frame3_AddVisual),
    GetChildren: Some(d3drm_frame3_GetChildren),
    GetColor: Some(d3drm_frame3_GetColor),
    GetLights: Some(d3drm_frame3_GetLights),
    GetMaterialMode: Some(d3drm_frame3_GetMaterialMode),
    GetParent: Some(d3drm_frame3_GetParent),
    GetPosition: Some(d3drm_frame3_GetPosition),
    GetRotation: Some(d3drm_frame3_GetRotation),
    GetScene: Some(d3drm_frame3_GetScene),
    GetSortMode: Some(d3drm_frame3_GetSortMode),
    GetTexture: Some(d3drm_frame3_GetTexture),
    GetTransform: Some(d3drm_frame3_GetTransform),
    GetVelocity: Some(d3drm_frame3_GetVelocity),
    GetOrientation: Some(d3drm_frame3_GetOrientation),
    GetVisuals: Some(d3drm_frame3_GetVisuals),
    InverseTransform: Some(d3drm_frame3_InverseTransform),
    Load: Some(d3drm_frame3_Load),
    LookAt: Some(d3drm_frame3_LookAt),
    Move: Some(d3drm_frame3_Move),
    DeleteChild: Some(d3drm_frame3_DeleteChild),
    DeleteLight: Some(d3drm_frame3_DeleteLight),
    DeleteMoveCallback: Some(d3drm_frame3_DeleteMoveCallback),
    DeleteVisual: Some(d3drm_frame3_DeleteVisual),
    GetSceneBackground: Some(d3drm_frame3_GetSceneBackground),
    GetSceneBackgroundDepth: Some(d3drm_frame3_GetSceneBackgroundDepth),
    GetSceneFogColor: Some(d3drm_frame3_GetSceneFogColor),
    GetSceneFogEnable: Some(d3drm_frame3_GetSceneFogEnable),
    GetSceneFogMode: Some(d3drm_frame3_GetSceneFogMode),
    GetSceneFogParams: Some(d3drm_frame3_GetSceneFogParams),
    SetSceneBackground: Some(d3drm_frame3_SetSceneBackground),
    SetSceneBackgroundRGB: Some(d3drm_frame3_SetSceneBackgroundRGB),
    SetSceneBackgroundDepth: Some(d3drm_frame3_SetSceneBackgroundDepth),
    SetSceneBackgroundImage: Some(d3drm_frame3_SetSceneBackgroundImage),
    SetSceneFogEnable: Some(d3drm_frame3_SetSceneFogEnable),
    SetSceneFogColor: Some(d3drm_frame3_SetSceneFogColor),
    SetSceneFogMode: Some(d3drm_frame3_SetSceneFogMode),
    SetSceneFogParams: Some(d3drm_frame3_SetSceneFogParams),
    SetColor: Some(d3drm_frame3_SetColor),
    SetColorRGB: Some(d3drm_frame3_SetColorRGB),
    GetZbufferMode: Some(d3drm_frame3_GetZbufferMode),
    SetMaterialMode: Some(d3drm_frame3_SetMaterialMode),
    SetOrientation: Some(d3drm_frame3_SetOrientation),
    SetPosition: Some(d3drm_frame3_SetPosition),
    SetRotation: Some(d3drm_frame3_SetRotation),
    SetSortMode: Some(d3drm_frame3_SetSortMode),
    SetTexture: Some(d3drm_frame3_SetTexture),
    SetVelocity: Some(d3drm_frame3_SetVelocity),
    SetZbufferMode: Some(d3drm_frame3_SetZbufferMode),
    Transform: Some(d3drm_frame3_Transform),
    GetBox: Some(d3drm_frame3_GetBox),
    GetBoxEnable: Some(d3drm_frame3_GetBoxEnable),
    GetAxes: Some(d3drm_frame3_GetAxes),
    GetMaterial: Some(d3drm_frame3_GetMaterial),
    GetInheritAxes: Some(d3drm_frame3_GetInheritAxes),
    GetHierarchyBox: Some(d3drm_frame3_GetHierarchyBox),
    SetBox: Some(d3drm_frame3_SetBox),
    SetBoxEnable: Some(d3drm_frame3_SetBoxEnable),
    SetAxes: Some(d3drm_frame3_SetAxes),
    SetInheritAxes: Some(d3drm_frame3_SetInheritAxes),
    SetMaterial: Some(d3drm_frame3_SetMaterial),
    SetQuaternion: Some(d3drm_frame3_SetQuaternion),
    RayPick: Some(d3drm_frame3_RayPick),
    Save: Some(d3drm_frame3_Save),
    TransformVectors: Some(d3drm_frame3_TransformVectors),
    InverseTransformVectors: Some(d3drm_frame3_InverseTransformVectors),
    SetTraversalOptions: Some(d3drm_frame3_SetTraversalOptions),
    GetTraversalOptions: Some(d3drm_frame3_GetTraversalOptions),
    SetSceneFogMethod: Some(d3drm_frame3_SetSceneFogMethod),
    GetSceneFogMethod: Some(d3drm_frame3_GetSceneFogMethod),
    SetMaterialOverride: Some(d3drm_frame3_SetMaterialOverride),
    GetMaterialOverride: Some(d3drm_frame3_GetMaterialOverride),
};

/// frame.c:2958 `static const IDirect3DRMFrame2Vtbl d3drm_frame2_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3drm_frame2_vtbl: IDirect3DRMFrame2Vtbl = IDirect3DRMFrame2Vtbl {
    QueryInterface: Some(d3drm_frame2_QueryInterface),
    AddRef: Some(d3drm_frame2_AddRef),
    Release: Some(d3drm_frame2_Release),
    Clone: Some(d3drm_frame2_Clone),
    AddDestroyCallback: Some(d3drm_frame2_AddDestroyCallback),
    DeleteDestroyCallback: Some(d3drm_frame2_DeleteDestroyCallback),
    SetAppData: Some(d3drm_frame2_SetAppData),
    GetAppData: Some(d3drm_frame2_GetAppData),
    SetName: Some(d3drm_frame2_SetName),
    GetName: Some(d3drm_frame2_GetName),
    GetClassName: Some(d3drm_frame2_GetClassName),
    AddChild: Some(d3drm_frame2_AddChild),
    AddLight: Some(d3drm_frame2_AddLight),
    AddMoveCallback: Some(d3drm_frame2_AddMoveCallback),
    AddTransform: Some(d3drm_frame2_AddTransform),
    AddTranslation: Some(d3drm_frame2_AddTranslation),
    AddScale: Some(d3drm_frame2_AddScale),
    AddRotation: Some(d3drm_frame2_AddRotation),
    AddVisual: Some(d3drm_frame2_AddVisual),
    GetChildren: Some(d3drm_frame2_GetChildren),
    GetColor: Some(d3drm_frame2_GetColor),
    GetLights: Some(d3drm_frame2_GetLights),
    GetMaterialMode: Some(d3drm_frame2_GetMaterialMode),
    GetParent: Some(d3drm_frame2_GetParent),
    GetPosition: Some(d3drm_frame2_GetPosition),
    GetRotation: Some(d3drm_frame2_GetRotation),
    GetScene: Some(d3drm_frame2_GetScene),
    GetSortMode: Some(d3drm_frame2_GetSortMode),
    GetTexture: Some(d3drm_frame2_GetTexture),
    GetTransform: Some(d3drm_frame2_GetTransform),
    GetVelocity: Some(d3drm_frame2_GetVelocity),
    GetOrientation: Some(d3drm_frame2_GetOrientation),
    GetVisuals: Some(d3drm_frame2_GetVisuals),
    GetTextureTopology: Some(d3drm_frame2_GetTextureTopology),
    InverseTransform: Some(d3drm_frame2_InverseTransform),
    Load: Some(d3drm_frame2_Load),
    LookAt: Some(d3drm_frame2_LookAt),
    Move: Some(d3drm_frame2_Move),
    DeleteChild: Some(d3drm_frame2_DeleteChild),
    DeleteLight: Some(d3drm_frame2_DeleteLight),
    DeleteMoveCallback: Some(d3drm_frame2_DeleteMoveCallback),
    DeleteVisual: Some(d3drm_frame2_DeleteVisual),
    GetSceneBackground: Some(d3drm_frame2_GetSceneBackground),
    GetSceneBackgroundDepth: Some(d3drm_frame2_GetSceneBackgroundDepth),
    GetSceneFogColor: Some(d3drm_frame2_GetSceneFogColor),
    GetSceneFogEnable: Some(d3drm_frame2_GetSceneFogEnable),
    GetSceneFogMode: Some(d3drm_frame2_GetSceneFogMode),
    GetSceneFogParams: Some(d3drm_frame2_GetSceneFogParams),
    SetSceneBackground: Some(d3drm_frame2_SetSceneBackground),
    SetSceneBackgroundRGB: Some(d3drm_frame2_SetSceneBackgroundRGB),
    SetSceneBackgroundDepth: Some(d3drm_frame2_SetSceneBackgroundDepth),
    SetSceneBackgroundImage: Some(d3drm_frame2_SetSceneBackgroundImage),
    SetSceneFogEnable: Some(d3drm_frame2_SetSceneFogEnable),
    SetSceneFogColor: Some(d3drm_frame2_SetSceneFogColor),
    SetSceneFogMode: Some(d3drm_frame2_SetSceneFogMode),
    SetSceneFogParams: Some(d3drm_frame2_SetSceneFogParams),
    SetColor: Some(d3drm_frame2_SetColor),
    SetColorRGB: Some(d3drm_frame2_SetColorRGB),
    GetZbufferMode: Some(d3drm_frame2_GetZbufferMode),
    SetMaterialMode: Some(d3drm_frame2_SetMaterialMode),
    SetOrientation: Some(d3drm_frame2_SetOrientation),
    SetPosition: Some(d3drm_frame2_SetPosition),
    SetRotation: Some(d3drm_frame2_SetRotation),
    SetSortMode: Some(d3drm_frame2_SetSortMode),
    SetTexture: Some(d3drm_frame2_SetTexture),
    SetTextureTopology: Some(d3drm_frame2_SetTextureTopology),
    SetVelocity: Some(d3drm_frame2_SetVelocity),
    SetZbufferMode: Some(d3drm_frame2_SetZbufferMode),
    Transform: Some(d3drm_frame2_Transform),
    AddMoveCallback2: Some(d3drm_frame2_AddMoveCallback2),
    GetBox: Some(d3drm_frame2_GetBox),
    GetBoxEnable: Some(d3drm_frame2_GetBoxEnable),
    GetAxes: Some(d3drm_frame2_GetAxes),
    GetMaterial: Some(d3drm_frame2_GetMaterial),
    GetInheritAxes: Some(d3drm_frame2_GetInheritAxes),
    GetHierarchyBox: Some(d3drm_frame2_GetHierarchyBox),
    SetBox: None,
    SetBoxEnable: None,
    SetAxes: None,
    SetInheritAxes: None,
    SetMaterial: None,
    SetQuaternion: None,
    RayPick: None,
    Save: None,
};

/// frame.c:3038 `static const IDirect3DRMFrameVtbl d3drm_frame1_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3drm_frame1_vtbl: IDirect3DRMFrameVtbl = IDirect3DRMFrameVtbl {
    QueryInterface: Some(d3drm_frame1_QueryInterface),
    AddRef: Some(d3drm_frame1_AddRef),
    Release: Some(d3drm_frame1_Release),
    Clone: Some(d3drm_frame1_Clone),
    AddDestroyCallback: Some(d3drm_frame1_AddDestroyCallback),
    DeleteDestroyCallback: Some(d3drm_frame1_DeleteDestroyCallback),
    SetAppData: Some(d3drm_frame1_SetAppData),
    GetAppData: Some(d3drm_frame1_GetAppData),
    SetName: Some(d3drm_frame1_SetName),
    GetName: Some(d3drm_frame1_GetName),
    GetClassName: Some(d3drm_frame1_GetClassName),
    AddChild: Some(d3drm_frame1_AddChild),
    AddLight: Some(d3drm_frame1_AddLight),
    AddMoveCallback: Some(d3drm_frame1_AddMoveCallback),
    AddTransform: Some(d3drm_frame1_AddTransform),
    AddTranslation: Some(d3drm_frame1_AddTranslation),
    AddScale: Some(d3drm_frame1_AddScale),
    AddRotation: Some(d3drm_frame1_AddRotation),
    AddVisual: Some(d3drm_frame1_AddVisual),
    GetChildren: Some(d3drm_frame1_GetChildren),
    GetColor: Some(d3drm_frame1_GetColor),
    GetLights: Some(d3drm_frame1_GetLights),
    GetMaterialMode: Some(d3drm_frame1_GetMaterialMode),
    GetParent: Some(d3drm_frame1_GetParent),
    GetPosition: Some(d3drm_frame1_GetPosition),
    GetRotation: Some(d3drm_frame1_GetRotation),
    GetScene: Some(d3drm_frame1_GetScene),
    GetSortMode: Some(d3drm_frame1_GetSortMode),
    GetTexture: Some(d3drm_frame1_GetTexture),
    GetTransform: Some(d3drm_frame1_GetTransform),
    GetVelocity: Some(d3drm_frame1_GetVelocity),
    GetOrientation: Some(d3drm_frame1_GetOrientation),
    GetVisuals: Some(d3drm_frame1_GetVisuals),
    GetTextureTopology: Some(d3drm_frame1_GetTextureTopology),
    InverseTransform: Some(d3drm_frame1_InverseTransform),
    Load: Some(d3drm_frame1_Load),
    LookAt: Some(d3drm_frame1_LookAt),
    Move: Some(d3drm_frame1_Move),
    DeleteChild: Some(d3drm_frame1_DeleteChild),
    DeleteLight: Some(d3drm_frame1_DeleteLight),
    DeleteMoveCallback: Some(d3drm_frame1_DeleteMoveCallback),
    DeleteVisual: Some(d3drm_frame1_DeleteVisual),
    GetSceneBackground: Some(d3drm_frame1_GetSceneBackground),
    GetSceneBackgroundDepth: Some(d3drm_frame1_GetSceneBackgroundDepth),
    GetSceneFogColor: Some(d3drm_frame1_GetSceneFogColor),
    GetSceneFogEnable: Some(d3drm_frame1_GetSceneFogEnable),
    GetSceneFogMode: Some(d3drm_frame1_GetSceneFogMode),
    GetSceneFogParams: Some(d3drm_frame1_GetSceneFogParams),
    SetSceneBackground: Some(d3drm_frame1_SetSceneBackground),
    SetSceneBackgroundRGB: Some(d3drm_frame1_SetSceneBackgroundRGB),
    SetSceneBackgroundDepth: Some(d3drm_frame1_SetSceneBackgroundDepth),
    SetSceneBackgroundImage: Some(d3drm_frame1_SetSceneBackgroundImage),
    SetSceneFogEnable: Some(d3drm_frame1_SetSceneFogEnable),
    SetSceneFogColor: Some(d3drm_frame1_SetSceneFogColor),
    SetSceneFogMode: Some(d3drm_frame1_SetSceneFogMode),
    SetSceneFogParams: Some(d3drm_frame1_SetSceneFogParams),
    SetColor: Some(d3drm_frame1_SetColor),
    SetColorRGB: Some(d3drm_frame1_SetColorRGB),
    GetZbufferMode: Some(d3drm_frame1_GetZbufferMode),
    SetMaterialMode: Some(d3drm_frame1_SetMaterialMode),
    SetOrientation: Some(d3drm_frame1_SetOrientation),
    SetPosition: Some(d3drm_frame1_SetPosition),
    SetRotation: Some(d3drm_frame1_SetRotation),
    SetSortMode: Some(d3drm_frame1_SetSortMode),
    SetTexture: Some(d3drm_frame1_SetTexture),
    SetTextureTopology: Some(d3drm_frame1_SetTextureTopology),
    SetVelocity: Some(d3drm_frame1_SetVelocity),
    SetZbufferMode: Some(d3drm_frame1_SetZbufferMode),
    Transform: Some(d3drm_frame1_Transform),
};

/// frame.c:3830 `static const IDirect3DRMAnimationVtbl d3drm_animation1_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3drm_animation1_vtbl: IDirect3DRMAnimationVtbl = IDirect3DRMAnimationVtbl {
    QueryInterface: Some(d3drm_animation1_QueryInterface),
    AddRef: Some(d3drm_animation1_AddRef),
    Release: Some(d3drm_animation1_Release),
    Clone: Some(d3drm_animation1_Clone),
    AddDestroyCallback: Some(d3drm_animation1_AddDestroyCallback),
    DeleteDestroyCallback: Some(d3drm_animation1_DeleteDestroyCallback),
    SetAppData: Some(d3drm_animation1_SetAppData),
    GetAppData: Some(d3drm_animation1_GetAppData),
    SetName: Some(d3drm_animation1_SetName),
    GetName: Some(d3drm_animation1_GetName),
    GetClassName: Some(d3drm_animation1_GetClassName),
    SetOptions: Some(d3drm_animation1_SetOptions),
    AddRotateKey: Some(d3drm_animation1_AddRotateKey),
    AddPositionKey: Some(d3drm_animation1_AddPositionKey),
    AddScaleKey: Some(d3drm_animation1_AddScaleKey),
    DeleteKey: Some(d3drm_animation1_DeleteKey),
    SetFrame: Some(d3drm_animation1_SetFrame),
    SetTime: Some(d3drm_animation1_SetTime),
    GetOptions: Some(d3drm_animation1_GetOptions),
};

/// frame.c:3853 `static const IDirect3DRMAnimation2Vtbl d3drm_animation2_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3drm_animation2_vtbl: IDirect3DRMAnimation2Vtbl = IDirect3DRMAnimation2Vtbl {
    QueryInterface: Some(d3drm_animation2_QueryInterface),
    AddRef: Some(d3drm_animation2_AddRef),
    Release: Some(d3drm_animation2_Release),
    Clone: Some(d3drm_animation2_Clone),
    AddDestroyCallback: Some(d3drm_animation2_AddDestroyCallback),
    DeleteDestroyCallback: Some(d3drm_animation2_DeleteDestroyCallback),
    SetAppData: Some(d3drm_animation2_SetAppData),
    GetAppData: Some(d3drm_animation2_GetAppData),
    SetName: Some(d3drm_animation2_SetName),
    GetName: Some(d3drm_animation2_GetName),
    GetClassName: Some(d3drm_animation2_GetClassName),
    SetOptions: Some(d3drm_animation2_SetOptions),
    AddRotateKey: Some(d3drm_animation2_AddRotateKey),
    AddPositionKey: Some(d3drm_animation2_AddPositionKey),
    AddScaleKey: Some(d3drm_animation2_AddScaleKey),
    DeleteKey: Some(d3drm_animation2_DeleteKey),
    SetFrame: Some(d3drm_animation2_SetFrame),
    SetTime: Some(d3drm_animation2_SetTime),
    GetOptions: Some(d3drm_animation2_GetOptions),
    GetFrame: Some(d3drm_animation2_GetFrame),
    DeleteKeyByID: Some(d3drm_animation2_DeleteKeyByID),
    AddKey: Some(d3drm_animation2_AddKey),
    ModifyKey: Some(d3drm_animation2_ModifyKey),
    GetKeys: Some(d3drm_animation2_GetKeys),
};
