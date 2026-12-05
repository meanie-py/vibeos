"""profile_derive promotes a header that declares an ENUMERATOR the module names."""

from rustconv.profile_derive import _enumerator_declarations


def test_enumerators_of_a_typedef_enum_are_declarations():
    text = (
        "/* Slot order is ABI */\n"
        "typedef enum _UCXFUNCENUM\n{\n"
        "    UcxIoDeviceControlTableIndex = 0,\n"
        "    UcxControllerCreateTableIndex = 1,\n"
        "#if (NTDDI_VERSION >= NTDDI_WIN10)\n"
        "    UcxLateTableIndex,\n"
        "#endif\n"
        "    UcxFunctionTableNumEntries\n"
        "} UCXFUNCENUM;\n"
        "enum class Kind : unsigned char { A, B = 2 };\n"
    )
    assert _enumerator_declarations(text) == {
        "UcxIoDeviceControlTableIndex",
        "UcxControllerCreateTableIndex",
        "UcxLateTableIndex",
        "UcxFunctionTableNumEntries",
        "A",
        "B",
    }


def test_a_struct_body_is_not_an_enum():
    assert _enumerator_declarations("typedef struct _S { int a, b; } S;") == set()
