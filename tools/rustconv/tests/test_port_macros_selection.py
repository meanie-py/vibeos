"""port macros: which C macros/header functions the stage takes (port._called_macros,
port._owned_by_header_units)."""

from rustconv.local_macros import CMacro
from rustconv.port import _called_macros, _owned_by_header_units


def _obj(name, body="S_OK", where="m/d3dx_helpers.c:39"):
    return CMacro(name=name, params=None, body=body, where=where)


def test_object_like_macro_named_in_a_comment_is_not_called():
    defs = {"D3D_OK": _obj("D3D_OK")}
    texts = ["//      * still expect D3D_OK (see tests). If the declaration\nlet hr = D3D_OK;\n"]
    assert _called_macros({"D3D_OK"}, defs, texts) == set()


def test_object_like_macro_called_in_code_is_called():
    defs = {"SpInfFindFirstLine": _obj("SpInfFindFirstLine", body="SetupFindFirstLineW")}
    texts = ["let ok = SpInfFindFirstLine(inf, sect, key, ctx);"]
    assert _called_macros({"SpInfFindFirstLine"}, defs, texts) == {"SpInfFindFirstLine"}


def test_function_like_and_header_functions_always_taken():
    defs = {
        "NUM": CMacro(name="NUM", params=("x",), body="(x)", where="m/a.h:1"),
        "inl": CMacro(name="inl", params=None, body="static inline int inl(void){return 0;}",
                      where="m/a.h:2", kind="fn"),
    }
    assert _called_macros({"NUM", "inl"}, defs, [""]) == {"NUM", "inl"}


def test_header_function_of_an_adopted_unit_is_the_units():
    macros = {
        "stb_compress_bc4_block": CMacro(
            name="stb_compress_bc4_block", params=None, body="...", where="m/stb_dxt.h:627", kind="fn"
        ),
        "SET_D3D_STATE_": CMacro(name="SET_D3D_STATE_", params=("m",), body="m", where="m/p.h:349"),
        "is_pow2": CMacro(name="is_pow2", params=None, body="...", where="m/other.h:5", kind="fn"),
    }
    assert _owned_by_header_units(macros, {"m/stb_dxt.h"}) == ["stb_compress_bc4_block"]


def test_vtbl_slot_call_in_a_macro_is_unwrapped():
    from rustconv.local_macros import com_vtbl_slot_calls

    body = "((*(*$manager).lpVtbl).$method)($manager $(, $arg)*)"
    assert com_vtbl_slot_calls(body) == (
        "((*(*$manager).lpVtbl).$method.unwrap_unchecked())($manager $(, $arg)*)"
    )
    done = "((*(*$m).lpVtbl).Release.unwrap_unchecked())($m)"
    assert com_vtbl_slot_calls(done) == done
