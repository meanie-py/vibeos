import shutil
import subprocess

import pytest

from rustconv.cast_precedence import parenthesize_cast_targets


def test_a_cast_before_a_shift_or_less_than_is_parenthesized():
    src = (
        "let a = (*p).typeflags2 as c_int << __RUSTCONV_FACT_0046__ as c_int;\n"
        "let b = n as u32 < m;\n"
        "let c = q as *const u8 < r;\n"
        "let d = k as core::ffi::c_int<<2;\n"
    )
    assert parenthesize_cast_targets(src) == (
        "let a = (*p).typeflags2 as (c_int) << __RUSTCONV_FACT_0046__ as c_int;\n"
        "let b = n as (u32) < m;\n"
        "let c = q as (*const u8) < r;\n"
        "let d = k as (core::ffi::c_int)<<2;\n"
    )


def test_what_already_parses_is_untouched():
    src = (
        'let s = "x as u32 << 2"; // y as u32 < z\n'
        "let a = n as u32 <= m;\n"
        "a as u32 >> 1;\n"
        "x <<= 1;\n"
        "let b = (n as u32) << 2;\n"
    )
    assert parenthesize_cast_targets(src) == src


@pytest.mark.skipif(shutil.which("rustc") is None, reason="needs rustc")
def test_the_repaired_spelling_means_what_the_c_meant(tmp_path):
    body = parenthesize_cast_targets(
        "fn main() { let a: u8 = 1; let b: i32 = 100;\n"
        "  assert_eq!(a as i32 << 3, 8); assert!(a as i32 < b); }\n"
    )
    src = tmp_path / "m.rs"
    src.write_text(body)
    out = tmp_path / "m"
    subprocess.run(["rustc", "--edition", "2021", "-o", str(out), str(src)], check=True)
    subprocess.run([str(out)], check=True)
