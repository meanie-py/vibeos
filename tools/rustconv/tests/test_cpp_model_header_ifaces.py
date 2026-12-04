"""cpp_model records a C++-declared COM interface from a header outside the module.

msctfime's CicBridge derives cicero's `struct ITfSysHookSink : IUnknown` (cictf.h, no IDL).
Only module-dir records were modelled, so the app layer never laid out its vtable: the class
embedded it with the vptr unset and a class-own `__vtbl` at offset 0.
"""

from pathlib import Path

from rustconv.cpp_model import _header_interface_shape

REPO = Path(__file__).resolve().parents[3]


def _iface(file: str, methods: list[dict], name: str = "ITfSysHookSink", bases: int = 1) -> dict:
    return {
        "kind": "CXXRecordDecl",
        "name": name,
        "loc": {"_file": file},
        "bases": [{"type": {"qualType": "IUnknown"}}] * bases,
        "inner": [{"kind": "CXXRecordDecl", "name": name, "isImplicit": True}, *methods],
    }


PURE = {"kind": "CXXMethodDecl", "name": "OnPreFocusDIM", "pure": True}
IMPLICIT_ASSIGN = {"kind": "CXXMethodDecl", "name": "operator=", "isImplicit": True}
HEADER = str(REPO / "base/ctf/cicero/cictf.h")


def test_a_checked_in_header_interface_qualifies_despite_clangs_implicit_members():
    assert _header_interface_shape(_iface(HEADER, [PURE, IMPLICIT_ASSIGN]), REPO)


def test_generated_headers_classes_and_outside_files_do_not():
    built = str(REPO / "build-i386/sdk/include/psdk/msctf.h")  # WIDL: the island has it
    assert not _header_interface_shape(_iface(built, [PURE]), REPO)
    assert not _header_interface_shape(_iface("/usr/include/x.h", [PURE]), REPO)
    impl = {"kind": "CXXMethodDecl", "name": "OnPreFocusDIM"}  # has a body: a class
    assert not _header_interface_shape(_iface(HEADER, [impl]), REPO)
    assert not _header_interface_shape(_iface(HEADER, [PURE], name="CicBridge"), REPO)
    assert not _header_interface_shape(_iface(HEADER, [PURE], bases=2), REPO)
    field = {"kind": "FieldDecl", "name": "m_x"}
    assert not _header_interface_shape(_iface(HEADER, [PURE, field]), REPO)
