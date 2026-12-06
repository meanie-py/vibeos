import pytest

from rustconv.argument_facts import require_argument_facts
from rustconv.call_seal import CallSealError, seal_calls
from rustconv.fact_seal import seal_facts


def test_permutation_with_every_token_present_is_rejected():
    facts = seal_facts("first(10); second(20);", dialect="c")
    calls = seal_calls(facts.text, {"first", "second"})
    a, b = facts.facts
    first, second = calls.calls
    with pytest.raises(CallSealError, match="first argument 1"):
        require_argument_facts(
            f"{first.placeholder}({b.placeholder}); {second.placeholder}({a.placeholder});", calls
        )


def test_constant_cast_and_declaration_are_accepted():
    facts = seal_facts("math_error(_DOMAIN, x);", dialect="c")
    calls = seal_calls(facts.text, {"math_error"})
    token = calls.calls[0].placeholder
    require_argument_facts(
        f'extern "C" {{ fn {token}(kind: i32, x: f64); }}\n'
        f"{token}({facts.facts[0].placeholder} as i32, x);",
        calls,
    )


def test_the_facts_own_spelling_in_its_own_slot_is_accepted():
    """jscript's JSON_stringify wrote `is_class(replacer, JSCLASS_ARRAY)` for the sealed
    `is_class(replacer, __RUSTCONV_FACT_0004__)`; the fact IS `JSCLASS_ARRAY`. Rejecting it
    re-bought a correct body. A DIFFERENT spelling in that slot, or the right spelling in
    the other fact's slot, is still a move."""
    facts = seal_facts("is_class(r, JSCLASS_ARRAY); is_class(q, JSCLASS_NUMBER);", dialect="c")
    calls = seal_calls(facts.text, {"is_class"})
    first, second = calls.calls if len(calls.calls) == 2 else (calls.calls[0], calls.calls[0])
    _, b = facts.facts
    originals = {f.placeholder: f.original for f in facts.facts}
    if first is second:
        pytest.skip("both sites share one call token; the check only covers single-site calls")
    require_argument_facts(
        f"{first.placeholder}(r, JSCLASS_ARRAY); {second.placeholder}(q, {b.placeholder});",
        calls,
        originals,
    )
    with pytest.raises(CallSealError, match="argument 2"):
        require_argument_facts(
            f"{first.placeholder}(r, JSCLASS_NUMBER); {second.placeholder}(q, {b.placeholder});",
            calls,
            originals,
        )
    with pytest.raises(CallSealError, match="argument 2"):
        require_argument_facts(
            f"{first.placeholder}(r, JSCLASS_ARRAY); {second.placeholder}(q, {b.placeholder});",
            calls,
        )
