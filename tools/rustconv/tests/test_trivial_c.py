"""Deterministic trivial-C-body lowering (the $0, no-LLM path).

The accept tests are the cheap half. The NEAR-MISS tests are the point: every one
of them is a body that *looks* like an accepted shape and must come back ``None``.
If a near-miss ever starts being accepted, a wrong body ships with no cost signal
and no reviewer, which is strictly worse than paying for the translation.
"""

import pytest

from rustconv.callgraph import FunctionDep
from rustconv.trivial_c import (
    TrivialLoweringError,
    _lower_constant_expression,
    lower_trivial_c_function,
    lower_trivial_c_functions,
    verify_trivial_lowering,
)


def dep(body: str, *, name: str, ret: str = "DWORD", params=(), static=False, cpp_class=None):
    return FunctionDep(
        name=name,
        body_text=body,
        return_type=ret,
        params=list(params),
        is_static=static,
        cpp_class=cpp_class,
    )


def lower(body: str, keep_diagnostics: bool = False, **kwargs):
    return lower_trivial_c_function(dep(body, **kwargs), keep_diagnostics=keep_diagnostics)


# --------------------------------------------------------------------------- #
# shape 1 — constant-returning stub
# --------------------------------------------------------------------------- #


def test_symbolic_constant_return_is_lowered_verbatim():
    result = lower(
        "DWORD WINAPI Stub(void)\n{\n    return ERROR_CALL_NOT_IMPLEMENTED;\n}",
        name="Stub",
        params=[("void", "")],
    )
    assert result is not None
    assert result.shape == "constant_return"
    assert "#[no_mangle]" in result.rust
    assert 'pub unsafe extern "system" fn Stub() -> DWORD' in result.rust
    assert "ERROR_CALL_NOT_IMPLEMENTED" in result.rust


def test_a_linkage_specifier_after_the_return_type_is_not_the_type():
    """etw.c: `NTSTATUS NTKRNLVISTAAPI NTAPI EtwUnregister(..)`."""
    result = lower(
        "NTSTATUS NTKRNLVISTAAPI NTAPI EtwUnregister(REGHANDLE h)\n{\n"
        "    return STATUS_NOT_IMPLEMENTED;\n}",
        name="EtwUnregister",
        ret="NTSTATUS NTKRNLVISTAAPI",
        params=[("REGHANDLE", "h")],
    )
    assert result is not None
    assert "-> NTSTATUS {" in result.rust and "NTKRNLVISTAAPI" not in result.rust


def test_hex_constant_is_not_rebased_to_decimal():
    result = lower("DWORD WINAPI S(void)\n{\n    return 0x200;\n}", name="S", params=[("void", "")])
    assert result is not None
    assert "0x200" in result.rust
    assert "512" not in result.rust


def test_ntstatus_stub_keeps_the_c_spelling():
    result = lower(
        "NTSTATUS NTAPI Drv(PDEVICE_OBJECT dev)\n{\n    return STATUS_NOT_IMPLEMENTED;\n}",
        name="Drv",
        ret="NTSTATUS",
        params=[("PDEVICE_OBJECT", "dev")],
    )
    assert result is not None
    assert result.rust.endswith("    STATUS_NOT_IMPLEMENTED\n}")
    assert "dev: PDEVICE_OBJECT" in result.rust


def test_bitwise_constant_expression_keeps_both_symbols():
    result = lower(
        "DWORD WINAPI F(void)\n{\n    return FLAG_A | FLAG_B;\n}", name="F", params=[("void", "")]
    )
    assert result is not None
    assert "FLAG_A | FLAG_B" in result.rust


def test_fact_sealed_constant_token_passes_straight_through():
    # A sealed body is just another constant spelling as far as this module is
    # concerned; the harness restores the value after the fact.
    result = lower(
        "DWORD WINAPI F(void)\n{\n    return __RUSTCONV_FACT_0007__;\n}",
        name="F",
        params=[("void", "")],
    )
    assert result is not None
    assert "__RUSTCONV_FACT_0007__" in result.rust


def test_windows_boolean_and_null_spellings_survive_the_oracle():
    # REGRESSION: tree-sitter-c folds `TRUE`/`FALSE`/`NULL`/`nullptr` into
    # dedicated `true`/`false`/`null` nodes while tree-sitter-rust reports the
    # same token as an `identifier`. The oracle caught that asymmetry on
    # wsock32's `DllMain` and refused the lowering; both spellings are now
    # enumerated. Without the fix these four raise TrivialLoweringError.
    for ret, expr in (
        ("BOOL", "TRUE"),
        ("BOOL", "FALSE"),
        ("BOOLEAN", "FALSE"),
        ("PVOID", "NULL"),
    ):
        result = lower(
            f"{ret} WINAPI F(void)\n{{\n    return {expr};\n}}",
            name="F",
            ret=ret,
            params=[("void", "")],
        )
        assert result is not None, (ret, expr)
        assert expr in result.rust


def test_static_c_function_gets_no_no_mangle():
    result = lower(
        "static DWORD Helper(void)\n{\n    return ERROR_SUCCESS;\n}",
        name="Helper",
        params=[("void", "")],
        static=True,
    )
    assert result is not None
    assert "#[no_mangle]" not in result.rust
    assert "pub " not in result.rust


# --------------------------------------------------------------------------- #
# shape 2 — pure forwarder
# --------------------------------------------------------------------------- #


def test_value_returning_forwarder():
    result = lower(
        "INT WINAPI Cpy(AsnAny *dst, AsnAny *src)\n{\n    return asn_any_copy(dst, src);\n}",
        name="Cpy",
        ret="INT",
        params=[("AsnAny *", "dst"), ("AsnAny *", "src")],
    )
    assert result is not None
    assert result.shape == "forwarder"
    assert "asn_any_copy(dst, src)" in result.rust
    assert "dst: *mut AsnAny" in result.rust


def test_void_forwarder_keeps_statement_form():
    result = lower(
        "VOID WINAPI Free(AsnAny *any)\n{\n    asn_any_free(any);\n}",
        name="Free",
        ret="VOID",
        params=[("AsnAny *", "any")],
    )
    assert result is not None
    assert result.shape == "forwarder"
    assert "asn_any_free(any);" in result.rust
    assert "->" not in result.signature


def test_zero_argument_forwarder():
    result = lower(
        "VOID WINAPI Init(void)\n{\n    RealInit();\n}",
        name="Init",
        ret="void",
        params=[("void", "")],
    )
    assert result is not None
    assert "RealInit();" in result.rust


# --------------------------------------------------------------------------- #
# shape 3 — getter / setter
# --------------------------------------------------------------------------- #


def test_getter_through_pointer_parameter():
    result = lower(
        "ULONG NTAPI GetBase(PADAPTER Adapter)\n{\n    return Adapter->IoBase;\n}",
        name="GetBase",
        ret="ULONG",
        params=[("PADAPTER *", "Adapter")],
    )
    assert result is not None
    assert result.shape == "getter"
    assert "(*Adapter).IoBase" in result.rust


def test_setter_through_pointer_parameter():
    result = lower(
        "VOID NTAPI SetMask(PADAPTER Adapter, ULONG Mask)\n{\n"
        "    Adapter->InterruptMask = Mask;\n}",
        name="SetMask",
        ret="VOID",
        params=[("PADAPTER *", "Adapter"), ("ULONG", "Mask")],
    )
    assert result is not None
    assert result.shape == "setter"
    assert "(*Adapter).InterruptMask = Mask;" in result.rust


def test_setter_with_constant_value_keeps_the_spelling():
    result = lower(
        "VOID NTAPI Clear(PADAPTER a)\n{\n    a->Flags = FLAG_NONE;\n}",
        name="Clear",
        ret="VOID",
        params=[("PADAPTER *", "a")],
    )
    assert result is not None
    assert "(*a).Flags = FLAG_NONE;" in result.rust


# --------------------------------------------------------------------------- #
# shape 4 — debug-only / empty
# --------------------------------------------------------------------------- #


def test_empty_void_body():
    result = lower("VOID WINAPI Nop(void)\n{\n}", name="Nop", ret="VOID", params=[("void", "")])
    assert result is not None
    assert result.shape == "empty"
    assert result.rust.endswith("fn Nop() {}")


def test_bare_return_is_an_empty_body():
    result = lower(
        "VOID WINAPI Nop(void)\n{\n    return;\n}", name="Nop", ret="VOID", params=[("void", "")]
    )
    assert result is not None
    assert result.shape == "empty"


def test_debug_only_body_becomes_a_comment_never_a_noop_call():
    # AGENTS.md / field manual 9.65: an out-of-line no-op fn is an optimization
    # barrier that uncloaks ABI mismatches into ud2. The lowering must not emit
    # any call at all.
    result = lower(
        'VOID WINAPI Stub(INT level)\n{\n    FIXME("(%d)\\n", level);\n}',
        name="Stub",
        ret="VOID",
        params=[("INT", "level")],
    )
    assert result is not None
    assert result.shape == "empty"
    assert result.dropped_debug == ('FIXME("(%d)\\n", level);',)
    assert '// FIXME("(%d)\\n", level);' in result.rust
    assert "FIXME(" not in result.rust.replace('// FIXME("(%d)\\n", level);', "")


def test_debug_statement_with_pure_wine_helper_is_dropped():
    result = lower(
        'DWORD WINAPI Stub(LPCSTR s)\n{\n    FIXME("(%s),stub!\\n", debugstr_a(s));\n'
        "    return 0;\n}",
        name="Stub",
        params=[("LPCSTR", "s")],
    )
    assert result is not None
    assert result.shape == "constant_return"
    assert len(result.dropped_debug) == 1
    assert result.rust.rstrip().endswith("0\n}")


def test_bare_unimplemented_macro_is_dropped():
    result = lower(
        "NTSTATUS NTAPI Stub(void)\n{\n    UNIMPLEMENTED;\n    return STATUS_NOT_IMPLEMENTED;\n}",
        name="Stub",
        ret="NTSTATUS",
        params=[("void", "")],
    )
    assert result is not None
    assert result.dropped_debug == ("UNIMPLEMENTED;",)


def test_wine_channel_form_debug_statement_is_dropped():
    result = lower(
        'DWORD WINAPI Stub(void)\n{\n    ERR_(winediag)("nope\\n");\n    return 1;\n}',
        name="Stub",
        params=[("void", "")],
    )
    assert result is not None
    assert result.dropped_debug == ('ERR_(winediag)("nope\\n");',)


def test_multiple_debug_statements_keep_source_order():
    result = lower(
        'VOID WINAPI Stub(void)\n{\n    TRACE("a\\n");\n    WARN("b\\n");\n}',
        name="Stub",
        ret="VOID",
        params=[("void", "")],
    )
    assert result is not None
    assert result.dropped_debug == ('TRACE("a\\n");', 'WARN("b\\n");')


# --------------------------------------------------------------------------- #
# NEAR MISSES — every one of these MUST be None
# --------------------------------------------------------------------------- #


def test_forwarder_with_a_cast_on_one_argument_is_rejected():
    assert (
        lower(
            "INT WINAPI F(AsnAny *dst, AsnAny *src)\n{\n    return copy((PVOID)dst, src);\n}",
            name="F",
            ret="INT",
            params=[("AsnAny *", "dst"), ("AsnAny *", "src")],
        )
        is None
    )


def test_forwarder_with_reordered_arguments_is_rejected():
    assert (
        lower(
            "INT WINAPI F(AsnAny *dst, AsnAny *src)\n{\n    return copy(src, dst);\n}",
            name="F",
            ret="INT",
            params=[("AsnAny *", "dst"), ("AsnAny *", "src")],
        )
        is None
    )


def test_forwarder_with_a_literal_substituted_for_a_parameter_is_rejected():
    assert (
        lower(
            "INT WINAPI F(AsnAny *dst, DWORD flags)\n{\n    return copy(dst, 0);\n}",
            name="F",
            ret="INT",
            params=[("AsnAny *", "dst"), ("DWORD", "flags")],
        )
        is None
    )


def test_forwarder_with_a_dropped_argument_is_rejected():
    assert (
        lower(
            "INT WINAPI F(AsnAny *dst, DWORD flags)\n{\n    return copy(dst);\n}",
            name="F",
            ret="INT",
            params=[("AsnAny *", "dst"), ("DWORD", "flags")],
        )
        is None
    )


def test_forwarder_with_an_address_of_argument_is_rejected():
    assert (
        lower(
            "INT WINAPI F(DWORD n)\n{\n    return copy(&n);\n}",
            name="F",
            ret="INT",
            params=[("DWORD", "n")],
        )
        is None
    )


def test_forwarder_with_a_nested_call_argument_is_rejected():
    # `HeapAlloc(GetProcessHeap(), 0, n)` is the shape that dominates the real
    # allocator wrappers — it is NOT an identity forwarder.
    assert (
        lower(
            "PVOID WINAPI Alloc(DWORD n)\n{\n    return HeapAlloc(GetProcessHeap(), 0, n);\n}",
            name="Alloc",
            ret="PVOID",
            params=[("DWORD", "n")],
        )
        is None
    )


def test_forwarder_with_an_extra_statement_is_rejected():
    assert (
        lower(
            "INT WINAPI F(AsnAny *dst)\n{\n    dst->len = 0;\n    return copy(dst);\n}",
            name="F",
            ret="INT",
            params=[("AsnAny *", "dst")],
        )
        is None
    )


def test_self_recursive_forwarder_is_rejected():
    assert (
        lower(
            "INT WINAPI F(DWORD n)\n{\n    return F(n);\n}",
            name="F",
            ret="INT",
            params=[("DWORD", "n")],
        )
        is None
    )


def test_getter_with_pointer_arithmetic_is_rejected():
    assert (
        lower(
            "ULONG NTAPI G(PADAPTER a)\n{\n    return (a + 1)->IoBase;\n}",
            name="G",
            ret="ULONG",
            params=[("PADAPTER *", "a")],
        )
        is None
    )


def test_getter_with_an_offset_expression_is_rejected():
    assert (
        lower(
            "ULONG NTAPI G(PADAPTER a)\n{\n    return a->IoBase + R_IS;\n}",
            name="G",
            ret="ULONG",
            params=[("PADAPTER *", "a")],
        )
        is None
    )


def test_chained_member_getter_is_rejected():
    assert (
        lower(
            "ULONG NTAPI G(PADAPTER a)\n{\n    return a->Inner->IoBase;\n}",
            name="G",
            ret="ULONG",
            params=[("PADAPTER *", "a")],
        )
        is None
    )


def test_getter_on_a_double_pointer_parameter_is_rejected():
    assert (
        lower(
            "ULONG NTAPI G(PADAPTER *a)\n{\n    return a->IoBase;\n}",
            name="G",
            ret="ULONG",
            params=[("PADAPTER * *", "a")],
        )
        is None
    )


def test_getter_on_a_non_parameter_base_is_rejected():
    assert (
        lower(
            "ULONG NTAPI G(void)\n{\n    return GlobalAdapter->IoBase;\n}",
            name="G",
            ret="ULONG",
            params=[("void", "")],
        )
        is None
    )


def test_debug_statement_with_a_side_effecting_argument_is_rejected():
    assert (
        lower(
            'VOID WINAPI Stub(INT i)\n{\n    FIXME("(%d)\\n", i++);\n}',
            name="Stub",
            ret="VOID",
            params=[("INT", "i")],
        )
        is None
    )


def test_debug_statement_calling_an_unknown_helper_is_rejected():
    assert (
        lower(
            'VOID WINAPI Stub(INT i)\n{\n    FIXME("(%d)\\n", Compute(i));\n}',
            name="Stub",
            ret="VOID",
            params=[("INT", "i")],
        )
        is None
    )


def test_debug_statement_with_an_assignment_argument_is_rejected():
    assert (
        lower(
            'VOID WINAPI Stub(INT i)\n{\n    FIXME("(%d)\\n", i = 3);\n}',
            name="Stub",
            ret="VOID",
            params=[("INT", "i")],
        )
        is None
    )


def test_arithmetic_constant_expression_is_never_folded():
    # The whole point: `38 + 1` must not silently become `39`. C promotes to int
    # and truncates; Rust evaluates in the return type. We cannot prove those
    # agree, so this stays on the paid path.
    result = lower(
        "DWORD WINAPI F(void)\n{\n    return 38 + 1;\n}", name="F", params=[("void", "")]
    )
    assert result is None


def test_shift_and_subtraction_constants_are_rejected():
    for expr in ("1 << 3", "0 - 1", "MAX / 2", "A * B", "A % B"):
        assert _lower_constant_expression(expr) is None


def test_bitwise_constants_are_accepted_and_verbatim():
    assert _lower_constant_expression("FLAG_A|FLAG_B") == "FLAG_A|FLAG_B"
    assert _lower_constant_expression("~0") == "!0"
    assert _lower_constant_expression("(A | B) & C") == "(A | B) & C"
    assert _lower_constant_expression("A |") is None
    assert _lower_constant_expression("(A") is None


def test_cast_in_a_returned_constant_is_rejected():
    assert lower("DWORD WINAPI F(void)\n{\n    return (DWORD)-1;\n}", name="F") is None


def test_integer_literal_returned_from_a_pointer_typed_function_is_rejected():
    # `return 0;` from an HRASCONN-returning C function needs null_mut(), which
    # is an interpretation of the constant, not a transliteration of it.
    assert (
        lower(
            "PVOID WINAPI F(void)\n{\n    return 0;\n}",
            name="F",
            ret="PVOID *",
            params=[("void", "")],
        )
        is None
    )


def test_empty_body_in_a_value_returning_function_is_rejected():
    assert lower("DWORD WINAPI F(void)\n{\n}", name="F", params=[("void", "")]) is None


def test_string_literal_body_is_rejected():
    assert (
        lower(
            'LPCSTR WINAPI F(void)\n{\n    return "hello";\n}',
            name="F",
            ret="LPCSTR",
            params=[("void", "")],
        )
        is None
    )


def test_variadic_function_is_rejected():
    # The scanner silently drops `...` from params; a Rust definition of a
    # C-variadic needs nightly, so the head text is the only reliable signal.
    assert (
        lower(
            'VOID __cdecl Log(INT level, LPSTR format, ...)\n{\n    FIXME("(%d)\\n", level);\n}',
            name="Log",
            ret="VOID",
            params=[("INT", "level"), ("LPSTR", "format")],
        )
        is None
    )


def test_knr_definition_is_rejected():
    assert (
        lower(
            "int f(a, b)\n    int a;\n    int b;\n{\n    return 0;\n}",
            name="f",
            ret="int",
            params=[("int", "a"), ("int", "b")],
        )
        is None
    )


def test_array_parameter_is_rejected():
    assert (
        lower(
            "int f(char *argv[])\n{\n    return 0;\n}",
            name="f",
            ret="int",
            params=[("char *", "argv")],
        )
        is None
    )


def test_function_pointer_parameter_is_rejected():
    assert (
        lower(
            "int f(int (*cmp)(int, int))\n{\n    return 0;\n}",
            name="f",
            ret="int",
            params=[("int", "cmp")],
        )
        is None
    )


def test_control_flow_body_is_rejected():
    assert (
        lower(
            "DWORD WINAPI F(DWORD n)\n{\n    if (n) return 1;\n    return 0;\n}",
            name="F",
            params=[("DWORD", "n")],
        )
        is None
    )


def test_out_parameter_write_is_rejected():
    # Deliberate non-shape: a #[no_mangle] output-pointer write owes a
    # write_volatile (captures(none)), which is not a transliteration.
    assert (
        lower(
            "DWORD WINAPI F(DWORD *n)\n{\n    *n = 0;\n    return 0;\n}",
            name="F",
            params=[("DWORD *", "n")],
        )
        is None
    )


def test_parameter_return_requires_identical_type_spellings():
    assert (
        lower(
            "HWND WINAPI F(HWND h)\n{\n    return h;\n}",
            name="F",
            ret="HWND",
            params=[("HWND", "h")],
        )
        is not None
    )
    assert (
        lower("DWORD WINAPI F(HWND h)\n{\n    return h;\n}", name="F", params=[("HWND", "h")])
        is None
    )


def test_cpp_method_is_left_to_the_com_pipeline():
    assert (
        lower(
            "HRESULT CFoo::Bar(void)\n{\n    return E_NOTIMPL;\n}",
            name="CFoo_Bar",
            ret="HRESULT",
            params=[("void", "")],
            cpp_class="CFoo",
        )
        is None
    )


def test_unnamed_parameter_blocks_forwarder_identity_but_not_a_constant_stub():
    unnamed = [("DWORD", "")]
    assert (
        lower("VOID WINAPI F(DWORD)\n{\n    Real();\n}", name="F", ret="VOID", params=unnamed)
        is None
    )
    stub = lower("DWORD WINAPI F(DWORD)\n{\n    return 0;\n}", name="F", params=unnamed)
    assert stub is not None
    assert "_: DWORD" in stub.rust


# --------------------------------------------------------------------------- #
# the safety net itself
# --------------------------------------------------------------------------- #


def test_every_accepted_lowering_passes_the_independent_oracle():
    cases = [
        dep(
            "DWORD WINAPI A(void)\n{\n    return ERROR_SUCCESS;\n}",
            name="A",
            params=[("void", "")],
        ),
        dep(
            "INT WINAPI B(AsnAny *dst, AsnAny *src)\n{\n    return copy(dst, src);\n}",
            name="B",
            ret="INT",
            params=[("AsnAny *", "dst"), ("AsnAny *", "src")],
        ),
        dep(
            "ULONG NTAPI C(PADAPTER a)\n{\n    return a->IoBase;\n}",
            name="C",
            ret="ULONG",
            params=[("PADAPTER *", "a")],
        ),
        dep(
            "VOID NTAPI D(PADAPTER a, ULONG m)\n{\n    a->Mask = m;\n}",
            name="D",
            ret="VOID",
            params=[("PADAPTER *", "a"), ("ULONG", "m")],
        ),
        dep(
            'VOID WINAPI E(void)\n{\n    TRACE("x\\n");\n}',
            name="E",
            ret="VOID",
            params=[("void", "")],
        ),
    ]
    lowered = lower_trivial_c_functions(cases)
    assert set(lowered) == {"A", "B", "C", "D", "E"}
    for case in cases:
        assert verify_trivial_lowering(case, lowered[case.name]) == []


def test_c_suffixed_integer_literal_is_rejected():
    # REGRESSION (iphlpapi `return 0L;`): `0L` is not a Rust literal, and emitting
    # `0` would be normalizing a constant. Reject rather than either.
    for expr in ("0L", "1UL", "0xFFul", "2u"):
        assert (
            lower(
                f"DWORD WINAPI F(void)\n{{\n    return {expr};\n}}", name="F", params=[("void", "")]
            )
            is None
        ), expr


def test_rust_keyword_parameter_names_are_raw_escaped():
    # REGRESSION (rpcrt4 `RpcMgmtSetAuthorizationFn(... fn)`): a bare `fn: T`
    # opens a nested item and silently changes the signature's ARITY.
    result = lower(
        "BOOL WINAPI F(TAGTYPE type, BOOL ref, PVOID fn)\n{\n    return Real(type, ref, fn);\n}",
        name="F",
        ret="BOOL",
        params=[("TAGTYPE", "type"), ("BOOL", "ref"), ("PVOID", "fn")],
    )
    assert result is not None
    assert "r#type: TAGTYPE" in result.rust
    assert "Real(r#type, r#ref, r#fn)" in result.rust


def test_unrawable_keyword_parameter_is_rejected():
    for name in ("self", "crate", "super", "Self"):
        assert (
            lower(
                f"DWORD WINAPI F(PVOID {name})\n{{\n    return 0;\n}}",
                name="F",
                params=[("PVOID", name)],
            )
            is None
        ), name


def test_cxx_this_parameter_getter_lowers():
    # REGRESSION (msvcrt/concurrency.c): the C grammar reports `this` as a keyword
    # node, not an identifier, so the oracle saw an asymmetric sequence.
    result = lower(
        "HRESULT F(err_t *this)\n{\n    return this->hr;\n}",
        name="F",
        ret="HRESULT",
        params=[("err_t *", "this")],
    )
    assert result is not None
    assert "(*this).hr" in result.rust


def test_unmappable_return_type_is_rejected():
    # REGRESSION (dbghelp `static struct module* f(..)`): the scanner recovers the
    # return type as the bare spelling `*`, which renders as `-> *mut `.
    assert (
        lower(
            "static struct module* f(struct process* pcs)\n{\n    return NULL;\n}",
            name="f",
            ret="*",
            params=[("struct process*", "pcs")],
            static=True,
        )
        is None
    )


def test_unmappable_parameter_type_is_rejected():
    assert (
        lower(
            "DWORD WINAPI F(unsigned long long n)\n{\n    return 0;\n}",
            name="F",
            params=[("unsigned long long", "n")],
        )
        is None
    )


def test_oracle_rejects_a_folded_constant():
    case = dep("DWORD WINAPI F(void)\n{\n    return 0x200;\n}", name="F", params=[("void", "")])
    good = lower_trivial_c_function(case)
    assert good is not None
    tampered = type(good)(
        good.name, good.shape, good.signature, good.rust.replace("0x200", "512"), ()
    )
    findings = verify_trivial_lowering(case, tampered)
    assert any("constants lost" in item for item in findings)
    assert any("constants invented" in item for item in findings)


def test_oracle_rejects_reordered_forwarder_arguments():
    case = dep(
        "INT WINAPI F(AsnAny *dst, AsnAny *src)\n{\n    return copy(dst, src);\n}",
        name="F",
        ret="INT",
        params=[("AsnAny *", "dst"), ("AsnAny *", "src")],
    )
    good = lower_trivial_c_function(case)
    assert good is not None
    swapped = good.rust.replace("copy(dst, src)", "copy(src, dst)")
    tampered = type(good)(good.name, good.shape, good.signature, swapped, ())
    assert any(
        "identifier sequence differs" in item for item in verify_trivial_lowering(case, tampered)
    )


def test_oracle_rejects_an_injected_branch():
    case = dep(
        "DWORD WINAPI F(void)\n{\n    return ERROR_SUCCESS;\n}", name="F", params=[("void", "")]
    )
    good = lower_trivial_c_function(case)
    assert good is not None
    branched = good.rust.replace(
        "    ERROR_SUCCESS\n", "    if true { ERROR_SUCCESS } else { ERROR_SUCCESS }\n"
    )
    tampered = type(good)(good.name, good.shape, good.signature, branched, ())
    assert any("not control-free" in item for item in verify_trivial_lowering(case, tampered))


def test_oracle_rejects_a_dropped_call():
    case = dep(
        "VOID WINAPI F(AsnAny *any)\n{\n    free_any(any);\n}",
        name="F",
        ret="VOID",
        params=[("AsnAny *", "any")],
    )
    good = lower_trivial_c_function(case)
    assert good is not None
    tampered = type(good)(
        good.name, good.shape, good.signature, good.rust.replace("free_any(any);", ""), ()
    )
    findings = verify_trivial_lowering(case, tampered)
    assert any("calls count differs" in item for item in findings)


def test_matcher_oracle_disagreement_fails_loud(monkeypatch):
    import rustconv.trivial_c as trivial_c

    monkeypatch.setattr(trivial_c, "_member", lambda base, op, field: f"(*{base}).Wrong{field}")
    case = dep(
        "ULONG NTAPI G(PADAPTER a)\n{\n    return a->IoBase;\n}",
        name="G",
        ret="ULONG",
        params=[("PADAPTER *", "a")],
    )
    with pytest.raises(TrivialLoweringError, match="failed its own oracle"):
        trivial_c.lower_trivial_c_function(case)


def test_kept_diagnostic_is_re_emitted_as_the_crates_macro():
    result = lower(
        'DWORD WINAPI Stub(INT level)\n{\n    ERR("bad  level %d\\n", level);\n    return 0;\n}',
        name="Stub",
        params=[("INT", "level")],
        keep_diagnostics=True,
    )
    assert result is not None
    assert result.shape == "constant_return"
    # Raw, so the format string's double space survives.
    assert 'ERR!("bad  level %d\\n", level);' in result.rust
    assert "// ERR" not in result.rust


def test_a_kept_diagnostic_raw_escapes_a_keyword_parameter():
    # dbgeng debugcontrol_SetTextMacro: the parameter `macro` is `r#macro` in the signature,
    # and the verbatim FIXME argument must say so too or the crate does not parse.
    result = lower(
        'DWORD WINAPI Stub(INT macro)\n{\n    ERR("macro type %d\\n", macro);\n    return 0;\n}',
        name="Stub",
        params=[("INT", "macro")],
        keep_diagnostics=True,
    )
    assert result is not None
    assert 'ERR!("macro type %d\\n", r#macro);' in result.rust
    from rustconv.trivial_c import _escape_keyword_identifiers

    assert _escape_keyword_identifiers("f(self)") is None
    assert _escape_keyword_identifiers("'a', \"type\", type") == "'a', \"type\", r#type"


def test_a_kept_diagnostic_with_c_only_syntax_goes_to_the_model():
    # inseng DllInstall: `FIXME("(%s, %s): stub\\n", bInstall ? "TRUE" : "FALSE", ..)`.
    for arg in ("b ? 1 : 0", "p->x", "sizeof(b)"):
        body = f'DWORD WINAPI Stub(INT b)\n{{\n    ERR("%d\\n", {arg});\n    return 0;\n}}'
        assert lower(body, name="Stub", params=[("INT", "b")], keep_diagnostics=True) is None, arg
    # ... but a `?` inside the format string is just text.
    ok = lower(
        'DWORD WINAPI Stub(INT b)\n{\n    ERR("what? %d\\n", b);\n    return 0;\n}',
        name="Stub",
        params=[("INT", "b")],
        keep_diagnostics=True,
    )
    assert ok is not None and 'ERR!("what? %d\\n", b);' in ok.rust


def test_kept_diagnostic_calling_a_helper_goes_to_the_model():
    assert (
        lower(
            'DWORD WINAPI Stub(LPCSTR s)\n{\n    WARN("%s\\n", debugstr_a(s));\n    return 0;\n}',
            name="Stub",
            params=[("LPCSTR", "s")],
            keep_diagnostics=True,
        )
        is None
    )


def test_kept_channel_form_goes_to_the_model():
    assert (
        lower(
            'DWORD WINAPI Stub(void)\n{\n    ERR_(winediag)("nope\\n");\n    return 1;\n}',
            name="Stub",
            keep_diagnostics=True,
        )
        is None
    )


def test_trace_is_still_dropped_when_diagnostics_are_kept():
    result = lower(
        'VOID WINAPI Stub(INT level)\n{\n    TRACE("(%d)\\n", level);\n}',
        name="Stub",
        ret="VOID",
        params=[("INT", "level")],
        keep_diagnostics=True,
    )
    assert result is not None
    assert '// TRACE("(%d)\\n", level);' in result.rust


def test_containing_record_helper_lowers_for_free():
    # mshtml: 36 `impl_from_IFoo` helpers were bought (or hand-written) because no shape
    # covered the Wine COM container-of idiom.
    result = lower(
        "static inline HTMLAreaElement *impl_from_IHTMLAreaElement(IHTMLAreaElement *iface)\n"
        "{\n    return CONTAINING_RECORD(iface, HTMLAreaElement, IHTMLAreaElement_iface);\n}",
        name="impl_from_IHTMLAreaElement",
        ret="HTMLAreaElement *",
        params=[("IHTMLAreaElement *", "iface")],
    )
    assert result is not None and result.shape == "container_of"
    assert (
        "(iface as *mut u8).sub(core::mem::offset_of!(HTMLAreaElement, IHTMLAreaElement_iface))"
        " as *mut HTMLAreaElement"
    ) in result.rust


def test_containing_record_through_a_nested_field():
    result = lower(
        "static inline HTMLAreaElement *f(HTMLDOMNode *iface)\n"
        "{\n    return CONTAINING_RECORD(iface, HTMLAreaElement, element.node);\n}",
        name="f",
        ret="HTMLAreaElement *",
        params=[("HTMLDOMNode *", "iface")],
    )
    assert result is not None
    assert "offset_of!(HTMLAreaElement, element.node)) as *mut HTMLAreaElement" in result.rust


@pytest.mark.parametrize(
    ("ret", "ptr_type", "body"),
    [
        # the record type is not what the function returns: a cast the C implies
        ("IUnknown *", "IFoo *", "CONTAINING_RECORD(iface, Foo, IFoo_iface)"),
        # a typedef'd pointer return: `T *` is not provable from the spelling
        ("PFOO", "IFoo *", "CONTAINING_RECORD(iface, Foo, IFoo_iface)"),
        # the address is not a pointer parameter
        ("Foo *", "IFoo *", "CONTAINING_RECORD(other, Foo, IFoo_iface)"),
        ("Foo *", "ULONG", "CONTAINING_RECORD(iface, Foo, IFoo_iface)"),
        # an indexed member is outside offset_of!
        ("Foo *", "IFoo *", "CONTAINING_RECORD(iface, Foo, slots[0])"),
        # anything extra in the body
        ("Foo *", "IFoo *", "CONTAINING_RECORD(iface + 1, Foo, IFoo_iface)"),
    ],
)
def test_containing_record_outside_the_proof_pays_the_model(ret, ptr_type, body):
    source = f"static {ret} f({ptr_type} iface)\n{{\n    return {body};\n}}"
    assert lower(source, name="f", ret=ret, params=[(ptr_type, "iface")]) is None


@pytest.mark.parametrize(
    ("good", "bad"),
    [
        ("IHTMLAreaElement_iface))", "IHTMLOther_iface))"),  # wrong field
        ("offset_of!(HTMLAreaElement,", "offset_of!(HTMLOther,"),  # wrong record in offset_of
        ("(iface as *mut u8)", "(other as *mut u8)"),  # wrong pointer
    ],
)
def test_the_oracle_still_sees_through_the_container_of_fold(good, bad):
    # The verifier folds the expansion to one call; that fold must not blind it.
    from dataclasses import replace

    source = (
        "static inline HTMLAreaElement *impl_from_IHTMLAreaElement(IHTMLAreaElement *iface)\n"
        "{\n    return CONTAINING_RECORD(iface, HTMLAreaElement, IHTMLAreaElement_iface);\n}"
    )
    kwargs = dict(name="impl_from_IHTMLAreaElement", ret="HTMLAreaElement *")
    result = lower(source, params=[("IHTMLAreaElement *", "iface")], **kwargs)
    assert result is not None and good in result.rust
    mutant = replace(result, rust=result.rust.replace(good, bad))
    c_dep = dep(source, params=[("IHTMLAreaElement *", "iface")], **kwargs)
    assert verify_trivial_lowering(c_dep, mutant)


# --------------------------------------------------------------------------- #
# DbgPrint is an exported call that prints in every build, never a debug macro
# --------------------------------------------------------------------------- #


def test_an_unconditional_dbgprint_is_kept_as_a_call_not_dropped():
    # verifier.dll's unload callback: the whole body is one DbgPrint. It used to lower
    # to `// DbgPrint(...)`, deleting output every build prints.
    result = lower(
        'VOID NTAPI Cb(PWSTR DllName)\n{\n    DbgPrint("RVRF: unloading %ws\\n", DllName);\n}',
        name="Cb",
        ret="VOID",
        params=[("PWSTR", "DllName")],
    )
    assert result is not None
    assert 'DbgPrint(c"RVRF: unloading %ws\\n".as_ptr(), DllName);' in result.rust
    assert "// DbgPrint" not in result.rust


def test_a_comma_inside_the_dbgprint_format_is_not_an_argument_separator():
    # The call-args splitter must respect string literals. A quote-blind splitter of the
    # same name later in the module once shadowed it and cut the format at its comma.
    result = lower(
        'VOID NTAPI Cb(PWSTR DllName)\n{\n    DbgPrint("a, b: %ws\\n", DllName);\n}',
        name="Cb",
        ret="VOID",
        params=[("PWSTR", "DllName")],
    )
    assert result is not None
    assert 'DbgPrint(c"a, b: %ws\\n".as_ptr(), DllName);' in result.rust


def test_dbgprint_function_name_renders_as_this_functions_name():
    # activeds' stubs: `DbgPrint("...%s...", __FUNCTION__); return E_NOTIMPL;`
    result = lower(
        "HRESULT WINAPI ADsStub(void)\n{\n"
        '    DbgPrint("ACTIVEDS: %s is unimplemented\\n", __FUNCTION__);\n'
        "    return E_NOTIMPL;\n}",
        name="ADsStub",
        ret="HRESULT",
        params=[("void", "")],
    )
    assert result is not None
    assert 'DbgPrint(c"ACTIVEDS: %s is unimplemented\\n".as_ptr(), c"ADsStub".as_ptr());' in (
        result.rust
    )


def test_dbgprintex_keeps_its_component_and_level():
    result = lower(
        'VOID Note(void)\n{\n    DbgPrintEx(DPFLTR_IHVDRIVER_ID, DPFLTR_ERROR_LEVEL, "x\\n");\n}',
        name="Note",
        ret="VOID",
        params=[("void", "")],
    )
    assert result is not None
    assert 'DbgPrintEx(DPFLTR_IHVDRIVER_ID, DPFLTR_ERROR_LEVEL, c"x\\n".as_ptr());' in (result.rust)


def test_a_dbgprint_the_lowering_cannot_spell_exactly_pays_instead_of_dropping():
    # A format pasted from a macro and a literal, a member access, a hex escape: none
    # has an exact $0 spelling, so the body goes to the model -- it is never deleted.
    for stmt in (
        'DbgPrint(PREFIX ": x\\n");',
        'DbgPrint("%p\\n", p->Field);',
        'DbgPrint("\\x41\\n");',
    ):
        assert (
            lower(
                "VOID F(PVOID p)\n{\n    " + stmt + "\n}",
                name="F",
                ret="VOID",
                params=[("PVOID", "p")],
            )
            is None
        ), stmt
