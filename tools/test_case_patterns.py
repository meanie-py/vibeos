"""tools/case_patterns.py: the translation-time or-pattern audit (rustconv c_body_checks)."""

from tools.case_patterns import c_bitor_labels, scan_text

C_FALLTHROUGH = """switch (a) {
case RO|CLEAN:
case RO|DIRTY:
case RW|CLEAN:
case RW|DIRTY:
    return FALSE;
}
"""


def test_one_label_as_an_or_pattern_is_flagged():
    rust = "match a {\n    RO | CLEAN => {}\n    _ => {}\n}\n"
    assert scan_text(rust, c_bitor_labels(C_FALLTHROUGH)) == [(2, "CLEAN | RO")]


def test_fallthrough_labels_merged_into_one_arm_are_flagged():
    # mapi32 PROP_IsBadAccess as shipped: accepted the bare flags, refused every combination.
    rust = (
        "match a {\n    RO | CLEAN\n    | RO | DIRTY\n    | RW | CLEAN\n"
        "    | RW | DIRTY => {}\n    _ => {}\n}\n"
    )
    assert scan_text(rust, c_bitor_labels(C_FALLTHROUGH)) == [(2, "CLEAN | RO")]


def test_named_combinations_and_plain_fallthrough_are_clean():
    named = "match a {\n    RO_CLEAN | RO_DIRTY | RW_CLEAN | RW_DIRTY => {}\n    _ => {}\n}\n"
    assert scan_text(named, c_bitor_labels(C_FALLTHROUGH)) == []
    c = "switch (a) {\ncase RO:\ncase RW:\ncase CLEAN:\n    break;\ncase RW|DIRTY: break;\n}\n"
    plain = "match a {\n    RO | RW | CLEAN => {}\n    _ => {}\n}\n"
    assert scan_text(plain, c_bitor_labels(c)) == []
