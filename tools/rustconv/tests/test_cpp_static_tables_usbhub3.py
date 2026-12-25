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


def test_an_invented_this_on_a_free_function_is_dropped():
    """desccheck's StartCheck(Ctx, Result) came back with a leading `this_` its body never
    reads; a free function whose body DOES read `this_` is left for review."""
    from rustconv.cpp_model import FreeFunc

    m = ModuleModel(
        functions=[
            FreeFunc(name="StartCheck", signature="", file="d.cpp", lowered=""),
            FreeFunc(name="Odd", signature="", file="d.cpp", lowered=""),
        ]
    )
    rust = (
        'unsafe extern "system" fn StartCheck(this_: *mut HubDescContext, Ctx: *const '
        "HubDescContext, Result: *mut Verdict) {\n    if (*Ctx).W != 0 { *Result = 0; }\n}\n"
        "unsafe fn Odd(this_: *mut X, a: u8) {\n    (*this_).a = a;\n}\n"
    )
    out = cpp_app.unthis_free_functions(rust, m)
    assert "fn StartCheck(Ctx: *const HubDescContext, Result: *mut Verdict)" in out
    assert "fn Odd(this_: *mut X, a: u8)" in out
    assert cpp_app.unthis_free_functions(out, m) == out


def test_a_value_returning_method_head_gets_its_c_return_type():
    """HubFdo::EvtShutdown, declared through EVT_WDFDEVICE_WDM_IRP_PREPROCESS, was banked as
    `fn EvtShutdown(..) { ..; return STATUS_SUCCESS; }`; a void method is left alone."""
    from rustconv.cpp_model import FreeFunc, _fn_type

    fdo = ClassModel(
        name="HubFdo",
        qualified="HubFdo",
        tag="class",
        file="drivers/usb/usbhub3/fdo.h",
        methods=[
            Method("EvtShutdown", "method", [], "NTSTATUS", static=True),
            Method("Quiet", "method", [], "void"),
        ],
    )
    m = ModuleModel(classes={"HubFdo": fdo}, functions=[FreeFunc("f", "", "", "")])
    rust = (
        "impl HubFdo {\n"
        '    pub unsafe extern "system" fn EvtShutdown(Device: WDFDEVICE, Irp: PIRP) {\n'
        "        return STATUS_SUCCESS;\n    }\n"
        "    pub unsafe fn Quiet(&mut self) {\n        return;\n    }\n}\n"
    )
    out = cpp_app.typed_returns(rust, m)
    assert "fn EvtShutdown(Device: WDFDEVICE, Irp: PIRP) -> NTSTATUS {" in out
    assert "fn Quiet(&mut self) {" in out
    assert cpp_app.typed_returns(out, m) == out
    discarded = (
        "impl HubFdo {\n"
        '    pub unsafe extern "system" fn EvtShutdown(Device: WDFDEVICE) {\n'
        "        f();\n        let _ = STATUS_SUCCESS;\n        return;\n    }\n}\n"
    )
    assert "-> NTSTATUS {\n        f();\n        return STATUS_SUCCESS;\n    }" in (
        cpp_app.typed_returns(discarded, m)
    )
    # The typedef-declared method's return type, from the desugared function type.
    node = {"type": {"qualType": "EVT_X", "desugaredQualType": "long (struct W *)"}}
    assert _fn_type(node) == "long (struct W *)"


def test_a_recalled_literal_beside_its_c_name_becomes_the_name():
    rust = (
        "        Attributes.ExecutionLevel = 1; // WdfExecutionLevelPassive\n"
        "        (*Pdo).m_WdfPowerState = 1 as WDF_POWER_DEVICE_STATE; // WdfPowerDeviceD0\n"
        "        (*x).RDP = 1; // TRUE\n"
        "        const WdfPowerDeviceD3Final: WDF_POWER_DEVICE_STATE = 5; // WdfPowerDeviceD3Final"
        "\n"
        "    ASSERT!(KeGetCurrentIrql() <= 1); // APC_LEVEL\n"
    )
    out = cpp_app.named_literals(rust)
    assert "ExecutionLevel = WdfExecutionLevelPassive as _; // C name; was 1\n" in out
    assert "m_WdfPowerState = WdfPowerDeviceD0 as WDF_POWER_DEVICE_STATE; // C name; was 1" in out
    assert "RDP = 1; // TRUE" in out
    assert "WDF_POWER_DEVICE_STATE = 5; // WdfPowerDeviceD3Final" in out
    assert "<= 1); // APC_LEVEL" in out
    assert cpp_app.named_literals(out) == out


def test_a_declaring_macro_statement_declares_its_name():
    rust = (
        "    DECLARE_CONST_UNICODE_STRING!(UxdName, W.as_ptr());\n"
        "    let mut N: _UNICODE_STRING = DECLARE_CONST_UNICODE_STRING!(N, W.as_ptr());\n"
    )
    out = cpp_app.declaring_macro_statements(rust)
    assert out.startswith(
        "    let UxdName: UNICODE_STRING = DECLARE_CONST_UNICODE_STRING!(UxdName, W.as_ptr());\n"
    )
    assert "let mut N: _UNICODE_STRING = DECLARE_CONST_UNICODE_STRING!(N," in out
    assert cpp_app.declaring_macro_statements(out) == out


def test_a_call_to_a_variadic_member_becomes_the_class_macro():
    text = ClassModel(
        name="HubIdText",
        qualified="HubIdText",
        tag="struct",
        file="drivers/usb/usbhub3/hubid.cpp",
        methods=[
            Method("Format", "method", [], "void", variadic=True),
            Method("Set", "method", [], "void"),
        ],
    )
    m = ModuleModel(classes={"HubIdText": text})
    rust = (
        "    Text.Format(W.as_ptr(), (*D).idVendor, f(a, b));\n"
        "    (*p).Inner.Format(W.as_ptr());\n"
        "    Text.Set(W.as_ptr());\n"
        "    pub unsafe fn Format(&mut self, Format: PCWSTR) {}\n"
    )
    out = cpp_app.variadic_method_calls(rust, m)
    assert "HubIdText_Format!(Text, W.as_ptr(), (*D).idVendor, f(a, b));" in out
    assert "HubIdText_Format!((*p).Inner, W.as_ptr());" in out
    assert "Text.Set(W.as_ptr());" in out
    assert "pub unsafe fn Format(&mut self, Format: PCWSTR) {}" in out
    assert cpp_app.variadic_method_calls(out, m) == out
