"""vtbl_gen: a `#ifdef __REACTOS__` slot inside a vtbl initializer (msxml3's setType)."""

import pytest

from rustconv import vtbl_gen as v


def _inits(src: str) -> list[str]:
    text = v._resolve_reactos_conditionals(src).encode()
    tree = v._ts_parse(text)
    decl = tree.root_node.named_children[0]
    init = next(iter(decl.children_by_field_name("declarator"))).child_by_field_name("value")
    return [val for _, val in v._initializer_values(init, text)]


def test_reactos_slot_is_one_slot_and_line_numbers_hold():
    src = "static const IFooVtbl t = {\n  A,\n#ifdef __REACTOS__\n  B,\n#endif\n  C\n};\n"
    assert _inits(src) == ["A", "B", "C"]
    assert v._resolve_reactos_conditionals(src).count("\n") == src.count("\n")


def test_dead_arm_drops_and_undecidable_refuses():
    dead = "static const IFooVtbl t = {\n  A,\n#ifndef __REACTOS__\n  X,\n#else\n  B,\n#endif\n  C\n};\n"
    assert _inits(dead) == ["A", "B", "C"]
    other = "static const IFooVtbl t = {\n  A,\n#ifdef HAVE_FOO\n  X,\n#endif\n  C\n};\n"
    with pytest.raises(v.VtblArityError):
        _inits(other)


def test_a_directive_comment_does_not_hide_the_directive():
    # devenum's mediacatenum.c: a multi-line comment after `#ifdef __REACTOS__` left the arm
    # undecided, both `if (` heads reached tree-sitter, and every table after it was lost.
    src = (
        "#ifdef __REACTOS__ /* why, which needs\n"
        "                     more words */\n"
        "    if (a(1))\n"
        "#else // upstream\n"
        "    if (a(2))\n"
        "#endif\n"
        "        b();\n"
    )
    out = v._resolve_reactos_conditionals(src)
    assert out.count("\n") == src.count("\n")
    assert "a(1)" in out and "a(2)" not in out and "more words" not in out
    one_line = "#ifndef __REACTOS__ /* x */\n  X,\n#endif\n"
    assert "X" not in v._resolve_reactos_conditionals(one_line)
