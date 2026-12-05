"""cpp_model: a NAMED field of an UNNAMED record type becomes a generated `{Class}__{field}`."""

import json
import shutil
import subprocess

import pytest

from rustconv import c_data_port as cdp
from rustconv import cpp_app, cpp_model


@pytest.mark.skipif(shutil.which("clang") is None, reason="needs clang for a JSON AST")
def test_union_field_and_its_struct_members_get_names(tmp_path):
    # devmgr's restypes.h copy of CM_PARTIAL_RESOURCE_DESCRIPTOR: `union { struct {..} Port;
    # ..} u;` -- clang types `u` as `union (unnamed union at ..)`, once written verbatim.
    src = tmp_path / "t.cpp"
    src.write_text(
        "typedef unsigned long ULONG; typedef unsigned char UCHAR;\n"
        "struct Desc { UCHAR Type;\n"
        "  union { struct { ULONG Start; ULONG Length; } Port;\n"
        "          struct { ULONG Level; } Interrupt;\n"
        "          union { ULONG a; UCHAR b; }; } u;\n"
        "  ULONG after; void f(); };\n"
        "void Desc::f() { u.Port.Length = after; }\n"
    )
    ast = json.loads(
        subprocess.run(
            ["clang", "-x", "c++", "-fsyntax-only", "-Xclang", "-ast-dump=json", str(src)],
            capture_output=True,
            text=True,
            check=True,
        ).stdout
    )
    cdp._attach_files(ast)
    ex = cpp_model._Extractor(tmp_path, tmp_path)
    ex.walk(ast["inner"])
    ex.lower_pending()
    classes = ex.model.classes
    desc = classes["Desc"]
    assert [(f.name, f.c_type) for f in desc.fields] == [
        ("Type", "UCHAR"),
        ("u", "Desc__u"),
        ("after", "ULONG"),
    ]
    u = classes["Desc__u"]
    assert u.tag == "union"
    assert [(f.name, f.c_type) for f in u.fields] == [
        ("Port", "Desc__u__Port"),
        ("Interrupt", "Desc__u__Interrupt"),
        ("__anon0", "Desc__u__anon0"),
    ]
    assert [f.name for f in classes["Desc__u__Port"].fields] == ["Start", "Length"]
    rendered = cpp_app.render_classes(ex.model)
    assert "unnamed" not in rendered
    assert "pub union Desc__u {" in rendered
