"""cppapp aliases `typedef struct TAG {..} N, *PN;` to the TAG it lays out."""

from rustconv import cpp_app
from rustconv.cpp_model import ModuleModel


def test_typedef_names_alias_the_rendered_tag():
    m = ModuleModel()
    m.classes = {"_HWCLASSDEVINFO": object(), "CM_Power_Data_s": object()}  # type: ignore[dict-item]
    m.typedefs = [
        (
            "hwpage.cpp",
            "typedef struct _HWCLASSDEVINFO\n{\n    GUID Guid;\n}"
            " HWCLASSDEVINFO, *PHWCLASSDEVINFO;",
        ),
        (
            "advprop.cpp",
            "typedef struct CM_Power_Data_s {\n    ULONG PD_Size;\n}"
            " CM_POWER_DATA, *PCM_POWER_DATA;",
        ),
        # Tagless: nothing lays it out by a tag, so the model's translation stays.
        (
            "hwresource.cpp",
            "typedef struct\n{\n    INT x;\n} HARDWARE_RESOURCE_DATA, *PHARDWARE_RESOURCE_DATA;",
        ),
        # A tag the module model does not have (a SDK struct): not ours to alias.
        ("x.cpp", "typedef struct _OTHER { int a; } OTHER;"),
        ("y.cpp", "typedef VOID(WINAPI *PADDHARDWAREWIZARD)(HWND hwnd, LPWSTR lpName);"),
    ]
    assert cpp_app.typedef_struct_aliases(m) == {
        "HWCLASSDEVINFO": "_HWCLASSDEVINFO",
        "PHWCLASSDEVINFO": "*mut _HWCLASSDEVINFO",
        "CM_POWER_DATA": "CM_Power_Data_s",
        "PCM_POWER_DATA": "*mut CM_Power_Data_s",
    }
