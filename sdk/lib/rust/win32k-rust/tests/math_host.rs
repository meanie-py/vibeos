//! rustc --edition 2021 --test sdk/lib/rust/win32k-rust/tests/math_host.rs -o /tmp/math-test
#[path = "../src/math.rs"]
mod math;

// Independent reference for the previous release build. Negation happened
// at INT width, before multiplication. Keep even the INT_MIN corner cases.
fn previous(mut a: i32, b: i32, mut c: i32) -> i32 {
    if c == 0 {
        return if (a < 0) != (b < 0) {
            i32::MIN
        } else {
            i32::MAX
        };
    }
    if c < 0 {
        a = a.wrapping_neg();
        c = c.wrapping_neg();
    }
    let product = i128::from(a) * i128::from(b);
    let magnitude = product.abs() + i128::from(c / 2);
    let result = product.signum() * magnitude / i128::from(c);
    result.clamp(i128::from(i32::MIN), i128::from(i32::MAX)) as i32
}

#[test]
fn native_and_system_agree_with_release_semantics() {
    let abi: extern "system" fn(i32, i32, i32) -> i32 = math::EngMulDiv;
    let native: fn(i32, i32, i32) -> i32 = math::eng_mul_div;
    let edge = [
        i32::MIN,
        i32::MIN + 1,
        -99999,
        -3,
        -2,
        -1,
        0,
        1,
        2,
        3,
        99999,
        i32::MAX - 1,
        i32::MAX,
    ];
    for a in edge {
        for b in edge {
            for c in edge {
                let expected = previous(a, b, c);
                assert_eq!(native(a, b, c), expected, "native({a},{b},{c})");
                assert_eq!(abi(a, b, c), expected, "ABI({a},{b},{c})");
            }
        }
    }
}
