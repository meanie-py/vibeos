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


def test_a_define_guid_wrapper_with_constant_bytes_gives_the_guid_its_value(tmp_path):
    # vfw.h: avifil32 linked with IID_IGetFrame / IAVIEditStream / IAVIStreaming undefined.
    h = tmp_path / "vfw.h"
    h.write_text(
        "#define DEFINE_AVIGUID(name, l, w1, w2) \\\n"
        "    DEFINE_GUID(name, l, w1, w2, 0xC0,0,0,0,0,0,0,0x46)\n\n"
        "DEFINE_AVIGUID(IID_IGetFrame,           0x00020023, 0, 0);\n"
    )
    ole = "0xC0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x46"
    assert _guid_values("IID_IGetFrame", [h]) == {("0x20023", "0x0", "0x0", ole)}


def test_one_guid_spelled_two_ways_is_one_value(tmp_path):
    a = tmp_path / "a.h"
    a.write_text(
        "DEFINE_GUID(IID_X, 0x00020023, 0x0000, 0x0000,\n"
        "    0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46);\n"
    )
    b = tmp_path / "b.h"
    b.write_text("DEFINE_OLEGUID(IID_X, 0x20023, 0, 0);\n")
    assert len(_guid_values("IID_X", [a, b])) == 1
