"""An IMPLICIT copy constructor in use is lowered to `X__new_copy` and rendered by cppapp."""

import json
import shutil
import subprocess

import pytest

from rustconv import c_data_port as cdp
from rustconv import cpp_app, cpp_model


def _model(tmp_path, code: str):
    src = tmp_path / "t.cpp"
    src.write_text(code)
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
    return ex.model


# devmgr's RefreshThreadProc: `new CRootNode(*This->m_RootNode)`. CNode declares a copy
# constructor; CRootNode and CMid do not. The old lowering fell back to `__new_0`, the
# ImageListData constructor.
BASE = (
    "typedef unsigned long DWORD;\n"
    "class CNode { public: CNode(int t); CNode(const CNode &n); virtual ~CNode(); int m_t; };\n"
    "CNode::CNode(int t) : m_t(t) {}\n"
    "CNode::CNode(const CNode &n) : m_t(n.m_t) {}\n"
    "CNode::~CNode() {}\n"
    "class CMid : public CNode { public: CMid(int t) : CNode(t) {} };\n"
    "class CRootNode : public CMid { DWORD m_DevInst; public: CRootNode(int t);\n"
    "  virtual ~CRootNode() {} };\n"
    "CRootNode::CRootNode(int t) : CMid(t), m_DevInst(0) {}\n"
)


@pytest.mark.skipif(shutil.which("clang") is None, reason="needs clang for a JSON AST")
def test_used_implicit_copy_is_lowered_and_rendered_with_its_bases(tmp_path):
    m = _model(tmp_path, BASE + "CNode *Dup(CRootNode *r) { return new CRootNode(*r); }\n")
    (dup,) = [f for f in m.functions if "Dup" in f.signature]
    assert "CRootNode__new_copy(*r)" in dup.lowered
    out = cpp_app.render_classes(m)
    assert "pub unsafe fn CRootNode__new_copy(__src: &CRootNode) -> *mut CRootNode" in out
    # The base chain: CMid has no declared copy ctor (its own implicit one), CNode does (_1).
    assert "(*this_).__base0.__ctor_copy(&__src.__base0);" in out
    assert "(*this_).__base0.__ctor_1(&__src.__base0);" in out
    assert "core::ptr::addr_of!(__src.m_DevInst)" in out
    assert "CNode__new_copy" not in out  # CNode's own copy ctor is declared, not implicit


@pytest.mark.skipif(shutil.which("clang") is None, reason="needs clang for a JSON AST")
def test_an_owning_member_is_refused_not_bitwise_copied(tmp_path):
    code = (
        "struct CStringW { CStringW(); ~CStringW(); CStringW(const CStringW &); };\n"
        "class CItem { CStringW m_name; public: CItem(); };\n"
        "CItem::CItem() {}\n"
        "CItem *Dup(CItem *i) { return new CItem(*i); }\n"
    )
    m = _model(tmp_path, code)
    with pytest.raises(ValueError, match="non-trivial member m_name"):
        cpp_app.render_classes(m)


# ---- cppapp renders `X__dynamic_cast` (a vptr test) for a LEAF class a body dynamic_casts to.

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
