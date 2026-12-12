"""`restore_leading_prints`: a C function's opening debug prints, put back into a bought
Rust body that dropped them (d3dx9: 400 of them, 28 animation stubs among them)."""

from rustconv.crate_integrate import _C_SOURCE_BANNER, restore_leading_prints

MACROS = {"TRACE", "WARN", "FIXME", "ERR"}


def _file(rust: str, c: str) -> str:
    return rust + _C_SOURCE_BANNER + "\n" + "".join(f"// {ln}\n" for ln in c.splitlines())


def _head(src: str) -> str:
    return src[: src.find(_C_SOURCE_BANNER)]


def test_stub_gets_its_fixme_back() -> None:
    src = _file(
        "unsafe extern \"system\" fn get_time(iface: *mut I) -> f64 {\n    0.0\n}\n",
        'static double WINAPI get_time(I *iface)\n{\n    FIXME("iface %p stub.\\n", iface);\n\n'
        "    return 0.0;\n}\n",
    )
    out, n = restore_leading_prints(src, MACROS)
    assert n == 1
    assert 'FIXME!("iface %p stub.\\n", iface);\n    0.0' in _head(out)


def test_body_that_already_prints_is_left_alone() -> None:
    src = _file(
        'fn f(a: u32) -> u32 {\n    TRACE!("a %u\\n", a);\n    a\n}\n',
        'static UINT f(UINT a)\n{\n    TRACE("a %u\\n", a);\n    return a;\n}\n',
    )
    assert restore_leading_prints(src, MACROS) == (src, 0)


def test_print_naming_a_local_goes_after_its_let() -> None:
    src = _file(
        "fn add_ref(iface: *mut I) -> u32 {\n"
        "    let refcount: u32 = inc(iface);\n"
        "    refcount\n}\n",
        "static ULONG add_ref(I *iface)\n{\n    ULONG refcount = inc(iface);\n\n"
        '    TRACE("%p increasing refcount to %lu.\\n", iface, refcount);\n'
        "    return refcount;\n}\n",
    )
    out, n = restore_leading_prints(src, MACROS)
    assert n == 1
    head = _head(out)
    assert head.index("let refcount") < head.index("TRACE!(") < head.index("    refcount\n")


def test_local_without_a_rust_let_is_not_guessed() -> None:
    src = _file(
        "fn f(iface: *mut I) -> u32 {\n    inc(iface)\n}\n",
        "static ULONG f(I *iface)\n{\n    ULONG r = inc(iface);\n\n"
        '    TRACE("r %lu\\n", r);\n    return r;\n}\n',
    )
    assert restore_leading_prints(src, MACROS) == (src, 0)


def test_ternary_and_index_are_skipped() -> None:
    for arg in ('p ? debugstr_a(p->name) : ""', "info[op].mnem"):
        src = _file(
            "fn f(p: *mut P, op: u32) {\n    g(p);\n}\n",
            f'static void f(P *p, UINT op)\n{{\n    TRACE("%s\\n", {arg});\n    g(p);\n}}\n',
        )
        assert restore_leading_prints(src, MACROS) == (src, 0)


def test_keyword_names_take_the_rust_spelling() -> None:
    src = _file(
        "fn transpose(out: *mut M, in_0: *const M) -> *mut M {\n    out\n}\n"
        "struct P { type_: u32 }\n",
        "M *WINAPI transpose(M *out, const M *in)\n{\n"
        '    TRACE("out %p, in %p.\\n", out, in);\n    return out;\n}\n',
    )
    out, n = restore_leading_prints(src, MACROS)
    assert n == 1
    assert 'TRACE!("out %p, in %p.\\n", out, in_0);' in _head(out)


def test_c_arrow_and_adjacent_literals() -> None:
    src = _file(
        "fn f(p: *mut P) {\n    g(p);\n}\n",
        'static void f(P *p)\n{\n    WARN("a %u, " "b %p\\n", p->n, p);\n    g(p);\n}\n',
    )
    out, n = restore_leading_prints(src, MACROS)
    assert n == 1
    assert 'WARN!("a %u, b %p\\n", (*p).n, p);' in _head(out)
