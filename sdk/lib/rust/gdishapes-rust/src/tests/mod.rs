//! Against Windows 11, and away from the measured sizes.
use super::*;

mod recent;
mod robust;
mod table;

#[test]
fn ends_on_the_curve() {
    let r = Rect {
        left: 0,
        top: 0,
        right: 100,
        bottom: 60,
        closed: false,
    };
    assert_eq!(on_curve(r, (1000, 30)), Some((100, 30)));
    assert_eq!(on_curve(r, (50, -7)), Some((50, 0)));
    assert_eq!(on_curve(r, (50, 30)), None);
    assert_eq!(
        on_curve(
            Rect {
                left: 5,
                top: 5,
                right: 5,
                bottom: 9,
                closed: false,
            },
            (0, 0)
        ),
        None
    );
    let all = [i32::MIN, -1, 0, 1, i32::MAX];
    for left in all {
        for right in all {
            for x in all {
                let r = Rect {
                    left,
                    top: left,
                    right,
                    bottom: right,
                    closed: false,
                };
                if let Some((a, b)) = on_curve(r, (x, 9)) {
                    assert!(a >= left && a <= right && b >= left && b <= right);
                }
            }
        }
    }
}
