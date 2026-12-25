"""A sealed fact used as a return TYPE is refused, not unsealed.

qmgr's EnumBackgroundCopyJobs_QueryInterface came back `-> __RUSTCONV_FACT_0000__ {`
(the token for `S_OK`) instead of `-> HRESULT {`. Every token was present, so the
closed-set check passed and the body unsealed to `-> S_OK {`.
"""

from __future__ import annotations

import pytest

from rustconv.fact_seal import FactSealError, seal_facts, unseal_facts

C = """HRESULT WINAPI qi(void *iface)
{
    return S_OK;
}
"""


def _rust(sealed, ret: str) -> str:
    tok = {f.original: f.placeholder for f in sealed.facts}["S_OK"]
    return f"unsafe fn qi(iface: *mut c_void) -> {ret.format(tok=tok)} {{\n    return {tok};\n}}\n"


def test_fact_token_as_return_type_is_refused() -> None:
    sealed = seal_facts(C, dialect="c")
    with pytest.raises(FactSealError, match="return TYPE"):
        unseal_facts(_rust(sealed, "{tok}"), sealed)


def test_real_return_type_still_unseals() -> None:
    sealed = seal_facts(C, dialect="c")
    out = unseal_facts(_rust(sealed, "HRESULT"), sealed)
    assert "-> HRESULT {" in out and "return S_OK;" in out
