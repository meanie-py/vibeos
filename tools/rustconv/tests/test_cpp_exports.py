# ruff: noqa: E501 -- SPEC holds framedyn.spec lines verbatim
"""cpp_exports: a C++ module's .spec exports of class members become Rust export shims."""

from __future__ import annotations

import re

import pytest

from rustconv import cpp_exports as ce
from rustconv.cpp_model import ClassModel, FreeFunc, Method, ModuleModel, Param

SPEC = """
# **************** x86 exports ****************
@ thiscall -arch=i386 ?AllocBuffer@CHString@@IAEXH@Z(long) _ZN8CHString11AllocBufferEi
@ thiscall -arch=i386 ?Left@CHString@@QBE?AV1@H@Z(ptr long) _ZNK8CHString4LeftEi
@ stdcall -arch=i386 ?Release@CHString@@KGXPAUCHStringData@@@Z(ptr) _ZN8CHString7ReleaseEP12CHStringData@4
@ stdcall -arch=i386 ??H@YG?AVCHString@@ABV0@0@Z(ptr ptr) _ZplRK8CHStringS1_
@ thiscall -arch=i386 ??0CHString@@QAE@XZ() _ZN8CHStringC1Ev
@ thiscall -arch=i386 ?Flush@Provider@@MAEXXZ() _ZN8Provider5FlushEv
# **************** win64 exports ****************
@ thiscall -arch=win64 ?AllocBuffer@CHString@@IEAAXH@Z(long) _ZN8CHString11AllocBufferEi
@ thiscall -arch=win64 ?Left@CHString@@QEBA?AV1@H@Z(ptr long) _ZNK8CHString4LeftEi
@ stdcall -arch=win64 ?Release@CHString@@KAXPEAUCHStringData@@@Z(ptr) _ZN8CHString7ReleaseEP12CHStringData
@ stdcall -arch=win64 ??H@YA?AVCHString@@AEBV0@0@Z(ptr ptr) _ZplRK8CHStringS1_
@ thiscall -arch=win64 ??0CHString@@QEAA@XZ() _ZN8CHStringC1Ev
@ thiscall -arch=win64 ?Flush@Provider@@MEAAXXZ() _ZN8Provider5FlushEv
# **************** arm exports ****************
@ cdecl -arch=arm ?Flush@Provider@@MAAXXZ()
;@ cdecl -arch=arm ??0CAutoEvent@@QAA@XZ()
@ stub -arch=win32 ??0CAutoEvent@@QAE@XZ
"""


def _model() -> ModuleModel:
    """CHString and Provider as clang's i386 AST names them (`mangledName`)."""
    chs = ClassModel("CHString", "CHString", "class", "chstring.cpp")
    chs.methods = [
        Method(
            "CHString",
            "ctor",
            [],
            "void",
            body=("c", 0, 1),
            rust_name="CHString",
            mangled="_ZN8CHStringC2Ev",
        ),
        Method(
            "CHString",
            "ctor",
            [Param("s", "const CHString &")],
            "void",
            body=("c", 0, 1),
            rust_name="CHString__1",
            mangled="_ZN8CHStringC2ERKS_",
        ),
        Method("~CHString", "dtor", [], "void", body=("c", 0, 1), rust_name="__dtor"),
        Method(
            "AllocBuffer",
            "method",
            [Param("nLen", "int")],
            "void",
            body=("c", 0, 1),
            rust_name="AllocBuffer",
            mangled="_ZN8CHString11AllocBufferEi",
        ),
        Method(
            "Left",
            "method",
            [Param("nCount", "int")],
            "CHString",
            const=True,
            body=("c", 0, 1),
            rust_name="Left",
            mangled="_ZNK8CHString4LeftEi",
        ),
        Method(
            "Release",
            "method",
            [Param("pData", "CHStringData *")],
            "void",
            static=True,
            body=("c", 0, 1),
            rust_name="Release__1",
            abi="system",
            mangled="\x01__ZN8CHString7ReleaseEP12CHStringData@4",
        ),
    ]
    prov = ClassModel("Provider", "Provider", "class", "provider.cpp", polymorphic=True)
    prov.methods = [
        Method(
            "Flush",
            "method",
            [],
            "void",
            virtual=True,
            body=("p", 0, 1),
            rust_name="Flush",
            mangled="_ZN8Provider5FlushEv",
        ),
    ]
    m = ModuleModel()
    m.classes = {"CHString": chs, "Provider": prov}
    m.functions = [
        FreeFunc("cxx_operator_plus__4",
                 "CHString WINAPI cxx_operator_plus__4(const CHString& s1, const CHString& s2)",
                 "chstring.cpp", "", mangled="\x01__ZplRK8CHStringS1_@8"),
    ]  # fmt: skip
    return m


def _rust_type(c: str) -> str:
    c = c.replace("const ", "").strip()
    table = {"int": "i32", "CHString &": "*mut CHString", "CHString&": "*mut CHString",
             "CHStringData *": "*mut CHStringData", "CHString": "CHString"}  # fmt: skip
    return table[c]


def _render(model: ModuleModel, spec: str = SPEC) -> str:
    return ce.render(
        model,
        ce.parse_spec(spec),
        params_of=lambda m: [(p.name, _rust_type(p.c_type)) for p in m.params],
        rust_type=_rust_type,
        is_virtual=lambda cls, m: m.virtual,
    )


def test_one_shim_per_symbol_across_the_arch_sections() -> None:
    """`IAEXH` (i386) and `IEAAXH` (win64) are two MSVC names for ONE Itanium symbol; the
    commented and 32-bit-ARM lines export nothing we build, a stub is no member."""
    ex = ce.parse_spec(SPEC)
    assert len(ex) == 6
    assert all(e.arches == {"i386", "amd64", "arm64"} for e in ex)


def test_decorations_and_structor_variants_share_one_key() -> None:
    assert ce.itanium_key("\x01__ZN8CHString7ReleaseEP12CHStringData@4") == (
        "_ZN8CHString7ReleaseEP12CHStringData"
    )
    assert ce.itanium_key("_ZN8CHStringC2ERKS_") == ce.itanium_key("_ZN8CHStringC1ERKS_")


def test_a_member_returned_by_value_takes_the_result_pointer_before_this() -> None:
    """clang: `x86_thiscallcc void @_ZNK8CHString4LeftEi(ptr sret, ptr this, i32)` -- the
    result pointer is the FIRST parameter (ECX on i386), and the callee returns it."""
    out = _render(_model())
    assert (
        '#[export_name = "_ZNK8CHString4LeftEi"]\npub unsafe extern "thiscall" fn __cxx_export_1('
        "__ret: *mut CHString, this: *mut CHString, nCount: i32) -> *mut CHString "
        "{ __ret.write((*this).Left(nCount)); __ret }"
    ) in out


def test_arm64_moves_the_x8_result_pointer_into_place() -> None:
    out = _render(_model())
    assert (
        'core::arch::naked_asm!("mov x2, x1", "mov x1, x0", "mov x0, x8", "b {f}", '
        "f = sym __cxx_export_1__impl)"
    ) in out


def test_i386_stdcall_is_decorated_as_clang_does_without_the_result_pointer() -> None:
    """Rust would decorate `@12` (it counts `__ret`); the C++ symbol is `@8`. It is a
    `global_asm!` alias onto Rust's own symbol: an `export_name` behind LLVM's `\\x01`
    prefix is dropped by rustc from opt-level 1 (framedyn's i386 link found none)."""
    out = _render(_model())
    assert "u{1}" not in out
    assert re.search(r'\.set \\"__ZplRK8CHStringS1_@8\\", ___cxx_export_\d+@12"', out)
    assert re.search(
        r'\.set \\"__ZN8CHString7ReleaseEP12CHStringData@4\\", ___cxx_export_\d+@4"', out
    )
    assert "CHString::Release__1(pData)" in out


def test_an_exported_virtual_is_its_definition_not_a_dispatch() -> None:
    out = _render(_model())
    assert "(*this).Flush__body()" in out


def test_a_complete_object_constructor_binds_to_the_ctor_clang_named_c2() -> None:
    out = _render(_model())
    assert '#[export_name = "_ZN8CHStringC1Ev"]' in out
    assert "(*this).__ctor_0()" in out


def test_an_export_nothing_defines_refuses() -> None:
    spec = SPEC + "@ thiscall -arch=i386 ?Gone@CHString@@QAEXXZ() _ZN8CHString4GoneEv\n"
    with pytest.raises(ce.CppExportError, match="_ZN8CHString4GoneEv"):
        _render(_model(), spec)


def test_the_convention_is_the_members_not_the_specs_label() -> None:
    """framedyn.spec lists the static `__stdcall CHString::Release(CHStringData*)` as
    `thiscall`; the symbol and the callee's stack pop are clang's stdcall ones regardless."""
    spec = (
        "@ thiscall -arch=i386 ?Release@CHString@@KGXPAUCHStringData@@@Z(ptr) "
        "_ZN8CHString7ReleaseEP12CHStringData@4\n"
    )
    out = _render(_model(), spec)
    assert '.set \\"__ZN8CHString7ReleaseEP12CHStringData@4\\", ___cxx_export_0@4"' in out
    assert 'pub unsafe extern "stdcall" fn __cxx_export_0(pData: *mut CHStringData)' in out


def test_references_cross_the_export_as_pointers():
    """`const CHString & operator+=(const CHString &)`: a Rust `&T` in an extern signature
    is E0106 (no lifetime to name); the shim takes and returns pointers and reborrows."""
    m = _model()
    m.classes["CHString"].methods.append(
        Method("operator+=", "operator", [Param("string", "const CHString &")],
               "const CHString &", body=("c", 0, 1), rust_name="op_add_assign__3",
               mangled="_ZN8CHStringpLERKS_"),
    )  # fmt: skip
    spec = "@ thiscall -arch=i386 ??YCHString@@QAEABV0@ABV0@@Z(ptr) _ZN8CHStringpLERKS_\n"
    out = ce.render(
        m,
        ce.parse_spec(spec),
        params_of=lambda x: [(p.name, "&CHString") for p in x.params],
        rust_type=lambda c: "&CHString",
        is_virtual=lambda cls, x: False,
    )
    assert (
        'pub unsafe extern "thiscall" fn __cxx_export_0(this: *mut CHString, '
        "string: *const CHString) -> *const CHString "
        "{ (*this).op_add_assign__3(&*string) as *const CHString }"
    ) in out


def test_a_conversion_operator_returns_the_type_it_is_named_for():
    m = _model()
    m.classes["CHString"].methods.append(
        Method("operator const unsigned short *", "operator", [], "void", body=("c", 0, 1),
               rust_name="op_to_const_unsigned_short", mangled="_ZNK8CHStringcvPKtEv"),
    )  # fmt: skip
    spec = "@ thiscall -arch=i386 ??BCHString@@QBEPBGXZ() _ZNK8CHStringcvPKtEv\n"
    out = ce.render(
        m,
        ce.parse_spec(spec),
        params_of=lambda x: [],
        rust_type=lambda c: {"const unsigned short *": "*const u16"}[c],
        is_virtual=lambda cls, x: False,
    )
    assert "(this: *mut CHString) -> *const u16 { (*this).op_to_const_unsigned_short() }" in out


def test_a_variadic_member_is_cdecl_on_i386():
    m = _model()
    m.classes["CHString"].methods.append(
        Method("Format", "method", [Param("lpszFormat", "LPCWSTR")], "void", body=("c", 0, 1),
               rust_name="Format__1", mangled="_ZN8CHString6FormatEPKtz", variadic=True),
    )  # fmt: skip
    spec = "@ cdecl -arch=i386 ?Format@CHString@@QAAXPBGZZ() _ZN8CHString6FormatEPKtz\n"
    out = ce.render(
        m,
        ce.parse_spec(spec),
        params_of=lambda x: [(p.name, "LPCWSTR") for p in x.params],
        rust_type=lambda c: c,
        is_virtual=lambda cls, x: False,
    )
    assert "thiscall" not in out
    assert 'extern "C" fn __cxx_export_0(this: *mut CHString, lpszFormat: LPCWSTR)' in out


def test_a_winapi_free_function_is_declared_stdcall_where_the_shim_calls_it():
    """`CHString WINAPI operator+(..)` is defined `extern "system"`; declared `extern "C"`
    the i386 shim named `_cxx_op_add__4` where the definition is `_cxx_op_add__4@8`."""
    out = _render(_model())
    assert 'extern "system" { fn cxx_operator_plus__4(' in out
    assert 'extern "C" { fn cxx_operator_plus__4(' not in out
