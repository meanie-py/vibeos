"""crate-repair `zero_fill_array_len`: `[0; N]` with one arch's N becomes `[0; _]`."""

from rustconv.crate_repair import RULE_ZERO_FILL_LEN, propose_edits
from tests.test_crate_repair_width_alias import _diag, _span

LABEL = "expected an array with a size of 2, found one with a size of 6"


def _plan(src: bytes, needle: bytes):
    start = src.index(needle)
    diag = _diag([_span("src/a.rs", start, start + len(needle), label=LABEL, primary=True)])
    return propose_edits([diag], {"src/a.rs": src}.get, target="i686-pc-windows-gnu")


def test_zero_repeat_takes_the_fields_length():
    # devmgr's TBBUTTON table: commctrl.h pads bReserved to 6 bytes on 64-bit, 2 on 32-bit.
    src = b"static B: [TBBUTTON; 1] = [TBBUTTON { fsStyle: 0, bReserved: [0; 6], dwData: 0 }];"
    plan = _plan(src, b"[0; 6]")
    (edit,) = plan.edits
    assert edit.rule == RULE_ZERO_FILL_LEN and edit.replacement == "_"
    assert src[: edit.byte_start] + b"_" + src[edit.byte_end :] == src.replace(b"[0; 6]", b"[0; _]")
    assert not edit.requires_target_agreement


def test_a_non_zero_or_listed_array_is_not_touched():
    for needle in (b"[1; 6]", b"[0, 0, 0, 0, 0, 0]"):
        src = b"let r: [u8; 2] = " + needle + b";"
        plan = _plan(src, needle)
        assert not plan.edits
        assert any(s.reason == "not_zero_repeat" for s in plan.skipped)
