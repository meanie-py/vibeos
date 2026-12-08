"""profile_derive promotes a header that declares an ENUMERATOR the module names."""

from rustconv.profile_derive import _enumerator_declarations, _prototype_declarations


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


def test_a_prototype_with_its_convention_on_its_own_line_is_a_declaration():
    text = (
        "NTSTATUS\nNTAPI\nWdfRegisterClassLibrary(\n"
        "    _In_ PWDF_CLASS_LIBRARY_INFO ClassLibInfo,\n"
        "    _In_ PUNICODE_STRING ObjectName);\n\n"
        "FORCEINLINE\nVOID\nNTAPI\nInlineHelper(PVOID p)\n{\n}\n"
        "/* NTAPI\nCommented(VOID); */\n"
    )
    assert _prototype_declarations(text) == {"WdfRegisterClassLibrary"}
