"""RULE_WIDTH_ALIAS: a value stored into a local declared with an alias casts to that NAME."""

from rustconv.crate_repair import _assigned_local_alias, _mask_lexical


def _site(src: str, value: str, nth: int = 0):
    data = src.encode()
    start = -1
    for _ in range(nth + 1):
        start = data.index(value.encode(), start + 1)
    return _assigned_local_alias(_mask_lexical(data), start, start + len(value))


SRC = """fn proc() -> INT_PTR {
    let mut Ret: INT_PTR = FALSE;
    let n = 3;
    if x == FALSE { }
    Ret = TRUE;
    Ret += TRUE;
    n = TRUE;
    Ret = f(TRUE);
    Ret
}
"""


def test_an_annotated_let_and_a_later_store_name_the_declared_alias():
    assert _site(SRC, "FALSE") == ("Ret", "INT_PTR")
    assert _site(SRC, "TRUE") == ("Ret", "INT_PTR")


def test_comparisons_compound_stores_unannotated_locals_and_subexpressions_are_refused():
    assert _site(SRC, "FALSE", nth=1) is None  # `x == FALSE`
    assert _site(SRC, "TRUE", nth=1) is None  # `Ret += TRUE`
    assert _site(SRC, "TRUE", nth=2) is None  # `n` was declared without a type
    assert _site(SRC, "TRUE", nth=3) is None  # an argument, not the whole value
