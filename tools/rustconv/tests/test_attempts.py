import json
from decimal import Decimal
from pathlib import Path

import pytest

from rustconv import attempts, batch_runner
from rustconv.spend_guard import Budget, BudgetExceeded


def setup_budget(monkeypatch, tmp_path, cap="5"):
    monkeypatch.setattr(attempts, "RUSTCONV_RESPONSES_DIR", tmp_path / "responses")
    monkeypatch.setenv("RUSTCONV_BUDGET_FILE", str(tmp_path / "budget.json"))
    monkeypatch.setenv("RUSTCONV_BUDGET_USD", cap)
    return Budget(tmp_path / "budget.json", cap)


def result(*, known=True, success=True):
    return batch_runner.TranslationResult(
        "source.c",
        "fn f() {}",
        "deepseek-v4-pro",
        100,
        200,
        success,
        usage_known=known,
    )


def test_budget_refuses_before_backend_contact(monkeypatch, tmp_path):
    setup_budget(monkeypatch, tmp_path, "0.01")

    def forbidden(*args, **kwargs):
        pytest.fail("backend contacted without budget")

    monkeypatch.setattr(batch_runner, "_submit_single_backend", forbidden)
    with pytest.raises(BudgetExceeded):
        batch_runner.submit_single("source", model="deepseek-v4-pro")


def test_every_attempt_preserves_raw_code_and_validation_separately(monkeypatch, tmp_path):
    budget = setup_budget(monkeypatch, tmp_path)

    def fake(*args, **kwargs):
        kwargs["sink"].write("```rust\nfn f() {}\n```")
        return result()

    monkeypatch.setattr(batch_runner, "_submit_single_backend", fake)
    first = batch_runner.submit_single("source", model="deepseek-v4-pro")
    second = batch_runner.submit_single("source", model="deepseek-v4-pro")
    assert first.attempt_id != second.attempt_id
    root = tmp_path / "responses" / "attempts" / first.attempt_id
    first.rust_code = "changed by audit"
    for verdict in ("audit_reject", "audit_pass"):
        attempts.record_validation(first.attempt_id, checker="v1", verdict=verdict)
    assert (root / "candidate.rs").read_text() == "fn f() {}"
    assert (root / "response.partial").read_text().startswith("```rust")
    assert len(list(root.glob("validation-*.json"))) == 2
    assert Decimal(budget.snapshot()["spent_usd"]) == Decimal("0.001848")


def test_unknown_usage_keeps_maximum_reserved_even_on_failure(monkeypatch, tmp_path):
    budget = setup_budget(monkeypatch, tmp_path)
    monkeypatch.setattr(
        batch_runner, "_submit_single_backend", lambda *a, **kw: result(known=False, success=False)
    )
    answer = batch_runner.submit_single("source", model="deepseek-v4-pro")
    assert answer.attempt_id in budget.snapshot()["reservations"]
    assert budget.snapshot()["spent_usd"] == "0"


def test_partial_response_and_reservation_survive_exception(monkeypatch, tmp_path):
    budget = setup_budget(monkeypatch, tmp_path)

    def fail(*args, **kwargs):
        kwargs["sink"].write("partial paid work")
        raise RuntimeError("lost connection")

    monkeypatch.setattr(batch_runner, "_submit_single_backend", fail)
    with pytest.raises(RuntimeError, match="lost connection"):
        batch_runner.submit_single("source", model="deepseek-v4-pro")
    assert len(budget.snapshot()["reservations"]) == 1
    root = tmp_path / "responses" / "attempts"
    assert next(root.glob("*/response.partial")).read_text() == "partial paid work"
    assert not list(root.glob("*/result.json"))


def test_archive_same_label_and_unit_do_not_overwrite(monkeypatch, tmp_path):
    from rustconv import sink

    monkeypatch.setattr(sink, "RUSTCONV_RESPONSES_DIR", tmp_path)
    monkeypatch.setenv("RUSTCONV_ALLOW_TMP_BANK", "1")
    a = sink.RunArchive("same", "deepseek-v4-pro", "target")
    b = sink.RunArchive("same", "deepseek-v4-pro", "target")
    assert a.dir != b.dir
    one = a.commit(0, "preamble", "first", 1, 2)
    two = a.commit(0, "preamble", "second", 2, 3)
    assert one != two
    assert one.read_text() == "first"
    assert len(json.loads((a.dir / "meta.json").read_text())["calls"]) == 2


def test_deepseek_disables_sdk_retries_and_keeps_usage_on_late_failure(monkeypatch):
    from types import SimpleNamespace

    monkeypatch.setenv("DEEPSEEK_API_KEY", "fake-not-a-key")

    def stream(**kwargs):
        yield SimpleNamespace(
            choices=[], usage=SimpleNamespace(prompt_tokens=123, completion_tokens=456)
        )
        raise RuntimeError("stream ended after usage")

    def client(**kwargs):
        assert kwargs["max_retries"] == 0
        return SimpleNamespace(chat=SimpleNamespace(completions=SimpleNamespace(create=stream)))

    monkeypatch.setattr(batch_runner, "OpenAI", client)
    answer = batch_runner._submit_deepseek("fake", "deepseek-v4-pro")
    assert not answer.success
    assert answer.usage_known
    assert (answer.input_tokens, answer.output_tokens) == (123, 456)


@pytest.mark.parametrize("backend", ["_call_deepseek", "_call_claude"])
def test_direct_review_path_cannot_bypass_cap(monkeypatch, backend):
    from rustconv import semdiff

    monkeypatch.setenv("RUSTCONV_BUDGET_USD", "5")
    with pytest.raises(RuntimeError, match="refusing to bypass"):
        getattr(semdiff, backend)("model", "system", "user")


def test_a_claude_attempt_records_its_cost_even_when_truncated(monkeypatch):
    """Every Claude attempt said `usage_known: false`, so `cost_usd` was null on all 6,637
    of them and a truncated 32K-token body was never billed by anything that read them."""
    from types import SimpleNamespace as NS

    from rustconv import batch_runner

    events = [
        NS(
            type="message_start",
            message=NS(
                usage=NS(
                    input_tokens=39500, cache_read_input_tokens=0, cache_creation_input_tokens=0
                )
            ),
        ),
        NS(type="content_block_delta", delta=NS(text="```rust\nfn f() {")),
        NS(type="message_delta", usage=NS(output_tokens=32768), delta=NS(stop_reason="max_tokens")),
    ]

    class Stream:
        def __enter__(self):
            return iter(events)

        def __exit__(self, *_a):
            return False

    client = NS(messages=NS(stream=lambda **_k: Stream()))
    monkeypatch.setattr(batch_runner.anthropic, "Anthropic", lambda: client)
    r = batch_runner._submit_claude("p", "claude-haiku-5-5")
    assert not r.success and "max_tokens" in (r.error or "")
    assert r.usage_known and (r.input_tokens, r.output_tokens) == (39500, 32768)


def test_a_thinking_only_claude_reply_retries_once_with_thinking_off(monkeypatch):
    """Haiku 5.5 can end a turn having only thought (no text block). One retry with
    thinking disabled must answer, and BOTH calls' tokens must be billed."""
    from types import SimpleNamespace as NS

    def events(thinking: bool):
        start = NS(
            type="message_start",
            message=NS(
                usage=NS(
                    input_tokens=1000, cache_read_input_tokens=0, cache_creation_input_tokens=0
                )
            ),
        )
        if thinking:
            body = [
                NS(type="content_block_delta", delta=NS(type="thinking_delta")),
                NS(type="content_block_delta", delta=NS(type="signature_delta")),
            ]
            out = 250
        else:
            body = [
                NS(
                    type="content_block_delta",
                    delta=NS(type="text_delta", text="```rust\nfn f() {}\n```"),
                )
            ]
            out = 20
        end = NS(
            type="message_delta", usage=NS(output_tokens=out), delta=NS(stop_reason="end_turn")
        )
        return [start, *body, end]

    calls: list[dict] = []

    class Stream:
        def __init__(self, evs):
            self.evs = evs

        def __enter__(self):
            return iter(self.evs)

        def __exit__(self, *_a):
            return False

    def stream(**kw):
        calls.append(kw)
        return Stream(events(thinking="thinking" not in kw))

    client = NS(messages=NS(stream=stream))
    monkeypatch.setattr(batch_runner.anthropic, "Anthropic", lambda: client)
    r = batch_runner._submit_claude("p", "claude-haiku-5-5")
    assert r.success and "fn f()" in r.rust_code
    assert len(calls) == 2 and calls[1]["thinking"] == {"type": "disabled"}
    assert "thinking" not in calls[0]
    assert (r.input_tokens, r.output_tokens) == (2000, 270)


def test_run_archive_refuses_a_tmp_bank(tmp_path, monkeypatch):
    from rustconv import sink

    monkeypatch.delenv("RUSTCONV_ALLOW_TMP_BANK", raising=False)
    monkeypatch.setattr(sink, "RUSTCONV_RESPONSES_DIR", Path("/tmp") / tmp_path.name)
    with pytest.raises(RuntimeError, match="temp dir"):
        sink.RunArchive("x", "haiku", "target")
