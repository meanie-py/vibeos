from rustconv import logical_not as ln
from rustconv import pointer_depth as pd


def _decls(c):
    return {"Q": pd.c_declarations("Q", [], c, set())}


RUST = (
    'unsafe extern "C" fn Q(b: u32, m: u32) {\n'
    "    if !(b & (1 << i)) != 0 {\n        x();\n    }\n"
    "    if (b & !(m)) != 0 {\n        y();\n    }\n"
    "}\n"
)


def test_a_c_logical_not_read_as_bitwise_is_restored():
    # pciidex's QBR: C `if (!(ChannelBitmap & (1 << i))) continue;` came back as
    # `!(..) != 0` -- true for every channel, so no IDE channel was ever enumerated.
    c = "{\n    if (!(b & (1 << i))) continue;\n    if (b & ~m) y();\n}\n"
    fixed, notes, refused = ln.repair(RUST, _decls(c))
    assert "if (b & (1 << i)) == 0 {" in fixed
    assert "(b & !(m)) != 0" in fixed  # a mask after `&` is not a site
    assert notes == ["Q: 1"] and refused == []


def test_a_function_whose_c_uses_tilde_on_that_operand_is_refused():
    c = "{\n    if (~(b & (1 << i))) x();\n}\n"
    fixed, notes, refused = ln.repair(RUST, _decls(c))
    assert fixed == RUST and notes == [] and refused == ["Q"]


def test_a_logical_not_of_a_call_read_as_bitwise_is_restored():
    # dmime performance_FreePMsg: C `!list_empty(&message->entry) ? DMUS_E_CANNOT_FREE : S_OK`
    # came back as `if !list_empty(..) != 0` -- `!` on a c_int is a bitwise not, never 0 for
    # 0 or 1, so every FreePMsg failed.
    rust = (
        'unsafe extern "C" fn Q(m: *mut msg) -> i32 {\n'
        "    let hr = if !list_empty(&raw mut (*m).entry) != 0 { 1 } else { 0 };\n"
        "    if !ffi::is_set(m) == 0 { return 2; }\n"
        "    ASSERT!(x) != 0;\n"
        "    hr\n}\n"
    )
    c = "{\n    hr = !list_empty(&m->entry) ? 1 : 0;\n    if (is_set(m)) return 2;\n}\n"
    fixed, notes, refused = ln.repair(rust, _decls(c))
    assert "if list_empty(&raw mut (*m).entry) == 0 { 1 }" in fixed
    assert "if ffi::is_set(m) != 0 { return 2; }" in fixed
    assert "ASSERT!(x) != 0" in fixed  # a macro call is not a site
    assert notes == ["Q: 2"] and refused == []


def test_a_call_not_in_a_function_whose_c_uses_tilde_is_refused():
    rust = 'unsafe extern "C" fn Q(b: u32) {\n    if !f(b) != 0 { x(); }\n}\n'
    c = "{\n    if (~f(b)) x();\n}\n"
    fixed, notes, refused = ln.repair(rust, _decls(c))
    assert fixed == rust and notes == [] and refused == ["Q"]
