"""cppapp: smengine.h's state tables (ucx01000, usbhub3, usbxhci).

A state machine's states are static members whose type is a CLASS-SCOPE typedef inherited
from a template base (`SmMachine<M, E>::State`), each a brace list holding string literals,
member-function pointers, another state's address and an omitted trailing member; its event
table is a static array declared without a bound. Runs the host clang on a reduced copy."""

from __future__ import annotations

import json
import shutil
import subprocess

import pytest

from rustconv import c_data_port as cdp
from rustconv import cpp_app, cpp_model

SRC = """
typedef const char *PCSTR;
typedef unsigned long ULONG;
typedef unsigned char BOOLEAN;
typedef struct _SM_RESULT { int Kind; } SM_RESULT;
typedef struct _SM_EVENT_INFO { PCSTR Name; int Class; BOOLEAN Coalesce; BOOLEAN Replace; }
    SM_EVENT_INFO;
template <typename Machine, typename Event> struct SmState {
    const SmState *Parent;
    PCSTR Name;
    ULONG Flags;
    SM_RESULT (Machine::*Handler)(Event Ev);
    SM_RESULT (Machine::*Entry)();
    const Event *Discards;
};
template <typename Machine, typename Event> class SmMachine {
public:
    typedef SmState<Machine, Event> State;
    const State *Current;
    void SmInitialize(const State *Initial) { Current = Initial; }
};
enum class CrEvent { Lost, Done, Count };
class Cr : public SmMachine<Cr, CrEvent> {
public:
    static const SM_EVENT_INFO EventInfo[];
    static const State On;
    static const State Resetting;
    SM_RESULT OnOn(CrEvent Ev) { SM_RESULT r = {(int)Ev}; return r; }
    SM_RESULT EnterResetting() { SM_RESULT r = {0}; return r; }
};
const SM_EVENT_INFO Cr::EventInfo[] = {
    { "Lost", 0, 0 },
    { "Done", 1, 1 },
};
const Cr::State Cr::On = { 0, "On", 1, &Cr::OnOn, 0 };
const Cr::State Cr::Resetting = { &On, "Resetting", 0, &Cr::OnOn, &Cr::EnterResetting };
int main() { Cr c; c.SmInitialize(&Cr::On); return c.Current == &Cr::Resetting; }
"""


@pytest.fixture(scope="module")
def model(tmp_path_factory) -> cpp_model.ModuleModel:
    if shutil.which("clang++") is None:
        pytest.skip("no host clang++")
    d = tmp_path_factory.mktemp("sm")
    (d / "t.cpp").write_text(SRC)
    out = subprocess.run(
        ["clang++", "-fsyntax-only", "-Xclang", "-ast-dump=json", str(d / "t.cpp")],
        capture_output=True,
        check=True,
    ).stdout
    ast = json.loads(out)
    cdp._attach_files(ast)
    ex = cpp_model._Extractor(d, d)
    ex.scan_overloads(ast["inner"])
    ex.walk(ast["inner"])
    ex.lower_pending()
    ex.apply_instances()
    return ex.model


ISLAND = """
#[repr(C)]
pub struct _SM_EVENT_INFO {
    pub Name: PCSTR,
    pub Class: ::core::ffi::c_int,
    pub Coalesce: BOOLEAN,
    pub Replace: BOOLEAN,
}
pub type SM_EVENT_INFO = _SM_EVENT_INFO;
#[repr(C)]
pub struct _SM_RESULT {
    pub Kind: ::core::ffi::c_int,
}
pub type SM_RESULT = _SM_RESULT;
"""


Z = "unsafe { core::mem::zeroed() }"


@pytest.fixture(scope="module")
def rs(model) -> str:
    return cpp_app.render_classes(model, frozenset({"_SM_EVENT_INFO", "_SM_RESULT"}), ISLAND)


def test_a_member_function_pointer_is_an_optional_fn_taking_the_receiver_first(rs):
    assert "pub Handler: Option<unsafe fn(&mut Cr, CrEvent) -> SM_RESULT>," in rs
    assert "pub Entry: Option<unsafe fn(&mut Cr) -> SM_RESULT>," in rs


def test_an_inherited_class_scope_typedef_names_the_instance(rs):
    # `static const State On;` -- State is SmMachine<Cr, CrEvent>'s, not a type of its own.
    assert "pub static mut Cr__On: SmState_Cr_CrEvent = " in rs
    assert "pub Current: *const SmState_Cr_CrEvent," in rs


def test_a_state_renders_every_member_and_zero_fills_the_omitted_one(rs):
    on = next(line for line in rs.splitlines() if line.startswith("pub static mut Cr__On:"))
    assert f"Parent: {Z}" in on and 'Name: c"On".as_ptr() as _' in on
    assert "Handler: Some(Cr::OnOn)" in on and f"Entry: {Z}" in on  # `0`, not `0 as _`
    assert f"Discards: {Z}" in on  # not written in the C++: value-initialized
    rst = next(line for line in rs.splitlines() if line.startswith("pub static mut Cr__Resetting:"))
    assert "Parent: (&raw const Cr__On) as _" in rst
    assert "Entry: Some(Cr::EnterResetting)" in rst


def test_an_unbounded_static_array_takes_its_definitions_bound(rs):
    line = next(x for x in rs.splitlines() if x.startswith("pub static mut Cr__EventInfo:"))
    assert line.startswith("pub static mut Cr__EventInfo: [SM_EVENT_INFO; 2 as usize] = [")
    assert line.count("SM_EVENT_INFO {") == 2
    assert 'Name: c"Done".as_ptr() as _' in line and f"Replace: {Z}" in line


def test_an_i386_thiscall_member_pointer_keeps_only_its_parameters():
    # clang spells every i386 member pointer with the calling convention after the list.
    m = cpp_model.ModuleModel()
    for c, want in (
        (
            "SM_RESULT (ControllerResetMachine::*)(CrEvent) __attribute__((thiscall))",
            "Option<unsafe fn(&mut ControllerResetMachine, CrEvent) -> SM_RESULT>",
        ),
        (
            "SM_RESULT (ControllerResetMachine::*)() __attribute__((thiscall))",
            "Option<unsafe fn(&mut ControllerResetMachine) -> SM_RESULT>",
        ),
        ("void (Cr::*)(void) const", "Option<unsafe fn(&mut Cr)>"),
    ):
        assert cpp_app.rust_type(c, m) == want, c


def test_a_c_enum_constant_in_a_brace_list_takes_bindgens_prefixed_name():
    # smengine's `{ "ControllerLost", SmEventRequest, FALSE }`: bindgen emits
    # `_SM_EVENT_CLASS_SmEventRequest`, and the bare C name resolves to nothing in Rust.
    island = (
        "pub type _SM_EVENT_CLASS = ::core::ffi::c_int;\n"
        "pub const _SM_EVENT_CLASS_SmEventCompletion: _SM_EVENT_CLASS = 0;\n"
        "pub const _SM_EVENT_CLASS_SmEventRequest: _SM_EVENT_CLASS = 1;\n"
        "pub const PAGE_SIZE: u32 = 4096;\n"  # not an enum constant: no tag prefix
    )
    consts = cpp_app.island_enum_constants(island)
    assert consts == {
        "SmEventCompletion": "_SM_EVENT_CLASS_SmEventCompletion",
        "SmEventRequest": "_SM_EVENT_CLASS_SmEventRequest",
    }
    cls = cpp_model.ClassModel("Cr", "Cr", "class", "t.cpp")
    f = cpp_model.Field("EventInfo", "const SM_EVENT_INFO[1]", static=True)
    f.default_init = '{ { "Lost", SmEventRequest, FALSE } }'
    fields = {"SM_EVENT_INFO": ["Name", "Class", "Coalesce", "Replace"]}
    out = cpp_app._static_member_init(
        cls, f, "[SM_EVENT_INFO; 1 as usize]", cpp_model.ModuleModel(), fields, consts
    )
    assert "Class: _SM_EVENT_CLASS_SmEventRequest as _" in out, out
    f.default_init = '{ { "Lost", SmEventUnknown, FALSE } }'  # in no island: refused
    with pytest.raises(cpp_app.CppAppError, match="cannot render"):
        cpp_app._static_member_init(
            cls, f, "[SM_EVENT_INFO; 1 as usize]", cpp_model.ModuleModel(), fields, consts
        )


def test_an_unrawable_rust_keyword_is_renamed_in_the_model_and_every_body():
    # ucx01000's `UcxPipe* Self;` and smengine.h's `Machine* Self()`: `r#Self` is an error.
    m = cpp_model.ModuleModel()
    pipe = cpp_model.ClassModel("UcxPipe", "UcxPipe", "class", "pipe.h")
    pipe.fields = [cpp_model.Field("Self", "UcxPipe *"), cpp_model.Field("SelfTest", "int")]
    get = cpp_model.Method("Self", "method", [], "UcxPipe *")
    get.rust_name = "Self"
    get.lowered = "{ return this_->Self; /* Self is cleared once stale */ }"
    use = cpp_model.Method("Use", "method", [cpp_model.Param("self", "int")], "int")
    use.rust_name = "Use"
    use.lowered = "{ if (this_->Self() == this_) return obj.self(); return SelfTest; }"
    pipe.methods = [get, use]
    m.classes["UcxPipe"] = pipe
    done = cpp_model.rename_rust_reserved(m)
    assert done == ["UcxPipe::Self", "UcxPipe::Self", "UcxPipe::Use(self"]
    assert [f.name for f in pipe.fields] == ["Self_", "SelfTest"]
    assert (get.name, get.rust_name, use.params[0].name) == ("Self_", "Self_", "self_")
    assert get.lowered == "{ return this_->Self_; /* Self_ is cleared once stale */ }"
    assert use.lowered == "{ if (this_->Self_() == this_) return obj.self_(); return SelfTest; }"
    assert cpp_app._ident("Self") == "Self_" and cpp_app._ident("type") == "r#type"


def test_sizeof_a_type_in_a_static_table_is_size_of():
    # userreq.cpp: `{ USBUSER_GET_CONTROLLER_INFO_0, sizeof(USB_CONTROLLER_INFO_0) }`.
    m = cpp_model.ModuleModel()
    assert cpp_app._c_sizeof("sizeof(USB_CONTROLLER_INFO_0)", m) == (
        "core::mem::size_of::<USB_CONTROLLER_INFO_0>()"
    )
    assert cpp_app._c_sizeof("2 * sizeof( ULONG ) + 1", m) == (
        "2 * core::mem::size_of::<ULONG>() + 1"
    )


def test_a_kernel_prelude_never_imports_a_macro_it_defines():
    # win32macros-rust gained UNREACHABLE; the kernel prelude defines its own: E0252.
    from rustconv import profile_derive

    assert "UNREACHABLE" in profile_derive.kernel_prelude_macros()
    assert "PAGED_CODE" in profile_derive.kernel_prelude_macros()
