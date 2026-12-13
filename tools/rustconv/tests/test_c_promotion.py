"""C integer promotion in lowered macros (c_promotion.py, win32macros-rust c_arith.rs).

The end-to-end test does not hand-assert a single value: it compiles the C macros with the
host C compiler and the lowered Rust with rustc (against the real c_arith.rs), runs both on the
same narrow inputs, and compares what they print.
"""

import shutil
import subprocess
from pathlib import Path

import pytest

from rustconv import c_promotion as cp
from rustconv import generated_items, local_macros, macro_rerender, sdk_macros

P = cp.PFX
REPO = Path(__file__).resolve().parents[3]
C_ARITH = REPO / "sdk" / "lib" / "rust" / "win32macros-rust" / "src" / "c_arith.rs"


def body(rust: str, params=("a", "b"), bitnot=False) -> str:
    return cp.promote_body(rust, set(params), bitnot)


# ---------------------------------------------------------------- the rewrite, shape by shape


def test_frame_of_addr_is_the_shape_c_arith_rs_pins():
    # mcicda.c:48 `((a)[1] * CDFRAMES_PERMIN + (a)[2] * CDFRAMES_PERSEC + (a)[3])` over a
    # UCHAR[4]: 140 errors as `u8 * c_int`. The text c_arith.rs's own test expands.
    got = cp.promote_macro_rules(
        "macro_rules! FRAME_OF_ADDR { ($a:expr $(,)?) => { "
        "(($a)[1] * CDFRAMES_PERMIN + ($a)[2] * CDFRAMES_PERSEC + ($a)[3]) }; }"
    )
    assert got == (
        "macro_rules! FRAME_OF_ADDR { ($a:expr $(,)?) => { "
        f"({P}c_add({P}c_add({P}c_mul(($a)[1], CDFRAMES_PERMIN), "
        f"{P}c_mul(($a)[2], CDFRAMES_PERSEC)), ($a)[3])) }}; }}"
    )


def test_narrow_arithmetic_on_parameters_is_promoted():
    assert body("($a * $b)") == f"({P}c_mul($a, $b))"
    assert body("($b << 8)") == f"({P}c_shl($b, 8i32))"
    # (u16)a - (u16)b < 0: the casts are narrow, so the subtraction is C's (int), and the
    # comparison above a rewritten operand converts too.
    assert body("((($a) as u16) - (($b) as u16)) < 0") == (
        f"{P}c_lt(({P}c_sub((($a) as u16), (($b) as u16))), 0i32)"
    )
    assert body("-$a") == f"{P}c_neg($a)"


def test_typed_and_non_arithmetic_operands_are_left_alone():
    # A cast to a wide type already says what C computes in; a pointer comparison of
    # parameters is never an arithmetic conversion (IsListEmpty's `(l)->Flink == (l)`).
    for text in (
        "((($a) as ULONG) << 24)",
        "((*$a).Flink == $a)",
        "(1u32 << ($b))",
        "(lstrlenW($a) + 1)",
        "(!$a.is_null() && $b)",
        "{ let __n = foo(); __n * 2 }",
    ):
        assert body(text) == text


def test_big_literals_get_cs_type_not_an_overflowing_i32():
    # `$x & 0xFFFF0000`: inside c_and the literal no longer infers from $x; C reads it as
    # `unsigned int`, so it is spelled u32 rather than overflowing the i32 fallback.
    assert body("($a & 0xFFFF0000)") == f"({P}c_and($a, 0xFFFF0000u32))"
    assert body("($a + 3000000000)") == f"({P}c_add($a, 3000000000i64))"


def test_a_c_typed_value_is_converted_where_rust_wants_a_type():
    got = body(
        "{ let mut x: u16 = 0; x = $a + $b; x += $a * 2; foo($a << 8); S { f: -$a }; v[$a - $b] }"
    )
    assert f"x = ({P}c_add($a, $b)) as _;" in got
    assert f"x = {P}c_add(x, {P}c_mul($a, 2i32)) as _;" in got
    assert f"foo(({P}c_shl($a, 8i32)) as _)" in got
    assert f"S {{ f: ({P}c_neg($a)) as _ }}" in got
    assert f"v[({P}c_sub($a, $b)) as usize]" in got


def test_a_let_bound_parameter_is_still_the_callers_type():
    assert body("{ let n = $a; n * 2 }") == f"{{ let n = $a; {P}c_mul(n, 2i32) }}"


def test_bang_is_c_tilde_only_where_the_c_says_so():
    assert body("(!$a & 0xFF)", bitnot=True) == f"({P}c_and({P}c_not($a), 0xFFi32))"
    assert body("(!$a)", bitnot=False) == "(!$a)"
    assert cp.c_body_bitnot("(~(x) & 0xff)")
    assert not cp.c_body_bitnot("(!(x) && ~(y))")
    assert cp.c_body_bitnot("(~(x) != 0)")  # `!=` is not C's `!`
    assert not cp.c_body_bitnot("((x) + 1)")


def test_macro_repetitions_and_nested_macros_parse():
    text = "(ConPrintf(StdErr, ($sz_str) $(, $arg)*))"
    assert cp.promote_body(text, {"sz_str", "arg"}, False) == text
    got = cp.promote_body(
        "FRAME_OF_ADDR!(($toc).TrackData[$idx - ($toc).FirstTrack].Address)", {"toc", "idx"}
    )
    assert f"[({P}c_sub($idx, ($toc).FirstTrack)) as usize]" in got


def test_a_block_like_statement_ends_the_statement():
    # dplayx's DPQ_REMOVE: `if .. {..} else {..} *(*elm).p = q;` is two statements; read as
    # one it became `c_mul(if .., (*elm).p) = q` (E0070).
    text = "{ if !(*$e).n.is_null() { a = 1; } else { b = 2; } *(*$e).p = q; }"
    assert body(text, ("e",)) == text


def test_cs_outer_cast_comes_back_on_a_promoted_result():
    # jscript's GET_ARG: the port dropped C's (WORD) as redundant over u16 operands.
    assert cp.c_result_cast("((WORD)(((pc)[0] << 8) | (pc)[1]))") == "WORD"
    assert cp.c_result_cast("((a) + 1)") is None
    got = cp.promote_body("((($pc)[0] as u16) << 8)", {"pc"}, result_cast="WORD")
    assert got == f"(({P}c_shl((($pc)[0] as u16), 8i32))) as WORD"


def test_a_ternary_port_has_one_c_type_in_both_arms():
    # crypt32's GET_LEN_BYTES `(b) <= 0x80 ? 1 : 1 + ((b) & 0x7f)`: a bare `1` arm infers the
    # caller's BYTE while the other arm is C's int (E0308 inside the macro).
    got = body("(if ($b) <= 0x80 { 1 } else { 1 + (($b) & 0x7f) })", ("b",))
    assert got.startswith(f"({P}c_promote(if ($b) <= 0x80 {{ 1 }} else {{")
    assert got.endswith("}))")


def test_the_rewrite_is_idempotent():
    once = body("((($a)[1] * K + $b) << 2) != 0")
    assert body(once) == once


def test_an_unreadable_arm_is_an_error_not_a_pass_through():
    with pytest.raises(cp.PromotionError):
        cp.promote_macro_rules("macro_rules! M { ($a:expr) => { ($a + ) }; }")


# ---------------------------------------------------------------- the two lowering paths


def test_local_macros_render_applies_it_to_a_banked_reply_for_free():
    # render_items is what replays a banked reply; the bank key covers only the C and the
    # prompt rules, so the rewrite reaches every banked answer without a new purchase.
    m = local_macros.CMacro("MUL2", ("a",), "((a) * 2)", "x.c:1")
    reply = "macro_rules! MUL2 {\n    ($a:expr $(,)?) => {\n        (($a) * 2)\n    };\n}"
    key_before = local_macros.key({"MUL2": m})
    item = local_macros.render_items({"MUL2": reply}, {"MUL2": m})["MUL2"]
    assert f"({P}c_mul(($a), 2i32))" in item
    assert local_macros.key({"MUL2": m}) == key_before
    assert not generated_items.edited(item, None)  # stamped over the rewritten text


def test_sdk_macros_promote_untyped_parameters_and_refuses_by_name():
    def item(name: str, body: str) -> str:
        return f"#[macro_export] macro_rules! {name} {{ ($p0:expr $(,)?) => {{ {body} }}; }}"

    lowered = {
        "HRESULT_CODE": item("HRESULT_CODE", "($p0 & 0xFFFF)"),
        "NOT": item("NOT", "(!$p0)"),
        "TYPED": item("TYPED", "((($p0) as DWORD) << 16)"),
        "BAD": item("BAD", "($p0 +)"),
    }
    out, refused = sdk_macros.promote(lowered)
    assert f"({P}c_and($p0, 0xFFFFi32))" in out["HRESULT_CODE"]
    assert f"({P}c_not($p0))" in out["NOT"]  # sdk_macros spells C's `!` as a comparison
    assert out["TYPED"] == lowered["TYPED"]
    assert set(refused) == {"BAD"} and "BAD" not in out


# ---------------------------------------------------------------- re-rendering the tree


def _prelude(tmp_path: Path) -> Path:
    gen = generated_items.stamp(
        "// x.c:1: #define SHL8(b) ((b) << 8)\n#[allow(unused_macros)]\n"
        "macro_rules! SHL8 {\n    ($b:expr $(,)?) => {\n        (($b) << 8)\n    };\n}\n"
        "#[allow(unused_imports)]\npub(crate) use SHL8;"
    )
    hand = generated_items.stamp(
        "// x.c:2: #define ADD(a, b) ((a) + (b))\n#[allow(unused_macros)]\n"
        "macro_rules! ADD {\n    ($a:expr, $b:expr $(,)?) => {\n        (($a) + ($b))\n    };\n}\n"
        "#[allow(unused_imports)]\npub(crate) use ADD;"
    ).replace("(($a) + ($b))", "((($a) as i32) + (($b) as i32))")
    sdk = generated_items.stamp(
        "#[macro_export] macro_rules! LOW { ($p0:expr $(,)?) => { ($p0 & 0xFFFF) }; }"
    )
    p = tmp_path / "foo-rust" / "src" / "prelude.rs"
    p.parent.mkdir(parents=True)
    p.write_text(
        "pub use x::*;\n"
        + local_macros.render_block({"ADD": hand, "SHL8": gen})
        + "\n"
        + f"{sdk_macros.BEGIN}\n{sdk}\npub use crate::{{LOW}};\n{sdk_macros.END}\n"
    )
    return p


def test_rerender_rewrites_generated_items_and_leaves_hand_edits(tmp_path):
    p = _prelude(tmp_path)
    res = macro_rerender.rerender(p)
    assert sorted(res.changed) == ["LOW", "SHL8"]
    assert res.hand_edited == ["ADD"]
    text = p.read_text()
    assert f"({P}c_shl(($b), 8i32))" in text and f"({P}c_and($p0, 0xFFFFi32))" in text
    assert "((($a) as i32) + (($b) as i32))" in text
    # re-stamped: the next `port macros` run reads them as generated, not as hand edits
    block = text[text.index(local_macros.BEGIN) : text.index(local_macros.END)]
    for name, item in local_macros.split_block(block.split("\n", 1)[1]).items():
        assert generated_items.edited(item, None) == (name == "ADD")
    again = macro_rerender.rerender(p)
    assert again.changed == [] and p.read_text() == text


def test_rerender_check_writes_nothing(tmp_path):
    p = _prelude(tmp_path)
    before = p.read_text()
    assert macro_rerender.main(tmp_path, ["foo-rust"], check=True) == 1
    assert p.read_text() == before


# ---------------------------------------------------------------- C vs the lowered Rust

C_MACROS = {
    # name: (C definition, model-style Rust body, params, C argument types)
    "FRAME_OF_ADDR": (
        "((a)[1] * CDFRAMES_PERMIN + (a)[2] * CDFRAMES_PERSEC + (a)[3])",
        "(($a)[1] * CDFRAMES_PERMIN + ($a)[2] * CDFRAMES_PERSEC + ($a)[3])",
        ("a",),
    ),
    "MUL": ("((a) * (b))", "(($a) * ($b))", ("a", "b")),
    "HI": ("((a) << 8)", "(($a) << 8)", ("a",)),
    "NEG_DIFF": (
        "(((unsigned short)(a) - (unsigned short)(b)) < 0)",
        "(((($a) as u16) - (($b) as u16)) < 0)",
        ("a", "b"),
    ),
    "MIX_LT": ("((a) - (b) < -1)", "((($a) - ($b)) < -1)", ("a", "b")),
}


@pytest.mark.skipif(
    shutil.which("rustc") is None or shutil.which("cc") is None, reason="needs rustc and cc"
)
def test_lowered_macros_compute_what_c_computes(tmp_path):
    c = [
        "#include <stdio.h>",
        "#define CDFRAMES_PERSEC 75",
        "#define CDFRAMES_PERMIN (CDFRAMES_PERSEC * 60)",
    ]
    c += [f"#define {n}({', '.join(ps)}) {cdef}" for n, (cdef, _r, ps) in C_MACROS.items()]
    c += [
        "int main(void) {",
        "  unsigned char addr[4] = {0, 70, 59, 74}, a = 200, b = 0xAB;",
        "  unsigned short x = 3, y = 5;",
        '  printf("%lld\\n", (long long)FRAME_OF_ADDR(addr));',
        '  printf("%lld\\n", (long long)MUL(a, a));',
        '  printf("%lld\\n", (long long)HI(b));',
        '  printf("%lld\\n", (long long)NEG_DIFF(x, y));',
        '  printf("%lld\\n", (long long)MIX_LT(x, y));',
        "  return 0;",
        "}",
    ]
    rs = [
        "#![allow(unused_parens, non_snake_case)]",
        f'#[path = "{C_ARITH}"] pub mod c_arith;',
        "extern crate self as win32macros_rust;",
        "const CDFRAMES_PERSEC: u32 = 75;",  # bindgen's typing of the #define
        "const CDFRAMES_PERMIN: u32 = 75 * 60;",
    ]
    for n, (_c, rbody, ps) in C_MACROS.items():
        pat = ", ".join(f"${p}:expr" for p in ps)
        rs.append(cp.promote_macro_rules(f"macro_rules! {n} {{ ({pat} $(,)?) => {{ {rbody} }}; }}"))
    rs += [
        "fn main() {",
        "  let addr: [u8; 4] = [0, 70, 59, 74]; let (a, b) = (200u8, 0xABu8);",
        "  let (x, y) = (3u16, 5u16);",
        '  println!("{}", FRAME_OF_ADDR!(addr) as i64);',
        '  println!("{}", MUL!(a, a) as i64);',
        '  println!("{}", HI!(b) as i64);',
        '  println!("{}", NEG_DIFF!(x, y) as i64);',
        '  println!("{}", MIX_LT!(x, y) as i64);',
        "}",
    ]
    (tmp_path / "t.c").write_text("\n".join(c) + "\n")
    (tmp_path / "t.rs").write_text("\n".join(rs) + "\n")
    # The unpromoted bodies, for MUL and HI (FRAME_OF_ADDR's does not even compile).
    naive = [x for x in rs if not x.startswith("macro_rules!") and "FRAME_OF_ADDR" not in x]
    naive = [x for x in naive if "NEG_DIFF" not in x and "MIX_LT" not in x]
    for n in ("MUL", "HI"):
        _c, rbody, ps = C_MACROS[n]
        pat = ", ".join(f"${p}:expr" for p in ps)
        naive.insert(5, f"macro_rules! {n} {{ ({pat} $(,)?) => {{ {rbody} }}; }}")
    (tmp_path / "t.c").write_text("\n".join(c) + "\n")
    (tmp_path / "t.rs").write_text("\n".join(rs) + "\n")
    (tmp_path / "n.rs").write_text("\n".join(naive) + "\n")
    subprocess.run(["cc", "-o", tmp_path / "c", tmp_path / "t.c"], check=True)
    for src, exe in (("t.rs", "r"), ("n.rs", "n")):
        # overflow-checks off, as the tree's profiles build: a wrap, not a panic.
        built = subprocess.run(
            [
                "rustc",
                "--edition",
                "2021",
                "-C",
                "overflow-checks=off",
                "-A",
                "warnings",
                "-A",
                "arithmetic_overflow",
                "-o",
                tmp_path / exe,
                tmp_path / src,
            ],
            capture_output=True,
            text=True,
        )
        assert built.returncode == 0, built.stderr
    want = subprocess.run([tmp_path / "c"], capture_output=True, text=True, check=True).stdout
    got = subprocess.run([tmp_path / "r"], capture_output=True, text=True, check=True).stdout
    assert got == want
    # ...and the unpromoted ports really did disagree with C (u8 * u8 wraps at 256, u8 << 8
    # drops the byte): the test would catch the bug it is here for.
    bad = subprocess.run([tmp_path / "n"], capture_output=True, text=True, check=True).stdout
    naive_mul, naive_hi = bad.split()  # the naive program prints only MUL and HI
    assert naive_mul != want.split()[1] and naive_hi != want.split()[2]


def test_constant_subexpression_literals_take_c_type():
    # rsaenh GET_ALG_CLASS: an untyped `(7 << 13)` left c_and's result open until integer
    # fallback, and the caller's `GET_ALG_CLASS!(a) & MASK != 0` became `u32 == i32`.
    from rustconv.c_promotion import promote_body

    assert promote_body("($p0 & (7 << 13))", {"p0"}) == (
        "(::win32macros_rust::c_arith::c_and($p0, (7i32 << 13i32)))"
    )
    # Mixed C types stay unsuffixed: `0x80000000u32 | 1i32` would not compile.
    assert promote_body("($p0 | (0x80000000 | 1))", {"p0"}) == (
        "(::win32macros_rust::c_arith::c_or($p0, (0x80000000 | 1)))"
    )


def test_rerender_types_literals_in_existing_c_arith_calls():
    # macros-rerender input was rendered before the constant-subexpression fix.
    from rustconv.c_promotion import promote_body

    stale = "(::win32macros_rust::c_arith::c_and($p0, (7 << 13)))"
    fixed = "(::win32macros_rust::c_arith::c_and($p0, (7i32 << 13i32)))"
    assert promote_body(stale, {"p0"}) == fixed
    assert promote_body(fixed, {"p0"}) == fixed
