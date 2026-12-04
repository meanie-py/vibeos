use win32k_sys::win32k::*;
use ntkrnl_sys::ddk::{ExAllocatePoolWithTag, ExFreePoolWithTag};

// ---- file-scope preamble (translated) ----
pub const BEZIERSHIFTBITS: i32 = 4;

pub const BEZIERPIXEL: i32 = 1 << BEZIERSHIFTBITS;

pub const BEZIERMAXDEPTH: i32 = 8;

pub const BEZIER_INITBUFSIZE: i32 = 150;

/// `TAG_BEZIER` ('RZEB', win32ss/user/ntuser/tags.h). The one spelling for every buffer
/// GDI_Bezier hands out, because its callers free it with this tag. The first translation
/// invented three different values: 0x42455A49, 0x72657a42 and this one.
pub const TAG_BEZIER: u32 = u32::from_le_bytes(*b"BEZR");

unsafe fn BezierCheck(level: i32, Points: *mut POINT) -> BOOL {
    let mut dx: INT;
    let mut dy: INT;
    dx = (*Points.offset(3)).x - (*Points.offset(0)).x;
    dy = (*Points.offset(3)).y - (*Points.offset(0)).y;
    if dy.abs() <= dx.abs() {
        if (*Points.offset(1)).x < (*Points.offset(0)).x {
            if (*Points.offset(1)).x < (*Points.offset(3)).x {
                return 0;
            }
        } else {
            if (*Points.offset(1)).x > (*Points.offset(3)).x {
                return 0;
            }
        }
        if (*Points.offset(2)).x < (*Points.offset(0)).x {
            if (*Points.offset(2)).x < (*Points.offset(3)).x {
                return 0;
            }
        } else {
            if (*Points.offset(2)).x > (*Points.offset(3)).x {
                return 0;
            }
        }
        dx = ((dx) + (1 << (4 - 1))) >> 4;
        if dx == 0 {
            return 1;
        }
        if ((*Points.offset(1)).y - (*Points.offset(0)).y - (dy / dx) * ((((*Points.offset(1)).x - (*Points.offset(0)).x) + (1 << (4 - 1))) >> 4)).abs() > (1 << 4) ||
           ((*Points.offset(2)).y - (*Points.offset(0)).y - (dy / dx) * ((((*Points.offset(2)).x - (*Points.offset(0)).x) + (1 << (4 - 1))) >> 4)).abs() > (1 << 4) {
            return 0;
        } else {
            return 1;
        }
    } else {
        if (*Points.offset(1)).y < (*Points.offset(0)).y {
            if (*Points.offset(1)).y < (*Points.offset(3)).y {
                return 0;
            }
        } else {
            if (*Points.offset(1)).y > (*Points.offset(3)).y {
                return 0;
            }
        }
        if (*Points.offset(2)).y < (*Points.offset(0)).y {
            if (*Points.offset(2)).y < (*Points.offset(3)).y {
                return 0;
            }
        } else {
            if (*Points.offset(2)).y > (*Points.offset(3)).y {
                return 0;
            }
        }
        dy = ((dy) + (1 << (4 - 1))) >> 4;
        if dy == 0 {
            return 1;
        }
        if ((*Points.offset(1)).x - (*Points.offset(0)).x - (dx / dy) * ((((*Points.offset(1)).y - (*Points.offset(0)).y) + (1 << (4 - 1))) >> 4)).abs() > (1 << 4) ||
           ((*Points.offset(2)).x - (*Points.offset(0)).x - (dx / dy) * ((((*Points.offset(2)).y - (*Points.offset(0)).y) + (1 << (4 - 1))) >> 4)).abs() > (1 << 4) {
            return 0;
        } else {
            return 1;
        }
    }
}

unsafe fn GDI_InternalBezier(
    Points: *mut POINT,
    PtsOut: *mut *mut POINT,
    dwOut: *mut i32,
    nPtsOut: *mut i32,
    level: i32,
) {
    // An earlier failed grow left no buffer: stop adding points. GDI_Bezier returns NULL.
    if (*PtsOut).is_null() {
        return;
    }
    if *nPtsOut == *dwOut {
        // Grow, keeping the points already produced. Divergence from the C, which
        // allocated a fresh buffer without copying into it or freeing the old one
        // (Wine's original is a HeapReAlloc). So any curve past 150 points came out with
        // its first points garbage, and leaked the old buffer. A level-8 curve can
        // produce 257 points.
        let old = *PtsOut;
        *dwOut *= 2;
        *PtsOut = ExAllocatePoolWithTag(
            PagedPool,
            (*dwOut as usize * core::mem::size_of::<POINT>()) as SIZE_T,
            TAG_BEZIER,
        ) as *mut POINT;
        if !(*PtsOut).is_null() {
            core::ptr::copy_nonoverlapping(old, *PtsOut, *nPtsOut as usize);
        }
        ExFreePoolWithTag(old as *mut core::ffi::c_void, TAG_BEZIER);
        if (*PtsOut).is_null() {
            return;
        }
    }

    // `(*PtsOut)[n]`, an element of the output array. The first translation wrote
    // `(**PtsOut.offset(n))`, which indexes the pointer-to-pointer: point 0 landed by luck,
    // and every later point was written through whatever stack slot followed `out` in
    // GDI_Bezier's frame. That was BUGCHECK 0x1E in gdi32_winetest metafile on amd64.
    let pts = *PtsOut;
    if level == 0 || BezierCheck(level, Points) != 0 {
        if *nPtsOut == 0 {
            (*pts).x = ((*Points.offset(0)).x + (1 << (4 - 1))) >> 4;
            (*pts).y = ((*Points.offset(0)).y + (1 << (4 - 1))) >> 4;
            *nPtsOut = 1;
        }
        (*pts.offset(*nPtsOut as isize)).x = ((*Points.offset(3)).x + (1 << (4 - 1))) >> 4;
        (*pts.offset(*nPtsOut as isize)).y = ((*Points.offset(3)).y + (1 << (4 - 1))) >> 4;
        *nPtsOut += 1;
    } else {
        let mut Points2: [POINT; 4] = core::mem::zeroed();
        Points2[3] = *Points.offset(3);
        Points2[2].x = ((*Points.offset(2)).x + (*Points.offset(3)).x + 1) / 2;
        Points2[2].y = ((*Points.offset(2)).y + (*Points.offset(3)).y + 1) / 2;
        Points2[0].x = ((*Points.offset(1)).x + (*Points.offset(2)).x + 1) / 2;
        Points2[0].y = ((*Points.offset(1)).y + (*Points.offset(2)).y + 1) / 2;
        Points2[1].x = (Points2[0].x + Points2[2].x + 1) / 2;
        Points2[1].y = (Points2[0].y + Points2[2].y + 1) / 2;

        (*Points.offset(1)).x = ((*Points.offset(0)).x + (*Points.offset(1)).x + 1) / 2;
        (*Points.offset(1)).y = ((*Points.offset(0)).y + (*Points.offset(1)).y + 1) / 2;
        (*Points.offset(2)).x = ((*Points.offset(1)).x + Points2[0].x + 1) / 2;
        (*Points.offset(2)).y = ((*Points.offset(1)).y + Points2[0].y + 1) / 2;
        (*Points.offset(3)).x = ((*Points.offset(2)).x + Points2[1].x + 1) / 2;
        (*Points.offset(3)).y = ((*Points.offset(2)).y + Points2[1].y + 1) / 2;

        Points2[0] = *Points.offset(3);

        GDI_InternalBezier(Points, PtsOut, dwOut, nPtsOut, level - 1);
        GDI_InternalBezier(Points2.as_mut_ptr(), PtsOut, dwOut, nPtsOut, level - 1);
    }
}

#[no_mangle]
pub unsafe extern "C" fn GDI_Bezier(Points: *const POINT, count: i32, nPtsOut: *mut i32) -> *mut POINT {
    let mut out: *mut POINT;
    let mut Bezier: i32;
    let mut dwOut: i32 = 150;
    let mut i: i32;

    if count == 1 || (count - 1) % 3 != 0 {
        *nPtsOut = 0;
        return core::ptr::null_mut();
    }
    *nPtsOut = 0;

    out = ExAllocatePoolWithTag(PagedPool, (dwOut as usize * core::mem::size_of::<POINT>()) as SIZE_T, TAG_BEZIER) as *mut POINT;
    if out.is_null() {
        return core::ptr::null_mut();
    }

    Bezier = 0;
    while Bezier < (count - 1) / 3 {
        let mut ptBuf: [POINT; 4] = core::mem::zeroed();
        core::ptr::copy_nonoverlapping(
            Points.offset((Bezier * 3) as isize),
            ptBuf.as_mut_ptr(),
            4,
        );
        i = 0;
        while i < 4 {
            ptBuf[i as usize].x = ptBuf[i as usize].x << 4;
            ptBuf[i as usize].y = ptBuf[i as usize].y << 4;
            i += 1;
        }
        GDI_InternalBezier(ptBuf.as_mut_ptr(), &mut out, &mut dwOut, nPtsOut, 8);
        Bezier += 1;
    }
    out
}


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * COPYRIGHT: GNU LGPL
//  * PURPOSE:   Bezier functions
//  */
//
// #include <win32k.h>
//
// #define NDEBUG
// #include <debug.h>
//
// /* Based on Wine Staging 1.7.37 - dlls/gdi32/painting.c */
//
// /******************************************************************
//  *
//  *   *Very* simple bezier drawing code,
//  *
//  *   It uses a recursive algorithm to divide the curve in a series
//  *   of straight line segments. Not ideal but sufficient for me.
//  *   If you are in need for something better look for some incremental
//  *   algorithm.
//  *
//  *   7 July 1998 Rein Klazes
//  */
//
//  /*
//   * some macro definitions for bezier drawing
//   *
//   * to avoid truncation errors the coordinates are
//   * shifted upwards. When used in drawing they are
//   * shifted down again, including correct rounding
//   * and avoiding floating point arithmetic
//   * 4 bits should allow 27 bits coordinates which I saw
//   * somewhere in the win32 doc's
//   *
//   */
//
// #define BEZIERSHIFTBITS 4
// #define BEZIERSHIFTUP(x)    ((x)<<BEZIERSHIFTBITS)
// #define BEZIERPIXEL        BEZIERSHIFTUP(1)
// #define BEZIERSHIFTDOWN(x)  (((x)+(1<<(BEZIERSHIFTBITS-1)))>>BEZIERSHIFTBITS)
// /* maximum depth of recursion */
// #define BEZIERMAXDEPTH  8
//
// /* size of array to store points on */
// /* enough for one curve */
// #define BEZIER_INITBUFSIZE    (150)
//
// /* calculate Bezier average, in this case the middle
//  * correctly rounded...
//  * */
//
// #define BEZIERMIDDLE(Mid, P1, P2) \
//     (Mid).x=((P1).x+(P2).x + 1)/2;\
//     (Mid).y=((P1).y+(P2).y + 1)/2;
//
// /**********************************************************
// * BezierCheck helper function to check
// * that recursion can be terminated
// *       Points[0] and Points[3] are begin and endpoint
// *       Points[1] and Points[2] are control points
// *       level is the recursion depth
// *       returns true if the recursion can be terminated
// */
// static BOOL BezierCheck( int level, POINT *Points)
// {
//     INT dx, dy;
//     dx=Points[3].x-Points[0].x;
//     dy=Points[3].y-Points[0].y;
//     if(abs(dy)<=abs(dx)){/* shallow line */
//         /* check that control points are between begin and end */
//         if(Points[1].x < Points[0].x){
//             if(Points[1].x < Points[3].x)
//                 return FALSE;
//         }else
//             if(Points[1].x > Points[3].x)
//                 return FALSE;
//         if(Points[2].x < Points[0].x){
//             if(Points[2].x < Points[3].x)
//                 return FALSE;
//         }else
//             if(Points[2].x > Points[3].x)
//                 return FALSE;
//         dx=BEZIERSHIFTDOWN(dx);
//         if(!dx) return TRUE;
//         if(abs(Points[1].y-Points[0].y-(dy/dx)*
//                 BEZIERSHIFTDOWN(Points[1].x-Points[0].x)) > BEZIERPIXEL ||
//            abs(Points[2].y-Points[0].y-(dy/dx)*
//                    BEZIERSHIFTDOWN(Points[2].x-Points[0].x)) > BEZIERPIXEL )
//             return FALSE;
//         else
//             return TRUE;
//     }else{ /* steep line */
//         /* check that control points are between begin and end */
//         if(Points[1].y < Points[0].y){
//             if(Points[1].y < Points[3].y)
//                 return FALSE;
//         }else
//             if(Points[1].y > Points[3].y)
//                 return FALSE;
//         if(Points[2].y < Points[0].y){
//             if(Points[2].y < Points[3].y)
//                 return FALSE;
//         }else
//             if(Points[2].y > Points[3].y)
//                 return FALSE;
//         dy=BEZIERSHIFTDOWN(dy);
//         if(!dy) return TRUE;
//         if(abs(Points[1].x-Points[0].x-(dx/dy)*
//                 BEZIERSHIFTDOWN(Points[1].y-Points[0].y)) > BEZIERPIXEL ||
//            abs(Points[2].x-Points[0].x-(dx/dy)*
//                    BEZIERSHIFTDOWN(Points[2].y-Points[0].y)) > BEZIERPIXEL )
//             return FALSE;
//         else
//             return TRUE;
//     }
// }
//
// /* Helper for GDI_Bezier.
//  * Just handles one Bezier, so Points should point to four POINTs
//  */
// static void GDI_InternalBezier( POINT *Points, POINT **PtsOut, INT *dwOut,
// 				INT *nPtsOut, INT level )
// {
//     if(*nPtsOut == *dwOut) {
//         *dwOut *= 2;
//         *PtsOut = ExAllocatePoolWithTag(PagedPool, *dwOut * sizeof(POINT), TAG_BEZIER);
//         if (*PtsOut == NULL)
//         {
//             /// \todo FIXME!
//             NT_ASSERT(FALSE);
//             return;
//         }
//     }
//
//     if(!level || BezierCheck(level, Points)) {
//         if(*nPtsOut == 0) {
//             (*PtsOut)[0].x = BEZIERSHIFTDOWN(Points[0].x);
//             (*PtsOut)[0].y = BEZIERSHIFTDOWN(Points[0].y);
//             *nPtsOut = 1;
//         }
// 	(*PtsOut)[*nPtsOut].x = BEZIERSHIFTDOWN(Points[3].x);
//         (*PtsOut)[*nPtsOut].y = BEZIERSHIFTDOWN(Points[3].y);
//         (*nPtsOut) ++;
//     } else {
//         POINT Points2[4]; /* for the second recursive call */
//         Points2[3]=Points[3];
//         BEZIERMIDDLE(Points2[2], Points[2], Points[3]);
//         BEZIERMIDDLE(Points2[0], Points[1], Points[2]);
//         BEZIERMIDDLE(Points2[1],Points2[0],Points2[2]);
//
//         BEZIERMIDDLE(Points[1], Points[0],  Points[1]);
//         BEZIERMIDDLE(Points[2], Points[1], Points2[0]);
//         BEZIERMIDDLE(Points[3], Points[2], Points2[1]);
//
//         Points2[0]=Points[3];
//
//         /* do the two halves */
//         GDI_InternalBezier(Points, PtsOut, dwOut, nPtsOut, level-1);
//         GDI_InternalBezier(Points2, PtsOut, dwOut, nPtsOut, level-1);
//     }
// }
//
//
//
// /***********************************************************************
//  *           GDI_Bezier   [INTERNAL]
//  *   Calculate line segments that approximate -what microsoft calls- a bezier
//  *   curve.
//  *   The routine recursively divides the curve in two parts until a straight
//  *   line can be drawn
//  *
//  *  PARAMS
//  *
//  *  Points  [I] Ptr to count POINTs which are the end and control points
//  *              of the set of Bezier curves to flatten.
//  *  count   [I] Number of Points.  Must be 3n+1.
//  *  nPtsOut [O] Will contain no of points that have been produced (i.e. no. of
//  *              lines+1).
//  *
//  *  RETURNS
//  *
//  *  Ptr to an array of POINTs that contain the lines that approximate the
//  *  Beziers.  The array is allocated on the process heap and it is the caller's
//  *  responsibility to HeapFree it. [this is not a particularly nice interface
//  *  but since we can't know in advance how many points we will generate, the
//  *  alternative would be to call the function twice, once to determine the size
//  *  and a second time to do the work - I decided this was too much of a pain].
//  */
// POINT *GDI_Bezier( const POINT *Points, INT count, INT *nPtsOut )
// {
//     POINT *out;
//     INT Bezier, dwOut = BEZIER_INITBUFSIZE, i;
//
//     if (count == 1 || (count - 1) % 3 != 0) {
//         DPRINT1("Invalid no. of points %d\n", count);
// 	return NULL;
//     }
//     *nPtsOut = 0;
//
//     out = ExAllocatePoolWithTag(PagedPool, dwOut * sizeof(POINT), TAG_BEZIER);
//     if (!out) return NULL;
//
//     for(Bezier = 0; Bezier < (count-1)/3; Bezier++) {
// 	POINT ptBuf[4];
// 	memcpy(ptBuf, Points + Bezier * 3, sizeof(POINT) * 4);
// 	for(i = 0; i < 4; i++) {
// 	    ptBuf[i].x = BEZIERSHIFTUP(ptBuf[i].x);
// 	    ptBuf[i].y = BEZIERSHIFTUP(ptBuf[i].y);
// 	}
//         GDI_InternalBezier( ptBuf, &out, &dwOut, nPtsOut, BEZIERMAXDEPTH );
//     }
//     DPRINT("Produced %d points\n", *nPtsOut);
//     return out;
// }
// /* EOF */
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
