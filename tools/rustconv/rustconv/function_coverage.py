"""Independent source inventory and Rust definition accounting, before and after payment.

This is a presence check, not proof of behavior or cfg activation. Foreign declarations,
comments and string contents never provide an implementation. Callers own explicit scope
selection (dead configurations, C trampolines, or a selected C++ class).
"""

import re
from collections.abc import Iterable

import tree_sitter_rust
from tree_sitter import Language, Parser

from .c_defs import c_functions


class CoverageError(ValueError):
    """A source or planned definition disappeared."""


#: Macros OUR OWN pipeline wraps a definition in, each of which expands to exactly the `fn`
#: it is given. abi_enforce renders every STDMETHODCALLTYPE method as `stdmethod! { fn .. }`
#: (thiscall/stdcall on i386, "system" elsewhere), and the stitch then refused its own output:
#: ole32's 20-function wine-11.19 re-buy came back "absent" for the five COM methods in it.
#: Any OTHER macro stays opaque -- an `fn X` inside it proves nothing about the expansion.
_TRANSPARENT_FN_WRAPPERS = frozenset({"stdmethod"})


def rust_definition_bodies(text: str) -> dict[str, str]:
    parser = Parser(Language(tree_sitter_rust.language()))
    source = text.encode()
    tree = parser.parse(source)
    definitions: dict[str, str] = {}

    def wrapped(node) -> None:
        macro = node.child_by_field_name("macro")
        if macro is None or source[macro.start_byte : macro.end_byte].decode() not in (
            _TRANSPARENT_FN_WRAPPERS
        ):
            return
        tt = next((c for c in node.named_children if c.type == "token_tree"), None)
        if tt is None:
            return
        inner = source[tt.start_byte + 1 : tt.end_byte - 1].decode()
        definitions.update(rust_definition_bodies(inner))

    def walk(node):
        if node.type == "function_item":
            name = node.child_by_field_name("name")
            body = node.child_by_field_name("body")
            if name is not None and body is not None:
                definitions[source[name.start_byte : name.end_byte].decode()] = source[
                    node.start_byte : node.end_byte
                ].decode()
        # Macro token trees are deliberately opaque: finding `fn X` inside a macro
        # argument does not prove that the macro expands to an implementation.
        if node.type == "macro_invocation":
            wrapped(node)
            return
        if node.type == "macro_definition":
            return
        for child in node.named_children:
            walk(child)

    walk(tree.root_node)
    return definitions


def rust_definitions(text: str) -> set[str]:
    return set(rust_definition_bodies(text))


#: tchar.h's entry-point macros and what they expand to (UNICODE, then ANSI).
_TCHAR_EXPANSIONS = {"_tWinMain": ("wWinMain", "WinMain"), "_tmain": ("wmain", "main")}


def restore_requested_name(rust: str, name: str) -> str:
    """Respell a definition whose name differs from the requested C name only in CASE.

    The model "corrects" a C name it finds oddly capitalized: identify_funcs.h's
    `AtaDevIsReadLookAHeadEnabled` came back as `AtaDevIsReadLookAheadEnabled`, a correct body
    the stitcher then refused as missing. Case is the only freedom taken: exactly one
    definition must match ignoring case, and none exactly. Every other spelling is still the
    coverage check's to reject.
    """
    defs = rust_definitions(rust)
    if name in defs:
        return rust
    # A tchar.h entry macro answered as its expansion: reactos.exe's `_tWinMain` came back
    # as `fn wWinMain`, the function the UNICODE build really defines, and the stitch
    # refused a paid body as missing. The C spelling is put back; port's entry-point pass
    # exports it under the name the CRT calls.
    expansions = [d for d in _TCHAR_EXPANSIONS.get(name, ()) if d in defs]
    if len(expansions) == 1:
        return re.sub(rf"\bfn\s+{expansions[0]}\b", f"fn {name}", rust, count=1)
    twins = [d for d in defs if d.lower() == name.lower()]
    if len(twins) != 1:
        return _restore_method_form(rust, name, defs)
    return re.sub(rf"\b{re.escape(twins[0])}\b", name, rust)


_SELF_HEAD_RE = r"fn\s+{m}\s*\(\s*&\s*(?:mut\s+)?self\s*(,?)\s*"


def _restore_method_form(rust: str, name: str, defs: set[str]) -> str:
    """A cpp_app worker `audio_format__byte_rate(this_: *mut audio_format)` answered as the
    METHOD it will become, `byte_rate(&mut self)`: the model saw the class's API and wrote
    the destination shape. The body is the requested one, so put it back in the requested
    form (assemble moves it into the class again). Only ever a definition whose name is the
    part after the class and that takes `self` -- every other spelling is still refused."""
    cls, sep, method = name.partition("__")
    if not sep or not method or method not in defs:
        return rust
    head = re.search(_SELF_HEAD_RE.format(m=re.escape(method)), rust)
    if head is None:
        return rust
    start = rust.rfind("\n", 0, head.start()) + 1
    brace = rust.index("{", head.end())
    depth, i = 0, brace
    while i < len(rust):
        depth += {"{": 1, "}": -1}.get(rust[i], 0)
        if depth == 0:
            break
        i += 1
    fn = rust[start : i + 1]
    fn = re.sub(
        _SELF_HEAD_RE.format(m=re.escape(method)),
        lambda m: f"fn {name}(this_: *mut {cls}" + (", " if m.group(1) else ""),
        fn,
        count=1,
    )
    fn = fn.replace("(*self)", "(*this_)")
    fn = re.sub(r"\bself\s*\.", "(*this_).", fn)
    fn = re.sub(r"\bself\b", "this_", fn)
    return rust[:start] + fn + rust[i + 1 :]


def require_c_plan(source: str, planned: Iterable[str]) -> None:
    missing = c_functions(source) - set(planned)
    if missing:
        raise CoverageError(
            "C definitions absent from translation plan: " + ", ".join(sorted(missing))
        )


def require_rust_definitions(expected: Iterable[str], text: str) -> None:
    missing = set(expected) - rust_definitions(text)
    if missing:
        raise CoverageError(
            "Planned Rust definitions absent from output: " + ", ".join(sorted(missing))
        )
