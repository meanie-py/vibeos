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
