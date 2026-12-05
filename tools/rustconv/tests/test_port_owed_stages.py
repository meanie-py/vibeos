"""`port status` names the $0 stages a module still owes, from its own ledger."""

from rustconv import port


def _state(*stages, cpp=False):
    st = {"stages": [{"stage": s} for s in stages]}
    if cpp:
        st["cpp_tus"] = ["a.cpp"]
    return st


def test_devmgr_resolve_without_integrate_owes_integrate_and_everything_after():
    # What devmgr actually ran: resolve straight after translate, never integrate or macros.
    st = _state("derive", "scaffold", "island", "cppapp", "translate", "resolve", cpp=True)
    assert port.owed_stages(st) == ["integrate", "resolve", "macros"]


def test_the_full_chain_owes_nothing_and_a_reisland_does_not_stale_it():
    st = _state("derive", "island", "translate", "integrate", "resolve", "derive", "island",
                "resolve", "macros")
    assert port.owed_stages(st) == []


def test_a_new_translate_owes_the_chain_again():
    st = _state("translate", "integrate", "resolve", "macros", "translate")
    assert port.owed_stages(st) == ["integrate", "resolve", "macros"]


def test_a_cpp_module_without_cppapp_owes_it_and_nothing_before_translate():
    assert port.owed_stages(_state("derive", "island", cpp=True)) == ["cppapp"]
    assert port.owed_stages(_state("derive", "island")) == []
