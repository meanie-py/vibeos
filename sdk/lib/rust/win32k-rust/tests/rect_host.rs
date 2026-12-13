//! rustc --edition 2021 --test sdk/lib/rust/win32k-rust/tests/rect_host.rs -o /tmp/rect-test
//! Windows LONG is 32-bit even where the host's c_long is 64-bit.
#![cfg(target_arch = "x86_64")]
extern crate self as win32k_sys;
pub mod win32k {
    pub type BOOL = i32;
    #[derive(Clone, Copy, Debug, PartialEq)]
    #[repr(C)]
    pub struct RECTL {
        pub left: i32,
        pub top: i32,
        pub right: i32,
        pub bottom: i32,
    }
}

#[path = "../src/rect.rs"]
mod rect;
use win32k::RECTL;
extern "C" {
    fn RECTL_bIntersectRect(dst: *mut RECTL, a: *const RECTL, b: *const RECTL) -> i32;
}
fn r(left: i32, top: i32, right: i32, bottom: i32) -> RECTL {
    RECTL {
        left,
        top,
        right,
        bottom,
    }
}

#[test]
fn binary_ops_allow_in_place_and_fresh_outputs() {
    let zero = r(0, 0, 0, 0);
    let a = r(-1, 2, 4, 5);
    let b = r(2, 1, 7, 3);
    let inverted = r(8, 4, 7, 5);
    for (first, second, u, i) in [
        (a, b, r(-1, 1, 7, 5), r(2, 2, 4, 3)),
        (a, r(4, 2, 7, 5), r(-1, 2, 7, 5), zero),
        (a, r(0, 5, 1, 6), r(-1, 2, 4, 6), zero),
        (a, inverted, a, zero),
        (inverted, b, b, zero),
        (zero, inverted, zero, zero),
        (a, a, a, a),
    ] {
        for (op, expected) in [
            (
                rect::RECTL_bUnionRect
                    as unsafe extern "C" fn(*mut RECTL, *const RECTL, *const RECTL) -> i32,
                u,
            ),
            (RECTL_bIntersectRect, i),
        ] {
            for which in 0..3 {
                let mut x = first;
                let mut y = second;
                let mut fresh = std::mem::MaybeUninit::uninit();
                let px = std::ptr::addr_of_mut!(x);
                let py = std::ptr::addr_of_mut!(y);
                let dst = [px, py, fresh.as_mut_ptr()][which];
                assert_eq!(unsafe { op(dst, px, py) }, i32::from(expected != zero));
                assert_eq!(unsafe { *dst }, expected);
            }
        }
    }
}
#[test]
fn order_and_inflate() {
    let mut a = r(6, 4, -1, 2);
    unsafe { rect::RECTL_vMakeWellOrdered(&mut a) };
    assert_eq!(a, r(-1, 2, 6, 4));
    unsafe { rect::RECTL_vInflateRect(&mut a, 2, -1) };
    assert_eq!(a, r(-3, 3, 8, 3));
    let mut edge = r(i32::MIN, 0, i32::MAX, 1);
    unsafe { rect::RECTL_vInflateRect(&mut edge, 1, 0) };
    assert_eq!(edge, r(i32::MAX, 0, i32::MIN, 1));
}
