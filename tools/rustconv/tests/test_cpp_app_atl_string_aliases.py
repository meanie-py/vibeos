"""cppapp never aliases ATL's CAtlStringW/CAtlString to bindgen's opaque ATL_ copy."""

from rustconv import cpp_app
from rustconv.cpp_model import ClassModel, Field, ModuleModel


def test_catlstringw_is_atl_rusts_cstringw_not_the_islands():
    # devmgr's `CAtlStringW m_szMainWndClass;`: glue wrote `pub type CAtlStringW =
    # ATL_CAtlStringW;` (bindgen's opaque CStringT) and every CStringW body failed to fit.
    m = ModuleModel()
    m.classes = {
        "CDeviceManager": ClassModel(
            name="CDeviceManager",
            qualified="CDeviceManager",
            tag="class",
            file="MainWindow.h",
            fields=[Field("m_szMainWndClass", "CAtlStringW"), Field("m_wc", "CWndClassInfo")],
        )
    }
    island = (
        "pub struct ATL_CStringT {\n}\n"
        "pub type ATL_CAtlStringW = ATL_CStringT;\n"
        "pub type ATL_CAtlString = ATL_CStringT;\n"
        "pub struct ATL_CWndClassInfo {\n}\n"
    )
    glue = cpp_app._render_island_glue(m, island)
    assert "pub type CAtlStringW" not in glue
    assert "pub type CAtlString " not in glue
    # A genuinely island-only ATL type is still aliased.
    assert "pub type CWndClassInfo = ATL_CWndClassInfo;" in glue
    # ... with a size check `cargo check` evaluates: atl_rust registers from these bytes.
    assert "size_of::<atl_rust::win::CWndClassInfo>()" in glue
    assert glue.index("pub type CWndClassInfo") < glue.index("size_of::<CWndClassInfo>()")
