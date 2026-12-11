"""resolve: a C++ bindgen island never votes on a C extern's declaration.

The CRT's `_CONST_RETURN char *strstr(const char *, const char *)` is `const char *` under
C++ (vcruntime.h) and `char *` under C. tftpd's island is generated `-x c++`, so its strstr /
strchr return `*const c_char`; copied into inetcomm (C) every `char *end = strstr(..)` was an
E0308.
"""

from rustconv import prelude_resolve as pr
from rustconv.prelude_resolve import Item, consensus


def test_cxx_island_does_not_vote_over_c(monkeypatch):
    monkeypatch.setattr(pr, "_CXX_ARMS", {"tftpd"})
    cxx = Item(
        "fn",
        "pub fn strstr(_Str: *const c_char, _SubStr: *const c_char) -> *const c_char;",
        "C",
        "/r/sdk/lib/rust/tftpd-rust/src/types_i386.rs",
    )
    c = Item(
        "fn",
        "pub fn strstr(_Str: *const c_char, _SubStr: *const c_char) -> *mut c_char;",
        "C",
        "/r/sdk/lib/rust/foo-rust/src/prelude.rs",
    )
    got, why = consensus("strstr", [cxx, c])
    assert got is c, why


def test_a_lone_cxx_island_still_answers(monkeypatch):
    monkeypatch.setattr(pr, "_CXX_ARMS", {"tftpd"})
    cxx = Item(
        "fn",
        "pub fn strstr(_Str: *const c_char, _SubStr: *const c_char) -> *const c_char;",
        "C",
        "/r/sdk/lib/rust/tftpd-rust/src/types_i386.rs",
    )
    got, _ = consensus("strstr", [cxx])
    assert got is cxx


def test_the_arm_scan_finds_tftpd():
    monkeypatch_free = pr._CXX_ARMS
    pr._CXX_ARMS = None
    try:
        assert pr._cxx_island("/r/sdk/lib/rust/tftpd-rust/src/types_i386.rs")
        assert not pr._cxx_island("/r/sdk/lib/rust/advpack-rust/src/types_i386.rs")
    finally:
        pr._CXX_ARMS = monkeypatch_free
