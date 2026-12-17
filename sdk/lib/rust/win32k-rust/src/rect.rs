#![deny(unsafe_op_in_unsafe_fn)]

use win32k_sys::win32k::{BOOL, LONG, RECT, RECTL};

fn empty(r: RECTL) -> bool {
    r.left >= r.right || r.top >= r.bottom
}

fn union(a: RECTL, b: RECTL) -> Option<RECTL> {
    match (empty(a), empty(b)) {
        (true, true) => None,
        (false, true) => Some(a),
        (true, false) => Some(b),
        (false, false) => Some(RECTL {
            left: a.left.min(b.left),
            top: a.top.min(b.top),
            right: a.right.max(b.right),
            bottom: a.bottom.max(b.bottom),
        }),
    }
}

fn intersection(a: RECTL, b: RECTL) -> Option<RECTL> {
    let r = RECTL {
        left: a.left.max(b.left),
        top: a.top.max(b.top),
        right: a.right.min(b.right),
        bottom: a.bottom.min(b.bottom),
    };
    (!empty(r)).then_some(r)
}

fn ordered(mut r: RECTL) -> RECTL {
    if r.left > r.right {
        core::mem::swap(&mut r.left, &mut r.right);
    }
    if r.top > r.bottom {
        core::mem::swap(&mut r.top, &mut r.bottom);
    }
    r
}

fn inflated(r: RECTL, dx: i32, dy: i32) -> RECTL {
    RECTL {
        left: r.left.wrapping_sub(dx),
        top: r.top.wrapping_sub(dy),
        right: r.right.wrapping_add(dx),
        bottom: r.bottom.wrapping_add(dy),
    }
}

// Keep the 32-bit BOOL even on i386. Returning a byte leaves stale high bits.
// SAFETY: The ABI callers supply aligned, readable inputs and writable output.
// Copy both before writing: dst may alias either input or be uninitialized.
#[inline]
unsafe fn combine(
    dst: *mut RECTL,
    a: *const RECTL,
    b: *const RECTL,
    op: fn(RECTL, RECTL) -> Option<RECTL>,
) -> BOOL {
    let result = op(unsafe { *a }, unsafe { *b });
    let value = result.unwrap_or(RECTL {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    });
    unsafe { *dst = value };
    result.is_some() as BOOL
}

/// # Safety
/// Both inputs must be readable and dst writable as aligned RECTLs. Aliasing is allowed.
#[cfg(target_arch = "x86")]
#[no_mangle]
pub unsafe extern "fastcall" fn RECTL_bUnionRect(
    dst: *mut RECTL,
    a: *const RECTL,
    b: *const RECTL,
) -> BOOL {
    unsafe { combine(dst, a, b, union) }
}

/// # Safety
/// Same pointer contract as RECTL_bUnionRect.
#[cfg(target_arch = "x86")]
#[no_mangle]
unsafe extern "fastcall" fn RECTL_bIntersectRect(
    dst: *mut RECTL,
    a: *const RECTL,
    b: *const RECTL,
) -> BOOL {
    unsafe { combine(dst, a, b, intersection) }
}

/// # Safety
/// r must be aligned and valid for reading and writing one RECTL.
#[cfg(target_arch = "x86")]
#[no_mangle]
pub unsafe extern "fastcall" fn RECTL_vMakeWellOrdered(r: *mut RECTL) {
    unsafe { *r = ordered(*r) }
}

/// # Safety
/// r must be aligned and valid for reading and writing one RECTL.
#[cfg(target_arch = "x86")]
#[no_mangle]
pub unsafe extern "fastcall" fn RECTL_vInflateRect(r: *mut RECTL, dx: i32, dy: i32) {
    unsafe { *r = inflated(*r, dx, dy) }
}

/// # Safety
/// Both inputs must be readable and dst writable as aligned RECTLs. Aliasing is allowed.
#[cfg(not(target_arch = "x86"))]
#[no_mangle]
pub unsafe extern "C" fn RECTL_bUnionRect(
    dst: *mut RECTL,
    a: *const RECTL,
    b: *const RECTL,
) -> BOOL {
    unsafe { combine(dst, a, b, union) }
}

/// # Safety
/// Same pointer contract as RECTL_bUnionRect.
#[cfg(not(target_arch = "x86"))]
#[no_mangle]
unsafe extern "C" fn RECTL_bIntersectRect(
    dst: *mut RECTL,
    a: *const RECTL,
    b: *const RECTL,
) -> BOOL {
    unsafe { combine(dst, a, b, intersection) }
}

/// # Safety
/// r must be aligned and valid for reading and writing one RECTL.
#[cfg(not(target_arch = "x86"))]
#[no_mangle]
pub unsafe extern "C" fn RECTL_vMakeWellOrdered(r: *mut RECTL) {
    unsafe { *r = ordered(*r) }
}

/// # Safety
/// r must be aligned and valid for reading and writing one RECTL.
#[cfg(not(target_arch = "x86"))]
#[no_mangle]
pub unsafe extern "C" fn RECTL_vInflateRect(r: *mut RECTL, dx: i32, dy: i32) {
    unsafe { *r = inflated(*r, dx, dy) }
}
// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * PROJECT:         ReactOS win32 kernel mode subsystem
//  * LICENSE:         GPL - See COPYING in the top level directory
//  * FILE:            win32ss/gdi/ntgdi/rect.c
//  * PURPOSE:         Rect functions
//  * PROGRAMMER:      Timo Kreuzer
//  */
//
// #include <win32k.h>
//
// #define NDEBUG
// #include <debug.h>
//
// /* FUNCTIONS *****************************************************************/
//
// BOOL
// FASTCALL
// RECTL_bUnionRect(
//     _Out_ RECTL *prclDst,
//     _In_ const RECTL *prcl1,
//     _In_ const RECTL *prcl2)
// {
//     if (RECTL_bIsEmptyRect(prcl1))
//     {
//         if (RECTL_bIsEmptyRect(prcl2))
// 	    {
// 	        RECTL_vSetEmptyRect(prclDst);
// 	        return FALSE;
// 	    }
//         else
// 	    {
// 	        *prclDst = *prcl2;
// 	    }
//     }
//     else
//     {
//         if (RECTL_bIsEmptyRect(prcl2))
// 	    {
// 	        *prclDst = *prcl1;
// 	    }
//         else
// 	    {
// 	        prclDst->left = min(prcl1->left, prcl2->left);
// 	        prclDst->top = min(prcl1->top, prcl2->top);
// 	        prclDst->right = max(prcl1->right, prcl2->right);
// 	        prclDst->bottom = max(prcl1->bottom, prcl2->bottom);
// 	    }
//     }
//
//     return TRUE;
// }
//
// BOOL
// FASTCALL
// RECTL_bIntersectRect(
//     _Out_ RECTL* prclDst,
//     _In_ const RECTL* prcl1,
//     _In_ const RECTL* prcl2)
// {
//     prclDst->left  = max(prcl1->left, prcl2->left);
//     prclDst->right = min(prcl1->right, prcl2->right);
//
//     if (prclDst->left < prclDst->right)
//     {
//         prclDst->top    = max(prcl1->top, prcl2->top);
//         prclDst->bottom = min(prcl1->bottom, prcl2->bottom);
//
//         if (prclDst->top < prclDst->bottom)
//         {
//             return TRUE;
//         }
//     }
//
//     RECTL_vSetEmptyRect(prclDst);
//
//     return FALSE;
// }
//
// VOID
// FASTCALL
// RECTL_vMakeWellOrdered(
//     _Inout_ RECTL *prcl)
// {
//     LONG lTmp;
//     if (prcl->left > prcl->right)
//     {
//         lTmp = prcl->left;
//         prcl->left = prcl->right;
//         prcl->right = lTmp;
//     }
//     if (prcl->top > prcl->bottom)
//     {
//         lTmp = prcl->top;
//         prcl->top = prcl->bottom;
//         prcl->bottom = lTmp;
//     }
// }
//
// VOID
// FASTCALL
// RECTL_vInflateRect(
//     _Inout_ RECTL *rect,
//     _In_ INT dx,
//     _In_ INT dy)
// {
//     rect->left -= dx;
//     rect->top -= dy;
//     rect->right += dx;
//     rect->bottom += dy;
// }
//
// /* EOF */
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================

// ---- rect.h FORCEINLINE helpers shared by the crate ----
// RECT and RECTL are layout-identical ({left,top,right,bottom: LONG}) but distinct nominal
// types in bindgen (tagRECT vs _RECTL). The C passes either to the rect.h inlines, so they
// take any `RectLike`. One copy here; ten files used to carry their own.
pub(crate) trait RectLike {
    unsafe fn rl(p: *const Self) -> LONG;
    unsafe fn rt(p: *const Self) -> LONG;
    unsafe fn rr(p: *const Self) -> LONG;
    unsafe fn rb(p: *const Self) -> LONG;
    unsafe fn set(p: *mut Self, l: LONG, t: LONG, r: LONG, b: LONG);
}
macro_rules! impl_rectlike {
    ($t:ty) => {
        impl RectLike for $t {
            #[inline(always)] unsafe fn rl(p: *const Self) -> LONG { unsafe { (*p).left } }
            #[inline(always)] unsafe fn rt(p: *const Self) -> LONG { unsafe { (*p).top } }
            #[inline(always)] unsafe fn rr(p: *const Self) -> LONG { unsafe { (*p).right } }
            #[inline(always)] unsafe fn rb(p: *const Self) -> LONG { unsafe { (*p).bottom } }
            #[inline(always)] unsafe fn set(p: *mut Self, l: LONG, t: LONG, r: LONG, b: LONG) {
                unsafe { (*p).left = l; (*p).top = t; (*p).right = r; (*p).bottom = b; }
            }
        }
    };
}
impl_rectlike!(RECTL);
impl_rectlike!(RECT);

/// rect.h `RECTL_vSetRect` (FORCEINLINE).
#[inline(always)]
pub(crate) unsafe fn RECTL_vSetRect<R: RectLike>(prcl: *mut R, left: LONG, top: LONG, right: LONG, bottom: LONG) {
    unsafe { R::set(prcl, left, top, right, bottom) }
}
