use crate::gdiplus::graphicspath::GdipResetPath;
use crate::gdiplus::gdiplus::lengthen_path;
use crate::prelude::*;
use core::ffi::c_void;

#[no_mangle]
pub unsafe extern "system" fn GdipCreatePathIter(
    iterator: *mut *mut GpPathIterator,
    path: *mut GpPath,
) -> GpStatus {
    let mut size: INT = 0;

    TRACE!("(%p, %p)\n", iterator, path);

    if iterator.is_null() {
        return InvalidParameter;
    }

    *iterator = calloc(
        1 as size_t,
        ::core::mem::size_of::<GpPathIterator>() as size_t,
    ) as *mut GpPathIterator;
    if (*iterator).is_null() {
        return OutOfMemory;
    }

    if !path.is_null() {
        size = (*path).pathdata.Count;

        (**iterator).pathdata.Types =
            malloc(size as size_t) as *mut BYTE;
        (**iterator).pathdata.Points =
            malloc((size as size_t).wrapping_mul(::core::mem::size_of::<PointF>() as size_t))
                as *mut PointF;

        memcpy(
            (**iterator).pathdata.Types as *mut ::core::ffi::c_void,
            (*path).pathdata.Types as *const ::core::ffi::c_void,
            size as size_t,
        );
        memcpy(
            (**iterator).pathdata.Points as *mut ::core::ffi::c_void,
            (*path).pathdata.Points as *const ::core::ffi::c_void,
            (size as size_t).wrapping_mul(::core::mem::size_of::<PointF>() as size_t),
        );
        (**iterator).pathdata.Count = size;
    } else {
        (**iterator).pathdata.Types = ::core::ptr::null_mut::<BYTE>();
        (**iterator).pathdata.Points = ::core::ptr::null_mut::<PointF>();
        (**iterator).pathdata.Count = 0 as INT;
    }

    (**iterator).subpath_pos = 0 as INT;
    (**iterator).marker_pos = 0 as INT;
    (**iterator).pathtype_pos = 0 as INT;

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipDeletePathIter(iter: *mut GpPathIterator) -> GpStatus {
    WINE_TRACE!("(%p)\n", iter);

    if iter.is_null() {
        return InvalidParameter;
    }

    free((*iter).pathdata.Types as *mut core::ffi::c_void);
    free((*iter).pathdata.Points as *mut core::ffi::c_void);
    free(iter as *mut core::ffi::c_void);

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipPathIterCopyData(
    mut iterator: *mut GpPathIterator,
    mut resultCount: *mut INT,
    mut points: *mut GpPointF,
    mut types: *mut BYTE,
    mut startIndex: INT,
    mut endIndex: INT,
) -> GpStatus {
    TRACE!(
        "(%p, %p, %p, %p, %d, %d)\n",
        iterator,
        resultCount,
        points,
        types,
        startIndex,
        endIndex
    );

    if iterator.is_null() || types.is_null() || points.is_null() {
        return InvalidParameter;
    }

    if endIndex > (*iterator).pathdata.Count as INT - 1
        || startIndex < 0
        || endIndex < startIndex
    {
        *resultCount = 0;
        return Ok_0;
    }

    *resultCount = endIndex - startIndex + 1;

    memcpy(
        types as *mut core::ffi::c_void,
        (*iterator).pathdata.Types.offset(startIndex as isize) as *mut BYTE
            as *const core::ffi::c_void,
        *resultCount as usize,
    );
    memcpy(
        points as *mut core::ffi::c_void,
        (*iterator).pathdata.Points.offset(startIndex as isize) as *mut PointF
            as *const core::ffi::c_void,
        (*resultCount as usize).wrapping_mul(core::mem::size_of::<PointF>()),
    );

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipPathIterHasCurve(
    mut iterator: *mut GpPathIterator,
    mut hasCurve: *mut BOOL,
) -> GpStatus {
    let mut i: INT = 0;
    WINE_TRACE!("(%p, %p)\n", iterator, hasCurve);
    if iterator.is_null() {
        return InvalidParameter;
    }
    *hasCurve = FALSE;
    i = 0;
    while i < (*iterator).pathdata.Count {
        if ((*(*iterator).pathdata.Types.offset(i as isize) as ::core::ffi::c_int)
            & (PathPointTypePathTypeMask as ::core::ffi::c_int))
            == (PathPointTypeBezier as ::core::ffi::c_int)
        {
            *hasCurve = TRUE;
            break;
        } else {
            i += 1;
        }
    }
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipPathIterGetSubpathCount(iterator: *mut GpPathIterator, count: *mut INT) -> GpStatus {
    let mut i: INT;

    if iterator.is_null() || count.is_null() {
        return InvalidParameter;
    }

    *count = 0;
    i = 0;
    while i < (*iterator).pathdata.Count {
        if *(*iterator).pathdata.Types.offset(i as isize) as i32 == PathPointTypeStart as i32 {
            *count += 1;
        }
        i += 1;
    }

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipPathIterNextMarker(
    iterator: *mut GpPathIterator,
    resultCount: *mut INT,
    startIndex: *mut INT,
    endIndex: *mut INT,
) -> GpStatus {
    let mut i: INT;

    if iterator.is_null() || startIndex.is_null() || endIndex.is_null() {
        return InvalidParameter;
    }

    *resultCount = 0;

    /* first call could start with second point as all subsequent, cause
       path couldn't contain only one */
    i = ((*iterator).marker_pos as INT + 1) as INT;
    while i < (*iterator).pathdata.Count {
        if (*(*iterator).pathdata.Types.offset(i as isize) as INT & PathPointTypePathMarker as INT) != 0
            || i == (*iterator).pathdata.Count - 1
        {
            *startIndex = (*iterator).marker_pos;
            if (*iterator).marker_pos > 0 {
                *startIndex += 1;
            }
            (*iterator).marker_pos = i;
            *endIndex = (*iterator).marker_pos;
            *resultCount = (*endIndex - *startIndex + 1) as INT;
            break;
        }
        i += 1;
    }

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipPathIterNextMarkerPath(
    mut iterator: *mut GpPathIterator,
    mut result: *mut INT,
    mut path: *mut GpPath,
) -> GpStatus {
    let mut start: INT = 0;
    let mut end: INT = 0;
    WINE_TRACE!("(%p, %p, %p)\n", iterator, result, path);
    if iterator.is_null() || result.is_null() {
        return InvalidParameter;
    }
    GdipPathIterNextMarker(iterator, result, &raw mut start, &raw mut end);
    if *result > 0 && !path.is_null() {
        GdipResetPath(path);
        if lengthen_path(path, *result) == 0 {
            return OutOfMemory;
        }
        memcpy(
            (*path).pathdata.Points as *mut ::core::ffi::c_void,
            (*iterator).pathdata.Points.offset(start as isize) as *mut PointF
                as *const ::core::ffi::c_void,
            (::core::mem::size_of::<GpPointF>() as size_t).wrapping_mul(*result as size_t),
        );
        memcpy(
            (*path).pathdata.Types as *mut ::core::ffi::c_void,
            (*iterator).pathdata.Types.offset(start as isize) as *mut BYTE
                as *const ::core::ffi::c_void,
            (::core::mem::size_of::<BYTE>() as size_t).wrapping_mul(*result as size_t),
        );
        (*path).pathdata.Count = *result;
    }
    return Ok_0;
}
#[no_mangle]
pub unsafe extern "system" fn GdipPathIterNextSubpath(
    mut iterator: *mut GpPathIterator,
    mut resultCount: *mut INT,
    mut startIndex: *mut INT,
    mut endIndex: *mut INT,
    mut isClosed: *mut BOOL,
) -> GpStatus {
    let mut i: INT = 0;
    let mut count: INT = 0;
    WINE_TRACE!("(%p, %p, %p, %p, %p)\n", iterator, resultCount, startIndex, endIndex, isClosed);
    if iterator.is_null()
        || startIndex.is_null()
        || endIndex.is_null()
        || isClosed.is_null()
        || resultCount.is_null()
    {
        return InvalidParameter;
    }
    count = (*iterator).pathdata.Count;
    if count == 0 {
        *resultCount = 0;
        return Ok_0;
    }
    if (*iterator).subpath_pos == count {
        *startIndex = 0;
        *endIndex = 0;
        *resultCount = 0;
        *isClosed = TRUE;
        return Ok_0;
    }
    *startIndex = (*iterator).subpath_pos;
    (*iterator).pathtype_pos = (*iterator).subpath_pos;
    i = ((*iterator).subpath_pos as ::core::ffi::c_int + 1) as INT;
    while i < count
        && !(*(*iterator).pathdata.Types.offset(i as isize) as ::core::ffi::c_int
            == PathPointTypeStart as ::core::ffi::c_int)
    {
        i += 1;
    }
    *endIndex = (i as ::core::ffi::c_int - 1) as INT;
    (*iterator).subpath_pos = i;
    *resultCount = (*endIndex - *startIndex + 1) as INT;
    if *(*iterator).pathdata.Types.offset(*endIndex as isize) as ::core::ffi::c_int
        & PathPointTypeCloseSubpath as ::core::ffi::c_int
        != 0
    {
        *isClosed = TRUE;
    } else {
        *isClosed = FALSE;
    }
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipPathIterRewind(mut iterator: *mut GpPathIterator) -> GpStatus {
    if iterator.is_null() {
        return InvalidParameter;
    }
    (*iterator).subpath_pos = 0;
    (*iterator).marker_pos = 0;
    (*iterator).pathtype_pos = 0;

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipPathIterGetCount(
    iterator: *mut GpPathIterator,
    count: *mut INT,
) -> GpStatus {
    WINE_TRACE!("(%p, %p)\n", iterator, count);
    if iterator.is_null() || count.is_null() {
        return InvalidParameter;
    }
    *count = (*iterator).pathdata.Count;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipPathIterEnumerate(
    iterator: *mut GpPathIterator,
    resultCount: *mut INT,
    points: *mut GpPointF,
    types: *mut BYTE,
    count: INT,
) -> GpStatus {
    if (count < 0) || resultCount.is_null() {
        return InvalidParameter;
    }

    if count == 0 {
        *resultCount = 0 as INT;
        return Ok_0;
    }

    return GdipPathIterCopyData(
        iterator,
        resultCount,
        points,
        types,
        0 as INT,
        count - 1 as INT,
    );
}

#[no_mangle]
pub unsafe extern "system" fn GdipPathIterIsValid(iterator: *mut GpPathIterator, valid: *mut BOOL) -> GpStatus {
    if iterator.is_null() || valid.is_null() {
        return InvalidParameter;
    }

    *valid = TRUE;

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipPathIterNextPathType(
    mut iter: *mut GpPathIterator,
    mut result: *mut INT,
    mut type_0: *mut BYTE,
    mut start: *mut INT,
    mut end: *mut INT,
) -> GpStatus {
    let mut i: INT = 0;
    let mut stopIndex: INT = 0;
    WINE_TRACE!("(%p, %p, %p, %p, %p)\n", iter, result, type_0, start, end);
    if iter.is_null() || result.is_null() || type_0.is_null() || start.is_null() || end.is_null() {
        return InvalidParameter;
    }
    i = (*iter).pathtype_pos;
    stopIndex = (*iter).subpath_pos;
    if i >= stopIndex {
        *result = 0 as INT;
        return Ok_0;
    }
    if *(*iter).pathdata.Types.offset(i as isize) as ::core::ffi::c_int
        & PathPointTypePathTypeMask as ::core::ffi::c_int
        == PathPointTypeStart as ::core::ffi::c_int
    {
        i += 1;
    }
    *start = (i - 1) as INT;
    if i < stopIndex
        && *(*iter).pathdata.Types.offset(i as isize) as ::core::ffi::c_int
            & PathPointTypePathTypeMask as ::core::ffi::c_int
            != PathPointTypeStart as ::core::ffi::c_int
    {
        *type_0 = (*(*iter).pathdata.Types.offset(i as isize) as ::core::ffi::c_int
            & PathPointTypePathTypeMask as ::core::ffi::c_int) as BYTE;
        i += 1;
        while i < stopIndex {
            if *(*iter).pathdata.Types.offset(i as isize) as ::core::ffi::c_int
                & PathPointTypePathTypeMask as ::core::ffi::c_int
                != *type_0 as ::core::ffi::c_int
            {
                break;
            }
            i += 1;
        }
    }
    (*iter).pathtype_pos = i;
    *end = (i - 1) as INT;
    *result = (*end - *start + 1) as INT;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipPathIterNextSubpathPath(
    iter: *mut GpPathIterator,
    result: *mut INT,
    path: *mut GpPath,
    closed: *mut BOOL,
) -> GpStatus {
    let mut start: INT = 0;
    let mut end: INT = 0;
    WINE_TRACE!("(%p, %p, %p, %p)\n", iter, result, path, closed);
    if iter.is_null() || result.is_null() || closed.is_null() {
        return InvalidParameter;
    }
    GdipPathIterNextSubpath(
        iter,
        result,
        core::ptr::addr_of_mut!(start),
        core::ptr::addr_of_mut!(end),
        closed,
    );
    if *result > 0 && !path.is_null() {
        GdipResetPath(path);

        if lengthen_path(path, *result) == 0 {
            return OutOfMemory;
        }
        memcpy(
            (*path).pathdata.Points as *mut ::core::ffi::c_void,
            (*iter).pathdata.Points.offset(start as isize) as *mut PointF
                as *const ::core::ffi::c_void,
            (::core::mem::size_of::<GpPointF>() as size_t).wrapping_mul(*result as size_t),
        );
        memcpy(
            (*path).pathdata.Types as *mut ::core::ffi::c_void,
            (*iter).pathdata.Types.offset(start as isize) as *mut BYTE
                as *const ::core::ffi::c_void,
            (::core::mem::size_of::<BYTE>() as size_t).wrapping_mul(*result as size_t),
        );
        (*path).pathdata.Count = *result;
    }

    return Ok_0;
}
