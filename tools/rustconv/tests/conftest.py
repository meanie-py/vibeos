"""Every rustconv test gets its own bank.

A test that runs `translate` against a fake backend once wrote its run archive, attempts and
cache entries into the REAL tools/rustconv/.responses, and overwrote a paid cache entry with
the fake reply (msdmo impl_from_IEnumDMO, 2026-12-13). The bank path is read per call
(`config.responses_dir()`), so pointing the environment at tmp here reaches every writer.
A test that needs the live bank (the anchor checks) deletes the variable itself.
"""

from __future__ import annotations

import pytest


@pytest.fixture(autouse=True)
def _private_bank(tmp_path_factory, monkeypatch):
    bank = tmp_path_factory.mktemp("responses")
    monkeypatch.setenv("RUSTCONV_RESPONSES_DIR", str(bank))
    monkeypatch.setenv("RUSTCONV_OUTCOME_LEDGER", str(bank / "outcomes.jsonl"))
    # sink refuses a bank under /tmp unless told the tmp bank is deliberate.
    monkeypatch.setenv("RUSTCONV_ALLOW_TMP_BANK", "1")
