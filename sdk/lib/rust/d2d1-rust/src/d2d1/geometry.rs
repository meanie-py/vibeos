use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_19 {
    pub _11: ::core::ffi::c_float,
    pub _12: ::core::ffi::c_float,
    pub _21: ::core::ffi::c_float,
    pub _22: ::core::ffi::c_float,
    pub _31: ::core::ffi::c_float,
    pub _32: ::core::ffi::c_float,
}

#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_18 {
    pub c2rust_unnamed: C2RustUnnamed_20,
    pub c2rust_unnamed_0: C2RustUnnamed_19,
    pub m: [[::core::ffi::c_float; 2]; 3],
}

#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_20 {
    pub m11: ::core::ffi::c_float,
    pub m12: ::core::ffi::c_float,
    pub m21: ::core::ffi::c_float,
    pub m22: ::core::ffi::c_float,
    pub dx: ::core::ffi::c_float,
    pub dy: ::core::ffi::c_float,
}

static mut identity: D2D1_MATRIX_3X2_F = D2D_MATRIX_3X2_F {
    __bindgen_anon_1: D2D_MATRIX_3X2_F__bindgen_ty_1 { __bindgen_anon_1: D2D_MATRIX_3X2_F__bindgen_ty_1__bindgen_ty_1 {
            m11: 1.0f32,
            m12: 0.0f32,
            m21: 0.0f32,
            m22: 1.0f32,
            dx: 0.0f32,
            dy: 0.0f32,
        },
    },
};

pub const D2D_FIGURE_FLAG_CLOSED: u32 = 0x00000001;

pub const D2D_FIGURE_FLAG_HOLLOW: u32 = 0x00000002;

pub const D2D_CDT_EDGE_FLAG_FREED: u32 = 0x80000000;

pub const D2D_FP_EPS: f32 = 1.0f32 / ((1u32 << 24) as f32);

pub const D2D_EDGE_NEXT_ORIGIN: i32 = 0;
pub const D2D_EDGE_NEXT_ROT: i32 = 1;
pub const D2D_EDGE_NEXT_SYM: i32 = 2;
pub const D2D_EDGE_NEXT_TOR: i32 = 3;

pub const D2D_VERTEX_TYPE_NONE: i32 = 0;
pub const D2D_VERTEX_TYPE_LINE: i32 = 1;
pub const D2D_VERTEX_TYPE_BEZIER: i32 = 2;
pub const D2D_VERTEX_TYPE_SPLIT_BEZIER: i32 = 3;
pub const D2D_VERTEX_TYPE_END: i32 = 4;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct d2d_segment_idx {
    pub figure_idx: usize,
    pub vertex_idx: usize,
    pub control_idx: usize,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct d2d_cdt_edge_ref {
    pub idx: usize,
    pub r: i32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct d2d_cdt_edge {
    pub next: [d2d_cdt_edge_ref; 4],
    pub vertex: [usize; 2],
    pub flags: u32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct d2d_cdt {
    pub edges: *mut d2d_cdt_edge,
    pub edges_size: usize,
    pub edge_count: usize,
    pub free_edge: usize,

    pub vertices: *const D2D1_POINT_2F,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct d2d_geometry_intersection {
    pub figure_idx: usize,
    pub vertex_idx: usize,
    pub control_idx: usize,
    pub t: f32,
    pub p: D2D1_POINT_2F,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct d2d_geometry_intersections {
    pub intersections: *mut d2d_geometry_intersection,
    pub intersections_size: usize,
    pub intersection_count: usize,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct d2d_fp_two_vec2 {
    pub x: [f32; 2],
    pub y: [f32; 2],
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct d2d_fp_fin {
    pub now: *mut f32,
    pub other: *mut f32,
    pub length: usize,
}
unsafe extern "C" fn d2d_curve_vertex_set(
    b: *mut d2d_curve_vertex,
    p: *const D2D1_POINT_2F,
    u: f32,
    v: f32,
    sign: f32,
) {
    (*b).position = *p;
    (*b).texcoord.u = u;
    (*b).texcoord.v = v;
    (*b).texcoord.sign = sign;
}

unsafe extern "C" fn d2d_face_set(f: *mut d2d_face, v0: UINT16, v1: UINT16, v2: UINT16) {
    (*f).v[0 as usize] = v0;
    (*f).v[1 as usize] = v1;
    (*f).v[2 as usize] = v2;
}

unsafe extern "C" fn d2d_outline_vertex_set(
    v: *mut d2d_outline_vertex,
    x: f32,
    y: f32,
    prev_x: f32,
    prev_y: f32,
    next_x: f32,
    next_y: f32,
) {
    d2d_point_set(core::ptr::addr_of_mut!((*v).position), x, y);
    d2d_point_set(core::ptr::addr_of_mut!((*v).prev), prev_x, prev_y);
    d2d_point_set(core::ptr::addr_of_mut!((*v).next), next_x, next_y);
}

unsafe extern "C" fn d2d_curve_outline_vertex_set(
    a: *mut d2d_curve_outline_vertex,
    position: *const D2D1_POINT_2F,
    p0: *const D2D1_POINT_2F,
    p1: *const D2D1_POINT_2F,
    p2: *const D2D1_POINT_2F,
    prev_x: f32,
    prev_y: f32,
    next_x: f32,
    next_y: f32,
) {
    (*a).position = *position;
    (*a).p0 = *p0;
    (*a).p1 = *p1;
    (*a).p2 = *p2;
    d2d_point_set(core::ptr::addr_of_mut!((*a).prev), prev_x, prev_y);
    d2d_point_set(core::ptr::addr_of_mut!((*a).next), next_x, next_y);
}

unsafe extern "C" fn d2d_fp_two_sum(out: *mut f32, a: f32, b: f32) {
    let mut a_virt: f32;
    let mut a_round: f32;
    let mut b_virt: f32;
    let mut b_round: f32;

    *out.offset(1 as isize) = a + b;
    b_virt = *out.offset(1 as isize) - a;
    a_virt = *out.offset(1 as isize) - b_virt;
    b_round = b - b_virt;
    a_round = a - a_virt;
    *out.offset(0 as isize) = a_round + b_round;
}

unsafe extern "C" fn d2d_fp_fast_two_sum(out: *mut f32, a: f32, b: f32) {
    let mut b_virt: f32;
    *out.add(1) = a + b;
    b_virt = *out.add(1) - a;
    *out.add(0) = b - b_virt;
}

unsafe extern "C" fn d2d_fp_two_two_sum(out: *mut f32, a: *const f32, b: *const f32) {
    let mut sum: [f32; 2] = [0.0; 2];

    d2d_fp_two_sum(out, *a.add(0), *b.add(0));
    d2d_fp_two_sum(sum.as_mut_ptr(), *a.add(1), *out.add(1));
    d2d_fp_two_sum(out.add(1), sum[0], *b.add(1));
    d2d_fp_two_sum(out.add(2), sum[1], *out.add(2));
}

unsafe extern "C" fn d2d_fp_two_diff_tail(out: *mut f32, a: f32, b: f32, x: f32) {
    let mut a_virt: f32;
    let mut a_round: f32;
    let mut b_virt: f32;
    let mut b_round: f32;

    b_virt = a - x;
    a_virt = x + b_virt;
    b_round = b_virt - b;
    a_round = a - a_virt;
    *out = a_round + b_round;
}

unsafe extern "C" fn d2d_fp_two_two_diff(out: *mut f32, a: *const f32, b: *const f32) {
    let mut sum: [f32; 2] = [0.0f32; 2];
    let mut diff: f32;

    diff = *a.add(0) - *b.add(0);
    d2d_fp_two_diff_tail(out, *a.add(0), *b.add(0), diff);
    d2d_fp_two_sum(sum.as_mut_ptr(), *a.add(1), diff);
    diff = sum[0] - *b.add(1);
    d2d_fp_two_diff_tail(out.add(1), sum[0], *b.add(1), diff);
    d2d_fp_two_sum(out.add(2), sum[1], diff);
}

unsafe extern "C" fn d2d_fp_split(out: *mut f32, a: f32) {
    let mut a_big: f32 = 0.0;
    let mut c: f32 = 0.0;

    c = a * (((1 << (FLT_MANT_DIG / 2)) as f32) + 1.0f32);
    a_big = c - a;
    *out.offset(1 as isize) = c - a_big;
    *out.offset(0 as isize) = a - *out.offset(1 as isize);
}

unsafe extern "C" fn d2d_fp_two_product_presplit(out: *mut f32, a: f32, b: f32, b_split: *const f32) {
    let mut a_split: [f32; 2] = [0.0f32; 2];
    let mut err1: f32;
    let mut err2: f32;
    let mut err3: f32;

    *out.add(1) = a * b;
    d2d_fp_split(core::ptr::addr_of_mut!(a_split) as *mut f32, a);
    err1 = *out.add(1)
        - (a_split[1] * *b_split.add(1));
    err2 = err1 - (a_split[0] * *b_split.add(1));
    err3 = err2 - (a_split[1] * *b_split.add(0));
    *out.add(0) =
        (a_split[0] * *b_split.add(0)) - err3;
}

unsafe extern "C" fn d2d_fp_two_product(out: *mut f32, a: f32, b: f32) {
    let mut b_split: [f32; 2] = [0.0; 2];

    d2d_fp_split(core::ptr::addr_of_mut!(b_split) as *mut f32, b);
    d2d_fp_two_product_presplit(out, a, b, core::ptr::addr_of_mut!(b_split) as *mut f32);
}

unsafe extern "C" fn d2d_fp_square(out: *mut f32, a: f32) {
    let mut a_split: [f32; 2] = [0.0f32; 2];
    let mut err1: f32;
    let mut err2: f32;

    *out.offset(1 as isize) = a * a;
    d2d_fp_split(a_split.as_mut_ptr(), a);
    err1 = *out.offset(1 as isize)
        - (a_split[1 as usize] * a_split[1 as usize]);
    err2 = err1
        - ((a_split[1 as usize] + a_split[1 as usize])
            * a_split[0 as usize]);
    *out.offset(0 as isize) =
        (a_split[0 as usize] * a_split[0 as usize]) - err2;
}

unsafe extern "C" fn d2d_fp_estimate(a: *mut f32, len: usize) -> f32 {
    let mut out: f32 = *a.add(0);
    let mut idx: usize = 1;

    while idx < len {
        let fresh20 = idx;
        idx = idx.wrapping_add(1);
        out += *a.add(fresh20);
    }

    return out;
}

unsafe extern "C" fn d2d_fp_fast_expansion_sum_zeroelim(out: *mut f32, out_len: *mut usize, a: *const f32, a_len: usize, b: *const f32, b_len: usize) {
    let mut sum: [f32; 2] = [0.0f32; 2];
    let mut q: f32 = 0.0;
    let mut a_curr: f32 = 0.0;
    let mut b_curr: f32 = 0.0;
    let mut a_idx: usize = 0;
    let mut b_idx: usize = 0;
    let mut out_idx: usize = 0;

    a_curr = *a.add(0);
    b_curr = *b.add(0);
    b_idx = 0;
    a_idx = b_idx;
    if (b_curr > a_curr) == (b_curr > -a_curr) {
        q = a_curr;
        a_idx += 1;
        a_curr = *a.add(a_idx);
    } else {
        q = b_curr;
        b_idx += 1;
        b_curr = *b.add(b_idx);
    }
    out_idx = 0;
    if a_idx < a_len && b_idx < b_len {
        if (b_curr > a_curr) == (b_curr > -a_curr) {
            d2d_fp_fast_two_sum(core::ptr::addr_of_mut!(sum) as *mut f32, a_curr, q);
            a_idx += 1;
            a_curr = *a.add(a_idx);
        } else {
            d2d_fp_fast_two_sum(core::ptr::addr_of_mut!(sum) as *mut f32, b_curr, q);
            b_idx += 1;
            b_curr = *b.add(b_idx);
        }
        if sum[0] != 0.0f32 {
            *out.add(out_idx) = sum[0];
            out_idx += 1;
        }
        q = sum[1];
        while a_idx < a_len && b_idx < b_len {
            if (b_curr > a_curr) == (b_curr > -a_curr) {
                d2d_fp_two_sum(core::ptr::addr_of_mut!(sum) as *mut f32, q, a_curr);
                a_idx += 1;
                a_curr = *a.add(a_idx);
            } else {
                d2d_fp_two_sum(core::ptr::addr_of_mut!(sum) as *mut f32, q, b_curr);
                b_idx += 1;
                b_curr = *b.add(b_idx);
            }
            if sum[0] != 0.0f32 {
                *out.add(out_idx) = sum[0];
                out_idx += 1;
            }
            q = sum[1];
        }
    }
    while a_idx < a_len {
        d2d_fp_two_sum(core::ptr::addr_of_mut!(sum) as *mut f32, q, a_curr);
        a_idx += 1;
        a_curr = *a.add(a_idx);
        if sum[0] != 0.0f32 {
            *out.add(out_idx) = sum[0];
            out_idx += 1;
        }
        q = sum[1];
    }
    while b_idx < b_len {
        d2d_fp_two_sum(core::ptr::addr_of_mut!(sum) as *mut f32, q, b_curr);
        b_idx += 1;
        b_curr = *b.add(b_idx);
        if sum[0] != 0.0f32 {
            *out.add(out_idx) = sum[0];
            out_idx += 1;
        }
        q = sum[1];
    }
    if q != 0.0f32 || out_idx == 0 {
        *out.add(out_idx) = q;
        out_idx += 1;
    }

    *out_len = out_idx;
}

unsafe extern "C" fn d2d_fp_scale_expansion_zeroelim(out: *mut f32, out_len: *mut usize, a: *const f32, a_len: usize, b: f32) {
    let mut product: [f32; 2] = [0.0f32; 2];
    let mut sum: [f32; 2] = [0.0f32; 2];
    let mut b_split: [f32; 2] = [0.0f32; 2];
    let mut q: [f32; 2] = [0.0f32; 2];
    let mut a_curr: f32 = 0.0f32;
    let mut a_idx: usize = 0;
    let mut out_idx: usize = 0;

    d2d_fp_split(core::ptr::addr_of_mut!(b_split) as *mut f32, b);
    d2d_fp_two_product_presplit(
        core::ptr::addr_of_mut!(q) as *mut f32,
        *a.add(0),
        b,
        core::ptr::addr_of_mut!(b_split) as *mut f32,
    );
    out_idx = 0;
    if q[0] != 0.0f32 {
        let fresh22 = out_idx;
        out_idx = out_idx.wrapping_add(1);
        *out.add(fresh22) = q[0];
    }
    a_idx = 1;
    while a_idx < a_len {
        a_curr = *a.add(a_idx);
        d2d_fp_two_product_presplit(
            core::ptr::addr_of_mut!(product) as *mut f32,
            a_curr,
            b,
            core::ptr::addr_of_mut!(b_split) as *mut f32,
        );
        d2d_fp_two_sum(
            core::ptr::addr_of_mut!(sum) as *mut f32,
            q[1],
            product[0],
        );
        if sum[0] != 0.0f32 {
            let fresh23 = out_idx;
            out_idx = out_idx.wrapping_add(1);
            *out.add(fresh23) = sum[0];
        }
        d2d_fp_fast_two_sum(
            core::ptr::addr_of_mut!(q) as *mut f32,
            product[1],
            sum[1],
        );
        if q[0] != 0.0f32 {
            let fresh24 = out_idx;
            out_idx = out_idx.wrapping_add(1);
            *out.add(fresh24) = q[0];
        }
        a_idx = a_idx.wrapping_add(1);
    }
    if q[1] != 0.0f32 || out_idx == 0 {
        let fresh25 = out_idx;
        out_idx = out_idx.wrapping_add(1);
        *out.add(fresh25) = q[1];
    }

    *out_len = out_idx;
}

unsafe extern "C" fn d2d_point_subtract(out: *mut D2D1_POINT_2F, a: *const D2D1_POINT_2F, b: *const D2D1_POINT_2F) {
    (*out).x = (*a).x - (*b).x;
    (*out).y = (*a).y - (*b).y;
}

unsafe extern "C" fn d2d_point_scale(p: *mut D2D1_POINT_2F, scale: f32) {
    (*p).x *= scale;
    (*p).y *= scale;
}

unsafe extern "C" fn d2d_point_lerp(
    out: *mut D2D1_POINT_2F,
    a: *const D2D1_POINT_2F,
    b: *const D2D1_POINT_2F,
    t: f32,
) {
    (*out).x = (*a).x * (1.0f32 - t) + (*b).x * t;
    (*out).y = (*a).y * (1.0f32 - t) + (*b).y * t;
}

unsafe extern "C" fn d2d_point_calculate_bezier(
    out: *mut D2D1_POINT_2F,
    p0: *const D2D1_POINT_2F,
    p1: *const D2D1_POINT_2F,
    p2: *const D2D1_POINT_2F,
    t: f32,
) {
    let t_c: f32 = 1.0f32 - t;

    (*out).x = t_c * (t_c * (*p0).x + t * (*p1).x) + t * (t_c * (*p1).x + t * (*p2).x);
    (*out).y = t_c * (t_c * (*p0).y + t * (*p1).y) + t * (t_c * (*p1).y + t * (*p2).y);
}

unsafe extern "C" fn d2d_point_length(p: *const D2D1_POINT_2F) -> f32 {
    return sqrtf(d2d_point_dot(p, p));
}

unsafe extern "C" fn d2d_point_normalise(p: *mut D2D1_POINT_2F) {
    let mut l: f32;
    l = d2d_point_length(p);
    if l != 0.0f32 {
        d2d_point_scale(p, 1.0f32 / l);
    }
}

unsafe extern "C" fn d2d_vertex_type_is_bezier(mut t: d2d_vertex_type) -> BOOL {
    return (t as ::core::ffi::c_uint
        == D2D_VERTEX_TYPE_BEZIER as ::core::ffi::c_int as ::core::ffi::c_uint
        || t as ::core::ffi::c_uint
            == D2D_VERTEX_TYPE_SPLIT_BEZIER as ::core::ffi::c_int as ::core::ffi::c_uint)
        as ::core::ffi::c_int;
}

unsafe extern "C" fn d2d_vertex_type_is_split_bezier(t: d2d_vertex_type) -> BOOL {
    return (t as u32 == D2D_VERTEX_TYPE_SPLIT_BEZIER as u32) as BOOL;
}

unsafe extern "C" fn d2d_point_ccw(a: *const D2D1_POINT_2F, b: *const D2D1_POINT_2F, c: *const D2D1_POINT_2F) -> f32 {
    static err_bound_result: f32 = (3.0f32 + 8.0f32 * D2D_FP_EPS) * D2D_FP_EPS;
    static err_bound_a: f32 = (3.0f32 + 16.0f32 * D2D_FP_EPS) * D2D_FP_EPS;
    static err_bound_b: f32 = (2.0f32 + 12.0f32 * D2D_FP_EPS) * D2D_FP_EPS;
    static err_bound_c: f32 = (9.0f32 + 64.0f32 * D2D_FP_EPS) * D2D_FP_EPS * D2D_FP_EPS;
    let mut det_d = [0.0f32; 16];
    let mut det_c2 = [0.0f32; 12];
    let mut det_c1 = [0.0f32; 8];
    let mut det_b = [0.0f32; 4];
    let mut temp4 = [0.0f32; 4];
    let mut temp2a = [0.0f32; 2];
    let mut temp2b = [0.0f32; 2];
    let mut abxacy = [0.0f32; 2];
    let mut abyacx = [0.0f32; 2];
    let mut det_d_len: usize = 0;
    let mut det_c2_len: usize = 0;
    let mut det_c1_len: usize = 0;
    let mut det: f32 = 0.0;
    let mut det_sum: f32 = 0.0;
    let mut err_bound: f32 = 0.0;
    let mut ab: d2d_fp_two_vec2 = d2d_fp_two_vec2 {
        x: [0.0f32; 2],
        y: [0.0f32; 2],
    };
    let mut ac: d2d_fp_two_vec2 = d2d_fp_two_vec2 {
        x: [0.0f32; 2],
        y: [0.0f32; 2],
    };

    ab.x[1] = (*b).x - (*a).x;
    ab.y[1] = (*b).y - (*a).y;
    ac.x[1] = (*c).x - (*a).x;
    ac.y[1] = (*c).y - (*a).y;

    abxacy[1] = ab.x[1] * ac.y[1];
    abyacx[1] = ab.y[1] * ac.x[1];
    det = abxacy[1] - abyacx[1];

    if abxacy[1] > 0.0f32 {
        if abyacx[1] <= 0.0f32 {
            return det;
        }
        det_sum = abxacy[1] + abyacx[1];
    } else if abxacy[1] < 0.0f32 {
        if abyacx[1] >= 0.0f32 {
            return det;
        }
        det_sum = -abxacy[1] - abyacx[1];
    } else {
        return det;
    }

    err_bound = err_bound_a * det_sum;
    if det >= err_bound || -det >= err_bound {
        return det;
    }

    d2d_fp_two_product(
        core::ptr::addr_of_mut!(abxacy) as *mut f32,
        ab.x[1],
        ac.y[1],
    );
    d2d_fp_two_product(
        core::ptr::addr_of_mut!(abyacx) as *mut f32,
        ab.y[1],
        ac.x[1],
    );
    d2d_fp_two_two_diff(
        core::ptr::addr_of_mut!(det_b) as *mut f32,
        core::ptr::addr_of_mut!(abxacy) as *mut f32,
        core::ptr::addr_of_mut!(abyacx) as *mut f32,
    );

    det = d2d_fp_estimate(core::ptr::addr_of_mut!(det_b) as *mut f32, 4);
    err_bound = err_bound_b * det_sum;
    if det >= err_bound || -det >= err_bound {
        return det;
    }

    d2d_fp_two_diff_tail(
        core::ptr::addr_of_mut!(ab.x[0]) as *mut f32,
        (*b).x,
        (*a).x,
        ab.x[1],
    );
    d2d_fp_two_diff_tail(
        core::ptr::addr_of_mut!(ab.y[0]) as *mut f32,
        (*b).y,
        (*a).y,
        ab.y[1],
    );
    d2d_fp_two_diff_tail(
        core::ptr::addr_of_mut!(ac.x[0]) as *mut f32,
        (*c).x,
        (*a).x,
        ac.x[1],
    );
    d2d_fp_two_diff_tail(
        core::ptr::addr_of_mut!(ac.y[0]) as *mut f32,
        (*c).y,
        (*a).y,
        ac.y[1],
    );

    if ab.x[0] == 0.0f32
        && ab.y[0] == 0.0f32
        && ac.x[0] == 0.0f32
        && ac.y[0] == 0.0f32
    {
        return det;
    }

    err_bound = err_bound_c * det_sum + err_bound_result * fabsf(det);
    det += (ab.x[1] * ac.y[0]
        + ac.y[1] * ab.x[0])
        - (ab.y[1] * ac.x[0]
            + ac.x[1] * ab.y[0]);
    if det >= err_bound || -det >= err_bound {
        return det;
    }

    d2d_fp_two_product(
        core::ptr::addr_of_mut!(temp2a) as *mut f32,
        ab.x[0],
        ac.y[1],
    );
    d2d_fp_two_product(
        core::ptr::addr_of_mut!(temp2b) as *mut f32,
        ab.y[0],
        ac.x[1],
    );
    d2d_fp_two_two_diff(
        core::ptr::addr_of_mut!(temp4) as *mut f32,
        core::ptr::addr_of_mut!(temp2a) as *mut f32,
        core::ptr::addr_of_mut!(temp2b) as *mut f32,
    );
    d2d_fp_fast_expansion_sum_zeroelim(
        core::ptr::addr_of_mut!(det_c1) as *mut f32,
        core::ptr::addr_of_mut!(det_c1_len),
        core::ptr::addr_of_mut!(det_b) as *mut f32,
        4,
        core::ptr::addr_of_mut!(temp4) as *mut f32,
        4,
    );

    d2d_fp_two_product(
        core::ptr::addr_of_mut!(temp2a) as *mut f32,
        ab.x[1],
        ac.y[0],
    );
    d2d_fp_two_product(
        core::ptr::addr_of_mut!(temp2b) as *mut f32,
        ab.y[1],
        ac.x[0],
    );
    d2d_fp_two_two_diff(
        core::ptr::addr_of_mut!(temp4) as *mut f32,
        core::ptr::addr_of_mut!(temp2a) as *mut f32,
        core::ptr::addr_of_mut!(temp2b) as *mut f32,
    );
    d2d_fp_fast_expansion_sum_zeroelim(
        core::ptr::addr_of_mut!(det_c2) as *mut f32,
        core::ptr::addr_of_mut!(det_c2_len),
        core::ptr::addr_of_mut!(det_c1) as *mut f32,
        det_c1_len,
        core::ptr::addr_of_mut!(temp4) as *mut f32,
        4,
    );

    d2d_fp_two_product(
        core::ptr::addr_of_mut!(temp2a) as *mut f32,
        ab.x[0],
        ac.y[0],
    );
    d2d_fp_two_product(
        core::ptr::addr_of_mut!(temp2b) as *mut f32,
        ab.y[0],
        ac.x[0],
    );
    d2d_fp_two_two_diff(
        core::ptr::addr_of_mut!(temp4) as *mut f32,
        core::ptr::addr_of_mut!(temp2a) as *mut f32,
        core::ptr::addr_of_mut!(temp2b) as *mut f32,
    );
    d2d_fp_fast_expansion_sum_zeroelim(
        core::ptr::addr_of_mut!(det_d) as *mut f32,
        core::ptr::addr_of_mut!(det_d_len),
        core::ptr::addr_of_mut!(det_c2) as *mut f32,
        det_c2_len,
        core::ptr::addr_of_mut!(temp4) as *mut f32,
        4,
    );

    return det_d[det_d_len.wrapping_sub(1)];
}

unsafe extern "C" fn d2d_point_on_line_segment(
    q: *const D2D1_POINT_2F,
    p0: *const D2D1_POINT_2F,
    p1: *const D2D1_POINT_2F,
    transform: *const D2D1_MATRIX_3X2_F,
    stroke_width: f32,
    tolerance: f32,
) -> BOOL {
    let mut v_n: D2D1_POINT_2F = D2D1_POINT_2F { x: 0.0, y: 0.0 };
    let mut v_p: D2D1_POINT_2F = D2D1_POINT_2F { x: 0.0, y: 0.0 };
    let mut v_q: D2D1_POINT_2F = D2D1_POINT_2F { x: 0.0, y: 0.0 };
    let mut v_r: D2D1_POINT_2F = D2D1_POINT_2F { x: 0.0, y: 0.0 };
    let mut l: f32 = 0.0;

    d2d_point_subtract(&raw mut v_p, p1, p0);
    l = d2d_point_length(&raw mut v_p);
    if l == 0.0f32 {
        return (FALSE) as BOOL;
    }

    l = stroke_width / l;
    d2d_point_set(
        &raw mut v_r,
        (*transform).__bindgen_anon_1.__bindgen_anon_2._31,
        (*transform).__bindgen_anon_1.__bindgen_anon_2._32,
    );
    d2d_point_transform(&raw mut v_n, transform, -v_p.y * l, v_p.x * l);
    d2d_point_subtract(&raw mut v_n, &raw mut v_n, &raw mut v_r);
    d2d_point_transform(&raw mut v_p, transform, v_p.x, v_p.y);
    d2d_point_subtract(&raw mut v_p, &raw mut v_p, &raw mut v_r);

    d2d_point_transform(&raw mut v_q, transform, (*p0).x, (*p0).y);
    d2d_point_subtract(&raw mut v_q, q, &raw mut v_q);
    l = v_p.x * v_n.y - v_p.y * v_n.x;
    v_r.x = v_q.x * v_n.y - v_q.y * v_n.x;
    v_r.y = v_q.x * v_p.y - v_q.y * v_p.x;

    if l < 0.0f32 {
        l *= -1.0f32;
        v_r.x *= -1.0f32;
    }

    if v_r.x < 0.0f32 || v_r.x > l {
        return (FALSE) as BOOL;
    }

    if fabs(v_r.y as f64) < l as f64 {
        return (TRUE) as BOOL;
    }

    if v_r.y > 0.0f32 {
        d2d_point_scale(&raw mut v_n, -1.0f32);
    }
    d2d_point_subtract(&raw mut v_q, &raw mut v_q, &raw mut v_n);

    l = d2d_point_dot(&raw mut v_q, &raw mut v_p);
    if l < 0.0f32 || l > d2d_point_dot(&raw mut v_p, &raw mut v_p) {
        return (FALSE) as BOOL;
    }

    v_n.x = -v_p.y;
    v_n.y = v_p.x;
    d2d_point_normalise(&raw mut v_n);

    return (fabsf(d2d_point_dot(&raw mut v_q, &raw mut v_n)) < tolerance) as BOOL;
}

unsafe extern "C" fn d2d_point_on_bezier_segment(
    q: *const D2D1_POINT_2F,
    p0: *const D2D1_POINT_2F,
    b: *const D2D1_BEZIER_SEGMENT,
    transform: *const D2D1_MATRIX_3X2_F,
    stroke_width: f32,
    tolerance: f32,
) -> BOOL {
    let mut d1: f32 = 0.0;
    let mut d2: f32 = 0.0;
    let mut d3: f32 = 0.0;
    let mut d4: f32 = 0.0;
    let mut d: f32 = 0.0;
    let mut l: f32 = 0.0;
    let mut m: f32 = 0.0;
    let mut w: f32 = 0.0;
    let mut w2: f32 = 0.0;
    let mut t: [D2D1_POINT_2F; 7] = core::mem::zeroed();
    let mut start: D2D1_POINT_2F = core::mem::zeroed();
    let mut end: D2D1_POINT_2F = core::mem::zeroed();
    let mut v_p: D2D1_POINT_2F = core::mem::zeroed();
    let mut b0: D2D1_BEZIER_SEGMENT = core::mem::zeroed();
    let mut b1: D2D1_BEZIER_SEGMENT = core::mem::zeroed();

    m = 1.0f32;
    w = stroke_width * 0.5f32;

    d2d_point_subtract(core::ptr::addr_of_mut!(v_p), core::ptr::addr_of!((*b).point3), p0);
    /* If the endpoints coincide, use the line through the control points as
     * the direction vector. That choice is somewhat arbitrary; other choices
     * with tighter error bounds exist. */
    l = d2d_point_dot(core::ptr::addr_of_mut!(v_p), core::ptr::addr_of_mut!(v_p));
    if l == 0.0f32 {
        d2d_point_subtract(core::ptr::addr_of_mut!(v_p), core::ptr::addr_of!((*b).point2), core::ptr::addr_of!((*b).point1));
        /* If the control points also coincide, the curve is in fact a line. */
        l = d2d_point_dot(core::ptr::addr_of_mut!(v_p), core::ptr::addr_of_mut!(v_p));
        if l == 0.0f32 {
            d2d_point_subtract(core::ptr::addr_of_mut!(v_p), core::ptr::addr_of!((*b).point1), p0);
            end.x = (*p0).x + 0.75f32 * v_p.x;
            end.y = (*p0).y + 0.75f32 * v_p.y;

            return d2d_point_on_line_segment(q, p0, core::ptr::addr_of_mut!(end), transform, w, tolerance);
        }
        m = 0.0f32;
    }
    l = sqrtf(l);
    d2d_point_scale(core::ptr::addr_of_mut!(v_p), 1.0f32 / l);
    m *= l;

    /* Calculate the width w2 of the approximation. */

    end.x = (*p0).x + v_p.x;
    end.y = (*p0).y + v_p.y;
    /* Here, d1 and d2 are the maximum (signed) distance of the control points
     * from the line through the start and end points. */
    d1 = d2d_point_ccw(p0, core::ptr::addr_of_mut!(end), core::ptr::addr_of!((*b).point1));
    d2 = d2d_point_ccw(p0, core::ptr::addr_of_mut!(end), core::ptr::addr_of!((*b).point2));
    /* It can be shown that if the control points of a cubic Bézier curve lie
     * on the same side of the line through the endpoints, the distance of the
     * curve itself to that line will be within 3/4 of the distance of the
     * control points to that line; if the control points lie on opposite
     * sides, that distance will be within 4/9 of the distance of the
     * corresponding control point. We're taking that as a given here. */
    if d1 * d2 > 0.0f32 {
        d1 *= 0.75f32;
        d2 *= 0.75f32;
    } else {
        d1 = (d1 * 4.0f32) / 9.0f32;
        d2 = (d2 * 4.0f32) / 9.0f32;
    }
    w2 = max!(fabsf(d1), fabsf(d2));

    /* Project the control points onto the line through the endpoints of the
     * curve. We will use these to calculate the endpoints of the
     * approximation. */
    d2d_point_subtract(core::ptr::addr_of_mut!(t[1]), core::ptr::addr_of!((*b).point1), p0);
    d1 = d2d_point_dot(core::ptr::addr_of_mut!(v_p), core::ptr::addr_of_mut!(t[1]));
    d2d_point_subtract(core::ptr::addr_of_mut!(t[2]), core::ptr::addr_of!((*b).point2), p0);
    d2 = d2d_point_dot(core::ptr::addr_of_mut!(v_p), core::ptr::addr_of_mut!(t[2]));

    /* Calculate the start point of the approximation. Like further above, the
     * actual curve is somewhat closer to the endpoints than the control
     * points are. */
    d = min!(min!(d1, d2), 0.0);
    if d1 * d2 > 0.0f32 {
        d *= 0.75f32;
    } else {
        d = (d * 4.0f32) / 9.0f32;
    }
    /* Account for the stroke width and tolerance around the endpoints by
     * adjusting the endpoints here. This matters because there are no joins
     * in the original geometry for the places where we subdivide the original
     * curve. We do this here because it's easy; alternatively we could
     * explicitly test for this when subdividing the curve further below. */
    d -= min!(w + tolerance, w2);
    start.x = (*p0).x + d * v_p.x;
    start.y = (*p0).y + d * v_p.y;

    /* Calculate the end point of the approximation. */
    d1 -= m;
    d2 -= m;
    d = max!(max!(d1, d2), 0.0);
    if d1 * d2 > 0.0f32 {
        d = m + d * 0.75f32;
    } else {
        d = m + (d * 4.0f32) / 9.0f32;
    }
    d += min!(w2, w + tolerance);
    end.x = (*p0).x + d * v_p.x;
    end.y = (*p0).y + d * v_p.y;

    /* Calculate the error bounds of the approximation. We do this in
     * transformed space because we need these to be relative to the given
     * tolerance. */

    d2d_point_transform(core::ptr::addr_of_mut!(t[0]), transform, (*p0).x, (*p0).y);
    d2d_point_transform(core::ptr::addr_of_mut!(t[1]), transform, (*b).point1.x, (*b).point1.y);
    d2d_point_transform(core::ptr::addr_of_mut!(t[2]), transform, (*b).point2.x, (*b).point2.y);
    d2d_point_transform(core::ptr::addr_of_mut!(t[3]), transform, (*b).point3.x, (*b).point3.y);
    d2d_point_transform(core::ptr::addr_of_mut!(t[4]), transform, start.x, start.y);
    d2d_point_transform(core::ptr::addr_of_mut!(t[5]), transform, end.x, end.y);

    d2d_point_subtract(
        core::ptr::addr_of_mut!(t[6]),
        core::ptr::addr_of_mut!(t[5]),
        core::ptr::addr_of_mut!(t[4]),
    );
    l = d2d_point_length(core::ptr::addr_of_mut!(t[6]));
    /* Here, d1 and d2 are the maximum (signed) distance of the control points
     * from the line through the start and end points. */
    d1 = d2d_point_ccw(
        core::ptr::addr_of_mut!(t[4]),
        core::ptr::addr_of_mut!(t[5]),
        core::ptr::addr_of_mut!(t[1]),
    ) / l;
    d2 = d2d_point_ccw(
        core::ptr::addr_of_mut!(t[4]),
        core::ptr::addr_of_mut!(t[5]),
        core::ptr::addr_of_mut!(t[2]),
    ) / l;
    if d1 * d2 > 0.0f32 {
        d1 *= 0.75f32;
        d2 *= 0.75f32;
    } else {
        d1 = (d1 * 4.0f32) / 9.0f32;
        d2 = (d2 * 4.0f32) / 9.0f32;
    }
    l = max!(max!(d1, d2), 0.0) - min!(min!(d1, d2), 0.0);

    /* d3 and d4 are the (unsigned) distance of the endpoints of the
     * approximation from the original endpoints. */
    d2d_point_subtract(
        core::ptr::addr_of_mut!(t[6]),
        core::ptr::addr_of_mut!(t[4]),
        core::ptr::addr_of_mut!(t[0]),
    );
    d3 = d2d_point_length(core::ptr::addr_of_mut!(t[6]));
    d2d_point_subtract(
        core::ptr::addr_of_mut!(t[6]),
        core::ptr::addr_of_mut!(t[5]),
        core::ptr::addr_of_mut!(t[3]),
    );
    d4 = d2d_point_length(core::ptr::addr_of_mut!(t[6]));
    l = max!(max!(d3, d4), l);

    /* If the error of the approximation is less than the tolerance, and Q
     * lies on the approximation, the distance of Q to the stroked curve is
     * definitely within the tolerance. */
    if l <= tolerance
        && d2d_point_on_line_segment(
            q,
            core::ptr::addr_of_mut!(start),
            core::ptr::addr_of_mut!(end),
            transform,
            w,
            tolerance - l,
        ) != 0
    {
        return (TRUE) as BOOL;
    }
    /* On the other hand, if the distance of Q to the stroked curve is more
     * than the sum of the tolerance and d, the distance of Q to the stroked
     * curve can't possibly be within the tolerance. */
    if d2d_point_on_line_segment(
        q,
        core::ptr::addr_of_mut!(start),
        core::ptr::addr_of_mut!(end),
        transform,
        w + w2,
        tolerance,
    ) == 0
    {
        return (FALSE) as BOOL;
    }

    /* Subdivide the curve. Note that simply splitting the segment in half
     * here works and is easy, but may not be optimal. We could potentially
     * reduce the number of iterations we need to do by splitting based on
     * curvature or segment length. */
    d2d_point_lerp(
        core::ptr::addr_of_mut!(t[0]),
        core::ptr::addr_of!((*b).point1),
        core::ptr::addr_of!((*b).point2),
        0.5f32,
    );

    b1.point3 = (*b).point3;
    d2d_point_lerp(
        core::ptr::addr_of_mut!(b1.point2),
        core::ptr::addr_of!((*b).point3),
        core::ptr::addr_of!((*b).point2),
        0.5f32,
    );
    d2d_point_lerp(
        core::ptr::addr_of_mut!(b1.point1),
        core::ptr::addr_of_mut!(t[0]),
        core::ptr::addr_of_mut!(b1.point2),
        0.5f32,
    );

    d2d_point_lerp(core::ptr::addr_of_mut!(b0.point1), p0, core::ptr::addr_of!((*b).point1), 0.5f32);
    d2d_point_lerp(
        core::ptr::addr_of_mut!(b0.point2),
        core::ptr::addr_of_mut!(t[0]),
        core::ptr::addr_of_mut!(b0.point1),
        0.5f32,
    );
    d2d_point_lerp(
        core::ptr::addr_of_mut!(b0.point3),
        core::ptr::addr_of_mut!(b0.point2),
        core::ptr::addr_of_mut!(b1.point1),
        0.5f32,
    );

    return (d2d_point_on_bezier_segment(q, p0, core::ptr::addr_of_mut!(b0), transform, stroke_width, tolerance) != 0
        || d2d_point_on_bezier_segment(
            q,
            core::ptr::addr_of!(b0.point3),
            core::ptr::addr_of_mut!(b1),
            transform,
            stroke_width,
            tolerance,
        ) != 0) as BOOL;
}

unsafe extern "C" fn d2d_rect_union(l: *mut D2D1_RECT_F, r: *const D2D1_RECT_F) {
    (*l).left = min!((*l).left, (*r).left);
    (*l).top = min!((*l).top, (*r).top);
    (*l).right = max!((*l).right, (*r).right);
    (*l).bottom = max!((*l).bottom, (*r).bottom);
}

unsafe extern "C" fn d2d_rect_check_overlap(p: *const D2D_RECT_F, q: *const D2D_RECT_F) -> BOOL {
    return ((*p).left < (*q).right
        && (*p).top < (*q).bottom
        && (*p).right > (*q).left
        && (*p).bottom > (*q).top) as BOOL;
}

unsafe extern "C" fn d2d_rect_get_bezier_bounds(
    bounds: *mut D2D_RECT_F,
    p0: *const D2D1_POINT_2F,
    p1: *const D2D1_POINT_2F,
    p2: *const D2D1_POINT_2F,
) {
    let mut p: D2D1_POINT_2F = D2D_POINT_2F { x: 0.0, y: 0.0 };
    let mut root: f32;

    (*bounds).left = (*p0).x;
    (*bounds).top = (*p0).y;
    (*bounds).right = (*p0).x;
    (*bounds).bottom = (*p0).y;

    d2d_rect_expand(bounds, p2);

    root = ((*p0).x - (*p1).x) / ((*p2).x - 2.0f32 * (*p1).x + (*p0).x);
    if root > 0.0f32 && root < 1.0f32 {
        d2d_point_calculate_bezier(&raw mut p, p0, p1, p2, root);
        d2d_rect_expand(bounds, &raw mut p);
    }

    root = ((*p0).y - (*p1).y) / ((*p2).y - 2.0f32 * (*p1).y + (*p0).y);
    if root > 0.0f32 && root < 1.0f32 {
        d2d_point_calculate_bezier(&raw mut p, p0, p1, p2, root);
        d2d_rect_expand(bounds, &raw mut p);
    }
}

unsafe extern "C" fn d2d_rect_get_bezier_segment_bounds(bounds: *mut D2D_RECT_F, p0: *const D2D1_POINT_2F, p1: *const D2D1_POINT_2F, p2: *const D2D1_POINT_2F, mut start: f32, mut end: f32) {
    let mut q: [D2D1_POINT_2F; 3] = core::mem::zeroed();
    let mut r: [D2D1_POINT_2F; 2] = core::mem::zeroed();

    d2d_point_lerp((core::ptr::addr_of_mut!(r) as *mut D2D1_POINT_2F).add(0), p0, p1, start);
    d2d_point_lerp((core::ptr::addr_of_mut!(r) as *mut D2D1_POINT_2F).add(1), p1, p2, start);
    d2d_point_lerp((core::ptr::addr_of_mut!(q) as *mut D2D1_POINT_2F).add(0), (core::ptr::addr_of_mut!(r) as *mut D2D1_POINT_2F).add(0), (core::ptr::addr_of_mut!(r) as *mut D2D1_POINT_2F).add(1), start);

    end = (end - start) / (1.0f32 - start);
    d2d_point_lerp((core::ptr::addr_of_mut!(q) as *mut D2D1_POINT_2F).add(1), (core::ptr::addr_of_mut!(q) as *mut D2D1_POINT_2F).add(0), (core::ptr::addr_of_mut!(r) as *mut D2D1_POINT_2F).add(1), end);
    d2d_point_lerp((core::ptr::addr_of_mut!(r) as *mut D2D1_POINT_2F).add(0), (core::ptr::addr_of_mut!(r) as *mut D2D1_POINT_2F).add(1), p2, end);
    d2d_point_lerp((core::ptr::addr_of_mut!(q) as *mut D2D1_POINT_2F).add(2), (core::ptr::addr_of_mut!(q) as *mut D2D1_POINT_2F).add(1), (core::ptr::addr_of_mut!(r) as *mut D2D1_POINT_2F).add(0), end);

    d2d_rect_get_bezier_bounds(bounds, (core::ptr::addr_of_mut!(q) as *mut D2D1_POINT_2F).add(0), (core::ptr::addr_of_mut!(q) as *mut D2D1_POINT_2F).add(1), (core::ptr::addr_of_mut!(q) as *mut D2D1_POINT_2F).add(2));
}

unsafe extern "C" fn d2d_figure_insert_vertex(figure: *mut d2d_figure, idx: size_t, mut vertex: D2D1_POINT_2F) -> BOOL {
    if d2d_array_reserve(
        core::ptr::addr_of_mut!((*figure).vertices) as *mut *mut core::ffi::c_void,
        core::ptr::addr_of_mut!((*figure).vertices_size),
        (*figure).vertex_count + 1,
        core::mem::size_of::<D2D1_POINT_2F>() as size_t,
    ) == 0
    {
        ERR!("Failed to grow vertices array.\n");
        return (FALSE) as BOOL;
    }

    if d2d_array_reserve(
        core::ptr::addr_of_mut!((*figure).vertex_types) as *mut *mut core::ffi::c_void,
        core::ptr::addr_of_mut!((*figure).vertex_types_size),
        (*figure).vertex_count + 1,
        core::mem::size_of::<d2d_vertex_type>() as size_t,
    ) == 0
    {
        ERR!("Failed to grow vertex types array.\n");
        return (FALSE) as BOOL;
    }

    memmove(
        (*figure).vertices.add(idx + 1) as *mut core::ffi::c_void,
        (*figure).vertices.add(idx) as *const core::ffi::c_void,
        (*figure).vertex_count.wrapping_sub(idx).wrapping_mul(core::mem::size_of::<D2D1_POINT_2F>() as size_t),
    );
    memmove(
        (*figure).vertex_types.add(idx + 1) as *mut core::ffi::c_void,
        (*figure).vertex_types.add(idx) as *const core::ffi::c_void,
        (*figure).vertex_count.wrapping_sub(idx).wrapping_mul(core::mem::size_of::<d2d_vertex_type>() as size_t),
    );
    *(*figure).vertices.add(idx) = vertex;
    *(*figure).vertex_types.add(idx) = (D2D_VERTEX_TYPE_NONE as u32);
    d2d_rect_expand(core::ptr::addr_of_mut!((*figure).bounds), core::ptr::addr_of_mut!(vertex));
    (*figure).vertex_count += 1;
    return (TRUE) as BOOL;
}

unsafe extern "C" fn d2d_figure_add_vertex(figure: *mut d2d_figure, mut vertex: D2D1_POINT_2F) -> BOOL {
    let mut last: size_t = (*figure).vertex_count.wrapping_sub(1);

    if (*figure).vertex_count != 0
        && *(*figure).vertex_types.add(last) as core::ffi::c_uint == D2D_VERTEX_TYPE_LINE as core::ffi::c_uint
        && memcmp(
            (*figure).vertices.add(last) as *const core::ffi::c_void,
            core::ptr::addr_of_mut!(vertex) as *const core::ffi::c_void,
            core::mem::size_of::<D2D1_POINT_2F>() as size_t,
        ) == 0
    {
        return (TRUE) as BOOL;
    }

    if d2d_array_reserve(
        core::ptr::addr_of_mut!((*figure).vertices) as *mut *mut core::ffi::c_void,
        core::ptr::addr_of_mut!((*figure).vertices_size),
        (*figure).vertex_count.wrapping_add(1),
        core::mem::size_of::<D2D1_POINT_2F>() as size_t,
    ) == 0
    {
        ERR!("Failed to grow vertices array.\n");
        return (FALSE) as BOOL;
    }

    if d2d_array_reserve(
        core::ptr::addr_of_mut!((*figure).vertex_types) as *mut *mut core::ffi::c_void,
        core::ptr::addr_of_mut!((*figure).vertex_types_size),
        (*figure).vertex_count.wrapping_add(1),
        core::mem::size_of::<d2d_vertex_type>() as size_t,
    ) == 0
    {
        ERR!("Failed to grow vertex types array.\n");
        return (FALSE) as BOOL;
    }

    *(*figure).vertices.add((*figure).vertex_count) = vertex;
    *(*figure).vertex_types.add((*figure).vertex_count) = (D2D_VERTEX_TYPE_NONE as u32);
    d2d_rect_expand(
        core::ptr::addr_of_mut!((*figure).bounds),
        core::ptr::addr_of_mut!(vertex),
    );
    (*figure).vertex_count += 1;
    return (TRUE) as BOOL;
}

unsafe extern "C" fn d2d_figure_insert_bezier_controls(
    mut figure: *mut d2d_figure,
    mut idx: size_t,
    mut count: size_t,
    mut p: *const D2D1_POINT_2F,
) -> BOOL {
    if d2d_array_reserve(
        &raw mut (*figure).bezier_controls as *mut *mut ::core::ffi::c_void,
        &raw mut (*figure).bezier_controls_size,
        (*figure).bezier_control_count.wrapping_add(count),
        ::core::mem::size_of::<D2D1_POINT_2F>() as size_t,
    ) == 0
    {
        ERR!("Failed to grow bezier controls array.\n");
        return (FALSE) as BOOL;
    }

    memmove(
        (*figure)
            .bezier_controls
            .offset(idx.wrapping_add(count) as isize) as *mut D2D1_POINT_2F
            as *mut ::core::ffi::c_void,
        (*figure).bezier_controls.offset(idx as isize) as *mut D2D1_POINT_2F
            as *const ::core::ffi::c_void,
        (*figure)
            .bezier_control_count
            .wrapping_sub(idx)
            .wrapping_mul(::core::mem::size_of::<D2D1_POINT_2F>() as size_t),
    );
    memcpy(
        (*figure).bezier_controls.offset(idx as isize) as *mut D2D1_POINT_2F
            as *mut ::core::ffi::c_void,
        p as *const ::core::ffi::c_void,
        count.wrapping_mul(::core::mem::size_of::<D2D1_POINT_2F>() as size_t),
    );
    (*figure).bezier_control_count = (*figure).bezier_control_count.wrapping_add(count);

    return (TRUE) as BOOL;
}

unsafe extern "C" fn d2d_figure_add_bezier_controls(figure: *mut d2d_figure, count: size_t, p: *const D2D1_POINT_2F) -> BOOL {
    if d2d_array_reserve(
        core::ptr::addr_of_mut!((*figure).bezier_controls) as *mut *mut core::ffi::c_void,
        core::ptr::addr_of_mut!((*figure).bezier_controls_size),
        (*figure).bezier_control_count.wrapping_add(count),
        core::mem::size_of::<D2D1_POINT_2F>() as size_t,
    ) == 0
    {
        ERR!("Failed to grow bezier controls array.\n");
        return (FALSE) as BOOL;
    }

    memcpy(
        (*figure).bezier_controls.add((*figure).bezier_control_count) as *mut core::ffi::c_void,
        p as *const core::ffi::c_void,
        count.wrapping_mul(core::mem::size_of::<D2D1_POINT_2F>() as size_t),
    );
    (*figure).bezier_control_count = (*figure).bezier_control_count.wrapping_add(count);

    return (TRUE) as BOOL;
}

unsafe extern "C" fn d2d_figure_add_original_bezier_controls(figure: *mut d2d_figure, count: size_t, p: *const D2D1_POINT_2F) -> BOOL {
    if d2d_array_reserve(
        core::ptr::addr_of_mut!((*figure).original_bezier_controls) as *mut *mut core::ffi::c_void,
        core::ptr::addr_of_mut!((*figure).original_bezier_controls_size),
        (*figure).original_bezier_control_count.wrapping_add(count),
        core::mem::size_of::<D2D1_POINT_2F>() as size_t,
    ) == 0
    {
        ERR!("Failed to grow cubic Bézier controls array.\n");
        return (FALSE) as BOOL;
    }

    memcpy(
        (*figure)
            .original_bezier_controls
            .offset((*figure).original_bezier_control_count as isize) as *mut core::ffi::c_void,
        p as *const core::ffi::c_void,
        count.wrapping_mul(core::mem::size_of::<D2D1_POINT_2F>() as size_t),
    );
    (*figure).original_bezier_control_count =
        (*figure).original_bezier_control_count.wrapping_add(count);

    return (TRUE) as BOOL;
}

unsafe extern "C" fn d2d_cdt_edge_rot(dst: *mut d2d_cdt_edge_ref, src: *const d2d_cdt_edge_ref) {
    (*dst).idx = (*src).idx;
    (*dst).r = ((((*src).r as u32).wrapping_add(D2D_EDGE_NEXT_ROT as u32) & 3 as u32) as d2d_cdt_edge_next) as i32;
}

unsafe extern "C" fn d2d_cdt_edge_sym(dst: *mut d2d_cdt_edge_ref, src: *const d2d_cdt_edge_ref) {
    (*dst).idx = (*src).idx;
    (*dst).r = (((((*src).r as u32).wrapping_add(D2D_EDGE_NEXT_SYM as u32)
        & 3 as u32) as d2d_cdt_edge_next)) as i32;
}

unsafe extern "C" fn d2d_cdt_edge_tor(dst: *mut d2d_cdt_edge_ref, src: *const d2d_cdt_edge_ref) {
    (*dst).idx = (*src).idx;
    (*dst).r = (((((*src).r as u32).wrapping_add(D2D_EDGE_NEXT_TOR as u32)
        & 3 as u32) as d2d_cdt_edge_next)) as i32;
}

unsafe extern "C" fn d2d_cdt_edge_next_left(cdt: *const d2d_cdt, dst: *mut d2d_cdt_edge_ref, src: *const d2d_cdt_edge_ref) {
    d2d_cdt_edge_rot(
        dst,
        (core::ptr::addr_of_mut!((*(*cdt).edges.offset((*src).idx as isize)).next) as *mut d2d_cdt_edge_ref).offset(
            (((*src).r as ::core::ffi::c_uint)
                .wrapping_add(D2D_EDGE_NEXT_TOR as ::core::ffi::c_uint)
                & 3 as ::core::ffi::c_uint) as isize,
        ),
    );
}

unsafe extern "C" fn d2d_cdt_edge_next_origin(
    cdt: *const d2d_cdt,
    dst: *mut d2d_cdt_edge_ref,
    src: *const d2d_cdt_edge_ref,
) {
    *dst = (*(*cdt).edges.add((*src).idx)).next[(*src).r as usize];
}

unsafe extern "C" fn d2d_cdt_edge_prev_origin(
    cdt: *const d2d_cdt,
    dst: *mut d2d_cdt_edge_ref,
    src: *const d2d_cdt_edge_ref,
) {
    d2d_cdt_edge_rot(
        dst,
        (core::ptr::addr_of!((*(*cdt).edges.add((*src).idx)).next) as *const d2d_cdt_edge_ref).add(
            ((((*src).r as ::core::ffi::c_uint)
                .wrapping_add(D2D_EDGE_NEXT_ROT as ::core::ffi::c_uint))
                & (3 as ::core::ffi::c_uint)) as usize,
        ),
    );
}

unsafe extern "C" fn d2d_cdt_edge_origin(cdt: *const d2d_cdt, e: *const d2d_cdt_edge_ref) -> size_t {
    return (*(*cdt).edges.add((*e).idx)).vertex[((*e).r as u32 >> 1) as usize];
}

unsafe extern "C" fn d2d_cdt_edge_destination(cdt: *const d2d_cdt, e: *const d2d_cdt_edge_ref) -> size_t {
    return (*(*cdt).edges.offset((*e).idx as isize)).vertex[((((*e).r as u32) >> 1) == 0) as usize];
}

unsafe extern "C" fn d2d_cdt_edge_set_origin(cdt: *const d2d_cdt, e: *const d2d_cdt_edge_ref, vertex: size_t) {
    (*(*cdt).edges.add((*e).idx)).vertex[((*e).r as u32 >> 1) as usize] = vertex;
}

unsafe extern "C" fn d2d_cdt_edge_set_destination(
    cdt: *const d2d_cdt,
    e: *const d2d_cdt_edge_ref,
    vertex: size_t,
) {
    (*(*cdt).edges.add((*e).idx)).vertex[(((*e).r as u32 >> 1) == 0) as usize] = vertex;
}

unsafe extern "C" fn d2d_cdt_ccw(cdt: *const d2d_cdt, a: size_t, b: size_t, c: size_t) -> f32 {
    return d2d_point_ccw(
        (*cdt).vertices.add(a) as *const D2D1_POINT_2F,
        (*cdt).vertices.add(b) as *const D2D1_POINT_2F,
        (*cdt).vertices.add(c) as *const D2D1_POINT_2F,
    );
}

unsafe extern "C" fn d2d_cdt_rightof(cdt: *const d2d_cdt, p: size_t, e: *const d2d_cdt_edge_ref) -> BOOL {
    return (d2d_cdt_ccw(cdt, p, d2d_cdt_edge_destination(cdt, e), d2d_cdt_edge_origin(cdt, e)) > 0.0f32) as BOOL;
}

unsafe extern "C" fn d2d_cdt_leftof(cdt: *const d2d_cdt, p: size_t, e: *const d2d_cdt_edge_ref) -> BOOL {
    return (d2d_cdt_ccw(cdt, p, d2d_cdt_edge_origin(cdt, e), d2d_cdt_edge_destination(cdt, e)) > 0.0f32) as BOOL;
}

unsafe extern "C" fn d2d_fp_four_det2x2(out: *mut f32, ax: f32, ay: f32, bx: f32, by: f32) {
    let mut axby = [0.0f32; 2];
    let mut aybx = [0.0f32; 2];

    d2d_fp_two_product(core::ptr::addr_of_mut!(axby) as *mut f32, ax, by);
    d2d_fp_two_product(core::ptr::addr_of_mut!(aybx) as *mut f32, ay, bx);
    d2d_fp_two_two_diff(
        out,
        core::ptr::addr_of_mut!(axby) as *mut f32,
        core::ptr::addr_of_mut!(aybx) as *mut f32,
    );
}

unsafe extern "C" fn d2d_fp_sub_det3x3(out: *mut f32, out_len: *mut size_t, a: *const d2d_fp_two_vec2, det2x2: *const f32) {
    let mut axd_len: size_t = 0;
    let mut ayd_len: size_t = 0;
    let mut axxd_len: size_t = 0;
    let mut ayyd_len: size_t = 0;
    let mut axd: [f32; 8] = [0.0f32; 8];
    let mut ayd: [f32; 8] = [0.0f32; 8];
    let mut axxd: [f32; 16] = [0.0f32; 16];
    let mut ayyd: [f32; 16] = [0.0f32; 16];

    d2d_fp_scale_expansion_zeroelim(
        core::ptr::addr_of_mut!(axd) as *mut f32,
        core::ptr::addr_of_mut!(axd_len),
        det2x2,
        4 as size_t,
        (*a).x[1 as usize],
    );
    d2d_fp_scale_expansion_zeroelim(
        core::ptr::addr_of_mut!(axxd) as *mut f32,
        core::ptr::addr_of_mut!(axxd_len),
        core::ptr::addr_of_mut!(axd) as *mut f32,
        axd_len,
        (*a).x[1 as usize],
    );
    d2d_fp_scale_expansion_zeroelim(
        core::ptr::addr_of_mut!(ayd) as *mut f32,
        core::ptr::addr_of_mut!(ayd_len),
        det2x2,
        4 as size_t,
        (*a).y[1 as usize],
    );
    d2d_fp_scale_expansion_zeroelim(
        core::ptr::addr_of_mut!(ayyd) as *mut f32,
        core::ptr::addr_of_mut!(ayyd_len),
        core::ptr::addr_of_mut!(ayd) as *mut f32,
        ayd_len,
        (*a).y[1 as usize],
    );
    d2d_fp_fast_expansion_sum_zeroelim(
        out,
        out_len,
        core::ptr::addr_of_mut!(axxd) as *mut f32,
        axxd_len,
        core::ptr::addr_of_mut!(ayyd) as *mut f32,
        ayyd_len,
    );
}

unsafe extern "C" fn d2d_cdt_incircle_refine1(fin: *mut d2d_fp_fin, det_abt: *mut f32, det_abt_len: *mut size_t, det_ab: *const f32, a: f32, az: *const f32, b: f32, bz: *const f32, c: *const f32) {
    let mut temp48_len: size_t = 0;
    let mut temp32_len: size_t = 0;
    let mut temp16a_len: size_t = 0;
    let mut temp16b_len: size_t = 0;
    let mut temp16c_len: size_t = 0;
    let mut temp8_len: size_t = 0;
    let mut temp48: [f32; 48] = [0.0; 48];
    let mut temp32: [f32; 32] = [0.0; 32];
    let mut temp16a: [f32; 16] = [0.0; 16];
    let mut temp16b: [f32; 16] = [0.0; 16];
    let mut temp16c: [f32; 16] = [0.0; 16];
    let mut temp8: [f32; 8] = [0.0; 8];
    let mut swap: *mut f32 = core::ptr::null_mut();

    d2d_fp_scale_expansion_zeroelim(
        det_abt,
        det_abt_len,
        det_ab,
        4 as size_t,
        *c.offset(0 as isize),
    );
    d2d_fp_scale_expansion_zeroelim(
        core::ptr::addr_of_mut!(temp16a) as *mut f32,
        core::ptr::addr_of_mut!(temp16a_len),
        det_abt,
        *det_abt_len,
        2.0f32 * *c.offset(1 as isize),
    );
    d2d_fp_scale_expansion_zeroelim(
        core::ptr::addr_of_mut!(temp8) as *mut f32,
        core::ptr::addr_of_mut!(temp8_len),
        az,
        4 as size_t,
        *c.offset(0 as isize),
    );
    d2d_fp_scale_expansion_zeroelim(
        core::ptr::addr_of_mut!(temp16b) as *mut f32,
        core::ptr::addr_of_mut!(temp16b_len),
        core::ptr::addr_of_mut!(temp8) as *mut f32,
        temp8_len,
        b,
    );
    d2d_fp_scale_expansion_zeroelim(
        core::ptr::addr_of_mut!(temp8) as *mut f32,
        core::ptr::addr_of_mut!(temp8_len),
        bz,
        4 as size_t,
        *c.offset(0 as isize),
    );
    d2d_fp_scale_expansion_zeroelim(
        core::ptr::addr_of_mut!(temp16c) as *mut f32,
        core::ptr::addr_of_mut!(temp16c_len),
        core::ptr::addr_of_mut!(temp8) as *mut f32,
        temp8_len,
        -a,
    );
    d2d_fp_fast_expansion_sum_zeroelim(
        core::ptr::addr_of_mut!(temp32) as *mut f32,
        core::ptr::addr_of_mut!(temp32_len),
        core::ptr::addr_of_mut!(temp16a) as *mut f32,
        temp16a_len,
        core::ptr::addr_of_mut!(temp16b) as *mut f32,
        temp16b_len,
    );
    d2d_fp_fast_expansion_sum_zeroelim(
        core::ptr::addr_of_mut!(temp48) as *mut f32,
        core::ptr::addr_of_mut!(temp48_len),
        core::ptr::addr_of_mut!(temp16c) as *mut f32,
        temp16c_len,
        core::ptr::addr_of_mut!(temp32) as *mut f32,
        temp32_len,
    );
    d2d_fp_fast_expansion_sum_zeroelim(
        (*fin).other,
        core::ptr::addr_of_mut!((*fin).length),
        (*fin).now,
        (*fin).length,
        core::ptr::addr_of_mut!(temp48) as *mut f32,
        temp48_len,
    );
    swap = (*fin).now;
    (*fin).now = (*fin).other;
    (*fin).other = swap;
}

unsafe extern "C" fn d2d_cdt_incircle_refine2(fin: *mut d2d_fp_fin, a: *const d2d_fp_two_vec2, b: *const d2d_fp_two_vec2, bz: *const f32, c: *const d2d_fp_two_vec2, cz: *const f32, axt_det_bc: *const f32, axt_det_bc_len: size_t, ayt_det_bc: *const f32, ayt_det_bc_len: size_t) {
    let mut temp64_len: size_t = 0;
    let mut temp48_len: size_t = 0;
    let mut temp32a_len: size_t = 0;
    let mut temp32b_len: size_t = 0;
    let mut temp16a_len: size_t = 0;
    let mut temp16b_len: size_t = 0;
    let mut temp8_len: size_t = 0;
    let mut temp64: [f32; 64] = [0.0f32; 64];
    let mut temp48: [f32; 48] = [0.0f32; 48];
    let mut temp32a: [f32; 32] = [0.0f32; 32];
    let mut temp32b: [f32; 32] = [0.0f32; 32];
    let mut temp16a: [f32; 16] = [0.0f32; 16];
    let mut temp16b: [f32; 16] = [0.0f32; 16];
    let mut temp8: [f32; 8] = [0.0f32; 8];
    let mut bct: [f32; 8] = [0.0f32; 8];
    let mut bctt: [f32; 4] = [0.0f32; 4];
    let mut temp4a: [f32; 4] = [0.0f32; 4];
    let mut temp4b: [f32; 4] = [0.0f32; 4];
    let mut temp2a: [f32; 2] = [0.0f32; 2];
    let mut temp2b: [f32; 2] = [0.0f32; 2];
    let mut bct_len: size_t = 0;
    let mut bctt_len: size_t = 0;
    let mut swap: *mut f32;

    /* bct = (b->x[0] * c->y[1] + b->x[1] * c->y[0]) - (c->x[0] * b->y[1] + c->x[1] * b->y[0]) */
    /* bctt = b->x[0] * c->y[0] + c->x[0] * b->y[0] */
    if (*b).x[0 as usize] != 0.0f32 || (*b).y[0 as usize] != 0.0f32 || (*c).x[0 as usize] != 0.0f32 || (*c).y[0 as usize] != 0.0f32
    {
        d2d_fp_two_product(&raw mut temp2a as *mut f32, (*b).x[0 as usize], (*c).y[1 as usize]);
        d2d_fp_two_product(&raw mut temp2b as *mut f32, (*b).x[1 as usize], (*c).y[0 as usize]);
        d2d_fp_two_two_sum(&raw mut temp4a as *mut f32, &raw mut temp2a as *mut f32, &raw mut temp2b as *mut f32);
        d2d_fp_two_product(&raw mut temp2a as *mut f32, (*c).x[0 as usize], -(*b).y[1 as usize]);
        d2d_fp_two_product(&raw mut temp2b as *mut f32, (*c).x[1 as usize], -(*b).y[0 as usize]);
        d2d_fp_two_two_sum(&raw mut temp4b as *mut f32, &raw mut temp2a as *mut f32, &raw mut temp2b as *mut f32);
        d2d_fp_fast_expansion_sum_zeroelim(&raw mut bct as *mut f32, &raw mut bct_len, &raw mut temp4a as *mut f32, 4 as size_t, &raw mut temp4b as *mut f32, 4 as size_t);

        d2d_fp_two_product(&raw mut temp2a as *mut f32, (*b).x[0 as usize], (*c).y[0 as usize]);
        d2d_fp_two_product(&raw mut temp2b as *mut f32, (*c).x[0 as usize], (*b).y[0 as usize]);
        d2d_fp_two_two_diff(&raw mut bctt as *mut f32, &raw mut temp2a as *mut f32, &raw mut temp2b as *mut f32);
        bctt_len = 4 as size_t;
    }
    else
    {
        bct[0 as usize] = 0.0f32;
        bct_len = 1 as size_t;
        bctt[0 as usize] = 0.0f32;
        bctt_len = 1 as size_t;
    }

    if (*a).x[0 as usize] != 0.0f32
    {
        let mut axt_bct_len: size_t = 0;
        let mut axt_bctt_len: size_t = 0;
        let mut axt_bct: [f32; 16] = [0.0f32; 16];
        let mut axt_bctt: [f32; 8] = [0.0f32; 8];

        /* fin += a->x[0] * (axt_det_bc + bct * 2.0f * a->x[1]) */
        d2d_fp_scale_expansion_zeroelim(&raw mut temp16a as *mut f32, &raw mut temp16a_len, axt_det_bc, axt_det_bc_len, (*a).x[0 as usize]);
        d2d_fp_scale_expansion_zeroelim(&raw mut axt_bct as *mut f32, &raw mut axt_bct_len, &raw mut bct as *mut f32, bct_len, (*a).x[0 as usize]);
        d2d_fp_scale_expansion_zeroelim(&raw mut temp32a as *mut f32, &raw mut temp32a_len, &raw mut axt_bct as *mut f32, axt_bct_len, 2.0f32 * (*a).x[1 as usize]);
        d2d_fp_fast_expansion_sum_zeroelim(&raw mut temp48 as *mut f32, &raw mut temp48_len, &raw mut temp16a as *mut f32, temp16a_len, &raw mut temp32a as *mut f32, temp32a_len);
        d2d_fp_fast_expansion_sum_zeroelim((*fin).other, &raw mut (*fin).length, (*fin).now, (*fin).length, &raw mut temp48 as *mut f32, temp48_len);
        swap = (*fin).now;
        (*fin).now = (*fin).other;
        (*fin).other = swap;

        if (*b).y[0 as usize] != 0.0f32
        {
            /* fin += a->x[0] * cz * b->y[0] */
            d2d_fp_scale_expansion_zeroelim(&raw mut temp8 as *mut f32, &raw mut temp8_len, cz, 4 as size_t, (*a).x[0 as usize]);
            d2d_fp_scale_expansion_zeroelim(&raw mut temp16a as *mut f32, &raw mut temp16a_len, &raw mut temp8 as *mut f32, temp8_len, (*b).y[0 as usize]);
            d2d_fp_fast_expansion_sum_zeroelim((*fin).other, &raw mut (*fin).length, (*fin).now, (*fin).length, &raw mut temp16a as *mut f32, temp16a_len);
            swap = (*fin).now;
            (*fin).now = (*fin).other;
            (*fin).other = swap;
        }

        if (*c).y[0 as usize] != 0.0f32
        {
            /* fin -= a->x[0] * bz * c->y[0] */
            d2d_fp_scale_expansion_zeroelim(&raw mut temp8 as *mut f32, &raw mut temp8_len, bz, 4 as size_t, -(*a).x[0 as usize]);
            d2d_fp_scale_expansion_zeroelim(&raw mut temp16a as *mut f32, &raw mut temp16a_len, &raw mut temp8 as *mut f32, temp8_len, (*c).y[0 as usize]);
            d2d_fp_fast_expansion_sum_zeroelim((*fin).other, &raw mut (*fin).length, (*fin).now, (*fin).length, &raw mut temp16a as *mut f32, temp16a_len);
            swap = (*fin).now;
            (*fin).now = (*fin).other;
            (*fin).other = swap;
        }

        /* fin += a->x[0] * (bct * a->x[0] + bctt * (2.0f * a->x[1] + a->x[0])) */
        d2d_fp_scale_expansion_zeroelim(&raw mut temp32a as *mut f32, &raw mut temp32a_len, &raw mut axt_bct as *mut f32, axt_bct_len, (*a).x[0 as usize]);
        d2d_fp_scale_expansion_zeroelim(&raw mut axt_bctt as *mut f32, &raw mut axt_bctt_len, &raw mut bctt as *mut f32, bctt_len, (*a).x[0 as usize]);
        d2d_fp_scale_expansion_zeroelim(&raw mut temp16a as *mut f32, &raw mut temp16a_len, &raw mut axt_bctt as *mut f32, axt_bctt_len, 2.0f32 * (*a).x[1 as usize]);
        d2d_fp_scale_expansion_zeroelim(&raw mut temp16b as *mut f32, &raw mut temp16b_len, &raw mut axt_bctt as *mut f32, axt_bctt_len, (*a).x[0 as usize]);
        d2d_fp_fast_expansion_sum_zeroelim(&raw mut temp32b as *mut f32, &raw mut temp32b_len, &raw mut temp16a as *mut f32, temp16a_len, &raw mut temp16b as *mut f32, temp16b_len);
        d2d_fp_fast_expansion_sum_zeroelim(&raw mut temp64 as *mut f32, &raw mut temp64_len, &raw mut temp32a as *mut f32, temp32a_len, &raw mut temp32b as *mut f32, temp32b_len);
        d2d_fp_fast_expansion_sum_zeroelim((*fin).other, &raw mut (*fin).length, (*fin).now, (*fin).length, &raw mut temp64 as *mut f32, temp64_len);
        swap = (*fin).now;
        (*fin).now = (*fin).other;
        (*fin).other = swap;
    }

    if (*a).y[0 as usize] != 0.0f32
    {
        let mut ayt_bct_len: size_t = 0;
        let mut ayt_bctt_len: size_t = 0;
        let mut ayt_bct: [f32; 16] = [0.0f32; 16];
        let mut ayt_bctt: [f32; 8] = [0.0f32; 8];

        /* fin += a->y[0] * (ayt_det_bc + bct * 2.0f * a->y[1]) */
        d2d_fp_scale_expansion_zeroelim(&raw mut temp16a as *mut f32, &raw mut temp16a_len, ayt_det_bc, ayt_det_bc_len, (*a).y[0 as usize]);
        d2d_fp_scale_expansion_zeroelim(&raw mut ayt_bct as *mut f32, &raw mut ayt_bct_len, &raw mut bct as *mut f32, bct_len, (*a).y[0 as usize]);
        d2d_fp_scale_expansion_zeroelim(&raw mut temp32a as *mut f32, &raw mut temp32a_len, &raw mut ayt_bct as *mut f32, ayt_bct_len, 2.0f32 * (*a).y[1 as usize]);
        d2d_fp_fast_expansion_sum_zeroelim(&raw mut temp48 as *mut f32, &raw mut temp48_len, &raw mut temp16a as *mut f32, temp16a_len, &raw mut temp32a as *mut f32, temp32a_len);
        d2d_fp_fast_expansion_sum_zeroelim((*fin).other, &raw mut (*fin).length, (*fin).now, (*fin).length, &raw mut temp48 as *mut f32, temp48_len);
        swap = (*fin).now;
        (*fin).now = (*fin).other;
        (*fin).other = swap;

        /* fin += a->y[0] * (bct * a->y[0] + bctt * (2.0f * a->y[1] + a->y[0])) */
        d2d_fp_scale_expansion_zeroelim(&raw mut temp32a as *mut f32, &raw mut temp32a_len, &raw mut ayt_bct as *mut f32, ayt_bct_len, (*a).y[0 as usize]);
        d2d_fp_scale_expansion_zeroelim(&raw mut ayt_bctt as *mut f32, &raw mut ayt_bctt_len, &raw mut bctt as *mut f32, bctt_len, (*a).y[0 as usize]);
        d2d_fp_scale_expansion_zeroelim(&raw mut temp16a as *mut f32, &raw mut temp16a_len, &raw mut ayt_bctt as *mut f32, ayt_bctt_len, 2.0f32 * (*a).y[1 as usize]);
        d2d_fp_scale_expansion_zeroelim(&raw mut temp16b as *mut f32, &raw mut temp16b_len, &raw mut ayt_bctt as *mut f32, ayt_bctt_len, (*a).y[0 as usize]);
        d2d_fp_fast_expansion_sum_zeroelim(&raw mut temp32b as *mut f32, &raw mut temp32b_len, &raw mut temp16a as *mut f32, temp16a_len, &raw mut temp16b as *mut f32, temp16b_len);
        d2d_fp_fast_expansion_sum_zeroelim(&raw mut temp64 as *mut f32, &raw mut temp64_len, &raw mut temp32a as *mut f32, temp32a_len, &raw mut temp32b as *mut f32, temp32b_len);
        d2d_fp_fast_expansion_sum_zeroelim((*fin).other, &raw mut (*fin).length, (*fin).now, (*fin).length, &raw mut temp64 as *mut f32, temp64_len);
        swap = (*fin).now;
        (*fin).now = (*fin).other;
        (*fin).other = swap;
    }
}

unsafe extern "C" fn d2d_cdt_incircle(cdt: *const d2d_cdt, a: size_t, b: size_t, c: size_t, d: size_t) -> BOOL {
    let err_bound_result: f32 = (3.0f32 + 8.0f32 * D2D_FP_EPS) * D2D_FP_EPS;
    let err_bound_a: f32 = (10.0f32 + 96.0f32 * D2D_FP_EPS) * D2D_FP_EPS;
    let err_bound_b: f32 = (4.0f32 + 48.0f32 * D2D_FP_EPS) * D2D_FP_EPS;
    let err_bound_c: f32 = (44.0f32 + 576.0f32 * D2D_FP_EPS) * (1.0f32 / 16777216.0f32) * D2D_FP_EPS;

    let mut axt_det_bc_len: size_t = 0;
    let mut ayt_det_bc_len: size_t = 0;
    let mut bxt_det_ca_len: size_t = 0;
    let mut byt_det_ca_len: size_t = 0;
    let mut cxt_det_ab_len: size_t = 0;
    let mut cyt_det_ab_len: size_t = 0;
    let mut axt_det_bc: [f32; 8] = [0.0f32; 8];
    let mut ayt_det_bc: [f32; 8] = [0.0f32; 8];
    let mut bxt_det_ca: [f32; 8] = [0.0f32; 8];
    let mut byt_det_ca: [f32; 8] = [0.0f32; 8];
    let mut cxt_det_ab: [f32; 8] = [0.0f32; 8];
    let mut cyt_det_ab: [f32; 8] = [0.0f32; 8];
    let mut fin1: [f32; 1152] = [0.0f32; 1152];
    let mut fin2: [f32; 1152] = [0.0f32; 1152];
    let mut temp64: [f32; 64] = [0.0f32; 64];
    let mut sub_det_a: [f32; 32] = [0.0f32; 32];
    let mut sub_det_b: [f32; 32] = [0.0f32; 32];
    let mut sub_det_c: [f32; 32] = [0.0f32; 32];
    let mut det_bc: [f32; 4] = [0.0f32; 4];
    let mut det_ca: [f32; 4] = [0.0f32; 4];
    let mut det_ab: [f32; 4] = [0.0f32; 4];
    let mut daz: [f32; 4] = [0.0f32; 4];
    let mut dbz: [f32; 4] = [0.0f32; 4];
    let mut dcz: [f32; 4] = [0.0f32; 4];
    let mut temp2a: [f32; 2] = [0.0f32; 2];
    let mut temp2b: [f32; 2] = [0.0f32; 2];
    let mut temp64_len: size_t = 0;
    let mut sub_det_a_len: size_t = 0;
    let mut sub_det_b_len: size_t = 0;
    let mut sub_det_c_len: size_t = 0;
    let mut dbxdcy: f32 = 0.0;
    let mut dbydcx: f32 = 0.0;
    let mut dcxday: f32 = 0.0;
    let mut dcydax: f32 = 0.0;
    let mut daxdby: f32 = 0.0;
    let mut daydbx: f32 = 0.0;
    let p: *const D2D1_POINT_2F = (*cdt).vertices;
    let mut da: d2d_fp_two_vec2 = d2d_fp_two_vec2 { x: [0.0f32; 2], y: [0.0f32; 2] };
    let mut db: d2d_fp_two_vec2 = d2d_fp_two_vec2 { x: [0.0f32; 2], y: [0.0f32; 2] };
    let mut dc: d2d_fp_two_vec2 = d2d_fp_two_vec2 { x: [0.0f32; 2], y: [0.0f32; 2] };
    let mut permanent: f32 = 0.0;
    let mut err_bound: f32 = 0.0;
    let mut det: f32 = 0.0;
    let mut fin: d2d_fp_fin = d2d_fp_fin {
        now: core::ptr::null_mut(),
        other: core::ptr::null_mut(),
        length: 0,
    };

    da.x[1] = (*p.offset(a as isize)).x - (*p.offset(d as isize)).x;
    da.y[1] = (*p.offset(a as isize)).y - (*p.offset(d as isize)).y;
    db.x[1] = (*p.offset(b as isize)).x - (*p.offset(d as isize)).x;
    db.y[1] = (*p.offset(b as isize)).y - (*p.offset(d as isize)).y;
    dc.x[1] = (*p.offset(c as isize)).x - (*p.offset(d as isize)).x;
    dc.y[1] = (*p.offset(c as isize)).y - (*p.offset(d as isize)).y;

    daz[3] = da.x[1] * da.x[1] + da.y[1] * da.y[1];
    dbxdcy = db.x[1] * dc.y[1];
    dbydcx = db.y[1] * dc.x[1];

    dbz[3] = db.x[1] * db.x[1] + db.y[1] * db.y[1];
    dcxday = dc.x[1] * da.y[1];
    dcydax = dc.y[1] * da.x[1];

    dcz[3] = dc.x[1] * dc.x[1] + dc.y[1] * dc.y[1];
    daxdby = da.x[1] * db.y[1];
    daydbx = da.y[1] * db.x[1];

    det = daz[3] * (dbxdcy - dbydcx) + dbz[3] * (dcxday - dcydax) + dcz[3] * (daxdby - daydbx);
    permanent = daz[3] * (fabsf(dbxdcy) + fabsf(dbydcx))
        + dbz[3] * (fabsf(dcxday) + fabsf(dcydax))
        + dcz[3] * (fabsf(daxdby) + fabsf(daydbx));
    err_bound = err_bound_a * permanent;
    if det > err_bound || -det > err_bound {
        return (det > 0.0f32) as BOOL;
    }

    fin.now = core::ptr::addr_of_mut!(fin1) as *mut f32;
    fin.other = core::ptr::addr_of_mut!(fin2) as *mut f32;

    d2d_fp_four_det2x2(core::ptr::addr_of_mut!(det_bc) as *mut f32, db.x[1], db.y[1], dc.x[1], dc.y[1]);
    d2d_fp_sub_det3x3(core::ptr::addr_of_mut!(sub_det_a) as *mut f32, core::ptr::addr_of_mut!(sub_det_a_len), core::ptr::addr_of_mut!(da), core::ptr::addr_of_mut!(det_bc) as *mut f32);

    d2d_fp_four_det2x2(core::ptr::addr_of_mut!(det_ca) as *mut f32, dc.x[1], dc.y[1], da.x[1], da.y[1]);
    d2d_fp_sub_det3x3(core::ptr::addr_of_mut!(sub_det_b) as *mut f32, core::ptr::addr_of_mut!(sub_det_b_len), core::ptr::addr_of_mut!(db), core::ptr::addr_of_mut!(det_ca) as *mut f32);

    d2d_fp_four_det2x2(core::ptr::addr_of_mut!(det_ab) as *mut f32, da.x[1], da.y[1], db.x[1], db.y[1]);
    d2d_fp_sub_det3x3(core::ptr::addr_of_mut!(sub_det_c) as *mut f32, core::ptr::addr_of_mut!(sub_det_c_len), core::ptr::addr_of_mut!(dc), core::ptr::addr_of_mut!(det_ab) as *mut f32);

    d2d_fp_fast_expansion_sum_zeroelim(core::ptr::addr_of_mut!(temp64) as *mut f32, core::ptr::addr_of_mut!(temp64_len), core::ptr::addr_of_mut!(sub_det_a) as *mut f32, sub_det_a_len, core::ptr::addr_of_mut!(sub_det_b) as *mut f32, sub_det_b_len);
    d2d_fp_fast_expansion_sum_zeroelim(fin.now, core::ptr::addr_of_mut!(fin.length), core::ptr::addr_of_mut!(temp64) as *mut f32, temp64_len, core::ptr::addr_of_mut!(sub_det_c) as *mut f32, sub_det_c_len);
    det = d2d_fp_estimate(fin.now, fin.length);
    err_bound = err_bound_b * permanent;
    if det >= err_bound || -det >= err_bound {
        return (det > 0.0f32) as BOOL;
    }

    d2d_fp_two_diff_tail(core::ptr::addr_of_mut!(da.x[0]) as *mut f32, (*p.offset(a as isize)).x, (*p.offset(d as isize)).x, da.x[1]);
    d2d_fp_two_diff_tail(core::ptr::addr_of_mut!(da.y[0]) as *mut f32, (*p.offset(a as isize)).y, (*p.offset(d as isize)).y, da.y[1]);
    d2d_fp_two_diff_tail(core::ptr::addr_of_mut!(db.x[0]) as *mut f32, (*p.offset(b as isize)).x, (*p.offset(d as isize)).x, db.x[1]);
    d2d_fp_two_diff_tail(core::ptr::addr_of_mut!(db.y[0]) as *mut f32, (*p.offset(b as isize)).y, (*p.offset(d as isize)).y, db.y[1]);
    d2d_fp_two_diff_tail(core::ptr::addr_of_mut!(dc.x[0]) as *mut f32, (*p.offset(c as isize)).x, (*p.offset(d as isize)).x, dc.x[1]);
    d2d_fp_two_diff_tail(core::ptr::addr_of_mut!(dc.y[0]) as *mut f32, (*p.offset(c as isize)).y, (*p.offset(d as isize)).y, dc.y[1]);
    if da.x[0] == 0.0f32 && db.x[0] == 0.0f32 && dc.x[0] == 0.0f32
        && da.y[0] == 0.0f32 && db.y[0] == 0.0f32 && dc.y[0] == 0.0f32
    {
        return (det > 0.0f32) as BOOL;
    }

    err_bound = err_bound_c * permanent + err_bound_result * fabsf(det);
    det += (daz[3] * ((db.x[1] * dc.y[0] + dc.y[1] * db.x[0]) - (db.y[1] * dc.x[0] + dc.x[1] * db.y[0]))
        + 2.0f32 * (da.x[1] * da.x[0] + da.y[1] * da.y[0]) * (db.x[1] * dc.y[1] - db.y[1] * dc.x[1]))
        + (dbz[3] * ((dc.x[1] * da.y[0] + da.y[1] * dc.x[0]) - (dc.y[1] * da.x[0] + da.x[1] * dc.y[0]))
        + 2.0f32 * (db.x[1] * db.x[0] + db.y[1] * db.y[0]) * (dc.x[1] * da.y[1] - dc.y[1] * da.x[1]))
        + (dcz[3] * ((da.x[1] * db.y[0] + db.y[1] * da.x[0]) - (da.y[1] * db.x[0] + db.x[1] * da.y[0]))
        + 2.0f32 * (dc.x[1] * dc.x[0] + dc.y[1] * dc.y[0]) * (da.x[1] * db.y[1] - da.y[1] * db.x[1]));
    if det >= err_bound || -det >= err_bound {
        return (det > 0.0f32) as BOOL;
    }

    if db.x[0] != 0.0f32 || db.y[0] != 0.0f32 || dc.x[0] != 0.0f32 || dc.y[0] != 0.0f32
    {
        d2d_fp_square(core::ptr::addr_of_mut!(temp2a) as *mut f32, da.x[1]);
        d2d_fp_square(core::ptr::addr_of_mut!(temp2b) as *mut f32, da.y[1]);
        d2d_fp_two_two_sum(core::ptr::addr_of_mut!(daz) as *mut f32, core::ptr::addr_of_mut!(temp2a) as *mut f32, core::ptr::addr_of_mut!(temp2b) as *mut f32);
    }
    if dc.x[0] != 0.0f32 || dc.y[0] != 0.0f32 || da.x[0] != 0.0f32 || da.y[0] != 0.0f32
    {
        d2d_fp_square(core::ptr::addr_of_mut!(temp2a) as *mut f32, db.x[1]);
        d2d_fp_square(core::ptr::addr_of_mut!(temp2b) as *mut f32, db.y[1]);
        d2d_fp_two_two_sum(core::ptr::addr_of_mut!(dbz) as *mut f32, core::ptr::addr_of_mut!(temp2a) as *mut f32, core::ptr::addr_of_mut!(temp2b) as *mut f32);
    }
    if da.x[0] != 0.0f32 || da.y[0] != 0.0f32 || db.x[0] != 0.0f32 || db.y[0] != 0.0f32
    {
        d2d_fp_square(core::ptr::addr_of_mut!(temp2a) as *mut f32, dc.x[1]);
        d2d_fp_square(core::ptr::addr_of_mut!(temp2b) as *mut f32, dc.y[1]);
        d2d_fp_two_two_sum(core::ptr::addr_of_mut!(dcz) as *mut f32, core::ptr::addr_of_mut!(temp2a) as *mut f32, core::ptr::addr_of_mut!(temp2b) as *mut f32);
    }

    if da.x[0] != 0.0f32 {
        d2d_cdt_incircle_refine1(core::ptr::addr_of_mut!(fin), core::ptr::addr_of_mut!(axt_det_bc) as *mut f32, core::ptr::addr_of_mut!(axt_det_bc_len), core::ptr::addr_of_mut!(det_bc) as *mut f32, dc.y[1], core::ptr::addr_of_mut!(dcz) as *mut f32, db.y[1], core::ptr::addr_of_mut!(dbz) as *mut f32, core::ptr::addr_of_mut!(da.x) as *mut f32);
    }
    if da.y[0] != 0.0f32 {
        d2d_cdt_incircle_refine1(core::ptr::addr_of_mut!(fin), core::ptr::addr_of_mut!(ayt_det_bc) as *mut f32, core::ptr::addr_of_mut!(ayt_det_bc_len), core::ptr::addr_of_mut!(det_bc) as *mut f32, db.x[1], core::ptr::addr_of_mut!(dbz) as *mut f32, dc.x[1], core::ptr::addr_of_mut!(dcz) as *mut f32, core::ptr::addr_of_mut!(da.y) as *mut f32);
    }
    if db.x[0] != 0.0f32 {
        d2d_cdt_incircle_refine1(core::ptr::addr_of_mut!(fin), core::ptr::addr_of_mut!(bxt_det_ca) as *mut f32, core::ptr::addr_of_mut!(bxt_det_ca_len), core::ptr::addr_of_mut!(det_ca) as *mut f32, da.y[1], core::ptr::addr_of_mut!(daz) as *mut f32, dc.y[1], core::ptr::addr_of_mut!(dcz) as *mut f32, core::ptr::addr_of_mut!(db.x) as *mut f32);
    }
    if db.y[0] != 0.0f32 {
        d2d_cdt_incircle_refine1(core::ptr::addr_of_mut!(fin), core::ptr::addr_of_mut!(byt_det_ca) as *mut f32, core::ptr::addr_of_mut!(byt_det_ca_len), core::ptr::addr_of_mut!(det_ca) as *mut f32, dc.x[1], core::ptr::addr_of_mut!(dcz) as *mut f32, da.x[1], core::ptr::addr_of_mut!(daz) as *mut f32, core::ptr::addr_of_mut!(db.y) as *mut f32);
    }
    if dc.x[0] != 0.0f32 {
        d2d_cdt_incircle_refine1(core::ptr::addr_of_mut!(fin), core::ptr::addr_of_mut!(cxt_det_ab) as *mut f32, core::ptr::addr_of_mut!(cxt_det_ab_len), core::ptr::addr_of_mut!(det_ab) as *mut f32, db.y[1], core::ptr::addr_of_mut!(dbz) as *mut f32, da.y[1], core::ptr::addr_of_mut!(daz) as *mut f32, core::ptr::addr_of_mut!(dc.x) as *mut f32);
    }
    if dc.y[0] != 0.0f32 {
        d2d_cdt_incircle_refine1(core::ptr::addr_of_mut!(fin), core::ptr::addr_of_mut!(cyt_det_ab) as *mut f32, core::ptr::addr_of_mut!(cyt_det_ab_len), core::ptr::addr_of_mut!(det_ab) as *mut f32, da.x[1], core::ptr::addr_of_mut!(daz) as *mut f32, db.x[1], core::ptr::addr_of_mut!(dbz) as *mut f32, core::ptr::addr_of_mut!(dc.y) as *mut f32);
    }

    if da.x[0] != 0.0f32 || da.y[0] != 0.0f32 {
        d2d_cdt_incircle_refine2(core::ptr::addr_of_mut!(fin), core::ptr::addr_of_mut!(da), core::ptr::addr_of_mut!(db), core::ptr::addr_of_mut!(dbz) as *mut f32, core::ptr::addr_of_mut!(dc), core::ptr::addr_of_mut!(dcz) as *mut f32,
            core::ptr::addr_of_mut!(axt_det_bc) as *mut f32, axt_det_bc_len, core::ptr::addr_of_mut!(ayt_det_bc) as *mut f32, ayt_det_bc_len);
    }
    if db.x[0] != 0.0f32 || db.y[0] != 0.0f32 {
        d2d_cdt_incircle_refine2(core::ptr::addr_of_mut!(fin), core::ptr::addr_of_mut!(db), core::ptr::addr_of_mut!(dc), core::ptr::addr_of_mut!(dcz) as *mut f32, core::ptr::addr_of_mut!(da), core::ptr::addr_of_mut!(daz) as *mut f32,
            core::ptr::addr_of_mut!(bxt_det_ca) as *mut f32, bxt_det_ca_len, core::ptr::addr_of_mut!(byt_det_ca) as *mut f32, byt_det_ca_len);
    }
    if dc.x[0] != 0.0f32 || dc.y[0] != 0.0f32 {
        d2d_cdt_incircle_refine2(core::ptr::addr_of_mut!(fin), core::ptr::addr_of_mut!(dc), core::ptr::addr_of_mut!(da), core::ptr::addr_of_mut!(daz) as *mut f32, core::ptr::addr_of_mut!(db), core::ptr::addr_of_mut!(dbz) as *mut f32,
            core::ptr::addr_of_mut!(cxt_det_ab) as *mut f32, cxt_det_ab_len, core::ptr::addr_of_mut!(cyt_det_ab) as *mut f32, cyt_det_ab_len);
    }

    return (*fin.now.offset(fin.length.wrapping_sub(1) as isize) > 0.0f32) as BOOL;
}

unsafe extern "C" fn d2d_cdt_splice(cdt: *const d2d_cdt, a: *const d2d_cdt_edge_ref, b: *const d2d_cdt_edge_ref) {
    let mut ta: d2d_cdt_edge_ref = d2d_cdt_edge_ref { idx: 0, r: D2D_EDGE_NEXT_ORIGIN };
    let mut tb: d2d_cdt_edge_ref = d2d_cdt_edge_ref { idx: 0, r: D2D_EDGE_NEXT_ORIGIN };
    let mut alpha: d2d_cdt_edge_ref = d2d_cdt_edge_ref { idx: 0, r: D2D_EDGE_NEXT_ORIGIN };
    let mut beta: d2d_cdt_edge_ref = d2d_cdt_edge_ref { idx: 0, r: D2D_EDGE_NEXT_ORIGIN };

    ta = (*(*cdt).edges.add((*a).idx)).next[(*a).r as usize];
    tb = (*(*cdt).edges.add((*b).idx)).next[(*b).r as usize];
    (*(*cdt).edges.add((*a).idx)).next[(*a).r as usize] = tb;
    (*(*cdt).edges.add((*b).idx)).next[(*b).r as usize] = ta;

    d2d_cdt_edge_rot(core::ptr::addr_of_mut!(alpha), core::ptr::addr_of_mut!(ta));
    d2d_cdt_edge_rot(core::ptr::addr_of_mut!(beta), core::ptr::addr_of_mut!(tb));

    ta = (*(*cdt).edges.add(alpha.idx)).next[alpha.r as usize];
    tb = (*(*cdt).edges.add(beta.idx)).next[beta.r as usize];
    (*(*cdt).edges.add(alpha.idx)).next[alpha.r as usize] = tb;
    (*(*cdt).edges.add(beta.idx)).next[beta.r as usize] = ta;
}

unsafe extern "C" fn d2d_cdt_create_edge(cdt: *mut d2d_cdt, e: *mut d2d_cdt_edge_ref) -> BOOL {
    let mut edge: *mut d2d_cdt_edge = core::ptr::null_mut();

    if (*cdt).free_edge != !(0 as ::core::ffi::c_uint) as size_t {
        (*e).idx = (*cdt).free_edge;
        (*cdt).free_edge = (*(*cdt).edges.add((*e).idx as usize)).next[D2D_EDGE_NEXT_ORIGIN as usize].idx;
    } else {
        if d2d_array_reserve(
            &raw mut (*cdt).edges as *mut *mut ::core::ffi::c_void,
            &raw mut (*cdt).edges_size,
            (*cdt).edge_count.wrapping_add(1 as size_t),
            core::mem::size_of::<d2d_cdt_edge>() as size_t,
        ) == 0
        {
            ERR!("Failed to grow edges array.\n");
            return FALSE as BOOL;
        }
        let fresh = (*cdt).edge_count;
        (*cdt).edge_count = fresh.wrapping_add(1);
        (*e).idx = fresh;
    }
    (*e).r = 0;

    edge = (*cdt).edges.add((*e).idx as usize);
    (*edge).next[D2D_EDGE_NEXT_ORIGIN as usize] = *e;
    d2d_cdt_edge_tor(&raw mut (*edge).next[D2D_EDGE_NEXT_ROT as usize], e);
    d2d_cdt_edge_sym(&raw mut (*edge).next[D2D_EDGE_NEXT_SYM as usize], e);
    d2d_cdt_edge_rot(&raw mut (*edge).next[D2D_EDGE_NEXT_TOR as usize], e);
    (*edge).flags = 0;

    return TRUE as BOOL;
}

unsafe extern "C" fn d2d_cdt_destroy_edge(cdt: *mut d2d_cdt, e: *const d2d_cdt_edge_ref) {
    let mut next: d2d_cdt_edge_ref = d2d_cdt_edge_ref {
        idx: 0,
        r: D2D_EDGE_NEXT_ORIGIN,
    };
    let mut sym: d2d_cdt_edge_ref = d2d_cdt_edge_ref {
        idx: 0,
        r: D2D_EDGE_NEXT_ORIGIN,
    };
    let mut prev: d2d_cdt_edge_ref = d2d_cdt_edge_ref {
        idx: 0,
        r: D2D_EDGE_NEXT_ORIGIN,
    };
    d2d_cdt_edge_next_origin(cdt, core::ptr::addr_of_mut!(next), e);
    if next.idx != (*e).idx || next.r as ::core::ffi::c_uint != (*e).r as ::core::ffi::c_uint {
        d2d_cdt_edge_prev_origin(cdt, core::ptr::addr_of_mut!(prev), e);
        d2d_cdt_splice(cdt, e, core::ptr::addr_of_mut!(prev));
    }
    d2d_cdt_edge_sym(core::ptr::addr_of_mut!(sym), e);
    d2d_cdt_edge_next_origin(cdt, core::ptr::addr_of_mut!(next), core::ptr::addr_of_mut!(sym));
    if next.idx != sym.idx || next.r as ::core::ffi::c_uint != sym.r as ::core::ffi::c_uint {
        d2d_cdt_edge_prev_origin(cdt, core::ptr::addr_of_mut!(prev), core::ptr::addr_of_mut!(sym));
        d2d_cdt_splice(cdt, core::ptr::addr_of_mut!(sym), core::ptr::addr_of_mut!(prev));
    }
    (*(*cdt).edges.offset((*e).idx as isize)).flags |= D2D_CDT_EDGE_FLAG_FREED;
    (*(*cdt).edges.offset((*e).idx as isize)).next
        [D2D_EDGE_NEXT_ORIGIN as ::core::ffi::c_int as usize]
        .idx = (*cdt).free_edge;
    (*cdt).free_edge = (*e).idx;
}

unsafe extern "C" fn d2d_cdt_connect(cdt: *mut d2d_cdt, e: *mut d2d_cdt_edge_ref, a: *const d2d_cdt_edge_ref, b: *const d2d_cdt_edge_ref) -> BOOL {
    let mut tmp: d2d_cdt_edge_ref = d2d_cdt_edge_ref {
        idx: 0,
        r: D2D_EDGE_NEXT_ORIGIN,
    };

    if d2d_cdt_create_edge(cdt, e) == 0 { // C: !d2d_cdt_create_edge(...)
        return (FALSE) as BOOL;
    }
    d2d_cdt_edge_set_origin(cdt, e, d2d_cdt_edge_destination(cdt, a));
    d2d_cdt_edge_set_destination(cdt, e, d2d_cdt_edge_origin(cdt, b));
    d2d_cdt_edge_next_left(cdt, core::ptr::addr_of_mut!(tmp), a);
    d2d_cdt_splice(cdt, e, core::ptr::addr_of_mut!(tmp));
    d2d_cdt_edge_sym(core::ptr::addr_of_mut!(tmp), e);
    d2d_cdt_splice(cdt, core::ptr::addr_of_mut!(tmp), b);

    return (TRUE) as BOOL;
}

unsafe extern "C" fn d2d_cdt_merge(
    cdt: *mut d2d_cdt,
    left_outer: *mut d2d_cdt_edge_ref,
    left_inner: *mut d2d_cdt_edge_ref,
    right_inner: *mut d2d_cdt_edge_ref,
    right_outer: *mut d2d_cdt_edge_ref,
) -> BOOL {
    let mut base_edge: d2d_cdt_edge_ref = d2d_cdt_edge_ref {
        idx: 0,
        r: D2D_EDGE_NEXT_ORIGIN,
    };
    let mut tmp: d2d_cdt_edge_ref = d2d_cdt_edge_ref {
        idx: 0,
        r: D2D_EDGE_NEXT_ORIGIN,
    };

    /* Create the base edge between both parts. */
    loop {
        if d2d_cdt_leftof(cdt, d2d_cdt_edge_origin(cdt, right_inner), left_inner) != 0 {
            d2d_cdt_edge_next_left(cdt, left_inner, left_inner);
        } else if d2d_cdt_rightof(cdt, d2d_cdt_edge_origin(cdt, left_inner), right_inner) != 0 {
            d2d_cdt_edge_sym(core::ptr::addr_of_mut!(tmp), right_inner);
            d2d_cdt_edge_next_origin(cdt, right_inner, core::ptr::addr_of_mut!(tmp));
        } else {
            break;
        }
    }

    d2d_cdt_edge_sym(core::ptr::addr_of_mut!(tmp), right_inner);
    if d2d_cdt_connect(
        cdt,
        core::ptr::addr_of_mut!(base_edge),
        core::ptr::addr_of_mut!(tmp),
        left_inner,
    ) == 0
    {
        return (FALSE) as BOOL;
    }
    if d2d_cdt_edge_origin(cdt, left_inner) == d2d_cdt_edge_origin(cdt, left_outer) {
        d2d_cdt_edge_sym(left_outer, core::ptr::addr_of_mut!(base_edge));
    }
    if d2d_cdt_edge_origin(cdt, right_inner) == d2d_cdt_edge_origin(cdt, right_outer) {
        *right_outer = base_edge;
    }

    loop {
        let mut left_candidate: d2d_cdt_edge_ref = d2d_cdt_edge_ref {
            idx: 0,
            r: D2D_EDGE_NEXT_ORIGIN,
        };
        let mut right_candidate: d2d_cdt_edge_ref = d2d_cdt_edge_ref {
            idx: 0,
            r: D2D_EDGE_NEXT_ORIGIN,
        };
        let mut sym_base_edge: d2d_cdt_edge_ref = d2d_cdt_edge_ref {
            idx: 0,
            r: D2D_EDGE_NEXT_ORIGIN,
        };
        let mut left_valid: BOOL = 0;
        let mut right_valid: BOOL = 0;

        /* Find the left candidate. */
        d2d_cdt_edge_sym(
            core::ptr::addr_of_mut!(sym_base_edge),
            core::ptr::addr_of_mut!(base_edge),
        );
        d2d_cdt_edge_next_origin(
            cdt,
            core::ptr::addr_of_mut!(left_candidate),
            core::ptr::addr_of_mut!(sym_base_edge),
        );
        left_valid = d2d_cdt_leftof(
            cdt,
            d2d_cdt_edge_destination(cdt, core::ptr::addr_of_mut!(left_candidate)),
            core::ptr::addr_of_mut!(sym_base_edge),
        );
        if left_valid != 0 {
            d2d_cdt_edge_next_origin(
                cdt,
                core::ptr::addr_of_mut!(tmp),
                core::ptr::addr_of_mut!(left_candidate),
            );
            while d2d_cdt_edge_destination(cdt, core::ptr::addr_of_mut!(tmp))
                != d2d_cdt_edge_destination(cdt, core::ptr::addr_of_mut!(sym_base_edge))
                && d2d_cdt_incircle(
                    cdt,
                    d2d_cdt_edge_origin(cdt, core::ptr::addr_of_mut!(sym_base_edge)),
                    d2d_cdt_edge_destination(cdt, core::ptr::addr_of_mut!(sym_base_edge)),
                    d2d_cdt_edge_destination(cdt, core::ptr::addr_of_mut!(left_candidate)),
                    d2d_cdt_edge_destination(cdt, core::ptr::addr_of_mut!(tmp)),
                ) != 0
            {
                d2d_cdt_destroy_edge(cdt, core::ptr::addr_of_mut!(left_candidate));
                left_candidate = tmp;
                d2d_cdt_edge_next_origin(
                    cdt,
                    core::ptr::addr_of_mut!(tmp),
                    core::ptr::addr_of_mut!(left_candidate),
                );
            }
        }
        d2d_cdt_edge_sym(
            core::ptr::addr_of_mut!(left_candidate),
            core::ptr::addr_of_mut!(left_candidate),
        );

        /* Find the right candidate. */
        d2d_cdt_edge_prev_origin(
            cdt,
            core::ptr::addr_of_mut!(right_candidate),
            core::ptr::addr_of_mut!(base_edge),
        );
        right_valid = d2d_cdt_rightof(
            cdt,
            d2d_cdt_edge_destination(cdt, core::ptr::addr_of_mut!(right_candidate)),
            core::ptr::addr_of_mut!(base_edge),
        );
        if right_valid != 0 {
            d2d_cdt_edge_prev_origin(
                cdt,
                core::ptr::addr_of_mut!(tmp),
                core::ptr::addr_of_mut!(right_candidate),
            );
            while d2d_cdt_edge_destination(cdt, core::ptr::addr_of_mut!(tmp))
                != d2d_cdt_edge_destination(cdt, core::ptr::addr_of_mut!(base_edge))
                && d2d_cdt_incircle(
                    cdt,
                    d2d_cdt_edge_origin(cdt, core::ptr::addr_of_mut!(sym_base_edge)),
                    d2d_cdt_edge_destination(cdt, core::ptr::addr_of_mut!(sym_base_edge)),
                    d2d_cdt_edge_destination(cdt, core::ptr::addr_of_mut!(right_candidate)),
                    d2d_cdt_edge_destination(cdt, core::ptr::addr_of_mut!(tmp)),
                ) != 0
            {
                d2d_cdt_destroy_edge(cdt, core::ptr::addr_of_mut!(right_candidate));
                right_candidate = tmp;
                d2d_cdt_edge_prev_origin(
                    cdt,
                    core::ptr::addr_of_mut!(tmp),
                    core::ptr::addr_of_mut!(right_candidate),
                );
            }
        }

        if left_valid == 0 && right_valid == 0 {
            break;
        }

        /* Connect the appropriate candidate with the base edge. */
        if left_valid == 0
            || (right_valid != 0
                && d2d_cdt_incircle(
                    cdt,
                    d2d_cdt_edge_origin(cdt, core::ptr::addr_of_mut!(left_candidate)),
                    d2d_cdt_edge_destination(cdt, core::ptr::addr_of_mut!(left_candidate)),
                    d2d_cdt_edge_origin(cdt, core::ptr::addr_of_mut!(right_candidate)),
                    d2d_cdt_edge_destination(cdt, core::ptr::addr_of_mut!(right_candidate)),
                ) != 0)
        {
            if d2d_cdt_connect(
                cdt,
                core::ptr::addr_of_mut!(base_edge),
                core::ptr::addr_of_mut!(right_candidate),
                core::ptr::addr_of_mut!(sym_base_edge),
            ) == 0
            {
                return (FALSE) as BOOL;
            }
        } else {
            if d2d_cdt_connect(
                cdt,
                core::ptr::addr_of_mut!(base_edge),
                core::ptr::addr_of_mut!(sym_base_edge),
                core::ptr::addr_of_mut!(left_candidate),
            ) == 0
            {
                return (FALSE) as BOOL;
            }
        }
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn d2d_cdt_triangulate(
    cdt: *mut d2d_cdt,
    start_vertex: size_t,
    vertex_count: size_t,
    left_edge: *mut d2d_cdt_edge_ref,
    right_edge: *mut d2d_cdt_edge_ref,
) -> BOOL {
    let mut left_inner: d2d_cdt_edge_ref = d2d_cdt_edge_ref {
        idx: 0,
        r: D2D_EDGE_NEXT_ORIGIN,
    };
    let mut left_outer: d2d_cdt_edge_ref = d2d_cdt_edge_ref {
        idx: 0,
        r: D2D_EDGE_NEXT_ORIGIN,
    };
    let mut right_inner: d2d_cdt_edge_ref = d2d_cdt_edge_ref {
        idx: 0,
        r: D2D_EDGE_NEXT_ORIGIN,
    };
    let mut right_outer: d2d_cdt_edge_ref = d2d_cdt_edge_ref {
        idx: 0,
        r: D2D_EDGE_NEXT_ORIGIN,
    };
    let mut tmp: d2d_cdt_edge_ref = d2d_cdt_edge_ref {
        idx: 0,
        r: D2D_EDGE_NEXT_ORIGIN,
    };
    let mut cut: size_t = 0;

    /* Only two vertices, create a single edge. */
    if vertex_count == 2 {
        let mut a: d2d_cdt_edge_ref = d2d_cdt_edge_ref {
            idx: 0,
            r: D2D_EDGE_NEXT_ORIGIN,
        };

        if d2d_cdt_create_edge(cdt, &raw mut a) == 0 {
            return (FALSE) as BOOL;
        }
        d2d_cdt_edge_set_origin(cdt, &raw mut a, start_vertex);
        d2d_cdt_edge_set_destination(cdt, &raw mut a, start_vertex.wrapping_add(1));

        *left_edge = a;
        d2d_cdt_edge_sym(right_edge, &raw mut a);

        return (TRUE) as BOOL;
    }

    /* Three vertices, create a triangle. */
    if vertex_count == 3 {
        let mut a: d2d_cdt_edge_ref = d2d_cdt_edge_ref {
            idx: 0,
            r: D2D_EDGE_NEXT_ORIGIN,
        };
        let mut b: d2d_cdt_edge_ref = d2d_cdt_edge_ref {
            idx: 0,
            r: D2D_EDGE_NEXT_ORIGIN,
        };
        let mut c: d2d_cdt_edge_ref = d2d_cdt_edge_ref {
            idx: 0,
            r: D2D_EDGE_NEXT_ORIGIN,
        };
        let mut det: f32 = 0.0;

        if d2d_cdt_create_edge(cdt, &raw mut a) == 0 {
            return (FALSE) as BOOL;
        }
        if d2d_cdt_create_edge(cdt, &raw mut b) == 0 {
            return (FALSE) as BOOL;
        }
        d2d_cdt_edge_sym(&raw mut tmp, &raw mut a);
        d2d_cdt_splice(cdt, &raw mut tmp, &raw mut b);

        d2d_cdt_edge_set_origin(cdt, &raw mut a, start_vertex);
        d2d_cdt_edge_set_destination(cdt, &raw mut a, start_vertex.wrapping_add(1));
        d2d_cdt_edge_set_origin(cdt, &raw mut b, start_vertex.wrapping_add(1));
        d2d_cdt_edge_set_destination(cdt, &raw mut b, start_vertex.wrapping_add(2));

        det = d2d_cdt_ccw(
            cdt,
            start_vertex,
            start_vertex.wrapping_add(1),
            start_vertex.wrapping_add(2),
        );
        if det != 0.0f32 && d2d_cdt_connect(cdt, &raw mut c, &raw mut b, &raw mut a) == 0 {
            return (FALSE) as BOOL;
        }

        if det < 0.0f32 {
            d2d_cdt_edge_sym(left_edge, &raw mut c);
            *right_edge = c;
        } else {
            *left_edge = a;
            d2d_cdt_edge_sym(right_edge, &raw mut b);
        }

        return (TRUE) as BOOL;
    }

    /* More than three vertices, divide. */
    cut = vertex_count.wrapping_div(2);
    if d2d_cdt_triangulate(
        cdt,
        start_vertex,
        cut,
        &raw mut left_outer,
        &raw mut left_inner,
    ) == 0
    {
        return (FALSE) as BOOL;
    }
    if d2d_cdt_triangulate(
        cdt,
        start_vertex.wrapping_add(cut),
        vertex_count.wrapping_sub(cut),
        &raw mut right_inner,
        &raw mut right_outer,
    ) == 0
    {
        return (FALSE) as BOOL;
    }
    /* Merge the left and right parts. */
    if d2d_cdt_merge(
        cdt,
        &raw mut left_outer,
        &raw mut left_inner,
        &raw mut right_inner,
        &raw mut right_outer,
    ) == 0
    {
        return (FALSE) as BOOL;
    }

    *left_edge = left_outer;
    *right_edge = right_outer;
    return (TRUE) as BOOL;
}

unsafe extern "C" fn d2d_cdt_compare_vertices(a: *const core::ffi::c_void, b: *const core::ffi::c_void) -> i32 {
    let p0: *const D2D1_POINT_2F = a as *const D2D1_POINT_2F;
    let p1: *const D2D1_POINT_2F = b as *const D2D1_POINT_2F;
    let mut diff: f32 = (*p0).x - (*p1).x;

    if diff == 0.0f32 {
        diff = (*p0).y - (*p1).y;
    }

    return if diff == 0.0f32 { 0 } else if diff > 0.0f32 { 1 } else { -1 };
}

unsafe extern "C" fn d2d_path_geometry_point_inside(
    geometry: *const d2d_geometry,
    probe: *const D2D1_POINT_2F,
    triangles_only: BOOL,
) -> BOOL {
    let mut p0: *const D2D1_POINT_2F = core::ptr::null::<D2D1_POINT_2F>();
    let mut p1: *const D2D1_POINT_2F = core::ptr::null::<D2D1_POINT_2F>();
    let mut v_p: D2D1_POINT_2F = D2D_POINT_2F { x: 0., y: 0. };
    let mut v_probe: D2D1_POINT_2F = D2D_POINT_2F { x: 0., y: 0. };
    let mut score: ::core::ffi::c_uint = 0;
    let mut i: size_t = 0;
    let mut j: size_t = 0;
    let mut last: size_t = 0;
    i = 0;
    score = 0;
    while i < (*geometry).u.path.figure_count {
        let figure: *const d2d_figure =
            (*geometry).u.path.figures.offset(i as isize) as *const d2d_figure;
        if !((*probe).x < (*figure).bounds.left
            || (*probe).x > (*figure).bounds.right
            || (*probe).y < (*figure).bounds.top
            || (*probe).y > (*figure).bounds.bottom)
        {
            last = (*figure).vertex_count.wrapping_sub(1);
            if triangles_only == 0 {
                while last != 0
                    && *(*figure).vertex_types.offset(last as isize) as ::core::ffi::c_uint
                        == D2D_VERTEX_TYPE_NONE as ::core::ffi::c_uint
                {
                    last = last.wrapping_sub(1);
                }
            }
            p0 = (*figure).vertices.offset(last as isize) as *const D2D1_POINT_2F;
            j = 0;
            while j <= last {
                if !(triangles_only == 0
                    && *(*figure).vertex_types.offset(j as isize) as ::core::ffi::c_uint
                        == D2D_VERTEX_TYPE_NONE as ::core::ffi::c_uint)
                {
                    p1 = (*figure).vertices.offset(j as isize) as *const D2D1_POINT_2F;
                    d2d_point_subtract(&raw mut v_p, p1, p0);
                    d2d_point_subtract(&raw mut v_probe, probe, p0);
                    if ((*probe).y < (*p0).y) as ::core::ffi::c_int
                        != ((*probe).y < (*p1).y) as ::core::ffi::c_int
                        && v_probe.x < v_p.x * (v_probe.y / v_p.y)
                    {
                        if (*geometry).u.path.fill_mode as ::core::ffi::c_uint
                            == D2D1_FILL_MODE_ALTERNATE as ::core::ffi::c_uint
                            || (*probe).y < (*p0).y
                        {
                            score = score.wrapping_add(1);
                        } else {
                            score = score.wrapping_sub(1);
                        }
                    }
                    p0 = p1;
                }
                j = j.wrapping_add(1);
            }
        }
        i = i.wrapping_add(1);
    }
    return (if (*geometry).u.path.fill_mode as ::core::ffi::c_uint
        == D2D1_FILL_MODE_ALTERNATE as ::core::ffi::c_uint
    {
        score & 1
    } else {
        score
    }) as BOOL;
}

unsafe extern "C" fn d2d_path_geometry_add_fill_face(geometry: *mut d2d_geometry, cdt: *const d2d_cdt, base_edge: *const d2d_cdt_edge_ref) -> BOOL {
    let mut tmp: d2d_cdt_edge_ref = d2d_cdt_edge_ref { idx: 0, r: D2D_EDGE_NEXT_ORIGIN };
    let mut face: *mut d2d_face = core::ptr::null_mut();
    let mut probe: D2D1_POINT_2F = D2D1_POINT_2F { x: 0.0, y: 0.0 };

    if ((*(*cdt).edges.add((*base_edge).idx)).flags & D2D_CDT_EDGE_FLAG_VISITED!((*base_edge).r)) != 0 {
        return (TRUE) as BOOL;
    }

    if d2d_array_reserve(
        core::ptr::addr_of_mut!((*geometry).fill.faces) as *mut *mut ::core::ffi::c_void,
        core::ptr::addr_of_mut!((*geometry).fill.faces_size),
        (*geometry).fill.face_count.wrapping_add(1 as size_t),
        core::mem::size_of::<d2d_face>() as size_t,
    ) == 0
    {
        ERR!("Failed to grow faces array.\n");
        return (FALSE) as BOOL;
    }

    face = (*geometry).fill.faces.add((*geometry).fill.face_count) as *mut d2d_face;

    /* It may seem tempting to use the center of the face as probe origin, but
     * multiplying by powers of two works much better for preserving accuracy. */

    tmp = *base_edge;
    (*(*cdt).edges.add(tmp.idx)).flags |= D2D_CDT_EDGE_FLAG_VISITED!(tmp.r);
    (*face).v[0 as usize] = d2d_cdt_edge_origin(cdt, core::ptr::addr_of_mut!(tmp)) as UINT16;
    probe.x = (*(*cdt).vertices.add(d2d_cdt_edge_origin(cdt, core::ptr::addr_of_mut!(tmp)))).x * 0.25f32;
    probe.y = (*(*cdt).vertices.add(d2d_cdt_edge_origin(cdt, core::ptr::addr_of_mut!(tmp)))).y * 0.25f32;

    d2d_cdt_edge_next_left(cdt, core::ptr::addr_of_mut!(tmp), core::ptr::addr_of_mut!(tmp));
    (*(*cdt).edges.add(tmp.idx)).flags |= D2D_CDT_EDGE_FLAG_VISITED!(tmp.r);
    (*face).v[1 as usize] = d2d_cdt_edge_origin(cdt, core::ptr::addr_of_mut!(tmp)) as UINT16;
    probe.x += (*(*cdt).vertices.add(d2d_cdt_edge_origin(cdt, core::ptr::addr_of_mut!(tmp)))).x * 0.25f32;
    probe.y += (*(*cdt).vertices.add(d2d_cdt_edge_origin(cdt, core::ptr::addr_of_mut!(tmp)))).y * 0.25f32;

    d2d_cdt_edge_next_left(cdt, core::ptr::addr_of_mut!(tmp), core::ptr::addr_of_mut!(tmp));
    (*(*cdt).edges.add(tmp.idx)).flags |= D2D_CDT_EDGE_FLAG_VISITED!(tmp.r);
    (*face).v[2 as usize] = d2d_cdt_edge_origin(cdt, core::ptr::addr_of_mut!(tmp)) as UINT16;
    probe.x += (*(*cdt).vertices.add(d2d_cdt_edge_origin(cdt, core::ptr::addr_of_mut!(tmp)))).x * 0.50f32;
    probe.y += (*(*cdt).vertices.add(d2d_cdt_edge_origin(cdt, core::ptr::addr_of_mut!(tmp)))).y * 0.50f32;

    if d2d_cdt_leftof(
        cdt,
        (*face).v[2 as usize] as size_t,
        base_edge,
    ) != 0
        && d2d_path_geometry_point_inside(geometry, core::ptr::addr_of_mut!(probe), (TRUE) as BOOL) != 0
    {
        (*geometry).fill.face_count = (*geometry).fill.face_count.wrapping_add(1);
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn d2d_cdt_generate_faces(cdt: *const d2d_cdt, geometry: *mut d2d_geometry) -> BOOL {
    let mut base_edge: d2d_cdt_edge_ref = d2d_cdt_edge_ref {
        idx: 0,
        r: 0,
    };
    let mut i: size_t = 0;
    'fail: {
        while i < (*cdt).edge_count {
            if (*(*cdt).edges.offset(i as isize)).flags & D2D_CDT_EDGE_FLAG_FREED == 0 {
                base_edge.idx = i;
                base_edge.r = 0;
                if d2d_path_geometry_add_fill_face(geometry, cdt, core::ptr::addr_of_mut!(base_edge)) == 0 {
                    break 'fail;
                }
                d2d_cdt_edge_sym(
                    core::ptr::addr_of_mut!(base_edge),
                    core::ptr::addr_of_mut!(base_edge),
                );
                if d2d_path_geometry_add_fill_face(geometry, cdt, core::ptr::addr_of_mut!(base_edge)) == 0 {
                    break 'fail;
                }
            }
            i = i.wrapping_add(1);
        }
        return (TRUE) as BOOL;
    }
    // fail:
    free((*geometry).fill.faces as *mut ::core::ffi::c_void);
    (*geometry).fill.faces = ::core::ptr::null_mut::<d2d_face>();
    (*geometry).fill.faces_size = 0;
    (*geometry).fill.face_count = 0;
    return (FALSE) as BOOL;
}

unsafe extern "C" fn d2d_cdt_fixup(cdt: *mut d2d_cdt, base_edge: *const d2d_cdt_edge_ref) -> BOOL {
    let mut candidate: d2d_cdt_edge_ref = d2d_cdt_edge_ref {
        idx: 0,
        r: D2D_EDGE_NEXT_ORIGIN,
    };
    let mut next: d2d_cdt_edge_ref = d2d_cdt_edge_ref {
        idx: 0,
        r: D2D_EDGE_NEXT_ORIGIN,
    };
    let mut new_base: d2d_cdt_edge_ref = d2d_cdt_edge_ref {
        idx: 0,
        r: D2D_EDGE_NEXT_ORIGIN,
    };
    let mut count: ::core::ffi::c_uint = 0;

    d2d_cdt_edge_next_left(cdt, core::ptr::addr_of_mut!(next), base_edge);
    if next.idx == (*base_edge).idx {
        ERR!("Degenerate face.\n");
        return (FALSE) as BOOL;
    }

    candidate = next;
    while d2d_cdt_edge_destination(cdt, core::ptr::addr_of_mut!(next))
        != d2d_cdt_edge_origin(cdt, base_edge)
    {
        if d2d_cdt_incircle(
            cdt,
            d2d_cdt_edge_origin(cdt, base_edge),
            d2d_cdt_edge_destination(cdt, base_edge),
            d2d_cdt_edge_destination(cdt, core::ptr::addr_of_mut!(candidate)),
            d2d_cdt_edge_destination(cdt, core::ptr::addr_of_mut!(next)),
        ) != 0
        {
            candidate = next;
        }
        d2d_cdt_edge_next_left(
            cdt,
            core::ptr::addr_of_mut!(next),
            core::ptr::addr_of_mut!(next),
        );
        count = count.wrapping_add(1);
    }

    if count > 1 {
        d2d_cdt_edge_next_left(
            cdt,
            core::ptr::addr_of_mut!(next),
            core::ptr::addr_of_mut!(candidate),
        );
        if d2d_cdt_edge_destination(cdt, core::ptr::addr_of_mut!(next))
            == d2d_cdt_edge_origin(cdt, base_edge)
        {
            d2d_cdt_edge_next_left(cdt, core::ptr::addr_of_mut!(next), base_edge);
        } else {
            next = *base_edge;
        }
        if d2d_cdt_connect(
            cdt,
            core::ptr::addr_of_mut!(new_base),
            core::ptr::addr_of_mut!(candidate),
            core::ptr::addr_of_mut!(next),
        ) == 0
        {
            return (FALSE) as BOOL;
        }
        if d2d_cdt_fixup(cdt, core::ptr::addr_of_mut!(new_base)) == 0 {
            return (FALSE) as BOOL;
        }
        d2d_cdt_edge_sym(
            core::ptr::addr_of_mut!(new_base),
            core::ptr::addr_of_mut!(new_base),
        );
        if d2d_cdt_fixup(cdt, core::ptr::addr_of_mut!(new_base)) == 0 {
            return (FALSE) as BOOL;
        }
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn d2d_cdt_cut_edges(cdt: *mut d2d_cdt, end_edge: *mut d2d_cdt_edge_ref, base_edge: *const d2d_cdt_edge_ref, start_vertex: size_t, end_vertex: size_t) {
    let mut next: d2d_cdt_edge_ref = d2d_cdt_edge_ref {
        idx: 0,
        r: D2D_EDGE_NEXT_ORIGIN,
    };
    let mut ccw: f32;
    d2d_cdt_edge_next_left(cdt, &raw mut next, base_edge);
    if d2d_cdt_edge_destination(cdt, &raw mut next) == end_vertex {
        *end_edge = next;
        return;
    }
    ccw = d2d_cdt_ccw(
        cdt,
        d2d_cdt_edge_destination(cdt, &raw mut next),
        end_vertex,
        start_vertex,
    );
    if ccw == 0.0f32 {
        *end_edge = next;
        return;
    }
    if ccw > 0.0f32 {
        d2d_cdt_edge_next_left(cdt, &raw mut next, &raw mut next);
    }
    d2d_cdt_edge_sym(&raw mut next, &raw mut next);
    d2d_cdt_cut_edges(cdt, end_edge, &raw mut next, start_vertex, end_vertex);
    d2d_cdt_destroy_edge(cdt, &raw mut next);
}

unsafe extern "C" fn d2d_cdt_insert_segment(
    cdt: *mut d2d_cdt,
    geometry: *mut d2d_geometry,
    origin: *const d2d_cdt_edge_ref,
    edge: *mut d2d_cdt_edge_ref,
    end_vertex: size_t,
) -> BOOL {
    let mut base_edge: d2d_cdt_edge_ref = d2d_cdt_edge_ref {
        idx: 0,
        r: D2D_EDGE_NEXT_ORIGIN,
    };
    let mut current: d2d_cdt_edge_ref = d2d_cdt_edge_ref {
        idx: 0,
        r: D2D_EDGE_NEXT_ORIGIN,
    };
    let mut new_origin: d2d_cdt_edge_ref = d2d_cdt_edge_ref {
        idx: 0,
        r: D2D_EDGE_NEXT_ORIGIN,
    };
    let mut next: d2d_cdt_edge_ref = d2d_cdt_edge_ref {
        idx: 0,
        r: D2D_EDGE_NEXT_ORIGIN,
    };
    let mut target: d2d_cdt_edge_ref = d2d_cdt_edge_ref {
        idx: 0,
        r: D2D_EDGE_NEXT_ORIGIN,
    };
    let mut current_destination: size_t = 0;
    let mut current_origin: size_t = 0;
    current = *origin;
    loop {
        d2d_cdt_edge_next_origin(cdt, core::ptr::addr_of_mut!(next), core::ptr::addr_of_mut!(current));

        current_destination = d2d_cdt_edge_destination(cdt, core::ptr::addr_of_mut!(current));
        if current_destination == end_vertex {
            d2d_cdt_edge_sym(edge, core::ptr::addr_of_mut!(current));
            return (TRUE) as BOOL;
        }

        current_origin = d2d_cdt_edge_origin(cdt, core::ptr::addr_of_mut!(current));
        if d2d_cdt_ccw(cdt, end_vertex, current_origin, current_destination) == 0.0f32
            && ((*(*cdt).vertices.offset(current_destination as isize)).x
                > (*(*cdt).vertices.offset(current_origin as isize)).x)
                as ::core::ffi::c_int
                == ((*(*cdt).vertices.offset(end_vertex as isize)).x
                    > (*(*cdt).vertices.offset(current_origin as isize)).x)
                    as ::core::ffi::c_int
            && ((*(*cdt).vertices.offset(current_destination as isize)).y
                > (*(*cdt).vertices.offset(current_origin as isize)).y)
                as ::core::ffi::c_int
                == ((*(*cdt).vertices.offset(end_vertex as isize)).y
                    > (*(*cdt).vertices.offset(current_origin as isize)).y)
                    as ::core::ffi::c_int
        {
            d2d_cdt_edge_sym(core::ptr::addr_of_mut!(new_origin), core::ptr::addr_of_mut!(current));
            return d2d_cdt_insert_segment(cdt, geometry, core::ptr::addr_of_mut!(new_origin), edge, end_vertex);
        }

        if d2d_cdt_rightof(cdt, end_vertex, core::ptr::addr_of_mut!(next)) != 0
            && d2d_cdt_leftof(cdt, end_vertex, core::ptr::addr_of_mut!(current)) != 0
        {
            d2d_cdt_edge_next_left(cdt, core::ptr::addr_of_mut!(base_edge), core::ptr::addr_of_mut!(current));

            d2d_cdt_edge_sym(core::ptr::addr_of_mut!(base_edge), core::ptr::addr_of_mut!(base_edge));
            d2d_cdt_cut_edges(
                cdt,
                core::ptr::addr_of_mut!(target),
                core::ptr::addr_of_mut!(base_edge),
                d2d_cdt_edge_origin(cdt, origin),
                end_vertex,
            );
            d2d_cdt_destroy_edge(cdt, core::ptr::addr_of_mut!(base_edge));

            if d2d_cdt_connect(
                cdt,
                core::ptr::addr_of_mut!(base_edge),
                core::ptr::addr_of_mut!(target),
                core::ptr::addr_of_mut!(current),
            ) == 0
            {
                return (FALSE) as BOOL;
            }
            *edge = base_edge;
            if d2d_cdt_fixup(cdt, core::ptr::addr_of_mut!(base_edge)) == 0 {
                return (FALSE) as BOOL;
            }
            d2d_cdt_edge_sym(core::ptr::addr_of_mut!(base_edge), core::ptr::addr_of_mut!(base_edge));
            if d2d_cdt_fixup(cdt, core::ptr::addr_of_mut!(base_edge)) == 0 {
                return (FALSE) as BOOL;
            }

            if d2d_cdt_edge_origin(cdt, edge) == end_vertex {
                return (TRUE) as BOOL;
            }
            new_origin = *edge;
            return d2d_cdt_insert_segment(cdt, geometry, core::ptr::addr_of_mut!(new_origin), edge, end_vertex);
        }

        if next.idx == (*origin).idx {
            ERR!("Triangle not found.\n");
            return (FALSE) as BOOL;
        }
        current = next;
    }
}

unsafe extern "C" fn d2d_cdt_insert_segments(cdt: *mut d2d_cdt, geometry: *mut d2d_geometry) -> BOOL {
    let mut start_vertex: size_t = 0;
    let mut end_vertex: size_t = 0;
    let mut i: size_t = 0;
    let mut j: size_t = 0;
    let mut k: size_t = 0;
    let mut edge: d2d_cdt_edge_ref = d2d_cdt_edge_ref {
        idx: 0,
        r: D2D_EDGE_NEXT_ORIGIN,
    };
    let mut new_edge: d2d_cdt_edge_ref = d2d_cdt_edge_ref {
        idx: 0,
        r: D2D_EDGE_NEXT_ORIGIN,
    };
    let mut figure: *const d2d_figure = core::ptr::null::<d2d_figure>();
    let mut p: *const D2D1_POINT_2F = core::ptr::null::<D2D1_POINT_2F>();
    let mut found: BOOL = 0;

    i = 0;
    while i < (*geometry).u.path.figure_count {
        figure = (*geometry).u.path.figures.offset(i as isize);
        if !((*figure).flags & D2D_FIGURE_FLAG_HOLLOW != 0) {
            if !((*figure).vertex_count < 2) {
                p = bsearch(
                    (*figure)
                        .vertices
                        .offset(((*figure).vertex_count - 1) as isize)
                        as *const core::ffi::c_void,
                    (*cdt).vertices as *const core::ffi::c_void,
                    (*geometry).fill.vertex_count,
                    core::mem::size_of::<D2D1_POINT_2F>() as size_t,
                    Some(
                        d2d_cdt_compare_vertices
                            as unsafe extern "C" fn(
                                *const core::ffi::c_void,
                                *const core::ffi::c_void,
                            ) -> core::ffi::c_int,
                    ),
                ) as *const D2D1_POINT_2F;
                start_vertex = p.offset_from((*cdt).vertices) as size_t;

                k = 0;
                found = (FALSE) as BOOL;
                while k < (*cdt).edge_count {
                    if !((*(*cdt).edges.offset(k as isize)).flags & D2D_CDT_EDGE_FLAG_FREED != 0) {
                        edge.idx = k;
                        edge.r = 0;

                        if d2d_cdt_edge_origin(cdt, core::ptr::addr_of_mut!(edge)) == start_vertex {
                            found = (TRUE) as BOOL;
                            break;
                        } else {
                            d2d_cdt_edge_sym(
                                core::ptr::addr_of_mut!(edge),
                                core::ptr::addr_of_mut!(edge),
                            );
                            if d2d_cdt_edge_origin(cdt, core::ptr::addr_of_mut!(edge)) == start_vertex {
                                found = (TRUE) as BOOL;
                                break;
                            }
                        }
                    }
                    k += 1;
                }

                if found == 0 {
                    ERR!("Edge not found.\n");
                    return (FALSE) as BOOL;
                }

                j = 0;
                while j < (*figure).vertex_count {
                    p = bsearch(
                        (*figure).vertices.offset(j as isize) as *const core::ffi::c_void,
                        (*cdt).vertices as *const core::ffi::c_void,
                        (*geometry).fill.vertex_count,
                        core::mem::size_of::<D2D1_POINT_2F>() as size_t,
                        Some(
                            d2d_cdt_compare_vertices
                                as unsafe extern "C" fn(
                                    *const core::ffi::c_void,
                                    *const core::ffi::c_void,
                                ) -> core::ffi::c_int,
                        ),
                    ) as *const D2D1_POINT_2F;
                    end_vertex = p.offset_from((*cdt).vertices) as size_t;

                    if !(start_vertex == end_vertex) {
                        if d2d_cdt_insert_segment(
                            cdt,
                            geometry,
                            core::ptr::addr_of_mut!(edge),
                            core::ptr::addr_of_mut!(new_edge),
                            end_vertex,
                        ) == 0
                        {
                            return (FALSE) as BOOL;
                        }
                        edge = new_edge;
                    }
                    start_vertex = end_vertex;
                    j += 1;
                }
            }
        }
        i += 1;
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn d2d_geometry_intersections_add(
    i: *mut d2d_geometry_intersections,
    segment_idx: *const d2d_segment_idx,
    t: f32,
    p: D2D1_POINT_2F,
) -> BOOL {
    let mut intersection: *mut d2d_geometry_intersection;

    if d2d_array_reserve(
        core::ptr::addr_of_mut!((*i).intersections) as *mut *mut core::ffi::c_void,
        core::ptr::addr_of_mut!((*i).intersections_size),
        (*i).intersection_count.wrapping_add(1 as size_t),
        core::mem::size_of::<d2d_geometry_intersection>() as size_t,
    ) == 0
    {
        ERR!("Failed to grow intersections array.\n");
        return (FALSE) as BOOL;
    }

    let fresh26 = (*i).intersection_count;
    (*i).intersection_count = (*i).intersection_count.wrapping_add(1);
    intersection = (*i).intersections.offset(fresh26 as isize);
    (*intersection).figure_idx = (*segment_idx).figure_idx;
    (*intersection).vertex_idx = (*segment_idx).vertex_idx;
    (*intersection).control_idx = (*segment_idx).control_idx;
    (*intersection).t = t;
    (*intersection).p = p;

    return (TRUE) as BOOL;
}

unsafe extern "C" fn d2d_geometry_intersections_compare(
    a: *const ::core::ffi::c_void,
    b: *const ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let i0: *const d2d_geometry_intersection = a as *const d2d_geometry_intersection;
    let i1: *const d2d_geometry_intersection = b as *const d2d_geometry_intersection;
    if (*i0).figure_idx != (*i1).figure_idx {
        return (*i0).figure_idx.wrapping_sub((*i1).figure_idx) as ::core::ffi::c_int;
    }
    if (*i0).vertex_idx != (*i1).vertex_idx {
        return (*i0).vertex_idx.wrapping_sub((*i1).vertex_idx) as ::core::ffi::c_int;
    }
    if (*i0).t != (*i1).t {
        return if (*i0).t > (*i1).t {
            1 as ::core::ffi::c_int
        } else {
            -(1 as ::core::ffi::c_int)
        };
    }
    return 0 as ::core::ffi::c_int;
}

unsafe extern "C" fn d2d_geometry_intersect_line_line(
    mut geometry: *mut d2d_geometry,
    mut intersections: *mut d2d_geometry_intersections,
    mut idx_p: *const d2d_segment_idx,
    mut idx_q: *const d2d_segment_idx,
) -> BOOL {
    let mut v_p: D2D1_POINT_2F = D2D1_POINT_2F { x: 0.0f32, y: 0.0f32 };
    let mut v_q: D2D1_POINT_2F = D2D1_POINT_2F { x: 0.0f32, y: 0.0f32 };
    let mut v_qp: D2D1_POINT_2F = D2D1_POINT_2F { x: 0.0f32, y: 0.0f32 };
    let mut intersection: D2D1_POINT_2F = D2D1_POINT_2F { x: 0.0f32, y: 0.0f32 };
    let mut p: [*const D2D1_POINT_2F; 2] =
        [core::ptr::null::<D2D1_POINT_2F>(); 2];
    let mut q: [*const D2D1_POINT_2F; 2] =
        [core::ptr::null::<D2D1_POINT_2F>(); 2];
    let mut figure: *const d2d_figure = core::ptr::null::<d2d_figure>();
    let mut s: f32 = 0.0f32;
    let mut t: f32 = 0.0f32;
    let mut det: f32 = 0.0f32;
    let mut next: size_t = 0;

    figure = (*geometry)
        .u
        .path
        .figures
        .offset((*idx_p).figure_idx as isize) as *const d2d_figure;
    p[0] =
        (*figure).vertices.offset((*idx_p).vertex_idx as isize) as *const D2D1_POINT_2F;
    next = (*idx_p).vertex_idx.wrapping_add(1);
    if next == (*figure).vertex_count {
        next = 0;
    }
    p[1] =
        (*figure).vertices.offset(next as isize) as *const D2D1_POINT_2F;

    figure = (*geometry)
        .u
        .path
        .figures
        .offset((*idx_q).figure_idx as isize) as *const d2d_figure;
    q[0] =
        (*figure).vertices.offset((*idx_q).vertex_idx as isize) as *const D2D1_POINT_2F;
    next = (*idx_q).vertex_idx.wrapping_add(1);
    if next == (*figure).vertex_count {
        next = 0;
    }
    q[1] =
        (*figure).vertices.offset(next as isize) as *const D2D1_POINT_2F;

    d2d_point_subtract(
        core::ptr::addr_of_mut!(v_p),
        p[1],
        p[0],
    );
    d2d_point_subtract(
        core::ptr::addr_of_mut!(v_q),
        q[1],
        q[0],
    );
    d2d_point_subtract(
        core::ptr::addr_of_mut!(v_qp),
        p[0],
        q[0],
    );

    det = v_p.x * v_q.y - v_p.y * v_q.x;
    if det == 0.0f32 {
        return (TRUE) as BOOL;
    }

    s = (v_q.x * v_qp.y - v_q.y * v_qp.x) / det;
    t = (v_p.x * v_qp.y - v_p.y * v_qp.x) / det;

    if s < 0.0f32 || s > 1.0f32 || t < 0.0f32 || t > 1.0f32 {
        return (TRUE) as BOOL;
    }

    intersection.x = (*p[0]).x + v_p.x * s;
    intersection.y = (*p[0]).y + v_p.y * s;

    if s > 0.0f32
        && s < 1.0f32
        && d2d_geometry_intersections_add(intersections, idx_p, s, intersection) == 0
    {
        return (FALSE) as BOOL;
    }

    if t > 0.0f32
        && t < 1.0f32
        && d2d_geometry_intersections_add(intersections, idx_q, t, intersection) == 0
    {
        return (FALSE) as BOOL;
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn d2d_geometry_add_bezier_line_intersections(
    geometry: *mut d2d_geometry,
    intersections: *mut d2d_geometry_intersections,
    idx_p: *const d2d_segment_idx,
    p: *mut *const D2D1_POINT_2F,
    idx_q: *const d2d_segment_idx,
    q: *mut *const D2D1_POINT_2F,
    s: ::core::ffi::c_float,
) -> BOOL {
    let mut intersection: D2D1_POINT_2F = D2D_POINT_2F { x: 0., y: 0. };
    let mut t: ::core::ffi::c_float = 0.;
    d2d_point_calculate_bezier(
        core::ptr::addr_of_mut!(intersection),
        *p.offset(0 as isize),
        *p.offset(1 as isize),
        *p.offset(2 as isize),
        s,
    );
    if fabsf(
        (**q.offset(1 as isize)).x
            - (**q.offset(0 as isize)).x,
    ) > fabsf(
        (**q.offset(1 as isize)).y
            - (**q.offset(0 as isize)).y,
    ) {
        t = (intersection.x - (**q.offset(0 as isize)).x)
            / ((**q.offset(1 as isize)).x
                - (**q.offset(0 as isize)).x);
    } else {
        t = (intersection.y - (**q.offset(0 as isize)).y)
            / ((**q.offset(1 as isize)).y
                - (**q.offset(0 as isize)).y);
    }
    if t < 0.0f32 || t > 1.0f32 {
        return (TRUE) as BOOL;
    }
    d2d_point_lerp(
        core::ptr::addr_of_mut!(intersection),
        *q.offset(0 as isize),
        *q.offset(1 as isize),
        t,
    );
    if s > 0.0f32
        && s < 1.0f32
        && d2d_geometry_intersections_add(intersections, idx_p, s, intersection) == 0
    {
        return (FALSE) as BOOL;
    }
    if t > 0.0f32
        && t < 1.0f32
        && d2d_geometry_intersections_add(intersections, idx_q, t, intersection) == 0
    {
        return (FALSE) as BOOL;
    }
    return (TRUE) as BOOL;
}

unsafe extern "C" fn d2d_geometry_intersect_bezier_line(
    mut geometry: *mut d2d_geometry,
    mut intersections: *mut d2d_geometry_intersections,
    mut idx_p: *const d2d_segment_idx,
    mut idx_q: *const d2d_segment_idx,
) -> BOOL {
    let mut p: [*const D2D1_POINT_2F; 3] =
        [core::ptr::null::<D2D1_POINT_2F>(); 3];
    let mut q: [*const D2D1_POINT_2F; 2] =
        [core::ptr::null::<D2D1_POINT_2F>(); 2];
    let mut figure: *const d2d_figure = core::ptr::null::<d2d_figure>();
    let mut y: [f32; 3] = [0.0f32; 3];
    let mut root: f32 = 0.0f32;
    let mut theta: f32 = 0.0f32;
    let mut d: f32 = 0.0f32;
    let mut e: f32 = 0.0f32;
    let mut next: size_t = 0;

    figure = (*geometry).u.path.figures.offset((*idx_p).figure_idx as isize) as *const d2d_figure;
    p[0 as usize] =
        (*figure).vertices.offset((*idx_p).vertex_idx as isize) as *const D2D1_POINT_2F;
    p[1 as usize] =
        (*figure).bezier_controls.offset((*idx_p).control_idx as isize) as *const D2D1_POINT_2F;
    next = (*idx_p).vertex_idx.wrapping_add(1 as size_t);
    p[2 as usize] =
        (*figure).vertices.offset(next as isize) as *const D2D1_POINT_2F;

    figure = (*geometry).u.path.figures.offset((*idx_q).figure_idx as isize) as *const d2d_figure;
    q[0 as usize] =
        (*figure).vertices.offset((*idx_q).vertex_idx as isize) as *const D2D1_POINT_2F;
    next = (*idx_q).vertex_idx.wrapping_add(1 as size_t);
    if next == (*figure).vertex_count {
        next = 0 as size_t;
    }
    q[1 as usize] =
        (*figure).vertices.offset(next as isize) as *const D2D1_POINT_2F;

    /* Align the line with x-axis. */
    theta = -atan2f(
        (*q[1 as usize]).y - (*q[0 as usize]).y,
        (*q[1 as usize]).x - (*q[0 as usize]).x,
    );
    y[0 as usize] = ((*p[0 as usize]).x
        - (*q[0 as usize]).x)
        * sinf(theta)
        + ((*p[0 as usize]).y - (*q[0 as usize]).y)
            * cosf(theta);
    y[1 as usize] = ((*p[1 as usize]).x
        - (*q[0 as usize]).x)
        * sinf(theta)
        + ((*p[1 as usize]).y - (*q[0 as usize]).y)
            * cosf(theta);
    y[2 as usize] = ((*p[2 as usize]).x
        - (*q[0 as usize]).x)
        * sinf(theta)
        + ((*p[2 as usize]).y - (*q[0 as usize]).y)
            * cosf(theta);

    /* Intersect the transformed curve with the x-axis.
     *
     * f(t) = (1 - t)²P₀ + 2(1 - t)tP₁ + t²P₂
     *      = (P₀ - 2P₁ + P₂)t² + 2(P₁ - P₀)t + P₀
     *
     * a = P₀ - 2P₁ + P₂
     * b = 2(P₁ - P₀)
     * c = P₀
     *
     * f(t) = 0
     * t = (-b ± √(b² - 4ac)) / 2a
     *   = (-2(P₁ - P₀) ± √((2(P₁ - P₀))² - 4((P₀ - 2P₁ + P₂)P₀))) / 2(P₀ - 2P₁ + P₂)
     *   = (2P₀ - 2P₁ ± √(4P₀² + 4P₁² - 8P₀P₁ - 4P₀² + 8P₀P₁ - 4P₀P₂)) / (2P₀ - 4P₁ + 2P₂)
     *   = (P₀ - P₁ ± √(P₁² - P₀P₂)) / (P₀ - 2P₁ + P₂) */

    d = y[0 as usize]
        - (2 as f32) * y[1 as usize]
        + y[2 as usize];
    if d == 0.0f32 {
        /* P₀ - 2P₁ + P₂ = 0
         * f(t) = (P₀ - 2P₁ + P₂)t² + 2(P₁ - P₀)t + P₀ = 0
         * t = -P₀ / 2(P₁ - P₀) */
        root = -y[0 as usize]
            / (2.0f32
                * (y[1 as usize] - y[0 as usize]));
        if root < 0.0f32 || root > 1.0f32 {
            return (TRUE) as BOOL;
        }

        return d2d_geometry_add_bezier_line_intersections(
            geometry,
            intersections,
            idx_p,
            &raw mut p as *mut *const D2D1_POINT_2F,
            idx_q,
            &raw mut q as *mut *const D2D1_POINT_2F,
            root,
        );
    }

    e = y[1 as usize] * y[1 as usize]
        - y[0 as usize] * y[2 as usize];
    if e < 0.0f32 {
        return (TRUE) as BOOL;
    }

    root = (y[0 as usize] - y[1 as usize]
        + sqrtf(e))
        / d;
    if root >= 0.0f32
        && root <= 1.0f32
        && d2d_geometry_add_bezier_line_intersections(
            geometry,
            intersections,
            idx_p,
            &raw mut p as *mut *const D2D1_POINT_2F,
            idx_q,
            &raw mut q as *mut *const D2D1_POINT_2F,
            root,
        ) == 0
    {
        return (FALSE) as BOOL;
    }

    root = (y[0 as usize] - y[1 as usize]
        - sqrtf(e))
        / d;
    if root >= 0.0f32
        && root <= 1.0f32
        && d2d_geometry_add_bezier_line_intersections(
            geometry,
            intersections,
            idx_p,
            &raw mut p as *mut *const D2D1_POINT_2F,
            idx_q,
            &raw mut q as *mut *const D2D1_POINT_2F,
            root,
        ) == 0
    {
        return (FALSE) as BOOL;
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn d2d_geometry_intersect_bezier_bezier(
    mut geometry: *mut d2d_geometry,
    mut intersections: *mut d2d_geometry_intersections,
    mut idx_p: *const d2d_segment_idx,
    mut start_p: ::core::ffi::c_float,
    mut end_p: ::core::ffi::c_float,
    mut idx_q: *const d2d_segment_idx,
    mut start_q: ::core::ffi::c_float,
    mut end_q: ::core::ffi::c_float,
) -> BOOL {
    let mut p: [*const D2D1_POINT_2F; 3 as usize] =
        [::core::ptr::null::<D2D1_POINT_2F>(); 3 as usize];
    let mut q: [*const D2D1_POINT_2F; 3 as usize] =
        [::core::ptr::null::<D2D1_POINT_2F>(); 3 as usize];
    let mut figure: *const d2d_figure = ::core::ptr::null::<d2d_figure>();
    let mut p_bounds: D2D_RECT_F = D2D_RECT_F {
        left: 0.,
        top: 0.,
        right: 0.,
        bottom: 0.,
    };
    let mut q_bounds: D2D_RECT_F = D2D_RECT_F {
        left: 0.,
        top: 0.,
        right: 0.,
        bottom: 0.,
    };
    let mut intersection: D2D1_POINT_2F = D2D_POINT_2F { x: 0., y: 0. };
    let mut centre_p: ::core::ffi::c_float = 0.;
    let mut centre_q: ::core::ffi::c_float = 0.;
    let mut next: size_t = 0;
    figure = (*geometry)
        .u
        .path
        .figures
        .offset((*idx_p).figure_idx as isize) as *mut d2d_figure;
    p[0 as usize] =
        (*figure).vertices.offset((*idx_p).vertex_idx as isize) as *mut D2D1_POINT_2F;
    p[1 as usize] = (*figure)
        .bezier_controls
        .offset((*idx_p).control_idx as isize)
        as *mut D2D1_POINT_2F;
    next = (*idx_p).vertex_idx.wrapping_add(1 as size_t);
    p[2 as usize] =
        (*figure).vertices.offset(next as isize) as *mut D2D1_POINT_2F;
    figure = (*geometry)
        .u
        .path
        .figures
        .offset((*idx_q).figure_idx as isize) as *mut d2d_figure;
    q[0 as usize] =
        (*figure).vertices.offset((*idx_q).vertex_idx as isize) as *mut D2D1_POINT_2F;
    q[1 as usize] = (*figure)
        .bezier_controls
        .offset((*idx_q).control_idx as isize)
        as *mut D2D1_POINT_2F;
    next = (*idx_q).vertex_idx.wrapping_add(1 as size_t);
    q[2 as usize] =
        (*figure).vertices.offset(next as isize) as *mut D2D1_POINT_2F;
    d2d_rect_get_bezier_segment_bounds(
        core::ptr::addr_of_mut!(p_bounds),
        p[0 as usize],
        p[1 as usize],
        p[2 as usize],
        start_p,
        end_p,
    );
    d2d_rect_get_bezier_segment_bounds(
        core::ptr::addr_of_mut!(q_bounds),
        q[0 as usize],
        q[1 as usize],
        q[2 as usize],
        start_q,
        end_q,
    );
    if d2d_rect_check_overlap(
        core::ptr::addr_of_mut!(p_bounds),
        core::ptr::addr_of_mut!(q_bounds),
    ) == 0
    {
        return (TRUE) as BOOL;
    }
    centre_p = (start_p + end_p) / 2.0f32;
    centre_q = (start_q + end_q) / 2.0f32;
    if end_p - start_p < 1e-3f32 {
        d2d_point_calculate_bezier(
            core::ptr::addr_of_mut!(intersection),
            p[0 as usize],
            p[1 as usize],
            p[2 as usize],
            centre_p,
        );
        if start_p > 0.0f32
            && end_p < 1.0f32
            && d2d_geometry_intersections_add(intersections, idx_p, centre_p, intersection) == 0
        {
            return (FALSE) as BOOL;
        }
        if start_q > 0.0f32
            && end_q < 1.0f32
            && d2d_geometry_intersections_add(intersections, idx_q, centre_q, intersection) == 0
        {
            return (FALSE) as BOOL;
        }
        return (TRUE) as BOOL;
    }
    if d2d_geometry_intersect_bezier_bezier(
        geometry,
        intersections,
        idx_p,
        start_p,
        centre_p,
        idx_q,
        start_q,
        centre_q,
    ) == 0
    {
        return (FALSE) as BOOL;
    }
    if d2d_geometry_intersect_bezier_bezier(
        geometry,
        intersections,
        idx_p,
        start_p,
        centre_p,
        idx_q,
        centre_q,
        end_q,
    ) == 0
    {
        return (FALSE) as BOOL;
    }
    if d2d_geometry_intersect_bezier_bezier(
        geometry,
        intersections,
        idx_p,
        centre_p,
        end_p,
        idx_q,
        start_q,
        centre_q,
    ) == 0
    {
        return (FALSE) as BOOL;
    }
    if d2d_geometry_intersect_bezier_bezier(
        geometry,
        intersections,
        idx_p,
        centre_p,
        end_p,
        idx_q,
        centre_q,
        end_q,
    ) == 0
    {
        return (FALSE) as BOOL;
    }
    return (TRUE) as BOOL;
}

unsafe extern "C" fn d2d_geometry_apply_intersections(
    geometry: *mut d2d_geometry,
    intersections: *mut d2d_geometry_intersections,
) -> BOOL {
    let mut vertex_offset: size_t = 0;
    let mut control_offset: size_t = 0;
    let mut next: size_t = 0;
    let mut i: size_t = 0;
    let mut inter: *mut d2d_geometry_intersection = core::ptr::null_mut();
    let mut vertex_type: d2d_vertex_type = (D2D_VERTEX_TYPE_NONE) as d2d_vertex_type;
    let mut p: [*const D2D1_POINT_2F; 3] =
        [core::ptr::null::<D2D1_POINT_2F>(); 3];
    let mut figure: *mut d2d_figure = core::ptr::null_mut();
    let mut q: [D2D1_POINT_2F; 2] =
        [D2D_POINT_2F { x: 0.0, y: 0.0 }; 2];
    let mut t: f32 = 0.0;
    let mut t_prev: f32 = 0.0;

    i = 0;
    while i < (*intersections).intersection_count {
        'body: {
            inter = (*intersections).intersections.add(i);
            if i == 0
                || (*inter).figure_idx
                    != (*(*intersections).intersections.add(i.wrapping_sub(1)))
                        .figure_idx
            {
                control_offset = 0;
                vertex_offset = control_offset;
            }

            figure = (*geometry).u.path.figures.add((*inter).figure_idx) as *mut d2d_figure;
            vertex_type = *(*figure)
                .vertex_types
                .add((*inter).vertex_idx.wrapping_add(vertex_offset));

            if d2d_vertex_type_is_bezier(vertex_type) == 0 {
                if d2d_figure_insert_vertex(
                    (*geometry).u.path.figures.add((*inter).figure_idx) as *mut d2d_figure,
                    (*inter)
                        .vertex_idx
                        .wrapping_add(vertex_offset)
                        .wrapping_add(1),
                    (*inter).p,
                ) == 0
                {
                    return (FALSE) as BOOL;
                }
                vertex_offset = vertex_offset.wrapping_add(1);
                break 'body;
            }

            t = (*inter).t;
            if i != 0
                && (*inter).figure_idx
                    == (*(*intersections).intersections.add(i.wrapping_sub(1)))
                        .figure_idx
                && (*inter).vertex_idx
                    == (*(*intersections).intersections.add(i.wrapping_sub(1)))
                        .vertex_idx
            {
                t_prev = (*(*intersections).intersections.add(i.wrapping_sub(1)))
                    .t;
                if t - t_prev < 1e-3f32 {
                    (*inter).t = (*(*intersections)
                        .intersections
                        .add(i.wrapping_sub(1)))
                    .t;
                    break 'body;
                }
                t = (t - t_prev) / (1.0f32 - t_prev);
            }

            p[0] =
                (*figure).vertices.add((*inter).vertex_idx.wrapping_add(vertex_offset))
                    as *const D2D1_POINT_2F;
            p[1] = (*figure)
                .bezier_controls
                .add((*inter).control_idx.wrapping_add(control_offset))
                as *const D2D1_POINT_2F;
            next = (*inter)
                .vertex_idx
                .wrapping_add(vertex_offset)
                .wrapping_add(1);
            p[2] = (*figure).vertices.add(next) as *const D2D1_POINT_2F;

            d2d_point_lerp(
                (core::ptr::addr_of_mut!(q) as *mut D2D1_POINT_2F).add(0),
                p[0],
                p[1],
                t,
            );
            d2d_point_lerp(
                (core::ptr::addr_of_mut!(q) as *mut D2D1_POINT_2F).add(1),
                p[1],
                p[2],
                t,
            );

            *(*figure)
                .bezier_controls
                .add((*inter).control_idx.wrapping_add(control_offset)) = q[0];
            if d2d_figure_insert_bezier_controls(
                figure,
                (*inter)
                    .control_idx
                    .wrapping_add(control_offset)
                    .wrapping_add(1),
                1,
                (core::ptr::addr_of_mut!(q) as *mut D2D1_POINT_2F).add(1),
            ) == 0
            {
                return (FALSE) as BOOL;
            }
            control_offset = control_offset.wrapping_add(1);

            if d2d_figure_insert_vertex(
                figure,
                (*inter)
                    .vertex_idx
                    .wrapping_add(vertex_offset)
                    .wrapping_add(1),
                (*inter).p,
            ) == 0
            {
                return (FALSE) as BOOL;
            }
            *(*figure).vertex_types.add(
                (*inter)
                    .vertex_idx
                    .wrapping_add(vertex_offset)
                    .wrapping_add(1),
            ) = (D2D_VERTEX_TYPE_SPLIT_BEZIER as u32);
            vertex_offset = vertex_offset.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn d2d_geometry_intersect_self(geometry: *mut d2d_geometry) -> BOOL {
    let mut intersections: d2d_geometry_intersections = d2d_geometry_intersections {
        intersections: ::core::ptr::null_mut::<d2d_geometry_intersection>(),
        intersections_size: 0,
        intersection_count: 0,
    };
    let mut figure_p: *const d2d_figure = ::core::ptr::null::<d2d_figure>();
    let mut figure_q: *const d2d_figure = ::core::ptr::null::<d2d_figure>();
    let mut idx_p: d2d_segment_idx = d2d_segment_idx {
        figure_idx: 0,
        vertex_idx: 0,
        control_idx: 0,
    };
    let mut idx_q: d2d_segment_idx = d2d_segment_idx {
        figure_idx: 0,
        vertex_idx: 0,
        control_idx: 0,
    };
    let mut type_p: d2d_vertex_type = (D2D_VERTEX_TYPE_NONE) as d2d_vertex_type;
    let mut type_q: d2d_vertex_type = (D2D_VERTEX_TYPE_NONE) as d2d_vertex_type;
    let mut ret: BOOL = (FALSE) as BOOL;
    let mut max_q: size_t = 0;

    if (*geometry).u.path.figure_count == 0 {
        return (TRUE) as BOOL;
    }

    'done: {
        idx_p.figure_idx = 0;
        while idx_p.figure_idx < (*geometry).u.path.figure_count {
            figure_p = (*geometry).u.path.figures.offset(idx_p.figure_idx as isize) as *mut d2d_figure;
            idx_p.control_idx = 0;
            idx_p.vertex_idx = 0;
            while idx_p.vertex_idx < (*figure_p).vertex_count {
                'vbody: {
                    type_p = *(*figure_p).vertex_types.offset(idx_p.vertex_idx as isize);
                    if type_p as ::core::ffi::c_uint
                        == D2D_VERTEX_TYPE_END as ::core::ffi::c_int as ::core::ffi::c_uint
                    {
                        break 'vbody;
                    }

                    idx_q.figure_idx = 0;
                    while idx_q.figure_idx <= idx_p.figure_idx {
                        'qbody: {
                            figure_q = (*geometry).u.path.figures.offset(idx_q.figure_idx as isize)
                                as *mut d2d_figure;
                            if idx_q.figure_idx != idx_p.figure_idx {
                                if d2d_rect_check_overlap(
                                    &raw const (*figure_p).bounds,
                                    &raw const (*figure_q).bounds,
                                ) == 0
                                {
                                    break 'qbody;
                                }
                                max_q = (*figure_q).vertex_count;
                                if max_q != 0
                                    && *(*figure_q)
                                        .vertex_types
                                        .offset(max_q.wrapping_sub(1) as isize)
                                        as ::core::ffi::c_uint
                                        == D2D_VERTEX_TYPE_END as ::core::ffi::c_int
                                            as ::core::ffi::c_uint
                                {
                                    max_q = max_q.wrapping_sub(1);
                                }
                            } else {
                                max_q = idx_p.vertex_idx;
                            }

                            idx_q.control_idx = 0;
                            idx_q.vertex_idx = 0;
                            while idx_q.vertex_idx < max_q {
                                type_q = *(*figure_q).vertex_types.offset(idx_q.vertex_idx as isize);
                                if d2d_vertex_type_is_bezier(type_q) != 0 {
                                    if d2d_vertex_type_is_bezier(type_p) != 0 {
                                        if d2d_geometry_intersect_bezier_bezier(
                                            geometry,
                                            &raw mut intersections,
                                            &raw mut idx_p,
                                            0.0f32,
                                            1.0f32,
                                            &raw mut idx_q,
                                            0.0f32,
                                            1.0f32,
                                        ) == 0
                                        {
                                            break 'done;
                                        }
                                    } else if d2d_geometry_intersect_bezier_line(
                                        geometry,
                                        &raw mut intersections,
                                        &raw mut idx_q,
                                        &raw mut idx_p,
                                    ) == 0
                                    {
                                        break 'done;
                                    }
                                    idx_q.control_idx = idx_q.control_idx.wrapping_add(1);
                                } else {
                                    if d2d_vertex_type_is_bezier(type_p) != 0 {
                                        if d2d_geometry_intersect_bezier_line(
                                            geometry,
                                            &raw mut intersections,
                                            &raw mut idx_p,
                                            &raw mut idx_q,
                                        ) == 0
                                        {
                                            break 'done;
                                        }
                                    } else if d2d_geometry_intersect_line_line(
                                        geometry,
                                        &raw mut intersections,
                                        &raw mut idx_p,
                                        &raw mut idx_q,
                                    ) == 0
                                    {
                                        break 'done;
                                    }
                                }
                                idx_q.vertex_idx = idx_q.vertex_idx.wrapping_add(1);
                            }
                        }
                        idx_q.figure_idx = idx_q.figure_idx.wrapping_add(1);
                    }
                    if d2d_vertex_type_is_bezier(type_p) != 0 {
                        idx_p.control_idx = idx_p.control_idx.wrapping_add(1);
                    }
                }
                idx_p.vertex_idx = idx_p.vertex_idx.wrapping_add(1);
            }
            idx_p.figure_idx = idx_p.figure_idx.wrapping_add(1);
        }

        qsort(
            intersections.intersections as *mut ::core::ffi::c_void,
            intersections.intersection_count,
            ::core::mem::size_of::<d2d_geometry_intersection>() as size_t,
            Some(
                d2d_geometry_intersections_compare
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        *const ::core::ffi::c_void,
                    ) -> ::core::ffi::c_int,
            ),
        );
        ret = d2d_geometry_apply_intersections(geometry, &raw mut intersections);
    }

    free(intersections.intersections as *mut ::core::ffi::c_void);
    return ret;
}

unsafe extern "C" fn d2d_path_geometry_triangulate(geometry: *mut d2d_geometry) -> HRESULT {
    let mut left_edge: d2d_cdt_edge_ref = d2d_cdt_edge_ref {
        idx: 0,
        r: D2D_EDGE_NEXT_ORIGIN,
    };
    let mut right_edge: d2d_cdt_edge_ref = d2d_cdt_edge_ref {
        idx: 0,
        r: D2D_EDGE_NEXT_ORIGIN,
    };
    let mut vertex_count: size_t = 0;
    let mut i: size_t = 0;
    let mut j: size_t = 0;
    let mut cdt: d2d_cdt = d2d_cdt {
        edges: ::core::ptr::null_mut::<d2d_cdt_edge>(),
        edges_size: 0,
        edge_count: 0,
        free_edge: 0,
        vertices: ::core::ptr::null::<D2D1_POINT_2F>(),
    };
    let mut vertices: *mut D2D1_POINT_2F = ::core::ptr::null_mut::<D2D1_POINT_2F>();
    let mut control_word_x87: ::core::ffi::c_uint = 0;
    let mut mask: ::core::ffi::c_uint = 0;

    i = 0;
    vertex_count = 0;
    while i < (*geometry).u.path.figure_count {
        if !((*(*geometry).u.path.figures.add(i)).flags & (D2D_FIGURE_FLAG_HOLLOW) != 0) {
            vertex_count += (*(*geometry).u.path.figures.add(i)).vertex_count;
        }
        i += 1;
    }

    if vertex_count < 3 {
        WARN!("Geometry has %lu vertices.\n", vertex_count as ::core::ffi::c_long);
        return S_OK;
    }

    vertices = calloc(
        vertex_count,
        ::core::mem::size_of::<D2D1_POINT_2F>() as size_t,
    ) as *mut D2D1_POINT_2F;
    if vertices.is_null() {
        return E_OUTOFMEMORY;
    }

    i = 0;
    j = 0;
    while i < (*geometry).u.path.figure_count {
        if !((*(*geometry).u.path.figures.add(i)).flags & (D2D_FIGURE_FLAG_HOLLOW) != 0) {
            memcpy(
                vertices.add(j) as *mut ::core::ffi::c_void,
                (*(*geometry).u.path.figures.add(i)).vertices as *const ::core::ffi::c_void,
                (*(*geometry).u.path.figures.add(i)).vertex_count
                    * ::core::mem::size_of::<D2D1_POINT_2F>() as size_t,
            );
            j += (*(*geometry).u.path.figures.add(i)).vertex_count;
        }
        i += 1;
    }

    /* Sort vertices, eliminate duplicates. */
    qsort(
        vertices as *mut ::core::ffi::c_void,
        vertex_count,
        ::core::mem::size_of::<D2D1_POINT_2F>() as size_t,
        Some(
            d2d_cdt_compare_vertices
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
    );
    i = 1;
    while i < vertex_count {
        if memcmp(
            vertices.add(i - 1) as *const ::core::ffi::c_void,
            vertices.add(i) as *const ::core::ffi::c_void,
            ::core::mem::size_of::<D2D1_POINT_2F>() as size_t,
        ) == 0
        {
            vertex_count -= 1;
            memmove(
                vertices.add(i) as *mut ::core::ffi::c_void,
                vertices.add(i + 1) as *const ::core::ffi::c_void,
                (vertex_count - i) * ::core::mem::size_of::<D2D1_POINT_2F>() as size_t,
            );
            i -= 1;
        }
        i += 1;
    }

    if vertex_count < 3 {
        WARN!(
            "Geometry has %lu vertices after eliminating duplicates.\n",
            vertex_count as ::core::ffi::c_long
        );
        free(vertices as *mut ::core::ffi::c_void);
        return S_OK;
    }

    (*geometry).fill.vertices = vertices;
    (*geometry).fill.vertex_count = vertex_count;

    cdt.free_edge = (!(0 as ::core::ffi::c_uint)) as size_t;
    cdt.vertices = vertices as *const D2D1_POINT_2F;

    if cfg!(target_arch = "x86") {
        control_word_x87 = _controlfp(0, 0);
        mask = _MCW_PC;
        _controlfp(_PC_24, mask);
    }

    'fail: {
        if d2d_cdt_triangulate(
            ::core::ptr::addr_of_mut!(cdt),
            0,
            vertex_count,
            ::core::ptr::addr_of_mut!(left_edge),
            ::core::ptr::addr_of_mut!(right_edge),
        ) == 0
        {
            break 'fail;
        }
        if d2d_cdt_insert_segments(::core::ptr::addr_of_mut!(cdt), geometry) == 0 {
            break 'fail;
        }
        if cfg!(target_arch = "x86") {
            _controlfp(control_word_x87, _MCW_PC);
            mask = 0;
        }

        if d2d_cdt_generate_faces(::core::ptr::addr_of_mut!(cdt), geometry) == 0 {
            break 'fail;
        }

        free(cdt.edges as *mut ::core::ffi::c_void);
        return S_OK;
    }

    // fail:
    (*geometry).fill.vertices = ::core::ptr::null_mut::<D2D1_POINT_2F>();
    (*geometry).fill.vertex_count = 0;
    free(vertices as *mut ::core::ffi::c_void);
    free(cdt.edges as *mut ::core::ffi::c_void);
    if cfg!(target_arch = "x86") {
        if mask != 0 {
            _controlfp(control_word_x87, mask);
        }
    }
    return E_FAIL;
}

unsafe extern "C" fn d2d_path_geometry_add_figure(geometry: *mut d2d_geometry) -> BOOL {
    let mut figure: *mut d2d_figure = core::ptr::null_mut();

    if d2d_array_reserve(
        core::ptr::addr_of_mut!((*geometry).u.path.figures) as *mut *mut core::ffi::c_void,
        core::ptr::addr_of_mut!((*geometry).u.path.figures_size),
        (*geometry).u.path.figure_count + 1,
        core::mem::size_of::<d2d_figure>() as size_t,
    ) == 0
    {
        ERR!("Failed to grow figures array.\n");
        return (FALSE) as BOOL;
    }

    figure = ((*geometry).u.path.figures.add((*geometry).u.path.figure_count as usize)).cast();
    memset(
        figure as *mut core::ffi::c_void,
        0,
        core::mem::size_of::<d2d_figure>() as size_t,
    );
    (*figure).bounds.left = FLT_MAX;
    (*figure).bounds.top = FLT_MAX;
    (*figure).bounds.right = -FLT_MAX;
    (*figure).bounds.bottom = -FLT_MAX;

    (*geometry).u.path.figure_count += 1;
    return (TRUE) as BOOL;
}

unsafe extern "C" fn d2d_geometry_outline_add_join(
    geometry: *mut d2d_geometry,
    prev: *const D2D1_POINT_2F,
    p0: *const D2D1_POINT_2F,
    next: *const D2D1_POINT_2F,
) -> BOOL {
    static origin: D2D1_POINT_2F = D2D1_POINT_2F { x: 0.0f32, y: 0.0f32 };
    let mut v: *mut d2d_outline_vertex;
    let mut f: *mut d2d_face;
    let mut base_idx: size_t;
    let mut ccw: f32;

    if d2d_array_reserve(
        core::ptr::addr_of_mut!((*geometry).outline.vertices) as *mut *mut core::ffi::c_void,
        core::ptr::addr_of_mut!((*geometry).outline.vertices_size),
        (*geometry).outline.vertex_count.wrapping_add(4 as size_t),
        core::mem::size_of::<d2d_outline_vertex>() as size_t,
    ) == 0
    {
        ERR!("Failed to grow outline vertices array.\n");
        return (FALSE) as BOOL;
    }
    base_idx = (*geometry).outline.vertex_count;
    v = (*geometry).outline.vertices.offset(base_idx as isize) as *mut d2d_outline_vertex;

    if d2d_array_reserve(
        core::ptr::addr_of_mut!((*geometry).outline.faces) as *mut *mut core::ffi::c_void,
        core::ptr::addr_of_mut!((*geometry).outline.faces_size),
        (*geometry).outline.face_count.wrapping_add(2 as size_t),
        core::mem::size_of::<d2d_face>() as size_t,
    ) == 0
    {
        ERR!("Failed to grow outline faces array.\n");
        return (FALSE) as BOOL;
    }
    f = (*geometry).outline.faces.offset((*geometry).outline.face_count as isize) as *mut d2d_face;

    ccw = d2d_point_ccw(core::ptr::addr_of!(origin), prev, next);
    if ccw == 0.0f32 {
        d2d_outline_vertex_set(
            v.offset(0 as isize) as *mut d2d_outline_vertex,
            (*p0).x,
            (*p0).y,
            -(*prev).x,
            -(*prev).y,
            -(*prev).x,
            -(*prev).y,
        );
        d2d_outline_vertex_set(
            v.offset(1 as isize) as *mut d2d_outline_vertex,
            (*p0).x,
            (*p0).y,
            (*prev).x,
            (*prev).y,
            (*prev).x,
            (*prev).y,
        );
        d2d_outline_vertex_set(
            v.offset(2 as isize) as *mut d2d_outline_vertex,
            (*p0).x + 25.0f32 * -(*prev).x,
            (*p0).y + 25.0f32 * -(*prev).y,
            (*prev).x,
            (*prev).y,
            (*prev).x,
            (*prev).y,
        );
        d2d_outline_vertex_set(
            v.offset(3 as isize) as *mut d2d_outline_vertex,
            (*p0).x + 25.0f32 * -(*prev).x,
            (*p0).y + 25.0f32 * -(*prev).y,
            -(*prev).x,
            -(*prev).y,
            -(*prev).x,
            -(*prev).y,
        );
    } else if ccw < 0.0f32 {
        d2d_outline_vertex_set(
            v.offset(0 as isize) as *mut d2d_outline_vertex,
            (*p0).x,
            (*p0).y,
            (*next).x,
            (*next).y,
            -(*prev).x,
            -(*prev).y,
        );
        d2d_outline_vertex_set(
            v.offset(1 as isize) as *mut d2d_outline_vertex,
            (*p0).x,
            (*p0).y,
            -(*next).x,
            -(*next).y,
            -(*next).x,
            -(*next).y,
        );
        d2d_outline_vertex_set(
            v.offset(2 as isize) as *mut d2d_outline_vertex,
            (*p0).x,
            (*p0).y,
            -(*next).x,
            -(*next).y,
            (*prev).x,
            (*prev).y,
        );
        d2d_outline_vertex_set(
            v.offset(3 as isize) as *mut d2d_outline_vertex,
            (*p0).x,
            (*p0).y,
            (*prev).x,
            (*prev).y,
            (*prev).x,
            (*prev).y,
        );
    } else {
        d2d_outline_vertex_set(
            v.offset(0 as isize) as *mut d2d_outline_vertex,
            (*p0).x,
            (*p0).y,
            (*prev).x,
            (*prev).y,
            -(*next).x,
            -(*next).y,
        );
        d2d_outline_vertex_set(
            v.offset(1 as isize) as *mut d2d_outline_vertex,
            (*p0).x,
            (*p0).y,
            -(*prev).x,
            -(*prev).y,
            -(*prev).x,
            -(*prev).y,
        );
        d2d_outline_vertex_set(
            v.offset(2 as isize) as *mut d2d_outline_vertex,
            (*p0).x,
            (*p0).y,
            -(*prev).x,
            -(*prev).y,
            (*next).x,
            (*next).y,
        );
        d2d_outline_vertex_set(
            v.offset(3 as isize) as *mut d2d_outline_vertex,
            (*p0).x,
            (*p0).y,
            (*next).x,
            (*next).y,
            (*next).x,
            (*next).y,
        );
    }
    (*geometry).outline.vertex_count =
        (*geometry).outline.vertex_count.wrapping_add(4 as size_t);

    d2d_face_set(
        f.offset(0 as isize) as *mut d2d_face,
        base_idx.wrapping_add(1 as size_t) as UINT16,
        base_idx.wrapping_add(0 as size_t) as UINT16,
        base_idx.wrapping_add(2 as size_t) as UINT16,
    );
    d2d_face_set(
        f.offset(1 as isize) as *mut d2d_face,
        base_idx.wrapping_add(2 as size_t) as UINT16,
        base_idx.wrapping_add(0 as size_t) as UINT16,
        base_idx.wrapping_add(3 as size_t) as UINT16,
    );
    (*geometry).outline.face_count =
        (*geometry).outline.face_count.wrapping_add(2 as size_t);

    return (TRUE) as BOOL;
}

unsafe extern "C" fn d2d_geometry_outline_add_line_segment(
    geometry: *mut d2d_geometry,
    p0: *const D2D1_POINT_2F,
    next: *const D2D1_POINT_2F,
) -> BOOL {
    let mut v: *mut d2d_outline_vertex = core::ptr::null_mut::<d2d_outline_vertex>();
    let mut q_next: D2D1_POINT_2F = D2D_POINT_2F { x: 0.0, y: 0.0 };
    let mut f: *mut d2d_face = core::ptr::null_mut::<d2d_face>();
    let mut base_idx: size_t = 0;

    if d2d_array_reserve(
        core::ptr::addr_of_mut!((*geometry).outline.vertices) as *mut *mut core::ffi::c_void,
        core::ptr::addr_of_mut!((*geometry).outline.vertices_size),
        (*geometry).outline.vertex_count + 4,
        core::mem::size_of::<d2d_outline_vertex>() as size_t,
    ) == 0
    {
        ERR!("Failed to grow outline vertices array.\n");
        return (FALSE) as BOOL;
    }
    base_idx = (*geometry).outline.vertex_count;
    v = (*geometry).outline.vertices.add(base_idx as usize) as *mut d2d_outline_vertex;

    if d2d_array_reserve(
        core::ptr::addr_of_mut!((*geometry).outline.faces) as *mut *mut core::ffi::c_void,
        core::ptr::addr_of_mut!((*geometry).outline.faces_size),
        (*geometry).outline.face_count + 2,
        core::mem::size_of::<d2d_face>() as size_t,
    ) == 0
    {
        ERR!("Failed to grow outline faces array.\n");
        return (FALSE) as BOOL;
    }
    f = (*geometry).outline.faces.add((*geometry).outline.face_count as usize) as *mut d2d_face;

    d2d_point_subtract(core::ptr::addr_of_mut!(q_next), next, p0);
    d2d_point_normalise(core::ptr::addr_of_mut!(q_next));

    d2d_outline_vertex_set(
        v.add(0 as usize) as *mut d2d_outline_vertex,
        (*p0).x,
        (*p0).y,
        q_next.x,
        q_next.y,
        q_next.x,
        q_next.y,
    );
    d2d_outline_vertex_set(
        v.add(1 as usize) as *mut d2d_outline_vertex,
        (*p0).x,
        (*p0).y,
        -q_next.x,
        -q_next.y,
        -q_next.x,
        -q_next.y,
    );
    d2d_outline_vertex_set(
        v.add(2 as usize) as *mut d2d_outline_vertex,
        (*next).x,
        (*next).y,
        q_next.x,
        q_next.y,
        q_next.x,
        q_next.y,
    );
    d2d_outline_vertex_set(
        v.add(3 as usize) as *mut d2d_outline_vertex,
        (*next).x,
        (*next).y,
        -q_next.x,
        -q_next.y,
        -q_next.x,
        -q_next.y,
    );
    (*geometry).outline.vertex_count = (*geometry).outline.vertex_count.wrapping_add(4);

    d2d_face_set(
        f.add(0 as usize) as *mut d2d_face,
        (base_idx + 0) as UINT16,
        (base_idx + 1) as UINT16,
        (base_idx + 2) as UINT16,
    );
    d2d_face_set(
        f.add(1 as usize) as *mut d2d_face,
        (base_idx + 2) as UINT16,
        (base_idx + 1) as UINT16,
        (base_idx + 3) as UINT16,
    );
    (*geometry).outline.face_count = (*geometry).outline.face_count.wrapping_add(2);

    return (TRUE) as BOOL;
}

unsafe extern "C" fn d2d_geometry_outline_add_bezier_segment(geometry: *mut d2d_geometry, p0: *const D2D1_POINT_2F, p1: *const D2D1_POINT_2F, p2: *const D2D1_POINT_2F) -> BOOL {
    let mut b: *mut d2d_curve_outline_vertex;
    let mut r0: D2D1_POINT_2F = core::mem::zeroed();
    let mut r1: D2D1_POINT_2F = core::mem::zeroed();
    let mut r2: D2D1_POINT_2F = core::mem::zeroed();
    let mut q0: D2D1_POINT_2F = core::mem::zeroed();
    let mut q1: D2D1_POINT_2F = core::mem::zeroed();
    let mut q2: D2D1_POINT_2F = core::mem::zeroed();
    let mut f: *mut d2d_face;
    let mut base_idx: size_t;

    if d2d_array_reserve(
        core::ptr::addr_of_mut!((*geometry).outline.beziers) as *mut *mut core::ffi::c_void,
        core::ptr::addr_of_mut!((*geometry).outline.beziers_size),
        (*geometry).outline.bezier_count.wrapping_add(7),
        core::mem::size_of::<d2d_curve_outline_vertex>() as size_t,
    ) == 0
    {
        ERR!("Failed to grow outline beziers array.\n");
        return (FALSE) as BOOL;
    }
    base_idx = (*geometry).outline.bezier_count;
    b = (*geometry).outline.beziers.add(base_idx);

    if d2d_array_reserve(
        core::ptr::addr_of_mut!((*geometry).outline.bezier_faces) as *mut *mut core::ffi::c_void,
        core::ptr::addr_of_mut!((*geometry).outline.bezier_faces_size),
        (*geometry).outline.bezier_face_count.wrapping_add(5),
        core::mem::size_of::<d2d_face>() as size_t,
    ) == 0
    {
        ERR!("Failed to grow outline faces array.\n");
        return (FALSE) as BOOL;
    }
    f = (*geometry).outline.bezier_faces.add((*geometry).outline.bezier_face_count);

    d2d_point_lerp(core::ptr::addr_of_mut!(q0), p0, p1, 0.5f32);
    d2d_point_lerp(core::ptr::addr_of_mut!(q1), p1, p2, 0.5f32);
    d2d_point_lerp(core::ptr::addr_of_mut!(q2), core::ptr::addr_of_mut!(q0), core::ptr::addr_of_mut!(q1), 0.5f32);

    d2d_point_subtract(core::ptr::addr_of_mut!(r0), core::ptr::addr_of_mut!(q0), p0);
    d2d_point_subtract(core::ptr::addr_of_mut!(r1), core::ptr::addr_of_mut!(q1), core::ptr::addr_of_mut!(q0));
    d2d_point_subtract(core::ptr::addr_of_mut!(r2), p2, core::ptr::addr_of_mut!(q1));

    d2d_point_normalise(core::ptr::addr_of_mut!(r0));
    d2d_point_normalise(core::ptr::addr_of_mut!(r1));
    d2d_point_normalise(core::ptr::addr_of_mut!(r2));

    if d2d_point_ccw(p0, p1, p2) > 0.0f32 {
        d2d_point_scale(core::ptr::addr_of_mut!(r0), -1.0f32);
        d2d_point_scale(core::ptr::addr_of_mut!(r1), -1.0f32);
        d2d_point_scale(core::ptr::addr_of_mut!(r2), -1.0f32);
    }

    d2d_curve_outline_vertex_set(b.add(0), p0, p0, p1, p2, r0.x, r0.y, r0.x, r0.y);
    d2d_curve_outline_vertex_set(b.add(1), p0, p0, p1, p2, -r0.x, -r0.y, -r0.x, -r0.y);
    d2d_curve_outline_vertex_set(b.add(2), core::ptr::addr_of_mut!(q0), p0, p1, p2, r0.x, r0.y, r1.x, r1.y);
    d2d_curve_outline_vertex_set(b.add(3), core::ptr::addr_of_mut!(q2), p0, p1, p2, -r1.x, -r1.y, -r1.x, -r1.y);
    d2d_curve_outline_vertex_set(b.add(4), core::ptr::addr_of_mut!(q1), p0, p1, p2, r1.x, r1.y, r2.x, r2.y);
    d2d_curve_outline_vertex_set(b.add(5), p2, p0, p1, p2, -r2.x, -r2.y, -r2.x, -r2.y);
    d2d_curve_outline_vertex_set(b.add(6), p2, p0, p1, p2, r2.x, r2.y, r2.x, r2.y);
    (*geometry).outline.bezier_count += 7;

    d2d_face_set(
        f.add(0),
        base_idx.wrapping_add(0) as UINT16,
        base_idx.wrapping_add(1) as UINT16,
        base_idx.wrapping_add(2) as UINT16,
    );
    d2d_face_set(
        f.add(1),
        base_idx.wrapping_add(2) as UINT16,
        base_idx.wrapping_add(1) as UINT16,
        base_idx.wrapping_add(3) as UINT16,
    );
    d2d_face_set(
        f.add(2),
        base_idx.wrapping_add(3) as UINT16,
        base_idx.wrapping_add(4) as UINT16,
        base_idx.wrapping_add(2) as UINT16,
    );
    d2d_face_set(
        f.add(3),
        base_idx.wrapping_add(5) as UINT16,
        base_idx.wrapping_add(4) as UINT16,
        base_idx.wrapping_add(3) as UINT16,
    );
    d2d_face_set(
        f.add(4),
        base_idx.wrapping_add(5) as UINT16,
        base_idx.wrapping_add(6) as UINT16,
        base_idx.wrapping_add(4) as UINT16,
    );
    (*geometry).outline.bezier_face_count += 5;

    return (TRUE) as BOOL;
}

unsafe extern "C" fn d2d_geometry_outline_add_arc_quadrant(geometry: *mut d2d_geometry, p0: *const D2D1_POINT_2F, p1: *const D2D1_POINT_2F, p2: *const D2D1_POINT_2F) -> BOOL {
    let mut a: *mut d2d_curve_outline_vertex = core::ptr::null_mut();
    let mut r0: D2D1_POINT_2F = core::mem::zeroed();
    let mut r1: D2D1_POINT_2F = core::mem::zeroed();
    let mut f: *mut d2d_face = core::ptr::null_mut();
    let mut base_idx: size_t = 0;

    if d2d_array_reserve(
        core::ptr::addr_of_mut!((*geometry).outline.arcs) as *mut *mut core::ffi::c_void,
        core::ptr::addr_of_mut!((*geometry).outline.arcs_size),
        (*geometry).outline.arc_count + 5,
        core::mem::size_of::<d2d_curve_outline_vertex>() as size_t,
    ) == 0
    {
        ERR!("Failed to grow outline arcs array.\n");
        return (FALSE) as BOOL;
    }
    base_idx = (*geometry).outline.arc_count;
    a = (*geometry).outline.arcs.add(base_idx as usize);

    if d2d_array_reserve(
        core::ptr::addr_of_mut!((*geometry).outline.arc_faces) as *mut *mut core::ffi::c_void,
        core::ptr::addr_of_mut!((*geometry).outline.arc_faces_size),
        (*geometry).outline.arc_face_count + 3,
        core::mem::size_of::<d2d_face>() as size_t,
    ) == 0
    {
        ERR!("Failed to grow outline faces array.\n");
        return (FALSE) as BOOL;
    }
    f = (*geometry).outline.arc_faces.add((*geometry).outline.arc_face_count as usize);

    d2d_point_subtract(core::ptr::addr_of_mut!(r0), p1, p0);
    d2d_point_subtract(core::ptr::addr_of_mut!(r1), p2, p1);

    d2d_point_normalise(core::ptr::addr_of_mut!(r0));
    d2d_point_normalise(core::ptr::addr_of_mut!(r1));

    if d2d_point_ccw(p0, p1, p2) > 0.0f32 {
        d2d_point_scale(core::ptr::addr_of_mut!(r0), -1.0f32);
        d2d_point_scale(core::ptr::addr_of_mut!(r1), -1.0f32);
    }

    d2d_curve_outline_vertex_set(a.add(0 as usize), p0, p0, p1, p2, r0.x, r0.y, r0.x, r0.y);
    d2d_curve_outline_vertex_set(a.add(1 as usize), p0, p0, p1, p2, -r0.x, -r0.y, -r0.x, -r0.y);
    d2d_curve_outline_vertex_set(a.add(2 as usize), p1, p0, p1, p2, r0.x, r0.y, r1.x, r1.y);
    d2d_curve_outline_vertex_set(a.add(3 as usize), p2, p0, p1, p2, -r1.x, -r1.y, -r1.x, -r1.y);
    d2d_curve_outline_vertex_set(a.add(4 as usize), p2, p0, p1, p2, r1.x, r1.y, r1.x, r1.y);
    (*geometry).outline.arc_count = (*geometry).outline.arc_count + 5;

    d2d_face_set(
        f.add(0 as usize),
        (base_idx + 0) as UINT16,
        (base_idx + 1) as UINT16,
        (base_idx + 2) as UINT16,
    );
    d2d_face_set(
        f.add(1 as usize),
        (base_idx + 2) as UINT16,
        (base_idx + 1) as UINT16,
        (base_idx + 3) as UINT16,
    );
    d2d_face_set(
        f.add(2 as usize),
        (base_idx + 2) as UINT16,
        (base_idx + 4) as UINT16,
        (base_idx + 3) as UINT16,
    );
    (*geometry).outline.arc_face_count = (*geometry).outline.arc_face_count + 3;

    return (TRUE) as BOOL;
}

unsafe extern "C" fn d2d_geometry_add_figure_outline(
    mut geometry: *mut d2d_geometry,
    mut figure: *mut d2d_figure,
    mut figure_end: D2D1_FIGURE_END,
) -> BOOL {
    let mut prev: *const D2D1_POINT_2F = core::ptr::null();
    let mut p0: *const D2D1_POINT_2F = core::ptr::null();
    let mut p1: *const D2D1_POINT_2F = core::ptr::null();
    let mut next: *const D2D1_POINT_2F = core::ptr::null();
    let mut next_prev: *const D2D1_POINT_2F = core::ptr::null();
    let mut bezier_idx: size_t = 0;
    let mut i: size_t = 0;
    let mut vertex_count: size_t = 0;
    let mut type_0: d2d_vertex_type = (D2D_VERTEX_TYPE_NONE) as d2d_vertex_type;

    vertex_count = (*figure).vertex_count;
    if vertex_count == 0 {
        return (TRUE) as BOOL;
    }

    p0 = (*figure).vertices.add(0 as size_t) as *const D2D1_POINT_2F;
    if figure_end as ::core::ffi::c_uint
        == D2D1_FIGURE_END_CLOSED as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if *(*figure)
            .vertex_types
            .add(vertex_count.wrapping_sub(1 as size_t))
            as ::core::ffi::c_uint
            == D2D_VERTEX_TYPE_END as ::core::ffi::c_int as ::core::ffi::c_uint
            && {
                vertex_count = vertex_count.wrapping_sub(1);
                vertex_count == 0
            }
        {
            return (TRUE) as BOOL;
        }

        /* In case of a CLOSED path, a join between first and last vertex is
         * required. */
        if d2d_vertex_type_is_bezier(
            *(*figure)
                .vertex_types
                .add(vertex_count.wrapping_sub(1 as size_t)),
        ) != 0
        {
            prev = (*figure)
                .bezier_controls
                .add((*figure).bezier_control_count.wrapping_sub(1 as size_t))
                as *const D2D1_POINT_2F;
        } else {
            prev = (*figure)
                .vertices
                .add(vertex_count.wrapping_sub(1 as size_t))
                as *const D2D1_POINT_2F;
        }
    } else {
        vertex_count = vertex_count.wrapping_sub(1);
        if vertex_count == 0 {
            return (TRUE) as BOOL;
        }
        prev = p0;
    }

    i = 0 as size_t;
    bezier_idx = 0 as size_t;
    while i < vertex_count {
        type_0 = *(*figure).vertex_types.add(i as usize);
        if type_0 as ::core::ffi::c_uint
            == D2D_VERTEX_TYPE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            next_prev = (*figure).vertices.add(i as usize) as *const D2D1_POINT_2F;
            prev = next_prev;
            /* continue */
        } else {
            /* next: tangent along next segment, at p0.
             * p1: next vertex. */
            if d2d_vertex_type_is_bezier(type_0) != 0 {
                let fresh27 = bezier_idx;
                bezier_idx = bezier_idx.wrapping_add(1);
                next = (*figure).bezier_controls.add(fresh27 as usize) as *const D2D1_POINT_2F;
                next_prev = next;
                /* type BEZIER implies i + 1 < figure->vertex_count. */
                p1 = (*figure)
                    .vertices
                    .add(i.wrapping_add(1 as size_t) as usize)
                    as *const D2D1_POINT_2F;

                if d2d_geometry_outline_add_bezier_segment(geometry, p0, next, p1) == 0 {
                    ERR!("Failed to add bezier segment.\n");
                    return (FALSE) as BOOL;
                }
            } else {
                if i.wrapping_add(1 as size_t) == (*figure).vertex_count {
                    p1 = (*figure).vertices.add(0 as usize)
                        as *const D2D1_POINT_2F;
                    next = p1;
                } else {
                    p1 = (*figure)
                        .vertices
                        .add(i.wrapping_add(1 as size_t) as usize)
                        as *const D2D1_POINT_2F;
                    next = p1;
                }
                next_prev = p0;

                if d2d_geometry_outline_add_line_segment(geometry, p0, p1) == 0 {
                    ERR!("Failed to add line segment.\n");
                    return (FALSE) as BOOL;
                }
            }

            if i != 0
                || figure_end as ::core::ffi::c_uint
                    == D2D1_FIGURE_END_CLOSED as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                let mut q_next: D2D1_POINT_2F = core::mem::zeroed();
                let mut q_prev: D2D1_POINT_2F = core::mem::zeroed();

                d2d_point_subtract(core::ptr::addr_of_mut!(q_prev), prev, p0);
                d2d_point_subtract(core::ptr::addr_of_mut!(q_next), next, p0);

                d2d_point_normalise(core::ptr::addr_of_mut!(q_prev));
                d2d_point_normalise(core::ptr::addr_of_mut!(q_next));

                if d2d_geometry_outline_add_join(
                    geometry,
                    core::ptr::addr_of_mut!(q_prev) as *const D2D1_POINT_2F,
                    p0,
                    core::ptr::addr_of_mut!(q_next) as *const D2D1_POINT_2F,
                ) == 0
                {
                    ERR!("Failed to add join.\n");
                    return (FALSE) as BOOL;
                }
            }

            p0 = p1;
            prev = next_prev;
        }
        i = i.wrapping_add(1);
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn d2d_geometry_fill_add_arc_triangle(geometry: *mut d2d_geometry, p0: *const D2D1_POINT_2F, p1: *const D2D1_POINT_2F, p2: *const D2D1_POINT_2F) -> BOOL {
    let mut a: *mut d2d_curve_vertex = core::ptr::null_mut::<d2d_curve_vertex>();
    if d2d_array_reserve(
        core::ptr::addr_of_mut!((*geometry).fill.arc_vertices) as *mut *mut core::ffi::c_void,
        core::ptr::addr_of_mut!((*geometry).fill.arc_vertices_size),
        (*geometry).fill.arc_vertex_count.wrapping_add(3 as size_t),
        core::mem::size_of::<d2d_curve_vertex>() as size_t,
    ) == 0
    {
        return (FALSE) as BOOL;
    }

    a = (*geometry).fill.arc_vertices.offset((*geometry).fill.arc_vertex_count as isize) as *mut d2d_curve_vertex;
    d2d_curve_vertex_set(
        a.offset(0 as isize) as *mut d2d_curve_vertex,
        p0,
        0.0f32,
        1.0f32,
        -1.0f32,
    );
    d2d_curve_vertex_set(
        a.offset(1 as isize) as *mut d2d_curve_vertex,
        p1,
        1.0f32,
        1.0f32,
        -1.0f32,
    );
    d2d_curve_vertex_set(
        a.offset(2 as isize) as *mut d2d_curve_vertex,
        p2,
        1.0f32,
        0.0f32,
        -1.0f32,
    );
    (*geometry).fill.arc_vertex_count = (*geometry).fill.arc_vertex_count.wrapping_add(3 as size_t);

    return (TRUE) as BOOL;
}

unsafe extern "C" fn d2d_geometry_cleanup(geometry: *mut d2d_geometry) {
    free((*geometry).outline.arc_faces as *mut core::ffi::c_void);
    free((*geometry).outline.arcs as *mut core::ffi::c_void);
    free((*geometry).outline.bezier_faces as *mut core::ffi::c_void);
    free((*geometry).outline.beziers as *mut core::ffi::c_void);
    free((*geometry).outline.faces as *mut core::ffi::c_void);
    free((*geometry).outline.vertices as *mut core::ffi::c_void);
    free((*geometry).fill.arc_vertices as *mut core::ffi::c_void);
    free((*geometry).fill.bezier_vertices as *mut core::ffi::c_void);
    free((*geometry).fill.faces as *mut core::ffi::c_void);
    free((*geometry).fill.vertices as *mut core::ffi::c_void);
    ID2D1Factory_Release((*geometry).factory);
}

unsafe extern "C" fn d2d_geometry_init(
    geometry: *mut d2d_geometry,
    factory: *mut ID2D1Factory,
    transform: *const D2D1_MATRIX_3X2_F,
    vtbl: *const ID2D1GeometryVtbl,
) {
    (*geometry).ID2D1Geometry_iface.lpVtbl = vtbl as *const ID2D1GeometryVtbl;
    (*geometry).refcount = 1 as LONG;
    (*geometry).factory = factory;
    ID2D1Factory_AddRef((*geometry).factory);
    (*geometry).transform = *transform;
}

unsafe extern "C" fn impl_from_ID2D1GeometrySink(mut iface: *mut ID2D1GeometrySink) -> *mut d2d_geometry {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(d2d_geometry, u.path.ID2D1GeometrySink_iface),
    ) as *mut d2d_geometry;
}

unsafe extern "system" fn d2d_geometry_sink_QueryInterface(iface: *mut ID2D1GeometrySink, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1GeometrySink))
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1SimplifiedGeometrySink))
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IUnknown))
    {
        ID2D1GeometrySink_AddRef(iface);
        *out = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!("%s not implemented, returning E_NOINTERFACE.\n", debugstr_guid(iid));

    *out = core::ptr::null_mut();
    return E_NOINTERFACE;
}
unsafe extern "system" fn d2d_geometry_sink_AddRef(iface: *mut ID2D1GeometrySink) -> ULONG {
    let geometry: *mut d2d_geometry = impl_from_ID2D1GeometrySink(iface);

    return ID2D1Geometry_AddRef(core::ptr::addr_of_mut!((*geometry).ID2D1Geometry_iface));
}
unsafe extern "system" fn d2d_geometry_sink_Release(iface: *mut ID2D1GeometrySink) -> ULONG {
    let geometry: *mut d2d_geometry = impl_from_ID2D1GeometrySink(iface);

    return ID2D1Geometry_Release(core::ptr::addr_of_mut!((*geometry).ID2D1Geometry_iface));
}

unsafe extern "system" fn d2d_geometry_sink_SetFillMode(iface: *mut ID2D1GeometrySink, mode: D2D1_FILL_MODE) {
    let mut geometry: *mut d2d_geometry = impl_from_ID2D1GeometrySink(iface);

    if (*geometry).u.path.state == D2D_GEOMETRY_STATE_CLOSED {
        return;
    }
    (*geometry).u.path.fill_mode = mode;
}
unsafe extern "system" fn d2d_geometry_sink_SetSegmentFlags(iface: *mut ID2D1GeometrySink, flags: D2D1_PATH_SEGMENT) {
    if flags != D2D1_PATH_SEGMENT_NONE {
        FIXME!("Ignoring flags %#x.\n", flags);
    }
}
unsafe extern "system" fn d2d_geometry_sink_BeginFigure(iface: *mut ID2D1GeometrySink, start_point: D2D1_POINT_2F, figure_begin: D2D1_FIGURE_BEGIN) {
    let geometry: *mut d2d_geometry = impl_from_ID2D1GeometrySink(iface);
    let mut figure: *mut d2d_figure;

    if (*geometry).u.path.state != D2D_GEOMETRY_STATE_OPEN {
        (*geometry).u.path.state = D2D_GEOMETRY_STATE_ERROR;
        return;
    }

    if d2d_path_geometry_add_figure(geometry) == 0 {
        ERR!("Failed to add figure.\n");
        (*geometry).u.path.state = D2D_GEOMETRY_STATE_ERROR;
        return;
    }

    figure = (*geometry).u.path.figures.offset(((*geometry).u.path.figure_count - 1) as isize) as *mut d2d_figure;
    if figure_begin == D2D1_FIGURE_BEGIN_HOLLOW {
        (*figure).flags |= D2D_FIGURE_FLAG_HOLLOW;
    }

    if d2d_figure_add_vertex(figure, start_point) == 0 {
        ERR!("Failed to add vertex.\n");
        (*geometry).u.path.state = D2D_GEOMETRY_STATE_ERROR;
        return;
    }

    (*geometry).u.path.state = D2D_GEOMETRY_STATE_FIGURE;
}
unsafe extern "system" fn d2d_geometry_sink_AddLines(iface: *mut ID2D1GeometrySink, points: *const D2D1_POINT_2F, count: UINT32) {
    let geometry: *mut d2d_geometry = impl_from_ID2D1GeometrySink(iface);
    let figure: *mut d2d_figure = ((*geometry)
        .u
        .path
        .figures
        .offset((*geometry).u.path.figure_count.wrapping_sub(1) as isize)).cast();
    let mut i: UINT32 = 0;

    if (*geometry).u.path.state != D2D_GEOMETRY_STATE_FIGURE {
        (*geometry).u.path.state = D2D_GEOMETRY_STATE_ERROR;
        return;
    }

    while i < count {
        *(*figure)
            .vertex_types
            .offset((*figure).vertex_count.wrapping_sub(1) as isize) = (D2D_VERTEX_TYPE_LINE as u32);
        if d2d_figure_add_vertex(figure, *points.offset(i as isize)) == 0 {
            ERR!("Failed to add vertex.\n");
            return;
        }
        i = i.wrapping_add(1);
    }

    (*geometry).u.path.segment_count = (*geometry).u.path.segment_count.wrapping_add((count as size_t) as _);
}
unsafe extern "system" fn d2d_geometry_sink_AddBeziers(iface: *mut ID2D1GeometrySink, beziers: *const D2D1_BEZIER_SEGMENT, count: UINT32) {
    let geometry: *mut d2d_geometry = impl_from_ID2D1GeometrySink(iface);
    let figure: *mut d2d_figure = ((*geometry).u.path.figures.add(((*geometry).u.path.figure_count - 1) as usize)).cast();
    let mut p: D2D1_POINT_2F = core::mem::zeroed();
    let mut i: UINT32;

    if (*geometry).u.path.state != D2D_GEOMETRY_STATE_FIGURE {
        (*geometry).u.path.state = D2D_GEOMETRY_STATE_ERROR;
        return;
    }

    i = 0;
    while i < count {
        let mut bezier_bounds: D2D1_RECT_F = core::mem::zeroed();

        if d2d_figure_add_original_bezier_controls(figure, 1, &raw const (*beziers.add(i as usize)).point1) == 0
            || d2d_figure_add_original_bezier_controls(figure, 1, &raw const (*beziers.add(i as usize)).point2) == 0
        {
            ERR!("Failed to add cubic Bézier controls.\n");
            (*geometry).u.path.state = D2D_GEOMETRY_STATE_ERROR;
            return;
        }

        /* FIXME: This tries to approximate a cubic Bézier with a quadratic one. */
        p.x = ((*beziers.add(i as usize)).point1.x + (*beziers.add(i as usize)).point2.x) * 0.75f32;
        p.y = ((*beziers.add(i as usize)).point1.y + (*beziers.add(i as usize)).point2.y) * 0.75f32;
        p.x -= ((*(*figure).vertices.add(((*figure).vertex_count - 1) as usize)).x
            + (*beziers.add(i as usize)).point3.x) * 0.25f32;
        p.y -= ((*(*figure).vertices.add(((*figure).vertex_count - 1) as usize)).y
            + (*beziers.add(i as usize)).point3.y) * 0.25f32;
        *(*figure).vertex_types.add(((*figure).vertex_count - 1) as usize) = (D2D_VERTEX_TYPE_BEZIER as u32);

        d2d_rect_get_bezier_bounds(
            &raw mut bezier_bounds,
            (*figure).vertices.add(((*figure).vertex_count - 1) as usize) as *mut D2D1_POINT_2F,
            &raw mut p,
            &raw const (*beziers.add(i as usize)).point3,
        );

        if d2d_figure_add_bezier_controls(figure, 1, &raw mut p) == 0 {
            ERR!("Failed to add bezier control.\n");
            (*geometry).u.path.state = D2D_GEOMETRY_STATE_ERROR;
            return;
        }

        if d2d_figure_add_vertex(figure, (*beziers.add(i as usize)).point3) == 0 {
            ERR!("Failed to add bezier vertex.\n");
            (*geometry).u.path.state = D2D_GEOMETRY_STATE_ERROR;
            return;
        }

        d2d_rect_union(&raw mut (*figure).bounds, &raw mut bezier_bounds);
        i = i.wrapping_add(1);
    }

    (*geometry).u.path.segment_count = (*geometry).u.path.segment_count.wrapping_add((count as usize) as _);
}

unsafe extern "system" fn d2d_geometry_sink_EndFigure(iface: *mut ID2D1GeometrySink, figure_end: D2D1_FIGURE_END) {
    let geometry: *mut d2d_geometry = impl_from_ID2D1GeometrySink(iface);
    let mut figure: *mut d2d_figure = core::ptr::null_mut();

    TRACE!("iface %p, figure_end %#x.\n", iface, figure_end);

    if (*geometry).u.path.state != D2D_GEOMETRY_STATE_FIGURE {
        (*geometry).u.path.state = D2D_GEOMETRY_STATE_ERROR;
        return;
    }

    figure = ((*geometry)
        .u
        .path
        .figures
        .offset((*geometry).u.path.figure_count.wrapping_sub(1 as size_t) as isize)).cast();
    if memcmp(
        (*figure).vertices.offset(0 as isize) as *mut D2D1_POINT_2F as *const core::ffi::c_void,
        (*figure)
            .vertices
            .offset((*figure).vertex_count.wrapping_sub(1 as size_t) as isize)
            as *mut D2D1_POINT_2F as *const core::ffi::c_void,
        core::mem::size_of::<D2D1_POINT_2F>() as size_t,
    ) != 0
    {
        *(*figure)
            .vertex_types
            .offset((*figure).vertex_count.wrapping_sub(1 as size_t) as isize) =
            (D2D_VERTEX_TYPE_LINE as u32);
    } else {
        *(*figure)
            .vertex_types
            .offset((*figure).vertex_count.wrapping_sub(1 as size_t) as isize) =
            (D2D_VERTEX_TYPE_END as u32);
    }
    if figure_end == D2D1_FIGURE_END_CLOSED {
        (*geometry).u.path.segment_count += 1;
        (*figure).flags |= D2D_FIGURE_FLAG_CLOSED;
    }

    if d2d_geometry_add_figure_outline(geometry, figure, figure_end) == 0 {
        ERR!("Failed to add figure outline.\n");
        (*geometry).u.path.state = D2D_GEOMETRY_STATE_ERROR;
        return;
    }

    (*geometry).u.path.state = D2D_GEOMETRY_STATE_OPEN;
}

unsafe extern "C" fn d2d_path_geometry_free_figures(geometry: *mut d2d_geometry) {
    let mut i: size_t;
    if (*geometry).u.path.figures.is_null() {
        return;
    }
    i = 0;
    while i < (*geometry).u.path.figure_count {
        free(
            (*(*geometry).u.path.figures.offset(i as isize)).original_bezier_controls
                as *mut core::ffi::c_void,
        );
        free(
            (*(*geometry).u.path.figures.offset(i as isize)).bezier_controls
                as *mut core::ffi::c_void,
        );
        free(
            (*(*geometry).u.path.figures.offset(i as isize)).vertices as *mut core::ffi::c_void,
        );
        i = i.wrapping_add(1);
    }
    free((*geometry).u.path.figures as *mut core::ffi::c_void);
    (*geometry).u.path.figures = (core::ptr::null_mut::<d2d_figure>()).cast();
    (*geometry).u.path.figures_size = 0;
}

unsafe extern "C" fn d2d_geometry_get_bezier_segment_idx(
    mut geometry: *mut d2d_geometry,
    mut idx: *mut d2d_segment_idx,
    mut next: BOOL,
) -> BOOL {
    if next != 0 {
        (*idx).vertex_idx = (*idx).vertex_idx.wrapping_add(1);
        (*idx).control_idx = (*idx).control_idx.wrapping_add(1);
    }
    while (*idx).figure_idx < (*geometry).u.path.figure_count {
        let mut figure: *mut d2d_figure = (*geometry)
            .u
            .path
            .figures
            .offset((*idx).figure_idx as isize)
            as *mut d2d_figure;
        if !((*figure).bezier_control_count == 0 || ((*figure).flags & D2D_FIGURE_FLAG_HOLLOW) != 0) {
            while (*idx).vertex_idx < (*figure).vertex_count {
                if d2d_vertex_type_is_bezier(
                    *(*figure).vertex_types.offset((*idx).vertex_idx as isize),
                ) != 0
                {
                    return (TRUE) as BOOL;
                }
                (*idx).vertex_idx = (*idx).vertex_idx.wrapping_add(1);
            }
        }
        (*idx).figure_idx = (*idx).figure_idx.wrapping_add(1);
        (*idx).control_idx = 0 as size_t;
        (*idx).vertex_idx = (*idx).control_idx;
    }
    return (FALSE) as BOOL;
}

unsafe extern "C" fn d2d_geometry_get_first_bezier_segment_idx(geometry: *mut d2d_geometry, idx: *mut d2d_segment_idx) -> BOOL {
    memset(idx as *mut ::core::ffi::c_void, 0 as ::core::ffi::c_int, core::mem::size_of::<d2d_segment_idx>() as size_t);

    return d2d_geometry_get_bezier_segment_idx(geometry, idx, (FALSE) as BOOL);
}

unsafe extern "C" fn d2d_geometry_get_next_bezier_segment_idx(geometry: *mut d2d_geometry, idx: *mut d2d_segment_idx) -> BOOL {
    return d2d_geometry_get_bezier_segment_idx(geometry, idx, (TRUE) as BOOL);
}

unsafe extern "C" fn d2d_geometry_check_bezier_overlap(
    geometry: *mut d2d_geometry,
    idx_p: *const d2d_segment_idx,
    idx_q: *const d2d_segment_idx,
) -> BOOL {
    let mut a: [*const D2D1_POINT_2F; 3] = [core::ptr::null::<D2D1_POINT_2F>(); 3];
    let mut b: [*const D2D1_POINT_2F; 3] = [core::ptr::null::<D2D1_POINT_2F>(); 3];
    let mut p: [*const D2D1_POINT_2F; 2] = [core::ptr::null::<D2D1_POINT_2F>(); 2];
    let mut q: *const D2D1_POINT_2F = core::ptr::null::<D2D1_POINT_2F>();
    let mut figure: *const d2d_figure = core::ptr::null::<d2d_figure>();
    let mut v_q: [D2D1_POINT_2F; 3] = core::mem::zeroed();
    let mut v_p: D2D1_POINT_2F = core::mem::zeroed();
    let mut v_qp: D2D1_POINT_2F = core::mem::zeroed();
    let mut i: u32 = 0;
    let mut j: u32 = 0;
    let mut score: u32 = 0;
    let mut det: f32 = 0.0;
    let mut t: f32 = 0.0;

    figure = (*geometry).u.path.figures.offset((*idx_p).figure_idx as isize) as *const d2d_figure;
    a[0] = (*figure).vertices.offset((*idx_p).vertex_idx as isize) as *const D2D1_POINT_2F;
    a[1] = (*figure).bezier_controls.offset((*idx_p).control_idx as isize) as *const D2D1_POINT_2F;
    a[2] = (*figure).vertices.offset(((*idx_p).vertex_idx + 1) as isize) as *const D2D1_POINT_2F;

    figure = (*geometry).u.path.figures.offset((*idx_q).figure_idx as isize) as *const d2d_figure;
    b[0] = (*figure).vertices.offset((*idx_q).vertex_idx as isize) as *const D2D1_POINT_2F;
    b[1] = (*figure).bezier_controls.offset((*idx_q).control_idx as isize) as *const D2D1_POINT_2F;
    b[2] = (*figure).vertices.offset(((*idx_q).vertex_idx + 1) as isize) as *const D2D1_POINT_2F;

    if d2d_point_ccw(a[0], a[1], a[2]) == 0.0f32
        || d2d_point_ccw(b[0], b[1], b[2]) == 0.0f32
    {
        return (FALSE) as BOOL;
    }

    d2d_point_subtract(core::ptr::addr_of_mut!(v_q[0]), b[1], b[0]);
    d2d_point_subtract(core::ptr::addr_of_mut!(v_q[1]), b[2], b[0]);
    d2d_point_subtract(core::ptr::addr_of_mut!(v_q[2]), b[1], b[2]);

    /* Check for intersections between the edges. Strictly speaking we'd only
     * need to check 8 of the 9 possible intersections, since if there's any
     * intersection there has to be a second intersection as well. */
    i = 0;
    while i < 3 {
        d2d_point_subtract(
            core::ptr::addr_of_mut!(v_p),
            a[((i & 1) + 1) as usize],
            a[(i & 2) as usize],
        );
        j = 0;
        while j < 3 {
            det = v_p.x * v_q[j as usize].y - v_p.y * v_q[j as usize].x;
            if !(det == 0.0f32) {
                d2d_point_subtract(
                    core::ptr::addr_of_mut!(v_qp),
                    a[(i & 2) as usize],
                    b[(j & 2) as usize],
                );
                t = (v_q[j as usize].x * v_qp.y - v_q[j as usize].y * v_qp.x) / det;
                if !(t <= 0.0f32 || t >= 1.0f32) {
                    t = (v_p.x * v_qp.y - v_p.y * v_qp.x) / det;
                    if !(t <= 0.0f32 || t >= 1.0f32) {
                        return (TRUE) as BOOL;
                    }
                }
            }
            j = j.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }

    /* Check if one triangle is contained within the other. */
    j = 0;
    score = 0;
    q = a[1];
    p[0] = b[2];
    while j < 3 {
        p[1] = b[j as usize];
        d2d_point_subtract(core::ptr::addr_of_mut!(v_p), p[1], p[0]);
        d2d_point_subtract(core::ptr::addr_of_mut!(v_qp), q, p[0]);

        if ((*q).y < (*p[0]).y) as i32
            != ((*q).y < (*p[1]).y) as i32
            && v_qp.x < v_p.x * (v_qp.y / v_p.y)
        {
            score = score.wrapping_add(1);
        }

        p[0] = p[1];
        j = j.wrapping_add(1);
    }

    if (score & 1) != 0 {
        return (TRUE) as BOOL;
    }

    j = 0;
    score = 0;
    q = b[1];
    p[0] = a[2];
    while j < 3 {
        p[1] = a[j as usize];
        d2d_point_subtract(core::ptr::addr_of_mut!(v_p), p[1], p[0]);
        d2d_point_subtract(core::ptr::addr_of_mut!(v_qp), q, p[0]);

        if ((*q).y < (*p[0]).y) as i32
            != ((*q).y < (*p[1]).y) as i32
            && v_qp.x < v_p.x * (v_qp.y / v_p.y)
        {
            score = score.wrapping_add(1);
        }

        p[0] = p[1];
        j = j.wrapping_add(1);
    }

    return (score & 1) as BOOL;
}

unsafe extern "C" fn d2d_geometry_bezier_ccw(geometry: *mut d2d_geometry, idx: *const d2d_segment_idx) -> f32 {
    let figure: *const d2d_figure = (*geometry).u.path.figures.add((*idx).figure_idx);
    let next: usize = (*idx).vertex_idx.wrapping_add(1 as usize);

    return d2d_point_ccw(
        (*figure).vertices.add((*idx).vertex_idx),
        (*figure).bezier_controls.add((*idx).control_idx),
        (*figure).vertices.add(next),
    );
}

unsafe extern "C" fn d2d_geometry_split_bezier(geometry: *mut d2d_geometry, idx: *const d2d_segment_idx) -> BOOL {
    let mut p: [*const D2D1_POINT_2F; 3] = [core::ptr::null::<D2D1_POINT_2F>(); 3];
    let mut figure: *mut d2d_figure;
    let mut q: [D2D1_POINT_2F; 3] = core::mem::zeroed();
    let mut next: size_t;

    figure = ((*geometry).u.path.figures.add((*idx).figure_idx)).cast();
    p[0] = (*figure).vertices.add((*idx).vertex_idx) as *const D2D1_POINT_2F;
    p[1] = (*figure).bezier_controls.add((*idx).control_idx) as *const D2D1_POINT_2F;
    next = (*idx).vertex_idx.wrapping_add(1);
    p[2] = (*figure).vertices.add(next) as *const D2D1_POINT_2F;

    d2d_point_lerp(core::ptr::addr_of_mut!(q[0]), p[0], p[1], 0.5f32);
    d2d_point_lerp(core::ptr::addr_of_mut!(q[1]), p[1], p[2], 0.5f32);
    d2d_point_lerp(core::ptr::addr_of_mut!(q[2]), core::ptr::addr_of_mut!(q[0]), core::ptr::addr_of_mut!(q[1]), 0.5f32);

    *(*figure).bezier_controls.add((*idx).control_idx) = q[0];
    if d2d_figure_insert_bezier_controls(
        figure,
        (*idx).control_idx.wrapping_add(1),
        1,
        core::ptr::addr_of_mut!(q[1]) as *const D2D1_POINT_2F,
    ) == 0
    {
        return (FALSE) as BOOL;
    }
    if d2d_figure_insert_vertex(
        figure,
        (*idx).vertex_idx.wrapping_add(1),
        q[2],
    ) == 0
    {
        return (FALSE) as BOOL;
    }
    *(*figure).vertex_types.add((*idx).vertex_idx.wrapping_add(1)) = (D2D_VERTEX_TYPE_SPLIT_BEZIER as u32);

    return (TRUE) as BOOL;
}

unsafe extern "C" fn d2d_geometry_resolve_beziers(geometry: *mut d2d_geometry) -> HRESULT {
    let mut idx_p: d2d_segment_idx = d2d_segment_idx {
        figure_idx: 0,
        vertex_idx: 0,
        control_idx: 0,
    };
    let mut idx_q: d2d_segment_idx = d2d_segment_idx {
        figure_idx: 0,
        vertex_idx: 0,
        control_idx: 0,
    };
    let mut b: *mut d2d_curve_vertex = core::ptr::null_mut::<d2d_curve_vertex>();
    let mut p: [*const D2D1_POINT_2F; 3] =
        [core::ptr::null::<D2D1_POINT_2F>(); 3];
    let mut figure: *mut d2d_figure = core::ptr::null_mut::<d2d_figure>();
    let mut bezier_idx: size_t = 0;
    let mut i: size_t = 0;

    if d2d_geometry_get_first_bezier_segment_idx(geometry, core::ptr::addr_of_mut!(idx_p)) == 0 {
        return S_OK;
    }

    /* Split overlapping bezier control triangles. */
    while d2d_geometry_get_next_bezier_segment_idx(geometry, core::ptr::addr_of_mut!(idx_p)) != 0 {
        d2d_geometry_get_first_bezier_segment_idx(geometry, core::ptr::addr_of_mut!(idx_q));
        while idx_q.figure_idx < idx_p.figure_idx || idx_q.vertex_idx < idx_p.vertex_idx {
            while d2d_geometry_check_bezier_overlap(
                geometry,
                core::ptr::addr_of_mut!(idx_p),
                core::ptr::addr_of_mut!(idx_q),
            ) != 0
            {
                if fabsf(d2d_geometry_bezier_ccw(
                    geometry,
                    core::ptr::addr_of_mut!(idx_q),
                )) > fabsf(d2d_geometry_bezier_ccw(
                    geometry,
                    core::ptr::addr_of_mut!(idx_p),
                ))
                {
                    if d2d_geometry_split_bezier(geometry, core::ptr::addr_of_mut!(idx_q)) == 0 {
                        return E_OUTOFMEMORY;
                    }
                    if idx_p.figure_idx == idx_q.figure_idx {
                        idx_p.vertex_idx = idx_p.vertex_idx.wrapping_add(1);
                        idx_p.control_idx = idx_p.control_idx.wrapping_add(1);
                    }
                } else {
                    if d2d_geometry_split_bezier(geometry, core::ptr::addr_of_mut!(idx_p)) == 0 {
                        return E_OUTOFMEMORY;
                    }
                }
            }
            d2d_geometry_get_next_bezier_segment_idx(geometry, core::ptr::addr_of_mut!(idx_q));
        }
    }

    i = 0;
    while i < (*geometry).u.path.figure_count {
        if ((*(*geometry).u.path.figures.add(i as usize)).flags & D2D_FIGURE_FLAG_HOLLOW) != 0 {
            i = i.wrapping_add(1);
            continue;
        }
        (*geometry).fill.bezier_vertex_count = (*geometry).fill.bezier_vertex_count.wrapping_add(
            3usize
                .wrapping_mul((*(*geometry).u.path.figures.add(i as usize)).bezier_control_count),
        );
        i = i.wrapping_add(1);
    }

    (*geometry).fill.bezier_vertices = calloc(
        (*geometry).fill.bezier_vertex_count,
        core::mem::size_of::<d2d_curve_vertex>() as size_t,
    ) as *mut d2d_curve_vertex;
    if (*geometry).fill.bezier_vertices.is_null() {
        ERR!("Failed to allocate bezier vertices array.\n");
        (*geometry).fill.bezier_vertex_count = 0;
        return E_OUTOFMEMORY;
    }

    bezier_idx = 0;
    d2d_geometry_get_first_bezier_segment_idx(geometry, core::ptr::addr_of_mut!(idx_p));
    loop {
        let mut sign: f32 = -1.0f32;

        figure = ((*geometry).u.path.figures.add(idx_p.figure_idx as usize)).cast();
        p[0] =
            (*figure).vertices.add(idx_p.vertex_idx as usize) as *const D2D1_POINT_2F;
        p[1] =
            (*figure).bezier_controls.add(idx_p.control_idx as usize) as *const D2D1_POINT_2F;

        i = idx_p.vertex_idx.wrapping_add(1);
        if d2d_path_geometry_point_inside(geometry, p[1], (FALSE) as BOOL) != 0 {
            sign = 1.0f32;
            d2d_figure_insert_vertex(figure, i, *p[1]);
            /* Inserting a vertex potentially invalidates p[0]. */
            p[0] =
                (*figure).vertices.add(idx_p.vertex_idx as usize) as *const D2D1_POINT_2F;
            i = i.wrapping_add(1);
        }

        if i == (*figure).vertex_count {
            i = 0;
        }
        p[2] = (*figure).vertices.add(i as usize) as *const D2D1_POINT_2F;

        b = (*geometry)
            .fill
            .bezier_vertices
            .add(bezier_idx.wrapping_mul(3) as usize);
        d2d_curve_vertex_set(
            b.add(0 as usize),
            p[0],
            0.0f32,
            0.0f32,
            sign,
        );
        d2d_curve_vertex_set(
            b.add(1 as usize),
            p[1],
            0.5f32,
            0.0f32,
            sign,
        );
        d2d_curve_vertex_set(
            b.add(2 as usize),
            p[2],
            1.0f32,
            1.0f32,
            sign,
        );

        if d2d_geometry_get_next_bezier_segment_idx(geometry, core::ptr::addr_of_mut!(idx_p)) == 0 {
            break;
        }
        bezier_idx = bezier_idx.wrapping_add(1);
    }

    return S_OK;
}

unsafe extern "system" fn d2d_geometry_sink_Close(iface: *mut ID2D1GeometrySink) -> HRESULT {
    let geometry: *mut d2d_geometry = impl_from_ID2D1GeometrySink(iface);
    let mut hr: HRESULT = E_FAIL;

    if (*geometry).u.path.state != D2D_GEOMETRY_STATE_OPEN {
        if (*geometry).u.path.state != D2D_GEOMETRY_STATE_CLOSED {
            (*geometry).u.path.state = D2D_GEOMETRY_STATE_ERROR;
        }
        return D2DERR_WRONG_STATE;
    }
    (*geometry).u.path.state = D2D_GEOMETRY_STATE_CLOSED;

    'done: {
        if d2d_geometry_intersect_self(geometry) == 0 {
            break 'done;
        }
        hr = d2d_geometry_resolve_beziers(geometry);
        if hr < 0 {
            break 'done;
        }
        hr = d2d_path_geometry_triangulate(geometry);
        if hr < 0 {
            break 'done;
        }
    }

    if hr < 0 {
        free((*geometry).fill.bezier_vertices as *mut core::ffi::c_void);
        (*geometry).fill.bezier_vertices = core::ptr::null_mut();
        (*geometry).fill.bezier_vertex_count = 0;
        d2d_path_geometry_free_figures(geometry);
        (*geometry).u.path.state = D2D_GEOMETRY_STATE_ERROR;
    }
    return hr;
}
unsafe extern "system" fn d2d_geometry_sink_AddLine(iface: *mut ID2D1GeometrySink, mut point: D2D1_POINT_2F) {
    d2d_geometry_sink_AddLines(iface, &raw mut point, 1);
}
unsafe extern "system" fn d2d_geometry_sink_AddBezier(iface: *mut ID2D1GeometrySink, bezier: *const D2D1_BEZIER_SEGMENT) {
    d2d_geometry_sink_AddBeziers(iface, bezier, 1);
}
unsafe extern "system" fn d2d_geometry_sink_AddQuadraticBezier(iface: *mut ID2D1GeometrySink, bezier: *const D2D1_QUADRATIC_BEZIER_SEGMENT) {
    ID2D1GeometrySink_AddQuadraticBeziers(iface, bezier, 1);
}
unsafe extern "system" fn d2d_geometry_sink_AddQuadraticBeziers(iface: *mut ID2D1GeometrySink, beziers: *const D2D1_QUADRATIC_BEZIER_SEGMENT, bezier_count: UINT32) {
    let geometry: *mut d2d_geometry = impl_from_ID2D1GeometrySink(iface);
    let figure: *mut d2d_figure = (*geometry).u.path.figures.offset(((*geometry).u.path.figure_count.wrapping_sub(1 as size_t)) as isize) as *mut d2d_figure;
    let mut i: u32;

    if (*geometry).u.path.state != D2D_GEOMETRY_STATE_FIGURE {
        (*geometry).u.path.state = D2D_GEOMETRY_STATE_ERROR;
        return;
    }

    i = 0;
    while i < bezier_count {
        let mut bezier_bounds: D2D1_RECT_F = core::mem::zeroed();
        let mut p: [D2D1_POINT_2F; 2] = core::mem::zeroed();

        /* Construct a cubic curve. */
        d2d_point_lerp(
            (&raw mut p as *mut D2D1_POINT_2F).offset(0 as isize) as *mut D2D1_POINT_2F,
            (*figure).vertices.offset(((*figure).vertex_count.wrapping_sub(1 as size_t)) as isize) as *mut D2D1_POINT_2F,
            &raw const (*beziers.offset(i as isize)).point1,
            2.0f32 / 3.0f32,
        );
        d2d_point_lerp(
            (&raw mut p as *mut D2D1_POINT_2F).offset(1 as isize) as *mut D2D1_POINT_2F,
            &raw const (*beziers.offset(i as isize)).point2,
            &raw const (*beziers.offset(i as isize)).point1,
            2.0f32 / 3.0f32,
        );
        if d2d_figure_add_original_bezier_controls(figure, 2 as size_t, &raw mut p as *mut D2D1_POINT_2F) == 0 {
            ERR!("Failed to add cubic Bézier controls.\n");
            (*geometry).u.path.state = D2D_GEOMETRY_STATE_ERROR;
            return;
        }

        d2d_rect_get_bezier_bounds(
            &raw mut bezier_bounds,
            (*figure).vertices.offset(((*figure).vertex_count.wrapping_sub(1 as size_t)) as isize) as *mut D2D1_POINT_2F,
            &raw const (*beziers.offset(i as isize)).point1,
            &raw const (*beziers.offset(i as isize)).point2,
        );

        *(*figure).vertex_types.offset(((*figure).vertex_count.wrapping_sub(1 as size_t)) as isize) = (D2D_VERTEX_TYPE_BEZIER as u32);
        if d2d_figure_add_bezier_controls(figure, 1 as size_t, &raw const (*beziers.offset(i as isize)).point1) == 0 {
            ERR!("Failed to add bezier.\n");
            (*geometry).u.path.state = D2D_GEOMETRY_STATE_ERROR;
            return;
        }

        if d2d_figure_add_vertex(figure, (*beziers.offset(i as isize)).point2) == 0 {
            ERR!("Failed to add bezier vertex.\n");
            (*geometry).u.path.state = D2D_GEOMETRY_STATE_ERROR;
            return;
        }

        d2d_rect_union(&raw mut (*figure).bounds, &raw mut bezier_bounds);
        i = i.wrapping_add(1);
    }

    (*geometry).u.path.segment_count = (*geometry).u.path.segment_count.wrapping_add((bezier_count as size_t) as _);
}
unsafe extern "system" fn d2d_geometry_sink_AddArc(iface: *mut ID2D1GeometrySink, arc: *const D2D1_ARC_SEGMENT) {
    let geometry: *mut d2d_geometry = impl_from_ID2D1GeometrySink(iface);
    FIXME!("iface %p, arc %p stub!\n", iface, arc);
    if (*geometry).u.path.state != D2D_GEOMETRY_STATE_FIGURE {
        (*geometry).u.path.state = D2D_GEOMETRY_STATE_ERROR;
        return;
    }
    if d2d_figure_add_vertex(
        (*geometry).u.path.figures.offset(((*geometry).u.path.figure_count - 1) as isize) as *mut d2d_figure,
        (*arc).point,
    ) == 0
    {
        ERR!("Failed to add vertex.\n");
        return;
    }
    (*geometry).u.path.segment_count += 1;
}

unsafe extern "C" fn impl_from_ID2D1PathGeometry1(iface: *mut ID2D1PathGeometry1) -> *mut d2d_geometry {
    return CONTAINING_RECORD!(iface, d2d_geometry, ID2D1Geometry_iface);
}

unsafe extern "system" fn d2d_path_geometry_QueryInterface(iface: *mut ID2D1PathGeometry1, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1PathGeometry1))
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1PathGeometry))
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1Geometry))
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1Resource))
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IUnknown))
    {
        ID2D1PathGeometry1_AddRef(iface);
        *out = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!("%s not implemented, returning E_NOINTERFACE.\n", debugstr_guid(iid));

    *out = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn d2d_path_geometry_AddRef(iface: *mut ID2D1PathGeometry1) -> ULONG {
    let geometry: *mut d2d_geometry = impl_from_ID2D1PathGeometry1(iface);
    let refcount: ULONG = InterlockedIncrement(
        core::ptr::addr_of_mut!((*geometry).refcount) as *mut core::ffi::c_long,
    ) as ULONG;

    WINE_TRACE!("%p increasing refcount to %lu.\n", iface, refcount);

    return refcount;
}

unsafe extern "system" fn d2d_path_geometry_Release(iface: *mut ID2D1PathGeometry1) -> ULONG {
    let geometry: *mut d2d_geometry = impl_from_ID2D1PathGeometry1(iface);
    let refcount: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*geometry).refcount) as *mut core::ffi::c_long,
    ) as ULONG;

    TRACE!("%p decreasing refcount to %lu.\n", iface, refcount);

    if refcount == 0 {
        d2d_path_geometry_free_figures(geometry);
        d2d_geometry_cleanup(geometry);
        free(geometry as *mut core::ffi::c_void);
    }

    return refcount;
}

unsafe extern "system" fn d2d_path_geometry_GetFactory(iface: *mut ID2D1PathGeometry1, factory: *mut *mut ID2D1Factory) {
    let mut geometry: *mut d2d_geometry = impl_from_ID2D1PathGeometry1(iface);
    *factory = (*geometry).factory;
    ID2D1Factory_AddRef(*factory);
}
unsafe extern "system" fn d2d_path_geometry_GetBounds(
    mut iface: *mut ID2D1PathGeometry1,
    mut transform: *const D2D1_MATRIX_3X2_F,
    mut bounds: *mut D2D1_RECT_F,
) -> HRESULT {
    let mut geometry: *mut d2d_geometry = impl_from_ID2D1PathGeometry1(iface);
    let mut i: size_t = 0;
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        TRACE!("iface %p, transform %p, bounds %p.\n", iface, transform, bounds);
    }
    if (*geometry).u.path.state as ::core::ffi::c_uint
        != D2D_GEOMETRY_STATE_CLOSED as ::core::ffi::c_uint
    {
        return D2DERR_WRONG_STATE;
    }
    (*bounds).left = FLT_MAX;
    (*bounds).top = FLT_MAX;
    (*bounds).right = -FLT_MAX;
    (*bounds).bottom = -FLT_MAX;
    if transform.is_null() {
        if (*geometry).u.path.bounds.left > (*geometry).u.path.bounds.right
            && ((isinf!((*geometry).u.path.bounds.left as f64)) == 0)
        {
            i = 0 as size_t;
            while i < (*geometry).u.path.figure_count {
                if !((*(*geometry).u.path.figures.add(i as usize)).flags
                    & D2D_FIGURE_FLAG_HOLLOW
                    != 0)
                {
                    d2d_rect_union(
                        &raw mut (*geometry).u.path.bounds,
                        &raw mut (*(*geometry).u.path.figures.add(i as usize)).bounds,
                    );
                }
                i = i.wrapping_add(1);
            }
            if (*geometry).u.path.bounds.left > (*geometry).u.path.bounds.right {
                (*geometry).u.path.bounds.left = INFINITY;
                (*geometry).u.path.bounds.right = FLT_MAX;
                (*geometry).u.path.bounds.top = INFINITY;
                (*geometry).u.path.bounds.bottom = FLT_MAX;
            }
        }
        *bounds = (*geometry).u.path.bounds;
        return S_OK;
    }
    i = 0 as size_t;
    while i < (*geometry).u.path.figure_count {
        let mut figure: *const d2d_figure =
            (*geometry).u.path.figures.add(i as usize) as *mut d2d_figure;
        let mut type_: d2d_vertex_type = (D2D_VERTEX_TYPE_NONE) as d2d_vertex_type;
        let mut bezier_bounds: D2D1_RECT_F = D2D_RECT_F {
            left: 0.,
            top: 0.,
            right: 0.,
            bottom: 0.,
        };
        let mut p: D2D1_POINT_2F = D2D_POINT_2F { x: 0., y: 0. };
        let mut p1: D2D1_POINT_2F = D2D_POINT_2F { x: 0., y: 0. };
        let mut p2: D2D1_POINT_2F = D2D_POINT_2F { x: 0., y: 0. };
        let mut j: size_t = 0;
        let mut bezier_idx: size_t = 0;
        if !((*figure).flags & D2D_FIGURE_FLAG_HOLLOW != 0) {
            j = 0 as size_t;
            while j < (*figure).vertex_count {
                if *(*figure).vertex_types.add(j as usize) as ::core::ffi::c_uint
                    == D2D_VERTEX_TYPE_NONE as ::core::ffi::c_uint
                {
                    j = j.wrapping_add(1);
                } else {
                    p = *(*figure).vertices.add(j as usize);
                    type_ = *(*figure).vertex_types.add(j as usize);
                    d2d_point_transform(&raw mut p, transform, p.x, p.y);
                    d2d_rect_expand(bounds, &raw mut p);
                    break;
                }
            }
            bezier_idx = 0 as size_t;
            j = j.wrapping_add(1);
            while j < (*figure).vertex_count {
                let mut next_type: d2d_vertex_type = (D2D_VERTEX_TYPE_NONE) as d2d_vertex_type;
                next_type = *(*figure).vertex_types.add(j as usize);
                if !(next_type as ::core::ffi::c_uint
                    == D2D_VERTEX_TYPE_NONE as ::core::ffi::c_uint
                    || d2d_vertex_type_is_split_bezier(next_type) != 0)
                {
                    let t_: ::core::ffi::c_uint = type_ as ::core::ffi::c_uint;
                    if t_ == D2D_VERTEX_TYPE_LINE as ::core::ffi::c_uint {
                        p = *(*figure).vertices.add(j as usize);
                        d2d_point_transform(&raw mut p, transform, p.x, p.y);
                        d2d_rect_expand(bounds, &raw mut p);
                    } else if t_ == D2D_VERTEX_TYPE_BEZIER as ::core::ffi::c_uint {
                        /* FIXME: This attempts to approximate a cubic Bézier with
                         * a quadratic one. */
                        let fresh32 = bezier_idx;
                        bezier_idx = bezier_idx.wrapping_add(1);
                        p1 = *(*figure).original_bezier_controls.add(fresh32 as usize);
                        d2d_point_transform(&raw mut p1, transform, p1.x, p1.y);
                        let fresh33 = bezier_idx;
                        bezier_idx = bezier_idx.wrapping_add(1);
                        p2 = *(*figure).original_bezier_controls.add(fresh33 as usize);
                        d2d_point_transform(&raw mut p2, transform, p2.x, p2.y);
                        p1.x = (p1.x + p2.x) * 0.75f32;
                        p1.y = (p1.y + p2.y) * 0.75f32;
                        p2 = *(*figure).vertices.add(j as usize);
                        d2d_point_transform(&raw mut p2, transform, p2.x, p2.y);
                        p1.x -= (p.x + p2.x) * 0.25f32;
                        p1.y -= (p.y + p2.y) * 0.25f32;

                        d2d_rect_get_bezier_bounds(
                            &raw mut bezier_bounds,
                            &raw mut p,
                            &raw mut p1,
                            &raw mut p2,
                        );
                        d2d_rect_union(bounds, &raw mut bezier_bounds);
                        p = p2;
                    } else {
                        if (*__wine_dbch___default).flags as ::core::ffi::c_int
                            & (1 as ::core::ffi::c_int)
                                << __WINE_DBCL_FIXME as ::core::ffi::c_int
                            != 0
                        {
                            FIXME!("Unhandled vertex type %#x.\n", type_ as ::core::ffi::c_uint);
                        }
                        p = *(*figure).vertices.add(j as usize);
                        d2d_point_transform(&raw mut p, transform, p.x, p.y);
                        d2d_rect_expand(bounds, &raw mut p);
                    }
                    type_ = next_type;
                }
                j = j.wrapping_add(1);
            }
        }
        i = i.wrapping_add(1);
    }
    if (*bounds).left > (*bounds).right {
        (*bounds).left = INFINITY;
        (*bounds).right = FLT_MAX;
        (*bounds).top = INFINITY;
        (*bounds).bottom = FLT_MAX;
    }
    return S_OK;
}
unsafe extern "system" fn d2d_path_geometry_GetWidenedBounds(
    iface: *mut ID2D1PathGeometry1,
    stroke_width: f32,
    stroke_style: *mut ID2D1StrokeStyle,
    transform: *const D2D1_MATRIX_3X2_F,
    tolerance: f32,
    bounds: *mut D2D1_RECT_F,
) -> HRESULT {
    // FIXME("iface %p, stroke_width %.8e, stroke_style %p, transform %p, tolerance %.8e, bounds %p stub!\n", iface, stroke_width, stroke_style, transform, tolerance, bounds);
    E_NOTIMPL
}

unsafe extern "system" fn d2d_path_geometry_StrokeContainsPoint(
    iface: *mut ID2D1PathGeometry1,
    mut point: D2D1_POINT_2F,
    stroke_width: f32,
    stroke_style: *mut ID2D1StrokeStyle,
    mut transform: *const D2D1_MATRIX_3X2_F,
    mut tolerance: f32,
    contains: *mut BOOL,
) -> HRESULT {
    let geometry: *mut d2d_geometry = impl_from_ID2D1PathGeometry1(iface);
    let mut type_0: d2d_vertex_type = (D2D_VERTEX_TYPE_NONE) as d2d_vertex_type;
    let mut i: u32 = 0;
    let mut j: u32 = 0;
    let mut bezier_idx: u32 = 0;
    let mut b: D2D1_BEZIER_SEGMENT = D2D1_BEZIER_SEGMENT {
        point1: D2D_POINT_2F { x: 0.0, y: 0.0 },
        point2: D2D_POINT_2F { x: 0.0, y: 0.0 },
        point3: D2D_POINT_2F { x: 0.0, y: 0.0 },
    };
    let mut p: D2D1_POINT_2F = D2D_POINT_2F { x: 0.0, y: 0.0 };
    let mut p1: D2D1_POINT_2F = D2D_POINT_2F { x: 0.0, y: 0.0 };

    if !stroke_style.is_null() {
        FIXME!("Ignoring stroke style %p.\n", stroke_style);
    }

    if transform.is_null() {
        transform = core::ptr::addr_of!(identity);
    }

    if tolerance <= 0.0f32 {
        tolerance = D2D1_DEFAULT_FLATTENING_TOLERANCE as f32; // C: (0.25f); bindgen emits f64
    }

    *contains = (FALSE as i32);
    i = 0;
    while (i as usize) < (*geometry).u.path.figure_count {
        let figure: *const d2d_figure = (*geometry).u.path.figures.offset(i as isize);

        j = 0;
        while (j as usize) < (*figure).vertex_count {
            if *(*figure).vertex_types.offset(j as isize) == (D2D_VERTEX_TYPE_NONE as u32) {
                j = j.wrapping_add(1);
            } else {
                p = *(*figure).vertices.offset(j as isize);
                type_0 = *(*figure).vertex_types.offset(j as isize);
                break;
            }
        }

        bezier_idx = 0;
        j = j.wrapping_add(1);
        while (j as usize) < (*figure).vertex_count {
            let next_type: d2d_vertex_type = *(*figure).vertex_types.offset(j as isize);
            if next_type == (D2D_VERTEX_TYPE_NONE as d2d_vertex_type)
                || d2d_vertex_type_is_split_bezier(next_type) != 0
            {
                j = j.wrapping_add(1);
                continue;
            }

            match (type_0 as u32) as i32 {
                D2D_VERTEX_TYPE_LINE => {
                    p1 = *(*figure).vertices.offset(j as isize);
                    *contains = d2d_point_on_line_segment(
                        core::ptr::addr_of_mut!(point),
                        core::ptr::addr_of_mut!(p),
                        core::ptr::addr_of_mut!(p1),
                        transform,
                        stroke_width * 0.5f32,
                        tolerance,
                    );
                    p = p1;
                }
                D2D_VERTEX_TYPE_BEZIER => {
                    let fresh30 = bezier_idx;
                    bezier_idx = bezier_idx.wrapping_add(1);
                    b.point1 = *(*figure).original_bezier_controls.offset(fresh30 as isize);
                    let fresh31 = bezier_idx;
                    bezier_idx = bezier_idx.wrapping_add(1);
                    b.point2 = *(*figure).original_bezier_controls.offset(fresh31 as isize);
                    b.point3 = *(*figure).vertices.offset(j as isize);
                    *contains = d2d_point_on_bezier_segment(
                        core::ptr::addr_of_mut!(point),
                        core::ptr::addr_of_mut!(p),
                        core::ptr::addr_of_mut!(b),
                        transform,
                        stroke_width,
                        tolerance,
                    );
                    p = b.point3;
                }
                _ => {
                    FIXME!("Unhandled vertex type %#x.\n", type_0 as u32);
                    p = *(*figure).vertices.offset(j as isize);
                }
            }
            if *contains != 0 {
                return S_OK;
            }
            type_0 = next_type;
            j = j.wrapping_add(1);
        }

        if type_0 as u32 == (D2D_VERTEX_TYPE_LINE as u32) {
            p1 = *(*figure).vertices.offset(0 as isize);
            if ((*figure).flags & D2D_FIGURE_FLAG_CLOSED) != 0 {
                *contains = d2d_point_on_line_segment(
                    core::ptr::addr_of_mut!(point),
                    core::ptr::addr_of_mut!(p),
                    core::ptr::addr_of_mut!(p1),
                    transform,
                    stroke_width * 0.5f32,
                    tolerance,
                );
            }
        }

        if *contains != 0 {
            return S_OK;
        }
        i = i.wrapping_add(1);
    }

    return S_OK;
}

unsafe extern "system" fn d2d_path_geometry_FillContainsPoint(
    mut iface: *mut ID2D1PathGeometry1,
    mut point: D2D1_POINT_2F,
    mut transform: *const D2D1_MATRIX_3X2_F,
    mut tolerance: ::core::ffi::c_float,
    mut contains: *mut BOOL,
) -> HRESULT {
    let mut geometry: *mut d2d_geometry = impl_from_ID2D1PathGeometry1(iface);
    let mut g_i: D2D1_MATRIX_3X2_F = D2D_MATRIX_3X2_F {
        __bindgen_anon_1: D2D_MATRIX_3X2_F__bindgen_ty_1 { __bindgen_anon_1: D2D_MATRIX_3X2_F__bindgen_ty_1__bindgen_ty_1 {
                m11: 0.,
                m12: 0.,
                m21: 0.,
                m22: 0.,
                dx: 0.,
                dy: 0.,
            },
        },
    };
    WINE_TRACE!("iface %p, point %s, transform %p, tolerance %.8e, contains %p.\n", iface, debug_d2d_point_2f(&raw mut point), transform, tolerance as ::core::ffi::c_double, contains);
    if !transform.is_null() {
        if d2d_matrix_invert(&raw mut g_i, transform) == 0 {
            return D2DERR_UNSUPPORTED_OPERATION;
        }
        d2d_point_transform(&raw mut point, &raw mut g_i, point.x, point.y);
    }
    *contains = (d2d_path_geometry_point_inside(geometry, &raw mut point, (FALSE) as BOOL) != 0)
        as ::core::ffi::c_int as BOOL;
    WINE_TRACE!("-> %#x.\n", *contains);
    return S_OK;
}
unsafe extern "system" fn d2d_path_geometry_CompareWithGeometry(
    iface: *mut ID2D1PathGeometry1,
    geometry: *mut ID2D1Geometry,
    transform: *const D2D1_MATRIX_3X2_F,
    tolerance: f32,
    relation: *mut D2D1_GEOMETRY_RELATION,
) -> HRESULT {
    // FIXME("iface %p, geometry %p, transform %p, tolerance %.8e, relation %p stub!\n", iface, geometry, transform, tolerance, relation);
    E_NOTIMPL
}

unsafe extern "C" fn d2d_geometry_flatten_cubic(
    mut sink: *mut ID2D1SimplifiedGeometrySink,
    mut p0: *const D2D1_POINT_2F,
    mut b: *const D2D1_BEZIER_SEGMENT,
    mut tolerance: f32,
) {
    let mut b0: D2D1_BEZIER_SEGMENT = D2D1_BEZIER_SEGMENT {
        point1: D2D_POINT_2F { x: 0., y: 0. },
        point2: D2D_POINT_2F { x: 0., y: 0. },
        point3: D2D_POINT_2F { x: 0., y: 0. },
    };
    let mut b1: D2D1_BEZIER_SEGMENT = D2D1_BEZIER_SEGMENT {
        point1: D2D_POINT_2F { x: 0., y: 0. },
        point2: D2D_POINT_2F { x: 0., y: 0. },
        point3: D2D_POINT_2F { x: 0., y: 0. },
    };
    let mut q: D2D1_POINT_2F = D2D_POINT_2F { x: 0., y: 0. };
    let mut d: f32 = 0.;
    d2d_point_lerp(&raw mut q, p0, &raw const (*b).point2, 0.5f32);
    d2d_point_subtract(&raw mut q, &raw const (*b).point1, &raw mut q);
    d = fabsf(q.x) + fabsf(q.y);
    d2d_point_lerp(
        &raw mut q,
        &raw const (*b).point1,
        &raw const (*b).point3,
        0.5f32,
    );
    d2d_point_subtract(&raw mut q, &raw const (*b).point2, &raw mut q);
    d += fabsf(q.x) + fabsf(q.y);
    if d < tolerance {
        ID2D1SimplifiedGeometrySink_AddLines(sink, &raw const (*b).point3, 1);
        return;
    }
    d2d_point_lerp(
        &raw mut q,
        &raw const (*b).point1,
        &raw const (*b).point2,
        0.5f32,
    );
    b1.point3 = (*b).point3;
    d2d_point_lerp(
        &raw mut b1.point2,
        &raw mut b1.point3,
        &raw const (*b).point2,
        0.5f32,
    );
    d2d_point_lerp(&raw mut b1.point1, &raw mut b1.point2, &raw mut q, 0.5f32);
    d2d_point_lerp(&raw mut b0.point1, p0, &raw const (*b).point1, 0.5f32);
    d2d_point_lerp(&raw mut b0.point2, &raw mut b0.point1, &raw mut q, 0.5f32);
    d2d_point_lerp(
        &raw mut b0.point3,
        &raw mut b0.point2,
        &raw mut b1.point1,
        0.5f32,
    );
    d2d_geometry_flatten_cubic(sink, p0, &raw mut b0, tolerance);
    ID2D1SimplifiedGeometrySink_SetSegmentFlags(sink, D2D1_PATH_SEGMENT_FORCE_ROUND_LINE_JOIN);
    d2d_geometry_flatten_cubic(sink, &raw mut b0.point3, &raw mut b1, tolerance);
    ID2D1SimplifiedGeometrySink_SetSegmentFlags(sink, D2D1_PATH_SEGMENT_NONE);
}

unsafe extern "system" fn d2d_path_geometry_Simplify(
    mut iface: *mut ID2D1PathGeometry1,
    mut option: D2D1_GEOMETRY_SIMPLIFICATION_OPTION,
    mut transform: *const D2D1_MATRIX_3X2_F,
    mut tolerance: f32,
    mut sink: *mut ID2D1SimplifiedGeometrySink,
) -> HRESULT {
    let mut geometry: *mut d2d_geometry = impl_from_ID2D1PathGeometry1(iface);
    let mut type_0: d2d_vertex_type = (D2D_VERTEX_TYPE_NONE) as d2d_vertex_type;
    let mut i: ::core::ffi::c_uint = 0;
    let mut j: ::core::ffi::c_uint = 0;
    let mut bezier_idx: ::core::ffi::c_uint = 0;
    let mut begin: D2D1_FIGURE_BEGIN = D2D1_FIGURE_BEGIN_FILLED;
    let mut b: D2D1_BEZIER_SEGMENT = core::mem::zeroed();
    let mut end: D2D1_FIGURE_END = D2D1_FIGURE_END_OPEN;
    let mut p: D2D1_POINT_2F = core::mem::zeroed();

    ID2D1SimplifiedGeometrySink_SetFillMode(sink, (*geometry).u.path.fill_mode);
    i = 0 as ::core::ffi::c_uint;
    while (i as usize) < (*geometry).u.path.figure_count {
        let mut figure: *const d2d_figure = (*geometry).u.path.figures.add(i as usize);

        j = 0 as ::core::ffi::c_uint;
        while (j as usize) < (*figure).vertex_count {
            if *(*figure).vertex_types.add(j as usize) as ::core::ffi::c_uint
                == D2D_VERTEX_TYPE_NONE as ::core::ffi::c_uint
            {
                j = j.wrapping_add(1);
            } else {
                p = *(*figure).vertices.add(j as usize);
                if !transform.is_null() {
                    d2d_point_transform(&raw mut p, transform, p.x, p.y);
                }
                begin = (if (*figure).flags & D2D_FIGURE_FLAG_HOLLOW != 0 {
                    D2D1_FIGURE_BEGIN_HOLLOW as ::core::ffi::c_int
                } else {
                    D2D1_FIGURE_BEGIN_FILLED as ::core::ffi::c_int
                }) as D2D1_FIGURE_BEGIN;
                ID2D1SimplifiedGeometrySink_BeginFigure(sink, p, begin);
                type_0 = *(*figure).vertex_types.add(j as usize);
                break;
            }
        }

        bezier_idx = 0 as ::core::ffi::c_uint;
        j = j.wrapping_add(1);
        while (j as usize) < (*figure).vertex_count {
            let mut next_type: d2d_vertex_type = (D2D_VERTEX_TYPE_NONE) as d2d_vertex_type;
            next_type = *(*figure).vertex_types.add(j as usize);
            if !(next_type as ::core::ffi::c_uint
                == D2D_VERTEX_TYPE_NONE as ::core::ffi::c_uint
                || d2d_vertex_type_is_split_bezier(next_type) != 0)
            {
                let __sw: ::core::ffi::c_uint = type_0 as ::core::ffi::c_uint;
                if __sw == D2D_VERTEX_TYPE_LINE as ::core::ffi::c_uint {
                    p = *(*figure).vertices.add(j as usize);
                    if !transform.is_null() {
                        d2d_point_transform(&raw mut p, transform, p.x, p.y);
                    }
                    ID2D1SimplifiedGeometrySink_AddLines(sink, &raw mut p, 1 as UINT32);
                } else if __sw == D2D_VERTEX_TYPE_BEZIER as ::core::ffi::c_uint {
                    let fresh28 = bezier_idx;
                    bezier_idx = bezier_idx.wrapping_add(1);
                    b.point1 = *(*figure).original_bezier_controls.add(fresh28 as usize);
                    let fresh29 = bezier_idx;
                    bezier_idx = bezier_idx.wrapping_add(1);
                    b.point2 = *(*figure).original_bezier_controls.add(fresh29 as usize);
                    b.point3 = *(*figure).vertices.add(j as usize);
                    if !transform.is_null() {
                        d2d_point_transform(
                            &raw mut b.point1,
                            transform,
                            b.point1.x,
                            b.point1.y,
                        );
                        d2d_point_transform(
                            &raw mut b.point2,
                            transform,
                            b.point2.x,
                            b.point2.y,
                        );
                        d2d_point_transform(
                            &raw mut b.point3,
                            transform,
                            b.point3.x,
                            b.point3.y,
                        );
                    }

                    if option as ::core::ffi::c_uint
                        == D2D1_GEOMETRY_SIMPLIFICATION_OPTION_LINES as ::core::ffi::c_uint
                    {
                        d2d_geometry_flatten_cubic(sink, &raw mut p, &raw mut b, tolerance);
                    } else {
                        ID2D1SimplifiedGeometrySink_AddBeziers(sink, &raw mut b, 1 as UINT32);
                    }
                    p = b.point3;
                } else {
                    FIXME!("Unhandled vertex type %#x.\n", type_0 as ::core::ffi::c_uint);
                    p = *(*figure).vertices.add(j as usize);
                    if !transform.is_null() {
                        d2d_point_transform(&raw mut p, transform, p.x, p.y);
                    }
                    ID2D1SimplifiedGeometrySink_AddLines(sink, &raw mut p, 1 as UINT32);
                }
                type_0 = next_type;
            }
            j = j.wrapping_add(1);
        }

        end = (if (*figure).flags & D2D_FIGURE_FLAG_CLOSED != 0 {
            D2D1_FIGURE_END_CLOSED as ::core::ffi::c_int
        } else {
            D2D1_FIGURE_END_OPEN as ::core::ffi::c_int
        }) as D2D1_FIGURE_END;
        ID2D1SimplifiedGeometrySink_EndFigure(sink, end);
        i = i.wrapping_add(1);
    }

    return S_OK;
}
unsafe extern "system" fn d2d_path_geometry_Tessellate(
    iface: *mut ID2D1PathGeometry1,
    transform: *const D2D1_MATRIX_3X2_F,
    tolerance: f32,
    sink: *mut ID2D1TessellationSink,
) -> HRESULT {
    // FIXME("iface %p, transform %p, tolerance %.8e, sink %p stub!\n", iface, transform, tolerance, sink);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_path_geometry_CombineWithGeometry(
    iface: *mut ID2D1PathGeometry1,
    geometry: *mut ID2D1Geometry,
    combine_mode: D2D1_COMBINE_MODE,
    transform: *const D2D1_MATRIX_3X2_F,
    tolerance: f32,
    sink: *mut ID2D1SimplifiedGeometrySink,
) -> HRESULT {
    // FIXME("iface %p, geometry %p, combine_mode %#x, transform %p, tolerance %.8e, sink %p stub!\n", iface, geometry, combine_mode, transform, tolerance, sink);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_path_geometry_Outline(
    iface: *mut ID2D1PathGeometry1,
    transform: *const D2D1_MATRIX_3X2_F,
    tolerance: f32,
    sink: *mut ID2D1SimplifiedGeometrySink,
) -> HRESULT {
    // FIXME("iface %p, transform %p, tolerance %.8e, sink %p stub!\n", iface, transform, tolerance, sink);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_path_geometry_ComputeArea(
    iface: *mut ID2D1PathGeometry1,
    transform: *const D2D1_MATRIX_3X2_F,
    tolerance: f32,
    area: *mut f32,
) -> HRESULT {
    // FIXME("iface %p, transform %p, tolerance %.8e, area %p stub!\n", iface, transform, tolerance, area);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_path_geometry_ComputeLength(
    iface: *mut ID2D1PathGeometry1,
    transform: *const D2D1_MATRIX_3X2_F,
    tolerance: f32,
    length: *mut f32,
) -> HRESULT {
    // FIXME("iface %p, transform %p, tolerance %.8e, length %p stub!\n", iface, transform, tolerance, length);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_path_geometry_ComputePointAtLength(
    iface: *mut ID2D1PathGeometry1,
    length: f32,
    transform: *const D2D1_MATRIX_3X2_F,
    tolerance: f32,
    point: *mut D2D1_POINT_2F,
    tangent: *mut D2D1_POINT_2F,
) -> HRESULT {
    // FIXME("iface %p, length %.8e, transform %p, tolerance %.8e, point %p, tangent %p stub!\n", iface, length, transform, tolerance, point, tangent);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_path_geometry_Widen(
    iface: *mut ID2D1PathGeometry1,
    stroke_width: f32,
    stroke_style: *mut ID2D1StrokeStyle,
    transform: *const D2D1_MATRIX_3X2_F,
    tolerance: f32,
    sink: *mut ID2D1SimplifiedGeometrySink,
) -> HRESULT {
    // FIXME("iface %p, stroke_width %.8e, stroke_style %p, transform %p, tolerance %.8e, sink %p stub!\n", iface, stroke_width, stroke_style, transform, tolerance, sink);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_path_geometry_Open(iface: *mut ID2D1PathGeometry1, sink: *mut *mut ID2D1GeometrySink) -> HRESULT {
    let mut geometry: *mut d2d_geometry = impl_from_ID2D1PathGeometry1(iface);

    if (*geometry).u.path.state != D2D_GEOMETRY_STATE_INITIAL {
        return D2DERR_WRONG_STATE;
    }

    *sink = core::ptr::addr_of_mut!((*geometry).u.path.ID2D1GeometrySink_iface);
    ID2D1GeometrySink_AddRef(*sink);

    (*geometry).u.path.state = D2D_GEOMETRY_STATE_OPEN;

    return S_OK;
}
unsafe extern "system" fn d2d_path_geometry_Stream(
    iface: *mut ID2D1PathGeometry1,
    sink: *mut ID2D1GeometrySink,
) -> HRESULT {
    // FIXME("iface %p, sink %p stub!\n", iface, sink);
    E_NOTIMPL
}

unsafe extern "system" fn d2d_path_geometry_GetSegmentCount(iface: *mut ID2D1PathGeometry1, count: *mut UINT32) -> HRESULT {
    let geometry: *mut d2d_geometry = impl_from_ID2D1PathGeometry1(iface);

    if (*geometry).u.path.state != D2D_GEOMETRY_STATE_CLOSED {
        return D2DERR_WRONG_STATE;
    }

    *count = (*geometry).u.path.segment_count;

    return S_OK;
}
unsafe extern "system" fn d2d_path_geometry_GetFigureCount(iface: *mut ID2D1PathGeometry1, count: *mut UINT32) -> HRESULT {
    let geometry: *mut d2d_geometry = impl_from_ID2D1PathGeometry1(iface);

    TRACE!("iface %p, count %p.\n", iface, count);

    if (*geometry).u.path.state != D2D_GEOMETRY_STATE_CLOSED {
        return D2DERR_WRONG_STATE;
    }

    *count = (*geometry).u.path.figure_count as UINT32;

    return S_OK;
}
unsafe extern "system" fn d2d_path_geometry1_ComputePointAndSegmentAtLength(
    iface: *mut ID2D1PathGeometry1,
    length: f32,
    start_segment: UINT32,
    transform: *const D2D1_MATRIX_3X2_F,
    tolerance: f32,
    point_desc: *mut D2D1_POINT_DESCRIPTION,
) -> HRESULT {
    // FIXME("iface %p, length %.8e, start_segment %u, transform %p, tolerance %.8e, point_desc %p.\n", iface, length, start_segment, transform, tolerance, point_desc);
    E_NOTIMPL
}
#[no_mangle]
pub unsafe extern "C" fn d2d_path_geometry_init(
    mut geometry: *mut d2d_geometry,
    mut factory: *mut ID2D1Factory,
) {
    d2d_geometry_init(
        geometry,
        factory,
        &raw const identity,
        &raw const d2d_path_geometry_vtbl as *mut ID2D1GeometryVtbl,
    );
    (*geometry).u.path.ID2D1GeometrySink_iface.lpVtbl =
        &raw const d2d_geometry_sink_vtbl as *const ID2D1GeometrySinkVtbl;
    (*geometry).u.path.bounds.left = FLT_MAX;
    (*geometry).u.path.bounds.right = -FLT_MAX;
    (*geometry).u.path.bounds.top = FLT_MAX;
    (*geometry).u.path.bounds.bottom = -FLT_MAX;
}

unsafe extern "C" fn impl_from_ID2D1EllipseGeometry(iface: *mut ID2D1EllipseGeometry) -> *mut d2d_geometry {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(d2d_geometry, ID2D1Geometry_iface)) as *mut d2d_geometry;
}

unsafe extern "system" fn d2d_ellipse_geometry_QueryInterface(iface: *mut ID2D1EllipseGeometry, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1EllipseGeometry)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1Geometry)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1Resource)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IUnknown)) != false
    {
        ID2D1EllipseGeometry_AddRef(iface);
        *out = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!(
        "%s not implemented, returning E_NOINTERFACE.\n",
        debugstr_guid(iid)
    );

    *out = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn d2d_ellipse_geometry_AddRef(iface: *mut ID2D1EllipseGeometry) -> ULONG {
    let geometry: *mut d2d_geometry = impl_from_ID2D1EllipseGeometry(iface);
    let refcount: ULONG = InterlockedIncrement(&raw mut (*geometry).refcount as *mut ::core::ffi::c_long) as ULONG;
    WINE_TRACE!("%p increasing refcount to %lu.\n", iface, refcount);
    return refcount;
}

unsafe extern "system" fn d2d_ellipse_geometry_Release(iface: *mut ID2D1EllipseGeometry) -> ULONG {
    let geometry: *mut d2d_geometry = impl_from_ID2D1EllipseGeometry(iface);
    let refcount: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*geometry).refcount) as *mut ::core::ffi::c_long,
    ) as ULONG;

    if refcount == 0 {
        d2d_geometry_cleanup(geometry);
        free(geometry as *mut ::core::ffi::c_void);
    }

    return refcount;
}

unsafe extern "system" fn d2d_ellipse_geometry_GetFactory(iface: *mut ID2D1EllipseGeometry, factory: *mut *mut ID2D1Factory) {
    let mut geometry: *mut d2d_geometry = impl_from_ID2D1EllipseGeometry(iface);

    *factory = (*geometry).factory;
    ID2D1Factory_AddRef(*factory);
}
unsafe extern "system" fn d2d_ellipse_geometry_GetBounds(
    iface: *mut ID2D1EllipseGeometry,
    transform: *const D2D1_MATRIX_3X2_F,
    bounds: *mut D2D1_RECT_F,
) -> HRESULT {
    // FIXME("iface %p, transform %p, bounds %p stub!\n", iface, transform, bounds);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_ellipse_geometry_GetWidenedBounds(
    iface: *mut ID2D1EllipseGeometry,
    stroke_width: f32,
    stroke_style: *mut ID2D1StrokeStyle,
    transform: *const D2D1_MATRIX_3X2_F,
    tolerance: f32,
    bounds: *mut D2D1_RECT_F,
) -> HRESULT {
    // FIXME("iface %p, stroke_width %.8e, stroke_style %p, transform %p, tolerance %.8e, bounds %p stub!\n", iface, stroke_width, stroke_style, transform, tolerance, bounds);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_ellipse_geometry_StrokeContainsPoint(
    mut iface: *mut ID2D1EllipseGeometry,
    mut point: D2D1_POINT_2F,
    mut stroke_width: ::core::ffi::c_float,
    mut stroke_style: *mut ID2D1StrokeStyle,
    mut transform: *const D2D1_MATRIX_3X2_F,
    mut tolerance: ::core::ffi::c_float,
    mut contains: *mut BOOL,
) -> HRESULT {
    WINE_FIXME!("iface %p, point %s, stroke_width %.8e, stroke_style %p, transform %p, tolerance %.8e, contains %p stub!\n", iface, debug_d2d_point_2f(&raw mut point), stroke_width as ::core::ffi::c_double, stroke_style, transform, tolerance as ::core::ffi::c_double, contains);
    return E_NOTIMPL;
}

unsafe extern "system" fn d2d_ellipse_geometry_FillContainsPoint(
    mut iface: *mut ID2D1EllipseGeometry,
    mut point: D2D1_POINT_2F,
    mut transform: *const D2D1_MATRIX_3X2_F,
    mut tolerance: f32,
    mut contains: *mut BOOL,
) -> HRESULT {
    WINE_FIXME!("iface %p, point %s, transform %p, tolerance %.8e, contains %p stub!\n", iface, debug_d2d_point_2f(&raw mut point), transform, tolerance as f64, contains);
    return E_NOTIMPL;
}
unsafe extern "system" fn d2d_ellipse_geometry_CompareWithGeometry(
    iface: *mut ID2D1EllipseGeometry,
    geometry: *mut ID2D1Geometry,
    transform: *const D2D1_MATRIX_3X2_F,
    tolerance: f32,
    relation: *mut D2D1_GEOMETRY_RELATION,
) -> HRESULT {
    // FIXME("iface %p, geometry %p, transform %p, tolerance %.8e, relation %p stub!\n", iface, geometry, transform, tolerance, relation);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_ellipse_geometry_Simplify(
    iface: *mut ID2D1EllipseGeometry,
    option: D2D1_GEOMETRY_SIMPLIFICATION_OPTION,
    transform: *const D2D1_MATRIX_3X2_F,
    tolerance: f32,
    sink: *mut ID2D1SimplifiedGeometrySink,
) -> HRESULT {
    // FIXME("iface %p, option %#x, transform %p, tolerance %.8e, sink %p stub!\n", iface, option, transform, tolerance, sink);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_ellipse_geometry_Tessellate(
    iface: *mut ID2D1EllipseGeometry,
    transform: *const D2D1_MATRIX_3X2_F,
    tolerance: f32,
    sink: *mut ID2D1TessellationSink,
) -> HRESULT {
    // FIXME("iface %p, transform %p, tolerance %.8e, sink %p stub!\n", iface, transform, tolerance, sink);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_ellipse_geometry_CombineWithGeometry(
    iface: *mut ID2D1EllipseGeometry,
    geometry: *mut ID2D1Geometry,
    combine_mode: D2D1_COMBINE_MODE,
    transform: *const D2D1_MATRIX_3X2_F,
    tolerance: f32,
    sink: *mut ID2D1SimplifiedGeometrySink,
) -> HRESULT {
    // FIXME("iface %p, geometry %p, combine_mode %#x, transform %p, tolerance %.8e, sink %p stub!\n", iface, geometry, combine_mode, transform, tolerance, sink);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_ellipse_geometry_Outline(
    iface: *mut ID2D1EllipseGeometry,
    transform: *const D2D1_MATRIX_3X2_F,
    tolerance: f32,
    sink: *mut ID2D1SimplifiedGeometrySink,
) -> HRESULT {
    // FIXME("iface %p, transform %p, tolerance %.8e, sink %p stub!\n", iface, transform, tolerance, sink);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_ellipse_geometry_ComputeArea(
    iface: *mut ID2D1EllipseGeometry,
    transform: *const D2D1_MATRIX_3X2_F,
    tolerance: f32,
    area: *mut f32,
) -> HRESULT {
    // FIXME("iface %p, transform %p, tolerance %.8e, area %p stub!\n", iface, transform, tolerance, area);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_ellipse_geometry_ComputeLength(
    iface: *mut ID2D1EllipseGeometry,
    transform: *const D2D1_MATRIX_3X2_F,
    tolerance: f32,
    length: *mut f32,
) -> HRESULT {
    // FIXME("iface %p, transform %p, tolerance %.8e, length %p stub!\n", iface, transform, tolerance, length);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_ellipse_geometry_ComputePointAtLength(
    iface: *mut ID2D1EllipseGeometry,
    length: f32,
    transform: *const D2D1_MATRIX_3X2_F,
    tolerance: f32,
    point: *mut D2D1_POINT_2F,
    tangent: *mut D2D1_POINT_2F,
) -> HRESULT {
    // FIXME("iface %p, length %.8e, transform %p, tolerance %.8e, point %p, tangent %p stub!\n", iface, length, transform, tolerance, point, tangent);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_ellipse_geometry_Widen(
    iface: *mut ID2D1EllipseGeometry,
    stroke_width: f32,
    stroke_style: *mut ID2D1StrokeStyle,
    transform: *const D2D1_MATRIX_3X2_F,
    tolerance: f32,
    sink: *mut ID2D1SimplifiedGeometrySink,
) -> HRESULT {
    // FIXME("iface %p, stroke_width %.8e, stroke_style %p, transform %p, tolerance %.8e, sink %p stub!\n", iface, stroke_width, stroke_style, transform, tolerance, sink);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_ellipse_geometry_GetEllipse(iface: *mut ID2D1EllipseGeometry, ellipse: *mut D2D1_ELLIPSE) {
    let geometry: *mut d2d_geometry = impl_from_ID2D1EllipseGeometry(iface);

    *ellipse = (*geometry).u.ellipse.ellipse;
}
#[no_mangle]
pub unsafe extern "C" fn d2d_ellipse_geometry_init(geometry: *mut d2d_geometry, factory: *mut ID2D1Factory, ellipse: *const D2D1_ELLIPSE) -> HRESULT {
    let mut v: *mut D2D1_POINT_2F = core::ptr::null_mut();
    let mut v1: D2D1_POINT_2F = core::mem::zeroed();
    let mut v2: D2D1_POINT_2F = core::mem::zeroed();
    let mut v3: D2D1_POINT_2F = core::mem::zeroed();
    let mut v4: D2D1_POINT_2F = core::mem::zeroed();
    let mut f: *mut d2d_face = core::ptr::null_mut();
    let mut l: f32;
    let mut r: f32;
    let mut t: f32;
    let mut b: f32;

    d2d_geometry_init(geometry, factory, core::ptr::addr_of!(identity), core::ptr::addr_of!(d2d_ellipse_geometry_vtbl) as *mut ID2D1GeometryVtbl);
    (*geometry).u.ellipse.ellipse = *ellipse;

    'fail: {
        (*geometry).fill.vertices = malloc((4 as size_t).wrapping_mul(core::mem::size_of::<D2D1_POINT_2F>() as size_t)) as *mut D2D1_POINT_2F;
        if (*geometry).fill.vertices.is_null() {
            break 'fail;
        }
        if !(d2d_array_reserve(
            core::ptr::addr_of_mut!((*geometry).fill.faces) as *mut *mut core::ffi::c_void,
            core::ptr::addr_of_mut!((*geometry).fill.faces_size),
            2 as size_t,
            core::mem::size_of::<d2d_face>() as size_t,
        ) == 0)
        {
        } else {
            break 'fail;
        }

        l = (*ellipse).point.x - (*ellipse).radiusX;
        r = (*ellipse).point.x + (*ellipse).radiusX;
        t = (*ellipse).point.y - (*ellipse).radiusY;
        b = (*ellipse).point.y + (*ellipse).radiusY;

        d2d_point_set(core::ptr::addr_of_mut!(v1), r, t);
        d2d_point_set(core::ptr::addr_of_mut!(v2), r, b);
        d2d_point_set(core::ptr::addr_of_mut!(v3), l, b);
        d2d_point_set(core::ptr::addr_of_mut!(v4), l, t);

        v = (*geometry).fill.vertices;
        d2d_point_set(v.offset(0 as isize) as *mut D2D1_POINT_2F, (*ellipse).point.x, t);
        d2d_point_set(v.offset(1 as isize) as *mut D2D1_POINT_2F, r, (*ellipse).point.y);
        d2d_point_set(v.offset(2 as isize) as *mut D2D1_POINT_2F, (*ellipse).point.x, b);
        d2d_point_set(v.offset(3 as isize) as *mut D2D1_POINT_2F, l, (*ellipse).point.y);
        (*geometry).fill.vertex_count = 4 as size_t;

        f = (*geometry).fill.faces;
        d2d_face_set(
            f.offset(0 as isize) as *mut d2d_face,
            0 as UINT16,
            3 as UINT16,
            2 as UINT16,
        );
        d2d_face_set(
            f.offset(1 as isize) as *mut d2d_face,
            0 as UINT16,
            2 as UINT16,
            1 as UINT16,
        );
        (*geometry).fill.face_count = 2 as size_t;

        if d2d_geometry_fill_add_arc_triangle(geometry, v.offset(0 as isize) as *mut D2D1_POINT_2F, core::ptr::addr_of_mut!(v1), v.offset(1 as isize) as *mut D2D1_POINT_2F) == 0 {
            break 'fail;
        }
        if d2d_geometry_fill_add_arc_triangle(geometry, v.offset(1 as isize) as *mut D2D1_POINT_2F, core::ptr::addr_of_mut!(v2), v.offset(2 as isize) as *mut D2D1_POINT_2F) == 0 {
            break 'fail;
        }
        if d2d_geometry_fill_add_arc_triangle(geometry, v.offset(2 as isize) as *mut D2D1_POINT_2F, core::ptr::addr_of_mut!(v3), v.offset(3 as isize) as *mut D2D1_POINT_2F) == 0 {
            break 'fail;
        }
        if d2d_geometry_fill_add_arc_triangle(geometry, v.offset(3 as isize) as *mut D2D1_POINT_2F, core::ptr::addr_of_mut!(v4), v.offset(0 as isize) as *mut D2D1_POINT_2F) == 0 {
            break 'fail;
        }

        if d2d_geometry_outline_add_arc_quadrant(geometry, v.offset(0 as isize) as *mut D2D1_POINT_2F, core::ptr::addr_of_mut!(v1), v.offset(1 as isize) as *mut D2D1_POINT_2F) == 0 {
            break 'fail;
        }
        if d2d_geometry_outline_add_arc_quadrant(geometry, v.offset(1 as isize) as *mut D2D1_POINT_2F, core::ptr::addr_of_mut!(v2), v.offset(2 as isize) as *mut D2D1_POINT_2F) == 0 {
            break 'fail;
        }
        if d2d_geometry_outline_add_arc_quadrant(geometry, v.offset(2 as isize) as *mut D2D1_POINT_2F, core::ptr::addr_of_mut!(v3), v.offset(3 as isize) as *mut D2D1_POINT_2F) == 0 {
            break 'fail;
        }
        if d2d_geometry_outline_add_arc_quadrant(geometry, v.offset(3 as isize) as *mut D2D1_POINT_2F, core::ptr::addr_of_mut!(v4), v.offset(0 as isize) as *mut D2D1_POINT_2F) == 0 {
            break 'fail;
        }

        return S_OK as HRESULT;
    }

    d2d_geometry_cleanup(geometry);
    return E_OUTOFMEMORY as HRESULT;
}

unsafe extern "C" fn impl_from_ID2D1RectangleGeometry(
    iface: *mut ID2D1RectangleGeometry,
) -> *mut d2d_geometry {
    return (iface as *mut u8).wrapping_sub(
        core::mem::offset_of!(d2d_geometry, ID2D1Geometry_iface),
    ) as *mut d2d_geometry;
}

unsafe extern "system" fn d2d_rectangle_geometry_QueryInterface(iface: *mut ID2D1RectangleGeometry, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1RectangleGeometry)) != false
            || IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1Geometry)) != false
            || IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1Resource)) != false
            || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IUnknown)) != false
    {
        ID2D1RectangleGeometry_AddRef(iface);
        *out = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!("%s not implemented, returning E_NOINTERFACE.\n", debugstr_guid(iid));

    *out = core::ptr::null_mut();
    return E_NOINTERFACE;
}
unsafe extern "system" fn d2d_rectangle_geometry_AddRef(iface: *mut ID2D1RectangleGeometry) -> ULONG {
    let geometry: *mut d2d_geometry = impl_from_ID2D1RectangleGeometry(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*geometry).refcount) as *mut core::ffi::c_long) as ULONG;

    return refcount;
}

unsafe extern "system" fn d2d_rectangle_geometry_Release(iface: *mut ID2D1RectangleGeometry) -> ULONG {
    let geometry: *mut d2d_geometry = impl_from_ID2D1RectangleGeometry(iface);
    let refcount: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*geometry).refcount) as *mut ::core::ffi::c_long,
    ) as ULONG;

    if refcount == 0 {
        d2d_geometry_cleanup(geometry);
        free(geometry as *mut ::core::ffi::c_void);
    }

    return refcount;
}

unsafe extern "system" fn d2d_rectangle_geometry_GetFactory(
    mut iface: *mut ID2D1RectangleGeometry,
    mut factory: *mut *mut ID2D1Factory,
) {
    let mut geometry: *mut d2d_geometry = impl_from_ID2D1RectangleGeometry(iface);
    WINE_TRACE!("iface %p, factory %p.\n", iface, factory);
    *factory = (*geometry).factory;
    ID2D1Factory_AddRef(*factory);
}
unsafe extern "system" fn d2d_rectangle_geometry_GetBounds(
    mut iface: *mut ID2D1RectangleGeometry,
    mut transform: *const D2D1_MATRIX_3X2_F,
    mut bounds: *mut D2D1_RECT_F,
) -> HRESULT {
    let mut geometry: *mut d2d_geometry = impl_from_ID2D1RectangleGeometry(iface);
    let mut rect: *mut D2D1_RECT_F = core::ptr::null_mut::<D2D1_RECT_F>();
    let mut p: D2D1_POINT_2F = D2D_POINT_2F { x: 0.0, y: 0.0 };
    WINE_TRACE!("iface %p, transform %p, bounds %p.\n", iface, transform, bounds);
    rect = core::ptr::addr_of_mut!((*geometry).u.rectangle.rect);
    if transform.is_null() {
        *bounds = *rect;
        return S_OK;
    }
    (*bounds).left = FLT_MAX;
    (*bounds).top = FLT_MAX;
    (*bounds).right = -FLT_MAX;
    (*bounds).bottom = -FLT_MAX;

    d2d_point_transform(core::ptr::addr_of_mut!(p), transform, (*rect).left, (*rect).top);
    d2d_rect_expand(bounds, core::ptr::addr_of_mut!(p));
    d2d_point_transform(core::ptr::addr_of_mut!(p), transform, (*rect).left, (*rect).bottom);
    d2d_rect_expand(bounds, core::ptr::addr_of_mut!(p));
    d2d_point_transform(core::ptr::addr_of_mut!(p), transform, (*rect).right, (*rect).bottom);
    d2d_rect_expand(bounds, core::ptr::addr_of_mut!(p));
    d2d_point_transform(core::ptr::addr_of_mut!(p), transform, (*rect).right, (*rect).top);
    d2d_rect_expand(bounds, core::ptr::addr_of_mut!(p));

    return S_OK;
}
unsafe extern "system" fn d2d_rectangle_geometry_GetWidenedBounds(
    iface: *mut ID2D1RectangleGeometry,
    stroke_width: f32,
    stroke_style: *mut ID2D1StrokeStyle,
    transform: *const D2D1_MATRIX_3X2_F,
    tolerance: f32,
    bounds: *mut D2D1_RECT_F,
) -> HRESULT {
    // FIXME("iface %p, stroke_width %.8e, stroke_style %p, transform %p, tolerance %.8e, bounds %p stub!\n", iface, stroke_width, stroke_style, transform, tolerance, bounds);
    E_NOTIMPL
}

unsafe extern "system" fn d2d_rectangle_geometry_StrokeContainsPoint(mut iface: *mut ID2D1RectangleGeometry, mut point: D2D1_POINT_2F, mut stroke_width: f32, mut stroke_style: *mut ID2D1StrokeStyle, transform: *const D2D1_MATRIX_3X2_F, mut tolerance: f32, contains: *mut BOOL) -> HRESULT {
    let geometry: *const d2d_geometry = impl_from_ID2D1RectangleGeometry(iface);
    let rect: *const D2D1_RECT_F = core::ptr::addr_of!((*geometry).u.rectangle.rect);
    let mut i: u32;
    // C: a local anonymous `struct { D2D1_POINT_2F s, e; } segments[4];`.
    #[repr(C)]
    #[derive(Copy, Clone)]
    struct Segment {
        s: D2D1_POINT_2F,
        e: D2D1_POINT_2F,
    }
    let mut segments: [Segment; 4] = core::mem::zeroed();

    if !stroke_style.is_null() {
        FIXME!("Ignoring stroke style %p.\n", stroke_style);
    }

    tolerance = fabsf(tolerance);

    if transform.is_null() {
        let mut d: D2D1_POINT_2F = D2D_POINT_2F { x: 0.0, y: 0.0 };
        let mut s: D2D1_POINT_2F = D2D_POINT_2F { x: 0.0, y: 0.0 };

        s.x = (*rect).right - (*rect).left;
        s.y = (*rect).bottom - (*rect).top;
        d.x = fabsf(((*rect).right + (*rect).left) * 0.5f32 - point.x);
        d.y = fabsf(((*rect).bottom + (*rect).top) * 0.5f32 - point.y);

        /* Inside test. */
        if d.x <= (s.x - stroke_width) * 0.5f32 - tolerance && d.y <= (s.y - stroke_width) * 0.5f32 - tolerance {
            *contains = (FALSE as i32);
            return S_OK;
        }

        if tolerance == 0.0f32 {
            *contains = (d.x < (s.x + stroke_width) * 0.5f32 && d.y < (s.y + stroke_width) * 0.5f32) as BOOL;
        } else {
            d.x = max!(d.x - (s.x + stroke_width) * 0.5f32, 0.0f32);
            d.y = max!(d.y - (s.y + stroke_width) * 0.5f32, 0.0f32);

            *contains = (d2d_point_dot(core::ptr::addr_of_mut!(d), core::ptr::addr_of_mut!(d)) < tolerance * tolerance) as BOOL;
        }

        return S_OK;
    }

    stroke_width *= 0.5f32;

    d2d_point_set(core::ptr::addr_of_mut!(segments[0].s), (*rect).left - stroke_width, (*rect).bottom);
    d2d_point_set(core::ptr::addr_of_mut!(segments[0].e), (*rect).right + stroke_width, (*rect).bottom);
    d2d_point_set(core::ptr::addr_of_mut!(segments[1].s), (*rect).right, (*rect).bottom + stroke_width);
    d2d_point_set(core::ptr::addr_of_mut!(segments[1].e), (*rect).right, (*rect).top - stroke_width);
    d2d_point_set(core::ptr::addr_of_mut!(segments[2].s), (*rect).right + stroke_width, (*rect).top);
    d2d_point_set(core::ptr::addr_of_mut!(segments[2].e), (*rect).left - stroke_width, (*rect).top);
    d2d_point_set(core::ptr::addr_of_mut!(segments[3].s), (*rect).left, (*rect).top - stroke_width);
    d2d_point_set(core::ptr::addr_of_mut!(segments[3].e), (*rect).left, (*rect).bottom + stroke_width);

    *contains = (FALSE as i32);
    i = 0;
    while (i as usize) < ARRAY_SIZE!(segments) as usize {
        if d2d_point_on_line_segment(core::ptr::addr_of_mut!(point), core::ptr::addr_of_mut!(segments[i as usize].s), core::ptr::addr_of_mut!(segments[i as usize].e), transform, stroke_width, tolerance) != 0 {
            *contains = (TRUE as i32);
            break;
        } else {
            i = i.wrapping_add(1);
        }
    }

    return S_OK;
}
unsafe extern "system" fn d2d_rectangle_geometry_FillContainsPoint(
    iface: *mut ID2D1RectangleGeometry,
    mut point: D2D1_POINT_2F,
    transform: *const D2D1_MATRIX_3X2_F,
    mut tolerance: f32,
    contains: *mut BOOL,
) -> HRESULT {
    let geometry: *mut d2d_geometry = impl_from_ID2D1RectangleGeometry(iface);
    let rect: *mut D2D1_RECT_F = core::ptr::addr_of_mut!((*geometry).u.rectangle.rect);
    let mut dx: f32 = 0.0;
    let mut dy: f32 = 0.0;

    if !transform.is_null() {
        let mut g_i: D2D1_MATRIX_3X2_F = core::mem::zeroed();

        if d2d_matrix_invert(core::ptr::addr_of_mut!(g_i), transform) == 0 {
            return D2DERR_UNSUPPORTED_OPERATION;
        }
        d2d_point_transform(
            core::ptr::addr_of_mut!(point),
            core::ptr::addr_of_mut!(g_i),
            point.x,
            point.y,
        );
    }

    if tolerance == 0.0f32 {
        tolerance = D2D1_DEFAULT_FLATTENING_TOLERANCE as f32; // C: (0.25f); bindgen emits f64
    }

    dx = max!(
        fabsf(((*rect).right + (*rect).left) / 2.0f32 - point.x)
            - ((*rect).right - (*rect).left) / 2.0f32,
        0.0f32,
    );
    dy = max!(
        fabsf(((*rect).bottom + (*rect).top) / 2.0f32 - point.y)
            - ((*rect).bottom - (*rect).top) / 2.0f32,
        0.0f32,
    );

    *contains = (tolerance * tolerance > dx * dx + dy * dy) as BOOL;
    return S_OK;
}
unsafe extern "system" fn d2d_rectangle_geometry_CompareWithGeometry(
    iface: *mut ID2D1RectangleGeometry,
    geometry: *mut ID2D1Geometry,
    transform: *const D2D1_MATRIX_3X2_F,
    tolerance: f32,
    relation: *mut D2D1_GEOMETRY_RELATION,
) -> HRESULT {
    // FIXME("iface %p, geometry %p, transform %p, tolerance %.8e, relation %p stub!\n", iface, geometry, transform, tolerance, relation);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_rectangle_geometry_Simplify(
    iface: *mut ID2D1RectangleGeometry,
    option: D2D1_GEOMETRY_SIMPLIFICATION_OPTION,
    transform: *const D2D1_MATRIX_3X2_F,
    tolerance: f32,
    sink: *mut ID2D1SimplifiedGeometrySink,
) -> HRESULT {
    let geometry: *mut d2d_geometry = impl_from_ID2D1RectangleGeometry(iface);
    let rect: *mut D2D1_RECT_F = core::ptr::addr_of_mut!((*geometry).u.rectangle.rect);
    let mut p: [D2D1_POINT_2F; 4] = core::mem::zeroed();
    let mut i: u32;

    TRACE!(
        "iface %p, option %#x, transform %p, tolerance %.8e, sink %p.\n",
        iface,
        option as u32,
        transform,
        tolerance as f64,
        sink
    );

    d2d_point_set(core::ptr::addr_of_mut!(p[0]), (*rect).left, (*rect).top);
    d2d_point_set(core::ptr::addr_of_mut!(p[1]), (*rect).right, (*rect).top);
    d2d_point_set(core::ptr::addr_of_mut!(p[2]), (*rect).right, (*rect).bottom);
    d2d_point_set(core::ptr::addr_of_mut!(p[3]), (*rect).left, (*rect).bottom);

    if !transform.is_null() {
        i = 0;
        while (i as usize) < ARRAY_SIZE!(p) as usize {
            d2d_point_transform(
                core::ptr::addr_of_mut!(p[i as usize]),
                transform,
                p[i as usize].x,
                p[i as usize].y,
            );
            i = i.wrapping_add(1);
        }
    }

    ID2D1SimplifiedGeometrySink_SetFillMode(sink, D2D1_FILL_MODE_ALTERNATE);
    ID2D1SimplifiedGeometrySink_BeginFigure(sink, p[0], D2D1_FIGURE_BEGIN_FILLED);
    ID2D1SimplifiedGeometrySink_AddLines(sink, core::ptr::addr_of_mut!(p[1]), 3);
    ID2D1SimplifiedGeometrySink_EndFigure(sink, D2D1_FIGURE_END_CLOSED);

    return S_OK;
}
unsafe extern "system" fn d2d_rectangle_geometry_Tessellate(
    iface: *mut ID2D1RectangleGeometry,
    transform: *const D2D1_MATRIX_3X2_F,
    tolerance: f32,
    sink: *mut ID2D1TessellationSink,
) -> HRESULT {
    // FIXME("iface %p, transform %p, tolerance %.8e, sink %p stub!\n", iface, transform, tolerance, sink);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_rectangle_geometry_CombineWithGeometry(
    iface: *mut ID2D1RectangleGeometry,
    geometry: *mut ID2D1Geometry,
    combine_mode: D2D1_COMBINE_MODE,
    transform: *const D2D1_MATRIX_3X2_F,
    tolerance: f32,
    sink: *mut ID2D1SimplifiedGeometrySink,
) -> HRESULT {
    // FIXME("iface %p, geometry %p, combine_mode %#x, transform %p, tolerance %.8e, sink %p stub!\n", iface, geometry, combine_mode, transform, tolerance, sink);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_rectangle_geometry_Outline(
    iface: *mut ID2D1RectangleGeometry,
    transform: *const D2D1_MATRIX_3X2_F,
    tolerance: f32,
    sink: *mut ID2D1SimplifiedGeometrySink,
) -> HRESULT {
    // FIXME("iface %p, transform %p, tolerance %.8e, sink %p stub!\n", iface, transform, tolerance, sink);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_rectangle_geometry_ComputeArea(
    iface: *mut ID2D1RectangleGeometry,
    transform: *const D2D1_MATRIX_3X2_F,
    tolerance: f32,
    area: *mut f32,
) -> HRESULT {
    // FIXME("iface %p, transform %p, tolerance %.8e, area %p stub!\n", iface, transform, tolerance, area);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_rectangle_geometry_ComputeLength(
    iface: *mut ID2D1RectangleGeometry,
    transform: *const D2D1_MATRIX_3X2_F,
    tolerance: f32,
    length: *mut f32,
) -> HRESULT {
    // FIXME("iface %p, transform %p, tolerance %.8e, length %p stub!\n", iface, transform, tolerance, length);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_rectangle_geometry_ComputePointAtLength(
    iface: *mut ID2D1RectangleGeometry,
    length: f32,
    transform: *const D2D1_MATRIX_3X2_F,
    tolerance: f32,
    point: *mut D2D1_POINT_2F,
    tangent: *mut D2D1_POINT_2F,
) -> HRESULT {
    // FIXME("iface %p, length %.8e, transform %p, tolerance %.8e, point %p, tangent %p stub!\n", iface, length, transform, tolerance, point, tangent);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_rectangle_geometry_Widen(
    iface: *mut ID2D1RectangleGeometry,
    stroke_width: f32,
    stroke_style: *mut ID2D1StrokeStyle,
    transform: *const D2D1_MATRIX_3X2_F,
    tolerance: f32,
    sink: *mut ID2D1SimplifiedGeometrySink,
) -> HRESULT {
    // FIXME("iface %p, stroke_width %.8e, stroke_style %p, transform %p, tolerance %.8e, sink %p stub!\n", iface, stroke_width, stroke_style, transform, tolerance, sink);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_rectangle_geometry_GetRect(iface: *mut ID2D1RectangleGeometry, rect: *mut D2D1_RECT_F) {
    let geometry: *mut d2d_geometry = impl_from_ID2D1RectangleGeometry(iface);

    *rect = (*geometry).u.rectangle.rect;
}

#[no_mangle]
pub unsafe extern "C" fn d2d_rectangle_geometry_init(
    geometry: *mut d2d_geometry,
    factory: *mut ID2D1Factory,
    rect: *const D2D1_RECT_F,
) -> HRESULT {
    let mut f: *mut d2d_face;
    let mut v: *mut D2D1_POINT_2F;
    let mut l: f32;
    let mut r: f32;
    let mut t: f32;
    let mut b: f32;

    static mut prev: [D2D1_POINT_2F; 4] = [
        D2D1_POINT_2F { x: 1.0f32, y: 0.0f32 },
        D2D1_POINT_2F { x: 0.0f32, y: -1.0f32 },
        D2D1_POINT_2F { x: -1.0f32, y: 0.0f32 },
        D2D1_POINT_2F { x: 0.0f32, y: 1.0f32 },
    ];
    static mut next: [D2D1_POINT_2F; 4] = [
        D2D1_POINT_2F { x: 0.0f32, y: 1.0f32 },
        D2D1_POINT_2F { x: 1.0f32, y: 0.0f32 },
        D2D1_POINT_2F { x: 0.0f32, y: -1.0f32 },
        D2D1_POINT_2F { x: -1.0f32, y: 0.0f32 },
    ];

    d2d_geometry_init(
        geometry,
        factory,
        core::ptr::addr_of!(identity),
        core::ptr::addr_of!(d2d_rectangle_geometry_vtbl) as *mut ID2D1GeometryVtbl,
    );
    (*geometry).u.rectangle.rect = *rect;

    'fail: {
        (*geometry).fill.vertices = malloc(
            (4 as size_t)
                .wrapping_mul(core::mem::size_of::<D2D1_POINT_2F>() as size_t),
        ) as *mut D2D1_POINT_2F;
        if (*geometry).fill.vertices.is_null() {
            break 'fail;
        }
        if d2d_array_reserve(
            &raw mut (*geometry).fill.faces as *mut *mut core::ffi::c_void,
            &raw mut (*geometry).fill.faces_size,
            2 as size_t,
            core::mem::size_of::<d2d_face>() as size_t,
        ) == 0
        {
            break 'fail;
        }

        l = min!((*rect).left, (*rect).right);
        r = max!((*rect).left, (*rect).right);
        t = min!((*rect).top, (*rect).bottom);
        b = max!((*rect).top, (*rect).bottom);

        v = (*geometry).fill.vertices;
        d2d_point_set(v.offset(0 as isize) as *mut D2D1_POINT_2F, l, t);
        d2d_point_set(v.offset(1 as isize) as *mut D2D1_POINT_2F, l, b);
        d2d_point_set(v.offset(2 as isize) as *mut D2D1_POINT_2F, r, b);
        d2d_point_set(v.offset(3 as isize) as *mut D2D1_POINT_2F, r, t);
        (*geometry).fill.vertex_count = 4 as size_t;

        f = (*geometry).fill.faces;
        d2d_face_set(
            f.offset(0 as isize) as *mut d2d_face,
            1 as UINT16,
            2 as UINT16,
            0 as UINT16,
        );
        d2d_face_set(
            f.offset(1 as isize) as *mut d2d_face,
            0 as UINT16,
            2 as UINT16,
            3 as UINT16,
        );
        (*geometry).fill.face_count = 2 as size_t;

        if d2d_geometry_outline_add_line_segment(
            geometry,
            v.offset(0 as isize) as *mut D2D1_POINT_2F,
            v.offset(1 as isize) as *mut D2D1_POINT_2F,
        ) == 0
        {
            break 'fail;
        }
        if d2d_geometry_outline_add_line_segment(
            geometry,
            v.offset(1 as isize) as *mut D2D1_POINT_2F,
            v.offset(2 as isize) as *mut D2D1_POINT_2F,
        ) == 0
        {
            break 'fail;
        }
        if d2d_geometry_outline_add_line_segment(
            geometry,
            v.offset(2 as isize) as *mut D2D1_POINT_2F,
            v.offset(3 as isize) as *mut D2D1_POINT_2F,
        ) == 0
        {
            break 'fail;
        }
        if d2d_geometry_outline_add_line_segment(
            geometry,
            v.offset(3 as isize) as *mut D2D1_POINT_2F,
            v.offset(0 as isize) as *mut D2D1_POINT_2F,
        ) == 0
        {
            break 'fail;
        }

        if d2d_geometry_outline_add_join(
            geometry,
            (&raw const prev as *const D2D1_POINT_2F).offset(0 as isize) as *const D2D1_POINT_2F,
            v.offset(0 as isize) as *mut D2D1_POINT_2F,
            (&raw const next as *const D2D1_POINT_2F).offset(0 as isize) as *const D2D1_POINT_2F,
        ) == 0
        {
            break 'fail;
        }
        if d2d_geometry_outline_add_join(
            geometry,
            (&raw const prev as *const D2D1_POINT_2F).offset(1 as isize) as *const D2D1_POINT_2F,
            v.offset(1 as isize) as *mut D2D1_POINT_2F,
            (&raw const next as *const D2D1_POINT_2F).offset(1 as isize) as *const D2D1_POINT_2F,
        ) == 0
        {
            break 'fail;
        }
        if d2d_geometry_outline_add_join(
            geometry,
            (&raw const prev as *const D2D1_POINT_2F).offset(2 as isize) as *const D2D1_POINT_2F,
            v.offset(2 as isize) as *mut D2D1_POINT_2F,
            (&raw const next as *const D2D1_POINT_2F).offset(2 as isize) as *const D2D1_POINT_2F,
        ) == 0
        {
            break 'fail;
        }
        if d2d_geometry_outline_add_join(
            geometry,
            (&raw const prev as *const D2D1_POINT_2F).offset(3 as isize) as *const D2D1_POINT_2F,
            v.offset(3 as isize) as *mut D2D1_POINT_2F,
            (&raw const next as *const D2D1_POINT_2F).offset(3 as isize) as *const D2D1_POINT_2F,
        ) == 0
        {
            break 'fail;
        }

        return S_OK;
    }

    d2d_geometry_cleanup(geometry);
    return E_OUTOFMEMORY;
}

unsafe extern "C" fn impl_from_ID2D1RoundedRectangleGeometry(
    iface: *mut ID2D1RoundedRectangleGeometry,
) -> *mut d2d_geometry {
    return (iface as *mut u8).sub(core::mem::offset_of!(d2d_geometry, ID2D1Geometry_iface))
        as *mut d2d_geometry;
}

unsafe extern "system" fn d2d_rounded_rectangle_geometry_QueryInterface(iface: *mut ID2D1RoundedRectangleGeometry, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1RoundedRectangleGeometry))
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1Geometry))
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1Resource))
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IUnknown))
    {
        ID2D1RoundedRectangleGeometry_AddRef(iface);
        *out = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!("%s not implemented, returning E_NOINTERFACE.\n", debugstr_guid(iid));

    *out = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn d2d_rounded_rectangle_geometry_AddRef(
    mut iface: *mut ID2D1RoundedRectangleGeometry,
) -> ULONG {
    let mut geometry: *mut d2d_geometry = impl_from_ID2D1RoundedRectangleGeometry(iface);
    let mut refcount: ULONG = InterlockedIncrement(
        &raw mut (*geometry).refcount as *mut ::core::ffi::c_long,
    ) as ULONG;
    WINE_TRACE!("%p increasing refcount to %lu.\n", iface, refcount);
    return refcount;
}

unsafe extern "system" fn d2d_rounded_rectangle_geometry_Release(mut iface: *mut ID2D1RoundedRectangleGeometry) -> ULONG {
    let mut geometry: *mut d2d_geometry = impl_from_ID2D1RoundedRectangleGeometry(iface);
    let mut refcount: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*geometry).refcount) as *mut core::ffi::c_long,
    ) as ULONG;

    WINE_TRACE!("%p decreasing refcount to %lu.\n", iface, refcount);

    if refcount == 0 {
        d2d_geometry_cleanup(geometry);
        free(geometry as *mut core::ffi::c_void);
    }

    return refcount;
}

unsafe extern "system" fn d2d_rounded_rectangle_geometry_GetFactory(
    iface: *mut ID2D1RoundedRectangleGeometry,
    factory: *mut *mut ID2D1Factory,
) {
    let geometry: *mut d2d_geometry = impl_from_ID2D1RoundedRectangleGeometry(iface);

    TRACE!("iface %p, factory %p.\n", iface, factory);

    *factory = (*geometry).factory;
    ID2D1Factory_AddRef(*factory);
}
unsafe extern "system" fn d2d_rounded_rectangle_geometry_GetBounds(
    iface: *mut ID2D1RoundedRectangleGeometry,
    transform: *const D2D1_MATRIX_3X2_F,
    bounds: *mut D2D1_RECT_F,
) -> HRESULT {
    // FIXME("iface %p, transform %p, bounds %p stub!\n", iface, transform, bounds);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_rounded_rectangle_geometry_GetWidenedBounds(
    iface: *mut ID2D1RoundedRectangleGeometry,
    stroke_width: f32,
    stroke_style: *mut ID2D1StrokeStyle,
    transform: *const D2D1_MATRIX_3X2_F,
    tolerance: f32,
    bounds: *mut D2D1_RECT_F,
) -> HRESULT {
    // FIXME("iface %p, stroke_width %.8e, stroke_style %p, transform %p, tolerance %.8e, bounds %p stub!\n", iface, stroke_width, stroke_style, transform, tolerance, bounds);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_rounded_rectangle_geometry_StrokeContainsPoint(
    mut iface: *mut ID2D1RoundedRectangleGeometry,
    mut point: D2D1_POINT_2F,
    mut stroke_width: f32,
    mut stroke_style: *mut ID2D1StrokeStyle,
    mut transform: *const D2D1_MATRIX_3X2_F,
    mut tolerance: f32,
    mut contains: *mut BOOL,
) -> HRESULT {
    WINE_FIXME!("iface %p, point %s, stroke_width %.8e, stroke_style %p, transform %p, tolerance %.8e, contains %p stub!\n", iface, debug_d2d_point_2f(core::ptr::addr_of_mut!(point)), stroke_width as f64, stroke_style, transform, tolerance as f64, contains);
    return E_NOTIMPL;
}
unsafe extern "system" fn d2d_rounded_rectangle_geometry_FillContainsPoint(
    mut iface: *mut ID2D1RoundedRectangleGeometry,
    mut point: D2D1_POINT_2F,
    mut transform: *const D2D1_MATRIX_3X2_F,
    mut tolerance: f32,
    mut contains: *mut BOOL,
) -> HRESULT {
    WINE_FIXME!("iface %p, point %s, transform %p, tolerance %.8e, contains %p stub!\n", iface, debug_d2d_point_2f(core::ptr::addr_of_mut!(point)), transform, tolerance as f64, contains);
    return E_NOTIMPL;
}
unsafe extern "system" fn d2d_rounded_rectangle_geometry_CompareWithGeometry(
    iface: *mut ID2D1RoundedRectangleGeometry,
    geometry: *mut ID2D1Geometry,
    transform: *const D2D1_MATRIX_3X2_F,
    tolerance: f32,
    relation: *mut D2D1_GEOMETRY_RELATION,
) -> HRESULT {
    // FIXME("iface %p, geometry %p, transform %p, tolerance %.8e, relation %p stub!\n", iface, geometry, transform, tolerance, relation);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_rounded_rectangle_geometry_Simplify(
    iface: *mut ID2D1RoundedRectangleGeometry,
    option: D2D1_GEOMETRY_SIMPLIFICATION_OPTION,
    transform: *const D2D1_MATRIX_3X2_F,
    tolerance: f32,
    sink: *mut ID2D1SimplifiedGeometrySink,
) -> HRESULT {
    // FIXME("iface %p, option %#x, transform %p, tolerance %.8e, sink %p stub!\n", iface, option, transform, tolerance, sink);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_rounded_rectangle_geometry_Tessellate(
    iface: *mut ID2D1RoundedRectangleGeometry,
    transform: *const D2D1_MATRIX_3X2_F,
    tolerance: f32,
    sink: *mut ID2D1TessellationSink,
) -> HRESULT {
    // FIXME("iface %p, transform %p, tolerance %.8e, sink %p stub!\n", iface, transform, tolerance, sink);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_rounded_rectangle_geometry_CombineWithGeometry(
    iface: *mut ID2D1RoundedRectangleGeometry,
    geometry: *mut ID2D1Geometry,
    combine_mode: D2D1_COMBINE_MODE,
    transform: *const D2D1_MATRIX_3X2_F,
    tolerance: f32,
    sink: *mut ID2D1SimplifiedGeometrySink,
) -> HRESULT {
    // FIXME("iface %p, geometry %p, combine_mode %#x, transform %p, tolerance %.8e, sink %p stub!\n", iface, geometry, combine_mode, transform, tolerance, sink);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_rounded_rectangle_geometry_Outline(
    iface: *mut ID2D1RoundedRectangleGeometry,
    transform: *const D2D1_MATRIX_3X2_F,
    tolerance: f32,
    sink: *mut ID2D1SimplifiedGeometrySink,
) -> HRESULT {
    // FIXME("iface %p, transform %p, tolerance %.8e, sink %p stub!\n", iface, transform, tolerance, sink);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_rounded_rectangle_geometry_ComputeArea(
    iface: *mut ID2D1RoundedRectangleGeometry,
    transform: *const D2D1_MATRIX_3X2_F,
    tolerance: f32,
    area: *mut f32,
) -> HRESULT {
    // FIXME("iface %p, transform %p, tolerance %.8e, area %p stub!\n", iface, transform, tolerance, area);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_rounded_rectangle_geometry_ComputeLength(
    iface: *mut ID2D1RoundedRectangleGeometry,
    transform: *const D2D1_MATRIX_3X2_F,
    tolerance: f32,
    length: *mut f32,
) -> HRESULT {
    // FIXME("iface %p, transform %p, tolerance %.8e, length %p stub!\n", iface, transform, tolerance, length);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_rounded_rectangle_geometry_ComputePointAtLength(
    iface: *mut ID2D1RoundedRectangleGeometry,
    length: f32,
    transform: *const D2D1_MATRIX_3X2_F,
    tolerance: f32,
    point: *mut D2D1_POINT_2F,
    tangent: *mut D2D1_POINT_2F,
) -> HRESULT {
    // FIXME("iface %p, length %.8e, transform %p, tolerance %.8e, point %p, tangent %p stub!\n", iface, length, transform, tolerance, point, tangent);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_rounded_rectangle_geometry_Widen(
    iface: *mut ID2D1RoundedRectangleGeometry,
    stroke_width: f32,
    stroke_style: *mut ID2D1StrokeStyle,
    transform: *const D2D1_MATRIX_3X2_F,
    tolerance: f32,
    sink: *mut ID2D1SimplifiedGeometrySink,
) -> HRESULT {
    // FIXME("iface %p, stroke_width %.8e, stroke_style %p, transform %p, tolerance %.8e, sink %p stub!\n", iface, stroke_width, stroke_style, transform, tolerance, sink);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_rounded_rectangle_geometry_GetRoundedRect(
    mut iface: *mut ID2D1RoundedRectangleGeometry,
    mut rounded_rect: *mut D2D1_ROUNDED_RECT,
) {
    let mut geometry: *mut d2d_geometry = impl_from_ID2D1RoundedRectangleGeometry(iface);
    TRACE!("iface %p, rounded_rect %p.\n", iface, rounded_rect);
    *rounded_rect = (*geometry).u.rounded_rectangle.rounded_rect;
}
#[no_mangle]
pub unsafe extern "C" fn d2d_rounded_rectangle_geometry_init(
    geometry: *mut d2d_geometry,
    factory: *mut ID2D1Factory,
    rounded_rect: *const D2D1_ROUNDED_RECT,
) -> HRESULT {
    let mut v: *mut D2D1_POINT_2F = core::ptr::null_mut();
    let mut v1: D2D1_POINT_2F = core::mem::zeroed();
    let mut v2: D2D1_POINT_2F = core::mem::zeroed();
    let mut v3: D2D1_POINT_2F = core::mem::zeroed();
    let mut v4: D2D1_POINT_2F = core::mem::zeroed();
    let mut f: *mut d2d_face = core::ptr::null_mut();
    let mut l: f32;
    let mut r: f32;
    let mut t: f32;
    let mut b: f32;
    let mut rx: f32;
    let mut ry: f32;

    d2d_geometry_init(
        geometry,
        factory,
        core::ptr::addr_of!(identity),
        core::ptr::addr_of!(d2d_rounded_rectangle_geometry_vtbl) as *mut ID2D1GeometryVtbl,
    );
    (*geometry).u.rounded_rectangle.rounded_rect = *rounded_rect;

    'fail: {
        (*geometry).fill.vertices = malloc(
            (8 as usize)
                .wrapping_mul(core::mem::size_of::<D2D1_POINT_2F>() as usize),
        ) as *mut D2D1_POINT_2F;
        if (*geometry).fill.vertices.is_null() {
            break 'fail;
        }
        if d2d_array_reserve(
            core::ptr::addr_of_mut!((*geometry).fill.faces) as *mut *mut core::ffi::c_void,
            core::ptr::addr_of_mut!((*geometry).fill.faces_size),
            6 as usize,
            core::mem::size_of::<d2d_face>() as usize,
        ) == 0
        {
            break 'fail;
        }

        l = min!((*rounded_rect).rect.left, (*rounded_rect).rect.right);
        r = max!((*rounded_rect).rect.left, (*rounded_rect).rect.right);
        t = min!((*rounded_rect).rect.top, (*rounded_rect).rect.bottom);
        b = max!((*rounded_rect).rect.top, (*rounded_rect).rect.bottom);

        rx = min!((*rounded_rect).radiusX, 0.5f32 * (r - l));
        ry = min!((*rounded_rect).radiusY, 0.5f32 * (b - t));

        d2d_point_set(core::ptr::addr_of_mut!(v1), r, t);
        d2d_point_set(core::ptr::addr_of_mut!(v2), r, b);
        d2d_point_set(core::ptr::addr_of_mut!(v3), l, b);
        d2d_point_set(core::ptr::addr_of_mut!(v4), l, t);

        v = (*geometry).fill.vertices;
        d2d_point_set(v.offset(0 as isize), l + rx, t);
        d2d_point_set(v.offset(1 as isize), r - rx, t);
        d2d_point_set(v.offset(2 as isize), r, t + ry);
        d2d_point_set(v.offset(3 as isize), r, b - ry);
        d2d_point_set(v.offset(4 as isize), r - rx, b);
        d2d_point_set(v.offset(5 as isize), l + rx, b);
        d2d_point_set(v.offset(6 as isize), l, b - ry);
        d2d_point_set(v.offset(7 as isize), l, t + ry);
        (*geometry).fill.vertex_count = 8 as usize;

        f = (*geometry).fill.faces;
        d2d_face_set(
            f.offset(0 as isize),
            0 as UINT16,
            7 as UINT16,
            6 as UINT16,
        );
        d2d_face_set(
            f.offset(1 as isize),
            0 as UINT16,
            6 as UINT16,
            5 as UINT16,
        );
        d2d_face_set(
            f.offset(2 as isize),
            0 as UINT16,
            5 as UINT16,
            4 as UINT16,
        );
        d2d_face_set(
            f.offset(3 as isize),
            0 as UINT16,
            4 as UINT16,
            1 as UINT16,
        );
        d2d_face_set(
            f.offset(4 as isize),
            1 as UINT16,
            4 as UINT16,
            3 as UINT16,
        );
        d2d_face_set(
            f.offset(5 as isize),
            1 as UINT16,
            3 as UINT16,
            2 as UINT16,
        );
        (*geometry).fill.face_count = 6 as usize;

        if d2d_geometry_fill_add_arc_triangle(
            geometry,
            v.offset(1 as isize),
            core::ptr::addr_of_mut!(v1),
            v.offset(2 as isize),
        ) == 0
        {
            break 'fail;
        }
        if d2d_geometry_fill_add_arc_triangle(
            geometry,
            v.offset(3 as isize),
            core::ptr::addr_of_mut!(v2),
            v.offset(4 as isize),
        ) == 0
        {
            break 'fail;
        }
        if d2d_geometry_fill_add_arc_triangle(
            geometry,
            v.offset(5 as isize),
            core::ptr::addr_of_mut!(v3),
            v.offset(6 as isize),
        ) == 0
        {
            break 'fail;
        }
        if d2d_geometry_fill_add_arc_triangle(
            geometry,
            v.offset(7 as isize),
            core::ptr::addr_of_mut!(v4),
            v.offset(0 as isize),
        ) == 0
        {
            break 'fail;
        }

        if d2d_geometry_outline_add_line_segment(
            geometry,
            v.offset(0 as isize),
            v.offset(1 as isize),
        ) == 0
        {
            break 'fail;
        }
        if d2d_geometry_outline_add_arc_quadrant(
            geometry,
            v.offset(1 as isize),
            core::ptr::addr_of_mut!(v1),
            v.offset(2 as isize),
        ) == 0
        {
            break 'fail;
        }
        if d2d_geometry_outline_add_line_segment(
            geometry,
            v.offset(2 as isize),
            v.offset(3 as isize),
        ) == 0
        {
            break 'fail;
        }
        if d2d_geometry_outline_add_arc_quadrant(
            geometry,
            v.offset(3 as isize),
            core::ptr::addr_of_mut!(v2),
            v.offset(4 as isize),
        ) == 0
        {
            break 'fail;
        }
        if d2d_geometry_outline_add_line_segment(
            geometry,
            v.offset(4 as isize),
            v.offset(5 as isize),
        ) == 0
        {
            break 'fail;
        }
        if d2d_geometry_outline_add_arc_quadrant(
            geometry,
            v.offset(5 as isize),
            core::ptr::addr_of_mut!(v3),
            v.offset(6 as isize),
        ) == 0
        {
            break 'fail;
        }
        if d2d_geometry_outline_add_line_segment(
            geometry,
            v.offset(6 as isize),
            v.offset(7 as isize),
        ) == 0
        {
            break 'fail;
        }
        if d2d_geometry_outline_add_arc_quadrant(
            geometry,
            v.offset(7 as isize),
            core::ptr::addr_of_mut!(v4),
            v.offset(0 as isize),
        ) == 0
        {
            break 'fail;
        }

        return S_OK;
    }

    d2d_geometry_cleanup(geometry);
    return E_OUTOFMEMORY;
}

unsafe extern "C" fn impl_from_ID2D1TransformedGeometry(
    iface: *mut ID2D1TransformedGeometry,
) -> *mut d2d_geometry {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(d2d_geometry, ID2D1Geometry_iface))
        as *mut d2d_geometry;
}

unsafe extern "system" fn d2d_transformed_geometry_QueryInterface(iface: *mut ID2D1TransformedGeometry, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1TransformedGeometry)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1Geometry)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1Resource)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IUnknown)) != false
    {
        ID2D1TransformedGeometry_AddRef(iface);
        *out = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!("%s not implemented, returning E_NOINTERFACE.\n", debugstr_guid(iid));

    *out = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn d2d_transformed_geometry_AddRef(iface: *mut ID2D1TransformedGeometry) -> ULONG {
    let geometry: *mut d2d_geometry = impl_from_ID2D1TransformedGeometry(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*geometry).refcount) as *mut i32) as ULONG;

    return refcount;
}

unsafe extern "system" fn d2d_transformed_geometry_Release(iface: *mut ID2D1TransformedGeometry) -> ULONG {
    let geometry: *mut d2d_geometry = impl_from_ID2D1TransformedGeometry(iface);
    let refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*geometry).refcount) as *mut LONG) as ULONG;

    WINE_TRACE!("%p decreasing refcount to %lu.\n", iface, refcount);

    if refcount == 0 {
        (*geometry).outline.arc_faces = core::ptr::null_mut();
        (*geometry).outline.arcs = core::ptr::null_mut();
        (*geometry).outline.bezier_faces = core::ptr::null_mut();
        (*geometry).outline.beziers = core::ptr::null_mut();
        (*geometry).outline.faces = core::ptr::null_mut();
        (*geometry).outline.vertices = core::ptr::null_mut();
        (*geometry).fill.arc_vertices = core::ptr::null_mut();
        (*geometry).fill.bezier_vertices = core::ptr::null_mut();
        (*geometry).fill.faces = core::ptr::null_mut();
        (*geometry).fill.vertices = core::ptr::null_mut();
        ID2D1Geometry_Release((*geometry).u.transformed.src_geometry);
        d2d_geometry_cleanup(geometry);
        free(geometry as *mut core::ffi::c_void);
    }

    return refcount;
}

unsafe extern "system" fn d2d_transformed_geometry_GetFactory(iface: *mut ID2D1TransformedGeometry, factory: *mut *mut ID2D1Factory) {
    let geometry: *mut d2d_geometry = impl_from_ID2D1TransformedGeometry(iface);
    *factory = (*geometry).factory;
    ID2D1Factory_AddRef(*factory);
}

unsafe extern "system" fn d2d_transformed_geometry_GetBounds(iface: *mut ID2D1TransformedGeometry, transform: *const D2D1_MATRIX_3X2_F, bounds: *mut D2D1_RECT_F) -> HRESULT {
    let geometry: *mut d2d_geometry = impl_from_ID2D1TransformedGeometry(iface);
    let mut g: D2D1_MATRIX_3X2_F = core::mem::zeroed();

    g = (*geometry).transform;
    if !transform.is_null() {
        d2d_matrix_multiply(&raw mut g, transform);
    }

    return ID2D1Geometry_GetBounds((*geometry).u.transformed.src_geometry, &raw mut g, bounds);
}
unsafe extern "system" fn d2d_transformed_geometry_GetWidenedBounds(
    iface: *mut ID2D1TransformedGeometry,
    stroke_width: f32,
    stroke_style: *mut ID2D1StrokeStyle,
    transform: *const D2D1_MATRIX_3X2_F,
    tolerance: f32,
    bounds: *mut D2D1_RECT_F,
) -> HRESULT {
    // FIXME("iface %p, stroke_width %.8e, stroke_style %p, transform %p, tolerance %.8e, bounds %p stub!\n", iface, stroke_width, stroke_style, transform, tolerance, bounds);
    E_NOTIMPL
}

unsafe extern "system" fn d2d_transformed_geometry_StrokeContainsPoint(iface: *mut ID2D1TransformedGeometry, mut point: D2D1_POINT_2F, mut stroke_width: f32, stroke_style: *mut ID2D1StrokeStyle, transform: *const D2D1_MATRIX_3X2_F, mut tolerance: f32, contains: *mut BOOL) -> HRESULT {
    let geometry: *mut d2d_geometry = impl_from_ID2D1TransformedGeometry(iface);
    let mut g: D2D1_MATRIX_3X2_F = core::mem::zeroed();

    WINE_TRACE!("iface %p, point %s, stroke_width %.8e, stroke_style %p, transform %p, tolerance %.8e, contains %p.\n", iface, debug_d2d_point_2f(core::ptr::addr_of_mut!(point)), stroke_width as ::core::ffi::c_double, stroke_style, transform, tolerance as ::core::ffi::c_double, contains);

    g = (*geometry).transform;
    stroke_width /= g.__bindgen_anon_1.__bindgen_anon_1.m11;
    if !transform.is_null() {
        d2d_matrix_multiply(core::ptr::addr_of_mut!(g), transform);
    }

    if tolerance <= 0.0f32 {
        tolerance = D2D1_DEFAULT_FLATTENING_TOLERANCE as f32; // C: (0.25f); bindgen emits f64
    }

    return ID2D1Geometry_StrokeContainsPoint(
        (*geometry).u.transformed.src_geometry,
        point,
        stroke_width,
        stroke_style,
        core::ptr::addr_of_mut!(g),
        tolerance,
        contains,
    );
}
unsafe extern "system" fn d2d_transformed_geometry_FillContainsPoint(iface: *mut ID2D1TransformedGeometry, point: D2D1_POINT_2F, transform: *const D2D1_MATRIX_3X2_F, tolerance: f32, contains: *mut BOOL) -> HRESULT {
    let geometry: *mut d2d_geometry = impl_from_ID2D1TransformedGeometry(iface);
    let mut g: D2D1_MATRIX_3X2_F = core::mem::zeroed();

    g = (*geometry).transform;
    if !transform.is_null() {
        d2d_matrix_multiply(core::ptr::addr_of_mut!(g), transform);
    }

    return ID2D1Geometry_FillContainsPoint((*geometry).u.transformed.src_geometry, point, core::ptr::addr_of_mut!(g), tolerance, contains);
}
unsafe extern "system" fn d2d_transformed_geometry_CompareWithGeometry(
    iface: *mut ID2D1TransformedGeometry,
    geometry: *mut ID2D1Geometry,
    transform: *const D2D1_MATRIX_3X2_F,
    tolerance: f32,
    relation: *mut D2D1_GEOMETRY_RELATION,
) -> HRESULT {
    // FIXME("iface %p, geometry %p, transform %p, tolerance %.8e, relation %p stub!\n", iface, geometry, transform, tolerance, relation);
    E_NOTIMPL
}

unsafe extern "system" fn d2d_transformed_geometry_Simplify(
    iface: *mut ID2D1TransformedGeometry,
    option: D2D1_GEOMETRY_SIMPLIFICATION_OPTION,
    transform: *const D2D1_MATRIX_3X2_F,
    tolerance: f32,
    sink: *mut ID2D1SimplifiedGeometrySink,
) -> HRESULT {
    let geometry: *mut d2d_geometry = impl_from_ID2D1TransformedGeometry(iface);
    let mut g: D2D1_MATRIX_3X2_F = core::mem::zeroed();

    WINE_TRACE!("iface %p, option %#x, transform %p, tolerance %.8e, sink %p.\n", iface, option as ::core::ffi::c_uint, transform, tolerance as ::core::ffi::c_double, sink);

    g = (*geometry).transform;
    if !transform.is_null() {
        d2d_matrix_multiply(core::ptr::addr_of_mut!(g), transform);
    }

    return ID2D1Geometry_Simplify(
        (*geometry).u.transformed.src_geometry,
        option,
        core::ptr::addr_of_mut!(g),
        tolerance,
        sink,
    );
}
unsafe extern "system" fn d2d_transformed_geometry_Tessellate(
    iface: *mut ID2D1TransformedGeometry,
    transform: *const D2D1_MATRIX_3X2_F,
    tolerance: f32,
    sink: *mut ID2D1TessellationSink,
) -> HRESULT {
    // FIXME("iface %p, transform %p, tolerance %.8e, sink %p stub!\n", iface, transform, tolerance, sink);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_transformed_geometry_CombineWithGeometry(
    iface: *mut ID2D1TransformedGeometry,
    geometry: *mut ID2D1Geometry,
    combine_mode: D2D1_COMBINE_MODE,
    transform: *const D2D1_MATRIX_3X2_F,
    tolerance: f32,
    sink: *mut ID2D1SimplifiedGeometrySink,
) -> HRESULT {
    // FIXME("iface %p, geometry %p, combine_mode %#x, transform %p, tolerance %.8e, sink %p stub!\n", iface, geometry, combine_mode, transform, tolerance, sink);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_transformed_geometry_Outline(
    iface: *mut ID2D1TransformedGeometry,
    transform: *const D2D1_MATRIX_3X2_F,
    tolerance: f32,
    sink: *mut ID2D1SimplifiedGeometrySink,
) -> HRESULT {
    // FIXME("iface %p, transform %p, tolerance %.8e, sink %p stub!\n", iface, transform, tolerance, sink);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_transformed_geometry_ComputeArea(
    iface: *mut ID2D1TransformedGeometry,
    transform: *const D2D1_MATRIX_3X2_F,
    tolerance: f32,
    area: *mut f32,
) -> HRESULT {
    // FIXME("iface %p, transform %p, tolerance %.8e, area %p stub!\n", iface, transform, tolerance, area);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_transformed_geometry_ComputeLength(
    iface: *mut ID2D1TransformedGeometry,
    transform: *const D2D1_MATRIX_3X2_F,
    tolerance: f32,
    length: *mut f32,
) -> HRESULT {
    // FIXME("iface %p, transform %p, tolerance %.8e, length %p stub!\n", iface, transform, tolerance, length);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_transformed_geometry_ComputePointAtLength(
    iface: *mut ID2D1TransformedGeometry,
    length: f32,
    transform: *const D2D1_MATRIX_3X2_F,
    tolerance: f32,
    point: *mut D2D1_POINT_2F,
    tangent: *mut D2D1_POINT_2F,
) -> HRESULT {
    // FIXME("iface %p, length %.8e, transform %p, tolerance %.8e, point %p, tangent %p stub!\n", iface, length, transform, tolerance, point, tangent);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_transformed_geometry_Widen(
    iface: *mut ID2D1TransformedGeometry,
    stroke_width: f32,
    stroke_style: *mut ID2D1StrokeStyle,
    transform: *const D2D1_MATRIX_3X2_F,
    tolerance: f32,
    sink: *mut ID2D1SimplifiedGeometrySink,
) -> HRESULT {
    // FIXME("iface %p, stroke_width %.8e, stroke_style %p, transform %p, tolerance %.8e, sink %p stub!\n", iface, stroke_width, stroke_style, transform, tolerance, sink);
    E_NOTIMPL
}

unsafe extern "system" fn d2d_transformed_geometry_GetSourceGeometry(iface: *mut ID2D1TransformedGeometry, src_geometry: *mut *mut ID2D1Geometry) {
    let mut geometry: *mut d2d_geometry = impl_from_ID2D1TransformedGeometry(iface);

    TRACE!("iface %p, src_geometry %p.\n", iface, src_geometry);

    *src_geometry = (*geometry).u.transformed.src_geometry;
    ID2D1Geometry_AddRef(*src_geometry);
}
unsafe extern "system" fn d2d_transformed_geometry_GetTransform(iface: *mut ID2D1TransformedGeometry, transform: *mut D2D1_MATRIX_3X2_F) {
    let geometry: *mut d2d_geometry = impl_from_ID2D1TransformedGeometry(iface);

    *transform = (*geometry).u.transformed.transform;
}
#[no_mangle]
pub unsafe extern "C" fn d2d_transformed_geometry_init(
    geometry: *mut d2d_geometry,
    factory: *mut ID2D1Factory,
    src_geometry: *mut ID2D1Geometry,
    transform: *const D2D_MATRIX_3X2_F,
) {
    let mut src_impl: *mut d2d_geometry = core::ptr::null_mut();
    let mut g: D2D_MATRIX_3X2_F = core::mem::zeroed();

    src_impl = unsafe_impl_from_ID2D1Geometry(src_geometry);

    g = (*src_impl).transform;
    d2d_matrix_multiply(core::ptr::addr_of_mut!(g), transform);
    d2d_geometry_init(
        geometry,
        factory,
        core::ptr::addr_of_mut!(g),
        core::ptr::addr_of!(d2d_transformed_geometry_vtbl) as *mut ID2D1GeometryVtbl,
    );
    (*geometry).u.transformed.src_geometry = src_geometry;
    ID2D1Geometry_AddRef((*geometry).u.transformed.src_geometry);
    (*geometry).u.transformed.transform = *transform;
    (*geometry).fill = (*src_impl).fill;
    (*geometry).outline = (*src_impl).outline;
}

unsafe extern "C" fn impl_from_ID2D1GeometryGroup(iface: *mut ID2D1GeometryGroup) -> *mut d2d_geometry {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(d2d_geometry, ID2D1Geometry_iface)) as *mut d2d_geometry;
}

unsafe extern "system" fn d2d_geometry_group_QueryInterface(
    iface: *mut ID2D1GeometryGroup,
    iid: *const IID,
    out: *mut *mut core::ffi::c_void,
) -> HRESULT {
    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1GeometryGroup)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1Geometry)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1Resource)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IUnknown)) != false
    {
        ID2D1GeometryGroup_AddRef(iface);
        *out = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!(
        "%s not implemented, returning E_NOINTERFACE.\n",
        debugstr_guid(iid)
    );

    *out = core::ptr::null_mut();
    return E_NOINTERFACE;
}
unsafe extern "system" fn d2d_geometry_group_AddRef(mut iface: *mut ID2D1GeometryGroup) -> ULONG {
    let mut geometry: *mut d2d_geometry = impl_from_ID2D1GeometryGroup(iface);
    let mut refcount: ULONG = InterlockedIncrement(
        core::ptr::addr_of_mut!((*geometry).refcount) as *mut core::ffi::c_long,
    ) as ULONG;
    WINE_TRACE!("%p increasing refcount to %lu.\n", iface, refcount);
    return refcount;
}

unsafe extern "system" fn d2d_geometry_group_Release(iface: *mut ID2D1GeometryGroup) -> ULONG {
    let geometry: *mut d2d_geometry = impl_from_ID2D1GeometryGroup(iface);
    let refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*geometry).refcount) as *mut core::ffi::c_long) as ULONG;
    let mut i: u32;

    if refcount == 0 {
        i = 0;
        while i < (*geometry).u.group.geometry_count {
            ID2D1Geometry_Release(*(*geometry).u.group.src_geometries.add(i as usize));
            i += 1;
        }
        free((*geometry).u.group.src_geometries as *mut core::ffi::c_void);
        d2d_geometry_cleanup(geometry);
        free(geometry as *mut core::ffi::c_void);
    }

    return refcount;
}
unsafe extern "system" fn d2d_geometry_group_GetFactory(iface: *mut ID2D1GeometryGroup, factory: *mut *mut ID2D1Factory) {
    let mut geometry: *mut d2d_geometry = impl_from_ID2D1GeometryGroup(iface);

    *factory = (*geometry).factory;
    ID2D1Factory_AddRef(*factory);
}

unsafe extern "system" fn d2d_geometry_group_GetBounds(
    iface: *mut ID2D1GeometryGroup,
    transform: *const D2D1_MATRIX_3X2_F,
    bounds: *mut D2D1_RECT_F,
) -> HRESULT {
    let geometry: *mut d2d_geometry = impl_from_ID2D1GeometryGroup(iface);
    let mut rect: D2D1_RECT_F = core::mem::zeroed();
    let mut i: ::core::ffi::c_uint;

    (*bounds).left = FLT_MAX;
    (*bounds).top = FLT_MAX;
    (*bounds).right = -FLT_MAX;
    (*bounds).bottom = -FLT_MAX;

    i = 0;
    while i < (*geometry).u.group.geometry_count {
        if (ID2D1Geometry_GetBounds(
            *(*geometry).u.group.src_geometries.offset(i as isize),
            transform,
            core::ptr::addr_of_mut!(rect),
        )) >= 0
        {
            d2d_rect_union(bounds, core::ptr::addr_of_mut!(rect));
        }
        i += 1;
    }

    return S_OK;
}
unsafe extern "system" fn d2d_geometry_group_GetWidenedBounds(
    iface: *mut ID2D1GeometryGroup,
    stroke_width: f32,
    stroke_style: *mut ID2D1StrokeStyle,
    transform: *const D2D1_MATRIX_3X2_F,
    tolerance: f32,
    bounds: *mut D2D1_RECT_F,
) -> HRESULT {
    // FIXME("iface %p, stroke_width %.8e, stroke_style %p, transform %p, tolerance %.8e, bounds %p stub!\n", iface, stroke_width, stroke_style, transform, tolerance, bounds);
    E_NOTIMPL
}

unsafe extern "system" fn d2d_geometry_group_StrokeContainsPoint(iface: *mut ID2D1GeometryGroup, mut point: D2D1_POINT_2F, stroke_width: f32, stroke_style: *mut ID2D1StrokeStyle, transform: *const D2D1_MATRIX_3X2_F, tolerance: f32, contains: *mut BOOL) -> HRESULT {
    WINE_FIXME!("iface %p, point %s, stroke_width %.8e, stroke_style %p, transform %p, tolerance %.8e, contains %p.\n", iface, debug_d2d_point_2f(core::ptr::addr_of_mut!(point)), stroke_width as f64, stroke_style, transform, tolerance as f64, contains);
    return E_NOTIMPL;
}
unsafe extern "system" fn d2d_geometry_group_FillContainsPoint(
    mut iface: *mut ID2D1GeometryGroup,
    mut point: D2D1_POINT_2F,
    mut transform: *const D2D1_MATRIX_3X2_F,
    mut tolerance: f32,
    mut contains: *mut BOOL,
) -> HRESULT {
    WINE_FIXME!("iface %p, point %s, transform %p, tolerance %.8e, contains %p stub!.\n", iface, debug_d2d_point_2f(core::ptr::addr_of_mut!(point)), transform, tolerance as f64, contains);
    return E_NOTIMPL;
}
unsafe extern "system" fn d2d_geometry_group_CompareWithGeometry(
    iface: *mut ID2D1GeometryGroup,
    geometry: *mut ID2D1Geometry,
    transform: *const D2D1_MATRIX_3X2_F,
    tolerance: f32,
    relation: *mut D2D1_GEOMETRY_RELATION,
) -> HRESULT {
    // FIXME("iface %p, geometry %p, transform %p, tolerance %.8e, relation %p stub!\n", iface, geometry, transform, tolerance, relation);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_geometry_group_Simplify(
    iface: *mut ID2D1GeometryGroup,
    option: D2D1_GEOMETRY_SIMPLIFICATION_OPTION,
    transform: *const D2D1_MATRIX_3X2_F,
    tolerance: f32,
    sink: *mut ID2D1SimplifiedGeometrySink,
) -> HRESULT {
    // FIXME("iface %p, option %#x, transform %p, tolerance %.8e, sink %p stub!.\n", iface, option, transform, tolerance, sink);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_geometry_group_Tessellate(
    iface: *mut ID2D1GeometryGroup,
    transform: *const D2D1_MATRIX_3X2_F,
    tolerance: f32,
    sink: *mut ID2D1TessellationSink,
) -> HRESULT {
    // FIXME("iface %p, transform %p, tolerance %.8e, sink %p stub!\n", iface, transform, tolerance, sink);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_geometry_group_CombineWithGeometry(
    iface: *mut ID2D1GeometryGroup,
    geometry: *mut ID2D1Geometry,
    combine_mode: D2D1_COMBINE_MODE,
    transform: *const D2D1_MATRIX_3X2_F,
    tolerance: f32,
    sink: *mut ID2D1SimplifiedGeometrySink,
) -> HRESULT {
    // FIXME("iface %p, geometry %p, combine_mode %#x, transform %p, tolerance %.8e, sink %p stub!\n", iface, geometry, combine_mode, transform, tolerance, sink);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_geometry_group_Outline(
    iface: *mut ID2D1GeometryGroup,
    transform: *const D2D1_MATRIX_3X2_F,
    tolerance: f32,
    sink: *mut ID2D1SimplifiedGeometrySink,
) -> HRESULT {
    // FIXME("iface %p, transform %p, tolerance %.8e, sink %p stub!\n", iface, transform, tolerance, sink);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_geometry_group_ComputeArea(
    iface: *mut ID2D1GeometryGroup,
    transform: *const D2D1_MATRIX_3X2_F,
    tolerance: f32,
    area: *mut f32,
) -> HRESULT {
    // FIXME("iface %p, transform %p, tolerance %.8e, area %p stub!\n", iface, transform, tolerance, area);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_geometry_group_ComputeLength(
    iface: *mut ID2D1GeometryGroup,
    transform: *const D2D1_MATRIX_3X2_F,
    tolerance: f32,
    length: *mut f32,
) -> HRESULT {
    // FIXME("iface %p, transform %p, tolerance %.8e, length %p stub!\n", iface, transform, tolerance, length);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_geometry_group_ComputePointAtLength(
    iface: *mut ID2D1GeometryGroup,
    length: f32,
    transform: *const D2D1_MATRIX_3X2_F,
    tolerance: f32,
    point: *mut D2D1_POINT_2F,
    tangent: *mut D2D1_POINT_2F,
) -> HRESULT {
    // FIXME("iface %p, length %.8e, transform %p, tolerance %.8e, point %p, tangent %p stub!\n", iface, length, transform, tolerance, point, tangent);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_geometry_group_Widen(
    iface: *mut ID2D1GeometryGroup,
    stroke_width: f32,
    stroke_style: *mut ID2D1StrokeStyle,
    transform: *const D2D1_MATRIX_3X2_F,
    tolerance: f32,
    sink: *mut ID2D1SimplifiedGeometrySink,
) -> HRESULT {
    // FIXME("iface %p, stroke_width %.8e, stroke_style %p, transform %p, tolerance %.8e, sink %p stub!\n", iface, stroke_width, stroke_style, transform, tolerance, sink);
    E_NOTIMPL
}

unsafe extern "system" fn d2d_geometry_group_GetFillMode(iface: *mut ID2D1GeometryGroup) -> D2D1_FILL_MODE {
    let mut geometry: *mut d2d_geometry = impl_from_ID2D1GeometryGroup(iface);

    return (*geometry).u.group.fill_mode;
}

unsafe extern "system" fn d2d_geometry_group_GetSourceGeometryCount(iface: *mut ID2D1GeometryGroup) -> UINT32 {
    let geometry: *mut d2d_geometry = impl_from_ID2D1GeometryGroup(iface);

    return (*geometry).u.group.geometry_count;
}

unsafe extern "system" fn d2d_geometry_group_GetSourceGeometries(iface: *mut ID2D1GeometryGroup, geometries: *mut *mut ID2D1Geometry, mut geometry_count: UINT32) {
    let geometry: *mut d2d_geometry = impl_from_ID2D1GeometryGroup(iface);
    let mut i: u32 = 0;

    geometry_count = if geometry_count < (*geometry).u.group.geometry_count {
        geometry_count
    } else {
        (*geometry).u.group.geometry_count
    };
    while i < geometry_count {
        let slot: *mut *mut ID2D1Geometry = geometries.add(i as usize);
        *slot = *(*geometry).u.group.src_geometries.add(i as usize);
        ID2D1Geometry_AddRef(*slot);
        i = i.wrapping_add(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn d2d_geometry_group_init(
    geometry: *mut d2d_geometry,
    factory: *mut ID2D1Factory,
    fill_mode: D2D1_FILL_MODE,
    geometries: *mut *mut ID2D1Geometry,
    geometry_count: u32,
) -> HRESULT {
    let mut i: u32;

    d2d_geometry_init(
        geometry,
        factory,
        core::ptr::addr_of!(identity),
        core::ptr::addr_of!(d2d_geometry_group_vtbl) as *mut ID2D1GeometryVtbl,
    );

    (*geometry).u.group.src_geometries = calloc(
        geometry_count as usize,
        core::mem::size_of::<*mut ID2D1Geometry>(),
    ) as *mut *mut ID2D1Geometry;
    if (*geometry).u.group.src_geometries.is_null() {
        d2d_geometry_cleanup(geometry);
        return E_OUTOFMEMORY;
    }

    i = 0;
    while i < geometry_count {
        let slot: *mut *mut ID2D1Geometry = (*geometry).u.group.src_geometries.offset(i as isize);
        *slot = *geometries.offset(i as isize);
        ID2D1Geometry_AddRef(*slot);
        i = i.wrapping_add(1);
    }
    (*geometry).u.group.geometry_count = geometry_count as UINT32;
    (*geometry).u.group.fill_mode = fill_mode;

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn unsafe_impl_from_ID2D1Geometry(iface: *mut ID2D1Geometry) -> *mut d2d_geometry {
    if iface.is_null() {
        return core::ptr::null_mut();
    }
    ASSERT!(
        (*iface).lpVtbl == core::ptr::addr_of!(d2d_ellipse_geometry_vtbl) as *const ID2D1GeometryVtbl
            || (*iface).lpVtbl == core::ptr::addr_of!(d2d_path_geometry_vtbl) as *const ID2D1GeometryVtbl
            || (*iface).lpVtbl == core::ptr::addr_of!(d2d_rectangle_geometry_vtbl) as *const ID2D1GeometryVtbl
            || (*iface).lpVtbl == core::ptr::addr_of!(d2d_rounded_rectangle_geometry_vtbl) as *const ID2D1GeometryVtbl
            || (*iface).lpVtbl == core::ptr::addr_of!(d2d_transformed_geometry_vtbl) as *const ID2D1GeometryVtbl
            || (*iface).lpVtbl == core::ptr::addr_of!(d2d_geometry_group_vtbl) as *const ID2D1GeometryVtbl
    );
    return (iface as usize).wrapping_sub(core::mem::offset_of!(d2d_geometry, ID2D1Geometry_iface))
        as *mut d2d_geometry;
}

// COM vtable tables — generated from geometry.c by vtbl_gen.py
/// geometry.c:3355 `static const ID2D1GeometrySinkVtbl d2d_geometry_sink_vtbl`  (slot order: rust:types_amd64.rs)
pub static d2d_geometry_sink_vtbl: ID2D1GeometrySinkVtbl = ID2D1GeometrySinkVtbl {
    QueryInterface: Some(d2d_geometry_sink_QueryInterface),
    AddRef: Some(d2d_geometry_sink_AddRef),
    Release: Some(d2d_geometry_sink_Release),
    SetFillMode: Some(d2d_geometry_sink_SetFillMode),
    SetSegmentFlags: Some(d2d_geometry_sink_SetSegmentFlags),
    BeginFigure: Some(d2d_geometry_sink_BeginFigure),
    AddLines: Some(d2d_geometry_sink_AddLines),
    AddBeziers: Some(d2d_geometry_sink_AddBeziers),
    EndFigure: Some(d2d_geometry_sink_EndFigure),
    Close: Some(d2d_geometry_sink_Close),
    AddLine: Some(d2d_geometry_sink_AddLine),
    AddBezier: Some(d2d_geometry_sink_AddBezier),
    AddQuadraticBezier: Some(d2d_geometry_sink_AddQuadraticBezier),
    AddQuadraticBeziers: Some(d2d_geometry_sink_AddQuadraticBeziers),
    AddArc: Some(d2d_geometry_sink_AddArc),
};

/// geometry.c:3939 `static const ID2D1PathGeometry1Vtbl d2d_path_geometry_vtbl`  (slot order: rust:types_amd64.rs)
pub static d2d_path_geometry_vtbl: ID2D1PathGeometry1Vtbl = ID2D1PathGeometry1Vtbl {
    QueryInterface: Some(d2d_path_geometry_QueryInterface),
    AddRef: Some(d2d_path_geometry_AddRef),
    Release: Some(d2d_path_geometry_Release),
    GetFactory: Some(d2d_path_geometry_GetFactory),
    GetBounds: Some(d2d_path_geometry_GetBounds),
    GetWidenedBounds: Some(d2d_path_geometry_GetWidenedBounds),
    StrokeContainsPoint: Some(d2d_path_geometry_StrokeContainsPoint),
    FillContainsPoint: Some(d2d_path_geometry_FillContainsPoint),
    CompareWithGeometry: Some(d2d_path_geometry_CompareWithGeometry),
    Simplify: Some(d2d_path_geometry_Simplify),
    Tessellate: Some(d2d_path_geometry_Tessellate),
    CombineWithGeometry: Some(d2d_path_geometry_CombineWithGeometry),
    Outline: Some(d2d_path_geometry_Outline),
    ComputeArea: Some(d2d_path_geometry_ComputeArea),
    ComputeLength: Some(d2d_path_geometry_ComputeLength),
    ComputePointAtLength: Some(d2d_path_geometry_ComputePointAtLength),
    Widen: Some(d2d_path_geometry_Widen),
    Open: Some(d2d_path_geometry_Open),
    Stream: Some(d2d_path_geometry_Stream),
    GetSegmentCount: Some(d2d_path_geometry_GetSegmentCount),
    GetFigureCount: Some(d2d_path_geometry_GetFigureCount),
    ComputePointAndSegmentAtLength: Some(d2d_path_geometry1_ComputePointAndSegmentAtLength),
};

/// geometry.c:4163 `static const ID2D1EllipseGeometryVtbl d2d_ellipse_geometry_vtbl`  (slot order: rust:types_amd64.rs)
pub static d2d_ellipse_geometry_vtbl: ID2D1EllipseGeometryVtbl = ID2D1EllipseGeometryVtbl {
    QueryInterface: Some(d2d_ellipse_geometry_QueryInterface),
    AddRef: Some(d2d_ellipse_geometry_AddRef),
    Release: Some(d2d_ellipse_geometry_Release),
    GetFactory: Some(d2d_ellipse_geometry_GetFactory),
    GetBounds: Some(d2d_ellipse_geometry_GetBounds),
    GetWidenedBounds: Some(d2d_ellipse_geometry_GetWidenedBounds),
    StrokeContainsPoint: Some(d2d_ellipse_geometry_StrokeContainsPoint),
    FillContainsPoint: Some(d2d_ellipse_geometry_FillContainsPoint),
    CompareWithGeometry: Some(d2d_ellipse_geometry_CompareWithGeometry),
    Simplify: Some(d2d_ellipse_geometry_Simplify),
    Tessellate: Some(d2d_ellipse_geometry_Tessellate),
    CombineWithGeometry: Some(d2d_ellipse_geometry_CombineWithGeometry),
    Outline: Some(d2d_ellipse_geometry_Outline),
    ComputeArea: Some(d2d_ellipse_geometry_ComputeArea),
    ComputeLength: Some(d2d_ellipse_geometry_ComputeLength),
    ComputePointAtLength: Some(d2d_ellipse_geometry_ComputePointAtLength),
    Widen: Some(d2d_ellipse_geometry_Widen),
    GetEllipse: Some(d2d_ellipse_geometry_GetEllipse),
};

/// geometry.c:4569 `static const ID2D1RectangleGeometryVtbl d2d_rectangle_geometry_vtbl`  (slot order: rust:types_amd64.rs)
pub static d2d_rectangle_geometry_vtbl: ID2D1RectangleGeometryVtbl = ID2D1RectangleGeometryVtbl {
    QueryInterface: Some(d2d_rectangle_geometry_QueryInterface),
    AddRef: Some(d2d_rectangle_geometry_AddRef),
    Release: Some(d2d_rectangle_geometry_Release),
    GetFactory: Some(d2d_rectangle_geometry_GetFactory),
    GetBounds: Some(d2d_rectangle_geometry_GetBounds),
    GetWidenedBounds: Some(d2d_rectangle_geometry_GetWidenedBounds),
    StrokeContainsPoint: Some(d2d_rectangle_geometry_StrokeContainsPoint),
    FillContainsPoint: Some(d2d_rectangle_geometry_FillContainsPoint),
    CompareWithGeometry: Some(d2d_rectangle_geometry_CompareWithGeometry),
    Simplify: Some(d2d_rectangle_geometry_Simplify),
    Tessellate: Some(d2d_rectangle_geometry_Tessellate),
    CombineWithGeometry: Some(d2d_rectangle_geometry_CombineWithGeometry),
    Outline: Some(d2d_rectangle_geometry_Outline),
    ComputeArea: Some(d2d_rectangle_geometry_ComputeArea),
    ComputeLength: Some(d2d_rectangle_geometry_ComputeLength),
    ComputePointAtLength: Some(d2d_rectangle_geometry_ComputePointAtLength),
    Widen: Some(d2d_rectangle_geometry_Widen),
    GetRect: Some(d2d_rectangle_geometry_GetRect),
};

/// geometry.c:4854 `static const ID2D1RoundedRectangleGeometryVtbl d2d_rounded_rectangle_geometry_vtbl`  (slot order: rust:types_amd64.rs)
pub static d2d_rounded_rectangle_geometry_vtbl: ID2D1RoundedRectangleGeometryVtbl = ID2D1RoundedRectangleGeometryVtbl {
    QueryInterface: Some(d2d_rounded_rectangle_geometry_QueryInterface),
    AddRef: Some(d2d_rounded_rectangle_geometry_AddRef),
    Release: Some(d2d_rounded_rectangle_geometry_Release),
    GetFactory: Some(d2d_rounded_rectangle_geometry_GetFactory),
    GetBounds: Some(d2d_rounded_rectangle_geometry_GetBounds),
    GetWidenedBounds: Some(d2d_rounded_rectangle_geometry_GetWidenedBounds),
    StrokeContainsPoint: Some(d2d_rounded_rectangle_geometry_StrokeContainsPoint),
    FillContainsPoint: Some(d2d_rounded_rectangle_geometry_FillContainsPoint),
    CompareWithGeometry: Some(d2d_rounded_rectangle_geometry_CompareWithGeometry),
    Simplify: Some(d2d_rounded_rectangle_geometry_Simplify),
    Tessellate: Some(d2d_rounded_rectangle_geometry_Tessellate),
    CombineWithGeometry: Some(d2d_rounded_rectangle_geometry_CombineWithGeometry),
    Outline: Some(d2d_rounded_rectangle_geometry_Outline),
    ComputeArea: Some(d2d_rounded_rectangle_geometry_ComputeArea),
    ComputeLength: Some(d2d_rounded_rectangle_geometry_ComputeLength),
    ComputePointAtLength: Some(d2d_rounded_rectangle_geometry_ComputePointAtLength),
    Widen: Some(d2d_rounded_rectangle_geometry_Widen),
    GetRoundedRect: Some(d2d_rounded_rectangle_geometry_GetRoundedRect),
};

/// geometry.c:5203 `static const ID2D1TransformedGeometryVtbl d2d_transformed_geometry_vtbl`  (slot order: rust:types_amd64.rs)
pub static d2d_transformed_geometry_vtbl: ID2D1TransformedGeometryVtbl = ID2D1TransformedGeometryVtbl {
    QueryInterface: Some(d2d_transformed_geometry_QueryInterface),
    AddRef: Some(d2d_transformed_geometry_AddRef),
    Release: Some(d2d_transformed_geometry_Release),
    GetFactory: Some(d2d_transformed_geometry_GetFactory),
    GetBounds: Some(d2d_transformed_geometry_GetBounds),
    GetWidenedBounds: Some(d2d_transformed_geometry_GetWidenedBounds),
    StrokeContainsPoint: Some(d2d_transformed_geometry_StrokeContainsPoint),
    FillContainsPoint: Some(d2d_transformed_geometry_FillContainsPoint),
    CompareWithGeometry: Some(d2d_transformed_geometry_CompareWithGeometry),
    Simplify: Some(d2d_transformed_geometry_Simplify),
    Tessellate: Some(d2d_transformed_geometry_Tessellate),
    CombineWithGeometry: Some(d2d_transformed_geometry_CombineWithGeometry),
    Outline: Some(d2d_transformed_geometry_Outline),
    ComputeArea: Some(d2d_transformed_geometry_ComputeArea),
    ComputeLength: Some(d2d_transformed_geometry_ComputeLength),
    ComputePointAtLength: Some(d2d_transformed_geometry_ComputePointAtLength),
    Widen: Some(d2d_transformed_geometry_Widen),
    GetSourceGeometry: Some(d2d_transformed_geometry_GetSourceGeometry),
    GetTransform: Some(d2d_transformed_geometry_GetTransform),
};

/// geometry.c:5473 `static const ID2D1GeometryGroupVtbl d2d_geometry_group_vtbl`  (slot order: rust:types_amd64.rs)
pub static d2d_geometry_group_vtbl: ID2D1GeometryGroupVtbl = ID2D1GeometryGroupVtbl {
    QueryInterface: Some(d2d_geometry_group_QueryInterface),
    AddRef: Some(d2d_geometry_group_AddRef),
    Release: Some(d2d_geometry_group_Release),
    GetFactory: Some(d2d_geometry_group_GetFactory),
    GetBounds: Some(d2d_geometry_group_GetBounds),
    GetWidenedBounds: Some(d2d_geometry_group_GetWidenedBounds),
    StrokeContainsPoint: Some(d2d_geometry_group_StrokeContainsPoint),
    FillContainsPoint: Some(d2d_geometry_group_FillContainsPoint),
    CompareWithGeometry: Some(d2d_geometry_group_CompareWithGeometry),
    Simplify: Some(d2d_geometry_group_Simplify),
    Tessellate: Some(d2d_geometry_group_Tessellate),
    CombineWithGeometry: Some(d2d_geometry_group_CombineWithGeometry),
    Outline: Some(d2d_geometry_group_Outline),
    ComputeArea: Some(d2d_geometry_group_ComputeArea),
    ComputeLength: Some(d2d_geometry_group_ComputeLength),
    ComputePointAtLength: Some(d2d_geometry_group_ComputePointAtLength),
    Widen: Some(d2d_geometry_group_Widen),
    GetFillMode: Some(d2d_geometry_group_GetFillMode),
    GetSourceGeometryCount: Some(d2d_geometry_group_GetSourceGeometryCount),
    GetSourceGeometries: Some(d2d_geometry_group_GetSourceGeometries),
};
