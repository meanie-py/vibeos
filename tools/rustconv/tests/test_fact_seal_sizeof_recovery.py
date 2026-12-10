"""A dropped `sizeof(T)` fact is recovered only where the model measured T.

rsaenh's RSAENH_CPDuplicateKey seals `sizeof(CRYPTKEY)`'s operand. The model wrote the
correct `core::mem::size_of::<CRYPTKEY>()` without the token, so recovery re-tokenized a
`CRYPTKEY` spelling in SOURCE ORDER -- the first one is the type in
`let pSrcKey: *mut CRYPTKEY` -- and the sizeof restore made it
`*mut core::mem::size_of::<CRYPTKEY>()`. A correct paid body was rejected as unparseable.
"""

from __future__ import annotations

from rustconv.c_body_checks import parse_findings
from rustconv.fact_seal import seal_facts, unseal_facts

C = """BOOL dup(HCRYPTKEY *phKey)
{
    CRYPTKEY *pSrcKey, *pDestKey;
    *phKey = new_object(&handle_table, sizeof(CRYPTKEY), RSAENH_MAGIC_KEY, &pDestKey);
    return TRUE;
}
"""


def _rust(sealed) -> str:
    by = {f.original: f.placeholder for f in sealed.facts}
    return (
        "unsafe fn dup(phKey: *mut HCRYPTKEY) -> BOOL {\n"
        "    let mut pSrcKey: *mut CRYPTKEY = core::ptr::null_mut();\n"
        "    let mut pDestKey: *mut CRYPTKEY = core::ptr::null_mut();\n"
        f"    *phKey = new_object(&raw mut handle_table, core::mem::size_of::<CRYPTKEY>(), "
        f"{by['RSAENH_MAGIC_KEY']}, &raw mut pDestKey);\n"
        f"    return {by['TRUE']};\n"
        "}\n"
    )


def test_dropped_sizeof_operand_recovers_at_the_measurement() -> None:
    sealed = seal_facts(C, dialect="c")
    assert any(f.original == "CRYPTKEY" and f.in_sizeof for f in sealed.facts)
    out = unseal_facts(_rust(sealed), sealed)
    assert parse_findings(out) == []
    assert "let mut pSrcKey: *mut CRYPTKEY =" in out
    assert out.count("size_of::<CRYPTKEY>()") == 1


def test_dropped_sizeof_operand_without_a_measurement_still_rejects() -> None:
    sealed = seal_facts(C, dialect="c")
    rust = _rust(sealed).replace("core::mem::size_of::<CRYPTKEY>()", "8")
    try:
        unseal_facts(rust, sealed)
    except Exception as exc:  # FactSealError
        assert "missing" in str(exc)
    else:
        raise AssertionError("a dropped sizeof with no measurement must stay a reject")
