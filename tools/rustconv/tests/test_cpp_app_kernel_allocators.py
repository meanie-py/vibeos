"""cppapp in kernel mode: no CRT to fall back on.

A driver has no malloc/calloc/free, and ReactOS's C++ runtime (cpprt) is user-mode only,
so a kernel module's `new` is always its own operator (usbhub3's and portcls's pool-backed
ones). Where it defines none, a use must fail the LINK by name, as the C++ would.
"""

import re

from rustconv import cpp_app
from rustconv.cpp_model import ModuleModel

_CRT_CALL = re.compile(r"(?<![\w])(?:malloc|calloc|free)\s*\(")


def _km(allocators: dict[str, str]) -> str:
    m = ModuleModel()
    m.allocators = allocators
    return cpp_app._KM_HELPERS + cpp_app._allocator_helpers(m, kernel=True)


def test_kernel_mode_never_calls_the_crt():
    text = _km({})
    assert not _CRT_CALL.search(text), text
    assert "ATLASSERT" not in text and "win32macros_rust" not in text
    # Every role without an operator links to a name that says what is missing.
    for role in ("new", "delete", "new_array", "delete_array"):
        assert f'link_name = "cppapp_kernel_module_defines_no_operator_{role}"' in text


def test_a_drivers_own_operators_are_used_and_only_the_missing_roles_fail():
    text = _km({"new": "_Znwj", "delete": "_ZdlPv"})
    assert "__cxx_op_new(core::mem::size_of::<T>())" in text
    assert "__cxx_op_delete(p)" in text
    assert "defines_no_operator_new\"" not in text
    assert "defines_no_operator_new_array" in text
    assert not _CRT_CALL.search(text)


def test_user_mode_keeps_the_crt_defaults():
    m = ModuleModel()
    text = cpp_app._HELPERS + cpp_app._allocator_helpers(m)
    assert "calloc(1, core::mem::size_of::<T>())" in text and "fn free(" in text
    assert "defines_no_operator" not in text
