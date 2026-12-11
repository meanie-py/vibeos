"""integrate revives the debug prints a bought body commented out (wine-11.23 dxgi, 65)."""

from rustconv.crate_integrate import fix_macro_calls, revive_commented_prints

MACROS = {"FIXME", "TRACE", "WARN"}


def test_a_commented_stub_fixme_becomes_a_live_macro_call():
    src = (
        "fn f(iface: *mut I, desc: *const D) -> HRESULT {\n"
        '    // FIXME("iface %p, desc %p stub!\\n", iface, desc);\n'
        "    E_NOTIMPL\n}\n"
    )
    out, n = revive_commented_prints(src, MACROS)
    out, _ = fix_macro_calls(out, MACROS, set())
    assert n == 1
    assert '    FIXME!("iface %p, desc %p stub!\\n", iface, desc);\n' in out


def test_c_arrows_are_dereferenced():
    src = '    // TRACE("count %u.\\n", wined3d->adapter->count);\n'
    out, n = revive_commented_prints(src, MACROS)
    assert n == 1 and "TRACE((" not in out
    assert 'TRACE("count %u.\\n", (*(*wined3d).adapter).count);' in out


def test_prose_comments_and_unknown_macros_stay_comments():
    src = (
        "    // TRACE the refcount here, see below\n"
        '    // DPRINT1("not a prelude macro\\n");\n'
        '    let x = 1; // FIXME("trailing, not a whole line\\n");\n'
    )
    out, n = revive_commented_prints(src, MACROS)
    assert n == 0 and out == src


def test_adjacent_c_literals_are_joined():
    src = '    // FIXME("iface %p, " "desc %p stub!\\n", iface, desc);\n'
    out, n = revive_commented_prints(src, MACROS)
    assert n == 1
    assert 'FIXME("iface %p, desc %p stub!\\n", iface, desc);' in out
