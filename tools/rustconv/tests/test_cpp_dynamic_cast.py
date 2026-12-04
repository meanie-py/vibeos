"""cppapp renders `X__dynamic_cast` (a vptr test) for a LEAF class a body dynamic_casts to."""

import pytest

from rustconv import cpp_app
from tests.test_cpp_implicit_copy import _model, shutil

CODE = (
    "class CNode { public: CNode(); virtual ~CNode(); virtual int Kind(); };\n"
    "CNode::CNode() {} CNode::~CNode() {} int CNode::Kind() { return 0; }\n"
    "class CDev : public CNode { public: CDev(); int Kind(); };\n"
    "CDev::CDev() {} int CDev::Kind() { return 1; }\n"
    "class CCls : public CNode { public: CCls(); };\n"
    "CCls::CCls() {}\n"
    "int F(CNode *n) { CDev *d = dynamic_cast<CDev *>(n); return d ? d->Kind() : -1; }\n"
)


@pytest.mark.skipif(shutil.which("clang") is None, reason="needs clang for a JSON AST")
def test_leaf_target_gets_a_vptr_test(tmp_path):
    out = cpp_app.render_classes(_model(tmp_path, CODE))
    assert "pub unsafe fn CDev__dynamic_cast(p: *mut CNode) -> *mut CDev {" in out
    # CDev adds no slot, so its table IS a CNode__vtbl.
    assert "core::ptr::eq((*p).__vtbl, &CDev__VTBL_b0 as *const CNode__vtbl as *const" in out
    assert "offset_of!(CDev, __base0)) as *mut CDev)" in out
    assert "CCls__dynamic_cast" not in out  # nothing casts to it


@pytest.mark.skipif(shutil.which("clang") is None, reason="needs clang for a JSON AST")
def test_a_target_with_subclasses_is_refused(tmp_path):
    code = CODE + "class CSub : public CDev { public: CSub(); };\nCSub::CSub() {}\n"
    with pytest.raises(cpp_app.CppAppError, match="deriving from CDev"):
        cpp_app.render_classes(_model(tmp_path, code))
