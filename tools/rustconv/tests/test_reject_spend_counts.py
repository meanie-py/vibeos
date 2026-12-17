"""An audit-REJECTED body was billed, so it counts toward the running total and the cap.

The translate loops added a call's cost only on the success path, so a body the audit
rejected was in the ledger (`outcomes.jsonl`) but not in "Total spent", and never reached
`--cost-cap`: the DX batch's $0.0236 of rejects went uncounted, and a run whose every reply
is rejected sailed through any cap. Proven end to end with a fake backend whose every reply
damages the sealed call envelope, so the audit rejects all of them.
"""

from __future__ import annotations

import contextlib
import io
import signal
import sys
from pathlib import Path

import pytest

REPO_ROOT = Path(__file__).resolve().parents[3]
SUBJECT = "dll/directx/wine/msdmo/dmoreg.c"  # 22 paid functions, sealed calls in most


@pytest.mark.skipif(not (REPO_ROOT / SUBJECT).is_file(), reason="msdmo sources not present")
def test_rejected_replies_count_toward_the_cost_cap(tmp_path, monkeypatch):
    monkeypatch.chdir(REPO_ROOT)
    monkeypatch.setenv("RUSTCONV_RESPONSES_DIR", str(tmp_path / "responses"))
    # The env var is read once, at import: every module that bound the constant must be
    # repointed too, or the fake run's archive lands in the repo's real .responses (it did,
    # 14 dmoreg.c run dirs from check-tooling).
    import importlib

    for mod in (
        "config",
        "sink",
        "attempts",
        "candidate_oracle",
        "outcome_ledger",
        "pilot",
        "response_cache",
        "__main__",
    ):
        m = importlib.import_module(f"rustconv.{mod}")
        if hasattr(m, "RUSTCONV_RESPONSES_DIR"):
            monkeypatch.setattr(m, "RUSTCONV_RESPONSES_DIR", tmp_path / "responses")
    monkeypatch.setenv("RUSTCONV_ALLOW_TMP_BANK", "1")
    monkeypatch.setenv("ANTHROPIC_API_KEY", "unused")
    monkeypatch.delenv("RUSTCONV_BUDGET_FILE", raising=False)
    monkeypatch.delenv("RUSTCONV_BUDGET_USD", raising=False)
    from rustconv import __main__ as cli
    from rustconv import batch_runner

    calls = []
    code = 'pub unsafe extern "C" fn f() -> i32 {\n    0\n}'

    def fake(prompt, model, system_prompt="", file_context="", sink=None, **_):
        calls.append(model)
        if sink is not None:
            sink.write(f"```rust\n{code}\n```")
        # Each reply bills $0.02 at Haiku prices; the audit rejects every one.
        return batch_runner.TranslationResult(
            "c", code, model, 100_000, 20_000, True, usage_known=True
        )

    monkeypatch.setattr(batch_runner, "_submit_single_backend", fake)
    monkeypatch.setattr(
        sys,
        "argv",
        [
            "rustconv", "translate", SUBJECT,
            "--target", "msdmo:dll/directx/wine/msdmo", "--output-crate", "msdmo-rust",
            "--seal-facts", "--seal-calls", "--seal-wide",
            "--no-resume", "--retry-rejects", "0", "--cost-cap", "0.05",
            "-m", "haiku", "-o", str(tmp_path / "out.rs"),
        ],
    )  # fmt: skip
    out = io.StringIO()
    # translate installs a kill guard on SIGINT/SIGTERM for its run archive; a CLI process
    # exits after, this test does not, so hand the handlers back (test_resolve_macro_bodies
    # asserts SIGTERM is SIG_DFL and failed after this test in the same session).
    saved = {sig: signal.getsignal(sig) for sig in (signal.SIGINT, signal.SIGTERM)}
    try:
        with (
            contextlib.redirect_stderr(out),
            contextlib.redirect_stdout(out),
            contextlib.suppress(SystemExit),
        ):
            cli.main()
    finally:
        for sig, handler in saved.items():
            signal.signal(sig, handler)
    log = out.getvalue()
    assert "AUDIT REJECT" in log, log[-2000:]
    assert "COST CAP" in log, log[-2000:]
    # $0.02 a call against a $0.05 cap: the third reject crosses it. Before the fix every
    # one of the 22 functions was bought.
    assert len(calls) == 3, (len(calls), log[-2000:])
