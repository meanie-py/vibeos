"""`PSUBDEVICE(this)` in a class with several COM interfaces is the ISubdevice SUBOBJECT.
portcls shipped every such cast as the primary interface's address (`__base0.__base0`), so
ac97's topology port never registered (amd64) and InstallSubdevice returned to 0 (i386)."""

from rustconv import cpp_app
from rustconv.cpp_model import Base, ClassModel, Method, ModuleModel


def _iface(name: str, base: str | None = None) -> ClassModel:
    return ClassModel(
        name=name,
        qualified=name,
        tag="struct",
        file="x.h",
        bases=[Base(base, "public")] if base else [],
        methods=[
            Method(
                name=f"{name}_m",
                kind="method",
                params=[],
                return_type="void",
                virtual=True,
                pure=True,
            )
        ],
        polymorphic=True,
    )


def _model() -> ModuleModel:
    m = ModuleModel()
    impl = ClassModel(
        name="CUnknownImpl_IPortTopology_ISubdevice_IPortEvents",
        qualified="CUnknownImpl_IPortTopology_ISubdevice_IPortEvents",
        tag="class",
        file="private.hpp",
        bases=[
            Base("IPortTopology", "public"),
            Base("ISubdevice", "public"),
            Base("IPortEvents", "public"),
        ],
        polymorphic=True,
    )
    cls = ClassModel(
        name="CPortTopology",
        qualified="CPortTopology",
        tag="class",
        file="port_topology.cpp",
        bases=[Base(impl.name, "public")],
        polymorphic=True,
    )
    for c in (
        _iface("IPort"),
        _iface("IPortTopology", "IPort"),
        _iface("ISubdevice"),
        _iface("IPortEvents"),
        impl,
        cls,
    ):
        m.classes[c.name] = c
    return m


RUST = """impl CPortTopology {
    pub unsafe fn QueryInterface(&mut self, refiid: &IID, Output: *mut PVOID) -> HRESULT {
        let this_: *mut Self = self;
        if IsEqualGUIDAligned(refiid, &IID_IPortTopology) || eq(refiid, &IID_IPort) {
            *Output = core::ptr::addr_of_mut!((*this_).__base0.__base0) as PVOID;
        } else if IsEqualGUIDAligned(refiid, &IID_IPortEvents) {
            *Output = core::ptr::addr_of_mut!((*this_).__base0.__base0) as PVOID;
        } else if IsEqualGUIDAligned(refiid, &IID_ISubdevice) {
            *Output = core::ptr::addr_of_mut!((*this_).__base0.__base0) as PVOID;
        }
        return 0;
    }
    pub unsafe fn NewRegistryKey(&mut self) -> NTSTATUS {
        let this_: *mut Self = self;
        return f((core::ptr::addr_of_mut!((*this_).__base0.__base0) as *mut ISubdevice).cast(),
                 core::ptr::addr_of_mut!((*this_).__base0.__base0) as PPORTEVENTS);
    }
}
"""


def test_paths_follow_declaration_order_through_the_impl_base():
    m = _model()
    assert cpp_app.interface_paths(m.classes["CPortTopology"], m) == {
        "IPortTopology": "__base0.__base0",
        "IPort": "__base0.__base0",
        "ISubdevice": "__base0.__base1",
        "IPortEvents": "__base0.__base2",
    }


def test_each_cast_lands_on_its_own_subobject():
    out = cpp_app.secondary_base_casts(RUST, _model())
    qi = out.split("NewRegistryKey")[0]
    branches = qi.split("} else if")
    assert "__base0.__base0" in branches[0]  # IPortTopology / IPort: the primary
    assert "IID_IPortEvents" in branches[1] and "__base0.__base2" in branches[1]
    assert "IID_ISubdevice" in branches[2] and "__base0.__base1" in branches[2]
    reg = out.split("NewRegistryKey")[1]
    assert "__base0.__base1) as *mut ISubdevice" in reg
    assert "__base0.__base2) as PPORTEVENTS" in reg
    assert cpp_app.secondary_base_casts(out, _model()) == out  # idempotent


def test_a_single_interface_class_is_untouched():
    m = _model()
    m.classes["CPortTopology"].bases = [Base("IPortTopology", "public")]
    assert cpp_app.secondary_base_casts(RUST, m) == RUST


def test_an_sdk_interface_base_is_a_subobject_too():
    # shellbars' CBaseBar: `static_cast<IDeskBar *>(this)` came back as its IInputObjectSite
    # subobject. IDeskBar is the island's, not the module's, and was invisible to the repair.
    m = ModuleModel()
    m.classes["IInputObjectSite"] = _iface("IInputObjectSite")
    bar = ClassModel(
        name="CBaseBar",
        qualified="CBaseBar",
        tag="class",
        file="b.cpp",
        bases=[
            Base("CWindow", "public"),
            Base("IInputObjectSite", "public"),
            Base("IDeskBar", "public"),
            Base("IDispatchImpl<IFoo>", "public"),
        ],
        polymorphic=True,
    )
    m.classes["CBaseBar"] = bar
    assert cpp_app.interface_paths(bar, m) == {
        "IInputObjectSite": "__base1",
        "IDeskBar": "__base2",
    }
    rust = (
        "impl CBaseBar {\n"
        "    fn f(&mut self) { let this_: *mut Self = self;\n"
        "        g(core::ptr::addr_of_mut!((*this_).__base1) as *mut IDeskBar as *mut IUnknown);\n"
        "    }\n}\n"
    )
    fixed = cpp_app.secondary_base_casts(rust, m)
    assert "addr_of_mut!((*this_).__base2) as *mut IDeskBar" in fixed
