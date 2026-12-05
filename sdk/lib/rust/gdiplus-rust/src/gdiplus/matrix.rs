use crate::gdiplus::gdiplus::debugstr_matrix;
use crate::prelude::*;
use core::ffi::c_void;

unsafe extern "C" fn matrix_multiply(left: *const REAL, right: *const REAL, out: *mut REAL) {
    let mut temp = [0.0 as REAL; 6];
    temp[0 as usize] = *left.offset(0 as isize) * *right.offset(0 as isize) + *left.offset(1 as isize) * *right.offset(2 as isize);
    temp[1 as usize] = *left.offset(0 as isize) * *right.offset(1 as isize) + *left.offset(1 as isize) * *right.offset(3 as isize);
    temp[2 as usize] = *left.offset(2 as isize) * *right.offset(0 as isize) + *left.offset(3 as isize) * *right.offset(2 as isize);
    temp[3 as usize] = *left.offset(2 as isize) * *right.offset(1 as isize) + *left.offset(3 as isize) * *right.offset(3 as isize);
    temp[4 as usize] = *left.offset(4 as isize) * *right.offset(0 as isize) + *left.offset(5 as isize) * *right.offset(2 as isize) + *right.offset(4 as isize);
    temp[5 as usize] = *left.offset(4 as isize) * *right.offset(1 as isize) + *left.offset(5 as isize) * *right.offset(3 as isize) + *right.offset(5 as isize);
    memcpy(
        out as *mut core::ffi::c_void,
        temp.as_mut_ptr() as *const core::ffi::c_void,
        (6 as usize).wrapping_mul(core::mem::size_of::<REAL>()),
    );
}

unsafe extern "C" fn matrix_det(matrix: *const GpMatrix) -> REAL {
    return (*matrix).matrix[0 as usize] * (*matrix).matrix[3 as usize] - (*matrix).matrix[1 as usize] * (*matrix).matrix[2 as usize];
}

#[no_mangle]
pub unsafe extern "system" fn GdipCreateMatrix2(m11: REAL, m12: REAL, m21: REAL, m22: REAL, dx: REAL, dy: REAL, matrix: *mut *mut GpMatrix) -> GpStatus {
    if matrix.is_null() {
        return InvalidParameter;
    }

    *matrix = malloc(core::mem::size_of::<GpMatrix>() as size_t) as *mut GpMatrix;
    if (*matrix).is_null() {
        return OutOfMemory;
    }

    /* first row */
    (**matrix).matrix[0 as usize] = m11;
    (**matrix).matrix[1 as usize] = m12;
    /* second row */
    (**matrix).matrix[2 as usize] = m21;
    (**matrix).matrix[3 as usize] = m22;
    /* third row */
    (**matrix).matrix[4 as usize] = dx;
    (**matrix).matrix[5 as usize] = dy;

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipCreateMatrix3(
    rect: *const GpRectF,
    pt: *const GpPointF,
    matrix: *mut *mut GpMatrix,
) -> GpStatus {
    let mut m11: REAL;
    let mut m12: REAL;
    let mut m21: REAL;
    let mut m22: REAL;
    let mut dx: REAL;
    let mut dy: REAL;

    if matrix.is_null() || pt.is_null() {
        return InvalidParameter;
    }

    m11 = ((*pt.offset(1 as isize)).X
        - (*pt.offset(0 as isize)).X)
        / (*rect).Width;
    m21 = ((*pt.offset(2 as isize)).X
        - (*pt.offset(0 as isize)).X)
        / (*rect).Height;
    dx = (*pt.offset(0 as isize)).X - m11 * (*rect).X - m21 * (*rect).Y;
    m12 = ((*pt.offset(1 as isize)).Y
        - (*pt.offset(0 as isize)).Y)
        / (*rect).Width;
    m22 = ((*pt.offset(2 as isize)).Y
        - (*pt.offset(0 as isize)).Y)
        / (*rect).Height;
    dy = (*pt.offset(0 as isize)).Y - m12 * (*rect).X - m22 * (*rect).Y;

    return GdipCreateMatrix2(m11, m12, m21, m22, dx, dy, matrix);
}

#[no_mangle]
pub unsafe extern "system" fn GdipCreateMatrix3I(
    rect: *const GpRect,
    pt: *const GpPoint,
    matrix: *mut *mut GpMatrix,
) -> GpStatus {
    let mut rectF: GpRectF = GpRectF {
        X: 0.0,
        Y: 0.0,
        Width: 0.0,
        Height: 0.0,
    };
    let mut ptF: [GpPointF; 3] =
        [GpPointF { X: 0.0, Y: 0.0 }; 3];
    let mut i: ::core::ffi::c_int = 0;
    WINE_TRACE!("(%p, %p, %p)\n", rect, pt, matrix);
    set_rect(
        core::ptr::addr_of_mut!(rectF),
        (*rect).X as REAL,
        (*rect).Y as REAL,
        (*rect).Width as REAL,
        (*rect).Height as REAL,
    );
    i = 0 as ::core::ffi::c_int;
    while i < 3 as ::core::ffi::c_int {
        ptF[i as usize].X = (*pt.offset(i as isize)).X as REAL;
        ptF[i as usize].Y = (*pt.offset(i as isize)).Y as REAL;
        i += 1;
    }
    return GdipCreateMatrix3(
        core::ptr::addr_of_mut!(rectF),
        core::ptr::addr_of_mut!(ptF) as *mut GpPointF,
        matrix,
    );
}

#[no_mangle]
pub unsafe extern "system" fn GdipCloneMatrix(
    mut matrix: *mut GpMatrix,
    mut clone: *mut *mut GpMatrix,
) -> GpStatus {
    WINE_TRACE!("(%s, %p)\n", debugstr_matrix(matrix), clone);
    if matrix.is_null() || clone.is_null() {
        return InvalidParameter;
    }
    *clone = malloc(::core::mem::size_of::<GpMatrix>() as size_t) as *mut GpMatrix;
    if (*clone).is_null() {
        return OutOfMemory;
    }
    **clone = *matrix;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipCreateMatrix(matrix: *mut *mut GpMatrix) -> GpStatus {
    if matrix.is_null() {
        return InvalidParameter;
    }

    *matrix = malloc(core::mem::size_of::<GpMatrix>()) as *mut GpMatrix;
    if (*matrix).is_null() {
        return OutOfMemory;
    }

    (**matrix).matrix[0 as usize] = 1.0;
    (**matrix).matrix[1 as usize] = 0.0;
    (**matrix).matrix[2 as usize] = 0.0;
    (**matrix).matrix[3 as usize] = 1.0;
    (**matrix).matrix[4 as usize] = 0.0;
    (**matrix).matrix[5 as usize] = 0.0;

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipDeleteMatrix(matrix: *mut GpMatrix) -> GpStatus {
    if matrix.is_null() {
        return 2 as GpStatus; // InvalidParameter
    }

    free(matrix as *mut core::ffi::c_void);

    return 0 as GpStatus; // Ok_0
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetMatrixElements(
    matrix: *const GpMatrix,
    out: *mut REAL,
) -> GpStatus {
    WINE_TRACE!("(%s, %p)\n", debugstr_matrix(matrix), out);
    if matrix.is_null() || out.is_null() {
        return InvalidParameter;
    }
    memcpy(
        out as *mut ::core::ffi::c_void,
        &raw const (*matrix).matrix as *const REAL as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[REAL; 6]>() as size_t,
    );
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipInvertMatrix(matrix: *mut GpMatrix) -> GpStatus {
    let mut copy: GpMatrix;
    let mut det: REAL;

    if matrix.is_null() {
        return InvalidParameter;
    }

    /* optimize inverting simple scaling and translation matrices */
    if (*matrix).matrix[1] == 0.0 && (*matrix).matrix[2] == 0.0
    {
        if (*matrix).matrix[0] != 0.0 && (*matrix).matrix[3] != 0.0
        {
            (*matrix).matrix[4] = -(*matrix).matrix[4] / (*matrix).matrix[0];
            (*matrix).matrix[5] = -(*matrix).matrix[5] / (*matrix).matrix[3];
            (*matrix).matrix[0] = 1.0 / (*matrix).matrix[0];
            (*matrix).matrix[3] = 1.0 / (*matrix).matrix[3];

            return Ok_0;
        }
        else
        {
            return InvalidParameter;
        }
    }
    det = matrix_det(matrix);
    if !(fabs(det as f64) >= 1e-5)
    {
        return InvalidParameter;
    }

    det = 1.0 / det;

    copy = *matrix;
    /* store result */
    (*matrix).matrix[0] =   copy.matrix[3] * det;
    (*matrix).matrix[1] =  -copy.matrix[1] * det;
    (*matrix).matrix[2] =  -copy.matrix[2] * det;
    (*matrix).matrix[3] =   copy.matrix[0] * det;
    (*matrix).matrix[4] =  (copy.matrix[2] * copy.matrix[5] - copy.matrix[3] * copy.matrix[4]) * det;
    (*matrix).matrix[5] = -(copy.matrix[0] * copy.matrix[5] - copy.matrix[1] * copy.matrix[4]) * det;

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipIsMatrixInvertible(matrix: *const GpMatrix, result: *mut BOOL) -> GpStatus {
    TRACE!("(%s, %p)\n", debugstr_matrix(matrix), result);

    if matrix.is_null() || result.is_null() {
        return InvalidParameter;
    }

    if (*matrix).matrix[1 as usize] == 0 as REAL
        && (*matrix).matrix[2 as usize] == 0 as REAL
    {
        *result = ((*matrix).matrix[0 as usize] != 0 as REAL
            && (*matrix).matrix[3 as usize] != 0 as REAL)
            as BOOL;
    } else {
        *result = (fabs(matrix_det(matrix) as f64) >= 1e-5) as BOOL;
    }

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipMultiplyMatrix(
    mut matrix: *mut GpMatrix,
    mut matrix2: *const GpMatrix,
    mut order: GpMatrixOrder,
) -> GpStatus {
    TRACE!(
        "(%s, %s, %d)\n",
        debugstr_matrix(matrix),
        debugstr_matrix(matrix2),
        order as u32
    );

    if matrix.is_null() || matrix2.is_null() {
        return InvalidParameter;
    }

    if order as u32 == MatrixOrderAppend as i32 as u32 {
        matrix_multiply(
            &raw mut (*matrix).matrix as *mut REAL,
            &raw const (*matrix2).matrix as *const REAL,
            &raw mut (*matrix).matrix as *mut REAL,
        );
    } else if order as u32 == MatrixOrderPrepend as i32 as u32 {
        matrix_multiply(
            &raw const (*matrix2).matrix as *const REAL,
            &raw mut (*matrix).matrix as *mut REAL,
            &raw mut (*matrix).matrix as *mut REAL,
        );
    } else {
        return InvalidParameter;
    }

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipRotateMatrix(
    mut matrix: *mut GpMatrix,
    mut angle: REAL,
    mut order: GpMatrixOrder,
) -> GpStatus {
    let mut cos_theta: REAL = 0.0;
    let mut sin_theta: REAL = 0.0;
    let mut rotate: [REAL; 6] = [0.0; 6];

    TRACE!(
        "(%p, %.2f, %d)\n",
        debugstr_matrix(matrix),
        angle as f64,
        order as ::core::ffi::c_uint
    );

    if matrix.is_null() {
        return InvalidParameter;
    }

    angle = deg2rad(angle);
    cos_theta = cos(angle as f64) as REAL;
    sin_theta = sin(angle as f64) as REAL;

    rotate[0 as usize] = cos_theta;
    rotate[1 as usize] = sin_theta;
    rotate[2 as usize] = -sin_theta;
    rotate[3 as usize] = cos_theta;
    rotate[4 as usize] = 0.0f32;
    rotate[5 as usize] = 0.0f32;

    if order as ::core::ffi::c_uint
        == MatrixOrderAppend as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        matrix_multiply(
            &raw mut (*matrix).matrix as *mut REAL,
            &raw mut rotate as *mut REAL,
            &raw mut (*matrix).matrix as *mut REAL,
        );
    } else if order as ::core::ffi::c_uint
        == MatrixOrderPrepend as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        matrix_multiply(
            &raw mut rotate as *mut REAL,
            &raw mut (*matrix).matrix as *mut REAL,
            &raw mut (*matrix).matrix as *mut REAL,
        );
    } else {
        return InvalidParameter;
    }

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipScaleMatrix(
    matrix: *mut GpMatrix,
    scaleX: REAL,
    scaleY: REAL,
    order: GpMatrixOrder,
) -> GpStatus {
    if matrix.is_null() {
        return InvalidParameter;
    }

    if order == MatrixOrderAppend {
        (*matrix).matrix[0 as usize] *= scaleX;
        (*matrix).matrix[1 as usize] *= scaleY;
        (*matrix).matrix[2 as usize] *= scaleX;
        (*matrix).matrix[3 as usize] *= scaleY;
        (*matrix).matrix[4 as usize] *= scaleX;
        (*matrix).matrix[5 as usize] *= scaleY;
    } else if order == MatrixOrderPrepend {
        (*matrix).matrix[0 as usize] *= scaleX;
        (*matrix).matrix[1 as usize] *= scaleX;
        (*matrix).matrix[2 as usize] *= scaleY;
        (*matrix).matrix[3 as usize] *= scaleY;
    } else {
        return InvalidParameter;
    }

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetMatrixElements(
    matrix: *mut GpMatrix,
    m11: REAL,
    m12: REAL,
    m21: REAL,
    m22: REAL,
    dx: REAL,
    dy: REAL,
) -> GpStatus {
    WINE_TRACE!("(%s, %.2f, %.2f, %.2f, %.2f, %.2f, %.2f)\n", debugstr_matrix(matrix), m11 as f64, m12 as f64, m21 as f64, m22 as f64, dx as f64, dy as f64);
    if matrix.is_null() {
        return InvalidParameter;
    }
    (*matrix).matrix[0 as usize] = m11;
    (*matrix).matrix[1 as usize] = m12;
    (*matrix).matrix[2 as usize] = m21;
    (*matrix).matrix[3 as usize] = m22;
    (*matrix).matrix[4 as usize] = dx;
    (*matrix).matrix[5 as usize] = dy;
    return Ok_0;
}
#[no_mangle]
pub unsafe extern "system" fn GdipShearMatrix(matrix: *mut GpMatrix, shearX: REAL, shearY: REAL, order: GpMatrixOrder) -> GpStatus {
    let mut shear: [REAL; 6] = [0.0; 6];

    if matrix.is_null() {
        return 2; // InvalidParameter
    }

    /* prepare transformation matrix */
    shear[0] = 1.0;
    shear[1] = shearY;
    shear[2] = shearX;
    shear[3] = 1.0;
    shear[4] = 0.0;
    shear[5] = 0.0;

    if order as u32 == 1 { // MatrixOrderAppend
        matrix_multiply(
            core::ptr::addr_of_mut!((*matrix).matrix) as *mut REAL,
            core::ptr::addr_of_mut!(shear) as *mut REAL,
            core::ptr::addr_of_mut!((*matrix).matrix) as *mut REAL,
        );
    } else if order as u32 == 0 { // MatrixOrderPrepend
        matrix_multiply(
            core::ptr::addr_of_mut!(shear) as *mut REAL,
            core::ptr::addr_of_mut!((*matrix).matrix) as *mut REAL,
            core::ptr::addr_of_mut!((*matrix).matrix) as *mut REAL,
        );
    } else {
        return 2; // InvalidParameter
    }

    return 0; // Ok_0
}

#[no_mangle]
pub unsafe extern "system" fn GdipTransformMatrixPoints(
    matrix: *mut GpMatrix,
    pts: *mut GpPointF,
    count: INT,
) -> GpStatus {
    let mut x: REAL;
    let mut y: REAL;
    let mut i: INT;

    TRACE!("(%s, %p, %d)\n", debugstr_matrix(matrix), pts, count);

    if matrix.is_null() || pts.is_null() || count <= 0 {
        return InvalidParameter;
    }

    i = 0;
    while i < count {
        x = (*pts.offset(i as isize)).X;
        y = (*pts.offset(i as isize)).Y;

        (*pts.offset(i as isize)).X = x * (*matrix).matrix[0 as usize]
            + y * (*matrix).matrix[2 as usize]
            + (*matrix).matrix[4 as usize];
        (*pts.offset(i as isize)).Y = x * (*matrix).matrix[1 as usize]
            + y * (*matrix).matrix[3 as usize]
            + (*matrix).matrix[5 as usize];
        i += 1;
    }

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipTransformMatrixPointsI(matrix: *mut GpMatrix, pts: *mut GpPoint, count: INT) -> GpStatus {
    let mut ptsF: *mut GpPointF = core::ptr::null_mut();
    let mut ret: GpStatus = Ok_0;
    let mut i: INT = 0;

    if count <= 0 {
        return InvalidParameter;
    }

    ptsF = malloc(core::mem::size_of::<GpPointF>().wrapping_mul(count as usize)) as *mut GpPointF;
    if ptsF.is_null() {
        return OutOfMemory;
    }

    i = 0;
    while i < count {
        (*ptsF.offset(i as isize)).X = (*pts.offset(i as isize)).X as REAL;
        (*ptsF.offset(i as isize)).Y = (*pts.offset(i as isize)).Y as REAL;
        i += 1;
    }

    ret = GdipTransformMatrixPoints(matrix, ptsF, count);

    if ret == Ok_0 {
        i = 0;
        while i < count {
            (*pts.offset(i as isize)).X = gdip_round((*ptsF.offset(i as isize)).X);
            (*pts.offset(i as isize)).Y = gdip_round((*ptsF.offset(i as isize)).Y);
            i += 1;
        }
    }
    free(ptsF as *mut core::ffi::c_void);

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn GdipTranslateMatrix(
    matrix: *mut GpMatrix,
    offsetX: REAL,
    offsetY: REAL,
    order: GpMatrixOrder,
) -> GpStatus {
    TRACE!(
        "(%s, %.2f, %.2f, %d)\n",
        debugstr_matrix(matrix),
        offsetX as f64,
        offsetY as f64,
        order as u32
    );
    if matrix.is_null() {
        return InvalidParameter;
    }
    if order as u32 == MatrixOrderAppend as i32 as u32 {
        (*matrix).matrix[4 as usize] += offsetX;
        (*matrix).matrix[5 as usize] += offsetY;
    } else if order as u32 == MatrixOrderPrepend as i32 as u32 {
        (*matrix).matrix[4 as usize] = offsetX
            * (*matrix).matrix[0 as usize]
            + offsetY * (*matrix).matrix[2 as usize]
            + (*matrix).matrix[4 as usize];
        (*matrix).matrix[5 as usize] = offsetX
            * (*matrix).matrix[1 as usize]
            + offsetY * (*matrix).matrix[3 as usize]
            + (*matrix).matrix[5 as usize];
    } else {
        return InvalidParameter;
    }
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipVectorTransformMatrixPoints(
    mut matrix: *mut GpMatrix,
    mut pts: *mut GpPointF,
    mut count: INT,
) -> GpStatus {
    let mut x: REAL = 0.;
    let mut y: REAL = 0.;
    let mut i: INT = 0;
    WINE_TRACE!("(%s, %p, %d)\n", debugstr_matrix(matrix), pts, count);
    if matrix.is_null() || pts.is_null() || count <= 0 {
        return InvalidParameter;
    }
    i = 0 as INT;
    while i < count {
        x = (*pts.offset(i as isize)).X;
        y = (*pts.offset(i as isize)).Y;
        (*pts.offset(i as isize)).X = x * (*matrix).matrix[0 as usize]
            + y * (*matrix).matrix[2 as usize];
        (*pts.offset(i as isize)).Y = x * (*matrix).matrix[1 as usize]
            + y * (*matrix).matrix[3 as usize];
        i += 1;
    }
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipVectorTransformMatrixPointsI(matrix: *mut GpMatrix, pts: *mut GpPoint, count: INT) -> GpStatus {
    let mut ptsF: *mut GpPointF;
    let mut ret: GpStatus;
    let mut i: INT;

    if count <= 0 {
        return InvalidParameter;
    }

    ptsF = malloc((core::mem::size_of::<GpPointF>() as usize).wrapping_mul(count as usize)) as *mut GpPointF;
    if ptsF.is_null() {
        return OutOfMemory;
    }

    i = 0;
    while i < count {
        (*ptsF.offset(i as isize)).X = (*pts.offset(i as isize)).X as REAL;
        (*ptsF.offset(i as isize)).Y = (*pts.offset(i as isize)).Y as REAL;
        i += 1;
    }

    ret = GdipVectorTransformMatrixPoints(matrix, ptsF, count);
    /* store back */
    if ret == Ok_0 {
        i = 0;
        while i < count {
            (*pts.offset(i as isize)).X = gdip_round((*ptsF.offset(i as isize)).X);
            (*pts.offset(i as isize)).Y = gdip_round((*ptsF.offset(i as isize)).Y);
            i += 1;
        }
    }
    free(ptsF as *mut core::ffi::c_void);

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn GdipIsMatrixEqual(matrix: *const GpMatrix, matrix2: *const GpMatrix, result: *mut BOOL) -> GpStatus {
    if matrix.is_null() || matrix2.is_null() || result.is_null() {
        return InvalidParameter;
    }
    /* based on single array member of GpMatrix */
    *result = (memcmp(
        core::ptr::addr_of!((*matrix).matrix) as *const REAL as *const core::ffi::c_void,
        core::ptr::addr_of!((*matrix2).matrix) as *const REAL as *const core::ffi::c_void,
        core::mem::size_of::<GpMatrix>() as usize,
    ) == 0) as BOOL;

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipIsMatrixIdentity(
    matrix: *const GpMatrix,
    result: *mut BOOL,
) -> GpStatus {
    static identity: GpMatrix = GpMatrix {
        matrix: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0],
    };

    TRACE!("(%s, %p)\n", debugstr_matrix(matrix), result);

    if matrix.is_null() || result.is_null() {
        return InvalidParameter;
    }

    return GdipIsMatrixEqual(matrix, core::ptr::addr_of!(identity), result);
}
