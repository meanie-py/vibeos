"""crate-repair: a static member called as a method, and a callback defined without its ABI.

Both from ucx01000 (C++ KMDF): smengine's `SmTransition(&Target)` -- static -- came back as
`(*this_).__base0.SmTransition(..)` (E0599, 55 sites), and NTAPI callbacks came back
`extern "C"` / plain Rust where the slot is `extern "system"` (E0308, a stdcall caller of a
cdecl callee on i386)."""

from __future__ import annotations

from test_crate_repair import _diag, _reader, _span

from rustconv.crate_repair import (
    RULE_ASSOC_FN_CALL,
    RULE_FN_DEF_ABI,
    RULE_UNQUALIFIED_ASSOC,
    _local_assoc_fns,
    propose_edits,
)

F = "drv-rust/src/m/crsm.rs"


def _note(msg: str, spans=None) -> dict:
    return {
        "message": msg,
        "code": None,
        "level": "note",
        "spans": spans or [],
        "children": [],
        "rendered": None,
    }


def test_a_static_member_called_as_a_method_becomes_a_bare_type_path():
    src = b"fn h() { return (*this_).__base0.SmTransition(&Target); }\n"
    call = b"(*this_).__base0.SmTransition(&Target)"
    lo = src.index(call)
    help_ = {
        "message": "use associated function syntax instead",
        "code": None,
        "level": "help",
        "spans": [
            _span(
                F,
                lo,
                lo + len(call),
                replacement="cpp_classes::SmMachine_X::SmTransition(&Target)",
                applicability="MachineApplicable",
            )
        ],
        "children": [],
        "rendered": None,
    }
    d = _diag(
        "no method named `SmTransition` found",
        code="E0599",
        spans=[
            _span(
                F,
                lo + 17,
                lo + 29,
                is_primary=True,
                label="this is an associated function, not a method",
            )
        ],
        children=[help_],
    )
    plan = propose_edits(
        [d], _reader({F: src}), target="x86_64-pc-windows-gnu", rules=[RULE_ASSOC_FN_CALL]
    )
    assert [e.replacement for e in plan.edits] == ["SmMachine_X::SmTransition(&Target)"]


def _abi_diag(found_abi: str) -> dict:
    use = b"    w.Walk(Visit, ctx);\n"
    found = f'unsafe extern "{found_abi}" fn' if found_abi else "unsafe fn"
    return _diag(
        "mismatched types",
        spans=[
            _span(F, 4 + 7, 4 + 12, is_primary=True, label="expected `Option<...>`, found fn item")
        ],
        children=[
            _note(
                'expected enum `Option<unsafe extern "system" fn(*mut Dev, *mut c_void)>`\n'
                f"   found fn item `{found}(*mut Dev, *mut c_void) {{Visit}}`"
            )
        ],
    ), use


def test_a_callback_defined_without_the_slots_abi_takes_it_at_the_definition():
    for have, src in (
        ("C", b'pub unsafe extern "C" fn Visit(d: *mut Dev, c: *mut c_void) {}\n'),
        ("", b"pub unsafe fn Visit(d: *mut Dev, c: *mut c_void) {}\n"),
    ):
        d, use = _abi_diag(have)
        defs = "drv-rust/src/m/visit.rs"
        plan = propose_edits(
            [d],
            _reader({F: use, defs: src}),
            target="i686-pc-windows-gnu",
            rules=[RULE_FN_DEF_ABI],
            fn_defs={"Visit": (defs,)},
        )
        assert len(plan.edits) == 1, plan
        e = plan.edits[0]
        assert e.file_name == defs and e.replacement == 'extern "system" '
        fixed = src[: e.byte_start] + e.replacement.encode() + src[e.byte_end :]
        assert fixed.startswith(b'pub unsafe extern "system" fn Visit(')


def test_an_ambiguous_definition_or_a_signature_difference_is_left_alone():
    d, use = _abi_diag("C")
    src = b'pub unsafe extern "C" fn Visit(d: *mut Dev, c: *mut c_void) {}\n'
    two = {"Visit": ("drv-rust/src/m/a.rs", "drv-rust/src/m/b.rs")}
    plan = propose_edits(
        [d],
        _reader({F: use, "drv-rust/src/m/a.rs": src, "drv-rust/src/m/b.rs": src}),
        target="i686-pc-windows-gnu",
        rules=[RULE_FN_DEF_ABI],
        fn_defs=two,
    )
    assert not plan.edits
    d["children"][0]["message"] = d["children"][0]["message"].replace("*mut c_void) {", "u32) {")
    plan = propose_edits(
        [d],
        _reader({F: use, "drv-rust/src/m/a.rs": src}),
        target="i686-pc-windows-gnu",
        rules=[RULE_FN_DEF_ABI],
        fn_defs={"Visit": ("drv-rust/src/m/a.rs",)},
    )
    assert not plan.edits


def test_a_system_definition_is_never_demoted_to_an_unnormalized_slots_c():
    d, use = _abi_diag("system")
    msg = d["children"][0]["message"].replace(
        'extern "system" fn(*mut Dev', 'extern "C" fn(*mut Dev'
    )
    d["children"][0]["message"] = msg
    defs = "drv-rust/src/m/visit.rs"
    src = b'pub unsafe extern "system" fn Visit(d: *mut Dev, c: *mut c_void) {}\n'
    plan = propose_edits(
        [d],
        _reader({F: use, defs: src}),
        target="x86_64-pc-windows-gnu",
        rules=[RULE_FN_DEF_ABI],
        fn_defs={"Visit": (defs,)},
    )
    assert not plan.edits


def test_an_x86_stdcall_and_other_c_pair_both_become_system():
    d, use = _abi_diag("C")
    defs = "drv-rust/src/m/visit.rs"
    src = (
        b'#[cfg(target_arch = "x86")]\n'
        b'unsafe extern "stdcall" fn Visit(d: *mut Dev, c: *mut c_void) {}\n'
        b'#[cfg(not(target_arch = "x86"))]\n'
        b'unsafe extern "C" fn Visit(d: *mut Dev, c: *mut c_void) {}\n'
    )
    plan = propose_edits(
        [d],
        _reader({F: use, defs: src}),
        target="x86_64-pc-windows-gnu",
        rules=[RULE_FN_DEF_ABI],
        fn_defs={"Visit": (defs,)},
    )
    assert len(plan.edits) == 2
    out = src
    for e in sorted(plan.edits, key=lambda e: -e.byte_start):
        out = out[: e.byte_start] + e.replacement.encode() + out[e.byte_end :]
    assert out.count(b'unsafe extern "system" fn Visit(') == 2
    assert b"stdcall" not in out and b'"C"' not in out


def test_a_placeholder_suggestion_keeps_the_calls_own_arguments():
    src = b"fn h() { return (*this_).__base0.SmTransition(core::ptr::addr_of!(S)); }\n"
    call = b"(*this_).__base0.SmTransition(core::ptr::addr_of!(S))"
    lo = src.index(call)
    help_ = {
        "message": "use associated function syntax instead",
        "code": None,
        "level": "help",
        "spans": [
            _span(
                F,
                lo,
                lo + len(call),
                replacement="cpp_classes::SmMachine_X::SmTransition(_)",
                applicability="HasPlaceholders",
            )
        ],
        "children": [],
        "rendered": None,
    }
    d = _diag(
        "no method named `SmTransition` found",
        code="E0599",
        spans=[
            _span(
                F,
                lo + 17,
                lo + 29,
                is_primary=True,
                label="this is an associated function, not a method",
            )
        ],
        children=[help_],
    )
    plan = propose_edits(
        [d], _reader({F: src}), target="x86_64-pc-windows-gnu", rules=[RULE_ASSOC_FN_CALL]
    )
    assert [e.replacement for e in plan.edits] == [
        "SmMachine_X::SmTransition(core::ptr::addr_of!(S))"
    ]


_CLASSES = (
    "impl SmMachine_X { pub unsafe fn SmHandled() -> u32 { 0 } }\n"
    "impl core::ops::Deref for Machine { type Target = SmMachine_X; }\n"
    "impl UcxUsbDevice { pub unsafe fn FromHandle(Handle: UCXUSBDEVICE) -> *mut Self { 0 as _ } }\n"
    "impl UcxPipe {\n"
    "    pub unsafe fn FromHandle(Handle: USBD_PIPE_HANDLE) -> *mut Self { 0 as _ }\n"
    "    pub unsafe fn Run(&mut self) {}\n"
    "}\n"
)


def _unq(src: bytes, name: str, tmp_path, nth: int = 0):
    (tmp_path / "src").mkdir(exist_ok=True)
    (tmp_path / "src" / "classes.rs").write_text(_CLASSES)
    fns, bases = _local_assoc_fns(tmp_path)
    at = -1
    for _ in range(nth + 1):
        at = src.index(name.encode() + b"(", at + 1)
    d = _diag(
        f"cannot find function `{name}` in this scope",
        code="E0425",
        spans=[_span(F, at, at + len(name), is_primary=True)],
    )
    return propose_edits(
        [d],
        _reader({F: src}),
        target="x86_64-pc-windows-gnu",
        rules=[RULE_UNQUALIFIED_ASSOC],
        assoc_fns=fns,
        deref_bases=bases,
    )


def test_the_harvest_skips_methods_and_reads_param_types(tmp_path):
    (tmp_path / "src").mkdir()
    (tmp_path / "src" / "classes.rs").write_text(_CLASSES)
    fns, bases = _local_assoc_fns(tmp_path)
    assert "Run" not in fns
    assert set(fns["FromHandle"]) == {
        ("UcxUsbDevice", ("UCXUSBDEVICE",)),
        ("UcxPipe", ("USBD_PIPE_HANDLE",)),
    }
    assert bases == {"Machine": "SmMachine_X"}


def test_inside_a_class_the_base_chain_owns_the_bare_call(tmp_path):
    src = (
        b"impl Machine {\n    pub unsafe fn Enter(&mut self) -> u32 {\n"
        b"        return SmHandled();\n    }\n}\n"
    )
    plan = _unq(src, "SmHandled", tmp_path)
    assert [e.replacement for e in plan.edits] == ["SmMachine_X::"]


def test_in_a_free_fn_the_arguments_type_picks_the_overload(tmp_path):
    src = (
        b'unsafe extern "system" fn Disconnect(Hub: UCXUSBDEVICE, Port: ULONG) {\n'
        b"    let dev: *mut UcxUsbDevice = FromHandle(Hub);\n"
        b"    let p = FromHandle(h as USBD_PIPE_HANDLE);\n"
        b"    let q = FromHandle(*list.offset(1));\n"
        b"}\n"
    )
    assert [e.replacement for e in _unq(src, "FromHandle", tmp_path).edits] == ["UcxUsbDevice::"]
    assert [e.replacement for e in _unq(src, "FromHandle", tmp_path, 1).edits] == ["UcxPipe::"]
    unknown = _unq(src, "FromHandle", tmp_path, 2)
    assert not unknown.edits and unknown.skipped


def test_a_class_chain_overload_of_the_wrong_type_yields_to_the_one_that_fits(tmp_path):
    """pipe.h: `UcxPipe::FromHandle(Handle)->Endpoint` inside UcxEndpoint, qualifier dropped."""
    (tmp_path / "src").mkdir()
    (tmp_path / "src" / "more.rs").write_text(
        "impl UcxEndpoint {\n"
        "    pub unsafe fn FromHandle(Handle: UCXENDPOINT) -> *mut Self { 0 as _ }\n"
        "}\n"
    )
    src = (
        b"impl UcxEndpoint {\n"
        b"    pub unsafe fn FromPipe(Handle: USBD_PIPE_HANDLE) -> *mut UcxEndpoint {\n"
        b"        return (*FromHandle(Handle)).Endpoint;\n"
        b"    }\n"
        b"    pub unsafe fn Own(h: UCXENDPOINT) -> *mut UcxEndpoint { FromHandle(h) }\n"
        b"}\n"
    )
    assert [e.replacement for e in _unq(src, "FromHandle", tmp_path).edits] == ["UcxPipe::"]
    assert [e.replacement for e in _unq(src, "FromHandle", tmp_path, 1).edits] == ["UcxEndpoint::"]
