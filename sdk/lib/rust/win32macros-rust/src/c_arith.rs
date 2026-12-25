//! C's integer promotion and usual arithmetic conversions, for macro bodies whose operand
//! types are not known until the call site.
//!
//! # Why
//!
//! C computes `a OP b` in `int` when `a`/`b` are narrower (`BYTE`, `WORD`, `CHAR`, `SHORT`,
//! `BOOLEAN`), and converts mixed operands to one common type first (`int` vs `unsigned int`
//! is unsigned, so `-1 < 1u` is FALSE). Rust does neither: `u8 * u8` computes in `u8`, and
//! `u8 * i32` does not compile. A `macro_rules!` port of a C macro has untyped `$x:expr`
//! parameters, so its body cannot spell the promotion with `as` -- the operand's type is the
//! caller's. mcicda's `FRAME_OF_ADDR(a) ((a)[1]*CDFRAMES_PERMIN + ...)` over a `UCHAR[4]`
//! gave 140 errors; the same shape over a `u8 * u8` compiles and silently wraps at 256 where
//! C gives 400.
//!
//! rustconv's macro lowerings (`local_macros.c_promotion`, `sdk_macros`) rewrite an operator
//! whose operand type the macro cannot know into a call here: `c_mul(a, b)` is C's `a * b`
//! for whatever integer or float types `a` and `b` turn out to be at the expansion.
//!
//! # Semantics
//!
//! - promotion: `i8 u8 i16 u16 bool` -> `i32`; every other type is unchanged.
//! - common type of two promoted operands (C99 6.3.1.8, with the Rust primitive standing for
//!   the C type of its width): a float wins (the wider one); otherwise the WIDER integer
//!   wins, and at equal width the UNSIGNED one (`isize`/`usize` are pointer width, so
//!   `i32` vs `usize` is `usize` on every target, and `u32` vs `isize` is `isize` on 64-bit
//!   and unsigned on i386, as C's `unsigned` vs `ptrdiff_t` is).
//! - arithmetic WRAPS: C's unsigned arithmetic is modular, and signed overflow is undefined,
//!   for which wrapping is the defined superset. Shifts mask the count (`wrapping_shl`); a
//!   count >= width is undefined in C.
//! - a shift's result has the promoted LEFT type; the count's type does not matter.
//! - a comparison converts both sides to the common type and yields `bool` (the rustconv
//!   macro prompt's rule: a comparison is a Rust `bool`).
//!
//! # Not usable in `const` context
//!
//! Trait methods are not `const fn` on pinned stable Rust, so a rewritten macro cannot be
//! expanded inside a `const`/`static` initializer (E0015, loud). Such a macro is hand-ported
//! above the generated block with explicit `as` casts (generated_items.py keeps it there).
//!
//! # Why the calls cost nothing
//!
//! Every function here is `#[inline(always)]` and does real arithmetic, so it inlines even at
//! opt-level 0 and leaves no call behind. AGENTS.md's rule against out-of-line no-op `fn`s is
//! about an opaque CALL surviving codegen (an optimisation barrier that uncloaks ABI
//! mismatches); `CTruth` and `__VaPromote` in this crate use the same shape.

/// C's integer promotion: narrower-than-`int` operands compute as `int`.
pub trait CPromote: Copy {
    type Out: CNum;
    fn c_promote(self) -> Self::Out;
}

macro_rules! promote_to_i32 {
    ($($t:ty)*) => {$(
        impl CPromote for $t {
            type Out = i32;
            #[inline(always)]
            fn c_promote(self) -> i32 { self as i32 }
        }
    )*};
}
promote_to_i32!(i8 u8 i16 u16 bool);

macro_rules! promote_identity {
    ($($t:ty)*) => {$(
        impl CPromote for $t {
            type Out = $t;
            #[inline(always)]
            fn c_promote(self) -> $t { self }
        }
    )*};
}
promote_identity!(i32 u32 i64 u64 isize usize f32 f64);

/// A promoted arithmetic type: what the operators compute in.
pub trait CNum: Copy + PartialOrd {
    fn c_add(self, b: Self) -> Self;
    fn c_sub(self, b: Self) -> Self;
    fn c_mul(self, b: Self) -> Self;
    fn c_div(self, b: Self) -> Self;
    fn c_rem(self, b: Self) -> Self;
    fn c_neg(self) -> Self;
}

macro_rules! cnum_int {
    ($($t:ty)*) => {$(
        impl CNum for $t {
            #[inline(always)] fn c_add(self, b: Self) -> Self { self.wrapping_add(b) }
            #[inline(always)] fn c_sub(self, b: Self) -> Self { self.wrapping_sub(b) }
            #[inline(always)] fn c_mul(self, b: Self) -> Self { self.wrapping_mul(b) }
            // Division by zero panics here and is undefined in C; INT_MIN / -1 wraps.
            #[inline(always)] fn c_div(self, b: Self) -> Self { self.wrapping_div(b) }
            #[inline(always)] fn c_rem(self, b: Self) -> Self { self.wrapping_rem(b) }
            #[inline(always)] fn c_neg(self) -> Self { self.wrapping_neg() }
        }
    )*};
}
cnum_int!(i32 u32 i64 u64 isize usize);

macro_rules! cnum_float {
    ($($t:ty)*) => {$(
        impl CNum for $t {
            #[inline(always)] fn c_add(self, b: Self) -> Self { self + b }
            #[inline(always)] fn c_sub(self, b: Self) -> Self { self - b }
            #[inline(always)] fn c_mul(self, b: Self) -> Self { self * b }
            #[inline(always)] fn c_div(self, b: Self) -> Self { self / b }
            #[inline(always)] fn c_rem(self, b: Self) -> Self { self % b }
            #[inline(always)] fn c_neg(self) -> Self { -self }
        }
    )*};
}
cnum_float!(f32 f64);

/// Bitwise operators, integers only (C rejects `&` on a float).
pub trait CBits: CNum {
    fn c_and(self, b: Self) -> Self;
    fn c_or(self, b: Self) -> Self;
    fn c_xor(self, b: Self) -> Self;
    fn c_not(self) -> Self;
    fn c_shl(self, n: u32) -> Self;
    fn c_shr(self, n: u32) -> Self;
}

macro_rules! cbits {
    ($($t:ty)*) => {$(
        impl CBits for $t {
            #[inline(always)] fn c_and(self, b: Self) -> Self { self & b }
            #[inline(always)] fn c_or(self, b: Self) -> Self { self | b }
            #[inline(always)] fn c_xor(self, b: Self) -> Self { self ^ b }
            #[inline(always)] fn c_not(self) -> Self { !self }
            #[inline(always)] fn c_shl(self, n: u32) -> Self { self.wrapping_shl(n) }
            #[inline(always)] fn c_shr(self, n: u32) -> Self { self.wrapping_shr(n) }
        }
    )*};
}
cbits!(i32 u32 i64 u64 isize usize);

/// The usual arithmetic conversions between two PROMOTED types.
pub trait CCommon<B: CNum>: CNum {
    type Out: CNum;
    fn c_conv(self, b: B) -> (Self::Out, Self::Out);
}

macro_rules! common {
    ($($a:ty, $b:ty => $o:ty;)*) => {$(
        impl CCommon<$b> for $a {
            type Out = $o;
            #[inline(always)]
            fn c_conv(self, b: $b) -> ($o, $o) { (self as $o, b as $o) }
        }
    )*};
}

// Pointer-width-independent pairs.
common! {
    i32, i32 => i32;   i32, u32 => u32;   i32, i64 => i64;   i32, u64 => u64;
    u32, i32 => u32;   u32, u32 => u32;   u32, i64 => i64;   u32, u64 => u64;
    i64, i32 => i64;   i64, u32 => i64;   i64, i64 => i64;   i64, u64 => u64;
    u64, i32 => u64;   u64, u32 => u64;   u64, i64 => u64;   u64, u64 => u64;
    isize, isize => isize; isize, usize => usize; usize, isize => usize; usize, usize => usize;
    i32, usize => usize; usize, i32 => usize; u64, usize => u64; usize, u64 => u64;
    u64, isize => u64; isize, u64 => u64;
    i32, isize => isize; isize, i32 => isize;
    // floats: the wider float; an integer converts to it.
    f32, f32 => f32; f64, f64 => f64; f32, f64 => f64; f64, f32 => f64;
    f32, i32 => f32; i32, f32 => f32; f32, u32 => f32; u32, f32 => f32;
    f32, i64 => f32; i64, f32 => f32; f32, u64 => f32; u64, f32 => f32;
    f32, isize => f32; isize, f32 => f32; f32, usize => f32; usize, f32 => f32;
    f64, i32 => f64; i32, f64 => f64; f64, u32 => f64; u32, f64 => f64;
    f64, i64 => f64; i64, f64 => f64; f64, u64 => f64; u64, f64 => f64;
    f64, isize => f64; isize, f64 => f64; f64, usize => f64; usize, f64 => f64;
}

// Pairs whose answer depends on the pointer width, as C's does (`unsigned` vs `ptrdiff_t`,
// `long long` vs `size_t`).
#[cfg(target_pointer_width = "64")]
common! {
    u32, isize => isize; isize, u32 => isize; u32, usize => usize; usize, u32 => usize;
    i64, isize => i64; isize, i64 => i64; i64, usize => usize; usize, i64 => usize;
}
#[cfg(target_pointer_width = "32")]
common! {
    u32, isize => u32; isize, u32 => u32; u32, usize => usize; usize, u32 => usize;
    i64, isize => i64; isize, i64 => i64; i64, usize => i64; usize, i64 => i64;
}

/// The type C computes `A op B` in.
pub type Common<A, B> = <<A as CPromote>::Out as CCommon<<B as CPromote>::Out>>::Out;

#[inline(always)]
fn conv<A, B>(a: A, b: B) -> (Common<A, B>, Common<A, B>)
where
    A: CPromote,
    B: CPromote,
    A::Out: CCommon<B::Out>,
{
    a.c_promote().c_conv(b.c_promote())
}

macro_rules! binary {
    ($($(#[$doc:meta])* $name:ident => $method:ident : $bound:ident;)*) => {$(
        $(#[$doc])*
        #[inline(always)]
        pub fn $name<A, B>(a: A, b: B) -> Common<A, B>
        where
            A: CPromote,
            B: CPromote,
            A::Out: CCommon<B::Out>,
            Common<A, B>: $bound,
        {
            let (x, y) = conv(a, b);
            x.$method(y)
        }
    )*};
}
binary! {
    /// C's `a + b`.
    c_add => c_add: CNum;
    /// C's `a - b`.
    c_sub => c_sub: CNum;
    /// C's `a * b`.
    c_mul => c_mul: CNum;
    /// C's `a / b`.
    c_div => c_div: CNum;
    /// C's `a % b`.
    c_rem => c_rem: CNum;
    /// C's `a & b`.
    c_and => c_and: CBits;
    /// C's `a | b`.
    c_or => c_or: CBits;
    /// C's `a ^ b`.
    c_xor => c_xor: CBits;
}

macro_rules! compare {
    ($($name:ident => $op:tt;)*) => {$(
        /// C's comparison, after the usual arithmetic conversions; a Rust `bool`.
        #[inline(always)]
        pub fn $name<A, B>(a: A, b: B) -> bool
        where
            A: CPromote,
            B: CPromote,
            A::Out: CCommon<B::Out>,
        {
            let (x, y) = conv(a, b);
            x $op y
        }
    )*};
}
compare! {
    c_eq => ==;
    c_ne => !=;
    c_lt => <;
    c_le => <=;
    c_gt => >;
    c_ge => >=;
}

/// A shift count: any integer C would accept.
pub trait CShiftCount: Copy {
    fn c_count(self) -> u32;
}
macro_rules! shift_count {
    ($($t:ty)*) => {$(
        impl CShiftCount for $t {
            #[inline(always)]
            fn c_count(self) -> u32 { self as u32 }
        }
    )*};
}
shift_count!(i8 u8 i16 u16 i32 u32 i64 u64 isize usize);

/// C's `a << n`: computed in the promoted type of `a`.
#[inline(always)]
pub fn c_shl<A: CPromote, N: CShiftCount>(a: A, n: N) -> A::Out
where
    A::Out: CBits,
{
    a.c_promote().c_shl(n.c_count())
}

/// C's `a >> n`: computed in the promoted type of `a` (arithmetic for a signed one).
#[inline(always)]
pub fn c_shr<A: CPromote, N: CShiftCount>(a: A, n: N) -> A::Out
where
    A::Out: CBits,
{
    a.c_promote().c_shr(n.c_count())
}

/// C's unary `-a`.
#[inline(always)]
pub fn c_neg<A: CPromote>(a: A) -> A::Out {
    a.c_promote().c_neg()
}

/// C's `~a`.
#[inline(always)]
pub fn c_not<A: CPromote>(a: A) -> A::Out
where
    A::Out: CBits,
{
    a.c_promote().c_not()
}

/// C's integer promotion alone (`+a`, or an operand passed on).
#[inline(always)]
pub fn c_promote<A: CPromote>(a: A) -> A::Out {
    a.c_promote()
}

#[cfg(test)]
mod tests {
    //! C's own answers, not hand-written ones: the test compiles `C_SOURCE` with the host C
    //! compiler (`$CC`, else `cc`), runs it, and compares each line it prints with the same
    //! expression computed through this module. A missing compiler FAILS the test.
    extern crate std;
    use super::*;
    use std::collections::BTreeMap;
    use std::string::{String, ToString};
    use std::vec::Vec;

    const C_SOURCE: &str = r#"
#include <stdio.h>
/* dll/win32/mcicda/mcicda.c:46-48, verbatim */
#define CDFRAMES_PERSEC                 75
#define CDFRAMES_PERMIN                 (CDFRAMES_PERSEC * 60)
#define FRAME_OF_ADDR(a) ((a)[1] * CDFRAMES_PERMIN + (a)[2] * CDFRAMES_PERSEC + (a)[3])
int main(void) {
    unsigned char a = 200, b = 0xAB, ff = 0xFF, z = 0;
    unsigned short x = 3, y = 5;
    signed char sc = -128;
    short s = -32768;
    unsigned char addr[4] = {0, 70, 59, 74};
    unsigned int u = 7;
    long long ll = -2;
    printf("u8_mul %lld\n", (long long)(a * 2));
    printf("u8_mul_u8 %lld\n", (long long)(ff * ff));
    printf("u8_shl8 %lld\n", (long long)(b << 8));
    printf("u8_shl24 %lld\n", (long long)(unsigned int)(a << 24));
    printf("u16_sub_lt0 %d\n", (x - y) < 0);
    printf("u16_sub %lld\n", (long long)(x - y));
    printf("int_lt_unsigned %d\n", -1 < 1u);
    printf("int_add_unsigned %lld\n", (long long)(-1 + 0u));
    printf("i8_div %lld\n", (long long)(sc / -1));
    printf("i16_neg %lld\n", (long long)(-s));
    printf("u8_neg %lld\n", (long long)(-a));
    printf("u8_not %lld\n", (long long)(~z));
    printf("u32_vs_ll %lld\n", (long long)(u * ll));
    printf("u8_and_u32 %lld\n", (long long)(b & 0xFFFF0000u));
    printf("frame_of_addr %lld\n", (long long)FRAME_OF_ADDR(addr));
    return 0;
}
"#;

    fn c_answers() -> BTreeMap<String, i128> {
        let dir = std::env::temp_dir().join(std::format!("c_arith_test_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let src = dir.join("promo.c");
        let exe = dir.join("promo");
        std::fs::write(&src, C_SOURCE).unwrap();
        let cc = std::env::var("CC").unwrap_or_else(|_| "cc".to_string());
        let st = std::process::Command::new(&cc)
            .arg("-O0")
            .arg("-o")
            .arg(&exe)
            .arg(&src)
            .status()
            .unwrap_or_else(|e| panic!("host C compiler `{cc}` failed to start: {e}"));
        assert!(st.success(), "`{cc}` could not compile the C reference program");
        let out = std::process::Command::new(&exe).output().unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        let text = String::from_utf8(out.stdout).unwrap();
        text.lines()
            .map(|l| {
                let (k, v) = l.split_once(' ').unwrap();
                (k.to_string(), v.parse().unwrap())
            })
            .collect()
    }

    // What the lowerings emit for mcicda's FRAME_OF_ADDR (c_promotion.py's output, pinned by
    // tools/rustconv/tests/test_c_promotion.py), over the island's typing of the constants:
    // bindgen gives `#define CDFRAMES_PERSEC 75` a u32.
    const CDFRAMES_PERSEC: u32 = 75;
    const CDFRAMES_PERMIN: u32 = 75 * 60;
    macro_rules! FRAME_OF_ADDR {
        ($a:expr $(,)?) => {
            (::win32macros_rust::c_arith::c_add(
                ::win32macros_rust::c_arith::c_add(
                    ::win32macros_rust::c_arith::c_mul(($a)[1], CDFRAMES_PERMIN),
                    ::win32macros_rust::c_arith::c_mul(($a)[2], CDFRAMES_PERSEC),
                ),
                ($a)[3],
            ))
        };
    }

    #[test]
    fn matches_the_c_compiler() {
        let (a, b, ff, z) = (200u8, 0xABu8, 0xFFu8, 0u8);
        let (x, y) = (3u16, 5u16);
        let (sc, s) = (-128i8, -32768i16);
        let addr: [u8; 4] = [0, 70, 59, 74];
        let (u, ll) = (7u32, -2i64);
        let rust: Vec<(&str, i128)> = std::vec![
            ("u8_mul", c_mul(a, 2) as i128),
            ("u8_mul_u8", c_mul(ff, ff) as i128),
            ("u8_shl8", c_shl(b, 8) as i128),
            ("u8_shl24", c_shl(a, 24) as u32 as i128),
            ("u16_sub_lt0", c_lt(c_sub(x, y), 0) as i128),
            ("u16_sub", c_sub(x, y) as i128),
            ("int_lt_unsigned", c_lt(-1, 1u32) as i128),
            ("int_add_unsigned", c_add(-1, 0u32) as i128),
            ("i8_div", c_div(sc, -1) as i128),
            ("i16_neg", c_neg(s) as i128),
            ("u8_neg", c_neg(a) as i128),
            ("u8_not", c_not(z) as i128),
            ("u32_vs_ll", c_mul(u, ll) as i128),
            ("u8_and_u32", c_and(b, 0xFFFF0000u32) as i128),
            ("frame_of_addr", FRAME_OF_ADDR!(addr) as i128),
        ];
        let c = c_answers();
        assert_eq!(c.len(), rust.len(), "C printed {c:?}");
        for (name, got) in rust {
            assert_eq!(Some(&got), c.get(name), "{name}: Rust {got}, C {:?}", c.get(name));
        }
    }

    #[test]
    fn result_types_are_cs() {
        // The TYPE matters as much as the value: `u8 * u8` is an `int` in C, so a caller
        // comparing it with a negative or storing it wider sees C's answer.
        let _: i32 = c_mul(200u8, 2u8);
        let _: i32 = c_shl(0xABu8, 8);
        let _: u32 = c_add(-1, 0u32);
        let _: i64 = c_mul(7u32, -2i64);
        let _: usize = c_add(1i32, 2usize);
        let _: f64 = c_mul(2u8, 1.5f64);
        let _: bool = c_lt(-1, 1u32);
        // The mcicda shape over the island's u32 constants computes in u32, bit-identical to
        // C's int for every frame number a CD can address.
        let addr = [0u8, 70, 59, 74];
        let _: u32 = FRAME_OF_ADDR!(addr);
    }
}
