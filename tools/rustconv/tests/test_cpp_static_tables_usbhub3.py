"""usbhub3's state tables and guid.cpp: the static initializers and C++ layouts the
deterministic layer must render instead of refusing (or, worse, zeroing)."""

from rustconv import c_data_port, cpp_app
from rustconv.cpp_model import Base, ClassModel, EnumModel, Field, GlobalVar, Method, ModuleModel


def _model() -> ModuleModel:
    m = ModuleModel()
    hub = ClassModel(
        name="HubMachine",
        qualified="HubMachine",
        tag="class",
        file="drivers/usb/usbhub3/hubsm.h",
        bases=[Base("SmMachine_HubMachine_HubEvent", "public")],
        fields=[Field("ResetDiscards", "const HubEvent[]", static=True)],
        methods=[Method(name="OnAwaitingAddDevice", kind="method", params=[], return_type="int")],
    )
    m.classes[hub.name] = hub
    m.typedefs.append(("drivers/usb/usbhub3/hubsm.cpp", "typedef HubMachine M;"))
    m.enums.append(EnumModel("HubEvent", "int", [("ResetRequested", 0), ("Count", 1)], "x.h"))
    m.globals.append(GlobalVar("IdleRequests", "const PortEvent[3]", "portsm.cpp", None, True))
    return m


def test_member_address_through_a_file_scope_class_alias():
    m = _model()
    cls = m.classes["HubMachine"]
    assert cpp_app._static_element("&M::OnAwaitingAddDevice", cls, m) == (
        "Some(HubMachine::OnAwaitingAddDevice)"
    )
    # An alias naming no module class is still refused, never guessed.
    assert cpp_app._static_element("&Q::OnAwaitingAddDevice", cls, m) is None


def test_arrays_decay_and_enum_constants_and_flag_ors():
    m = _model()
    cls = m.classes["HubMachine"]
    assert cpp_app._static_element("ResetDiscards", cls, m) == (
        "(&raw const HubMachine__ResetDiscards) as _"
    )
    assert cpp_app._static_element("IdleRequests", cls, m) == "(&raw const IdleRequests) as _"
    assert cpp_app._static_element("HubEvent::Count", cls, m) == "HubEvent_Count as _"
    assert cpp_app._static_element("HubEvent::Nope", cls, m) is None
    assert cpp_app._static_element("SM_STATE_TAKES_REQUESTS | PSM_STATE_IDLE", cls, m) == (
        "(SM_STATE_TAKES_REQUESTS | PSM_STATE_IDLE) as _"
    )


def test_static_cast_of_an_enum_constant():
    m = _model()
    cls = m.classes["HubMachine"]
    f = Field(
        "SmTimerEventId",
        "const USHORT",
        static=True,
        default_init="static_cast<USHORT>(HubEvent::Count)",
    )
    assert cpp_app._static_member_init(cls, f, "USHORT", m) == "(HubEvent_Count) as USHORT"


CXX_DUMP = """
*** Dumping AST Record Layout
Type: struct _WDF_OBJECT_CONTEXT_TYPE_INFO

Layout: <ASTRecordLayout
  Size:160
  DataSize:160
  Alignment:32
  BaseOffsets: []>
  VBaseOffsets: []>
  FieldOffsets: [0, 32, 64, 96, 128]>

*** Dumping AST Record Layout
Type: class HubFdo

Layout: <ASTRecordLayout
  Size:12160
  DataSize:12160
  Alignment:64
  BaseOffsets: []>
  VBaseOffsets: []>
  FieldOffsets: [0, 3008]>
"""


def test_cxx_record_layout_dump_parses_and_sizeof_finds_untagged_names():
    found = {m.group(1): int(m.group(2)) // 8 for m in c_data_port._LAYOUT_BLOCK.finditer(CXX_DUMP)}
    assert found == {"struct _WDF_OBJECT_CONTEXT_TYPE_INFO": 20, "class HubFdo": 1520}
    saved = dict(c_data_port._ARCH)
    try:
        c_data_port._ARCH["layouts"] = {k: {"size": v} for k, v in found.items()}
        assert c_data_port.c_sizeof("_WDF_OBJECT_CONTEXT_TYPE_INFO") == 20
        assert c_data_port.c_sizeof("HubFdo") == 1520
    finally:
        c_data_port._ARCH.update(saved)


def _sm_model() -> ModuleModel:
    m = ModuleModel()
    for mach in ("HubMachine", "PortMachine"):
        base = ClassModel(
            name=f"SmMachine_{mach}_Ev",
            qualified=f"SmMachine_{mach}_Ev",
            tag="class",
            file="smengine.h",
            methods=[
                Method(name="SmHandled", kind="method", params=[], return_type="SM_RESULT"),
                Method(name="SmPost", kind="method", params=[], return_type="void"),
            ],
        )
        base.methods[0].static = True
        m.classes[base.name] = base
        m.classes[mach] = ClassModel(
            name=mach,
            qualified=mach,
            tag="class",
            file="hubsm.h",
            bases=[Base(base.name, "public")],
        )
    return m


def test_a_base_static_called_in_an_impl_names_that_impls_base():
    # Two instantiations declare SmHandled, so only the enclosing impl can choose.
    rust = (
        "impl HubMachine {\n"
        "    pub unsafe fn OnA(this_: *mut HubMachine) -> SM_RESULT {\n"
        "        if x { return (*this_).__base0.SmHandled(); }\n"
        "        (*this_).SmPost();\n"
        "        SmHandled()\n"
        "    }\n"
        "}\n"
        "impl PortMachine {\n"
        "    pub unsafe fn OnB() -> SM_RESULT { SmHandled() }\n"
        "}\n"
    )
    out = cpp_app.inherited_static_calls(rust, _sm_model())
    assert "return SmMachine_HubMachine_Ev::SmHandled();" in out
    assert "        SmMachine_HubMachine_Ev::SmHandled()\n" in out
    assert "{ SmMachine_PortMachine_Ev::SmHandled() }" in out
    assert "(*this_).SmPost();" in out  # an instance method keeps its receiver
    # A receiver that is not a plain place is never dropped.
    odd = "impl HubMachine {\n    fn f() { next().SmHandled(); }\n}\n"
    assert cpp_app.inherited_static_calls(odd, _sm_model()) == odd


def test_enum_constants_in_initializers_are_spelled_enum_member():
    m = ModuleModel()
    m.enums.append(
        EnumModel("DsmEvent", "UCHAR", [("HubStopping", 0), ("Count", 1)], "devsm.h", True)
    )
    assert cpp_app.enum_members_in("[DsmEvent::HubStopping, DsmEvent::Count]", m) == (
        "[DsmEvent_HubStopping, DsmEvent_Count]"
    )
    # Not an enum of the module, or not its member: left as written.
    assert cpp_app.enum_members_in("Other::X DsmEvent::Nope", m) == "Other::X DsmEvent::Nope"


def test_an_uncalled_prelude_named_member_is_the_enum_constant():
    m = ModuleModel()
    m.enums.append(EnumModel("Verdict", "int", [("Ok", 0), ("Bad", 1)], "x.cpp", False))
    m.enums.append(EnumModel("Gate", "UCHAR", [("None", 0), ("Some", 1)], "x.cpp", True))
    rust = "let mut R: Verdict = Ok; if R != Ok { f(Some(Some)); } let o: Option<i32> = Some(3);"
    assert cpp_app.prelude_named_enum_members(rust, m) == (
        "let mut R: Verdict = Verdict_Ok; if R != Verdict_Ok { f(Some(Gate_Some)); }"
        " let o: Option<i32> = Some(3);"
    )
    assert cpp_app.prelude_named_enum_members("x = None;", m) == "x = None;"
