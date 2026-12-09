from rustconv.port import _guid_values


def test_a_define_oleguid_wrapper_macro_gives_the_guid_its_value(tmp_path):
    h = tmp_path / "mapiguid.h"
    h.write_text(
        "#define DEFINE_MAPIGUID(n,l,w1,w2) DEFINE_OLEGUID(n,l,w1,w2)\n"
        "DEFINE_MAPIGUID(IID_IMAPIProp,0x20303,0,0);\n"
        "DEFINE_OLEGUID(IID_Other,0x00020400,0,0);\n"
    )
    ole = "0xC0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x46"
    assert _guid_values("IID_IMAPIProp", [h]) == {("0x20303", "0x0", "0x0", ole)}
    assert _guid_values("IID_Other", [h]) == {("0x20400", "0x0", "0x0", ole)}
