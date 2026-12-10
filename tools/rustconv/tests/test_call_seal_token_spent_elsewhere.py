"""A callee unsealed by hand at its own site, with its token spent on another call.

inetcomm's MimeBody_SetDisplayName (and five hnetcfg FIXME stubs) came back as

    let This = impl_from_IMimeBody(iface);                       // by NAME
    FIXME!("..", This, __RUSTCONV_CALL_0000__(pszDisplay));      // the token

The C's second call is `debugstr_a(pszDisplay)`, which the debug-macro strip never sealed. The
one token appears exactly once, so the envelope passed and unsealing gave
`impl_from_IMimeBody(pszDisplay)`. With every token for a callee present, a literal call of
it is one call more than the C makes.
"""

from __future__ import annotations

import pytest

from rustconv.call_seal import CallSealError, SealedCall, SealedCalls, unseal_calls


def _sealed(*names: str) -> SealedCalls:
    calls = tuple(
        SealedCall(f"__RUSTCONV_CALL_{i:04d}__", name, False, 1) for i, name in enumerate(names)
    )
    return SealedCalls("", calls)


def test_token_spent_on_another_call_is_rejected():
    rust = (
        "fn f(iface: *mut I, psz: *const i8) {\n"
        "    let This = impl_from_IMimeBody(iface);\n"
        "    FIXME!(\"%p %s\", This, __RUSTCONV_CALL_0000__(psz));\n}"
    )
    with pytest.raises(CallSealError, match="also written by NAME.*impl_from_IMimeBody"):
        unseal_calls(rust, _sealed("impl_from_IMimeBody"))


def test_method_and_definition_spellings_are_not_calls():
    rust = (
        "fn f(o: *mut I) {\n    let a = __RUSTCONV_CALL_0000__(o);\n"
        "    (*o).Release(o);\n    x::Release(o);\n}"
    )
    assert "Release(o);\n    (*o).Release" in unseal_calls(rust, _sealed("Release"))
