use crate::prelude::*;
use core::ffi::c_void;

#[no_mangle]
pub unsafe extern "system" fn D3DRMCreateColorRGB(red: D3DVALUE, green: D3DVALUE, blue: D3DVALUE) -> D3DCOLOR {
    return D3DRMCreateColorRGBA(red, green, blue, 1.0f32);
}

#[no_mangle]
pub unsafe extern "system" fn D3DRMCreateColorRGBA(red: D3DVALUE, green: D3DVALUE, blue: D3DVALUE, alpha: D3DVALUE) -> D3DCOLOR {
    let mut color: D3DCOLOR = 0;

    d3drm_set_color(core::ptr::addr_of_mut!(color), red, green, blue, alpha);

    return color;
}

#[no_mangle]
pub unsafe extern "system" fn D3DRMColorGetAlpha(color: D3DCOLOR) -> D3DVALUE {
    return (RGBA_GETALPHA!(color) as f64 / 255.0) as D3DVALUE;
}

#[no_mangle]
pub unsafe extern "system" fn D3DRMColorGetBlue(color: D3DCOLOR) -> D3DVALUE {
    return (RGBA_GETBLUE!(color) as f64 / 255.0f64) as D3DVALUE;
}

#[no_mangle]
pub unsafe extern "system" fn D3DRMColorGetGreen(color: D3DCOLOR) -> D3DVALUE {
    return (RGBA_GETGREEN!(color) as f64 / 255.0) as D3DVALUE;
}

#[no_mangle]
pub unsafe extern "system" fn D3DRMColorGetRed(color: D3DCOLOR) -> D3DVALUE {
    return (RGBA_GETRED!(color) as f64 / 255.0) as D3DVALUE;
}

#[no_mangle]
pub unsafe extern "system" fn D3DRMQuaternionMultiply(
    q: *mut D3DRMQUATERNION,
    a: *mut D3DRMQUATERNION,
    b: *mut D3DRMQUATERNION,
) -> *mut D3DRMQUATERNION {
    let mut temp: D3DRMQUATERNION = core::mem::zeroed();
    let mut cross_product: D3DVECTOR = core::mem::zeroed();

    D3DRMVectorCrossProduct(
        core::ptr::addr_of_mut!(cross_product),
        core::ptr::addr_of_mut!((*a).v),
        core::ptr::addr_of_mut!((*b).v),
    );
    temp.s = (*a).s * (*b).s
        - D3DRMVectorDotProduct(
            core::ptr::addr_of_mut!((*a).v),
            core::ptr::addr_of_mut!((*b).v),
        );
    temp.v.__bindgen_anon_1.x = (*a).s * (*b).v.__bindgen_anon_1.x + (*b).s * (*a).v.__bindgen_anon_1.x + cross_product.__bindgen_anon_1.x;
    temp.v.__bindgen_anon_2.y = (*a).s * (*b).v.__bindgen_anon_2.y + (*b).s * (*a).v.__bindgen_anon_2.y + cross_product.__bindgen_anon_2.y;
    temp.v.__bindgen_anon_3.z = (*a).s * (*b).v.__bindgen_anon_3.z + (*b).s * (*a).v.__bindgen_anon_3.z + cross_product.__bindgen_anon_3.z;

    *q = temp;
    return q;
}

#[no_mangle]
pub unsafe extern "system" fn D3DRMMatrixFromQuaternion(m: *mut [D3DVALUE; 4], q: *mut D3DRMQUATERNION) {
    let mut w: D3DVALUE = 0.0;
    let mut x: D3DVALUE = 0.0;
    let mut y: D3DVALUE = 0.0;
    let mut z: D3DVALUE = 0.0;
    w = (*q).s;
    x = (*q).v.__bindgen_anon_1.x;
    y = (*q).v.__bindgen_anon_2.y;
    z = (*q).v.__bindgen_anon_3.z;
    (*m.offset(0 as isize))[0 as usize] = (1.0f64 - 2.0f64 * (y * y + z * z) as f64) as D3DVALUE;
    (*m.offset(1 as isize))[1 as usize] = (1.0f64 - 2.0f64 * (x * x + z * z) as f64) as D3DVALUE;
    (*m.offset(2 as isize))[2 as usize] = (1.0f64 - 2.0f64 * (x * x + y * y) as f64) as D3DVALUE;
    (*m.offset(1 as isize))[0 as usize] = (2.0f64 * (x * y + z * w) as f64) as D3DVALUE;
    (*m.offset(0 as isize))[1 as usize] = (2.0f64 * (x * y - z * w) as f64) as D3DVALUE;
    (*m.offset(2 as isize))[0 as usize] = (2.0f64 * (x * z - y * w) as f64) as D3DVALUE;
    (*m.offset(0 as isize))[2 as usize] = (2.0f64 * (x * z + y * w) as f64) as D3DVALUE;
    (*m.offset(2 as isize))[1 as usize] = (2.0f64 * (y * z + x * w) as f64) as D3DVALUE;
    (*m.offset(1 as isize))[2 as usize] = (2.0f64 * (y * z - x * w) as f64) as D3DVALUE;
    (*m.offset(3 as isize))[0 as usize] = 0.0f32;
    (*m.offset(3 as isize))[1 as usize] = 0.0f32;
    (*m.offset(3 as isize))[2 as usize] = 0.0f32;
    (*m.offset(0 as isize))[3 as usize] = 0.0f32;
    (*m.offset(1 as isize))[3 as usize] = 0.0f32;
    (*m.offset(2 as isize))[3 as usize] = 0.0f32;
    (*m.offset(3 as isize))[3 as usize] = 1.0f32;
}
#[no_mangle]
pub unsafe extern "system" fn D3DRMQuaternionFromRotation(q: *mut D3DRMQUATERNION, v: *mut D3DVECTOR, theta: D3DVALUE) -> *mut D3DRMQUATERNION {
    (*q).s = cos(theta as f64 / 2.0) as D3DVALUE;
    D3DRMVectorScale(core::ptr::addr_of_mut!((*q).v), D3DRMVectorNormalize(v), sin(theta as f64 / 2.0) as D3DVALUE);
    return q;
}

#[no_mangle]
pub unsafe extern "system" fn D3DRMQuaternionSlerp(
    q: *mut D3DRMQUATERNION,
    a: *mut D3DRMQUATERNION,
    b: *mut D3DRMQUATERNION,
    alpha: D3DVALUE,
) -> *mut D3DRMQUATERNION {
    let mut dot: D3DVALUE;
    let mut epsilon: D3DVALUE;
    let mut temp: D3DVALUE;
    let mut theta: D3DVALUE;
    let mut u: D3DVALUE;
    let mut v1: D3DVECTOR = core::mem::zeroed();
    let mut v2: D3DVECTOR = core::mem::zeroed();

    dot = (*a).s * (*b).s + D3DRMVectorDotProduct(core::ptr::addr_of_mut!((*a).v), core::ptr::addr_of_mut!((*b).v));
    epsilon = 1.0f32 as D3DVALUE;
    temp = 1.0f32 - alpha;
    u = alpha;
    if (dot as ::core::ffi::c_double) < 0.0f64 {
        epsilon = -1.0f64 as D3DVALUE;
        dot = -dot;
    }
    if 1.0f32 - dot > 0.001f32 {
        theta = acos(dot as ::core::ffi::c_double) as D3DVALUE;
        temp = (sin((theta * temp) as ::core::ffi::c_double)
            / sin(theta as ::core::ffi::c_double)) as D3DVALUE;
        u = (sin((theta * alpha) as ::core::ffi::c_double)
            / sin(theta as ::core::ffi::c_double)) as D3DVALUE;
    }
    (*q).s = temp * (*a).s + epsilon * u * (*b).s;
    D3DRMVectorScale(core::ptr::addr_of_mut!(v1), core::ptr::addr_of_mut!((*a).v), temp);
    D3DRMVectorScale(core::ptr::addr_of_mut!(v2), core::ptr::addr_of_mut!((*b).v), epsilon * u);
    D3DRMVectorAdd(core::ptr::addr_of_mut!((*q).v), core::ptr::addr_of_mut!(v1), core::ptr::addr_of_mut!(v2));
    return q;
}

#[no_mangle]
pub unsafe extern "system" fn D3DRMVectorAdd(d: *mut D3DVECTOR, s1: *mut D3DVECTOR, s2: *mut D3DVECTOR) -> *mut D3DVECTOR {
    let mut temp: D3DVECTOR = core::mem::zeroed();
    temp.__bindgen_anon_1.x = (*s1).__bindgen_anon_1.x + (*s2).__bindgen_anon_1.x;
    temp.__bindgen_anon_2.y = (*s1).__bindgen_anon_2.y + (*s2).__bindgen_anon_2.y;
    temp.__bindgen_anon_3.z = (*s1).__bindgen_anon_3.z + (*s2).__bindgen_anon_3.z;

    *d = temp;
    return d;
}

#[no_mangle]
pub unsafe extern "system" fn D3DRMVectorSubtract(
    d: *mut D3DVECTOR,
    s1: *mut D3DVECTOR,
    s2: *mut D3DVECTOR,
) -> *mut D3DVECTOR {
    let mut temp: D3DVECTOR = core::mem::zeroed();
    temp.__bindgen_anon_1.x = (*s1).__bindgen_anon_1.x - (*s2).__bindgen_anon_1.x;
    temp.__bindgen_anon_2.y = (*s1).__bindgen_anon_2.y - (*s2).__bindgen_anon_2.y;
    temp.__bindgen_anon_3.z = (*s1).__bindgen_anon_3.z - (*s2).__bindgen_anon_3.z;

    *d = temp;
    return d;
}

#[no_mangle]
pub unsafe extern "system" fn D3DRMVectorCrossProduct(d: *mut D3DVECTOR, s1: *mut D3DVECTOR, s2: *mut D3DVECTOR) -> *mut D3DVECTOR {
    let mut temp: D3DVECTOR = core::mem::zeroed();

    temp.__bindgen_anon_1.x = (*s1).__bindgen_anon_2.y * (*s2).__bindgen_anon_3.z - (*s1).__bindgen_anon_3.z * (*s2).__bindgen_anon_2.y;
    temp.__bindgen_anon_2.y = (*s1).__bindgen_anon_3.z * (*s2).__bindgen_anon_1.x - (*s1).__bindgen_anon_1.x * (*s2).__bindgen_anon_3.z;
    temp.__bindgen_anon_3.z = (*s1).__bindgen_anon_1.x * (*s2).__bindgen_anon_2.y - (*s1).__bindgen_anon_2.y * (*s2).__bindgen_anon_1.x;

    *d = temp;
    return d;
}

#[no_mangle]
pub unsafe extern "system" fn D3DRMVectorDotProduct(s1: *mut D3DVECTOR, s2: *mut D3DVECTOR) -> D3DVALUE {
    let mut dot_product: D3DVALUE = 0.0;
    dot_product = (*s1).__bindgen_anon_1.x * (*s2).__bindgen_anon_1.x + (*s1).__bindgen_anon_2.y * (*s2).__bindgen_anon_2.y + (*s1).__bindgen_anon_3.z * (*s2).__bindgen_anon_3.z;
    return dot_product;
}

#[no_mangle]
pub unsafe extern "system" fn D3DRMVectorModulus(v: *mut D3DVECTOR) -> D3DVALUE {
    let mut result: D3DVALUE;
    // C: `sqrt(v->x * v->x + ...)`, the float sum promoted to double.
    result = sqrt(
        ((*v).__bindgen_anon_1.x * (*v).__bindgen_anon_1.x + (*v).__bindgen_anon_2.y * (*v).__bindgen_anon_2.y + (*v).__bindgen_anon_3.z * (*v).__bindgen_anon_3.z) as f64,
    ) as D3DVALUE;
    return result;
}

#[no_mangle]
pub unsafe extern "system" fn D3DRMVectorNormalize(u: *mut D3DVECTOR) -> *mut D3DVECTOR {
    let modulus: D3DVALUE = D3DRMVectorModulus(u);
    if modulus != 0.0 {
        D3DRMVectorScale(u, u, (1.0f64 / modulus as f64) as D3DVALUE);
    } else {
        (*u).__bindgen_anon_1.x = 1.0;
        (*u).__bindgen_anon_2.y = 0.0;
        (*u).__bindgen_anon_3.z = 0.0;
    }
    return u;
}

#[no_mangle]
pub unsafe extern "system" fn D3DRMVectorRandom(d: *mut D3DVECTOR) -> *mut D3DVECTOR {
    (*d).__bindgen_anon_1.x = rand() as D3DVALUE;
    (*d).__bindgen_anon_2.y = rand() as D3DVALUE;
    (*d).__bindgen_anon_3.z = rand() as D3DVALUE;
    D3DRMVectorNormalize(d);
    return d;
}

#[no_mangle]
pub unsafe extern "system" fn D3DRMVectorReflect(
    r: *mut D3DVECTOR,
    ray: *mut D3DVECTOR,
    norm: *mut D3DVECTOR,
) -> *mut D3DVECTOR {
    let mut sca: D3DVECTOR = core::mem::zeroed();
    let mut temp: D3DVECTOR = core::mem::zeroed();
    D3DRMVectorSubtract(
        &mut temp,
        D3DRMVectorScale(
            &mut sca,
            norm,
            2.0 * D3DRMVectorDotProduct(ray, norm),
        ),
        ray,
    );

    *r = temp;
    return r;
}

#[no_mangle]
pub unsafe extern "system" fn D3DRMVectorRotate(
    r: *mut D3DVECTOR,
    v: *mut D3DVECTOR,
    axis: *mut D3DVECTOR,
    theta: D3DVALUE,
) -> *mut D3DVECTOR {
    let mut quaternion1: D3DRMQUATERNION = core::mem::zeroed();
    let mut quaternion2: D3DRMQUATERNION = core::mem::zeroed();
    let mut quaternion3: D3DRMQUATERNION = core::mem::zeroed();
    let mut norm: D3DVECTOR = core::mem::zeroed();

    quaternion1.s = cos((theta * 0.5f32) as f64) as D3DVALUE;
    quaternion2.s = cos((theta * 0.5f32) as f64) as D3DVALUE;
    norm = *D3DRMVectorNormalize(axis);
    D3DRMVectorScale(
        core::ptr::addr_of_mut!(quaternion1.v),
        core::ptr::addr_of_mut!(norm),
        sin((theta * 0.5f32) as f64) as D3DVALUE,
    );
    D3DRMVectorScale(
        core::ptr::addr_of_mut!(quaternion2.v),
        core::ptr::addr_of_mut!(norm),
        -(sin((theta * 0.5f32) as f64) as D3DVALUE),
    );
    quaternion3.s = 0.0f32;
    quaternion3.v = *v;
    D3DRMQuaternionMultiply(
        core::ptr::addr_of_mut!(quaternion1),
        core::ptr::addr_of_mut!(quaternion1),
        core::ptr::addr_of_mut!(quaternion3),
    );
    D3DRMQuaternionMultiply(
        core::ptr::addr_of_mut!(quaternion1),
        core::ptr::addr_of_mut!(quaternion1),
        core::ptr::addr_of_mut!(quaternion2),
    );

    *r = *D3DRMVectorNormalize(core::ptr::addr_of_mut!(quaternion1.v));
    return r;
}

#[no_mangle]
pub unsafe extern "system" fn D3DRMVectorScale(d: *mut D3DVECTOR, s: *mut D3DVECTOR, factor: D3DVALUE) -> *mut D3DVECTOR {
    let mut temp: D3DVECTOR = core::mem::zeroed();
    temp.__bindgen_anon_1.x = factor * (*s).__bindgen_anon_1.x;
    temp.__bindgen_anon_2.y = factor * (*s).__bindgen_anon_2.y;
    temp.__bindgen_anon_3.z = factor * (*s).__bindgen_anon_3.z;
    *d = temp;
    return d;
}
