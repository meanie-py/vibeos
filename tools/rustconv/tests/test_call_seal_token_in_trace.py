"""A sealed call token moved onto a debug trace's argument is a permutation no count sees.

ieframe's `InternetExplorer_GetProperty`: the C is `This = impl_from_IWebBrowser2(iface);`
plus a FIXME whose argument is `debugstr_w(szProperty)`. The FIXME is stripped before
sealing, but the c2rust anchor still carries it, and Haiku wrote the real site by NAME and
put the token on the trace slot. One token, once, arity 1 on both sides: accepted, and the
unsealed trace read `impl_from_IWebBrowser2(szProperty)`. 17 ieframe bodies shipped that.
"""

from __future__ import annotations

import pytest

from rustconv.call_seal import CallSealError, SealedCall, SealedCalls, unseal_calls


def _sealed(*names: str) -> SealedCalls:
    calls = tuple(
        SealedCall(f"__RUSTCONV_CALL_{i:04d}__", name, False, 1) for i, name in enumerate(names)
    )
    return SealedCalls("", calls)


def test_token_on_a_ros_dbg_log_argument_is_rejected():
    rust = (
        "fn f(iface: P, s: BSTR) { let This = impl_from_IWebBrowser2(iface);"
        " if on { ros_dbg_log(a, b, c, d, 1, fmt, This, __RUSTCONV_CALL_0000__(s as *const WCHAR)); } }"
    )
    with pytest.raises(CallSealError, match="debug trace"):
        unseal_calls(rust, _sealed("impl_from_IWebBrowser2"))


def test_token_on_a_trace_macro_argument_is_rejected():
    rust = 'fn f(iface: P, s: BSTR) { let This = g(iface); FIXME!("%s", __RUSTCONV_CALL_0000__(s)); }'
    with pytest.raises(CallSealError, match="debug trace"):
        unseal_calls(rust, _sealed("g"))


def test_a_trace_beside_the_real_token_site_is_fine():
    rust = 'fn f(iface: P) { let This = __RUSTCONV_CALL_0000__(iface); TRACE!("%p", This); }'
    assert "impl_from_X(iface)" in unseal_calls(rust, _sealed("impl_from_X"))
