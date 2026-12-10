// rustconv-assembly: whole-tu
use crate::prelude::*;
use crate::d3dx9_36::d3dx_helpers::float_16_to_32;
use crate::d3dx9_36::d3dx_helpers::float_32_to_16;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut INITIAL_STACK_SIZE: ::core::ffi::c_uint = 32 as ::core::ffi::c_uint;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct ID3DXMatrixStackImpl {
    pub ID3DXMatrixStack_iface: ID3DXMatrixStack,
    pub ref_: LONG,
    pub current: u32,
    pub stack_size: u32,
    pub stack: *mut D3DXMATRIX,
}

pub type PID3DXMatrixStackImpl = *mut ID3DXMatrixStackImpl;
#[no_mangle]
pub unsafe extern "system" fn D3DXColorAdjustContrast(
    pout: *mut D3DXCOLOR,
    pc: *const D3DXCOLOR,
    s: FLOAT,
) -> *mut D3DXCOLOR {
    TRACE!("pout %p, pc %p, s %f\n", pout, pc, s);
    (*pout).r = 0.5f32 + s * ((*pc).r - 0.5f32);
    (*pout).g = 0.5f32 + s * ((*pc).g - 0.5f32);
    (*pout).b = 0.5f32 + s * ((*pc).b - 0.5f32);
    (*pout).a = (*pc).a;
    pout as *mut D3DXCOLOR
}
#[no_mangle]
pub unsafe extern "system" fn D3DXColorAdjustSaturation(
    pout: *mut D3DXCOLOR,
    pc: *const D3DXCOLOR,
    s: FLOAT,
) -> *mut D3DXCOLOR {
    TRACE!("pout %p, pc %p, s %f\n", pout, pc, s);
    let mut grey: FLOAT;

    grey = (*pc).r * 0.2125f32 + (*pc).g * 0.7154f32 + (*pc).b * 0.0721f32;
    (*pout).r = grey + s * ((*pc).r - grey);
    (*pout).g = grey + s * ((*pc).g - grey);
    (*pout).b = grey + s * ((*pc).b - grey);
    (*pout).a = (*pc).a;
    return pout;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXFresnelTerm(costheta: FLOAT, refractionindex: FLOAT) -> FLOAT {
    TRACE!("costheta %f, refractionindex %f\n", costheta, refractionindex);
    let mut a: FLOAT;
    let mut d: FLOAT;
    let mut g: FLOAT;
    let mut result: FLOAT;

    g = sqrtf(refractionindex * refractionindex + costheta * costheta - 1.0f32);
    a = g + costheta;
    d = g - costheta;
    result = (costheta * a - 1.0f32) * (costheta * a - 1.0f32) / ((costheta * d + 1.0f32) * (costheta * d + 1.0f32)) + 1.0f32;
    result *= 0.5f32 * d * d / (a * a);

    return result;
}
#[no_mangle]
pub unsafe extern "system" fn D3DXMatrixAffineTransformation(
    out: *mut D3DXMATRIX,
    scaling: FLOAT,
    rotationcenter: *const D3DXVECTOR3,
    rotation: *const D3DXQUATERNION,
    translation: *const D3DXVECTOR3,
) -> *mut D3DXMATRIX {
    TRACE!("out %p, scaling %f, rotationcenter %p, rotation %p, translation %p\n",
            out, scaling, rotationcenter, rotation, translation);
    D3DXMatrixIdentity(out);

    if !rotation.is_null() {
        let mut temp00: FLOAT;
        let mut temp01: FLOAT;
        let mut temp02: FLOAT;
        let mut temp10: FLOAT;
        let mut temp11: FLOAT;
        let mut temp12: FLOAT;
        let mut temp20: FLOAT;
        let mut temp21: FLOAT;
        let mut temp22: FLOAT;

        temp00 = 1.0f32 - 2.0f32 * ((*rotation).y * (*rotation).y + (*rotation).z * (*rotation).z);
        temp01 = 2.0f32 * ((*rotation).x * (*rotation).y + (*rotation).z * (*rotation).w);
        temp02 = 2.0f32 * ((*rotation).x * (*rotation).z - (*rotation).y * (*rotation).w);
        temp10 = 2.0f32 * ((*rotation).x * (*rotation).y - (*rotation).z * (*rotation).w);
        temp11 = 1.0f32 - 2.0f32 * ((*rotation).x * (*rotation).x + (*rotation).z * (*rotation).z);
        temp12 = 2.0f32 * ((*rotation).y * (*rotation).z + (*rotation).x * (*rotation).w);
        temp20 = 2.0f32 * ((*rotation).x * (*rotation).z + (*rotation).y * (*rotation).w);
        temp21 = 2.0f32 * ((*rotation).y * (*rotation).z - (*rotation).x * (*rotation).w);
        temp22 = 1.0f32 - 2.0f32 * ((*rotation).x * (*rotation).x + (*rotation).y * (*rotation).y);

        (*out).__bindgen_anon_1.m[0][0] = scaling * temp00;
        (*out).__bindgen_anon_1.m[0][1] = scaling * temp01;
        (*out).__bindgen_anon_1.m[0][2] = scaling * temp02;
        (*out).__bindgen_anon_1.m[1][0] = scaling * temp10;
        (*out).__bindgen_anon_1.m[1][1] = scaling * temp11;
        (*out).__bindgen_anon_1.m[1][2] = scaling * temp12;
        (*out).__bindgen_anon_1.m[2][0] = scaling * temp20;
        (*out).__bindgen_anon_1.m[2][1] = scaling * temp21;
        (*out).__bindgen_anon_1.m[2][2] = scaling * temp22;

        if !rotationcenter.is_null() {
            (*out).__bindgen_anon_1.m[3][0] =
                (*rotationcenter).x * (1.0f32 - temp00)
                - (*rotationcenter).y * temp10
                - (*rotationcenter).z * temp20;
            (*out).__bindgen_anon_1.m[3][1] =
                (*rotationcenter).y * (1.0f32 - temp11)
                - (*rotationcenter).x * temp01
                - (*rotationcenter).z * temp21;
            (*out).__bindgen_anon_1.m[3][2] =
                (*rotationcenter).z * (1.0f32 - temp22)
                - (*rotationcenter).x * temp02
                - (*rotationcenter).y * temp12;
        }
    } else {
        (*out).__bindgen_anon_1.m[0][0] = scaling;
        (*out).__bindgen_anon_1.m[1][1] = scaling;
        (*out).__bindgen_anon_1.m[2][2] = scaling;
    }

    if !translation.is_null() {
        (*out).__bindgen_anon_1.m[3][0] += (*translation).x;
        (*out).__bindgen_anon_1.m[3][1] += (*translation).y;
        (*out).__bindgen_anon_1.m[3][2] += (*translation).z;
    }

    out
}
#[no_mangle]
pub unsafe extern "system" fn D3DXMatrixAffineTransformation2D(out: *mut D3DXMATRIX, scaling: FLOAT, rotationcenter: *const D3DXVECTOR2, rotation: FLOAT, translation: *const D3DXVECTOR2) -> *mut D3DXMATRIX {
    TRACE!("out %p, scaling %f, rotationcenter %p, rotation %f, translation %p\n",
            out, scaling, rotationcenter, rotation, translation);
    let mut tmp1: FLOAT = 0.0;
    let mut tmp2: FLOAT = 0.0;
    let mut s: FLOAT = 0.0;

    s = sinf(rotation / 2.0f32);
    tmp1 = 1.0f32 - 2.0f32 * s * s;
    tmp2 = 2.0f32 * s * cosf(rotation / 2.0f32);

    D3DXMatrixIdentity(out);
    (*out).__bindgen_anon_1.m[0][0] = scaling * tmp1;
    (*out).__bindgen_anon_1.m[0][1] = scaling * tmp2;
    (*out).__bindgen_anon_1.m[1][0] = -scaling * tmp2;
    (*out).__bindgen_anon_1.m[1][1] = scaling * tmp1;

    if !rotationcenter.is_null() {
        let mut x: FLOAT = 0.0;
        let mut y: FLOAT = 0.0;

        x = (*rotationcenter).x;
        y = (*rotationcenter).y;

        (*out).__bindgen_anon_1.m[3][0] = y * tmp2 - x * tmp1 + x;
        (*out).__bindgen_anon_1.m[3][1] = -x * tmp2 - y * tmp1 + y;
    }

    if !translation.is_null() {
        (*out).__bindgen_anon_1.m[3][0] += (*translation).x;
        (*out).__bindgen_anon_1.m[3][1] += (*translation).y;
    }

    out
}

#[no_mangle]
pub unsafe extern "system" fn D3DXMatrixDecompose(
    poutscale: *mut D3DXVECTOR3,
    poutrotation: *mut D3DXQUATERNION,
    pouttranslation: *mut D3DXVECTOR3,
    pm: *const D3DXMATRIX,
) -> HRESULT {
    TRACE!("poutscale %p, poutrotation %p, pouttranslation %p, pm %p\n", poutscale, poutrotation, pouttranslation, pm);
    let mut normalized: D3DXMATRIX = core::mem::zeroed();
    let mut vec: D3DXVECTOR3 = core::mem::zeroed();

    vec.x = (*pm).__bindgen_anon_1.m[0][0];
    vec.y = (*pm).__bindgen_anon_1.m[0][1];
    vec.z = (*pm).__bindgen_anon_1.m[0][2];
    (*poutscale).x = D3DXVec3Length(&mut vec);

    vec.x = (*pm).__bindgen_anon_1.m[1][0];
    vec.y = (*pm).__bindgen_anon_1.m[1][1];
    vec.z = (*pm).__bindgen_anon_1.m[1][2];
    (*poutscale).y = D3DXVec3Length(&mut vec);

    vec.x = (*pm).__bindgen_anon_1.m[2][0];
    vec.y = (*pm).__bindgen_anon_1.m[2][1];
    vec.z = (*pm).__bindgen_anon_1.m[2][2];
    (*poutscale).z = D3DXVec3Length(&mut vec);

    (*pouttranslation).x = (*pm).__bindgen_anon_1.m[3][0];
    (*pouttranslation).y = (*pm).__bindgen_anon_1.m[3][1];
    (*pouttranslation).z = (*pm).__bindgen_anon_1.m[3][2];

    if (*poutscale).x == 0.0f32 || (*poutscale).y == 0.0f32 || (*poutscale).z == 0.0f32 {
        return D3DERR_INVALIDCALL;
    }

    normalized.__bindgen_anon_1.m[0][0] =
        (*pm).__bindgen_anon_1.m[0][0] / (*poutscale).x;
    normalized.__bindgen_anon_1.m[0][1] =
        (*pm).__bindgen_anon_1.m[0][1] / (*poutscale).x;
    normalized.__bindgen_anon_1.m[0][2] =
        (*pm).__bindgen_anon_1.m[0][2] / (*poutscale).x;
    normalized.__bindgen_anon_1.m[1][0] =
        (*pm).__bindgen_anon_1.m[1][0] / (*poutscale).y;
    normalized.__bindgen_anon_1.m[1][1] =
        (*pm).__bindgen_anon_1.m[1][1] / (*poutscale).y;
    normalized.__bindgen_anon_1.m[1][2] =
        (*pm).__bindgen_anon_1.m[1][2] / (*poutscale).y;
    normalized.__bindgen_anon_1.m[2][0] =
        (*pm).__bindgen_anon_1.m[2][0] / (*poutscale).z;
    normalized.__bindgen_anon_1.m[2][1] =
        (*pm).__bindgen_anon_1.m[2][1] / (*poutscale).z;
    normalized.__bindgen_anon_1.m[2][2] =
        (*pm).__bindgen_anon_1.m[2][2] / (*poutscale).z;

    D3DXQuaternionRotationMatrix(poutrotation, &mut normalized);
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXMatrixDeterminant(pm: *const D3DXMATRIX) -> FLOAT {
    TRACE!("pm %p\n", pm);
    let mut t: [FLOAT; 3] = [0.0; 3];
    let mut v: [FLOAT; 4] = [0.0; 4];

    t[0] = ((*pm).__bindgen_anon_1.m[2][2] * (*pm).__bindgen_anon_1.m[3][3] - (*pm).__bindgen_anon_1.m[2][3] * (*pm).__bindgen_anon_1.m[3][2]) as FLOAT;
    t[1] = ((*pm).__bindgen_anon_1.m[1][2] * (*pm).__bindgen_anon_1.m[3][3] - (*pm).__bindgen_anon_1.m[1][3] * (*pm).__bindgen_anon_1.m[3][2]) as FLOAT;
    t[2] = ((*pm).__bindgen_anon_1.m[1][2] * (*pm).__bindgen_anon_1.m[2][3] - (*pm).__bindgen_anon_1.m[1][3] * (*pm).__bindgen_anon_1.m[2][2]) as FLOAT;
    v[0] = (*pm).__bindgen_anon_1.m[1][1] * t[0] - (*pm).__bindgen_anon_1.m[2][1] * t[1] + (*pm).__bindgen_anon_1.m[3][1] * t[2];
    v[1] = -(*pm).__bindgen_anon_1.m[1][0] * t[0] + (*pm).__bindgen_anon_1.m[2][0] * t[1] - (*pm).__bindgen_anon_1.m[3][0] * t[2];

    t[0] = ((*pm).__bindgen_anon_1.m[1][0] * (*pm).__bindgen_anon_1.m[2][1] - (*pm).__bindgen_anon_1.m[2][0] * (*pm).__bindgen_anon_1.m[1][1]) as FLOAT;
    t[1] = ((*pm).__bindgen_anon_1.m[1][0] * (*pm).__bindgen_anon_1.m[3][1] - (*pm).__bindgen_anon_1.m[3][0] * (*pm).__bindgen_anon_1.m[1][1]) as FLOAT;
    t[2] = ((*pm).__bindgen_anon_1.m[2][0] * (*pm).__bindgen_anon_1.m[3][1] - (*pm).__bindgen_anon_1.m[3][0] * (*pm).__bindgen_anon_1.m[2][1]) as FLOAT;
    v[2] = (*pm).__bindgen_anon_1.m[3][3] * t[0] - (*pm).__bindgen_anon_1.m[2][3] * t[1] + (*pm).__bindgen_anon_1.m[1][3] * t[2];
    v[3] = -(*pm).__bindgen_anon_1.m[3][2] * t[0] + (*pm).__bindgen_anon_1.m[2][2] * t[1] - (*pm).__bindgen_anon_1.m[1][2] * t[2];

    return (*pm).__bindgen_anon_1.m[0][0] * v[0] + (*pm).__bindgen_anon_1.m[0][1] * v[1] +
        (*pm).__bindgen_anon_1.m[0][2] * v[2] + (*pm).__bindgen_anon_1.m[0][3] * v[3];
}
#[no_mangle]
pub unsafe extern "system" fn D3DXMatrixInverse(
    pout: *mut D3DXMATRIX,
    pdeterminant: *mut FLOAT,
    pm: *const D3DXMATRIX,
) -> *mut D3DXMATRIX {
    TRACE!("pout %p, pdeterminant %p, pm %p\n", pout, pdeterminant, pm);
    let mut det: FLOAT;
    let mut t: [FLOAT; 3] = [0.0f32; 3];
    let mut v: [FLOAT; 16] = [0.0f32; 16];
    let mut i: UINT;
    let mut j: UINT;
    let m = &(*pm).__bindgen_anon_1.m;

    t[0 as usize] = m[2 as usize][2 as usize] * m[3 as usize][3 as usize] - m[2 as usize][3 as usize] * m[3 as usize][2 as usize];
    t[1 as usize] = m[1 as usize][2 as usize] * m[3 as usize][3 as usize] - m[1 as usize][3 as usize] * m[3 as usize][2 as usize];
    t[2 as usize] = m[1 as usize][2 as usize] * m[2 as usize][3 as usize] - m[1 as usize][3 as usize] * m[2 as usize][2 as usize];
    v[0 as usize] = m[1 as usize][1 as usize] * t[0 as usize] - m[2 as usize][1 as usize] * t[1 as usize] + m[3 as usize][1 as usize] * t[2 as usize];
    v[4 as usize] = -m[1 as usize][0 as usize] * t[0 as usize] + m[2 as usize][0 as usize] * t[1 as usize] - m[3 as usize][0 as usize] * t[2 as usize];

    t[0 as usize] = m[1 as usize][0 as usize] * m[2 as usize][1 as usize] - m[2 as usize][0 as usize] * m[1 as usize][1 as usize];
    t[1 as usize] = m[1 as usize][0 as usize] * m[3 as usize][1 as usize] - m[3 as usize][0 as usize] * m[1 as usize][1 as usize];
    t[2 as usize] = m[2 as usize][0 as usize] * m[3 as usize][1 as usize] - m[3 as usize][0 as usize] * m[2 as usize][1 as usize];
    v[8 as usize] = m[3 as usize][3 as usize] * t[0 as usize] - m[2 as usize][3 as usize] * t[1 as usize] + m[1 as usize][3 as usize] * t[2 as usize];
    v[12 as usize] = -m[3 as usize][2 as usize] * t[0 as usize] + m[2 as usize][2 as usize] * t[1 as usize] - m[1 as usize][2 as usize] * t[2 as usize];

    det = m[0 as usize][0 as usize] * v[0 as usize] + m[0 as usize][1 as usize] * v[4 as usize] +
        m[0 as usize][2 as usize] * v[8 as usize] + m[0 as usize][3 as usize] * v[12 as usize];
    if det == 0.0f32 {
        return core::ptr::null_mut();
    }
    if !pdeterminant.is_null() {
        *pdeterminant = det;
    }

    t[0 as usize] = m[2 as usize][2 as usize] * m[3 as usize][3 as usize] - m[2 as usize][3 as usize] * m[3 as usize][2 as usize];
    t[1 as usize] = m[0 as usize][2 as usize] * m[3 as usize][3 as usize] - m[0 as usize][3 as usize] * m[3 as usize][2 as usize];
    t[2 as usize] = m[0 as usize][2 as usize] * m[2 as usize][3 as usize] - m[0 as usize][3 as usize] * m[2 as usize][2 as usize];
    v[1 as usize] = -m[0 as usize][1 as usize] * t[0 as usize] + m[2 as usize][1 as usize] * t[1 as usize] - m[3 as usize][1 as usize] * t[2 as usize];
    v[5 as usize] = m[0 as usize][0 as usize] * t[0 as usize] - m[2 as usize][0 as usize] * t[1 as usize] + m[3 as usize][0 as usize] * t[2 as usize];

    t[0 as usize] = m[0 as usize][0 as usize] * m[2 as usize][1 as usize] - m[2 as usize][0 as usize] * m[0 as usize][1 as usize];
    t[1 as usize] = m[3 as usize][0 as usize] * m[0 as usize][1 as usize] - m[0 as usize][0 as usize] * m[3 as usize][1 as usize];
    t[2 as usize] = m[2 as usize][0 as usize] * m[3 as usize][1 as usize] - m[3 as usize][0 as usize] * m[2 as usize][1 as usize];
    v[9 as usize] = -m[3 as usize][3 as usize] * t[0 as usize] - m[2 as usize][3 as usize] * t[1 as usize] - m[0 as usize][3 as usize] * t[2 as usize];
    v[13 as usize] = m[3 as usize][2 as usize] * t[0 as usize] + m[2 as usize][2 as usize] * t[1 as usize] + m[0 as usize][2 as usize] * t[2 as usize];

    t[0 as usize] = m[1 as usize][2 as usize] * m[3 as usize][3 as usize] - m[1 as usize][3 as usize] * m[3 as usize][2 as usize];
    t[1 as usize] = m[0 as usize][2 as usize] * m[3 as usize][3 as usize] - m[0 as usize][3 as usize] * m[3 as usize][2 as usize];
    t[2 as usize] = m[0 as usize][2 as usize] * m[1 as usize][3 as usize] - m[0 as usize][3 as usize] * m[1 as usize][2 as usize];
    v[2 as usize] = m[0 as usize][1 as usize] * t[0 as usize] - m[1 as usize][1 as usize] * t[1 as usize] + m[3 as usize][1 as usize] * t[2 as usize];
    v[6 as usize] = -m[0 as usize][0 as usize] * t[0 as usize] + m[1 as usize][0 as usize] * t[1 as usize] - m[3 as usize][0 as usize] * t[2 as usize];

    t[0 as usize] = m[0 as usize][0 as usize] * m[1 as usize][1 as usize] - m[1 as usize][0 as usize] * m[0 as usize][1 as usize];
    t[1 as usize] = m[3 as usize][0 as usize] * m[0 as usize][1 as usize] - m[0 as usize][0 as usize] * m[3 as usize][1 as usize];
    t[2 as usize] = m[1 as usize][0 as usize] * m[3 as usize][1 as usize] - m[3 as usize][0 as usize] * m[1 as usize][1 as usize];
    v[10 as usize] = m[3 as usize][3 as usize] * t[0 as usize] + m[1 as usize][3 as usize] * t[1 as usize] + m[0 as usize][3 as usize] * t[2 as usize];
    v[14 as usize] = -m[3 as usize][2 as usize] * t[0 as usize] - m[1 as usize][2 as usize] * t[1 as usize] - m[0 as usize][2 as usize] * t[2 as usize];

    t[0 as usize] = m[1 as usize][2 as usize] * m[2 as usize][3 as usize] - m[1 as usize][3 as usize] * m[2 as usize][2 as usize];
    t[1 as usize] = m[0 as usize][2 as usize] * m[2 as usize][3 as usize] - m[0 as usize][3 as usize] * m[2 as usize][2 as usize];
    t[2 as usize] = m[0 as usize][2 as usize] * m[1 as usize][3 as usize] - m[0 as usize][3 as usize] * m[1 as usize][2 as usize];
    v[3 as usize] = -m[0 as usize][1 as usize] * t[0 as usize] + m[1 as usize][1 as usize] * t[1 as usize] - m[2 as usize][1 as usize] * t[2 as usize];
    v[7 as usize] = m[0 as usize][0 as usize] * t[0 as usize] - m[1 as usize][0 as usize] * t[1 as usize] + m[2 as usize][0 as usize] * t[2 as usize];

    v[11 as usize] = -m[0 as usize][0 as usize] * (m[1 as usize][1 as usize] * m[2 as usize][3 as usize] - m[1 as usize][3 as usize] * m[2 as usize][1 as usize]) +
        m[1 as usize][0 as usize] * (m[0 as usize][1 as usize] * m[2 as usize][3 as usize] - m[0 as usize][3 as usize] * m[2 as usize][1 as usize]) -
        m[2 as usize][0 as usize] * (m[0 as usize][1 as usize] * m[1 as usize][3 as usize] - m[0 as usize][3 as usize] * m[1 as usize][1 as usize]);

    v[15 as usize] = m[0 as usize][0 as usize] * (m[1 as usize][1 as usize] * m[2 as usize][2 as usize] - m[1 as usize][2 as usize] * m[2 as usize][1 as usize]) -
        m[1 as usize][0 as usize] * (m[0 as usize][1 as usize] * m[2 as usize][2 as usize] - m[0 as usize][2 as usize] * m[2 as usize][1 as usize]) +
        m[2 as usize][0 as usize] * (m[0 as usize][1 as usize] * m[1 as usize][2 as usize] - m[0 as usize][2 as usize] * m[1 as usize][1 as usize]);

    det = 1.0f32 / det;

    i = 0 as UINT;
    while i < 4 as UINT {
        j = 0 as UINT;
        while j < 4 as UINT {
            (*pout).__bindgen_anon_1.m[i as usize][j as usize] = v[(4 as UINT * i + j) as usize] * det;
            j = j.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }

    pout
}
#[no_mangle]
pub unsafe extern "system" fn D3DXMatrixLookAtLH(
    out: *mut D3DXMATRIX,
    eye: *const D3DXVECTOR3,
    at: *const D3DXVECTOR3,
    up: *const D3DXVECTOR3,
) -> *mut D3DXMATRIX {
    TRACE!("out %p, eye %p, at %p, up %p\n", out, eye, at, up);
    let mut right: D3DXVECTOR3 = core::mem::zeroed();
    let mut upn: D3DXVECTOR3 = core::mem::zeroed();
    let mut vec: D3DXVECTOR3 = core::mem::zeroed();

    D3DXVec3Subtract(core::ptr::addr_of_mut!(vec), at, eye);
    D3DXVec3Normalize(core::ptr::addr_of_mut!(vec), core::ptr::addr_of_mut!(vec));
    D3DXVec3Cross(core::ptr::addr_of_mut!(right), up, core::ptr::addr_of_mut!(vec));
    D3DXVec3Cross(core::ptr::addr_of_mut!(upn), core::ptr::addr_of_mut!(vec), core::ptr::addr_of_mut!(right));
    D3DXVec3Normalize(core::ptr::addr_of_mut!(right), core::ptr::addr_of_mut!(right));
    D3DXVec3Normalize(core::ptr::addr_of_mut!(upn), core::ptr::addr_of_mut!(upn));
    (*out).__bindgen_anon_1.m[0][0] = right.x;
    (*out).__bindgen_anon_1.m[1][0] = right.y;
    (*out).__bindgen_anon_1.m[2][0] = right.z;
    (*out).__bindgen_anon_1.m[3][0] = -D3DXVec3Dot(core::ptr::addr_of_mut!(right), eye);
    (*out).__bindgen_anon_1.m[0][1] = upn.x;
    (*out).__bindgen_anon_1.m[1][1] = upn.y;
    (*out).__bindgen_anon_1.m[2][1] = upn.z;
    (*out).__bindgen_anon_1.m[3][1] = -D3DXVec3Dot(core::ptr::addr_of_mut!(upn), eye);
    (*out).__bindgen_anon_1.m[0][2] = vec.x;
    (*out).__bindgen_anon_1.m[1][2] = vec.y;
    (*out).__bindgen_anon_1.m[2][2] = vec.z;
    (*out).__bindgen_anon_1.m[3][2] = -D3DXVec3Dot(core::ptr::addr_of_mut!(vec), eye);
    (*out).__bindgen_anon_1.m[0][3] = 0.0f32;
    (*out).__bindgen_anon_1.m[1][3] = 0.0f32;
    (*out).__bindgen_anon_1.m[2][3] = 0.0f32;
    (*out).__bindgen_anon_1.m[3][3] = 1.0f32;

    out
}

#[no_mangle]
pub unsafe extern "system" fn D3DXMatrixLookAtRH(out: *mut D3DXMATRIX, eye: *const D3DXVECTOR3, at: *const D3DXVECTOR3, up: *const D3DXVECTOR3) -> *mut D3DXMATRIX {
    TRACE!("out %p, eye %p, at %p, up %p\n", out, eye, at, up);
    let mut right: D3DXVECTOR3 = core::mem::zeroed();
    let mut upn: D3DXVECTOR3 = core::mem::zeroed();
    let mut vec: D3DXVECTOR3 = core::mem::zeroed();

    D3DXVec3Subtract(core::ptr::addr_of_mut!(vec), at, eye);
    D3DXVec3Normalize(core::ptr::addr_of_mut!(vec), core::ptr::addr_of!(vec));
    D3DXVec3Cross(core::ptr::addr_of_mut!(right), up, core::ptr::addr_of!(vec));
    D3DXVec3Cross(core::ptr::addr_of_mut!(upn), core::ptr::addr_of!(vec), core::ptr::addr_of!(right));
    D3DXVec3Normalize(core::ptr::addr_of_mut!(right), core::ptr::addr_of!(right));
    D3DXVec3Normalize(core::ptr::addr_of_mut!(upn), core::ptr::addr_of!(upn));
    (*out).__bindgen_anon_1.m[0][0] = -right.x;
    (*out).__bindgen_anon_1.m[1][0] = -right.y;
    (*out).__bindgen_anon_1.m[2][0] = -right.z;
    (*out).__bindgen_anon_1.m[3][0] = D3DXVec3Dot(core::ptr::addr_of!(right), eye);
    (*out).__bindgen_anon_1.m[0][1] = upn.x;
    (*out).__bindgen_anon_1.m[1][1] = upn.y;
    (*out).__bindgen_anon_1.m[2][1] = upn.z;
    (*out).__bindgen_anon_1.m[3][1] = -D3DXVec3Dot(core::ptr::addr_of!(upn), eye);
    (*out).__bindgen_anon_1.m[0][2] = -vec.x;
    (*out).__bindgen_anon_1.m[1][2] = -vec.y;
    (*out).__bindgen_anon_1.m[2][2] = -vec.z;
    (*out).__bindgen_anon_1.m[3][2] = D3DXVec3Dot(core::ptr::addr_of!(vec), eye);
    (*out).__bindgen_anon_1.m[0][3] = 0.0f32;
    (*out).__bindgen_anon_1.m[1][3] = 0.0f32;
    (*out).__bindgen_anon_1.m[2][3] = 0.0f32;
    (*out).__bindgen_anon_1.m[3][3] = 1.0f32;

    return out;
}
#[no_mangle]
pub unsafe extern "system" fn D3DXMatrixMultiply(
    pout: *mut D3DXMATRIX,
    pm1: *const D3DXMATRIX,
    pm2: *const D3DXMATRIX,
) -> *mut D3DXMATRIX {
    TRACE!("pout %p, pm1 %p, pm2 %p\n", pout, pm1, pm2);
    let mut out: D3DXMATRIX = core::mem::zeroed();
    let mut i: core::ffi::c_int = 0;
    let mut j: core::ffi::c_int = 0;
    i = 0;
    while i < 4 {
        j = 0;
        while j < 4 {
            out.__bindgen_anon_1.m[i as usize][j as usize] = (*pm1).__bindgen_anon_1.m[i as usize][0 as usize]
                * (*pm2).__bindgen_anon_1.m[0 as usize][j as usize]
                + (*pm1).__bindgen_anon_1.m[i as usize][1 as usize]
                    * (*pm2).__bindgen_anon_1.m[1 as usize][j as usize]
                + (*pm1).__bindgen_anon_1.m[i as usize][2 as usize]
                    * (*pm2).__bindgen_anon_1.m[2 as usize][j as usize]
                + (*pm1).__bindgen_anon_1.m[i as usize][3 as usize]
                    * (*pm2).__bindgen_anon_1.m[3 as usize][j as usize];
            j += 1;
        }
        i += 1;
    }
    *pout = out;
    return pout as *mut D3DXMATRIX;
}
#[no_mangle]
pub unsafe extern "system" fn D3DXMatrixMultiplyTranspose(
    pout: *mut D3DXMATRIX,
    pm1: *const D3DXMATRIX,
    pm2: *const D3DXMATRIX,
) -> *mut D3DXMATRIX {
    let mut temp: D3DXMATRIX = core::mem::zeroed();
    let mut i: ::core::ffi::c_int;
    let mut j: ::core::ffi::c_int;

    WINE_TRACE!("pout %p, pm1 %p, pm2 %p\n", pout, pm1, pm2);

    i = 0;
    while i < 4 {
        j = 0;
        while j < 4 {
            (*temp.__bindgen_anon_1.m.as_mut_ptr().add(j as usize))[i as usize] =
                (*pm1).__bindgen_anon_1.m[i as usize][0 as usize]
                    * (*pm2).__bindgen_anon_1.m[0 as usize][j as usize]
                + (*pm1).__bindgen_anon_1.m[i as usize][1 as usize]
                    * (*pm2).__bindgen_anon_1.m[1 as usize][j as usize]
                + (*pm1).__bindgen_anon_1.m[i as usize][2 as usize]
                    * (*pm2).__bindgen_anon_1.m[2 as usize][j as usize]
                + (*pm1).__bindgen_anon_1.m[i as usize][3 as usize]
                    * (*pm2).__bindgen_anon_1.m[3 as usize][j as usize];
            j += 1;
        }
        i += 1;
    }

    *pout = temp;
    return pout;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXMatrixOrthoLH(
    pout: *mut D3DXMATRIX,
    w: FLOAT,
    h: FLOAT,
    zn: FLOAT,
    zf: FLOAT,
) -> *mut D3DXMATRIX {
    TRACE!("pout %p, w %f, h %f, zn %f, zf %f\n", pout, w, h, zn, zf);
    D3DXMatrixIdentity(pout);
    (*pout).__bindgen_anon_1.m[0 as usize][0 as usize] = 2.0f32 / w;
    (*pout).__bindgen_anon_1.m[1 as usize][1 as usize] = 2.0f32 / h;
    (*pout).__bindgen_anon_1.m[2 as usize][2 as usize] = 1.0f32 / (zf - zn);
    (*pout).__bindgen_anon_1.m[3 as usize][2 as usize] = zn / (zn - zf);
    pout
}
#[no_mangle]
pub unsafe extern "system" fn D3DXMatrixOrthoOffCenterLH(pout: *mut D3DXMATRIX, l: FLOAT, r: FLOAT, b: FLOAT, t: FLOAT, zn: FLOAT, zf: FLOAT) -> *mut D3DXMATRIX {
    TRACE!("pout %p, l %f, r %f, b %f, t %f, zn %f, zf %f\n", pout, l, r, b, t, zn, zf);
    D3DXMatrixIdentity(pout);
    (*pout).__bindgen_anon_1.m[0 as usize][0 as usize] = 2.0f32 / (r - l);
    (*pout).__bindgen_anon_1.m[1 as usize][1 as usize] = 2.0f32 / (t - b);
    (*pout).__bindgen_anon_1.m[2 as usize][2 as usize] = 1.0f32 / (zf - zn);
    (*pout).__bindgen_anon_1.m[3 as usize][0 as usize] = -1.0f32 - 2.0f32 * l / (r - l);
    (*pout).__bindgen_anon_1.m[3 as usize][1 as usize] = 1.0f32 + 2.0f32 * t / (b - t);
    (*pout).__bindgen_anon_1.m[3 as usize][2 as usize] = zn / (zn - zf);
    pout
}

#[no_mangle]
pub unsafe extern "system" fn D3DXMatrixOrthoOffCenterRH(pout: *mut D3DXMATRIX, l: FLOAT, r: FLOAT, b: FLOAT, t: FLOAT, zn: FLOAT, zf: FLOAT) -> *mut D3DXMATRIX {
    TRACE!("pout %p, l %f, r %f, b %f, t %f, zn %f, zf %f\n", pout, l, r, b, t, zn, zf);
    D3DXMatrixIdentity(pout);
    (*pout).__bindgen_anon_1.m[0 as usize][0 as usize] = 2.0f32 / (r - l);
    (*pout).__bindgen_anon_1.m[1 as usize][1 as usize] = 2.0f32 / (t - b);
    (*pout).__bindgen_anon_1.m[2 as usize][2 as usize] = 1.0f32 / (zn - zf);
    (*pout).__bindgen_anon_1.m[3 as usize][0 as usize] = -1.0f32 - 2.0f32 * l / (r - l);
    (*pout).__bindgen_anon_1.m[3 as usize][1 as usize] = 1.0f32 + 2.0f32 * t / (b - t);
    (*pout).__bindgen_anon_1.m[3 as usize][2 as usize] = zn / (zn - zf);
    return pout;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXMatrixOrthoRH(pout: *mut D3DXMATRIX, w: FLOAT, h: FLOAT, zn: FLOAT, zf: FLOAT) -> *mut D3DXMATRIX {
    TRACE!("pout %p, w %f, h %f, zn %f, zf %f\n", pout, w, h, zn, zf);
    D3DXMatrixIdentity(pout);
    (*pout).__bindgen_anon_1.m[0 as usize][0 as usize] = 2.0f32 / w;
    (*pout).__bindgen_anon_1.m[1 as usize][1 as usize] = 2.0f32 / h;
    (*pout).__bindgen_anon_1.m[2 as usize][2 as usize] = 1.0f32 / (zn - zf);
    (*pout).__bindgen_anon_1.m[3 as usize][2 as usize] = zn / (zn - zf);
    return pout;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXMatrixPerspectiveFovLH(
    pout: *mut D3DXMATRIX,
    fovy: FLOAT,
    aspect: FLOAT,
    zn: FLOAT,
    zf: FLOAT,
) -> *mut D3DXMATRIX {
    TRACE!("pout %p, fovy %f, aspect %f, zn %f, zf %f\n", pout, fovy, aspect, zn, zf);
    D3DXMatrixIdentity(pout);
    (*pout).__bindgen_anon_1.m[0 as usize][0 as usize] = 1.0f32 / (aspect * tanf(fovy / 2.0f32));
    (*pout).__bindgen_anon_1.m[1 as usize][1 as usize] = 1.0f32 / tanf(fovy / 2.0f32);
    (*pout).__bindgen_anon_1.m[2 as usize][2 as usize] = zf / (zf - zn);
    (*pout).__bindgen_anon_1.m[2 as usize][3 as usize] = 1.0f32;
    (*pout).__bindgen_anon_1.m[3 as usize][2 as usize] = (zf * zn) / (zn - zf);
    (*pout).__bindgen_anon_1.m[3 as usize][3 as usize] = 0.0f32;
    return pout;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXMatrixPerspectiveFovRH(
    pout: *mut D3DXMATRIX,
    fovy: FLOAT,
    aspect: FLOAT,
    zn: FLOAT,
    zf: FLOAT,
) -> *mut D3DXMATRIX {
    TRACE!("pout %p, fovy %f, aspect %f, zn %f, zf %f\n", pout, fovy, aspect, zn, zf);
    D3DXMatrixIdentity(pout);
    (*pout).__bindgen_anon_1.m[0][0] = 1.0f32 / (aspect * tanf(fovy / 2.0f32));
    (*pout).__bindgen_anon_1.m[1][1] = 1.0f32 / tanf(fovy / 2.0f32);
    (*pout).__bindgen_anon_1.m[2][2] = zf / (zn - zf);
    (*pout).__bindgen_anon_1.m[2][3] = -1.0f32;
    (*pout).__bindgen_anon_1.m[3][2] = (zf * zn) / (zn - zf);
    (*pout).__bindgen_anon_1.m[3][3] = 0.0f32;
    return pout;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXMatrixPerspectiveLH(pout: *mut D3DXMATRIX, w: FLOAT, h: FLOAT, zn: FLOAT, zf: FLOAT) -> *mut D3DXMATRIX {
    TRACE!("pout %p, w %f, h %f, zn %f, zf %f\n", pout, w, h, zn, zf);
    D3DXMatrixIdentity(pout);
    (*pout).__bindgen_anon_1.m[0][0] = 2.0f32 * zn / w;
    (*pout).__bindgen_anon_1.m[1][1] = 2.0f32 * zn / h;
    (*pout).__bindgen_anon_1.m[2][2] = zf / (zf - zn);
    (*pout).__bindgen_anon_1.m[3][2] = (zn * zf) / (zn - zf);
    (*pout).__bindgen_anon_1.m[2][3] = 1.0f32;
    (*pout).__bindgen_anon_1.m[3][3] = 0.0f32;
    return pout;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXMatrixPerspectiveOffCenterLH(pout: *mut D3DXMATRIX, l: FLOAT, r: FLOAT, b: FLOAT, t: FLOAT, zn: FLOAT, zf: FLOAT) -> *mut D3DXMATRIX {
    TRACE!("pout %p, l %f, r %f, b %f, t %f, zn %f, zf %f\n", pout, l, r, b, t, zn, zf);
    D3DXMatrixIdentity(pout);
    (*pout).__bindgen_anon_1.m[0][0] = 2.0f32 * zn / (r - l);
    (*pout).__bindgen_anon_1.m[1][1] = -2.0f32 * zn / (b - t);
    (*pout).__bindgen_anon_1.m[2][0] = -1.0f32 - 2.0f32 * l / (r - l);
    (*pout).__bindgen_anon_1.m[2][1] = 1.0f32 + 2.0f32 * t / (b - t);
    (*pout).__bindgen_anon_1.m[2][2] = -zf / (zn - zf);
    (*pout).__bindgen_anon_1.m[3][2] = (zn * zf) / (zn - zf);
    (*pout).__bindgen_anon_1.m[2][3] = 1.0f32;
    (*pout).__bindgen_anon_1.m[3][3] = 0.0f32;
    return pout;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXMatrixPerspectiveOffCenterRH(pout: *mut D3DXMATRIX, l: FLOAT, r: FLOAT, b: FLOAT, t: FLOAT, zn: FLOAT, zf: FLOAT) -> *mut D3DXMATRIX {
    TRACE!("pout %p, l %f, r %f, b %f, t %f, zn %f, zf %f\n", pout, l, r, b, t, zn, zf);
    D3DXMatrixIdentity(pout);
    (*pout).__bindgen_anon_1.m[0 as usize][0 as usize] = 2.0f32 * zn / (r - l);
    (*pout).__bindgen_anon_1.m[1 as usize][1 as usize] = -2.0f32 * zn / (b - t);
    (*pout).__bindgen_anon_1.m[2 as usize][0 as usize] = 1.0f32 + 2.0f32 * l / (r - l);
    (*pout).__bindgen_anon_1.m[2 as usize][1 as usize] = -1.0f32 - 2.0f32 * t / (b - t);
    (*pout).__bindgen_anon_1.m[2 as usize][2 as usize] = zf / (zn - zf);
    (*pout).__bindgen_anon_1.m[3 as usize][2 as usize] = (zn * zf) / (zn - zf);
    (*pout).__bindgen_anon_1.m[2 as usize][3 as usize] = -1.0f32;
    (*pout).__bindgen_anon_1.m[3 as usize][3 as usize] = 0.0f32;
    return pout;
}
#[no_mangle]
pub unsafe extern "system" fn D3DXMatrixPerspectiveRH(pout: *mut D3DXMATRIX, w: FLOAT, h: FLOAT, zn: FLOAT, zf: FLOAT) -> *mut D3DXMATRIX {
    TRACE!("pout %p, w %f, h %f, zn %f, zf %f\n", pout, w, h, zn, zf);
    D3DXMatrixIdentity(pout);
    (*pout).__bindgen_anon_1.m[0][0] = 2.0 * zn / w;
    (*pout).__bindgen_anon_1.m[1][1] = 2.0 * zn / h;
    (*pout).__bindgen_anon_1.m[2][2] = zf / (zn - zf);
    (*pout).__bindgen_anon_1.m[3][2] = (zn * zf) / (zn - zf);
    (*pout).__bindgen_anon_1.m[2][3] = -1.0;
    (*pout).__bindgen_anon_1.m[3][3] = 0.0;
    pout
}
#[no_mangle]
pub unsafe extern "system" fn D3DXMatrixReflect(pout: *mut D3DXMATRIX, pplane: *const D3DXPLANE) -> *mut D3DXMATRIX {
    TRACE!("pout %p, pplane %p\n", pout, pplane);
    let mut Nplane: D3DXPLANE = core::mem::zeroed();

    D3DXPlaneNormalize(&raw mut Nplane, pplane);
    D3DXMatrixIdentity(pout);
    (*pout).__bindgen_anon_1.m[0 as usize][0 as usize] = 1.0f32 - 2.0f32 * Nplane.a * Nplane.a;
    (*pout).__bindgen_anon_1.m[0 as usize][1 as usize] = -2.0f32 * Nplane.a * Nplane.b;
    (*pout).__bindgen_anon_1.m[0 as usize][2 as usize] = -2.0f32 * Nplane.a * Nplane.c;
    (*pout).__bindgen_anon_1.m[1 as usize][0 as usize] = -2.0f32 * Nplane.a * Nplane.b;
    (*pout).__bindgen_anon_1.m[1 as usize][1 as usize] = 1.0f32 - 2.0f32 * Nplane.b * Nplane.b;
    (*pout).__bindgen_anon_1.m[1 as usize][2 as usize] = -2.0f32 * Nplane.b * Nplane.c;
    (*pout).__bindgen_anon_1.m[2 as usize][0 as usize] = -2.0f32 * Nplane.c * Nplane.a;
    (*pout).__bindgen_anon_1.m[2 as usize][1 as usize] = -2.0f32 * Nplane.c * Nplane.b;
    (*pout).__bindgen_anon_1.m[2 as usize][2 as usize] = 1.0f32 - 2.0f32 * Nplane.c * Nplane.c;
    (*pout).__bindgen_anon_1.m[3 as usize][0 as usize] = -2.0f32 * Nplane.d * Nplane.a;
    (*pout).__bindgen_anon_1.m[3 as usize][1 as usize] = -2.0f32 * Nplane.d * Nplane.b;
    (*pout).__bindgen_anon_1.m[3 as usize][2 as usize] = -2.0f32 * Nplane.d * Nplane.c;
    return pout;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXMatrixRotationAxis(out: *mut D3DXMATRIX, v: *const D3DXVECTOR3, angle: FLOAT) -> *mut D3DXMATRIX {
    TRACE!("out %p, v %p, angle %f\n", out, v, angle);
    let mut nv: D3DXVECTOR3 = core::mem::zeroed();
    let mut sangle: FLOAT;
    let mut cangle: FLOAT;
    let mut cdiff: FLOAT;

    D3DXVec3Normalize(core::ptr::addr_of_mut!(nv), v);
    sangle = sinf(angle);
    cangle = cosf(angle);
    cdiff = 1.0f32 - cangle;

    (*out).__bindgen_anon_1.m[0][0] = cdiff * nv.x * nv.x + cangle;
    (*out).__bindgen_anon_1.m[1][0] = cdiff * nv.x * nv.y - sangle * nv.z;
    (*out).__bindgen_anon_1.m[2][0] = cdiff * nv.x * nv.z + sangle * nv.y;
    (*out).__bindgen_anon_1.m[3][0] = 0.0f32;
    (*out).__bindgen_anon_1.m[0][1] = cdiff * nv.y * nv.x + sangle * nv.z;
    (*out).__bindgen_anon_1.m[1][1] = cdiff * nv.y * nv.y + cangle;
    (*out).__bindgen_anon_1.m[2][1] = cdiff * nv.y * nv.z - sangle * nv.x;
    (*out).__bindgen_anon_1.m[3][1] = 0.0f32;
    (*out).__bindgen_anon_1.m[0][2] = cdiff * nv.z * nv.x - sangle * nv.y;
    (*out).__bindgen_anon_1.m[1][2] = cdiff * nv.z * nv.y + sangle * nv.x;
    (*out).__bindgen_anon_1.m[2][2] = cdiff * nv.z * nv.z + cangle;
    (*out).__bindgen_anon_1.m[3][2] = 0.0f32;
    (*out).__bindgen_anon_1.m[0][3] = 0.0f32;
    (*out).__bindgen_anon_1.m[1][3] = 0.0f32;
    (*out).__bindgen_anon_1.m[2][3] = 0.0f32;
    (*out).__bindgen_anon_1.m[3][3] = 1.0f32;

    out
}
#[no_mangle]
pub unsafe extern "system" fn D3DXMatrixRotationQuaternion(pout: *mut D3DXMATRIX, pq: *const D3DXQUATERNION) -> *mut D3DXMATRIX {
    TRACE!("pout %p, pq %p\n", pout, pq);
    D3DXMatrixIdentity(pout);
    (*pout).__bindgen_anon_1.m[0 as usize][0 as usize] = 1.0f32 - 2.0f32 * ((*pq).y * (*pq).y + (*pq).z * (*pq).z);
    (*pout).__bindgen_anon_1.m[0 as usize][1 as usize] = 2.0f32 * ((*pq).x * (*pq).y + (*pq).z * (*pq).w);
    (*pout).__bindgen_anon_1.m[0 as usize][2 as usize] = 2.0f32 * ((*pq).x * (*pq).z - (*pq).y * (*pq).w);
    (*pout).__bindgen_anon_1.m[1 as usize][0 as usize] = 2.0f32 * ((*pq).x * (*pq).y - (*pq).z * (*pq).w);
    (*pout).__bindgen_anon_1.m[1 as usize][1 as usize] = 1.0f32 - 2.0f32 * ((*pq).x * (*pq).x + (*pq).z * (*pq).z);
    (*pout).__bindgen_anon_1.m[1 as usize][2 as usize] = 2.0f32 * ((*pq).y * (*pq).z + (*pq).x * (*pq).w);
    (*pout).__bindgen_anon_1.m[2 as usize][0 as usize] = 2.0f32 * ((*pq).x * (*pq).z + (*pq).y * (*pq).w);
    (*pout).__bindgen_anon_1.m[2 as usize][1 as usize] = 2.0f32 * ((*pq).y * (*pq).z - (*pq).x * (*pq).w);
    (*pout).__bindgen_anon_1.m[2 as usize][2 as usize] = 1.0f32 - 2.0f32 * ((*pq).x * (*pq).x + (*pq).y * (*pq).y);
    return pout;
}
#[no_mangle]
pub unsafe extern "system" fn D3DXMatrixRotationX(pout: *mut D3DXMATRIX, angle: FLOAT) -> *mut D3DXMATRIX {
    TRACE!("pout %p, angle %f\n", pout, angle);
    D3DXMatrixIdentity(pout);
    (*pout).__bindgen_anon_1.m[1 as usize][1 as usize] = cosf(angle);
    (*pout).__bindgen_anon_1.m[2 as usize][2 as usize] = cosf(angle);
    (*pout).__bindgen_anon_1.m[1 as usize][2 as usize] = sinf(angle);
    (*pout).__bindgen_anon_1.m[2 as usize][1 as usize] = -sinf(angle);
    pout
}
#[no_mangle]
pub unsafe extern "system" fn D3DXMatrixRotationY(pout: *mut D3DXMATRIX, angle: FLOAT) -> *mut D3DXMATRIX {
    TRACE!("pout %p, angle %f\n", pout, angle);
    D3DXMatrixIdentity(pout);
    (*pout).__bindgen_anon_1.m[0 as usize][0 as usize] = cosf(angle);
    (*pout).__bindgen_anon_1.m[2 as usize][2 as usize] = cosf(angle);
    (*pout).__bindgen_anon_1.m[0 as usize][2 as usize] = -sinf(angle);
    (*pout).__bindgen_anon_1.m[2 as usize][0 as usize] = sinf(angle);
    pout
}

#[no_mangle]
pub unsafe extern "system" fn D3DXMatrixRotationYawPitchRoll(out: *mut D3DXMATRIX, yaw: FLOAT, pitch: FLOAT, roll: FLOAT) -> *mut D3DXMATRIX {
    TRACE!("out %p, yaw %f, pitch %f, roll %f\n", out, yaw, pitch, roll);
    let sroll: FLOAT = sinf(roll);
    let croll: FLOAT = cosf(roll);
    let spitch: FLOAT = sinf(pitch);
    let cpitch: FLOAT = cosf(pitch);
    let syaw: FLOAT = sinf(yaw);
    let cyaw: FLOAT = cosf(yaw);

    (*out).__bindgen_anon_1.m[0][0] = sroll * spitch * syaw + croll * cyaw;
    (*out).__bindgen_anon_1.m[0][1] = sroll * cpitch;
    (*out).__bindgen_anon_1.m[0][2] = sroll * spitch * cyaw - croll * syaw;
    (*out).__bindgen_anon_1.m[0][3] = 0.0f32;
    (*out).__bindgen_anon_1.m[1][0] = croll * spitch * syaw - sroll * cyaw;
    (*out).__bindgen_anon_1.m[1][1] = croll * cpitch;
    (*out).__bindgen_anon_1.m[1][2] = croll * spitch * cyaw + sroll * syaw;
    (*out).__bindgen_anon_1.m[1][3] = 0.0f32;
    (*out).__bindgen_anon_1.m[2][0] = cpitch * syaw;
    (*out).__bindgen_anon_1.m[2][1] = -spitch;
    (*out).__bindgen_anon_1.m[2][2] = cpitch * cyaw;
    (*out).__bindgen_anon_1.m[2][3] = 0.0f32;
    (*out).__bindgen_anon_1.m[3][0] = 0.0f32;
    (*out).__bindgen_anon_1.m[3][1] = 0.0f32;
    (*out).__bindgen_anon_1.m[3][2] = 0.0f32;
    (*out).__bindgen_anon_1.m[3][3] = 1.0f32;

    out
}

#[no_mangle]
pub unsafe extern "system" fn D3DXMatrixRotationZ(pout: *mut D3DXMATRIX, angle: FLOAT) -> *mut D3DXMATRIX {
    TRACE!("pout %p, angle %f\n", pout, angle);
    D3DXMatrixIdentity(pout);
    (*pout).__bindgen_anon_1.m[0 as usize][0 as usize] = cosf(angle);
    (*pout).__bindgen_anon_1.m[1 as usize][1 as usize] = cosf(angle);
    (*pout).__bindgen_anon_1.m[0 as usize][1 as usize] = sinf(angle);
    (*pout).__bindgen_anon_1.m[1 as usize][0 as usize] = -sinf(angle);
    pout
}
#[no_mangle]
pub unsafe extern "system" fn D3DXMatrixScaling(pout: *mut D3DXMATRIX, sx: FLOAT, sy: FLOAT, sz: FLOAT) -> *mut D3DXMATRIX {
    TRACE!("pout %p, sx %f, sy %f, sz %f\n", pout, sx, sy, sz);
    D3DXMatrixIdentity(pout);
    (*pout).__bindgen_anon_1.m[0 as usize][0 as usize] = sx;
    (*pout).__bindgen_anon_1.m[1 as usize][1 as usize] = sy;
    (*pout).__bindgen_anon_1.m[2 as usize][2 as usize] = sz;
    pout
}
#[no_mangle]
pub unsafe extern "system" fn D3DXMatrixShadow(pout: *mut D3DXMATRIX, plight: *const D3DXVECTOR4, pplane: *const D3DXPLANE) -> *mut D3DXMATRIX {
    TRACE!("pout %p, plight %p, pplane %p\n", pout, plight, pplane);
    let mut Nplane: D3DXPLANE = core::mem::zeroed();
    let mut dot: FLOAT;

    D3DXPlaneNormalize(&raw mut Nplane, pplane);
    dot = D3DXPlaneDot(&raw mut Nplane, plight);
    (*pout).__bindgen_anon_1.m[0 as usize][0 as usize] = dot - Nplane.a * (*plight).x;
    (*pout).__bindgen_anon_1.m[0 as usize][1 as usize] = -Nplane.a * (*plight).y;
    (*pout).__bindgen_anon_1.m[0 as usize][2 as usize] = -Nplane.a * (*plight).z;
    (*pout).__bindgen_anon_1.m[0 as usize][3 as usize] = -Nplane.a * (*plight).w;
    (*pout).__bindgen_anon_1.m[1 as usize][0 as usize] = -Nplane.b * (*plight).x;
    (*pout).__bindgen_anon_1.m[1 as usize][1 as usize] = dot - Nplane.b * (*plight).y;
    (*pout).__bindgen_anon_1.m[1 as usize][2 as usize] = -Nplane.b * (*plight).z;
    (*pout).__bindgen_anon_1.m[1 as usize][3 as usize] = -Nplane.b * (*plight).w;
    (*pout).__bindgen_anon_1.m[2 as usize][0 as usize] = -Nplane.c * (*plight).x;
    (*pout).__bindgen_anon_1.m[2 as usize][1 as usize] = -Nplane.c * (*plight).y;
    (*pout).__bindgen_anon_1.m[2 as usize][2 as usize] = dot - Nplane.c * (*plight).z;
    (*pout).__bindgen_anon_1.m[2 as usize][3 as usize] = -Nplane.c * (*plight).w;
    (*pout).__bindgen_anon_1.m[3 as usize][0 as usize] = -Nplane.d * (*plight).x;
    (*pout).__bindgen_anon_1.m[3 as usize][1 as usize] = -Nplane.d * (*plight).y;
    (*pout).__bindgen_anon_1.m[3 as usize][2 as usize] = -Nplane.d * (*plight).z;
    (*pout).__bindgen_anon_1.m[3 as usize][3 as usize] = dot - Nplane.d * (*plight).w;
    return pout;
}
#[no_mangle]
pub unsafe extern "system" fn D3DXMatrixTransformation(
    mut out: *mut D3DXMATRIX,
    mut scaling_center: *const D3DXVECTOR3,
    mut scaling_rotation: *const D3DXQUATERNION,
    mut scaling: *const D3DXVECTOR3,
    mut rotation_center: *const D3DXVECTOR3,
    mut rotation: *const D3DXQUATERNION,
    mut translation: *const D3DXVECTOR3,
) -> *mut D3DXMATRIX {
    static mut zero_vector: D3DXVECTOR3 = _D3DVECTOR {
        x: 0.,
        y: 0.,
        z: 0.,
    };
    let mut m1: D3DXMATRIX = core::mem::zeroed();
    let mut msr1: D3DXMATRIX = core::mem::zeroed();
    let mut ms: D3DXMATRIX = core::mem::zeroed();
    let mut msr: D3DXMATRIX = core::mem::zeroed();
    let mut msc: D3DXMATRIX = core::mem::zeroed();
    let mut mrc1: D3DXMATRIX = core::mem::zeroed();
    let mut mr: D3DXMATRIX = core::mem::zeroed();
    let mut mrc: D3DXMATRIX = core::mem::zeroed();
    let mut mt: D3DXMATRIX = core::mem::zeroed();
    let mut sc: D3DXVECTOR3 = core::mem::zeroed();
    let mut rc: D3DXVECTOR3 = core::mem::zeroed();
    let mut q: D3DXQUATERNION = core::mem::zeroed();
    WINE_TRACE!("out %p, scaling_center %p, scaling_rotation %p, scaling %p, rotation_center %p, rotation %p, translation %p.\n", out, scaling_center, scaling_rotation, scaling, rotation_center, rotation, translation);
    if !scaling.is_null() {
        sc = if !scaling_center.is_null() {
            *scaling_center
        } else {
            zero_vector
        };
        D3DXMatrixTranslation(
            &raw mut m1,
            -(sc.x as FLOAT),
            -(sc.y as FLOAT),
            -(sc.z as FLOAT),
        );
        if !scaling_rotation.is_null() {
            q.x = -(*scaling_rotation).x;
            q.y = -(*scaling_rotation).y;
            q.z = -(*scaling_rotation).z;
            q.w = (*scaling_rotation).w;
            D3DXMatrixRotationQuaternion(&raw mut msr1, &raw mut q);
            D3DXMatrixMultiply(&raw mut m1, &raw mut m1, &raw mut msr1);
        }
        D3DXMatrixScaling(
            &raw mut ms,
            (*scaling).x as FLOAT,
            (*scaling).y as FLOAT,
            (*scaling).z as FLOAT,
        );
        D3DXMatrixMultiply(&raw mut m1, &raw mut m1, &raw mut ms);
        if !scaling_rotation.is_null() {
            D3DXMatrixRotationQuaternion(&raw mut msr, scaling_rotation);
            D3DXMatrixMultiply(&raw mut m1, &raw mut m1, &raw mut msr);
        }
        D3DXMatrixTranslation(&raw mut msc, sc.x as FLOAT, sc.y as FLOAT, sc.z as FLOAT);
        D3DXMatrixMultiply(&raw mut m1, &raw mut m1, &raw mut msc);
    } else {
        D3DXMatrixIdentity(&raw mut m1);
    }
    if !rotation.is_null() {
        rc = if !rotation_center.is_null() {
            *rotation_center
        } else {
            zero_vector
        };
        D3DXMatrixTranslation(
            &raw mut mrc1,
            -(rc.x as FLOAT),
            -(rc.y as FLOAT),
            -(rc.z as FLOAT),
        );
        D3DXMatrixMultiply(&raw mut m1, &raw mut m1, &raw mut mrc1);
        D3DXMatrixRotationQuaternion(&raw mut mr, rotation);
        D3DXMatrixMultiply(&raw mut m1, &raw mut m1, &raw mut mr);
        D3DXMatrixTranslation(&raw mut mrc, rc.x as FLOAT, rc.y as FLOAT, rc.z as FLOAT);
        D3DXMatrixMultiply(&raw mut m1, &raw mut m1, &raw mut mrc);
    }
    if !translation.is_null() {
        D3DXMatrixTranslation(
            &raw mut mt,
            (*translation).x as FLOAT,
            (*translation).y as FLOAT,
            (*translation).z as FLOAT,
        );
        D3DXMatrixMultiply(out, &raw mut m1, &raw mut mt);
    } else {
        *out = m1;
    }
    return out;
}
unsafe extern "C" fn vec3_from_vec2(v3: *mut D3DXVECTOR3, v2: *const D3DXVECTOR2) {
    if v2.is_null() {
        return;
    }

    (*v3).x = (*v2).x;
    (*v3).y = (*v2).y;
    (*v3).z = 0.0f32;
}
#[no_mangle]
pub unsafe extern "system" fn D3DXMatrixTransformation2D(
    mut out: *mut D3DXMATRIX,
    mut scaling_center: *const D3DXVECTOR2,
    mut scaling_rotation: ::core::ffi::c_float,
    mut scaling: *const D3DXVECTOR2,
    mut rotation_center: *const D3DXVECTOR2,
    mut rotation: ::core::ffi::c_float,
    mut translation: *const D3DXVECTOR2,
) -> *mut D3DXMATRIX {
    let mut r_c: D3DXVECTOR3 = _D3DVECTOR {
        x: 0.,
        y: 0.,
        z: 0.,
    };
    let mut s: D3DXVECTOR3 = _D3DVECTOR {
        x: 0.,
        y: 0.,
        z: 0.,
    };
    let mut s_c: D3DXVECTOR3 = _D3DVECTOR {
        x: 0.,
        y: 0.,
        z: 0.,
    };
    let mut t: D3DXVECTOR3 = _D3DVECTOR {
        x: 0.,
        y: 0.,
        z: 0.,
    };
    let mut r: D3DXQUATERNION = D3DXQUATERNION {
        x: 0.,
        y: 0.,
        z: 0.,
        w: 0.,
    };
    let mut s_r: D3DXQUATERNION = D3DXQUATERNION {
        x: 0.,
        y: 0.,
        z: 0.,
        w: 0.,
    };
    WINE_TRACE!("out %p, scaling_center %p, scaling_rotation %.8e, scaling %p, rotation_center %p, rotation %.8e, translation %p.\n", out, scaling_center, scaling_rotation as ::core::ffi::c_double, scaling, rotation_center, rotation as ::core::ffi::c_double, translation);
    vec3_from_vec2(&raw mut s_c, scaling_center);
    vec3_from_vec2(&raw mut s, scaling);
    if !scaling.is_null() {
        s.z = 1.0f32;
    }
    vec3_from_vec2(&raw mut r_c, rotation_center);
    vec3_from_vec2(&raw mut t, translation);
    if rotation != 0. {
        r.w = cosf(rotation / 2.0f32) as FLOAT;
        r.x = 0.0f32 as FLOAT;
        r.y = 0.0f32 as FLOAT;
        r.z = sinf(rotation / 2.0f32) as FLOAT;
    }
    if scaling_rotation != 0. {
        s_r.w = cosf(scaling_rotation / 2.0f32) as FLOAT;
        s_r.x = 0.0f32 as FLOAT;
        s_r.y = 0.0f32 as FLOAT;
        s_r.z = sinf(scaling_rotation / 2.0f32) as FLOAT;
    }
    return D3DXMatrixTransformation(
        out,
        if !scaling_center.is_null() {
            &raw mut s_c
        } else {
            ::core::ptr::null_mut::<D3DXVECTOR3>()
        },
        if scaling_rotation != 0. {
            &raw mut s_r
        } else {
            ::core::ptr::null_mut::<D3DXQUATERNION>()
        },
        if !scaling.is_null() {
            &raw mut s
        } else {
            ::core::ptr::null_mut::<D3DXVECTOR3>()
        },
        if !rotation_center.is_null() {
            &raw mut r_c
        } else {
            ::core::ptr::null_mut::<D3DXVECTOR3>()
        },
        if rotation != 0. {
            &raw mut r
        } else {
            ::core::ptr::null_mut::<D3DXQUATERNION>()
        },
        if !translation.is_null() {
            &raw mut t
        } else {
            ::core::ptr::null_mut::<D3DXVECTOR3>()
        },
    );
}

#[no_mangle]
pub unsafe extern "system" fn D3DXMatrixTranslation(
    pout: *mut D3DXMATRIX,
    x: FLOAT,
    y: FLOAT,
    z: FLOAT,
) -> *mut D3DXMATRIX {
    TRACE!("pout %p, x %f, y %f, z %f\n", pout, x, y, z);
    D3DXMatrixIdentity(pout);
    (*pout).__bindgen_anon_1.m[3 as usize][0 as usize] = x;
    (*pout).__bindgen_anon_1.m[3 as usize][1 as usize] = y;
    (*pout).__bindgen_anon_1.m[3 as usize][2 as usize] = z;
    return pout;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXMatrixTranspose(
    out: *mut D3DXMATRIX,
    in_0: *const D3DXMATRIX,
) -> *mut D3DXMATRIX {
    TRACE!("out %p, in %p.\n", out, in_0);
    let mut i: core::ffi::c_uint;
    let mut j: core::ffi::c_uint;
    let mut m: D3DXMATRIX = core::ptr::read(in_0);

    i = 0;
    while i < 4 {
        j = 0;
        while j < 4 {
            (*out).__bindgen_anon_1.m[i as usize][j as usize] =
                m.__bindgen_anon_1.m[j as usize][i as usize];
            j = j.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    out
}
unsafe extern "C" fn impl_from_ID3DXMatrixStack(iface: *mut ID3DXMatrixStack) -> *mut ID3DXMatrixStackImpl {
    (iface as *mut u8).wrapping_sub(core::mem::offset_of!(ID3DXMatrixStackImpl, ID3DXMatrixStack_iface)) as *mut ID3DXMatrixStackImpl
}
unsafe extern "system" fn ID3DXMatrixStackImpl_QueryInterface(iface: *mut ID3DXMatrixStack, riid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(riid, &IID_ID3DXMatrixStack) != false
        || IsEqualGUID!(riid, &IID_IUnknown) != false
    {
        ID3DXMatrixStack_AddRef(iface);
        *out = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!("%s not implemented, returning E_NOINTERFACE.\n", debugstr_guid(riid));

    *out = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn ID3DXMatrixStackImpl_AddRef(iface: *mut ID3DXMatrixStack) -> ULONG {
    let stack: *mut ID3DXMatrixStackImpl = impl_from_ID3DXMatrixStack(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*stack).ref_)) as ULONG;
    TRACE!("%p increasing refcount to %lu.\n", iface, refcount);

    refcount
}

unsafe extern "system" fn ID3DXMatrixStackImpl_Release(iface: *mut ID3DXMatrixStack) -> ULONG {
    let stack: *mut ID3DXMatrixStackImpl = impl_from_ID3DXMatrixStack(iface);
    let refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*stack).ref_) as *mut core::ffi::c_long) as ULONG;
    TRACE!("%p decreasing refcount to %lu.\n", iface, refcount);
    if refcount == 0 {
        free((*stack).stack as *mut core::ffi::c_void);
        free(stack as *mut core::ffi::c_void);
    }
    return refcount;
}
unsafe extern "system" fn ID3DXMatrixStackImpl_GetTop(iface: *mut ID3DXMatrixStack) -> *mut D3DXMATRIX {
    TRACE!("iface %p\n", iface);
    let This: *mut ID3DXMatrixStackImpl = impl_from_ID3DXMatrixStack(iface);

    (*This).stack.add((*This).current as usize)
}

unsafe extern "system" fn ID3DXMatrixStackImpl_LoadIdentity(iface: *mut ID3DXMatrixStack) -> HRESULT {
    TRACE!("iface %p\n", iface);
    let This: *mut ID3DXMatrixStackImpl = impl_from_ID3DXMatrixStack(iface);

    D3DXMatrixIdentity((*This).stack.add((*This).current as usize));

    return D3D_OK;
}

unsafe extern "system" fn ID3DXMatrixStackImpl_LoadMatrix(iface: *mut ID3DXMatrixStack, pm: *const D3DXMATRIX) -> HRESULT {
    TRACE!("iface %p, pm %p\n", iface, pm);
    let This: *mut ID3DXMatrixStackImpl = impl_from_ID3DXMatrixStack(iface);

    *(*This).stack.add((*This).current as usize) = *pm;

    return D3D_OK;
}

unsafe extern "system" fn ID3DXMatrixStackImpl_MultMatrix(iface: *mut ID3DXMatrixStack, pm: *const D3DXMATRIX) -> HRESULT {
    TRACE!("iface %p, pm %p\n", iface, pm);
    let This: *mut ID3DXMatrixStackImpl = impl_from_ID3DXMatrixStack(iface);

    D3DXMatrixMultiply((*This).stack.add((*This).current as usize), (*This).stack.add((*This).current as usize), pm);

    return D3D_OK;
}

unsafe extern "system" fn ID3DXMatrixStackImpl_MultMatrixLocal(iface: *mut ID3DXMatrixStack, pm: *const D3DXMATRIX) -> HRESULT {
    TRACE!("iface %p, pm %p\n", iface, pm);
    let This: *mut ID3DXMatrixStackImpl = impl_from_ID3DXMatrixStack(iface);
    D3DXMatrixMultiply(
        (*This).stack.add((*This).current as usize),
        pm,
        (*This).stack.add((*This).current as usize),
    );
    return D3D_OK;
}

unsafe extern "system" fn ID3DXMatrixStackImpl_Pop(iface: *mut ID3DXMatrixStack) -> HRESULT {
    TRACE!("iface %p\n", iface);
    let This: *mut ID3DXMatrixStackImpl = impl_from_ID3DXMatrixStack(iface);

    if (*This).current == 0 {
        return D3D_OK;
    }

    if (*This).current <= (*This).stack_size / 4 && (*This).stack_size >= INITIAL_STACK_SIZE * 2
    {
        let mut new_size: u32;
        let mut new_stack: *mut D3DXMATRIX;

        new_size = (*This).stack_size / 2;
        new_stack = realloc(
            (*This).stack as *mut core::ffi::c_void,
            new_size as usize * core::mem::size_of::<D3DXMATRIX>(),
        ) as *mut D3DXMATRIX;
        if !new_stack.is_null() {
            (*This).stack_size = new_size;
            (*This).stack = new_stack;
        }
    }

    (*This).current -= 1;

    D3D_OK
}
unsafe extern "system" fn ID3DXMatrixStackImpl_Push(iface: *mut ID3DXMatrixStack) -> HRESULT {
    TRACE!("iface %p\n", iface);
    let mut This: *mut ID3DXMatrixStackImpl = impl_from_ID3DXMatrixStack(iface);

    if (*This).current == (*This).stack_size.wrapping_sub(1) {
        let mut new_size: c_uint;
        let mut new_stack: *mut D3DXMATRIX;

        if (*This).stack_size > UINT_MAX / 2 {
            return E_OUTOFMEMORY;
        }

        new_size = (*This).stack_size.wrapping_mul(2);
        new_stack = realloc(
            (*This).stack as *mut core::ffi::c_void,
            (new_size as usize).wrapping_mul(core::mem::size_of::<D3DXMATRIX>()),
        ) as *mut D3DXMATRIX;
        if new_stack.is_null() {
            return E_OUTOFMEMORY;
        }

        (*This).stack_size = new_size;
        (*This).stack = new_stack;
    }

    (*This).current = (*This).current.wrapping_add(1);
    *(*This).stack.offset((*This).current as isize) =
        *(*This).stack.offset((*This).current.wrapping_sub(1) as isize);

    return D3D_OK;
}
unsafe extern "system" fn ID3DXMatrixStackImpl_RotateAxis(iface: *mut ID3DXMatrixStack, pv: *const D3DXVECTOR3, angle: FLOAT) -> HRESULT {
    TRACE!("iface %p, pv %p, angle %f\n", iface, pv, angle);
    let mut temp: D3DXMATRIX = core::mem::zeroed();
    let This: *mut ID3DXMatrixStackImpl = impl_from_ID3DXMatrixStack(iface);

    D3DXMatrixRotationAxis(core::ptr::addr_of_mut!(temp), pv, angle);
    D3DXMatrixMultiply(
        (*This).stack.add((*This).current as usize),
        (*This).stack.add((*This).current as usize),
        core::ptr::addr_of_mut!(temp),
    );

    return D3D_OK;
}

unsafe extern "system" fn ID3DXMatrixStackImpl_RotateAxisLocal(iface: *mut ID3DXMatrixStack, pv: *const D3DXVECTOR3, angle: FLOAT) -> HRESULT {
    TRACE!("iface %p, pv %p, angle %f\n", iface, pv, angle);
    let mut temp: D3DXMATRIX = core::mem::zeroed();
    let This: *mut ID3DXMatrixStackImpl = impl_from_ID3DXMatrixStack(iface);

    D3DXMatrixRotationAxis(&raw mut temp, pv, angle);
    D3DXMatrixMultiply((*This).stack.add((*This).current as usize), &raw mut temp, (*This).stack.add((*This).current as usize));

    return D3D_OK;
}

unsafe extern "system" fn ID3DXMatrixStackImpl_RotateYawPitchRoll(iface: *mut ID3DXMatrixStack, x: FLOAT, y: FLOAT, z: FLOAT) -> HRESULT {
    TRACE!("iface %p, x %f, y %f, z %f\n", iface, x, y, z);
    let mut temp: D3DXMATRIX = core::mem::zeroed();
    let This: *mut ID3DXMatrixStackImpl = impl_from_ID3DXMatrixStack(iface);

    D3DXMatrixRotationYawPitchRoll(core::ptr::addr_of_mut!(temp), x, y, z);
    D3DXMatrixMultiply(
        (*This).stack.add((*This).current as usize),
        (*This).stack.add((*This).current as usize),
        core::ptr::addr_of_mut!(temp),
    );

    return D3D_OK;
}

unsafe extern "system" fn ID3DXMatrixStackImpl_RotateYawPitchRollLocal(iface: *mut ID3DXMatrixStack, x: FLOAT, y: FLOAT, z: FLOAT) -> HRESULT {
    TRACE!("iface %p, x %f, y %f, z %f\n", iface, x, y, z);
    let mut temp: D3DXMATRIX = core::mem::zeroed();
    let This: *mut ID3DXMatrixStackImpl = impl_from_ID3DXMatrixStack(iface);

    D3DXMatrixRotationYawPitchRoll(&raw mut temp, x, y, z);
    D3DXMatrixMultiply(
        (*This).stack.add((*This).current as usize),
        &raw const temp,
        (*This).stack.add((*This).current as usize),
    );

    D3D_OK
}

unsafe extern "system" fn ID3DXMatrixStackImpl_Scale(iface: *mut ID3DXMatrixStack, x: FLOAT, y: FLOAT, z: FLOAT) -> HRESULT {
    TRACE!("iface %p,x %f, y %f, z %f\n", iface, x, y, z);
    let mut temp: D3DXMATRIX = core::mem::zeroed();
    let This: *mut ID3DXMatrixStackImpl = impl_from_ID3DXMatrixStack(iface);

    D3DXMatrixScaling(&mut temp, x, y, z);
    D3DXMatrixMultiply(
        (*This).stack.add((*This).current as usize),
        (*This).stack.add((*This).current as usize),
        core::ptr::addr_of_mut!(temp),
    );

    return D3D_OK;
}

unsafe extern "system" fn ID3DXMatrixStackImpl_ScaleLocal(iface: *mut ID3DXMatrixStack, x: FLOAT, y: FLOAT, z: FLOAT) -> HRESULT {
    TRACE!("iface %p, x %f, y %f, z %f\n", iface, x, y, z);
    let mut temp: D3DXMATRIX = core::mem::zeroed();
    let This: *mut ID3DXMatrixStackImpl = impl_from_ID3DXMatrixStack(iface);

    D3DXMatrixScaling(&raw mut temp, x, y, z);
    D3DXMatrixMultiply(
        (*This).stack.offset((*This).current as isize),
        &raw mut temp,
        (*This).stack.offset((*This).current as isize),
    );

    return D3D_OK;
}

unsafe extern "system" fn ID3DXMatrixStackImpl_Translate(iface: *mut ID3DXMatrixStack, x: FLOAT, y: FLOAT, z: FLOAT) -> HRESULT {
    TRACE!("iface %p, x %f, y %f, z %f\n", iface, x, y, z);
    let mut temp: D3DXMATRIX = core::mem::zeroed();
    let This: *mut ID3DXMatrixStackImpl = impl_from_ID3DXMatrixStack(iface);

    D3DXMatrixTranslation(&mut temp, x, y, z);
    D3DXMatrixMultiply(
        (*This).stack.offset((*This).current as isize) as *mut D3DXMATRIX,
        (*This).stack.offset((*This).current as isize) as *mut D3DXMATRIX,
        &mut temp,
    );

    return D3D_OK;
}
unsafe extern "system" fn ID3DXMatrixStackImpl_TranslateLocal(iface: *mut ID3DXMatrixStack, x: FLOAT, y: FLOAT, z: FLOAT) -> HRESULT {
    TRACE!("iface %p, x %f, y %f, z %f\n", iface, x, y, z);
    let mut temp: D3DXMATRIX = core::mem::zeroed();
    let This: *mut ID3DXMatrixStackImpl = impl_from_ID3DXMatrixStack(iface);

    D3DXMatrixTranslation(&raw mut temp, x, y, z);
    D3DXMatrixMultiply(
        (*This).stack.offset((*This).current as isize),
        &raw mut temp,
        (*This).stack.offset((*This).current as isize),
    );

    return D3D_OK;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCreateMatrixStack(flags: DWORD, stack: *mut *mut ID3DXMatrixStack) -> HRESULT {
    TRACE!("flags %#lx, stack %p.\n", flags, stack);
    let mut object: *mut ID3DXMatrixStackImpl;

    object = calloc(1, core::mem::size_of::<ID3DXMatrixStackImpl>()) as *mut ID3DXMatrixStackImpl;
    if object.is_null() {
        *stack = core::ptr::null_mut();
        return E_OUTOFMEMORY;
    }
    (*object).ID3DXMatrixStack_iface.lpVtbl = core::ptr::addr_of!(ID3DXMatrixStack_Vtbl) as *const ID3DXMatrixStackVtbl;
    (*object).ref_ = 1;

    (*object).stack = malloc((INITIAL_STACK_SIZE as usize).wrapping_mul(core::mem::size_of::<D3DXMATRIX>())) as *mut D3DXMATRIX;
    if (*object).stack.is_null() {
        free(object as *mut core::ffi::c_void);
        *stack = core::ptr::null_mut();
        return E_OUTOFMEMORY;
    }

    (*object).current = 0;
    (*object).stack_size = INITIAL_STACK_SIZE;
    D3DXMatrixIdentity((*object).stack.add(0));

    *stack = core::ptr::addr_of_mut!((*object).ID3DXMatrixStack_iface) as *mut ID3DXMatrixStack;
    return D3D_OK;
}
#[no_mangle]
pub unsafe extern "system" fn D3DXPlaneFromPointNormal(pout: *mut D3DXPLANE, pvpoint: *const D3DXVECTOR3, pvnormal: *const D3DXVECTOR3) -> *mut D3DXPLANE {
    TRACE!("pout %p, pvpoint %p, pvnormal %p\n", pout, pvpoint, pvnormal);
    (*pout).a = (*pvnormal).x;
    (*pout).b = (*pvnormal).y;
    (*pout).c = (*pvnormal).z;
    (*pout).d = -D3DXVec3Dot(pvpoint, pvnormal);
    return pout;
}
#[no_mangle]
pub unsafe extern "system" fn D3DXPlaneFromPoints(pout: *mut D3DXPLANE, pv1: *const D3DXVECTOR3, pv2: *const D3DXVECTOR3, pv3: *const D3DXVECTOR3) -> *mut D3DXPLANE {
    TRACE!("pout %p, pv1 %p, pv2 %p, pv3 %p\n", pout, pv1, pv2, pv3);
    let _rustconv_fact = core::mem::size_of::<D3DXPLANE>();
    let mut edge1: D3DXVECTOR3 = core::mem::zeroed();
    let mut edge2: D3DXVECTOR3 = core::mem::zeroed();
    let mut normal: D3DXVECTOR3 = core::mem::zeroed();
    let mut Nnormal: D3DXVECTOR3 = core::mem::zeroed();
    edge1.x = 0.0f32;
    edge1.y = 0.0f32;
    edge1.z = 0.0f32;
    edge2.x = 0.0f32;
    edge2.y = 0.0f32;
    edge2.z = 0.0f32;
    D3DXVec3Subtract(&raw mut edge1, pv2, pv1);
    D3DXVec3Subtract(&raw mut edge2, pv3, pv1);
    D3DXVec3Cross(&raw mut normal, &raw mut edge1, &raw mut edge2);
    D3DXVec3Normalize(&raw mut Nnormal, &raw mut normal);
    D3DXPlaneFromPointNormal(pout, pv1, &raw mut Nnormal);
    return pout;
}
#[no_mangle]
pub unsafe extern "system" fn D3DXPlaneIntersectLine(
    pout: *mut D3DXVECTOR3,
    pp: *const D3DXPLANE,
    pv1: *const D3DXVECTOR3,
    pv2: *const D3DXVECTOR3,
) -> *mut D3DXVECTOR3 {
    TRACE!("pout %p, pp %p, pv1 %p, pv2 %p\n", pout, pp, pv1, pv2);
    let mut direction: D3DXVECTOR3 = core::mem::zeroed();
    let mut normal: D3DXVECTOR3 = core::mem::zeroed();
    let mut dot: FLOAT;
    let mut temp: FLOAT;

    normal.x = (*pp).a;
    normal.y = (*pp).b;
    normal.z = (*pp).c;
    direction.x = (*pv2).x - (*pv1).x;
    direction.y = (*pv2).y - (*pv1).y;
    direction.z = (*pv2).z - (*pv1).z;
    dot = D3DXVec3Dot(&raw mut normal, &raw mut direction);
    if dot == 0.0 {
        return core::ptr::null_mut();
    }
    temp = ((*pp).d + D3DXVec3Dot(&raw mut normal, pv1)) / dot;
    (*pout).x = (*pv1).x - temp * direction.x;
    (*pout).y = (*pv1).y - temp * direction.y;
    (*pout).z = (*pv1).z - temp * direction.z;
    pout
}
#[no_mangle]
pub unsafe extern "system" fn D3DXPlaneNormalize(out: *mut D3DXPLANE, p: *const D3DXPLANE) -> *mut D3DXPLANE {
    TRACE!("out %p, p %p\n", out, p);
    let mut norm: FLOAT;

    norm = sqrtf((*p).a * (*p).a + (*p).b * (*p).b + (*p).c * (*p).c);
    if norm != 0.0 {
        (*out).a = (*p).a / norm;
        (*out).b = (*p).b / norm;
        (*out).c = (*p).c / norm;
        (*out).d = (*p).d / norm;
    } else {
        (*out).a = 0.0f32;
        (*out).b = 0.0f32;
        (*out).c = 0.0f32;
        (*out).d = 0.0f32;
    }

    out
}
#[no_mangle]
pub unsafe extern "system" fn D3DXPlaneTransform(pout: *mut D3DXPLANE, pplane: *const D3DXPLANE, pm: *const D3DXMATRIX) -> *mut D3DXPLANE {
    TRACE!("pout %p, pplane %p, pm %p\n", pout, pplane, pm);
    let plane = *pplane;

    (*pout).a = (*pm).__bindgen_anon_1.m[0 as usize][0 as usize] * plane.a + (*pm).__bindgen_anon_1.m[1 as usize][0 as usize] * plane.b + (*pm).__bindgen_anon_1.m[2 as usize][0 as usize] * plane.c + (*pm).__bindgen_anon_1.m[3 as usize][0 as usize] * plane.d;
    (*pout).b = (*pm).__bindgen_anon_1.m[0 as usize][1 as usize] * plane.a + (*pm).__bindgen_anon_1.m[1 as usize][1 as usize] * plane.b + (*pm).__bindgen_anon_1.m[2 as usize][1 as usize] * plane.c + (*pm).__bindgen_anon_1.m[3 as usize][1 as usize] * plane.d;
    (*pout).c = (*pm).__bindgen_anon_1.m[0 as usize][2 as usize] * plane.a + (*pm).__bindgen_anon_1.m[1 as usize][2 as usize] * plane.b + (*pm).__bindgen_anon_1.m[2 as usize][2 as usize] * plane.c + (*pm).__bindgen_anon_1.m[3 as usize][2 as usize] * plane.d;
    (*pout).d = (*pm).__bindgen_anon_1.m[0 as usize][3 as usize] * plane.a + (*pm).__bindgen_anon_1.m[1 as usize][3 as usize] * plane.b + (*pm).__bindgen_anon_1.m[2 as usize][3 as usize] * plane.c + (*pm).__bindgen_anon_1.m[3 as usize][3 as usize] * plane.d;
    return pout;
}
#[no_mangle]
pub unsafe extern "system" fn D3DXPlaneTransformArray(out: *mut D3DXPLANE, outstride: UINT, in_0: *const D3DXPLANE, instride: UINT, matrix: *const D3DXMATRIX, elements: UINT) -> *mut D3DXPLANE {
    TRACE!("out %p, outstride %u, in %p, instride %u, matrix %p, elements %u\n", out, outstride, in_0, instride, matrix, elements);
    let mut i: UINT = 0;
    i = 0;
    while i < elements {
        D3DXPlaneTransform(
            (out as *mut core::ffi::c_char).offset(outstride.wrapping_mul(i) as isize) as *mut D3DXPLANE,
            (in_0 as *const core::ffi::c_char).offset(instride.wrapping_mul(i) as isize) as *const D3DXPLANE,
            matrix,
        );
        i = i.wrapping_add(1);
    }
    return out;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXQuaternionBaryCentric(
    pout: *mut D3DXQUATERNION,
    pq1: *const D3DXQUATERNION,
    pq2: *const D3DXQUATERNION,
    pq3: *const D3DXQUATERNION,
    f: FLOAT,
    g: FLOAT,
) -> *mut D3DXQUATERNION {
    TRACE!("pout %p, pq1 %p, pq2 %p, pq3 %p, f %f, g %f\n", pout, pq1, pq2, pq3, f, g);
    let mut temp1: D3DXQUATERNION = core::mem::zeroed();
    let mut temp2: D3DXQUATERNION = core::mem::zeroed();
    D3DXQuaternionSlerp(
        pout,
        D3DXQuaternionSlerp(&raw mut temp1, pq1, pq2, f + g),
        D3DXQuaternionSlerp(&raw mut temp2, pq1, pq3, f + g),
        g / (f + g),
    );
    return pout;
}
#[no_mangle]
pub unsafe extern "system" fn D3DXQuaternionExp(out: *mut D3DXQUATERNION, q: *const D3DXQUATERNION) -> *mut D3DXQUATERNION {
    TRACE!("out %p, q %p\n", out, q);
    let mut norm: FLOAT;
    norm = sqrtf((*q).x * (*q).x + (*q).y * (*q).y + (*q).z * (*q).z);
    if norm != 0.0 {
        (*out).x = sinf(norm) * (*q).x / norm;
        (*out).y = sinf(norm) * (*q).y / norm;
        (*out).z = sinf(norm) * (*q).z / norm;
        (*out).w = cosf(norm);
    } else {
        (*out).x = 0.0;
        (*out).y = 0.0;
        (*out).z = 0.0;
        (*out).w = 1.0;
    }
    return out;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXQuaternionInverse(pout: *mut D3DXQUATERNION, pq: *const D3DXQUATERNION) -> *mut D3DXQUATERNION {
    TRACE!("pout %p, pq %p\n", pout, pq);
    let mut norm: FLOAT;

    norm = D3DXQuaternionLengthSq(pq);

    (*pout).x = -(*pq).x / norm;
    (*pout).y = -(*pq).y / norm;
    (*pout).z = -(*pq).z / norm;
    (*pout).w = (*pq).w / norm;
    return pout;
}
#[no_mangle]
pub unsafe extern "system" fn D3DXQuaternionLn(out: *mut D3DXQUATERNION, q: *const D3DXQUATERNION) -> *mut D3DXQUATERNION {
    TRACE!("out %p, q %p\n", out, q);
    let mut t: FLOAT;
    if (*q).w >= 1.0f32 || (*q).w == -1.0f32 {
        t = 1.0f32 as FLOAT;
    } else {
        t = (acosf((*q).w as ::core::ffi::c_float)
            / sqrtf(1.0f32 - (*q).w * (*q).w)) as FLOAT;
    }
    (*out).x = t * (*q).x;
    (*out).y = t * (*q).y;
    (*out).z = t * (*q).z;
    (*out).w = 0.0f32 as FLOAT;
    out
}
#[no_mangle]
pub unsafe extern "system" fn D3DXQuaternionMultiply(
    pout: *mut D3DXQUATERNION,
    pq1: *const D3DXQUATERNION,
    pq2: *const D3DXQUATERNION,
) -> *mut D3DXQUATERNION {
    TRACE!("pout %p, pq1 %p, pq2 %p\n", pout, pq1, pq2);
    let mut out: D3DXQUATERNION = D3DXQUATERNION {
        x: 0.0,
        y: 0.0,
        z: 0.0,
        w: 0.0,
    };
    out.x = (*pq2).w * (*pq1).x + (*pq2).x * (*pq1).w + (*pq2).y * (*pq1).z - (*pq2).z * (*pq1).y;
    out.y = (*pq2).w * (*pq1).y - (*pq2).x * (*pq1).z + (*pq2).y * (*pq1).w + (*pq2).z * (*pq1).x;
    out.z = (*pq2).w * (*pq1).z + (*pq2).x * (*pq1).y - (*pq2).y * (*pq1).x + (*pq2).z * (*pq1).w;
    out.w = (*pq2).w * (*pq1).w - (*pq2).x * (*pq1).x - (*pq2).y * (*pq1).y - (*pq2).z * (*pq1).z;
    *pout = out;
    pout as *mut D3DXQUATERNION
}
#[no_mangle]
pub unsafe extern "system" fn D3DXQuaternionNormalize(out: *mut D3DXQUATERNION, q: *const D3DXQUATERNION) -> *mut D3DXQUATERNION {
    TRACE!("out %p, q %p\n", out, q);
    let mut norm: FLOAT;

    norm = D3DXQuaternionLength(q);

    (*out).x = (*q).x / norm;
    (*out).y = (*q).y / norm;
    (*out).z = (*q).z / norm;
    (*out).w = (*q).w / norm;

    return out;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXQuaternionRotationAxis(out: *mut D3DXQUATERNION, v: *const D3DXVECTOR3, angle: FLOAT) -> *mut D3DXQUATERNION {
    TRACE!("out %p, v %p, angle %f\n", out, v, angle);
    let mut temp: D3DXVECTOR3 = core::mem::zeroed();

    D3DXVec3Normalize(&raw mut temp, v);

    (*out).x = sinf(angle / 2.0f32) * temp.x;
    (*out).y = sinf(angle / 2.0f32) * temp.y;
    (*out).z = sinf(angle / 2.0f32) * temp.z;
    (*out).w = cosf(angle / 2.0f32);

    out
}
#[no_mangle]
pub unsafe extern "system" fn D3DXQuaternionRotationMatrix(
    out: *mut D3DXQUATERNION,
    m: *const D3DXMATRIX,
) -> *mut D3DXQUATERNION {
    TRACE!("out %p, m %p\n", out, m);
    let mut s: FLOAT = 0.0;
    let mut trace: FLOAT = 0.0;

    trace = (*m).__bindgen_anon_1.m[0 as usize][0 as usize]
        + (*m).__bindgen_anon_1.m[1 as usize][1 as usize]
        + (*m).__bindgen_anon_1.m[2 as usize][2 as usize]
        + 1.0f32;
    if trace > 1.0f32 {
        s = 2.0f32 * sqrtf(trace);
        (*out).x = ((*m).__bindgen_anon_1.m[1 as usize][2 as usize]
            - (*m).__bindgen_anon_1.m[2 as usize][1 as usize])
            / s;
        (*out).y = ((*m).__bindgen_anon_1.m[2 as usize][0 as usize]
            - (*m).__bindgen_anon_1.m[0 as usize][2 as usize])
            / s;
        (*out).z = ((*m).__bindgen_anon_1.m[0 as usize][1 as usize]
            - (*m).__bindgen_anon_1.m[1 as usize][0 as usize])
            / s;
        (*out).w = 0.25f32 * s;
    } else {
        let mut i: i32;
        let mut maxi: i32 = 0 as i32;

        i = 1 as i32;
        while i < 3 as i32 {
            if (*m).__bindgen_anon_1.m[i as usize][i as usize]
                > (*m).__bindgen_anon_1.m[maxi as usize][maxi as usize]
            {
                maxi = i;
            }
            i += 1;
        }

        if maxi == 0 as i32 {
            s = 2.0f32
                * sqrtf(
                    1.0f32
                        + (*m).__bindgen_anon_1.m[0 as usize][0 as usize]
                        - (*m).__bindgen_anon_1.m[1 as usize][1 as usize]
                        - (*m).__bindgen_anon_1.m[2 as usize][2 as usize],
                );
            (*out).x = 0.25f32 * s;
            (*out).y = ((*m).__bindgen_anon_1.m[0 as usize][1 as usize]
                + (*m).__bindgen_anon_1.m[1 as usize][0 as usize])
                / s;
            (*out).z = ((*m).__bindgen_anon_1.m[0 as usize][2 as usize]
                + (*m).__bindgen_anon_1.m[2 as usize][0 as usize])
                / s;
            (*out).w = ((*m).__bindgen_anon_1.m[1 as usize][2 as usize]
                - (*m).__bindgen_anon_1.m[2 as usize][1 as usize])
                / s;
        } else if maxi == 1 as i32 {
            s = 2.0f32
                * sqrtf(
                    1.0f32
                        + (*m).__bindgen_anon_1.m[1 as usize][1 as usize]
                        - (*m).__bindgen_anon_1.m[0 as usize][0 as usize]
                        - (*m).__bindgen_anon_1.m[2 as usize][2 as usize],
                );
            (*out).x = ((*m).__bindgen_anon_1.m[0 as usize][1 as usize]
                + (*m).__bindgen_anon_1.m[1 as usize][0 as usize])
                / s;
            (*out).y = 0.25f32 * s;
            (*out).z = ((*m).__bindgen_anon_1.m[1 as usize][2 as usize]
                + (*m).__bindgen_anon_1.m[2 as usize][1 as usize])
                / s;
            (*out).w = ((*m).__bindgen_anon_1.m[2 as usize][0 as usize]
                - (*m).__bindgen_anon_1.m[0 as usize][2 as usize])
                / s;
        } else if maxi == 2 as i32 {
            s = 2.0f32
                * sqrtf(
                    1.0f32
                        + (*m).__bindgen_anon_1.m[2 as usize][2 as usize]
                        - (*m).__bindgen_anon_1.m[0 as usize][0 as usize]
                        - (*m).__bindgen_anon_1.m[1 as usize][1 as usize],
                );
            (*out).x = ((*m).__bindgen_anon_1.m[0 as usize][2 as usize]
                + (*m).__bindgen_anon_1.m[2 as usize][0 as usize])
                / s;
            (*out).y = ((*m).__bindgen_anon_1.m[1 as usize][2 as usize]
                + (*m).__bindgen_anon_1.m[2 as usize][1 as usize])
                / s;
            (*out).z = 0.25f32 * s;
            (*out).w = ((*m).__bindgen_anon_1.m[0 as usize][1 as usize]
                - (*m).__bindgen_anon_1.m[1 as usize][0 as usize])
                / s;
        }
    }

    return out;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXQuaternionRotationYawPitchRoll(out: *mut D3DXQUATERNION, yaw: FLOAT, pitch: FLOAT, roll: FLOAT) -> *mut D3DXQUATERNION {
    TRACE!("out %p, yaw %f, pitch %f, roll %f\n", out, yaw, pitch, roll);
    let syaw: FLOAT;
    let cyaw: FLOAT;
    let spitch: FLOAT;
    let cpitch: FLOAT;
    let sroll: FLOAT;
    let croll: FLOAT;

    syaw = sinf(yaw / 2.0f32);
    cyaw = cosf(yaw / 2.0f32);
    spitch = sinf(pitch / 2.0f32);
    cpitch = cosf(pitch / 2.0f32);
    sroll = sinf(roll / 2.0f32);
    croll = cosf(roll / 2.0f32);

    (*out).x = syaw * cpitch * sroll + cyaw * spitch * croll;
    (*out).y = syaw * cpitch * croll - cyaw * spitch * sroll;
    (*out).z = cyaw * cpitch * sroll - syaw * spitch * croll;
    (*out).w = cyaw * cpitch * croll + syaw * spitch * sroll;

    out
}
#[no_mangle]
pub unsafe extern "system" fn D3DXQuaternionSlerp(
    out: *mut D3DXQUATERNION,
    q1: *const D3DXQUATERNION,
    q2: *const D3DXQUATERNION,
    mut t: FLOAT,
) -> *mut D3DXQUATERNION {
    TRACE!("out %p, q1 %p, q2 %p, t %f\n", out, q1, q2, t);
    let mut dot: FLOAT;
    let mut temp: FLOAT;

    temp = 1.0f32 - t;
    dot = D3DXQuaternionDot(q1, q2);
    if dot < 0.0f32 {
        t = -t;
        dot = -dot;
    }

    if 1.0f32 - dot > 0.001f32 {
        let theta: FLOAT = acosf(dot);

        temp = sinf(theta * temp) / sinf(theta);
        t = sinf(theta * t) / sinf(theta);
    }

    (*out).x = temp * (*q1).x + t * (*q2).x;
    (*out).y = temp * (*q1).y + t * (*q2).y;
    (*out).z = temp * (*q1).z + t * (*q2).z;
    (*out).w = temp * (*q1).w + t * (*q2).w;

    out
}

#[no_mangle]
pub unsafe extern "system" fn D3DXQuaternionSquad(
    pout: *mut D3DXQUATERNION,
    pq1: *const D3DXQUATERNION,
    pq2: *const D3DXQUATERNION,
    pq3: *const D3DXQUATERNION,
    pq4: *const D3DXQUATERNION,
    t: FLOAT,
) -> *mut D3DXQUATERNION {
    TRACE!("pout %p, pq1 %p, pq2 %p, pq3 %p, pq4 %p, t %f\n", pout, pq1, pq2, pq3, pq4, t);
    let mut temp1: D3DXQUATERNION = core::mem::zeroed();
    let mut temp2: D3DXQUATERNION = core::mem::zeroed();

    D3DXQuaternionSlerp(
        pout,
        D3DXQuaternionSlerp(core::ptr::addr_of_mut!(temp1), pq1, pq4, t),
        D3DXQuaternionSlerp(core::ptr::addr_of_mut!(temp2), pq2, pq3, t),
        2.0f32 * t * (1.0f32 - t),
    );
    return pout;
}
unsafe extern "C" fn add_diff(q1: *const D3DXQUATERNION, q2: *const D3DXQUATERNION, add: FLOAT) -> D3DXQUATERNION {
    let mut temp: D3DXQUATERNION = core::mem::zeroed();

    temp.x = (*q1).x + add * (*q2).x;
    temp.y = (*q1).y + add * (*q2).y;
    temp.z = (*q1).z + add * (*q2).z;
    temp.w = (*q1).w + add * (*q2).w;

    temp
}

#[no_mangle]
pub unsafe extern "system" fn D3DXQuaternionSquadSetup(
    paout: *mut D3DXQUATERNION,
    pbout: *mut D3DXQUATERNION,
    pcout: *mut D3DXQUATERNION,
    pq0: *const D3DXQUATERNION,
    pq1: *const D3DXQUATERNION,
    pq2: *const D3DXQUATERNION,
    pq3: *const D3DXQUATERNION,
) {
    TRACE!("paout %p, pbout %p, pcout %p, pq0 %p, pq1 %p, pq2 %p, pq3 %p\n", paout, pbout, pcout, pq0, pq1, pq2, pq3);
    let mut q: D3DXQUATERNION = core::mem::zeroed();
    let mut temp1: D3DXQUATERNION = core::mem::zeroed();
    let mut temp2: D3DXQUATERNION = core::mem::zeroed();
    let mut temp3: D3DXQUATERNION = core::mem::zeroed();
    let mut zero: D3DXQUATERNION = core::mem::zeroed();
    let mut aout: D3DXQUATERNION = core::mem::zeroed();
    let mut cout: D3DXQUATERNION = core::mem::zeroed();

    zero.x = 0.0f32 as FLOAT;
    zero.y = 0.0f32 as FLOAT;
    zero.z = 0.0f32 as FLOAT;
    zero.w = 0.0f32 as FLOAT;

    if D3DXQuaternionDot(pq0, pq1) < 0.0f32 {
        temp2 = add_diff(&raw mut zero, pq0, -1.0f32);
    } else {
        temp2 = *pq0;
    }

    if D3DXQuaternionDot(pq1, pq2) < 0.0f32 {
        cout = add_diff(&raw mut zero, pq2, -1.0f32);
    } else {
        cout = *pq2;
    }

    if D3DXQuaternionDot(&raw mut cout, pq3) < 0.0f32 {
        temp3 = add_diff(&raw mut zero, pq3, -1.0f32);
    } else {
        temp3 = *pq3;
    }

    D3DXQuaternionInverse(&raw mut temp1, pq1);
    D3DXQuaternionMultiply(&raw mut temp2, &raw mut temp1, &raw mut temp2);
    D3DXQuaternionLn(&raw mut temp2, &raw mut temp2);
    D3DXQuaternionMultiply(&raw mut q, &raw mut temp1, &raw mut cout);
    D3DXQuaternionLn(&raw mut q, &raw mut q);
    temp1 = add_diff(&raw mut temp2, &raw mut q, 1.0f32);
    temp1.x *= -0.25f32;
    temp1.y *= -0.25f32;
    temp1.z *= -0.25f32;
    temp1.w *= -0.25f32;
    D3DXQuaternionExp(&raw mut temp1, &raw mut temp1);
    D3DXQuaternionMultiply(&raw mut aout, pq1, &raw mut temp1);

    D3DXQuaternionInverse(&raw mut temp1, &raw mut cout);
    D3DXQuaternionMultiply(&raw mut temp2, &raw mut temp1, pq1);
    D3DXQuaternionLn(&raw mut temp2, &raw mut temp2);
    D3DXQuaternionMultiply(&raw mut q, &raw mut temp1, &raw mut temp3);
    D3DXQuaternionLn(&raw mut q, &raw mut q);
    temp1 = add_diff(&raw mut temp2, &raw mut q, 1.0f32);
    temp1.x *= -0.25f32;
    temp1.y *= -0.25f32;
    temp1.z *= -0.25f32;
    temp1.w *= -0.25f32;
    D3DXQuaternionExp(&raw mut temp1, &raw mut temp1);
    D3DXQuaternionMultiply(pbout, &raw mut cout, &raw mut temp1);
    *paout = aout;
    *pcout = cout;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXQuaternionToAxisAngle(pq: *const D3DXQUATERNION, paxis: *mut D3DXVECTOR3, pangle: *mut FLOAT) {
    TRACE!("pq %p, paxis %p, pangle %p\n", pq, paxis, pangle);
    if !paxis.is_null() {
        (*paxis).x = (*pq).x;
        (*paxis).y = (*pq).y;
        (*paxis).z = (*pq).z;
    }
    if !pangle.is_null() {
        *pangle = 2.0f32 * acosf((*pq).w);
    }
}
#[no_mangle]
pub unsafe extern "system" fn D3DXVec2BaryCentric(
    pout: *mut D3DXVECTOR2,
    pv1: *const D3DXVECTOR2,
    pv2: *const D3DXVECTOR2,
    pv3: *const D3DXVECTOR2,
    f: FLOAT,
    g: FLOAT,
) -> *mut D3DXVECTOR2 {
    TRACE!("pout %p, pv1 %p, pv2 %p, pv3 %p, f %f, g %f\n", pout, pv1, pv2, pv3, f, g);
    (*pout).x = (1.0f32 - f - g) * (*pv1).x + f * (*pv2).x + g * (*pv3).x;
    (*pout).y = (1.0f32 - f - g) * (*pv1).y + f * (*pv2).y + g * (*pv3).y;
    return pout as *mut D3DXVECTOR2;
}
#[no_mangle]
pub unsafe extern "system" fn D3DXVec2CatmullRom(
    pout: *mut D3DXVECTOR2,
    pv0: *const D3DXVECTOR2,
    pv1: *const D3DXVECTOR2,
    pv2: *const D3DXVECTOR2,
    pv3: *const D3DXVECTOR2,
    s: FLOAT,
) -> *mut D3DXVECTOR2 {
    TRACE!("pout %p, pv0 %p, pv1 %p, pv2 %p, pv3 %p, s %f\n", pout, pv0, pv1, pv2, pv3, s);
    (*pout).x = 0.5f32
        * (2.0f32 * (*pv1).x
            + ((*pv2).x - (*pv0).x) * s
            + (2.0f32 * (*pv0).x - 5.0f32 * (*pv1).x + 4.0f32 * (*pv2).x - (*pv3).x) * s * s
            + ((*pv3).x - 3.0f32 * (*pv2).x + 3.0f32 * (*pv1).x - (*pv0).x) * s * s * s);
    (*pout).y = 0.5f32
        * (2.0f32 * (*pv1).y
            + ((*pv2).y - (*pv0).y) * s
            + (2.0f32 * (*pv0).y - 5.0f32 * (*pv1).y + 4.0f32 * (*pv2).y - (*pv3).y) * s * s
            + ((*pv3).y - 3.0f32 * (*pv2).y + 3.0f32 * (*pv1).y - (*pv0).y) * s * s * s);
    return pout;
}
#[no_mangle]
pub unsafe extern "system" fn D3DXVec2Hermite(
    pout: *mut D3DXVECTOR2,
    pv1: *const D3DXVECTOR2,
    pt1: *const D3DXVECTOR2,
    pv2: *const D3DXVECTOR2,
    pt2: *const D3DXVECTOR2,
    s: FLOAT,
) -> *mut D3DXVECTOR2 {
    TRACE!("pout %p, pv1 %p, pt1 %p, pv2 %p, pt2 %p, s %f\n", pout, pv1, pt1, pv2, pt2, s);
    let mut h1: FLOAT;
    let mut h2: FLOAT;
    let mut h3: FLOAT;
    let mut h4: FLOAT;

    h1 = 2.0f32 * s * s * s - 3.0f32 * s * s + 1.0f32;
    h2 = s * s * s - 2.0f32 * s * s + s;
    h3 = -2.0f32 * s * s * s + 3.0f32 * s * s;
    h4 = s * s * s - s * s;

    (*pout).x = h1 * (*pv1).x + h2 * (*pt1).x + h3 * (*pv2).x + h4 * (*pt2).x;
    (*pout).y = h1 * (*pv1).y + h2 * (*pt1).y + h3 * (*pv2).y + h4 * (*pt2).y;
    return pout as *mut D3DXVECTOR2;
}
#[no_mangle]
pub unsafe extern "system" fn D3DXVec2Normalize(pout: *mut D3DXVECTOR2, pv: *const D3DXVECTOR2) -> *mut D3DXVECTOR2 {
    TRACE!("pout %p, pv %p\n", pout, pv);
    let norm: FLOAT = D3DXVec2Length(pv);
    if norm == 0.0 {
        (*pout).x = 0.0f32 as FLOAT;
        (*pout).y = 0.0f32 as FLOAT;
    } else {
        (*pout).x = (*pv).x / norm;
        (*pout).y = (*pv).y / norm;
    }
    return pout as *mut D3DXVECTOR2;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXVec2Transform(pout: *mut D3DXVECTOR4, pv: *const D3DXVECTOR2, pm: *const D3DXMATRIX) -> *mut D3DXVECTOR4 {
    TRACE!("pout %p, pv %p, pm %p\n", pout, pv, pm);
    let mut out: D3DXVECTOR4 = core::mem::zeroed();

    out.x = (*pm).__bindgen_anon_1.m[0][0] * (*pv).x + (*pm).__bindgen_anon_1.m[1][0] * (*pv).y + (*pm).__bindgen_anon_1.m[3][0];
    out.y = (*pm).__bindgen_anon_1.m[0][1] * (*pv).x + (*pm).__bindgen_anon_1.m[1][1] * (*pv).y + (*pm).__bindgen_anon_1.m[3][1];
    out.z = (*pm).__bindgen_anon_1.m[0][2] * (*pv).x + (*pm).__bindgen_anon_1.m[1][2] * (*pv).y + (*pm).__bindgen_anon_1.m[3][2];
    out.w = (*pm).__bindgen_anon_1.m[0][3] * (*pv).x + (*pm).__bindgen_anon_1.m[1][3] * (*pv).y + (*pm).__bindgen_anon_1.m[3][3];
    *pout = out;
    return pout;
}
#[no_mangle]
pub unsafe extern "system" fn D3DXVec2TransformArray(out: *mut D3DXVECTOR4, outstride: UINT, in_0: *const D3DXVECTOR2, instride: UINT, matrix: *const D3DXMATRIX, elements: UINT) -> *mut D3DXVECTOR4 {
    TRACE!("out %p, outstride %u, in %p, instride %u, matrix %p, elements %u\n", out, outstride, in_0, instride, matrix, elements);
    let mut i: UINT = 0;
    while i < elements {
        D3DXVec2Transform(
            (out as *mut u8).offset(outstride.wrapping_mul(i) as isize) as *mut D3DXVECTOR4,
            (in_0 as *const u8).offset(instride.wrapping_mul(i) as isize) as *const D3DXVECTOR2,
            matrix,
        );
        i = i.wrapping_add(1);
    }
    out
}
#[no_mangle]
pub unsafe extern "system" fn D3DXVec2TransformCoord(pout: *mut D3DXVECTOR2, pv: *const D3DXVECTOR2, pm: *const D3DXMATRIX) -> *mut D3DXVECTOR2 {
    TRACE!("pout %p, pv %p, pm %p\n", pout, pv, pm);
    let mut v: D3DXVECTOR2 = *pv;
    let mut norm: FLOAT = 0.0;

    v = *pv;
    norm = (*pm).__bindgen_anon_1.m[0][3] * (*pv).x + (*pm).__bindgen_anon_1.m[1][3] * (*pv).y + (*pm).__bindgen_anon_1.m[3][3];

    (*pout).x = ((*pm).__bindgen_anon_1.m[0][0] * v.x + (*pm).__bindgen_anon_1.m[1][0] * v.y + (*pm).__bindgen_anon_1.m[3][0]) / norm;
    (*pout).y = ((*pm).__bindgen_anon_1.m[0][1] * v.x + (*pm).__bindgen_anon_1.m[1][1] * v.y + (*pm).__bindgen_anon_1.m[3][1]) / norm;

    return pout;
}
#[no_mangle]
pub unsafe extern "system" fn D3DXVec2TransformCoordArray(out: *mut D3DXVECTOR2, outstride: UINT, in_0: *const D3DXVECTOR2, instride: UINT, matrix: *const D3DXMATRIX, elements: UINT) -> *mut D3DXVECTOR2 {
    TRACE!("out %p, outstride %u, in %p, instride %u, matrix %p, elements %u\n", out, outstride, in_0, instride, matrix, elements);
    let mut i: UINT = 0;
    while i < elements {
        D3DXVec2TransformCoord(
            (out as *mut core::ffi::c_char).offset(outstride.wrapping_mul(i) as isize) as *mut D3DXVECTOR2,
            (in_0 as *const core::ffi::c_char).offset(instride.wrapping_mul(i) as isize) as *const D3DXVECTOR2,
            matrix,
        );
        i = i.wrapping_add(1);
    }
    return out;
}
#[no_mangle]
pub unsafe extern "system" fn D3DXVec2TransformNormal(
    pout: *mut D3DXVECTOR2,
    pv: *const D3DXVECTOR2,
    pm: *const D3DXMATRIX,
) -> *mut D3DXVECTOR2 {
    TRACE!("pout %p, pv %p, pm %p\n", pout, pv, pm);
    let v = *pv;

    (*pout).x = (*pm).__bindgen_anon_1.m[0][0] * v.x
        + (*pm).__bindgen_anon_1.m[1][0] * v.y;
    (*pout).y = (*pm).__bindgen_anon_1.m[0][1] * v.x
        + (*pm).__bindgen_anon_1.m[1][1] * v.y;
    return pout;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXVec2TransformNormalArray(
    out: *mut D3DXVECTOR2,
    outstride: UINT,
    in_0: *const D3DXVECTOR2,
    instride: UINT,
    matrix: *const D3DXMATRIX,
    elements: UINT,
) -> *mut D3DXVECTOR2 {
    TRACE!("out %p, outstride %u, in %p, instride %u, matrix %p, elements %u\n", out, outstride, in_0, instride, matrix, elements);
    let mut i: UINT = 0;
    while i < elements {
        D3DXVec2TransformNormal(
            (out as *mut ::core::ffi::c_char).offset(outstride.wrapping_mul(i) as isize)
                as *mut D3DXVECTOR2,
            (in_0 as *const ::core::ffi::c_char).offset(instride.wrapping_mul(i) as isize)
                as *const D3DXVECTOR2,
            matrix,
        );
        i = i.wrapping_add(1);
    }
    return out;
}
#[no_mangle]
pub unsafe extern "system" fn D3DXVec3BaryCentric(
    pout: *mut D3DXVECTOR3,
    pv1: *const D3DXVECTOR3,
    pv2: *const D3DXVECTOR3,
    pv3: *const D3DXVECTOR3,
    f: FLOAT,
    g: FLOAT,
) -> *mut D3DXVECTOR3 {
    TRACE!("pout %p, pv1 %p, pv2 %p, pv3 %p, f %f, g %f\n", pout, pv1, pv2, pv3, f, g);
    (*pout).x = (1.0f32 - f - g) * (*pv1).x + f * (*pv2).x + g * (*pv3).x;
    (*pout).y = (1.0f32 - f - g) * (*pv1).y + f * (*pv2).y + g * (*pv3).y;
    (*pout).z = (1.0f32 - f - g) * (*pv1).z + f * (*pv2).z + g * (*pv3).z;
    return pout;
}
#[no_mangle]
pub unsafe extern "system" fn D3DXVec3CatmullRom(
    pout: *mut D3DXVECTOR3,
    pv0: *const D3DXVECTOR3,
    pv1: *const D3DXVECTOR3,
    pv2: *const D3DXVECTOR3,
    pv3: *const D3DXVECTOR3,
    s: FLOAT,
) -> *mut D3DXVECTOR3 {
    TRACE!("pout %p, pv0 %p, pv1 %p, pv2 %p, pv3 %p, s %f\n", pout, pv0, pv1, pv2, pv3, s);
    (*pout).x = 0.5f32
        * (2.0f32 * (*pv1).x
            + ((*pv2).x - (*pv0).x) * s
            + (2.0f32 * (*pv0).x - 5.0f32 * (*pv1).x + 4.0f32 * (*pv2).x - (*pv3).x) * s * s
            + ((*pv3).x - 3.0f32 * (*pv2).x + 3.0f32 * (*pv1).x - (*pv0).x) * s * s * s);
    (*pout).y = 0.5f32
        * (2.0f32 * (*pv1).y
            + ((*pv2).y - (*pv0).y) * s
            + (2.0f32 * (*pv0).y - 5.0f32 * (*pv1).y + 4.0f32 * (*pv2).y - (*pv3).y) * s * s
            + ((*pv3).y - 3.0f32 * (*pv2).y + 3.0f32 * (*pv1).y - (*pv0).y) * s * s * s);
    (*pout).z = 0.5f32
        * (2.0f32 * (*pv1).z
            + ((*pv2).z - (*pv0).z) * s
            + (2.0f32 * (*pv0).z - 5.0f32 * (*pv1).z + 4.0f32 * (*pv2).z - (*pv3).z) * s * s
            + ((*pv3).z - 3.0f32 * (*pv2).z + 3.0f32 * (*pv1).z - (*pv0).z) * s * s * s);
    return pout as *mut D3DXVECTOR3;
}
#[no_mangle]
pub unsafe extern "system" fn D3DXVec3Hermite(
    pout: *mut D3DXVECTOR3,
    pv1: *const D3DXVECTOR3,
    pt1: *const D3DXVECTOR3,
    pv2: *const D3DXVECTOR3,
    pt2: *const D3DXVECTOR3,
    s: FLOAT,
) -> *mut D3DXVECTOR3 {
    TRACE!("pout %p, pv1 %p, pt1 %p, pv2 %p, pt2 %p, s %f\n", pout, pv1, pt1, pv2, pt2, s);
    let mut h1: FLOAT;
    let mut h2: FLOAT;
    let mut h3: FLOAT;
    let mut h4: FLOAT;

    h1 = 2.0f32 * s * s * s - 3.0f32 * s * s + 1.0f32;
    h2 = s * s * s - 2.0f32 * s * s + s;
    h3 = -2.0f32 * s * s * s + 3.0f32 * s * s;
    h4 = s * s * s - s * s;

    (*pout).x = h1 * (*pv1).x + h2 * (*pt1).x + h3 * (*pv2).x + h4 * (*pt2).x;
    (*pout).y = h1 * (*pv1).y + h2 * (*pt1).y + h3 * (*pv2).y + h4 * (*pt2).y;
    (*pout).z = h1 * (*pv1).z + h2 * (*pt1).z + h3 * (*pv2).z + h4 * (*pt2).z;
    return pout as *mut D3DXVECTOR3;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXVec3Normalize(pout: *mut D3DXVECTOR3, pv: *const D3DXVECTOR3) -> *mut D3DXVECTOR3 {
    TRACE!("pout %p, pv %p\n", pout, pv);
    let norm: FLOAT;
    norm = D3DXVec3Length(pv);
    if norm == 0.0 {
        (*pout).x = 0.0f32;
        (*pout).y = 0.0f32;
        (*pout).z = 0.0f32;
    } else {
        (*pout).x = (*pv).x / norm;
        (*pout).y = (*pv).y / norm;
        (*pout).z = (*pv).z / norm;
    }
    pout as *mut D3DXVECTOR3
}
#[no_mangle]
pub unsafe extern "system" fn D3DXVec3Project(
    pout: *mut D3DXVECTOR3,
    pv: *const D3DXVECTOR3,
    pviewport: *const D3DVIEWPORT9,
    pprojection: *const D3DXMATRIX,
    pview: *const D3DXMATRIX,
    pworld: *const D3DXMATRIX,
) -> *mut D3DXVECTOR3 {
    TRACE!("pout %p, pv %p, pviewport %p, pprojection %p, pview %p, pworld %p\n", pout, pv, pviewport, pprojection, pview, pworld);
    let mut m: D3DXMATRIX = core::mem::zeroed();

    D3DXMatrixIdentity(core::ptr::addr_of_mut!(m));
    if !pworld.is_null() {
        D3DXMatrixMultiply(core::ptr::addr_of_mut!(m), core::ptr::addr_of_mut!(m), pworld);
    }
    if !pview.is_null() {
        D3DXMatrixMultiply(core::ptr::addr_of_mut!(m), core::ptr::addr_of_mut!(m), pview);
    }
    if !pprojection.is_null() {
        D3DXMatrixMultiply(core::ptr::addr_of_mut!(m), core::ptr::addr_of_mut!(m), pprojection);
    }

    D3DXVec3TransformCoord(pout, pv, core::ptr::addr_of_mut!(m));

    if !pviewport.is_null() {
        (*pout).x = (*pviewport).X as f32
            + (1.0f32 + (*pout).x) * (*pviewport).Width as f32 / 2.0f32;
        (*pout).y = (*pviewport).Y as f32
            + (1.0f32 - (*pout).y) * (*pviewport).Height as f32 / 2.0f32;
        (*pout).z = (*pviewport).MinZ + (*pout).z * ((*pviewport).MaxZ - (*pviewport).MinZ);
    }
    return pout as *mut D3DXVECTOR3;
}
#[no_mangle]
pub unsafe extern "system" fn D3DXVec3ProjectArray(
    out: *mut D3DXVECTOR3,
    outstride: UINT,
    in_0: *const D3DXVECTOR3,
    instride: UINT,
    viewport: *const D3DVIEWPORT9,
    projection: *const D3DXMATRIX,
    view: *const D3DXMATRIX,
    world: *const D3DXMATRIX,
    elements: UINT,
) -> *mut D3DXVECTOR3 {
    TRACE!("out %p, outstride %u, in %p, instride %u, viewport %p, projection %p, view %p, world %p, elements %u\n",
        out, outstride, in_0, instride, viewport, projection, view, world, elements);
    let mut i: UINT = 0;
    while i < elements {
        D3DXVec3Project(
            (out as *mut core::ffi::c_char).offset(outstride.wrapping_mul(i) as isize)
                as *mut D3DXVECTOR3,
            (in_0 as *const core::ffi::c_char).offset(instride.wrapping_mul(i) as isize)
                as *const D3DXVECTOR3,
            viewport,
            projection,
            view,
            world,
        );
        i = i.wrapping_add(1);
    }
    return out;
}
#[no_mangle]
pub unsafe extern "system" fn D3DXVec3Transform(
    pout: *mut D3DXVECTOR4,
    pv: *const D3DXVECTOR3,
    pm: *const D3DXMATRIX,
) -> *mut D3DXVECTOR4 {
    TRACE!("pout %p, pv %p, pm %p\n", pout, pv, pm);
    let mut out: D3DXVECTOR4 = core::mem::zeroed();

    out.x = (*pm).__bindgen_anon_1.m[0][0] * (*pv).x
        + (*pm).__bindgen_anon_1.m[1][0] * (*pv).y
        + (*pm).__bindgen_anon_1.m[2][0] * (*pv).z
        + (*pm).__bindgen_anon_1.m[3][0];
    out.y = (*pm).__bindgen_anon_1.m[0][1] * (*pv).x
        + (*pm).__bindgen_anon_1.m[1][1] * (*pv).y
        + (*pm).__bindgen_anon_1.m[2][1] * (*pv).z
        + (*pm).__bindgen_anon_1.m[3][1];
    out.z = (*pm).__bindgen_anon_1.m[0][2] * (*pv).x
        + (*pm).__bindgen_anon_1.m[1][2] * (*pv).y
        + (*pm).__bindgen_anon_1.m[2][2] * (*pv).z
        + (*pm).__bindgen_anon_1.m[3][2];
    out.w = (*pm).__bindgen_anon_1.m[0][3] * (*pv).x
        + (*pm).__bindgen_anon_1.m[1][3] * (*pv).y
        + (*pm).__bindgen_anon_1.m[2][3] * (*pv).z
        + (*pm).__bindgen_anon_1.m[3][3];
    *pout = out;
    return pout;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXVec3TransformArray(
    out: *mut D3DXVECTOR4,
    outstride: UINT,
    in_0: *const D3DXVECTOR3,
    instride: UINT,
    matrix: *const D3DXMATRIX,
    elements: UINT,
) -> *mut D3DXVECTOR4 {
    TRACE!("out %p, outstride %u, in %p, instride %u, matrix %p, elements %u\n", out, outstride, in_0, instride, matrix, elements);
    let mut i: UINT = 0;
    while i < elements {
        D3DXVec3Transform(
            (out as *mut core::ffi::c_char).offset(outstride.wrapping_mul(i) as isize)
                as *mut D3DXVECTOR4,
            (in_0 as *const core::ffi::c_char).offset(instride.wrapping_mul(i) as isize)
                as *const D3DXVECTOR3,
            matrix,
        );
        i = i.wrapping_add(1);
    }
    out
}
#[no_mangle]
pub unsafe extern "system" fn D3DXVec3TransformCoord(pout: *mut D3DXVECTOR3, pv: *const D3DXVECTOR3, pm: *const D3DXMATRIX) -> *mut D3DXVECTOR3 {
    TRACE!("pout %p, pv %p, pm %p\n", pout, pv, pm);
    let mut out: D3DXVECTOR3 = core::mem::zeroed();
    let mut norm: FLOAT;

    norm = (*pm).__bindgen_anon_1.m[0 as usize][3 as usize] * (*pv).x + (*pm).__bindgen_anon_1.m[1 as usize][3 as usize] * (*pv).y + (*pm).__bindgen_anon_1.m[2 as usize][3 as usize] * (*pv).z + (*pm).__bindgen_anon_1.m[3 as usize][3 as usize];

    out.x = ((*pm).__bindgen_anon_1.m[0 as usize][0 as usize] * (*pv).x + (*pm).__bindgen_anon_1.m[1 as usize][0 as usize] * (*pv).y + (*pm).__bindgen_anon_1.m[2 as usize][0 as usize] * (*pv).z + (*pm).__bindgen_anon_1.m[3 as usize][0 as usize]) / norm;
    out.y = ((*pm).__bindgen_anon_1.m[0 as usize][1 as usize] * (*pv).x + (*pm).__bindgen_anon_1.m[1 as usize][1 as usize] * (*pv).y + (*pm).__bindgen_anon_1.m[2 as usize][1 as usize] * (*pv).z + (*pm).__bindgen_anon_1.m[3 as usize][1 as usize]) / norm;
    out.z = ((*pm).__bindgen_anon_1.m[0 as usize][2 as usize] * (*pv).x + (*pm).__bindgen_anon_1.m[1 as usize][2 as usize] * (*pv).y + (*pm).__bindgen_anon_1.m[2 as usize][2 as usize] * (*pv).z + (*pm).__bindgen_anon_1.m[3 as usize][2 as usize]) / norm;

    *pout = out;

    pout as *mut D3DXVECTOR3
}
#[no_mangle]
pub unsafe extern "system" fn D3DXVec3TransformCoordArray(
    out: *mut D3DXVECTOR3,
    outstride: UINT,
    in_0: *const D3DXVECTOR3,
    instride: UINT,
    matrix: *const D3DXMATRIX,
    elements: UINT,
) -> *mut D3DXVECTOR3 {
    TRACE!("out %p, outstride %u, in %p, instride %u, matrix %p, elements %u\n", out, outstride, in_0, instride, matrix, elements);
    let mut i: UINT = 0;
    while i < elements {
        D3DXVec3TransformCoord(
            (out as *mut ::core::ffi::c_char).offset(outstride.wrapping_mul(i) as isize)
                as *mut D3DXVECTOR3,
            (in_0 as *const ::core::ffi::c_char).offset(instride.wrapping_mul(i) as isize)
                as *const D3DXVECTOR3,
            matrix,
        );
        i = i.wrapping_add(1);
    }
    out
}
#[no_mangle]
pub unsafe extern "system" fn D3DXVec3TransformNormal(
    pout: *mut D3DXVECTOR3,
    pv: *const D3DXVECTOR3,
    pm: *const D3DXMATRIX,
) -> *mut D3DXVECTOR3 {
    TRACE!("pout %p, pv %p, pm %p\n", pout, pv, pm);
    let v = *pv;

    (*pout).x = (*pm).__bindgen_anon_1.m[0][0] * v.x
        + (*pm).__bindgen_anon_1.m[1][0] * v.y
        + (*pm).__bindgen_anon_1.m[2][0] * v.z;
    (*pout).y = (*pm).__bindgen_anon_1.m[0][1] * v.x
        + (*pm).__bindgen_anon_1.m[1][1] * v.y
        + (*pm).__bindgen_anon_1.m[2][1] * v.z;
    (*pout).z = (*pm).__bindgen_anon_1.m[0][2] * v.x
        + (*pm).__bindgen_anon_1.m[1][2] * v.y
        + (*pm).__bindgen_anon_1.m[2][2] * v.z;
    return pout;
}
#[no_mangle]
pub unsafe extern "system" fn D3DXVec3TransformNormalArray(
    out: *mut D3DXVECTOR3,
    outstride: UINT,
    in_0: *const D3DXVECTOR3,
    instride: UINT,
    matrix: *const D3DXMATRIX,
    elements: UINT,
) -> *mut D3DXVECTOR3 {
    TRACE!("out %p, outstride %u, in %p, instride %u, matrix %p, elements %u\n", out, outstride, in_0, instride, matrix, elements);
    let mut i: UINT = 0;
    while i < elements {
        D3DXVec3TransformNormal(
            (out as *mut core::ffi::c_char).offset(outstride.wrapping_mul(i) as isize)
                as *mut D3DXVECTOR3,
            (in_0 as *const core::ffi::c_char).offset(instride.wrapping_mul(i) as isize)
                as *const D3DXVECTOR3,
            matrix,
        );
        i = i.wrapping_add(1);
    }
    return out as *mut D3DXVECTOR3;
}
#[no_mangle]
pub unsafe extern "system" fn D3DXVec3Unproject(
    out: *mut D3DXVECTOR3,
    v: *const D3DXVECTOR3,
    viewport: *const D3DVIEWPORT9,
    projection: *const D3DXMATRIX,
    view: *const D3DXMATRIX,
    world: *const D3DXMATRIX,
) -> *mut D3DXVECTOR3 {
    let mut m: D3DXMATRIX = core::mem::zeroed();
    WINE_TRACE!("out %p, v %p, viewport %p, projection %p, view %p, world %p.\n", out, v, viewport, projection, view, world);
    D3DXMatrixIdentity(&raw mut m);
    if !world.is_null() {
        D3DXMatrixMultiply(&raw mut m, &raw mut m, world);
    }
    if !view.is_null() {
        D3DXMatrixMultiply(&raw mut m, &raw mut m, view);
    }
    if !projection.is_null() {
        D3DXMatrixMultiply(&raw mut m, &raw mut m, projection);
    }
    D3DXMatrixInverse(&raw mut m, ::core::ptr::null_mut::<FLOAT>(), &raw mut m);

    *out = *v;
    if !viewport.is_null() {
        (*out).x = 2.0f32 * ((*out).x - (*viewport).X as ::core::ffi::c_float)
            / (*viewport).Width as ::core::ffi::c_float
            - 1.0f32;
        (*out).y = 1.0f32
            - 2.0f32 * ((*out).y - (*viewport).Y as ::core::ffi::c_float)
                / (*viewport).Height as ::core::ffi::c_float;
        (*out).z = ((*out).z - (*viewport).MinZ) / ((*viewport).MaxZ - (*viewport).MinZ);
    }
    D3DXVec3TransformCoord(out, out, &raw mut m);
    return out;
}
#[no_mangle]
pub unsafe extern "system" fn D3DXVec3UnprojectArray(
    out: *mut D3DXVECTOR3,
    outstride: UINT,
    in_0: *const D3DXVECTOR3,
    instride: UINT,
    viewport: *const D3DVIEWPORT9,
    projection: *const D3DXMATRIX,
    view: *const D3DXMATRIX,
    world: *const D3DXMATRIX,
    elements: UINT,
) -> *mut D3DXVECTOR3 {
    TRACE!("out %p, outstride %u, in %p, instride %u, viewport %p, projection %p, view %p, world %p, elements %u\n",
        out, outstride, in_0, instride, viewport, projection, view, world, elements);
    let mut i: UINT = 0;
    while i < elements {
        D3DXVec3Unproject(
            (out as *mut u8).offset(outstride.wrapping_mul(i) as isize) as *mut D3DXVECTOR3,
            (in_0 as *const u8).offset(instride.wrapping_mul(i) as isize) as *const D3DXVECTOR3,
            viewport,
            projection,
            view,
            world,
        );
        i = i.wrapping_add(1);
    }
    return out;
}
#[no_mangle]
pub unsafe extern "system" fn D3DXVec4BaryCentric(pout: *mut D3DXVECTOR4, pv1: *const D3DXVECTOR4, pv2: *const D3DXVECTOR4, pv3: *const D3DXVECTOR4, f: FLOAT, g: FLOAT) -> *mut D3DXVECTOR4 {
    TRACE!("pout %p, pv1 %p, pv2 %p, pv3 %p, f %f, g %f\n", pout, pv1, pv2, pv3, f, g);
    (*pout).x = (1.0f32 - f - g) * (*pv1).x + f * (*pv2).x + g * (*pv3).x;
    (*pout).y = (1.0f32 - f - g) * (*pv1).y + f * (*pv2).y + g * (*pv3).y;
    (*pout).z = (1.0f32 - f - g) * (*pv1).z + f * (*pv2).z + g * (*pv3).z;
    (*pout).w = (1.0f32 - f - g) * (*pv1).w + f * (*pv2).w + g * (*pv3).w;
    pout
}

#[no_mangle]
pub unsafe extern "system" fn D3DXVec4CatmullRom(
    pout: *mut D3DXVECTOR4,
    pv0: *const D3DXVECTOR4,
    pv1: *const D3DXVECTOR4,
    pv2: *const D3DXVECTOR4,
    pv3: *const D3DXVECTOR4,
    s: FLOAT,
) -> *mut D3DXVECTOR4 {
    TRACE!("pout %p, pv0 %p, pv1 %p, pv2 %p, pv3 %p, s %f\n", pout, pv0, pv1, pv2, pv3, s);
    (*pout).x = 0.5f32
        * (2.0f32 * (*pv1).x
            + ((*pv2).x - (*pv0).x) * s
            + (2.0f32 * (*pv0).x - 5.0f32 * (*pv1).x + 4.0f32 * (*pv2).x - (*pv3).x) * s * s
            + ((*pv3).x - 3.0f32 * (*pv2).x + 3.0f32 * (*pv1).x - (*pv0).x) * s * s * s);
    (*pout).y = 0.5f32
        * (2.0f32 * (*pv1).y
            + ((*pv2).y - (*pv0).y) * s
            + (2.0f32 * (*pv0).y - 5.0f32 * (*pv1).y + 4.0f32 * (*pv2).y - (*pv3).y) * s * s
            + ((*pv3).y - 3.0f32 * (*pv2).y + 3.0f32 * (*pv1).y - (*pv0).y) * s * s * s);
    (*pout).z = 0.5f32
        * (2.0f32 * (*pv1).z
            + ((*pv2).z - (*pv0).z) * s
            + (2.0f32 * (*pv0).z - 5.0f32 * (*pv1).z + 4.0f32 * (*pv2).z - (*pv3).z) * s * s
            + ((*pv3).z - 3.0f32 * (*pv2).z + 3.0f32 * (*pv1).z - (*pv0).z) * s * s * s);
    (*pout).w = 0.5f32
        * (2.0f32 * (*pv1).w
            + ((*pv2).w - (*pv0).w) * s
            + (2.0f32 * (*pv0).w - 5.0f32 * (*pv1).w + 4.0f32 * (*pv2).w - (*pv3).w) * s * s
            + ((*pv3).w - 3.0f32 * (*pv2).w + 3.0f32 * (*pv1).w - (*pv0).w) * s * s * s);
    return pout as *mut D3DXVECTOR4;
}
#[no_mangle]
pub unsafe extern "system" fn D3DXVec4Cross(
    pout: *mut D3DXVECTOR4,
    pv1: *const D3DXVECTOR4,
    pv2: *const D3DXVECTOR4,
    pv3: *const D3DXVECTOR4,
) -> *mut D3DXVECTOR4 {
    let mut out: D3DXVECTOR4 = core::mem::zeroed();
    TRACE!("pout %p, pv1 %p, pv2 %p, pv3 %p\n", pout, pv1, pv2, pv3);
    out.x = (*pv1).y * ((*pv2).z * (*pv3).w - (*pv3).z * (*pv2).w)
        - (*pv1).z * ((*pv2).y * (*pv3).w - (*pv3).y * (*pv2).w)
        + (*pv1).w * ((*pv2).y * (*pv3).z - (*pv2).z * (*pv3).y);
    out.y = -((*pv1).x * ((*pv2).z * (*pv3).w - (*pv3).z * (*pv2).w)
        - (*pv1).z * ((*pv2).x * (*pv3).w - (*pv3).x * (*pv2).w)
        + (*pv1).w * ((*pv2).x * (*pv3).z - (*pv3).x * (*pv2).z));
    out.z = (*pv1).x * ((*pv2).y * (*pv3).w - (*pv3).y * (*pv2).w)
        - (*pv1).y * ((*pv2).x * (*pv3).w - (*pv3).x * (*pv2).w)
        + (*pv1).w * ((*pv2).x * (*pv3).y - (*pv3).x * (*pv2).y);
    out.w = -((*pv1).x * ((*pv2).y * (*pv3).z - (*pv3).y * (*pv2).z)
        - (*pv1).y * ((*pv2).x * (*pv3).z - (*pv3).x * (*pv2).z)
        + (*pv1).z * ((*pv2).x * (*pv3).y - (*pv3).x * (*pv2).y));
    *pout = out;
    return pout;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXVec4Hermite(
    pout: *mut D3DXVECTOR4,
    pv1: *const D3DXVECTOR4,
    pt1: *const D3DXVECTOR4,
    pv2: *const D3DXVECTOR4,
    pt2: *const D3DXVECTOR4,
    s: FLOAT,
) -> *mut D3DXVECTOR4 {
    TRACE!("pout %p, pv1 %p, pt1 %p, pv2 %p, pt2 %p, s %f\n", pout, pv1, pt1, pv2, pt2, s);
    let mut h1: FLOAT;
    let mut h2: FLOAT;
    let mut h3: FLOAT;
    let mut h4: FLOAT;

    h1 = 2.0f32 * s * s * s - 3.0f32 * s * s + 1.0f32;
    h2 = s * s * s - 2.0f32 * s * s + s;
    h3 = -2.0f32 * s * s * s + 3.0f32 * s * s;
    h4 = s * s * s - s * s;

    (*pout).x = h1 * (*pv1).x + h2 * (*pt1).x + h3 * (*pv2).x + h4 * (*pt2).x;
    (*pout).y = h1 * (*pv1).y + h2 * (*pt1).y + h3 * (*pv2).y + h4 * (*pt2).y;
    (*pout).z = h1 * (*pv1).z + h2 * (*pt1).z + h3 * (*pv2).z + h4 * (*pt2).z;
    (*pout).w = h1 * (*pv1).w + h2 * (*pt1).w + h3 * (*pv2).w + h4 * (*pt2).w;
    return pout as *mut D3DXVECTOR4;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXVec4Normalize(
    pout: *mut D3DXVECTOR4,
    pv: *const D3DXVECTOR4,
) -> *mut D3DXVECTOR4 {
    TRACE!("pout %p, pv %p\n", pout, pv);
    let mut norm: FLOAT;

    norm = D3DXVec4Length(pv);

    (*pout).x = (*pv).x / norm;
    (*pout).y = (*pv).y / norm;
    (*pout).z = (*pv).z / norm;
    (*pout).w = (*pv).w / norm;

    return pout;
}
#[no_mangle]
pub unsafe extern "system" fn D3DXVec4Transform(pout: *mut D3DXVECTOR4, pv: *const D3DXVECTOR4, pm: *const D3DXMATRIX) -> *mut D3DXVECTOR4 {
    TRACE!("pout %p, pv %p, pm %p\n", pout, pv, pm);
    let mut out: D3DXVECTOR4 = core::mem::zeroed();

    out.x = (*pm).__bindgen_anon_1.m[0][0] * (*pv).x + (*pm).__bindgen_anon_1.m[1][0] * (*pv).y + (*pm).__bindgen_anon_1.m[2][0] * (*pv).z + (*pm).__bindgen_anon_1.m[3][0] * (*pv).w;
    out.y = (*pm).__bindgen_anon_1.m[0][1] * (*pv).x + (*pm).__bindgen_anon_1.m[1][1] * (*pv).y + (*pm).__bindgen_anon_1.m[2][1] * (*pv).z + (*pm).__bindgen_anon_1.m[3][1] * (*pv).w;
    out.z = (*pm).__bindgen_anon_1.m[0][2] * (*pv).x + (*pm).__bindgen_anon_1.m[1][2] * (*pv).y + (*pm).__bindgen_anon_1.m[2][2] * (*pv).z + (*pm).__bindgen_anon_1.m[3][2] * (*pv).w;
    out.w = (*pm).__bindgen_anon_1.m[0][3] * (*pv).x + (*pm).__bindgen_anon_1.m[1][3] * (*pv).y + (*pm).__bindgen_anon_1.m[2][3] * (*pv).z + (*pm).__bindgen_anon_1.m[3][3] * (*pv).w;
    *pout = out;
    return pout as *mut D3DXVECTOR4;
}
#[no_mangle]
pub unsafe extern "system" fn D3DXVec4TransformArray(out: *mut D3DXVECTOR4, outstride: UINT, in_0: *const D3DXVECTOR4, instride: UINT, matrix: *const D3DXMATRIX, elements: UINT) -> *mut D3DXVECTOR4 {
    TRACE!("out %p, outstride %u, in %p, instride %u, matrix %p, elements %u\n", out, outstride, in_0, instride, matrix, elements);
    let mut i: UINT = 0;
    while i < elements {
        D3DXVec4Transform(
            (out as *mut u8).offset(outstride.wrapping_mul(i) as isize) as *mut D3DXVECTOR4,
            (in_0 as *const u8).offset(instride.wrapping_mul(i) as isize) as *const D3DXVECTOR4,
            matrix,
        );
        i = i.wrapping_add(1);
    }
    return out;
}
#[no_mangle]
pub unsafe extern "system" fn D3DXFloat32To16Array(pout: *mut D3DXFLOAT16, pin: *const FLOAT, n: UINT) -> *mut D3DXFLOAT16 {
    TRACE!("pout %p, pin %p, n %u\n", pout, pin, n);
    let mut i: ::core::ffi::c_uint = 0;
    while i < n {
        (*pout.add(i as usize)).value = float_32_to_16(*pin.add(i as usize)) as WORD;
        i = i.wrapping_add(1);
    }
    pout
}
#[no_mangle]
pub unsafe extern "system" fn D3DXFloat16To32Array(pout: *mut FLOAT, pin: *const D3DXFLOAT16, n: UINT) -> *mut FLOAT {
    TRACE!("pout %p, pin %p, n %u\n", pout, pin, n);
    let mut i: UINT = 0;

    while i < n {
        *pout.add(i as usize) = float_16_to_32((*pin.add(i as usize)).value) as FLOAT;
        i = i.wrapping_add(1);
    }

    pout
}
#[no_mangle]
pub unsafe extern "system" fn D3DXSHAdd(out: *mut FLOAT, order: UINT, a: *const FLOAT, b: *const FLOAT) -> *mut FLOAT {
    TRACE!("out %p, order %u, a %p, b %p\n", out, order, a, b);
    let mut i: UINT = 0;
    while i < order.wrapping_mul(order) {
        *out.offset(i as isize) = *a.offset(i as isize) + *b.offset(i as isize);
        i = i.wrapping_add(1);
    }
    return out as *mut FLOAT;
}
#[no_mangle]
pub unsafe extern "system" fn D3DXSHDot(order: UINT, a: *const FLOAT, b: *const FLOAT) -> FLOAT {
    TRACE!("order %u, a %p, b %p\n", order, a, b);
    let mut s: FLOAT;
    let mut i: UINT;

    s = *a.add(0) * *b.add(0);
    i = 1;
    while i < order.wrapping_mul(order) {
        s += *a.add(i as usize) * *b.add(i as usize);
        i = i.wrapping_add(1);
    }

    s
}
unsafe extern "C" fn weightedcapintegrale(out: *mut FLOAT, order: UINT, angle: FLOAT) {
    let mut coeff: [FLOAT; 3] = [0.0; 3];

    coeff[0] = cosf(angle);

    *out.add(0) = 2.0f32 * D3DX_PI * (1.0f32 - coeff[0]);
    *out.add(1) = D3DX_PI * sinf(angle) * sinf(angle);
    if order <= 2 {
        return;
    }

    *out.add(2) = coeff[0] * *out.add(1);
    if order == 3 {
        return;
    }

    coeff[1] = coeff[0] * coeff[0];
    coeff[2] = coeff[1] * coeff[1];

    *out.add(3) = D3DX_PI * (-1.25f32 * coeff[2] + 1.5f32 * coeff[1] - 0.25f32);
    if order == 4 {
        return;
    }

    *out.add(4) = -0.25f32 * D3DX_PI * coeff[0] * (7.0f32 * coeff[2] - 10.0f32 * coeff[1] + 3.0f32);
    if order == 5 {
        return;
    }

    *out.add(5) = D3DX_PI * (-2.625f32 * coeff[2] * coeff[1] + 4.375f32 * coeff[2] - 1.875f32 * coeff[1] + 0.125f32);
}

#[no_mangle]
pub unsafe extern "system" fn D3DXSHEvalConeLight(mut order: UINT, dir: *const D3DXVECTOR3, radius: FLOAT, Rintensity: FLOAT, Gintensity: FLOAT, Bintensity: FLOAT, rout: *mut FLOAT, gout: *mut FLOAT, bout: *mut FLOAT) -> HRESULT {
    let mut cap: [FLOAT; 6] = [0.0; 6];
    let mut clamped_angle: FLOAT;
    let mut norm: FLOAT;
    let mut scale: FLOAT;
    let mut temp: FLOAT;
    let mut i: UINT;
    let mut index: UINT;
    let mut j: UINT;

    if radius <= 0.0 {
        return D3DXSHEvalDirectionalLight(order, dir, Rintensity, Gintensity, Bintensity, rout, gout, bout);
    }

    clamped_angle = if radius > D3DX_PI / 2.0 {
        D3DX_PI / 2.0
    } else {
        radius
    };
    norm = sinf(clamped_angle) * sinf(clamped_angle);

    if order > D3DXSH_MAXORDER {
        WARN!(b"Order clamped at D3DXSH_MAXORDER\n\0".as_ptr() as PCHAR);
        order = D3DXSH_MAXORDER;
    }

    weightedcapintegrale(cap.as_mut_ptr(), order, radius);
    D3DXSHEvalDirection(rout, order, dir);

    i = 0;
    while i < order {
        scale = cap[i as usize] / norm;

        j = 0;
        while j < 2 * i + 1 {
            index = i * i + j;
            temp = *rout.add(index as usize) * scale;

            *rout.add(index as usize) = temp * Rintensity;
            if !gout.is_null() {
                *gout.add(index as usize) = temp * Gintensity;
            }
            if !bout.is_null() {
                *bout.add(index as usize) = temp * Bintensity;
            }
            j += 1;
        }
        i += 1;
    }

    return D3D_OK;
}
#[no_mangle]
pub unsafe extern "system" fn D3DXSHEvalDirection(out: *mut FLOAT, order: UINT, dir: *const D3DXVECTOR3) -> *mut FLOAT {
    TRACE!("out %p, order %u, dir %p\n", out, order, dir);
    let dirxx: FLOAT = (*dir).x * (*dir).x;
    let dirxy: FLOAT = (*dir).x * (*dir).y;
    let dirxz: FLOAT = (*dir).x * (*dir).z;
    let diryy: FLOAT = (*dir).y * (*dir).y;
    let diryz: FLOAT = (*dir).y * (*dir).z;
    let dirzz: FLOAT = (*dir).z * (*dir).z;
    let dirxxxx: FLOAT = dirxx * dirxx;
    let diryyyy: FLOAT = diryy * diryy;
    let dirzzzz: FLOAT = dirzz * dirzz;
    let dirxyxy: FLOAT = dirxy * dirxy;

    if order < D3DXSH_MINORDER || order > D3DXSH_MAXORDER {
        return out;
    }

    *out.add(0 as usize) = 0.5f32 / sqrtf(D3DX_PI);
    *out.add(1 as usize) = -0.5f32 / sqrtf(D3DX_PI / 3.0f32) * (*dir).y;
    *out.add(2 as usize) = 0.5f32 / sqrtf(D3DX_PI / 3.0f32) * (*dir).z;
    *out.add(3 as usize) = -0.5f32 / sqrtf(D3DX_PI / 3.0f32) * (*dir).x;
    if order == 2 {
        return out;
    }

    *out.add(4 as usize) = 0.5f32 / sqrtf(D3DX_PI / 15.0f32) * dirxy;
    *out.add(5 as usize) = -0.5f32 / sqrtf(D3DX_PI / 15.0f32) * diryz;
    *out.add(6 as usize) = 0.25f32 / sqrtf(D3DX_PI / 5.0f32) * (3.0f32 * dirzz - 1.0f32);
    *out.add(7 as usize) = -0.5f32 / sqrtf(D3DX_PI / 15.0f32) * dirxz;
    *out.add(8 as usize) = 0.25f32 / sqrtf(D3DX_PI / 15.0f32) * (dirxx - diryy);
    if order == 3 {
        return out;
    }

    *out.add(9 as usize) = -sqrtf(70.0f32 / D3DX_PI) / 8.0f32 * (*dir).y * (3.0f32 * dirxx - diryy);
    *out.add(10 as usize) = sqrtf(105.0f32 / D3DX_PI) / 2.0f32 * dirxy * (*dir).z;
    *out.add(11 as usize) = -sqrtf(42.0f32 / D3DX_PI) / 8.0f32 * (*dir).y * (-1.0f32 + 5.0f32 * dirzz);
    *out.add(12 as usize) = sqrtf(7.0f32 / D3DX_PI) / 4.0f32 * (*dir).z * (5.0f32 * dirzz - 3.0f32);
    *out.add(13 as usize) = sqrtf(42.0f32 / D3DX_PI) / 8.0f32 * (*dir).x * (1.0f32 - 5.0f32 * dirzz);
    *out.add(14 as usize) = sqrtf(105.0f32 / D3DX_PI) / 4.0f32 * (*dir).z * (dirxx - diryy);
    *out.add(15 as usize) = -sqrtf(70.0f32 / D3DX_PI) / 8.0f32 * (*dir).x * (dirxx - 3.0f32 * diryy);
    if order == 4 {
        return out;
    }

    *out.add(16 as usize) = 0.75f32 * sqrtf(35.0f32 / D3DX_PI) * dirxy * (dirxx - diryy);
    *out.add(17 as usize) = 3.0f32 * (*dir).z * *out.add(9 as usize);
    *out.add(18 as usize) = 0.75f32 * sqrtf(5.0f32 / D3DX_PI) * dirxy * (7.0f32 * dirzz - 1.0f32);
    *out.add(19 as usize) = 0.375f32 * sqrtf(10.0f32 / D3DX_PI) * diryz * (3.0f32 - 7.0f32 * dirzz);
    *out.add(20 as usize) = 3.0f32 / (16.0f32 * sqrtf(D3DX_PI)) * (35.0f32 * dirzzzz - 30.0f32 * dirzz + 3.0f32);
    *out.add(21 as usize) = 0.375f32 * sqrtf(10.0f32 / D3DX_PI) * dirxz * (3.0f32 - 7.0f32 * dirzz);
    *out.add(22 as usize) = 0.375f32 * sqrtf(5.0f32 / D3DX_PI) * (dirxx - diryy) * (7.0f32 * dirzz - 1.0f32);
    *out.add(23 as usize) = 3.0f32 * (*dir).z * *out.add(15 as usize);
    *out.add(24 as usize) = 3.0f32 / 16.0f32 * sqrtf(35.0f32 / D3DX_PI) * (dirxxxx - 6.0f32 * dirxyxy + diryyyy);
    if order == 5 {
        return out;
    }

    *out.add(25 as usize) = -3.0f32 / 32.0f32 * sqrtf(154.0f32 / D3DX_PI) * (*dir).y * (5.0f32 * dirxxxx - 10.0f32 * dirxyxy + diryyyy);
    *out.add(26 as usize) = 0.75f32 * sqrtf(385.0f32 / D3DX_PI) * dirxy * (*dir).z * (dirxx - diryy);
    *out.add(27 as usize) = sqrtf(770.0f32 / D3DX_PI) / 32.0f32 * (*dir).y * (3.0f32 * dirxx - diryy) * (1.0f32 - 9.0f32 * dirzz);
    *out.add(28 as usize) = sqrtf(1155.0f32 / D3DX_PI) / 4.0f32 * dirxy * (*dir).z * (3.0f32 * dirzz - 1.0f32);
    *out.add(29 as usize) = sqrtf(165.0f32 / D3DX_PI) / 16.0f32 * (*dir).y * (14.0f32 * dirzz - 21.0f32 * dirzzzz - 1.0f32);
    *out.add(30 as usize) = sqrtf(11.0f32 / D3DX_PI) / 16.0f32 * (*dir).z * (63.0f32 * dirzzzz - 70.0f32 * dirzz + 15.0f32);
    *out.add(31 as usize) = sqrtf(165.0f32 / D3DX_PI) / 16.0f32 * (*dir).x * (14.0f32 * dirzz - 21.0f32 * dirzzzz - 1.0f32);
    *out.add(32 as usize) = sqrtf(1155.0f32 / D3DX_PI) / 8.0f32 * (*dir).z * (dirxx - diryy) * (3.0f32 * dirzz - 1.0f32);
    *out.add(33 as usize) = sqrtf(770.0f32 / D3DX_PI) / 32.0f32 * (*dir).x * (dirxx - 3.0f32 * diryy) * (1.0f32 - 9.0f32 * dirzz);
    *out.add(34 as usize) = 3.0f32 / 16.0f32 * sqrtf(385.0f32 / D3DX_PI) * (*dir).z * (dirxxxx - 6.0f32 * dirxyxy + diryyyy);
    *out.add(35 as usize) = -3.0f32 / 32.0f32 * sqrtf(154.0f32 / D3DX_PI) * (*dir).x * (dirxxxx - 10.0f32 * dirxyxy + 5.0f32 * diryyyy);

    return out;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXSHEvalDirectionalLight(order: UINT, dir: *const D3DXVECTOR3, Rintensity: FLOAT, Gintensity: FLOAT, Bintensity: FLOAT, Rout: *mut FLOAT, Gout: *mut FLOAT, Bout: *mut FLOAT) -> HRESULT {
    TRACE!("Order %u, Vector %p, Red %f, Green %f, Blue %f, Rout %p, Gout %p, Bout %p\n", order, dir, Rintensity, Gintensity, Bintensity, Rout, Gout, Bout);
    let mut s: FLOAT;
    let mut temp: FLOAT;
    let mut j: UINT;

    s = 0.75f32 as FLOAT;
    if order > 2 {
        s += 5.0f32 / 16.0f32;
    }
    if order > 4 {
        s -= 3.0f32 / 32.0f32;
    }
    s /= D3DX_PI;

    D3DXSHEvalDirection(Rout, order, dir);
    j = 0;
    while j < order.wrapping_mul(order) {
        temp = *Rout.offset(j as isize) / s;

        *Rout.offset(j as isize) = Rintensity * temp;
        if !Gout.is_null() {
            *Gout.offset(j as isize) = Gintensity * temp;
        }
        if !Bout.is_null() {
            *Bout.offset(j as isize) = Bintensity * temp;
        }
        j = j.wrapping_add(1);
    }

    return D3D_OK;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXSHEvalHemisphereLight(
    order: UINT,
    dir: *const D3DXVECTOR3,
    top: D3DXCOLOR,
    bottom: D3DXCOLOR,
    rout: *mut FLOAT,
    gout: *mut FLOAT,
    bout: *mut FLOAT,
) -> HRESULT {
    TRACE!("order %u, dir %p, rout %p, gout %p, bout %p\n", order, dir, rout, gout, bout);
    let mut a = [0.0 as FLOAT; 2];
    let mut temp = [0.0 as FLOAT; 4];
    let mut i: UINT;
    let mut j: UINT;

    D3DXSHEvalDirection(temp.as_mut_ptr(), 2, dir);

    a[0] = (top.r + bottom.r) * 3.0f32 * D3DX_PI;
    a[1] = (top.r - bottom.r) * D3DX_PI;
    i = 0;
    while i < order {
        j = 0;
        while j < 2 * i + 1 {
            if i < 2 {
                *rout.add((i * i + j) as usize) = temp[(i * i + j) as usize] * a[i as usize];
            } else {
                *rout.add((i * i + j) as usize) = 0.0f32 as FLOAT;
            }
            j += 1;
        }
        i += 1;
    }

    if !gout.is_null() {
        a[0] = (top.g + bottom.g) * 3.0f32 * D3DX_PI;
        a[1] = (top.g - bottom.g) * D3DX_PI;
        i = 0;
        while i < order {
            j = 0;
            while j < 2 * i + 1 {
                if i < 2 {
                    *gout.add((i * i + j) as usize) = temp[(i * i + j) as usize] * a[i as usize];
                } else {
                    *gout.add((i * i + j) as usize) = 0.0f32 as FLOAT;
                }
                j += 1;
            }
            i += 1;
        }
    }

    if !bout.is_null() {
        a[0] = (top.b + bottom.b) * 3.0f32 * D3DX_PI;
        a[1] = (top.b - bottom.b) * D3DX_PI;
        i = 0;
        while i < order {
            j = 0;
            while j < 2 * i + 1 {
                if i < 2 {
                    *bout.add((i * i + j) as usize) = temp[(i * i + j) as usize] * a[i as usize];
                } else {
                    *bout.add((i * i + j) as usize) = 0.0f32 as FLOAT;
                }
                j += 1;
            }
            i += 1;
        }
    }

    D3D_OK
}

#[no_mangle]
pub unsafe extern "system" fn D3DXSHEvalSphericalLight(order: UINT, dir: *const D3DXVECTOR3, radius: FLOAT, Rintensity: FLOAT, Gintensity: FLOAT, Bintensity: FLOAT, rout: *mut FLOAT, gout: *mut FLOAT, bout: *mut FLOAT) -> HRESULT {
    let mut order = order;
    let mut radius = radius;
    let mut normal: D3DXVECTOR3 = _D3DVECTOR { x: 0.0, y: 0.0, z: 0.0 };
    let mut cap: [FLOAT; 6] = [0.0; 6];
    let mut clamped_angle: FLOAT;
    let mut dist: FLOAT;
    let mut temp: FLOAT;
    let mut i: UINT;
    let mut index: UINT;
    let mut j: UINT;

    if order > D3DXSH_MAXORDER {
        WARN!(b"Order clamped at D3DXSH_MAXORDER\n\0".as_ptr() as PCHAR);
        order = D3DXSH_MAXORDER;
    }

    if radius < 0.0f32 {
        radius = -radius;
    }

    dist = D3DXVec3Length(dir);
    clamped_angle = if dist <= radius {
        D3DX_PI / 2.0f32
    } else {
        asinf(radius / dist)
    };

    weightedcapintegrale(cap.as_mut_ptr(), order, clamped_angle);
    D3DXVec3Normalize(&mut normal, dir);
    D3DXSHEvalDirection(rout, order, &mut normal);

    i = 0;
    while i < order {
        j = 0;
        while j < 2 * i + 1 {
            index = i * i + j;
            temp = *rout.offset(index as isize) * cap[i as usize];

            *rout.offset(index as isize) = temp * Rintensity;
            if !gout.is_null() {
                *gout.offset(index as isize) = temp * Gintensity;
            }
            if !bout.is_null() {
                *bout.offset(index as isize) = temp * Bintensity;
            }
            j += 1;
        }
        i += 1;
    }

    return D3D_OK;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXSHMultiply2(out: *mut FLOAT, a: *const FLOAT, b: *const FLOAT) -> *mut FLOAT {
    TRACE!("out %p, a %p, b %p\n", out, a, b);
    let mut ta: FLOAT;
    let mut tb: FLOAT;

    ta = 0.28209479f32 * *a.offset(0 as isize);
    tb = 0.28209479f32 * *b.offset(0 as isize);

    *out.offset(0 as isize) = 0.28209479f32 * D3DXSHDot(2, a, b);
    *out.offset(1 as isize) = ta * *b.offset(1 as isize) + tb * *a.offset(1 as isize);
    *out.offset(2 as isize) = ta * *b.offset(2 as isize) + tb * *a.offset(2 as isize);
    *out.offset(3 as isize) = ta * *b.offset(3 as isize) + tb * *a.offset(3 as isize);

    return out;
}
#[no_mangle]
pub unsafe extern "system" fn D3DXSHMultiply3(out: *mut FLOAT, a: *const FLOAT, b: *const FLOAT) -> *mut FLOAT {
    TRACE!("out %p, a %p, b %p\n", out, a, b);
    let mut t: FLOAT = 0.;
    let mut ta: FLOAT = 0.;
    let mut tb: FLOAT = 0.;

    *out.offset(0 as isize) = 0.28209479f32 * *a.offset(0 as isize) * *b.offset(0 as isize);

    ta = 0.28209479f32 * *a.offset(0 as isize) - 0.12615663f32 * *a.offset(6 as isize) - 0.21850969f32 * *a.offset(8 as isize);
    tb = 0.28209479f32 * *b.offset(0 as isize) - 0.12615663f32 * *b.offset(6 as isize) - 0.21850969f32 * *b.offset(8 as isize);
    *out.offset(1 as isize) = ta * *b.offset(1 as isize) + tb * *a.offset(1 as isize);
    t = *a.offset(1 as isize) * *b.offset(1 as isize);
    *out.offset(0 as isize) += 0.28209479f32 * t;
    *out.offset(6 as isize) = -0.12615663f32 * t;
    *out.offset(8 as isize) = -0.21850969f32 * t;

    ta = 0.21850969f32 * *a.offset(5 as isize);
    tb = 0.21850969f32 * *b.offset(5 as isize);
    *out.offset(1 as isize) += ta * *b.offset(2 as isize) + tb * *a.offset(2 as isize);
    *out.offset(2 as isize) = ta * *b.offset(1 as isize) + tb * *a.offset(1 as isize);
    t = *a.offset(1 as isize) * *b.offset(2 as isize) + *a.offset(2 as isize) * *b.offset(1 as isize);
    *out.offset(5 as isize) = 0.21850969f32 * t;

    ta = 0.21850969f32 * *a.offset(4 as isize);
    tb = 0.21850969f32 * *b.offset(4 as isize);
    *out.offset(1 as isize) += ta * *b.offset(3 as isize) + tb * *a.offset(3 as isize);
    *out.offset(3 as isize) = ta * *b.offset(1 as isize) + tb * *a.offset(1 as isize);
    t = *a.offset(1 as isize) * *b.offset(3 as isize) + *a.offset(3 as isize) * *b.offset(1 as isize);
    *out.offset(4 as isize) = 0.21850969f32 * t;

    ta = 0.28209480f32 * *a.offset(0 as isize) + 0.25231326f32 * *a.offset(6 as isize);
    tb = 0.28209480f32 * *b.offset(0 as isize) + 0.25231326f32 * *b.offset(6 as isize);
    *out.offset(2 as isize) += ta * *b.offset(2 as isize) + tb * *a.offset(2 as isize);
    t = *a.offset(2 as isize) * *b.offset(2 as isize);
    *out.offset(0 as isize) += 0.28209480f32 * t;
    *out.offset(6 as isize) += 0.25231326f32 * t;

    ta = 0.21850969f32 * *a.offset(7 as isize);
    tb = 0.21850969f32 * *b.offset(7 as isize);
    *out.offset(2 as isize) += ta * *b.offset(3 as isize) + tb * *a.offset(3 as isize);
    *out.offset(3 as isize) += ta * *b.offset(2 as isize) + tb * *a.offset(2 as isize);
    t = *a.offset(2 as isize) * *b.offset(3 as isize) + *a.offset(3 as isize) * *b.offset(2 as isize);
    *out.offset(7 as isize) = 0.21850969f32 * t;

    ta = 0.28209479f32 * *a.offset(0 as isize) - 0.12615663f32 * *a.offset(6 as isize) + 0.21850969f32 * *a.offset(8 as isize);
    tb = 0.28209479f32 * *b.offset(0 as isize) - 0.12615663f32 * *b.offset(6 as isize) + 0.21850969f32 * *b.offset(8 as isize);
    *out.offset(3 as isize) += ta * *b.offset(3 as isize) + tb * *a.offset(3 as isize);
    t = *a.offset(3 as isize) * *b.offset(3 as isize);
    *out.offset(0 as isize) += 0.28209479f32 * t;
    *out.offset(6 as isize) -= 0.12615663f32 * t;
    *out.offset(8 as isize) += 0.21850969f32 * t;

    ta = 0.28209479f32 * *a.offset(0 as isize) - 0.18022375f32 * *a.offset(6 as isize);
    tb = 0.28209479f32 * *b.offset(0 as isize) - 0.18022375f32 * *b.offset(6 as isize);
    *out.offset(4 as isize) += ta * *b.offset(4 as isize) + tb * *a.offset(4 as isize);
    t = *a.offset(4 as isize) * *b.offset(4 as isize);
    *out.offset(0 as isize) += 0.28209479f32 * t;
    *out.offset(6 as isize) -= 0.18022375f32 * t;

    ta = 0.15607835f32 * *a.offset(7 as isize);
    tb = 0.15607835f32 * *b.offset(7 as isize);
    *out.offset(4 as isize) += ta * *b.offset(5 as isize) + tb * *a.offset(5 as isize);
    *out.offset(5 as isize) += ta * *b.offset(4 as isize) + tb * *a.offset(4 as isize);
    t = *a.offset(4 as isize) * *b.offset(5 as isize) + *a.offset(5 as isize) * *b.offset(4 as isize);
    *out.offset(7 as isize) += 0.15607835f32 * t;

    ta = 0.28209479f32 * *a.offset(0 as isize) + 0.09011188f32 * *a.offset(6 as isize) - 0.15607835f32 * *a.offset(8 as isize);
    tb = 0.28209479f32 * *b.offset(0 as isize) + 0.09011188f32 * *b.offset(6 as isize) - 0.15607835f32 * *b.offset(8 as isize);
    *out.offset(5 as isize) += ta * *b.offset(5 as isize) + tb * *a.offset(5 as isize);
    t = *a.offset(5 as isize) * *b.offset(5 as isize);
    *out.offset(0 as isize) += 0.28209479f32 * t;
    *out.offset(6 as isize) += 0.09011188f32 * t;
    *out.offset(8 as isize) -= 0.15607835f32 * t;

    ta = 0.28209480f32 * *a.offset(0 as isize);
    tb = 0.28209480f32 * *b.offset(0 as isize);
    *out.offset(6 as isize) += ta * *b.offset(6 as isize) + tb * *a.offset(6 as isize);
    t = *a.offset(6 as isize) * *b.offset(6 as isize);
    *out.offset(0 as isize) += 0.28209480f32 * t;
    *out.offset(6 as isize) += 0.18022376f32 * t;

    ta = 0.28209479f32 * *a.offset(0 as isize) + 0.09011188f32 * *a.offset(6 as isize) + 0.15607835f32 * *a.offset(8 as isize);
    tb = 0.28209479f32 * *b.offset(0 as isize) + 0.09011188f32 * *b.offset(6 as isize) + 0.15607835f32 * *b.offset(8 as isize);
    *out.offset(7 as isize) += ta * *b.offset(7 as isize) + tb * *a.offset(7 as isize);
    t = *a.offset(7 as isize) * *b.offset(7 as isize);
    *out.offset(0 as isize) += 0.28209479f32 * t;
    *out.offset(6 as isize) += 0.09011188f32 * t;
    *out.offset(8 as isize) += 0.15607835f32 * t;

    ta = 0.28209479f32 * *a.offset(0 as isize) - 0.18022375f32 * *a.offset(6 as isize);
    tb = 0.28209479f32 * *b.offset(0 as isize) - 0.18022375f32 * *b.offset(6 as isize);
    *out.offset(8 as isize) += ta * *b.offset(8 as isize) + tb * *a.offset(8 as isize);
    t = *a.offset(8 as isize) * *b.offset(8 as isize);
    *out.offset(0 as isize) += 0.28209479f32 * t;
    *out.offset(6 as isize) -= 0.18022375f32 * t;

    return out;
}
#[no_mangle]
pub unsafe extern "system" fn D3DXSHMultiply4(out: *mut FLOAT, a: *const FLOAT, b: *const FLOAT) -> *mut FLOAT {
    TRACE!("out %p, a %p, b %p\n", out, a, b);
    let mut ta: FLOAT = 0.0;
    let mut tb: FLOAT = 0.0;
    let mut t: FLOAT = 0.0;

    *out.offset(0 as isize) = 0.28209479f32 * *a.offset(0 as isize) * *b.offset(0 as isize);

    ta = 0.28209479f32 * *a.offset(0 as isize) - 0.12615663f32 * *a.offset(6 as isize) - 0.21850969f32 * *a.offset(8 as isize);
    tb = 0.28209479f32 * *b.offset(0 as isize) - 0.12615663f32 * *b.offset(6 as isize) - 0.21850969f32 * *b.offset(8 as isize);
    *out.offset(1 as isize) = ta * *b.offset(1 as isize) + tb * *a.offset(1 as isize);
    t = *a.offset(1 as isize) * *b.offset(1 as isize);
    *out.offset(0 as isize) += 0.28209479f32 * t;
    *out.offset(6 as isize) = -0.12615663f32 * t;
    *out.offset(8 as isize) = -0.21850969f32 * t;

    ta = 0.21850969f32 * *a.offset(3 as isize) - 0.05839917f32 * *a.offset(13 as isize) - 0.22617901f32 * *a.offset(15 as isize);
    tb = 0.21850969f32 * *b.offset(3 as isize) - 0.05839917f32 * *b.offset(13 as isize) - 0.22617901f32 * *b.offset(15 as isize);
    *out.offset(1 as isize) += ta * *b.offset(4 as isize) + tb * *a.offset(4 as isize);
    *out.offset(4 as isize) = ta * *b.offset(1 as isize) + tb * *a.offset(1 as isize);
    t = *a.offset(1 as isize) * *b.offset(4 as isize) + *a.offset(4 as isize) * *b.offset(1 as isize);
    *out.offset(3 as isize) = 0.21850969f32 * t;
    *out.offset(13 as isize) = -0.05839917f32 * t;
    *out.offset(15 as isize) = -0.22617901f32 * t;

    ta = 0.21850969f32 * *a.offset(2 as isize) - 0.14304817f32 * *a.offset(12 as isize) - 0.18467439f32 * *a.offset(14 as isize);
    tb = 0.21850969f32 * *b.offset(2 as isize) - 0.14304817f32 * *b.offset(12 as isize) - 0.18467439f32 * *b.offset(14 as isize);
    *out.offset(1 as isize) += ta * *b.offset(5 as isize) + tb * *a.offset(5 as isize);
    *out.offset(5 as isize) = ta * *b.offset(1 as isize) + tb * *a.offset(1 as isize);
    t = *a.offset(1 as isize) * *b.offset(5 as isize) + *a.offset(5 as isize) * *b.offset(1 as isize);
    *out.offset(2 as isize) = 0.21850969f32 * t;
    *out.offset(12 as isize) = -0.14304817f32 * t;
    *out.offset(14 as isize) = -0.18467439f32 * t;

    ta = 0.20230066f32 * *a.offset(11 as isize);
    tb = 0.20230066f32 * *b.offset(11 as isize);
    *out.offset(1 as isize) += ta * *b.offset(6 as isize) + tb * *a.offset(6 as isize);
    *out.offset(6 as isize) += ta * *b.offset(1 as isize) + tb * *a.offset(1 as isize);
    t = *a.offset(1 as isize) * *b.offset(6 as isize) + *a.offset(6 as isize) * *b.offset(1 as isize);
    *out.offset(11 as isize) = 0.20230066f32 * t;

    ta = 0.22617901f32 * *a.offset(9 as isize) + 0.05839917f32 * *a.offset(11 as isize);
    tb = 0.22617901f32 * *b.offset(9 as isize) + 0.05839917f32 * *b.offset(11 as isize);
    *out.offset(1 as isize) += ta * *b.offset(8 as isize) + tb * *a.offset(8 as isize);
    *out.offset(8 as isize) += ta * *b.offset(1 as isize) + tb * *a.offset(1 as isize);
    t = *a.offset(1 as isize) * *b.offset(8 as isize) + *a.offset(8 as isize) * *b.offset(1 as isize);
    *out.offset(9 as isize) = 0.22617901f32 * t;
    *out.offset(11 as isize) += 0.05839917f32 * t;

    ta = 0.28209480f32 * *a.offset(0 as isize) + 0.25231326f32 * *a.offset(6 as isize);
    tb = 0.28209480f32 * *b.offset(0 as isize) + 0.25231326f32 * *b.offset(6 as isize);
    *out.offset(2 as isize) += ta * *b.offset(2 as isize) + tb * *a.offset(2 as isize);
    t = *a.offset(2 as isize) * *b.offset(2 as isize);
    *out.offset(0 as isize) += 0.28209480f32 * t;
    *out.offset(6 as isize) += 0.25231326f32 * t;

    ta = 0.24776671f32 * *a.offset(12 as isize);
    tb = 0.24776671f32 * *b.offset(12 as isize);
    *out.offset(2 as isize) += ta * *b.offset(6 as isize) + tb * *a.offset(6 as isize);
    *out.offset(6 as isize) += ta * *b.offset(2 as isize) + tb * *a.offset(2 as isize);
    t = *a.offset(2 as isize) * *b.offset(6 as isize) + *a.offset(6 as isize) * *b.offset(2 as isize);
    *out.offset(12 as isize) += 0.24776671f32 * t;

    ta = 0.28209480f32 * *a.offset(0 as isize) - 0.12615663f32 * *a.offset(6 as isize) + 0.21850969f32 * *a.offset(8 as isize);
    tb = 0.28209480f32 * *b.offset(0 as isize) - 0.12615663f32 * *b.offset(6 as isize) + 0.21850969f32 * *b.offset(8 as isize);
    *out.offset(3 as isize) += ta * *b.offset(3 as isize) + tb * *a.offset(3 as isize);
    t = *a.offset(3 as isize) * *b.offset(3 as isize);
    *out.offset(0 as isize) += 0.28209480f32 * t;
    *out.offset(6 as isize) -= 0.12615663f32 * t;
    *out.offset(8 as isize) += 0.21850969f32 * t;

    ta = 0.20230066f32 * *a.offset(13 as isize);
    tb = 0.20230066f32 * *b.offset(13 as isize);
    *out.offset(3 as isize) += ta * *b.offset(6 as isize) + tb * *a.offset(6 as isize);
    *out.offset(6 as isize) += ta * *b.offset(3 as isize) + tb * *a.offset(3 as isize);
    t = *a.offset(3 as isize) * *b.offset(6 as isize) + *a.offset(6 as isize) * *b.offset(3 as isize);
    *out.offset(13 as isize) += 0.20230066f32 * t;

    ta = 0.21850969f32 * *a.offset(2 as isize) - 0.14304817f32 * *a.offset(12 as isize) + 0.18467439f32 * *a.offset(14 as isize);
    tb = 0.21850969f32 * *b.offset(2 as isize) - 0.14304817f32 * *b.offset(12 as isize) + 0.18467439f32 * *b.offset(14 as isize);
    *out.offset(3 as isize) += ta * *b.offset(7 as isize) + tb * *a.offset(7 as isize);
    *out.offset(7 as isize) = ta * *b.offset(3 as isize) + tb * *a.offset(3 as isize);
    t = *a.offset(3 as isize) * *b.offset(7 as isize) + *a.offset(7 as isize) * *b.offset(3 as isize);
    *out.offset(2 as isize) += 0.21850969f32 * t;
    *out.offset(12 as isize) -= 0.14304817f32 * t;
    *out.offset(14 as isize) += 0.18467439f32 * t;

    ta = -0.05839917f32 * *a.offset(13 as isize) + 0.22617901f32 * *a.offset(15 as isize);
    tb = -0.05839917f32 * *b.offset(13 as isize) + 0.22617901f32 * *b.offset(15 as isize);
    *out.offset(3 as isize) += ta * *b.offset(8 as isize) + tb * *a.offset(8 as isize);
    *out.offset(8 as isize) += ta * *b.offset(3 as isize) + tb * *a.offset(3 as isize);
    t = *a.offset(3 as isize) * *b.offset(8 as isize) + *a.offset(8 as isize) * *b.offset(3 as isize);
    *out.offset(13 as isize) -= 0.05839917f32 * t;
    *out.offset(15 as isize) += 0.22617901f32 * t;

    ta = 0.28209479f32 * *a.offset(0 as isize) - 0.18022375f32 * *a.offset(6 as isize);
    tb = 0.28209479f32 * *b.offset(0 as isize) - 0.18022375f32 * *b.offset(6 as isize);
    *out.offset(4 as isize) += ta * *b.offset(4 as isize) + tb * *a.offset(4 as isize);
    t = *a.offset(4 as isize) * *b.offset(4 as isize);
    *out.offset(0 as isize) += 0.28209479f32 * t;
    *out.offset(6 as isize) -= 0.18022375f32 * t;

    ta = 0.15607835f32 * *a.offset(7 as isize);
    tb = 0.15607835f32 * *b.offset(7 as isize);
    *out.offset(4 as isize) += ta * *b.offset(5 as isize) + tb * *a.offset(5 as isize);
    *out.offset(5 as isize) += ta * *b.offset(4 as isize) + tb * *a.offset(4 as isize);
    t = *a.offset(4 as isize) * *b.offset(5 as isize) + *a.offset(5 as isize) * *b.offset(4 as isize);
    *out.offset(7 as isize) += 0.15607835f32 * t;

    ta = 0.22617901f32 * *a.offset(3 as isize) - 0.09403160f32 * *a.offset(13 as isize);
    tb = 0.22617901f32 * *b.offset(3 as isize) - 0.09403160f32 * *b.offset(13 as isize);
    *out.offset(4 as isize) += ta * *b.offset(9 as isize) + tb * *a.offset(9 as isize);
    *out.offset(9 as isize) += ta * *b.offset(4 as isize) + tb * *a.offset(4 as isize);
    t = *a.offset(4 as isize) * *b.offset(9 as isize) + *a.offset(9 as isize) * *b.offset(4 as isize);
    *out.offset(3 as isize) += 0.22617901f32 * t;
    *out.offset(13 as isize) -= 0.09403160f32 * t;

    ta = 0.18467439f32 * *a.offset(2 as isize) - 0.18806319f32 * *a.offset(12 as isize);
    tb = 0.18467439f32 * *b.offset(2 as isize) - 0.18806319f32 * *b.offset(12 as isize);
    *out.offset(4 as isize) += ta * *b.offset(10 as isize) + tb * *a.offset(10 as isize);
    *out.offset(10 as isize) = ta * *b.offset(4 as isize) + tb * *a.offset(4 as isize);
    t = *a.offset(4 as isize) * *b.offset(10 as isize) + *a.offset(10 as isize) * *b.offset(4 as isize);
    *out.offset(2 as isize) += 0.18467439f32 * t;
    *out.offset(12 as isize) -= 0.18806319f32 * t;

    ta = -0.05839917f32 * *a.offset(3 as isize) + 0.14567312f32 * *a.offset(13 as isize) + 0.09403160f32 * *a.offset(15 as isize);
    tb = -0.05839917f32 * *b.offset(3 as isize) + 0.14567312f32 * *b.offset(13 as isize) + 0.09403160f32 * *b.offset(15 as isize);
    *out.offset(4 as isize) += ta * *b.offset(11 as isize) + tb * *a.offset(11 as isize);
    *out.offset(11 as isize) += ta * *b.offset(4 as isize) + tb * *a.offset(4 as isize);
    t = *a.offset(4 as isize) * *b.offset(11 as isize) + *a.offset(11 as isize) * *b.offset(4 as isize);
    *out.offset(3 as isize) -= 0.05839917f32 * t;
    *out.offset(13 as isize) += 0.14567312f32 * t;
    *out.offset(15 as isize) += 0.09403160f32 * t;

    ta = 0.28209479f32 * *a.offset(0 as isize) + 0.09011186f32 * *a.offset(6 as isize) - 0.15607835f32 * *a.offset(8 as isize);
    tb = 0.28209479f32 * *b.offset(0 as isize) + 0.09011186f32 * *b.offset(6 as isize) - 0.15607835f32 * *b.offset(8 as isize);
    *out.offset(5 as isize) += ta * *b.offset(5 as isize) + tb * *a.offset(5 as isize);
    t = *a.offset(5 as isize) * *b.offset(5 as isize);
    *out.offset(0 as isize) += 0.28209479f32 * t;
    *out.offset(6 as isize) += 0.09011186f32 * t;
    *out.offset(8 as isize) -= 0.15607835f32 * t;

    ta = 0.14867701f32 * *a.offset(14 as isize);
    tb = 0.14867701f32 * *b.offset(14 as isize);
    *out.offset(5 as isize) += ta * *b.offset(9 as isize) + tb * *a.offset(9 as isize);
    *out.offset(9 as isize) += ta * *b.offset(5 as isize) + tb * *a.offset(5 as isize);
    t = *a.offset(5 as isize) * *b.offset(9 as isize) + *a.offset(9 as isize) * *b.offset(5 as isize);
    *out.offset(14 as isize) += 0.14867701f32 * t;

    ta = 0.18467439f32 * *a.offset(3 as isize) + 0.11516472f32 * *a.offset(13 as isize) - 0.14867701f32 * *a.offset(15 as isize);
    tb = 0.18467439f32 * *b.offset(3 as isize) + 0.11516472f32 * *b.offset(13 as isize) - 0.14867701f32 * *b.offset(15 as isize);
    *out.offset(5 as isize) += ta * *b.offset(10 as isize) + tb * *a.offset(10 as isize);
    *out.offset(10 as isize) += ta * *b.offset(5 as isize) + tb * *a.offset(5 as isize);
    t = *a.offset(5 as isize) * *b.offset(10 as isize) + *a.offset(10 as isize) * *b.offset(5 as isize);
    *out.offset(3 as isize) += 0.18467439f32 * t;
    *out.offset(13 as isize) += 0.11516472f32 * t;
    *out.offset(15 as isize) -= 0.14867701f32 * t;

    ta = 0.23359668f32 * *a.offset(2 as isize) + 0.05947080f32 * *a.offset(12 as isize) - 0.11516472f32 * *a.offset(14 as isize);
    tb = 0.23359668f32 * *b.offset(2 as isize) + 0.05947080f32 * *b.offset(12 as isize) - 0.11516472f32 * *b.offset(14 as isize);
    *out.offset(5 as isize) += ta * *b.offset(11 as isize) + tb * *a.offset(11 as isize);
    *out.offset(11 as isize) += ta * *b.offset(5 as isize) + tb * *a.offset(5 as isize);
    t = *a.offset(5 as isize) * *b.offset(11 as isize) + *a.offset(11 as isize) * *b.offset(5 as isize);
    *out.offset(2 as isize) += 0.23359668f32 * t;
    *out.offset(12 as isize) += 0.05947080f32 * t;
    *out.offset(14 as isize) -= 0.11516472f32 * t;

    ta = 0.28209479f32 * *a.offset(0 as isize);
    tb = 0.28209479f32 * *b.offset(0 as isize);
    *out.offset(6 as isize) += ta * *b.offset(6 as isize) + tb * *a.offset(6 as isize);
    t = *a.offset(6 as isize) * *b.offset(6 as isize);
    *out.offset(0 as isize) += 0.28209479f32 * t;
    *out.offset(6 as isize) += 0.18022376f32 * t;

    ta = 0.09011186f32 * *a.offset(6 as isize) + 0.28209479f32 * *a.offset(0 as isize) + 0.15607835f32 * *a.offset(8 as isize);
    tb = 0.09011186f32 * *b.offset(6 as isize) + 0.28209479f32 * *b.offset(0 as isize) + 0.15607835f32 * *b.offset(8 as isize);
    *out.offset(7 as isize) += ta * *b.offset(7 as isize) + tb * *a.offset(7 as isize);
    t = *a.offset(7 as isize) * *b.offset(7 as isize);
    *out.offset(6 as isize) += 0.09011186f32 * t;
    *out.offset(0 as isize) += 0.28209479f32 * t;
    *out.offset(8 as isize) += 0.15607835f32 * t;

    ta = 0.14867701f32 * *a.offset(9 as isize) + 0.18467439f32 * *a.offset(1 as isize) + 0.11516472f32 * *a.offset(11 as isize);
    tb = 0.14867701f32 * *b.offset(9 as isize) + 0.18467439f32 * *b.offset(1 as isize) + 0.11516472f32 * *b.offset(11 as isize);
    *out.offset(7 as isize) += ta * *b.offset(10 as isize) + tb * *a.offset(10 as isize);
    *out.offset(10 as isize) += ta * *b.offset(7 as isize) + tb * *a.offset(7 as isize);
    t = *a.offset(7 as isize) * *b.offset(10 as isize) + *a.offset(10 as isize) * *b.offset(7 as isize);
    *out.offset(9 as isize) += 0.14867701f32 * t;
    *out.offset(1 as isize) += 0.18467439f32 * t;
    *out.offset(11 as isize) += 0.11516472f32 * t;

    ta = 0.05947080f32 * *a.offset(12 as isize) + 0.23359668f32 * *a.offset(2 as isize) + 0.11516472f32 * *a.offset(14 as isize);
    tb = 0.05947080f32 * *b.offset(12 as isize) + 0.23359668f32 * *b.offset(2 as isize) + 0.11516472f32 * *b.offset(14 as isize);
    *out.offset(7 as isize) += ta * *b.offset(13 as isize) + tb * *a.offset(13 as isize);
    *out.offset(13 as isize) += ta * *b.offset(7 as isize) + tb * *a.offset(7 as isize);
    t = *a.offset(7 as isize) * *b.offset(13 as isize) + *a.offset(13 as isize) * *b.offset(7 as isize);
    *out.offset(12 as isize) += 0.05947080f32 * t;
    *out.offset(2 as isize) += 0.23359668f32 * t;
    *out.offset(14 as isize) += 0.11516472f32 * t;

    ta = 0.14867701f32 * *a.offset(15 as isize);
    tb = 0.14867701f32 * *b.offset(15 as isize);
    *out.offset(7 as isize) += ta * *b.offset(14 as isize) + tb * *a.offset(14 as isize);
    *out.offset(14 as isize) += ta * *b.offset(7 as isize) + tb * *a.offset(7 as isize);
    t = *a.offset(7 as isize) * *b.offset(14 as isize) + *a.offset(14 as isize) * *b.offset(7 as isize);
    *out.offset(15 as isize) += 0.14867701f32 * t;

    ta = 0.28209479f32 * *a.offset(0 as isize) - 0.18022375f32 * *a.offset(6 as isize);
    tb = 0.28209479f32 * *b.offset(0 as isize) - 0.18022375f32 * *b.offset(6 as isize);
    *out.offset(8 as isize) += ta * *b.offset(8 as isize) + tb * *a.offset(8 as isize);
    t = *a.offset(8 as isize) * *b.offset(8 as isize);
    *out.offset(0 as isize) += 0.28209479f32 * t;
    *out.offset(6 as isize) -= 0.18022375f32 * t;

    ta = -0.09403160f32 * *a.offset(11 as isize);
    tb = -0.09403160f32 * *b.offset(11 as isize);
    *out.offset(8 as isize) += ta * *b.offset(9 as isize) + tb * *a.offset(9 as isize);
    *out.offset(9 as isize) += ta * *b.offset(8 as isize) + tb * *a.offset(8 as isize);
    t = *a.offset(8 as isize) * *b.offset(9 as isize) + *a.offset(9 as isize) * *b.offset(8 as isize);
    *out.offset(11 as isize) -= 0.09403160f32 * t;

    ta = -0.09403160f32 * *a.offset(15 as isize);
    tb = -0.09403160f32 * *b.offset(15 as isize);
    *out.offset(8 as isize) += ta * *b.offset(13 as isize) + tb * *a.offset(13 as isize);
    *out.offset(13 as isize) += ta * *b.offset(8 as isize) + tb * *a.offset(8 as isize);
    t = *a.offset(8 as isize) * *b.offset(13 as isize) + *a.offset(13 as isize) * *b.offset(8 as isize);
    *out.offset(15 as isize) -= 0.09403160f32 * t;

    ta = 0.18467439f32 * *a.offset(2 as isize) - 0.18806319f32 * *a.offset(12 as isize);
    tb = 0.18467439f32 * *b.offset(2 as isize) - 0.18806319f32 * *b.offset(12 as isize);
    *out.offset(8 as isize) += ta * *b.offset(14 as isize) + tb * *a.offset(14 as isize);
    *out.offset(14 as isize) += ta * *b.offset(8 as isize) + tb * *a.offset(8 as isize);
    t = *a.offset(8 as isize) * *b.offset(14 as isize) + *a.offset(14 as isize) * *b.offset(8 as isize);
    *out.offset(2 as isize) += 0.18467439f32 * t;
    *out.offset(12 as isize) -= 0.18806319f32 * t;

    ta = -0.21026104f32 * *a.offset(6 as isize) + 0.28209479f32 * *a.offset(0 as isize);
    tb = -0.21026104f32 * *b.offset(6 as isize) + 0.28209479f32 * *b.offset(0 as isize);
    *out.offset(9 as isize) += ta * *b.offset(9 as isize) + tb * *a.offset(9 as isize);
    t = *a.offset(9 as isize) * *b.offset(9 as isize);
    *out.offset(6 as isize) -= 0.21026104f32 * t;
    *out.offset(0 as isize) += 0.28209479f32 * t;

    ta = 0.28209479f32 * *a.offset(0 as isize);
    tb = 0.28209479f32 * *b.offset(0 as isize);
    *out.offset(10 as isize) += ta * *b.offset(10 as isize) + tb * *a.offset(10 as isize);
    t = *a.offset(10 as isize) * *b.offset(10 as isize);
    *out.offset(0 as isize) += 0.28209479f32 * t;

    ta = 0.28209479f32 * *a.offset(0 as isize) + 0.12615663f32 * *a.offset(6 as isize) - 0.14567312f32 * *a.offset(8 as isize);
    tb = 0.28209479f32 * *b.offset(0 as isize) + 0.12615663f32 * *b.offset(6 as isize) - 0.14567312f32 * *b.offset(8 as isize);
    *out.offset(11 as isize) += ta * *b.offset(11 as isize) + tb * *a.offset(11 as isize);
    t = *a.offset(11 as isize) * *b.offset(11 as isize);
    *out.offset(0 as isize) += 0.28209479f32 * t;
    *out.offset(6 as isize) += 0.12615663f32 * t;
    *out.offset(8 as isize) -= 0.14567312f32 * t;

    ta = 0.28209479f32 * *a.offset(0 as isize) + 0.16820885f32 * *a.offset(6 as isize);
    tb = 0.28209479f32 * *b.offset(0 as isize) + 0.16820885f32 * *b.offset(6 as isize);
    *out.offset(12 as isize) += ta * *b.offset(12 as isize) + tb * *a.offset(12 as isize);
    t = *a.offset(12 as isize) * *b.offset(12 as isize);
    *out.offset(0 as isize) += 0.28209479f32 * t;
    *out.offset(6 as isize) += 0.16820885f32 * t;

    ta = 0.28209479f32 * *a.offset(0 as isize) + 0.14567312f32 * *a.offset(8 as isize) + 0.12615663f32 * *a.offset(6 as isize);
    tb = 0.28209479f32 * *b.offset(0 as isize) + 0.14567312f32 * *b.offset(8 as isize) + 0.12615663f32 * *b.offset(6 as isize);
    *out.offset(13 as isize) += ta * *b.offset(13 as isize) + tb * *a.offset(13 as isize);
    t = *a.offset(13 as isize) * *b.offset(13 as isize);
    *out.offset(0 as isize) += 0.28209479f32 * t;
    *out.offset(8 as isize) += 0.14567312f32 * t;
    *out.offset(6 as isize) += 0.12615663f32 * t;

    ta = 0.28209479f32 * *a.offset(0 as isize);
    tb = 0.28209479f32 * *b.offset(0 as isize);
    *out.offset(14 as isize) += ta * *b.offset(14 as isize) + tb * *a.offset(14 as isize);
    t = *a.offset(14 as isize) * *b.offset(14 as isize);
    *out.offset(0 as isize) += 0.28209479f32 * t;

    ta = 0.28209479f32 * *a.offset(0 as isize) - 0.21026104f32 * *a.offset(6 as isize);
    tb = 0.28209479f32 * *b.offset(0 as isize) - 0.21026104f32 * *b.offset(6 as isize);
    *out.offset(15 as isize) += ta * *b.offset(15 as isize) + tb * *a.offset(15 as isize);
    t = *a.offset(15 as isize) * *b.offset(15 as isize);
    *out.offset(0 as isize) += 0.28209479f32 * t;
    *out.offset(6 as isize) -= 0.21026104f32 * t;

    return out;
}
unsafe extern "C" fn rotate_X(out: *mut FLOAT, order: UINT, a: FLOAT, in_: *mut FLOAT) {
    *out.offset(0 as isize) = *in_.offset(0 as isize);

    *out.offset(1 as isize) = a * *in_.offset(2 as isize);
    *out.offset(2 as isize) = -a * *in_.offset(1 as isize);
    *out.offset(3 as isize) = *in_.offset(3 as isize);

    *out.offset(4 as isize) = a * *in_.offset(7 as isize);
    *out.offset(5 as isize) = -*in_.offset(5 as isize);
    *out.offset(6 as isize) = -0.5f32 * *in_.offset(6 as isize) - 0.8660253882f32 * *in_.offset(8 as isize);
    *out.offset(7 as isize) = -a * *in_.offset(4 as isize);
    *out.offset(8 as isize) = -0.8660253882f32 * *in_.offset(6 as isize) + 0.5f32 * *in_.offset(8 as isize);
    *out.offset(9 as isize) = -a * 0.7905694842f32 * *in_.offset(12 as isize) + a * 0.6123724580f32 * *in_.offset(14 as isize);

    *out.offset(10 as isize) = -*in_.offset(10 as isize);
    *out.offset(11 as isize) = -a * 0.6123724580f32 * *in_.offset(12 as isize) - a * 0.7905694842f32 * *in_.offset(14 as isize);
    *out.offset(12 as isize) = a * 0.7905694842f32 * *in_.offset(9 as isize) + a * 0.6123724580f32 * *in_.offset(11 as isize);
    *out.offset(13 as isize) = -0.25f32 * *in_.offset(13 as isize) - 0.9682458639f32 * *in_.offset(15 as isize);
    *out.offset(14 as isize) = -a * 0.6123724580f32 * *in_.offset(9 as isize) + a * 0.7905694842f32 * *in_.offset(11 as isize);
    *out.offset(15 as isize) = -0.9682458639f32 * *in_.offset(13 as isize) + 0.25f32 * *in_.offset(15 as isize);
    if order == 4 {
        return;
    }

    *out.offset(16 as isize) = -a * 0.9354143739f32 * *in_.offset(21 as isize) + a * 0.3535533845f32 * *in_.offset(23 as isize);
    *out.offset(17 as isize) = -0.75f32 * *in_.offset(17 as isize) + 0.6614378095f32 * *in_.offset(19 as isize);
    *out.offset(18 as isize) = -a * 0.3535533845f32 * *in_.offset(21 as isize) - a * 0.9354143739f32 * *in_.offset(23 as isize);
    *out.offset(19 as isize) = 0.6614378095f32 * *in_.offset(17 as isize) + 0.75f32 * *in_.offset(19 as isize);
    *out.offset(20 as isize) = 0.375f32 * *in_.offset(20 as isize) + 0.5590170026f32 * *in_.offset(22 as isize) + 0.7395099998f32 * *in_.offset(24 as isize);
    *out.offset(21 as isize) = a * 0.9354143739f32 * *in_.offset(16 as isize) + a * 0.3535533845f32 * *in_.offset(18 as isize);
    *out.offset(22 as isize) = 0.5590170026f32 * *in_.offset(20 as isize) + 0.5f32 * *in_.offset(22 as isize) - 0.6614378691f32 * *in_.offset(24 as isize);
    *out.offset(23 as isize) = -a * 0.3535533845f32 * *in_.offset(16 as isize) + a * 0.9354143739f32 * *in_.offset(18 as isize);
    *out.offset(24 as isize) = 0.7395099998f32 * *in_.offset(20 as isize) - 0.6614378691f32 * *in_.offset(22 as isize) + 0.125f32 * *in_.offset(24 as isize);
    if order == 5 {
        return;
    }

    *out.offset(25 as isize) = a * 0.7015607357f32 * *in_.offset(30 as isize) - a * 0.6846531630f32 * *in_.offset(32 as isize) + a * 0.1976423711f32 * *in_.offset(34 as isize);
    *out.offset(26 as isize) = -0.5f32 * *in_.offset(26 as isize) + 0.8660253882f32 * *in_.offset(28 as isize);
    *out.offset(27 as isize) = a * 0.5229125023f32 * *in_.offset(30 as isize) + a * 0.3061861992f32 * *in_.offset(32 as isize) - a * 0.7954951525f32 * *in_.offset(34 as isize);
    *out.offset(28 as isize) = 0.8660253882f32 * *in_.offset(26 as isize) + 0.5f32 * *in_.offset(28 as isize);
    *out.offset(29 as isize) = a * 0.4841229022f32 * *in_.offset(30 as isize) + a * 0.6614378691f32 * *in_.offset(32 as isize) + a * 0.5728219748f32 * *in_.offset(34 as isize);
    *out.offset(30 as isize) = -a * 0.7015607357f32 * *in_.offset(25 as isize) - a * 0.5229125023f32 * *in_.offset(27 as isize) - a * 0.4841229022f32 * *in_.offset(29 as isize);
    *out.offset(31 as isize) = 0.125f32 * *in_.offset(31 as isize) + 0.4050463140f32 * *in_.offset(33 as isize) + 0.9057110548f32 * *in_.offset(35 as isize);
    *out.offset(32 as isize) = a * 0.6846531630f32 * *in_.offset(25 as isize) - a * 0.3061861992f32 * *in_.offset(27 as isize) - a * 0.6614378691f32 * *in_.offset(29 as isize);
    *out.offset(33 as isize) = 0.4050463140f32 * *in_.offset(31 as isize) + 0.8125f32 * *in_.offset(33 as isize) - 0.4192627370f32 * *in_.offset(35 as isize);
    *out.offset(34 as isize) = -a * 0.1976423711f32 * *in_.offset(25 as isize) + a * 0.7954951525f32 * *in_.offset(27 as isize) - a * 0.5728219748f32 * *in_.offset(29 as isize);
    *out.offset(35 as isize) = 0.9057110548f32 * *in_.offset(31 as isize) - 0.4192627370f32 * *in_.offset(33 as isize) + 0.0624999329f32 * *in_.offset(35 as isize);
}
#[no_mangle]
pub unsafe extern "system" fn D3DXSHRotate(
    out: *mut FLOAT,
    order: UINT,
    matrix: *const D3DXMATRIX,
    in_0: *const FLOAT,
) -> *mut FLOAT {
    TRACE!("out %p, order %u, matrix %p, in %p\n", out, order, matrix, in_0);
    let mut alpha: FLOAT = 0.0;
    let mut beta: FLOAT = 0.0;
    let mut gamma: FLOAT = 0.0;
    let mut sinb: FLOAT = 0.0;
    let mut temp: [FLOAT; 36] = [0.0; 36];
    let mut temp1: [FLOAT; 36] = [0.0; 36];

    *out.offset(0 as isize) = *in_0.offset(0 as isize);

    if (order > D3DXSH_MAXORDER) || (order < D3DXSH_MINORDER) {
        return out;
    }

    if order <= 3 {
        *out.offset(1 as isize) = (*matrix).__bindgen_anon_1.m[1 as usize][1 as usize] * *in_0.offset(1 as isize)
            - (*matrix).__bindgen_anon_1.m[2 as usize][1 as usize] * *in_0.offset(2 as isize)
            + (*matrix).__bindgen_anon_1.m[0 as usize][1 as usize] * *in_0.offset(3 as isize);
        *out.offset(2 as isize) = -(*matrix).__bindgen_anon_1.m[1 as usize][2 as usize] * *in_0.offset(1 as isize)
            + (*matrix).__bindgen_anon_1.m[2 as usize][2 as usize] * *in_0.offset(2 as isize)
            - (*matrix).__bindgen_anon_1.m[0 as usize][2 as usize] * *in_0.offset(3 as isize);
        *out.offset(3 as isize) = (*matrix).__bindgen_anon_1.m[1 as usize][0 as usize] * *in_0.offset(1 as isize)
            - (*matrix).__bindgen_anon_1.m[2 as usize][0 as usize] * *in_0.offset(2 as isize)
            + (*matrix).__bindgen_anon_1.m[0 as usize][0 as usize] * *in_0.offset(3 as isize);

        if order == 3 {
            let mut coeff: [f32; 12] = [
                (*matrix).__bindgen_anon_1.m[1 as usize][0 as usize] * (*matrix).__bindgen_anon_1.m[0 as usize][0 as usize],
                (*matrix).__bindgen_anon_1.m[1 as usize][1 as usize] * (*matrix).__bindgen_anon_1.m[0 as usize][1 as usize],
                (*matrix).__bindgen_anon_1.m[1 as usize][1 as usize] * (*matrix).__bindgen_anon_1.m[2 as usize][1 as usize],
                (*matrix).__bindgen_anon_1.m[1 as usize][0 as usize] * (*matrix).__bindgen_anon_1.m[2 as usize][0 as usize],
                (*matrix).__bindgen_anon_1.m[2 as usize][0 as usize] * (*matrix).__bindgen_anon_1.m[2 as usize][0 as usize],
                (*matrix).__bindgen_anon_1.m[2 as usize][1 as usize] * (*matrix).__bindgen_anon_1.m[2 as usize][1 as usize],
                (*matrix).__bindgen_anon_1.m[0 as usize][0 as usize] * (*matrix).__bindgen_anon_1.m[2 as usize][0 as usize],
                (*matrix).__bindgen_anon_1.m[0 as usize][1 as usize] * (*matrix).__bindgen_anon_1.m[2 as usize][1 as usize],
                (*matrix).__bindgen_anon_1.m[0 as usize][1 as usize] * (*matrix).__bindgen_anon_1.m[0 as usize][1 as usize],
                (*matrix).__bindgen_anon_1.m[1 as usize][0 as usize] * (*matrix).__bindgen_anon_1.m[1 as usize][0 as usize],
                (*matrix).__bindgen_anon_1.m[1 as usize][1 as usize] * (*matrix).__bindgen_anon_1.m[1 as usize][1 as usize],
                (*matrix).__bindgen_anon_1.m[0 as usize][0 as usize] * (*matrix).__bindgen_anon_1.m[0 as usize][0 as usize],
            ];

            *out.offset(4 as isize) = ((*matrix).__bindgen_anon_1.m[1 as usize][1 as usize] * (*matrix).__bindgen_anon_1.m[0 as usize][0 as usize]
                + (*matrix).__bindgen_anon_1.m[0 as usize][1 as usize] * (*matrix).__bindgen_anon_1.m[1 as usize][0 as usize])
                * *in_0.offset(4 as isize);
            *out.offset(4 as isize) -= ((*matrix).__bindgen_anon_1.m[1 as usize][0 as usize] * (*matrix).__bindgen_anon_1.m[2 as usize][1 as usize]
                + (*matrix).__bindgen_anon_1.m[1 as usize][1 as usize] * (*matrix).__bindgen_anon_1.m[2 as usize][0 as usize])
                * *in_0.offset(5 as isize);
            *out.offset(4 as isize) += 1.7320508076f32 * (*matrix).__bindgen_anon_1.m[2 as usize][0 as usize] * (*matrix).__bindgen_anon_1.m[2 as usize][1 as usize] * *in_0.offset(6 as isize);
            *out.offset(4 as isize) -= ((*matrix).__bindgen_anon_1.m[0 as usize][1 as usize] * (*matrix).__bindgen_anon_1.m[2 as usize][0 as usize]
                + (*matrix).__bindgen_anon_1.m[0 as usize][0 as usize] * (*matrix).__bindgen_anon_1.m[2 as usize][1 as usize])
                * *in_0.offset(7 as isize);
            *out.offset(4 as isize) += ((*matrix).__bindgen_anon_1.m[0 as usize][0 as usize] * (*matrix).__bindgen_anon_1.m[0 as usize][1 as usize]
                - (*matrix).__bindgen_anon_1.m[1 as usize][0 as usize] * (*matrix).__bindgen_anon_1.m[1 as usize][1 as usize])
                * *in_0.offset(8 as isize);

            *out.offset(5 as isize) = ((*matrix).__bindgen_anon_1.m[1 as usize][1 as usize] * (*matrix).__bindgen_anon_1.m[2 as usize][2 as usize]
                + (*matrix).__bindgen_anon_1.m[1 as usize][2 as usize] * (*matrix).__bindgen_anon_1.m[2 as usize][1 as usize])
                * *in_0.offset(5 as isize);
            *out.offset(5 as isize) -= ((*matrix).__bindgen_anon_1.m[1 as usize][1 as usize] * (*matrix).__bindgen_anon_1.m[0 as usize][2 as usize]
                + (*matrix).__bindgen_anon_1.m[1 as usize][2 as usize] * (*matrix).__bindgen_anon_1.m[0 as usize][1 as usize])
                * *in_0.offset(4 as isize);
            *out.offset(5 as isize) -= 1.7320508076f32 * (*matrix).__bindgen_anon_1.m[2 as usize][2 as usize] * (*matrix).__bindgen_anon_1.m[2 as usize][1 as usize] * *in_0.offset(6 as isize);
            *out.offset(5 as isize) += ((*matrix).__bindgen_anon_1.m[0 as usize][2 as usize] * (*matrix).__bindgen_anon_1.m[2 as usize][1 as usize]
                + (*matrix).__bindgen_anon_1.m[0 as usize][1 as usize] * (*matrix).__bindgen_anon_1.m[2 as usize][2 as usize])
                * *in_0.offset(7 as isize);
            *out.offset(5 as isize) -= ((*matrix).__bindgen_anon_1.m[0 as usize][1 as usize] * (*matrix).__bindgen_anon_1.m[0 as usize][2 as usize]
                - (*matrix).__bindgen_anon_1.m[1 as usize][1 as usize] * (*matrix).__bindgen_anon_1.m[1 as usize][2 as usize])
                * *in_0.offset(8 as isize);

            *out.offset(6 as isize) = ((*matrix).__bindgen_anon_1.m[2 as usize][2 as usize] * (*matrix).__bindgen_anon_1.m[2 as usize][2 as usize]
                - 0.5f32 * (coeff[4 as usize] + coeff[5 as usize]))
                * *in_0.offset(6 as isize);
            *out.offset(6 as isize) -= (0.5773502692f32 * (coeff[0 as usize] + coeff[1 as usize])
                - 1.1547005384f32 * (*matrix).__bindgen_anon_1.m[1 as usize][2 as usize] * (*matrix).__bindgen_anon_1.m[0 as usize][2 as usize])
                * *in_0.offset(4 as isize);
            *out.offset(6 as isize) += (0.5773502692f32 * (coeff[2 as usize] + coeff[3 as usize])
                - 1.1547005384f32 * (*matrix).__bindgen_anon_1.m[1 as usize][2 as usize] * (*matrix).__bindgen_anon_1.m[2 as usize][2 as usize])
                * *in_0.offset(5 as isize);
            *out.offset(6 as isize) += (0.5773502692f32 * (coeff[6 as usize] + coeff[7 as usize])
                - 1.1547005384f32 * (*matrix).__bindgen_anon_1.m[0 as usize][2 as usize] * (*matrix).__bindgen_anon_1.m[2 as usize][2 as usize])
                * *in_0.offset(7 as isize);
            *out.offset(6 as isize) += (0.2886751347f32 * (coeff[9 as usize] - coeff[8 as usize] + coeff[10 as usize] - coeff[11 as usize])
                - 0.5773502692f32 * ((*matrix).__bindgen_anon_1.m[1 as usize][2 as usize] * (*matrix).__bindgen_anon_1.m[1 as usize][2 as usize]
                    - (*matrix).__bindgen_anon_1.m[0 as usize][2 as usize] * (*matrix).__bindgen_anon_1.m[0 as usize][2 as usize]))
                * *in_0.offset(8 as isize);

            *out.offset(7 as isize) = ((*matrix).__bindgen_anon_1.m[0 as usize][0 as usize] * (*matrix).__bindgen_anon_1.m[2 as usize][2 as usize]
                + (*matrix).__bindgen_anon_1.m[0 as usize][2 as usize] * (*matrix).__bindgen_anon_1.m[2 as usize][0 as usize])
                * *in_0.offset(7 as isize);
            *out.offset(7 as isize) -= ((*matrix).__bindgen_anon_1.m[1 as usize][0 as usize] * (*matrix).__bindgen_anon_1.m[0 as usize][2 as usize]
                + (*matrix).__bindgen_anon_1.m[1 as usize][2 as usize] * (*matrix).__bindgen_anon_1.m[0 as usize][0 as usize])
                * *in_0.offset(4 as isize);
            *out.offset(7 as isize) += ((*matrix).__bindgen_anon_1.m[1 as usize][0 as usize] * (*matrix).__bindgen_anon_1.m[2 as usize][2 as usize]
                + (*matrix).__bindgen_anon_1.m[1 as usize][2 as usize] * (*matrix).__bindgen_anon_1.m[2 as usize][0 as usize])
                * *in_0.offset(5 as isize);
            *out.offset(7 as isize) -= 1.7320508076f32 * (*matrix).__bindgen_anon_1.m[2 as usize][2 as usize] * (*matrix).__bindgen_anon_1.m[2 as usize][0 as usize] * *in_0.offset(6 as isize);
            *out.offset(7 as isize) -= ((*matrix).__bindgen_anon_1.m[0 as usize][0 as usize] * (*matrix).__bindgen_anon_1.m[0 as usize][2 as usize]
                - (*matrix).__bindgen_anon_1.m[1 as usize][0 as usize] * (*matrix).__bindgen_anon_1.m[1 as usize][2 as usize])
                * *in_0.offset(8 as isize);

            *out.offset(8 as isize) = 0.5f32 * (coeff[11 as usize] - coeff[8 as usize] - coeff[9 as usize] + coeff[10 as usize]) * *in_0.offset(8 as isize);
            *out.offset(8 as isize) += (coeff[0 as usize] - coeff[1 as usize]) * *in_0.offset(4 as isize);
            *out.offset(8 as isize) += (coeff[2 as usize] - coeff[3 as usize]) * *in_0.offset(5 as isize);
            *out.offset(8 as isize) += 0.86602540f32 * (coeff[4 as usize] - coeff[5 as usize]) * *in_0.offset(6 as isize);
            *out.offset(8 as isize) += (coeff[7 as usize] - coeff[6 as usize]) * *in_0.offset(7 as isize);
        }

        return out;
    }

    if fabsf((*matrix).__bindgen_anon_1.m[2 as usize][2 as usize]) != 1.0f32 {
        sinb = sqrtf(1.0f32 - (*matrix).__bindgen_anon_1.m[2 as usize][2 as usize] * (*matrix).__bindgen_anon_1.m[2 as usize][2 as usize]);
        alpha = atan2f((*matrix).__bindgen_anon_1.m[2 as usize][1 as usize] / sinb, (*matrix).__bindgen_anon_1.m[2 as usize][0 as usize] / sinb);
        beta = atan2f(sinb, (*matrix).__bindgen_anon_1.m[2 as usize][2 as usize]);
        gamma = atan2f((*matrix).__bindgen_anon_1.m[1 as usize][2 as usize] / sinb, -(*matrix).__bindgen_anon_1.m[0 as usize][2 as usize] / sinb);
    } else {
        alpha = atan2f((*matrix).__bindgen_anon_1.m[0 as usize][1 as usize], (*matrix).__bindgen_anon_1.m[0 as usize][0 as usize]);
        beta = 0.0f32;
        gamma = 0.0f32;
    }

    D3DXSHRotateZ(temp.as_mut_ptr(), order, gamma, in_0);
    rotate_X(temp1.as_mut_ptr(), order, 1.0f32, temp.as_mut_ptr());
    D3DXSHRotateZ(temp.as_mut_ptr(), order, beta, temp1.as_ptr());
    rotate_X(temp1.as_mut_ptr(), order, -1.0f32, temp.as_mut_ptr());
    D3DXSHRotateZ(out, order, alpha, temp1.as_ptr());

    return out;
}
#[no_mangle]
pub unsafe extern "system" fn D3DXSHRotateZ(
    mut out: *mut FLOAT,
    mut order: UINT,
    mut angle: FLOAT,
    mut in_0: *const FLOAT,
) -> *mut FLOAT {
    TRACE!("out %p, order %u, angle %f, in %p\n", out, order, angle, in_0);
    let mut i: UINT;
    let mut sum: UINT = 0;
    let mut c: [FLOAT; 5] = [0.0; 5];
    let mut s: [FLOAT; 5] = [0.0; 5];

    order = min!(max!(order, D3DXSH_MINORDER), D3DXSH_MAXORDER);

    *out.offset(0 as isize) = *in_0.offset(0 as isize);

    i = 1;
    while i < order {
        let mut j: UINT;
        c[i.wrapping_sub(1) as usize] =
            cosf((i as FLOAT) * angle);
        s[i.wrapping_sub(1) as usize] =
            sinf((i as FLOAT) * angle);
        sum = sum.wrapping_add(i.wrapping_mul(2));

        *out.offset(sum.wrapping_sub(i) as isize) =
            c[i.wrapping_sub(1) as usize] * *in_0.offset(sum.wrapping_sub(i) as isize);
        *out.offset(sum.wrapping_sub(i) as isize) +=
            s[i.wrapping_sub(1) as usize] * *in_0.offset(sum.wrapping_add(i) as isize);

        j = i.wrapping_sub(1);
        while j > 0 {
            *out.offset(sum.wrapping_sub(j) as isize) = 0.0f32 as FLOAT;
            *out.offset(sum.wrapping_sub(j) as isize) =
                c[j.wrapping_sub(1) as usize] * *in_0.offset(sum.wrapping_sub(j) as isize);
            *out.offset(sum.wrapping_sub(j) as isize) +=
                s[j.wrapping_sub(1) as usize] * *in_0.offset(sum.wrapping_add(j) as isize);
            j = j.wrapping_sub(1);
        }

        if in_0 == out as *const FLOAT {
            *out.offset(sum as isize) = 0.0f32 as FLOAT;
        } else {
            *out.offset(sum as isize) = *in_0.offset(sum as isize);
        }

        j = 1;
        while j < i {
            *out.offset(sum.wrapping_add(j) as isize) = 0.0f32 as FLOAT;
            *out.offset(sum.wrapping_add(j) as isize) =
                -s[j.wrapping_sub(1) as usize] * *in_0.offset(sum.wrapping_sub(j) as isize);
            *out.offset(sum.wrapping_add(j) as isize) +=
                c[j.wrapping_sub(1) as usize] * *in_0.offset(sum.wrapping_add(j) as isize);
            j = j.wrapping_add(1);
        }

        *out.offset(sum.wrapping_add(i) as isize) =
            -s[i.wrapping_sub(1) as usize] * *in_0.offset(sum.wrapping_sub(i) as isize);
        *out.offset(sum.wrapping_add(i) as isize) +=
            c[i.wrapping_sub(1) as usize] * *in_0.offset(sum.wrapping_add(i) as isize);

        i = i.wrapping_add(1);
    }

    return out;
}
#[no_mangle]
pub unsafe extern "system" fn D3DXSHScale(out: *mut FLOAT, order: UINT, a: *const FLOAT, scale: FLOAT) -> *mut FLOAT {
    TRACE!("out %p, order %u, a %p, scale %f\n", out, order, a, scale);
    let mut i: UINT = 0;

    while i < order.wrapping_mul(order) {
        *out.offset(i as isize) = *a.offset(i as isize) * scale;
        i = i.wrapping_add(1);
    }

    return out;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXIntersectTri(
    p0: *const D3DXVECTOR3,
    p1: *const D3DXVECTOR3,
    p2: *const D3DXVECTOR3,
    praypos: *const D3DXVECTOR3,
    praydir: *const D3DXVECTOR3,
    pu: *mut FLOAT,
    pv: *mut FLOAT,
    pdist: *mut FLOAT,
) -> BOOL {
    TRACE!("p0 %p, p1 %p, p2 %p, praypos %p, praydir %p, pu %p, pv %p, pdist %p.\n",
            p0, p1, p2, praypos, praydir, pu, pv, pdist);
    let mut m: D3DXMATRIX = core::mem::zeroed();
    let mut vec: D3DXVECTOR4 = core::mem::zeroed();

    m.__bindgen_anon_1.m[0][0] = (*p1).x - (*p0).x;
    m.__bindgen_anon_1.m[1][0] = (*p2).x - (*p0).x;
    m.__bindgen_anon_1.m[2][0] = -(*praydir).x;
    m.__bindgen_anon_1.m[3][0] = 0.0f32;
    m.__bindgen_anon_1.m[0][1] = (*p1).y - (*p0).y;
    m.__bindgen_anon_1.m[1][1] = (*p2).y - (*p0).y;
    m.__bindgen_anon_1.m[2][1] = -(*praydir).y;
    m.__bindgen_anon_1.m[3][1] = 0.0f32;
    m.__bindgen_anon_1.m[0][2] = (*p1).z - (*p0).z;
    m.__bindgen_anon_1.m[1][2] = (*p2).z - (*p0).z;
    m.__bindgen_anon_1.m[2][2] = -(*praydir).z;
    m.__bindgen_anon_1.m[3][2] = 0.0f32;
    m.__bindgen_anon_1.m[0][3] = 0.0f32;
    m.__bindgen_anon_1.m[1][3] = 0.0f32;
    m.__bindgen_anon_1.m[2][3] = 0.0f32;
    m.__bindgen_anon_1.m[3][3] = 1.0f32;

    vec.x = (*praypos).x - (*p0).x;
    vec.y = (*praypos).y - (*p0).y;
    vec.z = (*praypos).z - (*p0).z;
    vec.w = 0.0f32;

    if !D3DXMatrixInverse(&raw mut m, core::ptr::null_mut(), &raw mut m).is_null() {
        D3DXVec4Transform(&raw mut vec, &raw mut vec, &raw mut m);
        if vec.x >= 0.0f32 && vec.y >= 0.0f32 && vec.x + vec.y <= 1.0f32 && vec.z >= 0.0f32 {
            if !pu.is_null() {
                *pu = vec.x;
            }
            if !pv.is_null() {
                *pv = vec.y;
            }
            if !pdist.is_null() {
                *pdist = fabsf(vec.z);
            }
            return (TRUE) as BOOL;
        }
    }

    return (FALSE) as BOOL;
}
#[no_mangle]
pub unsafe extern "system" fn D3DXSphereBoundProbe(center: *const D3DXVECTOR3, radius: f32, ray_position: *const D3DXVECTOR3, ray_direction: *const D3DXVECTOR3) -> BOOL {
    let mut difference: D3DXVECTOR3 = core::mem::zeroed();
    let a: f32;
    let b: f32;
    let c: f32;
    let d: f32;

    D3DXVec3Subtract(&mut difference, ray_position, center);
    c = D3DXVec3LengthSq(&mut difference) - radius * radius;
    if c < 0.0f32 {
        return (TRUE) as BOOL;
    }
    a = D3DXVec3LengthSq(ray_direction);
    b = D3DXVec3Dot(&mut difference, ray_direction);
    d = b * b - a * c;

    (d >= 0.0f32 && (b <= 0.0f32 || d > b * b)) as BOOL
}
#[no_mangle]
pub unsafe extern "system" fn D3DXBoxBoundProbe(
    pmin: *const D3DXVECTOR3,
    pmax: *const D3DXVECTOR3,
    prayposition: *const D3DXVECTOR3,
    praydirection: *const D3DXVECTOR3,
) -> BOOL {
    let mut div: FLOAT;
    let mut tmin: FLOAT;
    let mut tmax: FLOAT;
    let mut tymin: FLOAT;
    let mut tymax: FLOAT;
    let mut tzmin: FLOAT;
    let mut tzmax: FLOAT;

    div = 1.0f32 / (*praydirection).x;
    if div >= 0.0f32 {
        tmin = ((*pmin).x - (*prayposition).x) * div;
        tmax = ((*pmax).x - (*prayposition).x) * div;
    } else {
        tmin = ((*pmax).x - (*prayposition).x) * div;
        tmax = ((*pmin).x - (*prayposition).x) * div;
    }

    if tmax < 0.0f32 {
        return (FALSE) as BOOL;
    }

    div = 1.0f32 / (*praydirection).y;
    if div >= 0.0f32 {
        tymin = ((*pmin).y - (*prayposition).y) * div;
        tymax = ((*pmax).y - (*prayposition).y) * div;
    } else {
        tymin = ((*pmax).y - (*prayposition).y) * div;
        tymax = ((*pmin).y - (*prayposition).y) * div;
    }

    if tymax < 0.0f32 || tmin > tymax || tymin > tmax {
        return (FALSE) as BOOL;
    }

    if tymin > tmin {
        tmin = tymin;
    }
    if tymax < tmax {
        tmax = tymax;
    }

    div = 1.0f32 / (*praydirection).z;
    if div >= 0.0f32 {
        tzmin = ((*pmin).z - (*prayposition).z) * div;
        tzmax = ((*pmax).z - (*prayposition).z) * div;
    } else {
        tzmin = ((*pmax).z - (*prayposition).z) * div;
        tzmax = ((*pmin).z - (*prayposition).z) * div;
    }

    if tzmax < 0.0f32 || tmin > tzmax || tzmin > tmax {
        return (FALSE) as BOOL;
    }

    (TRUE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn D3DXComputeBoundingBox(
    pfirstposition: *const D3DXVECTOR3,
    numvertices: DWORD,
    dwstride: DWORD,
    pmin: *mut D3DXVECTOR3,
    pmax: *mut D3DXVECTOR3,
) -> HRESULT {
    let mut vec: D3DXVECTOR3 = D3DXVECTOR3 { x: 0.0, y: 0.0, z: 0.0 };
    let mut i: ::core::ffi::c_uint;

    if pfirstposition.is_null() || pmin.is_null() || pmax.is_null() {
        return D3DERR_INVALIDCALL;
    }

    *pmin = *pfirstposition;
    *pmax = *pmin;

    i = 0 as ::core::ffi::c_uint;
    while i < numvertices {
        vec = *((pfirstposition as *const ::core::ffi::c_char)
            .offset(dwstride.wrapping_mul(i) as isize)
            as *const D3DXVECTOR3);

        if vec.x < (*pmin).x {
            (*pmin).x = vec.x;
        }
        if vec.x > (*pmax).x {
            (*pmax).x = vec.x;
        }

        if vec.y < (*pmin).y {
            (*pmin).y = vec.y;
        }
        if vec.y > (*pmax).y {
            (*pmax).y = vec.y;
        }

        if vec.z < (*pmin).z {
            (*pmin).z = vec.z;
        }
        if vec.z > (*pmax).z {
            (*pmax).z = vec.z;
        }

        i = i.wrapping_add(1);
    }

    return D3D_OK;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXComputeBoundingSphere(
    pfirstposition: *const D3DXVECTOR3,
    numvertices: DWORD,
    dwstride: DWORD,
    pcenter: *mut D3DXVECTOR3,
    pradius: *mut f32,
) -> HRESULT {
    let mut temp: D3DXVECTOR3 = _D3DVECTOR {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };
    let mut d: FLOAT = 0.0;
    let mut i: core::ffi::c_uint = 0;

    if pfirstposition.is_null() || pcenter.is_null() || pradius.is_null() {
        return D3DERR_INVALIDCALL;
    }

    temp.x = 0.0f32;
    temp.y = 0.0f32;
    temp.z = 0.0f32;
    *pradius = 0.0f32;

    i = 0;
    while i < numvertices {
        D3DXVec3Add(
            &mut temp,
            &mut temp,
            (pfirstposition as *const core::ffi::c_char)
                .offset((dwstride as core::ffi::c_uint).wrapping_mul(i) as isize)
                as *const D3DXVECTOR3,
        );
        i = i.wrapping_add(1);
    }

    D3DXVec3Scale(pcenter, &mut temp, 1.0f32 / (numvertices as FLOAT));

    i = 0;
    while i < numvertices {
        d = D3DXVec3Length(D3DXVec3Subtract(
            &mut temp,
            (pfirstposition as *const core::ffi::c_char)
                .offset((dwstride as core::ffi::c_uint).wrapping_mul(i) as isize)
                as *const D3DXVECTOR3,
            pcenter,
        ));
        if d > *pradius {
            *pradius = d;
        }
        i = i.wrapping_add(1);
    }

    D3D_OK
}

// COM vtable tables — generated from math.c by vtbl_gen.py
/// math.c:1149 `static const ID3DXMatrixStackVtbl ID3DXMatrixStack_Vtbl`  (slot order: rust:types_amd64.rs)
pub static ID3DXMatrixStack_Vtbl: ID3DXMatrixStackVtbl = ID3DXMatrixStackVtbl {
    QueryInterface: Some(ID3DXMatrixStackImpl_QueryInterface),
    AddRef: Some(ID3DXMatrixStackImpl_AddRef),
    Release: Some(ID3DXMatrixStackImpl_Release),
    Pop: Some(ID3DXMatrixStackImpl_Pop),
    Push: Some(ID3DXMatrixStackImpl_Push),
    LoadIdentity: Some(ID3DXMatrixStackImpl_LoadIdentity),
    LoadMatrix: Some(ID3DXMatrixStackImpl_LoadMatrix),
    MultMatrix: Some(ID3DXMatrixStackImpl_MultMatrix),
    MultMatrixLocal: Some(ID3DXMatrixStackImpl_MultMatrixLocal),
    RotateAxis: Some(ID3DXMatrixStackImpl_RotateAxis),
    RotateAxisLocal: Some(ID3DXMatrixStackImpl_RotateAxisLocal),
    RotateYawPitchRoll: Some(ID3DXMatrixStackImpl_RotateYawPitchRoll),
    RotateYawPitchRollLocal: Some(ID3DXMatrixStackImpl_RotateYawPitchRollLocal),
    Scale: Some(ID3DXMatrixStackImpl_Scale),
    ScaleLocal: Some(ID3DXMatrixStackImpl_ScaleLocal),
    Translate: Some(ID3DXMatrixStackImpl_Translate),
    TranslateLocal: Some(ID3DXMatrixStackImpl_TranslateLocal),
    GetTop: Some(ID3DXMatrixStackImpl_GetTop),
};


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * Mathematical operations specific to D3DX9.
//  *
//  * Copyright (C) 2008 David Adam
//  * Copyright (C) 2008 Luis Busquets
//  * Copyright (C) 2008 Jérôme Gardou
//  * Copyright (C) 2008 Philip Nilsson
//  * Copyright (C) 2008 Henri Verbeet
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
// #include <f32.h>
//
// #include "d3dx9_private.h"
//
// WINE_DEFAULT_DEBUG_CHANNEL(d3dx);
//
// struct ID3DXMatrixStackImpl
// {
//   ID3DXMatrixStack ID3DXMatrixStack_iface;
//   LONG ref;
//
//   unsigned int current;
//   unsigned int stack_size;
//   D3DXMATRIX *stack;
// };
//
// static const unsigned int INITIAL_STACK_SIZE = 32;
//
// /*_________________D3DXColor____________________*/
//
// D3DXCOLOR*  D3DXColorAdjustContrast(D3DXCOLOR *pout, const D3DXCOLOR *pc, FLOAT s)
// {
//     TRACE("pout %p, pc %p, s %f\n", pout, pc, s);
//
//     pout->r = 0.5f + s * (pc->r - 0.5f);
//     pout->g = 0.5f + s * (pc->g - 0.5f);
//     pout->b = 0.5f + s * (pc->b - 0.5f);
//     pout->a = pc->a;
//     return pout;
// }
//
// D3DXCOLOR*  D3DXColorAdjustSaturation(D3DXCOLOR *pout, const D3DXCOLOR *pc, FLOAT s)
// {
//     FLOAT grey;
//
//     TRACE("pout %p, pc %p, s %f\n", pout, pc, s);
//
//     grey = pc->r * 0.2125f + pc->g * 0.7154f + pc->b * 0.0721f;
//     pout->r = grey + s * (pc->r - grey);
//     pout->g = grey + s * (pc->g - grey);
//     pout->b = grey + s * (pc->b - grey);
//     pout->a = pc->a;
//     return pout;
// }
//
// /*_________________Misc__________________________*/
//
// FLOAT WINAPI D3DXFresnelTerm(FLOAT costheta, FLOAT refractionindex)
// {
//     FLOAT a, d, g, result;
//
//     TRACE("costheta %f, refractionindex %f\n", costheta, refractionindex);
//
//     g = sqrtf(refractionindex * refractionindex + costheta * costheta - 1.0f);
//     a = g + costheta;
//     d = g - costheta;
//     result = (costheta * a - 1.0f) * (costheta * a - 1.0f) / ((costheta * d + 1.0f) * (costheta * d + 1.0f)) + 1.0f;
//     result *= 0.5f * d * d / (a * a);
//
//     return result;
// }
//
// /*_________________D3DXMatrix____________________*/
//
// D3DXMATRIX *  D3DXMatrixAffineTransformation(D3DXMATRIX *out, FLOAT scaling, const D3DXVECTOR3 *rotationcenter,
//         const D3DXQUATERNION *rotation, const D3DXVECTOR3 *translation)
// {
//     TRACE("out %p, scaling %f, rotationcenter %p, rotation %p, translation %p\n",
//             out, scaling, rotationcenter, rotation, translation);
//
//     D3DXMatrixIdentity(out);
//
//     if (rotation)
//     {
//         FLOAT temp00, temp01, temp02, temp10, temp11, temp12, temp20, temp21, temp22;
//
//         temp00 = 1.0f - 2.0f * (rotation->y * rotation->y + rotation->z * rotation->z);
//         temp01 = 2.0f * (rotation->x * rotation->y + rotation->z * rotation->w);
//         temp02 = 2.0f * (rotation->x * rotation->z - rotation->y * rotation->w);
//         temp10 = 2.0f * (rotation->x * rotation->y - rotation->z * rotation->w);
//         temp11 = 1.0f - 2.0f * (rotation->x * rotation->x + rotation->z * rotation->z);
//         temp12 = 2.0f * (rotation->y * rotation->z + rotation->x * rotation->w);
//         temp20 = 2.0f * (rotation->x * rotation->z + rotation->y * rotation->w);
//         temp21 = 2.0f * (rotation->y * rotation->z - rotation->x * rotation->w);
//         temp22 = 1.0f - 2.0f * (rotation->x * rotation->x + rotation->y * rotation->y);
//
//         out->m[0][0] = scaling * temp00;
//         out->m[0][1] = scaling * temp01;
//         out->m[0][2] = scaling * temp02;
//         out->m[1][0] = scaling * temp10;
//         out->m[1][1] = scaling * temp11;
//         out->m[1][2] = scaling * temp12;
//         out->m[2][0] = scaling * temp20;
//         out->m[2][1] = scaling * temp21;
//         out->m[2][2] = scaling * temp22;
//
//         if (rotationcenter)
//         {
//             out->m[3][0] = rotationcenter->x * (1.0f - temp00) - rotationcenter->y * temp10
//                     - rotationcenter->z * temp20;
//             out->m[3][1] = rotationcenter->y * (1.0f - temp11) - rotationcenter->x * temp01
//                     - rotationcenter->z * temp21;
//             out->m[3][2] = rotationcenter->z * (1.0f - temp22) - rotationcenter->x * temp02
//                     - rotationcenter->y * temp12;
//         }
//     }
//     else
//     {
//         out->m[0][0] = scaling;
//         out->m[1][1] = scaling;
//         out->m[2][2] = scaling;
//     }
//
//     if (translation)
//     {
//         out->m[3][0] += translation->x;
//         out->m[3][1] += translation->y;
//         out->m[3][2] += translation->z;
//     }
//
//     return out;
// }
//
// D3DXMATRIX *  D3DXMatrixAffineTransformation2D(D3DXMATRIX *out, FLOAT scaling,
//         const D3DXVECTOR2 *rotationcenter, FLOAT rotation, const D3DXVECTOR2 *translation)
// {
//     FLOAT tmp1, tmp2, s;
//
//     TRACE("out %p, scaling %f, rotationcenter %p, rotation %f, translation %p\n",
//             out, scaling, rotationcenter, rotation, translation);
//
//     s = sinf(rotation / 2.0f);
//     tmp1 = 1.0f - 2.0f * s * s;
//     tmp2 = 2.0f * s * cosf(rotation / 2.0f);
//
//     D3DXMatrixIdentity(out);
//     out->m[0][0] = scaling * tmp1;
//     out->m[0][1] = scaling * tmp2;
//     out->m[1][0] = -scaling * tmp2;
//     out->m[1][1] = scaling * tmp1;
//
//     if (rotationcenter)
//     {
//         FLOAT x, y;
//
//         x = rotationcenter->x;
//         y = rotationcenter->y;
//
//         out->m[3][0] = y * tmp2 - x * tmp1 + x;
//         out->m[3][1] = -x * tmp2 - y * tmp1 + y;
//     }
//
//     if (translation)
//     {
//         out->m[3][0] += translation->x;
//         out->m[3][1] += translation->y;
//     }
//
//     return out;
// }
//
// HRESULT WINAPI D3DXMatrixDecompose(D3DXVECTOR3 *poutscale, D3DXQUATERNION *poutrotation, D3DXVECTOR3 *pouttranslation, const D3DXMATRIX *pm)
// {
//     D3DXMATRIX normalized;
//     D3DXVECTOR3 vec;
//
//     TRACE("poutscale %p, poutrotation %p, pouttranslation %p, pm %p\n", poutscale, poutrotation, pouttranslation, pm);
//
//     /*Compute the scaling part.*/
//     vec.x = pm->m[0][0];
//     vec.y = pm->m[0][1];
//     vec.z = pm->m[0][2];
//     poutscale->x = D3DXVec3Length(&vec);
//
//     vec.x = pm->m[1][0];
//     vec.y = pm->m[1][1];
//     vec.z = pm->m[1][2];
//     poutscale->y = D3DXVec3Length(&vec);
//
//     vec.x = pm->m[2][0];
//     vec.y = pm->m[2][1];
//     vec.z = pm->m[2][2];
//     poutscale->z = D3DXVec3Length(&vec);
//
//     /*Compute the translation part.*/
//     pouttranslation->x = pm->m[3][0];
//     pouttranslation->y = pm->m[3][1];
//     pouttranslation->z = pm->m[3][2];
//
//     /*Let's calculate the rotation now*/
//     if ( (poutscale->x == 0.0f) || (poutscale->y == 0.0f) || (poutscale->z == 0.0f) ) return D3DERR_INVALIDCALL;
//
//     normalized.m[0][0] = pm->m[0][0]/poutscale->x;
//     normalized.m[0][1] = pm->m[0][1]/poutscale->x;
//     normalized.m[0][2] = pm->m[0][2]/poutscale->x;
//     normalized.m[1][0] = pm->m[1][0]/poutscale->y;
//     normalized.m[1][1] = pm->m[1][1]/poutscale->y;
//     normalized.m[1][2] = pm->m[1][2]/poutscale->y;
//     normalized.m[2][0] = pm->m[2][0]/poutscale->z;
//     normalized.m[2][1] = pm->m[2][1]/poutscale->z;
//     normalized.m[2][2] = pm->m[2][2]/poutscale->z;
//
//     D3DXQuaternionRotationMatrix(poutrotation,&normalized);
//     return S_OK;
// }
//
// FLOAT WINAPI D3DXMatrixDeterminant(const D3DXMATRIX *pm)
// {
//     FLOAT t[3], v[4];
//
//     TRACE("pm %p\n", pm);
//
//     t[0] = pm->m[2][2] * pm->m[3][3] - pm->m[2][3] * pm->m[3][2];
//     t[1] = pm->m[1][2] * pm->m[3][3] - pm->m[1][3] * pm->m[3][2];
//     t[2] = pm->m[1][2] * pm->m[2][3] - pm->m[1][3] * pm->m[2][2];
//     v[0] = pm->m[1][1] * t[0] - pm->m[2][1] * t[1] + pm->m[3][1] * t[2];
//     v[1] = -pm->m[1][0] * t[0] + pm->m[2][0] * t[1] - pm->m[3][0] * t[2];
//
//     t[0] = pm->m[1][0] * pm->m[2][1] - pm->m[2][0] * pm->m[1][1];
//     t[1] = pm->m[1][0] * pm->m[3][1] - pm->m[3][0] * pm->m[1][1];
//     t[2] = pm->m[2][0] * pm->m[3][1] - pm->m[3][0] * pm->m[2][1];
//     v[2] = pm->m[3][3] * t[0] - pm->m[2][3] * t[1] + pm->m[1][3] * t[2];
//     v[3] = -pm->m[3][2] * t[0] + pm->m[2][2] * t[1] - pm->m[1][2] * t[2];
//
//     return pm->m[0][0] * v[0] + pm->m[0][1] * v[1] +
//         pm->m[0][2] * v[2] + pm->m[0][3] * v[3];
// }
//
// D3DXMATRIX*  D3DXMatrixInverse(D3DXMATRIX *pout, FLOAT *pdeterminant, const D3DXMATRIX *pm)
// {
//     FLOAT det, t[3], v[16];
//     UINT i, j;
//
//     TRACE("pout %p, pdeterminant %p, pm %p\n", pout, pdeterminant, pm);
//
//     t[0] = pm->m[2][2] * pm->m[3][3] - pm->m[2][3] * pm->m[3][2];
//     t[1] = pm->m[1][2] * pm->m[3][3] - pm->m[1][3] * pm->m[3][2];
//     t[2] = pm->m[1][2] * pm->m[2][3] - pm->m[1][3] * pm->m[2][2];
//     v[0] = pm->m[1][1] * t[0] - pm->m[2][1] * t[1] + pm->m[3][1] * t[2];
//     v[4] = -pm->m[1][0] * t[0] + pm->m[2][0] * t[1] - pm->m[3][0] * t[2];
//
//     t[0] = pm->m[1][0] * pm->m[2][1] - pm->m[2][0] * pm->m[1][1];
//     t[1] = pm->m[1][0] * pm->m[3][1] - pm->m[3][0] * pm->m[1][1];
//     t[2] = pm->m[2][0] * pm->m[3][1] - pm->m[3][0] * pm->m[2][1];
//     v[8] = pm->m[3][3] * t[0] - pm->m[2][3] * t[1] + pm->m[1][3] * t[2];
//     v[12] = -pm->m[3][2] * t[0] + pm->m[2][2] * t[1] - pm->m[1][2] * t[2];
//
//     det = pm->m[0][0] * v[0] + pm->m[0][1] * v[4] +
//         pm->m[0][2] * v[8] + pm->m[0][3] * v[12];
//     if (det == 0.0f)
//         return NULL;
//     if (pdeterminant)
//         *pdeterminant = det;
//
//     t[0] = pm->m[2][2] * pm->m[3][3] - pm->m[2][3] * pm->m[3][2];
//     t[1] = pm->m[0][2] * pm->m[3][3] - pm->m[0][3] * pm->m[3][2];
//     t[2] = pm->m[0][2] * pm->m[2][3] - pm->m[0][3] * pm->m[2][2];
//     v[1] = -pm->m[0][1] * t[0] + pm->m[2][1] * t[1] - pm->m[3][1] * t[2];
//     v[5] = pm->m[0][0] * t[0] - pm->m[2][0] * t[1] + pm->m[3][0] * t[2];
//
//     t[0] = pm->m[0][0] * pm->m[2][1] - pm->m[2][0] * pm->m[0][1];
//     t[1] = pm->m[3][0] * pm->m[0][1] - pm->m[0][0] * pm->m[3][1];
//     t[2] = pm->m[2][0] * pm->m[3][1] - pm->m[3][0] * pm->m[2][1];
//     v[9] = -pm->m[3][3] * t[0] - pm->m[2][3] * t[1]- pm->m[0][3] * t[2];
//     v[13] = pm->m[3][2] * t[0] + pm->m[2][2] * t[1] + pm->m[0][2] * t[2];
//
//     t[0] = pm->m[1][2] * pm->m[3][3] - pm->m[1][3] * pm->m[3][2];
//     t[1] = pm->m[0][2] * pm->m[3][3] - pm->m[0][3] * pm->m[3][2];
//     t[2] = pm->m[0][2] * pm->m[1][3] - pm->m[0][3] * pm->m[1][2];
//     v[2] = pm->m[0][1] * t[0] - pm->m[1][1] * t[1] + pm->m[3][1] * t[2];
//     v[6] = -pm->m[0][0] * t[0] + pm->m[1][0] * t[1] - pm->m[3][0] * t[2];
//
//     t[0] = pm->m[0][0] * pm->m[1][1] - pm->m[1][0] * pm->m[0][1];
//     t[1] = pm->m[3][0] * pm->m[0][1] - pm->m[0][0] * pm->m[3][1];
//     t[2] = pm->m[1][0] * pm->m[3][1] - pm->m[3][0] * pm->m[1][1];
//     v[10] = pm->m[3][3] * t[0] + pm->m[1][3] * t[1] + pm->m[0][3] * t[2];
//     v[14] = -pm->m[3][2] * t[0] - pm->m[1][2] * t[1] - pm->m[0][2] * t[2];
//
//     t[0] = pm->m[1][2] * pm->m[2][3] - pm->m[1][3] * pm->m[2][2];
//     t[1] = pm->m[0][2] * pm->m[2][3] - pm->m[0][3] * pm->m[2][2];
//     t[2] = pm->m[0][2] * pm->m[1][3] - pm->m[0][3] * pm->m[1][2];
//     v[3] = -pm->m[0][1] * t[0] + pm->m[1][1] * t[1] - pm->m[2][1] * t[2];
//     v[7] = pm->m[0][0] * t[0] - pm->m[1][0] * t[1] + pm->m[2][0] * t[2];
//
//     v[11] = -pm->m[0][0] * (pm->m[1][1] * pm->m[2][3] - pm->m[1][3] * pm->m[2][1]) +
//         pm->m[1][0] * (pm->m[0][1] * pm->m[2][3] - pm->m[0][3] * pm->m[2][1]) -
//         pm->m[2][0] * (pm->m[0][1] * pm->m[1][3] - pm->m[0][3] * pm->m[1][1]);
//
//     v[15] = pm->m[0][0] * (pm->m[1][1] * pm->m[2][2] - pm->m[1][2] * pm->m[2][1]) -
//         pm->m[1][0] * (pm->m[0][1] * pm->m[2][2] - pm->m[0][2] * pm->m[2][1]) +
//         pm->m[2][0] * (pm->m[0][1] * pm->m[1][2] - pm->m[0][2] * pm->m[1][1]);
//
//     det = 1.0f / det;
//
//     for (i = 0; i < 4; i++)
//         for (j = 0; j < 4; j++)
//             pout->m[i][j] = v[4 * i + j] * det;
//
//     return pout;
// }
//
// D3DXMATRIX *  D3DXMatrixLookAtLH(D3DXMATRIX *out, const D3DXVECTOR3 *eye, const D3DXVECTOR3 *at,
//         const D3DXVECTOR3 *up)
// {
//     D3DXVECTOR3 right, upn, vec;
//
//     TRACE("out %p, eye %p, at %p, up %p\n", out, eye, at, up);
//
//     D3DXVec3Subtract(&vec, at, eye);
//     D3DXVec3Normalize(&vec, &vec);
//     D3DXVec3Cross(&right, up, &vec);
//     D3DXVec3Cross(&upn, &vec, &right);
//     D3DXVec3Normalize(&right, &right);
//     D3DXVec3Normalize(&upn, &upn);
//     out->m[0][0] = right.x;
//     out->m[1][0] = right.y;
//     out->m[2][0] = right.z;
//     out->m[3][0] = -D3DXVec3Dot(&right, eye);
//     out->m[0][1] = upn.x;
//     out->m[1][1] = upn.y;
//     out->m[2][1] = upn.z;
//     out->m[3][1] = -D3DXVec3Dot(&upn, eye);
//     out->m[0][2] = vec.x;
//     out->m[1][2] = vec.y;
//     out->m[2][2] = vec.z;
//     out->m[3][2] = -D3DXVec3Dot(&vec, eye);
//     out->m[0][3] = 0.0f;
//     out->m[1][3] = 0.0f;
//     out->m[2][3] = 0.0f;
//     out->m[3][3] = 1.0f;
//
//     return out;
// }
//
// D3DXMATRIX *  D3DXMatrixLookAtRH(D3DXMATRIX *out, const D3DXVECTOR3 *eye, const D3DXVECTOR3 *at,
//         const D3DXVECTOR3 *up)
// {
//     D3DXVECTOR3 right, upn, vec;
//
//     TRACE("out %p, eye %p, at %p, up %p\n", out, eye, at, up);
//
//     D3DXVec3Subtract(&vec, at, eye);
//     D3DXVec3Normalize(&vec, &vec);
//     D3DXVec3Cross(&right, up, &vec);
//     D3DXVec3Cross(&upn, &vec, &right);
//     D3DXVec3Normalize(&right, &right);
//     D3DXVec3Normalize(&upn, &upn);
//     out->m[0][0] = -right.x;
//     out->m[1][0] = -right.y;
//     out->m[2][0] = -right.z;
//     out->m[3][0] = D3DXVec3Dot(&right, eye);
//     out->m[0][1] = upn.x;
//     out->m[1][1] = upn.y;
//     out->m[2][1] = upn.z;
//     out->m[3][1] = -D3DXVec3Dot(&upn, eye);
//     out->m[0][2] = -vec.x;
//     out->m[1][2] = -vec.y;
//     out->m[2][2] = -vec.z;
//     out->m[3][2] = D3DXVec3Dot(&vec, eye);
//     out->m[0][3] = 0.0f;
//     out->m[1][3] = 0.0f;
//     out->m[2][3] = 0.0f;
//     out->m[3][3] = 1.0f;
//
//     return out;
// }
//
// D3DXMATRIX*  D3DXMatrixMultiply(D3DXMATRIX *pout, const D3DXMATRIX *pm1, const D3DXMATRIX *pm2)
// {
//     D3DXMATRIX out;
//     int i,j;
//
//     TRACE("pout %p, pm1 %p, pm2 %p\n", pout, pm1, pm2);
//
//     for (i=0; i<4; i++)
//     {
//         for (j=0; j<4; j++)
//         {
//             out.m[i][j] = pm1->m[i][0] * pm2->m[0][j] + pm1->m[i][1] * pm2->m[1][j] + pm1->m[i][2] * pm2->m[2][j] + pm1->m[i][3] * pm2->m[3][j];
//         }
//     }
//
//     *pout = out;
//     return pout;
// }
//
// D3DXMATRIX*  D3DXMatrixMultiplyTranspose(D3DXMATRIX *pout, const D3DXMATRIX *pm1, const D3DXMATRIX *pm2)
// {
//     D3DXMATRIX temp;
//     int i, j;
//
//     TRACE("pout %p, pm1 %p, pm2 %p\n", pout, pm1, pm2);
//
//     for (i = 0; i < 4; i++)
//         for (j = 0; j < 4; j++)
//             temp.m[j][i] = pm1->m[i][0] * pm2->m[0][j] + pm1->m[i][1] * pm2->m[1][j] + pm1->m[i][2] * pm2->m[2][j] + pm1->m[i][3] * pm2->m[3][j];
//
//     *pout = temp;
//     return pout;
// }
//
// D3DXMATRIX*  D3DXMatrixOrthoLH(D3DXMATRIX *pout, FLOAT w, FLOAT h, FLOAT zn, FLOAT zf)
// {
//     TRACE("pout %p, w %f, h %f, zn %f, zf %f\n", pout, w, h, zn, zf);
//
//     D3DXMatrixIdentity(pout);
//     pout->m[0][0] = 2.0f / w;
//     pout->m[1][1] = 2.0f / h;
//     pout->m[2][2] = 1.0f / (zf - zn);
//     pout->m[3][2] = zn / (zn - zf);
//     return pout;
// }
//
// D3DXMATRIX*  D3DXMatrixOrthoOffCenterLH(D3DXMATRIX *pout, FLOAT l, FLOAT r, FLOAT b, FLOAT t, FLOAT zn, FLOAT zf)
// {
//     TRACE("pout %p, l %f, r %f, b %f, t %f, zn %f, zf %f\n", pout, l, r, b, t, zn, zf);
//
//     D3DXMatrixIdentity(pout);
//     pout->m[0][0] = 2.0f / (r - l);
//     pout->m[1][1] = 2.0f / (t - b);
//     pout->m[2][2] = 1.0f / (zf -zn);
//     pout->m[3][0] = -1.0f -2.0f *l / (r - l);
//     pout->m[3][1] = 1.0f + 2.0f * t / (b - t);
//     pout->m[3][2] = zn / (zn -zf);
//     return pout;
// }
//
// D3DXMATRIX*  D3DXMatrixOrthoOffCenterRH(D3DXMATRIX *pout, FLOAT l, FLOAT r, FLOAT b, FLOAT t, FLOAT zn, FLOAT zf)
// {
//     TRACE("pout %p, l %f, r %f, b %f, t %f, zn %f, zf %f\n", pout, l, r, b, t, zn, zf);
//
//     D3DXMatrixIdentity(pout);
//     pout->m[0][0] = 2.0f / (r - l);
//     pout->m[1][1] = 2.0f / (t - b);
//     pout->m[2][2] = 1.0f / (zn -zf);
//     pout->m[3][0] = -1.0f -2.0f *l / (r - l);
//     pout->m[3][1] = 1.0f + 2.0f * t / (b - t);
//     pout->m[3][2] = zn / (zn -zf);
//     return pout;
// }
//
// D3DXMATRIX*  D3DXMatrixOrthoRH(D3DXMATRIX *pout, FLOAT w, FLOAT h, FLOAT zn, FLOAT zf)
// {
//     TRACE("pout %p, w %f, h %f, zn %f, zf %f\n", pout, w, h, zn, zf);
//
//     D3DXMatrixIdentity(pout);
//     pout->m[0][0] = 2.0f / w;
//     pout->m[1][1] = 2.0f / h;
//     pout->m[2][2] = 1.0f / (zn - zf);
//     pout->m[3][2] = zn / (zn - zf);
//     return pout;
// }
//
// D3DXMATRIX*  D3DXMatrixPerspectiveFovLH(D3DXMATRIX *pout, FLOAT fovy, FLOAT aspect, FLOAT zn, FLOAT zf)
// {
//     TRACE("pout %p, fovy %f, aspect %f, zn %f, zf %f\n", pout, fovy, aspect, zn, zf);
//
//     D3DXMatrixIdentity(pout);
//     pout->m[0][0] = 1.0f / (aspect * tanf(fovy/2.0f));
//     pout->m[1][1] = 1.0f / tanf(fovy/2.0f);
//     pout->m[2][2] = zf / (zf - zn);
//     pout->m[2][3] = 1.0f;
//     pout->m[3][2] = (zf * zn) / (zn - zf);
//     pout->m[3][3] = 0.0f;
//     return pout;
// }
//
// D3DXMATRIX*  D3DXMatrixPerspectiveFovRH(D3DXMATRIX *pout, FLOAT fovy, FLOAT aspect, FLOAT zn, FLOAT zf)
// {
//     TRACE("pout %p, fovy %f, aspect %f, zn %f, zf %f\n", pout, fovy, aspect, zn, zf);
//
//     D3DXMatrixIdentity(pout);
//     pout->m[0][0] = 1.0f / (aspect * tanf(fovy/2.0f));
//     pout->m[1][1] = 1.0f / tanf(fovy/2.0f);
//     pout->m[2][2] = zf / (zn - zf);
//     pout->m[2][3] = -1.0f;
//     pout->m[3][2] = (zf * zn) / (zn - zf);
//     pout->m[3][3] = 0.0f;
//     return pout;
// }
//
// D3DXMATRIX*  D3DXMatrixPerspectiveLH(D3DXMATRIX *pout, FLOAT w, FLOAT h, FLOAT zn, FLOAT zf)
// {
//     TRACE("pout %p, w %f, h %f, zn %f, zf %f\n", pout, w, h, zn, zf);
//
//     D3DXMatrixIdentity(pout);
//     pout->m[0][0] = 2.0f * zn / w;
//     pout->m[1][1] = 2.0f * zn / h;
//     pout->m[2][2] = zf / (zf - zn);
//     pout->m[3][2] = (zn * zf) / (zn - zf);
//     pout->m[2][3] = 1.0f;
//     pout->m[3][3] = 0.0f;
//     return pout;
// }
//
// D3DXMATRIX*  D3DXMatrixPerspectiveOffCenterLH(D3DXMATRIX *pout, FLOAT l, FLOAT r, FLOAT b, FLOAT t, FLOAT zn, FLOAT zf)
// {
//     TRACE("pout %p, l %f, r %f, b %f, t %f, zn %f, zf %f\n", pout, l, r, b, t, zn, zf);
//
//     D3DXMatrixIdentity(pout);
//     pout->m[0][0] = 2.0f * zn / (r - l);
//     pout->m[1][1] = -2.0f * zn / (b - t);
//     pout->m[2][0] = -1.0f - 2.0f * l / (r - l);
//     pout->m[2][1] = 1.0f + 2.0f * t / (b - t);
//     pout->m[2][2] = - zf / (zn - zf);
//     pout->m[3][2] = (zn * zf) / (zn -zf);
//     pout->m[2][3] = 1.0f;
//     pout->m[3][3] = 0.0f;
//     return pout;
// }
//
// D3DXMATRIX*  D3DXMatrixPerspectiveOffCenterRH(D3DXMATRIX *pout, FLOAT l, FLOAT r, FLOAT b, FLOAT t, FLOAT zn, FLOAT zf)
// {
//     TRACE("pout %p, l %f, r %f, b %f, t %f, zn %f, zf %f\n", pout, l, r, b, t, zn, zf);
//
//     D3DXMatrixIdentity(pout);
//     pout->m[0][0] = 2.0f * zn / (r - l);
//     pout->m[1][1] = -2.0f * zn / (b - t);
//     pout->m[2][0] = 1.0f + 2.0f * l / (r - l);
//     pout->m[2][1] = -1.0f -2.0f * t / (b - t);
//     pout->m[2][2] = zf / (zn - zf);
//     pout->m[3][2] = (zn * zf) / (zn -zf);
//     pout->m[2][3] = -1.0f;
//     pout->m[3][3] = 0.0f;
//     return pout;
// }
//
// D3DXMATRIX*  D3DXMatrixPerspectiveRH(D3DXMATRIX *pout, FLOAT w, FLOAT h, FLOAT zn, FLOAT zf)
// {
//     TRACE("pout %p, w %f, h %f, zn %f, zf %f\n", pout, w, h, zn, zf);
//
//     D3DXMatrixIdentity(pout);
//     pout->m[0][0] = 2.0f * zn / w;
//     pout->m[1][1] = 2.0f * zn / h;
//     pout->m[2][2] = zf / (zn - zf);
//     pout->m[3][2] = (zn * zf) / (zn - zf);
//     pout->m[2][3] = -1.0f;
//     pout->m[3][3] = 0.0f;
//     return pout;
// }
//
// D3DXMATRIX*  D3DXMatrixReflect(D3DXMATRIX *pout, const D3DXPLANE *pplane)
// {
//     D3DXPLANE Nplane;
//
//     TRACE("pout %p, pplane %p\n", pout, pplane);
//
//     D3DXPlaneNormalize(&Nplane, pplane);
//     D3DXMatrixIdentity(pout);
//     pout->m[0][0] = 1.0f - 2.0f * Nplane.a * Nplane.a;
//     pout->m[0][1] = -2.0f * Nplane.a * Nplane.b;
//     pout->m[0][2] = -2.0f * Nplane.a * Nplane.c;
//     pout->m[1][0] = -2.0f * Nplane.a * Nplane.b;
//     pout->m[1][1] = 1.0f - 2.0f * Nplane.b * Nplane.b;
//     pout->m[1][2] = -2.0f * Nplane.b * Nplane.c;
//     pout->m[2][0] = -2.0f * Nplane.c * Nplane.a;
//     pout->m[2][1] = -2.0f * Nplane.c * Nplane.b;
//     pout->m[2][2] = 1.0f - 2.0f * Nplane.c * Nplane.c;
//     pout->m[3][0] = -2.0f * Nplane.d * Nplane.a;
//     pout->m[3][1] = -2.0f * Nplane.d * Nplane.b;
//     pout->m[3][2] = -2.0f * Nplane.d * Nplane.c;
//     return pout;
// }
//
// D3DXMATRIX *  D3DXMatrixRotationAxis(D3DXMATRIX *out, const D3DXVECTOR3 *v, FLOAT angle)
// {
//     D3DXVECTOR3 nv;
//     FLOAT sangle, cangle, cdiff;
//
//     TRACE("out %p, v %p, angle %f\n", out, v, angle);
//
//     D3DXVec3Normalize(&nv, v);
//     sangle = sinf(angle);
//     cangle = cosf(angle);
//     cdiff = 1.0f - cangle;
//
//     out->m[0][0] = cdiff * nv.x * nv.x + cangle;
//     out->m[1][0] = cdiff * nv.x * nv.y - sangle * nv.z;
//     out->m[2][0] = cdiff * nv.x * nv.z + sangle * nv.y;
//     out->m[3][0] = 0.0f;
//     out->m[0][1] = cdiff * nv.y * nv.x + sangle * nv.z;
//     out->m[1][1] = cdiff * nv.y * nv.y + cangle;
//     out->m[2][1] = cdiff * nv.y * nv.z - sangle * nv.x;
//     out->m[3][1] = 0.0f;
//     out->m[0][2] = cdiff * nv.z * nv.x - sangle * nv.y;
//     out->m[1][2] = cdiff * nv.z * nv.y + sangle * nv.x;
//     out->m[2][2] = cdiff * nv.z * nv.z + cangle;
//     out->m[3][2] = 0.0f;
//     out->m[0][3] = 0.0f;
//     out->m[1][3] = 0.0f;
//     out->m[2][3] = 0.0f;
//     out->m[3][3] = 1.0f;
//
//     return out;
// }
//
// D3DXMATRIX*  D3DXMatrixRotationQuaternion(D3DXMATRIX *pout, const D3DXQUATERNION *pq)
// {
//     TRACE("pout %p, pq %p\n", pout, pq);
//
//     D3DXMatrixIdentity(pout);
//     pout->m[0][0] = 1.0f - 2.0f * (pq->y * pq->y + pq->z * pq->z);
//     pout->m[0][1] = 2.0f * (pq->x *pq->y + pq->z * pq->w);
//     pout->m[0][2] = 2.0f * (pq->x * pq->z - pq->y * pq->w);
//     pout->m[1][0] = 2.0f * (pq->x * pq->y - pq->z * pq->w);
//     pout->m[1][1] = 1.0f - 2.0f * (pq->x * pq->x + pq->z * pq->z);
//     pout->m[1][2] = 2.0f * (pq->y *pq->z + pq->x *pq->w);
//     pout->m[2][0] = 2.0f * (pq->x * pq->z + pq->y * pq->w);
//     pout->m[2][1] = 2.0f * (pq->y *pq->z - pq->x *pq->w);
//     pout->m[2][2] = 1.0f - 2.0f * (pq->x * pq->x + pq->y * pq->y);
//     return pout;
// }
//
// D3DXMATRIX*  D3DXMatrixRotationX(D3DXMATRIX *pout, FLOAT angle)
// {
//     TRACE("pout %p, angle %f\n", pout, angle);
//
//     D3DXMatrixIdentity(pout);
//     pout->m[1][1] = cosf(angle);
//     pout->m[2][2] = cosf(angle);
//     pout->m[1][2] = sinf(angle);
//     pout->m[2][1] = -sinf(angle);
//     return pout;
// }
//
// D3DXMATRIX*  D3DXMatrixRotationY(D3DXMATRIX *pout, FLOAT angle)
// {
//     TRACE("pout %p, angle %f\n", pout, angle);
//
//     D3DXMatrixIdentity(pout);
//     pout->m[0][0] = cosf(angle);
//     pout->m[2][2] = cosf(angle);
//     pout->m[0][2] = -sinf(angle);
//     pout->m[2][0] = sinf(angle);
//     return pout;
// }
//
// D3DXMATRIX *  D3DXMatrixRotationYawPitchRoll(D3DXMATRIX *out, FLOAT yaw, FLOAT pitch, FLOAT roll)
// {
//     FLOAT sroll, croll, spitch, cpitch, syaw, cyaw;
//
//     TRACE("out %p, yaw %f, pitch %f, roll %f\n", out, yaw, pitch, roll);
//
//     sroll = sinf(roll);
//     croll = cosf(roll);
//     spitch = sinf(pitch);
//     cpitch = cosf(pitch);
//     syaw = sinf(yaw);
//     cyaw = cosf(yaw);
//
//     out->m[0][0] = sroll * spitch * syaw + croll * cyaw;
//     out->m[0][1] = sroll * cpitch;
//     out->m[0][2] = sroll * spitch * cyaw - croll * syaw;
//     out->m[0][3] = 0.0f;
//     out->m[1][0] = croll * spitch * syaw - sroll * cyaw;
//     out->m[1][1] = croll * cpitch;
//     out->m[1][2] = croll * spitch * cyaw + sroll * syaw;
//     out->m[1][3] = 0.0f;
//     out->m[2][0] = cpitch * syaw;
//     out->m[2][1] = -spitch;
//     out->m[2][2] = cpitch * cyaw;
//     out->m[2][3] = 0.0f;
//     out->m[3][0] = 0.0f;
//     out->m[3][1] = 0.0f;
//     out->m[3][2] = 0.0f;
//     out->m[3][3] = 1.0f;
//
//     return out;
// }
//
// D3DXMATRIX*  D3DXMatrixRotationZ(D3DXMATRIX *pout, FLOAT angle)
// {
//     TRACE("pout %p, angle %f\n", pout, angle);
//
//     D3DXMatrixIdentity(pout);
//     pout->m[0][0] = cosf(angle);
//     pout->m[1][1] = cosf(angle);
//     pout->m[0][1] = sinf(angle);
//     pout->m[1][0] = -sinf(angle);
//     return pout;
// }
//
// D3DXMATRIX*  D3DXMatrixScaling(D3DXMATRIX *pout, FLOAT sx, FLOAT sy, FLOAT sz)
// {
//     TRACE("pout %p, sx %f, sy %f, sz %f\n", pout, sx, sy, sz);
//
//     D3DXMatrixIdentity(pout);
//     pout->m[0][0] = sx;
//     pout->m[1][1] = sy;
//     pout->m[2][2] = sz;
//     return pout;
// }
//
// D3DXMATRIX*  D3DXMatrixShadow(D3DXMATRIX *pout, const D3DXVECTOR4 *plight, const D3DXPLANE *pplane)
// {
//     D3DXPLANE Nplane;
//     FLOAT dot;
//
//     TRACE("pout %p, plight %p, pplane %p\n", pout, plight, pplane);
//
//     D3DXPlaneNormalize(&Nplane, pplane);
//     dot = D3DXPlaneDot(&Nplane, plight);
//     pout->m[0][0] = dot - Nplane.a * plight->x;
//     pout->m[0][1] = -Nplane.a * plight->y;
//     pout->m[0][2] = -Nplane.a * plight->z;
//     pout->m[0][3] = -Nplane.a * plight->w;
//     pout->m[1][0] = -Nplane.b * plight->x;
//     pout->m[1][1] = dot - Nplane.b * plight->y;
//     pout->m[1][2] = -Nplane.b * plight->z;
//     pout->m[1][3] = -Nplane.b * plight->w;
//     pout->m[2][0] = -Nplane.c * plight->x;
//     pout->m[2][1] = -Nplane.c * plight->y;
//     pout->m[2][2] = dot - Nplane.c * plight->z;
//     pout->m[2][3] = -Nplane.c * plight->w;
//     pout->m[3][0] = -Nplane.d * plight->x;
//     pout->m[3][1] = -Nplane.d * plight->y;
//     pout->m[3][2] = -Nplane.d * plight->z;
//     pout->m[3][3] = dot - Nplane.d * plight->w;
//     return pout;
// }
//
// D3DXMATRIX *  D3DXMatrixTransformation(D3DXMATRIX *out, const D3DXVECTOR3 *scaling_center,
//         const D3DXQUATERNION *scaling_rotation, const D3DXVECTOR3 *scaling,
//         const D3DXVECTOR3 *rotation_center, const D3DXQUATERNION *rotation,
//         const D3DXVECTOR3 *translation)
// {
//     static const D3DXVECTOR3 zero_vector;
//     D3DXMATRIX m1, msr1, ms, msr, msc, mrc1, mr, mrc, mt;
//     D3DXVECTOR3 sc, rc;
//     D3DXQUATERNION q;
//
//     TRACE("out %p, scaling_center %p, scaling_rotation %p, scaling %p, rotation_center %p,"
//             " rotation %p, translation %p.\n",
//             out, scaling_center, scaling_rotation, scaling, rotation_center, rotation, translation);
//
//     if (scaling)
//     {
//         sc = scaling_center ? *scaling_center : zero_vector;
//         D3DXMatrixTranslation(&m1, -sc.x, -sc.y, -sc.z);
//         if (scaling_rotation)
//         {
//             q.x = -scaling_rotation->x;
//             q.y = -scaling_rotation->y;
//             q.z = -scaling_rotation->z;
//             q.w = scaling_rotation->w;
//             D3DXMatrixRotationQuaternion(&msr1, &q);
//             D3DXMatrixMultiply(&m1, &m1, &msr1);
//         }
//         D3DXMatrixScaling(&ms, scaling->x, scaling->y, scaling->z);
//         D3DXMatrixMultiply(&m1, &m1, &ms);
//         if (scaling_rotation)
//         {
//             D3DXMatrixRotationQuaternion(&msr, scaling_rotation);
//             D3DXMatrixMultiply(&m1, &m1, &msr);
//         }
//         D3DXMatrixTranslation(&msc, sc.x, sc.y, sc.z);
//         D3DXMatrixMultiply(&m1, &m1, &msc);
//     }
//     else
//     {
//         D3DXMatrixIdentity(&m1);
//     }
//
//     if (rotation)
//     {
//         rc = rotation_center ? *rotation_center : zero_vector;
//         D3DXMatrixTranslation(&mrc1, -rc.x, -rc.y, -rc.z);
//         D3DXMatrixMultiply(&m1, &m1, &mrc1);
//         D3DXMatrixRotationQuaternion(&mr, rotation);
//         D3DXMatrixMultiply(&m1, &m1, &mr);
//         D3DXMatrixTranslation(&mrc, rc.x, rc.y, rc.z);
//         D3DXMatrixMultiply(&m1, &m1, &mrc);
//     }
//
//     if (translation)
//     {
//         D3DXMatrixTranslation(&mt, translation->x, translation->y, translation->z);
//         D3DXMatrixMultiply(out, &m1, &mt);
//     }
//     else
//     {
//         *out = m1;
//     }
//
//     return out;
// }
//
// static void vec3_from_vec2(D3DXVECTOR3 *v3, const D3DXVECTOR2 *v2)
// {
//     if (!v2)
//         return;
//
//     v3->x = v2->x;
//     v3->y = v2->y;
//     v3->z = 0.0f;
// }
//
// D3DXMATRIX *  D3DXMatrixTransformation2D(D3DXMATRIX *out, const D3DXVECTOR2 *scaling_center,
//         float scaling_rotation, const D3DXVECTOR2 *scaling, const D3DXVECTOR2 *rotation_center,
//         float rotation, const D3DXVECTOR2 *translation)
// {
//     D3DXVECTOR3 r_c, s, s_c, t;
//     D3DXQUATERNION r, s_r;
//
//     TRACE("out %p, scaling_center %p, scaling_rotation %.8e, scaling %p, rotation_center %p, "
//             "rotation %.8e, translation %p.\n",
//             out, scaling_center, scaling_rotation, scaling, rotation_center, rotation, translation);
//
//     vec3_from_vec2(&s_c, scaling_center);
//     vec3_from_vec2(&s, scaling);
//     if (scaling)
//         s.z = 1.0f;
//     vec3_from_vec2(&r_c, rotation_center);
//     vec3_from_vec2(&t, translation);
//
//     if (rotation)
//     {
//         r.w = cosf(rotation / 2.0f);
//         r.x = 0.0f;
//         r.y = 0.0f;
//         r.z = sinf(rotation / 2.0f);
//     }
//
//     if (scaling_rotation)
//     {
//         s_r.w = cosf(scaling_rotation / 2.0f);
//         s_r.x = 0.0f;
//         s_r.y = 0.0f;
//         s_r.z = sinf(scaling_rotation / 2.0f);
//     }
//
//     return D3DXMatrixTransformation(out, scaling_center ? &s_c : NULL,
//             scaling_rotation ? &s_r : NULL, scaling ? &s : NULL, rotation_center ? &r_c: NULL,
//             rotation ? &r : NULL, translation ? &t : NULL);
// }
//
// D3DXMATRIX*  D3DXMatrixTranslation(D3DXMATRIX *pout, FLOAT x, FLOAT y, FLOAT z)
// {
//     TRACE("pout %p, x %f, y %f, z %f\n", pout, x, y, z);
//
//     D3DXMatrixIdentity(pout);
//     pout->m[3][0] = x;
//     pout->m[3][1] = y;
//     pout->m[3][2] = z;
//     return pout;
// }
//
// D3DXMATRIX*  D3DXMatrixTranspose(D3DXMATRIX *out, const D3DXMATRIX *in)
// {
//     unsigned int i, j;
//     D3DXMATRIX m;
//
//     TRACE("out %p, in %p.\n", out, in);
//
//     m = *in;
//
//     for (i = 0; i < 4; ++i)
//         for (j = 0; j < 4; ++j) out->m[i][j] = m.m[j][i];
//
//     return out;
// }
//
// /*_________________D3DXMatrixStack____________________*/
//
//
// static inline struct ID3DXMatrixStackImpl *impl_from_ID3DXMatrixStack(ID3DXMatrixStack *iface)
// {
//   return CONTAINING_RECORD(iface, struct ID3DXMatrixStackImpl, ID3DXMatrixStack_iface);
// }
//
// static HRESULT WINAPI ID3DXMatrixStackImpl_QueryInterface(ID3DXMatrixStack *iface, REFIID riid, void **out)
// {
//     TRACE("iface %p, riid %s, out %p.\n", iface, debugstr_guid(riid), out);
//
//     if (IsEqualGUID(riid, &IID_ID3DXMatrixStack)
//             || IsEqualGUID(riid, &IID_IUnknown))
//     {
//         ID3DXMatrixStack_AddRef(iface);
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
// static ULONG WINAPI ID3DXMatrixStackImpl_AddRef(ID3DXMatrixStack *iface)
// {
//     struct ID3DXMatrixStackImpl *stack = impl_from_ID3DXMatrixStack(iface);
//     ULONG refcount = InterlockedIncrement(&stack->ref);
//
//     TRACE("%p increasing refcount to %lu.\n", iface, refcount);
//     return refcount;
// }
//
// static ULONG WINAPI ID3DXMatrixStackImpl_Release(ID3DXMatrixStack *iface)
// {
//     struct ID3DXMatrixStackImpl *stack = impl_from_ID3DXMatrixStack(iface);
//     ULONG refcount = InterlockedDecrement(&stack->ref);
//
//     TRACE("%p decreasing refcount to %lu.\n", iface, refcount);
//     if (!refcount)
//     {
//         free(stack->stack);
//         free(stack);
//     }
//     return refcount;
// }
//
// static D3DXMATRIX*  ID3DXMatrixStackImpl_GetTop(ID3DXMatrixStack *iface)
// {
//     struct ID3DXMatrixStackImpl *This = impl_from_ID3DXMatrixStack(iface);
//
//     TRACE("iface %p\n", iface);
//
//     return &This->stack[This->current];
// }
//
// static HRESULT WINAPI ID3DXMatrixStackImpl_LoadIdentity(ID3DXMatrixStack *iface)
// {
//     struct ID3DXMatrixStackImpl *This = impl_from_ID3DXMatrixStack(iface);
//
//     TRACE("iface %p\n", iface);
//
//     D3DXMatrixIdentity(&This->stack[This->current]);
//
//     return D3D_OK;
// }
//
// static HRESULT WINAPI ID3DXMatrixStackImpl_LoadMatrix(ID3DXMatrixStack *iface, const D3DXMATRIX *pm)
// {
//     struct ID3DXMatrixStackImpl *This = impl_from_ID3DXMatrixStack(iface);
//
//     TRACE("iface %p, pm %p\n", iface, pm);
//
//     This->stack[This->current] = *pm;
//
//     return D3D_OK;
// }
//
// static HRESULT WINAPI ID3DXMatrixStackImpl_MultMatrix(ID3DXMatrixStack *iface, const D3DXMATRIX *pm)
// {
//     struct ID3DXMatrixStackImpl *This = impl_from_ID3DXMatrixStack(iface);
//
//     TRACE("iface %p, pm %p\n", iface, pm);
//
//     D3DXMatrixMultiply(&This->stack[This->current], &This->stack[This->current], pm);
//
//     return D3D_OK;
// }
//
// static HRESULT WINAPI ID3DXMatrixStackImpl_MultMatrixLocal(ID3DXMatrixStack *iface, const D3DXMATRIX *pm)
// {
//     struct ID3DXMatrixStackImpl *This = impl_from_ID3DXMatrixStack(iface);
//
//     TRACE("iface %p, pm %p\n", iface, pm);
//
//     D3DXMatrixMultiply(&This->stack[This->current], pm, &This->stack[This->current]);
//
//     return D3D_OK;
// }
//
// static HRESULT WINAPI ID3DXMatrixStackImpl_Pop(ID3DXMatrixStack *iface)
// {
//     struct ID3DXMatrixStackImpl *This = impl_from_ID3DXMatrixStack(iface);
//
//     TRACE("iface %p\n", iface);
//
//     /* Popping the last element on the stack returns D3D_OK, but does nothing. */
//     if (!This->current) return D3D_OK;
//
//     if (This->current <= This->stack_size / 4 && This->stack_size >= INITIAL_STACK_SIZE * 2)
//     {
//         unsigned int new_size;
//         D3DXMATRIX *new_stack;
//
//         new_size = This->stack_size / 2;
//         new_stack = realloc(This->stack, new_size * sizeof(*new_stack));
//         if (new_stack)
//         {
//             This->stack_size = new_size;
//             This->stack = new_stack;
//         }
//     }
//
//     --This->current;
//
//     return D3D_OK;
// }
//
// static HRESULT WINAPI ID3DXMatrixStackImpl_Push(ID3DXMatrixStack *iface)
// {
//     struct ID3DXMatrixStackImpl *This = impl_from_ID3DXMatrixStack(iface);
//
//     TRACE("iface %p\n", iface);
//
//     if (This->current == This->stack_size - 1)
//     {
//         unsigned int new_size;
//         D3DXMATRIX *new_stack;
//
//         if (This->stack_size > UINT_MAX / 2) return E_OUTOFMEMORY;
//
//         new_size = This->stack_size * 2;
//         new_stack = realloc(This->stack, new_size * sizeof(*new_stack));
//         if (!new_stack) return E_OUTOFMEMORY;
//
//         This->stack_size = new_size;
//         This->stack = new_stack;
//     }
//
//     ++This->current;
//     This->stack[This->current] = This->stack[This->current - 1];
//
//     return D3D_OK;
// }
//
// static HRESULT WINAPI ID3DXMatrixStackImpl_RotateAxis(ID3DXMatrixStack *iface, const D3DXVECTOR3 *pv, FLOAT angle)
// {
//     D3DXMATRIX temp;
//     struct ID3DXMatrixStackImpl *This = impl_from_ID3DXMatrixStack(iface);
//
//     TRACE("iface %p, pv %p, angle %f\n", iface, pv, angle);
//
//     D3DXMatrixRotationAxis(&temp, pv, angle);
//     D3DXMatrixMultiply(&This->stack[This->current], &This->stack[This->current], &temp);
//
//     return D3D_OK;
// }
//
// static HRESULT WINAPI ID3DXMatrixStackImpl_RotateAxisLocal(ID3DXMatrixStack *iface, const D3DXVECTOR3 *pv, FLOAT angle)
// {
//     D3DXMATRIX temp;
//     struct ID3DXMatrixStackImpl *This = impl_from_ID3DXMatrixStack(iface);
//
//     TRACE("iface %p, pv %p, angle %f\n", iface, pv, angle);
//
//     D3DXMatrixRotationAxis(&temp, pv, angle);
//     D3DXMatrixMultiply(&This->stack[This->current], &temp, &This->stack[This->current]);
//
//     return D3D_OK;
// }
//
// static HRESULT WINAPI ID3DXMatrixStackImpl_RotateYawPitchRoll(ID3DXMatrixStack *iface, FLOAT x, FLOAT y, FLOAT z)
// {
//     D3DXMATRIX temp;
//     struct ID3DXMatrixStackImpl *This = impl_from_ID3DXMatrixStack(iface);
//
//     TRACE("iface %p, x %f, y %f, z %f\n", iface, x, y, z);
//
//     D3DXMatrixRotationYawPitchRoll(&temp, x, y, z);
//     D3DXMatrixMultiply(&This->stack[This->current], &This->stack[This->current], &temp);
//
//     return D3D_OK;
// }
//
// static HRESULT WINAPI ID3DXMatrixStackImpl_RotateYawPitchRollLocal(ID3DXMatrixStack *iface, FLOAT x, FLOAT y, FLOAT z)
// {
//     D3DXMATRIX temp;
//     struct ID3DXMatrixStackImpl *This = impl_from_ID3DXMatrixStack(iface);
//
//     TRACE("iface %p, x %f, y %f, z %f\n", iface, x, y, z);
//
//     D3DXMatrixRotationYawPitchRoll(&temp, x, y, z);
//     D3DXMatrixMultiply(&This->stack[This->current], &temp, &This->stack[This->current]);
//
//     return D3D_OK;
// }
//
// static HRESULT WINAPI ID3DXMatrixStackImpl_Scale(ID3DXMatrixStack *iface, FLOAT x, FLOAT y, FLOAT z)
// {
//     D3DXMATRIX temp;
//     struct ID3DXMatrixStackImpl *This = impl_from_ID3DXMatrixStack(iface);
//
//     TRACE("iface %p,x %f, y %f, z %f\n", iface, x, y, z);
//
//     D3DXMatrixScaling(&temp, x, y, z);
//     D3DXMatrixMultiply(&This->stack[This->current], &This->stack[This->current], &temp);
//
//     return D3D_OK;
// }
//
// static HRESULT WINAPI ID3DXMatrixStackImpl_ScaleLocal(ID3DXMatrixStack *iface, FLOAT x, FLOAT y, FLOAT z)
// {
//     D3DXMATRIX temp;
//     struct ID3DXMatrixStackImpl *This = impl_from_ID3DXMatrixStack(iface);
//
//     TRACE("iface %p, x %f, y %f, z %f\n", iface, x, y, z);
//
//     D3DXMatrixScaling(&temp, x, y, z);
//     D3DXMatrixMultiply(&This->stack[This->current], &temp, &This->stack[This->current]);
//
//     return D3D_OK;
// }
//
// static HRESULT WINAPI ID3DXMatrixStackImpl_Translate(ID3DXMatrixStack *iface, FLOAT x, FLOAT y, FLOAT z)
// {
//     D3DXMATRIX temp;
//     struct ID3DXMatrixStackImpl *This = impl_from_ID3DXMatrixStack(iface);
//
//     TRACE("iface %p, x %f, y %f, z %f\n", iface, x, y, z);
//
//     D3DXMatrixTranslation(&temp, x, y, z);
//     D3DXMatrixMultiply(&This->stack[This->current], &This->stack[This->current], &temp);
//
//     return D3D_OK;
// }
//
// static HRESULT WINAPI ID3DXMatrixStackImpl_TranslateLocal(ID3DXMatrixStack *iface, FLOAT x, FLOAT y, FLOAT z)
// {
//     D3DXMATRIX temp;
//     struct ID3DXMatrixStackImpl *This = impl_from_ID3DXMatrixStack(iface);
//
//     TRACE("iface %p, x %f, y %f, z %f\n", iface, x, y, z);
//
//     D3DXMatrixTranslation(&temp, x, y, z);
//     D3DXMatrixMultiply(&This->stack[This->current], &temp,&This->stack[This->current]);
//
//     return D3D_OK;
// }
//
// static const ID3DXMatrixStackVtbl ID3DXMatrixStack_Vtbl =
// {
//     ID3DXMatrixStackImpl_QueryInterface,
//     ID3DXMatrixStackImpl_AddRef,
//     ID3DXMatrixStackImpl_Release,
//     ID3DXMatrixStackImpl_Pop,
//     ID3DXMatrixStackImpl_Push,
//     ID3DXMatrixStackImpl_LoadIdentity,
//     ID3DXMatrixStackImpl_LoadMatrix,
//     ID3DXMatrixStackImpl_MultMatrix,
//     ID3DXMatrixStackImpl_MultMatrixLocal,
//     ID3DXMatrixStackImpl_RotateAxis,
//     ID3DXMatrixStackImpl_RotateAxisLocal,
//     ID3DXMatrixStackImpl_RotateYawPitchRoll,
//     ID3DXMatrixStackImpl_RotateYawPitchRollLocal,
//     ID3DXMatrixStackImpl_Scale,
//     ID3DXMatrixStackImpl_ScaleLocal,
//     ID3DXMatrixStackImpl_Translate,
//     ID3DXMatrixStackImpl_TranslateLocal,
//     ID3DXMatrixStackImpl_GetTop
// };
//
// HRESULT WINAPI D3DXCreateMatrixStack(DWORD flags, ID3DXMatrixStack **stack)
// {
//     struct ID3DXMatrixStackImpl *object;
//
//     TRACE("flags %#lx, stack %p.\n", flags, stack);
//
//     if (!(object = calloc(1, sizeof(*object))))
//     {
//         *stack = NULL;
//         return E_OUTOFMEMORY;
//     }
//     object->ID3DXMatrixStack_iface.lpVtbl = &ID3DXMatrixStack_Vtbl;
//     object->ref = 1;
//
//     if (!(object->stack = malloc(INITIAL_STACK_SIZE * sizeof(*object->stack))))
//     {
//         free(object);
//         *stack = NULL;
//         return E_OUTOFMEMORY;
//     }
//
//     object->current = 0;
//     object->stack_size = INITIAL_STACK_SIZE;
//     D3DXMatrixIdentity(&object->stack[0]);
//
//     TRACE("Created matrix stack %p.\n", object);
//
//     *stack = &object->ID3DXMatrixStack_iface;
//     return D3D_OK;
// }
//
// /*_________________D3DXPLANE________________*/
//
// D3DXPLANE*  D3DXPlaneFromPointNormal(D3DXPLANE *pout, const D3DXVECTOR3 *pvpoint, const D3DXVECTOR3 *pvnormal)
// {
//     TRACE("pout %p, pvpoint %p, pvnormal %p\n", pout, pvpoint, pvnormal);
//
//     pout->a = pvnormal->x;
//     pout->b = pvnormal->y;
//     pout->c = pvnormal->z;
//     pout->d = -D3DXVec3Dot(pvpoint, pvnormal);
//     return pout;
// }
//
// D3DXPLANE*  D3DXPlaneFromPoints(D3DXPLANE *pout, const D3DXVECTOR3 *pv1, const D3DXVECTOR3 *pv2, const D3DXVECTOR3 *pv3)
// {
//     D3DXVECTOR3 edge1, edge2, normal, Nnormal;
//
//     TRACE("pout %p, pv1 %p, pv2 %p, pv3 %p\n", pout, pv1, pv2, pv3);
//
//     edge1.x = 0.0f; edge1.y = 0.0f; edge1.z = 0.0f;
//     edge2.x = 0.0f; edge2.y = 0.0f; edge2.z = 0.0f;
//     D3DXVec3Subtract(&edge1, pv2, pv1);
//     D3DXVec3Subtract(&edge2, pv3, pv1);
//     D3DXVec3Cross(&normal, &edge1, &edge2);
//     D3DXVec3Normalize(&Nnormal, &normal);
//     D3DXPlaneFromPointNormal(pout, pv1, &Nnormal);
//     return pout;
// }
//
// D3DXVECTOR3*  D3DXPlaneIntersectLine(D3DXVECTOR3 *pout, const D3DXPLANE *pp, const D3DXVECTOR3 *pv1, const D3DXVECTOR3 *pv2)
// {
//     D3DXVECTOR3 direction, normal;
//     FLOAT dot, temp;
//
//     TRACE("pout %p, pp %p, pv1 %p, pv2 %p\n", pout, pp, pv1, pv2);
//
//     normal.x = pp->a;
//     normal.y = pp->b;
//     normal.z = pp->c;
//     direction.x = pv2->x - pv1->x;
//     direction.y = pv2->y - pv1->y;
//     direction.z = pv2->z - pv1->z;
//     dot = D3DXVec3Dot(&normal, &direction);
//     if ( !dot ) return NULL;
//     temp = ( pp->d + D3DXVec3Dot(&normal, pv1) ) / dot;
//     pout->x = pv1->x - temp * direction.x;
//     pout->y = pv1->y - temp * direction.y;
//     pout->z = pv1->z - temp * direction.z;
//     return pout;
// }
//
// D3DXPLANE *  D3DXPlaneNormalize(D3DXPLANE *out, const D3DXPLANE *p)
// {
//     FLOAT norm;
//
//     TRACE("out %p, p %p\n", out, p);
//
//     norm = sqrtf(p->a * p->a + p->b * p->b + p->c * p->c);
//     if (norm)
//     {
//         out->a = p->a / norm;
//         out->b = p->b / norm;
//         out->c = p->c / norm;
//         out->d = p->d / norm;
//     }
//     else
//     {
//         out->a = 0.0f;
//         out->b = 0.0f;
//         out->c = 0.0f;
//         out->d = 0.0f;
//     }
//
//     return out;
// }
//
// D3DXPLANE*  D3DXPlaneTransform(D3DXPLANE *pout, const D3DXPLANE *pplane, const D3DXMATRIX *pm)
// {
//     const D3DXPLANE plane = *pplane;
//
//     TRACE("pout %p, pplane %p, pm %p\n", pout, pplane, pm);
//
//     pout->a = pm->m[0][0] * plane.a + pm->m[1][0] * plane.b + pm->m[2][0] * plane.c + pm->m[3][0] * plane.d;
//     pout->b = pm->m[0][1] * plane.a + pm->m[1][1] * plane.b + pm->m[2][1] * plane.c + pm->m[3][1] * plane.d;
//     pout->c = pm->m[0][2] * plane.a + pm->m[1][2] * plane.b + pm->m[2][2] * plane.c + pm->m[3][2] * plane.d;
//     pout->d = pm->m[0][3] * plane.a + pm->m[1][3] * plane.b + pm->m[2][3] * plane.c + pm->m[3][3] * plane.d;
//     return pout;
// }
//
// D3DXPLANE*  D3DXPlaneTransformArray(D3DXPLANE* out, UINT outstride, const D3DXPLANE* in, UINT instride, const D3DXMATRIX* matrix, UINT elements)
// {
//     UINT i;
//
//     TRACE("out %p, outstride %u, in %p, instride %u, matrix %p, elements %u\n", out, outstride, in, instride, matrix, elements);
//
//     for (i = 0; i < elements; ++i) {
//         D3DXPlaneTransform(
//             (D3DXPLANE*)((char*)out + outstride * i),
//             (const D3DXPLANE*)((const char*)in + instride * i),
//             matrix);
//     }
//     return out;
// }
//
// /*_________________D3DXQUATERNION________________*/
//
// D3DXQUATERNION*  D3DXQuaternionBaryCentric(D3DXQUATERNION *pout, const D3DXQUATERNION *pq1, const D3DXQUATERNION *pq2, const D3DXQUATERNION *pq3, FLOAT f, FLOAT g)
// {
//     D3DXQUATERNION temp1, temp2;
//
//      TRACE("pout %p, pq1 %p, pq2 %p, pq3 %p, f %f, g %f\n", pout, pq1, pq2, pq3, f, g);
//
//     D3DXQuaternionSlerp(pout, D3DXQuaternionSlerp(&temp1, pq1, pq2, f + g), D3DXQuaternionSlerp(&temp2, pq1, pq3, f+g), g / (f + g));
//     return pout;
// }
//
// D3DXQUATERNION *  D3DXQuaternionExp(D3DXQUATERNION *out, const D3DXQUATERNION *q)
// {
//     FLOAT norm;
//
//     TRACE("out %p, q %p\n", out, q);
//
//     norm = sqrtf(q->x * q->x + q->y * q->y + q->z * q->z);
//     if (norm)
//     {
//         out->x = sinf(norm) * q->x / norm;
//         out->y = sinf(norm) * q->y / norm;
//         out->z = sinf(norm) * q->z / norm;
//         out->w = cosf(norm);
//     }
//     else
//     {
//         out->x = 0.0f;
//         out->y = 0.0f;
//         out->z = 0.0f;
//         out->w = 1.0f;
//     }
//
//     return out;
// }
//
// D3DXQUATERNION*  D3DXQuaternionInverse(D3DXQUATERNION *pout, const D3DXQUATERNION *pq)
// {
//     FLOAT norm;
//
//     TRACE("pout %p, pq %p\n", pout, pq);
//
//     norm = D3DXQuaternionLengthSq(pq);
//
//     pout->x = -pq->x / norm;
//     pout->y = -pq->y / norm;
//     pout->z = -pq->z / norm;
//     pout->w = pq->w / norm;
//     return pout;
// }
//
// D3DXQUATERNION *  D3DXQuaternionLn(D3DXQUATERNION *out, const D3DXQUATERNION *q)
// {
//     FLOAT t;
//
//     TRACE("out %p, q %p\n", out, q);
//
//     if ((q->w >= 1.0f) || (q->w == -1.0f))
//         t = 1.0f;
//     else
//         t = acosf(q->w) / sqrtf(1.0f - q->w * q->w);
//
//     out->x = t * q->x;
//     out->y = t * q->y;
//     out->z = t * q->z;
//     out->w = 0.0f;
//
//     return out;
// }
//
// D3DXQUATERNION*  D3DXQuaternionMultiply(D3DXQUATERNION *pout, const D3DXQUATERNION *pq1, const D3DXQUATERNION *pq2)
// {
//     D3DXQUATERNION out;
//
//     TRACE("pout %p, pq1 %p, pq2 %p\n", pout, pq1, pq2);
//
//     out.x = pq2->w * pq1->x + pq2->x * pq1->w + pq2->y * pq1->z - pq2->z * pq1->y;
//     out.y = pq2->w * pq1->y - pq2->x * pq1->z + pq2->y * pq1->w + pq2->z * pq1->x;
//     out.z = pq2->w * pq1->z + pq2->x * pq1->y - pq2->y * pq1->x + pq2->z * pq1->w;
//     out.w = pq2->w * pq1->w - pq2->x * pq1->x - pq2->y * pq1->y - pq2->z * pq1->z;
//     *pout = out;
//     return pout;
// }
//
// D3DXQUATERNION *  D3DXQuaternionNormalize(D3DXQUATERNION *out, const D3DXQUATERNION *q)
// {
//     FLOAT norm;
//
//     TRACE("out %p, q %p\n", out, q);
//
//     norm = D3DXQuaternionLength(q);
//
//     out->x = q->x / norm;
//     out->y = q->y / norm;
//     out->z = q->z / norm;
//     out->w = q->w / norm;
//
//     return out;
// }
//
// D3DXQUATERNION *  D3DXQuaternionRotationAxis(D3DXQUATERNION *out, const D3DXVECTOR3 *v, FLOAT angle)
// {
//     D3DXVECTOR3 temp;
//
//     TRACE("out %p, v %p, angle %f\n", out, v, angle);
//
//     D3DXVec3Normalize(&temp, v);
//
//     out->x = sinf(angle / 2.0f) * temp.x;
//     out->y = sinf(angle / 2.0f) * temp.y;
//     out->z = sinf(angle / 2.0f) * temp.z;
//     out->w = cosf(angle / 2.0f);
//
//     return out;
// }
//
// D3DXQUATERNION *  D3DXQuaternionRotationMatrix(D3DXQUATERNION *out, const D3DXMATRIX *m)
// {
//     FLOAT s, trace;
//
//     TRACE("out %p, m %p\n", out, m);
//
//     trace = m->m[0][0] + m->m[1][1] + m->m[2][2] + 1.0f;
//     if (trace > 1.0f)
//     {
//         s = 2.0f * sqrtf(trace);
//         out->x = (m->m[1][2] - m->m[2][1]) / s;
//         out->y = (m->m[2][0] - m->m[0][2]) / s;
//         out->z = (m->m[0][1] - m->m[1][0]) / s;
//         out->w = 0.25f * s;
//     }
//     else
//     {
//         int i, maxi = 0;
//
//         for (i = 1; i < 3; i++)
//         {
//             if (m->m[i][i] > m->m[maxi][maxi])
//                 maxi = i;
//         }
//
//         switch (maxi)
//         {
//             case 0:
//                 s = 2.0f * sqrtf(1.0f + m->m[0][0] - m->m[1][1] - m->m[2][2]);
//                 out->x = 0.25f * s;
//                 out->y = (m->m[0][1] + m->m[1][0]) / s;
//                 out->z = (m->m[0][2] + m->m[2][0]) / s;
//                 out->w = (m->m[1][2] - m->m[2][1]) / s;
//                 break;
//
//             case 1:
//                 s = 2.0f * sqrtf(1.0f + m->m[1][1] - m->m[0][0] - m->m[2][2]);
//                 out->x = (m->m[0][1] + m->m[1][0]) / s;
//                 out->y = 0.25f * s;
//                 out->z = (m->m[1][2] + m->m[2][1]) / s;
//                 out->w = (m->m[2][0] - m->m[0][2]) / s;
//                 break;
//
//             case 2:
//                 s = 2.0f * sqrtf(1.0f + m->m[2][2] - m->m[0][0] - m->m[1][1]);
//                 out->x = (m->m[0][2] + m->m[2][0]) / s;
//                 out->y = (m->m[1][2] + m->m[2][1]) / s;
//                 out->z = 0.25f * s;
//                 out->w = (m->m[0][1] - m->m[1][0]) / s;
//                 break;
//         }
//     }
//
//     return out;
// }
//
// D3DXQUATERNION *  D3DXQuaternionRotationYawPitchRoll(D3DXQUATERNION *out, FLOAT yaw, FLOAT pitch, FLOAT roll)
// {
//     FLOAT syaw, cyaw, spitch, cpitch, sroll, croll;
//
//     TRACE("out %p, yaw %f, pitch %f, roll %f\n", out, yaw, pitch, roll);
//
//     syaw = sinf(yaw / 2.0f);
//     cyaw = cosf(yaw / 2.0f);
//     spitch = sinf(pitch / 2.0f);
//     cpitch = cosf(pitch / 2.0f);
//     sroll = sinf(roll / 2.0f);
//     croll = cosf(roll / 2.0f);
//
//     out->x = syaw * cpitch * sroll + cyaw * spitch * croll;
//     out->y = syaw * cpitch * croll - cyaw * spitch * sroll;
//     out->z = cyaw * cpitch * sroll - syaw * spitch * croll;
//     out->w = cyaw * cpitch * croll + syaw * spitch * sroll;
//
//     return out;
// }
//
// D3DXQUATERNION *  D3DXQuaternionSlerp(D3DXQUATERNION *out, const D3DXQUATERNION *q1,
//         const D3DXQUATERNION *q2, FLOAT t)
// {
//     FLOAT dot, temp;
//
//     TRACE("out %p, q1 %p, q2 %p, t %f\n", out, q1, q2, t);
//
//     temp = 1.0f - t;
//     dot = D3DXQuaternionDot(q1, q2);
//     if (dot < 0.0f)
//     {
//         t = -t;
//         dot = -dot;
//     }
//
//     if (1.0f - dot > 0.001f)
//     {
//         FLOAT theta = acosf(dot);
//
//         temp = sinf(theta * temp) / sinf(theta);
//         t = sinf(theta * t) / sinf(theta);
//     }
//
//     out->x = temp * q1->x + t * q2->x;
//     out->y = temp * q1->y + t * q2->y;
//     out->z = temp * q1->z + t * q2->z;
//     out->w = temp * q1->w + t * q2->w;
//
//     return out;
// }
//
// D3DXQUATERNION*  D3DXQuaternionSquad(D3DXQUATERNION *pout, const D3DXQUATERNION *pq1, const D3DXQUATERNION *pq2, const D3DXQUATERNION *pq3, const D3DXQUATERNION *pq4, FLOAT t)
// {
//     D3DXQUATERNION temp1, temp2;
//
//     TRACE("pout %p, pq1 %p, pq2 %p, pq3 %p, pq4 %p, t %f\n", pout, pq1, pq2, pq3, pq4, t);
//
//     D3DXQuaternionSlerp(pout, D3DXQuaternionSlerp(&temp1, pq1, pq4, t), D3DXQuaternionSlerp(&temp2, pq2, pq3, t), 2.0f * t * (1.0f - t));
//     return pout;
// }
//
// static D3DXQUATERNION add_diff(const D3DXQUATERNION *q1, const D3DXQUATERNION *q2, const FLOAT add)
// {
//     D3DXQUATERNION temp;
//
//     temp.x = q1->x + add * q2->x;
//     temp.y = q1->y + add * q2->y;
//     temp.z = q1->z + add * q2->z;
//     temp.w = q1->w + add * q2->w;
//
//     return temp;
// }
//
// void WINAPI D3DXQuaternionSquadSetup(D3DXQUATERNION *paout, D3DXQUATERNION *pbout, D3DXQUATERNION *pcout, const D3DXQUATERNION *pq0, const D3DXQUATERNION *pq1, const D3DXQUATERNION *pq2, const D3DXQUATERNION *pq3)
// {
//     D3DXQUATERNION q, temp1, temp2, temp3, zero;
//     D3DXQUATERNION aout, cout;
//
//     TRACE("paout %p, pbout %p, pcout %p, pq0 %p, pq1 %p, pq2 %p, pq3 %p\n", paout, pbout, pcout, pq0, pq1, pq2, pq3);
//
//     zero.x = 0.0f;
//     zero.y = 0.0f;
//     zero.z = 0.0f;
//     zero.w = 0.0f;
//
//     if (D3DXQuaternionDot(pq0, pq1) < 0.0f)
//         temp2 = add_diff(&zero, pq0, -1.0f);
//     else
//         temp2 = *pq0;
//
//     if (D3DXQuaternionDot(pq1, pq2) < 0.0f)
//         cout = add_diff(&zero, pq2, -1.0f);
//     else
//         cout = *pq2;
//
//     if (D3DXQuaternionDot(&cout, pq3) < 0.0f)
//         temp3 = add_diff(&zero, pq3, -1.0f);
//     else
//         temp3 = *pq3;
//
//     D3DXQuaternionInverse(&temp1, pq1);
//     D3DXQuaternionMultiply(&temp2, &temp1, &temp2);
//     D3DXQuaternionLn(&temp2, &temp2);
//     D3DXQuaternionMultiply(&q, &temp1, &cout);
//     D3DXQuaternionLn(&q, &q);
//     temp1 = add_diff(&temp2, &q, 1.0f);
//     temp1.x *= -0.25f;
//     temp1.y *= -0.25f;
//     temp1.z *= -0.25f;
//     temp1.w *= -0.25f;
//     D3DXQuaternionExp(&temp1, &temp1);
//     D3DXQuaternionMultiply(&aout, pq1, &temp1);
//
//     D3DXQuaternionInverse(&temp1, &cout);
//     D3DXQuaternionMultiply(&temp2, &temp1, pq1);
//     D3DXQuaternionLn(&temp2, &temp2);
//     D3DXQuaternionMultiply(&q, &temp1, &temp3);
//     D3DXQuaternionLn(&q, &q);
//     temp1 = add_diff(&temp2, &q, 1.0f);
//     temp1.x *= -0.25f;
//     temp1.y *= -0.25f;
//     temp1.z *= -0.25f;
//     temp1.w *= -0.25f;
//     D3DXQuaternionExp(&temp1, &temp1);
//     D3DXQuaternionMultiply(pbout, &cout, &temp1);
//     *paout = aout;
//     *pcout = cout;
// }
//
// void WINAPI D3DXQuaternionToAxisAngle(const D3DXQUATERNION *pq, D3DXVECTOR3 *paxis, FLOAT *pangle)
// {
//     TRACE("pq %p, paxis %p, pangle %p\n", pq, paxis, pangle);
//
//     if (paxis)
//     {
//         paxis->x = pq->x;
//         paxis->y = pq->y;
//         paxis->z = pq->z;
//     }
//     if (pangle)
//         *pangle = 2.0f * acosf(pq->w);
// }
//
// /*_________________D3DXVec2_____________________*/
//
// D3DXVECTOR2*  D3DXVec2BaryCentric(D3DXVECTOR2 *pout, const D3DXVECTOR2 *pv1, const D3DXVECTOR2 *pv2, const D3DXVECTOR2 *pv3, FLOAT f, FLOAT g)
// {
//     TRACE("pout %p, pv1 %p, pv2 %p, pv3 %p, f %f, g %f\n", pout, pv1, pv2, pv3, f, g);
//
//     pout->x = (1.0f-f-g) * (pv1->x) + f * (pv2->x) + g * (pv3->x);
//     pout->y = (1.0f-f-g) * (pv1->y) + f * (pv2->y) + g * (pv3->y);
//     return pout;
// }
//
// D3DXVECTOR2*  D3DXVec2CatmullRom(D3DXVECTOR2 *pout, const D3DXVECTOR2 *pv0, const D3DXVECTOR2 *pv1, const D3DXVECTOR2 *pv2, const D3DXVECTOR2 *pv3, FLOAT s)
// {
//     TRACE("pout %p, pv0 %p, pv1 %p, pv2 %p, pv3 %p, s %f\n", pout, pv0, pv1, pv2, pv3, s);
//
//     pout->x = 0.5f * (2.0f * pv1->x + (pv2->x - pv0->x) *s + (2.0f *pv0->x - 5.0f * pv1->x + 4.0f * pv2->x - pv3->x) * s * s + (pv3->x -3.0f * pv2->x + 3.0f * pv1->x - pv0->x) * s * s * s);
//     pout->y = 0.5f * (2.0f * pv1->y + (pv2->y - pv0->y) *s + (2.0f *pv0->y - 5.0f * pv1->y + 4.0f * pv2->y - pv3->y) * s * s + (pv3->y -3.0f * pv2->y + 3.0f * pv1->y - pv0->y) * s * s * s);
//     return pout;
// }
//
// D3DXVECTOR2*  D3DXVec2Hermite(D3DXVECTOR2 *pout, const D3DXVECTOR2 *pv1, const D3DXVECTOR2 *pt1, const D3DXVECTOR2 *pv2, const D3DXVECTOR2 *pt2, FLOAT s)
// {
//     FLOAT h1, h2, h3, h4;
//
//     TRACE("pout %p, pv1 %p, pt1 %p, pv2 %p, pt2 %p, s %f\n", pout, pv1, pt1, pv2, pt2, s);
//
//     h1 = 2.0f * s * s * s - 3.0f * s * s + 1.0f;
//     h2 = s * s * s - 2.0f * s * s + s;
//     h3 = -2.0f * s * s * s + 3.0f * s * s;
//     h4 = s * s * s - s * s;
//
//     pout->x = h1 * (pv1->x) + h2 * (pt1->x) + h3 * (pv2->x) + h4 * (pt2->x);
//     pout->y = h1 * (pv1->y) + h2 * (pt1->y) + h3 * (pv2->y) + h4 * (pt2->y);
//     return pout;
// }
//
// D3DXVECTOR2*  D3DXVec2Normalize(D3DXVECTOR2 *pout, const D3DXVECTOR2 *pv)
// {
//     FLOAT norm;
//
//     TRACE("pout %p, pv %p\n", pout, pv);
//
//     norm = D3DXVec2Length(pv);
//     if ( !norm )
//     {
//         pout->x = 0.0f;
//         pout->y = 0.0f;
//     }
//     else
//     {
//         pout->x = pv->x / norm;
//         pout->y = pv->y / norm;
//     }
//
//     return pout;
// }
//
// D3DXVECTOR4*  D3DXVec2Transform(D3DXVECTOR4 *pout, const D3DXVECTOR2 *pv, const D3DXMATRIX *pm)
// {
//     D3DXVECTOR4 out;
//
//     TRACE("pout %p, pv %p, pm %p\n", pout, pv, pm);
//
//     out.x = pm->m[0][0] * pv->x + pm->m[1][0] * pv->y  + pm->m[3][0];
//     out.y = pm->m[0][1] * pv->x + pm->m[1][1] * pv->y  + pm->m[3][1];
//     out.z = pm->m[0][2] * pv->x + pm->m[1][2] * pv->y  + pm->m[3][2];
//     out.w = pm->m[0][3] * pv->x + pm->m[1][3] * pv->y  + pm->m[3][3];
//     *pout = out;
//     return pout;
// }
//
// D3DXVECTOR4*  D3DXVec2TransformArray(D3DXVECTOR4* out, UINT outstride, const D3DXVECTOR2* in, UINT instride, const D3DXMATRIX* matrix, UINT elements)
// {
//     UINT i;
//
//     TRACE("out %p, outstride %u, in %p, instride %u, matrix %p, elements %u\n", out, outstride, in, instride, matrix, elements);
//
//     for (i = 0; i < elements; ++i) {
//         D3DXVec2Transform(
//             (D3DXVECTOR4*)((char*)out + outstride * i),
//             (const D3DXVECTOR2*)((const char*)in + instride * i),
//             matrix);
//     }
//     return out;
// }
//
// D3DXVECTOR2*  D3DXVec2TransformCoord(D3DXVECTOR2 *pout, const D3DXVECTOR2 *pv, const D3DXMATRIX *pm)
// {
//     D3DXVECTOR2 v;
//     FLOAT norm;
//
//     TRACE("pout %p, pv %p, pm %p\n", pout, pv, pm);
//
//     v = *pv;
//     norm = pm->m[0][3] * pv->x + pm->m[1][3] * pv->y + pm->m[3][3];
//
//     pout->x = (pm->m[0][0] * v.x + pm->m[1][0] * v.y + pm->m[3][0]) / norm;
//     pout->y = (pm->m[0][1] * v.x + pm->m[1][1] * v.y + pm->m[3][1]) / norm;
//
//     return pout;
// }
//
// D3DXVECTOR2*  D3DXVec2TransformCoordArray(D3DXVECTOR2* out, UINT outstride, const D3DXVECTOR2* in, UINT instride, const D3DXMATRIX* matrix, UINT elements)
// {
//     UINT i;
//
//     TRACE("out %p, outstride %u, in %p, instride %u, matrix %p, elements %u\n", out, outstride, in, instride, matrix, elements);
//
//     for (i = 0; i < elements; ++i) {
//         D3DXVec2TransformCoord(
//             (D3DXVECTOR2*)((char*)out + outstride * i),
//             (const D3DXVECTOR2*)((const char*)in + instride * i),
//             matrix);
//     }
//     return out;
// }
//
// D3DXVECTOR2*  D3DXVec2TransformNormal(D3DXVECTOR2 *pout, const D3DXVECTOR2 *pv, const D3DXMATRIX *pm)
// {
//     const D3DXVECTOR2 v = *pv;
//
//     TRACE("pout %p, pv %p, pm %p\n", pout, pv, pm);
//
//     pout->x = pm->m[0][0] * v.x + pm->m[1][0] * v.y;
//     pout->y = pm->m[0][1] * v.x + pm->m[1][1] * v.y;
//     return pout;
// }
//
// D3DXVECTOR2*  D3DXVec2TransformNormalArray(D3DXVECTOR2* out, UINT outstride, const D3DXVECTOR2 *in, UINT instride, const D3DXMATRIX *matrix, UINT elements)
// {
//     UINT i;
//
//     TRACE("out %p, outstride %u, in %p, instride %u, matrix %p, elements %u\n", out, outstride, in, instride, matrix, elements);
//
//     for (i = 0; i < elements; ++i) {
//         D3DXVec2TransformNormal(
//             (D3DXVECTOR2*)((char*)out + outstride * i),
//             (const D3DXVECTOR2*)((const char*)in + instride * i),
//             matrix);
//     }
//     return out;
// }
//
// /*_________________D3DXVec3_____________________*/
//
// D3DXVECTOR3*  D3DXVec3BaryCentric(D3DXVECTOR3 *pout, const D3DXVECTOR3 *pv1, const D3DXVECTOR3 *pv2, const D3DXVECTOR3 *pv3, FLOAT f, FLOAT g)
// {
//     TRACE("pout %p, pv1 %p, pv2 %p, pv3 %p, f %f, g %f\n", pout, pv1, pv2, pv3, f, g);
//
//     pout->x = (1.0f-f-g) * (pv1->x) + f * (pv2->x) + g * (pv3->x);
//     pout->y = (1.0f-f-g) * (pv1->y) + f * (pv2->y) + g * (pv3->y);
//     pout->z = (1.0f-f-g) * (pv1->z) + f * (pv2->z) + g * (pv3->z);
//     return pout;
// }
//
// D3DXVECTOR3*  D3DXVec3CatmullRom( D3DXVECTOR3 *pout, const D3DXVECTOR3 *pv0, const D3DXVECTOR3 *pv1, const D3DXVECTOR3 *pv2, const D3DXVECTOR3 *pv3, FLOAT s)
// {
//     TRACE("pout %p, pv0 %p, pv1 %p, pv2 %p, pv3 %p, s %f\n", pout, pv0, pv1, pv2, pv3, s);
//
//     pout->x = 0.5f * (2.0f * pv1->x + (pv2->x - pv0->x) *s + (2.0f *pv0->x - 5.0f * pv1->x + 4.0f * pv2->x - pv3->x) * s * s + (pv3->x -3.0f * pv2->x + 3.0f * pv1->x - pv0->x) * s * s * s);
//     pout->y = 0.5f * (2.0f * pv1->y + (pv2->y - pv0->y) *s + (2.0f *pv0->y - 5.0f * pv1->y + 4.0f * pv2->y - pv3->y) * s * s + (pv3->y -3.0f * pv2->y + 3.0f * pv1->y - pv0->y) * s * s * s);
//     pout->z = 0.5f * (2.0f * pv1->z + (pv2->z - pv0->z) *s + (2.0f *pv0->z - 5.0f * pv1->z + 4.0f * pv2->z - pv3->z) * s * s + (pv3->z -3.0f * pv2->z + 3.0f * pv1->z - pv0->z) * s * s * s);
//     return pout;
// }
//
// D3DXVECTOR3*  D3DXVec3Hermite(D3DXVECTOR3 *pout, const D3DXVECTOR3 *pv1, const D3DXVECTOR3 *pt1, const D3DXVECTOR3 *pv2, const D3DXVECTOR3 *pt2, FLOAT s)
// {
//     FLOAT h1, h2, h3, h4;
//
//     TRACE("pout %p, pv1 %p, pt1 %p, pv2 %p, pt2 %p, s %f\n", pout, pv1, pt1, pv2, pt2, s);
//
//     h1 = 2.0f * s * s * s - 3.0f * s * s + 1.0f;
//     h2 = s * s * s - 2.0f * s * s + s;
//     h3 = -2.0f * s * s * s + 3.0f * s * s;
//     h4 = s * s * s - s * s;
//
//     pout->x = h1 * (pv1->x) + h2 * (pt1->x) + h3 * (pv2->x) + h4 * (pt2->x);
//     pout->y = h1 * (pv1->y) + h2 * (pt1->y) + h3 * (pv2->y) + h4 * (pt2->y);
//     pout->z = h1 * (pv1->z) + h2 * (pt1->z) + h3 * (pv2->z) + h4 * (pt2->z);
//     return pout;
// }
//
// D3DXVECTOR3*  D3DXVec3Normalize(D3DXVECTOR3 *pout, const D3DXVECTOR3 *pv)
// {
//     FLOAT norm;
//
//     TRACE("pout %p, pv %p\n", pout, pv);
//
//     norm = D3DXVec3Length(pv);
//     if ( !norm )
//     {
//         pout->x = 0.0f;
//         pout->y = 0.0f;
//         pout->z = 0.0f;
//     }
//     else
//     {
//         pout->x = pv->x / norm;
//         pout->y = pv->y / norm;
//         pout->z = pv->z / norm;
//     }
//
//     return pout;
// }
//
// D3DXVECTOR3*  D3DXVec3Project(D3DXVECTOR3 *pout, const D3DXVECTOR3 *pv, const D3DVIEWPORT9 *pviewport, const D3DXMATRIX *pprojection, const D3DXMATRIX *pview, const D3DXMATRIX *pworld)
// {
//     D3DXMATRIX m;
//
//     TRACE("pout %p, pv %p, pviewport %p, pprojection %p, pview %p, pworld %p\n", pout, pv, pviewport, pprojection, pview, pworld);
//
//     D3DXMatrixIdentity(&m);
//     if (pworld) D3DXMatrixMultiply(&m, &m, pworld);
//     if (pview) D3DXMatrixMultiply(&m, &m, pview);
//     if (pprojection) D3DXMatrixMultiply(&m, &m, pprojection);
//
//     D3DXVec3TransformCoord(pout, pv, &m);
//
//     if (pviewport)
//     {
//         pout->x = pviewport->X +  ( 1.0f + pout->x ) * pviewport->Width / 2.0f;
//         pout->y = pviewport->Y +  ( 1.0f - pout->y ) * pviewport->Height / 2.0f;
//         pout->z = pviewport->MinZ + pout->z * ( pviewport->MaxZ - pviewport->MinZ );
//     }
//     return pout;
// }
//
// D3DXVECTOR3*  D3DXVec3ProjectArray(D3DXVECTOR3* out, UINT outstride, const D3DXVECTOR3* in, UINT instride, const D3DVIEWPORT9* viewport, const D3DXMATRIX* projection, const D3DXMATRIX* view, const D3DXMATRIX* world, UINT elements)
// {
//     UINT i;
//
//     TRACE("out %p, outstride %u, in %p, instride %u, viewport %p, projection %p, view %p, world %p, elements %u\n",
//         out, outstride, in, instride, viewport, projection, view, world, elements);
//
//     for (i = 0; i < elements; ++i) {
//         D3DXVec3Project(
//             (D3DXVECTOR3*)((char*)out + outstride * i),
//             (const D3DXVECTOR3*)((const char*)in + instride * i),
//             viewport, projection, view, world);
//     }
//     return out;
// }
//
// D3DXVECTOR4*  D3DXVec3Transform(D3DXVECTOR4 *pout, const D3DXVECTOR3 *pv, const D3DXMATRIX *pm)
// {
//     D3DXVECTOR4 out;
//
//     TRACE("pout %p, pv %p, pm %p\n", pout, pv, pm);
//
//     out.x = pm->m[0][0] * pv->x + pm->m[1][0] * pv->y + pm->m[2][0] * pv->z + pm->m[3][0];
//     out.y = pm->m[0][1] * pv->x + pm->m[1][1] * pv->y + pm->m[2][1] * pv->z + pm->m[3][1];
//     out.z = pm->m[0][2] * pv->x + pm->m[1][2] * pv->y + pm->m[2][2] * pv->z + pm->m[3][2];
//     out.w = pm->m[0][3] * pv->x + pm->m[1][3] * pv->y + pm->m[2][3] * pv->z + pm->m[3][3];
//     *pout = out;
//     return pout;
// }
//
// D3DXVECTOR4*  D3DXVec3TransformArray(D3DXVECTOR4* out, UINT outstride, const D3DXVECTOR3* in, UINT instride, const D3DXMATRIX* matrix, UINT elements)
// {
//     UINT i;
//
//     TRACE("out %p, outstride %u, in %p, instride %u, matrix %p, elements %u\n", out, outstride, in, instride, matrix, elements);
//
//     for (i = 0; i < elements; ++i) {
//         D3DXVec3Transform(
//             (D3DXVECTOR4*)((char*)out + outstride * i),
//             (const D3DXVECTOR3*)((const char*)in + instride * i),
//             matrix);
//     }
//     return out;
// }
//
// D3DXVECTOR3*  D3DXVec3TransformCoord(D3DXVECTOR3 *pout, const D3DXVECTOR3 *pv, const D3DXMATRIX *pm)
// {
//     D3DXVECTOR3 out;
//     FLOAT norm;
//
//     TRACE("pout %p, pv %p, pm %p\n", pout, pv, pm);
//
//     norm = pm->m[0][3] * pv->x + pm->m[1][3] * pv->y + pm->m[2][3] *pv->z + pm->m[3][3];
//
//     out.x = (pm->m[0][0] * pv->x + pm->m[1][0] * pv->y + pm->m[2][0] * pv->z + pm->m[3][0]) / norm;
//     out.y = (pm->m[0][1] * pv->x + pm->m[1][1] * pv->y + pm->m[2][1] * pv->z + pm->m[3][1]) / norm;
//     out.z = (pm->m[0][2] * pv->x + pm->m[1][2] * pv->y + pm->m[2][2] * pv->z + pm->m[3][2]) / norm;
//
//     *pout = out;
//
//     return pout;
// }
//
// D3DXVECTOR3*  D3DXVec3TransformCoordArray(D3DXVECTOR3* out, UINT outstride, const D3DXVECTOR3* in, UINT instride, const D3DXMATRIX* matrix, UINT elements)
// {
//     UINT i;
//
//     TRACE("out %p, outstride %u, in %p, instride %u, matrix %p, elements %u\n", out, outstride, in, instride, matrix, elements);
//
//     for (i = 0; i < elements; ++i) {
//         D3DXVec3TransformCoord(
//             (D3DXVECTOR3*)((char*)out + outstride * i),
//             (const D3DXVECTOR3*)((const char*)in + instride * i),
//             matrix);
//     }
//     return out;
// }
//
// D3DXVECTOR3*  D3DXVec3TransformNormal(D3DXVECTOR3 *pout, const D3DXVECTOR3 *pv, const D3DXMATRIX *pm)
// {
//     const D3DXVECTOR3 v = *pv;
//
//     TRACE("pout %p, pv %p, pm %p\n", pout, pv, pm);
//
//     pout->x = pm->m[0][0] * v.x + pm->m[1][0] * v.y + pm->m[2][0] * v.z;
//     pout->y = pm->m[0][1] * v.x + pm->m[1][1] * v.y + pm->m[2][1] * v.z;
//     pout->z = pm->m[0][2] * v.x + pm->m[1][2] * v.y + pm->m[2][2] * v.z;
//     return pout;
//
// }
//
// D3DXVECTOR3*  D3DXVec3TransformNormalArray(D3DXVECTOR3* out, UINT outstride, const D3DXVECTOR3* in, UINT instride, const D3DXMATRIX* matrix, UINT elements)
// {
//     UINT i;
//
//     TRACE("out %p, outstride %u, in %p, instride %u, matrix %p, elements %u\n", out, outstride, in, instride, matrix, elements);
//
//     for (i = 0; i < elements; ++i) {
//         D3DXVec3TransformNormal(
//             (D3DXVECTOR3*)((char*)out + outstride * i),
//             (const D3DXVECTOR3*)((const char*)in + instride * i),
//             matrix);
//     }
//     return out;
// }
//
// D3DXVECTOR3 *  D3DXVec3Unproject(D3DXVECTOR3 *out, const D3DXVECTOR3 *v,
//         const D3DVIEWPORT9 *viewport, const D3DXMATRIX *projection, const D3DXMATRIX *view,
//         const D3DXMATRIX *world)
// {
//     D3DXMATRIX m;
//
//     TRACE("out %p, v %p, viewport %p, projection %p, view %p, world %p.\n",
//             out, v, viewport, projection, view, world);
//
//     D3DXMatrixIdentity(&m);
//     if (world)
//         D3DXMatrixMultiply(&m, &m, world);
//     if (view)
//         D3DXMatrixMultiply(&m, &m, view);
//     if (projection)
//         D3DXMatrixMultiply(&m, &m, projection);
//     D3DXMatrixInverse(&m, NULL, &m);
//
//     *out = *v;
//     if (viewport)
//     {
//         out->x = 2.0f * (out->x - viewport->X) / viewport->Width - 1.0f;
//         out->y = 1.0f - 2.0f * (out->y - viewport->Y) / viewport->Height;
//         out->z = (out->z - viewport->MinZ) / (viewport->MaxZ - viewport->MinZ);
//     }
//     D3DXVec3TransformCoord(out, out, &m);
//     return out;
// }
//
// D3DXVECTOR3*  D3DXVec3UnprojectArray(D3DXVECTOR3* out, UINT outstride, const D3DXVECTOR3* in, UINT instride, const D3DVIEWPORT9* viewport, const D3DXMATRIX* projection, const D3DXMATRIX* view, const D3DXMATRIX* world, UINT elements)
// {
//     UINT i;
//
//     TRACE("out %p, outstride %u, in %p, instride %u, viewport %p, projection %p, view %p, world %p, elements %u\n",
//         out, outstride, in, instride, viewport, projection, view, world, elements);
//
//     for (i = 0; i < elements; ++i) {
//         D3DXVec3Unproject(
//             (D3DXVECTOR3*)((char*)out + outstride * i),
//             (const D3DXVECTOR3*)((const char*)in + instride * i),
//             viewport, projection, view, world);
//     }
//     return out;
// }
//
// /*_________________D3DXVec4_____________________*/
//
// D3DXVECTOR4*  D3DXVec4BaryCentric(D3DXVECTOR4 *pout, const D3DXVECTOR4 *pv1, const D3DXVECTOR4 *pv2, const D3DXVECTOR4 *pv3, FLOAT f, FLOAT g)
// {
//     TRACE("pout %p, pv1 %p, pv2 %p, pv3 %p, f %f, g %f\n", pout, pv1, pv2, pv3, f, g);
//
//     pout->x = (1.0f-f-g) * (pv1->x) + f * (pv2->x) + g * (pv3->x);
//     pout->y = (1.0f-f-g) * (pv1->y) + f * (pv2->y) + g * (pv3->y);
//     pout->z = (1.0f-f-g) * (pv1->z) + f * (pv2->z) + g * (pv3->z);
//     pout->w = (1.0f-f-g) * (pv1->w) + f * (pv2->w) + g * (pv3->w);
//     return pout;
// }
//
// D3DXVECTOR4*  D3DXVec4CatmullRom(D3DXVECTOR4 *pout, const D3DXVECTOR4 *pv0, const D3DXVECTOR4 *pv1, const D3DXVECTOR4 *pv2, const D3DXVECTOR4 *pv3, FLOAT s)
// {
//     TRACE("pout %p, pv0 %p, pv1 %p, pv2 %p, pv3 %p, s %f\n", pout, pv0, pv1, pv2, pv3, s);
//
//     pout->x = 0.5f * (2.0f * pv1->x + (pv2->x - pv0->x) *s + (2.0f *pv0->x - 5.0f * pv1->x + 4.0f * pv2->x - pv3->x) * s * s + (pv3->x -3.0f * pv2->x + 3.0f * pv1->x - pv0->x) * s * s * s);
//     pout->y = 0.5f * (2.0f * pv1->y + (pv2->y - pv0->y) *s + (2.0f *pv0->y - 5.0f * pv1->y + 4.0f * pv2->y - pv3->y) * s * s + (pv3->y -3.0f * pv2->y + 3.0f * pv1->y - pv0->y) * s * s * s);
//     pout->z = 0.5f * (2.0f * pv1->z + (pv2->z - pv0->z) *s + (2.0f *pv0->z - 5.0f * pv1->z + 4.0f * pv2->z - pv3->z) * s * s + (pv3->z -3.0f * pv2->z + 3.0f * pv1->z - pv0->z) * s * s * s);
//     pout->w = 0.5f * (2.0f * pv1->w + (pv2->w - pv0->w) *s + (2.0f *pv0->w - 5.0f * pv1->w + 4.0f * pv2->w - pv3->w) * s * s + (pv3->w -3.0f * pv2->w + 3.0f * pv1->w - pv0->w) * s * s * s);
//     return pout;
// }
//
// D3DXVECTOR4*  D3DXVec4Cross(D3DXVECTOR4 *pout, const D3DXVECTOR4 *pv1, const D3DXVECTOR4 *pv2, const D3DXVECTOR4 *pv3)
// {
//     D3DXVECTOR4 out;
//
//     TRACE("pout %p, pv1 %p, pv2 %p, pv3 %p\n", pout, pv1, pv2, pv3);
//
//     out.x = pv1->y * (pv2->z * pv3->w - pv3->z * pv2->w) - pv1->z * (pv2->y * pv3->w - pv3->y * pv2->w) + pv1->w * (pv2->y * pv3->z - pv2->z *pv3->y);
//     out.y = -(pv1->x * (pv2->z * pv3->w - pv3->z * pv2->w) - pv1->z * (pv2->x * pv3->w - pv3->x * pv2->w) + pv1->w * (pv2->x * pv3->z - pv3->x * pv2->z));
//     out.z = pv1->x * (pv2->y * pv3->w - pv3->y * pv2->w) - pv1->y * (pv2->x *pv3->w - pv3->x * pv2->w) + pv1->w * (pv2->x * pv3->y - pv3->x * pv2->y);
//     out.w = -(pv1->x * (pv2->y * pv3->z - pv3->y * pv2->z) - pv1->y * (pv2->x * pv3->z - pv3->x *pv2->z) + pv1->z * (pv2->x * pv3->y - pv3->x * pv2->y));
//     *pout = out;
//     return pout;
// }
//
// D3DXVECTOR4*  D3DXVec4Hermite(D3DXVECTOR4 *pout, const D3DXVECTOR4 *pv1, const D3DXVECTOR4 *pt1, const D3DXVECTOR4 *pv2, const D3DXVECTOR4 *pt2, FLOAT s)
// {
//     FLOAT h1, h2, h3, h4;
//
//     TRACE("pout %p, pv1 %p, pt1 %p, pv2 %p, pt2 %p, s %f\n", pout, pv1, pt1, pv2, pt2, s);
//
//     h1 = 2.0f * s * s * s - 3.0f * s * s + 1.0f;
//     h2 = s * s * s - 2.0f * s * s + s;
//     h3 = -2.0f * s * s * s + 3.0f * s * s;
//     h4 = s * s * s - s * s;
//
//     pout->x = h1 * (pv1->x) + h2 * (pt1->x) + h3 * (pv2->x) + h4 * (pt2->x);
//     pout->y = h1 * (pv1->y) + h2 * (pt1->y) + h3 * (pv2->y) + h4 * (pt2->y);
//     pout->z = h1 * (pv1->z) + h2 * (pt1->z) + h3 * (pv2->z) + h4 * (pt2->z);
//     pout->w = h1 * (pv1->w) + h2 * (pt1->w) + h3 * (pv2->w) + h4 * (pt2->w);
//     return pout;
// }
//
// D3DXVECTOR4*  D3DXVec4Normalize(D3DXVECTOR4 *pout, const D3DXVECTOR4 *pv)
// {
//     FLOAT norm;
//
//     TRACE("pout %p, pv %p\n", pout, pv);
//
//     norm = D3DXVec4Length(pv);
//
//     pout->x = pv->x / norm;
//     pout->y = pv->y / norm;
//     pout->z = pv->z / norm;
//     pout->w = pv->w / norm;
//
//     return pout;
// }
//
// D3DXVECTOR4*  D3DXVec4Transform(D3DXVECTOR4 *pout, const D3DXVECTOR4 *pv, const D3DXMATRIX *pm)
// {
//     D3DXVECTOR4 out;
//
//     TRACE("pout %p, pv %p, pm %p\n", pout, pv, pm);
//
//     out.x = pm->m[0][0] * pv->x + pm->m[1][0] * pv->y + pm->m[2][0] * pv->z + pm->m[3][0] * pv->w;
//     out.y = pm->m[0][1] * pv->x + pm->m[1][1] * pv->y + pm->m[2][1] * pv->z + pm->m[3][1] * pv->w;
//     out.z = pm->m[0][2] * pv->x + pm->m[1][2] * pv->y + pm->m[2][2] * pv->z + pm->m[3][2] * pv->w;
//     out.w = pm->m[0][3] * pv->x + pm->m[1][3] * pv->y + pm->m[2][3] * pv->z + pm->m[3][3] * pv->w;
//     *pout = out;
//     return pout;
// }
//
// D3DXVECTOR4*  D3DXVec4TransformArray(D3DXVECTOR4* out, UINT outstride, const D3DXVECTOR4* in, UINT instride, const D3DXMATRIX* matrix, UINT elements)
// {
//     UINT i;
//
//     TRACE("out %p, outstride %u, in %p, instride %u, matrix %p, elements %u\n", out, outstride, in, instride, matrix, elements);
//
//     for (i = 0; i < elements; ++i) {
//         D3DXVec4Transform(
//             (D3DXVECTOR4*)((char*)out + outstride * i),
//             (const D3DXVECTOR4*)((const char*)in + instride * i),
//             matrix);
//     }
//     return out;
// }
//
// D3DXFLOAT16 * D3DXFloat32To16Array(D3DXFLOAT16 *pout, const FLOAT *pin, UINT n)
// {
//     unsigned int i;
//
//     TRACE("pout %p, pin %p, n %u\n", pout, pin, n);
//
//     for (i = 0; i < n; ++i)
//     {
//         pout[i].value = float_32_to_16(pin[i]);
//     }
//
//     return pout;
// }
//
// FLOAT * D3DXFloat16To32Array(FLOAT *pout, const D3DXFLOAT16 *pin, UINT n)
// {
//     unsigned int i;
//
//     TRACE("pout %p, pin %p, n %u\n", pout, pin, n);
//
//     for (i = 0; i < n; ++i)
//     {
//         pout[i] = float_16_to_32(pin[i].value);
//     }
//
//     return pout;
// }
//
// /*_________________D3DXSH________________*/
//
// FLOAT*  D3DXSHAdd(FLOAT *out, UINT order, const FLOAT *a, const FLOAT *b)
// {
//     UINT i;
//
//     TRACE("out %p, order %u, a %p, b %p\n", out, order, a, b);
//
//     for (i = 0; i < order * order; i++)
//         out[i] = a[i] + b[i];
//
//     return out;
// }
//
// FLOAT WINAPI D3DXSHDot(UINT order, const FLOAT *a, const FLOAT *b)
// {
//     FLOAT s;
//     UINT i;
//
//     TRACE("order %u, a %p, b %p\n", order, a, b);
//
//     s = a[0] * b[0];
//     for (i = 1; i < order * order; i++)
//         s += a[i] * b[i];
//
//     return s;
// }
//
// static void weightedcapintegrale(FLOAT *out, UINT order, FLOAT angle)
// {
//     FLOAT coeff[3];
//
//     coeff[0] = cosf(angle);
//
//     out[0] = 2.0f * D3DX_PI * (1.0f - coeff[0]);
//     out[1] = D3DX_PI * sinf(angle) * sinf(angle);
//     if (order <= 2)
//         return;
//
//     out[2] = coeff[0] * out[1];
//     if (order == 3)
//         return;
//
//     coeff[1] = coeff[0] * coeff[0];
//     coeff[2] = coeff[1] * coeff[1];
//
//     out[3] = D3DX_PI * (-1.25f * coeff[2] + 1.5f * coeff[1] - 0.25f);
//     if (order == 4)
//         return;
//
//     out[4] = -0.25f * D3DX_PI * coeff[0] * (7.0f * coeff[2] - 10.0f * coeff[1] + 3.0f);
//     if (order == 5)
//         return;
//
//     out[5] = D3DX_PI * (-2.625f * coeff[2] * coeff[1] + 4.375f * coeff[2] - 1.875f * coeff[1] + 0.125f);
// }
//
// HRESULT WINAPI D3DXSHEvalConeLight(UINT order, const D3DXVECTOR3 *dir, FLOAT radius,
//     FLOAT Rintensity, FLOAT Gintensity, FLOAT Bintensity, FLOAT *rout, FLOAT *gout, FLOAT *bout)
// {
//     FLOAT cap[6], clamped_angle, norm, scale, temp;
//     UINT i, index, j;
//
//     TRACE("order %u, dir %p, radius %f, red %f, green %f, blue %f, rout %p, gout %p, bout %p\n",
//         order, dir, radius, Rintensity, Gintensity, Bintensity, rout, gout, bout);
//
//     if (radius <= 0.0f)
//         return D3DXSHEvalDirectionalLight(order, dir, Rintensity, Gintensity, Bintensity, rout, gout, bout);
//
//     clamped_angle = (radius > D3DX_PI / 2.0f) ? (D3DX_PI / 2.0f) : radius;
//     norm = sinf(clamped_angle) * sinf(clamped_angle);
//
//     if (order > D3DXSH_MAXORDER)
//     {
//         WARN("Order clamped at D3DXSH_MAXORDER\n");
//         order = D3DXSH_MAXORDER;
//     }
//
//     weightedcapintegrale(cap, order, radius);
//     D3DXSHEvalDirection(rout, order, dir);
//
//     for (i = 0; i < order; i++)
//     {
//         scale = cap[i] / norm;
//
//         for (j = 0; j < 2 * i + 1; j++)
//         {
//             index = i * i + j;
//             temp = rout[index] * scale;
//
//             rout[index] = temp * Rintensity;
//             if (gout)
//                 gout[index] = temp * Gintensity;
//             if (bout)
//                 bout[index] = temp * Bintensity;
//         }
//     }
//
//     return D3D_OK;
// }
//
// FLOAT*  D3DXSHEvalDirection(FLOAT *out, UINT order, const D3DXVECTOR3 *dir)
// {
//     const FLOAT dirxx = dir->x * dir->x;
//     const FLOAT dirxy = dir->x * dir->y;
//     const FLOAT dirxz = dir->x * dir->z;
//     const FLOAT diryy = dir->y * dir->y;
//     const FLOAT diryz = dir->y * dir->z;
//     const FLOAT dirzz = dir->z * dir->z;
//     const FLOAT dirxxxx = dirxx * dirxx;
//     const FLOAT diryyyy = diryy * diryy;
//     const FLOAT dirzzzz = dirzz * dirzz;
//     const FLOAT dirxyxy = dirxy * dirxy;
//
//     TRACE("out %p, order %u, dir %p\n", out, order, dir);
//
//     if ((order < D3DXSH_MINORDER) || (order > D3DXSH_MAXORDER))
//         return out;
//
//     out[0] = 0.5f / sqrtf(D3DX_PI);
//     out[1] = -0.5f / sqrtf(D3DX_PI / 3.0f) * dir->y;
//     out[2] = 0.5f / sqrtf(D3DX_PI / 3.0f) * dir->z;
//     out[3] = -0.5f / sqrtf(D3DX_PI / 3.0f) * dir->x;
//     if (order == 2)
//         return out;
//
//     out[4] = 0.5f / sqrtf(D3DX_PI / 15.0f) * dirxy;
//     out[5] = -0.5f / sqrtf(D3DX_PI / 15.0f) * diryz;
//     out[6] = 0.25f / sqrtf(D3DX_PI / 5.0f) * (3.0f * dirzz - 1.0f);
//     out[7] = -0.5f / sqrtf(D3DX_PI / 15.0f) * dirxz;
//     out[8] = 0.25f / sqrtf(D3DX_PI / 15.0f) * (dirxx - diryy);
//     if (order == 3)
//         return out;
//
//     out[9] = -sqrtf(70.0f / D3DX_PI) / 8.0f * dir->y * (3.0f * dirxx - diryy);
//     out[10] = sqrtf(105.0f / D3DX_PI) / 2.0f * dirxy * dir->z;
//     out[11] = -sqrtf(42.0f / D3DX_PI) / 8.0f * dir->y * (-1.0f + 5.0f * dirzz);
//     out[12] = sqrtf(7.0f / D3DX_PI) / 4.0f * dir->z * (5.0f * dirzz - 3.0f);
//     out[13] = sqrtf(42.0f / D3DX_PI) / 8.0f * dir->x * (1.0f - 5.0f * dirzz);
//     out[14] = sqrtf(105.0f / D3DX_PI) / 4.0f * dir->z * (dirxx - diryy);
//     out[15] = -sqrtf(70.0f / D3DX_PI) / 8.0f * dir->x * (dirxx - 3.0f * diryy);
//     if (order == 4)
//         return out;
//
//     out[16] = 0.75f * sqrtf(35.0f / D3DX_PI) * dirxy * (dirxx - diryy);
//     out[17] = 3.0f * dir->z * out[9];
//     out[18] = 0.75f * sqrtf(5.0f / D3DX_PI) * dirxy * (7.0f * dirzz - 1.0f);
//     out[19] = 0.375f * sqrtf(10.0f / D3DX_PI) * diryz * (3.0f - 7.0f * dirzz);
//     out[20] = 3.0f / (16.0f * sqrtf(D3DX_PI)) * (35.0f * dirzzzz - 30.f * dirzz + 3.0f);
//     out[21] = 0.375f * sqrtf(10.0f / D3DX_PI) * dirxz * (3.0f - 7.0f * dirzz);
//     out[22] = 0.375f * sqrtf(5.0f / D3DX_PI) * (dirxx - diryy) * (7.0f * dirzz - 1.0f);
//     out[23] = 3.0f * dir->z * out[15];
//     out[24] = 3.0f / 16.0f * sqrtf(35.0f / D3DX_PI) * (dirxxxx - 6.0f * dirxyxy + diryyyy);
//     if (order == 5)
//         return out;
//
//     out[25] = -3.0f/ 32.0f * sqrtf(154.0f / D3DX_PI) * dir->y * (5.0f * dirxxxx - 10.0f * dirxyxy + diryyyy);
//     out[26] = 0.75f * sqrtf(385.0f / D3DX_PI) * dirxy * dir->z * (dirxx - diryy);
//     out[27] = sqrtf(770.0f / D3DX_PI) / 32.0f * dir->y * (3.0f * dirxx - diryy) * (1.0f - 9.0f * dirzz);
//     out[28] = sqrtf(1155.0f / D3DX_PI) / 4.0f * dirxy * dir->z * (3.0f * dirzz - 1.0f);
//     out[29] = sqrtf(165.0f / D3DX_PI) / 16.0f * dir->y * (14.0f * dirzz - 21.0f * dirzzzz - 1.0f);
//     out[30] = sqrtf(11.0f / D3DX_PI) / 16.0f * dir->z * (63.0f * dirzzzz - 70.0f * dirzz + 15.0f);
//     out[31] = sqrtf(165.0f / D3DX_PI) / 16.0f * dir->x * (14.0f * dirzz - 21.0f * dirzzzz - 1.0f);
//     out[32] = sqrtf(1155.0f / D3DX_PI) / 8.0f * dir->z * (dirxx - diryy) * (3.0f * dirzz - 1.0f);
//     out[33] = sqrtf(770.0f / D3DX_PI) / 32.0f * dir->x * (dirxx - 3.0f * diryy) * (1.0f - 9.0f * dirzz);
//     out[34] = 3.0f / 16.0f * sqrtf(385.0f / D3DX_PI) * dir->z * (dirxxxx - 6.0f * dirxyxy + diryyyy);
//     out[35] = -3.0f/ 32.0f * sqrtf(154.0f / D3DX_PI) * dir->x * (dirxxxx - 10.0f * dirxyxy + 5.0f * diryyyy);
//
//     return out;
// }
//
// HRESULT WINAPI D3DXSHEvalDirectionalLight(UINT order, const D3DXVECTOR3 *dir, FLOAT Rintensity, FLOAT Gintensity, FLOAT Bintensity, FLOAT *Rout, FLOAT *Gout, FLOAT *Bout)
// {
//     FLOAT s, temp;
//     UINT j;
//
//     TRACE("Order %u, Vector %p, Red %f, Green %f, Blue %f, Rout %p, Gout %p, Bout %p\n", order, dir, Rintensity, Gintensity, Bintensity, Rout, Gout, Bout);
//
//     s = 0.75f;
//     if ( order > 2 )
//         s += 5.0f / 16.0f;
//     if ( order > 4 )
//         s -= 3.0f / 32.0f;
//     s /= D3DX_PI;
//
//     D3DXSHEvalDirection(Rout, order, dir);
//     for (j = 0; j < order * order; j++)
//     {
//         temp = Rout[j] / s;
//
//         Rout[j] = Rintensity * temp;
//         if ( Gout )
//             Gout[j] = Gintensity * temp;
//         if ( Bout )
//             Bout[j] = Bintensity * temp;
//     }
//
//     return D3D_OK;
// }
//
// HRESULT WINAPI D3DXSHEvalHemisphereLight(UINT order, const D3DXVECTOR3 *dir, D3DXCOLOR top, D3DXCOLOR bottom,
//     FLOAT *rout, FLOAT *gout, FLOAT *bout)
// {
//     FLOAT a[2], temp[4];
//     UINT i, j;
//
//     TRACE("order %u, dir %p, rout %p, gout %p, bout %p\n", order, dir, rout, gout, bout);
//
//     D3DXSHEvalDirection(temp, 2, dir);
//
//     a[0] = (top.r + bottom.r) * 3.0f * D3DX_PI;
//     a[1] = (top.r - bottom.r) * D3DX_PI;
//     for (i = 0; i < order; i++)
//         for (j = 0; j < 2 * i + 1; j++)
//             if (i < 2)
//                 rout[i * i + j] = temp[i * i + j] * a[i];
//             else
//                 rout[i * i + j] = 0.0f;
//
//     if (gout)
//     {
//         a[0] = (top.g + bottom.g) * 3.0f * D3DX_PI;
//         a[1] = (top.g - bottom.g) * D3DX_PI;
//         for (i = 0; i < order; i++)
//             for (j = 0; j < 2 * i + 1; j++)
//                 if (i < 2)
//                     gout[i * i + j] = temp[i * i + j] * a[i];
//                 else
//                     gout[i * i + j] = 0.0f;
//     }
//
//     if (bout)
//     {
//         a[0] = (top.b + bottom.b) * 3.0f * D3DX_PI;
//         a[1] = (top.b - bottom.b) * D3DX_PI;
//         for (i = 0; i < order; i++)
//             for (j = 0; j < 2 * i + 1; j++)
//                 if (i < 2)
//                     bout[i * i + j] = temp[i * i + j] * a[i];
//                 else
//                     bout[i * i + j] = 0.0f;
//     }
//
//     return D3D_OK;
// }
//
// HRESULT WINAPI D3DXSHEvalSphericalLight(UINT order, const D3DXVECTOR3 *dir, FLOAT radius,
//     FLOAT Rintensity, FLOAT Gintensity, FLOAT Bintensity, FLOAT *rout, FLOAT *gout, FLOAT *bout)
// {
//     D3DXVECTOR3 normal;
//     FLOAT cap[6], clamped_angle, dist, temp;
//     UINT i, index, j;
//
//     TRACE("order %u, dir %p, radius %f, red %f, green %f, blue %f, rout %p, gout %p, bout %p\n",
//         order, dir, radius, Rintensity, Gintensity, Bintensity, rout, gout, bout);
//
//     if (order > D3DXSH_MAXORDER)
//     {
//         WARN("Order clamped at D3DXSH_MAXORDER\n");
//         order = D3DXSH_MAXORDER;
//     }
//
//     if (radius < 0.0f)
//         radius = -radius;
//
//     dist = D3DXVec3Length(dir);
//     clamped_angle = (dist <= radius) ? D3DX_PI / 2.0f : asinf(radius / dist);
//
//     weightedcapintegrale(cap, order, clamped_angle);
//     D3DXVec3Normalize(&normal, dir);
//     D3DXSHEvalDirection(rout, order, &normal);
//
//     for (i = 0; i < order; i++)
//         for (j = 0; j < 2 * i + 1; j++)
//         {
//             index = i * i + j;
//             temp = rout[index] * cap[i];
//
//             rout[index] = temp * Rintensity;
//             if (gout)
//                 gout[index] = temp * Gintensity;
//             if (bout)
//                 bout[index] = temp * Bintensity;
//         }
//
//     return D3D_OK;
// }
//
// FLOAT *  D3DXSHMultiply2(FLOAT *out, const FLOAT *a, const FLOAT *b)
// {
//     FLOAT ta, tb;
//
//     TRACE("out %p, a %p, b %p\n", out, a, b);
//
//     ta = 0.28209479f * a[0];
//     tb = 0.28209479f * b[0];
//
//     out[0] = 0.28209479f * D3DXSHDot(2, a, b);
//     out[1] = ta * b[1] + tb * a[1];
//     out[2] = ta * b[2] + tb * a[2];
//     out[3] = ta * b[3] + tb * a[3];
//
//     return out;
// }
//
// FLOAT *  D3DXSHMultiply3(FLOAT *out, const FLOAT *a, const FLOAT *b)
// {
//     FLOAT t, ta, tb;
//
//     TRACE("out %p, a %p, b %p\n", out, a, b);
//
//     out[0] = 0.28209479f * a[0] * b[0];
//
//     ta = 0.28209479f * a[0] - 0.12615663f * a[6] - 0.21850969f * a[8];
//     tb = 0.28209479f * b[0] - 0.12615663f * b[6] - 0.21850969f * b[8];
//     out[1] = ta * b[1] + tb * a[1];
//     t = a[1] * b[1];
//     out[0] += 0.28209479f * t;
//     out[6] = -0.12615663f * t;
//     out[8] = -0.21850969f * t;
//
//     ta = 0.21850969f * a[5];
//     tb = 0.21850969f * b[5];
//     out[1] += ta * b[2] + tb * a[2];
//     out[2] = ta * b[1] + tb * a[1];
//     t = a[1] * b[2] +a[2] * b[1];
//     out[5] = 0.21850969f * t;
//
//     ta = 0.21850969f * a[4];
//     tb = 0.21850969f * b[4];
//     out[1] += ta * b[3] + tb * a[3];
//     out[3]  = ta * b[1] + tb * a[1];
//     t = a[1] * b[3] + a[3] * b[1];
//     out[4] = 0.21850969f * t;
//
//     ta = 0.28209480f * a[0] + 0.25231326f * a[6];
//     tb = 0.28209480f * b[0] + 0.25231326f * b[6];
//     out[2] += ta * b[2] + tb * a[2];
//     t = a[2] * b[2];
//     out[0] += 0.28209480f * t;
//     out[6] += 0.25231326f * t;
//
//     ta = 0.21850969f * a[7];
//     tb = 0.21850969f * b[7];
//     out[2] += ta * b[3] + tb * a[3];
//     out[3] += ta * b[2] + tb * a[2];
//     t = a[2] * b[3] + a[3] * b[2];
//     out[7] = 0.21850969f * t;
//
//     ta = 0.28209479f * a[0] - 0.12615663f * a[6] + 0.21850969f * a[8];
//     tb = 0.28209479f * b[0] - 0.12615663f * b[6] + 0.21850969f * b[8];
//     out[3] += ta * b[3] + tb * a[3];
//     t = a[3] * b[3];
//     out[0] += 0.28209479f * t;
//     out[6] -= 0.12615663f * t;
//     out[8] += 0.21850969f * t;
//
//     ta = 0.28209479f * a[0] - 0.18022375f * a[6];
//     tb = 0.28209479f * b[0] - 0.18022375f * b[6];
//     out[4] += ta * b[4] + tb * a[4];
//     t = a[4] * b[4];
//     out[0] += 0.28209479f * t;
//     out[6] -= 0.18022375f * t;
//
//     ta = 0.15607835f * a[7];
//     tb = 0.15607835f * b[7];
//     out[4] += ta * b[5] + tb * a[5];
//     out[5] += ta * b[4] + tb * a[4];
//     t = a[4] * b[5] + a[5] * b[4];
//     out[7] += 0.15607835f * t;
//
//     ta = 0.28209479f * a[0] + 0.09011188f * a[6] - 0.15607835f * a[8];
//     tb = 0.28209479f * b[0] + 0.09011188f * b[6] - 0.15607835f * b[8];
//     out[5] += ta * b[5] + tb * a[5];
//     t = a[5] * b[5];
//     out[0] += 0.28209479f * t;
//     out[6] += 0.09011188f * t;
//     out[8] -= 0.15607835f * t;
//
//     ta = 0.28209480f * a[0];
//     tb = 0.28209480f * b[0];
//     out[6] += ta * b[6] + tb * a[6];
//     t = a[6] * b[6];
//     out[0] += 0.28209480f * t;
//     out[6] += 0.18022376f * t;
//
//     ta = 0.28209479f * a[0] + 0.09011188f * a[6] + 0.15607835f * a[8];
//     tb = 0.28209479f * b[0] + 0.09011188f * b[6] + 0.15607835f * b[8];
//     out[7] += ta * b[7] + tb * a[7];
//     t = a[7] * b[7];
//     out[0] += 0.28209479f * t;
//     out[6] += 0.09011188f * t;
//     out[8] += 0.15607835f * t;
//
//     ta = 0.28209479f * a[0] - 0.18022375f * a[6];
//     tb = 0.28209479f * b[0] - 0.18022375f * b[6];
//     out[8] += ta * b[8] + tb * a[8];
//     t = a[8] * b[8];
//     out[0] += 0.28209479f * t;
//     out[6] -= 0.18022375f * t;
//
//     return out;
// }
//
// FLOAT *  D3DXSHMultiply4(FLOAT *out, const FLOAT *a, const FLOAT *b)
// {
//     FLOAT ta, tb, t;
//
//     TRACE("out %p, a %p, b %p\n", out, a, b);
//
//     out[0] = 0.28209479f * a[0] * b[0];
//
//     ta = 0.28209479f * a[0] - 0.12615663f * a[6] - 0.21850969f * a[8];
//     tb = 0.28209479f * b[0] - 0.12615663f * b[6] - 0.21850969f * b[8];
//     out[1] = ta * b[1] + tb * a[1];
//     t = a[1] * b[1];
//     out[0] += 0.28209479f * t;
//     out[6] = -0.12615663f * t;
//     out[8] = -0.21850969f * t;
//
//     ta = 0.21850969f * a[3] - 0.05839917f * a[13] - 0.22617901f * a[15];
//     tb = 0.21850969f * b[3] - 0.05839917f * b[13] - 0.22617901f * b[15];
//     out[1] += ta * b[4] + tb * a[4];
//     out[4] = ta * b[1] + tb * a[1];
//     t = a[1] * b[4] + a[4] * b[1];
//     out[3] = 0.21850969f * t;
//     out[13] = -0.05839917f * t;
//     out[15] = -0.22617901f * t;
//
//     ta = 0.21850969f * a[2] - 0.14304817f * a[12] - 0.18467439f * a[14];
//     tb = 0.21850969f * b[2] - 0.14304817f * b[12] - 0.18467439f * b[14];
//     out[1] += ta * b[5] + tb * a[5];
//     out[5] = ta * b[1] + tb * a[1];
//     t = a[1] * b[5] + a[5] * b[1];
//     out[2] = 0.21850969f * t;
//     out[12] = -0.14304817f * t;
//     out[14] = -0.18467439f * t;
//
//     ta = 0.20230066f * a[11];
//     tb = 0.20230066f * b[11];
//     out[1] += ta * b[6] + tb * a[6];
//     out[6] += ta * b[1] + tb * a[1];
//     t = a[1] * b[6] + a[6] * b[1];
//     out[11] = 0.20230066f * t;
//
//     ta = 0.22617901f * a[9] + 0.05839917f * a[11];
//     tb = 0.22617901f * b[9] + 0.05839917f * b[11];
//     out[1] += ta * b[8] + tb * a[8];
//     out[8] += ta * b[1] + tb * a[1];
//     t = a[1] * b[8] + a[8] * b[1];
//     out[9] = 0.22617901f * t;
//     out[11] += 0.05839917f * t;
//
//     ta = 0.28209480f * a[0] + 0.25231326f * a[6];
//     tb = 0.28209480f * b[0] + 0.25231326f * b[6];
//     out[2] += ta * b[2] + tb * a[2];
//     t = a[2] * b[2];
//     out[0] += 0.28209480f * t;
//     out[6] += 0.25231326f * t;
//
//     ta = 0.24776671f * a[12];
//     tb = 0.24776671f * b[12];
//     out[2] += ta * b[6] + tb * a[6];
//     out[6] += ta * b[2] + tb * a[2];
//     t = a[2] * b[6] + a[6] * b[2];
//     out[12] += 0.24776671f * t;
//
//     ta = 0.28209480f * a[0] - 0.12615663f * a[6] + 0.21850969f * a[8];
//     tb = 0.28209480f * b[0] - 0.12615663f * b[6] + 0.21850969f * b[8];
//     out[3] += ta * b[3] + tb * a[3];
//     t = a[3] * b[3];
//     out[0] += 0.28209480f * t;
//     out[6] -= 0.12615663f * t;
//     out[8] += 0.21850969f * t;
//
//     ta = 0.20230066f * a[13];
//     tb = 0.20230066f * b[13];
//     out[3] += ta * b[6] + tb * a[6];
//     out[6] += ta * b[3] + tb * a[3];
//     t = a[3] * b[6] + a[6] * b[3];
//     out[13] += 0.20230066f * t;
//
//     ta = 0.21850969f * a[2] - 0.14304817f * a[12] + 0.18467439f * a[14];
//     tb = 0.21850969f * b[2] - 0.14304817f * b[12] + 0.18467439f * b[14];
//     out[3] += ta * b[7] + tb * a[7];
//     out[7] = ta * b[3] + tb * a[3];
//     t = a[3] * b[7] + a[7] * b[3];
//     out[2] += 0.21850969f * t;
//     out[12] -= 0.14304817f * t;
//     out[14] += 0.18467439f * t;
//
//     ta = -0.05839917f * a[13] + 0.22617901f * a[15];
//     tb = -0.05839917f * b[13] + 0.22617901f * b[15];
//     out[3] += ta * b[8] + tb * a[8];
//     out[8] += ta * b[3] + tb * a[3];
//     t = a[3] * b[8] + a[8] * b[3];
//     out[13] -= 0.05839917f * t;
//     out[15] += 0.22617901f * t;
//
//     ta = 0.28209479f * a[0] - 0.18022375f * a[6];
//     tb = 0.28209479f * b[0] - 0.18022375f * b[6];
//     out[4] += ta * b[4] + tb * a[4];
//     t = a[4] * b[4];
//     out[0] += 0.28209479f * t;
//     out[6] -= 0.18022375f * t;
//
//     ta = 0.15607835f * a[7];
//     tb = 0.15607835f * b[7];
//     out[4] += ta * b[5] + tb * a[5];
//     out[5] += ta * b[4] + tb * a[4];
//     t = a[4] * b[5] + a[5] * b[4];
//     out[7] += 0.15607835f * t;
//
//     ta = 0.22617901f * a[3] - 0.09403160f * a[13];
//     tb = 0.22617901f * b[3] - 0.09403160f * b[13];
//     out[4] += ta * b[9] + tb * a[9];
//     out[9] += ta * b[4] + tb * a[4];
//     t = a[4] * b[9] + a[9] * b[4];
//     out[3] += 0.22617901f * t;
//     out[13] -= 0.09403160f * t;
//
//     ta = 0.18467439f * a[2] - 0.18806319f * a[12];
//     tb = 0.18467439f * b[2] - 0.18806319f * b[12];
//     out[4] += ta * b[10] + tb * a [10];
//     out[10] = ta * b[4] + tb * a[4];
//     t = a[4] * b[10] + a[10] * b[4];
//     out[2] += 0.18467439f * t;
//     out[12] -= 0.18806319f * t;
//
//     ta = -0.05839917f * a[3] + 0.14567312f * a[13] + 0.09403160f * a[15];
//     tb = -0.05839917f * b[3] + 0.14567312f * b[13] + 0.09403160f * b[15];
//     out[4] += ta * b[11] + tb * a[11];
//     out[11] += ta * b[4] + tb * a[4];
//     t = a[4] * b[11] + a[11] * b[4];
//     out[3] -= 0.05839917f * t;
//     out[13] += 0.14567312f * t;
//     out[15] += 0.09403160f * t;
//
//     ta = 0.28209479f * a[0] + 0.09011186f * a[6] - 0.15607835f * a[8];
//     tb = 0.28209479f * b[0] + 0.09011186f * b[6] - 0.15607835f * b[8];
//     out[5] += ta * b[5] + tb * a[5];
//     t = a[5] * b[5];
//     out[0] += 0.28209479f * t;
//     out[6] += 0.09011186f * t;
//     out[8] -= 0.15607835f * t;
//
//     ta = 0.14867701f * a[14];
//     tb = 0.14867701f * b[14];
//     out[5] += ta * b[9] + tb * a[9];
//     out[9] += ta * b[5] + tb * a[5];
//     t = a[5] * b[9] + a[9] * b[5];
//     out[14] += 0.14867701f * t;
//
//     ta = 0.18467439f * a[3] + 0.11516472f * a[13] - 0.14867701f * a[15];
//     tb = 0.18467439f * b[3] + 0.11516472f * b[13] - 0.14867701f * b[15];
//     out[5] += ta * b[10] + tb * a[10];
//     out[10] += ta * b[5] + tb * a[5];
//     t = a[5] * b[10] + a[10] * b[5];
//     out[3] += 0.18467439f * t;
//     out[13] += 0.11516472f * t;
//     out[15] -= 0.14867701f * t;
//
//     ta = 0.23359668f * a[2] + 0.05947080f * a[12] - 0.11516472f * a[14];
//     tb = 0.23359668f * b[2] + 0.05947080f * b[12] - 0.11516472f * b[14];
//     out[5] += ta * b[11] + tb * a[11];
//     out[11] += ta * b[5] + tb * a[5];
//     t = a[5] * b[11] + a[11] * b[5];
//     out[2] += 0.23359668f * t;
//     out[12] += 0.05947080f * t;
//     out[14] -= 0.11516472f * t;
//
//     ta = 0.28209479f * a[0];
//     tb = 0.28209479f * b[0];
//     out[6] += ta * b[6] + tb * a[6];
//     t = a[6] * b[6];
//     out[0] += 0.28209479f * t;
//     out[6] += 0.18022376f * t;
//
//     ta = 0.09011186f * a[6] + 0.28209479f * a[0] + 0.15607835f * a[8];
//     tb = 0.09011186f * b[6] + 0.28209479f * b[0] + 0.15607835f * b[8];
//     out[7] += ta * b[7] + tb * a[7];
//     t = a[7] * b[7];
//     out[6] += 0.09011186f * t;
//     out[0] += 0.28209479f * t;
//     out[8] += 0.15607835f * t;
//
//     ta = 0.14867701f * a[9] + 0.18467439f * a[1] + 0.11516472f * a[11];
//     tb = 0.14867701f * b[9] + 0.18467439f * b[1] + 0.11516472f * b[11];
//     out[7] += ta * b[10] + tb * a[10];
//     out[10] += ta * b[7] + tb * a[7];
//     t = a[7] * b[10] + a[10] * b[7];
//     out[9] += 0.14867701f * t;
//     out[1] += 0.18467439f * t;
//     out[11] += 0.11516472f * t;
//
//     ta = 0.05947080f * a[12] + 0.23359668f * a[2] + 0.11516472f * a[14];
//     tb = 0.05947080f * b[12] + 0.23359668f * b[2] + 0.11516472f * b[14];
//     out[7] += ta * b[13] + tb * a[13];
//     out[13] += ta * b[7]+ tb * a[7];
//     t = a[7] * b[13] + a[13] * b[7];
//     out[12] += 0.05947080f * t;
//     out[2] += 0.23359668f * t;
//     out[14] += 0.11516472f * t;
//
//     ta = 0.14867701f * a[15];
//     tb = 0.14867701f * b[15];
//     out[7] += ta * b[14] + tb * a[14];
//     out[14] += ta * b[7] + tb * a[7];
//     t = a[7] * b[14] + a[14] * b[7];
//     out[15] += 0.14867701f * t;
//
//     ta = 0.28209479f * a[0] - 0.18022375f * a[6];
//     tb = 0.28209479f * b[0] - 0.18022375f * b[6];
//     out[8] += ta * b[8] + tb * a[8];
//     t = a[8] * b[8];
//     out[0] += 0.28209479f * t;
//     out[6] -= 0.18022375f * t;
//
//     ta = -0.09403160f * a[11];
//     tb = -0.09403160f * b[11];
//     out[8] += ta * b[9] + tb * a[9];
//     out[9] += ta * b[8] + tb * a[8];
//     t = a[8] * b[9] + a[9] * b[8];
//     out[11] -= 0.09403160f * t;
//
//     ta = -0.09403160f * a[15];
//     tb = -0.09403160f * b[15];
//     out[8] += ta * b[13] + tb * a[13];
//     out[13] += ta * b[8] + tb * a[8];
//     t = a[8] * b[13] + a[13] * b[8];
//     out[15] -= 0.09403160f * t;
//
//     ta = 0.18467439f * a[2] - 0.18806319f * a[12];
//     tb = 0.18467439f * b[2] - 0.18806319f * b[12];
//     out[8] += ta * b[14] + tb * a[14];
//     out[14] += ta * b[8] + tb * a[8];
//     t = a[8] * b[14] + a[14] * b[8];
//     out[2] += 0.18467439f * t;
//     out[12] -= 0.18806319f * t;
//
//     ta = -0.21026104f * a[6] + 0.28209479f * a[0];
//     tb = -0.21026104f * b[6] + 0.28209479f * b[0];
//     out[9] += ta * b[9] + tb * a[9];
//     t = a[9] * b[9];
//     out[6] -= 0.21026104f * t;
//     out[0] += 0.28209479f * t;
//
//     ta = 0.28209479f * a[0];
//     tb = 0.28209479f * b[0];
//     out[10] += ta * b[10] + tb * a[10];
//     t = a[10] * b[10];
//     out[0] += 0.28209479f * t;
//
//     ta = 0.28209479f * a[0] + 0.12615663f * a[6] - 0.14567312f * a[8];
//     tb = 0.28209479f * b[0] + 0.12615663f * b[6] - 0.14567312f * b[8];
//     out[11] += ta * b[11] + tb * a[11];
//     t = a[11] * b[11];
//     out[0] += 0.28209479f * t;
//     out[6] += 0.12615663f * t;
//     out[8] -= 0.14567312f * t;
//
//     ta = 0.28209479f * a[0] + 0.16820885f * a[6];
//     tb = 0.28209479f * b[0] + 0.16820885f * b[6];
//     out[12] += ta * b[12] + tb * a[12];
//     t = a[12] * b[12];
//     out[0] += 0.28209479f * t;
//     out[6] += 0.16820885f * t;
//
//     ta =0.28209479f * a[0] + 0.14567312f * a[8] + 0.12615663f * a[6];
//     tb =0.28209479f * b[0] + 0.14567312f * b[8] + 0.12615663f * b[6];
//     out[13] += ta * b[13] + tb * a[13];
//     t = a[13] * b[13];
//     out[0] += 0.28209479f * t;
//     out[8] += 0.14567312f * t;
//     out[6] += 0.12615663f * t;
//
//     ta = 0.28209479f * a[0];
//     tb = 0.28209479f * b[0];
//     out[14] += ta * b[14] + tb * a[14];
//     t = a[14] * b[14];
//     out[0] += 0.28209479f * t;
//
//     ta = 0.28209479f * a[0] - 0.21026104f * a[6];
//     tb = 0.28209479f * b[0] - 0.21026104f * b[6];
//     out[15] += ta * b[15] + tb * a[15];
//     t = a[15] * b[15];
//     out[0] += 0.28209479f * t;
//     out[6] -= 0.21026104f * t;
//
//     return out;
// }
//
// static void rotate_X(FLOAT *out, UINT order, FLOAT a, FLOAT *in)
// {
//     out[0] = in[0];
//
//     out[1] = a * in[2];
//     out[2] = -a * in[1];
//     out[3] = in[3];
//
//     out[4] = a * in[7];
//     out[5] = -in[5];
//     out[6] = -0.5f * in[6] - 0.8660253882f * in[8];
//     out[7] = -a * in[4];
//     out[8] = -0.8660253882f * in[6] + 0.5f * in[8];
//     out[9] = -a * 0.7905694842f * in[12] + a * 0.6123724580f * in[14];
//
//     out[10] = -in[10];
//     out[11] = -a * 0.6123724580f * in[12] - a * 0.7905694842f * in[14];
//     out[12] = a * 0.7905694842f * in[9] + a * 0.6123724580f * in[11];
//     out[13] = -0.25f * in[13] - 0.9682458639f * in[15];
//     out[14] = -a * 0.6123724580f * in[9] + a * 0.7905694842f * in[11];
//     out[15] = -0.9682458639f * in[13] + 0.25f * in[15];
//     if (order == 4)
//         return;
//
//     out[16] = -a * 0.9354143739f * in[21] + a * 0.3535533845f * in[23];
//     out[17] = -0.75f * in[17] + 0.6614378095f * in[19];
//     out[18] = -a * 0.3535533845f * in[21] - a * 0.9354143739f * in[23];
//     out[19] = 0.6614378095f * in[17] + 0.75f * in[19];
//     out[20] = 0.375f * in[20] + 0.5590170026f * in[22] + 0.7395099998f * in[24];
//     out[21] = a * 0.9354143739f * in[16] + a * 0.3535533845f * in[18];
//     out[22] = 0.5590170026f * in[20] + 0.5f * in[22] - 0.6614378691f * in[24];
//     out[23] = -a * 0.3535533845f * in[16] + a * 0.9354143739f * in[18];
//     out[24] = 0.7395099998f * in[20] - 0.6614378691f * in[22] + 0.125f * in[24];
//     if (order == 5)
//         return;
//
//     out[25] = a * 0.7015607357f * in[30] - a * 0.6846531630f * in[32] + a * 0.1976423711f * in[34];
//     out[26] = -0.5f * in[26] + 0.8660253882f * in[28];
//     out[27] = a * 0.5229125023f * in[30] + a * 0.3061861992f * in[32] - a * 0.7954951525f * in[34];
//     out[28] = 0.8660253882f * in[26] + 0.5f * in[28];
//     out[29] = a * 0.4841229022f * in[30] + a * 0.6614378691f * in[32] + a * 0.5728219748f * in[34];
//     out[30] = -a * 0.7015607357f * in[25] - a * 0.5229125023f * in[27] - a * 0.4841229022f * in[29];
//     out[31] = 0.125f * in[31] + 0.4050463140f * in[33] + 0.9057110548f * in[35];
//     out[32] = a * 0.6846531630f * in[25] - a * 0.3061861992f * in[27] - a * 0.6614378691f * in[29];
//     out[33] = 0.4050463140f * in[31] + 0.8125f * in[33] - 0.4192627370f * in[35];
//     out[34] = -a * 0.1976423711f * in[25] + a * 0.7954951525f * in[27] - a * 0.5728219748f * in[29];
//     out[35] = 0.9057110548f * in[31] - 0.4192627370f * in[33] + 0.0624999329f * in[35];
// }
//
// FLOAT*  D3DXSHRotate(FLOAT *out, UINT order, const D3DXMATRIX *matrix, const FLOAT *in)
// {
//     FLOAT alpha, beta, gamma, sinb, temp[36], temp1[36];
//
//     TRACE("out %p, order %u, matrix %p, in %p\n", out, order, matrix, in);
//
//     out[0] = in[0];
//
//     if ((order > D3DXSH_MAXORDER) || (order < D3DXSH_MINORDER))
//         return out;
//
//     if (order <= 3)
//     {
//         out[1] = matrix->m[1][1] * in[1] - matrix->m[2][1] * in[2] + matrix->m[0][1] * in[3];
//         out[2] = -matrix->m[1][2] * in[1] + matrix->m[2][2] * in[2] - matrix->m[0][2] * in[3];
//         out[3] = matrix->m[1][0] * in[1] - matrix->m[2][0] * in[2] + matrix->m[0][0] * in[3];
//
//         if (order == 3)
//         {
//             float coeff[] =
//             {
//                 matrix->m[1][0] * matrix->m[0][0], matrix->m[1][1] * matrix->m[0][1],
//                 matrix->m[1][1] * matrix->m[2][1], matrix->m[1][0] * matrix->m[2][0],
//                 matrix->m[2][0] * matrix->m[2][0], matrix->m[2][1] * matrix->m[2][1],
//                 matrix->m[0][0] * matrix->m[2][0], matrix->m[0][1] * matrix->m[2][1],
//                 matrix->m[0][1] * matrix->m[0][1], matrix->m[1][0] * matrix->m[1][0],
//                 matrix->m[1][1] * matrix->m[1][1], matrix->m[0][0] * matrix->m[0][0],
//             };
//
//             out[4] = (matrix->m[1][1] * matrix->m[0][0] + matrix->m[0][1] * matrix->m[1][0]) * in[4];
//             out[4] -= (matrix->m[1][0] * matrix->m[2][1] + matrix->m[1][1] * matrix->m[2][0]) * in[5];
//             out[4] += 1.7320508076f * matrix->m[2][0] * matrix->m[2][1] * in[6];
//             out[4] -= (matrix->m[0][1] * matrix->m[2][0] + matrix->m[0][0] * matrix->m[2][1]) * in[7];
//             out[4] += (matrix->m[0][0] * matrix->m[0][1] - matrix->m[1][0] * matrix->m[1][1]) * in[8];
//
//             out[5] = (matrix->m[1][1] * matrix->m[2][2] + matrix->m[1][2] * matrix->m[2][1]) * in[5];
//             out[5] -= (matrix->m[1][1] * matrix->m[0][2] + matrix->m[1][2] * matrix->m[0][1]) * in[4];
//             out[5] -= 1.7320508076f * matrix->m[2][2] * matrix->m[2][1] * in[6];
//             out[5] += (matrix->m[0][2] * matrix->m[2][1] + matrix->m[0][1] * matrix->m[2][2]) * in[7];
//             out[5] -= (matrix->m[0][1] * matrix->m[0][2] - matrix->m[1][1] * matrix->m[1][2]) * in[8];
//
//             out[6] = (matrix->m[2][2] * matrix->m[2][2] - 0.5f * (coeff[4] + coeff[5])) * in[6];
//             out[6] -= (0.5773502692f * (coeff[0] + coeff[1]) - 1.1547005384f * matrix->m[1][2] * matrix->m[0][2]) * in[4];
//             out[6] += (0.5773502692f * (coeff[2] + coeff[3]) - 1.1547005384f * matrix->m[1][2] * matrix->m[2][2]) * in[5];
//             out[6] += (0.5773502692f * (coeff[6] + coeff[7]) - 1.1547005384f * matrix->m[0][2] * matrix->m[2][2]) * in[7];
//             out[6] += (0.2886751347f * (coeff[9] - coeff[8] + coeff[10] - coeff[11]) - 0.5773502692f *
//                   (matrix->m[1][2] * matrix->m[1][2] - matrix->m[0][2] * matrix->m[0][2])) * in[8];
//
//             out[7] = (matrix->m[0][0] * matrix->m[2][2] + matrix->m[0][2] * matrix->m[2][0]) * in[7];
//             out[7] -= (matrix->m[1][0] * matrix->m[0][2] + matrix->m[1][2] * matrix->m[0][0]) * in[4];
//             out[7] += (matrix->m[1][0] * matrix->m[2][2] + matrix->m[1][2] * matrix->m[2][0]) * in[5];
//             out[7] -= 1.7320508076f * matrix->m[2][2] * matrix->m[2][0] * in[6];
//             out[7] -= (matrix->m[0][0] * matrix->m[0][2] - matrix->m[1][0] * matrix->m[1][2]) * in[8];
//
//             out[8] = 0.5f * (coeff[11] - coeff[8] - coeff[9] + coeff[10]) * in[8];
//             out[8] += (coeff[0] - coeff[1]) * in[4];
//             out[8] += (coeff[2] - coeff[3]) * in[5];
//             out[8] += 0.86602540f * (coeff[4] - coeff[5]) * in[6];
//             out[8] += (coeff[7] - coeff[6]) * in[7];
//         }
//
//         return out;
//     }
//
//     if (fabsf(matrix->m[2][2]) != 1.0f)
//     {
//         sinb = sqrtf(1.0f - matrix->m[2][2] * matrix->m[2][2]);
//         alpha = atan2f(matrix->m[2][1] / sinb, matrix->m[2][0] / sinb);
//         beta = atan2f(sinb, matrix->m[2][2]);
//         gamma = atan2f(matrix->m[1][2] / sinb, -matrix->m[0][2] / sinb);
//     }
//     else
//     {
//         alpha = atan2f(matrix->m[0][1], matrix->m[0][0]);
//         beta = 0.0f;
//         gamma = 0.0f;
//     }
//
//     D3DXSHRotateZ(temp, order, gamma, in);
//     rotate_X(temp1, order, 1.0f, temp);
//     D3DXSHRotateZ(temp, order, beta, temp1);
//     rotate_X(temp1, order, -1.0f, temp);
//     D3DXSHRotateZ(out, order, alpha, temp1);
//
//     return out;
// }
//
// FLOAT *  D3DXSHRotateZ(FLOAT *out, UINT order, FLOAT angle, const FLOAT *in)
// {
//     UINT i, sum = 0;
//     FLOAT c[5], s[5];
//
//     TRACE("out %p, order %u, angle %f, in %p\n", out, order, angle, in);
//
//     order = min(max(order, D3DXSH_MINORDER), D3DXSH_MAXORDER);
//
//     out[0] = in[0];
//
//     for (i = 1; i < order; i++)
//     {
//         UINT j;
//
//         c[i - 1] = cosf(i * angle);
//         s[i - 1] = sinf(i * angle);
//         sum += i * 2;
//
//         out[sum - i] = c[i - 1] * in[sum - i];
//         out[sum - i] += s[i - 1] * in[sum + i];
//         for (j = i - 1; j > 0; j--)
//         {
//             out[sum - j] = 0.0f;
//             out[sum - j] = c[j - 1] * in[sum - j];
//             out[sum - j] += s[j - 1] * in[sum + j];
//         }
//
//         if (in == out)
//             out[sum] = 0.0f;
//         else
//             out[sum] = in[sum];
//
//         for (j = 1; j < i; j++)
//         {
//             out[sum + j] = 0.0f;
//             out[sum + j] = -s[j - 1] * in[sum - j];
//             out[sum + j] += c[j - 1] * in[sum + j];
//         }
//         out[sum + i] = -s[i - 1] * in[sum - i];
//         out[sum + i] += c[i - 1] * in[sum + i];
//     }
//
//     return out;
// }
//
// FLOAT*  D3DXSHScale(FLOAT *out, UINT order, const FLOAT *a, const FLOAT scale)
// {
//     UINT i;
//
//     TRACE("out %p, order %u, a %p, scale %f\n", out, order, a, scale);
//
//     for (i = 0; i < order * order; i++)
//         out[i] = a[i] * scale;
//
//     return out;
// }
//
// BOOL WINAPI D3DXIntersectTri(const D3DXVECTOR3 *p0, const D3DXVECTOR3 *p1, const D3DXVECTOR3 *p2,
//         const D3DXVECTOR3 *praypos, const D3DXVECTOR3 *praydir, float *pu, float *pv, float *pdist)
// {
//     D3DXMATRIX m;
//     D3DXVECTOR4 vec;
//
//     TRACE("p0 %p, p1 %p, p2 %p, praypos %p, praydir %p, pu %p, pv %p, pdist %p.\n",
//             p0, p1, p2, praypos, praydir, pu, pv, pdist);
//
//     m.m[0][0] = p1->x - p0->x;
//     m.m[1][0] = p2->x - p0->x;
//     m.m[2][0] = -praydir->x;
//     m.m[3][0] = 0.0f;
//     m.m[0][1] = p1->y - p0->y;
//     m.m[1][1] = p2->y - p0->y;
//     m.m[2][1] = -praydir->y;
//     m.m[3][1] = 0.0f;
//     m.m[0][2] = p1->z - p0->z;
//     m.m[1][2] = p2->z - p0->z;
//     m.m[2][2] = -praydir->z;
//     m.m[3][2] = 0.0f;
//     m.m[0][3] = 0.0f;
//     m.m[1][3] = 0.0f;
//     m.m[2][3] = 0.0f;
//     m.m[3][3] = 1.0f;
//
//     vec.x = praypos->x - p0->x;
//     vec.y = praypos->y - p0->y;
//     vec.z = praypos->z - p0->z;
//     vec.w = 0.0f;
//
//     if ( D3DXMatrixInverse(&m, NULL, &m) )
//     {
//         D3DXVec4Transform(&vec, &vec, &m);
//         if ( (vec.x >= 0.0f) && (vec.y >= 0.0f) && (vec.x + vec.y <= 1.0f) && (vec.z >= 0.0f) )
//         {
//             if (pu) *pu = vec.x;
//             if (pv) *pv = vec.y;
//             if (pdist) *pdist = fabsf( vec.z );
//             return TRUE;
//         }
//     }
//
//     return FALSE;
// }
//
// BOOL WINAPI D3DXSphereBoundProbe(const D3DXVECTOR3 *center, float radius,
//         const D3DXVECTOR3 *ray_position, const D3DXVECTOR3 *ray_direction)
// {
//     D3DXVECTOR3 difference = {0};
//     float a, b, c, d;
//
//     D3DXVec3Subtract(&difference, ray_position, center);
//     c = D3DXVec3LengthSq(&difference) - radius * radius;
//     if (c < 0.0f)
//         return TRUE;
//     a = D3DXVec3LengthSq(ray_direction);
//     b = D3DXVec3Dot(&difference, ray_direction);
//     d = b * b - a * c;
//
//     return d >= 0.0f && (b <= 0.0f || d > b * b);
// }
//
// /* Algorithm taken from the article: An Efficient and Robust Ray-Box Intersection Algorithm
// Amy Williams             University of Utah
// Steve Barrus             University of Utah
// R. Keith Morley          University of Utah
// Peter Shirley            University of Utah
//
// International Conference on Computer Graphics and Interactive Techniques  archive
// ACM SIGGRAPH 2005 Courses
// Los Angeles, California
//
// This algorithm is free of patents or of copyrights, as confirmed by Peter Shirley himself.
//
// Algorithm: Consider the box as the intersection of three slabs. Clip the ray
// against each slab, if there's anything left of the ray after we're
// done we've got an intersection of the ray with the box. */
// BOOL WINAPI D3DXBoxBoundProbe(const D3DXVECTOR3 *pmin, const D3DXVECTOR3 *pmax,
//         const D3DXVECTOR3 *prayposition, const D3DXVECTOR3 *praydirection)
// {
//     FLOAT div, tmin, tmax, tymin, tymax, tzmin, tzmax;
//
//     div = 1.0f / praydirection->x;
//     if ( div >= 0.0f )
//     {
//         tmin = ( pmin->x - prayposition->x ) * div;
//         tmax = ( pmax->x - prayposition->x ) * div;
//     }
//     else
//     {
//         tmin = ( pmax->x - prayposition->x ) * div;
//         tmax = ( pmin->x - prayposition->x ) * div;
//     }
//
//     if ( tmax < 0.0f ) return FALSE;
//
//     div = 1.0f / praydirection->y;
//     if ( div >= 0.0f )
//     {
//         tymin = ( pmin->y - prayposition->y ) * div;
//         tymax = ( pmax->y - prayposition->y ) * div;
//     }
//     else
//     {
//         tymin = ( pmax->y - prayposition->y ) * div;
//         tymax = ( pmin->y - prayposition->y ) * div;
//     }
//
//     if ( ( tymax < 0.0f ) || ( tmin > tymax ) || ( tymin > tmax ) ) return FALSE;
//
//     if ( tymin > tmin ) tmin = tymin;
//     if ( tymax < tmax ) tmax = tymax;
//
//     div = 1.0f / praydirection->z;
//     if ( div >= 0.0f )
//     {
//         tzmin = ( pmin->z - prayposition->z ) * div;
//         tzmax = ( pmax->z - prayposition->z ) * div;
//     }
//     else
//     {
//         tzmin = ( pmax->z - prayposition->z ) * div;
//         tzmax = ( pmin->z - prayposition->z ) * div;
//     }
//
//     if ( (tzmax < 0.0f ) || ( tmin > tzmax ) || ( tzmin > tmax ) ) return FALSE;
//
//     return TRUE;
// }
//
// HRESULT WINAPI D3DXComputeBoundingBox(const D3DXVECTOR3 *pfirstposition,
//         DWORD numvertices, DWORD dwstride, D3DXVECTOR3 *pmin, D3DXVECTOR3 *pmax)
// {
//     D3DXVECTOR3 vec;
//     unsigned int i;
//
//     if( !pfirstposition || !pmin || !pmax ) return D3DERR_INVALIDCALL;
//
//     *pmin = *pfirstposition;
//     *pmax = *pmin;
//
//     for(i=0; i<numvertices; i++)
//     {
//         vec = *( (const D3DXVECTOR3*)((const char*)pfirstposition + dwstride * i) );
//
//         if ( vec.x < pmin->x ) pmin->x = vec.x;
//         if ( vec.x > pmax->x ) pmax->x = vec.x;
//
//         if ( vec.y < pmin->y ) pmin->y = vec.y;
//         if ( vec.y > pmax->y ) pmax->y = vec.y;
//
//         if ( vec.z < pmin->z ) pmin->z = vec.z;
//         if ( vec.z > pmax->z ) pmax->z = vec.z;
//     }
//
//     return D3D_OK;
// }
//
// HRESULT WINAPI D3DXComputeBoundingSphere(const D3DXVECTOR3 *pfirstposition,
//         DWORD numvertices, DWORD dwstride, D3DXVECTOR3 *pcenter, float *pradius)
// {
//     D3DXVECTOR3 temp;
//     FLOAT d;
//     unsigned int i;
//
//     if( !pfirstposition || !pcenter || !pradius ) return D3DERR_INVALIDCALL;
//
//     temp.x = 0.0f;
//     temp.y = 0.0f;
//     temp.z = 0.0f;
//     *pradius = 0.0f;
//
//     for(i=0; i<numvertices; i++)
//         D3DXVec3Add(&temp, &temp, (const D3DXVECTOR3*)((const char*)pfirstposition + dwstride * i));
//
//     D3DXVec3Scale(pcenter, &temp, 1.0f / numvertices);
//
//     for(i=0; i<numvertices; i++)
//     {
//         d = D3DXVec3Length(D3DXVec3Subtract(&temp, (const D3DXVECTOR3*)((const char*)pfirstposition + dwstride * i), pcenter));
//         if ( d > *pradius ) *pradius = d;
//     }
//     return D3D_OK;
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
