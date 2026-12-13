"""A sealed value moved into another operand's slot can leave `N - N` behind.

intshcut's PersistFile_Save: `ARRAY_SIZE(str_header) - TOKEN` (TOKEN = `1`) came back as
`(TOKEN as usize - 1)`; every token present once, so the closed-set check passed, and
WriteFile then wrote zero bytes for each line of a saved .url file.
"""

from __future__ import annotations

import pytest

from rustconv.fact_seal import FactSealError, SealedFact, SealedSource, unseal_facts

C = "void f(void) { WriteFile(file, s, ARRAY_SIZE(s) - __RUSTCONV_FACT_0000__, &n, NULL); }"
SEALED = SealedSource(C, (SealedFact("__RUSTCONV_FACT_0000__", "1", "integer"),))


def test_a_token_swapped_into_the_array_size_slot_is_rejected():
    rust = "fn f() { WriteFile(file, s.as_ptr(), (__RUSTCONV_FACT_0000__ as usize - 1) as DWORD, &mut n, null_mut()); }"
    with pytest.raises(FactSealError, match="subtracts a literal from itself"):
        unseal_facts(rust, SEALED)


def test_the_faithful_placement_restores():
    rust = "fn f() { WriteFile(file, s.as_ptr(), (s.len() - __RUSTCONV_FACT_0000__) as DWORD, &mut n, null_mut()); }"
    assert "(s.len() - 1) as DWORD" in unseal_facts(rust, SEALED)


def test_a_product_minus_the_same_literal_is_not_flagged():
    rust = "fn f() { g(x * __RUSTCONV_FACT_0000__ - 1, len - __RUSTCONV_FACT_0000__); }"
    sealed = SealedSource(
        "void f(void) { g(x * __RUSTCONV_FACT_0000__ - 1, len - __RUSTCONV_FACT_0000__); }",
        (
            SealedFact("__RUSTCONV_FACT_0000__", "1", "integer"),
            SealedFact("__RUSTCONV_FACT_0000__", "1", "integer"),
        ),
    )
    unseal_facts(rust, sealed)
