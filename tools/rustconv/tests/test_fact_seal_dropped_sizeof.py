"""A sealed value moved into a `sizeof(T)` slot drops the measured size.

ieframe's create_ie: C `calloc(TOKEN, sizeof(InternetExplorer))` (TOKEN = `1`) came back as
`calloc(1 as size_t, TOKEN as size_t)`: every token present once, the object allocated ONE
byte, and the InternetExplorer COM server corrupted its heap on its first call (arm64
winetest `ie`, RPC_S_CALL_FAILED).
"""

from __future__ import annotations

import pytest

from rustconv.fact_seal import FactSealError, SealedFact, SealedSource, unseal_facts

C = (
    "HRESULT create_ie(InternetExplorer **r) { InternetExplorer *ret;"
    " ret = calloc(__RUSTCONV_FACT_0000__, sizeof(InternetExplorer)); }"
)
SEALED = SealedSource(C, (SealedFact("__RUSTCONV_FACT_0000__", "1", "integer"),))


def test_a_token_in_the_sizeof_slot_is_rejected():
    rust = (
        "fn create_ie(r: *mut *mut InternetExplorer) { let ret: *mut InternetExplorer ="
        " calloc(1 as size_t, __RUSTCONV_FACT_0000__ as size_t) as *mut InternetExplorer; }"
    )
    with pytest.raises(FactSealError, match=r"sizeof\(InternetExplorer\)"):
        unseal_facts(rust, SEALED)


def test_the_faithful_size_restores():
    rust = (
        "fn create_ie(r: *mut *mut InternetExplorer) { let ret = calloc(__RUSTCONV_FACT_0000__,"
        " core::mem::size_of::<InternetExplorer>()) as *mut InternetExplorer; }"
    )
    assert "calloc(1, core::mem::size_of::<InternetExplorer>())" in unseal_facts(rust, SEALED)


def test_a_sizeof_of_a_variable_the_rust_measures_by_len_is_not_flagged():
    c = "void f(void) { WCHAR buf[8]; g(buf, sizeof(buf) / __RUSTCONV_FACT_0000__); }"
    sealed = SealedSource(c, (SealedFact("__RUSTCONV_FACT_0000__", "2", "integer"),))
    rust = (
        "fn f() { let mut buf: [WCHAR; 8] = [0; 8];"
        " g(buf.as_mut_ptr(), (buf.len() * 2) / __RUSTCONV_FACT_0000__); }"
    )
    unseal_facts(rust, sealed)
